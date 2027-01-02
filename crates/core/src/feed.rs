//! Typed model of a music feed (ADR 0008, ADR 0012).
//!
//! [`Feed::read`] projects the modeled elements of a [`Document`] into typed
//! values. [`Feed::write`] puts the values back into the same document and
//! changes only the elements whose values changed. Each element that the
//! model does not cover stays in the document as the source wrote it.
//!
//! Attribute values are strings, as the source wrote them. A missing
//! attribute is `None`, so that a read and a write keep the difference
//! between a missing attribute and an empty one.

mod elements;
mod enclosures;
pub(crate) mod episode;
mod keys;
mod links;
pub mod podcast;
mod sync;
mod value;

use std::fmt;

pub use elements::{
    AtomLink, Block, ContentLink, Enclosure, Funding, Image, License, LiveValue, Locked, Owner,
    Person, Recipient, RemoteItem, RssImage, Season, Source, Transcript, Txt,
};
pub use enclosures::{AlternateEnclosure, lossless_pair};
pub use keys::BadKey;
pub(crate) use links::title_part;
pub use links::{BadAddress, UnknownAddressField, is_web_address, short_address_repair};
use sync::{Children, Modeled, Names, adopt_list, adopt_one, read_list, read_one, read_text};
pub use sync::{Entry, KeyError};
pub use value::{FeeReading, RecipientPlace, ValueBlock, ValueTimeSplit};

use crate::xml::{Document, Element, Node, Ns};
use musicindex_search::kind::ReleaseKind;

fn has_credit_identity(person: &Person) -> bool {
    !person.name.trim().is_empty()
        || person
            .npub
            .as_deref()
            .is_some_and(|npub| !npub.trim().is_empty())
}

fn writable_credits(persons: &[Entry<Person>]) -> Vec<Entry<Person>> {
    persons
        .iter()
        .filter(|entry| has_credit_identity(&entry.value))
        .cloned()
        .collect()
}

/// The text that Studio writes in the channel `generator` of a changed feed
/// (ADR 0265 item 2).
pub const GENERATOR: &str = concat!("Music Index Studio ", env!("CARGO_PKG_VERSION"));

/// The elements of `channel` that come after its other elements.
const CHANNEL_TAIL: &[(Ns, &str)] = &[(Ns::None, "item"), (Ns::Podcast, "liveItem")];

/// An error from [`Feed::read`] or [`Feed::write`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedError {
    message: &'static str,
}

impl fmt::Display for FeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message)
    }
}

impl std::error::Error for FeedError {}

const NO_CHANNEL: FeedError = FeedError {
    message: "the document has no rss/channel element",
};

/// A feed: the modeled content of its `channel`.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Feed {
    /// `title`.
    pub title: Option<String>,
    /// `description`.
    pub description: Option<String>,
    /// `link`.
    pub link: Option<String>,
    /// `language`.
    pub language: Option<String>,
    /// `managingEditor`, as the source wrote it (ADR 0318).
    #[serde(default)]
    pub managing_editor: Option<String>,
    /// `webMaster`, as the source wrote it (ADR 0318).
    #[serde(default)]
    pub web_master: Option<String>,
    /// The channel `pubDate`, as the source wrote it (ADR 0263 item 6).
    /// The release date of a playlist. See [`Feed::release_date`].
    #[serde(default)]
    pub pub_date: Option<String>,
    /// `lastBuildDate`, as the source wrote it (ADR 0127). Only the core sets
    /// it. The user cannot edit it.
    #[serde(default)]
    pub last_build_date: Option<String>,
    /// The channel `generator`, as the source wrote it (ADR 0265). Only the
    /// core sets it. The user cannot edit it. See [`GENERATOR`].
    #[serde(default)]
    pub generator: Option<String>,
    /// The channel `image` of RSS 2.0 (ADR 0060). The model has this tag and
    /// `itunes:image` as two fields. The pipeline keeps the form of the
    /// cover at the draft save (ADR 0065 item 6).
    pub rss_image: Option<RssImage>,
    /// `podcast:guid`. It does not change after the feed has one (ADR 0008).
    pub podcast_guid: Option<String>,
    /// `podcast:medium`, such as `music`, `publisher` or `musicL`.
    pub medium: Option<String>,
    /// `podcast:locked`.
    pub locked: Option<Locked>,
    /// `itunes:author`.
    pub author: Option<String>,
    /// `itunes:explicit`, as the source wrote it (ADR 0318).
    #[serde(default)]
    pub explicit: Option<String>,
    /// The channel `itunes:category` elements (ADR 0389).
    #[serde(default)]
    pub categories: Vec<Entry<podcast::Category>>,
    /// The channel `itunes:type` (ADR 0389).
    #[serde(default)]
    pub itunes_type: Option<String>,
    /// `itunes:owner` (ADR 0318).
    #[serde(default)]
    pub owner: Option<Owner>,
    /// `itunes:keywords`, as the source wrote it (ADR 0318).
    #[serde(default)]
    pub keywords: Option<String>,
    /// The `href` of `itunes:image`.
    pub image: Option<String>,
    /// `itunes:new-feed-url`: the new URL after a host move.
    pub new_feed_url: Option<String>,
    /// `itunes:block`, such as `Yes` (ADR 0063).
    pub itunes_block: Option<String>,
    /// The `podcast:block` elements (ADR 0063).
    pub blocks: Vec<Entry<Block>>,
    /// The `atom:link` elements. See [`Feed::self_url`].
    pub atom_links: Vec<Entry<AtomLink>>,
    /// The `podcast:image` elements.
    pub images: Vec<Entry<Image>>,
    /// The `podcast:person` elements.
    pub persons: Vec<Entry<Person>>,
    /// The `podcast:funding` elements.
    pub fundings: Vec<Entry<Funding>>,
    /// The `podcast:txt` elements.
    pub txts: Vec<Entry<Txt>>,
    /// `podcast:license`.
    pub license: Option<License>,
    /// `podcast:publisher`.
    pub publisher: Option<Publisher>,
    /// `podcast:podroll`.
    pub podroll: Option<Podroll>,
    /// The `podcast:remoteItem` elements of the channel. A publisher feed
    /// lists its albums here, and a musicL feed lists its tracks here.
    pub remote_items: Vec<Entry<RemoteItem>>,
    /// The `podcast:value` blocks of the channel.
    pub values: Vec<Entry<ValueBlock>>,
    /// The `item` elements.
    pub items: Vec<Entry<Item>>,
    /// The `podcast:liveItem` elements.
    pub live_items: Vec<Entry<LiveItem>>,
    /// The OP3 switch (ADR 0076). [`Feed::read`] computes it: true when the
    /// feed has one or more items and each enclosure has the OP3 prefix.
    /// [`Feed::write_hosted`] ignores it. The pipeline applies it at the
    /// draft save.
    #[serde(default)]
    pub op3: bool,
}

