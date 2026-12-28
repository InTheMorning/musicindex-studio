//! Uploads in parts (ADR 0059 items 1 to 7).
//!
//! The UI sends a music file in parts of 8 MiB. Studio writes each part at
//! its position in one file in `incoming/`, and records the part in the
//! collection. `finish` runs the import of ADR 0026 on the full file.

use std::io::SeekFrom;
use std::path::{Path as FilePath, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::{Value, json};
use studio_core::collection::{ConnectorId, FeedId, UploadRow, UploadTarget};
use studio_core::text;
use tokio::io::{AsyncSeekExt, AsyncWriteExt};

use crate::error::ApiError;
use crate::language::RequestLanguage;
use crate::routes::{self, ApiResult, Shared, blocking, to_json, upload_file_name};
use crate::workspace::{ServerRules, Workspace, lock_workspace, storage_full};
use studio_core::host_files::replacement;

/// The size of a part (ADR 0059 item 1). It is also the body limit of the
/// part route.
pub(crate) const PART_SIZE: u64 = 8 * 1024 * 1024;

/// The most bytes of one file (ADR 0059 item 3).
const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// An upload with no new part for this time expires (ADR 0059 item 4).
const EXPIRY_SECONDS: u64 = 24 * 60 * 60;

/// The time between two clean steps.
const CLEAN_INTERVAL: Duration = Duration::from_hours(1);

/// The number of parts of a file.
fn part_count(size: u64) -> u64 {
    size.div_ceil(PART_SIZE)
}

/// The staging file of an upload, while parts come.
pub(crate) fn part_path(incoming: &FilePath, id: &str) -> PathBuf {
    incoming.join(format!("{id}.part"))
}

fn upload_json(row: &UploadRow) -> Value {
    json!({
        "upload": row.id,
        "feed": match row.target { UploadTarget::Feed(id) => Some(id.0), UploadTarget::Host { .. } => None },
        "connector": match row.target { UploadTarget::Host { connector, .. } => Some(connector.0), UploadTarget::Feed(_) => None },
        "path": match &row.target { UploadTarget::Host { path, .. } => Some(path), UploadTarget::Feed(_) => None },
        "name": row.name,
        "size": row.size,
        "part_size": PART_SIZE,
        "received": row.received,
        "replace": row.replace.is_some(),
        "replaces": row.replaces,
    })
}

fn random_id() -> Result<String, ApiError> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes)
        .map_err(|_| ApiError::internal("the random source is not available"))?;
    Ok(bytes.iter().fold(String::with_capacity(32), |mut text, b| {
        use std::fmt::Write as _;
        let _ = write!(text, "{b:02x}");
        text
    }))
}

fn bad_part(message: impl Into<studio_core::text::Message>) -> ApiError {
    ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "bad_part", message)
}

fn io_error(error: &std::io::Error) -> ApiError {
    if error.kind() == std::io::ErrorKind::NotFound {
        ApiError::new(
            StatusCode::NOT_FOUND,
            "not_found",
            "the upload is not there",
        )
    } else {
        ApiError::internal(error.to_string())
    }
}

/// Give 507 when the user folder, with `extra` more bytes, goes over the
/// storage limit (ADR 0204 item 43). The size of an open upload is in the
/// folder from its start, because the staging file has its full size.
async fn check_room(rules: Option<ServerRules>, extra: u64) -> Result<(), ApiError> {
    let Some(rules) = rules else {
        return Ok(());
    };
    tokio::task::spawn_blocking(move || {
        let used = rules.used();
        if used >= rules.storage_limit || used.saturating_add(extra) > rules.storage_limit {
            Err(storage_full())
        } else {
            Ok(())
        }
    })
    .await
    .map_err(|e| ApiError::internal(e.to_string()))?
}

/// The body of the route that starts an upload.
#[derive(Deserialize)]
pub(crate) struct StartUpload {
    name: String,
    size: u64,
    /// `true` for the new audio file of a track (ADR 0040 item 3). The
    /// path of a removed pending file for "Add the File Again" (ADR 0105
    /// item 10).
    #[serde(default)]
    replace: Replace,
    replaces: Option<String>,
}

