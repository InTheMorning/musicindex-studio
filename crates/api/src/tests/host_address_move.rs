//! Public address moves (ADR 0348 items 5 to 12).

use super::*;
use studio_core::collection::{ConnectorId, FeedId};
use studio_core::connector::{Connector, Expected, LocalFolder};

fn address_app(written: bool) -> (App, i64, i64) {
    let target = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    let data = tempfile::tempdir_in(&target).unwrap();
    let feeds = tempfile::tempdir_in(&target).unwrap();
    let mut workspace = Workspace::open(data.path())
        .unwrap()
        .with_musicindex("http://127.0.0.1:9")
        .with_lookup_relays(vec![UNUSED_RELAY.to_owned()])
        .with_address_check(std::sync::Arc::new(PassAll));
    workspace
        .collection
        .set_setting("library_root", &json!(data.path().join("library")))
        .unwrap();
    let host = LocalFolder::new(feeds.path(), Some("https://old.example/music".to_owned()));
    let connector = workspace
        .collection
        .add_connector("local", "Site", &host.config(), None)
        .unwrap();
    host.write("artist/a.xml", FEED.as_bytes(), &Expected::Absent)
        .unwrap();
    let feed = workspace
        .collection
        .add_feed(
            Some("https://old.example/music/artist/a.xml"),
            Some((connector, "artist/a.xml")),
        )
        .unwrap();
    studio_core::pipeline::refresh(&mut workspace.collection, &host, feed).unwrap();
    if written {
        workspace
            .collection
            .record_feed_write(feed, 1, None)
            .unwrap();
        workspace
            .collection
            .record_written_xml(feed, FEED.as_bytes())
            .unwrap();
    }
    (
        App {
            router: local_router(workspace, Access::with_token(TOKEN, 4100)),
            data,
            feeds,
        },
        connector.0,
        feed.0,
    )
}

#[tokio::test]
async fn host_address_move_keeps_the_connector_until_review_and_restores_the_draft_on_discard() {
    let (app, host, feed) = address_app(true);
    let (status, hosts) = call(&app, "GET", "/api/v1/connectors", None).await;
    assert_eq!(status, StatusCode::OK, "{hosts}");
    assert_eq!(
        hosts
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == host)
            .unwrap()["written_feed_count"],
        1
    );
    let (status, answer) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"base_url":"https://new.example/music"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(
        answer["feeds"][0]["outcome"]["outcome"], "changed",
        "{answer}"
    );
    let collection = collection_of(&app);
    let row = collection.connector(ConnectorId(host)).unwrap();
    assert!(row.config.contains("old.example"));
    let draft = collection.draft(FeedId(feed)).unwrap().unwrap();
    let model = studio_core::feed::Feed::read(
        &studio_core::xml::Document::parse_bytes(&draft.draft_xml).unwrap(),
    )
    .unwrap();
    let url = "https://new.example/music/artist/a.xml";
    assert_eq!(model.self_url(), Some(url));
    assert_eq!(model.new_feed_url.as_deref(), Some(url));
    let (status, diff, text) = send(
        &app,
        request("GET", &format!("/api/v1/feeds/{feed}/diff"), None),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{text}");
    assert_eq!(diff["folder_upload"]["address"], url);
    assert_eq!(diff["host_address_move"]["pointer"], true);
    let (_, ticket) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{feed}/pointer-file-ticket"),
        None,
    )
    .await;
    assert!(ticket["ticket"].is_string());
    let (status, _) = call(
        &app,
        "DELETE",
        &format!("/api/v1/change-sets/{}", answer["id"]),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(collection.draft(FeedId(feed)).unwrap().is_none());
    assert!(
        studio_core::address::host_address_move(&collection, FeedId(feed))
            .unwrap()
            .is_none()
    );
    assert!(
        collection
            .connector(ConnectorId(host))
            .unwrap()
            .config
            .contains("old.example")
    );
}

#[tokio::test]
async fn host_address_move_of_an_unwritten_feed_has_no_review() {
    let (app, host, feed) = address_app(false);
    let (status, answer) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"base_url":"https://new.example/music"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert!(answer["operation"].is_null());
    assert_eq!(
        collection_of(&app)
            .feed(FeedId(feed))
            .unwrap()
            .public_url
            .as_deref(),
        Some("https://new.example/music/artist/a.xml")
    );
    let collection = collection_of(&app);
    assert!(collection.draft(FeedId(feed)).unwrap().is_none());
    assert!(
        collection
            .connector(ConnectorId(host))
            .unwrap()
            .config
            .contains("new.example")
    );
}

