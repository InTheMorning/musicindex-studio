//! The review of a draft: field changes, marked lines and their cover
//! (ADR 0114).
//!
//! [`review`] compares the live file with the draft in two ways. It
//! compares the typed models of the two files, and it gives a list of
//! field changes in groups. It also compares the two files line by line,
//! and it marks the changed part of each changed line. The cover of the
//! lines tells which changed lines a field change explains. A guard count
//! gives the changes that no field change explains.
//!
//! The module describes a draft. It changes no draft and no write.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::RangeInclusive;

use musicindex_language::Language;
use serde::Serialize;
use serde_json::{Map, Value};
use similar::{
    Algorithm, ChangeTag, DiffTag, InlineChangeMode, InlineChangeOptions, TextDiff,
    capture_diff_slices,
};

use crate::feed::Feed;
use crate::text;
use crate::xml::{Document, Element, ElementSpan, Ns};

/// The kind of a [`FieldGroup`] (ADR 0114 item 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupKind {
    /// One channel field that is not a list, such as `title` or `owner`.
    /// The name is the key of the field.
    Field,
    /// The channel credits of one name.
    Credits,
    /// One item. The group has its position and its title.
    Track,
    /// One podcast episode. The group has its position and its title.
    Episode,
    /// One live item. The group has its position and its title.
    Live,
    /// Each other channel list, such as `values` or `fundings`. The name is
    /// the key of the list.
    List,
}

/// What happened to a value (ADR 0114 item 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeOp {
    /// The draft has an entry or an object that the live file does not
    /// have.
    Added,
    /// The live file has an entry or an object that the draft does not
    /// have.
    Removed,
    /// A value is different. A missing value shows as `None`.
    Changed,
}

/// The element that explains a changed line, as a path from the root and
/// the part of the element that the change touches.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Place {
    path: Vec<usize>,
    /// True for the whole element. False for its start tag only.
    whole: bool,
}

/// One difference between the model of the live file and the model of the
/// draft.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FieldChange {
    /// What happened.
    pub op: ChangeOp,
    /// The path of the value in the group, with the keys of the model, such
    /// as `npub` or `enclosure.url`. A scalar field that is a group has an
    /// empty path. An entry that the group lists has an empty path. An
    /// entry of a list in the group has the path of that list.
    pub path: String,
    /// The entry of the change: the role of a credit or the name of a
    /// recipient.
    pub entry: Option<String>,
    /// The group of the role in `entry`, or empty text for a role with no
    /// group. `None` when `entry` is not the role of a credit. The UI gets
    /// the shown name of the role with it (ADR 0378 item 17).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_group: Option<String>,
    /// The group before the change, when a changed credit has a different
    /// `credit_group`. It selects the shown name of the old role.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_credit_group: Option<String>,
    /// The position of the entry in its list (ADR 0246 item 4).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_index: Option<usize>,
    /// The name of the credit, for a change of an entry of a `persons`
    /// list. It is the name in the draft, or in the live file when the
    /// draft has no name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The value in the live file.
    pub old: Option<Value>,
    /// The value in the draft.
    pub new: Option<Value>,
    #[serde(skip)]
    old_at: Option<Place>,
    #[serde(skip)]
    new_at: Option<Place>,
    /// The linked feed identity for review labels (ADR 0246 item 5).
    #[serde(skip)]
    pub(crate) remote_item_guid: Option<String>,
    /// The linked feed address for review labels (ADR 0246 item 5).
    #[serde(skip)]
    pub(crate) remote_item_url: Option<String>,
    /// True when the link has its own title (ADR 0246 item 5).
    #[serde(skip)]
    pub(crate) remote_item_has_title: bool,
    /// The path of the value in the draft model, with the index of each
    /// list entry (ADR 0280 item 14). It is the path of a list for a removed
    /// entry.
    #[serde(skip)]
    draft_at: String,
    /// True for an entry that a list gained or lost (ADR 0280 item 13).
    #[serde(skip)]
    list_entry: bool,
}

/// The changes of one element, such as a title, a credit name or a track.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FieldGroup {
    /// The kind of the group.
    pub kind: GroupKind,
    /// The name, as the kind says.
    pub name: Option<String>,
    /// The position of a track or a live item, from 1.
    pub position: Option<usize>,
    /// The changes of the group.
    pub changes: Vec<FieldChange>,
    /// The two values of the switch "Hide from apps", old and new, on its row.
    /// [`word_hidden_row`] makes the words of the row from them.
    #[serde(skip)]
    hidden: Option<[bool; 2]>,
}

/// The kind of a [`DiffLine`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LineKind {
    /// The line is in the two files.
    Same,
    /// The line is only in the live file.
    Removed,
    /// The line is only in the draft.
    Added,
}

/// A piece of a line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinePart {
    /// The text, with no line end.
    pub text: String,
    /// True when this part is the changed part of the line.
    pub changed: bool,
}

/// One line of the two files (ADR 0114 items 6 and 10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiffLine {
    /// The kind of the line.
    pub kind: LineKind,
    /// The line number in the live file, from 1.
    pub old: Option<usize>,
    /// The line number in the draft, from 1.
    pub new: Option<usize>,
    /// The parts of the line, in sequence.
    pub parts: Vec<LinePart>,
    /// For a removed line in a pair: the index in the list of the added
    /// line that replaces it.
    pub pair: Option<usize>,
    /// True when a field change explains the line.
    pub covered: bool,
}

/// The review of one draft.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    /// The field changes, in groups.
    pub fields: Vec<FieldGroup>,
    /// Each line of the two files.
    pub lines: Vec<DiffLine>,
    /// The number of changes that no field change explains.
    pub uncovered: usize,
    /// The old generator when Studio replaces a generator from another tool (ADR 0291 item 17).
    pub replaced_generator: Option<String>,
}

/// Review a draft: compare the live file `base` with the draft `draft`.
///
/// An empty `base` is a feed with no live file. When a file does not parse
/// or its model does not read, the review has no field changes and each
/// changed line is uncovered.
#[must_use]
pub fn review(base: &[u8], draft: &[u8]) -> Review {
    let base_text = String::from_utf8_lossy(base);
    let draft_text = String::from_utf8_lossy(draft);
    let old = Model::load(base, &base_text);
    let new = Model::load(draft, &draft_text);
    let (mut fields, coverage_fields) = match (&old, &new) {
        (Some(old), Some(new)) => diff_models(old, new),
        _ => (Vec::new(), Vec::new()),
    };
    let replaced_generator = match (&old, &new) {
        (Some(old), Some(new)) => {
            let old_generator = old.json.get("generator").and_then(Value::as_str);
            let new_generator = new.json.get("generator").and_then(Value::as_str);
            let names_studio =
                crate::outside::writer(base).is_some_and(|writer| writer.studio_version.is_some());
            (old_generator != new_generator && !names_studio)
                .then(|| old_generator.map(str::to_owned))
                .flatten()
        }
        _ => None,
    };
    let mut lines = diff_lines(&base_text, &draft_text);
    cover(
        &mut lines,
        &coverage_fields,
        (&base_text, old.as_ref()),
        (&draft_text, new.as_ref()),
    );
    let uncovered = count_uncovered(&lines);
    fields.shrink_to_fit();
    Review {
        fields,
        lines,
        uncovered,
        replaced_generator,
    }
}

// ---------------------------------------------------------------------
// The table of the model keys (ADR 0114 item 5)
// ---------------------------------------------------------------------

/// The fields of one modeled object.
type Table = &'static [Field];

/// A key of the serialized model and the element that holds its value.
struct Field {
    key: &'static str,
    via: Via,
}

/// Where `Feed::read` reads a key from.
enum Via {
    /// The model computes the value from other keys. No element holds it.
    Computed,
    /// An attribute of the element of the object.
    Attr,
    /// The text of the element of the object.
    SelfText,
    /// A child element, with its text or its `href` attribute.
    Child(Ns, &'static str),
    /// A child element that is an object.
    Object(Ns, &'static str, Table),
    /// An object that is in the same element as its parent object.
    Within(Table),
    /// The child elements of one name.
    List(Ns, &'static str, Table),
}

const fn attr(key: &'static str) -> Field {
    Field {
        key,
        via: Via::Attr,
    }
}

const fn text(key: &'static str) -> Field {
    Field {
        key,
        via: Via::SelfText,
    }
}

const fn child(key: &'static str, ns: Ns, local: &'static str) -> Field {
    Field {
        key,
        via: Via::Child(ns, local),
    }
}

const fn object(key: &'static str, ns: Ns, local: &'static str, table: Table) -> Field {
    Field {
        key,
        via: Via::Object(ns, local, table),
    }
}

const fn list(key: &'static str, ns: Ns, local: &'static str, table: Table) -> Field {
    Field {
        key,
        via: Via::List(ns, local, table),
    }
}

const fn computed(key: &'static str) -> Field {
    Field {
        key,
        via: Via::Computed,
    }
}

const REMOTE_ITEM: Table = &[
    attr("feed_guid"),
    attr("feed_url"),
    attr("item_guid"),
    attr("medium"),
    attr("title"),
    attr("rel"),
    attr("role"),
    attr("group"),
];

const RECIPIENT: Table = &[
    attr("name"),
    attr("recipient_type"),
    attr("address"),
    attr("split"),
    attr("custom_key"),
    attr("custom_value"),
    attr("fee"),
];

const ENCLOSURE: Table = &[attr("url"), attr("length"), attr("media_type")];

const LOCKED: Table = &[text("value"), attr("owner")];

const SEASON: Table = &[text("value"), attr("name")];

const PERSON: Table = &[
    text("name"),
    attr("role"),
    attr("group"),
    attr("img"),
    attr("href"),
    attr("npub"),
    attr("feed_guid"),
    attr("feed_url"),
];

const FUNDING: Table = &[text("label"), attr("url")];

const SOURCE: Table = &[attr("uri"), attr("content_type")];

const TRANSCRIPT: Table = &[
    attr("url"),
    attr("media_type"),
    attr("language"),
    attr("rel"),
];

const TXT: Table = &[text("value"), attr("purpose")];

const BLOCK: Table = &[text("value"), attr("id")];

const LICENSE: Table = &[text("identifier"), attr("url")];

const IMAGE: Table = &[
    attr("href"),
    attr("alt"),
    attr("aspect_ratio"),
    attr("width"),
    attr("height"),
    attr("media_type"),
    attr("purpose"),
];

const ATOM_LINK: Table = &[attr("href"), attr("rel"), attr("media_type")];

const CONTENT_LINK: Table = &[text("label"), attr("href")];

const LIVE_VALUE: Table = &[attr("uri"), attr("protocol")];

const RSS_IMAGE: Table = &[
    child("url", Ns::None, "url"),
    child("title", Ns::None, "title"),
    child("link", Ns::None, "link"),
    child("description", Ns::None, "description"),
];

const CATEGORY: Table = &[
    attr("text"),
    object("subcategory", Ns::Itunes, "category", &[attr("text")]),
];

const OWNER: Table = &[
    child("name", Ns::Itunes, "name"),
    child("email", Ns::Itunes, "email"),
];

const REMOTE_ITEMS_ONLY: Table = &[list("remote_items", Ns::Podcast, "remoteItem", REMOTE_ITEM)];

const TIME_SPLIT: Table = &[
    attr("start_time"),
    attr("duration"),
    attr("remote_start_time"),
    attr("remote_percentage"),
    list("remote_items", Ns::Podcast, "remoteItem", REMOTE_ITEM),
    list("recipients", Ns::Podcast, "valueRecipient", RECIPIENT),
];

const VALUE_BLOCK: Table = &[
    attr("value_type"),
    attr("method"),
    attr("suggested"),
    list("recipients", Ns::Podcast, "valueRecipient", RECIPIENT),
    list("time_splits", Ns::Podcast, "valueTimeSplit", TIME_SPLIT),
];

const ALTERNATE_ENCLOSURE: Table = &[
    attr("media_type"),
    attr("length"),
    attr("bitrate"),
    attr("title"),
    attr("rel"),
    attr("default"),
    list("sources", Ns::Podcast, "source", SOURCE),
];

const ITEM: Table = &[
    child("title", Ns::None, "title"),
    child("description", Ns::None, "description"),
    child("guid", Ns::None, "guid"),
    object("enclosure", Ns::None, "enclosure", ENCLOSURE),
    list(
        "alternate_enclosures",
        Ns::Podcast,
        "alternateEnclosure",
        ALTERNATE_ENCLOSURE,
    ),
    child("pub_date", Ns::None, "pubDate"),
    computed("pub_date_time"),
    child("duration", Ns::Itunes, "duration"),
    computed("duration_seconds"),
    child("explicit", Ns::Itunes, "explicit"),
    object("season", Ns::Podcast, "season", SEASON),
    child("episode", Ns::Podcast, "episode"),
    child("itunes_episode", Ns::Itunes, "episode"),
    child("itunes_season", Ns::Itunes, "season"),
    child("itunes_episode_type", Ns::Itunes, "episodeType"),
    child("image", Ns::Itunes, "image"),
    list("images", Ns::Podcast, "image", IMAGE),
    list("persons", Ns::Podcast, "person", PERSON),
    list("fundings", Ns::Podcast, "funding", FUNDING),
    list("transcripts", Ns::Podcast, "transcript", TRANSCRIPT),
    list("txts", Ns::Podcast, "txt", TXT),
    object("license", Ns::Podcast, "license", LICENSE),
    list("values", Ns::Podcast, "value", VALUE_BLOCK),
];

const LIVE_ITEM: Table = &[
    attr("status"),
    attr("start"),
    attr("end"),
    Field {
        key: "item",
        via: Via::Within(ITEM),
    },
    list("live_values", Ns::Podcast, "liveValue", LIVE_VALUE),
    list("content_links", Ns::Podcast, "contentLink", CONTENT_LINK),
];

/// The channel of a feed. This table has the keys of `Feed`.
const FEED: Table = &[
    child("title", Ns::None, "title"),
    child("description", Ns::None, "description"),
    child("link", Ns::None, "link"),
    child("language", Ns::None, "language"),
    child("managing_editor", Ns::None, "managingEditor"),
    child("web_master", Ns::None, "webMaster"),
    child("pub_date", Ns::None, "pubDate"),
    child("last_build_date", Ns::None, "lastBuildDate"),
    child("generator", Ns::None, "generator"),
    object("rss_image", Ns::None, "image", RSS_IMAGE),
    child("podcast_guid", Ns::Podcast, "guid"),
    child("medium", Ns::Podcast, "medium"),
    object("locked", Ns::Podcast, "locked", LOCKED),
    child("author", Ns::Itunes, "author"),
    child("explicit", Ns::Itunes, "explicit"),
    list("categories", Ns::Itunes, "category", CATEGORY),
    child("itunes_type", Ns::Itunes, "type"),
    object("owner", Ns::Itunes, "owner", OWNER),
    child("keywords", Ns::Itunes, "keywords"),
    child("image", Ns::Itunes, "image"),
    child("new_feed_url", Ns::Itunes, "new-feed-url"),
    child("itunes_block", Ns::Itunes, "block"),
    list("blocks", Ns::Podcast, "block", BLOCK),
    list("atom_links", Ns::Atom, "link", ATOM_LINK),
    list("images", Ns::Podcast, "image", IMAGE),
    list("persons", Ns::Podcast, "person", PERSON),
    list("fundings", Ns::Podcast, "funding", FUNDING),
    list("txts", Ns::Podcast, "txt", TXT),
    object("license", Ns::Podcast, "license", LICENSE),
    object("publisher", Ns::Podcast, "publisher", REMOTE_ITEMS_ONLY),
    object("podroll", Ns::Podcast, "podroll", REMOTE_ITEMS_ONLY),
    list("remote_items", Ns::Podcast, "remoteItem", REMOTE_ITEM),
    list("values", Ns::Podcast, "value", VALUE_BLOCK),
    list("items", Ns::None, "item", ITEM),
    list("live_items", Ns::Podcast, "liveItem", LIVE_ITEM),
    computed("op3"),
];

// ---------------------------------------------------------------------
// The models and the element cursors
// ---------------------------------------------------------------------

/// A file with its model as a JSON value.
struct Model {
    /// The model with no `key` of an entry. A key is the position of an
    /// entry in its own file.
    json: Value,
    /// The document, or `None` for a feed with no live file.
    doc: Option<Document>,
}

impl Model {
    fn load(bytes: &[u8], text: &str) -> Option<Self> {
        if bytes.is_empty() {
            return Some(Self {
                json: model_json(&Feed::default())?,
                doc: None,
            });
        }
        let doc = Document::parse(text).ok()?;
        let feed = Feed::read(&doc).ok()?;
        Some(Self {
            json: model_json(&feed)?,
            doc: Some(doc),
        })
    }
}

fn model_json(feed: &Feed) -> Option<Value> {
    let mut json = serde_json::to_value(feed).ok()?;
    strip_keys(&mut json);
    Some(json)
}

/// Remove the `key` of each entry, and the count of nested time splits. No
/// field of the model has the name `key`. Studio calculates the count, so it
/// is not a change of the user, and an old page does not send it.
pub(crate) fn strip_keys(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.remove("key");
            map.remove("nested_time_splits");
            map.values_mut().for_each(strip_keys);
        }
        Value::Array(items) => items.iter_mut().for_each(strip_keys),
        _ => {}
    }
}

/// An element of a document, with its path from the root.
#[derive(Clone)]
struct Cur<'d> {
    element: &'d Element,
    path: Vec<usize>,
}

