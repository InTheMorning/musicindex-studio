//! The host inventory: what Studio saw on each host, and where each
//! library file goes on its host (ADR 0036).
//!
//! A scan keeps `host_files` in step with the list of files of one host.
//! The other functions find a copy of a library file on a host, and plan
//! the address of a library file on its host (ADR 0035 items 12, 13 and
//! 16).

use std::collections::{HashMap, HashSet};
use std::fmt;

use crate::collection::{Collection, CollectionError, ConnectorId, FeedRow, LibraryFile};
use crate::connector::{Connector, ConnectorError, ConnectorErrorKind, Stamp};
use crate::digest::sha256_hex;
use crate::media::plain_address;
#[cfg(test)]
use crate::pipeline::release_path;
use crate::text::Message;

/// The kind of an [`InventoryError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum InventoryErrorKind {
    /// The set of hosts has no connector for this host.
    UnknownHost,
    /// The host needs a secret from the vault, and the vault is locked
    /// (ADR 0017).
    VaultLocked,
    /// The open vault does not have the key of this file host.
    HostKeyMissing,
    /// The file and the feed give no host at all.
    NoHost,
    /// The connector failed.
    Connector,
    /// The collection database failed.
    Collection,
}

/// An error from an inventory function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventoryError {
    kind: InventoryErrorKind,
    message: Message,
}

impl InventoryError {
    fn new(kind: InventoryErrorKind, message: impl Into<Message>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    /// The message, with the text that the UI shows when it has one.
    #[must_use]
    pub fn message(&self) -> Message {
        self.message.clone()
    }

    /// The kind of the error.
    #[must_use]
    pub fn kind(&self) -> InventoryErrorKind {
        self.kind
    }
}

impl fmt::Display for InventoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message.fmt(f)
    }
}

impl std::error::Error for InventoryError {}

impl From<CollectionError> for InventoryError {
    fn from(error: CollectionError) -> Self {
        Self::new(InventoryErrorKind::Collection, error.message())
    }
}

impl From<ConnectorError> for InventoryError {
    fn from(error: ConnectorError) -> Self {
        let kind = match error.kind() {
            crate::connector::ConnectorErrorKind::VaultLocked => InventoryErrorKind::VaultLocked,
            crate::connector::ConnectorErrorKind::HostKeyMissing => {
                InventoryErrorKind::HostKeyMissing
            }
            _ => InventoryErrorKind::Connector,
        };
        Self::new(kind, error.message())
    }
}

/// The connector of each host that an inventory function can use, keyed
/// by its ID in the collection (ADR 0036 item 6).
///
/// The API makes this set with [`crate::connector::from_row`] and the
/// vault. It leaves out a host that needs a secret while the vault is
/// locked, and marks it instead, so that [`Hosts::get`] of that host
/// gives [`InventoryErrorKind::VaultLocked`] (ADR 0017). Tests make the
/// set from local folders.
#[derive(Default)]
pub struct Hosts {
    by_id: HashMap<ConnectorId, Box<dyn Connector>>,
    locked: HashSet<ConnectorId>,
    missing_keys: HashMap<ConnectorId, ConnectorError>,
    temporary_root: Option<std::path::PathBuf>,
}

impl fmt::Debug for Hosts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Hosts").finish_non_exhaustive()
    }
}

impl Hosts {
    /// A set with no host.
    #[must_use]
    pub fn new() -> Self {
        Self {
            by_id: HashMap::new(),
            locked: HashSet::new(),
            missing_keys: HashMap::new(),
            temporary_root: None,
        }
    }

    /// Give this set the server folder of its temporary area.
    #[must_use]
    pub fn with_temporary_root(mut self, root: Option<std::path::PathBuf>) -> Self {
        self.temporary_root = root;
        self
    }

    pub(crate) fn temporary_file_path(
        &self,
        path: &str,
    ) -> Result<std::path::PathBuf, ConnectorError> {
        let path = crate::connector::relative_path(path)?;
        let root = self.temporary_root.as_ref().ok_or_else(|| {
            ConnectorError::new(
                ConnectorErrorKind::InvalidConfig,
                "The temporary area has no folder.",
            )
        })?;
        Ok(root.join(path))
    }

    /// Add the connector of a host to the set.
    pub fn insert(&mut self, id: ConnectorId, connector: Box<dyn Connector>) {
        self.by_id.insert(id, connector);
    }

    /// Mark a host as needing the vault, while the vault is locked. A
    /// later [`Hosts::get`] of this host gives
    /// [`InventoryErrorKind::VaultLocked`] instead of
    /// [`InventoryErrorKind::UnknownHost`] (ADR 0017).
    pub fn insert_locked(&mut self, id: ConnectorId) {
        self.locked.insert(id);
    }

    /// Keep the missing-key error of a file host.
    pub fn insert_missing_key(&mut self, id: ConnectorId, error: ConnectorError) {
        self.missing_keys.insert(id, error);
    }

    /// The connector of a host.
    ///
    /// # Errors
    ///
    /// Gives [`InventoryErrorKind::HostKeyMissing`] when the open vault has no key for the host.
    /// Gives [`InventoryErrorKind::VaultLocked`] when the host needs the
    /// vault and the vault is locked, and
    /// [`InventoryErrorKind::UnknownHost`] when the set has no connector
    /// for this host at all.
    pub fn get(&self, id: ConnectorId) -> Result<&dyn Connector, InventoryError> {
        if let Some(connector) = self.by_id.get(&id) {
            return Ok(connector.as_ref());
        }
        if let Some(error) = self.missing_keys.get(&id) {
            return Err(error.clone().into());
        }
        if self.locked.contains(&id) {
            return Err(InventoryError::new(
                InventoryErrorKind::VaultLocked,
                format!("host {} needs the vault, and the vault is locked", id.0),
            ));
        }
        Err(InventoryError::new(
            InventoryErrorKind::UnknownHost,
            format!("the set of hosts has no connector for host {}", id.0),
        ))
    }

    /// The ID of each host of the set that the vault did not lock out.
    pub fn ids(&self) -> impl Iterator<Item = ConnectorId> + '_ {
        self.by_id.keys().copied()
    }
}

/// The result of one scan of a host (ADR 0036 item 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize)]
pub struct ScanResult {
    /// The number of files that are new since the last scan.
    pub new: usize,
    /// The number of files whose version changed since the last scan.
    pub changed: usize,
    /// The number of files that are gone since the last scan.
    pub gone: usize,
}

/// List a host, and keep its row of `host_files` in step with the list
/// (ADR 0036 item 6).
///
/// The function records the size, the version and the time of each file
/// that the list gives. A file keeps its recorded SHA-256 when its
/// version did not change, and loses it otherwise. The function removes
/// the row of each file that the list no longer has.
///
/// # Errors
///
/// Gives [`InventoryErrorKind::UnknownHost`] when the set has no
/// connector for this host, or an [`InventoryError`] when the list fails
/// or the collection database fails.
pub fn scan(
    collection: &Collection,
    hosts: &Hosts,
    connector_id: ConnectorId,
) -> Result<ScanResult, InventoryError> {
    let connector = hosts.get(connector_id)?;
    if connector.is_manual() {
        return Ok(ScanResult::default());
    }
    let list = connector.list()?;
    record_scan(collection, connector_id, &list)
}

/// Record a file list after a connector read without a workspace lock
///
/// # Errors
/// Gives an error when the collection cannot store the list.
pub fn record_scan(
    collection: &Collection,
    connector_id: ConnectorId,
    list: &crate::connector::FileList,
) -> Result<ScanResult, InventoryError> {
    let before: HashMap<String, Stamp> = collection
        .host_files(connector_id)?
        .into_iter()
        .map(|file| (file.path, file.stamp))
        .collect();

    // The list gives the size and the stamp of each file, so the scan
    // reads no file (ADR 0036 item 6).
    let mut result = ScanResult::default();
    let mut seen: HashSet<String> = HashSet::new();
    for file in &list.files {
        seen.insert(file.path.clone());
        collection.put_host_file(connector_id, &file.path, file.size, &file.stamp)?;
        match before.get(&file.path) {
            None => result.new += 1,
            Some(old) if old != &file.stamp => result.changed += 1,
            Some(_) => {}
        }
    }
    for path in before.keys() {
        if !seen.contains(path) {
            collection.remove_host_file(connector_id, path)?;
            result.gone += 1;
        }
    }
    crate::host_layout::detect(collection, connector_id)?;
    Ok(result)
}

