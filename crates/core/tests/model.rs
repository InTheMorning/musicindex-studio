//! Edits of a draft through the JSON model with entry keys (ADR 0022).

use studio_core::collection::{Collection, DraftRow, FeedId};
use studio_core::feed::{AlternateEnclosure, Enclosure, Entry, Feed, Item, Person, Source};
use studio_core::inventory::Hosts;
use studio_core::library::Library;
use studio_core::pipeline::{self, PipelineErrorKind};

const FEED: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<rss version=\"2.0\" xmlns:podcast=\"https://podcastindex.org/namespace/1.0\" xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\">
  <channel>
    <title>Album</title>
    <description>Old words</description>
    <podcast:guid>917393e3-1b1e-5cef-ace4-edaa54e1f810</podcast:guid>
    <item>
      <title>One</title>
      <guid isPermaLink=\"false\">track-1</guid>
      <itunes:explicit>false</itunes:explicit>
    </item>
    <item>
      <title>Two</title>
      <guid>track-2</guid>
      <podcast:season>2</podcast:season>
    </item>
  </channel>
</rss>
";

/// A collection with one feed. The draft of the feed holds [`FEED`].
fn draft() -> (Collection, FeedId) {
    let mut collection = Collection::open_in_memory().unwrap();
    let id = collection.add_feed(None, None).unwrap();
    let row = DraftRow {
        base_version: None,
        base_xml: FEED.as_bytes().to_vec(),
        draft_xml: FEED.as_bytes().to_vec(),
    };
    collection.save_draft(id, &row).unwrap();
    (collection, id)
}

/// The model as the UI gets it: JSON.
fn sent(feed: &Feed) -> Feed {
    serde_json::from_value(serde_json::to_value(feed).unwrap()).unwrap()
}

fn draft_text(collection: &Collection, id: FeedId) -> String {
    String::from_utf8(collection.draft(id).unwrap().unwrap().draft_xml).unwrap()
}

#[test]
fn each_entry_in_json_has_its_key_and_a_new_entry_has_none() {
    let (collection, id) = draft();
    let (feed, _) = pipeline::draft_model(&collection, id).unwrap();
    let json = serde_json::to_value(&feed).unwrap();
    assert_eq!(json["items"][0]["key"], 0);
    assert_eq!(json["items"][1]["key"], 1);
    assert_eq!(json["items"][1]["title"], "Two");
    let new = serde_json::to_value(Entry::new(Item::default())).unwrap();
    assert!(new.get("key").is_none());
}

#[test]
fn one_changed_field_changes_only_its_element() {
    let (collection, id) = draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    model.items[1].title = Some("Two (live)".to_owned());
    pipeline::replace_model(&collection, id, &revision, model).unwrap();
    assert_eq!(
        draft_text(&collection, id),
        FEED.replace("<title>Two</title>", "<title>Two (live)</title>")
    );
}

#[test]
fn a_moved_entry_keeps_the_elements_that_the_core_does_not_model() {
    let (collection, id) = draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    model.items.swap(0, 1);
    let (moved, _) = pipeline::replace_model(&collection, id, &revision, model).unwrap();
    assert_eq!(moved.items[0].title.as_deref(), Some("Two"));
    let text = draft_text(&collection, id);
    let two = text.find("<title>Two</title>").unwrap();
    let season = text.find("<podcast:season>2</podcast:season>").unwrap();
    let one = text.find("<title>One</title>").unwrap();
    let explicit = text
        .find("<itunes:explicit>false</itunes:explicit>")
        .unwrap();
    let guid = text
        .find("<guid isPermaLink=\"false\">track-1</guid>")
        .unwrap();
    assert!(two < season && season < one && one < guid && guid < explicit);
}

