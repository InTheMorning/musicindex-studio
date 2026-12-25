//! Person feed drafts, credit links, confirmations, and declined credits.

use std::collections::HashSet;

use musicindex_publisher::link_state::LinkState;
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::change_set::{
    self, Cause, ChangeSet, CorrectMatch, Outcome, PersonOperation, RecipientKey,
};
use crate::collection::{
    Collection, CollectionError, CollectionErrorKind, ConnectorId, FeedId, FeedRow, PublisherRole,
    now,
};
use crate::connector::Connector;
use crate::feed::{
    CreditPlace, Entry, Feed, Person as Credit, Recipient, RemoteItem, Txt, ValueBlock,
};
use crate::link_state::LinkStateWords;
use crate::manual_upload::link_url;
use crate::people::{self, Person, PersonId, check_person, clear_merge_undo};
use crate::pipeline::{self, FirstValues, PipelineError, PipelineErrorKind};
use crate::roles;
use crate::xml::Document;

/// The link from a person to a feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonFeedRecord {
    /// The ID of the person feed.
    pub feed_id: FeedId,
    /// The confirmation text from the user.
    pub confirmation: String,
    /// The Unix time of the confirmation.
    pub confirmed_at: i64,
}

/// Give the person feed record when the person has one.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn person_feed(
    collection: &Collection,
    person: PersonId,
) -> Result<Option<PersonFeedRecord>, CollectionError> {
    Ok(collection
        .db()
        .query_row(
            "SELECT feed_id, confirmation, confirmed_at FROM person_feeds WHERE person_id = ?1",
            [person.0],
            |row| {
                Ok(PersonFeedRecord {
                    feed_id: FeedId(row.get(0)?),
                    confirmation: row.get(1)?,
                    confirmed_at: row.get(2)?,
                })
            },
        )
        .optional()?)
}

pub(crate) fn current_person_feed(
    collection: &Collection,
    person: PersonId,
) -> Result<Option<PersonFeedRecord>, CollectionError> {
    if let Some(record) = person_feed(collection, person)?
        && collection.feed(record.feed_id)?.medium.as_deref() == Some("person")
    {
        return Ok(Some(record));
    }
    Ok(None)
}

/// Give the person that has this feed.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn person_of_feed(
    collection: &Collection,
    feed: FeedId,
) -> Result<Option<PersonId>, CollectionError> {
    Ok(collection
        .db()
        .query_row(
            "SELECT person_id FROM person_feeds WHERE feed_id = ?1",
            [feed.0],
            |row| row.get(0).map(PersonId),
        )
        .optional()?)
}

/// Record the person, the person feed, and the confirmation.
///
/// # Errors
///
/// Gives an error when the confirmation is empty or the feed has a different `medium`.
/// Gives an error when the person or feed is missing or has a link.
/// Gives a [`CollectionError`] when SQLite fails.
pub fn set_person_feed(
    collection: &Collection,
    person: PersonId,
    feed: FeedId,
    confirmation: &str,
) -> Result<(), CollectionError> {
    if confirmation.trim().is_empty() {
        return Err(CollectionError::invalid("The confirmation is empty."));
    }

    collection.feed_creation_transaction(|| {
        let db = collection.db();
        db.execute(
            "DELETE FROM person_feeds WHERE person_id = ?1 AND feed_id IN
             (SELECT id FROM feeds WHERE medium IS NOT 'person')",
            [person.0],
        )?;
        let inserted = db.execute(
            "INSERT INTO person_feeds (person_id, feed_id, confirmation, confirmed_at)
             SELECT ?1, id, ?3, ?4 FROM feeds
             WHERE id = ?2 AND medium = 'person'
                 AND EXISTS (SELECT 1 FROM people WHERE id = ?1)
             ON CONFLICT DO NOTHING",
            params![person.0, feed.0, confirmation, now()],
        )?;
        if inserted != 0 {
            return clear_merge_undo(db, person);
        }
        if person_feed(collection, person)?.is_some() {
            return Err(CollectionError::with_kind(
                CollectionErrorKind::Conflict,
                "This person has a person feed.",
            ));
        }
        if person_of_feed(collection, feed)?.is_some() {
            return Err(CollectionError::with_kind(
                CollectionErrorKind::Conflict,
                "This feed has a person.",
            ));
        }
        check_person(db, person)?;
        collection.feed(feed)?;
        Err(CollectionError::invalid("Select a feed of type person."))
    })
}

/// Give the feeds that the Catalog shows: each feed that is not the person feed of a person.
///
/// An outside edit can change the medium of a linked feed. The Catalog then shows that feed.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn catalog_feeds(collection: &Collection) -> Result<Vec<FeedRow>, CollectionError> {
    let linked: HashSet<FeedId> = collection
        .db()
        .prepare("SELECT feed_id FROM person_feeds")?
        .query_map([], |row| row.get(0).map(FeedId))?
        .collect::<Result<_, _>>()?;
    Ok(collection
        .feeds()?
        .into_iter()
        .filter(|feed| !(linked.contains(&feed.id) && feed.medium.as_deref() == Some("person")))
        .collect())
}

/// Record the first decline of a credit for this person and release.
///
/// # Errors
///
/// Gives a [`CollectionError`] when the person or release is missing, or SQLite fails.
pub fn decline_credit(
    collection: &Collection,
    person: PersonId,
    release: FeedId,
) -> Result<(), CollectionError> {
    collection.feed_creation_transaction(|| {
        let db = collection.db();
        let inserted = db.execute(
            "INSERT INTO declined_person_credits (person_id, feed_id, declined_at)
             VALUES (?1, ?2, ?3) ON CONFLICT (person_id, feed_id) DO NOTHING",
            params![person.0, release.0, now()],
        )?;
        if inserted != 0 {
            clear_merge_undo(db, person)?;
        }
        Ok(())
    })
}

/// Tell if the user declined this credit.
///
/// # Errors
///
/// Gives a [`CollectionError`] when SQLite fails.
pub fn is_declined(
    collection: &Collection,
    person: PersonId,
    release: FeedId,
) -> Result<bool, CollectionError> {
    Ok(collection.db().query_row(
        "SELECT EXISTS (SELECT 1 FROM declined_person_credits WHERE person_id = ?1 AND feed_id = ?2)",
        params![person.0, release.0],
        |row| row.get(0),
    )?)
}

/// The values selected in the person feed sheet.
#[derive(Debug, Clone, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The sheet has four check boxes."
)]
pub struct MakePersonFeed {
    /// The permission check box.
    pub confirmed: bool,
    /// The file host of the person feed.
    pub host: ConnectorId,
    /// The path of the new feed on the file host.
    pub path: String,
    /// The check box for the official name.
    pub official_name: bool,
    /// The check box for the default picture.
    pub picture: bool,
    /// The selected website addresses.
    pub websites: Vec<String>,
    /// The selected Nostr keys.
    pub npubs: Vec<String>,
    /// The selected member pages.
    pub member_pages: Vec<FeedId>,
    /// The selected releases.
    pub releases: Vec<FeedId>,
    /// The check box for the default payment address.
    pub payment: bool,
}

