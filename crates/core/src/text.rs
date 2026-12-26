//! The shown texts of the core, the API and the desktop app (musicindex
//! ADR 0162).
//!
//! Each shown sentence is one Fluent message in `crates/core/texts/`. A
//! function that makes such a text gets the language as a parameter. In the
//! core and the API, no value of this process gives the language. The desktop
//! app has one language, which [`first_language`] selects from the languages
//! of the system.
//!
//! Call [`text`] as `text::text`, and [`message`] as `text::message`, with the
//! key as a string literal. The guard `tests/texts.rs` reads the calls in this
//! form.

use std::fmt;
use std::sync::LazyLock;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

pub use musicindex_language::Language;

type Bundle = FluentBundle<FluentResource>;

static EN: LazyLock<Bundle> =
    LazyLock::new(|| bundle(Language::En, &[include_str!("../texts/en.ftl")]));
// The French languages have no text file at this time. The `fr-CA` bundle gets
// the `fr` files first. Thus a text comes from `fr-CA`, then from `fr`, then
// from English (musicindex ADR 0162 R-LANG-2 item 3).
const FR_FILES: &[&str] = &[];
const FR_CA_FILES: &[&str] = &[];
static FR: LazyLock<Bundle> = LazyLock::new(|| bundle(Language::Fr, FR_FILES));
static FR_CA: LazyLock<Bundle> =
    LazyLock::new(|| bundle(Language::FrCa, &[FR_FILES, FR_CA_FILES].concat()));

/// A value that a message gets.
#[derive(Debug, Clone, Copy)]
pub enum Value<'a> {
    /// A text that does not change its form, such as a name, an address, a
    /// GUID, an HTTP status, a size in bytes or the position of a track.
    Text(&'a str),
    /// A count of items. It selects the plural form, and it gets the number
    /// signs of the language.
    Count(i64),
    /// A name that is itself a text, in the language of the message.
    Words(&'a Words),
}

/// A value that has its own text in each language, such as the name in place
/// of an absent title. An error gets its language only when the API gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    en: String,
    fr: String,
    fr_ca: String,
}

impl Words {
    /// Make the text of each language with `words`.
    pub fn new(words: impl Fn(Language) -> String) -> Self {
        Self {
            en: words(Language::En),
            fr: words(Language::Fr),
            fr_ca: words(Language::FrCa),
        }
    }

    fn get(&self, language: Language) -> &str {
        match language {
            Language::En => &self.en,
            Language::Fr => &self.fr,
            Language::FrCa => &self.fr_ca,
        }
    }
}

impl Value<'_> {
    /// The count of a number of items.
    #[must_use]
    pub fn count(number: usize) -> Value<'static> {
        Value::Count(i64::try_from(number).unwrap_or(i64::MAX))
    }
}

/// Give the text of the message `key` in `language`.
///
/// A message that the language does not have, or that Fluent cannot complete,
/// comes from English, with the number form of English.
///
/// # Panics
///
/// In a debug build, the function panics on a key with no English text and on
/// an absent value. In a release build, it gives the key.
#[must_use]
pub fn text(language: Language, key: &str, values: &[(&'static str, Value<'_>)]) -> String {
    let selected: &Bundle = match language {
        Language::En => &EN,
        Language::Fr => &FR,
        Language::FrCa => &FR_CA,
    };
    let values: Vec<_> = values
        .iter()
        .map(|(name, value)| match value {
            Value::Words(words) => (*name, Value::Text(words.get(language))),
            value => (*name, *value),
        })
        .collect();
    let found = translate(selected, &EN, key, &values);
    debug_assert!(
        found.is_some(),
        "musicindex ADR 0162 R-LANG-8: the message `{key}` has no text, or a value is absent. \
         Add it to crates/core/texts/en.ftl, or give each value that it names."
    );
    found.unwrap_or_else(|| key.to_owned())
}

/// Give the language of the first tag that has a text file for its language,
/// else English (musicindex ADR 0162 R-LANG-3 item 2).
///
/// A tag is a BCP 47 tag, such as `fr-CA`, or a POSIX name, such as
/// `en_GB.UTF-8`. English always has a text file.
#[must_use]
pub fn first_language<T: AsRef<str>>(tags: impl IntoIterator<Item = T>) -> Language {
    // The `fr-CA` bundle gets the `fr` files, so these files count for each
    // French tag.
    select_language(tags, !FR_FILES.is_empty())
}

/// [`first_language`], with the answer to "does French have a text file?" as a
/// parameter, so that a test can give each answer.
fn select_language<T: AsRef<str>>(
    tags: impl IntoIterator<Item = T>,
    french_has_texts: bool,
) -> Language {
    tags.into_iter()
        .find_map(|tag| {
            // A POSIX name has a code set after `.` and a modifier after `@`.
            let tag = tag.as_ref().split(['.', '@']).next()?;
            let primary = tag.split(['-', '_']).next()?;
            if primary.eq_ignore_ascii_case("en") {
                return Some(Language::En);
            }
            // `from_tag` gives English for each tag that is not French.
            Some(Language::from_tag(tag))
                .filter(|language| french_has_texts && *language != Language::En)
        })
        .unwrap_or(Language::En)
}