/// The recorded SHA-256 of a host file, or `None` when the file is gone
/// from the host (ADR 0036 item 6).
///
/// The function gives the recorded SHA-256 of the file, when the
/// inventory has one. Otherwise it reads the file, records its SHA-256,
/// and gives it.
///
/// # Errors
///
/// Gives [`InventoryErrorKind::UnknownHost`] when the set has no
/// connector for this host, or an [`InventoryError`] when the read fails
/// or the collection database fails.
pub fn host_sha(
    collection: &Collection,
    hosts: &Hosts,
    connector_id: ConnectorId,
    path: &str,
) -> Result<Option<String>, InventoryError> {
    if let Some(sha256) = collection
        .host_file(connector_id, path)?
        .and_then(|file| file.sha256)
    {
        return Ok(Some(sha256));
    }
    let connector = hosts.get(connector_id)?;
    // A host can give the SHA-256 with no read of the file.
    if let Some(sha256) = connector.sha256(path)? {
        let Some(listed) = connector.stat(path)? else {
            return Ok(None);
        };
        collection.put_host_file(connector_id, path, listed.size, &listed.stamp)?;
        collection.set_host_file_sha(connector_id, path, &sha256)?;
        return Ok(Some(sha256));
    }
    let Some(read) = connector.read(path)? else {
        return Ok(None);
    };
    // The stamp after the read: when the file changed during the read, the
    // stamp is new, and the next scan clears the SHA-256 of the row.
    let Some(listed) = connector.stat(path)? else {
        return Ok(None);
    };
    collection.put_host_file(connector_id, path, listed.size, &listed.stamp)?;
    let sha256 = sha256_hex(&[&read.bytes]);
    collection.set_host_file_sha(connector_id, path, &sha256)?;
    Ok(Some(sha256))
}

/// A copy of a library file on a host, with the same size and the same
/// SHA-256 (ADR 0036 item 7 and item 9).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Copy {
    /// The host.
    pub connector_id: ConnectorId,
    /// The path of the file on the host.
    pub path: String,
    /// The public address of the file, when the host gives one.
    pub url: Option<String>,
}

/// Each host file with the same size and the same SHA-256 as a library
/// file (ADR 0036 item 7 and item 9).
///
/// The function reads a SHA-256 only for a host file with the same size
/// as `file`. A file with no SHA-256 is a remote file. Its copies are the
/// host files whose public address is its `source_url` (ADR 0204 item 5).
///
/// # Errors
///
/// Gives an [`InventoryError`] when a list or a read fails, or the
/// collection database fails.
pub fn copies(
    collection: &Collection,
    hosts: &Hosts,
    file: &LibraryFile,
) -> Result<Vec<Copy>, InventoryError> {
    let mut found = Vec::new();
    for connector_id in hosts.ids() {
        for host_file in collection.host_files(connector_id)? {
            let connector = hosts.get(connector_id)?;
            let url = connector.public_url(&host_file.path);
            if let Some(wanted) = &file.sha256 {
                if host_file.size != file.size {
                    continue;
                }
                let sha256 = match &host_file.sha256 {
                    Some(sha256) => Some(sha256.clone()),
                    None => host_sha(collection, hosts, connector_id, &host_file.path)?,
                };
                if sha256.as_deref() != Some(wanted.as_str()) {
                    continue;
                }
            } else {
                // The source address of an older record can carry an OP3
                // prefix (ADR 0076 item 2).
                let source = file.source_url.as_deref().map(plain_address);
                if url.is_none() || url.as_deref() != source.as_deref() {
                    continue;
                }
            }
            found.push(Copy {
                connector_id,
                url,
                path: host_file.path,
            });
        }
    }
    Ok(found)
}

/// The host of a library file: the default host of its release, or the
/// host of the feed XML (ADR 0180 item 17).
#[must_use]
pub fn host_of(feed: &FeedRow) -> Option<ConnectorId> {
    feed.files_connector_id.or(feed.connector_id)
}

/// The start of the placeholder address of a library file on a file host
/// with no public address (ADR 0122 item 12).
pub const PLACEHOLDER_ADDRESS_PREFIX: &str = "pending:";

/// The placeholder address of a file at `path` on its file host (ADR 0122
/// item 12). The text is the prefix `pending:` and the path.
#[must_use]
pub fn placeholder_address(path: &str) -> String {
    format!("{PLACEHOLDER_ADDRESS_PREFIX}{path}")
}

/// True when `url` is a placeholder address (ADR 0122 item 12). A
/// placeholder is no web address, and no OP3 prefix goes on it (ADR 0122
/// item 13).
#[must_use]
pub fn is_placeholder_address(url: &str) -> bool {
    url.starts_with(PLACEHOLDER_ADDRESS_PREFIX)
}

/// The path, the address and the host where Studio plans to put a
/// library file (ADR 0036 item 9, ADR 0035 items 13 and 16).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct PlannedPath {
    /// The host.
    pub connector_id: ConnectorId,
    /// The planned path on the host.
    pub path: String,
    /// The public address of the planned path. A host with no public
    /// address gives the placeholder address of the path (ADR 0122 item 12).
    pub url: Option<String>,
    /// True when a file with the same SHA-256 as `file` is already at the
    /// path.
    pub on_host: bool,
}

/// True when the host has a file at `path` with this size and this
/// SHA-256 (ADR 0036 item 9).
fn file_matches(
    collection: &Collection,
    hosts: &Hosts,
    connector_id: ConnectorId,
    path: &str,
    size: u64,
    sha256: &str,
    stored_only: bool,
) -> Result<bool, InventoryError> {
    let Some(existing) = collection.host_file(connector_id, path)? else {
        return Ok(false);
    };
    if existing.size != size {
        return Ok(false);
    }
    let found_sha256 = match existing.sha256 {
        Some(found) => Some(found),
        None if stored_only => None,
        None => host_sha(collection, hosts, connector_id, path)?,
    };
    Ok(found_sha256.as_deref() == Some(sha256))
}

/// Give a path the hash name: the first 8 hexadecimal characters of a
/// SHA-256, before the extension (ADR 0035 item 16).
#[must_use]
pub fn hash_name(path: &str, sha256: &str) -> String {
    let short = &sha256[..sha256.len().min(8)];
    let (parent, file) = path.rsplit_once('/').map_or(("", path), |(p, f)| (p, f));
    let (stem, suffix) = file.rsplit_once('.').map_or_else(
        || (file, format!(".{short}")),
        |(stem, extension)| (stem, format!(".{short}.{extension}")),
    );
    let suffix = &suffix[..suffix.floor_char_boundary(255)];
    let stem = &stem[..stem.floor_char_boundary(255 - suffix.len())];
    let named = format!("{stem}{suffix}");
    if parent.is_empty() {
        named
    } else {
        format!("{parent}/{named}")
    }
}

/// The path, the host and the address where Studio plans to put a
/// library file (ADR 0036 item 9, ADR 0035 items 13 and 16).
///
/// Existing files keep their folders (ADR 0339 item 24). A replacement
/// uses the folder of the replaced file. A new file uses the folder
/// that holds most files of the release. A release with no host file
/// uses [`crate::host_layout::release_path`]. A different file at the planned path gives a
/// hash name (ADR 0287 item 32).
///
/// A host with no public address gives the placeholder address of the path
/// as the planned address (ADR 0122 item 12).
///
/// # Errors
///
/// Gives [`InventoryErrorKind::NoHost`] when the feed gives no host,
/// [`InventoryErrorKind::UnknownHost`] when the set has no
/// connector for that host, or an [`InventoryError`] when a read fails or
/// the collection database fails.
pub fn planned_path(
    collection: &Collection,
    hosts: &Hosts,
    feed: &FeedRow,
    file: &LibraryFile,
) -> Result<PlannedPath, InventoryError> {
    let connector_id = host_of(feed).ok_or_else(|| {
        InventoryError::new(
            InventoryErrorKind::NoHost,
            "the library file and its feed give no host",
        )
    })?;
    planned_path_on(collection, hosts, feed, file, connector_id)
}

/// Plan the path and address of a library file on `connector_id`.
///
/// This function lets a file operation select a target host without changing
/// the release's default files host (ADR 0036 item 9).
///
/// # Errors
///
/// Gives [`InventoryErrorKind::UnknownHost`] when the set has no connector
/// for `connector_id`, or an [`InventoryError`] when a read fails or the
/// collection database fails.
pub fn planned_path_on(
    collection: &Collection,
    hosts: &Hosts,
    feed: &FeedRow,
    file: &LibraryFile,
    connector_id: ConnectorId,
) -> Result<PlannedPath, InventoryError> {
    let mut placement = ReleasePlanner::new(collection, hosts, feed)?;
    placement.plan_on(file, connector_id)
}

/// The folder facts and planned paths of one release.
pub struct ReleasePlanner<'a> {
    stored_only: bool,
    collection: &'a Collection,
    hosts: &'a Hosts,
    feed: &'a FeedRow,
    addresses: HashSet<String>,
    files: Vec<LibraryFile>,
    placements: HashMap<ConnectorId, ReleasePlacement>,
    plans: HashMap<(ConnectorId, crate::collection::LibraryFileId), PlannedPath>,
    pending_paths: HashMap<(ConnectorId, crate::collection::LibraryFileId), String>,
    kept_paths: HashMap<(ConnectorId, crate::collection::LibraryFileId), String>,
    deleted_sources: HashSet<(ConnectorId, crate::collection::LibraryFileId)>,
    layout_folders: HashMap<ConnectorId, String>,
    placeholder_host: Option<ConnectorId>,
    associations: HashMap<crate::collection::LibraryFileId, Vec<(ConnectorId, String)>>,
}

