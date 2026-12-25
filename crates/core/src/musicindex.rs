//! The musicindex API (Stophammer): feed addresses by GUID, search, and the
//! payment routes of a feed and of a track (ADR 0207 item 6).

use serde::{Deserialize, Serialize};

use crate::feed::Recipient;
use crate::web::{Web, WebError, WebErrorKind, path_segment};
use musicindex_language::Language;
use musicindex_search::field_list::{FieldListRow, Library, field_list_rows};
use musicindex_search::note::{SearchNote as CrateNote, scope_note, search_note};
pub use musicindex_search::plan::IndexEntity;
pub use musicindex_search::plan::IndexSearchRequest;
use musicindex_search::plan::{IndexSearchPlan, IndexSkip};
use musicindex_search::query::{QueryFieldName, SearchQuery, TermKind, quote_field_value};
use musicindex_search::request::index_filter_pairs;

/// The public musicindex API.
pub const DEFAULT_API: &str = "https://api.musicindex.org";

/// The largest musicindex response that Studio reads, in bytes.
const MAX_RESPONSE_BYTES: u64 = 4 * 1024 * 1024;

/// The number of tracks of a feed that [`MusicIndex::feed_credits`] reads. Each
/// track is one request.
const MAX_CREDIT_TRACKS: usize = 25;

/// A feed that a musicindex search found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SearchHit {
    /// `podcast:guid` of the feed.
    pub feed_guid: String,
    /// The feed title.
    pub title: Option<String>,
    /// The release artist that musicindex gives.
    pub artist: Option<String>,
    /// The address of the feed image.
    pub image_url: Option<String>,
    /// The feed address.
    pub feed_url: Option<String>,
    /// The track count from Music Index.
    pub track_count: Option<u64>,
    /// The value for the type label of a search result. `None` gives no type label.
    pub kind_shown: Option<&'static str>,
    /// The medium that Music Index gives.
    pub medium: Option<String>,
}

/// The value for the type label of a search result (ADR 0298 item 5, musicindex
/// ADR 0080 R-WORD-1). A feed with the medium `musicL` is a "playlist". A stated
/// kind "album", "ep" or "single" wins. With no stated kind, the track count
/// decides, and a result with no count has no type label. A feed with no medium
/// follows the same rule. Each other medium has no type label.
fn search_release_kind(
    medium: Option<&str>,
    stated: Option<&str>,
    track_count: Option<u64>,
) -> Option<&'static str> {
    match medium.map(str::trim).filter(|medium| !medium.is_empty()) {
        Some(medium) if medium.eq_ignore_ascii_case("musicL") => return Some("playlist"),
        Some(medium) if !medium.eq_ignore_ascii_case("music") => return None,
        _ => {}
    }
    crate::feed::known_release_kind(
        stated,
        track_count.map(|count| usize::try_from(count).unwrap_or(usize::MAX)),
    )
}

/// A track that a feed lists, from musicindex.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IndexTrack {
    /// The GUID of the track.
    pub track_guid: String,
    /// The title of the track.
    pub title: String,
}

/// The payment routes of a feed or of a track, from musicindex
/// (ADR 0207 item 6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IndexRoutes {
    /// The title of the feed or of the track.
    pub title: String,
    /// Each payment route, as a recipient.
    pub recipients: Vec<Recipient>,
    /// Each track of the feed. Empty for the routes of one track.
    pub tracks: Vec<IndexTrack>,
}

/// A publisher feed that a musicindex search found, with its link facts
/// (ADR 0117 item 1). The lists are empty when musicindex gives none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublisherHit {
    /// `podcast:guid` of the feed.
    pub feed_guid: String,
    /// The feed title.
    pub title: Option<String>,
    /// The address of the feed image.
    pub image_url: Option<String>,
    /// The release artist that musicindex gives.
    pub release_artist: Option<String>,
    /// The source of the release artist, such as `placeholder`.
    pub release_artist_source: Option<String>,
    /// The number of two-way links of the feed. Missing when musicindex
    /// gives no link facts.
    pub two_way_link_count: Option<i64>,
    /// The roles that the confirmed links agree on.
    pub agreed_roles: Vec<String>,
    /// The release artists of the confirmed links.
    pub confirmed_release_artists: Vec<String>,
}

/// The values of a publisher feed in musicindex, for the fields of a person
/// (ADR 0117 item 2). The addresses are not checked here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PublisherValues {
    /// The feed title.
    pub title: Option<String>,
    /// The feed description.
    pub description: Option<String>,
    /// The feed address.
    pub feed_url: Option<String>,
    /// The address of the feed image.
    pub image_url: Option<String>,
    /// The address of the first `website` link.
    pub website: Option<String>,
    /// The `nostr_npub` value of the feed, as the first source ID.
    pub npub: Option<String>,
    /// Each payment route of the feed, as a recipient.
    pub routes: Vec<Recipient>,
    /// `podcast:guid` of the publisher page that Music Index gives for this
    /// feed (ADR 0297 item 17).
    pub publisher_feed_guid: Option<String>,
    /// The title of that publisher page.
    pub publisher_feed_title: Option<String>,
}

/// One credit of a feed or a track in musicindex (ADR 0146 item 8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IndexCredit {
    /// The name.
    pub name: String,
    /// The role as the source gives it.
    pub role: Option<String>,
    /// The group of the role.
    pub group: Option<String>,
    /// The picture address.
    pub img: Option<String>,
    /// The information address.
    pub href: Option<String>,
    /// The Nostr key.
    pub npub: Option<String>,
}

/// The direction of a waiting link in the other feed.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LinkDirection {
    /// A release names a page.
    MusicToPublisher,
    /// A page lists an album.
    PublisherToMusic,
    /// A page lists a playlist.
    PublisherToPlaylist,
    /// Studio does not know this direction.
    #[serde(other)]
    Unknown,
}

/// One channel link that waits for this feed (ADR 0356).
#[derive(Debug, Clone, Deserialize)]
pub struct WaitingLink {
    /// The direction of the indexed link.
    pub direction: LinkDirection,
    /// The GUID of the other feed.
    pub feed_guid: String,
    /// The address of the other feed.
    pub feed_url: Option<String>,
    /// The title of the other feed.
    pub feed_title: Option<String>,
    /// The `podcast:medium` of the other feed.
    pub feed_medium: Option<String>,
}

/// One credit link of a feed, from `include=credit_links`
/// (ADR 0335 items 13 and 20).
#[derive(Debug, Clone, Deserialize)]
pub struct CreditLink {
    /// The GUID of the feed that the credit is for, or that the person feed
    /// lists.
    pub work_feed_guid: String,
    /// The GUID of the feed of the person or of the publisher.
    pub entity_feed_guid: Option<String>,
    /// The `podcast:person` of the work. `None` when only the listing exists.
    pub half_a: Option<CreditHalfA>,
    /// The listing in the other feed. `None` when only the credit exists.
    pub half_b: Option<serde::de::IgnoredAny>,
    /// The `podcast:medium` of the target of the row. For a listing with no
    /// credit, this is the medium of the work.
    pub target_medium: Option<String>,
}

/// The `podcast:person` half of a [`CreditLink`].
#[derive(Debug, Clone, Deserialize)]
pub struct CreditHalfA {
    /// The GUID that the credit gives.
    pub target_feed_guid: Option<String>,
    /// The address that the credit gives.
    pub target_feed_url: Option<String>,
}

#[derive(Deserialize)]
struct CreditLinksData {
    #[serde(default)]
    credit_links: Vec<CreditLink>,
}

/// One person feed of a search (ADR 0335 item 20).
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct PersonHit {
    /// The GUID of the person feed.
    #[serde(rename = "entity_id")]
    pub feed_guid: String,
    /// The title of the person feed.
    pub title: Option<String>,
    /// The address of the person feed.
    pub feed_url: Option<String>,
    /// Each Nostr key of the feed, in `npub` form.
    #[serde(default)]
    pub npubs: Vec<String>,
    /// Each website of the feed.
    #[serde(default)]
    pub websites: Vec<String>,
}

#[derive(Deserialize)]
struct FeedProblemsPage {
    data: Vec<serde_json::Value>,
    pagination: Pagination,
}

/// The Nostr keys that musicindex records for a feed (ADR 0074 item 9).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FeedKeys {
    /// The release artist that musicindex gives.
    pub artist: Option<String>,
    /// Each `nostr_npub` entity ID of the feed.
    pub feed_keys: Vec<String>,
    /// Each contributor with a key, as a name and a key.
    pub contributors: Vec<(String, String)>,
}

#[derive(Deserialize)]
struct KeysData {
    release_artist: Option<String>,
    source_ids: Option<Vec<EntityIdData>>,
    source_contributors: Option<Vec<ContributorData>>,
}

#[derive(Deserialize)]
struct EntityIdData {
    scheme: String,
    value: String,
}

#[derive(Deserialize)]
struct ContributorData {
    name: String,
    npub: Option<String>,
}

/// One row of `GET /v1/artist-names`.
#[derive(Deserialize)]
struct ArtistNameRow {
    name: String,
}

/// One row of `GET /v1/feeds/by-name`.
#[derive(Deserialize)]
struct ReleaseTitleRow {
    title: Option<String>,
}

/// One row of `GET /v1/hosts`.
#[derive(Deserialize)]
struct HostRow {
    host: String,
}

/// The most pages of copies that one read follows.
pub const COPIES_PAGE_CAP: usize = 20;

/// One page of the copies of a feed.
#[derive(Deserialize)]
struct CopiesPage {
    data: Vec<IndexCopy>,
    #[serde(default)]
    pagination: Option<Pagination>,
}

/// The cursor of a page.
#[derive(Deserialize)]
struct Pagination {
    #[serde(default)]
    cursor: Option<String>,
    #[serde(default)]
    has_more: bool,
}

#[derive(Deserialize)]
struct Envelope<T> {
    data: T,
}

/// The `data` of an answer. An answer that cannot decode is an error, not an
/// empty list (ADR 0151 item 7) and not a feed that Music Index does not hold.
fn decode_data<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, WebError> {
    decode_answer::<Envelope<T>>(bytes).map(|envelope| envelope.data)
}

/// A complete answer. The error is the same as in [`decode_data`].
///
/// Each answer of Music Index is a JSON object. serde also reads a JSON array
/// as a struct, so the object comes first.
fn decode_answer<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, WebError> {
    serde_json::from_slice::<serde_json::Map<String, serde_json::Value>>(bytes)
        .and_then(|answer| serde_json::from_value(serde_json::Value::Object(answer)))
        .map_err(|e| {
            WebError::decode(format!(
                "musicindex gave an answer that Studio cannot read: {e}"
            ))
        })
}

/// A note in the place of the rows of a search (musicindex ADR 0049 R-QUERY-2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SearchNote {
    /// The cause: `library_only`, `conflict`, `exclusions_only`, `not_supported`,
    /// `no_index_part`, `role_unavailable`, `too_many_exclusions`,
    /// `needs_a_word` or `not_for_publishers`.
    pub code: &'static str,
    /// The text that the UI shows.
    pub message: String,
}

/// What one search text does (ADR 0151).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchPlan {
    /// Send this request.
    Send(IndexSearchRequest),
    /// Send nothing, and give no rows. A note can give the cause.
    Skip(Option<SearchNote>),
    /// Send nothing. The text has a field that is not correct, and this is the
    /// message.
    FieldError(String),
}

/// The plan of a search text. The crate reads the text, and this function
/// holds no rule of the text (musicindex ADR 0049 R-QUERY-4). With `plain`, the
/// text is a start text, and it never gives a field or an exclusion (ADR 0151
/// item 3).
#[must_use]
pub fn plan_search(text: &str, plain: bool, language: Language) -> SearchPlan {
    plan_for(text, plain, None, language)
}

/// The plan of a search text for a search of artist and label feeds only.
/// When the crate gives no request for these feeds, the search sends nothing,
/// and the note of the crate names each field that causes this (ADR 0151 item
/// 9).
#[must_use]
pub fn plan_publisher_search(text: &str, plain: bool, language: Language) -> SearchPlan {
    plan_for(text, plain, Some(IndexEntity::Publisher), language)
}

