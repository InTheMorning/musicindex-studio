//! Read public files over HTTP and HTTPS (ADR 0020).
//!
//! The desktop shell reads the addresses that its own user gives. The
//! server shell uses the policy `Public`, so that a client refuses each
//! address in a private network, also after a redirect (ADR 0057).

use std::borrow::Cow;
use std::fmt;
use std::fmt::Write as _;
use std::io::{Read, Write as _};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ureq::ResponseExt;

use crate::download::MIN_FREE_SETTING;
use crate::net::{self, NetPolicy};
use crate::pipeline::{AddressCheck, PipelineError, PipelineErrorKind};
use crate::text::{self, Message, Value};

/// The kind of a [`WebError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WebErrorKind {
    /// The address is not an `http` or `https` address.
    InvalidAddress,
    /// The server answered with a status that is not 200.
    Status,
    /// The file is larger than the limit.
    TooLarge,
    /// The transfer leaves less than `download_min_free_bytes` free.
    NoSpace,
    /// The Music Index answer is larger than its fixed limit.
    IndexAnswerTooLarge,
    /// The connection or the transfer failed.
    Network,
    /// The response has a `Content-Type` that is not an image type
    /// (ADR 0025).
    NotImage,
    /// The caller asked to stop the transfer. The partial file stays.
    Stopped,
    /// Studio could not record the version of the partial file.
    RecordVersion,
    /// The policy refused the address of the host or of a redirect
    /// (ADR 0057).
    NotPublic,
    /// The answer of the server cannot decode (ADR 0151 item 7).
    Decode,
}

/// An error from [`Web`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebError {
    kind: WebErrorKind,
    status: Option<u16>,
    message: Message,
    body: Vec<u8>,
}

impl WebError {
    fn new(kind: WebErrorKind, message: impl Into<Message>) -> Self {
        Self {
            kind,
            status: None,
            message: message.into(),
            body: Vec::new(),
        }
    }

    fn http_status(url: &str, status: u16) -> Self {
        Self {
            kind: WebErrorKind::Status,
            status: Some(status),
            message: text::message(
                "error-address-status",
                &[
                    ("url", Value::Text(url)),
                    ("status", Value::Text(&status.to_string())),
                ],
            ),
            body: Vec::new(),
        }
    }

    pub(crate) fn for_index(mut self) -> Self {
        if self.kind == WebErrorKind::TooLarge {
            self.kind = WebErrorKind::IndexAnswerTooLarge;
        }
        self
    }

    /// An answer that cannot decode (ADR 0151 item 7).
    pub(crate) fn decode(message: impl Into<Message>) -> Self {
        Self::new(WebErrorKind::Decode, message)
    }

    /// An error when Studio cannot record the version of a partial file.
    pub fn record_version(message: impl Into<Message>) -> Self {
        Self::new(WebErrorKind::RecordVersion, message)
    }

    /// The message, with the text that the UI shows when it has one.
    #[must_use]
    pub fn message(&self) -> Message {
        self.message.clone()
    }

    /// The kind of the error.
    #[must_use]
    pub fn kind(&self) -> WebErrorKind {
        self.kind
    }

    /// The HTTP status, for [`WebErrorKind::Status`].
    #[must_use]
    pub fn status(&self) -> Option<u16> {
        self.status
    }

    /// The first bytes of the body of a 404 answer of [`Web::get`], or
    /// empty. A caller can read the reason of a 404 from it.
    #[must_use]
    pub fn body(&self) -> &[u8] {
        &self.body
    }
}

impl fmt::Display for WebError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message.fmt(f)
    }
}

impl std::error::Error for WebError {}

/// The facts of a file that [`Web::hash_file`] read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HashedFile {
    /// The number of bytes.
    pub size: u64,
    /// The SHA-256 of the bytes, as lowercase hexadecimal.
    pub sha256: String,
    /// The media type of the answer, when the host gives one.
    pub media_type: Option<String>,
}

/// A file that [`Web::get`] read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebFile {
    /// The address after each redirect.
    pub final_url: String,
    /// The time of the Last-Modified header, in Unix seconds.
    pub last_modified: Option<i64>,
    /// The bytes of the file.
    pub bytes: Vec<u8>,
}

/// An HTTP client with a time limit and a user agent.
#[derive(Debug, Clone)]
pub struct Web {
    agent: ureq::Agent,
    /// The client for [`Web::get_to_file`]. It has no time limit for the
    /// whole transfer, because a large file takes minutes. Each read has a
    /// limit, so a server that sends nothing more cannot stop Studio.
    transfer: ureq::Agent,
    /// The client for [`Web::server_date`]. It has a limit of 5 seconds and
    /// follows no redirect (ADR 0127 item 13).
    probe: ureq::Agent,
}

impl Default for Web {
    fn default() -> Self {
        Self::new()
    }
}

impl Web {
    /// Make a client with the policy `Open`. Each request has a time limit
    /// of 20 seconds and a maximum of 5 redirects.
    #[must_use]
    pub fn new() -> Self {
        Self::with_policy(&NetPolicy::Open)
    }

    /// Make a client that follows `policy`. With `Public`, the client
    /// refuses each address that is not public, also the address of a
    /// redirect, and it uses no proxy from the environment (ADR 0057).
    #[must_use]
    pub fn with_policy(policy: &NetPolicy) -> Self {
        Self::with_read_limit(policy, TRANSFER_READ_LIMIT)
    }

    fn with_read_limit(policy: &NetPolicy, read_limit: Duration) -> Self {
        let config = ureq::Agent::config_builder()
            .proxy(net::proxy(policy))
            .timeout_global(Some(Duration::from_secs(20)))
            .http_status_as_error(false)
            .max_redirects(5)
            .user_agent(net::USER_AGENT)
            .build();
        let transfer = ureq::Agent::config_builder()
            .proxy(net::proxy(policy))
            .timeout_connect(Some(Duration::from_secs(20)))
            .timeout_recv_response(Some(Duration::from_secs(20)))
            .timeout_per_read(Some(read_limit))
            .http_status_as_error(false)
            .max_redirects(5)
            .user_agent(net::USER_AGENT)
            .build();
        let probe = ureq::Agent::config_builder()
            .proxy(net::proxy(policy))
            .timeout_global(Some(Duration::from_secs(PROBE_SECONDS)))
            .http_status_as_error(false)
            .max_redirects(0)
            .max_redirects_will_error(false)
            .user_agent(net::USER_AGENT)
            .build();
        Self {
            agent: net::agent(config, policy),
            transfer: net::agent(transfer, policy),
            probe: net::agent(probe, policy),
        }
    }