impl<'d> Cur<'d> {
    /// The child elements with this name, in sequence.
    fn children(&self, ns: Ns, local: &str) -> Vec<Cur<'d>> {
        let element: &'d Element = self.element;
        element
            .elements()
            .enumerate()
            .filter(|(_, child)| child.is(ns, local))
            .map(|(index, child)| {
                let mut path = self.path.clone();
                path.push(index);
                Cur {
                    element: child,
                    path,
                }
            })
            .collect()
    }

    fn child(&self, ns: Ns, local: &str) -> Option<Cur<'d>> {
        self.children(ns, local).into_iter().next()
    }

    fn place(&self, whole: bool) -> Place {
        Place {
            path: self.path.clone(),
            whole,
        }
    }
}

/// The `channel` of a feed document.
fn channel_cursor(doc: &Document) -> Option<Cur<'_>> {
    let root = Cur {
        element: doc.root(),
        path: Vec::new(),
    };
    if !root.element.is(Ns::None, "rss") {
        return None;
    }
    root.child(Ns::None, "channel")
}

/// One modeled object and the element that it comes from.
#[derive(Clone)]
struct Obj<'a, 'd> {
    map: &'a Map<String, Value>,
    cur: Option<Cur<'d>>,
}

impl<'d> Obj<'_, 'd> {
    fn child(&self, ns: Ns, local: &str) -> Option<Cur<'d>> {
        self.cur.as_ref().and_then(|cur| cur.child(ns, local))
    }

    fn whole(&self) -> Value {
        Value::Object(self.map.clone())
    }
}

// ---------------------------------------------------------------------
// The field changes
// ---------------------------------------------------------------------

fn diff_models(old: &Model, new: &Model) -> (Vec<FieldGroup>, Vec<FieldGroup>) {
    let (Some(old_map), Some(new_map)) = (old.json.as_object(), new.json.as_object()) else {
        return (Vec::new(), Vec::new());
    };
    let old_obj = Obj {
        map: old_map,
        cur: old.doc.as_ref().and_then(channel_cursor),
    };
    let new_obj = Obj {
        map: new_map,
        cur: new.doc.as_ref().and_then(channel_cursor),
    };
    let medium = string_at(new_map, "medium").or_else(|| string_at(old_map, "medium"));
    let item_kind = if crate::medium_problem::is_podcast(medium.as_deref()) {
        GroupKind::Episode
    } else {
        GroupKind::Track
    };
    let mut groups = Vec::new();
    for field in FEED {
        match field.key {
            "persons" => credit_groups(field, &old_obj, &new_obj, &mut groups),
            "items" => item_groups(field, item_kind, &old_obj, &new_obj, &mut groups),
            "live_items" => item_groups(field, GroupKind::Live, &old_obj, &new_obj, &mut groups),
            key => {
                let mut changes = Vec::new();
                walk_field(
                    field,
                    Some(&old_obj),
                    Some(&new_obj),
                    "",
                    key,
                    Who::default(),
                    &mut changes,
                );
                let kind = if matches!(field.via, Via::List(..)) {
                    GroupKind::List
                } else {
                    GroupKind::Field
                };
                push_group(&mut groups, kind, Some(key.to_owned()), None, changes);
            }
        }
    }
    let coverage_groups = groups.clone();
    if let (Some(old_feed), Some(new_feed)) = (
        old.doc.as_ref().and_then(|doc| Feed::read(doc).ok()),
        new.doc.as_ref().and_then(|doc| Feed::read(doc).ok()),
    ) {
        simplify_hidden_changes(&mut groups, (old, &old_feed), (new, &new_feed));
    }
    (groups, coverage_groups)
}

/// The places of a draft model that differ from its source (ADR 0280 item
/// 14). A place is a path in the form of `Feed::bad_addresses`, with the index
/// of each list entry in the draft model, such as `items/3/persons/1/npub`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct ChangedPlaces {
    /// Each changed value, as a leaf path. An optional object that only one
    /// side has gives a path for each of its fields. A removed lock gives
    /// one path for the element and its owner (ADR 0341 item 9).
    pub fields: Vec<String>,
    /// Each entry that the source has not, such as `persons/2` (ADR 0280
    /// item 13).
    pub new_entries: Vec<String>,
    /// Each list that lost an entry, also when it is empty now (ADR 0280
    /// item 13).
    pub removed_from: Vec<String>,
    /// Each control that writes more than one value: `op3`, `itunes_block`
    /// for "Hide from apps", and one block for each platform rule. The page
    /// counts each control one time, and it has no Undo of one field (ADR
    /// 0375 item 38).
    pub computed: Vec<String>,
}

/// The changes of the walk of Review between a source and a draft, for the
/// places of a draft (ADR 0280 item 14, ADR 0301 item 3). The changes of
/// `generator` and `lastBuildDate` are not in the list, because the user
/// cannot edit these (ADR 0127 item 1, ADR 0265 item 1).
fn place_changes(base: &Feed, draft: &Feed) -> Option<Vec<FieldChange>> {
    let (old, new) = (model_json(base)?, model_json(draft)?);
    let old_obj = Obj {
        map: old.as_object()?,
        cur: None,
    };
    let new_obj = Obj {
        map: new.as_object()?,
        cur: None,
    };
    let mut changes = Vec::new();
    for field in FEED
        .iter()
        .filter(|field| !matches!(field.key, "generator" | "last_build_date"))
    {
        walk_field(
            field,
            Some(&old_obj),
            Some(&new_obj),
            "",
            "",
            Who::default(),
            &mut changes,
        );
    }
    Some(changes)
}

/// Find the places where the model of a draft differs from the model of its
/// source (ADR 0280 items 12 to 14). The walk is the walk of Review, so the
/// entries of a list match as Review matches them, and an entry that moves
/// is not a changed field. A change of `generator` or `lastBuildDate` is not a
/// place, because the user cannot edit these (ADR 0127 item 1, ADR 0265 item 1).
#[must_use]
pub fn changed_places(base: &Feed, draft: &Feed) -> ChangedPlaces {
    let mut places = ChangedPlaces::default();
    if base.op3 != draft.op3 {
        places.computed.push("op3".to_owned());
    }
    places.computed.extend(listing_places(base, draft));
    for change in place_changes(base, draft).unwrap_or_default() {
        if matches!(
            change.draft_at.split('/').next(),
            Some("itunes_block" | "blocks")
        ) {
            continue;
        }
        match (change.op, change.list_entry) {
            (ChangeOp::Changed, _) => places.fields.push(change.draft_at),
            (ChangeOp::Added, true) => places.new_entries.push(change.draft_at),
            (ChangeOp::Removed, true) => places.removed_from.push(change.draft_at),
            (ChangeOp::Removed, false) if change.draft_at == "locked" => {
                places.fields.push(change.draft_at);
            }
            (ChangeOp::Added | ChangeOp::Removed, false) => {
                let object = change.new.or(change.old);
                let keys = object.as_ref().and_then(Value::as_object);
                places.fields.extend(
                    keys.into_iter()
                        .flatten()
                        .filter(|(_, value)| !value.is_null())
                        .map(|(key, _)| join_at(&change.draft_at, key)),
                );
            }
        }
    }
    for list in [
        &mut places.fields,
        &mut places.new_entries,
        &mut places.removed_from,
    ] {
        list.sort();
        list.dedup();
    }
    places
}

/// One place for each changed listing control: "Hide from apps", which writes
/// `itunes:block` and each `podcast:block` with no `id`, and the rule of each
/// platform. A platform control writes each block of its `id`, so its place is
/// the first of them. A platform that the draft lost gives `blocks/-/ID`.
fn listing_places(base: &Feed, draft: &Feed) -> Vec<String> {
    let values = |feed: &Feed, id: Option<&str>| -> Vec<String> {
        feed.blocks
            .iter()
            .filter(|block| block.value.id.as_deref() == id)
            .map(|block| block.value.value.clone())
            .collect()
    };
    let mut places = Vec::new();
    if base.itunes_block != draft.itunes_block || values(base, None) != values(draft, None) {
        places.push("itunes_block".to_owned());
    }
    let platforms: BTreeSet<&str> = base
        .blocks
        .iter()
        .chain(&draft.blocks)
        .filter_map(|block| block.value.id.as_deref())
        .collect();
    for id in platforms {
        if values(base, Some(id)) == values(draft, Some(id)) {
            continue;
        }
        let at = draft
            .blocks
            .iter()
            .position(|block| block.value.id.as_deref() == Some(id));
        places.push(at.map_or_else(|| format!("blocks/-/{id}"), |at| format!("blocks/{at}")));
    }
    places
}

