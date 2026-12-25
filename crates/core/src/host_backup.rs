//! Full file host backups (ADR 0354 items 13 to 22).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::collection::{Collection, CollectionErrorKind, ConnectorRow, FeedId, LibraryFileId};
use crate::connector::{
    Connector, FileList, LIST_MAX_FILES, ListedFile, LocalFolder, ManualHostConfig,
};
use crate::inventory::{Hosts, ReleasePlanner};
use crate::manual_upload::{self, StoredZip};
use crate::pipeline::{PipelineError, PipelineErrorKind};
use crate::text::{self, Value};
use musicindex_language::Language;

const MANIFEST_NAME: &str = ".studio-backup.json";
const ERRORS_NAME: &str = "studio-backup-errors.txt";

#[derive(Debug, Clone, PartialEq, Eq)]
enum Source {
    Host,
    Library(String),
    Session(FeedId),
    Missing,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Entry {
    path: String,
    size: u64,
    stamp: String,
    #[serde(skip)]
    source: Source,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SavedFile {
    size: u64,
    stamp: String,
    sha256: String,
}

/// The date and the count from the last desktop backup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastBackup {
    /// The UTC date of the backup.
    pub date: String,
    /// The number of files that Studio copied in that backup.
    pub copied: usize,
}

/// The record in the desktop backup folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    owner: String,
    last_backup: Option<LastBackup>,
    files: BTreeMap<String, SavedFile>,
}

impl Manifest {
    /// Read the manifest or make a record for a first backup.
    ///
    /// # Errors
    ///
    /// Gives an error when Studio cannot read the manifest or it belongs to another host.
    pub fn load(folder: &Path, owner: &str) -> Result<Self, PipelineError> {
        let path = target_path(folder, MANIFEST_NAME).map_err(problem)?;
        match fs::read(path) {
            Ok(bytes) => {
                let manifest: Self = serde_json::from_slice(&bytes).map_err(problem)?;
                if manifest.owner != owner {
                    return Err(problem(
                        "This folder has a backup of a different file host.",
                    ));
                }
                Ok(manifest)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self {
                owner: owner.to_owned(),
                last_backup: None,
                files: BTreeMap::new(),
            }),
            Err(error) => Err(problem(error)),
        }
    }
}

/// The host totals, the selected files and the facts of the list warning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BackupPlan {
    /// The number of files in the list.
    pub file_count: usize,
    /// The total size of the files in the list.
    pub total_bytes: u64,
    /// The number of files to copy.
    pub copy_count: usize,
    /// The list reached a limit of Studio or of the host.
    #[serde(skip)]
    pub limit_reached: bool,
    /// The number of folders that Studio cannot read.
    #[serde(skip)]
    pub skipped_folders: usize,
    /// The last backup in the selected folder.
    pub last_backup: Option<LastBackup>,
    files: Vec<Entry>,
}

impl BackupPlan {
    /// Gives the warning about the list in `language`, when there is one.
    #[must_use]
    pub fn warning(&self, language: Language) -> Option<String> {
        let mut warnings = Vec::new();
        if self.limit_reached {
            warnings.push(text::text(
                language,
                "backup-list-limit",
                &[("count", Value::count(self.file_count))],
            ));
        }
        if self.skipped_folders > 0 {
            warnings.push(text::text(
                language,
                "backup-folders-not-read",
                &[("count", Value::count(self.skipped_folders))],
            ));
        }
        (!warnings.is_empty()).then(|| warnings.join(" "))
    }
}

/// Make the backup plan of a connector.
///
/// # Errors
///
/// Gives an error when the connector cannot list the files.
pub fn plan(
    connector: &dyn Connector,
    manifest: Option<(&Manifest, &Path)>,
) -> Result<BackupPlan, PipelineError> {
    Ok(from_list(connector.list()?, Vec::new(), manifest))
}

