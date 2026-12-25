//! Stores person feed links, confirmations, and declined credits.

use std::collections::HashSet;

use rusqlite::{OptionalExtension, params};

use crate::collection::{Collection, CollectionError, CollectionErrorKind, FeedId, FeedRow, now};
use crate::people::{PersonId, check_person, clear_merge_undo};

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
