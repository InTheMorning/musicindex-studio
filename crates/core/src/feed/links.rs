//! The address fields of a feed and the address rule (ADR 0023).

use musicindex_language::Language;
use serde::Serialize;

use super::Feed;
use crate::text::{self, Value};

// Use the same link sequence for a search and a correction.
macro_rules! feed_links {
    ($feed:ident, $publisher:ident, $iter:ident, [$($m:tt)*]) => {{
        let links = $feed.remote_items.$iter()
            .chain($feed.podroll.$iter().flat_map(|links| links.remote_items.$iter()))
            .chain($feed.publisher.$iter()
                .filter(move |_| $publisher)
                .flat_map(|links| links.remote_items.$iter()))
            .map(|entry| (&$($m)* entry.value.feed_guid, &$($m)* entry.value.feed_url));
        let credits = $feed.persons.$iter()
            .chain($feed.items.$iter().flat_map(|entry| entry.value.persons.$iter()))
            .chain($feed.live_items.$iter().flat_map(|entry| entry.value.item.persons.$iter()))
            .map(|entry| (&$($m)* entry.value.feed_guid, &$($m)* entry.value.feed_url));
        links.chain(credits)
    }};
}

impl Feed {
    /// Give the GUID and address of each link to a different feed.
    pub(crate) fn feed_links(
        &self,
        publisher: bool,
    ) -> impl Iterator<Item = (Option<&str>, Option<&str>)> {
        feed_links!(self, publisher, iter, []).map(|(guid, url)| (guid.as_deref(), url.as_deref()))
    }

    /// Give the GUID and address fields of each link to a different feed.
    pub(crate) fn feed_links_mut(
        &mut self,
        publisher: bool,
    ) -> impl Iterator<Item = (&mut Option<String>, &mut Option<String>)> {
        feed_links!(self, publisher, iter_mut, [mut])
    }
}

/// An address field that is not a correct web address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BadAddress {
    /// The path of the field in the JSON model, such as
    /// `items/2/enclosure/url`.
    pub field: String,
    /// The place of the field in words for the user, such as
    /// `Credit · The Doerfels · Information address` (ADR 0245 item 3).
    pub place: String,
    /// The place of the support link without its field, such as
    /// `Track 1 · Neon Diner · Support link`. Only
    /// [`Feed::empty_support_addresses`] gives it.
    #[serde(skip)]
    pub link_place: Option<String>,
    /// The value of the field.
    pub value: String,
}

/// True when `text` is a correct web address: it starts with `http://` or
/// `https://`, has a host name, and contains no space (ADR 0023 item 2).
#[must_use]
pub fn is_web_address(text: &str) -> bool {
    if text.chars().any(char::is_whitespace) {
        return false;
    }
    let lower = text.to_ascii_lowercase();
    let Some(rest) = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
    else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    !host.is_empty()
}

/// Walk each address field of a feed with its model path and its place
/// (ADR 0023 item 1, ADR 0245 item 3). The macro gives one walk for a read
/// and for a change, so [`Feed::bad_addresses`] and
/// [`Feed::set_address`] cannot disagree (ADR 0245 item 2).
///
/// `$visit` is a closure that gets the path, the place and the field. `$iter`
/// is `iter` or `iter_mut`. `$m` is empty or `mut`.
macro_rules! walk_feed {
    ($visit:ident, $feed:expr, $iter:ident, [$($m:tt)*]) => {{
        let feed = $feed;
        let at = |field| Place {
            holder: Holder::Feed,
            field,
        };
        $visit("link", &at(AddressField::Website), &$($m)* feed.link);
        $visit("image", &at(AddressField::Cover), &$($m)* feed.image);
        if let Some(image) = &$($m)* feed.rss_image {
            $visit("rss_image/url", &at(AddressField::Cover), &$($m)* image.url);
        }
        for (i, image) in feed.images.$iter().enumerate() {
            $visit(
                &format!("images/{i}/href"),
                &at(AddressField::Artwork),
                &$($m)* image.value.href,
            );
        }
        for (i, person) in feed.persons.$iter().enumerate() {
            let name = &person.value.name;
            $visit(
                &format!("persons/{i}/img"),
                &at(AddressField::CreditPicture(name)),
                &$($m)* person.value.img,
            );
            $visit(
                &format!("persons/{i}/href"),
                &at(AddressField::CreditInformation(name)),
                &$($m)* person.value.href,
            );
        }
        for (i, funding) in feed.fundings.$iter().enumerate() {
            $visit(
                &format!("fundings/{i}/url"),
                &at(AddressField::Support),
                &$($m)* funding.value.url,
            );
        }
        if let Some(license) = &$($m)* feed.license {
            $visit("license/url", &at(AddressField::License), &$($m)* license.url);
        }
        let episode = crate::medium_problem::is_podcast(feed.medium.as_deref());
        for (i, entry) in feed.items.$iter().enumerate() {
            let path = format!("items/{i}/");
            walk_item!($visit, &$($m)* entry.value, $iter, [$($m)*], &path, Some(i + 1), episode);
        }
        // A live item has the same address fields as an item, and its
        // content links (ADR 0023 item 1, ADR 0303 item 38).
        for (i, live) in feed.live_items.$iter().enumerate() {
            let path = format!("live_items/{i}/");
            walk_item!(
                $visit,
                &$($m)* live.value.item,
                $iter,
                [$($m)*],
                &format!("{path}item/"),
                None::<usize>,
                false
            );
            let holder = Holder::LiveItem(live.value.item.title.as_deref());
            for (j, link) in live.value.content_links.$iter().enumerate() {
                $visit(
                    &format!("{path}content_links/{j}/href"),
                    &Place {
                        holder,
                        field: AddressField::Link,
                    },
                    &$($m)* link.value.href,
                );
            }
        }
    }};
}

