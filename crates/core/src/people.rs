//! The people of one user (ADR 0203).
//!
//! A person has a name and links: wallets, Nostr keys, credit names, support
//! links and publisher feeds. The user makes each link. This module writes
//! no feed, and it keeps no secret. A value from a person is a start value
//! in a feed (ADR 0203 item 3).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::BuildHasher;
use std::slice::from_ref;
use std::thread;
use std::time::Duration;

use musicindex_language::Language;
use rusqlite::{Connection, OptionalExtension, params, types::ValueRef};
use serde::{Deserialize, Serialize};

use crate::change_set::{CorrectMatch, RecipientKey};
use crate::collection::{
    Collection, CollectionError, CollectionErrorKind, ConnectorId, CreditRow, FeedId, now,
};
use crate::feed::{
    CreditPlace, Feed, Recipient, RecipientPlace, is_web_address, short_address_repair,
};
use crate::keysend::{self, Lookup, LookupResult};
use crate::lookup::{is_channel_route, norm_name, save_key_of};
use crate::musicindex::PublisherValues;
use crate::net::NetPolicy;
use crate::profiles;
use crate::text::{self, Value};
use crate::web::Web;
use crate::xml::Document;

/// The ID of a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PersonId(pub i64);

/// A credit uses its `npub` as its key, or the name that `normal_name` returns (ADR 0279 item 1).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Identity {
    /// A Nostr key, trimmed and in lowercase.
    Npub(String),
    /// A normal name.
    Name(String),
}

impl Identity {
    /// The identity of a credit, or `None` when it has no key or name.
    #[must_use]
    pub fn of(name: &str, npub: &str) -> Option<Self> {
        let npub = npub.trim().to_lowercase();
        if !npub.is_empty() {
            return Some(Self::Npub(npub));
        }
        let name = normal_name(name);
        if name.is_empty() {
            return None;
        }
        Some(Self::Name(name))
    }

    /// The text that the collection keeps: `npub:{npub}` or `name:{name}`.
    #[must_use]
    pub fn key(&self) -> String {
        match self {
            Self::Npub(npub) => format!("npub:{npub}"),
            Self::Name(name) => format!("name:{name}"),
        }
    }
}

/// A name with no spaces at its two ends, one space for each series of
/// spaces, and lowercase letters. Two names are the same when their normal
/// names are equal.
///
/// The key is `sort_key` of `musicindex-search`, the identity key of a name
/// in the suite.
#[must_use]
pub fn normal_name(name: &str) -> String {
    musicindex_search::name_order::sort_key(name)
}

/// The key that sorts a name on the screen: `order_key` of
/// `musicindex-search` (musicindex ADR 0053 R-LIST-12 item 1). It ignores
/// the marks of a letter and reads a number in a name as a number. Each
/// list of names that the core sorts uses this key.
#[must_use]
pub fn name_order_key(name: &str) -> String {
    musicindex_search::name_order::order_key(name)
}

/// The proof of a link (ADR 0203 item 34): the statement of the user, the
/// keysend lookup or a Nostr signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkEvidence {
    /// The user said so.
    User,
    /// A keysend lookup gave the link.
    Keysend,
    /// A signed Nostr profile gave the link.
    Nostr,
}

impl LinkEvidence {
    /// The text that the collection keeps.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Keysend => "keysend",
            Self::Nostr => "nostr",
        }
    }
}

/// A wallet that the user linked to a person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PersonWallet {
    /// The row ID.
    pub id: i64,
    /// The key that the user linked.
    pub key: RecipientKey,
    /// The recipient type, or empty text.
    pub recipient_type: String,
    /// The place in the list of the wallets of the person.
    pub position: i64,
    /// `user`, `keysend` or `nostr`.
    pub evidence: String,
    /// The Unix time of the link.
    pub linked_at: i64,
}

/// A Nostr key that the user linked to a person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PersonKey {
    /// The row ID.
    pub id: i64,
    /// The `npub`, in lowercase.
    pub npub: String,
    /// `user`, `keysend` or `nostr`.
    pub evidence: String,
    /// The Unix time of the link.
    pub linked_at: i64,
}

/// A credit name of a person, with no Nostr key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CreditName {
    /// The row ID.
    pub id: i64,
    /// [`Identity::key`] of the name.
    pub identity: String,
    /// The trimmed name, or empty text.
    pub name: String,
    /// The value from `normal_name` (ADR 0279 item 3).
    pub normal: String,
    /// `user`, `keysend` or `nostr`.
    pub evidence: String,
    /// The Unix time of the link.
    pub linked_at: i64,
}

/// A support link of a person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SupportLink {
    /// The row ID.
    pub id: i64,
    /// The label, or empty text.
    pub label: String,
    /// The URL.
    pub url: String,
    /// The place in the list of the support links.
    pub position: i64,
}

/// A person with all links.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Person {
    /// The ID.
    pub id: PersonId,
    /// The name.
    pub name: String,
    /// The nickname, or empty text.
    pub nickname: String,
    /// The usual role, as raw text.
    pub usual_role: String,
    /// The usual group for the usual role, as raw text (ADR 0112 item 7).
    pub usual_group: String,
    /// The picture address, or empty text.
    pub img: String,
    /// The information address, or empty text.
    pub href: String,
    /// Picture addresses, ordered by their saved position.
    pub pictures: Vec<PersonValue>,
    /// Website addresses, ordered by their saved position.
    pub websites: Vec<PersonValue>,
    /// The default address that the user selected. Use [`default_address`]
    /// for the address that Studio uses.
    pub default_address: Option<RecipientKey>,
    /// The wallets, by `position`.
    pub wallets: Vec<PersonWallet>,
    /// The Nostr keys, A to Z.
    pub keys: Vec<PersonKey>,
    /// The credit names, A to Z by identity.
    pub credit_names: Vec<CreditName>,
    /// The support links, by `position`.
    pub support_links: Vec<SupportLink>,
    /// The publisher feeds of which the person is a member.
    pub members: Vec<FeedId>,
    /// The read-only links to artist and label pages on Music Index, A to Z
    /// by title (ADR 0159 item 2). A page holds a public feed GUID and a
    /// title. It holds no secret (ADR 0108 item 2).
    pub pages: Vec<PersonPage>,
    /// The time when the user added the person, in seconds since 1970. The
    /// sort "Newest" of the People list uses it (ADR 0153).
    pub created_at: i64,
}

/// A read-only link of a person to an artist or label page on Music Index
/// that is not in the collection (ADR 0159 item 2). Studio writes nothing to
/// that feed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonPage {
    /// The feed GUID of the page. It is public.
    pub feed_guid: String,
    /// The title of the page, from the time of the link.
    pub title: String,
}

/// The linked page that supplied a person value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValueSource {
    /// The feed GUID of the page.
    pub feed_guid: String,
    /// The title of the page.
    pub title: String,
    /// The host of the page feed address.
    pub host: String,
}

/// A picture or website value and its source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonValue {
    /// The address.
    pub value: String,
    /// The linked page source, when one supplied the value.
    pub source: Option<ValueSource>,
    /// The Nostr profile key that supplied the value.
    #[serde(default)]
    pub profile: Option<String>,
}

/// The fields of a person that the user edits.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct PersonFields {
    /// The name. A name of only spaces is refused.
    pub name: String,
    /// The nickname, or empty text.
    #[serde(default)]
    pub nickname: String,
    /// The usual role.
    pub usual_role: String,
    /// The usual group for the usual role.
    pub usual_group: String,
    /// The picture address.
    pub img: String,
    /// The information address.
    pub href: String,
    /// The page that supplied selected values.
    pub source: Option<NewValueSource>,
}

/// The linked page that can supply the picture or website of a new person.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct NewValueSource {
    /// The feed GUID of the page.
    pub feed_guid: String,
    /// The title of the page.
    pub title: String,
    /// The address of the page feed.
    pub feed_url: String,
    /// Whether the page supplied the picture.
    pub img_source: bool,
    /// Whether the page supplied the website.
    pub href_source: bool,
}

fn missing(id: PersonId) -> CollectionError {
    CollectionError::with_kind(
        CollectionErrorKind::NotFound,
        format!("person {} does not exist", id.0),
    )
}

/// The name of a person, for an error that names them.
fn person_name(db: &Connection, id: i64) -> Result<String, CollectionError> {
    Ok(db.query_row("SELECT name FROM people WHERE id = ?1", [id], |r| r.get(0))?)
}

fn conflict(message: impl Into<crate::text::Message>) -> CollectionError {
    CollectionError::with_kind(CollectionErrorKind::Conflict, message)
}

fn parts(key: &RecipientKey) -> (String, String, String) {
    let (address, custom_key, custom_value) = key.parts();
    (
        address.to_owned(),
        custom_key.to_owned(),
        custom_value.to_owned(),
    )
}

pub(crate) fn lookup_map(
    collection: &Collection,
) -> Result<HashMap<String, Lookup>, CollectionError> {
    Ok(collection
        .keysend_lookups()?
        .into_iter()
        .map(|lookup| (lookup.address.clone(), lookup))
        .collect())
}

pub(crate) fn check_person(db: &Connection, id: PersonId) -> Result<(), CollectionError> {
    let found: bool = db.query_row(
        "SELECT EXISTS (SELECT 1 FROM people WHERE id = ?1)",
        [id.0],
        |r| r.get(0),
    )?;
    if found { Ok(()) } else { Err(missing(id)) }
}

/// Give `NotFound` when a delete changed no row.
fn check_removed(changed: usize, what: &str, id: i64) -> Result<(), CollectionError> {
    if changed == 0 {
        return Err(CollectionError::with_kind(
            CollectionErrorKind::NotFound,
            format!("{what} {id} does not exist"),
        ));
    }
    Ok(())
}

fn clean_fields(fields: &PersonFields) -> Result<PersonFields, CollectionError> {
    let name = fields.name.trim();
    if name.is_empty() {
        return Err(CollectionError::invalid(text::message(
            "error-person-name",
            &[],
        )));
    }
    Ok(PersonFields {
        name: name.to_owned(),
        nickname: fields.nickname.trim().to_owned(),
        usual_role: fields.usual_role.trim().to_owned(),
        usual_group: fields.usual_group.trim().to_owned(),
        img: fields.img.trim().to_owned(),
        href: fields.href.trim().to_owned(),
        source: fields.source.clone(),
    })
}

fn insert_person(db: &Connection, fields: &PersonFields) -> Result<PersonId, CollectionError> {
    let fields = clean_fields(fields)?;
    db.execute(
        "INSERT INTO people (name, usual_role, usual_group, img, href, created_at, nickname) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            fields.name,
            fields.usual_role,
            fields.usual_group,
            fields.img,
            fields.href,
            now(),
            fields.nickname
        ],
    )?;
    let id = PersonId(db.last_insert_rowid());
    let source = fields.source.as_ref().and_then(|source| {
        let host = feed_host(&source.feed_url).unwrap_or_default();
        (!source.feed_guid.trim().is_empty()).then(|| ValueSource {
            feed_guid: source.feed_guid.clone(),
            title: source.title.clone(),
            host,
        })
    });
    add_person_value(
        db,
        id,
        "picture",
        &fields.img,
        source
            .as_ref()
            .filter(|_| fields.source.as_ref().is_some_and(|s| s.img_source)),
        None,
    )?;
    add_person_value(
        db,
        id,
        "website",
        &fields.href,
        source
            .as_ref()
            .filter(|_| fields.source.as_ref().is_some_and(|s| s.href_source)),
        None,
    )?;
    Ok(id)
}

/// Add a person with no link.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::Invalid`] for a name of only spaces, and for
/// a picture or an information address that is not a correct web address,
/// with [`CollectionError::address_refusal`] (ADR 0245 item 9).
pub fn add_person(
    collection: &Collection,
    fields: &PersonFields,
) -> Result<PersonId, CollectionError> {
    add_person_with(collection, fields, &PersonSave::default())
}

/// Add a person and its first links in one transaction. A failure of one part
/// adds nothing, so a second try makes no second person.
///
/// # Errors
///
/// Gives the errors of [`add_person`] and of [`save_person`].
pub fn add_person_with(
    collection: &Collection,
    fields: &PersonFields,
    links: &PersonSave,
) -> Result<PersonId, CollectionError> {
    check_address("img", &fields.img)?;
    check_address("href", &fields.href)?;
    let lookups = lookup_map(collection)?;
    let tx = collection.db().unchecked_transaction()?;
    let id = insert_person(&tx, fields)?;
    apply_save(&tx, id, links, &lookups)?;
    tx.commit()?;
    Ok(id)
}

/// Change the fields of a person.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::Invalid`] for a name of only spaces, and
/// [`CollectionErrorKind::NotFound`] for an ID that does not exist.
pub fn change_person(
    collection: &Collection,
    id: PersonId,
    fields: &PersonFields,
) -> Result<(), CollectionError> {
    change_and_clear_undo(collection, id, |db| update_fields(db, id, fields))
}

/// Change a person, then remove its merge Undo, in one step that can nest.
/// A change that fails keeps the merge Undo (finding 253).
fn change_and_clear_undo<T>(
    collection: &Collection,
    id: PersonId,
    change: impl FnOnce(&Connection) -> Result<T, CollectionError>,
) -> Result<T, CollectionError> {
    collection.feed_creation_transaction(|| {
        let result = change(collection.db())?;
        clear_merge_undo(collection.db(), id)?;
        Ok(result)
    })
}

pub(crate) fn clear_merge_undo(db: &Connection, id: PersonId) -> Result<(), CollectionError> {
    db.execute(
        "DELETE FROM person_merge_undo WHERE kept_id = ?1 OR other_id = ?1",
        [id.0],
    )?;
    Ok(())
}

/// Refuse a picture or an information address of a person that is not empty
/// and is not a correct web address (ADR 0245 item 9, ADR 0023 item 2). The
/// error names `field` and gives the repair of [`short_address_repair`] when
/// one exists.
fn check_address(field: &str, text: &str) -> Result<(), CollectionError> {
    let text = text.trim();
    if text.is_empty() || is_web_address(text) {
        return Ok(());
    }
    let repair = short_address_repair(text);
    let message = match &repair {
        Some(repair) => text::message("error-address-short", &[("address", Value::Text(repair))]),
        None => text::message("error-address-incorrect", &[]),
    };
    Err(CollectionError::bad_address(message, field, repair))
}

fn update_fields(
    db: &Connection,
    id: PersonId,
    fields: &PersonFields,
) -> Result<(), CollectionError> {
    let fields = clean_fields(fields)?;
    check_address("img", &fields.img)?;
    check_address("href", &fields.href)?;
    let changed = db.execute(
        "UPDATE people SET name = ?2, usual_role = ?3, usual_group = ?6, img = ?4, href = ?5, nickname = ?7 WHERE id = ?1",
        params![
            id.0,
            fields.name,
            fields.usual_role,
            fields.img,
            fields.href,
            fields.usual_group,
            fields.nickname
        ],
    )?;
    if changed == 0 {
        return Err(missing(id));
    }
    add_person_value(db, id, "picture", &fields.img, None, None)?;
    add_person_value(db, id, "website", &fields.href, None, None)?;
    Ok(())
}

fn add_person_value(
    db: &Connection,
    id: PersonId,
    kind: &str,
    value: &str,
    source: Option<&ValueSource>,
    profile: Option<&str>,
) -> Result<(), CollectionError> {
    if value.is_empty() {
        return Ok(());
    }
    let position: i64 = db.query_row(
        "SELECT COALESCE(MAX(position) + 1, 0) FROM person_values WHERE person_id = ?1 AND kind = ?2",
        params![id.0, kind],
        |row| row.get(0),
    )?;
    db.execute(
        "INSERT OR IGNORE INTO person_values
         (person_id, kind, value, source_guid, source_title, source_host, position, created_at, source_npub)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            id.0,
            kind,
            value,
            source.map(|s| s.feed_guid.as_str()),
            source.map(|s| s.title.as_str()),
            source.map(|s| s.host.as_str()),
            position,
            now(),
            profile
        ],
    )?;
    let column = if kind == "picture" { "img" } else { "href" };
    db.execute(
        &format!("UPDATE people SET {column} = ?2 WHERE id = ?1 AND {column} = ''"),
        params![id.0, value],
    )?;
    Ok(())
}

fn person_values_of(
    db: &Connection,
    id: PersonId,
) -> Result<(Vec<PersonValue>, Vec<PersonValue>), CollectionError> {
    let read = |kind| -> Result<Vec<PersonValue>, CollectionError> {
        let mut statement = db.prepare(
            "SELECT value, source_guid, source_title, source_host, source_npub FROM person_values
             WHERE person_id = ?1 AND kind = ?2 ORDER BY position, id",
        )?;
        Ok(statement
            .query_map(params![id.0, kind], |row| {
                let source = match (row.get(1)?, row.get(2)?, row.get(3)?) {
                    (Some(feed_guid), Some(title), Some(host)) => Some(ValueSource {
                        feed_guid,
                        title,
                        host,
                    }),
                    _ => None,
                };
                Ok(PersonValue {
                    value: row.get(0)?,
                    source,
                    profile: row.get(4)?,
                })
            })?
            .collect::<Result<_, _>>()?)
    };
    Ok((read("picture")?, read("website")?))
}

/// Remove a person with each link.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::NotFound`] for an ID that does not exist.
pub fn remove_person(collection: &Collection, id: PersonId) -> Result<(), CollectionError> {
    let previous = removal_for_cleanup(collection);
    let tx = collection.db().unchecked_transaction()?;
    let snapshot = delete_snapshot(&tx, PERSON_DELETE_TABLES, id.0)?;
    if snapshot["people"]["rows"]
        .as_array()
        .is_none_or(Vec::is_empty)
    {
        return Err(missing(id));
    }
    clear_merge_undo(&tx, id)?;
    let changed = tx.execute("DELETE FROM people WHERE id = ?1", [id.0])?;
    if changed == 0 {
        return Err(missing(id));
    }
    save_delete_undo(&tx, "person", &snapshot)?;
    tx.commit()?;
    finish_delete_folder(collection, previous.as_ref());
    Ok(())
}

/// Set the name of each person that has a wallet in `keys`. A name of only
/// spaces changes nothing (ADR 0203 item 29).
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn rename_with_wallets(
    collection: &Collection,
    keys: &[RecipientKey],
    name: &str,
) -> Result<(), CollectionError> {
    let name = name.trim();
    if name.is_empty() {
        return Ok(());
    }
    for key in keys {
        let (address, custom_key, custom_value) = key.parts();
        collection.db().execute(
            "UPDATE people SET name = ?1 WHERE id IN
                 (SELECT person_id FROM person_wallets
                  WHERE address = ?2 AND custom_key = ?3 AND custom_value = ?4)",
            params![name, address, custom_key, custom_value],
        )?;
    }
    Ok(())
}

/// The type of a wallet row from its address (ADR 0203 item 12). A Lightning
/// address has `@`, and a node key has none. A row from before this rule can
/// hold a different type, so a read also applies it. A row with no type stays.
fn wallet_type(address: &str, stored: &str) -> String {
    match stored.trim() {
        "lnaddress" | "node" if address.contains('@') => "lnaddress".to_owned(),
        "lnaddress" | "node" => "node".to_owned(),
        other => other.to_owned(),
    }
}

fn wallets_of(db: &Connection, id: PersonId) -> Result<Vec<PersonWallet>, CollectionError> {
    let mut statement = db.prepare(
        "SELECT id, address, custom_key, custom_value, recipient_type, position, evidence, linked_at
         FROM person_wallets WHERE person_id = ?1 ORDER BY position, id",
    )?;
    let rows = statement.query_map([id.0], |r| {
        let custom_key: String = r.get(2)?;
        let custom_value: String = r.get(3)?;
        let address: String = r.get(1)?;
        let stored: String = r.get(4)?;
        Ok(PersonWallet {
            id: r.get(0)?,
            recipient_type: wallet_type(&address, &stored),
            key: RecipientKey {
                address,
                custom_key: Some(custom_key).filter(|t| !t.is_empty()),
                custom_value: Some(custom_value).filter(|t| !t.is_empty()),
            },
            position: r.get(5)?,
            evidence: r.get(6)?,
            linked_at: r.get(7)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

type PersonLists = (Vec<PersonWallet>, Vec<PersonValue>, Vec<PersonValue>);

fn read_person_lists(db: &Connection, id: PersonId) -> Result<PersonLists, CollectionError> {
    let (pictures, websites) = person_values_of(db, id)?;
    Ok((wallets_of(db, id)?, pictures, websites))
}

fn read_person(db: &Connection, id: PersonId) -> Result<Person, CollectionError> {
    let mut person = read_person_rows(db, id)?;
    // musicindex ADR 0053 R-LIST-12 item 1. The stable sort keeps the
    // sequence of the query for equal keys.
    person
        .credit_names
        .sort_by_cached_key(|credit| name_order_key(&credit.name));
    person
        .pages
        .sort_by_cached_key(|page| name_order_key(&page.title));
    Ok(person)
}

fn read_person_rows(db: &Connection, id: PersonId) -> Result<Person, CollectionError> {
    let mut person = db
        .query_row(
            "SELECT name, usual_role, img, href, default_address, default_custom_key, default_custom_value, usual_group,
                    nickname,
                    created_at
             FROM people WHERE id = ?1",
            [id.0],
            |r| {
                let address: Option<String> = r.get(4)?;
                let custom_key: String = r.get(5)?;
                let custom_value: String = r.get(6)?;
                Ok(Person {
                    id,
                    name: r.get(0)?,
                    nickname: r.get(8)?,
                    usual_role: r.get(1)?,
                    usual_group: r.get(7)?,
                    img: r.get(2)?,
                    href: r.get(3)?,
                    pictures: Vec::new(),
                    websites: Vec::new(),
                    default_address: address.map(|address| RecipientKey {
                        address,
                        custom_key: Some(custom_key).filter(|t| !t.is_empty()),
                        custom_value: Some(custom_value).filter(|t| !t.is_empty()),
                    }),
                    wallets: Vec::new(),
                    keys: Vec::new(),
                    credit_names: Vec::new(),
                    support_links: Vec::new(),
                    members: Vec::new(),
                    pages: Vec::new(),
                    created_at: r.get(9)?,
                })
            },
        )
        .optional()?
        .ok_or_else(|| missing(id))?;
    (person.wallets, person.pictures, person.websites) = read_person_lists(db, id)?;

    let mut statement = db.prepare(
        "SELECT id, npub, evidence, linked_at FROM person_keys WHERE person_id = ?1 ORDER BY npub",
    )?;
    person.keys = statement
        .query_map([id.0], |r| {
            Ok(PersonKey {
                id: r.get(0)?,
                npub: r.get(1)?,
                evidence: r.get(2)?,
                linked_at: r.get(3)?,
            })
        })?
        .collect::<Result<_, _>>()?;

    let mut statement = db.prepare(
        "SELECT id, identity, name, evidence, linked_at
         FROM person_credit_names WHERE person_id = ?1 ORDER BY identity",
    )?;
    person.credit_names = statement
        .query_map([id.0], |r| {
            Ok(CreditName {
                id: r.get(0)?,
                identity: r.get(1)?,
                name: r.get(2)?,
                normal: normal_name(&r.get::<_, String>(2)?),
                evidence: r.get(3)?,
                linked_at: r.get(4)?,
            })
        })?
        .collect::<Result<_, _>>()?;

    let mut statement = db.prepare(
        "SELECT id, label, url, position FROM person_support_links
         WHERE person_id = ?1 ORDER BY position, id",
    )?;
    person.support_links = statement
        .query_map([id.0], |r| {
            Ok(SupportLink {
                id: r.get(0)?,
                label: r.get(1)?,
                url: r.get(2)?,
                position: r.get(3)?,
            })
        })?
        .collect::<Result<_, _>>()?;

    let mut statement =
        db.prepare("SELECT feed_id FROM person_members WHERE person_id = ?1 ORDER BY feed_id")?;
    person.members = statement
        .query_map([id.0], |r| Ok(FeedId(r.get(0)?)))?
        .collect::<Result<_, _>>()?;

    let mut statement = db.prepare(
        "SELECT feed_guid, title FROM person_pages WHERE person_id = ?1
         ORDER BY title COLLATE NOCASE, feed_guid",
    )?;
    person.pages = statement
        .query_map([id.0], |r| {
            Ok(PersonPage {
                feed_guid: r.get(0)?,
                title: r.get(1)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(person)
}

/// Each person, A to Z by the order key of the name, then by normal name
/// and by ID (musicindex ADR 0053 R-LIST-12 item 1).
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn people(collection: &Collection) -> Result<Vec<Person>, CollectionError> {
    let db = collection.db();
    let mut statement = db.prepare("SELECT id FROM people")?;
    let ids: Vec<i64> = statement
        .query_map([], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    drop(statement);
    let mut list = Vec::new();
    for id in ids {
        list.push(read_person(db, PersonId(id))?);
    }
    list.sort_by_cached_key(|person| {
        (
            name_order_key(&person.name),
            normal_name(&person.name),
            person.id.0,
        )
    });
    Ok(list)
}

/// A page marker of a person (ADR 0334). It holds no secret.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PageMarker {
    /// A publisher feed that the user linked to the person.
    Page {
        /// The marker text.
        text: String,
        /// The linked feed.
        feed_id: FeedId,
        /// The first Catalog role, for the dot.
        role: Option<crate::collection::PublisherRole>,
    },
    /// A page with the same normal name that the user can link.
    LinkIt {
        /// The button text.
        text: String,
        /// The proposed feed.
        feed_id: FeedId,
    },
    /// The feed of the person.
    PersonFeed {
        /// The marker text.
        text: String,
        /// The person feed.
        feed_id: FeedId,
    },
    /// The person has no person feed or linked page.
    NoPersonFeed {
        /// The marker text.
        text: String,
    },
}

/// The page markers of a person, from the collection (ADR 0334)
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn page_markers(
    collection: &Collection,
    person: &Person,
    language: Language,
) -> Result<Vec<PageMarker>, CollectionError> {
    use crate::collection::PublisherRole;

    let name = normal_name(&person.name);
    let nickname = normal_name(&person.nickname);
    let mut markers = Vec::new();
    for feed in collection.feeds()? {
        if feed.medium.as_deref() != Some("publisher") {
            continue;
        }
        let role = feed.publisher_roles.iter().min().copied();
        let title = feed
            .title
            .clone()
            .unwrap_or_else(|| text::text(language, "untitled-feed", &[]));
        let normal_title = normal_name(feed.title.as_deref().unwrap_or_default());
        let label = role == Some(PublisherRole::Label);
        let values = [("title", Value::Text(&title))];
        if person.members.contains(&feed.id) {
            let sentence = if label {
                text::text(language, "person-marker-label-page", &values)
            } else {
                text::text(language, "person-marker-artist-page", &values)
            };
            markers.push(PageMarker::Page {
                text: sentence,
                feed_id: feed.id,
                role,
            });
        } else if !normal_title.is_empty() && (normal_title == name || normal_title == nickname) {
            let sentence = if label {
                text::text(language, "person-marker-link-label", &values)
            } else {
                text::text(language, "person-marker-link-artist", &values)
            };
            markers.push(PageMarker::LinkIt {
                text: sentence,
                feed_id: feed.id,
            });
        }
    }
    if let Some(record) = crate::person_feed::current_person_feed(collection, person.id)? {
        markers.push(PageMarker::PersonFeed {
            text: text::text(language, "person-marker-feed", &[]),
            feed_id: record.feed_id,
        });
    } else if person.pages.is_empty()
        && !markers
            .iter()
            .any(|marker| matches!(marker, PageMarker::Page { .. }))
    {
        markers.push(PageMarker::NoPersonFeed {
            text: text::text(language, "person-marker-no-feed", &[]),
        });
    }
    Ok(markers)
}

/// One person by ID.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::NotFound`] for an ID that does not exist.
pub fn person(collection: &Collection, id: PersonId) -> Result<Person, CollectionError> {
    read_person(collection.db(), id)
}

/// The person that has a wallet with the same wallet key as `key`.
fn owner_of_wallet<S: BuildHasher>(
    db: &Connection,
    key: &RecipientKey,
    lookups: &HashMap<String, Lookup, S>,
) -> Result<Option<PersonId>, CollectionError> {
    let wanted = parts(&keysend::wallet_key(key, lookups));
    let mut statement =
        db.prepare("SELECT person_id, address, custom_key, custom_value FROM person_wallets")?;
    let rows = statement.query_map([], |r| {
        let custom_key: String = r.get(2)?;
        let custom_value: String = r.get(3)?;
        Ok((
            PersonId(r.get(0)?),
            RecipientKey {
                address: r.get(1)?,
                custom_key: Some(custom_key).filter(|t| !t.is_empty()),
                custom_value: Some(custom_value).filter(|t| !t.is_empty()),
            },
        ))
    })?;
    for row in rows {
        let (person, stored) = row?;
        if parts(&keysend::wallet_key(&stored, lookups)) == wanted {
            return Ok(Some(person));
        }
    }
    Ok(None)
}

/// The person that has a wallet with the same wallet key as `key`.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn person_of_wallet<S: BuildHasher>(
    collection: &Collection,
    key: &RecipientKey,
    lookups: &HashMap<String, Lookup, S>,
) -> Result<Option<PersonId>, CollectionError> {
    owner_of_wallet(collection.db(), key, lookups)
}

fn insert_wallet<S: BuildHasher>(
    db: &Connection,
    id: PersonId,
    key: &RecipientKey,
    recipient_type: &str,
    evidence: LinkEvidence,
    lookups: &HashMap<String, Lookup, S>,
) -> Result<i64, CollectionError> {
    check_person(db, id)?;
    if key.address.trim().is_empty() {
        return Err(CollectionError::invalid(text::message(
            "error-wallet-address",
            &[],
        )));
    }
    if let Some(owner) = owner_of_wallet(db, key, lookups)?
        && owner != id
    {
        let name = person_name(db, owner.0)?;
        return Err(conflict(text::message(
            "error-wallet-of-person",
            &[("name", Value::Text(&name))],
        )));
    }
    let (address, custom_key, custom_value) = key.parts();
    let existing: Option<i64> = db
        .query_row(
            "SELECT id FROM person_wallets
             WHERE address = ?1 AND custom_key = ?2 AND custom_value = ?3",
            params![address, custom_key, custom_value],
            |r| r.get(0),
        )
        .optional()?;
    if let Some(existing) = existing {
        return Ok(existing);
    }
    let position: i64 = db.query_row(
        "SELECT COALESCE(MAX(position) + 1, 0) FROM person_wallets WHERE person_id = ?1",
        [id.0],
        |r| r.get(0),
    )?;
    db.execute(
        "INSERT INTO person_wallets
             (person_id, address, custom_key, custom_value, recipient_type, position, evidence, linked_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            id.0,
            address,
            custom_key,
            custom_value,
            wallet_type(address, recipient_type),
            position,
            evidence.as_str(),
            now()
        ],
    )?;
    Ok(db.last_insert_rowid())
}

/// Link a wallet to a person. The user makes the link. A key that is in the
/// person already gives its row ID.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::Conflict`] when a different person has a
/// wallet with the same wallet key, [`CollectionErrorKind::Invalid`] for an
/// empty address and [`CollectionErrorKind::NotFound`] for an unknown person.
pub fn add_wallet(
    collection: &Collection,
    id: PersonId,
    key: &RecipientKey,
    recipient_type: &str,
    evidence: LinkEvidence,
) -> Result<i64, CollectionError> {
    change_and_clear_undo(collection, id, |db| {
        let lookups = lookup_map(collection)?;
        insert_wallet(db, id, key, recipient_type, evidence, &lookups)
    })
}

/// True when `key` is a member of a wallet of `person`.
fn is_member<S: BuildHasher>(
    person: &Person,
    key: &RecipientKey,
    lookups: &HashMap<String, Lookup, S>,
) -> bool {
    person.wallets.iter().any(|w| {
        keysend::wallet_of(&w.key, lookups)
            .1
            .iter()
            .any(|m| m.parts() == key.parts())
    })
}

/// A member of a wallet, for the menu of the default address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WalletMember {
    /// The key of the member.
    pub key: RecipientKey,
    /// `lnaddress` or `node`, or the type of the wallet row for its own key.
    pub recipient_type: String,
}

/// The members of `wallet` (ADR 0207 item 38). The list always holds
/// `wallet.key`, with the recipient type of the wallet row. Each other
/// member, and a wallet row with no type, has the type `lnaddress` for an
/// address with `@`, else `node`.
#[must_use]
pub fn wallet_members<S: BuildHasher>(
    wallet: &PersonWallet,
    lookups: &HashMap<String, Lookup, S>,
) -> Vec<WalletMember> {
    let type_of = |key: &RecipientKey| {
        if key.parts() == wallet.key.parts() && !wallet.recipient_type.is_empty() {
            wallet.recipient_type.clone()
        } else if key.address.contains('@') {
            "lnaddress".to_owned()
        } else {
            "node".to_owned()
        }
    };
    let wallet_key = keysend::wallet_key(&wallet.key, lookups);
    let mut members: Vec<WalletMember> = keysend::members(&wallet_key, lookups)
        .into_iter()
        .map(|key| {
            let recipient_type = type_of(&key);
            WalletMember {
                key,
                recipient_type,
            }
        })
        .collect();
    if !members.iter().any(|m| m.key.parts() == wallet.key.parts()) {
        members.insert(
            0,
            WalletMember {
                key: wallet.key.clone(),
                recipient_type: type_of(&wallet.key),
            },
        );
    }
    members
}

/// Remove a wallet of a person. The default address goes back to none when
/// no wallet of the person has it any more.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::NotFound`] when the person has no such
/// wallet.
pub fn remove_wallet(
    collection: &Collection,
    id: PersonId,
    wallet_id: i64,
) -> Result<(), CollectionError> {
    change_and_clear_undo(collection, id, |db| {
        let lookups = lookup_map(collection)?;
        let changed = db.execute(
            "DELETE FROM person_wallets WHERE id = ?1 AND person_id = ?2",
            params![wallet_id, id.0],
        )?;
        check_removed(changed, "wallet", wallet_id)?;
        let person = read_person(db, id)?;
        if let Some(default) = &person.default_address
            && !is_member(&person, default, &lookups)
        {
            db.execute(
            "UPDATE people SET default_address = NULL, default_custom_key = '', default_custom_value = ''
             WHERE id = ?1",
            [id.0],
        )?;
        }
        Ok(())
    })
}

/// Change a wallet of a person (ADR 0141 items 6 to 8). The new key replaces the
/// whole wallet, also each address that the keysend lookup joined to it, and it
/// keeps the place of the wallet. A default address in the old wallet moves to
/// the new key. A change writes no feed.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::NotFound`] for an unknown wallet,
/// [`CollectionErrorKind::Invalid`] for an empty address and
/// [`CollectionErrorKind::Conflict`] when a different person has the new wallet.
pub fn change_wallet(
    collection: &Collection,
    id: PersonId,
    wallet_id: i64,
    key: &RecipientKey,
    recipient_type: &str,
) -> Result<i64, CollectionError> {
    change_and_clear_undo(collection, id, |db| {
        let lookups = lookup_map(collection)?;
        let person = read_person(db, id)?;
        let old = person
            .wallets
            .iter()
            .find(|w| w.id == wallet_id)
            .ok_or_else(|| {
                CollectionError::with_kind(
                    CollectionErrorKind::NotFound,
                    format!("wallet {wallet_id} does not exist"),
                )
            })?;
        let had_default = person.default_address.as_ref().is_some_and(|default| {
            wallet_members(old, &lookups)
                .iter()
                .any(|m| m.key.parts() == default.parts())
        });
        db.execute("DELETE FROM person_wallets WHERE id = ?1", [wallet_id])?;
        let new_id = insert_wallet(db, id, key, recipient_type, LinkEvidence::User, &lookups)?;
        db.execute(
            "UPDATE person_wallets SET position = ?2 WHERE id = ?1",
            params![new_id, old.position],
        )?;
        if had_default {
            write_default_address(db, id, Some(key), &lookups)?;
        }
        Ok(new_id)
    })
}

fn insert_key(db: &Connection, id: PersonId, npub: &str) -> Result<i64, CollectionError> {
    check_person(db, id)?;
    let npub = npub.trim().to_lowercase();
    if !npub.starts_with("npub1") {
        return Err(CollectionError::invalid(text::message(
            "error-key-npub",
            &[],
        )));
    }
    let owner: Option<(i64, i64)> = db
        .query_row(
            "SELECT id, person_id FROM person_keys WHERE npub = ?1",
            [&npub],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    match owner {
        Some((row, person)) if person == id.0 => Ok(row),
        Some((_, person)) => Err(conflict(text::message(
            "error-key-of-person",
            &[("name", Value::Text(&person_name(db, person)?))],
        ))),
        None => {
            db.execute(
                "INSERT INTO person_keys (person_id, npub, evidence, linked_at)
                 VALUES (?1, ?2, 'user', ?3)",
                params![id.0, npub, now()],
            )?;
            Ok(db.last_insert_rowid())
        }
    }
}

/// Link a Nostr key to a person. A key that is in the person already gives
/// its row ID.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::Invalid`] for a text that does not start
/// with `npub1`, and [`CollectionErrorKind::Conflict`] for the key of a
/// different person.
pub fn add_key(collection: &Collection, id: PersonId, npub: &str) -> Result<i64, CollectionError> {
    change_and_clear_undo(collection, id, |db| insert_key(db, id, npub))
}

/// Remove a Nostr key of a person.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::NotFound`] when the person has no such key.
pub fn remove_key(
    collection: &Collection,
    id: PersonId,
    key_id: i64,
) -> Result<(), CollectionError> {
    change_and_clear_undo(collection, id, |db| {
        let changed = db.execute(
            "DELETE FROM person_keys WHERE id = ?1 AND person_id = ?2",
            params![key_id, id.0],
        )?;
        check_removed(changed, "Nostr key", key_id)
    })
}

fn insert_credit_name(db: &Connection, id: PersonId, name: &str) -> Result<i64, CollectionError> {
    check_person(db, id)?;
    let Some(identity) = Identity::of(name, "") else {
        return Err(CollectionError::invalid(text::message(
            "error-credit-name",
            &[],
        )));
    };
    let key = identity.key();
    let owner: Option<(i64, i64)> = db
        .query_row(
            "SELECT id, person_id FROM person_credit_names WHERE identity = ?1",
            [&key],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    match owner {
        Some((row, person)) if person == id.0 => Ok(row),
        Some((_, person)) => Err(conflict(text::message(
            "error-credit-name-of-person",
            &[("name", Value::Text(&person_name(db, person)?))],
        ))),
        None => {
            db.execute(
                "INSERT INTO person_credit_names
                     (person_id, identity, name, evidence, linked_at)
                 VALUES (?1, ?2, ?3, 'user', ?4)",
                params![id.0, key, name.trim(), now()],
            )?;
            Ok(db.last_insert_rowid())
        }
    }
}

/// Link a credit name to a person. A credit name that is in the person
/// already gives its row ID.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::Invalid`] when the credit has no identity,
/// and [`CollectionErrorKind::Conflict`] for the identity of a different
/// person.
pub fn add_credit_name(
    collection: &Collection,
    id: PersonId,
    name: &str,
    npub: &str,
) -> Result<i64, CollectionError> {
    let tx = collection.db().unchecked_transaction()?;
    clear_merge_undo(&tx, id)?;
    let key_id = if npub.trim().is_empty() {
        None
    } else {
        Some(insert_key(&tx, id, npub)?)
    };
    let result = if name.trim().is_empty() {
        key_id.ok_or_else(|| {
            CollectionError::invalid(text::message("error-credit-name-or-key", &[]))
        })?
    } else {
        insert_credit_name(&tx, id, name)?
    };
    tx.commit()?;
    Ok(result)
}

/// Change a credit name of a person (ADR 0276 item 5). A key goes into the
/// key list. No key is removed, and no feed changes.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::Invalid`] when the credit has no name,
/// [`CollectionErrorKind::Conflict`] when a different credit name has the
/// identity, and [`CollectionErrorKind::NotFound`] when the person has no such
/// credit name.
pub fn change_credit_name(
    collection: &Collection,
    id: PersonId,
    credit_name_id: i64,
    name: &str,
    npub: &str,
) -> Result<(), CollectionError> {
    let tx = collection.db().unchecked_transaction()?;
    clear_merge_undo(&tx, id)?;
    let db = &tx;
    let Some(identity) = Identity::of(name, "") else {
        return Err(CollectionError::invalid(text::message(
            "error-credit-name",
            &[],
        )));
    };
    let key = identity.key();
    let owner: Option<i64> = db
        .query_row(
            "SELECT id FROM person_credit_names WHERE identity = ?1 AND id <> ?2",
            params![key, credit_name_id],
            |r| r.get(0),
        )
        .optional()?;
    if owner.is_some() {
        return Err(conflict(text::message("error-credit-name-same", &[])));
    }
    let changed = db.execute(
        "UPDATE person_credit_names SET identity = ?1, name = ?2
         WHERE id = ?3 AND person_id = ?4",
        params![key, name.trim(), credit_name_id, id.0],
    )?;
    check_removed(changed, "credit name", credit_name_id)?;
    if !npub.trim().is_empty() {
        insert_key(&tx, id, npub)?;
    }
    tx.commit()?;
    Ok(())
}

/// Remove a credit name of a person.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::NotFound`] when the person has no such
/// credit name.
pub fn remove_credit_name(
    collection: &Collection,
    id: PersonId,
    credit_name_id: i64,
) -> Result<(), CollectionError> {
    change_and_clear_undo(collection, id, |db| {
        let changed = db.execute(
            "DELETE FROM person_credit_names WHERE id = ?1 AND person_id = ?2",
            params![credit_name_id, id.0],
        )?;
        check_removed(changed, "credit name", credit_name_id)
    })
}

/// The trimmed URL of a support link.
fn web_url(url: &str) -> Result<&str, CollectionError> {
    let url = url.trim();
    let lower = url.to_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        Ok(url)
    } else {
        Err(CollectionError::invalid(text::message(
            "error-support-link",
            &[],
        )))
    }
}

/// Change a support link of a person (ADR 0146 item 6). No feed changes.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::Invalid`] for a URL that does not start with
/// `https://` or `http://`, and [`CollectionErrorKind::NotFound`] when the
/// person has no such link.
pub fn change_support_link(
    collection: &Collection,
    id: PersonId,
    link_id: i64,
    label: &str,
    url: &str,
) -> Result<(), CollectionError> {
    change_and_clear_undo(collection, id, |db| {
        let changed = db.execute(
            "UPDATE person_support_links SET label = ?1, url = ?2 WHERE id = ?3 AND person_id = ?4",
            params![label.trim(), web_url(url)?, link_id, id.0],
        )?;
        check_removed(changed, "support link", link_id)
    })
}

/// Add a support link to a person.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::Invalid`] for a URL that does not start with
/// `https://` or `http://`.
pub fn add_support_link(
    collection: &Collection,
    id: PersonId,
    label: &str,
    url: &str,
) -> Result<i64, CollectionError> {
    change_and_clear_undo(collection, id, |db| {
        check_person(db, id)?;
        let url = web_url(url)?;
        let position: i64 = db.query_row(
            "SELECT COALESCE(MAX(position) + 1, 0) FROM person_support_links WHERE person_id = ?1",
            [id.0],
            |r| r.get(0),
        )?;
        db.execute(
            "INSERT INTO person_support_links (person_id, label, url, position)
         VALUES (?1, ?2, ?3, ?4)",
            params![id.0, label.trim(), url, position],
        )?;
        Ok(db.last_insert_rowid())
    })
}

/// Remove a support link of a person.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::NotFound`] when the person has no such link.
pub fn remove_support_link(
    collection: &Collection,
    id: PersonId,
    link_id: i64,
) -> Result<(), CollectionError> {
    change_and_clear_undo(collection, id, |db| {
        let changed = db.execute(
            "DELETE FROM person_support_links WHERE id = ?1 AND person_id = ?2",
            params![link_id, id.0],
        )?;
        check_removed(changed, "support link", link_id)
    })
}

/// Make a person a member of a publisher feed. A member in the feed
/// already changes nothing.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::Invalid`] for a feed that is not a publisher
/// feed, and [`CollectionErrorKind::NotFound`] for an unknown feed.
pub fn add_member(
    collection: &Collection,
    id: PersonId,
    feed_id: FeedId,
) -> Result<(), CollectionError> {
    change_and_clear_undo(collection, id, |db| insert_member(db, id, feed_id))
}

fn insert_member(db: &Connection, id: PersonId, feed_id: FeedId) -> Result<(), CollectionError> {
    check_person(db, id)?;
    let medium: Option<Option<String>> = db
        .query_row("SELECT medium FROM feeds WHERE id = ?1", [feed_id.0], |r| {
            r.get(0)
        })
        .optional()?;
    match medium {
        None => Err(CollectionError::with_kind(
            CollectionErrorKind::NotFound,
            format!("feed {} does not exist", feed_id.0),
        )),
        Some(medium) if medium.as_deref() != Some("publisher") => Err(CollectionError::invalid(
            text::message("error-members-publisher", &[]),
        )),
        Some(_) => {
            db.execute(
                "INSERT OR IGNORE INTO person_members (person_id, feed_id) VALUES (?1, ?2)",
                params![id.0, feed_id.0],
            )?;
            Ok(())
        }
    }
}

/// Remove a person from a publisher feed.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::NotFound`] when the person is not a member.
pub fn remove_member(
    collection: &Collection,
    id: PersonId,
    feed_id: FeedId,
) -> Result<(), CollectionError> {
    change_and_clear_undo(collection, id, |db| {
        let changed = db.execute(
            "DELETE FROM person_members WHERE person_id = ?1 AND feed_id = ?2",
            params![id.0, feed_id.0],
        )?;
        check_removed(changed, "membership of feed", feed_id.0)
    })
}

/// Set the default address of a person, or remove it with `None`. The key
/// must be a member of a wallet of the person.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::Invalid`] for a key that is in no wallet of
/// the person.
pub fn set_default_address(
    collection: &Collection,
    id: PersonId,
    key: Option<&RecipientKey>,
) -> Result<(), CollectionError> {
    change_and_clear_undo(collection, id, |db| {
        let lookups = lookup_map(collection)?;
        write_default_address(db, id, key, &lookups)
    })
}

fn write_default_address(
    db: &Connection,
    id: PersonId,
    key: Option<&RecipientKey>,
    lookups: &HashMap<String, Lookup>,
) -> Result<(), CollectionError> {
    let person = read_person(db, id)?;
    let (address, custom_key, custom_value) = match key {
        None => (None, "", ""),
        Some(key) => {
            if !is_member(&person, key, lookups) {
                return Err(CollectionError::invalid(text::message(
                    "error-default-address",
                    &[],
                )));
            }
            let (address, custom_key, custom_value) = key.parts();
            (Some(address), custom_key, custom_value)
        }
    };
    db.execute(
        "UPDATE people SET default_address = ?2, default_custom_key = ?3, default_custom_value = ?4
         WHERE id = ?1",
        params![id.0, address, custom_key, custom_value],
    )?;
    Ok(())
}

/// The pending changes of the page of a person (ADR 0116). `None` means
/// no change.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct PersonSave {
    /// New fields.
    pub fields: Option<PersonFields>,
    /// A new default address. `Some(None)` removes it.
    #[serde(deserialize_with = "double_option")]
    pub default_address: Option<Option<RecipientKey>>,
    /// The complete list of links to publisher feeds (ADR 0132 item 9). An
    /// empty list removes each link.
    pub members: Option<Vec<FeedId>>,
    /// The complete list of read-only links to pages on Music Index
    /// (ADR 0159 item 6). An empty list removes each link.
    pub pages: Option<Vec<PersonPage>>,
    /// The complete list of pictures (ADR 0196 item 12).
    pub pictures: Option<Vec<PersonValue>>,
    /// The complete list of websites (ADR 0196 item 12).
    pub websites: Option<Vec<PersonValue>>,
    /// Each wallet to link to the person (ADR 0117 item 7).
    pub wallets: Vec<WalletAdd>,
    /// Each Nostr key to link to the person (ADR 0117 item 7).
    pub keys: Vec<String>,
}

/// A wallet that the save links to a person (ADR 0117 item 7).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct WalletAdd {
    /// The wallet key.
    pub key: RecipientKey,
    /// The recipient type, such as `node` or `lnaddress`.
    pub recipient_type: String,
}

/// Read a present value, also `null`, as `Some`. A missing key stays `None`
/// through `#[serde(default)]`.
#[expect(
    clippy::option_option,
    reason = "ADR 0116: no change, remove and set are three different cases"
)]
fn double_option<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

/// Apply the pending changes of a person in one transaction (ADR 0116
/// item 5). A failure of one part changes nothing. The save writes no feed.
/// The wallets and the keys are linked with the evidence of the user, before
/// the default address (ADR 0117 item 7).
///
/// # Errors
///
/// Gives the error of the first part that fails: [`CollectionErrorKind::Invalid`]
/// for a name of only spaces, a default address that is in no wallet, a
/// feed that is not a publisher feed, or a wallet or key that is not valid,
/// [`CollectionErrorKind::Conflict`] for a wallet or a key of a different
/// person, and [`CollectionErrorKind::NotFound`] for an unknown person or
/// feed, and [`CollectionErrorKind::Invalid`] for an empty page GUID or the
/// GUID of a feed of the collection (ADR 0159 item 5). A picture or an
/// information address that is not a correct web address also gives
/// [`CollectionErrorKind::Invalid`], with [`CollectionError::address_refusal`]
/// (ADR 0245 item 9).
pub fn save_person(
    collection: &Collection,
    id: PersonId,
    save: &PersonSave,
) -> Result<(), CollectionError> {
    let lookups = lookup_map(collection)?;
    let tx = collection.db().unchecked_transaction()?;
    clear_merge_undo(&tx, id)?;
    check_person(&tx, id)?;
    apply_save(&tx, id, save, &lookups)?;
    tx.commit()?;
    Ok(())
}

/// Apply each part of `save` in the transaction of the caller.
fn apply_save(
    tx: &Connection,
    id: PersonId,
    save: &PersonSave,
    lookups: &HashMap<String, Lookup>,
) -> Result<(), CollectionError> {
    if let Some(fields) = &save.fields {
        update_fields(tx, id, fields)?;
    }
    if let Some(values) = &save.pictures {
        replace_person_values(tx, id, "picture", values)?;
    }
    if let Some(values) = &save.websites {
        replace_person_values(tx, id, "website", values)?;
    }
    if let Some(members) = &save.members {
        tx.execute("DELETE FROM person_members WHERE person_id = ?1", [id.0])?;
        for feed in members {
            insert_member(tx, id, *feed)?;
        }
    }
    if let Some(pages) = &save.pages {
        replace_pages(tx, id, pages)?;
    }
    for wallet in &save.wallets {
        insert_wallet(
            tx,
            id,
            &wallet.key,
            &wallet.recipient_type,
            LinkEvidence::User,
            lookups,
        )?;
    }
    for npub in &save.keys {
        insert_key(tx, id, npub)?;
    }
    if let Some(key) = &save.default_address {
        write_default_address(tx, id, key.as_ref(), lookups)?;
    }
    Ok(())
}

fn replace_person_values(
    db: &Connection,
    id: PersonId,
    kind: &str,
    values: &[PersonValue],
) -> Result<(), CollectionError> {
    let field = if kind == "picture" {
        "pictures"
    } else {
        "websites"
    };
    for value in values {
        check_address(field, &value.value)?;
        if value.source.is_some() && value.profile.is_some() {
            return Err(CollectionError::invalid(text::message(
                "error-value-two-sources",
                &[],
            )));
        }
    }
    db.execute(
        "DELETE FROM person_values WHERE person_id = ?1 AND kind = ?2",
        params![id.0, kind],
    )?;
    let mut unique = HashSet::new();
    for value in values {
        let value = value.value.trim();
        if value.is_empty() || !unique.insert(value.to_owned()) {
            continue;
        }
        let item = values.iter().find(|item| item.value.trim() == value);
        add_person_value(
            db,
            id,
            kind,
            value,
            value_source_for_kind(value, values),
            item.and_then(|item| item.profile.as_deref()),
        )?;
    }
    let column = if kind == "picture" { "img" } else { "href" };
    let current: String = db.query_row(
        &format!("SELECT {column} FROM people WHERE id = ?1"),
        [id.0],
        |row| row.get(0),
    )?;
    let contains: bool = db.query_row(
        "SELECT EXISTS (SELECT 1 FROM person_values WHERE person_id = ?1 AND kind = ?2 AND value = ?3)",
        params![id.0, kind, current], |row| row.get(0),
    )?;
    if !contains {
        let first = values
            .iter()
            .find(|v| !v.value.trim().is_empty())
            .map_or("", |v| v.value.trim());
        db.execute(
            &format!("UPDATE people SET {column} = ?2 WHERE id = ?1"),
            params![id.0, first],
        )?;
    }
    let default: String = db.query_row(
        &format!("SELECT {column} FROM people WHERE id = ?1"),
        [id.0],
        |row| row.get(0),
    )?;
    add_person_value(db, id, kind, &default, None, None)?;
    Ok(())
}

fn value_source_for_kind<'a>(value: &str, values: &'a [PersonValue]) -> Option<&'a ValueSource> {
    values
        .iter()
        .find(|item| item.value.trim() == value)?
        .source
        .as_ref()
}

/// Replace the read-only links of a person with `pages`. A GUID is trimmed.
/// The first title of a GUID stays.
fn replace_pages(
    db: &Connection,
    id: PersonId,
    pages: &[PersonPage],
) -> Result<(), CollectionError> {
    let mut clean: Vec<PersonPage> = Vec::new();
    for page in pages {
        let guid = page.feed_guid.trim();
        if guid.is_empty() {
            return Err(CollectionError::invalid(text::message(
                "error-page-guid",
                &[],
            )));
        }
        let in_collection: bool = db.query_row(
            "SELECT EXISTS (SELECT 1 FROM feeds WHERE lower(podcast_guid) = lower(?1))",
            [guid],
            |r| r.get(0),
        )?;
        if in_collection {
            return Err(CollectionError::invalid(text::message(
                "error-page-in-collection",
                &[("guid", Value::Text(guid))],
            )));
        }
        if !clean.iter().any(|p| p.feed_guid == guid) {
            clean.push(PersonPage {
                feed_guid: guid.to_owned(),
                title: page.title.trim().to_owned(),
            });
        }
    }
    // A page that stays keeps the time of its link (ADR 0159 item 12).
    let linked: HashMap<String, i64> = db
        .prepare("SELECT feed_guid, created_at FROM person_pages WHERE person_id = ?1")?
        .query_map([id.0], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<_, _>>()?;
    db.execute("DELETE FROM person_pages WHERE person_id = ?1", [id.0])?;
    for page in &clean {
        let at = linked.get(&page.feed_guid).copied().unwrap_or_else(now);
        db.execute(
            "INSERT INTO person_pages (person_id, feed_guid, title, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![id.0, page.feed_guid, page.title, at],
        )?;
    }
    Ok(())
}

/// The default address of a person: the stored default when a wallet of the
/// person still has it, else the key of the first wallet by `position`
/// (ADR 0203 item 10).
#[must_use]
pub fn default_address<S: BuildHasher>(
    person: &Person,
    lookups: &HashMap<String, Lookup, S>,
) -> Option<RecipientKey> {
    person
        .default_address
        .clone()
        .filter(|key| is_member(person, key, lookups))
        .or_else(|| person.wallets.first().map(|w| w.key.clone()))
}

/// Save a recipient as a person (ADR 0207 item 5, ADR 0203). When a person
/// has the wallet of the recipient, nothing changes and the result is that
/// person. Else the core makes a person with the name of the recipient, or
/// its address, and one wallet.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::Invalid`] when the recipient has no address.
pub fn save_recipient(
    collection: &Collection,
    recipient: &Recipient,
) -> Result<PersonId, CollectionError> {
    // The same rule as `Feed::recipients`: an address of only spaces is no
    // address.
    let Some(address) = recipient
        .address
        .as_deref()
        .filter(|a| !a.trim().is_empty())
    else {
        return Err(CollectionError::invalid(text::message(
            "error-saved-recipient-address",
            &[],
        )));
    };
    let key = RecipientKey {
        address: address.to_owned(),
        custom_key: recipient.custom_key.clone().filter(|t| !t.is_empty()),
        custom_value: recipient.custom_value.clone().filter(|t| !t.is_empty()),
    };
    let lookups = lookup_map(collection)?;
    let tx = collection.db().unchecked_transaction()?;
    if let Some(owner) = owner_of_wallet(&tx, &key, &lookups)? {
        return Ok(owner);
    }
    let name = recipient
        .name
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .unwrap_or(address);
    let id = insert_person(
        &tx,
        &PersonFields {
            name: name.to_owned(),
            ..PersonFields::default()
        },
    )?;
    insert_wallet(
        &tx,
        id,
        &key,
        recipient.recipient_type.as_deref().unwrap_or(""),
        LinkEvidence::User,
        &lookups,
    )?;
    tx.commit()?;
    Ok(id)
}

/// How a recipient joined a suggestion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum JoinedBy {
    /// The normal name of the recipient is the normal name of the group.
    Name,
    /// The wallet key of the recipient is the wallet key of a recipient
    /// that joined by name.
    Wallet,
}

/// The reason to join an item to a suggestion (ADR 0203 item 18).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Evidence {
    /// The identity of the suggestion is an `npub`.
    SameNpub,
    /// A recipient joined by name.
    SameName,
    /// A recipient joined by wallet.
    SameWallet,
}

/// A distinct credit `(name, href, npub)` of a suggestion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SuggestedCredit {
    /// The trimmed name.
    pub name: String,
    /// The value from `normal_name`. The UI compares it with the credit
    /// names (ADR 0279 item 3).
    pub normal: String,
    /// The trimmed `href`, or empty text.
    pub href: String,
    /// The trimmed web address, or empty text (ADR 0281 item 8).
    pub website: String,
    /// The trimmed `npub`, or empty text.
    pub npub: String,
    /// The first `img` that is not empty, or empty text.
    pub img: String,
    /// The distinct raw roles that are not empty, A to Z, each with its group.
    pub roles: Vec<CreditRole>,
    /// The feeds that have the credit, by ID.
    pub feeds: Vec<FeedId>,
    /// False when the normal name is not the normal name of the suggestion.
    pub same_name: bool,
    /// For each feed, the places of each role of the credit (ADR 0203 item 54,
    /// ADR 0203 item 54).
    pub feed_places: Vec<FeedRoles>,
}

/// A distinct recipient key of a suggestion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SuggestedRecipient {
    /// The key of the recipient.
    pub key: RecipientKey,
    /// The name from the most recent read, or empty text.
    pub name: String,
    /// The recipient type from the most recent read, or empty text.
    pub recipient_type: String,
    /// The feeds that have the recipient, by ID.
    pub feeds: Vec<FeedId>,
    /// False when the normal name is not the normal name of the suggestion.
    pub same_name: bool,
    /// How the recipient joined.
    pub joined_by: JoinedBy,
}

/// The items of the feeds that can be one person (ADR 0203 items 13 to 18).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Suggestion {
    /// [`Identity::key`] of the group.
    pub identity: String,
    /// The most frequent name of the credits.
    pub name: String,
    /// The credits, A to Z.
    pub credits: Vec<SuggestedCredit>,
    /// The recipients, A to Z by key.
    pub recipients: Vec<SuggestedRecipient>,
    /// The number of distinct feeds of the credits.
    pub credit_feeds: usize,
    /// The number of distinct feeds of the recipients.
    pub payee_feeds: usize,
    /// `SameNpub`, `SameName` and `SameWallet`, in this sequence.
    pub evidence: Vec<Evidence>,
    /// The key of each item, for [`dismiss`].
    pub item_keys: Vec<String>,
    /// The person whose normal name, or one of whose credit names, has the
    /// normal name of the suggestion (ADR 0203 item 39). With two matches,
    /// the person with the lowest ID.
    pub person_id: Option<PersonId>,
}

/// The items that the user selects to make a person (ADR 0203 item 19).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct MakePerson {
    /// The name of the person.
    pub name: String,
    /// The selected credits: name, `href` and `npub`.
    pub credits: Vec<(String, String, String)>,
    /// The selected websites of the credits (ADR 0281 item 10).
    pub websites: Vec<String>,
    /// The selected recipients, each with its recipient type.
    pub recipients: Vec<(RecipientKey, String)>,
    /// The selected Nostr keys, more than the keys of the credits.
    pub keys: Vec<String>,
    /// The publisher feed of which the person is a member.
    pub member_of: Option<FeedId>,
}

const SEP: char = '\u{1f}';

fn credit_item_key(name: &str, href: &str, npub: &str) -> String {
    format!("credit:{name}{SEP}{href}{SEP}{npub}")
}

fn recipient_item_key(key: &RecipientKey) -> String {
    let (address, custom_key, custom_value) = key.parts();
    format!("recipient:{address}{SEP}{custom_key}{SEP}{custom_value}")
}

fn strings(db: &Connection, sql: &str) -> Result<Vec<String>, CollectionError> {
    let mut statement = db.prepare(sql)?;
    Ok(statement
        .query_map([], |r| r.get(0))?
        .collect::<Result<_, _>>()?)
}

fn feed_ids(feeds: &BTreeSet<i64>) -> Vec<FeedId> {
    feeds.iter().copied().map(FeedId).collect()
}

/// The selected websites that are web addresses, trimmed, each one time, in
/// their sequence (ADR 0281 item 10).
fn selected_websites(websites: &[String]) -> Vec<String> {
    let mut selected: Vec<String> = Vec::new();
    for website in websites {
        let website = website.trim();
        if is_web_address(website) && !selected.iter().any(|value| value == website) {
            selected.push(website.to_owned());
        }
    }
    selected
}

/// The source of a website from a credit: the first feed of the first
/// selected credit with that website, with a GUID, a title and a feed
/// address (ADR 0281 item 12).
fn website_source(
    collection: &Collection,
    rows: &[CreditRow],
    credits: &[(String, String, String)],
    website: &str,
) -> Result<Option<ValueSource>, CollectionError> {
    for (name, href, npub) in credits {
        if href.trim() != website {
            continue;
        }
        let selected = (name.trim(), href.trim(), npub.trim());
        for row in rows
            .iter()
            .filter(|r| (r.name.as_str(), r.href.as_str(), r.npub.as_str()) == selected)
        {
            let feed = collection.feed(row.feed_id)?;
            if let (Some(feed_guid), Some(title), Some(feed_url)) =
                (feed.podcast_guid, feed.title, feed.public_url)
                && let Some(host) = feed_host(&feed_url)
            {
                return Ok(Some(ValueSource {
                    feed_guid,
                    title,
                    host,
                }));
            }
        }
    }
    Ok(None)
}

fn credit_picture_source(
    collection: &Collection,
    rows: &[CreditRow],
    credits: &[(String, String, String)],
    picture: &str,
) -> Result<Option<ValueSource>, CollectionError> {
    if picture.is_empty() {
        return Ok(None);
    }
    for (name, href, npub) in credits {
        let selected = (name.trim(), href.trim(), npub.trim());
        for row in rows
            .iter()
            .filter(|row| (row.name.as_str(), row.href.as_str(), row.npub.as_str()) == selected)
            .filter(|row| row.img.trim() == picture)
        {
            let feed = collection.feed(row.feed_id)?;
            if let (Some(feed_guid), Some(title), Some(feed_url)) =
                (feed.podcast_guid, feed.title, feed.public_url)
                && let Some(host) = feed_host(&feed_url)
            {
                return Ok(Some(ValueSource {
                    feed_guid,
                    title,
                    host,
                }));
            }
        }
    }
    Ok(None)
}

/// The default website of ADR 0281 item 11: the selected website with the
/// most selected credits. With the same count, the first one.
fn selected_website_default<'a>(
    websites: &'a [String],
    credits: &[(String, String, String)],
) -> Option<&'a str> {
    let mut best: Option<(&str, usize)> = None;
    for website in websites {
        let count = credits
            .iter()
            .filter(|(_, href, _)| href.trim() == website)
            .count();
        if best.is_none_or(|(_, best_count)| count > best_count) {
            best = Some((website, count));
        }
    }
    best.map(|(website, _)| website)
}

#[derive(Default)]
struct CreditAgg {
    img: String,
    roles: BTreeSet<CreditRole>,
    feeds: BTreeSet<i64>,
    /// The places of each role, by feed.
    places: BTreeMap<i64, BTreeMap<CreditRole, Vec<CreditPlace>>>,
}

impl CreditAgg {
    /// Add the role, the places and the feed of one credit row.
    fn add(&mut self, row: CreditRow) {
        self.feeds.insert(row.feed_id.0);
        if row.role.is_empty() {
            return;
        }
        let role = CreditRole::of(&row);
        self.roles.insert(role.clone());
        let list = self
            .places
            .entry(row.feed_id.0)
            .or_default()
            .entry(role)
            .or_default();
        for place in row.places {
            if !list.contains(&place) {
                list.push(place);
            }
        }
    }
}

struct Group {
    /// The identity key of the suggestion (ADR 0203 item 17).
    key: String,
    /// The distinct `npub` values of the credits, trimmed and in lowercase.
    npubs: BTreeSet<String>,
    credits: BTreeMap<(String, String, String), CreditAgg>,
    /// The feeds of each name, for the most frequent name.
    names: BTreeMap<String, BTreeSet<i64>>,
}

impl Group {
    fn new(key: String) -> Self {
        Self {
            key,
            npubs: BTreeSet::new(),
            credits: BTreeMap::new(),
            names: BTreeMap::new(),
        }
    }

    fn add(&mut self, row: CreditRow) {
        let npub = row.npub.trim().to_lowercase();
        if !npub.is_empty() {
            self.npubs.insert(npub);
        }
        // A credit with only an `npub` gives no name to its group.
        if !row.name.trim().is_empty() {
            self.names
                .entry(row.name.trim().to_owned())
                .or_default()
                .insert(row.feed_id.0);
        }
        let credit = self
            .credits
            .entry((row.name.clone(), row.href.clone(), row.npub.clone()))
            .or_default();
        if credit.img.is_empty() {
            credit.img.clone_from(&row.img);
        }
        // The roles, the feeds and the places of each role (ADR 0203 item 43).
        credit.add(row);
    }
}

struct RecipientAgg {
    key: RecipientKey,
    name: String,
    recipient_type: String,
    seen_at: i64,
    feeds: BTreeSet<i64>,
    wallet: (String, String, String),
}

fn recipient_aggs<S: BuildHasher>(
    db: &Connection,
    lookups: &HashMap<String, Lookup, S>,
) -> Result<Vec<RecipientAgg>, CollectionError> {
    let mut statement = db.prepare(
        "SELECT feed_id, address, custom_key, custom_value, name, recipient_type, seen_at
         FROM feed_recipients ORDER BY address, custom_key, custom_value, feed_id",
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
    let mut found: BTreeMap<(String, String, String), RecipientAgg> = BTreeMap::new();
    for row in rows {
        let (feed_id, address, custom_key, custom_value, name, recipient_type, seen_at) = row?;
        let id = (address.clone(), custom_key.clone(), custom_value.clone());
        let agg = found.entry(id).or_insert_with(|| {
            let key = RecipientKey {
                address,
                custom_key: Some(custom_key).filter(|t| !t.is_empty()),
                custom_value: Some(custom_value).filter(|t| !t.is_empty()),
            };
            RecipientAgg {
                wallet: parts(&keysend::wallet_key(&key, lookups)),
                key,
                name: String::new(),
                recipient_type: String::new(),
                seen_at: i64::MIN,
                feeds: BTreeSet::new(),
            }
        });
        agg.feeds.insert(feed_id);
        if seen_at >= agg.seen_at {
            agg.seen_at = seen_at;
            name.unwrap_or_default().trim().clone_into(&mut agg.name);
            recipient_type
                .unwrap_or_default()
                .trim()
                .clone_into(&mut agg.recipient_type);
        }
    }
    Ok(found.into_values().collect())
}

fn owned_wallets<S: BuildHasher>(
    db: &Connection,
    lookups: &HashMap<String, Lookup, S>,
) -> Result<HashSet<(String, String, String)>, CollectionError> {
    let mut statement =
        db.prepare("SELECT address, custom_key, custom_value FROM person_wallets")?;
    let rows = statement.query_map([], |r| {
        let custom_key: String = r.get(1)?;
        let custom_value: String = r.get(2)?;
        Ok(RecipientKey {
            address: r.get(0)?,
            custom_key: Some(custom_key).filter(|t| !t.is_empty()),
            custom_value: Some(custom_value).filter(|t| !t.is_empty()),
        })
    })?;
    let mut set = HashSet::new();
    for row in rows {
        set.insert(parts(&keysend::wallet_key(&row?, lookups)));
    }
    Ok(set)
}

fn dismissals(db: &Connection) -> Result<HashMap<String, HashSet<String>>, CollectionError> {
    let mut statement = db.prepare("SELECT identity, items FROM person_dismissals")?;
    let rows = statement.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    let mut map = HashMap::new();
    for row in rows {
        let (identity, items) = row?;
        // A row that is not a list of texts dismisses nothing.
        let items: Vec<String> = serde_json::from_str(&items).unwrap_or_default();
        map.insert(identity, items.into_iter().collect());
    }
    Ok(map)
}

/// Group the credits as ADR 0203 items 13 to 15 say. Two or more `npub` values
/// with one normal name make one group for each `npub`, and one group for the
/// credits of that name with no `npub`.
fn credit_groups(
    collection: &Collection,
    known_identities: &HashSet<String>,
    known_keys: &HashSet<String>,
) -> Result<Vec<Group>, CollectionError> {
    let mut by_name: BTreeMap<String, Vec<CreditRow>> = BTreeMap::new();
    let mut unnamed: Vec<CreditRow> = Vec::new();
    for row in collection.people_credits()? {
        let Some(identity) = Identity::of(&row.name, &row.npub) else {
            continue;
        };
        if known_identities.contains(&identity.key())
            || matches!(&identity, Identity::Npub(npub) if known_keys.contains(npub))
        {
            continue;
        }
        let name = normal_name(&row.name);
        if name.is_empty() {
            unnamed.push(row);
        } else {
            by_name.entry(name).or_default().push(row);
        }
    }

    let mut groups: Vec<Group> = Vec::new();
    for (name, rows) in by_name {
        let npubs: BTreeSet<String> = rows
            .iter()
            .map(|r| r.npub.trim().to_lowercase())
            .filter(|n| !n.is_empty())
            .collect();
        let mut split: BTreeMap<String, Group> = BTreeMap::new();
        for row in rows {
            let npub = row.npub.trim().to_lowercase();
            let key = if npubs.len() >= 2 && !npub.is_empty() {
                format!("npub:{npub}")
            } else {
                format!("name:{name}")
            };
            split
                .entry(key.clone())
                .or_insert_with(|| Group::new(key))
                .add(row);
        }
        groups.extend(split.into_values());
    }
    // A credit with an `npub` and no name joins the group of that `npub`.
    // Else its `npub` makes a group.
    for row in unnamed {
        let npub = row.npub.trim().to_lowercase();
        if let Some(group) = groups.iter_mut().find(|g| g.npubs.contains(&npub)) {
            group.add(row);
        } else {
            let mut group = Group::new(format!("npub:{npub}"));
            group.add(row);
            groups.push(group);
        }
    }
    Ok(groups)
}

/// The recipients that join a group: first by name, then by the wallet key
/// of a recipient that joined by name.
fn join_recipients(recipients: &[RecipientAgg], group_name: &str) -> Vec<SuggestedRecipient> {
    // A group with no name gets no recipient by name, so also none by wallet.
    let by_name: Vec<bool> = recipients
        .iter()
        .map(|r| !group_name.is_empty() && normal_name(&r.name) == group_name)
        .collect();
    let name_wallets: HashSet<&(String, String, String)> = recipients
        .iter()
        .zip(&by_name)
        .filter(|(_, joined)| **joined)
        .map(|(r, _)| &r.wallet)
        .collect();
    let mut joined = Vec::new();
    for (agg, by_name) in recipients.iter().zip(&by_name) {
        let joined_by = if *by_name {
            JoinedBy::Name
        } else if name_wallets.contains(&agg.wallet) {
            JoinedBy::Wallet
        } else {
            continue;
        };
        joined.push(SuggestedRecipient {
            key: agg.key.clone(),
            name: agg.name.clone(),
            recipient_type: agg.recipient_type.clone(),
            feeds: feed_ids(&agg.feeds),
            same_name: normal_name(&agg.name) == group_name,
            joined_by,
        });
    }
    joined
}

/// The name of each group, its normal name, and whether a payee can join it
/// (ADR 0203 item 16). A payee joins the group with no `npub` when a name has
/// more than one group, else it joins each group of the name.
fn plan_groups(groups: &[Group]) -> Vec<(Option<String>, String, bool)> {
    let names: Vec<(Option<String>, String)> = groups
        .iter()
        .map(|group| {
            // The most frequent name. With a tie, the first name A to Z.
            let name = group
                .names
                .iter()
                .max_by(|a, b| a.1.len().cmp(&b.1.len()).then_with(|| b.0.cmp(a.0)))
                .map(|(name, _)| name.clone());
            let group_name = name.as_deref().map(normal_name).unwrap_or_default();
            (name, group_name)
        })
        .collect();
    groups
        .iter()
        .enumerate()
        .zip(&names)
        .map(|((i, group), (name, group_name))| {
            let same: Vec<usize> = (0..groups.len())
                .filter(|j| names[*j].1 == names[i].1)
                .collect();
            let pays = same.len() == 1
                || !same.iter().any(|j| groups[*j].npubs.is_empty())
                || group.npubs.is_empty();
            (name.clone(), group_name.clone(), pays)
        })
        .collect()
}

/// The feeds that use a person (ADR 0203 item 49).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PersonUses {
    /// Each feed whose recipients have a member of a wallet of the person.
    pub pays: Vec<FeedId>,
    /// Each feed whose credits have a credit name or a Nostr key of the
    /// person.
    pub credited: Vec<FeedId>,
    /// The places of the person in each feed of `pays` and `credited`, by
    /// feed ID (ADR 0203 item 64).
    pub places: Vec<FeedPlaces>,
}

/// The places of a person in one feed (ADR 0203 item 64).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FeedPlaces {
    /// The feed.
    pub feed_id: FeedId,
    /// Each address of the person in the value blocks of the feed, each one
    /// time. The keys are the keys that the feed has.
    pub pays: Vec<RecipientKey>,
    /// Each role of a credit of the person in the feed, with its group, each
    /// one time, A to Z. A credit with no role gives an empty role.
    pub roles: Vec<CreditRole>,
    /// The places of each address of `pays`, in the same sequence (ADR 0143).
    /// Each entry has the fields of the place and `percent`, the split of
    /// that address in that place (ADR 0203 item 62).
    pub pay_places: Vec<Vec<RecipientPlace>>,
    /// Each place of the credits of `roles` (ADR 0143).
    pub role_places: Vec<CreditPlace>,
    /// The places of `pay_places` and `role_places` in one list, each place
    /// one time. The channel is first, then the items by number (ADR 0203
    /// item 3).
    pub places: Vec<PersonPlace>,
}

/// One place of a person in a feed, with the split and the roles of the
/// person in that place (ADR 0203 items 61 and 62).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PersonPlace {
    /// The place. Its fields (`kind`, `guid`, `title` and `number`) are next
    /// to the other fields in JSON.
    #[serde(flatten)]
    pub place: CreditPlace,
    /// True when an address of the person is in a value block of the place.
    pub pays: bool,
    /// The sum of the splits of the addresses of the person in the place, in
    /// percent. `None` when no address has a split that is a number.
    pub percent: Option<f64>,
    /// The roles of the credits of the person in the place, A to Z, each with
    /// its group. A credit with no role gives no entry.
    pub roles: Vec<CreditRole>,
    /// The credits of the person in this place that have no Nostr key.
    pub no_key: usize,
}

impl FeedPlaces {
    fn new(feed_id: FeedId) -> Self {
        Self {
            feed_id,
            pays: Vec::new(),
            roles: Vec::new(),
            pay_places: Vec::new(),
            role_places: Vec::new(),
            places: Vec::new(),
        }
    }

    /// Make `places` from `pay_places` and the credits of the person. Each
    /// pair in `credits` is a place and the role of a credit there.
    fn merge_places(&mut self, credits: &[(CreditPlace, CreditRole, bool)]) {
        let mut merged: Vec<PersonPlace> = Vec::new();
        let mut find = |place: &CreditPlace| -> usize {
            merged
                .iter()
                .position(|p| &p.place == place)
                .unwrap_or_else(|| {
                    merged.push(PersonPlace {
                        place: place.clone(),
                        pays: false,
                        percent: None,
                        roles: Vec::new(),
                        no_key: 0,
                    });
                    merged.len() - 1
                })
        };
        let mut pay_updates = Vec::new();
        for place in self.pay_places.iter().flatten() {
            pay_updates.push((find(&place.place), place.percent));
        }
        let mut role_updates = Vec::new();
        for (place, role, _) in credits {
            role_updates.push((find(place), role.clone()));
        }
        for (index, percent) in pay_updates {
            let entry = &mut merged[index];
            entry.pays = true;
            entry.percent = match (entry.percent, percent) {
                (Some(a), Some(b)) => Some(a + b),
                (a, b) => a.or(b),
            };
        }
        for (index, role) in role_updates {
            let entry = &mut merged[index];
            if !role.role.is_empty() && !entry.roles.contains(&role) {
                entry.roles.push(role);
            }
        }
        for entry in &mut merged {
            entry.roles.sort();
        }
        merged.sort_by_key(|p| match &p.place {
            CreditPlace::Channel => (0, 0, String::new()),
            CreditPlace::Item { number, guid, .. } => (1, number.unwrap_or(u32::MAX), guid.clone()),
        });
        self.places = merged;
    }
}

/// The feeds that pay a wallet of `person` and the feeds that credit the
/// person. This function reads the index of the collection and makes no
/// request.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn uses<S: BuildHasher>(
    collection: &Collection,
    person: &Person,
    lookups: &HashMap<String, Lookup, S>,
) -> Result<PersonUses, CollectionError> {
    let wallets: HashSet<(String, String, String)> = person
        .wallets
        .iter()
        .map(|w| parts(&keysend::wallet_key(&w.key, lookups)))
        .collect();
    let mut pays = BTreeSet::new();
    let mut places: BTreeMap<i64, FeedPlaces> = BTreeMap::new();
    if !wallets.is_empty() {
        let mut statement = collection.db().prepare(
            "SELECT feed_id, address, custom_key, custom_value, places FROM feed_recipients
             ORDER BY feed_id, address, custom_key, custom_value",
        )?;
        let rows = statement.query_map([], |r| {
            let custom_key: String = r.get(2)?;
            let custom_value: String = r.get(3)?;
            Ok((
                r.get::<_, i64>(0)?,
                RecipientKey {
                    address: r.get(1)?,
                    custom_key: Some(custom_key).filter(|t| !t.is_empty()),
                    custom_value: Some(custom_value).filter(|t| !t.is_empty()),
                },
                r.get::<_, String>(4)?,
            ))
        })?;
        for row in rows {
            let (feed, key, found) = row?;
            if wallets.contains(&parts(&keysend::wallet_key(&key, lookups))) {
                pays.insert(feed);
                let place = places
                    .entry(feed)
                    .or_insert_with(|| FeedPlaces::new(FeedId(feed)));
                if !place.pays.contains(&key) {
                    place.pays.push(key);
                    // A row with places that are not correct gives no places.
                    place
                        .pay_places
                        .push(serde_json::from_str(&found).unwrap_or_default());
                }
            }
        }
    }

    let npubs: HashSet<&str> = person.keys.iter().map(|k| k.npub.as_str()).collect();
    let person_names = person_normal_names(person);
    let mut credited = BTreeSet::new();
    let mut credit_places: BTreeMap<i64, Vec<(CreditPlace, CreditRole, bool)>> = BTreeMap::new();
    for row in collection.people_credits()? {
        let named = person_names.contains(&normal_name(&row.name));
        let keyed = !row.npub.is_empty() && npubs.contains(row.npub.to_lowercase().as_str());
        if named || keyed {
            credited.insert(row.feed_id.0);
            let place = places
                .entry(row.feed_id.0)
                .or_insert_with(|| FeedPlaces::new(row.feed_id));
            let role = CreditRole::of(&row);
            place.roles.push(role.clone());
            for found in row.places {
                credit_places.entry(row.feed_id.0).or_default().push((
                    found.clone(),
                    role.clone(),
                    row.npub.is_empty(),
                ));
                if !place.role_places.contains(&found) {
                    place.role_places.push(found);
                }
            }
        }
    }
    for (feed, place) in &mut places {
        place.roles.sort();
        place.roles.dedup();
        let credits = credit_places.remove(feed).unwrap_or_default();
        place.merge_places(&credits);
        for (found, _, no_key) in credits {
            if no_key
                && let Some(entry) = place.places.iter_mut().find(|entry| entry.place == found)
            {
                entry.no_key += 1;
            }
        }
    }
    Ok(PersonUses {
        pays: feed_ids(&pays),
        credited: feed_ids(&credited),
        places: places.into_values().collect(),
    })
}

/// The state of a feed in the check of a person (ADR 0203 item 64).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckState {
    /// The feed has at least one finding that is not neutral.
    NeedsCorrection,
    /// The feed has only the neutral finding `not_default`.
    NotDefault,
    /// The feed agrees with the person.
    Correct,
}

/// One difference between a feed and a person (ADR 0203 item 64).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Finding {
    /// A credit of the person has no key, or a key that the person does not
    /// have.
    CreditKey {
        /// The role of the credit, or empty text.
        role: String,
        /// The group of the credit, or empty text.
        group: String,
        /// The `npub` of the credit, or empty text.
        npub: String,
        /// The places of the credit (ADR 0203 item 68).
        places: Vec<CreditPlace>,
    },
    /// A credit of the person has a picture or an information address that
    /// differs from the value of the person.
    CreditDetails {
        /// The role of the credit, or empty text.
        role: String,
        /// The group of the credit, or empty text.
        group: String,
        /// True when the picture differs.
        img: bool,
        /// True when the information address differs.
        href: bool,
        /// The picture of the feed, or empty text (ADR 0203 item 6).
        feed_img: String,
        /// The information address of the feed, or empty text.
        feed_href: String,
        /// The picture of the person, or empty text.
        person_img: String,
        /// The information address of the person, or empty text.
        person_href: String,
        /// The places of the credit (ADR 0203 item 68).
        places: Vec<CreditPlace>,
    },
    /// A credit of the person has no role.
    CreditRole {
        /// The places of the credit (ADR 0203 item 70).
        places: Vec<CreditPlace>,
    },
    /// A recipient of a wallet of the person does not use the default
    /// address. This finding is neutral.
    NotDefault {
        /// The key of the recipient.
        key: RecipientKey,
    },
    /// A recipient has the name of the person, but not a wallet of the
    /// person.
    OtherWallet {
        /// The key of the recipient.
        key: RecipientKey,
    },
}

/// The check of one feed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FeedCheck {
    /// The feed.
    pub feed_id: FeedId,
    /// The state, from `findings`.
    pub state: CheckState,
    /// The differences. A `correct` feed has none.
    pub findings: Vec<Finding>,
}

/// The check of the feeds of a person, by feed ID.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PersonCheck {
    /// Each feed that pays a wallet of the person, credits the person or has
    /// a finding.
    pub feeds: Vec<FeedCheck>,
}

impl PersonCheck {
    /// The number of feeds with the state `needs_correction`.
    #[must_use]
    pub fn needs_correction(&self) -> usize {
        self.feeds
            .iter()
            .filter(|f| f.state == CheckState::NeedsCorrection)
            .count()
    }
}

/// The state of a feed from its findings.
fn check_state(findings: &[Finding]) -> CheckState {
    if findings
        .iter()
        .any(|f| !matches!(f, Finding::NotDefault { .. }))
    {
        CheckState::NeedsCorrection
    } else if findings.is_empty() {
        CheckState::Correct
    } else {
        CheckState::NotDefault
    }
}

/// The credits of a person (ADR 0203 item 65). A credit of the person has a
/// credit name or a key of the person, or the normal name of the person or
/// of a credit name.
fn person_credits(
    collection: &Collection,
    person: &Person,
) -> Result<Vec<CreditRow>, CollectionError> {
    let credits = CorrectMatch::for_person(person);
    Ok(collection
        .people_credits()?
        .into_iter()
        .filter(|row| credits.matches_credit(&row.name, &row.npub))
        .collect())
}

/// The normal names of a person and of the credit names of the person.
pub(crate) fn person_normal_names(person: &Person) -> HashSet<String> {
    std::iter::once(person.name.as_str())
        .chain(person.credit_names.iter().map(|c| c.name.as_str()))
        .map(normal_name)
        .filter(|n| !n.is_empty())
        .collect()
}

/// A person with a membership of a publisher feed, or with a credit in its
/// channel (ADR 0118 item 9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FeedMember {
    /// The ID of the person.
    pub person_id: PersonId,
    /// The name of the person.
    pub name: String,
    /// The picture address of the person, or empty text.
    pub img: String,
    /// The usual role of the person, as raw text.
    pub usual_role: String,
    /// The usual group for the usual role, as raw text.
    pub usual_group: String,
    /// True when the person is a member of the feed in Studio.
    pub member: bool,
    /// True when the channel of the feed has a credit of the person.
    pub in_credits: bool,
}

/// The members of a publisher feed, by name (ADR 0118 item 9). A feed that
/// is not a publisher feed has no member.
///
/// `feed_credits` has no column for the place of a credit. Each indexed
/// credit of a publisher feed therefore counts as a channel credit.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::NotFound`] for a feed that does not exist.
pub fn feed_members(
    collection: &Collection,
    feed_id: FeedId,
) -> Result<Vec<FeedMember>, CollectionError> {
    if collection.feed(feed_id)?.medium.as_deref() != Some("publisher") {
        return Ok(Vec::new());
    }
    let mut list = Vec::new();
    for person in people(collection)? {
        let member = person.members.contains(&feed_id);
        let in_credits = person_credits(collection, &person)?
            .iter()
            .any(|row| row.feed_id == feed_id);
        if member || in_credits {
            list.push(FeedMember {
                person_id: person.id,
                name: person.name,
                img: person.img,
                usual_role: person.usual_role,
                usual_group: person.usual_group,
                member,
                in_credits,
            });
        }
    }
    Ok(list)
}

/// Where a credit name of a person is in the feeds (ADR 0276 item 11).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CreditNameUse {
    /// The ID of the credit name.
    pub id: i64,
    /// The number of feeds with a credit of this identity.
    pub feeds: usize,
    /// The number of matching credit places.
    pub credits: usize,
    /// The title when the credit occurs in one feed.
    pub title: Option<String>,
    /// Each role of those credits with its group, in sequence, with no empty
    /// role.
    pub roles: Vec<CreditRole>,
}

/// A role of a credit and its group. The group selects the shown name of a
/// role that more than one group of the role list has (musicindex ADR 0162
/// R-LANG-10 item 5).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct CreditRole {
    /// The role.
    pub role: String,
    /// The group of the role, or empty text.
    pub group: String,
}

impl CreditRole {
    /// The trimmed role and group of a credit, as the feed gives them.
    fn of(row: &CreditRow) -> Self {
        Self {
            role: row.role.trim().to_owned(),
            group: row.group.trim().to_owned(),
        }
    }
}

/// The role-list pairs of credits of `person`, in role-list order.
///
/// The function reads the credit index. It gives each pair once and ignores
/// roles that are not in the role list.
///
/// # Errors
///
/// Gives a [`CollectionError`] when the collection cannot be read.
pub fn credit_roles(
    collection: &Collection,
    person: &Person,
) -> Result<Vec<CreditRole>, CollectionError> {
    // Each pair that a credit of the person has. A credit with a role and no
    // group gives each group of the list that holds the role.
    let mut found: HashSet<(&'static str, String)> = HashSet::new();
    for row in person_credits(collection, person)? {
        let role = normal_name(&row.role);
        if row.group.trim().is_empty() {
            for group in crate::roles::groups_of(&row.role) {
                found.insert((group.name, role.clone()));
            }
        } else if let Some(group) = crate::roles::find_group(&row.group) {
            found.insert((group.name, role));
        }
    }
    Ok(crate::roles::groups()
        .iter()
        .flat_map(|group| {
            let found = &found;
            group.roles.iter().filter_map(move |role| {
                found
                    .contains(&(group.name, normal_name(role.name)))
                    .then_some(CreditRole {
                        role: role.name.to_owned(),
                        group: group.name.to_owned(),
                    })
            })
        })
        .collect())
}

/// The text that is equal for each form of one group, for example
/// `video-post-production` and `Video Post-Production`.
fn group_key(group: &str) -> String {
    normal_name(crate::roles::find_group(group).map_or(group, |known| known.name))
}

/// The key that occurs most, with the first of its texts A to Z. With a tie, a
/// key that is not empty comes first, then A to Z.
fn most_frequent<'a>(texts: impl Iterator<Item = (String, &'a str)>) -> Option<(String, &'a str)> {
    let mut found: BTreeMap<String, (usize, &str)> = BTreeMap::new();
    for (key, text) in texts {
        let entry = found.entry(key).or_insert((0, text));
        *entry = (entry.0 + 1, entry.1.min(text));
    }
    found
        .into_iter()
        .max_by_key(|(key, (count, _))| (*count, !key.is_empty(), Reverse(key.clone())))
        .map(|(key, (_, text))| (key, text))
}

fn credit_name_matches(credit: &CreditName, row: &CreditRow) -> bool {
    normal_name(&credit.name) == normal_name(&row.name)
}

/// The use of each credit name of `person`, in the sequence of the credit
/// names. The function reads only the credit index.
///
/// # Errors
///
/// Gives a [`CollectionError`] when the collection cannot be read.
pub fn credit_name_uses(
    collection: &Collection,
    person: &Person,
) -> Result<Vec<CreditNameUse>, CollectionError> {
    let rows = collection.people_credits()?;
    Ok(person
        .credit_names
        .iter()
        .map(|credit| {
            let mut feeds = HashSet::new();
            let mut credits = 0;
            let mut roles = BTreeSet::new();
            for row in rows.iter().filter(|row| credit_name_matches(credit, row)) {
                feeds.insert(row.feed_id.0);
                credits += row.places.len().max(1);
                if !row.role.is_empty() {
                    roles.insert(CreditRole::of(row));
                }
            }
            let title = if feeds.len() == 1 {
                feeds
                    .iter()
                    .next()
                    .and_then(|id| collection.feed(FeedId(*id)).ok())
                    .and_then(|feed| feed.title)
            } else {
                None
            };
            CreditNameUse {
                id: credit.id,
                feeds: feeds.len(),
                credits,
                title,
                roles: roles.into_iter().collect(),
            }
        })
        .collect())
}

/// One key and its number of matching credit places (ADR 0276 item 1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeyUse {
    /// The row ID of the key.
    pub id: i64,
    /// The number of credit places that use the key.
    pub credits: usize,
}

/// Give the credit places that use each key of `person`.
///
/// # Errors
///
/// Gives a [`CollectionError`] when the collection cannot be read.
pub fn key_uses(collection: &Collection, person: &Person) -> Result<Vec<KeyUse>, CollectionError> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for row in collection.people_credits()? {
        if !row.npub.is_empty() {
            *counts.entry(row.npub.to_lowercase()).or_default() += row.places.len().max(1);
        }
    }
    Ok(person
        .keys
        .iter()
        .map(|key| KeyUse {
            id: key.id,
            credits: counts.get(&key.npub).copied().unwrap_or_default(),
        })
        .collect())
}

/// Move credit name keys into `person_keys` before migration 54 drops the
/// old column. This runs in the migration transaction (ADR 0276 item 15).
pub(crate) fn migrate_credit_name_keys(db: &Connection) -> Result<(), CollectionError> {
    let rows = {
        let mut statement = db.prepare(
            "SELECT id, person_id, name, npub, evidence, linked_at
             FROM person_credit_names WHERE trim(npub) <> '' ORDER BY id",
        )?;
        statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, i64>(5)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?
    };
    for (row_id, person_id, name, npub, evidence, linked_at) in rows {
        let npub = npub.trim().to_lowercase();
        let key_owner: Option<i64> = db
            .query_row(
                "SELECT person_id FROM person_keys WHERE npub = ?1",
                [&npub],
                |r| r.get(0),
            )
            .optional()?;
        if key_owner.is_none() {
            db.execute(
                "INSERT INTO person_keys (person_id, npub, evidence, linked_at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![person_id, npub, evidence, linked_at],
            )?;
        }
        let Some(identity) = Identity::of(&name, "") else {
            db.execute("DELETE FROM person_credit_names WHERE id = ?1", [row_id])?;
            continue;
        };
        let identity = identity.key();
        let duplicate: bool = db.query_row(
            "SELECT EXISTS (SELECT 1 FROM person_credit_names WHERE identity = ?1 AND id <> ?2)",
            params![identity, row_id],
            |r| r.get(0),
        )?;
        if duplicate {
            db.execute("DELETE FROM person_credit_names WHERE id = ?1", [row_id])?;
        } else {
            db.execute(
                "UPDATE person_credit_names SET identity = ?1 WHERE id = ?2",
                params![identity, row_id],
            )?;
        }
    }
    db.execute("DELETE FROM person_merge_undo", [])?;
    db.execute("DELETE FROM delete_undo WHERE operation = 'person'", [])?;
    Ok(())
}

/// Move credit websites to each person, then remove duplicate names (ADR 0279 item 4).
pub(crate) fn migrate_credit_name_websites(db: &Connection) -> Result<(), CollectionError> {
    let rows = {
        let mut statement =
            db.prepare("SELECT id, person_id, name, href FROM person_credit_names ORDER BY id")?;
        statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?
    };
    for (_, person_id, _, href) in &rows {
        let href = href.trim();
        if !href.is_empty() {
            let already_saved: bool = db.query_row(
                "SELECT EXISTS (SELECT 1 FROM person_values
                 WHERE person_id = ?1 AND kind = 'website' AND value = ?2)",
                params![person_id, href],
                |row| row.get(0),
            )?;
            if !already_saved {
                db.execute(
                    "INSERT OR IGNORE INTO person_values
                     (person_id, kind, value, position, created_at)
                     SELECT ?1, 'website', ?2,
                         COALESCE((SELECT MAX(position) + 1 FROM person_values
                                   WHERE person_id = ?1 AND kind = 'website'), 0),
                         people.created_at
                     FROM people WHERE people.id = ?1",
                    params![person_id, href],
                )?;
            }
        }
    }
    let mut seen = HashSet::new();
    let mut kept = Vec::new();
    for (row_id, _, name, _) in rows {
        let Some(identity) = Identity::of(&name, "") else {
            db.execute("DELETE FROM person_credit_names WHERE id = ?1", [row_id])?;
            continue;
        };
        let key = identity.key();
        if seen.insert(key.clone()) {
            kept.push((row_id, key));
        } else {
            db.execute("DELETE FROM person_credit_names WHERE id = ?1", [row_id])?;
        }
    }
    for (row_id, identity) in kept {
        db.execute(
            "UPDATE person_credit_names SET identity = ?1 WHERE id = ?2",
            params![identity, row_id],
        )?;
    }
    db.execute("DELETE FROM person_merge_undo", [])?;
    db.execute("DELETE FROM delete_undo WHERE operation = 'person'", [])?;
    Ok(())
}

/// The publisher feeds of `person` that have a credit of the person (ADR 0132
/// item 4). The test is the test of [`feed_members`].
///
/// # Errors
///
/// Gives a [`CollectionError`] when the collection cannot be read.
pub fn linked_credits(
    collection: &Collection,
    person: &Person,
) -> Result<Vec<FeedId>, CollectionError> {
    let credits = person_credits(collection, person)?;
    Ok(person
        .members
        .iter()
        .copied()
        .filter(|feed| credits.iter().any(|row| row.feed_id == *feed))
        .collect())
}

/// The findings of the credits of a person, with the feed of each. A credit
/// with no finding gives the feed and `None`.
fn credit_findings(
    collection: &Collection,
    person: &Person,
) -> Result<Vec<(i64, Option<Finding>)>, CollectionError> {
    let npubs: HashSet<&str> = person.keys.iter().map(|k| k.npub.as_str()).collect();
    let img = person.img.trim();
    let href = person.href.trim();
    let mut found = Vec::new();
    for row in person_credits(collection, person)? {
        let npub = row.npub.to_lowercase();
        let feed = row.feed_id.0;
        found.push((feed, None));
        if !npubs.is_empty() && !npubs.contains(npub.as_str()) {
            found.push((
                feed,
                Some(Finding::CreditKey {
                    role: row.role.clone(),
                    group: row.group.clone(),
                    npub: row.npub.clone(),
                    places: row.places.clone(),
                }),
            ));
        }
        let img_differs = !img.is_empty() && row.img != img;
        let href_is_person_website = person
            .websites
            .iter()
            .any(|website| website.value == row.href);
        let href_differs = !href.is_empty() && row.href != href && !href_is_person_website;
        if img_differs || href_differs {
            found.push((
                feed,
                Some(Finding::CreditDetails {
                    role: row.role.clone(),
                    group: row.group.clone(),
                    img: img_differs,
                    href: href_differs,
                    feed_img: row.img.clone(),
                    feed_href: row.href.clone(),
                    person_img: img.to_owned(),
                    person_href: href.to_owned(),
                    places: row.places.clone(),
                }),
            ));
        }
        if row.role.is_empty() {
            found.push((
                feed,
                Some(Finding::CreditRole {
                    places: row.places.clone(),
                }),
            ));
        }
    }
    Ok(found)
}

/// Compare each feed with `person` (ADR 0203 items 64 and 65). A credit of
/// the person has a credit name or a key of the person, or the normal name
/// of the person or of a credit name. This function reads the index of the
/// collection and makes no request.
///
/// The check of payees needs a default address, because the correction of a
/// payee writes it.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn check<S: BuildHasher>(
    collection: &Collection,
    person: &Person,
    lookups: &HashMap<String, Lookup, S>,
) -> Result<PersonCheck, CollectionError> {
    let wallets: HashSet<(String, String, String)> = person
        .wallets
        .iter()
        .map(|w| parts(&keysend::wallet_key(&w.key, lookups)))
        .collect();
    let default = default_address(person, lookups).map(|key| parts(&key));
    let names = person_normal_names(person);
    let mut found: BTreeMap<i64, Vec<Finding>> = BTreeMap::new();
    let mut add = |feed: i64, finding: Option<Finding>| {
        let list = found.entry(feed).or_default();
        if let Some(finding) = finding
            && !list.contains(&finding)
        {
            list.push(finding);
        }
    };

    if let Some(default) = &default {
        let mut statement = collection.db().prepare(
            "SELECT feed_id, address, custom_key, custom_value, name FROM feed_recipients
             ORDER BY feed_id, address, custom_key, custom_value",
        )?;
        let rows = statement.query_map([], |r| {
            let custom_key: String = r.get(2)?;
            let custom_value: String = r.get(3)?;
            Ok((
                r.get::<_, i64>(0)?,
                RecipientKey {
                    address: r.get(1)?,
                    custom_key: Some(custom_key).filter(|t| !t.is_empty()),
                    custom_value: Some(custom_value).filter(|t| !t.is_empty()),
                },
                r.get::<_, Option<String>>(4)?,
            ))
        })?;
        for row in rows {
            let (feed, key, name) = row?;
            if wallets.contains(&parts(&keysend::wallet_key(&key, lookups))) {
                let finding = (parts(&key) != *default).then_some(Finding::NotDefault { key });
                add(feed, finding);
            } else if name.is_some_and(|n| names.contains(&normal_name(&n))) {
                add(feed, Some(Finding::OtherWallet { key }));
            }
        }
    }

    for (feed, finding) in credit_findings(collection, person)? {
        add(feed, finding);
    }

    let feeds = found
        .into_iter()
        .map(|(feed, findings)| {
            let state = check_state(&findings);
            FeedCheck {
                feed_id: FeedId(feed),
                state,
                findings,
            }
        })
        .collect();
    Ok(PersonCheck { feeds })
}

/// The People findings of one person for a review (ADR 0245 item 10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReviewPerson {
    /// The person.
    pub person_id: PersonId,
    /// The name of the person.
    pub name: String,
    /// Each feed of the review with a finding, in the form of [`check`].
    pub feeds: Vec<FeedCheck>,
}

/// The People findings for the feeds of a review (ADR 0245 item 10). The
/// function runs [`check`] for each person. It keeps the findings of `feeds`
/// only. It drops the neutral finding [`Finding::NotDefault`], and a feed
/// with no finding left. A person with no feed left is not in the answer.
/// A feed with a draft counts with the credits and the payees of the draft,
/// because the review writes the draft (ADR 0245 item 12). The function reads
/// the index and the drafts and makes no request (ADR 0203 item 70).
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn review_findings<S: BuildHasher>(
    collection: &Collection,
    feeds: &[FeedId],
    lookups: &HashMap<String, Lookup, S>,
) -> Result<Vec<ReviewPerson>, CollectionError> {
    let wanted: HashSet<FeedId> = feeds.iter().copied().collect();
    let everyone = people(collection)?;
    collection.with_draft_rows(feeds, || {
        let mut found = Vec::new();
        for person in &everyone {
            let kept: Vec<FeedCheck> = check(collection, person, lookups)?
                .feeds
                .into_iter()
                .filter(|feed| wanted.contains(&feed.feed_id))
                .filter_map(|mut feed| {
                    feed.findings
                        .retain(|f| !matches!(f, Finding::NotDefault { .. }));
                    feed.state = check_state(&feed.findings);
                    (!feed.findings.is_empty()).then_some(feed)
                })
                .collect();
            if !kept.is_empty() {
                found.push(ReviewPerson {
                    person_id: person.id,
                    name: person.name.clone(),
                    feeds: kept,
                });
            }
        }
        Ok(found)
    })
}

/// The key that compares two names for a proposal. An address, a Nostr key
/// and a name of symbols only keep their normal name.
pub(crate) fn name_match_key(name: &str) -> String {
    let normal = normal_name(name);
    if normal.contains('@') || normal.starts_with("npub1") {
        return normal;
    }
    let folded = musicindex_search::library_match::fold_match_text(name);
    if folded.is_empty() { normal } else { folded }
}

/// The match key of each person name and credit name, with its person ID.
fn person_names(collection: &Collection) -> Result<Vec<(String, PersonId)>, CollectionError> {
    let mut names = Vec::new();
    for person in people(collection)? {
        names.push((name_match_key(&person.name), person.id));
        names.extend(
            person
                .credit_names
                .iter()
                .filter(|c| !c.name.trim().is_empty())
                .map(|c| (name_match_key(&c.name), person.id)),
        );
    }
    Ok(names)
}

/// Find the lowest-ID person whose name or credit name matches `name`.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn person_for_name(
    collection: &Collection,
    name: &str,
) -> Result<Option<PersonId>, CollectionError> {
    Ok(match_name(&person_names(collection)?, name))
}

/// Find the lowest-ID person with a matching name. An empty name gives no match.
fn match_name(names: &[(String, PersonId)], name: &str) -> Option<PersonId> {
    let wanted = name_match_key(name);
    if wanted.is_empty() {
        return None;
    }
    names
        .iter()
        .filter(|(candidate, _)| *candidate == wanted)
        .map(|(_, id)| *id)
        .min_by_key(|id| id.0)
}

/// The suggestions of people from the credits and the recipients of the
/// feeds (ADR 0203 items 13 to 21). This function makes no person and no
/// link.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn suggestions<S: BuildHasher>(
    collection: &Collection,
    lookups: &HashMap<String, Lookup, S>,
) -> Result<Vec<Suggestion>, CollectionError> {
    suggestion_list(collection, lookups, false)
}

/// The suggestions that the user hid and that have no new item (ADR 0203
/// item 2). A suggestion with a new item is in [`suggestions`] again.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn hidden_suggestions<S: BuildHasher>(
    collection: &Collection,
    lookups: &HashMap<String, Lookup, S>,
) -> Result<Vec<Suggestion>, CollectionError> {
    suggestion_list(collection, lookups, true)
}

/// The suggestions that are hidden when `hidden` is true, else the others.
fn suggestion_list<S: BuildHasher>(
    collection: &Collection,
    lookups: &HashMap<String, Lookup, S>,
    hidden: bool,
) -> Result<Vec<Suggestion>, CollectionError> {
    let db = collection.db();
    let known_identities: HashSet<String> =
        strings(db, "SELECT identity FROM person_credit_names")?
            .into_iter()
            .collect();
    let known_keys: HashSet<String> = strings(db, "SELECT npub FROM person_keys")?
        .into_iter()
        .collect();
    let owned_wallets = owned_wallets(db, lookups)?;
    let dismissed = dismissals(db)?;
    let groups = credit_groups(collection, &known_identities, &known_keys)?;

    let recipients: Vec<RecipientAgg> = recipient_aggs(db, lookups)?
        .into_iter()
        .filter(|r| !owned_wallets.contains(&r.wallet))
        .collect();

    let plans = plan_groups(&groups);
    let names = person_names(collection)?;
    let mut list = Vec::new();
    for (group, (name, group_name, pays)) in groups.into_iter().zip(plans) {
        let identity_key = group.key.clone();
        // A group of credits with only an `npub` uses the `npub` as its name.
        let name = name.unwrap_or_else(|| {
            group
                .npubs
                .iter()
                .next()
                .cloned()
                .unwrap_or_else(|| group.key.clone())
        });

        let joined = if pays {
            join_recipients(&recipients, &group_name)
        } else {
            Vec::new()
        };

        let mut credit_feeds = BTreeSet::new();
        let mut credits = Vec::new();
        for ((name, href, npub), agg) in group.credits {
            credit_feeds.extend(agg.feeds.iter().copied());
            let website = if is_web_address(href.trim()) {
                href.trim().to_owned()
            } else {
                String::new()
            };
            credits.push(SuggestedCredit {
                same_name: name.trim().is_empty() || normal_name(&name) == group_name,
                normal: normal_name(&name),
                name,
                href,
                website,
                npub,
                img: agg.img,
                roles: agg.roles.into_iter().collect(),
                feeds: feed_ids(&agg.feeds),
                feed_places: feed_roles(agg.places),
            });
        }
        let payee_feeds: BTreeSet<i64> = joined
            .iter()
            .flat_map(|r| r.feeds.iter().map(|f| f.0))
            .collect();

        let item_keys: Vec<String> = credits
            .iter()
            .map(|c| credit_item_key(&c.name, &c.href, &c.npub))
            .chain(joined.iter().map(|r| recipient_item_key(&r.key)))
            .collect();
        let is_hidden = dismissed
            .get(&identity_key)
            .is_some_and(|items| item_keys.iter().all(|k| items.contains(k)));
        if is_hidden != hidden {
            continue;
        }

        let mut evidence = Vec::new();
        if group.npubs.len() == 1 {
            evidence.push(Evidence::SameNpub);
        }
        if joined.iter().any(|r| r.joined_by == JoinedBy::Name) {
            evidence.push(Evidence::SameName);
        }
        if joined.iter().any(|r| r.joined_by == JoinedBy::Wallet) {
            evidence.push(Evidence::SameWallet);
        }
        let person_id = match_name(&names, &name);
        list.push(Suggestion {
            identity: identity_key,
            name,
            credits,
            recipients: joined,
            credit_feeds: credit_feeds.len(),
            payee_feeds: payee_feeds.len(),
            evidence,
            item_keys,
            person_id,
        });
    }
    list.sort_by_cached_key(suggestion_order);
    Ok(list)
}

/// The sequence of the suggestions: most feeds first, then A to Z by the
/// order key of the name.
fn suggestion_order(row: &Suggestion) -> (std::cmp::Reverse<usize>, String, String, String) {
    (
        std::cmp::Reverse(row.credit_feeds + row.payee_feeds),
        name_order_key(&row.name),
        normal_name(&row.name),
        row.identity.clone(),
    )
}

/// Keep a dismissal of a suggestion (ADR 0203 item 21). `items` are the
/// item keys of the suggestion. A suggestion with a new item comes back.
/// A second dismissal of the same identity replaces the first.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn dismiss(
    collection: &Collection,
    identity: &str,
    items: &[String],
) -> Result<(), CollectionError> {
    let items = serde_json::to_string(items)
        .map_err(|e| CollectionError::invalid(format!("the items cannot be kept: {e}")))?;
    collection.db().execute(
        "INSERT OR REPLACE INTO person_dismissals (identity, items, dismissed_at)
         VALUES (?1, ?2, ?3)",
        params![identity, items, now()],
    )?;
    Ok(())
}

/// Remove the dismissal of a suggestion, so that it shows again (ADR 0203
/// item 3). An identity with no dismissal changes nothing.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn show_again(collection: &Collection, identity: &str) -> Result<(), CollectionError> {
    collection.db().execute(
        "DELETE FROM person_dismissals WHERE identity = ?1",
        [identity],
    )?;
    Ok(())
}

/// Make a person from the items that the user selected (ADR 0203 item 19).
/// One transaction makes the person and each link. A conflict of one link
/// makes no person.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::Invalid`] for a name of only spaces or an
/// item that cannot be a link, and [`CollectionErrorKind::Conflict`] when a
/// different person has a link already.
pub fn make_person<S: BuildHasher>(
    collection: &Collection,
    request: &MakePerson,
    lookups: &HashMap<String, Lookup, S>,
) -> Result<PersonId, CollectionError> {
    let tx = collection.db().unchecked_transaction()?;
    let id = insert_person(
        &tx,
        &PersonFields {
            name: request.name.clone(),
            ..PersonFields::default()
        },
    )?;

    for (name, _href, npub) in &request.credits {
        if !npub.trim().is_empty() {
            insert_key(&tx, id, npub)?;
        }
        if !name.trim().is_empty() {
            insert_credit_name(&tx, id, name)?;
        }
    }
    let npubs: BTreeSet<String> = request
        .keys
        .iter()
        .map(|k| k.trim().to_lowercase())
        .collect();
    for npub in &npubs {
        insert_key(&tx, id, npub)?;
    }
    for (key, recipient_type) in &request.recipients {
        insert_wallet(&tx, id, key, recipient_type, LinkEvidence::User, lookups)?;
    }

    // The usual role is the most frequent role of the selected credits. The
    // usual group is the most frequent group of that role. The picture comes
    // from the first selected credit that has a correct web address (ADR 0245
    // items 9 and 14).
    let rows = collection.people_credits()?;
    let websites = selected_websites(&request.websites);
    let mut roles: Vec<(&str, &str)> = Vec::new();
    let mut img = String::new();
    for (name, credit_href, npub) in &request.credits {
        let selected = (name.trim(), credit_href.trim(), npub.trim());
        for row in rows
            .iter()
            .filter(|r| (r.name.as_str(), r.href.as_str(), r.npub.as_str()) == selected)
        {
            if !row.role.is_empty() {
                roles.push((row.role.as_str(), row.group.trim()));
            }
            if img.is_empty() && is_web_address(row.img.trim()) {
                img.clone_from(&row.img);
            }
        }
    }
    let (role_key, usual_role) =
        most_frequent(roles.iter().map(|(role, _)| (normal_name(role), *role))).unwrap_or_default();
    let (_, usual_group) = most_frequent(
        roles
            .iter()
            .filter(|(role, _)| normal_name(role) == role_key)
            .map(|(_, group)| (group_key(group), *group)),
    )
    .unwrap_or_default();
    let default_website = selected_website_default(&websites, &request.credits)
        .map_or_else(String::new, str::to_owned);
    tx.execute(
        "UPDATE people SET usual_role = ?2, usual_group = ?5, img = ?3, href = ?4 WHERE id = ?1",
        params![id.0, usual_role, img, default_website, usual_group],
    )?;
    let picture_source = credit_picture_source(collection, &rows, &request.credits, &img)?;
    add_person_value(&tx, id, "picture", &img, picture_source.as_ref(), None)?;
    for website in &websites {
        let source = website_source(collection, &rows, &request.credits, website)?;
        add_person_value(&tx, id, "website", website, source.as_ref(), None)?;
    }

    if let Some(feed) = request.member_of {
        add_member(collection, id, feed)?;
    }
    tx.commit()?;
    Ok(id)
}

// ---- Add items to a person, more items and merge (ADR 0203) ----

/// The items that the user selects to add to a person (ADR 0203 item 30).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct PersonItems {
    /// The selected credits: name, `href` and `npub`.
    pub credits: Vec<(String, String, String)>,
    /// The selected websites of the credits (ADR 0281 item 10).
    pub websites: Vec<String>,
    /// The selected recipients, each with its recipient type.
    pub recipients: Vec<(RecipientKey, String)>,
    /// The selected Nostr keys, more than the keys of the credits.
    pub keys: Vec<String>,
}

/// The result of [`add_to_person`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct AddedItems {
    /// The number of new links.
    pub added: usize,
}

/// The number of credit names, keys and wallets of a person.
fn link_count(db: &Connection, id: PersonId) -> Result<usize, CollectionError> {
    let count: i64 = db.query_row(
        "SELECT (SELECT COUNT(*) FROM person_credit_names WHERE person_id = ?1)
              + (SELECT COUNT(*) FROM person_keys WHERE person_id = ?1)
              + (SELECT COUNT(*) FROM person_wallets WHERE person_id = ?1)",
        [id.0],
        |r| r.get(0),
    )?;
    Ok(usize::try_from(count).unwrap_or_default())
}

/// Add the items that the user selected to a person (ADR 0203 item 38 to
/// 10). One transaction adds each item that the person does not have. The
/// function changes no field of the person. A conflict of one item adds no
/// item.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::NotFound`] for an unknown person,
/// [`CollectionErrorKind::Invalid`] for an item that cannot be a link, and
/// [`CollectionErrorKind::Conflict`] when a different person has a link
/// already.
pub fn add_to_person<S: BuildHasher>(
    collection: &Collection,
    id: PersonId,
    items: &PersonItems,
    lookups: &HashMap<String, Lookup, S>,
) -> Result<AddedItems, CollectionError> {
    let tx = collection.db().unchecked_transaction()?;
    check_person(&tx, id)?;
    let before = link_count(&tx, id)?;
    let existing_href: String =
        tx.query_row("SELECT href FROM people WHERE id = ?1", [id.0], |row| {
            row.get(0)
        })?;

    for (name, _href, npub) in &items.credits {
        if !npub.trim().is_empty() {
            insert_key(&tx, id, npub)?;
        }
        if !name.trim().is_empty() {
            insert_credit_name(&tx, id, name)?;
        }
    }
    let npubs: BTreeSet<String> = items.keys.iter().map(|k| k.trim().to_lowercase()).collect();
    for npub in &npubs {
        insert_key(&tx, id, npub)?;
    }
    for (key, recipient_type) in &items.recipients {
        insert_wallet(&tx, id, key, recipient_type, LinkEvidence::User, lookups)?;
    }

    let websites = selected_websites(&items.websites);
    let rows = collection.people_credits()?;
    for website in &websites {
        let source = website_source(collection, &rows, &items.credits, website)?;
        add_person_value(&tx, id, "website", website, source.as_ref(), None)?;
    }
    if existing_href.is_empty()
        && let Some(default) = selected_website_default(&websites, &items.credits)
    {
        tx.execute(
            "UPDATE people SET href = ?2 WHERE id = ?1",
            params![id.0, default],
        )?;
    }

    let added = link_count(&tx, id)?.saturating_sub(before);
    tx.commit()?;
    Ok(AddedItems { added })
}

/// Why an item of the feeds matches a person (ADR 0203 item 53).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MoreCause {
    /// The normal name of the item is the normal name of the person.
    SameName,
    /// The normal name of the item is the normal name of a credit name of
    /// the person.
    SameCreditName,
    /// The `npub` of the credit is a key of the person.
    SameNpub,
    /// The wallet key of the payee is the wallet key of a wallet of the
    /// person.
    SameWallet,
}

/// An item of the feeds that matches a person and is not a link of a
/// person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MoreItem {
    /// A distinct credit `(name, href, npub)` from a feed.
    Credit {
        /// The trimmed name.
        name: String,
        /// The value from `normal_name` (ADR 0279 item 3).
        normal: String,
        /// The trimmed `href`, or empty text.
        href: String,
        /// The trimmed `npub`, or empty text.
        npub: String,
        /// The distinct raw roles that are not empty, A to Z, each with its
        /// group.
        roles: Vec<CreditRole>,
        /// The feeds that have the credit, by ID.
        feeds: Vec<FeedId>,
        /// For each feed of `feeds`, the places of each role of the credit
        /// (ADR 0203 item 54).
        feed_places: Vec<FeedRoles>,
        /// The cause of the match.
        cause: MoreCause,
    },
    /// A distinct recipient key.
    Payee {
        /// The key of the recipient.
        key: RecipientKey,
        /// The name from the most recent read, or empty text.
        name: String,
        /// The recipient type from the most recent read, or empty text.
        recipient_type: String,
        /// The feeds that have the recipient, by ID.
        feeds: Vec<FeedId>,
        /// The cause of the match.
        cause: MoreCause,
    },
}

/// The places of the roles of a credit in one feed (ADR 0203 item 54).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FeedRoles {
    /// The feed.
    pub feed_id: FeedId,
    /// Each role that is not empty, A to Z, with its places.
    pub roles: Vec<RolePlaces>,
}

/// One role of a credit and the places where the credit has it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RolePlaces {
    /// The raw role text and its group.
    #[serde(flatten)]
    pub role: CreditRole,
    /// The places of the role, in the sequence of the feed.
    pub places: Vec<CreditPlace>,
}

/// The places of the roles of a credit, by feed, as the list of the
/// answer (ADR 0203 item 54).
fn feed_roles(places: BTreeMap<i64, BTreeMap<CreditRole, Vec<CreditPlace>>>) -> Vec<FeedRoles> {
    places
        .into_iter()
        .map(|(feed, roles)| FeedRoles {
            feed_id: FeedId(feed),
            roles: roles
                .into_iter()
                .map(|(role, places)| RolePlaces { role, places })
                .collect(),
        })
        .collect()
}

type KeyParts = (String, String, String);
type WalletSets = (HashSet<KeyParts>, HashSet<KeyParts>);

/// The exact keys of all stored wallets, and the wallet keys of the wallets
/// of people other than `id`.
fn wallet_sets<S: BuildHasher>(
    db: &Connection,
    id: PersonId,
    lookups: &HashMap<String, Lookup, S>,
) -> Result<WalletSets, CollectionError> {
    let mut stored = HashSet::new();
    let mut others = HashSet::new();
    let mut statement =
        db.prepare("SELECT person_id, address, custom_key, custom_value FROM person_wallets")?;
    let rows = statement.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
        ))
    })?;
    for row in rows {
        let (owner, address, custom_key, custom_value) = row?;
        let key = RecipientKey {
            address: address.clone(),
            custom_key: Some(custom_key.clone()).filter(|t| !t.is_empty()),
            custom_value: Some(custom_value.clone()).filter(|t| !t.is_empty()),
        };
        if owner != id.0 {
            others.insert(parts(&keysend::wallet_key(&key, lookups)));
        }
        stored.insert((address, custom_key, custom_value));
    }
    Ok((stored, others))
}

/// The items of the feeds that match a person and are not a link of a
/// person (ADR 0203 items 53 to 55). The credits come first, then the
/// payees. The function reads only the collection.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn more_items<S: BuildHasher>(
    collection: &Collection,
    person: &Person,
    lookups: &HashMap<String, Lookup, S>,
) -> Result<Vec<MoreItem>, CollectionError> {
    let db = collection.db();
    let known_identities: HashSet<String> =
        strings(db, "SELECT identity FROM person_credit_names")?
            .into_iter()
            .collect();
    // A key of the person makes a credit match. A key of a different person
    // would be a conflict.
    let other_keys: HashSet<String> = {
        let mut statement = db.prepare("SELECT npub FROM person_keys WHERE person_id <> ?1")?;
        statement
            .query_map([person.id.0], |r| r.get(0))?
            .collect::<Result<_, _>>()?
    };
    let (stored, others) = wallet_sets(db, person.id, lookups)?;

    let person_name = normal_name(&person.name);
    let credit_names: HashSet<String> = person
        .credit_names
        .iter()
        .map(|c| normal_name(&c.name))
        .filter(|n| !n.is_empty())
        .collect();
    let npubs: HashSet<&str> = person.keys.iter().map(|k| k.npub.as_str()).collect();
    let wallets: HashSet<(String, String, String)> = person
        .wallets
        .iter()
        .map(|w| parts(&keysend::wallet_key(&w.key, lookups)))
        .collect();
    let by_name = |name: &str| -> Option<MoreCause> {
        let name = normal_name(name);
        if name.is_empty() {
            None
        } else if name == person_name {
            Some(MoreCause::SameName)
        } else if credit_names.contains(&name) {
            Some(MoreCause::SameCreditName)
        } else {
            None
        }
    };

    let mut found: BTreeMap<(String, String, String), CreditAgg> = BTreeMap::new();
    for row in collection.people_credits()? {
        let Some(identity) = Identity::of(&row.name, &row.npub) else {
            continue;
        };
        if known_identities.contains(&identity.key())
            || matches!(&identity, Identity::Npub(npub) if other_keys.contains(npub))
        {
            continue;
        }
        found
            .entry((row.name.clone(), row.href.clone(), row.npub.clone()))
            .or_default()
            .add(row);
    }
    let mut list = Vec::new();
    for ((name, href, npub), agg) in found {
        let key = npub.trim().to_lowercase();
        let cause = if !key.is_empty() && npubs.contains(key.as_str()) {
            MoreCause::SameNpub
        } else if let Some(cause) = by_name(&name) {
            cause
        } else {
            continue;
        };
        list.push(MoreItem::Credit {
            name: name.trim().to_owned(),
            normal: normal_name(&name),
            href: href.trim().to_owned(),
            npub: npub.trim().to_owned(),
            roles: agg.roles.into_iter().collect(),
            feeds: feed_ids(&agg.feeds),
            feed_places: feed_roles(agg.places),
            cause,
        });
    }
    for agg in recipient_aggs(db, lookups)? {
        let exact = parts(&agg.key);
        if stored.contains(&exact) || others.contains(&agg.wallet) {
            continue;
        }
        let cause = if wallets.contains(&agg.wallet) {
            MoreCause::SameWallet
        } else if let Some(cause) = by_name(&agg.name) {
            cause
        } else {
            continue;
        };
        list.push(MoreItem::Payee {
            feeds: feed_ids(&agg.feeds),
            key: agg.key,
            name: agg.name,
            recipient_type: agg.recipient_type,
            cause,
        });
    }
    Ok(list)
}

/// Move each link of the person `other` to the person `keep`, then delete
/// `other` (ADR 0203 items 50, 31 and 32). One transaction does all of it. The
/// fields and the default address of `keep` stay. A membership that `keep`
/// has already is not copied. A change set of `other` gets `keep`. The
/// function changes no feed.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::Invalid`] when `keep` is `other`, and
/// [`CollectionErrorKind::NotFound`] for an unknown person.
pub fn merge_people(
    collection: &Collection,
    keep: PersonId,
    other: PersonId,
) -> Result<(), CollectionError> {
    if keep == other {
        return Err(CollectionError::invalid(text::message(
            "error-merge-same",
            &[],
        )));
    }
    let tx = collection.db().unchecked_transaction()?;
    check_person(&tx, keep)?;
    check_person(&tx, other)?;
    tx.execute("DELETE FROM person_merge_undo", [])?;
    let mut snapshot = merge_snapshot(&tx, keep, other)?;
    move_removed_feed_links(&tx, keep, other, &mut snapshot)?;
    let keep_nickname: String = tx.query_row(
        "SELECT nickname FROM people WHERE id = ?1",
        [keep.0],
        |row| row.get(0),
    )?;
    if keep_nickname.trim().is_empty() {
        let other_nickname: String = tx.query_row(
            "SELECT nickname FROM people WHERE id = ?1",
            [other.0],
            |row| row.get(0),
        )?;
        tx.execute(
            "UPDATE people SET nickname = ?2 WHERE id = ?1",
            params![keep.0, other_nickname],
        )?;
    }
    // ADR 0196 item 15: a value that both people have stays one time, at
    // its place in the list of `keep`.
    tx.execute(
        "DELETE FROM person_values WHERE person_id = ?2 AND EXISTS (
             SELECT 1 FROM person_values AS kept WHERE kept.person_id = ?1
                 AND kept.kind = person_values.kind AND kept.value = person_values.value)",
        params![keep.0, other.0],
    )?;
    for table in ["person_wallets", "person_support_links", "person_values"] {
        // The links of `other` go after the links of `keep`.
        tx.execute(
            &format!(
                "UPDATE {table} SET person_id = ?1,
                     position = position + (
                         SELECT COALESCE(MAX(position) + 1, 0) FROM {table} WHERE person_id = ?1)
                 WHERE person_id = ?2"
            ),
            params![keep.0, other.0],
        )?;
    }
    for table in ["person_keys", "person_credit_names"] {
        tx.execute(
            &format!("UPDATE {table} SET person_id = ?1 WHERE person_id = ?2"),
            params![keep.0, other.0],
        )?;
    }
    // A membership that `keep` has stays in `other` and goes with it.
    tx.execute(
        "UPDATE OR IGNORE person_members SET person_id = ?1 WHERE person_id = ?2",
        params![keep.0, other.0],
    )?;
    // A page that `keep` has already stays in `other` and goes with it.
    tx.execute(
        "UPDATE OR IGNORE person_pages SET person_id = ?1 WHERE person_id = ?2",
        params![keep.0, other.0],
    )?;
    tx.execute(
        "UPDATE change_sets SET person_id = ?1 WHERE person_id = ?2",
        params![keep.0, other.0],
    )?;
    tx.execute(
        "UPDATE OR IGNORE person_address_dismissals SET person_id = ?1 WHERE person_id = ?2",
        params![keep.0, other.0],
    )?;
    // An old link to a feed that is no longer a person feed does not count (ADR 0335 item 1).
    tx.execute(
        "DELETE FROM person_feeds WHERE person_id = ?1
             AND feed_id IN (SELECT id FROM feeds WHERE medium COLLATE NOCASE IS NOT 'person')
             AND EXISTS (SELECT 1 FROM person_feeds WHERE person_id = ?2)",
        params![keep.0, other.0],
    )?;
    for table in ["person_feeds", "declined_person_credits"] {
        tx.execute(
            &format!("UPDATE OR IGNORE {table} SET person_id = ?1 WHERE person_id = ?2"),
            params![keep.0, other.0],
        )?;
    }
    tx.execute("DELETE FROM people WHERE id = ?1", [other.0])?;
    tx.execute(
        "INSERT INTO person_merge_undo (kept_id, other_id, snapshot) VALUES (?1, ?2, ?3)",
        params![
            keep.0,
            other.0,
            serde_json::to_string(&snapshot)
                .map_err(|e| CollectionError::invalid(e.to_string()))?
        ],
    )?;
    tx.commit()?;
    Ok(())
}

const MERGE_TABLES: &[(&str, &str)] = &[
    ("people", "id"),
    ("person_wallets", "person_id"),
    ("person_keys", "person_id"),
    ("person_credit_names", "person_id"),
    ("person_support_links", "person_id"),
    ("person_members", "person_id"),
    ("person_address_dismissals", "person_id"),
    ("person_pages", "person_id"),
    ("person_values", "person_id"),
    ("person_feeds", "person_id"),
    ("declined_person_credits", "person_id"),
    ("change_sets", "person_id"),
];

fn merge_snapshot(
    db: &Connection,
    keep: PersonId,
    other: PersonId,
) -> Result<serde_json::Value, CollectionError> {
    let mut tables = serde_json::Map::new();
    for (table, key) in MERGE_TABLES {
        let mut statement =
            db.prepare(&format!("SELECT * FROM {table} WHERE {key} IN (?1, ?2)"))?;
        let columns = statement
            .column_names()
            .iter()
            .map(|s| (*s).to_owned())
            .collect::<Vec<_>>();
        let rows = statement
            .query_map(params![keep.0, other.0], |row| {
                let mut values = Vec::new();
                for index in 0..columns.len() {
                    let value = match row.get_ref(index)? {
                        ValueRef::Null => serde_json::Value::Null,
                        ValueRef::Integer(v) => serde_json::json!(v),
                        ValueRef::Real(v) => serde_json::json!(v),
                        ValueRef::Text(v) => serde_json::json!(String::from_utf8_lossy(v)),
                        ValueRef::Blob(v) => serde_json::json!(v),
                    };
                    values.push(value);
                }
                Ok(values)
            })?
            .collect::<Result<Vec<_>, _>>()?;
        tables.insert(
            (*table).to_owned(),
            serde_json::json!({"columns": columns, "rows": rows}),
        );
    }
    Ok(serde_json::Value::Object(tables))
}

/// Change the person links in the undo record of a removed feed.
fn change_removed_feed_links(
    db: &Connection,
    mut change: impl FnMut(&str, i64, &mut Vec<serde_json::Value>),
) -> Result<(), CollectionError> {
    let text: Option<String> = db
        .query_row(
            "SELECT snapshot FROM delete_undo WHERE id = 1 AND operation = 'feed'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let Some(mut record) =
        text.and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
    else {
        return Ok(());
    };
    let Some(feed) = record["feeds"]["columns"]
        .as_array()
        .and_then(|columns| columns.iter().position(|name| name == "id"))
        .and_then(|column| record["feeds"]["rows"][0][column].as_i64())
    else {
        return Ok(());
    };
    for table in ["person_members", "person_feeds", "declined_person_credits"] {
        if let Some(rows) = record
            .get_mut(table)
            .and_then(|entry| entry.get_mut("rows"))
            .and_then(serde_json::Value::as_array_mut)
        {
            change(table, feed, rows);
        }
    }
    db.execute(
        "UPDATE delete_undo SET snapshot = ?1 WHERE id = 1",
        [record.to_string()],
    )?;
    Ok(())
}

/// Move the person links of a removed feed into the merge.
fn move_removed_feed_links(
    db: &Connection,
    keep: PersonId,
    other: PersonId,
    snapshot: &mut serde_json::Value,
) -> Result<(), CollectionError> {
    change_removed_feed_links(db, |table, _, rows| {
        // Each of these tables has the person ID first and the feed ID second.
        let before = rows
            .extract_if(
                ..,
                |row| matches!(row[0].as_i64(), Some(id) if id == keep.0 || id == other.0),
            )
            .collect::<Vec<_>>();
        let saved = snapshot[table]["rows"]
            .as_array_mut()
            .expect("The merge snapshot has a row list for each table.");
        // The person that stays keeps its own person feed (ADR 0335 item 22). Its removed link
        // stays in the record, and the restore compares the two confirmations.
        let takes_link = table != "person_feeds"
            || before.iter().any(|row| row[0].as_i64() == Some(keep.0))
            || !saved.iter().any(|row| row[0].as_i64() == Some(keep.0));
        if takes_link
            && let Some(mut row) = before
                .iter()
                .find(|row| row[0].as_i64() == Some(keep.0))
                .or_else(|| before.first())
                .cloned()
        {
            row[0] = serde_json::json!(keep.0);
            rows.push(row);
        }
        saved.extend(before);
    })
}

/// Put back the person links of a removed feed from the merge snapshot.
fn restore_removed_feed_links(
    db: &Connection,
    kept: PersonId,
    other: i64,
    snapshot: &serde_json::Value,
) -> Result<(), CollectionError> {
    change_removed_feed_links(db, |table, feed, rows| {
        if let Some(before) = snapshot[table]["rows"].as_array() {
            rows.retain(|row| !matches!(row[0].as_i64(), Some(id) if id == kept.0 || id == other));
            rows.extend(
                before
                    .iter()
                    .filter(|row| row[1].as_i64() == Some(feed))
                    .cloned(),
            );
        }
    })
}

fn has_feed(db: &Connection, feed: i64) -> Result<bool, CollectionError> {
    Ok(db.query_row(
        "SELECT EXISTS (SELECT 1 FROM feeds WHERE id = ?1)",
        [feed],
        |row| row.get(0),
    )?)
}

/// Restore the last person merge when neither person changed afterward.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::Invalid`] when the undo data is not available.
pub fn undo_merge(collection: &Collection, kept: PersonId) -> Result<(), CollectionError> {
    let tx = collection.db().unchecked_transaction()?;
    let (other, snapshot): (i64, String) = tx
        .query_row(
            "SELECT other_id, snapshot FROM person_merge_undo WHERE kept_id = ?1",
            [kept.0],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .ok_or_else(|| CollectionError::invalid(text::message("error-merge-undo-changed", &[])))?;
    let snapshot: serde_json::Value =
        serde_json::from_str(&snapshot).map_err(|e| CollectionError::invalid(e.to_string()))?;
    restore_removed_feed_links(&tx, kept, other, &snapshot)?;
    for (table, key) in MERGE_TABLES.iter().rev() {
        if *table == "change_sets" {
            continue;
        }
        tx.execute(
            &format!("DELETE FROM {table} WHERE {key} IN (?1, ?2)"),
            params![kept.0, other],
        )?;
    }
    for (table, _) in MERGE_TABLES {
        if matches!(*table, "person_feeds" | "declined_person_credits")
            && snapshot.get(*table).is_none()
        {
            continue;
        }
        let entry = &snapshot[*table];
        let columns = entry["columns"]
            .as_array()
            .ok_or_else(|| CollectionError::invalid("invalid merge snapshot"))?;
        let rows = entry["rows"]
            .as_array()
            .ok_or_else(|| CollectionError::invalid("invalid merge snapshot"))?;
        let names = columns
            .iter()
            .map(|v| v.as_str().unwrap_or(""))
            .collect::<Vec<_>>();
        if *table == "change_sets" {
            restore_merge_change_sets(&tx, &names, rows)?;
            continue;
        }
        let sql = format!(
            "{} INTO {table} ({}) VALUES ({})",
            restore_verb(table),
            names.join(","),
            (1..=names.len())
                .map(|i| format!("?{i}"))
                .collect::<Vec<_>>()
                .join(",")
        );
        // Skip the links of a removed feed.
        let feed_column = names.iter().position(|name| {
            matches!(
                *table,
                "person_members" | "person_feeds" | "declined_person_credits"
            ) && *name == "feed_id"
        });
        for values in rows {
            if let Some(feed) = feed_column.and_then(|column| values[column].as_i64())
                && !has_feed(&tx, feed)?
            {
                continue;
            }
            let params = values
                .as_array()
                .ok_or_else(|| CollectionError::invalid("invalid merge snapshot"))?
                .iter()
                .map(|v| match v {
                    serde_json::Value::Bool(v) => rusqlite::types::Value::Integer(i64::from(*v)),
                    serde_json::Value::Number(v) => v
                        .as_i64()
                        .map(rusqlite::types::Value::Integer)
                        .or_else(|| v.as_f64().map(rusqlite::types::Value::Real))
                        .unwrap_or(rusqlite::types::Value::Null),
                    serde_json::Value::String(v) => rusqlite::types::Value::Text(v.clone()),
                    _ => rusqlite::types::Value::Null,
                })
                .collect::<Vec<_>>();
            remove_older_person_feeds(&tx, table, &names, &params)?;
            tx.execute(&sql, rusqlite::params_from_iter(params))?;
        }
    }
    tx.execute("DELETE FROM person_merge_undo", [])?;
    tx.commit()?;
    Ok(())
}

/// The SQL verb that puts back a row of `table`.
///
/// The user can give a person or a feed a new person feed link before the undo. The link with
/// the newest confirmation stays (ADR 0335 item 2). [`remove_older_person_feeds`] removes the
/// older links first.
fn restore_verb(table: &str) -> &'static str {
    if table == "person_feeds" {
        "INSERT OR IGNORE"
    } else {
        "INSERT"
    }
}

/// Remove each person feed link that the row to put back replaces.
///
/// Two undo records can have a link of the same feed. The newest confirmation wins, so that the
/// sequence of the two undo steps does not change the result (ADR 0335 items 22 and 23).
fn remove_older_person_feeds(
    tx: &Connection,
    table: &str,
    names: &[&str],
    values: &[rusqlite::types::Value],
) -> Result<(), CollectionError> {
    if table != "person_feeds" {
        return Ok(());
    }
    let value = |name: &str| {
        names
            .iter()
            .position(|column| *column == name)
            .and_then(|index| values.get(index))
            .ok_or_else(|| CollectionError::invalid("invalid undo snapshot"))
    };
    tx.execute(
        "DELETE FROM person_feeds WHERE (person_id = ?1 OR feed_id = ?2) AND NOT EXISTS (
             SELECT 1 FROM person_feeds
             WHERE (person_id = ?1 OR feed_id = ?2) AND confirmed_at >= ?3)",
        params![
            value("person_id")?,
            value("feed_id")?,
            value("confirmed_at")?
        ],
    )?;
    Ok(())
}

fn restore_merge_change_sets(
    tx: &Connection,
    names: &[&str],
    rows: &[serde_json::Value],
) -> Result<(), CollectionError> {
    let id_column = names.iter().position(|name| *name == "id").unwrap_or(0);
    let person_column = names
        .iter()
        .position(|name| *name == "person_id")
        .unwrap_or(usize::MAX);
    for values in rows {
        let values = values
            .as_array()
            .ok_or_else(|| CollectionError::invalid("invalid merge snapshot"))?;
        if person_column != usize::MAX && !values[person_column].is_null() {
            let person_id = values[person_column]
                .as_i64()
                .ok_or_else(|| CollectionError::invalid("invalid merge snapshot"))?;
            let change_set_id = values[id_column]
                .as_i64()
                .ok_or_else(|| CollectionError::invalid("invalid merge snapshot"))?;
            tx.execute(
                "UPDATE change_sets SET person_id = ?1 WHERE id = ?2",
                params![person_id, change_set_id],
            )?;
        }
    }
    Ok(())
}

// The tables that a delete of a person or a feed changes, parent first, for
// the undo record (ADR 0227 item 16). The test
// `delete_undo_tables_cover_each_foreign_key` compares them with the schema.
const PERSON_DELETE_TABLES: &[(&str, &str)] = &[
    ("people", "id"),
    ("person_wallets", "person_id"),
    ("person_keys", "person_id"),
    ("person_credit_names", "person_id"),
    ("person_support_links", "person_id"),
    ("person_members", "person_id"),
    ("person_address_dismissals", "person_id"),
    ("person_pages", "person_id"),
    ("person_values", "person_id"),
    ("person_feeds", "person_id"),
    ("declined_person_credits", "person_id"),
    ("change_sets", "person_id"),
];

const FEED_DELETE_TABLES: &[(&str, &str)] = &[
    ("feeds", "id"),
    ("connector_layout_feeds", "feed_id"),
    ("feed_items", "feed_id"),
    ("drafts", "feed_id"),
    ("snapshots", "feed_id"),
    ("feed_addresses", "feed_id"),
    ("kept_guids", "feed_id"),
    ("feed_recipients", "feed_id"),
    ("library_files", "feed_id"),
    ("audio_replacements", "feed_id"),
    ("library_file_paths", "library_file_id"),
    ("downloads", "library_file_id"),
    ("download_parts", "library_file_id"),
    ("draft_files", "feed_id"),
    ("draft_operations", "feed_id"),
    ("draft_feed_moves", "feed_id"),
    ("feed_pointers", "feed_id"),
    ("signing_plans", "feed_id"),
    ("announcements", "feed_id"),
    ("show_grants", "feed_id"),
    ("feed_grants", "feed_id"),
    ("grant_writes", "grant_id"),
    // `change_set_is_gone` reads the restored rows of the Catalog steps.
    ("catalog_step_feeds", "feed_id"),
    ("catalog_step_kept_levels", "upper_id"),
    ("change_set_feeds", "feed_id"),
    ("change_set_kept_levels", "upper_id"),
    ("feed_credits", "feed_id"),
    ("draft_grants", "feed_id"),
    ("placed_feed_files", "feed_id"),
    ("old_copies", "feed_id"),
    ("outside_checks", "feed_id"),
    ("written_feed_moves", "feed_id"),
    ("draft_feed_deletes", "feed_id"),
    ("feed_host_deletes", "feed_id"),
    ("feed_writes", "feed_id"),
    ("person_members", "feed_id"),
    ("person_feeds", "feed_id"),
    ("declined_person_credits", "feed_id"),
    ("kept_levels", "upper_id"),
];

/// Each table that the undo of a removed feed or person restores.
pub(crate) fn delete_undo_tables() -> impl Iterator<Item = &'static str> {
    FEED_DELETE_TABLES
        .iter()
        .chain(PERSON_DELETE_TABLES)
        .map(|(table, _)| *table)
}

/// Tell if the collection has `table`. The move into the library drops the
/// old table `draft_files` (`migrate::into_library`), so a list of tables
/// can name a table that is gone.
fn table_exists(db: &Connection, table: &str) -> Result<bool, CollectionError> {
    Ok(db.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
        [table],
        |row| row.get(0),
    )?)
}

fn delete_snapshot(
    db: &Connection,
    tables: &[(&str, &str)],
    id: i64,
) -> Result<serde_json::Value, CollectionError> {
    let mut snapshot = serde_json::Map::new();
    for (table, key) in tables {
        if !table_exists(db, table)? {
            continue;
        }
        let predicate = match *table {
            "downloads" | "download_parts" | "library_file_paths" => {
                "library_file_id IN (SELECT id FROM library_files WHERE feed_id = ?1)"
            }
            "grant_writes" => {
                "grant_id IN (SELECT id FROM show_grants WHERE feed_id = ?1) OR feed_grant_id IN (SELECT id FROM feed_grants WHERE feed_id = ?1)"
            }
            "kept_levels" | "change_set_kept_levels" | "catalog_step_kept_levels" => {
                "upper_id = ?1 OR lower_id = ?1"
            }
            _ => "",
        };
        let query = if predicate.is_empty() {
            // The sequence of the rows gives the sequence of new IDs.
            format!("SELECT * FROM {table} WHERE {key} = ?1 ORDER BY rowid")
        } else {
            format!("SELECT * FROM {table} WHERE {predicate}")
        };
        let mut statement = db.prepare(&query)?;
        let columns = statement
            .column_names()
            .iter()
            .map(|name| (*name).to_owned())
            .collect::<Vec<_>>();
        let rows = statement
            .query_map([id], |row| {
                let mut values = Vec::with_capacity(columns.len());
                for index in 0..columns.len() {
                    let value = match row.get_ref(index)? {
                        ValueRef::Null => serde_json::Value::Null,
                        ValueRef::Integer(value) => serde_json::json!(value),
                        ValueRef::Real(value) => serde_json::json!(value),
                        ValueRef::Text(value) => {
                            serde_json::json!(String::from_utf8_lossy(value).into_owned())
                        }
                        ValueRef::Blob(value) => serde_json::json!(value),
                    };
                    values.push(value);
                }
                Ok(values)
            })?
            .collect::<Result<Vec<_>, _>>()?;
        snapshot.insert(
            (*table).to_owned(),
            serde_json::json!({ "columns": columns, "rows": rows }),
        );
    }
    Ok(serde_json::Value::Object(snapshot))
}

/// Tell if a link row refers to a change set or a Catalog step that is gone.
///
/// A new change set removes each closed one, and the undo of a feed must not depend on it.
/// A Catalog change set keeps a feed or a level only while one of its steps has it.
fn change_set_is_gone(
    tx: &rusqlite::Transaction<'_>,
    table: &str,
    names: &[&str],
    row: &[serde_json::Value],
) -> Result<bool, CollectionError> {
    let value = |name: &str| {
        names
            .iter()
            .position(|found| *found == name)
            .and_then(|index| row.get(index))
            .and_then(serde_json::Value::as_i64)
    };
    let (query, keys) = match table {
        "catalog_step_feeds" | "catalog_step_kept_levels" => (
            "SELECT NOT EXISTS (SELECT 1 FROM catalog_steps WHERE change_set_id = ?1 AND step = ?2)",
            &["change_set_id", "step"][..],
        ),
        "change_set_feeds" => (
            "SELECT NOT EXISTS (SELECT 1 FROM change_sets WHERE id = ?1)
             OR (EXISTS (SELECT 1 FROM catalog_steps WHERE change_set_id = ?1)
                 AND NOT EXISTS (SELECT 1 FROM catalog_step_feeds
                                 WHERE change_set_id = ?1 AND feed_id = ?2))",
            &["change_set_id", "feed_id"][..],
        ),
        "change_set_kept_levels" => (
            "SELECT NOT EXISTS (SELECT 1 FROM change_sets WHERE id = ?1)
             OR (EXISTS (SELECT 1 FROM catalog_steps WHERE change_set_id = ?1)
                 AND NOT EXISTS (SELECT 1 FROM catalog_step_kept_levels
                                 WHERE change_set_id = ?1 AND upper_id = ?2 AND lower_id = ?3))",
            &["change_set_id", "upper_id", "lower_id"][..],
        ),
        _ => return Ok(false),
    };
    let values = rusqlite::params_from_iter(keys.iter().map(|name| value(name)));
    Ok(tx.query_row(query, values, |found| found.get(0))?)
}

fn restore_delete_snapshot(
    tx: &rusqlite::Transaction<'_>,
    tables: &[(&str, &str)],
    snapshot: &serde_json::Value,
) -> Result<(), CollectionError> {
    for (table, _) in tables {
        // A table that was gone at the delete has no entry.
        if snapshot.get(*table).is_none() {
            continue;
        }
        let entry = &snapshot[*table];
        let columns = entry["columns"]
            .as_array()
            .ok_or_else(|| CollectionError::invalid("invalid delete undo snapshot"))?;
        let rows = entry["rows"]
            .as_array()
            .ok_or_else(|| CollectionError::invalid("invalid delete undo snapshot"))?;
        let names = columns
            .iter()
            .map(|value| value.as_str().unwrap_or(""))
            .collect::<Vec<_>>();
        if names.is_empty() || names.iter().any(|name| name.is_empty()) {
            return Err(CollectionError::invalid("invalid delete undo snapshot"));
        }
        let sql = format!(
            "{} INTO {table} ({}) VALUES ({})",
            restore_verb(table),
            names.join(","),
            (1..=names.len())
                .map(|index| format!("?{index}"))
                .collect::<Vec<_>>()
                .join(",")
        );
        for row in rows {
            let row = row
                .as_array()
                .ok_or_else(|| CollectionError::invalid("invalid delete undo snapshot"))?;
            if *table == "change_sets" {
                let id_index = names
                    .iter()
                    .position(|name| *name == "id")
                    .ok_or_else(|| CollectionError::invalid("invalid delete undo snapshot"))?;
                let person_index = names
                    .iter()
                    .position(|name| *name == "person_id")
                    .ok_or_else(|| CollectionError::invalid("invalid delete undo snapshot"))?;
                let change_set_id = row[id_index]
                    .as_i64()
                    .ok_or_else(|| CollectionError::invalid("invalid delete undo snapshot"))?;
                tx.execute(
                    "UPDATE change_sets SET person_id = ?1 WHERE id = ?2",
                    params![row[person_index].as_i64(), change_set_id],
                )?;
                continue;
            }
            if change_set_is_gone(tx, table, &names, row)? {
                continue;
            }
            let values = row
                .iter()
                .map(|value| match value {
                    serde_json::Value::Null | serde_json::Value::Object(_) => {
                        rusqlite::types::Value::Null
                    }
                    serde_json::Value::Bool(value) => {
                        rusqlite::types::Value::Integer(i64::from(*value))
                    }
                    serde_json::Value::Number(value) => value
                        .as_i64()
                        .map(rusqlite::types::Value::Integer)
                        .or_else(|| value.as_f64().map(rusqlite::types::Value::Real))
                        .unwrap_or(rusqlite::types::Value::Null),
                    serde_json::Value::String(value) => rusqlite::types::Value::Text(value.clone()),
                    serde_json::Value::Array(values) => rusqlite::types::Value::Blob(
                        values
                            .iter()
                            .filter_map(serde_json::Value::as_u64)
                            .filter_map(|value| u8::try_from(value).ok())
                            .collect(),
                    ),
                })
                .collect::<Vec<_>>();
            if values.len() != names.len() {
                return Err(CollectionError::invalid("invalid delete undo snapshot"));
            }
            remove_older_person_feeds(tx, table, &names, &values)?;
            tx.execute(&sql, rusqlite::params_from_iter(values))?;
        }
    }
    Ok(())
}

fn save_delete_undo(
    tx: &rusqlite::Transaction<'_>,
    operation: &str,
    snapshot: &serde_json::Value,
) -> Result<(), CollectionError> {
    tx.execute(
        "INSERT OR REPLACE INTO delete_undo (id, operation, snapshot) VALUES (1, ?1, ?2)",
        params![
            operation,
            serde_json::to_string(snapshot)
                .map_err(|error| { CollectionError::invalid(error.to_string()) })?
        ],
    )?;
    Ok(())
}

/// Remove a feed and keep its collection rows for one undo.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::NotFound`] when the feed does not exist.
pub fn remove_feed(collection: &Collection, id: FeedId) -> Result<(), CollectionError> {
    let pending = feed_has_pending_removal(collection, id)?;
    let previous = removal_for_cleanup(collection);
    let removed = crate::library::RemovedFolder::capture(collection, id).unwrap_or_else(|error| {
        eprintln!("studio: Studio could not record the folder of the removed feed {}. It keeps the files: {error}", id.0);
        crate::library::RemovedFolder::default()
    });
    let tx = collection.db().unchecked_transaction()?;
    tx.execute(
        "UPDATE feed_grants SET ended_at = unixepoch(), end_cause = 'feed_removed' WHERE feed_id = ?1 AND ended_at IS NULL",
        [id.0],
    )?;
    // The statement above takes the write lock. Thus no other edit of a page can come between
    // the copy of its draft and the cleanup.
    crate::person_feed::check_removal(collection, id)?;
    let mut cleanup = release_link_cleanup(collection, id)?;
    let mut snapshot = delete_snapshot(&tx, FEED_DELETE_TABLES, id.0)?;
    if snapshot["feeds"]["rows"]
        .as_array()
        .is_none_or(Vec::is_empty)
    {
        return Err(CollectionError::with_kind(
            CollectionErrorKind::NotFound,
            format!("feed {} does not exist", id.0),
        ));
    }
    snapshot["removed_folder"] = serde_json::to_value(&removed)
        .map_err(|error| CollectionError::invalid(error.to_string()))?;
    cleanup_release_links(collection, &mut cleanup)?;
    if pending {
        tx.execute("DELETE FROM delete_undo WHERE id = 1", [])?;
    } else {
        snapshot["linked_drafts"] = serde_json::to_value(&cleanup.drafts)
            .map_err(|error| CollectionError::invalid(error.to_string()))?;
        save_delete_undo(&tx, "feed", &snapshot)?;
    }
    tx.execute("DELETE FROM snapshots WHERE feed_id = ?1", [id.0])?;
    tx.execute("DELETE FROM feeds WHERE id = ?1", [id.0])?;
    tx.commit()?;
    finish_delete_folder(collection, previous.as_ref());
    if pending {
        finish_delete_folder(collection, Some(&removed));
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LinkedDraftSnapshot {
    id: FeedId,
    base_version: Option<String>,
    base_xml: Vec<u8>,
    draft_xml: Vec<u8>,
    /// The version of the page file at the removal.
    last_version: Option<String>,
    /// The draft after the cleanup, or `None` when the page then had no change.
    cleaned_xml: Option<Vec<u8>>,
    /// The GUID of the removed release.
    guid: Option<String>,
    /// The public address of the removed release.
    address: Option<String>,
    /// Each link that the cleanup removed, with its position in the list.
    links: Vec<(usize, crate::feed::RemoteItem)>,
}

#[derive(Debug, Clone)]
struct ReleaseLinkCleanup {
    guid: Option<String>,
    address: Option<String>,
    drafts: Vec<LinkedDraftSnapshot>,
}

fn release_link_cleanup(
    collection: &Collection,
    release: FeedId,
) -> Result<ReleaseLinkCleanup, CollectionError> {
    let row = collection.feed(release)?;
    // The guid of the draft, or else of the row. A written release with no
    // draft also clears its links (ADR 0234 item 11).
    let draft_guid = collection
        .draft(release)?
        .and_then(|draft| Document::parse_bytes(&draft.draft_xml).ok())
        .and_then(|document| Feed::read(&document).ok())
        .and_then(|feed| feed.podcast_guid);
    let guid = draft_guid.or_else(|| row.podcast_guid.clone());
    let address = row.public_url;
    let library = collection
        .library_root()?
        .and_then(|root| crate::library::Library::open(root).ok());
    let mut drafts = Vec::new();
    for publisher in collection
        .feeds()?
        .into_iter()
        .filter(|feed| feed.medium.as_deref() == Some("publisher"))
    {
        let Some(publisher_draft) = collection.draft(publisher.id)? else {
            continue;
        };
        let Ok(document) = Document::parse_bytes(&publisher_draft.draft_xml) else {
            continue;
        };
        let Ok(publisher_feed) = Feed::read(&document) else {
            continue;
        };
        let links = publisher_feed
            .remote_items
            .into_iter()
            .enumerate()
            .filter(|(_, item)| remote_item_names(&item.value, guid.as_deref(), address.as_deref()))
            .map(|(index, item)| (index, item.value))
            .collect::<Vec<_>>();
        let written_lists = crate::pipeline::written_copy(collection, library.as_ref(), &publisher)
            .is_some_and(|feed| {
                feed.remote_items
                    .iter()
                    .any(|item| remote_item_names(&item.value, guid.as_deref(), address.as_deref()))
            });
        if !links.is_empty() && !written_lists {
            drafts.push(LinkedDraftSnapshot {
                id: publisher.id,
                base_version: publisher_draft
                    .base_version
                    .map(|version| version.to_string()),
                base_xml: publisher_draft.base_xml,
                draft_xml: publisher_draft.draft_xml,
                last_version: publisher.last_version.as_ref().map(ToString::to_string),
                cleaned_xml: None,
                guid: guid.clone(),
                address: address.clone(),
                links,
            });
        }
    }
    Ok(ReleaseLinkCleanup {
        guid,
        address,
        drafts,
    })
}

fn remote_item_names(
    item: &crate::feed::RemoteItem,
    guid: Option<&str>,
    address: Option<&str>,
) -> bool {
    match item.feed_guid.as_deref() {
        Some(item_guid) => guid == Some(item_guid),
        None => item.feed_url.as_deref().is_some() && item.feed_url.as_deref() == address,
    }
}

fn cleanup_release_links(
    collection: &Collection,
    cleanup: &mut ReleaseLinkCleanup,
) -> Result<(), CollectionError> {
    for snapshot in &mut cleanup.drafts {
        let draft = crate::pipeline::edit_draft(collection, snapshot.id, |feed| {
            feed.remote_items.retain(|item| {
                !remote_item_names(
                    &item.value,
                    cleanup.guid.as_deref(),
                    cleanup.address.as_deref(),
                )
            });
        })
        .map_err(|error| CollectionError::invalid(error.to_string()))?;
        let changed = crate::pipeline::draft_changed_except_build_date(collection, snapshot.id)
            .map_err(|error| CollectionError::invalid(error.to_string()))?;
        if changed {
            snapshot.cleaned_xml = Some(draft.draft_xml);
        } else {
            collection.delete_draft(snapshot.id)?;
        }
    }
    Ok(())
}

/// Tell if removing a feed would delete a pending file or host operation.
///
/// # Errors
///
/// Gives the SQLite error when the collection cannot read the pending rows.
pub fn feed_has_pending_removal(
    collection: &Collection,
    id: FeedId,
) -> Result<bool, CollectionError> {
    for (table, key) in [
        ("draft_files", "feed_id"),
        ("audio_replacements", "feed_id"),
        ("draft_operations", "feed_id"),
        ("draft_feed_moves", "feed_id"),
        ("draft_feed_deletes", "feed_id"),
        ("feed_host_deletes", "feed_id"),
    ] {
        if !table_exists(collection.db(), table)? {
            continue;
        }
        let count: i64 = collection.db().query_row(
            &format!("SELECT COUNT(*) FROM {table} WHERE {key} = ?1"),
            [id.0],
            |row| row.get(0),
        )?;
        if count > 0 {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Restore the last person or feed removal.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::Invalid`] when no delete can be undone.
pub fn undo_delete(collection: &Collection) -> Result<(), CollectionError> {
    let tx = collection.db().unchecked_transaction()?;
    let (operation, text): (String, String) = tx
        .query_row(
            "SELECT operation, snapshot FROM delete_undo WHERE id = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .ok_or_else(|| CollectionError::invalid(text::message("error-no-removal", &[])))?;
    let snapshot =
        serde_json::from_str(&text).map_err(|error| CollectionError::invalid(error.to_string()))?;
    match operation.as_str() {
        "person" => restore_delete_snapshot(&tx, PERSON_DELETE_TABLES, &snapshot)?,
        "feed" => {
            restore_delete_snapshot(&tx, FEED_DELETE_TABLES, &snapshot)?;
            restore_linked_drafts(collection, &snapshot)?;
        }
        _ => return Err(CollectionError::invalid("invalid delete undo operation")),
    }
    tx.execute("DELETE FROM delete_undo WHERE id = 1", [])?;
    tx.commit()?;
    Ok(())
}

fn restore_linked_drafts(
    collection: &Collection,
    snapshot: &serde_json::Value,
) -> Result<(), CollectionError> {
    let Some(rows) = snapshot.get("linked_drafts") else {
        return Ok(());
    };
    let drafts: Vec<LinkedDraftSnapshot> = serde_json::from_value(rows.clone())
        .map_err(|error| CollectionError::invalid(error.to_string()))?;
    for saved in drafts {
        restore_linked_draft(collection, saved)?;
    }
    Ok(())
}

/// Put back the links that the removal of a release took from one page.
///
/// A page with no later change gets its full draft again. After a later change, the page gets
/// only the links, and the change stays (ADR 0375 item 13).
fn restore_linked_draft(
    collection: &Collection,
    saved: LinkedDraftSnapshot,
) -> Result<(), CollectionError> {
    let page = match collection.feed(saved.id) {
        Ok(page) => page,
        Err(error) if error.kind() == CollectionErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    let same_version = page
        .last_version
        .as_ref()
        .map(crate::connector::Version::as_str)
        == saved.last_version.as_deref();
    let current = collection.draft(saved.id)?;
    let same_draft = match (&current, &saved.cleaned_xml) {
        (Some(draft), Some(cleaned)) => {
            draft.draft_xml == *cleaned && draft.base_xml == saved.base_xml
        }
        (None, None) => true,
        _ => false,
    };
    let old = crate::collection::DraftRow {
        base_version: saved.base_version.map(crate::connector::Version::new),
        base_xml: saved.base_xml,
        draft_xml: saved.draft_xml,
    };
    if same_version && same_draft {
        return collection.save_draft(saved.id, &old);
    }
    if current.is_none() {
        // The user wrote the page or discarded its draft.
        let Some((base_version, base_xml)) = page_base(collection, &page, &old)? else {
            return collection.save_draft(saved.id, &old);
        };
        collection.save_draft(
            saved.id,
            &crate::collection::DraftRow {
                base_version,
                draft_xml: base_xml.clone(),
                base_xml,
            },
        )?;
    }
    let (guid, address) = (saved.guid.as_deref(), saved.address.as_deref());
    crate::pipeline::edit_draft(collection, saved.id, |feed| {
        for (index, link) in saved.links {
            let listed = feed.remote_items.iter().any(|item| {
                remote_item_names(&item.value, guid, address)
                    && item.value.item_guid == link.item_guid
            });
            if !listed {
                let index = index.min(feed.remote_items.len());
                feed.remote_items
                    .insert(index, crate::feed::Entry::new(link));
            }
        }
    })
    .map_err(|error| CollectionError::invalid(error.to_string()))?;
    Ok(())
}

/// The base version and the base bytes of a draft.
type DraftBase = (Option<crate::connector::Version>, Vec<u8>);

/// The version and the bytes that a new draft of `page` starts from.
///
/// The current file comes first. Without a copy of it, the draft starts from the last written
/// bytes or from the earlier base. Studio then finds the difference at the write, and Review
/// merges the page.
fn page_base(
    collection: &Collection,
    page: &crate::collection::FeedRow,
    old: &crate::collection::DraftRow,
) -> Result<Option<DraftBase>, CollectionError> {
    let earlier = (old.base_version.clone(), old.base_xml.clone());
    if earlier.0 == page.last_version {
        return Ok(Some(earlier).filter(|(_, bytes)| is_feed(bytes)));
    }
    let current = crate::pipeline::recorded_copy(collection, page)?
        .map(|bytes| (page.last_version.clone(), bytes));
    // The version of S3 and R2 is not a content version. A write accepts the content version
    // when the hosted bytes are the same.
    let written = collection
        .written_xml(page.id)?
        .map(|bytes| (Some(crate::digest::content_version(&bytes)), bytes));
    Ok([current, written, Some(earlier)]
        .into_iter()
        .flatten()
        .find(|(_, bytes)| is_feed(bytes)))
}

/// Tell if `bytes` are a feed that Studio can read.
fn is_feed(bytes: &[u8]) -> bool {
    Document::parse_bytes(bytes).is_ok_and(|document| Feed::read(&document).is_ok())
}

fn delete_undo_removal(
    collection: &Collection,
) -> Result<Option<crate::library::RemovedFolder>, CollectionError> {
    delete_undo_snapshot(collection)?
        .as_ref()
        .map(crate::library::RemovedFolder::from_snapshot)
        .transpose()
}

pub(crate) fn delete_undo_snapshot(
    collection: &Collection,
) -> Result<Option<serde_json::Value>, CollectionError> {
    let text: Option<String> = collection
        .db()
        .query_row("SELECT snapshot FROM delete_undo WHERE id = 1", [], |row| {
            row.get(0)
        })
        .optional()?;
    text.map(|text| {
        serde_json::from_str(&text).map_err(|error| CollectionError::invalid(error.to_string()))
    })
    .transpose()
}

/// The highest number of a step of the Catalog change set `id` in the delete undo record.
///
/// Gives 0 when no record has a step. Studio cannot restore rows of an unreadable record.
pub(crate) fn undo_record_catalog_step(collection: &Collection, id: i64) -> i64 {
    let Ok(Some(snapshot)) = delete_undo_snapshot(collection) else {
        return 0;
    };
    ["catalog_step_feeds", "catalog_step_kept_levels"]
        .iter()
        .filter_map(|table| {
            let entry = snapshot.get(*table)?;
            let columns = entry["columns"].as_array()?;
            let set = columns.iter().position(|name| name == "change_set_id")?;
            let step = columns.iter().position(|name| name == "step")?;
            entry["rows"]
                .as_array()?
                .iter()
                .filter(|row| row[set].as_i64() == Some(id))
                .filter_map(|row| row[step].as_i64())
                .max()
        })
        .max()
        .unwrap_or(0)
}

fn removal_for_cleanup(collection: &Collection) -> Option<crate::library::RemovedFolder> {
    delete_undo_removal(collection).unwrap_or_else(|error| {
        eprintln!("studio: Studio could not read the removed folder. It keeps the files: {error}");
        None
    })
}

fn finish_delete_folder(collection: &Collection, removed: Option<&crate::library::RemovedFolder>) {
    if let Some(removed) = removed
        && let Err(error) = crate::library::finish_removal(collection, removed)
    {
        eprintln!(
            "studio: Studio could not clean the removed folder {}. It keeps the remaining files: {error}",
            removed.folder
        );
    }
}

/// Remove a file host and the undo record of the last removal.
///
/// The record can refer to the file host (ADR 0375 item 13). The cleanup of the record keeps the
/// files of a library that overlaps a local file host. Thus Studio looks for an overlap while
/// the collection has the file host.
///
/// # Errors
///
/// Gives the errors of [`Collection::delete_connector`], or the SQLite error when the record
/// cannot be removed.
pub fn remove_connector(collection: &Collection, id: ConnectorId) -> Result<(), CollectionError> {
    let removed = match crate::library::overlaps_local_host(collection) {
        Ok(false) => removal_for_cleanup(collection),
        // Studio keeps the files when it cannot examine each file host.
        Ok(true) | Err(_) => None,
    };
    let tx = collection.db().unchecked_transaction()?;
    collection.delete_connector(id)?;
    tx.execute("DELETE FROM delete_undo", [])?;
    tx.commit()?;
    finish_delete_folder(collection, removed.as_ref());
    Ok(())
}

/// Remove the last delete undo record when its notice ends or another
/// immediate operation replaces it.
///
/// # Errors
///
/// Gives the SQLite error when the record cannot be removed.
pub fn clear_delete_undo(collection: &Collection) -> Result<bool, CollectionError> {
    let removed = removal_for_cleanup(collection);
    let exists = collection.db().query_row(
        "SELECT EXISTS(SELECT 1 FROM delete_undo WHERE id = 1)",
        [],
        |row| row.get(0),
    )?;
    collection
        .db()
        .execute("DELETE FROM delete_undo WHERE id = 1", [])?;
    finish_delete_folder(collection, removed.as_ref());
    Ok(exists)
}

// ---- The suggestions of a read-only page (ADR 0159 items 7 to 10) ----

/// A wallet of a page that the person does not have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PageWallet {
    /// The key in the form of the wallet sheet.
    pub key: RecipientKey,
    /// `node` or `lnaddress`.
    pub recipient_type: String,
    /// The name of the recipient, when the route gives one.
    pub name: Option<String>,
}

/// The values of one read-only page that differ from the person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PageSuggestion {
    /// The feed GUID of the page.
    pub feed_guid: String,
    /// The title of the link.
    pub title: String,
    /// The host of the feed address of the page.
    pub host: Option<String>,
    /// True when Music Index answered and does not know the feed.
    pub missing: bool,
    /// The image address, when it is new.
    pub picture: Option<String>,
    /// The website address, when it is new.
    pub website: Option<String>,
    /// The Nostr key, when it is new.
    pub npub: Option<String>,
    /// Each wallet whose name matches the person and that the person does not have.
    pub wallets: Vec<PageWallet>,
    /// Each other wallet that the person does not have.
    pub other_recipients: Vec<PageWallet>,
}

/// The changes of one person from the suggestions of its linked pages
/// (ADR 0170 items 2, 3 and 5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageSuggestionChanges {
    /// The person.
    pub person_id: PersonId,
    /// The name of the person, for the review sheet.
    pub name: String,
    /// Each new picture and its source.
    pub pictures: Vec<PersonValue>,
    /// Each new website and its source.
    pub websites: Vec<PersonValue>,
    /// Each new Nostr key.
    pub keys: Vec<String>,
    /// Each new wallet that matches the person (ADR 0159 item 13).
    pub wallets: Vec<WalletAdd>,
}

/// The changes of one person from the suggestions of its linked pages
/// (ADR 0170 items 2 and 3). The wallets that do not match stay out. The
/// first page with a picture or a website gives it.
#[must_use]
pub fn page_suggestion_changes(person: &Person, pages: &[PageSuggestion]) -> PageSuggestionChanges {
    let mut changes = PageSuggestionChanges {
        person_id: person.id,
        name: person.name.clone(),
        pictures: Vec::new(),
        websites: Vec::new(),
        keys: Vec::new(),
        wallets: Vec::new(),
    };
    for page in pages.iter().filter(|page| !page.missing) {
        let source = page.host.as_ref().map(|host| ValueSource {
            feed_guid: page.feed_guid.clone(),
            title: page.title.clone(),
            host: host.clone(),
        });
        if let Some(value) = &page.picture
            && !changes.pictures.iter().any(|item| item.value == *value)
        {
            changes.pictures.push(PersonValue {
                value: value.clone(),
                source: source.clone(),
                profile: None,
            });
        }
        if let Some(value) = &page.website
            && !changes.websites.iter().any(|item| item.value == *value)
        {
            changes.websites.push(PersonValue {
                value: value.clone(),
                source: source.clone(),
                profile: None,
            });
        }
        if let Some(npub) = &page.npub
            && !changes.keys.contains(npub)
        {
            changes.keys.push(npub.clone());
        }
        for wallet in &page.wallets {
            if !changes.wallets.iter().any(|item| item.key == wallet.key) {
                changes.wallets.push(WalletAdd {
                    key: wallet.key.clone(),
                    recipient_type: wallet.recipient_type.clone(),
                });
            }
        }
    }
    changes
}

/// The changes of each person that has a suggestion from its linked pages
/// (ADR 0170 item 5). `pages` holds the suggestions of each person.
#[must_use]
pub fn page_suggestion_changes_batch<S: BuildHasher>(
    people: &[Person],
    pages: &HashMap<PersonId, Vec<PageSuggestion>, S>,
) -> Vec<PageSuggestionChanges> {
    people
        .iter()
        .filter_map(|person| {
            let changes = page_suggestion_changes(person, pages.get(&person.id)?);
            (!changes.pictures.is_empty()
                || !changes.websites.is_empty()
                || !changes.keys.is_empty()
                || !changes.wallets.is_empty())
            .then_some(changes)
        })
        .collect()
}

/// Save the changes of the people that the user selected in the review
/// sheet (ADR 0170 item 6). Each change goes through the save of a person,
/// so it changes no feed and no change set. A new picture or website
/// replaces the old value, and the keys and the wallets are added.
///
/// # Errors
///
/// A person that does not exist, or an error of the collection. The people
/// before the error stay saved.
pub fn save_page_suggestion_changes(
    collection: &Collection,
    changes: &[PageSuggestionChanges],
) -> Result<(), CollectionError> {
    for change in changes {
        let current = person(collection, change.person_id)?;
        let mut pictures = current.pictures.clone();
        for value in &change.pictures {
            if !pictures.iter().any(|item| item.value == value.value) {
                pictures.push(value.clone());
            }
        }
        let mut websites = current.websites.clone();
        for value in &change.websites {
            if !websites.iter().any(|item| item.value == value.value) {
                websites.push(value.clone());
            }
        }
        let save = PersonSave {
            pictures: Some(pictures),
            websites: Some(websites),
            wallets: change.wallets.clone(),
            keys: change.keys.clone(),
            ..PersonSave::default()
        };
        save_person(collection, change.person_id, &save)?;
    }
    Ok(())
}

/// Whether the recipient of a page wallet is the person (ADR 0159 item 13):
/// its name is the name of the person, a credit name of the person or the
/// title of the page. The test ignores case, spaces and punctuation. A
/// recipient with no name does not match.
pub(crate) fn page_wallet_matches(person: &Person, title: &str, name: Option<&str>) -> bool {
    let key = |name: &str| norm_name(name).replace(' ', "");
    let Some(name) = name.map(key).filter(|n| !n.is_empty()) else {
        return false;
    };
    [person.name.as_str(), title]
        .into_iter()
        .chain(
            person
                .credit_names
                .iter()
                .map(|credit| credit.name.as_str()),
        )
        .any(|candidate| key(candidate) == name)
}

/// Compare one read-only page with a person (ADR 0159 items 8 and 9).
/// `values` is `None` when Music Index does not know the feed. The function
/// makes no request and reads no collection. A route is a wallet of the
/// person when one of its addresses is in a wallet of the person, as the
/// check of the default address compares it, with `lookups`.
#[must_use]
pub fn page_suggestions<S: BuildHasher>(
    person: &Person,
    page: &PersonPage,
    values: Option<&PublisherValues>,
    lookups: &HashMap<String, Lookup, S>,
) -> PageSuggestion {
    let mut suggestion = PageSuggestion {
        feed_guid: page.feed_guid.clone(),
        title: page.title.clone(),
        host: values
            .and_then(|v| v.feed_url.as_deref())
            .and_then(feed_host),
        missing: values.is_none(),
        picture: None,
        website: None,
        npub: None,
        wallets: Vec::new(),
        other_recipients: Vec::new(),
    };
    let Some(values) = values else {
        return suggestion;
    };
    let new_text = |value: &Option<String>, have: &str| {
        value
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty() && *v != have.trim())
            .map(str::to_owned)
    };
    suggestion.picture = new_text(&values.image_url, "")
        .filter(|value| !person.pictures.iter().any(|item| item.value == *value));
    suggestion.website = new_text(&values.website, "")
        .filter(|value| !person.websites.iter().any(|item| item.value == *value));
    suggestion.npub = values
        .npub
        .as_deref()
        .map(|n| n.trim().to_lowercase())
        .filter(|n| !n.is_empty() && !person.keys.iter().any(|k| k.npub.to_lowercase() == *n));
    for route in values.routes.iter().filter(|r| is_channel_route(r)) {
        let Some(key) = save_key_of(route) else {
            continue;
        };
        if is_member(person, &key, lookups)
            || suggestion
                .wallets
                .iter()
                .chain(&suggestion.other_recipients)
                .any(|wallet| wallet.key == key)
        {
            continue;
        }
        let wallet = PageWallet {
            key,
            recipient_type: route.recipient_type.clone().unwrap_or_default(),
            name: route.name.clone(),
        };
        if page_wallet_matches(person, &page.title, wallet.name.as_deref()) {
            suggestion.wallets.push(wallet);
        } else {
            suggestion.other_recipients.push(wallet);
        }
    }
    suggestion
}

fn feed_host(feed_url: &str) -> Option<String> {
    url::Url::parse(feed_url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
}

// ---- The Lightning address of a profile (ADR 0203 items 23 to 25) ----

/// Dismiss the Lightning address of a profile for `person` (the button
/// "Dismiss", ADR 0203 item 24). [`profile_addresses`] then leaves it out.
/// The address is kept in lowercase. A second dismissal changes nothing.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::Invalid`] for an empty address, a missing
/// person error for an unknown person, and a [`CollectionError`] when
/// SQLite fails.
pub fn dismiss_profile_address(
    collection: &Collection,
    person: PersonId,
    address: &str,
) -> Result<(), CollectionError> {
    let address = address.trim().to_lowercase();
    if address.is_empty() {
        return Err(CollectionError::invalid(text::message(
            "error-address-empty",
            &[],
        )));
    }
    let exists: bool = collection.db().query_row(
        "SELECT EXISTS (SELECT 1 FROM people WHERE id = ?1)",
        [person.0],
        |r| r.get(0),
    )?;
    if !exists {
        return Err(missing(person));
    }
    collection.db().execute(
        "INSERT OR IGNORE INTO person_address_dismissals (person_id, address, dismissed_at)
         VALUES (?1, ?2, ?3)",
        params![person.0, address, now()],
    )?;
    Ok(())
}

/// The Lightning addresses that the user dismissed for `person`, in
/// lowercase.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn dismissed_profile_addresses(
    collection: &Collection,
    person: PersonId,
) -> Result<HashSet<String>, CollectionError> {
    let mut statement = collection
        .db()
        .prepare("SELECT address FROM person_address_dismissals WHERE person_id = ?1")?;
    let rows = statement.query_map([person.0], |r| r.get::<_, String>(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// The Lightning address in the profile of a key of a person, with a
/// keysend lookup that gives a wallet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProfileAddress {
    /// The Lightning address, in lowercase.
    pub address: String,
    /// The key, as `npub`, whose profile gave the address.
    pub npub: String,
    /// The key of the wallet that the lookup gives.
    pub wallet: RecipientKey,
    /// True when `wallet` is the wallet key of a wallet of the person.
    pub in_person_wallet: bool,
}

/// The Lightning addresses of the Nostr keys of `person` that can be
/// added to a wallet (ADR 0203 items 23 to 25).
///
/// The function reads the `lud16` of the newest kind 0 of each key. It
/// leaves out an address in `dismissed` and an address that is a member of
/// a wallet of the person already. It requests the keysend data of each other address and gives
/// only an address with a `Found` result. It keeps no lookup, so the
/// collection has no lookup of a suggestion that the user did not add
/// (ADR 0097 item 3). Each request follows `policy` (ADR 0057).
// The dismissed addresses come in as their own set, so that no keysend
// request goes to an address that the user refused.
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn profile_addresses<S: BuildHasher, T: BuildHasher>(
    web: &Web,
    policy: &NetPolicy,
    relays: &[String],
    scheme: &str,
    limit: Duration,
    person: &Person,
    lookups: &HashMap<String, Lookup, S>,
    dismissed: &HashSet<String, T>,
) -> Vec<ProfileAddress> {
    let npubs: Vec<String> = person.keys.iter().map(|k| k.npub.clone()).collect();
    let wanted: Vec<(String, String)> =
        profiles::lightning_addresses_by_key(relays, policy, limit, &npubs)
            .into_iter()
            .filter(|(_, address)| !dismissed.contains(&address.trim().to_lowercase()))
            .filter(|(_, address)| {
                let key = RecipientKey {
                    address: address.clone(),
                    custom_key: None,
                    custom_value: None,
                };
                !is_member(person, &key, lookups)
            })
            .collect();
    let results: Vec<(&String, &String, LookupResult)> = thread::scope(|scope| {
        let handles: Vec<_> = wanted
            .iter()
            .map(|(npub, address)| {
                scope.spawn(move || {
                    let web = web.clone();
                    let scheme = scheme.to_owned();
                    let text = address.clone();
                    let result = profiles::within(keysend::LOOKUP_LIMIT, move || {
                        keysend::request(&web, &scheme, &text)
                    })
                    .unwrap_or(LookupResult::Failed);
                    (address, npub, result)
                })
            })
            .collect();
        handles
            .into_iter()
            .filter_map(|handle| handle.join().ok())
            .collect()
    });
    let owned: HashSet<(String, String, String)> = person
        .wallets
        .iter()
        .map(|w| parts(&keysend::wallet_key(&w.key, lookups)))
        .collect();
    results
        .into_iter()
        .filter_map(|(address, npub, result)| {
            let LookupResult::Found {
                pubkey,
                custom_key,
                custom_value,
            } = result
            else {
                return None;
            };
            let wallet = RecipientKey {
                address: pubkey,
                custom_key,
                custom_value,
            };
            Some(ProfileAddress {
                address: address.clone(),
                npub: npub.clone(),
                in_person_wallet: owned.contains(&parts(&wallet)),
                wallet,
            })
        })
        .collect()
}

// ---- The picture and the information address (ADR 0113) ----

/// The source of a suggested value (ADR 0113 item 2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DetailSource {
    /// The newest kind 0 of a key of the person.
    Profile {
        /// The key, as `npub`.
        npub: String,
    },
    /// The credits of the person in the feeds.
    Credit {
        /// The feeds, from low to high.
        feed_ids: Vec<FeedId>,
    },
    /// A publisher feed of which the person is a member.
    Member {
        /// The publisher feed.
        feed_id: FeedId,
    },
}

/// A suggested value with each source that gives it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DetailSuggestion {
    /// An `http` or `https` address.
    pub value: String,
    /// The sources, in the sequence profile, credit, member.
    pub sources: Vec<DetailSource>,
}

/// The suggestions for the picture and for the information address.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct DetailSuggestions {
    /// The suggestions for the picture address.
    pub img: Vec<DetailSuggestion>,
    /// The suggestions for the information address.
    pub href: Vec<DetailSuggestion>,
}

/// The image and the link of a publisher feed, from the last read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberFeed {
    /// The publisher feed.
    pub id: FeedId,
    /// The image of the feed.
    pub image: Option<String>,
    /// The `link` of the feed.
    pub link: Option<String>,
}

/// The values of one field, by source, before they join.
#[derive(Default)]
struct DetailValues {
    profile: Vec<(String, String)>,
    credit: Vec<(i64, String)>,
    member: Vec<(FeedId, String)>,
}

fn is_web_value(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.starts_with("https://") || lower.starts_with("http://")
}

/// The sources of one value, before they become [`DetailSource`] items.
#[derive(Default)]
struct Joined {
    profile: Vec<String>,
    credit: BTreeSet<i64>,
    member: Vec<FeedId>,
}

/// The entry of `value` in `joined`, or `None` when the value is empty, is
/// `current` or is not an `http` or `https` address.
fn slot<'a>(
    joined: &'a mut HashMap<String, Joined>,
    order: &mut Vec<String>,
    current: &str,
    known: &[PersonValue],
    value: &str,
) -> Option<&'a mut Joined> {
    let value = value.trim();
    if value.is_empty()
        || value == current
        || known.iter().any(|item| item.value == value)
        || !is_web_value(value)
    {
        return None;
    }
    if !joined.contains_key(value) {
        order.push(value.to_owned());
    }
    Some(joined.entry(value.to_owned()).or_default())
}

/// Join equal values, leave out `current` and sort (ADR 0113 items 3 and 4).
fn join_details(
    current: &str,
    known: &[PersonValue],
    values: DetailValues,
) -> Vec<DetailSuggestion> {
    let current = current.trim();
    let mut order: Vec<String> = Vec::new();
    let mut joined: HashMap<String, Joined> = HashMap::new();
    for (npub, value) in values.profile {
        if let Some(j) = slot(&mut joined, &mut order, current, known, &value)
            && !j.profile.contains(&npub)
        {
            j.profile.push(npub);
        }
    }
    for (feed, value) in values.credit {
        if let Some(j) = slot(&mut joined, &mut order, current, known, &value) {
            j.credit.insert(feed);
        }
    }
    for (feed, value) in values.member {
        if let Some(j) = slot(&mut joined, &mut order, current, known, &value)
            && !j.member.contains(&feed)
        {
            j.member.push(feed);
        }
    }
    let mut list: Vec<(usize, usize, DetailSuggestion)> = order
        .into_iter()
        .filter_map(|value| {
            let j = joined.remove(&value)?;
            let rank = if !j.profile.is_empty() {
                0
            } else if !j.credit.is_empty() {
                1
            } else {
                2
            };
            let count = j.credit.len();
            let mut sources: Vec<DetailSource> = j
                .profile
                .into_iter()
                .map(|npub| DetailSource::Profile { npub })
                .collect();
            if !j.credit.is_empty() {
                sources.push(DetailSource::Credit {
                    feed_ids: j.credit.into_iter().map(FeedId).collect(),
                });
            }
            sources.extend(
                j.member
                    .into_iter()
                    .map(|feed_id| DetailSource::Member { feed_id }),
            );
            Some((rank, count, DetailSuggestion { value, sources }))
        })
        .collect();
    // A stable sort keeps the first-seen sequence of equal keys.
    list.sort_by_key(|(rank, count, _)| (*rank, std::cmp::Reverse(*count)));
    list.into_iter().map(|(_, _, s)| s).collect()
}

/// The suggestions for the picture and the information address of a person
/// (ADR 0113). The credits follow ADR 0203 item 65, as [`check`] does.
/// `feeds` holds the publisher feeds. The function uses only those in
/// `person.members`. `profiles` holds the values that the caller read from
/// the relays. This function makes no request.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn detail_suggestions(
    collection: &Collection,
    person: &Person,
    feeds: &[MemberFeed],
    profiles: &[profiles::ProfileDetails],
) -> Result<DetailSuggestions, CollectionError> {
    let mut img = DetailValues::default();
    let mut href = DetailValues::default();
    let own_keys: HashSet<&str> = person.keys.iter().map(|k| k.npub.as_str()).collect();
    for details in profiles
        .iter()
        .filter(|d| own_keys.contains(d.npub.as_str()))
    {
        if let Some(value) = &details.picture {
            img.profile.push((details.npub.clone(), value.clone()));
        }
        if let Some(value) = &details.website {
            href.profile.push((details.npub.clone(), value.clone()));
        }
    }
    for row in person_credits(collection, person)? {
        img.credit.push((row.feed_id.0, row.img));
        href.credit.push((row.feed_id.0, row.href));
    }
    for feed in feeds.iter().filter(|f| person.members.contains(&f.id)) {
        if let Some(value) = &feed.image {
            img.member.push((feed.id, value.clone()));
        }
        if let Some(value) = &feed.link {
            href.member.push((feed.id, value.clone()));
        }
    }
    Ok(DetailSuggestions {
        img: join_details(&person.img, &person.pictures, img),
        href: join_details(&person.href, &person.websites, href),
    })
}

/// Add the Lightning address of a profile to a wallet of a person. The
/// function requests and stores the keysend lookup of `address`. With a
/// `Found` result, it links the wallet of the lookup with the type
/// `node` and the evidence `nostr`.
///
/// # Errors
///
/// Gives [`CollectionErrorKind::Invalid`] when the lookup gives no wallet,
/// [`CollectionErrorKind::Conflict`] when a different person has the wallet
/// and [`CollectionErrorKind::NotFound`] for an unknown person.
pub fn add_profile_address(
    collection: &Collection,
    web: &Web,
    scheme: &str,
    id: PersonId,
    address: &str,
) -> Result<i64, CollectionError> {
    check_person(collection.db(), id)?;
    let address = address.trim().to_lowercase();
    let lookups = keysend::refresh(collection, web, scheme, from_ref(&address), now())?;
    let key = lookups
        .get(&address)
        .and_then(Lookup::key)
        .ok_or_else(|| CollectionError::invalid(text::message("error-no-keysend", &[])))?;
    add_wallet(collection, id, &key, "node", LinkEvidence::Nostr)
}

// ---- The export (ADR 0203 items 34 and 35) ----

/// A feed of which a person is a member.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportMembership {
    /// The ID of the feed.
    pub feed_id: FeedId,
    /// The title, from the last read.
    pub title: Option<String>,
    /// `podcast:guid`, from the last read.
    pub podcast_guid: Option<String>,
}

/// A read-only link of a person to a page on Music Index (ADR 0159 item 12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportPage {
    /// The feed GUID of the page.
    pub feed_guid: String,
    /// The title of the page, from the time of the link.
    pub title: String,
    /// The Unix time of the link.
    pub linked_at: i64,
}

/// A Lightning address that a stored lookup gives for a wallet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportAddress {
    /// The Lightning address.
    pub address: String,
    /// Always `keysend`.
    pub evidence: &'static str,
    /// The Unix time of the lookup.
    pub checked_at: i64,
}

/// A wallet of a person, with the other addresses of the wallet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportWallet {
    /// The wallet as the user linked it.
    #[serde(flatten)]
    pub wallet: PersonWallet,
    /// Each Lightning address that the stored lookups give for the wallet.
    pub addresses: Vec<ExportAddress>,
}

/// A person in the export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportPerson {
    /// The ID.
    pub id: PersonId,
    /// The name.
    pub name: String,
    /// The nickname, or empty text.
    pub nickname: String,
    /// The usual role, as raw text.
    pub usual_role: String,
    /// The usual group for the usual role, as raw text.
    pub usual_group: String,
    /// The picture address, or empty text.
    pub img: String,
    /// The information address, or empty text.
    pub href: String,
    /// Picture values and their sources.
    pub pictures: Vec<PersonValue>,
    /// Website values and their sources.
    pub websites: Vec<PersonValue>,
    /// The default address that applies now ([`default_address`]).
    pub default_address: Option<RecipientKey>,
    /// The wallets, with the addresses of each wallet.
    pub wallets: Vec<ExportWallet>,
    /// The Nostr keys.
    pub keys: Vec<PersonKey>,
    /// The credit names.
    pub credit_names: Vec<CreditName>,
    /// The support links.
    pub support_links: Vec<SupportLink>,
    /// The publisher feeds of the person, with their titles.
    pub memberships: Vec<ExportMembership>,
    /// The read-only links to pages on Music Index (ADR 0159 item 12).
    pub pages: Vec<ExportPage>,
}

/// The export of the people (ADR 0203 items 34 and 35).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PeopleExport {
    /// Always `studio-people`.
    pub format: &'static str,
    /// The version of the format.
    pub version: u32,
    /// The Unix time of the export.
    pub exported_at: i64,
    /// Each person, A to Z.
    pub people: Vec<ExportPerson>,
}

/// The export of each person with each link, its evidence and its time.
/// The tables of the people hold no secret, so the export holds none.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn export<S: BuildHasher>(
    collection: &Collection,
    lookups: &HashMap<String, Lookup, S>,
) -> Result<PeopleExport, CollectionError> {
    let mut list = Vec::new();
    for person in people(collection)? {
        let wallets = person
            .wallets
            .iter()
            .map(|wallet| {
                let (key, members) = keysend::wallet_of(&wallet.key, lookups);
                let addresses = members
                    .iter()
                    .filter(|m| m.parts() != wallet.key.parts() && m.parts() != key.parts())
                    .filter_map(|m| lookups.get(&m.address.trim().to_lowercase()))
                    .map(|lookup| ExportAddress {
                        address: lookup.address.clone(),
                        evidence: "keysend",
                        checked_at: lookup.checked_at,
                    })
                    .collect();
                ExportWallet {
                    wallet: wallet.clone(),
                    addresses,
                }
            })
            .collect();
        let mut memberships = Vec::new();
        for feed in &person.members {
            let row = collection.feed(*feed)?;
            memberships.push(ExportMembership {
                feed_id: row.id,
                title: row.title,
                podcast_guid: row.podcast_guid,
            });
        }
        let mut pages = collection
            .db()
            .prepare(
                "SELECT feed_guid, title, created_at FROM person_pages WHERE person_id = ?1
                 ORDER BY feed_guid",
            )?
            .query_map([person.id.0], |r| {
                Ok(ExportPage {
                    feed_guid: r.get(0)?,
                    title: r.get(1)?,
                    linked_at: r.get(2)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        pages.sort_by_cached_key(|page| name_order_key(&page.title));
        list.push(ExportPerson {
            id: person.id,
            default_address: default_address(&person, lookups),
            name: person.name,
            nickname: person.nickname,
            usual_role: person.usual_role,
            usual_group: person.usual_group,
            img: person.img,
            href: person.href,
            pictures: person.pictures,
            websites: person.websites,
            wallets,
            keys: person.keys,
            credit_names: person.credit_names,
            support_links: person.support_links,
            memberships,
            pages,
        });
    }
    Ok(PeopleExport {
        format: "studio-people",
        version: 1,
        exported_at: now(),
        people: list,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connector::Version;
    use crate::feed::Feed;
    use crate::keysend::LookupStatus;
    use crate::xml::Document;

    fn key(address: &str) -> RecipientKey {
        RecipientKey {
            address: address.into(),
            custom_key: None,
            custom_value: None,
        }
    }

    fn fields(name: &str) -> PersonFields {
        PersonFields {
            name: name.into(),
            ..PersonFields::default()
        }
    }

    #[test]
    fn the_people_list_sorts_by_the_order_key_of_musicindex_search() {
        // musicindex ADR 0053 R-LIST-12 item 1. `musicindex-search` owns the
        // key. Do not write a sort key in Studio.
        let collection = Collection::open_in_memory().unwrap();
        for name in [
            "Zed", "track 10", "Østein", "Émile", "track 2", "Olaf", "emil",
        ] {
            add_person(&collection, &fields(name)).unwrap();
        }
        let names: Vec<String> = people(&collection)
            .unwrap()
            .into_iter()
            .map(|person| person.name)
            .collect();
        let place = |name: &str| names.iter().position(|n| n == name).unwrap();
        // A letter with a mark sorts with its plain letter.
        assert!(place("emil") < place("Émile"));
        assert!(place("Émile") < place("Olaf"));
        assert!(place("Olaf") < place("Østein"));
        assert!(place("Østein") < place("Zed"));
        // A number in a name sorts as a number.
        assert!(place("track 2") < place("track 10"));

        // The credit names of a person have the same sequence.
        let id = add_person(&collection, &fields("Ann")).unwrap();
        for name in ["Zed", "Take 10", "Émile", "Take 2"] {
            add_credit_name(&collection, id, name, "").unwrap();
        }
        let credits: Vec<String> = person(&collection, id)
            .unwrap()
            .credit_names
            .into_iter()
            .map(|credit| credit.name)
            .filter(|name| name != "Ann")
            .collect();
        assert_eq!(credits, ["Émile", "Take 2", "Take 10", "Zed"]);
    }

    #[test]
    fn page_markers_match_normal_names_and_become_linked_pages() {
        use crate::collection::PublisherRole;

        let collection = Collection::open_in_memory().unwrap();
        let id = add_person(&collection, &fields("Middle Season")).unwrap();
        publisher(&collection, 1);
        collection
            .db()
            .execute(
                "UPDATE feeds SET title = '  MIDDLE   season ' WHERE id = 1",
                [],
            )
            .unwrap();
        collection
            .set_publisher_roles(
                FeedId(1),
                &[PublisherRole::Artist, PublisherRole::Label],
                true,
            )
            .unwrap();
        let before = person(&collection, id).unwrap();
        let markers = page_markers(&collection, &before, Language::En).unwrap();
        assert!(
            matches!(&markers[..], [PageMarker::LinkIt { feed_id: FeedId(1), text }, PageMarker::NoPersonFeed { .. }] if text == "  MIDDLE   season  has an artist page. Link It")
        );
        assert_eq!(before.members, Vec::<FeedId>::new());
        add_member(&collection, id, FeedId(1)).unwrap();
        let markers =
            page_markers(&collection, &person(&collection, id).unwrap(), Language::En).unwrap();
        assert!(
            matches!(&markers[..], [PageMarker::Page { feed_id: FeedId(1), role: Some(PublisherRole::Artist), text }] if text == "Artist page:   MIDDLE   season ")
        );
    }

    #[test]
    fn page_markers_keep_no_person_feed_with_a_proposed_link() {
        use crate::collection::PublisherRole;

        let collection = Collection::open_in_memory().unwrap();
        let id = add_person(
            &collection,
            &PersonFields {
                name: "Ann".into(),
                nickname: "Our Label".into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
        assert_eq!(
            page_markers(&collection, &person(&collection, id).unwrap(), Language::En).unwrap(),
            vec![PageMarker::NoPersonFeed {
                text: "No person feed".into()
            }]
        );
        publisher(&collection, 1);
        collection
            .db()
            .execute("UPDATE feeds SET title = 'OUR  LABEL' WHERE id = 1", [])
            .unwrap();
        collection
            .set_publisher_roles(FeedId(1), &[PublisherRole::Label], true)
            .unwrap();
        let markers =
            page_markers(&collection, &person(&collection, id).unwrap(), Language::En).unwrap();
        assert!(
            matches!(&markers[..], [PageMarker::LinkIt { text, .. }, PageMarker::NoPersonFeed { .. }] if text == "OUR  LABEL has a label page. Link It")
        );
        add_member(&collection, id, FeedId(1)).unwrap();
        let markers =
            page_markers(&collection, &person(&collection, id).unwrap(), Language::En).unwrap();
        assert!(matches!(
            &markers[..],
            [PageMarker::Page {
                role: Some(PublisherRole::Label),
                ..
            }]
        ));
        let other = add_person(&collection, &fields("Other")).unwrap();
        assert!(matches!(
            &page_markers(
                &collection,
                &person(&collection, other).unwrap(),
                Language::En
            )
            .unwrap()[..],
            [PageMarker::NoPersonFeed { .. }]
        ));
    }

    #[test]
    fn a_person_saves_and_loads_a_nickname_and_defaults_to_empty() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let save: PersonSave = serde_json::from_value(serde_json::json!({
            "fields": { "name": "Ann", "nickname": "  Annie  " }
        }))
        .unwrap();
        save_person(&collection, ann, &save).unwrap();
        assert_eq!(
            person(&collection, ann).unwrap().nickname,
            "Annie",
            "ADR 0182 item 12: saving a person must trim and load its nickname."
        );

        let body: PersonSave = serde_json::from_value(serde_json::json!({
            "fields": { "name": "Bea" }
        }))
        .unwrap();
        let bea = add_person(&collection, &fields("Bea")).unwrap();
        save_person(&collection, bea, &body).unwrap();
        assert_eq!(
            person(&collection, bea).unwrap().nickname,
            "",
            "ADR 0182 item 12: a person without a nickname must keep an empty nickname."
        );
    }

    /// A lookup that gives the node `node` for the address `address`.
    fn found(collection: &Collection, address: &str, node: &str) {
        collection
            .set_keysend_lookup(&Lookup {
                address: address.into(),
                pubkey: Some(node.into()),
                custom_key: None,
                custom_value: None,
                status: LookupStatus::Found,
                checked_at: 1,
            })
            .unwrap();
    }

    #[test]
    fn identity_prefers_the_npub_then_the_normal_name() {
        assert_eq!(
            Identity::of(" Ann ", " NPUB1abc "),
            Some(Identity::Npub("npub1abc".into()))
        );
        assert_eq!(
            Identity::of("  Mary   KATE ", ""),
            Some(Identity::Name("mary kate".into()))
        );
        assert_eq!(Identity::of("   ", ""), None);
        assert_eq!(Identity::of("Ann", "").unwrap().key(), "name:ann");
    }

    #[test]
    fn a_name_of_only_spaces_is_refused() {
        let collection = Collection::open_in_memory().unwrap();
        let error = add_person(&collection, &fields("   ")).unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::Invalid);
        let id = add_person(&collection, &fields(" Ann ")).unwrap();
        assert_eq!(person(&collection, id).unwrap().name, "Ann");
        let error = change_person(&collection, id, &fields(" ")).unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::Invalid);
        assert_eq!(
            person(&collection, PersonId(99)).unwrap_err().kind(),
            CollectionErrorKind::NotFound
        );
    }

    #[test]
    fn people_are_in_the_sequence_of_their_normal_names() {
        let collection = Collection::open_in_memory().unwrap();
        add_person(&collection, &fields("bob")).unwrap();
        add_person(&collection, &fields("Ann")).unwrap();
        add_person(&collection, &fields("  ANN ")).unwrap();
        let names: Vec<(String, i64)> = people(&collection)
            .unwrap()
            .into_iter()
            .map(|p| (p.name, p.id.0))
            .collect();
        assert_eq!(
            names,
            [("Ann".into(), 2), ("ANN".into(), 3), ("bob".into(), 1)]
        );
    }

    #[test]
    fn a_person_gives_the_time_when_the_user_added_it() {
        let collection = Collection::open_in_memory().unwrap();
        let before = now();
        let id = add_person(&collection, &fields("Ann")).unwrap();
        collection
            .db()
            .execute("UPDATE people SET created_at = 1234 WHERE id = ?1", [id.0])
            .unwrap();
        let added = add_person(&collection, &fields("Bob")).unwrap();
        let list = people(&collection).unwrap();
        assert_eq!(list[0].created_at, 1234);
        let bob = list.iter().find(|p| p.id == added).unwrap();
        assert!(bob.created_at >= before);
    }

    #[test]
    fn a_credit_name_counts_matching_names_with_or_without_a_key() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "composer", "", "npub1ann");
        credit(&collection, 1, "Ann", "guitarist", "", "npub1ann");
        credit(&collection, 2, "Annie", "", "", "npub1ann");
        credit(&collection, 3, "Ann", "mixer", "", "");
        credit(
            &collection,
            4,
            "Ann",
            "writer",
            "https://credit.example",
            "",
        );
        let id = add_person(&collection, &fields("Ann")).unwrap();
        let keyed = add_credit_name(&collection, id, "Ann", "npub1ann").unwrap();
        let unused = add_credit_name(&collection, id, "Nobody", "").unwrap();
        let uses = credit_name_uses(&collection, &person(&collection, id).unwrap()).unwrap();
        assert_eq!(
            uses,
            vec![
                CreditNameUse {
                    id: keyed,
                    feeds: 3,
                    credits: 4,
                    title: None,
                    roles: vec![
                        role("composer", ""),
                        role("guitarist", ""),
                        role("mixer", ""),
                        role("writer", "")
                    ]
                },
                CreditNameUse {
                    id: unused,
                    feeds: 0,
                    credits: 0,
                    title: None,
                    roles: vec![]
                },
            ],
            "ADR 0279 item 1: count a same-name credit even when its href differs."
        );
    }

    #[test]
    fn uses_credits_the_person_name_without_a_credit_name_or_key() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "composer", "", "");
        credit(&collection, 2, "  ANN  ", "guitarist", "", "");
        let id = add_person(&collection, &fields("Ann")).unwrap();
        let person = person(&collection, id).unwrap();

        let uses = uses(&collection, &person, &HashMap::new()).unwrap();

        assert_eq!(
            uses.credited,
            vec![FeedId(1), FeedId(2)],
            "Finding 98: use person_normal_names in people::uses."
        );
    }

    #[test]
    fn credit_roles_are_unique_case_insensitive_and_in_role_list_order() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "Editor", "", "");
        credit(&collection, 1, "Ann", "not a listed role", "", "");
        credit(&collection, 2, "Ann", " editor ", "", "");
        credit(&collection, 2, "Ann", "Vocalist", "", "");
        let id = add_person(&collection, &fields("Ann")).unwrap();
        add_credit_name(&collection, id, "Ann", "").unwrap();

        assert_eq!(
            credit_roles(&collection, &person(&collection, id).unwrap()).unwrap(),
            [
                CreditRole {
                    role: "Vocalist".to_owned(),
                    group: "Music".to_owned(),
                },
                CreditRole {
                    role: "Editor".to_owned(),
                    group: "Writing".to_owned(),
                },
                CreditRole {
                    role: "Editor".to_owned(),
                    group: "Video Post-Production".to_owned(),
                },
            ],
            "ADR 0294 items 10 and 11: return each listed pair once in role-list order, ignoring case and unknown roles. Match credits to roles::groups()."
        );
    }

    #[test]
    fn a_credit_role_with_a_group_gives_only_that_pair() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "Editor", "", "");
        collection
            .db()
            .execute("UPDATE feed_credits SET grp = 'video-post-production'", [])
            .unwrap();
        let id = add_person(&collection, &fields("Ann")).unwrap();
        assert_eq!(
            credit_roles(&collection, &person(&collection, id).unwrap()).unwrap(),
            [CreditRole {
                role: "Editor".to_owned(),
                group: "Video Post-Production".to_owned(),
            }],
            "ADR 0294 item 10 and musicindex ADR 0162 R-LANG-10 item 4: a credit with a group gives only its own pair. Use roles::find_group in credit_roles."
        );
    }

    #[test]
    fn add_credit_name_stores_its_key_on_the_person_and_is_atomic() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let bob = add_person(&collection, &fields("Bob")).unwrap();
        let key_id = add_credit_name(&collection, ann, "", "npub1only").unwrap();
        assert_eq!(person(&collection, ann).unwrap().keys[0].id, key_id);
        assert_eq!(person(&collection, ann).unwrap().credit_names, []);
        let row = add_credit_name(&collection, ann, "Ann Lee", "npub1ann").unwrap();
        let saved = person(&collection, ann).unwrap();
        assert_eq!(saved.credit_names[0].id, row);
        assert_eq!(saved.keys.len(), 2);
        let other = add_credit_name(&collection, bob, "Shared", "").unwrap();
        let before = person(&collection, ann).unwrap();
        let error = add_credit_name(&collection, ann, "Shared", "npub1rollback").unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::Conflict);
        assert_eq!(person(&collection, ann).unwrap(), before);
        assert_eq!(person(&collection, bob).unwrap().credit_names[0].id, other);
        let error = add_credit_name(&collection, ann, " ", "").unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::Invalid);
        assert_eq!(person(&collection, ann).unwrap(), before);
    }

    #[test]
    fn name_and_key_use_counts_count_places() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "artist", "", "npub1ann");
        credit(&collection, 1, "Ann", "composer", "", "");
        let places = serde_json::to_string(&[CreditPlace::Channel]).unwrap();
        collection
            .db()
            .execute("UPDATE feed_credits SET places = ?1", [&places])
            .unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let key_id = add_key(&collection, ann, "npub1ann").unwrap();
        let name_id = add_credit_name(&collection, ann, "Ann", "").unwrap();
        let p = person(&collection, ann).unwrap();
        assert_eq!(credit_name_uses(&collection, &p).unwrap()[0].id, name_id);
        assert_eq!(credit_name_uses(&collection, &p).unwrap()[0].credits, 2);
        assert_eq!(
            key_uses(&collection, &p).unwrap(),
            [KeyUse {
                id: key_id,
                credits: 1
            }]
        );
        let found = uses(&collection, &p, &HashMap::new()).unwrap();
        assert_eq!(found.places[0].places[0].no_key, 1);
    }

    #[test]
    fn a_change_of_a_credit_name_keeps_its_keys() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let bob = add_person(&collection, &fields("Bob")).unwrap();
        add_key(&collection, ann, "npub1old").unwrap();
        let row = add_credit_name(&collection, ann, "Ann", "npub1old").unwrap();
        add_credit_name(&collection, bob, "Bob", "").unwrap();

        change_credit_name(&collection, ann, row, "Anna", "npub1new").unwrap();
        let p = person(&collection, ann).unwrap();
        assert_eq!(p.credit_names.len(), 1);
        assert_eq!(p.credit_names[0].name, "Anna", "ADR 0146 item 6");

        assert_eq!(
            p.keys.len(),
            2,
            "ADR 0276 item 5: keep the old key and add the new key"
        );
        assert_eq!(
            p.keys
                .iter()
                .map(|key| key.npub.as_str())
                .collect::<Vec<_>>(),
            ["npub1new", "npub1old"]
        );

        let same = change_credit_name(&collection, ann, row, "Bob", "");
        assert_eq!(same.unwrap_err().kind(), CollectionErrorKind::Conflict);
        let other = change_credit_name(&collection, bob, row, "Cy", "");
        assert_eq!(other.unwrap_err().kind(), CollectionErrorKind::NotFound);
    }

    #[test]
    fn a_change_of_a_support_link_keeps_its_row_and_checks_its_address() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let row = add_support_link(&collection, ann, "Tip", "https://a.example").unwrap();
        change_support_link(&collection, ann, row, "Tips", "https://b.example").unwrap();
        let p = person(&collection, ann).unwrap();
        assert_eq!(p.support_links[0].id, row);
        assert_eq!(p.support_links[0].label, "Tips", "ADR 0146 item 6");
        assert_eq!(p.support_links[0].url, "https://b.example");
        let bad = change_support_link(&collection, ann, row, "Tips", "ftp://b.example");
        assert_eq!(bad.unwrap_err().kind(), CollectionErrorKind::Invalid);
    }

    #[test]
    fn a_change_of_a_wallet_keeps_its_place_and_moves_the_default() {
        let collection = Collection::open_in_memory().unwrap();
        let lookups = HashMap::new();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let first =
            add_wallet(&collection, ann, &key("node-1"), "node", LinkEvidence::User).unwrap();
        add_wallet(&collection, ann, &key("node-2"), "node", LinkEvidence::User).unwrap();
        let effective =
            |collection: &Collection| default_address(&person(collection, ann).unwrap(), &lookups);

        // With no selected default, the first wallet stays the default by its place.
        change_wallet(&collection, ann, first, &key("ann@example.com"), "node").unwrap();
        let p = person(&collection, ann).unwrap();
        let rows: Vec<(String, String)> = p
            .wallets
            .iter()
            .map(|w| (w.key.address.clone(), w.recipient_type.clone()))
            .collect();
        assert_eq!(
            rows,
            vec![
                ("ann@example.com".to_owned(), "lnaddress".to_owned()),
                ("node-2".to_owned(), "node".to_owned()),
            ]
        );
        assert_eq!(effective(&collection), Some(key("ann@example.com")));

        // A selected default moves with its wallet.
        set_default_address(&collection, ann, Some(&key("node-2"))).unwrap();
        change_wallet(&collection, ann, p.wallets[1].id, &key("node-3"), "node").unwrap();
        assert_eq!(effective(&collection), Some(key("node-3")));

        // A wallet with no default leaves the default where it is.
        let p = person(&collection, ann).unwrap();
        change_wallet(&collection, ann, p.wallets[0].id, &key("node-4"), "node").unwrap();
        assert_eq!(effective(&collection), Some(key("node-3")));
    }

    #[test]
    fn a_change_of_a_wallet_refuses_the_wallet_of_a_different_person_and_changes_nothing() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let bob = add_person(&collection, &fields("Bob")).unwrap();
        let wallet =
            add_wallet(&collection, ann, &key("node-1"), "node", LinkEvidence::User).unwrap();
        add_wallet(&collection, bob, &key("node-2"), "node", LinkEvidence::User).unwrap();
        change_wallet(&collection, ann, wallet, &key("node-2"), "node").unwrap_err();
        assert_eq!(
            person(&collection, ann).unwrap().wallets[0].key,
            key("node-1")
        );
        change_wallet(&collection, ann, 9999, &key("node-9"), "node").unwrap_err();
    }

    #[test]
    fn a_wallet_takes_its_type_from_its_address() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        add_wallet(
            &collection,
            ann,
            &key("03abc"),
            "lnaddress",
            LinkEvidence::User,
        )
        .unwrap();
        add_wallet(
            &collection,
            ann,
            &key("ann@example.com"),
            "node",
            LinkEvidence::User,
        )
        .unwrap();
        // A row from before this rule keeps its text, and a read corrects it.
        collection
            .db()
            .execute(
                "INSERT INTO person_wallets
                     (person_id, address, custom_key, custom_value, recipient_type, position, evidence, linked_at)
                 VALUES (?1, '03old', '', '', 'lnaddress', 2, 'user', 0)",
                [ann.0],
            )
            .unwrap();
        let types: Vec<(String, String)> = person(&collection, ann)
            .unwrap()
            .wallets
            .into_iter()
            .map(|w| (w.key.address, w.recipient_type))
            .collect();
        assert_eq!(
            types,
            vec![
                ("03abc".to_owned(), "node".to_owned()),
                ("ann@example.com".to_owned(), "lnaddress".to_owned()),
                ("03old".to_owned(), "node".to_owned()),
            ]
        );
    }

    #[test]
    fn a_wallet_is_in_a_maximum_of_one_person() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let bob = add_person(&collection, &fields("Bob")).unwrap();
        add_wallet(&collection, ann, &key("node-1"), "node", LinkEvidence::User).unwrap();
        found(&collection, "ann@example.com", "node-1");
        // The lookup of the Lightning address gives the wallet key of Ann.
        let error = add_wallet(
            &collection,
            bob,
            &key("ann@example.com"),
            "lnaddress",
            LinkEvidence::User,
        )
        .unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::Conflict);
        let error =
            add_wallet(&collection, bob, &key("node-1"), "node", LinkEvidence::User).unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::Conflict);
        // A second key of the same wallet in the same person is permitted.
        add_wallet(
            &collection,
            ann,
            &key("ann@example.com"),
            "lnaddress",
            LinkEvidence::User,
        )
        .unwrap();
        let wallets = person(&collection, ann).unwrap().wallets;
        assert_eq!(wallets.len(), 2);
        assert_eq!((wallets[0].position, wallets[1].position), (0, 1));
        assert_eq!(person(&collection, bob).unwrap().wallets, Vec::new());
        let lookups = lookup_map(&collection).unwrap();
        assert_eq!(
            person_of_wallet(&collection, &key("ann@example.com"), &lookups).unwrap(),
            Some(ann)
        );
        assert_eq!(
            person_of_wallet(&collection, &key("other"), &lookups).unwrap(),
            None
        );
    }

    #[test]
    fn add_key_add_credit_name_and_add_member_refuse_the_wrong_cases() {
        let mut collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let bob = add_person(&collection, &fields("Bob")).unwrap();

        assert_eq!(
            add_key(&collection, ann, "xyz").unwrap_err().kind(),
            CollectionErrorKind::Invalid
        );
        let first = add_key(&collection, ann, " NPUB1abc ").unwrap();
        assert_eq!(add_key(&collection, ann, "npub1abc").unwrap(), first);
        assert_eq!(person(&collection, ann).unwrap().keys[0].npub, "npub1abc");
        assert_eq!(
            add_key(&collection, bob, "npub1abc").unwrap_err().kind(),
            CollectionErrorKind::Conflict
        );

        assert_eq!(
            add_credit_name(&collection, ann, "  ", "")
                .unwrap_err()
                .kind(),
            CollectionErrorKind::Invalid
        );
        add_credit_name(&collection, ann, "Ann  Lee", "").unwrap();
        assert_eq!(
            add_credit_name(&collection, bob, " ann lee ", "")
                .unwrap_err()
                .kind(),
            CollectionErrorKind::Conflict
        );
        // ADR 0279 item 1: an identity for a credit name ignores its website.
        assert_eq!(
            add_credit_name(&collection, bob, "Ann Lee", "")
                .unwrap_err()
                .kind(),
            CollectionErrorKind::Conflict
        );

        let album = collection.add_feed(None, None).unwrap();
        let publisher = collection.add_feed(None, None).unwrap();
        let doc = |medium: &str| {
            Document::parse(&format!(
                "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>A</title>\
                 <podcast:medium>{medium}</podcast:medium></channel></rss>"
            ))
            .unwrap()
        };
        collection
            .record_state(
                album,
                &Feed::read(&doc("music")).unwrap(),
                &Version::new("v1"),
            )
            .unwrap();
        collection
            .record_state(
                publisher,
                &Feed::read(&doc("publisher")).unwrap(),
                &Version::new("v1"),
            )
            .unwrap();
        assert_eq!(
            add_member(&collection, ann, album).unwrap_err().kind(),
            CollectionErrorKind::Invalid
        );
        assert_eq!(
            add_member(&collection, ann, FeedId(99)).unwrap_err().kind(),
            CollectionErrorKind::NotFound
        );
        add_member(&collection, ann, publisher).unwrap();
        add_member(&collection, ann, publisher).unwrap();
        assert_eq!(person(&collection, ann).unwrap().members, [publisher]);

        assert_eq!(
            add_support_link(&collection, ann, "Tip", "ftp://x")
                .unwrap_err()
                .kind(),
            CollectionErrorKind::Invalid
        );
        add_support_link(&collection, ann, "Tip", "https://tip.example").unwrap();
    }

    #[test]
    fn the_default_address_is_the_first_wallet_until_the_user_sets_one() {
        let collection = Collection::open_in_memory().unwrap();
        let lookups = HashMap::new();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        add_wallet(&collection, ann, &key("first"), "node", LinkEvidence::User).unwrap();
        let second =
            add_wallet(&collection, ann, &key("second"), "node", LinkEvidence::User).unwrap();
        let read = || person(&collection, ann).unwrap();
        assert_eq!(default_address(&read(), &lookups), Some(key("first")));

        assert_eq!(
            set_default_address(&collection, ann, Some(&key("other")))
                .unwrap_err()
                .kind(),
            CollectionErrorKind::Invalid
        );
        set_default_address(&collection, ann, Some(&key("second"))).unwrap();
        assert_eq!(default_address(&read(), &lookups), Some(key("second")));

        remove_wallet(&collection, ann, second).unwrap();
        assert_eq!(read().default_address, None);
        assert_eq!(default_address(&read(), &lookups), Some(key("first")));
        assert_eq!(
            remove_wallet(&collection, ann, second).unwrap_err().kind(),
            CollectionErrorKind::NotFound
        );
    }

    #[test]
    fn a_default_address_can_be_a_lightning_address_of_a_wallet() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        add_wallet(&collection, ann, &key("node-1"), "node", LinkEvidence::User).unwrap();
        found(&collection, "ann@example.com", "node-1");
        set_default_address(&collection, ann, Some(&key("ann@example.com"))).unwrap();
        let lookups = lookup_map(&collection).unwrap();
        assert_eq!(
            default_address(&person(&collection, ann).unwrap(), &lookups),
            Some(key("ann@example.com"))
        );
    }

    #[test]
    fn remove_person_removes_each_link_of_the_person() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        add_wallet(&collection, ann, &key("node-1"), "node", LinkEvidence::User).unwrap();
        add_key(&collection, ann, "npub1abc").unwrap();
        add_credit_name(&collection, ann, "Ann", "").unwrap();
        add_support_link(&collection, ann, "", "https://tip.example").unwrap();
        collection
            .db()
            .execute(
                "INSERT INTO feeds (id, medium, created_at) VALUES (7, 'publisher', 0)",
                [],
            )
            .unwrap();
        add_member(&collection, ann, FeedId(7)).unwrap();
        remove_person(&collection, ann).unwrap();
        for table in [
            "person_wallets",
            "person_keys",
            "person_credit_names",
            "person_support_links",
            "person_members",
        ] {
            let count: i64 = collection
                .db()
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
                .unwrap();
            assert_eq!(count, 0, "{table} must have no row.");
        }
        // The feed stays.
        assert_eq!(collection.feeds().unwrap().len(), 1);
    }

    #[test]
    fn save_recipient_gives_the_person_that_has_the_wallet() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        add_wallet(&collection, ann, &key("node-1"), "node", LinkEvidence::User).unwrap();
        found(&collection, "ann@example.com", "node-1");
        let recipient = Recipient {
            name: Some("Other name".into()),
            address: Some("ann@example.com".into()),
            ..Recipient::default()
        };
        assert_eq!(save_recipient(&collection, &recipient).unwrap(), ann);
        assert_eq!(person(&collection, ann).unwrap().name, "Ann");
        assert_eq!(people(&collection).unwrap().len(), 1);
        // A recipient with no name gives a person with its address as name.
        let nameless = Recipient {
            address: Some("zed".into()),
            ..Recipient::default()
        };
        let zed = save_recipient(&collection, &nameless).unwrap();
        assert_eq!(person(&collection, zed).unwrap().name, "zed");
    }

    fn feed(collection: &Collection, id: i64) {
        collection
            .db()
            .execute(
                "INSERT OR IGNORE INTO feeds (id, medium, created_at) VALUES (?1, 'music', 0)",
                [id],
            )
            .unwrap();
    }

    fn role(role: &str, group: &str) -> CreditRole {
        CreditRole {
            role: role.to_owned(),
            group: group.to_owned(),
        }
    }

    fn credit(
        collection: &Collection,
        feed_id: i64,
        name: &str,
        role: &str,
        href: &str,
        npub: &str,
    ) {
        feed(collection, feed_id);
        collection
            .db()
            .execute(
                "INSERT INTO feed_credits (feed_id, name, role, href, npub, img, seen_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)",
                params![
                    feed_id,
                    name,
                    role,
                    href,
                    npub,
                    if npub.is_empty() {
                        ""
                    } else {
                        "https://img.example/img.png"
                    }
                ],
            )
            .unwrap();
    }

    fn payee(collection: &Collection, feed_id: i64, address: &str, name: &str) {
        feed(collection, feed_id);
        collection
            .db()
            .execute(
                "INSERT INTO feed_recipients (feed_id, address, name, seen_at)
                 VALUES (?1, ?2, ?3, 0)",
                params![feed_id, address, name],
            )
            .unwrap();
    }

    /// A publisher feed with the ID `id`. A credit helper keeps the medium.
    fn publisher(collection: &Collection, id: i64) {
        collection
            .db()
            .execute(
                "INSERT OR IGNORE INTO feeds (id, medium, created_at) VALUES (?1, 'publisher', 0)",
                [id],
            )
            .unwrap();
    }

    #[test]
    fn feed_members_give_a_membership_a_credit_or_both_with_the_condition_of_each() {
        let collection = Collection::open_in_memory().unwrap();
        publisher(&collection, 1);
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        add_person(&collection, &fields("Bob")).unwrap();
        let cy = add_person(&collection, &fields("Cy")).unwrap();
        add_person(&collection, &fields("Dee")).unwrap();
        add_member(&collection, ann, FeedId(1)).unwrap();
        add_member(&collection, cy, FeedId(1)).unwrap();
        credit(&collection, 1, "Bob", "", "", "");
        credit(&collection, 1, "Cy", "", "", "");
        // A credit of another feed is not a member of this feed.
        credit(&collection, 2, "Dee", "", "", "");
        let list = feed_members(&collection, FeedId(1)).unwrap();
        let condition: Vec<(&str, bool, bool)> = list
            .iter()
            .map(|m| (m.name.as_str(), m.member, m.in_credits))
            .collect();
        assert_eq!(
            condition,
            [
                ("Ann", true, false),
                ("Bob", false, true),
                ("Cy", true, true)
            ],
            "ADR 0118 item 9: a membership, a credit, or both must give a member with each condition."
        );
        assert_eq!(list[0].person_id, ann);
        assert_eq!(feed_members(&collection, FeedId(2)).unwrap(), Vec::new());
        assert!(feed_members(&collection, FeedId(99)).is_err());
    }

    #[test]
    fn linked_credits_give_only_a_link_with_a_credit_of_the_person() {
        let collection = Collection::open_in_memory().unwrap();
        publisher(&collection, 1);
        publisher(&collection, 2);
        publisher(&collection, 3);
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        add_member(&collection, ann, FeedId(1)).unwrap();
        add_member(&collection, ann, FeedId(2)).unwrap();
        // A credit that only the name matches counts. A credit on a feed with
        // no link does not.
        credit(&collection, 1, "Ann", "", "", "");
        credit(&collection, 3, "Ann", "", "", "");
        let found = person(&collection, ann).unwrap();
        assert_eq!(
            linked_credits(&collection, &found).unwrap(),
            [FeedId(1)],
            "ADR 0132 item 4: the condition must agree with the members of the feed."
        );
    }

    fn suggest(collection: &Collection) -> Vec<Suggestion> {
        suggestions(collection, &lookup_map(collection).unwrap()).unwrap()
    }

    fn counts(collection: &Collection) -> (usize, i64) {
        let links: i64 = [
            "person_wallets",
            "person_keys",
            "person_credit_names",
            "person_members",
        ]
        .iter()
        .map(|t| {
            collection
                .db()
                .query_row(&format!("SELECT COUNT(*) FROM {t}"), [], |r| {
                    r.get::<_, i64>(0)
                })
                .unwrap()
        })
        .sum();
        (people(collection).unwrap().len(), links)
    }

    fn credit_row(
        collection: &Collection,
        feed_id: i64,
        name: &str,
        role: &str,
        img: &str,
        npub: &str,
    ) {
        feed(collection, feed_id);
        collection
            .db()
            .execute(
                "INSERT INTO feed_credits (feed_id, name, role, href, npub, img, seen_at)
                 VALUES (?1, ?2, ?3, '', ?4, ?5, 0)",
                params![feed_id, name, role, npub, img],
            )
            .unwrap();
    }

    fn checked(collection: &Collection, id: PersonId) -> PersonCheck {
        let person = person(collection, id).unwrap();
        check(collection, &person, &lookup_map(collection).unwrap()).unwrap()
    }

    fn feed_check(list: &PersonCheck, feed_id: i64) -> &FeedCheck {
        list.feeds
            .iter()
            .find(|f| f.feed_id.0 == feed_id)
            .expect("ADR 0203 item 64: the check must list this feed. Check people::check.")
    }

    #[test]
    fn check_finds_a_wrong_key_a_missing_key_a_picture_and_a_missing_role() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(
            &collection,
            &PersonFields {
                name: "Ann".into(),
                img: "https://ann.example/ann.png".into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
        add_key(&collection, ann, "npub1ann").unwrap();
        credit_row(
            &collection,
            1,
            "ann",
            "vocals",
            "https://ann.example/ann.png",
            "npub1city",
        );
        credit_row(
            &collection,
            2,
            "Ann",
            "vocals",
            "https://ann.example/ann.png",
            "",
        );
        credit_row(&collection, 3, "Ann", "vocals", "old.png", "npub1ann");
        credit_row(
            &collection,
            4,
            "Ann",
            "",
            "https://ann.example/ann.png",
            "NPUB1ANN",
        );
        credit_row(
            &collection,
            5,
            "Ann",
            "vocals",
            "https://ann.example/ann.png",
            "npub1ann",
        );
        credit_row(&collection, 6, "Bob", "vocals", "x.png", "npub1bob");
        let list = checked(&collection, ann);
        assert_eq!(
            feed_check(&list, 1).findings,
            [Finding::CreditKey {
                role: "vocals".into(),
                group: String::new(),
                npub: "npub1city".into(),
                places: Vec::new(),
            }],
            "ADR 0203 item 65: a credit with the name of the person and a wrong key must be a finding."
        );
        assert_eq!(
            feed_check(&list, 2).findings,
            [Finding::CreditKey {
                role: "vocals".into(),
                group: String::new(),
                npub: String::new(),
                places: Vec::new(),
            }]
        );
        assert_eq!(
            feed_check(&list, 3).findings,
            [Finding::CreditDetails {
                role: "vocals".into(),
                group: String::new(),
                img: true,
                href: false,
                feed_img: "old.png".into(),
                feed_href: String::new(),
                person_img: "https://ann.example/ann.png".into(),
                person_href: String::new(),
                places: Vec::new(),
            }]
        );
        assert_eq!(
            feed_check(&list, 4).findings,
            [Finding::CreditRole { places: Vec::new() }]
        );
        assert_eq!(feed_check(&list, 4).state, CheckState::NeedsCorrection);
        assert_eq!(feed_check(&list, 5).state, CheckState::Correct);
        assert!(list.feeds.iter().all(|f| f.feed_id.0 != 6));
        assert_eq!(list.needs_correction(), 4);
    }

    #[test]
    fn a_save_refuses_a_short_address_and_keeps_the_old_value() {
        let owner = "ADR 0245 item 9: fix check_address in crates/core/src/people.rs";
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(
            &collection,
            &PersonFields {
                name: "Ann".into(),
                href: "https://old.example/".into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
        let save = |href: &str, websites: Option<&str>| PersonSave {
            fields: Some(PersonFields {
                name: "Ann".into(),
                href: href.into(),
                ..PersonFields::default()
            }),
            websites: websites.map(|text| {
                vec![PersonValue {
                    value: text.into(),
                    source: None,
                    profile: None,
                }]
            }),
            ..PersonSave::default()
        };
        let error = save_person(&collection, ann, &save("www.doerfelverse.com", None)).unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::Invalid, "{owner}");
        let refusal = error.address_refusal().expect(owner);
        assert_eq!(refusal.field, "href", "{owner}");
        assert_eq!(
            refusal.repair.as_deref(),
            Some("https://www.doerfelverse.com"),
            "{owner}"
        );
        assert_eq!(
            person(&collection, ann).unwrap().href,
            "https://old.example/",
            "{owner}"
        );
        let error = save_person(
            &collection,
            ann,
            &save("https://old.example/", Some("none")),
        )
        .unwrap_err();
        let refusal = error.address_refusal().expect(owner);
        assert_eq!(refusal.field, "websites", "{owner}");
        assert_eq!(refusal.repair, None, "{owner}");
        save_person(
            &collection,
            ann,
            &save("https://www.doerfelverse.com/", None),
        )
        .unwrap();
        assert_eq!(
            person(&collection, ann).unwrap().href,
            "https://www.doerfelverse.com/",
            "{owner}"
        );
    }

    #[test]
    fn review_findings_keep_only_the_feeds_of_the_review_and_no_neutral_finding() {
        let owner = "ADR 0245 item 10: fix review_findings in crates/core/src/people.rs";
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(
            &collection,
            &PersonFields {
                name: "Ann".into(),
                img: "https://ann.example/a.png".into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
        credit_row(
            &collection,
            1,
            "Ann",
            "vocals",
            "https://old.example/a.png",
            "",
        );
        credit_row(
            &collection,
            2,
            "Ann",
            "vocals",
            "https://old.example/a.png",
            "",
        );
        let lookups = lookup_map(&collection).unwrap();
        let all = review_findings(&collection, &[FeedId(1), FeedId(2)], &lookups).unwrap();
        assert_eq!(all.len(), 1, "{owner}");
        assert_eq!(all[0].person_id, ann, "{owner}");
        assert_eq!(all[0].feeds.len(), 2, "{owner}");
        let one = review_findings(&collection, &[FeedId(2)], &lookups).unwrap();
        assert_eq!(one[0].feeds.len(), 1, "{owner}");
        assert_eq!(one[0].feeds[0].feed_id, FeedId(2), "{owner}");
        assert!(
            one[0]
                .feeds
                .iter()
                .flat_map(|f| &f.findings)
                .all(|f| !matches!(f, Finding::NotDefault { .. })),
            "{owner}"
        );
        let none = review_findings(&collection, &[FeedId(9)], &lookups).unwrap();
        assert_eq!(none.len(), 0, "{owner}");
    }

    #[test]
    fn a_difference_gives_the_values_and_the_places_of_the_credit() {
        let mut collection = Collection::open_in_memory().unwrap();
        let ann = add_person(
            &collection,
            &PersonFields {
                name: "Ann".into(),
                img: "https://ann.example/ann.png".into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
        let feed_id = collection.add_feed(None, None).unwrap();
        let doc = Document::parse(
            "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>A</title>\
             <podcast:person role=\"vocals\" img=\"old.png\">Ann</podcast:person>\
             <item><guid>t1</guid><title>Neon Diner</title>\
             <podcast:person role=\"vocals\" img=\"old.png\">Ann</podcast:person></item>\
             </channel></rss>",
        )
        .unwrap();
        collection
            .record_state(feed_id, &Feed::read(&doc).unwrap(), &Version::new("v1"))
            .unwrap();
        let list = checked(&collection, ann);
        assert_eq!(
            feed_check(&list, feed_id.0).findings,
            [Finding::CreditDetails {
                role: "vocals".into(),
                group: String::new(),
                img: true,
                href: false,
                feed_img: "old.png".into(),
                feed_href: String::new(),
                person_img: "https://ann.example/ann.png".into(),
                person_href: String::new(),
                places: vec![
                    CreditPlace::Channel,
                    CreditPlace::Item {
                        guid: "t1".into(),
                        title: "Neon Diner".into(),
                        number: Some(1),
                    },
                ],
            }],
            "ADR 0203 item 70: a finding gives the four values and the places of the credit."
        );
    }

    #[test]
    fn a_credit_website_in_the_person_websites_is_not_a_difference() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(
            &collection,
            &PersonFields {
                name: "Ann".into(),
                href: "https://default.example".into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
        collection.db().execute(
            "INSERT INTO person_values (person_id, kind, value, position, created_at) VALUES (?1, 'website', ?2, 0, 0)",
            params![ann.0, "https://other.example"],
        ).unwrap();
        credit_row(&collection, 1, "Ann", "vocals", "", "");
        collection
            .db()
            .execute(
                "UPDATE feed_credits SET href = ?1 WHERE feed_id = 1 AND name = 'Ann'",
                ["https://other.example"],
            )
            .unwrap();
        let list = checked(&collection, ann);
        assert!(
            feed_check(&list, 1)
                .findings
                .iter()
                .all(|finding| !matches!(finding, Finding::CreditDetails { href: true, .. })),
            "ADR 0279 item 8: a credit website in the person's website list is not a difference."
        );
    }

    #[test]
    fn a_person_with_no_key_gives_no_key_finding() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        credit_row(&collection, 1, "Ann", "vocals", "", "");
        credit_row(&collection, 2, "Ann", "vocals", "", "npub1other");
        let list = checked(&collection, ann);
        assert_eq!(feed_check(&list, 1).state, CheckState::Correct);
        assert_eq!(
            feed_check(&list, 2).state,
            CheckState::Correct,
            "ADR 0203 item 64: the key check needs a key of the person."
        );
    }

    #[test]
    fn check_gives_not_default_for_a_member_and_other_wallet_for_a_payee_of_the_name() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        add_wallet(&collection, ann, &key("node-1"), "node", LinkEvidence::User).unwrap();
        found(&collection, "ann@example.com", "node-1");
        payee(&collection, 1, "node-1", "Ann");
        payee(&collection, 2, "ann@example.com", "Ann");
        payee(&collection, 3, "node-9", " ANN ");
        payee(&collection, 4, "node-8", "Bob");
        let list = checked(&collection, ann);
        assert_eq!(feed_check(&list, 1).state, CheckState::Correct);
        assert_eq!(feed_check(&list, 2).state, CheckState::NotDefault);
        assert_eq!(
            feed_check(&list, 2).findings,
            [Finding::NotDefault {
                key: key("ann@example.com")
            }],
            "ADR 0203 item 64: a different member of the wallet must be the neutral finding."
        );
        assert_eq!(feed_check(&list, 3).state, CheckState::NeedsCorrection);
        assert_eq!(
            feed_check(&list, 3).findings,
            [Finding::OtherWallet { key: key("node-9") }]
        );
        assert!(list.feeds.iter().all(|f| f.feed_id.0 != 4));
        assert_eq!(list.needs_correction(), 1);
    }

    #[test]
    fn credits_with_one_name_and_one_npub_make_one_suggestion() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann Lee", "artist", "", "npub1aaa");
        credit(&collection, 2, "Ann Lee", "artist", "", "npub1aaa");
        credit(&collection, 3, "ann  lee", "mixer", "", "NPUB1AAA");
        credit(&collection, 4, "", "", "", "npub1aaa");
        let list = suggest(&collection);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "Ann Lee");
        assert_eq!(list[0].evidence, [Evidence::SameNpub]);
        // The credit with no name has `same_name`, as ADR 0203 item 16 says.
        assert!(list[0].credits.iter().all(|c| c.same_name));
        assert!(
            list[0]
                .credits
                .iter()
                .filter(|c| !c.name.is_empty())
                .all(|c| c.normal == "ann lee"),
            "ADR 0279 item 3: each suggested credit gives its normal name. Set normal in suggestion_list."
        );
        let first = list[0]
            .credits
            .iter()
            .find(|c| c.name == "Ann Lee" && c.npub == "npub1aaa")
            .unwrap();
        assert_eq!(first.roles, [role("artist", "")]);
        assert_eq!(first.img, "https://img.example/img.png");
        assert_eq!(list[0].credit_feeds, 4);
    }

    #[test]
    fn credits_with_one_npub_and_two_names_make_one_suggestion_for_each_name() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann Lee", "artist", "", "npub1aaa");
        credit(&collection, 2, "A. Lee", "mixer", "", "npub1aaa");
        let list = suggest(&collection);
        let same: Vec<(&str, &str, bool)> = list
            .iter()
            .map(|s| (s.identity.as_str(), s.name.as_str(), s.credits[0].same_name))
            .collect();
        assert_eq!(
            same,
            [
                ("name:a. lee", "A. Lee", true),
                ("name:ann lee", "Ann Lee", true)
            ]
        );
    }

    #[test]
    fn a_recipient_joins_by_name_and_by_wallet() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Mary Kate Ultra", "artist", "", "");
        payee(&collection, 2, "node-1", "mary kate  ultra");
        payee(&collection, 3, "mk@example.com", "M K U");
        found(&collection, "mk@example.com", "node-1");
        payee(&collection, 4, "unrelated", "Other");
        let list = suggest(&collection);
        assert_eq!(list.len(), 1);
        let s = &list[0];
        assert_eq!(s.evidence, [Evidence::SameName, Evidence::SameWallet]);
        let joined: Vec<(&str, JoinedBy, bool)> = s
            .recipients
            .iter()
            .map(|r| (r.key.address.as_str(), r.joined_by, r.same_name))
            .collect();
        // The Lightning address has the wallet key of the node.
        assert_eq!(
            joined,
            [
                ("mk@example.com", JoinedBy::Wallet, false),
                ("node-1", JoinedBy::Name, true)
            ]
        );
        assert_eq!((s.credit_feeds, s.payee_feeds), (1, 2));
    }

    #[test]
    fn credits_of_one_name_make_one_suggestion_with_or_without_an_href() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "", "https://ann.example", "");
        credit(&collection, 2, "ann", "", "", "");
        credit(&collection, 3, "Ann", "", "", "npub1ann");
        let list = suggest(&collection);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].identity, "name:ann");
        assert_eq!(list[0].credits.len(), 3);
        assert_eq!(list[0].evidence, [Evidence::SameNpub]);
    }

    #[test]
    fn two_npubs_with_one_name_make_two_suggestions_and_one_for_the_rest() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "", "", "npub1aaa");
        credit(&collection, 2, "Ann", "", "", "npub1bbb");
        credit(&collection, 3, "Ann", "", "", "");
        credit(&collection, 4, "Ann", "", "https://ann.example", "");
        payee(&collection, 5, "node-1", "ann");
        let list = suggest(&collection);
        let mut identities: Vec<&str> = list.iter().map(|s| s.identity.as_str()).collect();
        identities.sort_unstable();
        assert_eq!(identities, ["name:ann", "npub:npub1aaa", "npub:npub1bbb"]);
        let rest = list.iter().find(|s| s.identity == "name:ann").unwrap();
        assert_eq!(rest.credits.len(), 2);
        assert!(rest.evidence.contains(&Evidence::SameName));
        // The payee joins the suggestion with no `npub` only.
        for s in &list {
            let expected = usize::from(s.identity == "name:ann");
            assert_eq!(s.recipients.len(), expected, "{}", s.identity);
        }
        let by_npub = list.iter().find(|s| s.identity == "npub:npub1aaa").unwrap();
        assert_eq!(by_npub.evidence, [Evidence::SameNpub]);
        assert!(by_npub.credits.iter().all(|c| c.same_name));
    }

    #[test]
    fn a_payee_joins_each_suggestion_of_a_name_when_all_have_an_npub() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "", "", "npub1aaa");
        credit(&collection, 2, "Ann", "", "", "npub1bbb");
        payee(&collection, 3, "node-1", "Ann");
        let list = suggest(&collection);
        assert_eq!(list.len(), 2);
        assert!(list.iter().all(|s| s.recipients.len() == 1));
    }

    fn publisher_and_album(collection: &mut Collection) -> (FeedId, FeedId) {
        let album = collection.add_feed(None, None).unwrap();
        let publisher = collection.add_feed(None, None).unwrap();
        for (feed, medium) in [(album, "music"), (publisher, "publisher")] {
            let doc = Document::parse(&format!(
                "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>A</title>\
                 <podcast:medium>{medium}</podcast:medium></channel></rss>"
            ))
            .unwrap();
            collection
                .record_state(feed, &Feed::read(&doc).unwrap(), &Version::new("v1"))
                .unwrap();
        }
        (album, publisher)
    }

    #[test]
    fn one_save_applies_the_fields_the_default_address_and_the_membership() {
        let mut collection = Collection::open_in_memory().unwrap();
        let (_, publisher) = publisher_and_album(&mut collection);
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let key = RecipientKey {
            address: "ann@example.com".to_owned(),
            custom_key: None,
            custom_value: None,
        };
        add_wallet(&collection, ann, &key, "lnaddress", LinkEvidence::User).unwrap();
        let save = PersonSave {
            fields: Some(fields("Ann B")),
            default_address: Some(Some(key.clone())),
            members: Some(vec![publisher]),
            ..PersonSave::default()
        };
        save_person(&collection, ann, &save).unwrap();
        let saved = person(&collection, ann).unwrap();
        assert_eq!(saved.name, "Ann B");
        assert_eq!(saved.default_address, Some(key));
        assert_eq!(saved.members, [publisher]);
    }

    fn page(guid: &str, title: &str) -> PersonPage {
        PersonPage {
            feed_guid: guid.to_owned(),
            title: title.to_owned(),
        }
    }

    #[test]
    fn delete_undo_tables_cover_each_foreign_key() {
        // Each table with a foreign key to a table of a list must be in that
        // list, or a delete loses its rows with no undo.
        let collection = Collection::open_in_memory().unwrap();
        let db = collection.db();
        let tables = db
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")
            .unwrap()
            .query_map([], |row| row.get::<_, String>(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        for (name, list) in [
            ("person", PERSON_DELETE_TABLES),
            ("feed", FEED_DELETE_TABLES),
        ] {
            let listed = list.iter().map(|(table, _)| *table).collect::<Vec<_>>();
            for table in &tables {
                let parents = db
                    .prepare(&format!(
                        "SELECT \"table\" FROM pragma_foreign_key_list('{table}')"
                    ))
                    .unwrap()
                    .query_map([], |row| row.get::<_, String>(0))
                    .unwrap()
                    .collect::<Result<Vec<_>, _>>()
                    .unwrap();
                // A person delete sets `change_sets.person_id` to null and
                // deletes no change set, so a child of `change_sets` stays.
                let child_of_list = parents
                    .iter()
                    .any(|parent| parent != "change_sets" && listed.contains(&parent.as_str()));
                assert!(
                    !child_of_list || listed.contains(&table.as_str()),
                    "ADR 0227 item 16: a {name} delete removes the rows of {table}, \
                     but the {name} undo record does not keep them. Add {table} to \
                     the {name} list in crates/core/src/people.rs, after its parent."
                );
            }
        }
    }

    #[test]
    fn undo_person_delete_restores_rows_ids_and_change_set_reference() {
        let mut collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let wallet = add_wallet(
            &collection,
            ann,
            &key("node-undo"),
            "node",
            LinkEvidence::User,
        )
        .unwrap();
        add_key(&collection, ann, "npub1undo").unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        collection
            .db()
            .execute(
                "UPDATE feeds SET medium = 'publisher' WHERE id = ?1",
                [feed.0],
            )
            .unwrap();
        add_member(&collection, ann, feed).unwrap();
        collection
            .db()
            .execute(
                "INSERT INTO change_sets (id, operation, recipient, made_at, person_id)
             VALUES (81, 'remove_person', 'node-undo', 0, ?1)",
                [ann.0],
            )
            .unwrap();

        remove_person(&collection, ann).unwrap();
        assert!(person(&collection, ann).is_err());
        undo_delete(&collection).unwrap();

        let restored = person(&collection, ann).unwrap();
        assert_eq!(restored.wallets[0].id, wallet);
        assert_eq!(restored.keys[0].npub, "npub1undo");
        assert_eq!(restored.members, vec![feed]);
        let reference: i64 = collection
            .db()
            .query_row(
                "SELECT person_id FROM change_sets WHERE id = 81",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(reference, ann.0);
        assert!(undo_delete(&collection).is_err());
    }

    #[test]
    fn undo_feed_delete_restores_drafts_snapshots_and_item_ids() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        collection.db().execute(
            "INSERT INTO feed_items (feed_id, position, guid, title) VALUES (?1, 0, 'track-1', 'Track')",
            [feed.0],
        ).unwrap();
        collection.db().execute(
            "INSERT INTO snapshots (feed_id, version, xml, taken_at) VALUES (?1, 'v1', X'3C7273732F3E', 1)",
            [feed.0],
        ).unwrap();
        collection
            .db()
            .execute(
                "INSERT INTO drafts (feed_id, base_version, base_xml, draft_xml, updated_at)
             VALUES (?1, 'v1', X'3C7273732F3E', X'3C7273732F3E', 2)",
                [feed.0],
            )
            .unwrap();

        collection
            .db()
            .execute(
                "UPDATE feeds SET medium = 'publisher' WHERE id = ?1",
                [feed.0],
            )
            .unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        add_member(&collection, ann, feed).unwrap();

        remove_feed(&collection, feed).unwrap();
        assert!(collection.feed(feed).is_err());
        assert_eq!(
            person(&collection, ann).unwrap().members,
            Vec::<FeedId>::new()
        );
        undo_delete(&collection).unwrap();

        assert_eq!(person(&collection, ann).unwrap().members, vec![feed]);
        assert_eq!(collection.item_guids(feed).unwrap(), ["track-1"]);
        let snapshots: i64 = collection
            .db()
            .query_row(
                "SELECT COUNT(*) FROM snapshots WHERE feed_id = ?1 AND version = 'v1'",
                [feed.0],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(snapshots, 1);
        let drafts: i64 = collection
            .db()
            .query_row(
                "SELECT COUNT(*) FROM drafts WHERE feed_id = ?1",
                [feed.0],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(drafts, 1);
    }

    #[test]
    fn an_undo_keeps_each_snapshot_id_after_a_new_version_of_a_different_feed() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let other = collection.add_feed(None, None).unwrap();
        for (id, version) in [(feed, "v1"), (other, "other"), (feed, "v2")] {
            collection
                .add_snapshot(
                    id,
                    &crate::connector::Version::new(version),
                    version.as_bytes(),
                )
                .unwrap();
        }
        let ids = |collection: &Collection| {
            collection
                .snapshots(feed)
                .unwrap()
                .iter()
                .map(|snapshot| (snapshot.id, snapshot.version.as_str().to_owned()))
                .collect::<Vec<_>>()
        };
        let before = ids(&collection);
        remove_feed(&collection, feed).unwrap();
        // The new version must not get an ID of the removed feed.
        collection
            .add_snapshot(other, &crate::connector::Version::new("new"), b"new")
            .unwrap();
        undo_delete(&collection).unwrap();
        assert_eq!(ids(&collection), before, "ADR 0375 item 13. Keep each ID.");
    }

    #[test]
    fn a_feed_delete_undo_restores_its_kept_paths_on_each_host() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let other = collection.add_feed(None, None).unwrap();
        let a = collection.add_connector("local", "A", "{}", None).unwrap();
        let b = collection.add_connector("local", "B", "{}", None).unwrap();
        let decoy = collection
            .add_library_file(other, "Other.mp3", 4, None, "audio/mpeg", false, None, None)
            .unwrap();
        collection
            .keep_library_file_path(decoy, a, "Other/Other.mp3")
            .unwrap();
        for name in ["One.mp3", "Two.mp3"] {
            let id = collection
                .add_library_file(feed, name, 4, None, "audio/mpeg", false, None, None)
                .unwrap();
            collection
                .keep_library_file_path(id, a, &format!("A/{name}"))
                .unwrap();
            collection
                .keep_library_file_path(id, b, &format!("B/{name}"))
                .unwrap();
        }
        let expected = collection.library_file_paths(feed).unwrap();
        let untouched = collection.library_file_paths(other).unwrap();
        remove_feed(&collection, feed).unwrap();
        assert_eq!(collection.library_file_paths(feed).unwrap(), Vec::new());
        undo_delete(&collection).unwrap();
        assert_eq!(collection.library_file_paths(feed).unwrap(), expected);
        assert_eq!(collection.library_file_paths(other).unwrap(), untouched);
    }

    #[test]
    fn a_pending_file_prevents_a_feed_delete_undo_record() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        collection
            .db()
            .execute(
                "INSERT INTO draft_files (feed_id, path, size, media_type, sha256, added_at)
             VALUES (?1, 'new.mp3', 10, 'audio/mpeg', 'hash', 0)",
                [feed.0],
            )
            .unwrap();

        assert!(feed_has_pending_removal(&collection, feed).unwrap());
        remove_feed(&collection, feed).unwrap();
        assert!(undo_delete(&collection).is_err());
    }

    #[test]
    fn a_feed_remove_and_its_undo_work_after_the_move_into_the_library() {
        // The move into the library drops `draft_files`. Remove from
        // Collection then failed with "no such table: draft_files".
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        collection.drop_draft_files_table().unwrap();

        assert!(!feed_has_pending_removal(&collection, feed).unwrap());
        remove_feed(&collection, feed).unwrap();
        assert!(collection.feed(feed).is_err());
        undo_delete(&collection).unwrap();
        assert!(collection.feed(feed).is_ok());
    }

    #[test]
    fn a_second_delete_replaces_the_first_undo_record() {
        let collection = Collection::open_in_memory().unwrap();
        let first = add_person(&collection, &fields("First")).unwrap();
        let second = add_person(&collection, &fields("Second")).unwrap();

        remove_person(&collection, first).unwrap();
        remove_person(&collection, second).unwrap();
        undo_delete(&collection).unwrap();

        assert!(person(&collection, first).is_err());
        assert_eq!(person(&collection, second).unwrap().name, "Second");
        assert!(undo_delete(&collection).is_err());
    }

    fn values() -> PublisherValues {
        PublisherValues {
            description: None,
            title: Some("Ann Bell Music".to_owned()),
            feed_url: None,
            image_url: Some("https://img.example/a.png".to_owned()),
            website: Some("https://ann.example".to_owned()),
            npub: Some("npub1ann".to_owned()),
            routes: vec![Recipient {
                name: Some("Ann".to_owned()),
                address: Some("Ann@Example.com".to_owned()),
                recipient_type: Some("lnaddress".to_owned()),
                ..Recipient::default()
            }],
            publisher_feed_guid: None,
            publisher_feed_title: None,
        }
    }

    #[test]
    fn a_save_keeps_the_pages_a_to_z_and_one_row_for_a_guid() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let save = PersonSave {
            pages: Some(vec![
                page(" g-2 ", "Zed"),
                page("g-1", " Ann Bell Music "),
                page("g-2", "Other"),
            ]),
            ..PersonSave::default()
        };
        save_person(&collection, ann, &save).unwrap();
        assert_eq!(
            person(&collection, ann).unwrap().pages,
            [page("g-1", "Ann Bell Music"), page("g-2", "Zed")],
            "ADR 0159 item 3: the pages must load A to Z with one row for each GUID."
        );
        save_person(&collection, ann, &PersonSave::default()).unwrap();
        assert_eq!(person(&collection, ann).unwrap().pages.len(), 2);
        let save = PersonSave {
            pages: Some(Vec::new()),
            ..PersonSave::default()
        };
        save_person(&collection, ann, &save).unwrap();
        assert_eq!(person(&collection, ann).unwrap().pages.len(), 0);
    }

    #[test]
    fn the_pages_of_a_person_sort_with_numbers_on_the_page_and_in_the_export() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let save = PersonSave {
            pages: Some(vec![page("g-1", "Volume 10"), page("g-2", "Volume 9")]),
            ..PersonSave::default()
        };
        save_person(&collection, ann, &save).unwrap();
        assert_eq!(
            person(&collection, ann).unwrap().pages,
            [page("g-2", "Volume 9"), page("g-1", "Volume 10")]
        );
        let exported = export(&collection, &HashMap::<String, Lookup>::new()).unwrap();
        let pages: Vec<_> = exported.people[0].pages.iter().map(|p| &p.title).collect();
        assert_eq!(pages, ["Volume 9", "Volume 10"]);
    }

    #[test]
    fn the_export_gives_each_page_and_a_save_keeps_the_time_of_its_link() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let mut fields = fields("Ann");
        fields.nickname = "Annie".into();
        change_person(&collection, ann, &fields).unwrap();
        let save = PersonSave {
            pages: Some(vec![page("g-1", "Ann Bell Music")]),
            ..PersonSave::default()
        };
        save_person(&collection, ann, &save).unwrap();
        collection
            .db()
            .execute("UPDATE person_pages SET created_at = 5", [])
            .unwrap();
        let save = PersonSave {
            pages: Some(vec![page("g-1", "Ann Bell Music"), page("g-2", "Zed")]),
            ..PersonSave::default()
        };
        save_person(&collection, ann, &save).unwrap();
        let exported = export(&collection, &HashMap::<String, Lookup>::new()).unwrap();
        let pages = &exported.people[0].pages;
        assert_eq!(
            exported.people[0].nickname, "Annie",
            "ADR 0182 item 18: the export must give the person's nickname."
        );
        assert_eq!(
            pages
                .iter()
                .map(|p| (p.feed_guid.as_str(), p.title.as_str()))
                .collect::<Vec<_>>(),
            [("g-1", "Ann Bell Music"), ("g-2", "Zed")],
            "ADR 0159 item 12: the export must give each read-only page of a person."
        );
        assert_eq!(
            pages[0].linked_at, 5,
            "ADR 0159 item 12: a page that stays must keep the time of its link."
        );
        assert!(pages[1].linked_at > 5);
    }

    #[test]
    fn a_save_refuses_an_empty_guid_and_the_guid_of_a_feed_of_the_collection() {
        let mut collection = Collection::open_in_memory().unwrap();
        let (_, publisher) = publisher_and_album(&mut collection);
        let doc = Document::parse(
            "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>A</title>\
             <podcast:guid>AAAA-1111</podcast:guid>\
             <podcast:medium>publisher</podcast:medium></channel></rss>",
        )
        .unwrap();
        collection
            .record_state(publisher, &Feed::read(&doc).unwrap(), &Version::new("v2"))
            .unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let first = PersonSave {
            pages: Some(vec![page("g-1", "Kept")]),
            ..PersonSave::default()
        };
        save_person(&collection, ann, &first).unwrap();
        for bad in ["  ", "aaaa-1111"] {
            let save = PersonSave {
                fields: Some(fields("Ann B")),
                pages: Some(vec![page("g-9", "New"), page(bad, "Bad")]),
                ..PersonSave::default()
            };
            let error = save_person(&collection, ann, &save).unwrap_err();
            assert_eq!(error.kind(), CollectionErrorKind::Invalid, "{bad}");
            let saved = person(&collection, ann).unwrap();
            assert_eq!(
                saved.name, "Ann",
                "ADR 0159 item 5: a refusal changes nothing."
            );
            assert_eq!(saved.pages, [page("g-1", "Kept")]);
        }
    }

    #[test]
    fn a_merge_moves_the_pages_and_a_delete_removes_them() {
        let collection = Collection::open_in_memory().unwrap();
        let keep = add_person(&collection, &fields("Ann")).unwrap();
        let other = add_person(&collection, &fields("Ann B")).unwrap();
        let third = add_person(&collection, &fields("Cy")).unwrap();
        for (id, pages) in [
            (keep, vec![page("g-1", "One")]),
            (other, vec![page("g-1", "One"), page("g-2", "Two")]),
            (third, vec![page("g-3", "Three")]),
        ] {
            let save = PersonSave {
                pages: Some(pages),
                ..PersonSave::default()
            };
            save_person(&collection, id, &save).unwrap();
        }
        merge_people(&collection, keep, other).unwrap();
        assert_eq!(
            person(&collection, keep).unwrap().pages,
            [page("g-1", "One"), page("g-2", "Two")]
        );
        remove_person(&collection, third).unwrap();
        let rows: i64 = collection
            .db()
            .query_row(
                "SELECT COUNT(*) FROM person_pages WHERE person_id = ?1",
                [third.0],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(rows, 0, "ADR 0159 item 3: a delete must remove the pages.");
    }

    #[test]
    fn page_suggestions_give_only_the_values_that_differ() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let ben = add_person(&collection, &fields("Ben")).unwrap();
        let lookups = lookup_map(&collection).unwrap();
        let link = page("g-1", "Ann Bell Music");
        let mut p = person(&collection, ann).unwrap();

        let all = page_suggestions(&p, &link, Some(&values()), &lookups);
        assert!(!all.missing);
        assert_eq!(all.picture.as_deref(), Some("https://img.example/a.png"));
        assert_eq!(all.website.as_deref(), Some("https://ann.example"));
        assert_eq!(all.npub.as_deref(), Some("npub1ann"));
        assert_eq!(all.wallets.len(), 1);
        assert_eq!(all.wallets[0].key.address, "ann@example.com");
        assert_eq!(all.wallets[0].recipient_type, "lnaddress");
        assert_eq!(all.wallets[0].name.as_deref(), Some("Ann"));
        let changes = page_suggestion_changes(&p, std::slice::from_ref(&all));
        assert_eq!(changes.person_id, ann);
        assert_eq!(changes.name, "Ann");
        assert_eq!(changes.pictures[0].value, "https://img.example/a.png");
        assert_eq!(changes.websites[0].value, "https://ann.example");
        assert_eq!(changes.keys, ["npub1ann"]);
        assert_eq!(changes.wallets.len(), 1);
        assert_eq!(changes.wallets[0].key.address, "ann@example.com");
        let ben_person = person(&collection, ben).unwrap();
        let mut ben_page = all.clone();
        ben_page.feed_guid = "g-2".to_owned();
        ben_page.picture = Some("https://img.example/ben.png".to_owned());
        let batch = page_suggestion_changes_batch(
            &[p.clone(), ben_person],
            &HashMap::from([(ann, vec![all.clone()]), (ben, vec![ben_page])]),
        );
        assert_eq!(batch.len(), 2);
        assert_eq!(batch[0].person_id, ann);
        assert_eq!(batch[1].person_id, ben);
        assert_eq!(batch[1].pictures[0].value, "https://img.example/ben.png");

        let mut hidden = all.clone();
        hidden.picture = None;
        hidden.website = None;
        hidden.npub = None;
        hidden.wallets.clear();
        hidden.other_recipients.push(PageWallet {
            key: RecipientKey {
                address: "other@example.com".to_owned(),
                custom_key: None,
                custom_value: None,
            },
            recipient_type: "lnaddress".to_owned(),
            name: Some("Other".to_owned()),
        });
        let empty = page_suggestion_changes(&p, &[hidden]);
        assert!(
            empty.pictures.is_empty()
                && empty.websites.is_empty()
                && empty.keys.is_empty()
                && empty.wallets.is_empty()
        );

        // The person has each value now: the page agrees.
        add_wallet(
            &collection,
            ann,
            &all.wallets[0].key,
            "lnaddress",
            LinkEvidence::User,
        )
        .unwrap();
        add_key(&collection, ann, "npub1ann").unwrap();
        p = person(&collection, ann).unwrap();
        p.img = "https://img.example/a.png".to_owned();
        p.href = "https://ann.example".to_owned();
        p.pictures.push(PersonValue {
            value: p.img.clone(),
            source: None,
            profile: None,
        });
        p.websites.push(PersonValue {
            value: p.href.clone(),
            source: None,
            profile: None,
        });
        let same = page_suggestions(&p, &link, Some(&values()), &lookups);
        assert_eq!(
            same,
            PageSuggestion {
                feed_guid: "g-1".to_owned(),
                title: "Ann Bell Music".to_owned(),
                host: None,
                missing: false,
                picture: None,
                website: None,
                npub: None,
                wallets: Vec::new(),
                other_recipients: Vec::new(),
            },
            "ADR 0159 item 8: a page that agrees must give no suggestion."
        );

        let gone = page_suggestions(&p, &link, None, &lookups);
        assert!(gone.missing && gone.picture.is_none() && gone.wallets.is_empty());
    }

    #[test]
    fn linked_pages_add_distinct_values_and_keep_the_first_default() {
        let collection = Collection::open_in_memory().unwrap();
        let id = add_person(&collection, &fields("Ann")).unwrap();
        let lookups = lookup_map(&collection).unwrap();
        let first = PersonPage {
            feed_guid: "g-first".into(),
            title: "First".into(),
        };
        let second = PersonPage {
            feed_guid: "g-second".into(),
            title: "Second".into(),
        };
        let mut first_values = values();
        first_values.feed_url = Some("https://first.example/feed.xml".into());
        first_values.image_url = Some("https://first.example/picture.png".into());
        first_values.website = Some("https://first.example".into());
        let mut second_values = values();
        second_values.feed_url = Some("https://second.example/feed.xml".into());
        second_values.image_url = Some("https://second.example/picture.png".into());
        second_values.website = Some("https://second.example".into());

        let current = person(&collection, id).unwrap();
        let first_change = page_suggestion_changes(
            &current,
            &[page_suggestions(
                &current,
                &first,
                Some(&first_values),
                &lookups,
            )],
        );
        assert_eq!(
            first_change.pictures[0].source.as_ref().unwrap().host,
            "first.example"
        );
        save_page_suggestion_changes(&collection, &[first_change]).unwrap();
        let current = person(&collection, id).unwrap();
        assert_eq!(current.img, "https://first.example/picture.png");
        assert_eq!(current.pictures.len(), 1);
        assert!(
            page_suggestions(&current, &first, Some(&first_values), &lookups)
                .picture
                .is_none()
        );
        assert!(
            page_suggestions(&current, &second, Some(&second_values), &lookups)
                .picture
                .is_some()
        );

        let second_change = page_suggestion_changes(
            &current,
            &[page_suggestions(
                &current,
                &second,
                Some(&second_values),
                &lookups,
            )],
        );
        save_page_suggestion_changes(&collection, &[second_change]).unwrap();
        let current = person(&collection, id).unwrap();
        assert_eq!(current.img, "https://first.example/picture.png");
        assert_eq!(current.pictures.len(), 2);
        assert!(
            page_suggestions(&current, &first, Some(&first_values), &lookups)
                .picture
                .is_none()
        );
        assert!(
            page_suggestions(&current, &second, Some(&second_values), &lookups)
                .picture
                .is_none()
        );
    }

    #[test]
    fn add_person_keeps_selected_page_sources_and_omits_missing_sources() {
        let collection = Collection::open_in_memory().unwrap();
        let sourced = PersonFields {
            name: "Ann from page".into(),
            img: "https://img.example/a.png".into(),
            href: "https://ann.example".into(),
            source: Some(NewValueSource {
                feed_guid: "guid-ann".into(),
                title: "Ann Music".into(),
                feed_url: "https://wavlake.com/ann.xml".into(),
                img_source: true,
                href_source: true,
            }),
            ..PersonFields::default()
        };
        let sourced_id = add_person(&collection, &sourced).unwrap();
        let sourced_person = person(&collection, sourced_id).unwrap();
        for value in [&sourced_person.pictures[0], &sourced_person.websites[0]] {
            assert_eq!(value.source.as_ref().unwrap().feed_guid, "guid-ann");
            assert_eq!(value.source.as_ref().unwrap().title, "Ann Music");
            assert_eq!(value.source.as_ref().unwrap().host, "wavlake.com");
        }

        // A changed picture has no source, and the website keeps its source.
        let changed = PersonFields {
            name: "Ann changed".into(),
            source: Some(NewValueSource {
                img_source: false,
                ..sourced.source.clone().unwrap()
            }),
            ..sourced.clone()
        };
        let changed = person(&collection, add_person(&collection, &changed).unwrap()).unwrap();
        assert!(changed.pictures[0].source.is_none());
        assert_eq!(
            changed.websites[0].source.as_ref().unwrap().host,
            "wavlake.com"
        );

        // A body with no source saves its values with no source (ADR 0199 item 7).
        let plain = PersonFields {
            name: "Plain Ann".into(),
            source: None,
            ..sourced.clone()
        };
        let plain = person(&collection, add_person(&collection, &plain).unwrap()).unwrap();
        assert_eq!((plain.pictures.len(), plain.websites.len()), (1, 1));
        assert!(plain.pictures[0].source.is_none());
        assert!(plain.websites[0].source.is_none());
    }

    #[test]
    fn saved_picture_lists_keep_defaults_and_merge_in_order() {
        let collection = Collection::open_in_memory().unwrap();
        let mut ann_fields = fields("Ann");
        ann_fields.img = "https://img.example/a.png".into();
        let ann = add_person(&collection, &ann_fields).unwrap();
        let mut ben_fields = fields("Ben");
        ben_fields.img = "https://img.example/d.png".into();
        let ben = add_person(&collection, &ben_fields).unwrap();
        let ben_save = PersonSave {
            pictures: Some(vec![
                PersonValue {
                    value: "https://img.example/d.png".into(),
                    source: None,
                    profile: None,
                },
                PersonValue {
                    value: "https://img.example/c.png".into(),
                    source: None,
                    profile: None,
                },
            ]),
            ..PersonSave::default()
        };
        save_person(&collection, ben, &ben_save).unwrap();
        let save = PersonSave {
            pictures: Some(vec![
                PersonValue {
                    value: "https://img.example/b.png".into(),
                    source: None,
                    profile: None,
                },
                PersonValue {
                    value: "https://img.example/c.png".into(),
                    source: None,
                    profile: None,
                },
            ]),
            ..PersonSave::default()
        };
        save_person(&collection, ann, &save).unwrap();
        let ann_after_save = person(&collection, ann).unwrap();
        assert_eq!(ann_after_save.img, "https://img.example/b.png");
        assert_eq!(
            ann_after_save
                .pictures
                .iter()
                .map(|value| value.value.as_str())
                .collect::<Vec<_>>(),
            ["https://img.example/b.png", "https://img.example/c.png",],
            "ADR 0196 item 12: replacing a list must select its first value when it removes the default."
        );

        let fields = PersonFields {
            img: "https://img.example/e.png".into(),
            ..ann_fields
        };
        change_person(&collection, ann, &fields).unwrap();
        let ann_after_change = person(&collection, ann).unwrap();
        assert!(
            ann_after_change
                .pictures
                .iter()
                .any(|value| value.value == fields.img),
            "ADR 0196 item 5: a saved picture must be added to the list."
        );

        merge_people(&collection, ann, ben).unwrap();
        let merged = person(&collection, ann).unwrap();
        assert_eq!(merged.img, "https://img.example/e.png");
        assert_eq!(
            merged
                .pictures
                .iter()
                .map(|value| value.value.as_str())
                .collect::<Vec<_>>(),
            [
                "https://img.example/b.png",
                "https://img.example/c.png",
                "https://img.example/e.png",
                "https://img.example/d.png",
            ],
            "ADR 0196 item 15: a merge appends the values of the other person, keeps one copy of a shared value, and keeps the default. Fix merge_people in crates/core/src/people.rs."
        );
    }

    #[test]
    fn a_person_value_keeps_its_profile_source() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let save = PersonSave {
            websites: Some(vec![PersonValue {
                value: "https://ann.example".into(),
                source: None,
                profile: Some("npub1ann".into()),
            }]),
            ..PersonSave::default()
        };
        save_person(&collection, ann, &save).unwrap();
        let saved = person(&collection, ann).unwrap();
        assert_eq!(
            saved.websites[0].profile.as_deref(),
            Some("npub1ann"),
            "ADR 0196 item 9: a value from a Nostr profile keeps its npub. Read source_npub in person_values_of."
        );
        assert_eq!(saved.websites[0].source, None);

        let no_source = PersonSave {
            websites: Some(vec![PersonValue {
                value: "https://plain.example".into(),
                source: None,
                profile: None,
            }]),
            ..PersonSave::default()
        };
        save_person(&collection, ann, &no_source).unwrap();
        assert_eq!(
            person(&collection, ann).unwrap().websites[0].profile,
            None,
            "ADR 0196 item 9: a value with no source has no profile source. Read source_npub in person_values_of."
        );
    }

    #[test]
    fn page_wallets_match_person_credit_or_page_name() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann Bell")).unwrap();
        let mut p = person(&collection, ann).unwrap();
        p.credit_names.push(CreditName {
            id: 1,
            identity: "credit".to_owned(),
            name: "The A.B. Group".to_owned(),
            normal: normal_name("The A.B. Group"),
            evidence: "user".to_owned(),
            linked_at: 0,
        });
        let mut page_values = values();
        page_values.routes = [
            (" ann-bell! ", "person"),
            ("ANNBELL", "no-space"),
            ("the a-b group", "credit"),
            ("Ann Bell Music", "page"),
            ("Someone Else", "other"),
            ("", "no-name"),
        ]
        .into_iter()
        .map(|(name, address)| Recipient {
            name: Some(name.to_owned()).filter(|name| !name.is_empty()),
            address: Some(format!("{address}@example.com")),
            recipient_type: Some("lnaddress".to_owned()),
            ..Recipient::default()
        })
        .collect();
        let lookups = lookup_map(&collection).unwrap();
        let suggestion = page_suggestions(
            &p,
            &page("g-1", "Ann Bell Music"),
            Some(&page_values),
            &lookups,
        );
        assert_eq!(suggestion.wallets.len(), 4);
        assert_eq!(suggestion.other_recipients.len(), 2);
        assert_eq!(
            suggestion.other_recipients[0].name.as_deref(),
            Some("Someone Else")
        );
        assert_eq!(suggestion.other_recipients[1].name, None);

        let added_key = suggestion.wallets[0].key.clone();
        add_wallet(
            &collection,
            ann,
            &suggestion.wallets[0].key,
            "lnaddress",
            LinkEvidence::User,
        )
        .unwrap();
        let p = person(&collection, ann).unwrap();
        let lookups = lookup_map(&collection).unwrap();
        let suggestion = page_suggestions(
            &p,
            &page("g-1", "Ann Bell Music"),
            Some(&page_values),
            &lookups,
        );
        assert!(
            !suggestion
                .wallets
                .iter()
                .chain(&suggestion.other_recipients)
                .any(|wallet| wallet.key == added_key)
        );
    }

    #[test]
    fn the_batch_saves_only_the_selected_people_and_changes_no_feed() {
        // ADR 0170 item 6.
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let ben = add_person(&collection, &fields("Ben")).unwrap();
        let ben_before = person(&collection, ben).unwrap();
        let count = |table: &str| -> i64 {
            collection
                .db()
                .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
                .unwrap()
        };
        let (feeds, sets) = (count("feeds"), count("change_sets"));
        let change = PageSuggestionChanges {
            person_id: ann,
            name: "Ann".to_owned(),
            pictures: vec![PersonValue {
                value: "https://img.example/a.png".to_owned(),
                source: None,
                profile: None,
            }],
            websites: vec![],
            keys: vec!["npub1ann".to_owned()],
            wallets: vec![WalletAdd {
                key: RecipientKey {
                    address: "ann@example.com".to_owned(),
                    custom_key: None,
                    custom_value: None,
                },
                recipient_type: "lnaddress".to_owned(),
            }],
        };
        save_page_suggestion_changes(&collection, &[change]).unwrap();
        let after = person(&collection, ann).unwrap();
        assert_eq!(after.img, "https://img.example/a.png");
        assert_eq!(after.name, "Ann");
        assert_eq!(after.keys.len(), 1);
        assert_eq!(after.wallets.len(), 1);
        assert_eq!(person(&collection, ben).unwrap(), ben_before);
        assert_eq!((count("feeds"), count("change_sets")), (feeds, sets));
    }

    #[test]
    fn a_failed_save_changes_nothing() {
        let mut collection = Collection::open_in_memory().unwrap();
        let (album, _) = publisher_and_album(&mut collection);
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let save = PersonSave {
            fields: Some(fields("Ann B")),
            members: Some(vec![album]),
            ..PersonSave::default()
        };
        let error = save_person(&collection, ann, &save).unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::Invalid);
        assert_eq!(person(&collection, ann).unwrap().name, "Ann");
    }

    #[test]
    fn a_save_links_the_wallets_and_keys_or_changes_nothing() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let bob = add_person(&collection, &fields("Bob")).unwrap();
        add_wallet(
            &collection,
            bob,
            &key("02other"),
            "node",
            LinkEvidence::User,
        )
        .unwrap();
        let new_wallet = WalletAdd {
            key: key("02new"),
            recipient_type: "node".to_owned(),
        };
        let conflict = WalletAdd {
            key: key("02other"),
            recipient_type: "node".to_owned(),
        };
        let save = PersonSave {
            wallets: vec![new_wallet.clone(), conflict],
            keys: vec!["npub1ann".to_owned()],
            ..PersonSave::default()
        };
        let error = save_person(&collection, ann, &save).unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::Conflict);
        let unchanged = person(&collection, ann).unwrap();
        assert!(unchanged.wallets.is_empty(), "a failed save adds no wallet");
        assert!(unchanged.keys.is_empty(), "a failed save adds no key");

        let save = PersonSave {
            wallets: vec![new_wallet],
            keys: vec!["npub1ann".to_owned()],
            ..PersonSave::default()
        };
        save_person(&collection, ann, &save).unwrap();
        let saved = person(&collection, ann).unwrap();
        assert_eq!(saved.wallets.len(), 1);
        assert_eq!(saved.wallets[0].key.address, "02new");
        assert_eq!(saved.wallets[0].evidence, "user");
        assert_eq!(saved.keys.len(), 1);
        assert_eq!(saved.keys[0].npub, "npub1ann");
        assert_eq!(person(&collection, bob).unwrap().wallets.len(), 1);
    }

    #[test]
    fn a_save_replaces_the_links_and_an_empty_list_removes_each() {
        let mut collection = Collection::open_in_memory().unwrap();
        let (_, first) = publisher_and_album(&mut collection);
        let (_, second) = publisher_and_album(&mut collection);
        let (album, third) = publisher_and_album(&mut collection);
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        add_member(&collection, ann, first).unwrap();
        save_person(&collection, ann, &PersonSave::default()).unwrap();
        assert_eq!(person(&collection, ann).unwrap().members, [first]);
        let save = PersonSave {
            members: Some(vec![first, second]),
            ..PersonSave::default()
        };
        save_person(&collection, ann, &save).unwrap();
        assert_eq!(person(&collection, ann).unwrap().members, [first, second]);
        let save = PersonSave {
            members: Some(vec![second, third]),
            ..PersonSave::default()
        };
        save_person(&collection, ann, &save).unwrap();
        assert_eq!(person(&collection, ann).unwrap().members, [second, third]);
        // ADR 0132 item 9: a feed that is not a publisher feed changes nothing.
        let save = PersonSave {
            members: Some(vec![first, album]),
            ..PersonSave::default()
        };
        save_person(&collection, ann, &save).unwrap_err();
        assert_eq!(person(&collection, ann).unwrap().members, [second, third]);
        let save = PersonSave {
            members: Some(Vec::new()),
            ..PersonSave::default()
        };
        save_person(&collection, ann, &save).unwrap();
        assert_eq!(
            person(&collection, ann).unwrap().members,
            Vec::<FeedId>::new()
        );
    }

    #[test]
    fn a_wallet_gives_its_members_with_their_types() {
        let collection = Collection::open_in_memory().unwrap();
        collection
            .set_keysend_lookup(&Lookup {
                address: "ann@example.com".into(),
                pubkey: Some("node-1".into()),
                custom_key: Some("696969".into()),
                custom_value: Some("abc".into()),
                status: LookupStatus::Found,
                checked_at: 1,
            })
            .unwrap();
        let lookups = lookup_map(&collection).unwrap();
        let wallet = PersonWallet {
            id: 1,
            key: key("ann@example.com"),
            recipient_type: "lnaddress".to_owned(),
            position: 0,
            evidence: "user".to_owned(),
            linked_at: 0,
        };
        let members = wallet_members(&wallet, &lookups);
        assert_eq!(members.len(), 2);
        assert_eq!(members[0].key.address, "node-1");
        assert_eq!(members[0].key.custom_key.as_deref(), Some("696969"));
        assert_eq!(members[0].key.custom_value.as_deref(), Some("abc"));
        assert_eq!(members[0].recipient_type, "node");
        assert_eq!(members[1].key.address, "ann@example.com");
        assert_eq!(members[1].recipient_type, "lnaddress");
        // A wallet with no lookup has only its own key.
        let lone = PersonWallet {
            key: key("node-9"),
            recipient_type: "node".to_owned(),
            ..wallet
        };
        assert_eq!(wallet_members(&lone, &lookups).len(), 1);
    }

    #[test]
    fn a_credit_with_only_an_npub_gets_its_npub_as_name_and_no_recipient_with_no_name() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "", "", "", "npub1solo");
        payee(&collection, 2, "node-1", "");
        let list = suggest(&collection);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "npub1solo");
        assert_eq!(list[0].recipients, Vec::new());
        assert!(list[0].credits[0].same_name);
    }

    #[test]
    fn a_group_of_recipients_with_no_credit_is_no_suggestion() {
        let collection = Collection::open_in_memory().unwrap();
        payee(&collection, 1, "node-1", "Ann");
        payee(&collection, 2, "node-2", "Ann");
        assert_eq!(suggest(&collection), Vec::new());
    }

    #[test]
    fn the_feed_counts_use_distinct_feeds() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "artist", "", "");
        credit(&collection, 1, "Ann", "writer", "", "");
        credit(&collection, 2, "Ann", "artist", "", "");
        payee(&collection, 1, "node-1", "Ann");
        payee(&collection, 3, "node-1", "Ann");
        payee(&collection, 3, "node-2", "Ann");
        let list = suggest(&collection);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].credits.len(), 1);
        assert_eq!(
            list[0].credits[0].roles,
            [role("artist", ""), role("writer", "")]
        );
        assert_eq!(list[0].credits[0].feeds, [FeedId(1), FeedId(2)]);
        assert_eq!((list[0].credit_feeds, list[0].payee_feeds), (2, 2));
    }

    #[test]
    fn a_dismissed_suggestion_comes_back_with_a_new_item() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "", "", "");
        let before = suggest(&collection);
        dismiss(&collection, &before[0].identity, &before[0].item_keys).unwrap();
        assert_eq!(suggest(&collection), Vec::new());
        payee(&collection, 2, "node-1", "ann");
        let after = suggest(&collection);
        assert_eq!(after.len(), 1);
        assert_eq!(after[0].recipients.len(), 1);
        // A second dismissal replaces the first.
        dismiss(&collection, &after[0].identity, &after[0].item_keys).unwrap();
        assert_eq!(suggest(&collection), Vec::new());
    }

    #[test]
    fn a_suggested_credit_gives_the_roles_of_each_feed() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "vocalist", "", "");
        credit(&collection, 1, "Ann", "producer", "", "");
        credit(&collection, 2, "Ann", "vocalist", "", "");
        let list = suggest(&collection);
        let places = &list[0].credits[0].feed_places;
        let roles = |i: usize| {
            places[i]
                .roles
                .iter()
                .map(|r| r.role.role.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            places.iter().map(|f| f.feed_id).collect::<Vec<_>>(),
            [FeedId(1), FeedId(2)]
        );
        assert_eq!(roles(0), ["producer", "vocalist"]);
        assert_eq!(roles(1), ["vocalist"]);
    }

    #[test]
    fn a_hidden_suggestion_is_in_the_hidden_list_and_shows_again() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "", "", "");
        credit(&collection, 1, "Bob", "", "", "");
        let list = suggest(&collection);
        let ann = list.iter().find(|s| s.name == "Ann").unwrap().clone();
        dismiss(&collection, &ann.identity, &ann.item_keys).unwrap();
        let hidden = hidden_suggestions(&collection, &HashMap::new()).unwrap();
        assert_eq!(
            hidden.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
            ["Ann"]
        );
        // ADR 0203 item 21: "Show Again" puts the suggestion back.
        show_again(&collection, &ann.identity).unwrap();
        assert_eq!(
            hidden_suggestions(&collection, &HashMap::new()).unwrap(),
            Vec::new()
        );
        assert_eq!(suggest(&collection).len(), 2);
        // ADR 0203 item 21: a new item brings it back, with no hidden row.
        dismiss(&collection, &ann.identity, &ann.item_keys).unwrap();
        payee(&collection, 2, "node-1", "ann");
        assert_eq!(
            hidden_suggestions(&collection, &HashMap::new()).unwrap(),
            Vec::new()
        );
        assert_eq!(counts(&collection), (0, 0));
    }

    #[test]
    fn the_links_of_a_person_are_not_in_a_suggestion() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "", "", "");
        credit(&collection, 1, "Bob", "", "", "npub1bob");
        credit(&collection, 1, "Cy", "", "", "");
        payee(&collection, 1, "node-1", "Cy");
        payee(&collection, 1, "node-2", "Cy");
        let ann = add_person(&collection, &fields("Person")).unwrap();
        add_credit_name(&collection, ann, "ANN", "").unwrap();
        add_key(&collection, ann, "npub1bob").unwrap();
        add_wallet(&collection, ann, &key("node-1"), "node", LinkEvidence::User).unwrap();
        let list = suggest(&collection);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "Cy");
        let addresses: Vec<&str> = list[0]
            .recipients
            .iter()
            .map(|r| r.key.address.as_str())
            .collect();
        assert_eq!(addresses, ["node-2"]);
    }

    #[test]
    fn suggestions_and_dismissals_make_no_person_and_no_link() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "artist", "", "npub1ann");
        payee(&collection, 1, "node-1", "Ann");
        let list = suggest(&collection);
        dismiss(&collection, &list[0].identity, &list[0].item_keys).unwrap();
        assert_eq!(counts(&collection), (0, 0));
    }

    #[test]
    fn suggestion_gives_the_person_with_the_same_normal_name() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann  Lee", "artist", "", "npub1ann");
        credit(&collection, 2, "Zed", "artist", "", "npub1zed");
        credit(&collection, 3, "Quinn", "artist", "", "npub1quinn");
        add_person(&collection, &fields("bob")).unwrap();
        let second = add_person(&collection, &fields("ann lee")).unwrap();
        let first = add_person(&collection, &fields("Other")).unwrap();
        add_credit_name(&collection, first, " ANN LEE ", "").unwrap();
        add_credit_name(&collection, second, "Zed", "").unwrap();
        let list = suggest(&collection);
        let by_name = |name: &str| list.iter().find(|s| s.name == name).unwrap().person_id;
        // The lowest ID wins when two people match.
        assert_eq!(by_name("Ann  Lee"), Some(PersonId(second.0.min(first.0))));
        assert_eq!(by_name("Quinn"), None);
    }

    #[test]
    fn suggestion_matches_a_person_with_a_different_accent_form() {
        let collection = Collection::open_in_memory().unwrap();
        let credit_name = "Beyonce\u{301}";
        credit(&collection, 1, credit_name, "artist", "", "npub1artist");
        let person = add_person(&collection, &fields("Beyoncé")).unwrap();
        let suggestions = suggest(&collection);
        assert_eq!(suggestions[0].name, credit_name);
        assert_eq!(suggestions[0].person_id, Some(person));
        assert_eq!(
            person_for_name(&collection, credit_name).unwrap(),
            Some(person)
        );
    }

    #[test]
    fn make_person_makes_the_selected_links_only() {
        let collection = Collection::open_in_memory().unwrap();
        credit(
            &collection,
            1,
            "Ann",
            "artist",
            "https://ann.example",
            "npub1ann",
        );
        credit(
            &collection,
            2,
            "Ann",
            "artist",
            "https://ann.example",
            "npub1ann",
        );
        credit(
            &collection,
            2,
            "Ann",
            "mixer",
            "https://ann.example",
            "npub1ann",
        );
        payee(&collection, 1, "node-1", "Ann");
        payee(&collection, 1, "node-2", "Ann");
        collection
            .db()
            .execute("UPDATE feeds SET medium = 'publisher' WHERE id = 2", [])
            .unwrap();
        let lookups = HashMap::new();
        let id = make_person(
            &collection,
            &MakePerson {
                name: " Ann Lee ".into(),
                credits: vec![(
                    "Ann".into(),
                    "https://ann.example".into(),
                    "npub1ann".into(),
                )],
                recipients: vec![(key("node-1"), "node".into())],
                keys: vec!["NPUB1ann".into(), "npub1extra".into()],
                websites: vec!["https://ann.example".into()],
                member_of: Some(FeedId(2)),
            },
            &lookups,
        )
        .unwrap();
        let p = person(&collection, id).unwrap();
        assert_eq!(p.name, "Ann Lee");
        assert_eq!(p.usual_role, "artist");
        assert_eq!(p.img, "https://img.example/img.png");
        assert_eq!(p.href, "https://ann.example");
        let npubs: Vec<&str> = p.keys.iter().map(|k| k.npub.as_str()).collect();
        assert_eq!(npubs, ["npub1ann", "npub1extra"]);
        assert_eq!(p.credit_names.len(), 1);
        assert_eq!(p.wallets.len(), 1);
        assert_eq!(p.wallets[0].key, key("node-1"));
        assert_eq!(p.wallets[0].recipient_type, "node");
        assert_eq!(p.members, [FeedId(2)]);
        assert_eq!(suggest(&collection), Vec::new());
    }

    #[test]
    fn each_role_of_a_person_keeps_its_group() {
        let owner = "musicindex ADR 0162 R-LANG-10 item 5: the group selects the name of a role. \
                     Keep the group in CreditRole::of.";
        let mut collection = Collection::open_in_memory().unwrap();
        record(
            &mut collection,
            "<podcast:person role=\"Editor\" group=\"writing\">Ann</podcast:person>\
             <item><guid>t1</guid><title>One</title>\
             <podcast:person role=\"Editor\" group=\"video-post-production\">Ann</podcast:person></item>",
        );
        let both = [
            role("Editor", "video-post-production"),
            role("Editor", "writing"),
        ];
        let list = suggest(&collection);
        assert_eq!(list[0].credits[0].roles, both, "{owner}");
        let json = serde_json::to_value(&list[0].credits[0].feed_places[0].roles).unwrap();
        assert_eq!(json[0]["role"], "Editor", "{owner}");
        assert_eq!(json[0]["group"], "video-post-production", "{owner}");
        assert_eq!(json[0]["places"][0]["kind"], "item", "{owner}");
        assert_eq!(json[1]["group"], "writing", "{owner}");
        assert_eq!(json[1]["places"][0]["kind"], "channel", "{owner}");

        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let MoreItem::Credit { roles, .. } = &more(&collection, ann)[0] else {
            panic!("the first item is a credit");
        };
        assert_eq!(*roles, both, "{owner}");

        add_credit_name(&collection, ann, "Ann", "").unwrap();
        let p = person(&collection, ann).unwrap();
        let found = uses(&collection, &p, &HashMap::new()).unwrap();
        assert_eq!(found.places[0].roles, both, "{owner}");
        assert_eq!(found.places[0].places[0].roles, both[1..], "{owner}");
        assert_eq!(found.places[0].places[1].roles, both[..1], "{owner}");
        let names = credit_name_uses(&collection, &p).unwrap();
        assert_eq!(names[0].roles, both, "{owner}");
    }

    #[test]
    fn a_made_person_keeps_the_most_frequent_group_of_the_usual_role() {
        let owner =
            "ADR 0378 item 19: a person keeps the usual group. Set usual_group in make_person.";
        let made = |groups: &[&str]| {
            let collection = Collection::open_in_memory().unwrap();
            // The group of a role that is less frequent has no effect.
            let editors = groups.iter().map(|group| ("editor", *group));
            let others = groups[1..].iter().map(|_| ("mixer", "audio production"));
            for (index, (role, group)) in (1_i64..).zip(editors.chain(others)) {
                credit(&collection, index, "Ann", role, "", "");
                collection
                    .db()
                    .execute(
                        "UPDATE feed_credits SET grp = ?2 WHERE feed_id = ?1",
                        params![index, group],
                    )
                    .unwrap();
            }
            let new = MakePerson {
                name: "Ann".into(),
                credits: vec![("Ann".into(), String::new(), String::new())],
                recipients: Vec::new(),
                keys: Vec::new(),
                websites: Vec::new(),
                member_of: None,
            };
            let id = make_person(&collection, &new, &HashMap::new()).unwrap();
            let p = person(&collection, id).unwrap();
            assert_eq!(p.usual_role, "editor", "{owner}");
            p.usual_group
        };
        assert_eq!(
            made(&["writing", "video-post-production", "writing"]),
            "writing",
            "{owner}"
        );
        // With a tie, a given group comes before no group, then A to Z.
        assert_eq!(made(&["", "writing"]), "writing", "{owner}");
        assert_eq!(
            made(&["writing", "video-post-production"]),
            "video-post-production",
            "{owner}"
        );
        assert_eq!(made(&["", "", "writing"]), "", "{owner}");
        // The letter case has no effect on the sequence A to Z.
        assert_eq!(made(&["writing", "art"]), "art", "{owner}");
        // The forms of one group count together.
        assert_eq!(
            made(&[
                "video-post-production",
                "video-post-production",
                "writing",
                "Writing",
                "WRITING"
            ]),
            "WRITING",
            "{owner}"
        );
    }

    #[test]
    fn a_made_person_skips_a_website_that_is_not_correct() {
        let owner = "ADR 0281 item 10: make_person adds only selected valid websites.";
        let collection = Collection::open_in_memory().unwrap();
        credit(
            &collection,
            1,
            "The Doerfels",
            "band",
            "www.doerfelverse.com",
            "",
        );
        credit(
            &collection,
            2,
            "The Doerfels",
            "band",
            "https://www.doerfelverse.com/",
            "",
        );
        let id = make_person(
            &collection,
            &MakePerson {
                name: "The Doerfels".into(),
                credits: vec![
                    (
                        "The Doerfels".into(),
                        "www.doerfelverse.com".into(),
                        String::new(),
                    ),
                    (
                        "The Doerfels".into(),
                        "https://www.doerfelverse.com/".into(),
                        String::new(),
                    ),
                ],
                websites: Vec::new(),
                recipients: Vec::new(),
                keys: Vec::new(),
                member_of: None,
            },
            &HashMap::new(),
        )
        .unwrap();
        let p = person(&collection, id).unwrap();
        assert!(p.href.is_empty(), "{owner}");
        let error = add_person(
            &collection,
            &PersonFields {
                name: "Ann".into(),
                href: "www.ann.example".into(),
                ..PersonFields::default()
            },
        )
        .unwrap_err();
        assert_eq!(
            error.address_refusal().expect(owner).field,
            "href",
            "{owner}"
        );
    }

    #[test]
    fn suggestions_give_only_valid_websites() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "artist", "https://ann.example", "");
        credit(&collection, 2, "Ann", "artist", "www.ann.example", "");
        let suggestion = suggest(&collection).remove(0);
        assert_eq!(
            suggestion
                .credits
                .iter()
                .map(|credit| credit.website.as_str())
                .collect::<Vec<_>>(),
            ["https://ann.example", ""]
        );
    }

    #[test]
    fn make_person_adds_selected_websites_with_source_and_default() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "artist", "https://one.example", "");
        credit(&collection, 2, "Ann", "artist", "https://one.example", "");
        credit(&collection, 3, "Ann", "artist", "https://two.example", "");
        collection
            .db()
            .execute(
                "UPDATE feed_credits SET img = 'https://img.example/img.png'",
                [],
            )
            .unwrap();
        for (id, guid, title, url) in [
            (1, "guid-one", "One", "https://one.example/feed.xml"),
            (2, "guid-two", "Two", "https://two.example/feed.xml"),
            (3, "guid-three", "Three", "https://three.example/feed.xml"),
        ] {
            collection
                .db()
                .execute(
                    "UPDATE feeds SET podcast_guid = ?2, title = ?3, public_url = ?4 WHERE id = ?1",
                    params![id, guid, title, url],
                )
                .unwrap();
        }
        let id = make_person(
            &collection,
            &MakePerson {
                name: "Ann".into(),
                credits: vec![
                    ("Ann".into(), "https://one.example".into(), String::new()),
                    ("Ann".into(), "https://one.example".into(), String::new()),
                    ("Ann".into(), "https://two.example".into(), String::new()),
                ],
                websites: vec!["https://two.example".into(), "https://one.example".into()],
                ..MakePerson::default()
            },
            &HashMap::new(),
        )
        .unwrap();
        let person = person(&collection, id).unwrap();
        assert_eq!(person.href, "https://one.example");
        assert_eq!(person.pictures[0].value, "https://img.example/img.png");
        assert_eq!(
            person.pictures[0].source.as_ref().unwrap().feed_guid,
            "guid-one"
        );
        assert_eq!(
            person
                .websites
                .iter()
                .map(|value| value.value.as_str())
                .collect::<Vec<_>>(),
            ["https://two.example", "https://one.example"]
        );
        assert_eq!(
            person.websites[0].source.as_ref().unwrap().feed_guid,
            "guid-three"
        );
        assert_eq!(person.websites[0].source.as_ref().unwrap().title, "Three");
        assert_eq!(
            person.websites[0].source.as_ref().unwrap().host,
            "three.example"
        );
        assert_eq!(
            person.websites[1].source.as_ref().unwrap().feed_guid,
            "guid-one"
        );
    }

    #[test]
    fn make_person_uses_first_website_on_a_tie_and_empty_selection_stays_empty() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "artist", "https://one.example", "");
        credit(&collection, 2, "Ann", "artist", "https://two.example", "");
        let make = |websites| MakePerson {
            name: "Ann".into(),
            credits: vec![
                ("Ann".into(), "https://one.example".into(), String::new()),
                ("Ann".into(), "https://two.example".into(), String::new()),
            ],
            websites,
            ..MakePerson::default()
        };
        let id = make_person(
            &collection,
            &make(vec![
                "https://two.example".into(),
                "https://one.example".into(),
            ]),
            &HashMap::new(),
        )
        .unwrap();
        assert_eq!(person(&collection, id).unwrap().href, "https://two.example");
        let empty = make_person(
            &collection,
            &MakePerson {
                name: "Empty".into(),
                ..MakePerson::default()
            },
            &HashMap::new(),
        )
        .unwrap();
        let empty = person(&collection, empty).unwrap();
        assert_eq!(empty.href, "");
        assert_eq!(empty.websites, []);
    }

    #[test]
    fn a_conflict_makes_no_person() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        add_wallet(&collection, ann, &key("node-2"), "node", LinkEvidence::User).unwrap();
        let before = counts(&collection);
        let error = make_person(
            &collection,
            &MakePerson {
                name: "Bob".into(),
                credits: vec![("Bob".into(), String::new(), String::new())],
                recipients: vec![
                    (key("node-1"), "node".into()),
                    (key("node-2"), "node".into()),
                ],
                ..MakePerson::default()
            },
            &HashMap::new(),
        )
        .unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::Conflict);
        assert_eq!(counts(&collection), before);
    }

    /// A relay that holds a kind 0 event with `lud16` for each address, and
    /// the `npub` of the key of each event.
    fn profile_relay(profiles: &[(u8, &str)]) -> (crate::testing::relay::TestRelay, Vec<String>) {
        use nostr::nips::nip19::ToBech32;
        use nostr::prelude::{Keys, Kind, SecretKey, Timestamp, UnsignedEvent};
        let relay = crate::testing::relay::TestRelay::start();
        let mut npubs = Vec::new();
        for (seed, address) in profiles {
            let keys = Keys::new(SecretKey::from_slice(&[*seed; 32]).expect("a secret key"));
            let unsigned = UnsignedEvent::new(
                keys.public_key(),
                Timestamp::from(100),
                Kind::Metadata,
                Vec::new(),
                format!(r#"{{"lud16":"{address}"}}"#),
            );
            relay.insert(crate::nostr_events::sign_with_keys(unsigned, &keys).expect("an event"));
            npubs.push(keys.public_key().to_bech32().expect("an npub"));
        }
        (relay, npubs)
    }

    const KEYSEND: &str = r#"{"status":"OK","tag":"keysend","pubkey":"node-1","customData":[{"customKey":"696969","customValue":"x1"}]}"#;

    /// A credit with an `href`, for the tests of the detail suggestions.
    fn credit_with_href(collection: &Collection, feed_id: i64, name: &str, img: &str, href: &str) {
        feed(collection, feed_id);
        collection
            .db()
            .execute(
                "INSERT INTO feed_credits (feed_id, name, role, href, npub, img, seen_at)
                 VALUES (?1, ?2, 'vocals', ?3, '', ?4, 0)",
                params![feed_id, name, href, img],
            )
            .unwrap();
    }

    fn member_feed(id: i64, image: Option<&str>, link: Option<&str>) -> MemberFeed {
        MemberFeed {
            id: FeedId(id),
            image: image.map(str::to_owned),
            link: link.map(str::to_owned),
        }
    }

    fn details(
        npub: &str,
        picture: Option<&str>,
        website: Option<&str>,
    ) -> profiles::ProfileDetails {
        profiles::ProfileDetails {
            npub: npub.to_owned(),
            picture: picture.map(str::to_owned),
            website: website.map(str::to_owned),
        }
    }

    #[test]
    fn detail_suggestions_join_equal_values_and_leave_out_the_current_value() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(
            &collection,
            &PersonFields {
                name: "Ann".into(),
                img: " https://cur.example/a.png ".into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
        add_key(&collection, ann, "npub1ann").unwrap();
        credit_with_href(
            &collection,
            1,
            "Ann",
            "https://cur.example/a.png",
            "https://a.example",
        );
        credit_with_href(
            &collection,
            2,
            "Ann",
            "https://pic.example/a.png",
            "https://a.example",
        );
        credit_with_href(
            &collection,
            3,
            "Ann",
            " https://pic.example/a.png ",
            "https://a.example",
        );
        credit_with_href(
            &collection,
            4,
            "Bob",
            "https://bob.example/b.png",
            "https://b.example",
        );
        let person = person(&collection, ann).unwrap();
        let list = detail_suggestions(
            &collection,
            &person,
            &[],
            &[details("npub1ann", Some("https://pic.example/a.png"), None)],
        )
        .unwrap();
        assert_eq!(
            list.img,
            [DetailSuggestion {
                value: "https://pic.example/a.png".into(),
                sources: vec![
                    DetailSource::Profile {
                        npub: "npub1ann".into()
                    },
                    DetailSource::Credit {
                        feed_ids: vec![FeedId(2), FeedId(3)]
                    },
                ],
            }],
            "ADR 0113 item 3: equal values must join and the current value must not be a suggestion. Check people::detail_suggestions."
        );
        assert_eq!(list.href.len(), 1, "{:?}", list.href);
        assert_eq!(list.href[0].value, "https://a.example");
    }

    #[test]
    fn detail_suggestions_follow_the_sequence_profile_credit_member() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        add_key(&collection, ann, "npub1ann").unwrap();
        credit_with_href(&collection, 1, "Ann", "https://one.example/1.png", "");
        credit_with_href(&collection, 2, "Ann", "https://two.example/2.png", "");
        credit_with_href(&collection, 3, "Ann", "https://two.example/2.png", "");
        collection
            .db()
            .execute(
                "INSERT INTO feeds (id, medium, created_at) VALUES (9, 'publisher', 0)",
                [],
            )
            .unwrap();
        add_member(&collection, ann, FeedId(9)).unwrap();
        let person = person(&collection, ann).unwrap();
        let list = detail_suggestions(
            &collection,
            &person,
            &[
                member_feed(9, Some("https://member.example/m.png"), None),
                member_feed(8, Some("https://other.example/o.png"), None),
            ],
            &[details(
                "npub1ann",
                Some("https://profile.example/p.png"),
                None,
            )],
        )
        .unwrap();
        let values: Vec<&str> = list.img.iter().map(|s| s.value.as_str()).collect();
        assert_eq!(
            values,
            [
                "https://profile.example/p.png",
                "https://two.example/2.png",
                "https://one.example/1.png",
                "https://member.example/m.png",
            ],
            "ADR 0113 item 4: the sequence must be profile, credit by feed count, member. Check people::detail_suggestions."
        );
        assert_eq!(
            list.img[3].sources,
            [DetailSource::Member { feed_id: FeedId(9) }]
        );
    }

    #[test]
    fn detail_suggestions_refuse_a_value_that_is_not_a_web_address() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        credit_with_href(&collection, 1, "Ann", "ann.png", "ftp://a.example");
        credit_with_href(&collection, 2, "Ann", "HTTPS://up.example/a.png", "");
        let person = person(&collection, ann).unwrap();
        let list = detail_suggestions(&collection, &person, &[], &[]).unwrap();
        assert_eq!(list.img.len(), 1, "{:?}", list.img);
        assert_eq!(list.img[0].value, "HTTPS://up.example/a.png");
        assert!(
            list.href.is_empty(),
            "ADR 0113 item 3: only an http or https address counts. Check people::detail_suggestions."
        );
    }

    #[test]
    fn a_profile_with_a_picture_and_a_website_gives_profile_sources_and_a_silent_relay_keeps_the_others()
     {
        use nostr::nips::nip19::ToBech32;
        use nostr::prelude::{Keys, Kind, SecretKey, Timestamp, UnsignedEvent};
        let collection = Collection::open_in_memory().unwrap();
        let keys = Keys::new(SecretKey::from_slice(&[5; 32]).expect("a secret key"));
        let npub = keys.public_key().to_bech32().expect("an npub");
        let unsigned = UnsignedEvent::new(
            keys.public_key(),
            Timestamp::from(100),
            Kind::Metadata,
            Vec::new(),
            r#"{"picture":"https://p.example/a.png","website":"https://w.example"}"#.to_owned(),
        );
        let relay = crate::testing::relay::TestRelay::start();
        relay.insert(crate::nostr_events::sign_with_keys(unsigned, &keys).expect("an event"));
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        add_key(&collection, ann, &npub).unwrap();
        credit_with_href(
            &collection,
            1,
            "Ann",
            "https://c.example/a.png",
            "https://c.example",
        );
        let person = person(&collection, ann).unwrap();
        let read = |relays: &[String]| {
            let found = profiles::profile_details_by_key(
                relays,
                &NetPolicy::Open,
                profiles::SOURCE_LIMIT,
                std::slice::from_ref(&npub),
            );
            detail_suggestions(&collection, &person, &[], &found).unwrap()
        };
        let with = read(&[relay.url()]);
        assert_eq!(with.img.len(), 2, "{:?}", with.img);
        assert_eq!(
            with.img[0].sources,
            [DetailSource::Profile { npub: npub.clone() }],
            "ADR 0113 item 2: the picture of the profile must give a profile source."
        );
        assert_eq!(with.href[0].value, "https://w.example");
        // A relay that does not answer gives no profile source.
        let without = read(&[]);
        assert_eq!(without.img.len(), 1, "{:?}", without.img);
        assert!(
            matches!(without.img[0].sources[0], DetailSource::Credit { .. }),
            "ADR 0113 item 5: a relay that does not answer must leave the other sources."
        );
    }

    #[test]
    fn a_profile_address_is_a_suggestion_only_when_its_lookup_is_found() {
        let collection = Collection::open_in_memory().unwrap();
        let server = crate::testing::TestServer::start(vec![
            ("/.well-known/keysend/ann", 200, KEYSEND.as_bytes().to_vec()),
            ("/.well-known/keysend/bob", 404, b"no".to_vec()),
        ]);
        let port = server.port();
        let ann_address = format!("ann@127.0.0.1:{port}");
        let bob_address = format!("bob@127.0.0.1:{port}");
        let (relay, npubs) = profile_relay(&[(7, &ann_address), (8, &bob_address)]);
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        for npub in &npubs {
            add_key(&collection, ann, npub).unwrap();
        }
        let person = person(&collection, ann).unwrap();
        let list = profile_addresses(
            &Web::new(),
            &NetPolicy::Open,
            &[relay.url()],
            "http",
            profiles::SOURCE_LIMIT,
            &person,
            &HashMap::new(),
            &HashSet::new(),
        );
        assert_eq!(list.len(), 1, "{list:?}");
        assert_eq!(list[0].address, ann_address);
        assert_eq!(list[0].npub, npubs[0]);
        assert_eq!(list[0].wallet.address, "node-1");
        assert!(!list[0].in_person_wallet);
        assert_eq!(collection.keysend_lookups().unwrap().len(), 0);
    }

    #[test]
    fn a_dismissed_profile_address_is_not_a_suggestion() {
        let collection = Collection::open_in_memory().unwrap();
        let server = crate::testing::TestServer::start(vec![(
            "/.well-known/keysend/ann",
            200,
            KEYSEND.as_bytes().to_vec(),
        )]);
        let ann_address = format!("ann@127.0.0.1:{}", server.port());
        let (relay, npubs) = profile_relay(&[(7, &ann_address)]);
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        add_key(&collection, ann, &npubs[0]).unwrap();
        dismiss_profile_address(
            &collection,
            ann,
            &format!("  {} ", ann_address.to_uppercase()),
        )
        .unwrap();
        dismiss_profile_address(&collection, ann, &ann_address).unwrap();
        let dismissed = dismissed_profile_addresses(&collection, ann).unwrap();
        assert_eq!(
            dismissed,
            HashSet::from([ann_address.to_lowercase()]),
            "ADR 0203 item 24: a dismissal keeps the address one time, in lowercase. Check dismiss_profile_address."
        );
        let list = profile_addresses(
            &Web::new(),
            &NetPolicy::Open,
            &[relay.url()],
            "http",
            profiles::SOURCE_LIMIT,
            &person(&collection, ann).unwrap(),
            &HashMap::new(),
            &dismissed,
        );
        assert!(
            list.is_empty(),
            "ADR 0203 item 24: \"Dismiss\" must hide the address for the person. Check the filter of profile_addresses. {list:?}"
        );
        assert!(dismiss_profile_address(&collection, PersonId(99), &ann_address).is_err());
        assert!(dismiss_profile_address(&collection, ann, " ").is_err());
    }

    #[test]
    fn a_profile_address_of_a_wallet_of_the_person_is_not_a_suggestion() {
        let collection = Collection::open_in_memory().unwrap();
        let server = crate::testing::TestServer::start(vec![
            ("/.well-known/keysend/ann", 200, KEYSEND.as_bytes().to_vec()),
            ("/.well-known/keysend/bob", 200, KEYSEND.as_bytes().to_vec()),
        ]);
        let port = server.port();
        let ann_address = format!("ann@127.0.0.1:{port}");
        let bob_address = format!("bob@127.0.0.1:{port}");
        let (relay, npubs) = profile_relay(&[(7, &ann_address), (8, &bob_address)]);
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        for npub in &npubs {
            add_key(&collection, ann, npub).unwrap();
        }
        add_wallet(
            &collection,
            ann,
            &key(&ann_address),
            "lnaddress",
            LinkEvidence::User,
        )
        .unwrap();
        let person = person(&collection, ann).unwrap();
        let ask = |lookups: &HashMap<String, Lookup>| {
            profile_addresses(
                &Web::new(),
                &NetPolicy::Open,
                &[relay.url()],
                "http",
                profiles::SOURCE_LIMIT,
                &person,
                lookups,
                &HashSet::new(),
            )
        };
        // With no stored lookup, only the address itself is a member.
        let list = ask(&HashMap::new());
        assert_eq!(list.len(), 1, "{list:?}");
        assert_eq!(list[0].address, bob_address);
        // With a stored lookup, `bob` has the wallet key of the person.
        let stored = Lookup {
            address: ann_address.clone(),
            pubkey: Some("node-1".into()),
            custom_key: Some("696969".into()),
            custom_value: Some("x1".into()),
            status: LookupStatus::Found,
            checked_at: 1,
        };
        let lookups = HashMap::from([(ann_address, stored)]);
        let list = ask(&lookups);
        assert_eq!(list.len(), 1, "{list:?}");
        assert_eq!(list[0].address, bob_address);
        assert!(list[0].in_person_wallet);
    }

    #[test]
    fn add_to_person_adds_only_the_new_items_and_keeps_the_fields() {
        let collection = Collection::open_in_memory().unwrap();
        let lookups = HashMap::new();
        let id = add_person(&collection, &fields("Ann")).unwrap();
        add_wallet(&collection, id, &key("node-1"), "node", LinkEvidence::User).unwrap();
        set_default_address(&collection, id, Some(&key("node-1"))).unwrap();
        let items = PersonItems {
            credits: vec![("Ann".into(), String::new(), "npub1ann".into())],
            websites: vec!["https://ann.example".into()],
            recipients: vec![
                (key("node-1"), "node".into()),
                (key("node-2"), "node".into()),
            ],
            keys: vec!["npub1extra".into()],
        };
        let added = add_to_person(&collection, id, &items, &lookups).unwrap();
        // The credit name, the key of the credit, the extra key and node-2.
        assert_eq!(added, AddedItems { added: 4 });
        let again = add_to_person(&collection, id, &items, &lookups).unwrap();
        assert_eq!(again, AddedItems { added: 0 });
        let p = person(&collection, id).unwrap();
        assert_eq!(p.name, "Ann");
        assert_eq!(p.default_address, Some(key("node-1")));
        assert_eq!(p.wallets.len(), 2);
        assert_eq!(p.keys.len(), 2);
        assert_eq!(p.credit_names.len(), 1);
        assert_eq!(
            p.websites
                .iter()
                .map(|value| value.value.as_str())
                .collect::<Vec<_>>(),
            ["https://ann.example"]
        );
        assert_eq!(p.href, "https://ann.example");
    }

    #[test]
    fn add_to_person_sets_default_only_when_missing_and_conflict_adds_no_website() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "artist", "https://one.example", "");
        credit(&collection, 2, "Ann", "artist", "https://two.example", "");
        let ann = add_person(
            &collection,
            &PersonFields {
                name: "Ann".into(),
                href: "https://kept.example".into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
        let items = PersonItems {
            credits: vec![
                ("Ann".into(), "https://one.example".into(), String::new()),
                ("Ann".into(), "https://two.example".into(), String::new()),
            ],
            websites: vec!["https://two.example".into(), "https://one.example".into()],
            ..PersonItems::default()
        };
        add_to_person(&collection, ann, &items, &HashMap::new()).unwrap();
        let ann_person = person(&collection, ann).unwrap();
        assert_eq!(ann_person.href, "https://kept.example");
        assert_eq!(
            ann_person
                .websites
                .iter()
                .map(|value| value.value.as_str())
                .collect::<Vec<_>>(),
            [
                "https://kept.example",
                "https://two.example",
                "https://one.example"
            ]
        );

        let empty = add_person(&collection, &fields("Empty")).unwrap();
        add_to_person(
            &collection,
            empty,
            &PersonItems {
                websites: items.websites.clone(),
                ..PersonItems::default()
            },
            &HashMap::new(),
        )
        .unwrap();
        assert_eq!(
            person(&collection, empty).unwrap().href,
            "https://two.example"
        );

        let bob = add_person(&collection, &fields("Bob")).unwrap();
        add_wallet(&collection, ann, &key("node-9"), "node", LinkEvidence::User).unwrap();
        let before = person(&collection, bob).unwrap();
        assert_eq!(
            add_to_person(
                &collection,
                bob,
                &PersonItems {
                    websites: vec!["https://blocked.example".into()],
                    recipients: vec![(key("node-9"), "node".into())],
                    ..PersonItems::default()
                },
                &HashMap::new(),
            )
            .unwrap_err()
            .kind(),
            CollectionErrorKind::Conflict
        );
        let after = person(&collection, bob).unwrap();
        assert_eq!(after.websites, before.websites);
        assert_eq!(after.href, before.href);
    }

    #[test]
    fn add_to_person_adds_nothing_on_a_conflict() {
        let collection = Collection::open_in_memory().unwrap();
        let lookups = HashMap::new();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        let bob = add_person(&collection, &fields("Bob")).unwrap();
        add_key(&collection, bob, "npub1bob").unwrap();
        let before = counts(&collection);
        let error = add_to_person(
            &collection,
            ann,
            &PersonItems {
                credits: vec![("Ann".into(), String::new(), String::new())],
                websites: Vec::new(),
                recipients: vec![(key("node-1"), "node".into())],
                keys: vec!["npub1bob".into()],
            },
            &lookups,
        )
        .unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::Conflict);
        assert_eq!(counts(&collection), before);
        let error = add_to_person(&collection, PersonId(99), &PersonItems::default(), &lookups)
            .unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::NotFound);
    }

    fn more(collection: &Collection, id: PersonId) -> Vec<MoreItem> {
        let p = person(collection, id).unwrap();
        more_items(collection, &p, &lookup_map(collection).unwrap()).unwrap()
    }

    fn cause_of(item: &MoreItem) -> MoreCause {
        match item {
            MoreItem::Credit { cause, .. } | MoreItem::Payee { cause, .. } => *cause,
        }
    }

    #[test]
    fn more_items_give_each_match_with_its_cause_and_no_link() {
        let collection = Collection::open_in_memory().unwrap();
        credit(&collection, 1, "Ann", "artist", "", "");
        credit(&collection, 1, "Annie", "mixer", "", "");
        credit(&collection, 2, "Someone", "artist", "", "npub1ann");
        credit(&collection, 2, "Other", "artist", "", "npub1other");
        credit(&collection, 3, "Ann", "artist", "https://ann.example", "");
        credit(
            &collection,
            3,
            "annie",
            "mixer",
            "https://annie.example",
            "",
        );
        // ADR 0279 item 1: a credit with no key and the name of a credit name
        // has its identity, so it is not in the list. A credit with a key of
        // no person keeps its cause by the name.
        credit(&collection, 4, "Ann", "artist", "", "npub1stranger");
        credit(&collection, 4, "annie", "mixer", "", "npub1stranger2");
        payee(&collection, 1, "node-1", "ANN");
        payee(&collection, 1, "node-2", "Annie");
        payee(&collection, 1, "node-3", "Zed");
        payee(&collection, 2, "node-4", "Zed");
        payee(&collection, 2, "node-5", "Other");
        let id = add_person(&collection, &fields("Ann")).unwrap();
        add_credit_name(&collection, id, "Annie", "").unwrap();
        add_key(&collection, id, "npub1ann").unwrap();
        add_wallet(&collection, id, &key("node-3"), "node", LinkEvidence::User).unwrap();
        // A link of a different person is not in the list.
        let bob = add_person(&collection, &fields("Bob")).unwrap();
        add_credit_name(&collection, bob, "Ann", "").unwrap();
        add_wallet(&collection, bob, &key("node-5"), "node", LinkEvidence::User).unwrap();
        let before = counts(&collection);

        let list = more(&collection, id);
        let credits: Vec<(&str, MoreCause)> = list
            .iter()
            .filter_map(|i| match i {
                MoreItem::Credit { name, cause, .. } => Some((name.as_str(), *cause)),
                MoreItem::Payee { .. } => None,
            })
            .collect();
        assert_eq!(
            credits,
            [
                ("Ann", MoreCause::SameName),
                ("Someone", MoreCause::SameNpub),
                ("annie", MoreCause::SameCreditName),
            ],
            "ADR 0279 item 1: a credit with no key and a saved name has that identity. {list:?}"
        );
        let payees: Vec<(String, MoreCause)> = list
            .iter()
            .filter_map(|i| match i {
                MoreItem::Payee { key, .. } => Some((key.address.clone(), cause_of(i))),
                MoreItem::Credit { .. } => None,
            })
            .collect();
        assert_eq!(
            payees,
            vec![
                ("node-1".to_owned(), MoreCause::SameName),
                ("node-2".to_owned(), MoreCause::SameCreditName),
            ],
            "{list:?}"
        );
        assert_eq!(counts(&collection), before);
    }

    #[test]
    fn more_items_give_a_payee_of_the_same_wallet() {
        let collection = Collection::open_in_memory().unwrap();
        payee(&collection, 1, "ann@wallet.example", "Zed");
        payee(&collection, 1, "node-1", "Zed");
        payee(&collection, 1, "node-9", "Zed");
        found(&collection, "ann@wallet.example", "node-1");
        let id = add_person(&collection, &fields("Ann")).unwrap();
        add_wallet(&collection, id, &key("node-1"), "node", LinkEvidence::User).unwrap();
        // The node key is a link. The Lightning address has the same wallet
        // key through its lookup. A different node key has no cause.
        let list = more(&collection, id);
        assert_eq!(list.len(), 1, "{list:?}");
        match &list[0] {
            MoreItem::Payee { key, cause, .. } => {
                assert_eq!(key.address, "ann@wallet.example");
                assert_eq!(*cause, MoreCause::SameWallet);
            }
            MoreItem::Credit { .. } => panic!("a payee was expected"),
        }
        // When a different person has the wallet, the item is not in the list.
        let other = add_person(&collection, &fields("Other")).unwrap();
        assert_eq!(more(&collection, other), Vec::<MoreItem>::new());
    }

    #[test]
    fn merge_people_moves_each_link_and_keeps_the_fields_of_the_kept_person() {
        let collection = Collection::open_in_memory().unwrap();
        feed(&collection, 1);
        feed(&collection, 2);
        collection
            .db()
            .execute("UPDATE feeds SET medium = 'publisher'", [])
            .unwrap();
        let keep = add_person(&collection, &fields("Ann")).unwrap();
        let other = add_person(&collection, &fields("Annie")).unwrap();
        add_wallet(
            &collection,
            keep,
            &key("node-1"),
            "node",
            LinkEvidence::User,
        )
        .unwrap();
        add_wallet(
            &collection,
            other,
            &key("node-2"),
            "node",
            LinkEvidence::User,
        )
        .unwrap();
        add_wallet(
            &collection,
            other,
            &key("node-3"),
            "node",
            LinkEvidence::User,
        )
        .unwrap();
        set_default_address(&collection, keep, Some(&key("node-1"))).unwrap();
        add_key(&collection, other, "npub1annie").unwrap();
        add_credit_name(&collection, other, "Annie", "").unwrap();
        add_support_link(&collection, keep, "A", "https://a.example").unwrap();
        add_support_link(&collection, other, "B", "https://b.example").unwrap();
        add_member(&collection, keep, FeedId(1)).unwrap();
        add_member(&collection, other, FeedId(1)).unwrap();
        add_member(&collection, other, FeedId(2)).unwrap();
        let set = collection
            .add_change_set("add", "node-2", 1, Some(other.0))
            .unwrap();

        merge_people(&collection, keep, other).unwrap();

        let p = person(&collection, keep).unwrap();
        assert_eq!(p.name, "Ann");
        assert_eq!(p.default_address, Some(key("node-1")));
        let addresses: Vec<&str> = p.wallets.iter().map(|w| w.key.address.as_str()).collect();
        assert_eq!(addresses, ["node-1", "node-2", "node-3"]);
        let positions: Vec<i64> = p.wallets.iter().map(|w| w.position).collect();
        assert_eq!(positions, [0, 1, 2]);
        assert_eq!(p.keys.len(), 1);
        assert_eq!(p.credit_names.len(), 1);
        let labels: Vec<&str> = p.support_links.iter().map(|l| l.label.as_str()).collect();
        assert_eq!(labels, ["A", "B"]);
        assert_eq!(p.members, vec![FeedId(1), FeedId(2)]);
        assert_eq!(
            person(&collection, other).unwrap_err().kind(),
            CollectionErrorKind::NotFound
        );
        let owner = collection.change_set_row(set).unwrap().map(|c| c.person_id);
        assert_eq!(owner, Some(Some(keep.0)));
    }

    #[test]
    fn undo_merge_restores_both_people_and_the_original_link_ids() {
        let collection = Collection::open_in_memory().unwrap();
        let keep = add_person(&collection, &fields("Ann")).unwrap();
        let other = add_person(&collection, &fields("Annie")).unwrap();
        let wallet = add_wallet(
            &collection,
            other,
            &key("node-undo"),
            "node",
            LinkEvidence::User,
        )
        .unwrap();
        let before_keep = person(&collection, keep).unwrap();
        let before_other = person(&collection, other).unwrap();
        merge_people(&collection, keep, other).unwrap();
        undo_merge(&collection, keep).unwrap();
        assert_eq!(person(&collection, keep).unwrap(), before_keep);
        assert_eq!(person(&collection, other).unwrap(), before_other);
        assert_eq!(person(&collection, other).unwrap().wallets[0].id, wallet);
    }

    // The rows of each table of the merge for two persons, in a fixed order.
    fn merge_rows(collection: &Collection, keep: PersonId, other: PersonId) -> Vec<String> {
        let snapshot = merge_snapshot(collection.db(), keep, other).unwrap();
        let mut rows = Vec::new();
        for (table, _) in MERGE_TABLES {
            for row in snapshot[*table]["rows"].as_array().unwrap() {
                rows.push(format!("{table} {row}"));
            }
        }
        rows.sort();
        rows
    }

    #[test]
    fn undo_merge_restores_each_table_and_a_second_merge_replaces_the_undo() {
        let collection = Collection::open_in_memory().unwrap();
        let keep = add_person(&collection, &fields("Ann")).unwrap();
        let other = add_person(&collection, &fields("Annie")).unwrap();
        let third = add_person(&collection, &fields("Bob")).unwrap();
        for (id, n) in [(keep, "1"), (other, "2")] {
            add_wallet(
                &collection,
                id,
                &key(&format!("node-{n}")),
                "node",
                LinkEvidence::User,
            )
            .unwrap();
            add_key(&collection, id, &format!("npub1undo{n}")).unwrap();
            add_credit_name(&collection, id, &format!("Vox {n}"), "").unwrap();
            add_support_link(&collection, id, "Shop", &format!("https://shop{n}.example")).unwrap();
        }
        let db = collection.db();
        for id in [keep, other] {
            db.execute(
                "INSERT INTO person_values (person_id, kind, value, position, created_at)
                 VALUES (?1, 'website', 'https://same.example', 0, 1)",
                [id.0],
            )
            .unwrap();
            db.execute(
                "INSERT INTO person_pages (person_id, feed_guid, title, created_at)
                 VALUES (?1, 'guid-same', 'Page', 1)",
                [id.0],
            )
            .unwrap();
        }
        db.execute(
            "INSERT INTO person_address_dismissals (person_id, address, dismissed_at)
             VALUES (?1, 'gone@example.com', 1)",
            [other.0],
        )
        .unwrap();
        db.execute(
            "INSERT INTO change_sets (operation, recipient, made_at, person_id)
             VALUES ('add', 'r', 1, ?1)",
            [other.0],
        )
        .unwrap();
        let before = merge_rows(&collection, keep, other);
        merge_people(&collection, keep, other).unwrap();
        assert_ne!(merge_rows(&collection, keep, other), before);
        undo_merge(&collection, keep).unwrap();
        assert_eq!(merge_rows(&collection, keep, other), before);

        merge_people(&collection, keep, other).unwrap();
        merge_people(&collection, keep, third).unwrap();
        undo_merge(&collection, keep).unwrap();
        assert!(person(&collection, third).is_ok());
        assert!(person(&collection, other).is_err());
        assert!(undo_merge(&collection, keep).is_err());
    }

    #[test]
    fn a_person_change_clears_merge_undo_but_a_third_person_change_does_not() {
        let collection = Collection::open_in_memory().unwrap();
        let keep = add_person(&collection, &fields("Ann")).unwrap();
        let other = add_person(&collection, &fields("Annie")).unwrap();
        let third = add_person(&collection, &fields("Bob")).unwrap();
        merge_people(&collection, keep, other).unwrap();
        change_person(&collection, third, &fields("Robert")).unwrap();
        undo_merge(&collection, keep).unwrap();
        merge_people(&collection, keep, other).unwrap();
        change_person(&collection, keep, &fields("Anne")).unwrap();
        assert_eq!(
            undo_merge(&collection, keep).unwrap_err().kind(),
            CollectionErrorKind::Invalid
        );
    }

    #[test]
    fn a_refused_person_change_keeps_merge_undo() {
        type Change = fn(&Collection, PersonId) -> Result<(), CollectionError>;
        let changes: [(&str, Change); 13] = [
            ("change_person", |c, id| change_person(c, id, &fields(" "))),
            ("add_wallet", |c, id| {
                add_wallet(c, id, &key(""), "node", LinkEvidence::User).map(|_| ())
            }),
            ("remove_wallet", |c, id| remove_wallet(c, id, 999)),
            ("change_wallet", |c, id| {
                change_wallet(c, id, 999, &key("a"), "node").map(|_| ())
            }),
            ("add_key", |c, id| add_key(c, id, "bad").map(|_| ())),
            ("remove_key", |c, id| remove_key(c, id, 999)),
            ("remove_credit_name", |c, id| remove_credit_name(c, id, 999)),
            ("change_support_link", |c, id| {
                change_support_link(c, id, 999, "", "https://example.com")
            }),
            ("add_support_link", |c, id| {
                add_support_link(c, id, "", "bad").map(|_| ())
            }),
            ("remove_support_link", |c, id| {
                remove_support_link(c, id, 999)
            }),
            ("add_member", |c, id| add_member(c, id, FeedId(999))),
            ("remove_member", |c, id| remove_member(c, id, FeedId(999))),
            ("set_default_address", |c, id| {
                set_default_address(c, id, Some(&key("a")))
            }),
        ];
        let collection = Collection::open_in_memory().unwrap();
        let keep = add_person(&collection, &fields("Ann")).unwrap();
        let other = add_person(&collection, &fields("Annie")).unwrap();
        for (name, change) in changes {
            merge_people(&collection, keep, other).unwrap();
            assert!(change(&collection, keep).is_err(), "{name}");
            assert!(
                undo_merge(&collection, keep).is_ok(),
                "Finding 253, ADR 0332: a refused {name} must keep the merge Undo. \
                 Run the change in change_and_clear_undo."
            );
        }
    }

    #[test]
    fn a_merge_keeps_or_inherits_the_nickname_of_the_kept_person() {
        let collection = Collection::open_in_memory().unwrap();
        let mut kept_fields = fields("Ann");
        kept_fields.nickname = "Annie".into();
        let keep = add_person(&collection, &kept_fields).unwrap();
        let mut other_fields = fields("Bea");
        other_fields.nickname = "Bee".into();
        let other = add_person(&collection, &other_fields).unwrap();
        merge_people(&collection, keep, other).unwrap();
        assert_eq!(
            person(&collection, keep).unwrap().nickname,
            "Annie",
            "ADR 0182 item 17: a merge must keep the nickname of the kept person."
        );

        let keep = add_person(&collection, &fields("Cy")).unwrap();
        let other = add_person(&collection, &other_fields).unwrap();
        merge_people(&collection, keep, other).unwrap();
        assert_eq!(
            person(&collection, keep).unwrap().nickname,
            "Bee",
            "ADR 0182 item 17: an empty kept nickname must inherit the other nickname."
        );
    }

    #[test]
    fn merge_people_refuses_the_same_person_and_an_unknown_person() {
        let collection = Collection::open_in_memory().unwrap();
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        assert_eq!(
            merge_people(&collection, ann, ann).unwrap_err().kind(),
            CollectionErrorKind::Invalid
        );
        assert_eq!(
            merge_people(&collection, ann, PersonId(99))
                .unwrap_err()
                .kind(),
            CollectionErrorKind::NotFound
        );
    }

    fn record(collection: &mut Collection, body: &str) -> FeedId {
        let feed_id = collection.add_feed(None, None).unwrap();
        let doc = Document::parse(&format!(
            "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>A</title>{body}</channel></rss>"
        ))
        .unwrap();
        collection
            .record_state(feed_id, &Feed::read(&doc).unwrap(), &Version::new("v1"))
            .unwrap();
        feed_id
    }

    #[test]
    fn the_places_of_a_person_merge_splits_and_roles_in_feed_order() {
        let mut collection = Collection::open_in_memory().unwrap();
        let value = |a: &str, b: &str| {
            format!(
                "<podcast:value type=\"lightning\" method=\"keysend\">\
                 <podcast:valueRecipient address=\"{a}\" type=\"node\" split=\"1\"/>\
                 <podcast:valueRecipient address=\"{b}\" type=\"node\" split=\"3\"/>\
                 </podcast:value>"
            )
        };
        let feed_id = record(
            &mut collection,
            &format!(
                "<item><guid>t2</guid><title>Two</title>{}\
                 <podcast:person role=\"Vocals\">Ann</podcast:person></item>\
                 <item><guid>t1</guid><title>One</title>{}</item>\
                 <podcast:person role=\"Mixer\">Ann</podcast:person>\
                 {}",
                value("ann-a", "other"),
                value("ann-a", "ann-b"),
                value("ann-b", "other")
            ),
        );
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        add_credit_name(&collection, ann, "Ann", "").unwrap();
        add_wallet(&collection, ann, &key("ann-a"), "node", LinkEvidence::User).unwrap();
        add_wallet(&collection, ann, &key("ann-b"), "node", LinkEvidence::User).unwrap();
        let p = person(&collection, ann).unwrap();
        let found = uses(&collection, &p, &HashMap::new()).unwrap();
        let places = &found
            .places
            .iter()
            .find(|f| f.feed_id == feed_id)
            .unwrap()
            .places;
        let summary: Vec<_> = places
            .iter()
            .map(|p| {
                let number = match &p.place {
                    CreditPlace::Channel => None,
                    CreditPlace::Item { number, .. } => *number,
                };
                (number, p.pays, p.percent, p.roles.clone())
            })
            .collect();
        assert_eq!(
            summary,
            [
                // The channel: ann-b has 1 of 4 shares, and has the role Mixer.
                (None, true, Some(25.0), vec![role("Mixer", "")]),
                // Item 1 is first in the file: only ann-a is there, and Ann
                // has the role Vocals.
                (Some(1), true, Some(25.0), vec![role("Vocals", "")]),
                // Item 2: ann-a (1 of 4) and ann-b (3 of 4) are in one place.
                (Some(2), true, Some(100.0), Vec::new()),
            ],
            "ADR 0203 items 61 and 62"
        );
        let json = serde_json::to_value(&found.places[0]).unwrap();
        assert_eq!(json["places"][1]["number"], 1);
        assert_eq!(json["places"][1]["title"], "Two");
        assert!(json["pay_places"][0][0]["percent"].is_number());
        assert!(json["pay_places"][0][0]["kind"].is_string());
    }

    #[test]
    fn no_key_counts_only_the_credits_of_the_person_with_no_key() {
        let mut collection = Collection::open_in_memory().unwrap();
        record(
            &mut collection,
            "<item><guid>t1</guid><title>One</title>\
             <podcast:person role=\"Mixer\">Ann</podcast:person>\
             <podcast:person role=\"Vocals\">Ann</podcast:person>\
             <podcast:person role=\"Guitar\" npub=\"npub1ann\">Ann</podcast:person>\
             <podcast:person role=\"Drums\">Bob</podcast:person></item>",
        );
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        add_credit_name(&collection, ann, "Ann", "").unwrap();
        add_key(&collection, ann, "npub1ann").unwrap();
        let p = person(&collection, ann).unwrap();
        let found = uses(&collection, &p, &HashMap::new()).unwrap();
        assert_eq!(
            found.places[0].places[0].no_key, 2,
            "ADR 0272 item 4: no_key counts the credits of the person in the place with an empty key. \
             A credit with a key and a credit of a different person do not count."
        );
    }

    #[test]
    fn person_for_name_gives_the_lowest_id_and_agrees_with_the_suggestions() {
        let collection = Collection::open_in_memory().unwrap();
        let first = add_person(&collection, &fields("Ann")).unwrap();
        let second = add_person(&collection, &fields("ann")).unwrap();
        assert!(first.0 < second.0);
        assert_eq!(
            person_for_name(&collection, " ANN ").unwrap(),
            Some(first),
            "ADR 0272 item 9: the match gives the lowest ID of two matches. Use match_name."
        );
        assert_eq!(person_for_name(&collection, "Zed").unwrap(), None);
        let names = person_names(&collection).unwrap();
        assert_eq!(
            match_name(&names, "Ann"),
            person_for_name(&collection, "Ann").unwrap(),
            "ADR 0272 item 9: the payee match and the suggestions use one match."
        );
    }

    #[test]
    fn person_for_name_matches_apostrophes_and_keeps_symbol_names() {
        let collection = Collection::open_in_memory().unwrap();
        let person = add_person(&collection, &fields("Artist")).unwrap();
        add_credit_name(&collection, person, "O’Brien", "").unwrap();
        let symbol = add_person(&collection, &fields("☆")).unwrap();

        assert_eq!(
            person_for_name(&collection, "O'Brien").unwrap(),
            Some(person)
        );
        assert_eq!(person_for_name(&collection, " ☆ ").unwrap(), Some(symbol));
        assert_eq!(person_for_name(&collection, " ").unwrap(), None);
        assert_eq!(match_name(&[(String::new(), person)], ""), None);
    }

    #[test]
    fn person_for_name_matches_an_address_and_a_key_literally() {
        let collection = Collection::open_in_memory().unwrap();
        add_person(&collection, &fields("Ann Fountain FM")).unwrap();
        add_person(&collection, &fields("npub1s\u{f3}lo")).unwrap();
        let address = add_person(&collection, &fields("bob@fountain.fm")).unwrap();
        let by_name = |name: &str| person_for_name(&collection, name).unwrap();

        assert_eq!(by_name("ann@fountain.fm"), None);
        assert_eq!(by_name("npub1solo"), None);
        assert_eq!(by_name("Bob@Fountain.fm"), Some(address));
    }

    #[test]
    fn a_credit_with_no_pay_gives_a_place_with_no_percent() {
        let mut collection = Collection::open_in_memory().unwrap();
        record(
            &mut collection,
            "<item><guid>t1</guid><title>One</title>\
             <podcast:person role=\"Mixer\">Ann</podcast:person></item>",
        );
        let ann = add_person(&collection, &fields("Ann")).unwrap();
        add_credit_name(&collection, ann, "Ann", "").unwrap();
        let p = person(&collection, ann).unwrap();
        let found = uses(&collection, &p, &HashMap::new()).unwrap();
        let place = &found.places[0].places[0];
        assert!(!place.pays);
        assert_eq!(place.percent, None);
        assert_eq!(place.roles, [role("Mixer", "")]);
    }

    #[test]
    fn a_more_credit_gives_the_places_of_each_role() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed_id = record(
            &mut collection,
            "<podcast:person role=\"Mixer\">Ann</podcast:person>\
             <item><guid>t1</guid><title>One</title>\
             <podcast:person role=\"Vocals\">Ann</podcast:person></item>\
             <item><guid>t2</guid><title>Two</title>\
             <podcast:person role=\"Vocals\">Ann</podcast:person>\
             <podcast:person role=\"Mixer\">Ann</podcast:person></item>",
        );
        let id = add_person(&collection, &fields("Ann")).unwrap();
        let items = more(&collection, id);
        let MoreItem::Credit {
            feed_places, feeds, ..
        } = &items[0]
        else {
            panic!("the first item is a credit");
        };
        assert_eq!(feeds, &[feed_id]);
        assert_eq!(feed_places.len(), 1);
        assert_eq!(feed_places[0].feed_id, feed_id);
        let roles: Vec<_> = feed_places[0]
            .roles
            .iter()
            .map(|r| (r.role.role.as_str(), r.places.len()))
            .collect();
        // ADR 0203 item 54: A to Z, each role with its places.
        assert_eq!(roles, [("Mixer", 2), ("Vocals", 2)]);
        let json = serde_json::to_value(&items[0]).unwrap();
        assert_eq!(json["feed_places"][0]["roles"][1]["places"][0]["number"], 1);
    }

    #[test]
    fn a_place_from_before_has_no_number_and_no_percent() {
        let item: CreditPlace =
            serde_json::from_str(r#"{"kind":"item","guid":"g","title":"T"}"#).unwrap();
        assert_eq!(
            item,
            CreditPlace::Item {
                guid: "g".into(),
                title: "T".into(),
                number: None
            }
        );
        let pay: RecipientPlace = serde_json::from_str(r#"{"kind":"channel"}"#).unwrap();
        assert_eq!(pay.place, CreditPlace::Channel);
        assert_eq!(pay.percent, None);
    }
}
