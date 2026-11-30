//! Change sets: one recipient operation in many feeds (ADR 0207).
//!
//! [`apply`] changes the model of one feed. [`make_change_set`] puts the
//! change in the draft of each feed of a scope, and keeps the draft from
//! before the change. [`discard_change_set`] puts these drafts back.
//! Nothing here writes to a host: the write goes through
//! `pipeline::write_draft` for each feed (ADR 0007).

use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;

use serde::{Deserialize, Serialize};

use crate::collection::{ChangeSetFeedRow, Collection, FeedId, now};
use crate::feed::{AtomLink, Entry, FeeReading, Feed, Funding, Person, Recipient, ValueBlock};
use crate::keysend::{self, Lookup};
use crate::people::{self, Identity, PersonId};
use crate::pipeline::{self, PipelineError, PipelineErrorKind};
use crate::publisher::Catalog;
use crate::roles;

/// One People value added to a draft during review (ADR 0279 item 9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filled {
    /// The feed that contains the value.
    pub feed_id: FeedId,
    /// `channel` or the item GUID.
    pub place: String,
    /// `npub`, `href`, `link` or `alternate`.
    pub kind: String,
    /// The credit name for a credit value.
    pub credit_name: Option<String>,
    /// The value that review added.
    pub value: String,
    /// The position of the credit in the credit list of its place. A channel
    /// value has none.
    #[serde(default)]
    pub index: Option<usize>,
    /// The value before the fill: none, or an empty text. Leave Them Out puts
    /// it back, so that the bytes of the source stay the same (ADR 0012).
    #[serde(default)]
    pub previous: Option<String>,
}

/// Values that review added for one person (ADR 0279 item 9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilledPerson {
    /// The person that supplied the value.
    pub person_id: PersonId,
    /// The person's name.
    pub name: String,
    /// Values added to the review drafts.
    pub values: Vec<Filled>,
}

/// Fill empty credit values and eligible publisher websites in review drafts.
///
/// # Errors
///
/// Gives a [`PipelineError`] when collection data or a draft cannot be read or changed.
pub fn fill_drafts(
    collection: &Collection,
    feeds: &[FeedId],
    left_out: &[PersonId],
) -> Result<Vec<FilledPerson>, PipelineError> {
    let excluded: HashSet<PersonId> = left_out.iter().copied().collect();
    let all_people = people::people(collection)?;
    let mut filled = Vec::new();
    for person in all_people
        .iter()
        .filter(|person| !excluded.contains(&person.id))
    {
        let mut person_filled = Vec::new();
        for &feed_id in feeds {
            if collection.draft(feed_id)?.is_none() {
                continue;
            }
            let (mut model, _) = pipeline::draft_model(collection, feed_id)?;
            let picks = person_picks(collection, &all_people, person, feed_id, &model)?;
            let mut changes = Vec::new();
            fill_credit(feed_id, &mut model, &picks.credits, &mut changes);
            fill_publisher(feed_id, &mut model, &picks.publisher, &mut changes);
            if !changes.is_empty() {
                pipeline::edit_draft(collection, feed_id, |draft| *draft = model)?;
                person_filled.extend(changes);
            }
        }
        if !person_filled.is_empty() {
            filled.push(FilledPerson {
                person_id: person.id,
                name: person.name.clone(),
                values: person_filled,
            });
        }
    }
    Ok(filled)
}

/// One value that People can add to a draft (ADR 0280 item 1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposal {
    /// The feed that receives the value.
    pub feed_id: FeedId,
    /// The kind of value: `npub`, `href`, `link` or `alternate`.
    pub kind: String,
    /// The credit name, for `npub` and `href`.
    pub credit_name: Option<String>,
    /// The path of the place in the model JSON of the draft. It ends in `/-`
    /// for a value that the user adds at the end of a list.
    pub path: String,
    /// A string, or the object of a new `AtomLink` for `alternate`.
    pub value: serde_json::Value,
}

/// The proposals of one person (ADR 0280 item 1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonProposals {
    /// The person that supplies the values.
    pub person_id: PersonId,
    /// The name of the person.
    pub name: String,
    /// The values that the person can add.
    pub proposals: Vec<Proposal>,
}

/// Find the values that People can add to the drafts of `feeds`. The function
/// reads each draft and changes none (ADR 0280 items 1 and 11). A place that
/// has a value is not a proposal, and a removed value is one again (ADR 0280
/// item 9).
///
/// # Errors
///
/// Gives a [`PipelineError`] when collection data or a draft cannot be read.
pub fn proposals(
    collection: &Collection,
    feeds: &[FeedId],
) -> Result<Vec<PersonProposals>, PipelineError> {
    let all_people = people::people(collection)?;
    let mut by_person: Vec<Vec<Proposal>> = vec![Vec::new(); all_people.len()];
    for &feed_id in feeds {
        if collection.draft(feed_id)?.is_none() {
            continue;
        }
        let (model, _) = pipeline::draft_model(collection, feed_id)?;
        for (person, found) in all_people.iter().zip(&mut by_person) {
            let picks = person_picks(collection, &all_people, person, feed_id, &model)?;
            found.extend(picks.proposals(feed_id));
        }
    }
    Ok(all_people
        .iter()
        .zip(by_person)
        .filter(|(_, found)| !found.is_empty())
        .map(|(person, found)| PersonProposals {
            person_id: person.id,
            name: person.name.clone(),
            proposals: found,
        })
        .collect())
}

/// Put each proposal of one person into the drafts of `feeds` (ADR 0280 items
/// 4 and 6). The function selects the proposals again, so a place that has a
/// value now does not change. It gives the feeds that changed.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the person is unknown, or when collection
/// data or a draft cannot be read or changed.
pub fn use_proposals(
    collection: &Collection,
    person_id: PersonId,
    feeds: &[FeedId],
) -> Result<Vec<FeedId>, PipelineError> {
    let all_people = people::people(collection)?;
    let person = all_people
        .iter()
        .find(|person| person.id == person_id)
        .ok_or_else(|| {
            PipelineError::new(
                PipelineErrorKind::InvalidModel,
                format!("person {} is not in People", person_id.0),
            )
        })?;
    let mut changed = Vec::new();
    for &feed_id in feeds {
        if collection.draft(feed_id)?.is_none() {
            continue;
        }
        let (model, _) = pipeline::draft_model(collection, feed_id)?;
        let picks = person_picks(collection, &all_people, person, feed_id, &model)?;
        if picks.credits.is_empty() && picks.publisher.is_empty() {
            continue;
        }
        pipeline::edit_draft(collection, feed_id, |draft| {
            let mut applied = Vec::new();
            fill_credit(feed_id, draft, &picks.credits, &mut applied);
            fill_publisher(feed_id, draft, &picks.publisher, &mut applied);
        })?;
        changed.push(feed_id);
    }
    Ok(changed)
}

/// A credit that People can fill (ADR 0279 items 5 to 8).
struct CreditPick {
    /// The index of the credit list in [`credit_slots`].
    list: usize,
    /// The index of the credit in its list.
    index: usize,
    /// `channel`, or the GUID of the item or live item.
    place: String,
    /// The path of the credit list in the model JSON.
    path: String,
    /// True for the key, false for the website.
    is_key: bool,
    credit_name: String,
    value: String,
}

/// A publisher value that People can add (ADR 0279 item 10).
enum PublisherPick {
    /// The default website, for an empty `link`.
    Link(String),
    /// A website for an `atom:link` with `rel="alternate"`.
    Alternate(String),
}

/// Every value that People can add to one feed for one person.
struct Picks {
    credits: Vec<CreditPick>,
    publisher: Vec<PublisherPick>,
}

impl Picks {
    /// The picks as proposals (ADR 0280 item 1).
    fn proposals(&self, feed_id: FeedId) -> Vec<Proposal> {
        let credits = self.credits.iter().map(|pick| Proposal {
            feed_id,
            kind: if pick.is_key { "npub" } else { "href" }.into(),
            credit_name: Some(pick.credit_name.clone()),
            path: format!(
                "{}/{}/{}",
                pick.path,
                pick.index,
                if pick.is_key { "npub" } else { "href" }
            ),
            value: pick.value.clone().into(),
        });
        let publisher = self.publisher.iter().map(|pick| match pick {
            PublisherPick::Link(value) => Proposal {
                feed_id,
                kind: "link".into(),
                credit_name: None,
                path: "link".into(),
                value: value.clone().into(),
            },
            PublisherPick::Alternate(value) => Proposal {
                feed_id,
                kind: "alternate".into(),
                credit_name: None,
                path: "atom_links/-".into(),
                value: serde_json::to_value(alternate_link(value)).unwrap_or_default(),
            },
        });
        credits.chain(publisher).collect()
    }
}

/// The `atom:link` of a website that is not the channel link.
fn alternate_link(website: &str) -> AtomLink {
    AtomLink {
        href: Some(website.to_owned()),
        rel: Some("alternate".into()),
        ..AtomLink::default()
    }
}

/// Select the values that one person can add to one feed. The function reads
/// the model and changes nothing, so [`fill_drafts`] and [`proposals`] share
/// each rule of ADR 0279 items 5 to 8, 10 and 12.
fn person_picks(
    collection: &Collection,
    all_people: &[people::Person],
    person: &people::Person,
    feed_id: FeedId,
    feed: &Feed,
) -> Result<Picks, PipelineError> {
    let publisher = if publisher_is_eligible(collection, all_people, person, feed_id, feed)? {
        publisher_picks(person, feed)
    } else {
        Vec::new()
    };
    Ok(Picks {
        credits: credit_picks(person, feed),
        publisher,
    })
}

/// Each credit list of a feed: its place (`channel`, or the GUID of its item
/// or live item), its path in the model JSON and its credits (ADR 0279 item 5).
fn credit_slots(feed: &Feed) -> Vec<(String, String, &[Entry<Person>])> {
    let mut slots = vec![(
        "channel".to_owned(),
        "persons".to_owned(),
        &feed.persons[..],
    )];
    for (index, entry) in feed.items.iter().enumerate() {
        slots.push((
            entry.value.guid.clone().unwrap_or_default(),
            format!("items/{index}/persons"),
            &entry.value.persons[..],
        ));
    }
    for (index, entry) in feed.live_items.iter().enumerate() {
        slots.push((
            entry.value.item.guid.clone().unwrap_or_default(),
            format!("live_items/{index}/item/persons"),
            &entry.value.item.persons[..],
        ));
    }
    slots
}

/// The same lists as [`credit_slots`], to change them.
fn credit_lists(feed: &mut Feed) -> Vec<(String, &mut Vec<Entry<Person>>)> {
    let mut lists = vec![("channel".to_owned(), &mut feed.persons)];
    for entry in &mut feed.items {
        lists.push((
            entry.value.guid.clone().unwrap_or_default(),
            &mut entry.value.persons,
        ));
    }
    for entry in &mut feed.live_items {
        lists.push((
            entry.value.item.guid.clone().unwrap_or_default(),
            &mut entry.value.item.persons,
        ));
    }
    lists
}

fn is_person_credit(person: &people::Person, credit: &crate::feed::Person) -> bool {
    let name = people::normal_name(&credit.name);
    let named = name == people::normal_name(&person.name)
        || person
            .credit_names
            .iter()
            .any(|credit_name| credit_name.normal == name);
    named
        || person.keys.iter().any(|key| {
            key.npub
                .eq_ignore_ascii_case(credit.npub.as_deref().unwrap_or(""))
        })
}

/// The empty keys and websites of the credits of a person (ADR 0279 items 5
/// to 8). A person with more than one key gives no key (ADR 0279 item 6).
fn credit_picks(person: &people::Person, feed: &Feed) -> Vec<CreditPick> {
    let key = (person.keys.len() == 1).then(|| person.keys[0].npub.as_str());
    let default = person.href.trim();
    let mut picks = Vec::new();
    for (list, (place, path, credits)) in credit_slots(feed).into_iter().enumerate() {
        for (index, credit) in credits.iter().enumerate() {
            if !is_person_credit(person, &credit.value) {
                continue;
            }
            let pick = |is_key: bool, value: &str| CreditPick {
                list,
                index,
                place: place.clone(),
                path: path.clone(),
                is_key,
                credit_name: credit.value.name.clone(),
                value: value.to_owned(),
            };
            if credit.value.npub.as_deref().unwrap_or("").trim().is_empty()
                && let Some(key) = key
            {
                picks.push(pick(true, key));
            }
            if credit.value.href.as_deref().unwrap_or("").trim().is_empty() && !default.is_empty() {
                picks.push(pick(false, default));
            }
        }
    }
    picks
}

/// Put the picks of [`credit_picks`] into a model. `values` gets one
/// [`Filled`] for each change.
fn fill_credit(feed_id: FeedId, feed: &mut Feed, picks: &[CreditPick], values: &mut Vec<Filled>) {
    let mut lists = credit_lists(feed);
    for pick in picks {
        let Some(credit) = lists
            .get_mut(pick.list)
            .and_then(|(_, credits)| credits.get_mut(pick.index))
        else {
            continue;
        };
        let field = if pick.is_key {
            &mut credit.value.npub
        } else {
            &mut credit.value.href
        };
        values.push(Filled {
            feed_id,
            place: pick.place.clone(),
            kind: if pick.is_key { "npub" } else { "href" }.into(),
            credit_name: Some(pick.credit_name.clone()),
            value: pick.value.clone(),
            index: Some(pick.index),
            previous: field.replace(pick.value.clone()),
        });
    }
}

/// Can People add websites to this publisher feed? The person is a member,
/// the only member, and the feed has a file host and a path (ADR 0279 item 10).
fn publisher_is_eligible(
    collection: &Collection,
    all_people: &[people::Person],
    person: &people::Person,
    feed_id: FeedId,
    feed: &Feed,
) -> Result<bool, PipelineError> {
    if feed.medium.as_deref() != Some("publisher") || !person.members.contains(&feed_id) {
        return Ok(false);
    }
    let members = all_people
        .iter()
        .filter(|p| p.members.contains(&feed_id))
        .count();
    let row = collection.feed(feed_id)?;
    Ok(members == 1 && row.connector_id.is_some() && row.path.is_some())
}

/// The websites of a person for a publisher feed (ADR 0279 item 10): the
/// default website in an empty `link`, and an alternate `atom:link` for each
/// other website and for a default that is not the `link`. A website that
/// the feed already names is not a pick.
fn publisher_picks(person: &people::Person, feed: &Feed) -> Vec<PublisherPick> {
    let default = person.href.trim();
    let mut named: HashSet<&str> = feed
        .atom_links
        .iter()
        .filter_map(|link| link.value.href.as_deref())
        .chain(feed.link.as_deref())
        .collect();
    let mut picks = Vec::new();
    if feed.link.as_deref().unwrap_or("").trim().is_empty() && !default.is_empty() {
        named.insert(default);
        picks.push(PublisherPick::Link(default.to_owned()));
    }
    for website in person
        .websites
        .iter()
        .map(|website| website.value.trim())
        .chain([default])
        .filter(|value| !value.is_empty())
    {
        if named.insert(website) {
            picks.push(PublisherPick::Alternate(website.to_owned()));
        }
    }
    picks
}

/// Put the picks of [`publisher_picks`] into a model. `values` gets one
/// [`Filled`] for each change.
fn fill_publisher(
    feed_id: FeedId,
    feed: &mut Feed,
    picks: &[PublisherPick],
    values: &mut Vec<Filled>,
) {
    for pick in picks {
        let (kind, value, previous) = match pick {
            PublisherPick::Link(value) => ("link", value, feed.link.replace(value.clone())),
            PublisherPick::Alternate(value) => {
                feed.atom_links.push(Entry::new(alternate_link(value)));
                ("alternate", value, None)
            }
        };
        values.push(Filled {
            feed_id,
            place: "channel".into(),
            kind: kind.into(),
            credit_name: None,
            value: value.clone(),
            index: None,
            previous,
        });
    }
}

/// Remove values previously added by review when each draft still holds them.
///
/// # Errors
///
/// Gives a [`PipelineError`] when a draft cannot be read or changed.
pub fn leave_out(collection: &Collection, filled: &[Filled]) -> Result<(), PipelineError> {
    let mut by_feed: HashMap<FeedId, Vec<&Filled>> = HashMap::new();
    for value in filled {
        by_feed.entry(value.feed_id).or_default().push(value);
    }
    for (feed_id, values) in by_feed {
        if collection.draft(feed_id)?.is_none() {
            continue;
        }
        let (mut model, _) = pipeline::draft_model(collection, feed_id)?;
        for value in values {
            match value.kind.as_str() {
                "link"
                    if value.place == "channel"
                        && model.link.as_deref() == Some(value.value.as_str()) =>
                {
                    model.link.clone_from(&value.previous);
                }
                "alternate" => model.atom_links.retain(|link| {
                    !(link.value.href.as_deref() == Some(value.value.as_str())
                        && link.value.rel.as_deref() == Some("alternate"))
                }),
                "npub" | "href" => remove_credit_fill(&mut model, value),
                _ => {}
            }
        }
        pipeline::edit_draft(collection, feed_id, |draft| *draft = model)?;
    }
    Ok(())
}