/// Put one changed place of a draft back to the value in its source (ADR 0301 item 3).
///
/// The place must be a field path returned by [`changed_places`].
#[must_use]
pub fn put_back_place(source: &Feed, draft: &Feed, place: &str) -> Option<Feed> {
    let (path, replacement) = put_back_value(source, draft, place)?;
    let mut path: Vec<_> = path.split('/').collect();
    if path.iter().any(|part| part.is_empty()) {
        return None;
    }
    let mut draft_value = serde_json::to_value(draft).ok()?;
    if crate::medium_problem::is_podcast(draft.medium.as_deref()) {
        match path.as_slice() {
            ["items", index, "episode" | "itunes_episode"] => {
                for key in ["episode", "itunes_episode"] {
                    if let Some((_, value)) =
                        put_back_value(source, draft, &format!("items/{index}/{key}"))
                    {
                        set_json_at(&mut draft_value, &["items", index, key], value)?;
                    }
                }
                return serde_json::from_value(draft_value).ok();
            }
            ["items", index, "itunes_season"] | ["items", index, "season", "value"] => {
                let (itunes_path, number_path) = (
                    format!("items/{index}/itunes_season"),
                    format!("items/{index}/season/value"),
                );
                let number_at = |value: serde_json::Value| value.as_str().map(str::to_owned);
                let item = draft.items.get(index.parse::<usize>().ok()?)?;
                let itunes = put_back_value(source, draft, &itunes_path);
                let restored_itunes = itunes.as_ref().map_or_else(
                    || item.itunes_season.clone(),
                    |(_, value)| value.clone().and_then(number_at),
                );
                if let Some((_, value)) = itunes {
                    set_json_at(&mut draft_value, &["items", index, "itunes_season"], value)?;
                }
                if let Some((_, value)) = put_back_value(source, draft, &number_path) {
                    let number = value.and_then(number_at);
                    let name = item.season.as_ref().and_then(|season| season.name.clone());
                    let season =
                        (number.is_some() || name.is_some()).then(|| crate::feed::Season {
                            value: number.or(restored_itunes).unwrap_or_default(),
                            name,
                        });
                    set_json_at(
                        &mut draft_value,
                        &["items", index, "season"],
                        Some(serde_json::to_value(season).ok()?),
                    )?;
                }
                return serde_json::from_value(draft_value).ok();
            }
            _ => {}
        }
    }
    let source_text = replacement.as_ref().and_then(Value::as_str);
    let computed = match path.as_slice() {
        ["items", _, "pub_date"] | ["live_items", _, "item", "pub_date"] => Some((
            "pub_date_time",
            source_text
                .and_then(crate::datetime::parse_rfc2822)
                .map(crate::datetime::format_rfc3339)
                .map(Value::from),
        )),
        ["items", _, "duration"] | ["live_items", _, "item", "duration"] => Some((
            "duration_seconds",
            source_text
                .and_then(crate::duration::parse_duration)
                .map(Value::from),
        )),
        _ => None,
    };
    set_json_at(&mut draft_value, &path, replacement)?;
    if let ["categories", index, "text"] = path.as_slice() {
        for suffix in ["subcategory", "subcategory/text"] {
            if let Some((at, value)) =
                put_back_value(source, draft, &format!("categories/{index}/{suffix}"))
            {
                set_json_at(&mut draft_value, &at.split('/').collect::<Vec<_>>(), value)?;
                break;
            }
        }
    }
    if let Some((key, value)) = computed {
        *path.last_mut()? = key;
        set_json_at(&mut draft_value, &path, value)?;
    }
    serde_json::from_value(draft_value).ok()
}

fn put_back_value(source: &Feed, draft: &Feed, place: &str) -> Option<(String, Option<Value>)> {
    let changes = place_changes(source, draft)?;
    changes.into_iter().find_map(|change| {
        if change.draft_at == place
            && (change.op == ChangeOp::Changed
                || change.op == ChangeOp::Removed && place == "locked")
        {
            return Some((place.to_owned(), change.old));
        }
        if matches!(change.op, ChangeOp::Added | ChangeOp::Removed) && !change.list_entry {
            if let ["categories", index, "subcategory"] =
                change.draft_at.split('/').collect::<Vec<_>>().as_slice()
                && (place == change.draft_at
                    || place == format!("categories/{index}/subcategory/text"))
            {
                return Some((change.draft_at, change.old));
            }
            let key = place.strip_prefix(&format!("{}/", change.draft_at))?;
            let old = change.old.as_ref().and_then(Value::as_object);
            let new = change.new.as_ref().and_then(Value::as_object);
            if old.is_some_and(|object| object.contains_key(key))
                || new.is_some_and(|object| object.contains_key(key))
            {
                return Some((
                    join_at(&change.draft_at, key),
                    old.and_then(|object| object.get(key))
                        .filter(|value| !value.is_null())
                        .cloned(),
                ));
            }
        }
        None
    })
}

fn set_json_at(value: &mut Value, path: &[&str], replacement: Option<Value>) -> Option<()> {
    let (key, rest) = path.split_first()?;
    if rest.is_empty() {
        return match value {
            Value::Object(object) => {
                if let Some(replacement) = replacement {
                    object.insert((*key).to_owned(), replacement);
                } else {
                    object.remove(*key);
                }
                Some(())
            }
            Value::Array(items) => {
                let slot = items.get_mut(key.parse::<usize>().ok()?)?;
                *slot = replacement.unwrap_or(Value::Null);
                Some(())
            }
            _ => None,
        };
    }
    let child = match value {
        Value::Object(object) => object.get_mut(*key),
        Value::Array(items) => items.get_mut(key.parse::<usize>().ok()?),
        _ => None,
    }?;
    set_json_at(child, rest, replacement)
}

/// The element at a place of a document.
fn element_at<'d>(doc: &'d Document, place: &Place) -> Option<&'d Element> {
    place
        .path
        .iter()
        .try_fold(doc.root(), |element, &index| element.elements().nth(index))
}

/// Is this a change of a `podcast:block` with no `id`? The switch "Hide
/// from apps" owns only those blocks. A change with no element is not one.
fn is_switch_block(change: &FieldChange, old: &Model, new: &Model) -> bool {
    let element = |model: &Model, place: Option<&Place>| {
        let doc = model.doc.as_ref()?;
        element_at(doc, place?).map(|element| element.attribute("id").is_none())
    };
    element(new, change.new_at.as_ref())
        .or_else(|| element(old, change.old_at.as_ref()))
        .unwrap_or(false)
}

/// One row for a change of the switch "Hide from apps", in place of the rows
/// of its tags. A block with an `id` keeps its row.
fn simplify_hidden_changes(
    groups: &mut Vec<FieldGroup>,
    (old_model, old): (&Model, &Feed),
    (new_model, new): (&Model, &Feed),
) {
    if old.hidden() == new.hidden() {
        return;
    }

    let mut hidden_changes = Vec::new();
    for group in groups.iter_mut() {
        match group.name.as_deref() {
            Some("itunes_block") => hidden_changes.append(&mut group.changes),
            Some("blocks") => {
                let (kept, removed): (Vec<_>, Vec<_>) = group
                    .changes
                    .drain(..)
                    .partition(|change| !is_switch_block(change, old_model, new_model));
                group.changes = kept;
                hidden_changes.extend(removed);
            }
            _ => {}
        }
    }
    groups.retain(|group| !group.changes.is_empty());
    groups.push(FieldGroup {
        kind: GroupKind::Field,
        name: Some("hidden".to_owned()),
        position: None,
        changes: vec![FieldChange {
            op: ChangeOp::Changed,
            path: String::new(),
            entry: None,
            credit_group: None,
            old_credit_group: None,
            entry_index: None,
            name: None,
            old: Some(yes_or_no(old.hidden(), Language::En)),
            new: Some(yes_or_no(new.hidden(), Language::En)),
            old_at: hidden_changes
                .iter()
                .find_map(|change| change.old_at.clone()),
            new_at: hidden_changes
                .iter()
                .find_map(|change| change.new_at.clone()),
            remote_item_guid: None,
            remote_item_url: None,
            remote_item_has_title: false,
            draft_at: String::new(),
            list_entry: false,
        }],
        hidden: Some([old.hidden(), new.hidden()]),
    });
}

/// Give the words of the row "Hide from apps" in `language` (musicindex ADR
/// 0162). [`review`] gives them in English.
pub fn word_hidden_row(groups: &mut [FieldGroup], language: Language) {
    for group in groups {
        let Some([old, new]) = group.hidden else {
            continue;
        };
        for change in &mut group.changes {
            change.old = Some(yes_or_no(old, language));
            change.new = Some(yes_or_no(new, language));
        }
    }
}

/// The word for a switch that is on or off.
fn yes_or_no(on: bool, language: Language) -> Value {
    Value::from(if on {
        text::text(language, "value-yes", &[])
    } else {
        text::text(language, "value-no", &[])
    })
}

fn push_group(
    groups: &mut Vec<FieldGroup>,
    kind: GroupKind,
    name: Option<String>,
    position: Option<usize>,
    changes: Vec<FieldChange>,
) {
    if changes.is_empty() {
        return;
    }
    if kind == GroupKind::Credits
        && let Some(group) = groups
            .iter_mut()
            .find(|g| g.kind == GroupKind::Credits && g.name == name)
    {
        group.changes.extend(changes);
        return;
    }
    groups.push(FieldGroup {
        kind,
        name,
        position,
        changes,
        hidden: None,
    });
}

/// The entries of the list `key` of `parent`.
fn entries<'a, 'd>(
    parent: Option<&Obj<'a, 'd>>,
    key: &str,
    ns: Ns,
    local: &str,
) -> Vec<Obj<'a, 'd>> {
    let Some(parent) = parent else {
        return Vec::new();
    };
    let Some(values) = parent.map.get(key).and_then(Value::as_array) else {
        return Vec::new();
    };
    let cursors = parent
        .cur
        .as_ref()
        .map(|cur| cur.children(ns, local))
        .unwrap_or_default();
    values
        .iter()
        .enumerate()
        .filter_map(|(index, value)| {
            Some(Obj {
                map: value.as_object()?,
                cur: cursors.get(index).cloned(),
            })
        })
        .collect()
}

fn credit_groups(field: &Field, old: &Obj, new: &Obj, groups: &mut Vec<FieldGroup>) {
    let Via::List(ns, local, sub) = &field.via else {
        return;
    };
    let olds = entries(Some(old), field.key, *ns, local);
    let news = entries(Some(new), field.key, *ns, local);
    for matched in match_entries(&olds, &news) {
        let mut changes = Vec::new();
        match_changes(
            &matched,
            sub,
            &olds,
            &news,
            ("", field.key),
            field.key,
            Who::default(),
            &mut changes,
        );
        let name = match matched {
            Match::Pair(_, j) | Match::Added(j) => string_at(news[j].map, "name"),
            Match::Removed(i) => string_at(olds[i].map, "name"),
        };
        push_group(groups, GroupKind::Credits, name, None, changes);
    }
}

/// The GUID of a track, or of the item of a live item.
fn item_guid(kind: GroupKind, obj: &Obj) -> Option<String> {
    match kind {
        GroupKind::Live => obj
            .map
            .get("item")
            .and_then(Value::as_object)
            .and_then(|item| string_at(item, "guid")),
        _ => string_at(obj.map, "guid"),
    }
}

fn match_episode_entries(olds: &[Obj], news: &[Obj]) -> Vec<Match> {
    let old_maps: Vec<_> = olds.iter().map(|obj| obj.map).collect();
    let new_maps: Vec<_> = news.iter().map(|obj| obj.map).collect();
    let mut used = HashSet::new();
    let mut matches: Vec<_> = crate::feed::episode::match_episodes(&old_maps, &new_maps)
        .into_iter()
        .enumerate()
        .map(|(new, old)| match old {
            Some(old) => {
                used.insert(old);
                Match::Pair(old, new)
            }
            None => Match::Added(new),
        })
        .collect();
    matches.extend(
        (0..olds.len())
            .filter(|i| !used.contains(i))
            .map(Match::Removed),
    );
    matches
}

/// Match the tracks or the live items of two files by GUID. An entry with no
/// GUID matches the entry at the same index when that entry has no GUID.
/// `list_key` is `live_items` for live items.
fn match_by_guid(list_key: &str, olds: &[Obj], news: &[Obj]) -> Vec<Match> {
    let kind = if list_key == "live_items" {
        GroupKind::Live
    } else {
        GroupKind::Track
    };
    let old_guids: Vec<_> = olds.iter().map(|obj| item_guid(kind, obj)).collect();
    let new_guids: Vec<_> = news.iter().map(|obj| item_guid(kind, obj)).collect();
    let mut used = HashSet::new();
    let mut matches = Vec::new();
    for (j, guid) in new_guids.iter().enumerate() {
        let found = match guid {
            Some(guid) => old_guids
                .iter()
                .enumerate()
                .find(|(i, g)| g.as_ref() == Some(guid) && !used.contains(i))
                .map(|(i, _)| i),
            None => {
                (old_guids.get(j).is_some_and(Option::is_none) && !used.contains(&j)).then_some(j)
            }
        };
        match found {
            Some(i) => {
                used.insert(i);
                matches.push(Match::Pair(i, j));
            }
            None => matches.push(Match::Added(j)),
        }
    }
    matches.extend(
        (0..olds.len())
            .filter(|i| !used.contains(i))
            .map(Match::Removed),
    );
    matches
}

