//! The routes of the retire and of the delete of a feed (ADR 0131). The
//! retire changes the draft only. The delete draft and the restore draft
//! write nothing on a host. The write is the usual write route with the ID of
//! the diff that the user approved (ADR 0007).
//!
//! Two routes send a request to the index (ADR 0200 item 7). Each reads with
//! no lock of the workspace (ADR 0015).

use crate::language::RequestLanguage;
use axum::Json;
use axum::extract::{Path, State};
use musicindex_language::Language;
use serde::Deserialize;
use serde_json::json;
use studio_core::collection::FeedId;
use studio_core::feed_delete;
use studio_core::feed_retire;

use crate::routes::{ApiResult, Shared, blocking, blocking_unlocked, diff_after, draft_json};
use crate::routes::{ensure_writable_draft, writer_check};

/// Read the index for the facts of a feed (ADR 0228 items 20 to 22).
fn read_removal(
    facts: &feed_retire::RetireFacts,
    index: &dyn studio_core::feed_reads::IndexReads,
) -> feed_retire::IndexRemoval {
    feed_retire::read_removal(
        facts.guid.as_deref(),
        facts.public_address.as_deref(),
        facts.last_move.as_ref(),
        index,
    )
}

/// The state of the three steps of a retire. The route reads the index one
/// time. The page calls it when it opens and at **Check Again** (ADR 0131
/// item 6). The route starts no draft.
pub(crate) async fn retire_state(State(shared): State<Shared>, Path(id): Path<i64>) -> ApiResult {
    let (facts, index) = blocking(shared, move |w| {
        let id = FeedId(id);
        let library = w.library()?;
        let facts = feed_retire::retire_facts(&w.collection, &library, id)?;
        Ok((facts, w.index.clone()))
    })
    .await?;
    let read_facts = facts.clone();
    let removal = blocking_unlocked(move || Ok(read_removal(&read_facts, &index))).await?;
    Ok(Json(json!(feed_retire::retire_state(&facts, removal))))
}

/// Set "Hide from apps" in the draft (ADR 0131 item 5). The answer is the
/// draft.
pub(crate) async fn retire_on(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    set_retire(shared, id, true, language).await
}

/// Clear "Hide from apps" in the draft (ADR 0131 item 8). The answer is the
/// draft.
pub(crate) async fn retire_off(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    set_retire(shared, id, false, language).await
}

async fn set_retire(shared: Shared, id: i64, on: bool, language: Language) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        ensure_writable_draft(w, id)?;
        feed_retire::set_retire(&w.collection, id, on)?;
        draft_json(w, id, language)
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct SentDelete {
    /// The check box of ADR 0131 item 11. Off when the request omits it.
    #[serde(default)]
    with_files: bool,
    /// The selected file IDs of ADR 0300 item 21.
    #[serde(default)]
    files: Option<Vec<String>>,
}

