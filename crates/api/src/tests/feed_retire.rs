//! The routes of the retire and of the delete of a feed (ADR 0131). No test
//! sends a request outside the computer (ADR 0045). A server on a loopback
//! port plays the index and counts its requests.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use studio_core::feed_reads::ScriptedFileReads;
use studio_core::move_link::ScriptedReader;

use super::*;

const GUID: &str = "917393e3-1b1e-5cef-ace4-edaa54e1f810";

/// A server that plays the index. It answers each request with `status` and
/// `body`, and counts the requests.
/// The body of Music Index for a feed that it does not hold.
const NOT_HELD: &str = r#"{"error":"feed not found"}"#;

struct CountingIndex {
    port: u16,
    count: Arc<AtomicUsize>,
}

impl CountingIndex {
    fn start(status: u16, body: &'static str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let count = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&count);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut buffer = [0_u8; 4096];
                let _ = stream.read(&mut buffer);
                counted.fetch_add(1, Ordering::SeqCst);
                let reply = format!(
                    "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\n\
                     Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(reply.as_bytes());
            }
        });
        Self { port, count }
    }

    fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn requests(&self) -> usize {
        self.count.load(Ordering::SeqCst)
    }
}

fn feed_xml(title: &str, guid: &str) -> String {
    format!(
        "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\" \
         xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\"><channel>\
         <title>{title}</title><language>en</language>{guid}\
         <podcast:medium>music</podcast:medium>\
         <podcast:publisher><podcast:remoteItem medium=\"publisher\" rel=\"artist\" feedGuid=\"artist-1\" feedUrl=\"https://music.example/artist.xml\"/></podcast:publisher>\
         <item><guid>t-1</guid><title>One</title><itunes:duration>180</itunes:duration>\
         <enclosure url=\"https://music.example/one.mp3\" length=\"5\" type=\"audio/mpeg\"/></item>\
         </channel></rss>"
    )
}

fn guid_tag() -> String {
    format!("<podcast:guid>{GUID}</podcast:guid>")
}