/// Walk the address fields of one item (ADR 0245 item 3). `$number` is the
/// position of a track from 1, and `None` for a live item.
macro_rules! walk_item {
    ($visit:ident, $item:expr, $iter:ident, [$($m:tt)*], $path:expr, $number:expr, $episode:expr) => {{
        let item = $item;
        let path: &str = $path;
        let holder = Holder::of_item($number, item.title.as_deref(), $episode);
        let at = |field| Place { holder, field };
        if let Some(enclosure) = &$($m)* item.enclosure {
            $visit(
                &format!("{path}enclosure/url"),
                &at(AddressField::Audio),
                &$($m)* enclosure.url,
            );
        }
        $visit(&format!("{path}image"), &at(AddressField::ItemImage), &$($m)* item.image);
        for (i, image) in item.images.$iter().enumerate() {
            $visit(
                &format!("{path}images/{i}/href"),
                &at(AddressField::Artwork),
                &$($m)* image.value.href,
            );
        }
        for (i, person) in item.persons.$iter().enumerate() {
            let name = &person.value.name;
            $visit(
                &format!("{path}persons/{i}/img"),
                &at(AddressField::CreditPicture(name)),
                &$($m)* person.value.img,
            );
            $visit(
                &format!("{path}persons/{i}/href"),
                &at(AddressField::CreditInformation(name)),
                &$($m)* person.value.href,
            );
        }
        for (i, funding) in item.fundings.$iter().enumerate() {
            $visit(
                &format!("{path}fundings/{i}/url"),
                &at(AddressField::Support),
                &$($m)* funding.value.url,
            );
        }
        for (i, transcript) in item.transcripts.$iter().enumerate() {
            $visit(
                &format!("{path}transcripts/{i}/url"),
                &at(AddressField::Lyrics),
                &$($m)* transcript.value.url,
            );
        }
        if let Some(license) = &$($m)* item.license {
            $visit(
                &format!("{path}license/url"),
                &at(AddressField::License),
                &$($m)* license.url,
            );
        }
    }};
}