fn item_groups(field: &Field, kind: GroupKind, old: &Obj, new: &Obj, groups: &mut Vec<FieldGroup>) {
    let Via::List(ns, local, sub) = &field.via else {
        return;
    };
    let olds = entries(Some(old), field.key, *ns, local);
    let news = entries(Some(new), field.key, *ns, local);
    let title_of = |obj: &Obj| match kind {
        GroupKind::Live => obj
            .map
            .get("item")
            .and_then(Value::as_object)
            .and_then(|item| string_at(item, "title")),
        _ => string_at(obj.map, "title"),
    };
    let matches = if kind == GroupKind::Episode {
        match_episode_entries(&olds, &news)
    } else {
        match_by_guid(field.key, &olds, &news)
    };
    for matched in matches {
        let mut changes = Vec::new();
        match_changes(
            &matched,
            sub,
            &olds,
            &news,
            ("", field.key),
            field.key,
            Who::default(),
            &mut changes,
        );
        let (position, name) = match matched {
            Match::Pair(_, j) | Match::Added(j) => (j + 1, title_of(&news[j])),
            Match::Removed(i) => (i + 1, title_of(&olds[i])),
        };
        push_group(groups, kind, name, Some(position), changes);
    }
}

fn string_at(map: &Map<String, Value>, key: &str) -> Option<String> {
    map.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// How an entry of the live file and an entry of the draft go together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Match {
    /// The old entry at the first index is the new entry at the second.
    Pair(usize, usize),
    /// The old entry has no new entry.
    Removed(usize),
    /// The new entry has no old entry.
    Added(usize),
}

/// Match the entries of a list through a sequence diff of their values. In
/// a replacement with as many old as new entries, the k-th old entry is the
/// k-th new entry (ADR 0114 item 4 of the architecture of task 077a).
fn match_entries(olds: &[Obj], news: &[Obj]) -> Vec<Match> {
    let text = |objs: &[Obj]| -> Vec<String> {
        objs.iter()
            .map(|obj| Value::Object(obj.map.clone()).to_string())
            .collect()
    };
    let (old_text, new_text) = (text(olds), text(news));
    let mut matches = Vec::new();
    for op in capture_diff_slices(Algorithm::Myers, &old_text, &new_text) {
        let (tag, old_range, new_range) = op.as_tag_tuple();
        match tag {
            DiffTag::Equal => {}
            DiffTag::Delete => matches.extend(old_range.map(Match::Removed)),
            DiffTag::Insert => matches.extend(new_range.map(Match::Added)),
            DiffTag::Replace if old_range.len() == new_range.len() => {
                matches.extend(old_range.zip(new_range).map(|(i, j)| Match::Pair(i, j)));
            }
            DiffTag::Replace => {
                matches.extend(old_range.map(Match::Removed));
                matches.extend(new_range.map(Match::Added));
            }
        }
    }
    matches
}

/// Match the recipients of a block by address, custom key and custom value,
/// because a save sorts them and a recipient can change its place (ADR 0144
/// item 7). With as many other old as new recipients, the k-th old is the k-th
/// new, so a new address shows as a change.
fn match_recipients(olds: &[Obj], news: &[Obj]) -> Vec<Match> {
    let identity =
        |obj: &Obj| ["address", "custom_key", "custom_value"].map(|key| string_at(obj.map, key));
    let mut other_news: Vec<usize> = (0..news.len()).collect();
    let mut matches = Vec::new();
    let mut other_olds = Vec::new();
    for (i, old) in olds.iter().enumerate() {
        let found = other_news
            .iter()
            .position(|&j| identity(&news[j]) == identity(old));
        match found {
            Some(at) => matches.push(Match::Pair(i, other_news.remove(at))),
            None => other_olds.push(i),
        }
    }
    if other_olds.len() == other_news.len() {
        matches.extend(
            other_olds
                .into_iter()
                .zip(other_news)
                .map(|(i, j)| Match::Pair(i, j)),
        );
    } else {
        matches.extend(other_olds.into_iter().map(Match::Removed));
        matches.extend(other_news.into_iter().map(Match::Added));
    }
    matches
}

/// The role and the credit name that a change inherits from its entry.
#[derive(Debug, Clone, Copy, Default)]
struct Who<'a> {
    entry: Option<&'a str>,
    credit_group: Option<&'a str>,
    old_credit_group: Option<&'a str>,
    name: Option<&'a str>,
    remote_item_guid: Option<&'a str>,
    remote_item_url: Option<&'a str>,
    remote_item_has_title: bool,
    index: Option<usize>,
}

/// The name of a credit entry. Only a `persons` list has one.
fn credit_name(list_key: &str, map: &Map<String, Value>) -> Option<String> {
    (list_key == "persons")
        .then(|| string_at(map, "name"))
        .flatten()
}

/// The group of the role of a credit entry, or empty text for a role with no
/// group. An entry with no role gives `None`.
fn credit_group(list_key: &str, map: &Map<String, Value>) -> Option<String> {
    (list_key == "persons" && string_at(map, "role").is_some())
        .then(|| string_at(map, "group").unwrap_or_default())
}

/// The label of a list entry in Review.
fn entry_label(list_key: &str, map: &Map<String, Value>) -> Option<String> {
    match list_key {
        "categories" => string_at(map, "text"),
        "persons" => string_at(map, "role"),
        "recipients" => string_at(map, "name"),
        "remote_items" => string_at(map, "title").or_else(|| string_at(map, "feed_url")),
        _ => None,
    }
}

/// The changes of one match of a list. `path` is the path of the list in
/// the group. `draft_at` is the path of the list in the draft model (ADR 0280
/// item 14).
#[allow(clippy::too_many_arguments)]
fn match_changes(
    matched: &Match,
    sub: Table,
    olds: &[Obj],
    news: &[Obj],
    (path, draft_at): (&str, &str),
    list_key: &str,
    inherited: Who,
    out: &mut Vec<FieldChange>,
) {
    let label_of = |obj: &Obj| entry_label(list_key, obj.map);
    let name_of = |obj: &Obj| credit_name(list_key, obj.map);
    let group_of = |obj: &Obj| credit_group(list_key, obj.map);
    // A credit also has these attributes (ADR 0335 item 6). Its entry name
    // stays its role.
    let link_of = |obj: &Obj, key: &str| {
        (list_key == "remote_items")
            .then(|| string_at(obj.map, key))
            .flatten()
    };
    match *matched {
        Match::Pair(i, j) => {
            let label = label_of(&news[j]).or_else(|| label_of(&olds[i]));
            let name = name_of(&news[j]).or_else(|| name_of(&olds[i]));
            let old_group = group_of(&olds[i]);
            let group = group_of(&news[j]).or_else(|| old_group.clone());
            let remote_item_guid =
                link_of(&news[j], "feed_guid").or_else(|| link_of(&olds[i], "feed_guid"));
            let remote_item_url =
                link_of(&news[j], "feed_url").or_else(|| link_of(&olds[i], "feed_url"));
            let remote_item_has_title = string_at(news[j].map, "title").is_some()
                || (label_of(&news[j]).is_none() && string_at(olds[i].map, "title").is_some());
            let who = Who {
                entry: label.as_deref().or(inherited.entry),
                credit_group: group.as_deref(),
                old_credit_group: old_group.as_deref().filter(|_| old_group != group),
                name: name.as_deref().or(inherited.name),
                remote_item_guid: remote_item_guid.as_deref().or(inherited.remote_item_guid),
                remote_item_url: remote_item_url.as_deref().or(inherited.remote_item_url),
                remote_item_has_title: remote_item_has_title || inherited.remote_item_has_title,
                index: Some(j),
            };
            let entry_at = format!("{draft_at}/{j}");
            walk_table(
                sub,
                Some(&olds[i]),
                Some(&news[j]),
                (path, &entry_at),
                who,
                out,
            );
        }
        Match::Added(j) => out.push(FieldChange {
            op: ChangeOp::Added,
            path: path.to_owned(),
            entry: label_of(&news[j]).or_else(|| inherited.entry.map(str::to_owned)),
            credit_group: group_of(&news[j]),
            old_credit_group: None,
            entry_index: Some(j),
            name: name_of(&news[j]).or_else(|| inherited.name.map(str::to_owned)),
            old: None,
            new: Some(news[j].whole()),
            old_at: None,
            new_at: news[j].cur.as_ref().map(|cur| cur.place(true)),
            remote_item_guid: link_of(&news[j], "feed_guid"),
            remote_item_url: link_of(&news[j], "feed_url"),
            remote_item_has_title: string_at(news[j].map, "title").is_some(),
            draft_at: format!("{draft_at}/{j}"),
            list_entry: true,
        }),
        Match::Removed(i) => out.push(FieldChange {
            op: ChangeOp::Removed,
            path: path.to_owned(),
            entry: label_of(&olds[i]).or_else(|| inherited.entry.map(str::to_owned)),
            credit_group: group_of(&olds[i]),
            old_credit_group: None,
            entry_index: Some(i),
            name: name_of(&olds[i]).or_else(|| inherited.name.map(str::to_owned)),
            old: Some(olds[i].whole()),
            new: None,
            old_at: olds[i].cur.as_ref().map(|cur| cur.place(true)),
            new_at: None,
            remote_item_guid: link_of(&olds[i], "feed_guid"),
            remote_item_url: link_of(&olds[i], "feed_url"),
            remote_item_has_title: string_at(olds[i].map, "title").is_some(),
            draft_at: draft_at.to_owned(),
            list_entry: true,
        }),
    }
}

fn join(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_owned()
    } else {
        format!("{path}.{key}")
    }
}

/// The changes of each field of a table. `at` is the path of the object in
/// the draft model.
fn walk_table(
    table: Table,
    old: Option<&Obj>,
    new: Option<&Obj>,
    (path, at): (&str, &str),
    who: Who,
    out: &mut Vec<FieldChange>,
) {
    for field in table {
        walk_field(field, old, new, &join(path, field.key), at, who, out);
    }
}

/// The path of a key in the draft model (ADR 0280 item 14). The form is the
/// form of `Feed::bad_addresses`: keys and indexes, with `/` between them.
fn join_at(at: &str, key: &str) -> String {
    if at.is_empty() {
        key.to_owned()
    } else {
        format!("{at}/{key}")
    }
}

/// A value of an object, with a JSON null as no value.
fn value_at<'a>(obj: Option<&Obj<'a, '_>>, key: &str) -> Option<&'a Value> {
    obj.and_then(|o| o.map.get(key)).filter(|v| !v.is_null())
}

fn list_matches(
    key: &str,
    old: Option<&Obj>,
    new: Option<&Obj>,
    olds: &[Obj],
    news: &[Obj],
) -> Vec<Match> {
    match key {
        "recipients" => match_recipients(olds, news),
        "items"
            if [new, old]
                .into_iter()
                .flatten()
                .find_map(|obj| obj.map.get("medium").and_then(Value::as_str))
                .is_some_and(|medium| crate::medium_problem::is_podcast(Some(medium))) =>
        {
            match_episode_entries(olds, news)
        }
        "items" | "live_items" => match_by_guid(key, olds, news),
        _ => match_entries(olds, news),
    }
}

/// The changes of one field. `path` is the path of the field in the group.
/// `at` is the path of its object in the draft model (ADR 0280 item 14).
fn walk_field(
    field: &Field,
    old: Option<&Obj>,
    new: Option<&Obj>,
    path: &str,
    at: &str,
    who: Who,
    out: &mut Vec<FieldChange>,
) {
    let (old_value, new_value) = (value_at(old, field.key), value_at(new, field.key));
    if old_value == new_value {
        return;
    }
    let field_at = join_at(at, field.key);
    let leaf = |old_at: Option<Place>, new_at: Option<Place>| FieldChange {
        op: ChangeOp::Changed,
        path: path.to_owned(),
        entry: who.entry.map(str::to_owned),
        credit_group: who.credit_group.map(str::to_owned),
        old_credit_group: who.old_credit_group.map(str::to_owned),
        entry_index: who.index,
        name: who.name.map(str::to_owned),
        old: old_value.cloned(),
        new: new_value.cloned(),
        old_at,
        new_at,
        remote_item_guid: who.remote_item_guid.map(str::to_owned),
        remote_item_url: who.remote_item_url.map(str::to_owned),
        remote_item_has_title: who.remote_item_has_title,
        draft_at: field_at.clone(),
        list_entry: false,
    };
    let whole_of = |obj: Option<&Obj>| obj.and_then(|o| o.cur.as_ref()).map(|c| c.place(true));
    let start_of = |obj: Option<&Obj>| obj.and_then(|o| o.cur.as_ref()).map(|c| c.place(false));
    match &field.via {
        Via::Computed => {}
        Via::Attr => out.push(leaf(start_of(old), start_of(new))),
        Via::SelfText => out.push(leaf(whole_of(old), whole_of(new))),
        Via::Child(ns, local) => {
            let at =
                |obj: Option<&Obj>| obj.and_then(|o| o.child(*ns, local)).map(|c| c.place(true));
            out.push(leaf(at(old), at(new)));
        }
        Via::Object(ns, local, sub) => {
            let old_child = old.and_then(|o| o.child(*ns, local));
            let new_child = new.and_then(|o| o.child(*ns, local));
            let old_sub = old_value.and_then(Value::as_object).map(|map| Obj {
                map,
                cur: old_child,
            });
            let new_sub = new_value.and_then(Value::as_object).map(|map| Obj {
                map,
                cur: new_child,
            });
            walk_pair(
                sub,
                old_sub.as_ref(),
                new_sub.as_ref(),
                (path, &field_at),
                who,
                out,
            );
        }
        Via::Within(sub) => {
            let old_sub = old_value.and_then(Value::as_object).map(|map| Obj {
                map,
                cur: old.and_then(|o| o.cur.clone()),
            });
            let new_sub = new_value.and_then(Value::as_object).map(|map| Obj {
                map,
                cur: new.and_then(|o| o.cur.clone()),
            });
            walk_pair(
                sub,
                old_sub.as_ref(),
                new_sub.as_ref(),
                (path, &field_at),
                who,
                out,
            );
        }
        Via::List(ns, local, sub) => {
            let olds = entries(old, field.key, *ns, local);
            let news = entries(new, field.key, *ns, local);
            let matches = list_matches(field.key, old, new, &olds, &news);
            for matched in matches {
                match_changes(
                    &matched,
                    sub,
                    &olds,
                    &news,
                    (path, &field_at),
                    field.key,
                    who,
                    out,
                );
            }
        }
    }
}