/// The message of an error.
///
/// The text is English, for the logs and for "Details" in the UI. A message
/// that the UI shows to the user also has the key of a text and its values.
/// The API then gives the text in the language of the request (musicindex ADR
/// 0162 R-LANG-7). A message with no key is a cause and stays English.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    english: String,
    /// `None` for a message that is only a cause.
    shown: Option<Box<Shown>>,
}

/// The key and the values of a message that the UI shows.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Shown {
    key: &'static str,
    values: Vec<(&'static str, OwnedValue)>,
    /// The sentences that follow, in a message for many failures.
    next: Option<Box<Shown>>,
}

/// A [`Value`] that an error keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
enum OwnedValue {
    Text(String),
    Count(i64),
    Words(Words),
}

/// Give a message that the UI shows, from the text `key`.
#[must_use]
pub fn message(key: &'static str, values: &[(&'static str, Value<'_>)]) -> Message {
    Message {
        english: text(Language::En, key, values),
        shown: Some(Box::new(Shown {
            key,
            values: values
                .iter()
                .map(|(name, value)| {
                    let value = match value {
                        Value::Text(value) => OwnedValue::Text((*value).to_owned()),
                        Value::Count(value) => OwnedValue::Count(*value),
                        Value::Words(words) => OwnedValue::Words((*words).clone()),
                    };
                    (*name, value)
                })
                .collect(),
            next: None,
        })),
    }
}

impl Message {
    /// The English text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.english
    }

    /// The shown text in `language`. `None` for a message that is only a cause.
    #[must_use]
    pub fn shown(&self, language: Language) -> Option<String> {
        let mut next = self.shown.as_deref();
        let mut sentences = Vec::new();
        while let Some(shown) = next {
            sentences.push(shown.text(language));
            next = shown.next.as_deref();
        }
        (!sentences.is_empty()).then(|| sentences.join(" "))
    }

    /// Give one message for many failures. `english` is the full cause. The
    /// shown text has the sentence of each message in `parts`, in the same
    /// sequence. A part with no shown text stays only in `english`.
    #[must_use]
    pub(crate) fn joined(english: String, parts: Vec<Self>) -> Self {
        let shown =
            parts
                .into_iter()
                .rev()
                .filter_map(|part| part.shown)
                .fold(None, |next, mut shown| {
                    shown.next = next;
                    Some(shown)
                });
        Self { english, shown }
    }
}

impl Shown {
    fn text(&self, language: Language) -> String {
        let values: Vec<_> = self
            .values
            .iter()
            .map(|(name, value)| {
                let value = match value {
                    OwnedValue::Text(value) => Value::Text(value),
                    OwnedValue::Count(value) => Value::Count(*value),
                    OwnedValue::Words(words) => Value::Words(words),
                };
                (*name, value)
            })
            .collect();
        text(language, self.key, &values)
    }
}

impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.english)
    }
}

impl From<String> for Message {
    fn from(english: String) -> Self {
        Self {
            english,
            shown: None,
        }
    }
}

impl From<&str> for Message {
    fn from(english: &str) -> Self {
        english.to_owned().into()
    }
}

/// The bundle of one language. A later source replaces a message of an earlier
/// source.
fn bundle(language: Language, sources: &[&str]) -> Bundle {
    let id: LanguageIdentifier = language.tag().parse().unwrap_or_default();
    let mut bundle = Bundle::new_concurrent(vec![id]);
    bundle.set_use_isolating(false);
    bundle.set_formatter(Some(language.number_formatter()));
    for source in sources {
        // The guard `tests/texts.rs` refuses a file that Fluent cannot read. In
        // a release build, the messages that Fluent can read stay.
        let resource =
            FluentResource::try_new((*source).to_owned()).unwrap_or_else(|(partial, _)| partial);
        bundle.add_resource_overriding(resource);
    }
    bundle
}