#[test]
fn an_entry_that_is_not_sent_goes_out_and_a_new_entry_gets_a_guid() {
    let (collection, id) = draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    model.items.remove(0);
    model.items.push(Entry::new(Item {
        title: Some("Three".to_owned()),
        ..Item::default()
    }));
    let (changed, _) = pipeline::replace_model(&collection, id, &revision, model).unwrap();
    let titles: Vec<_> = changed.items.iter().map(|i| i.title.clone()).collect();
    assert_eq!(titles, [Some("Two".to_owned()), Some("Three".to_owned())]);
    let guid = changed.items[1].guid.as_deref().unwrap();
    assert_eq!(uuid::Uuid::parse_str(guid).unwrap().get_version_num(), 4);
    assert!(
        draft_text(&collection, id).contains(&format!("<guid isPermaLink=\"false\">{guid}</guid>"))
    );
    assert!(!draft_text(&collection, id).contains("track-1"));
}

#[test]
fn three_new_tracks_get_dates_one_second_apart_in_release_order() {
    let (collection, id) = draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    model.items.clear();
    for title in ["First", "Second", "Third"] {
        model.items.push(Entry::new(Item {
            title: Some(title.into()),
            ..Item::default()
        }));
    }
    let (saved, _) = pipeline::replace_model(&collection, id, &revision, model).unwrap();
    let dates: Vec<_> = saved
        .items
        .iter()
        .map(|entry| {
            studio_core::datetime::parse_rfc2822(entry.value.pub_date.as_deref().unwrap())
                .unwrap()
                .seconds
        })
        .collect();
    assert_eq!(
        dates[0] - dates[1],
        1,
        "ADR 0304 item 2: the first new track must be one second newer; fix apply_new_item_dates."
    );
    assert_eq!(
        dates[1] - dates[2],
        1,
        "ADR 0304 item 2: each next track must be one second older; fix apply_new_item_dates."
    );
    let now = i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    )
    .unwrap();
    assert!(
        (0..=1).contains(&(now - dates[0])),
        "ADR 0304 item 2: the first new track gets the time of the save, and no date is in the future. Fix apply_new_item_dates."
    );
}

#[test]
fn a_new_track_keeps_its_sent_date() {
    let (collection, id) = draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    model.items.push(Entry::new(Item {
        title: Some("Dated".into()),
        pub_date_time: Some("2026-09-26T04:20:00Z".into()),
        ..Item::default()
    }));
    let (saved, _) = pipeline::replace_model(&collection, id, &revision, model).unwrap();
    assert_eq!(
        saved.items.last().unwrap().value.pub_date.as_deref(),
        Some("Sat, 26 Sep 2026 04:20:00 +0000"),
        "ADR 0304 item 3: a model date must stay; fix apply_new_item_dates."
    );
}

#[test]
fn adding_a_track_keeps_dates_of_existing_tracks() {
    let (collection, id) = draft();
    let original = FEED.replace(
        "<title>One</title>",
        "<title>One</title><pubDate>Fri, 30 Oct 2026 20:00:00 +0000</pubDate>",
    );
    let row = collection.draft(id).unwrap().unwrap();
    collection
        .save_draft(
            id,
            &DraftRow {
                base_xml: original.as_bytes().to_vec(),
                draft_xml: original.as_bytes().to_vec(),
                ..row
            },
        )
        .unwrap();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    model.items.push(Entry::new(Item {
        title: Some("Three".into()),
        ..Item::default()
    }));
    let (saved, _) = pipeline::replace_model(&collection, id, &revision, model).unwrap();
    assert_eq!(
        saved.items[0].value.pub_date.as_deref(),
        Some("Fri, 30 Oct 2026 20:00:00 +0000"),
        "ADR 0304 item 3: keep the existing track date; fix apply_new_item_dates."
    );
    assert!(
        saved.items[2].value.pub_date.is_some(),
        "ADR 0304 item 3: date the added track; fix apply_new_item_dates."
    );
}

