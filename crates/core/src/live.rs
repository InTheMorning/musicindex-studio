//! The rules of a live item (ADR 0303 items 37 to 40).

use crate::datetime::parse_time;
use crate::feed::{Entry, Feed, LiveItem};
use crate::text::{self, Value};
use musicindex_language::Language;
use serde::{Deserialize, Serialize};

/// Test whether the feed medium permits live shows (ADR 0324 item 8)
#[must_use]
pub fn accepts_medium(medium: Option<&str>) -> bool {
    medium.is_none_or(|value| value.eq_ignore_ascii_case("music"))
        || crate::medium_problem::is_podcast(medium)
}

/// The status of a live item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveStatus {
    /// The show has not started.
    Pending,
    /// The show is on air.
    Live,
    /// The show is over.
    Ended,
}

impl LiveStatus {
    /// Read the text of a `status` attribute. A text that is not a status
    /// gives none.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "pending" => Some(Self::Pending),
            "live" => Some(Self::Live),
            "ended" => Some(Self::Ended),
            _ => None,
        }
    }

    /// The text of the status in a feed.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Live => "live",
            Self::Ended => "ended",
        }
    }
}

/// A status change that is not permitted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveError {
    message: String,
}

impl std::fmt::Display for LiveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for LiveError {}

/// How serious a problem of a live item is (ADR 0161 item 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LiveProblemLevel {
    /// The write stops.
    Refusal,
    /// The write continues.
    Warning,
}

/// A reason why a live item is not correct.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct LiveProblem {
    /// The `guid` of the live item. It is empty when the item has none.
    pub guid: String,
    /// The field with the problem: `start`, `end`, `stream`, `contentLink`,
    /// `socket.io`, `musicindex` or `status`.
    pub field: String,
    /// Whether the problem stops the write.
    pub level: LiveProblemLevel,
    /// The text for the user.
    pub text: String,
    /// The server media type for a stream type refusal (ADR 0187 item 3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server_type: Option<String>,
    /// The server type label for a stream type refusal (ADR 0187 item 3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server_type_label: Option<String>,
}

/// Make a live item with a new UUID v4 `guid`, the status `pending`, the
/// title and the start time.
#[must_use]
pub fn new_live_item(title: &str, start: &str) -> LiveItem {
    let mut live = LiveItem {
        status: Some(LiveStatus::Pending.as_str().to_owned()),
        start: Some(start.to_owned()),
        ..LiveItem::default()
    };
    live.item.title = Some(title.to_owned());
    live.item.guid = Some(uuid::Uuid::new_v4().to_string());
    live
}

/// Make a planned show from an ended show (ADR 0380 items 56 to 58). The new
/// show has its own GUID. It gets the content that repeats, and nothing that
/// belongs to the event of the ended show.
///
/// # Errors
///
/// Gives an error when the show has not ended.
pub fn next_live_item(ended: &LiveItem, title: &str, start: &str) -> Result<LiveItem, LiveError> {
    if ended.status.as_deref().and_then(LiveStatus::parse) != Some(LiveStatus::Ended) {
        return Err(LiveError {
            message: "Only an ended show gives the next show.".to_owned(),
        });
    }
    let mut live = new_live_item(title, start);
    let old = &ended.item;
    live.item.description.clone_from(&old.description);
    live.item.explicit.clone_from(&old.explicit);
    live.item.enclosure.clone_from(&old.enclosure);
    live.item.alternate_enclosures = new_entries(&old.alternate_enclosures);
    for alternate in &mut live.item.alternate_enclosures {
        alternate.value.sources = new_entries(&alternate.value.sources);
    }
    live.item.image.clone_from(&old.image);
    live.item.images = new_entries(&old.images);
    live.item.persons = new_entries(&old.persons);
    for person in &mut live.item.persons {
        // The write permits a bad key only in the show that has it on the host.
        // `npub_text` keeps each key that it can convert.
        let key = person.value.npub.as_deref();
        person.value.npub = key.and_then(crate::nostr_events::npub_text);
    }
    live.item.fundings = new_entries(&old.fundings);
    live.item.license.clone_from(&old.license);
    live.item.values = new_entries(&old.values);
    for block in &mut live.item.values {
        block.value.recipients = new_entries(&block.value.recipients);
        // A time split belongs to the timeline of the ended show.
        block.value.time_splits.clear();
    }
    live.item
        .values
        .retain(|block| !block.value.recipients.is_empty());
    live.content_links = new_entries(&ended.content_links);
    Ok(live)
}

/// Copy the entries of a list as new entries, with no key and no source.
fn new_entries<T: Clone>(entries: &[Entry<T>]) -> Vec<Entry<T>> {
    entries
        .iter()
        .map(|entry| Entry::new(entry.value.clone()))
        .collect()
}

/// Change the status of a live item. Only `pending` to `live` and `live`
/// to `ended` are permitted.
///
/// # Errors
///
/// Gives an error for each other change, or when the item has no status
/// that [`LiveStatus::parse`] accepts.
pub fn set_status(item: &mut LiveItem, next: LiveStatus, now: i64) -> Result<(), LiveError> {
    let current = item.status.as_deref().and_then(LiveStatus::parse);
    let permitted = matches!(
        (current, next),
        (Some(LiveStatus::Pending), LiveStatus::Live) | (Some(LiveStatus::Live), LiveStatus::Ended)
    );
    if !permitted {
        let from = current.map_or("no status", LiveStatus::as_str);
        return Err(LiveError {
            message: format!("A show cannot change from {from} to {}.", next.as_str()),
        });
    }
    item.status = Some(next.as_str().to_owned());
    if next == LiveStatus::Ended
        && (item.end.as_deref().is_none_or(|end| end.trim().is_empty())
            || item
                .end
                .as_deref()
                .and_then(parse_time)
                .is_some_and(|end| end > now))
    {
        item.end = Some(crate::datetime::format_rfc3339(crate::datetime::Moment {
            seconds: now,
            offset_minutes: 0,
        }));
    }
    Ok(())
}

/// The most characters of the address of a live value.
pub const MAX_LIVE_VALUE_URI: usize = 2048;
/// The most characters of the protocol of a live value.
pub const MAX_LIVE_VALUE_PROTOCOL: usize = 64;

/// Check the address and the protocol of a live value (task 072d). The
/// rule has no test for an empty text, because a draft can hold a value that
/// the user did not finish.
///
/// # Errors
///
/// Gives an error for an address of more than [`MAX_LIVE_VALUE_URI`]
/// characters, a protocol of more than [`MAX_LIVE_VALUE_PROTOCOL`]
/// characters, or a control character in either.
pub fn check_live_value(uri: &str, protocol: &str) -> Result<(), LiveError> {
    let refuse = |message: String| Err(LiveError { message });
    if uri.chars().count() > MAX_LIVE_VALUE_URI {
        return refuse(format!(
            "The live value address has more than {MAX_LIVE_VALUE_URI} characters."
        ));
    }
    if protocol.chars().count() > MAX_LIVE_VALUE_PROTOCOL {
        return refuse(format!(
            "The live value protocol has more than {MAX_LIVE_VALUE_PROTOCOL} characters."
        ));
    }
    if uri.chars().chain(protocol.chars()).any(char::is_control) {
        return refuse("The live value has a control character.".to_owned());
    }
    Ok(())
}

/// The most characters of the protocol of a granted live value (ADR 0110
/// item 26).
pub const MAX_GRANTED_PROTOCOL: usize = 32;

/// The origin of a live value address as `scheme://host[:port]`, in
/// lowercase, with no default port. Gives `None` when the text is not a
/// `https` or `wss` address, or when it has a user name or a password.
fn origin_of(text: &str) -> Option<String> {
    let uri: ureq::http::Uri = text.parse().ok()?;
    let scheme = uri.scheme_str()?.to_ascii_lowercase();
    if scheme != "https" && scheme != "wss" {
        return None;
    }
    let authority = uri.authority()?;
    let host = authority.host();
    if authority.as_str().contains('@') || host.is_empty() {
        return None;
    }
    // A port that is not a number of a port must not count as the default port.
    let has_port_text = authority.as_str().len() > host.len();
    if has_port_text && authority.port_u16().is_none() {
        return None;
    }
    Some(match authority.port_u16() {
        None | Some(443) => format!("{scheme}://{}", host.to_ascii_lowercase()),
        Some(port) => format!("{scheme}://{}:{port}", host.to_ascii_lowercase()),
    })
}