/// The plan of `text`. The words of each note come from the crate (musicindex
/// ADR 0118 R-QUERY-8). Studio has no Library in the sense of musicindex ADR
/// 0049. A `scope` gives the note of the crate when that entity gets no
/// request, after the general note.
fn plan_for(text: &str, plain: bool, scope: Option<IndexEntity>, language: Language) -> SearchPlan {
    // A text with nothing to search has no note.
    if text.trim().is_empty() {
        return SearchPlan::Skip(None);
    }
    let query = SearchQuery::parse(text);
    if plain {
        let only_words = query
            .terms()
            .iter()
            .all(|term| !term.excluded && matches!(term.kind, TermKind::Word(_)));
        if !only_words {
            return SearchPlan::Send(IndexSearchRequest::words(text.trim()));
        }
    }
    // The first field error in text order (musicindex ADR 0118 R-QUERY-8).
    if let Some((_, error)) = query.field_errors().first() {
        return SearchPlan::FieldError(error.message(language));
    }
    let index_plan = IndexSearchPlan::for_query(&query);
    if let Some(note) = search_note(&query, &index_plan, Library::Absent, language) {
        return SearchPlan::Skip(Some(SearchNote::from_crate(note_code(&index_plan), &note)));
    }
    if let Some(entity) = scope
        && let Some(note) = scope_note(&query, &index_plan, entity, language)
    {
        return SearchPlan::Skip(Some(SearchNote::from_crate("not_for_publishers", &note)));
    }
    match index_plan {
        IndexSearchPlan::Send(request) => SearchPlan::Send(request),
        IndexSearchPlan::Skip(_) => SearchPlan::Skip(None),
    }
}

/// One row of the field list for the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "row", rename_all = "snake_case")]
pub enum FieldRow {
    /// A field of the query text.
    Field {
        /// The field name with its colon, for example `kind:`.
        token: &'static str,
        /// The names of the fixed values. The list is empty when the field
        /// has none.
        values: Vec<&'static str>,
        /// A short text that names the correct values.
        values_text: String,
        /// One example of the field, with its token. For a text field it is
        /// the token and the quoted placeholder, which runs no search
        /// (musicindex ADR 0118 R-QUERY-11).
        example: String,
        /// The placeholder text of a text field, which the UI selects after
        /// the example goes into the field. `None` when the example runs.
        placeholder: Option<String>,
        /// What the field matches.
        description: String,
        /// The token and its quoted placeholder, if any.
        insert: String,
        /// The range of the placeholder in `insert`, without the quotes.
        select: Option<Utf16Range>,
    },
    /// One fixed value of a field.
    Value {
        /// The token of the field, for example `kind:`.
        field: &'static str,
        /// The value word.
        value: &'static str,
        /// What the value means.
        description: String,
        /// The text that replaces the edit range: the value, with quotes when
        /// it needs them.
        insert: String,
    },
}

/// A range of the query text, in UTF-16 code units of the browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Utf16Range {
    /// The first code unit of the range.
    pub start: usize,
    /// The code unit after the range.
    pub end: usize,
}

/// The field and the typed prefix of the names that the UI can ask for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NameQuery {
    /// The token of the field: `artist:`, `release:` or `host:`.
    pub field: &'static str,
    /// The typed text of the value. The crate has read its quotes.
    pub prefix: String,
}

/// The field list for one query text and one cursor (musicindex ADR 0118
/// R-QUERY-7). The core gives each range, and the UI has no parser (ADR 0151).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FieldList {
    /// The rows, in the order of the crate.
    pub rows: Vec<FieldRow>,
    /// The range that a row replaces, or `None` when the cursor is in a phrase
    /// or in a word that is not a field.
    pub edit: Option<Utf16Range>,
    /// The name rows that the UI can ask for after `rows`.
    pub names: Option<NameQuery>,
    /// The message of the field under the cursor, when its value is not correct.
    pub error: Option<String>,
}

/// The text that puts `name` into the value of a name field: the name, with
/// quotes when it needs them. The crate gives the quotes (musicindex ADR 0049).
#[must_use]
pub fn name_insert(name: &str) -> String {
    quote_field_value(name)
}

/// The byte offset of the UTF-16 offset `units` in `text`. An offset after
/// the end gives the end. An offset inside a surrogate pair gives the start of
/// that character.
fn utf16_to_byte(text: &str, units: usize) -> usize {
    let mut seen = 0;
    for (byte, ch) in text.char_indices() {
        let next = seen + ch.len_utf16();
        if next > units {
            return byte;
        }
        seen = next;
    }
    text.len()
}

/// The UTF-16 offset of the byte offset `byte` in `text`. The offset is on a
/// character boundary.
fn byte_to_utf16(text: &str, byte: usize) -> usize {
    text[..byte].chars().map(char::len_utf16).sum()
}

/// `true` when a search with a word and the example of `field` sends a request
/// for artist and label feeds. The crate decides this.
fn field_applies_to_publishers(field: QueryFieldName) -> bool {
    // The text only asks the crate for a request. The user does not see it.
    let text = format!("able {}", field.info().example(Language::En));
    match IndexSearchPlan::for_query(&SearchQuery::parse(&text)) {
        IndexSearchPlan::Send(request) => request.for_entity(IndexEntity::Publisher).is_some(),
        IndexSearchPlan::Skip(_) => false,
    }
}

/// The rows of the field list for `text` and the cursor `cursor_utf16`, in
/// UTF-16 code units. Studio has no Library, so no row is for a Library field.
/// With the scope `Publisher`, each field that gives no request for artist and
/// label feeds has no row, and its value rows and its names are gone too.
/// A term with no letters gives no field row (musicindex ADR 0118 R-QUERY-7
/// item 4). The crate decides this.
#[must_use]
pub fn field_list(
    text: &str,
    cursor_utf16: usize,
    scope: Option<IndexEntity>,
    language: Language,
) -> FieldList {
    let cursor = utf16_to_byte(text, cursor_utf16);
    let answer = field_list_rows(text, cursor, Library::Absent, language);
    let keep = |field: QueryFieldName| {
        scope != Some(IndexEntity::Publisher) || field_applies_to_publishers(field)
    };
    let rows = answer
        .rows
        .iter()
        .filter_map(|row| match *row {
            FieldListRow::Field(info) => keep(info.name).then(|| {
                let mut insert = info.token.to_owned();
                let placeholder = info.placeholder(language);
                let select = placeholder.as_deref().map(|placeholder| {
                    let start = insert.encode_utf16().count() + 1;
                    insert.push_str(&quote_field_value(placeholder));
                    Utf16Range {
                        start,
                        end: insert.encode_utf16().count() - 1,
                    }
                });
                FieldRow::Field {
                    token: info.token,
                    values: info.name.fixed_values().iter().map(|v| v.word).collect(),
                    values_text: info.values_text(language),
                    example: info.example(language),
                    placeholder,
                    description: info.description(language),
                    insert,
                    select,
                }
            }),
            FieldListRow::Value { field, value } => keep(field).then(|| FieldRow::Value {
                field: field.info().token,
                value: value.word,
                description: value.description(language),
                insert: quote_field_value(value.word),
            }),
        })
        .collect();
    FieldList {
        rows,
        edit: answer.edit.map(|range| Utf16Range {
            start: byte_to_utf16(text, range.start),
            end: byte_to_utf16(text, range.end),
        }),
        names: answer
            .names
            .filter(|names| keep(names.field))
            .map(|names| NameQuery {
                field: names.field.info().token,
                prefix: names.prefix,
            }),
        error: answer.error,
    }
}

/// The code of the note of `plan`, for the API. The UI shows only the words.
fn note_code(plan: &IndexSearchPlan) -> &'static str {
    match plan {
        IndexSearchPlan::Send(_) => "needs_a_word",
        IndexSearchPlan::Skip(IndexSkip::LibraryOnly) => "library_only",
        IndexSearchPlan::Skip(IndexSkip::Conflict) => "conflict",
        IndexSearchPlan::Skip(IndexSkip::Unsupported(_)) => "not_supported",
        IndexSearchPlan::Skip(IndexSkip::ExclusionsOnly) => "exclusions_only",
        IndexSearchPlan::Skip(IndexSkip::NoIndexPart) => "no_index_part",
        IndexSearchPlan::Skip(IndexSkip::RoleUnavailable) => "role_unavailable",
        IndexSearchPlan::Skip(IndexSkip::TooManyExclusions) => "too_many_exclusions",
    }
}

impl SearchNote {
    /// The note of the crate, as one text: the title, then the text.
    fn from_crate(code: &'static str, note: &CrateNote) -> Self {
        Self {
            code,
            message: format!("{}. {}", note.title, note.text),
        }
    }
}

#[derive(Deserialize)]
struct FeedData {
    feed_guid: Option<String>,
    feed_url: Option<String>,
    title: Option<String>,
    last_build_date: Option<i64>,
    raw_medium: Option<String>,
}

/// A Music Index match for a feed address
#[derive(Debug, Deserialize)]
pub struct FeedUrlMatch {
    /// The GUID of the indexed feed.
    pub feed_guid: String,
    /// The address that matched.
    pub matched_url: String,
    /// The match type is `feed_url`, `copy` or `observed_url`.
    #[serde(rename = "match")]
    pub match_kind: String,
}

/// The return wait that Music Index reports (ADR 0190 item 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReturnWait {
    /// Music Index waits until this Unix time (ADR 0190 item 1).
    Until(u64),
    /// Music Index reports no active wait (ADR 0190 item 1).
    None,
    /// Music Index does not report the wait (ADR 0190 item 1).
    Unknown,
}

/// The state of the return warning (ADR 0190 items 2 to 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReturnWaitState {
    /// The index waits until the given time (ADR 0190 item 2).
    Waits,
    /// The index follows the return now (ADR 0190 item 3).
    Follows,
    /// Studio does not know the wait (ADR 0190 item 4).
    Unknown,
}

/// The state and time for the return warning (ADR 0190 items 2 to 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ReturnWarning {
    /// The warning state (ADR 0190 items 2 to 4).
    pub state: ReturnWaitState,
    /// The end of the wait, when known (ADR 0190 items 2 and 3).
    pub until: Option<u64>,
    /// True when the scheduled podping would be more than 23 hours away (ADR 0190 item 7).
    pub too_far: bool,
}

/// Make the warning state from a Music Index answer and the current time.
///
/// ADR 0190 items 2, 3, 4 and 7 define these states.
#[must_use]
pub fn return_warning(wait: ReturnWait, now: u64) -> ReturnWarning {
    match wait {
        ReturnWait::Until(until) if until > now => ReturnWarning {
            state: ReturnWaitState::Waits,
            until: Some(until),
            too_far: until.saturating_add(30) > now.saturating_add(23 * 60 * 60),
        },
        ReturnWait::Until(_) | ReturnWait::None => ReturnWarning {
            state: ReturnWaitState::Follows,
            until: None,
            too_far: false,
        },
        ReturnWait::Unknown => ReturnWarning {
            state: ReturnWaitState::Unknown,
            until: None,
            too_far: false,
        },
    }
}

/// The `error` of Music Index for a feed that it does not hold.
const FEED_NOT_FOUND: &str = "feed not found";

/// The JSON object of a 404 of Music Index. A different 404, such as the page
/// of a proxy, gives `None`.
fn not_found_body(error: &WebError) -> Option<serde_json::Map<String, serde_json::Value>> {
    if error.kind() != WebErrorKind::Status || error.status() != Some(404) {
        return None;
    }
    match serde_json::from_slice(error.body()) {
        Ok(serde_json::Value::Object(body)) => Some(body),
        _ => None,
    }
}

/// True when Music Index says that it does not hold the feed or the track.
/// The text for a track is "track {guid} not found in feed {guid}".
fn is_not_held(error: &WebError) -> bool {
    not_found_body(error)
        .and_then(|body| Some(body.get("error")?.as_str()?.to_owned()))
        .is_some_and(|text| {
            text == FEED_NOT_FOUND
                || (text.starts_with("track ") && text.contains(" not found in feed "))
        })
}

/// What a 404 of the feed record says. `None` when it says nothing about the
/// feed.
fn absence(error: &WebError) -> Option<IndexPresence> {
    let body = not_found_body(error)?;
    match body.get("superseded_by") {
        None | Some(serde_json::Value::Null) => {
            (body.get("error")?.as_str()? == FEED_NOT_FOUND).then_some(IndexPresence::Absent)
        }
        Some(guid) => guid
            .as_str()
            .filter(|guid| !guid.trim().is_empty())
            .map(|guid| IndexPresence::Superseded(guid.to_owned())),
    }
}

