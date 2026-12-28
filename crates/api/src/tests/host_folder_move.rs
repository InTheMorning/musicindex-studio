//! Folder change checks (ADR 0348 items 1 to 4).

use super::*;
use studio_core::connector::{Connector, Expected, LocalFolder};

fn folder_app() -> (App, i64, i64) {
    let target = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    let data = tempfile::tempdir_in(&target).unwrap();
    let feeds = tempfile::tempdir_in(&target).unwrap();
    let mut workspace = Workspace::open(data.path()).unwrap();
    let host = LocalFolder::new(feeds.path(), Some("https://music.example/files".to_owned()));
    let id = workspace
        .collection
        .add_connector("local", "Files", &host.config(), None)
        .unwrap();
    host.write("a.xml", FEED.as_bytes(), &Expected::Absent)
        .unwrap();
    host.write("artist/release/song.mp3", b"song", &Expected::Absent)
        .unwrap();
    host.write(".notes", b"notes", &Expected::Absent).unwrap();
    let feed = workspace
        .collection
        .add_feed(None, Some((id, "a.xml")))
        .unwrap();
    workspace
        .collection
        .set_address(
            feed,
            studio_core::address::AddressSource::Folder,
            Some("https://music.example/files/a.xml"),
        )
        .unwrap();
    (
        App {
            router: local_router(workspace, Access::with_token(TOKEN, 4100)),
            data,
            feeds,
        },
        id.0,
        feed.0,
    )
}

async fn saved_root(app: &App, host: i64) -> Value {
    let (status, rows) = call(app, "GET", "/api/v1/connectors", None).await;
    assert_eq!(status, StatusCode::OK, "{rows}");
    let row = rows
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == host)
        .unwrap();
    serde_json::from_str::<Value>(row["config"].as_str().unwrap()).unwrap()["root"].clone()
}

#[tokio::test]
async fn folder_move_preserves_paths_bytes_and_public_addresses() {
    let (app, host, feed) = folder_app();
    let new = app.data.path().join("new");
    let plan_url = format!("/api/v1/connectors/{host}/folder-move-plan");
    let (status, plan) = call(&app, "POST", &plan_url, Some(json!({"root": new}))).await;
    assert_eq!(status, StatusCode::OK, "{plan}");
    assert_eq!(
        plan["paths"],
        json!([".notes", "a.xml", "artist/release/song.mp3"])
    );
    assert_eq!(
        plan["message"],
        "Studio moves 3 files to this folder. The public addresses stay the same."
    );
    assert!(!new.exists());
    let before = collection_of(&app)
        .feed(studio_core::collection::FeedId(feed))
        .unwrap();
    assert_eq!(
        before.public_url.as_deref(),
        Some("https://music.example/files/a.xml")
    );
    let (status, answer) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"root": new})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    for path in plan["paths"].as_array().unwrap() {
        let path = path.as_str().unwrap();
        assert!(!app.feeds.path().join(path).exists());
        assert!(new.join(path).is_file());
    }
    assert_eq!(std::fs::read(new.join("a.xml")).unwrap(), FEED.as_bytes());
    assert_eq!(
        std::fs::read(new.join("artist/release/song.mp3")).unwrap(),
        b"song"
    );
    assert_eq!(saved_root(&app, host).await, json!(new));
    let after = collection_of(&app)
        .feed(studio_core::collection::FeedId(feed))
        .unwrap();
    assert_eq!(before.public_url, after.public_url);
    let config: Value = serde_json::from_str(answer["config"].as_str().unwrap()).unwrap();
    assert_eq!(config["base_url"], "https://music.example/files");
}