/// The text of `key` in `selected`, or in `english` when `selected` gives no
/// complete text. `None` for an absent message or value.
fn translate(
    selected: &Bundle,
    english: &Bundle,
    key: &str,
    values: &[(&'static str, Value<'_>)],
) -> Option<String> {
    let mut args = FluentArgs::with_capacity(values.len());
    for (name, value) in values {
        let value = match value {
            Value::Text(value) => FluentValue::from(*value),
            Value::Count(value) => FluentValue::from(*value),
            // [`text`] selects the language of the words before this step.
            Value::Words(words) => FluentValue::from(words.get(Language::En)),
        };
        args.set(*name, value);
    }
    [selected, english].into_iter().find_map(|bundle| {
        let pattern = bundle.get_message(key)?.value()?;
        let mut errors = Vec::new();
        let text = bundle.format_pattern(pattern, Some(&args), &mut errors);
        errors.is_empty().then(|| text.into_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_tag_with_a_text_file_gives_the_language() {
        let tags = ["de", "fr-CA", "en"];
        assert_eq!(select_language(tags, true), Language::FrCa);
        assert_eq!(select_language(tags, false), Language::En);
        assert_eq!(select_language(["fr-FR", "en"], true), Language::Fr);
        assert_eq!(select_language(["fr_CA.UTF-8"], true), Language::FrCa);
        assert_eq!(select_language(["en-GB", "fr"], true), Language::En);
        for french_has_texts in [true, false] {
            let select = |tags: &[&str]| select_language(tags, french_has_texts);
            assert_eq!(select(&[]), Language::En);
            assert_eq!(select(&["en_GB.UTF-8"]), Language::En);
            assert_eq!(select(&["de-DE", "C"]), Language::En);
        }
    }

    #[test]
    fn french_counts_only_with_a_text_file() {
        let expected = if FR_FILES.is_empty() {
            Language::En
        } else {
            Language::Fr
        };
        assert_eq!(first_language(["fr"]), expected);
        assert_eq!(first_language(Vec::<String>::new()), Language::En);
    }

    #[test]
    fn a_message_gives_its_words_in_the_language_of_the_request() {
        let words = Words::new(|language| language.tag().to_owned());
        let message = message("name-feed-number", &[("id", Value::Words(&words))]);
        assert_eq!(message.as_str(), "Feed en");
        for language in [Language::En, Language::Fr, Language::FrCa] {
            let shown = message.shown(language).unwrap();
            assert!(shown.ends_with(&format!(" {}", language.tag())), "{shown}");
        }
    }

    #[test]
    fn a_joined_message_shows_each_sentence_in_its_sequence() {
        let part = |url| message("error-address-not-http", &[("url", Value::Text(url))]);
        let parts = vec![part("a:"), "a cause".into(), part("b:")];
        let joined = Message::joined("all".to_owned(), parts);
        assert_eq!(joined.as_str(), "all");
        let shown = joined.shown(Language::En).unwrap();
        assert!(
            shown.starts_with("a: is not") && shown.contains(" b: is not"),
            "{shown}"
        );
        assert!(!shown.contains("a cause"), "{shown}");
        let causes = Message::joined("all".to_owned(), vec!["a cause".into()]);
        assert_eq!(causes.shown(Language::En), None);
    }

    const PLURAL: &str =
        "files = { $count ->\n    [one] { $count } file\n   *[other] { $count } files\n }\n";

    #[test]
    fn a_count_selects_the_plural_form() {
        let english = bundle(Language::En, &[PLURAL]);
        let files = |count| {
            translate(
                &english,
                &english,
                "files",
                &[("count", Value::Count(count))],
            )
        };
        assert_eq!(files(1).as_deref(), Some("1 file"));
        assert_eq!(files(2).as_deref(), Some("2 files"));
        assert_eq!(files(1000).as_deref(), Some("1,000 files"));
    }

    #[test]
    fn a_language_without_the_message_gets_the_english_text_and_number() {
        let english = bundle(Language::En, &[PLURAL]);
        let french = bundle(Language::Fr, &[]);
        assert_eq!(
            translate(&french, &english, "files", &[("count", Value::Count(1000))]).as_deref(),
            Some("1,000 files")
        );
        for language in [Language::Fr, Language::FrCa] {
            assert_eq!(
                text(language, "title-no-tracks", &[]),
                text(Language::En, "title-no-tracks", &[])
            );
        }
    }

    #[test]
    fn a_message_that_fluent_cannot_complete_comes_from_english() {
        let english = bundle(Language::En, &[PLURAL]);
        for source in ["files = { $cuont } fichiers", "files = { NUMBER($count) }"] {
            let french = bundle(Language::Fr, &[source]);
            assert_eq!(
                translate(&french, &english, "files", &[("count", Value::Count(2))]).as_deref(),
                Some("2 files"),
                "{source}"
            );
        }
    }

    #[test]
    fn an_absent_message_and_an_absent_value_give_no_text() {
        let english = bundle(Language::En, &[PLURAL]);
        assert_eq!(translate(&english, &english, "absent", &[]), None);
        assert_eq!(translate(&english, &english, "files", &[]), None);
    }

    #[test]
    fn a_message_keeps_its_key_and_a_cause_has_no_shown_text() {
        let shown = message("title-no-tracks", &[]);
        let english = text(Language::En, "title-no-tracks", &[]);
        assert_eq!(shown.as_str(), english);
        assert_eq!(
            shown.clone().shown(Language::En).as_deref(),
            Some(english.as_str())
        );
        let cause = Message::from("the connection closed");
        assert_eq!(cause.to_string(), "the connection closed");
        assert_eq!(cause.shown(Language::En), None);
    }
}
