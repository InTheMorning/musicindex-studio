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
use std::{collections::BTreeMap, sync::Arc};
use studio_core::collection::{Collection, ConnectorId, ConnectorRow, DraftRow};
use studio_core::host_files::replacement::{self, Prepared, Replacement, ReplacementFeed};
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

#[derive(Deserialize)]
pub(crate) struct ReplaceFile {
    #[serde(flatten)]
    confirmation: host_files::replacement::Confirmation,
    plan_time: Option<u64>,
    #[serde(default)]
    signed_events: Vec<serde_json::Value>,
}

impl ReplaceFile {
    fn signing(&self, now: u64) -> Result<studio_core::nostr_events::Signing, ApiError> {
        if let Some(time) = self.plan_time
            && (time > now || !pipeline::signing_time_is_current(time, now))
        {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "plan_expired",
                text::message("error-host-replacement-changed", &[]),
            ));
        }
        Ok(studio_core::nostr_events::Signing {
            plan_time: self.plan_time,
            signed: self
                .signed_events
                .iter()
                .map(|event| {
                    pipeline::signed_event_from_json(&event.to_string()).map_err(|_| {
                        ApiError::new(
                            StatusCode::UNPROCESSABLE_ENTITY,
                            "invalid_event",
                            text::message("error-host-replacement-event", &[]),
                        )
                    })
                })
                .collect::<Result<_, _>>()?,
        })
    }
}

fn replacement_view(
    mut result: serde_json::Value,
    replacement: &host_files::replacement::Replacement,
    host: &dyn studio_core::connector::Connector,
    id: ConnectorId,
    now: u64,
) -> ApiResult {
    let events = replacement
        .events(host, now)?
        .into_iter()
        .filter(|planned| planned.user_signs)
        .map(|planned| {
            let event = pipeline::DiffEvent {
                connector_id: id,
                user_signs: planned.user_signs,
                event: planned.event,
            };
            json!({ "user_signs": event.user_signs, "event": event.to_json() })
        })
        .collect::<Vec<_>>();
    if !events.is_empty() {
        result["plan_time"] = json!(now);
        result["events"] = json!(events);
    }
    Ok(Json(result))
}

fn stale_replacement() -> ApiError {
    ApiError::new(
        StatusCode::CONFLICT,
        "stale_revision",
        text::message("error-host-replacement-changed", &[]),
    )
}

fn check_replacement_host(collection: &Collection, host: &ConnectorRow) -> Result<(), ApiError> {
    let current = collection.connector(host.id)?;
    if host.kind != current.kind
        || host.config != current.config
        || host.secret_ref != current.secret_ref
    {
        return Err(stale_replacement());
    }
    Ok(())
}

#[derive(PartialEq, Eq)]
struct DraftSource {
    host: ConnectorRow,
    path: String,
    version: Option<studio_core::connector::Version>,
}

fn replacement_draft_sources(
    collection: &Collection,
    feeds: &[ReplacementFeed],
) -> Result<BTreeMap<i64, DraftSource>, ApiError> {
    let mut sources = BTreeMap::new();
    for feed in feeds.iter().filter(|feed| feed.writable) {
        let row = collection.feed(feed.feed.id)?;
        if collection.draft(row.id)?.is_none()
            && let (Some(host), Some(path)) = (row.connector_id, row.path)
        {
            sources.insert(
                row.id.0,
                DraftSource {
                    host: collection.connector(host)?,
                    path,
                    version: row.last_version,
                },
            );
        }
    }
    Ok(sources)
}

fn check_replacement_events(
    replacement: &host_files::replacement::Replacement,
    host: &dyn studio_core::connector::Connector,
    signing: &studio_core::nostr_events::Signing,
    now: u64,
) -> Result<(), ApiError> {
    let events = replacement.events(host, signing.plan_time.unwrap_or(now))?;
    for planned in events.into_iter().filter(|planned| planned.user_signs) {
        let key = planned.event.pubkey;
        studio_core::nostr_events::sign(planned.event, None, signing, &key)?;
    }
    Ok(())
}

