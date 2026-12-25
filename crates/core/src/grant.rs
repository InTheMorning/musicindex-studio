//! Feed grants and granted write records (ADR 0328).

use std::collections::BTreeSet;

use crate::collection::{Collection, CollectionError, FeedId};
use crate::feed::{Feed, LiveItem};
use crate::live::LiveStatus;
use rusqlite::OptionalExtension;
use serde::Serialize;

/// A change that a feed grant covers (ADR 0328 item 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrantChange {
    /// A requested status that the core must refuse.
    InvalidStatus,
    /// Make a pending live item.
    Create(Box<crate::live::LiveItemFields>),
    /// Change the permitted fields.
    Change(Box<crate::live::LiveItemPatch>),
    /// Delete a pending or ended live item.
    Delete,
    /// The status changes from `pending` to `live`.
    GoLive,
    /// The status changes from `live` to `ended`.
    End,
    /// Set or change `podcast:liveValue`.
    SetLiveValue {
        /// The `uri` attribute.
        uri: String,
        /// The `protocol` attribute.
        protocol: String,
    },
    /// Remove `podcast:liveValue`.
    RemoveLiveValue {
        /// The protocol to remove. With none, remove each live value.
        protocol: Option<String>,
    },
}

impl GrantChange {
    /// The text of the change in the record of a granted write.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InvalidStatus => "status",
            Self::Create(_) => "create",
            Self::Change(_) => "change",
            Self::Delete => "delete",
            Self::GoLive => "go_live",
            Self::End => "end",
            Self::SetLiveValue { .. } => "set_live_value",
            Self::RemoveLiveValue { .. } => "remove_live_value",
        }
    }
}

/// The right of one app to manage the live items of one feed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FeedGrant {
    /// The grant ID.
    pub id: i64,
    /// The feed ID.
    pub feed_id: FeedId,
    /// The app ID.
    pub app_id: i64,
    /// The permitted live value origin.
    pub live_value_origin: String,
    /// The approval time in Unix seconds.
    pub created_at: i64,
    /// The removal time in Unix seconds.
    pub ended_at: Option<i64>,
    /// The cause of removal.
    pub end_cause: Option<String>,
}

/// The cause that a refused granted write records (ADR 0110 item 43).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The feed has a draft with changes (ADR 0303 item 51).
    DraftWithChanges,
    /// The grant ended, or it is not active.
    GrantEnded,
    /// The live value is not on the live value origin of the grant, or has
    /// a wrong protocol (ADR 0110 item 26).
    LiveValueRefused,
    /// The grant vault does not open: the key is wrong, or the vault is
    /// not there.
    VaultNotOpen,
    /// The stream of the show is not live, so the change to `live` is
    /// refused (ADR 0162 item 7).
    StreamNotLive,
}

impl Refusal {
    /// The text of the cause in the list of granted writes.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DraftWithChanges => "draft_with_changes",
            Self::GrantEnded => "grant_ended",
            Self::LiveValueRefused => "live_value_invalid",
            Self::VaultNotOpen => "vault_not_open",
            Self::StreamNotLive => "stream_not_live",
        }
    }
}

/// One granted write (ADR 0303 item 52) or one refused granted write (ADR
/// 0110 item 43).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GrantWrite {
    /// The ID of the record.
    pub id: i64,
    /// The grant that covered the write.
    pub grant_id: i64,
    /// The name of the connected app.
    pub app_name: String,
    /// The text of the [`GrantChange`].
    pub change: String,
    /// The time of the write, in seconds since the Unix epoch.
    pub written_at: i64,
    /// The cause of a refused write (a [`Refusal`] text), or `None` for a
    /// write that happened.
    pub cause: Option<String>,
    /// The live item of the write.
    pub item_guid: Option<String>,
}