fn from_list(
    list: FileList,
    sessions: Vec<Entry>,
    manifest: Option<(&Manifest, &Path)>,
) -> BackupPlan {
    let mut files = BTreeMap::new();
    for ListedFile { path, size, stamp } in list.files {
        files.insert(
            path.clone(),
            Entry {
                path,
                size,
                stamp: stamp.as_str().to_owned(),
                source: Source::Host,
            },
        );
    }
    // Technical choice: At the same path, a session file takes the place of the folder file.
    // The most recent session supplies the file when two sessions use the same path.
    // Technical choice: A session file that does not read leaves the folder file at its path.
    for entry in sessions {
        if entry.source == Source::Missing && files.contains_key(&entry.path) {
            continue;
        }
        files.insert(entry.path.clone(), entry);
    }
    // Technical choice: Apply the file count limit to the combined list of a manual host.
    files.retain(|path, _| !path.split('/').any(|part| part.starts_with('.')));
    let limited = list.truncated || list.file_limit_reached || files.len() > LIST_MAX_FILES;
    let mut files: Vec<_> = files.into_values().take(LIST_MAX_FILES).collect();
    let file_count = files.len();
    let total_bytes = files
        .iter()
        .fold(0_u64, |size, file| size.saturating_add(file.size));
    // Technical choice: Copy a file again if its copy is missing or has a different size.
    if let Some((manifest, folder)) = manifest {
        files.retain(|file| {
            !manifest.files.get(&file.path).is_some_and(|saved| {
                saved.size == file.size
                    && saved.stamp == file.stamp
                    && target_path(folder, &file.path)
                        .ok()
                        .and_then(|path| fs::metadata(path).ok())
                        .is_some_and(|metadata| metadata.is_file() && metadata.len() == saved.size)
            })
        });
    }
    BackupPlan {
        file_count,
        total_bytes,
        copy_count: files.len(),
        limit_reached: limited,
        skipped_folders: list.skipped_folder_count,
        last_backup: manifest.and_then(|(manifest, _)| manifest.last_backup.clone()),
        files,
    }
}

/// A read source for the files of a manual host.
#[derive(Debug)]
pub struct ManualBackup {
    folder: Option<LocalFolder>,
    folder_root: Option<PathBuf>,
    library: Option<LocalFolder>,
    entries: Vec<Entry>,
}

impl ManualBackup {
    /// Get the files of each open upload session and the optional folder.
    ///
    /// # Errors
    ///
    /// Gives an error when Studio cannot read the upload records or there is no open session.
    pub fn open(
        collection: &Collection,
        hosts: &Hosts,
        host: &ConnectorRow,
    ) -> Result<Self, PipelineError> {
        let mut backup = Self::sources(collection, host)?;
        let mut statement = collection
            .db()
            .prepare(
                "SELECT s.feed_id, s.approved_diff_id, length(s.feed_xml), s.rows_json
             FROM manual_upload_sessions AS s JOIN feeds AS f ON f.id = s.feed_id
             WHERE f.connector_id = ?1 ORDER BY s.updated_at, s.feed_id",
            )
            .map_err(crate::collection::CollectionError::from)?;
        let sessions = statement
            .query_map([host.id.0], |row| {
                Ok((
                    FeedId(row.get(0)?),
                    row.get::<_, String>(1)?,
                    u64::try_from(row.get::<_, i64>(2)?).unwrap_or(0),
                    row.get::<_, String>(3)?,
                ))
            })
            .map_err(crate::collection::CollectionError::from)?;
        let mut entries = Vec::new();
        for session in sessions {
            let (id, diff, size, rows) =
                session.map_err(crate::collection::CollectionError::from)?;
            let feed = collection.feed(id)?;
            let mut planner = ReleasePlanner::new(collection, hosts, &feed)?;
            // Technical choice: Copy the saved feed XML of the session, also before address checks.
            let path = manual_upload::upload_feed_path(collection, id)
                .map_err(|error| upload_problem(&error))?;
            entries.push(Entry {
                path,
                size,
                stamp: format!("session:{id:?}:{diff}"),
                source: Source::Session(id),
            });
            for row in manual_upload::decode_rows(&rows).map_err(|error| upload_problem(&error))? {
                let local = feed.folder.as_deref().zip(backup.library.as_ref());
                entries.push(session_file(collection, &mut planner, row, local)?);
            }
        }
        if entries.is_empty() {
            return Err(problem("This file host has no open upload session."));
        }
        backup.entries = entries;
        Ok(backup)
    }

    /// Open the sources of a manual host without listing the sessions again.
    ///
    /// # Errors
    ///
    /// Gives an error when Studio cannot read the configuration of the host.
    pub fn sources(collection: &Collection, host: &ConnectorRow) -> Result<Self, PipelineError> {
        let config: ManualHostConfig = serde_json::from_str(&host.config).map_err(problem)?;
        let folder_root = config.root;
        let folder = folder_root
            .as_ref()
            .map(|root| LocalFolder::new(root, None));
        let library = collection
            .library_root()?
            .map(|root| LocalFolder::new(root, None));
        Ok(Self {
            folder,
            folder_root,
            library,
            entries: Vec::new(),
        })
    }

    /// Make the plan for this manual host.
    ///
    /// # Errors
    ///
    /// Gives an error when Studio cannot list the folder of the host.
    pub fn plan(&self, manifest: Option<(&Manifest, &Path)>) -> Result<BackupPlan, PipelineError> {
        let list = self
            .folder
            .as_ref()
            .map_or_else(|| Ok(FileList::default()), Connector::list)?;
        Ok(from_list(list, self.entries.clone(), manifest))
    }

