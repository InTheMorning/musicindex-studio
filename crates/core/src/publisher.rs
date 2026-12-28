//! Publisher feeds and their links to releases (ADR 0303). A release is an
//! album or a playlist (ADR 0086).
//!
//! A link is a `podcast:remoteItem` in the draft of each of its two feeds.
//! The publisher feed lists the release in its channel. The release names
//! the publisher feed in `podcast:publisher`. The functions here change the
//! drafts through [`pipeline::edit_draft`]. They never start a draft. The
//! caller starts each draft before the call.

use musicindex_language::Language;
use musicindex_publisher::roles::{KnownRole, agreed_values_label, rel_set};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fmt;

use crate::collection::{
    Collection, CollectionError, FeedId, FeedRow, PublisherRole, PublisherRoles,
    inferred_roles_with, rel_of, roles_from_rel,
};
use crate::feed::{Entry, Feed, Publisher, RemoteItem};
use crate::library::Library;
use crate::pipeline::{self, PipelineError};
use crate::text::{self, Message, Value, Words};

mod credits;
pub use credits::{
    ArtistReleases, MUSIC_INDEX_RELEASE_LIMIT, MusicIndexRelease, ReleaseCredits, ReleasePage,
    add_releases_to_artist, artist_release_drafts, clear_release_alias, release_credit_drafts,
    release_credits, releases_without_artist, remove_other_pages, set_release_page,
    verify_music_index_releases, written_release_publisher,
};

mod page_change;
pub use page_change::{
    CatalogPlaceChange, CatalogPlaceParts, PageAction, PageChangePreview, PageChangeRequest,
    PageChangeResult, artist_page, catalog_place, catalog_place_parts, change_page,
    gather_pages_with_drafts, has_catalog_place, page_change_selection, page_change_with_drafts,
};

/// The side of the linked feed (ADR 0251 item 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkSide {
    /// The linked feed is a page (ADR 0251 item 2).
    Page,
    /// The linked feed is a release (ADR 0251 item 2).
    Release,
}

/// The change to a link (ADR 0251 item 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkChange {
    /// The draft adds the link (ADR 0251 item 3).
    Added,
    /// The draft removes the link (ADR 0251 item 3).
    Removed,
    /// The draft changes the role of an existing link (ADR 0369 item 19).
    RoleChanged,
}

/// A feed whose link changes when `feed` is written (ADR 0251 item 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ChangedLink {
    /// The ID of the linked feed (ADR 0251 item 2).
    pub feed: FeedId,
    /// The side of the linked feed (ADR 0251 item 2).
    pub side: LinkSide,
    /// The change to the link (ADR 0251 item 3).
    pub change: LinkChange,
}

/// Find drafted feeds whose link to `id` differs from the written copy.
///
/// # Errors
///
/// Gives a [`PublisherError`] when the collection or a draft cannot be read.
pub fn changed_links(
    collection: &Collection,
    library: Option<&Library>,
    id: FeedId,
) -> Result<Vec<ChangedLink>, PublisherError> {
    let target_row = collection.feed(id)?;
    let Some(target_medium) = target_row.medium.as_deref() else {
        return Ok(Vec::new());
    };
    let page_target = target_medium == "publisher";
    if !page_target && !is_release(Some(target_medium)) {
        return Ok(Vec::new());
    }
    let target = party(collection, &target_row)?;
    let mut changed = Vec::new();
    for row in collection.feeds()? {
        if row.id == id || collection.draft(row.id)?.is_none() {
            continue;
        }
        let is_page = row.medium.as_deref() == Some("publisher");
        if page_target && !is_release(row.medium.as_deref()) {
            continue;
        }
        if !page_target && !is_page {
            continue;
        }
        let draft = pipeline::draft_model(collection, row.id)?.0;
        let draft_link = if page_target {
            draft
                .publisher
                .iter()
                .flat_map(|publisher| &publisher.remote_items)
                .find(|item| names(&item.value, &target))
                .map(|item| item.rel.clone())
        } else {
            draft
                .remote_items
                .iter()
                .find(|item| names(&item.value, &target))
                .map(|item| item.rel.clone())
        };
        let written_link = pipeline::written_copy(collection, library, &row).and_then(|feed| {
            if page_target {
                feed.publisher
                    .iter()
                    .flat_map(|publisher| &publisher.remote_items)
                    .find(|item| names(&item.value, &target))
                    .map(|item| item.rel.clone())
            } else {
                feed.remote_items
                    .iter()
                    .find(|item| names(&item.value, &target))
                    .map(|item| item.rel.clone())
            }
        });
        if draft_link != written_link {
            changed.push(ChangedLink {
                feed: row.id,
                side: if page_target {
                    LinkSide::Release
                } else {
                    LinkSide::Page
                },
                change: match (written_link, draft_link) {
                    (Some(_), Some(_)) => LinkChange::RoleChanged,
                    (None, _) => LinkChange::Added,
                    (_, None) => LinkChange::Removed,
                },
            });
        }
    }
    Ok(changed)
}

/// The media of a release: an album and a playlist (ADR 0086 item 1).
const RELEASE_MEDIA: [&str; 2] = ["music", "musicL"];

/// True when a medium is the medium of a release.
#[must_use]
pub fn is_release(medium: Option<&str>) -> bool {
    medium.is_some_and(|medium| {
        RELEASE_MEDIA
            .iter()
            .any(|value| value.eq_ignore_ascii_case(medium))
    })
}

/// True when a hosted feed gives this feed GUID. Music Index and the feed can
/// write one GUID with different letter cases.
pub(crate) fn has_podcast_guid(feed: &Feed, guid: &str) -> bool {
    feed.podcast_guid
        .as_deref()
        .is_some_and(|own| own.eq_ignore_ascii_case(guid))
}

/// True when a hosted feed is a music release that a page can list from its
/// public file (ADR 0356 item 8, ADR 0383 item 151).
pub(crate) fn has_music_medium(feed: &Feed) -> bool {
    is_release(feed.medium.as_deref())
}

/// The kind of a [`PublisherError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PublisherErrorKind {
    /// The page action or its selection is not available (ADR 0254 items 23 and 26).
    InvalidAction,
    /// The first feed is not a publisher feed.
    NotPublisher,
    /// The second feed is not an album or a playlist.
    NotRelease,
    /// A feed has no connector, so Studio cannot write it.
    ReadOnly,
    /// The publisher feed has no recorded role, and its items give no role.
    NoRole,
    /// A draft has no `podcast:guid`.
    NoGuid,
    /// A release already has a page for this role.
    RoleTaken,
    /// A selected release of Music Index cannot go on the page. The message
    /// names the release and gives the step (ADR 0383 item 151).
    MusicIndexRelease,
    /// The publisher and release drafts do not contain the same link.
    NotLinked,
    /// A draft or the collection failed. See [`PublisherError::pipeline`].
    Pipeline,
}

/// An error from the publisher functions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublisherError {
    kind: PublisherErrorKind,
    message: Message,
    pipeline: Option<Box<PipelineError>>,
    read_only_feeds: Option<Box<[ReadOnlyFeed]>>,
    detail: Option<Box<str>>,
}

/// A feed that Studio cannot write because it has no connector.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ReadOnlyFeed {
    /// The feed ID.
    pub id: i64,
    /// The recorded feed title.
    pub title: Option<String>,
}

impl PublisherError {
    fn new(kind: PublisherErrorKind, message: impl Into<Message>) -> Self {
        Self {
            kind,
            message: message.into(),
            pipeline: None,
            read_only_feeds: None,
            detail: None,
        }
    }

    /// The feeds that Studio cannot write because they have no connector.
    #[must_use]
    pub fn read_only_feeds(&self) -> Option<&[ReadOnlyFeed]> {
        self.read_only_feeds.as_deref()
    }

    /// The technical cause below the message, when the core has one.
    #[must_use]
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }

    /// The message, with the text that the UI shows when it has one.
    #[must_use]
    pub fn message(&self) -> Message {
        self.message.clone()
    }

    /// The kind of the error.
    #[must_use]
    pub fn kind(&self) -> PublisherErrorKind {
        self.kind
    }

    /// The wrapped pipeline error. It is present for the kind
    /// [`PublisherErrorKind::Pipeline`].
    #[must_use]
    pub fn pipeline(&self) -> Option<&PipelineError> {
        self.pipeline.as_deref()
    }
}

impl fmt::Display for PublisherError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message.fmt(f)
    }
}

impl std::error::Error for PublisherError {}

impl From<PipelineError> for PublisherError {
    fn from(error: PipelineError) -> Self {
        Self {
            kind: PublisherErrorKind::Pipeline,
            message: error.message(),
            pipeline: Some(Box::new(error)),
            read_only_feeds: None,
            detail: None,
        }
    }
}

impl From<CollectionError> for PublisherError {
    fn from(error: CollectionError) -> Self {
        PipelineError::from(error).into()
    }
}

