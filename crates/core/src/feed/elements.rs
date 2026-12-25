//! Elements that hold only attributes, or text and attributes.

use super::sync::{Children, Modeled, Names, model_text, read_text, set_model_text};
use crate::xml::{Element, Ns};

/// Define a struct for an element with optional text and attributes.
///
/// Each attribute is an `Option<String>`, so that a read and a write keep the
/// difference between a missing attribute and an empty one. The text, when
/// there is one, is a `String`.
macro_rules! element_type {
    (
        $(#[$meta:meta])*
        $ty:ident = ($ns:expr, $name:literal) {
            $( @match_hosted $match_hosted:literal; )?
            $(@text $(#[$tmeta:meta])* $text:ident;)?
            $($(#[$fmeta:meta])* $field:ident => $attr:literal,)*
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
        pub struct $ty {
            $($(#[$tmeta])* pub $text: String,)?
            $($(#[$fmeta])* pub $field: Option<String>,)*
        }

        impl Modeled for $ty {
            const NS: Ns = $ns;
            const NAME: &'static str = $name;
            const MATCH_HOSTED_VALUES: bool = false $(|| $match_hosted)?;

            fn read(element: &Element) -> Self {
                Self {
                    $($text: model_text(element),)?
                    $($field: element.attribute($attr).map(str::to_owned),)*
                }
            }

            fn apply(&self, element: &mut Element, _: &mut Names) {
                $(element.set_attribute($attr, self.$field.as_deref());)*
                $(set_model_text(element, &self.$text);)?
            }

            fn matches(&self, element: &Element) -> bool {
                Self::MATCH_HOSTED_VALUES && *self == Self::read(element)
            }

            $(
                fn matches_hosted_name(&self, element: &Element) -> bool {
                    Self::MATCH_HOSTED_VALUES && self.$text == model_text(element)
                }
            )?
        }
    };
}

element_type! {
    /// `podcast:remoteItem`: a reference to a feed or to an item in a feed.
    RemoteItem = (Ns::Podcast, "remoteItem") {
        /// `feedGuid`.
        feed_guid => "feedGuid",
        /// `feedUrl`.
        feed_url => "feedUrl",
        /// `itemGuid`.
        item_guid => "itemGuid",
        /// `medium`.
        medium => "medium",
        /// `title`.
        title => "title",
        /// `rel`: a set of role words (Podcast Namespace PR #793).
        rel => "rel",
        /// `role`.
        role => "role",
        /// `group`.
        group => "group",
    }
}

element_type! {
    /// `podcast:valueRecipient`: one destination of a payment.
    Recipient = (Ns::Podcast, "valueRecipient") {
        /// `name`.
        name => "name",
        /// `type`, such as `node` or `lnaddress`.
        recipient_type => "type",
        /// `address`.
        address => "address",
        /// `split`: the number of shares.
        split => "split",
        /// `customKey`.
        custom_key => "customKey",
        /// `customValue`.
        custom_value => "customValue",
        /// `fee`.
        fee => "fee",
    }
}

element_type! {
    /// `enclosure`: the media file of an item.
    Enclosure = (Ns::None, "enclosure") {
        /// `url`.
        url => "url",
        /// `length`, in bytes.
        length => "length",
        /// `type`: the media type.
        media_type => "type",
    }
}

element_type! {
    /// `podcast:locked`.
    Locked = (Ns::Podcast, "locked") {
        @text
        /// The text: `yes` or `no`.
        value;
        /// `owner`.
        owner => "owner",
    }
}

element_type! {
    /// `podcast:season`: the season number of an item. `name` is the title
    /// of the season.
    Season = (Ns::Podcast, "season") {
        @text
        /// The season number.
        value;
        /// `name`.
        name => "name",
    }
}

element_type! {
    /// `podcast:person`: a person who made the feed or the item.
    Person = (Ns::Podcast, "person") {
        @match_hosted true;
        @text
        /// The name of the person.
        name;
        /// `role`. A missing role means `host`.
        role => "role",
        /// `group`. A missing group means `cast`.
        group => "group",
        /// `img`: the URL of a picture of the person.
        img => "img",
        /// `href`: the URL of information about the person.
        href => "href",
        /// `npub`: the Nostr key of the person (ADR 0074 item 1).
        npub => "npub",
        /// `feedGuid`.
        feed_guid => "feedGuid",
        /// `feedUrl`.
        feed_url => "feedUrl",
    }
}

element_type! {
    /// `podcast:funding`: a link where listeners can give money.
    Funding = (Ns::Podcast, "funding") {
        @text
        /// The text that an app shows with the link.
        label;
        /// `url`.
        url => "url",
    }
}

element_type! {
    /// `podcast:source`: one address of a `podcast:alternateEnclosure`
    /// (ADR 0033).
    Source = (Ns::Podcast, "source") {
        /// `uri`.
        uri => "uri",
        /// `contentType`: the media type of the file at `uri`.
        content_type => "contentType",
    }
}

element_type! {
    /// `podcast:transcript`: a transcript or captions file of an item.
    Transcript = (Ns::Podcast, "transcript") {
        /// `url`.
        url => "url",
        /// `type`: the media type.
        media_type => "type",
        /// `language`.
        language => "language",
        /// `rel`, such as `captions`.
        rel => "rel",
    }
}

element_type! {
    /// `podcast:txt`: free text for a purpose, such as a proof of control.
    Txt = (Ns::Podcast, "txt") {
        @text
        /// The text.
        value;
        /// `purpose`.
        purpose => "purpose",
    }
}

element_type! {
    /// `podcast:block`: a request to apps not to list the feed (ADR 0063).
    /// With no `id`, it applies to each app. With an `id`, it applies to one
    /// platform.
    Block = (Ns::Podcast, "block") {
        @text
        /// The text, such as `yes` or `no`.
        value;
        /// `id`: the platform, such as `spotify`.
        id => "id",
    }
}

element_type! {
    /// `podcast:license`.
    License = (Ns::Podcast, "license") {
        @text
        /// The license identifier, such as `cc-by-4.0`.
        identifier;
        /// `url`: the full text of the license.
        url => "url",
    }
}

element_type! {
    /// `podcast:image`: an image with its intended use.
    Image = (Ns::Podcast, "image") {
        /// `href`.
        href => "href",
        /// `alt`.
        alt => "alt",
        /// `aspect-ratio`.
        aspect_ratio => "aspect-ratio",
        /// `width`, in pixels.
        width => "width",
        /// `height`, in pixels.
        height => "height",
        /// `type`: the media type.
        media_type => "type",
        /// `purpose`: a set of use words.
        purpose => "purpose",
    }
}

element_type! {
    /// `atom:link`, such as the `self` link that gives the feed URL.
    AtomLink = (Ns::Atom, "link") {
        /// `href`.
        href => "href",
        /// `rel`, such as `self` or `hub`.
        rel => "rel",
        /// `type`.
        media_type => "type",
    }
}

element_type! {
    /// `podcast:contentLink`: a link to the show of a live item, such as a
    /// page where people watch it.
    ContentLink = (Ns::Podcast, "contentLink") {
        @text
        /// The text that an app shows with the link.
        label;
        /// `href`.
        href => "href",
    }
}

element_type! {
    /// `podcast:liveValue`: the address where an app gets the live value
    /// events of a live item (ADR 0303).
    LiveValue = (Ns::Podcast, "liveValue") {
        /// `uri`.
        uri => "uri",
        /// `protocol`, such as `socket.io`.
        protocol => "protocol",
    }
}

/// The channel `image` of RSS 2.0, with no namespace (ADR 0060 item 1).
///
/// The `DeMu` template holds the cover of the album here. A child of `image`
/// that this type does not model stays in the tree.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct RssImage {
    /// `url`: the address of the image.
    pub url: Option<String>,
    /// `title`.
    pub title: Option<String>,
    /// `link`.
    pub link: Option<String>,
    /// `description`.
    pub description: Option<String>,
}

impl Modeled for RssImage {
    const NS: Ns = Ns::None;
    const NAME: &'static str = "image";

    fn read(element: &Element) -> Self {
        Self {
            url: read_text(element, Ns::None, "url"),
            title: read_text(element, Ns::None, "title"),
            link: read_text(element, Ns::None, "link"),
            description: read_text(element, Ns::None, "description"),
        }
    }

    fn apply(&self, element: &mut Element, names: &mut Names) {
        let mut c = Children::new(element, &[], names, None);
        c.text(Ns::None, "url", self.url.as_ref());
        c.text(Ns::None, "title", self.title.as_ref());
        c.text(Ns::None, "link", self.link.as_ref());
        c.text(Ns::None, "description", self.description.as_ref());
    }
}

/// `itunes:owner`: the name and the email address of the owner of the feed.
/// A child that this type does not model stays in the tree. The core does
/// not check the email address (ADR 0318 item 20).
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Owner {
    /// `itunes:name`.
    pub name: Option<String>,
    /// `itunes:email`.
    pub email: Option<String>,
}

impl Modeled for Owner {
    const NS: Ns = Ns::Itunes;
    const NAME: &'static str = "owner";

    fn read(element: &Element) -> Self {
        Self {
            name: read_text(element, Ns::Itunes, "name"),
            email: read_text(element, Ns::Itunes, "email"),
        }
    }

    fn apply(&self, element: &mut Element, names: &mut Names) {
        let mut c = Children::new(element, &[], names, None);
        c.text(Ns::Itunes, "name", self.name.as_ref());
        c.text(Ns::Itunes, "email", self.email.as_ref());
    }
}
