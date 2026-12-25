//! Import names and staged upload facts (ADR 0342).

use super::*;

async fn named_upload(
    app: &App,
    id: i64,
    name: &str,
    bytes: Vec<u8>,
    place: Value,
    restore: Option<&str>,
) -> Value {
    let (status, started) = call(
        app,
        "POST",
        &format!("/api/v1/feeds/{id}/uploads"),
        Some(json!({ "name": name, "size": bytes.len(), "replace": restore })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{started}");
    let upload = started["upload"].as_str().unwrap();
    let (status, answer) = put_part(app, upload, 0, bytes).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let (status, facts) = call(
        app,
        "GET",
        &format!("/api/v1/uploads/{upload}?facts=true"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{facts}");
    assert!(facts["facts"]["kind"].is_string());
    let query = format!("place={}", url_encode(&place.to_string()));
    let (status, preview) = call(
        app,
        "GET",
        &format!("/api/v1/uploads/{upload}?facts=true&{query}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert!(preview["facts"]["file_name"].is_string());
    let (status, result) = call(
        app,
        "POST",
        &format!("/api/v1/uploads/{upload}/finish?{query}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{result}");
    if restore.is_none() {
        assert_eq!(preview["facts"]["file_name"], result["file_name"]);
    }
    result
}

#[tokio::test]
async fn track_cover_and_image_imports_get_short_names() {
    let app = app();
    let id = set_up(&app).await;
    let track = named_upload(
        &app,
        id,
        "01 First Song!.mp3",
        std::fs::read(media_path("tagged.mp3")).unwrap(),
        json!({ "kind": "track", "position": 1, "title": "First Song!" }),
        None,
    )
    .await;
    assert_eq!(track["file_name"], "01-first-song.mp3");
    let cover = named_upload(
        &app,
        id,
        "Album Art.JPG",
        std::fs::read(media_path("image.png")).unwrap(),
        json!({ "kind": "cover" }),
        None,
    )
    .await;
    assert_eq!(cover["file_name"], "cover.jpg");
    let image = named_upload(
        &app,
        id,
        "Other Art.JPG",
        std::fs::read(media_path("image.png")).unwrap(),
        json!({ "kind": "image" }),
        None,
    )
    .await;
    assert_eq!(image["file_name"], "image-1.jpg");
    let image = named_upload(
        &app,
        id,
        "Other Art.JPG",
        std::fs::read(media_path("image.png")).unwrap(),
        json!({ "kind": "image" }),
        None,
    )
    .await;
    assert_eq!(image["file_name"], "image-2.jpg");
}

#[tokio::test]
async fn different_cover_bytes_get_a_suffix_and_identical_bytes_reuse_the_name() {
    let app = app();
    let id = set_up(&app).await;
    let bytes = std::fs::read(media_path("image.png")).unwrap();
    let first = named_upload(
        &app,
        id,
        "Art.png",
        bytes.clone(),
        json!({"kind":"cover"}),
        None,
    )
    .await;
    let same = named_upload(
        &app,
        id,
        "Art.png",
        bytes.clone(),
        json!({"kind":"cover"}),
        None,
    )
    .await;
    assert_eq!(first["library_file_id"], same["library_file_id"]);
    let mut different = bytes;
    different.push(0);
    let second = named_upload(
        &app,
        id,
        "Art.png",
        different,
        json!({"kind":"cover"}),
        None,
    )
    .await;
    assert_eq!(second["file_name"], "cover-2.png");
}

#[tokio::test]
async fn lossless_imports_share_the_main_stem_and_an_empty_title_uses_the_upload_stem() {
    let app = app();
    let id = set_up(&app).await;
    let imported = named_upload(
        &app,
        id,
        "My Song.wav",
        std::fs::read(media_path("tagged.wav")).unwrap(),
        json!({ "kind": "track", "position": 2, "title": "" }),
        None,
    )
    .await;
    assert_eq!(imported["file_name"], "02-my-song.mp3");
    assert_eq!(imported["lossless"]["file_name"], "02-my-song.flac");
}

#[tokio::test]
async fn restore_keeps_the_removed_short_path() {
    let app = app();
    let id = set_up(&app).await;
    let bytes = std::fs::read(media_path("tagged.mp3")).unwrap();
    let first = named_upload(
        &app,
        id,
        "Original.mp3",
        bytes.clone(),
        json!({"kind":"track", "position":1, "title":"First Song"}),
        None,
    )
    .await;
    let collection =
        studio_core::collection::Collection::open(&app.data.path().join("collection.sqlite"))
            .unwrap();
    let file_id =
        studio_core::collection::LibraryFileId(first["library_file_id"].as_i64().unwrap());
    collection
        .set_library_file_removed(file_id, None, Some(1))
        .unwrap();
    std::fs::remove_file(app.data.path().join("library/album/01-first-song.mp3")).unwrap();
    let restored = named_upload(
        &app,
        id,
        "Original.mp3",
        bytes,
        json!({"kind":"track", "position":9, "title":"Changed"}),
        Some("01-first-song.mp3"),
    )
    .await;
    assert_eq!(restored["file_name"], "01-first-song.mp3");
    assert_eq!(restored["library_file_id"], first["library_file_id"]);
}

#[tokio::test]
async fn track_images_and_lyrics_use_the_track_name_or_the_typed_name() {
    let app = app();
    let id = set_up(&app).await;
    for (name, bytes, place, expected) in [
        (
            "Art.png",
            std::fs::read(media_path("image.png")).unwrap(),
            json!({"kind":"track_image", "position":5, "title":"Peak Agentic Christmas"}),
            "05-peak-agentic-christmas.png",
        ),
        (
            "Art.png",
            std::fs::read(media_path("image.png")).unwrap(),
            json!({"kind":"track_image", "position":5, "title":"Peak Agentic Christmas", "name":"My Art"}),
            "my-art.png",
        ),
        (
            "words.srt",
            b"1\n00:00:00,000 --> 00:00:01,000\nWords\n".to_vec(),
            json!({"kind":"transcript", "position":5, "title":"Peak Agentic Christmas"}),
            "05-peak-agentic-christmas.srt",
        ),
    ] {
        let result = named_upload(&app, id, name, bytes, place, None).await;
        assert_eq!(result["file_name"], expected);
    }
}

#[tokio::test]
async fn unused_images_reserve_preview_names_and_keep_them_at_import() {
    let app = app();
    let id = set_up(&app).await;
    let bytes = std::fs::read(media_path("image.png")).unwrap();
    let mut uploads = Vec::new();
    let mut reserved = Vec::<String>::new();
    for expected in ["image-1.png", "image-2.png"] {
        let (status, started) = call(
            &app,
            "POST",
            &format!("/api/v1/feeds/{id}/uploads"),
            Some(json!({"name":"Art.png", "size":bytes.len()})),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{started}");
        let upload = started["upload"].as_str().unwrap().to_owned();
        let (status, answer) = put_part(&app, &upload, 0, bytes.clone()).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
        let (status, preview) = call(
            &app,
            "GET",
            &format!(
                "/api/v1/uploads/{upload}?facts=true&place={}&reserved={}",
                url_encode(&json!({"kind":"image"}).to_string()),
                url_encode(&json!(reserved).to_string())
            ),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{preview}");
        assert_eq!(preview["facts"]["file_name"], expected);
        reserved.push(expected.to_owned());
        uploads.push(upload);
    }
    for (upload, expected) in uploads.iter().zip(&reserved) {
        let (status, imported) = call(
            &app,
            "POST",
            &format!(
                "/api/v1/uploads/{upload}/finish?place={}",
                url_encode(&json!({"kind":"image"}).to_string())
            ),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{imported}");
        assert_eq!(imported["file_name"].as_str(), Some(expected.as_str()));
    }
}

#[tokio::test]
async fn lossless_upload_previews_and_imports_use_the_same_pair_of_names() {
    for name in ["tagged.wav", "tagged.flac"] {
        let app = app();
        let id = set_up(&app).await;
        plant_library_file(&app, id, "album", "01-song.flac", b"other file");
        let bytes = std::fs::read(media_path(name)).unwrap();
        let (status, started) = call(
            &app,
            "POST",
            &format!("/api/v1/feeds/{id}/uploads"),
            Some(json!({ "name": name, "size": bytes.len() })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{started}");
        let upload = started["upload"].as_str().unwrap();
        let (status, part) = put_part(&app, upload, 0, bytes).await;
        assert_eq!(status, StatusCode::OK, "{part}");
        let place = url_encode(&json!({"kind":"track","position":1,"title":"Song"}).to_string());
        let (status, preview) = call(
            &app,
            "GET",
            &format!("/api/v1/uploads/{upload}?facts=true&place={place}"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{preview}");
        assert_eq!(
            preview["facts"]["file_name"], "01-song-2.mp3",
            "{name}: {preview}"
        );
        assert_eq!(preview["facts"]["lossless"]["file_name"], "01-song-2.flac");
        let (status, imported) = call(
            &app,
            "POST",
            &format!("/api/v1/uploads/{upload}/finish?place={place}"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{imported}");
        assert_eq!(preview["facts"]["file_name"], imported["file_name"]);
        assert_eq!(
            preview["facts"]["lossless"]["file_name"],
            imported["lossless"]["file_name"]
        );
        assert!(incoming_is_empty(&app));
    }
}