/// The `replace` field of the start of an upload.
#[derive(Deserialize, Default)]
#[serde(untagged)]
enum Replace {
    /// No replacement.
    #[default]
    No,
    /// `true` or `false`.
    Flag(bool),
    /// The path of a removed pending file.
    Path(String),
}

impl Replace {
    /// The text that the upload row keeps. `"true"` is a replacement, and
    /// any other text is the path of a file to add again.
    fn kept(&self) -> Option<String> {
        match self {
            Self::Flag(true) => Some("true".to_owned()),
            Self::Path(path) => Some(path.clone()),
            Self::No | Self::Flag(false) => None,
        }
    }
}

/// `POST /feeds/{id}/uploads`: start an upload (ADR 0059 item 1).
pub(crate) async fn start_upload(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<StartUpload>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    start(shared, UploadTarget::Feed(FeedId(id)), body).await
}

#[derive(Deserialize)]
pub(crate) struct StartHostUpload {
    path: String,
    size: u64,
    name: Option<String>,
    #[serde(default)]
    replace: bool,
}

/// Start the existing part upload with a file host path
pub(crate) async fn start_host_upload(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<StartHostUpload>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let name = body.name.unwrap_or_else(|| {
        body.path
            .rsplit('/')
            .next()
            .unwrap_or(&body.path)
            .to_owned()
    });
    let name = upload_file_name(&name)?;
    let replace = body.replace;
    if replace {
        if body.size > studio_core::connector::READ_LIMIT_BYTES {
            return Err(ApiError::new(
                StatusCode::PAYLOAD_TOO_LARGE,
                "too_large",
                text::message("error-host-replacement-size", &[]),
            ));
        }
        replacement::check_extension(&body.path, &name)?;
    }
    let target = UploadTarget::Host {
        connector: ConnectorId(id),
        path: body.path,
    };
    crate::routes::blocking_unlocked({
        let shared = Arc::clone(&shared);
        let target = target.clone();
        move || {
            let w = lock_workspace(&shared)?;
            let UploadTarget::Host { connector, path } = target else {
                unreachable!()
            };
            let actions =
                studio_core::host_files::actions(&w.collection.connector(connector)?.kind);
            studio_core::host_files::require(if replace {
                actions.replace
            } else {
                actions.add
            })?;
            studio_core::host_files::validate_path(&path)?;
            let hosts = w.hosts()?;
            drop(w);
            let host = hosts.get(connector)?;
            if replace {
                replacement::check_path(host, &path)?;
            } else {
                studio_core::host_files::vacant(host, &path)?;
            }
            Ok(())
        }
    })
    .await?;
    start(
        shared,
        target,
        StartUpload {
            name,
            size: body.size,
            replace: Replace::Flag(replace),
            replaces: None,
        },
    )
    .await
}

async fn start(
    shared: Shared,
    target: UploadTarget,
    body: StartUpload,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let name = upload_file_name(&body.name)?;
    if body.size > MAX_FILE_BYTES {
        return Err(ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "too_large",
            "a file can have 2 GiB at most",
        ));
    }
    let upload = random_id()?;
    let row = UploadRow {
        id: upload.clone(),
        target,
        name,
        size: body.size,
        replace: body.replace.kept(),
        replaces: body.replaces,
        received: Vec::new(),
        updated_at: crate::announcer::now(),
    };
    let restore = row.replace.clone().filter(|text| text != "true");
    // The check of the room and the staging file of full size are one step
    // under the lock of the workspace (ADR 0204 item 43). The file counts
    // against the limit from the moment that it has its size, so a second
    // start at the same time sees the space of the first. The file goes
    // out when the upload ends, stops or expires.
    blocking(shared, move |w| {
        if let Some(rules) = &w.rules {
            let used = rules.used();
            if used >= rules.storage_limit || used.saturating_add(row.size) > rules.storage_limit {
                return Err(storage_full());
            }
        }
        if let UploadTarget::Feed(id) = row.target {
            w.collection.feed(id)?;
        }
        // ADR 0105 item 10: the file to add again must be a removed file.
        if let (Some(path), UploadTarget::Feed(id)) = (restore, &row.target) {
            let removed = w
                .collection
                .library_files(*id)?
                .iter()
                .any(|file| file.path == path && !file.local && file.removed_at.is_some());
            if !removed {
                return Err(ApiError::new(
                    StatusCode::NOT_FOUND,
                    "not_removed",
                    format!("{path} is not a file that Studio removed"),
                ));
            }
        }
        std::fs::create_dir_all(&w.incoming_dir).map_err(|e| ApiError::internal(e.to_string()))?;
        let path = part_path(&w.incoming_dir, &row.id);
        let file = std::fs::File::create(&path).map_err(|e| ApiError::internal(e.to_string()))?;
        let sized = file.set_len(row.size);
        drop(file);
        let added = match sized {
            Ok(()) => w.collection.add_upload(&row).map_err(ApiError::from),
            Err(e) => Err(ApiError::internal(e.to_string())),
        };
        if let Err(error) = added {
            let _ = std::fs::remove_file(&path);
            return Err(error);
        }
        Ok(())
    })
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "upload": upload, "part_size": PART_SIZE })),
    ))
}

