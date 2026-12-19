//! The local folder connector (ADR 0006, ADR 0015).

mod folder_move;
pub use folder_move::{CopiedFolder, FolderMovePlan};

use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use sha2::Digest;

use crate::digest::{content_version, finish_hex, sha256_file};

use super::{
    Connector, ConnectorError, ConnectorErrorKind, Expected, FileList, FileRead, LIST_MAX_DEPTH,
    LIST_MAX_FILES, ListedFile, Stamp, Version, length_error, relative_path,
};

/// A folder on the machine that runs Studio.
///
/// The version marker is the SHA-256 of the file content. A write goes to a
/// temporary file and then a rename. The connector cannot stop a change that
/// occurs between its version check and its rename (ADR 0015).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalFolder {
    root: PathBuf,
    base_url: Option<String>,
    base_url_inferred: bool,
}

#[derive(Deserialize)]
struct Config {
    root: PathBuf,
    base_url: Option<String>,
    #[serde(default)]
    base_url_inferred: bool,
}

impl LocalFolder {
    /// The connector kind in the collection.
    pub const KIND: &'static str = "local";

    /// Make a connector for a folder.
    ///
    /// `base_url` is the public URL of the folder, when a web server serves it.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>, base_url: Option<String>) -> Self {
        Self {
            root: root.into(),
            base_url,
            base_url_inferred: false,
        }
    }

    /// The same folder with a public URL that Studio found from the feeds
    /// in it (ADR 0021 item 7).
    #[must_use]
    pub fn with_inferred_base_url(self, base_url: String) -> Self {
        Self {
            base_url: Some(base_url),
            base_url_inferred: true,
            ..self
        }
    }

    /// The public URL of the folder.
    #[must_use]
    pub fn base_url(&self) -> Option<&str> {
        self.base_url.as_deref()
    }

    /// True when Studio found the public URL from the feeds, and the user
    /// did not type it.
    #[must_use]
    pub fn base_url_inferred(&self) -> bool {
        self.base_url_inferred
    }

    /// The configuration text for the collection.
    ///
    /// # Panics
    ///
    /// Panics when the root path is not UTF-8.
    #[must_use]
    pub fn config(&self) -> String {
        serde_json::json!({
            "root": self.root.to_str().expect("the folder path is UTF-8"),
            "base_url": self.base_url,
            "base_url_inferred": self.base_url_inferred,
        })
        .to_string()
    }

    pub(crate) fn from_config(config: &str) -> Result<Self, ConnectorError> {
        let config: Config = serde_json::from_str(config)
            .map_err(|e| ConnectorError::new(ConnectorErrorKind::InvalidConfig, e.to_string()))?;
        Ok(Self {
            root: config.root,
            base_url: config.base_url,
            base_url_inferred: config.base_url_inferred,
        })
    }

    fn full_path(&self, path: &str) -> Result<PathBuf, ConnectorError> {
        Ok(self.root.join(relative_path(path)?))
    }
}

fn io_error(path: &Path, error: &std::io::Error) -> ConnectorError {
    ConnectorError::new(
        ConnectorErrorKind::Io,
        format!("{}: {error}", path.display()),
    )
}

/// Copy exactly `length` bytes of `reader` into a new file, in blocks of
/// 64 KiB. Gives the SHA-256 of the bytes as lowercase hexadecimal.
fn copy_to_temporary(
    temporary: &Path,
    reader: &mut dyn Read,
    length: u64,
    path: &str,
) -> Result<String, ConnectorError> {
    let mut file = fs::File::create(temporary).map_err(|e| io_error(temporary, &e))?;
    let mut hash = sha2::Sha256::new();
    let mut block = vec![0_u8; 64 * 1024];
    let mut left = length;
    while left > 0 {
        let want = usize::try_from(left).map_or(block.len(), |n| n.min(block.len()));
        let count = reader.read(&mut block[..want]).map_err(|e| {
            ConnectorError::new(
                ConnectorErrorKind::Io,
                format!("cannot read the data for {path}: {e}"),
            )
        })?;
        if count == 0 {
            return Err(length_error(path, length));
        }
        hash.update(&block[..count]);
        file.write_all(&block[..count])
            .map_err(|e| io_error(temporary, &e))?;
        left -= count as u64;
    }
    // The reader must have no more bytes.
    let mut extra = [0_u8; 1];
    let more = reader.read(&mut extra).map_err(|e| {
        ConnectorError::new(
            ConnectorErrorKind::Io,
            format!("cannot read the data for {path}: {e}"),
        )
    })?;
    if more != 0 {
        return Err(length_error(path, length));
    }
    file.sync_all().map_err(|e| io_error(temporary, &e))?;
    Ok(finish_hex(hash))
}

