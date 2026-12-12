//! Waiting publisher links, verified against their public feeds (ADR 0330).
//!
//! Reads use the supplied network policy. The accept operation changes drafts only.

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::collection::{
    Collection, CollectionError, FeedId, FeedRow, PublisherRole, roles_from_rel,
};
use crate::discover;
use crate::feed::{Feed, RemoteItem};
use crate::library::Library;
use crate::musicindex::{LinkDirection, MusicIndex};
use crate::pipeline::PipelineError;
use crate::publisher::{self, PublisherError};
use crate::web::{Web, WebError};

/// The side that the collection feed needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkKind {
    /// The page needs a channel item for the release.
    PageListsRelease,
    /// The release needs a publisher item for the page.
    ReleaseNamesPage,
}

impl LinkKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::PageListsRelease => "page_lists_release",
            Self::ReleaseNamesPage => "release_names_page",
        }
    }
}

/// The durable identity of a waiting link.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct LinkKey {
    /// The GUID of the page.
    pub page_guid: String,
    /// The GUID of the release.
    pub release_guid: String,
    /// The missing side.
    pub kind: LinkKind,
}

/// A feed in a waiting link.
#[derive(Debug, Clone, Serialize)]
pub struct LinkFeed {
    /// The collection ID, when this feed belongs to the user.
    pub id: Option<i64>,
    /// The feed GUID.
    pub guid: String,
    /// The public feed address.
    pub url: Option<String>,
    /// The feed title.
    pub title: String,
    /// The feed medium.
    pub medium: Option<String>,
}

impl LinkFeed {
    fn remote_item(&self) -> RemoteItem {
        RemoteItem {
            feed_guid: Some(self.guid.clone()),
            feed_url: self.url.clone(),
            title: Some(self.title.clone()),
            medium: self.medium.clone(),
            ..RemoteItem::default()
        }
    }
}

/// The typed state for part a. The shared words come in part e.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkState {
    /// One feed declares the link.
    Claim,
}

/// A verified candidate and its sentence parts.
#[derive(Debug, Clone, Serialize)]
pub struct WaitingLink {
    #[serde(skip)]
    own_id: FeedId,
    /// The durable link identity.
    pub key: LinkKey,
    /// The page of the link.
    pub page: LinkFeed,
    /// The release of the link.
    pub release: LinkFeed,
    /// The typed link state.
    pub state: LinkState,
    /// The roles from the verified side.
    pub roles: Vec<PublisherRole>,
    /// The sentence for the link row.
    pub sentence: String,
    /// The type of the other feed and the role words.
    pub summary: String,
    /// The side that the draft gets after the user selects Accept.
    pub your_side: String,
    /// `true` when the user can accept the link.
    pub can_accept: bool,
    /// The existing page that prevents the new link.
    pub blocked_by: Option<String>,
    /// The cause for a hidden link.
    pub cause: Option<String>,
}

impl WaitingLink {
    /// The collection feed that gets the missing side in its draft.
    #[must_use]
    pub fn feed_id(&self) -> FeedId {
        self.own_id
    }

    fn other(&self) -> &LinkFeed {
        match self.key.kind {
            LinkKind::PageListsRelease => &self.release,
            LinkKind::ReleaseNamesPage => &self.page,
        }
    }
}

/// The last complete read. An index error does not replace it.
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    /// The candidates from the last complete read.
    pub links: Vec<WaitingLink>,
    /// The read time in Unix seconds.
    pub checked_at: Option<u64>,
}

/// The two sections of the Inbox.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Inbox {
    /// The verified links that wait for the user.
    pub to_confirm: Vec<WaitingLink>,
    /// The hidden links and their causes.
    pub not_shown: Vec<WaitingLink>,
    /// The read time in Unix seconds.
    pub checked_at: Option<u64>,
    /// The error from the last index read.
    pub error: Option<String>,
}

/// An error from an Inbox operation.
#[derive(Debug)]
pub enum InboxError {
    /// The collection could not be read or changed.
    Collection(CollectionError),
    /// A publisher rule or draft operation could not complete.
    Publisher(PublisherError),
    /// The index read could not complete.
    Index(WebError),
    /// The selection is invalid or stale.
    Invalid(String),
}