/// True for an `http` or `https` address with a host.
fn is_web_address(address: &str) -> bool {
    // The parser also accepts "https:a.example", with no slashes.
    address.split_once("://").is_some_and(|(scheme, _)| {
        scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")
    }) && url::Url::parse(address).is_ok_and(|url| url.has_host())
}

/// What musicindex answers for the record of a feed GUID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndexPresence {
    /// The record of the feed.
    Held(IndexFeed),
    /// A 404 with the body `{"error":"feed not found"}`. musicindex holds no
    /// record of the GUID. This value permits the delete of a feed file (ADR
    /// 0200 item 6), so each other 404 is a failed read.
    Absent,
    /// A 404 with `superseded_by`. A GUID change replaced the GUID. The
    /// value is the new GUID.
    Superseded(String),
}

/// The address, the title and the build time that musicindex knows for a
/// feed GUID.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IndexFeed {
    /// The feed address.
    pub url: Option<String>,
    /// The title of the feed.
    pub title: Option<String>,
    /// The `lastBuildDate` that musicindex read, in Unix seconds. It is
    /// none when musicindex read no date.
    pub last_build_date: Option<i64>,
    /// The `podcast:medium` that musicindex read. It is none when the feed
    /// gave none.
    pub medium: Option<String>,
}

/// One copy of a feed: a different URL that gives the same feed GUID
/// (Stophammer ADR 0058).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct IndexCopy {
    /// The URL of the copy.
    pub url: String,
    /// True when no one has resolved the copy.
    #[serde(default)]
    pub open: bool,
    /// True when the copy has other payment recipients than the feed.
    #[serde(default)]
    pub differs_recipients: bool,
}

#[derive(Deserialize)]
struct SearchItem {
    entity_type: String,
    entity_id: String,
    title: Option<String>,
    release_artist: Option<String>,
    feed_image_url: Option<String>,
    feed_url: Option<String>,
    episode_count: Option<u64>,
    release_kind: Option<String>,
    medium: Option<String>,
}

/// One `payment_routes` entry of a feed or a track response.
#[derive(Deserialize)]
struct RouteData {
    recipient_name: Option<String>,
    route_type: String,
    address: String,
    split: i64,
    custom_key: Option<String>,
    custom_value: Option<String>,
    fee: bool,
}

impl From<RouteData> for Recipient {
    fn from(route: RouteData) -> Self {
        Self {
            name: route.recipient_name,
            recipient_type: Some(route.route_type),
            address: Some(route.address),
            split: Some(route.split.to_string()),
            custom_key: route.custom_key,
            custom_value: route.custom_value,
            fee: route.fee.then(|| "true".to_owned()),
        }
    }
}

/// One `GET /v1/feeds/{guid}` response, with only the fields that
/// [`MusicIndex::feed_routes`] uses.
#[derive(Deserialize)]
struct FeedRoutesData {
    title: String,
    payment_routes: Option<Vec<RouteData>>,
    tracks: Option<Vec<TrackSummaryData>>,
}

#[derive(Deserialize)]
struct TrackSummaryData {
    track_guid: String,
    title: String,
}

/// One `source_contributors` entry of a feed or a track response.
#[derive(Deserialize)]
struct CreditData {
    name: String,
    role: Option<String>,
    group_name: Option<String>,
    img: Option<String>,
    href: Option<String>,
    npub: Option<String>,
}

/// The credits of a feed or a track response, and the tracks of a feed.
#[derive(Deserialize)]
struct CreditsData {
    source_contributors: Option<Vec<CreditData>>,
    tracks: Option<Vec<TrackSummaryData>>,
}

/// One `GET /v1/feeds/{guid}/tracks/{track_guid}` response, with only the
/// fields that [`MusicIndex::track_routes`] uses.
#[derive(Deserialize)]
struct TrackRoutesData {
    title: String,
    payment_routes: Option<Vec<RouteData>>,
}

/// One `GET /v1/search?type=publisher` row, with the link facts.
#[derive(Deserialize)]
struct PublisherRowData {
    entity_type: String,
    entity_id: String,
    title: Option<String>,
    release_artist: Option<String>,
    release_artist_source: Option<String>,
    feed_image_url: Option<String>,
    two_way_link_count: Option<i64>,
    agreed_roles: Option<Vec<String>>,
    confirmed_release_artists: Option<Vec<String>>,
}

/// One `source_links` entry of a feed response.
#[derive(Deserialize)]
struct LinkData {
    link_type: String,
    url: Option<String>,
}

/// One `GET /v1/feeds/{guid}` response, with only the fields that
/// [`MusicIndex::publisher_values`] uses.
#[derive(Deserialize)]
struct PublisherFeedData {
    title: Option<String>,
    description: Option<String>,
    feed_url: Option<String>,
    image_url: Option<String>,
    source_links: Option<Vec<LinkData>>,
    source_ids: Option<Vec<EntityIdData>>,
    payment_routes: Option<Vec<RouteData>>,
    publisher_feed_guid: Option<String>,
    publisher_feed_title: Option<String>,
}

#[derive(Deserialize)]
struct RemoteItemsData {
    #[serde(default)]
    remote_items: Vec<RemoteItemData>,
}

#[derive(Deserialize)]
// The names of Stophammer `GET /v1/feeds/{guid}?include=remote_items`
// (`src/query.rs` near line 2827).
#[allow(clippy::struct_field_names)]
struct RemoteItemData {
    remote_feed_guid: Option<String>,
    remote_feed_url: Option<String>,
    remote_feed_title: Option<String>,
    remote_feed_image_url: Option<String>,
    remote_release_artist: Option<String>,
    remote_episode_count: Option<u64>,
    medium: Option<String>,
}

impl From<PublisherFeedData> for PublisherValues {
    fn from(data: PublisherFeedData) -> Self {
        Self {
            title: data.title,
            description: data.description,
            feed_url: data.feed_url,
            image_url: data.image_url,
            website: data
                .source_links
                .unwrap_or_default()
                .into_iter()
                .find(|link| link.link_type == "website")
                .and_then(|link| link.url),
            npub: data
                .source_ids
                .unwrap_or_default()
                .into_iter()
                .find(|id| id.scheme == "nostr_npub")
                .map(|id| id.value),
            routes: data
                .payment_routes
                .unwrap_or_default()
                .into_iter()
                .map(Recipient::from)
                .collect(),
            publisher_feed_guid: data.publisher_feed_guid,
            publisher_feed_title: data.publisher_feed_title,
        }
    }
}

impl From<FeedRoutesData> for IndexRoutes {
    fn from(data: FeedRoutesData) -> Self {
        Self {
            title: data.title,
            recipients: data
                .payment_routes
                .unwrap_or_default()
                .into_iter()
                .map(Recipient::from)
                .collect(),
            tracks: data
                .tracks
                .unwrap_or_default()
                .into_iter()
                .map(|t| IndexTrack {
                    track_guid: t.track_guid,
                    title: t.title,
                })
                .collect(),
        }
    }
}

impl From<TrackRoutesData> for IndexRoutes {
    fn from(data: TrackRoutesData) -> Self {
        Self {
            title: data.title,
            recipients: data
                .payment_routes
                .unwrap_or_default()
                .into_iter()
                .map(Recipient::from)
                .collect(),
            tracks: Vec::new(),
        }
    }
}

/// Keep only the hex digits and the hyphens of a GUID, so that the request
/// path holds no other text.
fn filter_guid(guid: &str) -> String {
    guid.chars()
        .filter(|c| c.is_ascii_hexdigit() || *c == '-')
        .collect()
}

/// A client of one musicindex API.
#[derive(Debug, Clone)]
pub struct MusicIndex {
    web: Web,
    base: String,
}

impl MusicIndex {
    /// Make a client for the API at `base`, such as [`DEFAULT_API`].
    #[must_use]
    pub fn new(web: Web, base: &str) -> Self {
        Self {
            web,
            base: base.trim_end_matches('/').to_owned(),
        }
    }

    /// Read each waiting channel link of a feed through the last page.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the read fails or the answer is invalid.
    pub fn waiting_links(&self, guid: &str) -> Result<Vec<WaitingLink>, WebError> {
        let url = format!("{}/v1/feed-problems", self.base);
        let mut links = Vec::new();
        let mut cursor: Option<String> = None;
        let mut seen = std::collections::HashSet::new();
        loop {
            let mut query = vec![("guid", guid)];
            if let Some(cursor) = cursor.as_deref() {
                query.push(("cursor", cursor));
            }
            let file = match self
                .web
                .get_with_query(&url, &query, MAX_RESPONSE_BYTES)
                .map_err(WebError::for_index)
            {
                Ok(file) => file,
                Err(error) if is_not_held(&error) => return Ok(Vec::new()),
                Err(error) => return Err(error),
            };
            let page: FeedProblemsPage = serde_json::from_slice(&file.bytes).map_err(|error| {
                WebError::decode(format!("Music Index gave an invalid problem list: {error}"))
            })?;
            for row in page.data {
                if row.get("kind").and_then(serde_json::Value::as_str) != Some("waiting_link") {
                    continue;
                }
                let Some(link) = row.get("waiting_link").filter(|link| link.is_object()) else {
                    continue;
                };
                if !link
                    .get("track_guid")
                    .is_some_and(serde_json::Value::is_null)
                {
                    continue;
                }
                if let Ok(link) = serde_json::from_value::<WaitingLink>(link.clone())
                    && link.direction != LinkDirection::Unknown
                {
                    links.push(link);
                }
            }
            if !page.pagination.has_more {
                return Ok(links);
            }
            let next = page
                .pagination
                .cursor
                .filter(|cursor| !cursor.is_empty())
                .ok_or_else(|| {
                    WebError::decode("Music Index gave no cursor for the next problem page.")
                })?;
            if !seen.insert(next.clone()) {
                return Err(WebError::decode(
                    "Music Index gave the same problem page cursor again.",
                ));
            }
            cursor = Some(next);
        }
    }

    /// The credit links of one feed. A feed that Music Index does not hold
    /// gives an empty list.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the read fails or the answer is invalid.
    pub fn credit_links(&self, guid: &str) -> Result<Vec<CreditLink>, WebError> {
        let url = format!("{}/v1/feeds/{}", self.base, filter_guid(guid));
        match self
            .web
            .get_with_query(&url, &[("include", "credit_links")], MAX_RESPONSE_BYTES)
            .map_err(WebError::for_index)
        {
            Ok(file) => decode_data::<CreditLinksData>(&file.bytes).map(|data| data.credit_links),
            Err(error) if is_not_held(&error) => Ok(Vec::new()),
            Err(error) => Err(error),
        }
    }

    /// Each person feed that has `value` in the field `npub` or `website`
    /// (ADR 0335 item 20).
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the read fails or the answer is invalid.
    pub fn search_persons(&self, field: &str, value: &str) -> Result<Vec<PersonHit>, WebError> {
        let url = format!("{}/v1/search", self.base);
        let file = self
            .web
            .get_with_query(
                &url,
                &[("type", "person"), (field, value)],
                MAX_RESPONSE_BYTES,
            )
            .map_err(WebError::for_index)?;
        decode_data::<Vec<PersonHit>>(&file.bytes)
    }

