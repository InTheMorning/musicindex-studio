//! The release credits of ADR 0257.
//!
//! Each change uses the Catalog transaction and its Undo record.
//! The caller starts the required drafts. These functions write no hosted file.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::page_change::{
    add_release_pages, catalog_change, models, publisher_above, remove_page_roles, title,
};
use super::{
    Collection, Feed, FeedId, FeedRow, Library, PublisherError, PublisherErrorKind, PublisherRole,
    RemoteItem, catalogs_with_kept, check_connector, check_page_connector, check_release,
    has_music_medium, has_podcast_guid, is_release, list_on_page, names, party_of, pipeline, roles,
    roles_from_rel, same_name,
};
use crate::discover;
use crate::text::{self, Message, Value, Words};
use crate::web::Web;
use musicindex_language::Language;

type Models = [(FeedRow, Option<Feed>)];

/// A credit page from the collection or an external page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReleasePage {
    /// The collection ID, or none for an external page.
    pub id: Option<FeedId>,
    /// The current page title, or the title or address of its link.
    pub title: String,
    /// The page identity and link data.
    pub link: RemoteItem,
}

/// The pages, publisher that follows, and alias of a release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReleaseCredits {
    /// The first artist page in file sequence.
    pub artist: Option<ReleasePage>,
    /// The first label page in file sequence.
    pub label: Option<ReleasePage>,
    /// The first publisher page in file sequence.
    pub publisher: Option<ReleasePage>,
    /// The publisher that follows, or none for "Self-published".
    pub follows: Option<ReleasePage>,
    /// The value is `true` when the publisher is the value that follows.
    pub publisher_follows: bool,
    /// The other artist pages in file sequence.
    pub other_artists: Vec<ReleasePage>,
    /// The other label pages in file sequence.
    pub other_labels: Vec<ReleasePage>,
    /// The other publisher pages in file sequence.
    pub other_publishers: Vec<ReleasePage>,
    /// The artist text when it differs from the artist page title.
    pub alias: Option<String>,
    /// The credit fields that differ from the source of the draft.
    pub changed_roles: Vec<PublisherRole>,
}

fn invalid(message: &str) -> PublisherError {
    PublisherError::new(PublisherErrorKind::InvalidAction, message)
}

fn refused_release(message: impl Into<Message>) -> PublisherError {
    PublisherError::new(PublisherErrorKind::MusicIndexRelease, message)
}

fn check_role(role: PublisherRole) -> Result<(), PublisherError> {
    if matches!(
        role,
        PublisherRole::Artist | PublisherRole::Label | PublisherRole::Hosting
    ) {
        Ok(())
    } else {
        Err(invalid("select the artist, label or publisher role"))
    }
}

fn credit_page(feeds: &Models, link: &RemoteItem) -> ReleasePage {
    let page = feeds.iter().find(|(row, model)| {
        row.medium.as_deref() == Some("publisher") && names(link, &party_of(row, model.as_ref()))
    });
    ReleasePage {
        id: page.map(|(row, _)| row.id),
        title: page.map_or_else(
            || {
                link.title
                    .clone()
                    .or_else(|| link.feed_url.clone())
                    .or_else(|| link.feed_guid.clone())
                    .unwrap_or_else(|| "outside Studio".into())
            },
            |(row, model)| title(row, model.as_ref(), Language::En),
        ),
        link: link.clone(),
    }
}

/// The words that Studio gives to a page with no title, in `language`. The
/// reads for a decision keep the English words.
fn name_page(feeds: &Models, page: &mut ReleasePage, language: Language) {
    if let Some(id) = page.id {
        if let Some((row, model)) = feeds.iter().find(|(row, _)| row.id == id) {
            page.title = title(row, model.as_ref(), language);
        }
    } else if page.link.title.is_none()
        && page.link.feed_url.is_none()
        && page.link.feed_guid.is_none()
    {
        page.title = text::text(language, "name-outside-studio", &[]);
    }
}