impl fmt::Display for InboxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Collection(e) => e.fmt(f),
            Self::Publisher(e) => e.fmt(f),
            Self::Index(e) => e.fmt(f),
            Self::Invalid(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for InboxError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Collection(e) => Some(e),
            Self::Publisher(e) => Some(e),
            Self::Index(e) => Some(e),
            Self::Invalid(_) => None,
        }
    }
}

impl From<CollectionError> for InboxError {
    fn from(e: CollectionError) -> Self {
        Self::Collection(e)
    }
}
impl From<PublisherError> for InboxError {
    fn from(e: PublisherError) -> Self {
        Self::Publisher(e)
    }
}
impl From<WebError> for InboxError {
    fn from(e: WebError) -> Self {
        Self::Index(e)
    }
}
impl From<PipelineError> for InboxError {
    fn from(e: PipelineError) -> Self {
        Self::Publisher(e.into())
    }
}

/// Read the index and verify each candidate in its public feed.
///
/// # Errors
///
/// Gives an [`InboxError`] when the index or the collection cannot be read.
pub fn refresh(
    collection: &Collection,
    library: Option<&Library>,
    index: &MusicIndex,
    web: &Web,
) -> Result<Snapshot, InboxError> {
    let feeds = collection_feeds(collection, library)?;
    let mut links = Vec::new();
    for (row, model) in &feeds {
        let Some(own) = link_feed(row, model.as_ref()) else {
            continue;
        };
        let page = own.medium.as_deref() == Some("publisher");
        if !page && !matches!(own.medium.as_deref(), Some("music" | "musicL")) {
            continue;
        }
        for candidate in index.waiting_links(&own.guid)? {
            let agrees = matches!(
                (page, candidate.direction),
                (true, LinkDirection::MusicToPublisher)
                    | (
                        false,
                        LinkDirection::PublisherToMusic | LinkDirection::PublisherToPlaylist
                    )
            );
            if !agrees || candidate.feed_guid.is_empty() {
                continue;
            }
            if feeds.iter().any(|(row, model)| {
                link_feed(row, model.as_ref()).is_some_and(|feed| feed.guid == candidate.feed_guid)
            }) {
                continue;
            }
            let other = LinkFeed {
                id: None,
                guid: candidate.feed_guid,
                url: candidate.feed_url,
                title: candidate
                    .feed_title
                    .unwrap_or_else(|| "Untitled feed".into()),
                medium: candidate.feed_medium,
            };
            let own = own.clone();
            let kind = if page {
                LinkKind::PageListsRelease
            } else {
                LinkKind::ReleaseNamesPage
            };
            let (page, release) = if page { (own, other) } else { (other, own) };
            let mut link = WaitingLink {
                own_id: row.id,
                key: LinkKey {
                    page_guid: page.guid.clone(),
                    release_guid: release.guid.clone(),
                    kind,
                },
                page,
                release,
                state: LinkState::Claim,
                roles: Vec::new(),
                sentence: String::new(),
                summary: String::new(),
                your_side: String::new(),
                can_accept: false,
                blocked_by: None,
                cause: None,
            };
            if links
                .iter()
                .any(|prior: &WaitingLink| prior.key == link.key)
            {
                continue;
            }
            verify_candidate(web, &mut link);
            links.push(link);
        }
    }
    Ok(Snapshot {
        links,
        checked_at: Some(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        ),
    })
}

fn collection_feeds(
    collection: &Collection,
    library: Option<&Library>,
) -> Result<Vec<(FeedRow, Option<Feed>)>, InboxError> {
    collection
        .feeds()?
        .into_iter()
        .map(|row| {
            let model = if collection.draft(row.id)?.is_some() {
                Some(crate::pipeline::draft_model(collection, row.id)?.0)
            } else {
                crate::pipeline::written_copy(collection, library, &row)
            };
            Ok((row, model))
        })
        .collect()
}

fn link_feed(row: &FeedRow, model: Option<&Feed>) -> Option<LinkFeed> {
    Some(LinkFeed {
        id: Some(row.id.0),
        guid: model.map_or_else(
            || row.podcast_guid.clone(),
            |feed| feed.podcast_guid.clone(),
        )?,
        url: row.public_url.clone(),
        title: model
            .and_then(|feed| feed.title.clone())
            .or_else(|| row.title.clone())
            .unwrap_or_else(|| "Untitled feed".into()),
        medium: model.map_or_else(|| row.medium.clone(), |feed| feed.medium.clone()),
    })
}