impl Feed {
    /// Read the modeled elements of the feed.
    ///
    /// # Errors
    ///
    /// Gives a [`FeedError`] when the document has no `rss/channel` element.
    pub fn read(doc: &Document) -> Result<Self, FeedError> {
        let channel = channel(doc.root()).ok_or(NO_CHANNEL)?;
        let mut feed = Self {
            title: read_text(channel, Ns::None, "title"),
            description: read_text(channel, Ns::None, "description"),
            link: read_text(channel, Ns::None, "link"),
            language: read_text(channel, Ns::None, "language"),
            managing_editor: read_text(channel, Ns::None, "managingEditor"),
            web_master: read_text(channel, Ns::None, "webMaster"),
            pub_date: read_text(channel, Ns::None, "pubDate"),
            last_build_date: read_text(channel, Ns::None, "lastBuildDate"),
            generator: read_text(channel, Ns::None, "generator"),
            rss_image: read_one(channel),
            podcast_guid: read_text(channel, Ns::Podcast, "guid"),
            medium: read_text(channel, Ns::Podcast, "medium"),
            locked: read_one(channel),
            author: read_text(channel, Ns::Itunes, "author"),
            explicit: read_text(channel, Ns::Itunes, "explicit"),
            categories: read_list(channel),
            itunes_type: read_text(channel, Ns::Itunes, "type"),
            owner: read_one(channel),
            keywords: read_text(channel, Ns::Itunes, "keywords"),
            image: read_href(channel, Ns::Itunes, "image"),
            new_feed_url: read_text(channel, Ns::Itunes, "new-feed-url"),
            itunes_block: read_text(channel, Ns::Itunes, "block"),
            blocks: read_list(channel),
            atom_links: read_list(channel),
            images: read_list(channel),
            persons: read_list(channel),
            fundings: read_list(channel),
            txts: read_list(channel),
            license: read_one(channel),
            publisher: read_one(channel),
            podroll: read_one(channel),
            remote_items: read_list(channel),
            values: read_list(channel),
            items: read_list(channel),
            live_items: read_list(channel),
            op3: false,
        };
        feed.op3 = !feed.items.is_empty()
            && feed.items.iter().all(|entry| {
                (entry.value.enclosure.as_ref())
                    .and_then(|e| e.url.as_deref())
                    .is_some_and(crate::media::has_op3_prefix)
            });
        Ok(feed)
    }

    /// The release date as an RFC 3339 time, or none (ADR 0263 item 6).
    /// An album gives its earliest item `pub_date_time`, compared as an
    /// instant. A playlist (`musicL`) gives its channel `pubDate`, read
    /// with the same parse (ADR 0093). Another medium gives none.
    #[must_use]
    pub fn release_date(&self) -> Option<String> {
        match self.medium.as_deref() {
            Some("music") => self
                .items
                .iter()
                .filter_map(|entry| entry.value.pub_date_time.as_deref())
                .filter_map(|text| {
                    crate::datetime::parse_rfc3339(text).map(|at| (at.seconds, text))
                })
                .min_by_key(|(at, _)| *at)
                .map(|(_, text)| text.to_owned()),
            Some("musicL") => self
                .pub_date
                .as_deref()
                .and_then(crate::datetime::parse_rfc2822)
                .map(crate::datetime::format_rfc3339),
            _ => None,
        }
    }

    /// Put the values into `doc` and change only what is different.
    ///
    /// # Errors
    ///
    /// Gives a [`FeedError`] when the document has no `rss/channel` element.
    pub fn write(&self, doc: &mut Document) -> Result<(), FeedError> {
        self.write_hosted(doc, None)
    }

    /// Put the values into `doc` and change only what is different.
    ///
    /// `hosted` is the hosted file of the draft, or none. A new direct
    /// child of the channel or of an item can go to its hosted position.
    /// This happens when `hosted` has an element of that type (ADR 0031).
    ///
    /// # Errors
    ///
    /// Gives a [`FeedError`] when the document has no `rss/channel` element.
    pub fn write_hosted(
        &self,
        doc: &mut Document,
        hosted: Option<&Document>,
    ) -> Result<(), FeedError> {
        let mut names = Names::new(doc.root(), hosted);
        let channel_hosted = names.hosted_channel();
        let channel = channel_mut(doc.root_mut()).ok_or(NO_CHANNEL)?;
        let mut c = Children::new(channel, CHANNEL_TAIL, &mut names, channel_hosted);
        c.text(Ns::None, "title", self.title.as_ref());
        c.text(Ns::None, "description", self.description.as_ref());
        // A new `link` goes directly after `title` (ADR 0031 item 7).
        c.text_after(Ns::None, "link", self.link.as_ref(), (Ns::None, "title"));
        c.text(Ns::None, "language", self.language.as_ref());
        c.text(Ns::None, "managingEditor", self.managing_editor.as_ref());
        c.text(Ns::None, "webMaster", self.web_master.as_ref());
        c.text(Ns::None, "pubDate", self.pub_date.as_ref());
        c.one(self.rss_image.as_ref());
        c.text(Ns::Podcast, "guid", self.podcast_guid.as_ref());
        c.text(Ns::Podcast, "medium", self.medium.as_ref());
        c.one(self.locked.as_ref());
        c.text(Ns::Itunes, "author", self.author.as_ref());
        c.text(Ns::Itunes, "explicit", self.explicit.as_ref());
        if self.categories.iter().filter_map(Entry::key).is_sorted() {
            c.ordered_list_before(
                &self.categories,
                CHANNEL_TAIL,
                hosted.and_then(|doc| self::channel(doc.root())),
            );
        } else {
            c.list(&self.categories);
        }
        c.text(Ns::Itunes, "type", self.itunes_type.as_ref());
        c.one(self.owner.as_ref());
        c.text(Ns::Itunes, "keywords", self.keywords.as_ref());
        c.href(Ns::Itunes, "image", self.image.as_ref());
        c.text_first(Ns::Itunes, "new-feed-url", self.new_feed_url.as_ref());
        c.text(Ns::Itunes, "block", self.itunes_block.as_ref());
        c.list(&self.blocks);
        c.list(&self.atom_links);
        c.list(&self.images);
        c.list(&writable_credits(&self.persons));
        c.list(&self.fundings);
        c.list(&self.txts);
        c.one(self.license.as_ref());
        c.one(self.publisher.as_ref());
        c.one(self.podroll.as_ref());
        c.list(&self.remote_items);
        c.list(&self.values);
        c.text(Ns::None, "generator", self.generator.as_ref());
        c.text(Ns::None, "lastBuildDate", self.last_build_date.as_ref());
        if crate::medium_problem::is_podcast(self.medium.as_deref())
            && self.items.iter().filter_map(Entry::key).is_sorted()
        {
            c.ordered_list_before(
                &self.items,
                &[(Ns::Podcast, "liveItem")],
                hosted.and_then(|doc| self::channel(doc.root())),
            );
        } else {
            c.list_before(&self.items, &[(Ns::Podcast, "liveItem")]);
        }
        c.list_before(&self.live_items, &[]);
        names.finish(doc.root_mut());
        Ok(())
    }