/// The identity and address of the feed that gets the listings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonFeedChange {
    /// The feed that gets the listings.
    pub feed_id: FeedId,
    /// Marks a feed that this change set made.
    pub new: bool,
    /// The link for the credits.
    pub link: FeedLink,
    /// The pages selected for member links.
    pub member_pages: Vec<FeedId>,
}

/// The values of a credit link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedLink {
    /// The GUID of the feed.
    pub guid: String,
    /// The address of the feed, when available.
    pub url: Option<String>,
    /// The current address when the file host can change it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unstable_url: Option<String>,
}

impl FeedLink {
    fn read(collection: &Collection, row: &FeedRow, model: &Feed) -> Result<Self, PipelineError> {
        let url = link_url(collection, row)?;
        Ok(Self {
            guid: model
                .podcast_guid
                .clone()
                .filter(|guid| !guid.trim().is_empty())
                .ok_or_else(|| invalid("The person feed needs a GUID."))?,
            unstable_url: if url.is_none() {
                row.public_url.clone()
            } else {
                None
            },
            url,
        })
    }

    pub(crate) fn names(&self, feed: &Feed) -> bool {
        feed.podcast_guid
            .as_deref()
            .is_some_and(|guid| same_guid(guid, &self.guid))
    }

    pub(crate) fn points_here(&self, credit: &Credit) -> bool {
        credit
            .feed_guid
            .as_deref()
            .is_some_and(|guid| same_guid(guid, &self.guid))
    }

    fn accepts(&self, credit: &Credit) -> bool {
        accepts_credit(
            credit,
            Some(&self.guid),
            self.url.as_deref().or(self.unstable_url.as_deref()),
        )
    }

    pub(crate) fn set(&self, credit: &mut Credit) -> bool {
        if !self.accepts(credit) {
            return false;
        }
        let guid_changes = !self.points_here(credit);
        if guid_changes {
            credit.feed_guid = Some(self.guid.clone());
        }
        let url_changes = self.url.is_some() && credit.feed_url != self.url;
        if url_changes {
            credit.feed_url.clone_from(&self.url);
        }
        guid_changes || url_changes
    }

    pub(crate) fn set_credits(
        &self,
        credits: &mut [Entry<Credit>],
        matches: &CorrectMatch,
    ) -> bool {
        let mut changed = false;
        for entry in credits
            .iter_mut()
            .filter(|entry| matches.matches(&entry.value))
        {
            changed |= self.set(&mut entry.value);
        }
        changed
    }
}

fn accepts_credit(credit: &Credit, guid: Option<&str>, url: Option<&str>) -> bool {
    if let Some(credit_guid) = credit.feed_guid.as_deref().and_then(optional_text) {
        return guid.is_some_and(|guid| same_guid(guid, credit_guid));
    }
    credit
        .feed_url
        .as_deref()
        .and_then(optional_text)
        .is_none_or(|credit_url| url == Some(credit_url))
}

fn same_guid(left: &str, right: &str) -> bool {
    left.eq_ignore_ascii_case(right)
}

fn optional_text(text: &str) -> Option<&str> {
    Some(text).filter(|text| !text.trim().is_empty())
}

fn invalid(text: &str) -> PipelineError {
    PipelineError::new(PipelineErrorKind::InvalidOperation, text)
}

pub(crate) fn writable(row: &FeedRow) -> bool {
    row.connector_id.is_some() && row.path.is_some() && !row.host_deleted
}

pub(crate) fn is_release(row: &FeedRow, model: &Feed) -> bool {
    !matches!(
        model.medium.as_deref().or(row.medium.as_deref()),
        Some("publisher" | "person")
    )
}

pub(crate) fn member_role(person: &Person) -> (String, String) {
    if person.usual_role.trim().is_empty() {
        ("band member".into(), "music".into())
    } else {
        change_set::usual_role_and_group(person)
    }
}

fn matched_credits<'a>(
    model: &'a Feed,
    matches: &'a CorrectMatch,
) -> impl Iterator<Item = (CreditPlace, &'a Credit)> {
    model
        .credit_places()
        .into_iter()
        .filter(|(_, credit)| matches.matches(credit))
}

fn item_guid(place: &CreditPlace) -> Option<&str> {
    match place {
        CreditPlace::Channel => None,
        CreditPlace::Item { guid, .. } => optional_text(guid),
    }
}

fn agreed_role(credits: &[&Credit]) -> (Option<String>, Option<String>) {
    let Some(first) = credits.first() else {
        return (None, None);
    };
    let role = roles::normalize_role(first.role.as_deref());
    let group = roles::normalize_role(first.group.as_deref());
    if credits.iter().all(|credit| {
        roles::normalize_role(credit.role.as_deref()) == role
            && roles::normalize_role(credit.group.as_deref()) == group
    }) {
        (role.and(first.role.clone()), group.and(first.group.clone()))
    } else {
        (None, None)
    }
}

pub(crate) fn listing_address(
    collection: &Collection,
    row: &FeedRow,
    model: &Feed,
) -> Result<RemoteItem, CollectionError> {
    Ok(RemoteItem {
        feed_guid: model
            .podcast_guid
            .as_deref()
            .and_then(optional_text)
            .or_else(|| row.podcast_guid.as_deref().and_then(optional_text))
            .map(str::to_owned),
        feed_url: link_url(collection, row)?,
        ..RemoteItem::default()
    })
}

pub(crate) fn listings(
    base: RemoteItem,
    model: &Feed,
    matches: &CorrectMatch,
    link: &FeedLink,
) -> Vec<RemoteItem> {
    let credits: Vec<_> = matched_credits(model, matches)
        .filter(|(_, credit)| link.points_here(credit))
        .collect();
    let channel: Vec<_> = credits
        .iter()
        .filter_map(|(item, credit)| matches!(item, CreditPlace::Channel).then_some(*credit))
        .collect();
    if model.medium.as_deref() == Some("publisher") {
        return if channel.is_empty() {
            Vec::new()
        } else {
            vec![RemoteItem {
                medium: Some("publisher".into()),
                rel: Some("member".into()),
                ..base
            }]
        };
    }
    let listing = |item_guid, credits: &[&Credit]| {
        let (role, group) = agreed_role(credits);
        RemoteItem {
            item_guid,
            role,
            group,
            ..base.clone()
        }
    };
    if !channel.is_empty() {
        return vec![listing(None, &channel)];
    }
    let mut scopes: Vec<(&str, Vec<&Credit>)> = Vec::new();
    for (item, credit) in &credits {
        let Some(guid) = item_guid(item) else {
            let all: Vec<_> = credits.iter().map(|(_, credit)| *credit).collect();
            return vec![listing(None, &all)];
        };
        if let Some((_, scope)) = scopes.iter_mut().find(|(key, _)| *key == guid) {
            scope.push(*credit);
        } else {
            scopes.push((guid, vec![*credit]));
        }
    }
    scopes
        .into_iter()
        .map(|(guid, credits)| listing(Some(guid.to_owned()), &credits))
        .collect()
}

fn same_feed(left: &RemoteItem, right: &RemoteItem) -> bool {
    match (left.feed_guid.as_deref(), right.feed_guid.as_deref()) {
        (Some(left), Some(right)) => same_guid(left, right),
        _ => left.feed_url.is_some() && left.feed_url == right.feed_url,
    }
}

