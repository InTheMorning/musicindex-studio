//! Folder layouts and file lists of file hosts (ADR 0339 items 22 to 30).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::collection::{Collection, CollectionError, ConnectorId, FeedRow};
use crate::feed::Feed;
use crate::inventory::{self, Hosts};
use crate::text::{self, Message};
use musicindex_language::Language;

/// A folder pattern found in the feeds of a host
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pattern {
    /// The path with a release folder marker.
    pub media: String,
    /// Set when the release folder contains the feed file.
    pub feed_inside: bool,
}

/// The folder layout of a host
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Layout {
    /// Artist and release folders.
    #[default]
    #[serde(alias = "label_artist_release")]
    ArtistRelease,
    /// One folder for each release.
    Release,
    /// All files in one folder.
    Flat,
    /// One pattern found on the host.
    Found(Pattern),
    /// Different patterns. Existing releases keep their paths.
    Mixed,
}

fn decode(value: Option<&str>) -> Layout {
    value
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or_default()
}

/// The selected layout, or the last detected layout
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub fn current(collection: &Collection, id: ConnectorId) -> Result<Layout, CollectionError> {
    let (selected, found) = collection.host_layout_values(id)?;
    if selected.is_none() && collection.host_patterns(id)?.is_empty() {
        return Ok(Layout::default());
    }
    Ok(decode(selected.as_deref().or(found.as_deref())))
}

/// Read the most recent recorded feed model
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub(crate) fn model(
    collection: &Collection,
    row: &FeedRow,
) -> Result<Option<Feed>, CollectionError> {
    let bytes = if let Some(draft) = collection.draft(row.id)? {
        Some(draft.draft_xml)
    } else {
        recorded_xml(collection, row)?
    };
    Ok(read_model(bytes))
}

fn read_model(bytes: Option<Vec<u8>>) -> Option<Feed> {
    bytes
        .and_then(|bytes| crate::xml::Document::parse_bytes(&bytes).ok())
        .and_then(|document| Feed::read(&document).ok())
}

pub(crate) fn recorded_xml(
    collection: &Collection,
    row: &FeedRow,
) -> Result<Option<Vec<u8>>, CollectionError> {
    if let Some(root) = collection.library_root()?
        && let Some(folder) = row.folder.as_deref()
        && let Ok(library) = crate::library::Library::open(&root)
    {
        if let Some(path) = row.path.as_deref()
            && let Ok(bytes) = library.read_feed_xml(folder, name(path))
        {
            return Ok(Some(bytes));
        }
        if let Some(host) = row.connector_id
            && crate::address::links_by_address(&collection.connector(host)?)
            && let Some(url) = row.public_url.as_deref()
            && let Ok(bytes) = library.read_feed_xml(folder, name(url))
        {
            return Ok(Some(bytes));
        }
    }
    if let Some(bytes) = collection.written_xml(row.id)? {
        return Ok(Some(bytes));
    }
    if let Some(bytes) = collection.recorded_snapshot_xml(row)? {
        return Ok(Some(bytes));
    }
    if let Some(draft) = collection.draft(row.id)?
        && draft.base_version.is_some()
        && draft.base_version == row.last_version
    {
        return Ok(Some(draft.base_xml));
    }
    // A read of a connected feed can record a version with no snapshot. The
    // newest snapshot then still gives the folders of the host.
    collection
        .snapshots(row.id)?
        .first()
        .map(|snapshot| collection.snapshot_xml(row.id, snapshot.id))
        .transpose()
}

fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

fn name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn stem(path: &str) -> &str {
    let file = name(path);
    file.rsplit_once('.').map_or(file, |(stem, _)| stem)
}

fn join(parts: &[&str]) -> String {
    parts
        .iter()
        .filter(|part| !part.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("/")
}

pub(crate) fn address_path(base: Option<&str>, address: &str) -> Option<String> {
    let address = crate::media::plain_address(address);
    if let Some(path) = address.strip_prefix("pending:") {
        return Some(path.to_owned());
    }
    let base = base?;
    let url = url::Url::parse(&address).ok()?;
    let root = url::Url::parse(&format!("{}/", base.trim_end_matches('/'))).ok()?;
    if url.origin() != root.origin() {
        return None;
    }
    let path = url.path().strip_prefix(root.path())?;
    decode_path(path)
}

pub(crate) fn decode_path(path: &str) -> Option<String> {
    let mut bytes = Vec::new();
    let mut source = path.bytes();
    while let Some(byte) = source.next() {
        bytes.push(if byte == b'%' {
            let high = char::from(source.next()?).to_digit(16)?;
            let low = char::from(source.next()?).to_digit(16)?;
            u8::try_from(high * 16 + low).ok()?
        } else {
            byte
        });
    }
    String::from_utf8(bytes).ok()
}

/// Find a folder pattern without moving a file
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub fn detect(collection: &Collection, id: ConnectorId) -> Result<(), CollectionError> {
    let known: BTreeSet<i64> = collection
        .host_feed_patterns(id)?
        .iter()
        .map(|(feed, _)| feed.0)
        .collect();
    for row in collection
        .feeds()?
        .iter()
        .filter(|row| row.connector_id == Some(id) && !known.contains(&row.id.0))
    {
        record_pattern(collection, id, row, model(collection, row)?.as_ref())?;
    }
    update_found(collection, id)
}

/// Find the layout after a feed gets its file host
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub(crate) fn detect_feed(
    collection: &Collection,
    feed: crate::collection::FeedId,
) -> Result<(), CollectionError> {
    let row = collection.feed(feed)?;
    if let Some(id) = row.connector_id {
        record_pattern(collection, id, &row, model(collection, &row)?.as_ref())?;
        update_found(collection, id)?;
    }
    Ok(())
}

fn layout_model(collection: &Collection, row: &FeedRow) -> Result<Option<Feed>, CollectionError> {
    Ok(match recorded_xml(collection, row)? {
        Some(bytes) => read_model(Some(bytes)),
        None => collection
            .draft(row.id)?
            .and_then(|draft| read_model(Some(draft.base_xml))),
    })
}

/// Find the layout after the read of a feed
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub(crate) fn detect_with_model(
    collection: &Collection,
    id: ConnectorId,
    read: Option<(crate::collection::FeedId, &Feed)>,
) -> Result<(), CollectionError> {
    if let Some((feed, model)) = read {
        record_pattern(collection, id, &collection.feed(feed)?, Some(model))?;
        update_found(collection, id)
    } else {
        detect(collection, id)
    }
}

fn record_pattern(
    collection: &Collection,
    id: ConnectorId,
    row: &FeedRow,
    model: Option<&Feed>,
) -> Result<(), CollectionError> {
    let host = collection.connector(id)?;
    let config: serde_json::Value = serde_json::from_str(&host.config).unwrap_or_default();
    let base = crate::address::folder_url(&host);
    let pattern = if host.kind == "manual" && config["keeps_names"] != true {
        None
    } else {
        model
            .map(|model| -> Result<_, CollectionError> {
                let artist = page_stem(collection, model, "artist")?;
                let label = page_stem(collection, model, "label")?;
                Ok(pattern_of(
                    row,
                    model,
                    base.as_deref(),
                    id,
                    &artist,
                    &label,
                    crate::address::links_by_address(&host),
                ))
            })
            .transpose()?
            .flatten()
    };
    let value = pattern
        .map(|pattern| serde_json::to_string(&pattern))
        .transpose()
        .map_err(|error| {
            CollectionError::with_kind(
                crate::collection::CollectionErrorKind::Database,
                error.to_string(),
            )
        })?;
    collection.put_host_feed_pattern(id, row.id, value.as_deref())
}

fn pattern_of(
    row: &FeedRow,
    model: &Feed,
    base: Option<&str>,
    host: ConnectorId,
    artist: &str,
    label: &str,
    links_by_address: bool,
) -> Option<Layout> {
    let path = row.path.as_deref()?;
    let folders = audio_addresses(model)
        .filter(|address| {
            !inventory::is_placeholder_address(address) || inventory::host_of(row) == Some(host)
        })
        .filter_map(|address| {
            if links_by_address && !inventory::is_placeholder_address(&address) {
                crate::address::path_below(base?, &address)
            } else {
                address_path(base, &address)
            }
        })
        .map(|path| parent(&path).to_owned())
        .collect::<BTreeSet<_>>();
    if folders.is_empty() {
        return None;
    }
    if folders.len() != 1 {
        return Some(Layout::Mixed);
    }
    let folder = folders.into_iter().next()?;
    let inside = folder == parent(path);
    if !inside && parent(path) != parent(&folder) {
        return Some(Layout::Mixed);
    }
    let matches = |first, second| first == second || (links_by_address && same_stem(first, second));
    let release = name(&folder);
    let media = if !release.is_empty() && (inside || matches(release, stem(path))) {
        let prefix = parent(&folder)
            .split('/')
            .map(|part| {
                if !artist.is_empty() && matches(part, artist) {
                    "{artist}"
                } else if !label.is_empty() && matches(part, label) {
                    "{label}"
                } else {
                    part
                }
            })
            .collect::<Vec<_>>()
            .join("/");
        join(&[&prefix, "{release}"])
    } else if folder.is_empty() {
        String::new()
    } else {
        return Some(Layout::Mixed);
    };
    Some(Layout::Found(Pattern {
        media,
        feed_inside: inside,
    }))
}

fn audio_addresses(model: &Feed) -> impl Iterator<Item = std::borrow::Cow<'_, str>> {
    model
        .items
        .iter()
        .map(|entry| &entry.value)
        .chain(model.live_items.iter().map(|entry| &entry.value.item))
        .flat_map(|item| {
            item.enclosure
                .as_ref()
                .and_then(|enclosure| enclosure.url.as_deref())
                .into_iter()
                .chain(item.alternate_enclosures.iter().flat_map(|enclosure| {
                    enclosure
                        .sources
                        .iter()
                        .filter_map(|source| source.uri.as_deref())
                }))
        })
        .map(crate::media::plain_address)
}