fn remove_credit_fill(feed: &mut Feed, value: &Filled) {
    let Some(index) = value.index else { return };
    for (place, credits) in credit_lists(feed) {
        if place != value.place {
            continue;
        }
        let Some(credit) = credits.get_mut(index) else {
            continue;
        };
        let credit = &mut credit.value;
        if credit.name != value.credit_name.as_deref().unwrap_or("") {
            continue;
        }
        let field = match value.kind.as_str() {
            "npub" => &mut credit.npub,
            "href" => &mut credit.href,
            _ => continue,
        };
        if field.as_deref() == Some(value.value.as_str()) {
            field.clone_from(&value.previous);
        }
    }
}

/// The identity of a recipient (ADR 0207 item 3). An empty custom key or
/// custom value is the same as none.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RecipientKey {
    /// `address`.
    pub address: String,
    /// `customKey`.
    pub custom_key: Option<String>,
    /// `customValue`.
    pub custom_value: Option<String>,
}

impl RecipientKey {
    /// The address, the custom key and the custom value, with empty text for
    /// a missing custom key or custom value.
    #[must_use]
    pub fn parts(&self) -> (&str, &str, &str) {
        (
            &self.address,
            self.custom_key.as_deref().unwrap_or(""),
            self.custom_value.as_deref().unwrap_or(""),
        )
    }

    /// True when `recipient` has this identity.
    #[must_use]
    pub fn matches(&self, recipient: &Recipient) -> bool {
        let other = (
            recipient.address.as_deref().unwrap_or(""),
            recipient.custom_key.as_deref().unwrap_or(""),
            recipient.custom_value.as_deref().unwrap_or(""),
        );
        self.parts() == other
    }
}

/// The members of one wallet (ADR 0207 items 34 and 38). An operation acts on
/// each recipient that a member matches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wallet {
    /// The key of the wallet. The change set keeps it as its recipient.
    pub key: RecipientKey,
    /// The keys that name the wallet: the key itself, and each Lightning
    /// address whose lookup gives the key.
    pub members: Vec<RecipientKey>,
}

impl Wallet {
    /// A wallet whose only member is `key`.
    #[must_use]
    pub fn single(key: RecipientKey) -> Self {
        Self {
            members: vec![key.clone()],
            key,
        }
    }

    /// True when a member matches `recipient`.
    #[must_use]
    pub fn matches(&self, recipient: &Recipient) -> bool {
        self.members.iter().any(|m| m.matches(recipient))
    }

    /// True when a member is equal to `key`.
    #[must_use]
    pub fn has(&self, key: &RecipientKey) -> bool {
        self.members.iter().any(|m| m.parts() == key.parts())
    }
}

/// One operation on a recipient (ADR 0207 items 12, 14 and 16, ADR 0207).
// The person operations hold their values, so that `apply` stays a pure
// function. The operation is not in a hot path.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RecipientOperation {
    /// Move each release from one file host to a different file host (ADR
    /// 0148 items 16 to 18). No recipient changes. The caller gives the
    /// change of each feed through [`make_move_change_set`].
    MoveReleases {
        /// The ID of the file host that the releases leave.
        from: i64,
        /// The name of that file host, for the review.
        from_name: String,
        /// The ID of the new file host.
        to: i64,
        /// The name of the new file host, for the review.
        to_name: String,
        /// The check box of ADR 0148 item 5.
        delete_later: bool,
        /// The waiting time of the old copies.
        wait_days: u32,
    },
    /// The changes of the Catalog (ADR 0254 item 34).
    Catalog,
    /// Move publisher pages and their releases (ADR 0243 items 1 to 3).
    MovePages {
        /// The names of the moved pages (ADR 0243 item 3).
        page_names: Vec<String>,
        /// The moved release title, when the move changes one release (ADR 0243 item 3).
        release_title: Option<String>,
        /// The target page name (ADR 0243 item 3).
        target_name: String,
        /// The role of the moved page or release (ADR 0243 item 3).
        role: String,
    },
    /// Replace the address, the custom pair and the type.
    ChangeAddress {
        /// The new `address`.
        address: String,
        /// The new `customKey`.
        custom_key: Option<String>,
        /// The new `customValue`.
        custom_value: Option<String>,
        /// The new `type`.
        recipient_type: Option<String>,
    },
    /// Replace `name`.
    Rename {
        /// The new `name`.
        name: String,
    },
    /// Delete the recipient.
    Remove,
    /// Add the recipient to each value block.
    Add {
        /// `name`.
        name: Option<String>,
        /// `type`.
        recipient_type: Option<String>,
        /// `address`.
        address: String,
        /// `customKey`.
        custom_key: Option<String>,
        /// `customValue`.
        custom_value: Option<String>,
        /// The split of the new recipient, from 1 to 99.
        percent: u64,
    },
    /// Replace each `node` recipient of the wallet with an `lnaddress`
    /// recipient (ADR 0207 item 44).
    UseLnaddress {
        /// The Lightning address.
        address: String,
    },
    /// Give each recipient of the wallet of a person a new address, and
    /// merge the recipients that then have the same key (ADR 0203 item 26).
    UseAddress {
        /// The new `address`.
        address: String,
        /// The new `customKey`.
        custom_key: Option<String>,
        /// The new `customValue`.
        custom_value: Option<String>,
        /// The new `type`.
        recipient_type: String,
    },
    /// Replace the payment name, the credit name, or both, of a person.
    RenamePerson {
        /// The new name.
        name: String,
        /// True to rename the recipients of the wallet.
        payment: bool,
        /// True to rename the credits that `credits` matches.
        credit: bool,
        /// The credits of the person.
        credits: CreditMatch,
    },
    /// Add the payee, the credit and the support link of a person to the
    /// channel.
    AddToReleases {
        /// The payee part.
        payee: Option<NewPayee>,
        /// The credit part.
        credit: Option<NewCredit>,
        /// The support link part.
        support_link: Option<NewSupportLink>,
        /// The credits of the person.
        credits: CreditMatch,
    },
    /// Add the credit of a person to the channel of one publisher feed, and
    /// keep it as its own operation (ADR 0118 items 2 and 12). The change
    /// works as [`RecipientOperation::AddToReleases`] with only `credit`.
    CreditFeed {
        /// The credit part.
        credit: NewCredit,
        /// The credits of the person.
        credits: CreditMatch,
    },
    /// Remove the payee, the credit, or both, of a person.
    RemovePerson {
        /// True to remove the recipients of the wallet.
        payee: bool,
        /// True to remove the credits that `credits` matches.
        credit: bool,
        /// The credits of the person.
        credits: CreditMatch,
    },
    /// Correct the feeds of a person (ADR 0203 items 71 to 73). Each field
    /// that is `None` or `false` stays as it is.
    Correct {
        /// The key that each credit of the person gets.
        npub: Option<String>,
        /// True when each recipient of the wallet gets `address`.
        payment: bool,
        /// True when each payee of a name in `credits.names` gets
        /// `address`.
        other_payees: bool,
        /// The default address and its type. It is `Some` when `payment` or
        /// `other_payees` is true.
        address: Option<CorrectAddress>,
        /// The picture that each credit gets.
        img: Option<String>,
        /// The information address that each credit gets.
        href: Option<String>,
        /// The role and the group that a credit with no role gets.
        role: Option<CorrectRole>,
        /// The credits of the person.
        credits: CorrectMatch,
    },
}

/// The address that [`RecipientOperation::Correct`] writes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorrectAddress {
    /// The `address`.
    pub address: String,
    /// The `customKey`.
    pub custom_key: Option<String>,
    /// The `customValue`.
    pub custom_value: Option<String>,
    /// The `type`.
    pub recipient_type: String,
}

/// The role and the group that [`RecipientOperation::Correct`] gives a
/// credit with no role.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorrectRole {
    /// The role.
    pub role: String,
    /// The group, or empty text.
    pub group: String,
}

/// The credits and the payees of a person for
/// [`RecipientOperation::Correct`] (ADR 0203 item 65). A credit also matches
/// by the normal name of the person or of a credit name, whatever its key.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorrectMatch {
    /// The credits that [`CreditMatch`] finds.
    pub credits: CreditMatch,
    /// The normal names of the person and of its credit names.
    pub names: Vec<String>,
}

impl CorrectMatch {
    /// True when `person` matches `credits`, or has a normal name in
    /// `names`.
    #[must_use]
    pub fn matches(&self, person: &Person) -> bool {
        self.credits.matches(person) || self.names.contains(&people::normal_name(&person.name))
    }
}

/// The credits of a person (ADR 0203 item 9). The change set keeps the
/// values, so that it does not change when the person changes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreditMatch {
    /// The keys of the credit names, from [`Identity::key`].
    pub identities: Vec<String>,
    /// The Nostr keys, trimmed and in lowercase.
    pub npubs: Vec<String>,
}

impl CreditMatch {
    /// True when the identity of `person` is in `identities`, or its
    /// `npub` is in `npubs`.
    #[must_use]
    pub fn matches(&self, person: &Person) -> bool {
        let npub = person.npub.as_deref().unwrap_or("");
        if Identity::of(&person.name, npub)
            .is_some_and(|identity| self.identities.contains(&identity.key()))
        {
            return true;
        }
        let npub = npub.trim().to_lowercase();
        !npub.is_empty() && self.npubs.contains(&npub)
    }
}

/// The payee that Add to all releases adds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewPayee {
    /// `name`.
    pub name: Option<String>,
    /// `type`.
    pub recipient_type: String,
    /// `address`.
    pub address: String,
    /// `customKey`.
    pub custom_key: Option<String>,
    /// `customValue`.
    pub custom_value: Option<String>,
    /// The split of the new recipient, from 1 to 99.
    pub percent: u64,
}

impl NewPayee {
    fn to_recipient(&self) -> Recipient {
        Recipient {
            name: self.name.clone(),
            recipient_type: Some(self.recipient_type.clone()),
            address: Some(self.address.clone()),
            split: Some(self.percent.to_string()),
            custom_key: non_empty(self.custom_key.as_ref()),
            custom_value: non_empty(self.custom_value.as_ref()),
            fee: None,
        }
    }
}

/// The credit that Add to all releases adds. An empty text gives no
/// attribute.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewCredit {
    /// The name.
    pub name: String,
    /// `role`.
    pub role: String,
    /// `group`. An empty text gives no attribute. The draft save gives a
    /// role of the list its group (ADR 0112 item 6).
    #[serde(default)]
    pub group: String,
    /// `img`.
    pub img: String,
    /// `href`.
    pub href: String,
    /// `npub`.
    pub npub: String,
}

/// The support link that Add to all releases adds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewSupportLink {
    /// The text of the link.
    pub label: String,
    /// `url`.
    pub url: String,
}

/// One item of Add to all releases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    /// The payee.
    Payee,
    /// The credit.
    Credit,
    /// The support link.
    SupportLink,
}

/// The result of one part of Add to all releases.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartOutcome {
    /// The part.
    pub part: Part,
    /// True when the part changed the feed.
    pub changed: bool,
    /// The cause, when the part did not change the feed.
    pub cause: Option<Cause>,
}

/// The reason why a feed does not change (ADR 0207 item 24).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "cause", content = "reason", rename_all = "snake_case")]
pub enum Cause {
    /// No value block has the recipient.
    NoRecipient,
    /// A value block has a recipient of the wallet, but no recipient of the
    /// wallet that is not an `lnaddress` recipient (Use the Lightning
    /// address).
    NoNodeRecipient,
    /// Each value block has the recipient before the change (Add).
    HasRecipient,
    /// A value block has the new address before the change.
    HasNewAddress,
    /// The feed has no value block (Add).
    NoValueBlock,
    /// Each other split of a block is a fee, or the block has no other
    /// recipient (Add and Remove).
    OnlyFees,
    /// A split that is not a fee is not a non-negative integer (Add and
    /// Remove).
    SplitNotNumber,
    /// The feed has no draft, and Studio could not make one. The text is
    /// the reason.
    CannotStart(String),
    /// The percentage of Add is not from 1 to 99.
    BadPercent,
    /// The feed has a change of an open change set that is not written.
    InOpenChangeSet,
    /// The feed has no credit of the person.
    NoCredit,
    /// The channel has a credit of the person (Add to all releases).
    HasCredit,
    /// The channel has a support link with the same URL (Add to all
    /// releases).
    HasSupportLink,
    /// The operation has no selected part.
    NothingSelected,
    /// The release has nothing to move from this file host (ADR 0148).
    NothingToMove,
    /// The draft of the feed already moves the feed file (ADR 0148).
    HasFeedMove,
}

/// The result of an operation for one feed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum Outcome {
    /// The model changed.
    Changed {
        /// True when the channel value block changed.
        channel: bool,
        /// The number of items with a changed value block.
        items: usize,
        /// The number of live items with a changed value block.
        live_items: usize,
        /// The result of each part. Only Add to all releases gives it.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        parts: Vec<PartOutcome>,
    },
    /// The model did not change.
    NotChanged {
        /// The cause.
        cause: Cause,
        /// The result of each part. Only Add to all releases gives it.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        parts: Vec<PartOutcome>,
    },
}

impl Outcome {
    /// True for [`Outcome::Changed`].
    #[must_use]
    pub fn is_changed(&self) -> bool {
        matches!(self, Self::Changed { .. })
    }

    fn not_changed(cause: Cause) -> Self {
        Self::NotChanged {
            cause,
            parts: Vec::new(),
        }
    }
}

/// Scale `splits` so that their total is `total`. Each split keeps its
/// relative share. The function rounds down, and gives the remainder to the
/// largest split. With two or more equal largest splits, the first one gets
/// the remainder (ADR 0207 items 20 and 21).
///
/// A fee split is not an input. When the total of `splits` is 0, the
/// function gives `splits` as they are, because no share exists.
#[must_use]
pub fn scale(splits: &[u64], total: u64) -> Vec<u64> {
    let sum: u128 = splits.iter().map(|&s| u128::from(s)).sum();
    if sum == 0 {
        return splits.to_vec();
    }
    let mut scaled: Vec<u64> = splits
        .iter()
        .map(|&s| {
            let share = u128::from(s) * u128::from(total) / sum;
            u64::try_from(share).unwrap_or(u64::MAX)
        })
        .collect();
    let given: u64 = scaled.iter().sum();
    let remainder = total.saturating_sub(given);
    // `max_by_key` gives the last of equal values, so search by hand.
    let mut largest = 0;
    for (index, &split) in splits.iter().enumerate() {
        if split > splits[largest] {
            largest = index;
        }
    }
    scaled[largest] += remainder;
    scaled
}

/// True when the recipient is a fee: its `fee` attribute is `true`, `1` or
/// `yes` (musicindex ADR 0215 R-FEED-6, ADR 0244 item 1).
#[must_use]
pub fn is_fee(recipient: &Recipient) -> bool {
    FeeReading::of(recipient.fee.as_deref()) == FeeReading::Fee
}