/// The origin of a live value origin text: the scheme, the host and the
/// port, with no path, query, fragment or user name. The scheme must be
/// `https` or `wss` (ADR 0110 item 24). Gives the origin in the form that
/// [`check_granted_live_value`] compares, or `None`.
#[must_use]
pub fn normalize_origin(text: &str) -> Option<String> {
    let rest = text.split_once("://")?.1;
    if rest.is_empty()
        || rest.contains(['/', '?', '#', '@'])
        || text.chars().any(char::is_whitespace)
    {
        return None;
    }
    origin_of(text)
}

/// Check the live value that a connected app sets under a show grant
/// (ADR 0110 item 26). `origin` is the live value origin that the grant
/// keeps. The check first applies [`check_live_value`]. Then it refuses a
/// protocol that is not 1 to [`MAX_GRANTED_PROTOCOL`] characters of
/// letters, digits, `.` and `-`, and an address whose origin is not
/// `origin`.
///
/// # Errors
///
/// Gives an error in each of those conditions.
pub fn check_granted_live_value(uri: &str, protocol: &str, origin: &str) -> Result<(), LiveError> {
    check_live_value(uri, protocol)?;
    let refuse = |message: &str| {
        Err(LiveError {
            message: message.to_owned(),
        })
    };
    let protocol_ok = !protocol.is_empty()
        && protocol.chars().count() <= MAX_GRANTED_PROTOCOL
        && protocol
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    if !protocol_ok {
        return refuse(
            "The live value protocol must have 1 to 32 characters: letters, digits, dots and hyphens.",
        );
    }
    if origin_of(uri).as_deref() != Some(origin) {
        return refuse("The live value address is not on the live value origin of the app.");
    }
    Ok(())
}

/// Set the first live value with this protocol, or add a new value.
pub fn set_live_value(item: &mut LiveItem, protocol: &str, uri: &str) {
    if let Some(entry) = item
        .live_values
        .iter_mut()
        .find(|entry| entry.protocol.as_deref() == Some(protocol))
    {
        entry.uri = Some(uri.to_owned());
    } else {
        item.live_values.push(Entry::new(crate::feed::LiveValue {
            uri: Some(uri.to_owned()),
            protocol: Some(protocol.to_owned()),
        }));
    }
}

/// The Socket.IO address of the show that a Music Index address names
/// (ADR 0380 item 46). It is on the same relay and has the same event ID.
///
/// Gives `None` when the text does not have the form
/// `https://HOST/v1/liveitems/EVENT_ID` of musicindex-live-relay ADR 0015
/// R-MI-1.
#[must_use]
pub fn socket_io_address(music_index: &str) -> Option<String> {
    let origin = origin_of(music_index).filter(|origin| origin.starts_with("https://"))?;
    let uri: ureq::http::Uri = music_index.parse().ok()?;
    // The parser drops a fragment, thus the text itself is examined for it.
    if uri.query().is_some() || music_index.contains('#') {
        return None;
    }
    let event_id = uri.path().strip_prefix("/v1/liveitems/")?;
    let is_event_id = !event_id.is_empty()
        && event_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        // The relay uses these names for other routes.
        && !["reserved", "health", "info"].contains(&event_id);
    is_event_id.then(|| format!("{origin}/event?event_id={event_id}"))
}

/// The address of the first `musicindex` value, which is the one that the
/// user edits (ADR 0380 item 44). A value with no address gives an empty text.
fn music_index_value(item: &LiveItem) -> Option<&str> {
    item.live_values
        .iter()
        .find(|entry| entry.protocol.as_deref() == Some("musicindex"))
        .map(|entry| entry.uri.as_deref().unwrap_or_default())
}

/// Set the Socket.IO value from the Music Index value, when the show has no
/// Socket.IO address (ADR 0380 item 46). An address that is there stays,
/// because it can be on a server that is not a Music Index relay.
pub fn fill_socket_io(item: &mut LiveItem) {
    let has_socket_io = item.live_values.iter().any(|entry| {
        entry.protocol.as_deref() == Some("socket.io")
            && entry
                .uri
                .as_deref()
                .is_some_and(|uri| !uri.trim().is_empty())
    });
    if has_socket_io {
        return;
    }
    if let Some(filled) = music_index_value(item).and_then(socket_io_address) {
        set_live_value(item, "socket.io", &filled);
    }
}

/// Remove the first live value with this protocol.
pub fn remove_live_value(item: &mut LiveItem, protocol: Option<&str>) {
    if let Some(index) = item
        .live_values
        .iter()
        .position(|entry| entry.protocol.as_deref() == protocol)
    {
        item.live_values.remove(index);
    }
}

/// Check the live value of each live item of a feed with
/// [`check_live_value`].
///
/// # Errors
///
/// Gives the first error of [`check_live_value`].
pub fn check_live_values(feed: &Feed) -> Result<(), LiveError> {
    for Entry { value: live, .. } in &feed.live_items {
        for value in &live.live_values {
            check_live_value(
                value.uri.as_deref().unwrap_or_default(),
                value.protocol.as_deref().unwrap_or_default(),
            )?;
        }
    }
    Ok(())
}

/// The stream types that each extension of a stream address accepts (ADR 0161
/// item 3).
const STREAM_TYPES: &[(&str, &[&str])] = &[
    (
        "m3u8",
        &[
            "application/x-mpegurl",
            "application/vnd.apple.mpegurl",
            "audio/mpegurl",
            "audio/x-mpegurl",
        ],
    ),
    ("mp3", &["audio/mpeg", "audio/mp3"]),
    ("aac", &["audio/aac", "audio/aacp"]),
    ("m4a", &["audio/mp4", "audio/x-m4a"]),
    ("ogg", &["audio/ogg", "application/ogg"]),
    ("opus", &["audio/ogg", "audio/opus"]),
    ("mpd", &["application/dash+xml"]),
];

/// One entry of the stream type menu (ADR 0162 item 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct StreamTypeOption {
    /// The text of the menu entry.
    pub label: &'static str,
    /// The stream type that the entry sets.
    pub media_type: &'static str,
}

/// The stream types of the menu. The UI adds the entry **Other...** itself
/// (ADR 0162 item 4).
pub const STREAM_TYPE_MENU: &[StreamTypeOption] = &[
    StreamTypeOption {
        label: "HLS",
        media_type: "application/x-mpegURL",
    },
    StreamTypeOption {
        label: "MP3",
        media_type: "audio/mpeg",
    },
    StreamTypeOption {
        label: "AAC",
        media_type: "audio/aac",
    },
    StreamTypeOption {
        label: "M4A",
        media_type: "audio/mp4",
    },
    StreamTypeOption {
        label: "Ogg",
        media_type: "audio/ogg",
    },
    StreamTypeOption {
        label: "DASH",
        media_type: "application/dash+xml",
    },
];

/// The stream type that Studio suggests for each extension (ADR 0162
/// item 5). Each type is the first type of the extension in
/// [`STREAM_TYPES`], and it agrees with the table of ADR 0161 item 3.
const SUGGESTED_TYPES: &[(&str, &str)] = &[
    ("m3u8", "application/x-mpegURL"),
    ("mp3", "audio/mpeg"),
    ("aac", "audio/aac"),
    ("m4a", "audio/mp4"),
    ("ogg", "audio/ogg"),
    ("opus", "audio/ogg"),
    ("mpd", "application/dash+xml"),
];

/// The stream type for the extension of a stream address, or `None` when
/// the extension is not in the table of ADR 0161 item 3 (ADR 0162 item 5).
#[must_use]
pub fn suggested_stream_type(url: &str) -> Option<&'static str> {
    let ext = address_extension(url.trim())?;
    SUGGESTED_TYPES
        .iter()
        .find(|(e, _)| *e == ext)
        .map(|(_, media_type)| *media_type)
}