/// `PUT /uploads/{upload}/parts/{n}`: send part `n` (ADR 0059 items 1, 2
/// and 5). The write of the bytes runs with no lock of the workspace. The
/// record of the part is one statement, so two parts at the same time do
/// not lose each other.
pub(crate) async fn put_part(
    State(shared): State<Shared>,
    Path((upload, n)): Path<(String, u32)>,
    body: Bytes,
) -> ApiResult {
    let (row, incoming, rules, work) = blocking(Arc::clone(&shared), {
        let upload = upload.clone();
        move |w| {
            Ok((
                w.collection.upload(&upload)?,
                w.incoming_dir.clone(),
                w.rules.clone(),
                w.work(),
            ))
        }
    })
    .await?;
    // The upload counts as work from its first part (ADR 0124 item 17).
    work.touch_upload(&row.id);
    if u64::from(n) >= part_count(row.size) {
        return Err(bad_part(format!(
            "part {n} is outside the file, which has {} parts",
            part_count(row.size)
        )));
    }
    let offset = u64::from(n) * PART_SIZE;
    let expected = (row.size - offset).min(PART_SIZE);
    if body.len() as u64 != expected {
        return Err(bad_part(format!(
            "part {n} must have {expected} bytes, and it has {}",
            body.len()
        )));
    }
    // The staging file has its full size already, so the check counts the
    // folder only (ADR 0204 item 43).
    check_room(rules, 0).await?;
    if matches!(row.target, UploadTarget::Host { .. }) && row.replace.is_some() {
        return blocking(shared, move |w| {
            use std::io::{Seek, Write};
            let row = w.collection.upload(&upload)?;
            if row.received.len() as u64 != part_count(row.size) {
                let mut file = std::fs::OpenOptions::new()
                    .write(true)
                    .open(part_path(&incoming, &row.id))
                    .map_err(|error| io_error(&error))?;
                file.seek(SeekFrom::Start(offset))
                    .map_err(|error| io_error(&error))?;
                file.write_all(&body).map_err(|error| io_error(&error))?;
                w.collection
                    .record_upload_part(&upload, n, crate::announcer::now())?;
            }
            to_json(upload_json(&w.collection.upload(&upload)?))
        })
        .await;
    }
    let mut file = tokio::fs::OpenOptions::new()
        .write(true)
        .open(part_path(&incoming, &row.id))
        .await
        .map_err(|e| io_error(&e))?;
    file.seek(SeekFrom::Start(offset))
        .await
        .map_err(|e| io_error(&e))?;
    file.write_all(&body).await.map_err(|e| io_error(&e))?;
    file.flush().await.map_err(|e| io_error(&e))?;
    drop(file);
    // A slow part stays in the count after its bytes are on the disk.
    work.touch_upload(&row.id);
    blocking(shared, move |w| {
        w.collection
            .record_upload_part(&upload, n, crate::announcer::now())?;
        to_json(upload_json(&w.collection.upload(&upload)?))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct UploadQuery {
    #[serde(default)]
    facts: bool,
    place: Option<String>,
    reserved: Option<String>,
}

/// `GET /uploads/{upload}`: the size and the parts that Studio has. With
/// `facts=true`, also the facts of a complete upload, before the import
/// (ADR 0342 item 10).
pub(crate) async fn get_upload(
    State(shared): State<Shared>,
    Path(upload): Path<String>,
    Query(query): Query<UploadQuery>,
) -> ApiResult {
    use studio_core::media::{self, ImportPlace, ImportedKind};
    use studio_core::pipeline;

    let (row, incoming) = blocking(shared.clone(), move |w| {
        Ok((w.collection.upload(&upload)?, w.incoming_dir.clone()))
    })
    .await?;
    let mut result = upload_json(&row);
    if !query.facts {
        return to_json(result);
    }
    let UploadTarget::Feed(feed_id) = row.target else {
        return Err(bad_part("A file host upload has no import facts."));
    };
    if row.received.len() as u64 != part_count(row.size) {
        return Err(bad_part("The upload is not complete."));
    }
    let place = query
        .place
        .map(|value| serde_json::from_str::<ImportPlace>(&value))
        .transpose()
        .map_err(|_| bad_part("The import position is not correct."))?;
    let reserved = query
        .reserved
        .map(|value| serde_json::from_str::<Vec<String>>(&value))
        .transpose()
        .map_err(|_| bad_part("The reserved names are not correct."))?
        .unwrap_or_default();
    let facts = routes::blocking_unlocked({
        let shared = shared.clone();
        let staged = part_path(&incoming, &row.id);
        move || {
            let Some(place) = place else {
                return Ok(media::inspect(&staged, &row.name)?);
            };
            let mut facts = media::inspect(&staged, &row.name)?;
            {
                let w = lock_workspace(&shared)?;
                let library = w.library()?;
                if pipeline::name_staged_import(
                    &w.collection,
                    &library,
                    feed_id,
                    &mut facts,
                    &place,
                    &reserved,
                )? {
                    return Ok(facts);
                }
            }
            // A file with this name exists. Only the bytes of the converted
            // files show if it is the same file.
            let output = incoming.join(uuid::Uuid::new_v4().to_string());
            let _mp3 = routes::TempFile(output.with_extension("mp3"));
            let _flac = routes::TempFile(output.with_extension("flac"));
            let mut facts = media::import_with_output(&staged, &row.name, &output)?;
            let w = lock_workspace(&shared)?;
            w.collection.upload(&row.id)?;
            pipeline::name_import_with_reserved(
                &w.collection,
                &w.library()?,
                feed_id,
                &mut facts,
                &place,
                &reserved,
            )?;
            Ok(facts)
        }
    })
    .await?;
    let (kind, title, track_number, duration) = match facts.kind {
        ImportedKind::Audio {
            title,
            track_number,
            duration,
        } => ("audio", title, track_number, duration),
        ImportedKind::Image => ("image", None, None, None),
        ImportedKind::Lyrics => ("lyrics", None, None, None),
    };
    result["facts"] = json!({ "kind": kind, "title": title, "track_number": track_number,
        "duration": duration, "size": facts.size, "media_type": facts.media_type, "file_name": facts.file_name,
        "lossless": facts.lossless.map(|file| json!({ "file_name": file.file_name })) });
    to_json(result)
}

/// `GET /feeds/{id}/uploads`: the open uploads of a feed.
pub(crate) async fn list_uploads(State(shared): State<Shared>, Path(id): Path<i64>) -> ApiResult {
    blocking(shared, move |w| {
        let rows = w.collection.uploads_of_feed(FeedId(id))?;
        to_json(rows.iter().map(upload_json).collect::<Vec<_>>())
    })
    .await
}

fn require_complete(row: &UploadRow) -> Result<(), ApiError> {
    let parts = u32::try_from(part_count(row.size)).unwrap_or(u32::MAX);
    if let Some(missing) = (0..parts).find(|n| !row.received.contains(n)) {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "upload_incomplete",
            text::message("error-upload-incomplete", &[]),
        )
        .with_details(json!({ "detail": format!("part {missing} is missing") })));
    }
    Ok(())
}

/// Read the replacement plan after Studio has all the parts.
pub(crate) async fn get_replacement(
    State(shared): State<Shared>,
    Path(upload): Path<String>,
    RequestLanguage(language): RequestLanguage,
) -> ApiResult {
    let row = blocking(Arc::clone(&shared), move |w| {
        let row = w.collection.upload(&upload)?;
        require_complete(&row)?;
        if !matches!(row.target, UploadTarget::Host { .. }) || row.replace.is_none() {
            return Err(bad_part(text::message(
                "error-host-replacement-confirmation",
                &[],
            )));
        }
        Ok(row)
    })
    .await?;
    crate::host_files::replace(shared, row, None, language).await
}

#[derive(Deserialize)]
pub(crate) struct FinishQuery {
    place: Option<String>,
}

/// `POST /uploads/{upload}/finish`: import the full file (ADR 0059 item
/// 3). The response is the response of the import (ADR 0026). The upload
/// row goes out when the import starts, so a second `finish` finds no
/// upload.
pub(crate) async fn finish_upload(
    State(shared): State<Shared>,
    Path(upload): Path<String>,
    Query(query): Query<FinishQuery>,
    RequestLanguage(language): RequestLanguage,
    confirmation: Option<Json<crate::host_files::ReplaceFile>>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let place = query
        .place
        .map(|value| serde_json::from_str::<studio_core::media::ImportPlace>(&value))
        .transpose()
        .map_err(|error| bad_part(error.to_string()))?;
    let confirmed = confirmation.is_some();
    let (row, incoming) = blocking(Arc::clone(&shared), move |w| {
        let row = w.collection.upload(&upload)?;
        require_complete(&row)?;
        if matches!(row.target, UploadTarget::Host { .. }) && row.replace.is_some() && !confirmed {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "confirmation_required",
                text::message("error-host-replacement-confirmation", &[]),
            ));
        }
        // A locked vault stops the import to a host that needs a secret. The
        // check comes before the removal of the row, so that the upload
        // stays and a finish after the unlock works. The import gives the
        // error of a feed with no host (ADR 0067 item 7).
        match &row.target {
            UploadTarget::Feed(id) if w.collection.feed(*id)?.connector_id.is_some() => {
                routes::writer_check(w, *id)?;
            }
            UploadTarget::Host { connector, .. } => {
                studio_core::host_files::require(
                    studio_core::host_files::actions(&w.collection.connector(*connector)?.kind).add,
                )?;
                w.hosts()?.get(*connector)?;
            }
            UploadTarget::Feed(_) => {}
        }
        if matches!(row.target, UploadTarget::Host { .. }) && row.replace.is_some() {
            return Ok((row, w.incoming_dir.clone()));
        }
        if !w.collection.remove_upload(&row.id)? {
            return Err(ApiError::new(
                StatusCode::NOT_FOUND,
                "not_found",
                "the upload is not there",
            ));
        }
        w.work().end_upload(&row.id);
        Ok((row, w.incoming_dir.clone()))
    })
    .await?;
    if matches!(row.target, UploadTarget::Host { .. }) && row.replace.is_some() {
        let result =
            crate::host_files::replace(shared, row, confirmation.map(|Json(body)| body), language)
                .await?;
        return Ok((StatusCode::CREATED, result));
    }
    let staged = part_path(&incoming, &row.id);
    // The guard removes the staging file after an error before the import.
    let _guard = routes::TempFile(staged.clone());
    if let UploadTarget::Host { connector, path } = row.target {
        let size = row.size;
        let result = crate::host_files::put(shared, connector, path, move || {
            let file = std::fs::File::open(staged).map_err(|error| io_error(&error))?;
            Ok((Box::new(file), size))
        })
        .await?;
        return Ok((StatusCode::CREATED, result));
    }
    let UploadTarget::Feed(feed_id) = row.target else {
        unreachable!()
    };
    // `media::import` finds the media type partly from the extension of
    // its source file, so the file gets the extension of the name.
    let final_path = match FilePath::new(&row.name)
        .extension()
        .and_then(|e| e.to_str())
        .filter(|e| e.chars().all(|c| c.is_ascii_alphanumeric()))
    {
        Some(extension) => incoming.join(format!("{}.{extension}", row.id)),
        None => incoming.join(&row.id),
    };
    tokio::fs::rename(&staged, &final_path)
        .await
        .map_err(|e| io_error(&e))?;
    routes::import_file(
        shared,
        feed_id.0,
        final_path,
        row.name,
        row.replace.is_some(),
        row.replace.filter(|text| text != "true"),
        row.replaces,
        place,
    )
    .await
}

