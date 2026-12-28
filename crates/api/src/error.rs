//! API errors as JSON.

use std::sync::Arc;

use axum::Json;
use axum::body::Body;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::CONTENT_LENGTH;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use musicindex_language::Language;
use serde_json::json;
use studio_core::address::AddressError;
use studio_core::collection::{CollectionError, CollectionErrorKind};
use studio_core::connector::{ConnectorError, ConnectorErrorKind};
use studio_core::download::{DownloadError, DownloadErrorKind};
use studio_core::folder_scan::ScanError;
use studio_core::inventory::{InventoryError, InventoryErrorKind};
use studio_core::media::{MediaError, MediaErrorKind};
use studio_core::migrate::MigrateError;
use studio_core::pipeline::{PipelineError, PipelineErrorKind};
use studio_core::publisher::{PublisherError, PublisherErrorKind};
use studio_core::text::{self, Message};
use studio_core::vault::{VaultError, VaultErrorKind};

use crate::language::RequestLanguage;

/// An error that the API sends as `{"error": {"code", "message", "text"}}`.
///
/// `message` is English, for "Details" in the UI and for the logs. `text` is
/// the sentence that the UI shows, in the language of the request. An error
/// whose message is only a cause has no `text` (musicindex ADR 0162 R-LANG-7).
///
/// The message never contains a secret.
#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    code: &'static str,
    message: Message,
    /// Typed data for the client, such as the hops of a refused move link.
    details: Option<serde_json::Value>,
}

impl ApiError {
    /// The HTTP status of the error, for the tests.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn status(&self) -> StatusCode {
        self.status
    }

    pub(crate) fn new(status: StatusCode, code: &'static str, message: impl Into<Message>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
            details: None,
        }
    }

    /// Add typed data to the error body, under `error.details`.
    #[must_use]
    pub(crate) fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }

    /// The error as the `/app/v1/` routes give it. A live value that the
    /// core refuses is 400 `live_value_invalid` (ADR 0110 item 26). The
    /// page of the user keeps 422 `invalid_live_value`.
    #[must_use]
    pub(crate) fn for_app(mut self) -> Self {
        if self.code == "invalid_live_value" {
            self.status = StatusCode::BAD_REQUEST;
            self.code = "live_value_invalid";
        }
        if self.code == "bad_live_item" {
            self.code = "live_item_invalid";
        }
        if self.code == "grant_ended" {
            self.code = "no_grant";
            self.status = StatusCode::NOT_FOUND;
        }
        if self.code == "vault_locked" {
            return Self::grant_vault_incomplete();
        }
        self
    }

    /// The code of the error, such as `wrong_key`.
    #[must_use]
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// The code and the message as one text, for a record in a collection.
    pub(crate) fn coded(&self) -> String {
        format!("{}: {}", self.code, self.message)
    }

    /// The error as a part of a different answer, such as a warning.
    pub(crate) fn body(&self, language: Language) -> serde_json::Value {
        let mut body = json!({ "code": self.code, "message": self.message.as_str() });
        if let Some(text) = self.message.shown(language) {
            body["text"] = text.into();
        }
        if let Some(details) = &self.details {
            body["details"] = details.clone();
        }
        body
    }

    pub(crate) fn grant_vault_incomplete() -> Self {
        Self::new(
            StatusCode::LOCKED,
            "grant_vault_incomplete",
            "open the vault in Studio one time",
        )
    }

    pub(crate) fn grant_key_stale() -> Self {
        Self::new(
            StatusCode::CONFLICT,
            "grant_key_stale",
            "get the grant wrapper again",
        )
    }

    pub(crate) fn vault_locked() -> Self {
        Self::new(StatusCode::LOCKED, "vault_locked", "unlock the vault first")
    }

    /// 401: the last unlock is older than 5 minutes (ADR 0106 item 2).
    pub(crate) fn unlock_required() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "unlock_required",
            "unlock the vault again to change how you sign in",
        )
    }

    pub(crate) fn vault_required() -> Self {
        Self::new(
            StatusCode::NOT_FOUND,
            "vault_required",
            "make the vault first: this step keeps a secret",
        )
    }

    pub(crate) fn internal(message: impl Into<Message>) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "internal", message)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = json!({ "error": self.body(Language::En) });
        let mut response = (self.status, Json(body)).into_response();
        response.extensions_mut().insert(SentError(Arc::new(self)));
        response
    }
}