/// An app with a local host named `Home`, a feed `a.xml` on it, and the
/// index at `index`. Gives the app and the ID of the feed.
async fn app_with(index: &str, xml: &str) -> (App, i64) {
    let data = tempfile::tempdir().unwrap();
    let feeds = tempfile::tempdir().unwrap();
    let workspace = Workspace::open(data.path())
        .unwrap()
        .with_musicindex(index)
        .with_lookup_relays(vec![UNUSED_RELAY.to_owned()])
        .with_keysend(None)
        .with_address_check(Arc::new(PassAll))
        .with_stream_check(Arc::new(StubStream))
        .with_feed_reader(Arc::new(ScriptedReader::empty()))
        .with_file_reads(Arc::new(ScriptedFileReads::empty()));
    let app = App {
        router: local_router(workspace, Access::with_token(TOKEN, 4100)),
        data,
        feeds,
    };
    let root = app.feeds.path().to_str().unwrap().to_owned();
    let (status, connector) = call(
        &app,
        "POST",
        "/api/v1/connectors",
        Some(json!({ "kind": "local", "name": "Home", "root": root, "base_url": "https://music.example" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    set_library_root(&app);
    let id = add_paid_feed(&app, connector["id"].as_i64().unwrap(), "a.xml", xml).await;
    (app, id)
}

async fn state(app: &App, id: i64) -> Value {
    let (status, body) = call(
        app,
        "POST",
        &format!("/api/v1/feeds/{id}/retire/state"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

#[tokio::test]
async fn return_wait_route_reports_the_index_state_and_skips_feeds_without_a_guid() {
    let index = CountingIndex::start(200, r#"{"data":{"return_wait_until":4102444800}}"#);
    let (app, id) = app_with(&index.url(), &feed_xml("Album", &guid_tag())).await;
    let (status, answer) = call(
        &app,
        "GET",
        &format!("/api/v1/feeds/{id}/return-wait"),
        None,
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0190 item 1: return the warning state; fix the route response."
    );
    assert_eq!(
        answer["state"], "waits",
        "ADR 0190 item 2: report a future wait; fix time classification."
    );
    assert_eq!(
        answer["until"], 4_102_444_800_u64,
        "ADR 0190 item 2: give the index time; fix the response time."
    );
    assert_eq!(
        answer["too_far"], true,
        "ADR 0190 item 7: flag a wait beyond the send horizon; fix the horizon check."
    );

    let index = CountingIndex::start(200, r#"{"data":{"return_wait_until":null}}"#);
    let (app, id) = app_with(&index.url(), &feed_xml("Album", "")).await;
    let (status, answer) = call(
        &app,
        "GET",
        &format!("/api/v1/feeds/{id}/return-wait"),
        None,
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0190 item 1: answer when a feed has no GUID; fix the route response."
    );
    assert_eq!(
        answer["state"], "unknown",
        "ADR 0190 item 4: report unknown when no GUID exists; fix the no-GUID state."
    );
    assert_eq!(
        index.requests(),
        0,
        "ADR 0190 item 1: skip the index read without a GUID; fix the route read."
    );
}

/// Write the draft with the diff that the user approved.
async fn approve_and_write(app: &App, id: i64, diff: &Value) {
    let (status, body) = call(
        app,
        "POST",
        &format!("/api/v1/feeds/{id}/write"),
        Some(json!({ "diff_id": diff["id"] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

#[tokio::test]
async fn the_retire_state_and_delete_draft_read_the_index_once() {
    let index = CountingIndex::start(404, NOT_HELD);
    let (app, id) = app_with(&index.url(), &feed_xml("Album", &guid_tag())).await;
    let base = format!("/api/v1/feeds/{id}");
    let other_routes = [
        ("POST", format!("{base}/retire"), None),
        ("DELETE", format!("{base}/retire"), None),
        ("POST", format!("{base}/delete/restore"), None),
        ("GET", format!("{base}/diff"), None),
        ("GET", format!("{base}/check"), None),
    ];
    for (method, path, body) in other_routes {
        let _ = call(&app, method, &path, body).await;
        assert_eq!(
            index.requests(),
            0,
            "ADR 0200 item 7: {method} {path} sent an index read"
        );
    }
    let _ = call(&app, "DELETE", &format!("{base}/draft"), None).await;
    let (status, body) = call(
        &app,
        "POST",
        &format!("{base}/delete/draft"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(index.requests(), 1, "ADR 0200 item 7");
    let answer = state(&app, id).await;
    assert_eq!(index.requests(), 2, "ADR 0200 item 7");
    assert_eq!(answer["removal"]["answer"], "removed");
    assert_eq!(answer["removal_done"], true);
}

#[tokio::test]
async fn delete_draft_refuses_a_held_feed_and_a_failed_index_read() {
    // Before the guard, the held-feed case started a draft and returned 200.
    let index = CountingIndex::start(
        200,
        r#"{"data":{"feed_url":"https://music.example/a.xml"}}"#,
    );
    let (app, id) = app_with(&index.url(), &feed_xml("Album", &guid_tag())).await;
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{id}/delete/draft"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["error"]["code"], "index_holds_feed");

    let (app, id) = app_with("http://127.0.0.1:9", &feed_xml("Album", &guid_tag())).await;
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{id}/delete/draft"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["error"]["code"], "index_holds_feed");
}

#[tokio::test]
async fn the_retire_state_gives_the_index_answer_and_the_request_address() {
    // A record: not yet removed.
    let index = CountingIndex::start(
        200,
        r#"{"data":{"feed_url":"https://music.example/a.xml"}}"#,
    );
    let (app, id) = app_with(&index.url(), &feed_xml("Album", &guid_tag())).await;
    let answer = state(&app, id).await;
    assert_eq!(answer["removal"]["answer"], "not_yet");
    assert_eq!(answer["removal_done"], false);
    assert_eq!(answer["ask"], "no");
    assert_eq!(answer["delete"], "not_done");
    assert_eq!(index.requests(), 1);

    // A 404 with superseded_by: the index holds the feed with a new GUID.
    let index = CountingIndex::start(404, r#"{"error":"superseded","superseded_by":"new-guid"}"#);
    let (app, id) = app_with(&index.url(), &feed_xml("Album", &guid_tag())).await;
    let answer = state(&app, id).await;
    assert_eq!(answer["removal"]["answer"], "held_with_other_guid");
    assert_eq!(answer["removal"]["new_guid"], "new-guid");
    assert_eq!(answer["removal_done"], false);

    // A failed read: not known, with the address.
    let (app, id) = app_with("http://127.0.0.1:9", &feed_xml("Album", &guid_tag())).await;
    let answer = state(&app, id).await;
    assert_eq!(answer["removal"]["answer"], "not_known_failed");
    assert_eq!(
        answer["removal"]["address"],
        format!("http://127.0.0.1:9/v1/feeds/{GUID}")
    );

    // No podcast:guid: not known, and no request.
    let index = CountingIndex::start(404, NOT_HELD);
    let (app, id) = app_with(&index.url(), &feed_xml("Album", "")).await;
    let answer = state(&app, id).await;
    assert_eq!(answer["removal"]["answer"], "not_known_no_guid");
    assert_eq!(index.requests(), 0);
}

/// ADR 0300 item 15: the state gives the hide podping as sent only after the
/// queue sends it.
async fn assert_hide_podping_follows_the_queue(app: &App, id: i64, hide_time: i64) {
    let connection = rusqlite::Connection::open(app.data.path().join("collection.sqlite")).unwrap();
    connection
        .execute(
            "INSERT INTO announcements (feed_id, url, podping, state, created_at, next_at) VALUES (?1, 'https://music.example/a.xml', 1, 'waiting', ?2, ?2)",
            rusqlite::params![id, hide_time],
        )
        .unwrap();
    assert_eq!(
        state(app, id).await["hide_podping"],
        false,
        "ADR 0300 item 15: report false while the hide podping waits. Fix retire_facts."
    );
    let sent_rows = connection
        .execute(
            "UPDATE announcements SET state = 'sent' WHERE feed_id = ?1 AND podping = 1 AND created_at = ?2 AND state = 'waiting'",
            rusqlite::params![id, hide_time],
        )
        .unwrap();
    assert!(
        sent_rows > 0,
        "ADR 0300 item 15: send the queued podping of the hide write. Fix the test update."
    );
    assert_eq!(
        state(app, id).await["hide_podping"],
        true,
        "ADR 0300 item 15: report the sent podping of the hide write. Fix retire_facts."
    );
}

#[tokio::test]
async fn a_retire_sets_the_switch_in_the_draft_and_the_state_follows_the_write() {
    let index = CountingIndex::start(404, NOT_HELD);
    let (app, id) = app_with(&index.url(), &feed_xml("Album", &guid_tag())).await;
    let base = format!("/api/v1/feeds/{id}");

    let (status, draft) = call(&app, "POST", &format!("{base}/retire"), None).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0300 item 10: start the retire draft. Fix retire_on. {draft}"
    );
    assert_eq!(
        draft["hidden"], true,
        "ADR 0300 item 10: hide the feed in the draft. Fix retire_on."
    );
    let draft_state = state(&app, id).await;
    assert_eq!(
        draft_state["ask"], "draft_only",
        "ADR 0300 item 10: report the draft hide. Fix retire_facts."
    );
    assert_eq!(
        draft_state["hosted_hides"], false,
        "ADR 0300 item 12: report that the hosted file is still visible. Fix retire_facts."
    );
    assert_eq!(
        draft_state["hide_written_at"],
        Value::Null,
        "ADR 0300 item 12: give no hide time before the write. Fix retire_facts."
    );

    let (_, diff) = call(&app, "GET", &format!("{base}/diff"), None).await;
    approve_and_write(&app, id, &diff).await;
    let written_state = state(&app, id).await;
    assert_eq!(
        written_state["ask"], "written",
        "ADR 0300 item 12: report the written hide. Fix retire_facts."
    );
    assert_eq!(
        written_state["hosted_hides"], true,
        "ADR 0300 item 12: report that the hosted file hides the feed. Fix retire_facts."
    );
    assert!(
        written_state["hide_written_at"].as_i64().is_some(),
        "ADR 0300 item 12: give the time of the write that hid the feed. Fix retire_facts."
    );
    assert_eq!(
        written_state["hide_podping"], false,
        "ADR 0300 item 15: report no sent podping while it waits. Fix retire_facts."
    );
    let hide_time = written_state["hide_written_at"].as_i64().unwrap();
    assert_hide_podping_follows_the_queue(&app, id, hide_time).await;

    // "Stop Retiring" clears the switch in a new draft, and the user writes it.
    let (status, draft) = call(&app, "DELETE", &format!("{base}/retire"), None).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0300 item 10: start the Stop Retiring draft. Fix retire_off. {draft}"
    );
    assert_eq!(
        draft["hidden"], false,
        "ADR 0300 item 10: clear the hide in the draft. Fix retire_off."
    );
    assert_eq!(
        state(&app, id).await["ask"],
        "written_cleared",
        "ADR 0300 item 10: report the draft that clears a written hide. Fix retire_facts."
    );
    let (_, diff) = call(&app, "GET", &format!("{base}/diff"), None).await;
    approve_and_write(&app, id, &diff).await;
    let stopped_state = state(&app, id).await;
    assert_eq!(
        stopped_state["ask"], "no",
        "ADR 0300 item 10: clear the retire state after the write. Fix retire_facts."
    );
    assert_eq!(
        stopped_state["hide_written_at"],
        Value::Null,
        "ADR 0300 item 12: clear the hide time after Stop Retiring is written. Fix retire_facts."
    );
}

#[tokio::test]
async fn delete_draft_lists_candidates_and_uses_only_the_selected_files() {
    let index = CountingIndex::start(404, NOT_HELD);
    let mut xml = feed_xml("Album", &guid_tag());
    xml = xml.replace(
        "</channel>",
        "<item><enclosure url=\"https://music.example/two.mp3\" length=\"4\" type=\"audio/mpeg\"/></item><item><enclosure url=\"https://music.example/three.mp3\" length=\"6\" type=\"audio/mpeg\"/></item></channel>",
    );
    let (app, id) = app_with(&index.url(), &xml).await;
    for (path, bytes) in [
        ("one.mp3", b"audio".as_slice()),
        ("two.mp3", b"more"),
        ("three.mp3", b"third"),
    ] {
        std::fs::write(app.feeds.path().join(path), bytes).unwrap();
    }
    let (_, connectors) = call(&app, "GET", "/api/v1/connectors", None).await;
    let host = connectors[0]["id"].as_i64().unwrap();
    let (status, _) = call(&app, "POST", &format!("/api/v1/hosts/{host}/scan"), None).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0300 item 2: scan the local files for delete candidates. Fix the test setup."
    );
    let path = format!("/api/v1/feeds/{id}/delete/draft");
    let (status, all) = call(&app, "POST", &path, Some(json!({ "with_files": true }))).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0300 item 2: return the delete candidates. Fix delete_draft."
    );
    let candidates = all["summary"]["candidates"].as_array().unwrap();
    assert_eq!(
        candidates.len(),
        3,
        "ADR 0300 item 2: list each removable file candidate. Fix DeleteSummary."
    );
    assert_delete_candidates(candidates);
    assert_eq!(
        all["summary"]["deletes"].as_array().unwrap().len(),
        4,
        "ADR 0300 item 3: select each candidate when files is omitted. Fix delete_draft."
    );
    let chosen = [
        candidates[0]["id"].as_str().unwrap(),
        candidates[1]["id"].as_str().unwrap(),
    ];
    let (status, selected) = call(
        &app,
        "POST",
        &path,
        Some(json!({ "with_files": true, "files": chosen })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0300 item 3: accept selected candidate IDs. Fix delete_draft."
    );
    let mut selected_paths: Vec<&str> = selected["summary"]["deletes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["path"].as_str().unwrap())
        .collect();
    selected_paths.sort_unstable();
    let mut expected_paths = vec![
        chosen[0].rsplit(':').next().unwrap(),
        chosen[1].rsplit(':').next().unwrap(),
        "a.xml",
    ];
    expected_paths.sort_unstable();
    assert_eq!(
        selected_paths, expected_paths,
        "ADR 0300 item 3: delete only selected files and the feed file. Fix start_delete_draft_with_selection."
    );
    let (status, _) = call(
        &app,
        "POST",
        &path,
        Some(json!({ "with_files": true, "files": ["999:missing.mp3"] })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "ADR 0300 item 3: refuse an ID outside candidates. Fix delete_draft."
    );
}

fn assert_delete_candidates(candidates: &[Value]) {
    let mut paths = Vec::new();
    for candidate in candidates {
        assert!(
            candidate["id"].as_str().is_some(),
            "ADR 0300 item 2: give each candidate its ID. Fix DeleteCandidate."
        );
        assert!(
            candidate["type"].as_str().is_some(),
            "ADR 0300 item 2: give each candidate its type. Fix DeleteCandidate."
        );
        assert!(
            candidate["size"].as_u64().is_some(),
            "ADR 0300 item 2: give the known candidate size. Fix DeleteCandidate."
        );
        let path = candidate["path"].as_str().unwrap();
        paths.push(path);
        assert_eq!(
            candidate["id"].as_str().unwrap().rsplit(':').next(),
            Some(path),
            "ADR 0300 item 2: join the candidate path to its ID. Fix DeleteCandidate."
        );
        assert_eq!(
            candidate["type"], "audio",
            "ADR 0300 item 2: give the audio type of each candidate. Fix DeleteCandidate."
        );
        let known_size = match path {
            "one.mp3" | "three.mp3" => Some(5),
            "two.mp3" => Some(4),
            _ => None,
        };
        let Some(known_size) = known_size else {
            panic!("ADR 0300 item 2: give a known candidate path. Fix DeleteCandidate: {path}");
        };
        assert_eq!(
            candidate["size"], known_size,
            "ADR 0300 item 2: give the known size of each candidate. Fix DeleteCandidate."
        );
    }
    paths.sort_unstable();
    assert_eq!(
        paths,
        ["one.mp3", "three.mp3", "two.mp3"],
        "ADR 0300 item 2: give the path of each candidate. Fix DeleteCandidate."
    );
}

#[tokio::test]
async fn a_retire_of_a_feed_made_in_studio_uses_the_last_written_copy() {
    let index = CountingIndex::start(404, NOT_HELD);
    let (app, existing) = app_with(&index.url(), &feed_xml("Album", &guid_tag())).await;
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let connector = collection
        .feed(studio_core::collection::FeedId(existing))
        .unwrap()
        .connector_id
        .unwrap();
    let feed = make_feed(
        &app,
        new_feed_body(
            connector.0,
            "label.xml",
            "Label",
            Some("publisher"),
            Some("label"),
        ),
    )
    .await;
    let id = feed["id"].as_i64().unwrap();
    let feed_id = studio_core::collection::FeedId(id);
    let base = format!("/api/v1/feeds/{id}");

    let (status, draft) = call(&app, "POST", &format!("{base}/retire"), None).await;
    assert_eq!(status, StatusCode::OK, "{draft}");
    assert_eq!(state(&app, id).await["ask"], "draft_only");
    let (status, diff) = call(&app, "GET", &format!("{base}/diff"), None).await;
    assert_eq!(status, StatusCode::OK, "{diff}");
    approve_and_write(&app, id, &diff).await;

    assert!(collection.feed(feed_id).unwrap().folder.is_none());
    assert!(collection.draft(feed_id).unwrap().is_none());
    let written = collection.written_xml(feed_id).unwrap().unwrap();
    assert_eq!(
        std::fs::read(app.feeds.path().join("label.xml")).unwrap(),
        written
    );
    let without_draft = state(&app, id).await;

    let (status, draft) = call(&app, "GET", &format!("{base}/draft"), None).await;
    assert_eq!(status, StatusCode::OK, "{draft}");
    let recreated = collection.draft(feed_id).unwrap().unwrap();
    assert_eq!(recreated.base_xml, written);
    assert_eq!(recreated.draft_xml, written);
    assert_eq!(
        state(&app, id).await["ask"],
        "written",
        "Walk 2026-11-26 finding 8: a written hidden feed without a release folder must give ask written. \
         Read pipeline::written_copy in retire_facts."
    );
    assert_eq!(
        without_draft["ask"], "written",
        "Walk 2026-11-26 finding 8: a feed with no draft must give ask written. Read pipeline::written_copy in retire_facts."
    );
}

#[tokio::test]
async fn a_read_only_feed_gives_409_for_a_retire_and_a_delete_draft() {
    let index = CountingIndex::start(404, NOT_HELD);
    let (app, id) = app_with(&index.url(), &feed_xml("Album", &guid_tag())).await;
    let base = format!("/api/v1/feeds/{id}");
    // The delete makes the feed read-only. Then both routes refuse.
    let (status, draft) = call(
        &app,
        "POST",
        &format!("{base}/delete/draft"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{draft}");
    approve_and_write(&app, id, &draft).await;
    let (status, body) = call(&app, "POST", &format!("{base}/retire"), None).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["error"]["code"], "read_only");
    let (status, body) = call(
        &app,
        "POST",
        &format!("{base}/delete/draft"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["error"]["code"], "read_only");
}

#[tokio::test]
async fn the_delete_draft_gives_the_summary_and_the_names_and_the_write_deletes_the_file() {
    let index = CountingIndex::start(404, NOT_HELD);
    let (app, id) = app_with(&index.url(), &feed_xml("Album", &guid_tag())).await;
    let base = format!("/api/v1/feeds/{id}");

    let (status, draft) = call(
        &app,
        "POST",
        &format!("{base}/delete/draft"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{draft}");
    let deletes = draft["summary"]["deletes"].as_array().unwrap();
    assert_eq!(deletes.len(), 1, "{draft}");
    assert_eq!(deletes[0]["path"], "a.xml");
    assert_eq!(draft["summary"]["stays"], json!([]));
    assert_eq!(draft["names"]["host_name"], "Home");
    assert_eq!(draft["names"]["path"], "a.xml");
    assert_eq!(draft["names"]["confirm_text"], "Album");
    assert_eq!(draft["names"]["publishers"], json!([]));
    assert!(app.feeds.path().join("a.xml").exists());

    // The diff route gives the same diff ID.
    let (_, again) = call(&app, "GET", &format!("{base}/diff"), None).await;
    assert_eq!(again["id"], draft["id"]);

    // A diff ID that the user did not approve writes nothing.
    let (status, body) = call(
        &app,
        "POST",
        &format!("{base}/write"),
        Some(json!({ "diff_id": "not-approved" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(app.feeds.path().join("a.xml").exists());

    approve_and_write(&app, id, &draft).await;
    assert!(!app.feeds.path().join("a.xml").exists());
    assert_eq!(state(&app, id).await["delete"], "done");

    // The restore draft brings the file back through the same write route.
    let (status, restore) = call(&app, "POST", &format!("{base}/delete/restore"), None).await;
    assert_eq!(status, StatusCode::OK, "{restore}");
    approve_and_write(&app, id, &restore).await;
    assert!(app.feeds.path().join("a.xml").exists());
    assert_eq!(state(&app, id).await["delete"], "not_done");
}

// After the write of a restore, the file on the host hides the feed again.
// Step 1 of the Retire block then names the last write, not the draft
// (ADR 0198 item 11).
#[tokio::test]
async fn after_a_restore_write_the_retire_state_names_the_last_write() {
    let index = CountingIndex::start(404, NOT_HELD);
    let (app, id) = app_with(&index.url(), &feed_xml("Album", &guid_tag())).await;
    let base = format!("/api/v1/feeds/{id}");
    let (status, _) = call(&app, "POST", &format!("{base}/retire"), None).await;
    assert_eq!(status, StatusCode::OK);
    let (_, diff) = call(&app, "GET", &format!("{base}/diff"), None).await;
    approve_and_write(&app, id, &diff).await;
    assert_eq!(state(&app, id).await["ask"], "written");

    let (status, draft) = call(
        &app,
        "POST",
        &format!("{base}/delete/draft"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{draft}");
    approve_and_write(&app, id, &draft).await;
    assert_eq!(state(&app, id).await["delete"], "done");

    let (status, restore) = call(&app, "POST", &format!("{base}/delete/restore"), None).await;
    assert_eq!(status, StatusCode::OK, "{restore}");
    approve_and_write(&app, id, &restore).await;
    assert!(app.feeds.path().join("a.xml").exists());
    let restored = state(&app, id).await;
    assert_eq!(restored["delete"], "not_done");
    assert_eq!(restored["ask"], "written", "{restored}");
}

#[tokio::test]
async fn a_feed_with_no_title_gives_its_file_name_to_confirm() {
    let index = CountingIndex::start(404, NOT_HELD);
    let (app, id) = app_with(&index.url(), &feed_xml("", &guid_tag())).await;
    let (status, draft) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{id}/delete/draft"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{draft}");
    assert_eq!(draft["names"]["confirm_text"], "a.xml");
}

#[tokio::test]
async fn the_option_adds_the_files_of_the_release_to_the_deletes() {
    let index = CountingIndex::start(404, NOT_HELD);
    let (app, id) = app_with(&index.url(), &feed_xml("Album", &guid_tag())).await;
    std::fs::write(app.feeds.path().join("one.mp3"), b"audio").unwrap();
    let (_, connectors) = call(&app, "GET", "/api/v1/connectors", None).await;
    let host = connectors[0]["id"].as_i64().unwrap();
    let (status, _) = call(&app, "POST", &format!("/api/v1/hosts/{host}/scan"), None).await;
    assert_eq!(status, StatusCode::OK);
    let base = format!("/api/v1/feeds/{id}/delete/draft");

    let (_, without) = call(&app, "POST", &base, Some(json!({ "with_files": false }))).await;
    assert_eq!(without["summary"]["deletes"].as_array().unwrap().len(), 1);
    let (status, with) = call(&app, "POST", &base, Some(json!({ "with_files": true }))).await;
    assert_eq!(status, StatusCode::OK, "{with}");
    let paths: Vec<&str> = with["summary"]["deletes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["path"].as_str().unwrap())
        .collect();
    assert_eq!(paths, ["one.mp3", "a.xml"], "ADR 0131 items 11 and 12");
}

#[tokio::test]
async fn feed_rows_report_a_completed_host_delete() {
    let index = CountingIndex::start(404, NOT_HELD);
    let (app, deleted_id) = app_with(&index.url(), &feed_xml("Album", &guid_tag())).await;
    let (_, connectors) = call(&app, "GET", "/api/v1/connectors", None).await;
    let host = connectors[0]["id"].as_i64().unwrap();
    let other_id = add_paid_feed(&app, host, "other.xml", &feed_xml("Other", "")).await;

    let (status, draft) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{deleted_id}/delete/draft"),
        Some(json!({})),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0198 item 7: start the feed delete. Fix the delete draft route. {draft}"
    );
    let (status, diff) = call(
        &app,
        "GET",
        &format!("/api/v1/feeds/{deleted_id}/diff"),
        None,
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0256 item 22: make a diff for a feed-file deletion; fix the diff route. {diff}"
    );
    assert!(
        diff["page_refusal"].is_null(),
        "ADR 0256 item 22: give no refusal for a feed-file deletion; fix the diff route. {diff}"
    );
    let (status, written) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{deleted_id}/write"),
        Some(json!({ "diff_id": draft["id"] })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0198 item 7: finish the feed delete. Fix the write route. {written}"
    );

    let (status, rows) = call(&app, "GET", "/api/v1/feeds", None).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0198 item 7: return the feed list. Fix GET /feeds."
    );
    let listed_deleted = rows
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == deleted_id)
        .unwrap();
    let listed_other = rows
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == other_id)
        .unwrap();
    assert_eq!(
        listed_deleted["host_deleted"], true,
        "ADR 0198 item 7: include the delete state in the feed list. Add it to FeedRow JSON."
    );
    assert_eq!(
        listed_other["host_deleted"], false,
        "ADR 0198 item 7: mark an undeleted feed as not deleted. Set host_deleted per feed."
    );
}

#[tokio::test]
async fn a_guid_at_another_address_is_a_leftover_copy_and_the_delete_draft_passes() {
    // ADR 0228 item 20: the index reads the feed from another address.
    let index = CountingIndex::start(
        200,
        r#"{"data":{"feed_url":"https://other.example/a.xml"}}"#,
    );
    let (app, id) = app_with(&index.url(), &feed_xml("Album", &guid_tag())).await;
    let answer = state(&app, id).await;
    assert_eq!(answer["removal"]["answer"], "leftover_copy", "{answer}");
    assert_eq!(
        answer["removal"]["index_url"],
        "https://other.example/a.xml"
    );
    assert_eq!(answer["removal_done"], true);
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{id}/delete/draft"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // The address of this file keeps the refusal (ADR 0200 item 6).
    let index = CountingIndex::start(
        200,
        r#"{"data":{"feed_url":"HTTPS://Music.Example/a.xml"}}"#,
    );
    let (app, id) = app_with(&index.url(), &feed_xml("Album", &guid_tag())).await;
    let answer = state(&app, id).await;
    assert_eq!(answer["removal"]["answer"], "not_yet", "{answer}");
    assert_eq!(answer["removal_done"], false);
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{id}/delete/draft"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
}

/// The paths of the file list of a feed.
async fn file_paths(app: &App, id: i64) -> Vec<String> {
    let (status, files) = call(app, "GET", &format!("/api/v1/feeds/{id}/files"), None).await;
    assert_eq!(status, StatusCode::OK, "{files}");
    let rows = files
        .as_array()
        .or_else(|| files["files"].as_array())
        .unwrap_or_else(|| panic!("the file list has an unknown shape: {files}"));
    let mut paths: Vec<String> = rows
        .iter()
        .map(|row| row["path"].as_str().unwrap_or_default().to_owned())
        .collect();
    paths.sort();
    paths
}

async fn feed_row(app: &App, id: i64) -> Value {
    let (_, rows) = call(app, "GET", "/api/v1/feeds", None).await;
    rows.as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == id)
        .unwrap()
        .clone()
}

// A plain 404 of the index lets the delete pass for a feed that is not
// hidden. The deleted feed keeps its media rows, takes no notice of a host,
// and gets its path again after the restore write (ADR 0261 items 28 to 30).
#[tokio::test]
async fn a_deleted_feed_makes_no_remote_rows_and_the_restore_gives_its_path_again() {
    let index = CountingIndex::start(404, NOT_HELD);
    let (app, id) = app_with(&index.url(), &feed_xml("Album", &guid_tag())).await;
    // A local library file of the release, as an import makes it. It
    // replaces the remote row that the first read made for the enclosure.
    {
        let collection =
            studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
                .unwrap();
        for file in collection
            .library_files(studio_core::collection::FeedId(id))
            .unwrap()
        {
            collection.remove_library_file(file.id).unwrap();
        }
    }
    plant_library_file(&app, id, "album", "one.mp3", b"audio");
    let base = format!("/api/v1/feeds/{id}");
    let before = file_paths(&app, id).await;
    let original = feed_row(&app, id).await;
    assert_eq!(original["host_deleted"], false);

    let (status, draft) = call(
        &app,
        "POST",
        &format!("{base}/delete/draft"),
        Some(json!({ "with_files": true })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{draft}");
    approve_and_write(&app, id, &draft).await;

    let deleted = feed_row(&app, id).await;
    assert_eq!(deleted["host_deleted"], true);
    assert_eq!(
        deleted["host_for_address"], false,
        "ADR 0261 item 28: a feed with a done delete has no host for its address. Fix host_for_address in crates/api/src/routes.rs."
    );
    assert_eq!(state(&app, id).await["delete"], "done");
    let after = file_paths(&app, id).await;
    assert_eq!(
        after, before,
        "ADR 0261 item 29: the delete must not add remote rows. Skip feeds with a done delete in record_remote_files_with in crates/api/src/workspace.rs."
    );
    assert!(
        after.iter().all(|path| !path.contains(" 2")),
        "ADR 0261 item 29: no row has ' 2' in its name. Fix record_remote_files_with in crates/api/src/workspace.rs. {after:?}"
    );

    let (status, restore) = call(&app, "POST", &format!("{base}/delete/restore"), None).await;
    assert_eq!(status, StatusCode::OK, "{restore}");
    approve_and_write(&app, id, &restore).await;
    let restored = feed_row(&app, id).await;
    assert_eq!(restored["host_deleted"], false);
    assert_eq!(
        restored["connector_id"], original["connector_id"],
        "ADR 0261 item 30: the restore write gives the feed its host again."
    );
    assert_eq!(
        restored["path"], original["path"],
        "ADR 0261 item 30: the restore write gives the feed its path again."
    );
    assert!(
        file_paths(&app, id).await.contains(&"one.mp3".to_owned()),
        "ADR 0261 item 30: after the restore the file list keeps the original row."
    );
}