    /// Give each entry of the sent model the source element of the draft
    /// entry with the same key, so that the writer keeps its source bytes
    /// (ADR 0022 items 2 to 4).
    ///
    /// # Errors
    ///
    /// Gives a [`KeyError`] when a key is not in the draft, or when a key
    /// occurs two times in one list.
    pub fn adopt(&mut self, draft: &Feed) -> Result<(), KeyError> {
        adopt_list(&mut self.categories, Some(&draft.categories))?;
        adopt_list(&mut self.atom_links, Some(&draft.atom_links))?;
        adopt_list(&mut self.images, Some(&draft.images))?;
        adopt_list(&mut self.persons, Some(&draft.persons))?;
        adopt_list(&mut self.fundings, Some(&draft.fundings))?;
        adopt_list(&mut self.txts, Some(&draft.txts))?;
        adopt_list(&mut self.blocks, Some(&draft.blocks))?;
        adopt_one(self.publisher.as_mut(), draft.publisher.as_ref())?;
        adopt_one(self.podroll.as_mut(), draft.podroll.as_ref())?;
        adopt_list(&mut self.remote_items, Some(&draft.remote_items))?;
        adopt_list(&mut self.values, Some(&draft.values))?;
        adopt_list(&mut self.items, Some(&draft.items))?;
        adopt_list(&mut self.live_items, Some(&draft.live_items))
    }

    /// True when the feed asks apps not to list it: an `itunes:block` or a
    /// `podcast:block` with no `id` says `yes`, in any letter case
    /// (ADR 0063 item 2). A block for one platform does not count.
    #[must_use]
    pub fn hidden(&self) -> bool {
        let says_yes = |text: &str| text.trim().eq_ignore_ascii_case("yes");
        self.itunes_block.as_deref().is_some_and(says_yes)
            || self
                .blocks
                .iter()
                .any(|entry| entry.value.id.is_none() && says_yes(&entry.value.value))
    }

    /// Hide the feed from apps, or show it again (ADR 0063 items 3 and 4).
    /// To hide, `itunes:block` gets `Yes` and each `podcast:block` with no
    /// `id` gets `yes`. A feed with no such block gets a new one, last in
    /// the list, so that each block with an `id` keeps its position in the
    /// document (ADR 0012). To show, each of these tags that the feed has
    /// gets `No` or `no`, and no tag is added. A block with an `id` does not
    /// change.
    pub fn set_hidden(&mut self, hidden: bool) {
        if hidden {
            self.itunes_block = Some("Yes".to_owned());
            let mut found = false;
            for entry in &mut self.blocks {
                if entry.value.id.is_none() {
                    "yes".clone_into(&mut entry.value.value);
                    found = true;
                }
            }
            if !found {
                self.blocks.push(Entry::new(Block {
                    value: "yes".to_owned(),
                    id: None,
                }));
            }
        } else {
            if self.itunes_block.is_some() {
                self.itunes_block = Some("No".to_owned());
            }
            for entry in &mut self.blocks {
                if entry.value.id.is_none() {
                    "no".clone_into(&mut entry.value.value);
                }
            }
        }
    }

    /// Hide the feed from one platform, or show it again (ADR 0063 item 5).
    /// Each `podcast:block` with this `id` gets `yes` or `no`. Gives `false`,
    /// and changes nothing, when the feed has no block with this `id`.
    pub fn set_platform_hidden(&mut self, platform: &str, hidden: bool) -> bool {
        let mut found = false;
        for entry in &mut self.blocks {
            if entry.value.id.as_deref() == Some(platform) {
                (if hidden { "yes" } else { "no" }).clone_into(&mut entry.value.value);
                found = true;
            }
        }
        found
    }

    /// The feed URL that the feed gives for itself: the `href` of the first
    /// `atom:link` with `rel="self"`.
    #[must_use]
    pub fn self_url(&self) -> Option<&str> {
        self.atom_links
            .iter()
            .find(|l| l.rel.as_deref() == Some("self"))
            .and_then(|l| l.href.as_deref())
    }

    /// Set the `href` of the first `atom:link` with `rel="self"`. Gives
    /// `false`, and changes nothing, when the feed has no such link
    /// (ADR 0204 item 16).
    pub fn set_self_url(&mut self, url: &str) -> bool {
        let Some(link) = self
            .atom_links
            .iter_mut()
            .find(|l| l.value.rel.as_deref() == Some("self"))
        else {
            return false;
        };
        link.value.href = Some(url.to_owned());
        true
    }

    /// Each `podcast:valueRecipient` of each value block of the channel, of
    /// each item and of each live item (ADR 0207 item 4).
    ///
    /// The list does not have a recipient of a value time split. A
    /// recipient with no address, or with an address of only spaces, is not
    /// in the list.
    #[must_use]
    pub fn recipients(&self) -> Vec<&Recipient> {
        let mut found = Vec::new();
        for value in &self.values {
            push_recipients(&mut found, &value.recipients);
        }
        for item in &self.items {
            for value in &item.values {
                push_recipients(&mut found, &value.recipients);
            }
        }
        for live in &self.live_items {
            for value in &live.item.values {
                push_recipients(&mut found, &value.recipients);
            }
        }
        found
    }

    /// Each recipient of [`Feed::recipients`], with its place (ADR 0143).
    #[must_use]
    pub fn recipient_places(&self) -> Vec<(RecipientPlace, &Recipient)> {
        let mut found = Vec::new();
        push_placed_recipients(&mut found, &CreditPlace::Channel, &self.values);
        for (index, item) in self.items.iter().enumerate() {
            push_placed_recipients(&mut found, &item_place(item, index + 1), &item.values);
        }
        let offset = self.items.len();
        for (index, live) in self.live_items.iter().enumerate() {
            let place = item_place(&live.item, offset + index + 1);
            push_placed_recipients(&mut found, &place, &live.item.values);
        }
        found
    }