/// The error of a response, for [`errors_in_language`].
#[derive(Clone)]
struct SentError(Arc<ApiError>);

/// Give the `text` of each [`ApiError`] in the language of the request.
///
/// `into_response` does not get the request, so each router has this layer.
pub async fn errors_in_language(
    RequestLanguage(language): RequestLanguage,
    request: Request,
    next: Next,
) -> Response {
    let mut response = next.run(request).await;
    let Some(SentError(error)) = response.extensions_mut().remove::<SentError>() else {
        return response;
    };
    if language != Language::En {
        let body = json!({ "error": error.body(language) });
        response.headers_mut().remove(CONTENT_LENGTH);
        *response.body_mut() = Body::from(body.to_string());
    }
    response
}

impl From<CollectionError> for ApiError {
    fn from(error: CollectionError) -> Self {
        if let Some(id) = error.change_set_id() {
            return Self::new(
                StatusCode::CONFLICT,
                "person_feed_in_changes",
                error.message(),
            )
            .with_details(json!({ "change_set_id": id }));
        }
        let (status, code) = match error.kind() {
            CollectionErrorKind::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            CollectionErrorKind::InUse => (StatusCode::CONFLICT, "in_use"),
            // ADR 0207: a saved recipient needs an address.
            CollectionErrorKind::Invalid => (StatusCode::UNPROCESSABLE_ENTITY, "invalid_recipient"),
            // ADR 0203: a link is in a different person already.
            CollectionErrorKind::Conflict => (StatusCode::CONFLICT, "link_in_other_person"),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, "collection"),
        };
        Self::new(status, code, error.message())
    }
}

impl From<VaultError> for ApiError {
    fn from(error: VaultError) -> Self {
        let (status, code) = match error.kind() {
            VaultErrorKind::PassphraseTooShort => {
                (StatusCode::UNPROCESSABLE_ENTITY, "passphrase_too_short")
            }
            VaultErrorKind::PassphraseTooWeak => {
                (StatusCode::UNPROCESSABLE_ENTITY, "passphrase_too_weak")
            }
            VaultErrorKind::WrongKey => (StatusCode::UNPROCESSABLE_ENTITY, "wrong_key"),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, "vault"),
        };
        Self::new(status, code, error.to_string())
    }
}

impl From<ConnectorError> for ApiError {
    fn from(error: ConnectorError) -> Self {
        let (status, code) = match error.kind() {
            ConnectorErrorKind::Conflict => (StatusCode::CONFLICT, "conflict"),
            ConnectorErrorKind::HostPathHasOtherFile => {
                (StatusCode::CONFLICT, "host_path_has_other_file")
            }
            ConnectorErrorKind::HostPathOfFeed => (StatusCode::CONFLICT, "host_path_of_feed"),
            ConnectorErrorKind::InvalidPath => (StatusCode::UNPROCESSABLE_ENTITY, "invalid_path"),
            ConnectorErrorKind::InvalidConfig => {
                (StatusCode::UNPROCESSABLE_ENTITY, "invalid_config")
            }
            ConnectorErrorKind::Unauthorized => (StatusCode::BAD_GATEWAY, "host_unauthorized"),
            ConnectorErrorKind::PermissionDenied => {
                (StatusCode::BAD_GATEWAY, "host_permission_denied")
            }
            ConnectorErrorKind::VaultLocked => (StatusCode::LOCKED, "vault_locked"),
            ConnectorErrorKind::HostKeyMissing => (StatusCode::CONFLICT, "host_key_missing"),
            ConnectorErrorKind::Unavailable => {
                (StatusCode::SERVICE_UNAVAILABLE, "host_unavailable")
            }
            // ADR 0057 item 6: the network policy refused the host.
            ConnectorErrorKind::NotPublic => {
                (StatusCode::UNPROCESSABLE_ENTITY, "address_not_public")
            }
            // ADR 0046 item 5: the provider test refused the host.
            ConnectorErrorKind::NoConditions => (StatusCode::UNPROCESSABLE_ENTITY, "no_conditions"),
            // ADR 0050 item 12: the user did not sign a planned event.
            ConnectorErrorKind::SignatureMissing => (StatusCode::CONFLICT, "signature_required"),
            // ADR 0360 item 16: the message names the address and the status.
            ConnectorErrorKind::PublicAddressStatus => {
                (StatusCode::BAD_GATEWAY, "public_address_status")
            }
            _ => (StatusCode::BAD_GATEWAY, "connector"),
        };
        let answer = Self::new(status, code, error.message());
        match error.field() {
            Some(field) => answer.with_details(serde_json::json!({ "field": field })),
            None => answer,
        }
    }
}

