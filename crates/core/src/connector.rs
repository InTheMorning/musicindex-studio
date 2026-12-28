//! Connectors: read and write the files of one host type (ADR 0006, ADR 0015).

mod blossom;
mod blossom_http;
mod local;
mod nsite;
pub(crate) mod relay;
mod s3;
mod sftp;
mod sftp_wire;
#[cfg(any(test, feature = "testing"))]
pub mod suite;

use std::fmt;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

pub use blossom::BlossomHost;
pub use local::{CopiedFolder, FolderMovePlan, LocalFolder};
pub use nsite::{ManifestRef, NsiteHost, RelayState, SiteState};
pub use relay::{KeyLists, key_lists};
pub use s3::{S3Bucket, S3Config, S3Credentials, S3UrlStyle};
pub use sftp::{SftpConfig, SftpCredentials, SftpHost, SftpLogin};

use crate::collection::ConnectorRow;
use crate::net::NetPolicy;
use crate::nostr_events;
use crate::text::Message;
use crate::vault::OpenVault;
use zeroize::Zeroizing;

/// A version marker of a file on a host. Each connector selects its form:
/// a content hash, an ETag or a commit ID.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(transparent)]
pub struct Version(String);

impl Version {
    /// Make a version marker from its text.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }

    /// The text of the marker.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The state that a write expects the file on the host to have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expected {
    /// The file does not exist.
    Absent,
    /// The file has this version.
    Version(Version),
}

/// A file and its version, as a connector read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRead {
    /// The bytes of the file.
    pub bytes: Vec<u8>,
    /// The version marker of the file.
    pub version: Version,
    /// The file host's modification time, in Unix seconds, when available.
    pub last_modified: Option<i64>,
}

/// The limits of a file list (ADR 0019 item 3 and ADR 0243 item 13).
pub const LIST_MAX_DEPTH: usize = 6;
/// The maximum number of files in a list (ADR 0019 item 3 and ADR 0243 item 13).
pub const LIST_MAX_FILES: usize = 5000;
/// The maximum number of deep folder paths in a list (ADR 0322 item 1).
pub const LIST_MAX_DEEP_FOLDERS: usize = 20;

/// A change marker of a file that a list gives with no read of the file,
/// for example the size and the modification time, or an `ETag`. Two
/// different stamps of one path mean that the file changed (ADR 0036
/// item 6).
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(transparent)]
pub struct Stamp(String);

impl Stamp {
    /// Make a stamp from its text.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }

    /// The stamp as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One file of a host list, with the facts that need no read of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedFile {
    /// The relative path, with `/` between segments.
    pub path: String,
    /// The size of the file, in bytes.
    pub size: u64,
    /// The change marker of the file.
    pub stamp: Stamp,
}

/// The maximum number of bytes in a bounded connector read.
pub const READ_LIMIT_BYTES: u64 = 1024 * 1024 * 1024;

/// The files of a host, relative to the connector root.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FileList {
    /// The files, in the sorted sequence of their paths.
    pub files: Vec<ListedFile>,
    /// True when a limit stopped the list before the end.
    pub truncated: bool,
    /// True when the file count limit stopped the list (ADR 0243 item 15).
    pub file_limit_reached: bool,
    /// The first deep folder paths, in the sorted sequence (ADR 0322 item 1).
    pub deep_folders: Vec<String>,
    /// The number of different deep folders (ADR 0322 item 1).
    pub deep_folder_count: usize,
    /// The first unreadable folder paths, in sorted sequence.
    pub skipped_folders: Vec<String>,
    /// The number of unreadable folders.
    pub skipped_folder_count: usize,
}

impl FileList {
    fn with_skipped_folders(mut self, paths: std::collections::BTreeSet<String>) -> Self {
        self.skipped_folder_count = paths.len();
        self.skipped_folders = paths.into_iter().take(LIST_MAX_DEEP_FOLDERS).collect();
        self
    }

    fn with_deep_folders(mut self, paths: std::collections::BTreeSet<String>) -> Self {
        self.deep_folder_count = paths.len();
        self.deep_folders = paths.into_iter().take(LIST_MAX_DEEP_FOLDERS).collect();
        self
    }
}

/// The kind of a [`ConnectorError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConnectorErrorKind {
    /// The file on the host does not have the expected version.
    Conflict,
    /// A different file is at the path of a linked feed before its first write.
    HostPathHasOtherFile,
    /// A linked feed uses this path for its first write.
    HostPathOfFeed,
    /// The file on the host does not exist.
    NotFound,
    /// The path is not a relative path in the connector.
    InvalidPath,
    /// The connector configuration is not valid, or the kind is not known.
    InvalidConfig,
    /// A file or network operation failed.
    Io,
    /// The connector cannot do this operation.
    Unsupported,
    /// The host refused the credentials.
    Unauthorized,
    /// The host refused the operation on this path, after a correct login.
    PermissionDenied,
    /// The connector needs a secret from the vault, and the vault is locked.
    VaultLocked,
    /// The open vault does not have the key of this file host.
    HostKeyMissing,
    /// Studio cannot connect to the host.
    Unavailable,
    /// The host does not refuse a conditional write that is not correct.
    NoConditions,
    /// The network policy refused the address of the host (ADR 0057).
    NotPublic,
    /// The write needs an event that the user did not sign.
    SignatureMissing,
    /// A public address gave an answer with an HTTP status that is not a
    /// success (ADR 0360 item 16). The message names the address and the
    /// status.
    PublicAddressStatus,
}

