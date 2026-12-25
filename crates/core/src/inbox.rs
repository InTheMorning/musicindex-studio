//! Waiting publisher links, verified against their public feeds (ADR 0356),
//! and waiting links of person feeds (ADR 0335 items 13, 14 and 18).
//!
//! Reads use the supplied network policy. The accept operation changes drafts only.

mod nostr;
pub use nostr::{ContactContext, NostrWay, contact, send};

use std::time::{SystemTime, UNIX_EPOCH};
use std::{
    collections::{HashMap, HashSet},
    fmt,
};

use musicindex_language::Language;
use musicindex_publisher::link_state::LinkState;
use serde::{Deserialize, Serialize};

use crate::collection::{
    Collection, CollectionError, FeedId, FeedRow, PublisherRole, roles_from_rel,
};
use crate::discover;
use crate::feed::{CreditPlace, Feed, Person as Credit, RemoteItem, resolve_known_release_kind};
use crate::feed_check::same_but_spelling;
use crate::guid::podcast_guid_for_url;
use crate::library::Library;
use crate::link_state::LinkStateWords;
use crate::musicindex::{self, CreditLink, IndexFeed, LinkDirection, MusicIndex};
use crate::person_feed::{self, FeedLink};
use crate::pipeline::PipelineError;
use crate::publisher::{self, PublisherError};
use crate::web::{Web, WebError};
use crate::xml::Document;

/// The missing side of a link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkKind {
    /// The page needs a channel item for the release.
    PageListsRelease,
    /// The release needs a publisher item for the page.
    ReleaseNamesPage,
    /// A release needs a credit link to the person feed. The page of the
    /// link is the person feed (ADR 0335 item 13).
    CreditNamesPerson,
    /// The person feed needs a listing of the release. The page of the link
    /// is the person feed (ADR 0335 item 13).
    PersonListsRelease,
}

impl LinkKind {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::PageListsRelease => "page_lists_release",
            Self::ReleaseNamesPage => "release_names_page",
            Self::CreditNamesPerson => "credit_names_person",
            Self::PersonListsRelease => "person_lists_release",
        }
    }
}

/// The durable identity of a waiting link.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct LinkKey {
    /// The GUID of the page.
    pub page_guid: String,
    /// The GUID of the release.
    pub release_guid: String,
    /// The missing side.
    pub kind: LinkKind,
}

/// A feed in a waiting link.
#[derive(Debug, Clone, Deserialize, Serialize)]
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

/// The relation of the other feed to the collection
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    /// The other feed is in the collection.
    Own,
    /// The other feed shares a host, a person or a payee.
    Known,
    /// The other feed has no known relation.
    Stranger,
}

/// What a claim of a person feed showed at the last read.
#[derive(Debug, Clone)]
struct Claim {
    /// The hosted person feed.
    person: Feed,
    /// The credits that Accept links.
    credits: Vec<ClaimedCredit>,
}

/// A claimed credit: the item of the credit (`None` for the channel) and the
/// name of the credit.
type ClaimedCredit = (Option<String>, String);

/// A verified candidate and its sentence parts.
#[derive(Debug, Clone, Serialize)]
pub struct WaitingLink {
    #[serde(skip)]
    own_id: FeedId,
    /// The track count of the hosted file of the other feed. [`view`] uses it
    /// for the kind word.
    #[serde(skip)]
    track_count: Option<usize>,
    /// The hosted person feed and the credits of a claim of a person feed.
    #[serde(skip)]
    claim: Option<Box<Claim>>,
    /// The durable link identity.
    pub key: LinkKey,
    /// The page of the link.
    pub page: LinkFeed,
    /// The release of the link.
    pub release: LinkFeed,
    /// The link state and its words. One feed declares the link, so it is
    /// a claim (ADR 0333 item 7).
    pub link: LinkStateWords,
    /// The roles from the verified side.
    pub roles: Vec<PublisherRole>,
    /// The sentence for the link row.
    pub sentence: String,
    /// The kind of the other feed, for example "Release".
    pub summary: String,
    /// The relation of the other feed to the collection.
    pub relation: Relation,
    /// The host, credit and payee facts in display sequence.
    pub facts: Vec<String>,
    /// The proof from the hosted file, without the read time.
    pub proof: String,
    /// The effect of Accept for the roles of this link.
    pub accept_text: String,
    /// The effect of Decline for the roles of this link.
    pub decline_text: String,
    /// The side that the draft gets after the user selects Accept.
    pub your_side: String,
    /// `true` when the user can accept the link.
    pub can_accept: bool,
    /// The existing page that prevents the new link.
    pub blocked_by: Option<String>,
    /// The cause for a declined link.
    pub cause: Option<String>,
}

impl WaitingLink {
    fn candidate(own_id: FeedId, kind: LinkKind, page: LinkFeed, release: LinkFeed) -> Self {
        Self {
            own_id,
            track_count: None,
            claim: None,
            key: LinkKey {
                page_guid: page.guid.clone(),
                release_guid: release.guid.clone(),
                kind,
            },
            page,
            release,
            // [`view`] gives the words in the language of the request.
            link: claim_words(&[], Language::En),
            roles: Vec::new(),
            sentence: String::new(),
            summary: String::new(),
            relation: Relation::Stranger,
            facts: Vec::new(),
            proof: match kind {
                // The kind is the missing side. The proof is the other side.
                LinkKind::PageListsRelease => "Its hosted file names your page.",
                LinkKind::ReleaseNamesPage
                | LinkKind::CreditNamesPerson
                | LinkKind::PersonListsRelease => "Its hosted file lists your release.",
            }
            .into(),
            accept_text: String::new(),
            decline_text: String::new(),
            your_side: String::new(),
            can_accept: false,
            blocked_by: None,
            cause: None,
        }
    }

    /// The collection feed that gets the missing side in its draft.
    #[must_use]
    pub fn feed_id(&self) -> FeedId {
        self.own_id
    }

    fn other(&self) -> &LinkFeed {
        match self.key.kind {
            LinkKind::PageListsRelease => &self.release,
            LinkKind::ReleaseNamesPage
            | LinkKind::CreditNamesPerson
            | LinkKind::PersonListsRelease => &self.page,
        }
    }

    fn other_mut(&mut self) -> &mut LinkFeed {
        match self.key.kind {
            LinkKind::PageListsRelease => &mut self.release,
            LinkKind::ReleaseNamesPage
            | LinkKind::CreditNamesPerson
            | LinkKind::PersonListsRelease => &mut self.page,
        }
    }
}

/// The last complete read. An index error does not replace it.
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    /// The verified links from the last complete read.
    pub links: Vec<WaitingLink>,
    /// The index records that the public feeds could not confirm.
    pub unconfirmed: Vec<UnconfirmedLink>,
    /// The held GUIDs that the hosted feeds confirmed.
    pub held_guids: Vec<HeldGuid>,
    /// The read time in Unix seconds.
    pub checked_at: Option<u64>,
}

/// An index record for the shell log.
#[derive(Debug, Clone)]
pub struct UnconfirmedLink {
    /// The GUIDs of both feeds and the missing side.
    pub key: LinkKey,
    /// The public address of the other feed with private parts removed.
    pub other_url: Option<String>,
    /// The cause of the failed confirmation.
    pub cause: &'static str,
}

/// The sections and read status of the Inbox.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Inbox {
    /// The verified links that wait for the user.
    pub to_confirm: Vec<WaitingLink>,
    /// The declined links that the public feeds confirm.
    pub not_shown: Vec<WaitingLink>,
    /// The held GUIDs that wait for the user.
    pub to_repair: Vec<HeldGuid>,
    /// The held GUIDs that the user chose to keep.
    pub not_shown_guids: Vec<HeldGuid>,
    /// The total number of rows in `to_confirm` and `to_repair`.
    pub count: usize,
    /// The links that wait for the other feed.
    pub waiting_for_them: Vec<OutgoingLink>,
    /// The links confirmed in the last 30 days.
    pub confirmed: Vec<OutgoingLink>,
    /// The read time in Unix seconds.
    pub checked_at: Option<u64>,
    /// The error from the last index read.
    pub error: Option<String>,
}

/// One held GUID and its proof (ADR 0357 item 5)
#[derive(Debug, Clone, Serialize)]
pub struct HeldGuid {
    /// The feed that gives the GUID at its public address.
    pub feed: LinkFeed,
    /// The address that Music Index holds for the GUID.
    pub held_address: String,
    /// The host of the held address.
    pub held_host: String,
    /// The time of the proof in Unix seconds.
    pub checked_at: i64,
    /// The cause when the row is in "Declined".
    pub cause: Option<&'static str>,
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
    /// A connector could not send the request.
    Connector(crate::connector::ConnectorError),
    /// The selection is invalid or stale.
    Invalid(String),
}

