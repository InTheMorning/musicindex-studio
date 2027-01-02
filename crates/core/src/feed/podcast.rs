//! The category model and the podcast directory choices (ADR 0389).

use super::sync::{Children, Modeled, Names, read_one};
use crate::text::{self, Language};
use crate::xml::{self, Element, Node, Ns};

/// An `itunes:category` of the channel.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Category {
    /// The `text` attribute.
    pub text: Option<String>,
    /// The first nested `itunes:category`.
    pub subcategory: Option<Subcategory>,
}

impl Modeled for Category {
    const NS: Ns = Ns::Itunes;
    const NAME: &'static str = "category";

    fn read(element: &Element) -> Self {
        Self {
            text: element.attribute("text").map(str::to_owned),
            subcategory: read_one(element),
        }
    }

    fn apply(&self, element: &mut Element, names: &mut Names) {
        if self.subcategory.is_none() || element.attribute("text") != self.text.as_deref() {
            let nested: Vec<_> = element
                .children()
                .iter()
                .enumerate()
                .filter_map(|(index, node)| {
                    matches!(node, Node::Element(child) if child.is(Ns::Itunes, "category"))
                        .then_some(index)
                })
                .skip(usize::from(self.subcategory.is_some()))
                .collect();
            for index in nested.into_iter().rev() {
                xml::remove_child(element.children_mut(), index);
            }
        }
        element.set_attribute("text", self.text.as_deref());
        Children::new(element, &[], names, None).one(self.subcategory.as_ref());
    }
}

/// An `itunes:category` inside a channel category.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Subcategory {
    /// The `text` attribute.
    pub text: Option<String>,
}

impl Modeled for Subcategory {
    const NS: Ns = Ns::Itunes;
    const NAME: &'static str = "category";

    fn read(element: &Element) -> Self {
        Self {
            text: element.attribute("text").map(str::to_owned),
        }
    }

    fn apply(&self, element: &mut Element, _: &mut Names) {
        element.set_attribute("text", self.text.as_deref());
    }
}

type Choice = (&'static str, &'static str);

