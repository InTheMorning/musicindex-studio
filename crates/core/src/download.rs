//! The download of a remote library file into the library (ADR 0204
//! items 6 to 12).
//!
//! A remote file has a row with `local` false. A download reads the bytes
//! from a connected host, or over HTTP, into a hidden partial file in the
//! release folder. [`finish`] then moves the bytes to the name of the
//! file and records them. The API keeps the queue (`studio-api`). This
//! module does the steps of one download. It never writes to a host.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::collection::{Collection, CollectionError, LibraryFile, LibraryFileId};
use crate::digest::sha256_file;
use crate::inventory::{self, Hosts, InventoryError};
use crate::library::{Library, file_stamp};
use crate::media::plain_address;
use crate::outside;
use crate::text::Message;
use crate::web::{FileTransfer, Web, WebError, WebErrorKind, check_free_space, write_with_space};

/// The default of each download limit setting, 2 GiB (ADR 0036 item 17).
pub const DEFAULT_LIMIT_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// The setting for the largest file that Studio downloads.
pub const MAX_FILE_SETTING: &str = "download_max_file_bytes";

/// The setting for the free space that a download leaves on the disk.
pub const MIN_FREE_SETTING: &str = "download_min_free_bytes";

/// The kind of a [`DownloadError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DownloadErrorKind {
    /// The file is larger than `download_max_file_bytes`.
    TooLarge,
    /// The download leaves less than `download_min_free_bytes` free.
    NoSpace,
    /// The file has no copy on a connected host and no address.
    NoSource,
    /// The caller stopped the download. The partial file stays.
    Stopped,
    /// The file system, a host or the network failed.
    Transfer,
    /// The collection database failed.
    Collection,
}

/// An error from a download function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadError {
    kind: DownloadErrorKind,
    message: Message,
}

impl DownloadError {
    fn new(kind: DownloadErrorKind, message: impl Into<Message>) -> Self {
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
    pub fn kind(&self) -> DownloadErrorKind {
        self.kind
    }
}

impl fmt::Display for DownloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message.fmt(f)
    }
}

impl std::error::Error for DownloadError {}

impl From<CollectionError> for DownloadError {
    fn from(error: CollectionError) -> Self {
        Self::new(DownloadErrorKind::Collection, error.message())
    }
}

impl From<InventoryError> for DownloadError {
    fn from(error: InventoryError) -> Self {
        Self::new(DownloadErrorKind::Transfer, error.message())
    }
}

impl From<WebError> for DownloadError {
    fn from(error: WebError) -> Self {
        let kind = match error.kind() {
            WebErrorKind::Stopped => DownloadErrorKind::Stopped,
            WebErrorKind::TooLarge => DownloadErrorKind::TooLarge,
            WebErrorKind::NoSpace => DownloadErrorKind::NoSpace,
            WebErrorKind::RecordVersion => DownloadErrorKind::Collection,
            _ => DownloadErrorKind::Transfer,
        };
        Self::new(kind, error.message())
    }
}

/// Where the bytes of a remote file come from (ADR 0204 item 8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// A file on a connected host. Studio reads it through the connector.
    Host {
        /// The host.
        connector_id: crate::collection::ConnectorId,
        /// The path of the file on the host.
        path: String,
    },
    /// An address. Studio reads it over HTTP.
    Web {
        /// The address.
        url: String,
    },
}

/// The connected file host that gives the address of a remote file, when
/// the host has no copy of the file (ADR 0231 item 15). The bytes are not
/// at the address, so no download can work. Gives `None` for a file in the
/// library, for a file with no address, for an address on no connected
/// file host, and for a file that has a copy on a host.
///
/// # Errors
///
/// Gives a [`DownloadError`] when the collection or a host fails.
pub fn gone_from_host(
    collection: &Collection,
    hosts: &Hosts,
    file: &LibraryFile,
) -> Result<Option<crate::collection::ConnectorId>, DownloadError> {
    let Some(connector_id) = host_of_address(collection, file)? else {
        return Ok(None);
    };
    Ok(inventory::copies(collection, hosts, file)?
        .is_empty()
        .then_some(connector_id))
}