fn covers(listing: &RemoteItem, item_guid: Option<&str>) -> bool {
    listing
        .item_guid
        .as_deref()
        .is_none_or(|guid| item_guid == Some(guid))
}

pub(crate) fn add_listings(
    model: &mut Feed,
    listings: Vec<(RemoteItem, RemoteItem)>,
    known_guids: &HashSet<String>,
) -> bool {
    let mut changed = false;
    for (listing, reference) in listings {
        let matching = |entry: &Entry<RemoteItem>| {
            entry.value.rel == listing.rel
                && listing_names_feed(&entry.value, &reference, known_guids)
        };
        if model
            .remote_items
            .iter()
            .filter(|entry| matching(entry))
            .any(|entry| covers(&entry.value, listing.item_guid.as_deref()))
        {
            continue;
        }
        if listing.item_guid.is_none() {
            model.remote_items.retain(|entry| !matching(entry));
        }
        model.remote_items.push(Entry::new(listing));
        changed = true;
    }
    changed
}

fn read_model(
    collection: &Collection,
    id: FeedId,
    model: &mut impl FnMut(FeedId) -> Result<Option<Feed>, PipelineError>,
) -> Result<Option<Feed>, PipelineError> {
    match pipeline::draft_model(collection, id) {
        Ok((feed, _)) => Ok(Some(feed)),
        Err(error) if error.kind() == PipelineErrorKind::NoDraft => model(id),
        Err(error) => Err(error),
    }
}

/// The values that the person feed sheet can select.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetValues {
    /// The official name.
    pub name: String,
    /// The default picture.
    pub picture: Option<String>,
    /// The default website.
    pub website: Option<String>,
    /// The website addresses.
    pub websites: Vec<String>,
    /// The Nostr keys as npubs.
    pub npubs: Vec<String>,
    /// The member pages that Studio can write.
    pub member_pages: Vec<MemberPage>,
    /// The releases that credit the person.
    pub releases: Vec<CreditedRelease>,
    /// The default payment address.
    pub payment: Option<RecipientKey>,
}

/// A page with a membership of the person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MemberPage {
    /// The feed ID.
    pub feed_id: FeedId,
    /// The title of the page.
    pub title: String,
    /// The role of the credit, or the member role for a new credit.
    pub role: Option<String>,
}

/// A release with a credit of the person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CreditedRelease {
    /// The feed ID.
    pub feed_id: FeedId,
    /// The release title.
    pub title: String,
    /// Indicates that one or more matched credits point to a different feed.
    pub points_elsewhere: bool,
}

fn title(row: &FeedRow, model: Option<&Feed>) -> String {
    model
        .and_then(|feed| feed.title.as_ref())
        .or(row.title.as_ref())
        .cloned()
        .unwrap_or_else(|| "Untitled feed".into())
}

fn credited_models(
    collection: &Collection,
    matches: &CorrectMatch,
    model: &mut impl FnMut(FeedId) -> Result<Option<Feed>, PipelineError>,
) -> Result<Vec<(FeedRow, Feed)>, PipelineError> {
    let mut releases = Vec::new();
    for row in collection.feeds()? {
        if writable(&row)
            && let Some(feed) = read_model(collection, row.id, model)?
            && is_release(&row, &feed)
            && matched_credits(&feed, matches).next().is_some()
        {
            let address = listing_address(collection, &row, &feed)?;
            if address.feed_guid.is_some() || address.feed_url.is_some() {
                releases.push((row, feed));
            }
        }
    }
    Ok(releases)
}

/// Give the sheet values from People and the local feed models.
///
/// # Errors
///
/// Gives an error when a collection read or a model read fails.
pub fn sheet_values(
    collection: &Collection,
    person: &Person,
    mut model: impl FnMut(FeedId) -> Result<Option<Feed>, PipelineError>,
) -> Result<SheetValues, PipelineError> {
    let (guid, url) = match current_person_feed(collection, person.id)? {
        Some(record) => {
            let row = collection.feed(record.feed_id)?;
            let guid = read_model(collection, row.id, &mut model)?
                .and_then(|feed| feed.podcast_guid)
                .or(row.podcast_guid);
            (guid, row.public_url)
        }
        None => (None, None),
    };
    let accepts = |credit: &Credit| accepts_credit(credit, guid.as_deref(), url.as_deref());
    let matches = CorrectMatch::for_person(person);
    let releases = credited_models(collection, &matches, &mut model)?
        .into_iter()
        .map(|(row, feed)| CreditedRelease {
            feed_id: row.id,
            title: title(&row, Some(&feed)),
            points_elsewhere: matched_credits(&feed, &matches).any(|(_, credit)| !accepts(credit)),
        })
        .collect();
    let (role, _) = member_role(person);
    let mut member_pages = Vec::new();
    for &id in &person.members {
        let row = collection.feed(id)?;
        if !writable(&row)
            || row.medium.as_deref() != Some("publisher")
            || row.publisher_roles.contains(&PublisherRole::Label)
                && !row.publisher_roles.contains(&PublisherRole::Artist)
        {
            continue;
        }
        let feed = read_model(collection, id, &mut model)?;
        // A member link needs the GUID of the page.
        let guid = feed
            .as_ref()
            .map_or(&row.podcast_guid, |feed| &feed.podcast_guid);
        if guid.as_deref().and_then(optional_text).is_none() {
            continue;
        }
        let existing_credit = feed
            .as_ref()
            .into_iter()
            .flat_map(|feed| &feed.persons)
            .map(|entry| &entry.value)
            .filter(|credit| matches.matches(credit))
            .min_by_key(|credit| !accepts(credit));
        member_pages.push(MemberPage {
            feed_id: id,
            title: title(&row, feed.as_ref()),
            role: existing_credit.map_or_else(
                || Some(role.clone()),
                |credit| {
                    credit
                        .role
                        .as_deref()
                        .and_then(optional_text)
                        .map(str::to_owned)
                },
            ),
        });
    }
    let mut websites: Vec<_> = person
        .websites
        .iter()
        .map(|value| value.value.clone())
        .collect();
    if let Some(default) = optional_text(&person.href)
        && !websites.iter().any(|value| value == default)
    {
        websites.insert(0, default.to_owned());
    }
    let lookups = change_set::lookup_map(collection)?;
    Ok(SheetValues {
        name: person.name.clone(),
        picture: optional_text(&person.img).map(str::to_owned),
        website: optional_text(&person.href).map(str::to_owned),
        websites,
        npubs: person
            .keys
            .iter()
            .filter_map(|key| crate::nostr_events::npub_text(&key.npub))
            .collect(),
        member_pages,
        releases,
        payment: people::default_address(person, &lookups),
    })
}

fn check_selection(request: &MakePersonFeed, sheet: &SheetValues) -> Result<(), PipelineError> {
    if (request.picture && sheet.picture.is_none())
        || (request.payment && sheet.payment.is_none())
        || request
            .websites
            .iter()
            .any(|value| !sheet.websites.contains(value))
        || request.npubs.iter().any(|key| !sheet.npubs.contains(key))
        || request
            .member_pages
            .iter()
            .any(|id| !sheet.member_pages.iter().any(|page| page.feed_id == *id))
        || request
            .releases
            .iter()
            .any(|id| !sheet.releases.iter().any(|release| release.feed_id == *id))
    {
        return Err(invalid(
            "A selected value is not available for this person.",
        ));
    }
    Ok(())
}