/// The changes of an object that can be on one side only.
fn walk_pair(
    sub: Table,
    old: Option<&Obj>,
    new: Option<&Obj>,
    (path, at): (&str, &str),
    who: Who,
    out: &mut Vec<FieldChange>,
) {
    match (old, new) {
        (Some(_), Some(_)) => walk_table(sub, old, new, (path, at), who, out),
        (None, Some(new)) => out.push(FieldChange {
            op: ChangeOp::Added,
            path: path.to_owned(),
            entry: who.entry.map(str::to_owned),
            credit_group: who.credit_group.map(str::to_owned),
            old_credit_group: None,
            entry_index: who.index,
            name: who.name.map(str::to_owned),
            old: None,
            new: Some(new.whole()),
            old_at: None,
            new_at: new.cur.as_ref().map(|cur| cur.place(true)),
            remote_item_guid: who.remote_item_guid.map(str::to_owned),
            remote_item_url: who.remote_item_url.map(str::to_owned),
            remote_item_has_title: who.remote_item_has_title,
            draft_at: at.to_owned(),
            list_entry: false,
        }),
        (Some(old), None) => out.push(FieldChange {
            op: ChangeOp::Removed,
            path: path.to_owned(),
            entry: who.entry.map(str::to_owned),
            credit_group: who.credit_group.map(str::to_owned),
            old_credit_group: None,
            entry_index: who.index,
            name: who.name.map(str::to_owned),
            old: Some(old.whole()),
            new: None,
            old_at: old.cur.as_ref().map(|cur| cur.place(true)),
            new_at: None,
            remote_item_guid: who.remote_item_guid.map(str::to_owned),
            remote_item_url: who.remote_item_url.map(str::to_owned),
            remote_item_has_title: who.remote_item_has_title,
            draft_at: at.to_owned(),
            list_entry: false,
        }),
        (None, None) => {}
    }
}

// ---------------------------------------------------------------------
// The lines
// ---------------------------------------------------------------------

/// Each line of the two files, with the marked parts.
fn diff_lines(base: &str, draft: &str) -> Vec<DiffLine> {
    let diff = TextDiff::from_lines(base, draft);
    let mut options = InlineChangeOptions::new();
    options.mode(InlineChangeMode::Chars).semantic_cleanup(true);
    let mut lines: Vec<DiffLine> = Vec::new();
    for op in diff.ops() {
        let (tag, old_range, new_range) = op.as_tag_tuple();
        if tag == DiffTag::Equal {
            for (i, j) in old_range.zip(new_range) {
                let text = diff.old_slice(i).unwrap_or_default();
                lines.push(DiffLine {
                    kind: LineKind::Same,
                    old: Some(i + 1),
                    new: Some(j + 1),
                    parts: make_parts(std::iter::once((false, text))),
                    pair: None,
                    covered: false,
                });
            }
            continue;
        }
        let mut removed = Vec::new();
        let mut added = Vec::new();
        for change in diff.iter_inline_changes_with_options(op, options) {
            let parts = make_parts(change.values().iter().copied());
            match change.tag() {
                ChangeTag::Delete => removed.push((change.old_index().unwrap_or(0), parts)),
                ChangeTag::Insert => added.push((change.new_index().unwrap_or(0), parts)),
                ChangeTag::Equal => {}
            }
        }
        removed.sort_by_key(|(index, _)| *index);
        added.sort_by_key(|(index, _)| *index);
        let paired = !removed.is_empty() && removed.len() == added.len();
        let line = |kind, index: usize, parts| DiffLine {
            kind,
            old: (kind == LineKind::Removed).then_some(index + 1),
            new: (kind == LineKind::Added).then_some(index + 1),
            parts,
            pair: None,
            covered: false,
        };
        if paired {
            for ((old_index, old_parts), (new_index, new_parts)) in removed.into_iter().zip(added) {
                let at = lines.len();
                let mut first = line(LineKind::Removed, old_index, old_parts);
                first.pair = Some(at + 1);
                lines.push(first);
                lines.push(line(LineKind::Added, new_index, new_parts));
            }
        } else {
            lines.extend(
                removed
                    .into_iter()
                    .map(|(index, parts)| line(LineKind::Removed, index, parts)),
            );
            lines.extend(
                added
                    .into_iter()
                    .map(|(index, parts)| line(LineKind::Added, index, parts)),
            );
        }
    }
    mark_whole_lines(&mut lines);
    lines
}

/// Make the parts of a line. A part has no line end, and two neighbors
/// never have the same mark.
fn make_parts<'s>(values: impl Iterator<Item = (bool, &'s str)>) -> Vec<LinePart> {
    let mut parts: Vec<LinePart> = Vec::new();
    for (changed, text) in values {
        if text.is_empty() {
            continue;
        }
        match parts.last_mut() {
            Some(last) if last.changed == changed => last.text.push_str(text),
            _ => parts.push(LinePart {
                text: text.to_owned(),
                changed,
            }),
        }
    }
    while let Some(last) = parts.last_mut() {
        let kept = last.text.trim_end_matches(['\n', '\r']).len();
        last.text.truncate(kept);
        if last.text.is_empty() {
            parts.pop();
        } else {
            break;
        }
    }
    parts
}

fn has_changed_part(line: &DiffLine) -> bool {
    line.parts.iter().any(|part| part.changed)
}

/// A removed or added line with no changed part is a whole changed line,
/// unless it is in a pair and only its partner has changed parts. In that
/// pair, the line with no changed part gets only an addition or only a
/// removal on the other line.
fn mark_whole_lines(lines: &mut [DiffLine]) {
    let mut whole = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if line.kind == LineKind::Same || has_changed_part(line) {
            continue;
        }
        match line.pair {
            Some(partner) if has_changed_part(&lines[partner]) => {}
            Some(partner) => whole.extend([index, partner]),
            None if index > 0 && lines[index - 1].pair == Some(index) => {
                if !has_changed_part(&lines[index - 1]) {
                    whole.push(index);
                }
            }
            None => whole.push(index),
        }
    }
    for index in whole {
        let line = &mut lines[index];
        for part in &mut line.parts {
            part.changed = true;
        }
    }
}

// ---------------------------------------------------------------------
// The cover
// ---------------------------------------------------------------------

/// The byte offset where each line of `text` starts.
pub(crate) fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        starts.push(offset);
        offset += line.len();
    }
    starts
}

/// The lines that touch the byte range `start..end`, as indexes.
fn touched(starts: &[usize], start: usize, end: usize) -> Option<RangeInclusive<usize>> {
    if starts.is_empty() || end <= start {
        return None;
    }
    let first = starts.partition_point(|&s| s <= start).saturating_sub(1);
    let last = starts.partition_point(|&s| s < end).checked_sub(1)?;
    (first <= last).then_some(first..=last)
}

/// The lines of one file that the field changes explain, as line numbers
/// from 1.
fn covered_lines<'c>(
    text: &str,
    model: Option<&Model>,
    places: impl Iterator<Item = &'c Place>,
) -> HashSet<usize> {
    let mut covered = HashSet::new();
    let Some(doc) = model.and_then(|m| m.doc.as_ref()) else {
        return covered;
    };
    let (written, spans) = doc.write_with_spans();
    // When the written text is not the file, a byte range does not name a
    // line of the file. Then no line is covered.
    if written != text {
        return covered;
    }
    let by_path: HashMap<&[usize], &ElementSpan> =
        spans.iter().map(|s| (s.path.as_slice(), s)).collect();
    let starts = line_starts(text);
    for place in places {
        let Some(span) = by_path.get(place.path.as_slice()) else {
            continue;
        };
        let end = if place.whole { span.end } else { span.tag_end };
        if let Some(range) = touched(&starts, span.start, end) {
            covered.extend(range.map(|index| index + 1));
        }
    }
    covered
}

fn cover(
    lines: &mut [DiffLine],
    fields: &[FieldGroup],
    old: (&str, Option<&Model>),
    new: (&str, Option<&Model>),
) {
    let changes = || fields.iter().flat_map(|group| &group.changes);
    let old_covered = covered_lines(old.0, old.1, changes().filter_map(|c| c.old_at.as_ref()));
    let new_covered = covered_lines(new.0, new.1, changes().filter_map(|c| c.new_at.as_ref()));
    // With no live file, each line of the draft is new, and the field
    // changes give each field as added. Then each line is covered.
    let new_feed = old.0.is_empty();
    for line in lines {
        line.covered = match (line.kind, line.old, line.new) {
            (LineKind::Added, _, _) if new_feed => true,
            (LineKind::Removed, Some(number), _) => old_covered.contains(&number),
            (LineKind::Added, _, Some(number)) => new_covered.contains(&number),
            _ => false,
        };
    }
}

/// True for a changed line that no field change explains.
fn is_uncovered(line: &DiffLine) -> bool {
    line.kind != LineKind::Same && !line.covered
}