impl fmt::Display for InboxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Collection(e) => e.fmt(f),
            Self::Publisher(e) => e.fmt(f),
            Self::Index(e) => e.fmt(f),
            Self::Connector(error) => error.fmt(f),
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
            Self::Connector(error) => Some(error),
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
    let people = crate::people::people(collection)?;
    let mut links = Vec::new();
    let mut unconfirmed = Vec::new();
    let mut seen = HashSet::new();
    for (row, model) in &feeds {
        let Some(own) = link_feed(row, model.as_ref()) else {
            continue;
        };
        let page = own.medium.as_deref() == Some("publisher");
        if !page && !publisher::is_release(own.medium.as_deref()) {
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
            // ADR 0356 item 8: a feed of the index that is not a page becomes
            // no row. The index compares a medium with no regard to case. The
            // public file is the proof, and an index with no medium gets the
            // read.
            if !page
                && candidate
                    .feed_medium
                    .as_deref()
                    .is_some_and(|medium| !medium.trim().eq_ignore_ascii_case("publisher"))
            {
                continue;
            }
            // ADR 0356 item 2: a feed of the collection can be the other
            // feed. It gets its id. The hosted check below stays.
            let inside = feeds.iter().find_map(|(row, model)| {
                link_feed(row, model.as_ref()).filter(|feed| feed.guid == candidate.feed_guid)
            });
            if inside.as_ref().is_some_and(|feed| feed.guid == own.guid) {
                continue;
            }
            let other = LinkFeed {
                id: inside.and_then(|feed| feed.id),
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
            let mut link = WaitingLink::candidate(row.id, kind, page, release);
            if !seen.insert(link.key.clone()) {
                continue;
            }
            match verify_candidate(web, &mut link, &feeds, &people) {
                Ok(()) => links.push(link),
                Err(cause) => unconfirmed.push(UnconfirmedLink {
                    other_url: address_for_log(link.other().url.as_deref()),
                    key: link.key,
                    cause,
                }),
            }
        }
    }
    let claim_feeds = claim_feeds(collection, &feeds)?;
    let credit_links = release_credit_links(collection, library, index, &claim_feeds)?;
    let known = known_person_addresses(collection, &claim_feeds)?;
    let mut reads = PersonReads::new(index, web, known);
    refresh_claims(
        &mut reads,
        &claim_feeds,
        &people,
        &credit_links,
        &mut links,
        &mut unconfirmed,
    );
    refresh_outgoing(collection, library, &mut reads, &credit_links)?;
    Ok(Snapshot {
        links,
        unconfirmed,
        held_guids: refresh_held_guids(index, web, &feeds),
        checked_at: Some(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        ),
    })
}

/// The credit links of each release of the collection that has a credit, by
/// its GUID in lower case. One read serves the claims and the outgoing links.
fn release_credit_links(
    collection: &Collection,
    library: Option<&Library>,
    index: &MusicIndex,
    feeds: &[(FeedRow, Option<Feed>)],
) -> Result<HashMap<String, Vec<CreditLink>>, InboxError> {
    let has_credit = |feed: &Feed| !feed.credit_places().is_empty();
    let mut links = HashMap::new();
    for (row, model) in feeds {
        let Some(own) = link_feed(row, model.as_ref()) else {
            continue;
        };
        let key = own.guid.to_ascii_lowercase();
        if !publisher::is_release(own.medium.as_deref()) || links.contains_key(&key) {
            continue;
        }
        if model.as_ref().is_some_and(has_credit)
            || crate::pipeline::written_copy(collection, library, row)
                .as_ref()
                .is_some_and(has_credit)
        {
            links.insert(key, index.credit_links(&own.guid)?);
        }
    }
    Ok(links)
}

/// The feeds of the collection for the claims of person feeds. A release that
/// Studio read and never wrote gets the model of its last recorded copy.
fn claim_feeds(
    collection: &Collection,
    feeds: &[(FeedRow, Option<Feed>)],
) -> Result<Vec<(FeedRow, Option<Feed>)>, InboxError> {
    feeds
        .iter()
        .map(|(row, model)| {
            let model = match model {
                Some(model) => Some(model.clone()),
                None => recorded_model(collection, row)?,
            };
            Ok((row.clone(), model))
        })
        .collect()
}

/// The model of the last recorded copy of `row`, when Studio has one.
fn recorded_model(collection: &Collection, row: &FeedRow) -> Result<Option<Feed>, InboxError> {
    Ok(crate::pipeline::recorded_copy(collection, row)?
        .and_then(|bytes| Feed::read(&Document::parse_bytes(&bytes).ok()?).ok()))
}

/// The address of each person feed that a credit or a stored row gives, by
/// its GUID in lower case.
fn known_person_addresses(
    collection: &Collection,
    feeds: &[(FeedRow, Option<Feed>)],
) -> Result<HashMap<String, String>, InboxError> {
    let mut known = HashMap::new();
    for model in feeds.iter().filter_map(|(_, model)| model.as_ref()) {
        for (_, credit) in model.credit_places() {
            if let (Some(guid), Some(url)) = (&credit.feed_guid, &credit.feed_url) {
                known
                    .entry(guid.to_ascii_lowercase())
                    .or_insert_with(|| url.clone());
            }
        }
    }
    for link in collection.outgoing_links()? {
        if link.key.kind == LinkKind::PersonListsRelease
            && let Some(url) = link.page.url
        {
            known
                .entry(link.page.guid.to_ascii_lowercase())
                .or_insert(url);
        }
    }
    Ok(known)
}

/// The reads of person feeds in one refresh. Music Index gives each GUID one
/// time, and each address is read one time on its host.
struct PersonReads<'a> {
    index: &'a MusicIndex,
    web: &'a Web,
    /// The address from a credit or a stored row. It is the second source
    /// after an index error.
    known: HashMap<String, String>,
    records: HashMap<String, Result<Option<IndexFeed>, ()>>,
    hosted: HashMap<String, Result<Feed, String>>,
}

impl<'a> PersonReads<'a> {
    fn new(index: &'a MusicIndex, web: &'a Web, known: HashMap<String, String>) -> Self {
        Self {
            index,
            web,
            known,
            records: HashMap::new(),
            hosted: HashMap::new(),
        }
    }

    /// The record of `guid` in Music Index, or an error when the read failed.
    fn record(&mut self, guid: &str) -> Result<Option<&IndexFeed>, ()> {
        let index = self.index;
        match self
            .records
            .entry(guid.to_ascii_lowercase())
            .or_insert_with(|| index.feed(guid).map_err(drop))
        {
            Ok(record) => Ok(record.as_ref()),
            Err(()) => Err(()),
        }
    }

    /// The hosted feed at `url`.
    fn hosted(&mut self, url: &str) -> Result<&Feed, &str> {
        let web = self.web;
        self.hosted
            .entry(url.to_owned())
            .or_insert_with(|| {
                discover::read_feed(web, url)
                    .map(|read| read.feed)
                    .map_err(|error| error.message)
            })
            .as_ref()
            .map_err(String::as_str)
    }
}