fn payment_block(person: &Person, key: RecipientKey) -> ValueBlock {
    let kind = change_set::wallet_type(person, &key);
    ValueBlock {
        value_type: Some("lightning".into()),
        method: Some(
            if kind == "lnaddress" {
                "lnaddress"
            } else {
                "keysend"
            }
            .into(),
        ),
        recipients: vec![Entry::new(Recipient {
            name: Some(person.name.clone()),
            recipient_type: Some(kind),
            address: Some(key.address),
            custom_key: key.custom_key,
            custom_value: key.custom_value,
            split: Some("100".into()),
            ..Recipient::default()
        })],
        ..ValueBlock::default()
    }
}

/// Make a person feed and draft the selected links for Review.
///
/// # Errors
///
/// Gives an error when confirmation or selection fails, or a draft cannot be made.
pub fn make_person_feed(
    collection: &Collection,
    start: &mut dyn FnMut(FeedId) -> Result<(), String>,
    person: PersonId,
    request: &MakePersonFeed,
    connector: &dyn Connector,
    mut model: impl FnMut(FeedId) -> Result<Option<Feed>, PipelineError>,
) -> Result<ChangeSet, PipelineError> {
    if !request.confirmed {
        return Err(invalid("Confirm permission to keep this person feed."));
    }
    collection.feed_creation_transaction(|| {
        if current_person_feed(collection, person)?.is_some() {
            return Err(invalid("This person has a person feed."));
        }
        let person = people::person(collection, person)?;
        let sheet = sheet_values(collection, &person, &mut model)?;
        check_selection(request, &sheet)?;
        let website = sheet
            .website
            .filter(|website| request.websites.contains(website));
        let values = FirstValues {
            image: sheet.picture.filter(|_| request.picture),
            website,
            channel_values: sheet
                .payment
                .filter(|_| request.payment)
                .map(|key| payment_block(&person, key))
                .into_iter()
                .collect(),
            ..FirstValues::default()
        };
        let id = pipeline::new_feed_with(
            collection,
            connector,
            request.host,
            &request.path,
            &person.name,
            "",
            "person",
            &values,
        )?;
        let confirmation = format!("I am {0}, or {0} asked me to keep their feed.", person.name);
        set_person_feed(collection, person.id, id, &confirmation)?;
        let row = collection.feed(id)?;
        let (feed, _) = pipeline::draft_model(collection, id)?;
        let link = FeedLink::read(collection, &row, &feed)?;
        if !request.websites.is_empty() || !request.npubs.is_empty() {
            pipeline::edit_draft(collection, id, |feed| {
                let mut websites = HashSet::new();
                for website in request
                    .websites
                    .iter()
                    .filter(|site| Some(*site) != values.website.as_ref())
                {
                    if websites.insert(website) {
                        feed.atom_links
                            .push(Entry::new(change_set::alternate_link(website)));
                    }
                }
                let mut npubs = HashSet::new();
                for key in &request.npubs {
                    if npubs.insert(key) {
                        feed.txts.push(Entry::new(Txt {
                            purpose: Some("npub".into()),
                            value: key.clone(),
                        }));
                    }
                }
            })?;
        }
        let feeds: Vec<_> = std::iter::once(id)
            .chain(request.releases.iter().copied())
            .chain(request.member_pages.iter().copied())
            .collect();
        let operation = PersonOperation::LinkPersonFeed {
            target: PersonFeedChange {
                feed_id: id,
                new: true,
                link,
                member_pages: request.member_pages.clone(),
            },
        };
        change_set::make_person_change_set(collection, start, person.id, &operation, &feeds)
    })
}

/// Draft each half of a release link to an existing person feed.
///
/// # Errors
///
/// Gives an error when the person feed cannot receive the listing or a draft fails.
pub fn add_to_person_feed(
    collection: &Collection,
    start: &mut dyn FnMut(FeedId) -> Result<(), String>,
    person: PersonId,
    release: FeedId,
    mut model: impl FnMut(FeedId) -> Result<Option<Feed>, PipelineError>,
) -> Result<ChangeSet, PipelineError> {
    collection.feed_creation_transaction(|| {
        let record = current_person_feed(collection, person)?
            .ok_or_else(|| invalid("This person has no person feed."))?;
        let row = collection.feed(record.feed_id)?;
        let feed = read_model(collection, record.feed_id, &mut model)?
            .ok_or_else(|| invalid("The person feed has no local copy."))?;
        if feed.medium.as_deref() != Some("person") || !writable(&row) {
            return Err(invalid("Studio cannot write the person feed."));
        }
        let release_row = collection.feed(release)?;
        let release_model = read_model(collection, release, &mut model)?
            .ok_or_else(|| invalid("The release has no local copy."))?;
        let profile = people::person(collection, person)?;
        if !is_release(&release_row, &release_model)
            || matched_credits(&release_model, &CorrectMatch::for_person(&profile))
                .next()
                .is_none()
        {
            return Err(invalid("Select a release that credits this person."));
        }
        let link = FeedLink::read(collection, &row, &feed)?;
        let operation = PersonOperation::LinkPersonFeed {
            target: PersonFeedChange {
                feed_id: row.id,
                new: false,
                link,
                member_pages: Vec::new(),
            },
        };
        let set = change_set::make_person_change_set(
            collection,
            start,
            person,
            &operation,
            &[release, row.id],
        )?;
        if set.feeds.iter().any(|feed| {
            feed.feed_id == row.id
                && matches!(
                    feed.outcome,
                    Outcome::NotChanged {
                        cause: Cause::CannotStart(_) | Cause::InOpenChangeSet,
                        ..
                    }
                )
        }) {
            return Err(invalid("Studio cannot start a change to the person feed."));
        }
        Ok(set)
    })
}

/// The list of planned writes that the sheet shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WriteList {
    /// The number of feeds that change.
    pub count: usize,
    /// The lines that name the changes.
    pub lines: Vec<String>,
}

fn article(role: &str) -> &'static str {
    if role.starts_with(['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U']) {
        "an"
    } else {
        "a"
    }
}