#[tokio::test]
async fn host_address_move_writes_the_folder_and_keeps_pointer_checks() {
    let server = studio_core::testing::TestServer::start(Vec::new());
    let (app, host, feed) = address_app(true);
    let second = FEED.replace("g-1", "g-2");
    server.set("/new/second.xml", 200, second.as_bytes().to_vec());
    std::fs::write(app.feeds.path().join("second.xml"), second).unwrap();
    let (status, imported) = call(
        &app,
        "POST",
        "/api/v1/feeds/import",
        Some(json!({"urls": [server.url("/new/second.xml")]})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{imported}");
    let second = FeedId(imported["added"][0]["id"].as_i64().unwrap());
    assert_eq!(collection_of(&app).feed(second).unwrap().connector_id, None);
    let (status, answer) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"base_url":server.url("/new")})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["linked_count"], 0);
    assert_eq!(answer["linked"], json!([]));
    let (status, written) = write_now(&app, feed).await;
    assert_eq!(status, StatusCode::OK, "{written}");
    assert_eq!(written["linked_count"], 1);
    assert_eq!(written["linked"].as_array().unwrap().len(), 1);
    assert_eq!(written["linked"][0]["id"], second.0);
    assert_eq!(written["linked"][0]["connector_id"], host);
    assert_eq!(written["linked"][0]["path"], "second.xml");
    assert_eq!(written["public_url"], server.url("/new/artist/a.xml"));
    assert_eq!(
        collection_of(&app).feed(second).unwrap().connector_id,
        Some(ConnectorId(host))
    );
    let (status, session) = call(
        &app,
        "GET",
        &format!("/api/v1/feeds/{feed}/upload-session"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{session}");
    assert_eq!(session["rows"].as_array().unwrap().len(), 2);
    assert_eq!(session["rows"][0]["kind"], "pointer_file");
    assert_eq!(
        session["rows"][0]["address"],
        "https://old.example/music/artist/a.xml"
    );
    assert_eq!(
        session["rows"][1]["address"],
        server.url("/new/artist/a.xml")
    );
    assert!(
        collection_of(&app)
            .setting(&format!("folder_announcement_{feed}"))
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
async fn remote_host_address_moves_keep_the_stored_path_and_need_no_separate_pointer() {
    for (kind, config) in [
        (
            "sftp",
            json!({"host":"sftp.example","port":22,"user":"artist","root":"/music","login":"agent","host_key":"SHA256:test","base_url":"https://old.example/music"}),
        ),
        (
            "s3",
            json!({"endpoint":"https://s3.example","region":"auto","bucket":"music","url_style":"path","prefix":"music/","base_url":"https://old.example/music"}),
        ),
    ] {
        let (app, _, feed) = address_app(true);
        let (status, _) = call(&app, "GET", &format!("/api/v1/feeds/{feed}/draft"), None).await;
        assert_eq!(status, StatusCode::OK);
        let mut collection = collection_of(&app);
        let host = collection
            .add_connector(kind, "Remote", &config.to_string(), None)
            .unwrap();
        collection
            .set_feed_location(
                FeedId(feed),
                host,
                "artist/a.xml",
                Some("https://old.example/music/artist/a.xml"),
            )
            .unwrap();
        let (status, answer) = call(
            &app,
            "PUT",
            &format!("/api/v1/connectors/{}", host.0),
            Some(json!({"base_url":"https://new.example/music"})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{kind}: {answer}");
        assert_eq!(
            answer["feeds"][0]["outcome"]["outcome"], "changed",
            "{answer}"
        );
        let movement = studio_core::address::host_address_move(&collection, FeedId(feed))
            .unwrap()
            .unwrap();
        assert!(!movement.pointer);
        assert_eq!(movement.url, "https://new.example/music/artist/a.xml");
        let draft = collection.draft_feed_move(FeedId(feed)).unwrap().unwrap();
        assert_eq!(draft.connector_id, host);
        assert_eq!(draft.path, "artist/a.xml");
        assert!(
            collection
                .connector(host)
                .unwrap()
                .config
                .contains("old.example")
        );
    }
}

fn second_written_feed(app: &App, host: i64, path: &str, address: &str) -> i64 {
    let mut collection = collection_of(app);
    let folder = LocalFolder::new(
        app.feeds.path(),
        Some("https://old.example/music".to_owned()),
    );
    let xml = FEED.replace("<title>Album</title>", "<title>Second</title>");
    folder
        .write(path, xml.as_bytes(), &Expected::Absent)
        .unwrap();
    let feed = collection
        .add_feed(Some(address), Some((ConnectorId(host), path)))
        .unwrap();
    studio_core::pipeline::refresh(&mut collection, &folder, feed).unwrap();
    collection.record_feed_write(feed, 1, None).unwrap();
    collection.record_written_xml(feed, xml.as_bytes()).unwrap();
    feed.0
}

#[tokio::test]
async fn a_remote_pointer_recheck_requires_a_completed_move_and_different_bytes() {
    let server = studio_core::testing::TestServer::start(Vec::new());
    let (app, host, feed) = address_app(true);
    let mut collection = collection_of(&app);
    collection
        .set_connector_config(ConnectorId(host), "{}")
        .unwrap();
    let db = rusqlite::Connection::open(app.data.path().join("collection.sqlite")).unwrap();
    db.execute("UPDATE connectors SET kind = 'sftp' WHERE id = ?1", [host])
        .unwrap();
    let setting = format!("host_address_move_{feed}");
    let earlier = server.url("/old.xml");
    let new = server.url("/new.xml");
    let mut movement = json!({"connector_id":host,"base_url":server.url(""),"from_url":earlier,
        "url":new,"pointer":false,"completed":false,"pointer_bytes":[]});
    collection.set_setting(&setting, &movement).unwrap();
    let path = format!("/api/v1/feeds/{feed}/host-address-move/check");
    let (status, answer) = call(&app, "POST", &path, None).await;
    assert_eq!(status, StatusCode::CONFLICT, "{answer}");
    assert_eq!(server.requests("/old.xml"), 0);
    movement["completed"] = json!(true);
    collection.set_setting(&setting, &movement).unwrap();
    collection
        .set_feed_location(FeedId(feed), ConnectorId(host), "artist/a.xml", Some(&new))
        .unwrap();
    let ticket = format!("/api/v1/feeds/{feed}/pointer-file-ticket");
    for (code, bytes, pointer) in [
        (200, FEED, false),
        (200, "Earlier bytes", true),
        (503, "", false),
    ] {
        server.set("/old.xml", code, bytes.as_bytes().to_vec());
        let (status, answer) = call(&app, "POST", &path, None).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
        assert_eq!(answer["pointer"], pointer);
        let (status, _) = call(&app, "POST", &ticket, None).await;
        assert_eq!(
            status,
            if pointer {
                StatusCode::OK
            } else {
                StatusCode::CONFLICT
            }
        );
    }
}

#[tokio::test]
async fn an_s3_address_move_checks_for_a_pointer_after_the_write() {
    let bucket = studio_core::testing::fake_s3::FakeS3::start("bk");
    bucket.allow_public_reads();
    let base_url = format!("{}/bk/feeds", bucket.url());
    let new_url = format!("{base_url}/album.xml");
    let (app, server, feed) = outside_app_with(|_| {
        studio_core::move_link::ScriptedReader::empty().with_feed(
            &new_url,
            &new_url,
            Some("g-1"),
            Some(&new_url),
            Some(&new_url),
        )
    })
    .await;
    set_library_root(&app);
    make_vault(&app).await;
    let (status, host) = call(&app, "POST", "/api/v1/connectors", Some(s3_body(&bucket))).await;
    assert_eq!(status, StatusCode::CREATED, "{host}");
    let host = ConnectorId(host["id"].as_i64().unwrap());
    let earlier = server.url("/album.xml");
    let mut collection = collection_of(&app);
    let mut config: Value =
        serde_json::from_str(&collection.connector(host).unwrap().config).unwrap();
    config["base_url"] = json!(server.url(""));
    collection
        .set_connector_config(host, &config.to_string())
        .unwrap();
    collection
        .set_feed_location(FeedId(feed), host, "album.xml", Some(&earlier))
        .unwrap();
    collection.record_feed_write(FeedId(feed), 1, None).unwrap();
    collection
        .record_written_xml(FeedId(feed), FEED.as_bytes())
        .unwrap();
    bucket.put_object("feeds/album.xml", FEED.as_bytes());
    let (status, refreshed) =
        call(&app, "POST", &format!("/api/v1/feeds/{feed}/refresh"), None).await;
    assert_eq!(status, StatusCode::OK, "{refreshed}");

    let (status, review) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{}", host.0),
        Some(json!({"base_url":base_url})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{review}");
    let reads = server.requests("/album.xml");
    let (status, diff) = call(&app, "GET", &format!("/api/v1/feeds/{feed}/diff"), None).await;
    assert_eq!(status, StatusCode::OK, "{diff}");
    assert_eq!(server.requests("/album.xml"), reads);
    let (status, written) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{feed}/write"),
        Some(json!({"diff_id":diff["id"]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{written}");
    assert_eq!(
        written["host_address_move"],
        json!({"from_url":earlier,"url":new_url,"pointer":true})
    );
    assert_eq!(server.requests("/album.xml"), reads + 1);
    let (status, ticket) = call(
        &app,
        "POST",
        &format!("/api/v1/feeds/{feed}/pointer-file-ticket"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{ticket}");
    let (status, _, bytes) =
        send_raw(&app, download_request(ticket["ticket"].as_str().unwrap())).await;
    assert_eq!(status, StatusCode::OK);
    let pointer = studio_core::xml::Document::parse_bytes(&bytes).unwrap();
    assert_eq!(
        studio_core::feed::Feed::read(&pointer)
            .unwrap()
            .new_feed_url
            .as_deref(),
        Some(new_url.as_str())
    );
}

#[tokio::test]
async fn host_address_move_changes_the_connector_after_the_remaining_feed_is_discarded() {
    for discard_set in [false, true] {
        let (app, host, feed) = address_app(true);
        let earlier = "https://old.example/music/artist/b.xml";
        let second = second_written_feed(&app, host, "artist/b.xml", earlier);
        let (status, answer) = call(
            &app,
            "PUT",
            &format!("/api/v1/connectors/{host}"),
            Some(json!({"base_url":"https://new.example/music"})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{answer}");
        let (status, written) = write_now(&app, feed).await;
        assert_eq!(status, StatusCode::OK, "{written}");
        let collection = collection_of(&app);
        assert!(
            collection
                .connector(ConnectorId(host))
                .unwrap()
                .config
                .contains("old.example")
        );
        if discard_set {
            let (status, text) = call(
                &app,
                "DELETE",
                &format!("/api/v1/change-sets/{}", answer["id"]),
                None,
            )
            .await;
            assert_eq!(status, StatusCode::NO_CONTENT, "{text}");
        } else {
            studio_core::pipeline::discard_draft(&collection, FeedId(second)).unwrap();
        }
        assert!(
            collection
                .connector(ConnectorId(host))
                .unwrap()
                .config
                .contains("new.example")
        );
        assert_eq!(
            collection
                .feed(FeedId(second))
                .unwrap()
                .public_url
                .as_deref(),
            Some(earlier)
        );
        collection
            .set_address(
                FeedId(second),
                studio_core::address::AddressSource::Folder,
                Some("https://new.example/music/artist/b.xml"),
            )
            .unwrap();
        assert_eq!(
            collection
                .feed(FeedId(second))
                .unwrap()
                .public_url
                .as_deref(),
            Some(earlier)
        );
    }
}

#[tokio::test]
async fn host_address_collision_makes_no_draft_or_change_set() {
    let (app, host, feed) = address_app(true);
    let second = second_written_feed(
        &app,
        host,
        "artist/b.xml",
        "https://new.example/music/artist/a.xml",
    );
    let collection = collection_of(&app);
    let before = studio_core::change_set::change_sets(&collection)
        .unwrap()
        .len();
    let (status, answer) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"base_url":"https://new.example/music"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{answer}");
    assert_eq!(answer["error"]["code"], "conflict", "{answer}");
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(message.contains(&format!("feed {feed}")), "{answer}");
    assert!(message.contains(&format!("feed {second}")), "{answer}");
    assert!(collection.draft(FeedId(feed)).unwrap().is_none());
    assert!(collection.draft(FeedId(second)).unwrap().is_none());
    assert_eq!(
        studio_core::change_set::change_sets(&collection)
            .unwrap()
            .len(),
        before
    );
    assert!(
        collection
            .connector(ConnectorId(host))
            .unwrap()
            .config
            .contains("old.example")
    );
}