const COLUMNS: &str = "id, feed_id, app_id, live_value_origin, created_at, ended_at, end_cause";
fn row(r: &rusqlite::Row<'_>) -> rusqlite::Result<FeedGrant> {
    Ok(FeedGrant {
        id: r.get(0)?,
        feed_id: FeedId(r.get(1)?),
        app_id: r.get(2)?,
        live_value_origin: r.get(3)?,
        created_at: r.get(4)?,
        ended_at: r.get(5)?,
        end_cause: r.get(6)?,
    })
}

/// Approve a feed grant. An active duplicate fails.
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub fn record(
    c: &Collection,
    feed: FeedId,
    app: i64,
    origin: &str,
    now: i64,
) -> Result<FeedGrant, CollectionError> {
    insert_approval(c, feed, app, origin, now, false)
}

/// Start an approval with no active grant.
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub fn begin_approval(
    c: &Collection,
    feed: FeedId,
    app: i64,
    origin: &str,
    now: i64,
) -> Result<FeedGrant, CollectionError> {
    insert_approval(c, feed, app, origin, now, true)
}

fn insert_approval(
    c: &Collection,
    feed: FeedId,
    app: i64,
    origin: &str,
    now: i64,
    pending: bool,
) -> Result<FeedGrant, CollectionError> {
    let ended_at = pending.then_some(now);
    let end_cause = pending.then(|| "approval_pending".to_owned());
    c.db().execute(
        "INSERT INTO feed_grants (feed_id, app_id, live_value_origin, created_at, ended_at, end_cause) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        rusqlite::params![feed.0, app, origin, now, ended_at, end_cause],
    )?;
    Ok(FeedGrant {
        id: c.db().last_insert_rowid(),
        feed_id: feed,
        app_id: app,
        live_value_origin: origin.to_owned(),
        created_at: now,
        ended_at,
        end_cause,
    })
}

/// Make the grant active after Studio saves its grant vault.
///
/// # Errors
/// Gives a collection error when SQLite fails or the approval is not pending.
pub fn finish_approval(
    c: &Collection,
    mut approval: FeedGrant,
) -> Result<FeedGrant, CollectionError> {
    let changed = c.db().execute(
        "UPDATE feed_grants SET ended_at = NULL, end_cause = NULL WHERE id = ?1 AND end_cause = 'approval_pending'",
        [approval.id],
    )?;
    if changed != 1 {
        return Err(CollectionError::invalid(
            "the grant approval is not pending",
        ));
    }
    approval.ended_at = None;
    approval.end_cause = None;
    Ok(approval)
}

/// Read a feed grant by ID.
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub fn grant(c: &Collection, id: i64) -> Result<Option<FeedGrant>, CollectionError> {
    Ok(c.db()
        .query_row(
            &format!("SELECT {COLUMNS} FROM feed_grants WHERE id=?1"),
            [id],
            row,
        )
        .optional()?)
}

/// Read the active grant of a feed and an app.
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub fn grant_for(
    c: &Collection,
    feed: FeedId,
    app: i64,
) -> Result<Option<FeedGrant>, CollectionError> {
    Ok(c.db().query_row(&format!("SELECT {COLUMNS} FROM feed_grants WHERE feed_id=?1 AND app_id=?2 AND ended_at IS NULL"),rusqlite::params![feed.0,app],row).optional()?)
}

/// List the feed grants, oldest first.
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub fn grants(c: &Collection, feed: FeedId) -> Result<Vec<FeedGrant>, CollectionError> {
    let mut q = c.db().prepare(&format!(
        "SELECT {COLUMNS} FROM feed_grants WHERE feed_id=?1 ORDER BY id"
    ))?;
    Ok(q.query_map([feed.0], row)?.collect::<Result<_, _>>()?)
}

/// List each active feed grant.
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub fn open_grants(c: &Collection) -> Result<Vec<FeedGrant>, CollectionError> {
    let mut q = c.db().prepare(&format!(
        "SELECT {COLUMNS} FROM feed_grants WHERE ended_at IS NULL ORDER BY id"
    ))?;
    Ok(q.query_map([], row)?.collect::<Result<_, _>>()?)
}