/// Start the delete draft and give its diff, its files and the names of
/// the final sheet (ADR 0131 items 10, 11 and 13). The route writes nothing
/// on a host.
pub(crate) async fn delete_draft(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<SentDelete>,
) -> ApiResult {
    let id = FeedId(id);
    let (facts, index) = blocking(shared.clone(), move |w| {
        let library = w.library()?;
        let facts = feed_retire::retire_facts(&w.collection, &library, id)?;
        Ok((facts, w.index.clone()))
    })
    .await?;
    let removal = blocking_unlocked(move || Ok(read_removal(&facts, &index))).await?;
    feed_retire::ensure_index_removed(&removal)?;
    let selected_files = body.files.clone();
    let manual_selection = selected_files.clone();
    let manual = blocking(shared.clone(), move |w| {
        let row = w.collection.feed(id)?;
        let is_manual = row.connector_id
            .and_then(|connector| w.collection.connector(connector).ok())
            .is_some_and(|connector| connector.kind == "manual");
        if !is_manual { return Ok(None); }
        let hosts = w.hosts()?;
        let addresses = studio_core::manual_upload::delete_addresses_with_selection(
            &w.collection, &hosts, id, body.with_files, manual_selection.as_deref(),
        ).map_err(file_selection_error)?;
        let names = feed_retire::delete_names(&w.collection, &w.library()?, id, language)?;
        Ok(Some(json!({
            "manual": true,
            "names": names,
            "summary": {
                "deletes": addresses.iter().map(|address| json!({ "path": address })).collect::<Vec<_>>(),
                "candidates": addresses.iter().skip(1).map(|address| json!({ "id": format!("{}:{}", row.connector_id.map_or(0, |connector| connector.0), address), "type": "other", "size": 0, "path": address })).collect::<Vec<_>>(),
                "stays": []
            },
        })))
    }).await?;
    if let Some(answer) = manual {
        return Ok(Json(answer));
    }
    let (summary, names, operations) = blocking(shared.clone(), move |w| {
        writer_check(w, id)?;
        let hosts = w.hosts()?;
        let library = w.library()?;
        let started = feed_delete::start_delete_draft_with_selection(
            &w.collection,
            &hosts,
            &library,
            id,
            body.with_files,
            selected_files.as_deref(),
            language,
        )
        .map_err(|error| {
            if error.to_string().starts_with("ADR 0300 item 21:") {
                crate::error::ApiError::new(
                    axum::http::StatusCode::BAD_REQUEST,
                    "invalid_file_selection",
                    error.to_string(),
                )
            } else {
                error.into()
            }
        })?;
        let names = feed_retire::delete_names(&w.collection, &library, id, language)?;
        Ok((started.summary, names, w.collection.draft_operations(id)?))
    })
    .await?;
    let mut answer = diff_after(shared.clone(), id, language, |_| Ok(()))
        .await?
        .0;
    // A second request can select different files during the read of the time.
    let same = blocking(shared, move |w| {
        Ok(w.collection.draft_operations(id)? == operations)
    })
    .await?;
    if !same {
        return Err(crate::error::ApiError::new(
            axum::http::StatusCode::CONFLICT,
            "diff_not_approved",
            "The files of this deletion changed. Examine them again.",
        ));
    }
    answer["summary"] = json!(summary);
    answer["names"] = json!(names);
    Ok(Json(answer))
}

#[derive(Deserialize)]
pub(crate) struct ManualDeleteConfirm {
    #[serde(default)]
    with_files: bool,
    /// The selected file IDs of ADR 0300 item 21.
    #[serde(default)]
    files: Option<Vec<String>>,
}

/// Check manual-host addresses after the user confirms a hand delete.
pub(crate) async fn confirm_manual_delete(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<ManualDeleteConfirm>,
) -> ApiResult {
    blocking(shared, move |w| {
        let hosts = w.hosts()?;
        let still_answers = studio_core::manual_upload::check_deleted_with_selection(
            &mut w.collection,
            &hosts,
            &w.web,
            FeedId(id),
            body.with_files,
            body.files.as_deref(),
        )
        .map_err(file_selection_error)?;
        let feed = w.collection.feed(FeedId(id))?;
        Ok(Json(
            json!({ "still_answers": still_answers, "done": feed.host_deleted }),
        ))
    })
    .await
}

fn file_selection_error(error: studio_core::pipeline::PipelineError) -> crate::error::ApiError {
    if error.to_string().starts_with("ADR 0300 item 21:") {
        crate::error::ApiError::new(
            axum::http::StatusCode::BAD_REQUEST,
            "invalid_file_selection",
            error.to_string(),
        )
    } else {
        error.into()
    }
}

/// Start the draft that brings the deleted file back to its address (ADR
/// 0131 item 14). The answer is its diff.
pub(crate) async fn restore_draft(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    let id = FeedId(id);
    diff_after(shared, id, language, move |w| {
        let hosts = w.hosts()?;
        feed_delete::start_restore_draft(&w.collection, &hosts, id)?;
        Ok(())
    })
    .await
}