/// The connected file host that gives the address of a remote file.
fn host_of_address(
    collection: &Collection,
    file: &LibraryFile,
) -> Result<Option<crate::collection::ConnectorId>, DownloadError> {
    let Some(url) = file.source_url.as_deref().filter(|_| !file.local) else {
        return Ok(None);
    };
    Ok(outside::host_for_address(&collection.connectors()?, url)
        .map(|(connector_id, _)| connector_id))
}

/// The source of a remote file: its first copy on a connected host, else
/// its `source_url`. Gives `None` when the file has neither, and when its
/// address is on a connected host that has no copy (ADR 0204 item 8, ADR
/// 0231 item 15).
///
/// # Errors
///
/// Gives a [`DownloadError`] when the collection or a host fails.
pub fn source_of(
    collection: &Collection,
    hosts: &Hosts,
    file: &LibraryFile,
) -> Result<Option<Source>, DownloadError> {
    if let Some(copy) = inventory::copies(collection, hosts, file)?
        .into_iter()
        .next()
    {
        return Ok(Some(Source::Host {
            connector_id: copy.connector_id,
            path: copy.path,
        }));
    }
    if host_of_address(collection, file)?.is_some() {
        return Ok(None);
    }
    Ok(file.source_url.as_deref().map(|url| Source::Web {
        url: plain_address(url).into_owned(),
    }))
}

/// The partial file of a download, a hidden file in the release folder
/// (ADR 0363 item 75). The collection records its name, so a stopped download
/// continues, and Studio never writes to a file of the user. A partial file of
/// a different source is removed. Gives the path and the recorded version.
///
/// # Errors
///
/// Gives a [`DownloadError`] when the collection fails.
pub fn part_path(
    collection: &Collection,
    library: &Library,
    folder: &str,
    file: LibraryFileId,
    source: &Source,
) -> Result<(PathBuf, Option<String>), DownloadError> {
    let source = match source {
        Source::Web { url } => url.clone(),
        Source::Host { connector_id, path } => format!("host {} {path}", connector_id.0),
    };
    if let Some(recorded) = collection.download_part(file)? {
        let part = library.path(folder, &recorded.name);
        if recorded.source == source {
            return Ok((part, recorded.version));
        }
        // A partial file that stays has a name that no later download uses.
        let _ = std::fs::remove_file(part);
    }
    let name = format!(".{}.part", uuid::Uuid::new_v4());
    collection.set_download_part(file, &name, &source)?;
    Ok((library.path(folder, &name), None))
}

/// Record the HTTP version of a partial file.
///
/// # Errors
///
/// Gives a [`WebError`] when the collection cannot record the version.
pub fn record_version(
    collection: &Collection,
    file: LibraryFileId,
    version: Option<&str>,
) -> Result<(), WebError> {
    collection
        .set_download_version(file, version)
        .map_err(|error| WebError::record_version(error.message()))
}

fn limit(collection: &Collection, key: &str) -> Result<u64, DownloadError> {
    match collection.setting(key)? {
        Some(value) => value.as_u64().ok_or_else(|| {
            DownloadError::new(
                DownloadErrorKind::Collection,
                format!("the {key} setting is not a number"),
            )
        }),
        None => Ok(DEFAULT_LIMIT_BYTES),
    }
}

/// The largest file that Studio downloads, from the setting.
///
/// # Errors
///
/// Gives a [`DownloadError`] when the setting is not a number.
pub fn max_file_bytes(collection: &Collection) -> Result<u64, DownloadError> {
    limit(collection, MAX_FILE_SETTING)
}

/// The free space that a download leaves on the disk, from the setting.
///
/// # Errors
///
/// Gives a [`DownloadError`] when the setting is not a number.
pub fn min_free_bytes(collection: &Collection) -> Result<u64, DownloadError> {
    limit(collection, MIN_FREE_SETTING)
}