fn parse_split(recipient: &Recipient) -> Option<u64> {
    let text = recipient.split.as_deref()?.trim();
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

fn non_empty(text: Option<&String>) -> Option<String> {
    text.filter(|t| !t.is_empty()).cloned()
}

/// The result for one value block.
enum BlockResult {
    Changed,
    Skipped(Cause),
}

/// Set the splits of the non-fee recipients that `positions` names.
fn set_splits(block: &mut ValueBlock, positions: &[usize], splits: &[u64], old: &[u64]) {
    for ((&position, &split), &before) in positions.iter().zip(splits).zip(old) {
        if split != before {
            block.recipients[position].value.split = Some(split.to_string());
        }
    }
}

/// Write `method="lnaddress"` on a block that an operation changed, when
/// its method is none or `keysend` (ADR 0207 item 46).
fn set_lnaddress_method(block: &mut ValueBlock) {
    if block
        .method
        .as_deref()
        .is_none_or(|m| m.eq_ignore_ascii_case("keysend"))
    {
        block.method = Some("lnaddress".to_owned());
    }
}

fn is_lnaddress_type(recipient_type: Option<&str>) -> bool {
    recipient_type == Some("lnaddress")
}

fn apply_block(
    block: &mut ValueBlock,
    wallet: &Wallet,
    operation: &RecipientOperation,
) -> BlockResult {
    let has_wallet = |block: &ValueBlock| block.recipients.iter().any(|e| wallet.matches(&e.value));
    match operation {
        RecipientOperation::ChangeAddress {
            address,
            custom_key,
            custom_value,
            recipient_type,
        } => {
            if !has_wallet(block) {
                return BlockResult::Skipped(Cause::NoRecipient);
            }
            let new_key = RecipientKey {
                address: address.clone(),
                custom_key: custom_key.clone(),
                custom_value: custom_value.clone(),
            };
            if block
                .recipients
                .iter()
                .any(|e| new_key.matches(&e.value) && !wallet.matches(&e.value))
            {
                return BlockResult::Skipped(Cause::HasNewAddress);
            }
            for entry in &mut block.recipients {
                if wallet.matches(&entry.value) {
                    entry.value.address = Some(address.clone());
                    entry.value.custom_key = non_empty(custom_key.as_ref());
                    entry.value.custom_value = non_empty(custom_value.as_ref());
                    entry.value.recipient_type.clone_from(recipient_type);
                }
            }
            if is_lnaddress_type(recipient_type.as_deref()) {
                set_lnaddress_method(block);
            }
            BlockResult::Changed
        }
        RecipientOperation::Rename { name } | RecipientOperation::RenamePerson { name, .. } => {
            if !has_wallet(block) {
                return BlockResult::Skipped(Cause::NoRecipient);
            }
            for entry in &mut block.recipients {
                if wallet.matches(&entry.value) {
                    entry.value.name = Some(name.clone());
                }
            }
            BlockResult::Changed
        }
        RecipientOperation::Remove | RecipientOperation::RemovePerson { .. } => {
            if !has_wallet(block) {
                return BlockResult::Skipped(Cause::NoRecipient);
            }
            remove_from_block(block, wallet)
        }
        RecipientOperation::Add {
            name,
            recipient_type,
            address,
            custom_key,
            custom_value,
            percent,
        } => {
            let added = Recipient {
                name: name.clone(),
                recipient_type: recipient_type.clone(),
                address: Some(address.clone()),
                split: Some(percent.to_string()),
                custom_key: non_empty(custom_key.as_ref()),
                custom_value: non_empty(custom_value.as_ref()),
                fee: None,
            };
            add_payee(block, wallet, added, *percent)
        }
        RecipientOperation::UseLnaddress { address } => {
            use_lnaddress_in_block(block, wallet, address)
        }
        RecipientOperation::UseAddress {
            address,
            custom_key,
            custom_value,
            recipient_type,
        } => {
            let new_key = RecipientKey {
                address: address.clone(),
                custom_key: custom_key.clone(),
                custom_value: custom_value.clone(),
            };
            use_address_in_block(block, wallet, &new_key, recipient_type)
        }
        RecipientOperation::AddToReleases { payee, .. } => match payee {
            Some(payee) => add_payee(block, wallet, payee.to_recipient(), payee.percent),
            None => BlockResult::Skipped(Cause::NothingSelected),
        },
        // A credit feed has no payee, as Add to all releases with only a credit.
        RecipientOperation::CreditFeed { .. } => BlockResult::Skipped(Cause::NothingSelected),
        RecipientOperation::MoveReleases { .. }
        | RecipientOperation::MovePages { .. }
        | RecipientOperation::Catalog => BlockResult::Skipped(Cause::NothingToMove),
        RecipientOperation::Correct { .. } => correct_in_block(block, wallet, operation),
    }
}

/// The block part of [`RecipientOperation::Correct`].
fn correct_in_block(
    block: &mut ValueBlock,
    wallet: &Wallet,
    operation: &RecipientOperation,
) -> BlockResult {
    match operation {
        RecipientOperation::Correct {
            payment,
            other_payees,
            address: Some(address),
            credits,
            ..
        } => correct_block(
            block,
            wallet,
            address,
            *payment,
            other_payees.then_some(credits.names.as_slice()),
        ),
        _ => BlockResult::Skipped(Cause::NothingSelected),
    }
}

/// Give the default address to each recipient of the wallet (`payment`) and
/// to each recipient with a name of `payee_names` that the wallet does not
/// have. The name, the split and the fee stay. Recipients that then have the
/// key merge, as in Use this address.
fn correct_block(
    block: &mut ValueBlock,
    wallet: &Wallet,
    address: &CorrectAddress,
    payment: bool,
    payee_names: Option<&[String]>,
) -> BlockResult {
    let is_payee = |recipient: &Recipient| {
        !wallet.matches(recipient)
            && payee_names.is_some_and(|names| {
                recipient
                    .name
                    .as_deref()
                    .is_some_and(|n| names.contains(&people::normal_name(n)))
            })
    };
    let new_key = RecipientKey {
        address: address.address.clone(),
        custom_key: address.custom_key.clone(),
        custom_value: address.custom_value.clone(),
    };
    if !block
        .recipients
        .iter()
        .any(|e| (payment && wallet.matches(&e.value)) || is_payee(&e.value))
    {
        return BlockResult::Skipped(Cause::NoRecipient);
    }
    let mut changed = block.clone();
    for entry in &mut changed.recipients {
        if (payment && wallet.matches(&entry.value)) || is_payee(&entry.value) {
            entry.value.address = Some(new_key.address.clone());
            entry.value.custom_key = non_empty(new_key.custom_key.as_ref());
            entry.value.custom_value = non_empty(new_key.custom_value.as_ref());
            entry.value.recipient_type = Some(address.recipient_type.clone());
        }
    }
    merge_recipients(&mut changed, &new_key);
    if changed == *block {
        return BlockResult::Skipped(Cause::HasNewAddress);
    }
    if is_lnaddress_type(Some(&address.recipient_type)) {
        set_lnaddress_method(&mut changed);
    }
    *block = changed;
    BlockResult::Changed
}

/// Add the recipient to a block that has no recipient of the wallet, and
/// write the method of an `lnaddress` recipient.
fn add_payee(
    block: &mut ValueBlock,
    wallet: &Wallet,
    added: Recipient,
    percent: u64,
) -> BlockResult {
    if block.recipients.iter().any(|e| wallet.matches(&e.value)) {
        return BlockResult::Skipped(Cause::HasRecipient);
    }
    let is_lnaddress = is_lnaddress_type(added.recipient_type.as_deref());
    let result = add_to_block(block, added, percent);
    if matches!(result, BlockResult::Changed) && is_lnaddress {
        set_lnaddress_method(block);
    }
    result
}

/// Give each recipient of the wallet the new key and type. Then merge the
/// recipients that have the new key and the same fee state into the first
/// of them. The merge keeps the name of the first (ADR 0203 item 27).
fn use_address_in_block(
    block: &mut ValueBlock,
    wallet: &Wallet,
    new_key: &RecipientKey,
    recipient_type: &str,
) -> BlockResult {
    if !block.recipients.iter().any(|e| wallet.matches(&e.value)) {
        return BlockResult::Skipped(Cause::NoRecipient);
    }
    let mut changed = block.clone();
    for entry in &mut changed.recipients {
        if wallet.matches(&entry.value) {
            entry.value.address = Some(new_key.address.clone());
            entry.value.custom_key = non_empty(new_key.custom_key.as_ref());
            entry.value.custom_value = non_empty(new_key.custom_value.as_ref());
            entry.value.recipient_type = Some(recipient_type.to_owned());
        }
    }
    merge_recipients(&mut changed, new_key);
    if changed == *block {
        return BlockResult::Skipped(Cause::HasNewAddress);
    }
    if is_lnaddress_type(Some(recipient_type)) {
        set_lnaddress_method(&mut changed);
    }
    *block = changed;
    BlockResult::Changed
}

/// Merge the recipients with `key` and the same fee state. A group with a
/// split that is not a non-negative integer stays as it is.
fn merge_recipients(block: &mut ValueBlock, key: &RecipientKey) {
    for fee in [false, true] {
        let group: Vec<usize> = block
            .recipients
            .iter()
            .enumerate()
            .filter(|(_, e)| key.matches(&e.value) && is_fee(&e.value) == fee)
            .map(|(position, _)| position)
            .collect();
        if group.len() < 2 {
            continue;
        }
        let splits: Option<Vec<u64>> = group
            .iter()
            .map(|&position| parse_split(&block.recipients[position].value))
            .collect();
        let Some(splits) = splits else {
            continue;
        };
        let sum = splits.iter().fold(0_u64, |a, &s| a.saturating_add(s));
        block.recipients[group[0]].value.split = Some(sum.to_string());
        let mut index = 0;
        block.recipients.retain(|_| {
            let keep = !group[1..].contains(&index);
            index += 1;
            keep
        });
    }
}

/// True when the operation changes the value blocks.
fn wants_blocks(operation: &RecipientOperation) -> bool {
    match operation {
        RecipientOperation::RenamePerson { payment, .. } => *payment,
        RecipientOperation::RemovePerson { payee, .. } => *payee,
        RecipientOperation::Correct {
            payment,
            other_payees,
            ..
        } => *payment || *other_payees,
        _ => true,
    }
}

/// Change the credits of one place for Rename and Remove of a person. Gives
/// true when a credit changed.
fn apply_credits(persons: &mut Vec<Entry<Person>>, operation: &RecipientOperation) -> bool {
    match operation {
        RecipientOperation::RenamePerson {
            name,
            credit: true,
            credits,
            ..
        } => {
            let mut changed = false;
            for entry in persons.iter_mut().filter(|e| credits.matches(&e.value)) {
                entry.value.name.clone_from(name);
                changed = true;
            }
            changed
        }
        RecipientOperation::RemovePerson {
            credit: true,
            credits,
            ..
        } => {
            let before = persons.len();
            persons.retain(|e| !credits.matches(&e.value));
            persons.len() != before
        }
        RecipientOperation::Correct {
            npub,
            img,
            href,
            role,
            credits,
            ..
        } => {
            let mut changed = false;
            for entry in persons.iter_mut().filter(|e| credits.matches(&e.value)) {
                changed |= correct_credit(
                    &mut entry.value,
                    npub.as_deref(),
                    img.as_deref(),
                    href.as_deref(),
                    role.as_ref(),
                );
            }
            changed
        }
        _ => false,
    }
}

/// Set `new` in `field` when it differs. Gives true on a change.
fn set_text(field: &mut Option<String>, new: &str) -> bool {
    if field.as_deref().map(str::trim) == Some(new.trim()) {
        return false;
    }
    *field = Some(new.to_owned());
    true
}

/// Correct one credit. A credit that has a role keeps it (ADR 0203
/// item 17). Gives true when the credit changed.
fn correct_credit(
    credit: &mut Person,
    npub: Option<&str>,
    img: Option<&str>,
    href: Option<&str>,
    role: Option<&CorrectRole>,
) -> bool {
    let mut changed = false;
    if let Some(npub) = npub
        && credit
            .npub
            .as_deref()
            .is_none_or(|n| !n.trim().eq_ignore_ascii_case(npub))
    {
        credit.npub = Some(npub.to_owned());
        changed = true;
    }
    if let Some(img) = img {
        changed |= set_text(&mut credit.img, img);
    }
    if let Some(href) = href {
        changed |= set_text(&mut credit.href, href);
    }
    if let Some(role) = role
        && credit.role.as_deref().is_none_or(|r| r.trim().is_empty())
    {
        credit.role = Some(role.role.clone());
        if !role.group.is_empty() {
            credit.group = Some(role.group.clone());
        }
        changed = true;
    }
    changed
}

/// Add the parts of Add to all releases to the channel. Each selected part
/// gives one outcome.
fn add_to_releases(feed: &mut Feed, wallet: &Wallet, operation: &RecipientOperation) -> Outcome {
    let RecipientOperation::AddToReleases {
        payee,
        credit,
        support_link,
        credits,
    } = operation
    else {
        return Outcome::not_changed(Cause::NothingSelected);
    };
    let mut parts = Vec::new();
    let mut part = |part: Part, result: Result<(), Cause>| {
        parts.push(PartOutcome {
            part,
            changed: result.is_ok(),
            cause: result.err(),
        });
    };
    if let Some(payee) = payee {
        let result = if (1..=99).contains(&payee.percent) {
            let mut causes = Vec::new();
            let mut changed = false;
            for entry in &mut feed.values {
                match add_payee(
                    &mut entry.value,
                    wallet,
                    payee.to_recipient(),
                    payee.percent,
                ) {
                    BlockResult::Changed => changed = true,
                    BlockResult::Skipped(cause) => causes.push(cause),
                }
            }
            if changed {
                Ok(())
            } else {
                Err(pick_cause(&causes, operation))
            }
        } else {
            Err(Cause::BadPercent)
        };
        part(Part::Payee, result);
    }
    if let Some(credit) = credit {
        let result = if feed.persons.iter().any(|e| credits.matches(&e.value)) {
            Err(Cause::HasCredit)
        } else {
            let text = |value: &str| (!value.is_empty()).then(|| value.to_owned());
            feed.persons.push(Entry::new(Person {
                name: credit.name.clone(),
                role: text(&credit.role),
                group: text(&credit.group),
                img: text(&credit.img),
                href: text(&credit.href),
                npub: text(&credit.npub),
            }));
            Ok(())
        };
        part(Part::Credit, result);
    }
    if let Some(link) = support_link {
        let url = link.url.trim();
        let result = if feed
            .fundings
            .iter()
            .any(|e| e.value.url.as_deref().is_some_and(|u| u.trim() == url))
        {
            Err(Cause::HasSupportLink)
        } else {
            feed.fundings.push(Entry::new(Funding {
                label: link.label.clone(),
                url: Some(link.url.clone()),
            }));
            Ok(())
        };
        part(Part::SupportLink, result);
    }
    if parts.iter().any(|p| p.changed) {
        return Outcome::Changed {
            channel: true,
            items: 0,
            live_items: 0,
            parts,
        };
    }
    let cause = parts
        .first()
        .and_then(|p| p.cause.clone())
        .unwrap_or(Cause::NothingSelected);
    Outcome::NotChanged { cause, parts }
}

/// True when the list has a recipient of the wallet that is not an
/// `lnaddress` recipient (ADR 0243 item 16).
#[must_use]
pub fn has_node_recipient<'a>(
    recipients: impl IntoIterator<Item = &'a Recipient>,
    wallet: &Wallet,
) -> bool {
    recipients.into_iter().any(|recipient| {
        wallet.matches(recipient) && !is_lnaddress_type(recipient.recipient_type.as_deref())
    })
}

/// Replace each recipient of the wallet that is not an `lnaddress`
/// recipient (ADR 0207 item 44).
fn use_lnaddress_in_block(block: &mut ValueBlock, wallet: &Wallet, address: &str) -> BlockResult {
    let to_change = |e: &Entry<Recipient>| {
        wallet.matches(&e.value) && !is_lnaddress_type(e.value.recipient_type.as_deref())
    };
    if !has_node_recipient(block.recipients.iter().map(|entry| &entry.value), wallet) {
        let has_wallet = block.recipients.iter().any(|e| wallet.matches(&e.value));
        return BlockResult::Skipped(if has_wallet {
            Cause::NoNodeRecipient
        } else {
            Cause::NoRecipient
        });
    }
    for entry in &mut block.recipients {
        if to_change(entry) {
            entry.value.recipient_type = Some("lnaddress".to_owned());
            entry.value.address = Some(address.to_owned());
            entry.value.custom_key = None;
            entry.value.custom_value = None;
        }
    }
    set_lnaddress_method(block);
    BlockResult::Changed
}

/// Remove the recipient. The other non-fee splits scale to the non-fee
/// total before the change (ADR 0207 item 21).
fn remove_from_block(block: &mut ValueBlock, wallet: &Wallet) -> BlockResult {
    let mut total = 0_u64;
    let mut positions = Vec::new();
    let mut splits = Vec::new();
    let mut removes_share = false;
    for (position, entry) in block.recipients.iter().enumerate() {
        if is_fee(&entry.value) {
            continue;
        }
        let Some(split) = parse_split(&entry.value) else {
            return BlockResult::Skipped(Cause::SplitNotNumber);
        };
        total = total.saturating_add(split);
        if wallet.matches(&entry.value) {
            removes_share = true;
        } else {
            positions.push(position);
            splits.push(split);
        }
    }
    if removes_share && splits.iter().sum::<u64>() == 0 {
        return BlockResult::Skipped(Cause::OnlyFees);
    }
    let scaled = scale(&splits, total);
    set_splits(block, &positions, &scaled, &splits);
    block.recipients.retain(|e| !wallet.matches(&e.value));
    BlockResult::Changed
}

/// Add the recipient with `percent`. The other non-fee splits scale to
/// `100 - percent` (ADR 0207 item 20).
fn add_to_block(block: &mut ValueBlock, added: Recipient, percent: u64) -> BlockResult {
    let mut positions = Vec::new();
    let mut splits = Vec::new();
    for (position, entry) in block.recipients.iter().enumerate() {
        if is_fee(&entry.value) {
            continue;
        }
        let Some(split) = parse_split(&entry.value) else {
            return BlockResult::Skipped(Cause::SplitNotNumber);
        };
        positions.push(position);
        splits.push(split);
    }
    if splits.iter().sum::<u64>() == 0 {
        return BlockResult::Skipped(Cause::OnlyFees);
    }
    let scaled = scale(&splits, 100 - percent);
    set_splits(block, &positions, &scaled, &splits);
    block.recipients.push(Entry::new(added));
    BlockResult::Changed
}

/// The cause to report when no block changes. A cause that tells the user
/// to fix a split comes before a plain "has it".
fn pick_cause(causes: &[Cause], operation: &RecipientOperation) -> Cause {
    if causes.is_empty() {
        return match operation {
            RecipientOperation::Add { .. }
            | RecipientOperation::AddToReleases { .. }
            | RecipientOperation::CreditFeed { .. } => Cause::NoValueBlock,
            _ => Cause::NoRecipient,
        };
    }
    for wanted in [
        Cause::SplitNotNumber,
        Cause::OnlyFees,
        Cause::HasRecipient,
        Cause::HasNewAddress,
        Cause::NoNodeRecipient,
    ] {
        if causes.contains(&wanted) {
            return wanted;
        }
    }
    Cause::NoRecipient
}