    /// Each `podcast:person` of the channel, of each item and of each live
    /// item, in that sequence, with the place of each credit (ADR 0203 item
    /// 10, ADR 0203 item 68).
    ///
    /// A person with no name and no `npub` is not in the list. A name of
    /// only spaces is no name.
    #[must_use]
    pub fn credit_places(&self) -> Vec<(CreditPlace, &Person)> {
        let channel = self
            .persons
            .iter()
            .map(|entry| (CreditPlace::Channel, &entry.value));
        let items = self
            .items
            .iter()
            .enumerate()
            .flat_map(|(index, item)| item_credits(item, index + 1));
        let offset = self.items.len();
        let live = self
            .live_items
            .iter()
            .enumerate()
            .flat_map(move |(index, live)| item_credits(&live.item, offset + index + 1));
        channel
            .chain(items)
            .chain(live)
            .filter(|(_, person)| has_credit_identity(person))
            .collect()
    }
}

/// Give the kind to show for a release (ADR 0256 item 11, musicindex ADR 0080
/// R-WORD-1). A kept kind wins. `None` gives the kind of the tracks.
#[must_use]
pub fn release_kind_shown(kept_kind: Option<&str>, track_count: usize) -> &'static str {
    release_kind_word(ReleaseKind::resolve(kept_kind, track_count))
}

/// Give the release kind when a stated or kept kind or a track count is known.
#[must_use]
pub fn known_release_kind(
    kept_kind: Option<&str>,
    track_count: Option<usize>,
) -> Option<&'static str> {
    resolve_known_release_kind(kept_kind, track_count).map(release_kind_word)
}

pub(crate) fn resolve_known_release_kind(
    kept_kind: Option<&str>,
    track_count: Option<usize>,
) -> Option<ReleaseKind> {
    if let Some(count) = track_count {
        return Some(ReleaseKind::resolve(kept_kind, count));
    }
    // A stated or kept kind gives the same result for different inferred kinds.
    let kind = ReleaseKind::resolve(kept_kind, 1);
    (kind == ReleaseKind::resolve(kept_kind, 2)).then_some(kind)
}

/// The word of a release kind in the collection and in the API.
pub(crate) const fn release_kind_word(kind: ReleaseKind) -> &'static str {
    match kind {
        ReleaseKind::Album => "album",
        ReleaseKind::Ep => "ep",
        ReleaseKind::Single => "single",
    }
}

/// The place of a credit in a feed (ADR 0203 item 68).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CreditPlace {
    /// The channel of the feed.
    Channel,
    /// An item, or a live item. A missing `guid` or `title` is empty text.
    Item {
        /// The text of `guid`, or empty text.
        guid: String,
        /// The text of `title`, or empty text.
        title: String,
        /// The 1-based number of the item in the items of the feed. A live
        /// item has the number after the last item, in the sequence of the
        /// live items, so each number is one time in a feed. A place from
        /// before ADR 0203 has no number.
        #[serde(default)]
        number: Option<u32>,
    },
}

/// The place of an item or live item, with its 1-based `number`.
fn item_place(item: &Item, number: usize) -> CreditPlace {
    CreditPlace::Item {
        guid: item.guid.clone().unwrap_or_default(),
        title: item.title.clone().unwrap_or_default(),
        number: u32::try_from(number).ok(),
    }
}

/// The split of each recipient of one value block in percent. The crate
/// `musicindex-value` gives the rule (musicindex ADR 0075 R-VALUE-4 and
/// R-VALUE-5). Each recipient gets its share in the total of all shares, fee
/// recipients included. A recipient with no `split` attribute has a share
/// that is not a number.
fn percentages(recipients: &[&Recipient]) -> Vec<Option<f64>> {
    let shares: Vec<Option<f64>> = recipients
        .iter()
        .map(|r| r.split.as_deref().and_then(musicindex_value::parse_share))
        .collect();
    musicindex_value::percentages(&shares)
}

/// Add each recipient of `values` with its place and its split (ADR 0143,
/// ADR 0203 item 62). The split counts each recipient of the block, also a
/// recipient with no address, as the editor does.
fn push_placed_recipients<'a>(
    found: &mut Vec<(RecipientPlace, &'a Recipient)>,
    place: &CreditPlace,
    values: &'a [Entry<ValueBlock>],
) {
    for value in values {
        let all: Vec<&Recipient> = value.recipients.iter().map(|e| &e.value).collect();
        let percent = percentages(&all);
        let mut list = Vec::new();
        push_recipients(&mut list, &value.recipients);
        for recipient in list {
            let at = all.iter().position(|r| std::ptr::eq(*r, recipient));
            found.push((
                RecipientPlace {
                    place: place.clone(),
                    percent: at.and_then(|i| percent[i]),
                },
                recipient,
            ));
        }
    }
}

fn item_credits(item: &Item, number: usize) -> Vec<(CreditPlace, &Person)> {
    let place = item_place(item, number);
    item.persons
        .iter()
        .map(|entry| (place.clone(), &entry.value))
        .collect()
}

/// Add each recipient of `entries` that has an address of one or more
/// characters that are not spaces.
fn push_recipients<'a>(found: &mut Vec<&'a Recipient>, entries: &'a [Entry<Recipient>]) {
    for entry in entries {
        let Some(address) = entry.value.address.as_deref() else {
            continue;
        };
        if address.trim().is_empty() {
            continue;
        }
        found.push(&entry.value);
    }
}

fn channel(root: &Element) -> Option<&Element> {
    root.is(Ns::None, "rss")
        .then(|| root.child(Ns::None, "channel"))
        .flatten()
}

fn channel_mut(root: &mut Element) -> Option<&mut Element> {
    if !root.is(Ns::None, "rss") {
        return None;
    }
    root.children_mut().iter_mut().find_map(|n| match n {
        Node::Element(e) if e.is(Ns::None, "channel") => Some(e),
        _ => None,
    })
}

fn read_href(parent: &Element, ns: Ns, local: &str) -> Option<String> {
    parent
        .child(ns, local)
        .and_then(|e| e.attribute("href"))
        .map(str::to_owned)
}

