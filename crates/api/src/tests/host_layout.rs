//! File host layout and file list checks (ADR 0339 items 22 to 30).

use super::*;
use std::fmt::Write as _;
use std::time::Duration;
use studio_core::collection::{ConnectorId, FeedId};
use studio_core::connector::{Connector, Expected, LocalFolder};
use studio_core::{host_layout, manual_upload};

fn layout_app() -> (App, i64, i64) {
    let data = tempfile::tempdir().unwrap();
    let feeds = tempfile::tempdir().unwrap();
    let mut workspace = Workspace::open(data.path())
        .unwrap()
        .with_musicindex("http://127.0.0.1:9")
        .with_lookup_relays(vec![UNUSED_RELAY.to_owned()])
        .with_keysend(None)
        .with_address_check(std::sync::Arc::new(PassAll));
    workspace
        .collection
        .set_setting("library_root", &json!(data.path().join("library")))
        .unwrap();
    let config = json!({ "root": feeds.path(), "base_url": null }).to_string();
    let host = workspace
        .collection
        .add_connector("local", "Files", &config, None)
        .unwrap();
    let connector = LocalFolder::new(feeds.path(), None);
    let id = workspace
        .collection
        .add_feed(None, Some((host, "Songs/Album/album.xml")))
        .unwrap();
    workspace.collection.set_feed_folder(id, "album").unwrap();
    let xml = FEED.replace("<item><guid>t-1</guid></item>",
        "<item><guid>t-1</guid><title>Song</title><enclosure url=\"pending:Songs/Album/Song.mp3\" type=\"audio/mpeg\" length=\"5\"/></item>");
    connector
        .write("Songs/Album/album.xml", xml.as_bytes(), &Expected::Absent)
        .unwrap();
    connector
        .write("Songs/Album/Song.mp3", b"music", &Expected::Absent)
        .unwrap();
    connector
        .write("notes.txt", b"keep", &Expected::Absent)
        .unwrap();
    let library = workspace.library().unwrap();
    library
        .write_feed_xml("album", "album.xml", xml.as_bytes())
        .unwrap();
    std::fs::write(library.path("album", "Song.mp3"), b"music").unwrap();
    let file = workspace
        .collection
        .add_library_file(
            id,
            "Song.mp3",
            5,
            Some(&manual_upload::sha256(b"music")),
            "audio/mpeg",
            true,
            None,
            None,
        )
        .unwrap();
    workspace
        .collection
        .record_library_file_path(file, host, "Songs/Album/Song.mp3")
        .unwrap();
    let model =
        studio_core::feed::Feed::read(&studio_core::xml::Document::parse(&xml).unwrap()).unwrap();
    workspace
        .collection
        .record_state(id, &model, &manual_upload::version(xml.as_bytes()))
        .unwrap();
    studio_core::inventory::scan(&workspace.collection, &workspace.hosts().unwrap(), host).unwrap();
    (
        App {
            router: local_router(workspace, Access::with_token(TOKEN, 4100)),
            data,
            feeds,
        },
        host.0,
        id.0,
    )
}

#[tokio::test]
async fn layout_example_uses_a_release_not_an_artist_page() {
    let (app, _, _) = layout_app();
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let host = collection
        .add_connector(
            "local",
            "Example",
            &json!({"root": app.feeds.path()}).to_string(),
            None,
        )
        .unwrap();
    collection
        .set_host_layout_value(host, r#"{"kind":"artist_release"}"#, true)
        .unwrap();
    let artist = make_artist_page(&app, host.0, "sara-jade.xml", "Sara Jade").await;
    let (status, list) = call(&app, "GET", "/api/v1/connectors", None).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let example = list
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == host.0)
        .unwrap();
    assert_eq!(
        example["layout_example"],
        json!(["artist/release/release.xml", "artist/release/Song.mp3"])
    );
    let mut body = new_feed_body(host.0, "sink-or-swim.xml", "Sink or Swim", None, None);
    body["publisher_id"] = artist["id"].clone();
    make_feed(&app, body).await;
    let (status, list) = call(&app, "GET", "/api/v1/connectors", None).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let example = list
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == host.0)
        .unwrap();
    assert_eq!(
        example["layout_example"],
        json!([
            "sara-jade/sink-or-swim/sink-or-swim.xml",
            "sara-jade/sink-or-swim/Song.mp3"
        ])
    );
}

#[tokio::test]
async fn layout_move_uses_review_and_keeps_unrelated_files() {
    let (app, host, feed) = layout_app();
    let (status, made) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert!(made["id"].is_i64(), "{made}");
    assert!(app.feeds.path().join("Songs/Album/Song.mp3").is_file());
    assert!(!app.feeds.path().join("Song.mp3").exists());
    let (status, answer) = write_now(&app, feed).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(
        std::fs::read(app.feeds.path().join("Song.mp3")).unwrap(),
        b"music"
    );
    assert!(!app.feeds.path().join("Songs/Album/Song.mp3").exists());
    assert!(!app.feeds.path().join("Songs/Album/album.xml").exists());
    let written = std::fs::read_to_string(app.feeds.path().join("album.xml")).unwrap();
    assert!(written.contains("pending:Song.mp3"), "{written}");
    assert_eq!(
        std::fs::read(app.feeds.path().join("notes.txt")).unwrap(),
        b"keep"
    );
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    assert_eq!(
        collection.feed(FeedId(feed)).unwrap().path.as_deref(),
        Some("album.xml")
    );
    let file = collection.library_files(FeedId(feed)).unwrap().remove(0);
    let workspace = Workspace::open(app.data.path()).unwrap();
    let planned = studio_core::inventory::planned_path(
        &collection,
        &workspace.hosts().unwrap(),
        &collection.feed(FeedId(feed)).unwrap(),
        &file,
    )
    .unwrap();
    assert_eq!(planned.path, "Song.mp3");
}