/// The result of the read of the hosted file of a person feed.
enum PersonRead {
    /// The hosted person feed.
    Feed(Box<Feed>),
    /// The feed has a different medium, so there is no claim.
    OtherMedium,
    /// The cause of a failed confirmation.
    Failed(&'static str),
}

/// Read the hosted file of the person feed `guid` at its address in Music
/// Index. After an index error, the address comes from a credit or a stored
/// row.
fn read_person_feed(reads: &mut PersonReads<'_>, guid: &str) -> (Option<String>, PersonRead) {
    let url = match reads.record(guid) {
        // Music Index can name a publisher page. It is no claim of a person.
        Ok(Some(record))
            if record
                .medium
                .as_deref()
                .is_some_and(|medium| !person_feed::is_person_medium(Some(medium))) =>
        {
            return (None, PersonRead::OtherMedium);
        }
        Ok(record) => match record.and_then(|record| record.url.clone()) {
            Some(url) => url,
            None => return (None, PersonRead::Failed("The index gives no feed address.")),
        },
        Err(()) => match reads.known.get(&guid.to_ascii_lowercase()) {
            Some(url) => url.clone(),
            None => {
                return (
                    None,
                    PersonRead::Failed("Studio could not read the index record."),
                );
            }
        },
    };
    let result = match reads.hosted(&url) {
        Err(_) => PersonRead::Failed("Studio could not read the public feed."),
        Ok(read) if !publisher::has_podcast_guid(read, guid) => {
            PersonRead::Failed("The public feed does not have this link.")
        }
        Ok(read) if !person_feed::is_person_medium(read.medium.as_deref()) => {
            PersonRead::OtherMedium
        }
        Ok(read) => PersonRead::Feed(Box::new(read.clone())),
    };
    (Some(url), result)
}

/// A reference to `feed` that the listings of a person feed can name.
fn listed_reference(feed: &LinkFeed) -> RemoteItem {
    RemoteItem {
        feed_guid: Some(feed.guid.clone()),
        feed_url: feed.url.clone(),
        ..RemoteItem::default()
    }
}

/// True when a hosted person feed lists the release `own`.
fn person_lists(person: &Feed, own: &LinkFeed) -> bool {
    let release = listed_reference(own);
    person
        .remote_items
        .iter()
        .any(|item| person_feed::listing_names_feed(&item.value, &release, &HashSet::new()))
}

/// Add the claim of each person feed outside the collection that lists a
/// release (ADR 0335 item 13). The hosted person feed is the proof.
fn refresh_claims(
    reads: &mut PersonReads<'_>,
    feeds: &[(FeedRow, Option<Feed>)],
    people: &[crate::people::Person],
    credit_links: &HashMap<String, Vec<CreditLink>>,
    links: &mut Vec<WaitingLink>,
    unconfirmed: &mut Vec<UnconfirmedLink>,
) {
    let owned = collection_guids(feeds);
    let mut seen = HashSet::new();
    for (row, model) in feeds {
        let Some(release) = link_feed(row, model.as_ref()) else {
            continue;
        };
        let Some(rows) = credit_links.get(&release.guid.to_ascii_lowercase()) else {
            continue;
        };
        for entry in rows {
            // A listing with no credit. `target_medium` is then the medium of
            // the release, so only the index record and the hosted file tell
            // the kind of the other feed.
            if entry.half_a.is_some()
                || entry.half_b.is_none()
                || !entry.work_feed_guid.eq_ignore_ascii_case(&release.guid)
            {
                continue;
            }
            let Some(entity) = entry.entity_feed_guid.as_deref() else {
                continue;
            };
            let entity_key = entity.to_ascii_lowercase();
            if entity.is_empty()
                || owned.contains(&entity_key)
                || !seen.insert((release.guid.clone(), entity_key))
            {
                continue;
            }
            let (url, read) = read_person_feed(reads, entity);
            let key = LinkKey {
                page_guid: entity.to_owned(),
                release_guid: release.guid.clone(),
                kind: LinkKind::CreditNamesPerson,
            };
            let mut unconfirm = |cause| {
                unconfirmed.push(UnconfirmedLink {
                    other_url: address_for_log(url.as_deref()),
                    key: key.clone(),
                    cause,
                });
            };
            let person = match read {
                PersonRead::Feed(person) => person,
                PersonRead::OtherMedium => continue,
                PersonRead::Failed(cause) => {
                    unconfirm(cause);
                    continue;
                }
            };
            if !person_lists(&person, &release) {
                unconfirm("The public feed does not have this link.");
                continue;
            }
            let Some(name) = person
                .title
                .as_deref()
                .filter(|title| !title.trim().is_empty())
            else {
                continue;
            };
            let page = LinkFeed {
                id: None,
                guid: person
                    .podcast_guid
                    .clone()
                    .unwrap_or_else(|| entity.to_owned()),
                url: url.clone(),
                title: name.to_owned(),
                medium: person.medium.clone(),
            };
            links.push(claim_row(
                (row, model.as_ref()),
                page,
                release.clone(),
                &person,
                feeds,
                people,
                &owned,
            ));
        }
    }
}

/// The row of one claim of a person feed (ADR 0335 items 13 and 14).
fn claim_row(
    (row, model): (&FeedRow, Option<&Feed>),
    page: LinkFeed,
    release: LinkFeed,
    person: &Feed,
    feeds: &[(FeedRow, Option<Feed>)],
    people: &[crate::people::Person],
    owned: &HashSet<String>,
) -> WaitingLink {
    let mut link = WaitingLink::candidate(row.id, LinkKind::CreditNamesPerson, page, release);
    relation_facts(&mut link, person, feeds, people);
    "Person feed → your release · credit".clone_into(&mut link.summary);
    link.sentence = format!(
        "The person feed of {} lists {}.",
        link.page.title, link.release.title
    );
    link.your_side = format!(
        "The credit of {} on {} links to this person feed.",
        link.page.title, link.release.title
    );
    (link.accept_text, link.decline_text) = fold_texts(&link);
    let credits = model.map_or_else(Vec::new, |model| {
        claimed_credits(model, row, person, link.page.url.as_deref(), owned)
    });
    link.claim = Some(Box::new(Claim {
        person: person.clone(),
        credits,
    }));
    link
}

/// The credits of `release` that a claim of `person` links, in a fixed
/// sequence.
fn claimed_credits(
    release: &Feed,
    row: &FeedRow,
    person: &Feed,
    url: Option<&str>,
    owned: &HashSet<String>,
) -> Vec<ClaimedCredit> {
    let mut after = release.clone();
    if !apply_claim(&mut after, row, person, url, owned) {
        return Vec::new();
    }
    let mut credits: Vec<_> = release
        .credit_places()
        .into_iter()
        .zip(after.credit_places())
        .filter(|((_, before), (_, after))| before != after)
        .map(|((place, credit), _)| {
            let item = match place {
                CreditPlace::Channel => None,
                CreditPlace::Item { guid, number, .. } if guid.is_empty() => {
                    Some(format!("#{number:?}"))
                }
                CreditPlace::Item { guid, .. } => Some(guid),
            };
            (item, credit.name.clone())
        })
        .collect();
    credits.sort();
    credits
}

/// Link the credits of the release that a claim of `person` names. Gives true
/// when a credit changed.
fn apply_claim(
    release: &mut Feed,
    row: &FeedRow,
    person: &Feed,
    url: Option<&str>,
    owned: &HashSet<String>,
) -> bool {
    let Some(guid) = person.podcast_guid.clone() else {
        return false;
    };
    let link = FeedLink {
        guid,
        url: url.map(str::to_owned),
        unstable_url: None,
    };
    let reference = person_feed::reference(row, Some(release));
    person_feed::link_claimed_credits(release, &reference, person, &link, owned)
}

/// The GUIDs of the feeds of the collection, in lower case.
fn collection_guids(feeds: &[(FeedRow, Option<Feed>)]) -> HashSet<String> {
    owned_guids(feeds)
        .iter()
        .chain(feeds.iter().filter_map(|(row, _)| row.known_guid.as_ref()))
        .map(|guid| guid.to_ascii_lowercase())
        .collect()
}

fn address_for_log(address: Option<&str>) -> Option<String> {
    let mut address = url::Url::parse(address?).ok()?;
    if !matches!(address.scheme(), "http" | "https") {
        return None;
    }
    address.set_password(None).ok()?;
    address.set_username("").ok()?;
    address.set_query(None);
    address.set_fragment(None);
    Some(address.into())
}

fn refresh_held_guids(
    index: &MusicIndex,
    web: &Web,
    feeds: &[(FeedRow, Option<Feed>)],
) -> Vec<HeldGuid> {
    let addresses = feeds
        .iter()
        .filter_map(|(row, _)| row.public_url.as_deref())
        .collect::<Vec<_>>();
    feeds
        .iter()
        .filter(|(row, _)| !row.host_deleted)
        .filter_map(|(row, _)| {
            let address = row.public_url.as_deref()?;
            verify_held_guid(index, web, &addresses, address, || {
                let hosted = discover::read_feed(web, address).ok()?;
                link_feed(row, Some(&hosted.feed))
            })
        })
        .collect()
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

/// Find a held GUID for a file on a file host (ADR 0357 item 4)
///
/// Give the public addresses of the collection in `addresses`.
/// If a read fails, this function gives no proof.
#[must_use]
pub fn found_held_guid(
    index: &MusicIndex,
    web: &Web,
    addresses: &[&str],
    address: &str,
    candidate: &discover::Candidate,
) -> Option<HeldGuid> {
    verify_held_guid(index, web, addresses, address, || {
        Some(LinkFeed {
            id: None,
            guid: candidate.podcast_guid.clone()?,
            url: Some(address.to_owned()),
            title: candidate
                .title
                .clone()
                .unwrap_or_else(|| "Untitled feed".into()),
            medium: candidate.medium.clone(),
        })
    })
}

fn verify_held_guid(
    index: &MusicIndex,
    web: &Web,
    addresses: &[&str],
    address: &str,
    read_own: impl FnOnce() -> Option<LinkFeed>,
) -> Option<HeldGuid> {
    let matched = index.feed_url_match(address).ok()??;
    if matched.match_kind != "copy" || matched.feed_guid.is_empty() {
        return None;
    }
    let feed = read_own()?;
    if matched.feed_guid != feed.guid {
        return None;
    }
    if feed
        .guid
        .eq_ignore_ascii_case(&podcast_guid_for_url(address))
    {
        return None;
    }
    let held_address = index.feed_url(&feed.guid).ok()??;
    if same_feed_address(address, &held_address) || collection_has_address(addresses, &held_address)
    {
        return None;
    }
    let held = discover::read_feed(web, &held_address).ok()?;
    if held.feed.podcast_guid.as_deref() != Some(feed.guid.as_str()) {
        return None;
    }
    if same_feed_address(address, &held.url)
        || held
            .feed
            .new_feed_url
            .as_deref()
            .is_some_and(|target| same_feed_address(address, target))
    {
        return None;
    }
    if collection_has_address(addresses, &held.url) {
        return None;
    }
    let held_host = feed_host(Some(&held_address))?;
    Some(HeldGuid {
        feed,
        held_address,
        held_host,
        checked_at: now(),
        cause: None,
    })
}

fn same_feed_address(first: &str, second: &str) -> bool {
    first == second || same_but_spelling(first, second)
}

fn collection_has_address(addresses: &[&str], address: &str) -> bool {
    addresses
        .iter()
        .any(|known| same_feed_address(known, address))
}

fn verify_candidate(
    web: &Web,
    link: &mut WaitingLink,
    feeds: &[(FeedRow, Option<Feed>)],
    people: &[crate::people::Person],
) -> Result<(), &'static str> {
    let (feed, roles) = match verify(web, link) {
        Ok(Some(verified)) => verified,
        Ok(None) => return Err("The public feed does not have this link."),
        Err(_) if link.other().url.is_none() => return Err("The index gives no feed address."),
        Err(_) => return Err("Studio could not read the public feed."),
    };
    relation_facts(link, &feed, feeds, people);
    link.roles = roles;
    let track_count = feed.items.len();
    let other = link.other_mut();
    other.title = feed.title.unwrap_or_else(|| other.title.clone());
    other.medium = feed.medium;
    let roles = role_words(&link.roles);
    let role_phrase = if roles.is_empty() {
        String::new()
    } else {
        format!(" as {roles}")
    };
    link.track_count = Some(track_count);
    // The snapshot gets English words. `view` makes each shown word again in
    // the language of its request.
    link.summary = kind_word(link.other(), feeds, Some(track_count), Language::En);
    link.link = claim_words(&link.roles, Language::En);
    // The claims of person feeds get their sides in `claim_row`.
    link.your_side = match link.key.kind {
        LinkKind::CreditNamesPerson | LinkKind::PersonListsRelease => String::new(),
        LinkKind::PageListsRelease => format!(
            "{} lists {}{role_phrase}.",
            link.page.title, link.release.title
        ),
        LinkKind::ReleaseNamesPage => format!(
            "{} names {}{role_phrase}.",
            link.release.title, link.page.title
        ),
    };
    (link.accept_text, link.decline_text) = fold_texts(link);
    link.sentence = match link.key.kind {
        LinkKind::CreditNamesPerson | LinkKind::PersonListsRelease => String::new(),
        LinkKind::PageListsRelease => format!(
            "{} names {}{role_phrase}.",
            link.release.title, link.page.title
        ),
        LinkKind::ReleaseNamesPage => format!(
            "{} lists {}{role_phrase}.",
            link.page.title, link.release.title
        ),
    };
    Ok(())
}

fn feed_host(address: Option<&str>) -> Option<String> {
    url::Url::parse(address?)
        .ok()?
        .host_str()
        .map(str::to_owned)
}

fn relation_facts(
    link: &mut WaitingLink,
    feed: &Feed,
    feeds: &[(FeedRow, Option<Feed>)],
    people: &[crate::people::Person],
) {
    if link.other().id.is_some() {
        link.relation = Relation::Own;
        return;
    }
    let host = feed_host(link.other().url.as_deref());
    let count = feeds
        .iter()
        .filter(|(row, _)| host.is_some() && feed_host(row.public_url.as_deref()) == host)
        .count();
    if let Some(host) = host {
        link.facts.push(if count == 0 {
            format!("Feed on {host}. You have no feed on that host.")
        } else {
            format!("Feed on {host}, the host of {count} of your feeds")
        });
    }
    let credits = feed.credit_places();
    // ADR 0335 item 18: a name is no proof of a relation to a person feed.
    let claim = link.key.kind == LinkKind::CreditNamesPerson;
    let feed_keys = if claim {
        crate::profiles::person_feed_keys(feed)
    } else {
        Vec::new()
    };
    let credited = people
        .iter()
        .filter(|person| {
            if claim {
                return person.keys.iter().any(|known| {
                    crate::nostr_events::npub_text(&known.npub)
                        .is_some_and(|npub| feed_keys.contains(&npub))
                });
            }
            credits.iter().any(|(_, credit)| {
                let name = crate::people::normal_name(&credit.name);
                (!name.is_empty()
                    && (name == crate::people::normal_name(&person.name)
                        || person.credit_names.iter().any(|alias| alias.normal == name)))
                    || credit.npub.as_deref().is_some_and(|key| {
                        person
                            .keys
                            .iter()
                            .any(|known| known.npub.eq_ignore_ascii_case(key.trim()))
                    })
            })
        })
        .collect::<Vec<_>>();
    if credited.is_empty() {
        link.facts
            .push("No website, no Nostr key, no person in common with you".into());
    } else {
        link.facts.extend(credited.iter().map(|person| {
            if claim {
                format!("Has a Nostr key of {} from your People list", person.name)
            } else {
                format!("Credits {} from your People list", person.name)
            }
        }));
    }
    let recipients = feed.recipients();
    let paid = people
        .iter()
        .filter(|person| {
            person.wallets.iter().any(|wallet| {
                recipients.iter().any(|recipient| {
                    recipient
                        .address
                        .as_deref()
                        .is_some_and(|address| !address.is_empty() && address == wallet.key.address)
                })
            })
        })
        .map(|person| person.name.as_str())
        .collect::<Vec<_>>();
    let has_values = !feed.values.is_empty()
        || feed.items.iter().any(|item| !item.values.is_empty())
        || feed
            .live_items
            .iter()
            .any(|live| !live.item.values.is_empty());
    if has_values {
        link.facts.push(if paid.is_empty() {
            let addresses = recipients
                .iter()
                .filter_map(|recipient| recipient.address.as_deref())
                .filter(|address| !address.is_empty())
                .collect::<std::collections::HashSet<_>>();
            format!(
                "Its value block pays {} addresses that are not yours",
                addresses.len()
            )
        } else {
            format!("Its value block pays {}", paid.join(", "))
        });
    }
    link.relation = if count > 0 || !credited.is_empty() || !paid.is_empty() {
        Relation::Known
    } else {
        Relation::Stranger
    };
}

fn fold_texts(link: &WaitingLink) -> (String, String) {
    let page = &link.page.title;
    if matches!(
        link.key.kind,
        LinkKind::CreditNamesPerson | LinkKind::PersonListsRelease
    ) {
        return (
            format!(
                "{page} lists this release, and apps show the credit of {page} as confirmed. Accept only if this feed is the feed of the person that you credit. No payment changes."
            ),
            "Studio writes nothing. The person feed still lists the release, but apps show it only as a claim."
                .into(),
        );
    }
    let mut accept = Vec::new();
    for role in &link.roles {
        let (word, condition) = match role {
            PublisherRole::Artist => ("artist", format!("{page} made it")),
            PublisherRole::Label => ("label", format!("{page} released it")),
            PublisherRole::Hosting => ("publisher", format!("{page} publishes it")),
            PublisherRole::Curator => ("curator", format!("{page} selected it")),
            PublisherRole::Producer => ("producer", format!("{page} produced it")),
            PublisherRole::Host => ("host", format!("{page} hosts it")),
            PublisherRole::Author => ("author", format!("{page} wrote it")),
            PublisherRole::Network => ("network", format!("it belongs to {page}")),
            PublisherRole::Sponsor => ("sponsor", format!("{page} sponsors it")),
        };
        accept.push(match link.key.kind {
            LinkKind::ReleaseNamesPage => format!(
                "{page} lists this release, and apps show {page} as its {word}. Accept only if {condition}."
            ),
            LinkKind::PageListsRelease => format!(
                "This release names {page}, and apps show {page} as its {word}. Accept only if {condition}."
            ),
            // The claim of a person feed has no role.
            LinkKind::CreditNamesPerson | LinkKind::PersonListsRelease => continue,
        });
    }
    accept.push("No payment changes.".into());
    // Decline leaves the side that exists, not the missing side of the kind.
    let decline = match link.key.kind {
        LinkKind::PageListsRelease => format!(
            "Studio writes nothing. The release still names {page}, but apps show it only as a claim."
        ),
        LinkKind::ReleaseNamesPage | LinkKind::CreditNamesPerson | LinkKind::PersonListsRelease => {
            format!(
                "Studio writes nothing. {page} still lists the release, but apps show it only as a claim."
            )
        }
    };
    (accept.join(" "), decline)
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

/// The remote items that hold the side of `kind` in `feed`.
fn side_items(feed: &Feed, kind: LinkKind) -> &[crate::feed::Entry<RemoteItem>] {
    match kind {
        LinkKind::PageListsRelease => &feed.remote_items,
        LinkKind::ReleaseNamesPage => feed
            .publisher
            .as_ref()
            .map_or(&[][..], |publisher| publisher.remote_items.as_slice()),
        // A person feed has no publisher side.
        LinkKind::CreditNamesPerson | LinkKind::PersonListsRelease => &[],
    }
}

/// The kind of the side that the other feed of a link writes.
const fn other_kind(kind: LinkKind) -> LinkKind {
    match kind {
        LinkKind::PageListsRelease => LinkKind::ReleaseNamesPage,
        LinkKind::ReleaseNamesPage => LinkKind::PageListsRelease,
        LinkKind::CreditNamesPerson | LinkKind::PersonListsRelease => kind,
    }
}

fn matches_feed(item: &RemoteItem, feed: &LinkFeed) -> bool {
    item.item_guid.is_none()
        && match item.feed_guid.as_deref() {
            Some(guid) => guid == feed.guid,
            None => item.feed_url.is_some() && item.feed_url == feed.url,
        }
}

/// Read the hosted file of the other side of a link on its host.
fn read_hosted(web: &Web, url: &str) -> Result<Feed, String> {
    discover::read_feed(web, url)
        .map(|read| read.feed)
        .map_err(|error| error.message)
}

fn verify(web: &Web, link: &WaitingLink) -> Result<Option<(Feed, Vec<PublisherRole>)>, String> {
    verify_side(
        |url| read_hosted(web, url),
        &link.key,
        link.other(),
        match link.key.kind {
            LinkKind::PageListsRelease => &link.page,
            LinkKind::ReleaseNamesPage
            | LinkKind::CreditNamesPerson
            | LinkKind::PersonListsRelease => &link.release,
        },
        false,
    )
}

fn verify_side(
    read: impl FnOnce(&str) -> Result<Feed, String>,
    key: &LinkKey,
    other: &LinkFeed,
    own: &LinkFeed,
    outgoing: bool,
) -> Result<Option<(Feed, Vec<PublisherRole>)>, String> {
    let kind = if outgoing {
        other_kind(key.kind)
    } else {
        key.kind
    };
    let url = other
        .url
        .as_deref()
        .ok_or_else(|| format!("The feed of {} has no address.", other.title))?;
    let feed = read(url)?;
    if matches!(
        kind,
        LinkKind::CreditNamesPerson | LinkKind::PersonListsRelease
    ) {
        // The other feed is the person feed, and it lists the release.
        let listed = publisher::has_podcast_guid(&feed, &other.guid)
            && person_feed::is_person_medium(feed.medium.as_deref())
            && person_lists(&feed, own);
        return Ok(listed.then(|| (feed, Vec::new())));
    }
    if !publisher::has_podcast_guid(&feed, &other.guid)
        || match kind {
            LinkKind::PageListsRelease => !publisher::has_music_medium(&feed),
            LinkKind::ReleaseNamesPage => feed.medium.as_deref() != Some("publisher"),
            LinkKind::CreditNamesPerson | LinkKind::PersonListsRelease => true,
        }
    {
        return Ok(None);
    }
    let items = match kind {
        LinkKind::PageListsRelease => feed
            .publisher
            .as_ref()
            .map_or(&[][..], |publisher| publisher.remote_items.as_slice()),
        LinkKind::ReleaseNamesPage => &feed.remote_items,
        LinkKind::CreditNamesPerson | LinkKind::PersonListsRelease => &[],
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
    Ok(Some((feed, roles)))
}

/// Whether the missing side of a link is still missing. An inside link gets
/// the ID and the kind of the other feed.
fn still_waits(
    link: &mut WaitingLink,
    (row, model): (&FeedRow, Option<&Feed>),
    own: &LinkFeed,
    feeds: &[(FeedRow, Option<Feed>)],
    owned: &HashSet<String>,
    language: Language,
) -> bool {
    if let Some(claim) = &link.claim {
        // ADR 0335 item 13: a claim shows while the person feed is outside
        // the collection and the release has a credit that it can link.
        let linked = model.is_some_and(|feed| {
            !claimed_credits(feed, row, &claim.person, link.page.url.as_deref(), owned).is_empty()
        });
        return !owned.contains(&link.page.guid.to_ascii_lowercase()) && linked;
    }
    // ADR 0356 item 2: an inside link shows only while the model of the other
    // feed still has its side. With no side there, Studio has a pending change
    // that removes the link.
    if let Some((other_row, other_model)) = feed_of_side(feeds, link.other()) {
        let has_side = other_model.as_ref().is_some_and(|feed| {
            side_items(feed, other_kind(link.key.kind))
                .iter()
                .any(|item| matches_feed(&item.value, own))
        });
        if !has_side {
            return false;
        }
        link.other_mut().id = Some(other_row.id.0);
        // The user can change the kind after the last read.
        let word = kind_word(link.other(), feeds, None, language);
        if !word.is_empty() {
            link.summary = word;
        }
    }
    !model.is_some_and(|feed| {
        side_items(feed, link.key.kind)
            .iter()
            .any(|item| matches_feed(&item.value, link.other()))
    })
}

/// The feed of the collection that is the side `side` of a link.
///
/// Two feeds of the collection can have one GUID. The feed at the address of
/// the side comes first.
fn feed_of_side<'a>(
    feeds: &'a [(FeedRow, Option<Feed>)],
    side: &LinkFeed,
) -> Option<&'a (FeedRow, Option<Feed>)> {
    let mut same_guid = feeds.iter().filter(|(row, model)| {
        link_feed(row, model.as_ref()).is_some_and(|feed| feed.guid == side.guid)
    });
    let first = same_guid.next()?;
    let at_address = std::iter::once(first).chain(same_guid).find(|(row, _)| {
        row.public_url
            .as_deref()
            .zip(side.url.as_deref())
            .is_some_and(|(own, url)| same_feed_address(own, url))
    });
    at_address.or(Some(first))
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
    language: Language,
) -> Result<Inbox, InboxError> {
    let mut result = Inbox {
        checked_at: snapshot.checked_at,
        ..Inbox::default()
    };
    let feeds = collection_feeds(collection, library)?;
    let owned = collection_guids(&feeds);
    for original in &snapshot.links {
        let mut link = original.clone();
        let Some((row, model)) = feeds.iter().find(|(row, _)| row.id == link.feed_id()) else {
            continue;
        };
        // A claim also reads a release that Studio read and never wrote.
        let recorded = match model {
            None if link.claim.is_some() => recorded_model(collection, row)?,
            _ => None,
        };
        let model = recorded.as_ref().or(model.as_ref());
        let own_guid = match link.key.kind {
            LinkKind::PageListsRelease => &link.page.guid,
            LinkKind::ReleaseNamesPage
            | LinkKind::CreditNamesPerson
            | LinkKind::PersonListsRelease => &link.release.guid,
        };
        let Some(own) = link_feed(row, model).filter(|feed| &feed.guid == own_guid) else {
            continue;
        };
        // The snapshot has English words. A claim of a person feed has its
        // own summary.
        link.link = claim_words(&link.roles, language);
        if link.claim.is_none() {
            link.summary = kind_word(link.other(), &feeds, link.track_count, language);
        }
        if !still_waits(&mut link, (row, model), &own, &feeds, &owned, language) {
            continue;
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
        if publisher::check_connector(row).is_err() {
            link.blocked_by = Some(format!(
                "{} is not on a connected file host, so Studio cannot add the link.",
                own.title
            ));
        }
        link.can_accept = link.cause.is_none() && link.blocked_by.is_none();
        if link.cause.is_some() {
            result.not_shown.push(link);
        } else {
            result.to_confirm.push(link);
        }
    }
    for mut link in collection.outgoing_links()? {
        link.summary = kind_word(link.sides().1, &feeds, None, language);
        if link.confirmed_at.is_some() {
            result.confirmed.push(link);
        } else {
            link.link = Some(claim_words(&link.roles, language));
            result.waiting_for_them.push(link);
        }
    }
    for proof in &snapshot.held_guids {
        let Some(id) = proof.feed.id.map(FeedId) else {
            continue;
        };
        if !feeds
            .iter()
            .any(|(row, _)| row.id == id && !row.host_deleted && row.public_url == proof.feed.url)
            || feeds.iter().any(|(row, _)| {
                row.public_url
                    .as_deref()
                    .is_some_and(|url| same_feed_address(url, &proof.held_address))
            })
        {
            continue;
        }
        if collection.keeps_guid(id, &proof.feed.guid, &proof.held_address)? {
            let mut proof = proof.clone();
            proof.cause = Some("You keep the GUID");
            result.not_shown_guids.push(proof);
        } else {
            result.to_repair.push(proof.clone());
        }
    }
    result.count = result.to_confirm.len() + result.to_repair.len();
    Ok(result)
}

/// Keep or show a held GUID without changing a feed
///
/// # Errors
///
/// Gives an [`InboxError`] when the selection is stale or SQLite fails.
pub fn keep_guid(
    collection: &Collection,
    snapshot: &Snapshot,
    id: FeedId,
    guid: &str,
    held_address: &str,
    keep: bool,
) -> Result<(), InboxError> {
    if !snapshot.held_guids.iter().any(|row| {
        row.feed.id == Some(id.0) && row.feed.guid == guid && row.held_address == held_address
    }) {
        return Err(InboxError::Invalid(
            "Refresh the Inbox and select the feed again.".into(),
        ));
    }
    Ok(collection.set_keep_guid(id, guid, held_address, keep)?)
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
    // This view selects links. The user does not see its words.
    let current = view(collection, library, snapshot, Language::En)?;
    let feeds = collection_feeds(collection, library)?;
    let owned = collection_guids(&feeds);
    let mut selected = Vec::new();
    for choice in accepted {
        let Some(link) = current
            .to_confirm
            .iter()
            .find(|link| link.key == choice.key && link.can_accept)
        else {
            return Err(refused(collection, snapshot, &choice.key, &feeds, &owned)?);
        };
        let (hosted, roles) = verify(web, link)
            .map_err(InboxError::Invalid)?
            .ok_or_else(gone)?;
        if choice
            .roles
            .iter()
            .any(|role| !roles.contains(role) || !link.roles.contains(role))
        {
            return Err(InboxError::Invalid(
                "Keep only roles that the other feed gives.".into(),
            ));
        }
        if let Some(claim) = &link.claim {
            // Accept links only what the last read showed.
            let credits = |person| release_credits(collection, link, person, &feeds, &owned);
            let shown = credits(&claim.person)?;
            if hosted.title != claim.person.title || credits(&hosted)? != shown {
                return Err(InboxError::Invalid(
                    "The person feed changed after the last read. Refresh the Inbox.".into(),
                ));
            }
            if shown.as_ref() != Some(&claim.credits) {
                return Err(draft_changed(link));
            }
        }
        selected.push((link, &choice.roles, hosted));
    }
    collection.catalog_transaction(|| {
        let mut changed = Vec::new();
        for (link, roles, hosted) in selected {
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
                LinkKind::CreditNamesPerson => {
                    let row = collection.feed(id)?;
                    publisher::check_connector(&row)?;
                    let mut linked = false;
                    crate::pipeline::edit_draft(collection, id, |feed| {
                        linked = apply_claim(feed, &row, &hosted, link.page.url.as_deref(), &owned);
                    })?;
                    if !linked {
                        return Err(draft_changed(link));
                    }
                }
                // The missing side is in a feed outside the collection.
                LinkKind::PersonListsRelease => return Err(gone()),
            }
            if collection.draft(id)? != before && !changed.contains(&id) {
                changed.push(id);
            }
        }
        Ok(changed)
    })
}

/// The error of an accept when the other feed changed after the last read.
fn gone() -> InboxError {
    InboxError::Invalid("The other feed no longer has this link.".into())
}

/// The error of an accept when the draft of the release changed after the last
/// read.
fn draft_changed(link: &WaitingLink) -> InboxError {
    InboxError::Invalid(format!(
        "The draft of {} changed after the last read. Refresh the Inbox.",
        link.release.title
    ))
}

/// The credits that a claim of `person` links in the release of `link` now.
/// Gives `None` when the collection does not have the release.
fn release_credits(
    collection: &Collection,
    link: &WaitingLink,
    person: &Feed,
    feeds: &[(FeedRow, Option<Feed>)],
    owned: &HashSet<String>,
) -> Result<Option<Vec<ClaimedCredit>>, InboxError> {
    let Some((row, model)) = feeds.iter().find(|(row, _)| row.id == link.feed_id()) else {
        return Ok(None);
    };
    let recorded = match model {
        None => recorded_model(collection, row)?,
        Some(_) => None,
    };
    Ok(Some(
        model
            .as_ref()
            .or(recorded.as_ref())
            .map_or_else(Vec::new, |model| {
                claimed_credits(model, row, person, link.page.url.as_deref(), owned)
            }),
    ))
}

/// The error of an accept of a link that the Inbox does not offer now.
fn refused(
    collection: &Collection,
    snapshot: &Snapshot,
    key: &LinkKey,
    feeds: &[(FeedRow, Option<Feed>)],
    owned: &HashSet<String>,
) -> Result<InboxError, InboxError> {
    if let Some(link) = snapshot.links.iter().find(|link| link.key == *key)
        && let Some(claim) = &link.claim
        && release_credits(collection, link, &claim.person, feeds, owned)?
            .is_some_and(|credits| credits != claim.credits)
    {
        return Ok(draft_changed(link));
    }
    Ok(InboxError::Invalid(
        "This link cannot be accepted. Refresh the Inbox.".into(),
    ))
}

/// A written link and its request and confirmation times
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OutgoingLink {
    /// The durable link identity.
    pub key: LinkKey,
    /// The page of the link.
    pub page: LinkFeed,
    /// The release of the link.
    pub release: LinkFeed,
    #[serde(deserialize_with = "read_roles")]
    /// The roles of the written side.
    pub roles: Vec<PublisherRole>,
    /// The sentence of the written side.
    pub sentence: String,
    /// The kind of the other feed, for example "Release".
    pub summary: String,
    /// The request time in Unix seconds.
    pub requested_at: Option<i64>,
    /// The label of the request way.
    pub requested_way: Option<String>,
    /// The confirmation time in Unix seconds.
    pub confirmed_at: Option<i64>,
    /// The time of the last Nostr request in Unix seconds. A later Email or
    /// Website request does not change it, so the 7 days of ADR 0331 item 11
    /// stay.
    #[serde(default)]
    pub nostr_sent_at: Option<i64>,
    /// The link state and its words, for a link that waits for the other
    /// feed (ADR 0333 item 7). The Inbox read sets it.
    #[serde(skip_deserializing)]
    pub link: Option<LinkStateWords>,
}

impl OutgoingLink {
    fn sides(&self) -> (&LinkFeed, &LinkFeed) {
        match self.key.kind {
            LinkKind::PageListsRelease | LinkKind::PersonListsRelease => {
                (&self.release, &self.page)
            }
            LinkKind::ReleaseNamesPage | LinkKind::CreditNamesPerson => (&self.page, &self.release),
        }
    }
}

/// Give each candidate with no address of the other side its address in Music
/// Index. Gives the keys of the candidates for which the read failed.
fn fill_other_addresses(
    candidates: &mut [OutgoingLink],
    person_reads: &mut PersonReads<'_>,
) -> Vec<LinkKey> {
    let mut failed = Vec::new();
    for link in candidates {
        let other = match link.key.kind {
            LinkKind::PageListsRelease
            | LinkKind::CreditNamesPerson
            | LinkKind::PersonListsRelease => &mut link.page,
            LinkKind::ReleaseNamesPage => &mut link.release,
        };
        if other.url.is_some() {
            continue;
        }
        let url = if link.key.kind == LinkKind::PersonListsRelease {
            person_reads
                .record(&other.guid)
                .map(|record| record.and_then(|record| record.url.clone()))
        } else {
            person_reads.index.feed_url(&other.guid).map_err(drop)
        };
        match url {
            Ok(url) => other.url = url,
            Err(()) => failed.push(link.key.clone()),
        }
    }
    failed
}

fn now() -> i64 {
    i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
    )
    .unwrap_or(i64::MAX)
}