fn hosted_audio_folders(model: &Feed, base: Option<&str>) -> BTreeSet<String> {
    audio_addresses(model)
        .filter_map(|address| crate::address::path_below(base?, &address))
        .map(|path| parent(&path).to_owned())
        .collect()
}

fn same_stem(first: &str, second: &str) -> bool {
    crate::media::slug_track_title(first) == crate::media::slug_track_title(second)
}

fn update_found(collection: &Collection, id: ConnectorId) -> Result<(), CollectionError> {
    let patterns: Vec<Layout> = collection
        .host_patterns(id)?
        .into_iter()
        .filter_map(|pattern| serde_json::from_str(&pattern).ok())
        .collect();
    let found = patterns.first().cloned().unwrap_or_default();
    let found = if patterns.iter().all(|pattern| *pattern == found) {
        found
    } else {
        Layout::Mixed
    };
    let json = serde_json::to_string(&found).map_err(|error| {
        CollectionError::with_kind(
            crate::collection::CollectionErrorKind::Database,
            error.to_string(),
        )
    })?;
    collection.set_host_layout_value(id, &json, false)
}

/// A refusal of a folder layout change
#[derive(Debug)]
pub enum LayoutError {
    /// A public file locks the layout.
    PublicFiles,
    /// The requested pattern was not found on the host.
    InvalidPattern,
    /// The collection could not be read.
    Collection(CollectionError),
}

impl LayoutError {
    /// The message, with the text that the UI shows.
    #[must_use]
    pub fn message(&self) -> Message {
        match self {
            Self::PublicFiles => text::message("error-layout-public", &[]),
            Self::InvalidPattern => text::message("error-layout-pattern", &[]),
            Self::Collection(error) => error.message(),
        }
    }
}

impl std::fmt::Display for LayoutError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Collection(error) => error.fmt(f),
            _ => self.message().fmt(f),
        }
    }
}
impl std::error::Error for LayoutError {}
impl From<CollectionError> for LayoutError {
    fn from(error: CollectionError) -> Self {
        Self::Collection(error)
    }
}

/// Examine a layout change before a draft changes
///
/// # Errors
/// Gives a typed refusal for public files, an unknown pattern or a collection error.
pub fn check_change(
    collection: &Collection,
    id: ConnectorId,
    layout: &Layout,
) -> Result<(), LayoutError> {
    if has_public_file(collection, id)? {
        return Err(LayoutError::PublicFiles);
    }
    if current(collection, id)? == *layout {
        return Ok(());
    }
    if matches!(layout, Layout::Found(_) | Layout::Mixed) {
        let (_, found) = collection.host_layout_values(id)?;
        if decode(found.as_deref()) != *layout {
            return Err(LayoutError::InvalidPattern);
        }
    }
    Ok(())
}

/// Record a layout selected by the user
///
/// # Errors
/// Gives a typed refusal for a public file or an unknown pattern.
/// Gives a collection error when SQLite fails.
pub fn select(
    collection: &Collection,
    id: ConnectorId,
    layout: &Layout,
) -> Result<(), LayoutError> {
    check_change(collection, id, layout)?;
    let value = serde_json::to_string(layout).map_err(|error| {
        CollectionError::with_kind(
            crate::collection::CollectionErrorKind::Database,
            error.to_string(),
        )
    })?;
    collection.set_host_layout_value(id, &value, true)?;
    Ok(())
}

fn page_stem(collection: &Collection, feed: &Feed, role: &str) -> Result<String, CollectionError> {
    let Some(link) = feed
        .remote_items
        .iter()
        .chain(
            feed.publisher
                .iter()
                .flat_map(|publisher| publisher.remote_items.iter()),
        )
        .find(|link| {
            link.rel.as_deref().is_some_and(|rel| {
                crate::collection::roles_from_rel(rel)
                    .iter()
                    .any(|value| value.as_str() == role)
            })
        })
    else {
        return Ok(String::new());
    };
    let pages = collection.feeds()?;
    let matched = pages.iter().find(|page| match link.feed_guid.as_deref() {
        Some(guid) => page.podcast_guid.as_deref() == Some(guid),
        None => link
            .feed_url
            .as_deref()
            .is_some_and(|url| page.public_url.as_deref() == Some(url)),
    });
    if let Some(page) = matched {
        return Ok(page
            .path
            .as_deref()
            .map(stem)
            .unwrap_or_default()
            .to_owned());
    }
    if let Some(wanted) = link.feed_guid.as_deref() {
        for page in pages.iter().filter(|page| {
            page.podcast_guid
                .as_deref()
                .is_none_or(|guid| guid.starts_with("pending-"))
        }) {
            if model(collection, page)?
                .and_then(|feed| feed.podcast_guid)
                .as_deref()
                == Some(wanted)
            {
                return Ok(page
                    .path
                    .as_deref()
                    .map(stem)
                    .unwrap_or_default()
                    .to_owned());
            }
        }
    }
    Ok(String::new())
}

/// The feed path and media path for a layout
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub fn paths(
    collection: &Collection,
    row: &FeedRow,
    layout: &Layout,
    file: &str,
) -> Result<(String, String), CollectionError> {
    paths_on_host(collection, row.connector_id, row, layout, file)
}

