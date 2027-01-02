//! The routes of the feed check (ADR 0174). No test sends a request outside
//! the computer (ADR 0045). Scripted readers serve the reads.

use std::sync::Arc;

use studio_core::feed_reads::ScriptedFileReads;
use studio_core::move_link::ScriptedReader;

use super::*;

const PUBLIC: &str = "https://music.example/a.xml";
const ONE: &str = "http://files.example/one.mp3";
const TWO: &str = "http://files.example/two.mp3";

fn feed_xml(extra: &str) -> String {
    format!(
        "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\" \
         xmlns:itunes=\"http://www.itunes.com/dtds/podcast-1.0.dtd\"><channel>\
         <title>Album</title><language>en</language>{extra}\
         <podcast:guid>ga</podcast:guid><podcast:medium>music</podcast:medium>\
         <item><guid>t-1</guid><title>One</title><pubDate>Fri, 30 Oct 2026 20:00:00 +0000</pubDate><itunes:duration>180</itunes:duration>\
         <enclosure url=\"{ONE}\" length=\"500\" type=\"audio/mpeg\"/></item>\
         <item><guid>t-2</guid><title>Two</title><pubDate>Fri, 30 Oct 2026 20:00:00 +0000</pubDate><itunes:duration>180</itunes:duration>\
         <enclosure url=\"{TWO}\" type=\"audio/mpeg\"/></item>\
         </channel></rss>"
    )
}

/// An app with a connector for the feeds folder, and a feed on it with the
/// public address `PUBLIC`. Gives the app and the ID of the feed.
async fn app_with_feed(reader: ScriptedReader, files: ScriptedFileReads) -> (App, i64) {
    app_with_scripted_index(reader, files, "http://127.0.0.1:9", &feed_xml("")).await
}

/// The same as `app_with_feed`, with the Music Index API at `index` and the
/// feed file `xml`.
async fn app_with_scripted_index(
    reader: ScriptedReader,
    files: impl studio_core::feed_reads::FileReads + 'static,
    index: &str,
    xml: &str,
) -> (App, i64) {
    let data = tempfile::tempdir().unwrap();
    let feeds = tempfile::tempdir().unwrap();
    let workspace = Workspace::open(data.path())
        .unwrap()
        .with_musicindex(index)
        .with_lookup_relays(vec![UNUSED_RELAY.to_owned()])
        .with_keysend(None)
        .with_address_check(Arc::new(PassAll))
        .with_stream_check(Arc::new(StubStream))
        .with_feed_reader(Arc::new(reader))
        .with_file_reads(Arc::new(files));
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
    let id = add_paid_feed_raw(&app, connector["id"].as_i64().unwrap(), "a.xml", xml).await;
    (app, id)
}

fn kinds(check: &Value) -> Vec<String> {
    check["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["kind"].as_str().unwrap().to_owned())
        .collect()
}

fn finding<'a>(check: &'a Value, kind: &str, entry: Option<&str>) -> &'a Value {
    check["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["kind"] == kind && f["entry"].as_str() == entry)
        .unwrap_or_else(|| panic!("no finding {kind} in {check}"))
}

fn same_file_files() -> ScriptedFileReads {
    ScriptedFileReads::empty()
        .with_size(ONE, 700)
        .with_file(ONE, 700, b"abc")
        .with_file("https://files.example/one.mp3", 700, b"abc")
}

#[tokio::test]
async fn the_check_route_gives_the_local_findings_and_the_reads_add_the_network_findings() {
    let (app, id) = app_with_feed(ScriptedReader::empty(), same_file_files()).await;
    let path = format!("/api/v1/feeds/{id}/check");

    let (status, check) = call(&app, "GET", &path, None).await;
    assert_eq!(status, StatusCode::OK, "{check}");
    assert_eq!(
        kinds(&check),
        [
            "no_artist_page",
            "no_self_link",
            "no_cover",
            "no_recipient",
            "no_file_size",
        ]
    );
    assert_eq!(check["read"], false);
    assert_eq!(check["read_only"], false);
    let link = finding(&check, "no_self_link", None);
    assert_eq!(link["level"], "notice");
    assert_eq!(link["repair"], "add_the_link");
    assert_eq!(
        finding(&check, "no_file_size", Some("t-2"))["repair"],
        "read_the_size"
    );

    // The reads add the findings that need the network. The second track
    // has no script for its size and its file: Studio could not read it.
    let (status, read) = call(&app, "POST", &format!("{path}/reads"), None).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    assert_eq!(read["read"], true);
    let http = finding(&read, "http_file", Some("t-1"));
    assert_eq!(http["repair"], "use_the_https_address");
    assert_eq!(http["url"], ONE);
    let wrong = finding(&read, "wrong_file_size", Some("t-1"));
    assert_eq!(wrong["repair"], "read_the_size");
    // The index at the dead address also gives a failed read.
    assert_eq!(
        read["unreadable"],
        json!([TWO, "http://127.0.0.1:9/v1/feeds/a"])
    );

    // The facts stay in memory: a route with no read gives the same result.
    let (status, again) = call(&app, "GET", &path, None).await;
    assert_eq!(status, StatusCode::OK, "{again}");
    assert_eq!(again["findings"], read["findings"]);
    assert_eq!(again["read"], true);
}