fn refresh_outgoing(
    collection: &Collection,
    library: Option<&Library>,
    person_reads: &mut PersonReads<'_>,
    credit_links: &HashMap<String, Vec<CreditLink>>,
) -> Result<(), InboxError> {
    let (index, web) = (person_reads.index, person_reads.web);
    let feeds = collection_feeds(collection, library)?;
    let owned = owned_guids(&feeds);
    let owned_lower = collection_guids(&feeds);
    let stored = collection.outgoing_links()?;
    let written: Vec<_> = feeds
        .iter()
        .filter_map(|(row, _)| {
            Some((
                row,
                crate::pipeline::written_copy(collection, library, row)?,
            ))
        })
        .collect();
    let (mut candidates, read_feeds) = outgoing_candidates(&written, &feeds, &owned);
    person_candidates(
        person_reads,
        &written,
        &feeds,
        credit_links,
        &stored,
        &mut candidates,
    );
    let lookup_failed = fill_other_addresses(&mut candidates, person_reads);
    let mut reads = HashMap::new();
    // Complete each index read before a stored row changes.
    for link in candidates
        .iter()
        .chain(stored.iter().filter(|link| link.confirmed_at.is_none()))
    {
        let (_, other) = link.sides();
        // The credit links give the state of a listing in a person feed.
        if link.key.kind != LinkKind::PersonListsRelease && !reads.contains_key(&other.guid) {
            reads.insert(other.guid.clone(), index.waiting_links(&other.guid)?);
        }
    }
    let waiting = |link: &OutgoingLink| still_unlisted(link, credit_links, &reads);
    // The written side gives the current facts. The stored row gives the request.
    let mut links = Vec::new();
    for mut link in candidates.iter().cloned() {
        let old = stored.iter().find(|old| old.key == link.key);
        if old.is_none() && !waiting(&link) || old.is_some() && lookup_failed.contains(&link.key) {
            continue;
        }
        if let Some(old) = old {
            keep_stored(&mut link, old);
        }
        links.push(link);
    }
    let mut removed = Vec::new();
    for link in &stored {
        if lookup_failed.contains(&link.key) || links.iter().any(|new| new.key == link.key) {
            continue;
        }
        let inside = |guid: &str| {
            owned.contains(guid)
                || link.key.kind == LinkKind::PersonListsRelease
                    && owned_lower.contains(&guid.to_ascii_lowercase())
        };
        let own = &link.sides().0.guid;
        // The user removed the feed that has the written side.
        let own_gone =
            link.confirmed_at.is_none() && !owned_lower.contains(&own.to_ascii_lowercase());
        if own_gone || inside(&link.page.guid) && inside(&link.release.guid) {
            removed.push(link.key.clone());
        } else {
            links.push(link.clone());
        }
    }
    confirm_hosted_links(
        &mut links,
        &mut removed,
        // The written side no longer has the link.
        |link| {
            read_feeds.contains(&link.sides().0.guid)
                && !candidates.iter().any(|candidate| candidate.key == link.key)
        },
        |link| hosted_confirms(link, &written, web, person_reads),
    );
    collection.catalog_transaction(|| {
        for link in &links {
            collection.save_outgoing_link(link)?;
        }
        for key in &removed {
            collection.delete_outgoing_link(key)?;
        }
        Ok(())
    })
}