/// The roles of a publisher feed for a change of a link. Confirmed roles
/// come first. Studio then takes the roles that the draft gives, and
/// confirms them (ADR 0303 item 4, ADR 0082 items 4 and 5).
///
/// # Errors
///
/// Gives [`PublisherErrorKind::NotPublisher`] when the feed is not a
/// publisher feed, and [`PublisherErrorKind::NoRole`] when neither the
/// record nor the draft gives a role.
pub fn roles(
    collection: &Collection,
    publisher: FeedId,
) -> Result<Vec<PublisherRole>, PublisherError> {
    Ok(role_set(collection, publisher)?.known)
}

fn role_set(collection: &Collection, publisher: FeedId) -> Result<PublisherRoles, PublisherError> {
    let row = check_publisher(collection, publisher)?;
    let stored = row.role_set();
    if row.roles_confirmed && !stored.is_empty() {
        return Ok(stored);
    }
    let (feed, _) = pipeline::draft_model(collection, publisher)?;
    let releases = release_parties(collection)?;
    let mut roles = inferred_roles_with(&feed, |item| release_medium(item, &releases).is_some());
    if roles.is_empty() {
        roles = stored;
    }
    if roles.is_empty() {
        return Err(PublisherError::new(
            PublisherErrorKind::NoRole,
            format!(
                "feed {} has no role, and its music items give none; select a role first",
                publisher.0
            ),
        ));
    }
    collection.set_publisher_role_set(publisher, &roles.known, &roles.other, true)?;
    Ok(roles)
}

/// Normalize a typed role set (ADR 0358).
///
/// # Errors
/// Gives `NoRole` for an empty set or a role that contains a comma.
pub fn typed_roles(
    known: &[PublisherRole],
    other: &[String],
) -> Result<PublisherRoles, PublisherError> {
    if other.iter().any(|role| role.contains(',')) {
        return Err(PublisherError::new(
            PublisherErrorKind::NoRole,
            "Put each role in a separate list entry.",
        ));
    }
    let roles =
        PublisherRoles::from_words(known.iter().map(|role| role.as_str().to_owned()).chain(
            other.iter().filter_map(|role| {
                let word = role
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .to_lowercase();
                (!word.is_empty()).then_some(word)
            }),
        ));
    if roles.is_empty() {
        return Err(PublisherError::new(
            PublisherErrorKind::NoRole,
            "Select one or more roles.",
        ));
    }
    Ok(roles)
}

/// Give the label and dot of a role set.
#[must_use]
pub fn role_kind(roles: &PublisherRoles, language: Language) -> Option<(&'static str, String)> {
    if roles.is_empty() {
        return None;
    }
    let label = agreed_values_label(&roles.words().collect::<Vec<_>>(), language);
    Some((label.dot.token(), label.text))
}

/// Give the screen word of one role.
#[must_use]
pub fn role_label(role: &str, language: Language) -> String {
    agreed_values_label(&[role], language).text
}

/// The albums and the playlists that the draft of a publisher feed links
/// to.
///
/// # Errors
///
/// Gives a [`PublisherError`] when the publisher draft is missing, or when
/// the collection fails.
pub fn linked_releases(
    collection: &Collection,
    publisher: FeedId,
) -> Result<Vec<FeedId>, PublisherError> {
    let (publisher_feed, _) = pipeline::draft_model(collection, publisher)?;
    let releases = release_parties(collection)?;
    let mut linked = Vec::new();
    for (row, release) in &releases {
        if row.connector_id.is_none() {
            continue;
        }
        let is_linked = publisher_feed.remote_items.iter().any(|item| {
            release_medium(&item.value, &releases).is_some() && names(&item.value, release)
        });
        if is_linked {
            linked.push(row.id);
        }
    }
    Ok(linked)
}

/// Each publisher feed that links to `release`, for the line in the sheet
/// of a delete (ADR 0131 item 13). The function reads the draft of a
/// publisher feed, or its hosted copy when it has no draft. The match is
/// the match of a link (ADR 0303 item 12).
///
/// # Errors
///
/// Gives a [`PublisherError`] when the collection fails.
pub fn publishers_linking(
    collection: &Collection,
    library: &Library,
    release: FeedId,
) -> Result<Vec<FeedId>, PublisherError> {
    let releases = release_parties(collection)?;
    let target = party(collection, &collection.feed(release)?)?;
    let mut linking = Vec::new();
    for row in collection.feeds()? {
        if row.medium.as_deref() != Some("publisher") || row.id == release {
            continue;
        }
        let feed = if collection.draft(row.id)?.is_some() {
            Some(pipeline::draft_model(collection, row.id)?.0)
        } else {
            pipeline::hosted_copy(library, &row)
        };
        if feed.is_some_and(|feed| {
            feed.remote_items.iter().any(|item| {
                release_medium(&item.value, &releases).is_some() && names(&item.value, &target)
            })
        }) {
            linking.push(row.id);
        }
    }
    Ok(linking)
}

/// Link a publisher feed and a release. Each draft gets its `remoteItem`
/// (ADR 0303 items 6 and 7). An existing link changes in place. A new link
/// on the page goes before its other release entries (ADR 0263 item 15).
///
/// # Errors
///
/// Gives [`PublisherErrorKind::NotPublisher`] or
/// [`PublisherErrorKind::NotRelease`] for a feed of the wrong medium.
/// [`PublisherErrorKind::ReadOnly`] means a release has no connector, or a page has no connected or selected draft host.
/// Gives [`PublisherErrorKind::NoGuid`] for a feed that cannot be named.
/// Gives [`PublisherErrorKind::NoRole`] when the publisher feed has no role.
///
/// Each draft is changed only after the checks. A feed with a placeholder GUID has
/// no public address, so its link has the placeholder GUID and no `feedUrl`
/// (ADR 0122 item 5).
pub fn link(
    collection: &Collection,
    publisher: FeedId,
    release: FeedId,
    link_roles: Option<&[PublisherRole]>,
) -> Result<(), PublisherError> {
    let publisher_row = check_publisher(collection, publisher)?;
    let release_row = check_release(collection, release)?;
    check_page_connector(collection, &publisher_row)?;
    check_connector(&release_row)?;
    let publisher_party = party(collection, &publisher_row)?;
    let release_party = party(collection, &release_row)?;
    check_named(&publisher_party, "publisher")?;
    check_named(&release_party, "release")?;
    let feed_roles = roles(collection, publisher)?;
    let selected = selected_link_roles(link_roles, &feed_roles)?;
    check_role_available(collection, release, Some(publisher), &selected)?;
    let rel = rel_of(&selected);

    // The channel item has the medium of the release (ADR 0086 item 2).
    let channel_link = RemoteItem {
        medium: release_row.medium.clone(),
        feed_guid: release_party.guid.clone(),
        feed_url: release_party.url.clone(),
        title: release_party.title.clone(),
        rel: nonempty_rel(rel.clone()),
        ..RemoteItem::default()
    };
    let publisher_base = pipeline::draft_base_model(collection, publisher)?;
    pipeline::edit_draft(collection, publisher, |feed| {
        upsert(
            &mut feed.remote_items,
            publisher_base
                .as_ref()
                .map_or(&[], |base| &base.remote_items),
            &release_party,
            channel_link,
            NewLink::BeforeReleases,
        );
    })?;

    let publisher_link = RemoteItem {
        medium: Some("publisher".to_owned()),
        feed_guid: publisher_party.guid.clone(),
        feed_url: publisher_party.url.clone(),
        title: publisher_party.title.clone(),
        rel: nonempty_rel(rel.clone()),
        ..RemoteItem::default()
    };
    let release_base = pipeline::draft_base_model(collection, release)?;
    pipeline::edit_draft(collection, release, |feed| {
        let links = feed.publisher.get_or_insert_with(Publisher::default);
        upsert(
            &mut links.remote_items,
            release_base
                .as_ref()
                .and_then(|base| base.publisher.as_ref())
                .map_or(&[], |base| &base.remote_items),
            &publisher_party,
            publisher_link,
            NewLink::Last,
        );
        sort_publisher_links(links);
    })?;
    Ok(())
}

/// A collection feed or a verified public feed for a page link.
#[derive(Debug, Clone)]
pub enum PageRelease {
    /// A release of the collection.
    Collection(FeedId),
    /// A release verified in its public feed.
    Remote(RemoteItem),
}

impl From<FeedId> for PageRelease {
    fn from(id: FeedId) -> Self {
        Self::Collection(id)
    }
}

impl From<RemoteItem> for PageRelease {
    fn from(item: RemoteItem) -> Self {
        Self::Remote(item)
    }
}