#[tokio::test]
async fn date_findings_offer_and_apply_release_date_and_channel_date_repairs() {
    let xml = feed_xml("<pubDate>Sat, 26 Sep 2026 4:20:00 GMT</pubDate>").replacen(
        "<pubDate>Fri, 30 Oct 2026 20:00:00 +0000</pubDate>",
        "",
        1,
    );
    let (app, id) = app_with_scripted_index(
        ScriptedReader::empty(),
        ScriptedFileReads::empty(),
        "http://127.0.0.1:9",
        &xml,
    )
    .await;
    let path = format!("/api/v1/feeds/{id}/check");
    let (status, check) = call(&app, "GET", &path, None).await;
    assert_eq!(status, StatusCode::OK, "{check}");
    assert_eq!(
        check["release_date"], "2026-10-30T20:00:00+00:00",
        "ADR 0304 item 12: give the release date to the check sheet; fix check_json."
    );
    let _missing = finding(&check, "no_pub_date", Some("t-1"));
    let (status, repaired) = call(&app, "POST", &format!("{path}/repair"), Some(json!({
        "kind":"no_pub_date", "entry":"t-1", "repair":"use_the_release_date", "revision":check["revision"]
    }))).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0304 item 8: apply the release date in one draft edit; fix the date repair route. {repaired}"
    );
    assert_eq!(
        repaired["draft"]["model"]["items"][0]["pub_date"], "Fri, 30 Oct 2026 20:00:00 +0000",
        "ADR 0304 item 8: write the release date to the missing track; fix repair_date_finding."
    );

    let refreshed = &repaired["check"];
    let date = finding(refreshed, "date_not_read", None);
    assert_eq!(
        date["correction"], "Sat, 26 Sep 2026 04:20:00 GMT",
        "ADR 0304 item 10: give the correction to the route; fix check_json."
    );
    let (status, corrected) = call(
        &app,
        "POST",
        &format!("{path}/repair"),
        Some(json!({
            "kind":"date_not_read", "repair":"correct_the_date", "revision":refreshed["revision"]
        })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0304 item 10: apply the channel date correction; fix the date repair route. {corrected}"
    );
    assert_eq!(
        corrected["draft"]["model"]["pub_date"], "Sat, 26 Sep 2026 04:20:00 GMT",
        "ADR 0304 item 10: write the corrected channel date; fix repair_date_finding."
    );
}

#[tokio::test]
async fn correcting_an_item_date_without_a_guid_keeps_the_channel_date_bytes() {
    let channel = "<pubDate>Fri, 30 Oct 2026 20:00:00 GMT</pubDate>";
    let unreadable = "<pubDate>Sat, 26 Sep 2026 4:20:00 GMT</pubDate>";
    let corrected = "<pubDate>Sat, 26 Sep 2026 04:20:00 GMT</pubDate>";
    for (medium, tag, field) in [
        ("music", "item", "items/2/pub_date"),
        ("podcast", "item", "items/2/pub_date"),
        ("podcast", "podcast:liveItem", "live_items/0/item/pub_date"),
    ] {
        let xml = feed_xml(channel)
            .replace(
                ">music</podcast:medium>",
                &format!(">{medium}</podcast:medium>"),
            )
            .replace(
                "</channel>",
                &format!("<{tag}><title>No GUID</title>{unreadable}</{tag}></channel>"),
            );
        let (app, id) = app_with_scripted_index(
            ScriptedReader::empty(),
            ScriptedFileReads::empty(),
            "http://127.0.0.1:9",
            &xml,
        )
        .await;
        let path = format!("/api/v1/feeds/{id}/check");
        let (status, check) = call(&app, "GET", &path, None).await;
        assert_eq!(status, StatusCode::OK, "{check}");
        let date = finding(&check, "date_not_read", None);
        assert_eq!(date["field"], field, "{tag} in {medium}");
        assert_eq!(date["repair"], "correct_the_date");
        let before = draft_xml_of(&app, id);
        let mut body = json!({
            "kind": "date_not_read", "repair": "correct_the_date", "revision": check["revision"],
        });
        let repair = format!("{path}/repair");
        let (status, _) = call(&app, "POST", &repair, Some(body.clone())).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(draft_xml_of(&app, id), before);
        body["field"] = json!(field);
        let (status, result) = call(&app, "POST", &repair, Some(body)).await;
        assert_eq!(status, StatusCode::OK, "{result}");
        assert!(before.contains(channel));
        assert_eq!(
            draft_xml_of(&app, id),
            before.replace(unreadable, corrected)
        );
    }
}