fn name_pages(feeds: &Models, credits: &mut ReleaseCredits, language: Language) {
    let pages = [
        &mut credits.artist,
        &mut credits.label,
        &mut credits.publisher,
        &mut credits.follows,
    ]
    .into_iter()
    .flatten()
    .chain(&mut credits.other_artists)
    .chain(&mut credits.other_labels)
    .chain(&mut credits.other_publishers);
    for page in pages {
        name_page(feeds, page, language);
    }
}

fn pages(feeds: &Models, feed: &Feed, role: PublisherRole) -> Vec<ReleasePage> {
    feed.publisher
        .iter()
        .flat_map(|links| &links.remote_items)
        .filter(|item| roles_from_rel(item.rel.as_deref().unwrap_or_default()).contains(&role))
        .map(|item| credit_page(feeds, &item.value))
        .collect()
}

fn same_page(a: Option<&ReleasePage>, b: Option<&ReleasePage>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => {
            a.id.zip(b.id).is_some_and(|(a, b)| a == b) || same_name(&a.link, &b.link)
        }
        _ => false,
    }
}

fn changed_credit_roles(feeds: &Models, source: &Feed, draft: &Feed) -> Vec<PublisherRole> {
    [
        PublisherRole::Artist,
        PublisherRole::Label,
        PublisherRole::Hosting,
    ]
    .into_iter()
    .filter(|&role| {
        let before = pages(feeds, source, role);
        let after = pages(feeds, draft, role);
        before.len() != after.len()
            || before
                .iter()
                .zip(&after)
                .any(|(a, b)| a.link != b.link && !same_page(Some(a), Some(b)))
    })
    .collect()
}

fn follows(
    collection: &Collection,
    feeds: &Models,
    release: FeedId,
    artist: Option<&ReleasePage>,
    label: Option<&ReleasePage>,
) -> Result<Option<ReleasePage>, PublisherError> {
    let catalog = catalogs_with_kept(feeds, &collection.kept_levels()?);
    let above = |page: &ReleasePage| {
        let id = publisher_above(feeds, &catalog, page.id?)?;
        let (row, model) = feeds.iter().find(|(row, _)| row.id == id)?;
        let party = party_of(row, model.as_ref());
        let url = crate::manual_upload::link_url(collection, row).ok()?;
        Some(ReleasePage {
            id: Some(id),
            title: title(row, model.as_ref(), Language::En),
            link: RemoteItem {
                medium: Some("publisher".into()),
                feed_guid: party.guid,
                feed_url: url,
                title: Some(title(row, model.as_ref(), Language::En)),
                rel: Some("hosting".into()),
                ..RemoteItem::default()
            },
        })
    };
    if let Some(label) = label {
        return Ok(above(label));
    }
    let Some(artist) = artist else {
        return Ok(None);
    };
    // Use the collection time, as for new_release_pages (ADR 0257 item 16a).
    let newest = feeds
        .iter()
        .filter_map(|(row, model)| {
            let model = model.as_ref()?;
            if row.id == release
                || !super::is_release(row.medium.as_deref())
                || !pages(feeds, model, PublisherRole::Label).is_empty()
                || !pages(feeds, model, PublisherRole::Artist)
                    .iter()
                    .any(|page| same_page(Some(page), Some(artist)))
            {
                return None;
            }
            Some((row, model))
        })
        .max_by_key(|(row, _)| (row.added_at, row.id.0));
    let inherited = newest.and_then(|(_, model)| {
        // The field lists only writable pages of the collection (ADR 0257 item 5).
        let mut publishers: Vec<_> = pages(feeds, model, PublisherRole::Hosting)
            .into_iter()
            .filter(|page| {
                page.id.is_some_and(|id| {
                    feeds
                        .iter()
                        .any(|(row, _)| row.id == id && row.connector_id.is_some())
                })
            })
            .collect();
        publishers.sort_by_cached_key(|page| {
            (
                crate::people::name_order_key(&page.title),
                page.title.to_lowercase(),
                page.id.map(|id| id.0),
            )
        });
        publishers.into_iter().next()
    });
    Ok(inherited.or_else(|| above(artist)))
}