/// Add a release to a publisher page without changing the release draft.
///
/// # Errors
///
/// Gives a [`PublisherError`] when either feed has invalid data or the page draft fails.
pub fn list_on_page(
    collection: &Collection,
    publisher: FeedId,
    release: impl Into<PageRelease>,
    link_roles: Option<&[PublisherRole]>,
) -> Result<(), PublisherError> {
    let publisher_row = check_publisher(collection, publisher)?;
    let (release_medium, release_party) = match release.into() {
        PageRelease::Collection(id) => {
            let row = check_release(collection, id)?;
            (row.medium.clone(), party(collection, &row)?)
        }
        PageRelease::Remote(item) => {
            if !is_release(item.medium.as_deref()) {
                return Err(PublisherError::new(
                    PublisherErrorKind::NotRelease,
                    text::message("error-other-not-release", &[]),
                ));
            }
            (
                item.medium,
                Party {
                    guid: item.feed_guid,
                    url: item.feed_url,
                    title: item.title,
                },
            )
        }
    };
    check_page_connector(collection, &publisher_row)?;
    let publisher_party = party(collection, &publisher_row)?;
    check_named(&publisher_party, "publisher")?;
    check_named(&release_party, "release")?;
    let feed_roles = roles(collection, publisher)?;
    let selected = selected_link_roles(link_roles, &feed_roles)?;
    let rel = rel_of(&selected);
    let link = RemoteItem {
        medium: release_medium,
        feed_guid: release_party.guid.clone(),
        feed_url: release_party.url.clone(),
        title: release_party.title.clone(),
        rel: nonempty_rel(rel),
        ..RemoteItem::default()
    };
    let publisher_base = pipeline::draft_base_model(collection, publisher)?;
    pipeline::edit_draft(collection, publisher, |feed| {
        upsert(
            &mut feed.remote_items,
            publisher_base
                .as_ref()
                .map_or(&[], |base| &base.remote_items),
            &release_party,
            link,
            NewLink::BeforeReleases,
        );
    })?;
    Ok(())
}

/// Add only the release side of the link to a release draft.
///
/// # Errors
///
/// Gives a [`PublisherError`] for a role conflict, invalid identity, or draft error.
pub fn name_on_release(
    collection: &Collection,
    release: FeedId,
    page: &RemoteItem,
    requested: &[PublisherRole],
) -> Result<(), PublisherError> {
    let row = check_release(collection, release)?;
    check_connector(&row)?;
    let target = Party {
        guid: page.feed_guid.clone(),
        url: page.feed_url.clone(),
        title: page.title.clone(),
    };
    check_named(&target, "page")?;
    let (feed, _) = pipeline::draft_model(collection, release)?;
    if let Some(message) = role_conflict(collection, &feed, Some(&target), requested)? {
        return Err(PublisherError::new(PublisherErrorKind::RoleTaken, message));
    }
    let base = pipeline::draft_base_model(collection, release)?;
    let mut link = page.clone();
    link.medium = Some("publisher".into());
    link.rel = nonempty_rel(rel_of(requested));
    pipeline::edit_draft(collection, release, |feed| {
        let links = feed.publisher.get_or_insert_with(Publisher::default);
        upsert(
            &mut links.remote_items,
            base.as_ref()
                .and_then(|base| base.publisher.as_ref())
                .map_or(&[], |base| &base.remote_items),
            &target,
            link,
            NewLink::Last,
        );
        sort_publisher_links(links);
    })?;
    Ok(())
}

/// The word of a role inside a sentence: the screen word of the shared crate
/// in lower case.
pub(crate) fn role_word(role: PublisherRole, language: Language) -> String {
    KnownRole::from_word(role.as_str()).map_or_else(
        || role.as_str().to_owned(),
        |known| known.screen_word(language).to_lowercase(),
    )
}

/// Name an existing page that prevents a remote link, in `language`.
///
/// # Errors
///
/// Gives a [`PublisherError`] when the collection cannot be read.
pub fn remote_role_conflict(
    collection: &Collection,
    feed: &Feed,
    page: &RemoteItem,
    requested: &[PublisherRole],
    language: Language,
) -> Result<Option<String>, PublisherError> {
    let target = Party {
        guid: page.feed_guid.clone(),
        url: page.feed_url.clone(),
        title: page.title.clone(),
    };
    Ok(role_conflict(collection, feed, Some(&target), requested)?
        .and_then(|message| message.shown(language)))
}

fn selected_link_roles(
    requested: Option<&[PublisherRole]>,
    feed_roles: &[PublisherRole],
) -> Result<Vec<PublisherRole>, PublisherError> {
    let level_roles = [
        PublisherRole::Hosting,
        PublisherRole::Label,
        PublisherRole::Curator,
        PublisherRole::Artist,
    ];
    let selected = requested.map_or_else(
        || {
            level_roles
                .into_iter()
                .filter(|role| feed_roles.contains(role))
                .collect::<Vec<_>>()
        },
        <[PublisherRole]>::to_vec,
    );
    if selected.iter().any(|role| !feed_roles.contains(role)) {
        return Err(PublisherError::new(
            PublisherErrorKind::NoRole,
            "a link role is not in the roles of the publisher feed",
        ));
    }
    Ok(PublisherRole::ALL
        .into_iter()
        .filter(|role| selected.contains(role))
        .collect())
}

/// Remove the link between a publisher feed and a release from both
/// drafts. A `podcast:publisher` with no item goes out of the release
/// draft. A draft with no matching item is not changed.
///
/// # Errors
///
/// Gives a [`PublisherError`] when a draft is missing or the collection
/// fails.
pub fn unlink(
    collection: &Collection,
    publisher: FeedId,
    release: FeedId,
) -> Result<(), PublisherError> {
    let publisher_party = party(collection, &collection.feed(publisher)?)?;
    let release_party = party(collection, &collection.feed(release)?)?;

    let (publisher_feed, _) = pipeline::draft_model(collection, publisher)?;
    if publisher_feed
        .remote_items
        .iter()
        .any(|item| names(&item.value, &release_party))
    {
        pipeline::edit_draft(collection, publisher, |feed| {
            feed.remote_items
                .retain(|item| !names(&item.value, &release_party));
        })?;
    }

    let (release_feed, _) = pipeline::draft_model(collection, release)?;
    let has_link = release_feed.publisher.as_ref().is_some_and(|links| {
        links
            .remote_items
            .iter()
            .any(|item| names(&item.value, &publisher_party))
    });
    if has_link {
        pipeline::edit_draft(collection, release, |feed| {
            if let Some(links) = feed.publisher.as_mut() {
                links
                    .remote_items
                    .retain(|item| !names(&item.value, &publisher_party));
                if links.remote_items.is_empty() {
                    feed.publisher = None;
                } else {
                    sort_publisher_links(links);
                }
            }
        })?;
    }
    Ok(())
}

/// Record and confirm the roles of a publisher feed. The `rel` of each
/// release item of its draft changes, and so does the `rel` of its link in
/// each linked release (ADR 0303 item 11, ADR 0082 item 8).
/// The result names each role and release that keeps its other page.
///
/// # Errors
///
/// Gives [`PublisherErrorKind::NotPublisher`] when the feed is not a
/// publisher feed, [`PublisherErrorKind::NoRole`] when `roles` is empty,
/// and a [`PublisherError`] when a draft is missing.
pub fn set_roles(
    collection: &Collection,
    publisher: FeedId,
    known: &[PublisherRole],
    other: Option<&[String]>,
) -> Result<Vec<(PublisherRole, FeedId)>, PublisherError> {
    let row = check_publisher(collection, publisher)?;
    let old = row.role_set();
    let new = typed_roles(known, other.unwrap_or(&old.other))?;
    let publisher_party = party(collection, &row)?;
    let releases = release_parties(collection)?;
    let linked = linked_releases(collection, publisher)?;
    let mut kept = Vec::new();
    for release in &linked {
        let (feed, _) = pipeline::draft_model(collection, *release)?;
        let Some(links) = feed.publisher.as_ref() else {
            continue;
        };
        for role in [
            PublisherRole::Artist,
            PublisherRole::Label,
            PublisherRole::Hosting,
        ] {
            if !old.known.contains(&role)
                && new.known.contains(&role)
                && links.remote_items.iter().any(|item| {
                    !names(&item.value, &publisher_party)
                        && roles_from_rel(item.value.rel.as_deref().unwrap_or_default())
                            .contains(&role)
                })
            {
                kept.push((role, *release));
            }
        }
    }
    collection.set_publisher_role_set(publisher, &new.known, &new.other, true)?;
    // Each side of a link keeps its own values and gets the same change
    // (ADR 0358 item 10, ADR 0257 item 10a).
    pipeline::edit_draft(collection, publisher, |feed| {
        for item in &mut feed.remote_items {
            if let Some(medium) = release_medium(&item.value, &releases) {
                let release = releases
                    .iter()
                    .find(|(_, party)| names(&item.value, party))
                    .map(|(row, _)| row.id);
                let kept_roles: Vec<_> = kept
                    .iter()
                    .filter(|(_, id)| Some(*id) == release)
                    .map(|(role, _)| *role)
                    .collect();
                let words = rel_set(item.rel.as_deref().unwrap_or_default());
                item.rel = change_rel_roles(words, &old, &new, &kept_roles);
                if item.medium.is_none() {
                    item.medium = Some(medium);
                }
            }
        }
    })?;
    for release in linked {
        pipeline::edit_draft(collection, release, |feed| {
            if let Some(links) = feed.publisher.as_mut() {
                for item in &mut links.remote_items {
                    if names(&item.value, &publisher_party) {
                        let kept_roles: Vec<_> = kept
                            .iter()
                            .filter(|(_, id)| *id == release)
                            .map(|(role, _)| *role)
                            .collect();
                        let words = rel_set(item.rel.as_deref().unwrap_or_default());
                        item.rel = change_rel_roles(words, &old, &new, &kept_roles);
                    }
                }
                sort_publisher_links(links);
            }
        })?;
    }
    Ok(kept)
}