/// The type that a stream check fills: the menu type of ADR 0162 item 4
/// when the type of the stream server is a name of the same type in the
/// table of ADR 0161 item 3, or else the type of the server as it is.
/// For example `application/vnd.apple.mpegurl` gives `application/x-mpegURL`.
#[must_use]
pub fn filled_stream_type(server_type: &str) -> String {
    let base = server_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    STREAM_TYPES
        .iter()
        .filter(|(ext, _)| *ext != "opus")
        .find(|(_, accepted)| accepted.contains(&base.as_str()))
        .and_then(|(ext, _)| SUGGESTED_TYPES.iter().find(|(e, _)| e == ext))
        .map_or_else(|| server_type.trim().to_owned(), |(_, t)| (*t).to_owned())
}

/// The name of a stream type for a person: the label of its menu entry
/// (ADR 0162 item 4), or the type as it is when no menu entry has it.
#[must_use]
pub fn stream_type_label(media_type: &str) -> String {
    let filled = filled_stream_type(media_type);
    STREAM_TYPE_MENU
        .iter()
        .find(|o| o.media_type.eq_ignore_ascii_case(&filled))
        .map_or(filled, |o| o.label.to_owned())
}

/// The warning of a stream check when the type that the stream server
/// sends does not agree with the stream type of the show (ADR 0162 item
/// 9). It names each type with its menu label (item 10). Two names of one
/// type in the table of ADR 0161 item 3 agree. A blank stream type gives no
/// warning, because the check fills it.
#[must_use]
pub fn stream_type_warning(
    server_type: &str,
    media_type: Option<&str>,
    language: Language,
) -> Option<String> {
    let current = media_type.map(str::trim).filter(|t| !t.is_empty())?;
    let server = server_type.trim();
    if server.is_empty() || stream_types_agree(server, current) {
        return None;
    }
    Some(text::text(
        language,
        "stream-type-warning",
        &[
            ("server", Value::Text(&stream_type_label(server))),
            ("current", Value::Text(&stream_type_label(current))),
        ],
    ))
}

/// The extension of the last path part of an address, in lowercase. The
/// query and the fragment do not count. An address with no path has none.
fn address_extension(url: &str) -> Option<String> {
    let url = url.split(['?', '#']).next().unwrap_or(url);
    let after_scheme = url.split_once("://").map_or(url, |(_, rest)| rest);
    let (_, path) = after_scheme.split_once('/')?;
    let part = path.rsplit('/').next().unwrap_or(path);
    let (_, ext) = part.rsplit_once('.')?;
    Some(ext.to_ascii_lowercase())
}

/// Whether a stream type agrees with the extension of the stream address.
/// The case and the parameters of the type do not count.
fn stream_type_agrees(ext: &str, media_type: &str) -> bool {
    let Some((_, accepted)) = STREAM_TYPES.iter().find(|(e, _)| *e == ext) else {
        return true;
    };
    let base = media_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    accepted.contains(&base.as_str())
}

/// Whether two stream types name the same type in ADR 0161 item 3.
#[must_use]
pub fn stream_types_agree(left: &str, right: &str) -> bool {
    filled_stream_type(left).eq_ignore_ascii_case(&filled_stream_type(right))
}

fn lacks_socket_io(live: &LiveItem) -> bool {
    let has_protocol = |protocol| {
        live.live_values
            .iter()
            .any(|entry| entry.protocol.as_deref() == Some(protocol))
    };
    has_protocol("musicindex") && !has_protocol("socket.io")
}

/// Make sure that a changed live item has an alternate enclosure for its
/// main stream (ADR 0353 items 2 to 7).
///
/// `before` is the live item before the save, or `None` for a new item.
/// An item with no change or with no stream address does not change. The
/// function compares addresses as exact text.
pub fn keep_stream_alternate(before: Option<&LiveItem>, live: &mut LiveItem) {
    if before == Some(live) {
        return;
    }
    let Some(enclosure) = live.item.enclosure.as_ref() else {
        return;
    };
    let Some(address) = enclosure
        .url
        .as_deref()
        .filter(|url| !url.trim().is_empty())
    else {
        return;
    };
    let old_enclosure = before.and_then(|item| item.item.enclosure.as_ref());
    let old_address = old_enclosure.and_then(|enclosure| enclosure.url.as_deref());
    let address_changed = old_address.is_some_and(|old| old != address);
    let type_changed = old_enclosure.is_some_and(|old| old.media_type != enclosure.media_type);
    let mut found = false;
    for alternate in &mut live.item.alternate_enclosures {
        let mut moved = false;
        if address_changed {
            for source in &mut alternate.value.sources {
                if source.uri.as_deref() == old_address {
                    source.value.uri = Some(address.to_owned());
                    moved = true;
                }
            }
        }
        let matches = alternate
            .sources
            .iter()
            .any(|source| source.uri.as_deref() == Some(address));
        if moved || (!address_changed && type_changed && matches) {
            alternate.value.media_type.clone_from(&enclosure.media_type);
        }
        alternate.value.default = (matches && !found).then(|| "true".to_owned());
        found |= matches;
    }
    if !found {
        live.item.alternate_enclosures.insert(
            0,
            Entry::new(crate::feed::AlternateEnclosure {
                media_type: enclosure.media_type.clone(),
                default: Some("true".to_owned()),
                sources: vec![Entry::new(crate::feed::Source {
                    uri: Some(address.to_owned()),
                    content_type: None,
                })],
                ..Default::default()
            }),
        );
    }
}

/// The sentence about the stream of a live item, when it prevents a write.
fn stream_problem(live: &LiveItem, language: Language) -> Option<String> {
    let enclosure = live.item.enclosure.as_ref();
    let url = enclosure
        .and_then(|e| e.url.as_deref())
        .map(str::trim)
        .filter(|u| !u.is_empty());
    let media_type = enclosure
        .and_then(|e| e.media_type.as_deref())
        .map(str::trim)
        .filter(|t| !t.is_empty());
    match (url, media_type) {
        (None, _) => Some(text::text(language, "live-no-stream", &[])),
        (Some(_), None) => Some(text::text(language, "live-no-stream-type", &[])),
        (Some(url), Some(ty)) => address_extension(url)
            .filter(|ext| !stream_type_agrees(ext, ty))
            .map(|ext| {
                text::text(
                    language,
                    "live-type-extension",
                    &[("type", Value::Text(ty)), ("extension", Value::Text(&ext))],
                )
            }),
    }
}

/// Give the problems of the live items of a feed, with their sentences in
/// `language`.
#[must_use]
pub fn problems(feed: &Feed, language: Language) -> Vec<LiveProblem> {
    use LiveProblemLevel::{Refusal, Warning};
    let mut found = Vec::new();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| {
            i64::try_from(duration.as_secs()).unwrap_or(i64::MAX)
        });
    for Entry { value: live, .. } in &feed.live_items {
        let mut add = |level: LiveProblemLevel, field: &str, text: String| {
            found.push(LiveProblem {
                guid: live.item.guid.clone().unwrap_or_default(),
                field: field.to_owned(),
                level,
                text,
                server_type: None,
                server_type_label: None,
            });
        };
        if lacks_socket_io(live) {
            add(
                Warning,
                "socket.io",
                text::text(language, "live-add-socket-io", &[]),
            );
        }
        if music_index_value(live).is_some_and(|uri| socket_io_address(uri).is_none()) {
            add(
                Warning,
                "musicindex",
                text::text(language, "live-music-index-form", &[]),
            );
        }
        // A blank start is the same as no start, because the editor can
        // send an empty text.
        if live.start.as_deref().is_none_or(|s| s.trim().is_empty()) {
            add(Refusal, "start", text::text(language, "live-no-start", &[]));
        }
        if let Some(start) = live.start.as_deref().filter(|s| !s.trim().is_empty())
            && parse_time(start).is_none()
        {
            add(
                Refusal,
                "start",
                text::text(language, "live-start-no-zone", &[]),
            );
        }
        if let Some(end) = live.end.as_deref().filter(|s| !s.trim().is_empty())
            && parse_time(end).is_none()
        {
            add(
                Refusal,
                "end",
                text::text(language, "live-end-no-zone", &[]),
            );
        }
        if let (Some(start), Some(end)) = (
            live.start.as_deref().and_then(parse_time),
            live.end.as_deref().and_then(parse_time),
        ) && end < start
        {
            add(
                Warning,
                "end",
                text::text(language, "live-ends-before-start", &[]),
            );
        }
        if live.status.as_deref() == Some(LiveStatus::Ended.as_str())
            && live
                .end
                .as_deref()
                .and_then(parse_time)
                .is_some_and(|end| end > now)
        {
            add(
                Warning,
                "end",
                text::text(language, "live-ended-in-future", &[]),
            );
        }
        if let Some(text) = stream_problem(live, language) {
            add(Refusal, "stream", text);
        }
        if live.content_links.is_empty() {
            add(
                Warning,
                "contentLink",
                text::text(language, "live-no-content-link", &[]),
            );
        }
        if live.status.as_deref().and_then(LiveStatus::parse).is_none() {
            add(
                Refusal,
                "status",
                text::text(language, "live-bad-status", &[]),
            );
        }
    }
    found
}