#[test]
fn an_unknown_or_repeated_key_gives_an_error_and_the_draft_stays() {
    let (collection, id) = draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut json = serde_json::to_value(&feed).unwrap();
    json["items"][1]["key"] = 7.into();
    let unknown: Feed = serde_json::from_value(json).unwrap();
    let mut repeated = sent(&feed);
    repeated.items[1] = repeated.items[0].clone();
    for model in [unknown, repeated] {
        let error = pipeline::replace_model(&collection, id, &revision, model).unwrap_err();
        assert_eq!(error.kind(), PipelineErrorKind::InvalidModel);
        assert_eq!(draft_text(&collection, id), FEED);
    }
}

#[test]
fn a_model_from_a_previous_revision_gives_an_error() {
    let (collection, id) = draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut first = sent(&feed);
    first.title = Some("New".to_owned());
    pipeline::replace_model(&collection, id, &revision, first).unwrap();
    let saved = draft_text(&collection, id);
    let error = pipeline::replace_model(&collection, id, &revision, sent(&feed)).unwrap_err();
    assert_eq!(error.kind(), PipelineErrorKind::StaleRevision);
    assert_eq!(draft_text(&collection, id), saved);
}

#[test]
fn a_changed_feed_guid_or_item_guid_gives_an_error() {
    let (collection, id) = draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut feed_guid = sent(&feed);
    feed_guid.podcast_guid = Some("other".to_owned());
    let mut item_guid = sent(&feed);
    item_guid.items[0].guid = Some("other".to_owned());
    for model in [feed_guid, item_guid] {
        let error = pipeline::replace_model(&collection, id, &revision, model).unwrap_err();
        assert_eq!(error.kind(), PipelineErrorKind::InvalidModel);
    }
    assert_eq!(draft_text(&collection, id), FEED);
}

#[test]
fn a_cleared_text_field_removes_its_element() {
    let (collection, id) = draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut json = serde_json::to_value(&feed).unwrap();
    json["description"] = serde_json::Value::Null;
    let model: Feed = serde_json::from_value(json).unwrap();
    pipeline::replace_model(&collection, id, &revision, model).unwrap();
    assert!(!draft_text(&collection, id).contains("description"));
}

/// A field that the user clears and types again gives a diff of its text
/// only (ADR 0031).
#[test]
fn a_cleared_description_that_is_typed_again_changes_only_its_text_in_the_diff() {
    let (collection, id) = draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut json = serde_json::to_value(&feed).unwrap();
    json["description"] = serde_json::Value::Null;
    let cleared: Feed = serde_json::from_value(json).unwrap();
    let (feed, revision) = pipeline::replace_model(&collection, id, &revision, cleared).unwrap();
    let mut model = sent(&feed);
    model.description = Some("New words".to_owned());
    pipeline::replace_model(&collection, id, &revision, model).unwrap();
    // The feed of this test has no library file and no draft operation, so
    // an empty set of hosts and a library with no release folder give the
    // same diff as before (ADR 0036 item 14).
    let hosts = Hosts::new();
    let library_dir = tempfile::tempdir().unwrap();
    let library = Library::open(library_dir.path()).unwrap();
    let diff = pipeline::diff(&collection, &hosts, &library, id).unwrap();
    let added: Vec<&str> = diff
        .unified
        .lines()
        .filter(|l| l.starts_with('+') && !l.starts_with("+++"))
        .collect();
    let removed: Vec<&str> = diff
        .unified
        .lines()
        .filter(|l| l.starts_with('-') && !l.starts_with("---"))
        .collect();
    assert_eq!(
        added,
        ["+    <description>New words</description>"],
        "{}",
        diff.unified
    );
    assert_eq!(
        removed,
        ["-    <description>Old words</description>"],
        "{}",
        diff.unified
    );
    // The removed line and the added line are adjacent. The description
    // does not move to a different line (ADR 0031).
    assert!(
        diff.unified.contains(
            "-    <description>Old words</description>\n+    <description>New words</description>"
        ),
        "{}",
        diff.unified
    );
}

