//! The check for a change from outside Studio (ADR 0259).
//!
//! The check reads the public address of a feed, so it needs no vault. It
//! compares the bytes with the last file that Studio read or wrote. It writes
//! nothing to a host and changes no draft. A change still goes through a new
//! read or the merge of ADR 0129.

use crate::announce::{self, AnnouncementState};
use crate::collection::{Collection, CollectionError, ConnectorId, FeedId, FeedRow, OutsideRow};
use crate::digest::sha256_hex;
use crate::discover::MAX_FEED_BYTES;
use crate::feed::Feed;
use crate::inventory::is_placeholder_address;
use crate::media::plain_address;
use crate::musicindex::IndexFeed;
use crate::web::Web;
use crate::xml::Document;

const SETTING: &str = "check_outside";

/// The app that wrote a hosted feed and its build time.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Writer {
    /// The channel `generator` text.
    pub text: Option<String>,
    /// The Studio version when the writer is Studio.
    pub studio_version: Option<String>,
    /// True when a newer Studio wrote the feed.
    pub newer: Option<bool>,
    /// The channel `lastBuildDate` as Unix seconds.
    pub written_at: Option<i64>,
}

/// Read the writer details from hosted feed bytes (ADR 0269 items 1 to 4).
#[must_use]
pub fn writer(bytes: &[u8]) -> Option<Writer> {
    writer_for_version(bytes, env!("CARGO_PKG_VERSION"))
}

/// Read writer details against the version of the running Studio.
#[must_use]
pub fn writer_for_version(bytes: &[u8], running_version: &str) -> Option<Writer> {
    let document = Document::parse_bytes(bytes).ok()?;
    let feed = Feed::read(&document).ok()?;
    let studio_version = feed
        .generator
        .as_deref()
        .and_then(|text| text.strip_prefix("Music Index Studio "))
        .and_then(|version| semver::Version::parse(version).ok());
    let newer = studio_version.as_ref().and_then(|version| {
        semver::Version::parse(running_version)
            .ok()
            .map(|running| version.cmp_precedence(&running).is_gt())
    });
    Some(Writer {
        text: feed.generator,
        studio_version: studio_version.map(|version| version.to_string()),
        newer,
        written_at: feed
            .last_build_date
            .as_deref()
            .and_then(crate::datetime::parse_rfc2822)
            .map(|date| date.seconds),
    })
}

/// The podping state for one address announced by the last move.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct MoveAnnouncement {
    /// The address that Studio announced.
    pub url: String,
    /// `waiting`, `sent`, `failed`, or `not_sent`.
    pub state: &'static str,
    /// The next send time for a waiting announcement.
    pub send_at: Option<i64>,
    /// The completion time for a sent or failed announcement.
    pub finished_at: Option<i64>,
    /// The last error of a failed announcement.
    pub error: Option<String>,
}

/// The last feed move that Studio completed and its announcement states.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct LastWrittenMove {
    /// The address of the feed before the move.
    pub from_url: Option<String>,
    /// The time of the move, in seconds after the Unix epoch.
    pub moved_at: i64,
    /// The announcement state of the address that a move announces.
    pub announcements: Vec<MoveAnnouncement>,
}

/// The last write of a feed with no move, and the state of its podping.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct LastWrite {
    /// The stored confirmation from Music Index.
    pub index_known_read: bool,
    /// The time of the write, in seconds after the Unix epoch.
    pub written_at: i64,
    /// The `lastBuildDate` of the written file, in seconds after the Unix
    /// epoch (ADR 0175 item 10).
    #[serde(skip)]
    pub build_date: Option<i64>,
    /// The state of each podping of the write.
    pub announcements: Vec<MoveAnnouncement>,
}

/// Give the last write of a feed and the state of its podping.
///
/// The function gives nothing when the last write was a move, because the
/// notice of ADR 0184 shows that write. It gives nothing when the write
/// planned no podping. A podping that the user sent after the write, with
/// no write, counts for the write.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn last_write(
    collection: &Collection,
    row: &FeedRow,
) -> Result<Option<LastWrite>, CollectionError> {
    let Some(write) = collection.feed_write(row.id)? else {
        return Ok(None);
    };
    if collection
        .written_feed_move(row.id)?
        .is_some_and(|movement| movement.moved_at >= write.written_at)
    {
        return Ok(None);
    }
    let announcements = announce::recent(collection, row.id)?
        .into_iter()
        .filter(|announcement| announcement.podping && announcement.created_at >= write.written_at)
        .map(announcement_state)
        .collect::<Vec<_>>();
    if announcements.is_empty() {
        return Ok(None);
    }
    Ok(Some(LastWrite {
        index_known_read: write.index_read_at.is_some(),
        written_at: write.written_at,
        build_date: write.build_date,
        announcements,
    }))
}

fn announcement_state(announcement: announce::Announcement) -> MoveAnnouncement {
    let (state, send_at, finished_at, error) = match announcement.state {
        AnnouncementState::Waiting | AnnouncementState::Sending => {
            ("waiting", Some(announcement.next_at), None, None)
        }
        AnnouncementState::Sent => ("sent", None, announcement.finished_at, None),
        AnnouncementState::Failed => (
            "failed",
            None,
            announcement.finished_at,
            announcement.last_error,
        ),
    };
    MoveAnnouncement {
        url: announcement.url,
        state,
        send_at,
        finished_at,
        error,
    }
}

/// Tell if the Music Index address is the source of the last written move.
#[must_use]
pub fn index_is_move_source(index_url: Option<&str>, movement: Option<&LastWrittenMove>) -> bool {
    let (Some(index_url), Some(from_url)) = (
        index_url,
        movement.and_then(|movement| movement.from_url.as_deref()),
    ) else {
        return false;
    };
    plain_address(index_url.trim()) == plain_address(from_url.trim())
}

/// Give the last completed move and its queued announcement states (ADR 0184
/// items 3 and 5).
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn last_written_move(
    collection: &Collection,
    row: &FeedRow,
) -> Result<Option<LastWrittenMove>, CollectionError> {
    let Some(movement) = collection.written_feed_move(row.id)? else {
        return Ok(None);
    };
    let queued = announce::recent(collection, row.id)?;
    let announced_at_move = |url: &str| {
        queued.iter().find(|announcement| {
            announcement.url == url && announcement.created_at >= movement.moved_at
        })
    };
    let mut announcements = Vec::new();
    let url = movement.from_url.as_deref().or(row.public_url.as_deref());
    if let Some(url) = url {
        let status = match announced_at_move(url) {
            Some(announcement) => match announcement.state {
                AnnouncementState::Waiting | AnnouncementState::Sending => MoveAnnouncement {
                    url: url.to_owned(),
                    state: "waiting",
                    send_at: Some(announcement.next_at),
                    finished_at: None,
                    error: None,
                },
                AnnouncementState::Sent => MoveAnnouncement {
                    url: url.to_owned(),
                    state: "sent",
                    send_at: None,
                    finished_at: announcement.finished_at,
                    error: None,
                },
                AnnouncementState::Failed => MoveAnnouncement {
                    url: url.to_owned(),
                    state: "failed",
                    send_at: None,
                    finished_at: announcement.finished_at,
                    error: announcement.last_error.clone(),
                },
            },
            None => MoveAnnouncement {
                url: url.to_owned(),
                state: "not_sent",
                send_at: None,
                finished_at: None,
                error: None,
            },
        };
        announcements.push(status);
    }
    Ok(Some(LastWrittenMove {
        from_url: movement.from_url,
        moved_at: movement.moved_at,
        announcements,
    }))
}