/// The fields that a feed grant permits (ADR 0328 item 6).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveItemFields {
    /// The title.
    pub title: Option<String>,
    /// The description.
    pub description: Option<String>,
    /// The image address.
    pub image: Option<String>,
    /// The start time with its time zone.
    pub start: Option<String>,
    /// The end time with its time zone.
    pub end: Option<String>,
    /// The stream enclosure.
    pub enclosure: Option<LiveEnclosure>,
    /// The content link.
    pub content_link: Option<LiveContentLink>,
    /// The item payment block.
    pub value: Option<LiveItemValue>,
}

/// The stream of a live item.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveEnclosure {
    /// The stream address.
    pub url: Option<String>,
    /// The media type.
    #[serde(rename = "type")]
    pub media_type: Option<String>,
    /// The length in bytes.
    pub length: Option<String>,
}

/// A link to the live show page.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveContentLink {
    /// The page address.
    pub url: Option<String>,
    /// The link text.
    pub text: Option<String>,
}

/// The payment block of a live item.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveItemValue {
    /// The payment type.
    #[serde(rename = "type")]
    pub value_type: Option<String>,
    /// The payment method.
    pub method: Option<String>,
    /// The suggested amount.
    pub suggested: Option<String>,
    /// The payment recipients.
    #[serde(default)]
    pub recipients: Vec<LiveRecipient>,
}

/// One payment recipient.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveRecipient {
    /// The recipient name.
    pub name: Option<String>,
    /// The recipient type.
    #[serde(rename = "type")]
    pub recipient_type: Option<String>,
    /// The payment address.
    pub address: Option<String>,
    /// The share of the payment.
    pub split: Option<String>,
    /// Whether the recipient takes a fee.
    pub fee: Option<String>,
    /// The custom record key.
    pub custom_key: Option<String>,
    /// The custom record value.
    pub custom_value: Option<String>,
}

impl LiveEnclosure {
    fn to_feed(&self) -> crate::feed::Enclosure {
        crate::feed::Enclosure {
            url: self.url.clone(),
            media_type: self.media_type.clone(),
            length: self.length.clone(),
        }
    }
}

impl LiveContentLink {
    fn to_feed(&self) -> Entry<crate::feed::ContentLink> {
        Entry::new(crate::feed::ContentLink {
            href: self.url.clone(),
            label: self.text.clone().unwrap_or_default(),
        })
    }
}

impl LiveItemValue {
    fn to_feed(&self) -> Entry<crate::feed::ValueBlock> {
        Entry::new(crate::feed::ValueBlock {
            value_type: self.value_type.clone(),
            method: self.method.clone(),
            suggested: self.suggested.clone(),
            recipients: self
                .recipients
                .iter()
                .map(|r| {
                    Entry::new(crate::feed::Recipient {
                        name: r.name.clone(),
                        recipient_type: r.recipient_type.clone(),
                        address: r.address.clone(),
                        split: r.split.clone(),
                        fee: r.fee.clone(),
                        custom_key: r.custom_key.clone(),
                        custom_value: r.custom_value.clone(),
                    })
                })
                .collect(),
            time_splits: Vec::new(),
        })
    }
}

/// One field of a JSON merge patch (RFC 7396, ADR 0328 item 6). A missing
/// field keeps its value, `null` clears it, and a value replaces it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum FieldPatch<T> {
    /// The field is missing: keep the value.
    #[default]
    Keep,
    /// The field is `null`: remove the value.
    Clear,
    /// The field has a value: replace the value.
    Set(T),
}

impl<T> FieldPatch<T> {
    /// Is the field missing from the patch?
    #[must_use]
    pub const fn is_keep(&self) -> bool {
        matches!(self, Self::Keep)
    }

    /// Apply the patch to an optional value.
    pub fn apply_to<U>(&self, target: &mut Option<U>, convert: impl FnOnce(&T) -> U) {
        match self {
            Self::Keep => {}
            Self::Clear => *target = None,
            Self::Set(value) => *target = Some(convert(value)),
        }
    }
}

impl<T: Serialize> Serialize for FieldPatch<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Keep | Self::Clear => serializer.serialize_none(),
            Self::Set(value) => serializer.serialize_some(value),
        }
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for FieldPatch<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // A missing field never calls this function: `#[serde(default)]`
        // gives `Keep`.
        Ok(Option::<T>::deserialize(deserializer)?.map_or(Self::Clear, Self::Set))
    }
}

/// The body of a change of a live item under a feed grant: a JSON merge
/// patch of the fields of ADR 0328 item 6.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveItemPatch {
    /// The title. A live item needs a title, so `null` is refused.
    #[serde(default, skip_serializing_if = "FieldPatch::is_keep")]
    pub title: FieldPatch<String>,
    /// The description.
    #[serde(default, skip_serializing_if = "FieldPatch::is_keep")]
    pub description: FieldPatch<String>,
    /// The image address.
    #[serde(default, skip_serializing_if = "FieldPatch::is_keep")]
    pub image: FieldPatch<String>,
    /// The start time. A live item needs it, so `null` is refused.
    #[serde(default, skip_serializing_if = "FieldPatch::is_keep")]
    pub start: FieldPatch<String>,
    /// The end time.
    #[serde(default, skip_serializing_if = "FieldPatch::is_keep")]
    pub end: FieldPatch<String>,
    /// The stream. A live item needs it (ADR 0161), so `null` is refused.
    #[serde(default, skip_serializing_if = "FieldPatch::is_keep")]
    pub enclosure: FieldPatch<LiveEnclosure>,
    /// The content link.
    #[serde(default, skip_serializing_if = "FieldPatch::is_keep")]
    pub content_link: FieldPatch<LiveContentLink>,
    /// The item value block. With `null`, the value block of the channel
    /// applies (ADR 0328 item 9).
    #[serde(default, skip_serializing_if = "FieldPatch::is_keep")]
    pub value: FieldPatch<LiveItemValue>,
}

impl LiveItemPatch {
    /// The first field that a live item needs and that the patch clears.
    #[must_use]
    pub const fn cleared_required(&self) -> Option<&'static str> {
        if matches!(self.title, FieldPatch::Clear) {
            Some("title")
        } else if matches!(self.start, FieldPatch::Clear) {
            Some("start")
        } else if matches!(self.enclosure, FieldPatch::Clear) {
            Some("enclosure")
        } else {
            None
        }
    }

    /// Apply the patch. The caller refuses a patch with
    /// [`Self::cleared_required`] first.
    pub fn apply(&self, live: &mut LiveItem) {
        self.title.apply_to(&mut live.item.title, String::clone);
        self.description
            .apply_to(&mut live.item.description, String::clone);
        self.image.apply_to(&mut live.item.image, String::clone);
        self.start.apply_to(&mut live.start, String::clone);
        self.end.apply_to(&mut live.end, String::clone);
        self.enclosure
            .apply_to(&mut live.item.enclosure, LiveEnclosure::to_feed);
        match &self.content_link {
            FieldPatch::Keep => {}
            FieldPatch::Clear => live.content_links.clear(),
            FieldPatch::Set(link) => live.content_links = vec![link.to_feed()],
        }
        match &self.value {
            FieldPatch::Keep => {}
            FieldPatch::Clear => live.item.values.clear(),
            FieldPatch::Set(value) => live.item.values = vec![value.to_feed()],
        }
    }
}