#[tokio::test]
async fn host_files_route_gives_groups_references_and_last_checks() {
    let (app, host, _) = layout_app();
    let (status, list) = call(
        &app,
        "GET",
        &format!("/api/v1/connectors/{host}/files"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let group = list["groups"]["Songs/Album"].as_array().unwrap();
    let song = group
        .iter()
        .find(|file| file["path"] == "Songs/Album/Song.mp3")
        .unwrap();
    assert_eq!(song["size"], 5);
    assert_eq!(song["used_by"], json!(["Album"]));
    assert_eq!(song["on_site"], "Not checked");
    assert_eq!(list["groups"][""][0]["used_by"], json!([]));
}

#[tokio::test]
async fn a_public_host_refuses_a_layout_change_before_a_draft_changes() {
    let (app, host, feed) = layout_app();
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    collection.record_feed_write(FeedId(feed), 1, None).unwrap();
    collection
        .set_connector_config(
            ConnectorId(host),
            &json!({"root": app.feeds.path(), "base_url":"https://files.example"}).to_string(),
        )
        .unwrap();
    drop(collection);
    let (status, error) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["error"]["code"], "layout_public");
    assert!(!app.feeds.path().join("Song.mp3").exists());
}

#[tokio::test]
async fn server_backup_returns_a_named_zip_and_keeps_read_errors_at_the_end() {
    let app = app_with_rules(1_000_000);
    let (status, host) = call(
        &app,
        "POST",
        "/api/v1/connectors",
        Some(json!({"kind":"temporary"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{host}");
    let host = host["id"].as_i64().unwrap();
    let host_name = {
        let collection =
            studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
                .unwrap();
        collection.connector(ConnectorId(host)).unwrap().name
    };
    let folder = app.data.path().join(crate::workspace::TEMPORARY_FOLDER);
    std::fs::write(folder.join("notes.txt"), b"keep").unwrap();
    std::fs::write(folder.join("missing.txt"), b"gone").unwrap();
    let endpoint = format!("/api/v1/connectors/{host}/backup");
    let (status, plan) = call(&app, "GET", &endpoint, None).await;
    assert_eq!(status, StatusCode::OK, "{plan}");
    assert_eq!(plan["server"], true);
    assert_eq!(plan["plan"]["file_count"], 2);
    assert_eq!(plan["plan"]["total_bytes"], 8);
    let (status, answer) = call(&app, "POST", &endpoint, None).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let name = answer["file_name"].as_str().unwrap();
    assert!(name.starts_with(&format!("{host_name}-")), "{name}");
    assert!(
        std::path::Path::new(name)
            .extension()
            .is_some_and(|ext| ext == "zip"),
        "{name}"
    );
    std::fs::remove_file(folder.join("missing.txt")).unwrap();
    let response = app
        .router
        .clone()
        .oneshot(request(
            "GET",
            &format!(
                "/media/download?ticket={}",
                answer["ticket"].as_str().unwrap()
            ),
            None,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "application/zip");
    assert_eq!(
        response.headers()[header::CONTENT_DISPOSITION]
            .to_str()
            .unwrap(),
        crate::media::attachment(name)
    );
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    assert!(
        bytes
            .windows(b"notes.txt".len())
            .any(|part| part == b"notes.txt")
    );
    assert!(
        bytes
            .windows(b"studio-backup-errors.txt".len())
            .any(|part| part == b"studio-backup-errors.txt")
    );
    assert!(
        bytes
            .windows(b"missing.txt: The file is missing.".len())
            .any(|part| part == b"missing.txt: The file is missing.")
    );
}

#[tokio::test]
async fn desktop_backup_keeps_its_folder_and_records_it_for_show_in_folder() {
    let data = tempfile::tempdir().unwrap();
    let feeds = tempfile::tempdir().unwrap();
    let backup = tempfile::tempdir().unwrap();
    let selected = backup.path().canonicalize().unwrap();
    let workspace = Workspace::open(data.path()).unwrap();
    let host = workspace
        .collection
        .add_connector(
            "local",
            "Files",
            &json!({"root": feeds.path()}).to_string(),
            None,
        )
        .unwrap();
    std::fs::create_dir(feeds.path().join("album")).unwrap();
    std::fs::write(feeds.path().join("album/song.mp3"), b"song").unwrap();
    let revealed = std::sync::Arc::new(std::sync::Mutex::new(None));
    let opened = revealed.clone();
    let choice = selected.clone();
    let app = App {
        router: crate::local_router_with_desktop_files(
            workspace,
            Access::with_token(TOKEN, 4100),
            crate::DroppedFiles::default(),
            crate::WindowClose::default(),
            None,
            crate::DesktopFiles {
                folder_picker: Some(std::sync::Arc::new(move |_| {
                    let folder = choice.clone();
                    Box::pin(async move { Some(folder) })
                })),
                folder_reveal: Some(std::sync::Arc::new(move |folder| {
                    *opened.lock().unwrap() = Some(folder);
                    Ok(())
                })),
                ..crate::DesktopFiles::default()
            },
        ),
        data,
        feeds,
    };
    let endpoint = format!("/api/v1/connectors/{}/backup", host.0);
    let (status, plan) = call(&app, "GET", &endpoint, None).await;
    assert_eq!(status, StatusCode::OK, "{plan}");
    assert_eq!(plan["server"], false);
    assert!(plan["folder"].is_null());
    assert_eq!(plan["plan"]["copy_count"], 1);
    assert_eq!(plan["plan"]["files"][0]["path"], "album/song.mp3");
    assert_eq!(
        call(&app, "POST", &endpoint, None).await.0,
        StatusCode::CONFLICT
    );

    let (status, folder) = call(&app, "POST", &format!("{endpoint}/folder"), None).await;
    assert_eq!(status, StatusCode::OK, "{folder}");
    assert_eq!(folder["folder"], json!(selected));
    let (status, result) = call(&app, "POST", &endpoint, None).await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["copied"], 1);
    assert_eq!(result["errors"], json!(Vec::<String>::new()));
    assert_eq!(
        std::fs::read(selected.join("album/song.mp3")).unwrap(),
        b"song"
    );
    let (status, plan) = call(&app, "GET", &endpoint, None).await;
    assert_eq!(status, StatusCode::OK, "{plan}");
    assert_eq!(plan["folder"], json!(selected));
    assert_eq!(plan["plan"]["copy_count"], 0);
    assert_eq!(plan["plan"]["last_backup"]["copied"], 1);

    let (status, _) = call(
        &app,
        "POST",
        "/api/v1/show-in-folder",
        Some(json!({"path": selected})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(*revealed.lock().unwrap(), Some(selected));
}

fn desktop_app_without_picker(workspace: Workspace, data: tempfile::TempDir) -> App {
    App {
        router: crate::local_router_with_desktop_files(
            workspace,
            Access::with_token(TOKEN, 4100),
            crate::DroppedFiles::default(),
            crate::WindowClose::default(),
            None,
            crate::DesktopFiles::default(),
        ),
        data,
        feeds: tempfile::tempdir().unwrap(),
    }
}

#[tokio::test]
async fn a_shell_with_no_picker_takes_a_typed_folder_and_keeps_the_earlier_one_after_a_failed_plan()
{
    let data = tempfile::tempdir().unwrap();
    let feeds = tempfile::tempdir().unwrap();
    let first = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir().unwrap();
    let workspace = Workspace::open(data.path()).unwrap();
    let host = workspace
        .collection
        .add_connector(
            "local",
            "Files",
            &json!({"root": feeds.path()}).to_string(),
            None,
        )
        .unwrap();
    std::fs::write(feeds.path().join("song.mp3"), b"song").unwrap();
    let app = desktop_app_without_picker(workspace, data);
    let endpoint = format!("/api/v1/connectors/{}/backup", host.0);
    let folder = format!("{endpoint}/folder");
    let (status, _) = call(&app, "POST", &folder, None).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = call(&app, "POST", &folder, Some(json!({"path": "relative"}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let selected = first.path().canonicalize().unwrap();
    let (status, view) = call(&app, "POST", &folder, Some(json!({"path": first.path()}))).await;
    assert_eq!(status, StatusCode::OK, "{view}");
    assert_eq!(view["folder"], json!(selected));
    assert_eq!(view["plan"]["copy_count"], 1);
    let (status, result) = call(&app, "POST", &endpoint, None).await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["copied"], 1);

    // The old ZIP route also works in this shell.
    let (status, answer) = call(
        &app,
        "POST",
        &format!("/api/v1/connectors/{}/zip", host.0),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert!(answer["ticket"].is_string());

    // A plan that does not read keeps the folder in the collection.
    std::fs::remove_dir_all(feeds.path()).unwrap();
    let (status, error) = call(&app, "POST", &folder, Some(json!({"path": second.path()}))).await;
    assert_ne!(status, StatusCode::OK, "{error}");
    let (status, view) = call(&app, "GET", &endpoint, None).await;
    assert_ne!(status, StatusCode::OK, "{view}");
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    assert_eq!(collection.host_backup_folder(host).unwrap(), Some(selected));
}

#[tokio::test]
async fn a_blossom_host_backup_lists_the_kept_blobs() {
    let data = tempfile::tempdir().unwrap();
    let server = studio_core::testing::blossom::TestBlossom::start();
    let mut workspace = Workspace::open(data.path()).unwrap();
    let host = workspace
        .collection
        .add_connector(
            "blossom",
            "Media",
            &json!({
                "public_key": "ab".repeat(32),
                "servers": [server.url()],
                "signing": "signer",
            })
            .to_string(),
            None,
        )
        .unwrap();
    workspace
        .collection
        .replace_kept_blobs(
            host,
            &[studio_core::connector::KeptBlob {
                path: "album/song.mp3".to_owned(),
                sha256: "cd".repeat(32),
                size: 5,
            }],
        )
        .unwrap();
    let app = desktop_app_without_picker(workspace, data);
    let (status, view) = call(
        &app,
        "GET",
        &format!("/api/v1/connectors/{}/backup", host.0),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{view}");
    assert_eq!(view["plan"]["file_count"], 1);
    assert_eq!(view["plan"]["total_bytes"], 5);
}

#[tokio::test]
async fn a_temporary_area_uses_the_final_address_for_placeholder_guids() {
    let app = app_with_rules(1_000_000);
    let (_, host) = call(
        &app,
        "POST",
        "/api/v1/connectors",
        Some(json!({"kind":"temporary"})),
    )
    .await;
    let host = host["id"].as_i64().unwrap();
    let mut collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let feed = collection
        .add_feed(None, Some((ConnectorId(host), "album.xml")))
        .unwrap();
    let bytes = br#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><title>Album</title><podcast:guid>pending-album</podcast:guid></channel></rss>"#.to_vec();
    collection
        .save_draft(
            feed,
            &studio_core::collection::DraftRow {
                base_version: None,
                base_xml: Vec::new(),
                draft_xml: bytes,
            },
        )
        .unwrap();
    drop(collection);
    let path = format!("/api/v1/connectors/{host}");
    let (status, result) = call(&app, "PUT", &path, Some(json!({"base_url":""}))).await;
    assert_eq!(status, StatusCode::OK, "{result}");
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    assert_eq!(
        studio_core::pipeline::draft_model(&collection, feed)
            .unwrap()
            .0
            .podcast_guid
            .as_deref(),
        Some("pending-album")
    );
    drop(collection);
    let (status, result) = call(
        &app,
        "PUT",
        &path,
        Some(json!({"base_url":"https://final.example/music"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    assert_eq!(
        studio_core::pipeline::draft_model(&collection, feed)
            .unwrap()
            .0
            .podcast_guid,
        Some(studio_core::guid::podcast_guid_for_url(
            "https://final.example/music/album.xml"
        ))
    );
    assert!(matches!(
        host_layout::current(&collection, ConnectorId(host)).unwrap(),
        host_layout::Layout::ArtistRelease
    ));
}

use std::sync::{Arc, Mutex};
use studio_core::connector::{ConnectorError, FileList, FileRead, ListedFile, Stamp, Version};
use studio_core::inventory::Hosts;

struct FailThird {
    folder: LocalFolder,
    attempts: Arc<Mutex<Vec<String>>>,
    fail_at: Option<usize>,
    feed_stat_missing: std::sync::atomic::AtomicBool,
}
impl Connector for FailThird {
    fn read(&self, path: &str) -> Result<Option<FileRead>, ConnectorError> {
        self.folder.read(path)
    }
    fn write(
        &self,
        path: &str,
        bytes: &[u8],
        expected: &Expected,
    ) -> Result<Version, ConnectorError> {
        let mut attempts = self.attempts.lock().unwrap();
        attempts.push(path.to_owned());
        if Some(attempts.len()) == self.fail_at {
            return self.folder.write("../outside", bytes, expected);
        }
        self.folder.write(path, bytes, expected)
    }
    fn public_url(&self, _path: &str) -> Option<String> {
        None
    }
    fn list(&self) -> Result<FileList, ConnectorError> {
        self.folder.list()
    }
    fn stat(&self, path: &str) -> Result<Option<ListedFile>, ConnectorError> {
        let found = self.folder.stat(path)?;
        if path == "album.xml"
            && found.is_some()
            && self
                .feed_stat_missing
                .load(std::sync::atomic::Ordering::SeqCst)
        {
            return Ok(None);
        }
        Ok(found)
    }
    fn delete(&self, path: &str, stamp: &Stamp) -> Result<(), ConnectorError> {
        self.folder.delete(path, stamp)
    }
}

fn five_file_fixture(
    app: &App,
    host: i64,
    feed: i64,
) -> (studio_core::library::Library, LocalFolder) {
    let workspace = Workspace::open(app.data.path()).unwrap();
    let library = workspace.library().unwrap();
    let folder = LocalFolder::new(app.feeds.path(), None);
    let old = folder.read("Songs/Album/album.xml").unwrap().unwrap();
    let mut xml = String::from_utf8(old.bytes).unwrap();
    let mut additions = String::new();
    for number in 2..=5 {
        let name = format!("Song{number}.mp3");
        let bytes = format!("music{number}");
        folder
            .write(
                &format!("Songs/Album/{name}"),
                bytes.as_bytes(),
                &Expected::Absent,
            )
            .unwrap();
        std::fs::write(library.path("album", &name), &bytes).unwrap();
        let file = workspace
            .collection
            .add_library_file(
                FeedId(feed),
                &name,
                bytes.len() as u64,
                Some(&manual_upload::sha256(bytes.as_bytes())),
                "audio/mpeg",
                true,
                None,
                None,
            )
            .unwrap();
        workspace
            .collection
            .record_library_file_path(file, ConnectorId(host), &format!("Songs/Album/{name}"))
            .unwrap();
        write!(additions,
            "<item><guid>track-{number}</guid><enclosure url=\"pending:Songs/Album/{name}\" type=\"audio/mpeg\" length=\"{}\"/></item>",
            bytes.len()
        ).unwrap();
    }
    xml = xml.replace("</channel>", &format!("{additions}</channel>"));
    folder
        .write(
            "Songs/Album/album.xml",
            xml.as_bytes(),
            &Expected::Version(old.version),
        )
        .unwrap();
    library
        .write_feed_xml("album", "album.xml", xml.as_bytes())
        .unwrap();
    (library, folder)
}

#[tokio::test]
async fn a_layout_write_stops_at_file_three_and_retries_from_that_file() {
    let (app, host, feed) = layout_app();
    let (library, folder) = five_file_fixture(&app, host, feed);
    let (status, made) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let mut workspace = Workspace::open(app.data.path()).unwrap();
    let attempts = Arc::new(Mutex::new(Vec::new()));
    let mut hosts = Hosts::new();
    hosts.insert(
        ConnectorId(host),
        Box::new(FailThird {
            folder,
            attempts: attempts.clone(),
            fail_at: Some(3),
            feed_stat_missing: std::sync::atomic::AtomicBool::new(false),
        }),
    );
    let reader = studio_core::move_link::ScriptedReader::empty();
    let diff =
        studio_core::pipeline::diff(&workspace.collection, &hosts, &library, FeedId(feed)).unwrap();
    assert!(
        studio_core::pipeline::write_draft(
            &mut workspace.collection,
            &hosts,
            &library,
            &PassAll,
            &reader,
            FeedId(feed),
            &diff.id
        )
        .is_err()
    );
    let first = attempts.lock().unwrap().clone();
    assert_eq!(first.len(), 3);
    assert!(!app.feeds.path().join("album.xml").exists());
    assert!(app.feeds.path().join("Songs/Album/Song.mp3").exists());
    let diff =
        studio_core::pipeline::diff(&workspace.collection, &hosts, &library, FeedId(feed)).unwrap();
    studio_core::pipeline::write_draft(
        &mut workspace.collection,
        &hosts,
        &library,
        &PassAll,
        &reader,
        FeedId(feed),
        &diff.id,
    )
    .unwrap();
    let attempts = attempts.lock().unwrap();
    for path in &first[..2] {
        assert_eq!(
            attempts.iter().filter(|attempt| *attempt == path).count(),
            1
        );
    }
    assert_eq!(
        attempts
            .iter()
            .filter(|attempt| **attempt == first[2])
            .count(),
        2
    );
    assert!(app.feeds.path().join("Song5.mp3").is_file());
    assert!(!app.feeds.path().join("Songs/Album/album.xml").exists());
    assert!(app.feeds.path().join("notes.txt").is_file());
}

#[tokio::test]
async fn a_layout_move_keeps_a_placeholder_file_of_a_different_host() {
    let (app, host, feed) = layout_app();
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let other_root = app.data.path().join("other-host");
    std::fs::create_dir_all(&other_root).unwrap();
    let other = collection
        .add_connector(
            "local",
            "Other",
            &json!({"root":other_root,"base_url":null}).to_string(),
            None,
        )
        .unwrap();
    let file = collection.library_files(FeedId(feed)).unwrap().remove(0);
    rusqlite::Connection::open(app.data.path().join("collection.sqlite"))
        .unwrap()
        .execute(
            "DELETE FROM library_file_paths WHERE library_file_id = ?1 AND connector_id = ?2",
            rusqlite::params![file.id.0, host],
        )
        .unwrap();
    collection
        .record_library_file_path(file.id, other, "Songs/Album/Song.mp3")
        .unwrap();
    drop(collection);
    let (status, made) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let (status, answer) = write_now(&app, feed).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert!(app.feeds.path().join("Songs/Album/Song.mp3").is_file());
    assert!(!app.feeds.path().join("Song.mp3").exists());
}

#[tokio::test]
async fn a_layout_write_keeps_deletions_after_a_feed_stat_failure() {
    let (app, host, feed) = layout_app();
    let (status, made) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let mut workspace = Workspace::open(app.data.path()).unwrap();
    let library = workspace.library().unwrap();
    let mut hosts = Hosts::new();
    hosts.insert(
        ConnectorId(host),
        Box::new(FailThird {
            folder: LocalFolder::new(app.feeds.path(), None),
            attempts: Arc::default(),
            fail_at: None,
            feed_stat_missing: std::sync::atomic::AtomicBool::new(true),
        }),
    );
    let reader = studio_core::move_link::ScriptedReader::empty();
    let diff =
        studio_core::pipeline::diff(&workspace.collection, &hosts, &library, FeedId(feed)).unwrap();
    let error = studio_core::pipeline::write_draft(
        &mut workspace.collection,
        &hosts,
        &library,
        &PassAll,
        &reader,
        FeedId(feed),
        &diff.id,
    )
    .unwrap_err();
    assert_eq!(
        error.kind(),
        studio_core::pipeline::PipelineErrorKind::NotVerified
    );
    assert!(app.feeds.path().join("Songs/Album/Song.mp3").exists());
    assert!(app.feeds.path().join("Songs/Album/album.xml").exists());
    let diff =
        studio_core::pipeline::diff(&workspace.collection, &hosts, &library, FeedId(feed)).unwrap();
    studio_core::pipeline::write_draft(
        &mut workspace.collection,
        &hosts,
        &library,
        &PassAll,
        &reader,
        FeedId(feed),
        &diff.id,
    )
    .unwrap_err();
    assert!(app.feeds.path().join("Songs/Album/Song.mp3").exists());
    assert!(app.feeds.path().join("Songs/Album/album.xml").exists());
    assert!(app.feeds.path().join("Song.mp3").exists());
    assert!(app.feeds.path().join("album.xml").exists());
}

#[tokio::test]
async fn a_layout_retry_confirms_earlier_copies_before_deletion() {
    let (app, host, feed) = layout_app();
    let (library, folder) = five_file_fixture(&app, host, feed);
    let (status, made) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let mut workspace = Workspace::open(app.data.path()).unwrap();
    let attempts = Arc::new(Mutex::new(Vec::new()));
    let mut hosts = Hosts::new();
    hosts.insert(
        ConnectorId(host),
        Box::new(FailThird {
            folder,
            attempts: attempts.clone(),
            fail_at: Some(3),
            feed_stat_missing: std::sync::atomic::AtomicBool::new(false),
        }),
    );
    let reader = studio_core::move_link::ScriptedReader::empty();
    let diff =
        studio_core::pipeline::diff(&workspace.collection, &hosts, &library, FeedId(feed)).unwrap();
    assert!(
        studio_core::pipeline::write_draft(
            &mut workspace.collection,
            &hosts,
            &library,
            &PassAll,
            &reader,
            FeedId(feed),
            &diff.id
        )
        .is_err()
    );
    let first = attempts.lock().unwrap().clone();
    assert_eq!(first.len(), 3);
    assert!(!app.feeds.path().join("album.xml").exists());
    assert!(app.feeds.path().join("Songs/Album/Song.mp3").exists());
    std::fs::remove_file(app.feeds.path().join(&first[0])).unwrap();
    let diff =
        studio_core::pipeline::diff(&workspace.collection, &hosts, &library, FeedId(feed)).unwrap();
    let result = studio_core::pipeline::write_draft(
        &mut workspace.collection,
        &hosts,
        &library,
        &PassAll,
        &reader,
        FeedId(feed),
        &diff.id,
    );
    assert!(result.is_err(), "{result:?}");
    for name in [
        "Song.mp3",
        "Song2.mp3",
        "Song3.mp3",
        "Song4.mp3",
        "Song5.mp3",
        "album.xml",
    ] {
        assert!(app.feeds.path().join("Songs/Album").join(name).exists());
    }
}

#[tokio::test]
async fn a_layout_change_keeps_feed_xml_on_another_host() {
    let (app, host, feed) = layout_app();
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let root = app.data.path().join("other");
    let other = collection
        .add_connector(
            "local",
            "Other",
            &json!({"root":root,"base_url":null}).to_string(),
            None,
        )
        .unwrap();
    let xml = std::fs::read(app.feeds.path().join("Songs/Album/album.xml")).unwrap();
    LocalFolder::new(&root, None)
        .write("album.xml", &xml, &Expected::Absent)
        .unwrap();
    collection
        .set_feed_connector(FeedId(feed), other, "album.xml")
        .unwrap();
    collection
        .set_files_connector(FeedId(feed), Some(ConnectorId(host)))
        .unwrap();
    drop(collection);
    let (status, made) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    assert!(collection.draft_feed_move(FeedId(feed)).unwrap().is_none());
    assert!(
        collection
            .draft_operations(FeedId(feed))
            .unwrap()
            .iter()
            .any(|op| op.kind == studio_core::collection::DraftOperationKind::Copy)
    );
    assert_eq!(
        collection.feed(FeedId(feed)).unwrap().connector_id,
        Some(other)
    );
    let (status, answer) = write_now(&app, feed).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert!(root.join("album.xml").is_file());
    assert!(!app.feeds.path().join("album.xml").exists());
    assert!(app.feeds.path().join("Song.mp3").is_file());
}

#[tokio::test]
async fn a_manual_file_list_uses_the_last_failed_check() {
    let (app, _, feed) = layout_app();
    let server = studio_core::testing::TestServer::start(vec![]);
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let host = collection
        .add_connector(
            "manual",
            "Manual",
            &json!({"keeps_address_on_replace":false,"keeps_names":true,"base_url":server.url("")})
                .to_string(),
            None,
        )
        .unwrap();
    let file = collection.library_files(FeedId(feed)).unwrap().remove(0);
    let address = server.url("/Album/Song.mp3");
    collection
        .put_manual_host_file(
            host,
            file.id,
            &address,
            file.size,
            &file.media_type,
            file.sha256.as_deref().unwrap(),
        )
        .unwrap();
    collection
        .record_library_file_path(file.id, host, "Album/Song.mp3")
        .unwrap();
    let package = [manual_upload::PackageFile {
        pointer_url: None,
        path: "Album/Song.mp3".to_owned(),
        source: None,
        bytes: None,
        address: Some(address),
        sha256: file.sha256.unwrap(),
    }];
    let path = format!("/api/v1/connectors/{}/files", host.0);
    for (bytes, expected, text) in [
        (b"music".as_slice(), true, "Match"),
        (b"different".as_slice(), false, "Not at its address yet"),
    ] {
        server.set("/Album/Song.mp3", 200, bytes.to_vec());
        let check = manual_upload::check_package(
            &studio_core::web::Web::with_policy(&studio_core::net::NetPolicy::Open),
            &package,
        )
        .remove(0);
        assert_eq!(check.matches, expected);
        collection
            .set_setting(
                &format!("host_checks_{}", host.0),
                &json!({check.path:check.matches}),
            )
            .unwrap();
        let (status, list) = call(&app, "GET", &path, None).await;
        assert_eq!(status, StatusCode::OK, "{list}");
        assert_eq!(list["groups"]["Album"][0]["on_site"], text, "{list}");
    }
}

fn add_new_release_song(app: &App, feed: FeedId, media_path: &str) {
    let workspace = Workspace::open(app.data.path()).unwrap();
    assert!(
        workspace
            .collection
            .feed(feed)
            .unwrap()
            .known_guid
            .is_none()
    );
    let library = workspace.library().unwrap();
    std::fs::create_dir_all(library.path("new-release", "")).unwrap();
    workspace
        .collection
        .set_feed_folder(feed, "new-release")
        .unwrap();
    std::fs::write(library.path("new-release", "Song.mp3"), b"new music").unwrap();
    workspace
        .collection
        .add_library_file(
            feed,
            "Song.mp3",
            9,
            Some(&manual_upload::sha256(b"new music")),
            "audio/mpeg",
            true,
            None,
            None,
        )
        .unwrap();
    studio_core::pipeline::edit_draft(&workspace.collection, feed, |model| {
        model
            .items
            .push(studio_core::feed::Entry::new(studio_core::feed::Item {
                title: Some("Song".to_owned()),
                guid: Some("new-song".to_owned()),
                enclosure: Some(studio_core::feed::Enclosure {
                    url: Some(format!("pending:{media_path}")),
                    length: Some("9".to_owned()),
                    media_type: Some("audio/mpeg".to_owned()),
                }),
                ..Default::default()
            }));
    })
    .unwrap();
    drop(workspace);
}

async fn layout_artist(app: &App, host: i64, with_label: bool) -> Value {
    let artist = make_artist_page(app, host, "artist.xml", "Artist").await;
    if with_label {
        let label = make_feed(
            app,
            new_feed_body(host, "label.xml", "Label", Some("publisher"), Some("label")),
        )
        .await;
        let mut seed = new_feed_body(host, "seed.xml", "Seed", None, None);
        seed["publisher_id"] = artist["id"].clone();
        let seed = make_feed(app, seed).await;
        let collection =
            studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
                .unwrap();
        studio_core::publisher::link(
            &collection,
            FeedId(label["id"].as_i64().unwrap()),
            FeedId(seed["id"].as_i64().unwrap()),
            None,
        )
        .unwrap();
    }
    artist
}

#[tokio::test]
async fn new_release_writes_use_each_layout_with_and_without_a_label() {
    for label in [false, true] {
        for (kind, feed_path, media_path) in [
            (
                "label_artist_release",
                "artist/release/release.xml",
                "artist/release/Song.mp3",
            ),
            (
                "artist_release",
                "artist/release/release.xml",
                "artist/release/Song.mp3",
            ),
            ("release", "release/release.xml", "release/Song.mp3"),
            ("flat", "release.xml", "Song.mp3"),
            (
                "found",
                "Songs/release/release.xml",
                "Songs/release/Song.mp3",
            ),
        ] {
            let (app, host, _) = layout_app();
            let artist = layout_artist(&app, host, label).await;
            let collection = studio_core::collection::Collection::open(
                &app.data.path().join("collection.sqlite"),
            )
            .unwrap();
            let layout = if kind == "found" {
                json!({"kind":kind,"media":"Songs/{release}","feed_inside":true})
            } else {
                json!({"kind":kind})
            };
            collection
                .set_host_layout_value(ConnectorId(host), &layout.to_string(), true)
                .unwrap();
            drop(collection);
            let mut body = new_feed_body(host, "release.xml", "Release", None, None);
            body["publisher_id"] = artist["id"].clone();
            let release = make_feed(&app, body).await;
            assert_eq!(release["path"], feed_path, "{kind}, label={label}");
            let feed = FeedId(release["id"].as_i64().unwrap());
            add_new_release_song(&app, feed, media_path);
            let (status, answer) = write_now(&app, feed.0).await;
            assert_eq!(status, StatusCode::OK, "{kind}: {answer}");
            assert!(app.feeds.path().join(feed_path).is_file());
            assert_eq!(
                std::fs::read(app.feeds.path().join(media_path)).unwrap(),
                b"new music"
            );
        }
    }
}

#[tokio::test]
async fn found_layout_creation_uses_page_links_and_omits_empty_parts() {
    for (artist, label, folder) in [
        (false, false, ""),
        (true, false, "artist/"),
        (true, true, "label/artist/"),
    ] {
        for inside in [false, true] {
            let (app, host, _) = layout_app();
            let page = if artist {
                Some(layout_artist(&app, host, label).await)
            } else {
                None
            };
            let collection = studio_core::collection::Collection::open(
                &app.data.path().join("collection.sqlite"),
            )
            .unwrap();
            collection
                .set_host_layout_value(
                    ConnectorId(host),
                    &json!({"kind":"found","media":"{label}/{artist}/{release}/","feed_inside":inside}).to_string(),
                    true,
                )
                .unwrap();
            let mut body = new_feed_body(host, "release.xml", "Release", None, None);
            if let Some(page) = page {
                body["publisher_id"] = page["id"].clone();
            }
            let release = make_feed(&app, body).await;
            let feed_path = format!(
                "{folder}{}release.xml",
                if inside { "release/" } else { "" }
            );
            let media_path = format!("{folder}release/Song.mp3");
            assert_eq!(release["path"], feed_path);
            let feed = FeedId(release["id"].as_i64().unwrap());
            assert_eq!(
                host_layout::paths(
                    &collection,
                    &collection.feed(feed).unwrap(),
                    &host_layout::current(&collection, ConnectorId(host)).unwrap(),
                    "Song.mp3",
                )
                .unwrap(),
                (feed_path.clone(), media_path.clone()),
            );
            if !artist {
                continue;
            }
            add_new_release_song(&app, feed, &media_path);
            let (status, answer) = write_now(&app, feed.0).await;
            assert_eq!(status, StatusCode::OK, "{answer}");
            assert!(app.feeds.path().join(feed_path).is_file());
            assert!(app.feeds.path().join(media_path).is_file());
        }
    }
}

#[tokio::test]
async fn a_manual_layout_move_checks_the_new_path_after_adding_a_public_address() {
    let (app, _, _) = layout_app();
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut workspace = Workspace::open(app.data.path()).unwrap();
    let host = workspace
        .collection
        .add_connector(
            "manual",
            "Manual",
            &json!({"keeps_names":true,"keeps_address_on_replace":false}).to_string(),
            None,
        )
        .unwrap();
    let artist = layout_artist(&app, host.0, false).await;
    let mut body = new_feed_body(host.0, "release.xml", "Release", None, None);
    body["publisher_id"] = artist["id"].clone();
    let release = make_feed(&app, body).await;
    assert_eq!(release["path"], "artist/release/release.xml");
    let feed = FeedId(release["id"].as_i64().unwrap());
    for update in [
        json!({"folder_layout":{"kind":"flat"}}),
        json!({"base_url":server.url("")}),
    ] {
        let (status, answer) = call(
            &app,
            "PUT",
            &format!("/api/v1/connectors/{}", host.0),
            Some(update),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{answer}");
    }
    let hosts = workspace.hosts().unwrap();
    let library = workspace.library().unwrap();
    let web = studio_core::web::Web::with_policy(&studio_core::net::NetPolicy::Open);
    let diff = studio_core::pipeline::diff(&workspace.collection, &hosts, &library, feed).unwrap();
    manual_upload::start(
        &workspace.collection,
        &hosts,
        &library,
        &web,
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    let package =
        manual_upload::package(&workspace.collection, &hosts, &library, &web, feed, false).unwrap();
    assert_eq!(package.len(), 1);
    assert_eq!(package[0].path, "release.xml");
    let bytes = package[0].bytes.as_ref().unwrap();
    server.set("/release.xml", 200, bytes.clone());
    let result = manual_upload::check_upload(
        &mut workspace.collection,
        hosts,
        &library,
        &web,
        &studio_core::move_link::WebFeedReader::with_web(studio_core::web::Web::with_policy(
            &studio_core::net::NetPolicy::Open,
        )),
        feed,
        Some(diff.id.as_str()),
    )
    .unwrap();
    assert!(result.written);
    assert_eq!((result.matched, result.count), (1, 1));
    let model =
        studio_core::feed::Feed::read(&studio_core::xml::Document::parse_bytes(bytes).unwrap())
            .unwrap();
    assert_eq!(model.self_url(), Some(server.url("/release.xml").as_str()));
    let row = workspace.collection.feed(feed).unwrap();
    assert_eq!(row.path.as_deref(), Some("release.xml"));
    assert_eq!(
        row.public_url.as_deref(),
        Some(server.url("/release.xml").as_str())
    );
    assert!(
        workspace
            .collection
            .draft_feed_move(feed)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        workspace.collection.draft_operations(feed).unwrap().len(),
        0
    );
}

#[tokio::test]
async fn discard_restores_the_unwritten_manual_feed_address() {
    let (app, _, _) = layout_app();
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut workspace = Workspace::open(app.data.path()).unwrap();
    let host = workspace
        .collection
        .add_connector(
            "manual",
            "Manual",
            &json!({"keeps_names":true,"keeps_address_on_replace":false}).to_string(),
            None,
        )
        .unwrap();
    let artist = layout_artist(&app, host.0, false).await;
    let mut body = new_feed_body(host.0, "release.xml", "Release", None, None);
    body["publisher_id"] = artist["id"].clone();
    let release = make_feed(&app, body).await;
    assert_eq!(release["path"], "artist/release/release.xml");
    let feed = FeedId(release["id"].as_i64().unwrap());
    let path = format!("/api/v1/connectors/{}", host.0);
    let (status, made) = call(
        &app,
        "PUT",
        &path,
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let (status, answer) = call(&app, "PUT", &path, Some(json!({"base_url":server.url("")}))).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let (status, answer) = call(
        &app,
        "DELETE",
        &format!("/api/v1/change-sets/{}", made["id"]),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{answer}");
    let expected = server.url("/artist/release/release.xml");
    assert_eq!(
        workspace
            .collection
            .feed(feed)
            .unwrap()
            .public_url
            .as_deref(),
        Some(expected.as_str())
    );
    let hosts = workspace.hosts().unwrap();
    let library = workspace.library().unwrap();
    let web = studio_core::web::Web::with_policy(&studio_core::net::NetPolicy::Open);
    let diff = studio_core::pipeline::diff(&workspace.collection, &hosts, &library, feed).unwrap();
    manual_upload::start(
        &workspace.collection,
        &hosts,
        &library,
        &web,
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    let package =
        manual_upload::package(&workspace.collection, &hosts, &library, &web, feed, false).unwrap();
    assert_eq!(package.len(), 1);
    assert_eq!(package[0].path, "artist/release/release.xml");
    let bytes = package[0].bytes.as_ref().unwrap();
    let model =
        studio_core::feed::Feed::read(&studio_core::xml::Document::parse_bytes(bytes).unwrap())
            .unwrap();
    assert_eq!(model.self_url(), Some(expected.as_str()));
    server.set("/artist/release/release.xml", 200, bytes.clone());
    let result = manual_upload::check_upload(
        &mut workspace.collection,
        hosts,
        &library,
        &web,
        &studio_core::move_link::WebFeedReader::with_web(studio_core::web::Web::with_policy(
            &studio_core::net::NetPolicy::Open,
        )),
        feed,
        Some(diff.id.as_str()),
    )
    .unwrap();
    assert!(result.written);
    assert_eq!((result.matched, result.count), (1, 1));
}

#[tokio::test]
async fn layout_discard_restores_the_selection_and_allows_a_new_plan() {
    let (app, host, feed) = layout_app();
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let before = collection.host_layout_values(ConnectorId(host)).unwrap().0;
    let path = format!("/api/v1/connectors/{host}");
    let (status, made) = call(
        &app,
        "PUT",
        &path,
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let (status, answer) = call(
        &app,
        "DELETE",
        &format!("/api/v1/change-sets/{}", made["id"]),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{answer}");
    assert_eq!(
        collection.host_layout_values(ConnectorId(host)).unwrap().0,
        before
    );
    assert!(collection.draft_feed_move(FeedId(feed)).unwrap().is_none());
    let (status, made) = call(
        &app,
        "PUT",
        &path,
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert!(collection.draft_feed_move(FeedId(feed)).unwrap().is_some());
    let (status, answer) = call(&app, "DELETE", &format!("/api/v1/feeds/{feed}/draft"), None).await;
    assert!(status.is_success(), "{answer}");
    assert_eq!(
        collection.host_layout_values(ConnectorId(host)).unwrap().0,
        before,
        "Finding 255, ADR 0377 item 70. The discard of the last draft restores the layout."
    );
}

#[tokio::test]
async fn layout_collision_refuses_the_full_plan_before_state_changes() {
    let (app, host, _) = layout_app();
    let mut collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let other = collection
        .add_feed(None, Some((ConnectorId(host), "Other/album.xml")))
        .unwrap();
    let folder = LocalFolder::new(app.feeds.path(), None);
    folder
        .write("Other/album.xml", FEED.as_bytes(), &Expected::Absent)
        .unwrap();
    let model =
        studio_core::feed::Feed::read(&studio_core::xml::Document::parse(FEED).unwrap()).unwrap();
    collection
        .record_state(other, &model, &manual_upload::version(FEED.as_bytes()))
        .unwrap();
    let before = collection.host_layout_values(ConnectorId(host)).unwrap().0;
    let (status, answer) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{answer}");
    assert_eq!(
        collection.host_layout_values(ConnectorId(host)).unwrap().0,
        before
    );
    assert_eq!(
        studio_core::change_set::change_sets(&collection).unwrap(),
        []
    );
    for feed in collection.feeds().unwrap() {
        assert!(collection.draft(feed.id).unwrap().is_none());
    }
}

#[tokio::test]
async fn a_manual_layout_change_uses_records_without_stat() {
    let (app, _, feed) = layout_app();
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let host = collection
        .add_connector(
            "manual",
            "Manual",
            &json!({"keeps_names":true,"keeps_address_on_replace":false}).to_string(),
            None,
        )
        .unwrap();
    collection
        .set_feed_connector(FeedId(feed), host, "Songs/Album/album.xml")
        .unwrap();
    collection
        .set_files_connector(FeedId(feed), Some(host))
        .unwrap();
    let file = collection.library_files(FeedId(feed)).unwrap().remove(0);
    collection
        .record_library_file_path(file.id, host, "Songs/Album/Song.mp3")
        .unwrap();
    let xml = std::fs::read(app.feeds.path().join("Songs/Album/album.xml")).unwrap();
    collection
        .save_draft(
            FeedId(feed),
            &studio_core::collection::DraftRow {
                base_version: None,
                base_xml: Vec::new(),
                draft_xml: xml,
            },
        )
        .unwrap();
    let (status, made) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{}", host.0),
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert_eq!(
        collection
            .draft_feed_move(FeedId(feed))
            .unwrap()
            .unwrap()
            .path,
        "album.xml"
    );
    assert!(
        collection
            .draft_operations(FeedId(feed))
            .unwrap()
            .iter()
            .any(|op| op.path == "Song.mp3")
    );
    let workspace = Workspace::open(app.data.path()).unwrap();
    let diff = studio_core::pipeline::diff(
        &collection,
        &workspace.hosts().unwrap(),
        &workspace.library().unwrap(),
        FeedId(feed),
    )
    .unwrap();
    assert!(
        diff.operations
            .iter()
            .all(|operation| operation.connector_id != host)
    );
    let (status, list) = call(
        &app,
        "GET",
        &format!("/api/v1/connectors/{}/files", host.0),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let files = list["groups"]["Songs/Album"].as_array().unwrap();
    assert!(
        files
            .iter()
            .any(|file| file["path"] == "Songs/Album/album.xml")
    );
}

#[tokio::test]
async fn a_layout_change_retries_a_feed_that_could_not_start() {
    let (app, host, feed) = layout_app();
    let old = app.feeds.path().join("Songs/Album/album.xml");
    let bytes = std::fs::read(&old).unwrap();
    std::fs::remove_file(&old).unwrap();
    let path = format!("/api/v1/connectors/{host}");
    let (status, answer) = call(
        &app,
        "PUT",
        &path,
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    assert!(collection.draft_feed_move(FeedId(feed)).unwrap().is_none());
    std::fs::write(&old, bytes).unwrap();
    let (status, answer) = call(
        &app,
        "PUT",
        &path,
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert!(collection.draft_feed_move(FeedId(feed)).unwrap().is_some());
}

#[tokio::test]
async fn manual_file_lists_keep_folders_and_verified_feed_files_in_both_modes() {
    for keeps_names in [false, true] {
        let (app, _, feed) = layout_app();
        let collection =
            studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
                .unwrap();
        let host = collection
            .add_connector(
                "manual",
                "Manual",
                &json!({"keeps_names":keeps_names,"keeps_address_on_replace":false}).to_string(),
                None,
            )
            .unwrap();
        collection
            .set_feed_connector(FeedId(feed), host, "Pages/album.xml")
            .unwrap();
        collection
            .record_manual_feed_address(FeedId(feed), "https://files.example/random-feed")
            .unwrap();
        let file = collection.library_files(FeedId(feed)).unwrap().remove(0);
        collection
            .record_library_file_path(file.id, host, "Music/Album/Song.mp3")
            .unwrap();
        collection
            .put_manual_host_file(
                host,
                file.id,
                "https://files.example/random-song",
                file.size,
                &file.media_type,
                file.sha256.as_deref().unwrap(),
            )
            .unwrap();
        let (status, list) = call(
            &app,
            "GET",
            &format!("/api/v1/connectors/{}/files", host.0),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{list}");
        assert_eq!(
            list["groups"]["Pages"][0]["path"], "Pages/album.xml",
            "{list}"
        );
        assert_eq!(list["groups"]["Pages"][0]["on_site"], "Match");
        assert_eq!(
            list["groups"]["Music/Album"][0]["path"],
            "Music/Album/Song.mp3"
        );
        assert_eq!(list["groups"]["Music/Album"][0]["on_site"], "Match");
    }
}

#[tokio::test]
async fn a_feed_path_and_a_media_path_cannot_share_a_layout_destination() {
    let (app, host, feed) = layout_app();
    let db = rusqlite::Connection::open(app.data.path().join("collection.sqlite")).unwrap();
    db.execute(
        "UPDATE library_files SET path = 'album.xml' WHERE feed_id = ?1",
        [feed],
    )
    .unwrap();
    let (status, answer) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{answer}");
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    assert!(collection.draft(FeedId(feed)).unwrap().is_none());
    assert_eq!(
        studio_core::change_set::change_sets(&collection).unwrap(),
        []
    );
    assert!(app.feeds.path().join("Songs/Album/Song.mp3").is_file());
}

#[tokio::test]
async fn a_refused_new_layout_path_keeps_the_complete_collection() {
    let (app, host, _) = layout_app();
    let artist = layout_artist(&app, host, false).await;
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    collection
        .set_host_layout_value(ConnectorId(host), r#"{"kind":"artist_release"}"#, true)
        .unwrap();
    std::fs::create_dir_all(app.feeds.path().join("artist/new")).unwrap();
    std::fs::write(app.feeds.path().join("artist/new/new.xml"), b"occupied").unwrap();
    let snapshot = || {
        let db = rusqlite::Connection::open(app.data.path().join("collection.sqlite")).unwrap();
        let tables: Vec<String> = db
            .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        tables
            .into_iter()
            .map(|table| {
                let mut query = db.prepare(&format!("SELECT * FROM {table}")).unwrap();
                let count = query.column_count();
                let rows: Vec<Vec<rusqlite::types::Value>> = query
                    .query_map([], |row| (0..count).map(|column| row.get(column)).collect())
                    .unwrap()
                    .map(Result::unwrap)
                    .collect();
                (table, rows)
            })
            .collect::<Vec<_>>()
    };
    let before = snapshot();
    let mut body = new_feed_body(host, "new.xml", "New", None, None);
    body["publisher_id"] = artist["id"].clone();
    let (status, answer) = call(&app, "POST", "/api/v1/feeds/new", Some(body)).await;
    assert_eq!(status, StatusCode::CONFLICT, "{answer}");
    assert_eq!(snapshot(), before);
}

#[tokio::test]
async fn an_unwritten_feed_changes_path_and_completes_its_first_write() {
    let (app, host, _) = layout_app();
    let artist = layout_artist(&app, host, false).await;
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    collection
        .set_host_layout_value(ConnectorId(host), r#"{"kind":"artist_release"}"#, true)
        .unwrap();
    let mut body = new_feed_body(host, "new.xml", "New", None, None);
    body["publisher_id"] = artist["id"].clone();
    let release = make_feed(&app, body).await;
    let feed = FeedId(release["id"].as_i64().unwrap());
    assert_eq!(release["path"], "artist/new/new.xml");
    let (status, answer) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{host}"),
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    assert_eq!(
        collection.draft_feed_move(feed).unwrap().unwrap().path,
        "new.xml"
    );
    assert_eq!(collection.draft_operations(feed).unwrap().len(), 0);
    let (status, answer) = write_now(&app, feed.0).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert!(app.feeds.path().join("new.xml").is_file());
    assert!(!app.feeds.path().join("artist/new/new.xml").exists());
}

#[tokio::test]
async fn a_selected_layout_retry_checks_the_public_file_lock() {
    let (app, host, feed) = layout_app();
    let old = app.feeds.path().join("Songs/Album/album.xml");
    let bytes = std::fs::read(&old).unwrap();
    std::fs::remove_file(&old).unwrap();
    let path = format!("/api/v1/connectors/{host}");
    let (status, answer) = call(
        &app,
        "PUT",
        &path,
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    std::fs::write(old, bytes).unwrap();
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    collection
        .set_setting(&format!("host_public_{host}"), &json!(true))
        .unwrap();
    let (status, answer) = call(
        &app,
        "PUT",
        &path,
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{answer}");
    assert_eq!(answer["error"]["code"], "layout_public");
    assert!(collection.draft_feed_move(FeedId(feed)).unwrap().is_none());
}

#[tokio::test]
async fn a_manual_layout_move_uses_the_new_feed_path_through_completion() {
    let (app, _, _) = layout_app();
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut workspace = Workspace::open(app.data.path()).unwrap();
    let host = workspace.collection.add_connector("manual", "Manual", &json!({"keeps_names":true,"keeps_address_on_replace":false,"root":app.feeds.path().join("upload")}).to_string(), None).unwrap();
    let feed = workspace
        .collection
        .add_feed(None, Some((host, "Songs/Album/album.xml")))
        .unwrap();
    let model =
        studio_core::feed::Feed::read(&studio_core::xml::Document::parse(FEED).unwrap()).unwrap();
    workspace
        .collection
        .record_state(feed, &model, &manual_upload::version(FEED.as_bytes()))
        .unwrap();
    workspace
        .collection
        .record_written_xml(feed, FEED.as_bytes())
        .unwrap();
    workspace
        .collection
        .save_draft(
            feed,
            &studio_core::collection::DraftRow {
                base_version: None,
                base_xml: Vec::new(),
                draft_xml: FEED.as_bytes().to_vec(),
            },
        )
        .unwrap();
    let (status, answer) = call(
        &app,
        "PUT",
        &format!("/api/v1/connectors/{}", host.0),
        Some(json!({"folder_layout":{"kind":"flat"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let hosts = workspace.hosts().unwrap();
    let library = workspace.library().unwrap();
    let web = studio_core::web::Web::with_policy(&studio_core::net::NetPolicy::Open);
    let diff = studio_core::pipeline::diff(&workspace.collection, &hosts, &library, feed).unwrap();
    manual_upload::start(
        &workspace.collection,
        &hosts,
        &library,
        &web,
        feed,
        diff.id.as_str(),
    )
    .unwrap();
    let package =
        manual_upload::package(&workspace.collection, &hosts, &library, &web, feed, false).unwrap();
    assert_eq!(package.len(), 1);
    assert_eq!(package[0].path, "album.xml");
    let saved = manual_upload::save_file(
        &workspace.collection,
        &hosts,
        &library,
        &web,
        feed,
        None,
        Some(diff.id.as_str()),
    )
    .unwrap();
    assert_eq!(saved, app.feeds.path().join("upload/album.xml"));
    let bytes = std::fs::read(saved).unwrap();
    server.set("/album.xml", 200, bytes);
    let mut package = package;
    package[0].address = Some(server.url("/album.xml"));
    assert!(manual_upload::check_package(&web, &package)[0].matches);
    manual_upload::write_feed(
        &mut workspace.collection,
        hosts,
        &library,
        &web,
        &studio_core::move_link::ScriptedReader::empty(),
        feed,
        &server.url("/album.xml"),
        diff.id.as_str(),
    )
    .unwrap();
    assert_eq!(
        workspace.collection.feed(feed).unwrap().path.as_deref(),
        Some("album.xml")
    );
    assert!(
        workspace
            .collection
            .draft_feed_move(feed)
            .unwrap()
            .is_none()
    );
    assert!(
        !app.feeds
            .path()
            .join("upload/Songs/Album/album.xml")
            .exists()
    );
}

#[tokio::test]
async fn a_manual_feed_check_records_failure_after_a_matching_upload() {
    let (app, _, _) = layout_app();
    let server = studio_core::testing::TestServer::start(vec![]);
    let mut workspace = Workspace::open(app.data.path()).unwrap();
    let host = workspace
        .collection
        .add_connector(
            "manual",
            "Manual",
            r#"{"keeps_names":false,"keeps_address_on_replace":false}"#,
            None,
        )
        .unwrap();
    let hosts = workspace.hosts().unwrap();
    let feed = studio_core::pipeline::new_feed_with(
        &workspace.collection,
        hosts.get(host).unwrap(),
        host,
        "manual.xml",
        "Manual",
        "Artist",
        "music",
        &studio_core::pipeline::FirstValues::default(),
    )
    .unwrap();
    let library = workspace.library().unwrap();
    let web = studio_core::web::Web::with_policy(&studio_core::net::NetPolicy::Open);
    for fail in [false, true] {
        let hosts = workspace.hosts().unwrap();
        if fail {
            let xml = workspace.collection.written_xml(feed).unwrap().unwrap();
            workspace
                .collection
                .save_draft(
                    feed,
                    &studio_core::collection::DraftRow {
                        base_version: workspace.collection.feed(feed).unwrap().last_version,
                        base_xml: xml.clone(),
                        draft_xml: xml,
                    },
                )
                .unwrap();
        }
        let diff =
            studio_core::pipeline::diff(&workspace.collection, &hosts, &library, feed).unwrap();
        manual_upload::start(
            &workspace.collection,
            &hosts,
            &library,
            &web,
            feed,
            diff.id.as_str(),
        )
        .unwrap();
        let bytes = manual_upload::feed_download(
            &workspace.collection,
            &hosts,
            &library,
            &web,
            feed,
            diff.id.as_str(),
        )
        .unwrap()
        .0;
        server.set(
            "/manual.xml",
            200,
            if fail { b"different".to_vec() } else { bytes },
        );
        let result = manual_upload::write_feed(
            &mut workspace.collection,
            hosts,
            &library,
            &web,
            &studio_core::move_link::ScriptedReader::empty(),
            feed,
            &server.url("/manual.xml"),
            diff.id.as_str(),
        );
        if fail {
            assert!(matches!(
                result,
                Err(manual_upload::UploadError::DifferentFile)
            ));
        } else {
            result.unwrap();
        }
        let files =
            host_layout::files(&workspace.collection, &workspace.hosts().unwrap(), host).unwrap();
        assert_eq!(
            files["manual"][0].on_site,
            if fail {
                host_layout::OnSite::Different
            } else {
                host_layout::OnSite::Match
            }
        );
    }
}

#[tokio::test]
async fn host_file_list_gives_feed_ids_and_actions() {
    let (app, host, feed) = layout_app();
    let (status, list) = call(
        &app,
        "GET",
        &format!("/api/v1/connectors/{host}/files"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(
        list["actions"],
        json!({ "folders": true, "rename_and_move": true, "add": true, "delete": true, "replace": true })
    );
    let song = list["groups"]["Songs/Album"]
        .as_array()
        .unwrap()
        .iter()
        .find(|file| file["path"] == "Songs/Album/Song.mp3")
        .unwrap();
    assert_eq!(song["used_feeds"][0]["id"], feed);
    assert!(song["used_feeds"][0]["title"].is_string());
    assert!(song["used_by"][0].is_string());
}

#[tokio::test]
async fn host_file_kinds_refuse_unavailable_actions() {
    let (app, _, _) = layout_app();
    let servers = nsite_servers();
    let (status, blossom) = call(
        &app,
        "POST",
        "/api/v1/connectors",
        Some(json!({
            "kind": "blossom", "name": "Blossom", "public_key": nostr_public_hex(),
            "servers": [servers.blossom.url()], "signing": "signer",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{blossom}");
    let id = blossom["id"].as_i64().unwrap();
    let (status, list) = call(&app, "GET", &format!("/api/v1/connectors/{id}/files"), None).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(
        list["actions"],
        json!({ "folders": false, "rename_and_move": false, "add": true, "delete": true, "replace": false })
    );
    let (status, error) = call(
        &app,
        "POST",
        &format!("/api/v1/connectors/{id}/files/move"),
        Some(json!({ "from": "one", "to": "two" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{error}");
    assert_eq!(error["error"]["code"], "file_action_unsupported");
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let manual = collection
        .add_connector(
            "manual",
            "Manual",
            r#"{"keeps_address_on_replace":false,"keeps_names":true}"#,
            None,
        )
        .unwrap();
    let (status, list) = call(
        &app,
        "GET",
        &format!("/api/v1/connectors/{}/files", manual.0),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(
        list["actions"],
        json!({ "folders": false, "rename_and_move": false, "add": false, "delete": false, "replace": false })
    );
    for action in ["files/move", "folders/move", "files/delete"] {
        let (status, error) = call(
            &app,
            "POST",
            &format!("/api/v1/connectors/{}/{action}", manual.0),
            Some(json!({ "from": "one", "to": "two", "paths": ["one"] })),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{error}");
        assert_eq!(error["error"]["code"], "file_action_unsupported");
    }
}

#[tokio::test]
async fn host_file_move_refuses_an_existing_destination() {
    let (app, host, _) = layout_app();
    let (status, error) = call(
        &app,
        "POST",
        &format!("/api/v1/connectors/{host}/files/move"),
        Some(json!({ "from": "notes.txt", "to": "Songs/Album/Song.mp3" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["error"]["code"], "file_exists");
    assert_eq!(
        std::fs::read(app.feeds.path().join("notes.txt")).unwrap(),
        b"keep"
    );
}

#[tokio::test]
async fn host_file_download_gives_the_bytes_and_file_name() {
    let (app, host, _) = layout_app();
    let (status, answer) = call(
        &app,
        "POST",
        &format!("/api/v1/connectors/{host}/files/download"),
        Some(json!({ "path": "Songs/Album/Song.mp3" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let ticket = answer["ticket"].as_str().unwrap();
    assert_eq!(answer.as_object().unwrap().len(), 1);
    assert!(!ticket.contains("Songs"));
    let response = app
        .router
        .clone()
        .oneshot(request(
            "GET",
            &format!("/media/download?ticket={ticket}"),
            None,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response.headers()[header::CONTENT_DISPOSITION]
            .to_str()
            .unwrap()
            .contains("filename=\"Song.mp3\"")
    );
    assert_eq!(
        response.into_body().collect().await.unwrap().to_bytes(),
        b"music".as_slice()
    );
}

#[tokio::test]
async fn host_file_part_upload_adds_bytes_and_refuses_an_existing_path() {
    let (app, host, _) = layout_app();
    let route = format!("/api/v1/connectors/{host}/uploads");
    let (status, upload) = call(
        &app,
        "POST",
        &route,
        Some(json!({ "path": "added/data.bin", "size": 5 })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{upload}");
    let id = upload["upload"].as_str().unwrap();
    let put = Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/uploads/{id}/parts/0"))
        .header(header::HOST, HOST)
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
        .body(Body::from("hello"))
        .unwrap();
    assert_eq!(send(&app, put).await.0, StatusCode::OK);
    let (status, result) = call(&app, "POST", &format!("/api/v1/uploads/{id}/finish"), None).await;
    assert_eq!(status, StatusCode::CREATED, "{result}");
    assert_eq!(
        std::fs::read(app.feeds.path().join("added/data.bin")).unwrap(),
        b"hello"
    );
    let (status, error) = call(
        &app,
        "POST",
        &route,
        Some(json!({ "path": "added/data.bin", "size": 4 })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["error"]["code"], "file_exists");
}

#[tokio::test]
async fn host_file_move_makes_a_draft_and_delete_names_the_feed() {
    let (app, host, feed) = layout_app();
    let (status, error) = call(
        &app,
        "POST",
        &format!("/api/v1/connectors/{host}/files/delete"),
        Some(json!({ "paths": ["notes.txt", "Songs/Album/Song.mp3"] })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["error"]["details"]["feeds"][0]["id"], feed);
    assert!(app.feeds.path().join("notes.txt").exists());
    let (status, result) = call(
        &app,
        "POST",
        &format!("/api/v1/connectors/{host}/files/move"),
        Some(json!({ "from": "Songs/Album/Song.mp3", "to": "Songs/Album/New.mp3" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["change_set"]["feeds"][0]["feed_id"], feed);
    assert!(app.feeds.path().join("Songs/Album/Song.mp3").exists());
    assert!(!app.feeds.path().join("Songs/Album/New.mp3").exists());
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let (model, _) = studio_core::pipeline::draft_model(&collection, FeedId(feed)).unwrap();
    assert!(
        studio_core::pipeline::feed_addresses(&model)
            .contains(&"pending:Songs/Album/New.mp3".into())
    );
}

#[tokio::test]
async fn host_file_download_does_not_hold_the_workspace_lock() {
    use std::sync::Arc;
    use std::time::Duration;
    let (app, _, _) = layout_app();
    let server = studio_core::testing::TestServer::start(vec![]);
    let hash = manual_upload::sha256(b"music");
    server.set_delayed(
        &format!("/{hash}"),
        200,
        b"music".to_vec(),
        Duration::from_secs(2),
    );
    let mut collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let host = collection
        .add_connector(
            "blossom",
            "Media",
            &json!({
                "public_key": nostr_public_hex(), "servers": [server.url("")], "signing": "signer",
            })
            .to_string(),
            None,
        )
        .unwrap();
    collection
        .replace_kept_blobs(
            host,
            &[studio_core::connector::KeptBlob {
                path: "song.mp3".to_owned(),
                sha256: hash.clone(),
                size: 5,
            }],
        )
        .unwrap();
    let (status, answer) = call(
        &app,
        "POST",
        &format!("/api/v1/connectors/{}/files/download", host.0),
        Some(json!({ "path": "song.mp3" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let ticket = answer["ticket"].as_str().unwrap().to_owned();
    let app = Arc::new(app);
    let pending_app = Arc::clone(&app);
    let pending = tokio::spawn(async move {
        send(
            &pending_app,
            request("GET", &format!("/media/download?ticket={ticket}"), None),
        )
        .await
    });
    tokio::time::timeout(Duration::from_secs(5), async {
        while server.requests(&format!("/{hash}")) == 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    let response = tokio::time::timeout(
        Duration::from_secs(1),
        call(&app, "GET", "/api/v1/connectors", None),
    )
    .await;
    assert_eq!(response.unwrap().0, StatusCode::OK);
    assert_eq!(pending.await.unwrap().0, StatusCode::OK);
}

#[tokio::test]
async fn host_file_unused_actions_add_move_and_delete() {
    let (app, host, _) = layout_app();
    let put = request(
        "PUT",
        &format!("/api/v1/connectors/{host}/files?path=added%2Fnested%2Fdata.bin"),
        None,
    )
    .map(|_| Body::from("data"));
    let (status, result, _) = send(&app, put).await;
    assert_eq!(status, StatusCode::OK, "{result}");
    let (status, result) = call(
        &app,
        "POST",
        &format!("/api/v1/connectors/{host}/files/move"),
        Some(json!({ "from": "notes.txt", "to": "renamed.txt" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["change_set"], Value::Null);
    assert!(!app.feeds.path().join("notes.txt").exists());
    assert_eq!(
        std::fs::read(app.feeds.path().join("renamed.txt")).unwrap(),
        b"keep"
    );
    let (status, result) = call(
        &app,
        "POST",
        &format!("/api/v1/connectors/{host}/folders/move"),
        Some(json!({ "from": "added", "to": "moved" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(
        std::fs::read(app.feeds.path().join("moved/nested/data.bin")).unwrap(),
        b"data"
    );
    assert!(!app.feeds.path().join("added").exists());
    let (status, result) = call(
        &app,
        "POST",
        &format!("/api/v1/connectors/{host}/files/delete"),
        Some(json!({ "paths": ["renamed.txt", "moved/nested/data.bin"] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert!(!app.feeds.path().join("renamed.txt").exists());
    assert!(!app.feeds.path().join("moved").exists());
}

#[tokio::test]
async fn host_file_blossom_actions_keep_records_between_requests() {
    let (app, _, _) = layout_app();
    let servers = nsite_servers();
    make_vault(&app).await;
    let (status, host) = call(
        &app,
        "POST",
        "/api/v1/connectors",
        Some(json!({
            "kind": "blossom", "name": "Media", "servers": [servers.blossom.url()],
            "signing": "vault", "secret_key": NOSTR_SECRET_HEX,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{host}");
    let id = host["id"].as_i64().unwrap();
    for name in ["one.bin", "two.bin"] {
        let put = request(
            "PUT",
            &format!("/api/v1/connectors/{id}/files?path={name}"),
            None,
        )
        .map(|_| Body::from(name));
        let (status, result, _) = send(&app, put).await;
        assert_eq!(status, StatusCode::OK, "{result}");
    }
    let (status, files) = call(&app, "GET", &format!("/api/v1/connectors/{id}/files"), None).await;
    assert_eq!(status, StatusCode::OK, "{files}");
    assert_eq!(files["groups"][""].as_array().unwrap().len(), 2);
    let (status, answer) = call(
        &app,
        "POST",
        &format!("/api/v1/connectors/{id}/files/download"),
        Some(json!({ "path": "one.bin" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let ticket = answer["ticket"].as_str().unwrap();
    let (status, _, bytes) = send(
        &app,
        request("GET", &format!("/media/download?ticket={ticket}"), None),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(bytes, "one.bin");
    let (status, result) = call(
        &app,
        "POST",
        &format!("/api/v1/connectors/{id}/files/delete"),
        Some(json!({ "paths": ["one.bin"] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    let (_, files) = call(&app, "GET", &format!("/api/v1/connectors/{id}/files"), None).await;
    assert_eq!(files["groups"][""].as_array().unwrap().len(), 1);
    assert_eq!(files["groups"][""][0]["path"], "two.bin");
}

#[tokio::test]
async fn host_file_feed_move_refusal_keeps_the_whole_folder() {
    let (app, host, feed) = layout_app();
    std::fs::write(app.feeds.path().join("Songs/Album/notes.txt"), b"notes").unwrap();
    for (route, from, to) in [
        ("files", "Songs/Album/album.xml", "Songs/Album/renamed.xml"),
        ("folders", "Songs/Album", "Renamed"),
    ] {
        let (status, error) = call(
            &app,
            "POST",
            &format!("/api/v1/connectors/{host}/{route}/move"),
            Some(json!({ "from": from, "to": to })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{error}");
        assert_eq!(error["error"]["code"], "feed_file_move_refused");
        assert_eq!(
            error["error"]["details"]["feeds"],
            json!([{ "id": feed, "title": "Album" }])
        );
        assert_eq!(
            error["error"]["message"],
            "This folder holds the feed file of Album. Use Move This Release… on the release page to move it."
        );
    }
    let (status, error) = call(
        &app,
        "POST",
        &format!("/api/v1/connectors/{host}/files/delete"),
        Some(json!({ "paths": ["Songs/Album/notes.txt", "Songs/Album/album.xml"] })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["error"]["code"], "file_in_use");
    assert_eq!(error["error"]["details"]["feeds"][0]["id"], feed);
    assert!(app.feeds.path().join("Songs/Album/album.xml").exists());
    assert_eq!(
        std::fs::read(app.feeds.path().join("Songs/Album/notes.txt")).unwrap(),
        b"notes"
    );
    assert!(!app.feeds.path().join("Renamed").exists());
    assert!(!app.feeds.path().join("Songs/Album/renamed.xml").exists());
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    assert!(collection.draft(FeedId(feed)).unwrap().is_none());
    assert_eq!(collection.draft_operations(FeedId(feed)).unwrap(), []);
}

#[tokio::test]
async fn host_file_manual_list_gives_feed_ids_for_a_verified_address() {
    for keeps_names in [false, true] {
        let (app, _, feed) = layout_app();
        let mut workspace = Workspace::open(app.data.path()).unwrap();
        let host = workspace
            .collection
            .add_connector(
                "manual",
                "Manual",
                &json!({ "keeps_names": keeps_names, "keeps_address_on_replace": false })
                    .to_string(),
                None,
            )
            .unwrap();
        let file = workspace
            .collection
            .library_files(FeedId(feed))
            .unwrap()
            .remove(0);
        workspace
            .collection
            .record_library_file_path(file.id, host, "Music/Song.mp3")
            .unwrap();
        let address = "https://files.example/random-song";
        workspace
            .collection
            .put_manual_host_file(
                host,
                file.id,
                address,
                file.size,
                &file.media_type,
                file.sha256.as_deref().unwrap(),
            )
            .unwrap();
        let xml = FEED.replace("<item><guid>t-1</guid></item>", &format!(
            "<item><guid>t-1</guid><enclosure url=\"{address}\" type=\"audio/mpeg\" length=\"5\"/></item>"
        ));
        workspace
            .library()
            .unwrap()
            .write_feed_xml("album", "album.xml", xml.as_bytes())
            .unwrap();
        let model =
            studio_core::feed::Feed::read(&studio_core::xml::Document::parse(&xml).unwrap())
                .unwrap();
        workspace
            .collection
            .record_state(
                FeedId(feed),
                &model,
                &manual_upload::version(xml.as_bytes()),
            )
            .unwrap();
        drop(workspace);
        let (status, list) = call(
            &app,
            "GET",
            &format!("/api/v1/connectors/{}/files", host.0),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{list}");
        assert_eq!(list["groups"]["Music"][0]["used_by"], json!(["Album"]));
        assert_eq!(
            list["groups"]["Music"][0]["used_feeds"],
            json!([{ "id": feed, "title": "Album" }])
        );
    }
}

#[tokio::test]
async fn host_file_download_refuses_manual_and_non_plain_paths() {
    let (app, host, _) = layout_app();
    for path in [
        "../notes.txt",
        "/notes.txt",
        "Songs//Album/Song.mp3",
        "Songs/./Album/Song.mp3",
        "",
    ] {
        let (status, _) = call(
            &app,
            "POST",
            &format!("/api/v1/connectors/{host}/files/download"),
            Some(json!({ "path": path })),
        )
        .await;
        assert!(!status.is_success(), "{path}");
    }
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let manual = collection
        .add_connector(
            "manual",
            "By hand",
            &json!({ "keeps_names": false }).to_string(),
            None,
        )
        .unwrap();
    let (status, _) = call(
        &app,
        "POST",
        &format!("/api/v1/connectors/{}/files/download", manual.0),
        Some(json!({ "path": "notes.txt" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

async fn replacement_upload(app: &App, host: i64, path: &str, bytes: Vec<u8>) -> String {
    let (status, upload) = call(
        app,
        "POST",
        &format!("/api/v1/connectors/{host}/uploads"),
        Some(json!({"path": path, "size": bytes.len(), "replace": true})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{upload}");
    let id = upload["upload"].as_str().unwrap();
    let put = Request::builder()
        .method("PUT")
        .uri(format!("/api/v1/uploads/{id}/parts/0"))
        .header(header::HOST, HOST)
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
        .body(Body::from(bytes))
        .unwrap();
    assert_eq!(send(app, put).await.0, StatusCode::OK);
    format!("/api/v1/uploads/{id}")
}

async fn replacement_confirmation(app: &App, url: &str) -> Value {
    let (status, plan) = call(app, "GET", &format!("{url}/replacement"), None).await;
    assert_eq!(status, StatusCode::OK, "{plan}");
    let ids: Vec<_> = plan["feeds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|feed| &feed["id"])
        .collect();
    json!({"stamp": plan["stamp"], "feeds": ids })
}

#[tokio::test]
async fn replacement_keeps_the_upload_until_the_database_change_completes() {
    use studio_core::collection::Collection;

    let (app, host, feed) = layout_app();
    let database = app.data.path().join("collection.sqlite");
    let collection = Collection::open(&database).unwrap();
    collection
        .set_host_layout_value(
            ConnectorId(host),
            r#"{"kind":"found","media":"Songs/Album","feed_inside":true}"#,
            true,
        )
        .unwrap();
    let db = rusqlite::Connection::open(&database).unwrap();
    db.execute_batch(
        "DELETE FROM library_file_paths;
        CREATE TRIGGER stop_replacement BEFORE INSERT ON host_files
        BEGIN SELECT RAISE(ABORT, 'test replacement failure'); END;",
    )
    .unwrap();
    let song = "Songs/Album/Song.mp3";
    let library_song = app.data.path().join("library/album/Song.mp3");
    let bytes = std::fs::read(media_path("tagged.mp3")).unwrap();
    let url = replacement_upload(&app, host, song, bytes.clone()).await;
    let confirmation = replacement_confirmation(&app, &url).await;
    let finish = format!("{url}/finish");
    let (status, error) = call(&app, "POST", &finish, Some(confirmation)).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{error}");
    assert_eq!(error["error"]["code"], "replacement_incomplete");
    assert_eq!(std::fs::read(app.feeds.path().join(song)).unwrap(), bytes);
    assert_eq!(std::fs::read(&library_song).unwrap(), b"music");
    assert_eq!(call(&app, "GET", &url, None).await.0, StatusCode::OK);
    let id = url.rsplit('/').next().unwrap();
    let staged = crate::uploads::part_path(&app.data.path().join("incoming"), id);
    assert_eq!(std::fs::read(&staged).unwrap(), bytes);

    db.execute_batch("DROP TRIGGER stop_replacement").unwrap();
    let confirmation = replacement_confirmation(&app, &url).await;
    assert_eq!(
        call(&app, "POST", &finish, Some(confirmation)).await.0,
        StatusCode::CREATED
    );
    assert!(!staged.exists());
    assert_eq!(call(&app, "GET", &url, None).await.0, StatusCode::NOT_FOUND);
    assert_eq!(std::fs::read(&library_song).unwrap(), bytes);
    let (draft, _) = studio_core::pipeline::draft_model(&collection, FeedId(feed)).unwrap();
    let enclosure = draft.items[0].value.enclosure.as_ref().unwrap();
    assert_eq!(
        enclosure.length.as_deref(),
        Some(bytes.len().to_string().as_str())
    );
}

async fn replacement_s3() -> (App, studio_core::testing::fake_s3::FakeS3, ConnectorId) {
    let app = app();
    let server = studio_core::testing::fake_s3::FakeS3::start("bk");
    make_vault(&app).await;
    let (status, host) = call(&app, "POST", "/api/v1/connectors", Some(s3_body(&server))).await;
    assert_eq!(status, StatusCode::CREATED, "{host}");
    (app, server, ConnectorId(host["id"].as_i64().unwrap()))
}

fn record_replacement_feed(
    collection: &mut studio_core::collection::Collection,
    id: FeedId,
    xml: &str,
) {
    let model =
        studio_core::feed::Feed::read(&studio_core::xml::Document::parse(xml).unwrap()).unwrap();
    let version = manual_upload::version(xml.as_bytes());
    collection.record_state(id, &model, &version).unwrap();
    collection
        .add_snapshot(id, &version, xml.as_bytes())
        .unwrap();
}

#[tokio::test]
async fn replacement_reads_current_feeds_after_the_host_write() {
    use studio_core::collection::{Collection, DraftRow};
    let (app, server, host) = replacement_s3().await;
    let app = Arc::new(app);
    let mut collection = Collection::open(&app.data.path().join("collection.sqlite")).unwrap();
    let address = format!("{}/bk/feeds/song.mp3", server.url());
    let xml = FEED.replace("<item><guid>t-1</guid></item>", &format!(
        "<item><guid>t-1</guid><enclosure url=\"{address}\" type=\"audio/mpeg\" length=\"5\"/></item>"
    ));
    let discarded = collection
        .add_feed(None, Some((host, "discarded.xml")))
        .unwrap();
    let written = collection
        .add_feed(None, Some((host, "written.xml")))
        .unwrap();
    for (id, path) in [(discarded, "discarded.xml"), (written, "written.xml")] {
        server.put_object(&format!("feeds/{path}"), xml.as_bytes());
        record_replacement_feed(&mut collection, id, &xml);
        collection
            .save_draft(
                id,
                &DraftRow {
                    base_version: Some(manual_upload::version(xml.as_bytes())),
                    base_xml: xml.as_bytes().to_vec(),
                    draft_xml: xml
                        .replace("<title>Album</title>", "<title>Earlier edit</title>")
                        .into_bytes(),
                },
            )
            .unwrap();
    }
    server.put_object("feeds/song.mp3", b"music");
    let bytes = std::fs::read(media_path("tagged.mp3")).unwrap();
    let url = replacement_upload(&app, host.0, "song.mp3", bytes.clone()).await;
    let confirmation = replacement_confirmation(&app, &url).await;
    let (wait, resume) = server.pause_after_put("feeds/song.mp3");
    let request_app = Arc::clone(&app);
    let finish = tokio::spawn(async move {
        call(
            &request_app,
            "POST",
            &format!("{url}/finish"),
            Some(confirmation),
        )
        .await
    });
    tokio::task::spawn_blocking(move || wait.recv_timeout(Duration::from_secs(5)))
        .await
        .unwrap()
        .unwrap();
    let discarded_path = format!("/api/v1/feeds/{}/draft", discarded.0);
    let (status, error) = tokio::time::timeout(
        Duration::from_secs(3),
        call(&app, "DELETE", &discarded_path, None),
    )
    .await
    .unwrap();
    assert!(status.is_success(), "{error}");
    let written_xml = xml.replace("<title>Album</title>", "<title>Written title</title>");
    server.put_object("feeds/written.xml", written_xml.as_bytes());
    record_replacement_feed(&mut collection, written, &written_xml);
    collection.delete_draft(written).unwrap();
    let added = collection
        .add_feed(None, Some((host, "added.xml")))
        .unwrap();
    server.put_object("feeds/added.xml", xml.as_bytes());
    record_replacement_feed(&mut collection, added, &xml);
    let read_only = collection.add_feed(None, None).unwrap();
    record_replacement_feed(&mut collection, read_only, &xml);
    resume.send(()).unwrap();

    let (status, result) = finish.await.unwrap();
    assert_eq!(status, StatusCode::CREATED, "{result}");
    let ids: std::collections::HashSet<_> = result["feeds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|feed| feed["id"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, [discarded.0, written.0, added.0].into());
    for (id, title) in [
        (discarded, "Album"),
        (written, "Written title"),
        (added, "Album"),
    ] {
        let (draft, _) = studio_core::pipeline::draft_model(&collection, id).unwrap();
        assert_eq!(draft.title.as_deref(), Some(title));
        let file = draft.items[0].value.enclosure.as_ref().unwrap();
        assert_eq!(
            file.length.as_deref(),
            Some(bytes.len().to_string().as_str())
        );
    }
    assert!(collection.draft(read_only).unwrap().is_none());
}

#[tokio::test]
async fn replacement_updates_a_draft_with_a_planned_destination() {
    use studio_core::collection::{Collection, DraftRow};

    let (app, server, host) = replacement_s3().await;
    let mut collection = Collection::open(&app.data.path().join("collection.sqlite")).unwrap();
    let feed = collection.add_feed(None, None).unwrap();
    let address = format!("{}/bk/feeds/song.mp3", server.url());
    let xml = FEED.replace("<item><guid>t-1</guid></item>", &format!(
        "<item><guid>t-1</guid><enclosure url=\"{address}\" type=\"audio/mpeg\" length=\"5\"/></item>"
    ));
    collection
        .save_draft(
            feed,
            &DraftRow {
                base_version: None,
                base_xml: Vec::new(),
                draft_xml: xml.into_bytes(),
            },
        )
        .unwrap();
    collection
        .set_draft_feed_move(feed, host, "album.xml", None)
        .unwrap();
    server.put_object("feeds/song.mp3", b"music");

    let bytes = std::fs::read(media_path("tagged.mp3")).unwrap();
    let url = replacement_upload(&app, host.0, "song.mp3", bytes.clone()).await;
    let (status, plan) = call(&app, "GET", &format!("{url}/replacement"), None).await;
    assert_eq!(status, StatusCode::OK, "{plan}");
    assert_eq!(plan["feeds"][0]["id"], feed.0);
    assert_eq!(plan["feeds"][0]["writable"], true);
    let (status, result) = call(
        &app,
        "POST",
        &format!("{url}/finish"),
        Some(json!({"stamp": plan["stamp"], "feeds": [feed.0]})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{result}");
    assert_eq!(result["feeds"][0]["id"], feed.0);
    let (model, _) = studio_core::pipeline::draft_model(&collection, feed).unwrap();
    let length = model.items[0]
        .value
        .enclosure
        .as_ref()
        .unwrap()
        .length
        .as_deref();
    assert_eq!(length, Some(bytes.len().to_string().as_str()));
}

#[tokio::test]
async fn replacement_retry_reports_a_dirty_draft_with_unchanged_bytes() {
    let (app, host, feed) = layout_app();
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let feed = FeedId(feed);
    let bytes = std::fs::read(media_path("tagged.mp3")).unwrap();
    let mut first_draft = None;
    for _ in 0..2 {
        let url = replacement_upload(&app, host, "Songs/Album/Song.mp3", bytes.clone()).await;
        let confirmation = replacement_confirmation(&app, &url).await;
        let (status, result) =
            call(&app, "POST", &format!("{url}/finish"), Some(confirmation)).await;
        assert_eq!(status, StatusCode::CREATED, "{result}");
        assert_eq!(result["feeds"][0]["id"], feed.0);
        let draft = collection.draft(feed).unwrap().unwrap();
        assert_ne!(draft.base_xml, draft.draft_xml);
        if let Some(first) = &first_draft {
            assert_eq!(first, &draft);
        }
        first_draft = Some(draft);
    }
}

#[tokio::test]
async fn replacement_refuses_a_pending_library_copy_to_a_different_host() {
    use studio_core::collection::{Collection, DraftOperationKind};
    let (app, host, feed) = layout_app();
    let mut collection = Collection::open(&app.data.path().join("collection.sqlite")).unwrap();
    let other = collection
        .add_connector(
            "local",
            "Other",
            &json!({"root": app.feeds.path()}).to_string(),
            None,
        )
        .unwrap();
    let copy_feed = collection
        .add_feed(None, Some((other, "different.xml")))
        .unwrap();
    let file = collection.library_files(FeedId(feed)).unwrap()[0].id;
    collection
        .add_draft_operation(
            copy_feed,
            DraftOperationKind::Copy,
            Some(file),
            other,
            "copy/song.mp3",
        )
        .unwrap();
    let song = "Songs/Album/Song.mp3";
    let url = replacement_upload(
        &app,
        host,
        song,
        std::fs::read(media_path("tagged.mp3")).unwrap(),
    )
    .await;
    let (status, error) = call(&app, "GET", &format!("{url}/replacement"), None).await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["error"]["code"], "conflict");
    assert_eq!(error["error"]["details"]["feeds"][0]["id"], copy_feed.0);
    assert_eq!(
        std::fs::read(app.feeds.path().join(song)).unwrap(),
        b"music"
    );
}

#[tokio::test]
async fn replacement_start_requires_the_exact_path_and_a_file_at_most_one_gibibyte() {
    let (app, host, _) = layout_app();
    let start = format!("/api/v1/connectors/{host}/uploads");
    let (status, error) = call(&app, "POST", &start, Some(json!({
        "path": "notes.txt", "size": studio_core::connector::READ_LIMIT_BYTES + 1, "replace": true
    }))).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{error}");
    assert_eq!(error["error"]["code"], "too_large");
    let (status, error) = call(
        &app,
        "POST",
        &start,
        Some(json!({
            "path": "Notes.txt", "size": 4, "replace": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["error"]["code"], "file_exists");
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("notes.txt")
    );
    assert_eq!(
        std::fs::read(app.feeds.path().join("notes.txt")).unwrap(),
        b"keep"
    );
}

#[tokio::test]
async fn replacement_checks_known_media_types_and_enclosure_types() {
    let (app, host, _) = layout_app();
    let song = "Songs/Album/Song.mp3";
    let mp3 = std::fs::read(media_path("tagged.mp3")).unwrap();
    let song_path = app.feeds.path().join(song);
    std::fs::write(&song_path, &mp3).unwrap();
    let flac = std::fs::read(media_path("tagged.flac")).unwrap();
    let url = replacement_upload(&app, host, song, flac).await;
    let (status, error) = call(&app, "GET", &format!("{url}/replacement"), None).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{error}");
    assert_eq!(
        error["error"]["message"],
        "Select a file with the same media type as the file on the host."
    );
    assert_eq!(std::fs::read(&song_path).unwrap(), mp3);

    std::fs::write(&song_path, b"music").unwrap();
    let png = b"\x89PNG\r\n\x1a\n".to_vec();
    let url = replacement_upload(&app, host, song, png).await;
    let (status, error) = call(&app, "GET", &format!("{url}/replacement"), None).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{error}");
    assert_eq!(
        error["error"]["message"],
        "Select an audio or video file for this enclosure."
    );
    let wav = std::fs::read(media_path("tagged.wav")).unwrap();
    let url = replacement_upload(&app, host, song, wav).await;
    assert_eq!(
        call(&app, "GET", &format!("{url}/replacement"), None)
            .await
            .0,
        StatusCode::OK
    );
    assert_eq!(std::fs::read(&song_path).unwrap(), b"music");
}

#[tokio::test]
async fn replacement_reports_an_incomplete_write_when_verification_fails() {
    let (app, server, host) = replacement_s3().await;
    server.put_object("feeds/notes.txt", b"old notes");
    let url = replacement_upload(&app, host.0, "notes.txt", b"new notes".to_vec()).await;
    let confirmation = replacement_confirmation(&app, &url).await;
    server.refuse_reads_after_put();
    let (status, error) = call(&app, "POST", &format!("{url}/finish"), Some(confirmation)).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{error}");
    assert_eq!(error["error"]["code"], "replacement_incomplete");
    assert_eq!(
        error["error"]["message"],
        concat!(
            "The file host can have the new file. ",
            "Replace the file again with the same file to complete the change."
        )
    );
    assert_eq!(
        server.object("feeds/notes.txt").as_deref(),
        Some(b"new notes".as_slice())
    );
}

#[tokio::test]
async fn replacement_clears_the_file_check_and_updates_the_folder_package() {
    let (app, host, feed) = layout_app();
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let key = format!("host_checks_{host}");
    collection
        .set_setting(
            &key,
            &json!({
                "notes.txt": true, "pending:notes.txt": true, "Songs/Album/Song.mp3": true,
            }),
        )
        .unwrap();
    let file = manual_upload::PackageFile {
        pointer_url: None,
        path: "notes.txt".to_owned(),
        address: None,
        sha256: manual_upload::sha256(b"keep"),
        source: Some(app.feeds.path().join("notes.txt")),
        bytes: None,
    };
    collection
        .set_setting(&format!("folder_upload_{feed}"), &json!([file]))
        .unwrap();
    let files_path = format!("/api/v1/connectors/{host}/files");
    let (_, files) = call(&app, "GET", &files_path, None).await;
    assert_eq!(files["groups"][""][0]["on_site"], "Match");
    let url = replacement_upload(&app, host, "notes.txt", b"new notes".to_vec()).await;
    let confirmation = replacement_confirmation(&app, &url).await;
    let (status, result) = call(&app, "POST", &format!("{url}/finish"), Some(confirmation)).await;
    assert_eq!(status, StatusCode::CREATED, "{result}");
    let (_, files) = call(&app, "GET", &files_path, None).await;
    assert_ne!(files["groups"][""][0]["on_site"], "Match");
    assert_eq!(
        collection.setting(&key).unwrap().unwrap(),
        json!({"Songs/Album/Song.mp3": true})
    );
    let package = manual_upload::saved_folder_package(&collection, FeedId(feed)).unwrap();
    assert_eq!(package[0].sha256, manual_upload::sha256(b"new notes"));
}

#[tokio::test]
async fn host_file_replacement_updates_two_drafts_and_keeps_the_old_library_file() {
    let (app, host, first) = layout_app();
    let mut collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let song = "Songs/Album/Song.mp3";
    let first_xml = app.feeds.path().join("Songs/Album/album.xml");
    let xml = std::fs::read_to_string(&first_xml).unwrap();
    let second = collection
        .add_feed(None, Some((ConnectorId(host), "second.xml")))
        .unwrap();
    let second_xml = xml.replace("<title>Album</title>", "<title>Second</title>");
    std::fs::write(app.feeds.path().join("second.xml"), &second_xml).unwrap();
    let model =
        studio_core::feed::Feed::read(&studio_core::xml::Document::parse(&second_xml).unwrap())
            .unwrap();
    collection
        .record_state(
            second,
            &model,
            &manual_upload::version(second_xml.as_bytes()),
        )
        .unwrap();
    collection
        .save_draft(
            second,
            &studio_core::collection::DraftRow {
                base_version: Some(manual_upload::version(second_xml.as_bytes())),
                base_xml: second_xml.as_bytes().to_vec(),
                draft_xml: second_xml.into_bytes(),
            },
        )
        .unwrap();

    let folder = app.data.path().join("library/album");
    let old_hash = manual_upload::sha256(b"music");
    std::fs::write(folder.join("Other.mp3"), b"music").unwrap();
    collection
        .add_library_file(
            FeedId(first),
            "Other.mp3",
            5,
            Some(&old_hash),
            "audio/mpeg",
            true,
            None,
            None,
        )
        .unwrap();

    let bytes = std::fs::read(media_path("tagged.mp3")).unwrap();
    let url = replacement_upload(&app, host, song, bytes.clone()).await;
    let (status, plan) = call(&app, "GET", &format!("{url}/replacement"), None).await;
    assert_eq!(status, StatusCode::OK, "{plan}");
    assert_eq!(plan["old"]["size"], 5);
    assert_eq!(plan["new"]["size"], bytes.len());
    assert!(plan["new"]["duration"].is_string());
    assert_eq!(plan["feeds"].as_array().unwrap().len(), 2);
    let (status, result) = call(
        &app,
        "POST",
        &format!("{url}/finish"),
        Some(json!({"stamp": plan["stamp"], "feeds": [first, second.0]})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{result}");
    assert_eq!(result["feeds"].as_array().unwrap().len(), 2);
    assert_eq!(std::fs::read(app.feeds.path().join(song)).unwrap(), bytes);
    assert_eq!(std::fs::read_to_string(first_xml).unwrap(), xml);
    for id in [FeedId(first), second] {
        let (draft, _) = studio_core::pipeline::draft_model(&collection, id).unwrap();
        let item = &draft.items[0].value;
        assert_eq!(item.guid.as_deref(), Some("t-1"));
        assert_eq!(item.title.as_deref(), Some("Song"));
        let enclosure = item.enclosure.as_ref().unwrap();
        assert_eq!(
            enclosure.url.as_deref(),
            Some("pending:Songs/Album/Song.mp3")
        );
        assert_eq!(
            enclosure.length.as_deref(),
            Some(bytes.len().to_string().as_str())
        );
        assert_eq!(enclosure.media_type.as_deref(), Some("audio/mpeg"));
        assert_eq!(
            item.duration_seconds,
            studio_core::duration::parse_duration(plan["new"]["duration"].as_str().unwrap())
        );
    }
    let hash_name = studio_core::inventory::hash_name("Song.mp3", &old_hash);
    assert_eq!(std::fs::read(folder.join("Other.mp3")).unwrap(), b"music");
    assert_eq!(std::fs::read(folder.join(hash_name)).unwrap(), b"music");
    assert_eq!(std::fs::read(folder.join("Song.mp3")).unwrap(), bytes);
    let (status, diff) = call(&app, "GET", &format!("/api/v1/feeds/{first}/diff"), None).await;
    assert_eq!(status, StatusCode::OK, "{diff}");
    assert!(!diff.to_string().contains("\"kind\":\"upload\""), "{diff}");
}

#[tokio::test]
async fn host_file_replacement_requires_current_confirmation_and_keeps_unused_files_out_of_drafts()
{
    let (app, host, feed) = layout_app();
    let url = replacement_upload(&app, host, "notes.txt", b"new notes".to_vec()).await;
    let finish = format!("{url}/finish");
    let (status, plan) = call(&app, "GET", &format!("{url}/replacement"), None).await;
    assert_eq!(status, StatusCode::OK, "{plan}");
    assert_eq!(plan["feeds"], json!([]));
    for (confirmation, code) in [
        (None, "confirmation_required"),
        (
            Some(json!({"stamp": plan["stamp"], "feeds": [feed]})),
            "stale_revision",
        ),
        (
            Some(json!({"stamp": "earlier", "feeds": []})),
            "stale_revision",
        ),
    ] {
        let (status, error) = call(&app, "POST", &finish, confirmation).await;
        assert_eq!(status, StatusCode::CONFLICT, "{error}");
        assert_eq!(error["error"]["code"], code);
        assert_eq!(
            std::fs::read(app.feeds.path().join("notes.txt")).unwrap(),
            b"keep"
        );
    }
    std::fs::write(app.feeds.path().join("notes.txt"), b"outside edit").unwrap();
    let (status, error) = call(
        &app,
        "POST",
        &finish,
        Some(json!({"stamp": plan["stamp"], "feeds": []})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["error"]["code"], "stale_revision");
    assert_eq!(
        std::fs::read(app.feeds.path().join("notes.txt")).unwrap(),
        b"outside edit"
    );
    let (_, plan) = call(&app, "GET", &format!("{url}/replacement"), None).await;
    let (status, result) = call(
        &app,
        "POST",
        &finish,
        Some(json!({"stamp": plan["stamp"], "feeds": []})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{result}");
    assert_eq!(
        std::fs::read(app.feeds.path().join("notes.txt")).unwrap(),
        b"new notes"
    );
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    assert!(collection.draft(FeedId(feed)).unwrap().is_none());
}

#[tokio::test]
async fn host_file_replacement_refusals_keep_the_bytes_and_drafts() {
    use studio_core::collection::DraftOperationKind;

    let (app, host, feed) = layout_app();
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let host = ConnectorId(host);
    let feed = FeedId(feed);
    let song = "Songs/Album/Song.mp3";
    let xml = "Songs/Album/album.xml";
    let old_xml = std::fs::read(app.feeds.path().join(xml)).unwrap();
    let audio = std::fs::read(media_path("tagged.mp3")).unwrap();

    for (file, bytes, code) in [
        (xml, b"wrong".to_vec(), "feed_file_move_refused"),
        (song, b"wrong".to_vec(), "invalid_change_set"),
    ] {
        let url = replacement_upload(&app, host.0, file, bytes).await;
        let (_, result) = call(&app, "GET", &format!("{url}/replacement"), None).await;
        assert_eq!(result["error"]["code"], code, "{result}");
    }

    let url = replacement_upload(&app, host.0, song, audio).await;
    let (_, plan) = call(&app, "GET", &format!("{url}/replacement"), None).await;
    let body = json!({"stamp": plan["stamp"], "feeds": [feed.0]});
    let file = collection.library_files(feed).unwrap()[0].id;
    let operation = collection
        .add_draft_operation(feed, DraftOperationKind::Copy, Some(file), host, song)
        .unwrap();
    let (_, result) = call(&app, "POST", &format!("{url}/finish"), Some(body.clone())).await;
    assert_eq!(result["error"]["code"], "conflict", "{result}");
    assert_eq!(result["error"]["details"]["feeds"][0]["id"], feed.0);
    collection.remove_draft_operation(feed, operation).unwrap();

    std::fs::remove_file(app.feeds.path().join(xml)).unwrap();
    let (status, result) = call(&app, "POST", &format!("{url}/finish"), Some(body.clone())).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{result}");
    assert_eq!(result["error"]["code"], "file_missing");
    assert!(collection.draft(feed).unwrap().is_none());
    std::fs::write(app.feeds.path().join(xml), &old_xml).unwrap();

    let local_song = app.data.path().join("library/album/Song.mp3");
    std::fs::remove_file(&local_song).unwrap();
    std::fs::create_dir(&local_song).unwrap();
    let (_, error) = call(&app, "POST", &format!("{url}/finish"), Some(body)).await;
    assert_eq!(
        error["error"]["message"],
        "Studio could not prepare or save a local file for the replacement."
    );
    std::fs::remove_dir(&local_song).unwrap();
    std::fs::write(&local_song, b"music").unwrap();

    collection
        .add_old_copy(feed, host, song, Some(host), 0, 7)
        .unwrap();
    let (_, result) = call(&app, "GET", &format!("{url}/replacement"), None).await;
    assert_eq!(result["error"]["code"], "file_in_use", "{result}");
    assert_eq!(
        std::fs::read(app.feeds.path().join(song)).unwrap(),
        b"music"
    );
    assert_eq!(std::fs::read(app.feeds.path().join(xml)).unwrap(), old_xml);
    assert!(collection.draft(feed).unwrap().is_none());
}

#[tokio::test]
async fn host_file_replacement_uses_the_nsite_signing_plan() {
    use studio_core::connector::NsiteHost;
    use studio_core::nostr_events::{Signing, parse_secret_key};
    let servers = nsite_servers();
    let app = app();
    let host = added_nsite(&app, &servers).await;
    let config = json!({
        "public_key": nostr_public_hex(), "d": "album", "relays": servers.relay_urls(),
        "servers": [servers.blossom.url()], "signing": "vault",
    });
    let secret = json!({"secret_key": NOSTR_SECRET_HEX}).to_string();
    let seed = NsiteHost::from_config(
        &config.to_string(),
        Some(secret.as_bytes()),
        Signing::default(),
    )
    .unwrap();
    seed.write("notes.txt", b"old notes", &Expected::Absent)
        .unwrap();
    seed.finish().unwrap();

    let url = replacement_upload(&app, host, "notes.txt", b"new notes".to_vec()).await;
    let (status, plan) = call(&app, "GET", &format!("{url}/replacement"), None).await;
    assert_eq!(status, StatusCode::OK, "{plan}");
    let finish = format!("{url}/finish");
    let mut body = json!({"stamp": plan["stamp"], "feeds": [], "plan_time": plan["plan_time"]});
    let (status, error) = call(&app, "POST", &finish, Some(body.clone())).await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["error"]["code"], "signature_required");
    let keys = parse_secret_key(NOSTR_SECRET_HEX).unwrap();
    body["signed_events"] = json!(sign_diff_events(&keys, &plan));
    let (status, result) = call(&app, "POST", &finish, Some(body)).await;
    assert_eq!(status, StatusCode::CREATED, "{result}");
    let read = NsiteHost::from_config(
        &config.to_string(),
        Some(secret.as_bytes()),
        Signing::default(),
    )
    .unwrap();
    assert_eq!(read.read("notes.txt").unwrap().unwrap().bytes, b"new notes");
}
