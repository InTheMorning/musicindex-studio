//! File host actions without a workspace lock during connector requests.

use crate::error::ApiError;
use crate::language::RequestLanguage;
use crate::routes::{ApiResult, Shared, blocking, blocking_unlocked};
use crate::workspace::{lock_workspace, storage_full};
use axum::{
    Json,
    body::Bytes,
    extract::{Path, Query, State},
    http::StatusCode,
};
use musicindex_language::Language;
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;
use studio_core::collection::{ConnectorId, DraftRow};
use studio_core::text;
use studio_core::{host_files, host_layout, inventory, pipeline};

#[derive(Deserialize)]
pub(crate) struct FilePath {
    pub(crate) path: String,
}
#[derive(Deserialize)]
pub(crate) struct Move {
    from: String,
    to: String,
}
#[derive(Deserialize)]
pub(crate) struct Delete {
    paths: Vec<String>,
}

pub(crate) async fn list(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    RequestLanguage(language): RequestLanguage,
) -> ApiResult {
    blocking_unlocked(move || {
        let w = lock_workspace(&shared)?;
        let id = ConnectorId(id);
        let hosts = w.hosts()?;
        let actions = host_files::actions(&w.collection.connector(id)?.kind);
        let manual = hosts.get(id)?.is_manual();
        drop(w);
        let list = if manual {
            None
        } else {
            Some(hosts.get(id)?.list()?)
        };
        let w = lock_workspace(&shared)?;
        if let Some(list) = list {
            inventory::record_scan(&w.collection, id, &list)?;
        }
        let groups = host_layout::recorded_files(&w.collection, &hosts, id, language)?;
        let mut shown =
            serde_json::to_value(&groups).map_err(|error| ApiError::internal(error.to_string()))?;
        for (folder, files) in &groups {
            for (index, file) in files.iter().enumerate() {
                shown[folder][index]["on_site"] = json!(file.on_site.text(language));
            }
        }
        Ok(Json(json!({ "groups": shown, "actions": actions })))
    })
    .await
}

pub(crate) async fn download(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<FilePath>,
) -> ApiResult {
    blocking_unlocked(move || {
        let mut w = lock_workspace(&shared)?;
        host_files::require(w.collection.connector(ConnectorId(id))?.kind != "manual")?;
        host_files::validate_path(&body.path)?;
        let ticket = w
            .tickets
            .issue_host_file(id, body.path, std::time::Instant::now())?;
        Ok(Json(json!({ "ticket": ticket })))
    })
    .await
}

pub(crate) async fn add(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Query(query): Query<FilePath>,
    bytes: Bytes,
) -> ApiResult {
    // ADR 0204 item 43: a file of the temporary area is in the user folder,
    // so it counts against the storage limit. An upload in parts makes the
    // same check at its start.
    let size = bytes.len() as u64;
    blocking(Arc::clone(&shared), move |w| {
        let row = w.collection.connector(ConnectorId(id))?;
        if row.kind == studio_core::connector::TEMPORARY_KIND
            && let Some(rules) = &w.rules
        {
            let used = rules.used();
            if used >= rules.storage_limit || used.saturating_add(size) > rules.storage_limit {
                return Err(storage_full());
            }
        }
        Ok(())
    })
    .await?;
    put(shared, ConnectorId(id), query.path, move || {
        Ok((
            Box::new(std::io::Cursor::new(bytes.clone())) as Box<dyn std::io::Read>,
            bytes.len() as u64,
        ))
    })
    .await
}

pub(crate) async fn put<F>(shared: Shared, id: ConnectorId, path: String, source: F) -> ApiResult
where
    F: FnOnce() -> Result<(Box<dyn std::io::Read>, u64), ApiError> + Send + 'static,
{
    blocking_unlocked(move || {
        let w = lock_workspace(&shared)?;
        let row = w.collection.connector(id)?;
        host_files::require(host_files::actions(&row.kind).add)?;
        let hosts = w.hosts()?;
        let web = w.web.clone();
        let check = w.address_check.as_ref().map(|check| Arc::clone(&check.0));
        drop(w);
        let (mut reader, size) = source()?;
        let result = host_files::add(
            &row,
            hosts.get(id)?,
            check
                .as_deref()
                .map_or(&web as &dyn pipeline::AddressCheck, |value| value),
            &path,
            reader.as_mut(),
            size,
        );
        let mut w = lock_workspace(&shared)?;
        pipeline::record_host_blobs(
            &mut w.collection,
            hosts.get(id)?,
            id,
            Some(std::slice::from_ref(&path)),
        )?;
        result?;
        Ok(Json(json!({ "path": path, "size": size })))
    })
    .await
}

pub(crate) async fn move_file(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    RequestLanguage(language): RequestLanguage,
    Json(body): Json<Move>,
) -> ApiResult {
    move_paths(shared, ConnectorId(id), body, false, language).await
}

pub(crate) async fn move_folder(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    RequestLanguage(language): RequestLanguage,
    Json(body): Json<Move>,
) -> ApiResult {
    move_paths(shared, ConnectorId(id), body, true, language).await
}

fn read_draft(
    hosts: &inventory::Hosts,
    connector: Option<ConnectorId>,
    path: Option<String>,
) -> Result<DraftRow, ApiError> {
    let read = match (connector, path) {
        (Some(connector), Some(path)) => hosts.get(connector)?.read(&path)?.ok_or_else(|| {
            ApiError::new(
                StatusCode::NOT_FOUND,
                "file_missing",
                text::message("error-feed-file-missing", &[]),
            )
        }),
        _ => Err(ApiError::new(
            StatusCode::CONFLICT,
            "read_only",
            "The feed has no file host.",
        )),
    };
    read.map(|file| DraftRow {
        base_version: Some(file.version),
        base_xml: file.bytes.clone(),
        draft_xml: file.bytes,
    })
}