/// An error from a connector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectorError {
    kind: ConnectorErrorKind,
    message: Message,
    field: Option<&'static str>,
}

impl ConnectorError {
    /// Make an error. The message must hold no secret.
    #[must_use]
    pub fn new(kind: ConnectorErrorKind, message: impl Into<Message>) -> Self {
        Self {
            kind,
            message: message.into(),
            field: None,
        }
    }

    /// The same error with the form field that it is about.
    #[must_use]
    pub fn with_field(mut self, field: &'static str) -> Self {
        self.field = Some(field);
        self
    }

    /// The form field that the error is about.
    #[must_use]
    pub fn field(&self) -> Option<&'static str> {
        self.field
    }

    /// The message, with the text that the UI shows when it has one.
    #[must_use]
    pub fn message(&self) -> Message {
        self.message.clone()
    }

    /// The kind of the error.
    #[must_use]
    pub fn kind(&self) -> ConnectorErrorKind {
        self.kind
    }
}

impl fmt::Display for ConnectorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message.fmt(f)
    }
}

impl std::error::Error for ConnectorError {}

/// One file that a write puts on a host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedWrite {
    /// The path on the host.
    pub path: String,
    /// The SHA-256 of the bytes, as lowercase hexadecimal.
    pub sha256: String,
    /// The size of the file, in bytes.
    pub size: u64,
}

/// One file that a write deletes from a host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedDelete {
    /// The path on the host.
    pub path: String,
    /// The SHA-256 of the file, when Studio knows it.
    pub sha256: Option<String>,
}

/// The changes of one write on one host.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HostChanges {
    /// The files that the write puts on the host.
    pub writes: Vec<PlannedWrite>,
    /// The files that the write deletes from the host.
    pub deletes: Vec<PlannedDelete>,
}

/// An event that a write signs (ADR 0050 item 4).
#[derive(Debug, Clone)]
pub struct PlannedEvent {
    /// The event, with no signature.
    pub event: nostr::prelude::UnsignedEvent,
    /// True for a host with "My signer": the user signs the event.
    pub user_signs: bool,
}

/// The record of a blob that a host keeps (ADR 0050 item 6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptBlob {
    /// The path of the file on the host.
    pub path: String,
    /// The SHA-256 of the blob, as lowercase hexadecimal.
    pub sha256: String,
    /// The size of the blob, in bytes.
    pub size: u64,
}

/// The connector kind of the temporary area of a server (ADR 0122 items 9
/// and 10). The area is a folder in the user folder, with no public address.
pub const TEMPORARY_KIND: &str = "temporary";
/// The connector kind for a file host that needs uploads by hand (ADR 0293).
pub const MANUAL_KIND: &str = "manual";

/// A file host where the person uploads each file (ADR 0293 item 1).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ManualHostConfig {
    /// True when replacing a file keeps its public address.
    pub keeps_address_on_replace: bool,
    /// True when the site keeps the folder and file names (ADR 0339 item 8).
    #[serde(default)]
    pub keeps_names: bool,
    /// The public address of the folder, when known.
    #[serde(default)]
    pub base_url: Option<String>,
    /// The desktop folder for files that the person uploads.
    #[serde(default)]
    pub root: Option<std::path::PathBuf>,
}

/// A connector for a file host that the person updates by hand.
#[derive(Debug, Clone)]
pub struct ManualHost {
    config: ManualHostConfig,
    verified: Option<VerifiedManualWrite>,
    reads: PublicFeedReads,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct VerifiedManualWrite {
    path: String,
    live: Option<FileRead>,
    sha256: String,
}

impl ManualHost {
    /// Make a manual file host with `config`.
    #[must_use]
    pub const fn new(config: ManualHostConfig) -> Self {
        Self {
            config,
            verified: None,
            reads: PublicFeedReads {
                web: None,
                feeds: Vec::new(),
            },
        }
    }

    /// Give the connector the reads of `reads`: a read of a path with a
    /// known public address reads that address (ADR 0293 item 2).
    #[must_use]
    pub fn reading(mut self, reads: PublicFeedReads) -> Self {
        self.reads = reads;
        self
    }

    /// Make a connector that verifies one approved manual feed write.
    #[must_use]
    pub fn verified(
        mut self,
        path: impl Into<String>,
        live: Option<FileRead>,
        sha256: impl Into<String>,
    ) -> Self {
        self.verified = Some(VerifiedManualWrite {
            path: path.into(),
            live,
            sha256: sha256.into(),
        });
        self
    }

    /// The connector kind.
    pub const KIND: &'static str = MANUAL_KIND;

    /// The configuration as JSON.
    ///
    /// # Panics
    ///
    /// Panics only if JSON serialization fails.
    #[must_use]
    pub fn config(&self) -> String {
        serde_json::to_string(&self.config).expect("manual host config serializes")
    }