/// Apply `operation` to each value block of the channel, of each item and
/// of each live item. The function does not change a value time split, and
/// it does not change an attribute that the operation does not name
/// (ADR 0207 items 12 to 17).
///
/// When no block changes, the feed does not change.
pub fn apply(feed: &mut Feed, wallet: &Wallet, operation: &RecipientOperation) -> Outcome {
    // A move changes no recipient. See `make_move_change_set`.
    if matches!(
        operation,
        RecipientOperation::MoveReleases { .. }
            | RecipientOperation::MovePages { .. }
            | RecipientOperation::Catalog
    ) {
        return Outcome::not_changed(Cause::NothingToMove);
    }
    if let RecipientOperation::Add { percent, .. } = operation
        && !(1..=99).contains(percent)
    {
        return Outcome::not_changed(Cause::BadPercent);
    }
    if matches!(operation, RecipientOperation::AddToReleases { .. }) {
        return add_to_releases(feed, wallet, operation);
    }
    if let RecipientOperation::CreditFeed { credit, credits } = operation {
        let as_add = RecipientOperation::AddToReleases {
            payee: None,
            credit: Some(credit.clone()),
            support_link: None,
            credits: credits.clone(),
        };
        return add_to_releases(feed, wallet, &as_add);
    }
    let mut causes = Vec::new();
    let mut run = |blocks: &mut [Entry<ValueBlock>], persons: &mut Vec<Entry<Person>>| -> bool {
        let mut changed = false;
        if wants_blocks(operation) {
            for entry in blocks {
                // Add reports the blocks that have the key. The other
                // operations report only the blocks that can name a
                // cause.
                match apply_block(&mut entry.value, wallet, operation) {
                    BlockResult::Changed => changed = true,
                    BlockResult::Skipped(cause) => causes.push(cause),
                }
            }
        }
        apply_credits(persons, operation) || changed
    };
    let channel = run(&mut feed.values, &mut feed.persons);
    let items = feed
        .items
        .iter_mut()
        .map(|item| run(&mut item.value.values, &mut item.value.persons))
        .filter(|&changed| changed)
        .count();
    let live_items = feed
        .live_items
        .iter_mut()
        .map(|live| {
            let item = &mut live.value.item;
            run(&mut item.values, &mut item.persons)
        })
        .filter(|&changed| changed)
        .count();
    if channel || items > 0 || live_items > 0 {
        return Outcome::Changed {
            channel,
            items,
            live_items,
            parts: Vec::new(),
        };
    }
    // Blocks without the key give `NoRecipient` for the three operations
    // that need the key. They are not a cause by themselves when another
    // block names a better one.
    Outcome::not_changed(match operation {
        RecipientOperation::RenamePerson {
            payment: false,
            credit: true,
            ..
        }
        | RecipientOperation::RemovePerson { payee: false, .. }
        | RecipientOperation::Correct {
            payment: false,
            other_payees: false,
            ..
        } => Cause::NoCredit,
        _ => pick_cause(&causes, operation),
    })
}

/// One feed of a change set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeSetFeed {
    /// The feed.
    pub feed_id: FeedId,
    /// The outcome for the feed.
    pub outcome: Outcome,
    /// True when the feed had a draft before the change set.
    pub had_draft: bool,
    /// The Unix time of the write of the feed after the change.
    pub written_at: Option<i64>,
}

/// A change set (ADR 0207 item 24).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeSet {
    /// The ID.
    pub id: i64,
    /// The recipient that the operation names.
    pub recipient: RecipientKey,
    /// The operation.
    pub operation: RecipientOperation,
    /// The Unix time when the user made the change set.
    pub made_at: i64,
    /// The feeds, with their outcomes.
    pub feeds: Vec<ChangeSetFeed>,
    /// The person of a person operation (ADR 0203 item 26).
    pub person: Option<PersonId>,
    /// The number of Catalog changes that Undo can put back.
    pub catalog_steps: u32,
}

impl ChangeSet {
    /// True while a changed feed has no write (ADR 0207 item 26).
    #[must_use]
    pub fn is_open(&self) -> bool {
        (self.catalog_steps > 0 && self.feeds.is_empty())
            || self
                .feeds
                .iter()
                .any(|f| f.outcome.is_changed() && f.written_at.is_none())
    }
}

fn invalid(message: impl Into<String>) -> PipelineError {
    PipelineError::new(PipelineErrorKind::InvalidOperation, message)
}

fn to_json<T: Serialize>(value: &T) -> Result<String, PipelineError> {
    serde_json::to_string(value).map_err(|e| invalid(format!("cannot store the change set: {e}")))
}

fn from_json<T: for<'de> Deserialize<'de>>(text: &str) -> Result<T, PipelineError> {
    serde_json::from_str(text).map_err(|e| invalid(format!("cannot read the change set: {e}")))
}

/// Remove a draft that a change set made, with its host operations.
fn remove_new_draft(collection: &Collection, id: FeedId) -> Result<(), PipelineError> {
    pipeline::discard_draft(collection, id)?;
    collection.delete_draft(id)?;
    Ok(())
}

/// Apply `operation` to the draft of each feed of `feeds`, and keep the
/// draft of each feed from before the change (ADR 0207 items 24 to 26).
///
/// `start` makes a draft for a feed that has none, so that the core needs
/// no connector. A feed that `apply` does not change keeps its draft as it
/// was; a draft that `start` made for it goes out again. A failure of
/// `start` is the outcome [`Cause::CannotStart`] for that feed.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection fails or a draft is not a
/// feed. A change set that was part-made then stays; the caller can discard
/// it.
pub fn make_change_set(
    collection: &Collection,
    start: &mut dyn FnMut(FeedId) -> Result<(), String>,
    wallet: &Wallet,
    operation: &RecipientOperation,
    feeds: &[FeedId],
) -> Result<ChangeSet, PipelineError> {
    build_change_set(collection, start, wallet, operation, None, feeds)
}

/// Make the change set of a move of releases (ADR 0148 items 16 to 19). A
/// move has no recipient, and `change` puts the move in the draft of one
/// feed. The argument of `change` is the feed. A feed that does not change
/// loses a draft that `start` made for it.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection fails or a draft is not a
/// feed.
pub fn make_move_change_set(
    collection: &Collection,
    start: &mut dyn FnMut(FeedId) -> Result<(), String>,
    change: &mut dyn FnMut(FeedId) -> Result<Outcome, PipelineError>,
    operation: &RecipientOperation,
    feeds: &[FeedId],
) -> Result<ChangeSet, PipelineError> {
    let no_recipient = RecipientKey {
        address: String::new(),
        custom_key: None,
        custom_value: None,
    };
    record_change_set(
        collection,
        &no_recipient,
        operation,
        None,
        feeds,
        &mut |feed_id, had_draft| {
            if had_draft && collection.draft_feed_move(feed_id)?.is_some() {
                return Ok(Outcome::not_changed(Cause::HasFeedMove));
            }
            if !had_draft && let Err(reason) = start(feed_id) {
                remove_new_draft(collection, feed_id)?;
                return Ok(Outcome::not_changed(Cause::CannotStart(reason)));
            }
            let outcome = change(feed_id)?;
            if !outcome.is_changed() && !had_draft {
                remove_new_draft(collection, feed_id)?;
            }
            Ok(outcome)
        },
    )
}

/// Record a completed page move with its earlier drafts and kept links.
///
/// `Catalog` adds one step to the open Catalog change set (ADR 0254 items 34 and 37).
/// The first draft and kept link snapshots stay until Discard.
/// The caller keeps the change and this record in one Catalog transaction.
///
/// A feed whose draft did not change is not in the change set, and a draft
/// that the move started with no change goes out (ADR 0243 item 1).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection cannot store the change set.
pub fn record_page_move_change_set(
    collection: &Collection,
    operation: &RecipientOperation,
    before: &[(FeedId, Option<crate::collection::DraftRow>)],
    kept_before: &[(FeedId, FeedId)],
    kept_after: &[(FeedId, FeedId)],
) -> Result<ChangeSet, PipelineError> {
    if collection.db().is_autocommit() {
        collection.catalog_transaction(|| {
            record_page_move_inner(collection, operation, before, kept_before, kept_after)
        })
    } else {
        record_page_move_inner(collection, operation, before, kept_before, kept_after)
    }
}

fn record_page_move_inner(
    collection: &Collection,
    operation: &RecipientOperation,
    before: &[(FeedId, Option<crate::collection::DraftRow>)],
    kept_before: &[(FeedId, FeedId)],
    kept_after: &[(FeedId, FeedId)],
) -> Result<ChangeSet, PipelineError> {
    let no_recipient = RecipientKey {
        address: String::new(),
        custom_key: None,
        custom_value: None,
    };
    let catalog = matches!(operation, RecipientOperation::Catalog);
    let mut changed = Vec::new();
    for (feed, draft) in before {
        let after = collection.draft(*feed)?;
        let unchanged = match (draft, &after) {
            (Some(earlier), Some(now)) => earlier.draft_xml == now.draft_xml,
            (None, Some(now)) => now.draft_xml == now.base_xml,
            (None, None) => true,
            (Some(_), None) => false,
        };
        if !unchanged {
            changed.push(*feed);
        }
    }
    let after_set: HashSet<_> = kept_after.iter().copied().collect();
    let before_set: HashSet<_> = kept_before.iter().copied().collect();
    let kept_changes: Vec<_> = before_set
        .symmetric_difference(&after_set)
        .copied()
        .collect();
    if catalog {
        let mut affected = changed.clone();
        for &(upper, lower) in &kept_changes {
            affected.extend([upper, lower]);
        }
        check_catalog_change_feeds(collection, &affected)?;
    }
    collection.delete_closed_change_sets()?;
    let open_catalog = if catalog {
        change_sets(collection)?
            .into_iter()
            .find(|set| matches!(set.operation, RecipientOperation::Catalog))
    } else {
        None
    };
    let id = match open_catalog {
        Some(set) => set.id,
        None => collection.add_change_set(
            &to_json(operation)?,
            &to_json(&no_recipient)?,
            now(),
            None,
        )?,
    };
    let step = if catalog && (!changed.is_empty() || !kept_changes.is_empty()) {
        Some(collection.add_catalog_step(id)?)
    } else {
        None
    };
    for (upper, lower) in kept_changes {
        let was_present = before_set.contains(&(upper, lower));
        collection.add_change_set_kept_level(id, upper, lower, was_present)?;
        if let Some(step) = step {
            collection.add_catalog_step_kept_level(id, step, upper, lower, was_present)?;
        }
    }
    let existing = collection.change_set_feed_rows(id)?;
    for (feed_id, draft) in before {
        if !changed.contains(feed_id) {
            if draft.is_none() && collection.draft(*feed_id)?.is_some() {
                remove_new_draft(collection, *feed_id)?;
            }
            continue;
        }
        if let Some(step) = step {
            collection.add_catalog_step_feed(id, step, *feed_id, draft.as_ref())?;
        }
        if existing.iter().any(|row| row.feed_id == *feed_id) {
            continue;
        }
        collection.add_change_set_feed(
            id,
            &ChangeSetFeedRow {
                feed_id: *feed_id,
                outcome: to_json(&Outcome::Changed {
                    channel: true,
                    items: 0,
                    live_items: 0,
                    parts: Vec::new(),
                })?,
                before: draft.clone(),
                had_draft: draft.is_some(),
                before_files_connector_id: None,
                before_files_connector_kept: None,
                written_at: None,
            },
        )?;
    }
    change_set(collection, id)
}

/// Refuse feeds in a different open change set (ADR 0254 item 34a).
///
/// # Errors
///
/// Gives a [`PipelineError`] that names each feed in a different open change set.
pub fn check_catalog_change_feeds(
    collection: &Collection,
    feeds: &[FeedId],
) -> Result<(), PipelineError> {
    let mut conflicts = Vec::new();
    let mut blocked_feeds = Vec::new();
    for set in change_sets(collection)? {
        if matches!(set.operation, RecipientOperation::Catalog) {
            continue;
        }
        for feed in set.feeds.iter().filter(|feed| {
            feeds.contains(&feed.feed_id) && feed.outcome.is_changed() && feed.written_at.is_none()
        }) {
            let row = collection.feed(feed.feed_id)?;
            let name = row
                .title
                .clone()
                .unwrap_or_else(|| format!("Feed {}", row.id.0));
            blocked_feeds.push(crate::pipeline::BlockedChangeSetFeed {
                id: row.id.0,
                title: row.title,
                change_set_id: set.id,
            });
            conflicts.push(format!(
                "{name} has changes to write. Write or discard them first. (change set {})",
                set.id
            ));
        }
    }
    if !conflicts.is_empty() {
        return Err(PipelineError::in_change_set(
            conflicts.join("\n"),
            blocked_feeds,
        ));
    }
    Ok(())
}

/// Put back the last Catalog change (ADR 0254 item 37).
///
/// Gives the remaining change set, or `None` after its last step.
///
/// # Errors
///
/// Gives a [`PipelineError`] when SQLite fails or the change set has no Catalog step.
/// A written feed cannot use Undo (ADR 0227 item 8).
pub fn undo_catalog_step(collection: &Collection) -> Result<Option<ChangeSet>, PipelineError> {
    collection.catalog_transaction(|| {
        let set = change_sets(collection)?
            .into_iter()
            .find(|set| matches!(set.operation, RecipientOperation::Catalog))
            .ok_or_else(|| invalid("the Catalog has no change to undo"))?;
        if set.feeds.iter().any(|feed| feed.written_at.is_some()) {
            return Err(invalid("a written feed cannot use Undo"));
        }
        let step = i64::from(set.catalog_steps);
        if step == 0 {
            return Err(invalid("the Catalog has no change to undo"));
        }
        for (feed, before) in collection.catalog_step_feeds(set.id, step)? {
            match before {
                Some(draft) => collection.save_draft(feed, &draft)?,
                None => remove_new_draft(collection, feed)?,
            }
        }
        restore_kept_levels(
            collection,
            &collection.catalog_step_kept_levels(set.id, step)?,
        )?;
        collection.delete_catalog_step(set.id, step)?;
        if step == 1 {
            discard_change_set(collection, set.id)?;
            Ok(None)
        } else {
            Ok(Some(change_set(collection, set.id)?))
        }
    })
}

fn restore_kept_levels(
    collection: &Collection,
    levels: &[(FeedId, FeedId, bool)],
) -> Result<(), PipelineError> {
    for &(upper, lower, was_present) in levels {
        if was_present {
            collection.add_kept_level(upper, lower)?;
        } else {
            collection.remove_kept_level(upper, lower)?;
        }
    }
    Ok(())
}

/// The outcome of a move of one release: `feed_moves` in the place of the
/// channel and `files` in the place of the items.
#[must_use]
pub fn moved(feed_moves: bool, files: usize) -> Outcome {
    if feed_moves || files > 0 {
        Outcome::Changed {
            channel: feed_moves,
            items: files,
            live_items: 0,
            parts: Vec::new(),
        }
    } else {
        Outcome::not_changed(Cause::NothingToMove)
    }
}

/// The outcome of a release that Studio cannot change.
#[must_use]
pub fn cannot_move(reason: String) -> Outcome {
    Outcome::not_changed(Cause::CannotStart(reason))
}

/// Make the change set of a person operation (ADR 0203 item 26). The core
/// makes the snapshot of the operation with [`person_operation`], keeps the
/// person in the change set, and then works as [`make_change_set`].
///
/// A Rename that changes a feed also sets the name of the person. Discard
/// does not put the name back (ADR 0203 item 29).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the request is not valid, the person does
/// not exist, the collection fails or a draft is not a feed.
pub fn make_person_change_set(
    collection: &Collection,
    start: &mut dyn FnMut(FeedId) -> Result<(), String>,
    id: PersonId,
    operation: &PersonOperation,
    feeds: &[FeedId],
) -> Result<ChangeSet, PipelineError> {
    people::clear_merge_undo(collection.db(), id)?;
    if matches!(operation, PersonOperation::CreditFeed { .. }) {
        check_credit_feed(collection, feeds)?;
        link_credit_name(collection, id)?;
    }
    let lookups = lookup_map(collection)?;
    let (wallet, snapshot) = person_operation(collection, id, operation, &lookups)?;
    build_change_set(collection, start, &wallet, &snapshot, Some(id), feeds)
}