    /// Read a manual backup file.
    ///
    /// # Errors
    ///
    /// Gives an error when the file is no longer available.
    pub fn read(
        &self,
        file: BackupFile<'_>,
        session: impl FnOnce(FeedId) -> Result<Vec<u8>, PipelineError>,
    ) -> Result<Vec<u8>, PipelineError> {
        match &file.0.source {
            Source::Host => file.read_in(
                self.folder.as_ref().ok_or_else(missing)?,
                self.folder_root.as_deref(),
            ),
            Source::Library(path) => {
                read_connector(self.library.as_ref().ok_or_else(missing)?, path)
            }
            Source::Session(id) => session(*id),
            Source::Missing => Err(missing()),
        }
    }
}

fn session_file(
    collection: &Collection,
    planner: &mut ReleasePlanner<'_>,
    row: manual_upload::UploadRow,
    local: Option<(&str, &LocalFolder)>,
) -> Result<Entry, PipelineError> {
    let file = match collection.library_file(LibraryFileId(row.file_id)) {
        Ok(file) => file,
        Err(error) if error.kind() == CollectionErrorKind::NotFound => {
            return Ok(Entry {
                path: row.path,
                size: row.size,
                stamp: row.sha256,
                source: Source::Missing,
            });
        }
        Err(error) => return Err(error.into()),
    };
    let path = planner.plan(&file)?.path;
    let (source, stat) = local.map_or((Source::Missing, None), |(folder, library)| {
        let local_path = format!("{folder}/{}", file.path);
        let stat = library.stat(&local_path).ok().flatten();
        // Technical choice: A library file that is not there has no source.
        let source = if stat.is_some() {
            Source::Library(local_path)
        } else {
            Source::Missing
        };
        (source, stat)
    });
    // Technical choice: Use the size and stamp of the library file when it is available.
    let size = stat.as_ref().map_or(file.size, |stat| stat.size);
    let stamp = format!(
        "library:{}:{}",
        file.sha256.as_deref().unwrap_or_default(),
        stat.as_ref().map_or("missing", |stat| stat.stamp.as_str()),
    );
    Ok(Entry {
        path,
        size,
        stamp,
        source,
    })
}

/// Read only the saved feed file of a manual upload session.
///
/// # Errors
///
/// Gives an error when the session is no longer available.
pub fn session_bytes(collection: &Collection, id: FeedId) -> Result<Vec<u8>, PipelineError> {
    collection
        .db()
        .query_row(
            "SELECT feed_xml FROM manual_upload_sessions WHERE feed_id = ?1",
            [id.0],
            |row| row.get(0),
        )
        .map_err(crate::collection::CollectionError::from)
        .map_err(Into::into)
}

/// One file that the backup must read.
#[derive(Debug, Clone, Copy)]
pub struct BackupFile<'a>(&'a Entry);

impl<'a> BackupFile<'a> {
    /// The path of the file on the host.
    #[must_use]
    pub fn path(self) -> &'a str {
        &self.0.path
    }

    /// Read one file of a connector.
    ///
    /// # Errors
    ///
    /// Gives an error when Studio cannot read the file.
    pub fn read(self, connector: &dyn Connector) -> Result<Vec<u8>, PipelineError> {
        read_connector(connector, self.path())
    }

    /// Read one file of a folder connector. The file must stay inside `root`.
    ///
    /// # Errors
    ///
    /// Gives an error when Studio cannot read the file or it is outside the folder.
    pub fn read_in(
        self,
        connector: &dyn Connector,
        root: Option<&Path>,
    ) -> Result<Vec<u8>, PipelineError> {
        if let Some(root) = root {
            inside(root, self.path())?;
        }
        read_connector(connector, self.path())
    }
}

// Technical choice: Refuse a file whose resolved path is outside the host folder.
fn inside(root: &Path, path: &str) -> Result<(), PipelineError> {
    let relative = crate::connector::relative_path(path)?;
    let root = root.canonicalize().map_err(|_| missing())?;
    match root.join(relative).canonicalize() {
        Ok(source) if source.starts_with(&root) => Ok(()),
        Ok(_) => Err(problem("The file is outside the file host folder.")),
        // The read then gives the error that the file is missing.
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(problem(error)),
    }
}

fn missing() -> PipelineError {
    problem("The file is missing.")
}

fn read_connector(connector: &dyn Connector, path: &str) -> Result<Vec<u8>, PipelineError> {
    connector
        .read(path)?
        .map(|file| file.bytes)
        .ok_or_else(missing)
}