    /// Read a manual host configuration.
    ///
    /// # Errors
    ///
    /// Gives `InvalidConfig` when the configuration is not valid.
    pub fn from_config(config: &str) -> Result<Self, ConnectorError> {
        let config = serde_json::from_str(config).map_err(|_| {
            ConnectorError::new(
                ConnectorErrorKind::InvalidConfig,
                "the manual file host configuration is not valid",
            )
        })?;
        Ok(Self::new(config))
    }
}

impl Connector for ManualHost {
    fn test_host(
        &self,
        test: &mut crate::host_test::HostTest,
        web: &crate::web::Web,
        input: crate::host_test::TestInput<'_>,
    ) {
        if let Some(root) = &self.config.root {
            test.folder(self, root, false, web, input.file);
        }
    }

    /// A verified write gives its snapshot. Each other read reads the known
    /// public address of the path. A path with no known address has no file
    /// yet, because Studio knows each address that the person pasted
    /// (ADR 0293 items 2 and 20).
    fn read(&self, path: &str) -> Result<Option<FileRead>, ConnectorError> {
        if let Some(verified) = self.verified.as_ref().filter(|v| v.path == path) {
            return Ok(verified.live.clone());
        }
        self.reads
            .address(path)
            .map(|address| PublicFeedReads::read(self.reads.web.as_ref(), address))
            .transpose()
    }

    fn write(
        &self,
        path: &str,
        bytes: &[u8],
        _expected: &Expected,
    ) -> Result<Version, ConnectorError> {
        let Some(verified) = &self.verified else {
            return Err(manual_unsupported());
        };
        if verified.path != path || crate::digest::sha256_hex(&[bytes]) != verified.sha256 {
            return Err(manual_unsupported());
        }
        Ok(crate::digest::content_version(bytes))
    }

    fn public_url(&self, path: &str) -> Option<String> {
        if !self.config.keeps_names || relative_path(path).is_err() {
            return None;
        }
        let base = self
            .config
            .base_url
            .as_deref()
            .filter(|base| !base.trim().is_empty())?;
        Some(format!(
            "{}/{}",
            base.trim_end_matches('/'),
            crate::web::url_path(path)
        ))
    }

    fn list(&self) -> Result<FileList, ConnectorError> {
        Err(manual_unsupported())
    }

    fn stat(&self, _path: &str) -> Result<Option<ListedFile>, ConnectorError> {
        Err(manual_unsupported())
    }

    fn delete(&self, _path: &str, _expected: &Stamp) -> Result<(), ConnectorError> {
        Err(manual_unsupported())
    }

    fn is_manual(&self) -> bool {
        true
    }

    fn keeps_file_names(&self) -> bool {
        self.config.keeps_names
    }
}

fn manual_unsupported() -> ConnectorError {
    ConnectorError::new(
        ConnectorErrorKind::Unsupported,
        "the manual file host does not support this operation",
    )
}

/// True when a row is a temporary area whose files the server removed
/// (ADR 0122 item 10). The config holds the time of the expiry as
/// `expired_at`.
#[must_use]
pub fn is_expired_temporary(row: &ConnectorRow) -> bool {
    row.kind == TEMPORARY_KIND
        && serde_json::from_str::<serde_json::Value>(&row.config)
            .is_ok_and(|config| config.get("expired_at").is_some())
}

/// True when a row is a temporary area that the person keeps as a file host
/// (ADR 0360 item 9). The server then does not delete its files after 7 days.
#[must_use]
pub fn is_kept_temporary(row: &ConnectorRow) -> bool {
    row.kind == TEMPORARY_KIND
        && serde_json::from_str::<serde_json::Value>(&row.config)
            .is_ok_and(|config| config["kept"].as_bool() == Some(true))
}

/// What a connector gets from Studio when it is made.
#[derive(Debug, Default)]
pub struct HostEnv<'a> {
    /// The open vault, or `None` when the vault is locked.
    pub vault: Option<&'a OpenVault>,
    /// The blob records that the collection keeps for the host.
    pub blobs: Vec<KeptBlob>,
    /// The events that the user signed for the write.
    pub signing: nostr_events::Signing,
    /// The rule for the addresses that the connector connects to
    /// (ADR 0057).
    pub policy: NetPolicy,
    /// The folder of the temporary area. `None` on the desktop, where the
    /// kind `temporary` is not available (ADR 0122 item 1).
    pub temporary_root: Option<PathBuf>,
    /// Public feed reads for a manual file host or a temporary area.
    pub public_reads: PublicFeedReads,
}

/// The web client and the public addresses that the connector reads.
///
/// A manual file host reads known feed addresses (ADR 0293 item 2).
/// A temporary area can read a linked feed from its public address (ADR 0360 item 11).
#[derive(Debug, Clone, Default)]
pub struct PublicFeedReads {
    /// The web client.
    pub web: Option<crate::web::Web>,
    /// The feeds that the connector can read from public addresses.
    pub feeds: Vec<PublicFeedRead>,
}

/// The file path, public address and known identity of one feed.
#[derive(Debug, Clone)]
pub struct PublicFeedRead {
    /// The path of the feed file on the host.
    pub path: String,
    /// The public address of the feed.
    pub address: String,
    /// The GUID from the last read. Only a temporary area uses this value.
    pub guid: Option<String>,
}