    /// Read a file of `limit` bytes or less.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] for an address that is not `http` or `https`, a
    /// status that is not 200, a file that is too large, or a network
    /// failure.
    pub fn get(&self, url: &str, limit: u64) -> Result<WebFile, WebError> {
        self.get_with_query(url, &[], limit)
    }

    /// Read a file, with query parameters that the client encodes.
    ///
    /// # Errors
    ///
    /// The same as [`Web::get`].
    pub fn get_with_query(
        &self,
        url: &str,
        query: &[(&str, &str)],
        limit: u64,
    ) -> Result<WebFile, WebError> {
        let lower = url.trim().to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) {
            return Err(WebError::new(
                WebErrorKind::InvalidAddress,
                text::message("error-address-not-http", &[("url", Value::Text(url))]),
            ));
        }
        let sent = sent_address(url);
        let mut request = self.agent.get(sent.as_ref());
        for (key, value) in query {
            request = request.query(*key, *value);
        }
        let mut response = request.call().map_err(|e| network_error(url, &e))?;
        let status = response.status().as_u16();
        if status != 200 {
            // A 404 can name its reason in the body. Other statuses keep none.
            let body = if status == 404 {
                response
                    .body_mut()
                    .with_config()
                    .limit(NOT_FOUND_BODY_BYTES)
                    .read_to_vec()
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            return Err(WebError {
                kind: WebErrorKind::Status,
                status: Some(status),
                message: text::message(
                    "error-address-status",
                    &[
                        ("url", Value::Text(url)),
                        ("status", Value::Text(&status.to_string())),
                    ],
                ),
                body,
            });
        }
        // With no redirect, the file has the address as its source gives it.
        let final_url = response.get_uri().to_string();
        let final_url = if final_url == sent {
            url.trim().to_owned()
        } else {
            final_url
        };
        let last_modified = response
            .headers()
            .get("last-modified")
            .and_then(|value| value.to_str().ok())
            .and_then(crate::datetime::parse_rfc2822)
            .map(|time| time.seconds);
        let bytes = response
            .body_mut()
            .with_config()
            .limit(limit)
            .read_to_vec()
            .map_err(|e| match e {
                ureq::Error::BodyExceedsLimit(_) => WebError::new(
                    WebErrorKind::TooLarge,
                    format!("{url} is larger than {limit} bytes"),
                ),
                other => WebError::new(WebErrorKind::Network, format!("{url}: {other}")),
            })?;
        Ok(WebFile {
            final_url,
            last_modified,
            bytes,
        })
    }
}

/// The longest wait for the next bytes of a large file.
const TRANSFER_READ_LIMIT: Duration = Duration::from_secs(60);

/// The most bytes of the body of a 404 answer that [`WebError::body`] keeps.
const NOT_FOUND_BODY_BYTES: u64 = 16 * 1024;

/// The time limit in seconds of [`Web::server_date`] (ADR 0127 item 13).
const PROBE_SECONDS: u64 = 5;

impl Web {
    /// Ask a server for its `Date` header with one `HEAD` request.
    ///
    /// The request follows no redirect, and it has a limit of 5 seconds. The
    /// function reads `Date` at each status, because each answer has the
    /// time of the server (ADR 0127 item 7). Gives `None` for an address
    /// that is not `http` or `https`, a failed request, or an answer with no
    /// `Date` header. The second value is the `Age` header in seconds, or 0.
    #[must_use]
    pub fn server_date(&self, url: &str) -> Option<(String, i64)> {
        let lower = url.trim().to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) {
            return None;
        }
        let response = self.probe.head(sent_address(url).as_ref()).call().ok()?;
        let age = header(&response, "age")
            .and_then(|value| value.trim().parse::<u32>().ok())
            .map_or(0, i64::from);
        Some((header(&response, "date")?, age))
    }
}

/// The limit on the size of an image that [`Web::get_image`] reads
/// (ADR 0025, ADR 0032 item 13).
pub const MAX_IMAGE_BYTES: u64 = 10 * 1024 * 1024;

/// An image that [`Web::get_image`] read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebImage {
    /// The bytes of the image.
    pub bytes: Vec<u8>,
    /// The media type, such as `image/png`, with no parameter.
    pub media_type: String,
}

impl Web {
    /// Read an image of [`MAX_IMAGE_BYTES`] or less (ADR 0025).
    ///
    /// The function follows each redirect of the agent, and reads the
    /// response only when its `Content-Type` is an image type.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] for an address that is not `http` or `https`, a
    /// status that is not 200, a response with no image media type, a file
    /// that is too large, or a network failure.
    pub fn get_image(&self, url: &str) -> Result<WebImage, WebError> {
        let lower = url.trim().to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) {
            return Err(WebError::new(
                WebErrorKind::InvalidAddress,
                text::message("error-address-not-http", &[("url", Value::Text(url))]),
            ));
        }
        let mut response = self
            .agent
            .get(sent_address(url).as_ref())
            .call()
            .map_err(|e| network_error(url, &e))?;
        let status = response.status().as_u16();
        if status != 200 {
            return Err(WebError {
                kind: WebErrorKind::Status,
                status: Some(status),
                message: text::message(
                    "error-address-status",
                    &[
                        ("url", Value::Text(url)),
                        ("status", Value::Text(&status.to_string())),
                    ],
                ),
                body: Vec::new(),
            });
        }
        let media_type = header(&response, "content-type")
            .as_deref()
            .and_then(media_type)
            .filter(|m| m.starts_with("image/"))
            .ok_or_else(|| {
                WebError::new(
                    WebErrorKind::NotImage,
                    text::message("error-address-not-image", &[("url", Value::Text(url))]),
                )
            })?;
        let bytes = response
            .body_mut()
            .with_config()
            .limit(MAX_IMAGE_BYTES)
            .read_to_vec()
            .map_err(|e| match e {
                ureq::Error::BodyExceedsLimit(_) => WebError::new(
                    WebErrorKind::TooLarge,
                    format!("{url} is larger than {MAX_IMAGE_BYTES} bytes"),
                ),
                other => WebError::new(WebErrorKind::Network, format!("{url}: {other}")),
            })?;
        Ok(WebImage { bytes, media_type })
    }
}

