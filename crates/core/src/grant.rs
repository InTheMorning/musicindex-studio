//! Show grants (ADR 0303 items 46 to 52).
//!
//! A show grant lets each connected app change the status and the
//! `podcast:liveValue` of one live item of one feed. The approved write of a
//! draft records the grant. Each granted change is then a write with no new
//! diff, through [`crate::pipeline::write_granted`].

use rusqlite::OptionalExtension;
use serde::Serialize;

use crate::collection::{Collection, CollectionError, FeedId};
use crate::datetime::parse_time;
use crate::feed::{Feed, LiveItem};
use crate::live::LiveStatus;

/// The time in seconds that a grant stays active after the `end` of its
/// live item (ADR 0303 item 49). A live item with no `end` uses its
/// `start`.
pub const GRANT_MARGIN: i64 = 24 * 60 * 60;

/// A change that a show grant covers (ADR 0303 item 48).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrantChange {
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
            Self::GoLive => "go_live",
            Self::End => "end",
            Self::SetLiveValue { .. } => "set_live_value",
            Self::RemoveLiveValue { .. } => "remove_live_value",
        }
    }
}

/// One show grant that a write recorded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShowGrant {
    /// The ID of the grant.
    pub id: i64,
    /// The feed of the live item.
    pub feed_id: FeedId,
    /// The `guid` of the live item.
    pub item_guid: String,
    /// The time of the write that recorded the grant, in seconds since the
    /// Unix epoch.
    pub created_at: i64,
    /// The time when the grant ended, or `None` when it did not end.
    pub ended_at: Option<i64>,
    /// The app that the grant names (ADR 0110 item 19). A grant from before
    /// ADR 0110 has none, and it has ended.
    pub app_id: Option<i64>,
    /// The live value origin of that app at the approval (ADR 0110
    /// item 25). A granted live value must be on this origin.
    pub live_value_origin: Option<String>,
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
}

const GRANT_COLUMNS: &str =
    "id, feed_id, item_guid, created_at, ended_at, app_id, live_value_origin";

fn grant_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ShowGrant> {
    Ok(ShowGrant {
        id: row.get(0)?,
        feed_id: FeedId(row.get(1)?),
        item_guid: row.get(2)?,
        created_at: row.get(3)?,
        ended_at: row.get(4)?,
        app_id: row.get(5)?,
        live_value_origin: row.get(6)?,
    })
}

/// Record a grant at a write. The grant names one app and keeps the live
/// value origin of that app at the approval (ADR 0110 items 19 and 25). A
/// grant of the same live item that ended starts again, with no `ended_at`,
/// and with the new app and origin.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn record(
    collection: &Collection,
    feed_id: FeedId,
    item_guid: &str,
    app_id: i64,
    live_value_origin: &str,
    now: i64,
) -> Result<(), CollectionError> {
    collection.db().execute(
        "INSERT INTO show_grants (feed_id, item_guid, created_at, ended_at, app_id, live_value_origin)
         VALUES (?1, ?2, ?3, NULL, ?4, ?5)
         ON CONFLICT (feed_id, item_guid) DO UPDATE
         SET created_at = ?3, ended_at = NULL, app_id = ?4, live_value_origin = ?5",
        rusqlite::params![feed_id.0, item_guid, now, app_id, live_value_origin],
    )?;
    Ok(())
}

/// The grant with this ID, or `None`.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn grant(collection: &Collection, id: i64) -> Result<Option<ShowGrant>, CollectionError> {
    Ok(collection
        .db()
        .query_row(
            &format!("SELECT {GRANT_COLUMNS} FROM show_grants WHERE id = ?1"),
            [id],
            grant_row,
        )
        .optional()?)
}

/// The grant of one live item, or `None`.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn grant_for(
    collection: &Collection,
    feed_id: FeedId,
    item_guid: &str,
) -> Result<Option<ShowGrant>, CollectionError> {
    Ok(collection
        .db()
        .query_row(
            &format!(
                "SELECT {GRANT_COLUMNS} FROM show_grants WHERE feed_id = ?1 AND item_guid = ?2"
            ),
            rusqlite::params![feed_id.0, item_guid],
            grant_row,
        )
        .optional()?)
}