fn checked_read(
    file: &Entry,
    read: &impl Fn(BackupFile<'_>) -> Result<Vec<u8>, PipelineError>,
) -> Result<Vec<u8>, PipelineError> {
    crate::host_files::validate_path(&file.path)?;
    let bytes = read(BackupFile(file))?;
    if bytes.len() as u64 != file.size {
        return Err(problem("The size of the file changed during the backup."));
    }
    Ok(bytes)
}

/// A file that Studio could not copy.
#[derive(Debug, Serialize)]
pub struct FileError {
    /// The path of the file on the host.
    pub path: String,
    /// The cause of the error.
    pub reason: String,
}

/// The desktop backup result.
#[derive(Debug, Serialize)]
pub struct BackupResult {
    /// The number of completed copies.
    pub copied: usize,
    /// Each file that Studio could not copy.
    pub errors: Vec<FileError>,
}

/// A manual upload error has no display text, so the backup gives its name.
fn upload_problem(error: &manual_upload::UploadError) -> PipelineError {
    problem(format!("{error:?}"))
}

fn problem(error: impl std::fmt::Display) -> PipelineError {
    PipelineError::new(PipelineErrorKind::InvalidOperation, error.to_string())
}

// Technical choice: Refuse symbolic links in a backup folder.
fn target_path(root: &Path, path: &str) -> io::Result<PathBuf> {
    let relative = crate::connector::relative_path(path).map_err(io::Error::other)?;
    let mut target = root.to_path_buf();
    for component in relative.components() {
        // Technical choice: Windows reads a drive name such as `C:` as a new root.
        if component.as_os_str().to_string_lossy().contains(':') {
            return Err(io::Error::other(
                "The path of the file has a colon, so Studio cannot copy it to this folder.",
            ));
        }
        target.push(component);
        match fs::symlink_metadata(&target) {
            Ok(metadata) if metadata.is_symlink() => {
                return Err(io::Error::other(
                    "The backup path contains a symbolic link.",
                ));
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(target)
}

fn save_file(target: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut name = target.as_os_str().to_owned();
    name.push(".studio-tmp");
    let temporary = PathBuf::from(name);
    // Technical choice: A stopped copy can leave a temporary file. Remove it first.
    match fs::remove_file(&temporary) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let saved = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let saved = saved.and_then(|()| fs::rename(&temporary, target));
    if saved.is_err() {
        let _ = fs::remove_file(temporary);
    }
    saved
}

/// Copy each selected file and record each completed copy.
///
/// # Errors
///
/// Gives an error when Studio cannot save the manifest.
pub fn copy_to_folder(
    read: impl Fn(BackupFile<'_>) -> Result<Vec<u8>, PipelineError>,
    plan: &BackupPlan,
    folder: &Path,
    manifest: &mut Manifest,
    date: &str,
) -> Result<BackupResult, PipelineError> {
    let mut result = BackupResult {
        copied: 0,
        errors: Vec::new(),
    };
    let manifest_path = target_path(folder, MANIFEST_NAME).map_err(problem)?;
    for file in &plan.files {
        let copy = (|| {
            let target = target_path(folder, &file.path).map_err(problem)?;
            let bytes = checked_read(file, &read)?;
            save_file(&target, &bytes).map_err(problem)?;
            Ok::<_, PipelineError>(manual_upload::sha256(&bytes))
        })();
        match copy {
            Ok(sha256) => {
                result.copied += 1;
                manifest.files.insert(
                    file.path.clone(),
                    SavedFile {
                        size: file.size,
                        stamp: file.stamp.clone(),
                        sha256,
                    },
                );
                manifest.last_backup = Some(LastBackup {
                    date: date.to_owned(),
                    copied: result.copied,
                });
                save_file(
                    &manifest_path,
                    &serde_json::to_vec(manifest).map_err(problem)?,
                )
                .map_err(problem)?;
            }
            Err(error) => result.errors.push(FileError {
                path: file.path.clone(),
                reason: error.to_string(),
            }),
        }
    }
    // Technical choice: A backup with no copy still records its date.
    if result.copied == 0 {
        manifest.last_backup = Some(LastBackup {
            date: date.to_owned(),
            copied: 0,
        });
        save_file(
            &manifest_path,
            &serde_json::to_vec(manifest).map_err(problem)?,
        )
        .map_err(problem)?;
    }
    Ok(result)
}

/// Write the selected files as a stored ZIP stream.
///
/// # Errors
///
/// Gives an error when Studio cannot write the ZIP stream.
pub fn write_zip(
    read: impl Fn(BackupFile<'_>) -> Result<Vec<u8>, PipelineError>,
    plan: &BackupPlan,
    output: impl io::Write,
) -> Result<(), PipelineError> {
    let mut zip = StoredZip::new(output);
    let mut errors = String::new();
    // Technical choice: Give the host file a new ZIP path if it uses the name of the error list.
    let reserved = plan.files.iter().find(|file| file.path == ERRORS_NAME);
    for file in plan
        .files
        .iter()
        .filter(|file| file.path != ERRORS_NAME)
        .chain(reserved)
    {
        match checked_read(file, &read) {
            Ok(bytes) => {
                let mut path = file.path.clone();
                if !errors.is_empty() && file.path == ERRORS_NAME {
                    while plan.files.iter().any(|file| file.path == path) {
                        path.push_str(".copy");
                    }
                }
                zip.entry(&path, file.size)?
                    .write_all(&bytes)
                    .map_err(problem)?;
            }
            Err(error) => {
                let path = file.path.replace(['\r', '\n'], " ");
                let reason = error.to_string().replace(['\r', '\n'], " ");
                let _ = writeln!(errors, "{path}: {reason}");
            }
        }
    }
    if !errors.is_empty() {
        zip.entry(ERRORS_NAME, errors.len() as u64)?
            .write_all(errors.as_bytes())
            .map_err(problem)?;
    }
    zip.finish()
}

/// Give the UTC date of the backup.
#[must_use]
pub fn date(unix_seconds: u64) -> String {
    // Technical choice: Use the UTC date in the manifest and the ZIP name.
    let text = crate::datetime::format_rfc3339(crate::datetime::Moment {
        seconds: i64::try_from(unix_seconds).unwrap_or(0),
        offset_minutes: 0,
    });
    text.split_once('T')
        .map_or(text.as_str(), |(date, _)| date)
        .to_owned()
}

/// Give the name of the host backup ZIP.
#[must_use]
pub fn zip_name(host: &str, date: &str) -> String {
    // Technical choice: Replace path separators in the ZIP name.
    let name = host.replace(['/', '\\'], "_");
    format!("{name}-{date}.zip")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collection::ManualUploadSession;
    use crate::connector::{Expected, S3Bucket, S3Config, S3Credentials, S3UrlStyle};
    use crate::manual_upload::{RowStatus, UploadRow};
    use crate::testing::fake_s3::FakeS3;
    use std::io::{Cursor, Read as _};

    #[test]
    fn the_warning_selects_the_noun_from_the_count() {
        let warning = |skipped_folders| {
            BackupPlan {
                file_count: 0,
                total_bytes: 0,
                copy_count: 0,
                limit_reached: false,
                skipped_folders,
                last_backup: None,
                files: Vec::new(),
            }
            .warning(Language::En)
        };
        assert_eq!(warning(0), None);
        assert_eq!(
            warning(1).as_deref(),
            Some("Studio cannot read 1 folder. The backup does not have the files in it.")
        );
        assert_eq!(
            warning(2).as_deref(),
            Some("Studio cannot read 2 folders. The backup does not have the files in them.")
        );
    }

    fn run_copy(host: &dyn Connector, folder: &Path) -> (BackupPlan, BackupResult) {
        let mut manifest = Manifest::load(folder, "host").unwrap();
        let plan = plan(host, Some((&manifest, folder))).unwrap();
        let result = copy_to_folder(
            |file| file.read(host),
            &plan,
            folder,
            &mut manifest,
            "2026-12-19",
        )
        .unwrap();
        (plan, result)
    }

    fn check_incremental_copy(host: &dyn Connector, folder: &Path) {
        host.write("album/song.mp3", b"old", &Expected::Absent)
            .unwrap();
        host.write("keep.txt", b"keep", &Expected::Absent).unwrap();
        host.write(".hidden/secret.txt", b"hidden", &Expected::Absent)
            .unwrap();
        host.write(".studio-probe-test", b"probe", &Expected::Absent)
            .unwrap();
        let (plan, copy) = run_copy(host, folder);
        assert_eq!(plan.file_count, 2);
        assert_eq!(plan.total_bytes, 7);
        assert_eq!(plan.copy_count, 2);
        assert_eq!(copy.copied, 2);
        assert_eq!(fs::read(folder.join("album/song.mp3")).unwrap(), b"old");
        assert!(!folder.join(".hidden").exists());
        assert!(!folder.join(".studio-probe-test").exists());

        let stamp = host.stat("keep.txt").unwrap().unwrap().stamp;
        host.delete("keep.txt", &stamp).unwrap();
        host.write("fresh.txt", b"new", &Expected::Absent).unwrap();
        let version = host.read("album/song.mp3").unwrap().unwrap().version;
        host.write("album/song.mp3", b"changed", &Expected::Version(version))
            .unwrap();

        let (plan, copy) = run_copy(host, folder);
        assert_eq!(plan.last_backup.unwrap().copied, 2);
        assert_eq!(copy.copied, 2);
        assert_eq!(fs::read(folder.join("album/song.mp3")).unwrap(), b"changed");
        assert_eq!(fs::read(folder.join("fresh.txt")).unwrap(), b"new");
        assert_eq!(fs::read(folder.join("keep.txt")).unwrap(), b"keep");
        let manifest = Manifest::load(folder, "host").unwrap();
        for (path, bytes) in [
            ("album/song.mp3", &b"changed"[..]),
            ("fresh.txt", b"new"),
            ("keep.txt", b"keep"),
        ] {
            assert_eq!(manifest.files[path].sha256, manual_upload::sha256(bytes));
            assert_eq!(manifest.files[path].size, bytes.len() as u64);
            assert_ne!(manifest.files[path].stamp, "");
        }
        assert_eq!(
            super::plan(host, Some((&manifest, folder)))
                .unwrap()
                .copy_count,
            0
        );
    }

    fn s3(server: &FakeS3) -> S3Bucket {
        S3Bucket::new(
            S3Config {
                endpoint: server.url(),
                region: "us-east-1".to_owned(),
                bucket: "bk".to_owned(),
                url_style: S3UrlStyle::Path,
                prefix: "files/".to_owned(),
                base_url: None,
            },
            S3Credentials::new("test", "test"),
        )
        .unwrap()
    }

    #[test]
    fn local_backup_copies_paths_and_keeps_files_that_leave_the_host() {
        let source = tempfile::tempdir().unwrap();
        let backup = tempfile::tempdir().unwrap();
        check_incremental_copy(&LocalFolder::new(source.path(), None), backup.path());
    }

    #[test]
    fn s3_backup_uses_list_stamps_and_saves_each_file_hash() {
        let server = FakeS3::start("bk");
        let backup = tempfile::tempdir().unwrap();
        check_incremental_copy(&s3(&server), backup.path());
    }

    #[test]
    fn a_list_at_its_limit_gives_a_warning() {
        let list = FileList {
            files: vec![ListedFile {
                path: "one.txt".to_owned(),
                size: 1,
                stamp: crate::connector::Stamp::new("a"),
            }],
            file_limit_reached: true,
            ..FileList::default()
        };
        let plan = from_list(list, Vec::new(), None);
        assert_eq!(
            plan.warning(Language::En).as_deref(),
            Some("Studio found more than 1 files. The backup has only the first 1.")
        );
    }

    fn listed(path: &str, size: u64) -> ListedFile {
        ListedFile {
            path: path.to_owned(),
            size,
            stamp: crate::connector::Stamp::new("a"),
        }
    }

    #[test]
    fn a_path_with_a_colon_is_an_error_row_and_the_backup_continues() {
        let source = tempfile::tempdir().unwrap();
        let backup = tempfile::tempdir().unwrap();
        let host = LocalFolder::new(source.path(), None);
        for path in ["album/C:Music/song.mp3", "z.txt"] {
            host.write(path, b"data", &Expected::Absent).unwrap();
        }
        let (_, copy) = run_copy(&host, backup.path());
        assert_eq!(copy.copied, 1);
        assert_eq!(copy.errors.len(), 1);
        assert_eq!(copy.errors[0].path, "album/C:Music/song.mp3");
        assert!(target_path(backup.path(), "album/C:Music/song.mp3").is_err());
        assert_eq!(fs::read(backup.path().join("z.txt")).unwrap(), b"data");
    }

    #[test]
    fn a_temporary_file_of_a_stopped_copy_does_not_stop_the_next_copy() {
        let source = tempfile::tempdir().unwrap();
        let backup = tempfile::tempdir().unwrap();
        let host = LocalFolder::new(source.path(), None);
        host.write("a.txt", b"new", &Expected::Absent).unwrap();
        fs::write(backup.path().join("a.txt.studio-tmp"), b"old").unwrap();
        fs::write(backup.path().join(".studio-backup.json.studio-tmp"), b"old").unwrap();
        let (_, copy) = run_copy(&host, backup.path());
        assert_eq!((copy.copied, copy.errors.len()), (1, 0));
        assert_eq!(fs::read(backup.path().join("a.txt")).unwrap(), b"new");
        assert!(!backup.path().join("a.txt.studio-tmp").exists());
        assert!(
            !backup
                .path()
                .join(".studio-backup.json.studio-tmp")
                .exists()
        );
    }

    #[test]
    fn a_backup_with_no_copy_records_its_date() {
        let source = tempfile::tempdir().unwrap();
        let backup = tempfile::tempdir().unwrap();
        let host = LocalFolder::new(source.path(), None);
        host.write("a.txt", b"data", &Expected::Absent).unwrap();
        run_copy(&host, backup.path());
        let mut manifest = Manifest::load(backup.path(), "host").unwrap();
        let plan = plan(&host, Some((&manifest, backup.path()))).unwrap();
        assert_eq!(plan.copy_count, 0);
        let copy = copy_to_folder(
            |file| file.read(&host),
            &plan,
            backup.path(),
            &mut manifest,
            "2026-12-20",
        )
        .unwrap();
        assert_eq!(copy.copied, 0);
        let manifest = Manifest::load(backup.path(), "host").unwrap();
        assert_eq!(
            manifest.last_backup,
            Some(LastBackup {
                date: "2026-12-20".to_owned(),
                copied: 0
            })
        );
    }

    #[test]
    fn a_session_file_that_does_not_read_leaves_the_folder_file() {
        let list = FileList {
            files: vec![listed("a.txt", 3)],
            ..FileList::default()
        };
        let session = |source| Entry {
            path: "a.txt".to_owned(),
            size: 9,
            stamp: "session".to_owned(),
            source,
        };
        let plan = from_list(list.clone(), vec![session(Source::Missing)], None);
        assert_eq!(plan.files[0].source, Source::Host);
        let plan = from_list(list, vec![session(Source::Library("x".to_owned()))], None);
        assert_eq!(plan.files[0].source, Source::Library("x".to_owned()));
    }

    #[test]
    fn unreadable_folders_give_a_warning_with_their_count() {
        let list = FileList {
            files: vec![listed("a.txt", 3)],
            skipped_folders: vec!["blocked".to_owned()],
            skipped_folder_count: 1,
            ..FileList::default()
        };
        assert_eq!(
            from_list(list.clone(), Vec::new(), None)
                .warning(Language::En)
                .as_deref(),
            Some("Studio cannot read 1 folder. The backup does not have the files in it.")
        );
        let list = FileList {
            skipped_folder_count: 2,
            file_limit_reached: true,
            ..list
        };
        let warning = from_list(list, Vec::new(), None)
            .warning(Language::En)
            .unwrap();
        assert!(
            warning.starts_with("Studio found more than 1 files."),
            "{warning}"
        );
        assert!(
            warning.ends_with(
                "Studio cannot read 2 folders. The backup does not have the files in them."
            ),
            "{warning}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_file_that_resolves_outside_the_host_folder_is_an_error_row() {
        let source = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let backup = tempfile::tempdir().unwrap();
        let host = LocalFolder::new(source.path(), None);
        host.write("inside.txt", b"in", &Expected::Absent).unwrap();
        fs::write(outside.path().join("secret.txt"), b"ou").unwrap();
        host.write("link.txt", b"xx", &Expected::Absent).unwrap();
        let plan = plan(&host, None).unwrap();
        assert_eq!(plan.file_count, 2);
        // The file becomes a symbolic link after the list.
        fs::remove_file(source.path().join("link.txt")).unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("secret.txt"),
            source.path().join("link.txt"),
        )
        .unwrap();
        let mut output = Vec::new();
        write_zip(
            |file| file.read_in(&host, Some(source.path())),
            &plan,
            &mut output,
        )
        .unwrap();
        let mut zip = zip::ZipArchive::new(Cursor::new(output)).unwrap();
        assert_eq!(
            zip.file_names().collect::<Vec<_>>(),
            ["inside.txt", ERRORS_NAME]
        );
        let mut errors = String::new();
        zip.by_name(ERRORS_NAME)
            .unwrap()
            .read_to_string(&mut errors)
            .unwrap();
        assert_eq!(
            errors,
            "link.txt: The file is outside the file host folder.\n"
        );
        let mut manifest = Manifest::load(backup.path(), "host").unwrap();
        let copy = copy_to_folder(
            |file| file.read_in(&host, Some(source.path())),
            &plan,
            backup.path(),
            &mut manifest,
            "2026-12-19",
        )
        .unwrap();
        assert_eq!((copy.copied, copy.errors.len()), (1, 1));
        assert!(!backup.path().join("link.txt").exists());
    }

    #[test]
    fn one_read_error_leaves_other_copies_and_the_zip_has_an_error_list() {
        let source = tempfile::tempdir().unwrap();
        let backup = tempfile::tempdir().unwrap();
        let host = LocalFolder::new(source.path(), None);
        for path in ["a.txt", "b.txt"] {
            host.write(path, path.as_bytes(), &Expected::Absent)
                .unwrap();
        }
        let plan = plan(&host, None).unwrap();
        fs::remove_file(source.path().join("a.txt")).unwrap();
        let mut manifest = Manifest::load(backup.path(), "host").unwrap();
        let copied = copy_to_folder(
            |file| file.read(&host),
            &plan,
            backup.path(),
            &mut manifest,
            "2026-12-19",
        )
        .unwrap();
        assert_eq!(copied.copied, 1);
        assert_eq!(copied.errors.len(), 1);
        assert_eq!(copied.errors[0].path, "a.txt");
        assert_eq!(fs::read(backup.path().join("b.txt")).unwrap(), b"b.txt");

        let mut output = Vec::new();
        write_zip(|file| file.read(&host), &plan, &mut output).unwrap();
        let mut zip = zip::ZipArchive::new(Cursor::new(output)).unwrap();
        assert_eq!(zip.file_names().collect::<Vec<_>>(), ["b.txt", ERRORS_NAME]);
        let mut errors = String::new();
        zip.by_name(ERRORS_NAME)
            .unwrap()
            .read_to_string(&mut errors)
            .unwrap();
        assert_eq!(errors, "a.txt: The file is missing.\n");
    }

    #[test]
    fn the_s3_zip_has_each_path_and_uses_the_host_name_and_utc_date() {
        let server = FakeS3::start("bk");
        server.put_object("files/album/song.mp3", b"song");
        server.put_object("files/readme.txt", b"readme");
        let host = s3(&server);
        let plan = plan(&host, None).unwrap();
        let mut output = Vec::new();
        write_zip(|file| file.read(&host), &plan, &mut output).unwrap();
        let mut zip = zip::ZipArchive::new(Cursor::new(output)).unwrap();
        assert_eq!(
            zip.file_names().collect::<Vec<_>>(),
            ["album/song.mp3", "readme.txt"]
        );
        let mut file = zip.by_name("album/song.mp3").unwrap();
        assert_eq!(file.compression(), zip::CompressionMethod::Stored);
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, b"song");
        assert_eq!(
            zip_name("Studio R2", &date(86_400)),
            "Studio R2-1970-01-02.zip"
        );
    }

    #[test]
    fn a_manual_backup_has_each_open_session_and_the_host_folder() {
        let folder = tempfile::tempdir().unwrap();
        let library = tempfile::tempdir().unwrap();
        let mut collection = Collection::open_in_memory().unwrap();
        collection
            .set_setting("library_root", &serde_json::json!(library.path()))
            .unwrap();
        let config = ManualHostConfig {
            root: Some(folder.path().to_path_buf()),
            ..ManualHostConfig::default()
        };
        let manual = crate::connector::ManualHost::new(config);
        let id = collection
            .add_connector("manual", "Upload", &manual.config(), None)
            .unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(id, Box::new(manual));
        fs::write(folder.path().join("notes.txt"), b"folder").unwrap();
        for (release, host_path) in [("alpha", "alpha.xml"), ("beta", "beta.xml")] {
            let feed = collection.add_feed(None, Some((id, host_path))).unwrap();
            collection.set_feed_folder(feed, release).unwrap();
            fs::create_dir(library.path().join(release)).unwrap();
            fs::write(library.path().join(release).join("song.mp3"), release).unwrap();
            let hash = manual_upload::sha256(release.as_bytes());
            let file = collection
                .add_library_file(
                    feed,
                    "song.mp3",
                    release.len() as u64,
                    Some(&hash),
                    "audio/mpeg",
                    true,
                    None,
                    None,
                )
                .unwrap();
            collection
                .record_library_file_path(file, id, &format!("{release}/song.mp3"))
                .unwrap();
            let rows = [UploadRow {
                file_id: file.0,
                path: "song.mp3".to_owned(),
                sha256: hash,
                size: release.len() as u64,
                status: RowStatus::Open,
                needed: true,
                media_type: "audio/mpeg".to_owned(),
                address: None,
                planned_address: None,
                actual_size: None,
                actual_media_type: None,
                actual_sha256: None,
                applied_address: None,
                replaces: None,
            }];
            collection
                .put_manual_upload_session(&ManualUploadSession {
                    feed_id: feed,
                    approved_diff_id: release.to_owned(),
                    feed_xml: release.as_bytes().to_vec(),
                    live_version: None,
                    live_xml: None,
                    rows_json: serde_json::to_string(&rows).unwrap(),
                    updated_at: 1,
                })
                .unwrap();
        }
        let host = collection.connector(id).unwrap();
        let manual = ManualBackup::open(&collection, &hosts, &host).unwrap();
        let plan = manual.plan(None).unwrap();
        let mut output = Vec::new();
        write_zip(
            |file| manual.read(file, |id| session_bytes(&collection, id)),
            &plan,
            &mut output,
        )
        .unwrap();
        let mut zip = zip::ZipArchive::new(Cursor::new(output)).unwrap();
        assert_eq!(plan.file_count, 5);
        assert_eq!(
            zip.file_names().collect::<Vec<_>>(),
            [
                "alpha.xml",
                "alpha/song.mp3",
                "beta.xml",
                "beta/song.mp3",
                "notes.txt"
            ]
        );
        for (name, expected) in [
            ("alpha/song.mp3", "alpha"),
            ("beta.xml", "beta"),
            ("notes.txt", "folder"),
        ] {
            let mut text = String::new();
            zip.by_name(name)
                .unwrap()
                .read_to_string(&mut text)
                .unwrap();
            assert_eq!(text, expected);
        }
    }
}