fn paths_on_host(
    collection: &Collection,
    host: Option<ConnectorId>,
    row: &FeedRow,
    layout: &Layout,
    file: &str,
) -> Result<(String, String), CollectionError> {
    let path = row.path.as_deref().unwrap_or("release.xml");
    if let Some(host) = host
        && let connector = collection.connector(host)?
        && crate::address::links_by_address(&connector)
        && let Some(feed) = read_model(recorded_xml(collection, row)?)
    {
        let base = crate::address::folder_url(&connector);
        let folders = hosted_audio_folders(&feed, base.as_deref());
        if folders.len() == 1
            && let Some(folder) = folders.first()
        {
            return Ok((path.to_owned(), join(&[folder, file])));
        }
    }
    let model = model(collection, row)?;
    let artist = model
        .as_ref()
        .map(|feed| page_stem(collection, feed, "artist"))
        .transpose()?
        .unwrap_or_default();
    let label = model
        .as_ref()
        .map(|feed| page_stem(collection, feed, "label"))
        .transpose()?
        .unwrap_or_default();
    let is_release = model.as_ref().is_none_or(|feed| {
        !matches!(feed.medium.as_deref(), Some("publisher" | "podcast"))
            && !crate::person_feed::is_person_medium(feed.medium.as_deref())
    });
    let style = path_style(collection, host, layout)?;
    Ok(format_paths(
        path, &artist, &label, layout, file, is_release, &style,
    ))
}

pub(crate) fn person_feed_path(
    collection: &Collection,
    host: ConnectorId,
    path: &str,
) -> Result<String, CollectionError> {
    let layout = current(collection, host)?;
    let style = path_style(collection, Some(host), &layout)?;
    Ok(format_paths(path, "", "", &layout, "", false, &style).0)
}

fn path_style(
    collection: &Collection,
    host: Option<ConnectorId>,
    layout: &Layout,
) -> Result<PathStyle, CollectionError> {
    match (host, layout) {
        (Some(host), Layout::Found(pattern)) => name_style(collection, host, pattern),
        _ => Ok(PathStyle::default()),
    }
}

#[derive(Clone, Copy)]
enum LetterCase {
    Lower,
    Upper,
    Title,
}

const WORD_SEPARATORS: [char; 4] = ['-', '_', ' ', '.'];

struct NameStyle {
    separators: BTreeSet<char>,
    cases: [bool; 3],
}

impl Default for NameStyle {
    fn default() -> Self {
        Self {
            separators: BTreeSet::new(),
            cases: [true; 3],
        }
    }
}

impl NameStyle {
    fn observe(&mut self, name: &str) {
        self.separators
            .extend(name.chars().filter(|c| WORD_SEPARATORS.contains(c)));
        for (possible, case) in
            self.cases
                .iter_mut()
                .zip([LetterCase::Lower, LetterCase::Upper, LetterCase::Title])
        {
            *possible &= name
                .split(WORD_SEPARATORS)
                .all(|word| case.apply(word) == word);
        }
    }

    fn apply(&self, name: &str) -> String {
        let [case] = [LetterCase::Lower, LetterCase::Upper, LetterCase::Title]
            .into_iter()
            .zip(self.cases)
            .filter_map(|(case, possible)| possible.then_some(case))
            .collect::<Vec<_>>()[..]
        else {
            return name.to_owned();
        };
        if self.separators.len() > 1 {
            return name.to_owned();
        }
        let separator = self.separators.first().copied().unwrap_or('-');
        name.split(WORD_SEPARATORS)
            .map(|word| case.apply(word))
            .collect::<Vec<_>>()
            .join(separator.encode_utf8(&mut [0; 4]))
    }
}

impl LetterCase {
    fn apply(self, word: &str) -> String {
        match self {
            Self::Lower => word.to_lowercase(),
            Self::Upper => word.to_uppercase(),
            Self::Title => {
                let mut letters = word.chars();
                letters
                    .next()
                    .into_iter()
                    .flat_map(char::to_uppercase)
                    .chain(letters.flat_map(char::to_lowercase))
                    .collect()
            }
        }
    }
}

#[derive(Default)]
struct PathStyle {
    folder: NameStyle,
    feed: NameStyle,
}

fn name_style(
    collection: &Collection,
    host: ConnectorId,
    pattern: &Pattern,
) -> Result<PathStyle, CollectionError> {
    let mut style = PathStyle::default();
    let connector = collection.connector(host)?;
    if !crate::address::links_by_address(&connector) {
        return Ok(style);
    }
    let base = crate::address::folder_url(&connector);
    for row in collection
        .feeds()?
        .into_iter()
        .filter(|row| row.connector_id == Some(host))
    {
        if row.last_version.is_none() && collection.feed_write(row.id)?.is_none() {
            continue;
        }
        let Some(path) = row.path.as_deref() else {
            continue;
        };
        style.feed.observe(stem(path));
        let Some(feed) = layout_model(collection, &row)? else {
            continue;
        };
        for folder in hosted_audio_folders(&feed, base.as_deref()) {
            for (part, found) in folder.split('/').zip(pattern.media.split('/')) {
                if matches!(found, "{release}" | "{artist}" | "{label}") {
                    style.folder.observe(part);
                }
            }
        }
    }
    Ok(style)
}

fn format_paths(
    path: &str,
    artist: &str,
    label: &str,
    layout: &Layout,
    file: &str,
    is_release: bool,
    style: &PathStyle,
) -> (String, String) {
    let release = style.folder.apply(stem(path));
    let media = match layout {
        Layout::Flat => String::new(),
        Layout::Release => release.clone(),
        Layout::ArtistRelease | Layout::Mixed => join(&[artist, &release]),
        Layout::Found(pattern) => pattern
            .media
            .split('/')
            .map(|part| {
                part.replace("{release}", &release)
                    .replace("{artist}", &style.folder.apply(artist))
                    .replace("{label}", &style.folder.apply(label))
            })
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("/"),
    };
    let feed_folder = match layout {
        Layout::ArtistRelease | Layout::Release | Layout::Mixed if is_release => media.as_str(),
        Layout::Found(pattern) if pattern.feed_inside => media.as_str(),
        _ => parent(&media),
    };
    let feed_stem = style.feed.apply(stem(path));
    let file_name = name(path).strip_prefix(stem(path)).unwrap_or_default();
    (
        join(&[feed_folder, &format!("{feed_stem}{file_name}")]),
        join(&[&media, file]),
    )
}

/// Example paths for a host with no release
#[must_use]
pub fn example(layout: &Layout) -> (String, String) {
    format_paths(
        "release.xml",
        "artist",
        "label",
        layout,
        "Song.mp3",
        true,
        &PathStyle::default(),
    )
}

/// The media path of a new release on a host
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub fn release_path(
    collection: &Collection,
    id: ConnectorId,
    row: &FeedRow,
    file: &str,
) -> Result<String, CollectionError> {
    Ok(paths_on_host(collection, Some(id), row, &current(collection, id)?, file)?.1)
}