fn version_of(bytes: &[u8]) -> Version {
    content_version(bytes)
}

impl Connector for LocalFolder {
    fn test_host(
        &self,
        test: &mut crate::host_test::HostTest,
        web: &crate::web::Web,
        input: crate::host_test::TestInput<'_>,
    ) {
        test.folder(self, &self.root, true, web, input.file);
    }

    fn read(&self, path: &str) -> Result<Option<FileRead>, ConnectorError> {
        let full = self.full_path(path)?;
        match fs::read(&full) {
            Ok(bytes) => {
                let version = version_of(&bytes);
                let last_modified = fs::metadata(&full)
                    .ok()
                    .and_then(|meta| meta.modified().ok())
                    .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                    .and_then(|duration| i64::try_from(duration.as_secs()).ok());
                Ok(Some(FileRead {
                    bytes,
                    version,
                    last_modified,
                }))
            }
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(io_error(&full, &e)),
        }
    }

    fn write(
        &self,
        path: &str,
        bytes: &[u8],
        expected: &Expected,
    ) -> Result<Version, ConnectorError> {
        let full = self.full_path(path)?;
        let current = self.read(path)?.map(|f| f.version);
        let matches = match (expected, &current) {
            (Expected::Absent, None) => true,
            (Expected::Version(want), Some(have)) => want == have,
            _ => false,
        };
        if !matches {
            return Err(ConnectorError::new(
                ConnectorErrorKind::Conflict,
                format!("{} changed on the host", full.display()),
            ));
        }
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).map_err(|e| io_error(parent, &e))?;
        }
        let mut temporary = full.as_os_str().to_owned();
        temporary.push(".studio-tmp");
        let temporary = PathBuf::from(temporary);
        let mut file = fs::File::create(&temporary).map_err(|e| io_error(&temporary, &e))?;
        file.write_all(bytes)
            .and_then(|()| file.sync_all())
            .map_err(|e| io_error(&temporary, &e))?;
        drop(file);
        fs::rename(&temporary, &full).map_err(|e| io_error(&full, &e))?;
        Ok(version_of(bytes))
    }

    fn write_from(
        &self,
        path: &str,
        reader: &mut dyn Read,
        length: u64,
        expected: &Expected,
    ) -> Result<Version, ConnectorError> {
        let full = self.full_path(path)?;
        // The check reads the current file in blocks, or only asks for
        // its metadata when the write expects no file.
        let matches = match expected {
            Expected::Absent => match fs::metadata(&full) {
                Ok(_) => false,
                Err(e) if e.kind() == ErrorKind::NotFound => true,
                Err(e) => return Err(io_error(&full, &e)),
            },
            Expected::Version(want) => match sha256_file(&full) {
                Ok(hex) => want.as_str() == format!("sha256:{hex}"),
                Err(e) if e.kind() == ErrorKind::NotFound => false,
                Err(e) => return Err(io_error(&full, &e)),
            },
        };
        if !matches {
            return Err(ConnectorError::new(
                ConnectorErrorKind::Conflict,
                format!("{} changed on the host", full.display()),
            ));
        }
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).map_err(|e| io_error(parent, &e))?;
        }
        let mut temporary = full.as_os_str().to_owned();
        temporary.push(".studio-tmp");
        let temporary = PathBuf::from(temporary);
        let result = copy_to_temporary(&temporary, reader, length, path);
        match result {
            Ok(hex) => {
                if let Err(e) = fs::rename(&temporary, &full) {
                    let _ = fs::remove_file(&temporary);
                    return Err(io_error(&full, &e));
                }
                Ok(Version::new(format!("sha256:{hex}")))
            }
            Err(error) => {
                let _ = fs::remove_file(&temporary);
                Err(error)
            }
        }
    }

    fn public_url(&self, path: &str) -> Option<String> {
        let base = self.base_url.as_deref()?;
        Some(format!(
            "{}/{}",
            base.trim_end_matches('/'),
            crate::web::url_path(path)
        ))
    }

    fn stat(&self, path: &str) -> Result<Option<ListedFile>, ConnectorError> {
        let full = self.full_path(path)?;
        match fs::metadata(&full) {
            Ok(meta) if meta.is_file() => Ok(Some(listed(path.to_owned(), &meta))),
            Ok(_) => Ok(None),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(io_error(&full, &e)),
        }
    }

    fn delete(&self, path: &str, expected: &Stamp) -> Result<(), ConnectorError> {
        let full = self.full_path(path)?;
        let Some(current) = self.stat(path)? else {
            return Err(ConnectorError::new(
                ConnectorErrorKind::NotFound,
                format!("{} does not exist", full.display()),
            ));
        };
        if &current.stamp != expected {
            return Err(ConnectorError::new(
                ConnectorErrorKind::Conflict,
                format!("{} changed on the host", full.display()),
            ));
        }
        fs::remove_file(&full).map_err(|e| io_error(&full, &e))?;
        // Remove each folder that the delete made empty, below the root
        // (ADR 0229 items 8 to 11). The OS refuses a folder that has
        // content, so remove_dir is a safe check. The first failure ends
        // the work and does not change the result.
        let mut folder = full.parent();
        while let Some(current) = folder.filter(|f| *f != self.root && f.starts_with(&self.root)) {
            if let Err(error) = fs::remove_dir(current) {
                if !matches!(
                    error.kind(),
                    ErrorKind::DirectoryNotEmpty | ErrorKind::NotFound
                ) {
                    eprintln!(
                        "studio: the folder {} stays on the host: {error}",
                        current.display()
                    );
                }
                break;
            }
            folder = current.parent();
        }
        Ok(())
    }

    fn list(&self) -> Result<FileList, ConnectorError> {
        let mut list = FileList::default();
        let mut deep_folders = std::collections::BTreeSet::new();
        let mut skipped_folders = std::collections::BTreeSet::new();
        let mut folders = vec![(self.root.clone(), String::new(), 0_usize)];
        while let Some((folder, prefix, depth)) = folders.pop() {
            let entries = match fs::read_dir(&folder) {
                Ok(entries) => entries,
                Err(e) if depth == 0 => return Err(io_error(&folder, &e)),
                Err(_) => {
                    skipped_folders.insert(prefix.trim_end_matches('/').to_owned());
                    continue;
                }
            };
            for entry in entries {
                let Ok(entry) = entry else { continue };
                let Ok(name) = entry.file_name().into_string() else {
                    continue;
                };
                if name.starts_with('.') {
                    continue;
                }
                let path = format!("{prefix}{name}");
                let Ok(kind) = entry.file_type() else {
                    continue;
                };
                if kind.is_dir() {
                    if depth + 1 < LIST_MAX_DEPTH {
                        folders.push((entry.path(), format!("{path}/"), depth + 1));
                    } else {
                        list.truncated = true;
                        deep_folders.insert(path);
                    }
                } else if kind.is_file() {
                    if list.files.len() == LIST_MAX_FILES {
                        list.truncated = true;
                        list.file_limit_reached = true;
                        list.files.sort_by(|a, b| a.path.cmp(&b.path));
                        return Ok(list
                            .with_deep_folders(deep_folders)
                            .with_skipped_folders(skipped_folders));
                    }
                    let Ok(meta) = entry.metadata() else { continue };
                    list.files.push(listed(path, &meta));
                }
            }
        }
        list.files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(list
            .with_deep_folders(deep_folders)
            .with_skipped_folders(skipped_folders))
    }
}