#[test]
fn a_new_track_gets_the_indentation_of_the_other_tracks() {
    let (collection, id) = draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    model.items.push(Entry::new(Item {
        title: Some("Three".to_owned()),
        enclosure: Some(Enclosure {
            url: Some("https://music.example/3.mp3".to_owned()),
            length: Some("10".to_owned()),
            media_type: Some("audio/mpeg".to_owned()),
        }),
        ..Item::default()
    }));
    let (changed, _) = pipeline::replace_model(&collection, id, &revision, model).unwrap();
    let guid = changed.items[2].guid.as_deref().unwrap();
    let expected = format!(
        "      <podcast:season>2</podcast:season>\n      <podcast:episode>2</podcast:episode>\n      \
         <itunes:episode>2</itunes:episode>\n    </item>\n    \
         <item>\n      <title>Three</title>\n      \
         <guid isPermaLink=\"false\">{guid}</guid>\n      \
         <enclosure url=\"https://music.example/3.mp3\" length=\"10\" type=\"audio/mpeg\"/>"
    );
    let text = draft_text(&collection, id);
    assert!(text.contains(&expected), "{text}");
    assert!(
        changed.items[2].value.pub_date.is_some(),
        "ADR 0304 item 2: a new track must get pubDate; fix apply_new_item_dates."
    );
}

#[test]
fn a_change_of_sequence_numbers_the_tracks_and_keeps_the_dates() {
    let (collection, id) = draft();
    let with_numbers = FEED
        .replace(
            "<title>One</title>",
            "<title>One</title>\n      <pubDate>Thu, 01 Oct 2026 00:00:00 GMT</pubDate>\n      <podcast:episode display=\"A1\">1</podcast:episode>",
        )
        .replace("<title>Two</title>", "<title>Two</title>\n      <podcast:episode>2</podcast:episode>");
    let row = DraftRow {
        base_version: None,
        base_xml: with_numbers.as_bytes().to_vec(),
        draft_xml: with_numbers.as_bytes().to_vec(),
    };
    collection.save_draft(id, &row).unwrap();

    // A change of a field is not a change of sequence.
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    model.title = Some("Album 2".to_owned());
    let (feed, revision) = pipeline::replace_model(&collection, id, &revision, model).unwrap();
    assert_eq!(feed.items[0].episode.as_deref(), Some("1"));

    let mut model = sent(&feed);
    model.items.swap(0, 1);
    let (moved, _) = pipeline::replace_model(&collection, id, &revision, model).unwrap();
    let numbers: Vec<_> = moved
        .items
        .iter()
        .map(|i| (i.title.clone().unwrap(), i.episode.clone().unwrap()))
        .collect();
    assert_eq!(
        numbers,
        [
            ("Two".to_owned(), "1".to_owned()),
            ("One".to_owned(), "2".to_owned())
        ]
    );
    let text = draft_text(&collection, id);
    assert!(text.contains("<podcast:episode display=\"A1\">2</podcast:episode>"));
    assert!(text.contains("<pubDate>Thu, 01 Oct 2026 00:00:00 GMT</pubDate>"));
    assert_eq!(
        moved.items[1].pub_date.as_deref(),
        Some("Thu, 01 Oct 2026 00:00:00 GMT")
    );
}