/// The number of runs of adjacent changed lines that no field change
/// explains. Each such line is in one run (ADR 0114 item 5).
fn count_uncovered(lines: &[DiffLine]) -> usize {
    lines
        .chunk_by(|a, b| is_uncovered(a) == is_uncovered(b))
        .filter(|run| is_uncovered(&run[0]))
        .count()
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::*;
    use crate::feed::{Entry, Item, License, Person};

    fn credit(name: &str, href: Option<&str>) -> Entry<Person> {
        Entry::new(Person {
            name: name.into(),
            href: href.map(str::to_owned),
            ..Person::default()
        })
    }

    /// A feed with a title, two channel credits and two tracks. The first
    /// track has two credits.
    fn places_base() -> Feed {
        let track = |guid: &str, persons: Vec<Entry<Person>>| {
            Entry::new(Item {
                guid: Some(guid.into()),
                persons,
                ..Item::default()
            })
        };
        Feed {
            title: Some("Title".into()),
            persons: vec![credit("Ann", None), credit("Dee", None)],
            items: vec![
                track(
                    "t-1",
                    vec![credit("Ann", Some("https://a.example")), credit("Bo", None)],
                ),
                track("t-2", Vec::new()),
            ],
            ..Feed::default()
        }
    }

    #[test]
    fn a_podcast_item_change_has_an_episode_group() {
        let before = br#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><podcast:medium>podcast</podcast:medium><item><title>Harbor</title></item></channel></rss>"#;
        let after = String::from_utf8_lossy(before).replace("Harbor", "Docks");
        let diff = review(before, after.as_bytes());
        assert_eq!(diff.fields[0].kind, GroupKind::Episode);
    }

    #[test]
    fn changed_places_name_each_changed_place_and_no_other() {
        let owner = "ADR 0280 item 14: changed_places names each changed place. Walk the model with walk_field.";
        let base = places_base();
        let mut draft = base.clone();
        draft.title = Some("New title".into());
        draft.items[0].value.persons[0].value.href = Some("https://b.example".into());
        draft.items[1].value.persons.push(credit("Cy", None));
        draft.persons.pop();
        draft.license = Some(License {
            identifier: "cc-by-4.0".into(),
            url: Some("https://license.example".into()),
        });
        let places = changed_places(&base, &draft);
        assert_eq!(
            places.fields,
            [
                "items/0/persons/0/href",
                "license/identifier",
                "license/url",
                "title"
            ],
            "{owner}"
        );
        assert_eq!(places.new_entries, ["items/1/persons/0"], "{owner}");
        assert_eq!(places.removed_from, ["persons"], "{owner}");
    }

    #[test]
    fn changed_places_name_an_empty_list_that_lost_its_last_credit() {
        let owner = "ADR 0280 item 13: a list that lost its last entry has a place. Report Removed for the list path.";
        let mut base = places_base();
        base.items[1].value.persons.push(credit("Cy", None));
        let mut draft = base.clone();
        draft.items[1].value.persons.clear();
        let places = changed_places(&base, &draft);
        assert_eq!(places.removed_from, ["items/1/persons"], "{owner}");
        assert!(
            places.fields.is_empty() && places.new_entries.is_empty(),
            "{owner}"
        );
    }

    #[test]
    fn changed_places_give_one_place_for_each_listing_control() {
        let block = |id: Option<&str>, value: &str| {
            Entry::new(crate::feed::Block {
                value: value.into(),
                id: id.map(str::to_owned),
            })
        };
        let mut base = places_base();
        base.blocks = vec![block(Some("spotify"), "no")];
        let mut draft = base.clone();
        draft.set_platform_hidden("spotify", true);
        draft.set_hidden(true);
        let places = changed_places(&base, &draft);
        assert_eq!(
            places,
            ChangedPlaces {
                computed: vec!["itunes_block".into(), "blocks/0".into()],
                ..ChangedPlaces::default()
            },
            "ADR 0375 item 39: a listing control counts one time. Use listing_places."
        );
        base.blocks = vec![block(Some("spotify"), "no"), block(Some("apple"), "yes")];
        draft = base.clone();
        draft.blocks.clear();
        assert_eq!(
            changed_places(&base, &draft).computed,
            ["blocks/-/apple", "blocks/-/spotify"],
            "ADR 0375 item 39: each removed platform rule counts one time. Use listing_places."
        );
    }

    #[test]
    fn changed_places_name_the_credit_of_a_live_item() {
        let owner = "ADR 0280 item 14: a credit of a live item has the path live_items/N/item/persons/M/field.";
        let mut base = places_base();
        base.live_items.push(Entry::new(crate::feed::LiveItem {
            item: Item {
                guid: Some("live-1".into()),
                persons: vec![credit("Ann", None)],
                ..Item::default()
            },
            ..crate::feed::LiveItem::default()
        }));
        let mut draft = base.clone();
        draft.live_items[0].value.item.persons[0].value.href = Some("https://a.example".into());
        let places = changed_places(&base, &draft);
        assert_eq!(
            places.fields,
            ["live_items/0/item/persons/0/href"],
            "{owner}"
        );
    }

    #[test]
    fn changed_places_do_not_mark_a_credit_that_only_changes_its_index() {
        let owner = "ADR 0280 item 14: an entry that only changes its index is not a changed field. Match the entries with match_entries.";
        let base = places_base();
        let mut draft = base.clone();
        draft.items[0].value.persons.insert(0, credit("New", None));
        let places = changed_places(&base, &draft);
        assert!(places.fields.is_empty(), "{owner}: {places:?}");
        assert_eq!(places.new_entries, ["items/0/persons/0"], "{owner}");
        assert!(places.removed_from.is_empty(), "{owner}");

        let mut moved = base.clone();
        moved.items[0].value.persons.swap(0, 1);
        let places = changed_places(&base, &moved);
        assert!(places.fields.is_empty(), "{owner}: {places:?}");
    }

    #[test]
    fn changed_places_are_empty_after_the_draft_goes_back_to_its_source() {
        let owner = "ADR 0280 item 14: a draft equal to its source has no changed place.";
        let base = places_base();
        let mut draft = base.clone();
        draft.title = Some("Other".into());
        draft.persons.clear();
        assert_ne!(changed_places(&base, &draft), ChangedPlaces::default());
        draft = base.clone();
        assert_eq!(
            changed_places(&base, &draft),
            ChangedPlaces::default(),
            "{owner}"
        );
    }

    #[test]
    fn removing_a_lock_has_one_place_and_undo_restores_its_owner() {
        let doc = Document::parse(r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><podcast:locked owner="owner@example.org">yes</podcast:locked></channel></rss>"#).unwrap();
        let source = Feed::read(&doc).unwrap();
        let mut draft = source.clone();
        draft.locked = None;
        draft.title = Some("Keep this edit".into());
        assert_eq!(changed_places(&source, &draft).fields, ["locked", "title"]);
        let restored = put_back_place(&source, &draft, "locked").unwrap();
        assert_eq!(restored.locked, source.locked);
        assert_eq!(restored.title, draft.title);
        assert_eq!(changed_places(&source, &restored).fields, ["title"]);
    }

    #[test]
    fn put_back_place_restores_only_the_selected_field() {
        let owner = "ADR 0301 items 3 and 5: restore the selected field and preserve every other place. Change only that place.";
        let mut source = places_base();
        source.title = Some("Source".into());
        source.items[0].value.title = Some("Track".into());
        source.live_items.push(Entry::new(crate::feed::LiveItem {
            item: Item {
                guid: Some("live-1".into()),
                title: Some("Show".into()),
                ..Item::default()
            },
            ..crate::feed::LiveItem::default()
        }));
        let mut draft = source.clone();
        draft.title = Some("Draft".into());
        draft.description = Some("Keep this edit".into());
        draft.items[0].value.title = Some("Changed track".into());
        draft.live_items[0].value.item.title = Some("Changed show".into());

        let restored = put_back_place(&source, &draft, "title").expect("valid field path");
        assert_eq!(restored.title, source.title, "{owner}");
        assert_eq!(restored.description, draft.description, "{owner}");
        assert_eq!(restored.items, draft.items, "{owner}");
        assert_eq!(restored.live_items, draft.live_items, "{owner}");
        assert!(
            !changed_places(&source, &restored)
                .fields
                .contains(&"title".to_owned()),
            "{owner}"
        );

        let restored = put_back_place(&source, &draft, "items/0/title").expect("valid field path");
        assert_eq!(
            restored.items[0].value.title, source.items[0].value.title,
            "{owner}"
        );
        let restored =
            put_back_place(&source, &draft, "live_items/0/item/title").expect("valid field path");
        assert_eq!(
            restored.live_items[0].value.item.title, source.live_items[0].value.item.title,
            "{owner}"
        );
    }

    #[test]
    fn put_back_place_removes_a_field_missing_from_the_source() {
        let owner = "ADR 0301 item 3: remove a place that the source does not have. Remove the draft field.";
        let source = Feed::default();
        let draft = Feed {
            title: Some("New title".into()),
            ..Feed::default()
        };
        let restored = put_back_place(&source, &draft, "title").expect("valid field path");
        assert_eq!(restored.title, None, "{owner}");
        assert!(
            changed_places(&source, &restored).fields.is_empty(),
            "{owner}"
        );
    }

    #[test]
    fn put_back_matches_an_item_after_an_add_before_it() {
        let owner = "ADR 0301 items 2 and 3: match the changed item by its key. Use the Review walk to find its source value.";
        let source = places_base();
        let mut draft = source.clone();
        draft.items.insert(
            0,
            Entry::new(Item {
                guid: Some("t-new".into()),
                title: Some("New item".into()),
                ..Item::default()
            }),
        );
        draft.items[1].value.title = Some("Changed title".into());
        draft.description = Some("Keep this edit".into());
        let before = changed_places(&source, &draft);
        let place = "items/1/title";
        assert!(before.fields.contains(&place.to_owned()), "{owner}");

        let restored = put_back_place(&source, &draft, place).expect("valid changed place");
        assert_eq!(
            restored.items[1].value.title, source.items[0].value.title,
            "{owner}"
        );
        assert_eq!(restored.items[0], draft.items[0], "{owner}");
        assert_eq!(restored.description, draft.description, "{owner}");
        let mut expected = before;
        expected.fields.retain(|field| field != place);
        assert_eq!(changed_places(&source, &restored), expected, "{owner}");
    }

    #[test]
    fn put_back_restores_a_list_field_as_one_place() {
        let owner = "ADR 0301 item 5: a field that holds a list of values is one place. Put back the whole field value.";
        let mut source = places_base();
        source.keywords = Some("folk, rock".into());
        let mut draft = source.clone();
        draft.keywords = Some("folk, rock, jazz".into());
        draft.title = Some("Changed title".into());
        let before = changed_places(&source, &draft);
        let place = "keywords";
        assert!(before.fields.contains(&place.to_owned()), "{owner}");

        let restored = put_back_place(&source, &draft, place).expect("valid changed list field");
        assert_eq!(restored.keywords, source.keywords, "{owner}");
        let mut expected = before;
        expected.fields.retain(|field| field != place);
        assert_eq!(changed_places(&source, &restored), expected, "{owner}");
    }

    #[test]
    fn put_back_refuses_a_list_that_lost_an_entry() {
        let owner = "ADR 0301 item 6: a list that lost an entry has a count and no Undo button. Give no put back for its place.";
        let mut source = places_base();
        source.items[0].value.alternate_enclosures =
            vec![Entry::new(crate::feed::AlternateEnclosure {
                title: Some("Lossless".into()),
                ..crate::feed::AlternateEnclosure::default()
            })];
        let mut draft = source.clone();
        draft.items[0].value.alternate_enclosures.clear();
        let place = "items/0/alternate_enclosures";
        assert!(
            changed_places(&source, &draft)
                .removed_from
                .contains(&place.to_owned()),
            "{owner}"
        );
        assert!(put_back_place(&source, &draft, place).is_none(), "{owner}");
    }

    #[test]
    fn put_back_place_removes_only_the_missing_source_place() {
        let owner = "ADR 0301 item 3: remove a place that the source does not have. Remove the draft field.";
        let source = Feed::default();
        let draft = Feed {
            title: Some("New title".into()),
            ..Feed::default()
        };
        let before = changed_places(&source, &draft);
        let restored = put_back_place(&source, &draft, "title").expect("valid changed place");
        assert_eq!(restored.title, None, "{owner}");
        let mut expected = before;
        expected.fields.retain(|field| field != "title");
        assert_eq!(changed_places(&source, &restored), expected, "{owner}");
    }

    #[test]
    fn put_back_place_restores_channel_item_and_live_item_fields() {
        let owner = "ADR 0301 items 2 and 3: restore the source value of the selected field. Change no other place.";
        let mut source = places_base();
        source.items[0].value.title = Some("Track".into());
        source.live_items.push(Entry::new(crate::feed::LiveItem {
            item: Item {
                guid: Some("live-1".into()),
                title: Some("Show".into()),
                ..Item::default()
            },
            ..crate::feed::LiveItem::default()
        }));
        let mut draft = source.clone();
        draft.title = Some("Draft".into());
        draft.items[0].value.title = Some("Changed track".into());
        draft.live_items[0].value.item.title = Some("Changed show".into());
        for place in ["title", "items/0/title", "live_items/0/item/title"] {
            let before = changed_places(&source, &draft);
            let restored = put_back_place(&source, &draft, place).expect("valid changed place");
            let mut expected = before;
            expected.fields.retain(|field| field != place);
            assert_eq!(changed_places(&source, &restored), expected, "{owner}");
        }
    }

    #[test]
    fn put_back_place_returns_none_for_an_unchanged_place() {
        let owner = "ADR 0301 item 3: remove a place that the source does not have. Remove the draft field.";
        let source = Feed::default();
        assert!(
            put_back_place(&source, &source, "title").is_none(),
            "{owner}"
        );
    }

    #[test]
    fn changed_places_skip_generator_and_build_date() {
        let owner = "ADR 0127 item 1, ADR 0265 item 1: the user cannot edit generator or lastBuildDate. Skip them in changed_places.";
        let base = places_base();
        let mut draft = base.clone();
        draft.generator = Some("Studio".into());
        draft.last_build_date = Some("Mon, 01 Jan 2026 00:00:00 GMT".into());
        assert_eq!(
            changed_places(&base, &draft),
            ChangedPlaces::default(),
            "{owner}"
        );
    }

    #[test]
    fn review_names_a_replaced_generator_from_another_tool() {
        let owner = "ADR 0291 items 16 and 17: show the replaced generator text. Fix: give Review the old generator when it changes.";
        let base = feed(
            "<generator>Handcrafted by Tjunta from Demu Open Source Template v0.1.1</generator>",
        );
        let draft = feed("<generator>Music Index Studio 0.1.0-rc.34</generator>");
        let result = review(base.as_bytes(), draft.as_bytes());
        assert_eq!(
            result.replaced_generator.as_deref(),
            Some("Handcrafted by Tjunta from Demu Open Source Template v0.1.1"),
            "{owner}"
        );
    }

    #[test]
    fn review_does_not_name_a_replaced_studio_generator() {
        let owner = "ADR 0291 items 16 and 17: do not show a Studio generator notice. Fix: use the ADR 0269 Studio name check.";
        let base = feed("<generator>Music Index Studio 0.1.0-rc.34</generator>");
        let draft = feed("<generator>Music Index Studio 0.1.0-rc.35</generator>");
        let result = review(base.as_bytes(), draft.as_bytes());
        assert_eq!(result.replaced_generator, None, "{owner}");
    }

    const HEAD: &str = "<?xml version=\"1.0\"?>\n\
        <rss version=\"2.0\" xmlns:podcast=\"https://podcastindex.org/namespace/1.0\">\n\
        <channel>\n";

    fn feed(channel: &str) -> String {
        format!("{HEAD}{channel}</channel>\n</rss>\n")
    }

    fn feed_with_itunes(channel: &str) -> String {
        feed(channel).replace(
            "xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"",
            "xmlns:podcast=\"https://podcastindex.org/namespace/1.0\" \
             xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\"",
        )
    }

    fn six_credits(npub: bool) -> String {
        let roles = [
            "musician",
            "songwriter",
            "composer",
            "guitarist",
            "keyboardist",
            "producer",
        ];
        let mut channel = String::from("<title>Album</title>\n");
        for role in roles {
            let key = if npub { " npub=\"npub1abc\"" } else { "" };
            writeln!(
                channel,
                "<podcast:person role=\"{role}\"{key}>HeyCitizen</podcast:person>"
            )
            .unwrap();
        }
        feed(&channel)
    }

    #[test]
    fn link_changes_use_the_link_title_or_feed_address_as_the_entry_name() {
        let base = feed(
            "<podcast:remoteItem feedGuid=\"release-1\" feedUrl=\"https://music.example/one.xml\" medium=\"music\" />\n\
             <podcast:remoteItem feedGuid=\"release-2\" feedUrl=\"https://music.example/two.xml\" medium=\"music\" />\n",
        );
        let draft = base
            .replacen(
                "feedGuid=\"release-1\" feedUrl=\"https://music.example/one.xml\" medium=\"music\" />",
                "feedGuid=\"release-1\" feedUrl=\"https://music.example/one.xml\" medium=\"music\" title=\"Album\" rel=\"artist\" />",
                1,
            )
            .replacen(
                "feedGuid=\"release-2\" feedUrl=\"https://music.example/two.xml\" medium=\"music\" />",
                "feedGuid=\"release-2\" feedUrl=\"https://music.example/two.xml\" medium=\"music\" rel=\"artist\" />",
                1,
            );
        let review = review(base.as_bytes(), draft.as_bytes());
        let entries: Vec<_> = review
            .fields
            .iter()
            .flat_map(|group| &group.changes)
            .filter(|change| change.path == "rel")
            .map(|change| change.entry.as_deref())
            .collect();
        assert_eq!(
            entries,
            [Some("Album"), Some("https://music.example/two.xml")],
            "ADR 0246 item 5: fix entry_label in crates/core/src/review.rs"
        );
        let indices: Vec<_> = review
            .fields
            .iter()
            .flat_map(|group| &group.changes)
            .filter(|change| change.path == "rel")
            .map(|change| change.entry_index)
            .collect();
        assert_eq!(
            indices,
            [Some(0), Some(1)],
            "ADR 0246 item 4: fix match_changes in crates/core/src/review.rs"
        );
        let json = serde_json::to_value(&review.fields).unwrap();
        let serialized_indices: Vec<_> = json
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|group| group["changes"].as_array().unwrap())
            .filter(|change| change["path"] == "rel")
            .map(|change| change["entry_index"].as_u64().unwrap())
            .collect();
        assert_eq!(
            serialized_indices,
            [0, 1],
            "ADR 0246 item 4: fix match_changes and FieldChange serialization in crates/core/src/review.rs"
        );
    }

    fn run(base: &str, draft: &str) -> Review {
        review(base.as_bytes(), draft.as_bytes())
    }

    fn set_hidden(source: &str, hidden: bool) -> String {
        let mut doc = Document::parse(source).unwrap();
        let mut feed = Feed::read(&doc).unwrap();
        feed.set_hidden(hidden);
        feed.write(&mut doc).unwrap();
        doc.write()
    }

    #[test]
    fn changing_hidden_shows_one_switch_row() {
        let base = feed_with_itunes(
            "<itunes:block>No</itunes:block>\n\
             <podcast:block>No</podcast:block>\n\
             <podcast:block id=\"apple\">no</podcast:block>\n",
        );
        let draft = set_hidden(&base, true);

        let review = run(&base, &draft);

        assert_eq!(review.fields.len(), 1, "{:?}", review.fields);
        let group = &review.fields[0];
        assert_eq!(group.kind, GroupKind::Field);
        assert_eq!(group.name.as_deref(), Some("hidden"));
        assert_eq!(group.changes.len(), 1);
        assert_eq!(group.changes[0].old, Some(Value::from("No")));
        assert_eq!(group.changes[0].new, Some(Value::from("Yes")));
        assert_eq!(review.uncovered, 0);
    }

    #[test]
    fn a_platform_block_keeps_its_row_when_the_switch_changes() {
        let base = feed_with_itunes(
            "<itunes:block>No</itunes:block>\n\
             <podcast:block>No</podcast:block>\n\
             <podcast:block id=\"apple\">no</podcast:block>\n",
        );
        let draft = set_hidden(&base, true).replace(">no</podcast:block>", ">yes</podcast:block>");

        let review = run(&base, &draft);

        let names: Vec<_> = review.fields.iter().map(|g| g.name.as_deref()).collect();
        assert_eq!(
            names,
            [Some("blocks"), Some("hidden")],
            "{:?}",
            review.fields
        );
        assert_eq!(review.fields[0].changes.len(), 1);
        assert_eq!(review.fields[0].changes[0].new, Some(Value::from("yes")));
    }

    #[test]
    fn changing_a_platform_block_keeps_its_own_row() {
        let base = feed("<podcast:block id=\"apple\">no</podcast:block>\n");
        let draft = base.replace(">no</podcast:block>", ">yes</podcast:block>");

        let review = run(&base, &draft);

        assert!(review.fields.iter().any(|group| {
            group.name.as_deref() == Some("blocks")
                && group.changes.iter().any(|change| change.path == "value")
        }));
        assert!(
            !review
                .fields
                .iter()
                .any(|group| group.name.as_deref() == Some("hidden"))
        );
    }

    #[test]
    fn itunes_tag_change_keeps_its_row_when_the_switch_stays_off() {
        let base = feed_with_itunes(
            "<itunes:block>No</itunes:block>\n\
             <podcast:block>no</podcast:block>\n",
        );
        let draft = base.replace("<itunes:block>No", "<itunes:block>no");

        let review = run(&base, &draft);

        assert!(review.fields.iter().any(|group| {
            group.name.as_deref() == Some("itunes_block") && group.changes.len() == 1
        }));
        assert!(
            !review
                .fields
                .iter()
                .any(|group| group.name.as_deref() == Some("hidden"))
        );
    }

    #[test]
    fn six_credits_of_one_name_give_one_group_and_no_guard_row() {
        let review = run(&six_credits(false), &six_credits(true));
        assert_eq!(review.fields.len(), 1, "{:?}", review.fields);
        let group = &review.fields[0];
        assert_eq!(group.kind, GroupKind::Credits);
        assert_eq!(group.name.as_deref(), Some("HeyCitizen"));
        assert_eq!(group.changes.len(), 6);
        for change in &group.changes {
            assert_eq!(change.op, ChangeOp::Changed);
            assert_eq!(change.path, "npub");
            assert_eq!(change.old, None);
            assert_eq!(change.new, Some(Value::from("npub1abc")));
        }
        assert_eq!(group.changes[0].entry.as_deref(), Some("musician"));
        assert_eq!(review.uncovered, 0);
        let changed: Vec<_> = review
            .lines
            .iter()
            .filter(|l| l.kind != LineKind::Same)
            .collect();
        assert_eq!(changed.len(), 12);
        assert!(changed.iter().all(|l| l.covered));
    }

    #[test]
    fn the_parts_of_a_credit_line_mark_only_the_added_attribute() {
        let review = run(&six_credits(false), &six_credits(true));
        for line in review.lines.iter().filter(|l| l.kind == LineKind::Added) {
            let marked: Vec<_> = line.parts.iter().filter(|p| p.changed).collect();
            assert_eq!(marked.len(), 1, "{line:?}");
            assert_eq!(marked[0].text.trim(), "npub=\"npub1abc\"");
        }
        for line in review.lines.iter().filter(|l| l.kind == LineKind::Removed) {
            assert!(line.parts.iter().all(|p| !p.changed), "{line:?}");
        }
        let joined: String = review
            .lines
            .iter()
            .find(|l| l.kind == LineKind::Added)
            .unwrap()
            .parts
            .iter()
            .map(|p| p.text.as_str())
            .collect();
        assert!(!joined.contains('\n'));
    }

    #[test]
    fn a_removed_line_of_a_pair_comes_before_its_added_line() {
        let review = run(&six_credits(false), &six_credits(true));
        let mut pairs = 0;
        for (index, line) in review.lines.iter().enumerate() {
            if line.kind == LineKind::Removed {
                assert_eq!(line.pair, Some(index + 1));
                assert_eq!(review.lines[index + 1].kind, LineKind::Added);
                pairs += 1;
            }
        }
        assert_eq!(pairs, 6);
    }

    #[test]
    fn a_changed_title_marks_only_the_changed_words() {
        let base = feed("<title>Blue Sky Morning</title>\n");
        let draft = feed("<title>Blue Rain Morning</title>\n");
        let review = run(&base, &draft);
        let added = review
            .lines
            .iter()
            .find(|l| l.kind == LineKind::Added)
            .unwrap();
        let marked: Vec<_> = added.parts.iter().filter(|p| p.changed).collect();
        assert_eq!(marked.len(), 1, "{added:?}");
        assert_eq!(marked[0].text, "Rain");
    }

    #[test]
    fn a_namespace_declaration_is_a_change_that_the_fields_do_not_explain() {
        let base = feed("<title>Old</title>\n");
        let draft = feed("<title>New</title>\n").replace(
            "<rss version=\"2.0\"",
            "<rss version=\"2.0\" xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\"",
        );
        let review = run(&base, &draft);
        assert_eq!(review.fields.len(), 1);
        assert_eq!(review.fields[0].kind, GroupKind::Field);
        assert_eq!(review.fields[0].name.as_deref(), Some("title"));
        assert_eq!(review.fields[0].changes[0].path, "");
        assert_eq!(review.uncovered, 1);
    }

    fn track_with_credits(npub: bool) -> String {
        let key = if npub { " npub=\"npub1abc\"" } else { "" };
        feed(&format!(
            "<item>\n<title>Song</title>\n<guid>a</guid>\n\
             <podcast:person role=\"vocalist\"{key}>Ann</podcast:person>\n\
             <podcast:person role=\"drummer\"{key}>Bob</podcast:person>\n</item>\n"
        ))
    }

    #[test]
    fn a_track_credit_change_has_the_role_and_the_name_of_the_credit() {
        let review = run(&track_with_credits(false), &track_with_credits(true));
        assert_eq!(review.fields.len(), 1, "{:?}", review.fields);
        let group = &review.fields[0];
        assert_eq!(group.kind, GroupKind::Track);
        assert_eq!(group.changes.len(), 2);
        assert_eq!(group.changes[0].entry.as_deref(), Some("vocalist"));
        assert_eq!(group.changes[0].name.as_deref(), Some("Ann"));
        assert_eq!(group.changes[1].entry.as_deref(), Some("drummer"));
        assert_eq!(group.changes[1].name.as_deref(), Some("Bob"));
        assert_eq!(
            group.changes[0].credit_group.as_deref(),
            Some(""),
            "ADR 0378 item 17: the UI needs the group of a credit to show the name of its role. Fix match_changes in crates/core/src/review.rs."
        );
    }

    #[test]
    fn a_changed_role_has_the_group_before_the_change() {
        let credit = |role: &str, group: &str| {
            feed(&format!(
                "<podcast:person role=\"{role}\" group=\"{group}\">Ann</podcast:person>\n"
            ))
        };
        let review = run(
            &credit("editor", "video-post-production"),
            &credit("vocalist", "music"),
        );
        let role = review.fields[0]
            .changes
            .iter()
            .find(|c| c.path == "role")
            .expect("a change of the role");
        assert_eq!(role.credit_group.as_deref(), Some("music"));
        assert_eq!(
            role.old_credit_group.as_deref(),
            Some("video-post-production"),
            "musicindex ADR 0162 R-LANG-10 item 5: the old group selects the name of the old role. Fix match_changes in crates/core/src/review.rs."
        );
        let same = run(&credit("editor", "writing"), &credit("author", "writing"));
        assert_eq!(same.fields[0].changes[0].old_credit_group, None);
    }

    #[test]
    fn a_channel_credit_change_has_a_name_and_a_recipient_change_has_none() {
        let credits = run(&six_credits(false), &six_credits(true));
        assert!(
            credits.fields[0]
                .changes
                .iter()
                .all(|c| c.name.as_deref() == Some("HeyCitizen"))
        );
        let value = |address: &str| {
            feed(&format!(
                "<podcast:value type=\"lightning\" method=\"keysend\">\n\
                 <podcast:valueRecipient name=\"Ann\" type=\"node\" address=\"{address}\" split=\"100\"/>\n\
                 </podcast:value>\n"
            ))
        };
        let review = run(&value("aaa"), &value("bbb"));
        let changes: Vec<_> = review.fields.iter().flat_map(|g| &g.changes).collect();
        assert!(!changes.is_empty(), "{:?}", review.fields);
        assert!(changes.iter().all(|c| c.name.is_none()), "{changes:?}");
        assert_eq!(changes[0].entry.as_deref(), Some("Ann"));
        assert_eq!(
            changes[0].credit_group, None,
            "The name of a recipient is not a role."
        );
    }

    #[test]
    fn a_recipient_at_a_new_place_shows_only_the_changes_of_its_values() {
        let value = |rows: [(&str, &str); 2]| {
            let [first, second] = rows.map(|(name, split)| {
                format!(
                    "<podcast:valueRecipient name=\"{name}\" type=\"node\" address=\"{name}\" split=\"{split}\"/>\n"
                )
            });
            feed(&format!(
                "<podcast:value type=\"lightning\" method=\"keysend\">\n{first}{second}</podcast:value>\n"
            ))
        };
        let review = run(
            &value([("a", "10"), ("b", "10")]),
            &value([("b", "99"), ("a", "10")]),
        );
        let changes: Vec<_> = review.fields.iter().flat_map(|g| &g.changes).collect();
        assert_eq!(changes.len(), 1, "ADR 0144 item 7: {changes:?}");
        assert_eq!(changes[0].op, ChangeOp::Changed);
        assert_eq!(changes[0].entry.as_deref(), Some("b"));
        assert_eq!(changes[0].new.as_ref().and_then(Value::as_str), Some("99"));
    }

    fn two_items(order: [&str; 2], second_title: &str) -> String {
        let item = |guid: &str, title: &str| {
            format!("<item>\n<title>{title}</title>\n<guid>{guid}</guid>\n</item>\n")
        };
        let titles = |guid: &str| {
            if guid == "a" {
                "Alpha".to_owned()
            } else {
                second_title.to_owned()
            }
        };
        feed(&format!(
            "{}{}",
            item(order[0], &titles(order[0])),
            item(order[1], &titles(order[1]))
        ))
    }

    #[test]
    fn items_match_by_guid_and_ignore_their_sequence() {
        let review = run(
            &two_items(["a", "b"], "Beta"),
            &two_items(["b", "a"], "Beta"),
        );
        assert!(review.fields.is_empty(), "{:?}", review.fields);
    }

    #[test]
    fn a_removed_item_is_one_removed_change_in_its_track_group() {
        let base = two_items(["a", "b"], "Beta");
        let draft = feed("<item>\n<title>Alpha</title>\n<guid>a</guid>\n</item>\n");
        let review = run(&base, &draft);
        assert_eq!(review.fields.len(), 1, "{:?}", review.fields);
        let group = &review.fields[0];
        assert_eq!(group.kind, GroupKind::Track);
        assert_eq!(group.position, Some(2));
        assert_eq!(group.name.as_deref(), Some("Beta"));
        assert_eq!(group.changes.len(), 1);
        assert_eq!(group.changes[0].op, ChangeOp::Removed);
        assert_eq!(group.changes[0].path, "");
        assert_eq!(review.uncovered, 0);
    }

    #[test]
    fn a_new_feed_adds_each_field_of_the_draft() {
        let review = review(b"", feed("<title>New</title>\n").as_bytes());
        assert_eq!(review.fields.len(), 1);
        assert_eq!(review.fields[0].name.as_deref(), Some("title"));
        assert_eq!(review.fields[0].changes[0].old, None);
        assert!(review.lines.iter().all(|l| l.kind == LineKind::Added));
        // The added lines are one run, and the title line is in it.
        assert_eq!(review.uncovered, 0);
    }

    #[test]
    fn a_line_next_to_a_covered_line_is_an_uncovered_change() {
        // The title changes, and the line after it gets a comment that
        // the model does not hold. The two changed lines are adjacent.
        let review = run(
            &feed("<title>Old</title>\n<link>https://a.example/</link>\n"),
            &feed("<title>New</title>\n<link>https://a.example/</link><!-- x -->\n"),
        );
        assert_eq!(review.fields.len(), 1);
        assert_eq!(review.uncovered, 1);
    }

    #[test]
    fn a_file_that_does_not_parse_gives_no_field_and_one_uncovered_change() {
        let review = run("<rss><channel>", &six_credits(true));
        assert_eq!(review.fields, Vec::new());
        assert!(review.uncovered > 0);
    }

    /// A feed with each element and each attribute that the model reads.
    const FULL: &str = r#"<?xml version="1.0"?>
<rss version="2.0" xmlns:podcast="https://podcastindex.org/namespace/1.0" xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd" xmlns:atom="http://www.w3.org/2005/Atom">
<channel>
<title>t</title><description>d</description><link>l</link><language>en</language>
<managingEditor>m</managingEditor><webMaster>w</webMaster>
<image><url>u</url><title>t</title><link>l</link><description>d</description></image>
<podcast:guid>g</podcast:guid><podcast:medium>music</podcast:medium>
<podcast:locked owner="o">yes</podcast:locked>
<itunes:author>a</itunes:author><itunes:explicit>false</itunes:explicit>
<itunes:category text="Arts"><itunes:category text="Books"/></itunes:category><itunes:type>serial</itunes:type>
<itunes:owner><itunes:name>n</itunes:name><itunes:email>e</itunes:email></itunes:owner>
<itunes:keywords>k</itunes:keywords><itunes:image href="h"/>
<itunes:new-feed-url>x</itunes:new-feed-url><itunes:block>no</itunes:block>
<podcast:block id="i">no</podcast:block>
<atom:link href="h" rel="self" type="application/rss+xml"/>
<podcast:image href="h" alt="a" aspect-ratio="1/1" width="1" height="1" type="image/png" purpose="artwork"/>
<podcast:person role="r" group="g" img="i" href="h" npub="n" feedGuid="p" feedUrl="https://example.org/person.xml">N</podcast:person>
<podcast:funding url="u">F</podcast:funding>
<podcast:txt purpose="p">T</podcast:txt>
<podcast:license url="u">MIT</podcast:license>
<podcast:publisher><podcast:remoteItem feedGuid="g" feedUrl="u" itemGuid="i" medium="m" title="t" rel="r" role="singer" group="music"/></podcast:publisher>
<podcast:podroll><podcast:remoteItem feedGuid="g"/></podcast:podroll>
<podcast:remoteItem feedGuid="g"/>
<podcast:value type="lightning" method="keysend" suggested="0.1">
<podcast:valueRecipient name="n" type="node" address="a" split="1" customKey="k" customValue="v" fee="false"/>
<podcast:valueTimeSplit startTime="1" duration="2" remoteStartTime="3" remotePercentage="4">
<podcast:remoteItem feedGuid="g"/><podcast:valueRecipient name="n"/>
</podcast:valueTimeSplit>
</podcast:value>
<item>
@@ITEM@@</item>
<podcast:liveItem status="live" start="s" end="e">
@@ITEM@@<podcast:liveValue uri="u" protocol="p"/>
<podcast:contentLink href="h">C</podcast:contentLink>
</podcast:liveItem>
</channel>
</rss>
"#;

    /// The elements of an item. A live item has the same elements.
    const ITEM_BODY: &str = r#"<title>t</title><description>d</description><guid>g</guid>
<enclosure url="u" length="1" type="audio/mpeg"/>
<podcast:alternateEnclosure type="audio/flac" length="1" bitrate="1" title="t" rel="r" default="true"><podcast:source uri="u" contentType="c"/></podcast:alternateEnclosure>
<pubDate>Fri, 6 Feb 2026 09:54:10 +0000</pubDate><itunes:duration>60</itunes:duration>
<itunes:explicit>no</itunes:explicit><podcast:season name="s">1</podcast:season>
<podcast:episode>1</podcast:episode><itunes:episode>1</itunes:episode><itunes:image href="h"/>
<podcast:image href="h"/><podcast:person>P</podcast:person><podcast:funding url="u">F</podcast:funding>
<podcast:transcript url="u" type="t" language="en" rel="r"/><podcast:txt>T</podcast:txt>
<podcast:license>L</podcast:license>
<podcast:value type="lightning"><podcast:valueRecipient name="n"/><podcast:valueTimeSplit startTime="1"><podcast:remoteItem feedGuid="g"/><podcast:valueRecipient name="n"/></podcast:valueTimeSplit></podcast:value>
"#;

    fn full() -> String {
        FULL.replace("@@ITEM@@", ITEM_BODY)
    }

    /// Fail when a key of the model is not in the table, or the other way.
    fn assert_table(table: Table, value: &Value, context: &str) {
        let Some(map) = value.as_object() else {
            panic!("{context}: the model value is not an object");
        };
        for key in map.keys() {
            assert!(
                table.iter().any(|field| field.key == key),
                "ADR 0114 item 5: the model key {context}{key} has no element in the table of \
                 review.rs. Add the element that Feed::read reads it from."
            );
        }
        for field in table {
            let Some(inner) = map.get(field.key) else {
                panic!(
                    "ADR 0114 item 5: the table of review.rs has the key {context}{} and the \
                     model has not. Remove the key from the table.",
                    field.key
                );
            };
            let context = format!("{context}{}.", field.key);
            match &field.via {
                Via::Object(_, _, sub) | Via::Within(sub) => {
                    assert_table(sub, inner, &context);
                }
                Via::List(_, _, sub) => {
                    let entries = inner.as_array().expect("a list is an array");
                    assert!(
                        !entries.is_empty(),
                        "the sample feed has no entry in {context}"
                    );
                    for entry in entries {
                        assert_table(sub, entry, &context);
                    }
                }
                _ => {}
            }
        }
    }

    #[test]
    fn the_table_has_each_key_of_a_model_with_each_field_set() {
        let doc = Document::parse(&full()).unwrap();
        let feed = Feed::read(&doc).unwrap();
        let json = model_json(&feed).unwrap();
        assert_table(FEED, &json, "");
    }

    #[test]
    fn a_change_of_each_leaf_of_the_sample_has_a_place_in_both_files() {
        // The sample feed with a changed title in the item and the live
        // item covers the lines of those elements.
        let base = full();
        let draft = base
            .replacen(
                "<title>t</title><description>d</description><guid>g</guid>",
                "<title>T2</title><description>d</description><guid>g</guid>",
                1,
            )
            .replace(
                "<podcast:liveItem status=\"live\"",
                "<podcast:liveItem status=\"ended\"",
            );
        let review = run(&base, &draft);
        assert_eq!(review.uncovered, 0, "{:?}", review.fields);
        let kinds: Vec<_> = review.fields.iter().map(|g| g.kind).collect();
        assert_eq!(kinds, [GroupKind::Track, GroupKind::Live]);
        assert_eq!(review.fields[1].changes[0].path, "status");
    }
}

