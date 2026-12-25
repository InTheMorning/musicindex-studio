//! Collection routes for the Inbox (ADR 0356).

use crate::language::RequestLanguage;
use axum::{Json, extract::State, http::StatusCode};
use musicindex_language::Language;
use serde::Deserialize;
use serde_json::json;
use studio_core::{
    collection::{FeedId, PublisherRole},
    inbox::{self, InboxError, LinkKey, UnconfirmedLink},
};

use crate::error::ApiError;
use crate::routes::{ApiResult, Shared, blocking, ensure_writable_draft, to_json};
use crate::workspace::{SignerSlot, Workspace};

impl From<InboxError> for ApiError {
    fn from(error: InboxError) -> Self {
        match error {
            InboxError::Collection(e) => e.into(),
            InboxError::Publisher(e) => e.into(),
            InboxError::Index(e) => e.into(),
            InboxError::Connector(e) => e.into(),
            InboxError::Invalid(message) => {
                Self::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid_link", message)
            }
        }
    }
}

fn response(w: &Workspace, language: Language) -> ApiResult {
    let library = w.library().ok();
    let mut result = inbox::view(&w.collection, library.as_ref(), &w.inbox, language)?;
    result.error.clone_from(&w.inbox_error);
    to_json(result)
}

pub(crate) async fn get(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
) -> ApiResult {
    blocking(shared, move |w| response(w, language)).await
}

pub(crate) async fn refresh(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
) -> ApiResult {
    blocking(shared, move |w| {
        let library = w.library().ok();
        match inbox::refresh(&w.collection, library.as_ref(), &w.index, &w.web) {
            Ok(mut snapshot) => {
                for record in snapshot.unconfirmed.drain(..) {
                    eprintln!("{}", unconfirmed_log_line(&record));
                }
                w.inbox = snapshot;
                w.inbox_error = None;
            }
            Err(InboxError::Index(error)) => w.inbox_error = Some(error.to_string()),
            Err(error) => return Err(error.into()),
        }
        response(w, language)
    })
    .await
}

pub(crate) fn unconfirmed_log_line(record: &UnconfirmedLink) -> String {
    format!(
        "studio: Inbox could not confirm the link for page {:?} and release {:?} at {:?}. {}",
        record.key.page_guid,
        record.key.release_guid,
        record.other_url.as_deref().unwrap_or("Address unavailable"),
        record.cause,
    )
}

pub(crate) async fn decline(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Json(key): Json<LinkKey>,
) -> ApiResult {
    set_declined(shared, key, true, language).await
}

pub(crate) async fn show_again(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Json(key): Json<LinkKey>,
) -> ApiResult {
    set_declined(shared, key, false, language).await
}

async fn set_declined(
    shared: Shared,
    key: LinkKey,
    declined: bool,
    language: Language,
) -> ApiResult {
    blocking(shared, move |w| {
        inbox::decline(&w.collection, &key, declined)?;
        response(w, language)
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct KeepGuidBody {
    feed_id: i64,
    guid: String,
    held_address: String,
    keep: bool,
}

pub(crate) async fn keep_guid(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Json(body): Json<KeepGuidBody>,
) -> ApiResult {
    blocking(shared, move |w| {
        inbox::keep_guid(
            &w.collection,
            &w.inbox,
            FeedId(body.feed_id),
            &body.guid,
            &body.held_address,
            body.keep,
        )?;
        response(w, language)
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct AcceptBody {
    links: Vec<AcceptedLink>,
}

#[derive(Deserialize)]
struct AcceptedLink {
    key: LinkKey,
    roles: Vec<String>,
}

pub(crate) async fn accept(
    State(shared): State<Shared>,
    Json(body): Json<AcceptBody>,
) -> ApiResult {
    blocking(shared, move |w| {
        let accepted = body
            .links
            .into_iter()
            .map(|link| {
                let roles = link
                    .roles
                    .iter()
                    .map(|role| PublisherRole::parse(role))
                    .collect::<Option<Vec<_>>>()
                    .ok_or_else(|| {
                        ApiError::new(
                            StatusCode::UNPROCESSABLE_ENTITY,
                            "invalid_link",
                            "The link has an unknown role.",
                        )
                    })?;
                Ok(inbox::Acceptance {
                    key: link.key,
                    roles,
                })
            })
            .collect::<Result<Vec<_>, ApiError>>()?;
        let library = w.library().ok();
        // This view selects links. The user does not see its words.
        let current = inbox::view(&w.collection, library.as_ref(), &w.inbox, Language::En)?;
        let offered: Option<Vec<_>> = accepted
            .iter()
            .map(|choice| {
                current
                    .to_confirm
                    .iter()
                    .find(|link| link.key == choice.key && link.can_accept)
                    .map(inbox::WaitingLink::feed_id)
            })
            .collect();
        // When the Inbox does not offer one link now, no draft starts. The
        // core then refuses the batch.
        for id in offered.into_iter().flatten() {
            ensure_writable_draft(w, id)?;
        }
        let changed = inbox::accept(&w.collection, library.as_ref(), &w.inbox, &w.web, &accepted)?;
        Ok(Json(
            json!({ "feed_ids": changed.iter().map(|id| id.0).collect::<Vec<_>>() }),
        ))
    })
    .await
}

pub(crate) async fn contact(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
    Json(key): Json<LinkKey>,
) -> ApiResult {
    blocking(shared, move |w| {
        let library = w.library().ok();
        let context = contact_context(w, library.as_ref());
        to_json(inbox::contact(&context, &key, language)?)
    })
    .await
}

fn contact_context<'a>(
    w: &'a Workspace,
    library: Option<&'a studio_core::library::Library>,
) -> inbox::ContactContext<'a> {
    let signer = match &w.signer {
        SignerSlot::Connected(signer) => Some(signer.as_ref()),
        _ => None,
    };
    let context = inbox::ContactContext::new(&w.collection, &w.web, &w.index)
        .library(library)
        .vault(w.vault.as_ref())
        .signer(signer)
        .policy(&w.net_policy);
    #[cfg(test)]
    let context = context.lookup_relays(&w.lookup_relays);
    context
}

pub(crate) async fn send(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Json(key): Json<LinkKey>,
) -> ApiResult {
    blocking(shared, move |w| {
        let library = w.library().ok();
        inbox::send(&contact_context(w, library.as_ref()), &key)?;
        w.touch_vault();
        response(w, language)
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct RequestedBody {
    key: LinkKey,
    way: String,
}

pub(crate) async fn requested(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Json(body): Json<RequestedBody>,
) -> ApiResult {
    blocking(shared, move |w| {
        if !matches!(body.way.as_str(), "email" | "website") {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_link",
                "Select Email or Website.",
            ));
        }
        inbox::requested(&w.collection, &body.key, &body.way)?;
        response(w, language)
    })
    .await
}