/// Give `None` when a `rel` value has no words, so a link writes no empty
/// `rel` attribute.
fn nonempty_rel(rel: String) -> Option<String> {
    (!rel.is_empty()).then_some(rel)
}

/// Refuse a link that gives a release a second page of the role artist,
/// label or hosting (ADR 0257 item 10). `publisher` is the page of the new
/// link, or `None` for a page that does not exist yet. A link of that page
/// itself does not count. A route calls this before it makes a new page, so
/// a refusal changes nothing.
///
/// # Errors
///
/// Gives `RoleTaken` with the name of the page that has the role, or an
/// error of the collection.
pub fn check_role_available(
    collection: &Collection,
    release: FeedId,
    publisher: Option<FeedId>,
    requested: &[PublisherRole],
) -> Result<(), PublisherError> {
    let publisher_party = match publisher {
        Some(id) => Some(party(collection, &collection.feed(id)?)?),
        None => None,
    };
    let (feed, _) = pipeline::draft_model(collection, release)?;
    if let Some(message) = role_conflict(collection, &feed, publisher_party.as_ref(), requested)? {
        return Err(PublisherError::new(PublisherErrorKind::RoleTaken, message));
    }
    Ok(())
}

fn role_conflict(
    collection: &Collection,
    release_feed: &Feed,
    publisher_party: Option<&Party>,
    requested: &[PublisherRole],
) -> Result<Option<text::Message>, PublisherError> {
    let Some(links) = &release_feed.publisher else {
        return Ok(None);
    };
    for role in [
        PublisherRole::Artist,
        PublisherRole::Label,
        PublisherRole::Hosting,
    ] {
        if !requested.contains(&role) {
            continue;
        }
        let taken = links.remote_items.iter().find(|item| {
            roles_from_rel(item.value.rel.as_deref().unwrap_or_default()).contains(&role)
                && publisher_party.is_none_or(|own| !names(&item.value, own))
        });
        if let Some(item) = taken {
            let page = page_title(collection, &item.value)?;
            let page = Words::new(|language| {
                page.clone()
                    .unwrap_or_else(|| text::text(language, "name-outside-studio", &[]))
            });
            let release = Words::new(|language| {
                release_feed
                    .title
                    .clone()
                    .unwrap_or_else(|| text::text(language, "name-this-release", &[]))
            });
            return Ok(Some(text::message(
                "error-role-taken",
                &[
                    ("release", Value::Words(&release)),
                    ("page", Value::Words(&page)),
                    ("role", Value::Text(role.as_str())),
                ],
            )));
        }
    }
    Ok(None)
}

/// The name of the page that a link item names: the title of the item, or
/// the title of the page in the collection. A page outside Studio with no
/// title gives its address, or else `None`.
fn page_title(
    collection: &Collection,
    item: &RemoteItem,
) -> Result<Option<String>, PublisherError> {
    if let Some(title) = item.title.as_deref().filter(|title| !title.is_empty()) {
        return Ok(Some(title.to_owned()));
    }
    for row in collection.feeds()? {
        if row.medium.as_deref() != Some("publisher") {
            continue;
        }
        let page = party(collection, &row)?;
        if names(item, &page)
            && let Some(title) = page.title
        {
            return Ok(Some(title));
        }
    }
    Ok(item.feed_url.clone().or_else(|| item.feed_guid.clone()))
}

/// Take the link changes of one Catalog step out of `now` (ADR 0383 item 99).
/// `before` and `after` are the feeds from before and after the step.
///
/// A link that comes back keeps its source element. The role words of a link
/// are a set, so a role that the user added after the step stays.
pub(crate) fn undo_link_change(before: &Feed, after: &Feed, now: &mut Feed) {
    fn links(feed: &Feed) -> &[Entry<RemoteItem>] {
        feed.publisher
            .as_ref()
            .map_or(&[], |publisher| &publisher.remote_items)
    }
    now.remote_items =
        links_without_change(&before.remote_items, &after.remote_items, &now.remote_items);
    let mut result = Publisher {
        remote_items: links_without_change(links(before), links(after), links(now)),
    };
    let same = |a: &[Entry<RemoteItem>], b: &[Entry<RemoteItem>]| {
        a.iter()
            .map(|entry| &entry.value)
            .eq(b.iter().map(|entry| &entry.value))
    };
    if same(&result.remote_items, links(now)) {
        return;
    }
    if !same(&result.remote_items, links(before)) {
        sort_publisher_links(&mut result);
    }
    now.publisher = (!result.remote_items.is_empty()).then_some(result);
}

fn links_without_change(
    before: &[Entry<RemoteItem>],
    after: &[Entry<RemoteItem>],
    now: &[Entry<RemoteItem>],
) -> Vec<Entry<RemoteItem>> {
    let earlier_identities = corrected_link_identities(before, after, now);
    crate::merge::list_without_change(
        [before, after, now],
        |link| {
            let identity = link_identity(link);
            earlier_identities
                .get(&identity)
                .cloned()
                .unwrap_or(identity)
        },
        |before, after, now| {
            let mut link = now.clone();
            match (before, after) {
                (Some(before), Some(after)) => {
                    let value = &mut link.value;
                    for (field, before, after) in [
                        (&mut value.feed_guid, &before.feed_guid, &after.feed_guid),
                        (&mut value.feed_url, &before.feed_url, &after.feed_url),
                        (&mut value.medium, &before.medium, &after.medium),
                        (&mut value.title, &before.title, &after.title),
                        (&mut value.role, &before.role, &after.role),
                        (&mut value.group, &before.group, &after.group),
                    ] {
                        if field == after {
                            field.clone_from(before);
                        }
                    }
                    // A link must name a feed.
                    if value.feed_guid.is_none() && value.feed_url.is_none() {
                        value.feed_guid.clone_from(&now.feed_guid);
                    }
                    link.rel = rel_without_change(
                        before.rel.as_deref(),
                        after.rel.as_deref(),
                        now.rel.as_deref(),
                    );
                }
                // The step added the link. It stays only for a role that the
                // user added.
                (None, Some(after)) => {
                    link.rel = Some(rel_without_change(
                        None,
                        after.rel.as_deref(),
                        now.rel.as_deref(),
                    )?);
                }
                (Some(before), None) => {
                    link.rel = rel_without_change(before.rel.as_deref(), None, now.rel.as_deref());
                }
                (None, None) => {}
            }
            Some(link)
        },
        Clone::clone,
    )
}

/// The identity of a link. A `feedGuid` decides, as in `names`.
fn link_identity(link: &RemoteItem) -> String {
    let feed = match &link.feed_guid {
        Some(guid) => ("guid", Some(guid)),
        None => ("url", link.feed_url.as_ref()),
    };
    format!("{:?}", (feed, &link.item_guid))
}

/// The earlier identity of each link whose `feedGuid` a step or the user added
/// or corrected. Such a link keeps its `feedUrl`.
fn corrected_link_identities(
    before: &[Entry<RemoteItem>],
    after: &[Entry<RemoteItem>],
    now: &[Entry<RemoteItem>],
) -> HashMap<String, String> {
    let identities = |list: &[Entry<RemoteItem>]| -> HashSet<String> {
        list.iter().map(|link| link_identity(link)).collect()
    };
    let mut earlier = HashMap::new();
    for (older, newer) in [(before, after), (after, now), (before, now)] {
        let (older_ids, newer_ids) = (identities(older), identities(newer));
        for link in newer {
            let id = link_identity(link);
            if link.feed_url.is_none() || older_ids.contains(&id) || earlier.contains_key(&id) {
                continue;
            }
            let found = older
                .iter()
                .filter(|old| old.feed_url == link.feed_url && old.item_guid == link.item_guid)
                .map(|old| link_identity(old))
                .find(|old| !newer_ids.contains(old));
            if let Some(old) = found {
                let first = earlier.get(&old).cloned().unwrap_or(old);
                earlier.insert(id, first);
            }
        }
    }
    earlier
}

/// The `rel` of a link without the roles that a step added, and with the roles
/// that it removed.
fn rel_without_change(
    before: Option<&str>,
    after: Option<&str>,
    now: Option<&str>,
) -> Option<String> {
    let words = |rel: Option<&str>| rel_set(rel.unwrap_or_default());
    if words(before) == words(after) || words(now) == words(before) {
        return now.map(str::to_owned);
    }
    if words(now) == words(after) {
        return before.map(str::to_owned);
    }
    change_rel_roles(
        words(now),
        &PublisherRoles::from_words(words(after)),
        &PublisherRoles::from_words(words(before)),
        &[],
    )
}