/// Apply the operation `Correct` of a person to the drafts of `feeds`
/// directly (ADR 0245 item 12). The function makes no change set. A feed with
/// no draft gets one from `start`, as a repair does. A feed of an open change
/// set also changes, and **Discard** of that change set puts back the draft
/// from before that change set. The function uses [`person_operation`] and
/// [`change_feed`], as [`make_person_change_set`] does. It gives the outcome
/// of each feed, in the order of `feeds`.
///
/// # Errors
///
/// Gives a [`PipelineError`] when `operation` is not `Correct`, when the
/// request is not valid, when the person does not exist, when the collection
/// fails or when a draft is not a feed.
pub fn correct_drafts(
    collection: &Collection,
    start: &mut dyn FnMut(FeedId) -> Result<(), String>,
    id: PersonId,
    operation: &PersonOperation,
    feeds: &[FeedId],
) -> Result<Vec<(FeedId, Outcome)>, PipelineError> {
    if !matches!(operation, PersonOperation::Correct { .. }) {
        return Err(invalid(
            "ADR 0245 item 12: correct_drafts needs the operation Correct",
        ));
    }
    let lookups = lookup_map(collection)?;
    let (wallet, snapshot) = person_operation(collection, id, operation, &lookups)?;
    check_operation(&snapshot)?;
    let mut seen = HashSet::new();
    let mut outcomes = Vec::new();
    for &feed in feeds.iter().filter(|&&feed| seen.insert(feed)) {
        let had_draft = collection.draft(feed)?.is_some();
        let outcome = change_feed(collection, start, &wallet, &snapshot, feed, had_draft)?;
        outcomes.push((feed, outcome));
    }
    Ok(outcomes)
}

/// Link the credit name of a person, with the values of its credit (ADR
/// 0118 item 11). A remove after the write then finds the credit. A credit
/// name of a different person gives a conflict, and no change is made.
fn link_credit_name(collection: &Collection, id: PersonId) -> Result<(), PipelineError> {
    let person = people::person(collection, id)?;
    people::add_credit_name(collection, id, &person.name, "")?;
    Ok(())
}

/// Refuse a channel credit for other than one publisher feed (ADR 0118
/// item 5). The check runs before any draft is made.
fn check_credit_feed(collection: &Collection, feeds: &[FeedId]) -> Result<(), PipelineError> {
    let [feed] = feeds else {
        return Err(invalid("a channel credit needs one publisher feed"));
    };
    if collection.feed(*feed)?.medium.as_deref() != Some("publisher") {
        return Err(invalid("a channel credit needs a publisher feed"));
    }
    Ok(())
}

/// The stored keysend lookups, by lowercase address.
fn lookup_map(collection: &Collection) -> Result<HashMap<String, Lookup>, PipelineError> {
    Ok(collection
        .keysend_lookups()?
        .into_iter()
        .map(|lookup| (lookup.address.clone(), lookup))
        .collect())
}

/// The request of a user for a person operation (ADR 0203 item 26).
/// [`person_operation`] makes the [`RecipientOperation`] from it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PersonOperation {
    /// Use one address of a wallet of the person.
    UseAddress {
        /// The address. It must be a member of a wallet of the person.
        key: RecipientKey,
    },
    /// Rename the payments, the credits or both.
    Rename {
        /// The new name.
        name: String,
        /// True to rename the recipients of the person.
        payment: bool,
        /// True to rename the credits of the person.
        credit: bool,
    },
    /// Add the payee, the credit or the support link to each release.
    AddToReleases {
        /// The percentage of the payee, or `None` for no payee.
        payee_percent: Option<u64>,
        /// True to add the credit.
        credit: bool,
        /// The ID of a support link of the person, or `None` for none.
        support_link: Option<i64>,
    },
    /// Remove the payments, the credits or both.
    Remove {
        /// True to remove the recipients of the person.
        payee: bool,
        /// True to remove the credits of the person.
        credit: bool,
    },
    /// Add the credit of the person to the channel of one publisher feed
    /// (ADR 0118 item 5). The request gives the role and the group.
    CreditFeed {
        /// The role of the credit. A role of the role list gets its group
        /// from the list.
        role: String,
        /// The group of the credit. It is used only when the role has it as
        /// one of its groups.
        group: String,
    },
    /// Correct the feeds of a person (ADR 0203 item 72).
    Correct {
        /// A key of the person. Each credit of the person gets it.
        #[serde(default)]
        key: Option<String>,
        /// True when each recipient of the person uses the default address.
        #[serde(default)]
        payment: bool,
        /// True when each credit of the person gets the picture and the
        /// information address of the person.
        #[serde(default)]
        details: bool,
        /// True when each credit with no role gets the usual role.
        #[serde(default)]
        role: bool,
        /// True when each payee of the name uses the default address.
        #[serde(default)]
        other_payees: bool,
    },
}

/// The type of a wallet address of a person: the type of the wallet row
/// with that key, else `lnaddress` for an address with `@`, else `node`.
fn wallet_type(person: &people::Person, key: &RecipientKey) -> String {
    person
        .wallets
        .iter()
        .find(|w| w.key.parts() == key.parts() && !w.recipient_type.trim().is_empty())
        .map_or_else(
            || {
                if key.address.contains('@') {
                    "lnaddress".to_owned()
                } else {
                    "node".to_owned()
                }
            },
            |w| w.recipient_type.clone(),
        )
}

/// The role and the group of the credit that a person gives (ADR 0112
/// items 5 and 7). A usual role that is not of the list stays as it is, with
/// the usual group. A usual role of the list gets the usual group when it is
/// a group of the role, else its first group. Both become the wire form.
fn usual_role_and_group(person: &people::Person) -> (String, String) {
    role_and_group(&person.usual_role, &person.usual_group)
}

/// The role and the group of a credit, from a role and a group of a request
/// or of a person. A role of the list gets the group when it is a group of
/// the role, else its first group (ADR 0112 items 4 and 7).
fn role_and_group(role: &str, group: &str) -> (String, String) {
    let groups = roles::groups_of(role);
    let Some(first) = groups.first() else {
        return (role.to_owned(), group.to_owned());
    };
    let chosen = groups
        .iter()
        .find(|g| roles::is_group(group, g))
        .unwrap_or(first);
    (roles::wire(role), roles::wire(chosen))
}

/// The credit of a person, with the role and the group that it gets.
fn credit_of(person: &people::Person, role: String, group: String) -> NewCredit {
    NewCredit {
        name: person.name.clone(),
        role,
        group,
        img: person.img.clone(),
        href: person.href.clone(),
        npub: person
            .keys
            .first()
            .map(|k| k.npub.clone())
            .unwrap_or_default(),
    }
}

/// The [`RecipientOperation::AddToReleases`] of a person: the payee, the
/// credit and the support link that the request selects.
fn add_snapshot(
    person: &people::Person,
    default: Option<RecipientKey>,
    payee_percent: Option<u64>,
    credit: bool,
    support_link: Option<i64>,
    credits: CreditMatch,
) -> Result<RecipientOperation, PipelineError> {
    let payee = match payee_percent {
        Some(percent) => {
            let key = default.ok_or_else(|| invalid("the person has no address for a payee"))?;
            Some(NewPayee {
                name: Some(person.name.clone()),
                recipient_type: wallet_type(person, &key),
                address: key.address.clone(),
                custom_key: non_empty(key.custom_key.as_ref()),
                custom_value: non_empty(key.custom_value.as_ref()),
                percent,
            })
        }
        None => None,
    };
    let (role, group) = usual_role_and_group(person);
    let new_credit = credit.then(|| credit_of(person, role, group));
    let link = match support_link {
        Some(link_id) => {
            let link = person
                .support_links
                .iter()
                .find(|l| l.id == link_id)
                .ok_or_else(|| invalid("the support link is not a link of the person"))?;
            Some(NewSupportLink {
                label: link.label.clone(),
                url: link.url.clone(),
            })
        }
        None => None,
    };
    Ok(RecipientOperation::AddToReleases {
        payee,
        credit: new_credit,
        support_link: link,
        credits,
    })
}

/// The [`RecipientOperation::Correct`] of a person. `selected` is the
/// request: `payment`, `details`, `role` and `other_payees`.
fn correct_snapshot(
    person: &people::Person,
    default: Option<&RecipientKey>,
    key: Option<&str>,
    selected: (bool, bool, bool, bool),
    credits: CreditMatch,
) -> Result<RecipientOperation, PipelineError> {
    let (payment, details, role, other_payees) = selected;
    let npub = match key.map(|k| k.trim().to_lowercase()) {
        Some(npub) if !npub.is_empty() => {
            if !person.keys.iter().any(|k| k.npub == npub) {
                return Err(invalid("the key is not a key of the person"));
            }
            Some(npub)
        }
        _ => None,
    };
    let address = if payment || other_payees {
        let key = default.ok_or_else(|| invalid("the person has no default address"))?;
        Some(CorrectAddress {
            address: key.address.clone(),
            custom_key: non_empty(key.custom_key.as_ref()),
            custom_value: non_empty(key.custom_value.as_ref()),
            recipient_type: wallet_type(person, key),
        })
    } else {
        None
    };
    let value = |text: &str| {
        let text = text.trim();
        (details && !text.is_empty()).then(|| text.to_owned())
    };
    let (usual_role, group) = usual_role_and_group(person);
    let mut names: Vec<String> = std::iter::once(person.name.as_str())
        .chain(person.credit_names.iter().map(|c| c.name.as_str()))
        .map(people::normal_name)
        .filter(|n| !n.is_empty())
        .collect();
    names.sort();
    names.dedup();
    Ok(RecipientOperation::Correct {
        npub,
        payment,
        other_payees,
        address,
        img: value(&person.img),
        href: value(&person.href),
        role: (role && !usual_role.trim().is_empty()).then_some(CorrectRole {
            role: usual_role,
            group,
        }),
        credits: CorrectMatch { credits, names },
    })
}

/// Make the snapshot of a person operation: the wallet of the person and
/// the [`RecipientOperation`] with each value of the person. The change set
/// keeps these values, so it does not change when the person changes
/// (ADR 0203 item 26).
///
/// The wallet has the members of each wallet of the person. Its key is the
/// default address of the person, else an empty key.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the person does not exist, when the
/// address of Use this address is not in a wallet of the person, when a
/// payee has no default address, or when the support link is not a link of
/// the person.
pub fn person_operation<S: BuildHasher>(
    collection: &Collection,
    id: PersonId,
    operation: &PersonOperation,
    lookups: &HashMap<String, Lookup, S>,
) -> Result<(Wallet, RecipientOperation), PipelineError> {
    let person = people::person(collection, id)?;
    let default = people::default_address(&person, lookups);
    let mut members: Vec<RecipientKey> = Vec::new();
    for row in &person.wallets {
        for member in keysend::members(&row.key, lookups) {
            if !members.iter().any(|m| m.parts() == member.parts()) {
                members.push(member);
            }
        }
    }
    let wallet = Wallet {
        key: default.clone().unwrap_or_else(|| RecipientKey {
            address: String::new(),
            custom_key: None,
            custom_value: None,
        }),
        members,
    };
    let credits = CreditMatch {
        identities: person
            .credit_names
            .iter()
            .map(|c| c.identity.clone())
            .collect(),
        npubs: person.keys.iter().map(|k| k.npub.clone()).collect(),
    };
    let snapshot = match operation {
        PersonOperation::UseAddress { key } => {
            if !wallet.has(key) {
                return Err(invalid("the address is not in a wallet of the person"));
            }
            RecipientOperation::UseAddress {
                address: key.address.clone(),
                custom_key: non_empty(key.custom_key.as_ref()),
                custom_value: non_empty(key.custom_value.as_ref()),
                recipient_type: wallet_type(&person, key),
            }
        }
        PersonOperation::Rename {
            name,
            payment,
            credit,
        } => RecipientOperation::RenamePerson {
            name: name.clone(),
            payment: *payment,
            credit: *credit,
            credits,
        },
        PersonOperation::AddToReleases {
            payee_percent,
            credit,
            support_link,
        } => add_snapshot(
            &person,
            default,
            *payee_percent,
            *credit,
            *support_link,
            credits,
        )?,
        PersonOperation::Remove { payee, credit } => RecipientOperation::RemovePerson {
            payee: *payee,
            credit: *credit,
            credits,
        },
        PersonOperation::CreditFeed { role, group } => {
            let (role, group) = role_and_group(role, group);
            RecipientOperation::CreditFeed {
                credit: credit_of(&person, role, group),
                credits,
            }
        }
        PersonOperation::Correct {
            key,
            payment,
            details,
            role,
            other_payees,
        } => correct_snapshot(
            &person,
            default.as_ref(),
            key.as_deref(),
            (*payment, *details, *role, *other_payees),
            credits,
        )?,
    };
    Ok((wallet, snapshot))
}

/// The code that [`make_change_set`] and [`make_person_change_set`] share.
fn build_change_set(
    collection: &Collection,
    start: &mut dyn FnMut(FeedId) -> Result<(), String>,
    wallet: &Wallet,
    operation: &RecipientOperation,
    person: Option<PersonId>,
    feeds: &[FeedId],
) -> Result<ChangeSet, PipelineError> {
    check_operation(operation)?;
    let set = record_change_set(
        collection,
        &wallet.key,
        operation,
        person,
        feeds,
        &mut |feed_id, had_draft| {
            change_feed(collection, start, wallet, operation, feed_id, had_draft)
        },
    )?;
    let changed = set.feeds.iter().any(|feed| feed.outcome.is_changed());
    // A Rename that changed a feed also renames the people with a wallet of
    // the change set. Discard does not put the name back (ADR 0203 item 29).
    if changed && let RecipientOperation::Rename { name } = operation {
        people::rename_with_wallets(collection, &wallet.members, name)?;
    }
    // A Rename of a person that changed a feed sets the name of the person.
    if changed
        && let (Some(person), RecipientOperation::RenamePerson { name, .. }) = (person, operation)
    {
        set_person_name(collection, person, name)?;
    }
    Ok(set)
}

/// Record a change set, and change the draft of each feed with `change`. The
/// arguments of `change` are the feed and whether it had a draft.
fn record_change_set(
    collection: &Collection,
    recipient: &RecipientKey,
    operation: &RecipientOperation,
    person: Option<PersonId>,
    feeds: &[FeedId],
    change: &mut dyn FnMut(FeedId, bool) -> Result<Outcome, PipelineError>,
) -> Result<ChangeSet, PipelineError> {
    // A closed change set has no more work (ADR 0207 item 26).
    collection.delete_closed_change_sets()?;
    let made_at = now();
    let id = collection.add_change_set(
        &to_json(operation)?,
        &to_json(recipient)?,
        made_at,
        person.map(|p| p.0),
    )?;
    let mut seen = HashSet::new();
    let busy: HashSet<FeedId> = change_sets(collection)?
        .iter()
        .flat_map(|set| &set.feeds)
        .filter(|f| f.outcome.is_changed() && f.written_at.is_none())
        .map(|f| f.feed_id)
        .collect();
    for &feed_id in feeds {
        if !seen.insert(feed_id) {
            continue;
        }
        if busy.contains(&feed_id) {
            // The feed keeps the draft of the open change set. No draft
            // is made.
            collection.add_change_set_feed(
                id,
                &ChangeSetFeedRow {
                    feed_id,
                    outcome: to_json(&Outcome::not_changed(Cause::InOpenChangeSet))?,
                    before: None,
                    had_draft: collection.draft(feed_id)?.is_some(),
                    before_files_connector_id: None,
                    before_files_connector_kept: None,
                    written_at: None,
                },
            )?;
            continue;
        }
        let before = collection.draft(feed_id)?;
        let had_draft = before.is_some();
        let (before_files_connector_id, before_files_connector_kept) =
            collection.files_connector_snapshot(feed_id)?;
        let outcome = change(feed_id, had_draft)?;
        let kept = if outcome.is_changed() { before } else { None };
        collection.add_change_set_feed(
            id,
            &ChangeSetFeedRow {
                feed_id,
                outcome: to_json(&outcome)?,
                before: kept,
                had_draft,
                before_files_connector_id,
                before_files_connector_kept,
                written_at: None,
            },
        )?;
    }
    change_set(collection, id)
}

/// Set the name of a person. The other fields stay.
fn set_person_name(collection: &Collection, id: PersonId, name: &str) -> Result<(), PipelineError> {
    let person = people::person(collection, id)?;
    people::change_person(
        collection,
        id,
        &people::PersonFields {
            name: name.to_owned(),
            nickname: person.nickname,
            usual_role: person.usual_role,
            usual_group: person.usual_group,
            img: person.img,
            href: person.href,
            source: None,
        },
    )?;
    Ok(())
}