/// ADR 0079: the human test of task 028 removed the first track of a feed
/// with only `itunes:episode`. The other track kept `itunes:episode` 2 and
/// got `podcast:episode` 1. The core now sets the two numbers together.
#[test]
fn a_change_of_sequence_sets_the_two_track_numbers() {
    let (collection, id) = draft();
    let with_numbers = FEED
        .replace(
            "<title>One</title>",
            "<title>One</title>\n      <itunes:episode>1</itunes:episode>",
        )
        .replace(
            "<title>Two</title>",
            "<title>Two</title>\n      <itunes:episode>2</itunes:episode>",
        );
    let row = DraftRow {
        base_version: None,
        base_xml: with_numbers.as_bytes().to_vec(),
        draft_xml: with_numbers.as_bytes().to_vec(),
    };
    collection.save_draft(id, &row).unwrap();

    // A change of a field adds no number and changes no number.
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    assert_eq!(feed.items[1].itunes_episode.as_deref(), Some("2"));
    let mut model = sent(&feed);
    model.title = Some("Album 2".to_owned());
    let (feed, revision) = pipeline::replace_model(&collection, id, &revision, model).unwrap();
    assert_eq!(feed.items[1].episode, None);
    assert_eq!(feed.items[1].itunes_episode.as_deref(), Some("2"));
    assert!(!draft_text(&collection, id).contains("podcast:episode"));

    // A removal changes the sequence. The track that stays gets 1 twice.
    let mut model = sent(&feed);
    model.items.remove(0);
    let (removed, _) = pipeline::replace_model(&collection, id, &revision, model).unwrap();
    assert_eq!(removed.items[0].episode.as_deref(), Some("1"));
    assert_eq!(removed.items[0].itunes_episode.as_deref(), Some("1"));
    let text = draft_text(&collection, id);
    assert!(
        text.contains("<itunes:episode>1</itunes:episode>"),
        "{text}"
    );
    assert!(
        text.contains("<podcast:episode>1</podcast:episode>"),
        "{text}"
    );
    assert!(
        !text.contains("<itunes:episode>2</itunes:episode>"),
        "{text}"
    );
}

/// Task 019a: a new track with two alternate enclosures puts them directly
/// after the enclosure, each on its own line and indent (ADR 0031,
/// ADR 0033 item 6).
#[test]
fn a_new_track_puts_its_alternate_enclosures_after_the_enclosure() {
    let (collection, id) = draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    model.items.push(Entry::new(Item {
        title: Some("Three".to_owned()),
        enclosure: Some(Enclosure {
            url: Some("https://music.example/3.mp3".to_owned()),
            length: Some("10".to_owned()),
            media_type: Some("audio/mpeg".to_owned()),
        }),
        alternate_enclosures: vec![
            Entry::new(AlternateEnclosure {
                media_type: Some("audio/flac".to_owned()),
                title: Some("Lossless (FLAC)".to_owned()),
                sources: vec![Entry::new(Source {
                    uri: Some("https://music.example/3.flac".to_owned()),
                    ..Source::default()
                })],
                ..AlternateEnclosure::default()
            }),
            Entry::new(AlternateEnclosure {
                media_type: Some("audio/mpeg".to_owned()),
                title: Some("MP3".to_owned()),
                default: Some("true".to_owned()),
                sources: vec![Entry::new(Source {
                    uri: Some("https://music.example/3-alt.mp3".to_owned()),
                    ..Source::default()
                })],
                ..AlternateEnclosure::default()
            }),
        ],
        ..Item::default()
    }));
    let (changed, _) = pipeline::replace_model(&collection, id, &revision, model).unwrap();
    let guid = changed.items[2].guid.as_deref().unwrap();
    let expected = format!(
        "      <podcast:season>2</podcast:season>\n      <podcast:episode>2</podcast:episode>\n      \
         <itunes:episode>2</itunes:episode>\n    </item>\n    \
         <item>\n      <title>Three</title>\n      \
         <guid isPermaLink=\"false\">{guid}</guid>\n      \
         <enclosure url=\"https://music.example/3.mp3\" length=\"10\" type=\"audio/mpeg\"/>\n      \
         <podcast:alternateEnclosure type=\"audio/flac\" title=\"Lossless (FLAC)\">\n        \
         <podcast:source uri=\"https://music.example/3.flac\"/>\n      \
         </podcast:alternateEnclosure>\n      \
         <podcast:alternateEnclosure type=\"audio/mpeg\" title=\"MP3\" default=\"true\">\n        \
         <podcast:source uri=\"https://music.example/3-alt.mp3\"/>\n      \
         </podcast:alternateEnclosure>"
    );
    let text = draft_text(&collection, id);
    assert!(text.contains(&expected), "{text}");
    assert!(
        changed.items[2].value.pub_date.is_some(),
        "ADR 0304 item 2: a new track with alternate enclosures must get pubDate; fix apply_new_item_dates."
    );
}