/// One missing file row in Review (ADR 0352 item 6).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct MissingFileRow {
    /// The level of the row.
    pub level: crate::feed_check::FindingLevel,
    /// The text that the core gives.
    pub text: String,
    /// The finding that opens the file sheet.
    pub finding: crate::feed_check::Finding,
}

/// Give one Review row for each missing file address.
#[must_use]
pub fn missing_file_rows<S: std::hash::BuildHasher>(
    feed: &crate::feed::Feed,
    missing: &std::collections::HashMap<String, u16, S>,
    operations: &[crate::pipeline::HostOperation],
    language: Language,
) -> Vec<MissingFileRow> {
    let mut seen = std::collections::HashSet::new();
    crate::missing_file::findings(feed, missing, language)
        .into_iter()
        .filter_map(|finding| {
            let url = finding.url.as_deref()?;
            if !seen.insert(url.to_owned()) {
                return None;
            }
            let uploads = operations.iter().any(|operation| {
                matches!(
                    operation.kind,
                    crate::pipeline::OperationKind::Upload | crate::pipeline::OperationKind::Copy
                ) && !operation.waiting
                    && operation.url.as_deref() == Some(url)
            });
            Some(MissingFileRow {
                level: if uploads {
                    crate::feed_check::FindingLevel::Notice
                } else {
                    crate::feed_check::FindingLevel::Warning
                },
                text: if uploads {
                    let url = [("url", text::Value::Text(url))];
                    text::text(language, "review-file-uploads", &url)
                } else {
                    let url = [("url", text::Value::Text(url))];
                    text::text(language, "review-file-missing", &url)
                },
                finding,
            })
        })
        .collect()
}