/// What the check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutsideResult {
    /// The hosted file is the file that Studio knows.
    Same,
    /// The hosted file has different bytes.
    Changed {
        /// The public build date, as Unix seconds.
        public_date: Option<i64>,
        /// The build date of the copy in Studio, as Unix seconds.
        studio_date: Option<i64>,
    },
    /// The hosted file names a new address in `itunes:new-feed-url`.
    Moved {
        /// The new address.
        url: String,
    },
}

impl OutsideResult {
    /// Give the public and Studio build dates of a changed file (ADR 0343 item 3).
    #[must_use]
    pub const fn dates(&self) -> (Option<i64>, Option<i64>) {
        match self {
            Self::Changed {
                public_date,
                studio_date,
            } => (*public_date, *studio_date),
            _ => (None, None),
        }
    }

    /// Give the date direction for a changed file (ADR 0343 item 3).
    #[must_use]
    pub fn direction(&self) -> Option<&'static str> {
        match self {
            Self::Changed {
                public_date: Some(public),
                studio_date: Some(studio),
            } if public > studio => Some("newer"),
            Self::Changed {
                public_date: Some(public),
                studio_date: Some(studio),
            } if public < studio => Some("older"),
            Self::Changed { .. } => Some("differs"),
            _ => None,
        }
    }
}

fn build_date(bytes: &[u8]) -> Option<i64> {
    writer(bytes).and_then(|writer| writer.written_at)
}

fn changed(public_date: Option<i64>, studio_date: Option<i64>) -> OutsideResult {
    OutsideResult::Changed {
        public_date,
        studio_date,
    }
}

fn result_dates(check: &mut OutsideRow, result: &OutsideResult) {
    (check.public_date, check.studio_date) = result.dates();
}

/// True unless the user cleared the check box of ADR 0259 item 10.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn is_on(collection: &Collection) -> Result<bool, CollectionError> {
    Ok(collection
        .setting(SETTING)?
        .and_then(|value| value.as_bool())
        .unwrap_or(true))
}

/// Set the check box of ADR 0259 item 10.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn set_on(collection: &Collection, on: bool) -> Result<(), CollectionError> {
    collection.set_setting(SETTING, &serde_json::Value::Bool(on))
}

/// The address to read, or `None` for a feed with no public address (ADR 0259
/// item 6).
#[must_use]
pub fn address_of(row: &FeedRow) -> Option<String> {
    row.public_url
        .as_deref()
        .filter(|url| !is_placeholder_address(url))
        .map(|url| plain_address(url).into_owned())
}

/// Give the folder address when it differs from the public feed address.
#[must_use]
pub fn folder_address(row: &FeedRow) -> Option<String> {
    // A feed with no file host has no folder. The collection can keep the
    // folder address of an earlier file host (ADR 0211 item 14).
    row.connector_id?;
    let url = row
        .address_differences
        .iter()
        .find(|address| address.source == crate::address::AddressSource::Folder)?
        .url
        .as_str();
    (address_of(row).as_deref() != Some(plain_address(url).as_ref()))
        .then(|| plain_address(url).into_owned())
}

/// The folder result when the feed address and the folder address give the
/// same bytes (ADR 0291 item 20).
pub const FOLDER_SAME: &str = "same";

/// Compare the reads of the feed address and of the folder address (ADR 0291
/// items 19 to 22). The result is `None` when the feed has no folder address.
/// A difference of more than `www.` gives `different_address`.
#[must_use]
pub fn folder_result(
    address: &str,
    folder_url: Option<&str>,
    hosted: Option<&[u8]>,
    folder_hosted: Option<&[u8]>,
) -> Option<&'static str> {
    let url = folder_url?;
    if !crate::address::differs_only_by_www(address, url) {
        return Some("different_address");
    }
    Some(match (hosted, folder_hosted) {
        (Some(feed), Some(folder)) if feed == folder => FOLDER_SAME,
        (Some(_), Some(_)) => "different_files",
        _ => "read_failed",
    })
}

/// Record the result of a comparison with the folder address.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn record_folder_result(
    collection: &Collection,
    id: FeedId,
    result: Option<&str>,
) -> Result<(), CollectionError> {
    let mut row = collection.outside_check(id)?.unwrap_or_default();
    row.folder_result = result.map(str::to_owned);
    collection.set_outside_check(id, &row)
}

/// Find a connected file host and the path on it that give `url`. The
/// function uses the folder address of each file host, so it opens no file
/// host and needs no vault (ADR 0211 items 2 and 11).
#[must_use]
pub fn host_for_address(
    connectors: &[crate::collection::ConnectorRow],
    url: &str,
) -> Option<(ConnectorId, String)> {
    let target = plain_address(url.trim());
    connectors.iter().find_map(|row| {
        let folder = crate::address::folder_url(row)?;
        let folder = plain_address(folder.trim());
        let path = target
            .strip_prefix(folder.trim_end_matches('/'))?
            .strip_prefix('/')?;
        (!path.is_empty()).then(|| (row.id, path.to_owned()))
    })
}

/// Find the one connected file host that gives each enclosure address of the
/// feed (ADR 0229 items 1 and 2). A feed with no enclosure gives `None`. An
/// address with no host, or with a different host, gives `None`.
#[must_use]
pub fn media_host(
    connectors: &[crate::collection::ConnectorRow],
    feed: &Feed,
) -> Option<ConnectorId> {
    let mut host = None;
    for entry in &feed.items {
        let Some(url) = entry
            .value
            .enclosure
            .as_ref()
            .and_then(|enclosure| enclosure.url.as_deref())
        else {
            continue;
        };
        let (connector, _) = host_for_address(connectors, url)?;
        if *host.get_or_insert(connector) != connector {
            return None;
        }
    }
    host
}

/// Compare the order of the track GUIDs that both feeds contain.
#[must_use]
pub fn track_order_changed(base: &Feed, public: &Feed) -> bool {
    fn guids(feed: &Feed) -> Vec<&str> {
        feed.items
            .iter()
            .filter_map(|item| item.value.guid.as_deref())
            .collect()
    }
    let base = guids(base);
    let public = guids(public);
    let base_guids: std::collections::HashSet<_> = base.iter().copied().collect();
    let public_guids: std::collections::HashSet<_> = public.iter().copied().collect();
    base.into_iter()
        .filter(|guid| public_guids.contains(guid))
        .ne(public.into_iter().filter(|guid| base_guids.contains(guid)))
}