fn verify_candidate(web: &Web, link: &mut WaitingLink) {
    match verify(web, link) {
        Ok(Some((feed, roles))) => {
            link.roles = roles;
            let other = match link.key.kind {
                LinkKind::PageListsRelease => &mut link.release,
                LinkKind::ReleaseNamesPage => &mut link.page,
            };
            other.title = feed.title.unwrap_or_else(|| other.title.clone());
            other.medium = feed.medium;
        }
        Ok(None) => {
            link.cause = Some(format!(
                "The feed of {} does not have this link.",
                link.other().title
            ));
        }
        Err(message) => link.cause = Some(message),
    }
    let roles = role_words(&link.roles);
    let role_phrase = if roles.is_empty() {
        String::new()
    } else {
        format!(" as {roles}")
    };
    let kind = match link.other().medium.as_deref() {
        Some("music") => "Release",
        Some("musicL") => "Playlist",
        Some("publisher") => "Page",
        Some("podcast") => "Podcast",
        _ => "Feed",
    };
    link.summary = if roles.is_empty() {
        kind.to_owned()
    } else {
        format!("{kind} · {roles}")
    };
    link.your_side = match link.key.kind {
        LinkKind::PageListsRelease => format!(
            "{} lists {}{role_phrase}.",
            link.page.title, link.release.title
        ),
        LinkKind::ReleaseNamesPage => format!(
            "{} names {}{role_phrase}.",
            link.release.title, link.page.title
        ),
    };
    link.sentence = match link.key.kind {
        LinkKind::PageListsRelease => format!(
            "{} names {}{role_phrase}.",
            link.release.title, link.page.title
        ),
        LinkKind::ReleaseNamesPage => format!(
            "{} lists {}{role_phrase}.",
            link.page.title, link.release.title
        ),
    };
}