fn credits(
    collection: &Collection,
    feeds: &Models,
    release: FeedId,
) -> Result<ReleaseCredits, PublisherError> {
    let feed = feeds
        .iter()
        .find(|(row, _)| row.id == release)
        .and_then(|(_, model)| model.as_ref())
        .ok_or_else(|| invalid("the release model is missing"))?;
    let mut artists = pages(feeds, feed, PublisherRole::Artist).into_iter();
    let mut labels = pages(feeds, feed, PublisherRole::Label).into_iter();
    let mut publishers = pages(feeds, feed, PublisherRole::Hosting).into_iter();
    let artist = artists.next();
    let label = labels.next();
    let publisher = publishers.next();
    let follows = follows(collection, feeds, release, artist.as_ref(), label.as_ref())?;
    let alias = feed
        .author
        .clone()
        .filter(|text| !text.is_empty() && artist.as_ref().is_none_or(|page| page.title != *text));
    Ok(ReleaseCredits {
        publisher_follows: same_page(publisher.as_ref(), follows.as_ref()),
        artist,
        label,
        publisher,
        follows,
        alias,
        other_artists: artists.collect(),
        other_labels: labels.collect(),
        other_publishers: publishers.collect(),
        changed_roles: Vec::new(),
    })
}

/// Read the publisher field from the written collection feeds.
///
/// # Errors
/// Gives a publisher error when the collection or release cannot be read.
pub fn written_release_publisher(
    collection: &Collection,
    library: Option<&Library>,
    release: FeedId,
    language: Language,
) -> Result<Option<ReleasePage>, PublisherError> {
    let feeds = collection
        .feeds()?
        .into_iter()
        .map(|row| {
            let model = pipeline::written_copy(collection, library, &row);
            (row, model)
        })
        .collect::<Vec<_>>();
    let mut view = credits(collection, &feeds, release)?;
    name_pages(&feeds, &mut view, language);
    Ok(view.publisher)
}

/// Read the release credits without changing a draft.
///
/// # Errors
///
/// Gives a publisher error when the release or collection cannot be read.
pub fn release_credits(
    collection: &Collection,
    release: FeedId,
    language: Language,
) -> Result<ReleaseCredits, PublisherError> {
    check_release(collection, release)?;
    let feeds = models(collection, None)?;
    let mut view = credits(collection, &feeds, release)?;
    if collection.draft(release)?.is_some()
        && let Some(source) = pipeline::draft_base_model(collection, release)
            .ok()
            .flatten()
        && let Some(draft) = feeds
            .iter()
            .find(|(row, _)| row.id == release)
            .and_then(|(_, model)| model.as_ref())
    {
        view.changed_roles = changed_credit_roles(&feeds, &source, draft);
    }
    name_pages(&feeds, &mut view, language);
    Ok(view)
}

/// Give the drafts for a credit change, with the publisher that follows.
/// `selection` is not supplied for an alias change.
///
/// # Errors
///
/// Gives a publisher error when the release or selected page cannot be read.
pub fn release_credit_drafts(
    collection: &Collection,
    release: FeedId,
    selection: Option<(PublisherRole, Option<FeedId>)>,
) -> Result<Vec<FeedId>, PublisherError> {
    check_release(collection, release)?;
    if selection.is_none() {
        return Ok(vec![release]);
    }
    let feeds = models(collection, None)?;
    credit_drafts_from_models(collection, &feeds, release, selection)
}