/// Why Studio refused to follow a move.
#[derive(Debug)]
pub enum FollowMoveError {
    /// The feed has a different `podcast:guid`.
    OtherGuid,
    /// A collection update failed.
    Collection(CollectionError),
    /// The draft move failed.
    Pipeline(crate::pipeline::PipelineError),
}

/// Apply a public read after the network request ends.
///
/// # Errors
///
/// Gives `Collection` or `Pipeline` when an update fails. Gives `OtherGuid`
/// when the feed identity differs.
pub fn follow_move_read(
    collection: &mut Collection,
    row: &FeedRow,
    read: &crate::discover::PublicFeed,
) -> Result<bool, FollowMoveError> {
    if row.podcast_guid != read.feed.podcast_guid {
        return Err(FollowMoveError::OtherGuid);
    }
    let connectors = collection
        .connectors()
        .map_err(FollowMoveError::Collection)?;
    let new_host = host_for_address(&connectors, &read.url);
    let old = row.connector_id.zip(row.path.clone());
    if let Some((connector, path)) = old {
        collection
            .add_feed_pointer(connector, &path, row.id)
            .map_err(FollowMoveError::Collection)?;
    }
    if let Some((connector_id, path)) = &new_host {
        collection
            .set_feed_location(row.id, *connector_id, path, Some(&read.url))
            .map_err(FollowMoveError::Collection)?;
        // The release files host follows the media only when one host gives
        // each media address. Else it stays (ADR 0229 items 1 and 2).
        if let Some(media) = media_host(&connectors, &read.feed) {
            collection
                .set_files_connector(row.id, Some(media))
                .map_err(FollowMoveError::Collection)?;
        }
    } else {
        collection
            .clear_feed_location(row.id)
            .map_err(FollowMoveError::Collection)?;
    }
    collection
        .set_address(row.id, crate::address::AddressSource::Read, Some(&read.url))
        .map_err(FollowMoveError::Collection)?;
    collection
        .record_state(row.id, &read.feed, &read.version)
        .map_err(FollowMoveError::Collection)?;
    record_read(collection, row.id, &read.bytes).map_err(FollowMoveError::Collection)?;
    crate::pipeline::sync_public_folder(collection, row.id, &read.bytes)
        .map_err(FollowMoveError::Pipeline)?;
    crate::pipeline::save_public_snapshot(collection, row.id, read)
        .map_err(FollowMoveError::Collection)?;
    crate::pipeline::move_unedited_draft(collection, row.id, &read.bytes, &read.version)
        .map_err(FollowMoveError::Pipeline)?;
    Ok(new_host.is_none())
}

/// Read the hosted file. A failed read gives `None`, and the earlier result
/// stays (ADR 0259 item 7).
#[must_use]
pub fn read_hosted(web: &Web, url: &str) -> Option<Vec<u8>> {
    read_hosted_file(web, url).ok().map(|file| file.bytes)
}

/// Read the hosted file with its time, and keep the cause of a failed read.
///
/// # Errors
///
/// Gives the [`crate::web::WebError`] of the read.
pub fn read_hosted_file(web: &Web, url: &str) -> Result<crate::web::WebFile, crate::web::WebError> {
    let limit = u64::try_from(MAX_FEED_BYTES).unwrap_or(u64::MAX);
    web.get(url, limit)
}

/// Record the bytes that Studio read from a host. The result of an earlier
/// check ends.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn record_read(
    collection: &Collection,
    id: FeedId,
    bytes: &[u8],
) -> Result<(), CollectionError> {
    collection.set_outside_check(
        id,
        &OutsideRow {
            seen_sha: Some(sha256_hex(&[bytes])),
            seen_date: build_date(bytes),
            ..OutsideRow::default()
        },
    )
}

/// Record the bytes of a write. A public address can give the file from
/// before for a short time, so those bytes are not a change.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn record_write(
    collection: &Collection,
    id: FeedId,
    bytes: &[u8],
) -> Result<(), CollectionError> {
    let before = collection.outside_check(id)?.unwrap_or_default();
    collection.set_outside_check(
        id,
        &OutsideRow {
            seen_sha: Some(sha256_hex(&[bytes])),
            seen_date: build_date(bytes),
            previous_sha: before.seen_sha,
            ..OutsideRow::default()
        },
    )
}

/// End the choice **Keep This File Host** when the public file changed again
/// (ADR 0370 item 14). A later return to the kept file is a new change. The
/// stored choice is `PUBLIC`, `FOLDER:PUBLIC` or `FOLDER:`. The last form has no
/// public file, so it covers the public file that Studio knew.
fn end_old_choice(check: &mut OutsideRow, public_sha: &str) {
    let known = check.seen_sha.is_none()
        || check.seen_sha.as_deref() == Some(public_sha)
        || check.previous_sha.as_deref() == Some(public_sha);
    if check
        .kept_sha
        .as_deref()
        .is_some_and(|kept| match kept.rsplit(':').next() {
            Some("") => !known,
            kept_public => kept_public != Some(public_sha),
        })
    {
        check.kept_sha = None;
    }
}

/// Compare the hosted bytes with the last file that Studio knows, and keep the
/// result. A feed with no record takes these bytes as its start.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn apply_read(
    collection: &Collection,
    row: &FeedRow,
    bytes: &[u8],
) -> Result<OutsideResult, CollectionError> {
    let sha = sha256_hex(&[bytes]);
    let mut check = collection.outside_check(row.id)?.unwrap_or_default();
    end_old_choice(&mut check, &sha);
    let known = check.seen_sha.is_none()
        || check.seen_sha.as_deref() == Some(sha.as_str())
        || check.previous_sha.as_deref() == Some(sha.as_str())
        || check.kept_sha.as_deref().is_some_and(|kept| {
            // A choice for a folder file also names the public file. It
            // stays when the next read of the folder fails (ADR 0370 item 14).
            kept.rsplit(':').next() == Some(sha.as_str())
        });
    if check.seen_sha.is_none() {
        check.seen_sha = Some(sha.clone());
        check.seen_date = build_date(bytes);
    }
    let result = if known {
        OutsideResult::Same
    } else {
        match compare(row, bytes) {
            OutsideResult::Changed { .. } => changed(build_date(bytes), check.seen_date),
            result => result,
        }
    };
    check.result_sha = (result != OutsideResult::Same).then_some(sha);
    check.moved_url = match &result {
        OutsideResult::Moved { url } => Some(url.clone()),
        _ => None,
    };
    check.changed = result != OutsideResult::Same;
    result_dates(&mut check, &result);
    collection.set_outside_check(row.id, &check)?;
    Ok(result)
}

/// Store a result for bytes read from the folder address.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn apply_result(
    collection: &Collection,
    id: FeedId,
    bytes: &[u8],
    result: OutsideResult,
) -> Result<OutsideResult, CollectionError> {
    apply_folder_result(collection, id, bytes, None, result)
}