/// The list facts of a local file. The stamp is the size and the
/// modification time in nanoseconds, so a list reads no file
/// (ADR 0036 item 6).
fn listed(path: String, meta: &fs::Metadata) -> ListedFile {
    ListedFile {
        path,
        size: meta.len(),
        stamp: Stamp::new(crate::library::stamp_of(meta)),
    }
}

#[cfg(test)]
mod tests {
    use super::super::suite;
    use super::*;

    #[test]
    fn a_file_reads_with_its_version_and_writes_only_with_the_expected_version() {
        let dir = tempfile::tempdir().unwrap();
        let folder = LocalFolder::new(dir.path(), Some("https://example.com/feeds/".into()));
        assert_eq!(folder.read("a/feed.xml").unwrap(), None);

        let v1 = folder
            .write("a/feed.xml", b"one", &Expected::Absent)
            .unwrap();
        let read = folder.read("a/feed.xml").unwrap().unwrap();
        assert_eq!(read.bytes, b"one");
        assert_eq!(read.version, v1);

        let error = folder
            .write("a/feed.xml", b"two", &Expected::Absent)
            .unwrap_err();
        assert_eq!(error.kind(), ConnectorErrorKind::Conflict);

        let stale = Version::new("sha256:0");
        let error = folder
            .write("a/feed.xml", b"two", &Expected::Version(stale))
            .unwrap_err();
        assert_eq!(error.kind(), ConnectorErrorKind::Conflict);
        assert_eq!(fs::read(dir.path().join("a/feed.xml")).unwrap(), b"one");

        let v2 = folder
            .write("a/feed.xml", b"two", &Expected::Version(v1))
            .unwrap();
        assert_eq!(folder.read("a/feed.xml").unwrap().unwrap().version, v2);
        assert!(!dir.path().join("a/feed.xml.studio-tmp").exists());
        assert_eq!(
            folder.public_url("a/feed.xml").as_deref(),
            Some("https://example.com/feeds/a/feed.xml")
        );
        assert_eq!(
            folder.public_url("a/b/01 Song (Live).mp3").as_deref(),
            Some("https://example.com/feeds/a/b/01%20Song%20%28Live%29.mp3")
        );
    }