/// Remove a feed grant and record its cause.
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub fn end(c: &Collection, id: i64, now: i64, cause: &str) -> Result<(), CollectionError> {
    c.db().execute(
        "UPDATE feed_grants SET ended_at=?2, end_cause=?3 WHERE id=?1 AND ended_at IS NULL",
        rusqlite::params![id, now, cause],
    )?;
    Ok(())
}

/// Record a granted write or a refusal, with its live item GUID.
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub fn add_record(
    c: &Collection,
    id: i64,
    guid: &str,
    app: &str,
    change: &GrantChange,
    cause: Option<&str>,
    now: i64,
) -> Result<(), CollectionError> {
    c.db().execute("INSERT INTO grant_writes (feed_grant_id,item_guid,app_name,change,written_at,cause) VALUES (?1,?2,?3,?4,?5,?6)",rusqlite::params![id,guid,app,change.as_str(),now,cause])?;
    Ok(())
}

/// List writes and refusals, including the records of an old show grant.
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub fn writes(c: &Collection, id: i64) -> Result<Vec<GrantWrite>, CollectionError> {
    let mut q=c.db().prepare("SELECT id,COALESCE(feed_grant_id,grant_id),app_name,change,written_at,cause,item_guid FROM grant_writes WHERE feed_grant_id=?1 OR grant_id=?1 ORDER BY id")?;
    Ok(q.query_map([id], |r| {
        Ok(GrantWrite {
            id: r.get(0)?,
            grant_id: r.get(1)?,
            app_name: r.get(2)?,
            change: r.get(3)?,
            written_at: r.get(4)?,
            cause: r.get(5)?,
            item_guid: r.get(6)?,
        })
    })?
    .collect::<Result<_, _>>()?)
}

/// Give the GUIDs of items that apps created with grants for this feed. A
/// failed creation counts: the host can have the item although a later step
/// failed. The GUID of a refused creation is on no item.
pub(crate) fn created_item_guids(
    c: &Collection,
    feed: FeedId,
) -> Result<BTreeSet<String>, CollectionError> {
    let mut query = c.db().prepare(
        "SELECT DISTINCT w.item_guid FROM grant_writes w
         JOIN feed_grants g ON g.id = w.feed_grant_id
         WHERE g.feed_id = ?1 AND w.change = 'create'",
    )?;
    Ok(query
        .query_map([feed.0], |row| row.get(0))?
        .collect::<Result<_, _>>()?)
}

/// Find a live item by GUID.
#[must_use]
pub fn live_item<'a>(feed: &'a Feed, guid: &str) -> Option<&'a LiveItem> {
    feed.live_items
        .iter()
        .map(|e| &e.value)
        .find(|l| l.item.guid.as_deref() == Some(guid))
}

