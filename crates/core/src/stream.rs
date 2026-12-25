//! The check of a live stream (ADR 0162 items 2 and 3).
//!
//! The check reads the stream address for a short time and judges from the
//! form of the answer if the stream is live. It writes nothing. The
//! network policy of the [`Web`] client applies, so that the server refuses
//! a private address (ADR 0057).

use std::io::Read;

use std::time::{Duration, Instant};

use musicindex_language::Language;
use ureq::ResponseExt as _;

use crate::text::{self, Value};
use crate::web::{Web, WebErrorKind};

/// The most seconds that a stream check reads (ADR 0162 item 2).
pub const STREAM_CHECK_SECONDS: u64 = 8;
/// The most bytes that a stream check reads (ADR 0162 item 2).
pub const STREAM_CHECK_BYTES: u64 = 256 * 1024;

/// The result of a stream check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamStatus {
    /// True when the stream is live.
    pub live: bool,
    /// The type that the stream server sends, without parameters.
    pub server_type: Option<String>,
    /// The reason when the stream is not live.
    pub cause: Option<StreamCause>,
}

/// The reason why a stream is not live. The check has no language, so
/// [`StreamCause::text`] makes the sentence for a view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamCause {
    /// The stream server did not answer in time.
    NoAnswerInTime {
        /// The time limit of the check.
        seconds: u64,
    },
    /// The byte limit of the check has no bytes left.
    NoBytesLeft,
    /// The address is not an `http` or `https` address.
    NotHttpAddress,
    /// The network policy refused the address. It holds the error in English.
    Refused(String),
    /// The request failed. It holds the error in English.
    NoAnswer(String),
    /// The stream server answered with this HTTP status.
    Status(u16),
    /// The read of the answer failed. It holds the error in English.
    AnswerStopped(String),
    /// The answer has no data.
    NoData,
    /// A variant playlist is a main playlist.
    VariantIsMain,
    /// A main playlist has no variant.
    NoVariant,
    /// The first variant of a main playlist is not live.
    Variant {
        /// The address of the variant, as the main playlist gives it.
        variant: String,
        /// Why the variant is not live.
        cause: Box<StreamCause>,
    },
    /// The playlist has `#EXT-X-ENDLIST`.
    EndList,
    /// The playlist has no segment.
    NoSegment,
    /// The playlist is larger than the byte limit.
    PlaylistTooLarge,
    /// The address gives a web page or a text.
    Page,
    /// The answer has a length, so it is a file.
    File,
    /// The answer is not audio.
    NotAudio,
    /// The DASH manifest is not dynamic.
    DashNotDynamic,
    /// A caller has no answer of a check for the address.
    NotChecked,
}

impl StreamCause {
    /// The sentence in `language`. An error stays in English.
    #[must_use]
    pub fn text(&self, language: Language) -> String {
        match self {
            Self::NoAnswerInTime { seconds } => text::text(
                language,
                "stream-no-answer-in-time",
                &[(
                    "seconds",
                    Value::Count(i64::try_from(*seconds).unwrap_or(i64::MAX)),
                )],
            ),
            Self::NoBytesLeft => text::text(language, "stream-no-bytes-left", &[]),
            Self::NotHttpAddress => text::text(language, "stream-not-http", &[]),
            Self::Refused(error) => error.clone(),
            Self::NoAnswer(error) => text::text(
                language,
                "stream-server-no-answer",
                &[("error", Value::Text(error))],
            ),
            Self::Status(status) => text::text(
                language,
                "stream-server-status",
                &[("status", Value::Text(&status.to_string()))],
            ),
            Self::AnswerStopped(error) => text::text(
                language,
                "stream-server-stopped",
                &[("error", Value::Text(error))],
            ),
            Self::NoData => text::text(language, "stream-no-data", &[]),
            Self::VariantIsMain => text::text(language, "stream-variant-is-main", &[]),
            Self::NoVariant => text::text(language, "stream-no-variant", &[]),
            Self::Variant { variant, cause } => text::text(
                language,
                "stream-variant-not-live",
                &[
                    ("variant", Value::Text(variant)),
                    ("cause", Value::Text(&cause.text(language))),
                ],
            ),
            Self::EndList => text::text(language, "stream-end-list", &[]),
            Self::NoSegment => text::text(language, "stream-no-segment", &[]),
            Self::PlaylistTooLarge => text::text(language, "stream-playlist-too-large", &[]),
            Self::Page => text::text(language, "stream-web-page", &[]),
            Self::File => text::text(language, "stream-file", &[]),
            Self::NotAudio => text::text(language, "stream-not-audio", &[]),
            Self::DashNotDynamic => text::text(language, "stream-dash-recording", &[]),
            Self::NotChecked => text::text(language, "stream-not-checked-address", &[]),
        }
    }
}