    #[test]
    fn write_from_gives_the_same_version_as_write() {
        let dir = tempfile::tempdir().unwrap();
        let folder = LocalFolder::new(dir.path(), None);
        let bytes: Vec<u8> = (0..200_000_u32).map(|n| (n % 251) as u8).collect();
        let v1 = folder.write("a.bin", &bytes, &Expected::Absent).unwrap();
        let v2 = folder
            .write_from(
                "b/b.bin",
                &mut bytes.as_slice(),
                bytes.len() as u64,
                &Expected::Absent,
            )
            .unwrap();
        assert_eq!(v1, v2);
        assert_eq!(fs::read(dir.path().join("b/b.bin")).unwrap(), bytes);
        assert!(!dir.path().join("b/b.bin.studio-tmp").exists());

        let v3 = folder
            .write_from("b/b.bin", &mut &b"new"[..], 3, &Expected::Version(v2))
            .unwrap();
        assert_eq!(v3, content_version(b"new"));
        let error = folder
            .write_from("b/b.bin", &mut &b"x"[..], 1, &Expected::Version(v1))
            .unwrap_err();
        assert_eq!(error.kind(), ConnectorErrorKind::Conflict);
        assert_eq!(fs::read(dir.path().join("b/b.bin")).unwrap(), b"new");
    }