/// Confirm each link that the hosted file of the other side has (ADR 0386 item
/// 24). A link that the user removed from the written side goes. The function
/// reads each hosted file before the transaction, because a slow host must not
/// hold the database.
fn confirm_hosted_links(
    links: &mut Vec<OutgoingLink>,
    removed: &mut Vec<LinkKey>,
    removed_by_user: impl Fn(&OutgoingLink) -> bool,
    mut confirms: impl FnMut(&OutgoingLink) -> bool,
) {
    links.retain_mut(|link| {
        if let Some(time) = link.confirmed_at {
            let keep = time >= now().saturating_sub(30 * 86400);
            if !keep {
                removed.push(link.key.clone());
            }
            return keep;
        }
        if removed_by_user(link) {
            removed.push(link.key.clone());
            return false;
        }
        if confirms(link) {
            link.confirmed_at = Some(now());
        }
        true
    });
}

/// Whether the hosted file of the other side has the link. A person feed must
/// also list each credit of the release that links to it.
fn hosted_confirms(
    link: &OutgoingLink,
    written: &[(&FeedRow, Feed)],
    web: &Web,
    person_reads: &mut PersonReads<'_>,
) -> bool {
    let (own, other) = link.sides();
    let person = link.key.kind == LinkKind::PersonListsRelease;
    let read = |url: &str| {
        if person {
            person_reads.hosted(url).cloned().map_err(str::to_owned)
        } else {
            read_hosted(web, url)
        }
    };
    let Ok(Some((feed, roles))) = verify_side(read, &link.key, other, own, true) else {
        return false;
    };
    // ADR 0327 item 55: the two sides have the same role.
    link.roles.iter().all(|role| roles.contains(role))
        && (!person || covers_each_credit(&feed, link, written))
}