/// The size and the media type of a file, as its host gives them
/// (ADR 0023 item 5).
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize)]
pub struct MediaFacts {
    /// The size in bytes, or `None` when the host does not give it.
    pub length: Option<u64>,
    /// The media type without parameters, such as `audio/mpeg`, or `None`.
    pub media_type: Option<String>,
}

impl AddressCheck for Web {
    fn check(&self, url: &str) -> Result<(), String> {
        self.media_facts(url)
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    fn check_public_address(&self, url: &str) -> Result<(), PipelineError> {
        // ADR 0360 items 16 and 17: only an answer with an HTTP status gets
        // the kind for a status. Each other failure keeps the kind and the
        // text of the check from before that decision.
        self.media_facts(url).map(|_| ()).map_err(|error| {
            if error.kind() == WebErrorKind::Status {
                PipelineError::new(PipelineErrorKind::PublicAddressStatus, error.message())
            } else {
                PipelineError::new(
                    PipelineErrorKind::NotReachable,
                    format!("{url} does not pass: {error}"),
                )
            }
        })
    }
}

impl Web {
    /// Ask the host of a file for its size and its media type, and do not
    /// read the file.
    ///
    /// The function sends a `HEAD` request. When the response has no
    /// length, it sends a `GET` with `Range: bytes=0-0` and reads the total
    /// size from `Content-Range` (ADR 0023 item 5).
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] for an address that is not `http` or `https`, a
    /// status that is not a success, or a network failure.
    pub fn media_facts(&self, url: &str) -> Result<MediaFacts, WebError> {
        let lower = url.trim().to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) {
            return Err(WebError::new(
                WebErrorKind::InvalidAddress,
                text::message("error-address-not-http", &[("url", Value::Text(url))]),
            ));
        }
        let response = self
            .agent
            .head(sent_address(url).as_ref())
            .call()
            .map_err(|e| network_error(url, &e))?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(WebError::http_status(url, status));
        }
        let mut facts = MediaFacts {
            length: header(&response, "content-length").and_then(|v| v.parse().ok()),
            media_type: header(&response, "content-type")
                .as_deref()
                .and_then(media_type),
        };
        if facts.length.is_none() {
            let ranged = self
                .agent
                .get(sent_address(url).as_ref())
                .header("Range", "bytes=0-0")
                .call()
                .map_err(|e| network_error(url, &e))?;
            // A host can answer `HEAD` with a success and no length, and then
            // refuse the file. Status 416 is the answer for an empty file.
            let status = ranged.status().as_u16();
            if !(200..300).contains(&status) && status != 416 {
                return Err(WebError::http_status(url, status));
            }
            facts.length = header(&ranged, "content-range").and_then(|v| {
                v.rsplit_once('/')
                    .and_then(|(_, total)| total.trim().parse().ok())
            });
            if facts.media_type.is_none() {
                facts.media_type = header(&ranged, "content-type")
                    .as_deref()
                    .and_then(media_type);
            }
        }
        Ok(facts)
    }
}

/// The first bytes of a file and its total size, from a range request
/// (ADR 0174 item 14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RangeProbe {
    /// The total size of the file in bytes, from `Content-Range`.
    pub total: u64,
    /// The first bytes of the file.
    pub first: Vec<u8>,
}

impl Web {
    /// Read the first `count` bytes of a file with a range request.
    ///
    /// Gives `None` when the server does not answer with the status 206 or
    /// does not give the total size. Such a server gives no fact.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] for an address that is not `http` or `https`, a
    /// status that is not a success, a body that is larger than the range,
    /// or a network failure.
    pub fn range_probe(&self, url: &str, count: u64) -> Result<Option<RangeProbe>, WebError> {
        let lower = url.trim().to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) {
            return Err(WebError::new(
                WebErrorKind::InvalidAddress,
                text::message("error-address-not-http", &[("url", Value::Text(url))]),
            ));
        }
        let mut response = self
            .agent
            .get(sent_address(url).as_ref())
            .header("Range", format!("bytes=0-{}", count.saturating_sub(1)))
            .call()
            .map_err(|e| network_error(url, &e))?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(WebError {
                kind: WebErrorKind::Status,
                status: Some(status),
                message: text::message(
                    "error-address-status",
                    &[
                        ("url", Value::Text(url)),
                        ("status", Value::Text(&status.to_string())),
                    ],
                ),
                body: Vec::new(),
            });
        }
        if status != 206 {
            return Ok(None);
        }
        let Some(total) = header(&response, "content-range").and_then(|v| {
            v.rsplit_once('/')
                .and_then(|(_, total)| total.trim().parse().ok())
        }) else {
            return Ok(None);
        };
        let too_large = || {
            WebError::new(
                WebErrorKind::TooLarge,
                format!("{url} gave more than the range"),
            )
        };
        let first = response
            .body_mut()
            .with_config()
            .limit(count.saturating_add(1))
            .read_to_vec()
            .map_err(|e| match e {
                ureq::Error::BodyExceedsLimit(_) => too_large(),
                other => WebError::new(WebErrorKind::Network, format!("{url}: {other}")),
            })?;
        if first.len() as u64 > count {
            return Err(too_large());
        }
        Ok(Some(RangeProbe { total, first }))
    }
}

impl Web {
    /// Send a `GET` for the stream check, with a time limit for the whole
    /// request, and give the response with any status (ADR 0162 item 2).
    pub(crate) fn open_stream(
        &self,
        url: &str,
        limit: Duration,
    ) -> Result<ureq::http::Response<ureq::Body>, WebError> {
        let lower = url.trim().to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) {
            return Err(WebError::new(
                WebErrorKind::InvalidAddress,
                text::message("error-address-not-http", &[("url", Value::Text(url))]),
            ));
        }
        self.agent
            .get(sent_address(url).as_ref())
            .config()
            .timeout_global(Some(limit))
            .build()
            .call()
            .map_err(|e| match e {
                ureq::Error::Timeout(_) => WebError::new(WebErrorKind::Network, "timeout"),
                other => network_error(url, &other),
            })
    }
}

/// The size of a block that [`Web::get_to_file`] reads.
const BLOCK_BYTES: usize = 64 * 1024;

/// Refuse `size` more bytes in `folder` when its disk then has less than
/// `min_free_bytes` free (ADR 0363 item 77). The message names the setting.
pub(crate) fn check_free_space(
    folder: &Path,
    size: u64,
    min_free_bytes: u64,
) -> Result<(), WebError> {
    let available = fs4::available_space(folder)
        .map_err(|e| WebError::new(WebErrorKind::Network, format!("{}: {e}", folder.display())))?;
    if available.saturating_sub(size) < min_free_bytes {
        return Err(no_space(size, min_free_bytes, available));
    }
    Ok(())
}

