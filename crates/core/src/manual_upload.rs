//! The upload sessions of a `manual` file host (ADR 0293 items 12 to 27).
//!
//! The core keeps each step of a session: the rows, the check of each pasted
//! address, the live check, the settle of item 18 and the verified write of
//! item 20. The API routes only parse a request, call a function here and
//! make the JSON (ADR 0002).

use serde::{Deserialize, Serialize};
use std::borrow::Cow;

use crate::collection::{
    Collection, CollectionError, ConnectorId, ConnectorRow, FeedId, FeedRow, LibraryFile,
    LibraryFileId, ManualUploadSession,
};
use crate::connector::{FileRead, LocalFolder, ManualHost, TEMPORARY_KIND, Version};
use crate::feed::Feed;
use crate::inventory::{self, Hosts};
use crate::library::Library;
use crate::move_link::FeedReader;
use crate::pipeline::{self, PipelineError, PipelineErrorKind};
use crate::web::{HashedFile, Web};
use crate::xml::Document;

/// Check the live feed bytes for an upload session. A changed feed gives the
/// conflict of a write, with its times, so that Review opens the merge (ADR
/// 0366 item 18, ADR 0370 items 38 to 40).
fn check_live(
    collection: &Collection,
    web: &Web,
    feed: FeedId,
    address: Option<&str>,
    expected: Option<&[u8]>,
) -> Result<Option<Vec<u8>>, UploadError> {
    const CHANGED: &str = "the live feed changed after the draft started";
    let Some(address) = address else {
        return match expected {
            None => Ok(None),
            Some(_) => Err(pipeline::hosted_conflict(collection, feed, CHANGED, None)?.into()),
        };
    };
    let file = crate::outside::read_hosted_file(web, address)
        .map_err(|_unread| UploadError::LiveReadFailed)?;
    if expected.is_some_and(|expected| expected != file.bytes) {
        let read = Some((file.bytes.as_slice(), file.last_modified));
        return Err(pipeline::hosted_conflict(collection, feed, CHANGED, read)?.into());
    }
    Ok(Some(file.bytes))
}

/// The condition of one file in a manual upload session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RowStatus {
    /// The address needs a check.
    Open,
    /// The address has the library file bytes.
    Checked,
    /// The address has different bytes.
    Different,
    /// The user accepted the different bytes.
    Accepted,
    /// Studio could not read the address.
    ReadFailed,
    /// The address is not the planned address.
    WrongAddress,
}

/// The largest file that a check reads at a pasted address. It is the
/// limit of a file that Studio takes in an upload.
const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// The result of checking one pasted file address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddressCheck {
    /// The status to save for the upload row.
    pub status: RowStatus,
    /// The size, the SHA-256 and the media type of the hosted file, when
    /// the read succeeds.
    pub hosted: Option<HashedFile>,
}

/// Read the full file at a pasted address and compare its SHA-256 with the
/// library file (items 16 and 17). The read keeps no full file in memory,
/// so a large audio file passes.
#[must_use]
pub fn check_address(web: &Web, address: &str, expected_sha256: &str) -> AddressCheck {
    let Ok(hosted) = web.hash_file(address, MAX_FILE_BYTES) else {
        return AddressCheck {
            status: RowStatus::ReadFailed,
            hosted: None,
        };
    };
    let status = if hosted.sha256 == expected_sha256 {
        RowStatus::Checked
    } else {
        RowStatus::Different
    };
    AddressCheck {
        status,
        hosted: Some(hosted),
    }
}

/// One library file row of a manual upload session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadRow {
    /// The old audio address, when this file replaces a track file (ADR 0351).
    #[serde(default)]
    pub replaces: Option<String>,
    /// The library file ID.
    pub file_id: i64,
    /// The file path in the release.
    pub path: String,
    /// The expected number of bytes.
    pub size: u64,
    /// The expected media type.
    pub media_type: String,
    /// The expected SHA-256.
    pub sha256: String,
    /// The address entered by the user.
    pub address: Option<String>,
    /// The required address on a host that keeps file names.
    #[serde(default)]
    pub planned_address: Option<String>,
    /// The result of the address check.
    pub status: RowStatus,
    /// The number of bytes read from the address.
    pub actual_size: Option<u64>,
    /// The media type read from the address.
    pub actual_media_type: Option<String>,
    /// The SHA-256 read from the address.
    pub actual_sha256: Option<String>,
    /// This file still needs an upload.
    #[serde(default)]
    pub needed: bool,
    /// The address that the settle of item 18 put into the draft. A later
    /// paste on the row replaces this address.
    #[serde(default)]
    pub applied_address: Option<String>,
}

/// Give the content version of the given bytes.
#[must_use]
pub fn version(bytes: &[u8]) -> Version {
    crate::digest::content_version(bytes)
}

/// Give the SHA-256 of the given bytes.
#[must_use]
pub fn sha256(bytes: &[u8]) -> String {
    crate::digest::sha256_hex(&[bytes])
}

/// Give the local files that need an upload for the approved draft.
///
/// # Errors
///
/// Gives a pipeline error when Studio cannot read the feed or its files.
pub fn files(
    collection: &Collection,
    hosts: &Hosts,
    feed: FeedId,
) -> Result<Vec<LibraryFile>, PipelineError> {
    let row = collection.feed(feed)?;
    let connector_id = row.connector_id.ok_or_else(|| {
        PipelineError::new(
            pipeline::PipelineErrorKind::ReadOnly,
            "the feed has no file host",
        )
    })?;
    let connector = hosts.get(connector_id)?;
    if !connector.is_manual() {
        return Err(PipelineError::new(
            pipeline::PipelineErrorKind::InvalidOperation,
            "the feed does not use a manual file host",
        ));
    }
    let (model, _) = pipeline::draft_model(collection, feed)?;
    let addresses = pipeline::feed_addresses(&model);
    let mut result = Vec::new();
    let mut placement = inventory::ReleasePlanner::new(collection, hosts, &row)?;
    for file in collection.library_files(feed)? {
        if !file.local || file.sha256.is_none() {
            continue;
        }
        let planned = placement.plan(&file)?;
        let Some(address) = planned.url.as_deref() else {
            continue;
        };
        if !addresses.iter().any(|value| value.as_ref() == address) {
            continue;
        }
        if connector.keeps_file_names() {
            if collection.manual_host_file_matches(
                connector_id,
                file.id,
                address,
                file.sha256.as_deref().unwrap_or_default(),
            )? {
                continue;
            }
        } else if !inventory::is_placeholder_address(address) {
            continue;
        }
        result.push(file);
    }
    Ok(result)
}

/// One address change of the draft: the library file, the address that the
/// draft has now (the placeholder, or the address of an earlier settle) and
/// the pasted address.
pub struct AddressChange {
    /// The library file of the row.
    pub file: LibraryFileId,
    /// The address of an earlier settle, or `None` for the placeholder.
    pub applied: Option<String>,
    /// The pasted address.
    pub address: String,
}

/// Put the pasted addresses into the draft (item 18). Each change replaces
/// the placeholder of its file, or the address that an earlier settle put
/// there. A change whose address is already in the draft does nothing.
///
/// # Errors
///
/// Gives a pipeline error when an upload row is not a local file of the feed.
pub fn apply_addresses(
    collection: &Collection,
    feed: FeedId,
    changes: &[AddressChange],
) -> Result<(), PipelineError> {
    let row = collection.feed(feed)?;
    let draft = pipeline::current_draft(collection, feed)?;
    let mut model = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
    let present = pipeline::feed_addresses(&model);
    let mut replaced = Vec::new();
    for change in changes {
        let file = collection.library_file(change.file)?;
        if file.feed_id != feed || !file.local {
            return Err(PipelineError::new(
                pipeline::PipelineErrorKind::InvalidOperation,
                "the upload row is not a local file of this feed",
            ));
        }
        let from = if let Some(address) = &change.applied {
            address.clone()
        } else {
            let host = row
                .connector_id
                .ok_or_else(|| package_error("The feed has no file host."))?;
            let path = collection
                .library_file_paths(feed)?
                .into_iter()
                .find(|path| path.library_file_id == file.id && path.connector_id == host)
                .map(|path| path.path)
                .map_or_else(
                    || crate::host_layout::release_path(collection, host, &row, &file.path),
                    Ok,
                )?;
            inventory::placeholder_address(&path)
        };
        if from == change.address || !present.iter().any(|current| current.as_ref() == from) {
            continue;
        }
        replaced.push((from, change.address.clone()));
    }
    if replaced.is_empty() {
        return Ok(());
    }
    pipeline::replace_placeholder_addresses(&mut model, &replaced);
    let base = draft.base_xml.clone();
    let mut updated = draft;
    let mut document = Document::parse_bytes(&updated.draft_xml)?;
    let hosted = pipeline::hosted_document(&updated);
    model.write_hosted(&mut document, hosted.as_ref())?;
    updated.draft_xml = document.write().into_bytes();
    let updated = pipeline::dated_like_base(updated, &base)?;
    collection.save_draft(feed, &updated)?;
    Ok(())
}