/// `DELETE /uploads/{upload}`: stop an upload and remove its file.
pub(crate) async fn delete_upload(
    State(shared): State<Shared>,
    Path(upload): Path<String>,
) -> Result<StatusCode, ApiError> {
    let incoming = blocking(shared, move |w| {
        let row = w.collection.upload(&upload)?;
        let _replacement =
            if matches!(row.target, UploadTarget::Host { .. }) && row.replace.is_some() {
                Some(w.replacement_gate.try_lock().map_err(|_| {
                    ApiError::new(
                        StatusCode::CONFLICT,
                        "conflict",
                        text::message("error-host-replacement-running", &[]),
                    )
                })?)
            } else {
                None
            };
        w.collection.remove_upload(&row.id)?;
        w.work().end_upload(&row.id);
        Ok(part_path(&w.incoming_dir, &row.id))
    })
    .await?;
    let _ = tokio::fs::remove_file(incoming).await;
    Ok(StatusCode::NO_CONTENT)
}

/// Remove each upload with no new part since 24 hours before `now`, with
/// its file (ADR 0059 item 4).
pub(crate) fn clean_expired(w: &Workspace, now: u64) -> Result<usize, ApiError> {
    let rows = w
        .collection
        .uploads_older_than(now.saturating_sub(EXPIRY_SECONDS))?;
    let replacement = w.replacement_gate.try_lock().ok();
    let mut removed = 0;
    for row in rows {
        if replacement.is_none()
            && matches!(row.target, UploadTarget::Host { .. })
            && row.replace.is_some()
        {
            continue;
        }
        w.collection.remove_upload(&row.id)?;
        let _ = std::fs::remove_file(part_path(&w.incoming_dir, &row.id));
        removed += 1;
    }
    Ok(removed)
}