impl PublicFeedReads {
    fn address(&self, path: &str) -> Option<&str> {
        self.feeds
            .iter()
            .find(|feed| feed.path == path)
            .map(|feed| feed.address.as_str())
    }

    fn read(web: Option<&crate::web::Web>, address: &str) -> Result<FileRead, ConnectorError> {
        let web = web.ok_or_else(manual_unsupported)?;
        let file = crate::outside::read_hosted_file(web, address).map_err(|error| {
            // ADR 0360 items 16 and 17: an answer with an HTTP status is not
            // a host that does not answer.
            if error.kind() == crate::web::WebErrorKind::Status {
                ConnectorError::new(ConnectorErrorKind::PublicAddressStatus, error.message())
            } else {
                ConnectorError::new(
                    ConnectorErrorKind::Unavailable,
                    format!("Studio could not read {address}"),
                )
            }
        })?;
        Ok(FileRead {
            version: crate::digest::content_version(&file.bytes),
            bytes: file.bytes,
            last_modified: file.last_modified,
        })
    }
}

/// Read and write the files of one host.
///
/// The functions block. The server calls them from a blocking task
/// (ADR 0015).
pub trait Connector {
    /// Add the checks for this file host to the test list.
    fn test_host(
        &self,
        _test: &mut crate::host_test::HostTest,
        _web: &crate::web::Web,
        _input: crate::host_test::TestInput<'_>,
    ) {
    }

    /// True when the host keeps the folder and file names.
    fn keeps_file_names(&self) -> bool {
        true
    }

    /// True when this connector uses the manual upload flow (ADR 0293).
    fn is_manual(&self) -> bool {
        false
    }
    /// Read a file. Gives `None` when the file does not exist.
    ///
    /// # Errors
    ///
    /// Gives a [`ConnectorError`] when the path is not valid or the read fails.
    fn read(&self, path: &str) -> Result<Option<FileRead>, ConnectorError>;

    /// Write a file only when the file on the host is as `expected`.
    /// Gives the new version marker.
    ///
    /// # Errors
    ///
    /// Gives [`ConnectorErrorKind::Conflict`] when the file on the host is
    /// not as `expected`. The file then does not change.
    fn write(
        &self,
        path: &str,
        bytes: &[u8],
        expected: &Expected,
    ) -> Result<Version, ConnectorError>;

