//! Standalone file replacement (ADR 0384 items 150 to 157).

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use musicindex_language::Language;
use serde::{Deserialize, Serialize};

use super::{FeedUse, actions, check_held, require, uses, validate_path};
use crate::collection::{
    Collection, ConnectorId, DraftRow, FeedId, FeedRow, LibraryFile, LibraryFileId,
};
use crate::connector::{
    Connector, ConnectorErrorKind, Expected, HostChanges, ListedFile, PlannedEvent, PlannedWrite,
};
use crate::digest::{sha256_file, sha256_hex};
use crate::feed::Feed;
use crate::inventory::{self, Hosts};
use crate::library::{self, Library};
use crate::media::{self, ImportedKind, plain_address};
use crate::pipeline::{self, PipelineError, PipelineErrorKind};
use crate::text::{self, Value};

/// The facts that Studio can read without conversion.
#[derive(Debug, Serialize)]
pub struct Facts {
    /// The size in bytes.
    pub size: u64,
    /// The media type, if known.
    pub media_type: Option<String>,
    /// The audio duration, if known.
    pub duration: Option<String>,
}

impl Facts {
    fn inspect(path: &Path, name: &str, size: u64) -> Self {
        let imported = media::inspect(path, name).ok();
        let duration = imported.as_ref().and_then(|file| match &file.kind {
            ImportedKind::Audio { duration, .. } => duration.clone(),
            _ => None,
        });
        Self {
            size,
            media_type: imported.map(|file| file.media_type),
            duration,
        }
    }
}

/// The feed and its access to a write.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct ReplacementFeed {
    /// The feed ID and title.
    #[serde(flatten)]
    pub feed: FeedUse,
    /// True if Studio can prepare a draft for a write.
    pub writable: bool,
}

/// The facts of the confirmation.
#[derive(Debug, Serialize)]
pub struct Plan<'a> {
    /// The confirmed file stamp.
    pub stamp: &'a str,
    /// The facts of the old file.
    pub old: &'a Facts,
    /// The facts of the new file.
    pub new: &'a Facts,
    /// The feeds that use the file.
    pub feeds: Vec<ReplacementFeed>,
    #[serde(skip)]
    files: Vec<(FeedRow, LibraryFile)>,
}

/// The facts that the user confirmed.
#[derive(Debug, Deserialize)]
pub struct Confirmation {
    /// The stamp from the plan.
    pub stamp: String,
    /// The IDs of all feeds in the plan.
    pub feeds: Vec<FeedId>,
}

impl Confirmation {
    /// Refuse a change in the stamp or feed list.
    ///
    /// # Errors
    /// Gives a stale revision error when the facts changed.
    pub fn check(&self, stamp: &str, feeds: &[ReplacementFeed]) -> Result<(), PipelineError> {
        let mut ids = self.feeds.clone();
        ids.sort_unstable_by_key(|id| id.0);
        let mut current: Vec<_> = feeds.iter().map(|feed| feed.feed.id).collect();
        current.sort_unstable_by_key(|id| id.0);
        if self.stamp != stamp || ids != current {
            return Err(stale());
        }
        Ok(())
    }
}

fn stale() -> PipelineError {
    PipelineError::new(
        PipelineErrorKind::StaleRevision,
        text::message("error-host-replacement-changed", &[]),
    )
}

/// The error after a replacement can have changed the file on the host.
#[must_use]
pub fn incomplete() -> PipelineError {
    PipelineError::new(
        PipelineErrorKind::ReplacementIncomplete,
        text::message("error-host-replacement-incomplete", &[]),
    )
}

fn local_io(_: &io::Error) -> PipelineError {
    PipelineError::new(
        PipelineErrorKind::Connector,
        text::message("error-host-replacement-local-file", &[]),
    )
}

fn active_downloads(collection: &Collection) -> Result<HashSet<LibraryFileId>, PipelineError> {
    Ok(collection
        .downloads()?
        .into_iter()
        .filter(|download| matches!(download.state.as_str(), "queued" | "running"))
        .map(|download| download.library_file_id)
        .collect())
}

/// Confirm the extension of the selected file.
///
/// # Errors
/// Gives an error if the extensions differ.
pub fn check_extension(path: &str, name: &str) -> Result<(), PipelineError> {
    if crate::audio_replace::extension(path) != crate::audio_replace::extension(name) {
        return Err(PipelineError::new(
            PipelineErrorKind::InvalidOperation,
            text::message("error-host-replacement-extension", &[]),
        ));
    }
    Ok(())
}

/// Confirm the exact path of the file on the host.
///
/// # Errors
/// Gives an error when the list fails or has no file at the exact path.
pub fn check_path(host: &dyn Connector, path: &str) -> Result<(), PipelineError> {
    let list = host.list()?;
    if list.files.iter().any(|file| file.path == path) {
        return Ok(());
    }
    let requested = path.to_lowercase();
    let message = list
        .files
        .iter()
        .find(|file| file.path.to_lowercase() == requested)
        .map_or_else(
            || {
                text::message(
                    "error-host-replacement-path-missing",
                    &[("path", Value::Text(path))],
                )
            },
            |file| {
                text::message(
                    "error-host-replacement-path-case",
                    &[("path", Value::Text(&file.path))],
                )
            },
        );
    Err(PipelineError::new(PipelineErrorKind::FileExists, message))
}

/// The files that Studio examined for a replacement.
pub struct Replacement {
    path: String,
    staged: PathBuf,
    expected: Expected,
    stamp: String,
    old: Facts,
    old_sha: String,
    old_feed_xml: bool,
    new: Facts,
    new_sha: String,
}

fn is_feed_xml(bytes: &[u8]) -> bool {
    crate::xml::Document::parse_bytes(bytes).is_ok_and(|doc| Feed::read(&doc).is_ok())
}