fn credit_drafts_from_models(
    collection: &Collection,
    feeds: &Models,
    release: FeedId,
    selection: Option<(PublisherRole, Option<FeedId>)>,
) -> Result<Vec<FeedId>, PublisherError> {
    check_release(collection, release)?;
    if selection.is_none() {
        return Ok(vec![release]);
    }
    let before = credits(collection, feeds, release)?;
    let catalog = catalogs_with_kept(feeds, &collection.kept_levels()?);
    let index = feeds
        .iter()
        .position(|(row, _)| row.id == release)
        .ok_or_else(|| invalid("the release is missing"))?;
    let mut ids = vec![release];
    ids.extend_from_slice(&catalog[index].publishers);
    if let Some((role, page)) = selection {
        check_role(role)?;
        let selected = page
            .map(|id| {
                let row = super::check_publisher(collection, id)?;
                let model = feeds
                    .iter()
                    .find(|(row, _)| row.id == id)
                    .and_then(|(_, model)| model.as_ref());
                let party = party_of(&row, model);
                let url = crate::manual_upload::link_url(collection, &row)?;
                Ok::<_, PublisherError>(credit_page(
                    feeds,
                    &RemoteItem {
                        feed_guid: party.guid,
                        feed_url: url,
                        ..RemoteItem::default()
                    },
                ))
            })
            .transpose()?;
        ids.extend(page);
        if role != PublisherRole::Hosting && before.publisher_follows {
            let artist = if role == PublisherRole::Artist {
                selected.as_ref()
            } else {
                before.artist.as_ref()
            };
            let label = if role == PublisherRole::Label {
                selected.as_ref()
            } else {
                before.label.as_ref()
            };
            ids.extend(
                follows(collection, feeds, release, artist, label)?.and_then(|page| page.id),
            );
        }
    }
    ids.sort_by_key(|id| id.0);
    ids.dedup();
    Ok(ids)
}

fn replace_page(
    collection: &Collection,
    release: FeedId,
    role: PublisherRole,
    page: Option<FeedId>,
) -> Result<(), PublisherError> {
    if let Some(page) = page {
        let row = super::check_publisher(collection, page)?;
        check_page_connector(collection, &row)?;
        if !roles(collection, page)?.contains(&role) {
            return Err(invalid("the selected page has the wrong role"));
        }
    }
    let feeds = models(collection, None)?;
    remove_page_roles(
        collection,
        &feeds,
        (release, None),
        release,
        &[role],
        &[],
        None,
    )?;
    if let Some(page) = page {
        add_release_pages(collection, release, &[(page, role)])?;
    }
    Ok(())
}

/// Set one credit field and record one Catalog step.
/// The artist page is required. The caller starts each required draft.
///
/// # Errors
///
/// Gives a publisher error when the selection is invalid or a draft change fails.
/// An error puts back each database change.
pub fn set_release_page(
    collection: &Collection,
    release: FeedId,
    role: PublisherRole,
    page: Option<FeedId>,
) -> Result<(), PublisherError> {
    check_role(role)?;
    if role == PublisherRole::Artist && page.is_none() {
        return Err(invalid("select an artist page"));
    }
    catalog_change(collection, || {
        change_release_page(collection, release, role, page)
    })
}

fn change_release_page(
    collection: &Collection,
    release: FeedId,
    role: PublisherRole,
    page: Option<FeedId>,
) -> Result<(), PublisherError> {
    check_connector(&check_release(collection, release)?)?;
    let before_models = models(collection, None)?;
    let before = credits(collection, &before_models, release)?;
    replace_page(collection, release, role, page)?;
    if role == PublisherRole::Artist && before.alias.is_none() {
        write_artist_title(collection, release)?;
    }
    if role != PublisherRole::Hosting && before.publisher_follows {
        let after = release_credits(collection, release, Language::En)?;
        // Use the tree before the change.
        // The publisher before the change must not become a parent of the selected label.
        let following = follows(
            collection,
            &before_models,
            release,
            after.artist.as_ref(),
            after.label.as_ref(),
        )?;
        if !same_page(before.publisher.as_ref(), following.as_ref()) {
            let target = following
                .as_ref()
                .map(|page| {
                    page.id.ok_or_else(|| {
                        invalid("the publisher that follows is outside this collection")
                    })
                })
                .transpose()?;
            replace_page(collection, release, PublisherRole::Hosting, target)?;
        }
    }
    Ok(())
}