/// A Warning for a file address that Music Index still has
#[derive(Debug, Clone, serde::Serialize)]
pub struct FileMoveRow {
    /// The old file address.
    pub old: String,
    /// The level of the row.
    pub level: crate::feed_check::FindingLevel,
    /// The text from ADR 0352 item 29.
    pub text: String,
}

/// Give the warnings for old addresses in the hosted base XML
///
/// # Errors
/// Gives an error when the collection or the base XML cannot be read.
pub fn file_move_rows(
    collection: &crate::collection::Collection,
    hosts: &crate::inventory::Hosts,
    id: crate::collection::FeedId,
    net: Option<&crate::feed_reads::NetworkFacts>,
    language: Language,
) -> Result<Vec<FileMoveRow>, crate::pipeline::PipelineError> {
    let Some(draft) = collection.draft(id)? else {
        return Ok(Vec::new());
    };
    if draft.base_xml.is_empty() {
        return Ok(Vec::new());
    }
    let document = crate::xml::Document::parse_bytes(&draft.base_xml)?;
    let base = crate::feed::Feed::read(&document)?;
    if !net
        .and_then(|net| net.index.as_ref())
        .is_some_and(|(guid, facts)| {
            facts.held && base.podcast_guid.as_deref() == Some(guid.as_str())
        })
    {
        return Ok(Vec::new());
    }
    let addresses = crate::pipeline::feed_addresses(&base);
    let mut rows = Vec::new();
    for operation in collection.draft_operations(id)? {
        if operation.kind != crate::collection::DraftOperationKind::Hold {
            continue;
        }
        if let Some(old) = hosts
            .get(operation.connector_id)?
            .public_url(&operation.path)
            && addresses.iter().any(|address| *address == old)
        {
            rows.push(FileMoveRow {
                old,
                level: crate::feed_check::FindingLevel::Warning,
                text: text::text(language, "review-file-at-old-address", &[]),
            });
        }
    }
    Ok(rows)
}