fn no_space(size: u64, min_free_bytes: u64, available: u64) -> WebError {
    WebError::new(
        WebErrorKind::NoSpace,
        format!(
            "a download of {size} bytes leaves less than the {MIN_FREE_SETTING} setting of {min_free_bytes} bytes free; the disk has {available} bytes free"
        ),
    )
}

/// Write `bytes` at the end of `file`, whose path is `part`. The function
/// examines the free space before each block. Two downloads at the same time
/// can thus go below the setting by one block each at most.
pub(crate) fn write_with_space(
    file: &mut std::fs::File,
    part: &Path,
    bytes: &[u8],
    min_free_bytes: u64,
) -> Result<(), WebError> {
    let folder = part.parent().unwrap_or(part);
    for block in bytes.chunks(BLOCK_BYTES) {
        let size = block.len() as u64;
        check_free_space(folder, size, min_free_bytes)?;
        file.write_all(block).map_err(|e| {
            if e.kind() == std::io::ErrorKind::StorageFull {
                no_space(size, min_free_bytes, 0)
            } else {
                WebError::new(WebErrorKind::Network, format!("{}: {e}", part.display()))
            }
        })?;
    }
    Ok(())
}

/// The limits, version and callbacks of a file transfer.
pub struct FileTransfer<'a> {
    /// The largest size of the complete file, in bytes.
    pub max_bytes: u64,
    /// The free space that the transfer leaves on the disk, in bytes.
    pub min_free_bytes: u64,
    /// The recorded version of the partial file.
    pub version: Option<&'a str>,
    /// Record the version before the first write to an empty file.
    pub record_version: &'a mut dyn FnMut(Option<&str>) -> Result<(), WebError>,
    /// Report the bytes in the partial file and the total, if known.
    pub progress: &'a mut dyn FnMut(u64, Option<u64>),
    /// Stop the transfer when this flag is set.
    pub stop: &'a AtomicBool,
}

impl Web {
    /// Read a file into `part`, in blocks of 64 KiB (ADR 0204 item 8).
    ///
    /// Send Range and If-Range when the partial file has bytes and a version.
    /// A 206 response for the same version adds bytes to the file.
    /// A 200 response starts the file again from 0 and records its version.
    /// The function reports progress and examines the stop flag between blocks.
    /// Gives the size of the complete file.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] for an address that is not `http` or `https`,
    /// a status that is not 200 or 206, a file that is larger than
    /// `max_bytes`, a disk with too little free space, a file or network
    /// error, or a set stop flag.
    /// An error from `record_version` stops the transfer.
    /// The partial file stays in each case.
    pub fn get_to_file(
        &self,
        url: &str,
        part: &Path,
        transfer: FileTransfer<'_>,
    ) -> Result<u64, WebError> {
        let FileTransfer {
            max_bytes,
            min_free_bytes,
            version,
            record_version,
            progress,
            stop,
        } = transfer;
        let lower = url.trim().to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) {
            return Err(WebError::new(
                WebErrorKind::InvalidAddress,
                text::message("error-address-not-http", &[("url", Value::Text(url))]),
            ));
        }
        let io_error = |e: std::io::Error| {
            WebError::new(WebErrorKind::Network, format!("{}: {e}", part.display()))
        };
        let range = version
            .filter(|version| !version.starts_with("W/") && !version.is_empty())
            .and_then(|version| {
                let have = std::fs::metadata(part).map_or(0, |m| m.len());
                (have > 0).then_some((have, version))
            });
        let (mut response, offset) = self.file_response(url, range)?;
        let total = header(&response, "content-length")
            .and_then(|v| v.parse::<u64>().ok())
            .map(|length| length.saturating_add(offset));
        let too_large = || {
            WebError::new(
                WebErrorKind::TooLarge,
                format!("{url} is larger than {max_bytes} bytes"),
            )
        };
        if total.is_some_and(|total| total > max_bytes) {
            return Err(too_large());
        }
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .append(offset > 0)
            .truncate(offset == 0)
            .open(part)
            .map_err(io_error)?;
        if offset == 0 {
            // The file must be empty before the collection gets the new version.
            let version = header(&response, "etag")
                .filter(|tag| {
                    tag.strip_prefix('"')
                        .and_then(|tag| tag.strip_suffix('"'))
                        .is_some_and(|tag| {
                            tag.bytes().all(|byte| matches!(byte, b'!' | b'#'..=b'~'))
                        })
                })
                // With no length, a decompressed answer or a cut answer can look complete.
                .filter(|_| total.is_some());
            record_version(version.as_deref())?;
        }
        // The feed can give no size or an incorrect size. The answer can also give none,
        // so `write_with_space` examines the free space again.
        let folder = part.parent().unwrap_or(part);
        let left = total.map_or(0, |total| total.saturating_sub(offset));
        check_free_space(folder, left, min_free_bytes)?;
        let mut reader = response.body_mut().with_config().limit(u64::MAX).reader();
        let mut done = offset;
        let mut block = vec![0_u8; BLOCK_BYTES];
        progress(done, total);
        loop {
            if stop.load(Ordering::Relaxed) {
                return Err(WebError::new(
                    WebErrorKind::Stopped,
                    format!("{url}: the download stopped"),
                ));
            }
            let read = reader
                .read(&mut block)
                .map_err(|e| WebError::new(WebErrorKind::Network, format!("{url}: {e}")))?;
            if read == 0 {
                break;
            }
            write_with_space(&mut file, part, &block[..read], min_free_bytes)?;
            done += read as u64;
            if done > max_bytes {
                return Err(too_large());
            }
            progress(done, total);
        }
        file.flush().map_err(io_error)?;
        if total.is_some_and(|total| total != done) {
            return Err(WebError::new(
                WebErrorKind::Network,
                format!("{url}: the transfer ended before the end of the file"),
            ));
        }
        Ok(done)
    }

    /// Read the full file at `url` in blocks of 64 KiB and give its size, its
    /// SHA-256 and the media type of the answer. The function keeps no full
    /// file in memory, so it also reads a large audio file (ADR 0293 items 16
    /// and 17).
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] for an address that is not `http` or `https`, a
    /// status that is not 200, a file that is larger than `max_bytes`, or a
    /// failure of the network.
    pub fn hash_file(&self, url: &str, max_bytes: u64) -> Result<HashedFile, WebError> {
        let lower = url.trim().to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) {
            return Err(WebError::new(
                WebErrorKind::InvalidAddress,
                text::message("error-address-not-http", &[("url", Value::Text(url))]),
            ));
        }
        let mut response = self.request_from(url, None)?;
        let status = response.status().as_u16();
        if status != 200 {
            return Err(WebError {
                kind: WebErrorKind::Status,
                status: Some(status),
                message: text::message(
                    "error-address-status",
                    &[
                        ("url", Value::Text(url)),
                        ("status", Value::Text(&status.to_string())),
                    ],
                ),
                body: Vec::new(),
            });
        }
        let media_type = header(&response, "content-type")
            .as_deref()
            .and_then(media_type);
        let too_large = || {
            WebError::new(
                WebErrorKind::TooLarge,
                format!("{url} is larger than {max_bytes} bytes"),
            )
        };
        let mut reader = response.body_mut().with_config().limit(u64::MAX).reader();
        let mut hash = <sha2::Sha256 as sha2::Digest>::new();
        let mut size = 0_u64;
        let mut block = vec![0_u8; BLOCK_BYTES];
        loop {
            let read = reader
                .read(&mut block)
                .map_err(|e| WebError::new(WebErrorKind::Network, format!("{url}: {e}")))?;
            if read == 0 {
                break;
            }
            sha2::Digest::update(&mut hash, &block[..read]);
            size += read as u64;
            if size > max_bytes {
                return Err(too_large());
            }
        }
        Ok(HashedFile {
            size,
            sha256: crate::digest::finish_hex(hash),
            media_type,
        })
    }

    fn file_response(
        &self,
        url: &str,
        mut range: Option<(u64, &str)>,
    ) -> Result<(ureq::http::Response<ureq::Body>, u64), WebError> {
        let mut response = self.request_from(url, range)?;
        if let Some((have, version)) = range {
            let status = response.status().as_u16();
            // Some servers ignore If-Range and return bytes from a different version.
            // A server can also return only a part of the range.
            if status == 416
                || (status == 206
                    && (response
                        .headers()
                        .get("etag")
                        .is_none_or(|value| value.as_bytes() != version.as_bytes())
                        || !continues_to_end(&response, have)))
            {
                range = None;
                response = self.request_from(url, None)?;
            }
        }
        match response.status().as_u16() {
            200 => Ok((response, 0)),
            206 => match range {
                Some((have, _)) => Ok((response, have)),
                None => Err(WebError::new(
                    WebErrorKind::Network,
                    format!("{url} answered with a range that does not fit the partial file"),
                )),
            },
            status => Err(WebError::http_status(url, status)),
        }
    }

    fn request_from(
        &self,
        url: &str,
        range: Option<(u64, &str)>,
    ) -> Result<ureq::http::Response<ureq::Body>, WebError> {
        // The positions of a range apply to the bytes of the file.
        let mut request = self
            .transfer
            .get(sent_address(url).as_ref())
            .header("Accept-Encoding", "identity");
        if let Some((have, version)) = range {
            request = request
                .header("Range", format!("bytes={have}-"))
                .header("If-Range", version);
        }
        request.call().map_err(|e| network_error(url, &e))
    }
}