#[derive(Debug)]
struct ReleasePlacement {
    paths: HashMap<String, crate::collection::HostFile>,
    addresses: HashMap<String, String>,
    majority_folder: Option<String>,
    source_paths: HashMap<crate::collection::LibraryFileId, String>,
}

impl fmt::Debug for ReleasePlanner<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReleasePlanner")
            .field("feed", &self.feed.id)
            .field("placements", &self.placements)
            .field("plans", &self.plans)
            .finish_non_exhaustive()
    }
}

impl<'a> ReleasePlanner<'a> {
    /// Read the library records and file addresses from the XML before the edits.
    ///
    /// # Errors
    ///
    /// Gives an [`InventoryError`] for a collection error or invalid XML.
    pub fn new(
        collection: &'a Collection,
        hosts: &'a Hosts,
        feed: &'a FeedRow,
    ) -> Result<Self, InventoryError> {
        let files = collection.library_files(feed.id)?;
        let addresses = if files.iter().any(|file| file.sha256.is_some()) {
            release_addresses(collection, feed)?
        } else {
            HashSet::new()
        };
        let mut planner = Self {
            stored_only: false,
            placeholder_host: host_of(&collection.feed(feed.id)?),
            associations: HashMap::new(),
            collection,
            hosts,
            feed,
            addresses,
            files,
            placements: HashMap::new(),
            layout_folders: HashMap::new(),
            plans: HashMap::new(),
            deleted_sources: collection.library_file_source_deletions(feed.id)?,
            kept_paths: collection
                .library_file_paths(feed.id)?
                .into_iter()
                .map(|row| ((row.connector_id, row.library_file_id), row.path))
                .collect(),
            pending_paths: collection
                .draft_operations(feed.id)?
                .into_iter()
                .filter(|operation| {
                    matches!(
                        operation.kind,
                        crate::collection::DraftOperationKind::Copy
                            | crate::collection::DraftOperationKind::Confirm
                    )
                })
                .filter_map(|operation| {
                    operation
                        .library_file_id
                        .map(|id| ((operation.connector_id, id), operation.path))
                })
                .collect(),
        };
        for ((host, id), path) in planner.kept_paths.iter().chain(&planner.pending_paths) {
            planner
                .associations
                .entry(*id)
                .or_default()
                .push((*host, path.clone()));
        }
        Ok(planner)
    }

    /// Use stored host facts when a workspace lock prevents host reads.
    pub(crate) fn stored_only(&mut self, stored_only: bool) {
        self.stored_only = stored_only;
    }

    /// Determine if a placeholder identifies this file on this host
    #[must_use]
    pub fn placeholder_on(
        &self,
        file: crate::collection::LibraryFileId,
        host: ConnectorId,
        address: &str,
    ) -> bool {
        self.placeholder_host == Some(host)
            && self.associations.get(&file).map_or_else(
                || !self.deleted_sources.contains(&(host, file)),
                |paths| {
                    paths.iter().any(|(target, path)| {
                        *target == host
                            && address.strip_prefix(PLACEHOLDER_ADDRESS_PREFIX)
                                == Some(path.as_str())
                    })
                },
            )
    }

    /// Plan one file on the default file host of its release.
    ///
    /// # Errors
    ///
    /// Gives an [`InventoryError`] when the host or collection fails.
    pub fn plan(&mut self, file: &LibraryFile) -> Result<PlannedPath, InventoryError> {
        let connector_id = host_of(self.feed).ok_or_else(|| {
            InventoryError::new(InventoryErrorKind::NoHost, "the release has no file host")
        })?;
        self.plan_on(file, connector_id)
    }

    /// Plan one file with the folder facts of its target host.
    ///
    /// # Errors
    ///
    /// Gives an [`InventoryError`] when the host or collection fails.
    pub fn plan_on(
        &mut self,
        file: &LibraryFile,
        connector_id: ConnectorId,
    ) -> Result<PlannedPath, InventoryError> {
        self.plan_with_replacement(file, connector_id, None)
    }

    /// Plan an imported file with the address that it replaces.
    ///
    /// # Errors
    ///
    /// Gives an [`InventoryError`] when the host or collection fails.
    pub(crate) fn plan_import(
        &mut self,
        file: &LibraryFile,
        replaces: Option<&str>,
    ) -> Result<PlannedPath, InventoryError> {
        let connector_id = host_of(self.feed).ok_or_else(|| {
            InventoryError::new(InventoryErrorKind::NoHost, "the release has no file host")
        })?;
        self.plan_with_replacement(file, connector_id, replaces)
    }

    fn plan_with_replacement(
        &mut self,
        file: &LibraryFile,
        connector_id: ConnectorId,
        replaces: Option<&str>,
    ) -> Result<PlannedPath, InventoryError> {
        if let Some(plan) = self.plans.get(&(connector_id, file.id)) {
            return Ok(plan.clone());
        }
        if let Some(replacement) = self
            .collection
            .audio_replacements(self.feed.id)?
            .into_iter()
            .find(|replacement| {
                replacement.file == file.id && replacement.connector == connector_id
            })
        {
            return Ok(PlannedPath {
                connector_id,
                path: replacement.path.clone(),
                url: Some(replacement.address),
                on_host: self
                    .collection
                    .host_file(connector_id, &replacement.path)?
                    .is_some_and(|host| host.sha256 == file.sha256),
            });
        }
        if let Some(path) = self.pending_paths.get(&(connector_id, file.id)) {
            let planned = plan_file(
                self.collection,
                self.hosts,
                file,
                connector_id,
                path.clone(),
                None,
                self.stored_only,
            )?;
            self.plans.insert((connector_id, file.id), planned.clone());
            return Ok(planned);
        }
        let kept_path = self.kept_paths.get(&(connector_id, file.id));
        if !self.layout_folders.contains_key(&connector_id) {
            let folder =
                crate::host_layout::release_path(self.collection, connector_id, self.feed, "")?;
            self.layout_folders.insert(connector_id, folder);
        }
        let folder = &self.layout_folders[&connector_id];
        let layout_path = if folder.is_empty() {
            file.path.clone()
        } else {
            format!("{folder}/{}", file.path)
        };
        let clean_path = if file.sha256.is_none() {
            match kept_path {
                Some(path) => path.clone(),
                None => layout_path.clone(),
            }
        } else {
            if !self.placements.contains_key(&connector_id) {
                let placement = ReleasePlacement::new(self, connector_id)?;
                self.placements.insert(connector_id, placement);
            }
            kept_path.cloned().unwrap_or_else(|| {
                self.placements[&connector_id].file_path(&layout_path, file, replaces)
            })
        };
        let planned = plan_file(
            self.collection,
            self.hosts,
            file,
            connector_id,
            clean_path,
            self.placements.get(&connector_id),
            self.stored_only,
        )?;
        self.plans.insert((connector_id, file.id), planned.clone());
        Ok(planned)
    }
}

fn plan_file(
    collection: &Collection,
    hosts: &Hosts,
    file: &LibraryFile,
    connector_id: ConnectorId,
    clean_path: String,
    placement: Option<&ReleasePlacement>,
    stored_only: bool,
) -> Result<PlannedPath, InventoryError> {
    // A remote file has no SHA-256. Studio reads no host file for it, and
    // it plans the clean path (ADR 0204 item 1).
    let Some(sha256) = file.sha256.as_deref() else {
        let url = planned_address(hosts.get(connector_id)?, &clean_path, None);
        return Ok(PlannedPath {
            connector_id,
            path: clean_path,
            url: Some(url),
            on_host: false,
        });
    };

    let clean_path = if collection.host_path_reserved(connector_id, &clean_path, file.id, sha256)? {
        hash_name(&clean_path, sha256)
    } else {
        clean_path
    };
    let clean_matches = file_matches(
        collection,
        hosts,
        connector_id,
        &clean_path,
        file.size,
        sha256,
        stored_only,
    )?;
    let (path, on_host) = if clean_matches {
        (clean_path, true)
    } else if placement.is_some_and(|facts| {
        facts
            .paths
            .get(&clean_path)
            .is_some_and(|existing| !stored_only || existing.sha256.is_some())
    }) {
        // A different file is at the clean path. Studio names this file
        // from its own hash instead (ADR 0035 item 16).
        let hash_path = hash_name(&clean_path, sha256);
        let on_host = file_matches(
            collection,
            hosts,
            connector_id,
            &hash_path,
            file.size,
            sha256,
            stored_only,
        )?;
        (hash_path, on_host)
    } else {
        (clean_path, false)
    };

    let url = planned_address(hosts.get(connector_id)?, &path, Some(sha256));
    Ok(PlannedPath {
        connector_id,
        path,
        url: Some(url),
        on_host,
    })
}