const VALUE_FEED: &str = "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\">
  <channel>
    <title>Album</title>
    <podcast:value type=\"lightning\" method=\"keysend\">
      <podcast:valueRecipient name=\"Ann\" type=\"node\" address=\"02aa\" split=\"90\" />
      <podcast:valueRecipient name=\"Bob\" type=\"node\" address=\"02bb\" split=\"10\" customKey=\"7629169\" customValue=\"x\" />
    </podcast:value>
    <item>
      <title>One</title>
      <guid>track-1</guid>
      <podcast:value type=\"lightning\" method=\"keysend\">
        <podcast:valueRecipient name=\"Ann\" type=\"node\" address=\"02aa\" split=\"100\" />
        <podcast:valueTimeSplit startTime=\"60\" duration=\"30\" remotePercentage=\"95\">
          <podcast:remoteItem feedGuid=\"f-1\" itemGuid=\"i-1\" />
        </podcast:valueTimeSplit>
      </podcast:value>
    </item>
  </channel>
</rss>";

fn value_draft() -> (Collection, FeedId) {
    let (collection, id) = draft();
    let row = DraftRow {
        base_version: None,
        base_xml: VALUE_FEED.as_bytes().to_vec(),
        draft_xml: VALUE_FEED.as_bytes().to_vec(),
    };
    collection.save_draft(id, &row).unwrap();
    (collection, id)
}

#[test]
fn one_changed_recipient_changes_only_its_element() {
    let (collection, id) = value_draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    model.values[0].recipients[1].split = Some("20".to_owned());
    pipeline::replace_model(&collection, id, &revision, model).unwrap();
    assert_eq!(
        draft_text(&collection, id),
        VALUE_FEED.replace(
            "address=\"02bb\" split=\"10\"",
            "address=\"02bb\" split=\"20\""
        )
    );
}

#[test]
fn a_value_time_split_goes_to_json_and_back_with_no_change() {
    let (collection, id) = value_draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let json = serde_json::to_value(&feed).unwrap();
    let split = &json["items"][0]["values"][0]["time_splits"][0];
    assert_eq!(split["key"], 0);
    assert_eq!(split["start_time"], "60");
    assert_eq!(split["remote_items"][0]["feed_guid"], "f-1");
    let (back, _) = pipeline::replace_model(&collection, id, &revision, sent(&feed)).unwrap();
    assert_eq!(back, feed);
    assert_eq!(draft_text(&collection, id), VALUE_FEED);
}

#[test]
fn a_new_recipient_gets_the_attribute_sequence_of_the_source() {
    let (collection, id) = draft();
    let source = VALUE_FEED.replace(
        "name=\"Ann\" type=\"node\" address=\"02aa\" split=\"90\"",
        "address=\"02aa\" split=\"90\" name=\"Ann\" type=\"node\"",
    );
    let row = DraftRow {
        base_version: None,
        base_xml: source.as_bytes().to_vec(),
        draft_xml: source.as_bytes().to_vec(),
    };
    collection.save_draft(id, &row).unwrap();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    model.values[0]
        .recipients
        .push(Entry::new(studio_core::feed::Recipient {
            name: Some("Cy".to_owned()),
            recipient_type: Some("node".to_owned()),
            address: Some("02cc".to_owned()),
            split: Some("5".to_owned()),
            fee: Some("true".to_owned()),
            ..Default::default()
        }));
    pipeline::replace_model(&collection, id, &revision, model).unwrap();
    let text = draft_text(&collection, id);
    assert!(
        text.contains("<podcast:valueRecipient address=\"02cc\" split=\"5\" name=\"Cy\" type=\"node\" fee=\"true\" />"),
        "{text}"
    );
}