/// The part of the feed that holds a field.
#[derive(Clone, Copy)]
pub(super) enum Holder<'a> {
    /// The feed itself.
    Feed,
    /// A track, with its position from 1 and its title.
    Track(usize, Option<&'a str>),
    /// An episode, with its title.
    Episode(Option<&'a str>),
    /// A live item, with its title.
    LiveItem(Option<&'a str>),
}

impl<'a> Holder<'a> {
    /// A track with the position `number`, or a live item without one.
    pub(super) fn of_item(number: Option<usize>, title: Option<&'a str>, episode: bool) -> Self {
        match number {
            Some(_) if episode => Self::Episode(title),
            Some(number) => Self::Track(number, title),
            None => Self::LiveItem(title),
        }
    }

    fn item_kind(self) -> &'static str {
        if matches!(self, Self::Episode(..)) {
            "episode"
        } else {
            "track"
        }
    }

    /// The place of the words `field` in this part of the feed (ADR 0245
    /// item 3).
    pub(super) fn place(self, language: Language, field: &str) -> String {
        let head = match self {
            Self::Feed => return field.to_owned(),
            Self::Track(number, title) => text::text(
                language,
                "place-track",
                &[
                    ("kind", Value::Text("track")),
                    ("number", Value::Text(&number.to_string())),
                    ("title", Value::Text(&title_part(language, title, false))),
                ],
            ),
            Self::Episode(title) => text::text(
                language,
                "place-track",
                &[
                    ("kind", Value::Text("episode")),
                    ("title", Value::Text(&title_part(language, title, true))),
                ],
            ),
            Self::LiveItem(title) => text::text(
                language,
                "place-live-item",
                &[(
                    "title",
                    Value::Text(title_part(language, title, false).as_str()),
                )],
            ),
        };
        join(language, &head, field)
    }
}

/// An address field of a feed, a track or a live item.
#[derive(Clone, Copy)]
enum AddressField<'a> {
    Website,
    Cover,
    Artwork,
    /// The picture of the credit with this name.
    CreditPicture(&'a str),
    /// The information page of the credit with this name.
    CreditInformation(&'a str),
    Support,
    License,
    /// The audio file of a track, or the stream of a live item.
    Audio,
    ItemImage,
    Lyrics,
    /// A content link of a live item.
    Link,
}

/// The place of an address field. The walk makes its words only for a field
/// that it reports.
struct Place<'a> {
    holder: Holder<'a>,
    field: AddressField<'a>,
}

impl Place<'_> {
    /// The words of the place.
    fn text(&self, language: Language) -> String {
        let live = matches!(self.holder, Holder::LiveItem(_));
        let kind = [("kind", Value::Text(self.holder.item_kind()))];
        let field = match self.field {
            AddressField::Website => text::text(language, "place-website", &[]),
            AddressField::Cover => text::text(language, "place-cover-address", &[]),
            AddressField::Artwork => join(
                language,
                &text::text(language, "place-artwork", &[]),
                &text::text(language, "place-image-address", &[]),
            ),
            AddressField::CreditPicture(name) => join(
                language,
                &credit_part(language, name),
                &text::text(language, "place-picture-address", &[]),
            ),
            AddressField::CreditInformation(name) => join(
                language,
                &credit_part(language, name),
                &text::text(language, "place-information-address", &[]),
            ),
            AddressField::Support => {
                return join(
                    language,
                    &self.support_link(language),
                    &text::text(language, "place-address", &[]),
                );
            }
            AddressField::License => text::text(language, "place-license-address", &[]),
            AddressField::Audio if live => text::text(language, "place-stream-address", &[]),
            AddressField::Audio => text::text(language, "place-audio-address", &[]),
            AddressField::ItemImage if live => text::text(language, "place-image-address", &[]),
            AddressField::ItemImage => text::text(language, "place-track-image-address", &kind),
            AddressField::Lyrics => text::text(language, "place-lyrics-address", &kind),
            AddressField::Link => text::text(language, "place-link-address", &[]),
        };
        self.holder.place(language, &field)
    }

    /// The place of the support link of this part of the feed, without its
    /// field.
    fn support_link(&self, language: Language) -> String {
        self.holder
            .place(language, &text::text(language, "place-support-link", &[]))
    }
}

/// Join two parts of a place (ADR 0245 item 3).
pub(super) fn join(language: Language, first: &str, second: &str) -> String {
    text::text(
        language,
        "place-join",
        &[
            ("first", Value::Text(first)),
            ("second", Value::Text(second)),
        ],
    )
}

/// The part of a place for a credit (ADR 0245 item 3).
pub(super) fn credit_part(language: Language, name: &str) -> String {
    match Some(name.trim()).filter(|n| !n.is_empty()) {
        Some(name) => text::text(
            language,
            "place-named-credit",
            &[("name", Value::Text(name))],
        ),
        None => text::text(language, "place-credit", &[]),
    }
}

/// The title of an item, or the label for an item with no title.
pub(crate) fn title_part(language: Language, title: Option<&str>, episode: bool) -> String {
    match title.map(str::trim).filter(|title| !title.is_empty()) {
        Some(title) => title.to_owned(),
        None if episode => text::text(language, "untitled-episode", &[]),
        None => text::text(language, "untitled-track", &[]),
    }
}

/// The text with `https://` in front, when that gives a web address
/// (ADR 0245 item 1). The text must have no `://`, and its host must have a
/// dot, so a word such as `none` gives none. A text with a space, an empty
/// host or no text gives none.
#[must_use]
pub fn short_address_repair(text: &str) -> Option<String> {
    let text = text.trim();
    if text.contains("://") {
        return None;
    }
    let full = format!("https://{text}");
    let host = text.split(['/', '?', '#']).next().unwrap_or_default();
    (host.contains('.') && is_web_address(&full)).then_some(full)
}

