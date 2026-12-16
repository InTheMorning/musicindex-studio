//! Folder uploads and the announcement choice of the write.

use super::*;
use studio_core::connector::{Connector, Expected, LocalFolder};

struct NoPublicCheck;

impl studio_core::pipeline::AddressCheck for NoPublicCheck {
    fn check(&self, _address: &str) -> Result<(), String> {
        Err("The public file is not uploaded.".into())
    }
}

fn folder_upload_app(base: Option<String>) -> (App, i64) {
    let target = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    let data = tempfile::tempdir_in(&target).unwrap();
    let feeds = tempfile::tempdir_in(&target).unwrap();
    let mut workspace = Workspace::open(data.path())
        .unwrap()
        .with_musicindex("http://127.0.0.1:9")
        .with_lookup_relays(vec![UNUSED_RELAY.to_owned()])
        .with_address_check(std::sync::Arc::new(PassAll))
        .with_stream_check(std::sync::Arc::new(StubStream));
    if base.is_some() {
        workspace = workspace.with_address_check(std::sync::Arc::new(NoPublicCheck));
    }
    let host = LocalFolder::new(feeds.path(), base.clone());
    let connector = workspace
        .collection
        .add_connector("local", "Site", &host.config(), None)
        .unwrap();
    host.write("a/a.xml", FEED.as_bytes(), &Expected::Absent)
        .unwrap();
    let address = base.map_or_else(
        || "https://music.example/a/a.xml".to_owned(),
        |base| format!("{base}/a/a.xml"),
    );
    let feed = workspace
        .collection
        .add_feed(Some(&address), Some((connector, "a/a.xml")))
        .unwrap();
    studio_core::pipeline::refresh(&mut workspace.collection, &host, feed).unwrap();
    studio_core::pipeline::start_draft(&workspace.collection, &host, feed).unwrap();
    studio_core::pipeline::edit_draft(&workspace.collection, feed, |feed| {
        feed.title = Some("Changed".into());
    })
    .unwrap();
    workspace
        .collection
        .set_setting("library_root", &json!(data.path().join("library")))
        .unwrap();
    workspace.collection.set_feed_folder(feed, "album").unwrap();
    std::fs::create_dir_all(data.path().join("library/album")).unwrap();
    (
        App {
            router: local_router(workspace, Access::with_token(TOKEN, 4100)),
            data,
            feeds,
        },
        feed.0,
    )
}

fn queue(app: &App, feed: i64) -> Vec<(i64, String, i64)> {
    let db = rusqlite::Connection::open(app.data.path().join("collection.sqlite")).unwrap();
    let mut query = db
        .prepare("SELECT id, url, next_at FROM announcements WHERE feed_id = ?1 ORDER BY id")
        .unwrap();
    query
        .query_map([feed], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[tokio::test]
async fn folder_upload_defers_the_saved_choice_and_queues_each_write_once() {
    for enabled in [true, false] {
        let server = studio_core::testing::TestServer::start(Vec::new());
        let (app, feed) = folder_upload_app(Some(server.url("/music")));
        let (status, _) = call(
            &app,
            "PUT",
            "/api/v1/settings/announcements",
            Some(json!({"enabled": enabled})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (status, diff, text) = send(
            &app,
            request("GET", &format!("/api/v1/feeds/{feed}/diff"), None),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert_eq!(diff["folder_upload"]["path"], "a/a.xml");
        write_once(&app, feed).await;
        assert_eq!(queue(&app, feed), []);
        let (_, view) = call(
            &app,
            "GET",
            &format!("/api/v1/feeds/{feed}/upload-session"),
            None,
        )
        .await;
        assert_eq!(view["folder_upload"], true);
        assert_eq!(view["rows"][0]["address"], server.url("/music/a/a.xml"));
        call(
            &app,
            "PUT",
            "/api/v1/settings/announcements",
            Some(json!({"enabled": !enabled})),
        )
        .await;
        for body in [None, Some(b"old file".to_vec())] {
            if let Some(body) = body {
                server.set("/music/a/a.xml", 200, body);
            }
            let (status, result) = call(
                &app,
                "POST",
                &format!("/api/v1/feeds/{feed}/upload-session/check"),
                None,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{result}");
            assert_eq!(result["matched"], 0);
            assert_eq!(queue(&app, feed), []);
        }
        server.set(
            "/music/a/a.xml",
            200,
            std::fs::read(app.feeds.path().join("a/a.xml")).unwrap(),
        );
        let (status, result) = call(
            &app,
            "POST",
            &format!("/api/v1/feeds/{feed}/upload-session/check"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{result}");
        assert_eq!(result["matched"], 1);
        let first = queue(&app, feed);
        assert_eq!(first.len(), usize::from(enabled));
        if enabled {
            assert_eq!(first[0].1, server.url("/music/a/a.xml"));
            let db = rusqlite::Connection::open(app.data.path().join("collection.sqlite")).unwrap();
            db.execute(
                "UPDATE announcements SET state = 'sent' WHERE feed_id = ?1",
                [feed],
            )
            .unwrap();
        }
        call(
            &app,
            "POST",
            &format!("/api/v1/feeds/{feed}/upload-session/check"),
            None,
        )
        .await;
        assert_eq!(queue(&app, feed), first);
    }
}

#[tokio::test]
async fn a_folder_without_a_public_address_keeps_the_write_announcement() {
    let (app, feed) = folder_upload_app(None);
    let (_, diff) = call(&app, "GET", &format!("/api/v1/feeds/{feed}/diff"), None).await;
    assert!(diff["folder_upload"].is_null());
    write_once(&app, feed).await;
    assert_eq!(queue(&app, feed).len(), 1);
}