fn sort_publisher_links(publisher: &mut Publisher) {
    publisher.remote_items.sort_by_key(|item| {
        let roles = roles_from_rel(item.value.rel.as_deref().unwrap_or_default());
        [
            PublisherRole::Hosting,
            PublisherRole::Label,
            PublisherRole::Artist,
        ]
        .into_iter()
        .position(|role| roles.contains(&role))
        .unwrap_or(3)
    });
}

/// Apply the change of the set to the roles of a link.
fn change_rel_roles(
    mut words: Vec<String>,
    old: &PublisherRoles,
    new: &PublisherRoles,
    kept: &[PublisherRole],
) -> Option<String> {
    words.retain(|word| !old.words().any(|old| old == word) || new.words().any(|new| new == word));
    words.extend(
        new.words()
            .filter(|word| {
                !old.words().any(|old| old == *word)
                    && !kept.iter().any(|role| role.as_str() == *word)
            })
            .map(str::to_owned),
    );
    let roles = PublisherRoles::from_words(words);
    nonempty_rel(rel_with_other_words(&roles.known, &roles.other))
}

/// Write the known roles first, then the other roles in alphabetical sequence.
pub(crate) fn rel_with_other_words(known: &[PublisherRole], other: &[String]) -> String {
    let mut values: Vec<_> = PublisherRole::ALL
        .into_iter()
        .filter(|role| known.contains(role))
        .map(PublisherRole::as_str)
        .collect();
    let mut other: Vec<_> = other.iter().map(String::as_str).collect();
    other.sort_unstable();
    other.dedup();
    values.extend(other);
    if values.iter().any(|value| value.contains(' ')) {
        let mut rel = values.join(", ");
        if values.len() == 1 {
            rel.push(',');
        }
        rel
    } else {
        values.join(" ")
    }
}

/// Replace the roles of one link on both drafts.
///
/// # Errors
///
/// Gives `NoRole` for an empty role list or a role outside the publisher feed.
/// Gives `NotLinked` when either draft does not contain this link.
/// Gives `RoleTaken` when a different page has a selected role (ADR 0257 item 10).
pub fn set_link_roles(
    collection: &Collection,
    publisher: FeedId,
    release: FeedId,
    known: &[PublisherRole],
    other: Option<&[String]>,
) -> Result<(), PublisherError> {
    let page = role_set(collection, publisher)?;
    let publisher_party = party(collection, &collection.feed(publisher)?)?;
    let release_party = party(collection, &collection.feed(release)?)?;
    let (publisher_feed, _) = pipeline::draft_model(collection, publisher)?;
    let (release_feed, _) = pipeline::draft_model(collection, release)?;
    let publisher_link = publisher_feed
        .remote_items
        .iter()
        .find(|item| names(&item.value, &release_party));
    let release_link = release_feed.publisher.as_ref().and_then(|links| {
        links
            .remote_items
            .iter()
            .find(|item| names(&item.value, &publisher_party))
    });
    let (Some(publisher_link), Some(release_link)) = (publisher_link, release_link) else {
        return Err(PublisherError::new(
            PublisherErrorKind::NotLinked,
            "the publisher and release drafts do not contain this link",
        ));
    };
    let previous = PublisherRoles::from_words(
        [publisher_link, release_link]
            .into_iter()
            .filter_map(|item| item.rel.as_deref())
            .flat_map(rel_set),
    );
    let selected = typed_roles(known, other.unwrap_or(&previous.other))?;
    if selected.known.iter().any(|role| !page.known.contains(role))
        || (other.is_some() && selected.other.iter().any(|role| !page.other.contains(role)))
    {
        return Err(PublisherError::new(
            PublisherErrorKind::NoRole,
            "a link role is not in the roles of the publisher feed",
        ));
    }
    check_role_available(collection, release, Some(publisher), &selected.known)?;
    let mut other_roles = selected.other;
    other_roles.extend(
        previous
            .other
            .into_iter()
            .filter(|role| !page.other.contains(role)),
    );
    write_link_roles(
        collection,
        publisher,
        release,
        &selected.known,
        &other_roles,
    )
}

/// Write the same role values to both sides of a link.
fn write_link_roles(
    collection: &Collection,
    publisher: FeedId,
    release: FeedId,
    known: &[PublisherRole],
    other: &[String],
) -> Result<(), PublisherError> {
    let publisher_party = party(collection, &collection.feed(publisher)?)?;
    let release_party = party(collection, &collection.feed(release)?)?;
    let rel = nonempty_rel(rel_with_other_words(known, other));
    pipeline::edit_draft(collection, publisher, |feed| {
        if let Some(item) = feed
            .remote_items
            .iter_mut()
            .find(|item| names(&item.value, &release_party))
        {
            item.rel.clone_from(&rel);
        }
    })?;
    pipeline::edit_draft(collection, release, |feed| {
        if let Some(links) = feed.publisher.as_mut() {
            if let Some(item) = links
                .remote_items
                .iter_mut()
                .find(|item| names(&item.value, &publisher_party))
            {
                item.rel.clone_from(&rel);
            }
            sort_publisher_links(links);
        }
    })?;
    Ok(())
}

/// The release feeds of the collection, read one time for the link checks
/// of ADR 0246 item 2.
fn release_parties(collection: &Collection) -> Result<Vec<(FeedRow, Party)>, PublisherError> {
    collection
        .feeds()?
        .into_iter()
        .filter(|row| is_release(row.medium.as_deref()))
        .map(|row| {
            let feed = party(collection, &row)?;
            Ok((row, feed))
        })
        .collect()
}

/// Give the release medium of a channel link (ADR 0246 items 1 and 2).
fn release_medium(item: &RemoteItem, releases: &[(FeedRow, Party)]) -> Option<String> {
    match item.medium.as_deref() {
        Some(medium) if is_release(Some(medium)) => Some(medium.to_owned()),
        Some(_) => None,
        None => releases
            .iter()
            .find(|(_, feed)| names(item, feed))
            .and_then(|(row, _)| row.medium.clone()),
    }
}

/// The links of one feed of the collection, for its destination (ADR 0085).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Catalog {
    /// For an artist page: releases that share no direct parent feed (ADR 0296 item 20).
    pub top_release_ids: Vec<FeedId>,
    /// For an artist page: the releases shared with each direct parent feed.
    pub release_ids_by_parent: HashMap<FeedId, Vec<FeedId>>,
    /// For a publisher feed: its releases in the collection. The releases
    /// that its channel lists come first, in that sequence. Then come the
    /// releases that only name it in `podcast:publisher`.
    pub releases: Vec<FeedId>,
    /// For a release: its publisher feeds in the collection. The feeds of
    /// its `podcast:publisher` come first, in that sequence, so the primary
    /// one is first (ADR 0303 item 9). Then come the publisher feeds that
    /// only list it.
    pub publishers: Vec<FeedId>,
    /// For a release: the roles of each link in `publishers`, in the same
    /// sequence (ADR 0266 item 7). The `rel` of the two sides of a link
    /// count together. The roles follow `PublisherRole::ALL`. A link with no
    /// `rel` on each side gives an empty list.
    pub link_roles: Vec<Vec<PublisherRole>>,
    /// For a publisher feed: the two sides of one link give its first role.
    /// Each side must give the role on the same release (ADR 0253 item 17).
    pub roles_linked: bool,
    /// For a publisher feed: the publisher feeds directly below it (ADR 0215
    /// items 1 and 2), in the sequence of the collection.
    pub children: Vec<FeedId>,
    /// For a publisher feed: the publisher feeds directly above it. A feed
    /// with none is a top feed (ADR 0215 item 3).
    pub parents: Vec<FeedId>,
}

/// A publisher feed whose direct Catalog parents change after a role edit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CatalogParentMove {
    /// The publisher feed whose direct parents change.
    pub feed: FeedId,
    /// The feed IDs removed from its parent list.
    pub no_longer_below: Vec<FeedId>,
    /// The feed IDs added to its parent list.
    pub now_below: Vec<FeedId>,
}

/// The Catalog effects of changing one page's role set (ADR 0345 items 122 and 125).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RoleMoves {
    /// The first level role before the change, if present.
    pub role_before: Option<PublisherRole>,
    /// The first level role after the change, if present.
    pub role_after: Option<PublisherRole>,
    /// The publisher feeds whose direct parent lists change.
    pub parents: Vec<CatalogParentMove>,
}

