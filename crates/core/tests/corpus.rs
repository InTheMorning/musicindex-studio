//! Round-trip tests over the corpus of published feeds (ADR 0012).
//!
//! `corpus/manifest.json` records the source URL, the fetch time and the
//! SHA-256 of each file.

use musicindex_language::Language;
use std::fs;
use std::path::PathBuf;

use studio_core::feed::Feed;
use studio_core::xml::Document;

fn corpus() -> Vec<(String, Vec<u8>)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/corpus");
    let mut files: Vec<_> = fs::read_dir(&dir)
        .expect("corpus directory")
        .map(|e| e.expect("corpus entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "xml"))
        .collect();
    files.sort();
    assert!(files.len() >= 20, "the corpus has {} files", files.len());
    files
        .into_iter()
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            (name, fs::read(&p).expect("corpus file"))
        })
        .collect()
}

#[test]
fn each_corpus_feed_writes_the_same_bytes_after_a_read() {
    for (name, bytes) in corpus() {
        let doc = Document::parse_bytes(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(
            doc.write().as_bytes() == bytes,
            "{name}: tree round trip changed bytes"
        );
    }
}

#[test]
fn each_corpus_feed_writes_the_same_bytes_after_a_projection() {
    for (name, bytes) in corpus() {
        let mut doc = Document::parse_bytes(&bytes).unwrap();
        let feed = Feed::read(&doc).unwrap_or_else(|e| panic!("{name}: {e}"));
        feed.write(&mut doc).unwrap();
        assert!(
            doc.write().as_bytes() == bytes,
            "{name}: model round trip changed bytes"
        );
    }
}

#[test]
fn each_corpus_feed_writes_the_same_bytes_after_a_json_round_trip() {
    for (name, bytes) in corpus() {
        let mut doc = Document::parse_bytes(&bytes).unwrap();
        let draft = Feed::read(&doc).unwrap();
        let json = serde_json::to_string(&draft).unwrap();
        let mut sent: Feed = serde_json::from_str(&json).unwrap_or_else(|e| panic!("{name}: {e}"));
        sent.adopt(&draft).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(sent, draft, "{name}: the JSON model is different");
        sent.write(&mut doc).unwrap();
        assert!(
            doc.write().as_bytes() == bytes,
            "{name}: JSON round trip changed bytes"
        );
    }
}

/// The evidence of ADR 0023: one corpus feed has an address with no scheme.
#[test]
fn one_corpus_feed_has_a_bad_address() {
    let bad: Vec<(String, Vec<String>)> = corpus()
        .into_iter()
        .map(|(name, bytes)| {
            let feed = Feed::read(&Document::parse_bytes(&bytes).unwrap()).unwrap();
            let fields = feed
                .bad_addresses(Language::En)
                .into_iter()
                .map(|b| b.field)
                .collect();
            (name, fields)
        })
        .filter(|(_, fields): &(String, Vec<String>)| !fields.is_empty())
        .collect();
    assert_eq!(
        bad,
        [(
            "musicsideproject-publisher-strange-love.xml".to_owned(),
            vec!["link".to_owned()]
        )]
    );
}

#[test]
fn the_corpus_has_value_time_splits_live_items_and_publishers() {
    let feeds: Vec<Feed> = corpus()
        .iter()
        .map(|(_, b)| Feed::read(&Document::parse_bytes(b).unwrap()).unwrap())
        .collect();
    let splits = feeds
        .iter()
        .flat_map(|f| {
            f.items
                .iter()
                .map(|i| &i.value)
                .chain(f.live_items.iter().map(|l| &l.item))
        })
        .flat_map(|i| i.values.iter())
        .map(|v| v.time_splits.len())
        .sum::<usize>();
    assert!(splits > 0, "no podcast:valueTimeSplit in the corpus");
    assert!(feeds.iter().any(|f| !f.live_items.is_empty()));
    assert!(feeds.iter().any(|f| f.publisher.is_some()));
    assert!(feeds.iter().any(|f| f.medium.as_deref() == Some("musicL")));
}

#[test]
fn the_corpus_has_persons_transcripts_fundings_and_self_links() {
    let feeds: Vec<Feed> = corpus()
        .iter()
        .map(|(_, b)| Feed::read(&Document::parse_bytes(b).unwrap()).unwrap())
        .collect();
    let items = || feeds.iter().flat_map(|f| f.items.iter());
    assert!(feeds.iter().any(|f| !f.persons.is_empty()));
    assert!(feeds.iter().any(|f| !f.fundings.is_empty()));
    assert!(feeds.iter().any(|f| f.self_url().is_some()));
    assert!(items().any(|i| !i.transcripts.is_empty()));
    assert!(items().any(|i| i.enclosure.is_some() && i.guid.is_some()));
}

/// Task 019a: the core reads `podcast:alternateEnclosure` and its
/// `podcast:source`, with the attributes that the Jimmy V feed has
/// (ADR 0033).
#[test]
fn the_jimmy_v_feed_has_alternate_enclosures_with_their_type_length_bitrate_and_source() {
    let (_, bytes) = corpus()
        .into_iter()
        .find(|(name, _)| name == "jimmyv4v-music-jimmy-v-music.xml")
        .expect("the Jimmy V feed is in the corpus");
    let feed = Feed::read(&Document::parse_bytes(&bytes).unwrap()).unwrap();
    let alternates: Vec<_> = feed
        .items
        .iter()
        .flat_map(|i| i.alternate_enclosures.iter())
        .collect();
    assert_eq!(alternates.len(), 3, "the corpus file changed");

    let water_is_sound = &alternates[0];
    assert_eq!(water_is_sound.media_type.as_deref(), Some("video/mp4"));
    assert_eq!(water_is_sound.length.as_deref(), Some("48611412"));
    assert_eq!(water_is_sound.bitrate.as_deref(), Some("1561599"));
    assert_eq!(
        water_is_sound.sources[0].uri.as_deref(),
        Some(
            "https://music.jimmyv4v.com/bands/jimmy-v/jimmy-v-collection/water_is_sound/Water_is_Sound-Jimmy_V.mp4"
        )
    );

    let woman_of_the_year = &alternates[1];
    assert_eq!(woman_of_the_year.media_type.as_deref(), Some("video/mp4"));
    assert_eq!(woman_of_the_year.length.as_deref(), Some("75591122"));
    assert_eq!(woman_of_the_year.bitrate.as_deref(), Some("3304174"));
    assert_eq!(
        woman_of_the_year.sources[0].uri.as_deref(),
        Some(
            "https://op3.dev/e/music.jimmyv4v.com/bands/jimmy-v/jimmy-v-collection/woman-of-the-year/jimmy-v-woman-of-the-year.mp4"
        )
    );
}

fn corpus_feed(name: &str) -> (Document, Feed) {
    let bytes = corpus()
        .into_iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("{name} is not in the corpus"))
        .1;
    let doc = Document::parse_bytes(&bytes).unwrap();
    let feed = Feed::read(&doc).unwrap();
    (doc, feed)
}

