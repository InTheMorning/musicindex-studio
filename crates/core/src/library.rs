//! The library folder on the user's machine (ADR 0035, ADR 0036).
//!
//! Studio keeps a release folder for each feed in the library: the feed
//! XML and each file of the release. The collection keeps the records of
//! each file (`collection::LibraryFile`). This module keeps the bytes.

use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use crate::collection::{Collection, CollectionError, FeedId};
use crate::digest::sha256_hex;
use crate::temporary_file::{TemporaryFile, write_file};

/// The library folder of the user (ADR 0035 item 1, ADR 0036 item 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Library {
    root: PathBuf,
}

impl Library {
    /// Open the library folder. Studio makes the folder when it is
    /// absent, then writes and removes a test file. This finds a folder
    /// with no write permission now, and not at the first write.
    ///
    /// # Errors
    ///
    /// Gives an `io::Error` that names the path when Studio cannot make
    /// or write in the folder.
    pub fn open(root: impl Into<PathBuf>) -> io::Result<Self> {
        let root = root.into();
        fs::create_dir_all(&root).map_err(|e| named(&root, &e))?;
        TemporaryFile::in_folder(&root)
            .and_then(|mut file| {
                file.write_all(b"studio")?;
                file.discard()
            })
            .map_err(|e| named(&root, &e))?;
        Ok(Self { root })
    }

    /// The root folder of the library.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// List library folders up to three levels below the library root.
    ///
    /// # Errors
    ///
    /// Gives an I/O error when Studio cannot read a folder.
    pub fn folders(&self) -> io::Result<Vec<String>> {
        fn visit(
            root: &Path,
            folder: &Path,
            depth: usize,
            out: &mut Vec<String>,
        ) -> io::Result<()> {
            if depth > 3 {
                return Ok(());
            }
            let mut entries = fs::read_dir(folder)
                .map_err(|error| named(folder, &error))?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| named(folder, &error))?;
            entries.sort_by_key(std::fs::DirEntry::file_name);
            for entry in entries {
                if !entry
                    .file_type()
                    .map_err(|error| named(&entry.path(), &error))?
                    .is_dir()
                {
                    continue;
                }
                let path = entry.path();
                let relative = path
                    .strip_prefix(root)
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
                out.push(relative.to_string_lossy().replace('\\', "/"));
                visit(root, &path, depth + 1, out)?;
            }
            Ok(())
        }

        let mut folders = Vec::new();
        visit(&self.root, &self.root, 1, &mut folders)?;
        folders.sort();
        Ok(folders)
    }

    /// List direct child folders below one library path.
    ///
    /// # Errors
    ///
    /// Gives an I/O error when Studio cannot read the folder.
    pub fn folders_under(&self, parent: &str) -> io::Result<Vec<String>> {
        if !parent.is_empty() && !Self::is_folder_path(parent) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid library folder",
            ));
        }
        let root = self
            .root
            .canonicalize()
            .map_err(|error| named(&self.root, &error))?;
        let folder = root.join(parent);
        let canonical = folder
            .canonicalize()
            .map_err(|error| named(&folder, &error))?;
        if !canonical.starts_with(&root) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "folder is outside the library",
            ));
        }
        let mut names = fs::read_dir(&folder)
            .map_err(|error| named(&folder, &error))?
            .filter_map(Result::ok)
            .filter_map(|entry| {
                entry
                    .file_type()
                    .ok()
                    .filter(std::fs::FileType::is_dir)
                    .map(|_| entry.file_name())
            })
            .map(|name| name.to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        // musicindex ADR 0053 R-LIST-12 item 1.
        names.sort_by_cached_key(|name| (crate::people::name_order_key(name), name.clone()));
        Ok(names)
    }

    /// Create one folder below the library root.
    ///
    /// # Errors
    ///
    /// Gives an I/O error when the path is invalid or Studio cannot make it.
    pub fn create_folder(&self, parent: &str, name: &str) -> io::Result<String> {
        if (!parent.is_empty() && !Self::is_folder_path(parent))
            || name.is_empty()
            || name == "."
            || name == ".."
            || name.contains(['/', '\\'])
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid library folder",
            ));
        }
        let relative = if parent.is_empty() {
            name.to_owned()
        } else {
            format!("{parent}/{name}")
        };
        if !Self::is_folder_path(&relative) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid library folder",
            ));
        }
        let root = self
            .root
            .canonicalize()
            .map_err(|error| named(&self.root, &error))?;
        let parent_path = root.join(parent);
        let canonical_parent = parent_path
            .canonicalize()
            .map_err(|error| named(&parent_path, &error))?;
        if !canonical_parent.starts_with(&root) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "folder is outside the library",
            ));
        }
        let path = canonical_parent.join(name);
        fs::create_dir(&path).map_err(|error| named(&path, &error))?;
        Ok(relative)
    }

    /// The path of a file in a release folder.
    #[must_use]
    pub fn path(&self, folder: &str, name: &str) -> PathBuf {
        self.root.join(folder).join(name)
    }

    /// Check whether a relative release folder path stays below the library root.
    #[must_use]
    pub fn is_folder_path(path: &str) -> bool {
        !path.is_empty()
            && !path.contains(['\\', ':'])
            && Path::new(path)
                .components()
                .all(|part| matches!(part, std::path::Component::Normal(_)))
    }

    /// Move one release folder to another relative path in this library.
    ///
    /// # Errors
    ///
    /// Gives an I/O error when either path is invalid or the move fails.
    pub fn move_folder(&self, from: &str, to: &str) -> io::Result<()> {
        check_folder_path(from)?;
        check_folder_path(to)?;
        let source = self.root.join(from);
        let destination = self.root.join(to);
        if source == destination {
            return Ok(());
        }
        if destination.starts_with(&source) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "destination is inside source folder",
            ));
        }
        if destination.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("{} already exists", destination.display()),
            ));
        }
        let parent = destination.parent().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "destination has no parent")
        })?;
        if let Err(error) = fs::create_dir_all(parent) {
            remove_empty_parents(parent, &self.root);
            return Err(named(parent, &error));
        }
        let root = self
            .root
            .canonicalize()
            .map_err(|error| named(&self.root, &error))?;
        let source_real = match source.canonicalize() {
            Ok(path) => path,
            Err(error) => {
                remove_empty_parents(parent, &self.root);
                return Err(named(&source, &error));
            }
        };
        let parent_real = match parent.canonicalize() {
            Ok(path) => path,
            Err(error) => {
                remove_empty_parents(parent, &self.root);
                return Err(named(parent, &error));
            }
        };
        if !source_real.starts_with(&root) || !parent_real.starts_with(&root) {
            remove_empty_parents(parent, &self.root);
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "source and destination must stay inside the library folder",
            ));
        }
        fs::rename(&source, &destination).map_err(|error| {
            remove_empty_parents(parent, &self.root);
            named(&source, &error)
        })
    }

    /// Move or copy `source` into `<root>/<folder>/<name>`. Gives the
    /// size and the SHA-256 of the file (ADR 0036 item 4).
    ///
    /// # Errors
    ///
    /// Gives an `io::Error` when `name` is not a plain file name, or
    /// Studio cannot make the release folder or read or write the file.
    pub fn put_file(&self, folder: &str, name: &str, source: &Path) -> io::Result<(u64, String)> {
        check_folder_path(folder)?;
        check_plain(name)?;
        let dir = self.root.join(folder);
        fs::create_dir_all(&dir).map_err(|e| named(&dir, &e))?;
        let full = dir.join(name);
        let bytes = fs::read(source).map_err(|e| named(source, &e))?;
        let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        let sha256 = sha256_hex(&[&bytes]);
        write_file(&full, &bytes).map_err(|e| named(&full, &e))?;
        // The source file does not stay at its old place after the move. A
        // source that the computer cannot remove stays there with no harm.
        // The copy in the library is already in place.
        let _ = fs::remove_file(source);
        Ok((size, sha256))
    }

    /// Write the feed XML of a release, through a temporary file and a
    /// rename, so a reader never sees a half-written file (ADR 0036 item
    /// 3).
    ///
    /// # Errors
    ///
    /// Gives an `io::Error` when Studio cannot make the release folder, or
    /// the write or the rename fails.
    pub fn write_feed_xml(&self, folder: &str, file_name: &str, bytes: &[u8]) -> io::Result<()> {
        check_folder_path(folder)?;
        check_plain(file_name)?;
        let dir = self.root.join(folder);
        fs::create_dir_all(&dir).map_err(|e| named(&dir, &e))?;
        let full = dir.join(file_name);
        write_file(&full, bytes).map_err(|e| named(&full, &e))
    }

    /// Read the feed XML of a release folder. This is the reverse of
    /// [`Library::write_feed_xml`] (ADR 0067 item 5).
    ///
    /// # Errors
    ///
    /// Gives an `io::Error` when `folder` or `file_name` is not a plain
    /// name, or Studio cannot read the file.
    pub fn read_feed_xml(&self, folder: &str, file_name: &str) -> io::Result<Vec<u8>> {
        check_folder_path(folder)?;
        check_plain(file_name)?;
        let full = self.root.join(folder).join(file_name);
        fs::read(&full).map_err(|e| named(&full, &e))
    }

    /// Remove a file of a release folder. A file that does not exist is
    /// not an error.
    ///
    /// # Errors
    ///
    /// Gives an `io::Error` when `name` is not a plain file name, or
    /// Studio cannot remove the file for another reason.
    pub fn remove_file(&self, folder: &str, name: &str) -> io::Result<()> {
        check_folder_path(folder)?;
        check_plain(name)?;
        let full = self.root.join(folder).join(name);
        match fs::remove_file(&full) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(named(&full, &e)),
        }
    }
}