/// Keep a folder result with the version of the public file, when available.
///
/// # Errors
///
/// Gives a collection error when SQLite fails.
pub fn apply_folder_result(
    collection: &Collection,
    id: FeedId,
    bytes: &[u8],
    public_bytes: Option<&[u8]>,
    result: OutsideResult,
) -> Result<OutsideResult, CollectionError> {
    let mut check = collection.outside_check(id)?.unwrap_or_default();
    let folder_sha = sha256_hex(&[bytes]);
    let sha = if let Some(public_bytes) = public_bytes {
        let sha = format!("{folder_sha}:{}", sha256_hex(&[public_bytes]));
        // The user kept the host while the public file had no answer. The
        // choice covers the public file that Studio knew at that time.
        let public_sha = sha256_hex(&[public_bytes]);
        let known = check.seen_sha.is_none()
            || check.seen_sha.as_deref() == Some(public_sha.as_str())
            || check.previous_sha.as_deref() == Some(public_sha.as_str());
        if known && check.kept_sha == Some(format!("{folder_sha}:")) {
            check.kept_sha = Some(sha.clone());
        }
        end_old_choice(&mut check, &public_sha);
        // The choice covers this public file, and the folder reports the same
        // move. The folder had no answer at the choice, or its file changed.
        let same_move = matches!(&result, OutsideResult::Moved { url }
            if new_address(public_bytes).is_some_and(|kept| plain_address(&kept) == plain_address(url.trim())));
        let covers = |kept: &str| kept.rsplit(':').next() == Some(public_sha.as_str());
        if same_move && check.kept_sha.as_deref().is_some_and(covers) {
            check.kept_sha = Some(sha.clone());
        }
        sha
    } else {
        [check.result_sha.as_deref(), check.kept_sha.as_deref()]
            .into_iter()
            .flatten()
            .find(|sha| {
                sha.strip_prefix(&folder_sha)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with(':'))
            })
            .map_or_else(|| format!("{folder_sha}:"), str::to_owned)
    };
    // "Keep This File Host" hides the result until the file changes again
    // (ADR 0343 item 5).
    let result = if check.kept_sha.as_deref() == Some(sha.as_str()) {
        OutsideResult::Same
    } else {
        result
    };
    if check.seen_sha.is_none() {
        let seen = public_bytes.unwrap_or(bytes);
        check.seen_sha = Some(sha256_hex(&[seen]));
        check.seen_date = build_date(seen);
    }
    let result = match result {
        OutsideResult::Changed { .. } => changed(build_date(bytes), check.seen_date),
        result => result,
    };
    check.result_sha = (result != OutsideResult::Same).then_some(sha);
    check.moved_url = match &result {
        OutsideResult::Moved { url } => Some(url.clone()),
        _ => None,
    };
    check.changed = result != OutsideResult::Same;
    result_dates(&mut check, &result);
    collection.set_outside_check(id, &check)?;
    Ok(result)
}

/// The result of the last check, for a read that failed.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn stored_result(
    collection: &Collection,
    id: FeedId,
) -> Result<OutsideResult, CollectionError> {
    let check = collection.outside_check(id)?.unwrap_or_default();
    Ok(match (check.changed, check.moved_url) {
        (_, Some(url)) => OutsideResult::Moved { url },
        (true, None) => changed(check.public_date, check.studio_date),
        (false, None) => OutsideResult::Same,
    })
}

/// Give the address in the stored move result.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn stored_move_address(
    collection: &Collection,
    id: FeedId,
) -> Result<Option<String>, CollectionError> {
    Ok(collection.outside_check(id)?.and_then(|row| row.moved_url))
}

/// "Keep This File Host": hide the result until the hosted file changes again
/// (ADR 0343 item 5).
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn keep(collection: &Collection, id: FeedId) -> Result<(), CollectionError> {
    let mut check = collection.outside_check(id)?.unwrap_or_default();
    check.kept_sha = check.result_sha.take();
    check.changed = false;
    check.moved_url = None;
    collection.set_outside_check(id, &check)
}

/// Give the address in the move link of a feed file.
fn new_address(bytes: &[u8]) -> Option<String> {
    let document = Document::parse_bytes(bytes).ok()?;
    let url = Feed::read(&document).ok()?.new_feed_url?;
    Some(url.trim().to_owned())
}

/// Compare public feed bytes with the feed state.
#[must_use]
pub fn compare(row: &FeedRow, bytes: &[u8]) -> OutsideResult {
    let new_url = new_address(bytes);
    let plain = |text: &str| plain_address(text.trim()).into_owned();
    let Some(new_url) = new_url else {
        return changed(build_date(bytes), None);
    };
    let is_own = row
        .public_url
        .as_deref()
        .is_some_and(|own| plain(own) == plain(&new_url));
    let known = row
        .new_feed_url
        .as_deref()
        .is_some_and(|old| plain(old) == plain(&new_url));
    if is_own || known {
        changed(build_date(bytes), None)
    } else {
        OutsideResult::Moved { url: new_url }
    }
}

/// Compare a folder file with its public address, allowing a move already
/// recorded as the feed public address.
#[must_use]
pub fn compare_folder(row: &FeedRow, bytes: &[u8], folder_url: &str) -> OutsideResult {
    if let OutsideResult::Moved { url } = compare(row, bytes) {
        return OutsideResult::Moved { url };
    }
    match new_address(bytes) {
        Some(url) if plain_address(url.trim()) != plain_address(folder_url.trim()) => {
            OutsideResult::Moved { url }
        }
        _ => changed(build_date(bytes), None),
    }
}