#[tokio::test]
async fn a_podcast_draft_accepts_a_model_larger_than_two_mib() {
    let xml = feed_xml("").replace(">music</podcast:medium>", ">podcast</podcast:medium>");
    let (app, id) = app_with_scripted_index(
        ScriptedReader::empty(),
        ScriptedFileReads::empty(),
        "http://127.0.0.1:9",
        &xml,
    )
    .await;
    let path = format!("/api/v1/feeds/{id}/draft");
    let (status, draft) = call(&app, "GET", &path, None).await;
    assert_eq!(status, StatusCode::OK);
    let mut model = draft["model"].clone();
    let description = "a".repeat(2 * 1024 * 1024);
    model["items"][0]["description"] = json!(&description);
    let body = json!({ "revision": draft["revision"], "model": model });
    assert!(serde_json::to_vec(&body).unwrap().len() > 2 * 1024 * 1024);
    let (status, saved) = call(&app, "PUT", &path, Some(body)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        saved["model"]["items"][0]["description"].as_str(),
        Some(description.as_str())
    );
}

#[tokio::test]
async fn page_refusal_is_in_the_diff_and_blocks_release_and_playlist_writes() {
    for (xml, code, message) in [
        (
            feed_xml(""),
            "no_artist_page",
            "This release has no artist page.",
        ),
        (
            feed_xml("").replace(
                "<podcast:medium>music</podcast:medium>",
                "<podcast:medium>musicL</podcast:medium>",
            ),
            "no_publisher_page",
            "This feed has no artist, label or publisher page.",
        ),
    ] {
        let (app, id) = app_with_scripted_index(
            ScriptedReader::empty(),
            ScriptedFileReads::empty(),
            "http://127.0.0.1:9",
            &xml,
        )
        .await;
        let (status, diff) = call(&app, "GET", &format!("/api/v1/feeds/{id}/diff"), None).await;
        assert_eq!(
            status,
            StatusCode::OK,
            "ADR 0256 item 21: expose the page refusal in the diff; fix the diff route. {diff}"
        );
        assert_eq!(
            diff["page_refusal"], code,
            "ADR 0256 item 21: expose the refusal code; fix the diff route. {diff}"
        );
        let (status, refused) = call(
            &app,
            "POST",
            &format!("/api/v1/feeds/{id}/write"),
            Some(json!({ "diff_id": diff["id"] })),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::CONFLICT,
            "ADR 0256 item 21: stop a feed write with no page; fix the write route. {refused}"
        );
        assert_eq!(
            refused["error"]["code"], code,
            "ADR 0256 item 21: give the page refusal code; fix the write route. {refused}"
        );
        assert_eq!(
            refused["error"]["message"], message,
            "ADR 0256 item 18: give the finding text in the refusal. {refused}"
        );
    }
}

#[tokio::test]
async fn a_no_role_publisher_link_has_a_named_repair_and_diff_title() {
    let xml = feed_xml(
        "<podcast:publisher><podcast:remoteItem medium=\"publisher\" feedUrl=\"https://artist.example/feed.xml\" title=\"Artist Page\"/><podcast:remoteItem medium=\"publisher\" rel=\"label\"/></podcast:publisher>",
    );
    let (app, id) = app_with_scripted_index(
        ScriptedReader::empty(),
        ScriptedFileReads::empty(),
        "http://127.0.0.1:9",
        &xml,
    )
    .await;
    let path = format!("/api/v1/feeds/{id}");
    let (status, check) = call(&app, "GET", &format!("{path}/check"), None).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0252 item 3: read the page finding; fix check_json. {check}"
    );
    let no_artist = finding(&check, "no_artist_page", None);
    assert_eq!(
        no_artist["reason"],
        "The link to Artist Page has no role. Studio cannot write it before the link.",
        "ADR 0252 item 3: name the link in the finding; fix check"
    );
    assert_eq!(
        no_artist["repair"], "make_it_the_artist_link",
        "ADR 0252 item 3: offer the role repair; fix check"
    );
    assert_eq!(
        no_artist["second_repair"], "link_a_page",
        "ADR 0252 item 3: retain the page repair; fix check"
    );
    let (status, diff) = call(&app, "GET", &format!("{path}/diff"), None).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0252 item 5: read the review diff; fix diff_json_with_streams. {diff}"
    );
    assert_eq!(
        diff["page_refusal_link"], "Artist Page",
        "ADR 0252 item 5: name the link in Review; fix diff_json_with_streams"
    );
    let (status, repaired) = call(
        &app,
        "POST",
        &format!("{path}/check/repair"),
        Some(json!({
            "kind": "no_artist_page",
            "repair": "make_it_the_artist_link",
            "revision": check["revision"],
        })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0252 item 4: apply the Review repair; fix repair. {repaired}"
    );
    assert!(
        draft_bytes(&app, id).contains("title=\"Artist Page\""),
        "ADR 0252 item 4: preserve the link title; fix ArtistLink::apply"
    );
    assert!(
        draft_bytes(&app, id).contains("rel=\"artist\""),
        "ADR 0252 item 4: add the artist role; fix ArtistLink::apply"
    );
    let (status, after) = call(&app, "GET", &format!("{path}/diff"), None).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0252 item 4: read the repaired diff; fix diff_json_with_streams. {after}"
    );
    assert!(
        after["page_refusal"].is_null(),
        "ADR 0252 item 4: clear the page refusal; fix ArtistLink::apply. {after}"
    );
}