/// Refresh upload rows from the current draft and library.
///
/// # Errors
///
/// Gives a pipeline error when Studio cannot read the feed or its files.
pub fn refresh_rows(
    collection: &Collection,
    hosts: &Hosts,
    feed: FeedId,
    mut rows: Vec<UploadRow>,
) -> Result<Vec<UploadRow>, PipelineError> {
    rows.retain(|row| collection.library_file(LibraryFileId(row.file_id)).is_ok());
    for row in &mut rows {
        row.needed = false;
        if let Ok(file) = collection.library_file(LibraryFileId(row.file_id))
            && file.sha256.as_deref() != Some(row.sha256.as_str())
        {
            row.path = file.path;
            row.size = file.size;
            row.media_type = file.media_type;
            row.sha256 = file.sha256.unwrap_or_default();
            row.address = None;
            row.status = RowStatus::Open;
            row.actual_size = None;
            row.actual_media_type = None;
            row.actual_sha256 = None;
        }
    }
    for file in files(collection, hosts, feed)? {
        if let Some(old) = rows.iter_mut().find(|row| row.file_id == file.id.0) {
            if old.sha256 == file.sha256.as_deref().unwrap_or_default() {
                old.needed = true;
                continue;
            }
            *old = UploadRow {
                replaces: None,
                file_id: file.id.0,
                path: file.path,
                size: file.size,
                media_type: file.media_type,
                sha256: file.sha256.unwrap_or_default(),
                address: None,
                status: RowStatus::Open,
                actual_size: None,
                actual_media_type: None,
                actual_sha256: None,
                needed: true,
                applied_address: None,
                planned_address: None,
            };
        } else {
            rows.push(UploadRow {
                replaces: None,
                file_id: file.id.0,
                path: file.path,
                size: file.size,
                media_type: file.media_type,
                sha256: file.sha256.unwrap_or_default(),
                address: None,
                status: RowStatus::Open,
                actual_size: None,
                actual_media_type: None,
                actual_sha256: None,
                needed: true,
                applied_address: None,
                planned_address: None,
            });
        }
    }
    let feed_row = collection.feed(feed)?;
    let connector = feed_row.connector_id.ok_or_else(|| {
        PipelineError::new(PipelineErrorKind::ReadOnly, "the feed has no file host")
    })?;
    if hosts.get(connector)?.keeps_file_names() {
        let mut planner = inventory::ReleasePlanner::new(collection, hosts, &feed_row)?;
        for row in &mut rows {
            let file = collection.library_file(LibraryFileId(row.file_id))?;
            row.planned_address = planner.plan(&file)?.url;
            if row.address.is_none() {
                row.address = row.planned_address.clone();
            }
        }
    }
    let draft = pipeline::current_draft(collection, feed)?;
    let base = if draft.base_xml.is_empty() {
        Feed::default()
    } else {
        Feed::read(&Document::parse_bytes(&draft.base_xml)?)?
    };
    let model = Feed::read(&Document::parse_bytes(&draft.draft_xml)?)?;
    let used = pipeline::feed_addresses(&model);
    let mut planner = inventory::ReleasePlanner::new(collection, hosts, &feed_row)?;
    for row in &mut rows {
        // The user can remove the file from the draft after its check, and put
        // it back. A checked file of the draft always needs a check again.
        let in_draft = |address: &String| {
            let plain = crate::media::plain_address(address);
            used.iter().any(|value| value.as_ref() == plain)
        };
        if row.applied_address.is_none() && row.status == RowStatus::Checked {
            row.applied_address.clone_from(&row.planned_address);
        }
        row.applied_address = row.applied_address.take().filter(in_draft);
        let file = collection.library_file(LibraryFileId(row.file_id))?;
        if row.replaces.is_none() && file.media_type.starts_with("audio/") {
            let target = planner.plan(&file)?;
            row.replaces = target.url.as_deref().and_then(|address| {
                previous_audio_address(&base, &model, address, &file.media_type)
            });
        }
    }
    Ok(rows)
}

fn previous_audio_address(
    base: &Feed,
    model: &Feed,
    address: &str,
    media_type: &str,
) -> Option<String> {
    let item = model
        .items
        .iter()
        .find(|entry| crate::audio_replace::uses(&entry.value, address))?;
    let guid = item.value.guid.as_deref()?;
    let old = base
        .items
        .iter()
        .find(|entry| entry.value.guid.as_deref() == Some(guid))?;
    let before = if media_type == "audio/flac" {
        old.value
            .alternate_enclosures
            .iter()
            .find(|entry| entry.value.media_type.as_deref() == Some("audio/flac"))?
            .value
            .sources
            .first()?
            .uri
            .as_deref()?
    } else {
        old.value.enclosure.as_ref()?.url.as_deref()?
    };
    (crate::media::plain_address(before) != address).then(|| before.to_owned())
}

/// When each row that the draft needs is done, put the pasted addresses
/// into the draft and give the new diff ID (item 18). A row that an earlier
/// settle applied counts too, so a second paste on it replaces its address.
/// Each applied row keeps its address in `applied_address`.
///
/// # Errors
///
/// Gives a pipeline error when Studio cannot update or read the draft.
pub fn settle_rows(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    feed: FeedId,
    rows: &mut [UploadRow],
) -> Result<Option<String>, PipelineError> {
    if !files_done(rows) {
        return Ok(None);
    }
    let changes: Vec<_> = rows
        .iter()
        .filter(|row| counts(row))
        .filter_map(|row| {
            row.address.as_ref().map(|address| AddressChange {
                file: LibraryFileId(row.file_id),
                applied: row.applied_address.clone(),
                address: address.clone(),
            })
        })
        .collect();
    apply_addresses(collection, feed, &changes)?;
    for row in rows.iter_mut().filter(|row| counts(row)) {
        row.applied_address.clone_from(&row.address);
    }
    let diff = pipeline::diff(collection, hosts, library, feed)?;
    Ok(Some(diff.id.as_str().to_owned()))
}

/// True when the draft needs the row: its file still has a placeholder, or
/// an earlier settle put its address into the draft.
fn counts(row: &UploadRow) -> bool {
    row.needed || row.applied_address.is_some()
}

/// Why a step of an upload session stops.
#[derive(Debug)]
pub enum UploadError {
    /// The feed has no file host, or its file host is not `manual`.
    NotManualHost,
    /// The feed has no upload session, or the session is for a different
    /// diff.
    NoSession,
    /// The diff changed after Review (ADR 0293 item 23).
    DiffNotApproved,
    /// Studio could not read the live feed (items 13 and 19).
    LiveReadFailed,
    /// The row is not in the session.
    RowNotFound,
    /// **Use It Anyway** needs a row with different bytes (item 17).
    FileNotDifferent,
    /// The row has no pasted address.
    AddressMissing,
    /// The file must use its planned address.
    WrongAddress,
    /// Studio could not read the pasted address.
    ReadFailed,
    /// A file row is not checked yet (item 18).
    FilesNotChecked,
    /// The bytes at the pasted feed address are not the approved bytes
    /// (item 22).
    DifferentFile,
    /// The feed is at a different address now (item 28).
    NewAddress {
        /// The known address of the feed.
        before: String,
        /// The pasted address.
        now: String,
    },
    /// Music Index holds a different GUID at the first pasted feed address.
    GuidChangeUnconfirmed(Box<pipeline::GuidChange>),
    /// A step of the pipeline or of the collection failed.
    Pipeline(PipelineError),
}

impl From<PipelineError> for UploadError {
    fn from(error: PipelineError) -> Self {
        Self::Pipeline(error)
    }
}

impl From<CollectionError> for UploadError {
    fn from(error: CollectionError) -> Self {
        Self::Pipeline(error.into())
    }
}

/// The result of a paste or of **Use It Anyway** on one row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowResult {
    /// The status of the row after the step.
    pub status: RowStatus,
    /// The new diff ID when each file row is done (item 18).
    pub diff_id: Option<String>,
}

/// The rows of a session and the state of its feed row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionView {
    /// The file rows.
    pub rows: Vec<UploadRow>,
    /// True when each file row is done (item 18).
    pub files_done: bool,
    /// True when each file row is done and the approved diff is the current
    /// diff. Only then can the person save the feed file (items 18 and 19).
    pub feed_ready: bool,
    /// True when the approved diff is the current diff.
    pub approved: bool,
    /// The ID of the approved diff of the session.
    pub diff_id: String,
}

/// Give the `manual` file host of a feed.
///
/// # Errors
///
/// Gives [`UploadError::NotManualHost`] when the feed has no `manual` file
/// host.
pub fn manual_host(
    collection: &Collection,
    feed: FeedId,
) -> Result<(ConnectorId, ConnectorRow), UploadError> {
    let row = collection.feed(feed)?;
    let connector_id = row.connector_id.ok_or(UploadError::NotManualHost)?;
    let connector = collection.connector(connector_id)?;
    if connector.kind != crate::connector::MANUAL_KIND {
        return Err(UploadError::NotManualHost);
    }
    Ok((connector_id, connector))
}

fn current_diff_id(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    feed: FeedId,
) -> Result<String, UploadError> {
    Ok(pipeline::diff(collection, hosts, library, feed)?
        .id
        .as_str()
        .to_owned())
}

fn files_done(rows: &[UploadRow]) -> bool {
    rows.iter()
        .all(|row| !counts(row) || matches!(row.status, RowStatus::Checked | RowStatus::Accepted))
}

fn unix_seconds() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)
        })
}

/// Earlier sessions store an array of rows.
#[derive(Deserialize)]
#[serde(untagged)]
enum SavedRows {
    Confirmed {
        rows: Vec<UploadRow>,
        confirm_guid_change: String,
    },
    Rows(Vec<UploadRow>),
}

impl SavedRows {
    fn decode(json: &str) -> Result<Self, UploadError> {
        serde_json::from_str(json).map_err(|error| {
            UploadError::Pipeline(PipelineError::new(
                PipelineErrorKind::InvalidOperation,
                format!("Studio cannot read the upload session rows. {error}"),
            ))
        })
    }

    fn confirmation(&self) -> Option<&str> {
        match self {
            Self::Confirmed {
                confirm_guid_change,
                ..
            } => Some(confirm_guid_change),
            Self::Rows(_) => None,
        }
    }

    fn into_rows(self) -> Vec<UploadRow> {
        match self {
            Self::Confirmed { rows, .. } | Self::Rows(rows) => rows,
        }
    }
}

fn rows_of(session: &ManualUploadSession) -> Result<Vec<UploadRow>, UploadError> {
    decode_rows(&session.rows_json)
}

pub(crate) fn decode_rows(rows_json: &str) -> Result<Vec<UploadRow>, UploadError> {
    Ok(SavedRows::decode(rows_json)?.into_rows())
}