    #[test]
    fn write_from_with_a_wrong_length_gives_io_and_leaves_no_file() {
        let dir = tempfile::tempdir().unwrap();
        let folder = LocalFolder::new(dir.path(), None);
        for (data, length) in [(&b"abc"[..], 10_u64), (&b"abcdef"[..], 3)] {
            let error = folder
                .write_from("a.bin", &mut { data }, length, &Expected::Absent)
                .unwrap_err();
            assert_eq!(error.kind(), ConnectorErrorKind::Io);
            assert!(!dir.path().join("a.bin").exists());
            assert!(!dir.path().join("a.bin.studio-tmp").exists());
        }
    }

    #[test]
    fn write_from_with_absent_gives_conflict_when_a_file_exists() {
        let dir = tempfile::tempdir().unwrap();
        let folder = LocalFolder::new(dir.path(), None);
        folder.write("a.bin", b"one", &Expected::Absent).unwrap();
        let error = folder
            .write_from("a.bin", &mut &b"two"[..], 3, &Expected::Absent)
            .unwrap_err();
        assert_eq!(error.kind(), ConnectorErrorKind::Conflict);
        assert_eq!(fs::read(dir.path().join("a.bin")).unwrap(), b"one");
        assert!(!dir.path().join("a.bin.studio-tmp").exists());
    }

    #[test]
    fn delete_removes_a_file_with_the_correct_stamp_and_refuses_other_cases() {
        let dir = tempfile::tempdir().unwrap();
        let folder = LocalFolder::new(dir.path(), None);
        let error = folder.delete("a.mp3", &Stamp::new("0-0")).unwrap_err();
        assert_eq!(error.kind(), ConnectorErrorKind::NotFound);

        folder.write("a.mp3", b"one", &Expected::Absent).unwrap();
        let stamp = folder.stat("a.mp3").unwrap().unwrap().stamp;
        let error = folder.delete("a.mp3", &Stamp::new("0-0")).unwrap_err();
        assert_eq!(error.kind(), ConnectorErrorKind::Conflict);
        assert!(dir.path().join("a.mp3").exists());
        assert_eq!(folder.stat("b.mp3").unwrap(), None);

        folder.delete("a.mp3", &stamp).unwrap();
        assert!(!dir.path().join("a.mp3").exists());
    }

    #[test]
    fn delete_removes_each_empty_folder_but_not_the_root() {
        let dir = tempfile::tempdir().unwrap();
        let folder = LocalFolder::new(dir.path(), None);
        folder
            .write("a/b/one.mp3", b"1", &Expected::Absent)
            .unwrap();
        folder.write("a/two.mp3", b"2", &Expected::Absent).unwrap();
        let stamp = folder.stat("a/b/one.mp3").unwrap().unwrap().stamp;
        folder.delete("a/b/one.mp3", &stamp).unwrap();
        assert!(!dir.path().join("a/b").exists());
        assert!(dir.path().join("a").exists());
        let stamp = folder.stat("a/two.mp3").unwrap().unwrap().stamp;
        folder.delete("a/two.mp3", &stamp).unwrap();
        assert!(!dir.path().join("a").exists());
        assert!(dir.path().exists());
    }