    /// The base address of the API. The check of the time of a server asks
    /// it (ADR 0127 item 7).
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base
    }

    /// The address of the request for the record of a feed GUID.
    #[must_use]
    pub fn feed_address(&self, feed_guid: &str) -> String {
        format!("{}/v1/feeds/{}", self.base, filter_guid(feed_guid))
    }

    /// The address of the request for the copies of a feed GUID.
    #[must_use]
    pub fn copies_address(&self, feed_guid: &str) -> String {
        format!("{}/copies", self.feed_address(feed_guid))
    }

    /// The feed address that musicindex knows for a feed GUID. Gives `None`
    /// when musicindex does not know the feed.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the request fails.
    pub fn feed_url(&self, feed_guid: &str) -> Result<Option<String>, WebError> {
        Ok(self.feed(feed_guid)?.and_then(|feed| feed.url))
    }

    /// The address and the title that musicindex knows for a feed GUID.
    /// Gives `None` when musicindex does not know the feed.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the request fails.
    pub fn feed(&self, feed_guid: &str) -> Result<Option<IndexFeed>, WebError> {
        Ok(match self.feed_presence(feed_guid)? {
            IndexPresence::Held(feed) => Some(feed),
            IndexPresence::Absent | IndexPresence::Superseded(_) => None,
        })
    }

    /// The record of a feed GUID, or the reason that musicindex has none. A
    /// 404 with `superseded_by` in its body names the GUID that replaced the
    /// GUID of the request. That is not an absent feed (ADR 0131 item 6).
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the request fails, and when the answer is not
    /// an answer of Music Index, such as the sign-in page of a network.
    pub fn feed_presence(&self, feed_guid: &str) -> Result<IndexPresence, WebError> {
        let url = format!("{}/v1/feeds/{}", self.base, filter_guid(feed_guid));
        match self
            .web
            .get(&url, MAX_RESPONSE_BYTES)
            .map_err(WebError::for_index)
        {
            Ok(file) => {
                let data = decode_data::<serde_json::Map<String, serde_json::Value>>(&file.bytes)
                    .and_then(|data| {
                    serde_json::from_value::<FeedData>(serde_json::Value::Object(data)).map_err(
                        |e| {
                            WebError::decode(format!(
                                "{url} gave a feed record that Studio cannot read: {e}"
                            ))
                        },
                    )
                })?;
                if data
                    .feed_guid
                    .as_deref()
                    .is_some_and(|guid| !guid.eq_ignore_ascii_case(feed_guid.trim()))
                {
                    return Err(WebError::decode(format!(
                        "{url} gave the record of a different feed"
                    )));
                }
                // Music Index gives an address with each record. The delete
                // guard compares this address (ADR 0228 items 20 to 22).
                if !data.feed_url.as_deref().is_some_and(is_web_address) {
                    return Err(WebError::decode(format!(
                        "{url} gave a feed record with no web address"
                    )));
                }
                Ok(IndexPresence::Held(IndexFeed {
                    url: data.feed_url,
                    title: data.title,
                    last_build_date: data.last_build_date,
                    medium: data.raw_medium,
                }))
            }
            Err(e) => absence(&e).ok_or(e),
        }
    }

    /// Read feeds that Music Index associates with a public address (ADR 0249 item 9).
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the request fails or its answer is invalid.
    pub fn feeds_by_url(&self, url: &str) -> Result<Vec<(String, String)>, WebError> {
        // Only the address of a feed counts. A copy or an earlier address
        // is not the feed at this address (ADR 0249 item 9).
        Ok(self
            .feed_url_match(url)?
            .filter(|row| row.match_kind == "feed_url")
            .map(|row| (row.feed_guid, row.matched_url))
            .into_iter()
            .collect())
    }

    /// Read the Music Index match for an address (ADR 0357 item 1)
    ///
    /// Music Index returns its first match. A 404 gives `None`.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the index read fails or its answer is invalid.
    pub fn feed_url_match(&self, url: &str) -> Result<Option<FeedUrlMatch>, WebError> {
        let answer = match self
            .web
            .get_with_query(
                &format!("{}/v1/feeds/by-url", self.base),
                &[("url", url)],
                MAX_RESPONSE_BYTES,
            )
            .map_err(WebError::for_index)
        {
            Ok(answer) => answer,
            Err(error) if is_not_held(&error) => {
                return Ok(None);
            }
            Err(error) => return Err(error),
        };
        decode_data(&answer.bytes).map(Some)
    }

    /// Read the return wait for a feed (ADR 0190 item 1).
    ///
    /// A missing key or failed read gives [`ReturnWait::Unknown`].
    #[must_use]
    pub fn return_wait(&self, guid: &str) -> ReturnWait {
        let url = format!("{}/v1/feeds/{}", self.base, filter_guid(guid));
        let Ok(file) = self
            .web
            .get(&url, MAX_RESPONSE_BYTES)
            .map_err(WebError::for_index)
        else {
            return ReturnWait::Unknown;
        };
        let Ok(body) = serde_json::from_slice::<serde_json::Value>(&file.bytes) else {
            return ReturnWait::Unknown;
        };
        match body
            .get("data")
            .and_then(|data| data.get("return_wait_until"))
        {
            Some(serde_json::Value::Null) => ReturnWait::None,
            Some(value) => value
                .as_u64()
                .map_or(ReturnWait::Unknown, ReturnWait::Until),
            None => ReturnWait::Unknown,
        }
    }

    /// The copies of a feed GUID (ADR 0175). The function follows the cursor
    /// of each page to the last page, or to [`COPIES_PAGE_CAP`] pages.
    /// Gives `None` when musicindex does not know the feed.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when a request fails.
    pub fn feed_copies(&self, feed_guid: &str) -> Result<Option<Vec<IndexCopy>>, WebError> {
        let url = format!("{}/v1/feeds/{}/copies", self.base, filter_guid(feed_guid));
        let mut copies = Vec::new();
        let mut cursor: Option<String> = None;
        for page in 0..COPIES_PAGE_CAP {
            let query: Vec<(&str, &str)> = cursor
                .as_deref()
                .map(|c| ("cursor", c))
                .into_iter()
                .collect();
            let file = match self
                .web
                .get_with_query(&url, &query, MAX_RESPONSE_BYTES)
                .map_err(WebError::for_index)
            {
                Ok(file) => file,
                Err(e) if is_not_held(&e) => {
                    return Ok((page > 0).then_some(copies));
                }
                Err(e) => return Err(e),
            };
            let body: CopiesPage = decode_answer(&file.bytes)?;
            copies.extend(body.data);
            cursor = body
                .pagination
                .filter(|p| p.has_more)
                .and_then(|p| p.cursor)
                .filter(|c| !c.is_empty());
            if cursor.is_none() {
                break;
            }
        }
        Ok(Some(copies))
    }

    /// The title, the payment routes and the tracks of a feed, from the
    /// `payment_routes` and `tracks` of the musicindex feed (ADR 0207
    /// item 6). Gives `None` when musicindex does not know the feed.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the request fails.
    pub fn feed_routes(&self, feed_guid: &str) -> Result<Option<IndexRoutes>, WebError> {
        let url = format!("{}/v1/feeds/{}", self.base, filter_guid(feed_guid));
        match self
            .web
            .get_with_query(
                &url,
                &[("include", "payment_routes,tracks"), ("limit", "200")],
                MAX_RESPONSE_BYTES,
            )
            .map_err(WebError::for_index)
        {
            Ok(file) => decode_data::<FeedRoutesData>(&file.bytes).map(|data| Some(data.into())),
            Err(e) if is_not_held(&e) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// The title and the payment routes of one track, from the
    /// `payment_routes` of the musicindex track (ADR 0207 item 6). The
    /// result has no tracks. Gives `None` when musicindex does not know the
    /// track.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the request fails.
    pub fn track_routes(
        &self,
        feed_guid: &str,
        track_guid: &str,
    ) -> Result<Option<IndexRoutes>, WebError> {
        let url = format!(
            "{}/v1/feeds/{}/tracks/{}",
            self.base,
            filter_guid(feed_guid),
            path_segment(track_guid)
        );
        match self
            .web
            .get_with_query(&url, &[("include", "payment_routes")], MAX_RESPONSE_BYTES)
            .map_err(WebError::for_index)
        {
            Ok(file) => decode_data::<TrackRoutesData>(&file.bytes).map(|data| Some(data.into())),
            Err(e) if is_not_held(&e) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// The Nostr keys of a feed, from `source_ids` and
    /// `source_contributors` (ADR 0074 item 9). Gives `None` when
    /// musicindex does not know the feed.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the request fails.
    pub fn feed_keys(&self, feed_guid: &str) -> Result<Option<FeedKeys>, WebError> {
        let url = format!("{}/v1/feeds/{}", self.base, filter_guid(feed_guid));
        match self
            .web
            .get_with_query(
                &url,
                &[("include", "source_ids,source_contributors")],
                MAX_RESPONSE_BYTES,
            )
            .map_err(WebError::for_index)
        {
            Ok(file) => decode_data::<KeysData>(&file.bytes).map(|data| {
                Some(FeedKeys {
                    artist: data.release_artist,
                    feed_keys: data
                        .source_ids
                        .unwrap_or_default()
                        .into_iter()
                        .filter(|id| id.scheme == "nostr_npub")
                        .map(|id| id.value)
                        .collect(),
                    contributors: data
                        .source_contributors
                        .unwrap_or_default()
                        .into_iter()
                        .filter_map(|c| c.npub.map(|npub| (c.name, npub)))
                        .collect(),
                })
            }),
            Err(e) if is_not_held(&e) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// The credits of a feed and of its first tracks, each name and role one
    /// time (ADR 0146 item 8). A feed that musicindex does not know has none.
    /// A track that fails gives no credit.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the request of the feed fails.
    pub fn feed_credits(&self, feed_guid: &str) -> Result<Vec<IndexCredit>, WebError> {
        let url = format!("{}/v1/feeds/{}", self.base, filter_guid(feed_guid));
        let file = match self
            .web
            .get_with_query(
                &url,
                &[("include", "source_contributors,tracks"), ("limit", "200")],
                MAX_RESPONSE_BYTES,
            )
            .map_err(WebError::for_index)
        {
            Ok(file) => file,
            Err(e) if is_not_held(&e) => {
                return Ok(Vec::new());
            }
            Err(e) => return Err(e),
        };
        let feed: CreditsData = decode_data(&file.bytes)?;
        let mut found = feed.source_contributors.unwrap_or_default();
        for track in feed
            .tracks
            .unwrap_or_default()
            .iter()
            .take(MAX_CREDIT_TRACKS)
        {
            let url = format!("{url}/tracks/{}", path_segment(&track.track_guid));
            let credits = self
                .web
                .get_with_query(
                    &url,
                    &[("include", "source_contributors")],
                    MAX_RESPONSE_BYTES,
                )
                .map_err(WebError::for_index)
                .ok()
                .and_then(|file| serde_json::from_slice::<Envelope<CreditsData>>(&file.bytes).ok())
                .and_then(|e| e.data.source_contributors);
            found.extend(credits.unwrap_or_default());
        }
        let mut seen = std::collections::HashSet::new();
        Ok(found
            .into_iter()
            .filter(|c| seen.insert((crate::people::normal_name(&c.name), c.role.clone())))
            .map(|c| IndexCredit {
                name: c.name,
                role: c.role,
                group: c.group_name,
                img: c.img,
                href: c.href,
                npub: c.npub,
            })
            .collect())
    }

    /// Send one `GET /v1/search`. The crate gives `q` and each filter, and no
    /// sort goes with them, so the rows keep the sequence of relevance
    /// (ADR 0151 item 8).
    fn send_search(
        &self,
        request: &IndexSearchRequest,
        fixed: &[(&str, &str)],
    ) -> Result<Vec<u8>, WebError> {
        let url = format!("{}/v1/search", self.base);
        let filters = index_filter_pairs(&request.filters);
        let mut query: Vec<(&str, &str)> = Vec::new();
        if let Some(q) = &request.q {
            query.push(("q", q));
        }
        query.extend_from_slice(fixed);
        query.extend(filters.iter().map(|(name, value)| (*name, value.as_str())));
        Ok(self
            .web
            .get_with_query(&url, &query, MAX_RESPONSE_BYTES)
            .map_err(WebError::for_index)?
            .bytes)
    }

    /// Search musicindex for feeds, with the request of a query text. A
    /// request that a feed cannot take gives no rows and sends nothing
    /// (ADR 0151).
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the request fails or its answer cannot decode.
    pub fn search(&self, request: &IndexSearchRequest) -> Result<Vec<SearchHit>, WebError> {
        let Some(request) = request.for_entity(IndexEntity::Feed) else {
            return Ok(Vec::new());
        };
        let bytes = self.send_search(&request, &[("type", "feed"), ("limit", "25")])?;
        let items: Vec<SearchItem> = decode_data(&bytes)?;
        Ok(items
            .into_iter()
            .filter(|i| i.entity_type == "feed")
            .map(|i| SearchHit {
                feed_guid: i.entity_id,
                title: i.title,
                artist: i.release_artist,
                image_url: i.feed_image_url,
                feed_url: i.feed_url,
                track_count: i.episode_count,
                kind_shown: search_release_kind(
                    i.medium.as_deref(),
                    i.release_kind.as_deref(),
                    i.episode_count,
                ),
                medium: i.medium,
            })
            .collect())
    }

    /// Search musicindex for feeds by a text that is only words, with no field
    /// (ADR 0151 item 3).
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the request fails or its answer cannot decode.
    pub fn search_words(&self, text: &str) -> Result<Vec<SearchHit>, WebError> {
        // Only the request of the plan is read. No note and no error is shown.
        match plan_search(text, true, Language::En) {
            SearchPlan::Send(request) => self.search(&request),
            SearchPlan::Skip(_) | SearchPlan::FieldError(_) => Ok(Vec::new()),
        }
    }

    /// Search musicindex for publisher feeds, with their link facts (ADR 0117
    /// item 1). The search sends at most 25 rows. A request that a publisher
    /// row cannot take gives no rows and sends nothing (ADR 0151).
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the request fails or its answer cannot decode.
    pub fn search_publishers(
        &self,
        request: &IndexSearchRequest,
    ) -> Result<Vec<PublisherHit>, WebError> {
        let Some(request) = request.for_entity(IndexEntity::Publisher) else {
            return Ok(Vec::new());
        };
        let bytes = self.send_search(
            &request,
            &[
                ("type", "publisher"),
                ("include", "link_facts"),
                ("limit", "25"),
            ],
        )?;
        let rows: Vec<PublisherRowData> = decode_data(&bytes)?;
        Ok(rows
            .into_iter()
            .filter(|row| row.entity_type == "publisher")
            .map(|row| PublisherHit {
                feed_guid: row.entity_id,
                title: row.title,
                image_url: row.feed_image_url,
                release_artist: row.release_artist,
                release_artist_source: row.release_artist_source,
                two_way_link_count: row.two_way_link_count,
                agreed_roles: row.agreed_roles.unwrap_or_default(),
                confirmed_release_artists: row.confirmed_release_artists.unwrap_or_default(),
            })
            .collect())
    }

    /// The artist names that start with `prefix`, for the name rows of the
    /// field list. The route starts at the first sort key at or after the
    /// prefix and does not filter, so this keeps only the names that start with
    /// the prefix, with no case difference. It gives at most 8 different names,
    /// in the order of the answer. An empty prefix gives no name and sends
    /// nothing.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the request fails or its answer cannot decode.
    pub fn artist_names(&self, prefix: &str) -> Result<Vec<String>, WebError> {
        self.names_by_prefix("/v1/artist-names", prefix, |row: ArtistNameRow| {
            Some(row.name)
        })
    }

    /// Gives up to 8 distinct release titles that start with the prefix.
    /// The filter and order follow `artist_names`.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the request fails or its answer cannot decode.
    pub fn release_titles(&self, prefix: &str) -> Result<Vec<String>, WebError> {
        self.names_by_prefix("/v1/feeds/by-name", prefix, |row: ReleaseTitleRow| {
            row.title
        })
    }

    /// Gives up to 8 feed hosts that start with the prefix, for the rows after
    /// `host:` (musicindex ADR 0118 R-QUERY-7 item 2). The filter and order
    /// follow `artist_names`. A node without the capability `host_list` answers
    /// 404, and then there are no rows. The rows do not give `feed_count`,
    /// because it counts no subdomain and a `host:` search does.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the request fails or its answer cannot decode.
    pub fn hosts(&self, prefix: &str) -> Result<Vec<String>, WebError> {
        match self.names_by_prefix("/v1/hosts", prefix, |row: HostRow| Some(row.host)) {
            Err(error) if error.status() == Some(404) => Ok(Vec::new()),
            answer => answer,
        }
    }

    fn names_by_prefix<Row: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        prefix: &str,
        name_of: impl FnMut(Row) -> Option<String>,
    ) -> Result<Vec<String>, WebError> {
        const MOST: usize = 8;
        let wanted = musicindex_search::name_order::fold_marks(prefix);
        if wanted.is_empty() {
            return Ok(Vec::new());
        }
        let url = format!("{}{path}", self.base);
        let bytes = self
            .web
            .get_with_query(
                &url,
                &[("from", prefix), ("limit", "20")],
                MAX_RESPONSE_BYTES,
            )
            .map_err(WebError::for_index)?
            .bytes;
        let rows: Vec<Row> = decode_data(&bytes)?;
        let mut names: Vec<String> = Vec::new();
        for name in rows.into_iter().filter_map(name_of) {
            if musicindex_search::name_order::fold_marks(&name).starts_with(&wanted)
                && !names.contains(&name)
            {
                names.push(name);
                if names.len() == MOST {
                    break;
                }
            }
        }
        Ok(names)
    }

    /// The values of a publisher feed for a person: its picture, its
    /// website, its Nostr key and its payment routes (ADR 0117 item 2). Gives
    /// `None` when musicindex does not know the feed.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the request fails.
    pub fn publisher_values(&self, feed_guid: &str) -> Result<Option<PublisherValues>, WebError> {
        let url = format!("{}/v1/feeds/{}", self.base, filter_guid(feed_guid));
        match self
            .web
            .get_with_query(
                &url,
                &[("include", "source_links,source_ids,payment_routes")],
                MAX_RESPONSE_BYTES,
            )
            .map_err(WebError::for_index)
        {
            Ok(file) => decode_data::<PublisherFeedData>(&file.bytes).map(|data| Some(data.into())),
            Err(e) if is_not_held(&e) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// The feeds that a publisher feed lists as remote items.
    ///
    /// # Errors
    ///
    /// Gives a [`WebError`] when the request fails.
    pub fn feed_remote_items(&self, feed_guid: &str) -> Result<Option<Vec<SearchHit>>, WebError> {
        let url = format!("{}/v1/feeds/{}", self.base, filter_guid(feed_guid));
        match self
            .web
            .get_with_query(&url, &[("include", "remote_items")], MAX_RESPONSE_BYTES)
            .map_err(WebError::for_index)
        {
            Ok(file) => decode_data::<RemoteItemsData>(&file.bytes).map(|data| {
                Some(
                    data.remote_items
                        .into_iter()
                        .filter_map(|item| {
                            Some(SearchHit {
                                feed_guid: item.remote_feed_guid?,
                                title: item.remote_feed_title,
                                artist: item.remote_release_artist,
                                image_url: item.remote_feed_image_url,
                                feed_url: item.remote_feed_url,
                                track_count: item.remote_episode_count,
                                kind_shown: search_release_kind(
                                    item.medium.as_deref(),
                                    None,
                                    item.remote_episode_count,
                                ),
                                medium: item.medium,
                            })
                        })
                        .collect(),
                )
            }),
            Err(error) if is_not_held(&error) => Ok(None),
            Err(error) => Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TestServer;

    #[test]
    fn a_guid_gives_its_feed_address_and_an_unknown_guid_gives_none() {
        let server = TestServer::start(vec![
            (
                "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f810",
                200,
                br#"{"data":{"feed_url":"https://example.com/a.xml","title":"A"}}"#.to_vec(),
            ),
            (
                "/v1/search",
                200,
                br#"{"data":[{"entity_type":"feed","entity_id":"g1","title":"A","release_artist":"Ann"},{"entity_type":"track","entity_id":"t1"}]}"#.to_vec(),
            ),
        ]);
        let index = MusicIndex::new(Web::new(), &server.url(""));
        assert_eq!(
            index
                .feed_url("917393e3-1b1e-5cef-ace4-edaa54e1f810")
                .unwrap()
                .as_deref(),
            Some("https://example.com/a.xml")
        );
        assert_eq!(
            index
                .feed_url("00000000-0000-0000-0000-000000000000")
                .unwrap(),
            None
        );
        let hits = index.search(&IndexSearchRequest::words("ann")).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].feed_guid, "g1");
        assert_eq!(hits[0].artist.as_deref(), Some("Ann"));
    }

    #[test]
    fn feed_search_gives_the_kind_word_of_r_word_1() {
        let server = TestServer::start(vec![(
            "/v1/search",
            200,
            br#"{"data":[
                {"entity_type":"feed","entity_id":"g0","episode_count":0},
                {"entity_type":"feed","entity_id":"g1","episode_count":1},
                {"entity_type":"feed","entity_id":"g2","episode_count":2},
                {"entity_type":"feed","entity_id":"g5","episode_count":5},
                {"entity_type":"feed","entity_id":"g12","episode_count":12,"release_kind":" EP "},
                {"entity_type":"feed","entity_id":"g3","episode_count":3,"release_kind":"unknown"},
                {"entity_type":"feed","entity_id":"stated","release_kind":"single"},
                {"entity_type":"feed","entity_id":"none"},
                {"entity_type":"feed","entity_id":"unknown","medium":"music","release_kind":"unknown"},
                {"entity_type":"feed","entity_id":"m1","episode_count":1,"medium":"music"},
                {"entity_type":"feed","entity_id":"ml","episode_count":0,"medium":"musicL"},
                {"entity_type":"feed","entity_id":"pod","episode_count":9,"medium":"podcast"}
            ]}"#
            .to_vec(),
        )]);
        let index = MusicIndex::new(Web::new(), &server.url(""));
        let hits = index.search(&IndexSearchRequest::words("ann")).unwrap();
        let kinds: Vec<_> = hits
            .iter()
            .map(|hit| (hit.feed_guid.as_str(), hit.track_count, hit.kind_shown))
            .collect();
        assert_eq!(
            kinds,
            [
                ("g0", Some(0), Some("album")),
                ("g1", Some(1), Some("single")),
                ("g2", Some(2), Some("album")),
                // A track count never gives "EP".
                ("g5", Some(5), Some("album")),
                ("g12", Some(12), Some("ep")),
                ("g3", Some(3), Some("album")),
                ("stated", None, Some("single")),
                ("none", None, None),
                ("unknown", None, None),
                ("m1", Some(1), Some("single")),
                ("ml", Some(0), Some("playlist")),
                ("pod", Some(9), None),
            ],
            "musicindex ADR 0080 R-WORD-1. Use the feed data to set the type in search_release_kind."
        );
    }

    #[test]
    fn feeds_by_url_gives_the_matching_guid_and_address() {
        let server = TestServer::start(vec![(
            "/v1/feeds/by-url?url=https%3A%2F%2Fexample.com%2Fa.xml",
            200,
            br#"{"data":{"feed_guid":"g-1","href":"/v1/feeds/g-1","match":"feed_url","matched_url":"https://example.com/a.xml"}}"#.to_vec(),
        ), (
            "/v1/feeds/by-url?url=https%3A%2F%2Fexample.com%2Fb.xml",
            200,
            br#"{"data":{"feed_guid":"g-2","href":"/v1/feeds/g-2","match":"copy","matched_url":"https://example.com/b.xml"}}"#.to_vec(),
        )]);
        let index = MusicIndex::new(Web::new(), &server.url(""));
        let copy = index
            .feed_url_match("https://example.com/b.xml")
            .unwrap()
            .unwrap();
        assert_eq!(copy.match_kind, "copy");
        assert_eq!(copy.feed_guid, "g-2");
        assert_eq!(
            index.feeds_by_url("https://example.com/a.xml").unwrap(),
            [("g-1".to_owned(), "https://example.com/a.xml".to_owned())],
            "ADR 0249 item 9: fix MusicIndex::feeds_by_url"
        );
        assert!(
            index
                .feeds_by_url("https://example.com/b.xml")
                .unwrap()
                .is_empty(),
            "ADR 0249 item 9: a copy match is not a feed at the address. Fix MusicIndex::feeds_by_url"
        );
    }

    #[test]
    fn return_wait_reads_until_null_missing_and_failed_answers() {
        let server = TestServer::start(vec![
            (
                "/v1/feeds/f0000000-0000-0000-0000-000000000001",
                200,
                br#"{"data":{"return_wait_until":200}}"#.to_vec(),
            ),
            (
                "/v1/feeds/a0000000-0000-0000-0000-000000000002",
                200,
                br#"{"data":{"return_wait_until":null}}"#.to_vec(),
            ),
            (
                "/v1/feeds/b0000000-0000-0000-0000-000000000003",
                200,
                br#"{"data":{}}"#.to_vec(),
            ),
        ]);
        let index = MusicIndex::new(Web::new(), &server.url(""));
        assert_eq!(
            index.return_wait("f0000000-0000-0000-0000-000000000001"),
            ReturnWait::Until(200),
            "ADR 0190 item 1: preserve the reported wait; fix the response decode."
        );
        assert_eq!(
            index.return_wait("a0000000-0000-0000-0000-000000000002"),
            ReturnWait::None,
            "ADR 0190 item 1: treat null as no wait; fix field presence handling."
        );
        assert_eq!(
            index.return_wait("b0000000-0000-0000-0000-000000000003"),
            ReturnWait::Unknown,
            "ADR 0190 item 1: treat a missing key as unknown; fix field presence handling."
        );
        assert_eq!(
            index.return_wait("c0000000-0000-0000-0000-000000000004"),
            ReturnWait::Unknown,
            "ADR 0190 item 1: treat a failed read as unknown; fix read handling."
        );
    }

    #[test]
    fn return_warning_reports_wait_follow_and_unknown_states() {
        let future = return_warning(ReturnWait::Until(200), 100);
        assert_eq!(
            future,
            ReturnWarning {
                state: ReturnWaitState::Waits,
                until: Some(200),
                too_far: false
            },
            "ADR 0190 items 2 and 7: report an active wait; fix the warning state."
        );
        assert_eq!(
            return_warning(ReturnWait::None, 100).state,
            ReturnWaitState::Follows,
            "ADR 0190 item 3: report that Music Index follows; fix null handling."
        );
        assert_eq!(
            return_warning(ReturnWait::Until(100), 100).state,
            ReturnWaitState::Follows,
            "ADR 0190 item 3: a past or current time follows; fix time comparison."
        );
        assert_eq!(
            return_warning(ReturnWait::Unknown, 100).state,
            ReturnWaitState::Unknown,
            "ADR 0190 item 4: report an unknown wait; fix unknown handling."
        );
        assert!(
            return_warning(ReturnWait::Until(100 + 23 * 60 * 60), 100).too_far,
            "ADR 0190 item 7: include the 30 second send delay; fix the horizon check."
        );
    }

    #[test]
    fn a_feed_gives_its_build_time_and_its_copies_and_a_404_gives_none() {
        let server = TestServer::start(vec![
            (
                "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f810",
                200,
                br#"{"data":{"feed_url":"https://example.com/a.xml","title":"A","last_build_date":1710288000}}"#.to_vec(),
            ),
            (
                "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f811",
                200,
                br#"{"data":{"feed_url":"https://example.com/b.xml","title":"B","last_build_date":null}}"#.to_vec(),
            ),
            (
                "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f810/copies",
                200,
                br#"{"data":[
                    {"url":"https://mirror.example/a.xml","first_seen":1,"open":true,"differs_recipients":true,"resolution":null},
                    {"url":"https://mirror.example/b.xml","open":false,"differs_recipients":false}
                ],"pagination":{"cursor":null,"has_more":false},"meta":{},"copies_over_limit":0}"#.to_vec(),
            ),
        ]);
        let index = MusicIndex::new(Web::new(), &server.url(""));
        let feed = index
            .feed("917393e3-1b1e-5cef-ace4-edaa54e1f810")
            .unwrap()
            .unwrap();
        assert_eq!(feed.last_build_date, Some(1_710_288_000));
        let none = index
            .feed("917393e3-1b1e-5cef-ace4-edaa54e1f811")
            .unwrap()
            .unwrap();
        assert_eq!(none.last_build_date, None);

        let copies = index
            .feed_copies("917393e3-1b1e-5cef-ace4-edaa54e1f810")
            .unwrap()
            .unwrap();
        assert_eq!(copies.len(), 2);
        assert_eq!(copies[0].url, "https://mirror.example/a.xml");
        assert!(copies[0].open && copies[0].differs_recipients);
        assert!(!copies[1].open && !copies[1].differs_recipients);
        assert_eq!(
            index
                .feed_copies("00000000-0000-0000-0000-000000000000")
                .unwrap(),
            None
        );
    }

    #[test]
    fn the_copies_follow_the_cursor_to_the_last_page_and_stop_at_the_cap() {
        const GUID: &str = "917393e3-1b1e-5cef-ace4-edaa54e1f810";
        let server = TestServer::start(vec![
            (
                "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f810/copies",
                200,
                br#"{"data":[{"url":"https://m.example/1.xml","open":true,"differs_recipients":false}],
                    "pagination":{"cursor":"next page","has_more":true}}"#.to_vec(),
            ),
            (
                "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f810/copies?cursor=next%20page",
                200,
                br#"{"data":[{"url":"https://m.example/2.xml","open":true,"differs_recipients":true}],
                    "pagination":{"cursor":null,"has_more":false}}"#.to_vec(),
            ),
            (
                "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f811/copies",
                200,
                br#"{"data":[{"url":"https://m.example/loop.xml"}],
                    "pagination":{"cursor":"same","has_more":true}}"#.to_vec(),
            ),
            (
                "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f811/copies?cursor=same",
                200,
                br#"{"data":[{"url":"https://m.example/loop.xml"}],
                    "pagination":{"cursor":"same","has_more":true}}"#.to_vec(),
            ),
        ]);
        let index = MusicIndex::new(Web::new(), &server.url(""));
        let copies = index.feed_copies(GUID).unwrap().unwrap();
        let urls: Vec<&str> = copies.iter().map(|c| c.url.as_str()).collect();
        assert_eq!(urls, ["https://m.example/1.xml", "https://m.example/2.xml"]);
        assert!(copies[1].differs_recipients);

        // A cursor that never ends stops at the page cap.
        let looped = index
            .feed_copies("917393e3-1b1e-5cef-ace4-edaa54e1f811")
            .unwrap()
            .unwrap();
        assert_eq!(looped.len(), COPIES_PAGE_CAP);
    }

    #[test]
    fn feed_routes_and_track_routes_give_the_recipients_and_the_tracks_and_a_404_gives_none() {
        let server = TestServer::start(vec![
            (
                "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f810",
                200,
                br#"{"data":{"title":"Album","payment_routes":[
                    {"recipient_name":"Ann","route_type":"node","address":"02aa","split":95,"fee":false,"custom_key":null,"custom_value":null},
                    {"recipient_name":null,"route_type":"node","address":"02bb","split":5,"fee":true,"custom_key":"7629169","custom_value":"acct"}
                ],"tracks":[{"track_guid":"aa11","title":"Track One"}]}}"#
                    .to_vec(),
            ),
            (
                "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f810/tracks/Track%201%2FA",
                200,
                br#"{"data":{"title":"Track One","payment_routes":[
                    {"recipient_name":"Ann","route_type":"node","address":"02aa","split":95,"fee":false,"custom_key":null,"custom_value":null}
                ]}}"#
                    .to_vec(),
            ),
        ]);
        let index = MusicIndex::new(Web::new(), &server.url(""));

        let feed = index
            .feed_routes("917393e3-1b1e-5cef-ace4-edaa54e1f810")
            .unwrap()
            .unwrap();
        assert_eq!(feed.title, "Album");
        assert_eq!(feed.recipients.len(), 2);
        assert_eq!(feed.recipients[0].name.as_deref(), Some("Ann"));
        assert_eq!(feed.recipients[0].split.as_deref(), Some("95"));
        assert_eq!(feed.recipients[0].fee, None);
        assert_eq!(feed.recipients[1].fee.as_deref(), Some("true"));
        assert_eq!(feed.recipients[1].custom_key.as_deref(), Some("7629169"));
        assert_eq!(feed.tracks.len(), 1);
        assert_eq!(feed.tracks[0].track_guid, "aa11");
        assert_eq!(feed.tracks[0].title, "Track One");

        let track = index
            .track_routes("917393e3-1b1e-5cef-ace4-edaa54e1f810", "Track 1/A")
            .unwrap()
            .unwrap();
        assert_eq!(track.title, "Track One");
        assert_eq!(track.recipients.len(), 1);
        assert_eq!(track.tracks, Vec::new());

        assert_eq!(
            index
                .feed_routes("00000000-0000-0000-0000-000000000000")
                .unwrap(),
            None
        );
        assert_eq!(
            index
                .track_routes("00000000-0000-0000-0000-000000000000", "aa11")
                .unwrap(),
            None
        );
    }

    #[test]
    fn a_publisher_search_reads_the_link_facts_and_skips_other_rows() {
        let server = TestServer::start(vec![(
            "/v1/search",
            200,
            br#"{"data":[
                {"entity_type":"publisher","entity_id":"c0ffee-01","title":"Ann","release_artist":"Ann","release_artist_source":"itunes_author","feed_image_url":"https://img.example/a.png","two_way_link_count":3,"agreed_roles":["artist"],"confirmed_release_artists":["Ann"]},
                {"entity_type":"feed","entity_id":"f1","title":"Other"},
                {"entity_type":"publisher","entity_id":"c0ffee-02","title":"Bo"}
            ]}"#
                .to_vec(),
        )]);
        let index = MusicIndex::new(Web::new(), &server.url(""));
        let hits = index
            .search_publishers(&IndexSearchRequest::words("ann"))
            .unwrap();
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].feed_guid, "c0ffee-01");
        assert_eq!(hits[0].two_way_link_count, Some(3));
        assert_eq!(hits[0].agreed_roles, ["artist"]);
        assert_eq!(hits[0].confirmed_release_artists, ["Ann"]);
        assert_eq!(
            hits[0].release_artist_source.as_deref(),
            Some("itunes_author")
        );
        assert_eq!(hits[1].two_way_link_count, None);
        assert_eq!(hits[1].agreed_roles, Vec::<String>::new());
    }

    #[test]
    fn feed_credits_join_the_feed_and_its_tracks_with_each_name_and_role_one_time() {
        let server = TestServer::start(vec![
            (
                "/v1/feeds/c0ffee-01",
                200,
                br#"{"data":{"source_contributors":[{"name":"Ann","role":"vocalist","group_name":"Music","href":"https://a.example"}],
                    "tracks":[{"track_guid":"t1","title":"One"},{"track_guid":"t2","title":"Two"}]}}"#
                    .to_vec(),
            ),
            (
                "/v1/feeds/c0ffee-01/tracks/t1",
                200,
                br#"{"data":{"source_contributors":[{"name":" ann","role":"vocalist"},{"name":"Bo","role":"bassist","npub":"npub1bo"}]}}"#
                    .to_vec(),
            ),
        ]);
        let index = MusicIndex::new(Web::new(), &server.url(""));
        let credits = index.feed_credits("c0ffee-01").unwrap();
        let names: Vec<_> = credits.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Ann", "Bo"], "ADR 0146 item 8");
        assert_eq!(credits[0].group.as_deref(), Some("Music"));
        assert_eq!(credits[1].npub.as_deref(), Some("npub1bo"));
        assert_eq!(index.feed_credits("c0ffee-09").unwrap().len(), 0);
    }

    #[test]
    fn publisher_values_give_the_website_the_npub_and_the_routes() {
        let server = TestServer::start(vec![(
            "/v1/feeds/c0ffee-01",
            200,
            br#"{"data":{"title":"Ann","description":"About Ann","feed_url":"https://feed.example/ann.xml","image_url":"https://img.example/a.png",
                "source_links":[{"link_type":"other","url":"https://x.example"},{"link_type":"website","url":"https://ann.example"}],
                "source_ids":[{"scheme":"other","value":"x"},{"scheme":"nostr_npub","value":"npub1ann"}],
                "payment_routes":[{"recipient_name":"Ann","route_type":"node","address":"02aa","split":100,"fee":false}]}}"#
                .to_vec(),
        )]);
        let index = MusicIndex::new(Web::new(), &server.url(""));
        let values = index.publisher_values("c0ffee-01").unwrap().unwrap();
        assert_eq!(values.title.as_deref(), Some("Ann"));
        assert_eq!(
            serde_json::to_value(&values).unwrap()["description"],
            "About Ann",
            "ADR 0381 item 62. Include the feed description in the values."
        );
        assert_eq!(
            values.feed_url.as_deref(),
            Some("https://feed.example/ann.xml")
        );
        assert_eq!(
            values.image_url.as_deref(),
            Some("https://img.example/a.png")
        );
        assert_eq!(values.website.as_deref(), Some("https://ann.example"));
        assert_eq!(values.npub.as_deref(), Some("npub1ann"));
        assert_eq!(values.routes.len(), 1);
        assert_eq!(values.routes[0].address.as_deref(), Some("02aa"));
        assert_eq!(
            index
                .publisher_values("00000000-0000-0000-0000-000000000000")
                .unwrap(),
            None
        );
    }

    #[test]
    fn a_publisher_feed_gives_its_remote_items() {
        let server = TestServer::start(vec![(
            "/v1/feeds/c0ffee-01",
            200,
            br#"{"data":{"remote_items":[{"position":0,"remote_feed_guid":"release-1","remote_feed_url":"https://feed.example/a.xml","remote_feed_title":"Album A","remote_release_artist":"Ann","remote_episode_count":12},{"position":1,"remote_feed_guid":"release-2","remote_feed_title":"Album B"},{"position":2,"remote_feed_guid":"list-1","medium":"musicL","remote_episode_count":1}]}}"#.to_vec(),
        )]);
        let index = MusicIndex::new(Web::new(), &server.url(""));
        let hits = index.feed_remote_items("c0ffee-01").unwrap().unwrap();
        assert_eq!(hits.len(), 3);
        assert_eq!(hits[0].feed_guid, "release-1");
        assert_eq!(
            hits[0].feed_url.as_deref(),
            Some("https://feed.example/a.xml")
        );
        assert_eq!(hits[0].artist.as_deref(), Some("Ann"));
        assert_eq!(hits[1].title.as_deref(), Some("Album B"));
        let message = "musicindex ADR 0080 R-WORD-1. Use the feed data to set the type in search_release_kind.";
        assert_eq!(
            (hits[0].track_count, hits[0].kind_shown),
            (Some(12), Some("album")),
            "{message}"
        );
        assert_eq!(
            (hits[1].track_count, hits[1].kind_shown),
            (None, None),
            "{message}"
        );
        assert_eq!(hits[2].kind_shown, Some("playlist"), "{message}");
        assert_eq!(hits[2].medium.as_deref(), Some("musicL"), "{message}");
    }

    fn sent_q(text: &str, plain: bool) -> Option<String> {
        match plan_search(text, plain, Language::En) {
            SearchPlan::Send(request) => request.q,
            other => panic!("{text} must send a request, got {other:?}"),
        }
    }

    #[test]
    fn adr_0151_a_start_text_never_gives_a_field() {
        assert_eq!(sent_q("In:Flux", true).as_deref(), Some("In:Flux"));
        assert_eq!(sent_q("kind:nope", true).as_deref(), Some("kind:nope"));
        assert_eq!(sent_q("Ann Smith", true).as_deref(), Some("Ann Smith"));
        assert_eq!(sent_q("Ann -Smith", true).as_deref(), Some("Ann -Smith"));
        assert_eq!(plan_search("", true, Language::En), SearchPlan::Skip(None));
    }

    #[test]
    fn adr_0151_a_typed_text_reads_its_fields() {
        assert!(matches!(
            plan_search("kind:nope", false, Language::En),
            SearchPlan::FieldError(message) if message.starts_with("kind:")
        ));
        assert!(matches!(
            plan_search("in:flux", false, Language::En),
            SearchPlan::FieldError(_)
        ));
        assert_eq!(sent_q("\"in:flux\"", false).as_deref(), Some("\"in:flux\""));
        // The `kind:` values of a text such as `kind:ep` send no request, and
        // the crate gives the note (musicindex ADR 0118 R-QUERY-8).
        assert_eq!(
            plan_search("kind:ep", false, Language::En),
            SearchPlan::Skip(Some(SearchNote {
                code: "no_index_part",
                message: "No results. Music Index has no rows for these fields.".to_owned(),
            }))
        );
    }

    #[test]
    fn adr_0151_a_field_error_gives_only_the_first_message() {
        let SearchPlan::FieldError(message) =
            plan_search("kind:nope after:soon", false, Language::En)
        else {
            panic!("a field error");
        };
        assert!(message.starts_with("kind:"), "{message}");
        assert!(!message.contains("after:"), "{message}");
    }

    #[test]
    fn adr_0151_each_skip_with_a_cause_gives_its_note() {
        let code = |text: &str| match plan_search(text, false, Language::En) {
            SearchPlan::Skip(Some(note)) => note.code,
            other => panic!("{text} must give a note, got {other:?}"),
        };
        assert_eq!(code("ann is:ready"), "library_only");
        assert_eq!(code("in:index is:ready"), "conflict");
        assert_eq!(code("-remix"), "exclusions_only");
        assert_eq!(code("ann -kind:single"), "not_supported");
        assert_eq!(code("in:index"), "no_index_part");
        // The node states no `search_role_filter`, so a `role:` field
        // sends no request (musicindex ADR 0118 R-QUERY-23 item 5).
        assert_eq!(code("ann role:label"), "role_unavailable");
        // The node takes up to 10 `not_` parameters in one request.
        let eleven = (1..=11).map(|n| format!("-w{n}")).collect::<Vec<_>>();
        assert_eq!(
            code(&format!("ann {}", eleven.join(" "))),
            "too_many_exclusions"
        );
        let message = |text: &str| match plan_search(text, false, Language::En) {
            SearchPlan::Skip(Some(note)) => note.message,
            other => panic!("{text} must give a note, got {other:?}"),
        };
        assert_eq!(
            message("ann is:ready"),
            "This search uses a Library field. Remove is:, playlist:, has: or in:library to search Music Index."
        );
        assert_eq!(
            message("ann -kind:single"),
            "Music Index cannot exclude kind: yet. Remove the - from the field."
        );
    }

    #[test]
    fn adr_0151_a_publisher_search_names_each_field_with_no_request() {
        let note = |text: &str| match plan_publisher_search(text, false, Language::En) {
            SearchPlan::Skip(Some(note)) => note.message,
            other => panic!("{text} must give a note, got {other:?}"),
        };
        for (text, token) in [
            ("kind:single", "kind:"),
            ("able after:2026-01", "after:"),
            ("able before:2026-01", "before:"),
            ("able duration:>5m", "duration:"),
            ("able release:x", "release:"),
        ] {
            assert_eq!(
                note(text),
                format!(
                    "{token} does not apply to artists and labels. Remove the field to search artists and labels."
                ),
                "{text}"
            );
        }
        assert_eq!(
            note("able kind:single after:2026-01 release:x after:2026-02"),
            "kind:, after: and release: do not apply to artists and labels. Remove the fields to search artists and labels."
        );
        // The general note of the crate comes first (musicindex ADR 0118
        // R-QUERY-8).
        assert_eq!(
            note("able kind:ep"),
            "No results. Music Index has no rows for these fields."
        );
    }

    #[test]
    fn adr_0151_a_publisher_search_keeps_each_other_plan() {
        assert!(matches!(
            plan_publisher_search("able artist:ann -release:x", false, Language::En),
            SearchPlan::Send(_)
        ));
        assert!(matches!(
            plan_publisher_search("kind:single", true, Language::En),
            SearchPlan::Send(_)
        ));
        assert!(matches!(
            plan_publisher_search("kind:nope", false, Language::En),
            SearchPlan::FieldError(_)
        ));
        assert!(matches!(
            plan_publisher_search("in:index", false, Language::En),
            SearchPlan::Skip(Some(note)) if note.code == "no_index_part"
        ));
        assert!(matches!(
            plan_publisher_search(r"artist:\", false, Language::En),
            SearchPlan::Skip(Some(note)) if note.code == "no_index_part"
        ));
        assert!(matches!(
            plan_publisher_search("able is:ready", false, Language::En),
            SearchPlan::Skip(Some(note)) if note.code == "library_only"
        ));
    }

    #[test]
    fn only_the_404_of_music_index_says_that_a_feed_is_absent() {
        const GUID: &str = "917393e3-1b1e-5cef-ace4-edaa54e1f810";
        let route: &'static str = Box::leak(format!("/v1/feeds/{GUID}").into_boxed_str());
        let server = TestServer::start(Vec::new());
        let index = MusicIndex::new(Web::new(), &server.url(""));
        let read = |status: u16, body: &str| {
            server.set(route, status, body.as_bytes().to_vec());
            index.feed_presence(GUID).map_err(|e| e.kind())
        };
        // The body that api.musicindex.org gives.
        assert_eq!(
            read(404, r#"{"error":"feed not found"}"#),
            Ok(IndexPresence::Absent)
        );
        assert_eq!(
            read(
                404,
                r#"{"error":"feed not found","superseded_by":"new-guid"}"#
            ),
            Ok(IndexPresence::Superseded("new-guid".to_owned()))
        );
        for body in [
            "",
            "<html>Sign in</html>",
            "{}",
            "[]",
            r#"["feed not found",null]"#,
            r#"{"error":"no such page"}"#,
            r#"{"error":"feed not found","superseded_by":""}"#,
            r#"{"error":"feed not found","superseded_by":7}"#,
        ] {
            assert_eq!(
                read(404, body),
                Err(WebErrorKind::Status),
                "ADR 0200 item 6: the 404 body {body:?} is not the answer of Music Index. Fix feed_presence: give the error."
            );
        }
        for body in [
            "",
            "<html>Sign in</html>",
            "{}",
            r#"{"data":null}"#,
            r#"{"data":{}}"#,
            r#"{"data":{"title":"A"}}"#,
            r#"[["https://a.example/feed.xml",null,null]]"#,
            r#"{"data":["https://a.example/feed.xml",null,null]}"#,
            r#"{"data":{"feed_url":"unknown"}}"#,
            r#"{"data":{"feed_url":"https:a.example/feed.xml"}}"#,
            r#"{"data":{"feed_guid":"other","feed_url":"https://a.example/feed.xml"}}"#,
            r#"{"data":{"feed_url":"ftp://a.example/feed.xml"}}"#,
        ] {
            assert_eq!(
                read(200, body),
                Err(WebErrorKind::Decode),
                "ADR 0200 item 6: the body {body:?} says nothing about the feed. Fix feed_presence: give the error."
            );
        }
        assert_eq!(read(500, ""), Err(WebErrorKind::Status));
    }

    #[test]
    fn an_unreadable_answer_is_an_error_in_each_read_of_a_feed() {
        const GUID: &str = "917393e3-1b1e-5cef-ace4-edaa54e1f810";
        const ROUTES: [&str; 5] = [
            "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f810",
            "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f810/copies",
            "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f810/tracks/t",
            "/v1/feeds/by-url",
            "/v1/feed-problems",
        ];
        let server = TestServer::start(Vec::new());
        let index = MusicIndex::new(Web::new(), &server.url(""));
        let read = |status: u16, body: &str| {
            for route in ROUTES {
                server.set(route, status, body.as_bytes().to_vec());
            }
            [
                index.feed_copies(GUID).map(|_| ()),
                index.feed_routes(GUID).map(|_| ()),
                index.track_routes(GUID, "t").map(|_| ()),
                index.feed_keys(GUID).map(|_| ()),
                index.feed_credits(GUID).map(|_| ()),
                index.publisher_values(GUID).map(|_| ()),
                index.feed_remote_items(GUID).map(|_| ()),
                index.waiting_links(GUID).map(|_| ()),
                index
                    .feed_url_match("https://a.example/feed.xml")
                    .map(|_| ()),
            ]
            .map(|read| read.map_err(|e| e.kind()))
        };
        let page = "<html>Sign in</html>";
        let service = r#"{"error":"track service not found"}"#;
        assert_eq!(read(404, service), [Err(WebErrorKind::Status); 9]);
        assert_eq!(read(200, page), [Err(WebErrorKind::Decode); 9]);
        assert_eq!(read(404, page), [Err(WebErrorKind::Status); 9]);
        assert_eq!(read(404, r#"{"error":"feed not found"}"#), [Ok(()); 9]);
        server.set(
            ROUTES[2],
            404,
            br#"{"error":"track t not found in feed f"}"#.to_vec(),
        );
        assert_eq!(index.track_routes(GUID, "t").unwrap(), None);
    }

    #[test]
    fn adr_0151_a_search_answer_that_cannot_decode_is_an_error() {
        let server = crate::testing::TestServer::start(Vec::new());
        server.set("/v1/search", 200, b"not json".to_vec());
        let index = MusicIndex::new(Web::new(), &server.url(""));
        let words = IndexSearchRequest::words("ann");
        assert_eq!(
            index.search(&words).unwrap_err().kind(),
            WebErrorKind::Decode
        );
        assert_eq!(
            index.search_publishers(&words).unwrap_err().kind(),
            WebErrorKind::Decode
        );
    }

    fn tokens(list: &FieldList) -> Vec<&'static str> {
        list.rows
            .iter()
            .filter_map(|row| match row {
                FieldRow::Field { token, .. } => Some(*token),
                FieldRow::Value { .. } => None,
            })
            .collect()
    }

    fn value_words(list: &FieldList) -> Vec<&'static str> {
        list.rows
            .iter()
            .filter_map(|row| match row {
                FieldRow::Value { value, .. } => Some(*value),
                FieldRow::Field { .. } => None,
            })
            .collect()
    }

    #[test]
    fn a_name_with_a_space_gets_quotes() {
        assert_eq!(name_insert("Bjork"), "Bjork");
        assert_eq!(name_insert("The Ben"), "\"The Ben\"");
    }

    #[test]
    fn a_field_start_gives_the_field_row_and_its_edit_range() {
        let list = field_list("ki", 2, None, Language::En);
        assert_eq!(tokens(&list), vec!["kind:"]);
        assert_eq!(list.edit, Some(Utf16Range { start: 0, end: 2 }));
        let FieldRow::Field { values, insert, .. } = &list.rows[0] else {
            panic!("a field row");
        };
        assert!(values.contains(&"single"));
        assert_eq!(insert, "kind:");
    }

    #[test]
    fn a_text_field_row_inserts_its_quoted_placeholder_and_selects_the_text() {
        let list = field_list("art", 3, None, Language::En);
        assert_eq!(tokens(&list), vec!["artist:"]);
        let FieldRow::Field {
            example,
            placeholder,
            insert,
            select,
            ..
        } = &list.rows[0]
        else {
            panic!("a field row");
        };
        assert_eq!(
            (example.as_str(), placeholder.as_deref(), insert.as_str()),
            (
                "artist:\"artist name\"",
                Some("artist name"),
                "artist:\"artist name\""
            )
        );
        assert_eq!(*select, Some(Utf16Range { start: 8, end: 19 }));
        let FieldRow::Field {
            placeholder,
            select,
            ..
        } = &field_list("ki", 2, None, Language::En).rows[0]
        else {
            panic!("a field row");
        };
        assert_eq!((placeholder.as_deref(), *select), (None, None));
    }

    #[test]
    fn a_value_start_gives_the_value_rows() {
        let list = field_list("kind:s", 6, None, Language::En);
        assert_eq!(value_words(&list), vec!["single"]);
        assert_eq!(list.edit, Some(Utf16Range { start: 5, end: 6 }));
        assert_eq!(list.error, None);
    }

    #[test]
    fn the_edit_range_is_in_utf16_code_units() {
        let text = "Bj\u{f6}rk \u{1f3b5} ki";
        let end = text.encode_utf16().count();
        assert!(end < text.len());
        let list = field_list(text, end, None, Language::En);
        assert_eq!(tokens(&list), vec!["kind:"]);
        assert_eq!(
            list.edit,
            Some(Utf16Range {
                start: end - 2,
                end
            })
        );
    }

    #[test]
    fn a_cursor_inside_a_surrogate_pair_moves_back_and_a_far_cursor_clamps() {
        // The note is 2 code units and starts at offset 2.
        let text = "a \u{1f3b5}";
        let inside = field_list(text, 3, None, Language::En);
        let before = field_list(text, 2, None, Language::En);
        assert_eq!(inside, before);
        let far = field_list("ki", 99, None, Language::En);
        assert_eq!(tokens(&far), vec!["kind:"]);
        assert_eq!(far.edit, Some(Utf16Range { start: 0, end: 2 }));
    }

    #[test]
    fn a_library_field_gives_no_row() {
        for text in ["is", "in", "has", "playlist"] {
            let list = field_list(text, text.len(), None, Language::En);
            assert!(
                !tokens(&list)
                    .iter()
                    .any(|t| ["is:", "in:", "has:", "playlist:"].contains(t)),
                "{text}"
            );
        }
        assert_eq!(field_list("is:", 3, None, Language::En).rows.len(), 0);
    }

    #[test]
    fn a_wrong_value_under_the_cursor_gives_its_error() {
        let list = field_list("kind:nope", 7, None, Language::En);
        assert!(list.error.as_deref().unwrap().starts_with("kind:"));
        assert_eq!(list.rows.len(), 0);
        assert_eq!(field_list("kind:single", 3, None, Language::En).error, None);
    }

    #[test]
    fn a_term_with_no_letters_gives_no_field_row() {
        let fix = "musicindex ADR 0118 R-QUERY-7 item 4, ADR 0154 item 6. The rows of field_list come from field_list_rows of musicindex-search, which gives no field row for an empty prefix.";
        for (text, cursor) in [("", 0), ("foo ", 4), ("-", 1), ("foo -", 5), (" ki", 0)] {
            let list = field_list(text, cursor, None, Language::En);
            assert_eq!(tokens(&list), Vec::<&str>::new(), "{text:?}: {fix}");
        }
        // An empty value after a field name still gives its rows.
        let values = value_words(&field_list("kind:", 5, None, Language::En));
        assert!(values.contains(&"single"), "{values:?}");
    }

    #[test]
    fn the_publisher_scope_leaves_out_the_fields_that_give_no_request() {
        let publisher = Some(IndexEntity::Publisher);
        for (term, token) in [("ki", "kind:"), ("af", "after:"), ("re", "release:")] {
            let shown = |scope| tokens(&field_list(term, 2, scope, Language::En)).contains(&token);
            assert!(shown(None), "{token} shows with no scope");
            assert!(!shown(publisher), "{token} has no publisher row");
        }
        assert_eq!(
            tokens(&field_list("ar", 2, publisher, Language::En)),
            vec!["artist:"]
        );
        assert_eq!(
            field_list("kind:", 5, publisher, Language::En).rows.len(),
            0
        );
        assert!(field_list("kind:", 5, None, Language::En).rows.len() > 1);
        assert_eq!(
            field_list("release:ab", 10, publisher, Language::En).names,
            None
        );
    }

    #[test]
    fn an_artist_field_gives_the_names_request() {
        let names = field_list("artist:bj", 9, None, Language::En)
            .names
            .unwrap();
        assert_eq!(names.field, "artist:");
        assert_eq!(names.prefix, "bj");
        let quoted = field_list("artist:\"bj \"", 12, None, Language::En)
            .names
            .unwrap();
        assert_eq!(quoted.prefix, "bj ");
        assert_eq!(
            field_list("artist:bj", 9, Some(IndexEntity::Publisher), Language::En)
                .names
                .unwrap()
                .prefix,
            "bj"
        );
        assert_eq!(field_list("kind:s", 6, None, Language::En).names, None);
    }

    #[test]
    fn a_quoted_release_prefix_gives_names_and_replaces_both_quotes() {
        let text = "release:\"ab\"";
        let list = field_list(text, 11, None, Language::En);
        let names = list.names.unwrap();
        assert_eq!(names.field, "release:");
        assert_eq!(names.prefix, "ab");
        assert_eq!(list.edit, Some(Utf16Range { start: 8, end: 12 }));

        let start = field_list(text, 9, None, Language::En).names.unwrap();
        assert_eq!(start.prefix, "");
    }

    #[test]
    fn artist_names_keep_the_prefix_matches_once_and_at_most_eight() {
        let rows: Vec<String> = ["Bj\u{f6}rk", "BJ\u{d6}RK", "Bjork", "Bjork", "Bjorn", "Bjy"]
            .into_iter()
            .chain(["B1", "B2", "B3", "B4", "B5", "B6"])
            .map(|name| format!(r#"{{"name":"{name}","sort_name":"x"}}"#))
            .collect();
        let body = format!(r#"{{"data":[{}]}}"#, rows.join(","));
        let server = TestServer::start(vec![("/v1/artist-names", 200, body.into_bytes())]);
        let index = MusicIndex::new(Web::new(), &server.url(""));
        assert_eq!(
            index.artist_names("bj").unwrap(),
            vec!["Bj\u{f6}rk", "BJ\u{d6}RK", "Bjork", "Bjorn", "Bjy"]
        );
        assert_eq!(
            index.artist_names("bjo").unwrap(),
            vec!["Bj\u{f6}rk", "BJ\u{d6}RK", "Bjork", "Bjorn"]
        );
        let many: Vec<String> = (0..12)
            .map(|n| format!(r#"{{"name":"Ab{n}","sort_name":"x"}}"#))
            .collect();
        server.set(
            "/v1/artist-names",
            200,
            format!(r#"{{"data":[{}]}}"#, many.join(",")).into_bytes(),
        );
        assert_eq!(index.artist_names("AB").unwrap().len(), 8);
    }

    #[test]
    fn hosts_keep_the_prefix_matches_and_a_node_without_the_list_gives_no_rows() {
        let names = field_list("host:Wav", 8, None, Language::En).names.unwrap();
        assert_eq!((names.field, names.prefix.as_str()), ("host:", "Wav"));
        let body = br#"{"data":[{"host":"wavlake.com","feed_count":3},{"host":"www.example.com","feed_count":1}]}"#;
        let server = TestServer::start(vec![("/v1/hosts", 200, body.to_vec())]);
        let index = MusicIndex::new(Web::new(), &server.url(""));
        assert_eq!(index.hosts("Wav").unwrap(), vec!["wavlake.com"]);
        assert_eq!(index.hosts("wavlake.org").unwrap(), Vec::<String>::new());
        server.set("/v1/hosts", 404, br#"{"error":"not found"}"#.to_vec());
        assert_eq!(index.hosts("wav").unwrap(), Vec::<String>::new());
        server.set("/v1/hosts", 500, Vec::new());
        assert!(index.hosts("wav").is_err());
    }

    #[test]
    fn credit_links_decode_each_answer_form() {
        let guid = "917393e3-1b1e-5cef-ace4-edaa54e1f810";
        let body = br#"{"data":{"feed_guid":"x","credit_links":[
            {"work_feed_guid":"w","entity_feed_guid":"p","item_guid":null,
             "half_a":{"target_feed_guid":"p","target_feed_url":"https://a.example/p.xml","name":"Ann"},
             "half_b":null,"target_medium":"person","link_state":"claim"},
            {"work_feed_guid":"w","entity_feed_guid":"p","half_a":null,
             "half_b":{"remote_feed_guid":"w","remote_item_guid":null},"target_medium":"music"}
        ]}}"#;
        let server = TestServer::start(vec![(
            "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f810?include=credit_links",
            200,
            body.to_vec(),
        )]);
        let index = MusicIndex::new(Web::new(), &server.url(""));
        let links = index.credit_links(guid).unwrap();
        assert_eq!(links.len(), 2);
        let credit = links[0].half_a.as_ref().unwrap();
        assert_eq!(credit.target_feed_guid.as_deref(), Some("p"));
        assert_eq!(
            credit.target_feed_url.as_deref(),
            Some("https://a.example/p.xml")
        );
        assert!(links[0].half_b.is_none());
        assert_eq!(links[0].target_medium.as_deref(), Some("person"));
        assert!(links[1].half_a.is_none());
        assert!(links[1].half_b.is_some());

        // A feed that Music Index does not hold has no link, and an older
        // answer with no list is not an error.
        assert!(
            index
                .credit_links("00000000-0000-0000-0000-000000000000")
                .unwrap()
                .is_empty()
        );
        server.set(
            "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f810?include=credit_links",
            200,
            br#"{"data":{"feed_guid":"x"}}"#.to_vec(),
        );
        assert!(index.credit_links(guid).unwrap().is_empty());
        server.set(
            "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f810?include=credit_links",
            500,
            Vec::new(),
        );
        assert!(index.credit_links(guid).is_err());
    }

    #[test]
    fn a_person_search_sends_the_type_and_one_field() {
        let body = br#"{"data":[{"entity_type":"person","entity_id":"p","title":"Ann","feed_url":"https://a.example/p.xml","npubs":["npub1ann"],"websites":["https://a.example/"]}]}"#;
        let server = TestServer::start(vec![(
            "/v1/search?type=person&npub=npub1ann",
            200,
            body.to_vec(),
        )]);
        let index = MusicIndex::new(Web::new(), &server.url(""));
        let hits = index.search_persons("npub", "npub1ann").unwrap();
        assert_eq!(
            hits,
            vec![PersonHit {
                feed_guid: "p".to_owned(),
                title: Some("Ann".to_owned()),
                feed_url: Some("https://a.example/p.xml".to_owned()),
                npubs: vec!["npub1ann".to_owned()],
                websites: vec!["https://a.example/".to_owned()],
            }]
        );
        assert!(index.search_persons("npub", "npub1other").is_err());

        server.set(
            "/v1/search?type=person&website=https%3A%2F%2Fa.example%2F",
            200,
            body.to_vec(),
        );
        let hits = index
            .search_persons("website", "https://a.example/")
            .unwrap();
        assert_eq!(hits.len(), 1);
    }

    #[test]
    fn an_empty_prefix_sends_no_name_request() {
        let index = MusicIndex::new(Web::new(), "http://127.0.0.1:9");
        for prefix in ["", " "] {
            assert_eq!(index.hosts(prefix).unwrap(), Vec::<String>::new());
        }
        assert_eq!(index.artist_names("").unwrap(), Vec::<String>::new());
    }
}