/// True when the listings of `person` cover each credit of the written release
/// that links to the person feed. A listing with an `itemGuid` does not cover
/// a channel credit, because Music Index gives that credit as one side only.
fn covers_each_credit(person: &Feed, link: &OutgoingLink, written: &[(&FeedRow, Feed)]) -> bool {
    let release = listed_reference(&link.release);
    let listings: Vec<_> = person
        .remote_items
        .iter()
        .map(|entry| &entry.value)
        .filter(|listing| person_feed::listing_names_feed(listing, &release, &HashSet::new()))
        .collect();
    let mut releases = written
        .iter()
        .map(|(_, feed)| feed)
        .filter(|feed| {
            feed.podcast_guid
                .as_deref()
                .is_some_and(|guid| guid.eq_ignore_ascii_case(&link.release.guid))
        })
        .peekable();
    // With no written copy, Studio cannot examine the credits.
    releases.peek().is_some()
        && releases
            .flat_map(Feed::credit_places)
            .filter(|(_, credit)| {
                credit_links_to(credit, &link.page.guid, link.page.url.as_deref())
            })
            .all(|(place, _)| {
                let item = match &place {
                    CreditPlace::Channel => None,
                    CreditPlace::Item { guid, .. } => Some(guid.as_str()),
                };
                listings
                    .iter()
                    .any(|listing| person_feed::covers(listing, item))
            })
}