/// `podcast:publisher`: the link from a feed to its publisher feeds.
///
/// Podcast Namespace PR #793 lets a feed have more than one publisher, each
/// a `podcast:remoteItem` with `medium="publisher"` and a `rel` role set.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Publisher {
    /// The `podcast:remoteItem` elements.
    pub remote_items: Vec<Entry<RemoteItem>>,
}

impl Modeled for Publisher {
    const NS: Ns = Ns::Podcast;
    const NAME: &'static str = "publisher";

    fn read(element: &Element) -> Self {
        Self {
            remote_items: read_list(element),
        }
    }

    fn apply(&self, element: &mut Element, names: &mut Names) {
        Children::new(element, &[], names, None).list(&self.remote_items);
    }

    fn adopt(&mut self, draft: Option<&Self>) -> Result<(), KeyError> {
        adopt_list(
            &mut self.remote_items,
            draft.map(|d| d.remote_items.as_slice()),
        )
    }
}

/// `podcast:podroll`: feeds that the creator recommends.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Podroll {
    /// The `podcast:remoteItem` elements.
    pub remote_items: Vec<Entry<RemoteItem>>,
}

impl Modeled for Podroll {
    const NS: Ns = Ns::Podcast;
    const NAME: &'static str = "podroll";

    fn read(element: &Element) -> Self {
        Self {
            remote_items: read_list(element),
        }
    }

    fn apply(&self, element: &mut Element, names: &mut Names) {
        Children::new(element, &[], names, None).list(&self.remote_items);
    }

    fn adopt(&mut self, draft: Option<&Self>) -> Result<(), KeyError> {
        adopt_list(
            &mut self.remote_items,
            draft.map(|d| d.remote_items.as_slice()),
        )
    }
}

/// An `item`: a track or an episode.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Item {
    /// `title`.
    pub title: Option<String>,
    /// `description`.
    pub description: Option<String>,
    /// The text of `guid`. It does not change without a user action (ADR 0008).
    pub guid: Option<String>,
    /// `enclosure`.
    pub enclosure: Option<Enclosure>,
    /// The `podcast:alternateEnclosure` elements: other files of the media
    /// of the item, such as a lossless file next to an MP3 file
    /// (ADR 0033). A model with no such field also reads, as an empty list.
    #[serde(default)]
    pub alternate_enclosures: Vec<Entry<AlternateEnclosure>>,
    /// `pubDate`, as the source wrote it.
    pub pub_date: Option<String>,
    /// The `pubDate` as an RFC 3339 time with its own offset, or none when
    /// `pubDate` is not an RFC 2822 time (ADR 0093). [`Feed::read`] computes
    /// it. [`Feed::write_hosted`] ignores it. The pipeline writes `pubDate`
    /// from a changed value at the draft save.
    #[serde(default)]
    pub pub_date_time: Option<String>,
    /// `itunes:duration`, as the source wrote it.
    pub duration: Option<String>,
    /// The `itunes:duration` as a number of seconds, or none when the text
    /// is absent or [`crate::duration::parse_duration`] cannot read it
    /// (ADR 0094). [`Feed::read`] computes it. [`Feed::write_hosted`]
    /// ignores it. The pipeline writes `itunes:duration` from a changed
    /// value at the draft save.
    #[serde(default)]
    pub duration_seconds: Option<u64>,
    /// `itunes:explicit`, as the source wrote it (ADR 0318).
    #[serde(default)]
    pub explicit: Option<String>,
    /// `podcast:season` (ADR 0318).
    #[serde(default)]
    pub season: Option<Season>,
    /// The text of `podcast:episode`: the track number of an album track.
    /// The core sets it from the track sequence (ADR 0024).
    pub episode: Option<String>,
    /// The text of `itunes:episode`. The core sets it with `episode`
    /// (ADR 0079).
    #[serde(default)]
    pub itunes_episode: Option<String>,
    /// The text of `itunes:season`
    #[serde(default)]
    pub itunes_season: Option<String>,
    /// An editor value for the episode number. Empty text clears the number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub episode_number_edit: Option<String>,
    /// An editor value for the season number. Empty text clears the number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season_number_edit: Option<String>,
    /// The text of `itunes:episodeType`
    #[serde(default)]
    pub itunes_episode_type: Option<String>,
    /// The `href` of `itunes:image`.
    pub image: Option<String>,
    /// The `podcast:image` elements.
    pub images: Vec<Entry<Image>>,
    /// The `podcast:person` elements. They take the place of the channel
    /// persons for this item.
    pub persons: Vec<Entry<Person>>,
    /// The `podcast:funding` elements.
    pub fundings: Vec<Entry<Funding>>,
    /// The `podcast:transcript` elements.
    pub transcripts: Vec<Entry<Transcript>>,
    /// The `podcast:txt` elements.
    pub txts: Vec<Entry<Txt>>,
    /// `podcast:license`.
    pub license: Option<License>,
    /// The `podcast:value` blocks of the item. They take the place of the
    /// channel value blocks for this item.
    pub values: Vec<Entry<ValueBlock>>,
}

impl Item {
    fn read_fields(element: &Element) -> Self {
        let pub_date = read_text(element, Ns::None, "pubDate");
        let duration = read_text(element, Ns::Itunes, "duration");
        Self {
            title: read_text(element, Ns::None, "title"),
            description: read_text(element, Ns::None, "description"),
            guid: read_text(element, Ns::None, "guid"),
            enclosure: read_one(element),
            alternate_enclosures: read_list(element),
            pub_date: pub_date.clone(),
            pub_date_time: pub_date
                .as_deref()
                .and_then(crate::datetime::parse_rfc2822)
                .map(crate::datetime::format_rfc3339),
            duration_seconds: duration
                .as_deref()
                .and_then(crate::duration::parse_duration),
            duration,
            explicit: read_text(element, Ns::Itunes, "explicit"),
            season: read_one(element),
            episode: read_text(element, Ns::Podcast, "episode"),
            itunes_episode: read_text(element, Ns::Itunes, "episode"),
            itunes_season: read_text(element, Ns::Itunes, "season"),
            episode_number_edit: None,
            season_number_edit: None,
            itunes_episode_type: read_text(element, Ns::Itunes, "episodeType"),
            image: read_href(element, Ns::Itunes, "image"),
            images: read_list(element),
            persons: read_list(element),
            fundings: read_list(element),
            transcripts: read_list(element),
            txts: read_list(element),
            license: read_one(element),
            values: read_list(element),
        }
    }