impl ReleasePlacement {
    fn new(
        planner: &ReleasePlanner<'_>,
        connector_id: ConnectorId,
    ) -> Result<Self, InventoryError> {
        let connector = planner.hosts.get(connector_id)?;
        let collection = planner.collection;
        let files = &planner.files;
        let owns_placeholders = planner.placeholder_host == Some(connector_id);
        let associations = &planner.associations;
        let permits_placeholder =
            |id, address: &str| planner.placeholder_on(id, connector_id, address);
        // Each file identifies its own host paths. Equal path text does not identify equal files.
        let mut placeholders = HashMap::<String, bool>::new();
        for file in files {
            let candidates = file.source_url.iter().cloned().chain(
                associations
                    .get(&file.id)
                    .into_iter()
                    .flatten()
                    .map(|(_, path)| placeholder_address(path)),
            );
            for address in candidates.filter(|address| is_placeholder_address(address)) {
                *placeholders.entry(address.clone()).or_default() |=
                    permits_placeholder(file.id, &address);
            }
        }
        let mut addresses = HashMap::new();
        let mut paths = HashMap::new();
        for host_file in collection.host_files(connector_id)? {
            if let Some(url) = connector.public_url(&host_file.path) {
                addresses.insert(url, host_file.path.clone());
            }
            let placeholder = placeholder_address(&host_file.path);
            if owns_placeholders && placeholders.get(&placeholder).copied().unwrap_or(true) {
                addresses.insert(placeholder, host_file.path.clone());
            }
            paths.insert(host_file.path.clone(), host_file);
        }
        let source_paths = files
            .iter()
            .filter(|file| !planner.deleted_sources.contains(&(connector_id, file.id)))
            .filter_map(|file| {
                let address = plain_address(file.source_url.as_deref()?);
                if is_placeholder_address(&address) && !permits_placeholder(file.id, &address) {
                    return None;
                }
                addresses
                    .get(address.as_ref())
                    .map(|path| (file.id, path.clone()))
            })
            .collect::<HashMap<_, _>>();
        let mut seen = HashSet::new();
        let mut folders = std::collections::BTreeMap::<&str, usize>::new();
        for address in planner.addresses.iter().map(String::as_str) {
            let address = plain_address(address);
            if let Some(path) = addresses.get(address.as_ref())
                && seen.insert(path)
            {
                *folders.entry(parent_folder(path)).or_default() += 1;
            }
        }
        for source_path in source_paths.values() {
            if let Some((path, _)) = paths.get_key_value(source_path)
                && seen.insert(path)
            {
                *folders.entry(parent_folder(path)).or_default() += 1;
            }
        }
        for ((host, _), kept_path) in planner.kept_paths.iter().chain(&planner.pending_paths) {
            if *host == connector_id
                && let Some((path, _)) = paths.get_key_value(kept_path)
                && seen.insert(path)
            {
                *folders.entry(parent_folder(path)).or_default() += 1;
            }
        }
        // Equal counts use the first folder in the path sequence.
        let majority_folder = folders
            .into_iter()
            .max_by(|(left, a), (right, b)| a.cmp(b).then_with(|| right.cmp(left)))
            .map(|(folder, _)| folder.to_owned());
        Ok(Self {
            paths,
            addresses,
            majority_folder,
            source_paths,
        })
    }

    fn file_path(&self, layout_path: &str, file: &LibraryFile, replaces: Option<&str>) -> String {
        let path_at = |address: &str| self.addresses.get(plain_address(address).as_ref());
        if let Some(path) = self.source_paths.get(&file.id) {
            return path.clone();
        }
        let folder = replaces
            .and_then(path_at)
            .map(|path| parent_folder(path))
            .or(self.majority_folder.as_deref());
        if let Some(folder) = folder {
            let name = file.path.rsplit('/').next().unwrap_or(&file.path);
            return if folder.is_empty() {
                name.to_owned()
            } else {
                format!("{folder}/{name}")
            };
        }
        layout_path.to_owned()
    }
}

