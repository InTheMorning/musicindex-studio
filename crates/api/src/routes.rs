//! The JSON routes of the local API.

use crate::language::RequestLanguage;
use musicindex_language::Language;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

use axum::Json;
use axum::extract::{Extension, Path, Query, Request, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::{Value, json};
use studio_core::address::AddressSource;
use studio_core::announce;
use studio_core::apps::{self, ConnectedApp};
use studio_core::change_set::{self, RecipientKey, RecipientOperation, Wallet};
use studio_core::checked_time::CheckedTime;
use studio_core::collection::{
    Collection, CollectionErrorKind, ConnectorId, ConnectorRow, DraftOperation, DraftOperationId,
    DraftOperationKind, FeedId, FeedRow, LibraryFile, LibraryFileId, PublisherRole, SnapshotId,
};
use studio_core::connector::{
    self, ConnectorErrorKind, LocalFolder, S3Bucket, S3Config, S3Credentials, S3UrlStyle,
    SftpConfig, SftpCredentials, SftpHost, SftpLogin,
};
use studio_core::default_name::DefaultName;
use studio_core::discover::{FailKind, PublicFeed, ReadFailure};
use studio_core::download;
use studio_core::feed::{Entry, Feed, Recipient};
use studio_core::folder_scan;
use studio_core::grant;
use studio_core::host_backup;
use studio_core::inventory::{self, Hosts, planned_path_on};
use studio_core::keysend::{self, GuessSource, Lookup, LookupResult};
use studio_core::library::{self, Library};
use studio_core::live::{self, LiveStatus};
use studio_core::manual_upload;
use studio_core::media;
use studio_core::media::{copy_asset_name, slug_track_title, unique_copy_asset_name};
use studio_core::migrate;
use studio_core::move_link;
use studio_core::moves::{self, IndexAnswer, MoveScope};
use studio_core::musicindex::{
    IndexSearchRequest, MusicIndex, ReturnWait, SearchNote, SearchPlan, plan_search, return_warning,
};
use studio_core::nostr_events::Signing;
use studio_core::outside;
use studio_core::people;
use studio_core::pipeline;
use studio_core::playlist;
use studio_core::profiles;
use studio_core::publisher;
use studio_core::remote;
use studio_core::text::{self, Value as TextValue};
use studio_core::web;
use studio_core::xml::Document;
use zeroize::Zeroizing;

use crate::error::ApiError;
use crate::workspace::{TimePurpose, Workspace};

/// The shared workspace of the local API.
pub(crate) type Shared = Arc<Mutex<Workspace>>;

pub(crate) type ApiResult = Result<Json<Value>, ApiError>;

/// Run blocking core work on a blocking thread (ADR 0015).
pub(crate) async fn blocking<T, F>(shared: Shared, work: F) -> Result<T, ApiError>
where
    T: Send + 'static,
    F: FnOnce(&mut Workspace) -> Result<T, ApiError> + Send + 'static,
{
    tokio::task::spawn_blocking(move || {
        let mut workspace = lock(&shared)?;
        work(&mut workspace).map_err(|error| {
            if error.code() == "vault_locked"
                && workspace.vault_state() == crate::workspace::VaultState::Absent
            {
                ApiError::vault_required()
            } else {
                error
            }
        })
    })
    .await
    .map_err(|e| ApiError::internal(e.to_string()))?
}

/// Run blocking core work on a blocking thread, with no lock of the
/// workspace. An MP3 encode of a WAV file or a FLAC file takes some
/// seconds, and another request must not wait for it (ADR 0015, ADR 0033
/// item 1).
pub(crate) async fn blocking_unlocked<T, F>(work: F) -> Result<T, ApiError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, ApiError> + Send + 'static,
{
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
}

fn lock(shared: &Shared) -> Result<MutexGuard<'_, Workspace>, ApiError> {
    crate::workspace::lock_workspace(shared)
}

pub(crate) fn to_json(value: impl serde::Serialize) -> ApiResult {
    serde_json::to_value(value)
        .map(Json)
        .map_err(|e| ApiError::internal(e.to_string()))
}

/// Give 403 `not_on_server` when the workspace holds no assets: the
/// downloads into the library and the folder scan do not exist there
/// (ADR 0105 item 14).
pub(crate) fn require_held_assets(w: &Workspace) -> Result<(), ApiError> {
    if w.holds_assets() {
        Ok(())
    } else {
        Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "not_on_server",
            text::message("error-server-keeps-no-files", &[]),
        ))
    }
}

pub(crate) async fn status(State(shared): State<Shared>) -> ApiResult {
    let build = crate::build_info();
    blocking(shared, move |w| {
        Ok(Json(json!({
            // musicindex ADR 0083 R-VERSION-3: the three build values. The
            // Settings line of R-VERSION-4 shows `version_line`.
            "version": build.version,
            "git_revision": build.git_revision,
            "built_at": build.built_at,
            "version_line": build.version_line(),
            // ADR 0105 item 1: false on a server with `--hold-assets off`.
            "hold_assets": w.holds_assets(),
            // The space in use and the limit of a server user, for the
            // Settings section "Files on this server" (ADR 0105 item 17).
            // `null` on the desktop.
            "storage": w.rules.as_ref().map(|rules| {
                json!({ "used": rules.used(), "limit": rules.storage_limit })
            }),
            "vault": w.vault_state(),
            "start_unlock_failed": w.start_unlock_failed(),
            "has_app_grants": !grant::open_grants(&w.collection)?.is_empty(),
            "connectors": w.collection.connectors()?.len(),
            "feeds": w.collection.feeds()?.len(),
        })))
    })
    .await
}

pub(crate) async fn undo_delete(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        people::undo_delete(&w.collection)?;
        Ok(Json(json!({ "undone": true })))
    })
    .await
}

pub(crate) async fn clear_delete_undo(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        let exists = people::clear_delete_undo(&w.collection)?;
        Ok(Json(json!({ "exists": exists })))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct CreateVault {
    passphrase: Zeroizing<String>,
    #[serde(default)]
    recovery_key: bool,
    #[serde(default)]
    device: bool,
}

pub(crate) async fn create_vault(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
    Json(body): Json<CreateVault>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        let recovery = w.create_vault(Some(&body.passphrase), body.recovery_key)?;
        let warning = w.enable_created_device(body.device, language)?;
        // The recovery key is in this one response only. Studio cannot show
        // it again (ADR 0013).
        Ok((
            StatusCode::CREATED,
            Json(json!({ "recovery_key": recovery, "warning": warning })),
        ))
    })
    .await
}

pub(crate) async fn replace_vault(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
    Json(body): Json<CreateVault>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        let recovery = w.replace_vault(&body.passphrase, body.recovery_key)?;
        let warning = w.enable_created_device(body.device, language)?;
        Ok((
            StatusCode::CREATED,
            Json(json!({ "recovery_key": recovery, "warning": warning })),
        ))
    })
    .await
}

pub(crate) async fn unlock_vault_with_device(State(shared): State<Shared>) -> ApiResult {
    let deferred = Arc::clone(&shared);
    let result = blocking(shared, |w| {
        w.unlock_device()?;
        Ok(Json(json!({ "vault": w.vault_state() })))
    })
    .await?;
    drop(crate::workspace::schedule_remote_records_if_waiting(
        deferred,
    ));
    Ok(result)
}

#[derive(Deserialize)]
pub(crate) struct RecoveryUnlock {
    recovery_key: Zeroizing<String>,
}

pub(crate) async fn unlock_vault_with_recovery(
    State(shared): State<Shared>,
    Json(body): Json<RecoveryUnlock>,
) -> ApiResult {
    let deferred = Arc::clone(&shared);
    let result = blocking(shared, move |w| {
        w.unlock_with_recovery_key(&body.recovery_key)
            .map_err(|error| {
                if error.code() == "wrong_key" {
                    ApiError::new(
                        StatusCode::UNAUTHORIZED,
                        "wrong_key",
                        "the recovery key does not open the vault",
                    )
                } else {
                    error
                }
            })?;
        Ok(Json(json!({ "vault": w.vault_state() })))
    })
    .await?;
    drop(crate::workspace::schedule_remote_records_if_waiting(
        deferred,
    ));
    Ok(result)
}

#[derive(Deserialize)]
pub(crate) struct Strength {
    passphrase: Zeroizing<String>,
}

/// The strength of a passphrase (ADR 0018). The response contains no part
/// of the passphrase.
pub(crate) async fn passphrase_strength(
    RequestLanguage(language): RequestLanguage,
    Json(body): Json<Strength>,
) -> ApiResult {
    to_json(studio_core::vault::passphrase_strength(
        &body.passphrase,
        language,
    ))
}

#[derive(Deserialize)]
pub(crate) struct AddressRepair {
    text: String,
}

/// Repair a short address in a field (ADR 0279 item 13).
pub(crate) async fn repair_address(Json(body): Json<AddressRepair>) -> ApiResult {
    Ok(Json(
        json!({ "repair": studio_core::feed::short_address_repair(&body.text) }),
    ))
}

#[derive(Deserialize)]
pub(crate) struct Unlock {
    passphrase: Zeroizing<String>,
}

pub(crate) async fn unlock_vault(
    State(shared): State<Shared>,
    Json(body): Json<Unlock>,
) -> ApiResult {
    let deferred = Arc::clone(&shared);
    let result = blocking(shared, move |w| {
        w.unlock_with_passphrase(&body.passphrase)?;
        Ok(Json(json!({ "vault": w.vault_state() })))
    })
    .await?;
    drop(crate::workspace::schedule_remote_records_if_waiting(
        deferred,
    ));
    Ok(result)
}

#[derive(Deserialize)]
pub(crate) struct NewPassphrase {
    passphrase: Zeroizing<String>,
}

/// Replace the passphrase of the open vault (ADR 0018). The rule for the
/// passphrase is the rule of the vault creation. The response contains no
/// part of the passphrase.
pub(crate) async fn set_passphrase(
    State(shared): State<Shared>,
    Json(body): Json<NewPassphrase>,
) -> ApiResult {
    blocking(shared, move |w| {
        w.set_passphrase(&body.passphrase)?;
        Ok(Json(json!({ "vault": w.vault_state() })))
    })
    .await
}

pub(crate) async fn lock_vault(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        w.lock();
        Ok(Json(json!({ "vault": w.vault_state() })))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct UnlockKey {
    key: String,
}

/// Open the vault with the vault key that the signer of the user decrypted
/// (ADR 0056 item 10). The route does no key derivation. A key that does
/// not open the vault gives 401, and the vault stays closed.
pub(crate) async fn unlock_vault_with_key(
    State(shared): State<Shared>,
    Json(body): Json<UnlockKey>,
) -> ApiResult {
    let deferred = Arc::clone(&shared);
    let result = blocking(shared, move |w| {
        w.unlock_with_key(&body.key).map_err(|error| {
            if error.code() == "wrong_key" {
                ApiError::new(
                    StatusCode::UNAUTHORIZED,
                    "wrong_key",
                    "the key does not open the vault",
                )
            } else {
                error
            }
        })?;
        Ok(Json(json!({ "vault": w.vault_state() })))
    })
    .await?;
    drop(crate::workspace::schedule_remote_records_if_waiting(
        deferred,
    ));
    Ok(result)
}

/// The first Nostr wrapper of the vault file. The vault can be closed.
pub(crate) async fn get_nostr_wrapper(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        if w.vault_state() == crate::workspace::VaultState::Absent {
            return Err(no_nostr_wrapper());
        }
        let file = w.vault_file()?;
        let (pubkey, ciphertext) = file.first_nostr_wrapper().ok_or_else(no_nostr_wrapper)?;
        Ok(Json(json!({ "pubkey": pubkey, "ciphertext": ciphertext })))
    })
    .await
}

fn no_nostr_wrapper() -> ApiError {
    ApiError::new(
        StatusCode::NOT_FOUND,
        "no_nostr_wrapper",
        "the vault has no Nostr wrapper",
    )
}

#[derive(Deserialize)]
pub(crate) struct NostrWrapper {
    pubkey: String,
    ciphertext: String,
}

/// Add a Nostr wrapper to the open vault, and save the vault.
pub(crate) async fn add_nostr_wrapper(
    State(shared): State<Shared>,
    Json(body): Json<NostrWrapper>,
) -> ApiResult {
    blocking(shared, move |w| {
        if body.pubkey.is_empty() || body.ciphertext.is_empty() {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_wrapper",
                "give a public key and a ciphertext",
            ));
        }
        w.require_recent_unlock()?;
        if let Some(vault) = w.vault.as_mut() {
            vault.add_nostr_wrapper(&body.pubkey, &body.ciphertext);
        }
        w.save_vault()?;
        Ok(Json(json!({ "vault": w.vault_state() })))
    })
    .await
}

/// The vault key for the signer of the user, as base64. This is the only
/// route that gives the vault key. The signer encrypts it with NIP-44.
pub(crate) async fn signer_key(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        w.require_recent_unlock()?;
        let vault = w
            .vault
            .as_ref()
            .ok_or_else(|| ApiError::internal("the vault closed"))?;
        w.touch_vault();
        Ok(Json(json!({ "key": vault.key_for_signer().as_str() })))
    })
    .await
}

/// The connectors. Each connector lists the linked feeds with an address
/// that does not agree with the folder (ADR 0021 item 8).
pub(crate) async fn list_connectors(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
) -> ApiResult {
    blocking(shared, move |w| {
        let feeds = w.collection.feeds()?;
        let mut list = Vec::new();
        for row in w.collection.connectors()? {
            studio_core::host_layout::detect(&w.collection, row.id)?;
            let linked: Vec<_> = feeds
                .iter()
                .filter(|f| f.connector_id == Some(row.id))
                .cloned()
                .collect();
            let mut value = connector_row_json(w, &row, language)?;
            let ids = studio_core::address::folder_disagreements(&row, &linked);
            let mut disagreeing = Vec::new();
            for feed_id in ids {
                let Some(feed) = linked.iter().find(|feed| feed.id == feed_id) else {
                    continue;
                };
                // The same file at the two addresses gives no row (ADR 0291
                // item 20).
                if feed.folder_agrees {
                    continue;
                }
                let check = w.collection.outside_check(feed_id)?;
                disagreeing.push(json!({
                    "id": feed_id.0,
                    "title": feed.title,
                    "path": feed.path,
                    "address": feed.public_url,
                    "folder_address": feed.address_differences.iter()
                        .find(|address| address.source == AddressSource::Folder)
                        .map(|address| address.url.clone()),
                    "cause": check.and_then(|check| check.folder_result)
                        .unwrap_or_else(|| "different_address".to_owned()),
                }));
            }
            value["key_missing"] = json!(match (row.secret_ref.as_deref(), w.vault.as_ref()) {
                (Some(reference), Some(vault)) => vault.get(reference)?.is_none(),
                _ => false,
            });
            value["disagreeing_feeds"] = json!(disagreeing);
            value["folder_layout"] =
                serde_json::to_value(studio_core::host_layout::current(&w.collection, row.id)?)
                    .map_err(|e| ApiError::internal(e.to_string()))?;
            let (selected, found) = w.collection.host_layout_values(row.id)?;
            value["found_layout"] = found
                .as_deref()
                .and_then(|value| serde_json::from_str::<Value>(value).ok())
                .unwrap_or(Value::Null);
            value["layout_selected"] = json!(selected.is_some());
            let detected: studio_core::host_layout::Layout = found
                .as_deref()
                .and_then(|value| serde_json::from_str(value).ok())
                .unwrap_or_default();
            value["layout_differs"] = json!(
                selected.is_some()
                    && matches!(
                        detected,
                        studio_core::host_layout::Layout::Found(_)
                            | studio_core::host_layout::Layout::Mixed
                    )
                    && detected != studio_core::host_layout::current(&w.collection, row.id)?
            );
            value["layout_locked"] = json!(studio_core::host_layout::has_public_file(
                &w.collection,
                row.id
            )?);
            let example = feeds
                .iter()
                .filter(|f| f.medium.as_deref() == Some("music"))
                .filter(|f| f.connector_id == Some(row.id) || f.files_connector_id == Some(row.id))
                .min_by_key(|f| f.connector_id != Some(row.id));
            if let Some(example) = example {
                value["layout_example"] = json!(studio_core::host_layout::paths(
                    &w.collection,
                    example,
                    &studio_core::host_layout::current(&w.collection, row.id)?,
                    "Song.mp3"
                )?);
            } else {
                value["layout_example"] = json!(studio_core::host_layout::example(
                    &studio_core::host_layout::current(&w.collection, row.id)?
                ));
            }
            value["upload_feed_id"] = feeds
                .iter()
                .filter(|f| f.connector_id == Some(row.id))
                .find(|f| {
                    w.collection
                        .manual_upload_session(f.id)
                        .ok()
                        .flatten()
                        .is_some()
                })
                .map_or(Value::Null, |f| json!(f.id.0));
            list.push(value);
        }
        Ok(Json(Value::Array(list)))
    })
    .await
}

fn tested_connector(
    w: &Workspace,
    id: ConnectorId,
    language: Language,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let row = w.collection.connector(id)?;
    Ok((
        StatusCode::CREATED,
        Json(connector_row_json(w, &row, language)?),
    ))
}

fn added_folder_connector(
    w: &Workspace,
    id: ConnectorId,
    language: Language,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let (status, Json(mut row)) = tested_connector(w, id, language)?;
    let linked: Vec<_> = w
        .collection
        .feeds()?
        .into_iter()
        .filter(|feed| feed.connector_id == Some(id))
        .collect();
    put_linked_feeds(&mut row, &linked);
    Ok((status, Json(row)))
}

fn put_linked_feeds(answer: &mut Value, linked: &[FeedRow]) {
    answer["linked_count"] = json!(linked.len());
    answer["linked"] = json!(linked);
}

pub(crate) async fn suggested_connector_address(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        let base_url = studio_core::address::unlinked_public_folder(&w.collection)?;
        Ok(Json(json!({ "base_url": base_url })))
    })
    .await
}

fn check_add_test(test: &studio_core::host_test::HostTest, kind: &str) -> Result<(), ApiError> {
    if let Some(error) = &test.blocking_error {
        if kind == SftpHost::KIND && error.kind() == ConnectorErrorKind::NotFound {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "folder_not_found",
                error.message(),
            ));
        }
        return Err(error.clone().into());
    }
    // Technical choice: Keep the policy refusal for private connector endpoints.
    if let Some(error) = &test.refused_address {
        return Err(error.clone().into());
    }
    Ok(())
}

/// A file host with the name that the reader sees.
fn shown_connector(row: &ConnectorRow, language: Language) -> Result<Value, ApiError> {
    let mut value = to_json(row)?.0;
    value["name"] = row.shown_name(language).into();
    Ok(value)
}

fn connector_row_json(
    w: &Workspace,
    row: &ConnectorRow,
    language: Language,
) -> Result<Value, ApiError> {
    let mut value = shown_connector(row, language)?;
    let test = w.collection.connector_test(row.id)?;
    value["last_test"] = to_json(test.map(|test| test.in_language(language)))?.0;
    value["written_feed_count"] =
        json!(studio_core::address::written_host_feeds(&w.collection, row.id)?.len());
    Ok(value)
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum NewConnector {
    Local {
        name: String,
        root: String,
        base_url: Option<String>,
    },
    S3(NewS3),
    Sftp(NewSftp),
    Nsite(NewNsite),
    Blossom(NewBlossom),
    Temporary {},
    Manual {
        name: String,
        keeps_address_on_replace: bool,
        #[serde(default)]
        keeps_names: bool,
        base_url: Option<String>,
        root: Option<String>,
    },
}

/// Who signs the events of a new nsite or Blossom host (ADR 0044 item 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum NewSigning {
    /// "Key in the vault".
    Vault,
    /// "My signer".
    Signer,
}

/// The fields of a new nsite site (ADR 0048).
#[derive(Deserialize)]
pub(crate) struct NewNsite {
    name: String,
    public_key: Option<String>,
    d: Option<String>,
    feed_id: Option<i64>,
    relays: Vec<String>,
    servers: Vec<String>,
    gateway: Option<String>,
    title: Option<String>,
    signing: NewSigning,
    secret_key: Option<String>,
}

/// The fields of a new Blossom host (ADR 0048).
#[derive(Deserialize)]
pub(crate) struct NewBlossom {
    name: String,
    public_key: Option<String>,
    servers: Vec<String>,
    signing: NewSigning,
    secret_key: Option<String>,
}

/// The gateway of an nsite host that has none in its fields.
const DEFAULT_GATEWAY: &str = "nsite.lol";

/// The fields of a new S3 host (ADR 0046).
#[derive(Deserialize)]
pub(crate) struct NewS3 {
    name: String,
    endpoint: String,
    region: String,
    bucket: String,
    url_style: S3UrlStyle,
    #[serde(default)]
    prefix: String,
    base_url: Option<String>,
    access_key_id: String,
    secret_access_key: String,
}

/// The fields of a new SFTP host (ADR 0047).
#[derive(Deserialize)]
pub(crate) struct NewSftp {
    name: String,
    host: String,
    #[serde(default = "default_sftp_port")]
    port: u16,
    user: String,
    root: String,
    base_url: Option<String>,
    login: SftpLogin,
    private_key: Option<String>,
    passphrase: Option<Zeroizing<String>>,
    password: Option<String>,
    host_key: String,
}

fn default_sftp_port() -> u16 {
    22
}

/// The fields of a host key request.
#[derive(Deserialize)]
pub(crate) struct FingerprintRequest {
    host: String,
    #[serde(default = "default_sftp_port")]
    port: u16,
}

/// Give the fingerprint of the host key of an SFTP server (ADR 0047
/// item 3). The route needs no vault. It does not log in.
pub(crate) async fn connector_fingerprint(
    State(shared): State<Shared>,
    Json(body): Json<FingerprintRequest>,
) -> ApiResult {
    let policy = lock(&shared)?.net_policy.clone();
    blocking_unlocked(move || {
        let host = body.host.trim().to_owned();
        if host.is_empty() || body.port == 0 {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_config",
                text::message("error-sftp-host-port", &[]),
            ));
        }
        let fingerprint = SftpHost::fingerprint_of(&host, body.port, &policy)?;
        Ok(Json(json!({ "fingerprint": fingerprint })))
    })
    .await
}

/// Add an SFTP host (ADR 0047). The steps are in this sequence:
/// - the vault,
/// - the field checks,
/// - the connection with the root check,
/// - the secret in the vault,
/// - the collection row.
///
/// When one step fails, the next steps do not occur.
fn add_sftp_connector(
    w: &mut Workspace,
    body: &NewSftp,
    language: Language,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    if w.rules.is_some() && body.login == SftpLogin::Agent {
        return Err(invalid_config(text::message("error-ssh-agent", &[])));
    }
    let needs_secret = body.login != SftpLogin::Agent;
    if needs_secret && w.vault.is_none() {
        return Err(match w.vault_state() {
            crate::workspace::VaultState::Absent => ApiError::vault_required(),
            _ => ApiError::vault_locked(),
        });
    }
    let invalid = |message: text::Message| {
        ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid_config", message)
    };
    let host_name = body.host.trim().to_owned();
    let user = body.user.trim().to_owned();
    let root = body.root.trim().to_owned();
    let host_key = body.host_key.trim().to_owned();
    if host_name.is_empty() || user.is_empty() || root.is_empty() || host_key.is_empty() {
        return Err(invalid(text::message("error-sftp-fields", &[])));
    }
    let base_url = body
        .base_url
        .as_deref()
        .map(str::trim)
        .filter(|u| !u.is_empty())
        .map(str::to_owned);
    if let Some(base_url) = &base_url {
        check_http_address(base_url, "public_address")?;
    }
    let (credentials, secret) = sftp_credentials(body)?;
    let config = SftpConfig {
        host: host_name,
        port: body.port,
        user,
        root,
        base_url,
        login: body.login,
        host_key,
    };
    let host = SftpHost::new(config, credentials)?.with_policy(&w.net_policy);
    let test = studio_core::host_test::run(&host, SftpHost::KIND, &w.web);
    check_add_test(&test, SftpHost::KIND)?;
    let secret_ref = secret
        .as_ref()
        .map(|_| format!("connector-{}", uuid::Uuid::new_v4()));
    if let (Some(secret), Some(secret_ref)) = (&secret, &secret_ref) {
        let vault = w
            .vault
            .as_mut()
            .ok_or_else(|| ApiError::internal("the vault closed"))?;
        vault.put(secret_ref, secret.as_bytes())?;
    }
    let added = w.save_vault().and_then(|()| {
        w.collection
            .add_connector_with_test(
                SftpHost::KIND,
                &body.name,
                &host.config(),
                secret_ref.as_deref(),
                Some(&test),
            )
            .map_err(ApiError::from)
    });
    let id = match added {
        Ok(id) => id,
        Err(error) => {
            // The secret does not stay in the vault without a row.
            if let (Some(vault), Some(secret_ref)) = (w.vault.as_mut(), &secret_ref) {
                vault.remove(secret_ref);
                let _ = w.save_vault();
            }
            return Err(error);
        }
    };
    tested_connector(w, id, language)
}

fn test_sftp(host: &SftpHost) -> Result<(), ApiError> {
    // A missing root is a field error. The other errors keep their codes.
    host.check_root().map_err(|error| {
        if error.kind() == ConnectorErrorKind::NotFound {
            ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "folder_not_found",
                error.message(),
            )
        } else {
            ApiError::from(error)
        }
    })?;
    Ok(())
}

/// The credentials of a new SFTP host and the secret JSON for the vault.
/// The agent login has no secret.
fn sftp_credentials(body: &NewSftp) -> Result<(SftpCredentials, Option<String>), ApiError> {
    let invalid = |message: text::Message| {
        ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid_config", message)
    };
    let secret = match body.login {
        SftpLogin::Key => {
            let key = body
                .private_key
                .as_deref()
                .filter(|k| !k.trim().is_empty())
                .ok_or_else(|| invalid(text::message("error-private-key-empty", &[])))?;
            let passphrase = body.passphrase.as_deref().filter(|p| !p.is_empty());
            json!({ "private_key": key, "passphrase": passphrase }).to_string()
        }
        SftpLogin::Password => {
            let password = body
                .password
                .as_deref()
                .filter(|p| !p.is_empty())
                .ok_or_else(|| invalid(text::message("error-password-empty", &[])))?;
            json!({ "password": password }).to_string()
        }
        SftpLogin::Agent => return Ok((SftpCredentials::Agent, None)),
    };
    let credentials = SftpCredentials::from_secret(body.login, Some(secret.as_bytes()))?;
    Ok((credentials, Some(secret)))
}

/// Check that an address starts with `http://` or `https://`. Give 422
/// `invalid_address` when it does not, with the form field in the details.
fn check_http_address(address: &str, field: &'static str) -> Result<(), ApiError> {
    let lower = address.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return Ok(());
    }
    Err(ApiError::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "invalid_address",
        match field {
            "endpoint" => text::message("error-address-http-endpoint", &[]),
            "public_address" => text::message("error-address-http-public", &[]),
            _ => text::message("error-server-address", &[]),
        },
    )
    .with_details(json!({ "field": field })))
}

/// Add an S3 host (ADR 0046). The steps are in this sequence: the vault,
/// the field checks, the provider test, the secret in the vault, and the
/// collection row. When one step fails, the next steps do not occur.
fn add_s3_connector(
    w: &mut Workspace,
    body: &NewS3,
    language: Language,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    if w.vault.is_none() {
        return Err(match w.vault_state() {
            crate::workspace::VaultState::Absent => ApiError::vault_required(),
            _ => ApiError::vault_locked(),
        });
    }
    let invalid = |message: text::Message| {
        ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid_config", message)
    };
    let endpoint = body.endpoint.trim().to_owned();
    check_http_address(&endpoint, "endpoint")?;
    let base_url = body
        .base_url
        .as_deref()
        .map(str::trim)
        .filter(|u| !u.is_empty())
        .map(str::to_owned);
    if let Some(base_url) = &base_url {
        check_http_address(base_url, "public_address")?;
    }
    let bucket = body.bucket.trim().to_owned();
    if bucket.is_empty() {
        return Err(invalid(text::message("error-bucket-empty", &[])));
    }
    let secret = s3_secret(&body.access_key_id, &body.secret_access_key)?;
    let mut prefix = body.prefix.trim().to_owned();
    if !prefix.is_empty() && !prefix.ends_with('/') {
        prefix.push('/');
    }
    let config = S3Config {
        endpoint,
        region: body.region.trim().to_owned(),
        bucket,
        url_style: body.url_style,
        prefix,
        base_url,
    };
    let host = S3Bucket::new(
        config,
        S3Credentials::new(body.access_key_id.trim(), body.secret_access_key.as_str()),
    )?
    .with_policy(&w.net_policy);
    let test = studio_core::host_test::run(&host, S3Bucket::KIND, &w.web);
    check_add_test(&test, S3Bucket::KIND)?;
    let secret_ref = format!("connector-{}", uuid::Uuid::new_v4());
    let vault = w
        .vault
        .as_mut()
        .ok_or_else(|| ApiError::internal("the vault closed"))?;
    vault.put(&secret_ref, secret.as_bytes())?;
    let added = w.save_vault().and_then(|()| {
        w.collection
            .add_connector_with_test(
                S3Bucket::KIND,
                &body.name,
                &host.config(),
                Some(&secret_ref),
                Some(&test),
            )
            .map_err(ApiError::from)
    });
    let id = match added {
        Ok(id) => id,
        Err(error) => {
            // The secret does not stay in the vault without a row.
            if let Some(vault) = w.vault.as_mut() {
                vault.remove(&secret_ref);
            }
            let _ = w.save_vault();
            return Err(error);
        }
    };
    tested_connector(w, id, language)
}

fn s3_secret(access_key_id: &str, secret_access_key: &str) -> Result<String, ApiError> {
    if access_key_id.trim().is_empty() || secret_access_key.is_empty() {
        return Err(invalid_config(text::message("error-access-key-empty", &[])));
    }
    Ok(json!({
        "access_key_id": access_key_id.trim(),
        "secret_access_key": secret_access_key,
    })
    .to_string())
}

/// The secret fields of a file host. The stored config supplies the other fields.
#[derive(Deserialize)]
pub(crate) struct ConnectorSecret {
    access_key_id: Option<String>,
    secret_access_key: Option<Zeroizing<String>>,
    private_key: Option<Zeroizing<String>>,
    passphrase: Option<Zeroizing<String>>,
    password: Option<Zeroizing<String>>,
    secret_key: Option<Zeroizing<String>>,
}

/// Test and save the key of an existing file host (ADR 0340 items 20 and 21).
pub(crate) async fn set_connector_secret(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<ConnectorSecret>,
) -> ApiResult {
    blocking(shared, move |w| {
        w.require_open_vault()?;
        let row = w.collection.connector(ConnectorId(id))?;
        let reference = row
            .secret_ref
            .as_deref()
            .ok_or_else(|| invalid_config("this file host does not use a stored key"))?;
        let secret = match row.kind.as_str() {
            S3Bucket::KIND => {
                let secret = s3_secret(
                    body.access_key_id.as_deref().unwrap_or_default(),
                    body.secret_access_key.as_deref().map_or("", String::as_str),
                )?;
                S3Bucket::new(
                    serde_json::from_str(&row.config)
                        .map_err(|_| invalid_config("the file host config is not valid"))?,
                    S3Credentials::new(
                        body.access_key_id.as_deref().unwrap_or_default().trim(),
                        body.secret_access_key.as_deref().map_or("", String::as_str),
                    ),
                )?
                .with_policy(&w.net_policy)
                .test_provider()?;
                Zeroizing::new(secret)
            }
            SftpHost::KIND => {
                let mut config: Value = serde_json::from_str(&row.config)
                    .map_err(|_| invalid_config("the file host config is not valid"))?;
                config["name"] = json!(row.name);
                config["private_key"] = json!(body.private_key.as_deref());
                config["passphrase"] = json!(body.passphrase.as_deref());
                config["password"] = json!(body.password.as_deref());
                let fields: NewSftp = serde_json::from_value(config)
                    .map_err(|_| invalid_config("the file host config is not valid"))?;
                let (credentials, secret) = sftp_credentials(&fields)?;
                let secret = secret
                    .ok_or_else(|| invalid_config("this file host does not use a stored key"))?;
                let host = SftpHost::new(
                    serde_json::from_str(&row.config)
                        .map_err(|_| invalid_config("the file host config is not valid"))?,
                    credentials,
                )?
                .with_policy(&w.net_policy);
                test_sftp(&host)?;
                Zeroizing::new(secret)
            }
            "blossom" | "nsite" => {
                let config: Value = serde_json::from_str(&row.config)
                    .map_err(|_| invalid_config("the file host config is not valid"))?;
                if config["signing"] != "vault" {
                    return Err(invalid_config("this file host does not use a stored key"));
                }
                let servers: Vec<String> = serde_json::from_value(config["servers"].clone())
                    .map_err(|_| invalid_config("the server list is not valid"))?;
                let key = check_host_key(&NostrHost {
                    name: &row.name,
                    public_key: config["public_key"].as_str(),
                    signing: NewSigning::Vault,
                    secret_key: body.secret_key.as_deref().map(String::as_str),
                    servers: servers.clone(),
                })?;
                let secret = key
                    .parts
                    .ok_or_else(|| {
                        invalid_config(text::message("error-secret-key-empty", &[]))
                            .with_details(json!({ "field": "secret_key" }))
                    })?
                    .vault_json();
                if row.kind == "nsite" {
                    let made = studio_core::connector::NsiteHost::from_config(
                        &row.config,
                        Some(secret.as_bytes()),
                        Signing::default(),
                    )?
                    .with_policy(&w.net_policy);
                    test_nsite(&made)?;
                } else {
                    studio_core::connector::BlossomHost::from_config(
                        &row.config,
                        Some(secret.as_bytes()),
                        Vec::new(),
                        Signing::default(),
                    )?;
                }
                connector::check_blossom_servers(&servers, &w.net_policy)?;
                secret
            }
            _ => return Err(invalid_config("this file host does not use a stored key")),
        };
        let vault = w.vault.as_mut().ok_or_else(ApiError::vault_locked)?;
        vault.put(reference, secret.as_bytes())?;
        w.save_vault()?;
        w.touch_vault();
        to_json(w.collection.connector(row.id)?)
    })
    .await
}

fn invalid_config(message: impl Into<text::Message>) -> ApiError {
    ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid_config", message)
}

/// The fields of the request of `POST /api/v1/connectors/nostr-lists`.
#[derive(Deserialize)]
pub(crate) struct NostrListsRequest {
    key: String,
}

/// Give the relay list and the server list of a key (ADR 0048 item 3).
/// The route needs no vault. The key is an `npub`, an `nsec` or 64
/// hexadecimal characters. With an `nsec`, the route keeps only the public
/// key.
pub(crate) async fn nostr_lists(
    State(shared): State<Shared>,
    Json(body): Json<NostrListsRequest>,
) -> ApiResult {
    let lookup_relays = lock(&shared)?.lookup_relays.clone();
    blocking_unlocked(move || {
        let text = body.key.trim();
        let public_key = if text.starts_with("nsec1") {
            studio_core::nostr_events::secret_key_parts(text)?.public_key
        } else {
            text.to_owned()
        };
        let ids = studio_core::nostr_events::key_ids(&public_key)?;
        let key = studio_core::nostr_events::parse_public_key(&ids.public_key)?;
        let lists = connector::key_lists(&key, &lookup_relays)?;
        Ok(Json(json!({
            "public_key": ids.public_key,
            "npub": ids.npub,
            "relays": lists.relays,
            "servers": lists.servers,
        })))
    })
    .await
}

/// The servers of a request, as http or https addresses with no `/` at the
/// end. An empty list gives 422 `invalid_config`. An address with another
/// scheme gives 422 `invalid_address`.
fn clean_servers(servers: &[String]) -> Result<Vec<String>, ApiError> {
    if servers.is_empty() {
        return Err(invalid_config(text::message("error-server-missing", &[]))
            .with_details(json!({ "field": "servers" })));
    }
    servers
        .iter()
        .map(|server| {
            let server = server.trim().trim_end_matches('/');
            check_http_address(server, "servers")?;
            Ok(server.to_owned())
        })
        .collect()
}

/// The relays of a request, as ws or wss addresses. An empty list or an
/// address with another scheme gives 422 `invalid_config`.
fn clean_relays(relays: &[String]) -> Result<Vec<String>, ApiError> {
    if relays.is_empty() {
        return Err(invalid_config(text::message("error-relay-missing", &[]))
            .with_details(json!({ "field": "relays" })));
    }
    relays
        .iter()
        .map(|relay| {
            let relay = relay.trim();
            let lower = relay.to_ascii_lowercase();
            if lower.starts_with("ws://") || lower.starts_with("wss://") {
                Ok(relay.to_owned())
            } else {
                Err(invalid_config(text::message("error-relay-address", &[]))
                    .with_details(json!({ "field": "relays" })))
            }
        })
        .collect()
}

/// The gateway of a request, as a host name in lowercase.
fn clean_gateway(gateway: &str) -> Result<String, ApiError> {
    let gateway = gateway.trim().to_ascii_lowercase();
    let ok = !gateway.is_empty()
        && !gateway.starts_with(['.', '-'])
        && !gateway.ends_with(['.', '-'])
        && gateway
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.');
    if ok {
        Ok(gateway)
    } else {
        Err(invalid_config(text::message("error-gateway", &[]))
            .with_details(json!({ "field": "gateway" })))
    }
}

/// The fields that nsite and Blossom hosts share.
struct NostrHost<'a> {
    name: &'a str,
    public_key: Option<&'a str>,
    signing: NewSigning,
    secret_key: Option<&'a str>,
    servers: Vec<String>,
}

/// The key of a new nsite or Blossom host, after the field checks.
struct HostKey {
    /// The public key as hexadecimal text.
    public_key: String,
    /// The secret key, with the signing `vault` only.
    parts: Option<studio_core::nostr_events::SecretKeyParts>,
}

/// Check the key fields of a new nsite or Blossom host (step 2 of ADR 0048).
///
/// With `vault`, `secret_key` must parse. A `public_key` that is not its
/// key gives 422 `key_mismatch`. With `signer`, `public_key` must parse
/// and `secret_key` must be absent.
fn check_host_key(host: &NostrHost<'_>) -> Result<HostKey, ApiError> {
    use studio_core::nostr_events::{key_ids, secret_key_parts};
    let given = match host.public_key.map(str::trim).filter(|k| !k.is_empty()) {
        Some(text) => Some(key_ids(text)?.public_key),
        None => None,
    };
    match host.signing {
        NewSigning::Vault => {
            let text = host
                .secret_key
                .filter(|k| !k.trim().is_empty())
                .ok_or_else(|| {
                    invalid_config(text::message("error-secret-key-empty", &[]))
                        .with_details(json!({ "field": "secret_key" }))
                })?;
            let parts = secret_key_parts(text)?;
            if given.is_some_and(|key| key != parts.public_key) {
                return Err(ApiError::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "key_mismatch",
                    "the secret key is not the key of the public key",
                ));
            }
            Ok(HostKey {
                public_key: parts.public_key.clone(),
                parts: Some(parts),
            })
        }
        NewSigning::Signer => {
            if host.secret_key.is_some() {
                return Err(invalid_config("a signer file host takes no secret key"));
            }
            let public_key = given
                .ok_or_else(|| invalid_config(text::message("error-public-key-empty", &[])))?;
            Ok(HostKey {
                public_key,
                parts: None,
            })
        }
    }
}

/// Add an nsite site (ADR 0048, ADR 0044). The steps are in this sequence:
/// the vault, the field checks, the connection, the secret in the vault,
/// and the collection row. When one step fails, the next steps do not
/// occur.
fn add_nsite_connector(
    w: &mut Workspace,
    body: &NewNsite,
    language: Language,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    require_vault_for(w, body.signing)?;
    let host = NostrHost {
        name: &body.name,
        public_key: body.public_key.as_deref(),
        signing: body.signing,
        secret_key: body.secret_key.as_deref(),
        servers: clean_servers(&body.servers)?,
    };
    let key = check_host_key(&host)?;
    let relays = clean_relays(&body.relays)?;
    let d = match (body.d.as_deref().map(str::trim), body.feed_id) {
        (Some(d), _) if !d.is_empty() => d.to_owned(),
        (_, Some(feed_id)) => {
            let guid = w.collection.feed(FeedId(feed_id))?.podcast_guid;
            let guid = guid.ok_or_else(|| {
                invalid_config(text::message("error-site-feed-guid", &[]))
                    .with_details(json!({ "field": "d" }))
            })?;
            studio_core::nostr_events::site_name_from_guid(&guid)
        }
        _ => {
            return Err(
                invalid_config(text::message("error-site-name-or-feed", &[]))
                    .with_details(json!({ "field": "d" })),
            );
        }
    };
    if !studio_core::nostr_events::valid_site_name(&d) {
        return Err(invalid_config(text::message("error-site-name", &[]))
            .with_details(json!({ "field": "d" })));
    }
    let gateway = clean_gateway(body.gateway.as_deref().unwrap_or(DEFAULT_GATEWAY))?;
    let title = body
        .title
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty());
    let config = json!({
        "public_key": &key.public_key,
        "d": d,
        "relays": relays,
        "servers": host.servers,
        "gateway": gateway,
        "signing": signing_text(body.signing),
        "title": title,
    })
    .to_string();
    // The host checks the configuration, and then it reads the manifest.
    let secret = key
        .parts
        .as_ref()
        .map(studio_core::nostr_events::SecretKeyParts::vault_json);
    let made = studio_core::connector::NsiteHost::from_config(
        &config,
        secret.as_deref().map(String::as_bytes),
        Signing::default(),
    )?
    .with_policy(&w.net_policy);
    let test = studio_core::host_test::run_with_input(
        &made,
        connector::NsiteHost::KIND,
        &w.web,
        studio_core::host_test::TestInput {
            file: None,
            signer_key: Some(&key.public_key),
        },
    );
    check_add_test(&test, connector::NsiteHost::KIND)?;
    add_nostr_row(
        w,
        studio_core::connector::NsiteHost::KIND,
        host.name,
        &config,
        secret.as_deref().map(String::as_bytes),
        &test,
        language,
    )
}

fn test_nsite(made: &studio_core::connector::NsiteHost) -> Result<(), ApiError> {
    let state = made.site_state()?;
    if state.relays.iter().all(|r| r.newest.is_err()) {
        // The policy refused each relay (ADR 0057).
        if let Some(refused) = state
            .relays
            .iter()
            .filter_map(|r| r.newest.as_ref().err())
            .find(|e| e.kind() == ConnectorErrorKind::NotPublic)
        {
            return Err(refused.clone().into());
        }
        return Err(ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "host_unavailable",
            "no relay answered",
        ));
    }
    Ok(())
}

/// Add a Blossom host (ADR 0048, ADR 0044). The steps are the steps of
/// [`add_nsite_connector`], with no relays and no manifest.
fn add_blossom_connector(
    w: &mut Workspace,
    body: &NewBlossom,
    language: Language,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    require_vault_for(w, body.signing)?;
    let host = NostrHost {
        name: &body.name,
        public_key: body.public_key.as_deref(),
        signing: body.signing,
        secret_key: body.secret_key.as_deref(),
        servers: clean_servers(&body.servers)?,
    };
    let key = check_host_key(&host)?;
    let config = json!({
        "public_key": key.public_key,
        "servers": host.servers,
        "signing": signing_text(body.signing),
    })
    .to_string();
    let secret = key
        .parts
        .as_ref()
        .map(studio_core::nostr_events::SecretKeyParts::vault_json);
    let made = connector::BlossomHost::from_config(
        &config,
        secret.as_deref().map(String::as_bytes),
        Vec::new(),
        Signing::default(),
    )?
    .with_policy(&w.net_policy);
    let test = studio_core::host_test::run(&made, connector::BlossomHost::KIND, &w.web);
    check_add_test(&test, connector::BlossomHost::KIND)?;
    add_nostr_row(
        w,
        studio_core::connector::BlossomHost::KIND,
        host.name,
        &config,
        secret.as_deref().map(String::as_bytes),
        &test,
        language,
    )
}

fn signing_text(signing: NewSigning) -> &'static str {
    match signing {
        NewSigning::Vault => "vault",
        NewSigning::Signer => "signer",
    }
}

/// Step 1 of the add routes of nsite and Blossom: the signing `vault`
/// needs the open vault.
fn require_vault_for(w: &Workspace, signing: NewSigning) -> Result<(), ApiError> {
    if signing == NewSigning::Vault && w.vault.is_none() {
        return Err(match w.vault_state() {
            crate::workspace::VaultState::Absent => ApiError::vault_required(),
            _ => ApiError::vault_locked(),
        });
    }
    Ok(())
}

/// Steps 4 and 5 of the add routes of nsite and Blossom: the secret goes
/// into the vault, and then the row goes into the collection. When a step
/// fails, the secret does not stay in the vault.
fn add_nostr_row(
    w: &mut Workspace,
    kind: &str,
    name: &str,
    config: &str,
    secret: Option<&[u8]>,
    test: &studio_core::host_test::HostTest,
    language: Language,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let secret_ref = secret.map(|_| format!("connector-{}", uuid::Uuid::new_v4()));
    if let (Some(secret), Some(secret_ref)) = (secret, &secret_ref) {
        let vault = w
            .vault
            .as_mut()
            .ok_or_else(|| ApiError::internal("the vault closed"))?;
        vault.put(secret_ref, secret)?;
    }
    let added = w.save_vault().and_then(|()| {
        w.collection
            .add_connector_with_test(kind, name, config, secret_ref.as_deref(), Some(test))
            .map_err(ApiError::from)
    });
    let id = match added {
        Ok(id) => id,
        Err(error) => {
            // The secret does not stay in the vault without a row.
            if let (Some(vault), Some(secret_ref)) = (w.vault.as_mut(), &secret_ref) {
                vault.remove(secret_ref);
                let _ = w.save_vault();
            }
            return Err(error);
        }
    };
    tested_connector(w, id, language)
}

/// Give the state of each relay of an nsite site (ADR 0044 item 6). The
/// answer has `consistent` and one entry for each relay.
pub(crate) async fn connector_site(State(shared): State<Shared>, Path(id): Path<i64>) -> ApiResult {
    blocking(shared, move |w| {
        let row = w.collection.connector(ConnectorId(id))?;
        if row.kind != studio_core::connector::NsiteHost::KIND {
            return Err(invalid_config("only an nsite file host has a site state"));
        }
        if row.secret_ref.is_some() && w.vault.is_none() {
            w.require_open_vault()?;
        }
        let state = connector::nsite_site_state(&row, w.vault.as_ref(), &w.net_policy)?;
        let relays: Vec<Value> = state
            .relays
            .iter()
            .map(|relay| match &relay.newest {
                Ok(manifest) => json!({
                    "url": relay.address,
                    "id": manifest.as_ref().map(|m| m.id.clone()),
                    "created_at": manifest.as_ref().map(|m| m.created_at),
                    "error": Value::Null,
                }),
                Err(error) => json!({
                    "url": relay.address,
                    "id": Value::Null,
                    "created_at": Value::Null,
                    "error": error.to_string(),
                }),
            })
            .collect();
        Ok(Json(
            json!({ "consistent": state.consistent, "relays": relays }),
        ))
    })
    .await
}

/// The configuration of an nsite or Blossom row with the new relays,
/// servers and gateway of a change (ADR 0048 item 3). Each field is
/// checked before the row changes. A field for a different kind gives 422
/// `invalid_config`.
fn changed_nostr_config(
    row: &ConnectorRow,
    body: &UpdateConnector,
) -> Result<Option<String>, ApiError> {
    use studio_core::connector::{BlossomHost, NsiteHost};
    let is_nsite = row.kind == NsiteHost::KIND;
    let is_blossom = row.kind == BlossomHost::KIND;
    if body.relays.is_some() && !is_nsite {
        return Err(invalid_config("only an nsite file host has relays"));
    }
    if body.gateway.is_some() && !is_nsite {
        return Err(invalid_config("only an nsite file host has a gateway"));
    }
    if body.servers.is_some() && !(is_nsite || is_blossom) {
        return Err(invalid_config(
            "only an nsite or Blossom file host has servers",
        ));
    }
    if body.relays.is_none() && body.gateway.is_none() && body.servers.is_none() {
        return Ok(None);
    }
    let mut config: Value =
        serde_json::from_str(&row.config).map_err(|e| ApiError::internal(e.to_string()))?;
    if let Some(relays) = &body.relays {
        config["relays"] = json!(clean_relays(relays)?);
    }
    if let Some(servers) = &body.servers {
        config["servers"] = json!(clean_servers(servers)?);
    }
    if let Some(gateway) = &body.gateway {
        config["gateway"] = json!(clean_gateway(gateway)?);
    }
    // The host checks the new configuration. The check needs no secret, so
    // it uses the signing `signer`.
    let mut probe = config.clone();
    probe["signing"] = json!("signer");
    let probe = probe.to_string();
    if is_nsite {
        NsiteHost::from_config(&probe, None, Signing::default())?;
    } else {
        BlossomHost::from_config(&probe, None, Vec::new(), Signing::default())?;
    }
    Ok(Some(config.to_string()))
}

pub(crate) async fn add_connector(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
    Json(body): Json<NewConnector>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        let (name, root, base_url) = match body {
            NewConnector::Local {
                name,
                root,
                base_url,
            } => {
                // A local folder host reads and writes folders of the server
                // computer (ADR 0204 item 46).
                if w.rules.is_some() {
                    let message = text::message("error-server-no-local-host", &[]);
                    return Err(not_on_server(message));
                }
                (name, root, base_url)
            }
            NewConnector::S3(body) => return add_s3_connector(w, &body, language),
            NewConnector::Sftp(body) => return add_sftp_connector(w, &body, language),
            NewConnector::Nsite(body) => return add_nsite_connector(w, &body, language),
            NewConnector::Blossom(body) => return add_blossom_connector(w, &body, language),
            NewConnector::Temporary {} => return add_temporary_connector(w, language),
            NewConnector::Manual {
                name,
                keeps_address_on_replace,
                keeps_names,
                base_url,
                root,
            } => {
                if root.is_some() && w.rules.is_some() {
                    let message = text::message("error-server-no-upload-folder", &[]);
                    return Err(not_on_server(message));
                }
                let root = root
                    .filter(|root| !root.trim().is_empty())
                    .map(|root| expand_home(root.trim()));
                if let Some(root) = &root {
                    if !std::path::Path::new(root).is_absolute() {
                        return Err(invalid_config(text::message("error-folder-full-path", &[])));
                    }
                    make_default_host_folder(root, library::default_host_root().as_deref())?;
                    if !std::path::Path::new(root).is_dir() {
                        return Err(invalid_config(text::message("error-upload-folder", &[])));
                    }
                    check_folder_readable(root)?;
                }
                let base_url = base_url.filter(|url| !url.trim().is_empty());
                if let Some(url) = &base_url {
                    check_http_address(url, "public_address")?;
                }
                let config = connector::ManualHostConfig {
                    keeps_address_on_replace: keeps_names || keeps_address_on_replace,
                    keeps_names,
                    base_url: if keeps_names { base_url } else { None },
                    root: root.map(std::path::PathBuf::from),
                };
                let host = connector::ManualHost::new(config);
                let test = studio_core::host_test::run(&host, connector::MANUAL_KIND, &w.web);
                check_add_test(&test, connector::MANUAL_KIND)?;
                let id = w.collection.add_connector_with_test(
                    connector::MANUAL_KIND,
                    &name,
                    &host.config(),
                    None,
                    (!test.rows.is_empty()).then_some(&test),
                )?;
                return added_folder_connector(w, id, language);
            }
        };
        let root = expand_home(root.trim());
        if !std::path::Path::new(&root).is_absolute() {
            return Err(invalid_config(text::message("error-folder-full-path", &[])));
        }
        make_default_host_folder(&root, library::default_host_root().as_deref())?;
        if !std::path::Path::new(&root).is_dir() {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "folder_not_found",
                text::message(
                    "error-folder-not-found",
                    &[("path", TextValue::Text(&root))],
                ),
            ));
        }
        check_folder_readable(&root)?;
        let base_url = base_url.filter(|u| !u.trim().is_empty());
        let folder = LocalFolder::new(root, base_url);
        let test = studio_core::host_test::run(&folder, LocalFolder::KIND, &w.web);
        check_add_test(&test, LocalFolder::KIND)?;
        let id = w.collection.add_connector_with_test(
            LocalFolder::KIND,
            &name,
            &folder.config(),
            None,
            Some(&test),
        )?;
        added_folder_connector(w, id, language)
    })
    .await
}

fn check_folder_readable(root: &str) -> Result<(), ApiError> {
    std::fs::read_dir(root).map(|_| ()).map_err(|_| {
        ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "folder_unreadable",
            text::message("error-folder-unreadable", &[]),
        )
    })
}

/// Make the default folder of the pages when the user chooses it (ADR 0122
/// item 2). Each other missing folder stays missing, so that a typing error
/// makes no folder. `default` is the default folder of `GET /library`.
pub(crate) fn make_default_host_folder(
    root: &str,
    default: Option<&std::path::Path>,
) -> Result<(), ApiError> {
    let Some(default) = default else {
        return Ok(());
    };
    if std::path::Path::new(root) != default {
        return Ok(());
    }
    std::fs::create_dir_all(default)
        .map_err(|e| ApiError::internal(format!("{}: {e}", default.display())))
}

/// The host environment for `apply_folder_address`. The route gives the
/// fields of the workspace one at a time, because the call also borrows the
/// collection of the workspace (ADR 0122 item 9).
fn folder_address_env<'a>(
    vault: Option<&'a studio_core::vault::OpenVault>,
    policy: &studio_core::net::NetPolicy,
    temporary_root: Option<std::path::PathBuf>,
) -> studio_core::connector::HostEnv<'a> {
    studio_core::connector::HostEnv {
        vault,
        policy: policy.clone(),
        temporary_root,
        ..studio_core::connector::HostEnv::default()
    }
}

/// Add the temporary area of a server (ADR 0122 items 3 and 9). The
/// account has one area only. The folder is made with the workspace.
fn add_temporary_connector(
    w: &Workspace,
    language: Language,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    if w.rules.is_none() {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "not_on_desktop",
            "the temporary area is only on a server",
        ));
    }
    if w.collection
        .connectors()?
        .iter()
        .any(|row| row.kind == connector::TEMPORARY_KIND)
    {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "temporary_exists",
            "the account has a temporary area already",
        ));
    }
    let id = w.collection.add_connector(
        connector::TEMPORARY_KIND,
        DefaultName::TemporaryArea.stored(),
        "{}",
        None,
    )?;
    let row = w.collection.connector(id)?;
    Ok((StatusCode::CREATED, Json(shown_connector(&row, language)?)))
}

/// The refusal of a function of the desktop only (ADR 0204 items 46 and 47).
fn not_on_server(message: impl Into<text::Message>) -> ApiError {
    ApiError::new(StatusCode::FORBIDDEN, "not_on_server", message)
}

/// Replace a leading `~` with the home folder of the user that runs Studio.
pub(crate) fn expand_home(path: &str) -> String {
    let home = directories::BaseDirs::new().map(|dirs| dirs.home_dir().to_path_buf());
    match (path, home) {
        ("~", Some(home)) => home.to_string_lossy().into_owned(),
        (p, Some(home)) if p.starts_with("~/") => home.join(&p[2..]).to_string_lossy().into_owned(),
        (p, _) => p.to_owned(),
    }
}

/// Give the totals and the selected files for a file host backup.
pub(crate) async fn host_backup_plan(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    RequestLanguage(language): RequestLanguage,
) -> ApiResult {
    blocking(shared, move |w| {
        let host = w.collection.connector(ConnectorId(id))?;
        let folder = if w.rules.is_none() {
            w.collection.host_backup_folder(host.id)?
        } else {
            None
        };
        Ok(Json(backup_view(w, &host, folder.as_deref(), language)?))
    })
    .await
}

/// The plan of a backup with its folder, as the sheet shows it.
fn backup_view(
    w: &Workspace,
    host: &ConnectorRow,
    folder: Option<&std::path::Path>,
    language: Language,
) -> Result<Value, ApiError> {
    let manifest = folder
        .map(|path| backup_manifest(w, host, path))
        .transpose()?;
    let plan = backup_plan(w, host, manifest.as_ref().zip(folder))?;
    let mut shown =
        serde_json::to_value(&plan).map_err(|error| ApiError::internal(error.to_string()))?;
    shown["warning"] = json!(plan.warning(language));
    Ok(json!({ "plan": shown, "folder": folder, "server": w.rules.is_some() }))
}

/// Copy a host on the desktop or make a server ZIP ticket.
pub(crate) async fn host_backup_save(
    State(shared): State<Shared>,
    saved: Option<Extension<crate::SavedExports>>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let host = w.collection.connector(ConnectorId(id))?;
        let date = host_backup::date(crate::announcer::now());
        if w.rules.is_some() {
            return backup_ticket(w, &host, &date);
        }
        let folder = w.collection.host_backup_folder(host.id)?.ok_or_else(|| {
            ApiError::new(
                StatusCode::CONFLICT,
                "backup_folder_missing",
                text::message("error-backup-select", &[]),
            )
        })?;
        let folder = checked_backup_folder(w, &folder)?;
        let mut manifest = backup_manifest(w, &host, &folder)?;
        let result = if host.kind == connector::MANUAL_KIND {
            let manual = host_backup::ManualBackup::open(&w.collection, &w.hosts()?, &host)?;
            let plan = manual.plan(Some((&manifest, &folder)))?;
            host_backup::copy_to_folder(
                |file| manual.read(file, |id| host_backup::session_bytes(&w.collection, id)),
                &plan,
                &folder,
                &mut manifest,
                &date,
            )?
        } else {
            let connector = w.connector_of(&host)?;
            let root = w.host_folder(&host);
            let plan = host_backup::plan(connector.as_ref(), Some((&manifest, &folder)))?;
            host_backup::copy_to_folder(
                |file| file.read_in(connector.as_ref(), root.as_deref()),
                &plan,
                &folder,
                &mut manifest,
                &date,
            )?
        };
        if let Some(Extension(saved)) = saved {
            saved.record(folder.clone()).map_err(ApiError::internal)?;
        }
        Ok(Json(
            json!({ "folder": folder, "copied": result.copied, "errors": result.errors }),
        ))
    })
    .await
}

fn backup_plan(
    w: &Workspace,
    host: &ConnectorRow,
    manifest: Option<(&host_backup::Manifest, &std::path::Path)>,
) -> Result<host_backup::BackupPlan, ApiError> {
    if host.kind == connector::MANUAL_KIND {
        let manual = host_backup::ManualBackup::open(&w.collection, &w.hosts()?, host)?;
        Ok(manual.plan(manifest)?)
    } else {
        Ok(host_backup::plan(w.connector_of(host)?.as_ref(), manifest)?)
    }
}

fn backup_manifest(
    w: &Workspace,
    host: &ConnectorRow,
    folder: &std::path::Path,
) -> Result<host_backup::Manifest, ApiError> {
    let folder = checked_backup_folder(w, folder)?;
    // Technical choice: Use the collection and host ID to identify the owner of a backup folder.
    let collection = w
        .data_dir
        .canonicalize()
        .map_err(|error| ApiError::internal(error.to_string()))?;
    let owner = manual_upload::sha256(format!("{}:{}", collection.display(), host.id.0).as_bytes());
    Ok(host_backup::Manifest::load(&folder, &owner)?)
}

fn checked_backup_folder(
    w: &Workspace,
    path: &std::path::Path,
) -> Result<std::path::PathBuf, ApiError> {
    let error = |message| {
        ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_backup_folder",
            message,
        )
    };
    let folder = path
        .canonicalize()
        .map_err(|_| error(text::message("error-backup-not-found", &[])))?;
    if !folder.is_dir() {
        return Err(error(text::message("error-backup-not-folder", &[])));
    }
    // Technical choice: Keep the backup outside the collection, library and each file host folder.
    let mut protected = vec![w.data_dir.clone()];
    protected.extend(w.collection.library_root()?);
    for row in w.collection.connectors()? {
        if matches!(
            row.kind.as_str(),
            LocalFolder::KIND | connector::MANUAL_KIND
        ) {
            let config: Value = serde_json::from_str(&row.config)
                .map_err(|error| ApiError::internal(error.to_string()))?;
            protected.extend(config["root"].as_str().map(std::path::PathBuf::from));
        }
    }
    if protected
        .iter()
        .filter_map(|root| root.canonicalize().ok())
        .any(|root| folder.starts_with(&root) || root.starts_with(&folder))
    {
        return Err(error(text::message("error-backup-inside", &[])));
    }
    Ok(folder)
}

/// Make a backup ZIP ticket at the earlier download route.
// Technical choice: Keep the earlier URL. It works in each shell.
pub(crate) async fn host_zip(State(shared): State<Shared>, Path(id): Path<i64>) -> ApiResult {
    blocking(shared, move |w| {
        let host = w.collection.connector(ConnectorId(id))?;
        backup_ticket(w, &host, &host_backup::date(crate::announcer::now()))
    })
    .await
}

fn backup_ticket(w: &mut Workspace, host: &ConnectorRow, date: &str) -> ApiResult {
    let plan = backup_plan(w, host, None)?;
    let file_name = host_backup::zip_name(&host.name, date);
    let ticket = w.tickets.issue_host_backup(
        host.id.0,
        plan,
        file_name.clone(),
        std::time::Instant::now(),
    )?;
    Ok(Json(json!({ "ticket": ticket, "file_name": file_name })))
}

/// The body of the request that selects a backup folder.
#[derive(Deserialize)]
pub(crate) struct BackupFolder {
    path: Option<String>,
}

/// Select and keep a backup folder. A typed path or the system folder picker gives the folder.
// Technical choice: A shell with no picker, such as `studio-desktop`, gets the folder as a typed path.
pub(crate) async fn host_backup_folder(
    Extension(shared): Extension<Shared>,
    Extension(picker): Extension<Option<crate::FolderPicker>>,
    Path(id): Path<i64>,
    RequestLanguage(language): RequestLanguage,
    body: Option<Json<BackupFolder>>,
) -> ApiResult {
    let typed = body
        .and_then(|Json(body)| body.path)
        .map(|path| path.trim().to_owned())
        .filter(|path| !path.is_empty());
    let start = blocking(shared.clone(), move |w| {
        if w.rules.is_some() {
            return Err(not_on_server(text::message("error-server-no-picker", &[])));
        }
        Ok(w.collection
            .host_backup_folder(ConnectorId(id))?
            .or_else(|| directories::BaseDirs::new().map(|dirs| dirs.home_dir().to_path_buf()))
            .unwrap_or_default())
    })
    .await?;
    let invalid = |message| {
        ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_backup_folder",
            message,
        )
    };
    let folder = if let Some(text) = typed {
        let path = std::path::PathBuf::from(text);
        if !path.is_absolute() {
            return Err(invalid(text::message("error-folder-full-path", &[])));
        }
        path
    } else {
        let picker = picker.ok_or_else(|| invalid(text::message("error-folder-full-path", &[])))?;
        let Some(folder) = picker(start).await else {
            return Ok(Json(json!({ "folder": null })));
        };
        folder
    };
    blocking(shared, move |w| {
        let host = w.collection.connector(ConnectorId(id))?;
        let folder = checked_backup_folder(w, &folder)?;
        // Read the plan first. A failed read keeps the earlier folder.
        let view = backup_view(w, &host, Some(&folder), language)?;
        w.collection.set_host_backup_folder(host.id, &folder)?;
        Ok(Json(view))
    })
    .await
}

/// Show the desktop folder of a file host.
pub(crate) async fn show_host_folder(
    State(shared): State<Shared>,
    reveal: Option<axum::Extension<crate::FolderReveal>>,
    Path(id): Path<i64>,
) -> ApiResult {
    let reveal = reveal
        .ok_or_else(|| not_on_server(text::message("error-server-no-folder-command", &[])))?;
    let path = blocking(shared, move |w| {
        let host = w.collection.connector(ConnectorId(id))?;
        if !["local", "manual"].contains(&host.kind.as_str()) {
            return Err(ApiError::new(
                StatusCode::NOT_FOUND,
                "not_found",
                "This file host has no desktop folder.",
            ));
        }
        let config: Value =
            serde_json::from_str(&host.config).map_err(|e| ApiError::internal(e.to_string()))?;
        let root = config["root"].as_str().ok_or_else(|| {
            ApiError::new(
                StatusCode::NOT_FOUND,
                "not_found",
                "This file host has no desktop folder.",
            )
        })?;
        std::path::Path::new(root)
            .canonicalize()
            .map_err(|e| ApiError::internal(e.to_string()))
    })
    .await?;
    blocking_unlocked(move || {
        reveal(path).map_err(ApiError::internal)?;
        Ok(Json(json!({})))
    })
    .await
}

struct HostLayoutMove {
    plans: std::collections::HashMap<FeedId, ReleaseMovePlan>,
    feed_paths: std::collections::HashMap<FeedId, String>,
}

fn host_layout_move_plan(
    w: &Workspace,
    hosts: &Hosts,
    id: ConnectorId,
    layout: &studio_core::host_layout::Layout,
) -> Result<HostLayoutMove, ApiError> {
    use studio_core::host_layout;
    let mut reserved = std::collections::HashSet::new();
    let mut plans = std::collections::HashMap::new();
    let mut feed_paths = std::collections::HashMap::new();
    let manual = hosts.get(id)?.is_manual();
    let mut reserve = |path: &str| -> Result<(), ApiError> {
        if !reserved.insert(path.to_owned()) {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "file_exists",
                text::message("error-same-layout-path", &[("path", TextValue::Text(path))]),
            ));
        }
        Ok(())
    };
    for row in w.collection.feeds()? {
        let mut plan = release_move_plan_with_layout(w, hosts, &row, id, Some(layout))?;
        plan.feed_moves = false;
        plan.default_changes = false;
        for file in &plan.files {
            reserve(&file.to_path)?;
        }
        if row.connector_id == Some(id) {
            let path = host_layout::paths(&w.collection, &row, layout, "")?.0;
            reserve(&path)?;
            if Some(path.as_str()) != row.path.as_deref() {
                if !manual && hosts.get(id)?.stat(&path)?.is_some() {
                    return Err(ApiError::new(
                        StatusCode::CONFLICT,
                        "file_exists",
                        text::message("error-path-used", &[("path", TextValue::Text(&path))]),
                    ));
                }
                feed_paths.insert(row.id, path);
            }
        }
        if plan.moves_files() || feed_paths.contains_key(&row.id) {
            plans.insert(row.id, plan);
        }
    }
    Ok(HostLayoutMove { plans, feed_paths })
}

fn layout_change_error(error: studio_core::host_layout::LayoutError) -> ApiError {
    use studio_core::host_layout::LayoutError;
    match error {
        LayoutError::PublicFiles => {
            ApiError::new(StatusCode::CONFLICT, "layout_public", error.message())
        }
        LayoutError::InvalidPattern => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_layout",
            error.message(),
        ),
        LayoutError::Collection(error) => error.into(),
    }
}

fn change_host_layout(
    w: &Workspace,
    id: ConnectorId,
    layout: &studio_core::host_layout::Layout,
    language: Language,
) -> ApiResult {
    use studio_core::host_layout;
    host_layout::check_change(&w.collection, id, layout).map_err(layout_change_error)?;
    let host = w.collection.connector(id)?;
    let config: Value =
        serde_json::from_str(&host.config).map_err(|e| ApiError::internal(e.to_string()))?;
    if host.kind == "manual" && config["keeps_names"] != true {
        host_layout::select(&w.collection, id, layout).map_err(layout_change_error)?;
        return Ok(Json(json!({ "changed": true })));
    }
    let hosts = w.hosts()?;
    let manual = hosts.get(id)?.is_manual();
    inventory::scan(&w.collection, &hosts, id)?;
    let HostLayoutMove { plans, feed_paths } = host_layout_move_plan(w, &hosts, id, layout)?;
    host_layout::check_change(&w.collection, id, layout).map_err(layout_change_error)?;
    let mut ids: Vec<_> = plans.keys().copied().collect();
    ids.sort_by_key(|id| id.0);
    let operation = RecipientOperation::MoveReleases {
        from: id.0,
        to: id.0,
        from_name: host.name.clone(),
        to_name: host.name,
        delete_later: true,
        wait_days: 0,
    };
    let previous = w.collection.host_layout_values(id)?.0;
    w.collection.catalog_transaction(|| -> ApiResult {
        let set = change_set::make_move_change_set(
            &w.collection,
            &mut |feed| ensure_draft(w, feed).map_err(|e| e.coded()),
            &mut |feed| {
                let plan = &plans[&feed];
                let applied = (|| -> Result<(), ApiError> {
                    apply_release_move(w, &hosts, feed, plan, None, false)?;
                    if hosts.get(id)?.is_manual() {
                        for file in &plan.files {
                            w.collection.add_draft_operation(
                                feed,
                                DraftOperationKind::Copy,
                                Some(file.file.id),
                                id,
                                &file.to_path,
                            )?;
                        }
                    }
                    for file in plan.files.iter().filter(|_| !manual) {
                        for old in &file.old_copies {
                            w.collection.add_draft_operation(
                                feed,
                                DraftOperationKind::Delete,
                                None,
                                id,
                                &old.path,
                            )?;
                        }
                    }
                    if let Some(path) = feed_paths.get(&feed) {
                        let row = w.collection.feed(feed)?;
                        let written =
                            row.last_version.is_some() || w.collection.feed_write(feed)?.is_some();
                        w.collection.set_draft_feed_move(feed, id, path, None)?;
                        if let Some(old) = row.path.filter(|_| !manual && written) {
                            w.collection.add_draft_operation(
                                feed,
                                DraftOperationKind::Delete,
                                None,
                                id,
                                &old,
                            )?;
                        }
                    }
                    Ok(())
                })();
                Ok(match applied {
                    Ok(()) => change_set::moved(feed_paths.contains_key(&feed), plan.files.len()),
                    Err(error) => change_set::cannot_move(error.coded()),
                })
            },
            &operation,
            &ids,
        )?;
        w.collection.set_setting(
            &format!("host_layout_change_{}", set.id),
            &json!({"host":id.0,"previous":previous}),
        )?;
        host_layout::select(&w.collection, id, layout).map_err(layout_change_error)?;
        Ok(Json(change_set_json(w, &set, language)))
    })
}

#[derive(Deserialize)]
pub(crate) struct FolderMoveRequest {
    root: String,
}

fn folder_move_error(error: &connector::ConnectorError) -> ApiError {
    let status = match error.kind() {
        connector::ConnectorErrorKind::Conflict => StatusCode::CONFLICT,
        connector::ConnectorErrorKind::InvalidConfig
        | connector::ConnectorErrorKind::InvalidPath => StatusCode::UNPROCESSABLE_ENTITY,
        _ => StatusCode::BAD_GATEWAY,
    };
    if status == StatusCode::BAD_GATEWAY {
        return ApiError::new(
            status,
            "folder_move_failed",
            text::message("error-folder-move-failed", &[]),
        )
        .with_details(json!({"detail": error.to_string()}));
    }
    ApiError::new(status, "folder_move_failed", error.message())
}

/// The new folder of a move is an absolute path, as for a new folder file host.
fn folder_move_root(root: &str) -> Result<String, ApiError> {
    let root = expand_home(root.trim());
    if std::path::Path::new(&root).is_absolute() {
        Ok(root)
    } else {
        Err(invalid_config(text::message("error-folder-full-path", &[])))
    }
}

fn folder_move_host(row: &ConnectorRow) -> Result<LocalFolder, ApiError> {
    if row.kind != LocalFolder::KIND {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_config",
            text::message("error-folder-host-only", &[]),
        ));
    }
    let config: Value =
        serde_json::from_str(&row.config).map_err(|error| ApiError::internal(error.to_string()))?;
    let root = config["root"]
        .as_str()
        .ok_or_else(|| ApiError::internal("The file host has no folder."))?;
    Ok(LocalFolder::new(
        root,
        config["base_url"].as_str().map(str::to_owned),
    ))
}

/// Give the paths and the message for a folder change (ADR 0348).
pub(crate) async fn connector_folder_move_plan(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    RequestLanguage(language): RequestLanguage,
    Json(body): Json<FolderMoveRequest>,
) -> ApiResult {
    blocking(shared, move |w| {
        let row = w.collection.connector(ConnectorId(id))?;
        let host = folder_move_host(&row)?;
        let root = folder_move_root(&body.root)?;
        to_json(
            host.plan_folder_move(std::path::Path::new(&root), language)
                .map_err(|error| folder_move_error(&error))?,
        )
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct UpdateConnector {
    name: Option<String>,
    root: Option<String>,
    base_url: Option<String>,
    host_key: Option<String>,
    relays: Option<Vec<String>>,
    servers: Option<Vec<String>>,
    gateway: Option<String>,
    folder_layout: Option<studio_core::host_layout::Layout>,
}

#[derive(Deserialize)]
pub(crate) struct KeepConnector {
    name: String,
}

/// Keep the files of an area without a time limit (ADR 0360 item 9).
pub(crate) async fn keep_connector(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
    Path(id): Path<i64>,
    Json(body): Json<KeepConnector>,
) -> ApiResult {
    blocking(shared, move |w| {
        if w.rules.is_none() {
            return Err(ApiError::new(
                StatusCode::FORBIDDEN,
                "not_on_desktop",
                "You can keep a temporary area only on a server.",
            ));
        }
        let id = ConnectorId(id);
        let row = w.collection.connector(id)?;
        if row.kind != connector::TEMPORARY_KIND {
            return Err(invalid_config("You can keep only a temporary area."));
        }
        if crate::temporary::is_expired(&row) {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "temporary_expired",
                text::message("error-temporary-host-expired", &[]),
            ));
        }
        let name = DefaultName::TemporaryArea.to_store(body.name.trim(), language);
        if name.is_empty() {
            return Err(invalid_config(text::message("error-host-name", &[])));
        }
        let mut config: Value =
            serde_json::from_str(&row.config).map_err(|e| ApiError::internal(e.to_string()))?;
        if connector_base_url(config["base_url"].as_str().unwrap_or_default())?.is_none() {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_address",
                text::message("error-final-address", &[]),
            ));
        }
        config["kept"] = Value::Bool(true);
        w.collection
            .keep_temporary_connector(id, &name, &config.to_string())?;
        Ok(Json(shown_connector(
            &w.collection.connector(id)?,
            language,
        )?))
    })
    .await
}

/// Change the name or the public address of a connector (ADR 0021,
/// ADR 0036 item 11). The caller can send one field or both.
///
/// A folder, S3 or SFTP host with written feeds keeps its public address.
/// An invalid public address gives 422 `invalid_address`.
#[expect(
    clippy::too_many_lines,
    reason = "each changed field of a file host has its own check"
)]
pub(crate) async fn update_connector(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
    Path(id): Path<i64>,
    Json(body): Json<UpdateConnector>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = ConnectorId(id);
        let row = w.collection.connector(id)?;
        if connector::is_kept_temporary(&row)
            && body
                .base_url
                .as_ref()
                .is_some_and(|url| url.trim().is_empty())
        {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_address",
                text::message("error-folder-address", &[]),
            ));
        }
        if body
            .base_url
            .as_deref()
            .is_some_and(|url| url.trim().is_empty())
            && host_moves_with_address(&row)
            && studio_core::address::folder_url(&row).is_some()
            && !studio_core::address::written_host_feeds(&w.collection, id)?.is_empty()
        {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "host_has_written_feeds",
                text::message("error-host-written-feeds", &[]),
            ));
        }
        if let Some(layout) = &body.folder_layout {
            return change_host_layout(w, id, layout, language);
        }
        // The new host key is checked first, so that a refusal changes nothing.
        if let Some(host_key) = &body.host_key {
            accept_host_key(w, &row, host_key)?;
        }
        let row = w.collection.connector(id)?;
        // The new relays, servers and gateway are checked before a change.
        let new_config = changed_nostr_config(&row, &body)?;
        if body.gateway.is_some() && row.secret_ref.is_some() && w.vault.is_none() {
            w.require_open_vault()?;
        }
        if let Some(root) = &body.root {
            let host = folder_move_host(&row)?;
            if let Some(base_url) = &body.base_url {
                connector_base_url(base_url)?;
            }
            let root = folder_move_root(root)?;
            // ADR 0348 item 3: copy and compare, save the new folder, then
            // delete the earlier files. A failure before the save keeps the
            // earlier folder with each file.
            let copied = host
                .copy_to_folder(std::path::Path::new(&root))
                .map_err(|error| folder_move_error(&error))?;
            let mut config: Value = serde_json::from_str(&row.config)
                .map_err(|error| ApiError::internal(error.to_string()))?;
            config["root"] = json!(root);
            w.collection.set_connector_config(id, &config.to_string())?;
            if let Err(error) = copied.remove_sources() {
                // The new folder has each file. A copy that stays in the
                // earlier folder does no harm.
                eprintln!("studio: a file of the earlier folder stays: {error}");
            }
        }
        let row = w.collection.connector(id)?;
        // The new address is checked before the name, so that a refusal
        // changes nothing.
        if let Some(base_url) = &body.base_url {
            connector_base_url(base_url)?;
        }
        if let Some(name) = &body.name {
            if row.kind == connector::TEMPORARY_KIND {
                let name = DefaultName::TemporaryArea.to_store(name, language);
                w.collection.set_connector_name(id, &name)?;
            } else {
                w.collection.set_connector_name(id, name)?;
            }
        }
        let mut linked = Vec::new();
        if let Some(base_url) = &body.base_url {
            if let Some(mut review) = connector_address_move(w, &row, base_url, language)? {
                put_linked_feeds(&mut review, &[]);
                return Ok(Json(review));
            }
            set_connector_base_url(w, &row, base_url)?;
            // A new public address gives each feed with a placeholder GUID
            // its real GUID (ADR 0122 item 8).
            assign_real_guids_of_all(w)?;
            linked = studio_core::address::link_host_feeds(&w.collection, id)?;
            studio_core::host_layout::detect(&w.collection, id)?;
        }
        if let Some(config) = &new_config {
            w.collection.set_connector_config(id, config)?;
            if body.gateway.is_some() {
                // A new gateway changes the address of each linked feed.
                let env = folder_address_env(w.vault.as_ref(), &w.net_policy, w.temporary_root());
                studio_core::address::apply_folder_address(&mut w.collection, id, &env)?;
            }
        }
        // A change of the host can change a secret. The grant vaults of the
        // feeds that use the host are made again (ADR 0058 item 7).
        for feed in w.collection.feeds()? {
            if feed.connector_id == Some(id) {
                w.sync_grant_vaults();
            }
        }
        let mut data = shown_connector(&w.collection.connector(id)?, language)?;
        if body.base_url.is_some() {
            put_linked_feeds(&mut data, &linked_feed_rows(&w.collection, linked)?);
        }
        Ok(Json(data))
    })
    .await
}

fn host_moves_with_address(row: &ConnectorRow) -> bool {
    [LocalFolder::KIND, S3Bucket::KIND, SftpHost::KIND].contains(&row.kind.as_str())
}

fn connector_address_move(
    w: &Workspace,
    row: &ConnectorRow,
    base_url: &str,
    language: Language,
) -> Result<Option<Value>, ApiError> {
    let Some(new_url) = connector_base_url(base_url)? else {
        return Ok(None);
    };
    if !host_moves_with_address(row) {
        return Ok(None);
    }
    let Some(previous) = studio_core::address::folder_url(row) else {
        return Ok(None);
    };
    if previous.trim_end_matches('/') == new_url.trim_end_matches('/') {
        return Ok(None);
    }
    let ids = studio_core::address::written_host_feeds(&w.collection, row.id)?;
    if ids.is_empty() {
        return Ok(None);
    }
    studio_core::address::check_host_address_move(&w.collection, row.id, &new_url)?;
    let operation = RecipientOperation::MoveReleases {
        from: row.id.0,
        to: row.id.0,
        from_name: previous,
        to_name: new_url.clone(),
        delete_later: false,
        wait_days: 0,
    };
    w.collection.catalog_transaction(|| {
        let set = change_set::make_move_change_set(
            &w.collection,
            &mut |feed| ensure_draft(w, feed).map_err(|error| error.coded()),
            &mut |feed| {
                studio_core::address::prepare_host_address_move(&w.collection, feed, &new_url)?;
                Ok(change_set::moved(true, 0))
            },
            &operation,
            &ids,
        )?;
        Ok(Some(change_set_json(w, &set, language)))
    })
}

/// Give each feed with a placeholder GUID its real GUID, when its file host
/// now gives a public address (ADR 0122 item 8). A feed with no such host
/// keeps its placeholder. The hosted copies in the library name the feeds
/// that have a link to a placeholder (ADR 0122 item 8).
fn assign_real_guids_of_all(w: &Workspace) -> Result<(), ApiError> {
    let hosts = w.hosts()?;
    let library = w.library().ok();
    let ids: Vec<FeedId> = w.collection.feeds()?.iter().map(|row| row.id).collect();
    pipeline::assign_real_guids(&w.collection, &hosts, library.as_ref(), &ids)?;
    Ok(())
}

/// Accept a new host key for an SFTP host (ADR 0047 item 3). The server
/// must give the same fingerprint at this time. If it gives a different
/// fingerprint, the route gives 409 `host_key_mismatch`, and the row does
/// not change.
fn accept_host_key(w: &mut Workspace, row: &ConnectorRow, host_key: &str) -> Result<(), ApiError> {
    let invalid = |message: text::Message| {
        ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid_config", message)
    };
    if row.kind != SftpHost::KIND {
        return Err(invalid("only an SFTP file host has a host key".into()));
    }
    let host_key = host_key.trim();
    if !host_key.starts_with("SHA256:") {
        return Err(invalid(text::message("error-host-key-form", &[])));
    }
    let mut config: SftpConfig =
        serde_json::from_str(&row.config).map_err(|e| ApiError::internal(e.to_string()))?;
    let seen = SftpHost::fingerprint_of(&config.host, config.port, &w.net_policy)?;
    if seen != host_key {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "host_key_mismatch",
            text::message("error-host-key-seen", &[("key", TextValue::Text(&seen))]),
        ));
    }
    config.host_key = seen;
    let text = serde_json::to_string(&config).map_err(|e| ApiError::internal(e.to_string()))?;
    w.collection.set_connector_config(row.id, &text)?;
    Ok(())
}

/// Set or remove the public address of a file host (ADR 0366 item 44).
fn set_connector_base_url(
    w: &mut Workspace,
    row: &ConnectorRow,
    base_url: &str,
) -> Result<(), ApiError> {
    let manual_names = row.kind == connector::MANUAL_KIND
        && serde_json::from_str::<connector::ManualHostConfig>(&row.config)
            .is_ok_and(|config| config.keeps_names);
    if ![
        LocalFolder::KIND,
        S3Bucket::KIND,
        SftpHost::KIND,
        connector::TEMPORARY_KIND,
    ]
    .contains(&row.kind.as_str())
        && !manual_names
    {
        return Ok(());
    }
    let new_url = connector_base_url(base_url)?;
    let mut config: Value =
        serde_json::from_str(&row.config).map_err(|e| ApiError::internal(e.to_string()))?;
    config["base_url"] = new_url.map_or(Value::Null, Value::String);
    // Only a local folder can have an inferred address.
    if row.kind == LocalFolder::KIND {
        config["base_url_inferred"] = Value::Bool(false);
    }
    w.collection
        .set_connector_config(row.id, &config.to_string())?;
    let env = folder_address_env(w.vault.as_ref(), &w.net_policy, w.temporary_root());
    studio_core::address::apply_folder_address(&mut w.collection, row.id, &env)?;
    if let Some(base) = config["base_url"].as_str()
        && studio_core::address::folder_url(row)
            .is_some_and(|old| old.trim_end_matches('/') != base.trim_end_matches('/'))
    {
        studio_core::address::update_unwritten_host_addresses(&w.collection, row.id, base)?;
    }
    Ok(())
}

fn connector_base_url(base_url: &str) -> Result<Option<String>, ApiError> {
    let trimmed = base_url.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let lower = trimmed.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_address",
            text::message("error-address-http-public", &[]),
        )
        .with_details(json!({ "field": "public_address" })));
    }
    if studio_core::web::host_of(trimmed).is_none() {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_address",
            text::message("error-address-host-public", &[]),
        ));
    }
    Ok(Some(trimmed.to_owned()))
}

/// The feeds of the collection. Each row has its draft state and its cover
/// image (ADR 0345 item 38, task 026a).
#[expect(
    clippy::too_many_lines,
    reason = "Feed rows combine stored fields and derived feed values."
)]
pub(crate) async fn list_feeds(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
) -> ApiResult {
    blocking(shared, move |w| {
        let expired = crate::temporary::expired_areas(w)?;
        // The cover image comes from the same source as the file list. A
        // feed with no readable source has no image and no link.
        let library = w.library().ok();
        let no_artist = publisher::releases_without_artist(&w.collection, library.as_ref())?;
        let same_guid_groups = w.collection.same_guid_groups()?;
        let same_guid_by_id: std::collections::HashMap<_, _> = same_guid_groups
            .iter()
            .enumerate()
            .flat_map(|(group, ids)| ids.iter().map(move |id| (*id, group)))
            .collect();
        let in_catalog: std::collections::HashSet<_> =
            studio_core::person_feed::catalog_feeds(&w.collection)?
                .into_iter()
                .map(|row| row.id)
                .collect();
        let feed_rows = w.collection.feeds()?;
        let needs_hosts = feed_rows
            .iter()
            .any(|row| row.connector_id.is_none() && row.public_url.as_deref().is_some());
        // The folder address of each file host needs no vault.
        let connectors = if needs_hosts {
            w.collection.connectors()?
        } else {
            Vec::new()
        };
        let mut feeds = Vec::new();
        for row in feed_rows {
            let feed = files_feed(w, row.id).ok().flatten();
            feeds.push((row, feed));
        }
        // The links of each feed give its destination (ADR 0085).
        let kept = w.collection.kept_levels()?;
        let catalogs = publisher::catalogs_with_kept(&feeds, &kept);
        // A collection with no library folder still gives its list. Its
        // rows then have no written copy (ADR 0234 items 5 and 9).
        let library = if feeds.iter().any(|(row, _)| row.last_version.is_some()) {
            w.library().ok()
        } else {
            None
        };
        let mut rows = Vec::new();
        for ((row, feed), catalog) in feeds.iter().zip(catalogs) {
            let state = draft_state(w, row)?;
            let image = feed.as_ref().and_then(|feed| feed.image.clone());
            // The UI applies the cover rule to both addresses (ADR 0060).
            let rss_image_url = feed
                .as_ref()
                .and_then(|feed| feed.rss_image.as_ref())
                .and_then(|rss_image| rss_image.url.clone());
            let mut value =
                serde_json::to_value(row).map_err(|e| ApiError::internal(e.to_string()))?;
            let medium = medium_shown(row, feed.as_ref());
            value["medium"] = json!(medium);
            value["in_catalog"] = json!(in_catalog.contains(&row.id));
            if studio_core::person_feed::is_person_medium(medium) {
                value["person_id"] = json!(studio_core::person_feed::person_of_feed(
                    &w.collection,
                    row.id
                )?);
            }
            // The letter case of the stored value has no effect on the kind.
            let medium = medium.and_then(studio_core::medium_problem::edited_medium);
            value["no_artist"] = json!(no_artist.contains(&row.id));
            value["same_guid_group"] = json!(same_guid_by_id.get(&row.id));
            value["draft_state"] = json!(state);
            value["has_host"] = json!(
                row.connector_id.is_some() || w.collection.draft_feed_move(row.id)?.is_some()
            );
            let written = if row.last_version.is_some() {
                pipeline::written_copy(&w.collection, library.as_ref(), row)
            } else {
                None
            };
            value["author"] = json!(
                feed.as_ref()
                    .and_then(|feed| feed.author.clone())
                    .or_else(|| written.as_ref().and_then(|feed| feed.author.clone()))
            );
            value["unlisted_by"] = json!(unlisted_pages(
                &w.collection,
                library.as_ref(),
                row,
                written.as_ref(),
                &feeds
            ));
            // The core gives the release date, from the draft when the feed
            // has one (ADR 0263 item 6). `files_feed` picks the source.
            value["release_date"] = json!(feed.as_ref().and_then(Feed::release_date));
            if medium == Some("music") {
                let track_count = feed.as_ref().map(|model| model.items.len());
                value["track_count"] = json!(track_count);
                value["release_kind"] = json!(row.release_kind);
                value["kind_shown"] = json!(row_kind_shown(row, medium, track_count));
                // The menu "Kind" names the kind that the tracks give, also
                // when the user selected a different kind (ADR 0256 item 12).
                value["kind_from_tracks"] =
                    json!(studio_core::feed::known_release_kind(None, track_count));
            } else {
                value["track_count"] = if medium == Some("musicL") {
                    json!(feed.as_ref().map(|model| model.remote_items.len()))
                } else {
                    Value::Null
                };
                value["release_kind"] = Value::Null;
                value["kind_shown"] = Value::Null;
            }
            // A read-only feed with a pointer record followed a move
            // (ADR 0211 item 15).
            value["followed_move"] = json!(
                row.connector_id.is_none() && !w.collection.pointers_of_feed(row.id)?.is_empty()
            );
            // A feed with a done delete has no file on a host, so no host
            // can take its address (ADR 0261 item 28).
            value["host_for_address"] = json!(
                row.connector_id.is_none()
                    && !row.host_deleted
                    && host_to_use(&w.collection, &connectors, row)?.is_some()
            );
            // A feed with a placeholder GUID has no public address yet
            // (ADR 0122 item 5). The GUID of a feed with a draft is in its
            // draft: a new feed has no GUID in its row before its first
            // write, and the links in the drafts name the GUID of the draft.
            let guid = match w.collection.draft(row.id)? {
                Some(_) => pipeline::draft_model(&w.collection, row.id)?.0.podcast_guid,
                None => row.podcast_guid.clone(),
            };
            value["placeholder_guid"] =
                json!(guid.as_deref().is_some_and(pipeline::has_placeholder_guid));
            // The files of an expired temporary area are gone (ADR 0122 item 10).
            value["temporary_expired"] = json!(
                row.connector_id
                    .is_some_and(|connector_id| expired.contains(&connector_id))
            );
            value["podcast_guid"] = json!(guid);
            value["image"] = json!(image);
            value["rss_image_url"] = json!(rss_image_url);
            // The release list marks a feed that apps do not list (ADR 0063).
            value["hidden"] = json!(feed.as_ref().is_some_and(Feed::hidden));
            // The host of the public address, for the domain line of the
            // delete and move sheets (ADR 0131 item 18). A feed with no public
            // address, or with a placeholder address, has none.
            value["address_host"] =
                json!(outside::address_of(row).and_then(|address| web::host_of(&address)));
            value["release_ids"] =
                json!(catalog.releases.iter().map(|id| id.0).collect::<Vec<_>>());
            value["top_release_ids"] = json!(
                catalog
                    .top_release_ids
                    .iter()
                    .map(|id| id.0)
                    .collect::<Vec<_>>()
            );
            value["release_ids_by_parent"] = json!(
                catalog
                    .release_ids_by_parent
                    .iter()
                    .map(|(parent, releases)| (
                        parent.0.to_string(),
                        releases.iter().map(|id| id.0).collect::<Vec<_>>()
                    ))
                    .collect::<std::collections::HashMap<_, _>>()
            );
            value["publisher_ids"] =
                json!(catalog.publishers.iter().map(|id| id.0).collect::<Vec<_>>());
            // The roles of each link, in the sequence of `publisher_ids`
            // (ADR 0266 item 7). The UI does not read `rel`.
            value["publisher_link_roles"] = json!(
                catalog
                    .link_roles
                    .iter()
                    .map(|roles| roles.iter().map(|role| role.as_str()).collect::<Vec<_>>())
                    .collect::<Vec<_>>()
            );
            // The two sides of a link give the first role (ADR 0087).
            value["roles_linked"] = json!(catalog.roles_linked);
            if row.medium.as_deref() == Some("publisher") {
                value["role_kind"] = role_kind_json(row, language);
                value["other_roles"] = json!(
                    row.other_roles
                        .iter()
                        .map(|role| json!({ "role": role, "label": publisher::role_label(role, language) }))
                        .collect::<Vec<_>>()
                );
            }
            // The levels of the hierarchy (ADR 0215).
            value["child_ids"] = json!(catalog.children.iter().map(|id| id.0).collect::<Vec<_>>());
            value["parent_ids"] = json!(catalog.parents.iter().map(|id| id.0).collect::<Vec<_>>());
            rows.push(value);
        }
        to_json(rows)
    })
    .await
}

fn role_kind_json(row: &studio_core::collection::FeedRow, language: Language) -> Value {
    json!(
        publisher::role_kind(&row.role_set(), language)
            .map(|(dot, label)| json!({ "label": label, "dot": dot }))
    )
}

/// The ids of the pages that the written release names and whose written
/// copy does not list it (ADR 0234 items 5 and 7). A release that was never
/// written gives none.
pub(crate) fn unlisted_pages(
    collection: &studio_core::collection::Collection,
    library: Option<&studio_core::library::Library>,
    release_row: &studio_core::collection::FeedRow,
    release: Option<&Feed>,
    feeds: &[(studio_core::collection::FeedRow, Option<Feed>)],
) -> Vec<i64> {
    let mut unlisted = Vec::new();
    if !release_row
        .medium
        .as_deref()
        .is_some_and(|medium| medium == "music" || medium == "musicL")
        || release_row.last_version.is_none()
    {
        return unlisted;
    }
    let Some(publishers) = release.and_then(|feed| feed.publisher.as_ref()) else {
        return unlisted;
    };
    let release_guid = release
        .and_then(|feed| feed.podcast_guid.as_deref())
        .or(release_row.podcast_guid.as_deref());
    for page_row in feeds
        .iter()
        .map(|(page, _)| page)
        .filter(|page| page.medium.as_deref() == Some("publisher"))
    {
        let names_page =
            publishers
                .remote_items
                .iter()
                .any(|item| match item.value.feed_guid.as_deref() {
                    Some(guid) => page_row.podcast_guid.as_deref() == Some(guid),
                    None => {
                        item.value.feed_url.is_some() && item.value.feed_url == page_row.public_url
                    }
                });
        if !names_page {
            continue;
        }
        let Some(page) = pipeline::written_copy(collection, library, page_row) else {
            continue;
        };
        let lists_release =
            page.remote_items
                .iter()
                .any(|item| match item.value.feed_guid.as_deref() {
                    Some(guid) => release_guid == Some(guid),
                    None => {
                        item.value.feed_url.is_some()
                            && item.value.feed_url == release_row.public_url
                    }
                });
        if !lists_release {
            unlisted.push(page_row.id.0);
        }
    }
    unlisted
}

/// The draft state of a feed: `none`, `new`, `changed` or `unchanged`.
/// A failed change check gives `changed` (ADR 0345 item 38, task 026a).
fn draft_state(w: &Workspace, row: &FeedRow) -> Result<&'static str, ApiError> {
    if w.collection.draft(row.id)?.is_none() {
        return Ok("none");
    }
    if row.last_version.is_none() {
        return Ok("new");
    }
    Ok(match pipeline::draft_changed(&w.collection, row.id) {
        Ok(false) => "unchanged",
        Ok(true) | Err(_) => "changed",
    })
}

#[derive(Deserialize)]
pub(crate) struct NewFeed {
    connector_id: Option<i64>,
    path: Option<String>,
    /// Read the feed in the same request. When Studio cannot read a new feed, it does not keep
    /// it. A feed that the collection has at this path is read again, so a second try after a
    /// lost answer adds no second feed.
    #[serde(default)]
    read: bool,
}

pub(crate) async fn add_feed(
    State(shared): State<Shared>,
    Json(body): Json<NewFeed>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        let connector = match (body.connector_id, body.path.as_deref()) {
            (Some(id), Some(path)) => {
                let row = w.collection.connector(ConnectorId(id))?;
                let made = w.connector_of(&row)?;
                Some((row.id, path.to_owned(), made.public_url(path)))
            }
            (None, None) => None,
            _ => {
                return Err(ApiError::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "invalid_feed",
                    "give both a connector and a path, or neither",
                ));
            }
        };
        if let Some((host, path, _)) = connector.as_ref().filter(|_| body.read) {
            let same = w.collection.feeds()?.into_iter().find(|feed| {
                feed.connector_id == Some(*host) && feed.path.as_deref() == Some(path.as_str())
            });
            if let Some(feed) = same {
                return Ok((StatusCode::OK, read_feed(w, feed.id, false)?));
            }
        }
        let id = w
            .collection
            .add_feed(None, connector.as_ref().map(|(c, p, _)| (*c, p.as_str())))?;
        let added = (|| {
            if let Some((_, _, url)) = &connector {
                w.collection
                    .set_address(id, AddressSource::Folder, url.as_deref())?;
            }
            if body.read {
                read_feed(w, id, false)
            } else {
                to_json(w.collection.feed(id)?)
            }
        })();
        if added.is_err() {
            // This is not a removal by the user, so it makes no undo record.
            w.collection.delete_feed(id)?;
        }
        Ok((StatusCode::CREATED, added?))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct NewAlbumFeed {
    connector_id: i64,
    path: String,
    title: String,
    author: String,
    /// `music` (the default), `publisher` (ADR 0303 item 2) or `musicL`
    /// (ADR 0053 item 2).
    medium: Option<String>,
    /// `artist` or `label`. A publisher feed needs it (ADR 0303 item 1).
    role: Option<String>,
    /// The kind kept for the new release (ADR 0256 item 10).
    kind: Option<String>,
    /// The artist page that starts the new release (ADR 0256 items 1 and 7).
    publisher_id: Option<i64>,
    /// The publisher feed above a new publisher feed (ADR 0232 item 9).
    below_id: Option<i64>,
    /// The description of a release that the user found on Music Index
    /// (ADR 0261 item 15).
    description: Option<String>,
    /// The artwork address of that release.
    image: Option<String>,
    /// The website of that release.
    website: Option<String>,
    /// The feed address to copy.
    copy_from: Option<String>,
    /// Whether Studio should bring copied media files to the file host.
    #[serde(default)]
    bring_files: bool,
    /// The source-host values to leave out of a copied feed (ADR 0291 item 10).
    #[serde(default)]
    leave_out: Vec<String>,
    /// The address of a found feed that gives the values of a new page
    /// (ADR 0297 items 16 and 22).
    from_found: Option<String>,
    /// The GUID of the found feed from Music Index. It names the link when
    /// Studio cannot read the feed file (ADR 0297 item 22).
    found_guid: Option<String>,
    /// The title of the found feed from Music Index, for the same link.
    found_title: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct FeedCopyPreviewQuery {
    url: String,
    /// True for a found feed of a page form. The route then reads the feed
    /// file also on a connected host (ADR 0297 item 17).
    found: Option<bool>,
    connector_id: Option<i64>,
}

/// The pages that a feed names in `podcast:publisher` (ADR 0297 item 17).
fn found_pages(feed: &Feed, language: Language) -> Vec<Value> {
    feed.publisher
        .as_ref()
        .map(|publisher| {
            publisher
                .remote_items
                .iter()
                .map(|entry| {
                    let roles = studio_core::collection::PublisherRoles::from_rel(
                        entry.rel.as_deref().unwrap_or_default(),
                    );
                    json!({
                        "feed_guid": entry.value.feed_guid,
                        "feed_url": entry.value.feed_url,
                        "title": entry.value.title,
                        "rel": entry.value.rel,
                        "roles": roles.words().collect::<Vec<_>>(),
                        "role_label": publisher::role_kind(&roles, language).map(|(_, label)| label),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The start values of a new page from a found feed (ADR 0297 items 19, 21
/// and 8). The Artist page gets the website and the channel recipients. The
/// Label page and the Hosting page get no website and no recipients.
/// No role gets an image, a description or items.
fn found_first_values(
    role: PublisherRole,
    address: &str,
    found: &FeedCopy,
    body: &NewAlbumFeed,
    link: bool,
) -> pipeline::FirstValues {
    let feed = found.feed.as_ref();
    let website = match role {
        PublisherRole::Artist => feed
            .and_then(|feed| feed.link.clone())
            .or_else(|| body.website.clone()),
        _ => None,
    };
    let channel_values = match (role, feed) {
        (PublisherRole::Artist, Some(feed)) => feed
            .values
            .iter()
            .map(|entry| entry.value.clone())
            .collect(),
        _ => Vec::new(),
    };
    let remote_item = if link {
        found_remote_item(role, address, feed, body)
    } else {
        None
    };
    pipeline::FirstValues {
        website,
        channel_values,
        remote_item,
        ..pipeline::FirstValues::default()
    }
}

/// The GUID of the found feed, from its file or from Music Index.
fn found_guid(feed: Option<&Feed>, body: &NewAlbumFeed) -> Option<String> {
    feed.and_then(|feed| feed.podcast_guid.clone())
        .or_else(|| body.found_guid.clone())
        .filter(|guid| !guid.trim().is_empty())
}

/// The `podcast:remoteItem` of the found feed (ADR 0297 items 21 and 22). It
/// needs a GUID.
fn found_remote_item(
    role: PublisherRole,
    address: &str,
    feed: Option<&Feed>,
    body: &NewAlbumFeed,
) -> Option<studio_core::feed::RemoteItem> {
    let guid = found_guid(feed, body)?;
    Some(studio_core::feed::RemoteItem {
        feed_guid: Some(guid),
        feed_url: Some(address.to_owned()),
        title: feed
            .and_then(|feed| feed.title.clone())
            .or_else(|| body.found_title.clone()),
        medium: Some(
            feed.and_then(|feed| feed.medium.clone())
                .unwrap_or_else(|| "music".to_owned()),
        ),
        rel: Some(role.as_str().to_owned()),
        ..studio_core::feed::RemoteItem::default()
    })
}

/// The release of the collection that has `guid` (ADR 0297 item 21). The
/// GUID of a draft comes from the draft. When two releases have the GUID, the
/// release at `address` is the selected one.
fn collection_release_with_guid(
    w: &Workspace,
    guid: &str,
    address: &str,
) -> Result<Option<FeedId>, ApiError> {
    let mut first = None;
    for row in w.collection.feeds()? {
        if !matches!(row.medium.as_deref(), Some("music" | "musicL")) {
            continue;
        }
        let row_guid = if w.collection.draft(row.id)?.is_some() {
            pipeline::draft_model(&w.collection, row.id)
                .ok()
                .and_then(|(feed, _)| feed.podcast_guid)
        } else {
            row.podcast_guid.clone()
        };
        if row_guid.as_deref() == Some(guid) {
            if row.public_url.as_deref() == Some(address) {
                return Ok(Some(row.id));
            }
            first = first.or(Some(row.id));
        }
    }
    Ok(first)
}

fn copy_counts(feed: &Feed) -> (usize, usize) {
    let tracks = feed.items.len();
    let recipients = feed
        .values
        .iter()
        .map(|value| value.value.recipients.len())
        .sum::<usize>()
        + feed
            .items
            .iter()
            .map(|item| {
                item.value
                    .values
                    .iter()
                    .map(|value| value.value.recipients.len())
                    .sum::<usize>()
            })
            .sum::<usize>();
    (tracks, recipients)
}

struct FeedCopy {
    feed: Option<Feed>,
    failed: bool,
    counts: Option<(usize, usize)>,
}

/// Read the feed file to copy. The read runs with no lock of the
/// workspace, because a slow file host must not stop other requests.
fn read_feed_copy(web: &web::Web, address: Option<&str>) -> FeedCopy {
    let feed = address.and_then(|url| studio_core::discover::read_feed(web, url).ok());
    let counts = feed.as_ref().map(|source| copy_counts(&source.feed));
    FeedCopy {
        failed: address.is_some() && feed.is_none(),
        feed: feed.map(|source| source.feed),
        counts,
    }
}

/// Read the feed file of `copy_from` with no lock of the workspace.
async fn copy_unlocked(shared: &Shared, address: Option<String>) -> Result<FeedCopy, ApiError> {
    let Some(address) = address else {
        return Ok(FeedCopy {
            feed: None,
            failed: false,
            counts: None,
        });
    };
    let web = blocking(shared.clone(), move |w| Ok(w.web.clone())).await?;
    blocking_unlocked(move || Ok(read_feed_copy(&web, Some(&address)))).await
}

pub(crate) async fn feed_copy_preview(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Query(query): Query<FeedCopyPreviewQuery>,
) -> ApiResult {
    // ADR 0297 item 6: the search of Music Index gives no feed address, so
    // the mark "Yours" of a found feed comes from this preview.
    let url = query.url.clone();
    let found = query.found.unwrap_or(false);
    let (web, yours, file_host) = blocking(shared, move |w| {
        let connectors = w.collection.connectors()?;
        Ok((
            w.web.clone(),
            studio_core::outside::host_for_address(&connectors, &url).is_some(),
            query
                .connector_id
                .map(|id| {
                    w.collection
                        .connector(ConnectorId(id))
                        .map(|row| row.shown_name(language))
                })
                .transpose()?,
        ))
    })
    .await?;
    if yours && !found {
        return Ok(Json(json!({ "yours": true })));
    }
    blocking_unlocked(move || {
        let feed = studio_core::discover::read_feed(&web, &query.url).map_err(|error| {
            ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "copy_failed",
                error.message,
            )
        })?;
        let (tracks, recipients) = copy_counts(&feed.feed);
        let (audio_files, images, total_length) = copy_asset_summary(&feed.feed);
        let mut preview = json!({
            "author": feed.feed.author,
            "tracks": tracks,
            "recipients": recipients,
            "linked_feeds": if feed.feed.medium.as_deref() == Some("publisher") {
                feed.feed.remote_items.len()
            } else {
                0
            },
            "yours": yours,
            "audio_files": audio_files,
            "images": images,
            "total_length": total_length,
            "file_host": file_host,
        });
        if !found {
            // The form names the play counter only when a track has an OP3
            // prefix with the GUID of the source (ADR 0291 item 8).
            preview["op3"] = json!(feed.feed.podcast_guid.as_deref().is_some_and(|guid| {
                let prefix = format!("https://op3.dev/e,pg={guid}/");
                feed.feed.items.iter().any(|item| {
                    item.value
                        .enclosure
                        .as_ref()
                        .and_then(|enclosure| enclosure.url.as_deref())
                        .is_some_and(|url| url.starts_with(&prefix))
                })
            }));
            preview["source_host"] = json!(
                studio_core::web::host_of(&query.url)
                    .map(|host| host.strip_prefix("www.").unwrap_or(&host).to_owned())
            );
            let source_values = pipeline::source_host_values(&feed.feed, &query.url, language);
            preview["other_recipients"] =
                json!(pipeline::other_recipient_count(&feed.feed, &source_values));
            preview["source_values"] = json!(
                source_values
                    .iter()
                    .map(|value| json!({
                        "id": value.id,
                        "text": value.text,
                        "track_count": value.track_count,
                        "fee": value.fee,
                        "kind": if value.id == "website" { "website" } else { "recipient" },
                    }))
                    .collect::<Vec<_>>()
            );
        }
        if found {
            // ADR 0297 items 17 and 19: the values of the found feed for a
            // page, and the pages that it names.
            preview["link"] = json!(feed.feed.link);
            preview["guid"] = json!(feed.feed.podcast_guid);
            preview["medium"] = json!(feed.feed.medium);
            preview["pages"] = Value::Array(found_pages(&feed.feed, language));
        }
        Ok(Json(preview))
    })
    .await
}

fn copy_asset_summary(feed: &Feed) -> (usize, usize, Option<u64>) {
    let mut audio_urls = std::collections::HashSet::new();
    let mut image_urls = std::collections::HashSet::new();
    let mut lengths = Vec::new();
    for item in &feed.items {
        if let Some(enclosure) = &item.value.enclosure
            && let Some(url) = enclosure.url.as_deref()
            && audio_urls.insert(media::plain_address(url).into_owned())
        {
            lengths.push(
                enclosure
                    .length
                    .as_deref()
                    .and_then(|length| length.trim().parse::<u64>().ok()),
            );
        }
        if let Some(url) = item.value.image.as_deref() {
            image_urls.insert(media::plain_address(url).into_owned());
        }
        image_urls.extend(item.value.images.iter().filter_map(|image| {
            image
                .value
                .href
                .as_deref()
                .map(|url| media::plain_address(url).into_owned())
        }));
    }
    if let Some(url) = feed.image.as_deref() {
        image_urls.insert(media::plain_address(url).into_owned());
    }
    if let Some(url) = feed
        .rss_image
        .as_ref()
        .and_then(|image| image.url.as_deref())
    {
        image_urls.insert(media::plain_address(url).into_owned());
    }
    let total_length = (!lengths.is_empty() && lengths.iter().all(Option::is_some))
        .then(|| lengths.into_iter().flatten().sum());
    (audio_urls.len(), image_urls.len(), total_length)
}

/// Start the draft of a found release. The release can be a written feed with
/// no draft, and its hosted file can have a different GUID now. Gives `false`
/// and changes nothing when the release cannot take the link.
fn start_found_release(w: &Workspace, release: FeedId, guid: &str) -> bool {
    w.collection
        .feed_creation_transaction(|| -> Result<_, ApiError> {
            ensure_draft(w, release)?;
            let (feed, _) = pipeline::draft_model(&w.collection, release)?;
            if feed.podcast_guid.as_deref() == Some(guid) {
                Ok(())
            } else {
                Err(ApiError::new(
                    StatusCode::CONFLICT,
                    "other_guid",
                    text::message("error-hosted-guid", &[]),
                ))
            }
        })
        .is_ok()
}

/// Link a new page and a found release of the collection (ADR 0297 item 21).
/// With no release, or when the link fails, the page gets a remote item.
fn link_found_release(
    w: &Workspace,
    page: FeedId,
    release: Option<FeedId>,
    role: PublisherRole,
    address: &str,
    feed: Option<&Feed>,
    body: &NewAlbumFeed,
) -> Result<(), ApiError> {
    let linked = if let Some(release) = release {
        match publisher::link(&w.collection, page, release, None) {
            Ok(()) => true,
            Err(error) if error.kind() == publisher::PublisherErrorKind::RoleTaken => {
                return Err(error.into());
            }
            Err(_) => false,
        }
    } else {
        false
    };
    if !linked && let Some(link) = found_remote_item(role, address, feed, body) {
        pipeline::edit_draft(&w.collection, page, |feed| {
            feed.remote_items.push(Entry::new(link));
        })?;
    }
    Ok(())
}

/// The first values of a new feed, and the release of the collection that a
/// found feed names. A found feed in the collection is linked with
/// `publisher::link`. Another found feed becomes a remote item (ADR 0297
/// item 21).
fn first_values_of(
    w: &Workspace,
    body: &NewAlbumFeed,
    copy: Option<Feed>,
    found: &FeedCopy,
    role: Option<PublisherRole>,
) -> Result<(pipeline::FirstValues, Option<FeedId>), ApiError> {
    let copied = copy.is_some();
    if let (Some(address), Some(role)) = (&body.from_found, role) {
        let linked = match found_guid(found.feed.as_ref(), body) {
            Some(guid) => collection_release_with_guid(w, &guid, address)?,
            None => None,
        };
        let first = found_first_values(role, address, found, body, linked.is_none());
        return Ok((first, linked));
    }
    let first = pipeline::FirstValues {
        description: body.description.clone().filter(|_| !copied),
        image: body.image.clone().filter(|_| !copied),
        website: body.website.clone().filter(|_| !copied),
        copy,
        leave_out: body.leave_out.clone(),
        ..pipeline::FirstValues::default()
    };
    Ok((first, None))
}

/// ADR 0297 item 16: a found feed makes a publisher page, and it does not
/// come with a copy.
fn check_found_request(body: &NewAlbumFeed) -> Result<(), ApiError> {
    if body.from_found.is_some()
        && (body.medium.as_deref() != Some("publisher") || body.copy_from.is_some())
    {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_feed",
            "a found feed makes only a publisher page, and not with a copy",
        ));
    }
    Ok(())
}

pub(crate) fn new_feed_connector(
    w: &Workspace,
    row: &studio_core::collection::ConnectorRow,
) -> Result<Box<dyn connector::Connector>, ApiError> {
    if row.secret_ref.is_some() && w.vault.is_none() {
        w.require_open_vault()?;
    }
    Ok(w.connector_of(row)?)
}

/// Give the menu choices for the channel fields of a podcast.
pub(crate) async fn podcast_choices(RequestLanguage(language): RequestLanguage) -> Json<Value> {
    let (show_types, default_show_type) = studio_core::feed::podcast::show_types(language);
    Json(json!({
        "categories": studio_core::feed::podcast::categories(language),
        "show_types": show_types,
        "default_show_type": default_show_type,
    }))
}

/// Make a new feed in a connected folder, as a draft with no hosted file
/// (ADR 0032 items 6 to 9, ADR 0303 items 1 and 2).
#[expect(
    clippy::too_many_lines,
    reason = "the request handles release and page creation"
)]
pub(crate) async fn new_album_feed(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
    Json(body): Json<NewAlbumFeed>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    check_found_request(&body)?;
    check_bring_files_request(&body)?;
    if body.medium.as_deref() == Some("podcast") && body.copy_from.is_some() {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_feed",
            text::message("error-podcast-copy", &[]),
        ));
    }
    let copy = copy_unlocked(&shared, body.copy_from.clone()).await?;
    let found = copy_unlocked(&shared, body.from_found.clone()).await?;
    blocking(shared, move |w| {
        let medium = body.medium.as_deref().unwrap_or("music");
        validate_release_kind(body.kind.as_deref(), medium)?;
        let (publisher, playlist) = match medium {
            "music" | "podcast" => (false, false),
            "publisher" => (true, false),
            "musicL" => (false, true),
            _ => {
                return Err(ApiError::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "invalid_feed",
                    text::message("error-new-feed-medium", &[]),
                ));
            }
        };
        let kind = body.kind.as_deref();
        let artist_id = validate_artist_page(w, medium, body.publisher_id)?;
        let title = body.title.trim();
        let author = body.author.trim();
        if (title.is_empty() || author.is_empty()) && medium == "podcast" {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_feed",
                text::message("error-podcast-name-author", &[]),
            ));
        }
        if title.is_empty() || author.is_empty() {
            let message = if publisher {
                "give the name of the publisher feed"
            } else if playlist {
                "give the name of the playlist"
            } else {
                "give the album title and the artist"
            };
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_feed",
                message,
            ));
        }
        // The role is checked before any change, so a refusal changes
        // nothing.
        let role = if publisher {
            // The form offers the first-class roles (ADR 0083 item 3).
            let text = body.role.as_deref().unwrap_or_default();
            Some(
                PublisherRole::parse(text)
                    .filter(|role| {
                        matches!(
                            role,
                            PublisherRole::Artist | PublisherRole::Label | PublisherRole::Hosting
                        )
                    })
                    .ok_or_else(|| {
                        ApiError::new(
                            StatusCode::UNPROCESSABLE_ENTITY,
                            "invalid_feed",
                            "give the role of the publisher feed: artist, label or hosting",
                        )
                    })?,
            )
        } else {
            None
        };
        let below_id = validate_below_page(w, medium, role, body.below_id)?;
        let row = w.collection.connector(ConnectorId(body.connector_id))?;
        let made = new_feed_connector(w, &row)?;
        // A copy gives the description, the artwork and the website of the
        // found feed file (ADR 0297 item 9).
        check_bring_files_library(w, body.bring_files, copy.feed.as_ref())?;
        let (first, linked_release) = first_values_of(w, &body, copy.feed, &found, role)?;
        let release_guid = found_guid(found.feed.as_ref(), &body).unwrap_or_default();
        let (id, ready_release, link_error) =
            w.collection
                .feed_creation_transaction(|| -> Result<_, ApiError> {
                    let ready_release = linked_release
                        .filter(|release| start_found_release(w, *release, &release_guid));
                    // A second page of one role is refused before the page exists.
                    // A refusal makes no page and no draft (ADR 0257 item 10).
                    if let (Some(release), Some(role)) = (ready_release, role) {
                        publisher::check_role_available(&w.collection, release, None, &[role])?;
                    }
                    let id = pipeline::new_feed_with(
                        &w.collection,
                        made.as_ref(),
                        row.id,
                        &body.path,
                        title,
                        author,
                        medium,
                        &first,
                    )?;
                    if let Some(role) = role {
                        w.collection.set_publisher_roles(id, &[role], true)?;
                    }
                    if medium == "music" {
                        w.collection.set_release_kind(id, kind)?;
                    }
                    let link_error = artist_id.and_then(|artist| {
                        w.collection
                            .feed_creation_transaction(|| link_new_release_pages(w, artist, id))
                            .err()
                    });
                    if link_error.is_none() {
                        place_new_feed(w, id)?;
                    }
                    Ok((id, ready_release, link_error))
                })?;
        let queued = queue_copied_files_if_selected(w, id, &body);
        if let Some(error) = link_error {
            // The release stays, so its files start too. The link error is
            // the answer, because the page of the artist needs a correction.
            let cause = error.body(language);
            let files = queued.err().map(|error| error.body(language));
            return Err(error.with_details(json!({
                "release_id": id.0,
                "artist_id": artist_id.map(|id| id.0),
                "cause": cause,
                "copy_failed": copy.failed,
                "files_refusal": files,
            })));
        }
        queued?;
        if let (Some(_), Some(role), Some(address)) =
            (linked_release, role, body.from_found.as_deref())
        {
            link_found_release(
                w,
                id,
                ready_release,
                role,
                address,
                found.feed.as_ref(),
                &body,
            )?;
        }
        if let Some(upper) = below_id {
            w.collection.add_kept_level(upper, id)?;
        }
        let mut result = to_json(w.collection.feed(id)?)?;
        result["copy_failed"] = json!(copy.failed);
        if let Some((tracks, recipients)) = copy.counts {
            result["copied"] = json!({ "tracks": tracks, "recipients": recipients });
        }
        Ok((StatusCode::CREATED, result))
    })
    .await
}

fn check_bring_files_request(body: &NewAlbumFeed) -> Result<(), ApiError> {
    if body.bring_files && body.copy_from.is_none() {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_feed",
            "select a feed to copy before you bring its files",
        ));
    }
    Ok(())
}

fn queue_copied_files_if_selected(
    w: &mut Workspace,
    id: FeedId,
    body: &NewAlbumFeed,
) -> Result<(), ApiError> {
    if body.bring_files {
        queue_copied_files(w, id, ConnectorId(body.connector_id))?;
    }
    Ok(())
}

fn check_bring_files_library(
    w: &Workspace,
    bring_files: bool,
    feed: Option<&Feed>,
) -> Result<(), ApiError> {
    if bring_files && feed.is_some_and(|feed| !copy_assets(feed).is_empty()) {
        w.library()?;
    }
    Ok(())
}

struct CopyAsset {
    path: String,
    size: u64,
    media_type: String,
    url: String,
}

fn copy_assets(feed: &Feed) -> Vec<CopyAsset> {
    let mut assets = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut names = std::collections::HashSet::new();
    let mut image_number = 0;
    let mut add = |url: &str, media_type: &str, size: u64, name: String| {
        // The download and the move use the plain address. A download through
        // the OP3 prefix counts a play (ADR 0076 item 3, ADR 0291 item 2).
        let url = media::plain_address(url).into_owned();
        if !seen.insert(url.clone()) {
            return;
        }
        let name = unique_copy_asset_name(name, &mut names);
        assets.push(CopyAsset {
            path: name,
            size,
            media_type: media_type.to_owned(),
            url,
        });
    };
    if let Some(url) = feed.image.as_deref() {
        add(
            url,
            "image/jpeg",
            0,
            copy_asset_name(url, "image/jpeg", "cover"),
        );
    }
    if let Some(url) = feed
        .rss_image
        .as_ref()
        .and_then(|image| image.url.as_deref())
    {
        add(
            url,
            "image/jpeg",
            0,
            copy_asset_name(url, "image/jpeg", "cover"),
        );
    }
    for (track_index, item) in feed.items.iter().enumerate() {
        if let Some(enclosure) = &item.value.enclosure
            && let Some(url) = enclosure.url.as_deref()
        {
            let size = enclosure
                .length
                .as_deref()
                .and_then(|length| length.trim().parse::<u64>().ok())
                .unwrap_or(0);
            let title = item.value.title.as_deref().unwrap_or("track");
            add(
                url,
                enclosure.media_type.as_deref().unwrap_or("audio/mpeg"),
                size,
                copy_asset_name(
                    url,
                    enclosure.media_type.as_deref().unwrap_or("audio/mpeg"),
                    &format!("{:02}-{}", track_index + 1, slug_track_title(title)),
                ),
            );
        }
        if let Some(url) = item.value.image.as_deref() {
            image_number += 1;
            add(
                url,
                "image/jpeg",
                0,
                copy_asset_name(url, "image/jpeg", &format!("image-{image_number}")),
            );
        }
        for image in &item.value.images {
            if let Some(url) = image.value.href.as_deref() {
                image_number += 1;
                let media_type = image.value.media_type.as_deref().unwrap_or("image/jpeg");
                add(
                    url,
                    media_type,
                    0,
                    copy_asset_name(url, media_type, &format!("image-{image_number}")),
                );
            }
        }
    }
    assets
}

fn queue_copied_files(w: &mut Workspace, id: FeedId, target: ConnectorId) -> Result<(), ApiError> {
    let feed_row = w.collection.feed(id)?;
    give_release_folder(w, id, &feed_row)?;
    let draft = w
        .collection
        .draft(id)?
        .ok_or_else(|| ApiError::internal("the copied feed has no draft"))?;
    let document = Document::parse_bytes(&draft.draft_xml)
        .map_err(|error| ApiError::internal(error.to_string()))?;
    let feed = Feed::read(&document).map_err(|error| ApiError::internal(error.to_string()))?;
    let assets = copy_assets(&feed);
    if assets.is_empty() {
        return Ok(());
    }
    let files = assets
        .iter()
        .map(|asset| {
            w.collection
                .add_library_file(
                    id,
                    &asset.path,
                    asset.size,
                    None,
                    &asset.media_type,
                    false,
                    Some(&asset.url),
                    None,
                )
                .map_err(ApiError::from)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let rows = files
        .iter()
        .map(|file| w.collection.library_file(*file).map_err(ApiError::from))
        .collect::<Result<Vec<_>, _>>()?;
    let hosts = w.hosts()?;
    let needed = rows
        .iter()
        .map(|file| check_download(w, &hosts, file))
        .collect::<Result<Vec<_>, _>>()?;
    w.downloads
        .add_copy_group(id, target, files.iter().copied());
    for (file, needed) in rows.iter().zip(needed) {
        start_download(w, file, needed)?;
    }
    Ok(())
}

pub(crate) fn finish_copy_files(
    w: &Workspace,
    id: FeedId,
    target: ConnectorId,
) -> Result<(), ApiError> {
    let hosts = w.hosts()?;
    let feed_row = w.collection.feed(id)?;
    let mut plan = release_move_plan(w, &hosts, &feed_row, target)?;
    plan.files.retain(|file| file.file.local);
    apply_release_move(w, &hosts, id, &plan, None, false)
}

fn validate_below_page(
    w: &Workspace,
    medium: &str,
    role: Option<PublisherRole>,
    below_id: Option<i64>,
) -> Result<Option<FeedId>, ApiError> {
    let Some(id) = below_id else {
        return Ok(None);
    };
    let invalid = || {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_below",
            "below_id must name a publisher feed with a higher rank",
        )
    };
    let Some(role) = role.filter(|_| medium == "publisher") else {
        return Err(invalid());
    };
    let upper_id = FeedId(id);
    let upper = w.collection.feed(upper_id).map_err(|_| invalid())?;
    // Credit roles have no level (ADR 0253 item 15).
    let lower_rank = publisher::rank(&[role]).ok_or_else(invalid)?;
    if upper.medium.as_deref() != Some("publisher")
        || publisher::rank(&upper.publisher_roles).is_none_or(|rank| rank <= lower_rank)
    {
        return Err(invalid());
    }
    Ok(Some(upper_id))
}

fn place_new_feed(w: &Workspace, id: FeedId) -> Result<(), ApiError> {
    let row = w.collection.feed(id)?;
    if let Some(host) = row.connector_id {
        pipeline::place_new_feed(
            &w.collection,
            w.connector_of(&w.collection.connector(host)?)?.as_ref(),
            id,
        )?;
    }
    Ok(())
}

fn validate_release_kind(kind: Option<&str>, medium: &str) -> Result<(), ApiError> {
    if kind.is_some_and(|kind| !matches!(kind, "album" | "ep" | "single"))
        || (kind.is_some() && medium != "music")
    {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_kind",
            "kind must be album, ep or single for a release",
        ));
    }
    Ok(())
}

fn validate_artist_page(
    w: &Workspace,
    medium: &str,
    publisher_id: Option<i64>,
) -> Result<Option<FeedId>, ApiError> {
    let Some(artist_id) = publisher_id.map(FeedId) else {
        return Ok(None);
    };
    let artist = w.collection.feed(artist_id)?;
    if medium != "music"
        || artist.medium.as_deref() != Some("publisher")
        || !artist.publisher_roles.contains(&PublisherRole::Artist)
    {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_publisher",
            text::message("error-artist-page", &[]),
        ));
    }
    Ok(Some(artist_id))
}

fn link_new_release_pages(
    w: &Workspace,
    artist_id: FeedId,
    release_id: FeedId,
) -> Result<(), ApiError> {
    ensure_draft(w, artist_id)?;
    let feeds: Vec<_> = feed_models(w)?
        .into_iter()
        .map(|(row, model)| (row, Some(model)))
        .collect();
    for (page, roles) in publisher::new_release_pages(&feeds, artist_id, release_id) {
        ensure_draft(w, page)?;
        publisher::link(&w.collection, page, release_id, Some(&roles))?;
    }
    remove_shared_kept_levels(w)?;
    Ok(())
}

fn remove_shared_kept_levels(w: &Workspace) -> Result<(), ApiError> {
    let catalog_feeds: Vec<_> = feed_models(w)?
        .into_iter()
        .map(|(row, model)| (row, Some(model)))
        .collect();
    let kept = w.collection.kept_levels()?;
    for (upper, lower) in publisher::replaced_kept_levels(&catalog_feeds, &kept) {
        w.collection.remove_kept_level(upper, lower)?;
    }
    Ok(())
}

#[derive(Deserialize)]
pub(crate) struct UpdateReleaseKind {
    kind: Option<String>,
}

/// The medium of a feed row. A draft that repairs a bad medium gives its value
/// before the write (ADR 0250 item 7).
pub(crate) fn medium_shown<'a>(row: &'a FeedRow, feed: Option<&'a Feed>) -> Option<&'a str> {
    let known = |medium: &&str| studio_core::medium_problem::edited_medium(medium).is_some();
    let stored = row.medium.as_deref();
    stored
        .filter(known)
        .or_else(|| feed.and_then(|feed| feed.medium.as_deref()).filter(known))
        .or(stored)
}

/// The value of [`medium_shown`] for one feed of the collection. The function
/// reads the draft only when the stored medium is not a known one.
pub(crate) fn feed_medium_shown(w: &Workspace, row: &FeedRow) -> Option<String> {
    let stored_is_known = row
        .medium
        .as_deref()
        .is_some_and(|medium| studio_core::medium_problem::edited_medium(medium).is_some());
    let feed = if stored_is_known {
        None
    } else {
        files_feed(w, row.id).ok().flatten()
    };
    medium_shown(row, feed.as_ref()).map(str::to_owned)
}

/// The kind that a feed row shows: the kept kind, else the kind of a known
/// track count. Only the medium `music` has a kind (musicindex ADR 0080 R-WORD-1).
pub(crate) fn row_kind_shown(
    row: &FeedRow,
    medium: Option<&str>,
    track_count: Option<usize>,
) -> Option<&'static str> {
    if medium.and_then(studio_core::medium_problem::edited_medium) != Some("music") {
        return None;
    }
    studio_core::feed::known_release_kind(row.release_kind.as_deref(), track_count)
}

/// Keep the release kind without changing its draft (ADR 0256 item 13).
pub(crate) async fn set_release_kind(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<UpdateReleaseKind>,
) -> ApiResult {
    blocking(shared, move |w| {
        let row = w.collection.feed(FeedId(id))?;
        let feed = files_feed(w, row.id).ok().flatten();
        let medium = medium_shown(&row, feed.as_ref());
        if medium.and_then(studio_core::medium_problem::edited_medium) != Some("music") {
            return Err(ApiError::new(
                StatusCode::BAD_REQUEST,
                "invalid_feed",
                "kind applies only to a release",
            ));
        }
        if body
            .kind
            .as_deref()
            .is_some_and(|kind| !matches!(kind, "album" | "ep" | "single"))
        {
            return Err(ApiError::new(
                StatusCode::BAD_REQUEST,
                "invalid_kind",
                "kind must be album, ep or single",
            ));
        }
        w.collection
            .set_release_kind(row.id, body.kind.as_deref())?;
        people::clear_delete_undo(&w.collection)?;
        to_json(w.collection.feed(row.id)?)
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct RefreshFeedQuery {
    #[serde(default)]
    public: bool,
}

pub(crate) async fn refresh_feed(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Query(query): Query<RefreshFeedQuery>,
) -> ApiResult {
    blocking(shared, move |w| read_feed(w, FeedId(id), query.public)).await
}

/// Read the hosted file of a feed again. `public` reads it at the public address.
fn read_feed(w: &mut Workspace, id: FeedId, public: bool) -> ApiResult {
    let row = w.collection.feed(id)?;
    let Some(connector_id) = row
        .connector_id
        .filter(|_| !public || row.public_url.is_none())
    else {
        let hosted = pipeline::refresh_public(&mut w.collection, &w.web, id)?;
        w.record_remote_files(id, &hosted);
        return to_json(w.collection.feed(id)?);
    };
    let connector_row = w.collection.connector(connector_id)?;
    if connector_row.secret_ref.is_some() && w.vault.is_none() {
        w.require_open_vault()?;
    }
    let made = w.connector_of(&connector_row)?;
    let hosted = pipeline::refresh(&mut w.collection, made.as_ref(), id)?;
    // A feed that the user added from a host folder gets its release
    // folder at its first read (ADR 0204 item 4).
    if row.folder.is_none()
        && let Some(path) = row.path.as_deref()
    {
        give_linked_feed_folder(w, made.as_ref(), id, path);
    }
    w.record_remote_files(id, &hosted);
    to_json(w.collection.feed(id)?)
}

/// `POST /feeds/{id}/outside/take`: the start step of one feed (ADR 0288
/// items 1 to 8). The answer gives `taken`, `merged`, `choose` or `same`.
pub(crate) async fn take_outside_change(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        let row = w.collection.feed(id)?;
        let Some(connector_id) = row.connector_id else {
            let result = pipeline::take_outside_change_public(&mut w.collection, &w.web, id)?;
            return Ok(Json(json!({ "result": result })));
        };
        let connector_row = w.collection.connector(connector_id)?;
        if connector_row.secret_ref.is_some() && w.vault.is_none() {
            w.require_open_vault()?;
        }
        let made = w.connector_of(&connector_row)?;
        let (result, feed) = pipeline::take_outside_change(&mut w.collection, made.as_ref(), id)?;
        // A feed that the user added from a host folder gets its release
        // folder at its first read (ADR 0204 item 4).
        if let Some(feed) = feed {
            if row.folder.is_none()
                && let Some(path) = row.path.as_deref()
            {
                give_linked_feed_folder(w, made.as_ref(), id, path);
            }
            w.record_remote_files(id, &feed);
        }
        Ok(Json(json!({ "result": result })))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct OutsideQuery {
    #[serde(default)]
    local: bool,
    #[serde(default)]
    index: bool,
}

/// `GET /feeds/{id}/outside`: read the public address, and compare it with
/// the last file that Studio knows (ADR 0259). With `index=true`, the route
/// also asks musicindex. The network part holds no lock of the workspace, and
/// the check writes nothing to a host.
/// With `local=true`, the route gives only the stored last write and makes no network request.
pub(crate) async fn outside_check(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
    Path(id): Path<i64>,
    Query(query): Query<OutsideQuery>,
) -> ApiResult {
    let id = FeedId(id);
    if query.local {
        return blocking(shared, move |w| {
            let row = w.collection.feed(id)?;
            let last_write = outside::last_write(&w.collection, &row)?;
            Ok(Json(
                json!({ "hidden": files_feed(w, id)?.is_some_and(|feed| feed.hidden()),
                    "last_write": last_write_json(last_write.as_ref(), None) }),
            ))
        })
        .await;
    }
    outside_full_check(shared, id, query.index, language).await
}

async fn outside_full_check(
    shared: Shared,
    id: FeedId,
    ask_index: bool,
    language: Language,
) -> ApiResult {
    let (enabled, row, web, index, last_move, mut last_write, hidden) =
        blocking(Arc::clone(&shared), move |w| {
            let enabled = outside::is_on(&w.collection)?;
            let row = w.collection.feed(id)?;
            let last_move = outside::last_written_move(&w.collection, &row)?;
            let last_write = outside::last_write(&w.collection, &row)?;
            Ok((
                enabled,
                row,
                w.web.clone(),
                w.index.clone(),
                last_move,
                last_write,
                files_feed(w, id)?.is_some_and(|feed| feed.hidden()),
            ))
        })
        .await?;
    let Some(address) = outside::address_of(&row).filter(|_| enabled) else {
        return Ok(Json(json!({
            "enabled": enabled,
            "hidden": hidden,
            "state": null,
            "direction": null,
            "public_date": null,
            "studio_date": null,
            "read": false,
            "last_move": last_move,
            "last_write": last_write_json(last_write.as_ref(), None),
            "index_is_move_source": false,
            "held": null,
            "writer": null,
            "draft_edited": false,
        })));
    };
    let (read_row, found) = (row.clone(), address.clone());
    let folder_url = outside::folder_address(&read_row);
    let read_folder_url = folder_url.clone();
    let written_build_date = last_write.as_ref().and_then(|write| write.build_date);
    let reads = blocking_unlocked(move || {
        Ok(outside_check_reads(
            &web,
            &index,
            &read_row,
            &found,
            read_folder_url.as_deref(),
            ask_index && !hidden,
            written_build_date,
        ))
    })
    .await?;
    let writer = reads.hosted.as_deref().and_then(outside::writer);
    blocking(shared, move |w| {
        if reads.index_read == Some(true)
            && let Some(write) = last_write.as_mut()
        {
            w.collection
                .mark_feed_write_index_read(id, write.written_at, now_seconds())?;
            write.index_known_read = true;
        }
        let result = outside_apply_and_record(
            &w.collection,
            id,
            &row,
            &address,
            folder_url.as_deref(),
            &reads,
        )?;
        let (public_date, studio_date) = result.dates();
        let (state, new_url) = match result {
            outside::OutsideResult::Same => (None, None),
            outside::OutsideResult::Changed { .. } => (Some("changed"), None),
            outside::OutsideResult::Moved { ref url } => (Some("moved"), Some(url.clone())),
        };
        let index_is_move_source =
            outside::index_is_move_source(reads.index_url.as_deref(), last_move.as_ref());
        let new_host = result_new_host(w, &result, language);
        Ok(Json(json!({
            "enabled": true,
            "hidden": files_feed(w, id)?.is_some_and(|feed| feed.hidden()),
            "state": state,
            "direction": result.direction(),
            "public_date": public_date,
            "studio_date": studio_date,
            // True only when this request read the hosted file (ADR 0343 item 30).
            "read": reads.hosted.is_some(),
            "new_url": new_url,
            "new_host": new_host,
            "index_url": reads.index_url,
            "index_is_move_source": index_is_move_source,
            "own_url": address,
            "connected": row.connector_id.is_some(),
            "last_move": last_move,
            "last_write": last_write_json(last_write.as_ref(), reads.index_read),
            "held": reads.held,
            "writer": writer,
            // The notice selects its buttons from this value (ADR 0343 item 19).
            "draft_edited": pipeline::draft_edited(&w.collection, id)?,
        })))
    })
    .await
}

fn outside_apply_and_record(
    collection: &Collection,
    id: FeedId,
    row: &FeedRow,
    address: &str,
    folder_url: Option<&str>,
    reads: &OutsideCheckReads,
) -> Result<outside::OutsideResult, ApiError> {
    let result = outside_apply_result(
        collection,
        id,
        row,
        reads.hosted.as_deref(),
        reads.folder_hosted.as_deref(),
        folder_url,
    )?;
    let folder_result = outside::folder_result(
        address,
        folder_url,
        reads.hosted.as_deref(),
        reads.folder_hosted.as_deref(),
    );
    outside::record_folder_result(collection, id, folder_result)?;
    Ok(result)
}

/// The key `last_write` of the outside check. `index_read` tells if Music
/// Index read the write, and it is none when Studio does not know
/// (ADR 0175 item 10).
fn last_write_json(write: Option<&outside::LastWrite>, index_read: Option<bool>) -> Value {
    write.map_or(Value::Null, |write| {
        json!({
            "written_at": write.written_at,
            "announcements": write.announcements,
            "index_read": index_read,
            "index_known_read": write.index_known_read,
        })
    })
}

struct OutsideCheckReads {
    hosted: Option<Vec<u8>>,
    folder_hosted: Option<Vec<u8>>,
    index_url: Option<String>,
    index_read: Option<bool>,
    held: Option<bool>,
}

fn outside_check_reads(
    web: &web::Web,
    index: &MusicIndex,
    row: &FeedRow,
    address: &str,
    folder_address: Option<&str>,
    ask_index: bool,
    written_build_date: Option<i64>,
) -> OutsideCheckReads {
    let hosted = outside::read_hosted(web, address);
    let folder_hosted = folder_address.and_then(|url| outside::read_hosted(web, url));
    let presence = match ask_index
        .then_some(row.podcast_guid.as_deref())
        .flatten()
        .map(|guid| index.feed_presence(guid))
    {
        Some(Ok(presence)) => Some(presence),
        _ => None,
    };
    // None for a replaced GUID: the index holds the feed with its new GUID, and
    // the page of the old GUID is empty (ADR 0220 item 2).
    let held = presence.as_ref().and_then(|presence| match presence {
        studio_core::musicindex::IndexPresence::Held(_) => Some(true),
        studio_core::musicindex::IndexPresence::Absent => Some(false),
        studio_core::musicindex::IndexPresence::Superseded(_) => None,
    });
    let found = presence.and_then(|presence| match presence {
        studio_core::musicindex::IndexPresence::Held(found) => Some(found),
        studio_core::musicindex::IndexPresence::Absent
        | studio_core::musicindex::IndexPresence::Superseded(_) => None,
    });
    let index_url = found
        .as_ref()
        .and_then(|found| outside::index_difference(row, found));
    let index_read = found.as_ref().and_then(|found| {
        studio_core::feed_check::index_read(found.last_build_date, written_build_date)
    });
    OutsideCheckReads {
        hosted,
        folder_hosted,
        index_url,
        index_read,
        held,
    }
}

fn outside_apply_result(
    collection: &Collection,
    id: FeedId,
    row: &FeedRow,
    hosted: Option<&[u8]>,
    folder_hosted: Option<&[u8]>,
    folder_url: Option<&str>,
) -> Result<outside::OutsideResult, ApiError> {
    let folder_result = folder_hosted
        .zip(folder_url)
        .map(|(bytes, url)| outside::compare_folder(row, bytes, url));
    if let Some(result @ outside::OutsideResult::Moved { .. }) = folder_result {
        let bytes = folder_hosted.unwrap_or_default();
        return Ok(outside::apply_folder_result(
            collection, id, bytes, hosted, result,
        )?);
    }
    match hosted {
        Some(bytes) => Ok(outside::apply_read(collection, row, bytes)?),
        None => Ok(outside::stored_result(collection, id)?),
    }
}

fn result_new_host(
    w: &Workspace,
    result: &outside::OutsideResult,
    language: Language,
) -> Option<String> {
    let outside::OutsideResult::Moved { url } = result else {
        return None;
    };
    let connectors = w.collection.connectors().ok()?;
    let (connector_id, _) = outside::host_for_address(&connectors, url)?;
    connectors
        .into_iter()
        .find(|row| row.id == connector_id)
        .map(|row| row.shown_name(language))
}

/// `POST /feeds/{id}/outside/keep`: "Keep This File Host" (ADR 0259 item 4).
pub(crate) async fn outside_keep(State(shared): State<Shared>, Path(id): Path<i64>) -> ApiResult {
    blocking(shared, move |w| {
        outside::keep(&w.collection, FeedId(id))?;
        Ok(Json(json!({})))
    })
    .await
}

pub(crate) async fn outside_comparison(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    let id = FeedId(id);
    let (base, url, web) = blocking(shared, move |w| {
        let row = w.collection.feed(id)?;
        let library = w.library().ok();
        let base = pipeline::public_comparison_base(&w.collection, library.as_ref(), &row)?;
        let Some((base, url)) = base.zip(row.public_url) else {
            return Err(ApiError::new(
                StatusCode::NOT_FOUND,
                "not_found",
                "Studio has no saved public feed to compare.",
            ));
        };
        Ok((base, url, w.web.clone()))
    })
    .await?;
    blocking_unlocked(move || {
        let public = studio_core::discover::read_public(&web, &url).map_err(|_| {
            ApiError::new(
                StatusCode::BAD_GATEWAY,
                "public_read_failed",
                "Studio could not read the public feed.",
            )
        })?;
        let plan = studio_core::merge::merge(
            &base,
            &base,
            &public.feed,
            &std::collections::BTreeMap::new(),
        )
        .map_err(ApiError::internal)?
        .plan;
        Ok(Json(json!({
            "link_role_values": merge_role_values(&plan, language),
            "plan": plan,
            "track_order_changed": outside::track_order_changed(&base, &public.feed),
        })))
    })
    .await
}

pub(crate) async fn outside_follow(State(shared): State<Shared>, Path(id): Path<i64>) -> ApiResult {
    let feed_id = FeedId(id);
    let (previous, web, url) = blocking(Arc::clone(&shared), move |w| {
        Ok((
            w.collection.feed(feed_id)?,
            w.web.clone(),
            outside::stored_move_address(&w.collection, feed_id)?,
        ))
    })
    .await?;
    let Some(url) = url else {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "move_read_failed",
            "no moved address is available",
        ));
    };
    let (url, read) = blocking_unlocked(move || {
        let read = studio_core::discover::read_public(&web, &url).map_err(|_| {
            ApiError::new(
                StatusCode::CONFLICT,
                "move_read_failed",
                "the feed could not be read",
            )
        })?;
        Ok((url, read))
    })
    .await?;
    blocking(shared, move |w| {
        let row = w.collection.feed(feed_id)?;
        let moved = outside::stored_move_address(&w.collection, feed_id)?;
        if moved.as_deref() != Some(url.as_str())
            || row.connector_id != previous.connector_id
            || row.path != previous.path
            || row.public_url != previous.public_url
            || row.host_deleted != previous.host_deleted
            || row.podcast_guid != previous.podcast_guid
            || row.known_guid != previous.known_guid
            || row.last_version != previous.last_version
        {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "move_read_failed",
                "The feed or its move changed during the read.",
            ));
        }
        match outside::follow_move_read(&mut w.collection, &row, &read) {
            Ok(read_only) => {
                let draft_edited = pipeline::draft_edited(&w.collection, feed_id)?;
                Ok(Json(
                    json!({ "read_only": read_only, "draft_edited": draft_edited }),
                ))
            }
            Err(outside::FollowMoveError::OtherGuid) => Err(ApiError::new(
                StatusCode::CONFLICT,
                "move_other_guid",
                text::message("error-move-guid", &[]),
            )),
            Err(outside::FollowMoveError::Collection(error)) => Err(error.into()),
            Err(outside::FollowMoveError::Pipeline(error)) => Err(error.into()),
        }
    })
    .await
}

/// The file host and the path that **Use This File Host** gives a feed. A
/// temporary area uses the rules of the link by address (ADR 0360 item 11),
/// and the last value is `true` for it.
fn host_to_use(
    collection: &Collection,
    connectors: &[ConnectorRow],
    row: &studio_core::collection::FeedRow,
) -> Result<Option<(ConnectorId, String, bool)>, ApiError> {
    let found = row
        .public_url
        .as_deref()
        .and_then(|url| outside::host_for_address(connectors, url));
    let Some((id, path)) = found else {
        return Ok(None);
    };
    let temporary = connectors
        .iter()
        .any(|host| host.id == id && host.kind == connector::TEMPORARY_KIND);
    if !temporary {
        return Ok(Some((id, path, false)));
    }
    Ok(studio_core::address::linkable_feed_path(collection, id, row)?.map(|path| (id, path, true)))
}

pub(crate) async fn outside_use_host(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    let feed_id = FeedId(id);
    let (web, url) = blocking(Arc::clone(&shared), move |w| {
        let row = w.collection.feed(feed_id)?;
        Ok((w.web.clone(), row.public_url))
    })
    .await?;
    // Read the feed to find the host of its media files (ADR 0229 item 1).
    // A failed read keeps the release files host (ADR 0229 item 2).
    let read = match url {
        Some(url) => {
            blocking_unlocked(move || Ok(studio_core::discover::read_public(&web, &url).ok()))
                .await?
        }
        None => None,
    };
    blocking(shared, move |w| {
        let row = w.collection.feed(feed_id)?;
        // As `outside_keep`, the route needs only that the feed exists. It
        // changes the collection, and it writes nothing to a host.
        let connectors = w.collection.connectors()?;
        let Some((connector_id, path, temporary)) = host_to_use(&w.collection, &connectors, &row)?
        else {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "no_host_for_address",
                text::message("error-no-host-for-address", &[]),
            ));
        };
        if temporary {
            // The feed keeps the source of its address, so that each read
            // before the first write uses the public address (ADR 0360
            // item 11).
            w.collection
                .set_feed_connector(feed_id, connector_id, &path)?;
        } else {
            w.collection.set_feed_location(
                feed_id,
                connector_id,
                &path,
                row.public_url.as_deref(),
            )?;
        }
        if let Some(media) = read
            .as_ref()
            .and_then(|read| outside::media_host(&connectors, &read.feed))
        {
            w.collection.set_files_connector(feed_id, Some(media))?;
        }
        Ok(Json(json!({})))
    })
    .await
}

/// The check box "Check for outside changes" (ADR 0259 item 10).
pub(crate) async fn get_outside_setting(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        Ok(Json(json!({ "enabled": outside::is_on(&w.collection)? })))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct OutsideSetting {
    enabled: bool,
}

pub(crate) async fn put_outside_setting(
    State(shared): State<Shared>,
    Json(body): Json<OutsideSetting>,
) -> ApiResult {
    blocking(shared, move |w| {
        outside::set_on(&w.collection, body.enabled)?;
        Ok(Json(json!({ "enabled": body.enabled })))
    })
    .await
}

pub(crate) async fn delete_feed(State(shared): State<Shared>, Path(id): Path<i64>) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        let undoable = !people::feed_has_pending_removal(&w.collection, id)?;
        people::remove_feed(&w.collection, id)?;
        Ok(Json(json!({ "undoable": undoable })))
    })
    .await
}

pub(crate) async fn feed_remove_info(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        w.collection.feed(id)?;
        Ok(Json(json!({
            "pending": people::feed_has_pending_removal(&w.collection, id)?
        })))
    })
    .await
}

pub(crate) async fn delete_connector(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        let row = w.collection.connector(ConnectorId(id))?;
        if row.secret_ref.is_some() && w.vault.is_none() {
            w.require_open_vault()?;
        }
        people::remove_connector(&w.collection, row.id)?;
        if let (Some(secret_ref), Some(vault)) = (&row.secret_ref, w.vault.as_mut()) {
            vault.remove(secret_ref);
            w.save_vault()?;
        }
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct HostTestRequest {
    signer_key: Option<String>,
}

/// Do the file host test and keep its results.
pub(crate) async fn connector_test(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    RequestLanguage(language): RequestLanguage,
    request: Option<Json<HostTestRequest>>,
) -> ApiResult {
    blocking(shared, move |w| {
        let row = w.collection.connector(ConnectorId(id))?;
        let test = if row.kind == connector::BlossomHost::KIND {
            connector::BlossomHost::test_config(&row.config, &w.net_policy)?
        } else {
            if row.secret_ref.is_some() && w.vault.is_none() {
                w.require_open_vault()?;
            }
            match w.connector_of(&row) {
                Ok(host) => {
                    let file = if ["local", "manual"].contains(&row.kind.as_str()) {
                        host_test_file(w, &row, host.as_ref())?
                    } else {
                        None
                    };
                    studio_core::host_test::run_with_input(
                        host.as_ref(),
                        &row.kind,
                        &w.web,
                        studio_core::host_test::TestInput {
                            file: file.as_ref(),
                            signer_key: request
                                .as_ref()
                                .and_then(|request| request.signer_key.as_deref()),
                        },
                    )
                }
                Err(error) if error.kind() == ConnectorErrorKind::HostKeyMissing => {
                    studio_core::host_test::missing_key(&row.kind, &error)
                }
                Err(error) => return Err(error.into()),
            }
        };
        if !test.rows.is_empty() {
            w.collection.set_connector_test(row.id, &test)?;
        }
        to_json(test.in_language(language))
    })
    .await
}

fn host_test_file(
    w: &Workspace,
    row: &ConnectorRow,
    host: &dyn connector::Connector,
) -> Result<Option<studio_core::manual_upload::PackageFile>, ApiError> {
    use studio_core::manual_upload::{PackageFile, saved_folder_package, sha256};

    // Technical choice: Use the first written feed with a saved copy and a public address.
    let mut sample = None;
    for id in studio_core::address::written_host_feeds(&w.collection, row.id)? {
        let feed = w.collection.feed(id)?;
        let Some(path) = feed.path.filter(|_| !feed.host_deleted) else {
            continue;
        };
        let address = host.public_url(&path).or_else(|| {
            if row.kind == connector::MANUAL_KIND {
                feed.public_url
            } else {
                None
            }
        });
        let mut written = w.collection.written_xml(id)?;
        if written.is_none() && row.kind == LocalFolder::KIND {
            // Technical choice: Read the local file if Studio has no saved copy.
            written = host.read(&path).ok().flatten().map(|file| file.bytes);
        }
        let file = if let Some(bytes) = written {
            PackageFile {
                path,
                source: None,
                bytes: None,
                sha256: sha256(&bytes),
                address,
                pointer_url: None,
            }
        } else if let Some(mut file) = saved_folder_package(&w.collection, id)?
            .into_iter()
            .find(|file| file.path == path && file.pointer_url.is_none())
        {
            file.address = address;
            file
        } else {
            continue;
        };
        if file.address.is_some() {
            return Ok(Some(file));
        }
        sample = Some(file);
    }
    Ok(sample)
}

/// The feed files on the host of a connector (ADR 0019). Each candidate
/// tells if the collection already has it.
pub(crate) async fn connector_feeds(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let row = w.collection.connector(ConnectorId(id))?;
        if row.secret_ref.is_some() && w.vault.is_none() {
            w.require_open_vault()?;
        }
        let made = w.connector_of(&row)?;
        let candidates = studio_core::discover::feed_candidates(made.as_ref())?;
        let known: Vec<String> = w
            .collection
            .feeds()?
            .into_iter()
            .filter(|f| f.connector_id == Some(row.id))
            .filter_map(|f| f.path)
            .collect();
        let (known_urls, known_guids) = collection_keys(w)?;
        let addresses = known_urls.iter().map(String::as_str).collect::<Vec<_>>();
        let mut feeds: Vec<Value> = candidates
            .feeds
            .iter()
            .map(|c| {
                let mut value = serde_json::to_value(c).unwrap_or(Value::Null);
                value["in_collection"] = Value::Bool(
                    known.contains(&c.path)
                        || c.podcast_guid
                            .as_deref()
                            .is_some_and(|guid| known_guids.contains(&guid.to_ascii_lowercase())),
                );
                if let Some(address) = made.public_url(&c.path)
                    && let Some(proof) = studio_core::inbox::found_held_guid(
                        &w.index, &w.web, &addresses, &address, c, language,
                    )
                {
                    value["held_guid"] = json!(proof);
                }
                value
            })
            .collect();
        let mut by_guid: std::collections::HashMap<String, Vec<usize>> =
            std::collections::HashMap::new();
        for (index, feed) in feeds.iter_mut().enumerate() {
            feed["same_guid_group"] = Value::Null;
            if feed["in_collection"] == true {
                continue;
            }
            if let Some(guid) = feed["podcast_guid"].as_str() {
                let guid = guid.trim().to_ascii_lowercase();
                if !guid.is_empty() {
                    by_guid.entry(guid).or_default().push(index);
                }
            }
        }
        for indices in by_guid.values_mut() {
            indices.sort_by(|a, b| feeds[*a]["path"].as_str().cmp(&feeds[*b]["path"].as_str()));
        }
        let mut groups: Vec<_> = by_guid.into_values().filter(|ids| ids.len() > 1).collect();
        groups.sort_by(|a, b| {
            feeds[a[0]]["path"]
                .as_str()
                .cmp(&feeds[b[0]]["path"].as_str())
        });
        for (group, indices) in groups.iter().enumerate() {
            for &index in indices {
                feeds[index]["same_guid_group"] = json!(group);
            }
        }
        Ok(Json(json!({
            "feeds": feeds,
            "truncated": candidates.truncated,
            "file_limit_reached": candidates.file_limit_reached,
            "deep_folders": candidates.deep_folders,
            "deep_folder_count": candidates.deep_folder_count,
            "skipped_folders": candidates.skipped_folders,
            "skipped_folder_count": candidates.skipped_folder_count,
        })))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct Discover {
    #[serde(default)]
    addresses: Vec<String>,
    #[serde(default)]
    guids: Vec<String>,
}

/// The URLs and the feed GUIDs that the collection has.
fn collection_keys(w: &Workspace) -> Result<(Vec<String>, Vec<String>), ApiError> {
    let feeds = w.collection.feeds()?;
    let urls = feeds.iter().filter_map(|f| f.public_url.clone()).collect();
    let guids = feeds
        .iter()
        .filter_map(|f| f.podcast_guid.as_deref().map(str::to_ascii_lowercase))
        .collect();
    Ok((urls, guids))
}

fn in_collection(found: &studio_core::discover::Found, keys: &(Vec<String>, Vec<String>)) -> bool {
    keys.0.contains(&found.url)
        || found
            .podcast_guid
            .as_deref()
            .is_some_and(|g| keys.1.contains(&g.to_ascii_lowercase()))
}

/// Find feeds from addresses and GUIDs (ADR 0020).
pub(crate) async fn discover(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Json(body): Json<Discover>,
) -> ApiResult {
    blocking(shared, move |w| {
        let found =
            studio_core::discover::from_sources(&w.web, &w.index, &body.addresses, &body.guids);
        // The policy refused an address and discovery found nothing
        // (ADR 0057 item 6).
        if found.feeds.is_empty()
            && let Some(refused) = found.failed.iter().find(|f| f.kind == FailKind::NotPublic)
        {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "feed_address_not_public",
                refused.message.clone(),
            ));
        }
        let keys = collection_keys(w)?;
        let mut feeds: Vec<Value> = Vec::new();
        for f in &found.feeds {
            let mut value = serde_json::to_value(f).unwrap_or(Value::Null);
            value["in_collection"] = Value::Bool(in_collection(f, &keys));
            if f.medium.as_deref() == Some("publisher") {
                let roles = studio_core::collection::inferred_role_set(&f.feed);
                value["role_kind"] = json!(
                    publisher::role_kind(&roles, language)
                        .map(|(dot, label)| json!({ "label": label, "dot": dot }))
                );
            }
            if let Some(notice) =
                collection_guid_notice(w, &f.url, f.podcast_guid.as_deref(), language)?
            {
                value["guid_notice"] = json!(notice);
            }
            feeds.push(value);
        }
        w.discovered = found
            .feeds
            .into_iter()
            .map(|f| (f.url.clone(), f))
            .collect();
        Ok(Json(
            json!({ "feeds": feeds, "failed": found.failed, "truncated": found.truncated }),
        ))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct Search {
    q: String,
    /// True for a start text that the person did not edit (ADR 0151 item 3).
    #[serde(default)]
    plain: bool,
}

/// The request of a search text, or the note of a text that sends no request.
/// A field that is not correct gives 422 `query_field` (ADR 0151 item 5).
pub(crate) fn search_request(
    plan: SearchPlan,
) -> Result<Result<IndexSearchRequest, Option<SearchNote>>, ApiError> {
    match plan {
        SearchPlan::Send(request) => Ok(Ok(request)),
        SearchPlan::Skip(note) => Ok(Err(note)),
        SearchPlan::FieldError(message) => Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "query_field",
            // The search text parser gives this sentence in the language of
            // the request already.
            text::message("error-search-field", &[("text", TextValue::Text(&message))]),
        )),
    }
}

/// Search musicindex for feeds with a query text (ADR 0151). The answer is
/// `{ "feeds": [...], "note": ... }`. The request runs with no lock of the
/// workspace.
pub(crate) async fn search(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    axum::extract::Query(query): axum::extract::Query<Search>,
) -> ApiResult {
    let request = match search_request(plan_search(&query.q, query.plain, language))? {
        Ok(request) => request,
        Err(note) => return Ok(Json(json!({ "feeds": [], "note": note }))),
    };
    let index = blocking(shared, move |w| Ok(w.index.clone())).await?;
    blocking_unlocked(move || {
        let feeds = index.search(&request)?;
        Ok(Json(json!({ "feeds": feeds, "note": null })))
    })
    .await
}

/// The search for profiles uses the draft, then the copy of the recorded version.
/// With no draft and no such copy, the search uses the newest snapshot.
fn recorded_model(
    w: &Workspace,
    library: Option<&studio_core::library::Library>,
    id: FeedId,
) -> Option<Feed> {
    let xml = if let Some(draft) = w.collection.draft(id).ok()? {
        draft.draft_xml
    } else if let Some(model) = studio_core::pipeline::public_comparison_base(
        &w.collection,
        library,
        &w.collection.feed(id).ok()?,
    )
    .ok()?
    {
        return Some(model);
    } else {
        let newest = w.collection.snapshots(id).ok()?.into_iter().next()?;
        w.collection.snapshot_xml(id, newest.id).ok()?
    };
    Feed::read(&studio_core::xml::Document::parse_bytes(&xml).ok()?).ok()
}

#[derive(Deserialize)]
pub(crate) struct ProfilesQuery {
    q: String,
    feed: Option<i64>,
}

/// Find Nostr profiles for a key, a web address, a NIP-05 address or a
/// name (ADR 0074 items 7 to 15). The request to each relay and to each
/// other server goes through the network policy, with no lock of the
/// workspace.
pub(crate) async fn nostr_profiles(
    State(shared): State<Shared>,
    Query(query): Query<ProfilesQuery>,
) -> ApiResult {
    let text = query.q.trim().to_owned();
    if text.is_empty() {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_query",
            text::message("error-profile-query", &[]),
        ));
    }
    let feed = query.feed;
    let (web, policy, lookup_relays, relay, index, link, scheme) =
        blocking(Arc::clone(&shared), move |w| {
            let link = feed
                .and_then(|id| recorded_model(w, w.library().ok().as_ref(), FeedId(id)))
                .and_then(|model| model.link);
            Ok((
                w.web.clone(),
                w.net_policy.clone(),
                w.lookup_relays.clone(),
                profiles::search_relay(&w.collection)?,
                w.index.clone(),
                link,
                w.nip05_scheme,
            ))
        })
        .await?;
    blocking_unlocked(move || {
        let cx = profiles::Context {
            web: &web,
            policy: &policy,
            lookup_relays: &lookup_relays,
            search_relay: Some(relay.as_str()).filter(|r| !r.is_empty()),
            index: &index,
            nip05_scheme: scheme,
            limit: profiles::SOURCE_LIMIT,
        };
        to_json(profiles::find(
            &cx,
            &profiles::parse_query(&text),
            link.as_deref(),
            move || {
                let deadline = std::time::Instant::now() + profiles::SOURCE_LIMIT;
                let w = lock(&shared).ok()?;
                // One handle, because each open tests the folder with a write.
                let library = w.library().ok();
                let mut keys = Vec::new();
                for row in w.collection.feeds().ok()? {
                    if std::time::Instant::now() >= deadline {
                        return None;
                    }
                    if let Some(model) = recorded_model(&w, library.as_ref(), row.id) {
                        keys.extend(profiles::feed_keys(&model));
                    }
                }
                Some(keys)
            },
        ))
    })
    .await
}

/// The most keys that one request to `POST /nostr/resolve` can have.
const MAX_RESOLVE_KEYS: usize = 50;

#[derive(Deserialize)]
pub(crate) struct ResolveBody {
    npubs: Vec<String>,
}

/// Resolve some Nostr keys to their profiles. The route stores nothing. The
/// request to each relay and to each other server goes through the network
/// policy, with no lock of the workspace.
pub(crate) async fn nostr_resolve(
    State(shared): State<Shared>,
    Json(body): Json<ResolveBody>,
) -> ApiResult {
    if body.npubs.len() > MAX_RESOLVE_KEYS {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_query",
            text::message(
                "error-resolve-limit",
                &[("max", TextValue::Text(&MAX_RESOLVE_KEYS.to_string()))],
            ),
        ));
    }
    let npubs = body.npubs;
    let (web, policy, lookup_relays, index, scheme) = blocking(shared, move |w| {
        Ok((
            w.web.clone(),
            w.net_policy.clone(),
            w.lookup_relays.clone(),
            w.index.clone(),
            w.nip05_scheme,
        ))
    })
    .await?;
    blocking_unlocked(move || {
        let cx = profiles::Context {
            web: &web,
            policy: &policy,
            lookup_relays: &lookup_relays,
            search_relay: None,
            index: &index,
            nip05_scheme: scheme,
            limit: profiles::SOURCE_LIMIT,
        };
        Ok(Json(json!({ "profiles": profiles::resolve(&cx, &npubs) })))
    })
    .await
}

/// The Nostr settings: the search relay (ADR 0074 item 16).
pub(crate) async fn get_nostr_settings(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        Ok(Json(
            json!({ "search_relay": profiles::search_relay(&w.collection)? }),
        ))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct NostrSettingsBody {
    search_relay: String,
}

/// Set the search relay. An empty text stops the relay search.
pub(crate) async fn put_nostr_settings(
    State(shared): State<Shared>,
    Json(body): Json<NostrSettingsBody>,
) -> ApiResult {
    blocking(shared, move |w| {
        if !profiles::valid_search_relay(&body.search_relay) {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_relay",
                text::message("error-search-relay", &[]),
            ));
        }
        profiles::set_search_relay(&w.collection, &body.search_relay)?;
        Ok(Json(
            json!({ "search_relay": profiles::search_relay(&w.collection)? }),
        ))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct Import {
    urls: Vec<String>,
}

/// One failed read of an import, in the form of a discovery failure. The UI
/// gives the words for its kind (musicindex ADR 0085 R-MSG-1).
fn failed_json(url: &str, failure: &ReadFailure) -> Value {
    json!({
        "source": url,
        "kind": failure.kind,
        "title": null,
        "url": url,
        "message": failure.message.as_str(),
    })
}

/// True when the collection has the feed, by its read address or its GUID.
fn is_known(read: &PublicFeed, keys: &(Vec<String>, Vec<String>)) -> bool {
    let guid = read
        .feed
        .podcast_guid
        .as_deref()
        .map(str::to_ascii_lowercase);
    keys.0
        .iter()
        .any(|url| url == &read.url || studio_core::feed_check::same_but_spelling(url, &read.url))
        || guid.is_some_and(|g| keys.1.contains(&g))
}

/// The Notice for an address of the collection whose feed has a different
/// GUID (ADR 0249 item 10). The discovery list and the add both give it.
fn collection_guid_notice(
    w: &Workspace,
    url: &str,
    guid: Option<&str>,
    language: Language,
) -> Result<Option<String>, ApiError> {
    let Some(guid) = guid else {
        return Ok(None);
    };
    for row in w.collection.feeds()? {
        let Some(address) = row.public_url.as_deref() else {
            continue;
        };
        if address != url && !studio_core::feed_check::same_but_spelling(address, url) {
            continue;
        }
        let known = row.known_guid.as_deref().or(row.podcast_guid.as_deref());
        if known.is_some_and(|known| known != guid) {
            return Ok(Some(text::text(
                language,
                "add-different-guid",
                &[("url", text::Value::Text(url))],
            )));
        }
        return Ok(None);
    }
    Ok(None)
}

/// Add a read-only feed with the address where Studio read it (ADR 0021).
fn add_read_feed(
    w: &mut Workspace,
    read: &PublicFeed,
) -> Result<studio_core::collection::FeedRow, ApiError> {
    let id = w.collection.add_feed(Some(&read.url), None)?;
    w.collection.record_state(id, &read.feed, &read.version)?;
    // A published feed gets its release folder and its feed XML at once
    // (ADR 0204 item 4). Without a library folder, the move into the
    // library gives the folder later. A failure here does not stop the
    // add: the feed stays in the collection with no folder.
    if w.collection.setting("library_root")?.is_some() {
        match w.library() {
            Ok(library) => {
                match library::give_published_folder(&w.collection, &library, id, &read.bytes) {
                    Ok(_) => w.record_remote_files(id, &read.feed),
                    Err(error) => {
                        eprintln!("studio: feed {} has no release folder yet: {error}", id.0);
                    }
                }
            }
            Err(error) => eprintln!("studio: feed {} has no release folder yet: {error:?}", id.0),
        }
    }
    if w.collection.feed(id)?.folder.is_none() {
        w.collection.add_snapshot(id, &read.version, &read.bytes)?;
    }
    Ok(w.collection.feed(id)?)
}

/// Add read-only feeds by address (ADR 0020). A feed that the collection
/// has is not added again.
pub(crate) async fn import_feeds(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Json(body): Json<Import>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        let mut added = Vec::new();
        let mut failed = Vec::new();
        let mut notices = Vec::new();
        for url in body.urls {
            let keys = collection_keys(w)?;
            let found = match w.discovered.get(&url) {
                Some(found) => PublicFeed {
                    feed: found.feed.clone(),
                    version: found.version.clone(),
                    url: found.url.clone(),
                    bytes: found.bytes.clone(),
                    last_modified: None,
                },
                None => match studio_core::discover::read_feed(&w.web, &url) {
                    Ok(read) => read,
                    Err(failure) => {
                        failed.push(failed_json(&url, &failure));
                        continue;
                    }
                },
            };
            if let Some(notice) =
                collection_guid_notice(w, &found.url, found.feed.podcast_guid.as_deref(), language)?
            {
                notices.push(notice);
            }
            if is_known(&found, &keys) {
                continue;
            }
            added.push(add_read_feed(w, &found)?);
        }
        Ok((
            StatusCode::CREATED,
            Json(json!({ "added": added, "failed": failed, "notices": notices })),
        ))
    })
    .await
}

/// Link each read-only feed to its file in the folder of a connector, by
/// `podcast:guid` (ADR 0019, ADR 0020). Then find the folder address from
/// the linked feeds (ADR 0021).
pub(crate) async fn match_connector(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let row = w.collection.connector(ConnectorId(id))?;
        if row.secret_ref.is_some() && w.vault.is_none() {
            w.require_open_vault()?;
        }
        let made = w.connector_of(&row)?;
        let candidates = studio_core::discover::feed_candidates(made.as_ref())?;
        let truncated = candidates.file_limit_reached;
        let mut linked = Vec::new();
        for feed in w.collection.feeds()? {
            if feed.connector_id.is_some() {
                continue;
            }
            let Some(guid) = feed.podcast_guid.as_deref() else {
                continue;
            };
            let file = candidates.feeds.iter().find(|c| {
                c.podcast_guid
                    .as_deref()
                    .is_some_and(|g| g.eq_ignore_ascii_case(guid))
            });
            if let Some(file) = file {
                w.collection
                    .set_feed_connector(feed.id, row.id, &file.path)?;
                give_linked_feed_folder(w, made.as_ref(), feed.id, &file.path);
                // The feed keeps its draft, now on the host (ADR 0067
                // item 13). An error goes into the log and the link stays.
                if let Err(error) =
                    pipeline::rebase_linked_draft(&w.collection, made.as_ref(), feed.id)
                {
                    eprintln!(
                        "studio: feed {} keeps its link, but its draft was not rebased: {error}",
                        feed.id.0
                    );
                }
                linked.push(feed.id);
            }
        }
        let env = folder_address_env(w.vault.as_ref(), &w.net_policy, w.temporary_root());
        let folder_address =
            studio_core::address::apply_folder_address(&mut w.collection, row.id, &env)?;
        let folder_url = match &folder_address {
            studio_core::address::FolderAddress::Typed { url }
            | studio_core::address::FolderAddress::Inferred { url, .. } => Some(url.as_str()),
            studio_core::address::FolderAddress::Different
            | studio_core::address::FolderAddress::Unknown => None,
        };
        let folder_host = folder_url
            .and_then(|url| url.parse::<axum::http::Uri>().ok())
            .and_then(|url| url.host().map(|host| (host.to_owned(), url.port_u16())));
        // A new host gets its inventory immediately, so that the Files
        // page shows its copies (ADR 0036 item 6).
        // A folder address can be new, so a feed with a placeholder GUID
        // may get its real GUID (ADR 0122 item 8).
        assign_real_guids_of_all(w)?;
        linked.extend(studio_core::address::link_host_feeds(&w.collection, row.id)?);
        let not_found = if let Some(folder_host) = folder_host {
            w.collection
                .feeds()?
                .into_iter()
                .filter(|feed| feed.connector_id.is_none())
                .filter_map(|feed| {
                    let url = feed.public_url.as_deref()?;
                    let parsed = url.parse::<axum::http::Uri>().ok()?;
                    (parsed.host() == Some(folder_host.0.as_str())
                        && parsed.port_u16() == folder_host.1)
                        .then(|| {
                        json!({ "id": feed.id.0, "title": feed.title, "url": url })
                    })
                })
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        let hosts = w.hosts()?;
        let inventory = inventory::scan(&w.collection, &hosts, row.id)?;
        let linked = linked_feed_rows(&w.collection, linked)?;
        Ok(Json(
            json!({ "linked": linked, "folder_address": folder_address, "inventory": inventory, "not_found": not_found, "truncated": truncated }),
        ))
    })
    .await
}

fn linked_feed_rows(collection: &Collection, ids: Vec<FeedId>) -> Result<Vec<FeedRow>, ApiError> {
    ids.into_iter().map(|id| Ok(collection.feed(id)?)).collect()
}

/// Give a feed that a folder match linked its release folder and its feed
/// XML, from the file on the host (ADR 0204 item 4). A feed that has a
/// folder keeps it. A feed with no library folder yet gets its folder at
/// the move into the library. An error goes into the log.
fn give_linked_feed_folder(w: &Workspace, made: &dyn connector::Connector, id: FeedId, path: &str) {
    let result = (|| -> Result<(), String> {
        if w.collection
            .feed(id)
            .map_err(|e| e.to_string())?
            .folder
            .is_some()
            || w.collection
                .setting("library_root")
                .map_err(|e| e.to_string())?
                .is_none()
        {
            return Ok(());
        }
        let library = w.library().map_err(|e| format!("{e:?}"))?;
        let read = made
            .read(path)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("{path} does not exist on the file host"))?;
        library::give_published_folder(&w.collection, &library, id, &read.bytes)
            .map_err(|e| e.to_string())?;
        let doc =
            studio_core::xml::Document::parse_bytes(&read.bytes).map_err(|e| e.to_string())?;
        let hosted = Feed::read(&doc).map_err(|e| e.to_string())?;
        w.record_remote_files(id, &hosted);
        Ok(())
    })();
    if let Err(message) = result {
        eprintln!("studio: feed {} has no release folder yet: {message}", id.0);
    }
}

#[derive(Deserialize)]
pub(crate) struct MspImport {
    backups: Vec<Value>,
}

/// Import MSP 2.0 backups (ADR 0020). Each feed is read-only, and each edit
/// token goes into the vault. The response contains no edit token.
pub(crate) async fn import_msp(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Json(body): Json<MspImport>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        if w.vault.is_none() {
            return Err(match w.vault_state() {
                crate::workspace::VaultState::Absent => ApiError::vault_required(),
                _ => ApiError::vault_locked(),
            });
        }
        let mut added = Vec::new();
        let mut failed = Vec::new();
        for value in &body.backups {
            let backup = match studio_core::msp::MspBackup::from_json(value) {
                Ok(backup) => backup,
                Err(message) => {
                    failed.push(json!({
                        "source": text::text(language, "name-backup-file", &[]),
                        "kind": FailKind::BadBackup,
                        "title": null,
                        "url": null,
                        "message": message,
                    }));
                    continue;
                }
            };
            if let Some(vault) = w.vault.as_mut() {
                vault.put(&backup.secret_ref(), backup.edit_token.as_bytes())?;
            }
            let keys = collection_keys(w)?;
            if keys.0.contains(&backup.feed_url) {
                continue;
            }
            match studio_core::discover::read_feed(&w.web, &backup.feed_url) {
                Ok(read) => {
                    if !is_known(&read, &keys) {
                        added.push(add_read_feed(w, &read)?);
                    }
                }
                Err(failure) => {
                    failed.push(failed_json(&backup.feed_url, &failure));
                }
            }
        }
        w.save_vault()?;
        Ok((
            StatusCode::CREATED,
            Json(json!({ "added": added, "failed": failed })),
        ))
    })
    .await
}

// ---- Drafts (ADR 0007, ADR 0022) ----

/// The connector of a feed that Studio can write. A feed with no connector
/// gives the `read_only` error.
fn writer(w: &Workspace, id: FeedId) -> Result<Box<dyn connector::Connector>, ApiError> {
    let row = w.collection.feed(id)?;
    let Some(connector_id) = row.connector_id else {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "read_only",
            format!("feed {} has no connector, so Studio cannot write it", id.0),
        ));
    };
    let connector_row = w.collection.connector(connector_id)?;
    if connector_row.secret_ref.is_some() && w.vault.is_none() {
        w.require_open_vault()?;
    }
    Ok(w.connector_of(&connector_row)?)
}

/// Refuse a feed that Studio cannot write, with the `read_only` error.
pub(crate) fn writer_check(w: &Workspace, id: FeedId) -> Result<(), ApiError> {
    writer(w, id).map(|_| ())
}

/// The same as [`ensure_draft`], for a feed that Studio can write. A feed
/// with no connector gives the `read_only` error and starts no draft.
pub(crate) fn ensure_writable_draft(w: &Workspace, id: FeedId) -> Result<(), ApiError> {
    writer_check(w, id)?;
    ensure_draft(w, id)
}

/// Start the draft of a feed when it has none (ADR 0303 item 8). A feed
/// with a draft is not changed. A feed with no connector starts its draft
/// from its release folder (ADR 0067 item 3).
pub(crate) fn ensure_draft(w: &Workspace, id: FeedId) -> Result<(), ApiError> {
    if w.collection.draft(id)?.is_none() {
        if w.collection.feed(id)?.connector_id.is_none() {
            let library = w.library()?;
            pipeline::start_public_draft(&w.collection, &library, id)?;
        } else {
            let made = writer(w, id)?;
            pipeline::start_draft(&w.collection, made.as_ref(), id)?;
        }
    }
    Ok(())
}

/// Refuse a link route for a read-only feed or a feed of the wrong medium
/// before a draft starts, so that a refusal starts no draft. The core
/// makes the same checks again (ADR 0303 items 1 and 5).
fn check_mediums(
    w: &Workspace,
    publisher: FeedId,
    release: Option<FeedId>,
) -> Result<(), ApiError> {
    for id in std::iter::once(publisher).chain(release) {
        if w.collection.feed(id)?.connector_id.is_none() {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "read_only",
                format!("feed {} has no connector, so Studio cannot write it", id.0),
            ));
        }
    }
    if w.collection.feed(publisher)?.medium.as_deref() != Some("publisher") {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "not_publisher",
            text::message("error-not-publisher", &[]),
        ));
    }
    // A release is an album or a playlist (ADR 0086 item 1).
    if let Some(release) = release
        && !publisher::is_release(w.collection.feed(release)?.medium.as_deref())
    {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "not_release",
            text::message("error-not-release", &[]),
        ));
    }
    Ok(())
}

/// The draft bytes of a feed before a publisher change, for each feed
/// that the change can alter.
type DraftBytes = Vec<(FeedId, Option<Vec<u8>>)>;

fn draft_bytes(w: &Workspace, id: FeedId) -> Result<Option<Vec<u8>>, ApiError> {
    Ok(w.collection.draft(id)?.map(|draft| draft.draft_xml))
}

fn before_change(w: &Workspace, ids: &[FeedId]) -> Result<DraftBytes, ApiError> {
    ids.iter()
        .map(|&id| Ok((id, draft_bytes(w, id)?)))
        .collect()
}

/// The feeds whose draft a publisher change altered, the publisher feed
/// too, in the sequence of their IDs (ADR 0303 item 8). Each page leaves
/// out its own feed. The title is the title of the feed row.
fn changed_json(w: &Workspace, before: &DraftBytes) -> ApiResult {
    let mut changed = Vec::new();
    for (id, old) in before {
        if draft_bytes(w, *id)? != *old {
            let row = w.collection.feed(*id)?;
            changed.push(json!({ "id": id.0, "title": row.title }));
        }
    }
    Ok(Json(json!({ "changed": changed })))
}

#[derive(Deserialize)]
pub(crate) struct LinkBody {
    release: i64,
}

#[derive(Deserialize)]
pub(crate) struct RoleBody {
    #[serde(default)]
    roles: Vec<String>,
    other_roles: Option<Vec<String>>,
}

/// Link a publisher feed to a release. Both drafts change (ADR 0303
/// items 6 to 8).
pub(crate) async fn add_link(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<LinkBody>,
) -> ApiResult {
    blocking(shared, move |w| {
        let publisher_id = FeedId(id);
        let release_id = FeedId(body.release);
        check_mediums(w, publisher_id, Some(release_id))?;
        ensure_draft(w, publisher_id)?;
        ensure_draft(w, release_id)?;
        let before = before_change(w, &[publisher_id, release_id])?;
        publisher::link(&w.collection, publisher_id, release_id, None)?;
        remove_shared_kept_levels(w)?;
        changed_json(w, &before)
    })
    .await
}

/// Change the roles of one link in each draft (ADR 0253 item 21).
pub(crate) async fn set_link_roles(
    State(shared): State<Shared>,
    Path((id, release)): Path<(i64, i64)>,
    Json(body): Json<RoleBody>,
) -> ApiResult {
    blocking(shared, move |w| {
        let roles = parse_role_body(&body)?;
        let publisher_id = FeedId(id);
        let release_id = FeedId(release);
        check_mediums(w, publisher_id, Some(release_id))?;
        ensure_draft(w, publisher_id)?;
        ensure_draft(w, release_id)?;
        let before = before_change(w, &[publisher_id, release_id])?;
        w.collection.catalog_transaction(|| {
            publisher::set_link_roles(
                &w.collection,
                publisher_id,
                release_id,
                &roles,
                body.other_roles.as_deref(),
            )?;
            remove_shared_kept_levels(w)?;
            changed_json(w, &before)
        })
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct GatherBody {
    role: String,
    page_ids: Vec<i64>,
}

/// Sign or publish selected pages through the core (ADR 0254 item 21).
pub(crate) async fn gather_pages(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<GatherBody>,
) -> ApiResult {
    blocking(shared, move |w| {
        let role = PublisherRole::parse(&body.role).ok_or_else(|| {
            ApiError::new(
                StatusCode::BAD_REQUEST,
                "invalid_publisher",
                text::message("error-role-artist-label", &[]),
            )
        })?;
        let library = w.library()?;
        let set = publisher::gather_pages_with_drafts(
            &w.collection,
            Some(&library),
            FeedId(id),
            role,
            &body.page_ids.into_iter().map(FeedId).collect::<Vec<_>>(),
            |id| ensure_draft(w, id),
        )?;
        Ok(Json(
            json!({ "change_set_id": set.id, "change_set": catalog_review_json(w, &set, language)? }),
        ))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct PageChangeBody {
    action: publisher::PageAction,
    page: Option<i64>,
    releases: Vec<i64>,
}

#[derive(Deserialize)]
pub(crate) struct PageChangeQuery {
    action: publisher::PageAction,
    page: Option<i64>,
    above: Option<i64>,
    releases: Option<String>,
}

fn catalog_change_set(w: &Workspace) -> Result<Option<change_set::ChangeSet>, ApiError> {
    Ok(change_set::change_sets(&w.collection)?
        .into_iter()
        .find(|set| matches!(set.operation, RecipientOperation::Catalog)))
}

/// The open Catalog change set, when a step came after `previous`. A change
/// that made no step gives no Undo (ADR 0383 item 99).
fn catalog_set_with_new_step(
    w: &Workspace,
    previous: Option<&change_set::ChangeSet>,
) -> Result<Option<change_set::ChangeSet>, ApiError> {
    Ok(catalog_change_set(w)?.filter(|set| {
        let before = previous
            .filter(|before| before.id == set.id)
            .and_then(|before| before.catalog_steps.last());
        set.catalog_steps
            .last()
            .is_some_and(|step| Some(step) != before)
    }))
}

#[derive(Deserialize)]
pub(crate) struct ReleaseCreditBody {
    role: String,
    page: Option<i64>,
}

fn credit_role(value: &str) -> Result<PublisherRole, ApiError> {
    PublisherRole::parse(value).ok_or_else(|| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_publisher",
            text::message("error-role-any", &[]),
        )
    })
}

/// Read the release credits through the core (ADR 0257).
pub(crate) async fn release_credits(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        w.collection.feed(FeedId(id))?;
        Ok(Json(json!(publisher::release_credits(
            &w.collection,
            FeedId(id),
            language
        )?)))
    })
    .await
}

fn change_release_credit(
    w: &Workspace,
    release: FeedId,
    selection: Option<(PublisherRole, Option<FeedId>)>,
    language: Language,
    change: impl FnOnce() -> Result<(), publisher::PublisherError>,
) -> Result<(publisher::ReleaseCredits, Option<change_set::ChangeSet>), ApiError> {
    let previous = catalog_change_set(w)?;
    w.collection.feed(release)?;
    if let Some((_, Some(page))) = selection {
        w.collection.feed(page)?;
    }
    let mut started = Vec::new();
    let result = (|| {
        for id in publisher::release_credit_drafts(&w.collection, release, selection)? {
            if w.collection.feed(id)?.connector_id.is_some() && w.collection.draft(id)?.is_none() {
                started.push(id);
                ensure_draft(w, id)?;
            }
        }
        change()?;
        Ok(())
    })();
    if let Err(error) = result {
        for id in started {
            w.collection.delete_draft(id)?;
        }
        return Err(error);
    }
    let credits = publisher::release_credits(&w.collection, release, language)?;
    Ok((credits, catalog_set_with_new_step(w, previous.as_ref())?))
}

/// The answer of a credit change. `notice` is one complete sentence, and the
/// answer adds the sentence about the write.
fn credit_response(
    w: &Workspace,
    credits: &publisher::ReleaseCredits,
    set: Option<&change_set::ChangeSet>,
    notice: &str,
    language: Language,
) -> Json<Value> {
    let notice = not_written(notice, language);
    Json(json!({
        "credits": credits,
        "notice": notice,
        "change_set_id": set.map(|set| set.id),
        "change_set": set.map(|set| change_set_json(w, set, language)),
    }))
}

fn not_written(notice: &str, language: Language) -> String {
    format!(
        "{notice} {}",
        text::text(language, "release-not-written", &[])
    )
}

/// Set one credit field through the core (ADR 0257 item 8).
pub(crate) async fn set_release_credit(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<ReleaseCreditBody>,
) -> ApiResult {
    blocking(shared, move |w| {
        let release = FeedId(id);
        let role = credit_role(&body.role)?;
        let page = body.page.map(FeedId);
        let (credits, set) =
            change_release_credit(w, release, Some((role, page)), language, || {
                publisher::set_release_page(&w.collection, release, role, page)
            })?;
        let title = pipeline::draft_model(&w.collection, release)?
            .0
            .title
            .unwrap_or_default();
        let page = match role {
            PublisherRole::Artist => credits.artist.as_ref(),
            PublisherRole::Label => credits.label.as_ref(),
            _ => credits.publisher.as_ref(),
        };
        let notice = if let Some(page) = page {
            let values = [
                ("page", text::Value::Text(&page.title)),
                ("title", text::Value::Text(&title)),
            ];
            match role {
                PublisherRole::Artist => text::text(language, "release-page-artist", &values),
                PublisherRole::Label => text::text(language, "release-page-label", &values),
                _ => text::text(language, "release-page-publisher", &values),
            }
        } else {
            let values = [("title", text::Value::Text(&title))];
            if role == PublisherRole::Label {
                text::text(language, "release-independent", &values)
            } else {
                text::text(language, "release-self-published", &values)
            }
        };
        Ok(credit_response(
            w,
            &credits,
            set.as_ref(),
            &notice,
            language,
        ))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct ArtistReleasesBody {
    #[serde(default)]
    releases: Vec<FeedId>,
    #[serde(default)]
    music_index: Vec<publisher::MusicIndexRelease>,
}

/// Add releases to an artist through the core (ADR 0322 items 20 and 21).
pub(crate) async fn add_artist_releases(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<ArtistReleasesBody>,
) -> ApiResult {
    let artist = FeedId(id);
    let selected = body.music_index;
    // Refuse an incorrect page or selection before the reads.
    let asked: Vec<_> = selected
        .iter()
        .map(|release| studio_core::feed::RemoteItem {
            feed_guid: Some(release.feed_guid.clone()),
            feed_url: Some(release.feed_url.clone()),
            ..Default::default()
        })
        .collect();
    let releases = body.releases.clone();
    let web = blocking(shared.clone(), move |w| {
        w.collection.feed(artist)?;
        for &release in &releases {
            w.collection.feed(release)?;
        }
        if !asked.is_empty() {
            let library = w.library().ok();
            publisher::artist_release_drafts(
                &w.collection,
                library.as_ref(),
                artist,
                &releases,
                &asked,
            )?;
        }
        Ok(w.web.clone())
    })
    .await?;
    // The reads of the hosted feeds hold no lock of the workspace, and they
    // come before each draft (ADR 0383 item 151).
    let music_index = blocking_unlocked(move || {
        publisher::verify_music_index_releases(&web, &selected).map_err(ApiError::from)
    })
    .await?;
    blocking(shared, move |w| {
        let previous = catalog_change_set(w)?;
        let library = w.library().ok();
        let mut started = Vec::new();
        let result = (|| {
            for id in publisher::artist_release_drafts(
                &w.collection,
                library.as_ref(),
                artist,
                &body.releases,
                &music_index,
            )? {
                if w.collection.feed(id)?.connector_id.is_some()
                    && w.collection.draft(id)?.is_none()
                {
                    started.push(id);
                    ensure_draft(w, id)?;
                }
            }
            publisher::add_releases_to_artist(
                &w.collection,
                library.as_ref(),
                artist,
                &body.releases,
                &music_index,
                language,
            )
            .map_err(ApiError::from)
        })();
        let result = match result {
            Ok(result) => result,
            Err(error) => {
                for id in started {
                    w.collection.delete_draft(id)?;
                }
                return Err(error);
            }
        };
        let row = w.collection.feed(artist)?;
        let name = files_feed(w, artist)?
            .and_then(|feed| feed.title)
            .or(row.title)
            .unwrap_or_else(|| text::text(language, "untitled-feed", &[]));
        let count = result.changed.len() + result.listed.len();
        let notice = artist_releases_notice(count, &name, language);
        let set = catalog_set_with_new_step(w, previous.as_ref())?;
        Ok(Json(json!({
            "changed": result.changed,
            "unchanged": result.unchanged,
            "listed": result.listed,
            "notice": notice,
            "change_set_id": set.as_ref().map(|set| set.id),
            "change_set": set.as_ref().map(|set| change_set_json(w, set, language)),
        })))
    })
    .await
}

/// The sentence about the releases that are now on the artist page `name`.
fn artist_releases_notice(count: usize, name: &str, language: Language) -> String {
    if count == 0 {
        return text::text(
            language,
            "release-artist-unchanged",
            &[("name", text::Value::Text(name))],
        );
    }
    let added = text::text(
        language,
        "release-artist-added",
        &[
            ("count", text::Value::count(count)),
            ("name", text::Value::Text(name)),
        ],
    );
    not_written(&added, language)
}

/// Remove the release alias through the core (ADR 0257 item 3).
pub(crate) async fn clear_release_alias(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let release = FeedId(id);
        let (credits, set) = change_release_credit(w, release, None, language, || {
            publisher::clear_release_alias(&w.collection, release)
        })?;
        let notice = text::text(language, "release-alias-cleared", &[]);
        Ok(credit_response(
            w,
            &credits,
            set.as_ref(),
            &notice,
            language,
        ))
    })
    .await
}

/// Remove the other credit pages through the core (ADR 0257 item 11).
pub(crate) async fn remove_other_credit_pages(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<ReleaseCreditBody>,
) -> ApiResult {
    blocking(shared, move |w| {
        let release = FeedId(id);
        let role = credit_role(&body.role)?;
        let (credits, set) =
            change_release_credit(w, release, Some((role, None)), language, || {
                publisher::remove_other_pages(&w.collection, release, role)
            })?;
        let notice = text::text(language, "release-other-pages-removed", &[]);
        Ok(credit_response(
            w,
            &credits,
            set.as_ref(),
            &notice,
            language,
        ))
    })
    .await
}

/// Apply a page change through the core (ADR 0254 item 26).
pub(crate) async fn change_page(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<PageChangeBody>,
) -> ApiResult {
    blocking(shared, move |w| {
        let library = w.library()?;
        let request = publisher::PageChangeRequest {
            page: FeedId(id),
            action: body.action,
            selected_page: body.page.map(FeedId),
            releases: Some(body.releases.into_iter().map(FeedId).collect()),
            above: None,
        };
        let change = publisher::page_change_with_drafts(
            &w.collection,
            Some(&library),
            &request,
            false,
            language,
            |id| ensure_draft(w, id),
        )?;
        let set = catalog_change_set(w)?;
        let mut response = serde_json::to_value(&change.result)
            .map_err(|error| ApiError::internal(error.to_string()))?;
        response["change_set_id"] = json!(set.as_ref().map(|set| set.id));
        response["change_set"] = set
            .as_ref()
            .map_or(Value::Null, |set| change_set_json(w, set, language));
        Ok(Json(response))
    })
    .await
}

/// Preview a page change without database changes (ADR 0254 item 25).
pub(crate) async fn preview_page_change(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Query(query): Query<PageChangeQuery>,
) -> ApiResult {
    blocking(shared, move |w| {
        let releases = query
            .releases
            .map(|ids| {
                ids.split(',')
                    .filter(|id| !id.is_empty())
                    .map(|id| id.parse::<i64>().map(FeedId))
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|_| {
                        ApiError::new(
                            StatusCode::BAD_REQUEST,
                            "invalid_selection",
                            "use comma-separated release IDs",
                        )
                    })
            })
            .transpose()?;
        let request = publisher::PageChangeRequest {
            page: FeedId(id),
            action: query.action,
            selected_page: query.page.map(FeedId),
            releases,
            above: query.above.map(FeedId),
        };
        let library = w.library()?;
        let preview = publisher::page_change_with_drafts(
            &w.collection,
            Some(&library),
            &request,
            true,
            language,
            |id| ensure_draft(w, id),
        )?;
        Ok(Json(json!(preview)))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct CatalogUndoBody {
    change_set_id: i64,
    step: i64,
}

/// Put back the last Catalog change through the core (ADR 0254 item 37).
pub(crate) async fn undo_catalog(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
    Json(body): Json<CatalogUndoBody>,
) -> ApiResult {
    blocking(shared, move |w| {
        let set = change_set::undo_catalog_step(&w.collection, body.change_set_id, body.step)?;
        Ok(Json(
            json!({ "change_set": set.as_ref().map(|set| change_set_json(w, set, language)) }),
        ))
    })
    .await
}

/// Add a release to a publisher page draft without changing the release.
pub(crate) async fn list_release_on_page(
    State(shared): State<Shared>,
    Path((id, release)): Path<(i64, i64)>,
) -> ApiResult {
    blocking(shared, move |w| {
        let publisher_id = FeedId(id);
        check_mediums(w, publisher_id, None)?;
        ensure_draft(w, publisher_id)?;
        publisher::list_on_page(&w.collection, publisher_id, FeedId(release), None)?;
        Ok(Json(json!({ "page_id": publisher_id.0 })))
    })
    .await
}

/// Remove the link between a publisher feed and a release from both
/// drafts (ADR 0303 items 7 and 8).
pub(crate) async fn remove_link(
    State(shared): State<Shared>,
    Path((id, release)): Path<(i64, i64)>,
) -> ApiResult {
    blocking(shared, move |w| {
        let publisher_id = FeedId(id);
        let release_id = FeedId(release);
        check_mediums(w, publisher_id, None)?;
        ensure_draft(w, publisher_id)?;
        ensure_draft(w, release_id)?;
        let before = before_change(w, &[publisher_id, release_id])?;
        publisher::unlink(&w.collection, publisher_id, release_id)?;
        changed_json(w, &before)
    })
    .await
}

fn parse_role_body(body: &RoleBody) -> Result<Vec<PublisherRole>, ApiError> {
    body.roles
        .iter()
        .map(|text| PublisherRole::parse(text))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_feed",
                "give one or more roles: artist, label, hosting, curator, producer, host, author, network or sponsor",
            )
        })
}

/// Change and confirm the roles of a publisher feed. The `rel` of each link
/// changes in its draft and in each linked release (ADR 0303 item 11, ADR
/// 0082 items 7 and 8).
pub(crate) async fn set_publisher_role(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<RoleBody>,
) -> ApiResult {
    blocking(shared, move |w| {
        let roles = parse_role_body(&body)?;
        let publisher_id = FeedId(id);
        if w.collection.feed(publisher_id)?.medium.as_deref() != Some("publisher") {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "not_publisher",
                text::message("error-not-publisher", &[]),
            ));
        }
        ensure_draft(w, publisher_id)?;
        let mut releases = publisher::linked_releases(&w.collection, publisher_id)?;
        releases.sort_by_key(|release| release.0);
        for release in &releases {
            ensure_draft(w, *release)?;
        }
        let mut feeds = vec![publisher_id];
        feeds.extend(&releases);
        feeds.sort_by_key(|feed| feed.0);
        let before = before_change(w, &feeds)?;
        let kept = w.collection.catalog_transaction(|| {
            publisher::set_roles(
                &w.collection,
                publisher_id,
                &roles,
                body.other_roles.as_deref(),
            )
        })?;
        let mut kept_role_releases = std::collections::BTreeMap::<_, Vec<_>>::new();
        for (role, release) in kept {
            let row = w.collection.feed(release)?;
            kept_role_releases
                .entry(role.as_str())
                .or_default()
                .push(json!({ "id": release.0, "title": row.title }));
        }
        let Json(mut response) = changed_json(w, &before)?;
        response["kept_role_releases"] = json!(kept_role_releases);
        Ok(Json(response))
    })
    .await
}

/// Preview the Catalog effects of a publisher role change (ADR 0345 item 126).
pub(crate) async fn preview_publisher_role_moves(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<RoleBody>,
) -> ApiResult {
    blocking(shared, move |w| {
        let roles = parse_role_body(&body)?;
        let page = FeedId(id);
        check_mediums(w, page, None)?;
        let snapshot = |w: &Workspace| -> Result<_, ApiError> {
            let rows = w.collection.feeds()?;
            let feeds = rows
                .into_iter()
                .map(|row| {
                    let model = files_feed(w, row.id).ok().flatten();
                    (row, model)
                })
                .collect::<Vec<_>>();
            let kept = w.collection.kept_levels()?;
            let catalogs = publisher::catalogs_with_kept(&feeds, &kept);
            Ok((feeds, catalogs))
        };
        let moves = w.collection.rollback_transaction(|| {
            ensure_draft(w, page)?;
            let mut releases = publisher::linked_releases(&w.collection, page)?;
            releases.sort_by_key(|release| release.0);
            for release in &releases {
                ensure_draft(w, *release)?;
            }
            // The catalog before the change reads the same drafts as the
            // catalog after it. Thus only the role change gives a move.
            let (before_feeds, before_catalogs) = snapshot(w)?;
            publisher::set_roles(&w.collection, page, &roles, body.other_roles.as_deref())?;
            let (after_feeds, after_catalogs) = snapshot(w)?;
            Ok::<_, ApiError>(publisher::role_moves(
                &before_feeds,
                &after_feeds,
                &before_catalogs,
                &after_catalogs,
                page,
            ))
        })?;
        Ok(Json(json!(moves)))
    })
    .await
}

fn draft_source(w: &Workspace, id: FeedId) -> Result<Option<Feed>, ApiError> {
    let Some(draft) = w.collection.draft(id)? else {
        return Ok(None);
    };
    if draft.base_xml.is_empty() {
        return Ok(None);
    }
    let source = Document::parse_bytes(&draft.base_xml)
        .ok()
        .and_then(|document| Feed::read(&document).ok());
    Ok(source)
}

/// Each bad key of a draft. The hosted feed can keep its bad key, so that key
/// has the mark `hosted` and stops no write (ADR 0378 item 5).
fn bad_key_entries(model: &Feed, base: Option<&Feed>, language: Language) -> Vec<Value> {
    let new_bad_keys = model.new_bad_keys(language, || base.cloned());
    model
        .bad_keys(language)
        .into_iter()
        .map(|key| {
            let mut entry = json!(key);
            if !new_bad_keys.contains(&key) {
                entry["hosted"] = json!(true);
            }
            entry
        })
        .collect()
}

/// Each field that stops the write of a draft: an address that is not
/// correct, a support link with no address and a bad key (ADR 0369 item 41,
/// ADR 0373 item 50). A field of a track or of a live item also gives the
/// GUID of that item, so that Review can open its page. An address with only
/// spaces is one missing address.
fn bad_field_entries(model: &Feed, base: Option<&Feed>, language: Language) -> Vec<Value> {
    let mut missing = model.empty_support_addresses(language);
    let mut addresses = model.bad_addresses(language);
    addresses.retain(|address| missing.iter().all(|empty| empty.field != address.field));
    for empty in &mut missing {
        empty.value.clear();
    }
    let addresses = addresses
        .into_iter()
        .chain(missing)
        .map(|address| json!(address));
    let keys = bad_key_entries(model, base, language)
        .into_iter()
        .map(|mut key| {
            key["key"] = json!(true);
            key
        });
    addresses
        .chain(keys)
        .map(|mut entry| {
            if let Some(guid) = entry["field"]
                .as_str()
                .and_then(|field| item_guid_of(model, field))
            {
                entry["guid"] = json!(guid);
            }
            entry
        })
        .collect()
}

/// The GUID of the track or of the live item that the model path names.
fn item_guid_of<'a>(model: &'a Feed, field: &str) -> Option<&'a str> {
    let mut parts = field.split('/');
    let list = parts.next()?;
    let index: usize = parts.next()?.parse().ok()?;
    let item = match list {
        "items" => &model.items.get(index)?.value,
        "live_items" => &model.live_items.get(index)?.value.item,
        _ => return None,
    };
    item.guid.as_deref()
}

/// The draft as the UI edits it: the model, its revision, `changed`,
/// `bad_addresses`, `bad_keys`, `hidden` and `live_problems` (ADR 0065 item 9,
/// ADR 0074, ADR 0161 item 6). It also gives `proposals`, the People values
/// that the user can add to this draft, and `changed_places`, the places that
/// differ from `DraftRow.base_xml` (ADR 0280 items 1, 12 and 14). A feed with
/// no hosted file gives empty `changed_places`. The value of `changed` is
/// true when the draft is different from the live file. Each bad address
/// stops a write (ADR 0023).
///
/// The value of `has_host` is false for a feed with no connector and no
/// draft feed move (ADR 0067 item 6).
///
/// This route needs no host and no library: it only shows the draft.
pub(crate) fn draft_json(w: &Workspace, id: FeedId, language: Language) -> ApiResult {
    let row = w.collection.feed(id)?;
    let has_host = row.connector_id.is_some() || w.collection.draft_feed_move(id)?.is_some();
    // The state of the feed list, so that the UI updates the row of this
    // feed with no read of the list (ADR 0259 item 21).
    let draft_state = draft_state(w, &row)?;
    let (model, revision) = pipeline::draft_model(&w.collection, id)?;
    let changed = pipeline::draft_changed(&w.collection, id)?;
    let bad_addresses = model.bad_addresses(language);
    let base = draft_source(w, id)?;
    let bad_keys = bad_key_entries(&model, base.as_ref(), language);
    let hidden = model.hidden();
    let live_problems = live::problems(&model, language);
    // Each person keeps its own list, so the panel "From People" can name the
    // person and use its proposals (ADR 0280 items 3 and 4).
    let proposals = change_set::proposals(&w.collection, &[id])?;
    let changed_places = base
        .map(|base| studio_core::review::changed_places(&base, &model))
        .unwrap_or_default();
    let op3_tracks = json!({
        "prefixed": model
            .items
            .iter()
            .filter(|i| {
                i.value
                    .enclosure
                    .as_ref()
                    .and_then(|e| e.url.as_deref())
                    .is_some_and(media::has_op3_prefix)
            })
            .count(),
        "tracks": model.items.len(),
    });
    // ADR 0110 item 42: the core gives the state, and the UI keeps no copy
    // of the rule. The base file of the draft is the file that the draft
    // changes. A feed that is not readable gives no state.
    let grant_blocked_by_draft = w.collection.draft(id)?.and_then(|draft| {
        pipeline::grant_blocked_by_draft(&w.collection, id, &draft.base_xml, w.now_secs())
            .ok()
            .flatten()
    });
    let link_role_values: std::collections::BTreeMap<_, _> = model
        .remote_items
        .iter()
        .chain(model.publisher.iter().flat_map(|links| &links.remote_items))
        .filter_map(|item| item.rel.as_deref())
        .map(|rel| (rel, link_role_value(rel, language)))
        .collect();
    let mut model_json = json!(&model);
    for (entry, item) in model.remote_items.iter().enumerate() {
        model_json["remote_items"][entry]["is_release"] =
            json!(publisher::is_release(item.medium.as_deref()));
    }
    Ok(Json(json!({
        "revision": revision,
        "link_role_values": link_role_values,
        "grant_blocked_by_draft": grant_blocked_by_draft,
        "op3_tracks": op3_tracks,
        "model": model_json,
        "proposals": proposals,
        "changed_places": changed_places,
        "changed": changed,
        "bad_addresses": bad_addresses,
        "bad_keys": bad_keys,
        "hidden": hidden,
        "live_problems": live_problems,
        "stream_types": live::STREAM_TYPE_MENU,
        "has_host": has_host,
        "draft_state": draft_state,
    })))
}

/// The draft of a feed. Studio starts one from the live file when the feed
/// has none. A feed with no connector starts from its release folder.
pub(crate) async fn get_draft(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        ensure_draft(w, id)?;
        draft_json(w, id, language)
    })
    .await
}

/// Start a draft with the release folder selection of the user.
pub(crate) async fn resolve_folder_copy(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(choice): Json<pipeline::FolderCopyChoice>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        let library = w.library()?;
        pipeline::resolve_folder_copy(&mut w.collection, &library, &w.web, id, choice)?;
        draft_json(w, id, language)
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct SentDraft {
    revision: String,
    model: Feed,
}

#[derive(Deserialize)]
pub(crate) struct SentPutBack {
    revision: String,
    place: String,
}

#[derive(Deserialize)]
pub(crate) struct SentMedium {
    revision: String,
    medium: String,
}

/// Read the source bytes that define a feed's medium problem (ADR 0250 items 2 and 6).
pub(crate) async fn feed_medium_problem(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    let id = FeedId(id);
    let (bytes, public_url, web) = blocking(Arc::clone(&shared), move |w| {
        let row = w.collection.feed(id)?;
        if let Some(draft) = w.collection.draft(id)? {
            return Ok((Some(draft.base_xml), None, w.web.clone()));
        }
        let bytes =
            if let (Some(connector_id), Some(path)) = (row.connector_id, row.path.as_deref()) {
                let connector_row = w.collection.connector(connector_id)?;
                if connector_row.secret_ref.is_some() && w.vault.is_none() {
                    w.require_open_vault()?;
                }
                w.connector_of(&connector_row)?
                    .read(path)
                    .ok()
                    .flatten()
                    .map(|file| file.bytes)
            } else {
                None
            };
        Ok((bytes, row.public_url, w.web.clone()))
    })
    .await?;
    let bytes = match (bytes, public_url) {
        (Some(bytes), _) => Some(bytes),
        (None, Some(address)) => {
            blocking_unlocked(move || Ok(studio_core::outside::read_hosted(&web, &address))).await?
        }
        (None, None) => None,
    };
    let problem = bytes
        .as_deref()
        .and_then(studio_core::medium_problem::medium_problem_in_bytes);
    Ok(Json(json!({ "medium_problem": problem })))
}

/// Correct the medium in a draft (ADR 0250 items 6 and 7).
pub(crate) async fn correct_medium(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<SentMedium>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        let row = w.collection.feed(id)?;
        if row.connector_id.is_none() {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "read_only",
                "ADR 0250 item 6: correct_medium cannot repair this feed because it has no file host",
            ));
        }
        ensure_draft(w, id)?;
        pipeline::correct_medium(&w.collection, id, &body.revision, &body.medium)?;
        draft_json(w, id, language)
    })
    .await
}

/// Replace the model of the draft (ADR 0022). The hosted file does not
/// change.
pub(crate) async fn put_draft(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<SentDraft>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        ensure_draft(w, id)?;
        pipeline::replace_model(&w.collection, id, &body.revision, body.model)?;
        draft_json(w, id, language)
    })
    .await
}

/// Put one changed place of a feed draft back to its source (ADR 0301 items 2 to 4).
pub(crate) async fn put_back_draft_place(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<SentPutBack>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        ensure_draft(w, id)?;
        w.collection.draft(id)?.ok_or_else(|| {
            ApiError::new(
                StatusCode::NOT_FOUND,
                "draft_missing",
                text::message("error-draft-missing", &[]),
            )
        })?;
        let source = draft_source(w, id)?.ok_or_else(|| {
            ApiError::new(
                StatusCode::CONFLICT,
                "place_not_changed",
                "ADR 0301 item 3: use a place from changed_places when the source is readable",
            )
        })?;
        let (current, _) = pipeline::draft_model(&w.collection, id)?;
        let places = studio_core::review::changed_places(&source, &current);
        if !places.fields.iter().any(|place| place == &body.place) {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "place_not_changed",
                "ADR 0301 item 3: put back a place returned by changed_places",
            ));
        }
        let updated = studio_core::review::put_back_place(&source, &current, &body.place)
            .ok_or_else(|| {
                ApiError::new(
                    StatusCode::BAD_REQUEST,
                    "invalid_place",
                    "the changed place is not valid",
                )
            })?;
        pipeline::replace_model(&w.collection, id, &body.revision, updated)?;
        draft_json(w, id, language)
    })
    .await
}

/// The roles of a `rel` value and their label.
fn link_role_value(rel: &str, language: Language) -> serde_json::Value {
    let roles = studio_core::collection::PublisherRoles::from_rel(rel);
    let label = publisher::role_kind(&roles, language).map(|(_, label)| label);
    json!({ "roles": roles.words().collect::<Vec<_>>(), "label": label })
}

/// The roles of each publisher link in a merge plan, for both sides.
fn merge_role_values(
    plan: &studio_core::merge::MergePlan,
    language: Language,
) -> std::collections::BTreeMap<String, serde_json::Value> {
    plan.kept
        .iter()
        .chain(&plan.incoming)
        .chain(&plan.conflicts)
        .flat_map(|field| {
            [&field.mine, &field.hosted]
                .into_iter()
                .flatten()
                .map(|value| match field.key.as_str() {
                    "remote_items" => value,
                    "publisher" | "podroll" => &value["remote_items"],
                    _ => &serde_json::Value::Null,
                })
        })
        .filter_map(serde_json::Value::as_array)
        .flatten()
        .filter_map(|link| link["rel"].as_str())
        .map(|rel| (rel.to_owned(), link_role_value(rel, language)))
        .collect()
}

/// What a merge of the hosted file into the draft does (ADR 0129 item 2).
pub(crate) async fn get_draft_merge(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        // A feed with no file host merges the file at its public address
        // (ADR 0370 item 38).
        let (plan, version, revision) = if w.collection.feed(id)?.connector_id.is_none() {
            pipeline::merge_plan_public(&w.collection, &w.web, id)?
        } else {
            pipeline::merge_plan(&w.collection, writer(w, id)?.as_ref(), id)?
        };
        Ok(Json(
            json!({ "link_role_values": merge_role_values(&plan, language), "plan": plan, "version": version, "revision": revision }),
        ))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct SentMerge {
    version: String,
    revision: String,
    #[serde(default)]
    choices: std::collections::BTreeMap<String, studio_core::merge::Side>,
}

/// Merge the hosted file into the draft (ADR 0129 items 3 to 6).
pub(crate) async fn post_draft_merge(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<SentMerge>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        let (version, revision, choices) = (&body.version, &body.revision, &body.choices);
        if w.collection.feed(id)?.connector_id.is_none() {
            pipeline::merge_draft_public(&w.collection, &w.web, id, version, revision, choices)?;
        } else {
            let made = writer(w, id)?;
            pipeline::merge_draft(&w.collection, made.as_ref(), id, version, revision, choices)?;
        }
        draft_json(w, id, language)
    })
    .await
}

/// The check of stage 1 of ADR 0126 for the draft of a feed, for Review.
/// The route takes the facts of the draft under the lock of the workspace
/// and releases the lock. The reads then run with no lock, so that a slow
/// host does not stop another request. The route changes nothing.
pub(crate) async fn link_check(State(shared): State<Shared>, Path(id): Path<i64>) -> ApiResult {
    let request = blocking(shared, move |w| {
        let id = FeedId(id);
        ensure_draft(w, id)?;
        let hosts = w.hosts()?;
        LinkRequest::new(w, &hosts, id, false)
    })
    .await?;
    let checked = blocking_unlocked(move || Ok(request.read().checked)).await?;
    let mut response = to_json(checked.report())?;
    if checked.index_unread() {
        response.0["index_unread"] = json!(true);
    }
    Ok(response)
}

#[derive(Deserialize)]
pub(crate) struct SentRepair {
    revision: String,
}

/// Apply the repair "Use the Public Address" to the draft (ADR 0126 item
/// 20). The route changes the draft only. It never writes to a host.
pub(crate) async fn use_public_address(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<SentRepair>,
) -> ApiResult {
    repair_draft(
        shared,
        id,
        body,
        move_link::Repair::UsePublicAddress,
        language,
    )
    .await
}

/// Apply the repair "Remove the Tag" to the draft (ADR 0126 item 20). The
/// route changes the draft only. It never writes to a host.
pub(crate) async fn remove_tag(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<SentRepair>,
) -> ApiResult {
    repair_draft(shared, id, body, move_link::Repair::RemoveTag, language).await
}

/// Encode each space in the addresses of the releases of a feed (ADR 0023
/// item 9).
pub(crate) async fn encode_link_spaces(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<SentRepair>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        ensure_draft(w, id)?;
        pipeline::encode_link_spaces(&w.collection, id, &body.revision)?;
        draft_json(w, id, language)
    })
    .await
}

async fn repair_draft(
    shared: Shared,
    id: i64,
    body: SentRepair,
    repair: move_link::Repair,
    language: Language,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        ensure_draft(w, id)?;
        let hosts = w.hosts()?;
        pipeline::apply_repair(&w.collection, &hosts, id, repair, &body.revision)?;
        draft_json(w, id, language)
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct NewLiveItem {
    title: String,
    start: String,
    /// The GUID of the ended show that gives the content (ADR 0380 item 56).
    #[serde(default)]
    next_after: Option<String>,
}

/// Add a live item to the draft of a music feed (ADR 0303 items 36 and 37).
/// The route changes the draft only. It never writes to a host.
pub(crate) async fn add_live_item(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<NewLiveItem>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        let invalid = |message: &str| {
            ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_live_item",
                message,
            )
        };
        let title = body.title.trim();
        let start = body.start.trim();
        if title.is_empty() || start.is_empty() {
            return Err(invalid("give the title and the start time of the show"));
        }
        ensure_writable_draft(w, id)?;
        let (mut model, revision) = pipeline::draft_model(&w.collection, id)?;
        if !live::accepts_medium(model.medium.as_deref()) {
            return Err(invalid(
                "Only an album feed or a podcast can have a live show.",
            ));
        }
        let added = match &body.next_after {
            None => live::new_live_item(title, start),
            Some(guid) => {
                let ended = model
                    .live_items
                    .iter()
                    .find(|entry| entry.value.item.guid.as_deref() == Some(guid.as_str()))
                    .ok_or_else(|| invalid("The ended show is not in the draft."))?;
                live::next_live_item(&ended.value, title, start)
                    .map_err(|e| invalid(&e.to_string()))?
            }
        };
        model.live_items.push(Entry::new(added));
        pipeline::replace_model(&w.collection, id, &revision, model)?;
        draft_json(w, id, language)
    })
    .await
}

/// The draft answer of a route that replaced the draft `previous`. The page
/// compares this revision with its own, so that an undo step does not remove a
/// change of a different window (ADR 0375 item 8).
fn draft_json_after(w: &Workspace, id: FeedId, previous: &str, language: Language) -> ApiResult {
    let mut answer = draft_json(w, id, language)?;
    answer.0["previous_revision"] = json!(previous);
    Ok(answer)
}

#[derive(Deserialize)]
pub(crate) struct SentLiveValue {
    protocol: Option<String>,
    uri: Option<String>,
}

/// Change one live value in the draft through the core.
pub(crate) async fn set_live_value(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path((id, guid)): Path<(i64, String)>,
    Json(body): Json<SentLiveValue>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        ensure_draft(w, id)?;
        let (mut model, revision) = pipeline::draft_model(&w.collection, id)?;
        let entry = model
            .live_items
            .iter_mut()
            .find(|entry| entry.item.guid.as_deref() == Some(&guid))
            .ok_or_else(|| {
                ApiError::new(
                    StatusCode::NOT_FOUND,
                    "not_found",
                    "The draft has no show with this GUID.",
                )
            })?;
        if let Some(uri) = body.uri.as_deref().filter(|uri| !uri.trim().is_empty()) {
            let protocol = body.protocol.as_deref().unwrap_or_default();
            live::set_live_value(&mut entry.value, protocol, uri);
            if protocol == "musicindex" {
                live::fill_socket_io(&mut entry.value);
            }
        } else {
            live::remove_live_value(&mut entry.value, body.protocol.as_deref());
        }
        pipeline::replace_model(&w.collection, id, &revision, model)?;
        draft_json_after(w, id, &revision, language)
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct SentLiveStatus {
    status: String,
}

/// Change the status of a live item in the draft (ADR 0303 item 40). The
/// route changes the draft only. It never writes to a host.
pub(crate) async fn set_live_status(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path((id, guid)): Path<(i64, String)>,
    Json(body): Json<SentLiveStatus>,
) -> ApiResult {
    let bad = |message: String| ApiError::new(StatusCode::CONFLICT, "bad_status", message);
    let next = LiveStatus::parse(&body.status)
        .filter(|s| *s != LiveStatus::Pending)
        .ok_or_else(|| bad("the status is live or ended".to_owned()))?;
    // ADR 0162 item 6: a change to `live` checks the stream before it
    // changes the draft. The request to the stream server runs with no lock
    // of the workspace. A change of the draft meanwhile makes the revision
    // stale, and the write below then refuses.
    let mut checked_revision = None;
    if next == LiveStatus::Live {
        let guid_read = guid.clone();
        let (streams, url, revision) = blocking(shared.clone(), move |w| {
            let id = FeedId(id);
            ensure_draft(w, id)?;
            let (model, revision) = pipeline::draft_model(&w.collection, id)?;
            let url = model
                .live_items
                .iter()
                .find(|e| e.value.item.guid.as_deref() == Some(guid_read.as_str()))
                .map(|e| {
                    e.value
                        .item
                        .enclosure
                        .as_ref()
                        .and_then(|enclosure| enclosure.url.clone())
                        .unwrap_or_default()
                });
            Ok((w.stream_checker(), url, revision))
        })
        .await?;
        if let Some(url) = url {
            let status = blocking_unlocked(move || Ok(streams.check_stream(&url))).await?;
            // The text goes into an error, so it is in English.
            if let Some(text) = status.refusal(Language::En) {
                return Err(ApiError::new(StatusCode::CONFLICT, "stream_not_live", text));
            }
            checked_revision = Some(revision);
        }
    }
    blocking(shared, move |w| {
        let id = FeedId(id);
        ensure_draft(w, id)?;
        let (mut model, revision) = pipeline::draft_model(&w.collection, id)?;
        // A draft that changed during the check of the stream is a stale
        // draft, as for each other change of the draft.
        if checked_revision.is_some_and(|checked| checked != revision) {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "stale_revision",
                "the draft changed during the check of the stream: try again",
            ));
        }
        let Some(entry) = model
            .live_items
            .iter_mut()
            .find(|e| e.value.item.guid.as_deref() == Some(guid.as_str()))
        else {
            return Err(ApiError::new(
                StatusCode::NOT_FOUND,
                "not_found",
                "the draft has no live show with this guid",
            ));
        };
        live::set_status(
            &mut entry.value,
            next,
            i64::try_from(unix_now()).unwrap_or(i64::MAX),
        )
        .map_err(|e| bad(e.to_string()))?;
        pipeline::replace_model(&w.collection, id, &revision, model)?;
        draft_json(w, id, language)
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct StreamAddress {
    url: String,
    /// The stream type of the show, for the warning of ADR 0162 item 9.
    #[serde(default)]
    media_type: Option<String>,
}

/// Check the stream at an address, for the button Check Stream (ADR 0162
/// items 1 and 2). The check writes nothing and holds no lock. The answer
/// gives `live`, `server_type`, `cause`, `fill_type`, `fill_label` and
/// `type_warning`.
pub(crate) async fn check_stream(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Json(body): Json<StreamAddress>,
) -> ApiResult {
    let streams = blocking(shared, |w| Ok(w.stream_checker())).await?;
    let status =
        blocking_unlocked(move || Ok(streams.check_stream(&media::plain_address(&body.url))))
            .await?;
    // The page fills the menu type for a known name of the same type.
    let fill_type = status.server_type.as_deref().map(live::filled_stream_type);
    let fill_label = fill_type.as_deref().map(live::stream_type_label);
    let type_warning = status
        .server_type
        .as_deref()
        .and_then(|server| live::stream_type_warning(server, body.media_type.as_deref(), language));
    Ok(Json(json!({
        "live": status.live,
        "server_type": status.server_type,
        "cause": status.cause.map(|cause| cause.text(language)),
        "fill_type": fill_type,
        "fill_label": fill_label,
        "type_warning": type_warning,
    })))
}

/// The stream type that the core suggests for the extension of an address
/// (ADR 0162 item 5). The answer gives `media_type`, or null.
pub(crate) async fn suggest_stream_type(Json(body): Json<StreamAddress>) -> ApiResult {
    Ok(Json(json!({
        "media_type": live::suggested_stream_type(&body.url),
    })))
}

#[derive(Deserialize)]
pub(crate) struct SentListing {
    hidden: bool,
}

/// Hide the draft from apps, or show it again (ADR 0063 items 3 and 4, ADR
/// 0065 item 7). The route changes the draft only. It never writes to a host.
pub(crate) async fn set_listing(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<SentListing>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        ensure_draft(w, id)?;
        let (mut model, revision) = pipeline::draft_model(&w.collection, id)?;
        model.set_hidden(body.hidden);
        pipeline::replace_model(&w.collection, id, &revision, model)?;
        draft_json_after(w, id, &revision, language)
    })
    .await
}

/// Hide the draft from one platform, or show it again (ADR 0063 item 5, ADR
/// 0065 item 7). The route changes the draft only. It never writes to a host.
pub(crate) async fn set_platform_listing(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path((id, platform)): Path<(i64, String)>,
    Json(body): Json<SentListing>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        ensure_draft(w, id)?;
        let (mut model, revision) = pipeline::draft_model(&w.collection, id)?;
        if !model.set_platform_hidden(&platform, body.hidden) {
            return Err(ApiError::new(
                StatusCode::NOT_FOUND,
                "not_found",
                "the draft has no block for this platform",
            ));
        }
        pipeline::replace_model(&w.collection, id, &revision, model)?;
        draft_json_after(w, id, &revision, language)
    })
    .await
}

/// Remove the draft, with the rows and the copies of its pending files. The
/// hosted file does not change (ADR 0032 item 12).
pub(crate) async fn delete_draft(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        let id = FeedId(id);
        // A new release has no file on the host until its first write. With
        // no draft, Studio cannot start a draft again, so the release keeps
        // its draft (ADR 0032 item 9).
        if let Some(draft) = w.collection.draft(id)?
            && draft.base_version.is_none()
        {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "no_hosted_file",
                text::message("error-no-hosted-file", &[]),
            ));
        }
        pipeline::discard_draft(&w.collection, id)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

/// The diff between the live file and the draft, with the ID that the user
/// approves, the pending files that the write puts on the host, and each
/// host operation of the release (ADR 0036 item 14).
///
/// This needs the library, because the diff also gives each host
/// operation of the release. It gives 409 `no_library` when Studio has no
/// library folder yet.
///
/// The route after `POST .../operations` and `DELETE .../operations/{op}`
/// gives this too, so that the UI sees the new diff with no second
/// request.
/// The active apps with their live value origins, for the review sheet
/// (ADR 0110 items 19 and 25).
fn review_apps(w: &Workspace) -> Result<Vec<Value>, ApiError> {
    Ok(apps::apps(&w.collection)?
        .into_iter()
        .filter(|app| app.state == apps::AppState::Active && app.live_value_origin.is_some())
        .map(|app| {
            json!({
                "id": app.id,
                "name": app.name,
                "short_key": app.pubkey.as_deref().map(apps::short_key),
                "live_value_origin": app.live_value_origin,
            })
        })
        .collect())
}

/// Run a route that changes work with the time of a server (ADR 0127 item
/// 13). The steps are:
///
/// 1. Under the lock, `prepare` does the work of the route and gives the URL
///    of the draft.
/// 2. With no lock of the workspace, the source asks each server with no
///    current answer.
/// 3. Under the lock, `finish` gets the checked time.
///
/// The workspace is not locked during a request. A route that dates a change goes
/// through this function, so that it cannot miss a step.
async fn with_checked_time<T, P, F>(shared: Shared, prepare: P, finish: F) -> Result<T, ApiError>
where
    T: Send + 'static,
    P: FnOnce(&mut Workspace) -> Result<TimeNeed, ApiError> + Send + 'static,
    F: FnOnce(&mut Workspace, Option<CheckedTime>) -> Result<T, ApiError> + Send + 'static,
{
    let request = blocking(shared.clone(), move |w| {
        let need = prepare(w)?;
        Ok(w.time_request(need.feed_url, need.purpose))
    })
    .await?;
    let checked = blocking_unlocked(move || Ok(request.ask())).await?;
    blocking(shared, move |w| finish(w, checked)).await
}

/// The time that a route needs. `feed_url` is the URL of the draft.
struct TimeNeed {
    feed_url: Option<String>,
    purpose: TimePurpose,
}

/// The URL of the draft of a feed for the check of the time of a server.
/// A failure gives none, so that the check never stops a route.
fn draft_time_url(w: &Workspace, id: FeedId) -> Option<String> {
    let hosts = w.hosts().ok()?;
    pipeline::time_url(&w.collection, &hosts, id).ok().flatten()
}

/// Run `prepare` under the lock, and then give the diff of the draft with
/// its build date (ADR 0127 items 4 to 12). Each route that gives a diff
/// goes through this function.
pub(crate) async fn diff_after<P>(
    shared: Shared,
    id: FeedId,
    language: Language,
    prepare: P,
) -> ApiResult
where
    P: FnOnce(&mut Workspace) -> Result<(), ApiError> + Send + 'static,
{
    let (checked, urls, revision, temporary, mut missing, files, streams, links) =
        with_checked_time(
            shared.clone(),
            move |w| {
                prepare(w)?;
                // A draft with no change, or with its new date, needs no
                // request (ADR 0127 items 4 and 5).
                Ok(TimeNeed {
                    feed_url: draft_time_url(w, id),
                    purpose: if pipeline::needs_build_date(&w.collection, id)? {
                        TimePurpose::Review
                    } else {
                        TimePurpose::Known
                    },
                })
            },
            move |w, checked| {
                pipeline::set_build_date(&w.collection, id, checked)?;
                let hosts = w.hosts()?;
                pipeline::ensure_manual_self_link(&w.collection, &hosts, id)?;
                let inputs = pipeline::check_inputs(&w.collection, &hosts, id)?;
                let temporary = studio_core::feed_reads::TemporaryFiles::for_feed(
                    &w.collection,
                    &hosts,
                    id,
                    &inputs.links.feed,
                )?;
                let missing = crate::feed_check::stored(w, id, &inputs.base_key)
                    .map(|net| net.missing_files.clone())
                    .unwrap_or_default();
                Ok((
                    checked,
                    pipeline::changed_live_stream_urls(&w.collection, id)?,
                    inputs.revision,
                    temporary,
                    missing,
                    w.file_reader.clone(),
                    w.stream_checker(),
                    LinkRequest::new(w, &hosts, id, true)?,
                ))
            },
        )
        .await?;
    let (answers, missing, links) = blocking_unlocked(move || {
        temporary.update_missing(files.0.as_ref(), &mut missing);
        let answers = urls
            .into_iter()
            .map(|url| (url.clone(), streams.check_stream(&url)))
            .collect();
        Ok((answers, missing, links.read()))
    })
    .await?;
    blocking(shared, move |w| {
        diff_json_with_streams(
            w,
            id,
            checked,
            &AnsweredStreams(answers),
            (&revision, &missing),
            &links,
            language,
        )
    })
    .await
}

struct AnsweredStreams(HashMap<String, studio_core::stream::StreamStatus>);

impl studio_core::stream::StreamCheck for AnsweredStreams {
    fn check_stream(&self, url: &str) -> studio_core::stream::StreamStatus {
        self.0
            .get(url)
            .cloned()
            .unwrap_or(studio_core::stream::StreamStatus {
                live: false,
                server_type: None,
                cause: Some(studio_core::stream::StreamCause::NotChecked),
            })
    }
}

/// The rows of Review for each missing file. A read of a different draft
/// revision does not count, so the stored read then gives the files.
fn review_missing_files(
    w: &Workspace,
    id: FeedId,
    missing: (&str, &HashMap<String, u16>),
    check_inputs: &pipeline::CheckInputs,
    diff: &pipeline::Diff,
    language: Language,
) -> Vec<studio_core::review::MissingFileRow> {
    Some(missing)
        .filter(|(revision, _)| *revision == check_inputs.revision)
        .map(|(_, missing)| missing)
        .or_else(|| {
            crate::feed_check::stored(w, id, &check_inputs.base_key).map(|net| &net.missing_files)
        })
        .map(|missing| {
            studio_core::review::missing_file_rows(
                &check_inputs.links.feed,
                missing,
                &diff.operations,
                language,
            )
        })
        .unwrap_or_default()
}

fn diff_json_with_streams(
    w: &Workspace,
    id: FeedId,
    checked: Option<CheckedTime>,
    streams: &dyn studio_core::stream::StreamCheck,
    missing: (&str, &HashMap<String, u16>),
    links: &ReviewLinks,
    language: Language,
) -> ApiResult {
    let hosts = w.hosts()?;
    let library = w.library()?;
    // The core sets the date one time for a change, so a second diff has
    // the same ID (ADR 0127 items 4 and 5).
    let build_date = pipeline::set_build_date(&w.collection, id, checked)?;
    let mut diff = pipeline::diff_checked(&w.collection, &hosts, &library, streams, id, language)?;
    studio_core::review::word_hidden_row(&mut diff.fields, language);
    let base = w.collection.draft(id)?.map(|draft| draft.base_xml);
    let newer_writer = base
        .as_deref()
        .and_then(outside::writer)
        .and_then(|writer| writer.newer)
        .unwrap_or(false);
    let page_refusal = feed_page_refusal(w, id)?;
    let (feed, _) = pipeline::draft_model(&w.collection, id)?;
    let bad_fields = bad_field_entries(&feed, draft_source(w, id)?.as_ref(), language);
    let page_refusal_link = if page_refusal == Some("no_artist_page") {
        let targets = studio_core::feed_check::link_targets(&w.collection)?;
        studio_core::feed_check::link_with_no_role(&feed)
            .and_then(|link| studio_core::feed_check::no_role_link_title(link, &targets))
    } else {
        None
    };
    links.check_current(w, &hosts, id)?;
    let guid_change = pipeline::guid_change_at(&w.collection, id, &links.index_at_address)?;
    let also_write = linked_feeds_to_write(w, &library, id)?;
    let check_inputs = pipeline::check_inputs(&w.collection, &hosts, id)?;
    let missing_files = review_missing_files(w, id, missing, &check_inputs, &diff, language);
    let file_moves = studio_core::review::file_move_rows(
        &w.collection,
        &hosts,
        id,
        crate::feed_check::stored(w, id, &check_inputs.base_key),
        language,
    )?;
    let grant_apps = serde_json::Map::<String, Value>::new();
    let mut response = json!({
        "id": diff.id.as_str(),
        "revision": check_inputs.revision,
        "unified": diff.unified,
        "fields": diff.fields,
        "lines": diff.lines,
        "uncovered": diff.uncovered,
        "replaced_generator": diff.replaced_generator,
        "stream_problems": diff.stream_problems,
        "changed": diff.changed,
        "files": diff.files,
        "operations": diff.operations,
        "audio_replacements": diff.audio_replacements,
        "missing_files": missing_files,
        "file_moves": file_moves,
        "blocked": diff.blocked,
        "feed_move": diff.feed_move,
        "announcements": diff.announcements,
        "announce_skip": diff.announce_skip,
        "folder_upload": diff.folder_upload,
        "host_address_move": diff.host_address_move.as_ref().map(|movement| json!({
            "from_url": movement.from_url, "url": movement.url, "pointer": movement.pointer,
        })),
        "grants": diff.grants,
        "grant_apps": grant_apps,
        "build_date": build_date,
        "newer_writer": newer_writer,
        "page_refusal": page_refusal,
        "bad_fields": bad_fields,
        "link_check": links.checked.report(),
        "index_warning": feed_index_warning(w, id)?,
        "page_refusal_link": page_refusal_link,
        "also_write": also_write,
        "apps": review_apps(w)?,
        "events": diff
            .events
            .iter()
            .map(|event| json!({
                "connector_id": event.connector_id,
                "user_signs": event.user_signs,
                "event": event.to_json(),
            }))
            .collect::<Vec<_>>(),
    });
    if let Some(change) = guid_change {
        response["guid_change"] = json!(change);
    }
    if links.checked.index_unread()
        || matches!(links.index_at_address, pipeline::IndexAtAddress::Unread)
    {
        response["index_unread"] = json!(true);
    }
    Ok(Json(response))
}

fn first_write_address(
    w: &Workspace,
    hosts: &Hosts,
    id: FeedId,
) -> Result<Option<String>, ApiError> {
    let row = w.collection.feed(id)?;
    if row.last_version.is_some() || w.collection.feed_write(id)?.is_some() {
        return Ok(None);
    }
    Ok(pipeline::time_url(&w.collection, hosts, id)?)
}

struct LinkRequest {
    stage: move_link::StageOne,
    first_address: Option<String>,
    index: MusicIndex,
    reader: crate::workspace::LinkReader,
}

struct ReviewLinks {
    checked: move_link::CheckedLinks,
    first_address: Option<String>,
    index_at_address: pipeline::IndexAtAddress,
}

impl LinkRequest {
    fn new(
        w: &Workspace,
        hosts: &Hosts,
        id: FeedId,
        check_first_write: bool,
    ) -> Result<Self, ApiError> {
        Ok(Self {
            stage: pipeline::stage_one_for(&w.collection, hosts, id)?,
            first_address: if check_first_write {
                first_write_address(w, hosts, id)?
            } else {
                None
            },
            index: w.index.clone(),
            reader: w.link_reader.clone(),
        })
    }

    fn read(self) -> ReviewLinks {
        // Stage 1 and the first-write check can ask for the same address.
        let mut answers = HashMap::new();
        let mut lookup = |url: &str| {
            answers
                .entry(url.to_owned())
                .or_insert_with(|| self.index.feeds_by_url(url).ok())
                .clone()
        };
        let checked = self.stage.check(self.reader.0.as_ref(), &mut lookup);
        let index_at_address = self
            .first_address
            .as_deref()
            .map_or(pipeline::IndexAtAddress::NotAsked, |address| {
                index_at_url(address, lookup(address))
            });
        ReviewLinks {
            checked,
            first_address: self.first_address,
            index_at_address,
        }
    }
}

fn index_at_url(address: &str, rows: Option<Vec<(String, String)>>) -> pipeline::IndexAtAddress {
    match rows {
        Some(rows) => pipeline::IndexAtAddress::Read(
            rows.into_iter()
                .filter(|(_, matched)| {
                    matched == address
                        || studio_core::feed_check::same_but_spelling(matched, address)
                })
                .collect(),
        ),
        None => pipeline::IndexAtAddress::Unread,
    }
}

impl ReviewLinks {
    fn check_upload(
        &self,
        w: &Workspace,
        hosts: &Hosts,
        id: FeedId,
        starting: bool,
    ) -> Result<(), ApiError> {
        if !self
            .checked
            .matches(&pipeline::stage_one_for(&w.collection, hosts, id)?)
        {
            return Err(stale_links());
        }
        if let Some(refusal) = &self.checked.report().refusal
            && (starting || refusal.condition == move_link::Condition::IndexGuid)
        {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "bad_move_link",
                refusal.to_string(),
            )
            .with_details(json!(refusal)));
        }
        Ok(())
    }

    fn check_current(&self, w: &Workspace, hosts: &Hosts, id: FeedId) -> Result<(), ApiError> {
        if self.first_address != first_write_address(w, hosts, id)?
            || !self
                .checked
                .matches(&pipeline::stage_one_for(&w.collection, hosts, id)?)
        {
            return Err(stale_links());
        }
        Ok(())
    }
}

fn stale_links() -> ApiError {
    ApiError::new(
        StatusCode::CONFLICT,
        "diff_not_approved",
        "The draft links changed. Examine the diff again.",
    )
}

async fn read_upload_links(
    shared: Shared,
    id: FeedId,
    check_first_write: bool,
) -> Result<Option<ReviewLinks>, ApiError> {
    let request = blocking(shared, move |w| {
        if w.collection.draft(id)?.is_none() {
            return Ok(None);
        }
        Ok(Some(LinkRequest::new(
            w,
            &w.hosts()?,
            id,
            check_first_write,
        )?))
    })
    .await?;
    blocking_unlocked(move || Ok(request.map(LinkRequest::read))).await
}

/// The feeds with a changed link for Review (ADR 0251 item 2).
fn linked_feeds_to_write(
    w: &Workspace,
    library: &Library,
    id: FeedId,
) -> Result<Vec<Value>, ApiError> {
    let mut linked = Vec::new();
    let mut included = std::collections::HashSet::new();
    for changed in publisher::changed_links(&w.collection, Some(library), id)? {
        let row = w.collection.feed(changed.feed)?;
        let (feed, _) = pipeline::draft_model(&w.collection, changed.feed)?;
        let artist = row.medium.as_deref() == Some("publisher")
            && row.publisher_roles.contains(&PublisherRole::Artist);
        linked.push(json!({
            "id": changed.feed.0,
            "title": feed.title.or(row.title),
            "side": changed.side,
            "artist": artist,
            "change": changed.change,
            "refusal": feed_page_refusal(w, changed.feed)?,
            "index_warning": feed_index_warning(w, changed.feed)?,
            "via": null,
        }));
        included.insert(changed.feed);
        if changed.side == publisher::LinkSide::Release {
            for page in publisher::changed_links(&w.collection, Some(library), changed.feed)? {
                if page.side != publisher::LinkSide::Page
                    || page.feed == id
                    || !included.insert(page.feed)
                {
                    continue;
                }
                let row = w.collection.feed(page.feed)?;
                let (feed, _) = pipeline::draft_model(&w.collection, page.feed)?;
                let artist = row.medium.as_deref() == Some("publisher")
                    && row.publisher_roles.contains(&PublisherRole::Artist);
                linked.push(json!({
                    "id": page.feed.0,
                    "title": feed.title.or(row.title),
                    "side": page.side,
                    "artist": artist,
                    "change": page.change,
                    "refusal": feed_page_refusal(w, page.feed)?,
                    "index_warning": feed_index_warning(w, page.feed)?,
                    "via": changed.feed.0,
                }));
            }
        }
    }
    Ok(linked)
}

/// Give the core warning for the current draft (ADR 0267 item 9).
fn feed_index_warning(w: &Workspace, id: FeedId) -> Result<Option<&'static str>, ApiError> {
    let (feed, _) = pipeline::draft_model(&w.collection, id)?;
    Ok(studio_core::feed_check::index_warning(&feed)
        .map(studio_core::feed_check::IndexWarning::code))
}

/// Give the page-rule refusal for a draft. A feed-file deletion, a feed
/// that is hidden from apps and a feed of an open change set have no
/// refusal (ADR 0256 item 22).
fn feed_page_refusal(w: &Workspace, id: FeedId) -> Result<Option<&'static str>, ApiError> {
    if w.collection.has_draft_feed_delete(id)?
        || w.collection.has_unwritten_change_set_change(id)?
    {
        return Ok(None);
    }
    let (feed, _) = pipeline::draft_model(&w.collection, id)?;
    if feed.hidden() {
        return Ok(None);
    }
    Ok(
        studio_core::feed_check::page_refusal(&feed)
            .map(studio_core::feed_check::PageRefusal::code),
    )
}

pub(crate) async fn get_diff(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    let id = FeedId(id);
    diff_after(shared, id, language, move |w| ensure_draft(w, id)).await
}

#[derive(Deserialize)]
pub(crate) struct Write {
    diff_id: String,
    #[serde(default)]
    confirm_guid_change: Option<String>,
    /// The events that the user signed for the planned events of the
    /// diff (ADR 0050 item 12).
    #[serde(default)]
    signed_events: Vec<Value>,
}

/// The API error of a step of an upload session (ADR 0293 items 12 to 28).
pub(crate) fn upload_error(error: manual_upload::UploadError) -> ApiError {
    use manual_upload::UploadError as E;
    let conflict =
        |code: &'static str, message: &str| ApiError::new(StatusCode::CONFLICT, code, message);
    match error {
        E::NotManualHost => conflict(
            "not_manual_host",
            "the feed does not use a manual file host",
        ),
        E::NoSession => ApiError::new(
            StatusCode::NOT_FOUND,
            "no_upload_session",
            "start the upload session first",
        ),
        E::DiffNotApproved => conflict(
            "diff_not_approved",
            "the draft changed after Review; review the feed again",
        ),
        E::LiveReadFailed => conflict(
            "live_feed_unavailable",
            "Studio could not read the live feed; check its address and try again",
        ),
        E::RowNotFound => ApiError::new(
            StatusCode::NOT_FOUND,
            "upload_row_not_found",
            "this file is not in the upload session",
        ),
        E::FileNotDifferent => conflict(
            "file_not_different",
            "check the pasted address before you accept it",
        ),
        E::WrongAddress => conflict(
            "wrong_file_address",
            "Upload the file to the planned address.",
        ),
        E::AddressMissing => conflict("address_missing", "paste the file address again"),
        E::ReadFailed => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "read_failed",
            "Studio could not read this address",
        ),
        E::FilesNotChecked => ApiError::new(
            StatusCode::CONFLICT,
            "files_not_checked",
            text::message("error-check-files", &[]),
        ),
        E::DifferentFile => conflict(
            "different_file",
            "the file at this address is not the file that Studio saved. Upload the saved file again.",
        ),
        E::NewAddress { before, now } => conflict(
            "new_address",
            &format!("the feed address changed: before {before}; now {now}"),
        )
        .with_details(json!({ "before": before, "now": now })),
        E::GuidChangeUnconfirmed(change) => conflict(
            "guid_change_unconfirmed",
            "Music Index has a different feed at this address. Type the feed title to confirm.",
        )
        .with_details(json!({ "guid_change": change })),
        E::Pipeline(error) => error.into(),
    }
}

#[derive(Deserialize)]
pub(crate) struct ManualSessionRequest {
    diff_id: String,
    confirm_guid_change: Option<String>,
}

/// Start or restart the upload session of the approved diff (ADR 0293 item 13).
pub(crate) async fn start_manual_upload_session(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<ManualSessionRequest>,
) -> ApiResult {
    // The session keeps the confirmation of a GUID change, so only its start
    // asks for the first address (ADR 0368 item 18).
    let links = read_upload_links(shared.clone(), FeedId(id), true).await?;
    blocking(shared, move |w| {
        let id = FeedId(id);
        let hosts = w.hosts()?;
        if let Some(links) = &links {
            links.check_upload(w, &hosts, id, true)?;
        }
        let library = w.library()?;
        let streams = w.stream_checker();
        let rows = manual_upload::start_confirmed(
            &w.collection, &hosts, &library, &w.web, streams.as_ref(), id, &body.diff_id, body.confirm_guid_change.as_deref(),
            links.as_ref().map_or(&pipeline::IndexAtAddress::NotAsked, |links| &links.index_at_address),
        ).map_err(upload_error)?;
        Ok(Json(json!({
            "feed_id": id.0,
            "rows": rows,
            "feed": { "path": manual_upload::upload_feed_path(&w.collection, id).map_err(upload_error)?, "status": "ready" }
        })))
    })
    .await
}

fn folder_upload_row(file: &manual_upload::PackageFile) -> serde_json::Value {
    json!({
        "path": file.path,
        "address": file.address,
        "kind": if file.pointer_url.is_some() { "pointer_file" } else { "written_file" },
    })
}

#[derive(Deserialize)]
pub(crate) struct UploadSessionQuery {
    with: Option<String>,
}

fn temporary_upload_session(
    w: &mut Workspace,
    feed: &FeedRow,
    host: &studio_core::collection::ConnectorRow,
    base: &str,
    also: Option<&str>,
    language: Language,
) -> ApiResult {
    let id = feed.id;
    let host_id = host.id;
    let files = manual_upload::saved_folder_package(&w.collection, id)?;
    let mut feeds = vec![id.0];
    if let Some(ids) = also {
        for other in ids.split(',') {
            let other = other.parse::<i64>().map_err(|_| {
                ApiError::new(
                    StatusCode::BAD_REQUEST,
                    "invalid_feed_id",
                    "Use a feed ID in the upload list.",
                )
            })?;
            if w.collection.feed(FeedId(other))?.connector_id != Some(host_id) {
                return Err(ApiError::new(
                    StatusCode::BAD_REQUEST,
                    "different_file_host",
                    text::message("error-same-host", &[]),
                ));
            }
            if !feeds.contains(&other) {
                feeds.push(other);
            }
        }
    }
    let mut has_files = !files.is_empty();
    for other in feeds.iter().skip(1) {
        if has_files {
            break;
        }
        has_files = !manual_upload::saved_folder_package(&w.collection, FeedId(*other))?.is_empty();
    }
    let zip_ticket = has_files
        .then(|| w.tickets.issue_upload(feeds, std::time::Instant::now()))
        .transpose()?;
    Ok(Json(json!({
        "keeps_names": true, "temporary": true, "folder_upload": true,
        "public_address": base, "connector_id": host_id, "host_name": host.shown_name(language),
        "zip_ticket": zip_ticket,
        "rows": files.iter().map(folder_upload_row).collect::<Vec<_>>(),
        "feed": { "path": feed.path },
    })))
}

/// Give the rows of the upload session and the download tickets.
#[expect(
    clippy::too_many_lines,
    reason = "the session answer has one block for each kind of file host"
)]
pub(crate) async fn get_manual_upload_session(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
    saved: Option<axum::Extension<crate::SavedExports>>,
    reveal: Option<axum::Extension<crate::FolderReveal>>,
    Path(id): Path<i64>,
    Query(query): Query<UploadSessionQuery>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        let hosts = w.hosts()?;
        let library = w.library()?;
        let feed = w.collection.feed(id)?;
        if let Some(host_id) = feed.connector_id {
            let host = w.collection.connector(host_id)?;
            if let Some(base) = manual_upload::temporary_base(&host) {
                return temporary_upload_session(
                    w,
                    &feed,
                    &host,
                    &base,
                    query.with.as_deref(),
                    language,
                );
            }
            if host.kind == "local" {
                let config: serde_json::Value = serde_json::from_str(&host.config).map_err(|error| ApiError::internal(error.to_string()))?;
                let files = manual_upload::saved_folder_package(&w.collection, id)?;
                let root = config.get("root").cloned();
                let path = root.as_ref().and_then(|value| value.as_str()).map(|root| std::path::Path::new(root).join(feed.path.as_deref().unwrap_or_default()));
                if let (Some(saved), Some(path), Some(root)) = (&saved, &path, root.as_ref().and_then(|value| value.as_str()))
                    && path.is_file()
                    && std::path::Path::new(root).canonicalize().ok().zip(path.canonicalize().ok())
                        .is_some_and(|(root, path)| path.starts_with(root))
                {
                    saved.0.record(path.clone()).map_err(ApiError::internal)?;
                }
                return Ok(Json(json!({ "keeps_names": true, "local": true, "save_folder": root, "show_folder": reveal.is_some(), "folder_path": path,
                    "public_address": config.get("base_url"), "connector_id": host_id,
                    "folder_upload": manual_upload::folder_destination(&w.collection, &hosts, id)?.is_some(),
                    "host_name": host.shown_name(language),
                    "rows": files.iter().map(folder_upload_row).collect::<Vec<_>>(),
                    "feed": { "path": feed.path } })));
            }
        }
        let view =
            manual_upload::view(&w.collection, &hosts, &library, id).map_err(upload_error)?;
        let now = std::time::Instant::now();
        let rows = view
            .rows
            .iter()
            .map(|row| {
                Ok(json!({
                    "file_id": row.file_id,
                    "path": row.path,
                    "size": row.size,
                    "media_type": row.media_type,
                    "address": row.address,
                    "planned_address": row.planned_address,
                    "applied_address": row.applied_address,
                    "status": row.status,
                    "needed": row.needed,
                    "ticket": w.tickets.issue_file(row.file_id, now)?,
                }))
            })
            .collect::<Result<Vec<_>, ApiError>>()?;
        let feed_ticket = if view.feed_ready {
            Some(
                w.tickets
                    .issue_manual_feed(id.0, view.diff_id.clone(), now)?,
            )
        } else {
            None
        };
        let feed = w.collection.feed(id)?;
        let save_folder = if w.rules.is_none() {
            feed.connector_id
                .and_then(|id| w.collection.connector(id).ok())
                .and_then(|row| {
                    serde_json::from_str::<connector::ManualHostConfig>(&row.config).ok()
                })
                .and_then(|config| config.root)
        } else {
            None
        };
        let (_, host) = manual_upload::manual_host(&w.collection, id).map_err(upload_error)?;
        let config: connector::ManualHostConfig = serde_json::from_str(&host.config).map_err(|error| ApiError::internal(error.to_string()))?;
        let zip_ticket = w.tickets.issue_upload(vec![id.0], now)?;
        Ok(Json(json!({
            "feed_id": id.0,
            "keeps_names": config.keeps_names,
            "public_address": config.base_url,
            "connector_id": feed.connector_id,
            "zip_ticket": zip_ticket,
            "save_folder": save_folder,
            "show_folder": reveal.is_some(),
            "rows": rows,
            "feed": {
                "path": manual_upload::upload_feed_path(&w.collection, id).map_err(upload_error)?,
                "ticket": feed_ticket,
                "files_done": view.files_done,
                "review_required": view.files_done && !view.feed_ready,
                "approved": view.approved,
                "diff_id": view.diff_id,
            }
        })))
    })
    .await
}

/// The download that the upload sheet asks for: the feed file, or the .zip.
#[derive(Deserialize)]
pub(crate) struct UploadDownload {
    diff_id: String,
    #[serde(default)]
    feed_file: bool,
}

/// Make the checks of an upload download before the browser starts it. The
/// page cannot read the answer of a download, so this answer gives the
/// conflict and its times (ADR 0366 items 15 and 23). The check of the feed
/// file is the check of its ticket. The answer gives a new ticket, because the
/// ticket of an open sheet can expire.
pub(crate) async fn check_manual_upload_download(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<UploadDownload>,
) -> ApiResult {
    blocking(shared, move |w| {
        let hosts = w.hosts()?.with_temporary_root(w.temporary_root());
        let library = w.library()?;
        let id = FeedId(id);
        let now = std::time::Instant::now();
        let ticket = if body.feed_file {
            manual_upload::feed_download(
                &w.collection,
                &hosts,
                &library,
                &w.web,
                id,
                &body.diff_id,
            )
            .map_err(upload_error)?;
            w.tickets.issue_manual_feed(id.0, body.diff_id, now)?
        } else {
            let files = manual_upload::package(&w.collection, &hosts, &library, &w.web, id, true)
                .map_err(upload_error)?;
            // The .zip has the feed file only after the approval of its diff.
            if files.iter().any(|file| file.bytes.is_some()) {
                manual_upload::check_shown_diff(&w.collection, id, &body.diff_id)
                    .map_err(upload_error)?;
            }
            w.tickets.issue_upload(vec![id.0], now)?
        };
        Ok(Json(json!({ "ticket": ticket })))
    })
    .await
}

/// The file to save in the desktop upload folder.
#[derive(Deserialize)]
pub(crate) struct SaveManualFile {
    file_id: Option<i64>,
    diff_id: Option<String>,
}

/// Save one upload file in the configured desktop folder (ADR 0339 item 9).
pub(crate) async fn save_manual_upload_file(
    State(shared): State<Shared>,
    saved: Option<axum::Extension<crate::SavedExports>>,
    Path(id): Path<i64>,
    Json(body): Json<SaveManualFile>,
) -> ApiResult {
    blocking(shared, move |w| {
        if w.rules.is_some() {
            return Err(not_on_server(text::message("error-server-no-save", &[])));
        }
        let hosts = w.hosts()?;
        let library = w.library()?;
        let path = manual_upload::save_file(
            &w.collection,
            &hosts,
            &library,
            &w.web,
            FeedId(id),
            body.file_id.map(studio_core::collection::LibraryFileId),
            body.diff_id.as_deref(),
        )
        .map_err(upload_error)?;
        if let Some(saved) = &saved {
            saved.0.record(path.clone()).map_err(ApiError::internal)?;
        }
        Ok(Json(
            json!({ "path": path, "name": path.file_name().map(|name| name.to_string_lossy()) }),
        ))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct ManualAddressRequest {
    address: String,
}

#[derive(Deserialize)]
pub(crate) struct ManualFeedAddressRequest {
    address: String,
    diff_id: String,
    confirm_guid_change: Option<String>,
}

/// Read each address from the shared address box.
pub(crate) async fn match_manual_upload_addresses(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<ManualAddressRequest>,
) -> ApiResult {
    blocking(shared, move |w| {
        let result = manual_upload::paste_addresses(
            &w.collection,
            &w.hosts()?,
            &w.library()?,
            &w.web,
            FeedId(id),
            &body.address,
        )
        .map_err(upload_error)?;
        Ok(Json(json!({ "addresses": result })))
    })
    .await
}

/// Save all new library files into the desktop upload folder.
pub(crate) async fn save_manual_upload_files(
    State(shared): State<Shared>,
    saved: Option<axum::Extension<crate::SavedExports>>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        if w.rules.is_some() {
            return Err(not_on_server(text::message("error-server-no-save", &[])));
        }
        let hosts = w.hosts()?;
        let library = w.library()?;
        let view = manual_upload::view(&w.collection, &hosts, &library, FeedId(id))
            .map_err(upload_error)?;
        let mut paths = Vec::new();
        for row in view
            .rows
            .iter()
            .filter(|row| row.needed || row.applied_address.is_some())
        {
            let path = manual_upload::save_file(
                &w.collection,
                &hosts,
                &library,
                &w.web,
                FeedId(id),
                Some(studio_core::collection::LibraryFileId(row.file_id)),
                None,
            )
            .map_err(upload_error)?;
            if let Some(saved) = &saved {
                saved.0.record(path.clone()).map_err(ApiError::internal)?;
            }
            paths.push(path);
        }
        Ok(Json(json!({ "paths": paths })))
    })
    .await
}

/// The approved diff that the upload sheet shows.
#[derive(Deserialize)]
pub(crate) struct ShownDiff {
    diff_id: Option<String>,
}

/// Check the public files of a folder or a manual file host. The check records
/// the write of a session only for the diff that the page shows (ADR 0377
/// item 73).
pub(crate) async fn check_upload(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    body: Option<Json<ShownDiff>>,
) -> ApiResult {
    let diff_id = body.and_then(|Json(body)| body.diff_id);
    let links = match &diff_id {
        Some(_) => read_upload_links(shared.clone(), FeedId(id), false).await?,
        None => None,
    };
    blocking(shared, move |w| {
        let _work = w.work().write();
        let hosts = w.hosts()?;
        // The check can record the write (ADR 0382 item 36).
        if let Some(links) = &links {
            links.check_upload(w, &hosts, FeedId(id), false)?;
        }
        let library = w.library()?;
        let result = manual_upload::check_upload(&mut w.collection, hosts, &library, &w.web, w.link_reader.0.as_ref(), FeedId(id), diff_id.as_deref()).map_err(upload_error)?;
        w.announcer.wake();
        Ok(Json(json!({ "rows": result.rows, "matched": result.matched, "count": result.count, "written": result.written,
            "feed": w.collection.feed(FeedId(id))? })))
    }).await
}

/// Check one pasted file address (ADR 0293 items 16 to 18).
pub(crate) async fn check_manual_upload_address(
    State(shared): State<Shared>,
    Path((id, row_id)): Path<(i64, i64)>,
    Json(body): Json<ManualAddressRequest>,
) -> ApiResult {
    blocking(shared, move |w| {
        let hosts = w.hosts()?;
        let library = w.library()?;
        let result = manual_upload::paste(
            &w.collection,
            &hosts,
            &library,
            &w.web,
            FeedId(id),
            row_id,
            &body.address,
        )
        .map_err(upload_error)?;
        Ok(Json(
            json!({ "status": result.status, "diff_id": result.diff_id }),
        ))
    })
    .await
}

/// **Use It Anyway** for one row with different bytes (ADR 0293 item 17).
pub(crate) async fn accept_manual_upload_file(
    State(shared): State<Shared>,
    Path((id, row_id)): Path<(i64, i64)>,
) -> ApiResult {
    blocking(shared, move |w| {
        let hosts = w.hosts()?;
        let library = w.library()?;
        let result =
            manual_upload::accept(&w.collection, &hosts, &library, &w.web, FeedId(id), row_id)
                .map_err(upload_error)?;
        Ok(Json(
            json!({ "status": result.status, "diff_id": result.diff_id }),
        ))
    })
    .await
}

/// Verify the pasted feed address and record the write (ADR 0293 items 19
/// to 22, 26 and 27).
pub(crate) async fn write_manual_upload_feed(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<ManualFeedAddressRequest>,
) -> ApiResult {
    record_manual_upload(shared, FeedId(id), body, false).await
}

/// Verify the pasted feed address, then record the write. Each of the two
/// routes asks Music Index about a first address (ADR 0368 item 18).
async fn record_manual_upload(
    shared: Shared,
    id: FeedId,
    body: ManualFeedAddressRequest,
    new_address: bool,
) -> ApiResult {
    let links = read_upload_links(shared.clone(), id, false).await?;
    let address = body.address.clone();
    let index = blocking(shared.clone(), move |w| {
        Ok(
            manual_upload::uses_first_pasted_address(&w.collection, &w.hosts()?, id, &address)
                .map_err(upload_error)?
                .then(|| w.index.clone()),
        )
    })
    .await?;
    let index_at_address = if let Some(index) = index {
        let address = body.address.clone();
        blocking_unlocked(move || Ok(index_at_url(&address, index.feeds_by_url(&address).ok())))
            .await?
    } else {
        pipeline::IndexAtAddress::NotAsked
    };
    blocking(shared, move |w| {
        // The write counts as work until it ends (ADR 0124 item 17).
        let _work = w.work().write();
        let hosts = w.hosts()?;
        if let Some(links) = &links {
            links.check_upload(w, &hosts, id, false)?;
        }
        manual_upload::confirm_first_pasted_guid(
            &w.collection,
            &hosts,
            id,
            &body.address,
            &index_at_address,
            body.confirm_guid_change.as_deref(),
        )
        .map_err(upload_error)?;
        let library = w.library()?;
        let write = if new_address {
            manual_upload::use_new_address
        } else {
            manual_upload::write_feed
        };
        write(
            &mut w.collection,
            hosts,
            &library,
            &w.web,
            w.link_reader.0.as_ref(),
            id,
            &body.address,
            &body.diff_id,
        )
        .map_err(upload_error)?;
        w.announcer.wake();
        let feed = to_json(w.collection.feed(id)?)?;
        let mut answer = json!({ "written": true, "address": body.address, "feed": feed.0 });
        if index_at_address == pipeline::IndexAtAddress::Unread {
            answer["index_unread"] = json!(true);
        }
        Ok(Json(answer))
    })
    .await
}

/// Verify the pasted new feed address and record its move (ADR 0293 items 28 and 29).
pub(crate) async fn use_new_manual_upload_address(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<ManualFeedAddressRequest>,
) -> ApiResult {
    record_manual_upload(shared, FeedId(id), body, true).await
}

pub(crate) async fn keep_known_guid(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        pipeline::keep_known_guid(&mut w.collection, FeedId(id))?;
        draft_json(w, FeedId(id), language)
    })
    .await
}

async fn read_host_address_pointer(
    shared: Shared,
    id: FeedId,
    check: studio_core::address::RemotePointerCheck,
    web: web::Web,
) -> Result<Option<Value>, ApiError> {
    let (check, pointer) = blocking_unlocked(move || {
        let pointer = check.read(&web);
        Ok((check, pointer))
    })
    .await?;
    blocking(shared, move |w| {
        Ok(check.record(&w.collection, id, pointer)?.map(|movement| {
            json!({
                "from_url": movement.from_url, "url": movement.url, "pointer": movement.pointer,
            })
        }))
    })
    .await
}

pub(crate) async fn check_host_address_pointer(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    let id = FeedId(id);
    let unavailable = || {
        ApiError::new(
            StatusCode::CONFLICT,
            "pointer_check_unavailable",
            "Studio cannot check this address move.",
        )
    };
    let (check, web) = blocking(shared.clone(), move |w| {
        let check = studio_core::address::RemotePointerCheck::for_feed(&w.collection, id)?
            .ok_or_else(unavailable)?;
        Ok((check, w.web.clone()))
    })
    .await?;
    read_host_address_pointer(shared, id, check, web)
        .await?
        .map(Json)
        .ok_or_else(unavailable)
}

/// Write the draft with the ID of the diff that the user approved. The
/// write also does each host operation of the release (ADR 0007,
/// ADR 0036 items 14 and 15).
///
/// This route needs the library. It gives 409 `no_library` when Studio has
/// no library folder yet. An event in `signed_events` that is not a
/// Nostr event gives 422 `invalid_event`.
#[expect(
    clippy::too_many_lines,
    reason = "the write also records the folder upload for its check"
)]
pub(crate) async fn write_feed(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<Write>,
) -> ApiResult {
    let id = FeedId(id);
    let (request, work) = blocking(shared.clone(), move |w| {
        if w.collection.feed(id)?.connector_id.is_none()
            && w.collection.draft_feed_move(id)?.is_none()
        {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "read_only",
                "Choose a file host for this feed first.",
            ));
        }
        Ok((
            LinkRequest::new(w, &w.hosts()?, id, true)?,
            w.work().write(),
        ))
    })
    .await?;
    let review_links = blocking_unlocked(move || Ok(request.read())).await?;
    let (mut answer, return_read, pointer_check) = blocking(shared.clone(), move |w| {
        // The write counts as work until it ends (ADR 0124 item 17).
        let _work = work;
        let signed = body
            .signed_events
            .iter()
            .map(|event| {
                pipeline::signed_event_from_json(&event.to_string()).map_err(|reason| {
                    ApiError::new(
                        StatusCode::UNPROCESSABLE_ENTITY,
                        "invalid_event",
                        format!("a signed event is not a Nostr event: {reason}"),
                    )
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let approved = pipeline::DiffId::new(body.diff_id);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        crate::temporary::check_write_target(w, id)?;
        let row = w.collection.feed(id)?;
        let can_write_feed =
            row.connector_id.is_some() || w.collection.draft_feed_move(id)?.is_some();
        if can_write_feed && let Some(reason) = feed_page_refusal(w, id)? {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                reason,
                match reason {
                    "no_artist_page" => "This release has no artist page.",
                    "no_publisher_page" => "This feed has no artist, label or publisher page.",
                    _ => unreachable!("page refusal codes come from PageRefusal"),
                },
            ));
        }
        let plan_time = pipeline::plan_time_for_write(&w.collection, id, &approved, now)?;
        let hosts = w.hosts_with(Signing {
            plan_time,
            signed: signed.clone(),
        })?;
        if review_links.first_address != first_write_address(w, &hosts, id)? {
            return Err(stale_links());
        }
        let library = w.library()?;
        // The write deletes the draft. Keep the feed that the write puts
        // on the host, for the remote file records.
        let written = pipeline::draft_model(&w.collection, id).ok();
        // A return replaces the pointer file of this feed at the new place
        // (ADR 0128 item 7). Read it before the write, which removes the
        // draft move (ADR 0190 item 6).
        let is_return = match w.collection.draft_feed_move(id)? {
            Some(draft_move) => {
                w.collection
                    .is_pointer_of_feed(draft_move.connector_id, &draft_move.path, id)?
            }
            None => false,
        };
        let guid = written
            .as_ref()
            .and_then(|(feed, _)| feed.podcast_guid.clone());
        let addresses: &dyn pipeline::AddressCheck = match &w.address_check {
            Some(check) => check.0.as_ref(),
            None => &w.web,
        };
        // A feed with no connector writes through its draft feed move. The
        // write reads the public address through `w.web`, so that the
        // network policy applies (ADR 0057, ADR 0067 item 7).
        let public = w.collection.feed(id)?.connector_id.is_none();
        let deleting = w.collection.has_draft_feed_delete(id)?;
        let folder_upload = manual_upload::folder_package(&w.collection, &hosts, &library, id)?;
        let streams = w.stream_checker();
        let before_address_move = studio_core::address::host_address_move(&w.collection, id)?
            .filter(|movement| !movement.completed)
            .map(|movement| {
                let unlinked: std::collections::HashSet<_> = w
                    .collection
                    .feeds()?
                    .into_iter()
                    .filter(|feed| feed.connector_id.is_none())
                    .map(|feed| feed.id)
                    .collect();
                Ok::<_, ApiError>((ConnectorId(movement.connector_id), unlinked))
            })
            .transpose()?;
        pipeline::write_draft_signed_checked_confirmed_at(
            &mut w.collection,
            &hosts,
            &library,
            addresses,
            pipeline::LinkCheck::Checked(w.link_reader.0.as_ref(), &review_links.checked),
            streams.as_ref(),
            id,
            &approved,
            &signed,
            now,
            public.then_some(&w.web),
            body.confirm_guid_change.as_deref(),
            &review_links.index_at_address,
        )?;
        if !deleting
            && let Some(host) = w.collection.feed(id)?.connector_id
            && w.collection.connector(host)?.kind == LocalFolder::KIND
        {
            manual_upload::record_folder_package(&w.collection, &hosts, id, folder_upload)?;
        }
        if let Some((feed, _)) = written {
            w.record_remote_files(id, &feed);
        }
        // The write can record a grant, change the secret of the host or move
        // the feed XML. The grant vaults of the feed are made again (ADR 0058
        // items 6 and 7).
        w.sync_grant_vaults();
        let Json(mut answer) = to_json(w.collection.feed(id)?)?;
        let pointer_check = if before_address_move.is_some() {
            studio_core::address::RemotePointerCheck::for_feed(&w.collection, id)
                .ok()
                .flatten()
                .map(|check| (check, w.web.clone()))
        } else {
            None
        };
        if let Some((host, unlinked)) = before_address_move {
            let linked: Vec<_> = w
                .collection
                .feeds()?
                .into_iter()
                .filter(|feed| feed.connector_id == Some(host) && unlinked.contains(&feed.id))
                .collect();
            put_linked_feeds(&mut answer, &linked);
        }
        let return_read = if is_return {
            let row = w.collection.feed(id)?;
            let address = outside::last_written_move(&w.collection, &row)?
                .and_then(|movement| movement.from_url);
            Some((guid, address, w.index.clone()))
        } else {
            None
        };
        Ok((Json(answer), return_read, pointer_check))
    })
    .await?;
    // The write is done. A failure of this step keeps the usual send time.
    let moved = move_return_send_time(&shared, id.0, return_read).await;
    if let Some((check, web)) = pointer_check
        && let Ok(Some(movement)) = read_host_address_pointer(shared.clone(), id, check, web).await
    {
        answer.0["host_address_move"] = movement;
    }
    // The write put its announcements into the queue (ADR 0303).
    blocking(shared, move |w| {
        w.announcer.wake();
        Ok(())
    })
    .await?;
    moved?;
    Ok(answer)
}

/// After a return, move the podping to 30 seconds after the return wait of
/// Music Index (ADR 0190 item 6). Music Index is read outside the workspace
/// lock. A failed read keeps the usual send time.
async fn move_return_send_time(
    shared: &Shared,
    id: i64,
    return_read: Option<(Option<String>, Option<String>, MusicIndex)>,
) -> Result<(), ApiError> {
    let Some((Some(guid), Some(address), index)) = return_read else {
        return Ok(());
    };
    let wait = blocking_unlocked(move || Ok(index.return_wait(&guid))).await?;
    let ReturnWait::Until(until) = wait else {
        return Ok(());
    };
    let now = crate::announcer::now();
    if until <= now {
        return Ok(());
    }
    let send_at = until.saturating_add(30);
    blocking(shared.clone(), move |w| {
        announce::move_waiting_send_time(&w.collection, FeedId(id), &address, send_at, now)?;
        Ok(())
    })
    .await
}

/// Give the return warning state from Music Index (ADR 0190 items 1 to 4).
pub(crate) async fn return_wait_state(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    let facts = blocking(shared, move |w| {
        let guid = pipeline::draft_model(&w.collection, FeedId(id))
            .ok()
            .and_then(|(feed, _)| feed.podcast_guid)
            .or(w.collection.feed(FeedId(id))?.podcast_guid);
        Ok((guid, w.index.clone()))
    })
    .await?;
    let (guid, index) = facts;
    let wait = if let Some(guid) = guid {
        blocking_unlocked(move || Ok(index.return_wait(&guid))).await?
    } else {
        ReturnWait::Unknown
    };
    let now = crate::announcer::now();
    to_json(return_warning(wait, now))
}

/// The snapshots of a feed, the newest first.
pub(crate) async fn list_snapshots(State(shared): State<Shared>, Path(id): Path<i64>) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        writer(w, id)?;
        to_json(w.collection.snapshots(id)?)
    })
    .await
}

/// Make a draft from a snapshot, to roll the feed back. The rows and the
/// copies of the pending files of the old draft go out first (ADR 0032
/// item 12). The user then approves the diff of the new draft.
pub(crate) async fn draft_from_snapshot(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path((id, snapshot)): Path<(i64, i64)>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        let made = writer(w, id)?;
        w.collection.snapshot_xml(id, SnapshotId(snapshot))?;
        w.collection
            .catalog_transaction(|| -> Result<(), ApiError> {
                pipeline::discard_draft(&w.collection, id)?;
                pipeline::draft_from_snapshot(
                    &w.collection,
                    made.as_ref(),
                    id,
                    SnapshotId(snapshot),
                )?;
                Ok(())
            })?;
        draft_json(w, id, language)
    })
    .await
}

// ---- The library, the host inventory and host operations (ADR 0036) ----

/// The default of each download limit setting, 2 GiB (ADR 0036 item 17).
/// Milestone 7b uses the limits.
const DEFAULT_DOWNLOAD_LIMIT_BYTES: u64 = download::DEFAULT_LIMIT_BYTES;

/// The time before the vault locks, and the times of this shell (ADR 0142).
pub(crate) async fn get_lock_settings(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        Ok(Json(
            json!({ "minutes": w.lock_minutes(), "choices": w.lock_choices(), "start": w.start_mode(), "start_choices": w.start_choices(), "has_passphrase": w.vault_methods()?.contains(&studio_core::vault::VaultMethod::Passphrase), "has_recovery_key": w.vault_methods()?.contains(&studio_core::vault::VaultMethod::Recovery) }),
        ))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct LockSettingsBody {
    minutes: u64,
    start: Option<String>,
}

/// Keep the time before the vault locks (ADR 0142).
pub(crate) async fn put_lock_settings(
    State(shared): State<Shared>,
    Json(body): Json<LockSettingsBody>,
) -> ApiResult {
    blocking(shared, move |w| {
        if !w.lock_choices().contains(&body.minutes) {
            return Err(invalid_config(text::message("error-lock-time", &[])));
        }
        let warning = if let Some(start) = body.start.as_deref() {
            w.set_start_mode(start)?
        } else {
            None
        };
        w.set_lock_minutes(body.minutes)?;
        Ok(Json(
            json!({ "minutes": w.lock_minutes(), "choices": w.lock_choices(), "start": w.start_mode(), "start_choices": w.start_choices(), "warning": warning }),
        ))
    })
    .await
}

/// The last choice for the announcement of a write (ADR 0136).
pub(crate) async fn get_announce_settings(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        to_json(announce::AnnounceSettings::load(&w.collection)?)
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct AnnounceSettingsBody {
    enabled: bool,
}

/// Keep the choice for the announcement of a write (ADR 0136).
pub(crate) async fn put_announce_settings(
    State(shared): State<Shared>,
    Json(body): Json<AnnounceSettingsBody>,
) -> ApiResult {
    blocking(shared, move |w| {
        let settings = announce::AnnounceSettings {
            enabled: body.enabled,
        };
        settings.save(&w.collection)?;
        to_json(settings)
    })
    .await
}

/// The recent announcements of a feed, the newest first (ADR 0303 item 33).
pub(crate) async fn list_announcements(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        w.collection.feed(id)?;
        to_json(announce::recent(&w.collection, id)?)
    })
    .await
}

/// `POST /feeds/{id}/announcements`: queue a podping without a write
/// (ADR 0184 item 10).
pub(crate) async fn send_announcement(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        let row = w.collection.feed(id)?;
        let last_move = outside::last_written_move(&w.collection, &row)?;
        let url = last_move
            .as_ref()
            .and_then(|movement| movement.announcements.first())
            .map(|announcement| announcement.url.clone())
            .or_else(|| outside::address_of(&row));
        let Some(url) = url else {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "no_public_address",
                "This feed has no public address to announce.",
            ));
        };
        if manual_upload::temporary_upload_pending(&w.collection, &row)? {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "files_not_checked",
                text::message("error-check-feed-file", &[]),
            ));
        }
        let now = crate::announcer::now();
        announce::queue(
            &w.collection,
            id,
            &[announce::PlannedAnnouncement {
                url: url.clone(),
                podping: true,
            }],
            &w.announce_timing,
            now,
        )?;
        w.announcer.wake();
        Ok(Json(json!({ "url": url, "queued": true })))
    })
    .await
}

/// The library setting and the download limits (ADR 0036 items 1 and 17).
pub(crate) async fn get_library(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        let root = w
            .collection
            .library_root()?
            .map_or(Value::Null, |p| json!(p.to_string_lossy()));
        let default_root = library::default_root().and_then(|p| p.to_str().map(str::to_owned));
        // The default folder of the pages on a file host is on the desktop
        // only (ADR 0122 item 2). A server has no folder of the user.
        let default_host_root = if w.rules.is_none() {
            library::default_host_root().and_then(|p| p.to_str().map(str::to_owned))
        } else {
            None
        };
        let max = download_limit(&w.collection, "download_max_file_bytes")?;
        let min = download_limit(&w.collection, "download_min_free_bytes")?;
        Ok(Json(json!({
            "root": root,
            "default_root": default_root,
            "default_host_root": default_host_root,
            "download_max_file_bytes": max,
            "download_min_free_bytes": min,
        })))
    })
    .await
}

/// One download limit setting, or the default when the user has not set
/// it yet (ADR 0036 item 17).
fn download_limit(collection: &Collection, key: &str) -> Result<u64, ApiError> {
    match collection.setting(key)? {
        Some(value) => value
            .as_u64()
            .ok_or_else(|| ApiError::internal(format!("the {key} setting is not a number"))),
        None => Ok(DEFAULT_DOWNLOAD_LIMIT_BYTES),
    }
}

#[derive(Deserialize)]
pub(crate) struct SetLibrary {
    root: String,
}

/// A report of a move into the library, as JSON. [`migrate::MoveReport`]
/// has no `Serialize`, because the core gives no JSON (ADR 0002).
fn move_report_json(report: &migrate::MoveReport, language: Language) -> Value {
    let errors: Vec<Value> = report
        .errors
        .iter()
        .map(|error| {
            json!({
                "feed_id": error.feed_id.0,
                "title": if error.title.is_empty() {
                    text::text(language, "untitled-feed", &[])
                } else {
                    error.title.clone()
                },
                "message": error.message,
            })
        })
        .collect();
    json!({
        "release_folders": report.release_folders,
        "feed_files": report.feed_files,
        "moved_files": report.moved_files,
        "errors": errors,
    })
}

/// Give Studio its library folder (ADR 0036 item 1). At the first call,
/// Studio also moves the current collection into it (ADR 0035 item 22,
/// ADR 0036 items 1 to 6).
///
/// A later call with a different path gives 409 `library_set`: a move of
/// the library is not in milestone 7a. A later call with the same path
/// repeats the setting, with no second move.
pub(crate) async fn put_library(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Json(body): Json<SetLibrary>,
) -> ApiResult {
    blocking(shared, move |w| {
        let existing_root = w
            .collection
            .library_root()?
            .map(|p| p.to_string_lossy().into_owned());
        // The server has one library folder for each user (ADR 0204 item 47).
        if let Some(rules) = &w.rules
            && rules.library_root.to_str() != Some(body.root.trim())
        {
            return Err(not_on_server(text::message(
                "error-server-one-library",
                &[],
            )));
        }
        let root = expand_home(body.root.trim());
        if let Some(existing_root) = &existing_root
            && existing_root != &root
        {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "library_set",
                text::message("error-library-set", &[]),
            ));
        }
        let library = Library::open(&root).map_err(|error| {
            ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "library_not_writable",
                error.to_string(),
            )
        })?;
        let report = if existing_root.is_none() {
            let hosts = w.hosts()?;
            migrate::into_library(&w.collection, &hosts, &library, &w.imports_dir, &w.web)?
        } else {
            migrate::MoveReport::default()
        };
        let stored = w
            .collection
            .library_root_setting(std::path::Path::new(&root));
        w.collection.set_setting("library_root", &json!(stored))?;
        // Each feed with a release folder now gets its remote file records
        // (ADR 0204 item 3).
        w.record_all_remote_files();
        Ok(Json(move_report_json(&report, language)))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct LibraryLimits {
    download_max_file_bytes: u64,
    download_min_free_bytes: u64,
}

/// Give Studio its download limits, in bytes (ADR 0036 item 17).
pub(crate) async fn put_library_limits(
    State(shared): State<Shared>,
    Json(body): Json<LibraryLimits>,
) -> ApiResult {
    blocking(shared, move |w| {
        if body.download_max_file_bytes == 0 || body.download_min_free_bytes == 0 {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_limit",
                text::message("error-download-limit", &[]),
            ));
        }
        w.collection.set_setting(
            "download_max_file_bytes",
            &json!(body.download_max_file_bytes),
        )?;
        w.collection.set_setting(
            "download_min_free_bytes",
            &json!(body.download_min_free_bytes),
        )?;
        Ok(Json(json!({
            "download_max_file_bytes": body.download_max_file_bytes,
            "download_min_free_bytes": body.download_min_free_bytes,
        })))
    })
    .await
}

/// The library file of a feed, checked to belong to it.
fn feed_library_file(
    collection: &Collection,
    id: FeedId,
    file_id: i64,
) -> Result<LibraryFile, ApiError> {
    let file = collection.library_file(LibraryFileId(file_id))?;
    if file.feed_id != id {
        return Err(ApiError::new(
            StatusCode::NOT_FOUND,
            "not_found",
            format!("library file {file_id} is not a file of feed {}", id.0),
        ));
    }
    Ok(file)
}

/// The current feed of a row: the draft, or the written copy when the feed
/// has no draft (ADR 0036 item 11, ADR 0204 item 5). The written copy is the
/// hosted feed in the release folder, or else the bytes of the last write
/// (ADR 0234 item 7). The Catalog, the Files page and the page-change sheet
/// thus read the same feed, also for a feed made in Studio, which has no
/// release folder (UI finding 110). Gives `None` when the feed has neither.
pub(crate) fn files_feed(
    w: &Workspace,
    id: FeedId,
) -> Result<Option<Feed>, pipeline::PipelineError> {
    match pipeline::draft_model(&w.collection, id) {
        Ok((feed, _)) => Ok(Some(feed)),
        Err(error) if error.kind() == pipeline::PipelineErrorKind::NoDraft => {
            let row = w.collection.feed(id)?;
            let library = w.library().ok();
            Ok(crate::workspace::library_feed_or_written(
                &w.collection,
                library.as_ref(),
                &row,
            ))
        }
        Err(error) => Err(error),
    }
}

/// The addresses that `feed` gives (ADR 0036 items 10 and 12).
fn feed_address_list(feed: Option<&Feed>) -> Vec<String> {
    feed.map(|feed| {
        pipeline::feed_addresses(feed)
            .into_iter()
            .map(std::borrow::Cow::into_owned)
            .collect()
    })
    .unwrap_or_default()
}

/// The length that `feed` gives for each address of an enclosure or of an
/// alternative source (ADR 0204 item 11).
fn feed_lengths(feed: Option<&Feed>) -> std::collections::HashMap<String, u64> {
    let mut lengths = std::collections::HashMap::new();
    let Some(feed) = feed else {
        return lengths;
    };
    for item in &feed.items {
        if let Some(enclosure) = &item.value.enclosure
            && let (Some(url), Some(length)) = (&enclosure.url, &enclosure.length)
            && let Ok(length) = length.trim().parse::<u64>()
        {
            lengths
                .entry(media::plain_address(url).into_owned())
                .or_insert(length);
        }
        // An alternative source has the length of its alternative
        // enclosure, as the remote records do (ADR 0204 item 2).
        for alternate in &item.value.alternate_enclosures {
            let Some(length) = alternate
                .value
                .length
                .as_deref()
                .and_then(|length| length.trim().parse::<u64>().ok())
            else {
                continue;
            };
            for source in &alternate.value.sources {
                if let Some(uri) = &source.value.uri {
                    lengths
                        .entry(media::plain_address(uri).into_owned())
                        .or_insert(length);
                }
            }
        }
    }
    lengths
}

/// True when the draft names a new feed address that the hosted file lacks.
fn new_feed_address_is_new(draft: Option<&Feed>, hosted: Option<&Feed>) -> bool {
    let Some(url) = draft.and_then(|feed| feed.new_feed_url.as_deref()) else {
        return false;
    };
    hosted.and_then(|feed| feed.new_feed_url.as_deref()) != Some(url)
}

/// True when `url` is one of the addresses that the draft gives (ADR 0036
/// items 10 and 12).
fn is_in_use(url: Option<&str>, addresses: &[String]) -> bool {
    url.is_some_and(|url| addresses.iter().any(|address| address == url))
}

/// The draft operation that waits for the write of `path` on
/// `connector_id`, as `null` when the draft has none (ADR 0036 items 4,
/// 12 and 14).
fn pending_operation(
    operations: &[DraftOperation],
    connector_id: ConnectorId,
    path: &str,
) -> Value {
    operations
        .iter()
        .find(|op| op.connector_id == connector_id && op.path == path)
        .map_or(
            Value::Null,
            |op| json!({ "kind": op.kind.as_str(), "operation_id": op.id.0 }),
        )
}

/// Each host file of a release folder that is not a copy of one of its
/// library files (ADR 0036 item 11). Studio reads the SHA-256 of a host
/// file only when its size agrees with a library file already (ADR 0036
/// item 6).
fn extra_folder_files(
    collection: &Collection,
    hosts: &Hosts,
    folder: &str,
    library_files: &[LibraryFile],
    operations: &[DraftOperation],
    addresses: &[String],
) -> Result<Vec<Value>, ApiError> {
    let prefix = format!("{folder}/");
    // The feed XML of each feed of the library. Studio does not offer to
    // delete it (ADR 0035 item 17).
    let feed_files: Vec<(ConnectorId, String)> = collection
        .feeds()?
        .into_iter()
        .filter_map(|feed| Some((feed.connector_id?, feed.path?)))
        .collect();
    let mut extra = Vec::new();
    for connector_id in hosts.ids() {
        for host_file in collection.host_files(connector_id)? {
            if !host_file.path.starts_with(&prefix) {
                continue;
            }
            let candidates: Vec<&LibraryFile> = library_files
                .iter()
                .filter(|file| file.size == host_file.size)
                .collect();
            let is_copy = if candidates.is_empty() {
                false
            } else {
                let sha256 = match &host_file.sha256 {
                    Some(sha256) => Some(sha256.clone()),
                    None => inventory::host_sha(collection, hosts, connector_id, &host_file.path)?,
                };
                sha256.is_some_and(|sha256| {
                    candidates
                        .iter()
                        .any(|file| file.sha256.as_deref() == Some(sha256.as_str()))
                })
            };
            if !is_copy {
                let connector = hosts.get(connector_id)?;
                let url = connector.public_url(&host_file.path);
                let in_use = is_in_use(url.as_deref(), addresses);
                let pending = pending_operation(operations, connector_id, &host_file.path);
                extra.push(json!({
                    "connector_id": connector_id.0,
                    "path": host_file.path,
                    "size": host_file.size,
                    "url": url,
                    "in_use": in_use,
                    "pending": pending,
                    "pointer": collection.is_feed_pointer(connector_id, &host_file.path)?,
                    "feed_xml": feed_files
                        .iter()
                        .any(|(id, path)| *id == connector_id && *path == host_file.path),
                }));
            }
        }
    }
    Ok(extra)
}

/// The planned path of a library file, or `None` when its feed and the
/// file give no connected host (ADR 0036 item 9, ADR 0204 item 1).
fn planned_or_none(
    placement: &mut inventory::ReleasePlanner<'_>,
    file: &LibraryFile,
) -> Result<Option<inventory::PlannedPath>, ApiError> {
    optional_plan(placement.plan(file))
}

fn optional_plan(
    result: Result<inventory::PlannedPath, inventory::InventoryError>,
) -> Result<Option<inventory::PlannedPath>, ApiError> {
    match result {
        Ok(planned) => Ok(Some(planned)),
        Err(error)
            if matches!(
                error.kind(),
                inventory::InventoryErrorKind::NoHost | inventory::InventoryErrorKind::UnknownHost
            ) =>
        {
            Ok(None)
        }
        Err(error) => Err(error.into()),
    }
}

/// True when the draft uses the address of a remote file, or the address
/// of a copy of it (ADR 0204 item 5).
fn remote_file_in_use(
    collection: &Collection,
    hosts: &Hosts,
    file: &LibraryFile,
    addresses: &[String],
) -> Result<bool, ApiError> {
    let by_copy = inventory::copies(collection, hosts, file)?
        .iter()
        .any(|copy| is_in_use(copy.url.as_deref(), addresses));
    Ok(is_in_use(file.source_url.as_deref(), addresses) || by_copy)
}

/// True when the draft uses a library file: its source address, an
/// address of a copy, or its planned address when it is in the library
/// (ADR 0036 items 10 and 12, ADR 0204 item 5).
fn file_in_use(
    collection: &Collection,
    hosts: &Hosts,
    file: &LibraryFile,
    planned: Option<&inventory::PlannedPath>,
    addresses: &[String],
) -> Result<bool, ApiError> {
    Ok(remote_file_in_use(collection, hosts, file, addresses)?
        // A removed pending file has no local bytes, and the draft can still use
        // its address (ADR 0105 item 10).
        || ((file.local || file.removed_at.is_some())
            && planned.is_some_and(|plan| is_in_use(plan.url.as_deref(), addresses))))
}

/// The query of the picker routes: `kind` is `image` or `audio`.
#[derive(Deserialize)]
pub(crate) struct PickerQuery {
    kind: String,
}

impl PickerQuery {
    fn kind(&self) -> Result<media::FileKind, ApiError> {
        media::FileKind::parse(&self.kind).ok_or_else(|| {
            ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_kind",
                "the kind of a file is image, audio or lyrics",
            )
        })
    }
}

/// The files of this release for one kind of file field (ADR 0062 items
/// 3 and 6). The list holds the library files of this feed only. It reads
/// no host. A file with no public address has `address` `null`. The
/// library records no duration, so `duration` is `null`.
pub(crate) async fn picker_release(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Query(query): Query<PickerQuery>,
) -> ApiResult {
    let kind = query.kind()?;
    blocking(shared, move |w| {
        let id = FeedId(id);
        let feed_row = w.collection.feed(id)?;
        let hosts = w.hosts()?;
        let compared = files_feed(w, id)?;
        let addresses = feed_address_list(compared.as_ref());
        let mut files = Vec::new();
        let mut placement = inventory::ReleasePlanner::new(&w.collection, &hosts, &feed_row)?;
        for file in w.collection.library_files(id)? {
            if media::kind_of_path(&file.path) != Some(kind) {
                continue;
            }
            let planned = planned_or_none(&mut placement, &file)?;
            let planned_url = planned.as_ref().and_then(|p| p.url.clone());
            // The write puts only a file with bytes in the library at its
            // planned address. A remote file stays at its source address
            // (ADR 0062 item 7).
            let address = if file.local {
                planned_url.or_else(|| file.source_url.clone())
            } else {
                file.source_url.clone().or(planned_url)
            };
            let in_use = file_in_use(&w.collection, &hosts, &file, planned.as_ref(), &addresses)?;
            files.push(json!({
                "name": file.path,
                "address": address,
                "local": file.local,
                "size": file.size,
                "media_type": remote::media_type_of_name(&file.path)
                    .unwrap_or_else(|| file.media_type.clone()),
                "duration": Value::Null,
                "in_use": in_use,
            }));
        }
        Ok(Json(json!({ "files": files })))
    })
    .await
}

/// The files of one kind on the host of a connector (ADR 0062 items 3, 8
/// and 9). The route lists the host one time and changes nothing on it
/// (ADR 0019 item 7). A file with no public address has `address` `null`
/// and the reason `no_public_address`.
pub(crate) async fn connector_picker(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Query(query): Query<PickerQuery>,
) -> ApiResult {
    let kind = query.kind()?;
    blocking(shared, move |w| {
        let row = w.collection.connector(ConnectorId(id))?;
        if row.secret_ref.is_some() && w.vault.is_none() {
            w.require_open_vault()?;
        }
        let made = w.connector_of(&row)?;
        let listed = made
            .list()
            .map_err(|e| ApiError::new(StatusCode::BAD_GATEWAY, "host_failed", e.to_string()))?;
        let files: Vec<Value> = listed
            .files
            .iter()
            .filter(|file| media::kind_of_path(&file.path) == Some(kind))
            .map(|file| {
                let address = made.public_url(&file.path);
                let mut value = json!({
                    "path": file.path,
                    "size": file.size,
                    "media_type": remote::media_type_of_name(&file.path),
                    "address": address,
                });
                if address.is_none() {
                    value["reason"] = json!("no_public_address");
                }
                value
            })
            .collect();
        Ok(Json(
            json!({ "files": files, "truncated": listed.truncated }),
        ))
    })
    .await
}

/// The files of a release (ADR 0036 items 4, 7, 9, 10, 11 and 12).
///
/// The result gives the folder, the default host, and each library
/// file with its planned address and its copies. Each copy marks
/// `in_use` true when the draft uses it, and `pending` with the draft
/// operation of its host and path. Each library file lists its pending
/// copy operations. The result also gives each host file of the folder
/// that is not a copy of a library file, with the same two marks.
/// The time that a pending file expires, or `None` for each other file
/// (ADR 0105 item 8). A pending file is a local asset that came in after the
/// mode `off` began and that no host has. It expires 7 days after its
/// import. This is a display value of the row.
fn pending_expiry(
    w: &Workspace,
    file: &LibraryFile,
    off_since: Option<i64>,
    no_copy: bool,
) -> Option<i64> {
    (w.collection.asset_rules().is_some()
        && file.local
        && studio_core::assets::is_asset(&file.media_type)
        && no_copy
        && off_since.is_some_and(|since| file.imported_at >= since))
    .then(|| file.imported_at + studio_core::assets::PENDING_SECONDS)
}

#[expect(
    clippy::too_many_lines,
    reason = "the Files response assembles its inventory in one workspace read"
)]
pub(crate) async fn list_release_files(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        let feed_row = w.collection.feed(id)?;
        let hosts = w.hosts()?;
        let library_files = w.collection.library_files(id)?;
        let operations = w.collection.draft_operations(id)?;
        let compared = files_feed(w, id)?;
        let hosted = match w.collection.draft(id)? {
            Some(draft) => studio_core::xml::Document::parse_bytes(&draft.base_xml)
                .ok()
                .and_then(|document| Feed::read(&document).ok()),
            None => compared.clone(),
        };
        let new_feed_url = compared
            .as_ref()
            .and_then(|feed| feed.new_feed_url.as_deref());
        let new_feed_address_is_new = new_feed_address_is_new(compared.as_ref(), hosted.as_ref());
        let addresses = feed_address_list(compared.as_ref());
        let lengths = feed_lengths(compared.as_ref());

        let off_since = w.collection.assets_off_since()?;
        let mut files = Vec::new();
        let mut remote_count = 0_u64;
        let mut remote_bytes = 0_u64;
        let mut placement = inventory::ReleasePlanner::new(&w.collection, &hosts, &feed_row)?;
        for file in &library_files {
            // A file of a feed with no host, such as a read-only feed, has
            // no planned address. This is also true after its download
            // (ADR 0204 items 1 and 11).
            let planned = planned_or_none(&mut placement, file)?;
            // The draft can use the address that the file came from, also
            // after a download, or the address of a copy (ADR 0204 item 5).
            let in_use = file_in_use(&w.collection, &hosts, file, planned.as_ref(), &addresses)?;
            if !file.local {
                remote_count += 1;
                remote_bytes += file.size;
            }
            let copies: Vec<Value> = inventory::copies(&w.collection, &hosts, file)?
                .into_iter()
                .map(|copy| {
                    let copy_in_use = is_in_use(copy.url.as_deref(), &addresses);
                    let pending = pending_operation(&operations, copy.connector_id, &copy.path);
                    json!({
                        "connector_id": copy.connector_id.0,
                        "path": copy.path,
                        "url": copy.url,
                        "in_use": copy_in_use,
                        "pending": pending,
                    })
                })
                .collect();
            let pending_copies: Vec<Value> = operations
                .iter()
                .filter(|op| {
                    op.kind == DraftOperationKind::Copy && op.library_file_id == Some(file.id)
                })
                .map(|op| {
                    json!({
                        "connector_id": op.connector_id.0,
                        "path": op.path,
                        "operation_id": op.id.0,
                    })
                })
                .collect();
            // ADR 0105 item 8: a pending file is a local asset that came in
            // after the mode `off` began and that no host has. It expires 7
            // days after its import.
            let expires_at = pending_expiry(w, file, off_since, copies.is_empty());
            files.push(json!({
                "id": file.id.0,
                "path": file.path,
                "size": file.size,
                "media_type": file.media_type,
                "local": file.local,
                "imported_at": file.imported_at,
                "removed_at": file.removed_at,
                "expires_at": expires_at,
                "connector_id": planned.as_ref().map(|p| p.connector_id.0),
                "source_url": file.source_url,
                "length_in_feed": file
                    .source_url
                    .as_deref()
                    .and_then(|url| lengths.get(url)),
                "url": planned.as_ref().and_then(|p| p.url.clone()),
                "in_use": in_use,
                "copies": copies,
                "pending_copies": pending_copies,
            }));
        }

        let other = match feed_row.folder.as_deref() {
            Some(folder) => extra_folder_files(
                &w.collection,
                &hosts,
                folder,
                &library_files,
                &operations,
                &addresses,
            )?,
            None => Vec::new(),
        };

        let no_server_assets = w.collection.asset_rules().is_some() && !w.holds_assets();
        let library_paths = if no_server_assets {
            (None, None, None, None)
        } else if let Some(root) = w.collection.library_root()? {
            let default = release_default_folder(w, id)?;
            (
                feed_row
                    .folder
                    .as_deref()
                    .map(|folder| root.join(folder).to_string_lossy().into_owned()),
                Some(root.join(&default).to_string_lossy().into_owned()),
                feed_row.folder.as_deref().map(|folder| folder == default),
                feed_row.folder.clone(),
            )
        } else {
            (None, None, None, None)
        };

        Ok(Json(json!({
            "new_feed_url": new_feed_url,
            "new_feed_address_is_new": new_feed_address_is_new,
            "folder": feed_row.folder,
            "library_folder": library_paths.0,
            "default_library_folder": library_paths.1,
            "library_folder_is_default": library_paths.2,
            "library_folder_path": library_paths.3,
            "default_library_folder_path": if library_paths.0.is_some() {
                Some(release_default_folder(w, id)?)
            } else {
                None
            },
            "files_connector_id": feed_row.files_connector_id.map(|c| c.0),
            "files": files,
            "remote_count": remote_count,
            "remote_bytes": remote_bytes,
            "other_host_files": other,
            "files_stay": files_that_stay(w, &hosts, &feed_row)?,
            "feed_move": w.collection.draft_feed_move(id)?.map(|m| json!({
                "connector_id": m.connector_id.0,
                "path": m.path,
            })),
        })))
    })
    .await
}

const UNUSED_FOLDERS_DISMISSED: &str = "unused_library_folders_dismissed";

/// The refusal of a library folder. The cause goes into the details.
fn invalid_library_folder(cause: &dyn std::fmt::Display) -> ApiError {
    ApiError::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "invalid_library_folder",
        text::message("error-library-folder", &[]),
    )
    .with_details(json!({ "detail": cause.to_string() }))
}

fn unused_folder_error(error: library::FolderError) -> ApiError {
    match error {
        library::FolderError::Collection(error) => error.into(),
        library::FolderError::Io(error) if error.kind() == std::io::ErrorKind::InvalidInput => {
            invalid_library_folder(&error)
        }
        error => ApiError::internal(error.to_string()),
    }
}

pub(crate) async fn unused_library_folders(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        let dismissed = w.collection.setting(UNUSED_FOLDERS_DISMISSED)? == Some(json!(true));
        let folders = if dismissed || !w.holds_assets() || w.collection.library_root()?.is_none() {
            Vec::new()
        } else {
            library::unused_folders(&w.collection, &w.library()?).map_err(unused_folder_error)?
        };
        Ok(Json(json!({ "folders": folders, "dismissed": dismissed })))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct UnusedLibraryFolders {
    folders: Vec<String>,
}

pub(crate) async fn delete_unused_library_folders(
    State(shared): State<Shared>,
    Json(body): Json<UnusedLibraryFolders>,
) -> ApiResult {
    blocking(shared, move |w| {
        library::delete_unused_folders(&w.collection, &w.library()?, &body.folders)
            .map_err(unused_folder_error)?;
        Ok(Json(json!({ "deleted": body.folders })))
    })
    .await
}

pub(crate) async fn dismiss_unused_library_folders(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        w.collection
            .set_setting(UNUSED_FOLDERS_DISMISSED, &json!(true))?;
        Ok(Json(json!({ "dismissed": true })))
    })
    .await
}

/// List folders below the selected parent in the library-folder sheet (ADR 0180 item 9).
pub(crate) async fn library_folders(
    State(shared): State<Shared>,
    Query(query): Query<LibraryFoldersQuery>,
) -> ApiResult {
    blocking(shared, move |w| {
        if w.collection.asset_rules().is_some() && !w.holds_assets() {
            return Ok(Json(json!({ "folders": [] })));
        }
        let folders = w
            .library()?
            .folders_under(query.parent.as_deref().unwrap_or(""))
            .map_err(|error| ApiError::internal(error.to_string()))?;
        Ok(Json(json!({ "folders": folders })))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct LibraryFoldersQuery {
    parent: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct MakeLibraryFolder {
    parent: String,
    name: String,
}

/// Make one folder in the library (ADR 0180 items 9 and 10).
pub(crate) async fn make_library_folder(
    State(shared): State<Shared>,
    Json(body): Json<MakeLibraryFolder>,
) -> ApiResult {
    blocking(shared, move |w| {
        if w.collection.asset_rules().is_some() && !w.holds_assets() {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "assets_unavailable",
                "This server holds no library.",
            ));
        }
        let library = w.library()?;
        let path = library
            .create_folder(&body.parent, &body.name)
            .map_err(|error| invalid_library_folder(&error))?;
        Ok(Json(json!({ "parent": body.parent, "path": path })))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct ChooseFolder {
    /// The text of the folder field (ADR 0226 item 4).
    #[serde(default)]
    start: String,
}

/// The folder where the dialog starts (ADR 0226 items 1 to 3): the typed
/// folder, else its nearest parent folder that exists. A text that is empty
/// or not an absolute path, or a path with no existing folder, gives `None`.
fn typed_start_folder(text: &str) -> Option<std::path::PathBuf> {
    let typed = std::path::Path::new(text.trim());
    if !typed.is_absolute() {
        return None;
    }
    typed
        .ancestors()
        .find(|folder| folder.is_dir())
        .map(std::path::Path::to_path_buf)
}

/// Open the system folder dialog through the desktop app (ADR 0180 item 8).
/// The dialog starts at the typed folder. With no typed folder, it starts at
/// the library folder, else at the home folder (ADR 0226 items 1 to 3).
pub(crate) async fn choose_folder(
    Extension(shared): Extension<Shared>,
    Extension(picker): Extension<crate::FolderPicker>,
    body: Option<Json<ChooseFolder>>,
) -> ApiResult {
    let typed = body.and_then(|Json(body)| typed_start_folder(&body.start));
    let root = match typed {
        Some(folder) => folder,
        None => {
            blocking(shared, |w| {
                Ok(w.collection
                    .library_root()?
                    .or_else(|| {
                        directories::BaseDirs::new().map(|dirs| dirs.home_dir().to_path_buf())
                    })
                    .unwrap_or_else(|| std::env::current_dir().unwrap_or_default()))
            })
            .await?
        }
    };
    let path = picker(root)
        .await
        .map(|path| path.to_string_lossy().into_owned());
    Ok(Json(json!({ "path": path })))
}

#[derive(Deserialize)]
pub(crate) struct SetLibraryFolder {
    path: String,
}

/// Move one release folder within its library (ADR 0167 item 8).
pub(crate) async fn set_library_folder(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<SetLibraryFolder>,
) -> ApiResult {
    blocking(shared, move |w| {
        let feed_id = FeedId(id);
        if w.collection.asset_rules().is_some() && !w.holds_assets() {
            return Err(ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "assets_unavailable", text::message("error-assets-no-library-folder", &[])));
        }
        let library = w.library()?;
        let relative_path = std::path::Path::new(&body.path)
            .strip_prefix(library.root())
            .map_or_else(
                |_| body.path.clone(),
                |relative| relative.to_string_lossy().replace('\\', "/"),
            );
        if !library::Library::is_folder_path(&relative_path) {
            return Err(ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid_library_folder", text::message("error-release-folder-move", &[])));
        }
        library::move_release_folder(&w.collection, &library, feed_id, &relative_path)
            .map_err(|error| ApiError::new(StatusCode::CONFLICT, "library_move_failed", error.to_string()))?;
        Ok(Json(json!({
            "library_folder": library.root().join(&relative_path).to_string_lossy(),
            "default_library_folder": library.root().join(release_default_folder(w, feed_id)?).to_string_lossy(),
            "library_folder_is_default": relative_path == release_default_folder(w, feed_id)?,
        })))
    }).await
}

/// Give the default relative folder path for one release, from publisher levels.
fn release_default_folder(w: &Workspace, id: FeedId) -> Result<String, ApiError> {
    let rows = w.collection.feeds()?;
    let feeds: Vec<_> = rows
        .into_iter()
        .map(|row| {
            let model = files_feed(w, row.id).ok().flatten();
            (row, model)
        })
        .collect();
    let (artist, label) = publisher::release_levels(&feeds, id).unwrap_or((None, None));
    let row = feeds
        .iter()
        .find(|(row, _)| row.id == id)
        .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "not_found", "feed not found"))?;
    let title = row
        .1
        .as_ref()
        .and_then(|feed| feed.title.as_deref())
        .or(row.0.title.as_deref());
    let current = row.0.folder.as_deref();
    let root = w.collection.library_root()?;
    let taken: std::collections::HashSet<String> = feeds
        .iter()
        .filter(|(feed, _)| feed.id != id)
        .filter_map(|(feed, _)| feed.folder.clone())
        .collect();
    Ok(library::default_release_folder(
        title,
        artist.as_deref(),
        label.as_deref(),
        &|path| {
            taken.contains(path)
                || (current != Some(path)
                    && root.as_ref().is_some_and(|root| root.join(path).exists()))
        },
    ))
}

#[derive(Deserialize)]
pub(crate) struct SetFeedHost {
    connector_id: Option<i64>,
    /// Replace a different file at the path (ADR 0178 item 6).
    #[serde(default)]
    replace: bool,
}

/// Put the feed XML on a different host through the draft (ADR 0204
/// item 16). The host of the feed removes the move. A host that has a
/// different file at the path gives 409 `file_exists` with the file in
/// `error.details`, unless `replace` is true (ADR 0178 items 4 and 6).
/// Gives the new diff summary.
///
/// A feed with no connector chooses its first host here, and the body
/// `{ "connector_id": null }` removes the choice (ADR 0067 item 5). A feed
/// with a connector refuses `null` with 422.
pub(crate) async fn set_feed_host(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<SetFeedHost>,
) -> ApiResult {
    let feed_id = FeedId(id);
    diff_after(shared, feed_id, language, move |w| {
        let id = feed_id;
        let has_connector = w.collection.feed(id)?.connector_id.is_some();
        match body.connector_id {
            Some(target) => {
                if has_connector {
                    writer(w, id)?;
                } else {
                    ensure_draft(w, id)?;
                }
                let hosts = w.hosts()?;
                let library = w.library().ok();
                pipeline::set_feed_host_replacing(
                    &w.collection,
                    &hosts,
                    library.as_ref(),
                    id,
                    ConnectorId(target),
                    body.replace,
                )?;
            }
            None if has_connector => {
                return Err(ApiError::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "invalid_body",
                    "a feed with a file host needs a connector_id",
                ));
            }
            None => {
                ensure_draft(w, id)?;
                pipeline::clear_feed_host(&w.collection, id)?;
            }
        }
        w.sync_grant_vaults();
        Ok(())
    })
    .await
}

/// The address for the draft, for `file` on `connector_id` (ADR 0036
/// item 12). The function gives the address of a copy that is on the
/// host already. It gives the planned address otherwise.
fn reference_url(
    collection: &Collection,
    hosts: &Hosts,
    feed_row: &FeedRow,
    file: &LibraryFile,
    connector_id: ConnectorId,
) -> Result<String, ApiError> {
    reference_url_with_plan(collection, hosts, file, connector_id, || {
        planned_path_on(collection, hosts, feed_row, file, connector_id)
    })
}

fn reference_url_with_plan(
    collection: &Collection,
    hosts: &Hosts,
    file: &LibraryFile,
    connector_id: ConnectorId,
    plan: impl FnOnce() -> Result<inventory::PlannedPath, inventory::InventoryError>,
) -> Result<String, ApiError> {
    let copy_waits = collection
        .draft_operations(file.feed_id)?
        .iter()
        .any(|operation| {
            operation.kind == DraftOperationKind::Copy
                && operation.library_file_id == Some(file.id)
                && operation.connector_id == connector_id
        });
    if !copy_waits {
        let existing = inventory::copies(collection, hosts, file)?
            .into_iter()
            .find(|copy| copy.connector_id == connector_id)
            .and_then(|copy| copy.url);
        if let Some(url) = existing {
            return Ok(url);
        }
    }
    // The reference replaces each address of the file in the draft, so a
    // placeholder would replace a public address. The route refuses it,
    // except on a `manual` file host: there the placeholder gives the row of
    // the upload sheet, and the sheet puts the pasted address in its place
    // (ADR 0293 items 14 and 33).
    let manual = hosts.get(connector_id)?.is_manual();
    plan()?
        .url
        .filter(|url| manual || !inventory::is_placeholder_address(url))
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "no_public_address",
                "the file host gives no public address for this file",
            )
        })
}

/// The `reference` operation: put the address of `file` on `target` in
/// the draft, in place of each other address of the same file. A host
/// with no copy of the file gets one with the write, so the new address
/// has a file (ADR 0036 item 12).
fn reference_operation(
    w: &Workspace,
    hosts: &Hosts,
    feed_row: &FeedRow,
    file: i64,
    target: ConnectorId,
    from_url: Option<String>,
) -> Result<(), ApiError> {
    let id = feed_row.id;
    let file = feed_library_file(&w.collection, id, file)?;
    let to_url = reference_url(&w.collection, hosts, feed_row, &file, target)?;
    // Each address of the same file goes to the new address: its planned
    // address and the address of each copy.
    let mut from_urls = file_addresses(&w.collection, hosts, feed_row, &file)?;
    from_urls.extend(from_url);
    from_urls.retain(|url| url != &to_url);
    let on_target = inventory::copies(&w.collection, hosts, &file)?
        .iter()
        .any(|copy| copy.connector_id == target);
    // A copy to the target that waits in the draft is the copy that the
    // reference uses (ADR 0180 item 15). A second copy is not necessary.
    let copy_waits = w.collection.draft_operations(id)?.iter().any(|op| {
        op.kind == DraftOperationKind::Copy
            && op.library_file_id == Some(file.id)
            && op.connector_id == target
    });
    if !on_target && !copy_waits {
        let planned = planned_path_on(&w.collection, hosts, feed_row, &file, target)?;
        w.collection.add_draft_operation(
            id,
            DraftOperationKind::Copy,
            Some(file.id),
            target,
            &planned.path,
        )?;
    }
    pipeline::edit_draft(&w.collection, id, |feed| {
        for from in &from_urls {
            reference_feed(feed, from, &to_url);
        }
    })?;
    Ok(())
}

/// Each address of `file`: its planned address on its own host, and the
/// address of each copy (ADR 0036 items 7 and 9).
fn file_addresses(
    collection: &Collection,
    hosts: &Hosts,
    feed_row: &FeedRow,
    file: &LibraryFile,
) -> Result<Vec<String>, ApiError> {
    let mut urls: Vec<String> = inventory::copies(collection, hosts, file)?
        .into_iter()
        .filter_map(|copy| copy.url)
        .collect();
    urls.extend(inventory::planned_path(collection, hosts, feed_row, file)?.url);
    Ok(urls)
}

/// Replace each address of `feed` that is `from` with `to` (ADR 0036
/// item 12). The function checks the same addresses as the host
/// inventory (ADR 0036 item 7): the channel images, each item's
/// enclosure and image, and each `podcast:source` of an alternate
/// enclosure.
fn reference_feed(feed: &mut Feed, from: &str, to: &str) {
    if feed.image.as_deref() == Some(from) {
        feed.image = Some(to.to_owned());
    }
    if let Some(rss_image) = feed.rss_image.as_mut()
        && rss_image.url.as_deref() == Some(from)
    {
        rss_image.url = Some(to.to_owned());
    }
    for entry in &mut feed.items {
        let item = &mut entry.value;
        if item.image.as_deref() == Some(from) {
            item.image = Some(to.to_owned());
        }
        // An enclosure with an OP3 prefix keeps its prefix (ADR 0076
        // item 4).
        if let Some(enclosure) = item.enclosure.as_mut()
            && let Some(url) = enclosure.url.as_deref()
            && media::plain_address(url) == from
        {
            enclosure.url = Some(media::with_plain_address(url, to));
        }
        for alternate in &mut item.alternate_enclosures {
            for source in &mut alternate.value.sources {
                if let Some(uri) = source.value.uri.as_deref()
                    && media::plain_address(uri) == from
                {
                    source.value.uri = Some(media::with_plain_address(uri, to));
                }
            }
        }
    }
}

/// Remove the address `url` from `feed` (ADR 0036 item 12). An enclosure
/// with a `default="true"` alternate enclosure takes the address of that
/// alternate enclosure, so that the item keeps a playable file.
fn dereference_feed(feed: &mut Feed, url: &str) {
    if feed.image.as_deref() == Some(url) {
        feed.image = None;
    }
    // RSS 2.0 requires `url` in `image`, so the full element goes out
    // (ADR 0060 item 5).
    if feed
        .rss_image
        .as_ref()
        .is_some_and(|rss_image| rss_image.url.as_deref() == Some(url))
    {
        feed.rss_image = None;
    }
    for entry in &mut feed.items {
        let item = &mut entry.value;
        if item.image.as_deref() == Some(url) {
            item.image = None;
        }
        if item
            .enclosure
            .as_ref()
            .and_then(|e| e.url.as_deref())
            .is_some_and(|enclosure_url| media::plain_address(enclosure_url) == url)
        {
            let promoted = item
                .alternate_enclosures
                .iter()
                .find(|alternate| alternate.value.default.as_deref() == Some("true"))
                .and_then(|alternate| alternate.value.sources.first())
                .and_then(|source| source.value.uri.clone());
            match (promoted, item.enclosure.as_mut()) {
                (Some(new_url), Some(enclosure)) => enclosure.url = Some(new_url),
                _ => item.enclosure = None,
            }
        }
        for alternate in &mut item.alternate_enclosures {
            alternate.value.sources.retain(|source| {
                source
                    .value
                    .uri
                    .as_deref()
                    .is_none_or(|uri| media::plain_address(uri) != url)
            });
        }
    }
}

/// The body of `POST /feeds/{id}/operations` (ADR 0036 items 10 and 12).
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub(crate) enum FileOperation {
    /// Put the address of the file on a host in the feed, in place of
    /// each other address of the same file. `from_url` is one more address
    /// to replace, for an address that Studio does not know as a copy.
    Reference {
        file: i64,
        connector_id: i64,
        #[serde(default)]
        from_url: Option<String>,
    },
    /// Remove an address from the feed.
    Dereference { url: String },
    /// Put a library file on a different host, with no change of the
    /// feed.
    Copy { file: i64, connector_id: i64 },
    /// Delete a file from a host.
    Delete { connector_id: i64, path: String },
    /// Delete each copy of a library file at one of these addresses that
    /// the draft does not use, after a replacement of the audio of a
    /// track (ADR 0040 item 6).
    DeleteUnused { urls: Vec<String> },
}

/// Change the draft or add a draft operation of a release, from one user
/// operation on a file (ADR 0036 items 10 and 12). Gives the new diff
/// summary.
pub(crate) async fn add_operation(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<FileOperation>,
) -> ApiResult {
    let feed_id = FeedId(id);
    diff_after(shared, feed_id, language, move |w| {
        let id = feed_id;
        let feed_row = w.collection.feed(id)?;
        // A feed with no file host has no hosted copy to delete. The
        // replacement of its file is complete (ADR 0371 item 42).
        if feed_row.connector_id.is_none() && matches!(body, FileOperation::DeleteUnused { .. }) {
            return Ok(());
        }
        writer(w, id)?;
        let hosts = w.hosts()?;
        match body {
            FileOperation::Reference {
                file,
                connector_id,
                from_url,
            } => {
                reference_operation(
                    w,
                    &hosts,
                    &feed_row,
                    file,
                    ConnectorId(connector_id),
                    from_url,
                )?;
            }
            FileOperation::Dereference { url } => {
                pipeline::edit_draft(&w.collection, id, |feed| {
                    dereference_feed(feed, &url);
                })?;
            }
            FileOperation::Copy { file, connector_id } => {
                let file = feed_library_file(&w.collection, id, file)?;
                let download = check_download(w, &hosts, &file)?;
                let planned = planned_path_on(
                    &w.collection,
                    &hosts,
                    &feed_row,
                    &file,
                    ConnectorId(connector_id),
                )?;
                w.collection.add_draft_operation(
                    id,
                    DraftOperationKind::Copy,
                    Some(file.id),
                    ConnectorId(connector_id),
                    &planned.path,
                )?;
                start_download(w, &file, download)?;
            }
            FileOperation::Delete { connector_id, path } => {
                w.collection.add_draft_operation(
                    id,
                    DraftOperationKind::Delete,
                    None,
                    ConnectorId(connector_id),
                    &path,
                )?;
            }
            FileOperation::DeleteUnused { urls } => {
                delete_unused_copies(w, &hosts, id, &urls)?;
            }
        }
        Ok(())
    })
    .await
}

/// A file or an address that a move does not change.
struct Stay {
    name: String,
    reason: &'static str,
    /// The file host, for a file that is gone from it.
    host: Option<ConnectorRow>,
}

impl Stay {
    fn new(name: &str, reason: &'static str) -> Self {
        Self {
            name: name.to_owned(),
            reason,
            host: None,
        }
    }
}

/// One file of a release that a move takes to a different file host.
struct FileMove {
    file: LibraryFile,
    /// The copies on a file host that the feed uses. Each stays until the
    /// user reviews its deletion.
    old_copies: Vec<inventory::Copy>,
    /// Each address in the feed that the new address replaces.
    old_addresses: Vec<String>,
    to_path: String,
    to_url: String,
    download: bool,
}

/// One file of a release that has a copy on the target already (ADR 0179
/// item 5). The move sends no upload. The draft gets the address of the
/// copy, and a copy operation at the path of the copy. The write makes no
/// host operation of it, and it removes the record of an old copy at that
/// path (ADR 0148 item 13).
struct TargetCopy {
    file: LibraryFileId,
    /// The path of the copy on the target.
    path: String,
    /// The copies on a file host that the feed uses. Each stays until the
    /// user reviews its deletion.
    old_copies: Vec<inventory::Copy>,
    /// Each address in the feed that the address of the copy replaces.
    old_addresses: Vec<String>,
    to_url: String,
}

impl FileMove {
    /// True when the file is in the library and has no copy on a file host.
    /// The move sends it from the library (ADR 0231 item 16).
    fn is_from_library(&self) -> bool {
        self.file.local && self.old_copies.is_empty()
    }
}

/// The stay of a remote file that is gone from its file host: the bytes are
/// not at its address, and the library has none. The file does not move
/// (ADR 0231 item 15). Gives `None` for each other file.
fn gone_stay(w: &Workspace, hosts: &Hosts, file: &LibraryFile) -> Result<Option<Stay>, ApiError> {
    let Some(host) = download::gone_from_host(&w.collection, hosts, file)? else {
        return Ok(None);
    };
    Ok(Some(Stay {
        host: Some(w.collection.connector(host)?),
        ..Stay::new(&file.path, "gone_from_host")
    }))
}

/// Each address of `file` that the feed uses: the address of each copy in
/// `in_use`, and the source address of the file.
fn used_addresses(
    file: &LibraryFile,
    in_use: &[inventory::Copy],
    addresses: &[String],
) -> Vec<String> {
    let mut used: Vec<String> = in_use.iter().filter_map(|copy| copy.url.clone()).collect();
    if let Some(source) = file.source_url.as_deref()
        && is_in_use(Some(source), addresses)
        && !used.iter().any(|address| address == source)
    {
        used.push(source.to_owned());
    }
    used
}

/// The changes of a move of one release (ADR 0148 items 2 and 3).
struct ReleaseMovePlan {
    target: ConnectorId,
    /// The file host of the feed file before the move.
    feed_from: Option<ConnectorId>,
    feed_moves: bool,
    /// The cause when the feed file cannot go to this file host.
    feed_stays: Option<&'static str>,
    files: Vec<FileMove>,
    /// The files that the feed uses on a different file host and that have
    /// a copy on the target (ADR 0179 item 5). The plan counts each one in
    /// `on_target`.
    target_copies: Vec<TargetCopy>,
    on_target: u64,
    /// Each file or address that does not move, with its cause and, for a
    /// file that is gone from its file host, the name of the host.
    stays: Vec<Stay>,
    /// True when the move sets a new default file host for the release
    /// (ADR 0177 item 4).
    default_changes: bool,
    /// Each file that is not on a file host yet, with its planned address
    /// and its address on the target. The file follows the default file
    /// host, so the draft must give the address on the target.
    unwritten: Vec<Unwritten>,
}

/// A new file that the feed uses, before its first write.
struct Unwritten {
    file: LibraryFileId,
    to_path: String,
    path: String,
    from_url: String,
    to_url: String,
}

impl ReleaseMovePlan {
    /// The count of files in `files` that are in the library and have no copy
    /// on a file host. The move sends each one from the library (ADR 0231
    /// item 16).
    fn library_count(&self) -> usize {
        self.files.iter().filter(|m| m.is_from_library()).count()
    }

    /// True when the plan changes the address or the host of a release file.
    fn moves_files(&self) -> bool {
        !self.files.is_empty() || !self.target_copies.is_empty()
    }

    /// Keep the new files on their planned file host. Each one then stays
    /// until the write of the draft.
    fn keep_unwritten(&mut self) {
        for file in self.unwritten.drain(..) {
            self.stays.push(Stay::new(&file.path, "not_written"));
        }
    }

    /// Keep only the parts that `scope` takes (ADR 0177 item 3).
    fn limited(mut self, scope: MoveScope) -> Self {
        if !scope.takes_feed() {
            self.feed_moves = false;
            self.feed_stays = None;
        }
        if !scope.takes_files() {
            self.files.clear();
            self.on_target -= self.target_copies.len() as u64;
            self.target_copies.clear();
            self.default_changes = false;
            self.keep_unwritten();
        }
        self
    }
}

/// The file host of the feed file before a move: the host of a draft feed
/// move, else the host of the feed row.
fn feed_host_of(w: &Workspace, feed_row: &FeedRow) -> Result<Option<ConnectorId>, ApiError> {
    Ok(w.collection
        .draft_feed_move(feed_row.id)?
        .map(|m| m.connector_id)
        .or(feed_row.connector_id))
}

fn release_reference(
    w: &Workspace,
    hosts: &Hosts,
    file: &LibraryFile,
    target: ConnectorId,
    placement: &mut inventory::ReleasePlanner<'_>,
) -> Result<String, ApiError> {
    reference_url_with_plan(&w.collection, hosts, file, target, || {
        placement.plan_on(file, target)
    })
}

/// The plan to move a release to `target`. This changes nothing.
fn release_move_plan(
    w: &Workspace,
    hosts: &Hosts,
    feed_row: &FeedRow,
    target: ConnectorId,
) -> Result<ReleaseMovePlan, ApiError> {
    release_move_plan_with_layout(w, hosts, feed_row, target, None)
}

#[expect(
    clippy::too_many_lines,
    reason = "the plan keeps all file cases in one release read"
)]
fn release_move_plan_with_layout(
    w: &Workspace,
    hosts: &Hosts,
    feed_row: &FeedRow,
    target: ConnectorId,
    layout: Option<&studio_core::host_layout::Layout>,
) -> Result<ReleaseMovePlan, ApiError> {
    let target_row = w.collection.connector(target)?;
    let addresses = feed_address_list(files_feed(w, feed_row.id)?.as_ref());
    let operations = w.collection.draft_operations(feed_row.id)?;
    let mut known_addresses: Vec<String> = Vec::new();
    let mut files = Vec::new();
    let mut target_copies = Vec::new();
    let mut on_target = 0;
    let mut stays = Vec::new();
    let mut unwritten = Vec::new();
    let mut placement = inventory::ReleasePlanner::new(&w.collection, hosts, feed_row)?;
    let manual_paths = if layout.is_some() && hosts.get(target)?.is_manual() {
        studio_core::host_layout::files(&w.collection, hosts, target)?
            .into_values()
            .flatten()
            .map(|file| file.path)
            .collect::<std::collections::HashSet<_>>()
    } else {
        std::collections::HashSet::new()
    };
    let kept_paths = w.collection.library_file_paths(feed_row.id)?;
    for file in w.collection.library_files(feed_row.id)? {
        let mut copies = inventory::copies(&w.collection, hosts, &file)?;
        if !manual_paths.is_empty() {
            let path = kept_paths
                .iter()
                .find(|path| path.library_file_id == file.id && path.connector_id == target)
                .map(|path| path.path.clone())
                .or_else(|| placement.plan_on(&file, target).ok().map(|plan| plan.path));
            if let Some(path) = path.filter(|path| manual_paths.contains(path)) {
                copies.push(inventory::Copy {
                    connector_id: target,
                    url: hosts.get(target)?.public_url(&path),
                    path,
                });
            }
        }
        let planned = optional_plan(placement.plan(&file))?;
        known_addresses.extend(copies.iter().filter_map(|c| c.url.clone()));
        known_addresses.extend(file.source_url.clone());
        known_addresses.extend(planned.as_ref().and_then(|p| p.url.clone()));
        if let Some(layout) = layout {
            let old_copies: Vec<_> = copies
                .into_iter()
                .filter(|copy| {
                    copy.connector_id == target
                        && (is_in_use(copy.url.as_deref(), &addresses)
                            || (placement.placeholder_on(
                                file.id,
                                target,
                                &inventory::placeholder_address(&copy.path),
                            ) && is_in_use(
                                Some(&inventory::placeholder_address(&copy.path)),
                                &addresses,
                            )))
                })
                .collect();
            let mut old_addresses: Vec<String> = old_copies
                .iter()
                .filter_map(|copy| copy.url.clone())
                .filter(|url| is_in_use(Some(url), &addresses))
                .collect();
            for copy in &old_copies {
                let placeholder = inventory::placeholder_address(&copy.path);
                if placement.placeholder_on(file.id, target, &placeholder)
                    && is_in_use(Some(&placeholder), &addresses)
                {
                    old_addresses.push(placeholder);
                }
            }
            if old_copies.is_empty() {
                continue;
            }
            let mut to_path =
                studio_core::host_layout::paths(&w.collection, feed_row, layout, &file.path)?.1;
            if old_copies.iter().any(|copy| copy.path == to_path) {
                continue;
            }
            if w.collection.host_file(target, &to_path)?.is_some()
                || manual_paths.contains(&to_path)
            {
                let Some(sha) = file.sha256.as_deref() else {
                    return Err(ApiError::new(
                        StatusCode::CONFLICT,
                        "layout_file_unknown",
                        "Studio cannot move a file with no SHA-256.",
                    ));
                };
                to_path = inventory::hash_name(&to_path, sha);
                if w.collection.host_file(target, &to_path)?.is_some()
                    || manual_paths.contains(&to_path)
                {
                    return Err(ApiError::new(
                        StatusCode::CONFLICT,
                        "file_exists",
                        text::message("error-path-used", &[("path", TextValue::Text(&to_path))]),
                    ));
                }
            }
            let to_url = hosts
                .get(target)?
                .public_url(&to_path)
                .unwrap_or_else(|| inventory::placeholder_address(&to_path));
            let download = check_download(w, hosts, &file)?;
            files.push(FileMove {
                file,
                old_copies,
                old_addresses,
                to_path,
                to_url,
                download,
            });
            continue;
        }
        let pending_copy = operations.iter().any(|op| {
            op.kind == DraftOperationKind::Copy
                && op.library_file_id == Some(file.id)
                && op.connector_id == target
        });
        let target_copy_path = copies
            .iter()
            .find(|copy| copy.connector_id == target)
            .map(|copy| copy.path.clone());
        let in_use: Vec<inventory::Copy> = copies
            .into_iter()
            .filter(|copy| is_in_use(copy.url.as_deref(), &addresses))
            .collect();
        if pending_copy || in_use.iter().any(|copy| copy.connector_id == target) {
            on_target += 1;
            continue;
        }
        let old_addresses = used_addresses(&file, &in_use, &addresses);
        if old_addresses.is_empty() {
            // A new file that the feed uses goes to its planned host at the
            // write. The move changes the default file host, so the draft
            // must give the address of the file on the target.
            if let Some(planned) = planned.filter(|p| is_in_use(p.url.as_deref(), &addresses)) {
                if planned.connector_id == target {
                    on_target += 1;
                } else if let (Some(from_url), Ok(to_url)) = (
                    planned.url,
                    release_reference(w, hosts, &file, target, &mut placement),
                ) {
                    unwritten.push(Unwritten {
                        file: file.id,
                        to_path: placement.plan_on(&file, target)?.path,
                        path: file.path.clone(),
                        from_url,
                        to_url,
                    });
                } else {
                    stays.push(Stay::new(&file.path, "not_written"));
                }
            }
            continue;
        }
        if let Some(path) = target_copy_path {
            // The copy has the same SHA-256, so the move needs no upload.
            let to_url = release_reference(w, hosts, &file, target, &mut placement)?;
            on_target += 1;
            target_copies.push(TargetCopy {
                file: file.id,
                path,
                old_copies: in_use,
                old_addresses,
                to_url,
            });
            continue;
        }
        if let Some(stay) = gone_stay(w, hosts, &file)? {
            stays.push(stay);
            continue;
        }
        let download = check_download(w, hosts, &file)?;
        let to_path = placement.plan_on(&file, target)?.path;
        let to_url = release_reference(w, hosts, &file, target, &mut placement)?;
        files.push(FileMove {
            file,
            old_copies: in_use,
            old_addresses,
            to_path,
            to_url,
            download,
        });
    }
    stays.extend(
        (addresses.iter())
            .filter(|address| !known_addresses.contains(address))
            .map(|address| Stay::new(address, "not_in_library")),
    );
    let feed_from = feed_host_of(w, feed_row)?;
    let blossom = target_row.kind == "blossom";
    Ok(ReleaseMovePlan {
        target,
        feed_from,
        feed_moves: !blossom && feed_from != Some(target),
        feed_stays: (blossom && feed_from != Some(target)).then_some("blossom"),
        files,
        target_copies,
        on_target,
        stays,
        default_changes: feed_row.files_connector_id.or(feed_row.connector_id) != Some(target),
        unwritten,
    })
}

/// The count of the files of a draft feed move that stay on a different
/// file host (ADR 0148 item 15). Zero with no feed move, and when Studio
/// cannot make the plan.
fn files_that_stay(w: &Workspace, hosts: &Hosts, feed_row: &FeedRow) -> Result<usize, ApiError> {
    let Some(feed_move) = w.collection.draft_feed_move(feed_row.id)? else {
        return Ok(0);
    };
    Ok(
        release_move_plan(w, hosts, feed_row, feed_move.connector_id)
            .map_or(0, |plan| plan.files.len() + plan.target_copies.len()),
    )
}

fn release_move_json(plan: &ReleaseMovePlan, language: Language) -> Value {
    let part = |select: &dyn Fn(&FileMove) -> bool| {
        let chosen: Vec<&FileMove> = plan.files.iter().filter(|f| select(f)).collect();
        json!({
            "count": chosen.len(),
            "bytes": chosen.iter().map(|f| f.file.size).sum::<u64>(),
        })
    };
    let starts = |f: &FileMove, prefix: &str| f.file.media_type.starts_with(prefix);
    // The old copies of a file that is on the target already count too
    // (ADR 0261 item 22).
    let mut from: Vec<i64> = plan
        .files
        .iter()
        .flat_map(|f| f.old_copies.iter())
        .chain(plan.target_copies.iter().flat_map(|c| c.old_copies.iter()))
        .map(|copy| copy.connector_id.0)
        .collect();
    from.sort_unstable();
    from.dedup();
    json!({
        "connector_id": plan.target.0,
        "feed": {
            "moves": plan.feed_moves,
            "from_connector_id": plan.feed_from.map(|c| c.0),
            "stays": plan.feed_stays,
        },
        "audio": part(&|f| starts(f, "audio/")),
        "images": part(&|f| starts(f, "image/")),
        "other": part(&|f| !starts(f, "audio/") && !starts(f, "image/")),
        "download": part(&|f| f.download),
        "on_target": plan.on_target,
        "from_connector_ids": from,
        "from_library": plan.library_count(),
        "stays": plan.stays.iter().map(|s| json!({ "name": s.name, "reason": s.reason, "host": s.host.as_ref().map(|host| host.shown_name(language)) })).collect::<Vec<_>>(),
        "default_changes": plan.default_changes,
        "new_files": plan.unwritten.len(),
        "nothing_to_move": !plan.feed_moves && !plan.moves_files() && !plan.default_changes,
        "wait_choices": moves::WAIT_CHOICES,
        "default_wait_days": moves::DEFAULT_WAIT_DAYS,
    })
}

#[derive(Deserialize)]
pub(crate) struct MovePlanQuery {
    connector_id: i64,
    #[serde(default)]
    what: MoveScope,
}

/// The plan of "Move This Release…" (ADR 0148 items 1 to 3).
pub(crate) async fn release_move_plan_route(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
    Path(id): Path<i64>,
    Query(query): Query<MovePlanQuery>,
) -> ApiResult {
    blocking(shared, move |w| {
        let hosts = w.hosts()?;
        let feed_row = w.collection.feed(FeedId(id))?;
        let plan = release_move_plan(w, &hosts, &feed_row, ConnectorId(query.connector_id))?
            .limited(query.what);
        Ok(Json(release_move_json(&plan, language)))
    })
    .await
}

/// Put the changes of `plan` in the draft of its feed. `wait_days` is `None`
/// when the old files stay with no record (ADR 0148 items 4, 5 and 7).
fn apply_release_move(
    w: &Workspace,
    hosts: &Hosts,
    id: FeedId,
    plan: &ReleaseMovePlan,
    wait_days: Option<u32>,
    replace: bool,
) -> Result<(), ApiError> {
    ensure_draft(w, id)?;
    // A `manual` file host gets each file through the upload sheet, so the
    // move adds no copy and no hold. No file on the old host goes before the
    // sheet verifies its new copy (ADR 0293 item 33, ADR 0043).
    let manual = hosts.get(plan.target)?.is_manual();
    if plan.feed_moves {
        let library = w.library().ok();
        pipeline::set_feed_host_replacing(
            &w.collection,
            hosts,
            library.as_ref(),
            id,
            plan.target,
            replace,
        )?;
    }
    if !plan.unwritten.is_empty() {
        if !manual {
            for file in &plan.unwritten {
                w.collection.add_draft_operation(
                    id,
                    DraftOperationKind::Copy,
                    Some(file.file),
                    plan.target,
                    &file.to_path,
                )?;
            }
        }
        pipeline::edit_draft(&w.collection, id, |feed| {
            for file in &plan.unwritten {
                reference_feed(feed, &file.from_url, &file.to_url);
            }
        })?;
    }
    for copy in &plan.target_copies {
        w.collection.add_draft_operation(
            id,
            DraftOperationKind::Copy,
            Some(copy.file),
            plan.target,
            &copy.path,
        )?;
        pipeline::edit_draft(&w.collection, id, |feed| {
            for from in &copy.old_addresses {
                reference_feed(feed, from, &copy.to_url);
            }
        })?;
        if let Some(wait_days) = wait_days {
            for old in &copy.old_copies {
                w.collection.add_hold_operation(
                    id,
                    old.connector_id,
                    &old.path,
                    plan.target,
                    wait_days,
                )?;
            }
        }
    }
    for file_move in &plan.files {
        if !manual {
            w.collection.add_draft_operation(
                id,
                DraftOperationKind::Copy,
                Some(file_move.file.id),
                plan.target,
                &file_move.to_path,
            )?;
        }
        pipeline::edit_draft(&w.collection, id, |feed| {
            for from in &file_move.old_addresses {
                reference_feed(feed, from, &file_move.to_url);
            }
        })?;
        if let Some(wait_days) = wait_days.filter(|_| !manual) {
            for copy in &file_move.old_copies {
                w.collection.add_hold_operation(
                    id,
                    copy.connector_id,
                    &copy.path,
                    plan.target,
                    wait_days,
                )?;
            }
        }
        start_download(w, &file_move.file, file_move.download)?;
    }
    Ok(())
}

/// Refuse a waiting time that the user cannot select (ADR 0148 item 6).
fn checked_wait(delete_later: bool, wait_days: u32) -> Result<Option<u32>, ApiError> {
    if !delete_later {
        return Ok(None);
    }
    if moves::WAIT_CHOICES.contains(&wait_days) {
        return Ok(Some(wait_days));
    }
    Err(ApiError::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "invalid_body",
        format!("the waiting time {wait_days} is not one of the choices"),
    ))
}

#[derive(Deserialize)]
pub(crate) struct MoveRelease {
    connector_id: i64,
    /// The check box of ADR 0148 item 5.
    delete_later: bool,
    #[serde(default = "default_wait_days")]
    wait_days: u32,
    /// The value of "What moves" (ADR 0177 item 3).
    #[serde(default)]
    what: MoveScope,
    /// Replace a different file at the feed path (ADR 0178 item 6).
    #[serde(default)]
    replace: bool,
}

fn default_wait_days() -> u32 {
    moves::DEFAULT_WAIT_DAYS
}

/// "Add to the Draft" of the sheet "Move This Release…". Gives the new diff
/// summary (ADR 0148 item 4).
pub(crate) async fn move_release(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<MoveRelease>,
) -> ApiResult {
    let feed_id = FeedId(id);
    diff_after(shared, feed_id, language, move |w| {
        let wait_days = checked_wait(body.delete_later, body.wait_days)?;
        let hosts = w.hosts()?;
        let feed_row = w.collection.feed(feed_id)?;
        if feed_row.connector_id.is_some() {
            writer(w, feed_id)?;
        }
        let plan = release_move_plan(w, &hosts, &feed_row, ConnectorId(body.connector_id))?
            .limited(body.what);
        apply_release_move(w, &hosts, feed_id, &plan, wait_days, body.replace)?;
        if plan.default_changes {
            let adds_operation = plan.feed_moves
                || !plan.unwritten.is_empty()
                || !plan.target_copies.is_empty()
                || !plan.files.is_empty();
            if adds_operation {
                w.collection.keep_files_connector(feed_id)?;
            } else {
                w.collection.clear_files_connector_kept(feed_id)?;
            }
            w.collection
                .set_files_connector(feed_id, Some(plan.target))?;
        }
        w.sync_grant_vaults();
        Ok(())
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct MoveAllReleases {
    from: i64,
    to: i64,
    delete_later: bool,
    #[serde(default = "default_wait_days")]
    wait_days: u32,
}

/// The plan of one feed in a move of all releases: only the files and the
/// feed file on the file host that the releases leave (ADR 0148 item 17).
fn plan_from_host(
    w: &Workspace,
    hosts: &Hosts,
    feed_row: &FeedRow,
    from: ConnectorId,
    to: ConnectorId,
) -> Result<ReleaseMovePlan, ApiError> {
    let mut plan = release_move_plan(w, hosts, feed_row, to)?;
    plan.default_changes = false;
    plan.keep_unwritten();
    plan.files
        .retain(|file| file.old_copies.iter().any(|copy| copy.connector_id == from));
    for file in &mut plan.files {
        file.old_copies.retain(|copy| copy.connector_id == from);
    }
    let kept = |copy: &TargetCopy| copy.old_copies.iter().any(|old| old.connector_id == from);
    plan.target_copies.retain(kept);
    for copy in &mut plan.target_copies {
        copy.old_copies.retain(|old| old.connector_id == from);
    }
    plan.feed_moves = plan.feed_moves && plan.feed_from == Some(from);
    Ok(plan)
}

/// "Move All Releases…": a change set with one feed row for each release on
/// the file host. This route writes nothing to a file host (ADR 0148 items
/// 16 to 19).
pub(crate) async fn move_all_releases(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
    Json(body): Json<MoveAllReleases>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        let wait_days = checked_wait(body.delete_later, body.wait_days)?;
        let (from, to) = (ConnectorId(body.from), ConnectorId(body.to));
        let from_name = w.collection.connector(from)?.name;
        let to_name = w.collection.connector(to)?.name;
        let invalid = |message: &str| {
            ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_change_set",
                message,
            )
        };
        if from == to {
            return Err(invalid("the two file hosts are the same"));
        }
        let hosts = w.hosts()?;
        let workspace: &Workspace = w;
        let mut feed_ids = Vec::new();
        for row in workspace.collection.feeds()? {
            let on_host = row.connector_id == Some(from)
                || plan_from_host(workspace, &hosts, &row, from, to)
                    .is_ok_and(|plan| plan.feed_moves || plan.moves_files());
            if on_host {
                feed_ids.push(row.id);
            }
        }
        if feed_ids.is_empty() {
            return Err(invalid("no release is on this file host"));
        }
        let operation = RecipientOperation::MoveReleases {
            from: body.from,
            from_name,
            to: body.to,
            to_name,
            delete_later: body.delete_later,
            wait_days: body.wait_days,
        };
        let set = change_set::make_move_change_set(
            &workspace.collection,
            &mut |id| ensure_draft(workspace, id).map_err(|e| e.coded()),
            &mut |id| {
                let row = workspace.collection.feed(id)?;
                let applied = plan_from_host(workspace, &hosts, &row, from, to).and_then(|plan| {
                    if plan.feed_moves || plan.moves_files() {
                        apply_release_move(workspace, &hosts, id, &plan, wait_days, false)?;
                    }
                    if plan.moves_files() {
                        workspace.collection.keep_files_connector(id)?;
                        workspace
                            .collection
                            .set_files_connector(id, Some(plan.target))?;
                    }
                    Ok((plan.feed_moves, plan.files.len() + plan.target_copies.len()))
                });
                Ok(match applied {
                    Ok((feed_moves, files)) => change_set::moved(feed_moves, files),
                    Err(error) => change_set::cannot_move(error.coded()),
                })
            },
            &operation,
            &feed_ids,
        )?;
        Ok((
            StatusCode::CREATED,
            Json(change_set_json(w, &set, language)),
        ))
    })
    .await
}

/// The moves of a feed that wait (ADR 0148 items 8 and 9). The route asks
/// musicindex only when a move waits, with no lock of the workspace.
pub(crate) async fn waiting_moves_route(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    let (copies, guid, public_url, index) = blocking(shared, move |w| {
        let row = w.collection.feed(FeedId(id))?;
        Ok((
            w.collection.old_copies(FeedId(id))?,
            row.podcast_guid,
            row.public_url,
            w.index.clone(),
        ))
    })
    .await?;
    if copies.is_empty() {
        return Ok(Json(json!({ "moves": [] })));
    }
    let answer = blocking_unlocked(move || {
        let index_url = guid.and_then(|guid| index.feed_url(&guid).ok().flatten());
        Ok(IndexAnswer::compare(
            index_url.as_deref(),
            public_url.as_deref(),
        ))
    })
    .await?;
    let waiting = moves::waiting_moves(&copies, studio_core::collection::now(), answer);
    Ok(Json(json!({ "moves": waiting })))
}

#[derive(Deserialize)]
pub(crate) struct OldCopyRecords {
    records: Vec<i64>,
}

/// "Review the Deletion" and "Delete Now…": a deletion in the draft for each
/// record. The record stays until the write (ADR 0148 items 10 to 12).
pub(crate) async fn delete_old_copies(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<OldCopyRecords>,
) -> ApiResult {
    let feed_id = FeedId(id);
    diff_after(shared, feed_id, language, move |w| {
        writer(w, feed_id)?;
        ensure_draft(w, feed_id)?;
        let operations = w.collection.draft_operations(feed_id)?;
        for copy in w.collection.old_copies(feed_id)? {
            let already = operations.iter().any(|op| {
                op.kind == DraftOperationKind::Delete
                    && op.connector_id == copy.connector_id
                    && op.path == copy.path
            });
            if body.records.contains(&copy.id) && !already {
                w.collection.add_draft_operation(
                    feed_id,
                    DraftOperationKind::Delete,
                    None,
                    copy.connector_id,
                    &copy.path,
                )?;
            }
        }
        Ok(())
    })
    .await
}

/// "Keep the Files": the records go, and no file changes (ADR 0148 item 11).
pub(crate) async fn keep_old_copies(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<OldCopyRecords>,
) -> ApiResult {
    blocking(shared, move |w| {
        for record in &body.records {
            w.collection.remove_old_copy(FeedId(id), *record)?;
        }
        Ok(Json(json!({ "ok": true })))
    })
    .await
}

/// The addresses that the other feeds of the collection use, in their
/// drafts and in their live files (ADR 0062 item 18, ADR 0036 item 7). The
/// live file of a feed with a draft is the file at the start of the draft.
/// A feed that Studio cannot read gives no address.
fn other_feeds_addresses(w: &Workspace, id: FeedId) -> Result<Vec<String>, ApiError> {
    let mut addresses = Vec::new();
    for row in w.collection.feeds()? {
        if row.id == id {
            continue;
        }
        let mut models = Vec::new();
        if let Some(draft) = w.collection.draft(row.id)? {
            for bytes in [&draft.draft_xml, &draft.base_xml] {
                if let Ok(doc) = studio_core::xml::Document::parse_bytes(bytes)
                    && let Ok(feed) = Feed::read(&doc)
                {
                    models.push(feed);
                }
            }
        } else if let Some(feed) = files_feed(w, row.id)? {
            models.push(feed);
        }
        for feed in &models {
            addresses.extend(feed_address_list(Some(feed)));
        }
    }
    Ok(addresses)
}

/// Add a deletion for each copy of a library file of the feed whose
/// address is in `urls`, not in the draft and not in another feed of the
/// collection (ADR 0040 item 6, ADR 0062 item 18). A copy that has a
/// deletion in the draft already gets no second one.
fn delete_unused_copies(
    w: &Workspace,
    hosts: &Hosts,
    id: FeedId,
    urls: &[String],
) -> Result<(), ApiError> {
    let addresses = feed_address_list(files_feed(w, id)?.as_ref());
    let others = other_feeds_addresses(w, id)?;
    let unused: Vec<&str> = urls
        .iter()
        .map(String::as_str)
        .filter(|url| !is_in_use(Some(url), &addresses) && !is_in_use(Some(url), &others))
        .collect();
    if unused.is_empty() {
        return Ok(());
    }
    let mut deleted: Vec<(ConnectorId, String)> = w
        .collection
        .draft_operations(id)?
        .into_iter()
        .filter(|op| op.kind == DraftOperationKind::Delete)
        .map(|op| (op.connector_id, op.path))
        .collect();
    for file in w.collection.library_files(id)? {
        for copy in inventory::copies(&w.collection, hosts, &file)? {
            if !copy.url.as_deref().is_some_and(|url| unused.contains(&url)) {
                continue;
            }
            let key = (copy.connector_id, copy.path);
            if deleted.contains(&key) {
                continue;
            }
            w.collection.add_draft_operation(
                id,
                DraftOperationKind::Delete,
                None,
                key.0,
                &key.1,
            )?;
            deleted.push(key);
        }
    }
    Ok(())
}

/// Check that a remote library file can download now: it has a source and
/// it breaks no limit (ADR 0204 items 8 and 10). Gives `false` for a file
/// that is in the library already, which needs no download.
fn check_download(w: &Workspace, hosts: &Hosts, file: &LibraryFile) -> Result<bool, ApiError> {
    if file.local {
        return Ok(false);
    }
    let library = w.library()?;
    if download::source_of(&w.collection, hosts, file)?.is_none() {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "no_source",
            text::message("error-no-source", &[("path", TextValue::Text(&file.path))]),
        ));
    }
    download::check_limits(&w.collection, &library, file.size)?;
    Ok(true)
}

/// Record a download and put it in the queue. `needed` is the result of
/// [`check_download`].
fn start_download(w: &Workspace, file: &LibraryFile, needed: bool) -> Result<(), ApiError> {
    if needed {
        w.collection.queue_download(file.id)?;
        w.downloads.add(file.id, file.feed_id, file.size);
    }
    Ok(())
}

// ---- The download queue (ADR 0204 items 6 to 12) ----

/// The progress of one download, as JSON.
fn download_json(
    file: &LibraryFile,
    state: &str,
    bytes: u64,
    total: Option<u64>,
    message: Option<&str>,
) -> Value {
    json!({
        "file_id": file.id,
        "path": file.path,
        "state": state,
        "bytes": bytes,
        "total": total,
        "message": message,
    })
}

/// Each download of a feed with its progress. Downloads that failed
/// before a restart are in the list too.
pub(crate) async fn list_downloads(State(shared): State<Shared>, Path(id): Path<i64>) -> ApiResult {
    blocking(shared, move |w| {
        require_held_assets(w)?;
        let id = FeedId(id);
        w.collection.feed(id)?;
        let queue = Arc::clone(&w.downloads);
        let mut listed = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for (file_id, entry) in queue.entries() {
            if entry.feed_id != id {
                continue;
            }
            let Ok(file) = w.collection.library_file(LibraryFileId(file_id)) else {
                continue;
            };
            seen.insert(file_id);
            let state = serde_json::to_value(entry.state)
                .ok()
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_default();
            listed.push(download_json(
                &file,
                &state,
                entry.bytes,
                entry.total,
                entry.message.as_deref(),
            ));
        }
        for row in w.collection.downloads()? {
            if row.state != "failed" || seen.contains(&row.library_file_id.0) {
                continue;
            }
            let Ok(file) = w.collection.library_file(row.library_file_id) else {
                continue;
            };
            if file.feed_id == id {
                listed.push(download_json(
                    &file,
                    "failed",
                    0,
                    None,
                    row.message.as_deref(),
                ));
            }
        }
        Ok(Json(json!({ "downloads": listed })))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct StartDownloads {
    #[serde(default)]
    files: Vec<i64>,
    #[serde(default)]
    all: bool,
}

/// Queue the download of some remote files of a feed, or of all of them.
/// A file that is in the library, or in the queue already, does nothing.
/// A file that breaks a limit gives 422 `download_limit`, and then no file
/// goes in the queue (ADR 0204 items 6 and 10).
pub(crate) async fn start_downloads(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<StartDownloads>,
) -> ApiResult {
    let ids = blocking(shared, move |w| {
        require_held_assets(w)?;
        let id = FeedId(id);
        w.collection.feed(id)?;
        let hosts = w.hosts()?;
        let queue = &w.downloads;
        let mut chosen = Vec::new();
        if body.all {
            chosen = w
                .collection
                .library_files(id)?
                .into_iter()
                .filter(|file| !file.local)
                .collect();
        }
        for file in body.files {
            chosen.push(feed_library_file(&w.collection, id, file)?);
        }
        chosen.retain(|file| {
            !file.local
                && queue
                    .get(file.id)
                    .is_none_or(|e| e.state == crate::downloads::State::Failed)
        });
        chosen.sort_by_key(|file| file.id.0);
        chosen.dedup_by_key(|file| file.id);
        for file in &chosen {
            check_download(w, &hosts, file)?;
        }
        let mut ids = Vec::new();
        for file in chosen {
            w.collection.queue_download(file.id)?;
            if queue.add(file.id, file.feed_id, file.size) {
                ids.push(file.id);
            }
        }
        Ok(ids)
    })
    .await?;
    Ok(Json(json!({ "queued": ids })))
}

/// Stop a download and take it out of the queue. The partial file stays,
/// so a later download continues from it (ADR 0204 item 8).
pub(crate) async fn stop_download(
    State(shared): State<Shared>,
    Path((id, file)): Path<(i64, i64)>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        require_held_assets(w)?;
        let file = feed_library_file(&w.collection, FeedId(id), file)?;
        w.collection.remove_download(file.id)?;
        w.downloads.stop_file(w, file.id);
        Ok(())
    })
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---- The folder scan (ADR 0204 items 13 to 15) ----

/// A difference of the folder scan as JSON: the fields of the
/// difference, the title of the feed, and the path of the file.
fn difference_json(w: &Workspace, difference: &folder_scan::Difference) -> Result<Value, ApiError> {
    let mut value =
        serde_json::to_value(difference).map_err(|e| ApiError::internal(e.to_string()))?;
    let feed = w.collection.feed(difference.feed_id)?;
    let title = feed
        .title
        .unwrap_or_else(|| format!("feed {}", difference.feed_id.0));
    if let Some(object) = value.as_object_mut() {
        object.insert("feed_title".to_owned(), json!(title));
        let file = match &difference.kind {
            folder_scan::DifferenceKind::New { .. } => None,
            folder_scan::DifferenceKind::Missing { file }
            | folder_scan::DifferenceKind::Changed { file, .. } => Some(*file),
        };
        if let Some(file) = file {
            let path = w.collection.library_file(file)?.path;
            object.insert("path".to_owned(), json!(path));
        }
    }
    Ok(value)
}

/// Compare each release folder with its records, and give each
/// difference. The scan changes only the stamp of a file whose bytes did
/// not change (ADR 0204 items 13 to 15).
pub(crate) async fn scan_library(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        require_held_assets(w)?;
        let library = w.library()?;
        let found = folder_scan::scan(&w.collection, &library)?;
        let differences = found
            .iter()
            .map(|difference| difference_json(w, difference))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Json(json!({ "differences": differences })))
    })
    .await
}

/// The body of `POST /feeds/{id}/library-changes`: the decision of the
/// user for one difference (ADR 0204 item 15).
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub(crate) enum LibraryChange {
    /// Add a new file to the library, as a file that the feed does not
    /// use.
    Add { path: String },
    /// Forget a missing file.
    Forget { file: i64 },
    /// Download a missing file again.
    Download { file: i64 },
    /// Use the new bytes of a changed file.
    UseNew { file: i64 },
    /// Put the recorded bytes of a changed file back.
    Restore { file: i64 },
}

/// The error for a difference that the scan does not find any more.
fn no_change() -> ApiError {
    ApiError::new(
        StatusCode::CONFLICT,
        "no_change",
        text::message("error-no-change", &[]),
    )
}

/// True when the scan of a feed gives a missing file with this ID.
fn is_missing(found: &[folder_scan::Difference], id: LibraryFileId) -> bool {
    found
        .iter()
        .any(|d| matches!(&d.kind, folder_scan::DifferenceKind::Missing { file } if *file == id))
}

/// Set the length of each enclosure and of each alternate enclosure that
/// gives `url` as its address (ADR 0035 item 16).
fn set_length_at(feed: &mut Feed, url: &str, length: u64) {
    for entry in &mut feed.items {
        let item = &mut entry.value;
        if let Some(enclosure) = item.enclosure.as_mut()
            && enclosure
                .url
                .as_deref()
                .is_some_and(|enclosure_url| media::plain_address(enclosure_url) == url)
        {
            enclosure.length = Some(length.to_string());
        }
        for alternate in &mut item.alternate_enclosures {
            if alternate.value.sources.iter().any(|source| {
                source
                    .value
                    .uri
                    .as_deref()
                    .is_some_and(|uri| media::plain_address(uri) == url)
            }) {
                alternate.value.length = Some(length.to_string());
            }
        }
    }
}

/// Decide a difference of the folder scan for one feed. Each action scans
/// the feed again first, and gives 409 `no_change` when the difference is
/// not there any more. No action writes to a host. The write of the draft
/// does the uploads and the deletions (ADR 0204 item 15, ADR 0035 item
/// 16).
pub(crate) async fn library_changes(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<LibraryChange>,
) -> ApiResult {
    blocking(shared, move |w| {
        require_held_assets(w)?;
        let id = FeedId(id);
        w.collection.feed(id)?;
        let library = w.library()?;
        let found = folder_scan::scan_feed(&w.collection, &library, id)?;
        match body {
            LibraryChange::Add { path } => {
                let exists = found.iter().any(|d| {
                    matches!(&d.kind, folder_scan::DifferenceKind::New { path: p, .. } if p == &path)
                });
                if !exists {
                    return Err(no_change());
                }
                folder_scan::add_new(&w.collection, &library, id, &path)?;
            }
            LibraryChange::Forget { file } => {
                let file = feed_library_file(&w.collection, id, file)?;
                if !is_missing(&found, file.id) {
                    return Err(no_change());
                }
                let hosts = w.hosts()?;
                let known = file.source_url.is_some()
                    || !inventory::copies(&w.collection, &hosts, &file)?.is_empty();
                if known {
                    w.collection.set_library_file_remote(file.id)?;
                } else {
                    w.collection.remove_library_file(file.id)?;
                }
            }
            LibraryChange::Download { file } => {
                let file = feed_library_file(&w.collection, id, file)?;
                if !is_missing(&found, file.id) {
                    return Err(no_change());
                }
                download_again(w, &file)?;
            }
            LibraryChange::Restore { file } => {
                let file = feed_library_file(&w.collection, id, file)?;
                let changed = found.iter().any(|d| {
                    matches!(&d.kind, folder_scan::DifferenceKind::Changed { file: f, .. } if *f == file.id)
                });
                if !changed {
                    return Err(no_change());
                }
                let hosts = w.hosts()?;
                if inventory::copies(&w.collection, &hosts, &file)?.is_empty() {
                    return Err(ApiError::new(
                        StatusCode::CONFLICT,
                        "no_copy",
                        text::message("error-no-copy", &[("path", TextValue::Text(&file.path))]),
                    ));
                }
                download_again(w, &file)?;
            }
            LibraryChange::UseNew { file } => {
                let file = feed_library_file(&w.collection, id, file)?;
                let changed = found.iter().find_map(|d| match &d.kind {
                    folder_scan::DifferenceKind::Changed { file: f, size, sha256 }
                        if *f == file.id =>
                    {
                        Some((*size, sha256.clone()))
                    }
                    _ => None,
                });
                let Some((size, sha256)) = changed else {
                    return Err(no_change());
                };
                use_new_file(w, &library, &file, size, &sha256)?;
            }
        }
        let remaining = folder_scan::scan_feed(&w.collection, &library, id)?;
        let differences = remaining
            .iter()
            .map(|difference| difference_json(w, difference))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Json(json!({ "differences": differences })))
    })
    .await
}

/// Set `local` false for a file and queue its download (ADR 0204 item
/// 15). The checks come first, so a refusal changes nothing.
fn download_again(w: &Workspace, file: &LibraryFile) -> Result<(), ApiError> {
    let hosts = w.hosts()?;
    let mut remote = file.clone();
    remote.local = false;
    check_download(w, &hosts, &remote)?;
    w.collection.set_library_file_remote(file.id)?;
    start_download(w, &remote, true)
}

/// Record the new bytes of a changed file. Each address of a copy of the
/// bytes from before that the draft uses changes to the new planned
/// address, with the new length. Each such copy gets a deletion in the
/// draft (ADR 0204 item 15, ADR 0035 item 16).
fn use_new_file(
    w: &Workspace,
    library: &Library,
    file: &LibraryFile,
    size: u64,
    sha256: &str,
) -> Result<(), ApiError> {
    let id = file.feed_id;
    let hosts = w.hosts()?;
    let feed_row = w.collection.feed(id)?;
    let addresses = feed_address_list(files_feed(w, id)?.as_ref());
    let referred: Vec<inventory::Copy> = inventory::copies(&w.collection, &hosts, file)?
        .into_iter()
        .filter(|copy| is_in_use(copy.url.as_deref(), &addresses))
        .collect();

    // Find the new planned address before any change, so a refusal
    // changes nothing.
    let mut updated = file.clone();
    updated.size = size;
    updated.sha256 = Some(sha256.to_owned());
    let planned = inventory::planned_path(&w.collection, &hosts, &feed_row, &updated)?;
    let to_url = if referred.is_empty() {
        None
    } else {
        writer(w, id)?;
        // The copies in use have public addresses, which a placeholder would
        // replace. The route refuses that (ADR 0122 item 12).
        Some(
            planned
                .url
                .clone()
                .filter(|url| !inventory::is_placeholder_address(url))
                .ok_or_else(|| {
                    ApiError::new(
                        StatusCode::UNPROCESSABLE_ENTITY,
                        "no_public_address",
                        "the file host gives no public address for this file",
                    )
                })?,
        )
    };

    let folder = feed_row.folder.as_deref().unwrap_or_default();
    let stamp = library::file_stamp(&library.path(folder, &file.path));
    if let Some(to_url) = to_url {
        if w.collection.draft(id)?.is_none() {
            let made = writer(w, id)?;
            pipeline::start_draft(&w.collection, made.as_ref(), id)?;
        }
        pipeline::edit_draft(&w.collection, id, |feed| {
            for copy in &referred {
                if let Some(from) = copy.url.as_deref() {
                    reference_feed(feed, from, &to_url);
                }
            }
            set_length_at(feed, &to_url, size);
        })?;
        for copy in &referred {
            let same = copy.connector_id == planned.connector_id && copy.path == planned.path;
            if !same {
                w.collection.add_draft_operation(
                    id,
                    DraftOperationKind::Delete,
                    None,
                    copy.connector_id,
                    &copy.path,
                )?;
            }
        }
    }
    w.collection
        .set_library_file_local(file.id, size, sha256, stamp.as_deref())?;
    Ok(())
}

/// Remove one draft operation of a release, for example to take back a
/// copy or a deletion before the write (ADR 0036 item 12).
pub(crate) async fn remove_operation(
    State(shared): State<Shared>,
    Path((id, op)): Path<(i64, i64)>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        let id = FeedId(id);
        writer(w, id)?;
        if !studio_core::file_address::undo_operation(
            &w.collection,
            &w.hosts()?,
            &w.library()?,
            id,
            DraftOperationId(op),
        )? {
            w.collection
                .remove_draft_operation(id, DraftOperationId(op))?;
        }
        if w.collection.draft_operations(id)?.is_empty() {
            w.collection.restore_files_connector(id)?;
        }
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

/// List a host, and keep the inventory in step with it (ADR 0036 item 6).
pub(crate) async fn scan_host(State(shared): State<Shared>, Path(id): Path<i64>) -> ApiResult {
    blocking(shared, move |w| {
        let hosts = w.hosts()?;
        to_json(inventory::scan(&w.collection, &hosts, ConnectorId(id))?)
    })
    .await
}

/// The ID of a library file, in the query of the route that removes it.
#[derive(Deserialize)]
pub(crate) struct LibraryFileQuery {
    file: i64,
}

/// Removes its file when it goes out of scope. An upload keeps no
/// temporary file after its result, also after an error (ADR 0026 item 5,
/// ADR 0032 item 10, ADR 0033 item 1).
pub(crate) struct TempFile(pub(crate) PathBuf);

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
/// The file name of an upload: the last part of the name that the browser
/// gives. A file goes only into the folder of its release, so a name with a
/// folder part loses that part. An empty name, `.` and `..` give 422
/// `invalid_name`.
pub(crate) fn upload_file_name(name: &str) -> Result<String, ApiError> {
    let last = name.rsplit(['/', '\\']).next().unwrap_or_default().trim();
    if last.is_empty() || last == "." || last == ".." || last.chars().any(char::is_control) {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_name",
            text::message("error-file-name", &[]),
        ));
    }
    Ok(last.to_owned())
}

/// Import a finished upload file into the release folder of a feed (ADR
/// 0026, ADR 0032 items 1 to 5 and 10, ADR 0033 items 1 to 7, ADR 0036
/// items 5 and 9). The file at `temp_path` is in `incoming/` of the data
/// folder. This function removes it, and each file that the import makes
/// next to it, also after an error (ADR 0026 item 5).
///
/// The import runs on a blocking thread with no lock of the workspace,
/// because an MP3 encode takes some seconds and another request must not
/// wait for it (ADR 0033 item 1). The import into the library then runs in
/// `blocking`, with the workspace locked.
#[expect(clippy::too_many_arguments)]
pub(crate) async fn import_file(
    shared: Shared,
    id: i64,
    temp_path: PathBuf,
    file_name: String,
    replace: bool,
    restore: Option<String>,
    replaces: Option<String>,
    place: Option<media::ImportPlace>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    // The guard removes the temporary file at the end of this function,
    // also after an error of the import or the collection.
    let guard = TempFile(temp_path.clone());
    // A feed with no host has no host for its files (ADR 0067 item 7). The
    // check comes before the encode, so that Studio does no work for a
    // refused file.
    blocking(shared.clone(), move |w| {
        if w.collection.feed(FeedId(id))?.connector_id.is_none() {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "read_only",
                "choose a file host for this feed first, in Review",
            ));
        }
        Ok(())
    })
    .await?;
    let import_path = temp_path.clone();
    let imported =
        blocking_unlocked(move || media::import(&import_path, &file_name).map_err(ApiError::from))
            .await?;

    // A WAV import or a FLAC import makes a new MP3 file, and a WAV
    // import also makes a new FLAC file, next to the temporary file.
    // Remove each new file at the end of this function too, also after an
    // error (ADR 0032 item 2, ADR 0033 items 1 and 3).
    let _mp3_guard =
        (imported.path.as_path() != temp_path).then(|| TempFile(imported.path.clone()));
    let _lossless_guard = imported
        .lossless
        .as_ref()
        .filter(|file| file.path.as_path() != temp_path)
        .map(|file| TempFile(file.path.clone()));

    blocking(shared, move |w| {
        let _guard = guard;
        import_upload(
            w,
            FeedId(id),
            imported,
            replace,
            restore.as_deref(),
            replaces.as_deref(),
            place.as_ref(),
        )
    })
    .await
}

/// ADR 0105 item 10: "Add the File Again" must give the removed file.
fn check_restore(
    w: &Workspace,
    id: FeedId,
    path: &str,
    imported: &mut media::Imported,
) -> Result<(), ApiError> {
    let stem = std::path::Path::new(path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .ok_or_else(|| ApiError::internal("The removed file has no name."))?;
    imported.file_name = copy_asset_name(&imported.file_name, &imported.media_type, stem);
    if let Some(file) = imported.lossless.as_mut() {
        file.file_name = copy_asset_name(&file.file_name, &file.media_type, stem);
        if std::path::Path::new(path)
            .extension()
            .is_some_and(|extension| {
                extension
                    .to_str()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("flac"))
            })
        {
            path.clone_into(&mut file.file_name);
        } else {
            path.clone_into(&mut imported.file_name);
        }
    } else {
        path.clone_into(&mut imported.file_name);
    }
    let mut files = vec![(imported.file_name.as_str(), imported.path.as_path())];
    if let Some(lossless) = imported.lossless.as_ref() {
        files.push((lossless.file_name.as_str(), lossless.path.as_path()));
    }
    Ok(pipeline::check_restore(&w.collection, id, path, &files)?)
}

/// The blocking steps of an upload, with the workspace locked: the import
/// of the MP3 file and of the FLAC file into the library (ADR 0026, ADR
/// 0032 items 1 to 5 and 10, ADR 0033 items 1 to 7, ADR 0034, ADR 0036
/// items 5, 9 and 10, ADR 0122 items 3 and 12). With `replace`, a different
/// file at the same name gets the hash name (ADR 0040 item 3).
fn import_upload(
    w: &mut Workspace,
    id: FeedId,
    mut imported: media::Imported,
    replace: bool,
    restore: Option<&str>,
    replaces: Option<&str>,
    place: Option<&media::ImportPlace>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    // A folder with no public address gets a placeholder address for each
    // file (ADR 0122 item 12), so the import needs no public address.
    writer(w, id)?;
    let row = w.collection.feed(id)?;
    let hosts = w.hosts()?;
    let library = w.library()?;
    give_release_folder(w, id, &row)?;

    if let Some(path) = restore {
        check_restore(w, id, path, &mut imported)?;
    } else if let Some(place) = place
        && (!replace || replaces.is_none())
    {
        pipeline::name_import(&w.collection, &library, id, &mut imported, place)?;
    }
    let import = |source: &std::path::Path, name: &str, media_type: &str| {
        if replace {
            pipeline::import_replacement_into_library(
                &w.collection,
                &library,
                &hosts,
                id,
                source,
                name,
                media_type,
                replaces,
            )
        } else {
            pipeline::import_into_library(
                &w.collection,
                &library,
                &hosts,
                id,
                source,
                name,
                media_type,
                replaces,
            )
        }
    };
    let main_before = library_file_at(w, id, &imported.file_name)?;
    let main = import(&imported.path, &imported.file_name, &imported.media_type)?;

    let lossless = match imported.lossless.as_ref() {
        Some(file) => {
            match import(&file.path, &file.file_name, &file.media_type) {
                Ok(imported_lossless) => Some(json!({
                    "path": imported_lossless.planned.path,
                    "url": imported_lossless.planned.url,
                    "size": file.size,
                    "media_type": file.media_type,
                    "file_name": file.file_name,
                    "on_host": imported_lossless.planned.on_host,
                    "library_file_id": imported_lossless.library_file_id.0,
                })),
                Err(error) => {
                    // The FLAC file did not go in. The route adds no new
                    // library file when one of the two fails, so a fresh
                    // MP3 row goes out too (ADR 0033 item 3). A row that
                    // was there already, from an earlier import, stays.
                    if main_before.is_none() {
                        undo_library_file(w, &library, main.library_file_id)?;
                    }
                    return Err(error.into());
                }
            }
        }
        None => None,
    };

    let (kind, title, track_number, duration) = match imported.kind {
        media::ImportedKind::Audio {
            title,
            track_number,
            duration,
        } => ("audio", title, track_number, duration),
        media::ImportedKind::Image => ("image", None, None, None),
        media::ImportedKind::Lyrics => ("lyrics", None, None, None),
    };
    // The core makes the alternative enclosures of a lossless file
    // (ADR 0065 item 10).
    // A file with no address gives no alternative enclosures.
    let alternate_enclosures = match (imported.lossless.as_ref(), &main.planned.url) {
        (Some(file), Some(mp3_url)) => {
            let flac_url = lossless.as_ref().and_then(|facts| facts["url"].as_str());
            flac_url
                .map(|flac_url| {
                    studio_core::feed::lossless_pair(mp3_url, imported.size, flac_url, file.size)
                })
                .unwrap_or_default()
        }
        _ => Vec::new(),
    };
    Ok((
        StatusCode::CREATED,
        to_json(json!({
            "path": main.planned.path,
            "url": main.planned.url,
            "size": imported.size,
            "media_type": imported.media_type,
            "kind": kind,
            "title": title,
            "track_number": track_number,
            "duration": duration,
            "converted_from_wav": imported.converted_from_wav,
            "file_name": imported.file_name,
            "on_host": main.planned.on_host,
            "library_file_id": main.library_file_id.0,
            "lossless": lossless,
            "alternate_enclosures": alternate_enclosures,
        }))?,
    ))
}

/// The library file of this feed at `file_name` already, before an
/// import. [`import_upload`] uses this to know whether the import made a
/// fresh row, or reused one that was there already (ADR 0036 item 5).
fn library_file_at(
    w: &Workspace,
    id: FeedId,
    file_name: &str,
) -> Result<Option<LibraryFileId>, ApiError> {
    Ok(w.collection
        .library_files(id)?
        .into_iter()
        .find(|file| file.path == file_name)
        .map(|file| file.id))
}

/// Give a feed its release folder in the library, when it has none yet
/// (ADR 0036 items 1, 2 and 4). A feed with a folder already keeps it.
fn give_release_folder(w: &mut Workspace, id: FeedId, row: &FeedRow) -> Result<(), ApiError> {
    if row.folder.is_some() {
        return Ok(());
    }
    let folder = release_default_folder(w, id)?;
    w.collection.set_feed_folder(id, &folder)?;
    Ok(())
}

/// Remove a library file row that an import added in this request, with
/// its bytes in the release folder (ADR 0033 item 3).
fn undo_library_file(
    w: &mut Workspace,
    library: &Library,
    file_id: LibraryFileId,
) -> Result<(), ApiError> {
    let file = w.collection.library_file(file_id)?;
    if let Some(folder) = w.collection.feed(file.feed_id)?.folder.as_deref() {
        library
            .remove_file(folder, &file.path)
            .map_err(|e| ApiError::internal(e.to_string()))?;
    }
    w.collection.remove_library_file(file_id)?;
    Ok(())
}

/// Remove a library file of a feed, with its bytes in the release folder
/// (ADR 0036 items 4, 5 and 11). Gives 409 `file_in_use` when the draft
/// refers to the file, so Studio removes no file that a track or an
/// image still uses.
pub(crate) async fn delete_pending_file(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Query(query): Query<LibraryFileQuery>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        let id = FeedId(id);
        let file_id = LibraryFileId(query.file);
        let file = w.collection.library_file(file_id)?;
        if file.feed_id != id {
            return Err(ApiError::new(
                StatusCode::NOT_FOUND,
                "not_found",
                format!("library file {} is not a file of feed {}", query.file, id.0),
            ));
        }
        let hosts = w.hosts()?;
        if pipeline::library_file_in_use(&w.collection, &hosts, &file)? {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "file_in_use",
                text::message("error-file-in-draft", &[]),
            ));
        }
        let library = w.library()?;
        if let Some(folder) = w.collection.feed(id)?.folder.as_deref() {
            library
                .remove_file(folder, &file.path)
                .map_err(|e| ApiError::internal(e.to_string()))?;
        }
        w.collection.remove_library_file(file_id)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct Media {
    url: String,
}

/// The size and the media type of an audio file, from its host
/// (ADR 0023 item 5). Studio does not read the file.
pub(crate) async fn media_facts(
    State(shared): State<Shared>,
    Json(body): Json<Media>,
) -> ApiResult {
    // The read uses the address with no OP3 prefix, so that it is not a
    // download for OP3 (ADR 0076 item 3).
    blocking(shared, move |w| {
        to_json(w.web.media_facts(&media::plain_address(&body.url))?)
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct ImageQuery {
    file: i64,
}

/// The image of a library file that the server holds (ADR 0109 item 5). The
/// UI cannot put the access token on an `<img>` request, so it gets a held
/// image through this route. An image on a host loads from the host, so the
/// route reads no address.
pub(crate) async fn get_image(
    State(shared): State<Shared>,
    Query(query): Query<ImageQuery>,
) -> Result<Response, ApiError> {
    let (path, media_type) = blocking(shared, move |w| {
        let file = w.collection.library_file(LibraryFileId(query.file))?;
        if !file.local || !file.media_type.starts_with("image/") {
            return Err(ApiError::new(
                StatusCode::NOT_FOUND,
                "file_not_held",
                format!("{} is not an image that this server holds", file.path),
            ));
        }
        let folder = w.collection.feed(file.feed_id)?.folder.ok_or_else(|| {
            ApiError::internal(format!("feed {} has no release folder", file.feed_id.0))
        })?;
        Ok((w.library()?.path(&folder, &file.path), file.media_type))
    })
    .await?;
    let bytes = tokio::fs::read(path)
        .await
        .map_err(|e| ApiError::internal(format!("the image file: {e}")))?;
    Ok((
        [
            (header::CONTENT_TYPE, media_type),
            (header::CACHE_CONTROL, "no-store".to_owned()),
        ],
        bytes,
    )
        .into_response())
}

/// The library files that the server holds and that no host has yet, with
/// their planned address (ADR 0109 item 5). The UI loads such a file through
/// Studio, and each other `https` address from its host.
pub(crate) async fn held_files(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        let library_ready = w.library().is_ok();
        let mut held = Vec::new();
        if library_ready && let Ok(hosts) = w.hosts() {
            for feed in w.collection.feeds()? {
                if feed.folder.is_none() {
                    continue;
                }
                let mut placement = inventory::ReleasePlanner::new(&w.collection, &hosts, &feed)?;
                for file in w.collection.library_files(feed.id)? {
                    if !file.local {
                        continue;
                    }
                    let Ok(planned) = placement.plan(&file) else {
                        continue;
                    };
                    // The player has no other source for a file with a placeholder
                    // address (ADR 0372 item 50).
                    let Some(url) = planned.url else {
                        continue;
                    };
                    if !planned.on_host || inventory::is_placeholder_address(&url) {
                        held.push(json!({
                            "file": file.id.0,
                            "url": url,
                            "media_type": file.media_type,
                        }));
                    }
                }
            }
        }
        Ok(Json(json!({ "files": held })))
    })
    .await
}

// ---- Recipients (ADR 0207) ----

/// The key of a recipient as a tuple, with empty text for a missing custom
/// key or custom value.
type KeyParts = (String, String, String);
type RecipientFeedSets = HashMap<KeyParts, std::collections::HashSet<FeedId>>;
type RecipientListInputs = (
    Vec<studio_core::collection::KnownRecipient>,
    RecipientFeedSets,
    std::collections::HashSet<KeyParts>,
);

fn key_parts(key: &RecipientKey) -> KeyParts {
    let (address, custom_key, custom_value) = key.parts();
    (
        address.to_owned(),
        custom_key.to_owned(),
        custom_value.to_owned(),
    )
}

/// The stored keysend lookups, by lowercase address.
fn keysend_map(w: &Workspace) -> Result<HashMap<String, Lookup>, ApiError> {
    Ok(w.collection
        .keysend_lookups()?
        .into_iter()
        .map(|lookup| (lookup.address.clone(), lookup))
        .collect())
}

/// Each recipient that Studio knows: from a feed of the collection, or
/// from a save by the user. The list has one entry for each wallet
/// (ADR 0207 items 34 to 36).
pub(crate) async fn list_recipients(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        let (known, mut feed_sets, fee_identities) = recipient_list_inputs(w)?;
        let lookups = keysend_map(w)?;
        to_json(group_wallets(
            known,
            &mut feed_sets,
            &fee_identities,
            &lookups,
        ))
    })
    .await
}

/// Build the recipient data shared by the list and lookup routes.
fn recipient_list_inputs(w: &Workspace) -> Result<RecipientListInputs, ApiError> {
    let mut known = w.collection.known_recipients()?;
    // The count of feeds comes from the model of each feed, as in
    // `recipient_uses`. A recipient that only a draft has is added.
    let mut counts: HashMap<KeyParts, UsedRecipient> = HashMap::new();
    // An identity that is a fee in one or more feed models. The People
    // page marks it (the mockups of ADR 0203).
    let mut fee_identities: std::collections::HashSet<KeyParts> = std::collections::HashSet::new();
    for (row, feed) in feed_models(w)? {
        for recipient in change_set::recipient_places(&feed).all() {
            let Some(address) = recipient.address.as_deref().filter(|a| !a.is_empty()) else {
                continue;
            };
            let identity = (
                address.to_owned(),
                recipient.custom_key.clone().unwrap_or_default(),
                recipient.custom_value.clone().unwrap_or_default(),
            );
            if change_set::is_fee(recipient) {
                fee_identities.insert(identity.clone());
            }
            let used = counts.entry(identity).or_insert_with(|| UsedRecipient {
                name: recipient.name.clone(),
                recipient_type: recipient.recipient_type.clone(),
                feeds: std::collections::HashSet::new(),
            });
            used.feeds.insert(row.id);
        }
    }
    let feed_sets: HashMap<KeyParts, std::collections::HashSet<FeedId>> = counts
        .iter()
        .map(|(identity, used)| (identity.clone(), used.feeds.clone()))
        .collect();
    for entry in &mut known {
        let identity = (
            entry.address.clone(),
            entry.custom_key.clone().unwrap_or_default(),
            entry.custom_value.clone().unwrap_or_default(),
        );
        entry.feeds = counts.remove(&identity).map_or(0, |used| used.feeds.len());
    }
    for ((address, custom_key, custom_value), used) in counts {
        known.push(studio_core::collection::KnownRecipient {
            name: used.name,
            recipient_type: used.recipient_type,
            address,
            custom_key: Some(custom_key).filter(|k| !k.is_empty()),
            custom_value: Some(custom_value).filter(|v| !v.is_empty()),
            feeds: used.feeds.len(),
            saved_id: None,
        });
    }
    Ok((known, feed_sets, fee_identities))
}

/// Request the due Lightning address lookups without holding the workspace lock.
pub(crate) async fn lookup_recipients(State(shared): State<Shared>) -> ApiResult {
    let (scheme, web, due) = blocking(shared.clone(), |w| {
        let Some(scheme) = w.keysend_scheme else {
            return Ok((None, None, Vec::new()));
        };
        let (known, _, _) = recipient_list_inputs(w)?;
        let addresses: Vec<String> = known.into_iter().map(|entry| entry.address).collect();
        let due = keysend::due_addresses(&w.collection, scheme, &addresses, now_seconds())?;
        Ok((Some(scheme.to_owned()), Some(w.web.clone()), due))
    })
    .await?;
    let (Some(scheme), Some(web), due) = (scheme, web, due) else {
        return to_json(json!({"checked": 0}));
    };
    if due.is_empty() {
        return to_json(json!({"checked": 0}));
    }
    let checked = due.len();
    let results =
        blocking_unlocked(move || Ok(keysend::request_lookups(&web, &scheme, &due))).await?;
    blocking(shared, move |w| {
        keysend::store_lookups(&w.collection, results, now_seconds())?;
        to_json(json!({"checked": checked}))
    })
    .await
}

/// Group the recipients by wallet (ADR 0207 items 35 and 36). The list is by
/// name, then by address.
fn group_wallets(
    known: Vec<studio_core::collection::KnownRecipient>,
    feed_sets: &mut HashMap<KeyParts, std::collections::HashSet<FeedId>>,
    fee_identities: &std::collections::HashSet<KeyParts>,
    lookups: &HashMap<String, Lookup>,
) -> Vec<Value> {
    let mut groups: HashMap<
        KeyParts,
        (RecipientKey, Vec<studio_core::collection::KnownRecipient>),
    > = HashMap::new();
    for entry in known {
        let key = RecipientKey {
            address: entry.address.clone(),
            custom_key: entry.custom_key.clone(),
            custom_value: entry.custom_value.clone(),
        };
        let wallet = keysend::wallet_key(&key, lookups);
        groups
            .entry(key_parts(&wallet))
            .or_insert_with(|| (wallet, Vec::new()))
            .1
            .push(entry);
    }
    let mut wallets: Vec<((String, String), KeyParts, Value)> = Vec::new();
    for (parts, (wallet, mut members)) in groups {
        // The key first, then A to Z by address.
        members.sort_by(|a, b| {
            let is_key = |m: &studio_core::collection::KnownRecipient| {
                (
                    m.address.clone(),
                    m.custom_key.clone().unwrap_or_default(),
                    m.custom_value.clone().unwrap_or_default(),
                ) == parts
            };
            is_key(b)
                .cmp(&is_key(a))
                .then_with(|| a.address.cmp(&b.address))
        });
        let mut feeds = std::collections::HashSet::new();
        for member in &members {
            let identity = (
                member.address.clone(),
                member.custom_key.clone().unwrap_or_default(),
                member.custom_value.clone().unwrap_or_default(),
            );
            if let Some(set) = feed_sets.get(&identity) {
                feeds.extend(set.iter().copied());
            }
        }
        let first = |pick: fn(&studio_core::collection::KnownRecipient) -> Option<String>| {
            members.iter().find_map(pick)
        };
        let name = first(|m| m.name.clone().filter(|n| !n.is_empty()));
        let recipient_type = first(|m| m.recipient_type.clone().filter(|t| !t.is_empty()));
        let saved_id = members.iter().find_map(|m| m.saved_id);
        let fee_of = |m: &studio_core::collection::KnownRecipient| {
            fee_identities.contains(&(
                m.address.clone(),
                m.custom_key.clone().unwrap_or_default(),
                m.custom_value.clone().unwrap_or_default(),
            ))
        };
        let fee = members.iter().any(fee_of);
        let addresses: Vec<Value> = members
            .iter()
            .map(|m| {
                json!({
                    "address": m.address,
                    "custom_key": m.custom_key,
                    "custom_value": m.custom_value,
                    "recipient_type": m.recipient_type,
                    "name": m.name,
                    "feeds": m.feeds,
                    "fee": fee_of(m),
                    "saved_id": m.saved_id,
                    "lookup": lookups
                        .get(&m.address.trim().to_lowercase())
                        .map(|l| l.status.as_str()),
                    "node_closed": m.recipient_type.as_deref() == Some("node") && keysend::node_closed(&m.address),
                    "provider": if m.recipient_type.as_deref() == Some("node") {
                        keysend::provider_of(&m.address, lookups)
                    } else {
                        None
                    },
                })
            })
            .collect();
        let sort_name = name_order(name.as_deref().unwrap_or_default());
        wallets.push((
            sort_name,
            // The full identity gives two wallets with one name one sequence.
            parts,
            json!({
                "name": name,
                "recipient_type": recipient_type,
                "address": wallet.address,
                "custom_key": wallet.custom_key,
                "custom_value": wallet.custom_value,
                "feeds": feeds.len(),
                "fee": fee,
                "saved_id": saved_id,
                "addresses": addresses,
            }),
        ));
    }
    wallets.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    wallets.into_iter().map(|(_, _, value)| value).collect()
}

/// The key that sorts a wallet by its name: the order key of the core, then
/// the lowercase name (musicindex ADR 0053 R-LIST-12 item 1).
fn name_order(name: &str) -> (String, String) {
    (
        studio_core::people::name_order_key(name),
        name.to_lowercase(),
    )
}

/// The time of the computer in seconds, for the keysend lookups.
pub(crate) fn now_seconds() -> i64 {
    i64::try_from(unix_now()).unwrap_or(i64::MAX)
}

/// A recipient that a feed model has, with the feeds that use it.
struct UsedRecipient {
    name: Option<String>,
    recipient_type: Option<String>,
    feeds: std::collections::HashSet<FeedId>,
}

/// The feeds of the collection with their models: the draft, or else the
/// library copy. A feed with no model is not in the list (ADR 0207 item 9).
fn feed_models(w: &Workspace) -> Result<Vec<(studio_core::collection::FeedRow, Feed)>, ApiError> {
    let mut models = Vec::new();
    for row in w.collection.feeds()? {
        if let Some(feed) = files_feed(w, row.id).ok().flatten() {
            models.push((row, feed));
        }
    }
    Ok(models)
}

/// Save a recipient as a person, in the field names of the UI model (ADR
/// 0027 item 5, ADR 0203). Studio does not keep the split and the fee of a
/// saved recipient.
pub(crate) async fn save_recipient(
    State(shared): State<Shared>,
    Json(body): Json<Recipient>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        let id = people::save_recipient(&w.collection, &body)?;
        Ok((StatusCode::CREATED, Json(json!({ "id": id.0 }))))
    })
    .await
}

/// Remove the person with the ID `id`. A recipient that a feed of the
/// collection has stays in the list.
pub(crate) async fn remove_saved_recipient(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        people::remove_person(&w.collection, people::PersonId(id))?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

// ---- Change sets (ADR 0207) ----

/// The feeds that use a recipient: the channel, the tracks and the live
/// items. A recipient of a value time split does not count (ADR 0207
/// item 10).
pub(crate) async fn recipient_uses(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Json(key): Json<RecipientKey>,
) -> ApiResult {
    blocking(shared, move |w| {
        let (key, members) = keysend::wallet_of(&key, &keysend_map(w)?);
        let wallet = Wallet { key, members };
        let mut rows = Vec::new();
        for (row, feed) in feed_models(w)? {
            if let Some(uses) = change_set::wallet_feed_use(&feed, &wallet) {
                rows.push(json!({
                    "feed_id": row.id.0,
                    "title": feed.title.clone().or(row.title.clone()),
                    "medium": row.medium,
                    "feed_type": uses.feed_type,
                    "role_kind": role_kind_json(&row, language),
                    "channel": uses.channel,
                    "items": uses.items,
                    "live_items": uses.live_items,
                    "node": uses.node,
                    "writable": row.connector_id.is_some(),
                }));
            }
        }
        Ok(Json(json!({ "recipient": wallet.key, "feeds": rows })))
    })
    .await
}

/// The feeds of the level of a publisher feed: the feed, each feed below
/// it and the releases of these feeds (ADR 0207 item 16). A feed that is
/// not a publisher feed gives 422 `not_publisher`.
pub(crate) async fn feed_level(State(shared): State<Shared>, Path(id): Path<i64>) -> ApiResult {
    blocking(shared, move |w| {
        let id = FeedId(id);
        if w.collection.feed(id)?.medium.as_deref() != Some("publisher") {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "not_publisher",
                text::message("error-not-publisher", &[]),
            ));
        }
        let mut feeds = Vec::new();
        for row in w.collection.feeds()? {
            let model = files_feed(w, row.id).ok().flatten();
            feeds.push((row, model));
        }
        let kept = w.collection.kept_levels()?;
        let catalogs: std::collections::HashMap<FeedId, publisher::Catalog> = feeds
            .iter()
            .map(|(row, _)| row.id)
            .zip(publisher::catalogs_with_kept(&feeds, &kept))
            .collect();
        let ids: Vec<i64> = change_set::level_feeds(&catalogs, id)
            .into_iter()
            .map(|feed| feed.0)
            .collect();
        Ok(Json(json!({ "feed_ids": ids })))
    })
    .await
}

/// Why Studio cannot write a changed feed now (ADR 0207 item 29).
fn change_blocked(w: &Workspace, id: FeedId) -> Option<&'static str> {
    let row = w.collection.feed(id).ok()?;
    let Some(connector_id) = row.connector_id else {
        return Some("read_only_no_host");
    };
    let connector = w.collection.connector(connector_id).ok()?;
    (connector.secret_ref.is_some() && w.vault.is_none()).then_some("vault_locked")
}

// The place of each feed in music words, from the core (ADR 0254 item 36).
// A page that is only a publisher has no place.
fn catalog_places(
    feeds: &[(FeedRow, Option<Feed>)],
    kept: &[(FeedId, FeedId)],
    language: Language,
) -> Vec<Option<String>> {
    feeds
        .iter()
        .map(|(row, _)| {
            publisher::has_catalog_place(row)
                .then(|| publisher::catalog_place(feeds, kept, row.id, language))
        })
        .collect()
}

// Add the saved and current places to Catalog Review (ADR 0254 item 36).
fn catalog_review_json(
    w: &Workspace,
    set: &change_set::ChangeSet,
    language: Language,
) -> Result<Value, ApiError> {
    let mut value = change_set_json(w, set, language);
    if !matches!(set.operation, RecipientOperation::Catalog) {
        return Ok(value);
    }
    let after: Vec<_> = w
        .collection
        .feeds()?
        .into_iter()
        .map(|row| {
            let model = files_feed(w, row.id)?;
            Ok((row, model))
        })
        .collect::<Result<_, ApiError>>()?;
    let mut before = after.clone();
    let library = w.library().ok();
    for saved in w.collection.change_set_feed_rows(set.id)? {
        if let Some((row, model)) = before.iter_mut().find(|(row, _)| row.id == saved.feed_id) {
            *model = if let Some(draft) = saved.before {
                let document = studio_core::xml::Document::parse_bytes(&draft.draft_xml)
                    .map_err(|error| ApiError::internal(error.to_string()))?;
                Some(Feed::read(&document).map_err(|error| ApiError::internal(error.to_string()))?)
            } else {
                pipeline::written_copy(&w.collection, library.as_ref(), row)
            };
        }
    }
    let after_kept = w.collection.kept_levels()?;
    let mut before_kept = after_kept.clone();
    for (upper, lower, present) in w.collection.change_set_kept_levels(set.id)? {
        before_kept.retain(|pair| *pair != (upper, lower));
        if present {
            before_kept.push((upper, lower));
        }
    }
    let now = catalog_places(&before, &before_kept, language);
    let after_places = catalog_places(&after, &after_kept, language);
    let before_parts: Vec<_> = before
        .iter()
        .map(|(row, _)| publisher::catalog_place_parts(&before, &before_kept, row.id, language))
        .collect();
    let after_parts: Vec<_> = after
        .iter()
        .map(|(row, _)| publisher::catalog_place_parts(&after, &after_kept, row.id, language))
        .collect();
    let changes: Vec<_> = after
        .iter()
        .enumerate()
        .filter_map(|(index, (row, model))| {
            let has_place = publisher::has_catalog_place(row);
            let place_changes = if has_place {
                before_parts[index].changes_to(&after_parts[index])
            } else {
                Vec::new()
            };
            if place_changes.is_empty()
                && (has_place || !set.feeds.iter().any(|feed| feed.feed_id == row.id))
            {
                return None;
            }
            let medium = medium_shown(row, model.as_ref());
            let kind_shown = row_kind_shown(row, medium, model.as_ref().map(|feed| feed.items.len()));
            Some(json!({
                "feed_id": row.id.0,
                "title": model.as_ref().and_then(|feed| feed.title.clone()).or_else(|| row.title.clone()),
                "medium": medium,
                "kind_shown": kind_shown,
                "publisher_roles": row.publisher_roles,
                "role_kind": role_kind_json(row, language),
                "now": now[index],
                "after": after_places[index],
                "place_changes": place_changes,
                "artist_page_id": publisher::artist_page(&after, &after_kept, row.id).map(|id| id.0),
            }))
        })
        .collect();
    value["catalog_changes"] = json!(changes);
    Ok(value)
}

/// The operation of a change set. A move keeps the stored names of its file
/// hosts, and the default name of a temporary area shows as a text.
fn shown_operation(
    w: &Workspace,
    operation: &RecipientOperation,
    language: Language,
) -> RecipientOperation {
    let mut shown = operation.clone();
    if let RecipientOperation::MoveReleases {
        from,
        from_name,
        to,
        to_name,
        ..
    } = &mut shown
    {
        for (id, name) in [(*from, from_name), (*to, to_name)] {
            // A deleted file host has no row. Only an area has this name
            // without a decision of the user.
            let is_area = w
                .collection
                .connector(ConnectorId(id))
                .map_or(true, |row| row.kind == connector::TEMPORARY_KIND);
            if is_area {
                *name = DefaultName::TemporaryArea.shown(name, language);
            }
        }
    }
    shown
}

/// The JSON of a change set: the operation, the recipient and each feed
/// with its outcome. `blocked` is the cause why Studio cannot write a
/// changed feed now, or null.
pub(crate) fn change_set_json(
    w: &Workspace,
    set: &change_set::ChangeSet,
    language: Language,
) -> Value {
    let new_person_feed = match &set.operation {
        RecipientOperation::LinkPersonFeed { target, .. } if target.new => target.feed_id,
        _ => None,
    };
    let rows: HashMap<_, _> = set
        .feeds
        .iter()
        .filter_map(|feed| {
            w.collection
                .feed(feed.feed_id)
                .ok()
                .map(|row| (feed.feed_id, row))
        })
        .collect();
    let plan = set.write_plan(|id| rows.get(&id).and_then(|row| row.medium.as_deref()));
    let feeds: Vec<Value> = set
        .feeds
        .iter()
        .map(|feed| {
            let row = rows.get(&feed.feed_id);
            let blocked = if feed.outcome.is_changed() && feed.written_at.is_none() {
                change_blocked(w, feed.feed_id)
            } else {
                None
            };
            let mut value = json!({
                "feed_id": feed.feed_id.0,
                "title": row.and_then(|r| r.title.clone()),
                "medium": row.and_then(|r| feed_medium_shown(w, r)),
                "outcome": feed.outcome,
                "had_draft": feed.had_draft,
                "written_at": feed.written_at,
                "reopened": feed.reopened,
                "blocked": blocked,
                "requires": plan.requires.get(&feed.feed_id).map_or(&[][..], Vec::as_slice),
                "follows": plan.follows.get(&feed.feed_id).map_or(&[][..], Vec::as_slice),
                "index_warning": feed_index_warning(w, feed.feed_id).ok().flatten(),
            });
            if new_person_feed == Some(feed.feed_id) {
                value["new_person_feed"] = json!(true);
            }
            value
        })
        .collect();
    json!({
        "id": set.id,
        "made_at": set.made_at,
        "recipient": set.recipient,
        "operation": shown_operation(w, &set.operation, language),
        "person_id": set.person.map(|p| p.0),
        "open": set.is_open(),
        "catalog_steps": set.catalog_steps.len(),
        "catalog_step_ids": set.catalog_steps,
        "undo_closed": set.undo_closed(),
        "changed_feed_count": set.changed_feed_count(),
        "remaining_write_count": set.remaining_write_count(),
        "write_order": plan.order,
        "feeds": feeds,
    })
}

#[derive(Deserialize)]
pub(crate) struct NewChangeSet {
    recipient: RecipientKey,
    operation: RecipientOperation,
    feed_ids: Vec<i64>,
}

/// Make a change set. The core puts the change in the draft of each feed
/// of the scope. This route writes nothing to a file host (ADR 0207
/// items 17 to 19). The core also changes the saved recipient for a change
/// of the address or of the name (item 12).
pub(crate) async fn make_change_set(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
    Json(body): Json<NewChangeSet>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        let invalid = |message: &str| {
            ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_change_set",
                message,
            )
        };
        if body.feed_ids.is_empty() {
            return Err(invalid("a change set needs at least one feed"));
        }
        let new_address = match &body.operation {
            RecipientOperation::ChangeAddress { address, .. }
            | RecipientOperation::Add { address, .. } => Some(address),
            _ => None,
        };
        if new_address.is_some_and(|a| a.trim().is_empty()) {
            return Err(invalid("the new recipient needs an address"));
        }
        if body.recipient.address.trim().is_empty() {
            return Err(invalid("the recipient needs an address"));
        }
        // The core refuses an operation with no type too (ADR 0207 item 47).
        // The core error has no code for the route, so the route checks the
        // type first to give 422.
        if let RecipientOperation::ChangeAddress { recipient_type, .. }
        | RecipientOperation::Add { recipient_type, .. } = &body.operation
            && recipient_type
                .as_deref()
                .is_none_or(|t| t.trim().is_empty())
        {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_recipient",
                text::message("error-recipient-type", &[]),
            ));
        }
        let feed_ids: Vec<FeedId> = body.feed_ids.iter().map(|&id| FeedId(id)).collect();
        for &id in &feed_ids {
            w.collection.feed(id)?;
        }
        let mut lookups = keysend_map(w)?;
        let mut operation = body.operation;
        if let RecipientOperation::UseLnaddress { address } = &mut operation {
            *address = check_lnaddress(w, &body.recipient, address, &mut lookups)?;
        }
        let (key, members) = keysend::wallet_of(&body.recipient, &lookups);
        let wallet = Wallet { key, members };
        let set = {
            let workspace: &Workspace = w;
            change_set::make_change_set(
                &workspace.collection,
                &mut |id| ensure_draft(workspace, id).map_err(|e| e.coded()),
                &wallet,
                &operation,
                &feed_ids,
            )?
        };
        Ok((
            StatusCode::CREATED,
            Json(change_set_json(w, &set, language)),
        ))
    })
    .await
}

/// The Lightning addresses that pay the wallet of a node recipient
/// (ADR 0097). The answer is `{ "suggestions": [...] }`. Each suggestion
/// has its address and its sources. A shell with no keysend scheme gives
/// no suggestion.
pub(crate) async fn lnaddress_suggestions(
    State(shared): State<Shared>,
    Json(key): Json<RecipientKey>,
) -> ApiResult {
    let (node_closed, facts) = blocking(shared, move |w| {
        let lookups = keysend_map(w)?;
        let (key, members) = keysend::wallet_of(&key, &lookups);
        if key.address.contains('@') {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_recipient",
                text::message("error-recipient-no-node-key", &[]),
            ));
        }
        let node_closed = keysend::node_closed(&key.address);
        let Some(scheme) = w.keysend_scheme else {
            return Ok((node_closed, None));
        };
        let wallet = Wallet { key, members };
        let feeds: Vec<Feed> = feed_models(w)?.into_iter().map(|(_, feed)| feed).collect();
        let gathered = keysend::gather(&feeds, &wallet);
        let provider = keysend::provider_of(&wallet.key.address, &lookups);
        Ok((
            node_closed,
            Some((
                w.web.clone(),
                w.net_policy.clone(),
                w.lookup_relays.clone(),
                scheme,
                wallet,
                gathered,
                provider,
            )),
        ))
    })
    .await?;
    let Some((web, policy, relays, scheme, wallet, gathered, provider)) = facts else {
        return Ok(Json(
            json!({ "suggestions": [], "node_closed": node_closed }),
        ));
    };
    blocking_unlocked(move || {
        let nostr = profiles::lightning_addresses(
            &relays,
            &policy,
            profiles::SOURCE_LIMIT,
            &gathered.npubs,
        );
        let guesses: Vec<(String, GuessSource)> = gathered
            .collection
            .into_iter()
            .map(|a| (a, GuessSource::Collection))
            .chain(nostr.into_iter().map(|a| (a, GuessSource::Nostr)))
            .chain(
                keysend::provider_guesses(&gathered.names, provider.as_deref())
                    .into_iter()
                    .map(|a| (a, GuessSource::Provider)),
            )
            .collect();
        let suggestions = keysend::suggest(&web, scheme, &wallet, &guesses);
        Ok(Json(
            json!({ "suggestions": suggestions, "node_closed": node_closed }),
        ))
    })
    .await
}

/// Check the Lightning address of a Use Lightning address operation before
/// the core runs (ADR 0207 items 44 to 46). `lookups` gets the new lookup.
/// Gives the checked address, which is the address that the core writes.
fn check_lnaddress(
    w: &Workspace,
    recipient: &RecipientKey,
    address: &str,
    lookups: &mut HashMap<String, Lookup>,
) -> Result<String, ApiError> {
    let refused = |code: &'static str, message: text::Message| {
        ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, code, message)
    };
    let address = address.trim().to_lowercase();
    if keysend::lookup_url(w.keysend_scheme.unwrap_or("https"), &address).is_none() {
        return Err(refused(
            "invalid_recipient",
            text::message("error-lnaddress-form", &[]),
        ));
    }
    let wallet = keysend::wallet_key(recipient, lookups);
    if wallet.address.contains('@') {
        return Err(refused(
            "invalid_recipient",
            text::message("error-recipient-no-node-key", &[]),
        ));
    }
    let fresh = w.keysend_scheme.map_or_else(Vec::new, |scheme| {
        keysend::request_lookups(&w.web, scheme, std::slice::from_ref(&address))
    });
    let found = match fresh.first() {
        Some((
            _,
            LookupResult::Found {
                pubkey,
                custom_key,
                custom_value,
            },
        )) => Some(RecipientKey {
            address: pubkey.clone(),
            custom_key: custom_key.clone(),
            custom_value: custom_value.clone(),
        }),
        _ => None,
    };
    // Keep each fresh answer, also a refused one. The other pages must not
    // show an old wallet of the address.
    lookups.extend(keysend::store_lookups(&w.collection, fresh, now_seconds())?);
    let Some(found) = found else {
        let domain = address.split_once('@').map_or("", |(_, d)| d);
        return Err(refused(
            "lnaddress_no_keysend",
            format!("Studio found no keysend data at {domain}").into(),
        ));
    };
    if key_parts(&found) != key_parts(&wallet) {
        return Err(refused(
            "lnaddress_mismatch",
            format!("the LNURL address {address} pays a different wallet").into(),
        ));
    }
    Ok(address)
}

/// The open change sets, the oldest first.
pub(crate) async fn list_change_sets(
    State(shared): State<Shared>,
    RequestLanguage(language): RequestLanguage,
) -> ApiResult {
    blocking(shared, move |w| {
        let sets: Vec<Value> = change_set::change_sets(&w.collection)?
            .iter()
            .map(|set| change_set_json(w, set, language))
            .collect();
        Ok(Json(json!(sets)))
    })
    .await
}

/// A change set that exists, or 404.
fn existing_change_set(w: &Workspace, id: i64) -> Result<change_set::ChangeSet, ApiError> {
    if w.collection.change_set_row(id)?.is_none() {
        return Err(ApiError::new(
            StatusCode::NOT_FOUND,
            "not_found",
            format!("change set {id} does not exist"),
        ));
    }
    Ok(change_set::find_change_set(&w.collection, id)?)
}

/// One change set, open or not.
pub(crate) async fn get_change_set(
    RequestLanguage(language): RequestLanguage,
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let set = existing_change_set(w, id)?;
        Ok(Json(catalog_review_json(w, &set, language)?))
    })
    .await
}

/// Discard a change set: the draft of each unwritten feed goes back to its
/// state from before the change (ADR 0207 item 27).
pub(crate) async fn discard_change_set(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        existing_change_set(w, id)?;
        change_set::discard_change_set(&w.collection, id)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

/// The error for a GUID that musicindex does not know.
fn index_not_found(entity: &str, guid: &str) -> ApiError {
    ApiError::new(
        StatusCode::NOT_FOUND,
        "not_found",
        match entity {
            "feed" => text::message("error-index-no-feed", &[("guid", TextValue::Text(guid))]),
            _ => text::message("error-index-no-track", &[("guid", TextValue::Text(guid))]),
        },
    )
}

/// The title, the payment routes and the tracks of a feed in musicindex
/// (ADR 0207 item 6).
pub(crate) async fn index_feed_recipients(
    State(shared): State<Shared>,
    Path(guid): Path<String>,
) -> ApiResult {
    blocking(shared, move |w| {
        let routes = w.index.feed_routes(&guid)?;
        routes_with_providers(w, &routes.ok_or_else(|| index_not_found("feed", &guid))?)
    })
    .await
}

/// Set the provider of each node route of a list of recipients (ADR 0145 item
/// 9). The sheet shows it, and a copied recipient does not keep it.
pub(crate) fn name_providers(routes: &mut Value, lookups: &HashMap<String, Lookup>) {
    for route in routes.as_array_mut().into_iter().flatten() {
        let provider = (route["recipient_type"] == "node")
            .then(|| {
                route["address"]
                    .as_str()
                    .and_then(|a| keysend::provider_of(a, lookups))
            })
            .flatten();
        route["node_closed"] = json!(
            route["recipient_type"] == "node"
                && route["address"].as_str().is_some_and(keysend::node_closed)
        );
        route["provider"] = json!(provider);
    }
}

fn routes_with_providers(
    w: &Workspace,
    routes: &studio_core::musicindex::IndexRoutes,
) -> ApiResult {
    let mut body = json!(routes);
    name_providers(
        &mut body["recipients"],
        &crate::people::lookups(&w.collection)?,
    );
    Ok(Json(body))
}

/// The title and the payment routes of one track in musicindex (ADR 0207
/// item 6). The result has no tracks.
pub(crate) async fn index_track_recipients(
    State(shared): State<Shared>,
    Path((guid, track)): Path<(String, String)>,
) -> ApiResult {
    blocking(shared, move |w| {
        let routes = w.index.track_routes(&guid, &track)?;
        routes_with_providers(w, &routes.ok_or_else(|| index_not_found("track", &track))?)
    })
    .await
}

/// The tracks of the music feeds of the collection, for the track picker of
/// a playlist (ADR 0053 item 5).
pub(crate) async fn playlist_tracks(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| to_json(playlist::own_tracks(&w.collection)?)).await
}

/// The address and the tracks of a feed in musicindex, for the track picker
/// of a playlist (ADR 0053 item 5).
pub(crate) async fn index_feed_tracks(
    State(shared): State<Shared>,
    Path(guid): Path<String>,
) -> ApiResult {
    blocking(shared, move |w| {
        let Some(routes) = w.index.feed_routes(&guid)? else {
            return Err(ApiError::new(
                StatusCode::NOT_FOUND,
                "not_in_index",
                text::message("error-index-no-feed", &[("guid", TextValue::Text(&guid))]),
            ));
        };
        let feed_url = w.index.feed_url(&guid)?;
        Ok(Json(json!({
            "feed_guid": guid,
            "feed_url": feed_url,
            "title": routes.title,
            "tracks": routes.tracks,
        })))
    })
    .await
}

/// The JSON of one connected app for the UI (ADR 0110 items 18 and 42). It
/// has no code, no code hash and no public key: only the short key.
fn app_json(w: &Workspace, app: &ConnectedApp) -> Result<Value, ApiError> {
    let mut shows = Vec::new();
    for show in grant::open_grants(&w.collection)? {
        if show.app_id != app.id {
            continue;
        }
        let writes = grant::writes(&w.collection, show.id)?;
        let last_write_at = writes
            .iter()
            .filter(|write| write.cause.is_none())
            .map(|write| write.written_at)
            .max();
        shows.push(json!({
            "grant_id": show.id,
            "feed_id": show.feed_id,
            "feed_title": w.collection.feed(show.feed_id)?.title,
            "live_value_origin": show.live_value_origin,
            "created_at": show.created_at,
            "last_write_at": last_write_at,
        }));
    }
    Ok(json!({
        "id": app.id,
        "name": app.name,
        "created_at": app.created_at,
        "state": app.state,
        "code_expires_at": (app.state == apps::AppState::Waiting)
            .then_some(app.code_expires_at)
            .flatten(),
        "live_value_origin": app.live_value_origin,
        "short_key": app.pubkey.as_deref().map(apps::short_key),
        "last_used_at": app.last_used_at,
        "last_address": app.last_address,
        "shows": shows,
    }))
}

/// The connected apps, with their state, short key, last use, live value
/// origin and shows. The list has no code and no public key (ADR 0110
/// items 7 and 18).
pub(crate) async fn list_apps(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        let list = apps::apps(&w.collection)?
            .iter()
            .map(|app| app_json(w, app))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Json(Value::Array(list)))
    })
    .await
}

/// One connected app, for the notice of a pairing that waits (ADR 0110
/// item 7). Gives 404 when the app is not there, for example after Done or
/// after the 15 minutes.
pub(crate) async fn get_app(State(shared): State<Shared>, Path(id): Path<i64>) -> ApiResult {
    blocking(shared, move |w| {
        let app = apps::app(&w.collection, id)?.ok_or_else(|| {
            ApiError::new(
                StatusCode::NOT_FOUND,
                "not_found",
                format!("connected app {id} does not exist"),
            )
        })?;
        Ok(Json(app_json(w, &app)?))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct AppBody {
    name: String,
}

/// Add a connected app: a waiting app and its pairing text (ADR 0110
/// items 5 and 6). This response is the only one that has the code. The
/// pairing text is the public origin and `#pair=` with the code.
pub(crate) async fn add_app(
    State(shared): State<Shared>,
    Json(body): Json<AppBody>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    blocking(shared, move |w| {
        // ADR 0106 item 2: a new app is a sensitive change.
        w.require_recent_unlock()?;
        let origin = w.public_origin.clone().ok_or_else(|| {
            ApiError::internal("the shell gave no public origin for the pairing text")
        })?;
        let (app, code) =
            apps::start_pairing(&w.collection, &body.name).map_err(|e| match e.kind() {
                CollectionErrorKind::Invalid => ApiError::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "invalid_name",
                    e.message(),
                ),
                _ => ApiError::from(e),
            })?;
        w.app_changed(&crate::workspace::AppChange::Added {
            app_id: app.id,
            code_hash: apps::hash_of_code(&code).unwrap_or_default(),
            code_expires_at: app.code_expires_at.unwrap_or_default(),
        });
        let mut json = app_json(w, &app)?;
        json["pairing_text"] = json!(format!("{origin}#pair={}", code.as_str()));
        json["code"] = json!(code.as_str());
        Ok((StatusCode::CREATED, Json(json)))
    })
    .await
}

/// Remove a connected app. Its grants end at once (ADR 0110 items 8 and 21).
/// The route also removes a waiting app and its code.
pub(crate) async fn remove_app(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    blocking(shared, move |w| {
        apps::remove_app_at(
            &w.collection,
            id,
            i64::try_from(w.now_secs()).unwrap_or(i64::MAX),
        )?;
        w.app_changed(&crate::workspace::AppChange::Removed { app_id: id });
        // Each grant vault of the app goes with its grant (ADR 0110
        // item 21).
        w.sync_grant_vaults();
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

/// The largest body of an app request, before the hash (ADR 0110 item 14).
const MAX_APP_BODY: usize = 64 * 1024;

/// The result of the check of a signed app request.
enum Signer {
    /// The key of an active app.
    App(Box<ConnectedApp>),
    /// The key of the pairing request: no app has it yet.
    Pairing(String),
}

/// The public key of the pairing request, as lowercase hexadecimal text.
#[derive(Clone)]
pub(crate) struct PairingKey(String);

fn app_signature_invalid() -> ApiError {
    ApiError::new(
        StatusCode::UNAUTHORIZED,
        "app_signature_invalid",
        "ADR 0110 item 13: Studio does not accept this signed request. Sign a new request with the key of the app",
    )
}

/// The error of a failed check of a signed request. The message names no
/// event, key or address (ADR 0110 item 17).
fn request_error(error: &apps::RequestError) -> ApiError {
    match error.kind() {
        apps::RequestErrorKind::Database => ApiError::internal("the collection failed"),
        _ => app_signature_invalid(),
    }
}

/// The layer of the `/app/v1/` routes (ADR 0110 items 12 to 16). It accepts
/// only `Authorization: Nostr <base64 event>`. It reads the body with a
/// limit of 64 KiB, checks the hash of the body against the `payload` tag,
/// and only then lets the route read the JSON. The expected address comes
/// from the public origin of the shell, not from the `Host` header.
pub(crate) async fn app_check(
    State(shared): State<Shared>,
    request: Request,
    next: axum::middleware::Next,
) -> Result<Response, ApiError> {
    let (mut parts, body) = request.into_parts();
    let header_text = parts
        .headers
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok());
    // ADR 0110 item 37: a token from before gets its own answer.
    if header_text.is_some_and(|h| h.starts_with("Bearer ")) {
        return Err(ApiError::new(
            StatusCode::UNAUTHORIZED,
            "app_key_required",
            "ADR 0110 item 37: this route needs a request that the key of a connected app signed. Connect the app again",
        ));
    }
    let event = header_text
        .and_then(studio_core::signed_request::parse_header)
        .ok_or_else(app_signature_invalid)?;
    let bytes = axum::body::to_bytes(body, MAX_APP_BODY)
        .await
        .map_err(|_| {
            ApiError::new(
                StatusCode::PAYLOAD_TOO_LARGE,
                "body_too_large",
                "ADR 0110 item 14: the body of an app request has 64 KiB at most",
            )
        })?;
    let original = parts
        .extensions
        .get::<axum::extract::OriginalUri>()
        .map_or_else(|| parts.uri.clone(), |o| o.0.clone());
    let path_query = original
        .path_and_query()
        .map_or_else(|| original.path().to_owned(), |p| p.as_str().to_owned());
    let is_pair = parts.method == axum::http::Method::POST && original.path() == "/app/v1/pair";
    let method = parts.method.as_str().to_owned();
    let address = parts
        .extensions
        .get::<crate::workspace::ClientAddress>()
        .map(|a| a.0.clone())
        .or_else(|| {
            parts
                .extensions
                .get::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
                .map(|c| c.0.ip().to_string())
        })
        .unwrap_or_else(|| "loopback".to_owned());
    let checked_body = bytes.clone();
    let signer = blocking(shared, move |w| {
        let origin = w.public_origin.clone().ok_or_else(|| {
            ApiError::internal("the shell gave no public origin for the signed requests")
        })?;
        let url = format!("{origin}{path_query}");
        let now = w.now_secs();
        let expected = studio_core::signed_request::ExpectedRequest {
            url: &url,
            method: &method,
            body: Some(&checked_body),
            now,
        };
        let now = i64::try_from(now).unwrap_or(i64::MAX);
        if is_pair {
            // The pairing is the only request that accepts a key that no app
            // has (ADR 0110 item 13).
            let key = studio_core::signed_request::check(&event, &expected)
                .map_err(|_| app_signature_invalid())?;
            let created_at = i64::try_from(event.created_at.as_secs()).unwrap_or(i64::MAX);
            apps::accept_event(&w.collection, None, &event.id.to_hex(), created_at, now)
                .map_err(|e| request_error(&e))?;
            Ok(Signer::Pairing(key.to_hex()))
        } else {
            let app = apps::authenticate(&w.collection, &event, &expected)
                .map_err(|e| request_error(&e))?;
            apps::record_use(&w.collection, app.id, &address, now)?;
            Ok(Signer::App(Box::new(app)))
        }
    })
    .await?;
    match signer {
        Signer::App(app) => {
            parts.extensions.insert(*app);
        }
        Signer::Pairing(key) => {
            parts.extensions.insert(PairingKey(key));
        }
    }
    let request = Request::from_parts(parts, axum::body::Body::from(bytes));
    Ok(next.run(request).await)
}

/// Read the JSON of an app request body. An empty body gives the default
/// value. The layer has examined the hash of the body already.
fn app_body<T: serde::de::DeserializeOwned + Default>(bytes: &[u8]) -> Result<T, ApiError> {
    if bytes.is_empty() {
        return Ok(T::default());
    }
    serde_json::from_slice(bytes).map_err(|_| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_body",
            "the body of the request is not the JSON that this route reads",
        )
    })
}

#[derive(Deserialize, Default)]
pub(crate) struct PairBody {
    #[serde(default)]
    code: Zeroizing<String>,
    #[serde(default)]
    live_value_origin: String,
}

/// The JSON that tells the app who it is (ADR 0110 item 18).
fn who_json(app: &ConnectedApp) -> Value {
    json!({
        "id": app.id,
        "name": app.name,
        "state": app.state,
        "live_value_origin": app.live_value_origin,
        "short_key": app.pubkey.as_deref().map(apps::short_key),
    })
}

/// `POST /app/v1/pair`: the app gives the code and its live value origin,
/// and the request is signed with the new key of the app (ADR 0110
/// items 10 and 11).
pub(crate) async fn pair_app(
    State(shared): State<Shared>,
    Extension(PairingKey(key)): Extension<PairingKey>,
    body: axum::body::Bytes,
) -> ApiResult {
    let body: PairBody = app_body(&body)?;
    blocking(shared, move |w| {
        let app =
            apps::pair(&w.collection, &body.code, &key, &body.live_value_origin).map_err(|e| {
                let (status, code) = match e.kind() {
                    apps::PairErrorKind::CodeInvalid => {
                        (StatusCode::UNAUTHORIZED, "app_code_invalid")
                    }
                    apps::PairErrorKind::CodeUsed => (StatusCode::CONFLICT, "app_code_used"),
                    apps::PairErrorKind::KeyInUse => (StatusCode::CONFLICT, "app_key_in_use"),
                    apps::PairErrorKind::KeyInvalid => (StatusCode::BAD_REQUEST, "app_key_invalid"),
                    apps::PairErrorKind::OriginInvalid => {
                        (StatusCode::BAD_REQUEST, "live_value_origin_invalid")
                    }
                    _ => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
                };
                // The message names no code and no key.
                ApiError::new(status, code, e.to_string())
            })?;
        w.app_changed(&crate::workspace::AppChange::Paired {
            app_id: app.id,
            pubkey: key,
        });
        Ok(Json(who_json(&app)))
    })
    .await
}

/// The app that signed the request: who it is, its state and its live value
/// origin (ADR 0110 item 18).
pub(crate) async fn whoami(Extension(app): Extension<ConnectedApp>) -> Json<Value> {
    Json(who_json(&app))
}

// ---- Show grants (ADR 0303 items 46 to 52) ----

/// The time of the computer, in seconds since the Unix epoch.
fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The app that a feed grant names.
#[derive(Deserialize)]
pub(crate) struct GrantApp {
    app_id: i64,
}

/// Approve a feed grant without a feed edit or Review.
pub(crate) async fn approve_feed_grant(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<GrantApp>,
) -> ApiResult {
    blocking(shared, move |w| {
        let row = w.collection.feed(FeedId(id))?;
        let invalid = || {
            ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "feed_grant_not_allowed",
                text::message("error-feed-grant-feed", &[]),
            )
        };
        let host = w
            .collection
            .connector(row.connector_id.ok_or_else(invalid)?)?;
        let library = w.library()?;
        let feed = crate::workspace::library_feed_or_written(&w.collection, Some(&library), &row)
            .ok_or_else(invalid)?;
        if !grant::approval_allowed(&row, &host, &feed) {
            return Err(invalid());
        }
        let app = apps::app(&w.collection, body.app_id)?
            .filter(|app| app.state == apps::AppState::Active)
            .ok_or_else(|| {
                ApiError::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "app_required",
                    text::message("error-feed-grant-app", &[]),
                )
            })?;
        let origin = app.live_value_origin.as_deref().ok_or_else(invalid)?;
        if grant::grant_for(&w.collection, row.id, app.id)?.is_some() {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "grant_exists",
                text::message("error-feed-grant-exists", &[]),
            ));
        }
        if host.secret_ref.is_some() && w.vault.is_none() {
            w.require_open_vault()?;
        }
        let pending = grant::begin_approval(
            &w.collection,
            row.id,
            app.id,
            origin,
            i64::try_from(w.now_secs()).unwrap_or(i64::MAX),
        )?;
        if let Err(error) = w.prepare_feed_grant(&pending) {
            grant::cancel_approval(&w.collection, pending.id)?;
            w.sync_grant_vaults();
            return Err(error);
        }
        let grant = grant::finish_approval(&w.collection, pending)?;
        to_json(grant)
    })
    .await
}

/// Remove a feed grant.
pub(crate) async fn end_feed_grant(
    State(shared): State<Shared>,
    Path((id, grant_id)): Path<(i64, i64)>,
) -> ApiResult {
    blocking(shared, move |w| {
        let grant = grant::grant(&w.collection, grant_id)?
            .filter(|g| g.feed_id == FeedId(id))
            .ok_or_else(no_grant)?;
        grant::end(
            &w.collection,
            grant.id,
            i64::try_from(w.now_secs()).unwrap_or(i64::MAX),
            "user_removed",
        )?;
        w.sync_grant_vaults();
        Ok(Json(json!({"id":grant.id,"removed":true})))
    })
    .await
}

/// List the feed grants and their write records.
pub(crate) async fn list_feed_grants(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared,move |w| {
        w.collection.feed(FeedId(id))?;
        let mut list=grant::grants(&w.collection,FeedId(id))?.into_iter().map(|g| {
            let writes=grant::writes(&w.collection,g.id)?;
            let app=apps::app(&w.collection,g.app_id)?;
            Ok(json!({"id":g.id,"feed_id":g.feed_id,"app_id":g.app_id,"app_name":app.map(|a| a.name),
                "live_value_origin":g.live_value_origin,"created_at":g.created_at,"ended_at":g.ended_at,"end_cause":g.end_cause,"writes":writes}))
        }).collect::<Result<Vec<Value>,ApiError>>()?;
        for history in grant::legacy_history(&w.collection,FeedId(id))? {
            let mut value=serde_json::to_value(history).map_err(|_|ApiError::internal("the grant history cannot be read"))?;
            value["legacy"]=json!(true);
            list.push(value);
        }
        Ok(Json(json!(list)))
    }).await
}

/// List the feed grants of an app for the user.
pub(crate) async fn list_app_grants(
    State(shared): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let mut grants = Vec::new();
        for row in w.collection.feeds()? {
            for grant in grant::grants(&w.collection, row.id)?
                .into_iter()
                .filter(|g| g.app_id == id)
            {
                let mut value = serde_json::to_value(&grant)
                    .map_err(|_| ApiError::internal("the grant cannot be read"))?;
                value["feed_title"] = json!(row.title);
                grants.push(value);
            }
        }
        Ok(Json(json!(grants)))
    })
    .await
}

fn no_grant() -> ApiError {
    ApiError::new(
        StatusCode::NOT_FOUND,
        "no_grant",
        "this app has no active feed grant",
    )
}

fn grant_of_app(w: &Workspace, id: i64, app: &ConnectedApp) -> Result<grant::FeedGrant, ApiError> {
    grant::grant(&w.collection, id)?
        .filter(|g| g.app_id == app.id && g.ended_at.is_none())
        .ok_or_else(no_grant)
}

fn grant_hosts(
    w: &Workspace,
    grant: &grant::FeedGrant,
    key: &str,
    signing: &Signing,
) -> Result<Hosts, ApiError> {
    let vault = w.open_grant_vault(grant, key)?;
    w.hosts_with_grant_vault(
        vault.as_ref(),
        signing,
        w.collection
            .feed(grant.feed_id)?
            .connector_id
            .ok_or_else(no_grant)?,
    )
}

/// Get the wrapper of the grant vault key.
pub(crate) async fn feed_wrapper(
    State(shared): State<Shared>,
    Extension(app): Extension<ConnectedApp>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let grant = grant_of_app(w, id, &app)?;
        let wrapper = if w.grant_needs_vault(&grant)? {
            let file = studio_core::vault::VaultFile::load(&w.grant_vault_path(id))
                .map_err(|_| ApiError::grant_vault_incomplete())?;
            studio_core::grant_vault::wrapper(&file, app.id)
                .ok_or_else(ApiError::grant_vault_incomplete)?
        } else {
            studio_core::grant_vault::placeholder_wrapper(&app)
                .map_err(|_| ApiError::internal("the wrapper cannot be made"))?
        };
        to_json(wrapper)
    })
    .await
}

/// List the active feed grants of the signed app.
pub(crate) async fn list_granted_feeds(
    State(shared): State<Shared>,
    Extension(app): Extension<ConnectedApp>,
) -> ApiResult {
    blocking(shared,move |w| {
        let feeds=grant::open_grants(&w.collection)?.into_iter().filter(|g| g.app_id==app.id).map(|g| {
            let row=w.collection.feed(g.feed_id)?;
            Ok(json!({"grant_id":g.id,"feed_id":g.feed_id,"feed_title":row.title,"feed_guid":row.podcast_guid,"live_value_origin":g.live_value_origin}))
        }).collect::<Result<Vec<Value>,ApiError>>()?;
        Ok(Json(json!(feeds)))
    }).await
}

/// List the live items from the release folder, without a vault key.
pub(crate) async fn list_granted_live_items(
    State(shared): State<Shared>,
    Extension(app): Extension<ConnectedApp>,
    Path(id): Path<i64>,
) -> ApiResult {
    blocking(shared, move |w| {
        let grant = grant_of_app(w, id, &app)?;
        let row = w.collection.feed(grant.feed_id)?;
        let library = w.library()?;
        let feed = crate::workspace::library_feed_or_written(&w.collection, Some(&library), &row)
            .ok_or_else(|| ApiError::internal("the feed XML is not available"))?;
        let items = feed
            .live_items
            .iter()
            .map(|entry| {
                let mut value = serde_json::to_value(studio_core::live::LiveItemFields::from_live(
                    &entry.value,
                ))
                .map_err(|_| ApiError::internal("the live item cannot be read"))?;
                value["guid"] = json!(entry.item.guid);
                value["status"] = json!(entry.status);
                value["live_values"] = json!(
                    entry
                        .live_values
                        .iter()
                        .map(|e| &e.value)
                        .collect::<Vec<_>>()
                );
                Ok(value)
            })
            .collect::<Result<Vec<Value>, ApiError>>()?;
        Ok(Json(json!(items)))
    })
    .await
}

async fn granted_change_timed(
    shared: Shared,
    id: i64,
    guid: String,
    app: ConnectedApp,
    key: Zeroizing<String>,
    change: grant::GrantChange,
) -> ApiResult {
    let named = app.clone();
    let item = guid.clone();
    let planned = change.clone();
    with_checked_time(
        shared,
        move |w| {
            let grant = granted_write_target(w, id, &item, &named, &planned)?;
            Ok(TimeNeed {
                feed_url: w.collection.feed(grant.feed_id)?.public_url,
                purpose: TimePurpose::GrantedWrite,
            })
        },
        move |w, checked| granted_change(w, id, &guid, &app, &key, &change, checked),
    )
    .await
}

fn granted_write_target(
    w: &Workspace,
    id: i64,
    guid: &str,
    app: &ConnectedApp,
    change: &grant::GrantChange,
) -> Result<grant::FeedGrant, ApiError> {
    match grant_of_app(w, id, app).and_then(|grant| {
        // A granted write goes to the present file host, also when the draft has a move.
        if let Some(connector) = w.collection.feed(grant.feed_id)?.connector_id {
            crate::temporary::check_connector(w, connector)?;
        }
        Ok(grant)
    }) {
        Ok(grant) => Ok(grant),
        Err(error) => {
            record_app_refusal(w, id, guid, app, change, &error)?;
            Err(error)
        }
    }
}

fn granted_change(
    w: &mut Workspace,
    id: i64,
    guid: &str,
    app: &ConnectedApp,
    key: &str,
    change: &grant::GrantChange,
    checked: Option<CheckedTime>,
) -> ApiResult {
    let grant = granted_write_target(w, id, guid, app, change)?;
    let now = w.now_secs();
    let signing = Signing {
        plan_time: Some(now),
        signed: Vec::new(),
    };
    let hosts = match grant_hosts(w, &grant, key, &signing) {
        Ok(hosts) => hosts,
        Err(error) => {
            grant::add_record(
                &w.collection,
                id,
                guid,
                &app.name,
                change,
                Some(error.code()),
                i64::try_from(now).unwrap_or(i64::MAX),
            )?;
            return Err(error.for_app());
        }
    };
    let _work = w.work().write();
    let library = w.library()?;
    let addresses: &dyn pipeline::AddressCheck = match &w.address_check {
        Some(check) => check.0.as_ref(),
        None => &w.web,
    };
    let streams = w.stream_checker();
    let version = pipeline::write_granted(
        &mut w.collection,
        &hosts,
        &library,
        addresses,
        streams.as_ref(),
        id,
        guid,
        change,
        &app.name,
        checked,
        now,
    )
    .map_err(|e| ApiError::from(e).for_app())?;
    w.announcer.wake();
    let hosted = w
        .collection
        .written_xml(grant.feed_id)?
        .map(|xml| {
            let doc = Document::parse_bytes(&xml).map_err(pipeline::PipelineError::from)?;
            Feed::read(&doc).map_err(pipeline::PipelineError::from)
        })
        .transpose()?;
    let live = hosted.as_ref().and_then(|f| grant::live_item(f, guid));
    Ok(Json(
        json!({"guid":guid,"version":version.as_str(),"status":live.and_then(|l| l.status.clone()),
        "live_value":live.and_then(|l| l.live_values.first().map(|e| &e.value)),
        "live_values":live.map(|l| l.live_values.iter().map(|e| &e.value).collect::<Vec<_>>()).unwrap_or_default()}),
    ))
}

fn record_app_refusal(
    w: &Workspace,
    id: i64,
    guid: &str,
    app: &ConnectedApp,
    change: &grant::GrantChange,
    error: &ApiError,
) -> Result<(), ApiError> {
    if grant::grant(&w.collection, id)?.is_some_and(|g| g.app_id == app.id) {
        grant::add_record(
            &w.collection,
            id,
            guid,
            &app.name,
            change,
            Some(error.code()),
            i64::try_from(w.now_secs()).unwrap_or(i64::MAX),
        )?;
    }
    Ok(())
}

async fn record_invalid_app_body<T>(
    shared: &Shared,
    id: i64,
    guid: &str,
    app: &ConnectedApp,
    change: grant::GrantChange,
    parsed: Result<T, ApiError>,
) -> Result<T, ApiError> {
    match parsed {
        Ok(body) => Ok(body),
        Err(error) => {
            let guid = guid.to_owned();
            let app = app.clone();
            let error = blocking(shared.clone(), move |w| {
                record_app_refusal(w, id, &guid, &app, &change, &error)?;
                Ok(error)
            })
            .await?;
            Err(error)
        }
    }
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct GrantedFields {
    #[serde(default)]
    grant_key: Zeroizing<String>,
    #[serde(flatten)]
    fields: studio_core::live::LiveItemFields,
}

/// Make a pending live item under a feed grant.
pub(crate) async fn create_granted_live_item(
    State(shared): State<Shared>,
    Extension(app): Extension<ConnectedApp>,
    Path(id): Path<i64>,
    body: axum::body::Bytes,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let guid = studio_core::live::new_live_item("", "")
        .item
        .guid
        .expect("a new item has a GUID");
    let body: GrantedFields = record_invalid_app_body(
        &shared,
        id,
        &guid,
        &app,
        grant::GrantChange::Create(Box::default()),
        app_body(&body),
    )
    .await?;
    let answer = granted_change_timed(
        shared,
        id,
        guid,
        app,
        body.grant_key,
        grant::GrantChange::Create(Box::new(body.fields)),
    )
    .await?;
    Ok((StatusCode::CREATED, answer))
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct GrantedPatch {
    #[serde(default)]
    grant_key: Zeroizing<String>,
    #[serde(flatten)]
    patch: studio_core::live::LiveItemPatch,
}

/// Change the permitted fields of a pending or live item. The body is a JSON
/// merge patch (RFC 7396): a missing field stays, and `null` clears a field
/// that a live item can leave empty.
pub(crate) async fn change_granted_live_item(
    State(shared): State<Shared>,
    Extension(app): Extension<ConnectedApp>,
    Path((id, guid)): Path<(i64, String)>,
    body: axum::body::Bytes,
) -> ApiResult {
    let parsed =
        app_body::<GrantedPatch>(&body).and_then(|body| match body.patch.cleared_required() {
            Some(field) => Err(ApiError::new(
                StatusCode::BAD_REQUEST,
                "field_required",
                format!("a live item needs the field {field}, so null cannot clear it"),
            )
            .with_details(serde_json::json!({ "field": field }))),
            None => Ok(body),
        });
    let body = record_invalid_app_body(
        &shared,
        id,
        &guid,
        &app,
        grant::GrantChange::Change(Box::default()),
        parsed,
    )
    .await?;
    granted_change_timed(
        shared,
        id,
        guid,
        app,
        body.grant_key,
        grant::GrantChange::Change(Box::new(body.patch)),
    )
    .await
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct GrantedBody {
    #[serde(default)]
    grant_key: Zeroizing<String>,
    #[serde(default)]
    status: String,
    #[serde(default)]
    uri: String,
    #[serde(default)]
    protocol: Option<String>,
}

/// Start or end a live item.
pub(crate) async fn set_live_item_status(
    State(shared): State<Shared>,
    Extension(app): Extension<ConnectedApp>,
    Path((id, guid)): Path<(i64, String)>,
    body: axum::body::Bytes,
) -> ApiResult {
    let body: GrantedBody = record_invalid_app_body(
        &shared,
        id,
        &guid,
        &app,
        grant::GrantChange::InvalidStatus,
        app_body(&body),
    )
    .await?;
    let change = match body.status.as_str() {
        "live" => grant::GrantChange::GoLive,
        "ended" => grant::GrantChange::End,
        _ => grant::GrantChange::InvalidStatus,
    };
    granted_change_timed(shared, id, guid, app, body.grant_key, change).await
}

/// Set the live value of a live item.
pub(crate) async fn put_live_item_value(
    State(shared): State<Shared>,
    Extension(app): Extension<ConnectedApp>,
    Path((id, guid)): Path<(i64, String)>,
    body: axum::body::Bytes,
) -> ApiResult {
    let body: GrantedBody = record_invalid_app_body(
        &shared,
        id,
        &guid,
        &app,
        grant::GrantChange::SetLiveValue {
            uri: String::new(),
            protocol: String::new(),
        },
        app_body(&body),
    )
    .await?;
    granted_change_timed(
        shared,
        id,
        guid,
        app,
        body.grant_key,
        grant::GrantChange::SetLiveValue {
            uri: body.uri,
            protocol: body.protocol.unwrap_or_default(),
        },
    )
    .await
}

/// Remove a live value by protocol, or remove all live values.
pub(crate) async fn delete_live_item_value(
    State(shared): State<Shared>,
    Extension(app): Extension<ConnectedApp>,
    Path((id, guid)): Path<(i64, String)>,
    body: axum::body::Bytes,
) -> ApiResult {
    let body: GrantedBody = record_invalid_app_body(
        &shared,
        id,
        &guid,
        &app,
        grant::GrantChange::RemoveLiveValue { protocol: None },
        app_body(&body),
    )
    .await?;
    granted_change_timed(
        shared,
        id,
        guid,
        app,
        body.grant_key,
        grant::GrantChange::RemoveLiveValue {
            protocol: body.protocol,
        },
    )
    .await
}

/// Delete a pending or ended live item.
pub(crate) async fn delete_granted_live_item(
    State(shared): State<Shared>,
    Extension(app): Extension<ConnectedApp>,
    Path((id, guid)): Path<(i64, String)>,
    body: axum::body::Bytes,
) -> ApiResult {
    let body: GrantedBody = record_invalid_app_body(
        &shared,
        id,
        &guid,
        &app,
        grant::GrantChange::Delete,
        app_body(&body),
    )
    .await?;
    granted_change_timed(
        shared,
        id,
        guid,
        app,
        body.grant_key,
        grant::GrantChange::Delete,
    )
    .await
}

// ---- The NIP-46 signer of the user (ADR 0056 items 12 to 19) ----

use studio_core::nip46::RemoteSigner;

use crate::workspace::SignerSlot;

/// How long a `nostrconnect://` address waits for the signer.
const SIGNER_WAIT: std::time::Duration = std::time::Duration::from_secs(300);

/// The state of the signer slot, as JSON.
fn signer_state(slot: &SignerSlot) -> Value {
    match slot {
        SignerSlot::None => json!({ "state": "none", "pubkey": null }),
        SignerSlot::Pending { .. } => json!({ "state": "pending", "pubkey": null }),
        SignerSlot::Connected(signer) => json!({
            "state": "connected",
            "pubkey": signer.get_public_key().ok().map(|key| key.to_hex()),
        }),
        SignerSlot::Failed(code) => json!({ "state": "none", "pubkey": null, "error": code }),
    }
}

/// The state of the NIP-46 signer: `none`, `pending` or `connected`. The
/// last failed connection gives its error code in `error`.
pub(crate) async fn get_signer(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| Ok(Json(signer_state(&w.signer)))).await
}

#[derive(Deserialize)]
pub(crate) struct SignerConnect {
    #[serde(default)]
    bunker: Option<String>,
}

/// Connect a NIP-46 signer. A body with no `bunker` starts a
/// `nostrconnect://` address and gives its `uri` and QR code. A `bunker`
/// address connects at once.
pub(crate) async fn connect_signer(
    State(shared): State<Shared>,
    Json(body): Json<SignerConnect>,
) -> ApiResult {
    // The bunker address holds a secret. It clears its memory after use.
    let bunker = body.bunker.map(zeroize::Zeroizing::new);
    let bunker = bunker
        .as_ref()
        .map(|text| text.trim())
        .filter(|text| !text.is_empty())
        .map(|text| zeroize::Zeroizing::new(text.to_owned()));
    let (policy, relays) = blocking(Arc::clone(&shared), |w| {
        Ok((w.net_policy.clone(), w.nip46_relays.clone()))
    })
    .await?;
    if let Some(uri) = bunker {
        connect_bunker(shared, policy, uri).await
    } else {
        start_nostrconnect(shared, policy, relays).await
    }
}

/// Connect with a `bunker://` address at once.
async fn connect_bunker(
    shared: Shared,
    policy: studio_core::net::NetPolicy,
    uri: zeroize::Zeroizing<String>,
) -> ApiResult {
    let connected = blocking_unlocked(move || {
        let made = RemoteSigner::bunker(
            &uri,
            &policy,
            std::time::Instant::now() + studio_core::nip46::REQUEST_TIMEOUT,
        )?;
        made.get_public_key()?;
        Ok(made)
    })
    .await?;
    let connected = Arc::new(connected);
    blocking(shared, move |w| {
        w.signer.clear();
        w.signer = SignerSlot::Connected(connected);
        Ok(Json(signer_state(&w.signer)))
    })
    .await
}

/// Start a `nostrconnect://` address, and wait for the signer on a
/// blocking thread.
async fn start_nostrconnect(
    shared: Shared,
    policy: studio_core::net::NetPolicy,
    relays: Vec<String>,
) -> ApiResult {
    let (pending, uri) =
        blocking_unlocked(move || Ok(RemoteSigner::nostrconnect(&relays, &policy)?)).await?;
    let cancel = pending.canceller();
    let generation = blocking(Arc::clone(&shared), move |w| {
        w.signer.clear();
        w.signer_generation += 1;
        w.signer = SignerSlot::Pending {
            cancel,
            generation: w.signer_generation,
        };
        Ok(w.signer_generation)
    })
    .await?;
    // The wait holds no lock of the workspace.
    tokio::task::spawn_blocking(move || {
        let result = pending
            .wait(std::time::Instant::now() + SIGNER_WAIT)
            .and_then(|made| {
                made.get_public_key()?;
                Ok(Arc::new(made))
            });
        let Ok(mut w) = lock(&shared) else { return };
        let own = matches!(
            &w.signer,
            SignerSlot::Pending { generation: g, .. } if *g == generation
        );
        if own {
            w.signer = match result {
                Ok(made) => SignerSlot::Connected(made),
                Err(error) => SignerSlot::Failed(ApiError::from(error).code()),
            };
        }
    });
    Ok(Json(json!({
        "state": "pending",
        "uri": uri,
        "qr_svg": crate::qr_svg(&uri),
    })))
}

/// Remove the NIP-46 signer, or stop the wait for one.
pub(crate) async fn delete_signer(State(shared): State<Shared>) -> ApiResult {
    blocking(shared, |w| {
        w.signer.clear();
        Ok(Json(signer_state(&w.signer)))
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct SignerSign {
    event: Value,
}

/// Ask the NIP-46 signer to sign one planned event of a write. The route
/// takes the signer under the lock and then releases the lock. The wait for
/// the signer holds no lock of the workspace.
pub(crate) async fn sign_with_signer(
    State(shared): State<Shared>,
    Json(body): Json<SignerSign>,
) -> ApiResult {
    // The kind check comes first, before any other state.
    let unsigned = studio_core::nip46::parse_planned(&body.event.to_string())?;
    let signer = blocking(shared, |w| match &w.signer {
        SignerSlot::Connected(signer) => Ok(Arc::clone(signer)),
        _ => Err(ApiError::new(
            StatusCode::CONFLICT,
            "signer_not_connected",
            text::message("error-signer-not-connected", &[]),
        )),
    })
    .await?;
    let event = blocking_unlocked(move || Ok(signer.sign_planned(unsigned)?)).await?;
    serde_json::from_str::<Value>(&event.as_json())
        .map(Json)
        .map_err(|e| ApiError::internal(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use studio_core::feed::RssImage;

    #[test]
    fn f230_5b_recorded_model_prefers_the_snapshot_of_the_recorded_version() {
        use studio_core::connector::Version;

        let dir = tempfile::tempdir().unwrap();
        let mut workspace = Workspace::open(dir.path()).unwrap();
        let current = Version::new("current");
        let recovery = Version::new("recovery");
        let xml = "<rss><channel><title>Current</title></channel></rss>";
        let model = Feed::read(&studio_core::xml::Document::parse(xml).unwrap()).unwrap();
        for with_current in [true, false] {
            let id = workspace.collection.add_feed(None, None).unwrap();
            workspace
                .collection
                .record_state(id, &model, &current)
                .unwrap();
            if with_current {
                workspace
                    .collection
                    .add_snapshot(id, &current, xml.as_bytes())
                    .unwrap();
            }
            let local = xml.replace("Current", "Local");
            workspace
                .collection
                .add_snapshot(id, &recovery, local.as_bytes())
                .unwrap();
            let title = if with_current { "Current" } else { "Local" };
            assert_eq!(
                recorded_model(&workspace, workspace.library().ok().as_ref(), id)
                    .unwrap()
                    .title
                    .as_deref(),
                Some(title),
                "ADR 0370 item 22. Prefer the recorded version before using the newest snapshot."
            );
        }
    }

    #[test]
    fn new_feed_address_is_new_only_when_the_hosted_value_differs() {
        let url = "https://next.example/feed.xml";
        let draft = Feed {
            new_feed_url: Some(url.to_owned()),
            ..Feed::default()
        };
        let hosted = Feed {
            new_feed_url: Some(url.to_owned()),
            ..Feed::default()
        };
        assert!(!new_feed_address_is_new(Some(&draft), Some(&hosted)));
        assert!(new_feed_address_is_new(Some(&draft), None));
        assert!(!new_feed_address_is_new(None, Some(&hosted)));
    }

    fn demu_feed(url: &str) -> Feed {
        Feed {
            rss_image: Some(RssImage {
                url: Some(url.to_owned()),
                title: Some("Art".to_owned()),
                ..RssImage::default()
            }),
            ..Feed::default()
        }
    }

    #[test]
    fn a_reference_changes_the_rss_image_url_and_keeps_its_other_children() {
        let mut feed = demu_feed("https://a.example/c.png");
        reference_feed(
            &mut feed,
            "https://a.example/c.png",
            "https://b.example/c.png",
        );
        let image = feed.rss_image.unwrap();
        assert_eq!(image.url.as_deref(), Some("https://b.example/c.png"));
        assert_eq!(image.title.as_deref(), Some("Art"));
        assert_eq!(feed.image, None);
    }

    #[test]
    fn a_reference_of_another_address_keeps_the_rss_image() {
        let mut feed = demu_feed("https://a.example/c.png");
        let before = feed.clone();
        reference_feed(
            &mut feed,
            "https://a.example/other.png",
            "https://b.example/x.png",
        );
        assert_eq!(feed, before);
    }

    #[test]
    fn a_dereference_removes_the_full_rss_image() {
        let mut feed = demu_feed("https://a.example/c.png");
        dereference_feed(&mut feed, "https://a.example/c.png");
        assert_eq!(feed.rss_image, None);
    }

    #[test]
    fn a_dereference_of_another_address_keeps_the_rss_image() {
        let mut feed = demu_feed("https://a.example/c.png");
        let before = feed.clone();
        dereference_feed(&mut feed, "https://a.example/other.png");
        assert_eq!(feed, before);
    }
}