fn move_response(
    w: &crate::workspace::Workspace,
    moves: &[host_files::Move],
    change_set: Option<&studio_core::change_set::ChangeSet>,
    language: Language,
) -> Result<serde_json::Value, ApiError> {
    let mut feeds = Vec::new();
    for feed in moves.iter().flat_map(|movement| &movement.feeds) {
        if feeds
            .iter()
            .any(|row: &serde_json::Value| row["id"] == feed.id.0)
        {
            continue;
        }
        let draft = if w.collection.draft(feed.id)?.is_some() {
            let (model, revision) = pipeline::draft_model(&w.collection, feed.id)?;
            Some(json!({ "model": model, "revision": revision }))
        } else {
            None
        };
        feeds.push(json!({ "id": feed.id.0, "title": feed.title, "draft": draft }));
    }
    let change_set = change_set.map(|set| crate::routes::change_set_json(w, set, language));
    Ok(json!({ "moves": moves, "feeds": feeds, "change_set": change_set }))
}

async fn move_paths(
    shared: Shared,
    id: ConnectorId,
    body: Move,
    folder: bool,
    language: Language,
) -> ApiResult {
    blocking_unlocked(move || {
        let w = lock_workspace(&shared)?;
        host_files::require(
            host_files::actions(&w.collection.connector(id)?.kind).rename_and_move,
        )?;
        let hosts = w.hosts()?;
        let library = w.library().ok();
        let web = w.web.clone();
        let check = w.address_check.as_ref().map(|check| Arc::clone(&check.0));
        host_files::validate_path(&body.from)?;
        host_files::validate_path(&body.to)?;
        drop(w);
        let paths = if folder {
            host_files::folder_paths(hosts.get(id)?, &body.from, &body.to)?
        } else {
            vec![(body.from, body.to)]
        };
        let w = lock_workspace(&shared)?;
        let moves = host_files::plan(&w.collection, &hosts, id, &paths, language)?;
        let mut starts = Vec::new();
        for movement in &moves {
            for feed in &movement.feeds {
                if w.collection.draft(feed.id)?.is_none()
                    && !starts.iter().any(|(id, _, _)| *id == feed.id)
                {
                    let row = w.collection.feed(feed.id)?;
                    starts.push((feed.id, row.connector_id, row.path));
                }
            }
        }
        drop(w);
        let mut drafts = std::collections::HashMap::new();
        for (feed, connector, path) in starts {
            drafts.insert(feed, read_draft(&hosts, connector, path));
        }
        // Check each destination before a draft or an unused file changes.
        for movement in &moves {
            host_files::vacant(hosts.get(id)?, &movement.to)?;
        }
        let w = lock_workspace(&shared)?;
        if host_files::plan(&w.collection, &hosts, id, &paths, language)? != moves {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "stale_revision",
                "The file references changed. Read the file list again.",
            ));
        }
        let change_set = if moves.iter().any(|movement| !movement.feeds.is_empty()) {
            let library = library.as_ref().ok_or_else(|| {
                ApiError::new(
                    StatusCode::CONFLICT,
                    "no_library",
                    text::message("error-no-library-folder", &[]),
                )
            })?;
            host_files::draft_moves(&w.collection, &hosts, library, id, &moves, &mut |feed| {
                if w.collection
                    .draft(feed)
                    .map_err(|error| error.to_string())?
                    .is_some()
                {
                    return Ok(());
                }
                match drafts.remove(&feed) {
                    Some(Ok(draft)) => w
                        .collection
                        .save_draft(feed, &draft)
                        .map_err(|error| error.to_string()),
                    Some(Err(error)) => Err(error.coded()),
                    None => Err("The feed draft is not available.".to_owned()),
                }
            })?
        } else {
            None
        };
        let result = move_response(&w, &moves, change_set.as_ref(), language)?;
        let row = w.collection.connector(id)?;
        drop(w);
        let outcome = host_files::move_unused(
            &row,
            hosts.get(id)?,
            check
                .as_deref()
                .map_or(&web as &dyn pipeline::AddressCheck, |value| value),
            &moves,
        );
        let paths = moves
            .iter()
            .filter(|movement| movement.feeds.is_empty())
            .flat_map(|movement| [movement.from.clone(), movement.to.clone()])
            .collect::<Vec<_>>();
        let mut w = lock_workspace(&shared)?;
        pipeline::record_host_blobs(&mut w.collection, hosts.get(id)?, id, Some(&paths))?;
        outcome?;
        Ok(Json(result))
    })
    .await
}

pub(crate) async fn delete(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<Delete>,
) -> ApiResult {
    blocking_unlocked(move || {
        let w = lock_workspace(&shared)?;
        let id = ConnectorId(id);
        let hosts = w.hosts()?;
        host_files::check_delete(&w.collection, &hosts, id, &body.paths, language)?;
        drop(w);
        let host = hosts.get(id)?;
        let mut files = Vec::new();
        for path in &body.paths {
            if let Some(file) = host.stat(path)? {
                files.push((path, file.stamp));
            }
        }
        // A draft can name a file while the lock is free. Check again
        // directly before the deletion, with the file hosts of this time:
        // a link of a feed can change while the lock is free.
        let w = lock_workspace(&shared)?;
        host_files::check_delete(&w.collection, &w.hosts()?, id, &body.paths, language)?;
        drop(w);
        for (path, stamp) in files {
            host.delete(path, &stamp)?;
        }
        let result = host.finish();
        let mut w = lock_workspace(&shared)?;
        pipeline::record_host_blobs(&mut w.collection, host, id, Some(&body.paths))?;
        result?;
        Ok(Json(json!({ "deleted": body.paths })))
    })
    .await
}