impl StreamStatus {
    fn not_live(server_type: Option<String>, cause: StreamCause) -> Self {
        Self {
            live: false,
            server_type,
            cause: Some(cause),
        }
    }

    fn live(server_type: Option<String>) -> Self {
        Self {
            live: true,
            server_type,
            cause: None,
        }
    }

    /// The text of the refusal of a change to `live` (ADR 0162 item 6), or
    /// `None` when the stream is live.
    #[must_use]
    pub fn refusal(&self, language: Language) -> Option<String> {
        if self.live {
            return None;
        }
        let cause = self.cause.as_ref().map_or_else(
            || text::text(language, "stream-gives-no-answer", &[]),
            |cause| cause.text(language),
        );
        Some(text::text(
            language,
            "stream-cannot-go-live",
            &[("cause", Value::Text(&cause))],
        ))
    }
}

/// Find if the stream of a live show is live (ADR 0162 item 2).
pub trait StreamCheck {
    /// Check the stream at `url`. A failure is a result that is not live.
    fn check_stream(&self, url: &str) -> StreamStatus;
}

impl StreamCheck for Web {
    fn check_stream(&self, url: &str) -> StreamStatus {
        self.check_stream_within(
            url,
            Duration::from_secs(STREAM_CHECK_SECONDS),
            STREAM_CHECK_BYTES,
        )
    }
}

/// The size of the first read of an answer.
const FIRST_READ: usize = 16 * 1024;

impl Web {
    /// Check a stream with a time limit and a size limit. The time limit
    /// covers the request, the read, and the read of a variant playlist.
    #[must_use]
    pub fn check_stream_within(&self, url: &str, time: Duration, bytes: u64) -> StreamStatus {
        self.judge(url, Instant::now() + time, time, bytes, 0)
    }