/// ADR 0161: no corpus live item gets a refusal. Two feeds get content link warnings.
#[test]
fn no_corpus_live_item_gets_a_refusal_and_missing_content_links_get_warnings() {
    for (name, bytes) in corpus() {
        let feed = Feed::read(&Document::parse_bytes(&bytes).unwrap()).unwrap();
        let found = studio_core::live::problems(&feed, musicindex_language::Language::En);
        if matches!(
            name.as_str(),
            "behindthesch3m3s-music-pixel-palace.xml" | "homegrownhits-podcast-homegrown-hits.xml"
        ) {
            assert_eq!(found.len(), 1, "{name}: {found:?}");
            assert_eq!(found[0].text, "This show has no content link.");
            assert_eq!(found[0].level, studio_core::live::LiveProblemLevel::Warning);
        } else {
            assert!(found.is_empty(), "{name}: {found:?}");
        }
    }
}

#[test]
fn a_changed_live_value_changes_only_its_uri() {
    let name = "kolomona-podcast-v4vmusic-live.xml";
    let (mut doc, mut feed) = corpus_feed(name);
    let before = doc.write();
    let value = &mut feed.live_items[0].value.live_values[0].value;
    assert_eq!(
        value.uri.as_deref(),
        Some("https://ws.sirlibre.com/event?event_id=cmvck2ow60001o4018uz02dmv")
    );
    assert_eq!(value.protocol.as_deref(), Some("socket.io"));
    value.uri = Some("https://ws.example/new".into());
    feed.write(&mut doc).unwrap();
    let expected = before.replace(
        "uri=\"https://ws.sirlibre.com/event?event_id=cmvck2ow60001o4018uz02dmv\"",
        "uri=\"https://ws.example/new\"",
    );
    assert_ne!(expected, before);
    assert_eq!(doc.write(), expected);
}