/// Compare the Catalog before and after a role change (ADR 0345 items 122 and 125).
#[must_use]
pub fn role_moves(
    before_feeds: &[(FeedRow, Option<Feed>)],
    after_feeds: &[(FeedRow, Option<Feed>)],
    before: &[Catalog],
    after: &[Catalog],
    page: FeedId,
) -> Option<RoleMoves> {
    if !before_feeds.iter().any(|(row, _)| row.id == page) {
        return None;
    }
    let first_role = |feeds: &[(FeedRow, Option<Feed>)]| {
        let roles = &feeds
            .iter()
            .find(|(row, _)| row.id == page)?
            .0
            .publisher_roles;
        let role_rank = rank(roles)?;
        PublisherRole::ALL
            .into_iter()
            .find(|role| rank(&[*role]) == Some(role_rank))
    };
    let role_before = first_role(before_feeds);
    let role_after = first_role(after_feeds);
    let parents = before_feeds
        .iter()
        .enumerate()
        .filter_map(|(i, (row, _))| {
            if row.medium.as_deref() != Some("publisher") {
                return None;
            }
            let old = &before.get(i)?.parents;
            let new_index = after_feeds
                .iter()
                .position(|(new_row, _)| new_row.id == row.id)?;
            let new = &after.get(new_index)?.parents;
            let no_longer_below = old
                .iter()
                .copied()
                .filter(|id| !new.contains(id))
                .collect::<Vec<_>>();
            let now_below = new
                .iter()
                .copied()
                .filter(|id| !old.contains(id))
                .collect::<Vec<_>>();
            (!no_longer_below.is_empty() || !now_below.is_empty()).then_some(CatalogParentMove {
                feed: row.id,
                no_longer_below,
                now_below,
            })
        })
        .collect::<Vec<_>>();
    (role_before != role_after || !parents.is_empty()).then_some(RoleMoves {
        role_before,
        role_after,
        parents,
    })
}

/// Give the rank of the first level role in the set (ADR 0253 item 15).
/// Credit roles have no rank. The role sequence follows `PublisherRole::ALL`.
#[must_use]
pub fn rank(roles: &[PublisherRole]) -> Option<u8> {
    match roles.iter().min() {
        Some(PublisherRole::Hosting) => Some(4),
        Some(PublisherRole::Label) => Some(3),
        Some(PublisherRole::Curator) => Some(2),
        Some(PublisherRole::Artist) => Some(1),
        _ => None,
    }
}

/// The catalog of each feed of the collection (ADR 0085 items 2 and 5).
/// Each feed has its row and its model: the draft, or the hosted file when
/// it has no draft. A feed with no model has no link. A link counts when
/// one of its two feeds names the other, so a link that is in one draft
/// only also counts. The result has the sequence of `feeds`.
#[must_use]
pub fn catalogs(feeds: &[(FeedRow, Option<Feed>)]) -> Vec<Catalog> {
    catalogs_with_kept(feeds, &[])
}

/// Give the catalog of each feed, including links that Studio keeps only in
/// the collection (ADR 0232 item 10).
#[must_use]
pub fn catalogs_with_kept(
    feeds: &[(FeedRow, Option<Feed>)],
    kept: &[(FeedId, FeedId)],
) -> Vec<Catalog> {
    let parties: Vec<Party> = feeds
        .iter()
        .map(|(row, model)| party_of(row, model.as_ref()))
        .collect();
    let is_publisher = |index: usize| feeds[index].0.medium.as_deref() == Some("publisher");
    let find = |item: &RemoteItem, wanted: &dyn Fn(usize) -> bool| {
        (0..feeds.len()).find(|&index| wanted(index) && names(item, &parties[index]))
    };
    let mut result = vec![Catalog::default(); feeds.len()];
    let mut listed_by: Vec<Vec<usize>> = vec![Vec::new(); feeds.len()];

    // The channel items of each publisher feed, in their sequence.
    for (publisher, (_, model)) in feeds.iter().enumerate() {
        let Some(model) = model.as_ref().filter(|_| is_publisher(publisher)) else {
            continue;
        };
        for item in &model.remote_items {
            let wanted = |index: usize| is_release(feeds[index].0.medium.as_deref());
            if let Some(release) = find(&item.value, &wanted)
                && !listed_by[release].contains(&publisher)
            {
                listed_by[release].push(publisher);
                result[publisher].releases.push(feeds[release].0.id);
            }
        }
    }
    // The `podcast:publisher` items of each release, in their sequence.
    for (release, (row, model)) in feeds.iter().enumerate() {
        if !is_release(row.medium.as_deref()) {
            continue;
        }
        let mut named = Vec::new();
        if let Some(links) = model.as_ref().and_then(|feed| feed.publisher.as_ref()) {
            for item in &links.remote_items {
                let Some(publisher) = find(&item.value, &is_publisher) else {
                    continue;
                };
                let page = &feeds[publisher].0;
                let first = page
                    .publisher_roles
                    .iter()
                    .min()
                    .map(|role| role.as_str())
                    .or_else(|| page.other_roles.first().map(String::as_str));
                let given = item.value.rel.as_deref().map(rel_set);
                let channel_gives = |role: &str| {
                    feeds[publisher].1.as_ref().is_some_and(|feed| {
                        feed.remote_items.iter().any(|item| {
                            names(&item.value, &parties[release])
                                && rel_set(item.rel.as_deref().unwrap_or_default())
                                    .iter()
                                    .any(|word| word == role)
                        })
                    })
                };
                if first.is_some_and(|role| {
                    given.is_some_and(|roles| roles.iter().any(|word| word == role))
                        && channel_gives(role)
                }) {
                    result[publisher].roles_linked = true;
                }
                if !named.contains(&publisher) {
                    named.push(publisher);
                }
            }
        }
        for &publisher in &named {
            if !listed_by[release].contains(&publisher) {
                result[publisher].releases.push(row.id);
            }
        }
        for &publisher in &listed_by[release] {
            if !named.contains(&publisher) {
                named.push(publisher);
            }
        }
        result[release].publishers = named.iter().map(|&index| feeds[index].0.id).collect();
        result[release].link_roles = named
            .iter()
            .map(|&index| link_roles(feeds, row.id, index))
            .collect();
    }
    link_levels(feeds, &mut result, kept);
    artist_release_lists(feeds, &mut result);
    result
}

fn artist_release_lists(feeds: &[(FeedRow, Option<Feed>)], result: &mut [Catalog]) {
    for (artist_index, (row, _)) in feeds.iter().enumerate() {
        if row.medium.as_deref() != Some("publisher") || rank(&row.publisher_roles) != Some(1) {
            continue;
        }
        let artist_releases = result[artist_index].releases.clone();
        let parents = result[artist_index].parents.clone();
        let mut top_release_ids = Vec::new();
        let mut release_ids_by_parent = HashMap::new();
        let mut parent_release_ids = Vec::new();
        for &parent in &parents {
            let Some(parent_index) = feeds
                .iter()
                .position(|(parent_row, _)| parent_row.id == parent)
            else {
                continue;
            };
            let shared = artist_releases
                .iter()
                .copied()
                .filter(|release| result[parent_index].releases.contains(release))
                .collect::<Vec<_>>();
            parent_release_ids.extend(shared.iter().copied());
            release_ids_by_parent.insert(parent, shared);
        }
        for release in artist_releases {
            if !parent_release_ids.contains(&release) {
                top_release_ids.push(release);
            }
        }
        result[artist_index].top_release_ids = top_release_ids;
        result[artist_index].release_ids_by_parent = release_ids_by_parent;
    }
}

/// Give the first artist title and its first parent label title for a release.
#[must_use]
pub fn release_levels(
    feeds: &[(FeedRow, Option<Feed>)],
    release: FeedId,
) -> Option<(Option<String>, Option<String>)> {
    let release_index = feeds.iter().position(|(row, _)| row.id == release)?;
    let catalog = catalogs(feeds);
    let title = |id: FeedId| {
        feeds
            .iter()
            .find(|(row, _)| row.id == id)
            .and_then(|(row, model)| {
                model
                    .as_ref()
                    .and_then(|feed| feed.title.clone())
                    .or_else(|| row.title.clone())
            })
    };
    let role = |id: FeedId, wanted: PublisherRole| {
        feeds
            .iter()
            .find(|(row, _)| row.id == id)
            .is_some_and(|(row, _)| row.publisher_roles.contains(&wanted))
    };
    let artist = catalog[release_index]
        .publishers
        .iter()
        .copied()
        .find(|id| role(*id, PublisherRole::Artist));
    let artist_title = artist.and_then(title);
    let label_title = artist.and_then(|artist_id| {
        let index = feeds.iter().position(|(row, _)| row.id == artist_id)?;
        catalog[index]
            .parents
            .iter()
            .copied()
            .find(|id| role(*id, PublisherRole::Label))
            .and_then(title)
    });
    Some((artist_title, label_title))
}