impl From<InventoryError> for ApiError {
    fn from(error: InventoryError) -> Self {
        let (status, code) = match error.kind() {
            // ADR 0017: the host needs the vault, and the vault is locked.
            InventoryErrorKind::VaultLocked => (StatusCode::LOCKED, "vault_locked"),
            InventoryErrorKind::HostKeyMissing => (StatusCode::CONFLICT, "host_key_missing"),
            InventoryErrorKind::UnknownHost | InventoryErrorKind::NoHost => {
                (StatusCode::UNPROCESSABLE_ENTITY, "unknown_host")
            }
            _ => (StatusCode::BAD_GATEWAY, "inventory"),
        };
        Self::new(status, code, error.message())
    }
}

impl From<MigrateError> for ApiError {
    fn from(error: MigrateError) -> Self {
        Self::internal(error.to_string())
    }
}

impl From<PipelineError> for ApiError {
    fn from(error: PipelineError) -> Self {
        // ADR 0126 item 10: the refusal gives the condition and each hop.
        if let Some(refusal) = error.bad_move_link() {
            let details = serde_json::to_value(refusal).unwrap_or_default();
            return Self::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "bad_move_link",
                error.message(),
            )
            .with_details(details);
        }
        // ADR 0178 item 4: the refusal gives the path, the host, the title
        // and the GUID of the file.
        if let Some(file) = error.existing_file() {
            let details = serde_json::to_value(file).unwrap_or_default();
            return Self::new(StatusCode::CONFLICT, "file_exists", error.message())
                .with_details(details);
        }
        // ADR 0245 item 4: the message gives the places in words, and the
        // details give each model path.
        if error.kind() == PipelineErrorKind::BadAddress {
            return Self::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "bad_address",
                error.message(),
            )
            .with_details(serde_json::json!({ "fields": error.bad_fields() }));
        }
        if error.kind() == PipelineErrorKind::InChangeSet {
            return Self::new(StatusCode::CONFLICT, "in_change_set", error.message())
                .with_details(json!({ "feeds": error.blocked_feeds() }));
        }
        if matches!(
            error.kind(),
            PipelineErrorKind::FileInUse | PipelineErrorKind::FeedFileMoveRefused
        ) || (error.kind() == PipelineErrorKind::Conflict && !error.file_users().is_empty())
        {
            let (status, code) = pipeline_status(error.kind());
            return Self::new(status, code, error.message())
                .with_details(json!({ "feeds": error.file_users() }));
        }
        let (status, code) = pipeline_status(error.kind());
        let mut api_error = Self::new(status, code, error.message());
        if let Some(field) = error.live_field() {
            api_error.details = Some(json!({"field": field}));
        }
        if let Some((draft_started, file_changed)) = error.conflict_times() {
            api_error.details = Some(json!({
                "draft_started": draft_started,
                "file_changed": file_changed,
            }));
        }
        api_error
    }
}