fn load_session(
    collection: &Collection,
    feed: FeedId,
) -> Result<(ManualUploadSession, Vec<UploadRow>), UploadError> {
    let session = collection
        .manual_upload_session(feed)?
        .ok_or(UploadError::NoSession)?;
    let rows = rows_of(&session)?;
    Ok((session, rows))
}

fn save_session(
    collection: &Collection,
    session: &mut ManualUploadSession,
    rows: &[UploadRow],
) -> Result<(), UploadError> {
    let current = SavedRows::decode(&session.rows_json)?;
    put_session(collection, session, rows, current.confirmation())
}

fn put_session(
    collection: &Collection,
    session: &mut ManualUploadSession,
    rows: &[UploadRow],
    confirm_guid_change: Option<&str>,
) -> Result<(), UploadError> {
    #[derive(Serialize)]
    struct ConfirmedRows<'a> {
        rows: &'a [UploadRow],
        confirm_guid_change: &'a str,
    }

    session.rows_json = match confirm_guid_change {
        Some(confirm_guid_change) => serde_json::to_string(&ConfirmedRows {
            rows,
            confirm_guid_change,
        }),
        None => serde_json::to_string(rows),
    }
    .map_err(|error| {
        UploadError::Pipeline(PipelineError::new(
            pipeline::PipelineErrorKind::InvalidOperation,
            format!("Studio cannot save the upload session rows. {error}"),
        ))
    })?;
    session.updated_at = unix_seconds();
    collection.put_manual_upload_session(session)?;
    Ok(())
}

/// Start or restart the upload session of the approved diff (item 13).
///
/// The core reads the feed at its known address and compares it with the
/// base of the draft, and keeps a snapshot of it. The rows of an earlier
/// session stay. After the settle of item 18, the UI starts the session
/// again with the new diff ID after **Review the Feed**.
///
/// # Errors
///
/// Gives [`UploadError::DiffNotApproved`] when `diff_id` is not the current
/// diff, and the errors of the live check.
pub fn start(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    web: &Web,
    feed: FeedId,
    diff_id: &str,
) -> Result<Vec<UploadRow>, UploadError> {
    start_confirmed(
        collection,
        hosts,
        library,
        web,
        web,
        feed,
        diff_id,
        None,
        &pipeline::IndexAtAddress::NotAsked,
    )
}

/// Start the session with the title that confirms a GUID change.
///
/// # Errors
///
/// Gives the errors of [`start`] or refuses a GUID change without confirmation.
#[expect(
    clippy::too_many_arguments,
    reason = "each part of the approved upload is a separate value"
)]
pub fn start_confirmed(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    web: &Web,
    streams: &dyn crate::stream::StreamCheck,
    feed: FeedId,
    diff_id: &str,
    confirm_guid_change: Option<&str>,
    index_at_address: &pipeline::IndexAtAddress,
) -> Result<Vec<UploadRow>, UploadError> {
    manual_host(collection, feed)?;
    if current_diff_id(collection, hosts, library, feed)? != diff_id {
        return Err(UploadError::DiffNotApproved);
    }
    let guid_change = pipeline::guid_change_at(collection, feed, index_at_address)?;
    pipeline::check_guid_confirmation(guid_change.as_ref(), confirm_guid_change)?;
    let draft = pipeline::current_draft(collection, feed)?;
    let model = Feed::read(&Document::parse_bytes(&draft.draft_xml).map_err(PipelineError::from)?)
        .map_err(PipelineError::from)?;
    pipeline::check_written_values(&model, &draft, false)?;
    pipeline::check_changed_streams(&draft, streams, false)?;
    let row = collection.feed(feed)?;
    let address = row
        .public_url
        .as_deref()
        .filter(|_| !draft.base_xml.is_empty());
    let base = address.map(|_| draft.base_xml.as_slice());
    let live = check_live(collection, web, feed, address, base)?;
    if let Some(live) = &live {
        collection.add_snapshot(feed, &version(live), live)?;
    }
    let previous = match collection.manual_upload_session(feed)? {
        Some(session) => rows_of(&session)?,
        None => Vec::new(),
    };
    let rows = refresh_rows(collection, hosts, feed, previous)?;
    let mut session = ManualUploadSession {
        feed_id: feed,
        approved_diff_id: diff_id.to_owned(),
        feed_xml: pipeline::written_bytes(collection, feed)?,
        live_version: live.as_deref().map(version),
        live_xml: live,
        rows_json: String::new(),
        updated_at: 0,
    };
    let confirmation = guid_change.and(confirm_guid_change);
    put_session(collection, &mut session, &rows, confirmation)?;
    Ok(rows)
}

/// Give the rows of the session of a feed, refreshed from the draft and the
/// library (items 14 and 15).
///
/// # Errors
///
/// Gives [`UploadError::NoSession`] when the feed has no session.
pub fn view(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    feed: FeedId,
) -> Result<SessionView, UploadError> {
    manual_host(collection, feed)?;
    let (mut session, previous) = load_session(collection, feed)?;
    let rows = refresh_rows(collection, hosts, feed, previous)?;
    save_session(collection, &mut session, &rows)?;
    let done = files_done(&rows);
    let approved = current_diff_id(collection, hosts, library, feed)? == session.approved_diff_id
        && session_confirmation(collection, feed, &session).is_ok();
    Ok(SessionView {
        rows,
        files_done: done,
        feed_ready: done && approved,
        approved,
        diff_id: session.approved_diff_id,
    })
}

fn row_index(rows: &[UploadRow], row_id: i64) -> Result<usize, UploadError> {
    rows.iter()
        .position(|row| row.file_id == row_id)
        .ok_or(UploadError::RowNotFound)
}

/// Check one pasted file address (items 16 and 17). A checked row gets the
/// record of item 3. When each file row is done, the core puts the
/// addresses into the draft and gives the new diff ID (item 18).
///
/// # Errors
///
/// Gives [`UploadError::NoSession`] or [`UploadError::RowNotFound`]. A read
/// that fails is a row status, not an error.
pub fn paste(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    web: &Web,
    feed: FeedId,
    row_id: i64,
    address: &str,
) -> Result<RowResult, UploadError> {
    let (connector_id, _) = manual_host(collection, feed)?;
    let (mut session, rows) = load_session(collection, feed)?;
    let mut rows = refresh_rows(collection, hosts, feed, rows)?;
    let index = row_index(&rows, row_id)?;
    if rows[index]
        .planned_address
        .as_deref()
        .is_some_and(|planned| planned != address)
    {
        let row = &mut rows[index];
        row.address = Some(address.to_owned());
        row.status = RowStatus::WrongAddress;
        row.actual_size = None;
        row.actual_media_type = None;
        row.actual_sha256 = None;
        save_session(collection, &mut session, &rows)?;
        return Err(UploadError::WrongAddress);
    }
    let check = check_address(web, address, &rows[index].sha256);
    record_host_checks(
        collection,
        connector_id,
        [(address, check.status == RowStatus::Checked)],
    )?;
    record_check(
        collection, hosts, library, feed, &mut rows, index, address, &check,
    )
}

/// Keep the result of one address check in the session.
#[expect(
    clippy::too_many_arguments,
    reason = "the check, its row and the stores are separate values"
)]
fn record_check(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    feed: FeedId,
    rows: &mut [UploadRow],
    index: usize,
    address: &str,
    check: &AddressCheck,
) -> Result<RowResult, UploadError> {
    let (mut session, _) = load_session(collection, feed)?;
    let (connector_id, _) = manual_host(collection, feed)?;
    let row = &mut rows[index];
    row.address = Some(address.to_owned());
    row.status = check.status;
    row.actual_size = check.hosted.as_ref().map(|hosted| hosted.size);
    row.actual_media_type = check.hosted.as_ref().map(|hosted| {
        hosted
            .media_type
            .clone()
            .unwrap_or_else(|| row.media_type.clone())
    });
    row.actual_sha256 = check.hosted.as_ref().map(|hosted| hosted.sha256.clone());
    if check.status == RowStatus::Checked
        && let Some(hosted) = &check.hosted
    {
        // The check of a host that keeps names reads each file again until the
        // write is complete. The host record alone ends `needed`.
        if row.planned_address.is_some() {
            row.applied_address = Some(address.to_owned());
        }
        collection.put_manual_host_file(
            connector_id,
            LibraryFileId(row.file_id),
            address,
            hosted.size,
            &row.media_type,
            &hosted.sha256,
        )?;
    }
    let diff_id = if check.status == RowStatus::Checked {
        settle_rows(collection, hosts, library, feed, rows)?
    } else {
        None
    };
    save_session(collection, &mut session, rows)?;
    Ok(RowResult {
        status: check.status,
        diff_id,
    })
}

/// **Use It Anyway**: record the hosted file of a row with different bytes,
/// with its own length and SHA-256 (item 17).
///
/// # Errors
///
/// Gives [`UploadError::FileNotDifferent`], [`UploadError::AddressMissing`]
/// or [`UploadError::ReadFailed`].
pub fn accept(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    web: &Web,
    feed: FeedId,
    row_id: i64,
) -> Result<RowResult, UploadError> {
    let (connector_id, _) = manual_host(collection, feed)?;
    let (mut session, rows) = load_session(collection, feed)?;
    let mut rows = refresh_rows(collection, hosts, feed, rows)?;
    let index = row_index(&rows, row_id)?;
    let row = &mut rows[index];
    if row.status != RowStatus::Different {
        return Err(UploadError::FileNotDifferent);
    }
    let address = row.address.clone().ok_or(UploadError::AddressMissing)?;
    if row
        .planned_address
        .as_deref()
        .is_some_and(|planned| planned != address)
    {
        return Err(UploadError::WrongAddress);
    }
    let hosted = web
        .hash_file(&address, MAX_FILE_BYTES)
        .map_err(|_| UploadError::ReadFailed)?;
    // Item 17: the record has the length, the type and the SHA-256 of the
    // hosted file.
    let media_type = hosted
        .media_type
        .clone()
        .unwrap_or_else(|| row.media_type.clone());
    row.status = RowStatus::Accepted;
    row.actual_size = Some(hosted.size);
    row.actual_media_type = Some(media_type.clone());
    row.actual_sha256 = Some(hosted.sha256.clone());
    collection.put_manual_host_file(
        connector_id,
        LibraryFileId(row_id),
        &address,
        hosted.size,
        &media_type,
        &hosted.sha256,
    )?;
    let diff_id = settle_rows(collection, hosts, library, feed, &mut rows)?;
    save_session(collection, &mut session, &rows)?;
    Ok(RowResult {
        status: RowStatus::Accepted,
        diff_id,
    })
}