/// Remove the bytes of each pending file that is older than 7 days at
/// `now` (ADR 0105 items 8, 10 and 11). This is the hourly step. It reads
/// the collection and the library folder only: it makes no connector and
/// does not touch the vault. It does nothing when the workspace holds
/// assets, or has no library folder.
pub(crate) fn sweep_pending(w: &Workspace, now: i64) -> Result<(), ApiError> {
    if w.holds_assets() {
        return Ok(());
    }
    let Ok(library) = w.library() else {
        return Ok(());
    };
    studio_core::assets::expire_pending(&w.collection, &library, now)
        .map(|_| ())
        .map_err(|e| ApiError::internal(e.to_string()))
}

/// Remove the bytes of each asset that a host has with the same SHA-256
/// (ADR 0105 items 5 and 13). This is the step at the start. A host that
/// needs a secret counts as locked, so the step does not read or touch the
/// vault (ADR 0204 item 38). A file whose host gives no answer stays on the
/// server. The function does nothing when the workspace holds assets, or
/// has no library folder.
pub(crate) fn sweep_hosted(w: &Workspace) -> Result<(), ApiError> {
    if w.holds_assets() {
        return Ok(());
    }
    let Ok(library) = w.library() else {
        return Ok(());
    };
    let hosts = w.hosts_without_secrets()?;
    let find = |file: &studio_core::collection::LibraryFile| {
        Ok(studio_core::assets::find_copy(&w.collection, &hosts, file).unwrap_or(None))
    };
    studio_core::assets::remove_hosted(&w.collection, &library, None, &find)
        .map(|_| ())
        .map_err(|e| ApiError::internal(e.to_string()))
}

/// Start the thread that cleans expired uploads at the start and each
/// hour. The thread holds a weak link, and it ends when the workspace is
/// gone.
pub(crate) fn spawn_cleaner(shared: &Arc<Mutex<Workspace>>) {
    let weak = Arc::downgrade(shared);
    std::thread::spawn(move || {
        let mut first = true;
        loop {
            let Some(shared) = weak.upgrade() else {
                return;
            };
            if let Ok(w) = lock_workspace(&shared) {
                let now = crate::announcer::now();
                let _ = clean_expired(&w, now);
                // The two steps are independent: an error in one does not
                // skip the other. The host check runs at the start only.
                if first {
                    let _ = sweep_hosted(&w);
                }
                let _ = sweep_pending(&w, i64::try_from(now).unwrap_or(i64::MAX));
                // The temporary area of a server ends 7 days after its last
                // write (ADR 0122 item 10).
                let _ = crate::temporary::sweep(&w, now);
            }
            drop(shared);
            first = false;
            std::thread::sleep(CLEAN_INTERVAL);
        }
    });
}