    fn apply_fields(&self, element: &mut Element, names: &mut Names) {
        let had_guid = element.child(Ns::None, "guid").is_some();
        self.apply_children(element, names);
        // A new `guid` is a UUID, not a link. RSS 2.0 reads a `guid` without
        // `isPermaLink="false"` as a link. An existing `guid` keeps its bytes.
        if !had_guid && self.guid.is_some() {
            let guid = element.children_mut().iter_mut().find_map(|n| match n {
                Node::Element(e) if e.is(Ns::None, "guid") => Some(e),
                _ => None,
            });
            if let Some(guid) = guid {
                guid.set_attribute("isPermaLink", Some("false"));
            }
        }
    }

    fn apply_children(&self, element: &mut Element, names: &mut Names) {
        // The hosted parent of the item is the item of the hosted file with
        // the same GUID. A new item uses the last hosted item as its model
        // (ADR 0031 item 2).
        let hosted = names.hosted_item(self.guid.as_deref());
        let mut c = Children::new(element, &[], names, hosted);
        c.text(Ns::None, "title", self.title.as_ref());
        c.text(Ns::None, "description", self.description.as_ref());
        c.text(Ns::None, "guid", self.guid.as_ref());
        c.one(self.enclosure.as_ref());
        c.text(Ns::None, "pubDate", self.pub_date.as_ref());
        c.text(Ns::Itunes, "duration", self.duration.as_ref());
        c.text(Ns::Itunes, "explicit", self.explicit.as_ref());
        c.one(self.season.as_ref());
        c.text(Ns::Itunes, "season", self.itunes_season.as_ref());
        c.text(Ns::Podcast, "episode", self.episode.as_ref());
        c.text(Ns::Itunes, "episode", self.itunes_episode.as_ref());
        c.text(Ns::Itunes, "episodeType", self.itunes_episode_type.as_ref());
        c.href(Ns::Itunes, "image", self.image.as_ref());
        c.list(&self.images);
        c.list(&writable_credits(&self.persons));
        c.list(&self.fundings);
        c.list(&self.transcripts);
        c.list(&self.txts);
        c.one(self.license.as_ref());
        c.list(&self.values);
        // A new alternate enclosure with no hosted position goes directly
        // after the enclosure (ADR 0031, ADR 0033 item 6). It is the last
        // write, because a new item takes the sequence of the last hosted
        // item: an element of that sequence, such as `itunes:duration`,
        // goes directly after the enclosure too.
        c.list_after(&self.alternate_enclosures, &[(Ns::None, "enclosure")]);
    }

    /// Restore source elements within an episode.
    pub(crate) fn restore_lists(&mut self, source: &Self) {
        use sync::restore_list;

        restore_list(&mut self.alternate_enclosures, &source.alternate_enclosures);
        restore_list(&mut self.images, &source.images);
        restore_list(&mut self.persons, &source.persons);
        restore_list(&mut self.fundings, &source.fundings);
        restore_list(&mut self.transcripts, &source.transcripts);
        restore_list(&mut self.txts, &source.txts);
        let (open, free) = restore_list(&mut self.values, &source.values);
        for &index in &open {
            let block = &self.values[index];
            let same_payment = |old: &&Entry<ValueBlock>| {
                old.value_type == block.value_type && old.method == block.method
            };
            let mut matches = free.iter().copied().filter(same_payment);
            if let Some(old) = matches.next()
                && matches.next().is_none()
                && open
                    .iter()
                    .map(|&index| &self.values[index])
                    .filter(same_payment)
                    .count()
                    == 1
            {
                let block = &mut self.values[index];
                block.restore_origin(old);
                restore_list(&mut block.recipients, &old.recipients);
                restore_list(&mut block.time_splits, &old.time_splits);
            }
        }
    }

    fn adopt_fields(&mut self, draft: Option<&Self>) -> Result<(), KeyError> {
        adopt_list(&mut self.images, draft.map(|d| d.images.as_slice()))?;
        adopt_list(&mut self.persons, draft.map(|d| d.persons.as_slice()))?;
        adopt_list(&mut self.fundings, draft.map(|d| d.fundings.as_slice()))?;
        adopt_list(
            &mut self.transcripts,
            draft.map(|d| d.transcripts.as_slice()),
        )?;
        adopt_list(&mut self.txts, draft.map(|d| d.txts.as_slice()))?;
        adopt_list(
            &mut self.alternate_enclosures,
            draft.map(|d| d.alternate_enclosures.as_slice()),
        )?;
        adopt_list(&mut self.values, draft.map(|d| d.values.as_slice()))
    }
}

impl Modeled for Item {
    const NS: Ns = Ns::None;
    const NAME: &'static str = "item";

    fn read(element: &Element) -> Self {
        Self::read_fields(element)
    }

    fn apply(&self, element: &mut Element, names: &mut Names) {
        self.apply_fields(element, names);
    }

    fn adopt(&mut self, draft: Option<&Self>) -> Result<(), KeyError> {
        self.adopt_fields(draft)
    }
}

/// `podcast:liveItem`: a live or scheduled show.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct LiveItem {
    /// `status`: `pending`, `live` or `ended`.
    pub status: Option<String>,
    /// `start`, as an ISO 8601 time.
    pub start: Option<String>,
    /// `end`, as an ISO 8601 time.
    pub end: Option<String>,
    /// The elements that a live item has in common with an item.
    pub item: Item,
    /// `podcast:liveValue`.
    #[serde(
        default,
        alias = "live_value",
        deserialize_with = "read_live_values_json"
    )]
    pub live_values: Vec<Entry<LiveValue>>,
    /// The `podcast:contentLink` elements.
    pub content_links: Vec<Entry<ContentLink>>,
}

fn read_live_values_json<'de, D>(deserializer: D) -> Result<Vec<Entry<LiveValue>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum Stored {
        List(Vec<Entry<LiveValue>>),
        One(Option<LiveValue>),
    }
    Ok(
        match <Stored as serde::Deserialize>::deserialize(deserializer)? {
            Stored::List(values) => values,
            Stored::One(value) => value.into_iter().map(Entry::new).collect(),
        },
    )
}

impl Modeled for LiveItem {
    const NS: Ns = Ns::Podcast;
    const NAME: &'static str = "liveItem";

    fn read(element: &Element) -> Self {
        Self {
            status: element.attribute("status").map(str::to_owned),
            start: element.attribute("start").map(str::to_owned),
            end: element.attribute("end").map(str::to_owned),
            item: Item::read_fields(element),
            live_values: read_list(element),
            content_links: read_list(element),
        }
    }

