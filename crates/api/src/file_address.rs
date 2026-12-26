//! Routes for one file address change (ADR 0352).
//!
//! Network reads run without the workspace lock. A move changes only
//! the draft operations, and the existing write pipeline sends the file.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use musicindex_language::Language;
use serde::Deserialize;
use studio_core::collection::FeedId;
use studio_core::feed_reads::NetworkFacts;
use studio_core::{file_address, pipeline, text};

use crate::error::ApiError;
use crate::language::RequestLanguage;
use crate::routes::{
    ApiResult, Shared, blocking, blocking_unlocked, diff_after, ensure_draft, ensure_writable_draft,
};

#[derive(Deserialize)]
pub(crate) struct AddressChange {
    old: String,
    new: String,
    /// The operations that the move replaced. Only the undo of the move
    /// gives them.
    #[serde(default)]
    replaced: file_address::Replaced,
}

pub(crate) async fn facts(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<AddressChange>,
) -> ApiResult {
    read_change(shared, FeedId(id), body, false, language).await
}

pub(crate) async fn add(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<AddressChange>,
) -> ApiResult {
    read_change(shared, FeedId(id), body, true, language).await
}

async fn read_change(
    shared: Shared,
    id: FeedId,
    body: AddressChange,
    add: bool,
    language: Language,
) -> ApiResult {
    let old = body.old.clone();
    let new = body.new.clone();
    let (inputs, key, revision, files, index) = blocking(shared.clone(), move |w| {
        if add {
            ensure_writable_draft(w, id)?;
        } else {
            ensure_draft(w, id)?;
        }
        let hosts = w.hosts()?;
        let check = pipeline::check_inputs(&w.collection, &hosts, id)?;
        Ok((
            file_address::inputs(&w.collection, &hosts, &w.library()?, id, &old, &new)?,
            check.base_key,
            check.revision,
            w.file_reader.clone(),
            w.index.clone(),
        ))
    })
    .await?;
    let (facts, net) =
        blocking_unlocked(move || Ok(file_address::read(&inputs, files.0.as_ref(), &index)))
            .await?;
    let result = blocking(shared.clone(), move |w| {
        let hosts = w.hosts()?;
        let check = pipeline::check_inputs(&w.collection, &hosts, id)?;
        if check.base_key != key || check.revision != revision {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "stale_revision",
                "The draft changed. Read it again.",
            ));
        }
        let entry = w
            .check_facts
            .entry(id.0)
            .or_insert_with(|| (key.clone(), NetworkFacts::default()));
        if entry.0 != key {
            *entry = (key, NetworkFacts::default());
        }
        let mut index = net.index;
        if let (Some((guid, facts)), Some((previous_guid, previous))) = (&mut index, &entry.1.index)
            && guid == previous_guid
            && facts.held
            && previous.held
        {
            facts.copies.clone_from(&previous.copies);
        }
        entry.1.index = index;
        if !add {
            return Ok((facts, None));
        }
        let replaced = file_address::add(
            &w.collection,
            &hosts,
            &w.library()?,
            id,
            &body.old,
            &body.new,
        )?
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "file_move_refused",
                text::message("error-file-move-refused", &[]),
            )
        })?;
        Ok((facts, Some(replaced)))
    })
    .await?;
    let (facts, replaced) = result;
    let Some(replaced) = replaced else {
        return Ok(Json(serde_json::json!(facts)));
    };
    let Json(mut diff) = diff_after(shared, id, language, |_| Ok(())).await?;
    diff["replaced"] = serde_json::json!(replaced);
    Ok(Json(diff))
}

pub(crate) async fn remove(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<AddressChange>,
) -> ApiResult {
    let id = FeedId(id);
    diff_after(shared, id, language, move |w| {
        ensure_writable_draft(w, id)?;
        file_address::remove(
            &w.collection,
            &w.hosts()?,
            &w.library()?,
            id,
            &body.old,
            &body.new,
            &body.replaced,
        )?;
        Ok(())
    })
    .await
}