/// The checks before each use of the approved feed bytes: each file row is
/// done, and `diff_id` is the diff of the session and the current diff
/// (items 18 and 23).
fn approved_session(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    feed: FeedId,
    diff_id: &str,
) -> Result<(ManualUploadSession, Option<String>), UploadError> {
    let (session, rows) = load_session(collection, feed)?;
    if session.approved_diff_id != diff_id {
        return Err(UploadError::DiffNotApproved);
    }
    if !files_done(&rows) {
        return Err(UploadError::FilesNotChecked);
    }
    if current_diff_id(collection, hosts, library, feed)? != diff_id {
        return Err(UploadError::DiffNotApproved);
    }
    let confirmation = session_confirmation(collection, feed, &session)?;
    Ok((session, confirmation))
}

fn session_confirmation(
    collection: &Collection,
    feed: FeedId,
    session: &ManualUploadSession,
) -> Result<Option<String>, UploadError> {
    let rows = SavedRows::decode(&session.rows_json)?;
    let confirmation = rows.confirmation();
    let change = pipeline::guid_change(collection, feed)?;
    pipeline::check_guid_confirmation(change.as_ref(), confirmation)?;
    Ok(confirmation.map(str::to_owned))
}

/// Give the approved feed bytes for **Save File** of the feed row, with the
/// name of the feed file (item 19).
///
/// # Errors
///
/// Gives the errors of the checks of item 19.
pub fn feed_download(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    web: &Web,
    feed: FeedId,
    diff_id: &str,
) -> Result<(Vec<u8>, String), UploadError> {
    manual_host(collection, feed)?;
    let (session, _) = approved_session(collection, hosts, library, feed, diff_id)?;
    let (model, _) = pipeline::draft_model(collection, feed)?;
    crate::person_feed::check_write_dependencies(collection, feed, &model)?;
    // Item 19: before Save File, the core repeats the live check of item 13.
    let row = collection.feed(feed)?;
    let address = row
        .public_url
        .as_deref()
        .filter(|_| session.live_xml.is_some());
    check_live(collection, web, feed, address, session.live_xml.as_deref())?;
    let path = upload_feed_path(collection, feed)?;
    let name = path
        .rsplit('/')
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or("feed.xml")
        .to_owned();
    Ok((session.feed_xml, name))
}

/// Tell the caller if the first feed write uses an address that Review did not examine.
///
/// # Errors
/// Gives an upload error when the feed or host cannot be read.
pub fn uses_first_pasted_address(
    collection: &Collection,
    hosts: &Hosts,
    feed: FeedId,
    address: &str,
) -> Result<bool, UploadError> {
    let examined = pipeline::time_url(collection, hosts, feed)?;
    Ok(examined.as_deref() != Some(address)
        && collection.feed(feed)?.last_version.is_none()
        && collection.feed_write(feed)?.is_none())
}

/// Require confirmation for a GUID change at the first pasted feed address (ADR 0368 item 18).
///
/// # Errors
/// Gives an upload error when the draft cannot be read or the title needs confirmation.
pub fn confirm_first_pasted_guid(
    collection: &Collection,
    hosts: &Hosts,
    feed: FeedId,
    address: &str,
    index: &pipeline::IndexAtAddress,
    confirmation: Option<&str>,
) -> Result<(), UploadError> {
    if !uses_first_pasted_address(collection, hosts, feed, address)? {
        return Ok(());
    }
    if matches!(index, pipeline::IndexAtAddress::NotAsked) {
        return Err(UploadError::DiffNotApproved);
    }
    if let Some(change) = pipeline::pasted_guid_change(collection, feed, index)?
        && pipeline::check_guid_confirmation(Some(&change), confirmation).is_err()
    {
        return Err(UploadError::GuidChangeUnconfirmed(Box::new(change)));
    }
    Ok(())
}

/// Verify the pasted feed address and record the write (items 19 to 22, 26
/// and 27).
///
/// The core reads the pasted address and compares the SHA-256 with the
/// approved bytes. It then writes through `pipeline::write_draft` with a
/// verified [`ManualHost`] in place of the `manual` connector, so the
/// conflict check, the snapshot and the record of the write stay as for
/// each host. The connector writes nothing. After the write, the feed gets
/// the verified address, and the core queues its announcement. The caller
/// wakes the announcer.
///
/// # Errors
///
/// Gives the errors of the checks of item 19, [`UploadError::ReadFailed`],
/// [`UploadError::DifferentFile`], [`UploadError::NewAddress`] and the
/// errors of the write.
#[expect(
    clippy::too_many_arguments,
    reason = "the write needs the collection, the hosts, the library, the web, the reader and the request"
)]
pub fn write_feed(
    collection: &mut Collection,
    hosts: Hosts,
    library: &Library,
    web: &Web,
    reader: &dyn FeedReader,
    feed: FeedId,
    address: &str,
    diff_id: &str,
) -> Result<(), UploadError> {
    write_feed_verified(
        collection, hosts, library, web, reader, feed, address, diff_id, false,
    )
}

/// Write the verified feed at a new address and record the move (ADR 0293 items 28 and 29).
///
/// # Errors
///
/// Gives the errors of [`write_feed`] when the address or approved diff fails.
#[expect(
    clippy::too_many_arguments,
    reason = "the write needs the collection, the hosts, the library, the web, the reader and the request"
)]
pub fn use_new_address(
    collection: &mut Collection,
    hosts: Hosts,
    library: &Library,
    web: &Web,
    reader: &dyn FeedReader,
    feed: FeedId,
    address: &str,
    diff_id: &str,
) -> Result<(), UploadError> {
    write_feed_verified(
        collection, hosts, library, web, reader, feed, address, diff_id, true,
    )
}

/// Give the `feedUrl` of a link to a feed (ADR 0293 item 31). A feed on a
/// `manual` file host that does not keep an address on a replace gives none,
/// because each upload gives it a new address. Each other feed gives its
/// public address.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn link_url(collection: &Collection, row: &FeedRow) -> Result<Option<String>, CollectionError> {
    let Some(url) = row.public_url.clone() else {
        return Ok(None);
    };
    let Some(connector) = row.connector_id else {
        return Ok(Some(url));
    };
    let connector = collection.connector(connector)?;
    if connector.kind != crate::connector::MANUAL_KIND {
        return Ok(Some(url));
    }
    let keeps = serde_json::from_str::<crate::connector::ManualHostConfig>(&connector.config)
        .is_ok_and(|config| config.keeps_names || config.keeps_address_on_replace);
    Ok(keeps.then_some(url))
}

/// Give the last written feed with a pointer to `new_address` (ADR 0293 item 33).
///
/// # Errors
///
/// Gives a pipeline error when Studio has no saved write or cannot read its XML.
pub fn pointer_file(
    collection: &Collection,
    feed: FeedId,
    new_address: &str,
) -> Result<(Vec<u8>, String), PipelineError> {
    let row = collection.feed(feed)?;
    let bytes = collection.written_xml(feed)?.ok_or_else(|| {
        PipelineError::new(
            PipelineErrorKind::NotFound,
            "the collection has no saved copy of the last write",
        )
    })?;
    let draft = crate::collection::DraftRow {
        base_version: None,
        base_xml: bytes.clone(),
        draft_xml: bytes,
    };
    let bytes = pipeline::pointer_bytes(&draft, new_address)?;
    let name = row
        .path
        .as_deref()
        .and_then(|path| path.rsplit('/').next())
        .filter(|name| !name.is_empty())
        .unwrap_or("feed.xml")
        .to_owned();
    Ok((bytes, name))
}

/// Give the manual-host addresses that the user must delete by hand.
///
/// # Errors
///
/// Gives a pipeline error when the feed does not use a manual host or Studio cannot read a feed.
pub fn delete_addresses(
    collection: &Collection,
    hosts: &Hosts,
    feed: FeedId,
    with_files: bool,
) -> Result<Vec<String>, PipelineError> {
    delete_addresses_with_selection(collection, hosts, feed, with_files, None)
}