/// The address that musicindex gives for this feed when it is different from
/// the public address (ADR 0259 item 5). No address gives `None`.
#[must_use]
pub fn index_difference(row: &FeedRow, found: &IndexFeed) -> Option<String> {
    let own = address_of(row)?;
    let found = found.url.as_deref()?;
    (plain_address(found.trim()) != own.trim()).then(|| found.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connector::LocalFolder;
    use std::fmt::Write as _;

    #[test]
    fn public_dates_give_direction_and_survive_stored_results() {
        let dated = |date: Option<&str>, extra: &str| {
            body(&format!(
                "{}<description>{extra}</description>",
                date.map(|date| format!("<lastBuildDate>{date}</lastBuildDate>"))
                    .unwrap_or_default()
            ))
        };
        let early = "Tue, 15 Dec 2026 10:00:00 +0000";
        let late = "Tue, 15 Dec 2026 11:00:00 +0000";
        for (studio, public, direction) in [
            (Some(early), Some(late), "newer"),
            (Some(late), Some(early), "older"),
            (None, Some(late), "differs"),
            (Some(early), None, "differs"),
            (None, None, "differs"),
            (Some(early), Some(early), "differs"),
        ] {
            for write in [false, true] {
                let (collection, row) = fixture();
                let studio_bytes = dated(studio, "studio");
                if write {
                    record_write(&collection, row.id, &studio_bytes).unwrap();
                } else {
                    record_read(&collection, row.id, &studio_bytes).unwrap();
                }
                let public_bytes = dated(public, "public");
                let expected = changed(build_date(&public_bytes), build_date(&studio_bytes));
                let result = apply_read(&collection, &row, &public_bytes).unwrap();
                assert_eq!(result.direction(), Some(direction));
                assert_eq!(result, expected);
                assert_eq!(stored_result(&collection, row.id).unwrap(), expected);
                let result = apply_result(
                    &collection,
                    row.id,
                    &public_bytes,
                    compare(&row, &public_bytes),
                )
                .unwrap();
                assert_eq!(result, expected);
                assert_eq!(stored_result(&collection, row.id).unwrap(), expected);
            }
        }
    }

    #[test]
    fn first_checks_record_the_seen_date_and_moves_have_no_direction() {
        for folder in [false, true] {
            let (collection, row) = fixture();
            let bytes = body("<lastBuildDate>Tue, 15 Dec 2026 10:00:00 +0000</lastBuildDate>");
            let result = if folder {
                apply_result(
                    &collection,
                    row.id,
                    &bytes,
                    OutsideResult::Moved {
                        url: "https://new.example/feed.xml".into(),
                    },
                )
                .unwrap()
            } else {
                apply_read(&collection, &row, &bytes).unwrap()
            };
            assert_eq!(result.direction(), None);
            assert_eq!(
                collection.outside_check(row.id).unwrap().unwrap().seen_date,
                build_date(&bytes)
            );
        }
    }

    #[test]
    fn folder_result_names_equal_different_failed_and_other_addresses() {
        let address = "https://example.test/feed.xml";
        let folder = "https://www.example.test/feed.xml";
        assert_eq!(
            folder_result(address, Some(folder), Some(b"same"), Some(b"same")),
            Some("same"),
            "ADR 0291 item 20: record equal reads. Fix: compare the bytes."
        );
        assert_eq!(
            folder_result(address, Some(folder), Some(b"feed"), Some(b"folder")),
            Some("different_files"),
            "ADR 0291 item 21: report different bytes. Fix: name different_files."
        );
        assert_eq!(
            folder_result(address, Some(folder), Some(b"feed"), None),
            Some("read_failed"),
            "ADR 0291 item 21: report a failed read. Fix: name read_failed."
        );
        assert_eq!(
            folder_result(
                address,
                Some("https://other.test/feed.xml"),
                Some(b"feed"),
                None
            ),
            Some("different_address"),
            "ADR 0291 item 21: report another address difference. Fix: name different_address."
        );
    }

    const FEED: &str = "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\" xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\"><channel><title>A</title><podcast:guid>g</podcast:guid>ITEM</channel></rss>";

    fn body(extra: &str) -> Vec<u8> {
        FEED.replace("ITEM", extra).into_bytes()
    }

    #[test]
    fn a_read_only_follow_keeps_the_snapshot_when_the_bytes_match() {
        let mut collection = Collection::open_in_memory().unwrap();
        let id = collection
            .add_feed(Some("https://old.example/album.xml"), None)
            .unwrap();
        let bytes = body("");
        let feed = Feed::read(&Document::parse_bytes(&bytes).unwrap()).unwrap();
        let read = crate::discover::PublicFeed {
            version: crate::digest::content_version(&bytes),
            url: "https://new.example/album.xml".to_owned(),
            last_modified: None,
            bytes,
            feed,
        };
        collection
            .record_state(id, &read.feed, &read.version)
            .unwrap();
        let row = collection.feed(id).unwrap();
        assert!(follow_move_read(&mut collection, &row, &read).unwrap());
        let snapshots = collection.snapshots(id).unwrap();
        assert_eq!(
            snapshots.len(),
            1,
            "ADR 0370 item 17. Save the public copy even when its bytes did not change."
        );
        assert_eq!(snapshots[0].version, read.version);
    }

    #[test]
    fn writer_compares_studio_versions_and_reads_the_build_date() {
        let xml = |generator: &str| {
            format!(
                "<rss><channel><generator>{generator}</generator><lastBuildDate>Sun, 06 Nov 1994 08:49:37 GMT</lastBuildDate></channel></rss>"
            )
        };
        let current = "0.1.0-rc.32";
        let answer =
            writer_for_version(xml("Music Index Studio 0.1.0-rc.33").as_bytes(), current).unwrap();
        assert_eq!(
            answer.text.as_deref(),
            Some("Music Index Studio 0.1.0-rc.33")
        );
        assert_eq!(answer.studio_version.as_deref(), Some("0.1.0-rc.33"));
        assert_eq!(answer.newer, Some(true));
        assert_eq!(answer.written_at, Some(784_111_777));
        for version in ["0.1.0-rc.32", "0.1.0-rc.9"] {
            let answer = writer_for_version(
                xml(&format!("Music Index Studio {version}")).as_bytes(),
                current,
            )
            .unwrap();
            assert_eq!(answer.newer, Some(false));
        }
    }

    #[test]
    fn writer_keeps_other_tools_and_missing_tags_unknown() {
        let other = writer(b"<rss><channel><generator>MSP 2.0 - Music Side Project Studio</generator></channel></rss>").unwrap();
        assert_eq!(
            other.text.as_deref(),
            Some("MSP 2.0 - Music Side Project Studio")
        );
        assert_eq!(other.studio_version, None);
        assert_eq!(other.newer, None);
        let missing = writer(b"<rss><channel><title>A</title></channel></rss>").unwrap();
        assert_eq!(missing.text, None);
    }

    #[test]
    fn draft_case_uses_the_shared_edit_rule() {
        let (collection, row) = fixture();
        let base = body("");
        let version = crate::connector::Version::new("v1");
        collection
            .save_draft(
                row.id,
                &crate::collection::DraftRow {
                    base_version: Some(version),
                    base_xml: base.clone(),
                    draft_xml: base.clone(),
                },
            )
            .unwrap();
        assert!(!crate::pipeline::draft_edited(&collection, row.id).unwrap());
        collection
            .save_draft(
                row.id,
                &crate::collection::DraftRow {
                    base_version: Some(crate::connector::Version::new("v1")),
                    base_xml: base.clone(),
                    draft_xml: [base.as_slice(), b"<!-- edit -->"].concat(),
                },
            )
            .unwrap();
        assert!(crate::pipeline::draft_edited(&collection, row.id).unwrap());
    }

    #[test]
    fn an_index_address_matches_the_plain_source_address_of_the_last_move() {
        let movement = LastWrittenMove {
            from_url: Some("https://old.example/a.xml".to_owned()),
            moved_at: 100,
            announcements: Vec::new(),
        };
        assert!(index_is_move_source(
            Some("https://op3.dev/e/old.example/a.xml"),
            Some(&movement)
        ));
        assert!(!index_is_move_source(
            Some("https://other.example/a.xml"),
            Some(&movement)
        ));
    }

    fn fixture() -> (Collection, FeedRow) {
        let mut collection = Collection::open_in_memory().unwrap();
        let id = collection
            .add_feed(Some("https://r2.example/a.xml"), None)
            .unwrap();
        let row = collection.feed(id).unwrap();
        (collection, row)
    }

    fn linked_feed(
        collection: &Collection,
        root: &std::path::Path,
        name: &str,
        base_url: &str,
    ) -> (ConnectorId, LocalFolder) {
        let connector_id = collection
            .add_connector(
                "local",
                name,
                &serde_json::json!({ "root": root, "base_url": base_url }).to_string(),
                None,
            )
            .unwrap();
        (
            connector_id,
            LocalFolder::new(root, Some(base_url.to_owned())),
        )
    }

    fn move_bytes(guid: &str, new_url: &str) -> Vec<u8> {
        format!(
            "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\" xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\"><channel><title>Album</title><podcast:guid>{guid}</podcast:guid><itunes:new-feed-url>{new_url}</itunes:new-feed-url></channel></rss>"
        )
        .into_bytes()
    }

    #[test]
    fn follow_move_read_uses_a_connected_host_and_records_the_old_pointer() {
        let server = crate::testing::TestServer::start(Vec::new());
        let mut collection = Collection::open_in_memory().unwrap();
        let old_root = tempfile::tempdir().unwrap();
        let new_root = tempfile::tempdir().unwrap();
        let old_base = server.url("/old");
        let new_base = server.url("/new");
        let new_url = format!("{new_base}/album.xml");
        let old_url = format!("{old_base}/album.xml");
        let xml = format!(
            r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0" xmlns:atom="http://www.w3.org/2005/Atom"><channel><title>Album</title><podcast:guid>g-1</podcast:guid><atom:link rel="self" href="{old_url}"/></channel></rss>"#
        );
        server.set("/new/album.xml", 200, xml.into_bytes());
        let (old_id, _) = linked_feed(&collection, old_root.path(), "Old", &old_base);
        let (new_id, _) = linked_feed(&collection, new_root.path(), "New", &new_base);
        let id = collection
            .add_feed(Some(&old_url), Some((old_id, "album.xml")))
            .unwrap();
        let read = crate::discover::read_public(&Web::new(), &new_url).unwrap();
        collection
            .record_state(id, &read.feed, &read.version)
            .unwrap();
        let row = collection.feed(id).unwrap();

        let mut collection = collection;
        assert!(
            !follow_move_read(&mut collection, &row, &read).unwrap(),
            "ADR 0211 item 13. Fix: report an editable feed when the new host is connected."
        );
        let followed = collection.feed(id).unwrap();
        assert_eq!(
            followed.public_url.as_deref(),
            Some(new_url.as_str()),
            "ADR 0370 item 17. Use the read address when the self link names the old file."
        );
        assert_eq!(
            followed.connector_id,
            Some(new_id),
            "ADR 0211 item 13. Fix: set the matching connected host."
        );
        assert_eq!(
            followed.path.as_deref(),
            Some("album.xml"),
            "ADR 0211 item 13. Fix: keep the path that gives the new address."
        );
        assert!(
            collection.is_feed_pointer(old_id, "album.xml").unwrap(),
            "ADR 0211 item 13. Fix: record the pointer at the old location."
        );
        assert_eq!(
            stored_result(&collection, id).unwrap(),
            OutsideResult::Same,
            "ADR 0211 item 14. Fix: end the moved result after the follow."
        );
    }

    fn move_bytes_with_media(guid: &str, new_url: &str, media: &[&str]) -> Vec<u8> {
        let mut items = String::new();
        for (n, url) in media.iter().enumerate() {
            let _ = write!(
                items,
                "<item><title>T{n}</title><guid>i{n}</guid><enclosure url=\"{url}\" length=\"1\" type=\"audio/mpeg\"/></item>"
            );
        }
        format!(
            "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\" xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\"><channel><title>Album</title><podcast:guid>{guid}</podcast:guid><itunes:new-feed-url>{new_url}</itunes:new-feed-url>{items}</channel></rss>"
        )
        .into_bytes()
    }

    /// Follow a move to a connected host. The feed gives `media` addresses.
    /// Gives the release files host before and after the follow.
    fn follow_with_media(
        media: impl Fn(&str, &str) -> Vec<String>,
    ) -> (
        Option<ConnectorId>,
        Option<ConnectorId>,
        ConnectorId,
        ConnectorId,
    ) {
        let server = crate::testing::TestServer::start(Vec::new());
        let mut collection = Collection::open_in_memory().unwrap();
        let old_root = tempfile::tempdir().unwrap();
        let new_root = tempfile::tempdir().unwrap();
        let old_base = server.url("/old");
        let new_base = server.url("/new");
        let new_url = format!("{new_base}/album.xml");
        let addresses = media(&old_base, &new_base);
        let refs: Vec<&str> = addresses.iter().map(String::as_str).collect();
        server.set(
            "/new/album.xml",
            200,
            move_bytes_with_media("g-1", &new_url, &refs),
        );
        let (old_id, _) = linked_feed(&collection, old_root.path(), "Old", &old_base);
        let (new_id, _) = linked_feed(&collection, new_root.path(), "New", &new_base);
        let id = collection
            .add_feed(
                Some(&format!("{old_base}/album.xml")),
                Some((old_id, "album.xml")),
            )
            .unwrap();
        let read = crate::discover::read_public(&Web::new(), &new_url).unwrap();
        collection
            .record_state(id, &read.feed, &read.version)
            .unwrap();
        let row = collection.feed(id).unwrap();
        let before = row.files_connector_id;
        follow_move_read(&mut collection, &row, &read).unwrap();
        (
            before,
            collection.feed(id).unwrap().files_connector_id,
            old_id,
            new_id,
        )
    }

    #[test]
    fn follow_move_read_sets_the_files_host_to_the_host_of_each_media_address() {
        let (_, after, _, new_id) =
            follow_with_media(|_, new| vec![format!("{new}/a.mp3"), format!("{new}/b.mp3")]);
        assert_eq!(
            after,
            Some(new_id),
            "ADR 0229 item 1. Fix: set the files host to the host that gives each media address."
        );
    }

    #[test]
    fn follow_move_read_keeps_the_files_host_when_a_media_address_has_no_host() {
        // `set_feed_location` fills an empty files host with the old host.
        let (_, after, old_id, _) = follow_with_media(|_, new| {
            vec![
                format!("{new}/a.mp3"),
                "https://elsewhere.example/b.mp3".to_owned(),
            ]
        });
        assert_eq!(
            after,
            Some(old_id),
            "ADR 0229 item 2. Fix: keep the files host when one media address has no host."
        );
    }

    #[test]
    fn follow_move_read_without_a_host_keeps_an_edited_draft_and_snapshots() {
        let server = crate::testing::TestServer::start(Vec::new());
        let mut collection = Collection::open_in_memory().unwrap();
        let old_root = tempfile::tempdir().unwrap();
        let old_base = server.url("/old");
        let new_url = server.url("/new/album.xml");
        server.set("/new/album.xml", 200, move_bytes("g-1", &new_url));
        let (old_id, _) = linked_feed(&collection, old_root.path(), "Old", &old_base);
        let id = collection
            .add_feed(
                Some(&format!("{old_base}/album.xml")),
                Some((old_id, "album.xml")),
            )
            .unwrap();
        let original = move_bytes("g-1", &new_url);
        let initial_read = crate::discover::read_public(&Web::new(), &new_url).unwrap();
        collection
            .record_state(id, &initial_read.feed, &initial_read.version)
            .unwrap();
        let row = collection.feed(id).unwrap();
        let edited = [original.as_slice(), b"<!-- edit -->"].concat();
        collection
            .save_draft(
                id,
                &crate::collection::DraftRow {
                    base_version: Some(initial_read.version.clone()),
                    base_xml: original.clone(),
                    draft_xml: edited.clone(),
                },
            )
            .unwrap();
        let version = initial_read.version.clone();
        collection.add_snapshot(id, &version, &original).unwrap();
        let before_snapshots = collection.snapshots(id).unwrap();
        let read = initial_read;

        let mut collection = collection;
        assert!(
            follow_move_read(&mut collection, &row, &read).unwrap(),
            "ADR 0211 item 15. Fix: report read-only when no host gives the new address."
        );
        let followed = collection.feed(id).unwrap();
        assert_eq!(
            followed.connector_id, None,
            "ADR 0211 item 15. Fix: clear the old connector for a read-only feed."
        );
        assert_eq!(
            followed.public_url.as_deref(),
            Some(new_url.as_str()),
            "ADR 0211 item 15. Fix: set the public address to the read address."
        );
        assert_eq!(
            folder_address(&followed),
            None,
            "ADR 0211 item 14. Fix: a feed with no file host has no folder address, or the result moved comes back after the follow."
        );
        let draft = collection.draft(id).unwrap().unwrap();
        assert_eq!(
            draft.draft_xml, edited,
            "ADR 0211 item 15. Fix: keep a draft with edits."
        );
        assert_eq!(
            collection.snapshots(id).unwrap(),
            before_snapshots,
            "ADR 0211 item 15. Fix: keep the feed snapshots."
        );
    }

    #[test]
    fn follow_move_read_refuses_a_different_guid_without_changing_the_feed_row() {
        let server = crate::testing::TestServer::start(Vec::new());
        let mut collection = Collection::open_in_memory().unwrap();
        let old_root = tempfile::tempdir().unwrap();
        let old_base = server.url("/old");
        let new_url = server.url("/new/album.xml");
        let old_read_url = server.url("/old/album.xml");
        server.set("/old/album.xml", 200, move_bytes("g-1", &new_url));
        server.set("/new/album.xml", 200, move_bytes("other", &new_url));
        let (old_id, _) = linked_feed(&collection, old_root.path(), "Old", &old_base);
        let id = collection
            .add_feed(
                Some(&format!("{old_base}/album.xml")),
                Some((old_id, "album.xml")),
            )
            .unwrap();
        let initial = crate::discover::read_public(&Web::new(), &old_read_url).unwrap();
        collection
            .record_state(id, &initial.feed, &initial.version)
            .unwrap();
        let row = collection.feed(id).unwrap();
        let read = crate::discover::read_public(&Web::new(), &new_url).unwrap();
        let before = collection.feed(id).unwrap();

        let error = follow_move_read(&mut collection, &row, &read).unwrap_err();
        assert!(
            matches!(error, FollowMoveError::OtherGuid),
            "ADR 0211 item 12. Fix: refuse a move when podcast:guid differs."
        );
        assert_eq!(
            collection.feed(id).unwrap(),
            before,
            "ADR 0211 item 12. Fix: check podcast:guid before changing the feed row."
        );
    }

    #[test]
    fn a_move_keeps_its_time_and_the_state_of_its_queued_podpings() {
        let (collection, row) = fixture();
        collection
            .record_written_feed_move(row.id, Some("https://old.example/a.xml"), 100)
            .unwrap();
        announce::queue(
            &collection,
            row.id,
            &[
                announce::PlannedAnnouncement {
                    url: "https://r2.example/a.xml".to_owned(),
                    podping: true,
                },
                announce::PlannedAnnouncement {
                    url: "https://old.example/a.xml".to_owned(),
                    podping: true,
                },
            ],
            &announce::Timing::DEFAULT,
            100,
        )
        .unwrap();

        let found = last_written_move(&collection, &row).unwrap().unwrap();
        assert_eq!(found.from_url.as_deref(), Some("https://old.example/a.xml"));
        assert_eq!(found.moved_at, 100);
        assert_eq!(
            found.announcements.len(),
            1,
            "ADR 0189 item 3: show one podping line for the address before the move. Fix: select movement.from_url."
        );
        assert_eq!(found.announcements[0].state, "waiting");
        assert_eq!(found.announcements[0].send_at, Some(130));
        assert_eq!(
            found.announcements[0].url, "https://old.example/a.xml",
            "ADR 0189 item 3: show the address before the move. Fix: select movement.from_url."
        );
    }

    fn queue_podping(collection: &Collection, row: &FeedRow, now: u64) {
        announce::queue(
            collection,
            row.id,
            &[announce::PlannedAnnouncement {
                url: "https://r2.example/a.xml".to_owned(),
                podping: true,
            }],
            &announce::Timing::DEFAULT,
            now,
        )
        .unwrap();
    }

    #[test]
    fn last_write_keeps_the_index_confirmation_until_the_next_write() {
        let (collection, row) = fixture();
        collection.record_feed_write(row.id, 100, Some(90)).unwrap();
        queue_podping(&collection, &row, 100);
        assert!(
            !last_write(&collection, &row)
                .unwrap()
                .unwrap()
                .index_known_read
        );
        collection
            .mark_feed_write_index_read(row.id, 100, 110)
            .unwrap();
        assert!(
            last_write(&collection, &row)
                .unwrap()
                .unwrap()
                .index_known_read
        );
        collection
            .record_feed_write(row.id, 200, Some(190))
            .unwrap();
        queue_podping(&collection, &row, 200);
        assert!(
            !last_write(&collection, &row)
                .unwrap()
                .unwrap()
                .index_known_read
        );
        collection
            .mark_feed_write_index_read(row.id, 100, 210)
            .unwrap();
        assert!(
            !last_write(&collection, &row)
                .unwrap()
                .unwrap()
                .index_known_read
        );
    }

    #[test]
    fn last_write_gives_the_time_and_podping_but_not_a_move() {
        let (collection, row) = fixture();
        collection
            .record_feed_write(row.id, 200, Some(190))
            .unwrap();
        queue_podping(&collection, &row, 200);
        let found = last_write(&collection, &row).unwrap().unwrap();
        assert_eq!(found.written_at, 200);
        assert_eq!(found.build_date, Some(190));
        assert_eq!(found.announcements[0].state, "waiting");

        collection
            .record_written_feed_move(row.id, None, 300)
            .unwrap();
        collection
            .record_feed_write(row.id, 300, Some(290))
            .unwrap();
        queue_podping(&collection, &row, 300);
        assert_eq!(last_write(&collection, &row).unwrap(), None);
    }

    #[test]
    fn last_write_is_empty_when_the_write_did_not_plan_a_podping() {
        let (collection, row) = fixture();
        assert_eq!(last_write(&collection, &row).unwrap(), None);
        // A write with a podping, then a write with the check box off. The
        // podping of the first write is not the podping of the last write.
        collection
            .record_feed_write(row.id, 200, Some(190))
            .unwrap();
        queue_podping(&collection, &row, 200);
        collection
            .record_feed_write(row.id, 400, Some(390))
            .unwrap();
        assert_eq!(last_write(&collection, &row).unwrap(), None);
        // A podping that the user sends after that write counts for it.
        queue_podping(&collection, &row, 500);
        let found = last_write(&collection, &row).unwrap().unwrap();
        assert_eq!(found.written_at, 400);
        assert_eq!(found.build_date, Some(390));
    }

    #[test]
    fn the_same_bytes_give_no_result_and_a_first_read_is_the_start() {
        let (collection, row) = fixture();
        assert_eq!(
            apply_read(&collection, &row, &body("")).unwrap(),
            OutsideResult::Same
        );
        assert_eq!(
            apply_read(&collection, &row, &body("")).unwrap(),
            OutsideResult::Same
        );
    }

    #[test]
    fn other_bytes_give_changed_and_a_new_address_gives_moved() {
        let (collection, row) = fixture();
        record_read(&collection, row.id, &body("")).unwrap();
        assert_eq!(
            apply_read(&collection, &row, &body("<description>x</description>")).unwrap(),
            changed(None, None)
        );
        let moved = body("<itunes:new-feed-url>https://other.example/a.xml</itunes:new-feed-url>");
        assert_eq!(
            apply_read(&collection, &row, &moved).unwrap(),
            OutsideResult::Moved {
                url: "https://other.example/a.xml".to_owned()
            },
            "ADR 0259 item 3"
        );
        assert_eq!(
            stored_result(&collection, row.id).unwrap(),
            OutsideResult::Moved {
                url: "https://other.example/a.xml".to_owned()
            },
            "ADR 0259 item 7: a failed read keeps the earlier result."
        );
    }

    #[test]
    fn a_folder_pointer_is_a_move_when_the_public_address_already_moved() {
        let (_, mut row) = fixture();
        row.public_url = Some("https://new.example/a.xml".to_owned());
        let pointer = body("<itunes:new-feed-url>https://new.example/a.xml</itunes:new-feed-url>");
        assert_eq!(
            compare_folder(&row, &pointer, "https://old.example/a.xml"),
            OutsideResult::Moved {
                url: "https://new.example/a.xml".to_owned()
            },
            "ADR 0211 item 3. Fix: compare the pointer with its folder address even when the public address matches."
        );
        assert_eq!(
            compare_folder(&row, &body(""), "https://old.example/a.xml"),
            compare(&row, &body("")),
            "ADR 0211 item 1. Fix: use the public-address result for a feed file at the folder address."
        );
    }

    #[test]
    fn a_tag_with_the_own_address_is_a_change_and_not_a_move() {
        let (collection, row) = fixture();
        record_read(&collection, row.id, &body("")).unwrap();
        let own = body("<itunes:new-feed-url>https://r2.example/a.xml</itunes:new-feed-url>");
        assert_eq!(
            apply_read(&collection, &row, &own).unwrap(),
            changed(None, None)
        );
    }

    #[test]
    fn a_read_ends_the_result() {
        let (collection, row) = fixture();
        record_read(&collection, row.id, &body("")).unwrap();
        apply_read(&collection, &row, &body("<description>x</description>")).unwrap();
        record_read(&collection, row.id, &body("<description>x</description>")).unwrap();
        assert_eq!(
            stored_result(&collection, row.id).unwrap(),
            OutsideResult::Same
        );
        assert_eq!(
            apply_read(&collection, &row, &body("<description>x</description>")).unwrap(),
            OutsideResult::Same
        );
    }

    #[test]
    fn the_file_from_before_a_write_is_not_a_change() {
        let (collection, row) = fixture();
        record_read(&collection, row.id, &body("")).unwrap();
        record_write(&collection, row.id, &body("<description>new</description>")).unwrap();
        assert_eq!(
            apply_read(&collection, &row, &body("")).unwrap(),
            OutsideResult::Same
        );
        assert_eq!(
            apply_read(&collection, &row, &body("<description>new</description>")).unwrap(),
            OutsideResult::Same
        );
    }

    #[test]
    fn keep_hides_the_result_until_the_bytes_change_again() {
        let (collection, row) = fixture();
        record_read(&collection, row.id, &body("")).unwrap();
        let moved = body("<itunes:new-feed-url>https://other.example/a.xml</itunes:new-feed-url>");
        apply_read(&collection, &row, &moved).unwrap();
        keep(&collection, row.id).unwrap();
        assert_eq!(
            stored_result(&collection, row.id).unwrap(),
            OutsideResult::Same
        );
        assert_eq!(
            apply_read(&collection, &row, &moved).unwrap(),
            OutsideResult::Same,
            "ADR 0259 item 4"
        );
        assert_eq!(
            apply_read(&collection, &row, &body("<description>y</description>")).unwrap(),
            changed(None, None)
        );
    }

    #[test]
    fn the_setting_starts_on_and_a_placeholder_has_no_address() {
        let (collection, mut row) = fixture();
        assert!(is_on(&collection).unwrap());
        set_on(&collection, false).unwrap();
        assert!(!is_on(&collection).unwrap());
        assert_eq!(
            address_of(&row).as_deref(),
            Some("https://r2.example/a.xml")
        );
        row.public_url = None;
        assert_eq!(address_of(&row), None, "ADR 0259 item 6");
    }

    #[test]
    fn the_check_changes_no_draft() {
        let (collection, row) = fixture();
        record_read(&collection, row.id, &body("")).unwrap();
        apply_read(&collection, &row, &body("<description>x</description>")).unwrap();
        assert!(
            collection.draft(row.id).unwrap().is_none(),
            "ADR 0259 item 8"
        );
    }
}

#[cfg(test)]
#[test]
fn f230_6a_writer_uses_semver_precedence() {
    let xml = b"<rss><channel><generator>Music Index Studio 1.2.3+z</generator></channel></rss>";
    assert_eq!(
        writer_for_version(xml, "1.2.3+a").unwrap().newer,
        Some(false)
    );
    assert_eq!(
        writer_for_version(xml, "1.2.3-rc.1").unwrap().newer,
        Some(true)
    );
}