/// Check that one live item changes only in the permitted fields (ADR 0328 item 24).
#[must_use]
pub fn covered(before: &Feed, after: &Feed, guid: &str, now: i64) -> bool {
    let old: Vec<_> = before
        .live_items
        .iter()
        .filter(|e| e.item.guid.as_deref() == Some(guid))
        .collect();
    let new: Vec<_> = after
        .live_items
        .iter()
        .filter(|e| e.item.guid.as_deref() == Some(guid))
        .collect();
    match (old.as_slice(), new.as_slice()) {
        ([], [new]) => {
            let mut allowed = crate::live::new_live_item("", "");
            allowed.item.guid = Some(guid.to_owned());
            copy_fields(&mut allowed, &new.value);
            crate::live::keep_stream_alternate(None, &mut allowed);
            if !keep_checked_alternates(&mut allowed, &new.value) {
                return false;
            }
            if new.status.as_deref() != Some("pending") || allowed != new.value {
                return false;
            }
        }
        ([old], []) => {
            if !matches!(old.status.as_deref(), Some("pending" | "ended")) {
                return false;
            }
        }
        ([old], [new]) => {
            let position = |feed: &Feed| {
                feed.live_items
                    .iter()
                    .position(|e| e.item.guid.as_deref() == Some(guid))
            };
            if position(before) != position(after) {
                return false;
            }
            if old.status.as_deref() == Some("ended") {
                return false;
            }
            let mut allowed = old.value.clone();
            copy_fields(&mut allowed, &new.value);
            if old.status != new.status {
                allowed.end.clone_from(&old.end);
                let Some(next) = new.status.as_deref().and_then(LiveStatus::parse) else {
                    return false;
                };
                if crate::live::set_status(&mut allowed, next, now).is_err() {
                    return false;
                }
            }
            crate::live::keep_stream_alternate(Some(&old.value), &mut allowed);
            if !keep_checked_alternates(&mut allowed, &new.value) {
                return false;
            }
            if allowed != new.value {
                return false;
            }
        }
        _ => return false,
    }
    let mut normalized = after.clone();
    normalized
        .live_items
        .retain(|e| e.item.guid.as_deref() != Some(guid));
    let mut base = before.clone();
    base.live_items
        .retain(|e| e.item.guid.as_deref() != Some(guid));
    normalized.last_build_date.clone_from(&base.last_build_date);
    normalized.generator.clone_from(&base.generator);
    if normalized.live_items.len() != base.live_items.len()
        || !normalized
            .live_items
            .iter()
            .zip(&base.live_items)
            .all(|(a, b)| a.same_content(b))
    {
        return false;
    }
    normalized.live_items.clone_from(&base.live_items);
    normalized == base
}

// Compare the alternate enclosures that the core made (ADR 0353) with the
// sent ones. The XML origin of each entry is not part of the compare.
fn keep_checked_alternates(allowed: &mut LiveItem, actual: &LiveItem) -> bool {
    let expected = &allowed.item.alternate_enclosures;
    let received = &actual.item.alternate_enclosures;
    if expected.len() != received.len()
        || !expected.iter().zip(received).all(|(expected, received)| {
            let mut value = expected.value.clone();
            if value.sources.len() != received.sources.len()
                || !value
                    .sources
                    .iter()
                    .zip(&received.sources)
                    .all(|(a, b)| a.value == b.value)
            {
                return false;
            }
            value.sources.clone_from(&received.sources);
            value == received.value
        })
    {
        return false;
    }
    allowed.item.alternate_enclosures.clone_from(received);
    true
}

fn copy_fields(to: &mut LiveItem, from: &LiveItem) {
    to.item.title.clone_from(&from.item.title);
    to.item.description.clone_from(&from.item.description);
    to.item.image.clone_from(&from.item.image);
    to.item.enclosure.clone_from(&from.item.enclosure);
    to.item.values.clone_from(&from.item.values);
    to.start.clone_from(&from.start);
    to.end.clone_from(&from.end);
    to.content_links.clone_from(&from.content_links);
    to.live_values.clone_from(&from.live_values);
}

/// Check whether a feed permits an unattended feed grant.
#[must_use]
pub fn approval_allowed(
    row: &crate::collection::FeedRow,
    host: &crate::collection::ConnectorRow,
    feed: &Feed,
) -> bool {
    crate::live::accepts_medium(feed.medium.as_deref())
        && row.path.is_some()
        && row.connector_id.is_some()
        && !row.host_deleted
        && !feed.hidden()
        && host.kind != "manual"
        && serde_json::from_str::<serde_json::Value>(&host.config)
            .ok()
            .is_none_or(|config| config["signing"] != "signer")
}

/// Remove an approval whose grant vault could not be made.
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub fn cancel_approval(c: &Collection, id: i64) -> Result<(), CollectionError> {
    c.db()
        .execute("DELETE FROM feed_grants WHERE id=?1", [id])?;
    Ok(())
}