    fn judge(
        &self,
        url: &str,
        deadline: Instant,
        time: Duration,
        bytes: u64,
        depth: u8,
    ) -> StreamStatus {
        let timeout = || StreamCause::NoAnswerInTime {
            seconds: time.as_secs().max(1),
        };
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return StreamStatus::not_live(None, timeout());
        }
        if bytes == 0 {
            return StreamStatus::not_live(None, StreamCause::NoBytesLeft);
        }
        let mut response = match self.open_stream(url, remaining) {
            Ok(response) => response,
            Err(error) => {
                let cause = match error.kind() {
                    WebErrorKind::InvalidAddress => StreamCause::NotHttpAddress,
                    WebErrorKind::NotPublic => StreamCause::Refused(error.to_string()),
                    _ if error.to_string() == "timeout" => timeout(),
                    _ => StreamCause::NoAnswer(error.to_string()),
                };
                return StreamStatus::not_live(None, cause);
            }
        };
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return StreamStatus::not_live(None, StreamCause::Status(status));
        }
        let server_type = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| {
                let essence = v.split(';').next().unwrap_or_default().trim();
                (!essence.is_empty()).then(|| essence.to_owned())
            });
        let length_header = response.headers().get("content-length");
        let has_length = length_header.is_some();
        let content_length = length_header
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<u64>().ok());
        let final_url = response.get_uri().to_string();
        let mut reader = response.body_mut().as_reader();
        let mut head = vec![0_u8; usize::try_from(bytes).unwrap_or(usize::MAX).min(FIRST_READ)];
        let read = match reader.read(&mut head) {
            Ok(read) => read,
            Err(error) if is_timeout(&error) => {
                return StreamStatus::not_live(server_type, timeout());
            }
            Err(error) => {
                return StreamStatus::not_live(
                    server_type,
                    StreamCause::AnswerStopped(error.to_string()),
                );
            }
        };
        head.truncate(read);
        if head.is_empty() {
            return StreamStatus::not_live(server_type, StreamCause::NoData);
        }
        let rest = bytes.saturating_sub(head.len() as u64);
        read_hls_mark(&mut reader.by_ref().take(rest), &mut head);
        let lower_type = server_type
            .as_deref()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let sniff = String::from_utf8_lossy(&head[..head.len().min(512)]).into_owned();
        let sniff = sniff.trim_start_matches('\u{feff}').trim_start();
        let is_hls = sniff.starts_with("#EXTM3U");
        let is_dash = !is_hls && (lower_type.contains("dash+xml") || sniff.contains("<MPD"));
        if is_hls || is_dash {
            if let Err(cause) = read_manifest(reader, &mut head, bytes, content_length, timeout) {
                return StreamStatus::not_live(server_type, cause);
            }
            let consumed = head.len() as u64;
            let text = String::from_utf8_lossy(&head).into_owned();
            return if is_hls {
                self.judge_hls(
                    &text,
                    &final_url,
                    server_type,
                    deadline,
                    time,
                    bytes - consumed,
                    depth,
                )
            } else {
                judge_dash(&text, server_type)
            };
        }
        judge_audio(&lower_type, has_length, server_type)
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "the variant playlist check needs the limits of the first check"
    )]
    fn judge_hls(
        &self,
        text: &str,
        url: &str,
        server_type: Option<String>,
        deadline: Instant,
        time: Duration,
        bytes: u64,
        depth: u8,
    ) -> StreamStatus {
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        if let Some(at) = lines
            .iter()
            .position(|l| l.starts_with("#EXT-X-STREAM-INF"))
        {
            if depth > 0 {
                return StreamStatus::not_live(server_type, StreamCause::VariantIsMain);
            }
            let Some(variant) = lines[at + 1..]
                .iter()
                .find(|l| !l.is_empty() && !l.starts_with('#'))
            else {
                return StreamStatus::not_live(server_type, StreamCause::NoVariant);
            };
            let inner = self.judge(&resolve(url, variant), deadline, time, bytes, depth + 1);
            // The cause names the variant, so that the user does not think
            // that the main playlist failed.
            let cause = inner.cause.map(|cause| StreamCause::Variant {
                variant: (*variant).to_owned(),
                cause: Box::new(cause),
            });
            return StreamStatus {
                server_type,
                cause,
                ..inner
            };
        }
        if lines.contains(&"#EXT-X-ENDLIST") {
            return StreamStatus::not_live(server_type, StreamCause::EndList);
        }
        let has_segment = lines.iter().any(|l| !l.is_empty() && !l.starts_with('#'));
        if !has_segment {
            return StreamStatus::not_live(server_type, StreamCause::NoSegment);
        }
        StreamStatus::live(server_type)
    }
}

/// Read more when the first bytes are only a part of `#EXTM3U`. A server can
/// send a playlist in small parts.
fn read_hls_mark(reader: &mut impl Read, head: &mut Vec<u8>) {
    const MARK: &[u8] = b"#EXTM3U";
    while head.len() < MARK.len() && MARK.starts_with(head) {
        let mut more = [0_u8; MARK.len()];
        match reader.read(&mut more[head.len()..]) {
            Ok(read) if read > 0 => {
                let start = head.len();
                head.extend_from_slice(&more[start..start + read]);
            }
            _ => return,
        }
    }
}

#[cfg(test)]
mod mark_tests {
    use super::read_hls_mark;
    use std::io::Read;

    #[test]
    fn a_playlist_mark_in_two_parts_is_complete() {
        let mut parts = b"#E".chain(&b"XTM3U\n#EXT"[..]);
        let mut head = vec![0; 2];
        let read = parts.read(&mut head).unwrap();
        assert_eq!(read, 2);
        read_hls_mark(&mut parts, &mut head);
        assert_eq!(head, b"#EXTM3U");
        let mut audio = vec![0xff];
        read_hls_mark(&mut parts, &mut audio);
        assert_eq!(audio, [0xff]);
    }
}