/// Calculate the writes from the selected values and the local feed models.
///
/// # Errors
///
/// Gives an error when the selection or a model is invalid, or a collection read fails.
pub fn write_list(
    collection: &Collection,
    person: &Person,
    request: &MakePersonFeed,
    mut model: impl FnMut(FeedId) -> Result<Option<Feed>, PipelineError>,
) -> Result<WriteList, PipelineError> {
    let sheet = sheet_values(collection, person, &mut model)?;
    check_selection(request, &sheet)?;
    let busy: HashSet<_> = change_set::change_sets(collection)?
        .into_iter()
        .flat_map(|set| set.feeds)
        .filter(|row| row.outcome.is_changed() && row.written_at.is_none())
        .map(|row| row.feed_id)
        .collect();
    let matches = CorrectMatch::for_person(person);
    let mut releases = 0;
    for id in request.releases.iter().copied().collect::<HashSet<_>>() {
        if !busy.contains(&id)
            && writable(&collection.feed(id)?)
            && let Some(feed) = read_model(collection, id, &mut model)?
            && matched_credits(&feed, &matches)
                .any(|(_, credit)| accepts_credit(credit, None, None))
        {
            releases += 1;
        }
    }
    let mut lines = vec![format!("A new feed: {} (person)", sheet.name)];
    if releases > 0 {
        let word = if releases == 1 { "release" } else { "releases" };
        lines.push(format!(
            "{releases} {word}: the credit of {} gets the address of the person feed. No split changes.",
            sheet.name
        ));
    }
    let mut count = 1 + releases;
    for page in sheet.member_pages.iter().filter(|page| {
        request.member_pages.contains(&page.feed_id) && !busy.contains(&page.feed_id)
    }) {
        let feed = read_model(collection, page.feed_id, &mut model)?;
        let mut credits = feed
            .iter()
            .flat_map(|feed| &feed.persons)
            .filter(|entry| matches.matches(&entry.value))
            .peekable();
        if credits.peek().is_none() {
            let (role, _) = member_role(person);
            lines.push(format!(
                "{}: {} as {} {}",
                page.title,
                sheet.name,
                article(&role),
                role
            ));
        } else if credits.any(|entry| accepts_credit(&entry.value, None, None)) {
            lines.push(format!(
                "{}: the credit of {} gets the address of the person feed.",
                page.title, sheet.name
            ));
        } else {
            continue;
        }
        count += 1;
    }
    Ok(WriteList { count, lines })
}

/// The state of the person feed section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Section {
    /// The person has no person feed.
    NoPersonFeed,
    /// The person has a person feed.
    PersonFeed {
        /// The person feed ID.
        feed_id: FeedId,
        /// The name of the file host.
        host_name: Option<String>,
        /// The time of the last write in Unix seconds.
        written_at: Option<i64>,
        /// The number of listed releases.
        release_count: usize,
        /// The listed pages.
        pages: Vec<ListedPage>,
    },
}

/// One publisher page that the person feed lists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListedPage {
    /// The ID of the page, when it is in the collection.
    pub feed_id: Option<FeedId>,
    /// The title of the page, when available.
    pub title: Option<String>,
    /// The GUID of the page.
    pub guid: Option<String>,
    /// The address of the page.
    pub url: Option<String>,
    /// The relation of the page to the person feed.
    pub rel: Option<String>,
}

pub(crate) fn reference(row: &FeedRow, model: Option<&Feed>) -> RemoteItem {
    RemoteItem {
        feed_guid: model
            .and_then(|feed| feed.podcast_guid.clone())
            .or_else(|| row.podcast_guid.clone())
            .or_else(|| row.known_guid.clone()),
        feed_url: row.public_url.clone(),
        ..RemoteItem::default()
    }
}

pub(crate) fn collection_references(
    collection: &Collection,
    rows: &[FeedRow],
) -> Result<Vec<RemoteItem>, CollectionError> {
    rows.iter()
        .map(|row| {
            let mut reference = reference(row, None);
            if reference.feed_guid.is_none()
                && let Some(draft) = collection.draft(row.id)?
                && let Ok(doc) = Document::parse_bytes(&draft.draft_xml)
                && let Ok(feed) = Feed::read(&doc)
            {
                reference.feed_guid = feed.podcast_guid;
            }
            Ok(reference)
        })
        .collect()
}

/// Give the section state from the collection and local person feed model.
///
/// # Errors
///
/// Gives an error when a collection read or a model read fails.
pub fn section(
    collection: &Collection,
    person: PersonId,
    mut model: impl FnMut(FeedId) -> Result<Option<Feed>, PipelineError>,
) -> Result<Section, PipelineError> {
    let Some(record) = current_person_feed(collection, person)? else {
        return Ok(Section::NoPersonFeed);
    };
    let row = collection.feed(record.feed_id)?;
    let host_name = row
        .connector_id
        .map(|id| collection.connector(id).map(|host| host.name))
        .transpose()?;
    let written_at = collection.feed_write(row.id)?.map(|write| write.written_at);
    let rows = collection.feeds()?;
    let references = collection_references(collection, &rows)?;
    let guids = known_guids(&references);
    let mut releases = HashSet::new();
    let mut outside_releases = Vec::<RemoteItem>::new();
    let mut pages = Vec::new();
    if let Some(feed) = read_model(collection, row.id, &mut model)? {
        for entry in feed.remote_items {
            let listing = entry.value;
            if listing.medium.as_deref() == Some("publisher") {
                let mut page = None;
                let mut page_model = None;
                for other in rows
                    .iter()
                    .filter(|row| row.medium.as_deref() == Some("publisher"))
                {
                    let feed = read_model(collection, other.id, &mut model)?;
                    if listing_names_feed(&listing, &reference(other, feed.as_ref()), &guids) {
                        page = Some(other);
                        page_model = feed;
                        break;
                    }
                }
                pages.push(ListedPage {
                    feed_id: page.map(|row| row.id),
                    title: page
                        .map(|row| title(row, page_model.as_ref()))
                        .or(listing.title),
                    guid: listing.feed_guid,
                    url: listing.feed_url,
                    rel: listing.rel,
                });
            } else if let Some((release, _)) = rows
                .iter()
                .zip(&references)
                .find(|(_, reference)| listing_names_feed(&listing, reference, &guids))
            {
                releases.insert(release.id);
            } else if !outside_releases
                .iter()
                .any(|release| same_feed(release, &listing))
            {
                outside_releases.push(listing);
            }
        }
    }
    Ok(Section::PersonFeed {
        feed_id: row.id,
        host_name,
        written_at,
        release_count: releases.len() + outside_releases.len(),
        pages,
    })
}

/// A release credit with no listing in the person feed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NewCreditRow {
    /// The release feed ID.
    pub feed_id: FeedId,
    /// The sentence that describes the credit.
    pub text: String,
}

/// Give each release with an eligible credit that has no listing.
///
/// # Errors
///
/// Gives an error when a collection read or a model read fails.
pub fn new_credits(
    collection: &Collection,
    person: &Person,
    mut model: impl FnMut(FeedId) -> Result<Option<Feed>, PipelineError>,
) -> Result<Vec<NewCreditRow>, PipelineError> {
    let Some(record) = current_person_feed(collection, person.id)? else {
        return Ok(Vec::new());
    };
    let Some(feed) = read_model(collection, record.feed_id, &mut model)? else {
        return Ok(Vec::new());
    };
    let link = FeedLink::read(collection, &collection.feed(record.feed_id)?, &feed)?;
    let guids = known_guids(&collection_references(collection, &collection.feeds()?)?);
    let matches = CorrectMatch::for_person(person);
    let mut rows = Vec::new();
    for (row, release) in credited_models(collection, &matches, &mut model)? {
        if is_declined(collection, person.id, row.id)? {
            continue;
        }
        let reference = reference(&row, Some(&release));
        let mut missing = matched_credits(&release, &matches).filter_map(|(item, credit)| {
            let item_guid = item_guid(&item);
            (link.accepts(credit)
                && !feed.remote_items.iter().any(|entry| {
                    listing_names_feed(&entry.value, &reference, &guids)
                        && covers(&entry.value, item_guid)
                }))
            .then_some(credit)
        });
        if let Some(credit) = missing.next() {
            let release = title(&row, Some(&release));
            let mut text = format!("{release} credits {}", person.name);
            if let Some(role) = credit.role.as_deref().and_then(optional_text) {
                text.push_str(" as ");
                text.push_str(role);
            }
            rows.push(NewCreditRow {
                feed_id: row.id,
                text,
            });
        }
    }
    Ok(rows)
}