/// Refuse a download of `size` bytes that breaks a limit (ADR 0204 item
/// 10). The message names the setting.
///
/// A size of 0 means that Studio does not know the size yet. Only the
/// transfer can then find a file that breaks a limit, so [`fetch`] examines
/// the two limits again.
///
/// # Errors
///
/// Gives [`DownloadErrorKind::TooLarge`] for a size more than
/// `download_max_file_bytes`. Gives [`DownloadErrorKind::NoSpace`] when
/// the disk of the library has less than `download_min_free_bytes` free
/// after the download.
pub fn check_limits(
    collection: &Collection,
    library: &Library,
    size: u64,
) -> Result<(), DownloadError> {
    let max = limit(collection, MAX_FILE_SETTING)?;
    if size > max {
        return Err(DownloadError::new(
            DownloadErrorKind::TooLarge,
            format!(
                "the file has {size} bytes, more than the {MAX_FILE_SETTING} setting of {max} bytes"
            ),
        ));
    }
    let min_free = min_free_bytes(collection)?;
    Ok(check_free_space(library.root(), size, min_free)?)
}

/// Read the bytes of `source` into `part` (ADR 0204 item 8). Gives the size
/// of the complete file.
///
/// A host source reads the whole file through its connector, and writes
/// `part` again from 0. A web source continues `part` with a range
/// request. `progress` and `stop` work as in [`Web::get_to_file`].
///
/// # Errors
///
/// Gives a [`DownloadError`] when the transfer fails, the file is larger
/// than `max_bytes`, the disk has too little free space, or `stop` is set.
pub fn fetch(
    hosts: &Hosts,
    web: &Web,
    source: &Source,
    part: &Path,
    transfer: FileTransfer<'_>,
) -> Result<u64, DownloadError> {
    if let Some(dir) = part.parent() {
        std::fs::create_dir_all(dir).map_err(|e| {
            DownloadError::new(
                DownloadErrorKind::Transfer,
                format!("{}: {e}", dir.display()),
            )
        })?;
    }
    match source {
        Source::Web { url } => Ok(web.get_to_file(url, part, transfer)?),
        Source::Host { connector_id, path } => {
            let FileTransfer {
                max_bytes,
                min_free_bytes,
                progress,
                ..
            } = transfer;
            let connector = hosts.get(*connector_id)?;
            let read = connector
                .read(path)
                .map_err(|e| DownloadError::new(DownloadErrorKind::Transfer, e.to_string()))?
                .ok_or_else(|| {
                    DownloadError::new(
                        DownloadErrorKind::Transfer,
                        format!("{path} is not on host {} any more", connector_id.0),
                    )
                })?;
            let size = read.bytes.len() as u64;
            if size > max_bytes {
                return Err(DownloadError::new(
                    DownloadErrorKind::TooLarge,
                    format!("{path} has {size} bytes, more than {max_bytes} bytes"),
                ));
            }
            check_free_space(part.parent().unwrap_or(part), size, min_free_bytes)?;
            let mut file = std::fs::File::create(part).map_err(|e| {
                DownloadError::new(
                    DownloadErrorKind::Transfer,
                    format!("{}: {e}", part.display()),
                )
            })?;
            write_with_space(&mut file, part, &read.bytes, min_free_bytes)?;
            progress(size, Some(size));
            Ok(size)
        }
    }
}

/// The size and the SHA-256 of a complete partial file.
///
/// The caller does not keep the workspace lock during this read, because
/// a large file takes some seconds to read.
///
/// # Errors
///
/// Gives a [`DownloadError`] when the read fails.
pub fn hash_part(part: &Path) -> Result<PartFacts, DownloadError> {
    let io_error = |e: std::io::Error| {
        DownloadError::new(
            DownloadErrorKind::Transfer,
            format!("{}: {e}", part.display()),
        )
    };
    let size = std::fs::metadata(part).map_err(io_error)?.len();
    let sha256 = sha256_file(part).map_err(io_error)?;
    Ok(PartFacts { size, sha256 })
}

/// The size and the SHA-256 of a complete partial file, from
/// [`hash_part`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartFacts {
    /// The size, in bytes.
    pub size: u64,
    /// The SHA-256, as hexadecimal text.
    pub sha256: String,
}