fn role_words(roles: &[PublisherRole]) -> String {
    roles
        .iter()
        .map(|role| {
            if *role == PublisherRole::Hosting {
                "publisher"
            } else {
                role.as_str()
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn matches_feed(item: &RemoteItem, feed: &LinkFeed) -> bool {
    item.item_guid.is_none()
        && match item.feed_guid.as_deref() {
            Some(guid) => guid == feed.guid,
            None => item.feed_url.is_some() && item.feed_url == feed.url,
        }
}

fn verify(web: &Web, link: &WaitingLink) -> Result<Option<(Feed, Vec<PublisherRole>)>, String> {
    let other = link.other();
    let url = other
        .url
        .as_deref()
        .ok_or_else(|| format!("The feed of {} has no address.", other.title))?;
    let read = discover::read_feed(web, url).map_err(|error| error.message)?;
    if read.feed.podcast_guid.as_deref() != Some(&other.guid)
        || match link.key.kind {
            LinkKind::PageListsRelease => {
                !matches!(read.feed.medium.as_deref(), Some("music" | "musicL"))
            }
            LinkKind::ReleaseNamesPage => read.feed.medium.as_deref() != Some("publisher"),
        }
    {
        return Ok(None);
    }
    let items = match link.key.kind {
        LinkKind::PageListsRelease => read
            .feed
            .publisher
            .as_ref()
            .map_or(&[][..], |publisher| publisher.remote_items.as_slice()),
        LinkKind::ReleaseNamesPage => &read.feed.remote_items,
    };
    let own = match link.key.kind {
        LinkKind::PageListsRelease => &link.page,
        LinkKind::ReleaseNamesPage => &link.release,
    };
    let matching = items
        .iter()
        .filter(|item| matches_feed(&item.value, own))
        .collect::<Vec<_>>();
    if matching.is_empty() {
        return Ok(None);
    }
    let mut roles = matching
        .iter()
        .flat_map(|item| roles_from_rel(item.rel.as_deref().unwrap_or_default()))
        .collect::<Vec<_>>();
    roles.sort();
    roles.dedup();
    Ok(Some((read.feed, roles)))
}

/// Apply declined states and current draft rules to the last read.
///
/// # Errors
///
/// Gives an [`InboxError`] when a draft or the collection cannot be read.
pub fn view(
    collection: &Collection,
    library: Option<&Library>,
    snapshot: &Snapshot,
) -> Result<Inbox, InboxError> {
    let mut result = Inbox {
        checked_at: snapshot.checked_at,
        ..Inbox::default()
    };
    let feeds = collection_feeds(collection, library)?;
    for original in &snapshot.links {
        let mut link = original.clone();
        let Some((row, model)) = feeds.iter().find(|(row, _)| row.id == link.feed_id()) else {
            continue;
        };
        let own_guid = match link.key.kind {
            LinkKind::PageListsRelease => &link.page.guid,
            LinkKind::ReleaseNamesPage => &link.release.guid,
        };
        if link_feed(row, model.as_ref()).is_none_or(|feed| &feed.guid != own_guid)
            || feeds.iter().any(|(row, model)| {
                link_feed(row, model.as_ref()).is_some_and(|feed| feed.guid == link.other().guid)
            })
        {
            continue;
        }
        if let Some(feed) = model {
            let items = match link.key.kind {
                LinkKind::PageListsRelease => &feed.remote_items,
                LinkKind::ReleaseNamesPage => feed
                    .publisher
                    .as_ref()
                    .map_or(&[][..], |publisher| publisher.remote_items.as_slice()),
            };
            if items
                .iter()
                .any(|item| matches_feed(&item.value, link.other()))
            {
                continue;
            }
        }
        if collection.link_declined(
            &link.key.page_guid,
            &link.key.release_guid,
            link.key.kind.as_str(),
        )? {
            link.cause = Some("Declined".into());
        }
        link.blocked_by = match (link.key.kind, model) {
            (LinkKind::ReleaseNamesPage, Some(feed)) => publisher::remote_role_conflict(
                collection,
                feed,
                &link.page.remote_item(),
                &link.roles,
            )?,
            _ => None,
        };
        link.can_accept = link.cause.is_none() && link.blocked_by.is_none();
        if link.cause.is_some() {
            result.not_shown.push(link);
        } else {
            result.to_confirm.push(link);
        }
    }
    Ok(result)
}

/// Decline a link, or show it again. No feed changes.
///
/// # Errors
///
/// Gives an [`InboxError`] when SQLite fails.
pub fn decline(collection: &Collection, key: &LinkKey, declined: bool) -> Result<(), InboxError> {
    Ok(collection.set_link_declined(
        &key.page_guid,
        &key.release_guid,
        key.kind.as_str(),
        declined,
    )?)
}

/// The roles that the user kept for one link.
#[derive(Debug, Clone)]
pub struct Acceptance {
    /// The durable link identity.
    pub key: LinkKey,
    /// The roles from the verified side.
    pub roles: Vec<PublisherRole>,
}

/// Put accepted sides into existing drafts in one transaction.
///
/// # Errors
///
/// Gives an [`InboxError`] for stale links, changed roles, role conflicts, or draft errors.
pub fn accept(
    collection: &Collection,
    library: Option<&Library>,
    snapshot: &Snapshot,
    web: &Web,
    accepted: &[Acceptance],
) -> Result<Vec<FeedId>, InboxError> {
    let current = view(collection, library, snapshot)?;
    let mut selected = Vec::new();
    for choice in accepted {
        let link = current
            .to_confirm
            .iter()
            .find(|link| link.key == choice.key && link.can_accept)
            .ok_or_else(|| {
                InboxError::Invalid("This link cannot be accepted. Refresh the Inbox.".into())
            })?;
        let (_, roles) = verify(web, link)
            .map_err(InboxError::Invalid)?
            .ok_or_else(|| InboxError::Invalid("The other feed no longer has this link.".into()))?;
        if choice
            .roles
            .iter()
            .any(|role| !roles.contains(role) || !link.roles.contains(role))
        {
            return Err(InboxError::Invalid(
                "Keep only roles that the other feed gives.".into(),
            ));
        }
        selected.push((link, &choice.roles));
    }
    collection.catalog_transaction(|| {
        let mut changed = Vec::new();
        for (link, roles) in selected {
            let id = link.feed_id();
            let before = collection.draft(id)?;
            match link.key.kind {
                LinkKind::PageListsRelease => publisher::list_on_page(
                    collection,
                    id,
                    link.release.remote_item(),
                    Some(roles),
                )?,
                LinkKind::ReleaseNamesPage => {
                    publisher::name_on_release(collection, id, &link.page.remote_item(), roles)?;
                }
            }
            if collection.draft(id)? != before && !changed.contains(&id) {
                changed.push(id);
            }
        }
        Ok(changed)
    })
}