/// The stamp of a file: its size and its modification time in
/// nanoseconds, as `{size}-{mtime_ns}`. The local folder connector, the
/// import, the download and the folder scan all use this one function, so
/// that a stamp from one equals a stamp from another (ADR 0204 item 13).
#[must_use]
pub fn stamp_of(meta: &fs::Metadata) -> String {
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    format!("{}-{modified}", meta.len())
}

/// The stamp of the file at `path`. Gives `None` when the file has no
/// metadata.
#[must_use]
pub fn file_stamp(path: &Path) -> Option<String> {
    fs::metadata(path).ok().map(|meta| stamp_of(&meta))
}

/// Gives an error when `name` is not a plain file name or folder name, so
/// that no path goes out of the library.
fn check_plain(name: &str) -> io::Result<()> {
    if is_plain_name(name) {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{name:?} is not a plain file name"),
        ))
    }
}

fn check_folder_path(path: &str) -> io::Result<()> {
    if Library::is_folder_path(path) {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{path:?} is not a library folder path"),
        ))
    }
}

/// True when `name` is a plain file name: no path separator, and not `.`
/// or `..` (ADR 0036 item 4).
pub(crate) fn is_plain_name(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\\']) && name != "." && name != ".."
}

/// Wrap an I/O error so its message names the path that failed.
fn named(path: &Path, error: &io::Error) -> io::Error {
    io::Error::new(error.kind(), format!("{}: {error}", path.display()))
}

fn remove_empty_parents(mut path: &Path, root: &Path) {
    while path != root && path.starts_with(root) {
        if fs::remove_dir(path).is_err() {
            break;
        }
        let Some(parent) = path.parent() else {
            break;
        };
        path = parent;
    }
}

/// Give a release folder the name of its feed file with no extension.
/// When that name is in use, add ` 2`, ` 3` and so on (ADR 0035 item 4,
/// ADR 0036 item 2).
#[must_use]
pub fn release_folder_name(feed_path: &str, taken: &dyn Fn(&str) -> bool) -> String {
    let file = feed_path.rsplit_once('/').map_or(feed_path, |(_, f)| f);
    let base = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    if !taken(base) {
        return base.to_owned();
    }
    let mut n = 2;
    loop {
        let candidate = format!("{base} {n}");
        if !taken(&candidate) {
            return candidate;
        }
        n += 1;
    }
}

/// Give a release its default relative folder path (ADR 0167 items 1 to 3).
#[must_use]
pub fn default_release_folder(
    title: Option<&str>,
    artist: Option<&str>,
    label: Option<&str>,
    taken: &dyn Fn(&str) -> bool,
) -> String {
    let mut parts = Vec::new();
    if let Some(artist) = artist {
        if let Some(label) = label {
            parts.push(folder_part(label));
        }
        parts.push(folder_part(artist));
    } else {
        parts.push("Other".to_owned());
    }
    parts.push(folder_part(title.unwrap_or_default()));
    let base = parts.join("/");
    if !taken(&base) {
        return base;
    }
    let (parent, name) = base.rsplit_once('/').unwrap_or(("", base.as_str()));
    for number in 2_u64.. {
        let name = format!("{name} {number}");
        let candidate = if parent.is_empty() {
            name
        } else {
            format!("{parent}/{name}")
        };
        if !taken(&candidate) {
            return candidate;
        }
    }
    base
}

fn folder_part(value: &str) -> String {
    let safe: String = value
        .chars()
        .filter(|character| {
            !character.is_control()
                && !matches!(
                    character,
                    '/' | '\\' | '<' | '>' | ':' | '"' | '|' | '?' | '*'
                )
        })
        .collect();
    let safe = safe.trim();
    if safe.is_empty() || matches!(safe, "." | "..") {
        "Untitled".into()
    } else {
        safe.into()
    }
}

/// The error of [`give_published_folder`].
#[derive(Debug)]
pub enum FolderError {
    /// The collection database failed.
    Collection(CollectionError),
    /// Studio could not make the release folder or write the feed XML.
    Io(io::Error),
    /// The feed has no address and no path to name its folder from.
    NoAddress,
    /// The feed has no library folder.
    NoFolder,
}

impl std::fmt::Display for FolderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Collection(error) => error.fmt(f),
            Self::Io(error) => error.fmt(f),
            Self::NoAddress => f.write_str("the feed has no address to name its folder from"),
            Self::NoFolder => f.write_str("the feed has no library folder"),
        }
    }
}

impl std::error::Error for FolderError {}

impl From<CollectionError> for FolderError {
    fn from(error: CollectionError) -> Self {
        Self::Collection(error)
    }
}

impl From<io::Error> for FolderError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// A library folder that no feed uses
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct UnusedFolder {
    /// The path relative to the library root.
    pub path: String,
    /// The total size of its files, in bytes.
    pub size: u64,
}

/// The recorded files and addresses of one removed feed
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct RemovedFolder {
    pub(crate) folder: String,
    files: Vec<(String, Vec<String>)>,
}

impl RemovedFolder {
    pub(crate) fn from_snapshot(snapshot: &serde_json::Value) -> Result<Self, CollectionError> {
        snapshot.get("removed_folder").map_or_else(
            || Ok(Self::default()),
            |removed| {
                serde_json::from_value(removed.clone())
                    .map_err(|error| CollectionError::invalid(error.to_string()))
            },
        )
    }

    pub(crate) fn capture(collection: &Collection, id: FeedId) -> Result<Self, CollectionError> {
        let row = collection.feed(id)?;
        let mut result = Self {
            folder: row.folder.clone().unwrap_or_default(),
            files: Vec::new(),
        };
        let paths = collection.library_file_paths(id)?;
        let mut hosts = Vec::new();
        for connector in collection.connectors()? {
            // A public address needs no host secret and no HTTP request.
            let mut public_row = connector.clone();
            if matches!(connector.kind.as_str(), "nsite" | "blossom") {
                let mut config: serde_json::Value = serde_json::from_str(&connector.config)
                    .map_err(|error| CollectionError::invalid(error.to_string()))?;
                config["signing"] = serde_json::json!("signer");
                public_row.config = config.to_string();
                public_row.secret_ref = None;
            }
            let environment = crate::connector::HostEnv {
                blobs: collection.kept_blobs(connector.id)?,
                ..Default::default()
            };
            let host = crate::connector::from_row_in(&public_row, &environment)
                .ok()
                .or_else(|| {
                    let config: serde_json::Value = serde_json::from_str(&connector.config).ok()?;
                    let base = config["base_url"].as_str()?;
                    Some(Box::new(crate::connector::LocalFolder::new(
                        PathBuf::new(),
                        Some(base.to_owned()),
                    ))
                        as Box<dyn crate::connector::Connector>)
                });
            let bases = if connector.kind == "blossom" {
                let config: serde_json::Value = serde_json::from_str(&connector.config)
                    .map_err(|error| CollectionError::invalid(error.to_string()))?;
                config["servers"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(serde_json::Value::as_str)
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            hosts.push((
                connector.id,
                host,
                collection.manual_host_files(connector.id)?,
                collection.host_files(connector.id)?,
                bases,
            ));
        }
        for file in collection.library_files(id)? {
            let mut addresses = file.source_url.into_iter().collect::<Vec<_>>();
            for (connector_id, host, manual_files, copies, bases) in &hosts {
                for manual in manual_files {
                    if manual.library_file_id == file.id {
                        addresses.push(manual.address.clone());
                    }
                }
                if let Some(host) = host {
                    if crate::inventory::host_of(&row) == Some(*connector_id) {
                        let planned = crate::host_layout::release_path(
                            collection,
                            *connector_id,
                            &row,
                            &file.path,
                        )?;
                        addresses.extend(public_file_addresses(host.as_ref(), bases, &planned));
                        addresses.push(crate::inventory::placeholder_address(&planned));
                    }
                    for path in paths.iter().filter(|path| {
                        path.library_file_id == file.id && path.connector_id == *connector_id
                    }) {
                        addresses.extend(public_file_addresses(host.as_ref(), bases, &path.path));
                    }
                    for copy in copies {
                        if file.sha256.is_some() && file.sha256 == copy.sha256 {
                            addresses.extend(public_file_addresses(
                                host.as_ref(),
                                bases,
                                &copy.path,
                            ));
                        }
                    }
                }
            }
            addresses.sort();
            addresses.dedup();
            result
                .files
                .push((format!("{}/{}", result.folder, file.path), addresses));
        }
        if let Some(name) = feed_file_name(&row) {
            result
                .files
                .push((format!("{}/{name}", result.folder), Vec::new()));
        }
        Ok(result)
    }
}

fn public_file_addresses(
    host: &dyn crate::connector::Connector,
    bases: &[String],
    path: &str,
) -> Vec<String> {
    let Some(url) = host.public_url(path) else {
        return Vec::new();
    };
    let name = url.rsplit('/').next().unwrap_or(&url);
    let mut addresses = bases
        .iter()
        .map(|base| format!("{}/{name}", base.trim_end_matches('/')))
        .collect::<Vec<_>>();
    addresses.push(url);
    addresses
}

fn feed_file_name(row: &crate::collection::FeedRow) -> Option<&str> {
    row.public_url
        .as_deref()
        .or(row.path.as_deref())
        .map(|source| source.rsplit('/').next().unwrap_or(source))
}

fn snapshot_feed_value<'a>(snapshot: &'a serde_json::Value, column: &str) -> Option<&'a str> {
    let columns = snapshot["feeds"]["columns"].as_array()?;
    let index = columns
        .iter()
        .position(|name| name.as_str() == Some(column))?;
    snapshot["feeds"]["rows"][0][index].as_str()
}