/// Set the feeds directly below and above each publisher feed (ADR 0254 item 4).
/// The first level role of each link gives its rank (ADR 0253 item 15).
fn link_levels(
    feeds: &[(FeedRow, Option<Feed>)],
    result: &mut [Catalog],
    kept: &[(FeedId, FeedId)],
) {
    let publishers: Vec<usize> = (0..feeds.len())
        .filter(|&index| feeds[index].0.medium.as_deref() == Some("publisher"))
        .collect();
    // Each pair that a shared release or a kept link connects.
    let mut connected = vec![vec![false; feeds.len()]; feeds.len()];
    for &upper in &publishers {
        for &lower in &publishers {
            connected[upper][lower] = lower != upper
                && (shared_level(feeds, result, upper, lower)
                    || (rank(&feeds[lower].0.publisher_roles).is_some_and(|lower_rank| {
                        rank(&feeds[upper].0.publisher_roles).is_some_and(|rank| rank > lower_rank)
                    }) && kept.contains(&(feeds[upper].0.id, feeds[lower].0.id))));
        }
    }
    // Two releases can connect two feeds in the two directions. Then the
    // rank of the feeds decides, and with an equal rank no feed is below.
    let feed_rank = |index: usize| rank(&feeds[index].0.publisher_roles);
    let below = |lower: usize, upper: usize| {
        connected[upper][lower] && (!connected[lower][upper] || feed_rank(upper) > feed_rank(lower))
    };
    let mut links = Vec::new();
    for &upper in &publishers {
        for &lower in &publishers {
            if !below(lower, upper) {
                continue;
            }
            let between = publishers
                .iter()
                .any(|&middle| below(middle, upper) && below(lower, middle));
            if !between {
                links.push((upper, lower));
            }
        }
    }
    for (upper, lower) in links {
        let (upper_id, lower_id) = (feeds[upper].0.id, feeds[lower].0.id);
        result[upper].children.push(lower_id);
        result[lower].parents.push(upper_id);
    }
}

/// Give the kept links that a shared release now replaces: a release of the
/// collection puts the lower feed below the upper feed (ADR 0254 item 41).
#[must_use]
pub fn replaced_kept_levels(
    feeds: &[(FeedRow, Option<Feed>)],
    kept: &[(FeedId, FeedId)],
) -> Vec<(FeedId, FeedId)> {
    let catalogs = catalogs_with_kept(feeds, kept);
    let index = |id: FeedId| feeds.iter().position(|(row, _)| row.id == id);
    kept.iter()
        .copied()
        .filter(|&(upper, lower)| match (index(upper), index(lower)) {
            (Some(upper), Some(lower)) => shared_level(feeds, &catalogs, upper, lower),
            _ => false,
        })
        .collect()
}

/// A shared release puts `lower` below `upper`: on that release, the link of
/// `upper` gives a level role with a higher rank than the level role of the
/// link of `lower` (ADR 0253 item 15).
fn shared_level(
    feeds: &[(FeedRow, Option<Feed>)],
    catalogs: &[Catalog],
    upper: usize,
    lower: usize,
) -> bool {
    catalogs[upper].releases.iter().any(|release| {
        catalogs[lower].releases.contains(release)
            && match (
                link_rank(feeds, *release, upper),
                link_rank(feeds, *release, lower),
            ) {
                (Some(upper_rank), Some(lower_rank)) => upper_rank > lower_rank,
                _ => false,
            }
    })
}

/// Give the highest rank of the level roles that the link between a release
/// and a publisher feed gives. Each side of the link counts. A link with only
/// credit roles has no rank.
fn link_rank(feeds: &[(FeedRow, Option<Feed>)], release: FeedId, publisher: usize) -> Option<u8> {
    link_roles(feeds, release, publisher)
        .into_iter()
        .filter_map(|role| rank(&[role]))
        .max()
}

/// Give the roles of the link between a release and a publisher feed. Each
/// side of the link counts (ADR 0253: each link has its own roles).
pub(crate) fn link_roles(
    feeds: &[(FeedRow, Option<Feed>)],
    release: FeedId,
    publisher: usize,
) -> Vec<PublisherRole> {
    let Some((release_row, release_model)) = feeds.iter().find(|(row, _)| row.id == release) else {
        return Vec::new();
    };
    let release_party = party_of(release_row, release_model.as_ref());
    let publisher_party = party_of(&feeds[publisher].0, feeds[publisher].1.as_ref());
    let channel = feeds[publisher]
        .1
        .iter()
        .flat_map(|feed| &feed.remote_items)
        .filter(|item| names(&item.value, &release_party));
    let release_side = release_model
        .iter()
        .flat_map(|feed| &feed.publisher)
        .flat_map(|publisher| &publisher.remote_items)
        .filter(|item| names(&item.value, &publisher_party));
    let mut roles: Vec<_> = channel
        .chain(release_side)
        .flat_map(|item| roles_from_rel(item.rel.as_deref().unwrap_or_default()))
        .collect();
    roles.sort();
    roles.dedup();
    roles
}

/// Select the pages of a new release (ADR 0257 item 16a).
/// The artist comes from the add. The newest other release gives the first
/// label link and the first publisher link in its file sequence.
#[must_use]
pub fn new_release_pages(
    feeds: &[(FeedRow, Option<Feed>)],
    artist: FeedId,
    release: FeedId,
) -> Vec<(FeedId, Vec<PublisherRole>)> {
    let mut pages = vec![(artist, vec![PublisherRole::Artist])];
    let catalogs = catalogs(feeds);
    let newest = feeds
        .iter()
        .position(|(row, _)| row.id == artist)
        .and_then(|index| {
            feeds
                .iter()
                .filter(|(row, _)| row.id != release && catalogs[index].releases.contains(&row.id))
                .max_by_key(|(row, _)| row.added_at)
        })
        .and_then(|(_, model)| model.as_ref());
    let Some(links) = newest.and_then(|feed| feed.publisher.as_ref()) else {
        return pages;
    };
    for role in [PublisherRole::Label, PublisherRole::Hosting] {
        let Some(item) = links
            .remote_items
            .iter()
            .find(|item| roles_from_rel(item.rel.as_deref().unwrap_or_default()).contains(&role))
        else {
            continue;
        };
        let page = feeds.iter().find(|(row, model)| {
            row.medium.as_deref() == Some("publisher")
                && names(&item.value, &party_of(row, model.as_ref()))
        });
        if let Some((row, _)) = page {
            if let Some((_, roles)) = pages.iter_mut().find(|(id, _)| *id == row.id) {
                roles.push(role);
            } else {
                pages.push((row.id, vec![role]));
            }
        }
    }
    pages
}

/// What a link needs from one feed.
struct Party {
    /// The `podcast:guid` of the draft. With no draft, it is the GUID of
    /// the hosted file (ADR 0303 item 12).
    guid: Option<String>,
    /// The public address of the feed.
    url: Option<String>,
    /// The title of the draft, or of the last read.
    title: Option<String>,
}

fn party(collection: &Collection, row: &FeedRow) -> Result<Party, PublisherError> {
    let (guid, title) = pipeline::feed_identity(collection, row)?;
    Ok(Party {
        guid,
        url: crate::manual_upload::link_url(collection, row)?,
        title: title.or_else(|| row.title.clone()),
    })
}

/// Give the party of a feed row and its model, with no title.
fn party_of(row: &FeedRow, model: Option<&Feed>) -> Party {
    Party {
        guid: model
            .and_then(|feed| feed.podcast_guid.clone())
            .or_else(|| row.podcast_guid.clone()),
        url: row.public_url.clone(),
        title: None,
    }
}

/// True when a remote item names the feed. A `feedGuid` decides. An item
/// with no `feedGuid` matches by its `feedUrl` (ADR 0303 item 12).
fn names(item: &RemoteItem, feed: &Party) -> bool {
    match item.feed_guid.as_deref() {
        Some(guid) => feed.guid.as_deref() == Some(guid),
        None => item.feed_url.is_some() && item.feed_url == feed.url,
    }
}

/// Where `upsert` puts a new link that no item or base item names.
#[derive(Clone, Copy, PartialEq, Eq)]
enum NewLink {
    /// Last.
    Last,
    /// Before the first release entry of the channel (ADR 0263 items 13b
    /// and 15). An entry that is not a release keeps its position. When the
    /// channel has no release entry, the link goes last.
    BeforeReleases,
}

/// Change the first item that names the feed, and keep its position. Add
/// the item at the place that `place` gives when no item names the feed.
fn upsert(
    items: &mut Vec<Entry<RemoteItem>>,
    base: &[Entry<RemoteItem>],
    feed: &Party,
    link: RemoteItem,
    place: NewLink,
) {
    if let Some(entry) = items
        .iter_mut()
        .find(|entry| entry.item_guid.is_none() && names(&entry.value, feed))
    {
        update_link(&mut entry.value, &link);
        return;
    }

    let Some(base_index) = base
        .iter()
        .position(|entry| entry.item_guid.is_none() && names(&entry.value, feed))
    else {
        let at = match place {
            NewLink::Last => items.len(),
            NewLink::BeforeReleases => items
                .iter()
                .position(|entry| is_release(entry.value.medium.as_deref()))
                .unwrap_or(items.len()),
        };
        items.insert(at, Entry::new(link));
        return;
    };
    // A removed link that comes back gets the roles of the new link only. It
    // keeps the other words of its old `rel` (ADR 0253 item 21).
    let mut restored = base[base_index].clone();
    restored.value.rel = nonempty_rel(rel_with_other_words(
        &[],
        &PublisherRoles::from_rel(restored.value.rel.as_deref().unwrap_or_default()).other,
    ));
    update_link(&mut restored.value, &link);
    let insertion = base[..base_index]
        .iter()
        .rev()
        .find_map(|prior| {
            items
                .iter()
                .position(|entry| same_name(&entry.value, &prior.value))
                .map(|position| position + 1)
        })
        .unwrap_or(0);
    items.insert(insertion, restored);
}