#[cfg(unix)]
#[tokio::test]
async fn folder_move_copy_failure_keeps_all_sources_and_the_host_folder() {
    use std::os::unix::fs::PermissionsExt;

    let (app, host, _) = folder_app();
    let new = app.data.path().join("new");
    let closed = new.join("artist/release");
    std::fs::create_dir_all(&closed).unwrap();
    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o500)).unwrap();
    let (status, answer) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"root": new, "name": "Changed"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{answer}");
    assert_eq!(
        answer["error"]["message"],
        "Studio could not move the files. Check the folder, then try again."
    );
    assert!(
        answer["error"]["details"]["detail"]
            .as_str()
            .unwrap()
            .contains("artist/release/song.mp3")
    );
    assert!(new.join(".notes").is_file());
    assert_eq!(
        std::fs::read(app.feeds.path().join("a.xml")).unwrap(),
        FEED.as_bytes()
    );
    assert_eq!(
        std::fs::read(app.feeds.path().join(".notes")).unwrap(),
        b"notes"
    );
    assert_eq!(
        std::fs::read(app.feeds.path().join("artist/release/song.mp3")).unwrap(),
        b"song"
    );
    assert_eq!(saved_root(&app, host).await, json!(app.feeds.path()));
    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o700)).unwrap();
    let (status, answer) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"root": new})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

#[tokio::test]
async fn folder_move_conflict_names_the_file_and_copies_nothing() {
    let (app, host, _) = folder_app();
    let new = app.data.path().join("new");
    std::fs::create_dir_all(new.join("artist/release")).unwrap();
    std::fs::write(new.join("artist/release/song.mp3"), b"different").unwrap();
    for (method, suffix) in [("POST", "/folder-move-plan"), ("PUT", "")] {
        let (status, answer) = call(
            &app,
            method,
            &format!("/api/v1/connectors/{host}{suffix}"),
            Some(json!({"root": new})),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{answer}");
        assert!(
            answer["error"]["message"]
                .as_str()
                .unwrap()
                .contains("artist/release/song.mp3")
        );
        assert!(!new.join(".notes").exists());
        assert!(!new.join("a.xml").exists());
        assert!(app.feeds.path().join("a.xml").is_file());
        assert_eq!(saved_root(&app, host).await, json!(app.feeds.path()));
    }
}

#[cfg(unix)]
#[tokio::test]
async fn a_folder_that_studio_cannot_write_gives_a_step_and_keeps_the_cause() {
    use std::os::unix::fs::PermissionsExt;

    let (app, host, _) = folder_app();
    let parent = app.data.path().join("read-only");
    std::fs::create_dir(&parent).unwrap();
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o555)).unwrap();
    let (status, answer) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"root": parent.join("new")})),
    )
    .await;
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{answer}");
    assert_eq!(
        answer["error"]["text"],
        "Studio could not move the files. Check the folder, then try again.",
        "musicindex ADR 0162 R-LANG-7: the page shows only `text`"
    );
    let detail = answer["error"]["details"]["detail"].as_str().unwrap();
    assert!(detail.contains("ermission denied"), "{detail}");
}

#[tokio::test]
async fn folder_move_of_an_empty_folder_has_no_files() {
    let (app, host, _) = folder_app();
    std::fs::remove_file(app.feeds.path().join("a.xml")).unwrap();
    std::fs::remove_file(app.feeds.path().join(".notes")).unwrap();
    std::fs::remove_file(app.feeds.path().join("artist/release/song.mp3")).unwrap();
    let not_folder = app.data.path().join("not-folder");
    std::fs::write(&not_folder, b"keep").unwrap();
    let (status, answer) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"root": not_folder})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{answer}");
    assert_eq!(saved_root(&app, host).await, json!(app.feeds.path()));
    let new = app.data.path().join("empty");
    let (status, plan) = call(
        &app,
        "POST",
        &format!("/api/v1/connectors/{host}/folder-move-plan"),
        Some(json!({"root": new})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{plan}");
    assert_eq!(plan["paths"], json!([]));
    assert_eq!(plan["message"], "The folder has no files. Nothing moves.");
    let (status, answer) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"root": new})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(saved_root(&app, host).await, json!(new));
    assert!(new.is_dir());
}