/// Give manual-host addresses for the selected file candidates.
///
/// # Errors
///
/// Gives a pipeline error when the feed does not use a manual host or Studio
/// cannot read a feed.
pub fn delete_addresses_with_selection(
    collection: &Collection,
    hosts: &Hosts,
    feed: FeedId,
    with_files: bool,
    selected: Option<&[String]>,
) -> Result<Vec<String>, PipelineError> {
    let row = collection.feed(feed)?;
    let connector = row.connector_id.ok_or_else(|| {
        PipelineError::new(PipelineErrorKind::ReadOnly, "the feed has no file host")
    })?;
    if !hosts.get(connector)?.is_manual() {
        return Err(PipelineError::new(
            PipelineErrorKind::InvalidOperation,
            "the feed does not use a manual file host",
        ));
    }
    let feed_model = match pipeline::draft_model(collection, feed) {
        Ok((model, _)) => Some(model),
        Err(error) if error.kind() == PipelineErrorKind::NoDraft => collection
            .written_xml(feed)?
            .map(|bytes| Document::parse_bytes(&bytes).map_err(PipelineError::from))
            .transpose()?
            .map(|document| Feed::read(&document))
            .transpose()?,
        Err(error) => return Err(error),
    };
    let feed_addresses = feed_model
        .as_ref()
        .map(pipeline::feed_addresses)
        .unwrap_or_default();
    // Each upload of the feed can have a different address, and the person
    // deletes each one by hand.
    let mut addresses = vec![row.public_url.clone()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    for address in collection.manual_feed_addresses(feed)? {
        if !addresses.contains(&address) {
            addresses.push(address);
        }
    }
    if with_files {
        let mut candidates = Vec::new();
        for file in collection.manual_host_files(connector)? {
            let library_file = collection.library_file(file.library_file_id)?;
            if library_file.feed_id == feed
                && feed_addresses
                    .iter()
                    .any(|address| address == &file.address)
            {
                candidates.push(file.address);
            }
        }
        if let Some(selected) = selected
            && let Some(unknown) = selected.iter().find(|id| {
                !candidates
                    .iter()
                    .any(|address| id == &&format!("{}:{}", connector.0, address))
            })
        {
            return Err(PipelineError::new(
                PipelineErrorKind::InvalidOperation,
                format!(
                    "ADR 0300 item 21: file {unknown} is not a delete candidate. Fix the files selection."
                ),
            ));
        }
        for address in candidates {
            if !addresses.contains(&address)
                && selected
                    .is_none_or(|selected| selected.contains(&format!("{}:{address}", connector.0)))
            {
                addresses.push(address);
            }
        }
    }
    let mut used_by_other = std::collections::HashSet::new();
    for other in collection.feeds()? {
        if other.id == feed {
            continue;
        }
        let model = match pipeline::draft_model(collection, other.id) {
            Ok((model, _)) => Some(model),
            Err(error) if error.kind() == PipelineErrorKind::NoDraft => collection
                .written_xml(other.id)?
                .and_then(|bytes| Document::parse_bytes(&bytes).ok())
                .and_then(|document| Feed::read(&document).ok()),
            Err(error) => return Err(error),
        };
        if let Some(model) = model {
            used_by_other.extend(
                pipeline::feed_addresses(&model)
                    .into_iter()
                    .map(Cow::into_owned),
            );
        }
    }
    addresses.retain(|address| !used_by_other.contains(address));
    Ok(addresses)
}

/// Read each manual-host address after the user confirms its deletion.
///
/// # Errors
///
/// Gives a pipeline error when the feed does not use a manual host.
pub fn check_deleted(
    collection: &mut Collection,
    hosts: &Hosts,
    web: &Web,
    feed: FeedId,
    with_files: bool,
) -> Result<Vec<String>, PipelineError> {
    check_deleted_with_selection(collection, hosts, web, feed, with_files, None)
}

/// Check the selected manual-host addresses after deletion.
///
/// # Errors
///
/// Gives a pipeline error when the feed does not use a manual host or the
/// check fails.
pub fn check_deleted_with_selection(
    collection: &mut Collection,
    hosts: &Hosts,
    web: &Web,
    feed: FeedId,
    with_files: bool,
    selected: Option<&[String]>,
) -> Result<Vec<String>, PipelineError> {
    let addresses = delete_addresses_with_selection(collection, hosts, feed, with_files, selected)?;
    let mut still_answers = Vec::new();
    for address in addresses {
        if crate::outside::read_hosted(web, &address).is_some() {
            still_answers.push(address);
        }
    }
    if still_answers.is_empty() {
        let row = collection.feed(feed)?;
        if let (Some(connector), Some(path)) = (row.connector_id, row.path.as_deref()) {
            collection.record_feed_host_delete(feed, connector, path)?;
        }
    }
    Ok(still_answers)
}

#[expect(
    clippy::too_many_arguments,
    reason = "the verified write needs the collection, the hosts, the library, the web, the reader and the request"
)]
fn write_feed_verified(
    collection: &mut Collection,
    mut hosts: Hosts,
    library: &Library,
    web: &Web,
    reader: &dyn FeedReader,
    feed: FeedId,
    address: &str,
    diff_id: &str,
    allow_new_address: bool,
) -> Result<(), UploadError> {
    let (connector_id, connector_row) = manual_host(collection, feed)?;
    let (session, confirmation) = approved_session(collection, &hosts, library, feed, diff_id)?;
    // The live check ran before Save File (item 19). The address can now hold
    // the new upload, so the write does not read it again. The verified
    // connector gives the snapshot of item 13 as the live file.
    let live = session.live_xml.clone();
    let path = upload_feed_path(collection, feed)?;
    let bytes = crate::outside::read_hosted(web, address);
    let approved_sha = sha256(&session.feed_xml);
    let matches = bytes
        .as_ref()
        .is_some_and(|bytes| sha256(bytes) == approved_sha);
    record_host_checks(
        collection,
        connector_id,
        [(path.as_str(), matches), (address, matches)],
    )?;
    bytes.ok_or(UploadError::ReadFailed)?;
    if !matches {
        return Err(UploadError::DifferentFile);
    }
    let row = collection.feed(feed)?;
    let before = row.public_url.clone();
    if let Some(before) = before.as_deref()
        && before != address
        && !allow_new_address
    {
        return Err(UploadError::NewAddress {
            before: before.to_owned(),
            now: address.to_owned(),
        });
    }
    let live = live.map(|bytes| FileRead {
        version: version(&bytes),
        bytes,
        last_modified: None,
    });
    let verified = ManualHost::from_config(&connector_row.config)
        .map_err(PipelineError::from)?
        .verified(path.clone(), live, approved_sha);
    // The write ends the session, so collect its files first.
    let uploaded = if hosts
        .get(connector_id)
        .map_err(PipelineError::from)?
        .keeps_file_names()
    {
        Some(LastUpload {
            connector: connector_id.0,
            files: uploaded_files(collection, &hosts, &row, &session)?,
        })
    } else {
        None
    };
    hosts.insert(connector_id, Box::new(verified));
    let approved = pipeline::DiffId::new(diff_id.to_owned());
    // The write removes the draft, so read the visibility change first.
    let draft = pipeline::current_draft(collection, feed)?;
    let model = Feed::read(&Document::parse_bytes(&draft.draft_xml).map_err(PipelineError::from)?)
        .map_err(PipelineError::from)?;
    let announces = pipeline::hide_change(collection, feed, &draft, &model)?.announces;
    pipeline::write_draft_confirmed(
        collection,
        &hosts,
        library,
        web,
        reader,
        feed,
        &approved,
        confirmation.as_deref(),
    )?;
    collection.set_feed_location(feed, connector_id, &path, Some(address))?;
    // Studio read the feed at `address`, and that source comes first (ADR 0382 item 5).
    // The self link can name the earlier address. A refresh also clears the folder
    // address when the host gives no address for a path.
    collection.set_address(feed, crate::address::AddressSource::Read, Some(address))?;
    collection.record_manual_feed_address(feed, address)?;
    if let Some(uploaded) = uploaded {
        collection.set_setting(
            &format!("manual_upload_{}", feed.0),
            &serde_json::to_value(uploaded).map_err(package_error)?,
        )?;
    }
    if allow_new_address && before.as_deref().is_some_and(|before| before != address) {
        collection.record_written_feed_move(feed, before.as_deref(), unix_seconds())?;
    }
    // A write of a hidden feed sends no podping (ADR 0346 items 4, 6 and 8).
    if announces {
        let settings = crate::announce::AnnounceSettings::load(collection)?;
        let (planned, _) = crate::announce::plan(&settings, &[address.to_owned()]);
        crate::announce::queue(
            collection,
            feed,
            &planned,
            &crate::announce::Timing::DEFAULT,
            u64::try_from(unix_seconds()).unwrap_or(0),
        )?;
    }
    // A link gets the address only when the host keeps it (items 31 and 32).
    let row = collection.feed(feed)?;
    if let (Some(guid), Some(_)) = (row.podcast_guid.as_deref(), link_url(collection, &row)?) {
        pipeline::fill_feed_url(collection, guid, address)?;
    }
    collection.remove_manual_upload_session(feed)?;
    Ok(())
}

/// Give the pending feed path, or the current feed path
///
/// # Errors
/// Gives an upload error when the collection or the path is not available.
pub fn upload_feed_path(collection: &Collection, feed: FeedId) -> Result<String, UploadError> {
    if let Some(moved) = collection.draft_feed_move(feed)? {
        return Ok(moved.path);
    }
    collection.feed(feed)?.path.ok_or(UploadError::RowNotFound)
}