fn pipeline_status(kind: PipelineErrorKind) -> (StatusCode, &'static str) {
    match kind {
        PipelineErrorKind::FileActionUnsupported => {
            (StatusCode::UNPROCESSABLE_ENTITY, "file_action_unsupported")
        }
        PipelineErrorKind::FileInUse => (StatusCode::CONFLICT, "file_in_use"),
        PipelineErrorKind::FeedFileMoveRefused => (StatusCode::CONFLICT, "feed_file_move_refused"),
        PipelineErrorKind::ReadOnly => (StatusCode::CONFLICT, "read_only"),
        PipelineErrorKind::NotFound => (StatusCode::NOT_FOUND, "not_found"),
        PipelineErrorKind::FeedFileMissing => (StatusCode::NOT_FOUND, "feed_file_missing"),
        PipelineErrorKind::Network => (StatusCode::BAD_GATEWAY, "network"),
        PipelineErrorKind::NoDraft => (StatusCode::CONFLICT, "no_draft"),
        PipelineErrorKind::GuidChangeUnconfirmed => {
            (StatusCode::CONFLICT, "guid_change_unconfirmed")
        }
        PipelineErrorKind::GuidChangeRefused => (StatusCode::CONFLICT, "guid_change_refused"),
        PipelineErrorKind::DiffNotApproved => (StatusCode::CONFLICT, "diff_not_approved"),
        PipelineErrorKind::StaleRevision => (StatusCode::CONFLICT, "stale_revision"),
        PipelineErrorKind::PersonFeedSheetChanged => {
            (StatusCode::CONFLICT, "person_feed_sheet_changed")
        }
        PipelineErrorKind::PersonFeedNotWritten => {
            (StatusCode::CONFLICT, "person_feed_not_written")
        }
        PipelineErrorKind::BadAddress => (StatusCode::UNPROCESSABLE_ENTITY, "bad_address"),
        PipelineErrorKind::BadKey => (StatusCode::UNPROCESSABLE_ENTITY, "bad_key"),
        PipelineErrorKind::BadLiveItem => (StatusCode::UNPROCESSABLE_ENTITY, "bad_live_item"),
        PipelineErrorKind::InvalidLiveValue => {
            (StatusCode::UNPROCESSABLE_ENTITY, "invalid_live_value")
        }
        PipelineErrorKind::InvalidModel => (StatusCode::UNPROCESSABLE_ENTITY, "invalid_model"),
        PipelineErrorKind::FolderCopyNotUploaded => {
            (StatusCode::CONFLICT, "folder_copy_not_uploaded")
        }
        PipelineErrorKind::FolderNotRead => (StatusCode::CONFLICT, "folder_not_read"),
        PipelineErrorKind::Conflict => (StatusCode::CONFLICT, "conflict"),
        PipelineErrorKind::HostPathHasOtherFile => {
            (StatusCode::CONFLICT, "host_path_has_other_file")
        }
        PipelineErrorKind::HostPathOfFeed => (StatusCode::CONFLICT, "host_path_of_feed"),
        PipelineErrorKind::IndexHoldsFeed => (StatusCode::CONFLICT, "index_holds_feed"),
        PipelineErrorKind::InvalidFeed => (StatusCode::UNPROCESSABLE_ENTITY, "invalid_feed"),
        PipelineErrorKind::InvalidPath => (StatusCode::UNPROCESSABLE_ENTITY, "invalid_path"),
        PipelineErrorKind::NoPublicAddress => {
            (StatusCode::UNPROCESSABLE_ENTITY, "no_public_address")
        }
        PipelineErrorKind::FileExists => (StatusCode::CONFLICT, "file_exists"),
        // A feed with no release folder cannot take an import, the
        // same as a workspace with no library folder (ADR 0036
        // item 1 and item 5).
        PipelineErrorKind::NoFolder => (StatusCode::CONFLICT, "no_library"),
        PipelineErrorKind::NotReachable => (StatusCode::BAD_GATEWAY, "not_reachable"),
        PipelineErrorKind::PublicAddressStatus => {
            (StatusCode::BAD_GATEWAY, "public_address_status")
        }
        PipelineErrorKind::NotVerified => (StatusCode::BAD_GATEWAY, "write_not_verified"),
        PipelineErrorKind::ReplacementIncomplete => {
            (StatusCode::BAD_GATEWAY, "replacement_incomplete")
        }
        PipelineErrorKind::VaultLocked => (StatusCode::LOCKED, "vault_locked"),
        PipelineErrorKind::HostKeyMissing => (StatusCode::CONFLICT, "host_key_missing"),
        // ADR 0204 item 12: a copy waits for the download of its file.
        PipelineErrorKind::WaitingForDownload => (StatusCode::CONFLICT, "waiting_for_download"),
        // ADR 0105 item 10: a pending file that Studio removed.
        PipelineErrorKind::FileMissing => (StatusCode::CONFLICT, "file_missing"),
        // ADR 0050 item 12: the signed events for the planned events.
        PipelineErrorKind::SignatureMissing => (StatusCode::CONFLICT, "signature_required"),
        PipelineErrorKind::SignatureInvalid => {
            (StatusCode::UNPROCESSABLE_ENTITY, "signature_invalid")
        }
        PipelineErrorKind::PlanExpired => (StatusCode::CONFLICT, "plan_expired"),
        // ADR 0303 items 48 to 51: the refusals of a granted write.
        PipelineErrorKind::GrantNotActive => (StatusCode::CONFLICT, "grant_ended"),
        PipelineErrorKind::DraftOpen => (StatusCode::CONFLICT, "draft_open"),
        PipelineErrorKind::NoItem => (StatusCode::NOT_FOUND, "no_item"),
        PipelineErrorKind::ItemLive => (StatusCode::CONFLICT, "item_live"),
        PipelineErrorKind::TooManyPending => (StatusCode::CONFLICT, "too_many_pending"),
        PipelineErrorKind::LiveItemInvalid => {
            (StatusCode::UNPROCESSABLE_ENTITY, "live_item_invalid")
        }
        PipelineErrorKind::BadStatus => (StatusCode::CONFLICT, "bad_status"),
        PipelineErrorKind::StreamNotLive => (StatusCode::CONFLICT, "stream_not_live"),
        PipelineErrorKind::NotCovered => (StatusCode::UNPROCESSABLE_ENTITY, "not_covered"),
        PipelineErrorKind::InvalidOperation => {
            (StatusCode::UNPROCESSABLE_ENTITY, "invalid_change_set")
        }
        _ => (StatusCode::BAD_GATEWAY, "pipeline"),
    }
}