/// Task 019 visual check: the hosted items have `itunes:duration` and
/// `podcast:episode` after the enclosure. A new lossless track takes that
/// sequence, and its alternate enclosures still go directly after the
/// enclosure (ADR 0031 item 2, ADR 0033 item 6).
#[test]
fn a_new_track_puts_its_alternate_enclosures_before_its_duration() {
    const HOSTED: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<rss version=\"2.0\" xmlns:podcast=\"https://podcastindex.org/namespace/1.0\" xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\">
  <channel>
    <title>Album</title>
    <item>
      <title>One</title>
      <guid isPermaLink=\"false\">track-1</guid>
      <enclosure url=\"https://music.example/1.mp3\" length=\"10\" type=\"audio/mpeg\"/>
      <itunes:duration>00:01:00</itunes:duration>
      <podcast:episode>1</podcast:episode>
    </item>
  </channel>
</rss>
";
    let mut collection = Collection::open_in_memory().unwrap();
    let id = collection.add_feed(None, None).unwrap();
    let row = DraftRow {
        base_version: None,
        base_xml: HOSTED.as_bytes().to_vec(),
        draft_xml: HOSTED.as_bytes().to_vec(),
    };
    collection.save_draft(id, &row).unwrap();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    model.items.push(Entry::new(Item {
        title: Some("Two".to_owned()),
        enclosure: Some(Enclosure {
            url: Some("https://music.example/2.mp3".to_owned()),
            length: Some("20".to_owned()),
            media_type: Some("audio/mpeg".to_owned()),
        }),
        duration_seconds: Some(120),
        alternate_enclosures: vec![Entry::new(AlternateEnclosure {
            media_type: Some("audio/flac".to_owned()),
            title: Some("Lossless (FLAC)".to_owned()),
            sources: vec![Entry::new(Source {
                uri: Some("https://music.example/2.flac".to_owned()),
                ..Source::default()
            })],
            ..AlternateEnclosure::default()
        })],
        ..Item::default()
    }));
    let (changed, _) = pipeline::replace_model(&collection, id, &revision, model).unwrap();
    let guid = changed.items[1].guid.as_deref().unwrap();
    let expected = format!(
        "    <item>\n      <title>Two</title>\n      \
         <guid isPermaLink=\"false\">{guid}</guid>\n      \
         <enclosure url=\"https://music.example/2.mp3\" length=\"20\" type=\"audio/mpeg\"/>\n      \
         <podcast:alternateEnclosure type=\"audio/flac\" title=\"Lossless (FLAC)\">\n        \
         <podcast:source uri=\"https://music.example/2.flac\"/>\n      \
         </podcast:alternateEnclosure>\n      \
         <itunes:duration>00:02:00</itunes:duration>"
    );
    let text = draft_text(&collection, id);
    assert!(text.contains(&expected), "{text}");
    assert!(
        changed.items[1].value.pub_date.is_some(),
        "ADR 0304 item 2: a new track with a duration must get pubDate; fix apply_new_item_dates."
    );
}

// ---- The group of a credit role (ADR 0112) ----

/// A person with the given name, role and group.
fn credit(name: &str, role: Option<&str>, group: Option<&str>) -> Entry<Person> {
    Entry::new(Person {
        name: name.to_owned(),
        role: role.map(str::to_owned),
        group: group.map(str::to_owned),
        ..Person::default()
    })
}

#[test]
fn a_new_credit_with_a_role_of_the_list_gets_the_wire_role_and_group() {
    let (collection, id) = draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    model.persons.push(credit("Ann", Some("Vocalist"), None));
    model
        .persons
        .push(credit("Bob", Some("Editor"), Some("Video Post-Production")));
    model.items[0]
        .persons
        .push(credit("Cy", Some("Composer"), Some("Music")));
    pipeline::replace_model(&collection, id, &revision, model).unwrap();
    let text = draft_text(&collection, id);
    assert!(
        text.contains(">Ann</podcast:person>")
            && text.contains("role=\"vocalist\" group=\"music\""),
        "ADR 0112 item 4: a role of the list must get its group at the draft save. Check apply_role_group. {text}"
    );
    assert!(
        text.contains("role=\"editor\" group=\"video post-production\""),
        "ADR 0112 item 4: a sent group of the role must stay. Check apply_role_group. {text}"
    );
    assert!(
        text.contains("role=\"composer\" group=\"audio post-production\""),
        "ADR 0112 item 4: a group that is not a group of the role must become the first group. Check apply_role_group. {text}"
    );
}