/// A category choice and its subcategory choices.
#[derive(Debug, serde::Serialize)]
pub struct CategoryChoice {
    /// The feed value and the shown name.
    pub category: (&'static str, String),
    /// The feed value and the shown name of each subcategory.
    pub subcategories: Vec<(&'static str, String)>,
}

/// The category choices from Apple Podcasts.
#[must_use]
pub fn categories(language: Language) -> Vec<CategoryChoice> {
    CATEGORIES
        .iter()
        .map(|(category, subcategories)| CategoryChoice {
            category: shown_category(*category, language),
            subcategories: subcategories
                .iter()
                .map(|choice| shown_category(*choice, language))
                .collect(),
        })
        .collect()
}

/// The show type choices and the value that apps use when the feed has no type.
#[must_use]
pub fn show_types(language: Language) -> (Vec<(&'static str, String)>, &'static str) {
    (
        SHOW_TYPES
            .iter()
            .map(|&value| {
                let name = text::text(
                    language,
                    "podcast-show-type-name",
                    &[("value", text::Value::Text(value))],
                );
                (value, name)
            })
            .collect(),
        DEFAULT_SHOW_TYPE,
    )
}

fn shown_category((value, key): Choice, language: Language) -> (&'static str, String) {
    let name = text::text(
        language,
        "podcast-category-name",
        &[
            ("key", text::Value::Text(key)),
            ("value", text::Value::Text(value)),
        ],
    );
    (value, name)
}

const DEFAULT_SHOW_TYPE: &str = "episodic";
const SHOW_TYPES: &[&str] = &[DEFAULT_SHOW_TYPE, "serial"];

// Source: https://podcasters.apple.com/support/1691-apple-podcasts-categories
const CATEGORIES: &[(Choice, &[Choice])] = &[
    (
        ("Arts", "arts"),
        &[
            ("Books", "books"),
            ("Design", "design"),
            ("Fashion & Beauty", "fashion-beauty"),
            ("Food", "food"),
            ("Performing Arts", "performing-arts"),
            ("Visual Arts", "visual-arts"),
        ],
    ),
    (
        ("Business", "business"),
        &[
            ("Careers", "careers"),
            ("Entrepreneurship", "entrepreneurship"),
            ("Investing", "investing"),
            ("Management", "management"),
            ("Marketing", "marketing"),
            ("Non-Profit", "non-profit"),
        ],
    ),
    (
        ("Comedy", "comedy"),
        &[
            ("Comedy Interviews", "comedy-interviews"),
            ("Improv", "improv"),
            ("Stand-Up", "stand-up"),
        ],
    ),
    (
        ("Education", "education"),
        &[
            ("Courses", "courses"),
            ("How To", "how-to"),
            ("Language Learning", "language-learning"),
            ("Self-Improvement", "self-improvement"),
        ],
    ),
    (
        ("Fiction", "fiction"),
        &[
            ("Comedy Fiction", "comedy-fiction"),
            ("Drama", "drama"),
            ("Science Fiction", "science-fiction"),
        ],
    ),
    (("Government", "government"), &[]),
    (("History", "history"), &[]),
    (
        ("Health & Fitness", "health-fitness"),
        &[
            ("Alternative Health", "alternative-health"),
            ("Fitness", "fitness"),
            ("Medicine", "medicine"),
            ("Mental Health", "mental-health"),
            ("Nutrition", "nutrition"),
            ("Sexuality", "sexuality"),
        ],
    ),
    (
        ("Kids & Family", "kids-family"),
        &[
            ("Education for Kids", "education-for-kids"),
            ("Parenting", "parenting"),
            ("Pets & Animals", "pets-animals"),
            ("Stories for Kids", "stories-for-kids"),
        ],
    ),
    (
        ("Leisure", "leisure"),
        &[
            ("Animation & Manga", "animation-manga"),
            ("Automotive", "automotive"),
            ("Aviation", "aviation"),
            ("Crafts", "crafts"),
            ("Games", "games"),
            ("Hobbies", "hobbies"),
            ("Home & Garden", "home-garden"),
            ("Video Games", "video-games"),
        ],
    ),
    (
        ("Music", "music"),
        &[
            ("Music Commentary", "music-commentary"),
            ("Music History", "music-history"),
            ("Music Interviews", "music-interviews"),
        ],
    ),
    (
        ("News", "news"),
        &[
            ("Business News", "business-news"),
            ("Daily News", "daily-news"),
            ("Entertainment News", "entertainment-news"),
            ("News Commentary", "news-commentary"),
            ("Politics", "politics"),
            ("Sports News", "sports-news"),
            ("Tech News", "tech-news"),
        ],
    ),
    (
        ("Religion & Spirituality", "religion-spirituality"),
        &[
            ("Buddhism", "buddhism"),
            ("Christianity", "christianity"),
            ("Hinduism", "hinduism"),
            ("Islam", "islam"),
            ("Judaism", "judaism"),
            ("Religion", "religion"),
            ("Spirituality", "spirituality"),
        ],
    ),
    (
        ("Science", "science"),
        &[
            ("Astronomy", "astronomy"),
            ("Chemistry", "chemistry"),
            ("Earth Sciences", "earth-sciences"),
            ("Life Sciences", "life-sciences"),
            ("Mathematics", "mathematics"),
            ("Natural Sciences", "natural-sciences"),
            ("Nature", "nature"),
            ("Physics", "physics"),
            ("Social Sciences", "social-sciences"),
        ],
    ),
    (
        ("Society & Culture", "society-culture"),
        &[
            ("Documentary", "documentary"),
            ("Personal Journals", "personal-journals"),
            ("Philosophy", "philosophy"),
            ("Places & Travel", "places-travel"),
            ("Relationships", "relationships"),
        ],
    ),
    (
        ("Sports", "sports"),
        &[
            ("Baseball", "baseball"),
            ("Basketball", "basketball"),
            ("Cricket", "cricket"),
            ("Fantasy Sports", "fantasy-sports"),
            ("Football", "football"),
            ("Golf", "golf"),
            ("Hockey", "hockey"),
            ("Rugby", "rugby"),
            ("Running", "running"),
            ("Soccer", "soccer"),
            ("Swimming", "swimming"),
            ("Tennis", "tennis"),
            ("Volleyball", "volleyball"),
            ("Wilderness", "wilderness"),
            ("Wrestling", "wrestling"),
        ],
    ),
    (("Technology", "technology"), &[]),
    (("True Crime", "true-crime"), &[]),
    (
        ("TV & Film", "tv-film"),
        &[
            ("After Shows", "after-shows"),
            ("Film History", "film-history"),
            ("Film Interviews", "film-interviews"),
            ("Film Reviews", "film-reviews"),
            ("TV Reviews", "tv-reviews"),
        ],
    ),
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::Subcategory;
    use crate::feed::Feed;
    use crate::review::{changed_places, put_back_place};
    use crate::xml::Document;

    const SOURCE: &str = r#"<rss xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd"><channel>
  <itunes:category text="Arts" extra='keep'>
    <untouched/>
    <itunes:category text="Books" extra="keep"><inner/></itunes:category>
  </itunes:category>
  <!-- Keep this position. -->
  <itunes:category text="Other value"/>
</channel></rss>"#;

    #[test]
    fn category_edits_keep_other_xml_and_support_field_undo() {
        let mut doc = Document::parse(SOURCE).unwrap();
        let base = Feed::read(&doc).unwrap();
        assert_eq!(base.itunes_type, None);
        assert_eq!(
            base.categories[1].value.text.as_deref(),
            Some("Other value")
        );
        base.write(&mut doc).unwrap();
        assert_eq!(doc.write(), SOURCE);

        let mut edited = base.clone();
        edited.categories[0]
            .value
            .subcategory
            .as_mut()
            .unwrap()
            .text = Some("Design".into());
        let mut sent: Feed =
            serde_json::from_value(serde_json::to_value(&edited).unwrap()).unwrap();
        sent.adopt(&base).unwrap();
        sent.write(&mut doc).unwrap();
        assert_eq!(doc.write(), SOURCE.replace("Books", "Design"));

        let current = Feed::read(&doc).unwrap();
        let places = changed_places(&base, &current);
        assert_eq!(places.fields, ["categories/0/subcategory/text"]);
        let mut restored = put_back_place(&base, &current, &places.fields[0]).unwrap();
        restored.adopt(&current).unwrap();
        restored.write(&mut doc).unwrap();
        assert_eq!(doc.write(), SOURCE);
    }

    #[test]
    fn nested_categories_keep_their_bytes_until_the_parent_changes_or_they_are_cleared() {
        let extra = r#"<itunes:category text="Design" extra="second"/>"#;
        let source = SOURCE.replace(
            "<inner/></itunes:category>",
            &format!("<inner/></itunes:category>{extra}"),
        );
        let mut doc = Document::parse(&source).unwrap();
        let base = Feed::read(&doc).unwrap();
        base.write(&mut doc).unwrap();
        assert_eq!(doc.write(), source);

        let mut draft = base.clone();
        draft.categories[0].subcategory.as_mut().unwrap().text = Some("Food".into());
        draft.write(&mut doc).unwrap();
        assert_eq!(doc.write(), source.replace("Books", "Food"));

        let mut renamed = base.clone();
        renamed.categories[0].text = Some("News".into());
        let mut doc = Document::parse(&source).unwrap();
        renamed.write(&mut doc).unwrap();
        assert_eq!(
            doc.write(),
            source
                .replace("Arts", "News")
                .replace("extra='keep'", "extra=\"keep\"")
                .replace(extra, "")
        );

        let mut doc = Document::parse(&source).unwrap();
        let mut cleared = base;
        cleared.categories[0].subcategory = None;
        cleared.write(&mut doc).unwrap();
        let saved = doc.write();
        assert!(!saved.contains("Books"));
        assert!(!saved.contains("Design"));
        assert!(saved.contains("<untouched/>"));
    }

    #[test]
    fn field_undo_restores_or_removes_the_whole_subcategory() {
        let base = Feed::read(&Document::parse(SOURCE).unwrap()).unwrap();
        let mut cleared = base.clone();
        cleared.categories[0].subcategory = None;
        for path in ["categories/0/subcategory/text", "categories/0/subcategory"] {
            let restored = put_back_place(&base, &cleared, path).unwrap();
            assert_eq!(restored.categories[0].value, base.categories[0].value);
            let mut removed = put_back_place(&cleared, &base, path).unwrap();
            assert!(removed.categories[0].subcategory.is_none());
            let mut doc = Document::parse(SOURCE).unwrap();
            removed.adopt(&base).unwrap();
            removed.write(&mut doc).unwrap();
            assert_eq!(Feed::read(&doc).unwrap().categories[0].subcategory, None);
        }
    }

    #[test]
    fn field_undo_of_the_category_also_restores_its_subcategory() {
        let base = Feed::read(&Document::parse(SOURCE).unwrap()).unwrap();
        let mut draft = base.clone();
        draft.categories[0].text = Some("News".into());
        for subcategory in [
            None,
            Some(Subcategory {
                text: Some("Politics".into()),
            }),
        ] {
            draft.categories[0].subcategory = subcategory;
            let restored = put_back_place(&base, &draft, "categories/0/text").unwrap();
            assert_eq!(restored.categories[0].value, base.categories[0].value);
        }
    }

    #[test]
    fn field_undo_still_restores_only_the_selected_person_or_atom_link_field() {
        let source = r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0" xmlns:atom="http://www.w3.org/2005/Atom"><channel>
            <podcast:person role="host" href="https://example.test/alex">Alex</podcast:person>
            <atom:link rel="alternate" href="https://example.test/page" type="text/html"/>
        </channel></rss>"#;
        let base = Feed::read(&Document::parse(source).unwrap()).unwrap();
        let mut draft = base.clone();
        draft.persons[0].role = Some("guest".into());
        draft.persons[0].href = Some("https://example.test/guest".into());
        draft.atom_links[0].media_type = Some("application/rss+xml".into());
        draft.atom_links[0].href = Some("https://example.test/draft".into());

        let person = put_back_place(&base, &draft, "persons/0/role").unwrap();
        assert_eq!(person.persons[0].role, base.persons[0].role);
        assert_eq!(person.persons[0].href, draft.persons[0].href);
        let link = put_back_place(&base, &draft, "atom_links/0/media_type").unwrap();
        assert_eq!(link.atom_links[0].media_type, base.atom_links[0].media_type);
        assert_eq!(link.atom_links[0].href, draft.atom_links[0].href);
    }

    #[test]
    fn category_and_show_type_edits_merge_with_other_channel_changes() {
        let base = Feed::read(&Document::parse(SOURCE).unwrap()).unwrap();
        let mut mine = base.clone();
        mine.categories[1].value.text = Some("Technology".into());
        let mut hosted = base.clone();
        hosted.itunes_type = Some("serial".into());

        let merged = crate::merge::merge(&base, &mine, &hosted, &BTreeMap::new()).unwrap();
        assert_eq!(merged.plan.conflicts, []);
        assert_eq!(merged.model["categories"][1]["text"], "Technology");
        assert_eq!(merged.model["itunes_type"], "serial");
    }
}