/// The error for a failed request. A host that the policy refuses gets its
/// own kind.
fn network_error(url: &str, error: &ureq::Error) -> WebError {
    match net::refused_host(error) {
        Some(host) => WebError::new(WebErrorKind::NotPublic, net::not_public_message(host)),
        None => WebError::new(WebErrorKind::Network, format!("{url}: {error}")),
    }
}

fn header<B>(response: &ureq::http::Response<B>, name: &str) -> Option<String> {
    response
        .headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
}

/// True when a 206 answer starts at `have` and ends at the last byte of the file,
/// and its length agrees with that range.
fn continues_to_end<B>(response: &ureq::http::Response<B>, have: u64) -> bool {
    let range = header(response, "content-range");
    let Some((start, last, total)) = range
        .as_deref()
        .and_then(|value| value.strip_prefix("bytes "))
        .and_then(|value| {
            let (positions, total) = value.split_once('/')?;
            let (start, last) = positions.split_once('-')?;
            Some((
                start.trim().parse::<u64>().ok()?,
                last.trim().parse::<u64>().ok()?,
                total.trim().parse::<u64>().ok()?,
            ))
        })
    else {
        return false;
    };
    let length = header(response, "content-length").and_then(|value| value.parse::<u64>().ok());
    start == have && last.checked_add(1) == Some(total) && length == total.checked_sub(have)
}

/// The media type of a `Content-Type` value, without its parameters.
fn media_type(value: &str) -> Option<String> {
    let essence = value.split(';').next().unwrap_or_default().trim();
    (!essence.is_empty()).then(|| essence.to_ascii_lowercase())
}

/// The address of a request (ADR 0023 item 8). A space is not valid in a URL,
/// and feeds have addresses with a space. The request encodes each space. The
/// feed and the collection keep the text of the source.
fn sent_address(url: &str) -> Cow<'_, str> {
    let url = url.trim();
    if url.contains(' ') {
        Cow::Owned(url.replace(' ', "%20"))
    } else {
        Cow::Borrowed(url)
    }
}