/// Move `part` to the name of `file` in its release folder, record the
/// size and the SHA-256 from [`hash_part`] and the stamp, and remove the
/// download record (ADR 0204 item 11).
///
/// # Errors
///
/// Gives a [`DownloadError`] when the feed has no release folder, the
/// rename fails, or the collection fails.
pub fn finish(
    collection: &Collection,
    library: &Library,
    file: &LibraryFile,
    part: &Path,
    facts: &PartFacts,
) -> Result<(), DownloadError> {
    let io_error = |path: &Path, e: std::io::Error| {
        DownloadError::new(
            DownloadErrorKind::Transfer,
            format!("{}: {e}", path.display()),
        )
    };
    let row = collection.feed(file.feed_id)?;
    let folder = row.folder.as_deref().ok_or_else(|| {
        DownloadError::new(
            DownloadErrorKind::Transfer,
            format!("feed {} has no release folder", file.feed_id.0),
        )
    })?;
    let target = library.path(folder, &file.path);
    std::fs::rename(part, &target).map_err(|e| io_error(&target, e))?;
    let stamp = file_stamp(&target);
    collection.set_library_file_local(file.id, facts.size, &facts.sha256, stamp.as_deref())?;
    collection.remove_download(file.id)?;
    collection.remove_download_part(file.id)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collection::{ConnectorId, FeedId};
    use crate::connector::LocalFolder;
    use crate::digest::sha256_hex;
    use crate::testing::TestServer;
    use serde_json::json;
    use std::sync::atomic::AtomicBool;

    struct Setup {
        _dir: tempfile::TempDir,
        collection: Collection,
        library: Library,
        feed: FeedId,
    }

    fn setup() -> Setup {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(dir.path().join("library")).unwrap();
        let mut collection = Collection::open_in_memory().unwrap();
        let feed = collection.add_feed(None, None).unwrap();
        collection.set_feed_folder(feed, "album").unwrap();
        Setup {
            _dir: dir,
            collection,
            library,
            feed,
        }
    }

    fn remote(s: &Setup, name: &str, url: Option<&str>) -> LibraryFile {
        let id = s
            .collection
            .add_library_file(s.feed, name, 0, None, "audio/mpeg", false, url, None)
            .unwrap();
        s.collection.library_file(id).unwrap()
    }

    #[test]
    fn the_source_is_a_copy_on_a_connected_host_else_the_address() {
        let s = setup();
        let host_dir = tempfile::tempdir().unwrap();
        std::fs::write(host_dir.path().join("a.mp3"), b"bytes").unwrap();
        let connector = s
            .collection
            .add_connector("local", "host", "{}", None)
            .unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(
            connector,
            Box::new(LocalFolder::new(
                host_dir.path(),
                Some("https://cdn.example".to_owned()),
            )),
        );
        inventory::scan(&s.collection, &hosts, connector).unwrap();

        let file = remote(&s, "a.mp3", Some("https://cdn.example/a.mp3"));
        assert_eq!(
            source_of(&s.collection, &hosts, &file).unwrap(),
            Some(Source::Host {
                connector_id: connector,
                path: "a.mp3".to_owned()
            })
        );
        let other = remote(&s, "b.mp3", Some("https://other.example/b.mp3"));
        assert_eq!(
            source_of(&s.collection, &hosts, &other).unwrap(),
            Some(Source::Web {
                url: "https://other.example/b.mp3".to_owned()
            })
        );
        let none = remote(&s, "c.mp3", None);
        assert_eq!(source_of(&s.collection, &hosts, &none).unwrap(), None);
    }

    #[test]
    fn an_address_on_a_connected_host_with_no_copy_has_no_source() {
        let s = setup();
        let host_dir = tempfile::tempdir().unwrap();
        std::fs::write(host_dir.path().join("a.mp3"), b"bytes").unwrap();
        let folder = LocalFolder::new(host_dir.path(), Some("https://cdn.example".to_owned()));
        let connector = s
            .collection
            .add_connector("local", "host", &folder.config(), None)
            .unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(connector, Box::new(folder));
        inventory::scan(&s.collection, &hosts, connector).unwrap();

        let gone = remote(&s, "gone.mp3", Some("https://cdn.example/gone.mp3"));
        assert_eq!(
            source_of(&s.collection, &hosts, &gone).unwrap(),
            None,
            "ADR 0231 item 15: an address on a connected host with no copy has no source."
        );
        assert_eq!(
            gone_from_host(&s.collection, &hosts, &gone).unwrap(),
            Some(connector)
        );
        let there = remote(&s, "a.mp3", Some("https://cdn.example/a.mp3"));
        assert_eq!(
            source_of(&s.collection, &hosts, &there).unwrap(),
            Some(Source::Host {
                connector_id: connector,
                path: "a.mp3".to_owned()
            })
        );
        assert_eq!(gone_from_host(&s.collection, &hosts, &there).unwrap(), None);
        let web = remote(&s, "b.mp3", Some("https://other.example/b.mp3"));
        assert_eq!(
            source_of(&s.collection, &hosts, &web).unwrap(),
            Some(Source::Web {
                url: "https://other.example/b.mp3".to_owned()
            })
        );
        assert_eq!(gone_from_host(&s.collection, &hosts, &web).unwrap(), None);
    }

    #[test]
    fn the_limits_refuse_a_large_file_and_a_full_disk_and_name_the_setting() {
        let s = setup();
        s.collection
            .set_setting(MAX_FILE_SETTING, &json!(1000))
            .unwrap();
        check_limits(&s.collection, &s.library, 1000).unwrap();
        let error = check_limits(&s.collection, &s.library, 1001).unwrap_err();
        assert_eq!(error.kind(), DownloadErrorKind::TooLarge);
        assert!(error.to_string().contains(MAX_FILE_SETTING));

        s.collection
            .set_setting(MIN_FREE_SETTING, &json!(u64::MAX))
            .unwrap();
        let error = check_limits(&s.collection, &s.library, 10).unwrap_err();
        assert_eq!(error.kind(), DownloadErrorKind::NoSpace);
        assert!(error.to_string().contains(MIN_FREE_SETTING));
    }

    #[test]
    fn a_host_source_downloads_through_the_connector_and_finish_records_the_file() {
        let s = setup();
        let host_dir = tempfile::tempdir().unwrap();
        std::fs::write(host_dir.path().join("a.mp3"), b"audio bytes").unwrap();
        let connector = ConnectorId(1);
        let mut hosts = Hosts::new();
        hosts.insert(connector, Box::new(LocalFolder::new(host_dir.path(), None)));
        let file = remote(&s, "a.mp3", None);
        s.collection.queue_download(file.id).unwrap();
        let source = Source::Host {
            connector_id: connector,
            path: "a.mp3".to_owned(),
        };
        let (part, version) =
            part_path(&s.collection, &s.library, "album", file.id, &source).unwrap();
        let size = fetch(
            &hosts,
            &Web::new(),
            &source,
            &part,
            FileTransfer {
                max_bytes: u64::MAX,
                min_free_bytes: 0,
                version: version.as_deref(),
                record_version: &mut |version| record_version(&s.collection, file.id, version),
                progress: &mut |_, _| {},
                stop: &AtomicBool::new(false),
            },
        )
        .unwrap();
        assert_eq!(size, 11);

        finish(
            &s.collection,
            &s.library,
            &file,
            &part,
            &hash_part(&part).unwrap(),
        )
        .unwrap();
        let row = s.collection.library_file(file.id).unwrap();
        assert!(row.local);
        assert_eq!(row.size, 11);
        assert_eq!(row.sha256, Some(sha256_hex(&[b"audio bytes"])));
        assert!(row.stamp.is_some());
        assert_eq!(s.collection.downloads().unwrap(), Vec::new());
        assert!(!part.exists());
        assert_eq!(
            std::fs::read(s.library.path("album", "a.mp3")).unwrap(),
            b"audio bytes"
        );
    }

    #[test]
    fn a_transfer_with_no_known_size_keeps_the_free_space() {
        let rule = "Finding 262, ADR 0363 item 77. Examine the free space in fetch.";
        let s = setup();
        let host_dir = tempfile::tempdir().unwrap();
        std::fs::write(host_dir.path().join("a.mp3"), b"audio bytes").unwrap();
        let connector = ConnectorId(1);
        let mut hosts = Hosts::new();
        hosts.insert(connector, Box::new(LocalFolder::new(host_dir.path(), None)));
        let server = TestServer::start(Vec::new());
        server.set("/a.mp3", 200, vec![3; 5000]);
        for source in [
            Source::Host {
                connector_id: connector,
                path: "a.mp3".to_owned(),
            },
            Source::Web {
                url: server.url("/a.mp3"),
            },
        ] {
            let part = s.library.path("album", "a.part");
            let error = fetch(
                &hosts,
                &Web::new(),
                &source,
                &part,
                FileTransfer {
                    max_bytes: u64::MAX,
                    min_free_bytes: u64::MAX,
                    version: None,
                    record_version: &mut |_| Ok(()),
                    progress: &mut |_, _| {},
                    stop: &AtomicBool::new(false),
                },
            )
            .expect_err(rule);
            assert_eq!(error.kind(), DownloadErrorKind::NoSpace, "{rule}");
            assert!(error.to_string().contains(MIN_FREE_SETTING), "{rule}");
            let written = std::fs::metadata(&part).map_or(0, |m| m.len());
            assert_eq!(written, 0, "{rule}");
        }
    }

    #[test]
    fn a_partial_file_has_a_recorded_name_that_no_user_file_has() {
        let rule = "Finding 256, ADR 0363 item 75. Take the partial file from part_path.";
        let s = setup();
        let file = remote(&s, "a.mp3", None);
        let user_file = s.library.path("album", ".a.mp3.part");
        std::fs::create_dir_all(user_file.parent().unwrap()).unwrap();
        std::fs::write(&user_file, b"user").unwrap();
        let web = |url: &str| Source::Web {
            url: url.to_owned(),
        };
        let part = |source: Source| {
            part_path(&s.collection, &s.library, "album", file.id, &source).unwrap()
        };

        let (first, _) = part(web("https://x.example/a.mp3"));
        record_version(&s.collection, file.id, Some("\"first\"")).unwrap();
        assert_ne!(first, user_file, "{rule}");
        std::fs::write(&first, b"some").unwrap();
        s.collection.queue_download(file.id).unwrap();
        s.collection.remove_download(file.id).unwrap();
        assert_eq!(
            part(web("https://x.example/a.mp3")),
            (first.clone(), Some("\"first\"".to_owned())),
            "Finding 259. Keep the version for the same source."
        );

        let (second, version) = part(web("https://x.example/b.mp3"));
        assert_eq!(
            version, None,
            "Finding 259. Clear the version for a new source."
        );
        assert_ne!(second, first, "{rule}");
        assert!(!first.exists(), "{rule}");
        assert_eq!(std::fs::read(&user_file).unwrap(), b"user", "{rule}");
    }

    #[test]
    fn a_web_source_downloads_over_http() {
        let s = setup();
        let server = TestServer::start(Vec::new());
        server.set("/a.mp3", 200, vec![3; 5000]);
        let file = remote(&s, "a.mp3", None);
        let source = Source::Web {
            url: server.url("/a.mp3"),
        };
        let (part, version) =
            part_path(&s.collection, &s.library, "album", file.id, &source).unwrap();
        let size = fetch(
            &Hosts::new(),
            &Web::new(),
            &source,
            &part,
            FileTransfer {
                max_bytes: u64::MAX,
                min_free_bytes: 0,
                version: version.as_deref(),
                record_version: &mut |version| record_version(&s.collection, file.id, version),
                progress: &mut |_, _| {},
                stop: &AtomicBool::new(false),
            },
        )
        .unwrap();
        assert_eq!(size, 5000);
    }
}
