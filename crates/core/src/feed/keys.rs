//! The Nostr key fields of a feed and the key rule (ADR 0074).

use musicindex_language::Language;
use serde::Serialize;

use super::links::{Holder, credit_part, join};
use super::{Entry, Feed, Item, Person};
use crate::nostr_events::npub_text;
use crate::text;

/// A key field that does not decode as a Nostr key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BadKey {
    /// The path of the field in the JSON model, such as
    /// `items/2/persons/0/npub`.
    pub field: String,
    /// The place of the key in words.
    pub place: String,
    /// The value of the field.
    pub value: String,
}

/// True when `value` is not empty and is not in the `npub` form.
fn is_bad(value: &str) -> bool {
    !value.is_empty() && npub_text(value).as_deref() != Some(value)
}

#[derive(PartialEq, Eq, Hash)]
enum KeyField {
    Credit,
    Text,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum ItemIdentity<'a> {
    Guid(&'a str),
    // An edit can change each other field, so these items share one identity.
    WithoutGuid,
}

impl<'a> ItemIdentity<'a> {
    fn of(item: &'a Item) -> Self {
        item.guid
            .as_deref()
            .filter(|guid| !guid.is_empty())
            .map_or(Self::WithoutGuid, Self::Guid)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum KeyScope<'a> {
    Channel,
    Track(ItemIdentity<'a>),
    Live(ItemIdentity<'a>),
}

struct Field<'a> {
    scope: KeyScope<'a>,
    kind: KeyField,
    path: String,
    place: KeyPlace<'a>,
    value: &'a str,
}

/// The place of a key field. The walk makes its words only for a key that it
/// reports.
#[derive(Clone, Copy)]
struct KeyPlace<'a> {
    holder: Holder<'a>,
    /// The name of the credit that holds the key, when a credit holds it.
    credit: Option<&'a str>,
}

impl KeyPlace<'_> {
    fn text(self, language: Language) -> String {
        let mut key = text::text(language, "place-nostr-key", &[]);
        if let Some(name) = self.credit {
            key = join(language, &credit_part(language, name), &key);
        }
        self.holder.place(language, &key)
    }
}

fn persons<'a>(
    out: &mut Vec<Field<'a>>,
    scope: KeyScope<'a>,
    path: &str,
    holder: Holder<'a>,
    list: &'a [Entry<Person>],
) {
    for (i, person) in list.iter().enumerate() {
        if let Some(npub) = person.npub.as_deref() {
            let place = KeyPlace {
                holder,
                credit: Some(&person.value.name),
            };
            out.push(Field {
                scope,
                kind: KeyField::Credit,
                path: format!("{path}persons/{i}/npub"),
                place,
                value: npub,
            });
        }
    }
}

/// Each key field of the feed, with its path in the JSON model.
fn fields(feed: &Feed) -> Vec<Field<'_>> {
    let mut out = Vec::new();
    persons(&mut out, KeyScope::Channel, "", Holder::Feed, &feed.persons);
    for (i, txt) in feed.txts.iter().enumerate() {
        if txt.purpose.as_deref() == Some("npub") {
            out.push(Field {
                scope: KeyScope::Channel,
                kind: KeyField::Text,
                path: format!("txts/{i}/value"),
                place: KeyPlace {
                    holder: Holder::Feed,
                    credit: None,
                },
                value: &txt.value.value,
            });
        }
    }
    let episode = crate::medium_problem::is_podcast(feed.medium.as_deref());
    for (j, item) in feed.items.iter().enumerate() {
        let scope = KeyScope::Track(ItemIdentity::of(item));
        persons(
            &mut out,
            scope,
            &format!("items/{j}/"),
            Holder::of_item(Some(j + 1), item.title.as_deref(), episode),
            &item.persons,
        );
    }
    for (j, live) in feed.live_items.iter().enumerate() {
        let scope = KeyScope::Live(ItemIdentity::of(&live.item));
        persons(
            &mut out,
            scope,
            &format!("live_items/{j}/"),
            Holder::LiveItem(live.item.title.as_deref()),
            &live.item.persons,
        );
    }
    out
}

impl Feed {
    /// Each invalid key field of the feed (ADR 0378 item 5).
    #[must_use]
    pub fn bad_keys(&self, language: Language) -> Vec<BadKey> {
        self.new_bad_keys(language, || None)
    }

    /// The text of each key field of the feed.
    #[must_use]
    pub fn key_texts(&self) -> Vec<String> {
        fields(self)
            .into_iter()
            .map(|field| field.value.to_owned())
            .collect()
    }

    /// Each invalid key field that the hosted feed does not have (ADR 0378 item 5).
    pub fn new_bad_keys(
        &self,
        language: Language,
        read_hosted: impl FnOnce() -> Option<Self>,
    ) -> Vec<BadKey> {
        let bad: Vec<_> = fields(self)
            .into_iter()
            .filter(|field| is_bad(field.value))
            .collect();
        if bad.is_empty() {
            return Vec::new();
        }
        let hosted = read_hosted();
        let mut previous = std::collections::HashMap::<_, usize>::new();
        for field in hosted.iter().flat_map(fields) {
            *previous
                .entry((field.scope, field.kind, field.value))
                .or_default() += 1;
        }
        bad.into_iter()
            .filter_map(|field| {
                let key = (field.scope, field.kind, field.value);
                if let Some(count) = previous.get_mut(&key).filter(|count| **count > 0) {
                    *count -= 1;
                    return None;
                }
                Some(BadKey {
                    field: field.path,
                    place: field.place.text(language),
                    value: field.value.to_owned(),
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feed::{Item, LiveItem, Txt};
    use crate::nostr_events::test_npub;

    fn person(npub: Option<&str>) -> Entry<Person> {
        Entry::new(Person {
            name: "A".to_owned(),
            npub: npub.map(str::to_owned),
            ..Person::default()
        })
    }

    #[test]
    fn each_bad_key_field_has_its_model_path() {
        let good = test_npub(1);
        let good = good.as_str();
        let item = |npub| {
            Entry::new(Item {
                persons: vec![person(npub)],
                ..Item::default()
            })
        };
        let feed = Feed {
            persons: vec![person(Some(good)), person(Some("npub1xyz")), person(None)],
            txts: vec![
                Entry::new(Txt {
                    value: "other".to_owned(),
                    purpose: Some("proof".to_owned()),
                }),
                Entry::new(Txt {
                    value: "nsec1abc".to_owned(),
                    purpose: Some("npub".to_owned()),
                }),
            ],
            items: vec![item(None), item(Some("zzz")), item(Some(""))],
            live_items: vec![Entry::new(LiveItem {
                item: Item {
                    persons: vec![person(Some("bad"))],
                    ..Item::default()
                },
                ..LiveItem::default()
            })],
            ..Feed::default()
        };
        let fields: Vec<_> = feed
            .bad_keys(Language::En)
            .into_iter()
            .map(|b| b.field)
            .collect();
        assert_eq!(
            fields,
            [
                "persons/1/npub",
                "txts/1/value",
                "items/1/persons/0/npub",
                "live_items/0/persons/0/npub"
            ]
        );
    }
}