    fn apply(&self, element: &mut Element, names: &mut Names) {
        element.set_attribute("status", self.status.as_deref());
        element.set_attribute("start", self.start.as_deref());
        element.set_attribute("end", self.end.as_deref());
        self.item.apply_fields(element, names);
        // A new element goes at the end of the live item, or at its hosted
        // position, as the elements of an item do.
        let hosted = names.hosted_item(self.item.guid.as_deref());
        let mut c = Children::new(element, &[], names, hosted);
        let mut values = self.live_values.clone();
        values.sort_by_key(|entry| match entry.protocol.as_deref() {
            Some("socket.io") => 0,
            Some("musicindex") => 1,
            _ => 2,
        });
        c.list(&values);
        c.list(&self.content_links);
    }

    fn adopt(&mut self, draft: Option<&Self>) -> Result<(), KeyError> {
        self.item.adopt_fields(draft.map(|d| &d.item))?;
        adopt_list(
            &mut self.live_values,
            draft.map(|d| d.live_values.as_slice()),
        )?;
        adopt_list(
            &mut self.content_links,
            draft.map(|d| d.content_links.as_slice()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_kind_comes_from_kept_value_or_track_count() {
        for (count, expected) in [
            (0, "album"),
            (1, "single"),
            (2, "album"),
            (5, "album"),
            (12, "album"),
        ] {
            assert_eq!(
                release_kind_shown(None, count),
                expected,
                "musicindex ADR 0080 R-WORD-1 item 1: one track gives a single, and each \
                 other count gives an album ({count} tracks). Fix `release_kind_shown`."
            );
        }
        assert_eq!(release_kind_shown(Some("single"), 4), "single");
        assert_eq!(release_kind_shown(Some("ep"), 1), "ep");
        assert_eq!(release_kind_shown(Some("album"), 1), "album");
    }

    fn dated(medium: &str, channel_date: Option<&str>, item_dates: &[&str]) -> Feed {
        let channel_date =
            channel_date.map_or_else(String::new, |d| format!("<pubDate>{d}</pubDate>"));
        let mut items = String::new();
        for d in item_dates {
            items += "<item><pubDate>";
            items += d;
            items += "</pubDate></item>";
        }
        let xml = format!(
            "<rss version=\"2.0\" xmlns:podcast=\"https://podcastindex.org/namespace/1.0\">\
             <channel><podcast:medium>{medium}</podcast:medium>{channel_date}{items}</channel></rss>"
        );
        Feed::read(&Document::parse(&xml).unwrap()).unwrap()
    }

    #[test]
    fn release_date_of_an_album_is_the_earliest_instant() {
        // ADR 0263 item 6: compare the instant, not the text. Fix: use `pub_date_time`.
        let feed = dated(
            "music",
            None,
            &[
                "Fri, 30 Oct 2026 00:30:00 +0100",
                "Thu, 29 Oct 2026 23:00:00 +0000",
            ],
        );
        // The first date is 2026-10-29T23:30Z. The second is earlier.
        assert_eq!(
            feed.release_date().as_deref(),
            Some("2026-10-29T23:00:00+00:00"),
            "ADR 0263 item 6: an album gives its earliest item date as an instant."
        );
    }

    #[test]
    fn release_date_of_a_playlist_is_the_channel_pub_date() {
        let feed = dated("musicL", Some("Fri, 30 Oct 2026 20:00:00 +0100"), &[]);
        assert_eq!(
            feed.release_date().as_deref(),
            Some("2026-10-30T20:00:00+01:00"),
            "ADR 0263 item 6: a playlist gives its channel pubDate. Read it with parse_rfc2822."
        );
    }

    #[test]
    fn release_date_is_none_when_no_date_can_be_read() {
        assert_eq!(dated("music", None, &["yesterday"]).release_date(), None);
        assert_eq!(dated("musicL", Some("soon"), &[]).release_date(), None);
        assert_eq!(dated("musicL", None, &[]).release_date(), None);
    }

    #[test]
    fn the_channel_pub_date_is_read_and_written() {
        let feed = dated("musicL", Some("Fri, 30 Oct 2026 20:00:00 +0100"), &[]);
        assert_eq!(
            feed.pub_date.as_deref(),
            Some("Fri, 30 Oct 2026 20:00:00 +0100")
        );
        let mut doc =
            Document::parse("<rss version=\"2.0\"><channel><title>T</title></channel></rss>")
                .unwrap();
        feed.write(&mut doc).unwrap();
        let again = Feed::read(&doc).unwrap();
        assert_eq!(
            again.pub_date, feed.pub_date,
            "ADR 0263 item 6: Feed::write writes pubDate."
        );
    }

    fn read_dates(dates: [&str; 2]) -> Feed {
        let xml = format!(
            "<rss version=\"2.0\"><channel><item><pubDate>{}</pubDate></item>\
             <item><pubDate>{}</pubDate></item></channel></rss>",
            dates[0], dates[1]
        );
        Feed::read(&Document::parse(&xml).unwrap()).unwrap()
    }

    #[test]
    fn a_restored_time_split_keeps_its_nested_split_without_the_count() {
        let source = "<rss xmlns:podcast='https://podcastindex.org/namespace/1.0'><channel><item><guid>g</guid><podcast:value><podcast:valueTimeSplit startTime='1'><podcast:valueTimeSplit startTime='2'/></podcast:valueTimeSplit></podcast:value></item></channel></rss>";
        let feed = Feed::read(&Document::parse(source).unwrap()).unwrap();
        let old = &feed.items[0];
        assert_eq!(old.values[0].time_splits[0].nested_time_splits, 1);
        // A page from before the count sends the item with no count and no key.
        let mut sent = serde_json::to_value(&old.value).unwrap();
        crate::review::strip_keys(&mut sent);
        let split = &sent["values"][0]["time_splits"][0];
        assert!(split.get("nested_time_splits").is_none());
        let mut item: Item = serde_json::from_value(sent).unwrap();
        item.restore_lists(&old.value);
        assert_eq!(item.values[0].time_splits[0].nested_time_splits, 1);
        assert_eq!(item.values[0].key(), old.values[0].key());
    }

    #[test]
    fn pub_date_time_is_the_rfc_3339_form_of_pub_date_or_none() {
        let feed = read_dates(["Fri, 6 Feb 2026 09:54:10 +0000", "yesterday"]);
        assert_eq!(
            feed.items[0].pub_date_time.as_deref(),
            Some("2026-02-06T09:54:10+00:00")
        );
        assert_eq!(feed.items[1].pub_date_time, None);
        assert_eq!(feed.items[1].pub_date.as_deref(), Some("yesterday"));
    }

    fn recipient(address: &str) -> Entry<Recipient> {
        Entry::new(Recipient {
            address: Some(address.to_owned()),
            ..Recipient::default()
        })
    }

    #[test]
    fn recipients_come_from_the_channel_items_and_live_items_but_not_a_time_split() {
        let feed = Feed {
            values: vec![Entry::new(ValueBlock {
                recipients: vec![recipient("channel"), recipient(""), recipient("  ")],
                time_splits: vec![Entry::new(ValueTimeSplit {
                    recipients: vec![recipient("split")],
                    ..ValueTimeSplit::default()
                })],
                ..ValueBlock::default()
            })],
            items: vec![Entry::new(Item {
                values: vec![Entry::new(ValueBlock {
                    recipients: vec![recipient("item")],
                    ..ValueBlock::default()
                })],
                ..Item::default()
            })],
            live_items: vec![Entry::new(LiveItem {
                item: Item {
                    values: vec![Entry::new(ValueBlock {
                        recipients: vec![recipient("live")],
                        ..ValueBlock::default()
                    })],
                    ..Item::default()
                },
                ..LiveItem::default()
            })],
            ..Feed::default()
        };
        let addresses: Vec<_> = feed
            .recipients()
            .into_iter()
            .map(|r| r.address.as_deref().unwrap())
            .collect();
        assert_eq!(addresses, ["channel", "item", "live"]);
    }

    const PERSON_LINK_XML: &str = r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel>
  <podcast:person feedGuid='ann-guid' feedUrl="https://example.org/me?a=1&amp;b=2">Ann</podcast:person>
  <podcast:remoteItem feedGuid="release-guid" role="singer" group="music"/>
</channel></rss>"#;

    #[test]
    fn person_and_remote_item_attributes_survive_a_byte_identical_round_trip() {
        let mut doc = Document::parse(PERSON_LINK_XML).unwrap();
        let feed = Feed::read(&doc).unwrap();
        let person = &feed.persons[0].value;
        assert_eq!(person.feed_guid.as_deref(), Some("ann-guid"));
        assert_eq!(
            person.feed_url.as_deref(),
            Some("https://example.org/me?a=1&b=2")
        );
        let link = &feed.remote_items[0].value;
        assert_eq!(link.role.as_deref(), Some("singer"));
        assert_eq!(link.group.as_deref(), Some("music"));
        feed.write(&mut doc).unwrap();
        assert_eq!(doc.write(), PERSON_LINK_XML);
    }

    #[test]
    fn a_feed_without_person_link_attributes_has_a_byte_identical_round_trip() {
        let xml = r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel>
  <podcast:person>Ann</podcast:person>
  <podcast:remoteItem feedGuid="release-guid"/>
</channel></rss>"#;
        let mut doc = Document::parse(xml).unwrap();
        Feed::read(&doc).unwrap().write(&mut doc).unwrap();
        assert_eq!(doc.write(), xml);
    }

    #[test]
    fn renaming_a_credit_keeps_its_feed_guid_and_address_bytes() {
        let mut doc = Document::parse(PERSON_LINK_XML).unwrap();
        let mut feed = Feed::read(&doc).unwrap();
        feed.persons[0].value.name = "Anne".into();
        feed.write(&mut doc).unwrap();
        assert_eq!(doc.write(), PERSON_LINK_XML.replace(">Ann<", ">Anne<"));
    }

    #[test]
    fn credits_come_from_the_channel_items_and_live_items_but_not_an_empty_person() {
        let person = |name: &str, npub: Option<&str>| {
            Entry::new(Person {
                name: name.to_owned(),
                npub: npub.map(str::to_owned),
                ..Person::default()
            })
        };
        let feed = Feed {
            persons: vec![person("Channel", None), person("  ", None)],
            items: vec![Entry::new(Item {
                persons: vec![person("", Some("npub1item")), person("", None)],
                ..Item::default()
            })],
            live_items: vec![Entry::new(LiveItem {
                item: Item {
                    persons: vec![person("Live", None)],
                    ..Item::default()
                },
                ..LiveItem::default()
            })],
            ..Feed::default()
        };
        let names: Vec<_> = feed
            .credit_places()
            .into_iter()
            .map(|(_, p)| p.name.as_str())
            .collect();
        assert_eq!(names, ["Channel", "", "Live"]);
    }

    fn block(recipients: &[(&str, Option<&str>, Option<&str>)]) -> Entry<ValueBlock> {
        Entry::new(ValueBlock {
            recipients: recipients
                .iter()
                .map(|(address, split, fee)| {
                    Entry::new(Recipient {
                        address: Some((*address).to_owned()),
                        split: split.map(str::to_owned),
                        fee: fee.map(str::to_owned),
                        ..Recipient::default()
                    })
                })
                .collect(),
            ..ValueBlock::default()
        })
    }

    #[test]
    fn each_item_place_has_its_one_based_number_and_the_channel_has_none() {
        let item = |title: &str| {
            Entry::new(Item {
                title: Some(title.to_owned()),
                values: vec![block(&[("a", Some("1"), None)])],
                ..Item::default()
            })
        };
        let feed = Feed {
            values: vec![block(&[("a", Some("1"), None)])],
            items: vec![item("One"), item("Two")],
            live_items: vec![Entry::new(LiveItem {
                item: Item {
                    title: Some("Live".to_owned()),
                    values: vec![block(&[("a", Some("1"), None)])],
                    ..Item::default()
                },
                ..LiveItem::default()
            })],
            ..Feed::default()
        };
        let numbers: Vec<_> = feed
            .recipient_places()
            .into_iter()
            .map(|(p, _)| match p.place {
                CreditPlace::Channel => None,
                CreditPlace::Item { number, .. } => number,
            })
            .collect();
        // ADR 0203: a live item has the number after the last item.
        assert_eq!(numbers, [None, Some(1), Some(2), Some(3)]);
    }

    #[test]
    fn the_percent_of_a_recipient_follows_the_share_bar() {
        let feed = Feed {
            values: vec![block(&[
                ("plain-a", Some("3"), None),
                ("plain-b", Some("1"), None),
                ("fee", Some("4"), Some("true")),
                ("bad", Some("x"), None),
                ("none", None, None),
            ])],
            ..Feed::default()
        };
        let percent: Vec<_> = feed
            .recipient_places()
            .into_iter()
            .map(|(p, _)| p.percent)
            .collect();
        // musicindex ADR 0075 R-VALUE-5: each share in the total of all
        // shares, the fee included.
        assert_eq!(
            percent,
            [Some(37.5), Some(12.5), Some(50.0), None, None],
            "ADR 0203 item 62"
        );
    }
}