fn same_name(a: &RemoteItem, b: &RemoteItem) -> bool {
    match a.feed_guid.as_deref() {
        Some(guid) => b.feed_guid.as_deref() == Some(guid),
        None => a.feed_url.is_some() && a.feed_url == b.feed_url,
    }
}

fn update_link(current: &mut RemoteItem, link: &RemoteItem) {
    if current.feed_guid != link.feed_guid {
        current.feed_guid.clone_from(&link.feed_guid);
    }
    if current.feed_url != link.feed_url {
        current.feed_url.clone_from(&link.feed_url);
    }
    if current.medium != link.medium {
        current.medium.clone_from(&link.medium);
    }
    let merged = PublisherRoles::from_words(
        [current.rel.as_deref(), link.rel.as_deref()]
            .into_iter()
            .flatten()
            .flat_map(rel_set),
    );
    let rel = nonempty_rel(rel_with_other_words(&merged.known, &merged.other));
    if current.rel != rel {
        current.rel = rel;
    }
    if current.title.is_some() && current.title != link.title {
        current.title.clone_from(&link.title);
    }
}

fn check_publisher(collection: &Collection, id: FeedId) -> Result<FeedRow, PublisherError> {
    let row = collection.feed(id)?;
    if row.medium.as_deref() != Some("publisher") {
        return Err(PublisherError::new(
            PublisherErrorKind::NotPublisher,
            text::message("error-not-publisher", &[]),
        ));
    }
    Ok(row)
}

fn check_release(collection: &Collection, id: FeedId) -> Result<FeedRow, PublisherError> {
    let row = collection.feed(id)?;
    if !is_release(row.medium.as_deref()) {
        return Err(PublisherError::new(
            PublisherErrorKind::NotRelease,
            text::message("error-not-release", &[]),
        ));
    }
    Ok(row)
}

// A selected draft host makes a page usable before its write (ADR 0350 item 10).
fn check_page_connector(collection: &Collection, row: &FeedRow) -> Result<(), PublisherError> {
    if collection.draft_feed_move(row.id)?.is_some() {
        return Ok(());
    }
    check_connector(row)
}

pub(crate) fn check_connector(row: &FeedRow) -> Result<(), PublisherError> {
    check_connectors(std::iter::once(row))
}

fn check_connectors<'a>(rows: impl IntoIterator<Item = &'a FeedRow>) -> Result<(), PublisherError> {
    let read_only = rows
        .into_iter()
        .filter(|row| row.connector_id.is_none())
        .map(|row| ReadOnlyFeed {
            id: row.id.0,
            title: row.title.clone(),
        })
        .collect::<Vec<_>>();
    let message = match read_only.as_slice() {
        [] => return Ok(()),
        [feed] => format!(
            "feed {} has no connector, so Studio cannot write it",
            feed.id
        ),
        _ => "Studio cannot change the read-only feeds.".to_owned(),
    };
    let mut error = PublisherError::new(PublisherErrorKind::ReadOnly, message);
    error.read_only_feeds = Some(read_only.into_boxed_slice());
    Err(error)
}

fn check_named(feed: &Party, name: &str) -> Result<(), PublisherError> {
    if feed.guid.is_none() {
        return Err(PublisherError::new(
            PublisherErrorKind::NoGuid,
            format!("the draft of the {name} has no podcast:guid"),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod rel_tests {
    use super::*;

    #[test]
    fn other_roles_round_trip_in_rel() {
        for expected in ["label studio", "label, record label", "record label,"] {
            let roles = PublisherRoles::from_rel(expected);
            let written = rel_with_other_words(&roles.known, &roles.other);
            assert_eq!(written, expected);
            assert_eq!(
                musicindex_publisher::roles::rel_roles(&written),
                roles.words().collect::<Vec<_>>(),
            );
        }
    }

    #[test]
    fn typed_roles_normalize_each_entry() {
        let input = " Studio ,record   Label, artist, STUDIO";
        let input: Vec<_> = input.split(',').map(str::to_owned).collect();
        let roles = typed_roles(&[], &input).unwrap();
        assert_eq!(roles.known, [PublisherRole::Artist]);
        assert_eq!(roles.other, ["record label", "studio"]);
        assert!(typed_roles(&[], &["  ".into()]).is_err());
        assert!(typed_roles(&[], &["studio, artist".into()]).is_err());
    }
}

#[cfg(test)]
mod undo_link_tests {
    use std::fmt::Write as _;

    use super::*;
    use crate::xml::Document;

    /// A feed with these links: the GUID, the `rel` and the address.
    fn feed(links: &[(&str, &str, &str)]) -> Feed {
        let items = links
            .iter()
            .fold(String::new(), |mut text, (guid, rel, url)| {
                text.push_str("<podcast:remoteItem medium=\"publisher\"");
                for (name, value) in [("feedGuid", guid), ("feedUrl", url), ("rel", rel)] {
                    if !value.is_empty() {
                        write!(text, " {name}=\"{value}\"").unwrap();
                    }
                }
                text + "/>"
            });
        let block = if links.is_empty() {
            String::new()
        } else {
            format!("<podcast:publisher>{items}</podcast:publisher>")
        };
        let xml = format!(
            "<rss version=\"2.0\" xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>T</title>{block}</channel></rss>"
        );
        Feed::read(&Document::parse(&xml).unwrap()).unwrap()
    }

    fn undo(
        before: &[(&str, &str, &str)],
        after: &[(&str, &str, &str)],
        now: &[(&str, &str, &str)],
    ) -> Vec<(String, String)> {
        let mut result = feed(now);
        undo_link_change(&feed(before), &feed(after), &mut result);
        assert!(
            result
                .publisher
                .as_ref()
                .is_none_or(|publisher| !publisher.remote_items.is_empty())
        );
        result
            .publisher
            .iter()
            .flat_map(|publisher| &publisher.remote_items)
            .map(|link| {
                (
                    link.feed_guid.clone().unwrap_or_default(),
                    link.rel.clone().unwrap_or_default(),
                )
            })
            .collect()
    }

    fn links(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(guid, rel)| ((*guid).to_owned(), (*rel).to_owned()))
            .collect()
    }

    #[test]
    fn a_later_link_stays_and_the_link_of_the_step_goes() {
        let step = ("step", "artist", "");
        let later = ("later", "label", "");
        let old = ("old", "artist", "");
        assert_eq!(
            undo(&[], &[step], &[later, step]),
            links(&[("later", "label")])
        );
        assert_eq!(undo(&[], &[step, old], &[step]), links(&[]));
        assert_eq!(
            undo(&[old], &[step], &[later, step]),
            links(&[("later", "label"), ("old", "artist")])
        );
    }

    #[test]
    fn a_link_comes_back_after_the_user_removed_each_link() {
        assert_eq!(
            undo(&[("a", "artist", "")], &[("b", "artist", "")], &[]),
            links(&[("a", "artist")])
        );
    }

    #[test]
    fn a_role_that_the_user_added_stays_on_the_one_link() {
        assert_eq!(
            undo(
                &[("a", "artist label", "")],
                &[("a", "artist", "")],
                &[("a", "artist producer", "")]
            ),
            links(&[("a", "artist label producer")])
        );
        // The step added the link, or removed it.
        assert_eq!(
            undo(&[], &[("a", "label", "")], &[("a", "label producer", "")]),
            links(&[("a", "producer")])
        );
        assert_eq!(
            undo(&[("a", "label", "")], &[], &[("a", "producer", "")]),
            links(&[("a", "label producer")])
        );
    }

    #[test]
    fn a_corrected_guid_or_address_does_not_make_a_second_link() {
        let url = "https://a.example/a.xml";
        // The step filled the GUID, and the user added a role.
        assert_eq!(
            undo(
                &[("", "artist", url)],
                &[("a", "artist label", url)],
                &[("a", "artist label producer", url)]
            ),
            links(&[("", "artist producer")])
        );
        // The user removed the address, and the GUID is the only identity.
        assert_eq!(
            undo(
                &[("", "artist", url)],
                &[("a", "artist", url)],
                &[("a", "artist", "")]
            ),
            links(&[("a", "artist")])
        );
        // The step removed the link, and the user added it again with a GUID.
        assert_eq!(
            undo(&[("", "label", url)], &[], &[("a", "producer", url)]),
            links(&[("a", "label producer")])
        );
        // The step added the link. A later change filled its address or GUID.
        assert_eq!(
            undo(&[], &[("a", "label", "")], &[("a", "label", url)]),
            links(&[])
        );
        assert_eq!(
            undo(&[], &[("", "label", url)], &[("a", "label", url)]),
            links(&[])
        );
    }

    #[test]
    fn a_link_that_comes_back_goes_into_the_publisher_sequence() {
        // ADR 0381 item 49: publisher, label, artist.
        assert_eq!(
            undo(
                &[("l", "label", ""), ("a", "artist", "")],
                &[("a", "artist", "")],
                &[("h", "hosting", ""), ("a", "artist", "")]
            ),
            links(&[("h", "hosting"), ("l", "label"), ("a", "artist")])
        );
    }
}