impl From<PublisherError> for ApiError {
    fn from(error: PublisherError) -> Self {
        // A pipeline failure keeps the mapping of its own error (ADR 0303).
        if error.kind() == PublisherErrorKind::Pipeline {
            return match error.pipeline() {
                Some(pipeline) => pipeline.clone().into(),
                None => Self::internal(error.message()),
            };
        }
        if let Some(feeds) = error.read_only_feeds() {
            return Self::new(StatusCode::CONFLICT, "read_only", error.message())
                .with_details(json!({ "feeds": feeds }));
        }
        let (status, code) = match error.kind() {
            PublisherErrorKind::NotPublisher => (StatusCode::UNPROCESSABLE_ENTITY, "not_publisher"),
            PublisherErrorKind::NotRelease => (StatusCode::UNPROCESSABLE_ENTITY, "not_release"),
            PublisherErrorKind::ReadOnly => (StatusCode::CONFLICT, "read_only"),
            PublisherErrorKind::NoRole => (StatusCode::CONFLICT, "role_required"),
            PublisherErrorKind::NoGuid => (StatusCode::UNPROCESSABLE_ENTITY, "no_guid"),
            PublisherErrorKind::RoleTaken => (StatusCode::CONFLICT, "role_taken"),
            PublisherErrorKind::MusicIndexRelease => {
                (StatusCode::UNPROCESSABLE_ENTITY, "music_index_release")
            }
            PublisherErrorKind::NotLinked => (StatusCode::NOT_FOUND, "not_linked"),
            PublisherErrorKind::InvalidAction => {
                (StatusCode::UNPROCESSABLE_ENTITY, "invalid_action")
            }
            _ => (StatusCode::INTERNAL_SERVER_ERROR, "publisher"),
        };
        let answer = Self::new(status, code, error.message());
        match error.detail() {
            Some(detail) => answer.with_details(json!({ "detail": detail })),
            None => answer,
        }
    }
}

impl From<MediaError> for ApiError {
    fn from(error: MediaError) -> Self {
        let (status, code) = match error.kind() {
            // ADR 0026, ADR 0032 items 1 to 5: the content is not a media
            // type that Studio accepts.
            MediaErrorKind::Unsupported => {
                (StatusCode::UNSUPPORTED_MEDIA_TYPE, "unsupported_media")
            }
            _ => (StatusCode::BAD_GATEWAY, "media"),
        };
        Self::new(status, code, error.message())
    }
}

impl From<AddressError> for ApiError {
    fn from(error: AddressError) -> Self {
        match error {
            AddressError::Collection(e) => e.into(),
            AddressError::Connector(e) => e.into(),
            _ => Self::internal(error.to_string()),
        }
    }
}