    /// Write the bytes of `reader` only when the file on the host is as
    /// `expected`. Gives the new version marker. The function reads
    /// `length` bytes, so a large file does not fill the memory.
    ///
    /// The default reads the bytes into memory and calls
    /// [`Connector::write`]. A connector that can stream replaces it.
    ///
    /// # Errors
    ///
    /// Gives [`ConnectorErrorKind::Io`] when the reader gives fewer or more
    /// than `length` bytes. Gives [`ConnectorErrorKind::Conflict`] when the
    /// file on the host is not as `expected`. The file then does not change.
    fn write_from(
        &self,
        path: &str,
        reader: &mut dyn Read,
        length: u64,
        expected: &Expected,
    ) -> Result<Version, ConnectorError> {
        let mut bytes = Vec::new();
        reader
            .take(length.saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(|e| ConnectorError::new(ConnectorErrorKind::Io, e.to_string()))?;
        if bytes.len() as u64 != length {
            return Err(length_error(path, length));
        }
        self.write(path, &bytes, expected)
    }

    /// The SHA-256 of a file as lowercase hexadecimal, when the host gives
    /// it with no read of the file. The default gives `None`.
    ///
    /// # Errors
    ///
    /// Gives a [`ConnectorError`] when the path is not valid or the host
    /// fails.
    fn sha256(&self, path: &str) -> Result<Option<String>, ConnectorError> {
        let _ = path;
        Ok(None)
    }

    /// The public URL of a file, when the connector knows it.
    fn public_url(&self, path: &str) -> Option<String>;

    /// Publish the changes of the write step that just ended. The default
    /// does nothing, because most connectors publish in `write`.
    ///
    /// # Errors
    ///
    /// Gives a [`ConnectorError`] when the publication fails.
    fn finish(&self) -> Result<(), ConnectorError> {
        Ok(())
    }

    /// The events that a write with these changes signs. The default gives
    /// an empty list.
    ///
    /// # Errors
    ///
    /// Gives a [`ConnectorError`] when the connector cannot plan the events.
    fn plan_events(
        &self,
        changes: &HostChanges,
        plan_time: u64,
    ) -> Result<Vec<PlannedEvent>, ConnectorError> {
        let _ = (changes, plan_time);
        Ok(Vec::new())
    }

    /// The public address of a file that is not on the host yet. The
    /// default gives [`Connector::public_url`].
    fn planned_url(&self, path: &str, sha256: Option<&str>) -> Option<String> {
        let _ = sha256;
        self.public_url(path)
    }

    /// The blob records that the collection keeps for the host. The
    /// default gives `None`: the collection keeps no record.
    fn kept_blobs(&self) -> Option<Vec<KeptBlob>> {
        None
    }

    /// List the files of the host, with the limits [`LIST_MAX_DEPTH`] and
    /// [`LIST_MAX_FILES`]. Hidden folders are not in the list (ADR 0019 item 3 and ADR 0243 item 13).
    ///
    /// # Errors
    ///
    /// Gives a [`ConnectorError`] when the list fails.
    fn list(&self) -> Result<FileList, ConnectorError>;

    /// The size and the stamp of one file, with no read of the file.
    /// Gives `None` when the file does not exist (ADR 0036 item 6).
    ///
    /// # Errors
    ///
    /// Gives a [`ConnectorError`] when the path is not valid or the host
    /// fails.
    fn stat(&self, path: &str) -> Result<Option<ListedFile>, ConnectorError>;

    /// A different file is at the path where a feed waits for its first
    /// copy (ADR 0360 item 11). The feed does not use that file. The check
    /// makes no request to a host outside the computer.
    fn holds_other_file(&self, _path: &str) -> bool {
        false
    }

    /// Delete a file only when the file on the host has the expected
    /// stamp. Studio reads the stamp from its inventory, so it does not
    /// delete a file that changed after the scan (ADR 0036 item 16).
    ///
    /// The local and the SFTP connector then remove the folder of the file
    /// when it is empty, and each empty parent folder below the root of the
    /// host. They stop at the first folder that has content and never remove
    /// the root. A failure to remove a folder does not change the result
    /// (ADR 0229 items 8 to 11). Other connectors have no folders to remove.
    ///
    /// # Errors
    ///
    /// Gives [`ConnectorErrorKind::Conflict`] when the file on the host has
    /// a different stamp, and [`ConnectorErrorKind::NotFound`] when the
    /// file does not exist.
    fn delete(&self, path: &str, expected: &Stamp) -> Result<(), ConnectorError>;

    /// True when the connector can make an HTTP 301 redirect from a path
    /// to a URL (ADR 0204 item 17).
    fn can_redirect(&self) -> bool {
        false
    }

    /// Make an HTTP 301 redirect from `path` to `to_url`.
    ///
    /// # Errors
    ///
    /// Gives [`ConnectorErrorKind::Unsupported`] when the connector cannot
    /// make a redirect.
    fn set_redirect(&self, path: &str, to_url: &str) -> Result<(), ConnectorError> {
        let _ = (path, to_url);
        Err(ConnectorError::new(
            ConnectorErrorKind::Unsupported,
            "the connector cannot make a redirect",
        ))
    }
}

/// The error for a reader that gives a different number of bytes than its
/// length.
pub(crate) fn length_error(path: &str, length: u64) -> ConnectorError {
    ConnectorError::new(
        ConnectorErrorKind::Io,
        format!("the data for {path} does not have the length {length}"),
    )
}

/// The secret of a connector row, from the open vault.
///
/// # Errors
///
/// Gives [`ConnectorErrorKind::VaultLocked`] when the row has a secret and
/// the vault is locked. Gives [`ConnectorErrorKind::HostKeyMissing`] when the
/// vault does not have the secret. The messages hold no secret.
fn secret_of(
    row: &ConnectorRow,
    vault: Option<&OpenVault>,
) -> Result<Option<Zeroizing<Vec<u8>>>, ConnectorError> {
    let Some(secret_ref) = row.secret_ref.as_deref() else {
        return Ok(None);
    };
    let Some(vault) = vault else {
        return Err(ConnectorError::new(
            ConnectorErrorKind::VaultLocked,
            "the vault is locked",
        ));
    };
    match vault.get(secret_ref) {
        Ok(Some(secret)) => Ok(Some(secret)),
        Ok(None) => Err(ConnectorError::new(
            ConnectorErrorKind::HostKeyMissing,
            format!(
                "Studio does not have the key of the file host {:?}.",
                row.name
            ),
        )),
        Err(_) => Err(ConnectorError::new(
            ConnectorErrorKind::InvalidConfig,
            "the vault cannot open the secret of the connector",
        )),
    }
}

/// Read the vault keys of nsite and Blossom rows.
///
/// Rows with no available vault key give no key.
#[must_use]
pub fn vault_keys(rows: &[ConnectorRow], vault: Option<&OpenVault>) -> Vec<::nostr::prelude::Keys> {
    #[derive(serde::Deserialize)]
    struct Secret {
        secret_key: String,
    }
    rows.iter()
        .filter_map(|row| {
            if !matches!(row.kind.as_str(), "nsite" | "blossom") {
                return None;
            }
            let config: serde_json::Value = serde_json::from_str(&row.config).ok()?;
            if config.get("signing").and_then(serde_json::Value::as_str) != Some("vault") {
                return None;
            }
            let bytes = secret_of(row, vault).ok()??;
            let secret: Secret = serde_json::from_slice(&bytes).ok()?;
            nostr_events::parse_secret_key(&Zeroizing::new(secret.secret_key)).ok()
        })
        .collect()
}

/// The newest manifest of the site of an nsite row on each relay of the
/// row.
///
/// # Errors
///
/// Gives `InvalidConfig` when the row is not an nsite row or its
/// configuration is not valid. Gives the errors of [`from_row`] for the
/// secret. A relay that does not answer has its error in its
/// [`RelayState`].
pub fn nsite_site_state(
    row: &ConnectorRow,
    vault: Option<&OpenVault>,
    policy: &NetPolicy,
) -> Result<SiteState, ConnectorError> {
    if row.kind != NsiteHost::KIND {
        return Err(ConnectorError::new(
            ConnectorErrorKind::InvalidConfig,
            "only an nsite host has a site state",
        ));
    }
    let secret = secret_of(row, vault)?;
    NsiteHost::from_config(
        &row.config,
        secret.as_deref().map(Vec::as_slice),
        nostr_events::Signing::default(),
    )?
    .with_policy(policy)
    .site_state()
}

/// Send `HEAD /<64 zeros>` to each Blossom server (ADR 0048 item 10). A
/// server that answers has the correct address. A `404` is a correct
/// answer.
///
/// # Errors
///
/// Gives `Unavailable` when a server does not connect. Gives `NotPublic`
/// when the policy refuses a server. Gives the error of a server that
/// answers with an error status.
pub fn check_blossom_servers(servers: &[String], policy: &NetPolicy) -> Result<(), ConnectorError> {
    let zeros = "0".repeat(64);
    for server in servers {
        blossom_http::head(policy, server.trim().trim_end_matches('/'), &zeros)?;
    }
    Ok(())
}

/// Make the connector of a collection row.
///
/// The vault gives the secret of a connector that needs one.
///
/// # Errors
///
/// Gives [`ConnectorErrorKind::InvalidConfig`] when the kind is not known or
/// the configuration is not valid. Gives [`ConnectorErrorKind::VaultLocked`]
/// when the row has a secret and the vault is locked.
/// Gives [`ConnectorErrorKind::HostKeyMissing`] when the open vault has no key for the host.
pub fn from_row(
    row: &ConnectorRow,
    vault: Option<&OpenVault>,
    policy: &NetPolicy,
) -> Result<Box<dyn Connector>, ConnectorError> {
    from_row_in(
        row,
        &HostEnv {
            vault,
            blobs: Vec::new(),
            signing: nostr_events::Signing::default(),
            policy: policy.clone(),
            temporary_root: None,
            public_reads: PublicFeedReads::default(),
        },
    )
}

/// Make the connector of a collection row, with its host environment.
///
/// # Errors
///
/// Gives the errors of [`from_row`].
pub fn from_row_in(
    row: &ConnectorRow,
    env: &HostEnv<'_>,
) -> Result<Box<dyn Connector>, ConnectorError> {
    if row.kind == MANUAL_KIND {
        if row.secret_ref.is_some() {
            return Err(ConnectorError::new(
                ConnectorErrorKind::InvalidConfig,
                "a manual file host cannot have a secret",
            ));
        }
        return Ok(Box::new(
            ManualHost::from_config(&row.config)?.reading(env.public_reads.clone()),
        ));
    }
    // The local folder kind ignores the secret. A remote kind uses it.
    let secret = secret_of(row, env.vault)?;
    match row.kind.as_str() {
        LocalFolder::KIND => Ok(Box::new(LocalFolder::from_config(&row.config)?)),
        S3Bucket::KIND => {
            let secret = secret.ok_or_else(|| {
                ConnectorError::new(
                    ConnectorErrorKind::InvalidConfig,
                    "the S3 connector needs a secret",
                )
            })?;
            Ok(Box::new(
                S3Bucket::from_config(&row.config, &secret)?.with_policy(&env.policy),
            ))
        }
        SftpHost::KIND => Ok(Box::new(
            SftpHost::from_config(&row.config, secret.as_deref().map(Vec::as_slice))?
                .with_policy(&env.policy),
        )),
        BlossomHost::KIND => Ok(Box::new(
            BlossomHost::from_config(
                &row.config,
                secret.as_deref().map(Vec::as_slice),
                env.blobs.clone(),
                env.signing.clone(),
            )?
            .with_policy(&env.policy),
        )),
        NsiteHost::KIND => Ok(Box::new(
            NsiteHost::from_config(
                &row.config,
                secret.as_deref().map(Vec::as_slice),
                env.signing.clone(),
            )?
            .with_policy(&env.policy),
        )),
        TEMPORARY_KIND => {
            // The config holds no path, so the area stays in its folder
            // (ADR 0122 item 1).
            let root = env.temporary_root.clone().ok_or_else(|| {
                ConnectorError::new(
                    ConnectorErrorKind::InvalidConfig,
                    "the temporary area is only on a server",
                )
            })?;
            let config: serde_json::Value = serde_json::from_str(&row.config).unwrap_or_default();
            let base = config["base_url"]
                .as_str()
                .filter(|url| !url.is_empty())
                .map(str::to_owned);
            Ok(Box::new(
                LocalFolder::new(root, base).with_first_copies(env.public_reads.clone()),
            ))
        }
        other => Err(ConnectorError::new(
            ConnectorErrorKind::InvalidConfig,
            format!("the connector kind {other:?} is not known"),
        )),
    }
}

/// Check that `path` is a relative path that stays in its root.
///
/// The function accepts only normal path segments: no root, no prefix, no
/// `.` and no `..`.
pub(crate) fn relative_path(path: &str) -> Result<PathBuf, ConnectorError> {
    let invalid = || {
        ConnectorError::new(
            ConnectorErrorKind::InvalidPath,
            format!("the path {path:?} is not a relative path in the connector"),
        )
    };
    if path.is_empty() || path.contains('\\') {
        return Err(invalid());
    }
    let parsed = Path::new(path);
    if !parsed
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
    {
        return Err(invalid());
    }
    Ok(parsed.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(secret_ref: Option<&str>) -> ConnectorRow {
        ConnectorRow {
            id: crate::collection::ConnectorId(1),
            kind: LocalFolder::KIND.to_owned(),
            name: "Home".to_owned(),
            config: "{}".to_owned(),
            secret_ref: secret_ref.map(str::to_owned),
        }
    }

    #[test]
    fn secret_of_gives_each_result_of_the_four_cases() {
        let mut vault = OpenVault::create("correct horse battery staple 2026").unwrap();
        vault.put("host-1", b"s3cret").unwrap();

        assert!(secret_of(&row(None), None).unwrap().is_none());
        assert!(secret_of(&row(None), Some(&vault)).unwrap().is_none());

        let error = secret_of(&row(Some("host-1")), None).unwrap_err();
        assert_eq!(error.kind(), ConnectorErrorKind::VaultLocked);
        assert_eq!(error.to_string(), "the vault is locked");

        let error = secret_of(&row(Some("other")), Some(&vault)).unwrap_err();
        assert_eq!(error.kind(), ConnectorErrorKind::HostKeyMissing);
        assert!(error.to_string().contains("Home"));

        let secret = secret_of(&row(Some("host-1")), Some(&vault))
            .unwrap()
            .unwrap();
        assert_eq!(secret.as_slice(), b"s3cret");
    }

    fn nsite_row(relays: &[String]) -> ConnectorRow {
        let keys = nostr_events::parse_secret_key(&"01".repeat(32)).unwrap();
        ConnectorRow {
            id: crate::collection::ConnectorId(1),
            kind: NsiteHost::KIND.to_owned(),
            name: "Site".to_owned(),
            config: serde_json::json!({
                "public_key": keys.public_key().to_hex(),
                "d": "album",
                "relays": relays,
                "servers": ["http://127.0.0.1:1"],
                "signing": "signer",
            })
            .to_string(),
            secret_ref: None,
        }
    }

    #[test]
    fn nsite_site_state_gives_the_state_of_each_relay() {
        use crate::testing::relay::TestRelay;
        let (one, two) = (TestRelay::start(), TestRelay::start());
        let state =
            nsite_site_state(&nsite_row(&[one.url(), two.url()]), None, &NetPolicy::Open).unwrap();
        assert_eq!(state.relays.len(), 2);
        assert!(state.consistent);
        assert_eq!(state.relays[0].address, one.url());
        assert_eq!(state.relays[0].newest, Ok(None));
    }

    #[test]
    fn nsite_site_state_refuses_a_row_of_another_kind() {
        let error = nsite_site_state(&row(None), None, &NetPolicy::Open).unwrap_err();
        assert_eq!(error.kind(), ConnectorErrorKind::InvalidConfig);
    }

    #[test]
    fn the_policy_public_refuses_a_blossom_server_on_loopback() {
        let server = crate::testing::blossom::TestBlossom::start();
        let error = check_blossom_servers(&[server.url()], &NetPolicy::public()).unwrap_err();
        assert_eq!(error.kind(), ConnectorErrorKind::NotPublic);
        assert_eq!(
            error.to_string(),
            "Studio on a server cannot connect to 127.0.0.1, because it is not a public address."
        );
    }

    #[test]
    fn check_blossom_servers_accepts_a_404_and_refuses_a_missing_server() {
        use crate::testing::blossom::TestBlossom;
        let server = TestBlossom::start();
        check_blossom_servers(&[server.url()], &NetPolicy::Open).unwrap();
        let address = format!("http://{}", crate::testing::dead_address());
        let error = check_blossom_servers(&[address], &NetPolicy::Open).unwrap_err();
        assert_eq!(error.kind(), ConnectorErrorKind::Unavailable);
    }

    #[test]
    fn from_row_refuses_a_row_with_a_secret_and_a_locked_vault() {
        let error = from_row(&row(Some("host-1")), None, &NetPolicy::Open)
            .err()
            .unwrap();
        assert_eq!(error.kind(), ConnectorErrorKind::VaultLocked);
    }

    #[test]
    fn a_manual_file_host_has_no_secret_and_refuses_file_operations() {
        let row = ConnectorRow {
            id: crate::collection::ConnectorId(2),
            kind: MANUAL_KIND.to_owned(),
            name: "Manual".to_owned(),
            config: ManualHost::new(ManualHostConfig {
                keeps_address_on_replace: false,
                ..ManualHostConfig::default()
            })
            .config(),
            secret_ref: None,
        };
        let host = from_row(&row, None, &NetPolicy::Open).unwrap();
        assert!(
            host.is_manual(),
            "ADR 0293 item 1: the manual row must create a manual connector. Fix from_row_in."
        );
        assert_eq!(
            host.public_url("feed.xml"),
            None,
            "ADR 0293 item 1: a manual connector has no public URL. Fix ManualHost::public_url."
        );
        assert_eq!(
            host.read("feed.xml").unwrap(),
            None,
            "ADR 0293 item 2: Studio reads a manual host only at a known public address, so a path with no known address has no file yet. Fix ManualHost::read."
        );
        assert_eq!(
            host.list().unwrap_err().kind(),
            ConnectorErrorKind::Unsupported,
            "ADR 0293 item 2: a manual host list must be unsupported; fix ManualHost::list."
        );
        assert_eq!(
            host.write("feed.xml", b"<rss/>", &Expected::Absent)
                .unwrap_err()
                .kind(),
            ConnectorErrorKind::Unsupported,
            "ADR 0293 item 2: a manual host write must be unsupported; fix ManualHost::write."
        );
        assert_eq!(
            host.delete("feed.xml", &Stamp::new("stamp"))
                .unwrap_err()
                .kind(),
            ConnectorErrorKind::Unsupported,
            "ADR 0293 item 2: a manual host delete must be unsupported; fix ManualHost::delete."
        );
    }

    #[test]
    fn a_verified_manual_host_reads_its_live_file_and_accepts_only_approved_bytes() {
        let bytes = b"<rss/>".to_vec();
        let sha256 = crate::digest::sha256_hex(&[&bytes]);
        let live = FileRead {
            version: crate::digest::content_version(&bytes),
            bytes: bytes.clone(),
            last_modified: None,
        };
        let host = ManualHost::new(ManualHostConfig {
            keeps_address_on_replace: false,
            ..ManualHostConfig::default()
        })
        .verified("feed.xml", Some(live.clone()), sha256);
        assert_eq!(
            host.read("feed.xml").unwrap(),
            Some(live),
            "ADR 0293 item 20: the verified connector must read the checked live file. Return its snapshot."
        );
        assert_eq!(
            host.write("feed.xml", &bytes, &Expected::Absent).unwrap(),
            crate::digest::content_version(&bytes),
            "ADR 0293 item 20: the verified connector must accept the approved bytes. Return their version."
        );
        assert_eq!(
            host.write("other.xml", &bytes, &Expected::Absent)
                .unwrap_err()
                .kind(),
            ConnectorErrorKind::Unsupported,
            "ADR 0293 item 20: the verified connector must refuse a different path. Check the feed path."
        );
        assert_eq!(
            host.write("feed.xml", b"<rss>other</rss>", &Expected::Absent)
                .unwrap_err()
                .kind(),
            ConnectorErrorKind::Unsupported,
            "ADR 0293 item 20: the verified connector must refuse different bytes. Check the approved SHA-256."
        );
    }

    #[test]
    fn a_manual_file_host_rejects_a_secret() {
        let row = ConnectorRow {
            id: crate::collection::ConnectorId(2),
            kind: MANUAL_KIND.to_owned(),
            name: "Manual".to_owned(),
            config: "{\"keeps_address_on_replace\":false}".to_owned(),
            secret_ref: Some("secret".to_owned()),
        };
        let error = from_row(&row, None, &NetPolicy::Open).err().unwrap();
        assert_eq!(
            error.kind(),
            ConnectorErrorKind::InvalidConfig,
            "ADR 0293 item 2: a manual host cannot have a secret; fix from_row_in."
        );
    }

    fn temporary_row(config: &str) -> ConnectorRow {
        ConnectorRow {
            id: crate::collection::ConnectorId(3),
            kind: TEMPORARY_KIND.to_owned(),
            name: "Temporary area".to_owned(),
            config: config.to_owned(),
            secret_ref: None,
        }
    }

    #[test]
    fn a_temporary_area_needs_a_folder_from_the_server() {
        let error = from_row_in(&temporary_row("{}"), &HostEnv::default())
            .err()
            .unwrap();
        assert_eq!(error.kind(), ConnectorErrorKind::InvalidConfig);
        assert_eq!(error.to_string(), "the temporary area is only on a server");
    }

    #[test]
    fn a_temporary_area_ignores_a_path_in_its_config() {
        let folder = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let env = HostEnv {
            temporary_root: Some(folder.path().to_path_buf()),
            ..HostEnv::default()
        };
        let config = serde_json::json!({
            "root": other.path().to_str().unwrap(),
            "expired_at": 5,
        })
        .to_string();
        let host = from_row_in(&temporary_row(&config), &env).unwrap();
        host.write("a.xml", b"<rss/>", &Expected::Absent).unwrap();
        assert!(folder.path().join("a.xml").exists());
        assert!(!other.path().join("a.xml").exists());
        assert_eq!(host.public_url("a.xml"), None);
    }

    #[test]
    fn relative_path_accepts_only_normal_segments() {
        assert!(relative_path("feeds/album.xml").is_ok());
        for bad in [
            "",
            "/etc/passwd",
            "../x.xml",
            "a/../../x.xml",
            "./a.xml",
            "a\\b.xml",
        ] {
            assert_eq!(
                relative_path(bad).unwrap_err().kind(),
                ConnectorErrorKind::InvalidPath,
                "{bad}"
            );
        }
    }
}