/// A retired show grant and its preserved write records.
#[derive(Debug, Serialize)]
pub struct LegacyGrantHistory {
    /// The old grant ID.
    pub id: i64,
    /// The live item GUID.
    pub item_guid: String,
    /// The former app ID.
    pub app_id: Option<i64>,
    /// The approval time in Unix seconds.
    pub created_at: i64,
    /// The end time in Unix seconds.
    pub ended_at: Option<i64>,
    /// The write and refusal records.
    pub writes: Vec<GrantWrite>,
}

/// Read the history of show grants from before the feed grant migration.
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub fn legacy_history(
    c: &Collection,
    feed: FeedId,
) -> Result<Vec<LegacyGrantHistory>, CollectionError> {
    let mut q=c.db().prepare("SELECT id,item_guid,app_id,created_at,ended_at FROM show_grants WHERE feed_id=?1 ORDER BY id")?;
    let mut history = q
        .query_map([feed.0], |r| {
            Ok(LegacyGrantHistory {
                id: r.get(0)?,
                item_guid: r.get(1)?,
                app_id: r.get(2)?,
                created_at: r.get(3)?,
                ended_at: r.get(4)?,
                writes: Vec::new(),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for grant in &mut history {
        grant.writes = writes(c, grant.id)?;
    }
    Ok(history)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feed::{Entry, Item, ValueBlock};

    fn feed() -> Feed {
        let mut feed = Feed::default();
        let mut item = crate::live::new_live_item("Show", "2026-12-08T10:00:00Z");
        item.item.guid = Some("show".into());
        feed.live_items.push(Entry::new(item));
        feed
    }

    #[test]
    fn approval_requires_a_writable_visible_feed_that_supports_live_items() {
        let mut c = Collection::open_in_memory().unwrap();
        let connector = c.add_connector("local", "Folder", "{}", None).unwrap();
        let id = c.add_feed(None, Some((connector, "album.xml"))).unwrap();
        let row = c.feed(id).unwrap();
        let host = c.connector(connector).unwrap();
        let feed = Feed {
            medium: Some("music".into()),
            ..Feed::default()
        };
        assert!(approval_allowed(&row, &host, &feed));

        let mut blocked = feed.clone();
        blocked.medium = Some("publisher".into());
        assert!(!approval_allowed(&row, &host, &blocked));
        blocked = feed.clone();
        blocked.set_hidden(true);
        assert!(!approval_allowed(&row, &host, &blocked));

        let mut blocked = row.clone();
        blocked.path = None;
        assert!(!approval_allowed(&blocked, &host, &feed));
        blocked = row.clone();
        blocked.connector_id = None;
        assert!(!approval_allowed(&blocked, &host, &feed));
        blocked = row.clone();
        blocked.host_deleted = true;
        assert!(!approval_allowed(&blocked, &host, &feed));

        let mut blocked = host.clone();
        blocked.kind = "manual".into();
        assert!(!approval_allowed(&row, &blocked, &feed));
        blocked = host.clone();
        blocked.config = r#"{"signing":"signer"}"#.into();
        assert!(!approval_allowed(&row, &blocked, &feed));
    }

    #[test]
    fn feed_grants_keep_their_app_and_origin_and_have_no_time_limit() {
        let mut c = Collection::open_in_memory().unwrap();
        let feed = c.add_feed(None, None).unwrap();
        let approved = record(&c, feed, 7, "wss://live.example.com", 1).unwrap();
        assert_eq!(grant_for(&c, feed, 7).unwrap(), Some(approved.clone()));
        assert_eq!(grant_for(&c, feed, 8).unwrap(), None);
        assert!(record(&c, feed, 7, "wss://live.example.com", 2).is_err());
        end(&c, approved.id, 3, "user_removed").unwrap();
        assert_eq!(open_grants(&c).unwrap(), Vec::new());
        assert_eq!(
            grant(&c, approved.id)
                .unwrap()
                .unwrap()
                .end_cause
                .as_deref(),
            Some("user_removed")
        );
        assert_ne!(
            record(&c, feed, 7, "wss://live.example.com", 4).unwrap().id,
            approved.id
        );
    }

    #[test]
    fn a_feed_grant_covers_live_item_fields_creation_and_deletion() {
        let before = feed();
        let mut after = before.clone();
        after.live_items[0].item.title = Some("New title".into());
        after.live_items[0]
            .item
            .values
            .push(Entry::new(ValueBlock::default()));
        assert!(covered(&before, &after, "show", 0));
        after.live_items.clear();
        assert!(covered(&before, &after, "show", 0));
        assert!(covered(&after, &before, "show", 0));
        after = before.clone();
        after.live_items[0].status = Some("live".into());
        assert!(covered(&before, &after, "show", 0));
        let mut removed = after.clone();
        removed.live_items.clear();
        assert!(!covered(&after, &removed, "show", 0));
    }

    #[test]
    fn a_merge_patch_clear_passes_the_diff_check_of_item_24() {
        use crate::live::{FieldPatch, LiveItemPatch};
        let mut before = feed();
        let full: LiveItemPatch = serde_json::from_value(serde_json::json!({
            "description": "A show",
            "image": "https://example.com/show.jpg",
            "end": "2026-12-08T12:00:00Z",
            "content_link": {"url": "https://example.com/watch", "text": "Watch"},
            "value": {"type": "lightning", "method": "lnaddress", "recipients": []},
        }))
        .unwrap();
        full.apply(&mut before.live_items[0]);
        let clear: LiveItemPatch = serde_json::from_value(serde_json::json!({
            "description": null, "image": null, "end": null, "content_link": null, "value": null,
        }))
        .unwrap();
        assert_eq!(clear.description, FieldPatch::Clear);
        assert_eq!(clear.title, FieldPatch::Keep);
        assert_eq!(clear.cleared_required(), None);
        let mut after = before.clone();
        clear.apply(&mut after.live_items[0]);
        let live = &after.live_items[0];
        assert_eq!(live.item.title.as_deref(), Some("Show"));
        assert!(live.item.description.is_none() && live.item.image.is_none() && live.end.is_none());
        assert!(live.content_links.is_empty() && live.item.values.is_empty());
        assert!(covered(&before, &after, "show", 0));
        for field in ["title", "start", "enclosure"] {
            let patch: LiveItemPatch =
                serde_json::from_value(serde_json::json!({ field: null })).unwrap();
            assert_eq!(patch.cleared_required(), Some(field));
        }
    }

    #[test]
    fn a_feed_grant_refuses_channel_values_channel_titles_and_unlisted_item_fields() {
        let before = feed();
        let mut after = before.clone();
        after.title = Some("Changed channel".into());
        assert!(!covered(&before, &after, "show", 0));
        after = before.clone();
        after.values.push(Entry::new(ValueBlock::default()));
        assert!(!covered(&before, &after, "show", 0));
        after = before.clone();
        after.live_items[0].item.pub_date = Some("changed".into());
        assert!(!covered(&before, &after, "show", 0));
        after = before.clone();
        after.items.push(Entry::new(Item::default()));
        assert!(!covered(&before, &after, "show", 0));
        after = before.clone();
        after.live_items[0].status = Some("ended".into());
        assert!(!covered(&before, &after, "show", 0));
    }

    #[test]
    fn granted_write_records_keep_the_item_guid_and_refusal() {
        let mut c = Collection::open_in_memory().unwrap();
        let feed = c.add_feed(None, None).unwrap();
        let grant = record(&c, feed, 7, "wss://live.example.com", 1).unwrap();
        add_record(&c, grant.id, "show", "Tool", &GrantChange::GoLive, None, 2).unwrap();
        add_record(
            &c,
            grant.id,
            "other",
            "Tool",
            &GrantChange::Delete,
            Some("item_live"),
            3,
        )
        .unwrap();
        let list = writes(&c, grant.id).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].item_guid.as_deref(), Some("show"));
        assert_eq!(list[1].item_guid.as_deref(), Some("other"));
        assert_eq!(list[1].cause.as_deref(), Some("item_live"));
    }
}