impl From<studio_core::web::WebError> for ApiError {
    fn from(error: studio_core::web::WebError) -> Self {
        // ADR 0151 item 7: an answer that cannot decode is an error.
        if error.kind() == studio_core::web::WebErrorKind::Decode {
            return Self::new(StatusCode::BAD_GATEWAY, "index_answer", error.message());
        }
        if error.kind() == studio_core::web::WebErrorKind::IndexAnswerTooLarge {
            return Self::new(
                StatusCode::BAD_GATEWAY,
                "index_answer_too_large",
                error.message(),
            );
        }
        if error.kind() == studio_core::web::WebErrorKind::Status {
            // The page gives the step of the code, and "Details" gives the status.
            return Self::new(StatusCode::BAD_GATEWAY, "service_error", error.to_string());
        }
        let code = match error.kind() {
            studio_core::web::WebErrorKind::InvalidAddress => Some("invalid_address"),
            // ADR 0025, ADR 0032 item 13: the core read a file that is not
            // an image, or an image that is larger than the limit.
            studio_core::web::WebErrorKind::NotImage => Some("not_image"),
            studio_core::web::WebErrorKind::TooLarge => Some("too_large"),
            // ADR 0057 item 6: the network policy refused the address.
            studio_core::web::WebErrorKind::NotPublic => Some("address_not_public"),
            _ => None,
        };
        match code {
            Some(code) => Self::new(StatusCode::UNPROCESSABLE_ENTITY, code, error.message()),
            None => Self::new(StatusCode::BAD_GATEWAY, "network", error.message()),
        }
    }
}

impl From<DownloadError> for ApiError {
    fn from(error: DownloadError) -> Self {
        let (status, code) = match error.kind() {
            // ADR 0204 item 10: the download breaks a limit setting.
            DownloadErrorKind::TooLarge => (StatusCode::UNPROCESSABLE_ENTITY, "download_limit"),
            DownloadErrorKind::NoSpace => (StatusCode::UNPROCESSABLE_ENTITY, "download_no_space"),
            DownloadErrorKind::NoSource => (StatusCode::UNPROCESSABLE_ENTITY, "no_source"),
            DownloadErrorKind::Collection => (StatusCode::INTERNAL_SERVER_ERROR, "collection"),
            _ => (StatusCode::BAD_GATEWAY, "download"),
        };
        Self::new(status, code, error.message())
    }
}

impl From<ScanError> for ApiError {
    fn from(error: ScanError) -> Self {
        match error {
            ScanError::Collection(error) => error.into(),
            ScanError::Io(error) => Self::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "library_io",
                error.to_string(),
            ),
        }
    }
}

/// The codes and statuses are the same as the codes of the NIP-46 routes
/// of the server (ADR 0056 items 13 to 16).
impl From<studio_core::nip46::Nip46Error> for ApiError {
    fn from(error: studio_core::nip46::Nip46Error) -> Self {
        use studio_core::nip46::Nip46Error;
        match &error {
            Nip46Error::NotPublic(message) => Self::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "address_not_public",
                message.as_str(),
            ),
            Nip46Error::Timeout => Self::new(
                StatusCode::GATEWAY_TIMEOUT,
                "signer_timeout",
                text::message("error-signer-timeout", &[]),
            ),
            Nip46Error::Unavailable => Self::new(
                StatusCode::BAD_GATEWAY,
                "signer_unavailable",
                text::message("error-signer-relay", &[]),
            ),
            Nip46Error::InvalidAddress => Self::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "bunker_invalid",
                text::message("error-signer-address", &[]),
            ),
            Nip46Error::Rejected(_) => Self::new(
                StatusCode::FORBIDDEN,
                "signer_rejected",
                text::message("error-signer-refused", &[]),
            ),
            Nip46Error::Invalid(_) => Self::new(
                StatusCode::BAD_GATEWAY,
                "signer_invalid",
                text::message("error-signer-answer", &[]),
            ),
        }
    }
}

impl From<studio_core::nip46::PlannedError> for ApiError {
    fn from(error: studio_core::nip46::PlannedError) -> Self {
        use studio_core::nip46::PlannedError;
        match error {
            PlannedError::Invalid => Self::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_event",
                "the event is not an unsigned Nostr event",
            ),
            PlannedError::KindNotPermitted => Self::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "kind_not_permitted",
                "the signer signs only the events of a write: kind 35128 and kind 24242",
            ),
            PlannedError::KeyDiffers => Self::new(
                StatusCode::CONFLICT,
                "signer_key_differs",
                "the key of the signer is not the key of the host",
            ),
            PlannedError::Signer(error) => error.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_connector_with_a_locked_vault_gives_the_unlock_code() {
        let locked = ConnectorError::new(ConnectorErrorKind::VaultLocked, "the vault is locked");
        let error = ApiError::from(locked);
        assert_eq!(error.status, StatusCode::LOCKED);
        assert_eq!(error.code, "vault_locked");
    }