/// Whether `credit` links to the person feed `guid` at `url`.
fn credit_links_to(credit: &Credit, guid: &str, url: Option<&str>) -> bool {
    match credit
        .feed_guid
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        Some(value) => value.eq_ignore_ascii_case(guid),
        None => credit.feed_url.is_some() && credit.feed_url.as_deref() == url,
    }
}

fn outgoing_candidates(
    written: &[(&FeedRow, Feed)],
    feeds: &[(FeedRow, Option<Feed>)],
    owned: &HashSet<String>,
) -> (Vec<OutgoingLink>, HashSet<String>) {
    let mut candidates: Vec<OutgoingLink> = Vec::new();
    let mut read_feeds = HashSet::new();
    for (row, model) in written {
        if let Some(own) = link_feed(row, Some(model)) {
            read_feeds.insert(own.guid);
        }
        feed_candidates(row, model, feeds, owned, &mut candidates);
    }
    (candidates, read_feeds)
}

/// Add the links from one written feed to feeds outside the collection.
fn feed_candidates(
    row: &FeedRow,
    model: &Feed,
    feeds: &[(FeedRow, Option<Feed>)],
    owned: &HashSet<String>,
    candidates: &mut Vec<OutgoingLink>,
) {
    let Some(own) = link_feed(row, Some(model)) else {
        return;
    };
    let page = model.medium.as_deref() == Some("publisher");
    if !page && !publisher::is_release(model.medium.as_deref()) {
        return;
    }
    let items = if page {
        &model.remote_items[..]
    } else {
        model
            .publisher
            .as_ref()
            .map_or(&[][..], |value| &value.remote_items)
    };
    for item in items {
        let Some(guid) = item.feed_guid.as_ref().filter(|_| item.item_guid.is_none()) else {
            continue;
        };
        if owned.contains(guid) {
            continue;
        }
        let kind = if page {
            LinkKind::ReleaseNamesPage
        } else {
            LinkKind::PageListsRelease
        };
        let other = LinkFeed {
            id: None,
            guid: guid.clone(),
            url: item.feed_url.clone(),
            title: item.title.clone().unwrap_or_else(|| "Untitled feed".into()),
            medium: item.medium.clone(),
        };
        let (page_feed, release) = if page {
            (own.clone(), other)
        } else {
            (other, own.clone())
        };
        let key = LinkKey {
            page_guid: page_feed.guid.clone(),
            release_guid: release.guid.clone(),
            kind,
        };
        if candidates.iter().any(|link| link.key == key) {
            continue;
        }
        let roles = roles_from_rel(item.rel.as_deref().unwrap_or_default());
        let words = role_words(&roles);
        let phrase = if words.is_empty() {
            String::new()
        } else {
            format!(" as {words}")
        };
        let sentence = if page {
            format!("{} lists {}{phrase}.", own.title, release.title)
        } else {
            format!("{} names {}{phrase}.", own.title, page_feed.title)
        };
        // The collection database stores the summary.
        let other_side = if page { &release } else { &page_feed };
        let summary = kind_word(other_side, feeds, None, Language::En);
        candidates.push(OutgoingLink {
            key,
            page: page_feed,
            release,
            roles,
            sentence,
            summary,
            requested_at: None,
            requested_way: None,
            confirmed_at: None,
            nostr_sent_at: None,
            link: None,
        });
    }
}

/// Whether the other feed of an outgoing link does not list our feed yet.
/// `reads` has the waiting links of each other feed, and `credit_links` has
/// the credit links of each release.
fn still_unlisted(
    link: &OutgoingLink,
    credit_links: &HashMap<String, Vec<CreditLink>>,
    reads: &HashMap<String, Vec<musicindex::WaitingLink>>,
) -> bool {
    let (own, other) = link.sides();
    if link.key.kind == LinkKind::PersonListsRelease {
        return credit_links
            .get(&own.guid.to_ascii_lowercase())
            .is_some_and(|rows| {
                rows.iter().any(|row| {
                    unlisted_credit(row, &own.guid)
                        .is_some_and(|(guid, _)| guid.eq_ignore_ascii_case(&other.guid))
                })
            });
    }
    reads.get(&other.guid).is_some_and(|rows| {
        rows.iter().any(|row| {
            row.feed_guid == own.guid
                && matches!(
                    (link.key.kind, row.direction),
                    (LinkKind::PageListsRelease, LinkDirection::MusicToPublisher)
                        | (
                            LinkKind::ReleaseNamesPage,
                            LinkDirection::PublisherToMusic | LinkDirection::PublisherToPlaylist
                        )
                )
        })
    })
}

/// The person feed and the address of a credit that the person feed does not
/// list, from one credit link of the release `release`.
fn unlisted_credit<'a>(row: &'a CreditLink, release: &str) -> Option<(&'a str, Option<&'a str>)> {
    let credit = row.half_a.as_ref()?;
    if row.half_b.is_some()
        || !row.work_feed_guid.eq_ignore_ascii_case(release)
        || !person_feed::is_person_medium(row.target_medium.as_deref())
    {
        return None;
    }
    let guid = row
        .entity_feed_guid
        .as_deref()
        .filter(|guid| !guid.is_empty())?;
    Some((guid, credit.target_feed_url.as_deref()))
}

/// Add a row for a written release that credits a person feed outside the
/// collection. Such a row shows that the feed does not list the release (ADR
/// 0335 item 13). A stored row stays while the written release has its credit.
fn person_candidates(
    reads: &mut PersonReads<'_>,
    written: &[(&FeedRow, Feed)],
    feeds: &[(FeedRow, Option<Feed>)],
    credit_links: &HashMap<String, Vec<CreditLink>>,
    stored: &[OutgoingLink],
    candidates: &mut Vec<OutgoingLink>,
) {
    let owned = collection_guids(feeds);
    for (row, written) in written {
        let Some(own) = link_feed(row, Some(written))
            .filter(|own| publisher::is_release(own.medium.as_deref()))
        else {
            continue;
        };
        let indexed = credit_links
            .get(&own.guid.to_ascii_lowercase())
            .into_iter()
            .flatten()
            .filter_map(|link| unlisted_credit(link, &own.guid));
        let kept = stored
            .iter()
            .filter(|link| {
                link.key.kind == LinkKind::PersonListsRelease
                    && link.key.release_guid.eq_ignore_ascii_case(&own.guid)
            })
            .map(|link| (link.key.page_guid.as_str(), link.page.url.as_deref()));
        let credits = written.credit_places();
        for (guid, url) in indexed.chain(kept) {
            let key = LinkKey {
                page_guid: guid.to_owned(),
                release_guid: own.guid.clone(),
                kind: LinkKind::PersonListsRelease,
            };
            if owned.contains(&guid.to_ascii_lowercase())
                || candidates.iter().any(|link| link.key == key)
            {
                continue;
            }
            let Some((_, credit)) = credits
                .iter()
                .find(|(_, credit)| credit_links_to(credit, guid, url))
            else {
                continue;
            };
            let listed = reads.record(guid).ok().flatten().cloned();
            let old = stored.iter().find(|link| link.key == key);
            let page = LinkFeed {
                id: None,
                guid: guid.to_owned(),
                url: credit
                    .feed_url
                    .clone()
                    .or_else(|| url.map(str::to_owned))
                    .or_else(|| listed.as_ref().and_then(|feed| feed.url.clone())),
                title: listed
                    .and_then(|feed| feed.title)
                    .or_else(|| old.map(|link| link.page.title.clone()))
                    .unwrap_or_else(|| credit.name.clone()),
                medium: Some("person".into()),
            };
            candidates.push(OutgoingLink {
                key,
                sentence: format!(
                    "{} credits {} with a link to this person feed.",
                    own.title, credit.name
                ),
                // The collection database stores the summary.
                summary: kind_word(&page, feeds, None, Language::En),
                page,
                release: own.clone(),
                roles: Vec::new(),
                requested_at: None,
                requested_way: None,
                confirmed_at: None,
                nostr_sent_at: None,
                link: None,
            });
        }
    }
}

/// The GUIDs of the feeds of the collection.
fn owned_guids(feeds: &[(FeedRow, Option<Feed>)]) -> HashSet<String> {
    feeds
        .iter()
        .filter_map(|(row, model)| link_feed(row, model.as_ref()).map(|feed| feed.guid))
        .chain(feeds.iter().filter_map(|(row, _)| row.podcast_guid.clone()))
        .collect()
}

/// Give a new read of a link the request and confirmation of its stored row.
fn keep_stored(link: &mut OutgoingLink, stored: &OutgoingLink) {
    link.requested_at = stored.requested_at;
    link.requested_way.clone_from(&stored.requested_way);
    // A changed role needs a new confirmation.
    link.confirmed_at = stored.confirmed_at.filter(|_| stored.roles == link.roles);
    link.nostr_sent_at = stored.nostr_sent_at;
    // The index can lose the address of a link with only a GUID.
    let (new, old) = match link.key.kind {
        LinkKind::PageListsRelease | LinkKind::CreditNamesPerson | LinkKind::PersonListsRelease => {
            (&mut link.page, &stored.page)
        }
        LinkKind::ReleaseNamesPage => (&mut link.release, &stored.release),
    };
    if new.url.is_none() {
        new.url.clone_from(&old.url);
    }
}