/// The link state of one credit of the person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CreditLinkState {
    /// The feed with the credit.
    pub feed_id: FeedId,
    /// The position of the credit in the feed.
    pub place: CreditPlace,
    /// The words and marker of the link state.
    pub state: LinkStateWords,
    /// The type of page that has the listing.
    pub source: Option<&'static str>,
}

fn source_of(row: &FeedRow, feed: &Feed) -> Option<&'static str> {
    match row.medium.as_deref().or(feed.medium.as_deref()) {
        Some("person") => Some("person feed"),
        Some("publisher") if row.publisher_roles.iter().min() == Some(&PublisherRole::Label) => {
            Some("label page")
        }
        Some("publisher") => Some("artist page"),
        _ => None,
    }
}

struct ListingSource<'a> {
    feed: &'a RemoteItem,
    kind: &'static str,
    listings: &'a [Entry<RemoteItem>],
    linked_to_person: bool,
}

pub(crate) fn known_guids(references: &[RemoteItem]) -> HashSet<String> {
    references
        .iter()
        .filter_map(|reference| reference.feed_guid.as_deref().and_then(optional_text))
        .map(str::to_ascii_lowercase)
        .collect()
}

fn listing_names_feed(
    listing: &RemoteItem,
    feed: &RemoteItem,
    known_guids: &HashSet<String>,
) -> bool {
    if let Some(guid) = listing.feed_guid.as_deref() {
        // A draft can have a GUID that the collection does not have.
        if feed
            .feed_guid
            .as_deref()
            .is_some_and(|id| same_guid(id, guid))
        {
            return true;
        }
        if known_guids.contains(&guid.to_ascii_lowercase()) {
            return false;
        }
    }
    listing.feed_url.is_some() && listing.feed_url == feed.feed_url
}