/// Save one upload file in the desktop folder of its manual file host.
///
/// # Errors
///
/// Gives an upload error when the session, file, folder or approved diff is not available.
pub fn save_file(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    web: &Web,
    feed: FeedId,
    file: Option<LibraryFileId>,
    diff: Option<&str>,
) -> Result<std::path::PathBuf, UploadError> {
    use crate::connector::{Connector, Expected, LocalFolder};
    let invalid = |message: &str| {
        UploadError::Pipeline(PipelineError::new(
            PipelineErrorKind::InvalidOperation,
            message,
        ))
    };
    let row = collection.feed(feed)?;
    let (_, host) = manual_host(collection, feed)?;
    let config: crate::connector::ManualHostConfig = serde_json::from_str(&host.config)
        .map_err(|_| invalid("the manual file host configuration is not valid"))?;
    let root = config
        .root
        .ok_or_else(|| invalid("the file host has no upload folder"))?;
    let folder = LocalFolder::new(&root, None);
    let (path, source, bytes) = if let Some(id) = file {
        let view = view(collection, hosts, library, feed)?;
        if !view.rows.iter().any(|row| row.file_id == id.0) {
            return Err(invalid("the file is not in this upload session"));
        }
        let file = collection.library_file(id)?;
        let release = row
            .folder
            .as_deref()
            .ok_or_else(|| invalid("the feed has no release folder"))?;
        let mut planner =
            inventory::ReleasePlanner::new(collection, hosts, &row).map_err(PipelineError::from)?;
        let plan = planner.plan(&file).map_err(PipelineError::from)?;
        (plan.path, Some(library.path(release, &file.path)), None)
    } else {
        let diff = diff.ok_or_else(|| invalid("the feed needs an approved diff"))?;
        let (bytes, _) = feed_download(collection, hosts, library, web, feed, diff)?;
        (upload_feed_path(collection, feed)?, None, Some(bytes))
    };
    let target = root.join(crate::connector::relative_path(&path).map_err(PipelineError::from)?);
    let expected = match crate::digest::sha256_file(&target) {
        Ok(hash) => Expected::Version(Version::new(format!("sha256:{hash}"))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Expected::Absent,
        Err(error) => return Err(invalid(&error.to_string())),
    };
    if let Some(source) = source {
        let mut input = std::fs::File::open(source).map_err(|error| invalid(&error.to_string()))?;
        let length = input
            .metadata()
            .map_err(|error| invalid(&error.to_string()))?
            .len();
        folder
            .write_from(&path, &mut input, length, &expected)
            .map_err(PipelineError::from)?;
    } else if let Some(bytes) = bytes {
        folder
            .write(&path, &bytes, &expected)
            .map_err(PipelineError::from)?;
    }
    Ok(target)
}

/// The result of an address from the shared address box.
#[derive(Debug, Clone, Serialize)]
pub struct AddressMatch {
    /// The address that Studio read.
    pub address: String,
    /// The matching library file, when one exists.
    pub file_id: Option<i64>,
    /// True when Studio could read the address.
    pub readable: bool,
}

/// Match pasted addresses to session files by SHA-256.
///
/// # Errors
///
/// Gives an upload error when the session or a row cannot change.
pub fn paste_addresses(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    web: &Web,
    feed: FeedId,
    text: &str,
) -> Result<Vec<AddressMatch>, UploadError> {
    let mut results = Vec::new();
    for address in text.split_whitespace() {
        let view = view(collection, hosts, library, feed)?;
        let hosted = web.hash_file(address, MAX_FILE_BYTES).ok();
        let matching = hosted.as_ref().and_then(|hosted| {
            view.rows
                .iter()
                .find(|row| row.sha256 == hosted.sha256 && row.address.is_none())
        });
        let file_id = matching.map(|row| row.file_id);
        if let Some(file_id) = file_id {
            paste(collection, hosts, library, web, feed, file_id, address)?;
        }
        results.push(AddressMatch {
            address: address.to_owned(),
            file_id,
            readable: hosted.is_some(),
        });
    }
    Ok(results)
}

/// One file of an upload package.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageFile {
    /// The new address that a pointer file must name.
    #[serde(default)]
    pub pointer_url: Option<String>,
    /// The path on the file host.
    pub path: String,
    /// The local source file, when the package uses a library file.
    pub source: Option<std::path::PathBuf>,
    /// The approved feed bytes, when this is the feed file.
    pub bytes: Option<Vec<u8>>,
    /// The expected SHA-256.
    pub sha256: String,
    /// The public address, when the file host has one.
    pub address: Option<String>,
}

fn package_error(error: impl std::fmt::Display) -> PipelineError {
    PipelineError::new(PipelineErrorKind::InvalidOperation, error.to_string())
}

/// Give the package file of each row that the draft needs.
fn planned_files(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    row: &FeedRow,
    uploads: &[UploadRow],
) -> Result<Vec<PackageFile>, UploadError> {
    let mut planner =
        inventory::ReleasePlanner::new(collection, hosts, row).map_err(PipelineError::from)?;
    let mut files = Vec::new();
    for upload in uploads.iter().filter(|upload| counts(upload)) {
        let folder = row.folder.as_deref().ok_or(UploadError::RowNotFound)?;
        let file = collection.library_file(LibraryFileId(upload.file_id))?;
        let plan = planner.plan(&file).map_err(PipelineError::from)?;
        files.push(PackageFile {
            pointer_url: None,
            path: plan.path,
            source: Some(library.path(folder, &file.path)),
            bytes: None,
            sha256: upload.sha256.clone(),
            address: plan.url,
        });
    }
    Ok(files)
}

/// The library files of the last upload to a host that keeps names. **Check
/// the Upload** outside a session reads them again (ADR 0366 items 15 and 39).
#[derive(Serialize, Deserialize)]
struct LastUpload {
    connector: i64,
    files: Vec<PackageFile>,
}

/// Give each file of the approved feed that passed its check in the session.
/// An accepted file has the SHA-256 of the hosted file (ADR 0366 item 8).
fn uploaded_files(
    collection: &Collection,
    hosts: &Hosts,
    row: &FeedRow,
    session: &ManualUploadSession,
) -> Result<Vec<PackageFile>, UploadError> {
    let document = Document::parse_bytes(&session.feed_xml).map_err(PipelineError::from)?;
    let model = Feed::read(&document).map_err(PipelineError::from)?;
    let used = pipeline::feed_addresses(&model);
    let mut planner =
        inventory::ReleasePlanner::new(collection, hosts, row).map_err(PipelineError::from)?;
    let mut files = Vec::new();
    for upload in rows_of(session)? {
        let Some(address) = upload.address else {
            continue;
        };
        if !matches!(upload.status, RowStatus::Checked | RowStatus::Accepted)
            || !used.iter().any(|value| value.as_ref() == address)
        {
            continue;
        }
        let file = collection.library_file(LibraryFileId(upload.file_id))?;
        files.push(PackageFile {
            pointer_url: None,
            path: planner.plan(&file).map_err(PipelineError::from)?.path,
            source: None,
            bytes: None,
            sha256: upload.actual_sha256.unwrap_or(upload.sha256),
            address: Some(address),
        });
    }
    Ok(files)
}

/// Give the files of the last write to a host that keeps names.
fn last_upload(collection: &Collection, row: &FeedRow) -> Result<Vec<PackageFile>, UploadError> {
    let mut files = collection
        .setting(&format!("manual_upload_{}", row.id.0))?
        .map(serde_json::from_value::<LastUpload>)
        .transpose()
        .map_err(package_error)?
        .filter(|last| Some(last.connector) == row.connector_id.map(|id| id.0))
        .map_or_else(Vec::new, |last| last.files);
    let written = match collection.written_xml(row.id)? {
        Some(bytes) => Some(bytes),
        None => collection.recorded_snapshot_xml(row)?,
    };
    if let (Some(bytes), Some(path)) = (written, row.path.clone()) {
        files.push(PackageFile {
            pointer_url: None,
            path,
            source: None,
            sha256: sha256(&bytes),
            bytes: Some(bytes),
            address: row.public_url.clone(),
        });
    }
    Ok(files)
}

/// Collect the new files of an upload package.
///
/// # Errors
///
/// Gives an upload error when the session or approved feed is not available.
pub fn package(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    web: &Web,
    feed: FeedId,
    verify_live: bool,
) -> Result<Vec<PackageFile>, UploadError> {
    let row = collection.feed(feed)?;
    if let Some(id) = row.connector_id
        && temporary_base(&collection.connector(id)?).is_some()
    {
        let mut files = saved_folder_package(collection, feed)?;
        for file in &mut files {
            if file.source.is_some() {
                file.source = Some(
                    hosts
                        .temporary_file_path(&file.path)
                        .map_err(PipelineError::from)?,
                );
            }
        }
        return Ok(files);
    }
    let (_, connector) = manual_host(collection, feed)?;
    let config: crate::connector::ManualHostConfig =
        serde_json::from_str(&connector.config).map_err(package_error)?;
    let view = view(collection, hosts, library, feed)?;
    let mut files = planned_files(collection, hosts, library, &row, &view.rows)?;
    if config.keeps_names || view.feed_ready {
        let bytes = if config.keeps_names {
            let (model, _) = pipeline::draft_model(collection, feed)?;
            crate::person_feed::check_write_dependencies(collection, feed, &model)?;
            let (session, _) = load_session(collection, feed)?;
            if current_diff_id(collection, hosts, library, feed)? != session.approved_diff_id {
                return Err(UploadError::DiffNotApproved);
            }
            if verify_live {
                check_live(
                    collection,
                    web,
                    feed,
                    row.public_url
                        .as_deref()
                        .filter(|_| session.live_xml.is_some()),
                    session.live_xml.as_deref(),
                )?;
            }
            session.feed_xml
        } else {
            feed_download(collection, hosts, library, web, feed, &view.diff_id)?.0
        };
        let path = upload_feed_path(collection, feed)?;
        let address = hosts
            .get(row.connector_id.ok_or(UploadError::NotManualHost)?)
            .map_err(PipelineError::from)?
            .public_url(&path);
        files.push(PackageFile {
            pointer_url: None,
            path,
            source: None,
            sha256: sha256(&bytes),
            bytes: Some(bytes),
            address,
        });
    }
    Ok(files)
}

/// A stored ZIP stream shared by uploads and file host backups.
pub(crate) struct StoredZip<W: std::io::Write>(zip::ZipWriter<zip::write::StreamWriter<W>>);

impl<W: std::io::Write> StoredZip<W> {
    pub(crate) fn new(output: W) -> Self {
        Self(zip::ZipWriter::new_stream(output))
    }

    pub(crate) fn entry(
        &mut self,
        path: &str,
        size: u64,
    ) -> Result<&mut impl std::io::Write, PipelineError> {
        crate::connector::relative_path(path)?;
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored)
            .large_file(size >= u64::from(u32::MAX));
        self.0.start_file(path, options).map_err(package_error)?;
        Ok(&mut self.0)
    }

    pub(crate) fn finish(self) -> Result<(), PipelineError> {
        self.0.finish().map_err(package_error)?;
        Ok(())
    }
}