    #[test]
    fn only_an_error_with_a_key_has_the_shown_text() {
        let keyed = ApiError::from(ConnectorError::new(
            ConnectorErrorKind::InvalidConfig,
            studio_core::text::message("error-gateway", &[]),
        ));
        let body = keyed.body(Language::En);
        assert_eq!(body["text"], body["message"]);
        assert!(body["text"].is_string(), "{body}");

        let cause = ApiError::from(ConnectorError::new(
            ConnectorErrorKind::InvalidConfig,
            "cause",
        ));
        assert_eq!(cause.body(Language::En).get("text"), None);
    }

    #[test]
    fn a_host_that_refuses_or_is_away_gives_its_own_code() {
        let unauthorized = ConnectorError::new(ConnectorErrorKind::Unauthorized, "refused");
        let error = ApiError::from(unauthorized);
        assert_eq!(error.status, StatusCode::BAD_GATEWAY);
        assert_eq!(error.code, "host_unauthorized");

        let unavailable = ConnectorError::new(ConnectorErrorKind::Unavailable, "away");
        let error = ApiError::from(unavailable);
        assert_eq!(error.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(error.code, "host_unavailable");
    }

    #[test]
    fn permission_denied_has_its_own_code() {
        let error = ApiError::from(ConnectorError::new(
            ConnectorErrorKind::PermissionDenied,
            "refused",
        ));
        assert_eq!(error.status, StatusCode::BAD_GATEWAY);
        assert_eq!(error.code, "host_permission_denied");
    }

    #[test]
    fn write_verification_and_reachability_have_separate_codes() {
        assert_eq!(
            pipeline_status(PipelineErrorKind::NotVerified),
            (StatusCode::BAD_GATEWAY, "write_not_verified")
        );
        assert_eq!(
            pipeline_status(PipelineErrorKind::NotReachable),
            (StatusCode::BAD_GATEWAY, "not_reachable")
        );
        assert_eq!(
            pipeline_status(PipelineErrorKind::PublicAddressStatus),
            (StatusCode::BAD_GATEWAY, "public_address_status")
        );
    }

    #[test]
    fn web_errors_keep_their_causes() {
        use studio_core::testing::TestServer;
        use studio_core::web::{MAX_IMAGE_BYTES, Web};
        let server = TestServer::start(Vec::new());
        server.set_file(
            "/image.png",
            vec![0; usize::try_from(MAX_IMAGE_BYTES + 1).unwrap()],
            "image/png",
            true,
        );
        server.set("/v1/search", 200, vec![0; 4 * 1024 * 1024 + 1]);
        server.set("/failed", 503, Vec::new());
        let web = Web::new();
        let error = ApiError::from(web.get_image(&server.url("/image.png")).unwrap_err());
        assert_eq!(
            (error.status, error.code),
            (StatusCode::UNPROCESSABLE_ENTITY, "too_large")
        );
        let index = studio_core::musicindex::MusicIndex::new(web.clone(), &server.url(""));
        let error = ApiError::from(index.search_words("music").unwrap_err());
        assert_eq!(
            (error.status, error.code),
            (StatusCode::BAD_GATEWAY, "index_answer_too_large")
        );
        let error = ApiError::from(web.get(&server.url("/failed"), 100).unwrap_err());
        assert_eq!(
            (error.status, error.code),
            (StatusCode::BAD_GATEWAY, "service_error")
        );
        let error = ApiError::from(web.get("http://127.0.0.1:0/", 100).unwrap_err());
        assert_eq!(
            (error.status, error.code),
            (StatusCode::BAD_GATEWAY, "network")
        );
    }

    #[test]
    fn download_limits_have_separate_codes() {
        use studio_core::download::{MAX_FILE_SETTING, MIN_FREE_SETTING, check_limits};
        let dir = tempfile::tempdir().unwrap();
        let library = studio_core::library::Library::open(dir.path()).unwrap();
        let collection = studio_core::collection::Collection::open_in_memory().unwrap();
        collection
            .set_setting(MAX_FILE_SETTING, &json!(1000))
            .unwrap();
        let error = ApiError::from(check_limits(&collection, &library, 1001).unwrap_err());
        assert_eq!(
            (error.status, error.code),
            (StatusCode::UNPROCESSABLE_ENTITY, "download_limit")
        );
        collection
            .set_setting(MIN_FREE_SETTING, &json!(u64::MAX))
            .unwrap();
        let error = ApiError::from(check_limits(&collection, &library, 1).unwrap_err());
        assert_eq!(
            (error.status, error.code),
            (StatusCode::UNPROCESSABLE_ENTITY, "download_no_space")
        );
    }
}