fn credit_state(
    credit: &Credit,
    item_guid: Option<&str>,
    reference: &RemoteItem,
    sources: &[ListingSource<'_>],
    known_guids: &HashSet<String>,
) -> (LinkState, Option<&'static str>) {
    let guid = credit.feed_guid.as_deref().and_then(optional_text);
    let url = credit.feed_url.as_deref().and_then(optional_text);
    let target =
        if let Some(guid) = guid.filter(|guid| known_guids.contains(&guid.to_ascii_lowercase())) {
            sources.iter().position(|source| {
                source
                    .feed
                    .feed_guid
                    .as_deref()
                    .is_some_and(|id| same_guid(id, guid))
            })
        } else {
            url.and_then(|url| {
                sources
                    .iter()
                    .position(|source| source.feed.feed_url.as_deref() == Some(url))
            })
        };
    let has_half_a = guid.is_some() || url.is_some();
    let mut claim = None;
    for (index, source) in sources.iter().enumerate() {
        if (has_half_a && target != Some(index)) || (!has_half_a && !source.linked_to_person) {
            continue;
        }
        for entry in source.listings.iter().filter(|entry| {
            listing_names_feed(&entry.value, reference, known_guids)
                && covers(&entry.value, item_guid)
        }) {
            if !has_half_a {
                return (LinkState::Claim, Some(source.kind));
            }
            let role = credit.role.as_deref().and_then(optional_text);
            let listing_role = entry.value.role.as_deref().and_then(optional_text);
            if let Some(role) = roles::normalize_role(role)
                && Some(role) == roles::normalize_role(listing_role)
            {
                return (LinkState::Confirmed, Some(source.kind));
            }
            claim = Some(source.kind);
        }
    }
    if let Some(source) = claim {
        (LinkState::RoleFromRelease, Some(source))
    } else if has_half_a {
        (LinkState::Claim, None)
    } else {
        (LinkState::Name, None)
    }
}

/// Give the state of each credit from the two local feed models.
///
/// # Errors
///
/// Gives an error when a collection read or a model read fails.
pub fn credit_link_states(
    collection: &Collection,
    person: &Person,
    mut model: impl FnMut(FeedId) -> Result<Option<Feed>, PipelineError>,
) -> Result<Vec<CreditLinkState>, PipelineError> {
    let matches = CorrectMatch::for_person(person);
    let person_feed = current_person_feed(collection, person.id)?.map(|record| record.feed_id);
    let rows = collection.feeds()?;
    let guids = known_guids(&collection_references(collection, &rows)?);
    let mut feeds = Vec::new();
    for row in rows {
        if let Some(feed) = read_model(collection, row.id, &mut model)? {
            feeds.push((reference(&row, Some(&feed)), row, feed));
        }
    }
    let sources: Vec<_> = feeds
        .iter()
        .filter_map(|(reference, row, feed)| {
            let kind = source_of(row, feed)?;
            let linked_to_person = Some(row.id) == person_feed
                || person.members.contains(&row.id)
                || person.pages.iter().any(|page| {
                    reference
                        .feed_guid
                        .as_deref()
                        .is_some_and(|guid| same_guid(guid, &page.feed_guid))
                });
            Some(ListingSource {
                feed: reference,
                kind,
                listings: &feed.remote_items,
                linked_to_person,
            })
        })
        .collect();
    let mut states = Vec::new();
    for (reference, row, feed) in &feeds {
        for (item, credit) in matched_credits(feed, &matches) {
            let guid = item_guid(&item);
            let (state, source) = credit_state(credit, guid, reference, &sources, &guids);
            let roles = credit.role.as_deref().into_iter().collect::<Vec<_>>();
            states.push(CreditLinkState {
                feed_id: row.id,
                place: item,
                state: LinkStateWords::new(state, &roles),
                source,
            });
        }
    }
    Ok(states)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::people::{
        PersonFields, add_person, merge_people, remove_feed, remove_person, undo_delete, undo_merge,
    };

    const CONFIRMATION: &str = "I have permission to keep this feed.";

    fn person(collection: &Collection, name: &str) -> PersonId {
        add_person(
            collection,
            &PersonFields {
                name: name.to_owned(),
                ..PersonFields::default()
            },
        )
        .unwrap()
    }

    fn feed(collection: &mut Collection, medium: &str) -> FeedId {
        let id = collection.add_feed(None, None).unwrap();
        collection.set_new_feed(id, "A feed", medium).unwrap();
        id
    }

    #[test]
    fn set_person_feed_refuses_an_empty_confirmation() {
        let mut collection = Collection::open_in_memory().unwrap();
        let ann = person(&collection, "Ann");
        let id = feed(&mut collection, "person");
        for text in ["", " \t"] {
            let error = set_person_feed(&collection, ann, id, text).unwrap_err();
            assert_eq!(error.kind(), CollectionErrorKind::Invalid);
        }
        assert_eq!(person_feed(&collection, ann).unwrap(), None);
    }

    #[test]
    fn set_person_feed_refuses_a_person_with_a_feed() {
        let mut collection = Collection::open_in_memory().unwrap();
        let ann = person(&collection, "Ann");
        let first = feed(&mut collection, "person");
        let second = feed(&mut collection, "person");
        set_person_feed(&collection, ann, first, CONFIRMATION).unwrap();
        let error = set_person_feed(&collection, ann, second, CONFIRMATION).unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::Conflict);
        assert_eq!(person_of_feed(&collection, first).unwrap(), Some(ann));
        assert_eq!(person_of_feed(&collection, second).unwrap(), None);
    }

    #[test]
    fn set_person_feed_refuses_a_feed_that_has_a_person() {
        let mut collection = Collection::open_in_memory().unwrap();
        let ann = person(&collection, "Ann");
        let ben = person(&collection, "Ben");
        let id = feed(&mut collection, "person");
        set_person_feed(&collection, ann, id, CONFIRMATION).unwrap();
        let error = set_person_feed(&collection, ben, id, CONFIRMATION).unwrap_err();
        assert_eq!(error.kind(), CollectionErrorKind::Conflict);
        assert_eq!(person_of_feed(&collection, id).unwrap(), Some(ann));
        assert_eq!(person_feed(&collection, ben).unwrap(), None);
    }

    #[test]
    fn set_person_feed_refuses_other_media_and_a_missing_medium() {
        let mut collection = Collection::open_in_memory().unwrap();
        let ann = person(&collection, "Ann");
        let release = feed(&mut collection, "music");
        let no_medium = collection.add_feed(None, None).unwrap();
        for id in [release, no_medium] {
            let error = set_person_feed(&collection, ann, id, CONFIRMATION).unwrap_err();
            assert_eq!(error.kind(), CollectionErrorKind::Invalid);
        }
        assert_eq!(person_feed(&collection, ann).unwrap(), None);
    }

    #[test]
    fn catalog_has_releases_and_unlinked_person_feeds() {
        let mut collection = Collection::open_in_memory().unwrap();
        let ann = person(&collection, "Ann");
        let linked = feed(&mut collection, "person");
        let unlinked = feed(&mut collection, "person");
        let release = feed(&mut collection, "music");
        set_person_feed(&collection, ann, linked, CONFIRMATION).unwrap();
        let ids: Vec<_> = catalog_feeds(&collection)
            .unwrap()
            .into_iter()
            .map(|row| row.id)
            .collect();
        assert_eq!(ids, [unlinked, release]);
    }

    #[test]
    fn merge_moves_the_only_person_feed_and_undo_restores_its_record() {
        let mut collection = Collection::open_in_memory().unwrap();
        let ann = person(&collection, "Ann");
        let ben = person(&collection, "Ben");
        let id = feed(&mut collection, "person");
        set_person_feed(&collection, ben, id, CONFIRMATION).unwrap();
        let before = person_feed(&collection, ben).unwrap().unwrap();
        assert_eq!(before.confirmation, CONFIRMATION);
        assert!(before.confirmed_at > 0);

        merge_people(&collection, ann, ben).unwrap();
        assert_eq!(
            person_feed(&collection, ann).unwrap().as_ref(),
            Some(&before)
        );
        assert_eq!(person_feed(&collection, ben).unwrap(), None);
        undo_merge(&collection, ann).unwrap();
        assert_eq!(person_feed(&collection, ann).unwrap(), None);
        assert_eq!(person_feed(&collection, ben).unwrap(), Some(before));
    }

    #[test]
    fn merge_keeps_the_first_feed_and_combines_declines_and_undo_restores_each() {
        let mut collection = Collection::open_in_memory().unwrap();
        let ann = person(&collection, "Ann");
        let ben = person(&collection, "Ben");
        let first = feed(&mut collection, "person");
        let second = feed(&mut collection, "person");
        let shared = feed(&mut collection, "music");
        let other = feed(&mut collection, "music");
        set_person_feed(&collection, ann, first, CONFIRMATION).unwrap();
        set_person_feed(&collection, ben, second, "I keep this feed.").unwrap();
        let before = [ann, ben].map(|id| person_feed(&collection, id).unwrap());
        decline_credit(&collection, ann, shared).unwrap();
        decline_credit(&collection, ben, shared).unwrap();
        decline_credit(&collection, ben, other).unwrap();

        merge_people(&collection, ann, ben).unwrap();
        assert_eq!(person_feed(&collection, ann).unwrap(), before[0]);
        assert_eq!(person_of_feed(&collection, second).unwrap(), None);
        assert!(is_declined(&collection, ann, shared).unwrap());
        assert!(is_declined(&collection, ann, other).unwrap());
        assert!(!is_declined(&collection, ben, shared).unwrap());
        undo_merge(&collection, ann).unwrap();
        assert_eq!(
            [ann, ben].map(|id| person_feed(&collection, id).unwrap()),
            before
        );
        assert!(is_declined(&collection, ann, shared).unwrap());
        assert!(is_declined(&collection, ben, shared).unwrap());
        assert!(is_declined(&collection, ben, other).unwrap());
        assert!(!is_declined(&collection, ann, other).unwrap());
    }

    #[test]
    fn undo_person_removal_restores_the_feed_record_and_decline() {
        let mut collection = Collection::open_in_memory().unwrap();
        let ann = person(&collection, "Ann");
        let id = feed(&mut collection, "person");
        let release = feed(&mut collection, "music");
        set_person_feed(&collection, ann, id, CONFIRMATION).unwrap();
        decline_credit(&collection, ann, release).unwrap();
        let before = person_feed(&collection, ann).unwrap();

        remove_person(&collection, ann).unwrap();
        assert!(collection.feed(id).is_ok());
        assert_eq!(person_of_feed(&collection, id).unwrap(), None);
        assert!(!is_declined(&collection, ann, release).unwrap());
        undo_delete(&collection).unwrap();
        assert_eq!(person_feed(&collection, ann).unwrap(), before);
        assert!(is_declined(&collection, ann, release).unwrap());
    }

    #[test]
    fn undo_feed_removal_restores_person_feed_records_and_release_declines() {
        let mut collection = Collection::open_in_memory().unwrap();
        let ann = person(&collection, "Ann");
        let id = feed(&mut collection, "person");
        let release = feed(&mut collection, "music");
        set_person_feed(&collection, ann, id, CONFIRMATION).unwrap();
        decline_credit(&collection, ann, release).unwrap();
        let before = person_feed(&collection, ann).unwrap();

        remove_feed(&collection, id).unwrap();
        assert_eq!(person_feed(&collection, ann).unwrap(), None);
        undo_delete(&collection).unwrap();
        assert_eq!(person_feed(&collection, ann).unwrap(), before);

        remove_feed(&collection, release).unwrap();
        assert!(!is_declined(&collection, ann, release).unwrap());
        undo_delete(&collection).unwrap();
        assert!(is_declined(&collection, ann, release).unwrap());
    }

    #[test]
    fn an_undo_keeps_a_person_feed_link_that_the_user_made_after_the_removal() {
        let mut collection = Collection::open_in_memory().unwrap();
        let ann = person(&collection, "Ann");
        let ben = person(&collection, "Ben");
        let first = feed(&mut collection, "person");
        let second = feed(&mut collection, "person");
        set_person_feed(&collection, ann, first, CONFIRMATION).unwrap();

        remove_feed(&collection, first).unwrap();
        set_person_feed(&collection, ann, second, CONFIRMATION).unwrap();
        undo_delete(&collection).unwrap();
        assert!(collection.feed(first).is_ok());
        assert_eq!(person_of_feed(&collection, first).unwrap(), None);
        assert_eq!(person_of_feed(&collection, second).unwrap(), Some(ann));

        remove_person(&collection, ann).unwrap();
        set_person_feed(&collection, ben, second, CONFIRMATION).unwrap();
        undo_delete(&collection).unwrap();
        assert_eq!(person_feed(&collection, ann).unwrap(), None);
        assert_eq!(person_of_feed(&collection, second).unwrap(), Some(ben));
    }

    #[test]
    fn a_merge_undo_keeps_a_link_of_the_free_feed_to_a_third_person() {
        let mut collection = Collection::open_in_memory().unwrap();
        let [ann, ben, cat] = ["Ann", "Ben", "Cat"].map(|name| person(&collection, name));
        let first = feed(&mut collection, "person");
        let second = feed(&mut collection, "person");
        set_person_feed(&collection, ann, first, CONFIRMATION).unwrap();
        set_person_feed(&collection, ben, second, CONFIRMATION).unwrap();

        merge_people(&collection, ann, ben).unwrap();
        set_person_feed(&collection, cat, second, CONFIRMATION).unwrap();
        undo_merge(&collection, ann).unwrap();
        assert_eq!(person_of_feed(&collection, first).unwrap(), Some(ann));
        assert_eq!(person_feed(&collection, ben).unwrap(), None);
        assert_eq!(person_of_feed(&collection, second).unwrap(), Some(cat));
    }

    #[test]
    fn the_newest_confirmation_wins_in_each_sequence_of_two_undo_steps() {
        for merge_first in [false, true] {
            let mut collection = Collection::open_in_memory().unwrap();
            let [ann, ben, cat] = ["Ann", "Ben", "Cat"].map(|name| person(&collection, name));
            let first = feed(&mut collection, "person");
            let second = feed(&mut collection, "person");
            set_person_feed(&collection, ann, first, CONFIRMATION).unwrap();
            set_person_feed(&collection, ben, second, CONFIRMATION).unwrap();
            collection
                .db()
                .execute("UPDATE person_feeds SET confirmed_at = 1", [])
                .unwrap();
            merge_people(&collection, ann, ben).unwrap();
            set_person_feed(&collection, cat, second, "Cat asked me.").unwrap();
            remove_person(&collection, cat).unwrap();

            if merge_first {
                undo_merge(&collection, ann).unwrap();
                undo_delete(&collection).unwrap();
            } else {
                undo_delete(&collection).unwrap();
                undo_merge(&collection, ann).unwrap();
            }
            assert_eq!(person_of_feed(&collection, first).unwrap(), Some(ann));
            assert_eq!(person_feed(&collection, ben).unwrap(), None);
            let record = person_feed(&collection, cat).unwrap().unwrap();
            assert_eq!(record.feed_id, second);
            assert_eq!(record.confirmation, "Cat asked me.");
        }
    }

    #[test]
    fn a_merge_keeps_the_removed_feed_of_the_person_that_stays() {
        let mut collection = Collection::open_in_memory().unwrap();
        let [ann, ben] = ["Ann", "Ben"].map(|name| person(&collection, name));
        let first = feed(&mut collection, "person");
        let second = feed(&mut collection, "person");
        set_person_feed(&collection, ben, second, CONFIRMATION).unwrap();
        collection
            .db()
            .execute("UPDATE person_feeds SET confirmed_at = 1", [])
            .unwrap();
        set_person_feed(&collection, ann, first, CONFIRMATION).unwrap();
        remove_feed(&collection, first).unwrap();
        merge_people(&collection, ann, ben).unwrap();
        assert_eq!(person_of_feed(&collection, second).unwrap(), Some(ann));
        undo_delete(&collection).unwrap();
        assert_eq!(person_of_feed(&collection, first).unwrap(), Some(ann));
        assert_eq!(person_of_feed(&collection, second).unwrap(), None);
    }

    #[test]
    fn a_merge_does_not_replace_the_feed_of_the_person_that_stays() {
        let mut collection = Collection::open_in_memory().unwrap();
        let [ann, ben] = ["Ann", "Ben"].map(|name| person(&collection, name));
        let first = feed(&mut collection, "person");
        let second = feed(&mut collection, "person");
        set_person_feed(&collection, ann, first, CONFIRMATION).unwrap();
        collection
            .db()
            .execute("UPDATE person_feeds SET confirmed_at = 1", [])
            .unwrap();
        set_person_feed(&collection, ben, second, CONFIRMATION).unwrap();
        remove_feed(&collection, second).unwrap();
        merge_people(&collection, ann, ben).unwrap();
        undo_delete(&collection).unwrap();
        assert_eq!(person_of_feed(&collection, first).unwrap(), Some(ann));
        assert_eq!(person_of_feed(&collection, second).unwrap(), None);
    }

    #[test]
    fn the_catalog_shows_a_linked_feed_that_is_no_longer_a_person_feed() {
        let mut collection = Collection::open_in_memory().unwrap();
        let ann = person(&collection, "Ann");
        let id = feed(&mut collection, "person");
        set_person_feed(&collection, ann, id, CONFIRMATION).unwrap();
        assert_eq!(catalog_feeds(&collection).unwrap().len(), 0);
        let xml = br#"<rss version="2.0" xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><title>A</title><podcast:medium>music</podcast:medium></channel></rss>"#;
        let model =
            crate::feed::Feed::read(&crate::xml::Document::parse_bytes(xml).unwrap()).unwrap();
        collection
            .record_state(id, &model, &crate::connector::Version::new("v1"))
            .unwrap();
        assert_eq!(catalog_feeds(&collection).unwrap()[0].id, id);
    }

    #[test]
    fn merge_undo_and_feed_removal_undo_restore_links_in_both_orders() {
        for medium in ["person", "music"] {
            for merge_first in [false, true] {
                for undo_merge_first in [false, true] {
                    let mut collection = Collection::open_in_memory().unwrap();
                    let ann = person(&collection, "Ann");
                    let ben = person(&collection, "Ben");
                    let id = feed(&mut collection, medium);
                    if medium == "person" {
                        set_person_feed(&collection, ben, id, CONFIRMATION).unwrap();
                    } else {
                        decline_credit(&collection, ben, id).unwrap();
                    }

                    if merge_first {
                        merge_people(&collection, ann, ben).unwrap();
                        remove_feed(&collection, id).unwrap();
                    } else {
                        remove_feed(&collection, id).unwrap();
                        merge_people(&collection, ann, ben).unwrap();
                    }
                    if undo_merge_first {
                        undo_merge(&collection, ann).unwrap();
                        undo_delete(&collection).unwrap();
                    } else {
                        undo_delete(&collection).unwrap();
                        undo_merge(&collection, ann).unwrap();
                    }

                    if medium == "person" {
                        assert_eq!(person_of_feed(&collection, id).unwrap(), Some(ben));
                        assert_eq!(
                            person_feed(&collection, ben).unwrap().unwrap().confirmation,
                            CONFIRMATION
                        );
                    } else {
                        assert!(is_declined(&collection, ben, id).unwrap());
                        assert!(!is_declined(&collection, ann, id).unwrap());
                    }
                }
            }
        }
    }
}