impl Replacement {
    /// Read the file on the host and the staged file.
    ///
    /// # Errors
    /// Gives an error when the file is missing, changes during the read or cannot be read.
    pub fn read(
        host: &dyn Connector,
        path: String,
        staged: PathBuf,
        name: &str,
    ) -> Result<Self, PipelineError> {
        validate_path(&path)?;
        check_extension(&path, name)?;
        let before = host.stat(&path)?.ok_or_else(stale)?;
        let prior = host.read(&path)?.ok_or_else(stale)?;
        if host
            .stat(&path)?
            .is_none_or(|file| file.stamp != before.stamp)
        {
            return Err(stale());
        }
        let old_sha = sha256_hex(&[&prior.bytes]);
        let new_sha = sha256_file(&staged).map_err(|error| local_io(&error))?;
        let stamp = sha256_hex(&[
            path.as_bytes(),
            staged.file_name().unwrap_or_default().as_encoded_bytes(),
            before.stamp.as_str().as_bytes(),
            prior.version.as_str().as_bytes(),
            old_sha.as_bytes(),
            new_sha.as_bytes(),
        ]);
        let old_file = tempfile::NamedTempFile::new_in(staged.parent().unwrap_or(Path::new(".")))
            .map_err(|error| local_io(&error))?;
        let mut old_bytes = old_file.as_file();
        old_bytes
            .write_all(&prior.bytes)
            .map_err(|error| local_io(&error))?;
        let old = Facts::inspect(old_file.path(), &path, prior.bytes.len() as u64);
        let new_size = fs::metadata(&staged)
            .map_err(|error| local_io(&error))?
            .len();
        let new = Facts::inspect(&staged, name, new_size);
        Ok(Self {
            path,
            staged,
            expected: Expected::Version(prior.version),
            stamp,
            old,
            old_sha,
            old_feed_xml: is_feed_xml(&prior.bytes),
            new,
            new_sha,
        })
    }

    /// The stamp of the confirmed files.
    #[must_use]
    pub fn stamp(&self) -> &str {
        &self.stamp
    }

    /// Check the feed file and list the references without a host request.
    ///
    /// # Errors
    /// Gives an error if the file is feed XML or the collection cannot be read.
    pub fn feeds(
        &self,
        collection: &Collection,
        hosts: &Hosts,
        id: ConnectorId,
        language: Language,
    ) -> Result<Vec<ReplacementFeed>, PipelineError> {
        require(actions(&collection.connector(id)?.kind).replace)?;
        validate_path(&self.path)?;
        let address = hosts.get(id)?.public_url(&self.path);
        let feed_files: Vec<_> = collection
            .feeds()?
            .into_iter()
            .filter(|row| {
                (row.connector_id == Some(id) && row.path.as_deref() == Some(&self.path))
                    || (address.is_some() && row.public_url == address)
            })
            .map(|row| feed_use(row, language))
            .collect();
        if self.old_feed_xml || !feed_files.is_empty() {
            return Err(PipelineError::new(
                PipelineErrorKind::FeedFileMoveRefused,
                text::message("error-host-replacement-feed-file", &[]),
            )
            .with_file_users(feed_files));
        }
        uses(collection, hosts, id, &self.path, language)?
            .into_iter()
            .map(|feed| {
                let row = collection.feed(feed.id)?;
                let writable =
                    (row.connector_id.is_some() && row.path.is_some() && !row.host_deleted)
                        || (collection.draft_feed_move(row.id)?.is_some()
                            && collection.draft(row.id)?.is_some());
                Ok(ReplacementFeed { feed, writable })
            })
            .collect()
    }

    /// Check holds, pending operations and the new file facts.
    ///
    /// # Errors
    /// Gives an error when Studio must refuse the replacement.
    pub fn plan(
        &self,
        collection: &Collection,
        hosts: &Hosts,
        id: ConnectorId,
        feeds: Vec<ReplacementFeed>,
        language: Language,
    ) -> Result<Plan<'_>, PipelineError> {
        check_held(collection, id, &[&self.path], language)?;
        let address = self.address(hosts, id)?;
        let rows = collection.feeds()?;
        let used: HashSet<_> = feeds.iter().map(|feed| feed.feed.id).collect();
        let mut files = Vec::new();
        for row in &rows {
            files.extend(
                self.library_files(collection, hosts, id, row, used.contains(&row.id), &address)?
                    .into_iter()
                    .map(|file| (row.clone(), file)),
            );
        }
        let file_ids: HashSet<_> = files.iter().map(|(_, file)| file.id).collect();
        let downloads = active_downloads(collection)?;
        let downloading: HashSet<_> = files
            .iter()
            .filter(|(_, file)| downloads.contains(&file.id))
            .map(|(row, _)| row.id)
            .collect();
        let mut conflicts = Vec::new();
        for row in rows {
            if downloading.contains(&row.id)
                || self.pending(
                    collection,
                    hosts,
                    id,
                    &row,
                    &file_ids,
                    used.contains(&row.id),
                    &address,
                )?
            {
                conflicts.push(feed_use(row, language));
            }
        }
        if !conflicts.is_empty() {
            let titles = conflicts
                .iter()
                .map(|feed| feed.title.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            return Err(PipelineError::new(
                PipelineErrorKind::Conflict,
                text::message(
                    "error-host-replacement-pending",
                    &[("title", Value::Text(&titles))],
                ),
            )
            .with_file_users(conflicts));
        }
        if !feeds.is_empty() && self.new.media_type.is_none() {
            return Err(PipelineError::new(
                PipelineErrorKind::InvalidOperation,
                text::message("error-host-replacement-facts", &[]),
            ));
        }
        if let Some(new) = self.new.media_type.as_deref() {
            if let Some(old) = self.old.media_type.as_deref() {
                if old != new {
                    return Err(PipelineError::new(
                        PipelineErrorKind::InvalidOperation,
                        text::message("error-host-replacement-media-type", &[]),
                    ));
                }
            } else if !new.starts_with("audio/") && !new.starts_with("video/") {
                for feed in &feeds {
                    let row = collection.feed(feed.feed.id)?;
                    if has_enclosure(collection, &row, &address)? {
                        return Err(PipelineError::new(
                            PipelineErrorKind::InvalidOperation,
                            text::message("error-host-replacement-enclosure-type", &[]),
                        ));
                    }
                }
            }
        }
        Ok(Plan {
            stamp: &self.stamp,
            old: &self.old,
            new: &self.new,
            feeds,
            files,
        })
    }