fn read_manifest(
    reader: impl Read,
    head: &mut Vec<u8>,
    bytes: u64,
    content_length: Option<u64>,
    timeout: impl FnOnce() -> StreamCause,
) -> Result<(), StreamCause> {
    if content_length.is_some_and(|length| length > bytes) {
        return Err(StreamCause::PlaylistTooLarge);
    }
    let room = bytes - head.len() as u64;
    reader.take(room).read_to_end(head).map_err(|error| {
        if is_timeout(&error) {
            timeout()
        } else {
            StreamCause::AnswerStopped(error.to_string())
        }
    })?;
    if head.len() as u64 == bytes && content_length != Some(bytes) {
        return Err(StreamCause::PlaylistTooLarge);
    }
    Ok(())
}

fn judge_audio(lower_type: &str, has_length: bool, server_type: Option<String>) -> StreamStatus {
    if lower_type.starts_with("text/") || lower_type.contains("html") {
        return StreamStatus::not_live(server_type, StreamCause::Page);
    }
    if has_length {
        return StreamStatus::not_live(server_type, StreamCause::File);
    }
    // Icecast sends a live Ogg stream with the type `application/ogg`.
    if !lower_type.starts_with("audio/") && lower_type != "application/ogg" {
        return StreamStatus::not_live(server_type, StreamCause::NotAudio);
    }
    StreamStatus::live(server_type)
}

/// A DASH manifest is live when its `type` is `dynamic`.
fn judge_dash(text: &str, server_type: Option<String>) -> StreamStatus {
    let tag = text
        .find("<MPD")
        .and_then(|at| text[at..].split('>').next())
        .unwrap_or_default();
    let mut tag = tag.to_owned();
    while tag.contains(" =") || tag.contains("= ") {
        tag = tag.replace(" =", "=").replace("= ", "=");
    }
    let dynamic = tag
        .split_whitespace()
        .filter_map(|token| token.strip_prefix("type="))
        .any(|value| value.trim_matches(['"', '\'', '/']) == "dynamic");
    if dynamic {
        StreamStatus::live(server_type)
    } else {
        StreamStatus::not_live(server_type, StreamCause::DashNotDynamic)
    }
}

fn is_timeout(error: &std::io::Error) -> bool {
    error.kind() == std::io::ErrorKind::TimedOut
        || error.to_string().to_ascii_lowercase().contains("timeout")
}

/// The address of a playlist line, from the address of the playlist.
fn resolve(base: &str, reference: &str) -> String {
    if reference.contains("://") {
        return reference.to_owned();
    }
    let base = base.split(['?', '#']).next().unwrap_or(base);
    let (scheme, rest) = base.split_once("://").unwrap_or(("http", base));
    if let Some(network) = reference.strip_prefix("//") {
        return format!("{scheme}://{network}");
    }
    let host_end = rest.find('/').unwrap_or(rest.len());
    let (host, path) = rest.split_at(host_end);
    if reference.starts_with('/') {
        return format!("{scheme}://{host}{reference}");
    }
    let dir = path.rfind('/').map_or("/", |at| &path[..=at]);
    format!("{scheme}://{host}{dir}{reference}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relative_variant_address_resolves_against_the_playlist() {
        let base = "https://a.example/live/main.m3u8?token=1";
        assert_eq!(resolve(base, "v1.m3u8"), "https://a.example/live/v1.m3u8");
        assert_eq!(resolve(base, "/x/v1.m3u8"), "https://a.example/x/v1.m3u8");
        assert_eq!(
            resolve(base, "//b.example/v.m3u8"),
            "https://b.example/v.m3u8"
        );
        assert_eq!(
            resolve(base, "http://c.example/v.m3u8"),
            "http://c.example/v.m3u8"
        );
    }

    #[test]
    fn a_dash_manifest_is_live_only_when_its_type_is_dynamic() {
        let live =
            r#"<?xml version="1.0"?><MPD xmlns="u" type = "dynamic" minimumUpdatePeriod="PT2S">"#;
        assert!(judge_dash(live, None).live);
        let recording = r#"<MPD type="static" mediaPresentationDuration="PT1H">"#;
        assert!(!judge_dash(recording, None).live);
        assert!(!judge_dash("<MPD xmlns='u'>", None).live);
    }
}