    #[test]
    fn a_path_out_of_the_folder_gives_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let folder = LocalFolder::new(dir.path().join("inner"), None);
        let error = folder
            .write("../escape.xml", b"x", &Expected::Absent)
            .unwrap_err();
        assert_eq!(error.kind(), ConnectorErrorKind::InvalidPath);
        assert!(!dir.path().join("escape.xml").exists());
    }

    #[cfg(unix)]
    #[test]
    fn unreadable_folders_do_not_stop_the_list() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let blocked = dir.path().join("blocked");
        std::fs::create_dir(&blocked).unwrap();
        std::fs::create_dir(dir.path().join("open")).unwrap();
        std::fs::write(dir.path().join("open/feed.xml"), b"feed").unwrap();
        std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o0)).unwrap();
        if std::fs::read_dir(&blocked).is_err() {
            let list = LocalFolder::new(dir.path(), None).list().unwrap();
            assert_eq!(list.skipped_folders, ["blocked"]);
            assert_eq!(list.skipped_folder_count, 1);
            assert_eq!(list.files[0].path, "open/feed.xml");
            assert!(LocalFolder::new(&blocked, None).list().is_err());
        }
        std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o700)).unwrap();
    }

    #[test]
    fn the_list_has_the_files_without_hidden_folders_and_with_a_depth_limit() {
        let dir = tempfile::tempdir().unwrap();
        let folder = LocalFolder::new(dir.path(), None);
        for path in [
            "b.xml",
            "album/feed.xml",
            ".git/config",
            "a/b/c/d/e/deep.xml",
            "a/b/c/d/e/f/too-deep.xml",
            "a/b/c/ok.xml",
        ] {
            folder.write(path, b"x", &Expected::Absent).unwrap();
        }
        let list = folder.list().unwrap();
        let paths: Vec<&str> = list.files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "a/b/c/d/e/deep.xml",
                "a/b/c/ok.xml",
                "album/feed.xml",
                "b.xml"
            ]
        );
        assert!(
            !paths.contains(&"a/b/c/d/e/f/too-deep.xml"),
            "ADR 0243 item 13: fix LocalFolder::list if the depth limit is wrong"
        );
        assert!(list.files.iter().all(|f| f.size == 1));
        assert!(list.truncated);
    }

    #[test]
    fn the_list_keeps_the_first_twenty_deep_folder_paths_and_the_full_count() {
        let owner =
            "ADR 0322 item 1: sort deep folders. Give the first 20 paths and the full count.";
        let dir = tempfile::tempdir().expect(owner);
        let host = LocalFolder::new(dir.path(), None);
        for index in (0..25).rev() {
            host.write(
                &format!("{index:02}/b/c/d/e/f/feed.xml"),
                b"x",
                &Expected::Absent,
            )
            .expect(owner);
        }
        let list = host.list().expect(owner);
        let expected: Vec<String> = (0..20)
            .map(|index| format!("{index:02}/b/c/d/e/f"))
            .collect();
        assert_eq!(list.deep_folders, expected, "{owner}");
        assert_eq!(list.deep_folder_count, 25, "{owner}");
        assert!(list.files.is_empty(), "{owner}");
    }
    #[test]
    fn the_list_reports_each_deep_folder_once() {
        let owner = "ADR 0322 item 1: record each deep folder one time in the local list. Do not count hidden folders.";
        let dir = tempfile::tempdir().expect(owner);
        let host = LocalFolder::new(dir.path(), None);
        for path in [
            ".hidden/a/b/c/d/e/hidden.xml",
            "a/.hidden/c/d/e/f/hidden.xml",
        ] {
            host.write(path, b"x", &Expected::Absent).expect(owner);
        }
        let hidden = host.list().expect(owner);
        assert_eq!(hidden.deep_folder_count, 0, "{owner}");
        assert!(hidden.deep_folders.is_empty(), "{owner}");
        for path in [
            "a/b/c/d/e/ok.xml",
            "a/b/c/d/e/f/first.xml",
            "a/b/c/d/e/f/second.xml",
        ] {
            host.write(path, b"x", &Expected::Absent).expect(owner);
        }
        let list = host.list().expect(owner);
        assert_eq!(list.deep_folders, ["a/b/c/d/e/f"], "{owner}");
        assert_eq!(list.deep_folder_count, 1, "{owner}");
        assert_eq!(
            list.files
                .iter()
                .map(|file| file.path.as_str())
                .collect::<Vec<_>>(),
            ["a/b/c/d/e/ok.xml"],
            "{owner}"
        );
        assert!(list.truncated, "{owner}");
        assert!(!list.file_limit_reached, "{owner}");
    }

    #[test]
    fn the_config_text_makes_the_same_connector() {
        let folder = LocalFolder::new("/srv/feeds", Some("https://example.com".into()));
        assert_eq!(LocalFolder::from_config(&folder.config()).unwrap(), folder);
        let inferred = LocalFolder::new("/srv/feeds", None)
            .with_inferred_base_url("https://example.com".into());
        assert_eq!(
            LocalFolder::from_config(&inferred.config()).unwrap(),
            inferred
        );
        let old = r#"{"root":"/srv/feeds","base_url":"https://example.com"}"#;
        assert_eq!(LocalFolder::from_config(old).unwrap(), folder);
    }

    /// Run a check of the shared suite on a new temporary folder.
    fn suite_check(check: fn(&dyn Fn() -> Box<dyn Connector>)) {
        let dirs = std::cell::RefCell::new(Vec::new());
        check(&|| {
            let dir = tempfile::tempdir().unwrap();
            let folder = LocalFolder::new(dir.path(), None);
            dirs.borrow_mut().push(dir);
            Box::new(folder)
        });
    }

    #[test]
    fn the_suite_runs_all_checks() {
        suite_check(suite::run_all);
    }

    #[test]
    fn suite_read_of_an_absent_file_gives_none() {
        suite_check(suite::read_of_an_absent_file_gives_none);
    }

    #[test]
    fn suite_write_then_read_gives_the_bytes_and_the_version() {
        suite_check(suite::write_then_read_gives_the_bytes_and_the_version);
    }

    #[test]
    fn suite_write_over_a_file_with_absent_is_a_conflict() {
        suite_check(suite::write_over_a_file_with_absent_is_a_conflict);
    }

    #[test]
    fn suite_write_with_an_old_version_is_a_conflict() {
        suite_check(suite::write_with_an_old_version_is_a_conflict);
    }

    #[test]
    fn suite_write_with_the_current_version_replaces_the_file() {
        suite_check(suite::write_with_the_current_version_replaces_the_file);
    }

    #[test]
    fn suite_write_from_gives_the_same_file_as_write() {
        suite_check(suite::write_from_gives_the_same_file_as_write);
    }

    #[test]
    fn suite_write_from_with_a_short_reader_writes_nothing() {
        suite_check(suite::write_from_with_a_short_reader_writes_nothing);
    }

    #[test]
    fn suite_stat_gives_the_size_and_a_new_stamp_after_a_change() {
        suite_check(suite::stat_gives_the_size_and_a_new_stamp_after_a_change);
    }

    #[test]
    fn suite_list_gives_each_file_in_path_sequence() {
        suite_check(suite::list_gives_each_file_in_path_sequence);
    }

    #[test]
    fn suite_delete_with_the_current_stamp_removes_the_file() {
        suite_check(suite::delete_with_the_current_stamp_removes_the_file);
    }

    #[test]
    fn suite_delete_of_the_last_file_in_a_folder_keeps_the_other_files() {
        suite_check(suite::delete_of_the_last_file_in_a_folder_keeps_the_other_files);
    }

    #[test]
    fn suite_delete_with_an_old_stamp_is_a_conflict() {
        suite_check(suite::delete_with_an_old_stamp_is_a_conflict);
    }

    #[test]
    fn suite_delete_of_an_absent_file_is_not_found() {
        suite_check(suite::delete_of_an_absent_file_is_not_found);
    }

    #[test]
    fn suite_a_path_out_of_the_host_is_invalid() {
        suite_check(suite::a_path_out_of_the_host_is_invalid);
    }

    #[test]
    fn suite_sha256_when_given_is_the_sha256_of_the_bytes() {
        suite_check(suite::sha256_when_given_is_the_sha256_of_the_bytes);
    }

    #[test]
    fn suite_set_redirect_without_the_ability_is_unsupported() {
        suite_check(suite::set_redirect_without_the_ability_is_unsupported);
    }

    #[test]
    fn suite_finish_keeps_each_change() {
        suite_check(suite::finish_keeps_each_change);
    }
}