/// Encode a text as one segment of a URL path. The text can contain `/`,
/// for example the GUID of an item that is an address.
pub(crate) fn path_segment(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            // Writing to a `String` cannot fail.
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

/// Encode a host path for a URL. Each segment is encoded, and `/` stays the
/// separator. A file name with a space thus gives a correct address.
#[must_use]
pub fn url_path(path: &str) -> String {
    path.split('/')
        .map(path_segment)
        .collect::<Vec<_>>()
        .join("/")
}

/// The host name of an address, in lowercase, without a port.
#[must_use]
pub fn host_of(url: &str) -> Option<String> {
    let uri: ureq::http::Uri = sent_address(url).parse().ok()?;
    uri.host().map(str::to_ascii_lowercase)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TestServer;

    /// A server that sends `answer` to each request, keeps the connection
    /// open and sends nothing more.
    fn silent_server(answer: &'static str) -> String {
        use std::io::{Read as _, Write as _};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            let mut open = Vec::new();
            for mut stream in listener.incoming().flatten() {
                let _ = stream.read(&mut [0; 4096]);
                let _ = stream.write_all(answer.as_bytes());
                open.push(stream);
            }
        });
        format!("http://{address}/a.mp3")
    }

    #[test]
    fn the_free_space_check_uses_the_size_of_the_file() {
        let rule = "Finding 262, ADR 0363 item 77. Subtract the size in check_free_space.";
        let folder = tempfile::tempdir().unwrap();
        assert!(check_free_space(folder.path(), 0, 1).is_ok(), "{rule}");
        let error = check_free_space(folder.path(), u64::MAX, 1).expect_err(rule);
        assert_eq!(error.kind(), WebErrorKind::NoSpace, "{rule}");
    }

    #[test]
    fn a_large_file_read_stops_when_the_server_sends_nothing_more() {
        let web = Web::with_read_limit(&NetPolicy::Open, Duration::from_millis(200));
        for answer in [
            "HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\nabc",
            "HTTP/1.1 302 Found\r\nLocation: /b.mp3\r\n\r\n",
        ] {
            let url = silent_server(answer);
            let (send, receive) = std::sync::mpsc::channel();
            let web = web.clone();
            std::thread::spawn(move || send.send(web.hash_file(&url, 1_000_000)));
            let result = receive.recv_timeout(Duration::from_secs(10)).expect(
                "finding 239: a read of a large file has a limit for each read. Fix: keep timeout_per_read on the transfer client of web.rs",
            );
            assert_eq!(result.unwrap_err().kind(), WebErrorKind::Network);
        }
    }

    #[test]
    fn a_file_reads_and_errors_have_a_kind() {
        let server = TestServer::start(vec![
            ("/feed.xml", 200, b"<rss/>".to_vec()),
            ("/big.xml", 200, vec![b'x'; 2000]),
            ("/gone.xml", 404, b"no".to_vec()),
        ]);
        let web = Web::new();
        let file = web.get(&server.url("/feed.xml"), 1000).unwrap();
        assert_eq!(file.bytes, b"<rss/>");
        assert_eq!(file.final_url, server.url("/feed.xml"));
        assert_eq!(
            web.get(&server.url("/big.xml"), 1000).unwrap_err().kind(),
            WebErrorKind::TooLarge
        );
        let error = web.get(&server.url("/gone.xml"), 1000).unwrap_err();
        assert_eq!(
            (error.kind(), error.status()),
            (WebErrorKind::Status, Some(404))
        );
        assert_eq!(
            web.get("file:///etc/passwd", 1000).unwrap_err().kind(),
            WebErrorKind::InvalidAddress
        );
    }

    #[test]
    fn an_address_with_a_space_reads_and_keeps_its_text() {
        let server = TestServer::start(vec![("/a%20b/c%20d.xml", 200, b"<rss/>".to_vec())]);
        let web = Web::new();
        let spaced = server.url("/a b/c d.xml");
        let file = web.get(&spaced, 1000).unwrap_or_else(|error| {
            panic!("ADR 0023 item 8: a read encodes each space for the request. Fix: use sent_address in each request of web.rs. {error}")
        });
        assert_eq!(file.bytes, b"<rss/>");
        assert_eq!(
            file.final_url, spaced,
            "ADR 0023 item 8: the collection keeps the text of the source."
        );
        let encoded = server.url("/a%20b/c%20d.xml");
        assert_eq!(web.get(&encoded, 1000).unwrap().final_url, encoded);
        assert!(web.media_facts(&spaced).is_ok());
        assert_eq!(
            host_of("https://Host.example/a b.xml").as_deref(),
            Some("host.example")
        );
    }

    #[test]
    fn get_image_reads_the_bytes_and_the_type_or_gives_not_image_or_too_large() {
        let server = TestServer::start(Vec::new());
        server.set_file(
            "/cover.png",
            vec![1, 2, 3, 4],
            "image/png; charset=binary",
            true,
        );
        server.set_file("/page.html", b"<html></html>".to_vec(), "text/html", true);
        server.set_file(
            "/huge.png",
            vec![0; usize::try_from(MAX_IMAGE_BYTES + 1).unwrap()],
            "image/png",
            true,
        );
        let web = Web::new();

        let image = web.get_image(&server.url("/cover.png")).unwrap();
        assert_eq!(image.bytes, vec![1, 2, 3, 4]);
        assert_eq!(image.media_type, "image/png");

        assert_eq!(
            web.get_image(&server.url("/page.html")).unwrap_err().kind(),
            WebErrorKind::NotImage
        );
        assert_eq!(
            web.get_image(&server.url("/huge.png")).unwrap_err().kind(),
            WebErrorKind::TooLarge
        );
    }

    #[test]
    fn media_facts_come_from_head_or_from_a_range_request() {
        let server = TestServer::start(Vec::new());
        server.set_file("/a.mp3", vec![0; 1234], "audio/mpeg; charset=binary", true);
        server.set_file("/b.mp3", vec![0; 5678], "audio/mp4", false);
        server.set("/old.mp3", 301, server.url("/a.mp3").into_bytes());
        let web = Web::new();
        let a = MediaFacts {
            length: Some(1234),
            media_type: Some("audio/mpeg".to_owned()),
        };
        assert_eq!(web.media_facts(&server.url("/a.mp3")).unwrap(), a);
        assert_eq!(web.media_facts(&server.url("/old.mp3")).unwrap(), a);
        assert_eq!(
            web.media_facts(&server.url("/b.mp3")).unwrap(),
            MediaFacts {
                length: Some(5678),
                media_type: Some("audio/mp4".to_owned()),
            }
        );
        let error = web.media_facts(&server.url("/gone.mp3")).unwrap_err();
        assert_eq!(error.status(), Some(404));
    }

    #[test]
    fn a_range_probe_gives_the_first_bytes_and_the_total_or_no_fact_without_a_206_answer() {
        use crate::testing::RangeServer;

        let body: Vec<u8> = (0..200_000_u32).map(|i| (i % 251) as u8).collect();
        let ranged = RangeServer::start(body.clone());
        let web = Web::new();
        let probe = web
            .range_probe(&ranged.url("/a.mp3"), 64 * 1024)
            .unwrap()
            .expect("a server that answers a range request gives a fact");
        assert_eq!(probe.total, 200_000);
        assert_eq!(probe.first, body[..64 * 1024]);
        // The plain test server ignores the range request and answers 200.
        let plain = TestServer::start(Vec::new());
        plain.set("/a.mp3", 200, vec![7; 1000]);
        assert_eq!(web.range_probe(&plain.url("/a.mp3"), 100).unwrap(), None);
        let error = web.range_probe(&plain.url("/gone.mp3"), 100).unwrap_err();
        assert_eq!(error.status(), Some(404));
    }

    #[test]
    fn a_stopped_download_continues_with_if_range() {
        check_download_version(Some(r#""first""#), None, None, false);
    }

    #[test]
    fn a_changed_etag_restarts_the_download() {
        check_download_version(
            Some(r#""first""#),
            None,
            Some((Some(r#""second""#), None)),
            false,
        );
    }

    #[test]
    fn a_last_modified_value_alone_restarts_the_download_without_a_range() {
        check_download_version(
            None,
            Some("Sun, 27 Dec 2026 09:00:00 GMT"),
            Some((None, Some("Mon, 28 Dec 2026 09:00:00 GMT"))),
            false,
        );
    }

    #[test]
    fn a_changed_etag_in_a_206_response_restarts_the_download() {
        check_download_version(
            Some(r#""first""#),
            None,
            Some((Some(r#""second""#), None)),
            true,
        );
    }

    #[test]
    fn no_version_restarts_the_download_without_a_range() {
        check_download_version(None, None, Some((None, None)), false);
    }

    #[test]
    fn a_weak_etag_restarts_the_download_without_a_range() {
        check_download_version(Some(r#"W/"first""#), None, Some((None, None)), false);
    }

    #[test]
    fn a_206_response_with_no_etag_restarts_the_download() {
        check_download_version(Some(r#""first""#), None, Some((None, None)), true);
    }

    fn check_download_version(
        etag: Option<&str>,
        date: Option<&str>,
        replacement: Option<(Option<&str>, Option<&str>)>,
        ignore_if_range: bool,
    ) {
        use crate::testing::{RangeRequest, RangeServer};

        let rule =
            "Finding 259. Use If-Range with a valid version and restart when the version changes.";
        let original: Vec<u8> = (0..200_000_u32).map(|i| (i % 251) as u8).collect();
        let server = RangeServer::start(Vec::new());
        server.set_file(original.clone(), etag, date);
        let dir = tempfile::tempdir().unwrap();
        let part = dir.path().join("a.part");
        let web = Web::new();
        let stop = AtomicBool::new(false);
        let url = server.url("/a.mp3");
        let mut version = None;
        let error = web
            .get_to_file(
                &url,
                &part,
                FileTransfer {
                    max_bytes: u64::MAX,
                    min_free_bytes: 0,
                    version: None,
                    record_version: &mut |value| {
                        version = value.map(str::to_owned);
                        Ok(())
                    },
                    progress: &mut |done, _| {
                        if done > 0 {
                            stop.store(true, Ordering::Relaxed);
                        }
                    },
                    stop: &stop,
                },
            )
            .expect_err(rule);
        assert_eq!(error.kind(), WebErrorKind::Stopped, "{rule}");
        let have = std::fs::metadata(&part).expect(rule).len();
        assert!(have > 0 && have < original.len() as u64, "{rule} {have}");
        let expected_version = etag.filter(|tag| !tag.starts_with("W/"));
        assert_eq!(version.as_deref(), expected_version, "{rule}");

        let expected = if let Some((new_etag, new_date)) = replacement {
            let body = vec![253; 175_000];
            server.set_file(body.clone(), new_etag, new_date);
            body
        } else {
            original
        };
        if ignore_if_range {
            server.ignore_if_range();
        }
        stop.store(false, Ordering::Relaxed);
        let mut last = (0, None);
        let size = web
            .get_to_file(
                &url,
                &part,
                FileTransfer {
                    max_bytes: u64::MAX,
                    min_free_bytes: 0,
                    version: version.as_deref(),
                    record_version: &mut |_| Ok(()),
                    progress: &mut |done, total| last = (done, total),
                    stop: &stop,
                },
            )
            .expect(rule);
        assert_eq!(size, expected.len() as u64, "{rule}");
        assert_eq!(last, (size, Some(size)), "{rule}");
        let full_request = RangeRequest {
            range: None,
            if_range: None,
            accept_encoding: Some("identity".to_owned()),
        };
        let mut requests = vec![
            full_request.clone(),
            RangeRequest {
                range: expected_version.map(|_| format!("bytes={have}-")),
                if_range: expected_version.map(str::to_owned),
                accept_encoding: Some("identity".to_owned()),
            },
        ];
        if ignore_if_range {
            requests.push(full_request);
        }
        assert_eq!(server.requests(), requests, "{rule}");
        assert!(std::fs::read(&part).expect(rule) == expected, "{rule}");
    }

    #[test]
    fn a_416_response_restarts_the_download_without_a_range() {
        use crate::testing::{RangeRequest, RangeServer};

        let rule = "Finding 259. Restart from zero when the file is shorter than the partial file.";
        let server = RangeServer::start(vec![2; 400]);
        let dir = tempfile::tempdir().unwrap();
        let part = dir.path().join("a.part");
        std::fs::write(&part, vec![1; 1000]).expect(rule);
        let size = Web::new()
            .get_to_file(
                &server.url("/a.bin"),
                &part,
                FileTransfer {
                    max_bytes: u64::MAX,
                    min_free_bytes: 0,
                    version: Some(r#""first""#),
                    record_version: &mut |_| Ok(()),
                    progress: &mut |_, _| {},
                    stop: &AtomicBool::new(false),
                },
            )
            .expect(rule);
        assert_eq!(size, 400, "{rule}");
        assert_eq!(std::fs::read(&part).expect(rule), vec![2; 400], "{rule}");
        assert_eq!(
            server.requests(),
            vec![
                RangeRequest {
                    range: Some("bytes=1000-".to_owned()),
                    if_range: Some(r#""first""#.to_owned()),
                    accept_encoding: Some("identity".to_owned()),
                },
                RangeRequest {
                    range: None,
                    if_range: None,
                    accept_encoding: Some("identity".to_owned()),
                },
            ],
            "{rule}",
        );
    }

    #[test]
    fn a_206_response_that_ends_too_early_restarts_the_download() {
        let rule = "Finding 259. A part of the range does not complete the file.";
        let body: Vec<u8> = (0..1000_u32).map(|i| (i % 251) as u8).collect();
        let server = crate::testing::RangeServer::start(body.clone());
        server.limit_range(200);
        let dir = tempfile::tempdir().unwrap();
        let part = dir.path().join("a.part");
        std::fs::write(&part, &body[..400]).expect(rule);
        let size = Web::new()
            .get_to_file(
                &server.url("/a.bin"),
                &part,
                FileTransfer {
                    max_bytes: u64::MAX,
                    min_free_bytes: 0,
                    version: Some(r#""first""#),
                    record_version: &mut |_| Ok(()),
                    progress: &mut |_, _| {},
                    stop: &AtomicBool::new(false),
                },
            )
            .expect(rule);
        assert_eq!(size, 1000, "{rule}");
        assert_eq!(server.requests().len(), 2, "{rule}");
        assert_eq!(std::fs::read(&part).expect(rule), body, "{rule}");
    }

    #[test]
    fn a_version_record_error_leaves_an_empty_partial_file() {
        let rule = "Finding 259. Empty the partial file before recording its version.";
        let server = crate::testing::RangeServer::start(vec![2; 1000]);
        let dir = tempfile::tempdir().unwrap();
        let part = dir.path().join("a.part");
        std::fs::write(&part, vec![1; 400]).expect(rule);
        let error = Web::new()
            .get_to_file(
                &server.url("/a.bin"),
                &part,
                FileTransfer {
                    max_bytes: u64::MAX,
                    min_free_bytes: 0,
                    version: Some(r#""old""#),
                    record_version: &mut |version| {
                        assert_eq!(std::fs::metadata(&part).expect(rule).len(), 0, "{rule}");
                        assert_eq!(version, Some(r#""first""#), "{rule}");
                        Err(WebError::record_version("The version record failed."))
                    },
                    progress: &mut |_, _| panic!("{rule}"),
                    stop: &AtomicBool::new(false),
                },
            )
            .expect_err(rule);
        assert_eq!(error.kind(), WebErrorKind::RecordVersion, "{rule}");
        assert_eq!(std::fs::metadata(&part).expect(rule).len(), 0, "{rule}");
    }

    #[test]
    fn a_download_starts_again_after_a_200_answer_and_obeys_the_limit_and_stop() {
        use std::sync::atomic::AtomicBool;

        // The plain test server ignores a range request and answers 200.
        let server = TestServer::start(Vec::new());
        server.set("/a.bin", 200, vec![7; 1000]);
        let dir = tempfile::tempdir().unwrap();
        let part = dir.path().join("a.part");
        std::fs::write(&part, vec![1; 400]).unwrap();
        let web = Web::new();
        let stop = AtomicBool::new(false);
        let size = web
            .get_to_file(
                &server.url("/a.bin"),
                &part,
                FileTransfer {
                    max_bytes: 2000,
                    min_free_bytes: 0,
                    version: Some(r#""old""#),
                    record_version: &mut |_| Ok(()),
                    progress: &mut |_, _| {},
                    stop: &stop,
                },
            )
            .unwrap();
        assert_eq!(size, 1000);
        assert_eq!(std::fs::read(&part).unwrap(), vec![7; 1000]);

        let error = web
            .get_to_file(
                &server.url("/a.bin"),
                &part,
                FileTransfer {
                    max_bytes: 999,
                    min_free_bytes: 0,
                    version: Some(r#""old""#),
                    record_version: &mut |_| Ok(()),
                    progress: &mut |_, _| {},
                    stop: &stop,
                },
            )
            .unwrap_err();
        assert_eq!(error.kind(), WebErrorKind::TooLarge);

        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        let error = web
            .get_to_file(
                &server.url("/a.bin"),
                &part,
                FileTransfer {
                    max_bytes: 2000,
                    min_free_bytes: 0,
                    version: Some(r#""old""#),
                    record_version: &mut |_| Ok(()),
                    progress: &mut |_, _| {},
                    stop: &stop,
                },
            )
            .unwrap_err();
        assert_eq!(error.kind(), WebErrorKind::Stopped);
    }

    #[test]
    fn the_policy_public_refuses_a_loopback_address_and_open_reaches_it() {
        let server = TestServer::start(vec![("/a.xml", 200, b"<rss/>".to_vec())]);
        let url = server.url("/a.xml");
        let public = Web::with_policy(&NetPolicy::public());
        for error in [
            public.get(&url, 1000).unwrap_err(),
            public.get_image(&url).unwrap_err(),
            public.media_facts(&url).unwrap_err(),
        ] {
            assert_eq!(error.kind(), WebErrorKind::NotPublic);
            assert_eq!(
                error.to_string(),
                "Studio on a server cannot connect to 127.0.0.1, because it is not a public address."
            );
        }
        let dir = tempfile::tempdir().unwrap();
        let part = dir.path().join("a.part");
        let stop = AtomicBool::new(false);
        let error = public
            .get_to_file(
                &url,
                &part,
                FileTransfer {
                    max_bytes: 1000,
                    min_free_bytes: 0,
                    version: Some(r#""old""#),
                    record_version: &mut |_| Ok(()),
                    progress: &mut |_, _| {},
                    stop: &stop,
                },
            )
            .unwrap_err();
        assert_eq!(error.kind(), WebErrorKind::NotPublic);
        let open = Web::with_policy(&NetPolicy::Open);
        assert_eq!(open.get(&url, 1000).unwrap().bytes, b"<rss/>");
    }

    #[test]
    fn the_policy_public_checks_the_target_of_a_redirect() {
        use crate::net::PublicRules;

        let target = TestServer::start(vec![("/b.xml", 200, b"<rss/>".to_vec())]);
        let first = TestServer::start(Vec::new());
        first.set("/a.xml", 302, target.url("/b.xml").into_bytes());
        // Only the first server is an exception. The target is not.
        let exception = std::net::SocketAddr::from(([127, 0, 0, 1], first.port()));
        let policy = NetPolicy::Public(PublicRules::with_test_exceptions(vec![exception]));
        let web = Web::with_policy(&policy);

        let error = web.get(&first.url("/a.xml"), 1000).unwrap_err();
        assert_eq!(error.kind(), WebErrorKind::NotPublic);

        // The exception alone is enough for a file with no redirect.
        first.set("/c.xml", 200, b"<rss/>".to_vec());
        assert_eq!(
            web.get(&first.url("/c.xml"), 1000).unwrap().bytes,
            b"<rss/>"
        );
    }

    #[test]
    fn host_of_gives_the_lowercase_host_without_the_port() {
        assert_eq!(
            host_of("https://WavLake.com/feed/x").as_deref(),
            Some("wavlake.com")
        );
        assert_eq!(
            host_of("http://127.0.0.1:8080/a.xml").as_deref(),
            Some("127.0.0.1")
        );
        assert_eq!(host_of("not an address"), None);
    }
}