#[tokio::test]
async fn hidden_feed_has_no_page_refusal_and_can_be_written() {
    let (app, id) = app_with_feed(ScriptedReader::empty(), ScriptedFileReads::empty()).await;
    let (status, _) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{id}/listing"),
        Some(json!({ "hidden": true })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0256 item 22: hide the draft from apps; fix the listing route."
    );
    let (status, diff) = call(&app, "GET", &format!("/api/v1/feeds/{id}/diff"), None).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0256 item 22: make a diff for a hidden feed; fix the diff route. {diff}"
    );
    assert!(
        diff["page_refusal"].is_null(),
        "ADR 0256 item 22: give no refusal for a hidden feed; fix the diff route. {diff}"
    );
    let (status, written) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{id}/write"),
        Some(json!({ "diff_id": diff["id"] })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0256 item 22: allow a hidden feed write; fix the write route. {written}"
    );
}

#[tokio::test]
async fn the_repair_route_changes_the_draft_and_gives_the_new_findings() {
    let reader = ScriptedReader::empty().with_feed(PUBLIC, PUBLIC, Some("ga"), None, None);
    let files = same_file_files().with_size(TWO, 4321);
    let (app, id) = app_with_feed(reader, files).await;
    let path = format!("/api/v1/feeds/{id}/check");
    let (_, read) = call(&app, "POST", &format!("{path}/reads"), None).await;
    let repair = |kind: &str, entry: Option<&str>, url: Option<&str>, revision: &Value| json!({ "kind": kind, "entry": entry, "url": url, "revision": revision });

    // Add the Link.
    let (status, done) = call(
        &app,
        "POST",
        &format!("{path}/repair"),
        Some(repair("no_self_link", None, None, &read["revision"])),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{done}");
    assert!(draft_bytes(&app, id).contains(&format!("href=\"{PUBLIC}\"")));
    assert!(!kinds(&done["check"]).contains(&"no_self_link".to_owned()));
    assert_eq!(done["draft"]["has_host"], true);
    assert_ne!(done["check"]["revision"], read["revision"]);

    // The old revision is stale.
    let (status, stale) = call(
        &app,
        "POST",
        &format!("{path}/repair"),
        Some(repair("no_file_size", Some("t-2"), None, &read["revision"])),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{stale}");
    assert_eq!(stale["error"]["code"], "stale_revision");

    // Read the Size.
    let revision = done["check"]["revision"].clone();
    let (status, done) = call(
        &app,
        "POST",
        &format!("{path}/repair"),
        Some(repair("no_file_size", Some("t-2"), None, &revision)),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{done}");
    assert!(draft_bytes(&app, id).contains("length=\"4321\""));

    // Use the https Address changes only the named address.
    let revision = done["check"]["revision"].clone();
    let before = draft_bytes(&app, id);
    let (status, done) = call(
        &app,
        "POST",
        &format!("{path}/repair"),
        Some(repair("http_file", Some("t-1"), Some(ONE), &revision)),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{done}");
    assert!(!kinds(&done["check"]).contains(&"http_file".to_owned()));
    assert_eq!(
        draft_bytes(&app, id),
        before.replace(ONE, "https://files.example/one.mp3")
    );

    // A finding that the check does not give has no repair.
    let revision = done["check"]["revision"].clone();
    let (status, none) = call(
        &app,
        "POST",
        &format!("{path}/repair"),
        Some(repair("http_file", Some("t-2"), Some(TWO), &revision)),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{none}");
    assert_eq!(none["error"]["code"], "no_such_finding");
}

#[tokio::test]
async fn add_the_link_with_a_body_that_has_another_guid_changes_no_draft_and_gives_the_reason() {
    let reader = ScriptedReader::empty().with_feed(PUBLIC, PUBLIC, Some("other"), None, None);
    let (app, id) = app_with_feed(reader, ScriptedFileReads::empty()).await;
    let path = format!("/api/v1/feeds/{id}/check");
    let (_, check) = call(&app, "GET", &path, None).await;
    let before = draft_bytes(&app, id);
    let (status, refused) = call(
        &app,
        "POST",
        &format!("{path}/repair"),
        Some(json!({ "kind": "no_self_link", "revision": check["revision"] })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert_eq!(refused["error"]["code"], "repair_refused");
    assert!(
        refused["error"]["message"]
            .as_str()
            .unwrap()
            .contains("has a different GUID"),
        "{refused}"
    );
    assert_eq!(draft_bytes(&app, id), before);
}

#[tokio::test]
async fn a_read_only_feed_gives_its_findings_with_no_repair_and_the_repair_route_refuses_it() {
    let server = web_feeds();
    let app = app_with_index(&server.url(""));
    set_library_root(&app);
    let id = read_only_with_folder(&app, &server.url("/a.xml"));
    let path = format!("/api/v1/feeds/{id}/check");
    let (status, check) = call(&app, "GET", &path, None).await;
    assert_eq!(status, StatusCode::OK, "{check}");
    assert_eq!(check["read_only"], true);
    let found = check["findings"].as_array().unwrap();
    assert!(found.iter().any(|f| f["kind"] == "no_self_link"), "{check}");
    assert!(found.iter().all(|f| f["repair"].is_null()), "{check}");
    let (status, body) = call(
        &app,
        "POST",
        &format!("{path}/repair"),
        Some(json!({ "kind": "no_self_link", "revision": check["revision"] })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["error"]["code"], "read_only");
}

#[tokio::test]
async fn a_read_only_feed_without_a_page_is_a_notice_without_a_repair() {
    for (medium, kind) in [("music", "no_artist_page"), ("musicL", "no_publisher_page")] {
        read_only_feed_without_a_page(medium, kind).await;
    }
}

async fn read_only_feed_without_a_page(medium: &str, kind: &str) {
    let server = web_feeds();
    let xml = feed_xml("").replace(">music<", &format!(">{medium}<"));
    server.set("/plain.xml", 200, xml.as_bytes().to_vec());
    let app = app_with_index(&server.url(""));
    set_library_root(&app);
    let mut collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let address = server.url("/plain.xml");
    let id = collection.add_feed(Some(&address), None).unwrap();
    let policy = studio_core::net::NetPolicy::Open;
    let web = studio_core::web::Web::with_policy(&policy);
    studio_core::pipeline::refresh_public(&mut collection, &web, id).unwrap();
    collection.set_feed_folder(id, "plain").unwrap();
    let library = studio_core::library::Library::open(app.data.path().join("library")).unwrap();
    library
        .write_feed_xml("plain", "plain.xml", xml.as_bytes())
        .unwrap();

    let (status, check) = call(&app, "GET", &format!("/api/v1/feeds/{}/check", id.0), None).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "ADR 0252 item 6: read the read-only check; fix check_json. {check}"
    );
    let found = finding(&check, kind, None);
    assert_eq!(
        found["level"], "notice",
        "ADR 0252 item 6: make read-only page findings a Notice; fix check_json"
    );
    assert!(
        found["repair"].is_null(),
        "ADR 0252 item 6: remove page repairs on read-only feeds; fix check_json"
    );
    assert!(
        !found["reason"]
            .as_str()
            .unwrap()
            .contains("Studio cannot write it before the link."),
        "ADR 0252 item 6: remove the write refusal from read-only reason; fix check_json"
    );
}

#[tokio::test]
async fn the_reads_run_with_no_lock_of_the_workspace() {
    let reader = ScriptedReader::empty().with_feed(
        "https://other.example/f.xml",
        "https://other.example/f.xml",
        Some("ga"),
        None,
        Some("https://other.example/f.xml"),
    );
    let (app, connector, free) = app_with_lock_probe(reader).await;
    let tag = "<itunes:new-feed-url>https://other.example/f.xml</itunes:new-feed-url>";
    let id = add_paid_feed(&app, connector, "a.xml", &feed_xml(tag)).await;
    let (status, read) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{id}/check/reads"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{read}");
    assert!(
        free.load(std::sync::atomic::Ordering::SeqCst),
        "the read held the lock of the workspace"
    );
}

const INDEX_GUID: &str = "917393e3-1b1e-5cef-ace4-edaa54e1f810";

fn index_feed_xml() -> String {
    feed_xml("").replace("<podcast:guid>ga<", &format!("<podcast:guid>{INDEX_GUID}<"))
}

#[tokio::test]
async fn the_reads_give_the_two_index_findings_the_report_and_the_line_from_a_scripted_index() {
    let server = studio_core::testing::TestServer::start(vec![
        (
            "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f810",
            200,
            br#"{"data":{"feed_url":"https://old.example/a.xml","title":"A","last_build_date":1}}"#
                .to_vec(),
        ),
        (
            "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f810/copies",
            200,
            br#"{"data":[
                {"url":"https://mirror.example/a.xml","open":true,"differs_recipients":true},
                {"url":"https://same.example/a.xml","open":true,"differs_recipients":false}
            ],"pagination":{"cursor":null,"has_more":false}}"#
                .to_vec(),
        ),
    ]);
    let (app, id) = app_with_scripted_index(
        ScriptedReader::empty(),
        same_file_files(),
        &server.url(""),
        &index_feed_xml(),
    )
    .await;
    let path = format!("/api/v1/feeds/{id}/check");

    // No read yet: no index finding and no line.
    let (_, before) = call(&app, "GET", &path, None).await;
    assert!(!kinds(&before).contains(&"index_address_differs".to_owned()));
    assert_eq!(before["index_line"], Value::Null);

    let (status, read) = call(&app, "POST", &format!("{path}/reads"), None).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    let differs = finding(&read, "index_address_differs", None);
    assert_eq!(differs["url"], "https://old.example/a.xml");
    assert_eq!(differs["level"], "notice");
    let copy = finding(&read, "copy_other_recipients", None);
    assert_eq!(copy["level"], "warning");
    assert_eq!(copy["url"], "https://mirror.example/a.xml");
    let report = copy["report"].as_str().unwrap();
    assert!(report.contains(INDEX_GUID) && report.contains(PUBLIC));
    assert!(report.contains("https://mirror.example/a.xml"));
    assert_eq!(
        kinds(&read)
            .iter()
            .filter(|k| *k == "copy_other_recipients")
            .count(),
        1
    );
    assert!(finding(&read, "no_self_link", None).get("report").is_none());
    assert_eq!(read["index_line"], Value::Null);
    assert_eq!(read["unreadable"], json!([TWO]));

    // The facts stay in memory.
    let (_, again) = call(&app, "GET", &path, None).await;
    assert_eq!(again["findings"], read["findings"]);
}

#[tokio::test]
async fn an_unknown_feed_gives_the_line_and_a_failed_index_read_gives_the_address() {
    // A 404: the index does not hold the feed.
    let server = studio_core::testing::TestServer::start(Vec::new());
    let (app, id) = app_with_scripted_index(
        ScriptedReader::empty(),
        same_file_files(),
        &server.url(""),
        &index_feed_xml(),
    )
    .await;
    let path = format!("/api/v1/feeds/{id}/check/reads");
    let (status, read) = call(&app, "POST", &path, None).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    assert_eq!(
        read["index_line"],
        "Music Index does not hold this feed yet."
    );
    assert!(!kinds(&read).contains(&"index_address_differs".to_owned()));

    // A refused connection: a failed read with the request address.
    let (app, id) = app_with_scripted_index(
        ScriptedReader::empty(),
        same_file_files(),
        "http://127.0.0.1:9",
        &index_feed_xml(),
    )
    .await;
    let (status, read) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{id}/check/reads"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{read}");
    let address = format!("http://127.0.0.1:9/v1/feeds/{INDEX_GUID}");
    assert!(
        read["unreadable"]
            .as_array()
            .unwrap()
            .contains(&json!(address))
    );
    assert_eq!(read["index_line"], Value::Null);
}

#[tokio::test]
async fn missing_file_reads_route_keeps_the_status_and_review_warning() {
    let server = studio_core::testing::TestServer::start(vec![]);
    let xml = feed_xml("")
        .replace(ONE, &server.url("/one.mp3"))
        .replace(TWO, &server.url("/two.mp3"));
    let (app, id) = app_with_scripted_index(
        ScriptedReader::empty(),
        studio_core::feed_reads::WebFileReads::with_web(studio_core::web::Web::with_policy(
            &studio_core::net::NetPolicy::Open,
        )),
        "http://127.0.0.1:9",
        &xml,
    )
    .await;
    let (status, check) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{id}/check/reads"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{check}");
    let missing: Vec<_> = check["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| finding["kind"] == "missing_file")
        .collect();
    assert_eq!(missing.len(), 2);
    assert_eq!(missing[0]["level"], "warning");
    assert_eq!(missing[0]["reason"], "Not on the file host (404)");
    assert_eq!(missing[0]["http_status"], 404);
    assert_eq!(missing[0]["repair"], "choose_a_file");
    let (_, diff) = call(&app, "GET", &format!("/api/v1/feeds/{id}/diff"), None).await;
    assert_eq!(diff["missing_files"].as_array().unwrap().len(), 2, "{diff}");
    assert_eq!(diff["missing_files"][0]["level"], "warning");
    assert_eq!(
        diff["missing_files"][0]["text"],
        format!("{} is not on the file host.", server.url("/one.mp3"))
    );
}

#[tokio::test]
async fn missing_file_upload_repair_adds_a_draft_copy_and_review_notice() {
    let address = "https://music.example/album/restored.mp3";
    let xml = feed_xml("").replace(ONE, address);
    let (app, id) = app_with_scripted_index(
        ScriptedReader::empty(),
        same_file_files().with_status(address, 404),
        "http://127.0.0.1:9",
        &xml,
    )
    .await;
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let feed = studio_core::collection::FeedId(id);
    let row = collection.feed(feed).unwrap();
    let connector = row.connector_id.unwrap();
    let folder = row.folder.as_deref().unwrap();
    let bytes = b"restored audio";
    let path = app
        .data
        .path()
        .join("library")
        .join(folder)
        .join("restored.mp3");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, bytes).unwrap();
    let file = collection
        .library_files(feed)
        .unwrap()
        .into_iter()
        .find(|file| file.source_url.as_deref() == Some(address))
        .unwrap()
        .id;
    collection
        .set_library_file_local(
            file,
            bytes.len() as u64,
            "97897334d6c934b208b4fd4d25099f832161a48c7c7216cfd4de7549f709318b",
            None,
        )
        .unwrap();
    collection
        .keep_library_file_path(file, connector, "album/restored.mp3")
        .unwrap();
    let (_, check) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{id}/check/reads"),
        None,
    )
    .await;
    // The inventory has no record of the file, so the next write uploads
    // it already: a Notice with no repair (ADR 0352 item 6).
    let planned = finding(&check, "missing_file", Some("t-1"));
    assert_eq!(planned["level"], "notice", "{check}");
    assert_eq!(planned["reason"], "Studio uploads it with the next write.");
    assert!(planned["repair"].is_null(), "{check}");
    // The inventory says the file is on the host, and the host gives 404.
    collection
        .put_host_file(
            connector,
            "album/restored.mp3",
            bytes.len() as u64,
            &studio_core::connector::Stamp::new("1"),
        )
        .unwrap();
    collection
        .set_host_file_sha(
            connector,
            "album/restored.mp3",
            "97897334d6c934b208b4fd4d25099f832161a48c7c7216cfd4de7549f709318b",
        )
        .unwrap();
    let (_, check) = call(&app, "GET", &format!("/api/v1/feeds/{id}/check"), None).await;
    let missing = finding(&check, "missing_file", Some("t-1"));
    assert_eq!(missing["repair"], "upload_the_file");
    let body = json!({ "kind": "missing_file", "entry": missing["entry"], "url": missing["url"],
        "field": missing["field"], "revision": check["revision"] });
    let (status, answer) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{id}/check/repair"),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let operations = collection.draft_operations(feed).unwrap();
    assert_eq!(operations.len(), 1);
    assert_eq!(
        operations[0].kind,
        studio_core::collection::DraftOperationKind::Copy
    );
    assert_eq!(operations[0].path, "album/restored.mp3");
    assert!(!app.feeds.path().join("album/restored.mp3").exists());
    let (_, diff) = call(&app, "GET", &format!("/api/v1/feeds/{id}/diff"), None).await;
    assert_eq!(diff["missing_files"][0]["level"], "notice", "{diff}");
    assert_eq!(
        diff["missing_files"][0]["text"],
        format!("Studio uploads {address} with this write.")
    );
}

fn file_address_library(app: &App, id: i64, old: &str) -> studio_core::collection::Collection {
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let feed = studio_core::collection::FeedId(id);
    let row = collection.feed(feed).unwrap();
    let host = row.connector_id.unwrap();
    let folder = row.folder.as_deref().unwrap();
    let path = app.data.path().join("library").join(folder).join("old.mp3");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, b"old").unwrap();
    let file = collection
        .library_files(feed)
        .unwrap()
        .into_iter()
        .find(|file| file.source_url.as_deref() == Some(old))
        .unwrap();
    collection
        .set_library_file_local(
            file.id,
            3,
            "cba06b5736faf67e54b07b561eae94395e774c517a7d910a54369e1263ccfbd4",
            None,
        )
        .unwrap();
    collection
        .keep_library_file_path(file.id, host, "album/old.mp3")
        .unwrap();
    collection
}