fn write_artist_title(collection: &Collection, release: FeedId) -> Result<(), PublisherError> {
    let page = release_credits(collection, release, Language::En)?
        .artist
        .ok_or_else(|| invalid("select an artist page"))?;
    pipeline::edit_draft(collection, release, |feed| feed.author = Some(page.title))?;
    Ok(())
}

/// Replace the release alias with the artist page title in one Catalog step.
///
/// # Errors
///
/// Gives a publisher error when the artist page is missing or a draft change fails.
pub fn clear_release_alias(collection: &Collection, release: FeedId) -> Result<(), PublisherError> {
    catalog_change(collection, || {
        check_connector(&check_release(collection, release)?)?;
        write_artist_title(collection, release)
    })
}

/// Keep the first page of a role and remove that role from the other links.
///
/// # Errors
///
/// Gives a publisher error when the role is invalid or a draft change fails.
pub fn remove_other_pages(
    collection: &Collection,
    release: FeedId,
    role: PublisherRole,
) -> Result<(), PublisherError> {
    check_role(role)?;
    catalog_change(collection, || {
        check_connector(&check_release(collection, release)?)?;
        let feeds = models(collection, None)?;
        let feed = pipeline::draft_model(collection, release)?.0;
        let pages = pages(&feeds, &feed, role);
        if let Some(first) = pages.first().filter(|_| pages.len() > 1) {
            remove_page_roles(
                collection,
                &feeds,
                (first.id.unwrap_or(release), None),
                release,
                &[role],
                &[],
                Some(&first.link),
            )?;
        }
        Ok(())
    })
}

/// Read the albums with no artist link (ADR 0322 item 13)
/// The hosted copy gives the model of a release with no draft.
///
/// # Errors
/// Gives a publisher error when the collection or a release model cannot be read.
pub fn releases_without_artist(
    collection: &Collection,
    library: Option<&Library>,
) -> Result<HashSet<FeedId>, PublisherError> {
    let feeds = models(collection, library)?;
    feeds
        .iter()
        .filter(|(row, _)| {
            row.medium
                .as_deref()
                .is_some_and(|medium| medium.eq_ignore_ascii_case("music"))
        })
        .filter_map(|(row, model)| model.as_ref().map(|_| row.id))
        .map(|id| Ok((id, credits(collection, &feeds, id)?.artist.is_none())))
        .filter_map(|result| match result {
            Ok((id, true)) => Some(Ok(id)),
            Ok((_, false)) => None,
            Err(error) => Some(Err(error)),
        })
        .collect()
}

/// The maximum number of releases from Music Index in one step (ADR 0383 item 151)
pub const MUSIC_INDEX_RELEASE_LIMIT: usize = 20;

/// A release that the user selected on Music Index
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct MusicIndexRelease {
    /// The feed GUID that Music Index gives.
    pub feed_guid: String,
    /// The feed address that Music Index gives.
    pub feed_url: String,
}

/// Verify each release of Music Index in its hosted feed (ADR 0383 item 151)
///
/// The GUID, the title and the medium of each link come from the hosted feed. The link
/// keeps the given address. The function changes nothing.
///
/// # Errors
/// Gives a publisher error when there are too many releases, when a feed
/// cannot be read, or when a feed has a different GUID or is not a music
/// release.
pub fn verify_music_index_releases(
    web: &Web,
    releases: &[MusicIndexRelease],
) -> Result<Vec<RemoteItem>, PublisherError> {
    check_music_index_limit(releases.len())?;
    releases
        .iter()
        .map(|release| {
            let url = &release.feed_url;
            let read = discover::read_feed(web, url).map_err(|error| {
                let mut refusal = refused_release(text::message(
                    "error-release-unread",
                    &[("url", Value::Text(url))],
                ));
                refusal.detail = Some(error.message.as_str().into());
                refusal
            })?;
            let name = read.feed.title.as_deref().unwrap_or(url);
            if !has_podcast_guid(&read.feed, &release.feed_guid) {
                return Err(refused_release(text::message(
                    "error-release-guid",
                    &[("name", Value::Text(name))],
                )));
            }
            if !has_music_medium(&read.feed) {
                return Err(refused_release(text::message(
                    "error-release-type",
                    &[("name", Value::Text(name))],
                )));
            }
            Ok(RemoteItem {
                medium: read.feed.medium.clone(),
                feed_guid: read.feed.podcast_guid.clone(),
                feed_url: Some(url.clone()),
                title: read.feed.title.clone(),
                ..RemoteItem::default()
            })
        })
        .collect()
}