#[test]
fn a_changed_content_link_changes_only_that_element() {
    let name = "kolomona-podcast-v4vmusic-live.xml";
    let (mut doc, mut feed) = corpus_feed(name);
    let before = doc.write();
    let link = &mut feed.live_items[0].value.content_links[0].value;
    assert_eq!(link.href.as_deref(), Some("https://v4vmusic.com/s/206"));
    link.href = Some("https://v4vmusic.com/s/207".into());
    feed.write(&mut doc).unwrap();
    let expected = before.replace(
        "<podcast:contentLink href=\"https://v4vmusic.com/s/206\">",
        "<podcast:contentLink href=\"https://v4vmusic.com/s/207\">",
    );
    assert_ne!(expected, before);
    assert_eq!(doc.write(), expected);
}

#[test]
fn parse_duration_reads_each_itunes_duration_of_the_corpus() {
    let mut read = 0;
    for (name, bytes) in corpus() {
        let feed = Feed::read(&Document::parse_bytes(&bytes).unwrap()).unwrap();
        for item in feed.items.iter().map(|i| &i.value) {
            let Some(text) = &item.duration else { continue };
            assert!(
                studio_core::duration::parse_duration(text).is_some(),
                "ADR 0094 item 1: {name} has the itunes:duration {text:?}, and \
                 parse_duration cannot read it. Add its form to parse_duration."
            );
            assert!(item.duration_seconds.is_some(), "{name}: {text:?}");
            read += 1;
        }
    }
    assert!(read > 0, "the corpus has no itunes:duration");
}

#[test]
fn each_corpus_feed_writes_the_same_text_with_its_spans() {
    for (name, bytes) in corpus() {
        let doc = Document::parse_bytes(&bytes).unwrap();
        let (text, spans) = doc.write_with_spans();
        assert!(
            text.as_bytes() == bytes && text == doc.write(),
            "{name}: the text with spans is not the text of write"
        );
        let root = spans.iter().find(|s| s.path.is_empty()).expect("a root");
        assert!(root.start < root.tag_end && root.tag_end <= root.end && root.end <= text.len());
    }
}