#[tokio::test]
async fn file_address_routes_give_facts_refuse_add_remove_and_undo() {
    let old = "https://music.example/album/old.mp3";
    let new = "https://music.example/album/new.mp3";
    let index = studio_core::testing::TestServer::start(vec![(
        "/v1/feeds/917393e3-1b1e-5cef-ace4-edaa54e1f810",
        200,
        br#"{"data":{"feed_url":"https://music.example/a.xml","title":"Album"}}"#.to_vec(),
    )]);
    let xml = index_feed_xml().replace(ONE, old);
    let (app, id) = app_with_scripted_index(
        ScriptedReader::empty(),
        ScriptedFileReads::empty().with_status(new, 404),
        &index.url(""),
        &xml,
    )
    .await;
    let collection = file_address_library(&app, id, old);
    let feed = studio_core::collection::FeedId(id);
    let body = json!({ "old": old, "new": new });
    let (status, facts) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{id}/file-address"),
        Some(body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{facts}");
    assert_eq!(facts["movable"], true);
    assert_eq!(
        facts["status"],
        json!({ "kind": "missing", "http_status": 404 })
    );
    assert_eq!(facts["index_has_old"], true);
    let (status, _) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{id}/file-moves"),
        Some(json!({ "old": old, "new": "https://other.example/new.mp3" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(collection.draft_operations(feed).unwrap(), Vec::new());
    for _ in 0..2 {
        let (status, diff) = call(
            &app,
            "POST",
            &format!("/api/v1/feeds/{id}/file-moves"),
            Some(body.clone()),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{diff}");
        assert_eq!(diff["operations"].as_array().unwrap().len(), 2);
        assert_eq!(diff["file_moves"].as_array().unwrap().len(), 1);
        assert_eq!(diff["file_moves"][0]["level"], "warning");
        assert_eq!(diff["file_moves"][0]["old"], old);
    }
    assert_eq!(collection.draft_operations(feed).unwrap().len(), 2);
    assert!(!app.feeds.path().join("album/new.mp3").exists());
    let (_, facts) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{id}/file-address"),
        Some(body.clone()),
    )
    .await;
    assert_eq!(facts["status"]["kind"], "present");
    let (status, diff) = call(
        &app,
        "DELETE",
        &format!("/api/v1/feeds/{id}/file-moves"),
        Some(body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{diff}");
    assert_eq!(collection.draft_operations(feed).unwrap(), Vec::new());
    call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{id}/file-moves"),
        Some(body),
    )
    .await;
    let copy = collection.draft_operations(feed).unwrap()[0].id.0;
    let (status, _) = call(
        &app,
        "DELETE",
        &format!("/api/v1/feeds/{id}/operations/{copy}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(collection.draft_operations(feed).unwrap(), Vec::new());
}

#[tokio::test]
async fn file_address_status_read_does_not_hold_the_workspace_lock() {
    use std::sync::{Mutex, mpsc};
    use std::time::Duration;
    use studio_core::feed_reads::{FileReads, Probe};

    struct WaitingFiles {
        entered: mpsc::Sender<()>,
        release: Mutex<mpsc::Receiver<()>>,
    }
    impl FileReads for WaitingFiles {
        fn facts(&self, _: &str) -> (Option<u16>, Result<Option<u64>, String>) {
            self.entered.send(()).unwrap();
            self.release
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(10))
                .unwrap();
            (Some(404), Ok(None))
        }
        fn size(&self, _: &str) -> Result<Option<u64>, String> {
            Ok(None)
        }
        fn probe(&self, _: &str) -> Result<Option<Probe>, String> {
            Ok(None)
        }
    }
    let (entered, wait) = mpsc::channel();
    let (release, receiver) = mpsc::channel();
    let (app, id) = app_with_scripted_index(
        ScriptedReader::empty(),
        WaitingFiles {
            entered,
            release: Mutex::new(receiver),
        },
        "http://127.0.0.1:9",
        &feed_xml(""),
    )
    .await;
    let app = Arc::new(app);
    let pending_app = Arc::clone(&app);
    let pending = tokio::spawn(async move {
        call(
            &pending_app,
            "POST",
            &format!("/api/v1/feeds/{id}/file-address"),
            Some(json!({ "old": ONE, "new": TWO })),
        )
        .await
    });
    tokio::task::spawn_blocking(move || wait.recv_timeout(Duration::from_secs(10)).unwrap())
        .await
        .unwrap();
    let check = tokio::time::timeout(
        Duration::from_secs(5),
        call(&app, "GET", &format!("/api/v1/feeds/{id}/check"), None),
    )
    .await;
    release.send(()).unwrap();
    assert_eq!(check.unwrap().0, StatusCode::OK);
    let (status, facts) = pending.await.unwrap();
    assert_eq!(status, StatusCode::OK, "{facts}");
    assert_eq!(facts["status"]["http_status"], 404);
}

#[tokio::test]
async fn a_second_file_address_change_can_move_and_keep_the_original_file() {
    let source = "https://music.example/album/old.mp3";
    let old = "https://music.example/album/first.mp3";
    let new = "https://music.example/album/second.mp3";
    let (app, id) = app_with_scripted_index(
        ScriptedReader::empty(),
        ScriptedFileReads::empty().with_status(new, 404),
        "http://127.0.0.1:9",
        &index_feed_xml().replace(ONE, source),
    )
    .await;
    let collection = file_address_library(&app, id, source);
    let feed = studio_core::collection::FeedId(id);
    let (status, draft) = call(&app, "GET", &format!("/api/v1/feeds/{id}/draft"), None).await;
    assert_eq!(status, StatusCode::OK, "{draft}");
    // The user kept the first change, and the draft has the second address.
    studio_core::pipeline::edit_draft(&collection, feed, |model| {
        model.items[0].value.enclosure.as_mut().unwrap().url = Some(new.into());
    })
    .unwrap();
    let body = json!({ "old": old, "new": new });
    let (status, facts) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{id}/file-address"),
        Some(body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{facts}");
    assert_eq!(facts["movable"], true, "{facts}");
    assert_eq!(facts["status"]["kind"], "missing");

    let path = format!("/api/v1/feeds/{id}/file-moves");
    let (status, diff) = call(&app, "POST", &path, Some(body.clone())).await;
    assert_eq!(status, StatusCode::OK, "{diff}");
    let operations = collection.draft_operations(feed).unwrap();
    assert_eq!(operations.len(), 2);
    assert!(operations.iter().any(|op| op.path == "album/old.mp3"));
    assert!(operations.iter().any(|op| op.path == "album/second.mp3"));
    let (status, diff) = call(&app, "DELETE", &path, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{diff}");
    assert_eq!(collection.draft_operations(feed).unwrap(), Vec::new());
}

#[tokio::test]
async fn f230_feed_check_names_the_missing_publisher_page() {
    let playlist = feed_xml("").replace(
        "<podcast:medium>music</podcast:medium>",
        "<podcast:medium>musicL</podcast:medium>",
    );
    let (app, id) = app_with_scripted_index(
        ScriptedReader::empty(),
        ScriptedFileReads::empty(),
        "http://127.0.0.1:9",
        &playlist,
    )
    .await;
    let (status, check) = call(&app, "GET", &format!("/api/v1/feeds/{id}/check"), None).await;
    assert_eq!(status, StatusCode::OK);
    let finding = check["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|finding| finding["kind"] == "no_publisher_page")
        .unwrap();
    assert_eq!(
        finding["title"],
        "This feed has no artist, label or publisher page."
    );
}