/// The grants of a feed, the oldest first.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn grants(collection: &Collection, feed_id: FeedId) -> Result<Vec<ShowGrant>, CollectionError> {
    let mut statement = collection.db().prepare(&format!(
        "SELECT {GRANT_COLUMNS} FROM show_grants WHERE feed_id = ?1 ORDER BY id"
    ))?;
    let rows = statement.query_map([feed_id.0], grant_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Each grant of each feed that has no `ended_at`, the oldest first. A
/// grant in this list is not always active: see [`active`].
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn open_grants(collection: &Collection) -> Result<Vec<ShowGrant>, CollectionError> {
    let mut statement = collection.db().prepare(&format!(
        "SELECT {GRANT_COLUMNS} FROM show_grants WHERE ended_at IS NULL ORDER BY id"
    ))?;
    let rows = statement.query_map([], grant_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Set `ended_at` of a grant. A grant that ended already keeps its time.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn end(collection: &Collection, id: i64, now: i64) -> Result<(), CollectionError> {
    collection.db().execute(
        "UPDATE show_grants SET ended_at = ?2 WHERE id = ?1 AND ended_at IS NULL",
        rusqlite::params![id, now],
    )?;
    Ok(())
}

/// Record a granted write (ADR 0303 item 52).
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn add_write(
    collection: &Collection,
    grant_id: i64,
    app_name: &str,
    change: &GrantChange,
    now: i64,
) -> Result<(), CollectionError> {
    collection.db().execute(
        "INSERT INTO grant_writes (grant_id, app_name, change, written_at) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![grant_id, app_name, change.as_str(), now],
    )?;
    Ok(())
}

/// Record a refused granted write with its cause (ADR 0110 item 43). The
/// entry is in the list that [`writes`] gives.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn add_refusal(
    collection: &Collection,
    grant_id: i64,
    app_name: &str,
    change: &GrantChange,
    cause: Refusal,
    now: i64,
) -> Result<(), CollectionError> {
    collection.db().execute(
        "INSERT INTO grant_writes (grant_id, app_name, change, written_at, cause)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![grant_id, app_name, change.as_str(), now, cause.as_str()],
    )?;
    Ok(())
}

/// The granted writes of a grant, the oldest first.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn writes(collection: &Collection, grant_id: i64) -> Result<Vec<GrantWrite>, CollectionError> {
    let mut statement = collection.db().prepare(
        "SELECT id, grant_id, app_name, change, written_at, cause FROM grant_writes
         WHERE grant_id = ?1 ORDER BY id",
    )?;
    let rows = statement.query_map([grant_id], |row| {
        Ok(GrantWrite {
            id: row.get(0)?,
            grant_id: row.get(1)?,
            app_name: row.get(2)?,
            change: row.get(3)?,
            written_at: row.get(4)?,
            cause: row.get(5)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// The live item of `feed` with this `guid`, or `None`.
#[must_use]
pub fn live_item<'a>(feed: &'a Feed, item_guid: &str) -> Option<&'a LiveItem> {
    feed.live_items
        .iter()
        .map(|entry| &entry.value)
        .find(|live| live.item.guid.as_deref() == Some(item_guid))
}

/// True when `feed` has a live item with this `guid` and the status
/// `pending`. Only such an item can get a grant in the draft (ADR 0303
/// item 11).
#[must_use]
pub fn is_pending_live_item(feed: &Feed, item_guid: &str) -> bool {
    live_item(feed, item_guid).is_some_and(|live| {
        live.status.as_deref().and_then(LiveStatus::parse) == Some(LiveStatus::Pending)
    })
}

/// The grant of a live item when it is active at `now`, in seconds since
/// the Unix epoch (ADR 0303 item 49). `hosted` is the feed that the host
/// gives now.
///
/// A grant is active when all of these conditions are true:
///
/// - The grant has no `ended_at`.
/// - The live item is in `hosted`, and its status is not `ended`.
/// - `now` is less than 24 hours after the `end` of the live item, or
///   after its `start` when it has no `end`.
///
/// A `start` or an `end` that [`parse_time`] cannot read ends the grant.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn active(
    collection: &Collection,
    feed_id: FeedId,
    item_guid: &str,
    hosted: &Feed,
    now: u64,
) -> Result<Option<ShowGrant>, CollectionError> {
    let Some(grant) = grant_for(collection, feed_id, item_guid)? else {
        return Ok(None);
    };
    if grant.ended_at.is_some() {
        return Ok(None);
    }
    let Some(live) = live_item(hosted, item_guid) else {
        return Ok(None);
    };
    if live.status.as_deref().and_then(LiveStatus::parse) == Some(LiveStatus::Ended) {
        return Ok(None);
    }
    let Some(limit) = grant_limit(live) else {
        return Ok(None);
    };
    let now = i64::try_from(now).unwrap_or(i64::MAX);
    Ok((now < limit).then_some(grant))
}

/// The time when the grant of a live item ends: 24 hours after its `end`,
/// or after its `start` when it has no `end`. Gives `None` when a time is
/// blank or [`parse_time`] cannot read it.
#[must_use]
pub fn grant_limit(live: &LiveItem) -> Option<i64> {
    let start = parse_time(live.start.as_deref()?)?;
    // A blank end is the same as no end, because the editor can send an
    // empty text.
    let end = match live.end.as_deref().map(str::trim) {
        None | Some("") => None,
        Some(text) => Some(parse_time(text)?),
    };
    end.unwrap_or(start).checked_add(GRANT_MARGIN)
}

/// True when the only differences between `before` and `after` are the
/// status, an allowed end time, and the `podcast:liveValue` of the item
/// with this `guid` (ADR 0303 item 48 and ADR 0304 item 14).
/// A status change must also be `pending` to `live` or `live` to `ended`.
/// The function uses `now` to check and set the end time of an ended show.
///
/// The function compares the two typed models. In copies of the two
/// models, it makes the status, end time, and live value of that item, and
/// `lastBuildDate` and `generator`, equal.
/// Then all other parts must be equal. Each other entry also keeps its
/// source element in the compare. Thus a change that the model does not
/// hold also makes the result false.
#[must_use]
pub fn covered(before: &Feed, after: &Feed, item_guid: &str, now: i64) -> bool {
    let (Some(index), Some(after_index)) = (
        only_position(before, item_guid),
        only_position(after, item_guid),
    ) else {
        return false;
    };
    if index != after_index {
        return false;
    }
    let old = &before.live_items[index];
    let new = &after.live_items[index];
    if old.key() != new.key() || !permitted_status(&old.value, &new.value) {
        return false;
    }
    let ending = old.value.status.as_deref() == Some(LiveStatus::Live.as_str())
        && new.value.status.as_deref() == Some(LiveStatus::Ended.as_str());
    let old_end = old.value.end.as_deref();
    let expected_end = if ending
        && (old_end.is_none_or(|end| end.trim().is_empty())
            || old_end.and_then(parse_time).is_some_and(|end| end > now))
    {
        Some(crate::datetime::format_rfc3339(crate::datetime::Moment {
            seconds: now,
            offset_minutes: 0,
        }))
    } else {
        old.value.end.clone()
    };
    if new.value.end != expected_end {
        return false;
    }
    // The entry uses the source from `before`, the model from `after`, and
    // the old status, end time, and live value.
    let mut entry = old.clone();
    entry.value = new.value.clone();
    entry.value.status.clone_from(&old.value.status);
    entry.value.live_values.clone_from(&old.value.live_values);
    entry.value.end.clone_from(&old.value.end);
    let mut changed = after.clone();
    changed.live_items[index] = entry;
    // The new build date is the one other change that a grant covers
    // (ADR 0127 item 21).
    changed.last_build_date.clone_from(&before.last_build_date);
    // The generator is the other one (ADR 0265 item 11).
    changed.generator.clone_from(&before.generator);
    changed == *before
}

/// The position of the one live item with this `guid`. Gives `None` when
/// no live item or more than one live item has it.
fn only_position(feed: &Feed, item_guid: &str) -> Option<usize> {
    let mut found = feed
        .live_items
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.value.item.guid.as_deref() == Some(item_guid))
        .map(|(index, _)| index);
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

/// True when the status does not change, or changes from `pending` to
/// `live` or from `live` to `ended`.
fn permitted_status(before: &LiveItem, after: &LiveItem) -> bool {
    if before.status == after.status {
        return true;
    }
    let parse = |live: &LiveItem| live.status.as_deref().and_then(LiveStatus::parse);
    matches!(
        (parse(before), parse(after)),
        (Some(LiveStatus::Pending), Some(LiveStatus::Live))
            | (Some(LiveStatus::Live), Some(LiveStatus::Ended))
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feed::{ContentLink, Entry, LiveValue};
    use crate::xml::Document;

    const FEED: &str = "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel>\
        <title>Album</title><podcast:guid>g-1</podcast:guid>\
        <item><guid>t-1</guid><title>Track</title></item>\
        <podcast:liveItem status=\"pending\" start=\"2026-11-01T10:00:00Z\" end=\"2026-11-01T12:00:00Z\">\
        <title>Show</title><guid>show-1</guid>\
        <podcast:contentLink href=\"https://example.com/show\">Watch</podcast:contentLink>\
        </podcast:liveItem>\
        <podcast:liveItem status=\"pending\" start=\"2026-11-02T10:00:00Z\">\
        <title>Other</title><guid>show-2</guid>\
        </podcast:liveItem>\
        </channel></rss>";

    fn feed() -> Feed {
        Feed::read(&Document::parse(FEED).unwrap()).unwrap()
    }

    /// The feed after a change of the model, read again from its XML, as
    /// a granted write makes it.
    fn changed(change: impl FnOnce(&mut Feed)) -> Feed {
        let mut doc = Document::parse(FEED).unwrap();
        let mut model = Feed::read(&doc).unwrap();
        change(&mut model);
        model.write(&mut doc).unwrap();
        Feed::read(&Document::parse(&doc.write()).unwrap()).unwrap()
    }

    fn show(feed: &mut Feed) -> &mut LiveItem {
        &mut feed.live_items[0].value
    }

    /// A change of the model for a test case.
    type Change = Box<dyn FnOnce(&mut Feed)>;

    const END: i64 = 1_793_534_400; // 2026-11-01T12:00:00Z
    const ORIGIN: &str = "wss://live.example.com";

    #[test]
    fn a_grant_is_active_until_24_hours_after_the_end() {
        let mut collection = Collection::open_in_memory().unwrap();
        let id = collection.add_feed(None, None).unwrap();
        let hosted = feed();
        let at = |now: i64| active(&collection, id, "show-1", &hosted, now.try_into().unwrap());
        assert_eq!(at(END).unwrap(), None, "no grant yet");
        record(&collection, id, "show-1", 1, ORIGIN, 5).unwrap();
        assert!(at(END).unwrap().is_some());
        assert!(at(END + GRANT_MARGIN - 1).unwrap().is_some());
        assert_eq!(at(END + GRANT_MARGIN).unwrap(), None);
        assert_eq!(at(END + GRANT_MARGIN + 1).unwrap(), None);
        let grant = grant_for(&collection, id, "show-1").unwrap().unwrap();
        end(&collection, grant.id, 9).unwrap();
        assert_eq!(at(END).unwrap(), None, "an ended grant");
        // A new record starts the grant again.
        record(&collection, id, "show-1", 1, ORIGIN, 10).unwrap();
        let again = at(END).unwrap().unwrap();
        assert_eq!(again.id, grant.id);
        assert_eq!(again.ended_at, None);
    }

    #[test]
    fn a_grant_with_no_end_uses_the_start_and_a_bad_time_ends_it() {
        let mut collection = Collection::open_in_memory().unwrap();
        let id = collection.add_feed(None, None).unwrap();
        record(&collection, id, "show-2", 1, ORIGIN, 1).unwrap();
        let start = parse_time("2026-11-02T10:00:00Z").unwrap();
        let mut hosted = feed();
        let now = u64::try_from(start + GRANT_MARGIN - 1).unwrap();
        assert!(
            active(&collection, id, "show-2", &hosted, now)
                .unwrap()
                .is_some()
        );
        let later = now + 1;
        assert_eq!(
            active(&collection, id, "show-2", &hosted, later).unwrap(),
            None
        );
        hosted.live_items[1].value.end = Some(" ".into());
        assert!(
            active(&collection, id, "show-2", &hosted, now)
                .unwrap()
                .is_some()
        );
        hosted.live_items[1].value.end = Some("tomorrow".into());
        assert_eq!(
            active(&collection, id, "show-2", &hosted, now).unwrap(),
            None
        );
        hosted.live_items[1].value.end = None;
        hosted.live_items[1].value.start = Some("2026-11-02T10:00:00".into());
        assert_eq!(
            active(&collection, id, "show-2", &hosted, now).unwrap(),
            None
        );
    }

    #[test]
    fn a_grant_ends_when_the_item_leaves_the_feed_or_has_the_status_ended() {
        let mut collection = Collection::open_in_memory().unwrap();
        let id = collection.add_feed(None, None).unwrap();
        record(&collection, id, "show-1", 1, ORIGIN, 1).unwrap();
        let now = u64::try_from(END).unwrap();
        let mut hosted = feed();
        show(&mut hosted).status = Some("ended".into());
        assert_eq!(
            active(&collection, id, "show-1", &hosted, now).unwrap(),
            None
        );
        let mut hosted = feed();
        hosted.live_items.remove(0);
        assert_eq!(
            active(&collection, id, "show-1", &hosted, now).unwrap(),
            None
        );
    }

    #[test]
    fn the_status_and_the_live_value_are_covered() {
        let now = parse_time("2026-11-01T11:00:00Z").unwrap();
        let before = feed();
        let after = changed(|f| show(f).status = Some("live".into()));
        assert!(covered(&before, &after, "show-1", now));
        let after = changed(|f| {
            show(f).live_values = vec![crate::feed::Entry::new(LiveValue {
                uri: Some("wss://example.com/value".into()),
                protocol: Some("socket.io".into()),
            })];
        });
        assert!(covered(&before, &after, "show-1", now));
        assert!(covered(&before, &before, "show-1", now));
        let live = changed(|f| show(f).status = Some("live".into()));
        let mut ended = changed(|f| show(f).status = Some("ended".into()));
        show(&mut ended).end = Some(crate::datetime::format_rfc3339(crate::datetime::Moment {
            seconds: now,
            offset_minutes: 0,
        }));
        assert!(covered(&live, &ended, "show-1", now));
    }

    #[test]
    fn each_other_change_is_not_covered() {
        let before = feed();
        let cases: Vec<(&str, Change)> = vec![
            ("feed title", Box::new(|f| f.title = Some("New".into()))),
            (
                "track title",
                Box::new(|f| f.items[0].value.title = Some("New".into())),
            ),
            (
                "show title",
                Box::new(|f| show(f).item.title = Some("New".into())),
            ),
            (
                "show start",
                Box::new(|f| show(f).start = Some("2026-11-01T11:00:00Z".into())),
            ),
            ("show end", Box::new(|f| show(f).end = None)),
            (
                "show guid",
                Box::new(|f| show(f).item.guid = Some("x".into())),
            ),
            (
                "content link",
                Box::new(|f| {
                    show(f).content_links.push(Entry::new(ContentLink {
                        href: Some("https://example.com/b".into()),
                        ..ContentLink::default()
                    }));
                }),
            ),
            (
                "other status",
                Box::new(|f| f.live_items[1].value.status = Some("live".into())),
            ),
            (
                "removed show",
                Box::new(|f| {
                    f.live_items.remove(1);
                }),
            ),
            (
                "pending to ended",
                Box::new(|f| show(f).status = Some("ended".into())),
            ),
            (
                "unknown status",
                Box::new(|f| show(f).status = Some("soon".into())),
            ),
            (
                "new track",
                Box::new(|f| f.items.push(Entry::new(crate::feed::Item::default()))),
            ),
        ];
        for (name, change) in cases {
            let after = changed(change);
            assert!(!covered(&before, &after, "show-1", 0), "{name}");
        }
        let after = changed(|f| show(f).status = Some("live".into()));
        assert!(!covered(&before, &after, "show-2", 0), "a different grant");
        assert!(!covered(&before, &after, "missing", 0), "no such item");
        let live = changed(|f| show(f).status = Some("live".into()));
        assert!(!covered(&live, &before, "show-1", 0), "live to pending");
    }

    #[test]
    fn a_change_of_the_order_of_the_live_items_is_not_covered() {
        let before = feed();
        let after = changed(|f| f.live_items.swap(0, 1));
        assert!(!covered(&before, &after, "show-1", 0));
    }

    #[test]
    fn the_writes_of_a_grant_are_kept_in_sequence() {
        let mut collection = Collection::open_in_memory().unwrap();
        let id = collection.add_feed(None, None).unwrap();
        record(&collection, id, "show-1", 1, ORIGIN, 1).unwrap();
        let grant = grant_for(&collection, id, "show-1").unwrap().unwrap();
        add_write(&collection, grant.id, "Tool", &GrantChange::GoLive, 2).unwrap();
        add_write(&collection, grant.id, "Tool", &GrantChange::End, 3).unwrap();
        let changes: Vec<String> = writes(&collection, grant.id)
            .unwrap()
            .into_iter()
            .map(|w| w.change)
            .collect();
        assert_eq!(changes, ["go_live", "end"]);
        assert_eq!(
            open_grants(&collection).unwrap(),
            std::slice::from_ref(&grant)
        );
        assert_eq!(
            grants(&collection, id).unwrap(),
            std::slice::from_ref(&grant)
        );
        assert_eq!(super::grant(&collection, grant.id).unwrap(), Some(grant));
    }

    #[test]
    fn a_grant_keeps_its_app_and_its_origin_and_a_new_record_replaces_them() {
        let mut collection = Collection::open_in_memory().unwrap();
        let id = collection.add_feed(None, None).unwrap();
        record(&collection, id, "show-1", 7, ORIGIN, 1).unwrap();
        let grant = grant_for(&collection, id, "show-1").unwrap().unwrap();
        assert_eq!(grant.app_id, Some(7));
        assert_eq!(grant.live_value_origin.as_deref(), Some(ORIGIN));
        end(&collection, grant.id, 2).unwrap();
        record(&collection, id, "show-1", 8, "https://other.example.com", 3).unwrap();
        let again = grant_for(&collection, id, "show-1").unwrap().unwrap();
        assert_eq!(
            (again.id, again.app_id, again.ended_at),
            (grant.id, Some(8), None)
        );
        assert_eq!(
            again.live_value_origin.as_deref(),
            Some("https://other.example.com")
        );
    }

    #[test]
    fn a_refused_write_is_in_the_list_with_its_cause() {
        let mut collection = Collection::open_in_memory().unwrap();
        let id = collection.add_feed(None, None).unwrap();
        record(&collection, id, "show-1", 1, ORIGIN, 1).unwrap();
        let grant = grant_for(&collection, id, "show-1").unwrap().unwrap();
        add_write(&collection, grant.id, "Tool", &GrantChange::GoLive, 2).unwrap();
        add_refusal(
            &collection,
            grant.id,
            "Tool",
            &GrantChange::End,
            Refusal::DraftWithChanges,
            3,
        )
        .unwrap();
        let list = writes(&collection, grant.id).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].cause, None);
        assert_eq!(list[1].cause.as_deref(), Some("draft_with_changes"));
        assert_eq!((list[1].change.as_str(), list[1].written_at), ("end", 3));
        for (cause, text) in [
            (Refusal::GrantEnded, "grant_ended"),
            (Refusal::LiveValueRefused, "live_value_invalid"),
            (Refusal::VaultNotOpen, "vault_not_open"),
        ] {
            assert_eq!(cause.as_str(), text);
        }
    }
}