impl LiveItemFields {
    /// Apply only the fields that the request supplies.
    pub fn apply(&self, live: &mut LiveItem) {
        macro_rules! set {
            ($source:expr, $target:expr) => {
                if let Some(value) = $source {
                    $target = Some(value.clone());
                }
            };
        }
        set!(&self.title, live.item.title);
        set!(&self.description, live.item.description);
        set!(&self.image, live.item.image);
        set!(&self.start, live.start);
        set!(&self.end, live.end);
        if let Some(enclosure) = &self.enclosure {
            live.item.enclosure = Some(enclosure.to_feed());
        }
        if let Some(link) = &self.content_link {
            live.content_links = vec![link.to_feed()];
        }
        if let Some(value) = &self.value {
            live.item.values = vec![value.to_feed()];
        }
    }

    /// Read the permitted fields of a live item.
    #[must_use]
    pub fn from_live(live: &LiveItem) -> Self {
        Self {
            title: live.item.title.clone(),
            description: live.item.description.clone(),
            image: live.item.image.clone(),
            start: live.start.clone(),
            end: live.end.clone(),
            enclosure: live.item.enclosure.as_ref().map(|e| LiveEnclosure {
                url: e.url.clone(),
                media_type: e.media_type.clone(),
                length: e.length.clone(),
            }),
            content_link: live.content_links.first().map(|l| LiveContentLink {
                url: l.href.clone(),
                text: Some(l.label.clone()),
            }),
            value: live.item.values.first().map(|v| LiveItemValue {
                value_type: v.value_type.clone(),
                method: v.method.clone(),
                suggested: v.suggested.clone(),
                recipients: v
                    .recipients
                    .iter()
                    .map(|r| LiveRecipient {
                        name: r.name.clone(),
                        recipient_type: r.recipient_type.clone(),
                        address: r.address.clone(),
                        split: r.split.clone(),
                        fee: r.fee.clone(),
                        custom_key: r.custom_key.clone(),
                        custom_value: r.custom_value.clone(),
                    })
                    .collect(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feed::Enclosure;

    fn stream(url: &str, media_type: &str) -> Enclosure {
        Enclosure {
            url: Some(url.to_owned()),
            media_type: Some(media_type.to_owned()),
            ..Default::default()
        }
    }

    /// A feed with one live item that has a stream and a content link.
    fn feed_with_stream(url: &str, media_type: &str) -> Feed {
        let mut live = new_live_item("Show", "2026-11-01T10:00:00Z");
        live.item.enclosure = Some(stream(url, media_type));
        live.content_links
            .push(Entry::new(crate::feed::ContentLink {
                href: Some("https://example.com/show".to_owned()),
                ..Default::default()
            }));
        let mut feed = Feed::default();
        feed.live_items.push(Entry::new(live));
        feed
    }

    fn alternate(addresses: &[&str]) -> Entry<crate::feed::AlternateEnclosure> {
        Entry::new(crate::feed::AlternateEnclosure {
            media_type: Some("audio/mpeg".into()),
            length: Some("123".into()),
            bitrate: Some("128000".into()),
            title: Some("Stream".into()),
            rel: Some("alternate".into()),
            default: Some("false".into()),
            sources: addresses
                .iter()
                .map(|address| {
                    Entry::new(crate::feed::Source {
                        uri: Some((*address).into()),
                        content_type: Some("audio/mpeg".into()),
                    })
                })
                .collect(),
        })
    }

    #[test]
    fn adr_0353_new_stream_gets_only_the_required_attributes() {
        for (address, media_type) in [
            ("https://example.com/live.mp3", "audio/mpeg"),
            ("https://example.com/live.m3u8", "application/x-mpegURL"),
        ] {
            let mut live = feed_with_stream(address, media_type)
                .live_items
                .remove(0)
                .value;
            live.item.enclosure.as_mut().unwrap().length = Some("123".into());
            let before = live.clone();
            keep_stream_alternate(None, &mut live);
            assert_eq!(live.item.alternate_enclosures.len(), 1);
            assert_eq!(
                live.item.alternate_enclosures[0].value,
                crate::feed::AlternateEnclosure {
                    media_type: Some(media_type.into()),
                    default: Some("true".into()),
                    sources: vec![Entry::new(crate::feed::Source {
                        uri: Some(address.into()),
                        content_type: None,
                    })],
                    ..Default::default()
                }
            );
            live.item.alternate_enclosures.clear();
            assert_eq!(live, before);
        }
    }

    #[test]
    fn adr_0353_unchanged_or_missing_stream_stays_unchanged() {
        let live = feed_with_stream("https://example.com/live.mp3", "audio/mpeg")
            .live_items
            .remove(0)
            .value;
        let mut unchanged = live.clone();
        keep_stream_alternate(Some(&live), &mut unchanged);
        assert_eq!(unchanged, live);
        for enclosure in [
            None,
            Some(Enclosure::default()),
            Some(stream(" ", "audio/mpeg")),
        ] {
            let mut missing = live.clone();
            missing.item.enclosure = enclosure;
            missing
                .item
                .alternate_enclosures
                .push(alternate(&["other"]));
            let expected = missing.clone();
            keep_stream_alternate(Some(&live), &mut missing);
            assert_eq!(missing, expected);
        }
    }

    #[test]
    fn adr_0353_address_change_moves_each_exact_source_and_keeps_other_values() {
        let old = "https://example.com/live.mp3";
        let new = "https://example.com/live.m3u8";
        let mut before = feed_with_stream(old, "audio/mpeg")
            .live_items
            .remove(0)
            .value;
        before.item.alternate_enclosures = vec![
            alternate(&[
                "https://example.com/LIVE.mp3",
                "https://example.com/live.mp3 ",
            ]),
            alternate(&[old, "other", old]),
            alternate(&[old]),
        ];
        let mut live = before.clone();
        live.item.enclosure = Some(stream(new, "application/x-mpegURL"));
        keep_stream_alternate(Some(&before), &mut live);
        let mut expected = before.clone();
        expected.item.enclosure = live.item.enclosure.clone();
        expected.item.alternate_enclosures[0].value.default = None;
        for (index, alternate) in expected
            .item
            .alternate_enclosures
            .iter_mut()
            .enumerate()
            .skip(1)
        {
            alternate.value.media_type = Some("application/x-mpegURL".into());
            alternate.value.default = (index == 1).then(|| "true".into());
            for source in &mut alternate.value.sources {
                if source.uri.as_deref() == Some(old) {
                    source.value.uri = Some(new.into());
                }
            }
        }
        assert_eq!(live, expected);
    }

    #[test]
    fn adr_0353_type_change_updates_each_match_and_only_the_first_is_default() {
        let address = "https://example.com/live";
        let mut before = feed_with_stream(address, "audio/mpeg")
            .live_items
            .remove(0)
            .value;
        before.item.alternate_enclosures = vec![
            alternate(&["other"]),
            alternate(&[address]),
            alternate(&[address]),
        ];
        let mut live = before.clone();
        live.item.enclosure.as_mut().unwrap().media_type = Some("audio/aac".into());
        keep_stream_alternate(Some(&before), &mut live);
        let mut expected = before.clone();
        expected.item.enclosure = live.item.enclosure.clone();
        for (index, alternate) in expected.item.alternate_enclosures.iter_mut().enumerate() {
            alternate.value.default = (index == 1).then(|| "true".into());
            if index > 0 {
                alternate.value.media_type = Some("audio/aac".into());
            }
        }
        assert_eq!(live, expected);
    }

    #[test]
    fn adr_0353_title_change_reuses_a_match_or_inserts_before_other_streams() {
        let address = "https://example.com/live.mp3";
        for matches in [false, true] {
            let mut before = feed_with_stream(address, "audio/mpeg")
                .live_items
                .remove(0)
                .value;
            before.item.alternate_enclosures = vec![alternate(&["other"])];
            if matches {
                before.item.alternate_enclosures.push(alternate(&[address]));
            }
            let mut live = before.clone();
            live.item.title = Some("Changed".into());
            keep_stream_alternate(Some(&before), &mut live);
            assert_eq!(live.item.alternate_enclosures.len(), 2);
            let other_index = usize::from(!matches);
            let mut other = before.item.alternate_enclosures[0].clone();
            other.value.default = None;
            assert_eq!(live.item.alternate_enclosures[other_index], other);
            assert_eq!(
                live.item.alternate_enclosures[1 - other_index]
                    .default
                    .as_deref(),
                Some("true")
            );
            let saved = live.clone();
            keep_stream_alternate(Some(&saved), &mut live);
            assert_eq!(live, saved);
        }
    }

    #[test]
    fn a_live_value_has_a_limit_and_no_control_character() {
        assert!(check_live_value("wss://example.com/value", "socket.io").is_ok());
        assert!(check_live_value("", "").is_ok());
        assert!(check_live_value(&"a".repeat(MAX_LIVE_VALUE_URI), "p").is_ok());
        assert!(check_live_value(&"a".repeat(MAX_LIVE_VALUE_URI + 1), "p").is_err());
        assert!(check_live_value("u", &"a".repeat(MAX_LIVE_VALUE_PROTOCOL + 1)).is_err());
        assert!(check_live_value("wss://a\n.example", "p").is_err());
        assert!(check_live_value("u", "p\u{7}").is_err());
    }

    #[test]
    fn a_granted_live_value_must_be_on_the_origin_of_the_grant() {
        let origin = "wss://live.example.com";
        let check = |uri: &str, protocol: &str| check_granted_live_value(uri, protocol, origin);
        assert!(check("wss://live.example.com/value", "socket.io").is_ok());
        assert!(check("wss://LIVE.example.com:443/v?x=1", "a-b.c").is_ok());
        let cases = [
            ("wss://other.example.com/value", "p", "other host"),
            ("ws://live.example.com/value", "p", "ws scheme"),
            ("https://live.example.com/value", "p", "other scheme"),
            ("wss://live.example.com:8443/value", "p", "other port"),
            ("wss://live.example.com@evil.example/", "p", "user name"),
            ("wss://user@live.example.com/", "p", "user name, same host"),
            ("wss://live.example.com.evil.example/", "p", "suffix host"),
            ("/value", "p", "no host"),
            ("", "p", "empty"),
            ("wss://live.example.com/v", "", "empty protocol"),
            ("wss://live.example.com/v", "a b", "space in protocol"),
            ("wss://live.example.com/v", "a/b", "slash in protocol"),
        ];
        for (uri, protocol, name) in cases {
            assert!(
                check(uri, protocol).is_err(),
                "ADR 0110 item 26: a granted live value with {name} must be refused. Fix check_granted_live_value."
            );
        }
        assert!(check(&format!("wss://live.example.com/{}", "a".repeat(2048)), "p").is_err());
        assert!(check("wss://live.example.com/v", &"a".repeat(33)).is_err());
        assert!(check("wss://live.example.com/v", &"a".repeat(32)).is_ok());
        assert!(check("wss://live.example.com/\u{7}", "p").is_err());
    }

    #[test]
    fn an_origin_has_a_scheme_a_host_and_no_path() {
        assert_eq!(
            normalize_origin("https://Live.Example.com").as_deref(),
            Some("https://live.example.com")
        );
        assert_eq!(
            normalize_origin("wss://live.example.com:443").as_deref(),
            Some("wss://live.example.com")
        );
        assert_eq!(
            normalize_origin("https://live.example.com:8443").as_deref(),
            Some("https://live.example.com:8443")
        );
        for text in [
            "http://live.example.com",
            "ws://live.example.com",
            "https://live.example.com/",
            "https://live.example.com/path",
            "https://live.example.com?x=1",
            "https://live.example.com#x",
            "https://user@live.example.com",
            "https://",
            "live.example.com",
            "",
            "https://live example.com",
        ] {
            assert_eq!(normalize_origin(text), None, "{text}");
        }
    }

    #[test]
    fn a_new_live_item_is_pending_with_a_uuid() {
        let live = new_live_item("Show", "2026-11-01T10:00:00Z");
        assert_eq!(live.status.as_deref(), Some("pending"));
        assert_eq!(live.start.as_deref(), Some("2026-11-01T10:00:00Z"));
        assert_eq!(live.item.title.as_deref(), Some("Show"));
        let guid = live.item.guid.unwrap();
        assert!(uuid::Uuid::parse_str(&guid).is_ok());
    }

    #[test]
    fn the_next_show_copies_what_repeats_and_not_the_event() {
        let xml = r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0" xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd"><channel>
<podcast:liveItem status="ended" start="2026-12-18T20:00:00Z" end="2026-12-18T21:30:00Z">
<title>December</title><description>Songs</description><guid>old</guid><pubDate>Fri, 18 Dec 2026 20:00:00 GMT</pubDate>
<itunes:explicit>true</itunes:explicit><itunes:image href="https://example.com/a.jpg"/><podcast:episode>4</podcast:episode>
<enclosure url="https://example.com/live.mp3" type="audio/mpeg" length="0"/>
<podcast:alternateEnclosure type="audio/mpeg" default="true"><podcast:source uri="https://example.com/live.mp3"/></podcast:alternateEnclosure>
<podcast:person role="host">Ana</podcast:person><podcast:transcript url="https://example.com/t.srt" type="application/srt"/>
<podcast:liveValue uri="https://example.com/event?event_id=1" protocol="socket.io"/>
<podcast:contentLink href="https://example.com/live">Watch</podcast:contentLink>
<podcast:value type="lightning" method="lnaddress"><podcast:valueRecipient name="Ana" type="lnaddress" address="ana@example.com" split="100"/>
<podcast:valueTimeSplit startTime="60" duration="30"><podcast:valueRecipient name="Bo" type="lnaddress" address="bo@example.com" split="100"/></podcast:valueTimeSplit></podcast:value>
</podcast:liveItem></channel></rss>"#;
        let doc = crate::xml::Document::parse(xml).unwrap();
        let feed = Feed::read(&doc).unwrap();
        let ended = &feed.live_items[0].value;
        assert_eq!(ended.item.values[0].value.time_splits.len(), 1);
        let next = next_live_item(ended, "January", "2027-01-15T20:00:00Z").unwrap();

        assert_eq!(next.status.as_deref(), Some("pending"));
        assert_eq!(next.start.as_deref(), Some("2027-01-15T20:00:00Z"));
        assert_eq!(next.end, None);
        assert_eq!(next.item.title.as_deref(), Some("January"));
        let guid = next.item.guid.as_deref().unwrap();
        assert!(uuid::Uuid::parse_str(guid).is_ok());

        assert_eq!(next.item.description, ended.item.description);
        assert_eq!(next.item.explicit.as_deref(), Some("true"));
        assert_eq!(next.item.enclosure, ended.item.enclosure);
        assert_eq!(next.item.image, ended.item.image);
        assert_eq!(next.item.persons[0].value, ended.item.persons[0].value);
        assert_eq!(
            next.content_links[0].value.href,
            ended.content_links[0].value.href
        );
        let block = &next.item.values[0].value;
        assert_eq!(
            block.recipients[0].value,
            ended.item.values[0].value.recipients[0].value
        );
        assert_eq!(block.time_splits, []);

        assert!(
            next.live_values.is_empty(),
            "ADR 0380 item 58: a live value belongs to one event. Do not copy it in next_live_item."
        );
        assert_eq!(next.item.pub_date, None);
        assert_eq!(next.item.episode, None);
        assert_eq!(next.item.transcripts, []);
        let json = serde_json::to_string(&next).unwrap();
        assert!(!json.contains("\"key\""), "a new entry has no key: {json}");
    }

    #[test]
    fn the_next_show_leaves_out_a_bad_key_and_an_empty_payment_block() {
        // The public key of NIP-19 in its two forms.
        let npub = "npub10elfcs4fr0l0r8af98jlmgdh9c8tcxjvz9qkw038js35mp4dma8qzvjptg";
        let xml = r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel>
<podcast:liveItem status="ended" start="2026-12-18T20:00:00Z"><title>December</title><guid>old</guid>
<podcast:person npub="npub1bad">Ana</podcast:person>
<podcast:person npub="7e7e9c42a91bfef19fa929e5fda1b72e0ebc1a4c1141673e2794234d86addf4e">Bo</podcast:person>
<podcast:value type="lightning" method="keysend"><podcast:valueTimeSplit startTime="60" duration="30"><podcast:valueRecipient name="Bo" type="lnaddress" address="bo@example.com" split="100"/></podcast:valueTimeSplit></podcast:value>
</podcast:liveItem></channel></rss>"#;
        let doc = crate::xml::Document::parse(xml).unwrap();
        let feed = Feed::read(&doc).unwrap();
        let ended = &feed.live_items[0].value;
        assert_eq!(ended.item.persons[0].npub.as_deref(), Some("npub1bad"));
        assert_eq!(ended.item.values.len(), 1);

        let next = next_live_item(ended, "January", "2027-01-15T20:00:00Z").unwrap();
        assert_eq!(next.item.persons[0].name, "Ana");
        assert_eq!(next.item.persons[0].npub, None);
        assert_eq!(next.item.persons[1].npub.as_deref(), Some(npub));
        assert_eq!(next.item.values, []);
    }

    #[test]
    fn only_an_ended_show_gives_the_next_show() {
        for status in [Some("pending"), Some("live"), Some("soon"), None] {
            let show = LiveItem {
                status: status.map(str::to_owned),
                ..LiveItem::default()
            };
            assert!(next_live_item(&show, "Next", "2027-01-15T20:00:00Z").is_err());
        }
    }

    #[test]
    fn a_blank_start_is_a_problem() {
        let mut feed = Feed::default();
        let mut live = new_live_item("Show", " ");
        live.item.enclosure = Some(stream("https://example.com/live.mp3", "audio/mpeg"));
        live.content_links
            .push(Entry::new(crate::feed::ContentLink {
                href: Some("https://example.com/show".to_owned()),
                ..Default::default()
            }));
        feed.live_items.push(Entry::new(live));
        let found = problems(&feed, Language::En);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].text, "This show has no start time.");
    }

    fn feed_with_times(start: &str, end: Option<&str>) -> Feed {
        let mut feed = Feed::default();
        let mut live = new_live_item("Show", start);
        live.end = end.map(str::to_owned);
        live.item.enclosure = Some(stream("https://example.com/live.mp3", "audio/mpeg"));
        live.content_links
            .push(Entry::new(crate::feed::ContentLink {
                href: Some("https://example.com/show".to_owned()),
                ..Default::default()
            }));
        feed.live_items.push(Entry::new(live));
        feed
    }

    #[test]
    fn a_start_with_no_zone_is_a_problem() {
        let found = problems(&feed_with_times("2026-10-30T20:00", None), Language::En);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].field, "start");
        assert_eq!(found[0].text, "The start time is not a time with a zone.");
    }

    #[test]
    fn an_end_that_is_not_a_time_is_a_problem_and_a_blank_end_is_not() {
        let found = problems(
            &feed_with_times("2026-10-30T20:00:00Z", Some("soon")),
            Language::En,
        );
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].field, "end");
        assert_eq!(found[0].text, "The end time is not a time with a zone.");
        assert_eq!(
            problems(
                &feed_with_times("2026-10-30T20:00:00Z", Some(" ")),
                Language::En
            ),
            Vec::new()
        );
        assert_eq!(
            problems(&feed_with_times("2026-10-30T20:00:00Z", None), Language::En),
            Vec::new()
        );
    }

    #[test]
    fn ending_a_show_sets_an_empty_or_future_end_and_keeps_a_past_end() {
        let now = parse_time("2026-11-01T11:00:00Z").unwrap();
        for (end, expected) in [
            (None, "2026-11-01T11:00:00+00:00"),
            (Some("2026-11-01T12:00:00Z"), "2026-11-01T11:00:00+00:00"),
            (Some("2026-11-01T10:30:00Z"), "2026-11-01T10:30:00Z"),
        ] {
            let mut item = new_live_item("Show", "2026-11-01T10:00:00Z");
            item.status = Some("live".to_owned());
            item.end = end.map(str::to_owned);
            set_status(&mut item, LiveStatus::Ended, now).unwrap();
            assert_eq!(
                item.end.as_deref(),
                Some(expected),
                "ADR 0304 item 13: ending a show must set an empty or future end time. Fix set_status."
            );
        }
    }

    #[test]
    fn live_problems_warn_at_the_end_field_for_an_early_or_future_end() {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let future = crate::datetime::format_rfc3339(crate::datetime::Moment {
            seconds: i64::try_from(now).unwrap() + 3600,
            offset_minutes: 0,
        });
        let early = feed_with_times("2026-11-01T12:00:00Z", Some("2026-11-01T11:00:00Z"));
        let found = problems(&early, Language::En);
        assert!(
            found.iter().any(|problem| problem.field == "end"
                && problem.level == LiveProblemLevel::Warning
                && problem.text == "The show ends before it starts."),
            "ADR 0304 item 15: an end before the start must warn at end. Fix problems."
        );
        let mut future_show = feed_with_times("2026-11-01T10:00:00Z", Some(&future));
        future_show.live_items[0].value.status = Some("ended".to_owned());
        let found = problems(&future_show, Language::En);
        assert!(
            found.iter().any(|problem| problem.field == "end"
                && problem.level == LiveProblemLevel::Warning
                && problem.text == "The show has ended, but its end time is in the future."),
            "ADR 0304 item 15: an ended show with a future end must warn at end. Fix problems."
        );
        let correct = feed_with_times("2026-11-01T10:00:00Z", Some("2026-11-01T11:00:00Z"));
        assert!(
            problems(&correct, Language::En)
                .iter()
                .all(|problem| problem.field != "end"),
            "ADR 0304 item 15: a correct show must have no end warning. Fix problems."
        );
    }

    #[test]
    fn the_status_changes_in_one_direction() {
        let mut live = new_live_item("Show", "2026-11-01T10:00:00Z");
        assert!(set_status(&mut live, LiveStatus::Ended, 0).is_err());
        assert_eq!(live.status.as_deref(), Some("pending"));
        set_status(&mut live, LiveStatus::Live, 0).unwrap();
        assert_eq!(live.status.as_deref(), Some("live"));
        let error = set_status(&mut live, LiveStatus::Pending, 0).unwrap_err();
        assert!(error.to_string().contains("live") && error.to_string().contains("pending"));
        set_status(&mut live, LiveStatus::Ended, 0).unwrap();
        assert_eq!(live.status.as_deref(), Some("ended"));
        let error = set_status(&mut live, LiveStatus::Live, 0).unwrap_err();
        assert!(error.to_string().contains("ended") && error.to_string().contains("live"));
        assert_eq!(live.status.as_deref(), Some("ended"));
    }

    #[test]
    fn a_status_text_parses_only_when_it_is_a_status() {
        assert_eq!(LiveStatus::parse("live"), Some(LiveStatus::Live));
        assert_eq!(LiveStatus::parse("Live"), None);
        assert_eq!(LiveStatus::Ended.as_str(), "ended");
    }

    #[test]
    fn a_live_item_with_no_content_link_gets_a_warning() {
        let mut feed = feed_with_stream("https://example.com/live.mp3", "audio/mpeg");
        feed.live_items[0].value.content_links.clear();
        let found = problems(&feed, Language::En);
        assert_eq!(
            found.len(),
            1,
            "ADR 0161 item 4: no content link is the only problem. Fix problems."
        );
        assert_eq!(found[0].field, "contentLink");
        assert_eq!(found[0].level, LiveProblemLevel::Warning);
        assert_eq!(found[0].text, "This show has no content link.");
    }

    #[test]
    fn a_new_live_item_has_no_stream_and_no_content_link() {
        let mut feed = Feed::default();
        feed.live_items
            .push(Entry::new(new_live_item("Show", "2026-11-01T10:00:00Z")));
        let found = problems(&feed, Language::En);
        let fields: Vec<_> = found.iter().map(|p| (p.field.as_str(), p.level)).collect();
        assert_eq!(
            fields,
            [
                ("stream", LiveProblemLevel::Refusal),
                ("contentLink", LiveProblemLevel::Warning)
            ]
        );
        assert_eq!(found[0].text, "This show has no stream address.");
    }

    #[test]
    fn a_live_item_with_no_usable_stream_gets_a_refusal() {
        let no_type = |url: &str| {
            let mut feed = feed_with_stream(url, "audio/mpeg");
            feed.live_items[0]
                .value
                .item
                .enclosure
                .as_mut()
                .unwrap()
                .media_type = None;
            feed
        };
        let mut no_enclosure = feed_with_stream("https://example.com/live.mp3", "audio/mpeg");
        no_enclosure.live_items[0].value.item.enclosure = None;
        let mut no_url = feed_with_stream("x", "audio/mpeg");
        no_url.live_items[0]
            .value
            .item
            .enclosure
            .as_mut()
            .unwrap()
            .url = None;
        let cases = [
            (
                "no enclosure",
                no_enclosure,
                "This show has no stream address.",
            ),
            ("no url", no_url, "This show has no stream address."),
            (
                "blank url",
                feed_with_stream("  ", "audio/mpeg"),
                "This show has no stream address.",
            ),
            (
                "no type",
                no_type("https://example.com/live.mp3"),
                "Choose a stream type, or click Check to get the type from the stream server.",
            ),
            (
                "blank type",
                feed_with_stream("https://example.com/live.mp3", " "),
                "Choose a stream type, or click Check to get the type from the stream server.",
            ),
            (
                "type that disagrees",
                feed_with_stream("https://example.com/live.m3u8", "audio/mpeg"),
                "The stream type audio/mpeg does not agree with the stream address, which ends in .m3u8.",
            ),
        ];
        for (name, feed, text) in cases {
            let found = problems(&feed, Language::En);
            assert_eq!(
                found.len(),
                1,
                "ADR 0161 items 1 to 3: a show with {name} must give one refusal. Fix problems."
            );
            assert_eq!(found[0].field, "stream", "{name}");
            assert_eq!(found[0].level, LiveProblemLevel::Refusal, "{name}");
            assert_eq!(found[0].text, text, "{name}");
        }
    }

    #[test]
    fn a_stream_type_that_agrees_or_has_no_known_extension_gives_no_problem() {
        let cases = [
            (
                "https://example.com/pc20/livestream?format=.mp3",
                "audio/mpeg",
            ),
            ("https://example.com/pc20/livestream#.m3u8", "audio/mpeg"),
            ("https://stream.example.com/live", "audio/mpeg"),
            ("https://stream.example.com", "audio/mpeg"),
            ("https://stream.example.com/live.pls", "audio/x-scpls"),
            ("https://example.com/a.b/live", "audio/aac"),
            (
                "https://example.com/live.M3U8",
                "application/vnd.apple.mpegurl; charset=x",
            ),
            ("https://example.com/live.m3u8?token=1", " Audio/X-MpegURL "),
            ("https://example.com/live.mp3", "audio/mp3"),
            ("https://example.com/live.opus", "audio/opus"),
            ("https://example.com/live.mpd", "application/dash+xml"),
        ];
        for (url, media_type) in cases {
            assert_eq!(
                problems(&feed_with_stream(url, media_type), Language::En),
                Vec::new(),
                "ADR 0161 item 3: {url} with {media_type} must give no problem. Fix address_extension or stream_type_agrees."
            );
        }
    }

    #[test]
    fn a_stream_type_message_gives_the_type_as_written_and_the_extension_in_lowercase() {
        let found = problems(
            &feed_with_stream("https://example.com/live.MP3?x=1", "Audio/AAC; q=1"),
            Language::En,
        );
        assert_eq!(found.len(), 1);
        assert_eq!(
            found[0].text,
            "The stream type Audio/AAC; q=1 does not agree with the stream address, which ends in .mp3."
        );
    }

    #[test]
    fn a_live_item_with_no_start_and_a_wrong_status_has_two_problems() {
        let mut live = new_live_item("Show", "x");
        live.start = None;
        live.status = Some("soon".into());
        live.item.enclosure = Some(stream("https://example.com/live.mp3", "audio/mpeg"));
        live.content_links
            .push(Entry::new(crate::feed::ContentLink::default()));
        let mut feed = Feed::default();
        feed.live_items.push(Entry::new(live));
        let fields: Vec<_> = problems(&feed, Language::En)
            .into_iter()
            .map(|p| p.field)
            .collect();
        assert_eq!(fields, ["start", "status"]);
    }

    #[test]
    fn the_suggested_type_follows_the_extension_and_agrees_with_the_table() {
        for (url, want) in [
            ("https://a.example/live.m3u8", "application/x-mpegURL"),
            ("https://a.example/live.MP3?x=1", "audio/mpeg"),
            ("https://a.example/a.aac", "audio/aac"),
            ("https://a.example/a.m4a#t", "audio/mp4"),
            ("https://a.example/a.ogg", "audio/ogg"),
            ("https://a.example/a.opus", "audio/ogg"),
            ("https://a.example/a.mpd", "application/dash+xml"),
        ] {
            assert_eq!(suggested_stream_type(url), Some(want), "{url}");
            let ext = address_extension(url).unwrap();
            assert!(stream_type_agrees(&ext, want), "{url}");
        }
        assert_eq!(suggested_stream_type("https://a.example/live"), None);
        assert_eq!(suggested_stream_type("https://a.example/a.wav"), None);
        assert_eq!(suggested_stream_type("https://a.example/a?x=.mp3"), None);
        assert_eq!(suggested_stream_type(""), None);
    }

    #[test]
    fn each_menu_type_is_a_type_that_the_table_accepts_for_its_extension() {
        assert_eq!(STREAM_TYPE_MENU.len(), 6);
        assert_eq!(
            filled_stream_type("application/vnd.apple.mpegurl"),
            "application/x-mpegURL"
        );
        assert_eq!(filled_stream_type("audio/x-m4a"), "audio/mp4");
        assert_eq!(filled_stream_type("audio/opus"), "audio/opus");
        assert_eq!(filled_stream_type("audio/x-custom"), "audio/x-custom");
        assert_eq!(stream_type_label("audio/mp3"), "MP3");
        assert_eq!(stream_type_label("audio/x-custom"), "audio/x-custom");
        assert_eq!(
            stream_type_warning("audio/mpeg", Some("application/x-mpegURL"), Language::En)
                .as_deref(),
            Some("The stream server sends MP3, but the stream type is HLS.")
        );
        // ADR 0162 item 10: a type with no menu entry keeps its name.
        assert_eq!(
            stream_type_warning("audio/x-custom", Some("audio/mpeg"), Language::En).as_deref(),
            Some("The stream server sends audio/x-custom, but the stream type is MP3.")
        );
        assert_eq!(
            stream_type_warning("audio/mpeg", Some("audio/mp3"), Language::En),
            None
        );
        assert_eq!(
            stream_type_warning(
                "application/vnd.apple.mpegurl",
                Some("application/x-mpegURL"),
                Language::En
            ),
            None
        );
        assert_eq!(
            stream_type_warning("audio/mpeg", Some(" "), Language::En),
            None
        );
        assert_eq!(stream_type_warning("audio/mpeg", None, Language::En), None);
        for (ext, suggested) in SUGGESTED_TYPES {
            assert!(stream_type_agrees(ext, suggested));
        }
    }
}