fn finish_replacement(
    shared: &Shared,
    row: &ConnectorRow,
    replacement: &Replacement,
    prepared: Prepared,
    listed: &studio_core::connector::ListedFile,
    upload: &str,
    language: Language,
) -> ApiResult {
    let id = row.id;
    let mut reads = BTreeMap::new();
    for round in 0..=3 {
        let w = lock_workspace(shared)?;
        check_replacement_host(&w.collection, row)?;
        let hosts = w.hosts()?;
        let feeds = replacement.feeds(&w.collection, &hosts, id, language)?;
        let mut sources = replacement_draft_sources(&w.collection, &feeds)?;
        reads.retain(|feed, (source, _)| {
            if sources.get(feed) == Some(source) {
                sources.remove(feed);
                true
            } else {
                false
            }
        });
        if sources.is_empty() {
            let drafts = reads
                .into_iter()
                .map(|(feed, (_, draft))| Ok((feed, draft?)))
                .collect::<Result<_, ApiError>>()?;
            let drafts = replacement.prepare_drafts(&w.collection, &hosts, id, &feeds, drafts)?;
            for file in prepared.finish(&w.collection, id, replacement, listed, drafts)? {
                w.downloads.stop_file(&w, file);
            }
            let mut changed = Vec::new();
            for feed in feeds.into_iter().filter(|feed| feed.writable) {
                if w.collection
                    .draft(feed.feed.id)?
                    .is_some_and(|draft| draft.draft_xml != draft.base_xml)
                {
                    changed.push(feed.feed);
                }
            }
            // Keep the upload row until Studio removes the staged file.
            std::fs::remove_file(crate::uploads::part_path(&w.incoming_dir, upload))
                .map_err(|_| replacement::incomplete())?;
            w.collection.remove_upload(upload)?;
            w.work().end_upload(upload);
            return Ok(Json(json!({ "path": listed.path, "feeds": changed })));
        }
        if round == 3 {
            break;
        }
        drop(w);
        for (feed, source) in sources {
            let draft = read_draft(&hosts, Some(source.host.id), Some(source.path.clone()));
            reads.insert(feed, (source, draft));
        }
    }
    Err(replacement::incomplete().into())
}

pub(crate) async fn replace(
    shared: Shared,
    upload: studio_core::collection::UploadRow,
    body: Option<ReplaceFile>,
    language: Language,
) -> ApiResult {
    use studio_core::collection::UploadTarget;

    blocking_unlocked(move || {
        let UploadTarget::Host {
            connector: id,
            path,
        } = upload.target
        else {
            unreachable!();
        };
        let gate = Arc::clone(&lock_workspace(&shared)?.replacement_gate);
        let _serial = gate
            .lock()
            .map_err(|_| ApiError::internal(text::message("error-host-replacement-lock", &[])))?;
        let w = lock_workspace(&shared)?;
        w.collection.upload(&upload.id)?;
        let row = w.collection.connector(id)?;
        host_files::require(host_files::actions(&row.kind).replace)?;
        let now = w.now_secs();
        let signing = body
            .as_ref()
            .map(|body| body.signing(now))
            .transpose()?
            .unwrap_or_default();
        let hosts = w.hosts_with(signing.clone())?;
        let staged = crate::uploads::part_path(&w.incoming_dir, &upload.id);
        drop(w);
        let host = hosts.get(id)?;
        let mut replacement = Replacement::read(host, path.clone(), staged.clone(), &upload.name)?;
        let w = lock_workspace(&shared)?;
        let feeds = replacement.feeds(&w.collection, &hosts, id, language)?;
        let Some(ReplaceFile { confirmation, .. }) = body else {
            let plan = replacement.plan(&w.collection, &hosts, id, feeds, language)?;
            let Json(result) = crate::routes::to_json(plan)?;
            drop(w);
            return replacement_view(result, &replacement, host, id, now);
        };
        confirmation.check(replacement.stamp(), &feeds)?;
        let plan = replacement.plan(&w.collection, &hosts, id, feeds, language)?;
        let starts = replacement_draft_sources(&w.collection, &plan.feeds)?;
        let library = w.library().ok();
        let _write = w.work().write();
        drop(w);
        let prepared = replacement.prepare(&hosts, id, library.as_ref(), &plan)?;
        let feeds = plan.feeds;
        let mut drafts = BTreeMap::new();
        for (feed, source) in &starts {
            drafts.insert(
                *feed,
                read_draft(&hosts, Some(source.host.id), Some(source.path.clone()))?,
            );
        }

        // Read the version again after the draft reads.
        replacement = Replacement::read(host, path.clone(), staged, &upload.name)?;
        check_replacement_events(&replacement, host, &signing, now)?;
        let w = lock_workspace(&shared)?;
        w.collection.upload(&upload.id)?;
        let current_hosts = w.hosts()?;
        let current = replacement.feeds(&w.collection, &current_hosts, id, language)?;
        confirmation.check(replacement.stamp(), &current)?;
        if current != feeds {
            return Err(stale_replacement());
        }
        check_replacement_host(&w.collection, &row)?;
        for (feed, source) in replacement_draft_sources(&w.collection, &current)? {
            if starts.get(&feed) != Some(&source) {
                return Err(stale_replacement());
            }
        }
        let plan = replacement.plan(&w.collection, &current_hosts, id, current, language)?;
        replacement.prepare_drafts(&w.collection, &current_hosts, id, &plan.feeds, drafts)?;
        prepared.keep_library_paths(&w.collection, id, &plan, &path)?;
        drop(w);
        let listed = replacement.write(host)?;
        finish_replacement(
            &shared,
            &row,
            &replacement,
            prepared,
            &listed,
            &upload.id,
            language,
        )
        .map_err(|_| replacement::incomplete().into())
    })
    .await
}
