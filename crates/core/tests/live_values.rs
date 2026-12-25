//! Live value lists and compatibility (ADR 0323).

use studio_core::feed::{Entry, Feed, LiveValue};
use studio_core::live::{self, LiveProblemLevel};
use studio_core::xml::Document;

fn document(values: &str) -> Document {
    Document::parse(&format!(
        r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><title>Shows</title><podcast:liveItem status="pending" start="2099-11-01T10:00:00Z"><guid>show</guid>{values}</podcast:liveItem></channel></rss>"#
    )).unwrap()
}

#[test]
fn live_values_write_socket_io_then_musicindex_then_other_protocols_stably() {
    let mut doc = document("");
    let mut feed = Feed::read(&doc).unwrap();
    for (protocol, uri) in [
        ("musicindex", "https://example.com/music"),
        ("sse", "https://example.com/first"),
        ("socket.io", "https://example.com/socket"),
        ("custom", "https://example.com/last"),
    ] {
        live::set_live_value(&mut feed.live_items[0], protocol, uri);
    }
    feed.write(&mut doc).unwrap();
    let written = Feed::read(&doc).unwrap();
    let protocols: Vec<_> = written.live_items[0]
        .live_values
        .iter()
        .map(|value| value.protocol.as_deref())
        .collect();
    assert_eq!(
        protocols,
        [
            Some("socket.io"),
            Some("musicindex"),
            Some("sse"),
            Some("custom")
        ]
    );
}

#[test]
fn duplicate_live_values_keep_bytes_and_edit_only_the_first() {
    let mut doc = document(
        r#"<podcast:liveValue protocol="socket.io" uri="https://example.com/one" custom="keep"/><podcast:liveValue protocol="socket.io" uri="https://example.com/two" custom="also"/>"#,
    );
    let before = doc.write();
    let mut feed = Feed::read(&doc).unwrap();
    assert_eq!(feed.live_items[0].live_values.len(), 2);
    feed.write(&mut doc).unwrap();
    assert_eq!(doc.write(), before);
    live::set_live_value(
        &mut feed.live_items[0],
        "socket.io",
        "https://example.com/new",
    );
    // A model from JSON must recover the source elements through its keys.
    let mut sent: Feed = serde_json::from_value(serde_json::to_value(&feed).unwrap()).unwrap();
    sent.adopt(&feed).unwrap();
    sent.write(&mut doc).unwrap();
    assert_eq!(
        doc.write(),
        before.replace("https://example.com/one", "https://example.com/new")
    );
    live::remove_live_value(&mut sent.live_items[0], Some("socket.io"));
    sent.write(&mut doc).unwrap();
    let written = Feed::read(&doc).unwrap();
    assert_eq!(written.live_items[0].live_values.len(), 1);
    assert_eq!(
        written.live_items[0].live_values[0].uri.as_deref(),
        Some("https://example.com/two")
    );
}

#[test]
fn old_draft_live_value_json_loads_as_one_list_entry() {
    let feed = Feed::read(&document("")).unwrap();
    let mut stored = serde_json::to_value(feed).unwrap();
    stored["live_items"][0]
        .as_object_mut()
        .unwrap()
        .remove("live_values");
    stored["live_items"][0]["live_value"] = serde_json::json!({
        "uri": "https://example.com/socket", "protocol": "socket.io"
    });
    let loaded: Feed = serde_json::from_value(stored.clone()).unwrap();
    assert_eq!(loaded.live_items[0].live_values.len(), 1);
    assert_eq!(
        loaded.live_items[0].live_values[0].protocol.as_deref(),
        Some("socket.io")
    );
    stored["live_items"][0]["live_value"] = serde_json::Value::Null;
    let loaded: Feed = serde_json::from_value(stored).unwrap();
    assert_eq!(loaded.live_items[0].live_values, []);
}

#[test]
fn musicindex_without_socket_io_warns_at_the_socket_io_field() {
    let mut feed = Feed::read(&document("")).unwrap();
    live::set_live_value(
        &mut feed.live_items[0],
        "musicindex",
        "https://example.com/music",
    );
    let found = live::problems(&feed, musicindex_language::Language::En);
    let warning = found
        .iter()
        .find(|problem| problem.field == "socket.io")
        .unwrap();
    assert_eq!(warning.level, LiveProblemLevel::Warning);
    assert_eq!(
        warning.text,
        "Podcasting 2.0 apps use only the Socket.IO address. Add it too."
    );
    live::set_live_value(
        &mut feed.live_items[0],
        "socket.io",
        "https://example.com/socket",
    );
    assert!(
        live::problems(&feed, musicindex_language::Language::En)
            .iter()
            .all(|problem| problem.field != "socket.io")
    );
    feed.live_items[0].live_values.push(Entry::new(LiveValue {
        uri: Some("x".repeat(2049)),
        protocol: Some("other".into()),
    }));
    assert!(live::check_live_values(&feed).is_err());
}

#[test]
fn review_shows_each_live_value_as_a_separate_element() {
    let before = document("").write();
    let after = document(r#"<podcast:liveValue protocol="socket.io" uri="https://example.com/socket"/><podcast:liveValue protocol="musicindex" uri="https://example.com/music"/>"#).write();
    let review = studio_core::review::review(before.as_bytes(), after.as_bytes());
    let values: Vec<_> = review
        .fields
        .iter()
        .flat_map(|group| &group.changes)
        .filter(|change| change.path == "live_values")
        .collect();
    assert_eq!(values.len(), 2, "{review:?}");
}