/// Store each outgoing link that a write added to a feed (ADR 0386 item 22)
///
/// `before` is the written copy from before the write. Music Index is not
/// necessary for these rows.
///
/// # Errors
/// Gives an [`InboxError`] when the collection cannot be read or changed.
pub(crate) fn record_written_links(
    collection: &Collection,
    library: Option<&Library>,
    id: FeedId,
    before: Option<&Feed>,
    after: &Feed,
) -> Result<(), InboxError> {
    let feeds = collection_feeds(collection, library)?;
    let Some((row, _)) = feeds.iter().find(|(row, _)| row.id == id) else {
        return Ok(());
    };
    let owned = owned_guids(&feeds);
    let mut old = Vec::new();
    if let Some(before) = before {
        feed_candidates(row, before, &feeds, &owned, &mut old);
    }
    let mut links = Vec::new();
    feed_candidates(row, after, &feeds, &owned, &mut links);
    // A placeholder GUID changes at a later write. That write stores the link
    // with the real GUID.
    links.retain(|link| {
        !crate::pipeline::has_placeholder_guid(&link.sides().0.guid)
            && !old.iter().any(|old| old.key == link.key)
    });
    let stored = collection.outgoing_links()?;
    collection.catalog_transaction(|| {
        for mut link in links {
            if let Some(stored) = stored.iter().find(|stored| stored.key == link.key) {
                keep_stored(&mut link, stored);
            }
            collection.save_outgoing_link(&link)?;
        }
        Ok(())
    })
}

/// The kind word of the other feed of a link (ADR 0356 item 8). An empty text
/// says that Studio does not know the kind.
fn kind_word(
    other: &LinkFeed,
    feeds: &[(FeedRow, Option<Feed>)],
    track_count: Option<usize>,
    language: Language,
) -> String {
    let guid = Some(other.guid.as_str());
    let matching: Vec<_> = feeds
        .iter()
        .filter_map(|(row, model)| {
            let model = model
                .as_ref()
                .filter(|feed| feed.podcast_guid.as_deref() == guid);
            (model.is_some() || row.podcast_guid.as_deref() == guid).then_some((row, model))
        })
        .collect();
    // Two feeds of the collection can have one GUID. The kind and the tracks
    // come from the same feed: the feed of the link, else the feed at its address.
    let found = matching
        .iter()
        .find(|(row, _)| other.id == Some(row.id.0))
        .or_else(|| {
            let url = other.url.as_deref()?;
            matching.iter().find(|(row, _)| {
                row.public_url
                    .as_deref()
                    .is_some_and(|own| same_feed_address(own, url))
            })
        })
        .or(matching.first());
    let model = found.and_then(|(_, model)| *model);
    let medium = other
        .medium
        .as_deref()
        .or_else(|| model.and_then(|feed| feed.medium.as_deref()))
        .or_else(|| found.and_then(|(row, _)| row.medium.as_deref()));
    let word = match medium {
        None => "",
        Some(medium) if person_feed::is_person_medium(Some(medium)) => "Person feed",
        Some(medium) => match crate::medium_problem::edited_medium(medium) {
            Some("music") => {
                return resolve_known_release_kind(
                    found.and_then(|(row, _)| row.release_kind.as_deref()),
                    track_count.or_else(|| model.map(|feed| feed.items.len())),
                )
                .map_or_else(String::new, |kind| kind.label(language));
            }
            Some("musicL") => "Playlist",
            Some("publisher") => "Page",
            Some("podcast") => "Podcast",
            _ => "Feed",
        },
    };
    word.to_owned()
}

/// The words of a claim with the roles of the link (ADR 0333 item 7).
fn claim_words(roles: &[PublisherRole], language: Language) -> LinkStateWords {
    let roles = roles.iter().map(|role| role.as_str()).collect::<Vec<_>>();
    LinkStateWords::new(LinkState::Claim, &roles, language)
}

/// The ways that the other feed supports
#[derive(Debug, Serialize)]
pub struct Contact {
    /// The title of the other feed.
    pub title: String,
    /// The sentence of the written side.
    pub sentence: String,
    /// The fixed request text.
    pub text: String,
    /// The contact ways in display sequence.
    pub ways: Vec<ContactWay>,
    /// The addresses of the written link.
    pub request: LinkRequest,
    /// The contact read error, when one exists.
    pub error: Option<String>,
    /// The cause when a known receiver key cannot get a request.
    pub nostr_reason: Option<String>,
    #[serde(skip)]
    receiver_key: Option<String>,
}

/// One contact way and its address
#[derive(Debug, Serialize)]
pub struct ContactWay {
    /// The contact way identifier.
    pub way: &'static str,
    /// The contact way label.
    pub label: &'static str,
    /// The contact address, when one exists.
    pub address: Option<String>,
    /// The address that opens the contact app.
    pub url: Option<String>,
    /// The Nostr sender, receiver and send time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nostr: Option<NostrWay>,
}

/// The addresses of the written link, with no free text
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkRequest {
    /// The request format version.
    pub version: u8,
    /// The GUID of the feed with the written side.
    pub feed_guid: String,
    /// The address of the feed with the written side.
    pub feed_url: Option<String>,
    /// The GUID of the other feed.
    pub other_feed_guid: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// The item GUID, when the link names an item.
    pub item_guid: Option<String>,
}

fn outgoing_link(collection: &Collection, key: &LinkKey) -> Result<OutgoingLink, InboxError> {
    collection
        .outgoing_links()?
        .into_iter()
        .find(|link| &link.key == key && link.confirmed_at.is_none())
        .ok_or_else(|| {
            InboxError::Invalid(
                "This link is not waiting for the other side. Refresh the Inbox.".into(),
            )
        })
}

/// Read the contact ways of the other feed
///
/// # Errors
/// Gives an error when the collection or the link cannot be read.
fn contact_read(collection: &Collection, web: &Web, key: &LinkKey) -> Result<Contact, InboxError> {
    let link = outgoing_link(collection, key)?;
    let (own, other) = link.sides();
    let words = role_words(&link.roles);
    let phrase = if words.is_empty() {
        String::new()
    } else {
        format!(" as {words}")
    };
    let text = format!(
        "{} links to {}{phrase}. Studio, or each tool with an Inbox, can confirm it.",
        own.title, other.title
    );
    let mut result = Contact {
        title: other.title.clone(),
        sentence: link.sentence.clone(),
        text,
        ways: Vec::new(),
        request: LinkRequest {
            version: 1,
            feed_guid: own.guid.clone(),
            feed_url: own.url.clone(),
            other_feed_guid: other.guid.clone(),
            item_guid: None,
        },
        error: None,
        nostr_reason: None,
        receiver_key: None,
    };
    let read = other
        .url
        .as_deref()
        .ok_or_else(|| "The other feed has no address.".to_owned())
        .and_then(|url| discover::read_feed(web, url).map_err(|error| error.message));
    match read {
        Ok(read) if publisher::has_podcast_guid(&read.feed, &other.guid) => {
            let feed = read.feed;
            // ADR 0335 item 18: a key of a person feed is a contact item.
            result.receiver_key = if link.key.kind == LinkKind::PersonListsRelease {
                crate::profiles::person_feed_keys(&feed).into_iter().next()
            } else {
                crate::profiles::channel_keys(&feed)
                    .into_iter()
                    .next()
                    .map(|(_, key)| key)
            };
            let email = [
                feed.owner.as_ref().and_then(|owner| owner.email.as_deref()),
                feed.managing_editor.as_deref(),
                feed.web_master.as_deref(),
            ]
            .into_iter()
            .flatten()
            .find_map(email_address);
            if let Some(address) = email {
                let url = format!(
                    "mailto:{}?subject={}&body={}",
                    encode(&address).replace("%40", "@"),
                    encode(&format!("Confirm a link to {}", other.title)),
                    encode(
                        &result
                            .text
                            .replace("\r\n", "\n")
                            .replace('\r', "\n")
                            .replace('\n', "\r\n")
                    )
                );
                result.ways.push(ContactWay {
                    nostr: None,
                    way: "email",
                    label: "Email",
                    address: Some(address),
                    url: Some(url),
                });
            }
            if let Some(address) = feed.link.filter(|address| {
                url::Url::parse(address).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
            }) {
                result.ways.push(ContactWay {
                    nostr: None,
                    way: "website",
                    label: "Website",
                    url: Some(address.clone()),
                    address: Some(address),
                });
            }
        }
        Ok(_) => result.error = Some("The other feed has a different GUID.".into()),
        Err(error) => result.error = Some(error),
    }
    result.ways.push(ContactWay {
        nostr: None,
        way: "music_index",
        label: "Music Index",
        address: None,
        url: None,
    });
    Ok(result)
}

fn email_address(value: &str) -> Option<String> {
    let address = value.split('(').next()?.trim();
    let (local, domain) = address.split_once('@')?;
    (!local.is_empty()
        && !domain.is_empty()
        && !address
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || "<>".contains(c)))
    .then(|| address.to_owned())
}

fn encode(value: &str) -> String {
    use std::fmt::Write;
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            write!(encoded, "%{byte:02X}").expect("A string accepts each byte.");
        }
    }
    encoded
}

/// Record the time and way of a request
///
/// # Errors
/// Gives an error for an unknown link, an unknown way, or a collection error.
pub fn requested(collection: &Collection, key: &LinkKey, way: &str) -> Result<(), InboxError> {
    let label = match way {
        "email" => "Email",
        "website" => "Website",
        "nostr" => "Nostr",
        _ => {
            return Err(InboxError::Invalid(
                "Select Email, Website or Nostr.".into(),
            ));
        }
    };
    let mut link = outgoing_link(collection, key)?;
    let time = now();
    link.requested_at = Some(time);
    link.requested_way = Some(label.into());
    if way == "nostr" {
        link.nostr_sent_at = Some(time);
    }
    Ok(collection.save_outgoing_link(&link)?)
}

fn read_roles<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<PublisherRole>, D::Error> {
    Vec::<String>::deserialize(deserializer)?
        .iter()
        .map(|role| {
            PublisherRole::parse(role)
                .ok_or_else(|| serde::de::Error::custom("The link has an unknown role."))
        })
        .collect()
}