    fn address(&self, hosts: &Hosts, host: ConnectorId) -> Result<String, PipelineError> {
        Ok(hosts
            .get(host)?
            .public_url(&self.path)
            .unwrap_or_else(|| inventory::placeholder_address(&self.path)))
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "the plan supplies the file and feed matches"
    )]
    fn pending(
        &self,
        collection: &Collection,
        hosts: &Hosts,
        id: ConnectorId,
        row: &FeedRow,
        files: &HashSet<LibraryFileId>,
        used: bool,
        address: &str,
    ) -> Result<bool, PipelineError> {
        let matches = |host, path: &str| host == id && path == self.path;
        let operations = collection.draft_operations(row.id)?;
        let replacements = collection.audio_replacements(row.id)?;
        let move_to = collection.draft_feed_move(row.id)?;
        if operations
            .iter()
            .any(|op| matches(op.connector_id, &op.path))
            || replacements
                .iter()
                .any(|mark| matches(mark.connector, &mark.path))
            || move_to
                .as_ref()
                .is_some_and(|mark| matches(mark.connector_id, &mark.path))
        {
            return Ok(true);
        }
        for file in operations
            .iter()
            .filter_map(|op| op.library_file_id)
            .chain(replacements.iter().map(|mark| mark.file))
        {
            if files.contains(&file)
                || (used && collection.library_file(file)?.sha256.as_deref() == Some(&self.old_sha))
            {
                return Ok(true);
            }
        }
        if collection.draft(row.id)?.is_none() {
            return Ok(false);
        }
        let Some(model) = crate::host_layout::model(collection, row)? else {
            return Ok(false);
        };
        let urls = pipeline::feed_addresses(&model);
        if !urls.iter().any(|url| url == address) {
            return Ok(false);
        }
        if inventory::host_of(row) == Some(id)
            && collection
                .draft_files(row.id)?
                .iter()
                .any(|file| file.path == self.path)
        {
            return Ok(true);
        }
        // A normal import can plan an upload with no draft operation.
        let mut placement = inventory::ReleasePlanner::new(collection, hosts, row)?;
        placement.stored_only(true);
        for file in collection.library_files(row.id)? {
            if file.sha256.as_ref().is_some_and(|sha| sha != &self.old_sha)
                && !(self.new_sha == self.old_sha && files.contains(&file.id))
                && (inventory::host_of(row) == Some(id)
                    || move_to.as_ref().is_some_and(|mark| mark.connector_id == id))
                && placement.plan_on(&file, id)?.path == self.path
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Find the library records that the replacement changes.
    fn library_files(
        &self,
        collection: &Collection,
        hosts: &Hosts,
        id: ConnectorId,
        row: &FeedRow,
        used: bool,
        address: &str,
    ) -> Result<Vec<LibraryFile>, PipelineError> {
        let paths = collection.library_file_paths(row.id)?;
        let mut files = Vec::new();
        let mut placement = None;
        for file in collection.library_files(row.id)? {
            let kept = paths
                .iter()
                .find(|entry| entry.library_file_id == file.id && entry.connector_id == id);
            let placed = kept.is_some_and(|entry| entry.path == self.path);
            let source = file
                .source_url
                .as_deref()
                .is_some_and(|url| plain_address(url) == address)
                && kept.is_none_or(|entry| entry.path == self.path)
                && file
                    .sha256
                    .as_ref()
                    .is_none_or(|sha| sha == &self.old_sha || sha == &self.new_sha)
                && (!inventory::is_placeholder_address(address)
                    || inventory::host_of(row) == Some(id));
            let inferred = if used
                && kept.is_none()
                && file.source_url.is_none()
                && file.sha256.as_deref() == Some(&self.old_sha)
            {
                let planner = if let Some(planner) = &mut placement {
                    planner
                } else {
                    let mut planner = inventory::ReleasePlanner::new(collection, hosts, row)?;
                    planner.stored_only(true);
                    placement.insert(planner)
                };
                planner.plan_on(&file, id)?.path == self.path
            } else {
                false
            };
            if placed || source || inferred {
                files.push(file);
            }
        }
        Ok(files)
    }

    /// Prepare the library files before the host write.
    ///
    /// # Errors
    /// Gives an error when Studio cannot prepare a library file.
    pub fn prepare(
        &self,
        hosts: &Hosts,
        id: ConnectorId,
        library: Option<&Library>,
        plan: &Plan<'_>,
    ) -> Result<Prepared, PipelineError> {
        let address = self.address(hosts, id)?;
        let mut files = Vec::new();
        for (row, file) in &plan.files {
            files.push(LibraryReplacement::prepare(
                library,
                row,
                file,
                &self.staged,
            )?);
        }
        Ok(Prepared { address, files })
    }

    /// Prepare the file facts in the current drafts or the drafts from the host.
    ///
    /// # Errors
    /// Gives an error when Studio cannot read a necessary draft.
    pub fn prepare_drafts(
        &self,
        collection: &Collection,
        hosts: &Hosts,
        id: ConnectorId,
        feeds: &[ReplacementFeed],
        mut starts: BTreeMap<i64, DraftRow>,
    ) -> Result<Vec<(FeedId, DraftRow)>, PipelineError> {
        let address = self.address(hosts, id)?;
        let mut drafts = Vec::new();
        for feed in feeds.iter().filter(|feed| feed.writable) {
            let id = feed.feed.id;
            let (draft, mut model) = if let Some(draft) = collection.draft(id)? {
                (draft, pipeline::draft_model(collection, id)?.0)
            } else {
                let draft = starts.remove(&id.0).ok_or_else(stale)?;
                let model = Feed::read(&crate::xml::Document::parse_bytes(&draft.draft_xml)?)?;
                (draft, model)
            };
            change_facts(&mut model, &address, &self.new);
            let (prepared, _) = pipeline::prepare_model_replacement(draft.clone(), model)?;
            if prepared != draft {
                drafts.push((id, prepared));
            }
        }
        Ok(drafts)
    }

    /// Plan the host events for the replacement.
    ///
    /// # Errors
    /// Gives an error when the host cannot prepare its events.
    pub fn events(
        &self,
        host: &dyn Connector,
        plan_time: u64,
    ) -> Result<Vec<PlannedEvent>, PipelineError> {
        Ok(host.plan_events(
            &HostChanges {
                writes: vec![PlannedWrite {
                    path: self.path.clone(),
                    sha256: self.new_sha.clone(),
                    size: self.new.size,
                }],
                deletes: Vec::new(),
            },
            plan_time,
        )?)
    }

    /// Replace the file with the confirmed version and check the new bytes.
    ///
    /// # Errors
    /// Gives an error when the version changed, the write fails or the check fails.
    pub fn write(&self, host: &dyn Connector) -> Result<ListedFile, PipelineError> {
        let mut staged = fs::File::open(&self.staged).map_err(|error| local_io(&error))?;
        host.write_from(&self.path, &mut staged, self.new.size, &self.expected)
            .map_err(|error| {
                if error.kind() == ConnectorErrorKind::Conflict {
                    stale()
                } else {
                    incomplete()
                }
            })?;
        host.finish().map_err(|_| incomplete())?;
        let confirmed = host.stat(&self.path).map_err(|_| incomplete())?;
        let read = host.read(&self.path).map_err(|_| incomplete())?;
        if let (Some(listed), Some(read)) = (confirmed, read)
            && sha256_hex(&[&read.bytes]) == self.new_sha
            && host
                .stat(&self.path)
                .map_err(|_| incomplete())?
                .is_some_and(|file| file.stamp == listed.stamp)
        {
            return Ok(listed);
        }
        Err(incomplete())
    }
}

fn feed_use(row: FeedRow, language: Language) -> FeedUse {
    FeedUse {
        id: row.id,
        title: row
            .title
            .or(row.path)
            .unwrap_or_else(|| text::text(language, "untitled-feed", &[])),
    }
}

fn has_enclosure(
    collection: &Collection,
    row: &FeedRow,
    address: &str,
) -> Result<bool, PipelineError> {
    let uses = |model: &Feed| {
        let items = model.items.iter().map(|entry| (&entry.value, true));
        let live = model
            .live_items
            .iter()
            .map(|entry| (&entry.value.item, false));
        let matches = |url: Option<&str>| url.is_some_and(|url| plain_address(url) == address);
        items.chain(live).any(|(item, track)| {
            (track
                && item
                    .enclosure
                    .as_ref()
                    .is_some_and(|file| matches(file.url.as_deref())))
                || item.alternate_enclosures.iter().any(|alt| {
                    alt.value
                        .sources
                        .iter()
                        .any(|source| matches(source.uri.as_deref()))
                })
        })
    };
    if crate::host_layout::model(collection, row)?
        .as_ref()
        .is_some_and(uses)
    {
        return Ok(true);
    }
    let base = collection.draft(row.id)?.and_then(|draft| {
        let doc = crate::xml::Document::parse_bytes(&draft.base_xml).ok()?;
        Feed::read(&doc).ok()
    });
    Ok(base.as_ref().is_some_and(uses))
}

/// The library files that Studio prepared.
pub struct Prepared {
    address: String,
    files: Vec<LibraryReplacement>,
}

impl Prepared {
    /// Keep the library paths so a retry can find the files.
    ///
    /// # Errors
    /// Gives an error when the library files changed or Studio cannot keep a path.
    pub fn keep_library_paths(
        &self,
        collection: &Collection,
        id: ConnectorId,
        plan: &Plan<'_>,
        path: &str,
    ) -> Result<(), PipelineError> {
        if self.files.len() != plan.files.len()
            || self
                .files
                .iter()
                .zip(&plan.files)
                .any(|(prepared, (row, file))| {
                    prepared.id != file.id
                        || prepared
                            .local
                            .as_ref()
                            .map_or(file.local, |local| !local.matches(row, file))
                })
        {
            return Err(stale());
        }
        collection.catalog_transaction(|| {
            for file in &self.files {
                collection.keep_library_file_path(file.id, id, path)?;
            }
            Ok(())
        })
    }

    /// Record the checked host file and update the library and drafts.
    /// Gives the IDs of downloads that must stop.
    ///
    /// # Errors
    /// Gives an error when Studio cannot save the library or a draft.
    pub fn finish(
        self,
        collection: &Collection,
        id: ConnectorId,
        replacement: &Replacement,
        listed: &ListedFile,
        drafts: Vec<(FeedId, DraftRow)>,
    ) -> Result<Vec<LibraryFileId>, PipelineError> {
        collection.catalog_transaction(|| {
            let downloads = active_downloads(collection)?;
            let mut stopped = Vec::new();
            collection.put_host_file(id, &listed.path, listed.size, &listed.stamp)?;
            collection.set_host_file_sha(id, &listed.path, &replacement.new_sha)?;
            crate::manual_upload::clear_host_checks(
                collection,
                id,
                [(&*listed.path, Some(&*self.address))],
            )?;
            crate::manual_upload::replace_folder_package_file(
                collection,
                id,
                &listed.path,
                &replacement.new_sha,
            )?;
            for (feed, draft) in drafts {
                collection.save_draft(feed, &draft)?;
            }
            for file in self.files {
                if downloads.contains(&file.id) {
                    collection.remove_download(file.id)?;
                    stopped.push(file.id);
                }
                file.finish(collection, id, replacement, &self.address)?;
            }
            Ok(stopped)
        })
    }
}

fn change_facts(model: &mut Feed, address: &str, facts: &Facts) {
    let items = model.items.iter_mut().map(|entry| (&mut entry.value, true));
    let live = model
        .live_items
        .iter_mut()
        .map(|entry| (&mut entry.value.item, false));
    let matches = |url: Option<&str>| url.is_some_and(|url| plain_address(url) == address);
    let size = facts.size.to_string();
    for (item, track) in items.chain(live) {
        if let Some(main) = &mut item.enclosure
            && matches(main.url.as_deref())
        {
            main.length = Some(size.clone());
            if facts.media_type.is_some() {
                main.media_type.clone_from(&facts.media_type);
                if track && let Some(duration) = &facts.duration {
                    item.duration_seconds = crate::duration::parse_duration(duration);
                }
            }
        }
        for alternate in &mut item.alternate_enclosures {
            if alternate
                .value
                .sources
                .iter()
                .any(|source| matches(source.uri.as_deref()))
            {
                alternate.value.length = Some(size.clone());
                if facts.media_type.is_some() {
                    alternate.value.media_type.clone_from(&facts.media_type);
                }
            }
        }
    }
}

struct LibraryReplacement {
    id: LibraryFileId,
    local: Option<LocalReplacement>,
}

struct LocalReplacement {
    new: tempfile::NamedTempFile,
    path: PathBuf,
    folder: PathBuf,
    folder_name: String,
}

fn rename_noclobber(from: &Path, to: &Path) -> io::Result<()> {
    let mut path = tempfile::TempPath::try_from_path(from)?;
    // Keep the source file if the rename fails.
    path.disable_cleanup(true);
    path.persist_noclobber(to).map_err(|error| error.error)
}

fn hash_names(path: &str, sha: &str) -> impl Iterator<Item = String> {
    let first = inventory::hash_name(path, sha);
    let second = inventory::hash_name(&first, sha);
    let (parent, file) = path.rsplit_once('/').map_or(("", path), |(p, f)| (p, f));
    [first, second].into_iter().chain((2..).map(move |index| {
        let prefix = format!("{index}-");
        let name = inventory::hash_name(&format!("{prefix}{file}"), sha);
        let name = if name.starts_with(&prefix) {
            name
        } else {
            inventory::hash_name(&format!("{prefix}file"), sha)
        };
        if parent.is_empty() {
            name
        } else {
            format!("{parent}/{name}")
        }
    }))
}

impl LocalReplacement {
    fn matches(&self, row: &FeedRow, file: &LibraryFile) -> bool {
        row.folder.as_deref() == Some(&self.folder_name)
            && self.path == self.folder.join(&file.path)
    }

    fn install(
        self,
        collection: &Collection,
        file: &LibraryFile,
        current_sha: &str,
        new_sha: &str,
    ) -> Result<Option<(String, PathBuf)>, PipelineError> {
        let replacing = current_sha != new_sha;
        let sha = if replacing {
            current_sha
        } else if let Some(sha) = file.sha256.as_deref().filter(|sha| *sha != new_sha) {
            sha
        } else {
            return Ok(None);
        };
        let records = collection.library_files(file.feed_id)?;
        for name in hash_names(&file.path, sha) {
            if records.iter().any(|record| record.path == name) {
                continue;
            }
            let path = self.folder.join(&name);
            if replacing {
                match rename_noclobber(&self.path, &path) {
                    Ok(()) => {}
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(error) => return Err(local_io(&error)),
                }
                if let Err(error) = self.new.persist_noclobber(&self.path) {
                    let _ = rename_noclobber(&path, &self.path);
                    return Err(local_io(&error.error));
                }
                return Ok(Some((name, path)));
            }
            match fs::symlink_metadata(&path) {
                Ok(meta) if meta.is_file() => {
                    if sha256_file(&path).map_err(|error| local_io(&error))? == sha {
                        return Ok(Some((name, path)));
                    }
                }
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
                Err(error) => return Err(local_io(&error)),
            }
        }
        unreachable!("the iterator gives a new hash name");
    }
}

impl LibraryReplacement {
    fn prepare(
        library: Option<&Library>,
        row: &FeedRow,
        file: &LibraryFile,
        staged: &Path,
    ) -> Result<Self, PipelineError> {
        let local = if let Some((library, folder)) = library.zip(row.folder.as_deref()) {
            let path = library.path(folder, &file.path);
            if file.local {
                sha256_file(&path).map_err(|error| local_io(&error))?;
            }
            let parent = path
                .ancestors()
                .skip(1)
                .find(|parent| parent.is_dir())
                .unwrap_or(library.root());
            let mut new =
                tempfile::NamedTempFile::new_in(parent).map_err(|error| local_io(&error))?;
            io::copy(
                &mut fs::File::open(staged).map_err(|error| local_io(&error))?,
                &mut new,
            )
            .map_err(|error| local_io(&error))?;
            // Only the owner can read a new temporary file. The library file
            // gets the permissions of a usual file.
            fs::metadata(staged)
                .and_then(|meta| new.as_file().set_permissions(meta.permissions()))
                .map_err(|error| local_io(&error))?;
            Some(LocalReplacement {
                new,
                path,
                folder: library.path(folder, ""),
                folder_name: folder.to_owned(),
            })
        } else if file.local {
            return Err(PipelineError::new(
                PipelineErrorKind::NoFolder,
                text::message("error-release-no-folder", &[]),
            ));
        } else {
            None
        };
        Ok(Self { id: file.id, local })
    }

    fn finish(
        self,
        collection: &Collection,
        id: ConnectorId,
        replacement: &Replacement,
        address: &str,
    ) -> Result<(), PipelineError> {
        let file = collection.library_file(self.id)?;
        let media_type = replacement
            .new
            .media_type
            .as_deref()
            .unwrap_or(&file.media_type);
        if file.local {
            let local = self.local.ok_or_else(stale)?;
            let row = collection.feed(file.feed_id)?;
            if !local.matches(&row, &file) {
                return Err(stale());
            }
            let path = local.path.clone();
            let old_sha = sha256_file(&local.path).map_err(|error| local_io(&error))?;
            if let Some((name, hash_path)) =
                local.install(collection, &file, &old_sha, &replacement.new_sha)?
            {
                let sha = sha256_file(&hash_path).map_err(|error| local_io(&error))?;
                collection.add_library_file(
                    file.feed_id,
                    &name,
                    fs::metadata(&hash_path)
                        .map_err(|error| local_io(&error))?
                        .len(),
                    Some(&sha),
                    &file.media_type,
                    true,
                    None,
                    library::file_stamp(&hash_path).as_deref(),
                )?;
            }
            collection.set_library_file_local(
                file.id,
                replacement.new.size,
                &replacement.new_sha,
                library::file_stamp(&path).as_deref(),
            )?;
        }
        collection.update_replaced_library_file(
            file.id,
            replacement.new.size,
            media_type,
            address,
            &replacement.new_sha,
        )?;
        collection.record_library_file_path(file.id, id, &replacement.path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collection::{AudioReplacement, DraftOperationKind};
    use crate::connector::LocalFolder;

    const ADDRESS: &str = "https://files.example/notes.txt";
    const OLD: &[u8] = b"old notes";
    const NEW: &[u8] = b"new notes";

    struct Case {
        root: tempfile::TempDir,
        library: Library,
        collection: Collection,
        hosts: Hosts,
        id: ConnectorId,
        feed: FeedId,
        replacement: Replacement,
    }

    impl Case {
        fn new() -> Self {
            let root = tempfile::tempdir().unwrap();
            let library = Library::open(root.path().join("library")).unwrap();
            let mut collection = Collection::open_in_memory().unwrap();
            let id = collection
                .add_connector("local", "Files", "{}", None)
                .unwrap();
            let feed = collection.add_feed(None, Some((id, "feed.xml"))).unwrap();
            collection.set_feed_folder(feed, "release").unwrap();
            fs::create_dir_all(library.path("release", "")).unwrap();
            let staged = root.path().join("staged");
            fs::write(&staged, NEW).unwrap();
            let host = LocalFolder::new(
                root.path().join("host"),
                Some("https://files.example".to_owned()),
            );
            host.write("notes.txt", OLD, &Expected::Absent).unwrap();
            let replacement =
                Replacement::read(&host, "notes.txt".to_owned(), staged, "notes.txt").unwrap();
            let mut hosts = Hosts::new();
            hosts.insert(id, Box::new(host));
            Self {
                root,
                library,
                collection,
                hosts,
                id,
                feed,
                replacement,
            }
        }

        fn file(
            &self,
            name: &str,
            sha: Option<&str>,
            local: bool,
            url: Option<&str>,
        ) -> LibraryFileId {
            self.collection
                .add_library_file(
                    self.feed,
                    name,
                    OLD.len() as u64,
                    sha,
                    "text/plain",
                    local,
                    url,
                    None,
                )
                .unwrap()
        }

        fn prepare(&self, file: LibraryFileId) -> LibraryReplacement {
            LibraryReplacement::prepare(
                Some(&self.library),
                &self.collection.feed(self.feed).unwrap(),
                &self.collection.library_file(file).unwrap(),
                &self.replacement.staged,
            )
            .unwrap()
        }

        fn finish(&self, prepared: LibraryReplacement) -> Result<(), PipelineError> {
            prepared.finish(&self.collection, self.id, &self.replacement, ADDRESS)
        }

        fn plan(&self, feeds: Vec<ReplacementFeed>) -> Result<Plan<'_>, PipelineError> {
            self.replacement
                .plan(&self.collection, &self.hosts, self.id, feeds, Language::En)
        }
    }

    #[test]
    fn replacement_keeps_the_current_library_bytes_once_without_overwriting_a_hash_file() {
        let case = Case::new();
        let dir = case.library.path("release", "");
        let path = dir.join("notes.txt");
        fs::write(&path, OLD).unwrap();
        let file = case.file("notes.txt", None, true, None);
        let prepared = case.prepare(file);
        let edited = b"library edit during the host write";
        let sha = sha256_hex(&[edited]);
        let hash_name = inventory::hash_name("notes.txt", &sha);
        let collision = dir.join(&hash_name);
        fs::write(&collision, b"keep this file").unwrap();
        fs::write(&path, edited).unwrap();
        let linked = case.root.path().join("link-to-old-file");
        fs::hard_link(&path, &linked).unwrap();
        case.finish(prepared).unwrap();
        let saved = inventory::hash_name(&hash_name, &sha);
        assert_eq!(fs::read(dir.join(&saved)).unwrap(), edited);
        assert_eq!(fs::read(&collision).unwrap(), b"keep this file");
        assert_eq!(fs::read(&path).unwrap(), NEW);
        assert_eq!(
            fs::metadata(&path).unwrap().permissions(),
            fs::metadata(&case.replacement.staged)
                .unwrap()
                .permissions()
        );
        assert!(
            case.collection
                .library_files(case.feed)
                .unwrap()
                .iter()
                .any(|file| file.path == saved && file.sha256.as_deref() == Some(&sha))
        );

        case.finish(case.prepare(file)).unwrap();
        assert_eq!(case.collection.library_files(case.feed).unwrap().len(), 2);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 3);
        fs::write(linked, b"edit through the old link").unwrap();
        assert_eq!(
            fs::read(dir.join(saved)).unwrap(),
            b"edit through the old link"
        );
    }

    #[cfg(unix)]
    #[test]
    fn replacement_restores_the_old_name_when_the_new_file_cannot_be_installed() {
        let case = Case::new();
        let path = case.library.path("release", "notes.txt");
        fs::write(&path, OLD).unwrap();
        let prepared = case.prepare(case.file("notes.txt", None, true, None));
        fs::remove_file(prepared.local.as_ref().unwrap().new.path()).unwrap();
        assert!(case.finish(prepared).is_err());
        assert_eq!(fs::read(&path).unwrap(), OLD);
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    fn replacement_keeps_a_download_that_completes_after_prepare() {
        let case = Case::new();
        let file = case.file("notes.txt", None, false, Some(ADDRESS));
        let pending = case.file("other.txt", None, false, Some(ADDRESS));
        let plan = case.plan(Vec::new()).unwrap();
        let prepared = case
            .replacement
            .prepare(&case.hosts, case.id, Some(&case.library), &plan)
            .unwrap();
        let part = case.root.path().join("download.part");
        fs::write(&part, OLD).unwrap();
        case.collection.queue_download(file).unwrap();
        crate::download::finish(
            &case.collection,
            &case.library,
            &case.collection.library_file(file).unwrap(),
            &part,
            &crate::download::hash_part(&part).unwrap(),
        )
        .unwrap();
        case.collection.queue_download(pending).unwrap();
        let listed = case
            .replacement
            .write(case.hosts.get(case.id).unwrap())
            .unwrap();
        assert_eq!(
            prepared
                .finish(
                    &case.collection,
                    case.id,
                    &case.replacement,
                    &listed,
                    Vec::new(),
                )
                .unwrap(),
            [pending],
        );
        assert_eq!(case.collection.downloads().unwrap(), []);
        let hash_name = inventory::hash_name("notes.txt", &case.replacement.old_sha);
        assert_eq!(
            fs::read(case.library.path("release", &hash_name)).unwrap(),
            OLD
        );
        assert_eq!(
            fs::read(case.library.path("release", "notes.txt")).unwrap(),
            NEW
        );
        assert_eq!(
            case.collection.library_file(file).unwrap().sha256,
            Some(case.replacement.new_sha)
        );
    }

    #[test]
    fn replacement_refuses_a_queued_library_download() {
        let case = Case::new();
        let file = case.file("notes.txt", None, false, Some(ADDRESS));
        case.collection.queue_download(file).unwrap();
        let error = case.plan(Vec::new()).unwrap_err();
        assert_eq!(error.kind(), PipelineErrorKind::Conflict);
        assert_eq!(error.file_users()[0].id, case.feed);
        case.collection.fail_download(file, "No data.").unwrap();
        assert!(case.plan(Vec::new()).is_ok());
    }

    #[test]
    fn replacement_refuses_pending_library_work_with_the_old_host_hash() {
        let case = Case::new();
        let other = case
            .collection
            .add_connector("local", "Other", "{}", None)
            .unwrap();
        let file = case.file("copy.txt", Some(&case.replacement.old_sha), false, None);
        let draft_xml = format!(
            "<rss><channel><title>Album</title><item><enclosure url=\"{ADDRESS}\" length=\"9\" type=\"text/plain\"/></item></channel></rss>"
        ).into_bytes();
        case.collection
            .save_draft(
                case.feed,
                &DraftRow {
                    base_version: None,
                    base_xml: draft_xml.clone(),
                    draft_xml,
                },
            )
            .unwrap();
        let feeds = || {
            case.replacement
                .feeds(&case.collection, &case.hosts, case.id, Language::En)
                .unwrap()
        };
        assert_eq!(feeds().len(), 1);
        assert_eq!(
            case.replacement
                .library_files(
                    &case.collection,
                    &case.hosts,
                    case.id,
                    &case.collection.feed(case.feed).unwrap(),
                    true,
                    ADDRESS,
                )
                .unwrap(),
            [],
        );

        case.collection
            .add_draft_operation(
                case.feed,
                DraftOperationKind::Copy,
                Some(file),
                other,
                "copy.txt",
            )
            .unwrap();
        assert_eq!(
            case.plan(feeds()).unwrap_err().kind(),
            PipelineErrorKind::Conflict
        );
        case.collection.remove_draft_operations(case.feed).unwrap();

        case.collection
            .put_audio_replacement(
                case.feed,
                &AudioReplacement {
                    file,
                    connector: other,
                    path: "copy.txt".to_owned(),
                    address: String::new(),
                    stamp: String::new(),
                    guid: String::new(),
                    old_file: None,
                    local_name: "copy.txt".to_owned(),
                },
            )
            .unwrap();
        assert_eq!(
            case.plan(feeds()).unwrap_err().kind(),
            PipelineErrorKind::Conflict
        );
        assert!(case.plan(Vec::new()).is_ok());
    }

    #[test]
    fn replacement_matches_a_source_url_only_with_a_compatible_path_and_hash() {
        let case = Case::new();
        let old = case.file(
            "old.txt",
            Some(&case.replacement.old_sha),
            false,
            Some(ADDRESS),
        );
        let new = case.file(
            "new.txt",
            Some(&case.replacement.new_sha),
            false,
            Some(ADDRESS),
        );
        let unknown = case.file("unknown.txt", None, false, Some(ADDRESS));
        case.file(
            "different.txt",
            Some(&sha256_hex(&[b"different"])),
            false,
            Some(ADDRESS),
        );
        let moved = case.file(
            "moved.txt",
            Some(&case.replacement.old_sha),
            false,
            Some(ADDRESS),
        );
        case.collection
            .record_library_file_path(moved, case.id, "elsewhere/notes.txt")
            .unwrap();
        let files: HashSet<_> = case
            .plan(Vec::new())
            .unwrap()
            .files
            .into_iter()
            .map(|(_, file)| file.id)
            .collect();
        assert_eq!(files, [old, new, unknown].into());
    }

    #[test]
    fn replacement_retry_records_the_hash_file_after_a_database_rollback() {
        let case = Case::new();
        let sha = &case.replacement.old_sha;
        let file = case.file("notes.txt", Some(sha), true, Some(ADDRESS));
        let path = case.library.path("release", "notes.txt");
        let name = inventory::hash_name("notes.txt", sha);
        let kept = case.library.path("release", &name);
        fs::write(&path, OLD).unwrap();
        let prepared = case.prepare(file);
        let rollback: Result<(), PipelineError> = case.collection.catalog_transaction(|| {
            case.finish(prepared)?;
            Err(incomplete())
        });
        assert_eq!(
            rollback.unwrap_err().kind(),
            PipelineErrorKind::ReplacementIncomplete
        );
        assert_eq!(fs::read(&path).unwrap(), NEW);
        assert_eq!(fs::read(kept).unwrap(), OLD);
        assert_eq!(case.collection.library_files(case.feed).unwrap().len(), 1);
        case.finish(case.prepare(file)).unwrap();
        let files = case.collection.library_files(case.feed).unwrap();
        let saved = files.iter().find(|file| file.path == name).unwrap();
        assert_eq!(saved.sha256.as_ref(), Some(sha));
        assert_eq!(saved.size, OLD.len() as u64);
    }

    const ENCLOSURES: &str = r#"<rss xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd" xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><item><title>Song</title><guid>track</guid><itunes:duration>12</itunes:duration><enclosure url="https://op3.dev/e,pg=feed/files.example/song.mp3" type="old/type" length="11"/><podcast:alternateEnclosure type="old/type" length="11"><podcast:source uri="https://files.example/song.mp3"/></podcast:alternateEnclosure><podcast:alternateEnclosure type="audio/flac" length="21"><podcast:source uri="https://files.example/song.flac"/></podcast:alternateEnclosure></item></channel></rss>"#;

    #[test]
    fn replacement_updates_main_and_alternate_facts_at_the_same_plain_address() {
        let doc = crate::xml::Document::parse(ENCLOSURES).unwrap();
        let mut model = Feed::read(&doc).unwrap();
        change_facts(
            &mut model,
            "https://files.example/song.mp3",
            &Facts {
                size: 31,
                media_type: Some("audio/mpeg".to_owned()),
                duration: Some("00:00:20".to_owned()),
            },
        );
        let item = &model.items[0].value;
        let main = item.enclosure.as_ref().unwrap();
        assert_eq!(
            main.url.as_deref(),
            Some("https://op3.dev/e,pg=feed/files.example/song.mp3")
        );
        assert_eq!(main.media_type.as_deref(), Some("audio/mpeg"));
        assert_eq!(main.length.as_deref(), Some("31"));
        assert_eq!(item.duration_seconds, Some(20));
        let alternates = &item.alternate_enclosures;
        assert_eq!(alternates[0].value.length.as_deref(), Some("31"));
        assert_eq!(
            alternates[0].value.media_type.as_deref(),
            Some("audio/mpeg")
        );
        assert_eq!(alternates[1].value.length.as_deref(), Some("21"));
        assert_eq!(item.guid.as_deref(), Some("track"));
    }

    #[test]
    fn replacement_changes_only_length_when_the_media_type_is_unknown() {
        let doc = crate::xml::Document::parse(ENCLOSURES).unwrap();
        let mut model = Feed::read(&doc).unwrap();
        change_facts(
            &mut model,
            "https://files.example/song.mp3",
            &Facts {
                size: 31,
                media_type: None,
                duration: Some("00:00:20".to_owned()),
            },
        );
        let item = &model.items[0].value;
        let main = item.enclosure.as_ref().unwrap();
        assert_eq!(main.length.as_deref(), Some("31"));
        assert_eq!(main.media_type.as_deref(), Some("old/type"));
        assert_eq!(item.duration_seconds, Some(12));
        assert_eq!(
            item.alternate_enclosures[0].value.length.as_deref(),
            Some("31")
        );
        assert_eq!(
            item.alternate_enclosures[0].value.media_type.as_deref(),
            Some("old/type")
        );
    }

    #[test]
    fn replacement_uses_the_version_from_the_read() {
        let dir = tempfile::tempdir().unwrap();
        let host = LocalFolder::new(dir.path().join("host"), None);
        let before = host
            .write("notes.txt", b"before", &Expected::Absent)
            .unwrap();
        let staged = dir.path().join("new.part");
        fs::write(&staged, b"new").unwrap();
        let replacement =
            Replacement::read(&host, "notes.txt".to_owned(), staged, "new.txt").unwrap();
        host.write("notes.txt", b"outside", &Expected::Version(before))
            .unwrap();
        assert_eq!(
            replacement.write(&host).unwrap_err().kind(),
            PipelineErrorKind::StaleRevision
        );
        assert_eq!(host.read("notes.txt").unwrap().unwrap().bytes, b"outside");
    }
}