/// musicindex ADR 0162 R-LANG-10 item 4: MSP 2.0 writes a group with hyphens.
#[test]
fn a_credit_with_a_group_with_hyphens_keeps_its_group_at_the_draft_save() {
    let (collection, id) = draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    model
        .persons
        .push(credit("Ann", Some("Editor"), Some("Video Post-Production")));
    model
        .persons
        .push(credit("Bob", Some("Editor"), Some("video-post-production")));
    pipeline::replace_model(&collection, id, &revision, model).unwrap();
    let text = draft_text(&collection, id);
    assert_eq!(
        text.matches("role=\"editor\" group=\"video post-production\"")
            .count(),
        2,
        "musicindex ADR 0162 R-LANG-10 items 4 and 5: a new credit must keep the group that the feed text names. Use roles::group_of_role in apply_role_group. {text}"
    );

    // The hosted feed has the form with hyphens, and the user changes Ann only.
    let mut row = collection.draft(id).unwrap().unwrap();
    row.draft_xml = text
        .replace("video post-production", "video-post-production")
        .into_bytes();
    collection.save_draft(id, &row).unwrap();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    let ann = model
        .persons
        .iter_mut()
        .find(|entry| entry.value.name == "Ann")
        .unwrap();
    ann.value.role = Some("assistant editor".to_owned());
    pipeline::replace_model(&collection, id, &revision, model).unwrap();
    let text = draft_text(&collection, id);
    assert!(
        text.contains("role=\"assistant editor\" group=\"video post-production\"")
            && text.contains("role=\"editor\" group=\"video-post-production\""),
        "ADR 0378 items 16 and 17: a changed credit gets the group name of the list, and a credit that does not change keeps its bytes. {text}"
    );
}

#[test]
fn a_credit_that_the_user_does_not_change_keeps_its_bytes() {
    let (collection, id) = draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    model.persons.push(credit("Ann", Some("Vocalist"), None));
    pipeline::replace_model(&collection, id, &revision, model).unwrap();
    // Put a role of the list with no group and a mixed case into the draft
    // text, as an older feed has it.
    let mut row = collection.draft(id).unwrap().unwrap();
    let text = String::from_utf8(row.draft_xml.clone())
        .unwrap()
        .replace("role=\"vocalist\" group=\"music\"", "role=\"Vocalist\"");
    row.draft_xml = text.clone().into_bytes();
    collection.save_draft(id, &row).unwrap();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    model.items[0].title = Some("One (live)".to_owned());
    pipeline::replace_model(&collection, id, &revision, model).unwrap();
    let after = draft_text(&collection, id);
    assert!(
        after.contains("role=\"Vocalist\"") && !after.contains("group=\"music\""),
        "ADR 0012 and ADR 0112 item 4: a credit that does not change must keep its bytes. Check that apply_role_group skips it. {after}"
    );
}

#[test]
fn a_role_that_is_not_of_the_list_keeps_its_sent_role_and_group() {
    let (collection, id) = draft();
    let (feed, revision) = pipeline::draft_model(&collection, id).unwrap();
    let mut model = sent(&feed);
    model
        .persons
        .push(credit("Dee", Some("Field Recordist"), Some("Sound")));
    pipeline::replace_model(&collection, id, &revision, model).unwrap();
    let text = draft_text(&collection, id);
    assert!(
        text.contains("role=\"field recordist\"") && text.contains("group=\"sound\""),
        "ADR 0112 items 4 and 5: a changed role that is not of the list keeps its text and its group, in lowercase. Check apply_role_group. {text}"
    );
}