fn check_music_index_limit(count: usize) -> Result<(), PublisherError> {
    if count > MUSIC_INDEX_RELEASE_LIMIT {
        return Err(refused_release(text::message(
            "error-release-limit",
            &[("count", Value::count(MUSIC_INDEX_RELEASE_LIMIT))],
        )));
    }
    Ok(())
}

/// The releases changed or kept by one artist selection
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArtistReleases {
    /// The changed releases in request sequence.
    pub changed: Vec<FeedId>,
    /// The releases that already have this artist, in request sequence.
    pub unchanged: Vec<FeedId>,
    /// The titles of the releases from Music Index that the step adds to the
    /// page, in request sequence.
    pub listed: Vec<String>,
}

/// Check the full selection. Give the result and the verified releases that
/// the page does not list yet.
fn check_artist_releases<'a>(
    collection: &Collection,
    library: Option<&Library>,
    artist: FeedId,
    releases: &[FeedId],
    music_index: &'a [RemoteItem],
) -> Result<(ArtistReleases, Vec<&'a RemoteItem>), PublisherError> {
    check_page_connector(collection, &super::check_publisher(collection, artist)?)?;
    if !roles(collection, artist)?.contains(&PublisherRole::Artist) {
        return Err(invalid("Select a page with the artist role."));
    }
    check_music_index_limit(music_index.len())?;
    if releases.is_empty() && music_index.is_empty() {
        return Err(invalid("Select at least one release."));
    }
    let feeds = models(collection, library)?;
    let mut seen = HashSet::new();
    let mut result = ArtistReleases {
        changed: Vec::new(),
        unchanged: Vec::new(),
        listed: Vec::new(),
    };
    for &release in releases {
        if !seen.insert(release) {
            return Err(invalid("Select each release only once."));
        }
        check_connector(&check_release(collection, release)?)?;
        let before = credits(collection, &feeds, release)?;
        if before
            .artist
            .iter()
            .chain(&before.other_artists)
            .any(|page| page.id != Some(artist))
        {
            return Err(invalid("Change a different artist in the release fields."));
        }
        if before.artist.is_some() {
            result.unchanged.push(release);
        } else {
            result.changed.push(release);
        }
    }
    let page = feeds
        .iter()
        .find(|(row, _)| row.id == artist)
        .and_then(|(_, model)| model.as_ref());
    let mut guids = HashSet::new();
    let mut unlisted = Vec::new();
    for item in music_index {
        let guid = item.feed_guid.as_deref();
        if !guids.insert(guid) {
            return Err(invalid("Select each release only once."));
        }
        // A read-only feed of the collection is permitted (ADR 0383 item 151).
        if let Some((row, model)) = feeds.iter().find(|(row, model)| {
            row.connector_id.is_some()
                && is_release(row.medium.as_deref())
                && (party_of(row, model.as_ref()).guid.as_deref() == guid
                    || row.podcast_guid.as_deref() == guid)
        }) {
            return Err(refused_release(text::message(
                "error-release-in-collection",
                &[(
                    "title",
                    Value::Words(&Words::new(|language| title(row, model.as_ref(), language))),
                )],
            )));
        }
        let party = super::Party {
            guid: item.feed_guid.clone(),
            url: item.feed_url.clone(),
            title: item.title.clone(),
        };
        let listed = page.is_some_and(|feed| {
            feed.remote_items
                .iter()
                .any(|entry| entry.item_guid.is_none() && names(&entry.value, &party))
        });
        if !listed {
            unlisted.push(item);
        }
    }
    Ok((result, unlisted))
}