/// Refuse an operation that has no type or no address (ADR 0207 item 45
/// and 14), or that selects no part.
///
/// # Errors
///
/// Gives a [`PipelineError`] for an operation that is not valid.
pub fn check_operation(operation: &RecipientOperation) -> Result<(), PipelineError> {
    match operation {
        RecipientOperation::ChangeAddress { recipient_type, .. }
        | RecipientOperation::Add { recipient_type, .. }
            if recipient_type
                .as_deref()
                .is_none_or(|t| t.trim().is_empty()) =>
        {
            Err(invalid("the recipient needs a type"))
        }
        RecipientOperation::UseLnaddress { address } if address.trim().is_empty() => {
            Err(invalid("the LNURL address is empty"))
        }
        RecipientOperation::UseAddress {
            address,
            recipient_type,
            ..
        } => check_address(address, recipient_type),
        RecipientOperation::RenamePerson {
            name,
            payment,
            credit,
            ..
        } => {
            if !payment && !credit {
                return Err(invalid("nothing is selected"));
            }
            if name.trim().is_empty() {
                return Err(invalid("the name is empty"));
            }
            Ok(())
        }
        RecipientOperation::RemovePerson { payee, credit, .. } if !payee && !credit => {
            Err(invalid("nothing is selected"))
        }
        RecipientOperation::Correct {
            npub: None,
            payment: false,
            other_payees: false,
            img: None,
            href: None,
            role: None,
            ..
        } => Err(invalid("nothing is selected")),
        RecipientOperation::Correct {
            address: Some(address),
            ..
        } => check_address(&address.address, &address.recipient_type),
        RecipientOperation::AddToReleases {
            payee,
            credit,
            support_link,
            ..
        } => {
            if payee.is_none() && credit.is_none() && support_link.is_none() {
                return Err(invalid("nothing is selected"));
            }
            match payee {
                Some(payee) => check_address(&payee.address, &payee.recipient_type),
                None => Ok(()),
            }
        }
        _ => Ok(()),
    }
}

/// Refuse an address or a type that is empty.
fn check_address(address: &str, recipient_type: &str) -> Result<(), PipelineError> {
    if recipient_type.trim().is_empty() {
        return Err(invalid("the recipient needs a type"));
    }
    if address.trim().is_empty() {
        return Err(invalid("the recipient needs an address"));
    }
    Ok(())
}

/// Change the draft of one feed. Gives the outcome.
fn change_feed(
    collection: &Collection,
    start: &mut dyn FnMut(FeedId) -> Result<(), String>,
    wallet: &Wallet,
    operation: &RecipientOperation,
    feed_id: FeedId,
    had_draft: bool,
) -> Result<Outcome, PipelineError> {
    if !had_draft && let Err(reason) = start(feed_id) {
        // A failed start can leave a part of a draft.
        remove_new_draft(collection, feed_id)?;
        return Ok(Outcome::not_changed(Cause::CannotStart(reason)));
    }
    // Calculate the outcome before the edit, so that an unchanged draft
    // keeps its bytes.
    let (mut model, _) = pipeline::draft_model(collection, feed_id)?;
    let outcome = apply(&mut model, wallet, operation);
    if outcome.is_changed() {
        pipeline::edit_draft(collection, feed_id, |feed| {
            apply(feed, wallet, operation);
        })?;
    } else if !had_draft {
        remove_new_draft(collection, feed_id)?;
    }
    Ok(outcome)
}

/// One change set by its ID, open or not. A change set stays in the
/// collection after the write of its last feed, until the user discards it.
///
/// # Errors
///
/// Gives a [`PipelineError`] when the change set does not exist, when the
/// collection fails or when a stored row is not valid.
pub fn find_change_set(collection: &Collection, id: i64) -> Result<ChangeSet, PipelineError> {
    change_set(collection, id)
}

fn change_set(collection: &Collection, id: i64) -> Result<ChangeSet, PipelineError> {
    let row = collection
        .change_set_row(id)?
        .ok_or_else(|| invalid(format!("change set {id} does not exist")))?;
    let mut feeds = Vec::new();
    for feed in collection.change_set_feed_rows(id)? {
        feeds.push(ChangeSetFeed {
            feed_id: feed.feed_id,
            outcome: from_json(&feed.outcome)?,
            had_draft: feed.had_draft,
            written_at: feed.written_at,
        });
    }
    Ok(ChangeSet {
        id,
        recipient: from_json(&row.recipient)?,
        operation: from_json(&row.operation)?,
        made_at: row.made_at,
        feeds,
        person: row.person_id.map(PersonId),
        catalog_steps: collection.catalog_step_count(id)?,
    })
}

/// The open change sets, the oldest first (ADR 0207 item 26).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection fails or a stored row is
/// not valid.
pub fn change_sets(collection: &Collection) -> Result<Vec<ChangeSet>, PipelineError> {
    let mut open = Vec::new();
    for row in collection.change_set_rows()? {
        let set = change_set(collection, row.id)?;
        if set.is_open() {
            open.push(set);
        }
    }
    Ok(open)
}

/// Put back the draft of each feed from before the change, byte for byte.
/// A feed that had no draft then has no draft. A feed that Studio wrote
/// after the change does not change. Then the change set goes (ADR 0207
/// items 19 and 20).
///
/// # Errors
///
/// Gives a [`PipelineError`] when the collection fails. The change set then
/// stays.
pub fn discard_change_set(collection: &Collection, id: i64) -> Result<(), PipelineError> {
    if collection.db().is_autocommit() {
        collection.catalog_transaction(|| discard_change_set_inner(collection, id))
    } else {
        discard_change_set_inner(collection, id)
    }
}

fn discard_change_set_inner(collection: &Collection, id: i64) -> Result<(), PipelineError> {
    let set = change_set(collection, id)?;
    let is_file_move = matches!(set.operation, RecipientOperation::MoveReleases { .. });
    for row in collection.change_set_feed_rows(id)? {
        let outcome: Outcome = from_json(&row.outcome)?;
        if !outcome.is_changed() || row.written_at.is_some() {
            continue;
        }
        match row.before {
            Some(before) if row.had_draft => {
                collection.save_draft(row.feed_id, &before)?;
                // The draft keeps its own host operations, and the move
                // loses its own (ADR 0148 item 18).
                if is_file_move {
                    collection.remove_draft_operations_since(row.feed_id, set.made_at)?;
                    collection.remove_draft_feed_move(row.feed_id)?;
                }
            }
            _ => remove_new_draft(collection, row.feed_id)?,
        }
        if is_file_move {
            collection.restore_files_connector_snapshot(
                row.feed_id,
                row.before_files_connector_id,
                row.before_files_connector_kept,
            )?;
        }
    }
    restore_kept_levels(collection, &collection.change_set_kept_levels(id)?)?;
    collection.delete_change_set(id)?;
    Ok(())
}