/// Write an upload package as a ZIP stream with STORE entries.
///
/// # Errors
///
/// Gives a pipeline error when a source file changes or the stream fails.
pub fn write_zip(files: &[PackageFile], output: impl std::io::Write) -> Result<(), PipelineError> {
    use sha2::Digest as _;
    use std::io::Read as _;
    let mut zip = StoredZip::new(output);
    for file in files {
        if let Some(source) = &file.source {
            let mut input = std::fs::File::open(source).map_err(package_error)?;
            let entry = zip.entry(&file.path, input.metadata().map_err(package_error)?.len())?;
            let mut digest = sha2::Sha256::new();
            let mut buffer = vec![0_u8; 64 * 1024];
            loop {
                let count = input.read(&mut buffer).map_err(package_error)?;
                if count == 0 {
                    break;
                }
                digest.update(&buffer[..count]);
                std::io::Write::write_all(entry, &buffer[..count]).map_err(package_error)?;
            }
            if crate::digest::finish_hex(digest) != file.sha256 {
                return Err(package_error("the upload file changed"));
            }
        } else {
            let bytes = file.bytes.as_deref().unwrap_or_default();
            std::io::Write::write_all(zip.entry(&file.path, bytes.len() as u64)?, bytes)
                .map_err(package_error)?;
        }
    }
    zip.finish()
}

/// One public file check of an upload.
#[derive(Debug, Clone, Serialize)]
pub struct UploadCheck {
    /// The public address of this check.
    pub address: Option<String>,
    /// The path on the file host.
    pub path: String,
    /// True when the public file has the expected SHA-256.
    pub matches: bool,
}

/// Compare each public file with its upload bytes.
#[must_use]
pub fn check_package(web: &Web, files: &[PackageFile]) -> Vec<UploadCheck> {
    files
        .iter()
        .map(|file| UploadCheck {
            path: file.path.clone(),
            address: file.address.clone(),
            matches: file
                .address
                .as_deref()
                .is_some_and(|address| read_package_file(web, file, address).unwrap_or(false)),
        })
        .collect()
}

pub(crate) fn read_package_file(
    web: &Web,
    file: &PackageFile,
    address: &str,
) -> Result<bool, crate::web::WebError> {
    if let Some(url) = &file.pointer_url {
        return Ok(crate::discover::read_feed(web, address)
            .is_ok_and(|public| public.feed.new_feed_url.as_deref() == Some(url)));
    }
    Ok(web.hash_file(address, MAX_FILE_BYTES)?.sha256 == file.sha256)
}

/// The feed file of a folder host with a public address.
#[derive(Debug, Clone, Serialize)]
pub struct FolderUpload {
    /// The folder file host.
    pub connector_id: ConnectorId,
    /// The path below the public folder address.
    pub path: String,
    /// The public address of the feed file.
    pub address: String,
}

/// Give the final public address of a temporary area.
#[must_use]
pub fn temporary_base(host: &ConnectorRow) -> Option<String> {
    if host.kind == TEMPORARY_KIND {
        return crate::address::folder_url(host);
    }
    None
}

fn is_folder_upload_host(host: &ConnectorRow) -> bool {
    host.kind == LocalFolder::KIND || temporary_base(host).is_some()
}

/// Find the public folder and keep each subfolder of the feed path.
///
/// # Errors
/// Gives a pipeline error when the collection or file host is not available.
pub fn folder_destination(
    collection: &Collection,
    hosts: &Hosts,
    feed: FeedId,
) -> Result<Option<FolderUpload>, PipelineError> {
    let row = collection.feed(feed)?;
    let movement = collection.draft_feed_move(feed)?;
    let target = movement
        .as_ref()
        .map(|value| value.connector_id)
        .or(row.connector_id);
    let Some(target) = target else {
        return Ok(None);
    };
    let host = collection.connector(target)?;
    if !is_folder_upload_host(&host) {
        return Ok(None);
    }
    let path = movement
        .as_ref()
        .map(|value| value.path.as_str())
        .or(row.path.as_deref());
    let connector = hosts.get(target)?;
    let Some(address) = crate::address::host_address_move(collection, feed)?
        .filter(|address_move| {
            address_move.connector_id == target.0
                && crate::address::folder_url(&host)
                    .as_deref()
                    .is_some_and(|base| {
                        base.trim_end_matches('/') == address_move.base_url.trim_end_matches('/')
                            || !address_move.completed
                    })
                && (!address_move.completed
                    || row.public_url.as_deref() == Some(address_move.url.as_str()))
        })
        .map(|movement| movement.url)
        .or_else(|| path.and_then(|path| connector.public_url(path)))
    else {
        return Ok(None);
    };
    Ok(path.map(|path| FolderUpload {
        connector_id: target,
        path: path.to_owned(),
        address,
    }))
}

#[derive(Debug, Serialize, Deserialize)]
struct FolderAnnouncement {
    sha256: String,
    planned: Vec<crate::announce::PlannedAnnouncement>,
    #[serde(default)]
    send_at: Option<u64>,
}

/// Keep the announcement plan until the public feed file matches.
///
/// # Errors
/// Gives a collection error when Studio cannot record the plan.
pub(crate) fn defer_folder_announcement(
    collection: &Collection,
    feed: FeedId,
    bytes: &[u8],
    planned: &[crate::announce::PlannedAnnouncement],
) -> Result<(), CollectionError> {
    let value = FolderAnnouncement {
        sha256: sha256(bytes),
        planned: planned.to_vec(),
        send_at: None,
    };
    collection.set_setting(
        &format!("folder_announcement_{}", feed.0),
        &serde_json::to_value(value)
            .map_err(|error| CollectionError::invalid(error.to_string()))?,
    )
}

pub(crate) fn defer_folder_send_time(
    collection: &Collection,
    feed: FeedId,
    address: &str,
    send_at: u64,
) -> Result<(), CollectionError> {
    let key = format!("folder_announcement_{}", feed.0);
    let Some(mut value) = collection.setting(&key)?.filter(|value| !value.is_null()) else {
        return Ok(());
    };
    if value["planned"]
        .as_array()
        .is_some_and(|planned| planned.iter().any(|item| item["url"] == address))
    {
        value["send_at"] = serde_json::json!(send_at);
        collection.set_setting(&key, &value)?;
    }
    Ok(())
}

fn announce_checked_folder(
    collection: &Collection,
    feed: FeedId,
    files: &[PackageFile],
    checks: &[UploadCheck],
) -> Result<(), UploadError> {
    let key = format!("folder_announcement_{}", feed.0);
    collection.catalog_transaction(|| -> Result<(), UploadError> {
        let Some(value) = collection.setting(&key)?.filter(|value| !value.is_null()) else {
            return Ok(());
        };
        let pending: FolderAnnouncement = serde_json::from_value(value).map_err(package_error)?;
        let row = collection.feed(feed)?;
        if files.iter().zip(checks).any(|(file, check)| {
            file.pointer_url.is_none()
                && row.public_url == file.address
                && row.path.as_deref() == Some(file.path.as_str())
                && file.sha256 == pending.sha256
                && check.matches
        }) {
            crate::announce::queue(
                collection,
                feed,
                &pending.planned,
                &crate::announce::Timing::DEFAULT,
                u64::try_from(unix_seconds()).unwrap_or_default(),
            )?;
            if let Some(send_at) = pending.send_at {
                for item in &pending.planned {
                    if let Some(id) = collection.waiting_announcement(feed, &item.url)? {
                        let next = send_at.max(
                            u64::try_from(unix_seconds())
                                .unwrap_or_default()
                                .saturating_add(crate::announce::Timing::DEFAULT.first_wait),
                        );
                        collection.set_announcement_next_at(
                            id,
                            i64::try_from(next).unwrap_or(i64::MAX),
                        )?;
                    }
                }
            }
            collection.set_setting(&key, &serde_json::Value::Null)?;
        }
        Ok(())
    })
}

/// Keep the changed folder files for the check after a write.
///
/// # Errors
///
/// Gives a pipeline error when Studio cannot read the approved diff or its files.
pub fn folder_package(
    collection: &Collection,
    hosts: &Hosts,
    library: &Library,
    feed: FeedId,
) -> Result<Vec<PackageFile>, PipelineError> {
    let row = collection.feed(feed)?;
    let target = collection
        .draft_feed_move(feed)?
        .map(|movement| movement.connector_id)
        .or(row.connector_id);
    let Some(connector) = target else {
        return Ok(Vec::new());
    };
    if collection.connector(connector)?.kind != LocalFolder::KIND {
        return Ok(Vec::new());
    }
    let diff = pipeline::diff(collection, hosts, library, feed)?;
    folder_package_files(collection, library, &row, connector, &diff.operations)
}

pub(crate) fn folder_package_files(
    collection: &Collection,
    library: &Library,
    row: &FeedRow,
    connector: ConnectorId,
    operations: &[pipeline::HostOperation],
) -> Result<Vec<PackageFile>, PipelineError> {
    let mut result = Vec::new();
    if let Some(movement) = crate::address::pending_host_address_move(collection, row.id)?
        && movement.pointer
        && collection.draft_feed_move(row.id)?.is_some()
    {
        result.push(PackageFile {
            path: row.path.clone().unwrap_or_default(),
            source: None,
            sha256: sha256(&movement.pointer_bytes),
            bytes: Some(movement.pointer_bytes),
            address: Some(movement.from_url),
            pointer_url: Some(movement.url),
        });
    }
    for operation in operations.iter().filter(|operation| {
        operation.connector_id == connector
            && matches!(
                operation.kind,
                pipeline::OperationKind::Upload | pipeline::OperationKind::Copy
            )
    }) {
        let Some(id) = operation.library_file_id else {
            continue;
        };
        let file = collection.library_file(LibraryFileId(id))?;
        result.push(PackageFile {
            pointer_url: None,
            path: operation.path.clone(),
            source: Some(library.path(row.folder.as_deref().unwrap_or_default(), &file.path)),
            bytes: None,
            sha256: file.sha256.clone().unwrap_or_default(),
            address: operation.url.clone(),
        });
    }
    Ok(result)
}

