//! The collection of a user in SQLite (ADR 0005, ADR 0014).
//!
//! The collection keeps the connectors, the feeds, the item GUIDs of each
//! feed, the drafts and the snapshots. It keeps no secret: a connector row
//! gives only the ID of its vault record.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::address::{self, Address, AddressSource};
use crate::announce::{Announcement, AnnouncementState};
use crate::connector::{KeptBlob, Stamp, Version};
use crate::default_name::DefaultName;
use crate::feed::{CreditPlace, Feed, Person, Recipient, RecipientPlace};
use crate::keysend::{Lookup, LookupStatus};
use crate::library::Library;
use crate::text::{self, Message, Value as TextValue};
use crate::xml::Document;

/// The schema migrations. Migration `n` takes the schema from version `n`
/// to version `n + 1` (ADR 0014).
const MIGRATIONS: &[&str] = &[
    r"
CREATE TABLE connectors (
    id INTEGER PRIMARY KEY,
    kind TEXT NOT NULL,
    name TEXT NOT NULL,
    config TEXT NOT NULL,
    secret_ref TEXT,
    created_at INTEGER NOT NULL
);
CREATE TABLE feeds (
    id INTEGER PRIMARY KEY,
    public_url TEXT,
    connector_id INTEGER REFERENCES connectors(id),
    path TEXT,
    podcast_guid TEXT,
    title TEXT,
    medium TEXT,
    last_version TEXT,
    last_read_at INTEGER,
    created_at INTEGER NOT NULL
);
CREATE TABLE feed_items (
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    guid TEXT NOT NULL,
    title TEXT,
    PRIMARY KEY (feed_id, position)
);
CREATE TABLE drafts (
    feed_id INTEGER PRIMARY KEY REFERENCES feeds(id) ON DELETE CASCADE,
    base_version TEXT,
    base_xml BLOB NOT NULL,
    draft_xml BLOB NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE TABLE snapshots (
    id INTEGER PRIMARY KEY,
    feed_id INTEGER NOT NULL REFERENCES feeds(id),
    version TEXT NOT NULL,
    xml BLOB NOT NULL,
    taken_at INTEGER NOT NULL
);
CREATE TRIGGER snapshots_do_not_change BEFORE UPDATE ON snapshots
BEGIN
    SELECT RAISE(ABORT, 'ADR 0014: a snapshot row does not change after it is made');
END;
",
    r"
CREATE TABLE feed_addresses (
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    source TEXT NOT NULL,
    url TEXT NOT NULL,
    PRIMARY KEY (feed_id, source)
);
ALTER TABLE feeds ADD COLUMN address_source TEXT;
INSERT INTO feed_addresses (feed_id, source, url)
SELECT f.id,
    CASE WHEN c.kind = 'local'
        AND f.public_url = rtrim(json_extract(c.config, '$.base_url'), '/') || '/' || f.path
    THEN 'folder' ELSE 'read' END,
    f.public_url
FROM feeds f LEFT JOIN connectors c ON c.id = f.connector_id
WHERE f.public_url IS NOT NULL;
UPDATE feeds SET address_source = (SELECT source FROM feed_addresses WHERE feed_id = feeds.id);
",
    r"
CREATE TABLE feed_recipients (
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    address TEXT NOT NULL,
    custom_key TEXT NOT NULL DEFAULT '',
    custom_value TEXT NOT NULL DEFAULT '',
    name TEXT,
    recipient_type TEXT,
    seen_at INTEGER NOT NULL,
    PRIMARY KEY (feed_id, address, custom_key, custom_value)
);
CREATE TABLE saved_recipients (
    id INTEGER PRIMARY KEY,
    address TEXT NOT NULL,
    custom_key TEXT NOT NULL DEFAULT '',
    custom_value TEXT NOT NULL DEFAULT '',
    name TEXT,
    recipient_type TEXT,
    saved_at INTEGER NOT NULL,
    UNIQUE (address, custom_key, custom_value)
);
",
    r"
CREATE TABLE draft_files (
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    size INTEGER NOT NULL,
    media_type TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    added_at INTEGER NOT NULL,
    PRIMARY KEY (feed_id, path)
);
",
    r"
CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
ALTER TABLE feeds ADD COLUMN folder TEXT;
ALTER TABLE feeds ADD COLUMN files_connector_id INTEGER REFERENCES connectors(id);
CREATE UNIQUE INDEX feeds_folder ON feeds(folder) WHERE folder IS NOT NULL;
CREATE TABLE library_files (
    id INTEGER PRIMARY KEY,
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    size INTEGER NOT NULL,
    sha256 TEXT NOT NULL,
    media_type TEXT NOT NULL,
    local INTEGER NOT NULL,
    source_url TEXT,
    connector_id INTEGER REFERENCES connectors(id),
    added_at INTEGER NOT NULL,
    UNIQUE (feed_id, path)
);
CREATE TABLE host_files (
    connector_id INTEGER NOT NULL REFERENCES connectors(id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    size INTEGER NOT NULL,
    version TEXT NOT NULL,
    sha256 TEXT,
    seen_at INTEGER NOT NULL,
    PRIMARY KEY (connector_id, path)
);
CREATE TABLE draft_operations (
    id INTEGER PRIMARY KEY,
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('copy', 'delete')),
    library_file_id INTEGER REFERENCES library_files(id) ON DELETE CASCADE,
    connector_id INTEGER NOT NULL REFERENCES connectors(id),
    path TEXT NOT NULL,
    added_at INTEGER NOT NULL
);
",
    r"
CREATE TABLE library_files_new (
    id INTEGER PRIMARY KEY,
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    size INTEGER NOT NULL,
    sha256 TEXT,
    media_type TEXT NOT NULL,
    local INTEGER NOT NULL,
    source_url TEXT,
    connector_id INTEGER REFERENCES connectors(id),
    added_at INTEGER NOT NULL,
    stamp TEXT,
    UNIQUE (feed_id, path)
);
INSERT INTO library_files_new
    (id, feed_id, path, size, sha256, media_type, local, source_url, connector_id, added_at, stamp)
SELECT id, feed_id, path, size, sha256, media_type, local, source_url, connector_id, added_at, NULL
FROM library_files;
DROP TABLE library_files;
ALTER TABLE library_files_new RENAME TO library_files;
CREATE TABLE downloads (
    library_file_id INTEGER PRIMARY KEY REFERENCES library_files(id) ON DELETE CASCADE,
    state TEXT NOT NULL CHECK (state IN ('queued', 'failed')),
    message TEXT,
    added_at INTEGER NOT NULL
);
CREATE TABLE draft_feed_moves (
    feed_id INTEGER PRIMARY KEY REFERENCES feeds(id) ON DELETE CASCADE,
    connector_id INTEGER NOT NULL REFERENCES connectors(id),
    path TEXT NOT NULL,
    added_at INTEGER NOT NULL
);
CREATE TABLE feed_pointers (
    connector_id INTEGER NOT NULL REFERENCES connectors(id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    added_at INTEGER NOT NULL,
    PRIMARY KEY (connector_id, path)
);
",
    r"
ALTER TABLE feeds ADD COLUMN publisher_role TEXT CHECK (publisher_role IN ('artist', 'label'));
",
    r"
CREATE TABLE draft_operations_new (
    id INTEGER PRIMARY KEY,
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('copy', 'delete', 'confirm')),
    library_file_id INTEGER REFERENCES library_files(id) ON DELETE CASCADE,
    connector_id INTEGER NOT NULL REFERENCES connectors(id),
    path TEXT NOT NULL,
    added_at INTEGER NOT NULL
);
INSERT INTO draft_operations_new
    (id, feed_id, kind, library_file_id, connector_id, path, added_at)
SELECT id, feed_id, kind, library_file_id, connector_id, path, added_at
FROM draft_operations;
DROP TABLE draft_operations;
ALTER TABLE draft_operations_new RENAME TO draft_operations;
",
    r"
CREATE TABLE kept_blobs (
    connector_id INTEGER NOT NULL REFERENCES connectors(id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    size INTEGER NOT NULL,
    PRIMARY KEY (connector_id, path)
);
",
    r"
CREATE TABLE signing_plans (
    feed_id INTEGER PRIMARY KEY REFERENCES feeds(id) ON DELETE CASCADE,
    diff_id TEXT NOT NULL,
    plan_time INTEGER NOT NULL
);
",
    r"
CREATE TABLE announcements (
    id INTEGER PRIMARY KEY,
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    url TEXT NOT NULL,
    podping INTEGER NOT NULL,
    state TEXT NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    next_at INTEGER NOT NULL,
    finished_at INTEGER,
    last_error TEXT
);
",
    r"
CREATE TABLE connected_apps (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    token_hash TEXT NOT NULL UNIQUE,
    created_at INTEGER NOT NULL
);
",
    r"
CREATE TABLE draft_grants (
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    item_guid TEXT NOT NULL,
    PRIMARY KEY (feed_id, item_guid)
);
CREATE TABLE show_grants (
    id INTEGER PRIMARY KEY,
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    item_guid TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    ended_at INTEGER,
    UNIQUE (feed_id, item_guid)
);
CREATE TABLE grant_writes (
    id INTEGER PRIMARY KEY,
    grant_id INTEGER NOT NULL REFERENCES show_grants(id) ON DELETE CASCADE,
    app_name TEXT NOT NULL,
    change TEXT NOT NULL,
    written_at INTEGER NOT NULL
);
",
    r"
CREATE TABLE uploads (
    id TEXT PRIMARY KEY,
    feed_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    size INTEGER NOT NULL,
    replace TEXT,
    received TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);
",
    r"
ALTER TABLE connected_apps ADD COLUMN app_pubkey TEXT;
",
    r"
ALTER TABLE feeds ADD COLUMN publisher_roles TEXT;
ALTER TABLE feeds ADD COLUMN roles_confirmed INTEGER NOT NULL DEFAULT 0;
UPDATE feeds SET publisher_roles = publisher_role, roles_confirmed = 1 WHERE publisher_role IS NOT NULL;
ALTER TABLE feeds DROP COLUMN publisher_role;
",
    r"
CREATE TABLE change_sets (
    id INTEGER PRIMARY KEY,
    operation TEXT NOT NULL,
    recipient TEXT NOT NULL,
    made_at INTEGER NOT NULL
);
CREATE TABLE change_set_feeds (
    change_set_id INTEGER NOT NULL REFERENCES change_sets(id) ON DELETE CASCADE,
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    outcome TEXT NOT NULL,
    before_xml BLOB,
    before_base_xml BLOB,
    before_base_version TEXT,
    had_draft INTEGER NOT NULL,
    written_at INTEGER,
    PRIMARY KEY (change_set_id, feed_id)
);
",
    r"
ALTER TABLE change_sets ADD COLUMN saved_before TEXT;
",
    r"
CREATE TABLE keysend_lookups (
    address TEXT PRIMARY KEY,
    pubkey TEXT,
    custom_key TEXT NOT NULL DEFAULT '',
    custom_value TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL,
    checked_at INTEGER NOT NULL
);
",
    r"
CREATE TABLE feed_credits (
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    name TEXT NOT NULL DEFAULT '',
    role TEXT NOT NULL DEFAULT '',
    grp TEXT NOT NULL DEFAULT '',
    img TEXT NOT NULL DEFAULT '',
    href TEXT NOT NULL DEFAULT '',
    npub TEXT NOT NULL DEFAULT '',
    seen_at INTEGER NOT NULL,
    PRIMARY KEY (feed_id, name, role, grp, href, npub)
);
",
    r"
CREATE TABLE people (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    usual_role TEXT NOT NULL DEFAULT '',
    img TEXT NOT NULL DEFAULT '',
    href TEXT NOT NULL DEFAULT '',
    default_address TEXT,
    default_custom_key TEXT NOT NULL DEFAULT '',
    default_custom_value TEXT NOT NULL DEFAULT '',
    created_at INTEGER NOT NULL
);
CREATE TABLE person_wallets (
    id INTEGER PRIMARY KEY,
    person_id INTEGER NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    address TEXT NOT NULL,
    custom_key TEXT NOT NULL DEFAULT '',
    custom_value TEXT NOT NULL DEFAULT '',
    recipient_type TEXT NOT NULL DEFAULT '',
    position INTEGER NOT NULL,
    evidence TEXT NOT NULL,
    linked_at INTEGER NOT NULL,
    UNIQUE (address, custom_key, custom_value)
);
CREATE TABLE person_keys (
    id INTEGER PRIMARY KEY,
    person_id INTEGER NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    npub TEXT NOT NULL UNIQUE,
    evidence TEXT NOT NULL,
    linked_at INTEGER NOT NULL
);
CREATE TABLE person_credit_names (
    id INTEGER PRIMARY KEY,
    person_id INTEGER NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    identity TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL DEFAULT '',
    href TEXT NOT NULL DEFAULT '',
    npub TEXT NOT NULL DEFAULT '',
    evidence TEXT NOT NULL,
    linked_at INTEGER NOT NULL
);
CREATE TABLE person_support_links (
    id INTEGER PRIMARY KEY,
    person_id INTEGER NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    label TEXT NOT NULL DEFAULT '',
    url TEXT NOT NULL,
    position INTEGER NOT NULL
);
CREATE TABLE person_members (
    person_id INTEGER NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    PRIMARY KEY (person_id, feed_id)
);
CREATE TABLE person_dismissals (
    identity TEXT PRIMARY KEY,
    items TEXT NOT NULL,
    dismissed_at INTEGER NOT NULL
);
-- A saved Lightning address with a found lookup joins the person of the
-- saved node key of that lookup (ADR 0203 item 7).
CREATE TEMP TABLE merged_saved AS
SELECT s.id AS saved_id,
       t.id AS target_id,
       row_number() OVER (PARTITION BY t.id ORDER BY s.id) AS position
FROM saved_recipients s
JOIN keysend_lookups k
  ON k.address = lower(trim(s.address)) AND k.status = 'found'
JOIN saved_recipients t
  ON t.address = k.pubkey
 AND t.custom_key = k.custom_key
 AND t.custom_value = k.custom_value
WHERE t.id != s.id
  AND t.id NOT IN (
      SELECT s2.id FROM saved_recipients s2
      JOIN keysend_lookups k2
        ON k2.address = lower(trim(s2.address)) AND k2.status = 'found'
      JOIN saved_recipients t2
        ON t2.address = k2.pubkey
       AND t2.custom_key = k2.custom_key
       AND t2.custom_value = k2.custom_value
      WHERE t2.id != s2.id);
INSERT INTO people (id, name, created_at)
SELECT t.id,
       COALESCE(
           NULLIF(trim(t.name), ''),
           (SELECT NULLIF(trim(s.name), '')
            FROM saved_recipients s JOIN merged_saved m ON m.saved_id = s.id
            WHERE m.target_id = t.id AND NULLIF(trim(s.name), '') IS NOT NULL
            ORDER BY s.id LIMIT 1),
           t.address),
       t.saved_at
FROM saved_recipients t
WHERE t.id NOT IN (SELECT saved_id FROM merged_saved);
INSERT INTO person_wallets
    (person_id, address, custom_key, custom_value, recipient_type, position, evidence, linked_at)
SELECT t.id, t.address, t.custom_key, t.custom_value,
       COALESCE(t.recipient_type, ''), 0, 'user', t.saved_at
FROM saved_recipients t
WHERE t.id NOT IN (SELECT saved_id FROM merged_saved);
INSERT INTO person_wallets
    (person_id, address, custom_key, custom_value, recipient_type, position, evidence, linked_at)
SELECT m.target_id, s.address, s.custom_key, s.custom_value,
       COALESCE(s.recipient_type, ''), m.position, 'user', s.saved_at
FROM saved_recipients s JOIN merged_saved m ON m.saved_id = s.id;
DROP TABLE merged_saved;
DELETE FROM saved_recipients;
",
    r"
ALTER TABLE change_sets ADD COLUMN person_id INTEGER REFERENCES people(id) ON DELETE SET NULL;
",
    // ADR 0105 item 8 and item 10: the time of the import and the time of
    // the removal of a pending file. A row from before gets the time of
    // this migration.
    r"
ALTER TABLE library_files ADD COLUMN imported_at INTEGER;
ALTER TABLE library_files ADD COLUMN removed_at INTEGER;
UPDATE library_files SET imported_at = CAST(strftime('%s', 'now') AS INTEGER);
",
    // ADR 0262 item 1: `library_root` becomes a path relative to the data
    // folder. SQL cannot do it. `run_migrations` does it after this entry.
    "SELECT 1;",
    // ADR 0110 items 37 and 38: a connected app has a key pair. Each app from
    // before gets the state `token` and no key. Its grants end. Studio removes
    // the wrappers from the grant vault files after this entry, in code,
    // because SQL cannot read a file. `connected_apps` is made again, because
    // SQLite cannot drop the column `token_hash` that has a UNIQUE rule.
    r"
CREATE TABLE connected_apps_new (
    -- AUTOINCREMENT: the ID of a removed app is never used again, because a
    -- grant vault file names a wrapper by app ID.
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    pubkey TEXT,
    state TEXT NOT NULL,
    code_hash TEXT,
    code_expires_at INTEGER,
    live_value_origin TEXT,
    last_used_at INTEGER,
    last_address TEXT,
    latest_event_at INTEGER
);
INSERT INTO connected_apps_new (id, name, created_at, state)
SELECT id, name, created_at, 'token' FROM connected_apps;
DROP TABLE connected_apps;
ALTER TABLE connected_apps_new RENAME TO connected_apps;
CREATE UNIQUE INDEX connected_apps_pubkey ON connected_apps (pubkey) WHERE pubkey IS NOT NULL;
CREATE UNIQUE INDEX connected_apps_code ON connected_apps (code_hash) WHERE code_hash IS NOT NULL;
CREATE TABLE app_events (
    event_id TEXT PRIMARY KEY,
    expires_at INTEGER NOT NULL
);
ALTER TABLE show_grants ADD COLUMN app_id INTEGER;
ALTER TABLE show_grants ADD COLUMN live_value_origin TEXT;
UPDATE show_grants SET ended_at = CAST(strftime('%s', 'now') AS INTEGER) WHERE ended_at IS NULL;
DELETE FROM draft_grants;
ALTER TABLE draft_grants ADD COLUMN app_id INTEGER;
ALTER TABLE grant_writes ADD COLUMN cause TEXT;
",
    // ADR 0112 item 7: a person keeps a usual group for a usual role. A
    // person from before gets an empty group.
    r"
ALTER TABLE people ADD COLUMN usual_group TEXT NOT NULL DEFAULT '';
",
    // ADR 0203 item 24: the user can dismiss the Lightning address of a
    // profile for one person. The address then does not come back for that
    // person.
    r"
CREATE TABLE person_address_dismissals (
    person_id INTEGER NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    address TEXT NOT NULL,
    dismissed_at INTEGER NOT NULL,
    PRIMARY KEY (person_id, address)
);
",
    // ADR 0203 item 6: the credit index keeps the places of each credit. A
    // credit from before has no places until the refill after this
    // migration.
    r"
ALTER TABLE feed_credits ADD COLUMN places TEXT NOT NULL DEFAULT '[]';
",
    // ADR 0126 item 19: the feed XML that stage 2 refused stays on the new
    // host as a placed file of the feed. The next write replaces it.
    r"
CREATE TABLE placed_feed_files (
    connector_id INTEGER NOT NULL REFERENCES connectors(id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    added_at INTEGER NOT NULL,
    PRIMARY KEY (connector_id, path)
);
",
    // ADR 0143: the payment index keeps the places of each recipient, as the
    // credit index does. A row from before has no places until the refill.
    r"
ALTER TABLE feed_recipients ADD COLUMN places TEXT NOT NULL DEFAULT '[]';
",
    // ADR 0148: a move keeps its old copies. A draft holds the operation
    // `hold`, and the write records each old copy.
    r"
CREATE TABLE draft_operations_new (
    id INTEGER PRIMARY KEY,
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('copy', 'delete', 'confirm', 'hold')),
    library_file_id INTEGER REFERENCES library_files(id) ON DELETE CASCADE,
    connector_id INTEGER NOT NULL REFERENCES connectors(id),
    path TEXT NOT NULL,
    added_at INTEGER NOT NULL,
    to_connector_id INTEGER REFERENCES connectors(id) ON DELETE SET NULL,
    wait_days INTEGER
);
INSERT INTO draft_operations_new
    (id, feed_id, kind, library_file_id, connector_id, path, added_at)
SELECT id, feed_id, kind, library_file_id, connector_id, path, added_at
FROM draft_operations;
DROP TABLE draft_operations;
ALTER TABLE draft_operations_new RENAME TO draft_operations;
CREATE TABLE old_copies (
    id INTEGER PRIMARY KEY,
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    connector_id INTEGER NOT NULL REFERENCES connectors(id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    to_connector_id INTEGER REFERENCES connectors(id) ON DELETE SET NULL,
    moved_at INTEGER NOT NULL,
    wait_days INTEGER NOT NULL,
    UNIQUE (feed_id, connector_id, path)
);
",
    r"
CREATE TABLE outside_checks (
    feed_id INTEGER PRIMARY KEY REFERENCES feeds(id) ON DELETE CASCADE,
    seen_sha TEXT,
    previous_sha TEXT,
    kept_sha TEXT,
    result_sha TEXT,
    changed INTEGER NOT NULL DEFAULT 0,
    moved_url TEXT
);
",
    // ADR 0203 item 6: a place keeps the number of its track, and a payment
    // place keeps its split. SQL cannot read a feed, so the migration has no
    // statement. The refill after the migrations writes the new places.
    "SELECT 1;",
    // ADR 0159 item 3: a read-only link of a person to an artist or label
    // page on Music Index. The row holds a public feed GUID and a title. It
    // holds no secret.
    r"
CREATE TABLE person_pages (
    person_id INTEGER NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    feed_guid TEXT NOT NULL,
    title TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (person_id, feed_guid)
);
",
    // ADR 0131: the delete of a feed file from its host. A draft holds the
    // mark `draft_feed_deletes`. The write records `feed_host_deletes`, so
    // that the feed can write its last copy back to the same address.
    r"
CREATE TABLE draft_feed_deletes (
    feed_id INTEGER PRIMARY KEY REFERENCES feeds(id) ON DELETE CASCADE,
    added_at INTEGER NOT NULL
);
CREATE TABLE feed_host_deletes (
    feed_id INTEGER PRIMARY KEY REFERENCES feeds(id) ON DELETE CASCADE,
    connector_id INTEGER NOT NULL REFERENCES connectors(id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    deleted_at INTEGER NOT NULL
);
",
    // ADR 0178 item 6: the mark of a feed move that replaces a different file
    // at the feed path. It holds what the user saw: the size, the GUID and
    // the title. A row with no size has no mark.
    r"
ALTER TABLE draft_feed_moves ADD COLUMN replace_size INTEGER;
ALTER TABLE draft_feed_moves ADD COLUMN replace_guid TEXT;
ALTER TABLE draft_feed_moves ADD COLUMN replace_title TEXT;
",
    // ADR 0180 item 17: each library file uses the default host of its
    // release. Its source address and each feed address stay unchanged.
    r"
UPDATE library_files SET connector_id = NULL;
",
    // ADR 0186 item 3: the time that a draft got its base file. A draft
    // from before this migration has no start time.
    r"
ALTER TABLE drafts ADD COLUMN started_at INTEGER;
",
    // ADR 0184 item 3: keep the last feed move that Studio completed.
    r"
CREATE TABLE written_feed_moves (
    feed_id INTEGER PRIMARY KEY REFERENCES feeds(id) ON DELETE CASCADE,
    from_url TEXT,
    moved_at INTEGER NOT NULL
);
",
    // ADR 0182 item 12: each person has a nickname that starts empty.
    r"
ALTER TABLE people ADD COLUMN nickname TEXT NOT NULL DEFAULT '';
",
    // ADR 0196 items 2 and 4: keep each picture and website with its source.
    r"
CREATE TABLE person_values (
    id INTEGER PRIMARY KEY,
    person_id INTEGER NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('picture', 'website')),
    value TEXT NOT NULL,
    source_guid TEXT,
    source_title TEXT,
    source_host TEXT,
    position INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    UNIQUE(person_id, kind, value)
);
INSERT INTO person_values (person_id, kind, value, position, created_at)
SELECT id, 'picture', img, 0, created_at FROM people WHERE img <> '';
INSERT INTO person_values (person_id, kind, value, position, created_at)
SELECT id, 'website', href, 0, created_at FROM people WHERE href <> '';
",
    r"
ALTER TABLE feeds ADD COLUMN release_kind TEXT;
",
    // ADR 0175 item 10: keep the time and the build date of the last write
    // of a feed.
    r"
CREATE TABLE feed_writes (
    feed_id INTEGER PRIMARY KEY REFERENCES feeds(id) ON DELETE CASCADE,
    written_at INTEGER NOT NULL,
    build_date INTEGER
);
",
    // ADR 0217 items 16 and 17: the undo data of the last merge of a person.
    r"
CREATE TABLE person_merge_undo (
    kept_id INTEGER PRIMARY KEY,
    other_id INTEGER NOT NULL,
    snapshot TEXT NOT NULL
);
",
    // ADR 0227 item 16: the last delete that the user can undo.
    r"
CREATE TABLE delete_undo (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    operation TEXT NOT NULL CHECK (operation IN ('person', 'feed')),
    snapshot TEXT NOT NULL
);
",
    // ADR 0261 items 20 and 21: the file host of the release before the
    // first move of a draft. NULL means that the draft kept no value, and 0
    // means that the release had no file host.
    r"
ALTER TABLE feeds ADD COLUMN files_connector_kept INTEGER;
",
    r"
CREATE TABLE kept_levels (
    upper_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    lower_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    PRIMARY KEY (upper_id, lower_id)
);
",
    // ADR 0261 item 21: a change set restores the media host state that it
    // changed, including a saved value from before the change set.
    r"
ALTER TABLE change_set_feeds ADD COLUMN before_files_connector_id INTEGER;
ALTER TABLE change_set_feeds ADD COLUMN before_files_connector_kept INTEGER;
",
    r"
UPDATE feeds SET files_connector_kept = NULL
WHERE files_connector_kept IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM draft_operations WHERE draft_operations.feed_id = feeds.id)
  AND NOT EXISTS (SELECT 1 FROM draft_feed_moves WHERE draft_feed_moves.feed_id = feeds.id);
",
    r"
ALTER TABLE feed_writes ADD COLUMN written_xml BLOB;
",
    r"
CREATE TABLE change_set_kept_levels (
    change_set_id INTEGER NOT NULL REFERENCES change_sets(id) ON DELETE CASCADE,
    upper_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    lower_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    was_present INTEGER NOT NULL,
    PRIMARY KEY (change_set_id, upper_id, lower_id)
);
",
    r"
ALTER TABLE feeds ADD COLUMN known_guid TEXT;
UPDATE feeds SET known_guid = podcast_guid
WHERE podcast_guid IS NOT NULL AND podcast_guid NOT LIKE 'pending-%';
",
    r"
CREATE TABLE catalog_steps (
    change_set_id INTEGER NOT NULL REFERENCES change_sets(id) ON DELETE CASCADE,
    step INTEGER NOT NULL,
    PRIMARY KEY (change_set_id, step)
);
CREATE TABLE catalog_step_feeds (
    change_set_id INTEGER NOT NULL,
    step INTEGER NOT NULL,
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    before_xml BLOB,
    before_base_xml BLOB,
    before_base_version TEXT,
    PRIMARY KEY (change_set_id, step, feed_id),
    FOREIGN KEY (change_set_id, step) REFERENCES catalog_steps(change_set_id, step) ON DELETE CASCADE
);
CREATE TABLE catalog_step_kept_levels (
    change_set_id INTEGER NOT NULL,
    step INTEGER NOT NULL,
    upper_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    lower_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    was_present INTEGER NOT NULL,
    PRIMARY KEY (change_set_id, step, upper_id, lower_id),
    FOREIGN KEY (change_set_id, step) REFERENCES catalog_steps(change_set_id, step) ON DELETE CASCADE
);
",
    // ADR 0276 item 3: a credit name has no Nostr key.
    r"
ALTER TABLE person_credit_names DROP COLUMN npub;
",
    // ADR 0196 item 9: a value from a Nostr profile keeps the npub of the
    // profile. The npub is public, so the column holds no secret (ADR 0108).
    r"
ALTER TABLE person_values ADD COLUMN source_npub TEXT;
",
    // ADR 0279 item 4: move credit websites into People, then remove them.
    r"
ALTER TABLE person_credit_names DROP COLUMN href;
",
    r"
ALTER TABLE feed_writes ADD COLUMN index_read_at INTEGER;
",
    r"
ALTER TABLE outside_checks ADD COLUMN folder_result TEXT;
",
    r"
CREATE TABLE manual_host_files (
    connector_id INTEGER NOT NULL REFERENCES connectors(id) ON DELETE CASCADE,
    library_file_id INTEGER NOT NULL,
    address TEXT NOT NULL,
    length INTEGER NOT NULL,
    media_type TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    PRIMARY KEY (connector_id, library_file_id)
);
",
    r"
CREATE TABLE manual_upload_sessions (
    feed_id INTEGER PRIMARY KEY,
    approved_diff_id TEXT NOT NULL,
    feed_xml BLOB NOT NULL,
    live_version TEXT,
    live_xml BLOB,
    rows_json TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);
",
    r"
CREATE TABLE manual_feed_addresses (
    feed_id INTEGER NOT NULL,
    address TEXT NOT NULL,
    PRIMARY KEY (feed_id, address)
);
",
    r"
ALTER TABLE feed_writes ADD COLUMN hide_written_at INTEGER;
",
    r"
CREATE TABLE outside_copies (
    feed_id INTEGER PRIMARY KEY,
    version TEXT NOT NULL,
    xml BLOB NOT NULL
);
CREATE TABLE outside_changes (
    id INTEGER PRIMARY KEY,
    feed_id INTEGER NOT NULL,
    earlier_xml BLOB,
    new_xml BLOB NOT NULL,
    writer TEXT,
    change_count INTEGER NOT NULL,
    recorded_at INTEGER NOT NULL
);
",
    r"
DROP TABLE IF EXISTS outside_changes;
DROP TABLE IF EXISTS outside_copies;
",
    r"
UPDATE show_grants SET ended_at = CAST(strftime('%s', 'now') AS INTEGER) WHERE ended_at IS NULL;
DELETE FROM draft_grants;
CREATE TABLE feed_grants (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    app_id INTEGER NOT NULL,
    live_value_origin TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    ended_at INTEGER,
    end_cause TEXT
);
INSERT INTO sqlite_sequence (name, seq) SELECT 'feed_grants', COALESCE(MAX(id), 0) FROM show_grants;
CREATE UNIQUE INDEX feed_grants_active ON feed_grants(feed_id, app_id) WHERE ended_at IS NULL;
ALTER TABLE grant_writes RENAME TO old_grant_writes;
CREATE TABLE grant_writes (
    id INTEGER PRIMARY KEY,
    grant_id INTEGER REFERENCES show_grants(id) ON DELETE CASCADE,
    feed_grant_id INTEGER REFERENCES feed_grants(id) ON DELETE CASCADE,
    item_guid TEXT,
    app_name TEXT NOT NULL,
    change TEXT NOT NULL,
    written_at INTEGER NOT NULL,
    cause TEXT
);
INSERT INTO grant_writes (id, grant_id, item_guid, app_name, change, written_at, cause)
SELECT w.id, w.grant_id, g.item_guid, w.app_name, w.change, w.written_at, w.cause
FROM old_grant_writes w JOIN show_grants g ON g.id = w.grant_id;
DROP TABLE old_grant_writes;
",
    r"
CREATE TABLE declined_links (
    page_guid TEXT NOT NULL,
    release_guid TEXT NOT NULL,
    kind TEXT NOT NULL,
    PRIMARY KEY (page_guid, release_guid, kind)
);
",
    r"
CREATE TABLE outgoing_links (
    page_guid TEXT NOT NULL,
    release_guid TEXT NOT NULL,
    kind TEXT NOT NULL,
    page_title TEXT NOT NULL,
    release_title TEXT NOT NULL,
    roles TEXT NOT NULL,
    requested_at INTEGER,
    requested_way TEXT,
    confirmed_at INTEGER,
    payload TEXT NOT NULL,
    PRIMARY KEY (page_guid, release_guid, kind)
);
",
    "CREATE TABLE library_file_paths (
         library_file_id INTEGER NOT NULL REFERENCES library_files(id) ON DELETE CASCADE,
         connector_id INTEGER NOT NULL REFERENCES connectors(id) ON DELETE CASCADE,
         path TEXT,
         deleted_source_url TEXT,
         PRIMARY KEY (library_file_id, connector_id),
         CHECK (path IS NOT NULL OR deleted_source_url IS NOT NULL)
     );
     ALTER TABLE uploads ADD COLUMN replaces TEXT;",
    "ALTER TABLE manual_host_files ADD COLUMN library_sha256 TEXT;",
    "ALTER TABLE connectors ADD COLUMN folder_layout TEXT;
     ALTER TABLE connectors ADD COLUMN found_layout TEXT;
     CREATE TABLE connector_layout_feeds (
         connector_id INTEGER NOT NULL REFERENCES connectors(id) ON DELETE CASCADE,
         feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
         pattern TEXT,
         PRIMARY KEY (connector_id, feed_id)
     );",
    "ALTER TABLE outside_checks ADD COLUMN seen_date INTEGER;
     ALTER TABLE outside_checks ADD COLUMN public_date INTEGER;
     ALTER TABLE outside_checks ADD COLUMN studio_date INTEGER;",
    "CREATE TABLE audio_replacements (
         feed_id INTEGER NOT NULL REFERENCES drafts(feed_id) ON DELETE CASCADE,
         library_file_id INTEGER NOT NULL REFERENCES library_files(id) ON DELETE CASCADE,
         connector_id INTEGER NOT NULL REFERENCES connectors(id) ON DELETE CASCADE,
         path TEXT NOT NULL,
         payload TEXT NOT NULL,
         PRIMARY KEY (feed_id, connector_id, path)
     );",
    "ALTER TABLE uploads RENAME TO uploads_before_host_target;
     CREATE TABLE uploads (
         id TEXT PRIMARY KEY,
         feed_id INTEGER,
         name TEXT NOT NULL,
         size INTEGER NOT NULL,
         replace TEXT,
         received TEXT NOT NULL,
         updated_at INTEGER NOT NULL,
         replaces TEXT,
         connector_id INTEGER REFERENCES connectors(id) ON DELETE CASCADE,
         path TEXT,
         CHECK ((feed_id IS NOT NULL AND connector_id IS NULL AND path IS NULL)
             OR (feed_id IS NULL AND connector_id IS NOT NULL AND path IS NOT NULL))
     );
     INSERT INTO uploads (id, feed_id, name, size, replace, received, updated_at, replaces)
         SELECT id, feed_id, name, size, replace, received, updated_at, replaces FROM uploads_before_host_target;
     DROP TABLE uploads_before_host_target;",
    "ALTER TABLE connectors ADD COLUMN last_test TEXT;",
    "ALTER TABLE connectors ADD COLUMN backup_folder TEXT;",
    "CREATE TABLE kept_guids (
         feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
         guid TEXT NOT NULL,
         held_address TEXT NOT NULL,
         PRIMARY KEY (feed_id, guid, held_address)
     );",
    // ADR 0375 item 13: `migrate_undo_ids` changes the undo tables.
    "",
    r"
ALTER TABLE feed_credits RENAME TO feed_credits_before_person_links;
CREATE TABLE feed_credits (
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    name TEXT NOT NULL DEFAULT '',
    role TEXT NOT NULL DEFAULT '',
    grp TEXT NOT NULL DEFAULT '',
    img TEXT NOT NULL DEFAULT '',
    href TEXT NOT NULL DEFAULT '',
    npub TEXT NOT NULL DEFAULT '',
    seen_at INTEGER NOT NULL,
    places TEXT NOT NULL DEFAULT '[]',
    feed_guid TEXT NOT NULL DEFAULT '',
    feed_url TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (feed_id, name, role, grp, href, npub, feed_guid, feed_url)
);
INSERT INTO feed_credits (feed_id, name, role, grp, img, href, npub, seen_at, places)
    SELECT feed_id, name, role, grp, img, href, npub, seen_at, places
    FROM feed_credits_before_person_links;
DROP TABLE feed_credits_before_person_links;

CREATE TABLE person_feeds (
    person_id INTEGER PRIMARY KEY REFERENCES people(id) ON DELETE CASCADE,
    feed_id INTEGER NOT NULL UNIQUE REFERENCES feeds(id) ON DELETE CASCADE,
    confirmation TEXT NOT NULL,
    confirmed_at INTEGER NOT NULL
);
CREATE TABLE declined_person_credits (
    person_id INTEGER NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
    declined_at INTEGER NOT NULL,
    PRIMARY KEY (person_id, feed_id)
);
",
    // ADR 0383 item 99: Undo compares the draft with the draft after the step.
    r"
ALTER TABLE catalog_step_feeds ADD COLUMN after_xml BLOB;
ALTER TABLE catalog_step_feeds ADD COLUMN after_base_xml BLOB;
",
    "ALTER TABLE change_set_feeds ADD COLUMN reopened INTEGER NOT NULL DEFAULT 0;",
    // ADR 0363 item 75: the partial files that Studio made. A file with the
    // old name `.{name}.part` gets no record, because it can be a user file.
    r"
CREATE TABLE download_parts (
    library_file_id INTEGER PRIMARY KEY REFERENCES library_files(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    source TEXT NOT NULL
);
",
    r"
ALTER TABLE change_sets ADD COLUMN last_catalog_step INTEGER NOT NULL DEFAULT 0;
ALTER TABLE change_sets ADD COLUMN undo_closed INTEGER NOT NULL DEFAULT 0;
WITH undo_snapshot AS (
    SELECT CASE WHEN json_valid(snapshot) THEN snapshot ELSE '{}' END AS snapshot
    FROM delete_undo WHERE id = 1
), undo_steps AS (
    SELECT CASE WHEN row.type = 'array' THEN row.value ->> 1 END AS step
    FROM undo_snapshot, json_each(snapshot, '$.catalog_step_feeds.rows') AS row
    UNION ALL
    SELECT CASE WHEN row.type = 'array' THEN row.value ->> 1 END AS step
    FROM undo_snapshot, json_each(snapshot, '$.catalog_step_kept_levels.rows') AS row
)
UPDATE change_sets SET
    last_catalog_step = MAX(
        COALESCE((SELECT MAX(step) FROM catalog_steps WHERE change_set_id = change_sets.id), 0),
        COALESCE((SELECT MAX(step) FROM undo_steps WHERE typeof(step) = 'integer'), 0)
    ),
    undo_closed = EXISTS (
        SELECT 1 FROM change_set_feeds WHERE change_set_id = change_sets.id
        AND (written_at IS NOT NULL OR reopened = 1)
    );
",
    "ALTER TABLE download_parts ADD COLUMN version TEXT;",
];

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct DownloadPart {
    pub(crate) name: String,
    pub(crate) source: String,
    pub(crate) version: Option<String>,
}

/// `root` as a relative path under `data_dir`, when it is a folder inside
/// it. The comparison also tries the resolved paths.
fn relative_to_data(data_dir: Option<&Path>, root: &Path) -> Option<String> {
    let data_dir = data_dir?;
    let plain = |relative: &Path| {
        let text = relative.to_str()?;
        (!text.is_empty()
            && relative
                .components()
                .all(|c| matches!(c, std::path::Component::Normal(_))))
        .then(|| text.to_owned())
    };
    if let Ok(relative) = root.strip_prefix(data_dir)
        && let Some(text) = plain(relative)
    {
        return Some(text);
    }
    let data = data_dir.canonicalize().ok()?;
    let root = root.canonicalize().ok()?;
    plain(root.strip_prefix(&data).ok()?)
}

/// The setting that holds the time that the mode `off` of ADR 0105 began.
const ASSETS_OFF_SINCE: &str = "assets_off_since";

/// The index in `MIGRATIONS` of the migration that makes the people. The
/// credit index is refilled after the migrations of a run (ADR 0203 item 6),
/// because SQL cannot read a feed.
#[cfg(test)]
const PEOPLE_MIGRATION: usize = 20;

/// The index in `MIGRATIONS` of the migration that makes `library_root`
/// relative (ADR 0262 item 1). SQL cannot read the data folder, so the
/// migration has no statement. Studio does the change after it, in code.
const RELATIVE_LIBRARY_MIGRATION: usize = 23;

/// The index in `MIGRATIONS` of the migration that gives a connected app a
/// key pair (ADR 0110 items 37 and 38). SQL cannot change a grant vault
/// file, so Studio removes the wrappers after it, in code.
const APP_KEYS_MIGRATION: usize = 24;

/// The index of the migration that moves keys out of credit names.
const PERSON_NOSTR_KEYS_MIGRATION: usize = 53;
/// The index of the migration that removes credit name websites (ADR 0279 item 4).
const CREDIT_NAME_WEBSITES_MIGRATION: usize = 55;

/// The index of the migration that reserves each ID of the undo tables (ADR 0375 item 13).
const UNDO_IDS_MIGRATION: usize = 76;

/// The index in `MIGRATIONS` of the migration that adds the places of each
/// credit (ADR 0203 item 6). A run that applies it refills the credit index
/// from the library copies (ADR 0203 item 6).
#[cfg(test)]
const CREDIT_PLACES_MIGRATION: usize = 27;

/// The index in `MIGRATIONS` of the migration that adds the places of each
/// recipient (ADR 0143). A run that applies it refills the payment index.
#[cfg(test)]
const RECIPIENT_PLACES_MIGRATION: usize = 29;

/// The index in `MIGRATIONS` of the migration that adds the number and the
/// split to each place (ADR 0203 item 6). A run that applies it refills the
/// credit index and the payment index from the library copies.
const PLACE_NUMBERS_MIGRATION: usize = 32;

/// The index in `MIGRATIONS` of the migration that adds the feed link of each
/// credit. A run that applies it refills the credit index.
const CREDIT_LINKS_MIGRATION: usize = 77;

/// The setting that tells that the refill of the credit index is open. Its
/// value tells if the refill also replaces the recipients.
const CREDIT_REFILL: &str = "credit_refill";

/// The index in `MIGRATIONS` of the migration that clears the host of each
/// library file (ADR 0180 item 17).
#[cfg(test)]
const FILE_HOST_MIGRATION: usize = 36;

/// The destination of an upload in parts
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UploadTarget {
    /// A feed import.
    Feed(FeedId),
    /// A file host path with no feed.
    Host {
        /// The file host ID.
        connector: ConnectorId,
        /// The path on the file host.
        path: String,
    },
}

/// One feed of a Catalog step (ADR 0383 item 99).
pub(crate) struct CatalogStepFeed {
    /// The feed.
    pub(crate) feed: FeedId,
    /// The draft before the step, or none when the step started the draft.
    pub(crate) before: Option<DraftRow>,
    /// The bytes of the draft and of its base after the step. A step of a
    /// schema before version 79 has none.
    pub(crate) after: Option<(Vec<u8>, Vec<u8>)>,
}

/// An upload in parts that is not finished (ADR 0059 item 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadRow {
    /// The random ID, as hexadecimal text.
    pub id: String,
    /// The destination that receives the file.
    pub target: UploadTarget,
    /// The file name that the user selected.
    pub name: String,
    /// The size of the full file in bytes.
    pub size: u64,
    /// `Some` when the file replaces the bytes of a track (ADR 0040 item 3).
    pub replace: Option<String>,
    /// The address of the file that this upload replaces.
    pub replaces: Option<String>,
    /// The numbers of the parts that Studio has, from small to large.
    pub received: Vec<u32>,
    /// The Unix time of the start, or of the last new part.
    pub updated_at: u64,
}

/// The schema version that this code writes.
pub const SCHEMA_VERSION: usize = MIGRATIONS.len();

/// The selected audio bytes and the file that they replace (ADR 0351).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct AudioReplacement {
    pub file: LibraryFileId,
    pub connector: ConnectorId,
    pub path: String,
    pub address: String,
    pub stamp: String,
    pub guid: String,
    pub old_file: Option<LibraryFileId>,
    pub local_name: String,
}

/// The kind of a [`CollectionError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CollectionErrorKind {
    /// The row does not exist.
    NotFound,
    /// Other rows use the row, so it cannot go out.
    InUse,
    /// The collection refuses the sent value.
    Invalid,
    /// The value is a link of a different person already.
    Conflict,
    /// SQLite failed, or the schema is not known.
    Database,
}

/// An error from the collection database.
#[derive(Debug)]
pub struct CollectionError {
    kind: CollectionErrorKind,
    message: Message,
    address: Option<AddressRefusal>,
    change_set_id: Option<i64>,
}

/// The field of a person that has an address that is not correct, and the
/// repair when one exists (ADR 0245 item 9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddressRefusal {
    /// The name of the field: `img`, `href`, `pictures` or `websites`.
    pub field: String,
    /// The text with `https://` added, when that gives a correct address.
    pub repair: Option<String>,
}

impl CollectionError {
    fn new(message: impl Into<Message>) -> Self {
        Self::with_kind(CollectionErrorKind::Database, message)
    }

    pub(crate) fn with_kind(kind: CollectionErrorKind, message: impl Into<Message>) -> Self {
        Self {
            kind,
            message: message.into(),
            address: None,
            change_set_id: None,
        }
    }

    pub(crate) fn person_feed_in_changes(id: i64) -> Self {
        let mut error = Self::with_kind(
            CollectionErrorKind::Conflict,
            text::message("error-person-feed-in-changes", &[]),
        );
        error.change_set_id = Some(id);
        error
    }

    /// The change set that stops the removal of a person feed.
    #[must_use]
    pub fn change_set_id(&self) -> Option<i64> {
        self.change_set_id
    }

    /// An error for an address of a person that is not correct (ADR 0245
    /// item 9). The kind is `Invalid`.
    pub(crate) fn bad_address(
        message: impl Into<Message>,
        field: &str,
        repair: Option<String>,
    ) -> Self {
        Self {
            kind: CollectionErrorKind::Invalid,
            message: message.into(),
            change_set_id: None,
            address: Some(AddressRefusal {
                field: field.to_owned(),
                repair,
            }),
        }
    }

    /// The field and the repair of an address that is not correct (ADR 0245
    /// item 9). Other errors give `None`.
    #[must_use]
    pub fn address_refusal(&self) -> Option<&AddressRefusal> {
        self.address.as_ref()
    }

    /// An error for a value that the collection refuses.
    pub(crate) fn invalid(message: impl Into<Message>) -> Self {
        Self::with_kind(CollectionErrorKind::Invalid, message)
    }

    /// The message, with the text that the UI shows when it has one.
    #[must_use]
    pub fn message(&self) -> Message {
        self.message.clone()
    }

    /// The kind of the error.
    #[must_use]
    pub fn kind(&self) -> CollectionErrorKind {
        self.kind
    }
}

impl fmt::Display for CollectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message.fmt(f)
    }
}

impl std::error::Error for CollectionError {}

impl From<rusqlite::Error> for CollectionError {
    fn from(error: rusqlite::Error) -> Self {
        Self::new(error.to_string())
    }
}

/// The ID of a connector in the collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ConnectorId(pub i64);

/// The ID of a feed in the collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FeedId(pub i64);

/// The ID of a snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct SnapshotId(pub i64);

/// The ID of a library file in the collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LibraryFileId(pub i64);

/// The ID of a draft operation in the collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct DraftOperationId(pub i64);

/// A connector as the collection keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConnectorRow {
    /// The ID.
    pub id: ConnectorId,
    /// The connector kind, such as `local`.
    pub kind: String,
    /// A name that the user gives.
    pub name: String,
    /// The configuration as JSON. It contains no secret.
    pub config: String,
    /// The ID of the vault record that holds the secret, if there is one.
    pub secret_ref: Option<String>,
}

impl ConnectorRow {
    /// The name to show. The default name of a temporary area is a text, and
    /// each other name shows as stored.
    #[must_use]
    pub fn shown_name(&self, language: text::Language) -> String {
        if self.kind == crate::connector::TEMPORARY_KIND {
            DefaultName::TemporaryArea.shown(&self.name, language)
        } else {
            self.name.clone()
        }
    }
}

/// A role of a publisher feed (ADR 0082 item 1). The variants are in the
/// sequence of musicindex ADR 0097 R-ROLE-1, so a sort gives that sequence
/// (ADR 0083 item 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PublisherRole {
    /// The publisher feed of an artist.
    Artist,
    /// The publisher feed of a label.
    Label,
    /// A hosting service.
    Hosting,
    /// The publisher feed of a person who makes playlists (musicindex ADR
    /// 0081 R-CURATOR-1).
    Curator,
    /// A producer.
    Producer,
    /// A host.
    Host,
    /// An author.
    Author,
    /// A network.
    Network,
    /// A sponsor.
    Sponsor,
}

impl PublisherRole {
    /// The nine roles, in their sequence (musicindex ADR 0081 R-CURATOR-1
    /// item 1).
    pub const ALL: [Self; 9] = [
        Self::Artist,
        Self::Label,
        Self::Hosting,
        Self::Curator,
        Self::Producer,
        Self::Host,
        Self::Author,
        Self::Network,
        Self::Sponsor,
    ];

    /// The text of the role in the collection and in the `rel` of a link.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Artist => "artist",
            Self::Label => "label",
            Self::Host => "host",
            Self::Author => "author",
            Self::Producer => "producer",
            Self::Network => "network",
            Self::Hosting => "hosting",
            Self::Curator => "curator",
            Self::Sponsor => "sponsor",
        }
    }

    /// The role for its text. Gives none for another text.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.as_str() == text)
    }
}

/// The known and other roles of a publisher feed (ADR 0358).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PublisherRoles {
    /// The known roles in their specified sequence.
    pub known: Vec<PublisherRole>,
    /// The other roles in alphabetical sequence.
    pub other: Vec<String>,
}

impl PublisherRoles {
    pub(crate) fn from_words(words: impl IntoIterator<Item = String>) -> Self {
        let mut roles = Self::default();
        for word in words {
            if let Some(role) = PublisherRole::parse(&word) {
                roles.known.push(role);
            } else {
                roles.other.push(word);
            }
        }
        roles.known.sort_unstable();
        roles.known.dedup();
        roles.other.sort_unstable();
        roles.other.dedup();
        roles
    }

    /// Read a stored set or a link attribute.
    #[must_use]
    pub fn from_rel(text: &str) -> Self {
        Self::from_words(musicindex_publisher::roles::rel_set(text))
    }

    /// Give the known roles first and the other roles in alphabetical sequence.
    pub fn words(&self) -> impl Iterator<Item = &str> {
        self.known
            .iter()
            .map(|role| role.as_str())
            .chain(self.other.iter().map(String::as_str))
    }

    /// True when the set has no role.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.known.is_empty() && self.other.is_empty()
    }
}

/// Give only the known roles of a link.
#[must_use]
pub fn roles_from_rel(text: &str) -> Vec<PublisherRole> {
    PublisherRoles::from_rel(text).known
}

/// Give only the known roles of a publisher feed.
#[must_use]
pub fn inferred_roles(feed: &Feed) -> Vec<PublisherRole> {
    inferred_roles_with(feed, |item| {
        matches!(item.medium.as_deref(), Some("music" | "musicL"))
    })
    .known
}

/// Give the known and other roles that the release links of a publisher
/// feed give (ADR 0358 item 6).
#[must_use]
pub fn inferred_role_set(feed: &Feed) -> PublisherRoles {
    inferred_roles_with(feed, |item| {
        matches!(item.medium.as_deref(), Some("music" | "musicL"))
    })
}

/// Infer the set from links selected by the caller (ADR 0246 item 2).
#[must_use]
pub(crate) fn inferred_roles_with(
    feed: &Feed,
    is_release_link: impl Fn(&crate::feed::RemoteItem) -> bool,
) -> PublisherRoles {
    PublisherRoles::from_words(
        feed.remote_items
            .iter()
            .filter(|item| is_release_link(item))
            .filter_map(|item| item.rel.as_deref())
            .flat_map(musicindex_publisher::roles::rel_set),
    )
}

/// Write the known roles in their sequence.
#[must_use]
pub fn rel_of(roles: &[PublisherRole]) -> String {
    crate::publisher::rel_with_other_words(roles, &[])
}

/// The record of the check for a change from outside (ADR 0259). The module
/// `outside` owns the rules.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OutsideRow {
    /// The SHA-256 of the last file that Studio read or wrote.
    pub seen_sha: Option<String>,
    /// The build date of the last file that Studio read or wrote, as Unix seconds.
    pub seen_date: Option<i64>,
    /// The public build date of the changed result, as Unix seconds.
    pub public_date: Option<i64>,
    /// The Studio build date of the changed result, as Unix seconds.
    pub studio_date: Option<i64>,
    /// The SHA-256 of the file before a write. A public address can give it
    /// for a short time after the write.
    pub previous_sha: Option<String>,
    /// The SHA-256 of the file that "Keep This File Host" hides.
    pub kept_sha: Option<String>,
    /// The SHA-256 of the file of the current result.
    pub result_sha: Option<String>,
    /// True when the last check found a change.
    pub changed: bool,
    /// The new address when the last check found a move.
    pub moved_url: Option<String>,
    /// The result of the last comparison with the folder address.
    pub folder_result: Option<String>,
}

/// The last write of a feed (ADR 0175 item 10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeedWrite {
    /// The first time Music Index confirmed the write, in seconds after the Unix epoch.
    pub index_read_at: Option<i64>,
    /// The time of the write, in seconds after the Unix epoch.
    pub written_at: i64,
    /// The `lastBuildDate` of the written file, in seconds after the Unix
    /// epoch. It is none when the file has no date that Studio can read.
    pub build_date: Option<i64>,
    /// The time of the write that first hid the feed, when it remains hidden.
    pub hide_written_at: Option<i64>,
}

/// The last feed move that Studio completed (ADR 0184 item 3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WrittenFeedMove {
    /// The feed address before the move.
    pub from_url: Option<String>,
    /// The time of the move, in seconds after the Unix epoch.
    pub moved_at: i64,
}

/// A feed as the collection keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FeedRow {
    /// The ID.
    pub id: FeedId,
    /// The public address of the feed (ADR 0021).
    pub public_url: Option<String>,
    /// The source of the public address.
    pub address_source: Option<AddressSource>,
    /// Each address of a different source that is different from the public
    /// address (ADR 0021 items 3 and 4).
    pub address_differences: Vec<Address>,
    /// True when the last outside check read the same bytes at the feed
    /// address and at the folder address (ADR 0291 item 20).
    pub folder_agrees: bool,
    /// The value of `itunes:new-feed-url` in the file that Studio last read or
    /// wrote, also when it names the public address (ADR 0021 item 4).
    pub new_feed_url: Option<String>,
    /// The connector that writes the feed. `None` means read-only.
    pub connector_id: Option<ConnectorId>,
    /// The path of the feed file in the connector.
    pub path: Option<String>,
    /// True when Studio deleted the feed file from its host.
    pub host_deleted: bool,
    /// `podcast:guid`, from the last read.
    pub podcast_guid: Option<String>,
    /// The feed GUID that the user has accepted (ADR 0249 item 1).
    pub known_guid: Option<String>,
    /// The title, from the last read.
    pub title: Option<String>,
    /// `podcast:medium`, from the last read.
    pub medium: Option<String>,
    /// The kind kept for a music release (ADR 0256 item 10).
    pub release_kind: Option<String>,
    /// The version marker from the last read or write.
    pub last_version: Option<Version>,
    /// The release folder of the feed in the library (ADR 0036 item 4).
    pub folder: Option<String>,
    /// The default host of the files of the release. `None` means that
    /// the write pipeline still decides a default elsewhere (ADR 0036
    /// item 4 and item 8).
    pub files_connector_id: Option<ConnectorId>,
    /// The roles of a publisher feed, in their sequence (ADR 0082 item 1).
    /// Empty for a feed that has no recorded role.
    pub publisher_roles: Vec<PublisherRole>,
    /// The other roles of a publisher feed, in alphabetical sequence.
    #[serde(skip)]
    pub other_roles: Vec<String>,
    /// True when the user or a link confirmed the roles. False when Studio
    /// inferred them from the feed (ADR 0082 items 4 and 5).
    pub roles_confirmed: bool,
    /// The time that the feed joined the collection, in seconds since the
    /// Unix epoch. A feed that joins later has a greater or equal value.
    pub added_at: i64,
}

impl FeedRow {
    /// Give the full role set of the feed.
    #[must_use]
    pub fn role_set(&self) -> PublisherRoles {
        PublisherRoles {
            known: self.publisher_roles.clone(),
            other: self.other_roles.clone(),
        }
    }
}

/// The move of the feed XML to a different host, in the draft of a feed
/// (ADR 0204 item 16).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftFeedMove {
    /// The new host of the feed XML.
    pub connector_id: ConnectorId,
    /// The path of the feed XML on the new host.
    pub path: String,
    /// The different file that the user chose to replace at the path
    /// (ADR 0178 item 6).
    pub replace: Option<FileMark>,
}

/// What the user saw of a file that a feed move replaces: its title when it
/// is a feed, its `podcast:guid` when it has one, and its size in bytes
/// (ADR 0178 item 6).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct FileMark {
    /// The title of the file when it is a feed.
    pub title: Option<String>,
    /// The `podcast:guid` of the file when it has one.
    pub guid: Option<String>,
    /// The size of the file in bytes.
    pub size: u64,
}

/// A draft of a feed (ADR 0007).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftRow {
    /// The version of the live file when the draft started. `None` means
    /// that the file did not exist.
    pub base_version: Option<Version>,
    /// The bytes of the live file when the draft started.
    pub base_xml: Vec<u8>,
    /// The bytes of the draft.
    pub draft_xml: Vec<u8>,
}

/// The facts of a snapshot, without its bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SnapshotInfo {
    /// The ID.
    pub id: SnapshotId,
    /// The version of the file in the snapshot.
    pub version: Version,
    /// The time of the snapshot, in seconds after the Unix epoch.
    pub taken_at: i64,
}

/// A file that an import keeps in the data folder, until the write puts it
/// on the host (ADR 0026 item 5, ADR 0032 items 10 and 11).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DraftFile {
    /// The path of the file in the release folder.
    pub path: String,
    /// The size of the file, in bytes.
    pub size: u64,
    /// The media type, such as `audio/mpeg`.
    pub media_type: String,
    /// The SHA-256 of the file, as the name of its copy in the data folder.
    pub sha256: String,
}

/// A kept path of a library file on one file host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryFilePath {
    /// The library file.
    pub library_file_id: LibraryFileId,
    /// The file host.
    pub connector_id: ConnectorId,
    /// The path on the file host.
    pub path: String,
}

/// A file of a release folder in the library (ADR 0036 item 4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LibraryFile {
    /// The ID.
    pub id: LibraryFileId,
    /// The feed of the release.
    pub feed_id: FeedId,
    /// The path of the file in the release folder.
    pub path: String,
    /// The size of the file, in bytes.
    pub size: u64,
    /// The SHA-256 of the file. `None` for a remote file, whose bytes
    /// are not in the library (ADR 0204 item 1).
    pub sha256: Option<String>,
    /// The media type, such as `audio/mpeg`.
    pub media_type: String,
    /// True when the bytes of the file are in the library.
    pub local: bool,
    /// The address that the file came from, when Studio knows one.
    pub source_url: Option<String>,
    /// The time that Studio added the row, in seconds after the Unix
    /// epoch.
    pub added_at: i64,
    /// The size and the modification time of the file in the library,
    /// as `{size}-{mtime_ns}`. `None` for a remote file, and for a row
    /// from before schema version 6 (ADR 0204 item 13).
    pub stamp: Option<String>,
    /// The time of the import, an upload `finish` or a replacement, in
    /// seconds after the Unix epoch. A row from before the migration has
    /// the time of the migration (ADR 0105 item 8).
    pub imported_at: i64,
    /// The time that Studio removed the bytes of a pending file at the end
    /// of its 7 days (ADR 0105 item 10). `None` for each other file.
    pub removed_at: Option<i64>,
}

/// A file address recorded for a manual host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualHostFile {
    /// The number of bytes in the verified file.
    pub size: u64,
    /// The result of the last check of the library file.
    pub matches: Option<bool>,
    /// The library file ID.
    pub library_file_id: LibraryFileId,
    /// The address that Studio checked.
    pub address: String,
}

/// The saved upload session for a manual file host (ADR 0293 items 13 to 24).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualUploadSession {
    /// The feed that owns the session.
    pub feed_id: FeedId,
    /// The diff that the user approved for the feed row.
    pub approved_diff_id: String,
    /// The exact feed bytes of the approved diff.
    pub feed_xml: Vec<u8>,
    /// The version of the live feed that the session checked.
    pub live_version: Option<Version>,
    /// The live bytes that the session read, when a feed already existed.
    pub live_xml: Option<Vec<u8>>,
    /// The rows and their checked addresses, as JSON.
    pub rows_json: String,
    /// The time of the last session change.
    pub updated_at: i64,
}

/// A download that is not complete (ADR 0204 item 9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DownloadRow {
    /// The library file that Studio downloads.
    pub library_file_id: LibraryFileId,
    /// `queued`, or `failed` with a message.
    pub state: String,
    /// The reason of a failure.
    pub message: Option<String>,
    /// The time that the download came into the queue, in seconds after
    /// the Unix epoch.
    pub added_at: i64,
}

/// A file that Studio saw on a host, kept in the inventory (ADR 0036 item
/// 4 and item 6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HostFile {
    /// The host.
    pub connector_id: ConnectorId,
    /// The path of the file on the host.
    pub path: String,
    /// The size of the file, in bytes.
    pub size: u64,
    /// The stamp of the file from the host list. The column has the name
    /// `version`.
    pub stamp: Stamp,
    /// The SHA-256 of the file, when Studio read it. Studio reads it only
    /// when the size agrees with a library file (ADR 0036 item 6).
    pub sha256: Option<String>,
    /// The time that Studio last saw the file, in seconds after the Unix
    /// epoch.
    pub seen_at: i64,
}

/// The kind of a [`DraftOperation`] (ADR 0036 item 4 and item 12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DraftOperationKind {
    /// Copy a library file to a host.
    Copy,
    /// Delete a file from a host.
    Delete,
    /// Make sure that the host gives a file that an earlier write put
    /// there (ADR 0043 item 9).
    Confirm,
    /// Keep the old copy of a moved file, and record it at the write
    /// (ADR 0148 item 7).
    Hold,
}

impl DraftOperationKind {
    /// The text of the kind in the collection.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Copy => "copy",
            Self::Delete => "delete",
            Self::Confirm => "confirm",
            Self::Hold => "hold",
        }
    }

    /// The kind for its text in the collection.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "copy" => Some(Self::Copy),
            "delete" => Some(Self::Delete),
            "confirm" => Some(Self::Confirm),
            "hold" => Some(Self::Hold),
            _ => None,
        }
    }
}

/// A host operation that the user started in a draft: a copy of a
/// library file to a host, or a deletion of a host file (ADR 0036 item 4
/// and item 12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DraftOperation {
    /// The ID.
    pub id: DraftOperationId,
    /// The feed of the draft.
    pub feed_id: FeedId,
    /// The kind of operation.
    pub kind: DraftOperationKind,
    /// The library file to copy. `None` for a deletion.
    pub library_file_id: Option<LibraryFileId>,
    /// The host.
    pub connector_id: ConnectorId,
    /// The path of the file on the host.
    pub path: String,
    /// The time that the user started the operation, in seconds after
    /// the Unix epoch.
    pub added_at: i64,
    /// The new file host of a hold.
    pub to_connector_id: Option<ConnectorId>,
    /// The waiting time of a hold, in days.
    pub wait_days: Option<u32>,
}

/// The old copy of a moved file, from the write until the user reviews its
/// deletion or keeps the file (ADR 0148 item 7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OldCopy {
    /// The ID of the record.
    pub id: i64,
    /// The feed of the move.
    pub feed_id: FeedId,
    /// The file host that keeps the old copy.
    pub connector_id: ConnectorId,
    /// The path of the old copy.
    pub path: String,
    /// The file host of the new copy. `None` after the removal of that
    /// file host.
    pub to_connector_id: Option<ConnectorId>,
    /// The time of the write, in seconds after the Unix epoch.
    pub moved_at: i64,
    /// The waiting time that the user selected.
    pub wait_days: u32,
}

/// A recipient that the collection knows, from a feed that Studio read, or
/// from a save by the user (ADR 0207).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KnownRecipient {
    /// The name, from the most recent read or save.
    pub name: Option<String>,
    /// The recipient type, from the most recent read or save.
    pub recipient_type: Option<String>,
    /// The payment address.
    pub address: String,
    /// `customKey`, when the recipient has one.
    pub custom_key: Option<String>,
    /// `customValue`, when the recipient has one.
    pub custom_value: Option<String>,
    /// The number of feeds of the collection that have this recipient.
    pub feeds: usize,
    /// The ID of the saved recipient row, when the user saved it.
    pub saved_id: Option<i64>,
}

/// The collection database.
pub struct Collection {
    db: Connection,
    /// The rules of a server that holds no assets. `None` means that the
    /// workspace holds assets (ADR 0105 item 1).
    asset_rules: Option<AssetRules>,
    /// The folder of the collection file. A relative `library_root` is
    /// relative to it (ADR 0262 item 1). `None` for a collection in memory.
    data_dir: Option<PathBuf>,
}

/// The counts of an account (ADR 0262 items 4 and 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct AccountCounts {
    /// The feeds in the collection.
    pub feeds: u64,
    /// The feeds with a draft.
    pub drafts: u64,
    /// The versions that Studio kept (the snapshots).
    pub versions: u64,
    /// The people.
    pub people: u64,
}

/// The rules of a workspace that holds no assets (ADR 0105). A workspace
/// that holds assets has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetRules {
    /// The folder of the temporary files of a copy and a move (ADR 0105
    /// item 6).
    pub incoming: std::path::PathBuf,
}

impl fmt::Debug for Collection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Collection").finish_non_exhaustive()
    }
}

/// The columns and the table of an announcement query.
const ANNOUNCEMENT_COLUMNS: &str = "SELECT id, feed_id, url, podping, state, attempts, created_at,
     next_at, finished_at, last_error FROM announcements";

/// The result of one attempt to send an announcement.
#[derive(Debug, Clone, Copy)]
pub struct AnnouncementAttempt<'a> {
    /// The new state.
    pub state: AnnouncementState,
    /// The number of attempts, with this one.
    pub attempts: u32,
    /// The time of the next attempt.
    pub next_at: i64,
    /// The time of the end, for `sent` and `failed`.
    pub finished_at: Option<i64>,
    /// The error text, for a failed attempt.
    pub error: Option<&'a str>,
}

fn announcement_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Announcement> {
    let state: String = r.get(4)?;
    Ok(Announcement {
        id: r.get(0)?,
        feed_id: FeedId(r.get(1)?),
        url: r.get(2)?,
        podping: r.get(3)?,
        state: AnnouncementState::from_name(&state).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                4,
                rusqlite::types::Type::Text,
                format!("announcement state {state:?}").into(),
            )
        })?,
        attempts: r.get(5)?,
        created_at: r.get(6)?,
        next_at: r.get(7)?,
        finished_at: r.get(8)?,
        last_error: r.get(9)?,
    })
}

/// The time now, in seconds after the Unix epoch.
#[must_use]
pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

type ForeignKeyViolation = (String, Option<i64>, String, i64);

fn foreign_key_violations(db: &Connection) -> rusqlite::Result<HashSet<ForeignKeyViolation>> {
    db.prepare("PRAGMA foreign_key_check")?
        .query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?
        .collect()
}

/// Make each ID column of the undo tables `AUTOINCREMENT` (ADR 0375 item 13).
///
/// SQLite cannot change a key column in place, so each table is made again. `migrate` sets
/// `foreign_keys` to off before this step.
fn migrate_undo_ids(tx: &rusqlite::Transaction<'_>) -> Result<(), CollectionError> {
    // A different row can already have an ID of these records. No page shows their
    // undo steps after a restart, so no person loses a step.
    tx.execute("DELETE FROM delete_undo", [])?;
    tx.execute("DELETE FROM person_merge_undo", [])?;
    let before = foreign_key_violations(tx)?;
    for table in crate::people::delete_undo_tables() {
        let sql: Option<String> = tx
            .query_row(
                "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [table],
                |row| row.get(0),
            )
            .optional()?;
        let Some((_, columns)) = sql.as_deref().and_then(|sql| sql.split_once('(')) else {
            continue;
        };
        // The Studio schema declares each eligible ID first, with this spelling.
        let Some(rest) = columns.trim_start().strip_prefix("id INTEGER PRIMARY KEY,") else {
            continue;
        };
        let mut schema = tx.prepare(
            "SELECT sql FROM sqlite_master
             WHERE tbl_name = ?1 AND type IN ('index', 'trigger') AND sql IS NOT NULL
             ORDER BY rowid",
        )?;
        let objects = schema
            .query_map([table], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        tx.execute(
            &format!(
                "CREATE TABLE studio_undo_id_new (id INTEGER PRIMARY KEY AUTOINCREMENT,{rest}"
            ),
            [],
        )?;
        tx.execute(
            &format!("INSERT INTO studio_undo_id_new SELECT * FROM \"{table}\""),
            [],
        )?;
        tx.execute(&format!("DROP TABLE \"{table}\""), [])?;
        tx.execute(
            &format!("ALTER TABLE studio_undo_id_new RENAME TO \"{table}\""),
            [],
        )?;
        for object in objects {
            tx.execute(&object, [])?;
        }
        tx.execute("DELETE FROM sqlite_sequence WHERE name = ?1", [table])?;
        tx.execute(
            &format!(
                "INSERT INTO sqlite_sequence (name, seq)
                 SELECT ?1, COALESCE(MAX(id), 0) FROM \"{table}\""
            ),
            [table],
        )?;
    }
    let after = foreign_key_violations(tx)?;
    if let Some((table, rowid, parent, _)) = after.difference(&before).next() {
        return Err(CollectionError::new(format!(
            "The ID migration broke a reference from {table} row {rowid:?} to {parent}."
        )));
    }
    Ok(())
}

impl Collection {
    /// Open a collection file, and make or migrate its schema.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when the file cannot be opened, or when it
    /// has a schema version newer than this code.
    pub fn open(path: &Path) -> Result<Self, CollectionError> {
        let data_dir = path
            .parent()
            .map(Path::to_path_buf)
            .filter(|dir| !dir.as_os_str().is_empty())
            .or_else(|| Some(PathBuf::from(".")));
        Self::prepare(Connection::open(path)?, data_dir)
    }

    /// Open a collection in memory, for tests and previews.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn open_in_memory() -> Result<Self, CollectionError> {
        Self::prepare(Connection::open_in_memory()?, None)
    }

    fn prepare(db: Connection, data_dir: Option<PathBuf>) -> Result<Self, CollectionError> {
        db.pragma_update(None, "foreign_keys", true)?;
        let mut collection = Self {
            db,
            asset_rules: None,
            data_dir,
        };
        collection.migrate()?;
        Ok(collection)
    }

    /// The schema version of the database.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn schema_version(&self) -> Result<usize, CollectionError> {
        let version: i64 = self
            .db
            .pragma_query_value(None, "user_version", |r| r.get(0))?;
        usize::try_from(version).map_err(|_| CollectionError::new("the schema version is negative"))
    }

    fn migrate(&mut self) -> Result<(), CollectionError> {
        let current = self.schema_version()?;
        if current > SCHEMA_VERSION {
            return Err(CollectionError::new(format!(
                "the collection has schema version {current}, and this Studio knows only {SCHEMA_VERSION}"
            )));
        }
        // A migration can drop a table that other tables refer to. With
        // foreign keys on, the drop would delete the rows that cascade.
        // The pragma has no effect inside a transaction, so set it here.
        self.db.pragma_update(None, "foreign_keys", false)?;
        let result = self.run_migrations(current);
        self.db.pragma_update(None, "foreign_keys", true)?;
        result
    }

    fn run_migrations(&mut self, current: usize) -> Result<(), CollectionError> {
        for (index, migration) in MIGRATIONS.iter().enumerate().skip(current) {
            let tx = self.db.transaction()?;
            if index == PERSON_NOSTR_KEYS_MIGRATION {
                crate::people::migrate_credit_name_keys(&tx)?;
            }
            if index == CREDIT_NAME_WEBSITES_MIGRATION {
                crate::people::migrate_credit_name_websites(&tx)?;
            }
            tx.execute_batch(migration)?;
            if index == UNDO_IDS_MIGRATION {
                migrate_undo_ids(&tx)?;
            }
            let version = i64::try_from(index + 1)
                .map_err(|_| CollectionError::new("too many migrations"))?;
            // The first of the two migrations keeps its value, because its refill does more.
            if matches!(index, PLACE_NUMBERS_MIGRATION | CREDIT_LINKS_MIGRATION) {
                let recipients = Value::Bool(index == PLACE_NUMBERS_MIGRATION);
                tx.execute(
                    "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)",
                    params![CREDIT_REFILL, recipients.to_string()],
                )?;
            }
            tx.pragma_update(None, "user_version", version)?;
            tx.commit()?;
            if index == RELATIVE_LIBRARY_MIGRATION {
                self.relativize_library_root()?;
            }
            if index == APP_KEYS_MIGRATION {
                self.remove_all_grant_wrappers();
            }
        }
        // The refill writes the places of each credit and of each recipient.
        // It runs after the last migration of this run. PLACE_NUMBERS_MIGRATION
        // is after the two migrations that add the places (ADR 0203 item 6,
        // ADR 0143 item 4). CREDIT_LINKS_MIGRATION adds the link of each credit,
        // and it leaves the recipients as they are (ADR 0335 item 2).
        // A setting keeps the open refill until the refill is complete, so that
        // a stopped start does not lose it.
        if let Some(recipients) = self.setting(CREDIT_REFILL)? {
            self.refill_credits(recipients == Value::Bool(true))?;
        }
        if current < 70 {
            for host in self.connectors()? {
                crate::host_layout::detect(self, host.id)?;
            }
        }
        Ok(())
    }

    /// The library folder, from the setting `library_root`. A relative
    /// setting is relative to the data folder (ADR 0262 item 1).
    ///
    /// A relative setting with a segment other than a plain name is
    /// refused, because an imported collection is not trusted.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails, when the setting is
    /// not text, or when a relative setting is not safe.
    pub fn library_root(&self) -> Result<Option<PathBuf>, CollectionError> {
        let Some(value) = self.setting("library_root")? else {
            return Ok(None);
        };
        let text = value
            .as_str()
            .ok_or_else(|| CollectionError::new("the library_root setting is not a string"))?;
        let path = Path::new(text);
        if path.is_absolute() {
            return Ok(Some(path.to_path_buf()));
        }
        let plain = !text.is_empty()
            && path
                .components()
                .all(|c| matches!(c, std::path::Component::Normal(_)));
        if !plain {
            return Err(CollectionError::new(
                "ADR 0262 item 1: a relative library_root must hold plain folder names only",
            ));
        }
        Ok(Some(match &self.data_dir {
            Some(dir) => dir.join(path),
            None => path.to_path_buf(),
        }))
    }

    /// The text that Studio stores for `root` as `library_root`: a path
    /// relative to the data folder when `root` is in it, else `root` as it
    /// is (ADR 0262 item 1).
    #[must_use]
    pub fn library_root_setting(&self, root: &Path) -> String {
        relative_to_data(self.data_dir.as_deref(), root)
            .unwrap_or_else(|| root.to_string_lossy().into_owned())
    }

    /// Remove each app wrapper from each grant vault file in the data
    /// folder (ADR 0110 items 37 and 38). After the migration of the apps,
    /// no app has a key that Studio accepts, so no wrapper is of use. An
    /// error for one file does not stop the others: the grants have ended,
    /// and the next sync of the grant vaults removes the file.
    fn remove_all_grant_wrappers(&self) {
        let Some(dir) = self.data_dir.as_ref().map(|dir| dir.join("grants")) else {
            return;
        };
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|ext| ext != "json") {
                continue;
            }
            let Ok(mut file) = crate::vault::VaultFile::load(&path) else {
                continue;
            };
            let ids = file.app_ids();
            if ids.is_empty() {
                continue;
            }
            for id in ids {
                file.remove_app_wrapper(id);
            }
            if let Err(error) = file.save(&path) {
                eprintln!("studio: a grant vault file did not change at the migration: {error}");
            }
        }
    }

    /// Change an absolute `library_root` in the data folder to a relative
    /// path. A path outside the data folder stays as it is.
    fn relativize_library_root(&self) -> Result<(), CollectionError> {
        let Some(Value::String(text)) = self.setting("library_root")? else {
            return Ok(());
        };
        if !Path::new(&text).is_absolute() {
            return Ok(());
        }
        if let Some(relative) = relative_to_data(self.data_dir.as_deref(), Path::new(&text)) {
            self.set_setting("library_root", &Value::String(relative))?;
        }
        Ok(())
    }

    /// Replace the `feed_credits` rows of each feed that has a copy of its last
    /// recorded version (ADR 0203 item 6). Other feeds keep their rows, because
    /// an older copy can have credits that the feed does not have now. With
    /// `recipients`, the function also replaces the `feed_recipients` rows, and
    /// it uses a library copy when no copy has the recorded version.
    fn refill_credits(&mut self, recipients: bool) -> Result<(), CollectionError> {
        let library = self
            .library_root()?
            .filter(|root| root.is_dir())
            .and_then(|root| Library::open(root).ok());
        let rows = self.feeds()?;
        let tx = self.db.unchecked_transaction()?;
        for row in rows {
            let feed = crate::pipeline::public_comparison_base(self, library.as_ref(), &row)?
                .or_else(|| {
                    library
                        .as_ref()
                        .filter(|_| recipients)
                        .and_then(|library| library_copy(library, &row))
                });
            if let Some(feed) = feed {
                put_credits(&tx, row.id, feed.credit_places())?;
                if recipients {
                    put_recipients(&tx, row.id, feed.recipient_places())?;
                }
            }
        }
        tx.execute("DELETE FROM settings WHERE key = ?1", [CREDIT_REFILL])?;
        tx.commit()?;
        Ok(())
    }

    /// Each stored keysend lookup (ADR 0207 item 35).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn keysend_lookups(&self) -> Result<Vec<Lookup>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT address, pubkey, custom_key, custom_value, status, checked_at
             FROM keysend_lookups ORDER BY address",
        )?;
        let rows = statement.query_map([], |r| {
            let custom_key: String = r.get(2)?;
            let custom_value: String = r.get(3)?;
            let status: String = r.get(4)?;
            Ok(Lookup {
                address: r.get(0)?,
                pubkey: r.get(1)?,
                custom_key: Some(custom_key).filter(|t| !t.is_empty()),
                custom_value: Some(custom_value).filter(|t| !t.is_empty()),
                status: LookupStatus::parse(&status).unwrap_or(LookupStatus::Failed),
                checked_at: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Insert or replace the keysend lookup of an address.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_keysend_lookup(&self, lookup: &Lookup) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT OR REPLACE INTO keysend_lookups
             (address, pubkey, custom_key, custom_value, status, checked_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                lookup.address,
                lookup.pubkey,
                lookup.custom_key.as_deref().unwrap_or(""),
                lookup.custom_value.as_deref().unwrap_or(""),
                lookup.status.as_str(),
                lookup.checked_at
            ],
        )?;
        Ok(())
    }

    /// Change only the check time of a stored keysend lookup.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn touch_keysend_lookup(
        &self,
        address: &str,
        checked_at: i64,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE keysend_lookups SET checked_at = ?2 WHERE address = ?1",
            params![address, checked_at],
        )?;
        Ok(())
    }

    /// Record or remove a declined link without changing a feed.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_link_declined(
        &self,
        page: &str,
        release: &str,
        kind: &str,
        declined: bool,
    ) -> Result<(), CollectionError> {
        if declined {
            self.db.execute(
                "INSERT OR IGNORE INTO declined_links VALUES (?1, ?2, ?3)",
                params![page, release, kind],
            )?;
        } else {
            self.db.execute(
                "DELETE FROM declined_links WHERE page_guid=?1 AND release_guid=?2 AND kind=?3",
                params![page, release, kind],
            )?;
        }
        Ok(())
    }

    /// Give the declined state of one link.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn link_declined(
        &self,
        page: &str,
        release: &str,
        kind: &str,
    ) -> Result<bool, CollectionError> {
        Ok(self.db.query_row("SELECT EXISTS(SELECT 1 FROM declined_links WHERE page_guid=?1 AND release_guid=?2 AND kind=?3)", params![page, release, kind], |row| row.get(0))?)
    }

    pub(crate) fn set_keep_guid(
        &self,
        id: FeedId,
        guid: &str,
        held_address: &str,
        keep: bool,
    ) -> Result<(), CollectionError> {
        if keep {
            self.db.execute(
                "INSERT OR IGNORE INTO kept_guids (feed_id, guid, held_address) VALUES (?1, ?2, ?3)",
                params![id.0, guid, held_address],
            )?;
        } else {
            self.db.execute(
                "DELETE FROM kept_guids WHERE feed_id=?1 AND guid=?2 AND held_address=?3",
                params![id.0, guid, held_address],
            )?;
        }
        Ok(())
    }

    pub(crate) fn keeps_guid(
        &self,
        id: FeedId,
        guid: &str,
        held_address: &str,
    ) -> Result<bool, CollectionError> {
        Ok(self.db.query_row(
            "SELECT EXISTS(SELECT 1 FROM kept_guids WHERE feed_id=?1 AND guid=?2 AND held_address=?3)",
            params![id.0, guid, held_address],
            |row| row.get(0),
        )?)
    }

    pub(crate) fn outgoing_links(
        &self,
    ) -> Result<Vec<crate::inbox::OutgoingLink>, CollectionError> {
        let mut statement = self.db.prepare("SELECT payload, requested_at, requested_way, confirmed_at FROM outgoing_links ORDER BY page_guid, release_guid, kind")?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
            ))
        })?;
        rows.map(|row| {
            let (payload, requested_at, requested_way, confirmed_at) = row?;
            let mut link: crate::inbox::OutgoingLink = serde_json::from_str(&payload)
                .map_err(|error| CollectionError::new(error.to_string()))?;
            link.requested_at = requested_at;
            link.requested_way = requested_way;
            link.confirmed_at = confirmed_at;
            Ok(link)
        })
        .collect()
    }

    pub(crate) fn save_outgoing_link(
        &self,
        link: &crate::inbox::OutgoingLink,
    ) -> Result<(), CollectionError> {
        let payload =
            serde_json::to_string(link).map_err(|error| CollectionError::new(error.to_string()))?;
        let roles = serde_json::to_string(&link.roles)
            .map_err(|error| CollectionError::new(error.to_string()))?;
        self.db.execute("INSERT INTO outgoing_links (page_guid, release_guid, kind, page_title, release_title, roles, requested_at, requested_way, confirmed_at, payload) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10) ON CONFLICT(page_guid,release_guid,kind) DO UPDATE SET page_title=excluded.page_title, release_title=excluded.release_title, roles=excluded.roles, requested_at=excluded.requested_at, requested_way=excluded.requested_way, confirmed_at=excluded.confirmed_at, payload=excluded.payload",
            params![link.key.page_guid, link.key.release_guid, link.key.kind.as_str(), link.page.title, link.release.title, roles, link.requested_at, link.requested_way, link.confirmed_at, payload])?;
        Ok(())
    }

    pub(crate) fn delete_outgoing_link(
        &self,
        key: &crate::inbox::LinkKey,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "DELETE FROM outgoing_links WHERE page_guid=?1 AND release_guid=?2 AND kind=?3",
            params![key.page_guid, key.release_guid, key.kind.as_str()],
        )?;
        Ok(())
    }

    /// A setting value, or `None` when it is not set (ADR 0036 item 1).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails, or when the stored
    /// value is not valid JSON.
    pub fn setting(&self, key: &str) -> Result<Option<Value>, CollectionError> {
        let text: Option<String> = self
            .db
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| {
                r.get(0)
            })
            .optional()?;
        text.map(|text| {
            serde_json::from_str(&text)
                .map_err(|e| CollectionError::new(format!("setting {key:?}: {e}")))
        })
        .transpose()
    }

    /// Keep a setting value (ADR 0036 item 1).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_setting(&self, key: &str, value: &Value) -> Result<(), CollectionError> {
        let text = value.to_string();
        self.db.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = ?2",
            params![key, text],
        )?;
        Ok(())
    }

    /// Add a connector. The configuration must contain no secret.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn add_connector(
        &self,
        kind: &str,
        name: &str,
        config: &str,
        secret_ref: Option<&str>,
    ) -> Result<ConnectorId, CollectionError> {
        self.add_connector_with_test(kind, name, config, secret_ref, None)
    }

    /// Add the host and the test result in one insert.
    ///
    /// # Errors
    ///
    /// Gives a collection error when SQLite fails.
    pub fn add_connector_with_test(
        &self,
        kind: &str,
        name: &str,
        config: &str,
        secret_ref: Option<&str>,
        test: Option<&crate::host_test::HostTest>,
    ) -> Result<ConnectorId, CollectionError> {
        let last_test = test.map(encode_host_test).transpose()?;
        self.feed_creation_transaction(|| {
            self.db.execute(
                "INSERT INTO connectors (kind, name, config, secret_ref, created_at, last_test)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![kind, name, config, secret_ref, now(), last_test],
            )?;
            let id = ConnectorId(self.db.last_insert_rowid());
            crate::address::link_host_feeds(self, id)?;
            crate::host_layout::detect(self, id)?;
            Ok(id)
        })
    }

    /// Give the date and results of the last test.
    ///
    /// # Errors
    ///
    /// Gives a collection error when the record cannot be read.
    pub fn connector_test(
        &self,
        id: ConnectorId,
    ) -> Result<Option<crate::host_test::HostTest>, CollectionError> {
        let text: Option<String> = self.db.query_row(
            "SELECT last_test FROM connectors WHERE id = ?1",
            [id.0],
            |row| row.get(0),
        )?;
        text.map(|text| {
            serde_json::from_str(&text).map_err(|error| CollectionError::new(error.to_string()))
        })
        .transpose()
    }

    /// Replace the last test of a host.
    ///
    /// # Errors
    ///
    /// Gives a collection error when the record cannot be written.
    pub fn set_connector_test(
        &self,
        id: ConnectorId,
        test: &crate::host_test::HostTest,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE connectors SET last_test = ?2 WHERE id = ?1",
            params![id.0, encode_host_test(test)?],
        )?;
        Ok(())
    }

    /// A different library file holds the host path
    ///
    /// # Errors
    /// Gives a collection error when SQLite fails.
    pub fn host_path_reserved(
        &self,
        host: ConnectorId,
        path: &str,
        file: LibraryFileId,
        sha: &str,
    ) -> Result<bool, CollectionError> {
        Ok(self.db.query_row("SELECT EXISTS (
            SELECT 1 FROM library_file_paths p JOIN library_files f ON f.id = p.library_file_id
            WHERE p.connector_id = ?1 AND p.path = ?2 AND f.id != ?3 AND f.sha256 IS NOT ?4
            UNION ALL SELECT 1 FROM draft_operations p JOIN library_files f ON f.id = p.library_file_id
            WHERE p.connector_id = ?1 AND p.path = ?2 AND f.id != ?3 AND f.sha256 IS NOT ?4 AND p.kind IN ('copy', 'confirm'))",
            params![host.0, path, file.0, sha], |r| r.get(0))?)
    }

    /// Record the folder pattern of one feed on its file host
    ///
    /// # Errors
    /// Gives a collection error when SQLite fails.
    pub(crate) fn put_host_feed_pattern(
        &self,
        host: ConnectorId,
        feed: FeedId,
        pattern: Option<&str>,
    ) -> Result<(), CollectionError> {
        self.db.execute("INSERT INTO connector_layout_feeds (connector_id, feed_id, pattern) VALUES (?1, ?2, ?3)
            ON CONFLICT(connector_id, feed_id) DO UPDATE SET pattern = excluded.pattern", params![host.0, feed.0, pattern])?;
        Ok(())
    }

    /// The folder patterns recorded for the feeds that are on this host
    ///
    /// # Errors
    /// Gives a collection error when SQLite fails.
    pub(crate) fn host_feed_patterns(
        &self,
        host: ConnectorId,
    ) -> Result<Vec<(FeedId, Option<String>)>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT p.feed_id, p.pattern FROM connector_layout_feeds p
            JOIN feeds f ON f.id = p.feed_id WHERE p.connector_id = ?1 AND f.connector_id = ?1",
        )?;
        let rows = statement.query_map([host.0], |row| Ok((FeedId(row.get(0)?), row.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The different folder patterns of feeds on one host
    ///
    /// # Errors
    /// Gives a collection error when SQLite fails.
    pub(crate) fn host_patterns(&self, host: ConnectorId) -> Result<Vec<String>, CollectionError> {
        let mut statement = self.db.prepare("SELECT DISTINCT p.pattern FROM connector_layout_feeds p
            JOIN feeds f ON f.id = p.feed_id WHERE p.connector_id = ?1 AND f.connector_id = ?1 AND p.pattern IS NOT NULL")?;
        let rows = statement.query_map([host.0], |row| row.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The selected layout and the last detected layout of a file host
    ///
    /// # Errors
    /// Gives a collection error when SQLite fails.
    pub fn host_layout_values(
        &self,
        id: ConnectorId,
    ) -> Result<(Option<String>, Option<String>), CollectionError> {
        Ok(self.db.query_row(
            "SELECT folder_layout, found_layout FROM connectors WHERE id = ?1",
            [id.0],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?)
    }

    /// Record the selected layout or the detected layout
    ///
    /// # Errors
    /// Gives a collection error when SQLite fails.
    pub fn set_host_layout_value(
        &self,
        id: ConnectorId,
        value: &str,
        selected: bool,
    ) -> Result<(), CollectionError> {
        let sql = if selected {
            "UPDATE connectors SET folder_layout = ?2 WHERE id = ?1"
        } else {
            "UPDATE connectors SET found_layout = ?2 WHERE id = ?1"
        };
        self.db.execute(sql, params![id.0, value])?;
        Ok(())
    }

    /// Restore the layout selection before a discarded change set
    ///
    /// # Errors
    /// Gives a collection error when SQLite fails.
    pub fn restore_host_layout_value(
        &self,
        id: ConnectorId,
        value: Option<&str>,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE connectors SET folder_layout = ?2 WHERE id = ?1",
            params![id.0, value],
        )?;
        Ok(())
    }

    /// One connector.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when the connector does not exist.
    pub fn connector(&self, id: ConnectorId) -> Result<ConnectorRow, CollectionError> {
        self.db
            .query_row(
                "SELECT id, kind, name, config, secret_ref FROM connectors WHERE id = ?1",
                [id.0],
                connector_row,
            )
            .optional()?
            .ok_or_else(|| {
                CollectionError::with_kind(
                    CollectionErrorKind::NotFound,
                    format!("connector {} does not exist", id.0),
                )
            })
    }

    /// All connectors.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn connectors(&self) -> Result<Vec<ConnectorRow>, CollectionError> {
        let mut statement = self
            .db
            .prepare("SELECT id, kind, name, config, secret_ref FROM connectors ORDER BY id")?;
        let rows = statement.query_map([], connector_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Add a feed. A feed with no connector is read-only.
    ///
    /// `read_url` is the address where Studio read the feed, after each
    /// redirect (ADR 0021 source 1).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn add_feed(
        &mut self,
        read_url: Option<&str>,
        connector: Option<(ConnectorId, &str)>,
    ) -> Result<FeedId, CollectionError> {
        self.feed_creation_transaction(|| self.add_feed_in_creation(read_url, connector))
    }

    pub(crate) fn add_feed_in_creation(
        &self,
        read_url: Option<&str>,
        connector: Option<(ConnectorId, &str)>,
    ) -> Result<FeedId, CollectionError> {
        let matched = match (connector, read_url) {
            (None, Some(url)) => crate::address::feed_address_match(self, url, None, None)?,
            _ => None,
        };
        let connector =
            connector.or_else(|| matched.as_ref().map(|(id, path)| (*id, path.as_str())));
        self.db.execute(
            "INSERT INTO feeds (connector_id, path, created_at) VALUES (?1, ?2, ?3)",
            params![
                connector.map(|(c, _)| c.0),
                connector.map(|(_, p)| p),
                now()
            ],
        )?;
        let id = FeedId(self.db.last_insert_rowid());
        // SQLite can give the ID of a removed feed again. The new feed does
        // not get the upload package, the held announcement, the address
        // move or the waiting announcement of that feed.
        for key in [
            "folder_upload_",
            "manual_upload_",
            "folder_announcement_",
            "host_address_move_",
            "hide_announce_",
        ] {
            self.db.execute(
                "DELETE FROM settings WHERE key = ?1",
                [format!("{key}{}", id.0)],
            )?;
        }
        self.set_address(id, AddressSource::Read, read_url)?;
        Ok(id)
    }

    /// Put the title and the medium of a new feed into its row, before
    /// Studio ever reads or writes its file. The tree and the editor can
    /// then show the feed before its first write (ADR 0032 item 7).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_new_feed(
        &self,
        id: FeedId,
        title: &str,
        medium: &str,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE feeds SET title = ?2, medium = ?3 WHERE id = ?1",
            params![id.0, title, medium],
        )?;
        Ok(())
    }

    /// Store the feed GUID that the user has accepted (ADR 0249 item 1).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_known_guid(&self, id: FeedId, guid: &str) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE feeds SET known_guid = ?2 WHERE id = ?1",
            params![id.0, guid],
        )?;
        Ok(())
    }

    /// Record the roles of a publisher feed, and whether they are confirmed
    /// (ADR 0082 items 2 and 5). An empty set removes the roles.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_publisher_roles(
        &self,
        id: FeedId,
        roles: &[PublisherRole],
        confirmed: bool,
    ) -> Result<(), CollectionError> {
        let other = self.feed(id)?.other_roles;
        self.set_publisher_role_set(id, roles, &other, confirmed)
    }

    /// Save the full role set and its confirmation state.
    ///
    /// # Errors
    /// Gives a collection error when SQLite fails.
    pub(crate) fn set_publisher_role_set(
        &self,
        id: FeedId,
        known: &[PublisherRole],
        other: &[String],
        confirmed: bool,
    ) -> Result<(), CollectionError> {
        let text = crate::publisher::rel_with_other_words(known, other);
        let text = (!text.is_empty()).then_some(text);
        self.db.execute(
            "UPDATE feeds SET publisher_roles = ?2, roles_confirmed = ?3 WHERE id = ?1",
            params![id.0, text, confirmed && text.is_some()],
        )?;
        Ok(())
    }

    /// Keep the kind of a music release without changing its draft.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_release_kind(&self, id: FeedId, kind: Option<&str>) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE feeds SET release_kind = ?2 WHERE id = ?1",
            params![id.0, kind],
        )?;
        Ok(())
    }

    /// Keep the address that one source gives for a feed, or remove it with
    /// `None`. The public address then comes from the first source that
    /// gives one (ADR 0021).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_address(
        &self,
        id: FeedId,
        source: AddressSource,
        url: Option<&str>,
    ) -> Result<(), CollectionError> {
        if !self.db.is_autocommit() {
            put_address(&self.db, id, source, url)?;
            return choose_address(&self.db, id);
        }
        let tx = self.db.unchecked_transaction()?;
        put_address(&tx, id, source, url)?;
        choose_address(&tx, id)?;
        tx.commit()?;
        Ok(())
    }

    /// One feed.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when the feed does not exist.
    pub fn feed(&self, id: FeedId) -> Result<FeedRow, CollectionError> {
        let mut row = self
            .db
            .query_row(&format!("{FEED_SELECT} WHERE id = ?1"), [id.0], feed_row)
            .optional()?
            .ok_or_else(|| {
                CollectionError::with_kind(
                    CollectionErrorKind::NotFound,
                    format!("feed {} does not exist", id.0),
                )
            })?;
        fill_addresses(&self.db, &mut row)?;
        row.host_deleted = self.feed_host_delete(id)?.is_some();
        Ok(row)
    }

    /// Record the last feed move that Studio completed.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn record_written_feed_move(
        &self,
        feed: FeedId,
        from_url: Option<&str>,
        moved_at: i64,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO written_feed_moves (feed_id, from_url, moved_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT (feed_id) DO UPDATE SET from_url = ?2, moved_at = ?3",
            params![feed.0, from_url, moved_at],
        )?;
        Ok(())
    }

    /// Give the last feed move that Studio completed.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn written_feed_move(
        &self,
        feed: FeedId,
    ) -> Result<Option<WrittenFeedMove>, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT from_url, moved_at FROM written_feed_moves WHERE feed_id = ?1",
                [feed.0],
                |row| {
                    Ok(WrittenFeedMove {
                        from_url: row.get(0)?,
                        moved_at: row.get(1)?,
                    })
                },
            )
            .optional()?)
    }

    /// Record the last write of a feed (ADR 0175 item 10).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn record_feed_write(
        &self,
        feed: FeedId,
        written_at: i64,
        build_date: Option<i64>,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO feed_writes (feed_id, written_at, build_date)
             VALUES (?1, ?2, ?3)
             ON CONFLICT (feed_id) DO UPDATE SET written_at = ?2, build_date = ?3, index_read_at = NULL",
            params![feed.0, written_at, build_date],
        )?;
        Ok(())
    }

    /// Set the time of the write that hid a feed, or clear it.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_hide_written_at(
        &self,
        feed: FeedId,
        written_at: Option<i64>,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE feed_writes SET hide_written_at = ?2 WHERE feed_id = ?1",
            params![feed.0, written_at],
        )?;
        Ok(())
    }

    /// Record the first confirmation from Music Index for the current write.
    ///
    /// An answer for an older write changes nothing.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn mark_feed_write_index_read(
        &self,
        feed: FeedId,
        written_at: i64,
        index_read_at: i64,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE feed_writes SET index_read_at = ?3
             WHERE feed_id = ?1 AND written_at = ?2 AND index_read_at IS NULL",
            params![feed.0, written_at, index_read_at],
        )?;
        Ok(())
    }

    /// Keep the bytes of the last write of a feed. A feed with no release
    /// folder has no library copy, so these bytes are its written copy
    /// (ADR 0234 item 7). Call it after [`Self::record_feed_write`].
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn record_written_xml(&self, feed: FeedId, bytes: &[u8]) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE feed_writes SET written_xml = ?2 WHERE feed_id = ?1",
            params![feed.0, bytes],
        )?;
        Ok(())
    }

    /// Give the bytes of the last write of a feed, when Studio kept them.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn written_xml(&self, feed: FeedId) -> Result<Option<Vec<u8>>, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT written_xml FROM feed_writes WHERE feed_id = ?1",
                [feed.0],
                |row| row.get::<_, Option<Vec<u8>>>(0),
            )
            .optional()?
            .flatten())
    }

    /// Give the last write of a feed.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn feed_write(&self, feed: FeedId) -> Result<Option<FeedWrite>, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT written_at, build_date, index_read_at, hide_written_at FROM feed_writes WHERE feed_id = ?1",
                [feed.0],
                |row| {
                    Ok(FeedWrite {
                        written_at: row.get(0)?,
                        build_date: row.get(1)?,
                        index_read_at: row.get(2)?,
                        hide_written_at: row.get(3)?,
                    })
                },
            )
            .optional()?)
    }

    /// The counts that the export and the import show (ADR 0262 items 4
    /// and 5).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn account_counts(&self) -> Result<AccountCounts, CollectionError> {
        let count = |table: &str| -> Result<u64, CollectionError> {
            let n: i64 = self
                .db
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))?;
            Ok(u64::try_from(n).unwrap_or(0))
        };
        Ok(AccountCounts {
            feeds: count("feeds")?,
            drafts: count("drafts")?,
            versions: count("snapshots")?,
            people: count("people")?,
        })
    }

    /// Replace the whole content of this collection with the collection
    /// file at `source` (ADR 0262 item 9). The source is opened first, so
    /// that an older schema migrates. The settings of this collection that
    /// belong to the process, such as the asset rules, stay.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when the source cannot be opened or
    /// SQLite fails. After an error, this collection can hold part of the
    /// source.
    pub fn replace_from(&mut self, source: &Path) -> Result<(), CollectionError> {
        drop(Self::open(source)?);
        self.db.restore(
            rusqlite::MAIN_DB,
            source,
            None::<fn(rusqlite::backup::Progress)>,
        )?;
        self.db.pragma_update(None, "foreign_keys", true)?;
        Ok(())
    }

    /// All feeds.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn feeds(&self) -> Result<Vec<FeedRow>, CollectionError> {
        let mut statement = self.db.prepare(&format!("{FEED_SELECT} ORDER BY id"))?;
        let mut rows: Vec<FeedRow> = statement
            .query_map([], feed_row)?
            .collect::<Result<_, _>>()?;
        for row in &mut rows {
            fill_addresses(&self.db, row)?;
        }
        let deleted: std::collections::HashSet<i64> = self
            .db
            .prepare("SELECT feed_id FROM feed_host_deletes")?
            .query_map([], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        for row in &mut rows {
            row.host_deleted = deleted.contains(&row.id.0);
        }
        Ok(rows)
    }

    /// Groups of feed IDs with the same real podcast GUID
    ///
    /// Groups follow the first feed ID. Empty and pending GUIDs have no group.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn same_guid_groups(&self) -> Result<Vec<Vec<FeedId>>, CollectionError> {
        let mut groups: Vec<Vec<FeedId>> = Vec::new();
        let mut positions = HashMap::new();
        for row in self.feeds()? {
            let Some(guid) = row.podcast_guid else {
                continue;
            };
            let guid = guid.trim().to_ascii_lowercase();
            if guid.is_empty() || guid.starts_with("pending-") {
                continue;
            }
            let next = groups.len();
            let position = *positions.entry(guid).or_insert(next);
            if position == next {
                groups.push(Vec::new());
            }
            groups[position].push(row.id);
        }
        groups.retain(|group| group.len() > 1);
        Ok(groups)
    }

    /// Keep the facts of a feed after a read or a write: its identity, its
    /// title, its version, the GUID of each item (ADR 0008), and the
    /// addresses that the feed gives for itself (ADR 0021).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn record_state(
        &mut self,
        id: FeedId,
        feed: &Feed,
        version: &Version,
    ) -> Result<(), CollectionError> {
        let before = self.feed(id)?;
        let tx = self.db.transaction()?;
        tx.execute(
            "UPDATE feeds SET podcast_guid = ?2, title = ?3, medium = ?4, last_version = ?5, last_read_at = ?6 WHERE id = ?1",
            params![
                id.0,
                feed.podcast_guid,
                feed.title,
                feed.medium,
                version.as_str(),
                now()
            ],
        )?;
        if let Some(guid) = feed
            .podcast_guid
            .as_deref()
            .filter(|guid| !guid.starts_with("pending-"))
        {
            tx.execute(
                "UPDATE feeds SET known_guid = ?2 WHERE id = ?1 AND known_guid IS NULL",
                params![id.0, guid],
            )?;
        }
        tx.execute("DELETE FROM feed_items WHERE feed_id = ?1", [id.0])?;
        for (position, item) in (0_i64..).zip(feed.items.iter()) {
            let Some(guid) = &item.guid else { continue };
            tx.execute(
                "INSERT INTO feed_items (feed_id, position, guid, title) VALUES (?1, ?2, ?3, ?4)",
                params![id.0, position, guid, item.title],
            )?;
        }
        put_address(&tx, id, AddressSource::SelfLink, feed.self_url())?;
        put_address(
            &tx,
            id,
            AddressSource::NewFeedUrl,
            feed.new_feed_url.as_deref(),
        )?;
        choose_address(&tx, id)?;
        put_recipients(&tx, id, feed.recipient_places())?;
        put_credits(&tx, id, feed.credit_places())?;
        // A publisher feed with no confirmed roles gets the roles that its
        // links give (ADR 0082 item 4).
        if feed.medium.as_deref() == Some("publisher") {
            let roles = inferred_roles_with(feed, |item| {
                matches!(item.medium.as_deref(), Some("music" | "musicL"))
            });
            let roles = crate::publisher::rel_with_other_words(&roles.known, &roles.other);
            tx.execute(
                "UPDATE feeds SET publisher_roles = NULLIF(?2, '') WHERE id = ?1 AND roles_confirmed = 0",
                params![id.0, roles],
            )?;
        }
        tx.commit()?;
        if before.last_version.is_none()
            && before.connector_id.is_none()
            && !before.host_deleted
            && self.draft_feed_move(id)?.is_none()
            && let Some(url) = self.feed(id)?.public_url
            && let Some((host, path)) = crate::address::feed_address_match(
                self,
                &url,
                feed.podcast_guid.as_deref(),
                Some(id),
            )?
        {
            self.put_feed_connector(id, host, &path)?;
        }
        if let Some(host) = self.feed(id)?.connector_id {
            crate::host_layout::detect_with_model(self, host, Some((id, feed)))?;
        }
        Ok(())
    }

    /// The item GUIDs of a feed, in feed sequence.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn item_guids(&self, id: FeedId) -> Result<Vec<String>, CollectionError> {
        let mut statement = self
            .db
            .prepare("SELECT guid FROM feed_items WHERE feed_id = ?1 ORDER BY position")?;
        let rows = statement.query_map([id.0], |r| r.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The GUID and the title of each item of a feed, in feed sequence.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn item_titles(
        &self,
        id: FeedId,
    ) -> Result<Vec<(String, Option<String>)>, CollectionError> {
        let mut statement = self
            .db
            .prepare("SELECT guid, title FROM feed_items WHERE feed_id = ?1 ORDER BY position")?;
        let rows = statement.query_map([id.0], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The draft of a feed.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn draft(&self, id: FeedId) -> Result<Option<DraftRow>, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT base_version, base_xml, draft_xml FROM drafts WHERE feed_id = ?1",
                [id.0],
                |r| {
                    Ok(DraftRow {
                        base_version: r.get::<_, Option<String>>(0)?.map(Version::new),
                        base_xml: r.get(1)?,
                        draft_xml: r.get(2)?,
                    })
                },
            )
            .optional()?)
    }

    /// The Unix time that the draft of a feed got its base file (ADR 0186
    /// item 3). `None` when the feed has no draft, or the draft is from
    /// before this time was kept.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn draft_started_at(&self, id: FeedId) -> Result<Option<i64>, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT started_at FROM drafts WHERE feed_id = ?1",
                [id.0],
                |r| r.get::<_, Option<i64>>(0),
            )
            .optional()?
            .flatten())
    }

    /// Keep the move of the feed XML in the draft of a feed. A move that
    /// is there already is replaced (ADR 0204 item 16).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_draft_feed_move(
        &self,
        feed: FeedId,
        connector: ConnectorId,
        path: &str,
        replace: Option<&FileMark>,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO draft_feed_moves
                 (feed_id, connector_id, path, added_at, replace_size, replace_guid, replace_title)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (feed_id) DO UPDATE SET connector_id = ?2, path = ?3, added_at = ?4,
                 replace_size = ?5, replace_guid = ?6, replace_title = ?7",
            params![
                feed.0,
                connector.0,
                path,
                now(),
                replace.map(|mark| i64::try_from(mark.size).unwrap_or(i64::MAX)),
                replace.and_then(|mark| mark.guid.as_deref()),
                replace.and_then(|mark| mark.title.as_deref()),
            ],
        )?;
        Ok(())
    }

    /// The move of the feed XML in the draft of a feed, if there is one.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn draft_feed_move(&self, feed: FeedId) -> Result<Option<DraftFeedMove>, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT connector_id, path, replace_size, replace_guid, replace_title
                 FROM draft_feed_moves WHERE feed_id = ?1",
                [feed.0],
                |r| {
                    let size: Option<i64> = r.get(2)?;
                    let (guid, title) = (r.get(3)?, r.get(4)?);
                    Ok(DraftFeedMove {
                        connector_id: ConnectorId(r.get(0)?),
                        path: r.get(1)?,
                        replace: size.map(|size| FileMark {
                            title,
                            guid,
                            size: u64::try_from(size).unwrap_or_default(),
                        }),
                    })
                },
            )
            .optional()?)
    }

    /// Remove the move of the feed XML from the draft of a feed.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn remove_draft_feed_move(&self, feed: FeedId) -> Result<(), CollectionError> {
        self.db
            .execute("DELETE FROM draft_feed_moves WHERE feed_id = ?1", [feed.0])?;
        Ok(())
    }

    /// Mark the draft of a feed as the delete of the feed file from its
    /// host (ADR 0131 item 12).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_draft_feed_delete(&self, feed: FeedId) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT OR IGNORE INTO draft_feed_deletes (feed_id, added_at) VALUES (?1, ?2)",
            params![feed.0, now()],
        )?;
        Ok(())
    }

    /// True when the draft of a feed is the delete of the feed file.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn has_draft_feed_delete(&self, feed: FeedId) -> Result<bool, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT 1 FROM draft_feed_deletes WHERE feed_id = ?1",
                [feed.0],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    /// Remove the delete mark from the draft of a feed.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn remove_draft_feed_delete(&self, feed: FeedId) -> Result<(), CollectionError> {
        self.db.execute(
            "DELETE FROM draft_feed_deletes WHERE feed_id = ?1",
            [feed.0],
        )?;
        Ok(())
    }

    /// Record that the write deleted the feed file, and make the feed
    /// read-only. The feed keeps its last copy and its release folder
    /// (ADR 0131 item 14).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn record_feed_host_delete(
        &mut self,
        feed: FeedId,
        connector: ConnectorId,
        path: &str,
    ) -> Result<(), CollectionError> {
        let tx = self.db.transaction()?;
        tx.execute(
            "INSERT INTO feed_host_deletes (feed_id, connector_id, path, deleted_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (feed_id) DO UPDATE SET connector_id = ?2, path = ?3, deleted_at = ?4",
            params![feed.0, connector.0, path, now()],
        )?;
        tx.execute(
            "UPDATE feeds SET connector_id = NULL, path = NULL WHERE id = ?1",
            [feed.0],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// The host and the path of the feed file that a write deleted, or
    /// `None` when the feed has no such record (ADR 0131 item 14).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn feed_host_delete(
        &self,
        feed: FeedId,
    ) -> Result<Option<(ConnectorId, String)>, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT connector_id, path FROM feed_host_deletes WHERE feed_id = ?1",
                [feed.0],
                |r| Ok((ConnectorId(r.get(0)?), r.get(1)?)),
            )
            .optional()?)
    }

    /// Give a deleted feed its host and path again, for the draft that
    /// writes its last copy back (ADR 0131 item 14).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn restore_feed_location(
        &self,
        feed: FeedId,
        connector: ConnectorId,
        path: &str,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE feeds SET connector_id = ?2, path = ?3 WHERE id = ?1",
            params![feed.0, connector.0, path],
        )?;
        Ok(())
    }

    /// Make a feed read-only again: it has no host and no path. The feed
    /// keeps its last copy and its release folder. This undoes
    /// [`Collection::restore_feed_location`] (ADR 0131 item 14).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn clear_feed_location(&self, feed: FeedId) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE feeds SET connector_id = NULL, path = NULL WHERE id = ?1",
            [feed.0],
        )?;
        Ok(())
    }

    /// Remove the record of a deleted feed file. A feed with no record is
    /// not an error.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn remove_feed_host_delete(&self, feed: FeedId) -> Result<(), CollectionError> {
        self.db
            .execute("DELETE FROM feed_host_deletes WHERE feed_id = ?1", [feed.0])?;
        Ok(())
    }

    /// Each path of a pointer file of `feed`, with its host (ADR 0204
    /// item 20).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn pointers_of_feed(
        &self,
        feed: FeedId,
    ) -> Result<Vec<(ConnectorId, String)>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT connector_id, path FROM feed_pointers WHERE feed_id = ?1 ORDER BY path",
        )?;
        let rows = statement.query_map([feed.0], |r| Ok((ConnectorId(r.get(0)?), r.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The ID of the `waiting` announcement of a feed for an address.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn waiting_announcement(
        &self,
        feed: FeedId,
        url: &str,
    ) -> Result<Option<i64>, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT id FROM announcements
                 WHERE feed_id = ?1 AND url = ?2 AND state = 'waiting'",
                params![feed.0, url],
                |r| r.get(0),
            )
            .optional()?)
    }

    /// Give a `waiting` announcement a new podping value and new times. Set
    /// its attempts to 0, and remove the error of an earlier attempt.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn restart_announcement(
        &self,
        id: i64,
        podping: bool,
        created_at: i64,
        next_at: i64,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE announcements
             SET podping = ?2, created_at = ?3, next_at = ?4, attempts = 0, last_error = NULL
             WHERE id = ?1",
            params![id, podping, created_at, next_at],
        )?;
        Ok(())
    }

    /// Change only the send time of a waiting announcement (ADR 0190 item 6).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_announcement_next_at(&self, id: i64, next_at: i64) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE announcements SET next_at = ?2 WHERE id = ?1 AND state = 'waiting'",
            params![id, next_at],
        )?;
        Ok(())
    }

    /// Add a `waiting` announcement.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn insert_announcement(
        &self,
        feed: FeedId,
        url: &str,
        podping: bool,
        created_at: i64,
        next_at: i64,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO announcements (feed_id, url, podping, state, created_at, next_at)
             VALUES (?1, ?2, ?3, 'waiting', ?4, ?5)",
            params![feed.0, url, podping, created_at, next_at],
        )?;
        Ok(())
    }

    /// The oldest `waiting` announcement with a `next_at` of `now` or less.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn oldest_due_announcement(
        &self,
        now: i64,
    ) -> Result<Option<Announcement>, CollectionError> {
        Ok(self
            .db
            .query_row(
                &format!(
                    "{ANNOUNCEMENT_COLUMNS} WHERE state = 'waiting' AND next_at <= ?1
                     ORDER BY created_at, id LIMIT 1"
                ),
                [now],
                announcement_row,
            )
            .optional()?)
    }

    /// One announcement.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when the row does not exist or SQLite
    /// fails.
    pub fn announcement(&self, id: i64) -> Result<Announcement, CollectionError> {
        self.db
            .query_row(
                &format!("{ANNOUNCEMENT_COLUMNS} WHERE id = ?1"),
                [id],
                announcement_row,
            )
            .optional()?
            .ok_or_else(|| {
                CollectionError::with_kind(
                    CollectionErrorKind::NotFound,
                    format!("announcement {id}"),
                )
            })
    }

    /// Set the state of an announcement.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_announcement_state(
        &self,
        id: i64,
        state: AnnouncementState,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE announcements SET state = ?2 WHERE id = ?1",
            params![id, state.as_str()],
        )?;
        Ok(())
    }

    /// The smallest `next_at` of the `waiting` announcements.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn earliest_waiting_announcement(&self) -> Result<Option<i64>, CollectionError> {
        Ok(self.db.query_row(
            "SELECT MIN(next_at) FROM announcements WHERE state = 'waiting'",
            [],
            |r| r.get(0),
        )?)
    }

    /// Record the result of an attempt: the new state, the number of
    /// attempts, the time of the next attempt, the time of the end and the
    /// error text.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn record_announcement_attempt(
        &self,
        id: i64,
        attempt: &AnnouncementAttempt<'_>,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE announcements
             SET state = ?2, attempts = ?3, next_at = ?4, finished_at = ?5, last_error = ?6
             WHERE id = ?1",
            params![
                id,
                attempt.state.as_str(),
                attempt.attempts,
                attempt.next_at,
                attempt.finished_at,
                attempt.error
            ],
        )?;
        Ok(())
    }

    /// Set each `sending` announcement to `waiting`.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn release_sending_announcements(&self) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE announcements SET state = 'waiting' WHERE state = 'sending'",
            [],
        )?;
        Ok(())
    }

    /// Set each `waiting` announcement with a `created_at` before `oldest`
    /// to `failed`.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn fail_old_announcements(
        &self,
        oldest: i64,
        now: i64,
        error: &str,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE announcements
             SET state = 'failed', finished_at = ?2, last_error = ?3
             WHERE state = 'waiting' AND created_at < ?1",
            params![oldest, now, error],
        )?;
        Ok(())
    }

    /// Delete the `sent` and `failed` announcements of each feed after its
    /// newest `keep` announcements of these states.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn trim_announcements(&self, keep: i64) -> Result<(), CollectionError> {
        self.db.execute(
            "DELETE FROM announcements
             WHERE state IN ('sent', 'failed')
               AND id NOT IN (
                 SELECT id FROM (
                   SELECT id, ROW_NUMBER() OVER (
                     PARTITION BY feed_id ORDER BY created_at DESC, id DESC
                   ) AS place
                   FROM announcements
                   WHERE state IN ('sent', 'failed')
                 ) WHERE place <= ?1
               )",
            [keep],
        )?;
        Ok(())
    }

    /// The announcements of a feed, the newest first.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn announcements(&self, feed: FeedId) -> Result<Vec<Announcement>, CollectionError> {
        let mut statement = self.db.prepare(&format!(
            "{ANNOUNCEMENT_COLUMNS} WHERE feed_id = ?1 ORDER BY created_at DESC, id DESC"
        ))?;
        let rows = statement.query_map([feed.0], announcement_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Set `next_at` to `now` on each `waiting` announcement, so that a
    /// test does not wait.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    #[cfg(any(test, feature = "testing"))]
    pub fn make_announcements_due(&self, now: i64) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE announcements SET next_at = ?1 WHERE state = 'waiting'",
            [now],
        )?;
        Ok(())
    }

    /// The signing plan of a feed: the diff ID and the plan time, in
    /// seconds after the Unix epoch (ADR 0050 item 10).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn signing_plan(&self, feed: FeedId) -> Result<Option<(String, u64)>, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT diff_id, plan_time FROM signing_plans WHERE feed_id = ?1",
                [feed.0],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        u64::try_from(r.get::<_, i64>(1)?).unwrap_or(0),
                    ))
                },
            )
            .optional()?)
    }

    /// Keep the signing plan of a feed. A new plan replaces the old plan.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn put_signing_plan(
        &self,
        feed: FeedId,
        diff_id: &str,
        plan_time: u64,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO signing_plans (feed_id, diff_id, plan_time) VALUES (?1, ?2, ?3)
             ON CONFLICT(feed_id) DO UPDATE SET diff_id = ?2, plan_time = ?3",
            params![
                feed.0,
                diff_id,
                i64::try_from(plan_time).unwrap_or(i64::MAX)
            ],
        )?;
        Ok(())
    }

    /// Remove the signing plan of a feed.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn remove_signing_plan(&self, feed: FeedId) -> Result<(), CollectionError> {
        self.db
            .execute("DELETE FROM signing_plans WHERE feed_id = ?1", [feed.0])?;
        Ok(())
    }

    /// Record a pointer file: the old feed XML that tells the apps the new
    /// address of `feed`. Studio keeps each pointer file (ADR 0204
    /// item 20).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn add_feed_pointer(
        &self,
        connector: ConnectorId,
        path: &str,
        feed: FeedId,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO feed_pointers (connector_id, path, feed_id, added_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (connector_id, path) DO UPDATE SET feed_id = ?3",
            params![connector.0, path, feed.0, now()],
        )?;
        Ok(())
    }

    /// True when the file at `path` on a host is a pointer file of Studio.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn is_feed_pointer(
        &self,
        connector: ConnectorId,
        path: &str,
    ) -> Result<bool, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT 1 FROM feed_pointers WHERE connector_id = ?1 AND path = ?2",
                params![connector.0, path],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    /// True when the file at `path` on a host is a pointer file of `feed`
    /// (ADR 0126 item 21). A pointer file of a different feed gives false.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn is_pointer_of_feed(
        &self,
        connector: ConnectorId,
        path: &str,
        feed: FeedId,
    ) -> Result<bool, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT 1 FROM feed_pointers WHERE connector_id = ?1 AND path = ?2 AND feed_id = ?3",
                params![connector.0, path, feed.0],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    /// Remove the record of a pointer file, because the feed XML replaced
    /// it (ADR 0126 item 22). The function does nothing when the file has
    /// no record.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn remove_feed_pointer(
        &self,
        connector: ConnectorId,
        path: &str,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "DELETE FROM feed_pointers WHERE connector_id = ?1 AND path = ?2",
            params![connector.0, path],
        )?;
        Ok(())
    }

    /// Record a placed file: the feed XML of `feed` that stage 2 of ADR 0126
    /// refused. It is not a pointer file (ADR 0126 item 19).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn add_placed_feed_file(
        &self,
        connector: ConnectorId,
        path: &str,
        feed: FeedId,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO placed_feed_files (connector_id, path, feed_id, added_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (connector_id, path) DO UPDATE SET feed_id = ?3",
            params![connector.0, path, feed.0, now()],
        )?;
        Ok(())
    }

    /// Remove the record of a placed file. The function does nothing when
    /// the file has no record.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn remove_placed_feed_file(
        &self,
        connector: ConnectorId,
        path: &str,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "DELETE FROM placed_feed_files WHERE connector_id = ?1 AND path = ?2",
            params![connector.0, path],
        )?;
        Ok(())
    }

    /// True when the file at `path` on a host is a placed file of `feed`.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn is_placed_feed_file(
        &self,
        connector: ConnectorId,
        path: &str,
        feed: FeedId,
    ) -> Result<bool, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT 1 FROM placed_feed_files WHERE connector_id = ?1 AND path = ?2 AND feed_id = ?3",
                params![connector.0, path, feed.0],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    /// True when any feed has the file at `path` on a host as a placed
    /// file (ADR 0178 item 2).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn is_any_placed_file(
        &self,
        connector: ConnectorId,
        path: &str,
    ) -> Result<bool, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT 1 FROM placed_feed_files WHERE connector_id = ?1 AND path = ?2",
                params![connector.0, path],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    /// Change the host, the path and the public address of a feed in one
    /// transaction (ADR 0204 item 19).
    ///
    /// The addresses of the sources "read" and "folder" are from the old
    /// location, so the function replaces them. The "folder" address
    /// becomes `public_url`. A feed with no default host of its files
    /// gets the host from before, so its files keep their host
    /// (ADR 0204 item 16).
    ///
    /// # Errors
    ///
    /// Gives [`CollectionErrorKind::NotFound`] when the feed or the
    /// connector does not exist.
    pub fn set_feed_location(
        &mut self,
        feed: FeedId,
        connector: ConnectorId,
        path: &str,
        public_url: Option<&str>,
    ) -> Result<(), CollectionError> {
        self.feed(feed)?;
        self.connector(connector)?;
        let tx = self.db.transaction()?;
        tx.execute(
            "UPDATE feeds SET files_connector_id = COALESCE(files_connector_id, connector_id), \
             connector_id = ?2, path = ?3 WHERE id = ?1",
            params![feed.0, connector.0, path],
        )?;
        put_address(&tx, feed, AddressSource::Read, None)?;
        put_address(&tx, feed, AddressSource::Folder, public_url)?;
        choose_address(&tx, feed)?;
        tx.commit()?;
        Ok(())
    }

    /// Add or replace the draft of a feed.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn save_draft(&self, id: FeedId, draft: &DraftRow) -> Result<(), CollectionError> {
        put_draft(&self.db, id, draft)
    }

    /// Apply a Catalog change in one transaction. An error restores each database change.
    ///
    /// # Errors
    /// Gives the change error or a collection error when SQLite fails.
    pub fn catalog_transaction<T, E>(&self, change: impl FnOnce() -> Result<T, E>) -> Result<T, E>
    where
        E: From<CollectionError>,
    {
        let tx = self
            .db
            .unchecked_transaction()
            .map_err(CollectionError::from)?;
        let result = change()?;
        tx.commit().map_err(CollectionError::from)?;
        Ok(result)
    }

    /// Apply a feed creation step with a nested rollback boundary
    ///
    /// # Errors
    /// Gives the change error or a collection error when SQLite fails.
    pub fn feed_creation_transaction<T, E>(
        &self,
        change: impl FnOnce() -> Result<T, E>,
    ) -> Result<T, E>
    where
        E: From<CollectionError>,
    {
        // A `RELEASE` of the outermost savepoint is a commit, and it can fail.
        // An open transaction would then take the later changes, and they
        // would not go into the file. Thus the outermost step uses `ROLLBACK`.
        let undo = if self.db.is_autocommit() {
            "ROLLBACK"
        } else {
            "ROLLBACK TO feed_creation; RELEASE feed_creation"
        };
        self.db
            .execute_batch("SAVEPOINT feed_creation")
            .map_err(CollectionError::from)?;
        let result = change().and_then(|result| {
            self.db
                .execute_batch("RELEASE feed_creation")
                .map_err(CollectionError::from)?;
            Ok(result)
        });
        // SQLite itself can roll back after some errors, such as a full disk.
        if result.is_err() && !self.db.is_autocommit() {
            self.db.execute_batch(undo).map_err(CollectionError::from)?;
        }
        result
    }

    /// Run a preview in one transaction, then put back each database change
    /// (ADR 0345 item 126).
    ///
    /// # Errors
    ///
    /// Gives the error of the preview, or a [`CollectionError`] when SQLite
    /// fails.
    pub fn rollback_transaction<T, E>(&self, preview: impl FnOnce() -> Result<T, E>) -> Result<T, E>
    where
        E: From<CollectionError>,
    {
        let tx = self
            .db
            .unchecked_transaction()
            .map_err(CollectionError::from)?;
        let result = preview();
        tx.rollback().map_err(CollectionError::from)?;
        result
    }

    /// Save the drafts of several feeds in one transaction (ADR 0122 item 8).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails. No draft changes then.
    pub fn save_drafts(&self, drafts: &[(FeedId, DraftRow)]) -> Result<(), CollectionError> {
        let tx = self.db.unchecked_transaction()?;
        for (id, draft) in drafts {
            put_draft(&tx, *id, draft)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Give a feed the connector and the path that write it.
    ///
    /// # Errors
    ///
    /// Gives [`CollectionErrorKind::NotFound`] when the feed or the
    /// connector does not exist.
    pub fn set_feed_connector(
        &self,
        id: FeedId,
        connector: ConnectorId,
        path: &str,
    ) -> Result<(), CollectionError> {
        self.feed(id)?;
        self.connector(connector)?;
        self.put_feed_connector(id, connector, path)?;
        crate::host_layout::detect_feed(self, id)?;
        Ok(())
    }

    pub(crate) fn feed_path_in_use(
        &self,
        connector: ConnectorId,
        path: &str,
    ) -> Result<bool, CollectionError> {
        Ok(self.db.query_row(
            "SELECT EXISTS (SELECT 1 FROM feeds WHERE connector_id = ?1 AND path = ?2)",
            params![connector.0, path],
            |row| row.get(0),
        )?)
    }

    pub(crate) fn put_feed_connector(
        &self,
        id: FeedId,
        connector: ConnectorId,
        path: &str,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE feeds SET connector_id = ?2, path = ?3 WHERE id = ?1",
            params![id.0, connector.0, path],
        )?;
        Ok(())
    }

    /// Give a feed its release folder in the library (ADR 0035 item 2,
    /// ADR 0036 item 4).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails, or when a different
    /// feed already has this folder.
    pub fn set_feed_folder(&self, id: FeedId, folder: &str) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE feeds SET folder = ?2 WHERE id = ?1",
            params![id.0, folder],
        )?;
        Ok(())
    }

    /// Remove the release folder of a feed, so a test can move it again.
    #[cfg(test)]
    pub(crate) fn set_feed_folder_none_for_test(&self, id: FeedId) {
        self.db
            .execute("UPDATE feeds SET folder = NULL WHERE id = ?1", [id.0])
            .unwrap();
    }

    /// Give a feed its default host for files. `None` means that the
    /// write pipeline decides the default elsewhere (ADR 0036 item 4 and
    /// item 8).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_files_connector(
        &self,
        id: FeedId,
        connector: Option<ConnectorId>,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE feeds SET files_connector_id = ?2 WHERE id = ?1",
            params![id.0, connector.map(|c| c.0)],
        )?;
        Ok(())
    }

    /// Restore the media host columns saved before a change set.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn restore_files_connector_snapshot(
        &self,
        id: FeedId,
        connector: Option<ConnectorId>,
        kept: Option<i64>,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE feeds SET files_connector_id = ?2, files_connector_kept = ?3 WHERE id = ?1",
            params![id.0, connector.map(|c| c.0), kept],
        )?;
        Ok(())
    }

    /// Read the media host columns before a change set changes them.
    ///
    /// # Errors
    ///
    /// Gives [`CollectionErrorKind::NotFound`] when the feed does not exist,
    /// and gives a [`CollectionError`] when SQLite fails.
    pub fn files_connector_snapshot(
        &self,
        id: FeedId,
    ) -> Result<(Option<ConnectorId>, Option<i64>), CollectionError> {
        self.db
            .query_row(
                "SELECT files_connector_id, files_connector_kept FROM feeds WHERE id = ?1",
                [id.0],
                |row| Ok((row.get::<_, Option<i64>>(0)?.map(ConnectorId), row.get(1)?)),
            )
            .optional()?
            .ok_or_else(|| {
                CollectionError::with_kind(
                    CollectionErrorKind::NotFound,
                    format!("feed {} does not exist", id.0),
                )
            })
    }

    /// Keep the file host of the release before a move of a draft changes
    /// it (ADR 0261 item 20). A kept value stays, so two moves in one draft
    /// keep the value from before the first move.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn keep_files_connector(&self, id: FeedId) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE feeds SET files_connector_kept = \
             COALESCE(files_connector_kept, COALESCE(files_connector_id, 0)) WHERE id = ?1",
            [id.0],
        )?;
        Ok(())
    }

    /// Clear the file host kept before a draft move.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn clear_files_connector_kept(&self, id: FeedId) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE feeds SET files_connector_kept = NULL WHERE id = ?1",
            [id.0],
        )?;
        Ok(())
    }

    /// Put back the file host that [`Self::keep_files_connector`] kept, and
    /// clear the kept value (ADR 0261 item 21). With no kept value, nothing
    /// changes. A file host that Studio removed in the meantime gives no
    /// file host.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn restore_files_connector(&self, id: FeedId) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE feeds SET files_connector_id = \
             (SELECT id FROM connectors WHERE id = feeds.files_connector_kept), \
             files_connector_kept = NULL \
             WHERE id = ?1 AND files_connector_kept IS NOT NULL",
            [id.0],
        )?;
        Ok(())
    }

    /// Replace the configuration of a connector. The configuration must
    /// contain no secret.
    ///
    /// # Errors
    ///
    /// Gives [`CollectionErrorKind::NotFound`] when the connector does not
    /// exist.
    pub fn set_connector_config(
        &self,
        id: ConnectorId,
        config: &str,
    ) -> Result<(), CollectionError> {
        let old = self.connector(id)?;
        let new = ConnectorRow {
            config: config.to_owned(),
            ..old.clone()
        };
        self.feed_creation_transaction(|| {
            crate::address::keep_temporary_feed_addresses(self, &old, &new)?;
            self.db.execute(
                "UPDATE connectors SET config = ?2 WHERE id = ?1",
                params![id.0, config],
            )?;
            self.db.execute(
                "DELETE FROM connector_layout_feeds WHERE connector_id = ?1",
                [id.0],
            )?;
            Ok(())
        })
    }

    /// Read the saved backup folder of a file host.
    ///
    /// # Errors
    ///
    /// Gives a collection error when SQLite cannot read the folder.
    pub fn host_backup_folder(&self, id: ConnectorId) -> Result<Option<PathBuf>, CollectionError> {
        let path: Option<String> = self.db.query_row(
            "SELECT backup_folder FROM connectors WHERE id = ?1",
            [id.0],
            |row| row.get(0),
        )?;
        Ok(path.map(PathBuf::from))
    }

    /// Save the backup folder of a file host.
    ///
    /// # Errors
    ///
    /// Gives a collection error when SQLite cannot save the folder.
    pub fn set_host_backup_folder(
        &self,
        id: ConnectorId,
        path: &Path,
    ) -> Result<(), CollectionError> {
        let path = path.to_str().ok_or_else(|| {
            CollectionError::invalid(text::message("error-folder-characters", &[]))
        })?;
        self.db.execute(
            "UPDATE connectors SET backup_folder = ?2 WHERE id = ?1",
            params![id.0, path],
        )?;
        Ok(())
    }

    /// Give a connector a new name.
    ///
    /// # Errors
    ///
    /// Gives [`CollectionErrorKind::NotFound`] when the connector does not
    /// exist.
    pub fn set_connector_name(&self, id: ConnectorId, name: &str) -> Result<(), CollectionError> {
        self.connector(id)?;
        self.db.execute(
            "UPDATE connectors SET name = ?2 WHERE id = ?1",
            params![id.0, name],
        )?;
        Ok(())
    }

    /// Give a temporary area its new name and its config with the mark `kept`
    /// in one update (ADR 0360 item 9). The layout of the file host does not
    /// change.
    ///
    /// # Errors
    ///
    /// Gives [`CollectionErrorKind::NotFound`] when the connector does not
    /// exist.
    pub fn keep_temporary_connector(
        &self,
        id: ConnectorId,
        name: &str,
        config: &str,
    ) -> Result<(), CollectionError> {
        self.connector(id)?;
        self.db.execute(
            "UPDATE connectors SET name = ?2, config = ?3 WHERE id = ?1",
            params![id.0, name, config],
        )?;
        Ok(())
    }

    /// Remove a feed from the collection, with its item GUIDs, its draft and
    /// its snapshots. The feed file on the host does not change.
    ///
    /// # Errors
    ///
    /// Gives an error when the feed is missing or open changes require it.
    pub fn delete_feed(&mut self, id: FeedId) -> Result<(), CollectionError> {
        let tx = self.db.unchecked_transaction()?;
        crate::person_feed::check_removal(self, id)?;
        self.delete_feed_rows(id)?;
        tx.commit()?;
        Ok(())
    }

    pub(crate) fn delete_feed_rows(&self, id: FeedId) -> Result<(), CollectionError> {
        self.feed(id)?;
        self.db
            .execute("DELETE FROM snapshots WHERE feed_id = ?1", [id.0])?;
        self.db.execute("DELETE FROM feeds WHERE id = ?1", [id.0])?;
        Ok(())
    }

    /// Keep a level link in the collection only: `lower` is below `upper`
    /// (ADR 0232 item 9). No feed file gets the link.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn add_kept_level(&self, upper: FeedId, lower: FeedId) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT OR IGNORE INTO kept_levels (upper_id, lower_id) VALUES (?1, ?2)",
            params![upper.0, lower.0],
        )?;
        Ok(())
    }

    /// List the publisher level links kept in the collection.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn kept_levels(&self) -> Result<Vec<(FeedId, FeedId)>, CollectionError> {
        let mut statement = self
            .db
            .prepare("SELECT upper_id, lower_id FROM kept_levels ORDER BY upper_id, lower_id")?;
        let rows = statement.query_map([], |row| Ok((FeedId(row.get(0)?), FeedId(row.get(1)?))))?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Remove one publisher level link kept in the collection.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn remove_kept_level(&self, upper: FeedId, lower: FeedId) -> Result<(), CollectionError> {
        self.db.execute(
            "DELETE FROM kept_levels WHERE upper_id = ?1 AND lower_id = ?2",
            params![upper.0, lower.0],
        )?;
        Ok(())
    }

    /// Save the prior state of a kept link for a change set (ADR 0243 item 2).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn add_change_set_kept_level(
        &self,
        change_set: i64,
        upper: FeedId,
        lower: FeedId,
        was_present: bool,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT OR IGNORE INTO change_set_kept_levels (change_set_id, upper_id, lower_id, was_present)
             VALUES (?1, ?2, ?3, ?4)",
            params![change_set, upper.0, lower.0, was_present],
        )?;
        Ok(())
    }

    /// The kept links that a change set must restore (ADR 0243 item 2).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn change_set_kept_levels(
        &self,
        change_set: i64,
    ) -> Result<Vec<(FeedId, FeedId, bool)>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT upper_id, lower_id, was_present FROM change_set_kept_levels
             WHERE change_set_id = ?1 ORDER BY upper_id, lower_id",
        )?;
        Ok(statement
            .query_map([change_set], |row| {
                Ok((FeedId(row.get(0)?), FeedId(row.get(1)?), row.get(2)?))
            })?
            .collect::<Result<_, _>>()?)
    }

    /// Remove a connector that no feed uses.
    ///
    /// The caller removes the vault record of the connector.
    ///
    /// # Errors
    ///
    /// Gives [`CollectionErrorKind::InUse`] when a feed uses the connector,
    /// and [`CollectionErrorKind::NotFound`] when it does not exist.
    pub fn delete_connector(&self, id: ConnectorId) -> Result<(), CollectionError> {
        self.connector(id)?;
        let users: i64 = self.db.query_row(
            "SELECT COUNT(*) FROM feeds WHERE connector_id = ?1",
            [id.0],
            |r| r.get(0),
        )?;
        if users > 0 {
            let host = self.connector(id)?;
            let name = text::Words::new(|language| host.shown_name(language));
            return Err(CollectionError::with_kind(
                CollectionErrorKind::InUse,
                text::message(
                    "error-host-in-use",
                    &[
                        ("count", TextValue::Count(users)),
                        ("name", TextValue::Words(&name)),
                    ],
                ),
            ));
        }
        self.db
            .execute("DELETE FROM connectors WHERE id = ?1", [id.0])?;
        Ok(())
    }

    /// Remove the draft of a feed.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn delete_draft(&self, id: FeedId) -> Result<(), CollectionError> {
        // The grants that the draft asks for go out with the draft
        // (ADR 0303 item 47).
        self.remove_draft_grants(id)?;
        // A write ends the draft, so the kept file host goes out with it
        // (ADR 0261 item 21). A discard puts the value back before this.
        self.db.execute(
            "UPDATE feeds SET files_connector_kept = NULL WHERE id = ?1",
            [id.0],
        )?;
        self.db
            .execute("DELETE FROM drafts WHERE feed_id = ?1", [id.0])?;
        Ok(())
    }

    /// Keep the selected replacement and its original stamp.
    pub(crate) fn put_audio_replacement(
        &self,
        feed: FeedId,
        replacement: &AudioReplacement,
    ) -> Result<(), CollectionError> {
        let payload = serde_json::to_string(replacement)
            .map_err(|error| CollectionError::new(error.to_string()))?;
        self.db.execute(
            "INSERT INTO audio_replacements VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (feed_id, connector_id, path) DO UPDATE
             SET library_file_id = excluded.library_file_id, payload = excluded.payload",
            params![
                feed.0,
                replacement.file.0,
                replacement.connector.0,
                replacement.path,
                payload
            ],
        )?;
        Ok(())
    }

    /// Read the replacement marks of one draft.
    pub(crate) fn audio_replacements(
        &self,
        feed: FeedId,
    ) -> Result<Vec<AudioReplacement>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT payload FROM audio_replacements WHERE feed_id = ?1 ORDER BY connector_id, path",
        )?;
        let rows = statement.query_map([feed.0], |row| row.get::<_, String>(0))?;
        rows.map(|row| {
            serde_json::from_str(&row?).map_err(|error| CollectionError::new(error.to_string()))
        })
        .collect()
    }

    /// Change the library name after a completed replacement.
    pub(crate) fn rename_library_file(
        &self,
        file: LibraryFileId,
        path: &str,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE library_files SET path = ?2 WHERE id = ?1",
            params![file.0, path],
        )?;
        Ok(())
    }

    /// The item GUID of each show grant that the draft of a feed asks for,
    /// in the sequence of the GUIDs.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    #[cfg(test)]
    pub(crate) fn draft_grants(&self, feed: FeedId) -> Result<Vec<String>, CollectionError> {
        let mut statement = self
            .db
            .prepare("SELECT item_guid FROM draft_grants WHERE feed_id = ?1 ORDER BY item_guid")?;
        let rows = statement.query_map([feed.0], |r| r.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Remove each show grant that the draft of a feed asks for.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn remove_draft_grants(&self, feed: FeedId) -> Result<(), CollectionError> {
        self.db
            .execute("DELETE FROM draft_grants WHERE feed_id = ?1", [feed.0])?;
        Ok(())
    }

    /// Keep the row of a pending file of a draft (ADR 0026 item 5).
    ///
    /// # Errors
    ///
    /// Gives [`CollectionErrorKind::InUse`] when the draft has a pending
    /// file at this path already.
    pub fn add_draft_file(&self, id: FeedId, file: &DraftFile) -> Result<(), CollectionError> {
        let size = i64::try_from(file.size).unwrap_or(i64::MAX);
        let changed = self.db.execute(
            "INSERT OR IGNORE INTO draft_files (feed_id, path, size, media_type, sha256, added_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id.0, file.path, size, file.media_type, file.sha256, now()],
        )?;
        if changed == 0 {
            return Err(CollectionError::with_kind(
                CollectionErrorKind::InUse,
                text::message(
                    "error-pending-file",
                    &[("path", TextValue::Text(&file.path))],
                ),
            ));
        }
        Ok(())
    }

    /// The pending files of a draft, by path (ADR 0026 item 6). After the
    /// move into the library drops the table, a draft has no pending file
    /// (ADR 0036 item 5).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn draft_files(&self, id: FeedId) -> Result<Vec<DraftFile>, CollectionError> {
        if !self.has_draft_files_table()? {
            return Ok(Vec::new());
        }
        let mut statement = self.db.prepare(
            "SELECT path, size, media_type, sha256 FROM draft_files
             WHERE feed_id = ?1 ORDER BY path",
        )?;
        let rows = statement.query_map([id.0], draft_file_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Remove the row of one pending file of a draft. A path with no row is
    /// not an error (ADR 0026 item 8).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn remove_draft_file(&self, id: FeedId, path: &str) -> Result<(), CollectionError> {
        self.db.execute(
            "DELETE FROM draft_files WHERE feed_id = ?1 AND path = ?2",
            params![id.0, path],
        )?;
        Ok(())
    }

    /// True while the table of the pending files is in the database.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub(crate) fn has_draft_files_table(&self) -> Result<bool, CollectionError> {
        Ok(self.db.query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'draft_files')",
            [],
            |r| r.get(0),
        )?)
    }

    /// Remove the table of the pending files, once `migrate::into_library`
    /// has moved each row into the library (ADR 0036 item 5). A second
    /// call does nothing.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub(crate) fn drop_draft_files_table(&self) -> Result<(), CollectionError> {
        self.db.execute("DROP TABLE IF EXISTS draft_files", [])?;
        Ok(())
    }

    /// Keep the row of a file of a release folder (ADR 0036 item 4).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails, or when the feed
    /// already has a file at this path.
    #[allow(clippy::too_many_arguments)]
    pub fn add_library_file(
        &self,
        feed: FeedId,
        path: &str,
        size: u64,
        sha256: Option<&str>,
        media_type: &str,
        local: bool,
        source_url: Option<&str>,
        stamp: Option<&str>,
    ) -> Result<LibraryFileId, CollectionError> {
        let size = i64::try_from(size).unwrap_or(i64::MAX);
        self.db.execute(
            "INSERT INTO library_files (feed_id, path, size, sha256, media_type, local, source_url, added_at, stamp, imported_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?8)",
            params![feed.0, path, size, sha256, media_type, local, source_url, now(), stamp],
        )?;
        Ok(LibraryFileId(self.db.last_insert_rowid()))
    }

    /// Keep the first path of a library file on one host.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn keep_library_file_path(
        &self,
        id: LibraryFileId,
        connector_id: ConnectorId,
        path: &str,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO library_file_paths (library_file_id, connector_id, path)
             VALUES (?1, ?2, ?3) ON CONFLICT (library_file_id, connector_id)
             DO UPDATE SET path = COALESCE(library_file_paths.path, excluded.path)",
            params![id.0, connector_id.0, path],
        )?;
        Ok(())
    }

    /// Record the completed copy path of a library file on one host.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn record_library_file_path(
        &self,
        id: LibraryFileId,
        connector_id: ConnectorId,
        path: &str,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO library_file_paths (library_file_id, connector_id, path)
             VALUES (?1, ?2, ?3) ON CONFLICT (library_file_id, connector_id)
             DO UPDATE SET path = excluded.path",
            params![id.0, connector_id.0, path],
        )?;
        Ok(())
    }

    /// Remove kept paths and record deleted source associations at a host location
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub(crate) fn record_library_file_host_delete(
        &self,
        connector_id: ConnectorId,
        path: &str,
        public_url: Option<&str>,
    ) -> Result<(), CollectionError> {
        let tx = self.db.unchecked_transaction()?;
        let placeholder = crate::inventory::placeholder_address(path);
        {
            let mut statement = tx.prepare(
                "SELECT l.id, l.source_url,
                        COALESCE(f.files_connector_id, f.connector_id) = ?1
                        OR EXISTS (SELECT 1 FROM library_file_paths p
                                   WHERE p.library_file_id = l.id
                                     AND p.connector_id = ?1 AND p.path = ?2)
                 FROM library_files l JOIN feeds f ON f.id = l.feed_id
                 WHERE l.source_url IS NOT NULL",
            )?;
            let rows = statement.query_map(params![connector_id.0, path], |row| {
                Ok((
                    LibraryFileId(row.get(0)?),
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<bool>>(2)?.unwrap_or(false),
                ))
            })?;
            for row in rows {
                let (id, source_url, owns_placeholder) = row?;
                let address = crate::media::plain_address(&source_url);
                if public_url == Some(address.as_ref())
                    || (owns_placeholder && address == placeholder)
                {
                    tx.execute(
                        "INSERT INTO library_file_paths
                         (library_file_id, connector_id, deleted_source_url) VALUES (?1, ?2, ?3)
                         ON CONFLICT (library_file_id, connector_id)
                         DO UPDATE SET deleted_source_url = excluded.deleted_source_url",
                        params![id.0, connector_id.0, source_url],
                    )?;
                }
            }
        }
        tx.execute(
            "DELETE FROM library_file_paths
             WHERE connector_id = ?1 AND path = ?2 AND deleted_source_url IS NULL",
            params![connector_id.0, path],
        )?;
        tx.execute(
            "UPDATE library_file_paths SET path = NULL WHERE connector_id = ?1 AND path = ?2",
            params![connector_id.0, path],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Read the deleted source associations of the files of a release
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub(crate) fn library_file_source_deletions(
        &self,
        feed: FeedId,
    ) -> Result<HashSet<(ConnectorId, LibraryFileId)>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT p.connector_id, p.library_file_id FROM library_file_paths p
             JOIN library_files f ON f.id = p.library_file_id AND f.source_url = p.deleted_source_url
             WHERE f.feed_id = ?1",
        )?;
        let rows = statement.query_map([feed.0], |row| {
            Ok((ConnectorId(row.get(0)?), LibraryFileId(row.get(1)?)))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Each kept file path of a release, by file and host.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn library_file_paths(
        &self,
        feed: FeedId,
    ) -> Result<Vec<LibraryFilePath>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT p.library_file_id, p.connector_id, p.path FROM library_file_paths p
             JOIN library_files f ON f.id = p.library_file_id
             WHERE f.feed_id = ?1 AND p.path IS NOT NULL ORDER BY p.library_file_id, p.connector_id",
        )?;
        let rows = statement.query_map([feed.0], |row| {
            Ok(LibraryFilePath {
                library_file_id: LibraryFileId(row.get(0)?),
                connector_id: ConnectorId(row.get(1)?),
                path: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Each file of a release folder, by path (ADR 0036 item 4).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn library_files(&self, feed: FeedId) -> Result<Vec<LibraryFile>, CollectionError> {
        let mut statement = self.db.prepare(&format!(
            "{LIBRARY_FILE_SELECT} WHERE feed_id = ?1 ORDER BY path"
        ))?;
        let rows = statement.query_map([feed.0], library_file_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// One file of a release folder.
    ///
    /// # Errors
    ///
    /// Gives [`CollectionErrorKind::NotFound`] when the file does not
    /// exist.
    pub fn library_file(&self, id: LibraryFileId) -> Result<LibraryFile, CollectionError> {
        self.db
            .query_row(
                &format!("{LIBRARY_FILE_SELECT} WHERE id = ?1"),
                [id.0],
                library_file_row,
            )
            .optional()?
            .ok_or_else(|| {
                CollectionError::with_kind(
                    CollectionErrorKind::NotFound,
                    format!("library file {} does not exist", id.0),
                )
            })
    }

    /// Keep one manual upload session for a feed.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn put_manual_upload_session(
        &self,
        session: &ManualUploadSession,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO manual_upload_sessions
             (feed_id, approved_diff_id, feed_xml, live_version, live_xml, rows_json, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(feed_id) DO UPDATE SET approved_diff_id = excluded.approved_diff_id,
             feed_xml = excluded.feed_xml, live_version = excluded.live_version,
             live_xml = excluded.live_xml, rows_json = excluded.rows_json,
             updated_at = excluded.updated_at",
            params![
                session.feed_id.0,
                session.approved_diff_id,
                session.feed_xml,
                session.live_version.as_ref().map(Version::as_str),
                session.live_xml,
                session.rows_json,
                session.updated_at,
            ],
        )?;
        Ok(())
    }

    /// Read the saved manual upload session of a feed.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn manual_upload_session(
        &self,
        feed: FeedId,
    ) -> Result<Option<ManualUploadSession>, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT feed_id, approved_diff_id, feed_xml, live_version, live_xml,
                        rows_json, updated_at
                 FROM manual_upload_sessions WHERE feed_id = ?1",
                [feed.0],
                |row| {
                    Ok(ManualUploadSession {
                        feed_id: FeedId(row.get(0)?),
                        approved_diff_id: row.get(1)?,
                        feed_xml: row.get(2)?,
                        live_version: row.get::<_, Option<String>>(3)?.map(Version::new),
                        live_xml: row.get(4)?,
                        rows_json: row.get(5)?,
                        updated_at: row.get(6)?,
                    })
                },
            )
            .optional()?)
    }

    /// True when a `manual` file host needs the local bytes of a library
    /// file: its feed has an open upload session, or the person accepted a
    /// hosted file with other bytes (ADR 0293 item 17).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn manual_upload_keeps(&self, file: &LibraryFile) -> Result<bool, CollectionError> {
        Ok(self.db.query_row(
            "SELECT EXISTS (SELECT 1 FROM manual_upload_sessions WHERE feed_id = ?1)
                 OR EXISTS (SELECT 1 FROM manual_host_files
                            WHERE library_file_id = ?2 AND sha256 IS NOT ?3)",
            params![file.feed_id.0, file.id.0, file.sha256],
            |row| row.get(0),
        )?)
    }

    /// Remove the saved manual upload session of a feed.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn remove_manual_upload_session(&self, feed: FeedId) -> Result<(), CollectionError> {
        self.db.execute(
            "DELETE FROM manual_upload_sessions WHERE feed_id = ?1",
            [feed.0],
        )?;
        Ok(())
    }

    /// Record a verified file and the current library hash on a manual host.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn put_manual_host_file(
        &self,
        connector: ConnectorId,
        file: LibraryFileId,
        address: &str,
        length: u64,
        media_type: &str,
        sha256: &str,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO manual_host_files
             (connector_id, library_file_id, address, length, media_type, sha256, library_sha256)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6,
                     (SELECT sha256 FROM library_files WHERE id = ?2))
             ON CONFLICT(connector_id, library_file_id) DO UPDATE SET address = excluded.address,
             length = excluded.length, media_type = excluded.media_type, sha256 = excluded.sha256,
             library_sha256 = excluded.library_sha256",
            params![
                connector.0,
                file.0,
                address,
                i64::try_from(length).unwrap_or(i64::MAX),
                media_type,
                sha256
            ],
        )?;
        Ok(())
    }

    /// Record a verified address of a feed on a manual host. Each upload of
    /// the feed can get a new address, and the delete list names each one
    /// (ADR 0293 item 35).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn record_manual_feed_address(
        &self,
        feed: FeedId,
        address: &str,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT OR IGNORE INTO manual_feed_addresses (feed_id, address) VALUES (?1, ?2)",
            params![feed.0, address],
        )?;
        Ok(())
    }

    /// Give each verified address of a feed on a manual host, in the
    /// sequence of the uploads.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn manual_feed_addresses(&self, feed: FeedId) -> Result<Vec<String>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT address FROM manual_feed_addresses WHERE feed_id = ?1 ORDER BY rowid",
        )?;
        let rows = statement.query_map([feed.0], |row| row.get(0))?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Compare the library hash and the planned address with the manual host record.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn manual_host_file_matches(
        &self,
        connector: ConnectorId,
        file: LibraryFileId,
        address: &str,
        sha256: &str,
    ) -> Result<bool, CollectionError> {
        self.db
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM manual_host_files
             WHERE connector_id = ?1 AND library_file_id = ?2 AND address = ?3
             AND COALESCE(library_sha256, sha256) = ?4)",
                params![connector.0, file.0, address, sha256],
                |row| row.get(0),
            )
            .map_err(Into::into)
    }

    /// Give the recorded files of a manual host.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn manual_host_files(
        &self,
        connector: ConnectorId,
    ) -> Result<Vec<ManualHostFile>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT library_file_id, address, length, sha256 = library_sha256 FROM manual_host_files WHERE connector_id = ?1 ORDER BY library_file_id",
        )?;
        let rows = statement.query_map([connector.0], |row| {
            Ok(ManualHostFile {
                size: u64::try_from(row.get::<_, i64>(2)?).unwrap_or_default(),
                matches: row.get(3)?,
                library_file_id: LibraryFileId(row.get(0)?),
                address: row.get(1)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Record that the bytes of a library file are in the library now:
    /// `local` becomes true, with the size, the SHA-256 and the stamp of
    /// the file (ADR 0204 item 11).
    ///
    /// # Errors
    ///
    /// Gives [`CollectionErrorKind::NotFound`] when the file does not
    /// exist.
    pub fn set_library_file_local(
        &self,
        id: LibraryFileId,
        size: u64,
        sha256: &str,
        stamp: Option<&str>,
    ) -> Result<(), CollectionError> {
        let size = i64::try_from(size).unwrap_or(i64::MAX);
        let changed = self.db.execute(
            "UPDATE library_files SET local = 1, size = ?2, sha256 = ?3, stamp = ?4 WHERE id = ?1",
            params![id.0, size, sha256, stamp],
        )?;
        if changed == 0 {
            return Err(CollectionError::with_kind(
                CollectionErrorKind::NotFound,
                format!("library file {} does not exist", id.0),
            ));
        }
        Ok(())
    }

    pub(crate) fn update_replaced_library_file(
        &self,
        id: LibraryFileId,
        size: u64,
        media_type: &str,
        address: &str,
        sha256: &str,
    ) -> Result<(), CollectionError> {
        let size = i64::try_from(size).unwrap_or(i64::MAX);
        self.db.execute(
            "UPDATE library_files
             SET size = ?2, media_type = ?3, source_url = ?4,
                 sha256 = CASE WHEN sha256 IS NULL THEN NULL ELSE ?5 END,
                 imported_at = ?6, removed_at = NULL
             WHERE id = ?1",
            params![id.0, size, media_type, address, sha256, now()],
        )?;
        Ok(())
    }

    /// Record the stamp of a library file again, with no other change.
    /// The folder scan uses this when the modification time of a file
    /// changed and its bytes did not (ADR 0204 item 13).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_library_file_stamp(
        &self,
        id: LibraryFileId,
        stamp: Option<&str>,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE library_files SET stamp = ?2 WHERE id = ?1",
            params![id.0, stamp],
        )?;
        Ok(())
    }

    /// Record that the bytes of a library file are not in the library
    /// now: `local` becomes false and the stamp goes. The size and the
    /// SHA-256 stay, so that Studio can find a copy of the bytes
    /// (ADR 0204 item 15).
    ///
    /// # Errors
    ///
    /// Gives [`CollectionErrorKind::NotFound`] when the file does not
    /// exist.
    pub fn set_library_file_remote(&self, id: LibraryFileId) -> Result<(), CollectionError> {
        let changed = self.db.execute(
            "UPDATE library_files SET local = 0, stamp = NULL WHERE id = ?1",
            [id.0],
        )?;
        if changed == 0 {
            return Err(CollectionError::with_kind(
                CollectionErrorKind::NotFound,
                format!("library file {} does not exist", id.0),
            ));
        }
        Ok(())
    }

    /// Record that Studio removed the local bytes of an asset (ADR 0105
    /// items 5 and 10): `local` becomes false and the stamp goes. The
    /// size and the SHA-256 stay. With `source_url`, the row keeps the
    /// address of the copy on the host. With `removed_at`, the row records
    /// the time of the removal of a pending file.
    ///
    /// # Errors
    ///
    /// Gives [`CollectionErrorKind::NotFound`] when the file does not
    /// exist.
    pub fn set_library_file_removed(
        &self,
        id: LibraryFileId,
        source_url: Option<&str>,
        removed_at: Option<i64>,
    ) -> Result<(), CollectionError> {
        let changed = self.db.execute(
            "UPDATE library_files
             SET local = 0, stamp = NULL, source_url = COALESCE(?2, source_url), removed_at = ?3
             WHERE id = ?1",
            params![id.0, source_url, removed_at],
        )?;
        if changed == 0 {
            return Err(CollectionError::with_kind(
                CollectionErrorKind::NotFound,
                format!("library file {} does not exist", id.0),
            ));
        }
        Ok(())
    }

    /// Give a library file the address that a feed uses for it. This
    /// changes no other column (ADR 0231 item 12).
    ///
    /// # Errors
    ///
    /// Gives [`CollectionErrorKind::NotFound`] when the file does not
    /// exist.
    pub fn set_library_file_source_url(
        &self,
        id: LibraryFileId,
        source_url: &str,
    ) -> Result<(), CollectionError> {
        let changed = self.db.execute(
            "UPDATE library_files SET source_url = ?2 WHERE id = ?1",
            params![id.0, source_url],
        )?;
        if changed == 0 {
            return Err(CollectionError::with_kind(
                CollectionErrorKind::NotFound,
                format!("library file {} does not exist", id.0),
            ));
        }
        Ok(())
    }

    /// Record that a removed pending file has its bytes again: `local`
    /// becomes true, `imported_at` is now and `removed_at` goes (ADR 0105
    /// item 10).
    ///
    /// # Errors
    ///
    /// Gives [`CollectionErrorKind::NotFound`] when the file does not
    /// exist.
    pub fn restore_library_file(
        &self,
        id: LibraryFileId,
        stamp: Option<&str>,
    ) -> Result<(), CollectionError> {
        let changed = self.db.execute(
            "UPDATE library_files
             SET local = 1, stamp = ?2, imported_at = ?3, removed_at = NULL
             WHERE id = ?1",
            params![id.0, stamp, now()],
        )?;
        if changed == 0 {
            return Err(CollectionError::with_kind(
                CollectionErrorKind::NotFound,
                format!("library file {} does not exist", id.0),
            ));
        }
        Ok(())
    }

    /// Use the rules of a workspace that holds no assets, or `None` for a
    /// workspace that holds assets (ADR 0105 item 1). With the rules,
    /// the function records the time that the mode `off` began, if it
    /// did not begin before. A pending file is a file that came in after
    /// this time. A file from before stays (ADR 0105 items 8, 12 and 13).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_asset_rules(
        &mut self,
        rules: Option<AssetRules>,
        now: i64,
    ) -> Result<(), CollectionError> {
        let began = self.setting(ASSETS_OFF_SINCE)?.is_some();
        match (&rules, began) {
            (Some(_), false) => self.set_setting(ASSETS_OFF_SINCE, &Value::from(now))?,
            (None, true) => {
                self.db
                    .execute("DELETE FROM settings WHERE key = ?1", [ASSETS_OFF_SINCE])?;
            }
            _ => {}
        }
        self.asset_rules = rules;
        Ok(())
    }

    /// The rules of a workspace that holds no assets. `None` means that
    /// the workspace holds assets (ADR 0105 item 1).
    #[must_use]
    pub fn asset_rules(&self) -> Option<&AssetRules> {
        self.asset_rules.as_ref()
    }

    /// The time that the mode `off` began, in seconds after the Unix
    /// epoch. `None` while the workspace holds assets.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn assets_off_since(&self) -> Result<Option<i64>, CollectionError> {
        Ok(self.setting(ASSETS_OFF_SINCE)?.and_then(|v| v.as_i64()))
    }

    /// Record a download as queued. A download that failed before is
    /// queued again, and loses its message (ADR 0204 item 9).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails, or when the library
    /// file does not exist.
    pub fn queue_download(&self, file: LibraryFileId) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO downloads (library_file_id, state, message, added_at)
             VALUES (?1, 'queued', NULL, ?2)
             ON CONFLICT (library_file_id)
             DO UPDATE SET state = 'queued', message = NULL",
            params![file.0, now()],
        )?;
        Ok(())
    }

    /// The name, source and HTTP version of a partial file.
    pub(crate) fn download_part(
        &self,
        file: LibraryFileId,
    ) -> Result<Option<DownloadPart>, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT name, source, version FROM download_parts WHERE library_file_id = ?1",
                [file.0],
                |r| {
                    Ok(DownloadPart {
                        name: r.get(0)?,
                        source: r.get(1)?,
                        version: r.get(2)?,
                    })
                },
            )
            .optional()?)
    }

    pub(crate) fn set_download_part(
        &self,
        file: LibraryFileId,
        name: &str,
        source: &str,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO download_parts (library_file_id, name, source) VALUES (?1, ?2, ?3)
             ON CONFLICT (library_file_id) DO UPDATE SET name = excluded.name, source = excluded.source, version = NULL",
            params![file.0, name, source],
        )?;
        Ok(())
    }

    pub(crate) fn set_download_version(
        &self,
        file: LibraryFileId,
        version: Option<&str>,
    ) -> Result<(), CollectionError> {
        let changed = self.db.execute(
            "UPDATE download_parts SET version = ?2 WHERE library_file_id = ?1",
            params![file.0, version],
        )?;
        if changed == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows.into());
        }
        Ok(())
    }

    pub(crate) fn remove_download_part(&self, file: LibraryFileId) -> Result<(), CollectionError> {
        self.db.execute(
            "DELETE FROM download_parts WHERE library_file_id = ?1",
            [file.0],
        )?;
        Ok(())
    }

    /// Record that a download failed, with the reason.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn fail_download(&self, file: LibraryFileId, message: &str) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE downloads SET state = 'failed', message = ?2 WHERE library_file_id = ?1",
            params![file.0, message],
        )?;
        Ok(())
    }

    /// Remove the record of a download. A file with no record is not an
    /// error.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn remove_download(&self, file: LibraryFileId) -> Result<(), CollectionError> {
        self.db
            .execute("DELETE FROM downloads WHERE library_file_id = ?1", [file.0])?;
        Ok(())
    }

    /// Each download that is not complete, the oldest first.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn downloads(&self) -> Result<Vec<DownloadRow>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT library_file_id, state, message, added_at FROM downloads
             ORDER BY added_at, library_file_id",
        )?;
        let rows = statement.query_map([], |r| {
            Ok(DownloadRow {
                library_file_id: LibraryFileId(r.get(0)?),
                state: r.get(1)?,
                message: r.get(2)?,
                added_at: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Remove the row of a file of a release folder. The file in the
    /// folder does not change.
    ///
    /// # Errors
    ///
    /// Gives [`CollectionErrorKind::NotFound`] when the file does not
    /// exist.
    pub fn remove_library_file(&self, id: LibraryFileId) -> Result<(), CollectionError> {
        let changed = self
            .db
            .execute("DELETE FROM library_files WHERE id = ?1", [id.0])?;
        if changed == 0 {
            return Err(CollectionError::with_kind(
                CollectionErrorKind::NotFound,
                format!("library file {} does not exist", id.0),
            ));
        }
        Ok(())
    }

    /// Keep the row of a file that Studio saw on a host. A later call
    /// with the same host and path replaces the row, and clears a
    /// SHA-256 from an earlier call (ADR 0036 item 6).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn put_host_file(
        &self,
        connector: ConnectorId,
        path: &str,
        size: u64,
        stamp: &Stamp,
    ) -> Result<(), CollectionError> {
        let size = i64::try_from(size).unwrap_or(i64::MAX);
        self.db.execute(
            "INSERT INTO host_files (connector_id, path, size, version, sha256, seen_at)
             VALUES (?1, ?2, ?3, ?4, NULL, ?5)
             ON CONFLICT (connector_id, path)
             DO UPDATE SET size = ?3, version = ?4, seen_at = ?5,
                 sha256 = CASE WHEN host_files.version = ?4 THEN host_files.sha256 ELSE NULL END",
            params![connector.0, path, size, stamp.as_str(), now()],
        )?;
        Ok(())
    }

    /// One file that Studio saw on a host, or `None` when it has no row
    /// at this path (ADR 0036 item 4 and item 6).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn host_file(
        &self,
        connector: ConnectorId,
        path: &str,
    ) -> Result<Option<HostFile>, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT connector_id, path, size, version, sha256, seen_at FROM host_files
                 WHERE connector_id = ?1 AND path = ?2",
                params![connector.0, path],
                host_file_row,
            )
            .optional()?)
    }

    /// Add an upload with no part yet (ADR 0059 item 1).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn add_upload(&self, upload: &UploadRow) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO uploads (id, feed_id, name, size, replace, received, updated_at, replaces, connector_id, path)
             VALUES (?1, ?2, ?3, ?4, ?5, '[]', ?6, ?7, ?8, ?9)",
            params![
                upload.id,
                match &upload.target { UploadTarget::Feed(id) => Some(id.0), UploadTarget::Host { .. } => None },
                upload.name,
                i64::try_from(upload.size).unwrap_or(i64::MAX),
                upload.replace,
                i64::try_from(upload.updated_at).unwrap_or(i64::MAX),
                upload.replaces,
                match &upload.target { UploadTarget::Host { connector, .. } => Some(connector.0), UploadTarget::Feed(_) => None },
                match &upload.target { UploadTarget::Host { path, .. } => Some(path), UploadTarget::Feed(_) => None }
            ],
        )?;
        Ok(())
    }

    fn upload_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<UploadRow> {
        let received: String = row.get(5)?;
        let mut received: Vec<u32> = serde_json::from_str(&received).unwrap_or_default();
        received.sort_unstable();
        received.dedup();
        Ok(UploadRow {
            id: row.get(0)?,
            target: match row.get::<_, Option<i64>>(1)? {
                Some(id) => UploadTarget::Feed(FeedId(id)),
                None => UploadTarget::Host {
                    connector: ConnectorId(row.get(8)?),
                    path: row.get(9)?,
                },
            },
            name: row.get(2)?,
            size: u64::try_from(row.get::<_, i64>(3)?).unwrap_or(0),
            replace: row.get(4)?,
            replaces: row.get(7)?,
            received,
            updated_at: u64::try_from(row.get::<_, i64>(6)?).unwrap_or(0),
        })
    }

    /// One upload by its ID.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] of kind `NotFound` when there is no such
    /// upload, and one of kind `Database` when SQLite fails.
    pub fn upload(&self, id: &str) -> Result<UploadRow, CollectionError> {
        self.db
            .query_row(
                "SELECT id, feed_id, name, size, replace, received, updated_at, replaces, connector_id, path
                 FROM uploads WHERE id = ?1",
                [id],
                Self::upload_from_row,
            )
            .optional()?
            .ok_or_else(|| {
                CollectionError::with_kind(CollectionErrorKind::NotFound, format!("upload {id}"))
            })
    }

    /// The open uploads of a feed, the oldest first.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn uploads_of_feed(&self, feed: FeedId) -> Result<Vec<UploadRow>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT id, feed_id, name, size, replace, received, updated_at, replaces, connector_id, path
             FROM uploads WHERE feed_id = ?1 ORDER BY updated_at, id",
        )?;
        let rows = statement.query_map([feed.0], Self::upload_from_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The uploads with no new part since `before` (a Unix time).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn uploads_older_than(&self, before: u64) -> Result<Vec<UploadRow>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT id, feed_id, name, size, replace, received, updated_at, replaces, connector_id, path
             FROM uploads WHERE updated_at < ?1 ORDER BY updated_at, id",
        )?;
        let rows = statement.query_map(
            [i64::try_from(before).unwrap_or(i64::MAX)],
            Self::upload_from_row,
        )?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Record that Studio has part `part` of an upload, in one statement,
    /// so that two parts at the same time cannot lose one. A part that
    /// comes again changes nothing except the time.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] of kind `NotFound` when there is no such
    /// upload, and one of kind `Database` when SQLite fails.
    pub fn record_upload_part(&self, id: &str, part: u32, now: u64) -> Result<(), CollectionError> {
        let changed = self.db.execute(
            "UPDATE uploads SET
                 received = (SELECT json_group_array(v) FROM (
                     SELECT value AS v FROM json_each(uploads.received)
                     UNION SELECT ?2 ORDER BY v)),
                 updated_at = ?3
             WHERE id = ?1",
            params![id, part, i64::try_from(now).unwrap_or(i64::MAX)],
        )?;
        if changed == 0 {
            return Err(CollectionError::with_kind(
                CollectionErrorKind::NotFound,
                format!("upload {id}"),
            ));
        }
        Ok(())
    }

    /// Remove an upload row. Gives true when the row was there.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn remove_upload(&self, id: &str) -> Result<bool, CollectionError> {
        Ok(self.db.execute("DELETE FROM uploads WHERE id = ?1", [id])? > 0)
    }

    /// The blob records that a host keeps, in the sequence of the paths
    /// (ADR 0050 item 6).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn kept_blobs(&self, connector: ConnectorId) -> Result<Vec<KeptBlob>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT path, sha256, size FROM kept_blobs WHERE connector_id = ?1 ORDER BY path",
        )?;
        let rows = statement.query_map([connector.0], |row| {
            Ok(KeptBlob {
                path: row.get(0)?,
                sha256: row.get(1)?,
                size: u64::try_from(row.get::<_, i64>(2)?).unwrap_or(0),
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Replace the blob records of a host with `blobs`, in one transaction.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails. The records then do
    /// not change.
    pub fn replace_kept_blobs(
        &mut self,
        connector: ConnectorId,
        blobs: &[KeptBlob],
    ) -> Result<(), CollectionError> {
        let tx = self.db.transaction()?;
        tx.execute(
            "DELETE FROM kept_blobs WHERE connector_id = ?1",
            [connector.0],
        )?;
        for blob in blobs {
            tx.execute(
                "INSERT INTO kept_blobs (connector_id, path, sha256, size) VALUES (?1, ?2, ?3, ?4)",
                params![
                    connector.0,
                    blob.path,
                    blob.sha256,
                    i64::try_from(blob.size).unwrap_or(i64::MAX)
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Each file that Studio saw on a host, by path (ADR 0036 item 4 and
    /// item 6).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn host_files(&self, connector: ConnectorId) -> Result<Vec<HostFile>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT connector_id, path, size, version, sha256, seen_at FROM host_files
             WHERE connector_id = ?1 ORDER BY path",
        )?;
        let rows = statement.query_map([connector.0], host_file_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Remove the row of a file that Studio no longer sees on a host. A
    /// path with no row is not an error.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn remove_host_file(
        &self,
        connector: ConnectorId,
        path: &str,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "DELETE FROM host_files WHERE connector_id = ?1 AND path = ?2",
            params![connector.0, path],
        )?;
        Ok(())
    }

    /// Keep the SHA-256 that Studio read from a host file. Studio reads
    /// it only when the size agrees with a library file (ADR 0036 item
    /// 6).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_host_file_sha(
        &self,
        connector: ConnectorId,
        path: &str,
        sha256: &str,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "UPDATE host_files SET sha256 = ?3 WHERE connector_id = ?1 AND path = ?2",
            params![connector.0, path, sha256],
        )?;
        Ok(())
    }

    /// Keep the row of a host operation that the user started in a draft
    /// (ADR 0036 item 4 and item 12).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn add_draft_operation(
        &self,
        feed: FeedId,
        kind: DraftOperationKind,
        library_file: Option<LibraryFileId>,
        connector: ConnectorId,
        path: &str,
    ) -> Result<DraftOperationId, CollectionError> {
        self.db.execute(
            "INSERT INTO draft_operations (feed_id, kind, library_file_id, connector_id, path, added_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                feed.0,
                kind.as_str(),
                library_file.map(|f| f.0),
                connector.0,
                path,
                now()
            ],
        )?;
        Ok(DraftOperationId(self.db.last_insert_rowid()))
    }

    /// Add the hold of an old copy to a draft (ADR 0148 item 7). A second
    /// hold of the same copy replaces the first.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn add_hold_operation(
        &self,
        feed: FeedId,
        connector: ConnectorId,
        path: &str,
        to_connector: ConnectorId,
        wait_days: u32,
    ) -> Result<DraftOperationId, CollectionError> {
        self.db.execute(
            "DELETE FROM draft_operations
             WHERE feed_id = ?1 AND kind = 'hold' AND connector_id = ?2 AND path = ?3",
            params![feed.0, connector.0, path],
        )?;
        self.db.execute(
            "INSERT INTO draft_operations
                 (feed_id, kind, connector_id, path, added_at, to_connector_id, wait_days)
             VALUES (?1, 'hold', ?2, ?3, ?4, ?5, ?6)",
            params![feed.0, connector.0, path, now(), to_connector.0, wait_days],
        )?;
        Ok(DraftOperationId(self.db.last_insert_rowid()))
    }

    /// Record the old copy of a write. A record of the same copy gets the
    /// new values (ADR 0148 item 7).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn add_old_copy(
        &self,
        feed: FeedId,
        connector: ConnectorId,
        path: &str,
        to_connector: Option<ConnectorId>,
        moved_at: i64,
        wait_days: u32,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO old_copies (feed_id, connector_id, path, to_connector_id, moved_at, wait_days)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (feed_id, connector_id, path) DO UPDATE SET
                 to_connector_id = excluded.to_connector_id,
                 moved_at = excluded.moved_at,
                 wait_days = excluded.wait_days",
            params![
                feed.0,
                connector.0,
                path,
                to_connector.map(|c| c.0),
                moved_at,
                wait_days
            ],
        )?;
        Ok(())
    }

    /// Each recorded old copy of a feed, in the sequence of the records.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn old_copies(&self, feed: FeedId) -> Result<Vec<OldCopy>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT id, feed_id, connector_id, path, to_connector_id, moved_at, wait_days
             FROM old_copies WHERE feed_id = ?1 ORDER BY id",
        )?;
        let rows = statement.query_map([feed.0], |r| {
            Ok(OldCopy {
                id: r.get(0)?,
                feed_id: FeedId(r.get(1)?),
                connector_id: ConnectorId(r.get(2)?),
                path: r.get(3)?,
                to_connector_id: r.get::<_, Option<i64>>(4)?.map(ConnectorId),
                moved_at: r.get(5)?,
                wait_days: r.get(6)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Remove one record of an old copy of a feed. The file does not change.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn remove_old_copy(&self, feed: FeedId, record: i64) -> Result<(), CollectionError> {
        self.db.execute(
            "DELETE FROM old_copies WHERE feed_id = ?1 AND id = ?2",
            params![feed.0, record],
        )?;
        Ok(())
    }

    /// The feeds that keep an old copy at this path (ADR 0299 items 76 to
    /// 94).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn old_copy_feeds_at(
        &self,
        connector: ConnectorId,
        path: &str,
    ) -> Result<Vec<FeedId>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT DISTINCT feed_id FROM old_copies
             WHERE connector_id = ?1 AND path = ?2 ORDER BY feed_id",
        )?;
        let rows = statement.query_map(params![connector.0, path], |r| Ok(FeedId(r.get(0)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Remove each record of an old copy at this path (ADR 0148 item 13).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn remove_old_copies_at(
        &self,
        connector: ConnectorId,
        path: &str,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "DELETE FROM old_copies WHERE connector_id = ?1 AND path = ?2",
            params![connector.0, path],
        )?;
        Ok(())
    }

    /// Each host operation of a draft, in the sequence that the user
    /// started them (ADR 0036 item 4 and item 12).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn draft_operations(&self, feed: FeedId) -> Result<Vec<DraftOperation>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT id, feed_id, kind, library_file_id, connector_id, path, added_at,
                    to_connector_id, wait_days
             FROM draft_operations WHERE feed_id = ?1 ORDER BY id",
        )?;
        let rows = statement.query_map([feed.0], draft_operation_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Remove each host operation of a draft (ADR 0036 item 5).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn remove_draft_operations(&self, feed: FeedId) -> Result<(), CollectionError> {
        self.db
            .execute("DELETE FROM draft_operations WHERE feed_id = ?1", [feed.0])?;
        Ok(())
    }

    /// Remove each host operation of a draft that started at or after `time`
    /// (ADR 0148 item 18).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn remove_draft_operations_since(
        &self,
        feed: FeedId,
        time: i64,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "DELETE FROM draft_operations WHERE feed_id = ?1 AND added_at >= ?2",
            params![feed.0, time],
        )?;
        Ok(())
    }

    /// Remove one host operation of a draft (ADR 0036 item 12). The route
    /// that lets the user take back a copy or a deletion before the write
    /// uses this.
    ///
    /// # Errors
    ///
    /// Gives [`CollectionErrorKind::NotFound`] when the operation does not
    /// exist for this feed, or a [`CollectionError`] when SQLite fails.
    pub fn remove_draft_operation(
        &self,
        feed: FeedId,
        id: DraftOperationId,
    ) -> Result<(), CollectionError> {
        let changed = self.db.execute(
            "DELETE FROM draft_operations WHERE id = ?1 AND feed_id = ?2",
            params![id.0, feed.0],
        )?;
        if changed == 0 {
            return Err(CollectionError::with_kind(
                CollectionErrorKind::NotFound,
                format!(
                    "draft operation {} does not exist for feed {}",
                    id.0, feed.0
                ),
            ));
        }
        Ok(())
    }

    /// Keep a snapshot of a live file. A snapshot does not change after this.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn add_snapshot(
        &self,
        id: FeedId,
        version: &Version,
        xml: &[u8],
    ) -> Result<SnapshotId, CollectionError> {
        self.db.execute(
            "INSERT INTO snapshots (feed_id, version, xml, taken_at) VALUES (?1, ?2, ?3, ?4)",
            params![id.0, version.as_str(), xml, now()],
        )?;
        Ok(SnapshotId(self.db.last_insert_rowid()))
    }

    /// The record of the check for a change from outside (ADR 0259).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn outside_check(&self, id: FeedId) -> Result<Option<OutsideRow>, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT seen_sha, previous_sha, kept_sha, result_sha, changed, moved_url, folder_result, seen_date, public_date, studio_date
                 FROM outside_checks WHERE feed_id = ?1",
                [id.0],
                |r| {
                    Ok(OutsideRow {
                        seen_sha: r.get(0)?,
                        previous_sha: r.get(1)?,
                        kept_sha: r.get(2)?,
                        result_sha: r.get(3)?,
                        changed: r.get(4)?,
                        moved_url: r.get(5)?,
                        folder_result: r.get(6)?,
                        seen_date: r.get(7)?,
                        public_date: r.get(8)?,
                        studio_date: r.get(9)?,
                    })
                },
            )
            .optional()?)
    }

    /// Replace the record of the check for a change from outside.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn set_outside_check(&self, id: FeedId, row: &OutsideRow) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT OR REPLACE INTO outside_checks
             (feed_id, seen_sha, previous_sha, kept_sha, result_sha, changed, moved_url, folder_result, seen_date, public_date, studio_date)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                id.0,
                row.seen_sha,
                row.previous_sha,
                row.kept_sha,
                row.result_sha,
                row.changed,
                row.moved_url,
                row.folder_result,
                row.seen_date,
                row.public_date,
                row.studio_date
            ],
        )?;
        Ok(())
    }

    /// The snapshots of a feed, the newest first.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn snapshots(&self, id: FeedId) -> Result<Vec<SnapshotInfo>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT id, version, taken_at FROM snapshots WHERE feed_id = ?1 ORDER BY id DESC",
        )?;
        let rows = statement.query_map([id.0], |r| {
            Ok(SnapshotInfo {
                id: SnapshotId(r.get(0)?),
                version: Version::new(r.get::<_, String>(1)?),
                taken_at: r.get(2)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Give the bytes of the snapshot that matches the last recorded version.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn recorded_snapshot_xml(&self, row: &FeedRow) -> Result<Option<Vec<u8>>, CollectionError> {
        let Some(version) = &row.last_version else {
            return Ok(None);
        };
        Ok(self
            .db
            .query_row(
                "SELECT xml FROM snapshots WHERE feed_id = ?1 AND version = ?2 ORDER BY id DESC LIMIT 1",
                params![row.id.0, version.as_str()],
                |r| r.get(0),
            )
            .optional()?)
    }

    /// The bytes of a snapshot of a feed.
    ///
    /// # Errors
    ///
    /// Gives [`CollectionErrorKind::NotFound`] when the feed has no such
    /// snapshot.
    pub fn snapshot_xml(
        &self,
        id: FeedId,
        snapshot: SnapshotId,
    ) -> Result<Vec<u8>, CollectionError> {
        self.db
            .query_row(
                "SELECT xml FROM snapshots WHERE id = ?1 AND feed_id = ?2",
                [snapshot.0, id.0],
                |r| r.get(0),
            )
            .optional()?
            .ok_or_else(|| {
                CollectionError::with_kind(
                    CollectionErrorKind::NotFound,
                    format!("feed {} has no snapshot {}", id.0, snapshot.0),
                )
            })
    }

    /// Run `read` while the rows of `feed_credits` and `feed_recipients` of
    /// each feed in `feeds` that has a draft come from that draft (ADR 0245
    /// item 12). A review then sees the drafts that it writes. The function
    /// rolls the rows back before it returns, so the index keeps the rows of
    /// the written feeds. A draft that is not a feed keeps the rows of its
    /// feed.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails or when `read` fails.
    pub(crate) fn with_draft_rows<T>(
        &self,
        feeds: &[FeedId],
        read: impl FnOnce() -> Result<T, CollectionError>,
    ) -> Result<T, CollectionError> {
        let tx = self.db.unchecked_transaction()?;
        for &id in feeds {
            let Some(draft) = self.draft(id)? else {
                continue;
            };
            let Ok(doc) = Document::parse_bytes(&draft.draft_xml) else {
                continue;
            };
            let Ok(feed) = Feed::read(&doc) else {
                continue;
            };
            put_credits(&tx, id, feed.credit_places())?;
            put_recipients(&tx, id, feed.recipient_places())?;
        }
        let result = read();
        tx.rollback()?;
        result
    }

    /// Each row of `feed_credits`, by feed ID and then by name (ADR 0203
    /// item 10).
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails, or when a stored list
    /// of places is not valid.
    pub fn feed_credits(&self) -> Result<Vec<CreditRow>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT feed_id, name, role, grp, img, href, npub, feed_guid, feed_url, places
             FROM feed_credits ORDER BY feed_id, name, role, grp, href, npub, rowid",
        )?;
        let rows = statement.query_map([], |r| {
            let row = CreditRow {
                feed_id: FeedId(r.get(0)?),
                name: r.get(1)?,
                role: r.get(2)?,
                group: r.get(3)?,
                img: r.get(4)?,
                href: r.get(5)?,
                npub: r.get(6)?,
                feed_guid: r.get(7)?,
                feed_url: r.get(8)?,
                places: Vec::new(),
            };
            Ok((row, r.get::<_, String>(9)?))
        })?;
        let mut found = Vec::new();
        for row in rows {
            let (mut credit, places) = row?;
            credit.places = serde_json::from_str(&places).map_err(|e| {
                CollectionError::new(format!("the places of a credit are not valid: {e}"))
            })?;
            found.push(credit);
        }
        Ok(found)
    }

    /// Give each credit and its places one time for the `People` lists.
    ///
    /// Credits that differ only in the feed that they name give one row. Its
    /// places are in the sequence of the feed. The last credit gives `img`,
    /// as [`put_credits`] does for one row.
    pub(crate) fn people_credits(&self) -> Result<Vec<CreditRow>, CollectionError> {
        let order = |place: &CreditPlace| match place {
            CreditPlace::Channel => 0,
            CreditPlace::Item { number, .. } => number.unwrap_or(u32::MAX),
        };
        let last = |row: &CreditRow| row.places.iter().map(order).max();
        let mut rows: Vec<CreditRow> = Vec::new();
        for row in self.feed_credits()? {
            if let Some(previous) = rows.last_mut().filter(|previous| {
                previous.feed_id == row.feed_id
                    && previous.name == row.name
                    && previous.role == row.role
                    && previous.group == row.group
                    && previous.href == row.href
                    && previous.npub == row.npub
            }) {
                // Equal places keep the sequence of the feed, which `feed_credits` gives.
                if last(&row) >= last(previous) {
                    previous.img.clone_from(&row.img);
                }
                for place in row.places {
                    if !previous.places.contains(&place) {
                        previous.places.push(place);
                    }
                }
                previous.places.sort_by_key(order);
            } else {
                rows.push(row);
            }
        }
        Ok(rows)
    }

    /// Each recipient that the collection knows: from a feed that Studio
    /// read, or from a wallet of a person (ADR 0207 items 2 to 5, ADR 0203).
    ///
    /// The list has each identity one time. The name and the type come from
    /// the feed row with the highest `seen_at`. A wallet of a person always
    /// gives the name of the person, because the user owns that name. Its
    /// type replaces the type of the feeds when it is not empty. `saved_id`
    /// is the person ID. The sequence is by name, then by address, with no
    /// regard to capital letters.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn known_recipients(&self) -> Result<Vec<KnownRecipient>, CollectionError> {
        let mut found: HashMap<(String, String, String), RecipientAgg> = HashMap::new();

        let mut statement = self.db.prepare(
            "SELECT feed_id, address, custom_key, custom_value, name, recipient_type, seen_at
             FROM feed_recipients",
        )?;
        let rows = statement.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, i64>(6)?,
            ))
        })?;
        for row in rows {
            let (feed_id, address, custom_key, custom_value, name, recipient_type, seen_at) = row?;
            let key = (address.clone(), custom_key.clone(), custom_value.clone());
            let agg = found
                .entry(key)
                .or_insert_with(|| RecipientAgg::new(address, custom_key, custom_value));
            agg.feeds.insert(feed_id);
            agg.consider(seen_at, name, recipient_type);
        }
        drop(statement);

        let mut statement = self.db.prepare(
            "SELECT p.id, w.address, w.custom_key, w.custom_value, p.name, w.recipient_type
             FROM person_wallets w JOIN people p ON p.id = w.person_id",
        )?;
        let rows = statement.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
            ))
        })?;
        for row in rows {
            let (person_id, address, custom_key, custom_value, name, recipient_type) = row?;
            let key = (address.clone(), custom_key.clone(), custom_value.clone());
            let agg = found
                .entry(key)
                .or_insert_with(|| RecipientAgg::new(address, custom_key, custom_value));
            agg.saved_id = Some(person_id);
            let recipient_type = non_empty(recipient_type).or(agg.recipient_type.take());
            agg.consider(i64::MAX, Some(name), recipient_type);
        }
        drop(statement);

        let mut list: Vec<KnownRecipient> = found.into_values().map(RecipientAgg::finish).collect();
        list.sort_by_cached_key(|recipient| {
            let name = recipient.name.as_deref().unwrap_or_default();
            (
                crate::people::name_order_key(name),
                name.to_lowercase(),
                recipient.address.clone(),
                recipient.custom_key.clone(),
                recipient.custom_value.clone(),
            )
        });
        Ok(list)
    }

    pub(crate) fn db(&self) -> &Connection {
        &self.db
    }
}

/// A row of `change_sets` (ADR 0207 item 26).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeSetRow {
    /// The ID.
    pub id: i64,
    /// The operation, as JSON text.
    pub operation: String,
    /// The recipient key, as JSON text.
    pub recipient: String,
    /// The Unix time when the user made the change set.
    pub made_at: i64,
    /// The person of a person operation, or `None`.
    pub person_id: Option<i64>,
    /// True after Studio writes a feed of the change set.
    pub undo_closed: bool,
}

/// A row of `change_set_feeds`: the outcome for one feed, and the draft of
/// the feed from before the change (ADR 0207 items 26 and 27).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeSetFeedRow {
    /// The feed.
    pub feed_id: FeedId,
    /// The outcome, as JSON text.
    pub outcome: String,
    /// The draft from before the change. `None` when the feed had no draft
    /// or the outcome is not a change.
    pub before: Option<DraftRow>,
    /// True when the feed had a draft before the change.
    pub had_draft: bool,
    /// The media host before the change set changed it.
    pub before_files_connector_id: Option<ConnectorId>,
    /// The saved media host before the change set changed it.
    pub before_files_connector_kept: Option<i64>,
    /// The Unix time when Studio wrote the feed after the change.
    pub written_at: Option<i64>,
    /// True when a Catalog step changed the feed again after a write.
    pub reopened: bool,
}

impl Collection {
    /// Add a change set. `person_id` is the person of a person operation.
    /// Gives its ID.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn add_change_set(
        &self,
        operation: &str,
        recipient: &str,
        made_at: i64,
        person_id: Option<i64>,
    ) -> Result<i64, CollectionError> {
        self.db.execute(
            "INSERT INTO change_sets (operation, recipient, made_at, person_id)
             VALUES (?1, ?2, ?3, ?4)",
            params![operation, recipient, made_at, person_id],
        )?;
        Ok(self.db.last_insert_rowid())
    }

    /// Add a feed row or put a written feed back in the write plan.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn add_change_set_feed(
        &self,
        change_set: i64,
        row: &ChangeSetFeedRow,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO change_set_feeds
                 (change_set_id, feed_id, outcome, before_xml, before_base_xml,
                  before_base_version, had_draft, written_at,
                  before_files_connector_id, before_files_connector_kept, reopened)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT (change_set_id, feed_id) DO UPDATE SET
                 before_xml = excluded.before_xml,
                 before_base_xml = excluded.before_base_xml,
                 before_base_version = excluded.before_base_version,
                 had_draft = excluded.had_draft,
                 before_files_connector_id = excluded.before_files_connector_id,
                 before_files_connector_kept = excluded.before_files_connector_kept,
                 written_at = NULL,
                 reopened = 1
             WHERE excluded.reopened = 1 AND change_set_feeds.written_at IS NOT NULL",
            params![
                change_set,
                row.feed_id.0,
                row.outcome,
                row.before.as_ref().map(|d| d.draft_xml.as_slice()),
                row.before.as_ref().map(|d| d.base_xml.as_slice()),
                row.before
                    .as_ref()
                    .and_then(|d| d.base_version.as_ref().map(Version::as_str)),
                row.had_draft,
                row.written_at,
                row.before_files_connector_id.map(|c| c.0),
                row.before_files_connector_kept,
                row.reopened,
            ],
        )?;
        Ok(())
    }

    /// Each change set, the oldest first.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn change_set_rows(&self) -> Result<Vec<ChangeSetRow>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT id, operation, recipient, made_at, person_id, undo_closed FROM change_sets ORDER BY id",
        )?;
        let rows = statement
            .query_map([], |r| {
                Ok(ChangeSetRow {
                    id: r.get(0)?,
                    operation: r.get(1)?,
                    recipient: r.get(2)?,
                    made_at: r.get(3)?,
                    person_id: r.get(4)?,
                    undo_closed: r.get(5)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    /// The row of one change set, or `None`.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn change_set_row(&self, id: i64) -> Result<Option<ChangeSetRow>, CollectionError> {
        Ok(self
            .db
            .query_row(
                "SELECT id, operation, recipient, made_at, person_id, undo_closed FROM change_sets WHERE id = ?1",
                [id],
                |r| {
                    Ok(ChangeSetRow {
                        id: r.get(0)?,
                        operation: r.get(1)?,
                        recipient: r.get(2)?,
                        made_at: r.get(3)?,
                        person_id: r.get(4)?,
                        undo_closed: r.get(5)?,
                    })
                },
            )
            .optional()?)
    }

    /// The feed rows of a change set, in the sequence of the feed IDs.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn change_set_feed_rows(
        &self,
        change_set: i64,
    ) -> Result<Vec<ChangeSetFeedRow>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT feed_id, outcome, before_xml, before_base_xml, before_base_version,
                    had_draft, written_at, before_files_connector_id,
                    before_files_connector_kept, reopened
             FROM change_set_feeds WHERE change_set_id = ?1 ORDER BY feed_id",
        )?;
        let rows = statement
            .query_map([change_set], |r| {
                let before_xml: Option<Vec<u8>> = r.get(2)?;
                let before_base_xml: Option<Vec<u8>> = r.get(3)?;
                let before_base_version: Option<String> = r.get(4)?;
                Ok(ChangeSetFeedRow {
                    feed_id: FeedId(r.get(0)?),
                    outcome: r.get(1)?,
                    before: before_xml.map(|draft_xml| DraftRow {
                        base_version: before_base_version.map(Version::new),
                        base_xml: before_base_xml.unwrap_or_default(),
                        draft_xml,
                    }),
                    had_draft: r.get(5)?,
                    written_at: r.get(6)?,
                    before_files_connector_id: r.get::<_, Option<i64>>(7)?.map(ConnectorId),
                    before_files_connector_kept: r.get(8)?,
                    reopened: r.get(9)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    /// Give the Catalog step numbers in ascending sequence. Omit steps with no rows.
    pub(crate) fn catalog_step_ids(&self, id: i64) -> Result<Vec<i64>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT step FROM catalog_step_feeds WHERE change_set_id = ?1
             UNION
             SELECT step FROM catalog_step_kept_levels WHERE change_set_id = ?1
             ORDER BY step",
        )?;
        let steps = statement
            .query_map([id], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(steps)
    }

    pub(crate) fn add_catalog_step(&self, id: i64) -> Result<i64, CollectionError> {
        let step: i64 = self.db.query_row(
            "UPDATE change_sets SET last_catalog_step = last_catalog_step + 1
             WHERE id = ?1 RETURNING last_catalog_step",
            [id],
            |row| row.get(0),
        )?;
        self.db.execute(
            "INSERT INTO catalog_steps (change_set_id, step) VALUES (?1, ?2)",
            params![id, step],
        )?;
        Ok(step)
    }

    pub(crate) fn add_catalog_step_feed(
        &self,
        id: i64,
        step: i64,
        feed: FeedId,
        before: Option<&DraftRow>,
        after: Option<&DraftRow>,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO catalog_step_feeds
             (change_set_id, step, feed_id, before_xml, before_base_xml, before_base_version,
              after_xml, after_base_xml)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                id,
                step,
                feed.0,
                before.map(|d| &d.draft_xml),
                before.map(|d| &d.base_xml),
                before.and_then(|d| d.base_version.as_ref().map(Version::as_str)),
                after.map(|d| &d.draft_xml),
                after.map(|d| &d.base_xml)
            ],
        )?;
        Ok(())
    }

    pub(crate) fn catalog_step_feeds(
        &self,
        id: i64,
        step: i64,
    ) -> Result<Vec<CatalogStepFeed>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT feed_id, before_xml, before_base_xml, before_base_version,
                    after_xml, after_base_xml
             FROM catalog_step_feeds WHERE change_set_id = ?1 AND step = ?2 ORDER BY feed_id",
        )?;
        Ok(statement
            .query_map(params![id, step], |row| {
                let xml: Option<Vec<u8>> = row.get(1)?;
                let base_xml: Option<Vec<u8>> = row.get(2)?;
                let version: Option<String> = row.get(3)?;
                let after_base_xml: Option<Vec<u8>> = row.get(5)?;
                Ok(CatalogStepFeed {
                    feed: FeedId(row.get(0)?),
                    before: xml.map(|draft_xml| DraftRow {
                        draft_xml,
                        base_xml: base_xml.unwrap_or_default(),
                        base_version: version.map(Version::new),
                    }),
                    after: row
                        .get::<_, Option<Vec<u8>>>(4)?
                        .map(|xml| (xml, after_base_xml.unwrap_or_default())),
                })
            })?
            .collect::<Result<_, _>>()?)
    }

    pub(crate) fn add_catalog_step_kept_level(
        &self,
        id: i64,
        step: i64,
        upper: FeedId,
        lower: FeedId,
        was_present: bool,
    ) -> Result<(), CollectionError> {
        self.db.execute(
            "INSERT INTO catalog_step_kept_levels
             (change_set_id, step, upper_id, lower_id, was_present) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, step, upper.0, lower.0, was_present],
        )?;
        Ok(())
    }

    pub(crate) fn catalog_step_kept_levels(
        &self,
        id: i64,
        step: i64,
    ) -> Result<Vec<(FeedId, FeedId, bool)>, CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT upper_id, lower_id, was_present FROM catalog_step_kept_levels
             WHERE change_set_id = ?1 AND step = ?2 ORDER BY upper_id, lower_id",
        )?;
        Ok(statement
            .query_map(params![id, step], |row| {
                Ok((FeedId(row.get(0)?), FeedId(row.get(1)?), row.get(2)?))
            })?
            .collect::<Result<_, _>>()?)
    }

    pub(crate) fn delete_catalog_step(&self, id: i64, step: i64) -> Result<(), CollectionError> {
        self.db.execute(
            "DELETE FROM catalog_steps WHERE change_set_id = ?1 AND step = ?2",
            params![id, step],
        )?;
        // A feed used only by the removed step leaves the change set.
        self.db.execute(
            "DELETE FROM change_set_feeds WHERE change_set_id = ?1 AND feed_id NOT IN
             (SELECT feed_id FROM catalog_step_feeds WHERE change_set_id = ?1)",
            [id],
        )?;
        self.db.execute(
            "DELETE FROM change_set_kept_levels WHERE change_set_id = ?1 AND NOT EXISTS
             (SELECT 1 FROM catalog_step_kept_levels s WHERE s.change_set_id = ?1
              AND s.upper_id = change_set_kept_levels.upper_id
              AND s.lower_id = change_set_kept_levels.lower_id)",
            [id],
        )?;
        Ok(())
    }

    /// Remove a set with no feed or effective Catalog step. Gives true if the set stays.
    pub(crate) fn delete_empty_catalog_set(&self, id: i64) -> Result<bool, CollectionError> {
        let removed = self.db.execute(
            "DELETE FROM change_sets WHERE id = ?1
               AND NOT EXISTS (SELECT 1 FROM change_set_feeds WHERE change_set_id = ?1)
               AND NOT EXISTS (SELECT 1 FROM catalog_step_feeds WHERE change_set_id = ?1)
               AND NOT EXISTS (SELECT 1 FROM catalog_step_kept_levels WHERE change_set_id = ?1)",
            [id],
        )? != 0;
        if removed {
            self.restore_changed_host_layout(id)?;
        }
        Ok(!removed)
    }

    /// Put back the folder layout that a discarded change set selected.
    pub(crate) fn restore_changed_host_layout(&self, id: i64) -> Result<(), CollectionError> {
        let key = format!("host_layout_change_{id}");
        if let Some(layout) = self.setting(&key)?
            && let Some(host) = layout["host"].as_i64()
        {
            self.restore_host_layout_value(ConnectorId(host), layout["previous"].as_str())?;
            self.set_setting(&key, &serde_json::Value::Null)?;
        }
        Ok(())
    }

    pub(crate) fn discard_change_set_feed(&self, feed: FeedId) -> Result<(), CollectionError> {
        let mut statement = self.db.prepare(
            "SELECT change_set_id, reopened FROM change_set_feeds
             WHERE feed_id = ?1 AND written_at IS NULL
               AND json_extract(outcome, '$.outcome') = 'changed'",
        )?;
        let rows = statement
            .query_map([feed.0], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, bool>(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        for (id, reopened) in rows {
            if reopened {
                let written_at = self
                    .feed_write(feed)?
                    .map_or_else(now, |write| write.written_at);
                self.db.execute(
                    "UPDATE change_set_feeds SET written_at = ?3 WHERE change_set_id = ?1 AND feed_id = ?2",
                    params![id, feed.0, written_at],
                )?;
            } else {
                self.db.execute(
                    "DELETE FROM change_set_feeds WHERE change_set_id = ?1 AND feed_id = ?2",
                    params![id, feed.0],
                )?;
                self.db.execute(
                    "DELETE FROM catalog_step_feeds WHERE change_set_id = ?1 AND feed_id = ?2",
                    params![id, feed.0],
                )?;
            }
            self.delete_empty_catalog_set(id)?;
        }
        Ok(())
    }

    /// Gives `true` when a change set has an unwritten change for the feed.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn has_unwritten_change_set_change(&self, feed: FeedId) -> Result<bool, CollectionError> {
        Ok(self.db.query_row(
            "SELECT EXISTS (SELECT 1 FROM change_set_feeds
             WHERE feed_id = ?1 AND written_at IS NULL
               AND json_extract(outcome, '$.outcome') = 'changed')",
            [feed.0],
            |r| r.get(0),
        )?)
    }

    /// Mark each feed row of an open change set as written. A row that is
    /// marked already does not change. Gives the number of rows.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn mark_change_set_written(
        &self,
        feed: FeedId,
        written_at: i64,
    ) -> Result<usize, CollectionError> {
        let mark = || {
            self.db.execute(
                "UPDATE change_sets SET undo_closed = 1 WHERE id IN (
                    SELECT change_set_id FROM change_set_feeds
                    WHERE feed_id = ?1 AND written_at IS NULL
                )",
                [feed.0],
            )?;
            Ok(self.db.execute(
                "UPDATE change_set_feeds SET written_at = ?2
                 WHERE feed_id = ?1 AND written_at IS NULL",
                params![feed.0, written_at],
            )?)
        };
        if self.db.is_autocommit() {
            self.catalog_transaction(mark)
        } else {
            mark()
        }
    }

    /// Remove each closed change set: a change set with no changed feed
    /// that is not written (ADR 0207 item 26). The feed rows go with it,
    /// through the foreign key. Gives the number of change sets.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn delete_closed_change_sets(&self) -> Result<usize, CollectionError> {
        Ok(self.db.execute(
            "DELETE FROM change_sets WHERE NOT EXISTS (
                 SELECT 1 FROM change_set_feeds f
                 WHERE f.change_set_id = change_sets.id AND f.written_at IS NULL
                   AND json_extract(f.outcome, '$.outcome') = 'changed')
             AND NOT (
                 NOT EXISTS (SELECT 1 FROM change_set_feeds f WHERE f.change_set_id = change_sets.id)
                 AND (
                     EXISTS (SELECT 1 FROM catalog_step_feeds f WHERE f.change_set_id = change_sets.id)
                     OR EXISTS (SELECT 1 FROM catalog_step_kept_levels k WHERE k.change_set_id = change_sets.id)
                 )
             )",
            [],
        )?)
    }

    /// Remove a change set and its feed rows.
    ///
    /// # Errors
    ///
    /// Gives a [`CollectionError`] when SQLite fails.
    pub fn delete_change_set(&self, id: i64) -> Result<(), CollectionError> {
        self.db.execute(
            "DELETE FROM change_set_feeds WHERE change_set_id = ?1",
            [id],
        )?;
        self.db
            .execute("DELETE FROM change_sets WHERE id = ?1", [id])?;
        Ok(())
    }
}

/// One recipient identity. [`Collection::known_recipients`] uses it to
/// combine the rows of the two recipient tables.
struct RecipientAgg {
    address: String,
    custom_key: String,
    custom_value: String,
    feeds: HashSet<i64>,
    saved_id: Option<i64>,
    best_at: i64,
    name: Option<String>,
    recipient_type: Option<String>,
}

impl RecipientAgg {
    fn new(address: String, custom_key: String, custom_value: String) -> Self {
        Self {
            address,
            custom_key,
            custom_value,
            feeds: HashSet::new(),
            saved_id: None,
            best_at: i64::MIN,
            name: None,
            recipient_type: None,
        }
    }

    /// Keep `name` and `recipient_type` from the row with the highest `at`
    /// value.
    fn consider(&mut self, at: i64, name: Option<String>, recipient_type: Option<String>) {
        if at >= self.best_at {
            self.best_at = at;
            self.name = name;
            self.recipient_type = recipient_type;
        }
    }

    fn finish(self) -> KnownRecipient {
        KnownRecipient {
            name: self.name,
            recipient_type: self.recipient_type,
            address: self.address,
            custom_key: non_empty(self.custom_key),
            custom_value: non_empty(self.custom_value),
            feeds: self.feeds.len(),
            saved_id: self.saved_id,
        }
    }
}

/// Add or replace the draft of a feed on a connection or a transaction.
fn put_draft(db: &Connection, id: FeedId, draft: &DraftRow) -> Result<(), CollectionError> {
    db.execute(
        "INSERT INTO drafts (feed_id, base_version, base_xml, draft_xml, updated_at, started_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?5)
         ON CONFLICT (feed_id) DO UPDATE SET
             started_at = CASE WHEN drafts.base_version IS ?2 AND drafts.base_xml = ?3
                 THEN drafts.started_at ELSE ?5 END,
             base_version = ?2, base_xml = ?3, draft_xml = ?4, updated_at = ?5",
        params![
            id.0,
            draft.base_version.as_ref().map(Version::as_str),
            draft.base_xml,
            draft.draft_xml,
            now()
        ],
    )?;
    Ok(())
}

/// Turn the empty text that the database uses for a missing custom key or
/// custom value back into `None`.
fn non_empty(value: String) -> Option<String> {
    (!value.is_empty()).then_some(value)
}

const FEED_SELECT: &str = "SELECT id, public_url, connector_id, path, podcast_guid, title, medium, last_version, address_source, folder, files_connector_id, publisher_roles, roles_confirmed, created_at, release_kind, known_guid FROM feeds";

/// Keep or remove the address of one source. An empty address is no address.
fn put_address(
    db: &Connection,
    id: FeedId,
    source: AddressSource,
    url: Option<&str>,
) -> Result<(), CollectionError> {
    match url.map(str::trim).filter(|u| !u.is_empty()) {
        Some(url) => db.execute(
            "INSERT INTO feed_addresses (feed_id, source, url) VALUES (?1, ?2, ?3)
             ON CONFLICT (feed_id, source) DO UPDATE SET url = ?3",
            params![id.0, source.as_str(), url],
        )?,
        None => db.execute(
            "DELETE FROM feed_addresses WHERE feed_id = ?1 AND source = ?2",
            params![id.0, source.as_str()],
        )?,
    };
    Ok(())
}

/// Replace the `feed_recipients` rows of a feed with its current
/// recipients (ADR 0207 item 4).
///
/// A recipient that occurs two times in `recipients` gives one row. The
/// last occurrence gives the name and the type.
fn put_recipients(
    db: &Connection,
    id: FeedId,
    recipients: Vec<(RecipientPlace, &Recipient)>,
) -> Result<(), CollectionError> {
    db.execute("DELETE FROM feed_recipients WHERE feed_id = ?1", [id.0])?;
    let seen_at = now();
    let mut rows: Vec<RecipientRow> = Vec::new();
    for (place, recipient) in recipients {
        // `Feed::recipients` gives only a recipient with an address.
        let Some(address) = recipient.address.clone() else {
            continue;
        };
        let custom_key = recipient.custom_key.clone().unwrap_or_default();
        let custom_value = recipient.custom_value.clone().unwrap_or_default();
        let same = rows.iter_mut().find(|r| {
            r.address == address && r.custom_key == custom_key && r.custom_value == custom_value
        });
        match same {
            // A recipient that occurs two times in one feed gives one row.
            // The last occurrence gives the name and the type.
            Some(row) => {
                row.name.clone_from(&recipient.name);
                row.recipient_type.clone_from(&recipient.recipient_type);
                add_place(&mut row.places, place);
            }
            None => rows.push(RecipientRow {
                address,
                custom_key,
                custom_value,
                name: recipient.name.clone(),
                recipient_type: recipient.recipient_type.clone(),
                places: vec![place],
            }),
        }
    }
    for row in rows {
        let places = serde_json::to_string(&row.places)
            .map_err(|e| CollectionError::invalid(e.to_string()))?;
        db.execute(
            "INSERT INTO feed_recipients
                 (feed_id, address, custom_key, custom_value, name, recipient_type, seen_at, places)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                id.0,
                row.address,
                row.custom_key,
                row.custom_value,
                row.name,
                row.recipient_type,
                seen_at,
                places
            ],
        )?;
    }
    Ok(())
}

/// The feed in the library copy of `row`, or `None` when the feed has no
/// release folder, no feed XML or an XML that is not a feed.
fn library_copy(library: &Library, row: &FeedRow) -> Option<Feed> {
    let folder = row.folder.as_deref()?;
    let bytes = [row.path.as_deref(), row.public_url.as_deref()]
        .into_iter()
        .flatten()
        .map(|name| name.rsplit_once('/').map_or(name, |(_, last)| last))
        .find_map(|name| library.read_feed_xml(folder, name).ok())?;
    let doc = Document::parse_bytes(&bytes).ok()?;
    Feed::read(&doc).ok()
}

/// One row of `feed_credits`: a credit of a feed (ADR 0203 item 6).
///
/// Each text is trimmed. A missing attribute is empty text, and `role` is
/// the raw role text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditRow {
    /// The feed that has the credit.
    pub feed_id: FeedId,
    /// The name of the person.
    pub name: String,
    /// `role`, or empty text.
    pub role: String,
    /// `group`, or empty text.
    pub group: String,
    /// `img`, or empty text.
    pub img: String,
    /// `href`, or empty text.
    pub href: String,
    /// `npub`, or empty text.
    pub npub: String,
    /// The GUID of the linked feed, or empty text.
    pub feed_guid: String,
    /// The address of the linked feed, or empty text.
    pub feed_url: String,
    /// The places of the credit, in the sequence of the feed, each one time
    /// (ADR 0203 item 68).
    pub places: Vec<CreditPlace>,
}

/// One row of `feed_credits` before it is written. The key fields are the
/// primary key of the table.
struct CreditCell {
    name: String,
    role: String,
    group: String,
    img: String,
    href: String,
    npub: String,
    feed_guid: String,
    feed_url: String,
    places: Vec<CreditPlace>,
}

impl CreditCell {
    /// True when `other` has the same primary key as this row. The picture
    /// is not part of the key.
    fn same_key(&self, other: &Self) -> bool {
        self.name == other.name
            && self.role == other.role
            && self.group == other.group
            && self.href == other.href
            && self.npub == other.npub
            && self.feed_guid == other.feed_guid
            && self.feed_url == other.feed_url
    }
}

/// Replace the `feed_credits` rows of a feed with its current credits
/// (ADR 0203 items 6 and 68).
///
/// Two credits with the same key give one row. The last one gives `img`.
/// The row gets the places of both, in the sequence of the feed, and each
/// place one time.
fn put_credits(
    db: &Connection,
    id: FeedId,
    credits: Vec<(CreditPlace, &Person)>,
) -> Result<(), CollectionError> {
    db.execute("DELETE FROM feed_credits WHERE feed_id = ?1", [id.0])?;
    let seen_at = now();
    let text = |value: Option<&String>| value.map_or_else(String::new, |v| v.trim().to_owned());
    let mut cells: Vec<CreditCell> = Vec::new();
    for (place, person) in credits {
        let cell = CreditCell {
            name: person.name.trim().to_owned(),
            role: text(person.role.as_ref()),
            group: text(person.group.as_ref()),
            img: text(person.img.as_ref()),
            href: text(person.href.as_ref()),
            npub: text(person.npub.as_ref()),
            feed_guid: text(person.feed_guid.as_ref()),
            feed_url: text(person.feed_url.as_ref()),
            places: Vec::new(),
        };
        if let Some(index) = cells.iter().position(|c| c.same_key(&cell)) {
            // The row goes to the position of its last credit, as its picture does.
            let mut existing = cells.remove(index);
            existing.img = cell.img;
            if !existing.places.contains(&place) {
                existing.places.push(place);
            }
            cells.push(existing);
        } else {
            cells.push(CreditCell {
                places: vec![place],
                ..cell
            });
        }
    }
    for cell in cells {
        let places = serde_json::to_string(&cell.places).map_err(|e| {
            CollectionError::new(format!("the places of a credit cannot be written: {e}"))
        })?;
        db.execute(
            "INSERT INTO feed_credits
                 (feed_id, name, role, grp, img, href, npub, seen_at, places, feed_guid, feed_url)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                id.0,
                cell.name,
                cell.role,
                cell.group,
                cell.img,
                cell.href,
                cell.npub,
                seen_at,
                places,
                cell.feed_guid,
                cell.feed_url
            ],
        )?;
    }
    Ok(())
}

/// One row of `feed_recipients`. [`put_recipients`] uses it to give each
/// identity of a feed one row.
struct RecipientRow {
    address: String,
    custom_key: String,
    custom_value: String,
    name: Option<String>,
    recipient_type: Option<String>,
    places: Vec<RecipientPlace>,
}

/// Add `place` to `places`. A place that is there already gets the sum of
/// the two splits, as the many addresses of a person in one place do
/// (ADR 0203 item 62).
fn add_place(places: &mut Vec<RecipientPlace>, place: RecipientPlace) {
    match places.iter_mut().find(|p| p.place == place.place) {
        Some(found) => {
            found.percent = match (found.percent, place.percent) {
                (Some(a), Some(b)) => Some(a + b),
                (a, b) => a.or(b),
            };
        }
        None => places.push(place),
    }
}

/// The address of each source of a feed.
fn addresses(db: &Connection, id: FeedId) -> Result<Vec<Address>, CollectionError> {
    let mut statement = db.prepare("SELECT source, url FROM feed_addresses WHERE feed_id = ?1")?;
    let rows = statement.query_map([id.0], |r| Ok((r.get::<_, String>(0)?, r.get(1)?)))?;
    let mut found = Vec::new();
    for row in rows {
        let (source, url) = row?;
        if let Some(source) = AddressSource::parse(&source) {
            found.push(Address { source, url });
        }
    }
    Ok(found)
}

/// Give a row the values that come from the address sources of its feed.
fn fill_addresses(db: &Connection, row: &mut FeedRow) -> Result<(), CollectionError> {
    let all = addresses(db, row.id)?;
    row.address_differences = address::differences(&all);
    row.folder_agrees = db
        .query_row(
            "SELECT folder_result FROM outside_checks WHERE feed_id = ?1",
            [row.id.0],
            |r| r.get::<_, Option<String>>(0),
        )
        .optional()?
        .flatten()
        .as_deref()
        == Some(crate::outside::FOLDER_SAME);
    row.new_feed_url = all
        .into_iter()
        .find(|a| a.source == AddressSource::NewFeedUrl)
        .map(|a| a.url);
    Ok(())
}

/// Set the public address of a feed from its sources (ADR 0021 item 1).
fn choose_address(db: &Connection, id: FeedId) -> Result<(), CollectionError> {
    let all = addresses(db, id)?;
    let chosen = address::choose(&all);
    db.execute(
        "UPDATE feeds SET public_url = ?2, address_source = ?3 WHERE id = ?1",
        params![
            id.0,
            chosen.map(|a| a.url.as_str()),
            chosen.map(|a| a.source.as_str())
        ],
    )?;
    Ok(())
}

// Technical choice: Keep the rows with the date and count so Show can open the last test.
fn encode_host_test(test: &crate::host_test::HostTest) -> Result<String, CollectionError> {
    serde_json::to_string(test).map_err(|error| CollectionError::new(error.to_string()))
}

fn connector_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<ConnectorRow> {
    Ok(ConnectorRow {
        id: ConnectorId(r.get(0)?),
        kind: r.get(1)?,
        name: r.get(2)?,
        config: r.get(3)?,
        secret_ref: r.get(4)?,
    })
}

fn draft_file_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<DraftFile> {
    let size: i64 = r.get(1)?;
    Ok(DraftFile {
        path: r.get(0)?,
        size: u64::try_from(size).unwrap_or(0),
        media_type: r.get(2)?,
        sha256: r.get(3)?,
    })
}

fn feed_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<FeedRow> {
    let roles = PublisherRoles::from_rel(&r.get::<_, Option<String>>(11)?.unwrap_or_default());
    Ok(FeedRow {
        id: FeedId(r.get(0)?),
        public_url: r.get(1)?,
        connector_id: r.get::<_, Option<i64>>(2)?.map(ConnectorId),
        path: r.get(3)?,
        host_deleted: false,
        podcast_guid: r.get(4)?,
        title: r.get(5)?,
        medium: r.get(6)?,
        release_kind: r.get(14)?,
        known_guid: r.get(15)?,
        last_version: r.get::<_, Option<String>>(7)?.map(Version::new),
        address_source: r
            .get::<_, Option<String>>(8)?
            .as_deref()
            .and_then(AddressSource::parse),
        address_differences: Vec::new(),
        folder_agrees: false,
        new_feed_url: None,
        folder: r.get(9)?,
        files_connector_id: r.get::<_, Option<i64>>(10)?.map(ConnectorId),
        publisher_roles: roles.known,
        other_roles: roles.other,
        roles_confirmed: r.get(12)?,
        added_at: r.get(13)?,
    })
}

fn library_file_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<LibraryFile> {
    let size: i64 = r.get(3)?;
    Ok(LibraryFile {
        id: LibraryFileId(r.get(0)?),
        feed_id: FeedId(r.get(1)?),
        path: r.get(2)?,
        size: u64::try_from(size).unwrap_or(0),
        sha256: r.get(4)?,
        media_type: r.get(5)?,
        local: r.get(6)?,
        source_url: r.get(7)?,
        added_at: r.get(8)?,
        stamp: r.get(9)?,
        imported_at: r.get::<_, Option<i64>>(10)?.unwrap_or(r.get::<_, i64>(8)?),
        removed_at: r.get(11)?,
    })
}

const LIBRARY_FILE_SELECT: &str = "SELECT id, feed_id, path, size, sha256, media_type, local, source_url, added_at, stamp, imported_at, removed_at FROM library_files";

fn host_file_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<HostFile> {
    let size: i64 = r.get(2)?;
    Ok(HostFile {
        connector_id: ConnectorId(r.get(0)?),
        path: r.get(1)?,
        size: u64::try_from(size).unwrap_or(0),
        stamp: Stamp::new(r.get::<_, String>(3)?),
        sha256: r.get(4)?,
        seen_at: r.get(5)?,
    })
}

fn draft_operation_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<DraftOperation> {
    let kind: String = r.get(2)?;
    Ok(DraftOperation {
        id: DraftOperationId(r.get(0)?),
        feed_id: FeedId(r.get(1)?),
        kind: DraftOperationKind::parse(&kind)
            .expect("the kind column allows only copy, delete, confirm or hold"),
        library_file_id: r.get::<_, Option<i64>>(3)?.map(LibraryFileId),
        connector_id: ConnectorId(r.get(4)?),
        path: r.get(5)?,
        added_at: r.get(6)?,
        to_connector_id: r.get::<_, Option<i64>>(7)?.map(ConnectorId),
        wait_days: r.get(8)?,
    })
}

#[cfg(test)]
fn remove_person_feed_schema_for_migration_test(collection: &Collection) {
    let db = collection.db();
    db.execute_batch(
        "DROP TABLE person_feeds;
         ALTER TABLE change_sets DROP COLUMN last_catalog_step;
         ALTER TABLE change_sets DROP COLUMN undo_closed;
         DROP TABLE download_parts;
         DROP TABLE declined_person_credits;
         DROP TABLE feed_credits;
         ALTER TABLE change_set_feeds DROP COLUMN reopened;
         ALTER TABLE catalog_step_feeds DROP COLUMN after_xml;
         ALTER TABLE catalog_step_feeds DROP COLUMN after_base_xml;",
    )
    .unwrap();
    let credits = MIGRATIONS
        .iter()
        .find(|sql| sql.contains("CREATE TABLE feed_credits ("))
        .unwrap();
    db.execute_batch(credits).unwrap();
    db.execute_batch(MIGRATIONS[CREDIT_PLACES_MIGRATION])
        .unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vault::OpenVault;
    use crate::xml::Document;

    #[test]
    fn a_new_feed_with_the_id_of_a_removed_feed_gets_none_of_its_settings() {
        let mut collection = Collection::open_in_memory().unwrap();
        let old = collection.add_feed(None, None).unwrap();
        let keys = [
            "folder_upload_",
            "manual_upload_",
            "folder_announcement_",
            "host_address_move_",
            "hide_announce_",
        ]
        .map(|key| format!("{key}{}", old.0));
        for key in &keys {
            collection
                .set_setting(key, &serde_json::Value::Bool(true))
                .unwrap();
        }
        collection
            .db
            .execute("DELETE FROM feeds WHERE id = ?1", [old.0])
            .unwrap();
        // A feed that a user removed before schema version 77 did not reserve its ID.
        collection
            .db
            .execute("DELETE FROM sqlite_sequence WHERE name = 'feeds'", [])
            .unwrap();
        assert_eq!(collection.add_feed(None, None).unwrap(), old);
        for key in &keys {
            assert_eq!(collection.setting(key).unwrap(), None, "{key}");
        }
    }

    #[test]
    fn the_index_read_mark_applies_only_to_the_current_write_and_keeps_its_first_time() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        collection.record_feed_write(feed, 100, Some(90)).unwrap();
        assert_eq!(
            collection.feed_write(feed).unwrap().unwrap().index_read_at,
            None
        );
        collection
            .mark_feed_write_index_read(feed, 100, 110)
            .unwrap();
        assert_eq!(
            collection.feed_write(feed).unwrap().unwrap().index_read_at,
            Some(110)
        );
        collection
            .mark_feed_write_index_read(feed, 100, 120)
            .unwrap();
        assert_eq!(
            collection.feed_write(feed).unwrap().unwrap().index_read_at,
            Some(110)
        );
        collection.record_feed_write(feed, 200, Some(190)).unwrap();
        assert_eq!(
            collection.feed_write(feed).unwrap().unwrap().index_read_at,
            None
        );
        collection
            .mark_feed_write_index_read(feed, 100, 210)
            .unwrap();
        assert_eq!(
            collection.feed_write(feed).unwrap().unwrap().index_read_at,
            None
        );
        collection
            .mark_feed_write_index_read(feed, 200, 220)
            .unwrap();
        assert_eq!(
            collection.feed_write(feed).unwrap().unwrap().index_read_at,
            Some(220)
        );
    }

    #[test]
    fn the_index_read_migration_keeps_an_existing_write() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let mut collection = Collection::open(&path).unwrap();
        remove_person_feed_schema_for_migration_test(&collection);
        remove_feed_grant_schema_for_migration_test(&collection);
        let feed = collection.add_feed(None, None).unwrap();
        collection.record_feed_write(feed, 100, Some(90)).unwrap();
        collection
            .db
            .execute_batch(
                "DROP TABLE audio_replacements; ALTER TABLE feed_writes DROP COLUMN hide_written_at;
             ALTER TABLE feed_writes DROP COLUMN index_read_at;
             ALTER TABLE outside_checks DROP COLUMN folder_result;
             ALTER TABLE outside_checks DROP COLUMN seen_date;
             ALTER TABLE outside_checks DROP COLUMN public_date;
             ALTER TABLE outside_checks DROP COLUMN studio_date;
             DROP TABLE manual_host_files;
             DROP TABLE manual_upload_sessions;
             DROP TABLE manual_feed_addresses;
             DROP TABLE declined_links;
             DROP TABLE outgoing_links;
             DROP TABLE connector_layout_feeds; ALTER TABLE connectors DROP COLUMN folder_layout;
             ALTER TABLE connectors DROP COLUMN found_layout;
             ALTER TABLE connectors DROP COLUMN last_test;
             ALTER TABLE connectors DROP COLUMN backup_folder;
             DROP TABLE kept_guids;
             PRAGMA user_version = 56;",
            )
            .unwrap();
        drop(collection);
        let collection = Collection::open(&path).unwrap();
        let write = collection.feed_write(feed).unwrap().unwrap();
        assert_eq!(write.written_at, 100);
        assert_eq!(write.build_date, Some(90));
        assert_eq!(write.index_read_at, None);
    }

    #[test]
    fn migration_64_removes_the_saved_files_and_start_records() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        for migration in &MIGRATIONS[..63] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", 63).unwrap();
        db.execute_batch(
            "INSERT INTO outside_copies (feed_id, version, xml) VALUES (1, 'v1', X'01');
             INSERT INTO outside_changes (feed_id, new_xml, change_count, recorded_at)
             VALUES (1, X'02', 1, 0);",
        )
        .unwrap();
        drop(db);

        let collection = Collection::open(&path).unwrap();
        assert_eq!(
            collection.schema_version().unwrap(),
            SCHEMA_VERSION,
            "ADR 0315 item 5: apply migration 64 and each later migration."
        );
        let count: i64 = collection
            .db
            .query_row(
                "SELECT count(*) FROM sqlite_master
                 WHERE type = 'table' AND name IN ('outside_copies', 'outside_changes')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(
            count, 0,
            "ADR 0315 item 5: remove the two tables and their records."
        );
        drop(collection);
        let collection = Collection::open(&path).unwrap();
        assert_eq!(
            collection.schema_version().unwrap(),
            SCHEMA_VERSION,
            "ADR 0315 item 5: the migrated collection opens again."
        );
    }

    #[test]
    fn a_new_database_gets_the_schema_and_opens_again_with_no_change() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let collection = Collection::open(&path).unwrap();
        assert_eq!(SCHEMA_VERSION, 83);
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        drop(collection);
        let collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        assert_eq!(collection.connectors().unwrap().len(), 1);
        let columns = collection
            .db()
            .prepare("PRAGMA table_info(manual_host_files)")
            .unwrap()
            .query_map([], |row| row.get::<_, String>(1))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(
            columns,
            [
                "connector_id",
                "library_file_id",
                "address",
                "length",
                "media_type",
                "sha256",
                "library_sha256"
            ],
            "ADR 0293 item 3: manual host records need the library file, address, length, media type, and SHA-256. Fix the manual_host_files schema."
        );
    }

    #[test]
    fn migration_53_keeps_existing_drafts_change_sets_and_kept_links() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let mut collection = Collection::open(&path).unwrap();
        remove_person_feed_schema_for_migration_test(&collection);
        remove_feed_grant_schema_for_migration_test(&collection);
        let upper = collection.add_feed(None, None).unwrap();
        let lower = collection.add_feed(None, None).unwrap();
        let draft = DraftRow {
            base_version: Some(Version::new("old-version")),
            base_xml: b"old base".to_vec(),
            draft_xml: b"old draft".to_vec(),
        };
        collection.save_draft(lower, &draft).unwrap();
        collection.add_kept_level(upper, lower).unwrap();
        let set = collection.add_change_set("{}", "{}", 123, None).unwrap();
        collection
            .add_change_set_kept_level(set, upper, lower, false)
            .unwrap();
        let before = collection.feeds().unwrap();
        collection
            .db
            .execute_batch(
                "DROP TABLE audio_replacements; ALTER TABLE feed_writes DROP COLUMN hide_written_at;
             ALTER TABLE feed_writes DROP COLUMN index_read_at;
             ALTER TABLE outside_checks DROP COLUMN folder_result;
             ALTER TABLE outside_checks DROP COLUMN seen_date;
             ALTER TABLE outside_checks DROP COLUMN public_date;
             ALTER TABLE outside_checks DROP COLUMN studio_date;
             DROP TABLE catalog_step_feeds;
             DROP TABLE catalog_step_kept_levels;
             DROP TABLE catalog_steps;
             ALTER TABLE person_values DROP COLUMN source_npub;
             ALTER TABLE person_credit_names ADD COLUMN href TEXT NOT NULL DEFAULT '';
             ALTER TABLE person_credit_names ADD COLUMN npub TEXT NOT NULL DEFAULT '';
             DROP TABLE manual_host_files;
             DROP TABLE manual_upload_sessions;
             DROP TABLE manual_feed_addresses;
             DROP TABLE declined_links;
             DROP TABLE outgoing_links;
             DROP TABLE connector_layout_feeds; ALTER TABLE connectors DROP COLUMN folder_layout;
             ALTER TABLE connectors DROP COLUMN found_layout;
             ALTER TABLE connectors DROP COLUMN last_test;
             ALTER TABLE connectors DROP COLUMN backup_folder;
             DROP TABLE kept_guids;
             PRAGMA user_version = 52;",
            )
            .unwrap();
        drop(collection);

        let collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        assert_eq!(collection.feeds().unwrap(), before);
        assert_eq!(collection.draft(lower).unwrap(), Some(draft));
        assert_eq!(collection.kept_levels().unwrap(), [(upper, lower)]);
        assert_eq!(
            collection.change_set_row(set).unwrap().unwrap().made_at,
            123
        );
        assert_eq!(
            collection.change_set_kept_levels(set).unwrap(),
            [(upper, lower, false)]
        );
        assert_eq!(collection.catalog_step_ids(set).unwrap(), Vec::<i64>::new());
        assert_eq!(collection.add_catalog_step(set).unwrap(), 1);
    }

    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "ADR 0276 item 15: migration test covers each key and name case"
    )]
    fn migration_54_moves_credit_keys_and_clears_person_undo() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        for migration in &MIGRATIONS[..PERSON_NOSTR_KEYS_MIGRATION] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", 53).unwrap();
        for (id, name) in [
            (1, "Ann"),
            (2, "Bob"),
            (3, "Cal"),
            (4, "Dee"),
            (5, "Eve"),
            (6, "Fox"),
        ] {
            db.execute(
                "INSERT INTO people (id, name, created_at) VALUES (?1, ?2, 0)",
                params![id, name],
            )
            .unwrap();
        }
        db.execute(
            "INSERT INTO person_keys (person_id, npub, evidence, linked_at)
             VALUES (2, 'npub1owned', 'user', 20)",
            [],
        )
        .unwrap();
        let credit_name = |id: i64, person: i64, identity: &str, name: &str, npub: &str| {
            db.execute(
                "INSERT INTO person_credit_names (id, person_id, identity, name, npub, evidence, linked_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 'nostr', 11)",
                params![id, person, identity, name, npub],
            )
            .unwrap();
        };
        credit_name(1, 1, "npub:npub1free", "Free", "npub1free");
        credit_name(2, 1, "npub:npub1owned", "Owned", "npub1owned");
        credit_name(3, 3, "npub:npub1nameless", "", "npub1nameless");
        credit_name(4, 4, "npub:npub1same", "Same", "npub1same");
        credit_name(5, 4, "name:same", "same", "");
        credit_name(6, 5, "npub:npub1taken", "Taken", "npub1taken");
        credit_name(7, 6, "name:taken", "taken", "");
        db.execute(
            "INSERT INTO person_merge_undo (kept_id, other_id, snapshot) VALUES (1, 2, '{}')",
            [],
        )
        .unwrap();
        db.execute(
            "INSERT INTO delete_undo (id, operation, snapshot) VALUES (1, 'person', '{}')",
            [],
        )
        .unwrap();
        drop(db);

        let collection = Collection::open(&path).unwrap();
        let db = collection.db();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        let columns: Vec<String> = db
            .prepare("PRAGMA table_info(person_credit_names)")
            .unwrap()
            .query_map([], |row| row.get(1))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert!(
            !columns.iter().any(|column| column == "npub"),
            "ADR 0276 item 3: drop the key column"
        );
        let moved: (i64, String, i64) = db
            .query_row(
                "SELECT person_id, evidence, linked_at FROM person_keys WHERE npub = 'npub1free'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(
            moved,
            (1, "nostr".into(), 11),
            "ADR 0276 item 15: move a free key and keep its evidence and time"
        );
        let owner: i64 = db
            .query_row(
                "SELECT person_id FROM person_keys WHERE npub = 'npub1owned'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(
            owner, 2,
            "ADR 0276 item 15: keep a key with its current owner"
        );
        let names: Vec<(i64, String)> = db
            .prepare("SELECT person_id, identity FROM person_credit_names ORDER BY id")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(
            names,
            [
                (1, "name:free".into()),
                (1, "name:owned".into()),
                (4, "name:same".into()),
                (6, "name:taken".into())
            ]
        );
        let merge_undo: i64 = db
            .query_row("SELECT COUNT(*) FROM person_merge_undo", [], |row| {
                row.get(0)
            })
            .unwrap();
        let delete_undo: i64 = db
            .query_row("SELECT COUNT(*) FROM delete_undo", [], |row| row.get(0))
            .unwrap();
        assert_eq!(
            (merge_undo, delete_undo),
            (0, 0),
            "ADR 0276 item 15: clear undo data that can restore old credit names"
        );
    }

    fn assert_credit_name_website_migration(db: &Connection) {
        let websites: Vec<(i64, String, i64)> = db
            .prepare("SELECT person_id, value, position FROM person_values WHERE kind = 'website' ORDER BY person_id, position")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(
            websites,
            [
                (1, "https://default.example".into(), 0),
                (1, "https://existing.example".into(), 1),
                (1, "https://one.example".into(), 2),
                (1, "https://two.example".into(), 3),
                (2, "https://three.example".into(), 0),
            ],
            "ADR 0279 item 4: move each credit website once and keep the default."
        );
        let defaults: Vec<(i64, String)> = db
            .prepare("SELECT id, href FROM people ORDER BY id")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(
            defaults,
            [(1, "https://default.example".into()), (2, String::new())]
        );
        let names: Vec<(i64, i64, String)> = db
            .prepare("SELECT id, person_id, identity FROM person_credit_names ORDER BY id")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(names, [(1, 1, "name:ann".into())]);
        let people: i64 = db
            .query_row("SELECT COUNT(*) FROM people", [], |row| row.get(0))
            .unwrap();
        assert_eq!(
            people, 2,
            "ADR 0279 item 4: keep both people after a name collision."
        );
        let columns: Vec<String> = db
            .prepare("PRAGMA table_info(person_credit_names)")
            .unwrap()
            .query_map([], |row| row.get(1))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert!(!columns.iter().any(|column| column == "href"));
    }

    #[test]
    fn migration_56_moves_credit_websites_and_keeps_the_lowest_matching_row() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        let previous = CREDIT_NAME_WEBSITES_MIGRATION;
        for migration in &MIGRATIONS[..previous] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", i64::try_from(previous).unwrap())
            .unwrap();
        db.execute(
            "INSERT INTO people (id, name, href, created_at) VALUES (1, 'Ann', 'https://default.example', 7), (2, 'Bob', '', 8)",
            [],
        )
        .unwrap();
        db.execute(
            "INSERT INTO person_values (person_id, kind, value, position, created_at)
             VALUES (1, 'website', 'https://default.example', 0, 7),
                    (1, 'website', 'https://existing.example', 1, 7)",
            [],
        )
        .unwrap();
        for (id, person_id, identity, name, href) in [
            (
                1,
                1,
                "href:ann\u{1f}https://one.example",
                "Ann",
                "https://one.example",
            ),
            (
                2,
                1,
                "href:ann\u{1f}https://two.example",
                " ann  ",
                "https://two.example",
            ),
            (
                3,
                2,
                "href:ann\u{1f}https://three.example",
                "ANN",
                "https://three.example",
            ),
        ] {
            db.execute(
                "INSERT INTO person_credit_names (id, person_id, identity, name, href, evidence, linked_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 'user', 9)",
                params![id, person_id, identity, name, href],
            )
            .unwrap();
        }
        drop(db);

        let collection = Collection::open(&path).unwrap();
        let db = collection.db();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        assert_credit_name_website_migration(db);
    }

    #[test]
    fn outside_dates_migrate_from_the_previous_schema() {
        let dir = tempfile::tempdir_in("../../target").unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        let previous = migration_index("ADD COLUMN seen_date");
        for migration in &MIGRATIONS[..previous] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", u32::try_from(previous).unwrap())
            .unwrap();
        db.execute_batch(
            "INSERT INTO feeds (id, created_at) VALUES (1, 1);
            INSERT INTO outside_checks (feed_id, seen_sha, changed) VALUES (1, 'old', 1);",
        )
        .unwrap();
        drop(db);
        let collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        let check = collection.outside_check(FeedId(1)).unwrap().unwrap();
        assert_eq!(
            (check.seen_date, check.public_date, check.studio_date),
            (None, None, None)
        );
        assert_eq!(
            crate::outside::stored_result(&collection, FeedId(1))
                .unwrap()
                .direction(),
            Some("differs")
        );
    }

    /// The index of the one migration that holds `marker`. A test of a
    /// migration runs each migration before it. A count from the end of the
    /// list moves when a new migration is added.
    fn migration_index(marker: &str) -> usize {
        let found: Vec<usize> = MIGRATIONS
            .iter()
            .enumerate()
            .filter(|(_, migration)| migration.contains(marker))
            .map(|(index, _)| index)
            .collect();
        assert_eq!(found.len(), 1, "one migration must hold {marker:?}");
        found[0]
    }

    /// The count of the migrations that a release has shipped, and the
    /// SHA-256 of their texts in sequence. A collection of a user holds the
    /// `user_version` of the last migration that it ran, so each earlier
    /// migration must stay as it is.
    const SHIPPED_MIGRATIONS: usize = 63;
    const SHIPPED_MIGRATIONS_SHA256: &str =
        "766607cce55ab0bbe51ee11e7b002afc6a1862d4f0f3748405106d90f1d3177b";

    #[test]
    fn a_new_migration_goes_at_the_end_of_the_list() {
        use sha2::{Digest, Sha256};
        let mut hash = Sha256::new();
        for migration in &MIGRATIONS[..SHIPPED_MIGRATIONS] {
            hash.update(migration.as_bytes());
            hash.update([0]);
        }
        let digest = hash
            .finalize()
            .iter()
            .fold(String::new(), |mut text, byte| {
                use std::fmt::Write as _;
                let _ = write!(text, "{byte:02x}");
                text
            });
        assert_eq!(
            digest, SHIPPED_MIGRATIONS_SHA256,
            "A collection at schema N runs only the migrations after N. Add a new migration at the end of MIGRATIONS, and do not insert, remove or change an earlier one. (On 2026-12-04 a migration in the middle of the list broke each existing collection.)"
        );
    }

    #[test]
    fn new_and_previous_collections_have_the_release_kind_column() {
        let dir = tempfile::tempdir().unwrap();
        let previous_path = dir.path().join("previous.sqlite");
        let db = Connection::open(&previous_path).unwrap();
        let previous = migration_index("ADD COLUMN release_kind");
        for migration in &MIGRATIONS[..previous] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", i64::try_from(previous).unwrap())
            .unwrap();
        db.execute(
            "INSERT INTO feeds (id, title, medium, created_at) VALUES (1, 'Release', 'music', 0)",
            [],
        )
        .unwrap();
        drop(db);

        let previous = Collection::open(&previous_path).unwrap();
        assert_eq!(previous.schema_version().unwrap(), SCHEMA_VERSION);
        assert_eq!(previous.feed(FeedId(1)).unwrap().release_kind, None);
        let count: i64 = previous
            .db
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('feeds') WHERE name = 'release_kind'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 1);

        let fresh = Collection::open_in_memory().unwrap();
        let fresh_count: i64 = fresh
            .db
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('feeds') WHERE name = 'release_kind'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(fresh_count, 1);
    }

    #[test]
    fn the_known_guid_migration_keeps_real_guids_and_skips_placeholders() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("previous.sqlite");
        let db = Connection::open(&path).unwrap();
        let previous = migration_index("ADD COLUMN known_guid");
        for migration in &MIGRATIONS[..previous] {
            db.execute_batch(migration).unwrap();
        }
        db.execute("INSERT INTO feeds (id, podcast_guid, created_at) VALUES (1, 'old-guid', 0), (2, 'pending-new', 0)", []).unwrap();
        db.pragma_update(None, "user_version", i64::try_from(previous).unwrap())
            .unwrap();
        drop(db);
        let collection = Collection::open(&path).unwrap();
        assert_eq!(
            collection.feed(FeedId(1)).unwrap().known_guid.as_deref(),
            Some("old-guid")
        );
        assert_eq!(collection.feed(FeedId(2)).unwrap().known_guid, None);
    }

    #[test]
    fn record_state_keeps_a_known_guid_and_sets_a_missing_one() {
        let mut collection = Collection::open_in_memory().unwrap();
        let known = collection.add_feed(None, None).unwrap();
        collection.set_known_guid(known, "old-guid").unwrap();
        let feed = Feed {
            podcast_guid: Some("new-guid".to_owned()),
            ..Feed::default()
        };
        collection
            .record_state(known, &feed, &Version::new("v1"))
            .unwrap();
        let row = collection.feed(known).unwrap();
        assert_eq!(row.podcast_guid.as_deref(), Some("new-guid"));
        assert_eq!(row.known_guid.as_deref(), Some("old-guid"));
        let unknown = collection.add_feed(None, None).unwrap();
        collection
            .record_state(unknown, &feed, &Version::new("v1"))
            .unwrap();
        assert_eq!(
            collection.feed(unknown).unwrap().known_guid.as_deref(),
            Some("new-guid")
        );
    }

    #[test]
    fn the_address_migration_gives_each_old_address_its_source() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        db.execute_batch(MIGRATIONS[0]).unwrap();
        db.pragma_update(None, "user_version", 1).unwrap();
        db.execute_batch(
            r#"INSERT INTO connectors VALUES (1, 'local', 'Home', '{"root":"/srv","base_url":"https://m.example/"}', NULL, 0);
               INSERT INTO feeds (id, public_url, connector_id, path, created_at) VALUES
                 (1, 'https://m.example/a.xml', 1, 'a.xml', 0),
                 (2, 'https://other.example/b.xml', 1, 'b.xml', 0),
                 (3, 'https://other.example/c.xml', NULL, NULL, 0),
                 (4, NULL, 1, 'd.xml', 0);"#,
        )
        .unwrap();
        drop(db);
        let collection = Collection::open(&path).unwrap();
        let sources: Vec<_> = collection
            .feeds()
            .unwrap()
            .iter()
            .map(|f| (f.public_url.clone(), f.address_source))
            .collect();
        assert_eq!(
            sources,
            [
                (
                    Some("https://m.example/a.xml".to_owned()),
                    Some(AddressSource::Folder)
                ),
                (
                    Some("https://other.example/b.xml".to_owned()),
                    Some(AddressSource::Read)
                ),
                (
                    Some("https://other.example/c.xml".to_owned()),
                    Some(AddressSource::Read)
                ),
                (None, None),
            ]
        );
    }

    #[test]
    fn the_read_address_stays_and_each_other_address_is_a_difference() {
        let mut collection = Collection::open_in_memory().unwrap();
        let id = collection
            .add_feed(Some("https://new.example/a.xml"), None)
            .unwrap();
        let doc = Document::parse(
            "<rss xmlns:atom=\"http://www.w3.org/2005/Atom\" xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\">\
             <channel><title>A</title><itunes:new-feed-url>https://next.example/a.xml</itunes:new-feed-url>\
             <atom:link rel=\"self\" href=\"https://old.example/a.xml\"/></channel></rss>",
        )
        .unwrap();
        collection
            .record_state(id, &Feed::read(&doc).unwrap(), &Version::new("v1"))
            .unwrap();
        let row = collection.feed(id).unwrap();
        assert_eq!(row.public_url.as_deref(), Some("https://new.example/a.xml"));
        assert_eq!(row.address_source, Some(AddressSource::Read));
        let differences: Vec<_> = row
            .address_differences
            .iter()
            .map(|d| (d.source, d.url.as_str()))
            .collect();
        assert!(differences.contains(&(AddressSource::SelfLink, "https://old.example/a.xml")));
        assert!(differences.contains(&(AddressSource::NewFeedUrl, "https://next.example/a.xml")));
        assert_eq!(differences.len(), 2);
        assert_eq!(
            row.new_feed_url.as_deref(),
            Some("https://next.example/a.xml")
        );

        collection
            .set_address(id, AddressSource::Read, None)
            .unwrap();
        let row = collection.feed(id).unwrap();
        assert_eq!(row.public_url.as_deref(), Some("https://old.example/a.xml"));
        assert_eq!(row.address_source, Some(AddressSource::SelfLink));
    }

    #[test]
    fn a_database_from_a_newer_studio_gives_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        let newer = i64::try_from(SCHEMA_VERSION + 1).unwrap();
        db.pragma_update(None, "user_version", newer).unwrap();
        drop(db);
        assert!(Collection::open(&path).is_err());
    }

    #[test]
    fn same_guid_groups_ignore_case_spaces_and_pending_guids() {
        let fix = "ADR 0322 item 8: group real GUIDs without case or end spaces. Fix Collection::same_guid_groups.";
        let mut collection = Collection::open_in_memory().expect(fix);
        let guids = [
            Some(" Guid-A "),
            Some("guid-a"),
            Some("other"),
            Some("pending-new"),
            Some(" PENDING-new "),
            None,
            Some(""),
            Some(" "),
            Some("B"),
            Some("b"),
        ];
        let mut ids = Vec::new();
        for guid in guids {
            let id = collection.add_feed(None, None).expect(fix);
            collection
                .db
                .execute(
                    "UPDATE feeds SET podcast_guid = ?2 WHERE id = ?1",
                    params![id.0, guid],
                )
                .expect(fix);
            ids.push(id);
        }
        assert_eq!(
            collection.same_guid_groups().expect(fix),
            vec![vec![ids[0], ids[1]], vec![ids[8], ids[9]]],
            "{fix}"
        );
    }

    #[test]
    fn the_collection_keeps_connectors_feeds_and_item_guids() {
        let mut collection = Collection::open_in_memory().unwrap();
        let connector = collection
            .add_connector("local", "Home", r#"{"root":"/srv"}"#, None)
            .unwrap();
        let feed_id = collection
            .add_feed(
                Some("https://example.com/a.xml"),
                Some((connector, "a.xml")),
            )
            .unwrap();
        let read_only = collection
            .add_feed(Some("https://example.com/b.xml"), None)
            .unwrap();
        let doc = Document::parse(
            "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>A</title>\
             <podcast:guid>g</podcast:guid><item><guid>one</guid></item><item><guid>two</guid></item>\
             </channel></rss>",
        )
        .unwrap();
        let feed = Feed::read(&doc).unwrap();
        collection
            .record_state(feed_id, &feed, &Version::new("v1"))
            .unwrap();
        let row = collection.feed(feed_id).unwrap();
        assert_eq!(row.connector_id, Some(connector));
        assert_eq!(row.path.as_deref(), Some("a.xml"));
        assert_eq!(row.podcast_guid.as_deref(), Some("g"));
        assert_eq!(row.title.as_deref(), Some("A"));
        assert_eq!(row.last_version, Some(Version::new("v1")));
        assert_eq!(collection.item_guids(feed_id).unwrap(), ["one", "two"]);
        assert_eq!(collection.feed(read_only).unwrap().connector_id, None);
        assert_eq!(collection.feeds().unwrap().len(), 2);
    }

    #[test]
    fn a_feed_goes_out_with_its_rows_and_a_used_connector_stays() {
        let mut collection = Collection::open_in_memory().unwrap();
        let connector = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        let feed = collection
            .add_feed(None, Some((connector, "a.xml")))
            .unwrap();
        collection
            .add_snapshot(feed, &Version::new("v1"), b"<rss/>")
            .unwrap();
        let error = collection.delete_connector(connector).unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::InUse);
        collection.delete_feed(feed).unwrap();
        assert_eq!(collection.feeds().unwrap(), Vec::new());
        assert_eq!(
            collection.delete_feed(feed).unwrap_err().kind(),
            CollectionErrorKind::NotFound
        );
        collection.delete_connector(connector).unwrap();
        assert_eq!(collection.connectors().unwrap(), Vec::new());
    }

    #[test]
    fn an_update_of_a_snapshot_gives_an_error() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let snapshot = collection
            .add_snapshot(feed, &Version::new("v1"), b"<rss/>")
            .unwrap();
        let error = collection
            .db()
            .execute(
                "UPDATE snapshots SET xml = x'00' WHERE id = ?1",
                [snapshot.0],
            )
            .unwrap_err();
        assert!(error.to_string().contains("ADR 0014"));
        assert_eq!(collection.snapshot_xml(feed, snapshot).unwrap(), b"<rss/>");
    }

    #[test]
    fn the_database_file_contains_no_connector_secret() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let secret = "s3-secret-key-9b1e7d";
        let mut vault = OpenVault::create("correct horse battery").unwrap();
        vault.put("connector:1", secret.as_bytes()).unwrap();
        let mut collection = Collection::open(&path).unwrap();
        collection
            .add_connector("s3", "Bucket", r#"{"bucket":"music"}"#, Some("connector:1"))
            .unwrap();
        let feed_id = collection.add_feed(None, None).unwrap();
        let doc = Document::parse(
            "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>A</title>\
             <podcast:value type=\"lightning\" method=\"keysend\">\
             <podcast:valueRecipient address=\"addr1\" type=\"node\" split=\"100\"/>\
             </podcast:value></channel></rss>",
        )
        .unwrap();
        collection
            .record_state(feed_id, &Feed::read(&doc).unwrap(), &Version::new("v1"))
            .unwrap();
        crate::people::save_recipient(
            &collection,
            &Recipient {
                address: Some("addr2".to_owned()),
                ..Recipient::default()
            },
        )
        .unwrap();
        drop(collection);
        let bytes = std::fs::read(&path).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("connector:1"));
        assert!(!text.contains(secret));
    }

    #[test]
    fn a_database_at_schema_version_2_opens_and_gets_the_recipient_tables() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        db.execute_batch(MIGRATIONS[0]).unwrap();
        db.execute_batch(MIGRATIONS[1]).unwrap();
        db.pragma_update(None, "user_version", 2).unwrap();
        db.execute(
            "INSERT INTO feeds (id, public_url, created_at) VALUES (1, 'https://example.com/a.xml', 0)",
            [],
        )
        .unwrap();
        drop(db);
        let collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        assert_eq!(collection.feeds().unwrap().len(), 1);
        assert_eq!(collection.known_recipients().unwrap(), Vec::new());
        crate::people::save_recipient(
            &collection,
            &Recipient {
                address: Some("addr".to_owned()),
                ..Recipient::default()
            },
        )
        .unwrap();
        assert_eq!(collection.known_recipients().unwrap().len(), 1);
    }

    /// Make a database at the version before the migration of the people.
    fn before_people(path: &Path) -> Connection {
        let db = Connection::open(path).unwrap();
        for migration in &MIGRATIONS[..PEOPLE_MIGRATION] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(
            None,
            "user_version",
            i64::try_from(PEOPLE_MIGRATION).unwrap(),
        )
        .unwrap();
        db
    }

    /// Make a database at the version before the relative library migration,
    /// with `library_root` set to `root`.
    fn before_relative_library(path: &Path, root: &str) {
        let db = Connection::open(path).unwrap();
        for migration in &MIGRATIONS[..RELATIVE_LIBRARY_MIGRATION] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(
            None,
            "user_version",
            i64::try_from(RELATIVE_LIBRARY_MIGRATION).unwrap(),
        )
        .unwrap();
        db.execute(
            "INSERT INTO settings (key, value) VALUES ('library_root', ?1)",
            [serde_json::json!(root).to_string()],
        )
        .unwrap();
    }

    #[test]
    fn the_relative_library_migration_has_its_index() {
        assert_eq!(
            MIGRATIONS[RELATIVE_LIBRARY_MIGRATION], "SELECT 1;",
            "ADR 0262 item 1: RELATIVE_LIBRARY_MIGRATION must be the index of its entry in MIGRATIONS"
        );
    }

    #[test]
    fn the_migration_makes_a_library_in_the_data_folder_relative_and_keeps_one_outside() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        std::fs::create_dir_all(data.join("library")).unwrap();
        let path = data.join("collection.sqlite");
        before_relative_library(&path, data.join("library").to_str().unwrap());
        let collection = Collection::open(&path).unwrap();
        assert_eq!(
            collection.setting("library_root").unwrap(),
            Some(serde_json::json!("library")),
            "ADR 0262 item 1: a library in the data folder must become a relative path"
        );
        assert_eq!(
            collection.library_root().unwrap(),
            Some(data.join("library"))
        );
        drop(collection);

        let outside = dir.path().join("music");
        std::fs::create_dir_all(&outside).unwrap();
        let other = dir.path().join("other");
        std::fs::create_dir_all(&other).unwrap();
        let path = other.join("collection.sqlite");
        before_relative_library(&path, outside.to_str().unwrap());
        let collection = Collection::open(&path).unwrap();
        assert_eq!(
            collection.setting("library_root").unwrap(),
            Some(serde_json::json!(outside.to_str().unwrap())),
            "ADR 0262 item 1: a library outside the data folder must stay absolute"
        );
    }

    #[test]
    fn the_people_migration_is_the_one_that_makes_the_people() {
        assert!(MIGRATIONS[PEOPLE_MIGRATION].contains("CREATE TABLE people"));
    }

    #[test]
    fn the_people_migration_makes_one_person_from_each_saved_recipient() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = before_people(&path);
        db.execute_batch(
            "INSERT INTO saved_recipients VALUES (4, 'a1', 'k', 'v', ' Ann ', 'node', 100);
             INSERT INTO saved_recipients VALUES (9, 'nameless', '', '', NULL, NULL, 200);",
        )
        .unwrap();
        drop(db);
        let collection = Collection::open(&path).unwrap();
        let people = crate::people::people(&collection).unwrap();
        assert_eq!(people.len(), 2);
        assert_eq!(people[0].id.0, 4);
        assert_eq!(people[0].name, "Ann");
        assert_eq!(people[0].wallets.len(), 1);
        assert_eq!(people[0].wallets[0].key.address, "a1");
        assert_eq!(people[0].wallets[0].key.custom_key.as_deref(), Some("k"));
        assert_eq!(people[0].wallets[0].recipient_type, "node");
        assert_eq!(people[0].wallets[0].evidence, "user");
        assert_eq!(people[0].wallets[0].linked_at, 100);
        assert_eq!(people[1].id.0, 9);
        assert_eq!(people[1].name, "nameless");
        let left: i64 = collection
            .db
            .query_row("SELECT COUNT(*) FROM saved_recipients", [], |r| r.get(0))
            .unwrap();
        assert_eq!(left, 0);
        assert_eq!(collection.known_recipients().unwrap().len(), 2);
    }

    #[test]
    fn the_people_migration_puts_a_lightning_address_in_the_person_of_its_node_key() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = before_people(&path);
        db.execute_batch(
            "INSERT INTO saved_recipients VALUES (1, 'ann@fountain.example', '', '', 'Ann LN', 'lnaddress', 100);
             INSERT INTO saved_recipients VALUES (2, 'node-1', 'k', 'v', '', 'node', 200);
             INSERT INTO saved_recipients VALUES (3, 'bob@fountain.example', '', '', 'Bob', 'lnaddress', 300);
             INSERT INTO keysend_lookups VALUES ('ann@fountain.example', 'node-1', 'k', 'v', 'found', 1);
             INSERT INTO keysend_lookups VALUES ('bob@fountain.example', 'node-1', 'k', 'other', 'found', 1);",
        )
        .unwrap();
        drop(db);
        let collection = Collection::open(&path).unwrap();
        let people = crate::people::people(&collection).unwrap();
        // Ann is the person of the node key. The name of the node key is
        // empty, so the person gets the name of the Lightning address.
        // Bob has a lookup with a different custom pair, so it stays alone.
        assert_eq!(people.len(), 2);
        assert_eq!(people[0].id.0, 2);
        assert_eq!(people[0].name, "Ann LN");
        let wallets: Vec<(&str, i64)> = people[0]
            .wallets
            .iter()
            .map(|w| (w.key.address.as_str(), w.position))
            .collect();
        assert_eq!(wallets, [("node-1", 0), ("ann@fountain.example", 1)]);
        assert_eq!(people[1].id.0, 3);
        assert_eq!(people[1].wallets.len(), 1);
    }

    #[test]
    fn the_people_migration_fills_the_credit_index_of_a_feed_with_a_library_copy() {
        let dir = tempfile::tempdir().unwrap();
        let library = dir.path().join("library");
        std::fs::create_dir_all(library.join("album")).unwrap();
        std::fs::write(
            library.join("album").join("a.xml"),
            "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>A</title>\
             <podcast:person role=\"Mixer\">Ann</podcast:person></channel></rss>",
        )
        .unwrap();
        std::fs::create_dir_all(library.join("broken")).unwrap();
        std::fs::write(library.join("broken").join("b.xml"), "not xml").unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = before_people(&path);
        db.execute(
            "INSERT INTO settings (key, value) VALUES ('library_root', ?1)",
            [serde_json::json!(library.to_str().unwrap()).to_string()],
        )
        .unwrap();
        db.execute_batch(
            "INSERT INTO feeds (id, path, folder, created_at) VALUES (1, 'a.xml', 'album', 0);
             INSERT INTO feeds (id, path, folder, created_at) VALUES (2, 'b.xml', 'broken', 0);
             INSERT INTO feeds (id, path, folder, created_at) VALUES (3, 'c.xml', 'missing', 0);
             INSERT INTO feeds (id, path, created_at) VALUES (4, 'd.xml', 0);",
        )
        .unwrap();
        drop(db);
        let collection = Collection::open(&path).unwrap();
        let rows = collection.feed_credits().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].feed_id, FeedId(1));
        assert_eq!(rows[0].name, "Ann");
        assert_eq!(rows[0].role, "Mixer");
    }

    fn credit_doc(persons: &str) -> Document {
        Document::parse(&format!(
            "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>A</title>\
             {persons}</channel></rss>"
        ))
        .unwrap()
    }

    #[test]
    fn record_state_keeps_one_credit_row_for_equal_credits_and_refreshes_them() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let three = credit_doc(
            "<podcast:person role=\"Mixer\" img=\"a.jpg\"> Ann </podcast:person>\
             <podcast:person role=\"Mixer\" img=\"b.jpg\">Ann</podcast:person>\
             <podcast:person>Bob</podcast:person>",
        );
        collection
            .record_state(feed, &Feed::read(&three).unwrap(), &Version::new("v1"))
            .unwrap();
        let rows = collection.feed_credits().unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].name, "Ann");
        assert_eq!(rows[0].img, "b.jpg");
        // A missing role stays empty text, not `host`.
        assert_eq!(rows[1].name, "Bob");
        assert_eq!(rows[1].role, "");
        let one = credit_doc("<podcast:person>Bob</podcast:person>");
        collection
            .record_state(feed, &Feed::read(&one).unwrap(), &Version::new("v2"))
            .unwrap();
        assert_eq!(collection.feed_credits().unwrap().len(), 1);
    }

    #[test]
    fn credit_index_keeps_each_link_and_people_counts_one_credit_per_place() {
        let mut collection = Collection::open_in_memory().unwrap();
        let id = collection.add_feed(None, None).unwrap();
        let doc = credit_doc(
            r#"<podcast:person>Ann</podcast:person>
               <podcast:person feedGuid="ann" feedUrl="https://one.example/feed.xml">Ann</podcast:person>
               <podcast:person feedGuid="ann" feedUrl="https://two.example/feed.xml">Ann</podcast:person>
               <podcast:person feedGuid="other" feedUrl="https://two.example/feed.xml">Ann</podcast:person>"#,
        );
        collection
            .record_state(id, &Feed::read(&doc).unwrap(), &Version::new("v1"))
            .unwrap();
        let rows = collection.feed_credits().unwrap();
        let links: Vec<_> = rows
            .iter()
            .map(|row| (row.feed_guid.as_str(), row.feed_url.as_str()))
            .collect();
        assert_eq!(
            links,
            [
                ("", ""),
                ("ann", "https://one.example/feed.xml"),
                ("ann", "https://two.example/feed.xml"),
                ("other", "https://two.example/feed.xml"),
            ]
        );
        let credits = collection.people_credits().unwrap();
        assert_eq!(credits.len(), 1);
        assert_eq!(credits[0].places, [CreditPlace::Channel]);
    }

    #[test]
    fn people_credits_keep_the_sequence_of_the_feed_when_the_links_differ() {
        let mut collection = Collection::open_in_memory().unwrap();
        let id = collection.add_feed(None, None).unwrap();
        let doc = credit_doc(
            r#"<podcast:person feedGuid="z" img="channel.png">Ann</podcast:person>
               <item><guid>t1</guid><title>Track 1</title>
               <podcast:person feedGuid="a" img="track.png">Ann</podcast:person></item>"#,
        );
        collection
            .record_state(id, &Feed::read(&doc).unwrap(), &Version::new("v1"))
            .unwrap();
        let credits = collection.people_credits().unwrap();
        assert_eq!(credits.len(), 1);
        assert_eq!(credits[0].places[0], CreditPlace::Channel);
        assert_eq!(credits[0].places.len(), 2);
        assert_eq!(credits[0].img, "track.png");
    }

    #[test]
    fn people_credits_take_the_picture_of_the_last_credit_of_one_place() {
        let mut collection = Collection::open_in_memory().unwrap();
        for (first, middle, last) in [("a", "b", "z"), ("z", "b", "a"), ("a", "z", "a")] {
            let id = collection.add_feed(None, None).unwrap();
            let doc = credit_doc(&format!(
                r#"<podcast:person feedGuid="{first}" img="first.png">Ann</podcast:person>
                   <podcast:person feedGuid="{middle}" img="middle.png">Ann</podcast:person>
                   <podcast:person feedGuid="{last}" img="last.png">Ann</podcast:person>"#
            ));
            collection
                .record_state(id, &Feed::read(&doc).unwrap(), &Version::new("v1"))
                .unwrap();
            let credits = collection.people_credits().unwrap();
            let row = credits.iter().find(|row| row.feed_id == id).unwrap();
            assert_eq!(row.img, "last.png");
        }
    }

    /// A collection of schema 77 with one feed. The written copy has a credit
    /// with a link, and the recorded version is `version` or that of the copy.
    fn credit_link_collection(version: Option<&str>) -> Collection {
        let mut collection = Collection::open_in_memory().unwrap();
        let id = collection.add_feed(None, None).unwrap();
        let xml = credit_doc(
            r#"<podcast:person feedGuid="ann" feedUrl="https://ann.example/feed.xml">Ann</podcast:person>"#,
        )
        .write()
        .into_bytes();
        let version = version.map_or_else(|| crate::digest::content_version(&xml), Version::new);
        let feed = Feed::read(&credit_doc("<podcast:person>Ben</podcast:person>")).unwrap();
        collection.record_state(id, &feed, &version).unwrap();
        collection
            .db
            .execute(
                "INSERT INTO feed_writes (feed_id, written_at, written_xml) VALUES (?1, 1, ?2)",
                params![id.0, xml],
            )
            .unwrap();
        remove_person_feed_schema_for_migration_test(&collection);
        collection
            .db
            .execute(
                "INSERT INTO feed_credits (feed_id, name, seen_at) VALUES (?1, 'Ben', 12)",
                [id.0],
            )
            .unwrap();
        collection
            .db
            .pragma_update(None, "user_version", 77)
            .unwrap();
        collection
    }

    #[test]
    fn credit_link_migration_reads_the_links_of_the_recorded_version() {
        let mut collection = credit_link_collection(None);
        collection.migrate().unwrap();
        let rows = collection.feed_credits().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].feed_guid, "ann");
        assert_eq!(rows[0].feed_url, "https://ann.example/feed.xml");
        assert_eq!(collection.setting(CREDIT_REFILL).unwrap(), None);
    }

    #[test]
    fn credit_link_migration_keeps_the_rows_when_the_copy_is_older() {
        let mut collection = credit_link_collection(Some("outside"));
        collection.migrate().unwrap();
        let rows = collection.feed_credits().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].name, "Ben");
    }

    #[test]
    fn a_stopped_credit_refill_runs_at_the_next_start() {
        let mut collection = credit_link_collection(None);
        collection.migrate().unwrap();
        // The state after a stop between the migration and the refill.
        collection
            .db
            .execute("DELETE FROM feed_credits", [])
            .unwrap();
        collection
            .set_setting(CREDIT_REFILL, &Value::Bool(false))
            .unwrap();
        collection.migrate().unwrap();
        assert_eq!(collection.feed_credits().unwrap()[0].feed_guid, "ann");
        assert_eq!(collection.setting(CREDIT_REFILL).unwrap(), None);
    }

    #[test]
    fn credit_link_migration_keeps_old_rows_with_empty_link_fields() {
        let mut collection = Collection::open_in_memory().unwrap();
        let id = collection.add_feed(None, None).unwrap();
        remove_person_feed_schema_for_migration_test(&collection);
        collection
            .db
            .pragma_update(None, "user_version", 77)
            .unwrap();
        let places = serde_json::to_string(&vec![CreditPlace::Channel]).unwrap();
        collection
            .db
            .execute(
                "INSERT INTO feed_credits (feed_id, name, role, img, seen_at, places)
             VALUES (?1, 'Ann', 'Mixer', 'ann.png', 12, ?2)",
                params![id.0, places],
            )
            .unwrap();
        collection.migrate().unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        let rows = collection.feed_credits().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].name, "Ann");
        assert_eq!(rows[0].role, "Mixer");
        assert_eq!(rows[0].img, "ann.png");
        assert_eq!(rows[0].places, [CreditPlace::Channel]);
        assert_eq!(rows[0].feed_guid, "");
        assert_eq!(rows[0].feed_url, "");
        let seen_at: i64 = collection
            .db
            .query_row("SELECT seen_at FROM feed_credits", [], |row| row.get(0))
            .unwrap();
        assert_eq!(seen_at, 12);
    }

    #[test]
    fn the_delete_of_a_feed_deletes_its_credit_rows() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let doc = credit_doc("<podcast:person>Ann</podcast:person>");
        collection
            .record_state(feed, &Feed::read(&doc).unwrap(), &Version::new("v1"))
            .unwrap();
        assert_eq!(collection.feed_credits().unwrap().len(), 1);
        collection.delete_feed(feed).unwrap();
        assert_eq!(collection.feed_credits().unwrap(), Vec::new());
    }

    #[test]
    fn put_credits_keeps_one_row_with_the_places_of_each_credit_in_sequence() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let doc = credit_doc(
            "<podcast:person role=\"Mixer\">Ann</podcast:person>\
             <item><guid>t1</guid><title>Track 1</title>\
             <podcast:person role=\"Mixer\">Ann</podcast:person>\
             <podcast:person role=\"Mixer\">Ann</podcast:person></item>\
             <item><guid>t2</guid><title>Track 2</title>\
             <podcast:person role=\"Mixer\">Ann</podcast:person></item>",
        );
        collection
            .record_state(feed, &Feed::read(&doc).unwrap(), &Version::new("v1"))
            .unwrap();
        let rows = collection.feed_credits().unwrap();
        assert_eq!(rows.len(), 1, "ADR 0203 item 6: equal credits give one row");
        let item = |guid: &str, title: &str, number: Option<u32>| CreditPlace::Item {
            guid: guid.into(),
            title: title.into(),
            number,
        };
        assert_eq!(
            rows[0].places,
            [
                CreditPlace::Channel,
                item("t1", "Track 1", Some(1)),
                item("t2", "Track 2", Some(2)),
            ],
            "ADR 0203 item 68: each place is one time, in the sequence of the feed"
        );
    }

    #[test]
    fn put_recipients_keeps_one_row_with_the_places_of_each_recipient() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let value = "<podcast:value type=\"lightning\" method=\"keysend\">\
             <podcast:valueRecipient name=\"Ann\" type=\"node\" address=\"02ab\" split=\"1\"/></podcast:value>";
        let doc = credit_doc(&format!(
            "{value}<item><guid>t1</guid><title>Track 1</title>{value}</item>"
        ));
        collection
            .record_state(feed, &Feed::read(&doc).unwrap(), &Version::new("v1"))
            .unwrap();
        let places: String = collection
            .db
            .query_row("SELECT places FROM feed_recipients", [], |r| r.get(0))
            .unwrap();
        let places: Vec<RecipientPlace> = serde_json::from_str(&places).unwrap();
        let places: Vec<CreditPlace> = places.into_iter().map(|p| p.place).collect();
        assert_eq!(
            places,
            [
                CreditPlace::Channel,
                CreditPlace::Item {
                    guid: "t1".into(),
                    title: "Track 1".into(),
                    number: Some(1),
                }
            ],
            "ADR 0143: each place is one time, in the sequence of the feed"
        );
    }

    #[test]
    fn the_recipient_places_migration_has_its_index() {
        assert!(
            MIGRATIONS[RECIPIENT_PLACES_MIGRATION].contains("feed_recipients ADD COLUMN places"),
            "ADR 0143: RECIPIENT_PLACES_MIGRATION must be the index of its entry in MIGRATIONS"
        );
    }

    #[test]
    fn the_credit_places_migration_has_its_index() {
        assert!(
            MIGRATIONS[CREDIT_PLACES_MIGRATION].contains("places"),
            "ADR 0203 item 6: CREDIT_PLACES_MIGRATION must be the index of its entry in MIGRATIONS"
        );
    }

    /// Make a database at the version before the migration of the places.
    fn before_credit_places(path: &Path) -> Connection {
        let db = Connection::open(path).unwrap();
        for migration in &MIGRATIONS[..CREDIT_PLACES_MIGRATION] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(
            None,
            "user_version",
            i64::try_from(CREDIT_PLACES_MIGRATION).unwrap(),
        )
        .unwrap();
        db
    }

    #[test]
    fn the_credit_places_migration_refills_each_feed_with_its_places() {
        let dir = tempfile::tempdir().unwrap();
        let library = dir.path().join("library");
        std::fs::create_dir_all(library.join("album")).unwrap();
        std::fs::write(
            library.join("album").join("a.xml"),
            "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>A</title>\
             <podcast:person role=\"Mixer\">Ann</podcast:person>\
             <item><guid>t1</guid><title>Track</title>\
             <podcast:person role=\"Mixer\">Ann</podcast:person></item></channel></rss>",
        )
        .unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = before_credit_places(&path);
        db.execute(
            "INSERT INTO settings (key, value) VALUES ('library_root', ?1)",
            [serde_json::json!(library.to_str().unwrap()).to_string()],
        )
        .unwrap();
        // A row from before has no places. The refill replaces it.
        db.execute_batch(
            "INSERT INTO feeds (id, path, folder, created_at) VALUES (1, 'a.xml', 'album', 0);
             INSERT INTO feed_credits (feed_id, name, role, grp, img, href, npub, seen_at)
                 VALUES (1, 'Old', '', '', '', '', '', 0);",
        )
        .unwrap();
        drop(db);
        let collection = Collection::open(&path).unwrap();
        let rows = collection.feed_credits().unwrap();
        assert_eq!(
            rows.len(),
            1,
            "ADR 0203 item 6: the refill replaces the old rows"
        );
        assert_eq!(rows[0].name, "Ann");
        assert_eq!(
            rows[0].places,
            [
                CreditPlace::Channel,
                CreditPlace::Item {
                    guid: "t1".into(),
                    title: "Track".into(),
                    number: Some(1),
                },
            ]
        );
    }

    fn value_recipient_doc(address: &str, extra: &str) -> Document {
        Document::parse(&format!(
            "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>A</title>\
             <podcast:value type=\"lightning\" method=\"keysend\">\
             <podcast:valueRecipient address=\"{address}\" type=\"node\" split=\"100\" {extra}/>\
             </podcast:value>\
             <item><guid>one</guid>\
             <podcast:value type=\"lightning\" method=\"keysend\">\
             <podcast:valueRecipient address=\"it\" name=\"Item\" type=\"node\" split=\"100\" customKey=\"7629169\" customValue=\"acct1\"/>\
             </podcast:value>\
             </item></channel></rss>"
        ))
        .unwrap()
    }

    #[test]
    fn a_feed_row_gives_the_time_that_the_feed_joined_the_collection() {
        let mut collection = Collection::open_in_memory().unwrap();
        let first = collection.add_feed(None, None).unwrap();
        let second = collection.add_feed(None, None).unwrap();
        let feeds = collection.feeds().unwrap();
        let added = |id: FeedId| feeds.iter().find(|row| row.id == id).unwrap().added_at;
        assert!(added(first) > 0);
        assert!(added(second) >= added(first));
        assert_eq!(collection.feed(second).unwrap().added_at, added(second));
    }

    #[test]
    fn known_recipients_gives_the_channel_and_item_recipients_of_one_feed_one_time_each() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let doc = value_recipient_doc("ch", "name=\"Channel\"");
        collection
            .record_state(feed, &Feed::read(&doc).unwrap(), &Version::new("v1"))
            .unwrap();
        let mut known = collection.known_recipients().unwrap();
        known.sort_by(|a, b| a.address.cmp(&b.address));
        assert_eq!(known.len(), 2);
        for recipient in &known {
            assert_eq!(recipient.feeds, 1);
            assert_eq!(recipient.saved_id, None);
        }
        let channel = known.iter().find(|r| r.address == "ch").unwrap();
        assert_eq!(channel.name.as_deref(), Some("Channel"));
        assert_eq!(channel.custom_key, None);
        assert_eq!(channel.custom_value, None);
        let item = known.iter().find(|r| r.address == "it").unwrap();
        assert_eq!(item.custom_key.as_deref(), Some("7629169"));
        assert_eq!(item.custom_value.as_deref(), Some("acct1"));
    }

    #[test]
    fn two_feeds_with_the_same_identity_give_one_entry_with_the_name_of_the_newest_read() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed_a = collection.add_feed(None, None).unwrap();
        let feed_b = collection.add_feed(None, None).unwrap();
        collection
            .record_state(
                feed_a,
                &Feed::read(&value_recipient_doc("shared", "name=\"Old\"")).unwrap(),
                &Version::new("v1"),
            )
            .unwrap();
        collection
            .db()
            .execute(
                "UPDATE feed_recipients SET seen_at = 1 WHERE feed_id = ?1 AND address = 'shared'",
                [feed_a.0],
            )
            .unwrap();
        collection
            .record_state(
                feed_b,
                &Feed::read(&value_recipient_doc("shared", "name=\"New\"")).unwrap(),
                &Version::new("v1"),
            )
            .unwrap();
        collection
            .db()
            .execute(
                "UPDATE feed_recipients SET seen_at = 2 WHERE feed_id = ?1 AND address = 'shared'",
                [feed_b.0],
            )
            .unwrap();
        let known = collection.known_recipients().unwrap();
        let shared = known.iter().find(|r| r.address == "shared").unwrap();
        assert_eq!(shared.feeds, 2);
        assert_eq!(shared.name.as_deref(), Some("New"));
    }

    #[test]
    fn a_wallet_of_a_person_gives_the_name_of_the_person_after_a_newer_feed_read() {
        let mut collection = Collection::open_in_memory().unwrap();
        let person = crate::people::add_person(
            &collection,
            &crate::people::PersonFields {
                name: "Person".to_owned(),
                ..crate::people::PersonFields::default()
            },
        )
        .unwrap();
        let key = crate::change_set::RecipientKey {
            address: "shared".to_owned(),
            custom_key: None,
            custom_value: None,
        };
        crate::people::add_wallet(
            &collection,
            person,
            &key,
            "node",
            crate::people::LinkEvidence::User,
        )
        .unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        collection
            .record_state(
                feed,
                &Feed::read(&value_recipient_doc("shared", "name=\"Feed\"")).unwrap(),
                &Version::new("v1"),
            )
            .unwrap();
        collection
            .db()
            .execute("UPDATE feed_recipients SET seen_at = ?1", [i64::MAX - 1])
            .unwrap();
        let known = collection.known_recipients().unwrap();
        let shared = known.iter().find(|r| r.address == "shared").unwrap();
        assert_eq!(shared.name.as_deref(), Some("Person"));
        assert_eq!(shared.saved_id, Some(person.0));
        assert_eq!(shared.feeds, 1);
    }

    #[test]
    fn a_recipient_goes_out_of_the_list_when_its_feed_loses_it_or_the_feed_is_deleted() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let with_recipient = Document::parse(
            "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>A</title>\
             <podcast:value type=\"lightning\" method=\"keysend\">\
             <podcast:valueRecipient address=\"only\" type=\"node\" split=\"100\"/>\
             </podcast:value></channel></rss>",
        )
        .unwrap();
        let without_recipient = Document::parse(
            "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>A</title></channel></rss>",
        )
        .unwrap();

        collection
            .record_state(
                feed,
                &Feed::read(&with_recipient).unwrap(),
                &Version::new("v1"),
            )
            .unwrap();
        assert_eq!(collection.known_recipients().unwrap().len(), 1);

        collection
            .record_state(
                feed,
                &Feed::read(&without_recipient).unwrap(),
                &Version::new("v2"),
            )
            .unwrap();
        assert_eq!(collection.known_recipients().unwrap(), Vec::new());

        collection
            .record_state(
                feed,
                &Feed::read(&with_recipient).unwrap(),
                &Version::new("v3"),
            )
            .unwrap();
        assert_eq!(collection.known_recipients().unwrap().len(), 1);
        collection.delete_feed(feed).unwrap();
        assert_eq!(collection.known_recipients().unwrap(), Vec::new());
    }

    #[test]
    fn a_saved_recipient_stays_with_no_feed_and_goes_out_when_removed() {
        let collection = Collection::open_in_memory().unwrap();
        let id = crate::people::save_recipient(
            &collection,
            &Recipient {
                address: Some("saved".to_owned()),
                name: Some("Ann".to_owned()),
                ..Recipient::default()
            },
        )
        .unwrap();
        let known = collection.known_recipients().unwrap();
        assert_eq!(known.len(), 1);
        assert_eq!(known[0].feeds, 0);
        assert_eq!(known[0].saved_id, Some(id.0));
        crate::people::remove_person(&collection, id).unwrap();
        assert_eq!(collection.known_recipients().unwrap(), Vec::new());
        assert_eq!(
            crate::people::remove_person(&collection, id)
                .unwrap_err()
                .kind(),
            CollectionErrorKind::NotFound
        );
    }

    #[test]
    fn a_database_at_schema_version_3_opens_and_gets_the_pending_files_table() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        db.execute_batch(MIGRATIONS[0]).unwrap();
        db.execute_batch(MIGRATIONS[1]).unwrap();
        db.execute_batch(MIGRATIONS[2]).unwrap();
        db.pragma_update(None, "user_version", 3).unwrap();
        db.execute(
            "INSERT INTO feeds (id, public_url, created_at) VALUES (1, 'https://example.com/a.xml', 0)",
            [],
        )
        .unwrap();
        drop(db);
        let collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        let file = DraftFile {
            path: "album/track.mp3".to_owned(),
            size: 10,
            media_type: "audio/mpeg".to_owned(),
            sha256: "abc".to_owned(),
        };
        collection.add_draft_file(FeedId(1), &file).unwrap();
        assert_eq!(collection.draft_files(FeedId(1)).unwrap(), [file]);
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn a_database_at_schema_version_4_opens_and_gets_the_library_records() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        for migration in &MIGRATIONS[..4] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", 4).unwrap();
        db.execute(
            "INSERT INTO feeds (id, public_url, created_at) VALUES (1, 'https://example.com/a.xml', 0)",
            [],
        )
        .unwrap();
        drop(db);

        let collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);

        // Settings.
        assert!(collection.setting("library_root").unwrap().is_none());
        collection
            .set_setting("library_root", &serde_json::json!("/srv/library"))
            .unwrap();
        assert_eq!(
            collection.setting("library_root").unwrap(),
            Some(serde_json::json!("/srv/library"))
        );

        // The feed folder and the default host of its files.
        let feed = FeedId(1);
        assert_eq!(collection.feed(feed).unwrap().folder, None);
        collection.set_feed_folder(feed, "my-album").unwrap();
        let connector = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        collection
            .set_files_connector(feed, Some(connector))
            .unwrap();
        let row = collection.feed(feed).unwrap();
        assert_eq!(row.folder.as_deref(), Some("my-album"));
        assert_eq!(row.files_connector_id, Some(connector));

        // Library files.
        let file = collection
            .add_library_file(
                feed,
                "01 Song.mp3",
                10,
                Some("abc"),
                "audio/mpeg",
                true,
                None,
                None,
            )
            .unwrap();
        assert_eq!(
            collection.library_files(feed).unwrap(),
            [collection.library_file(file).unwrap()]
        );
        assert_eq!(collection.library_file(file).unwrap().path, "01 Song.mp3");

        // The host inventory.
        collection
            .put_host_file(connector, "a.mp3", 10, &Stamp::new("10-1"))
            .unwrap();
        assert_eq!(collection.host_files(connector).unwrap().len(), 1);
        collection
            .set_host_file_sha(connector, "a.mp3", "abc")
            .unwrap();
        assert_eq!(
            collection.host_files(connector).unwrap()[0]
                .sha256
                .as_deref(),
            Some("abc")
        );
        // A scan with the same version keeps the SHA-256. A new version
        // clears it (ADR 0036 item 6).
        collection
            .put_host_file(connector, "a.mp3", 10, &Stamp::new("10-1"))
            .unwrap();
        assert_eq!(
            collection.host_files(connector).unwrap()[0]
                .sha256
                .as_deref(),
            Some("abc")
        );
        collection
            .put_host_file(connector, "a.mp3", 11, &Stamp::new("11-2"))
            .unwrap();
        assert_eq!(collection.host_files(connector).unwrap()[0].sha256, None);
        collection.remove_host_file(connector, "a.mp3").unwrap();
        assert_eq!(collection.host_files(connector).unwrap(), Vec::new());

        // Draft operations.
        let operation = collection
            .add_draft_operation(
                feed,
                DraftOperationKind::Copy,
                Some(file),
                connector,
                "a.mp3",
            )
            .unwrap();
        let operations = collection.draft_operations(feed).unwrap();
        assert_eq!(operations.len(), 1);
        assert_eq!(operations[0].id, operation);
        assert_eq!(operations[0].kind, DraftOperationKind::Copy);
        collection.remove_draft_operations(feed).unwrap();
        assert_eq!(collection.draft_operations(feed).unwrap(), Vec::new());

        collection.remove_library_file(file).unwrap();
        assert_eq!(
            collection.remove_library_file(file).unwrap_err().kind(),
            CollectionErrorKind::NotFound
        );
    }

    /// A removal of one operation needs its own feed (ADR 0036 item 12).
    /// A wrong feed, or an ID that is gone already, gives `not_found`.
    #[test]
    fn remove_draft_operation_removes_one_operation_and_checks_its_feed() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let connector = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        let operation = collection
            .add_draft_operation(feed, DraftOperationKind::Delete, None, connector, "a.mp3")
            .unwrap();

        assert_eq!(
            collection
                .remove_draft_operation(FeedId(999), operation)
                .unwrap_err()
                .kind(),
            CollectionErrorKind::NotFound
        );
        assert_eq!(collection.draft_operations(feed).unwrap().len(), 1);

        collection.remove_draft_operation(feed, operation).unwrap();
        assert_eq!(collection.draft_operations(feed).unwrap(), Vec::new());
        assert_eq!(
            collection
                .remove_draft_operation(feed, operation)
                .unwrap_err()
                .kind(),
            CollectionErrorKind::NotFound
        );
    }

    #[test]
    fn a_download_is_queued_fails_and_goes_out_and_a_file_becomes_local() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let file = collection
            .add_library_file(
                feed,
                "a.mp3",
                5,
                None,
                "audio/mpeg",
                false,
                Some("http://x/a.mp3"),
                None,
            )
            .unwrap();
        collection.queue_download(file).unwrap();
        collection.queue_download(file).unwrap();
        collection.fail_download(file, "no network").unwrap();
        let rows = collection.downloads().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].state, "failed");
        assert_eq!(rows[0].message.as_deref(), Some("no network"));
        collection.queue_download(file).unwrap();
        assert_eq!(collection.downloads().unwrap()[0].state, "queued");
        collection
            .set_library_file_local(file, 9, "abc", Some("9-1"))
            .unwrap();
        let row = collection.library_file(file).unwrap();
        assert!(row.local);
        assert_eq!((row.size, row.sha256.as_deref()), (9, Some("abc")));
        assert_eq!(row.stamp.as_deref(), Some("9-1"));
        collection.remove_download(file).unwrap();
        collection.remove_download(file).unwrap();
        assert_eq!(collection.downloads().unwrap(), Vec::new());
    }

    #[test]
    fn a_recorded_role_becomes_a_confirmed_set_of_one_role() {
        // The collection before ADR 0082 kept one role (ADR 0082 item 10).
        let before = MIGRATIONS
            .iter()
            .position(|m| m.contains("ADD COLUMN publisher_roles"))
            .unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        for migration in &MIGRATIONS[..before] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", i64::try_from(before).unwrap())
            .unwrap();
        db.execute_batch(
            "INSERT INTO feeds (id, public_url, publisher_role, created_at) VALUES (1, 'https://example.com/a.xml', 'label', 0);
             INSERT INTO feeds (id, public_url, created_at) VALUES (2, 'https://example.com/b.xml', 0);",
        )
        .unwrap();
        drop(db);

        let collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        let label = collection.feed(FeedId(1)).unwrap();
        assert_eq!(label.publisher_roles, [PublisherRole::Label]);
        assert!(label.roles_confirmed);
        let none = collection.feed(FeedId(2)).unwrap();
        assert_eq!(none.publisher_roles, Vec::new());
        assert!(!none.roles_confirmed);

        collection
            .set_publisher_roles(
                FeedId(2),
                &[PublisherRole::Producer, PublisherRole::Artist],
                false,
            )
            .unwrap();
        let set = collection.feed(FeedId(2)).unwrap();
        assert_eq!(
            set.publisher_roles,
            [PublisherRole::Artist, PublisherRole::Producer]
        );
        assert!(!set.roles_confirmed);
        collection
            .set_publisher_roles(FeedId(2), &[], true)
            .unwrap();
        assert_eq!(
            collection.feed(FeedId(2)).unwrap().publisher_roles,
            Vec::new()
        );
        assert!(!collection.feed(FeedId(2)).unwrap().roles_confirmed);
    }

    #[test]
    fn publisher_roles_round_trip_in_the_existing_column() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let id = FeedId(1);
        let collection = Collection::open(&path).unwrap();
        collection
            .db
            .execute(
                "INSERT INTO feeds (id, public_url, publisher_roles, created_at)
             VALUES (1, 'https://example.com/a.xml', 'artist label', 0)",
                [],
            )
            .unwrap();
        let old = collection.feed(id).unwrap();
        assert_eq!(
            old.publisher_roles,
            [PublisherRole::Artist, PublisherRole::Label]
        );
        assert_eq!(old.other_roles, [] as [String; 0]);
        collection
            .set_publisher_role_set(
                id,
                &[PublisherRole::Label],
                &["studio".into(), "record label".into()],
                true,
            )
            .unwrap();
        collection
            .set_publisher_roles(id, &[PublisherRole::Artist], true)
            .unwrap();
        drop(collection);

        let collection = Collection::open(&path).unwrap();
        let row = collection.feed(id).unwrap();
        assert_eq!(row.publisher_roles, [PublisherRole::Artist]);
        assert_eq!(row.other_roles, ["record label", "studio"]);
        assert!(row.roles_confirmed);
        let stored: String = collection
            .db
            .query_row(
                "SELECT publisher_roles FROM feeds WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(stored, "artist, record label, studio");
    }

    /// ADR 0105 item 8: the migration gives each row from before it an
    /// import time, and no removal time.
    #[test]
    fn the_asset_migration_gives_each_library_file_from_before_an_import_time() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        let before = RELATIVE_LIBRARY_MIGRATION - 1;
        for migration in &MIGRATIONS[..before] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", i64::try_from(before).unwrap())
            .unwrap();
        db.execute_batch(
            "INSERT INTO feeds (id, public_url, created_at) VALUES (1, 'https://example.com/a.xml', 0);
             INSERT INTO library_files (id, feed_id, path, size, sha256, media_type, local, added_at)
             VALUES (1, 1, 'a.mp3', 10, 'abc', 'audio/mpeg', 1, 5),
                    (2, 1, 'b.mp3', 10, 'def', 'audio/mpeg', 1, 6);",
        )
        .unwrap();
        drop(db);

        let time = now();
        let collection = Collection::open(&path).unwrap();
        let files = collection.library_files(FeedId(1)).unwrap();
        assert_eq!(
            files.len(),
            2,
            "ADR 0105 item 8: the migration keeps each row"
        );
        for file in files {
            assert!(
                file.imported_at >= time - 5 && file.imported_at <= now() + 5,
                "ADR 0105 item 8: a row from before the migration gets the time of the migration"
            );
            assert_eq!(file.removed_at, None);
        }
    }

    #[test]
    fn a_database_at_schema_version_5_opens_at_the_current_version_and_keeps_its_library_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        for migration in &MIGRATIONS[..5] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", 5).unwrap();
        db.execute_batch(
            "INSERT INTO connectors VALUES (1, 'local', 'Home', '{}', NULL, 0);
               INSERT INTO feeds (id, public_url, created_at) VALUES (1, 'https://example.com/a.xml', 0);
               INSERT INTO library_files VALUES (1, 1, 'a.mp3', 10, 'abc', 'audio/mpeg', 1, NULL, NULL, 5);
               INSERT INTO draft_operations VALUES (1, 1, 'copy', 1, 1, 'a.mp3', 0);",
        )
        .unwrap();
        drop(db);

        let collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        let files = collection.library_files(FeedId(1)).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].sha256.as_deref(), Some("abc"));
        assert_eq!(files[0].stamp, None);
        assert_eq!(files[0].added_at, 5);
        // The drop of the old table does not remove the draft operations.
        assert_eq!(collection.draft_operations(FeedId(1)).unwrap().len(), 1);
        // A remote file has no SHA-256 and no stamp.
        let remote = collection
            .add_library_file(
                FeedId(1),
                "b.mp3",
                0,
                None,
                "audio/mpeg",
                false,
                Some("https://x/b.mp3"),
                None,
            )
            .unwrap();
        assert_eq!(collection.library_file(remote).unwrap().sha256, None);
        for table in ["downloads", "draft_feed_moves", "feed_pointers"] {
            let count: i64 = collection
                .db()
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
                .unwrap();
            assert_eq!(count, 0);
        }
    }

    #[test]
    fn a_pending_file_at_a_path_that_the_draft_has_gives_in_use() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let file = DraftFile {
            path: "a.mp3".to_owned(),
            size: 1,
            media_type: "audio/mpeg".to_owned(),
            sha256: "x".to_owned(),
        };
        collection.add_draft_file(feed, &file).unwrap();
        let error = collection.add_draft_file(feed, &file).unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::InUse);
    }

    #[test]
    fn the_confirm_migration_keeps_each_draft_operation_and_its_id() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        let previous = RELATIVE_LIBRARY_MIGRATION - 1;
        for migration in &MIGRATIONS[..previous] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", i64::try_from(previous).unwrap())
            .unwrap();
        db.execute_batch(
            "INSERT INTO connectors VALUES (1, 'local', 'Home', '{}', NULL, 0);
               INSERT INTO feeds (id, public_url, created_at) VALUES (1, 'https://example.com/a.xml', 0);
               INSERT INTO library_files VALUES (1, 1, 'a.mp3', 10, 'abc', 'audio/mpeg', 1, NULL, NULL, 5, NULL);
               INSERT INTO draft_operations VALUES (7, 1, 'copy', 1, 1, 'a.mp3', 3);
               INSERT INTO draft_operations VALUES (9, 1, 'delete', NULL, 1, 'b.mp3', 4);",
        )
        .unwrap();
        drop(db);

        let collection = Collection::open(&path).unwrap();
        let operations = collection.draft_operations(FeedId(1)).unwrap();
        assert_eq!(operations.len(), 2);
        assert_eq!(operations[0].id, DraftOperationId(7));
        assert_eq!(operations[0].kind, DraftOperationKind::Copy);
        assert_eq!(operations[0].library_file_id, Some(LibraryFileId(1)));
        assert_eq!(operations[0].added_at, 3);
        assert_eq!(operations[1].id, DraftOperationId(9));
        assert_eq!(operations[1].kind, DraftOperationKind::Delete);
        // The new table accepts the confirm kind.
        let confirm = collection
            .add_draft_operation(
                FeedId(1),
                DraftOperationKind::Confirm,
                None,
                ConnectorId(1),
                "a.mp3",
            )
            .unwrap();
        assert!(confirm.0 > 9);
    }

    #[test]
    fn remove_draft_file_clears_its_row_and_keeps_the_rest() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let a = DraftFile {
            path: "a.mp3".to_owned(),
            size: 1,
            media_type: "audio/mpeg".to_owned(),
            sha256: "a".to_owned(),
        };
        let b = DraftFile {
            path: "b.mp3".to_owned(),
            size: 2,
            media_type: "audio/mpeg".to_owned(),
            sha256: "b".to_owned(),
        };
        collection.add_draft_file(feed, &a).unwrap();
        collection.add_draft_file(feed, &b).unwrap();
        collection.remove_draft_file(feed, "a.mp3").unwrap();
        assert_eq!(collection.draft_files(feed).unwrap(), [b]);
    }

    #[test]
    fn drop_draft_files_table_removes_the_table_and_a_second_call_does_nothing() {
        let collection = Collection::open_in_memory().unwrap();
        collection.drop_draft_files_table().unwrap();
        assert!(!collection.has_draft_files_table().unwrap());
        assert_eq!(collection.draft_files(FeedId(1)).unwrap(), Vec::new());
        // A second call does nothing: it does not give an error.
        collection.drop_draft_files_table().unwrap();
    }

    #[test]
    fn a_deleted_feed_removes_the_rows_of_its_pending_files() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let file = DraftFile {
            path: "a.mp3".to_owned(),
            size: 1,
            media_type: "audio/mpeg".to_owned(),
            sha256: "a".to_owned(),
        };
        collection.add_draft_file(feed, &file).unwrap();
        collection.delete_feed(feed).unwrap();
        assert_eq!(collection.draft_files(feed).unwrap(), Vec::new());
    }

    #[test]
    fn save_recipient_needs_an_address_and_keeps_a_saved_wallet_as_it_is() {
        let collection = Collection::open_in_memory().unwrap();
        let save = |recipient: &Recipient| crate::people::save_recipient(&collection, recipient);
        let error = save(&Recipient::default()).unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::Invalid);
        let spaces = Recipient {
            address: Some("   ".to_owned()),
            ..Recipient::default()
        };
        let error = save(&spaces).unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::Invalid);

        let recipient = Recipient {
            address: Some("x".to_owned()),
            name: Some("Old".to_owned()),
            ..Recipient::default()
        };
        let id = save(&recipient).unwrap();
        let other_name = Recipient {
            name: Some("New".to_owned()),
            ..recipient
        };
        assert_eq!(save(&other_name).unwrap(), id);
        let known = collection.known_recipients().unwrap();
        assert_eq!(known.len(), 1);
        assert_eq!(known[0].name.as_deref(), Some("Old"));
    }

    #[test]
    fn a_database_at_the_previous_schema_version_gets_the_kept_blobs_table() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        let previous = FILE_HOST_MIGRATION - 1;
        for migration in &MIGRATIONS[..previous] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", i64::try_from(previous).unwrap())
            .unwrap();
        drop(db);

        let mut collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        let id = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        assert_eq!(collection.kept_blobs(id).unwrap().len(), 0);
        let blob = |path: &str| KeptBlob {
            path: path.to_owned(),
            sha256: "ab".repeat(32),
            size: 5,
        };
        collection
            .replace_kept_blobs(id, &[blob("b.mp3"), blob("a.mp3")])
            .unwrap();
        let paths: Vec<String> = collection
            .kept_blobs(id)
            .unwrap()
            .into_iter()
            .map(|b| b.path)
            .collect();
        assert_eq!(paths, ["a.mp3", "b.mp3"]);
        collection.replace_kept_blobs(id, &[blob("c.mp3")]).unwrap();
        assert_eq!(collection.kept_blobs(id).unwrap(), [blob("c.mp3")]);
    }

    #[test]
    fn a_database_at_the_previous_schema_version_gets_the_signing_plans_table() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        let previous = migration_index("CREATE TABLE signing_plans");
        for migration in &MIGRATIONS[..previous] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", i64::try_from(previous).unwrap())
            .unwrap();
        drop(db);

        let mut collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        let feed = collection.add_feed(None, None).unwrap();
        assert_eq!(collection.signing_plan(feed).unwrap(), None);
        collection.put_signing_plan(feed, "one", 100).unwrap();
        assert_eq!(
            collection.signing_plan(feed).unwrap(),
            Some(("one".to_owned(), 100))
        );
        collection.put_signing_plan(feed, "two", 200).unwrap();
        assert_eq!(
            collection.signing_plan(feed).unwrap(),
            Some(("two".to_owned(), 200))
        );
        collection.remove_signing_plan(feed).unwrap();
        assert_eq!(collection.signing_plan(feed).unwrap(), None);
    }

    #[test]
    fn migration_clears_kept_hosts_without_pending_move_operations() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        let previous = migration_index("UPDATE feeds SET files_connector_kept = NULL");
        for migration in &MIGRATIONS[..previous] {
            db.execute_batch(migration).unwrap();
        }
        db.execute_batch("INSERT INTO connectors (id, kind, name, config, created_at) VALUES (1, 'local', 'Home', '{}', 0);
            INSERT INTO feeds (id, files_connector_kept, created_at) VALUES (1, 1, 0), (2, 1, 0), (3, 1, 0);
            INSERT INTO draft_operations (feed_id, kind, connector_id, path, added_at) VALUES (2, 'delete', 1, 'a.mp3', 0);
            INSERT INTO draft_feed_moves (feed_id, connector_id, path, added_at) VALUES (3, 1, 'feed.xml', 0);")
            .unwrap();
        db.pragma_update(None, "user_version", i64::try_from(previous).unwrap())
            .unwrap();
        drop(db);

        let collection = Collection::open(&path).unwrap();
        let kept: Vec<Option<i64>> = (1..=3)
            .map(|id| {
                collection
                    .db()
                    .query_row(
                        "SELECT files_connector_kept FROM feeds WHERE id = ?1",
                        [id],
                        |row| row.get(0),
                    )
                    .unwrap()
            })
            .collect();
        assert_eq!(kept, [None, Some(1), Some(1)]);
    }

    #[test]
    fn a_database_at_the_previous_schema_version_gets_the_connected_apps_table() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        for migration in &MIGRATIONS[..APP_KEYS_MIGRATION] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(
            None,
            "user_version",
            i64::try_from(APP_KEYS_MIGRATION).unwrap(),
        )
        .unwrap();
        drop(db);

        let collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        assert_eq!(crate::apps::apps(&collection).unwrap().len(), 0);
        let (app, code) = crate::apps::start_pairing(&collection, "Tool").unwrap();
        assert_eq!(app.state, crate::apps::AppState::Waiting);
        assert!(!code.is_empty());
    }

    #[test]
    fn the_app_keys_migration_has_its_index() {
        assert!(
            MIGRATIONS[APP_KEYS_MIGRATION].contains("connected_apps_new"),
            "ADR 0110 items 37 and 38: APP_KEYS_MIGRATION must be the index of its entry in MIGRATIONS"
        );
    }

    #[test]
    fn the_usual_group_migration_gives_each_person_an_empty_group() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        for migration in &MIGRATIONS[..=APP_KEYS_MIGRATION] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(
            None,
            "user_version",
            i64::try_from(APP_KEYS_MIGRATION + 1).unwrap(),
        )
        .unwrap();
        db.execute(
            "INSERT INTO people (name, usual_role, img, href, created_at) VALUES ('Ann', 'Vocalist', '', '', 0)",
            [],
        )
        .unwrap();
        drop(db);

        let collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        let people = crate::people::people(&collection).unwrap();
        assert_eq!(
            people[0].usual_group, "",
            "ADR 0112 item 7: a person from before must get an empty usual group. Check the migration after APP_KEYS_MIGRATION."
        );
        assert_eq!(people[0].usual_role, "Vocalist");
    }

    #[test]
    fn the_nickname_migration_gives_each_person_an_empty_nickname() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        let previous = migration_index("ADD COLUMN nickname");
        for migration in &MIGRATIONS[..previous] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", i64::try_from(previous).unwrap())
            .unwrap();
        db.execute(
            "INSERT INTO people (name, usual_role, img, href, created_at) VALUES ('Ann', 'Vocalist', '', '', 0)",
            [],
        )
        .unwrap();
        drop(db);

        let collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        let people = crate::people::people(&collection).unwrap();
        assert_eq!(
            people[0].nickname, "",
            "ADR 0182 item 12: the migration must give an existing person an empty nickname."
        );
    }

    #[test]
    fn an_upgrade_adds_the_table_of_the_merge_undo() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        let previous = migration_index("CREATE TABLE person_merge_undo");
        for migration in &MIGRATIONS[..previous] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", i64::try_from(previous).unwrap())
            .unwrap();
        drop(db);

        let collection = Collection::open(&path).unwrap();
        let rows: i64 = collection
            .db()
            .query_row("SELECT COUNT(*) FROM person_merge_undo", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(rows, 0);
    }

    #[test]
    fn the_person_values_migration_keeps_each_default_value() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        let previous = migration_index("CREATE TABLE person_values");
        for migration in &MIGRATIONS[..previous] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", i64::try_from(previous).unwrap())
            .unwrap();
        db.execute(
            "INSERT INTO people (name, usual_role, img, href, created_at) VALUES ('Ann', 'Vocalist', 'https://img.example/a.png', 'https://ann.example', 7)",
            [],
        ).unwrap();
        db.execute(
            "INSERT INTO people (name, usual_role, img, href, created_at) VALUES ('Ben', 'Vocalist', '', '', 8)",
            [],
        ).unwrap();
        drop(db);

        let collection = Collection::open(&path).unwrap();
        let values: Vec<(i64, String, String, i64)> = {
            let mut statement = collection.db().prepare(
                "SELECT person_id, kind, value, position FROM person_values ORDER BY person_id, kind",
            ).unwrap();
            statement
                .query_map([], |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
                })
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap()
        };
        assert_eq!(
            values,
            vec![
                (
                    1,
                    "picture".to_owned(),
                    "https://img.example/a.png".to_owned(),
                    0
                ),
                (1, "website".to_owned(), "https://ann.example".to_owned(), 0),
            ],
            "ADR 0196 item 4: migration must retain each non-empty default in person_values."
        );
    }

    /// Make a collection at the schema before the migration of the app keys,
    /// with a token app, an open grant and a grant vault file with two
    /// wrappers.
    fn before_app_keys(dir: &Path) -> PathBuf {
        let path = dir.join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        for migration in &MIGRATIONS[..APP_KEYS_MIGRATION] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(
            None,
            "user_version",
            i64::try_from(APP_KEYS_MIGRATION).unwrap(),
        )
        .unwrap();
        db.execute_batch(
            "INSERT INTO feeds (id, public_url, created_at) VALUES (1, 'https://example.com/a.xml', 0);
             INSERT INTO connected_apps (id, name, token_hash, created_at, app_pubkey)
             VALUES (1, 'Old', 'hash-one', 5, 'aa'), (2, 'Older', 'hash-two', 6, NULL);
             INSERT INTO show_grants (id, feed_id, item_guid, created_at) VALUES (1, 1, 'show', 7);
             INSERT INTO draft_grants (feed_id, item_guid) VALUES (1, 'show');
             INSERT INTO grant_writes (grant_id, app_name, change, written_at) VALUES (1, 'Old', 'go_live', 8);",
        )
        .unwrap();
        path
    }

    #[test]
    fn the_app_keys_migration_makes_a_token_app_without_a_key_and_ends_its_grants() {
        let dir = tempfile::tempdir().unwrap();
        let path = before_app_keys(dir.path());
        let grants = dir.path().join("grants");
        std::fs::create_dir_all(&grants).unwrap();
        let mut vault = crate::vault::OpenVault::create_with_no_wrapper().unwrap();
        vault.put("host", b"secret").unwrap();
        let mut file = vault.file().clone();
        file.set_app_wrapper(1, "sender", "ciphertext");
        file.set_app_wrapper(2, "sender", "ciphertext");
        file.save(&grants.join("1.json")).unwrap();

        let collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        let apps = crate::apps::apps(&collection).unwrap();
        assert_eq!(apps.len(), 2);
        for app in &apps {
            assert_eq!(
                app.state,
                crate::apps::AppState::Token,
                "ADR 0110 item 37: an app from before must get the state token"
            );
            assert_eq!(
                app.pubkey, None,
                "ADR 0110 item 38: the migration must clear the public key of a token app"
            );
        }
        assert_eq!(apps[0].name, "Old");
        assert_eq!(apps[0].created_at, 5);
        // The old token hash does not remain in the table.
        let columns: Vec<String> = collection
            .db()
            .prepare("SELECT name FROM pragma_table_info('connected_apps')")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert!(
            !columns
                .iter()
                .any(|c| c.contains("token") || c == "app_pubkey")
        );
        // No token app can be found by a key, and the grants have ended.
        assert_eq!(
            crate::apps::app_for_pubkey(&collection, "aa").unwrap(),
            None
        );
        let ended: Option<i64> = collection
            .db()
            .query_row("SELECT ended_at FROM show_grants WHERE id=1", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert!(ended.is_some());
        assert_eq!(
            collection.draft_grants(FeedId(1)).unwrap(),
            Vec::<String>::new()
        );
        // The list of granted writes keeps its entry.
        let writes = crate::grant::writes(&collection, 1).unwrap();
        assert_eq!(writes.len(), 1);
        assert_eq!(writes[0].cause, None);
        // The wrappers went out of the grant vault file. The records stay.
        let file = crate::vault::VaultFile::load(&grants.join("1.json")).unwrap();
        assert_eq!(
            file.app_ids(),
            Vec::<i64>::new(),
            "ADR 0110 item 37: the migration must remove each wrapper from each grant vault file"
        );
        // The old key still opens the file: only the wrapper changed.
        assert!(file.open_with_key(&vault.key_for_signer()).is_ok());
        // The migration does not run a second time.
        drop(collection);
        let collection = Collection::open(&path).unwrap();
        assert_eq!(crate::apps::apps(&collection).unwrap().len(), 2);
    }

    #[test]
    fn the_file_host_migration_clears_overrides_and_keeps_the_source_address() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        assert!(
            MIGRATIONS[FILE_HOST_MIGRATION]
                .contains("UPDATE library_files SET connector_id = NULL")
        );
        let previous = FILE_HOST_MIGRATION;
        for migration in &MIGRATIONS[..previous] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", i64::try_from(previous).unwrap())
            .unwrap();
        db.execute_batch(
            "INSERT INTO connectors (id, kind, name, config, created_at) VALUES
                 (1, 'local', 'Release host', '{}', 0),
                 (2, 'local', 'File host', '{}', 0);
             INSERT INTO feeds (id, public_url, connector_id, path, files_connector_id, created_at)
                 VALUES (1, 'https://feed.example/album.xml', 1, 'album.xml', 1, 0);
             INSERT INTO library_files
                 (id, feed_id, path, size, sha256, media_type, local, source_url, connector_id, added_at)
                 VALUES (1, 1, 'song.mp3', 10, 'abc', 'audio/mpeg', 0,
                         'https://file.example/song.mp3', 2, 0);",
        )
        .unwrap();
        db.execute(
            "INSERT INTO drafts (feed_id, base_version, base_xml, draft_xml, updated_at)
             VALUES (1, NULL, ?1, ?2, 0)",
            params![
                b"<rss><channel/> </rss>".as_slice(),
                b"<rss><channel><enclosure url=\"https://file.example/song.mp3\"/></channel></rss>"
                    .as_slice(),
            ],
        )
        .unwrap();
        drop(db);

        let collection = Collection::open(&path).unwrap();
        let file = collection.library_file(LibraryFileId(1)).unwrap();
        let host: Option<i64> = collection
            .db()
            .query_row(
                "SELECT connector_id FROM library_files WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(host, None);
        assert_eq!(
            file.source_url.as_deref(),
            Some("https://file.example/song.mp3")
        );
        let draft_address: Vec<u8> = collection
            .db()
            .query_row(
                "SELECT draft_xml FROM drafts WHERE feed_id = 1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(
            String::from_utf8(draft_address)
                .unwrap()
                .contains("https://file.example/song.mp3")
        );
    }

    #[test]
    fn a_database_at_the_previous_schema_version_gets_the_grant_tables() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        let previous = migration_index("CREATE TABLE draft_grants");
        for migration in &MIGRATIONS[..previous] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", i64::try_from(previous).unwrap())
            .unwrap();
        drop(db);

        let mut collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        let feed = collection.add_feed(None, None).unwrap();
        crate::grant::record(&collection, feed, 1, "wss://live.example.com", 1).unwrap();
        let grant = crate::grant::grant_for(&collection, feed, 1)
            .unwrap()
            .unwrap();
        crate::grant::add_record(
            &collection,
            grant.id,
            "a",
            "Tool",
            &crate::grant::GrantChange::GoLive,
            None,
            2,
        )
        .unwrap();
        collection.delete_feed(feed).unwrap();
        assert_eq!(crate::grant::grant(&collection, grant.id).unwrap(), None);
        assert_eq!(
            crate::grant::writes(&collection, grant.id).unwrap(),
            Vec::new()
        );
    }

    #[test]
    fn the_manual_library_hash_migration_keeps_the_old_comparison() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        let previous = migration_index("ADD COLUMN library_sha256");
        for migration in &MIGRATIONS[..previous] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", i64::try_from(previous).unwrap())
            .unwrap();
        db.execute_batch(
            "INSERT INTO feeds (id, created_at) VALUES (1, 1);
             INSERT INTO connectors (id, kind, name, config, created_at)
             VALUES (1, 'manual', 'Upload', '{}', 1);
             INSERT INTO library_files (id, feed_id, path, size, media_type, local, added_at, sha256)
             VALUES (1, 1, 'Song.mp3', 4, 'audio/mpeg', 1, 1, 'library hash');
             INSERT INTO manual_host_files
             (connector_id, library_file_id, address, length, media_type, sha256)
             VALUES (1, 1, 'https://music.example/Song.mp3', 4, 'audio/mpeg', 'hosted hash');"
        ).unwrap();
        drop(db);
        let collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        let matches = |hash| {
            collection
                .manual_host_file_matches(
                    ConnectorId(1),
                    LibraryFileId(1),
                    "https://music.example/Song.mp3",
                    hash,
                )
                .unwrap()
        };
        assert!(matches("hosted hash"));
        assert!(!matches("library hash"));
        collection
            .put_manual_host_file(
                ConnectorId(1),
                LibraryFileId(1),
                "https://music.example/Song.mp3",
                4,
                "audio/mpeg",
                "hosted hash",
            )
            .unwrap();
        assert!(matches("library hash"));
        assert!(!matches("hosted hash"));
        collection
            .set_library_file_local(LibraryFileId(1), 4, "changed library hash", None)
            .unwrap();
        assert!(!matches("changed library hash"));
    }

    #[test]
    fn the_replacement_migration_keeps_existing_library_and_upload_rows() {
        let dir = tempfile::tempdir_in("../../target").unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        for migration in &MIGRATIONS[..67] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", 67).unwrap();
        db.execute_batch("INSERT INTO feeds (id, created_at) VALUES (1, 1);
            INSERT INTO library_files (feed_id, path, size, media_type, local, added_at) VALUES (1, 'Song.mp3', 4, 'audio/mpeg', 0, 1);
            INSERT INTO uploads (id, feed_id, name, size, received, updated_at) VALUES ('upload', 1, 'New.mp3', 4, '[]', 1);").unwrap();
        drop(db);
        let collection = Collection::open(&path).unwrap();
        let file = collection.library_files(FeedId(1)).unwrap().remove(0);
        assert_eq!(file.path, "Song.mp3");
        assert_eq!(
            collection.library_file_paths(FeedId(1)).unwrap(),
            Vec::new()
        );
        assert_eq!(collection.upload("upload").unwrap().replaces, None);
        let host = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        collection
            .keep_library_file_path(file.id, host, "Other/New.mp3")
            .unwrap();
        collection
            .keep_library_file_path(file.id, host, "Different/New.mp3")
            .unwrap();
        drop(collection);
        let collection = Collection::open(&path).unwrap();
        assert_eq!(
            collection.library_file_paths(FeedId(1)).unwrap(),
            vec![LibraryFilePath {
                library_file_id: file.id,
                connector_id: host,
                path: "Other/New.mp3".to_owned(),
            }]
        );
    }

    #[test]
    fn kept_paths_are_unique_for_each_file_and_host_and_follow_their_deletions() {
        let mut collection = Collection::open_in_memory().unwrap();
        let a = collection.add_connector("local", "A", "{}", None).unwrap();
        let b = collection.add_connector("local", "B", "{}", None).unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let file = collection
            .add_library_file(feed, "Song.mp3", 4, None, "audio/mpeg", false, None, None)
            .unwrap();
        collection
            .keep_library_file_path(file, a, "A/Song.mp3")
            .unwrap();
        collection
            .keep_library_file_path(file, b, "B/Song.mp3")
            .unwrap();
        collection
            .keep_library_file_path(file, a, "Ignored/Song.mp3")
            .unwrap();
        collection
            .record_library_file_path(file, b, "Copy/Song.mp3")
            .unwrap();
        assert_eq!(
            collection.library_file_paths(feed).unwrap(),
            vec![
                LibraryFilePath {
                    library_file_id: file,
                    connector_id: a,
                    path: "A/Song.mp3".to_owned()
                },
                LibraryFilePath {
                    library_file_id: file,
                    connector_id: b,
                    path: "Copy/Song.mp3".to_owned()
                },
            ]
        );
        collection.delete_connector(b).unwrap();
        let paths = collection.library_file_paths(feed).unwrap();
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0].connector_id, a);
        collection.remove_library_file(file).unwrap();
        let count: i64 = collection
            .db()
            .query_row("SELECT count(*) FROM library_file_paths", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn a_deleted_source_association_stays_scoped_to_its_file_host_and_address() {
        let dir = tempfile::tempdir_in("../../target").unwrap();
        let path = dir.path().join("collection.sqlite");
        let mut collection = Collection::open(&path).unwrap();
        let a = collection.add_connector("local", "A", "{}", None).unwrap();
        let b = collection.add_connector("local", "B", "{}", None).unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let source = "https://example.com/Old/Song.mp3";
        let file = collection
            .add_library_file(
                feed,
                "Song.mp3",
                4,
                None,
                "audio/mpeg",
                false,
                Some(source),
                None,
            )
            .unwrap();
        for host in [a, b] {
            collection
                .keep_library_file_path(file, host, "Old/Song.mp3")
                .unwrap();
        }
        for _ in 0..2 {
            collection
                .record_library_file_host_delete(a, "Old/Song.mp3", Some(source))
                .unwrap();
        }
        drop(collection);
        let collection = Collection::open(&path).unwrap();
        crate::people::remove_feed(&collection, feed).unwrap();
        crate::people::undo_delete(&collection).unwrap();
        assert_eq!(
            collection.library_file(file).unwrap().source_url.as_deref(),
            Some(source)
        );
        assert_eq!(
            collection.library_file_source_deletions(feed).unwrap(),
            HashSet::from([(a, file)])
        );
        assert_eq!(
            collection.library_file_paths(feed).unwrap(),
            vec![LibraryFilePath {
                library_file_id: file,
                connector_id: b,
                path: "Old/Song.mp3".to_owned(),
            }]
        );
        collection
            .set_library_file_source_url(file, "https://example.com/New/Song.mp3")
            .unwrap();
        assert!(
            collection
                .library_file_source_deletions(feed)
                .unwrap()
                .is_empty()
        );
        collection
            .set_library_file_source_url(file, source)
            .unwrap();
        assert_eq!(
            collection.library_file_source_deletions(feed).unwrap(),
            HashSet::from([(a, file)])
        );
        collection.delete_connector(a).unwrap();
        assert!(
            collection
                .library_file_source_deletions(feed)
                .unwrap()
                .is_empty()
        );
        collection
            .record_library_file_host_delete(b, "Old/Song.mp3", Some(source))
            .unwrap();
        collection.remove_library_file(file).unwrap();
        let count: i64 = collection
            .db()
            .query_row(
                "SELECT count(*) FROM library_file_paths WHERE deleted_source_url IS NOT NULL",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn an_upload_row_keeps_its_parts_in_sequence_and_without_a_double() {
        let collection = Collection::open_in_memory().unwrap();
        let row = UploadRow {
            id: "ab".repeat(16),
            target: UploadTarget::Feed(FeedId(1)),
            name: "a.mp3".to_owned(),
            size: 20,
            replace: None,
            replaces: Some("https://example.com/old.mp3".to_owned()),
            received: Vec::new(),
            updated_at: 100,
        };
        collection.add_upload(&row).unwrap();
        for part in [2, 0, 2, 1, 10] {
            collection.record_upload_part(&row.id, part, 200).unwrap();
        }
        let found = collection.upload(&row.id).unwrap();
        assert_eq!(found.replaces, row.replaces);
        assert_eq!(found.received, vec![0, 1, 2, 10]);
        assert_eq!(found.updated_at, 200);
        assert_eq!(collection.uploads_of_feed(FeedId(1)).unwrap().len(), 1);
        assert_eq!(collection.uploads_older_than(200).unwrap().len(), 0);
        assert_eq!(collection.uploads_older_than(201).unwrap().len(), 1);
        assert!(collection.remove_upload(&row.id).unwrap());
        assert!(!collection.remove_upload(&row.id).unwrap());
        let error = collection.upload(&row.id).unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::NotFound);
        let error = collection.record_upload_part(&row.id, 0, 1).unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::NotFound);
    }
    #[test]
    fn feed_grant_migration_ends_show_grants_and_preserves_their_write_history() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        for migration in &MIGRATIONS[..64] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", 64).unwrap();
        db.execute_batch("INSERT INTO feeds (id,created_at) VALUES (1,1);
            INSERT INTO show_grants (id,feed_id,item_guid,created_at,app_id,live_value_origin) VALUES (1,1,'show',1,7,'wss://live.example.com');
            INSERT INTO grant_writes (grant_id,app_name,change,written_at) VALUES (1,'Tool','go_live',2);").unwrap();
        drop(db);
        let c = Collection::open(&path).unwrap();
        let ended: Option<i64> = c
            .db()
            .query_row("SELECT ended_at FROM show_grants WHERE id=1", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert!(ended.is_some());
        assert_eq!(crate::grant::open_grants(&c).unwrap(), Vec::new());
        let history = crate::grant::writes(&c, 1).unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].item_guid.as_deref(), Some("show"));
        let new = crate::grant::record(&c, FeedId(1), 7, "wss://live.example.com", 3).unwrap();
        assert!(new.id > 1);
        assert_eq!(crate::grant::writes(&c, new.id).unwrap(), Vec::new());
    }
    fn remove_feed_grant_schema_for_migration_test(c: &Collection) {
        c.db()
            .execute_batch(
                "DROP TABLE library_file_paths; ALTER TABLE uploads DROP COLUMN replaces;",
            )
            .unwrap();
        c.db().execute_batch("ALTER TABLE grant_writes RENAME TO new_grant_writes;
            CREATE TABLE grant_writes (id INTEGER PRIMARY KEY,grant_id INTEGER NOT NULL REFERENCES show_grants(id) ON DELETE CASCADE,app_name TEXT NOT NULL,change TEXT NOT NULL,written_at INTEGER NOT NULL,cause TEXT);
            INSERT INTO grant_writes SELECT id,grant_id,app_name,change,written_at,cause FROM new_grant_writes WHERE grant_id IS NOT NULL;
            DROP TABLE new_grant_writes;
            DROP TABLE feed_grants;").unwrap();
    }
    #[test]
    fn outgoing_migration_adds_request_and_confirmation_times() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        let previous = migration_index("CREATE TABLE outgoing_links");
        for migration in &MIGRATIONS[..previous] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", i64::try_from(previous).unwrap())
            .unwrap();
        drop(db);
        let collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        let count: i64 = collection.db.query_row("SELECT COUNT(*) FROM outgoing_links WHERE requested_at IS NULL AND requested_way IS NULL AND confirmed_at IS NULL", [], |row| row.get(0)).unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn inbox_migration_adds_declined_links_and_keeps_them_after_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        let previous = migration_index("CREATE TABLE declined_links");
        for migration in &MIGRATIONS[..previous] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(None, "user_version", i64::try_from(previous).unwrap())
            .unwrap();
        drop(db);
        let collection = Collection::open(&path).unwrap();
        assert_eq!(collection.schema_version().unwrap(), SCHEMA_VERSION);
        collection
            .set_link_declined("page", "release", "page_lists_release", true)
            .unwrap();
        assert!(
            collection
                .link_declined("page", "release", "page_lists_release")
                .unwrap()
        );
        assert!(
            !collection
                .link_declined("page", "release", "release_names_page")
                .unwrap()
        );
        drop(collection);
        let collection = Collection::open(&path).unwrap();
        assert!(
            collection
                .link_declined("page", "release", "page_lists_release")
                .unwrap()
        );
        collection
            .set_link_declined("page", "release", "page_lists_release", false)
            .unwrap();
        assert!(
            !collection
                .link_declined("page", "release", "page_lists_release")
                .unwrap()
        );
    }
}

#[cfg(test)]
mod host_layout_migration_tests {
    use super::*;

    #[test]
    fn migration_70_detects_existing_layouts_without_a_file_move() {
        let data = tempfile::tempdir().unwrap();
        let path = data.path().join("collection.sqlite");
        let mut collection = Collection::open(&path).unwrap();
        remove_person_feed_schema_for_migration_test(&collection);
        let host = collection
            .add_connector(
                "local",
                "Files",
                &serde_json::json!({ "root": data.path(), "base_url": "https://files.example" })
                    .to_string(),
                None,
            )
            .unwrap();
        let feed = collection
            .add_feed(None, Some((host, "Songs/Album/feed.xml")))
            .unwrap();
        let xml = br#"<rss><channel><item><enclosure url="https://files.example/Songs/Album/Song.mp3" type="audio/mpeg" length="5"/></item></channel></rss>"#;
        collection.record_feed_write(feed, 1, None).unwrap();
        collection.record_written_xml(feed, xml).unwrap();
        let file = data.path().join("keep.txt");
        std::fs::write(&file, b"keep").unwrap();
        collection
            .db
            .execute_batch(
                "DROP TABLE audio_replacements;
                 DROP TABLE connector_layout_feeds;
                 ALTER TABLE connectors DROP COLUMN folder_layout;
                 ALTER TABLE connectors DROP COLUMN found_layout;
                 ALTER TABLE connectors DROP COLUMN last_test;
                 ALTER TABLE connectors DROP COLUMN backup_folder;
                 ALTER TABLE outside_checks DROP COLUMN seen_date;
                 ALTER TABLE outside_checks DROP COLUMN public_date;
                 ALTER TABLE outside_checks DROP COLUMN studio_date;
                 DROP TABLE kept_guids;
                 PRAGMA user_version = 69;",
            )
            .unwrap();
        drop(collection);
        let collection = Collection::open(&path).unwrap();
        assert_eq!(
            crate::host_layout::current(&collection, host).unwrap(),
            crate::host_layout::Layout::Found(crate::host_layout::Pattern {
                media: "Songs/{release}".to_owned(),
                feed_inside: true
            })
        );
        assert_eq!(
            collection.feed(feed).unwrap().path.as_deref(),
            Some("Songs/Album/feed.xml")
        );
        assert_eq!(std::fs::read(file).unwrap(), b"keep");
    }
}

#[cfg(test)]
pub(crate) mod undo_id_tests {
    use super::*;
    use crate::account_archive::{self, LibraryPolicy, Manifest};
    use crate::people::{self, PersonFields};
    use rusqlite::types::Value as SqlValue;

    const PREVIOUS_VERSION: usize = 76;

    pub(crate) fn previous_collection(db: Connection) -> Collection {
        db.pragma_update(None, "foreign_keys", false).unwrap();
        for migration in &MIGRATIONS[..PREVIOUS_VERSION] {
            db.execute_batch(migration).unwrap();
        }
        db.pragma_update(
            None,
            "user_version",
            i64::try_from(PREVIOUS_VERSION).unwrap(),
        )
        .unwrap();
        db.pragma_update(None, "foreign_keys", true).unwrap();
        Collection {
            db,
            data_dir: None,
            asset_rules: None,
        }
    }

    #[test]
    fn undo_ids_keep_a_removed_feed_and_its_successor() {
        let mut collection = Collection::open_in_memory().unwrap();
        let old = collection.add_feed(None, None).unwrap();
        people::remove_feed(&collection, old).unwrap();
        let new = collection.add_feed(None, None).unwrap();
        people::undo_delete(&collection).unwrap();
        assert!(new.0 > old.0);
        assert!(collection.feed(old).is_ok());
        assert!(collection.feed(new).is_ok());
    }

    #[test]
    fn undo_ids_keep_a_deleted_person_and_their_successor() {
        let collection = Collection::open_in_memory().unwrap();
        let add = |name: &str| {
            people::add_person(
                &collection,
                &PersonFields {
                    name: name.to_owned(),
                    ..PersonFields::default()
                },
            )
            .unwrap()
        };
        let old = add("Ann");
        people::remove_person(&collection, old).unwrap();
        let new = add("Ben");
        people::undo_delete(&collection).unwrap();
        assert!(new.0 > old.0);
        assert_eq!(people::person(&collection, old).unwrap().name, "Ann");
        assert_eq!(people::person(&collection, new).unwrap().name, "Ben");
    }

    #[test]
    fn undo_ids_keep_the_rows_of_a_removed_feed_and_its_successor() {
        let mut collection = Collection::open_in_memory().unwrap();
        let host = collection
            .add_connector("local", "Host", "{}", None)
            .unwrap();
        let add = |collection: &mut Collection, name: &str| {
            let feed = collection.add_feed(None, None).unwrap();
            let file = collection
                .add_library_file(feed, name, 4, None, "audio/mpeg", false, None, None)
                .unwrap();
            let url = format!("https://example.org/{name}");
            collection
                .insert_announcement(feed, &url, false, 1, 1)
                .unwrap();
            collection
                .add_old_copy(feed, host, name, None, 1, 7)
                .unwrap();
            (
                feed,
                file,
                collection.announcements(feed).unwrap()[0].id,
                collection.old_copies(feed).unwrap()[0].id,
            )
        };
        let old = add(&mut collection, "old.mp3");
        people::remove_feed(&collection, old.0).unwrap();
        let new = add(&mut collection, "new.mp3");
        people::undo_delete(&collection).unwrap();
        assert!(new.0.0 > old.0.0);
        assert!(new.1.0 > old.1.0);
        assert!(new.2 > old.2);
        assert!(new.3 > old.3);
        for (feed, file, announcement, copy) in [old, new] {
            assert_eq!(collection.library_files(feed).unwrap()[0].id, file);
            assert_eq!(collection.announcements(feed).unwrap()[0].id, announcement);
            assert_eq!(collection.old_copies(feed).unwrap()[0].id, copy);
        }
    }

    fn rows(db: &Connection, sql: &str) -> Vec<Vec<SqlValue>> {
        let mut statement = db.prepare(sql).unwrap();
        let columns = statement.column_count();
        statement
            .query_map([], |row| {
                (0..columns).map(|column| row.get(column)).collect()
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    fn previous_collection_with_rows(path: &Path) -> Collection {
        let previous = previous_collection(Connection::open(path).unwrap());
        let db = previous.db();
        db.execute_batch(
            "INSERT INTO connectors (id, kind, name, config, created_at) VALUES (1, 'local', 'Host', '{}', 1);
             INSERT INTO feeds (id, created_at) VALUES (11, 1);
             INSERT INTO people (id, name, created_at) VALUES (12, 'Ann', 1);
             INSERT INTO person_wallets (id, person_id, address, position, evidence, linked_at)
                 VALUES (13, 12, 'node', 0, 'user', 1);
             INSERT INTO person_keys (id, person_id, npub, evidence, linked_at)
                 VALUES (14, 12, 'npub1ann', 'user', 1);
             INSERT INTO person_credit_names (id, person_id, identity, evidence, linked_at)
                 VALUES (15, 12, 'Ann', 'user', 1);
             INSERT INTO person_support_links (id, person_id, url, position)
                 VALUES (16, 12, 'https://example.org/tip', 0);
             INSERT INTO person_values (id, person_id, kind, value, position, created_at)
                 VALUES (17, 12, 'website', 'https://example.org', 0, 1);
             INSERT INTO change_sets (id, operation, recipient, made_at, person_id)
                 VALUES (18, 'remove_person', 'node', 1, 12);
             INSERT INTO snapshots (id, feed_id, version, xml, taken_at)
                 VALUES (19, 11, 'v1', X'003C', 1);
             INSERT INTO library_files (id, feed_id, path, size, media_type, local, added_at)
                 VALUES (20, 11, 'song.mp3', 4, 'audio/mpeg', 0, 1);
             INSERT INTO draft_operations (id, feed_id, kind, library_file_id, connector_id, path, added_at)
                 VALUES (21, 11, 'copy', 20, 1, 'song.mp3', 1);
             INSERT INTO announcements (id, feed_id, url, podping, state, created_at, next_at)
                 VALUES (22, 11, 'https://example.org/feed.xml', 0, 'sent', 1, 1);
             INSERT INTO old_copies (id, feed_id, connector_id, path, moved_at, wait_days)
                 VALUES (23, 11, 1, 'old.xml', 1, 7);
             INSERT INTO show_grants (id, feed_id, item_guid, created_at)
                 VALUES (24, 11, 'show', 1);
             INSERT INTO feed_grants (id, feed_id, app_id, live_value_origin, created_at)
                 VALUES (25, 11, 1, 'https://example.org', 1);
             INSERT INTO grant_writes (id, grant_id, item_guid, app_name, change, written_at)
                 VALUES (26, 24, 'show', 'App', 'changed', 1);
             CREATE INDEX test_announcements_due ON announcements(next_at) WHERE state = 'waiting';",
        )
        .unwrap();
        previous
    }

    #[test]
    fn undo_ids_migration_keeps_rows_indexes_triggers_and_foreign_keys() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let mut previous = previous_collection_with_rows(&path);
        let table_rows = |db: &Connection| {
            rows(
                db,
                "SELECT name FROM sqlite_master
                 WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
            )
            .into_iter()
            .map(|table| {
                let SqlValue::Text(name) = &table[0] else {
                    panic!("Expected a table name.");
                };
                (
                    name.clone(),
                    rows(db, &format!("SELECT * FROM \"{name}\" ORDER BY rowid")),
                )
            })
            .collect::<Vec<_>>()
        };
        let schema_objects = "SELECT type, name, tbl_name, sql FROM sqlite_master
                              WHERE type IN ('index', 'trigger') ORDER BY type, name";
        let foreign_keys =
            "SELECT m.name, fk.* FROM sqlite_master m, pragma_foreign_key_list(m.name) fk
                            WHERE m.type = 'table' ORDER BY m.name, fk.id, fk.seq";
        let before = table_rows(previous.db());
        let objects = rows(previous.db(), schema_objects);
        let references = rows(previous.db(), foreign_keys);
        assert_eq!(
            rows(previous.db(), "PRAGMA foreign_key_check"),
            Vec::<Vec<SqlValue>>::new()
        );
        previous
            .db
            .pragma_update(None, "foreign_keys", false)
            .unwrap();
        let tx = previous.db.transaction().unwrap();
        migrate_undo_ids(&tx).unwrap();
        tx.commit().unwrap();
        previous
            .db
            .pragma_update(None, "foreign_keys", true)
            .unwrap();
        let migrated = previous;
        assert_eq!(table_rows(migrated.db()), before);
        assert_eq!(rows(migrated.db(), schema_objects), objects);
        assert_eq!(rows(migrated.db(), foreign_keys), references);
        assert_eq!(
            rows(migrated.db(), "PRAGMA foreign_key_check"),
            Vec::<Vec<SqlValue>>::new()
        );
        assert!(
            migrated
                .db()
                .execute("UPDATE snapshots SET version = 'new' WHERE id = 19", [])
                .is_err()
        );
        let sequences = rows(migrated.db(), "SELECT name, seq FROM sqlite_sequence");
        for (table, id) in [
            ("feeds", 11),
            ("people", 12),
            ("person_wallets", 13),
            ("person_keys", 14),
            ("person_credit_names", 15),
            ("person_support_links", 16),
            ("person_values", 17),
            ("change_sets", 18),
            ("snapshots", 19),
            ("library_files", 20),
            ("draft_operations", 21),
            ("announcements", 22),
            ("old_copies", 23),
            ("show_grants", 24),
            ("feed_grants", 25),
            ("grant_writes", 26),
        ] {
            assert!(
                sequences.contains(&vec![
                    SqlValue::Text(table.to_owned()),
                    SqlValue::Integer(id)
                ]),
                "Missing sequence for {table} at {id}."
            );
        }

        migrated
            .db()
            .execute("DELETE FROM change_sets WHERE id = 18", [])
            .unwrap();
        migrated.db().execute(
            "INSERT INTO change_sets (operation, recipient, made_at) VALUES ('remove_person', 'next', 1)",
            [],
        ).unwrap();
        assert!(migrated.db().last_insert_rowid() > 18);
    }

    #[test]
    fn undo_ids_migration_accepts_an_existing_broken_reference() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let previous = previous_collection(Connection::open(&path).unwrap());
        previous
            .db()
            .pragma_update(None, "foreign_keys", false)
            .unwrap();
        previous.db().execute(
            "INSERT INTO snapshots (id, feed_id, version, xml, taken_at) VALUES (12, 99, 'v1', X'00', 1)",
            [],
        ).unwrap();
        let before = rows(previous.db(), "PRAGMA foreign_key_check");
        assert_eq!(before.len(), 1);
        drop(previous);
        let migrated = Collection::open(&path).unwrap();
        assert!(migrated.schema_version().unwrap() > PREVIOUS_VERSION);
        assert_eq!(rows(migrated.db(), "PRAGMA foreign_key_check"), before);
    }

    #[test]
    fn undo_of_a_merge_omits_a_feed_that_left_the_collection() {
        let mut collection = Collection::open_in_memory().unwrap();
        let add = |collection: &Collection, name: &str| {
            let fields = PersonFields {
                name: name.to_owned(),
                ..PersonFields::default()
            };
            people::add_person(collection, &fields).unwrap()
        };
        let kept = add(&collection, "Ann");
        let merged = add(&collection, "Ben");
        let [gone, stays] = [(); 2].map(|()| collection.add_feed(None, None).unwrap());
        for feed in [gone, stays] {
            collection
                .db()
                .execute(
                    "INSERT INTO person_members (person_id, feed_id) VALUES (?1, ?2)",
                    [merged.0, feed.0],
                )
                .unwrap();
        }
        people::merge_people(&collection, kept, merged).unwrap();
        people::remove_feed(&collection, gone).unwrap();
        people::undo_merge(&collection, kept).unwrap();
        assert_eq!(
            people::person(&collection, merged).unwrap().members,
            [stays]
        );
    }

    #[test]
    fn undo_of_a_merge_and_of_a_feed_removal_keep_the_membership() {
        // The value tells if the merge occurs before the removal of the feed.
        for merge_first in [true, false] {
            // The value tells if the undo of the merge occurs before the undo of the removal.
            for merge_undo_first in [true, false] {
                let mut collection = Collection::open_in_memory().unwrap();
                let [kept, merged] = ["Ann", "Ben"].map(|name| {
                    let fields = PersonFields {
                        name: name.to_owned(),
                        ..PersonFields::default()
                    };
                    people::add_person(&collection, &fields).unwrap()
                });
                let feed = collection.add_feed(None, None).unwrap();
                collection
                    .db()
                    .execute(
                        "INSERT INTO person_members (person_id, feed_id) VALUES (?1, ?2)",
                        [merged.0, feed.0],
                    )
                    .unwrap();
                if merge_first {
                    people::merge_people(&collection, kept, merged).unwrap();
                    people::remove_feed(&collection, feed).unwrap();
                } else {
                    people::remove_feed(&collection, feed).unwrap();
                    people::merge_people(&collection, kept, merged).unwrap();
                }
                if merge_undo_first {
                    people::undo_merge(&collection, kept).unwrap();
                    people::undo_delete(&collection).unwrap();
                } else {
                    people::undo_delete(&collection).unwrap();
                    let members = people::person(&collection, kept).unwrap().members;
                    assert_eq!(members, [feed]);
                    people::undo_merge(&collection, kept).unwrap();
                }
                let members = people::person(&collection, kept).unwrap().members;
                assert_eq!(members, [] as [FeedId; 0]);
                let members = people::person(&collection, merged).unwrap().members;
                assert_eq!(members, [feed]);
            }
        }
    }

    fn changed_feed(feed: FeedId) -> ChangeSetFeedRow {
        ChangeSetFeedRow {
            feed_id: feed,
            outcome: r#"{"outcome":"changed"}"#.to_owned(),
            before: None,
            had_draft: false,
            before_files_connector_id: None,
            before_files_connector_kept: None,
            written_at: None,
            reopened: false,
        }
    }

    #[test]
    fn migration_80_keeps_the_write_state_of_existing_feeds() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let mut collection = Collection::open(&path).unwrap();
        let set = collection.add_change_set("{}", "{}", 1, None).unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        collection
            .add_change_set_feed(set, &changed_feed(feed))
            .unwrap();
        collection.mark_change_set_written(feed, 2).unwrap();
        collection
            .db
            .execute_batch(
                "ALTER TABLE change_set_feeds DROP COLUMN reopened;
                 ALTER TABLE change_sets DROP COLUMN last_catalog_step;
                 ALTER TABLE change_sets DROP COLUMN undo_closed;
                 DROP TABLE download_parts;
                 PRAGMA user_version = 79;",
            )
            .unwrap();
        drop(collection);
        let collection = Collection::open(&path).unwrap();
        let row = &collection.change_set_feed_rows(set).unwrap()[0];
        assert_eq!(
            (row.written_at, row.reopened),
            (Some(2), false),
            "Finding 254, ADR 0383 item 91. Keep the earlier write during migration."
        );
    }

    #[test]
    fn a_failed_commit_of_a_nested_step_leaves_no_open_transaction() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let collection = Collection::open(&path).unwrap();
        collection
            .db
            .busy_timeout(std::time::Duration::ZERO)
            .unwrap();
        let reader = Connection::open(&path).unwrap();
        reader
            .execute_batch("BEGIN; SELECT COUNT(*) FROM feeds;")
            .unwrap();
        let count = || {
            collection
                .db
                .query_row("SELECT COUNT(*) FROM people", [], |r| r.get::<_, i64>(0))
                .unwrap()
        };
        let result = collection.feed_creation_transaction(|| {
            collection.db.execute(
                "INSERT INTO people (name, created_at) VALUES ('Ann', '')",
                [],
            )?;
            Ok::<_, CollectionError>(())
        });
        let error = result.unwrap_err();
        assert!(error.to_string().contains("locked"), "{error}");
        assert!(collection.db.is_autocommit());
        assert_eq!(count(), 0);
    }

    #[test]
    fn migration_83_keeps_a_partial_download_without_a_version() {
        let rule = "Finding 259. Keep the partial record and give it no version.";
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let mut collection = Collection::open(&path).unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let file = collection
            .add_library_file(feed, "a.mp3", 5, None, "audio/mpeg", false, None, None)
            .unwrap();
        let name = ".a.part";
        let source = "https://example.com/a.mp3";
        collection.set_download_part(file, name, source).unwrap();
        collection
            .db
            .execute_batch(
                "ALTER TABLE download_parts DROP COLUMN version;
             PRAGMA user_version = 82;",
            )
            .unwrap();
        drop(collection);

        let collection = Collection::open(&path).expect(rule);
        assert_eq!(
            collection.download_part(file).expect(rule),
            Some(DownloadPart {
                name: name.to_owned(),
                source: source.to_owned(),
                version: None
            }),
            "{rule}",
        );
    }

    #[test]
    fn migration_81_takes_no_file_with_the_old_partial_name() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let mut collection = Collection::open(&path).unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let file = collection
            .add_library_file(feed, "a.mp3", 5, None, "audio/mpeg", false, None, None)
            .unwrap();
        collection.queue_download(file).unwrap();
        collection
            .db
            .execute_batch(
                "ALTER TABLE change_sets DROP COLUMN last_catalog_step;
                 ALTER TABLE change_sets DROP COLUMN undo_closed;
                 DROP TABLE download_parts;
                 PRAGMA user_version = 80;",
            )
            .unwrap();
        drop(collection);
        let collection = Collection::open(&path).unwrap();
        assert_eq!(
            collection.download_part(file).unwrap(),
            None,
            "Finding 256, ADR 0363 item 75. A file with the old name can be a user file."
        );
    }

    #[test]
    fn undo_restores_a_feed_whose_change_set_is_closed() {
        let mut collection = Collection::open_in_memory().unwrap();
        let old = collection.add_feed(None, None).unwrap();
        let other = collection.add_feed(None, None).unwrap();
        let closed = collection
            .add_change_set("change", "node", 1, None)
            .unwrap();
        collection
            .add_change_set_feed(closed, &changed_feed(old))
            .unwrap();
        people::remove_feed(&collection, old).unwrap();
        assert_eq!(collection.delete_closed_change_sets().unwrap(), 1);
        let next = collection
            .add_change_set("change", "node", 2, None)
            .unwrap();
        collection
            .add_change_set_feed(next, &changed_feed(other))
            .unwrap();
        people::undo_delete(&collection).unwrap();
        assert!(collection.feed(old).is_ok());
        assert!(next > closed);
        assert_eq!(
            rows(collection.db(), "SELECT feed_id FROM change_set_feeds"),
            [[SqlValue::Integer(other.0)]]
        );
    }

    #[test]
    fn undo_ids_migration_clears_the_older_undo_records() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let previous = previous_collection(Connection::open(&path).unwrap());
        previous
            .db()
            .execute_batch(
                "INSERT INTO delete_undo (id, operation, snapshot) VALUES (1, 'feed', '{}');
                 INSERT INTO person_merge_undo (kept_id, other_id, snapshot) VALUES (1, 2, '{}');",
            )
            .unwrap();
        drop(previous);
        let migrated = Collection::open(&path).unwrap();
        for table in ["delete_undo", "person_merge_undo"] {
            assert!(
                rows(migrated.db(), &format!("SELECT * FROM {table}")).is_empty(),
                "ADR 0375 item 13. A different row can have an ID of the record in {table}."
            );
        }
    }

    #[test]
    fn migration_82_keeps_catalog_step_numbers_and_the_write_state() {
        let step_message =
            "Finding 257. Start above the steps in the set and the delete undo record.";
        let write_message = "Finding 258. Keep Undo closed for written and reopened feeds.";
        for (snapshot, undo_max) in [
            (
                r#"{"catalog_step_feeds":{"rows":[[99,8],[99,7]]},
                    "catalog_step_kept_levels":{"rows":[[98,9],"bad row"]}}"#,
                9,
            ),
            (r#"{"catalog_step_feeds":{"rows":[[99,8]]}}"#, 8),
            ("invalid JSON", 0),
            ("{}", 0),
        ] {
            let mut collection = Collection::open_in_memory().unwrap();
            let feed = collection.add_feed(None, None).unwrap();
            let mut row = changed_feed(feed);
            let [written, reopened, pending] =
                [(); 3].map(|()| collection.add_change_set("{}", "{}", 1, None).unwrap());
            row.written_at = Some(2);
            collection.add_change_set_feed(written, &row).unwrap();
            row.written_at = None;
            row.reopened = true;
            collection.add_change_set_feed(reopened, &row).unwrap();
            row.reopened = false;
            collection.add_change_set_feed(pending, &row).unwrap();
            for (set, step) in [(written, 12), (reopened, 4)] {
                collection
                    .db
                    .execute(
                        "INSERT INTO catalog_steps (change_set_id, step) VALUES (?1, ?2)",
                        params![set, step],
                    )
                    .unwrap();
            }
            collection
                .db
                .execute(
                    "INSERT INTO delete_undo (id, operation, snapshot) VALUES (1, 'feed', ?1)",
                    [snapshot],
                )
                .unwrap();
            collection
                .db
                .execute_batch(
                    "ALTER TABLE change_sets DROP COLUMN last_catalog_step;
                     ALTER TABLE change_sets DROP COLUMN undo_closed;
                     ALTER TABLE download_parts DROP COLUMN version;
                     PRAGMA user_version = 81;",
                )
                .unwrap();

            collection.migrate().expect(step_message);
            for (set, next, closed) in [
                (written, 13, true),
                (reopened, undo_max.max(4) + 1, true),
                (pending, undo_max + 1, false),
            ] {
                assert_eq!(
                    collection.add_catalog_step(set).unwrap(),
                    next,
                    "{step_message}"
                );
                assert_eq!(
                    collection.change_set_row(set).unwrap().unwrap().undo_closed,
                    closed,
                    "{write_message}"
                );
            }
        }
    }

    #[test]
    fn undo_of_a_removed_feed_does_not_join_a_later_catalog_step() {
        let mut collection = Collection::open_in_memory().unwrap();
        let [label, a, b, c] = [(); 4].map(|()| collection.add_feed(None, None).unwrap());
        let set = collection
            .add_change_set("catalog", "node", 1, None)
            .unwrap();
        let sign = |feed: FeedId| {
            let step = collection.add_catalog_step(set).unwrap();
            collection
                .add_change_set_kept_level(set, label, feed, false)
                .unwrap();
            collection
                .add_catalog_step_kept_level(set, step, label, feed, false)
                .unwrap();
            collection
                .add_catalog_step_feed(set, step, feed, None, None)
                .unwrap();
            collection
                .add_change_set_feed(set, &changed_feed(feed))
                .unwrap();
            step
        };
        sign(a);
        let undone = sign(b);
        people::remove_feed(&collection, b).unwrap();
        collection.delete_catalog_step(set, undone).unwrap();
        let next = sign(c);
        people::undo_delete(&collection).unwrap();
        assert!(collection.feed(b).is_ok());
        assert!(
            next > undone,
            "ADR 0375 item 13. Do not use a step number again."
        );
        assert_eq!(
            collection.catalog_step_ids(set).unwrap().last(),
            Some(&next)
        );
        for (table, column) in [
            ("catalog_step_feeds", "feed_id"),
            ("catalog_step_kept_levels", "lower_id"),
            ("change_set_feeds", "feed_id"),
            ("change_set_kept_levels", "lower_id"),
        ] {
            assert_eq!(
                rows(
                    collection.db(),
                    &format!("SELECT {column} FROM {table} ORDER BY {column}")
                ),
                [[SqlValue::Integer(a.0)], [SqlValue::Integer(c.0)]],
                "ADR 0375 item 13. Omit the rows of a step that is gone from {table}."
            );
        }
    }

    #[test]
    fn undo_of_a_removed_feed_keeps_its_catalog_step() {
        let mut collection = Collection::open_in_memory().unwrap();
        let [label, a] = [(); 2].map(|()| collection.add_feed(None, None).unwrap());
        let set = collection
            .add_change_set("catalog", "node", 1, None)
            .unwrap();
        let step = collection.add_catalog_step(set).unwrap();
        collection
            .add_change_set_kept_level(set, label, a, false)
            .unwrap();
        collection
            .add_catalog_step_kept_level(set, step, label, a, false)
            .unwrap();
        collection
            .add_catalog_step_feed(set, step, a, None, None)
            .unwrap();
        collection
            .add_change_set_feed(set, &changed_feed(a))
            .unwrap();
        let links = |collection: &Collection| {
            [
                "catalog_step_feeds",
                "catalog_step_kept_levels",
                "change_set_feeds",
                "change_set_kept_levels",
            ]
            .map(|table| rows(collection.db(), &format!("SELECT * FROM {table}")))
        };
        let before = links(&collection);
        people::remove_feed(&collection, a).unwrap();
        people::undo_delete(&collection).unwrap();
        assert_eq!(links(&collection), before);
    }

    #[test]
    fn undo_ids_migration_applies_on_account_import() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source");
        std::fs::create_dir(&source).unwrap();
        let mut previous =
            previous_collection(Connection::open(source.join("collection.sqlite")).unwrap());
        let old = previous.add_feed(None, None).unwrap();
        drop(previous);
        let vault = crate::vault::OpenVault::create("correct horse battery").unwrap();
        std::fs::write(source.join("vault.json"), vault.file().to_json()).unwrap();
        let manifest = Manifest {
            schema_version: PREVIOUS_VERSION,
            ..Manifest::new(None, vec![])
        };
        let mut bytes = Vec::new();
        account_archive::write_archive(&source, &manifest, false, &mut bytes).unwrap();

        let target = dir.path().join("import");
        let manifest = account_archive::unpack_archive(&bytes[..], &target).unwrap();
        assert_eq!(manifest.schema_version, PREVIOUS_VERSION);
        account_archive::clear_queues(&target).unwrap();
        account_archive::reset_library_root(&target, LibraryPolicy::Relative).unwrap();
        let mut imported = Collection::open(&target.join("collection.sqlite")).unwrap();
        people::remove_feed(&imported, old).unwrap();
        let new = imported.add_feed(None, None).unwrap();
        people::undo_delete(&imported).unwrap();
        assert!(new.0 > old.0);
        assert!(imported.feed(old).is_ok());
        assert!(imported.feed(new).is_ok());
    }
}

#[cfg(test)]
mod host_upload_tests {
    use super::*;

    #[test]
    fn host_upload_migration_keeps_old_rows_and_supports_a_target_without_a_feed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.sqlite");
        let db = Connection::open(&path).unwrap();
        let previous = MIGRATIONS
            .iter()
            .position(|sql| {
                sql.contains("ALTER TABLE uploads RENAME TO uploads_before_host_target")
            })
            .unwrap();
        for migration in &MIGRATIONS[..previous] {
            db.execute_batch(migration).unwrap();
        }
        db.execute("INSERT INTO uploads (id, feed_id, name, size, received, updated_at, replaces) VALUES ('old', 7, 'song.mp3', 5, '[0]', 12, 'https://files.example/old.mp3')", []).unwrap();
        db.pragma_update(None, "user_version", i64::try_from(previous).unwrap())
            .unwrap();
        drop(db);
        let collection = Collection::open(&path).unwrap();
        let old = collection.upload("old").unwrap();
        assert_eq!(old.target, UploadTarget::Feed(FeedId(7)));
        assert_eq!(old.received, [0]);
        assert_eq!(
            old.replaces.as_deref(),
            Some("https://files.example/old.mp3")
        );
        let host = collection
            .add_connector("local", "Files", "{}", None)
            .unwrap();
        let row = UploadRow {
            id: "new".to_owned(),
            target: UploadTarget::Host {
                connector: host,
                path: "folder/data.bin".to_owned(),
            },
            name: "data.bin".to_owned(),
            size: 5,
            replace: None,
            replaces: None,
            received: vec![],
            updated_at: 13,
        };
        collection.add_upload(&row).unwrap();
        assert_eq!(collection.upload("new").unwrap(), row);
        assert_eq!(collection.uploads_of_feed(FeedId(7)).unwrap(), [old]);
        assert_eq!(collection.uploads_older_than(14).unwrap().len(), 2);
    }
}