/// The error of [`Feed::set_address`]: the model path names no address field
/// of the feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownAddressField(pub String);

impl std::fmt::Display for UnknownAddressField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the feed has no address field at {}", self.0)
    }
}

impl std::error::Error for UnknownAddressField {}

impl Feed {
    /// Each address field of the feed that is not a correct web address
    /// (ADR 0023 items 1 and 2). The core refuses a write when the list is
    /// not empty.
    #[must_use]
    pub fn bad_addresses(&self, language: Language) -> Vec<BadAddress> {
        let mut found = Vec::new();
        let mut visit = |path: &str, place: &Place<'_>, slot: &Option<String>| {
            // An empty field is no address (ADR 0023 item 2). A placeholder
            // address is replaced at the public address (ADR 0122 item 15).
            if let Some(value) = slot.as_ref().filter(|v| !v.is_empty())
                && !is_web_address(value)
                && !crate::inventory::is_placeholder_address(value)
            {
                found.push(BadAddress {
                    field: path.to_owned(),
                    place: place.text(language),
                    link_place: None,
                    value: value.clone(),
                });
            }
        };
        walk_feed!(visit, self, iter, []);
        found
    }

    /// Each support link (`podcast:funding`) of the feed, of a track or of a
    /// live item that has no address or only spaces (ADR 0309 item 1). The
    /// specification makes `url` required. The core refuses a write when the
    /// list is not empty (ADR 0309 item 3).
    #[must_use]
    pub fn empty_support_addresses(&self, language: Language) -> Vec<BadAddress> {
        let mut found = Vec::new();
        let mut visit = |path: &str, place: &Place<'_>, slot: &Option<String>| {
            let support = path.starts_with("fundings/") || path.contains("/fundings/");
            if support && slot.as_deref().is_none_or(|v| v.trim().is_empty()) {
                found.push(BadAddress {
                    field: path.to_owned(),
                    place: place.text(language),
                    link_place: Some(place.support_link(language)),
                    value: slot.clone().unwrap_or_default(),
                });
            }
        };
        walk_feed!(visit, self, iter, []);
        found
    }

    /// Set the text of the address field at the model path `field`
    /// (ADR 0245 item 2). The walk is the walk of [`Feed::bad_addresses`].
    ///
    /// # Errors
    ///
    /// Gives [`UnknownAddressField`] when `field` names no address field.
    pub fn set_address(&mut self, field: &str, text: &str) -> Result<(), UnknownAddressField> {
        let mut done = false;
        let mut visit = |path: &str, _place: &Place<'_>, slot: &mut Option<String>| {
            if path == field && !done {
                *slot = Some(text.to_owned());
                done = true;
            }
        };
        walk_feed!(visit, self, iter_mut, [mut]);
        if done {
            Ok(())
        } else {
            Err(UnknownAddressField(field.to_owned()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feed::{Entry, Item, License};

    #[test]
    fn a_podcast_address_check_names_an_episode_and_its_transcript() {
        let doc = crate::xml::Document::parse(
            r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel>
            <podcast:medium>podcast</podcast:medium><item>
            <podcast:transcript url="files.example/transcript.vtt" type="text/vtt"/>
            </item></channel></rss>"#,
        )
        .unwrap();
        let feed = Feed::read(&doc).unwrap();
        let bad = feed.bad_addresses(Language::En);
        assert_eq!(
            bad[0].place,
            "Episode · Untitled episode · Transcript file address"
        );
    }

    #[test]
    fn a_web_address_has_a_scheme_and_a_host_and_no_space() {
        for good in [
            "https://music.example/a.mp3",
            "http://music.example",
            "HTTPS://Music.Example/x?y=1",
        ] {
            assert!(is_web_address(good), "{good}");
        }
        for bad in [
            "none",
            "www.example.com",
            "https://",
            "https:///a.mp3",
            "ftp://music.example/a.mp3",
            "https://music.example/a b.mp3",
            " https://music.example",
        ] {
            assert!(!is_web_address(bad), "{bad}");
        }
    }

    #[test]
    fn each_bad_address_field_has_its_model_path() {
        let feed = Feed {
            link: Some("www.example.com".to_owned()),
            image: Some(String::new()),
            license: Some(License {
                identifier: "cc-by-4.0".to_owned(),
                url: Some("none".to_owned()),
            }),
            items: vec![
                Entry::new(Item::default()),
                Entry::new(Item {
                    enclosure: Some(super::super::Enclosure {
                        url: Some("music.example/a.mp3".to_owned()),
                        ..Default::default()
                    }),
                    image: Some("https://music.example/a.jpg".to_owned()),
                    ..Item::default()
                }),
            ],
            ..Feed::default()
        };
        let fields: Vec<_> = feed
            .bad_addresses(Language::En)
            .into_iter()
            .map(|b| b.field)
            .collect();
        assert_eq!(fields, ["link", "license/url", "items/1/enclosure/url"]);
    }

    #[test]
    fn a_live_item_address_with_a_space_is_a_bad_address() {
        let mut live = crate::live::new_live_item("Show", "2026-11-01T10:00:00Z");
        live.item.enclosure = Some(super::super::Enclosure {
            url: Some("   https://music.example/live.m3u8".to_owned()),
            ..Default::default()
        });
        live.content_links
            .push(Entry::new(super::super::ContentLink {
                href: Some("https://music.example/show".to_owned()),
                ..Default::default()
            }));
        let mut feed = Feed::default();
        feed.live_items.push(Entry::new(live));
        let fields: Vec<String> = feed
            .bad_addresses(Language::En)
            .into_iter()
            .map(|b| b.field)
            .collect();
        assert_eq!(fields, ["live_items/0/item/enclosure/url"]);
    }

    #[test]
    fn a_short_address_gets_https_only_when_that_gives_a_web_address() {
        let owner = "ADR 0245 item 1: fix short_address_repair in links.rs";
        assert_eq!(
            short_address_repair("www.doerfelverse.com").as_deref(),
            Some("https://www.doerfelverse.com"),
            "{owner}"
        );
        assert_eq!(
            short_address_repair(" doerfelverse.com/artists ").as_deref(),
            Some("https://doerfelverse.com/artists"),
            "{owner}"
        );
        for text in ["none", "https://", "www.a b.com", "", "ftp://a.example"] {
            assert_eq!(short_address_repair(text), None, "{owner}: {text:?}");
        }
    }

    fn credit(href: &str) -> Entry<crate::feed::Person> {
        Entry::new(crate::feed::Person {
            name: "The Doerfels".to_owned(),
            href: Some(href.to_owned()),
            ..Default::default()
        })
    }

    #[test]
    fn the_place_of_an_address_gives_the_words_of_the_editor() {
        let owner = "ADR 0245 item 3: fix the walk in links.rs";
        let mut feed = Feed {
            link: Some("none".to_owned()),
            persons: vec![credit("www.doerfelverse.com")],
            items: vec![Entry::new(Item {
                title: Some("Neon Diner".to_owned()),
                persons: vec![credit("www.doerfelverse.com")],
                enclosure: Some(super::super::Enclosure {
                    url: Some("music.example/a.mp3".to_owned()),
                    ..Default::default()
                }),
                ..Item::default()
            })],
            ..Feed::default()
        };
        feed.items.push(Entry::new(Item::default()));
        let places: Vec<String> = feed
            .bad_addresses(Language::En)
            .into_iter()
            .map(|b| b.place)
            .collect();
        assert_eq!(
            places,
            [
                "Website",
                "Credit \u{b7} The Doerfels \u{b7} Information address",
                "Track 1 \u{b7} Neon Diner \u{b7} Audio file address",
                "Track 1 \u{b7} Neon Diner \u{b7} Credit \u{b7} The Doerfels \u{b7} Information address",
            ],
            "{owner}"
        );
    }

    #[test]
    fn the_setter_changes_only_its_one_field() {
        let owner = "ADR 0245 item 2: fix Feed::set_address in links.rs";
        let mut feed = Feed {
            persons: vec![credit("www.a.com"), credit("www.b.com")],
            ..Feed::default()
        };
        feed.set_address("persons/1/href", "https://www.b.com")
            .unwrap();
        let hrefs: Vec<_> = feed.persons.iter().map(|p| p.value.href.clone()).collect();
        assert_eq!(
            hrefs,
            [
                Some("www.a.com".to_owned()),
                Some("https://www.b.com".to_owned())
            ],
            "{owner}"
        );
        assert!(feed.set_address("persons/2/href", "x").is_err(), "{owner}");
        assert!(feed.set_address("title", "x").is_err(), "{owner}");
    }
}