/// A recorded write or check proves a public file
///
/// # Errors
/// Gives a collection error when SQLite fails.
pub fn has_public_file(collection: &Collection, id: ConnectorId) -> Result<bool, CollectionError> {
    let host = collection.connector(id)?;
    let config: serde_json::Value = serde_json::from_str(&host.config).unwrap_or_default();
    if host.kind == "manual" && config["keeps_names"] != true {
        return Ok(false);
    }
    if collection
        .setting(&format!("host_public_{}", id.0))?
        .is_some()
    {
        return Ok(true);
    }
    let has_base = crate::address::folder_url(&host).is_some();
    if has_base
        && collection
            .host_files(id)?
            .iter()
            .any(|file| file.sha256.is_some())
    {
        return Ok(true);
    }
    for feed in collection.feeds()? {
        if feed.connector_id == Some(id)
            && (has_base || feed.public_url.is_some())
            && (collection.feed_write(feed.id)?.is_some() || feed.last_version.is_some())
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// One file in the file host sheet
#[derive(Debug, Serialize)]
pub struct HostFile {
    /// The path on the host.
    pub path: String,
    /// The number of bytes.
    pub size: u64,
    /// The titles of feeds that use this file.
    pub used_by: Vec<String>,
    /// The IDs and titles of feeds that use this file.
    pub used_feeds: Vec<crate::host_files::FeedUse>,
    /// The last upload check result. An answer gives its words in `on_site`.
    #[serde(rename = "on_site_state")]
    pub on_site: OnSite,
}

/// The result of the last upload check of a host file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OnSite {
    /// The file at the address is the file of Studio.
    Match,
    /// The file is not at its address yet.
    NotAtAddress,
    /// Studio did not check the file.
    NotChecked,
    /// The address of a feed file gives different bytes.
    Different,
}

impl OnSite {
    /// Gives the words of the result in `language`.
    #[must_use]
    pub fn text(self, language: Language) -> String {
        match self {
            Self::Match => text::text(language, "on-site-match", &[]),
            Self::NotAtAddress => text::text(language, "on-site-not-at-address", &[]),
            Self::NotChecked => text::text(language, "on-site-not-checked", &[]),
            Self::Different => text::text(language, "on-site-different", &[]),
        }
    }
}

/// Show each host file and its feed references
///
/// # Errors
/// Gives an inventory error when the host or collection fails.
pub fn files(
    collection: &Collection,
    hosts: &Hosts,
    id: ConnectorId,
) -> Result<BTreeMap<String, Vec<HostFile>>, inventory::InventoryError> {
    inventory::scan(collection, hosts, id)?;
    recorded_files(collection, hosts, id, Language::En)
}

/// Show the recorded files without a connector read. The feed titles are for a
/// page in `language`.
///
/// # Errors
/// Gives an error when the collection cannot read the files.
pub fn recorded_files(
    collection: &Collection,
    hosts: &Hosts,
    id: ConnectorId,
    language: Language,
) -> Result<BTreeMap<String, Vec<HostFile>>, inventory::InventoryError> {
    let connector = hosts.get(id)?;
    let host_files = collection.host_files(id)?;
    let mut usage: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut address_usage: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let checks = collection
        .setting(&format!("host_checks_{}", id.0))?
        .unwrap_or_default();
    for row in collection.feeds()? {
        let title = row
            .title
            .clone()
            .or_else(|| row.path.clone())
            .unwrap_or_else(|| text::text(language, "untitled-feed", &[]));
        if row.connector_id == Some(id)
            && let Some(path) = &row.path
        {
            usage.entry(path.clone()).or_default().insert(title.clone());
        }
        let addresses = crate::host_files::addresses(collection, &row)?;
        for address in &addresses {
            address_usage
                .entry(crate::media::plain_address(address).into_owned())
                .or_default()
                .insert(title.clone());
        }
        for file in &host_files {
            let address = connector
                .public_url(&file.path)
                .unwrap_or_else(|| inventory::placeholder_address(&file.path));
            if addresses
                .iter()
                .any(|candidate| crate::media::plain_address(candidate) == address)
                && (!inventory::is_placeholder_address(&address)
                    || row.files_connector_id.or(row.connector_id) == Some(id))
            {
                usage
                    .entry(file.path.clone())
                    .or_default()
                    .insert(title.clone());
            }
        }
    }
    let mut groups: BTreeMap<String, Vec<HostFile>> = BTreeMap::new();
    for file in &host_files {
        groups
            .entry(parent(&file.path).to_owned())
            .or_default()
            .push(HostFile {
                size: file.size,
                used_feeds: Vec::new(),
                used_by: usage
                    .remove(&file.path)
                    .unwrap_or_default()
                    .into_iter()
                    .collect(),
                on_site: check_state(checks[&file.path].as_bool()),
                path: file.path.clone(),
            });
    }
    if connector.is_manual() {
        let mut recorded =
            manual_recorded_files(collection, id, &checks, &address_usage, language)?;
        for (path, file) in &mut recorded {
            if let Some(matched) = checks[path].as_bool()
                && (file.on_site != OnSite::Different || matched)
            {
                file.on_site = check_state(Some(matched));
            }
        }
        add_verified_files(collection, id, &checks, &address_usage, &mut recorded)?;
        for (path, file) in recorded {
            groups
                .entry(parent(&path).to_owned())
                .or_default()
                .push(file);
        }
    }
    for file in groups.values_mut().flatten() {
        file.used_feeds = crate::host_files::uses(collection, hosts, id, &file.path, language)?;
    }
    Ok(groups)
}

fn manual_recorded_files(
    collection: &Collection,
    id: ConnectorId,
    checks: &serde_json::Value,
    address_usage: &BTreeMap<String, BTreeSet<String>>,
    language: Language,
) -> Result<BTreeMap<String, HostFile>, inventory::InventoryError> {
    let mut recorded = BTreeMap::<String, HostFile>::new();
    for row in collection.feeds()? {
        let title = row
            .title
            .clone()
            .or(row.path.clone())
            .unwrap_or_else(|| text::text(language, "untitled-feed", &[]));
        let kept = collection.library_file_paths(row.id)?;
        let package =
            crate::manual_upload::saved_folder_package(collection, row.id).map_err(|error| {
                crate::connector::ConnectorError::new(
                    crate::connector::ConnectorErrorKind::Io,
                    error.to_string(),
                )
            })?;
        if row.connector_id == Some(id) {
            if let Some(path) = &row.path {
                let bytes = collection
                    .written_xml(row.id)?
                    .or(collection.draft(row.id)?.map(|draft| draft.draft_xml))
                    .or(collection
                        .manual_upload_session(row.id)?
                        .map(|session| session.feed_xml));
                let addresses = collection.manual_feed_addresses(row.id)?;
                if bytes.is_some() || !addresses.is_empty() {
                    recorded.insert(
                        path.clone(),
                        HostFile {
                            path: path.clone(),
                            size: bytes.as_ref().map_or(0, |bytes| bytes.len() as u64),
                            used_feeds: Vec::new(),
                            used_by: vec![title.clone()],
                            on_site: feed_check_state(checks, path, &addresses),
                        },
                    );
                }
            }
            // A pointer file has the path of the feed and does not stay in the folder.
            for file in package
                .into_iter()
                .filter(|file| file.pointer_url.is_none())
            {
                let size = file.bytes.as_ref().map_or_else(
                    || {
                        file.source
                            .as_ref()
                            .and_then(|path| path.metadata().ok())
                            .map_or(0, |meta| meta.len())
                    },
                    |bytes| bytes.len() as u64,
                );
                recorded.insert(
                    file.path.clone(),
                    HostFile {
                        used_feeds: Vec::new(),
                        path: file.path,
                        size,
                        used_by: vec![title.clone()],
                        on_site: OnSite::NotChecked,
                    },
                );
            }
        }
        for file in collection.library_files(row.id)? {
            let path = kept
                .iter()
                .find(|path| path.connector_id == id && path.library_file_id == file.id)
                .map(|path| path.path.clone());
            if let Some(path) = path {
                let address = crate::address::folder_url(&collection.connector(id)?).map_or_else(
                    || inventory::placeholder_address(&path),
                    |base| format!("{}/{path}", base.trim_end_matches('/')),
                );
                let used_by = if !inventory::is_placeholder_address(&address)
                    || inventory::host_of(&row) == Some(id)
                {
                    address_usage
                        .get(&address)
                        .map(|titles| titles.iter().cloned().collect())
                        .unwrap_or_default()
                } else {
                    Vec::new()
                };
                recorded.insert(
                    path.clone(),
                    HostFile {
                        used_feeds: Vec::new(),
                        path,
                        size: file.size,
                        used_by,
                        on_site: OnSite::NotChecked,
                    },
                );
            }
        }
    }
    Ok(recorded)
}

fn feed_check_state(checks: &serde_json::Value, path: &str, addresses: &[String]) -> OnSite {
    let checked = checks[path].as_bool().or_else(|| {
        addresses
            .iter()
            .find_map(|address| checks[address].as_bool())
    });
    match checked {
        Some(false) => OnSite::Different,
        _ => check_state(checked.or((!addresses.is_empty()).then_some(true))),
    }
}

fn add_verified_files(
    collection: &Collection,
    id: ConnectorId,
    checks: &serde_json::Value,
    address_usage: &BTreeMap<String, BTreeSet<String>>,
    recorded: &mut BTreeMap<String, HostFile>,
) -> Result<(), inventory::InventoryError> {
    for file in collection.manual_host_files(id)? {
        let library_file = collection.library_file(file.library_file_id)?;
        let row = collection.feed(library_file.feed_id)?;
        let path = collection
            .library_file_paths(row.id)?
            .into_iter()
            .find(|path| path.library_file_id == file.library_file_id && path.connector_id == id)
            .map(|path| path.path)
            .or_else(|| {
                crate::address::folder_url(&collection.connector(id).ok()?).and_then(|base| {
                    file.address
                        .strip_prefix(&format!("{}/", base.trim_end_matches('/')))
                        .map(str::to_owned)
                })
            })
            .map_or_else(
                || release_path(collection, id, &row, &library_file.path),
                Ok,
            )?;
        let used_by = address_usage
            .get(&file.address)
            .map(|titles| titles.iter().cloned().collect())
            .or_else(|| recorded.get(&path).map(|file| file.used_by.clone()))
            .unwrap_or_default();
        let matched = checks[&file.address]
            .as_bool()
            .or(checks[&path].as_bool())
            .or(file.matches);
        recorded.insert(
            path.clone(),
            HostFile {
                used_feeds: Vec::new(),
                path,
                size: file.size,
                used_by,
                on_site: check_state(matched),
            },
        );
    }
    Ok(())
}

fn check_state(matches: Option<bool>) -> OnSite {
    match matches {
        Some(true) => OnSite::Match,
        Some(false) => OnSite::NotAtAddress,
        None => OnSite::NotChecked,
    }
}

/// Prepare a folder ZIP without an archive file
///
/// # Errors
/// Gives an inventory error when a file cannot be read or leaves the root folder.
pub fn folder_package(
    collection: &Collection,
    hosts: &Hosts,
    id: ConnectorId,
    root: &std::path::Path,
) -> Result<Vec<crate::manual_upload::PackageFile>, inventory::InventoryError> {
    use crate::connector::{ConnectorError, ConnectorErrorKind};
    let io_error =
        |error: std::io::Error| ConnectorError::new(ConnectorErrorKind::Io, error.to_string());
    let root = root.canonicalize().map_err(io_error)?;
    inventory::scan(collection, hosts, id)?;
    let mut files = Vec::new();
    for file in collection.host_files(id)? {
        let relative = crate::connector::relative_path(&file.path)?;
        let source = root.join(relative).canonicalize().map_err(io_error)?;
        if !source.starts_with(&root) {
            return Err(ConnectorError::new(
                ConnectorErrorKind::InvalidPath,
                "The file is outside the file host folder.",
            )
            .into());
        }
        let sha256 = crate::digest::sha256_file(&source).map_err(io_error)?;
        files.push(crate::manual_upload::PackageFile {
            pointer_url: None,
            path: file.path,
            source: Some(source),
            bytes: None,
            sha256,
            address: None,
        });
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collection::FeedId;
    use crate::connector::{Connector, Expected, LocalFolder};

    fn host(collection: &Collection) -> ConnectorId {
        collection
            .add_connector(
                "local",
                "Files",
                r#"{"root":"unused","base_url":"https://files.example/"}"#,
                None,
            )
            .unwrap()
    }

    fn feed(collection: &mut Collection, host: ConnectorId, path: &str, folder: &str) -> FeedId {
        let id = collection.add_feed(None, Some((host, path))).unwrap();
        let xml = format!(
            r#"<rss><channel><title>{path}</title><item><enclosure url="https://files.example/{folder}/Song.mp3" type="audio/mpeg" length="5"/></item></channel></rss>"#
        );
        collection.record_feed_write(id, 1, None).unwrap();
        collection.record_written_xml(id, xml.as_bytes()).unwrap();
        id
    }

    #[test]
    fn public_folder_layout_and_names_come_from_linked_feed_addresses() {
        let mut collection = Collection::open_in_memory().unwrap();
        let add_release = |collection: &mut Collection, path: &str, enclosure: &str| {
            let url = format!("https://files.example/music/{path}");
            let id = collection.add_feed(Some(&url), None).unwrap();
            let xml = format!(
                r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><title>{path}</title><podcast:guid>{path}</podcast:guid><image><url>https://files.example/music/cover.jpg</url></image><item>{enclosure}</item></channel></rss>"#
            );
            let model = Feed::read(&crate::xml::Document::parse(&xml).unwrap()).unwrap();
            let version = crate::digest::content_version(xml.as_bytes());
            collection.record_state(id, &model, &version).unwrap();
            collection
                .add_snapshot(id, &version, xml.as_bytes())
                .unwrap();
            id
        };
        let first_path = "kulture_collection/Kulture_Collection.xml";
        let first = add_release(
            &mut collection,
            first_path,
            r#"<enclosure url="https://files.example/music/kulture_collection/song.mp3"/>"#,
        );
        let host = collection
            .add_connector(
                "temporary",
                "Upload",
                r#"{"base_url":"https://files.example/music","kept":true}"#,
                None,
            )
            .unwrap();
        let row = collection.feed(first).unwrap();
        assert_eq!(row.connector_id, Some(host));
        assert_eq!(row.path.as_deref(), Some(first_path));

        let layout = current(&collection, host).unwrap();
        assert_eq!(
            layout,
            Layout::Found(Pattern {
                media: "{release}".to_owned(),
                feed_inside: true,
            })
        );
        let id = collection
            .add_feed(None, Some((host, "matt-finlay.xml")))
            .unwrap();
        assert_eq!(
            paths(
                &collection,
                &collection.feed(id).unwrap(),
                &layout,
                "song.mp3"
            )
            .unwrap(),
            (
                "matt_finlay/Matt_Finlay.xml".to_owned(),
                "matt_finlay/song.mp3".to_owned()
            )
        );

        let second_path = "second_release.xml";
        let second = add_release(
            &mut collection,
            second_path,
            r#"<podcast:alternateEnclosure type="audio/flac"><podcast:source uri="https://files.example/music/second_release/song.flac?source=1"/></podcast:alternateEnclosure>"#,
        );
        let row = collection.feed(second).unwrap();
        assert_eq!(row.connector_id, Some(host));
        assert_eq!(row.path.as_deref(), Some(second_path));
        assert_eq!(current(&collection, host).unwrap(), Layout::Mixed);
    }

    #[test]
    fn names_with_different_case_or_separators_use_studio_names() {
        for name in ["UPPER_RELEASE", "third.release"] {
            let mut collection = Collection::open_in_memory().unwrap();
            let host = collection
                .add_connector(
                    "temporary",
                    "Upload",
                    r#"{"base_url":"https://files.example/music"}"#,
                    None,
                )
                .unwrap();
            feed(
                &mut collection,
                host,
                "kulture_collection/kulture_collection.xml",
                "music/kulture_collection",
            );
            let id = collection
                .add_feed(None, Some((host, "matt-finlay.xml")))
                .unwrap();
            let row = collection.feed(id).unwrap();
            detect(&collection, host).unwrap();
            let layout = current(&collection, host).unwrap();
            assert_eq!(
                paths(&collection, &row, &layout, "song.mp3").unwrap(),
                (
                    "matt_finlay/matt_finlay.xml".to_owned(),
                    "matt_finlay/song.mp3".to_owned()
                )
            );
            feed(
                &mut collection,
                host,
                &format!("{name}/{name}.xml"),
                &format!("music/{name}"),
            );
            detect(&collection, host).unwrap();
            assert_eq!(current(&collection, host).unwrap(), layout);
            assert_eq!(
                paths(&collection, &row, &layout, "song.mp3").unwrap(),
                (
                    "matt-finlay/matt-finlay.xml".to_owned(),
                    "matt-finlay/song.mp3".to_owned()
                )
            );
        }
    }

    #[test]
    fn s3_layout_uses_the_written_xml_when_only_the_public_name_is_in_the_library() {
        let mut collection = Collection::open_in_memory().unwrap();
        let root = tempfile::tempdir().unwrap();
        collection
            .set_setting("library_root", &serde_json::json!(root.path()))
            .unwrap();
        let library = crate::library::Library::open(root.path()).unwrap();
        let host = collection.add_connector(
            "s3",
            "S3",
            r#"{"bucket":"music","region":"auto","endpoint":"https://s3.example","url_style":"path","base_url":"https://files.example/music"}"#,
            None,
        ).unwrap();
        let id = collection
            .add_feed(
                Some("https://files.example/music/public.xml"),
                Some((host, "album.xml")),
            )
            .unwrap();
        collection.set_feed_folder(id, "Album").unwrap();
        let written = br#"<rss><channel><title>Album</title><item><enclosure url="https://files.example/music/album/song.mp3"/></item></channel></rss>"#;
        let cached = br#"<rss><channel><title>Album</title><item><enclosure url="https://files.example/music/song.mp3"/></item></channel></rss>"#;
        collection.record_feed_write(id, 1, None).unwrap();
        collection.record_written_xml(id, written).unwrap();
        library
            .write_feed_xml("Album", "public.xml", cached)
            .unwrap();
        detect(&collection, host).unwrap();
        assert_eq!(
            current(&collection, host).unwrap(),
            Layout::Found(Pattern {
                media: "{release}".to_owned(),
                feed_inside: false
            })
        );
    }

    #[test]
    fn a_host_without_a_found_layout_uses_studio_names() {
        let mut collection = Collection::open_in_memory().unwrap();
        let empty_host = collection
            .add_connector(
                "temporary",
                "Empty",
                r#"{"base_url":"https://empty.example/music"}"#,
                None,
            )
            .unwrap();
        let empty_layout = current(&collection, empty_host).unwrap();
        assert_eq!(empty_layout, Layout::default());
        let new_feed = collection
            .add_feed(None, Some((empty_host, "matt-finlay.xml")))
            .unwrap();
        let new_row = collection.feed(new_feed).unwrap();
        assert_eq!(
            paths(&collection, &new_row, &empty_layout, "song.mp3").unwrap(),
            (
                "matt-finlay/matt-finlay.xml".to_owned(),
                "matt-finlay/song.mp3".to_owned()
            )
        );
    }

    #[test]
    fn a_linked_release_keeps_its_hosted_audio_folder() {
        let mut collection = Collection::open_in_memory().unwrap();
        let host = collection
            .add_connector(
                "temporary",
                "Upload",
                r#"{"base_url":"https://files.example/music"}"#,
                None,
            )
            .unwrap();
        let url = "https://files.example/music/kulture_collection/feed.xml";
        let id = collection.add_feed(Some(url), None).unwrap();
        let xml = r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><title>Kulture Collection</title><podcast:guid>12f178a8-ff3c-4dcc-a714-301e5576e7cb</podcast:guid><item><enclosure url="https://files.example/music/audio/kulture_collection/song.mp3"/></item></channel></rss>"#;
        let model = Feed::read(&crate::xml::Document::parse(xml).unwrap()).unwrap();
        let version = crate::digest::content_version(xml.as_bytes());
        collection.record_state(id, &model, &version).unwrap();
        collection
            .add_snapshot(id, &version, xml.as_bytes())
            .unwrap();
        let recovery = xml.replace("audio/kulture_collection", "local");
        collection
            .add_snapshot(
                id,
                &crate::digest::content_version(recovery.as_bytes()),
                recovery.as_bytes(),
            )
            .unwrap();
        let row = collection.feed(id).unwrap();
        assert_eq!(row.connector_id, Some(host));
        assert_eq!(row.path.as_deref(), Some("kulture_collection/feed.xml"));
        assert_eq!(
            paths(&collection, &row, &Layout::Flat, "new.mp3").unwrap(),
            (
                "kulture_collection/feed.xml".to_owned(),
                "audio/kulture_collection/new.mp3".to_owned()
            ),
            "ADR 0370 item 22. Use the hosted audio folder when the newest snapshot is a recovery copy."
        );
    }

    #[test]
    fn a_recorded_version_with_no_snapshot_keeps_the_hosted_audio_folder() {
        let mut collection = Collection::open_in_memory().unwrap();
        let host = host(&collection);
        let id = collection
            .add_feed(None, Some((host, "artist/album.xml")))
            .unwrap();
        let xml = r#"<rss><channel><title>Album</title><item><enclosure url="https://files.example/audio/song.mp3"/></item></channel></rss>"#;
        let model = Feed::read(&crate::xml::Document::parse(xml).unwrap()).unwrap();
        let version = crate::digest::content_version(xml.as_bytes());
        collection
            .add_snapshot(id, &version, xml.as_bytes())
            .unwrap();
        let next = crate::connector::Version::new("next");
        collection.record_state(id, &model, &next).unwrap();
        let row = collection.feed(id).unwrap();
        assert_eq!(
            recorded_xml(&collection, &row).unwrap().as_deref(),
            Some(xml.as_bytes()),
            "ADR 0370 item 22. Use the newest snapshot when no snapshot has the recorded version."
        );
        let base = xml.replace("/audio/", "/new/");
        let draft = crate::collection::DraftRow {
            base_version: Some(next),
            base_xml: base.clone().into_bytes(),
            draft_xml: xml.as_bytes().to_vec(),
        };
        collection.save_draft(id, &draft).unwrap();
        assert_eq!(
            recorded_xml(&collection, &row).unwrap().as_deref(),
            Some(base.as_bytes()),
            "ADR 0370 item 22. Use the draft base with the recorded version before an older snapshot."
        );
    }

    #[test]
    fn detection_uses_audio_and_a_read_keeps_the_feed_path() {
        let mut collection = Collection::open_in_memory().unwrap();
        let host = host(&collection);
        let id = feed(&mut collection, host, "artist/album.xml", "artist/album");
        let xml = r#"<rss xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd" xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><title>Album</title><itunes:image href="https://files.example/pictures/cover.jpg"/><item><enclosure url="https://files.example/artist/album/song.mp3"/><podcast:alternateEnclosure type="audio/flac"><podcast:source uri="https://files.example/artist/album/song.flac"/></podcast:alternateEnclosure></item></channel></rss>"#;
        let with_transcript = xml.replace("</item>", "<podcast:transcript url=\"https://files.example/lyrics/song.txt\" type=\"text/plain\"/></item>");
        let row = collection.feed(id).unwrap();
        let model = |text: &str| Feed::read(&crate::xml::Document::parse(text).unwrap()).unwrap();
        assert_eq!(
            pattern_of(
                &row,
                &model(xml),
                Some("https://files.example/"),
                host,
                "",
                "",
                true,
            ),
            pattern_of(
                &row,
                &model(&with_transcript),
                Some("https://files.example/"),
                host,
                "",
                "",
                true,
            )
        );
        let root = tempfile::tempdir_in(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"),
        )
        .unwrap();
        let connector = LocalFolder::new(root.path(), Some("https://files.example/".to_owned()));
        connector
            .write("artist/album.xml", xml.as_bytes(), &Expected::Absent)
            .unwrap();
        crate::pipeline::refresh(&mut collection, &connector, id).unwrap();
        detect(&collection, host).unwrap();
        assert_eq!(
            current(&collection, host).unwrap(),
            Layout::Found(Pattern {
                media: "artist/{release}".to_owned(),
                feed_inside: false,
            })
        );
        assert_eq!(
            collection.feed(id).unwrap().path.as_deref(),
            Some("artist/album.xml")
        );
        crate::pipeline::place_new_feed(&collection, &connector, id).unwrap();
        assert_eq!(
            collection.feed(id).unwrap().path.as_deref(),
            Some("artist/album.xml")
        );
        let image_only = Feed::read(&crate::xml::Document::parse(
            r"<rss><channel><image><url>https://files.example/artist/album/cover.jpg</url></image></channel></rss>"
        ).unwrap()).unwrap();
        assert_eq!(
            pattern_of(
                &collection.feed(id).unwrap(),
                &image_only,
                Some("https://files.example/"),
                host,
                "",
                "",
                true,
            ),
            None
        );
    }

    #[test]
    fn kept_label_layout_uses_artist_folders() {
        assert_eq!(
            decode(Some(r#"{"kind":"label_artist_release"}"#)),
            Layout::ArtistRelease
        );
        assert_eq!(example(&Layout::Mixed), example(&Layout::ArtistRelease));
    }

    #[test]
    fn detection_finds_common_inside_folders_and_keeps_a_selection() {
        let mut collection = Collection::open_in_memory().unwrap();
        let host = host(&collection);
        assert_eq!(current(&collection, host).unwrap(), Layout::ArtistRelease);
        select(&collection, host, &Layout::Flat).unwrap();
        feed(
            &mut collection,
            host,
            "Songs/Albums/One/feed.xml",
            "Songs/Albums/One",
        );
        feed(
            &mut collection,
            host,
            "Songs/Albums/Two/feed.xml",
            "Songs/Albums/Two",
        );
        detect(&collection, host).unwrap();
        assert_eq!(
            decode(collection.host_layout_values(host).unwrap().1.as_deref()),
            Layout::Found(Pattern {
                media: "Songs/Albums/{release}".to_owned(),
                feed_inside: true
            })
        );
        feed(
            &mut collection,
            host,
            "Elsewhere/Three.xml",
            "Elsewhere/Three",
        );
        detect(&collection, host).unwrap();
        assert_eq!(current(&collection, host).unwrap(), Layout::Flat);
        assert_eq!(
            decode(collection.host_layout_values(host).unwrap().1.as_deref()),
            Layout::Mixed
        );
    }

    #[test]
    fn detection_uses_artist_and_label_stems_as_pattern_fields() {
        for with_label in [false, true] {
            let mut collection = Collection::open_in_memory().unwrap();
            let host = host(&collection);
            for artist in ["first", "second", "third"] {
                let page = collection
                    .add_feed(None, Some((host, &format!("{artist}.xml"))))
                    .unwrap();
                let label = collection
                    .add_feed(None, Some((host, &format!("{artist}-label.xml"))))
                    .unwrap();
                for (id, guid) in [
                    (page, artist.to_owned()),
                    (label, format!("{artist}-label")),
                ] {
                    let xml = format!(
                        r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><podcast:guid>{guid}</podcast:guid></channel></rss>"#
                    );
                    let model = Feed::read(&crate::xml::Document::parse(&xml).unwrap()).unwrap();
                    collection
                        .record_state(id, &model, &crate::connector::Version::new("v1"))
                        .unwrap();
                }
                let folder = if with_label {
                    format!("{artist}-label/{artist}")
                } else {
                    artist.to_owned()
                };
                let path = format!("{folder}/album.xml");
                let release = collection.add_feed(None, Some((host, &path))).unwrap();
                let label_link = if with_label {
                    format!(r#"<podcast:remoteItem rel="label" feedGuid="{artist}-label"/>"#)
                } else {
                    String::new()
                };
                let xml = format!(
                    r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><podcast:publisher><podcast:remoteItem rel="artist" feedGuid="{artist}"/>{label_link}</podcast:publisher><item><enclosure url="https://files.example/{folder}/album/Song.mp3" type="audio/mpeg" length="5"/></item></channel></rss>"#
                );
                collection.record_feed_write(release, 1, None).unwrap();
                collection
                    .record_written_xml(release, xml.as_bytes())
                    .unwrap();
                if artist == "third" {
                    let row = collection.feed(release).unwrap();
                    assert_eq!(
                        paths(
                            &collection,
                            &row,
                            &current(&collection, host).unwrap(),
                            "New.mp3"
                        )
                        .unwrap()
                        .1,
                        format!("{folder}/album/New.mp3")
                    );
                } else {
                    detect(&collection, host).unwrap();
                    assert_eq!(
                        current(&collection, host).unwrap(),
                        Layout::Found(Pattern {
                            media: if with_label {
                                "{label}/{artist}/{release}"
                            } else {
                                "{artist}/{release}"
                            }
                            .to_owned(),
                            feed_inside: false
                        })
                    );
                }
            }
        }
    }

    #[test]
    fn detection_gives_mixed_for_different_patterns() {
        let mut collection = Collection::open_in_memory().unwrap();
        let host = host(&collection);
        feed(&mut collection, host, "Songs/One/feed.xml", "Songs/One");
        feed(&mut collection, host, "Other/Two.xml", "Other/Two");
        detect(&collection, host).unwrap();
        assert_eq!(current(&collection, host).unwrap(), Layout::Mixed);
    }

    #[test]
    fn a_read_uses_the_recorded_patterns_of_other_feeds() {
        let mut collection = Collection::open_in_memory().unwrap();
        let host = host(&collection);
        let first = feed(&mut collection, host, "Songs/One.xml", "Songs/One");
        let second = feed(&mut collection, host, "Songs/Two.xml", "Songs/Two");
        detect(&collection, host).unwrap();
        collection.record_written_xml(first, b"invalid").unwrap();
        let document = crate::xml::Document::parse(r#"<rss><channel><item><enclosure url="https://files.example/Songs/Song.mp3" type="audio/mpeg" length="5"/></item></channel></rss>"#).unwrap();
        let model = Feed::read(&document).unwrap();
        detect_with_model(&collection, host, Some((second, &model))).unwrap();
        assert_eq!(current(&collection, host).unwrap(), Layout::Mixed);
    }

    #[test]
    fn every_layout_gives_feed_and_media_paths() {
        let mut collection = Collection::open_in_memory().unwrap();
        let host = host(&collection);
        let row = collection
            .add_feed(None, Some((host, "album.xml")))
            .unwrap();
        let artist = collection
            .add_feed(None, Some((host, "the-artist.xml")))
            .unwrap();
        let label = collection
            .add_feed(None, Some((host, "the-label.xml")))
            .unwrap();
        let xml = |guid: &str| {
            format!(
                r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><podcast:guid>{guid}</podcast:guid></channel></rss>"#
            )
        };
        // The page GUIDs identify the folder stems.

        for (id, guid) in [(artist, "artist"), (label, "label")] {
            let model = Feed::read(&crate::xml::Document::parse(&xml(guid)).unwrap()).unwrap();
            collection
                .record_state(id, &model, &crate::connector::Version::new("v1"))
                .unwrap();
        }
        let release = r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><podcast:publisher><podcast:remoteItem rel="artist" feedGuid="artist"/><podcast:remoteItem rel="label" feedGuid="label"/></podcast:publisher></channel></rss>"#;
        collection.record_feed_write(row, 1, None).unwrap();
        collection
            .record_written_xml(row, release.as_bytes())
            .unwrap();
        let row = collection.feed(row).unwrap();
        for (layout, expected) in [
            (
                Layout::Found(Pattern {
                    media: "{label}/{artist}/{release}".to_owned(),
                    feed_inside: false,
                }),
                (
                    "the-label/the-artist/album.xml",
                    "the-label/the-artist/album/Song.mp3",
                ),
            ),
            (
                Layout::ArtistRelease,
                ("the-artist/album/album.xml", "the-artist/album/Song.mp3"),
            ),
            (Layout::Release, ("album/album.xml", "album/Song.mp3")),
            (
                Layout::Mixed,
                ("the-artist/album/album.xml", "the-artist/album/Song.mp3"),
            ),
            (Layout::Flat, ("album.xml", "Song.mp3")),
            (
                Layout::Found(Pattern {
                    media: "Songs/{release}".to_owned(),
                    feed_inside: true,
                }),
                ("Songs/album/album.xml", "Songs/album/Song.mp3"),
            ),
        ] {
            let (feed, media) = paths(&collection, &row, &layout, "Song.mp3").unwrap();
            assert_eq!((feed.as_str(), media.as_str()), expected);
        }
        let no_label =
            release.replace("<podcast:remoteItem rel=\"label\" feedGuid=\"label\"/>", "");
        collection
            .record_written_xml(row.id, no_label.as_bytes())
            .unwrap();
        assert_eq!(
            paths(&collection, &row, &Layout::ArtistRelease, "Song.mp3")
                .unwrap()
                .1,
            "the-artist/album/Song.mp3"
        );
    }

    #[test]
    fn a_new_artist_page_supplies_its_stem_and_a_missing_guid_matches_no_page() {
        let mut collection = Collection::open_in_memory().unwrap();
        let host = host(&collection);
        let artist = collection
            .add_feed(None, Some((host, "new-artist.xml")))
            .unwrap();
        let release = collection
            .add_feed(None, Some((host, "album.xml")))
            .unwrap();
        let artist_xml = br#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><podcast:guid>pending-artist</podcast:guid></channel></rss>"#.to_vec();
        collection
            .save_draft(
                artist,
                &crate::collection::DraftRow {
                    base_version: None,
                    base_xml: Vec::new(),
                    draft_xml: artist_xml,
                },
            )
            .unwrap();
        let release_xml = r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><podcast:publisher><podcast:remoteItem rel="HOST, ARTIST" feedGuid="pending-artist"/></podcast:publisher></channel></rss>"#;
        let draft = |xml: &str| crate::collection::DraftRow {
            base_version: None,
            base_xml: Vec::new(),
            draft_xml: xml.as_bytes().to_vec(),
        };
        collection.save_draft(release, &draft(release_xml)).unwrap();
        let row = collection.feed(release).unwrap();
        assert_eq!(
            paths(&collection, &row, &Layout::ArtistRelease, "Song.mp3")
                .unwrap()
                .1,
            "new-artist/album/Song.mp3"
        );
        collection
            .save_draft(
                release,
                &draft(&release_xml.replace(" feedGuid=\"pending-artist\"", "")),
            )
            .unwrap();
        assert_eq!(
            paths(&collection, &row, &Layout::ArtistRelease, "Song.mp3")
                .unwrap()
                .1,
            "album/Song.mp3"
        );
    }

    #[test]
    fn a_recorded_public_write_locks_the_layout() {
        let mut collection = Collection::open_in_memory().unwrap();
        let host = host(&collection);
        let feed = collection
            .add_feed(None, Some((host, "album.xml")))
            .unwrap();
        assert!(!has_public_file(&collection, host).unwrap());
        collection.record_feed_write(feed, 1, None).unwrap();
        assert!(matches!(
            select(&collection, host, &Layout::Flat),
            Err(LayoutError::PublicFiles)
        ));
    }

    #[test]
    fn a_public_copy_locks_a_host_with_no_feed_file() {
        let collection = Collection::open_in_memory().unwrap();
        let host = host(&collection);
        collection
            .put_host_file(host, "Song.mp3", 5, &crate::connector::Stamp::new("v1"))
            .unwrap();
        collection
            .set_host_file_sha(host, "Song.mp3", "12345678")
            .unwrap();
        assert!(matches!(
            select(&collection, host, &Layout::Flat),
            Err(LayoutError::PublicFiles)
        ));
    }

    #[test]
    fn flat_layout_reserves_different_names_before_a_write() {
        let mut collection = Collection::open_in_memory().unwrap();
        let host = host(&collection);
        select(&collection, host, &Layout::Flat).unwrap();
        let first = collection.add_feed(None, Some((host, "one.xml"))).unwrap();
        let second = collection.add_feed(None, Some((host, "two.xml"))).unwrap();
        let a = collection
            .add_library_file(
                first,
                "Song.mp3",
                5,
                Some("11111111"),
                "audio/mpeg",
                true,
                None,
                None,
            )
            .unwrap();
        let b = collection
            .add_library_file(
                second,
                "Song.mp3",
                5,
                Some("22222222"),
                "audio/mpeg",
                true,
                None,
                None,
            )
            .unwrap();
        collection
            .record_library_file_path(a, host, "Song.mp3")
            .unwrap();
        let folder = tempfile::tempdir().unwrap();
        let mut hosts = Hosts::new();
        hosts.insert(host, Box::new(LocalFolder::new(folder.path(), None)));
        let planned = inventory::planned_path(
            &collection,
            &hosts,
            &collection.feed(second).unwrap(),
            &collection.library_file(b).unwrap(),
        )
        .unwrap();
        assert_eq!(planned.path, "Song.22222222.mp3");
    }

    #[test]
    fn file_list_names_feed_references_and_last_checks() {
        let mut collection = Collection::open_in_memory().unwrap();
        let host = host(&collection);
        feed(&mut collection, host, "album.xml", "album");
        let folder = tempfile::tempdir().unwrap();
        let connector = LocalFolder::new(folder.path(), Some("https://files.example/".to_owned()));
        for path in ["album/Song.mp3", "notes.txt"] {
            use crate::connector::Connector as _;
            connector.write(path, b"bytes", &Expected::Absent).unwrap();
        }
        let mut hosts = Hosts::new();
        hosts.insert(host, Box::new(connector));
        collection
            .set_setting(
                &format!("host_checks_{}", host.0),
                &serde_json::json!({"album/Song.mp3": false}),
            )
            .unwrap();
        let files = files(&collection, &hosts, host).unwrap();
        assert_eq!(files["album"][0].used_by, ["album.xml"]);
        assert_eq!(files["album"][0].on_site, OnSite::NotAtAddress);
        assert_eq!(files[""][0].used_by, Vec::<String>::new());
        assert_eq!(files[""][0].on_site, OnSite::NotChecked);
        assert_eq!(
            OnSite::Different.text(Language::En),
            "Different on the site"
        );
    }
}