/// The feeds of a level: the publisher feed, each feed below it through
/// `children` (all levels), and the releases of each of these feeds. Each
/// feed is in the list one time (ADR 0207 item 16).
///
/// `catalogs` gives the catalog of each feed, by feed ID.
#[must_use]
pub fn level_feeds<S: BuildHasher>(
    catalogs: &HashMap<FeedId, Catalog, S>,
    publisher: FeedId,
) -> Vec<FeedId> {
    let mut found = vec![publisher];
    let mut seen: HashSet<FeedId> = HashSet::from([publisher]);
    let mut index = 0;
    // First the publisher feeds, so that a cycle in the links ends.
    while index < found.len() {
        if let Some(catalog) = catalogs.get(&found[index]) {
            for &child in &catalog.children {
                if seen.insert(child) {
                    found.push(child);
                }
            }
        }
        index += 1;
    }
    let publishers = found.clone();
    for feed in publishers {
        if let Some(catalog) = catalogs.get(&feed) {
            for &release in &catalog.releases {
                if seen.insert(release) {
                    found.push(release);
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collection::DraftRow;
    use crate::connector::Version;
    use crate::feed::{Item, LiveItem, ValueTimeSplit};
    use crate::people::PersonFields;
    use rusqlite::params;

    fn recipient(address: &str, split: &str) -> Entry<Recipient> {
        Entry::new(Recipient {
            name: Some(format!("name {address}")),
            recipient_type: Some("node".into()),
            address: Some(address.into()),
            split: Some(split.into()),
            ..Recipient::default()
        })
    }

    fn fee(address: &str, split: &str) -> Entry<Recipient> {
        let mut entry = recipient(address, split);
        entry.value.fee = Some("true".into());
        entry
    }

    fn block(recipients: Vec<Entry<Recipient>>) -> Entry<ValueBlock> {
        Entry::new(ValueBlock {
            value_type: Some("lightning".into()),
            method: Some("keysend".into()),
            recipients,
            ..ValueBlock::default()
        })
    }

    fn key(address: &str) -> RecipientKey {
        RecipientKey {
            address: address.into(),
            custom_key: None,
            custom_value: None,
        }
    }

    fn wallet(address: &str) -> Wallet {
        Wallet::single(key(address))
    }

    #[test]
    fn leave_out_gives_back_the_source_bytes_and_a_live_item_gets_the_fill() {
        let mut collection = Collection::open_in_memory().unwrap();
        let person = people::add_person(
            &collection,
            &PersonFields {
                name: "Ann Bell".into(),
                href: "https://ann.example".into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
        people::add_key(&collection, person, "npub1ann").unwrap();
        let feed_id = collection.add_feed(None, None).unwrap();
        let xml = br#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><title>Feed</title><podcast:person role="host" href="https://ann.example" npub="npub1ann">Ann Bell</podcast:person><podcast:person role="vocals" href="" npub="npub1ann">Ann Bell</podcast:person><podcast:liveItem status="pending"><title>Show</title><guid>show-1</guid><podcast:person>Ann Bell</podcast:person></podcast:liveItem></channel></rss>"#.to_vec();
        collection
            .save_draft(
                feed_id,
                &DraftRow {
                    base_version: Some(Version::new("v1")),
                    base_xml: xml.clone(),
                    draft_xml: xml.clone(),
                },
            )
            .unwrap();

        let filled = fill_drafts(&collection, &[feed_id], &[]).unwrap();
        let (draft, _) = pipeline::draft_model(&collection, feed_id).unwrap();
        assert_eq!(
            draft.persons[1].value.href.as_deref(),
            Some("https://ann.example"),
            "ADR 0279 item 5: an empty href attribute gets the default website."
        );
        let live = &draft.live_items[0].value.item.persons[0].value;
        assert_eq!(
            (live.npub.as_deref(), live.href.as_deref()),
            (Some("npub1ann"), Some("https://ann.example")),
            "ADR 0279 item 5: a credit of a live item gets the key and the website. Add the live items to credit_lists."
        );

        leave_out(&collection, &filled[0].values).unwrap();
        let (draft, _) = pipeline::draft_model(&collection, feed_id).unwrap();
        assert_eq!(
            draft.persons[0].value.href.as_deref(),
            Some("https://ann.example"),
            "ADR 0279 item 9: Leave Them Out keeps the website of a credit that had it before. Match the credit by its index."
        );
        assert_eq!(
            collection.draft(feed_id).unwrap().unwrap().draft_xml,
            xml,
            "ADR 0012: after Leave Them Out, the draft has the bytes of the source. Put back the previous value."
        );
    }

    #[test]
    fn review_fills_empty_credit_values_and_leave_out_keeps_a_later_edit() {
        let mut collection = Collection::open_in_memory().unwrap();
        let person = people::add_person(
            &collection,
            &PersonFields {
                name: "Ann Bell".into(),
                href: "https://ann.example".into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
        people::add_key(&collection, person, "npub1ann").unwrap();
        let morgan = people::add_person(
            &collection,
            &PersonFields {
                name: "Morgan".into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
        people::add_key(&collection, morgan, "npub1morgan").unwrap();
        people::add_key(&collection, morgan, "npub1morgan2").unwrap();
        let feed_id = collection.add_feed(None, None).unwrap();
        let xml = br#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><title>Feed</title><podcast:person>Ann Bell</podcast:person><podcast:person href="https://different.example" npub="npub1different">Ann Bell</podcast:person><podcast:person>Morgan</podcast:person></channel></rss>"#.to_vec();
        collection
            .save_draft(
                feed_id,
                &DraftRow {
                    base_version: Some(Version::new("v1")),
                    base_xml: xml.clone(),
                    draft_xml: xml.clone(),
                },
            )
            .unwrap();

        let filled = fill_drafts(&collection, &[feed_id], &[]).unwrap();
        assert_eq!(
            filled.len(),
            1,
            "ADR 0279 item 5: fill the credit of a person in a review draft."
        );
        let (draft, _) = pipeline::draft_model(&collection, feed_id).unwrap();
        assert_eq!(draft.persons[0].value.npub.as_deref(), Some("npub1ann"));
        assert_eq!(
            draft.persons[0].value.href.as_deref(),
            Some("https://ann.example")
        );
        assert_eq!(
            draft.persons[2].value.npub, None,
            "ADR 0279 item 6: a person with two keys gives no key."
        );
        assert_eq!(
            draft.persons[1].value.npub.as_deref(),
            Some("npub1different"),
            "ADR 0279 item 7: a different key stays unchanged."
        );
        assert_eq!(
            draft.persons[1].value.href.as_deref(),
            Some("https://different.example"),
            "ADR 0279 item 7: a different website stays unchanged."
        );

        pipeline::edit_draft(&collection, feed_id, |draft| {
            draft.persons[0].value.href = Some("https://changed.example".into());
        })
        .unwrap();
        leave_out(&collection, &filled[0].values).unwrap();
        let (draft, _) = pipeline::draft_model(&collection, feed_id).unwrap();
        assert_eq!(
            draft.persons[0].value.href.as_deref(),
            Some("https://changed.example"),
            "ADR 0279 item 9: Leave Them Out keeps a value that the user changed."
        );
        assert_eq!(
            draft.persons[0].value.npub, None,
            "ADR 0279 item 9: Leave Them Out removes a filled value that still has its filled value."
        );
        assert_eq!(
            draft.persons[1].value.href.as_deref(),
            Some("https://different.example")
        );
    }

    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "ADR 0279 item 10 covers each publisher fill condition."
    )]
    fn review_fills_a_writable_single_member_publisher_without_replacing_its_link() {
        let mut collection = Collection::open_in_memory().unwrap();
        let person = people::add_person(
            &collection,
            &PersonFields {
                name: "Ann Bell".into(),
                href: "https://ann.example".into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
        let connector = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        let feed_id = collection
            .add_feed(None, Some((connector, "publisher.xml")))
            .unwrap();
        collection
            .set_new_feed(feed_id, "Publisher", "publisher")
            .unwrap();
        people::add_member(&collection, person, feed_id).unwrap();
        collection.db().execute(
            "INSERT INTO person_values (person_id, kind, value, position, created_at) VALUES (?1, 'website', ?2, 1, 0)",
            params![person.0, "https://other.example"],
        ).unwrap();
        let xml = br#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0" xmlns:atom="http://www.w3.org/2005/Atom"><channel><title>Publisher</title><link>https://existing.example</link><podcast:medium>publisher</podcast:medium></channel></rss>"#.to_vec();
        collection
            .save_draft(
                feed_id,
                &DraftRow {
                    base_version: Some(Version::new("v1")),
                    base_xml: xml.clone(),
                    draft_xml: xml.clone(),
                },
            )
            .unwrap();

        let filled = fill_drafts(&collection, &[feed_id], &[]).unwrap();
        let (draft, _) = pipeline::draft_model(&collection, feed_id).unwrap();
        assert_eq!(
            draft.link.as_deref(),
            Some("https://existing.example"),
            "ADR 0279 item 10: a different channel link stays unchanged."
        );
        assert!(
            draft
                .atom_links
                .iter()
                .any(
                    |link| link.value.href.as_deref() == Some("https://ann.example")
                        && link.value.rel.as_deref() == Some("alternate")
                )
        );
        assert!(
            draft
                .atom_links
                .iter()
                .any(
                    |link| link.value.href.as_deref() == Some("https://other.example")
                        && link.value.rel.as_deref() == Some("alternate")
                )
        );
        assert_eq!(
            filled[0]
                .values
                .iter()
                .filter(|value| value.kind == "alternate")
                .count(),
            2
        );

        let readonly = collection.add_feed(None, None).unwrap();
        collection
            .set_new_feed(readonly, "Read only", "publisher")
            .unwrap();
        people::add_member(&collection, person, readonly).unwrap();
        collection
            .save_draft(
                readonly,
                &DraftRow {
                    base_version: Some(Version::new("v1")),
                    base_xml: xml.clone(),
                    draft_xml: xml.clone(),
                },
            )
            .unwrap();
        let before = collection.draft(readonly).unwrap().unwrap().draft_xml;
        assert!(
            fill_drafts(&collection, &[readonly], &[])
                .unwrap()
                .is_empty(),
            "ADR 0279 item 10: a publisher feed with no connector gets no People websites."
        );
        assert_eq!(
            collection.draft(readonly).unwrap().unwrap().draft_xml,
            before,
            "ADR 0012: a review with no fill keeps the draft bytes."
        );

        let other = people::add_person(
            &collection,
            &PersonFields {
                name: "Morgan".into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
        people::add_member(&collection, other, feed_id).unwrap();
        collection
            .save_draft(
                feed_id,
                &DraftRow {
                    base_version: Some(Version::new("v1")),
                    base_xml: xml.clone(),
                    draft_xml: xml.clone(),
                },
            )
            .unwrap();
        assert!(
            fill_drafts(&collection, &[feed_id], &[])
                .unwrap()
                .is_empty(),
            "ADR 0279 item 10: a publisher feed with two members gets no People websites."
        );
    }

    const PEOPLE_XMLNS: &str = "xmlns:podcast=\"https://podcastindex.org/namespace/1.0\" xmlns:atom=\"http://www.w3.org/2005/Atom\"";

    /// Save `channel` as the source and the draft of a new feed.
    fn feed_with_draft(
        collection: &mut Collection,
        connector: Option<(crate::collection::ConnectorId, &str)>,
        channel: &str,
    ) -> FeedId {
        let feed_id = collection.add_feed(None, connector).unwrap();
        let xml =
            format!("<rss {PEOPLE_XMLNS}><channel><title>Feed</title>{channel}</channel></rss>")
                .into_bytes();
        collection
            .save_draft(
                feed_id,
                &DraftRow {
                    base_version: Some(Version::new("v1")),
                    base_xml: xml.clone(),
                    draft_xml: xml,
                },
            )
            .unwrap();
        feed_id
    }

    fn ann(collection: &Collection) -> PersonId {
        let person = people::add_person(
            collection,
            &PersonFields {
                name: "Ann Bell".into(),
                href: "https://ann.example".into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
        people::add_key(collection, person, "npub1ann").unwrap();
        person
    }

    #[test]
    fn proposals_name_each_empty_credit_value_and_change_no_draft() {
        let owner = "ADR 0280 items 1 and 11: proposals read the drafts and change none. Select the values in person_picks.";
        let mut collection = Collection::open_in_memory().unwrap();
        ann(&collection);
        let feed_id = feed_with_draft(
            &mut collection,
            None,
            "<podcast:person href=\"https://different.example\">Ann Bell</podcast:person>\
             <item><title>T</title><guid>t-1</guid><podcast:person>Ann Bell</podcast:person></item>\
             <podcast:liveItem status=\"pending\"><title>Show</title><guid>show-1</guid>\
             <podcast:person>Ann Bell</podcast:person></podcast:liveItem>",
        );
        let before = collection.draft(feed_id).unwrap().unwrap();

        let found = proposals(&collection, &[feed_id]).unwrap();
        assert_eq!(found.len(), 1, "{owner}");
        assert_eq!(found[0].name, "Ann Bell", "{owner}");
        let got: Vec<_> = found[0]
            .proposals
            .iter()
            .map(|p| (p.kind.as_str(), p.path.as_str(), p.value.as_str().unwrap()))
            .collect();
        assert_eq!(
            got,
            [
                ("npub", "persons/0/npub", "npub1ann"),
                ("npub", "items/0/persons/0/npub", "npub1ann"),
                ("href", "items/0/persons/0/href", "https://ann.example"),
                ("npub", "live_items/0/item/persons/0/npub", "npub1ann"),
                (
                    "href",
                    "live_items/0/item/persons/0/href",
                    "https://ann.example"
                ),
            ],
            "{owner}: ADR 0279 items 5 and 7. A different website stays. A track and a live item have proposals."
        );
        assert_eq!(
            found[0].proposals[0].credit_name.as_deref(),
            Some("Ann Bell"),
            "{owner}"
        );
        assert_eq!(
            collection.draft(feed_id).unwrap().unwrap(),
            before,
            "{owner}"
        );
    }

    #[test]
    fn proposals_name_the_websites_of_a_writable_publisher_feed() {
        let owner = "ADR 0280 item 1, ADR 0279 item 10: a publisher feed gets its websites as proposals, and the draft stays.";
        let mut collection = Collection::open_in_memory().unwrap();
        let person = ann(&collection);
        let connector = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        collection.db().execute(
            "INSERT INTO person_values (person_id, kind, value, position, created_at) VALUES (?1, 'website', ?2, 1, 0)",
            params![person.0, "https://other.example"],
        ).unwrap();
        let empty_link = feed_with_draft(
            &mut collection,
            Some((connector, "a.xml")),
            "<podcast:medium>publisher</podcast:medium>",
        );
        let with_link = feed_with_draft(
            &mut collection,
            Some((connector, "b.xml")),
            "<link>https://ann.example</link><podcast:medium>publisher</podcast:medium>",
        );
        for feed_id in [empty_link, with_link] {
            collection
                .set_new_feed(feed_id, "Publisher", "publisher")
                .unwrap();
            people::add_member(&collection, person, feed_id).unwrap();
        }
        let before: Vec<_> = [empty_link, with_link]
            .iter()
            .map(|id| collection.draft(*id).unwrap().unwrap())
            .collect();

        let found = proposals(&collection, &[empty_link, with_link]).unwrap();
        let got: Vec<_> = found[0]
            .proposals
            .iter()
            .map(|p| {
                (
                    p.feed_id,
                    p.kind.as_str(),
                    p.path.as_str(),
                    p.value
                        .get("href")
                        .or(Some(&p.value))
                        .and_then(|v| v.as_str())
                        .unwrap(),
                )
            })
            .collect();
        assert_eq!(
            got,
            [
                (empty_link, "link", "link", "https://ann.example"),
                (
                    empty_link,
                    "alternate",
                    "atom_links/-",
                    "https://other.example"
                ),
                (
                    with_link,
                    "alternate",
                    "atom_links/-",
                    "https://other.example"
                ),
            ],
            "{owner}: the default website goes into an empty link once. A link that has it needs no alternate."
        );
        for (feed_id, draft) in [empty_link, with_link].into_iter().zip(before) {
            assert_eq!(
                collection.draft(feed_id).unwrap().unwrap(),
                draft,
                "{owner}"
            );
        }
    }

    #[test]
    fn an_alternate_proposal_is_the_json_of_an_atom_link_entry() {
        let owner = "ADR 0280 item 1: the value of an alternate proposal has the keys of an entry of Feed.atom_links. Make it from AtomLink.";
        let mut collection = Collection::open_in_memory().unwrap();
        let person = ann(&collection);
        let connector = collection
            .add_connector("local", "Home", "{}", None)
            .unwrap();
        let feed_id = feed_with_draft(
            &mut collection,
            Some((connector, "p.xml")),
            "<link>https://own.example</link><podcast:medium>publisher</podcast:medium>",
        );
        collection
            .set_new_feed(feed_id, "Publisher", "publisher")
            .unwrap();
        people::add_member(&collection, person, feed_id).unwrap();
        let found = proposals(&collection, &[feed_id]).unwrap();
        let alternate = found[0]
            .proposals
            .iter()
            .find(|p| p.kind == "alternate")
            .expect("an alternate proposal");
        assert_eq!(alternate.path, "atom_links/-", "{owner}");
        assert!(alternate.value.get("key").is_none(), "{owner}");
        let (mut model, _) = pipeline::draft_model(&collection, feed_id).unwrap();
        let mut json = serde_json::to_value(&model).unwrap();
        json["atom_links"]
            .as_array_mut()
            .expect("atom_links is a list")
            .push(alternate.value.clone());
        model = serde_json::from_value(json).expect(owner);
        let added = model.atom_links.last().expect("an added atom link");
        assert_eq!(
            (added.value.href.as_deref(), added.value.rel.as_deref()),
            (Some("https://ann.example"), Some("alternate")),
            "{owner}"
        );
        assert_eq!(added.key(), None, "{owner}");
    }

    #[test]
    fn use_proposals_changes_the_drafts_of_its_scope_only() {
        let owner = "ADR 0280 items 4 and 6: use_proposals puts the proposals of one person into the drafts of its scope only.";
        let mut collection = Collection::open_in_memory().unwrap();
        let person = ann(&collection);
        let morgan = people::add_person(
            &collection,
            &PersonFields {
                name: "Morgan".into(),
                href: "https://morgan.example".into(),
                ..PersonFields::default()
            },
        )
        .unwrap();
        let channel =
            "<podcast:person>Ann Bell</podcast:person><podcast:person>Morgan</podcast:person>";
        let in_scope = feed_with_draft(&mut collection, None, channel);
        let out_of_scope = feed_with_draft(&mut collection, None, channel);
        let outside_before = collection.draft(out_of_scope).unwrap().unwrap();

        let changed = use_proposals(&collection, person, &[in_scope]).unwrap();
        assert_eq!(changed, [in_scope], "{owner}");
        let (draft, _) = pipeline::draft_model(&collection, in_scope).unwrap();
        assert_eq!(
            (
                draft.persons[0].value.npub.as_deref(),
                draft.persons[0].value.href.as_deref()
            ),
            (Some("npub1ann"), Some("https://ann.example")),
            "{owner}"
        );
        assert_eq!(
            draft.persons[1].value.href, None,
            "{owner}: the credit of another person stays empty."
        );
        assert_eq!(
            collection.draft(out_of_scope).unwrap().unwrap(),
            outside_before,
            "{owner}: a draft out of scope keeps its bytes."
        );
        assert!(
            proposals(&collection, &[in_scope])
                .unwrap()
                .iter()
                .all(|found| found.person_id != person),
            "{owner}: a second call of proposals gives nothing for that person."
        );
        assert!(
            proposals(&collection, &[out_of_scope])
                .unwrap()
                .iter()
                .any(|found| found.person_id == person),
            "{owner}: the draft out of scope still has proposals."
        );
        assert!(
            proposals(&collection, &[in_scope])
                .unwrap()
                .iter()
                .any(|found| found.person_id == morgan),
            "{owner}: the proposals of another person stay."
        );
        assert!(
            use_proposals(&collection, person, &[in_scope])
                .unwrap()
                .is_empty(),
            "{owner}: a second use changes no draft."
        );
        assert!(
            use_proposals(&collection, PersonId(9999), &[in_scope]).is_err(),
            "{owner}: an unknown person gives an error, not a panic."
        );
    }

    #[test]
    fn a_removed_website_is_proposed_again_and_the_draft_stays_empty() {
        let owner = "ADR 0280 item 9: a removed website is empty again. Studio proposes it and does not put it back.";
        let mut collection = Collection::open_in_memory().unwrap();
        ann(&collection);
        let feed_id = feed_with_draft(
            &mut collection,
            None,
            "<podcast:person href=\"https://ann.example\" npub=\"npub1ann\">Ann Bell</podcast:person>",
        );
        assert!(
            proposals(&collection, &[feed_id]).unwrap().is_empty(),
            "{owner}"
        );
        pipeline::edit_draft(&collection, feed_id, |draft| {
            draft.persons[0].value.href = None;
        })
        .unwrap();
        let found = proposals(&collection, &[feed_id]).unwrap();
        assert_eq!(found[0].proposals.len(), 1, "{owner}");
        assert_eq!(found[0].proposals[0].path, "persons/0/href", "{owner}");
        let (draft, _) = pipeline::draft_model(&collection, feed_id).unwrap();
        assert_eq!(draft.persons[0].value.href, None, "{owner}");
    }

    #[test]
    fn has_node_recipient_matches_only_node_members_of_the_wallet() {
        let wallet = wallet("ann@example.com");
        let node = recipient("ann@example.com", "100").value;
        let mut lnaddress = recipient("ann@example.com", "100").value;
        lnaddress.recipient_type = Some("lnaddress".into());

        assert!(
            has_node_recipient([&node], &wallet),
            "ADR 0243 item 16: fix has_node_recipient for a node recipient"
        );
        assert!(
            !has_node_recipient([&lnaddress], &wallet),
            "ADR 0243 item 16: fix has_node_recipient for an lnaddress recipient"
        );
    }

    /// A feed with a channel block, an item block, a live item block and
    /// a value time split. Each block has the recipient "a".
    fn feed() -> Feed {
        let mut channel = block(vec![recipient("a", "50"), recipient("b", "50")]);
        channel.value.time_splits = vec![Entry::new(ValueTimeSplit {
            start_time: Some("0".into()),
            recipients: vec![recipient("a", "100")],
            ..ValueTimeSplit::default()
        })];
        let item = Item {
            values: vec![block(vec![recipient("a", "80"), recipient("c", "20")])],
            ..Item::default()
        };
        let live = LiveItem {
            item: Item {
                values: vec![block(vec![recipient("a", "1"), recipient("d", "1")])],
                ..Item::default()
            },
            ..LiveItem::default()
        };
        Feed {
            values: vec![channel],
            items: vec![Entry::new(item)],
            live_items: vec![Entry::new(live)],
            ..Feed::default()
        }
    }

    fn splits(block: &Entry<ValueBlock>) -> Vec<(String, String)> {
        block
            .value
            .recipients
            .iter()
            .map(|e| {
                (
                    e.value.address.clone().unwrap_or_default(),
                    e.value.split.clone().unwrap_or_default(),
                )
            })
            .collect()
    }

    fn pair(address: &str, split: &str) -> (String, String) {
        (address.to_owned(), split.to_owned())
    }

    #[test]
    fn scale_gives_the_remainder_to_the_largest_split() {
        assert_eq!(scale(&[50, 30], 100), [63, 37]);
        assert_eq!(scale(&[2, 1], 90), [60, 30]);
        assert_eq!(scale(&[1, 1, 1], 100), [34, 33, 33]);
        assert_eq!(scale(&[1, 3, 3], 10), [1, 5, 4]);
    }

    #[test]
    fn scale_gives_the_remainder_to_the_first_of_equal_largest_splits() {
        assert_eq!(scale(&[1, 1], 3), [2, 1]);
        assert_eq!(scale(&[2, 5, 5], 10), [1, 5, 4]);
        assert_eq!(scale(&[0, 0], 10), [0, 0]);
    }

    #[test]
    fn change_address_replaces_the_pair_and_the_type_in_each_block() {
        let mut feed = feed();
        let operation = RecipientOperation::ChangeAddress {
            address: "new".into(),
            custom_key: Some("k".into()),
            custom_value: Some("v".into()),
            recipient_type: Some("lnaddress".into()),
        };
        let outcome = apply(&mut feed, &wallet("a"), &operation);
        assert_eq!(
            outcome,
            Outcome::Changed {
                channel: true,
                items: 1,
                live_items: 1,
                parts: Vec::new()
            }
        );
        let blocks = [
            &feed.values[0].value,
            &feed.items[0].value.values[0].value,
            &feed.live_items[0].value.item.values[0].value,
        ];
        for block in blocks {
            let first = &block.recipients[0].value;
            assert_eq!(first.address.as_deref(), Some("new"));
            assert_eq!(first.custom_key.as_deref(), Some("k"));
            assert_eq!(first.custom_value.as_deref(), Some("v"));
            assert_eq!(first.recipient_type.as_deref(), Some("lnaddress"));
            assert_eq!(first.name.as_deref(), Some("name a"));
        }
        assert_eq!(
            splits(&feed.values[0]),
            [pair("new", "50"), pair("b", "50")]
        );
        assert_eq!(
            splits(&feed.items[0].value.values[0]),
            [pair("new", "80"), pair("c", "20")]
        );
        let time_split = &feed.values[0].value.time_splits[0].value;
        assert_eq!(time_split.recipients[0].value.address.as_deref(), Some("a"));
    }

    #[test]
    fn rename_changes_only_the_name() {
        let mut feed = feed();
        let before = feed.clone();
        let operation = RecipientOperation::Rename { name: "Ann".into() };
        assert!(apply(&mut feed, &wallet("a"), &operation).is_changed());
        let mut expected = before;
        expected.values[0].value.recipients[0].value.name = Some("Ann".into());
        expected.items[0].value.values[0].value.recipients[0]
            .value
            .name = Some("Ann".into());
        expected.live_items[0].value.item.values[0].value.recipients[0]
            .value
            .name = Some("Ann".into());
        assert_eq!(feed.values, expected.values);
        assert_eq!(feed.items[0].value.values, expected.items[0].value.values);
    }

    #[test]
    fn remove_scales_the_other_non_fee_splits_to_the_old_total() {
        let mut feed = Feed {
            values: vec![block(vec![
                recipient("x", "50"),
                recipient("y", "30"),
                fee("f", "5"),
                recipient("a", "20"),
            ])],
            ..Feed::default()
        };
        let outcome = apply(&mut feed, &wallet("a"), &RecipientOperation::Remove);
        assert_eq!(
            outcome,
            Outcome::Changed {
                channel: true,
                items: 0,
                live_items: 0,
                parts: Vec::new()
            }
        );
        assert_eq!(
            splits(&feed.values[0]),
            [pair("x", "63"), pair("y", "37"), pair("f", "5")]
        );
    }

    fn add(percent: u64) -> RecipientOperation {
        RecipientOperation::Add {
            name: Some("New".into()),
            recipient_type: Some("node".into()),
            address: "n".into(),
            custom_key: Some(String::new()),
            custom_value: None,
            percent,
        }
    }

    #[test]
    fn add_gives_the_new_recipient_its_percent_and_scales_the_others() {
        let mut feed = Feed {
            values: vec![
                block(vec![recipient("x", "50"), recipient("y", "50")]),
                block(vec![recipient("x", "2"), recipient("y", "1")]),
            ],
            ..Feed::default()
        };
        assert!(apply(&mut feed, &wallet("n"), &add(10)).is_changed());
        assert_eq!(
            splits(&feed.values[0]),
            [pair("x", "45"), pair("y", "45"), pair("n", "10")]
        );
        assert_eq!(
            splits(&feed.values[1]),
            [pair("x", "60"), pair("y", "30"), pair("n", "10")]
        );
        let added = &feed.values[0].value.recipients[2].value;
        assert_eq!(added.custom_key, None);
        assert_eq!(added.name.as_deref(), Some("New"));
    }

    #[test]
    fn each_cause_has_a_test() {
        let rename = RecipientOperation::Rename { name: "z".into() };
        let none =
            |feed: &mut Feed, op: &RecipientOperation, k: &str| match apply(feed, &wallet(k), op) {
                Outcome::NotChanged { cause, .. } => cause,
                Outcome::Changed { .. } => panic!("the feed must not change"),
            };
        // No recipient.
        assert_eq!(none(&mut feed(), &rename, "zz"), Cause::NoRecipient);
        assert_eq!(
            none(&mut feed(), &RecipientOperation::Remove, "zz"),
            Cause::NoRecipient
        );
        // Has the recipient.
        assert_eq!(none(&mut feed(), &add(10), "a"), Cause::HasRecipient);
        // Has the new address.
        let change = RecipientOperation::ChangeAddress {
            address: "b".into(),
            custom_key: None,
            custom_value: None,
            recipient_type: None,
        };
        let mut only_channel = Feed {
            values: vec![block(vec![recipient("a", "50"), recipient("b", "50")])],
            ..Feed::default()
        };
        let before = only_channel.clone();
        assert_eq!(none(&mut only_channel, &change, "a"), Cause::HasNewAddress);
        assert_eq!(only_channel, before);
        // No value block.
        assert_eq!(
            none(&mut Feed::default(), &add(10), "n"),
            Cause::NoValueBlock
        );
        // Only fees.
        let mut fees = Feed {
            values: vec![block(vec![fee("f", "5")])],
            ..Feed::default()
        };
        assert_eq!(none(&mut fees, &add(10), "n"), Cause::OnlyFees);
        let mut alone = Feed {
            values: vec![block(vec![recipient("a", "100"), fee("f", "5")])],
            ..Feed::default()
        };
        assert_eq!(
            none(&mut alone, &RecipientOperation::Remove, "a"),
            Cause::OnlyFees
        );
        // A split that is not a number.
        let mut text = Feed {
            values: vec![block(vec![recipient("a", "1.5"), recipient("b", "x")])],
            ..Feed::default()
        };
        assert_eq!(
            none(&mut text, &RecipientOperation::Remove, "a"),
            Cause::SplitNotNumber
        );
        assert_eq!(none(&mut text, &add(10), "n"), Cause::SplitNotNumber);
        // A percent outside 1 to 99.
        assert_eq!(none(&mut feed(), &add(0), "n"), Cause::BadPercent);
        assert_eq!(none(&mut feed(), &add(100), "n"), Cause::BadPercent);
    }

    #[test]
    fn a_block_that_cannot_change_stays_while_other_blocks_change() {
        let mut feed = Feed {
            values: vec![
                block(vec![recipient("x", "100")]),
                block(vec![recipient("n", "50"), recipient("x", "50")]),
            ],
            ..Feed::default()
        };
        assert!(apply(&mut feed, &wallet("n"), &add(10)).is_changed());
        assert_eq!(splits(&feed.values[0]), [pair("x", "90"), pair("n", "10")]);
        assert_eq!(splits(&feed.values[1]), [pair("n", "50"), pair("x", "50")]);
    }

    fn wallet_of_two() -> Wallet {
        Wallet {
            key: key("a"),
            members: vec![key("a"), key("b")],
        }
    }

    #[test]
    fn an_operation_acts_on_each_member_of_a_wallet() {
        let mut feed = Feed {
            values: vec![block(vec![
                recipient("a", "30"),
                recipient("b", "20"),
                recipient("c", "50"),
            ])],
            ..Feed::default()
        };
        let remove = apply(&mut feed, &wallet_of_two(), &RecipientOperation::Remove);
        assert!(remove.is_changed());
        assert_eq!(splits(&feed.values[0]), [pair("c", "100")]);
    }

    #[test]
    fn use_lnaddress_replaces_the_node_recipients_and_sets_the_method() {
        let mut ln = recipient("b", "20");
        ln.value.recipient_type = Some("lnaddress".into());
        let mut node = recipient("a", "30");
        node.value.custom_key = Some("k".into());
        node.value.custom_value = Some("v".into());
        node.value.fee = Some("false".into());
        let mut feed = Feed {
            values: vec![block(vec![node, ln, recipient("c", "50")])],
            ..Feed::default()
        };
        let operation = RecipientOperation::UseLnaddress {
            address: "b".into(),
        };
        let wallet = Wallet {
            key: RecipientKey {
                address: "a".into(),
                custom_key: Some("k".into()),
                custom_value: Some("v".into()),
            },
            members: vec![
                RecipientKey {
                    address: "a".into(),
                    custom_key: Some("k".into()),
                    custom_value: Some("v".into()),
                },
                key("b"),
            ],
        };
        assert!(apply(&mut feed, &wallet, &operation).is_changed());
        let block = &feed.values[0].value;
        assert_eq!(block.method.as_deref(), Some("lnaddress"));
        let first = &block.recipients[0].value;
        assert_eq!(first.recipient_type.as_deref(), Some("lnaddress"));
        assert_eq!(first.address.as_deref(), Some("b"));
        assert_eq!(first.custom_key, None);
        assert_eq!(first.custom_value, None);
        assert_eq!(first.name.as_deref(), Some("name a"));
        assert_eq!(first.split.as_deref(), Some("30"));
        assert_eq!(first.fee.as_deref(), Some("false"));
        // A second run has no node recipient of the wallet.
        let cause = apply(&mut feed, &wallet, &operation);
        assert_eq!(
            cause,
            Outcome::NotChanged {
                cause: Cause::NoNodeRecipient,
                parts: Vec::new()
            }
        );
    }

    #[test]
    fn a_block_with_method_lnaddress_keeps_its_method() {
        let mut feed = Feed {
            values: vec![block(vec![recipient("a", "100")])],
            ..Feed::default()
        };
        feed.values[0].value.method = Some("lnaddress".into());
        let operation = RecipientOperation::UseLnaddress {
            address: "x@y.z".into(),
        };
        assert!(apply(&mut feed, &wallet("a"), &operation).is_changed());
        assert_eq!(feed.values[0].value.method.as_deref(), Some("lnaddress"));
    }

    fn person(name: &str, npub: &str) -> Entry<Person> {
        Entry::new(Person {
            name: name.into(),
            npub: (!npub.is_empty()).then(|| npub.to_owned()),
            ..Person::default()
        })
    }

    fn credits_of(name: &str) -> CreditMatch {
        CreditMatch {
            identities: vec![Identity::of(name, "").unwrap().key()],
            npubs: Vec::new(),
        }
    }

    fn names(persons: &[Entry<Person>]) -> Vec<&str> {
        persons.iter().map(|e| e.value.name.as_str()).collect()
    }

    fn use_address(address: &str, recipient_type: &str) -> RecipientOperation {
        RecipientOperation::UseAddress {
            address: address.into(),
            custom_key: None,
            custom_value: None,
            recipient_type: recipient_type.into(),
        }
    }

    #[test]
    fn use_address_changes_each_wallet_member_and_merges_the_same_key() {
        let mut feed = Feed {
            values: vec![block(vec![
                recipient("a", "30"),
                recipient("a2", "20"),
                recipient("b", "50"),
            ])],
            ..Feed::default()
        };
        let before = feed.values[0].value.recipients[0].value.clone();
        let wallet = Wallet {
            key: key("a"),
            members: vec![key("a"), key("a2")],
        };
        let outcome = apply(&mut feed, &wallet, &use_address("new", "lnaddress"));
        assert!(outcome.is_changed());
        let block = &feed.values[0].value;
        assert_eq!(
            splits(&feed.values[0]),
            [pair("new", "50"), pair("b", "50")]
        );
        let first = &block.recipients[0].value;
        assert_eq!(first.name, before.name);
        assert_eq!(first.fee, before.fee);
        assert_eq!(first.recipient_type.as_deref(), Some("lnaddress"));
        assert_eq!(block.method.as_deref(), Some("lnaddress"));
    }

    #[test]
    fn use_address_keeps_name_split_and_fee_of_each_recipient() {
        let mut feed = feed();
        assert!(apply(&mut feed, &wallet("a"), &use_address("new", "node")).is_changed());
        let first = &feed.items[0].value.values[0].value.recipients[0].value;
        assert_eq!(first.address.as_deref(), Some("new"));
        assert_eq!(first.name.as_deref(), Some("name a"));
        assert_eq!(first.split.as_deref(), Some("80"));
    }

    #[test]
    fn use_address_does_not_merge_a_fee_recipient_with_a_plain_one() {
        let mut feed = Feed {
            values: vec![block(vec![
                recipient("a", "40"),
                fee("new", "10"),
                recipient("b", "50"),
            ])],
            ..Feed::default()
        };
        assert!(apply(&mut feed, &wallet("a"), &use_address("new", "node")).is_changed());
        assert_eq!(
            splits(&feed.values[0]),
            [pair("new", "40"), pair("new", "10"), pair("b", "50")]
        );
    }

    #[test]
    fn use_address_gives_the_causes_of_a_block_that_cannot_change() {
        let mut none = Feed {
            values: vec![block(vec![recipient("x", "100")])],
            ..Feed::default()
        };
        let outcome = apply(&mut none, &wallet("a"), &use_address("new", "node"));
        assert_eq!(outcome, Outcome::not_changed(Cause::NoRecipient));
        let mut same = Feed {
            values: vec![block(vec![recipient("new", "100")])],
            ..Feed::default()
        };
        let outcome = apply(&mut same, &wallet("new"), &use_address("new", "node"));
        assert_eq!(outcome, Outcome::not_changed(Cause::HasNewAddress));
    }

    #[test]
    fn rename_person_changes_only_the_selected_names() {
        let make = || {
            let mut feed = feed();
            feed.persons = vec![person("Ann", ""), person("Bob", "")];
            feed.items[0].value.persons = vec![person("ann", "")];
            feed
        };
        let rename = |payment, credit| RecipientOperation::RenamePerson {
            name: "Anna".into(),
            payment,
            credit,
            credits: credits_of("Ann"),
        };
        let mut feed = make();
        assert!(apply(&mut feed, &wallet("a"), &rename(true, false)).is_changed());
        assert_eq!(names(&feed.persons), ["Ann", "Bob"]);
        assert_eq!(
            feed.values[0].value.recipients[0].value.name.as_deref(),
            Some("Anna")
        );
        let mut feed = make();
        let outcome = apply(&mut feed, &wallet("a"), &rename(false, true));
        assert_eq!(
            outcome,
            Outcome::Changed {
                channel: true,
                items: 1,
                live_items: 0,
                parts: Vec::new()
            }
        );
        assert_eq!(names(&feed.persons), ["Anna", "Bob"]);
        assert_eq!(names(&feed.items[0].value.persons), ["Anna"]);
        assert_eq!(
            feed.values[0].value.recipients[0].value.name.as_deref(),
            Some("name a")
        );
        let mut feed = make();
        assert!(apply(&mut feed, &wallet("a"), &rename(true, true)).is_changed());
        assert_eq!(names(&feed.persons), ["Anna", "Bob"]);
        let mut empty = Feed::default();
        assert_eq!(
            apply(&mut empty, &wallet("a"), &rename(false, true)),
            Outcome::not_changed(Cause::NoCredit)
        );
    }

    fn add_all() -> RecipientOperation {
        RecipientOperation::AddToReleases {
            payee: Some(NewPayee {
                name: Some("Ann".into()),
                recipient_type: "node".into(),
                address: "n".into(),
                custom_key: None,
                custom_value: None,
                percent: 10,
            }),
            credit: Some(NewCredit {
                name: "Ann".into(),
                role: "vocals".into(),
                group: String::new(),
                img: String::new(),
                href: String::new(),
                npub: String::new(),
            }),
            support_link: Some(NewSupportLink {
                label: "Support".into(),
                url: "https://a.example/s".into(),
            }),
            credits: credits_of("Ann"),
        }
    }

    #[test]
    fn add_to_releases_adds_three_parts_and_then_gives_the_three_causes() {
        let mut feed = Feed {
            values: vec![block(vec![recipient("x", "100")])],
            persons: vec![person("Bob", "")],
            ..Feed::default()
        };
        let outcome = apply(&mut feed, &wallet("n"), &add_all());
        let Outcome::Changed {
            channel,
            items,
            parts,
            ..
        } = outcome
        else {
            panic!("the feed must change");
        };
        assert!(channel);
        assert_eq!(items, 0);
        assert_eq!(parts.len(), 3);
        assert!(parts.iter().all(|p| p.changed && p.cause.is_none()));
        assert_eq!(names(&feed.persons), ["Bob", "Ann"]);
        assert_eq!(feed.persons[1].value.img, None);
        assert_eq!(feed.persons[1].value.role.as_deref(), Some("vocals"));
        assert_eq!(feed.fundings.len(), 1);
        assert_eq!(splits(&feed.values[0]), [pair("x", "90"), pair("n", "10")]);
        let again = apply(&mut feed, &wallet("n"), &add_all());
        let Outcome::NotChanged { cause, parts } = again else {
            panic!("the feed must not change");
        };
        assert_eq!(cause, Cause::HasRecipient);
        let causes: Vec<_> = parts.iter().map(|p| p.cause.clone().unwrap()).collect();
        assert_eq!(
            causes,
            [Cause::HasRecipient, Cause::HasCredit, Cause::HasSupportLink]
        );
    }

    #[test]
    fn remove_person_removes_only_the_selected_items() {
        let make = || {
            let mut feed = Feed {
                values: vec![block(vec![
                    recipient("x", "50"),
                    recipient("y", "30"),
                    recipient("a", "20"),
                ])],
                persons: vec![person("Ann", ""), person("Bob", "")],
                ..Feed::default()
            };
            feed.items = vec![Entry::new(Item {
                persons: vec![person("Ann", "")],
                ..Item::default()
            })];
            feed
        };
        let remove = |payee, credit| RecipientOperation::RemovePerson {
            payee,
            credit,
            credits: credits_of("Ann"),
        };
        let mut feed = make();
        assert!(apply(&mut feed, &wallet("a"), &remove(true, false)).is_changed());
        assert_eq!(names(&feed.persons), ["Ann", "Bob"]);
        assert_eq!(splits(&feed.values[0]), [pair("x", "63"), pair("y", "37")]);
        let mut feed = make();
        assert!(apply(&mut feed, &wallet("a"), &remove(false, true)).is_changed());
        assert_eq!(names(&feed.persons), ["Bob"]);
        assert_eq!(names(&feed.items[0].value.persons), Vec::<&str>::new());
        assert_eq!(feed.values[0].value.recipients.len(), 3);
        let mut empty = Feed::default();
        assert_eq!(
            apply(&mut empty, &wallet("a"), &remove(false, true)),
            Outcome::not_changed(Cause::NoCredit)
        );
    }

    #[test]
    fn credit_match_uses_the_identity_or_the_npub() {
        let matcher = CreditMatch {
            identities: vec![Identity::of("Ann", "").unwrap().key()],
            npubs: vec!["npub1abc".into()],
        };
        assert!(matcher.matches(&person("  ANN ", "").value));
        assert!(matcher.matches(&person("Other", " NPUB1ABC ").value));
        assert!(!matcher.matches(&person("Bob", "").value));
    }

    #[test]
    fn an_outcome_from_before_the_parts_reads_with_an_empty_list() {
        let changed: Outcome = serde_json::from_str(
            r#"{"outcome":"changed","channel":true,"items":1,"live_items":0}"#,
        )
        .unwrap();
        assert_eq!(
            changed,
            Outcome::Changed {
                channel: true,
                items: 1,
                live_items: 0,
                parts: Vec::new()
            }
        );
        let kept: Outcome =
            serde_json::from_str(r#"{"outcome":"not_changed","cause":{"cause":"no_recipient"}}"#)
                .unwrap();
        assert_eq!(kept, Outcome::not_changed(Cause::NoRecipient));
        let json = serde_json::to_string(&kept).unwrap();
        assert!(!json.contains("parts"));
    }

    #[test]
    fn check_operation_refuses_an_operation_with_no_part() {
        let credits = CreditMatch::default();
        let none = [
            RecipientOperation::RenamePerson {
                name: "Ann".into(),
                payment: false,
                credit: false,
                credits: credits.clone(),
            },
            RecipientOperation::RemovePerson {
                payee: false,
                credit: false,
                credits: credits.clone(),
            },
            RecipientOperation::AddToReleases {
                payee: None,
                credit: None,
                support_link: None,
                credits: credits.clone(),
            },
            RecipientOperation::RenamePerson {
                name: " ".into(),
                payment: true,
                credit: false,
                credits,
            },
            use_address("", "node"),
            use_address("a", ""),
        ];
        for operation in &none {
            assert!(check_operation(operation).is_err(), "{operation:?}");
        }
        assert!(check_operation(&add_all()).is_ok());
        assert!(check_operation(&use_address("a", "node")).is_ok());
    }
}