// Decode percent escapes without an XML parse. Invalid escapes stay as bytes.
fn plain_reference(bytes: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && let (Some(high), Some(low)) = (bytes.get(index + 1), bytes.get(index + 2))
            && let (Some(high), Some(low)) = (
                char::from(*high).to_digit(16),
                char::from(*low).to_digit(16),
            )
            && let Ok(byte) = u8::try_from(high * 16 + low)
        {
            result.push(byte);
            index += 3;
        } else {
            result.push(bytes[index]);
            index += 1;
        }
    }
    result
}

#[derive(Default)]
struct LibraryUses {
    folders: Vec<PathBuf>,
    paths: std::collections::HashSet<PathBuf>,
    texts: Vec<Vec<u8>>,
    undo_folder: Option<PathBuf>,
}

impl LibraryUses {
    fn add_text(&mut self, bytes: &[u8]) {
        self.texts.push(bytes.to_vec());
        let plain = plain_reference(bytes);
        if plain != bytes {
            self.texts.push(plain);
        }
    }

    fn add_snapshot(&mut self, value: &serde_json::Value) {
        match value {
            serde_json::Value::String(text) => self.add_text(text.as_bytes()),
            serde_json::Value::Array(values) => {
                // SQLite blobs in an undo snapshot are arrays of bytes.
                let bytes: Option<Vec<u8>> = values
                    .iter()
                    .map(|value| value.as_u64().and_then(|byte| u8::try_from(byte).ok()))
                    .collect();
                if let Some(bytes) = bytes {
                    self.add_text(&bytes);
                } else {
                    for value in values {
                        self.add_snapshot(value);
                    }
                }
            }
            serde_json::Value::Object(values) => {
                for value in values.values() {
                    self.add_snapshot(value);
                }
            }
            _ => {}
        }
    }

    fn read(collection: &Collection, library: &Library) -> Result<Self, FolderError> {
        let mut used = Self::default();
        for row in collection.feeds()? {
            if let Some(folder) = &row.folder {
                used.folders.push(PathBuf::from(folder));
                for file in collection.library_files(row.id)? {
                    used.paths.insert(Path::new(folder).join(file.path));
                }
                if let Some(name) = feed_file_name(&row) {
                    used.paths.insert(Path::new(folder).join(name));
                    match library.read_feed_xml(folder, name) {
                        Ok(bytes) => used.add_text(&bytes),
                        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                        Err(error) => return Err(error.into()),
                    }
                }
            }
            if let Some(draft) = collection.draft(row.id)? {
                used.add_text(&draft.base_xml);
                used.add_text(&draft.draft_xml);
            }
            if let Some(bytes) = collection.written_xml(row.id)? {
                used.add_text(&bytes);
            }
        }
        if let Some(snapshot) = crate::people::delete_undo_snapshot(collection)? {
            used.undo_folder = snapshot_feed_value(&snapshot, "folder")
                .filter(|folder| !folder.is_empty())
                .map(PathBuf::from);
            if let Some(folder) = used.undo_folder.as_ref().and_then(|folder| folder.to_str())
                && let Some(source) = snapshot_feed_value(&snapshot, "public_url")
                    .or_else(|| snapshot_feed_value(&snapshot, "path"))
            {
                let name = source.rsplit('/').next().unwrap_or(source);
                match library.read_feed_xml(folder, name) {
                    Ok(bytes) => used.add_text(&bytes),
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                    Err(error) => return Err(error.into()),
                }
            }
            used.add_snapshot(&snapshot);
        }
        Ok(used)
    }

    fn references(&self, text: &[u8]) -> bool {
        !text.is_empty()
            && self
                .texts
                .iter()
                .any(|bytes| bytes.windows(text.len()).any(|part| part == text))
    }

    fn uses_file(&self, path: &Path, addresses: &[String]) -> bool {
        self.paths.contains(path)
            || self
                .undo_folder
                .as_ref()
                .is_some_and(|folder| path.starts_with(folder))
            || path.file_name().is_none_or(|name| {
                let bytes = name.as_encoded_bytes();
                self.references(bytes) || self.references(&plain_reference(bytes))
            })
            || addresses.iter().any(|address| {
                self.references(address.as_bytes())
                    || self.references(&plain_reference(address.as_bytes()))
            })
    }

    fn keeps_folder(&self, folder: &Path) -> bool {
        self.folders
            .iter()
            .chain(self.undo_folder.iter())
            .any(|used| used.starts_with(folder))
    }
}

/// Tell if the library folder overlaps the folder of a local file host.
pub(crate) fn overlaps_local_host(collection: &Collection) -> Result<bool, FolderError> {
    match collection.library_root()? {
        Some(root) => local_host_overlap(collection, &Library { root }),
        None => Ok(false),
    }
}

fn local_host_overlap(collection: &Collection, library: &Library) -> Result<bool, FolderError> {
    let root = library.root.canonicalize()?;
    for host in collection
        .connectors()?
        .into_iter()
        .filter(|host| host.kind == "local")
    {
        let config: serde_json::Value = serde_json::from_str(&host.config)
            .map_err(|error| CollectionError::invalid(error.to_string()))?;
        let path = config["root"]
            .as_str()
            .ok_or_else(|| CollectionError::invalid("The local file host has no folder."))?;
        let host_root = Path::new(path).canonicalize()?;
        if host_root.starts_with(&root) || root.starts_with(&host_root) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn checked_library_path(library: &Library, relative: &str) -> io::Result<PathBuf> {
    check_folder_path(relative)?;
    let mut current = library.root.canonicalize()?;
    for part in Path::new(relative).components() {
        current.push(part);
        if fs::symlink_metadata(&current)?.file_type().is_symlink() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "The library path contains a symbolic link.",
            ));
        }
    }
    Ok(current)
}

fn library_tree(library: &Library, folder: &str) -> io::Result<Vec<(PathBuf, u64)>> {
    fn visit(root: &Path, folder: &Path, files: &mut Vec<(PathBuf, u64)>) -> io::Result<()> {
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            let metadata = entry.file_type()?;
            if metadata.is_dir() {
                visit(root, &entry.path(), files)?;
            } else {
                files.push((
                    entry
                        .path()
                        .strip_prefix(root)
                        .map_err(io::Error::other)?
                        .to_path_buf(),
                    if metadata.is_symlink() {
                        0
                    } else {
                        entry.metadata()?.len()
                    },
                ));
            }
        }
        Ok(())
    }
    let root = library.root.canonicalize()?;
    let current = checked_library_path(library, folder)?;
    let mut files = Vec::new();
    visit(&root, &current, &mut files)?;
    Ok(files)
}

fn remove_library_path(library: &Library, path: &Path) -> io::Result<()> {
    let parent = path
        .parent()
        .and_then(Path::to_str)
        .ok_or_else(|| io::Error::other("Invalid library path."))?;
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| io::Error::other("Invalid library path."))?;
    library.remove_file(parent, name)
}

fn remove_empty_tree(library: &Library, folder: &str, used: &LibraryUses) -> io::Result<()> {
    let path = checked_library_path(library, folder)?;
    for entry in fs::read_dir(&path)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            let child = format!("{folder}/{}", entry.file_name().to_string_lossy());
            remove_empty_tree(library, &child, used)?;
        }
    }
    if used.keeps_folder(Path::new(folder)) {
        return Ok(());
    }
    match fs::remove_dir(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::DirectoryNotEmpty => Ok(()),
        Err(error) => Err(error),
    }
}