/// Give the drafts for many release credits (ADR 0322 item 21)
/// Include each publisher that follows.
/// The hosted copy gives the model of a release with no draft.
///
/// # Errors
/// Gives a publisher error when the selection is invalid or a required draft cannot be read.
pub fn artist_release_drafts(
    collection: &Collection,
    library: Option<&Library>,
    artist: FeedId,
    releases: &[FeedId],
    music_index: &[RemoteItem],
) -> Result<Vec<FeedId>, PublisherError> {
    let (result, unlisted) =
        check_artist_releases(collection, library, artist, releases, music_index)?;
    let feeds = models(collection, library)?;
    // A release from Music Index changes only the page.
    let mut ids = Vec::from_iter((!unlisted.is_empty()).then_some(artist));
    for release in result.changed {
        ids.extend(credit_drafts_from_models(
            collection,
            &feeds,
            release,
            Some((PublisherRole::Artist, Some(artist))),
        )?);
    }
    ids.sort_by_key(|id| id.0);
    ids.dedup();
    Ok(ids)
}

/// Add releases to an artist in one Catalog step (ADR 0322 items 20 and 21)
/// Give releases of Music Index from [`verify_music_index_releases`]. Each one
/// changes only the page draft (ADR 0383 item 151).
/// The caller starts each required draft.
/// The hosted copy gives the model of a release with no draft.
///
/// # Errors
/// Gives a publisher error when the selection is invalid or a draft change fails.
/// An error puts back each database change.
pub fn add_releases_to_artist(
    collection: &Collection,
    library: Option<&Library>,
    artist: FeedId,
    releases: &[FeedId],
    music_index: &[RemoteItem],
    language: Language,
) -> Result<ArtistReleases, PublisherError> {
    catalog_change(collection, || {
        let (mut result, unlisted) =
            check_artist_releases(collection, library, artist, releases, music_index)?;
        for &release in &result.changed {
            change_release_page(collection, release, PublisherRole::Artist, Some(artist))?;
        }
        for item in unlisted {
            result.listed.push(
                item.title
                    .clone()
                    .unwrap_or_else(|| text::text(language, "untitled-feed", &[])),
            );
            list_on_page(
                collection,
                artist,
                item.clone(),
                Some(&[PublisherRole::Artist]),
            )?;
        }
        Ok(result)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xml::Document;

    fn release(links: &str) -> Feed {
        let xml = format!(
            r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><title>Release</title><podcast:publisher>{links}</podcast:publisher></channel></rss>"#
        );
        Feed::read(&Document::parse_bytes(xml.as_bytes()).unwrap()).unwrap()
    }

    #[test]
    fn credit_change_marks_follow_each_role() {
        let artist =
            r#"<podcast:remoteItem rel="artist" feedUrl="https://example.test/artist.xml"/>"#;
        let label = r#"<podcast:remoteItem rel="label" feedUrl="https://example.test/label.xml"/>"#;
        let publisher =
            r#"<podcast:remoteItem rel="hosting" feedUrl="https://example.test/publisher.xml"/>"#;
        let source = release(&format!("{artist}{label}"));
        let draft = release(&format!("{publisher}{artist}"));
        assert_eq!(
            changed_credit_roles(&[], &source, &draft),
            [PublisherRole::Label, PublisherRole::Hosting]
        );
        let reordered = release(&format!("{label}{artist}"));
        assert_eq!(changed_credit_roles(&[], &source, &reordered), []);
        assert_eq!(changed_credit_roles(&[], &source, &source), []);
        let no_identity = release(r#"<podcast:remoteItem rel="artist" title="Ann"/>"#);
        assert_eq!(changed_credit_roles(&[], &no_identity, &no_identity), []);
    }
}