#[test]
fn the_check_of_each_corpus_feed_changes_no_byte() {
    for (name, bytes) in corpus() {
        let doc = Document::parse_bytes(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        let feed = Feed::read(&doc).unwrap_or_else(|e| panic!("{name}: {e}"));
        let facts = studio_core::feed_check::Facts {
            public_address: feed.self_url().map(str::to_owned),
            ..Default::default()
        };
        let _ = studio_core::feed_check::check(&feed, &facts, Language::En);
        assert!(
            doc.write().as_bytes() == bytes,
            "{name}: the check changed the feed"
        );
    }
}

#[test]
fn podcasts_keep_episode_guids_and_publisher_after_a_channel_edit() {
    for name in [
        "homegrownhits-podcast-homegrown-hits.xml",
        "mmmusic-podcast-mutton-mead-and-music.xml",
    ] {
        let (mut document, mut feed) = corpus_feed(name);
        assert!(studio_core::medium_problem::is_podcast(
            feed.medium.as_deref()
        ));
        let episodes = feed.items.clone();
        let publisher = feed.publisher.clone();
        assert_ne!(episodes.len(), 0);
        let mut collection = studio_core::collection::Collection::open_in_memory().unwrap();
        let id = collection.add_feed(None, None).unwrap();
        collection
            .record_state(
                id,
                &feed,
                &studio_core::connector::Version::new("podcast-test"),
            )
            .unwrap();
        let expected: Vec<_> = episodes
            .iter()
            .filter_map(|episode| episode.guid.clone())
            .collect();
        assert_eq!(collection.item_guids(id).unwrap(), expected, "{name}");
        feed.title = Some("Changed podcast title".into());
        feed.write(&mut document).unwrap();
        let reread = Feed::read(&Document::parse(&document.write()).unwrap()).unwrap();
        assert_eq!(reread.items, episodes, "{name}");
        assert_eq!(reread.publisher, publisher, "{name}");
    }
}

#[test]
fn recipient_operations_change_podcast_episodes_and_keep_song_payment_bytes() {
    use studio_core::change_set::{self, Outcome, RecipientKey, RecipientOperation, Wallet};
    use studio_core::collection::{Collection, DraftRow};

    fn song_payments(xml: &str) -> Vec<&str> {
        xml.match_indices("<podcast:valueTimeSplit ")
            .map(|(start, _)| {
                let end = xml[start..].find("</podcast:valueTimeSplit>").unwrap();
                &xml[start..start + end + "</podcast:valueTimeSplit>".len()]
            })
            .collect()
    }

    let source = include_str!("corpus/homegrownhits-podcast-homegrown-hits.xml");
    let payments = song_payments(source);
    assert!(payments.len() > 1_000);
    let key = RecipientKey {
        address: "03ecb3ee55ba6324d40bea174de096dc9134cb35d990235723b37ae9b5c49f4f53".into(),
        custom_key: None,
        custom_value: None,
    };
    let new_key = RecipientKey {
        address: "new@example.com".into(),
        custom_key: None,
        custom_value: None,
    };
    let operations = [
        RecipientOperation::ChangeAddress {
            address: new_key.address.clone(),
            custom_key: None,
            custom_value: None,
            recipient_type: Some("lnaddress".into()),
        },
        RecipientOperation::Rename {
            name: "New name".into(),
        },
        RecipientOperation::Remove,
        RecipientOperation::Add {
            name: Some("New recipient".into()),
            recipient_type: Some("lnaddress".into()),
            address: new_key.address.clone(),
            custom_key: None,
            custom_value: None,
            percent: 10,
        },
    ];
    let mut collection = Collection::open_in_memory().unwrap();
    for operation in operations {
        let id = collection.add_feed(None, None).unwrap();
        collection
            .save_draft(
                id,
                &DraftRow {
                    base_version: None,
                    base_xml: source.as_bytes().to_vec(),
                    draft_xml: source.as_bytes().to_vec(),
                },
            )
            .unwrap();
        let wallet = Wallet::single(if matches!(operation, RecipientOperation::Add { .. }) {
            new_key.clone()
        } else {
            key.clone()
        });
        let mut start = |_| panic!("The feed has a draft.");
        let set = change_set::make_change_set(&collection, &mut start, &wallet, &operation, &[id])
            .unwrap();
        assert!(matches!(
            set.feeds[0].outcome,
            Outcome::Changed { items: 162, .. }
        ));

        let draft = collection.draft(id).unwrap().unwrap();
        let xml = std::str::from_utf8(&draft.draft_xml).unwrap();
        assert!(song_payments(xml) == payments, "{operation:?}");
        let feed = Feed::read(&Document::parse(xml).unwrap()).unwrap();
        assert_eq!(feed.items.len(), 162);
        for episode in &feed.items {
            let recipients = &episode.value.values[0].value.recipients;
            let old = recipients.iter().find(|r| key.matches(&r.value));
            let new = recipients.iter().find(|r| new_key.matches(&r.value));
            match operation {
                RecipientOperation::ChangeAddress { .. } => {
                    assert!(old.is_none());
                    assert!(new.is_some());
                }
                RecipientOperation::Rename { ref name } => {
                    assert_eq!(old.unwrap().value.name.as_ref(), Some(name));
                }
                RecipientOperation::Remove => assert!(old.is_none()),
                RecipientOperation::Add { .. } => {
                    assert!(old.is_some());
                    assert!(new.is_some());
                }
                _ => unreachable!(),
            }
        }
    }
}