/// Remove recorded files that no feed uses after a removal commits
pub(crate) fn finish_removal(
    collection: &Collection,
    removed: &RemovedFolder,
) -> Result<(), FolderError> {
    if removed.folder.is_empty() {
        return Ok(());
    }
    let Some(root) = collection.library_root()? else {
        return Ok(());
    };
    let library = Library {
        root: root.canonicalize()?,
    };
    if local_host_overlap(collection, &library)? {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "The library overlaps a local file host. Studio keeps its files.",
        )
        .into());
    }
    match checked_library_path(&library, &removed.folder) {
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    }
    let used = LibraryUses::read(collection, &library)?;
    for (path, addresses) in &removed.files {
        let path = Path::new(path);
        if !path.starts_with(&removed.folder) || used.uses_file(path, addresses) {
            continue;
        }
        match checked_library_path(&library, &path.to_string_lossy()) {
            Ok(_) => remove_library_path(&library, path)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    remove_empty_tree(&library, &removed.folder, &used)?;
    Ok(())
}

/// List library folders that no feed uses, with their sizes
///
/// # Errors
/// Gives an error when Studio cannot read the collection or the library.
pub fn unused_folders(
    collection: &Collection,
    library: &Library,
) -> Result<Vec<UnusedFolder>, FolderError> {
    let used = LibraryUses::read(collection, library)?;
    let mut result: Vec<UnusedFolder> = Vec::new();
    let mut candidates = library
        .folders()?
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>();
    while let Some(folder) = candidates.pop_first() {
        let path = Path::new(&folder);
        if used
            .folders
            .iter()
            .chain(used.undo_folder.iter())
            .any(|used| path.starts_with(used))
            || result.iter().any(|parent| path.starts_with(&parent.path))
        {
            continue;
        }
        if used.keeps_folder(path) {
            candidates.extend(
                library
                    .folders_under(&folder)?
                    .into_iter()
                    .map(|child| format!("{folder}/{child}")),
            );
            continue;
        }
        let files = library_tree(library, &folder)?;
        if files.iter().any(|(path, _)| used.uses_file(path, &[])) {
            continue;
        }
        let size = files.iter().map(|(_, size)| size).sum();
        result.push(UnusedFolder { path: folder, size });
    }
    Ok(result)
}

/// Remove only folders that no feed uses
///
/// # Errors
/// Gives an error for a folder in use, an invalid path, or a read or deletion that fails.
pub fn delete_unused_folders(
    collection: &Collection,
    library: &Library,
    folders: &[String],
) -> Result<(), FolderError> {
    if local_host_overlap(collection, library)? {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "The library overlaps a local file host. Studio keeps its folders.",
        )
        .into());
    }
    for ancestor in library
        .root
        .ancestors()
        .filter(|path| !path.as_os_str().is_empty())
    {
        if fs::symlink_metadata(ancestor)?.file_type().is_symlink() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "The library path contains a symbolic link.",
            )
            .into());
        }
    }
    for folder in folders {
        checked_library_path(library, folder)?;
    }
    let unused = unused_folders(collection, library)?;
    if folders
        .iter()
        .any(|folder| !unused.iter().any(|row| row.path == *folder))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "A selected folder is in use or is not in the list.",
        )
        .into());
    }
    for folder in folders.iter().collect::<std::collections::BTreeSet<_>>() {
        let path = checked_library_path(library, folder)?;
        if !unused_folders(collection, library)?
            .iter()
            .any(|row| row.path == *folder)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "A selected folder is in use or is not in the list.",
            )
            .into());
        }
        fs::remove_dir_all(path)?;
    }
    Ok(())
}

/// Move a release folder and record its new relative path.
///
/// # Errors
///
/// Gives an error when the feed has no folder, the move fails, or SQLite fails.
pub fn move_release_folder(
    collection: &Collection,
    library: &Library,
    feed_id: FeedId,
    destination: &str,
) -> Result<(), FolderError> {
    let row = collection.feed(feed_id)?;
    let source = row.folder.ok_or(FolderError::NoFolder)?;
    if source == destination {
        return Ok(());
    }
    library.move_folder(&source, destination)?;
    if let Err(error) = collection.set_feed_folder(feed_id, destination) {
        let _ = library.move_folder(destination, &source);
        return Err(FolderError::Collection(error));
    }
    Ok(())
}

/// Give a published feed its release folder, with its feed XML
/// (ADR 0204 item 4, ADR 0035 item 5).
///
/// The function names the folder from the feed address, or from the feed
/// path when the feed has no address, with [`release_folder_name`]. It
/// writes `bytes` as the feed XML, then records the folder in the
/// collection. A failure before the record leaves the feed with no folder.
///
/// # Errors
///
/// Gives a [`FolderError`] when the feed has no address and no path, when
/// Studio cannot write the folder, or when SQLite fails.
pub fn give_published_folder(
    collection: &Collection,
    library: &Library,
    feed_id: FeedId,
    bytes: &[u8],
) -> Result<String, FolderError> {
    let row = collection.feed(feed_id)?;
    let file_name = feed_file_name(&row).ok_or(FolderError::NoAddress)?;
    let feeds = collection.feeds()?;
    let models: Vec<_> = feeds
        .iter()
        .map(|feed| {
            let model = crate::pipeline::draft_model(collection, feed.id)
                .ok()
                .map(|(model, _)| model);
            (feed.clone(), model)
        })
        .collect();
    let incoming = crate::xml::Document::parse_bytes(bytes)
        .ok()
        .and_then(|document| crate::feed::Feed::read(&document).ok());
    let mut models = models;
    if let Some((_, model)) = models.iter_mut().find(|(feed, _)| feed.id == feed_id)
        && incoming.is_some()
    {
        model.clone_from(&incoming);
    }
    let (artist, label) =
        crate::publisher::release_levels(&models, feed_id).unwrap_or((None, None));
    let title = incoming
        .as_ref()
        .and_then(|feed| feed.title.as_deref())
        .or(row.title.as_deref());
    let taken: std::collections::HashSet<String> = feeds
        .iter()
        .filter_map(|feed| feed.folder.clone())
        .collect();
    let root = library.root();
    let folder = default_release_folder(title, artist.as_deref(), label.as_deref(), &|path| {
        taken.contains(path) || root.join(path).exists()
    });
    library.write_feed_xml(&folder, file_name, bytes)?;
    collection.set_feed_folder(feed_id, &folder)?;
    Ok(folder)
}

/// The default library path, `~/musicindex/studio` (ADR 0036 item 1).
///
/// Gives `None` when the system has no home folder for this user.
#[must_use]
pub fn default_root() -> Option<PathBuf> {
    let home = directories::BaseDirs::new()?;
    Some(home.home_dir().join("musicindex").join("studio"))
}