/// Give true when a temporary area needs a check for its current feed file.
///
/// # Errors
///
/// Gives an error when Studio cannot read the host or the check records.
pub fn temporary_upload_pending(
    collection: &Collection,
    row: &FeedRow,
) -> Result<bool, PipelineError> {
    let held = collection.setting(&format!("folder_announcement_{}", row.id.0))?;
    // A held announcement waits for the check, also after the file host of
    // the feed changed.
    if held.as_ref().is_some_and(|value| !value.is_null()) {
        return Ok(true);
    }
    let Some(id) = row.connector_id else {
        return Ok(false);
    };
    if temporary_base(&collection.connector(id)?).is_none() {
        return Ok(false);
    }
    let checked = held == Some(serde_json::Value::Null)
        && saved_folder_package(collection, row.id)?
            .iter()
            .any(|file| {
                file.pointer_url.is_none()
                    && file.address.is_some()
                    && row.public_url == file.address
                    && row.path.as_deref() == Some(file.path.as_str())
            });
    Ok(!checked)
}

/// Record the folder upload after a completed write.
///
/// # Errors
///
/// Gives a pipeline error when Studio cannot read or record the written feed.
pub fn record_folder_package(
    collection: &Collection,
    hosts: &Hosts,
    feed: FeedId,
    mut files: Vec<PackageFile>,
) -> Result<(), PipelineError> {
    let row = collection.feed(feed)?;
    let Some(connector) = row.connector_id else {
        return Ok(());
    };
    let host = collection.connector(connector)?;
    if !is_folder_upload_host(&host) {
        return Ok(());
    }
    let destination = hosts.get(connector)?;
    let path = row
        .path
        .ok_or_else(|| package_error("the feed has no file path"))?;
    let bytes = collection
        .written_xml(feed)?
        .ok_or_else(|| package_error("the feed has no written file"))?;
    files.push(PackageFile {
        pointer_url: None,
        address: crate::address::host_address_move(collection, feed)?
            .filter(|movement| {
                movement.connector_id == connector.0
                    && row.public_url.as_deref() == Some(movement.url.as_str())
            })
            .map(|movement| movement.url)
            .or(destination.public_url(&path)),
        path,
        source: None,
        sha256: sha256(&bytes),
        bytes: Some(bytes),
    });
    if temporary_base(&host).is_some() {
        let checks = clear_host_checks(
            collection,
            connector,
            files
                .iter()
                .filter(|file| file.pointer_url.is_none())
                .map(|file| (file.path.as_str(), file.address.as_deref())),
        )?;
        let temporary = temporary_base(&host).is_some();
        for mut file in saved_folder_package(collection, feed)? {
            // The feed file is on the host now. Thus an error of this read
            // does not stop the write. Only a file that the area does not
            // have leaves the package.
            if file.pointer_url.is_none()
                && checks[&file.path].as_bool() != Some(true)
                && !files.iter().any(|new| new.path == file.path)
                && !matches!(destination.stat(&file.path), Ok(None))
            {
                // A file of the area moves with a changed final address.
                if temporary {
                    file.address = destination.public_url(&file.path);
                }
                files.push(file);
            }
        }
    }
    collection.set_setting(
        &format!("folder_upload_{}", feed.0),
        &serde_json::to_value(files).map_err(package_error)?,
    )?;
    Ok(())
}

/// Give the files of the last folder upload.
///
/// # Errors
///
/// Gives a pipeline error when the saved upload record is not correct.
pub fn saved_folder_package(
    collection: &Collection,
    feed: FeedId,
) -> Result<Vec<PackageFile>, PipelineError> {
    collection
        .setting(&format!("folder_upload_{}", feed.0))?
        .map(serde_json::from_value)
        .transpose()
        .map_err(package_error)
        .map(Option::unwrap_or_default)
}

pub(crate) fn replace_folder_package_file(
    collection: &Collection,
    connector: ConnectorId,
    path: &str,
    sha256: &str,
) -> Result<(), PipelineError> {
    if !is_folder_upload_host(&collection.connector(connector)?) {
        return Ok(());
    }
    for feed in collection
        .feeds()?
        .into_iter()
        .filter(|row| row.connector_id == Some(connector))
    {
        let mut files = saved_folder_package(collection, feed.id)?;
        if let Some(file) = files
            .iter_mut()
            .find(|file| file.pointer_url.is_none() && file.path == path)
        {
            sha256.clone_into(&mut file.sha256);
            collection.set_setting(
                &format!("folder_upload_{}", feed.id.0),
                &serde_json::to_value(files).map_err(package_error)?,
            )?;
        }
    }
    Ok(())
}

/// The result of a public upload check.
#[derive(Debug, Clone, Serialize)]
pub struct CheckResult {
    /// The result for each changed file.
    pub rows: Vec<UploadCheck>,
    /// The number of matching files.
    pub matched: usize,
    /// The number of checked files.
    pub count: usize,
    /// True when the check recorded a manual write.
    pub written: bool,
}

fn record_host_checks<'a>(
    collection: &Collection,
    connector: ConnectorId,
    checks: impl IntoIterator<Item = (&'a str, bool)>,
) -> Result<(), CollectionError> {
    let key = format!("host_checks_{}", connector.0);
    let mut recorded = collection
        .setting(&key)?
        .unwrap_or_else(|| serde_json::json!({}));
    for (path, matches) in checks {
        recorded[path] = serde_json::json!(matches);
    }
    collection.set_setting(&key, &recorded)
}

pub(crate) fn clear_host_checks<'a>(
    collection: &Collection,
    connector: ConnectorId,
    files: impl IntoIterator<Item = (&'a str, Option<&'a str>)>,
) -> Result<serde_json::Value, CollectionError> {
    let key = format!("host_checks_{}", connector.0);
    let mut checks = collection.setting(&key)?.unwrap_or_default();
    if let Some(recorded) = checks.as_object_mut() {
        for (path, address) in files {
            recorded.remove(path);
            if let Some(address) = address {
                recorded.remove(address);
            }
        }
        collection.set_setting(&key, &checks)?;
    }
    Ok(checks)
}

/// Make sure that the session of a feed has the diff that the page shows. A
/// different window can approve a later diff (ADR 0377 item 73).
///
/// # Errors
///
/// Gives an upload error when the feed has no session or a different diff.
pub fn check_shown_diff(
    collection: &Collection,
    feed: FeedId,
    diff_id: &str,
) -> Result<(), UploadError> {
    let (session, _) = load_session(collection, feed)?;
    if session.approved_diff_id == diff_id {
        Ok(())
    } else {
        Err(UploadError::DiffNotApproved)
    }
}

/// Check an upload. With the diff that the page shows, a complete check of a
/// manual host records the write of its session. With no diff, it compares the
/// files of the last write and records no write (ADR 0366 item 39).
///
/// # Errors
///
/// Gives an upload error when the session or verified write fails.
pub fn check_upload(
    collection: &mut Collection,
    hosts: Hosts,
    library: &Library,
    web: &Web,
    reader: &dyn FeedReader,
    feed: FeedId,
    diff_id: Option<&str>,
) -> Result<CheckResult, UploadError> {
    if let Some(diff_id) = diff_id {
        check_shown_diff(collection, feed, diff_id)?;
    }
    let row = collection.feed(feed)?;
    let connector = row.connector_id.ok_or(UploadError::NotManualHost)?;
    let host = collection.connector(connector)?;
    let folder = is_folder_upload_host(&host);
    if !folder {
        let config: crate::connector::ManualHostConfig =
            serde_json::from_str(&host.config).map_err(package_error)?;
        if !config.keeps_names || config.base_url.as_deref().is_none_or(str::is_empty) {
            return Err(UploadError::NotManualHost);
        }
    }
    let files = if folder {
        saved_folder_package(collection, feed)?
    } else if diff_id.is_some() {
        package(collection, &hosts, library, web, feed, false)?
    } else {
        last_upload(collection, &row)?
    };
    let checks = check_package(web, &files);
    let matched = checks.iter().filter(|check| check.matches).count();
    record_host_checks(
        collection,
        connector,
        checks.iter().zip(&files).flat_map(|(check, file)| {
            // A pointer file has the path of the feed. Only its old address gets its result.
            file.pointer_url
                .is_none()
                .then_some((check.path.as_str(), check.matches))
                .into_iter()
                .chain(
                    file.address
                        .as_deref()
                        .map(|address| (address, check.matches)),
                )
        }),
    )?;
    if matched > 0 {
        collection.set_setting(
            &format!("host_public_{}", connector.0),
            &serde_json::json!(true),
        )?;
    }
    if folder {
        announce_checked_folder(collection, feed, &files, &checks)?;
    }
    let written = !folder && diff_id.is_some() && !checks.is_empty() && matched == checks.len();
    if written {
        // Each file passed the check above, so its row needs no second read.
        let mut rows = view(collection, &hosts, library, feed)?.rows;
        for index in 0..rows.len() {
            let upload = &rows[index];
            if !counts(upload) {
                continue;
            }
            let address = upload
                .planned_address
                .clone()
                .ok_or(UploadError::AddressMissing)?;
            let check = AddressCheck {
                status: RowStatus::Checked,
                hosted: Some(HashedFile {
                    size: upload.size,
                    sha256: upload.sha256.clone(),
                    media_type: None,
                }),
            };
            record_check(
                collection, &hosts, library, feed, &mut rows, index, &address, &check,
            )?;
        }
        let view = view(collection, &hosts, library, feed)?;
        let path = upload_feed_path(collection, feed)?;
        let address = hosts
            .get(connector)
            .map_err(PipelineError::from)?
            .public_url(&path)
            .or(row.public_url.clone())
            .ok_or(UploadError::AddressMissing)?;
        write_feed(
            collection,
            hosts,
            library,
            web,
            reader,
            feed,
            &address,
            &view.diff_id,
        )?;
    }
    Ok(CheckResult {
        count: checks.len(),
        rows: checks,
        matched,
        written,
    })
}