fn parent_folder(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// Read the file addresses of the feed that started the draft.
fn release_addresses(
    collection: &Collection,
    feed: &FeedRow,
) -> Result<HashSet<String>, InventoryError> {
    let xml = match collection.draft(feed.id)? {
        Some(draft) => Some(draft.base_xml),
        None => collection.written_xml(feed.id)?,
    };
    let Some(xml) = xml.filter(|xml| !xml.is_empty()) else {
        return Ok(HashSet::new());
    };
    let document = crate::xml::Document::parse_bytes(&xml)
        .map_err(|error| InventoryError::new(InventoryErrorKind::Collection, error.to_string()))?;
    let model = crate::feed::Feed::read(&document)
        .map_err(|error| InventoryError::new(InventoryErrorKind::Collection, error.to_string()))?;
    Ok(crate::pipeline::feed_addresses(&model)
        .into_iter()
        .map(std::borrow::Cow::into_owned)
        .collect())
}

/// The planned address of `path` on `connector`. A host with no public
/// address gives the placeholder of the path (ADR 0122 item 12).
fn planned_address(connector: &dyn Connector, path: &str, sha256: Option<&str>) -> String {
    connector
        .planned_url(path, sha256)
        .unwrap_or_else(|| placeholder_address(path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connector::{Expected, LocalFolder};

    fn open_connector(dir: &std::path::Path, base_url: &str) -> LocalFolder {
        LocalFolder::new(dir, Some(base_url.to_owned()))
    }

    /// A connector that refuses each read, so a test can show that a scan
    /// reads no file (ADR 0036 item 6).
    struct NoRead(LocalFolder);

    impl Connector for NoRead {
        fn read(&self, path: &str) -> Result<Option<crate::connector::FileRead>, ConnectorError> {
            panic!("the scan read {path}");
        }
        fn write(
            &self,
            path: &str,
            bytes: &[u8],
            expected: &Expected,
        ) -> Result<crate::connector::Version, ConnectorError> {
            self.0.write(path, bytes, expected)
        }
        fn public_url(&self, path: &str) -> Option<String> {
            self.0.public_url(path)
        }
        fn list(&self) -> Result<crate::connector::FileList, ConnectorError> {
            self.0.list()
        }
        fn stat(&self, path: &str) -> Result<Option<crate::connector::ListedFile>, ConnectorError> {
            self.0.stat(path)
        }
        fn delete(&self, path: &str, expected: &Stamp) -> Result<(), ConnectorError> {
            self.0.delete(path, expected)
        }
    }

    struct CountReads(
        LocalFolder,
        std::sync::Arc<std::sync::Mutex<HashMap<String, usize>>>,
    );

    impl Connector for CountReads {
        fn read(&self, path: &str) -> Result<Option<crate::connector::FileRead>, ConnectorError> {
            *self.1.lock().unwrap().entry(path.to_owned()).or_default() += 1;
            self.0.read(path)
        }
        fn write(
            &self,
            path: &str,
            bytes: &[u8],
            expected: &Expected,
        ) -> Result<crate::connector::Version, ConnectorError> {
            self.0.write(path, bytes, expected)
        }
        fn public_url(&self, path: &str) -> Option<String> {
            self.0.public_url(path)
        }
        fn list(&self) -> Result<crate::connector::FileList, ConnectorError> {
            self.0.list()
        }
        fn stat(&self, path: &str) -> Result<Option<crate::connector::ListedFile>, ConnectorError> {
            self.0.stat(path)
        }
        fn delete(&self, path: &str, expected: &Stamp) -> Result<(), ConnectorError> {
            self.0.delete(path, expected)
        }
    }

    /// A connector that gives a SHA-256 and refuses each read.
    struct HostSha(LocalFolder);

    impl Connector for HostSha {
        fn read(&self, path: &str) -> Result<Option<crate::connector::FileRead>, ConnectorError> {
            panic!("host_sha read {path}");
        }
        fn write(
            &self,
            path: &str,
            bytes: &[u8],
            expected: &Expected,
        ) -> Result<crate::connector::Version, ConnectorError> {
            self.0.write(path, bytes, expected)
        }
        fn sha256(&self, _path: &str) -> Result<Option<String>, ConnectorError> {
            Ok(Some("ab".repeat(32)))
        }
        fn public_url(&self, path: &str) -> Option<String> {
            self.0.public_url(path)
        }
        fn list(&self) -> Result<crate::connector::FileList, ConnectorError> {
            self.0.list()
        }
        fn stat(&self, path: &str) -> Result<Option<crate::connector::ListedFile>, ConnectorError> {
            self.0.stat(path)
        }
        fn delete(&self, path: &str, expected: &Stamp) -> Result<(), ConnectorError> {
            self.0.delete(path, expected)
        }
    }

    fn record_import_path(
        collection: &Collection,
        hosts: &Hosts,
        id: crate::collection::LibraryFileId,
        replaces: Option<&str>,
    ) -> Result<(), InventoryError> {
        let file = collection.library_file(id)?;
        let feed = collection.feed(file.feed_id)?;
        let plan = ReleasePlanner::new(collection, hosts, &feed)?.plan_import(&file, replaces)?;
        collection.keep_library_file_path(id, plan.connector_id, &plan.path)?;
        Ok(())
    }

    #[test]
    fn host_sha_uses_the_sha256_of_the_connector_with_no_read() {
        let dir = tempfile::tempdir().unwrap();
        let folder = open_connector(dir.path(), "https://example.com");
        folder.write("a.mp3", b"one", &Expected::Absent).unwrap();
        let collection = Collection::open_in_memory().unwrap();
        let connector_id = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(connector_id, Box::new(HostSha(folder)));
        scan(&collection, &hosts, connector_id).unwrap();

        let sha256 = host_sha(&collection, &hosts, connector_id, "a.mp3").unwrap();
        assert_eq!(sha256, Some("ab".repeat(32)));
        let row = collection
            .host_file(connector_id, "a.mp3")
            .unwrap()
            .unwrap();
        assert_eq!(row.sha256, Some("ab".repeat(32)));
    }

    #[test]
    fn hosts_get_gives_vault_locked_for_a_locked_host_and_unknown_host_for_the_rest() {
        let mut hosts = Hosts::new();
        let locked = ConnectorId(1);
        let unknown = ConnectorId(2);
        hosts.insert_locked(locked);

        let error = hosts.get(locked).err().unwrap();
        assert_eq!(error.kind(), InventoryErrorKind::VaultLocked);

        let error = hosts.get(unknown).err().unwrap();
        assert_eq!(error.kind(), InventoryErrorKind::UnknownHost);

        // A locked host that the caller inserts later is reachable, like
        // an ordinary host.
        let dir = tempfile::tempdir().unwrap();
        hosts.insert(
            locked,
            Box::new(open_connector(dir.path(), "https://example.com")),
        );
        assert!(hosts.get(locked).is_ok());
    }

    #[test]
    fn a_scan_reads_no_file() {
        let dir = tempfile::tempdir().unwrap();
        let folder = open_connector(dir.path(), "https://example.com");
        folder.write("a.mp3", b"one", &Expected::Absent).unwrap();
        let collection = Collection::open_in_memory().unwrap();
        let connector_id = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(connector_id, Box::new(NoRead(folder)));
        let result = scan(&collection, &hosts, connector_id).unwrap();
        assert_eq!(result.new, 1);
        assert_eq!(collection.host_files(connector_id).unwrap()[0].size, 3);
    }

    #[test]
    fn a_scan_records_new_files_then_reports_a_change_and_a_removal() {
        let dir = tempfile::tempdir().unwrap();
        let folder = open_connector(dir.path(), "https://example.com");
        let b_v1 = folder.write("b.mp3", b"two", &Expected::Absent).unwrap();
        folder.write("a.mp3", b"one", &Expected::Absent).unwrap();
        folder.write("c.mp3", b"three", &Expected::Absent).unwrap();

        let collection = Collection::open_in_memory().unwrap();
        let connector_id = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(connector_id, Box::new(folder));

        let result = scan(&collection, &hosts, connector_id).unwrap();
        assert_eq!(
            result,
            ScanResult {
                new: 3,
                changed: 0,
                gone: 0
            }
        );
        assert_eq!(collection.host_files(connector_id).unwrap().len(), 3);

        // Give each row a recorded SHA-256, as a later call to
        // `host_sha` or `copies` would.
        for path in ["a.mp3", "b.mp3", "c.mp3"] {
            host_sha(&collection, &hosts, connector_id, path).unwrap();
        }

        let connector = hosts.get(connector_id).unwrap();
        connector
            .write("b.mp3", b"two, changed", &Expected::Version(b_v1))
            .unwrap();
        let c_stamp = connector.stat("c.mp3").unwrap().unwrap().stamp;
        connector.delete("c.mp3", &c_stamp).unwrap();

        let result = scan(&collection, &hosts, connector_id).unwrap();
        assert_eq!(
            result,
            ScanResult {
                new: 0,
                changed: 1,
                gone: 1
            }
        );
        let files = collection.host_files(connector_id).unwrap();
        assert_eq!(files.len(), 2);
        let a = files.iter().find(|f| f.path == "a.mp3").unwrap();
        let b = files.iter().find(|f| f.path == "b.mp3").unwrap();
        assert!(
            a.sha256.is_some(),
            "a file with no version change keeps its SHA-256"
        );
        assert!(
            b.sha256.is_none(),
            "a file with a version change has no SHA-256"
        );
    }

    #[test]
    fn copies_finds_a_same_size_same_sha_file_on_a_different_host_and_skips_a_decoy() {
        let dir_1 = tempfile::tempdir().unwrap();
        let dir_2 = tempfile::tempdir().unwrap();
        let host_1_folder = open_connector(dir_1.path(), "https://one.example");
        let host_2_folder = open_connector(dir_2.path(), "https://two.example");
        // A decoy on the first host: the same size, different bytes.
        host_1_folder
            .write("decoy.mp3", b"noise!!", &Expected::Absent)
            .unwrap();
        // The real copy, on the second host.
        host_2_folder
            .write("album/01 Song.mp3", b"music!!", &Expected::Absent)
            .unwrap();

        let mut collection = Collection::open_in_memory().unwrap();
        let host_1 = collection
            .add_connector("local", "One", "{}", None)
            .unwrap();
        let host_2 = collection
            .add_connector("local", "Two", "{}", None)
            .unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(host_1, Box::new(host_1_folder));
        hosts.insert(host_2, Box::new(host_2_folder));
        scan(&collection, &hosts, host_1).unwrap();
        scan(&collection, &hosts, host_2).unwrap();

        let feed = collection.add_feed(None, None).unwrap();
        let sha256 = sha256_hex(&[b"music!!"]);
        let library_file_id = collection
            .add_library_file(
                feed,
                "01 Song.mp3",
                7,
                Some(&sha256),
                "audio/mpeg",
                true,
                None,
                None,
            )
            .unwrap();
        let library_file = collection.library_file(library_file_id).unwrap();

        let found = copies(&collection, &hosts, &library_file).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].connector_id, host_2);
        assert_eq!(found[0].path, "album/01 Song.mp3");
        assert_eq!(
            found[0].url.as_deref(),
            Some("https://two.example/album/01%20Song.mp3")
        );
    }

    #[test]
    fn host_of_uses_the_release_files_host_then_the_feed_host() {
        let mut collection = Collection::open_in_memory().unwrap();
        let feed_connector = collection
            .add_connector("local", "Feed", "{}", None)
            .unwrap();
        let files_connector = collection
            .add_connector("local", "Files", "{}", None)
            .unwrap();

        let feed_id = collection
            .add_feed(None, Some((feed_connector, "a.xml")))
            .unwrap();
        // With no release files host, Studio uses the feed host.
        let feed = collection.feed(feed_id).unwrap();
        assert_eq!(host_of(&feed), Some(feed_connector));

        // The release files host takes priority.
        collection
            .set_files_connector(feed_id, Some(files_connector))
            .unwrap();
        let feed = collection.feed(feed_id).unwrap();
        assert_eq!(host_of(&feed), Some(files_connector));
    }

    #[test]
    fn hash_name_limits_the_file_name_to_255_bytes_at_a_character_boundary() {
        let sha = "1234567890abcdef";
        assert_eq!(hash_name("album/song.mp3", sha), "album/song.12345678.mp3");
        let stem = "é".repeat(125);
        let path = format!("album/{stem}.mp3");
        assert_eq!(
            hash_name(&path, sha),
            format!("album/{}.12345678.mp3", "é".repeat(121)),
        );
        assert_eq!(hash_name(&"a".repeat(255), sha).len(), 255);
    }

    #[test]
    fn planned_path_gives_the_clean_path_or_the_hash_name() {
        let dir = tempfile::tempdir().unwrap();
        let folder = open_connector(dir.path(), "https://example.com");
        let mut collection = Collection::open_in_memory().unwrap();
        let connector_id = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        collection
            .set_host_layout_value(
                connector_id,
                &serde_json::to_string(&crate::host_layout::Layout::Found(
                    crate::host_layout::Pattern {
                        media: "album/{release}".to_owned(),
                        feed_inside: false,
                    },
                ))
                .unwrap(),
                true,
            )
            .unwrap();
        let feed_id = collection
            .add_feed(None, Some((connector_id, "album/my-album.xml")))
            .unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(connector_id, Box::new(folder));

        let sha256 = sha256_hex(&[b"music!!"]);
        let library_file_id = collection
            .add_library_file(
                feed_id,
                "01 Song.mp3",
                7,
                Some(&sha256),
                "audio/mpeg",
                true,
                None,
                None,
            )
            .unwrap();
        let file = collection.library_file(library_file_id).unwrap();
        let feed = collection.feed(feed_id).unwrap();

        // An empty host: the clean path, with no file there yet.
        let planned = planned_path(&collection, &hosts, &feed, &file).unwrap();
        assert_eq!(planned.connector_id, connector_id);
        assert_eq!(planned.path, "album/my-album/01 Song.mp3");
        assert!(!planned.on_host);

        hosts
            .get(connector_id)
            .unwrap()
            .write("album/my-album.xml", b"feed", &Expected::Absent)
            .unwrap();
        hosts
            .get(connector_id)
            .unwrap()
            .write("other/01 Song.mp3", b"music!!", &Expected::Absent)
            .unwrap();
        scan(&collection, &hosts, connector_id).unwrap();
        assert_eq!(
            planned_path(&collection, &hosts, &feed, &file)
                .unwrap()
                .path,
            planned.path
        );

        // The same file at the clean path.
        {
            let connector = hosts.get(connector_id).unwrap();
            connector
                .write("album/my-album/01 Song.mp3", b"music!!", &Expected::Absent)
                .unwrap();
        }
        scan(&collection, &hosts, connector_id).unwrap();
        let planned = planned_path(&collection, &hosts, &feed, &file).unwrap();
        assert_eq!(planned.path, "album/my-album/01 Song.mp3");
        assert!(planned.on_host);
        assert_eq!(
            planned.url.as_deref(),
            Some("https://example.com/album/my-album/01%20Song.mp3")
        );

        // A different file at the clean path: Studio uses the hash name.
        {
            let connector = hosts.get(connector_id).unwrap();
            let current = connector
                .read("album/my-album/01 Song.mp3")
                .unwrap()
                .unwrap()
                .version;
            connector
                .write(
                    "album/my-album/01 Song.mp3",
                    b"a different file",
                    &Expected::Version(current),
                )
                .unwrap();
        }
        scan(&collection, &hosts, connector_id).unwrap();
        let planned = planned_path(&collection, &hosts, &feed, &file).unwrap();
        let short = &sha256[..8];
        assert_eq!(planned.path, format!("album/my-album/01 Song.{short}.mp3"));
        assert!(!planned.on_host);
    }

    #[test]
    fn an_existing_release_keeps_its_files_in_the_host_folder() {
        let dir = tempfile::tempdir_in("../../target").unwrap();
        let folder = open_connector(dir.path(), "https://example.com");
        let mut collection = Collection::open_in_memory().unwrap();
        let connector_id = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        let base = "Songs/Albums/Release";
        let feed_path = format!("{base}/release.xml");
        let feed_id = collection
            .add_feed(None, Some((connector_id, &feed_path)))
            .unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(connector_id, Box::new(folder));
        for (name, bytes) in [
            ("release.xml", b"feed"),
            ("Song.mp3", b"song"),
            ("Art.jpg", b"art!"),
        ] {
            let path = format!("{base}/{name}");
            hosts
                .get(connector_id)
                .unwrap()
                .write(&path, bytes, &Expected::Absent)
                .unwrap();
            if name != "release.xml" {
                let source = format!("https://example.com/{path}");
                collection
                    .add_library_file(
                        feed_id,
                        name,
                        4,
                        Some(&sha256_hex(&[bytes])),
                        "audio/mpeg",
                        false,
                        Some(&source),
                        None,
                    )
                    .unwrap();
            }
        }
        scan(&collection, &hosts, connector_id).unwrap();
        let feed = collection.feed(feed_id).unwrap();
        let original = collection
            .library_files(feed_id)
            .unwrap()
            .into_iter()
            .find(|file| file.path == "Song.mp3")
            .unwrap();
        assert_eq!(
            planned_path(&collection, &hosts, &feed, &original)
                .unwrap()
                .path,
            format!("{base}/Song.mp3")
        );

        let sha256 = sha256_hex(&[b"new song"]);
        let name = hash_name("Song.mp3", &sha256);
        let id = collection
            .add_library_file(
                feed_id,
                &name,
                8,
                Some(&sha256),
                "audio/mpeg",
                true,
                None,
                None,
            )
            .unwrap();
        record_import_path(
            &collection,
            &hosts,
            id,
            Some(&format!("https://example.com/{base}/Song.mp3")),
        )
        .unwrap();
        let changed = collection.library_file(id).unwrap();
        let planned = planned_path(&collection, &hosts, &feed, &changed).unwrap();
        assert_eq!(planned.path, format!("{base}/{name}"));
        assert!(!planned.on_host);

        let id = collection
            .add_library_file(
                feed_id,
                "New.mp3",
                8,
                Some(&sha256),
                "audio/mpeg",
                true,
                None,
                None,
            )
            .unwrap();
        let new = collection.library_file(id).unwrap();
        assert_eq!(
            planned_path(&collection, &hosts, &feed, &new).unwrap().path,
            format!("{base}/New.mp3")
        );
    }

    #[test]
    fn an_empty_target_host_uses_release_path() {
        let dir = tempfile::tempdir_in("../../target").unwrap();
        let target_dir = tempfile::tempdir_in("../../target").unwrap();
        let mut collection = Collection::open_in_memory().unwrap();
        let source = collection
            .add_connector("local", "Source", "{}", None)
            .unwrap();
        let target = collection
            .add_connector("local", "Target", "{}", None)
            .unwrap();
        let feed_id = collection
            .add_feed(None, Some((source, "Songs/Release/feed.xml")))
            .unwrap();
        let id = collection
            .add_library_file(
                feed_id,
                "Song.mp3",
                4,
                None,
                "audio/mpeg",
                false,
                Some("https://source.example/Songs/Release/Song.mp3"),
                None,
            )
            .unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(
            source,
            Box::new(open_connector(dir.path(), "https://source.example")),
        );
        hosts
            .get(source)
            .unwrap()
            .write("Songs/Release/Song.mp3", b"song", &Expected::Absent)
            .unwrap();
        scan(&collection, &hosts, source).unwrap();
        hosts.insert(
            target,
            Box::new(open_connector(target_dir.path(), "https://target.example")),
        );
        let feed = collection.feed(feed_id).unwrap();
        let file = collection.library_file(id).unwrap();
        assert_eq!(
            planned_path_on(&collection, &hosts, &feed, &file, target)
                .unwrap()
                .path,
            crate::host_layout::release_path(&collection, target, &feed, &file.path).unwrap()
        );
    }

    #[test]
    fn a_replacement_uses_its_previous_folder_instead_of_the_majority_folder() {
        let dir = tempfile::tempdir_in("../../target").unwrap();
        let folder = open_connector(dir.path(), "https://example.com");
        let mut collection = Collection::open_in_memory().unwrap();
        let connector_id = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        let feed_id = collection
            .add_feed(None, Some((connector_id, "release.xml")))
            .unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(connector_id, Box::new(folder));
        for (name, path, bytes) in [
            ("Song.mp3", "Other/Song.mp3", b"song"),
            ("Art.jpg", "Songs/Art.jpg", b"art!"),
            ("More.mp3", "Songs/More.mp3", b"more"),
            ("Duplicate.mp3", "Z/Duplicate.mp3", b"song"),
        ] {
            hosts
                .get(connector_id)
                .unwrap()
                .write(path, bytes, &Expected::Absent)
                .unwrap();
            let sha256 = sha256_hex(&[bytes]);
            let source = format!("https://example.com/{path}");
            collection
                .add_library_file(
                    feed_id,
                    name,
                    4,
                    Some(&sha256),
                    "audio/mpeg",
                    true,
                    Some(&source),
                    None,
                )
                .unwrap();
        }
        scan(&collection, &hosts, connector_id).unwrap();
        let feed = collection.feed(feed_id).unwrap();
        let sha256 = sha256_hex(&[b"new song"]);
        let name = "Remastered.mp3".to_owned();
        let id = collection
            .add_library_file(
                feed_id,
                &name,
                8,
                Some(&sha256),
                "audio/mpeg",
                true,
                None,
                None,
            )
            .unwrap();
        record_import_path(
            &collection,
            &hosts,
            id,
            Some("https://example.com/Other/Song.mp3"),
        )
        .unwrap();
        let changed = collection.library_file(id).unwrap();
        assert_eq!(
            planned_path(&collection, &hosts, &feed, &changed)
                .unwrap()
                .path,
            format!("Other/{name}")
        );
        let id = collection
            .add_library_file(
                feed_id,
                "New.mp3",
                8,
                Some(&sha256),
                "audio/mpeg",
                true,
                None,
                None,
            )
            .unwrap();
        let new = collection.library_file(id).unwrap();
        assert_eq!(
            planned_path(&collection, &hosts, &feed, &new).unwrap().path,
            "Songs/New.mp3"
        );
    }

    #[test]
    fn media_files_at_the_host_root_keep_new_files_at_the_root() {
        let dir = tempfile::tempdir_in("../../target").unwrap();
        let folder = LocalFolder::new(dir.path(), None);
        let mut collection = Collection::open_in_memory().unwrap();
        let connector_id = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        let feed_id = collection
            .add_feed(None, Some((connector_id, "release.xml")))
            .unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(connector_id, Box::new(folder));
        hosts
            .get(connector_id)
            .unwrap()
            .write("release.xml", b"feed", &Expected::Absent)
            .unwrap();
        hosts
            .get(connector_id)
            .unwrap()
            .write("Old.mp3", b"song", &Expected::Absent)
            .unwrap();
        collection
            .add_library_file(
                feed_id,
                "Old.mp3",
                4,
                None,
                "audio/mpeg",
                false,
                Some("pending:Old.mp3"),
                None,
            )
            .unwrap();
        scan(&collection, &hosts, connector_id).unwrap();
        let id = collection
            .add_library_file(
                feed_id,
                "New.mp3",
                4,
                Some(&sha256_hex(&[b"new!"])),
                "audio/mpeg",
                false,
                None,
                None,
            )
            .unwrap();
        let file = collection.library_file(id).unwrap();
        let feed = collection.feed(feed_id).unwrap();
        let planned = planned_path(&collection, &hosts, &feed, &file).unwrap();
        assert_eq!(planned.path, "New.mp3");
        assert_eq!(planned.url.as_deref(), Some("pending:New.mp3"));
    }

    #[test]
    fn a_replacement_keeps_the_host_folder_without_the_old_library_record() {
        let dir = tempfile::tempdir_in("../../target").unwrap();
        let mut collection = Collection::open_in_memory().unwrap();
        let connector_id = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        let feed_id = collection
            .add_feed(None, Some((connector_id, "release.xml")))
            .unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(
            connector_id,
            Box::new(open_connector(dir.path(), "https://example.com")),
        );
        hosts
            .get(connector_id)
            .unwrap()
            .write("Songs/Release/Song.mp3", b"song", &Expected::Absent)
            .unwrap();
        scan(&collection, &hosts, connector_id).unwrap();
        let xml = br#"<rss version="2.0"><channel><title>Release</title><item><enclosure url="https://example.com/Songs/Release/Song.mp3" length="4" type="audio/mpeg"/></item></channel></rss>"#;
        collection
            .save_draft(
                feed_id,
                &crate::collection::DraftRow {
                    base_version: None,
                    base_xml: xml.to_vec(),
                    draft_xml: xml.to_vec(),
                },
            )
            .unwrap();
        let sha256 = sha256_hex(&[b"new song"]);
        let name = hash_name("Song.mp3", &sha256);
        let id = collection
            .add_library_file(
                feed_id,
                &name,
                8,
                Some(&sha256),
                "audio/mpeg",
                true,
                None,
                None,
            )
            .unwrap();
        record_import_path(
            &collection,
            &hosts,
            id,
            Some("https://example.com/Songs/Release/Song.mp3"),
        )
        .unwrap();
        let feed = collection.feed(feed_id).unwrap();
        let file = collection.library_file(id).unwrap();
        let planned = planned_path(&collection, &hosts, &feed, &file).unwrap();
        assert_eq!(planned.path, format!("Songs/Release/{name}"));
    }
    #[test]
    fn placeholders_do_not_identify_files_on_a_different_host() {
        let dir = tempfile::tempdir_in("../../target").unwrap();
        let mut collection = Collection::open_in_memory().unwrap();
        let source = collection
            .add_connector("local", "Source", "{}", None)
            .unwrap();
        let target = collection
            .add_connector("local", "Target", "{}", None)
            .unwrap();
        let feed_id = collection
            .add_feed(None, Some((source, "release.xml")))
            .unwrap();
        let folder = open_connector(dir.path(), "https://target.example");
        folder
            .write("Old/Song.mp3", b"old!", &Expected::Absent)
            .unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(target, Box::new(NoRead(folder)));
        let source_dir = tempfile::tempdir_in("../../target").unwrap();
        hosts.insert(source, Box::new(LocalFolder::new(source_dir.path(), None)));
        scan(&collection, &hosts, target).unwrap();
        let xml = br#"<rss version="2.0"><channel><item><enclosure url="pending:Old/Song.mp3" length="4" type="audio/mpeg"/></item></channel></rss>"#;
        collection
            .save_draft(
                feed_id,
                &crate::collection::DraftRow {
                    base_version: None,
                    base_xml: xml.to_vec(),
                    draft_xml: xml.to_vec(),
                },
            )
            .unwrap();
        let id = collection
            .add_library_file(
                feed_id,
                "New.mp3",
                4,
                Some(&sha256_hex(&[b"new!"])),
                "audio/mpeg",
                true,
                Some("pending:Old/Song.mp3"),
                None,
            )
            .unwrap();
        record_import_path(&collection, &hosts, id, Some("pending:Old/Song.mp3")).unwrap();
        let file = collection.library_file(id).unwrap();
        let row = collection.feed(feed_id).unwrap();
        let expected = release_path("release.xml", "New.mp3");
        assert_eq!(
            planned_path_on(&collection, &hosts, &row, &file, target)
                .unwrap()
                .path,
            expected
        );
        let moved = FeedRow {
            files_connector_id: Some(target),
            ..row.clone()
        };
        assert_eq!(
            planned_path_on(&collection, &hosts, &moved, &file, target)
                .unwrap()
                .path,
            expected
        );
        record_import_path(
            &collection,
            &hosts,
            id,
            Some("https://target.example/Old/Song.mp3"),
        )
        .unwrap();
        let file = collection.library_file(id).unwrap();
        assert_eq!(
            planned_path_on(&collection, &hosts, &row, &file, target)
                .unwrap()
                .path,
            expected
        );
    }

    fn moved_placeholder_release(
        association: &str,
    ) -> (
        tempfile::TempDir,
        Collection,
        Hosts,
        crate::collection::FeedId,
    ) {
        let dir = tempfile::tempdir_in("../../target").unwrap();
        let mut collection = Collection::open_in_memory().unwrap();
        let source = collection
            .add_connector("local", "Source", "{}", None)
            .unwrap();
        let target = collection
            .add_connector("local", "Target", "{}", None)
            .unwrap();
        let feed_id = collection
            .add_feed(None, Some((source, "release.xml")))
            .unwrap();
        let folder = open_connector(dir.path(), "https://target.example");
        folder
            .write("Old/Song.mp3", b"unrelated", &Expected::Absent)
            .unwrap();
        if association == "kept_target" {
            folder
                .write("release/Song.mp3", b"song", &Expected::Absent)
                .unwrap();
        }
        let mut hosts = Hosts::new();
        hosts.insert(target, Box::new(NoRead(folder)));
        scan(&collection, &hosts, target).unwrap();
        let xml = br#"<rss version="2.0"><channel><item><enclosure url="pending:Old/Song.mp3" length="4" type="audio/mpeg"/></item></channel></rss>"#;
        collection
            .save_draft(
                feed_id,
                &crate::collection::DraftRow {
                    base_version: None,
                    base_xml: xml.to_vec(),
                    draft_xml: xml.to_vec(),
                },
            )
            .unwrap();
        let old = collection
            .add_library_file(
                feed_id,
                "Song.mp3",
                4,
                Some(&sha256_hex(&[b"song"])),
                "audio/mpeg",
                true,
                Some("pending:Old/Song.mp3"),
                None,
            )
            .unwrap();
        match association {
            "kept_source" => collection
                .keep_library_file_path(old, source, "Old/Song.mp3")
                .unwrap(),
            "kept_target" => collection
                .keep_library_file_path(old, target, "release/Song.mp3")
                .unwrap(),
            _ => {
                let (host, path) = if association == "pending_source" {
                    (source, "Old/Song.mp3")
                } else {
                    (target, "release/Song.mp3")
                };
                collection
                    .add_draft_operation(
                        feed_id,
                        crate::collection::DraftOperationKind::Copy,
                        Some(old),
                        host,
                        path,
                    )
                    .unwrap();
            }
        }
        collection
            .set_files_connector(feed_id, Some(target))
            .unwrap();
        (dir, collection, hosts, feed_id)
    }

    #[test]
    fn a_stored_host_change_does_not_count_an_old_placeholder_on_the_target() {
        for association in [
            "kept_source",
            "pending_source",
            "pending_target",
            "kept_target",
        ] {
            let (_dir, collection, hosts, feed_id) = moved_placeholder_release(association);
            let new = collection
                .add_library_file(
                    feed_id,
                    "New.mp3",
                    3,
                    Some(&sha256_hex(&[b"new"])),
                    "audio/mpeg",
                    true,
                    None,
                    None,
                )
                .unwrap();
            record_import_path(&collection, &hosts, new, None).unwrap();
            let row = collection.feed(feed_id).unwrap();
            let file = collection.library_file(new).unwrap();
            assert_eq!(
                planned_path(&collection, &hosts, &row, &file).unwrap().path,
                "release/New.mp3",
                "{association}"
            );
            let replacement = collection
                .add_library_file(
                    feed_id,
                    "Replacement.mp3",
                    3,
                    Some(&sha256_hex(&[b"new"])),
                    "audio/mpeg",
                    true,
                    None,
                    None,
                )
                .unwrap();
            record_import_path(
                &collection,
                &hosts,
                replacement,
                Some("pending:Old/Song.mp3"),
            )
            .unwrap();
            let file = collection.library_file(replacement).unwrap();
            assert_eq!(
                planned_path(&collection, &hosts, &row, &file).unwrap().path,
                "release/Replacement.mp3",
                "{association}"
            );
        }
    }

    #[test]
    fn another_files_association_does_not_block_a_valid_placeholder() {
        for pending in [false, true] {
            let dir = tempfile::tempdir_in("../../target").unwrap();
            let mut collection = Collection::open_in_memory().unwrap();
            let source = collection
                .add_connector("local", "Source", "{}", None)
                .unwrap();
            let target = collection
                .add_connector("local", "Target", "{}", None)
                .unwrap();
            let feed_id = collection
                .add_feed(None, Some((target, "release.xml")))
                .unwrap();
            let folder = open_connector(dir.path(), "https://target.example");
            for path in ["Old/Song.mp3", "Main/Art.jpg", "Main/Other.jpg"] {
                folder.write(path, b"file", &Expected::Absent).unwrap();
            }
            let mut hosts = Hosts::new();
            hosts.insert(target, Box::new(NoRead(folder)));
            scan(&collection, &hosts, target).unwrap();
            let mut song = None;
            for (name, address) in [
                ("Song.mp3", "pending:Old/Song.mp3"),
                ("Art.jpg", "https://target.example/Main/Art.jpg"),
                ("Other.jpg", "https://target.example/Main/Other.jpg"),
                ("Different.mp3", "pending:Elsewhere/Different.mp3"),
            ] {
                let id = collection
                    .add_library_file(
                        feed_id,
                        name,
                        4,
                        None,
                        "audio/mpeg",
                        false,
                        Some(address),
                        None,
                    )
                    .unwrap();
                if name == "Song.mp3" {
                    song = Some(id);
                }
                if name == "Different.mp3" {
                    if pending {
                        collection
                            .add_draft_operation(
                                feed_id,
                                crate::collection::DraftOperationKind::Copy,
                                Some(id),
                                source,
                                "Old/Song.mp3",
                            )
                            .unwrap();
                    } else {
                        collection
                            .keep_library_file_path(id, source, "Old/Song.mp3")
                            .unwrap();
                    }
                }
            }
            let new = collection
                .add_library_file(
                    feed_id,
                    "New.mp3",
                    3,
                    Some(&sha256_hex(&[b"new"])),
                    "audio/mpeg",
                    true,
                    None,
                    None,
                )
                .unwrap();
            record_import_path(&collection, &hosts, new, Some("pending:Old/Song.mp3")).unwrap();
            let row = collection.feed(feed_id).unwrap();
            let file = collection.library_file(new).unwrap();
            assert_eq!(
                planned_path(&collection, &hosts, &row, &file).unwrap().path,
                "Old/New.mp3"
            );
            let song = song.unwrap();
            collection
                .set_library_file_local(song, 3, &sha256_hex(&[b"new"]), None)
                .unwrap();
            let file = collection.library_file(song).unwrap();
            let plan = planned_path(&collection, &hosts, &row, &file).unwrap();
            assert!(plan.path.starts_with("Old/Song."));
        }
    }

    #[test]
    fn a_remote_plan_reads_no_host_file_and_keeps_release_path() {
        let dir = tempfile::tempdir_in("../../target").unwrap();
        let mut collection = Collection::open_in_memory().unwrap();
        let host = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        let feed_id = collection
            .add_feed(None, Some((host, "release.xml")))
            .unwrap();
        let folder = open_connector(dir.path(), "https://example.com");
        folder
            .write("Other/Song.mp3", b"song", &Expected::Absent)
            .unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(host, Box::new(NoRead(folder)));
        scan(&collection, &hosts, host).unwrap();
        collection
            .add_library_file(
                feed_id,
                "Song.mp3",
                4,
                Some(&sha256_hex(&[b"song"])),
                "audio/mpeg",
                true,
                Some("https://example.com/Other/Song.mp3"),
                None,
            )
            .unwrap();
        let id = collection
            .add_library_file(
                feed_id,
                "Remote.mp3",
                4,
                None,
                "audio/mpeg",
                false,
                Some("https://example.com/Other/Song.mp3"),
                None,
            )
            .unwrap();
        let row = collection.feed(feed_id).unwrap();
        let file = collection.library_file(id).unwrap();
        let planned = planned_path(&collection, &hosts, &row, &file).unwrap();
        assert_eq!(planned.path, release_path("release.xml", "Remote.mp3"));
        assert!(!planned.on_host);
        let mut placement = ReleasePlanner::new(&collection, &hosts, &row).unwrap();
        assert_eq!(placement.plan(&file).unwrap(), planned);
    }

    #[test]
    fn a_pending_copy_keeps_its_path_after_the_download_supplies_a_hash() {
        let dir = tempfile::tempdir_in("../../target").unwrap();
        let mut collection = Collection::open_in_memory().unwrap();
        let source = collection
            .add_connector("local", "Source", "{}", None)
            .unwrap();
        let target = collection
            .add_connector("local", "Target", "{}", None)
            .unwrap();
        let feed_id = collection
            .add_feed(None, Some((source, "release.xml")))
            .unwrap();
        let folder = open_connector(dir.path(), "https://target.example");
        folder
            .write("Existing/Art.jpg", b"art", &Expected::Absent)
            .unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(target, Box::new(NoRead(folder)));
        scan(&collection, &hosts, target).unwrap();
        collection
            .add_library_file(
                feed_id,
                "Art.jpg",
                3,
                None,
                "image/jpeg",
                false,
                Some("https://target.example/Existing/Art.jpg"),
                None,
            )
            .unwrap();
        let id = collection
            .add_library_file(
                feed_id,
                "Song.mp3",
                4,
                None,
                "audio/mpeg",
                false,
                Some("https://source.example/Song.mp3"),
                None,
            )
            .unwrap();
        let row = collection.feed(feed_id).unwrap();
        let file = collection.library_file(id).unwrap();
        let before = planned_path_on(&collection, &hosts, &row, &file, target).unwrap();
        assert_eq!(before.path, "release/Song.mp3");
        collection
            .add_draft_operation(
                feed_id,
                crate::collection::DraftOperationKind::Copy,
                Some(id),
                target,
                &before.path,
            )
            .unwrap();
        collection
            .set_library_file_local(id, 4, &sha256_hex(&[b"song"]), None)
            .unwrap();
        let file = collection.library_file(id).unwrap();
        let after = planned_path_on(&collection, &hosts, &row, &file, target).unwrap();
        assert_eq!(after.path, before.path);
        assert_eq!(after.url, before.url);
        assert!(!after.on_host);
    }

    #[test]
    fn a_release_plan_reads_only_its_15_files_on_a_host_with_1000_files() {
        let dir = tempfile::tempdir_in("../../target").unwrap();
        let mut collection = Collection::open_in_memory().unwrap();
        let host = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        let feed_id = collection
            .add_feed(None, Some((host, "release.xml")))
            .unwrap();
        let folder = open_connector(dir.path(), "https://example.com");
        for n in 0..1000 {
            let path = if n < 15 {
                format!("Release/{n}.mp3")
            } else {
                format!("Other/{n}.mp3")
            };
            folder.write(&path, b"song", &Expected::Absent).unwrap();
            if n < 15 {
                collection
                    .add_library_file(
                        feed_id,
                        &format!("{n}.mp3"),
                        4,
                        Some(&sha256_hex(&[b"song"])),
                        "audio/mpeg",
                        true,
                        Some(&format!("https://example.com/{path}")),
                        None,
                    )
                    .unwrap();
            }
        }
        let reads = std::sync::Arc::new(std::sync::Mutex::new(HashMap::new()));
        let mut hosts = Hosts::new();
        hosts.insert(host, Box::new(CountReads(folder, reads.clone())));
        scan(&collection, &hosts, host).unwrap();
        assert_eq!(collection.host_files(host).unwrap().len(), 1000);
        let row = collection.feed(feed_id).unwrap();
        let files = collection.library_files(feed_id).unwrap();
        let mut placement = ReleasePlanner::new(&collection, &hosts, &row).unwrap();
        for _ in 0..2 {
            for file in &files {
                let plan = placement.plan(file).unwrap();
                assert_eq!(plan.path, format!("Release/{}", file.path));
                assert!(plan.on_host);
            }
        }
        let reads = reads.lock().unwrap();
        assert_eq!(reads.len(), 15);
        assert!(
            reads
                .iter()
                .all(|(path, count)| path.starts_with("Release/") && *count == 1)
        );
    }
}