/// The default folder of the pages on a file host, `~/musicindex/pages`:
/// the folder `pages` in the parent folder of [`default_root`] (ADR 0122
/// item 2).
///
/// Gives `None` when the system has no home folder for this user.
#[must_use]
pub fn default_host_root() -> Option<PathBuf> {
    Some(default_root()?.parent()?.join("pages"))
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    fn removal_setup() -> (tempfile::TempDir, Collection, Library, FeedId) {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.studio-dev");
        fs::create_dir_all(&base).unwrap();
        let dir = tempfile::tempdir_in(base).unwrap();
        let library = Library::open(dir.path().join("library")).unwrap();
        let mut collection = Collection::open_in_memory().unwrap();
        collection
            .set_setting("library_root", &serde_json::json!(library.root()))
            .unwrap();
        let feed = collection
            .add_feed(Some("https://music.example/album.xml"), None)
            .unwrap();
        collection.set_feed_folder(feed, "Artist/Album").unwrap();
        library
            .write_feed_xml("Artist/Album", "album.xml", b"<rss><channel/></rss>")
            .unwrap();
        library
            .write_feed_xml("Artist/Album", "song.mp3", b"song")
            .unwrap();
        collection
            .add_library_file(
                feed,
                "song.mp3",
                4,
                None,
                "audio/mpeg",
                true,
                Some("https://music.example/song.mp3"),
                None,
            )
            .unwrap();
        (dir, collection, library, feed)
    }

    #[test]
    fn removal_folder_stays_for_undo_and_goes_when_the_record_ends() {
        let (_dir, collection, library, feed) = removal_setup();
        crate::people::remove_feed(&collection, feed).unwrap();
        assert!(library.root.join("Artist/Album/song.mp3").exists());
        assert_eq!(
            unused_folders(&collection, &library).unwrap(),
            Vec::<UnusedFolder>::new()
        );
        crate::people::undo_delete(&collection).unwrap();
        assert!(library.root.join("Artist/Album/song.mp3").exists());
        assert!(!crate::people::clear_delete_undo(&collection).unwrap());
        crate::people::remove_feed(&collection, feed).unwrap();
        assert!(crate::people::clear_delete_undo(&collection).unwrap());
        assert!(!library.root.join("Artist/Album").exists());
    }

    #[test]
    fn another_feed_or_person_removal_ends_the_previous_folder_undo() {
        for person in [false, true] {
            let (_dir, mut collection, library, feed) = removal_setup();
            crate::people::remove_feed(&collection, feed).unwrap();
            if person {
                let id = crate::people::add_person(
                    &collection,
                    &crate::people::PersonFields {
                        name: "Ann".to_owned(),
                        ..Default::default()
                    },
                )
                .unwrap();
                crate::people::remove_person(&collection, id).unwrap();
            } else {
                let other = collection.add_feed(None, None).unwrap();
                crate::people::remove_feed(&collection, other).unwrap();
            }
            assert!(!library.root.join("Artist/Album").exists());
        }
    }

    #[test]
    fn removal_without_undo_deletes_its_folder_immediately() {
        let (_dir, collection, library, feed) = removal_setup();
        collection.db().execute("INSERT INTO draft_files (feed_id, path, size, media_type, sha256, added_at) VALUES (?1, 'new.mp3', 4, 'audio/mpeg', 'hash', 0)", [feed.0]).unwrap();
        crate::people::remove_feed(&collection, feed).unwrap();
        assert!(crate::people::undo_delete(&collection).is_err());
        assert!(!library.root.join("Artist/Album").exists());
    }

    #[test]
    fn removal_keeps_a_file_used_by_another_draft_or_written_feed() {
        for draft in [false, true] {
            let (_dir, mut collection, library, feed) = removal_setup();
            let other = collection
                .add_feed(Some("https://music.example/other.xml"), None)
                .unwrap();
            collection.set_feed_folder(other, "Other").unwrap();
            let xml = b"<rss><channel><item><enclosure url=\"https://music.example/song.mp3\"/></item></channel></rss>";
            library.write_feed_xml("Other", "other.xml", xml).unwrap();
            if draft {
                collection
                    .save_draft(
                        other,
                        &crate::collection::DraftRow {
                            base_xml: b"<rss><channel/></rss>".to_vec(),
                            draft_xml: xml.to_vec(),
                            base_version: None,
                        },
                    )
                    .unwrap();
                library
                    .write_feed_xml("Other", "other.xml", b"<rss><channel/></rss>")
                    .unwrap();
            }
            crate::people::remove_feed(&collection, feed).unwrap();
            crate::people::clear_delete_undo(&collection).unwrap();
            assert!(library.root.join("Artist/Album/song.mp3").exists());
            assert!(!library.root.join("Artist/Album/album.xml").exists());
            assert_eq!(
                unused_folders(&collection, &library).unwrap(),
                Vec::<UnusedFolder>::new()
            );
            if draft {
                collection.delete_draft(other).unwrap();
            }
            library
                .write_feed_xml("Other", "other.xml", b"<rss><channel/></rss>")
                .unwrap();
            let unused = unused_folders(&collection, &library).unwrap();
            assert_eq!(
                unused,
                vec![UnusedFolder {
                    path: "Artist".to_owned(),
                    size: 4
                }]
            );
        }
    }

    #[test]
    fn unused_folders_list_sizes_and_recheck_all_paths_before_delete() {
        let (_dir, collection, library, _feed) = removal_setup();
        library
            .write_feed_xml("Artist/Old/Deep/More", "a.mp3", b"12345")
            .unwrap();
        library.write_feed_xml("Unused", "b.mp3", b"123").unwrap();
        assert_eq!(
            unused_folders(&collection, &library).unwrap(),
            vec![
                UnusedFolder {
                    path: "Artist/Old".to_owned(),
                    size: 5
                },
                UnusedFolder {
                    path: "Unused".to_owned(),
                    size: 3
                }
            ]
        );
        for invalid in ["Artist", "Artist/Album", "../outside", "/outside"] {
            assert!(
                delete_unused_folders(
                    &collection,
                    &library,
                    &["Unused".to_owned(), invalid.to_owned()]
                )
                .is_err()
            );
            assert!(library.root.join("Unused/b.mp3").exists());
        }
        delete_unused_folders(
            &collection,
            &library,
            &[
                "Artist/Old".to_owned(),
                "Unused".to_owned(),
                "Unused".to_owned(),
            ],
        )
        .unwrap();
        assert!(library.root.join("Artist/Album/song.mp3").exists());
        assert_eq!(
            unused_folders(&collection, &library).unwrap(),
            Vec::<UnusedFolder>::new()
        );
    }

    #[test]
    fn removal_keeps_a_locked_host_copy_that_another_feed_uses() {
        let (_dir, mut collection, library, feed) = removal_setup();
        let connector = collection
            .add_connector(
                "s3",
                "Locked host",
                r#"{"base_url":"https://locked.example"}"#,
                Some("key"),
            )
            .unwrap();
        let file = collection.library_files(feed).unwrap().remove(0);
        collection
            .keep_library_file_path(file.id, connector, "old/song.mp3")
            .unwrap();
        let other = collection.add_feed(None, None).unwrap();
        collection.save_draft(other, &crate::collection::DraftRow {
            base_version: None, base_xml: b"<rss><channel/></rss>".to_vec(),
            draft_xml: b"<rss><channel><item><enclosure url=\"https://locked.example/old/song.mp3\"/></item></channel></rss>".to_vec(),
        }).unwrap();
        crate::people::remove_feed(&collection, feed).unwrap();
        crate::people::clear_delete_undo(&collection).unwrap();
        assert!(library.root.join("Artist/Album/song.mp3").exists());
        assert!(!library.root.join("Artist/Album/album.xml").exists());
    }

    #[test]
    fn removal_keeps_files_used_through_locked_nostr_hosts() {
        let key = "79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";
        let hash = "a".repeat(64);
        for kind in ["nsite", "blossom"] {
            let (_dir, mut collection, library, feed) = removal_setup();
            let config = serde_json::json!({ "public_key": key, "d": "music", "relays": ["wss://relay.example"], "servers": ["https://blossom.example", "https://copy.example"], "gateway": "nsite.example", "signing": "vault" });
            let connector = collection
                .add_connector(kind, "Locked host", &config.to_string(), Some("key"))
                .unwrap();
            let file = collection.library_files(feed).unwrap().remove(0);
            collection
                .keep_library_file_path(file.id, connector, "old/song.mp3")
                .unwrap();
            collection
                .replace_kept_blobs(
                    connector,
                    &[crate::connector::KeptBlob {
                        path: "old/song.mp3".to_owned(),
                        sha256: hash.clone(),
                        size: 4,
                    }],
                )
                .unwrap();
            let address = if kind == "blossom" {
                format!("https://copy.example/{hash}.mp3")
            } else {
                let public_key = crate::nostr_events::parse_public_key(key).unwrap();
                format!(
                    "https://{}music.nsite.example/old/song.mp3",
                    crate::nostr_events::base36_public_key(&public_key)
                )
            };
            let other = collection.add_feed(None, None).unwrap();
            let xml = format!(
                "<rss><channel><item><enclosure url=\"{address}\"/></item></channel></rss>"
            );
            collection
                .save_draft(
                    other,
                    &crate::collection::DraftRow {
                        base_version: None,
                        base_xml: b"<rss><channel/></rss>".to_vec(),
                        draft_xml: xml.into_bytes(),
                    },
                )
                .unwrap();
            crate::people::remove_feed(&collection, feed).unwrap();
            crate::people::clear_delete_undo(&collection).unwrap();
            assert!(library.root.join("Artist/Album/song.mp3").exists());
            assert!(!library.root.join("Artist/Album/album.xml").exists());
        }
    }

    #[test]
    fn replacement_keeps_the_folder_of_the_new_undo_record() {
        let (_dir, mut collection, library, feed) = removal_setup();
        crate::people::remove_feed(&collection, feed).unwrap();
        let other = collection.add_feed(None, None).unwrap();
        collection.set_feed_folder(other, "Artist/Album").unwrap();
        crate::people::remove_feed(&collection, other).unwrap();
        assert!(library.root.join("Artist/Album/song.mp3").exists());
        crate::people::undo_delete(&collection).unwrap();
        assert!(library.root.join("Artist/Album/song.mp3").exists());
    }

    #[test]
    fn clear_of_an_older_undo_record_keeps_its_folder() {
        let (_dir, collection, library, feed) = removal_setup();
        crate::people::remove_feed(&collection, feed).unwrap();
        let text: String = collection
            .db()
            .query_row("SELECT snapshot FROM delete_undo WHERE id = 1", [], |row| {
                row.get(0)
            })
            .unwrap();
        let mut snapshot: serde_json::Value = serde_json::from_str(&text).unwrap();
        snapshot.as_object_mut().unwrap().remove("removed_folder");
        collection
            .db()
            .execute(
                "UPDATE delete_undo SET snapshot = ?1 WHERE id = 1",
                [snapshot.to_string()],
            )
            .unwrap();
        assert_eq!(
            unused_folders(&collection, &library).unwrap(),
            Vec::<UnusedFolder>::new()
        );
        crate::people::clear_delete_undo(&collection).unwrap();
        assert!(library.root.join("Artist/Album/song.mp3").exists());
        assert!(library.root.join("Artist/Album/album.xml").exists());
    }

    #[test]
    fn unused_folders_include_deep_siblings_of_a_feed_folder() {
        let (_dir, collection, library, feed) = removal_setup();
        collection.set_feed_folder(feed, "A/B/C/Used").unwrap();
        library
            .write_feed_xml("A/B/C/Used", "album.xml", b"<rss><channel/></rss>")
            .unwrap();
        library
            .write_feed_xml("A/B/C/Unused/Deep", "old.mp3", b"old")
            .unwrap();
        let folders = unused_folders(&collection, &library).unwrap();
        assert!(folders.contains(&UnusedFolder {
            path: "A/B/C/Unused".to_owned(),
            size: 3
        }));
        assert!(
            !folders
                .iter()
                .any(|folder| Path::new("A/B/C/Used").starts_with(&folder.path))
        );
        delete_unused_folders(&collection, &library, &["A/B/C/Unused".to_owned()]).unwrap();
        assert!(library.root.join("A/B/C/Used/album.xml").exists());
    }

    #[test]
    fn pending_replacement_keeps_shared_files_from_both_removals() {
        let (_dir, mut collection, library, first) = removal_setup();
        crate::people::remove_feed(&collection, first).unwrap();
        let second = collection.add_feed(None, None).unwrap();
        collection.set_feed_folder(second, "Artist/Album").unwrap();
        library
            .write_feed_xml("Artist/Album", "new.mp3", b"new")
            .unwrap();
        collection
            .add_library_file(
                second,
                "new.mp3",
                3,
                None,
                "audio/mpeg",
                true,
                Some("https://music.example/new.mp3"),
                None,
            )
            .unwrap();
        collection.db().execute("INSERT INTO draft_files (feed_id, path, size, media_type, sha256, added_at) VALUES (?1, 'new.mp3', 3, 'audio/mpeg', 'hash', 0)", [second.0]).unwrap();
        let other = collection.add_feed(None, None).unwrap();
        collection.save_draft(other, &crate::collection::DraftRow {
            base_version: None, base_xml: b"<rss><channel/></rss>".to_vec(),
            draft_xml: b"<rss><channel><item><enclosure url=\"https://music.example/song.mp3\"/></item><item><enclosure url=\"https://music.example/new.mp3\"/></item></channel></rss>".to_vec(),
        }).unwrap();
        crate::people::remove_feed(&collection, second).unwrap();
        assert!(crate::people::undo_delete(&collection).is_err());
        assert!(library.root.join("Artist/Album/song.mp3").exists());
        assert!(library.root.join("Artist/Album/new.mp3").exists());
        assert!(!library.root.join("Artist/Album/album.xml").exists());
        assert_eq!(
            unused_folders(&collection, &library).unwrap(),
            Vec::<UnusedFolder>::new()
        );
    }

    #[test]
    fn unused_folder_delete_does_not_follow_symlinks() {
        let (dir, collection, library, _feed) = removal_setup();
        let outside = dir.path().join("outside");
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("keep"), b"keep").unwrap();
        fs::create_dir(library.root.join("Unused")).unwrap();
        std::os::unix::fs::symlink(&outside, library.root.join("Unused/link")).unwrap();
        std::os::unix::fs::symlink(&outside, library.root.join("Linked")).unwrap();
        assert!(delete_unused_folders(&collection, &library, &["Linked".to_owned()]).is_err());
        delete_unused_folders(&collection, &library, &["Unused".to_owned()]).unwrap();
        assert_eq!(fs::read(outside.join("keep")).unwrap(), b"keep");
    }

    #[test]
    fn removal_keeps_nested_feed_files_and_uses_the_public_feed_name() {
        let (_dir, mut collection, library, first) = removal_setup();
        move_release_folder(&collection, &library, first, "Band/Album").unwrap();
        let second = collection
            .add_feed(Some("https://music.example/My%20Album.xml"), None)
            .unwrap();
        collection
            .db()
            .execute(
                "UPDATE feeds SET path = 'My Album.xml' WHERE id = ?1",
                [second.0],
            )
            .unwrap();
        collection
            .set_feed_folder(second, "Band/Album/Second")
            .unwrap();
        library
            .write_feed_xml(
                "Band/Album/Second",
                "My%20Album.xml",
                b"<rss><channel/></rss>",
            )
            .unwrap();
        library
            .write_feed_xml("Band/Album/Second", "second.mp3", b"second")
            .unwrap();
        collection
            .add_library_file(
                second,
                "second.mp3",
                6,
                None,
                "audio/mpeg",
                true,
                None,
                None,
            )
            .unwrap();
        library
            .write_feed_xml("Band/Album/Notes", "keep.txt", b"unknown")
            .unwrap();
        fs::create_dir_all(library.root.join("Band/Album/Empty/Deep")).unwrap();
        crate::people::remove_feed(&collection, first).unwrap();
        crate::people::clear_delete_undo(&collection).unwrap();
        assert!(!library.root.join("Band/Album/song.mp3").exists());
        assert!(!library.root.join("Band/Album/album.xml").exists());
        assert!(!library.root.join("Band/Album/Empty").exists());
        assert!(library.root.join("Band/Album/Notes/keep.txt").exists());
        assert!(
            library
                .root
                .join("Band/Album/Second/My%20Album.xml")
                .exists()
        );
        assert!(library.root.join("Band/Album/Second/second.mp3").exists());
        crate::people::remove_feed(&collection, second).unwrap();
        crate::people::clear_delete_undo(&collection).unwrap();
        assert!(!library.root.join("Band/Album/Second").exists());
        assert!(library.root.join("Band/Album/Notes/keep.txt").exists());
    }

    #[test]
    fn removal_keeps_a_file_with_the_same_library_path_in_another_feed() {
        let (_dir, mut collection, library, first) = removal_setup();
        let second = collection.add_feed(None, None).unwrap();
        collection.set_feed_folder(second, "Artist").unwrap();
        collection
            .add_library_file(
                second,
                "Album/song.mp3",
                4,
                None,
                "audio/mpeg",
                true,
                None,
                None,
            )
            .unwrap();
        crate::people::remove_feed(&collection, first).unwrap();
        crate::people::clear_delete_undo(&collection).unwrap();
        assert!(library.root.join("Artist/Album/song.mp3").exists());
        assert!(library.root.join("Artist/Album").exists());
        assert!(!library.root.join("Artist/Album/album.xml").exists());
    }

    #[test]
    fn raw_file_references_in_each_xml_source_keep_the_files() {
        for source in ["file", "base", "draft", "written"] {
            for (tag, attribute, name) in [
                ("podcast:transcript", "url", "words with spaces.txt"),
                ("podcast:chapters", "url", "chapters.json"),
                ("podcast:person", "img", "portrait.jpg"),
                ("itunes:image", "href", "cover.jpg"),
                ("enclosure", "url", "audio file.mp3"),
            ] {
                let (_dir, mut collection, library, first) = removal_setup();
                library
                    .write_feed_xml("Artist/Album", name, b"file")
                    .unwrap();
                collection
                    .add_library_file(first, name, 4, None, "text/plain", true, None, None)
                    .unwrap();
                let second = collection
                    .add_feed(Some("https://other.example/other.xml"), None)
                    .unwrap();
                collection.set_feed_folder(second, "Other").unwrap();
                // The XML deliberately does not parse. Cleanup searches its bytes.
                let xml = format!(
                    "<broken><{tag} {attribute}=\"https://other.example/{}\"",
                    name.replace(' ', "%20")
                );
                library
                    .write_feed_xml("Other", "other.xml", b"<broken>")
                    .unwrap();
                collection.record_feed_write(second, 1, None).unwrap();
                match source {
                    "file" => {
                        library
                            .write_feed_xml("Other", "other.xml", xml.as_bytes())
                            .unwrap();
                    }
                    "written" => collection
                        .record_written_xml(second, xml.as_bytes())
                        .unwrap(),
                    _ => collection
                        .save_draft(
                            second,
                            &crate::collection::DraftRow {
                                base_version: None,
                                base_xml: if source == "base" {
                                    xml.as_bytes().to_vec()
                                } else {
                                    b"<broken>".to_vec()
                                },
                                draft_xml: if source == "draft" {
                                    xml.as_bytes().to_vec()
                                } else {
                                    b"<broken>".to_vec()
                                },
                            },
                        )
                        .unwrap(),
                }
                crate::people::remove_feed(&collection, first).unwrap();
                crate::people::clear_delete_undo(&collection).unwrap();
                assert!(
                    library.root.join("Artist/Album").join(name).exists(),
                    "{source} {tag}"
                );
                assert!(!library.root.join("Artist/Album/song.mp3").exists());
                assert_eq!(
                    unused_folders(&collection, &library).unwrap(),
                    Vec::<UnusedFolder>::new()
                );
                assert!(
                    delete_unused_folders(&collection, &library, &["Artist".to_owned()]).is_err()
                );
            }
        }
    }

    #[test]
    fn the_new_undo_snapshot_keeps_a_file_from_the_previous_removal() {
        for source in ["base", "draft", "written", "text", "file"] {
            let (_dir, mut collection, library, first) = removal_setup();
            let second = collection
                .add_feed(Some("https://other.example/other.xml"), None)
                .unwrap();
            collection.set_feed_folder(second, "Other").unwrap();
            library
                .write_feed_xml("Other", "other.xml", b"<rss><channel/></rss>")
                .unwrap();
            let xml = b"<broken><podcast:transcript url=\"https://music.example/song.mp3\"";
            collection.record_feed_write(second, 1, None).unwrap();
            match source {
                "file" => {
                    library.write_feed_xml("Other", "other.xml", xml).unwrap();
                }
                "written" => collection.record_written_xml(second, xml).unwrap(),
                "text" => collection
                    .add_library_file(
                        second,
                        "remote.txt",
                        0,
                        None,
                        "text/plain",
                        false,
                        Some("https://music.example/song.mp3"),
                        None,
                    )
                    .map(|_| ())
                    .unwrap(),
                _ => collection
                    .save_draft(
                        second,
                        &crate::collection::DraftRow {
                            base_version: None,
                            base_xml: if source == "base" {
                                xml.to_vec()
                            } else {
                                b"<broken>".to_vec()
                            },
                            draft_xml: if source == "draft" {
                                xml.to_vec()
                            } else {
                                b"<broken>".to_vec()
                            },
                        },
                    )
                    .unwrap(),
            }
            crate::people::remove_feed(&collection, first).unwrap();
            crate::people::remove_feed(&collection, second).unwrap();
            assert!(
                library.root.join("Artist/Album/song.mp3").exists(),
                "{source}"
            );
            assert_eq!(
                unused_folders(&collection, &library).unwrap(),
                Vec::<UnusedFolder>::new()
            );
            crate::people::undo_delete(&collection).unwrap();
            assert!(collection.feed(second).is_ok());
            assert!(library.root.join("Artist/Album/song.mp3").exists());
        }
    }

    #[test]
    fn a_feed_that_does_not_parse_does_not_stop_the_removal_or_cleanup() {
        let (_dir, mut collection, library, first) = removal_setup();
        library
            .write_feed_xml("Artist/Album", "album.xml", b"<broken>")
            .unwrap();
        let second = collection
            .add_feed(Some("https://other.example/other.xml"), None)
            .unwrap();
        collection.set_feed_folder(second, "Other").unwrap();
        library
            .write_feed_xml("Other", "other.xml", b"<also broken>")
            .unwrap();
        crate::people::remove_feed(&collection, first).unwrap();
        crate::people::clear_delete_undo(&collection).unwrap();
        assert!(!library.root.join("Artist/Album").exists());
        assert!(library.root.join("Other/other.xml").exists());
    }

    #[test]
    fn overlapping_local_file_hosts_keep_all_library_files() {
        for position in ["same", "parent", "child", "alias"] {
            let (dir, collection, library, first) = removal_setup();
            let host = match position {
                "same" => library.root.clone(),
                "parent" => dir.path().to_path_buf(),
                "child" => library.root.join("Artist"),
                _ => {
                    let alias = dir.path().join("host-alias");
                    std::os::unix::fs::symlink(library.root(), &alias).unwrap();
                    alias
                }
            };
            collection
                .add_connector(
                    "local",
                    "File host",
                    &serde_json::json!({ "root": host }).to_string(),
                    None,
                )
                .unwrap();
            crate::people::remove_feed(&collection, first).unwrap();
            crate::people::clear_delete_undo(&collection).unwrap();
            assert!(
                library.root.join("Artist/Album/song.mp3").exists(),
                "{position}"
            );
            assert!(library.root.join("Artist/Album/album.xml").exists());
            assert!(delete_unused_folders(&collection, &library, &["Artist".to_owned()]).is_err());
            assert!(library.root.join("Artist/Album/song.mp3").exists());
        }
    }

    #[test]
    fn a_removed_file_host_keeps_its_files_in_the_library() {
        for overlaps in [true, false] {
            let (dir, collection, library, first) = removal_setup();
            let root = if overlaps {
                library.root.join("Artist")
            } else {
                dir.path().join("host")
            };
            fs::create_dir_all(&root).unwrap();
            let config = serde_json::json!({ "root": root }).to_string();
            let host = collection
                .add_connector("local", "File host", &config, None)
                .unwrap();
            crate::people::remove_feed(&collection, first).unwrap();
            crate::people::remove_connector(&collection, host).unwrap();
            assert!(!crate::people::clear_delete_undo(&collection).unwrap());
            assert_eq!(
                library.root.join("Artist/Album/album.xml").exists(),
                overlaps,
                "ADR 0382 item 189. Keep the files of a file host."
            );
        }
    }

    #[test]
    fn cleanup_errors_do_not_fail_committed_removals_or_clear() {
        for operation in ["clear", "feed", "person", "pending"] {
            let (dir, mut collection, library, first) = removal_setup();
            let outside = dir.path().join("outside");
            fs::create_dir(&outside).unwrap();
            library.move_folder("Artist/Album", "Saved").unwrap();
            std::os::unix::fs::symlink(
                library.root.join("Saved"),
                library.root.join("Artist/Album"),
            )
            .unwrap();
            if operation == "pending" {
                collection.db().execute("INSERT INTO draft_files (feed_id, path, size, media_type, sha256, added_at) VALUES (?1, 'new.mp3', 4, 'audio/mpeg', 'hash', 0)", [first.0]).unwrap();
            }
            crate::people::remove_feed(&collection, first).unwrap();
            match operation {
                "clear" => {
                    assert!(crate::people::clear_delete_undo(&collection).unwrap());
                }
                "feed" => {
                    let second = collection.add_feed(None, None).unwrap();
                    crate::people::remove_feed(&collection, second).unwrap();
                }
                "person" => {
                    let person = crate::people::add_person(
                        &collection,
                        &crate::people::PersonFields {
                            name: "Ann".to_owned(),
                            ..Default::default()
                        },
                    )
                    .unwrap();
                    crate::people::remove_person(&collection, person).unwrap();
                }
                _ => {}
            }
            assert!(collection.feed(first).is_err());
            assert!(library.root.join("Saved/song.mp3").exists());
            assert!(outside.exists());
        }
    }

    #[test]
    fn a_file_url_with_the_real_library_path_keeps_the_file_under_an_alias() {
        let (dir, mut collection, library, first) = removal_setup();
        let alias = dir.path().join("library-alias");
        std::os::unix::fs::symlink(library.root(), &alias).unwrap();
        collection
            .set_setting("library_root", &serde_json::json!(alias))
            .unwrap();
        let second = collection.add_feed(None, None).unwrap();
        let address = url::Url::from_file_path(
            library
                .root
                .join("Artist/Album/song.mp3")
                .canonicalize()
                .unwrap(),
        )
        .unwrap();
        collection
            .save_draft(
                second,
                &crate::collection::DraftRow {
                    base_version: None,
                    base_xml: format!("<broken url=\"{address}\"").into_bytes(),
                    draft_xml: b"<broken>".to_vec(),
                },
            )
            .unwrap();
        crate::people::remove_feed(&collection, first).unwrap();
        crate::people::clear_delete_undo(&collection).unwrap();
        assert!(library.root.join("Artist/Album/song.mp3").exists());
        library.write_feed_xml("Unused", "old.txt", b"old").unwrap();
        let aliased_library = Library::open(alias).unwrap();
        assert!(
            delete_unused_folders(&collection, &aliased_library, &["Unused".to_owned()]).is_err()
        );
        assert!(library.root.join("Unused/old.txt").exists());
    }

    #[test]
    fn an_old_unused_folder_stays_when_a_feed_names_its_encoded_file() {
        let (_dir, collection, library, first) = removal_setup();
        library
            .write_feed_xml("Old", "old song.mp3", b"old")
            .unwrap();
        let xml = b"<broken url=\"https://elsewhere.example/old%20song.mp3\"";
        collection.record_feed_write(first, 1, None).unwrap();
        collection.record_written_xml(first, xml).unwrap();
        assert!(
            !unused_folders(&collection, &library)
                .unwrap()
                .iter()
                .any(|folder| folder.path == "Old")
        );
        assert!(delete_unused_folders(&collection, &library, &["Old".to_owned()]).is_err());
        collection.record_written_xml(first, b"<broken>").unwrap();
        delete_unused_folders(&collection, &library, &["Old".to_owned()]).unwrap();
        assert!(!library.root.join("Old").exists());
    }

    #[test]
    fn default_release_folder_uses_artist_label_other_and_unique_names() {
        let unused = |_: &str| false;
        assert_eq!(
            default_release_folder(Some("Album"), Some("Artist"), None, &unused),
            "Artist/Album"
        );
        assert_eq!(
            default_release_folder(Some("Album"), Some("Artist"), Some("Label"), &unused),
            "Label/Artist/Album"
        );
        assert_eq!(
            default_release_folder(Some("Album"), None, Some("Label"), &unused),
            "Other/Album"
        );
        let taken = |path: &str| matches!(path, "Artist/Album" | "Artist/Album 2");
        assert_eq!(
            default_release_folder(Some("Album"), Some("Artist"), None, &taken),
            "Artist/Album 3"
        );
        assert_eq!(
            default_release_folder(Some("/"), Some("Artist/"), None, &unused),
            "Artist/Untitled"
        );
    }

    #[test]
    fn library_folder_move_keeps_files_records_and_feed_xml_name() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("library");
        let library = Library::open(&root).unwrap();
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        let source = dir.path().join("track.mp3");
        fs::write(&source, b"audio").unwrap();
        collection.set_feed_folder(feed, "Artist/Album").unwrap();
        library
            .write_feed_xml("Artist/Album", "feed.custom.xml", b"xml")
            .unwrap();
        let (size, sha) = library
            .put_file("Artist/Album", "track.mp3", &source)
            .unwrap();
        collection
            .add_library_file(
                feed,
                "track.mp3",
                size,
                Some(&sha),
                "audio/mpeg",
                true,
                None,
                None,
            )
            .unwrap();
        let before = collection.feed(feed).unwrap();

        move_release_folder(&collection, &library, feed, "Label/Artist/Album").unwrap();
        let after = collection.feed(feed).unwrap();
        assert_eq!(after.folder.as_deref(), Some("Label/Artist/Album"));
        assert_eq!(after.path, before.path);
        assert_eq!(after.public_url, before.public_url);
        assert_eq!(after.connector_id, before.connector_id);
        assert_eq!(
            fs::read(root.join("Label/Artist/Album/track.mp3")).unwrap(),
            b"audio"
        );
        assert_eq!(
            fs::read(root.join("Label/Artist/Album/feed.custom.xml")).unwrap(),
            b"xml"
        );
        assert_eq!(collection.library_files(feed).unwrap()[0].path, "track.mp3");

        for invalid in ["../outside", root.to_str().unwrap()] {
            assert!(move_release_folder(&collection, &library, feed, invalid).is_err());
            assert_eq!(
                collection.feed(feed).unwrap().folder.as_deref(),
                Some("Label/Artist/Album")
            );
        }
        fs::create_dir_all(root.join("Occupied")).unwrap();
        assert!(move_release_folder(&collection, &library, feed, "Occupied").is_err());
        assert_eq!(
            collection.feed(feed).unwrap().folder.as_deref(),
            Some("Label/Artist/Album")
        );
        assert!(root.join("Label/Artist/Album/track.mp3").exists());
    }

    #[test]
    fn library_folder_browser_lists_children_and_makes_a_folder() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(dir.path().join("library")).unwrap();
        fs::create_dir_all(library.root().join("Artist/Album")).unwrap();
        fs::create_dir_all(library.root().join("Label")).unwrap();

        assert_eq!(library.folders_under("").unwrap(), ["Artist", "Label"]);
        assert_eq!(library.folders_under("Artist").unwrap(), ["Album"]);
        for name in ["Track 10", "Track 2", "zed", "Émile"] {
            fs::create_dir_all(library.root().join("Order").join(name)).unwrap();
        }
        assert_eq!(
            library.folders_under("Order").unwrap(),
            ["Émile", "Track 2", "Track 10", "zed"]
        );
        assert_eq!(
            library.create_folder("Artist", "New Album").unwrap(),
            "Artist/New Album"
        );
        assert!(library.root().join("Artist/New Album").is_dir());
        assert!(library.create_folder("../outside", "bad").is_err());
    }

    #[test]
    fn opening_a_library_does_not_move_an_existing_release_folder() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("library");
        let old = root.join("feed");
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("feed.xml"), b"xml").unwrap();
        let collection_path = dir.path().join("collection.sqlite");
        let mut collection = Collection::open(&collection_path).unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        collection.set_feed_folder(feed, "feed").unwrap();
        drop(collection);
        let collection = Collection::open(&collection_path).unwrap();
        let _library = Library::open(&root).unwrap();
        assert_eq!(
            collection.feed(feed).unwrap().folder.as_deref(),
            Some("feed")
        );
        assert!(old.join("feed.xml").exists());
        assert!(!root.join("Other").exists());
    }

    #[test]
    fn open_makes_the_folder_and_removes_the_test_file() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("library");
        let library = Library::open(&root).unwrap();
        assert_eq!(library.root(), root);
        assert!(root.is_dir());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
    }

    #[test]
    fn library_folders_lists_relative_paths_through_three_levels() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("library");
        for path in [
            "Artist/Album/Disc",
            "Artist/Album/Disc/Deep",
            "Label/Release",
        ] {
            fs::create_dir_all(root.join(path)).unwrap();
        }
        let library = Library::open(&root).unwrap();

        assert_eq!(
            library.folders().unwrap(),
            [
                "Artist",
                "Artist/Album",
                "Artist/Album/Disc",
                "Label",
                "Label/Release"
            ]
        );
    }

    #[test]
    fn open_of_a_path_in_a_folder_with_no_write_permission_names_the_path() {
        let dir = tempfile::tempdir().unwrap();
        let parent = dir.path().join("locked");
        fs::create_dir_all(&parent).unwrap();
        fs::set_permissions(&parent, fs::Permissions::from_mode(0o500)).unwrap();

        let root = parent.join("library");
        let error = Library::open(&root).unwrap_err();
        assert!(error.to_string().contains(root.to_str().unwrap()));

        // Restore the permission, so the test folder can be removed.
        fs::set_permissions(&parent, fs::Permissions::from_mode(0o700)).unwrap();
    }

    #[test]
    fn put_file_and_write_feed_xml_refuse_a_folder_out_of_the_library() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(dir.path().join("library")).unwrap();
        let source = dir.path().join("a.mp3");
        fs::write(&source, b"music").unwrap();
        assert!(library.put_file("..", "a.mp3", &source).is_err());
        assert!(library.write_feed_xml("..", "feed.xml", b"x").is_err());
        assert!(!dir.path().join("feed.xml").exists());
    }

    #[test]
    fn put_file_gives_the_size_and_the_sha256_and_moves_the_source() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(dir.path().join("library")).unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        let source = source_dir.path().join("a.mp3");
        fs::write(&source, b"music").unwrap();

        let (size, sha256) = library
            .put_file("my-album", "01 Song.mp3", &source)
            .unwrap();
        assert_eq!(size, 5);
        assert_eq!(sha256, sha256_hex(&[b"music"]));
        assert!(!source.exists());
        assert_eq!(
            fs::read(library.path("my-album", "01 Song.mp3")).unwrap(),
            b"music"
        );
    }

    #[test]
    fn put_file_refuses_a_name_that_is_not_a_plain_file_name() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(dir.path().join("library")).unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        let source = source_dir.path().join("a.mp3");
        fs::write(&source, b"music").unwrap();

        let error = library.put_file("my-album", "../x", &source).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert!(source.exists());
        assert!(!dir.path().join("x").exists());
    }

    #[test]
    fn write_feed_xml_writes_the_bytes_through_a_rename() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(dir.path().join("library")).unwrap();
        library
            .write_feed_xml("my-album", "my-album.xml", b"<rss/>")
            .unwrap();
        assert_eq!(
            fs::read(library.path("my-album", "my-album.xml")).unwrap(),
            b"<rss/>"
        );
        let release = dir.path().join("library/my-album");
        assert_eq!(fs::read_dir(release).unwrap().count(), 1);
    }

    #[test]
    fn put_file_replaces_a_file_and_does_not_write_into_it() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(dir.path().join("library")).unwrap();
        let source = dir.path().join("source.mp3");
        let link = dir.path().join("link.mp3");
        fs::write(&source, b"old").unwrap();
        library.put_file("my-album", "a.mp3", &source).unwrap();
        fs::hard_link(library.path("my-album", "a.mp3"), &link).unwrap();
        fs::write(&source, b"new").unwrap();
        library.put_file("my-album", "a.mp3", &source).unwrap();
        assert_eq!(fs::read(library.path("my-album", "a.mp3")).unwrap(), b"new");
        assert_eq!(
            fs::read(&link).unwrap(),
            b"old",
            "Finding 256, ADR 0384. A failed write must keep the old file. Use write_file in put_file."
        );
    }

    #[test]
    fn remove_file_removes_the_file_and_a_missing_file_is_not_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(dir.path().join("library")).unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        let source = source_dir.path().join("a.mp3");
        fs::write(&source, b"music").unwrap();
        library.put_file("my-album", "a.mp3", &source).unwrap();
        assert!(library.path("my-album", "a.mp3").exists());

        library.remove_file("my-album", "a.mp3").unwrap();
        assert!(!library.path("my-album", "a.mp3").exists());
        library.remove_file("my-album", "a.mp3").unwrap();
    }

    #[test]
    fn release_folder_name_gives_the_file_stem_then_a_number_when_taken() {
        assert_eq!(
            release_folder_name("album/my-album.xml", &|_| false),
            "my-album"
        );
        assert_eq!(
            release_folder_name("album/my-album.xml", &|n| n == "my-album"),
            "my-album 2"
        );
        assert_eq!(
            release_folder_name("my-album.xml", &|n| {
                n == "my-album" || n == "my-album 2"
            }),
            "my-album 3"
        );
    }
}
