//! The routes `/auth/v1/` and the router of the server (ADR 0204 item 42,
//! ADR 0056 items 4, 7 and 8).

use axum::Router;
use axum::extract::{Path, Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use musicindex_language::Language;
use serde::Deserialize;
use serde_json::json;
use studio_api::{RequestLanguage, ui_router};
use studio_core::signed_request::{self, ExpectedRequest, KIND_HTTP_AUTH};
use studio_core::vault::{MIN_PASSPHRASE_CHARS, OpenVault, VaultMethod, passphrase_strength};

use std::sync::Arc;
use std::time::Instant;

use studio_core::nip46::{Nip46Error, RemoteSigner};
use tokio::sync::OwnedRwLockReadGuard;
use zeroize::Zeroizing;

use crate::accounts::{self, PasskeyRow, SignUpError};
use crate::limits;
use crate::session::{
    self, Resolved, Session, Shared, cleared_cookie, csrf_of, failure, internal, read_json,
    session_cookie,
};
use crate::users::OpenUser;
use crate::webauthn::{self, Expected, WebAuthnError};

/// The router of the server: the UI, the auth routes and the `/api/`
/// layer, under the outer layer.
pub fn server_router(state: &Shared) -> Router {
    let routes: Router = Router::new()
        .route("/auth/v1/session", get(get_session))
        .route("/auth/v1/signup/email", post(sign_up))
        .route("/auth/v1/signin/email", post(sign_in))
        .route("/auth/v1/strength", post(strength))
        .route("/auth/v1/challenge", post(challenge))
        .route("/auth/v1/nostr", post(nostr_sign_in))
        .route("/auth/v1/nostr/open", post(nostr_open))
        .route("/auth/v1/nip46/connect", post(nip46_connect))
        .route("/auth/v1/nip46/unlock", post(nip46_unlock))
        .route("/auth/v1/nip46/method", post(nip46_add_method))
        .route(
            "/auth/v1/nip46/{connection}",
            get(nip46_state).delete(nip46_stop),
        )
        .route("/auth/v1/nip46/{connection}/signin", post(nip46_sign_in))
        .route("/auth/v1/recovery", post(recovery_sign_in))
        .route("/auth/v1/passkey/options", post(passkey_sign_in_options))
        .route("/auth/v1/passkey", post(passkey_sign_in))
        .route("/auth/v1/passkeys/options", post(passkey_add_options))
        .route("/auth/v1/passkeys", get(passkey_list).post(passkey_add))
        .route(
            "/auth/v1/passkeys/{credential_id}",
            axum::routing::delete(passkey_remove),
        )
        .route("/auth/v1/import", post(crate::import::start))
        .route(
            "/auth/v1/import/{upload}",
            get(crate::import::status).delete(crate::import::cancel),
        )
        .route(
            "/auth/v1/import/{upload}/parts/{n}",
            axum::routing::put(crate::import::put_part).layer(
                axum::extract::DefaultBodyLimit::max(
                    usize::try_from(studio_api::IMPORT_PART_SIZE).unwrap_or(usize::MAX),
                ),
            ),
        )
        .route("/auth/v1/import/{upload}/check", post(crate::import::check))
        .route("/auth/v1/import/{upload}/open", post(crate::import::open))
        .route(
            "/auth/v1/import-notice/close",
            post(crate::import::close_notice),
        )
        .route("/auth/v1/signout", post(sign_out))
        .route("/auth/v1/account/delete", post(delete_account))
        // A wildcard route would add a path parameter to the request, and the
        // routes of the user would then read two parameters. A fallback adds none.
        .fallback(session::dispatch)
        .with_state(state.clone())
        .layer(middleware::from_fn(session::finish_derivation))
        .layer(middleware::from_fn(studio_api::errors_in_language));
    ui_router()
        .merge(routes)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            session::outer,
        ))
        .layer(middleware::map_response(studio_api::no_referrer))
}

/// Add the cookie header to a response.
fn with_cookie(mut response: Response, cookie: &str) -> Response {
    if let Ok(value) = HeaderValue::from_str(cookie) {
        response.headers_mut().append(header::SET_COOKIE, value);
    }
    response
}

/// An email address in lowercase with no space at the start or the end
/// (ADR 0204 item 30). Gives `None` when it is not an address.
pub(crate) fn normalize_email(email: &str) -> Option<String> {
    let email = email.trim().to_lowercase();
    let (name, host) = email.split_once('@')?;
    let valid = !name.is_empty()
        && !host.is_empty()
        && !host.contains('@')
        && email.len() <= 254
        && !email.chars().any(|c| c.is_whitespace() || c.is_control());
    valid.then_some(email)
}

fn sign_in_log_line(method: &str, code: &str, account: Option<i64>) -> String {
    let account = account.map_or_else(|| "none".to_owned(), |id| id.to_string());
    format!("studio-server: sign-in failed: method={method} code={code} account={account}")
}

async fn log_sign_in_failure(method: &str, account: Option<i64>, response: Response) -> Response {
    let (response, line) = sign_in_response_and_log(method, account, response).await;
    if let Some(line) = line {
        eprintln!("{line}");
    }
    response
}

async fn sign_in_response_and_log(
    method: &str,
    account: Option<i64>,
    response: Response,
) -> (Response, Option<String>) {
    if response.status().is_success() || response.status() == StatusCode::TOO_MANY_REQUESTS {
        return (response, None);
    }
    let (parts, body) = response.into_parts();
    let Ok(bytes) = axum::body::to_bytes(body, usize::MAX).await else {
        return (
            internal("the server cannot read the sign-in response"),
            None,
        );
    };
    let line = serde_json::from_slice::<serde_json::Value>(&bytes)
        .ok()
        .and_then(|body| {
            let code = body["error"]["code"].as_str()?;
            (code != "busy").then(|| sign_in_log_line(method, code, account))
        });
    (
        Response::from_parts(parts, axum::body::Body::from(bytes)),
        line,
    )
}

fn sign_in_failed() -> Response {
    failure(
        StatusCode::UNAUTHORIZED,
        "sign_in_failed",
        "the email address or the passphrase is not correct",
    )
}

/// Make a session, and give the response with its cookie.
pub(crate) fn start_session(
    state: &Shared,
    account_id: i64,
    status: StatusCode,
    body: serde_json::Value,
) -> Response {
    start_session_with(state, account_id, false, status, body)
}

/// A NIP-46 signer that signed the sign-in event. The new session keeps it.
pub(crate) struct SignerLink {
    /// The connection ID. The ID stops working when the session starts.
    pub(crate) connection: String,
    pub(crate) signer: Arc<RemoteSigner>,
}

/// Make a session with or without the limit of a recovery sign-in, and
/// give the response with its cookie.
fn start_session_with(
    state: &Shared,
    account_id: i64,
    restricted: bool,
    status: StatusCode,
    body: serde_json::Value,
) -> Response {
    start_session_full(state, account_id, restricted, None, status, body)
}

/// The same as `start_session_with`. A signer link moves the NIP-46 signer
/// to the new session.
pub(crate) fn start_session_full(
    state: &Shared,
    account_id: i64,
    restricted: bool,
    link: Option<SignerLink>,
    status: StatusCode,
    mut body: serde_json::Value,
) -> Response {
    let Ok(token) = accounts::random_hex(32) else {
        return internal("the random source is not available");
    };
    let hash = accounts::sha256_hex(&token);
    if state
        .accounts
        .create_session(&hash, account_id, restricted)
        .is_err()
    {
        return internal("the account database failed");
    }
    if let Some(link) = link {
        state
            .nip46
            .bind(&link.connection, &hash, account_id, link.signer);
    }
    body["csrf"] = json!(csrf_of(&token));
    with_cookie(
        (status, axum::Json(body)).into_response(),
        &session_cookie(&token),
    )
}

async fn get_session(State(state): State<Shared>, request: Request) -> Response {
    let resolved = match session::resolve(&state, request.headers()).await {
        Ok(resolved) => resolved,
        Err(response) => return response,
    };
    let signed_out = || {
        axum::Json(json!({
            "mode": "server",
            "signup": state.signup.name(),
            "signed_in": false,
            "methods": ["email", "signer", "remote", "passkey"],
        }))
        .into_response()
    };
    let Resolved::Active(session) = resolved else {
        return signed_out();
    };
    let (Ok(identity), Ok(Some(folder))) = (
        identity_of(&state, session.account_id),
        state.accounts.folder_of(session.account_id),
    ) else {
        return signed_out();
    };
    let Some((email, pubkey)) = identity else {
        return signed_out();
    };
    let user = match state.users.get(session.account_id, &folder).await {
        Ok(user) => user,
        Err(error) => return error.into_response(),
    };
    let vault = match user.handle.vault_state().await {
        Ok(vault) => vault,
        Err(error) => return error.into_response(),
    };
    let Ok(passkeys) = state.accounts.passkeys_of(session.account_id) else {
        return internal("the account database failed");
    };
    axum::Json(json!({
        "mode": "server",
        "signed_in": true,
        "passkeys": passkeys.len(),
        "csrf": csrf_of(&session.token),
        "email": email,
        "pubkey": pubkey,
        "vault": vault,
        "recovery": session.restricted,
        "signer": state.nip46.has_signer(&accounts::sha256_hex(&session.token)),
        // The account came from an import, and the user has not added a
        // passkey or closed the notice (ADR 0262 item 14).
        "imported": passkeys.is_empty()
            && state.accounts.has_import_notice(session.account_id).unwrap_or(false),
    }))
    .into_response()
}

/// The email address and the Nostr public key of an account.
type Identity = (Option<String>, Option<String>);

/// The email address and the Nostr public key of an account. One of them
/// is `None`. The outer `None` means that the account does not exist.
fn identity_of(state: &Shared, account_id: i64) -> Result<Option<Identity>, String> {
    let email = state.accounts.email_of(account_id)?;
    let pubkey = state.accounts.pubkey_of(account_id)?;
    Ok((email.is_some() || pubkey.is_some()).then_some((email, pubkey)))
}

#[derive(Deserialize)]
struct SignUp {
    email: String,
    passphrase: Zeroizing<String>,
    #[serde(default)]
    invite: Option<String>,
    #[serde(default)]
    recovery_key: bool,
}

async fn sign_up(State(state): State<Shared>, request: Request) -> Response {
    let mut log_account = None;
    let response = sign_up_with_log(State(state), request, &mut log_account).await;
    log_sign_in_failure("email", log_account, response).await
}

async fn sign_up_with_log(
    State(state): State<Shared>,
    request: Request,
    log_account: &mut Option<i64>,
) -> Response {
    let body: SignUp = match read_json(request).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    let invite = match state.signup {
        crate::config::Signup::Open => None,
        crate::config::Signup::Invite => {
            match body
                .invite
                .as_deref()
                .map(str::trim)
                .filter(|c| !c.is_empty())
            {
                Some(code) => Some(code.to_owned()),
                None => return invite_required(),
            }
        }
    };
    let Some(email) = normalize_email(&body.email) else {
        return failure(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_email",
            "give an email address",
        );
    };
    // The check comes first, so that a weak passphrase does not use the invite.
    let strength = passphrase_strength(&body.passphrase, Language::En);
    if !strength.acceptable {
        return if strength.chars < MIN_PASSPHRASE_CHARS {
            failure(
                StatusCode::UNPROCESSABLE_ENTITY,
                "passphrase_too_short",
                "the passphrase is too short",
            )
        } else {
            failure(
                StatusCode::UNPROCESSABLE_ENTITY,
                "passphrase_too_weak",
                "the passphrase is too weak",
            )
        };
    }
    // The Argon2id derivation of the new vault needs a permit. The request
    // waits before it uses the invite (ADR 0204 item 44).
    let _permit = match limits::derivation_permit(&state).await {
        Ok(permit) => permit,
        Err(response) => return response,
    };
    let Ok(folder) = accounts::random_hex(16) else {
        return internal("the random source is not available");
    };
    let account_id = match state.accounts.sign_up(invite.as_deref(), &email, &folder) {
        Ok(id) => id,
        Err(SignUpError::InviteRequired) => return invite_required(),
        Err(SignUpError::EmailInUse) => {
            *log_account = state
                .accounts
                .account_by_email(&email)
                .ok()
                .flatten()
                .map(|(id, _)| id);
            return failure(
                StatusCode::CONFLICT,
                "email_in_use",
                "another account has this email address",
            );
        }
        Err(SignUpError::Database(_)) => return internal("the account database failed"),
    };
    *log_account = Some(account_id);
    let _sign_in = state.users.begin_sign_in(account_id).await;
    match make_user(&state, account_id, &folder, &body).await {
        Ok(recovery_key) => start_session(
            &state,
            account_id,
            StatusCode::CREATED,
            json!({ "recovery_key": recovery_key }),
        ),
        Err(response) => {
            // Remove the half-made account, and give the invite back.
            state.users.forget(account_id).await;
            let _ = state.accounts.undo_sign_up(account_id, invite.as_deref());
            let _ = std::fs::remove_dir_all(state.users.folder_path(&folder));
            response
        }
    }
}

pub(crate) fn invite_required() -> Response {
    failure(
        StatusCode::FORBIDDEN,
        "invite_required",
        "sign-up needs an unused invite code",
    )
}

/// Open the new user, give it the library folder and make its vault.
async fn make_user(
    state: &Shared,
    account_id: i64,
    folder: &str,
    body: &SignUp,
) -> Result<Option<String>, Response> {
    let user = state
        .users
        .get(account_id, folder)
        .await
        .map_err(IntoResponse::into_response)?;
    let library = state.users.folder_path(folder).join("library");
    user.handle
        .set_library_root(&library)
        .await
        .map_err(IntoResponse::into_response)?;
    user.handle
        .create_vault(Some(&body.passphrase), body.recovery_key)
        .await
        .map_err(IntoResponse::into_response)
}

#[derive(Deserialize)]
struct SignIn {
    email: String,
    passphrase: Zeroizing<String>,
}

async fn sign_in(State(state): State<Shared>, request: Request) -> Response {
    let mut log_account = None;
    let response = sign_in_with_log(State(state), request, &mut log_account).await;
    log_sign_in_failure("email", log_account, response).await
}

fn sign_in_account_key(folder: &str) -> String {
    // SQLite can give the ID of a deleted account to a new account.
    format!("folder:{folder}")
}

/// True when the account still has the folder. SQLite can give the ID of a
/// deleted account to a new account, so the ID alone is not sufficient.
fn account_has_folder(state: &Shared, account_id: i64, folder: &str) -> Result<bool, Response> {
    state
        .accounts
        .folder_of(account_id)
        .map(|current| current.as_deref() == Some(folder))
        .map_err(|_| internal("the account database failed"))
}

/// Open the workspace for a sign-in. Gives `None` when the account was
/// deleted after the caller read its folder.
async fn open_for_sign_in(
    state: &Shared,
    account_id: i64,
    folder: &str,
) -> Result<Option<(OpenUser, OwnedRwLockReadGuard<()>)>, Response> {
    state
        .users
        .get_for_sign_in(account_id, folder, || {
            account_has_folder(state, account_id, folder)
        })
        .await
}

async fn sign_in_with_log(
    State(state): State<Shared>,
    request: Request,
    log_account: &mut Option<i64>,
) -> Response {
    let address = limits::client_address(state.client_header.as_deref(), &request);
    let body: SignIn = match read_json(request).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    let email = normalize_email(&body.email);
    let found = match &email {
        Some(email) => match state.accounts.account_by_email(email) {
            Ok(found) => found,
            Err(_) => return internal("the account database failed"),
        },
        None => None,
    };
    // The same limit applies to an unknown email address. A text that is not
    // an email address names no account.
    let account_key = match (&found, &email) {
        (Some((_, folder)), _) => Some(sign_in_account_key(folder)),
        (None, Some(email)) => Some(format!("email:{email}")),
        (None, None) => None,
    };
    let _permit = match limits::sign_in_permit(&state, account_key.as_deref(), &address).await {
        Ok(permit) => permit,
        Err(response) => return response,
    };
    let failed = || {
        state.attempts.record(account_key.as_deref(), &address);
        sign_in_failed()
    };
    let Some((account_id, folder)) = found else {
        // Do the same work as for a known address (ADR 0056 item 8).
        let dummy = state.dummy_wrapper.clone();
        let passphrase = body.passphrase;
        let _ = tokio::task::spawn_blocking(move || dummy.open_with_passphrase(&passphrase)).await;
        return failed();
    };
    *log_account = Some(account_id);
    let (user, _sign_in) = match open_for_sign_in(&state, account_id, &folder).await {
        Ok(Some(user)) => user,
        Ok(None) => return failed(),
        Err(response) => return response,
    };
    if let Err(error) = user.handle.unlock_with_passphrase(&body.passphrase).await {
        let response = error.into_response();
        // A wrong passphrase gives 422, and a missing vault gives 404.
        return match response.status() {
            StatusCode::UNPROCESSABLE_ENTITY | StatusCode::NOT_FOUND => failed(),
            _ => internal("the vault could not be opened"),
        };
    }
    let vault = match user.handle.vault_state().await {
        Ok(vault) => vault,
        Err(error) => return error.into_response(),
    };
    start_session(
        &state,
        account_id,
        StatusCode::OK,
        json!({ "email": email, "vault": vault }),
    )
}

async fn sign_out(State(state): State<Shared>, request: Request) -> Response {
    if let Ok(Resolved::Active(session)) = session::resolve(&state, request.headers()).await {
        let hash = accounts::sha256_hex(&session.token);
        let _ = state.accounts.delete_session(&hash);
        let gone = state.nip46.remove_session(&hash);
        crate::session::forget_signers(&state, gone).await;
        // The last session of the user ends here, so the vault locks
        // (ADR 0204 item 38).
        session::lock_if_no_session(&state, session.account_id).await;
    }
    with_cookie(
        axum::Json(json!({ "signed_in": false })).into_response(),
        &cleared_cookie(),
    )
}

#[derive(Deserialize)]
struct DeleteAccount {
    confirm: String,
}

/// Delete the account of the session (ADR 0204 item 31). The vault must be
/// open, and the body repeats the email address of the account.
async fn delete_account(State(state): State<Shared>, request: Request) -> Response {
    let session = match session::active_session(&state, request.headers()).await {
        Ok(session) => session,
        Err(response) => return response,
    };
    if let Err(response) = session::check_csrf(&session, request.headers()) {
        return response;
    }
    if let Err(response) =
        session::check_restricted(&session, request.method(), request.uri().path())
    {
        return response;
    }
    let headers = request.headers().clone();
    let body: DeleteAccount = match read_json(request).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    let (Ok(Some((email, pubkey))), Ok(Some(folder))) = (
        identity_of(&state, session.account_id),
        state.accounts.folder_of(session.account_id),
    ) else {
        return failure(
            StatusCode::UNAUTHORIZED,
            "session_required",
            "the account does not exist",
        );
    };
    // An email account confirms with its address. A Nostr account confirms
    // with its `npub` (task 034d).
    let confirmed = match (email, pubkey) {
        (Some(email), _) => body.confirm.trim().to_lowercase() == email,
        (None, Some(pubkey)) => {
            use nostr::prelude::FromBech32;
            nostr::prelude::PublicKey::from_bech32(body.confirm.trim())
                .is_ok_and(|key| key.to_hex() == pubkey)
        }
        (None, None) => false,
    };
    if !confirmed {
        return failure(
            StatusCode::UNPROCESSABLE_ENTITY,
            "confirm_mismatch",
            "the confirmation is not the email address or the public key of the account",
        );
    }
    // No sign-in can give a session for this account ID during the deletion.
    let _removal = state.users.begin_removal(session.account_id).await;
    // A different request can delete the account before this guard starts. The
    // session ends with its account, and a new account cannot get it.
    if let Err(response) = session::active_session(&state, &headers).await {
        return response;
    }
    let user = match state.users.get(session.account_id, &folder).await {
        Ok(user) => user,
        Err(error) => return error.into_response(),
    };
    // ADR 0106 item 2: the deletion needs an unlock in the last 5 minutes.
    if let Err(error) = user.handle.require_recent_unlock().await {
        return error.into_response();
    }
    #[cfg(test)]
    crate::users::Users::pause_for_test(&state.users.removal_pause).await;
    if state.accounts.delete_account(session.account_id).is_err() {
        return internal("the account database failed");
    }
    state.nostr_signins.remove_account(session.account_id);
    // The account is gone, so no request can reach the user. A folder that
    // stays on the disk is an operator task and not an error for the user.
    if let Err(error) = user.handle.delete_folder().await {
        // The server records the folder, and it tries again at each start
        // (task 072c item 3).
        eprintln!("studio-server: the user folder {folder} was not removed: {error:?}");
        let _ = state.accounts.add_leftover_folder(&folder);
    }
    state.users.forget(session.account_id).await;
    let gone = state.nip46.remove_account(session.account_id);
    crate::session::forget_signers(&state, gone).await;
    with_cookie(StatusCode::NO_CONTENT.into_response(), &cleared_cookie())
}

#[derive(Deserialize)]
struct Strength {
    passphrase: Zeroizing<String>,
}

/// The strength of a passphrase for the sign-up page, before the user has a
/// session (ADR 0018). The result is the same as the result of the vault
/// route of the desktop. The route does no Argon2id work. It refuses a
/// client address that has too many failed sign-ins, and it counts no failure.
async fn strength(
    State(state): State<Shared>,
    RequestLanguage(language): RequestLanguage,
    request: Request,
) -> Response {
    let address = limits::client_address(state.client_header.as_deref(), &request);
    if state.attempts.address_blocked(&address) {
        return limits::too_many_attempts();
    }
    let body: Strength = match read_json(request).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    axum::Json(passphrase_strength(&body.passphrase, language)).into_response()
}

/// Give a challenge for a sign-in event (ADR 0056 item 5).
async fn challenge(State(state): State<Shared>, request: Request) -> Response {
    let address = limits::client_address(state.client_header.as_deref(), &request);
    if !state.challenges.allow(&address) {
        return limits::too_many_attempts();
    }
    match state.accounts.create_challenge() {
        Ok(Some((challenge, expires_at))) => axum::Json(json!({
            "challenge": challenge,
            "expires_at": expires_at,
        }))
        .into_response(),
        Ok(None) => limits::too_many_attempts(),
        Err(_) => internal("the account database failed"),
    }
}

#[derive(Deserialize)]
struct NostrSignIn {
    event: serde_json::Value,
    #[serde(default)]
    invite: Option<String>,
    #[serde(default)]
    recovery_key: bool,
}

fn event_invalid() -> Response {
    failure(
        StatusCode::UNAUTHORIZED,
        "event_invalid",
        "the sign-in event is not correct",
    )
}

fn challenge_invalid() -> Response {
    failure(
        StatusCode::UNAUTHORIZED,
        "challenge_invalid",
        "the challenge is missing, used or expired",
    )
}

/// The first value of the tag `name`.
fn tag_value<'a>(event: &'a nostr::prelude::Event, name: &str) -> Option<&'a str> {
    event.tags.iter().find_map(|tag| match tag.as_slice() {
        [first, value, ..] if first == name => Some(value.as_str()),
        _ => None,
    })
}

/// Check the kind, the ID, the signature, the tags and the time of a
/// sign-in event (ADR 0056 item 6). The check is the shared function of the
/// signed requests of apps (ADR 0110 item 13). The sign-in event is in the
/// body, so it cannot hold the hash of the body, and the payload check is
/// off. Gives the challenge of the event.
fn check_event<'a>(state: &Shared, event: &'a nostr::prelude::Event) -> Option<&'a str> {
    let url = format!("{}/auth/v1/nostr", state.origin.text);
    let expected = ExpectedRequest {
        url: &url,
        method: "POST",
        body: None,
        now: accounts::now().unsigned_abs(),
    };
    signed_request::check(event, &expected).ok()?;
    tag_value(event, "challenge")
}

/// Sign up or sign in with a NIP-07 signer (ADR 0056 items 5, 6, 9 and 11).
async fn nostr_sign_in(State(state): State<Shared>, request: Request) -> Response {
    let mut log_account = None;
    let response = nostr_sign_in_with_log(State(state), request, &mut log_account).await;
    log_sign_in_failure("nostr", log_account, response).await
}

async fn nostr_sign_in_with_log(
    State(state): State<Shared>,
    request: Request,
    log_account: &mut Option<i64>,
) -> Response {
    let address = limits::client_address(state.client_header.as_deref(), &request);
    let body: NostrSignIn = match read_json(request).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    let event = serde_json::from_value::<nostr::prelude::Event>(body.event).ok();
    complete_nostr(
        &state,
        &address,
        event,
        body.invite.as_deref(),
        body.recovery_key,
        None,
        log_account,
    )
    .await
}

/// The steps that both Nostr sign-ins share: the counters, the checks of
/// the event, the challenge that works one time, and the sign-in or the
/// sign-up of the key. A NIP-07 sign-in and a NIP-46 sign-in call it. A
/// signer link means that the signer is a NIP-46 signer. The server then
/// keeps it for the session, and a new account gets its Nostr wrapper from it.
async fn complete_nostr(
    state: &Shared,
    address: &str,
    event: Option<nostr::prelude::Event>,
    invite: Option<&str>,
    recovery_key: bool,
    link: Option<SignerLink>,
    log_account: &mut Option<i64>,
) -> Response {
    // Count a failure for the account only if the event is a correct sign-in
    // event of this server. A third party can send a different public event
    // of the same key.
    let checked = event
        .as_ref()
        .and_then(|event| check_event(state, event).map(|challenge| (event, challenge)));
    let Some((event, challenge)) = checked else {
        if state.attempts.address_blocked(address) {
            return limits::too_many_attempts();
        }
        state.attempts.record_address_failure(address);
        return event_invalid();
    };
    let pubkey = event.pubkey.to_hex();
    let Ok(known) = state.accounts.account_by_pubkey(&pubkey) else {
        return internal("the account database failed");
    };
    *log_account = known.as_ref().map(|(account_id, _)| *account_id);
    let account_key = known
        .as_ref()
        .map_or_else(|| pubkey.clone(), |(_, folder)| sign_in_account_key(folder));
    if state.attempts.blocked(&account_key, address) {
        return limits::too_many_attempts();
    }
    let failed = |response: Response| {
        state.attempts.record_failure(&account_key, address);
        response
    };
    // The server removes the challenge after the checks, so that a wrong
    // event does not use a challenge.
    match state.accounts.take_challenge(challenge) {
        Ok(true) => {}
        Ok(false) => return failed(challenge_invalid()),
        Err(_) => return internal("the account database failed"),
    }
    if let Some((account_id, folder)) = known {
        let response = nostr_known(state, account_id, &folder, &pubkey, link).await;
        if response.status() == StatusCode::UNAUTHORIZED {
            return failed(response);
        }
        return response;
    }
    nostr_new(state, &pubkey, invite, recovery_key, link, log_account).await
}

fn vault_sign_in_failed() -> Response {
    failure(
        StatusCode::UNAUTHORIZED,
        "sign_in_vault_failed",
        "the sign-in method does not open the vault. Use the Recovery Key",
    )
}

/// A proved key must also open the vault before the session starts.
async fn nostr_known(
    state: &Shared,
    account_id: i64,
    folder: &str,
    pubkey: &str,
    link: Option<SignerLink>,
) -> Response {
    let (user, _sign_in) = match open_for_sign_in(state, account_id, folder).await {
        Ok(Some(user)) => user,
        Ok(None) => return challenge_invalid(),
        Err(response) => return response,
    };
    let expected = match user.handle.sign_in_vault_file().await {
        Ok(file) => file,
        Err(error) => return error.into_response(),
    };
    let ciphertext = expected
        .as_ref()
        .and_then(|file| file.nostr_ciphertext(pubkey));
    let incomplete = expected.as_ref().is_none_or(|file| {
        file.ids().next().is_none()
            && file
                .methods()
                .iter()
                .all(|method| matches!(method, VaultMethod::Recovery))
    });
    let mut replacement = None;
    let mut recovery = None;
    if ciphertext.is_none() {
        if !incomplete {
            return vault_sign_in_failed();
        }
        let (vault, key) = match new_signer_vault() {
            Ok(made) => made,
            Err(response) => return response,
        };
        replacement = Some(vault);
        recovery = Some(key);
    }
    if let Some(link) = link {
        if let Some(mut vault) = replacement {
            let Ok(ciphertext) =
                signer_ciphertext(vault.key_for_signer(), &link.signer, pubkey).await
            else {
                return vault_sign_in_failed();
            };
            vault.add_nostr_wrapper(pubkey, &ciphertext);
            if let Err(error) = user.handle.complete_signer_sign_up(expected, vault).await {
                return error.into_response();
            }
        } else {
            let Some(ciphertext) = ciphertext.map(str::to_owned) else {
                return vault_sign_in_failed();
            };
            let Ok(plain) = decrypt_signer_key(&link.signer, pubkey, &ciphertext).await else {
                return vault_sign_in_failed();
            };
            let Some(expected) = expected else {
                return vault_sign_in_failed();
            };
            if user
                .handle
                .open_sign_in_vault(expected, &plain)
                .await
                .is_err()
            {
                return vault_sign_in_failed();
            }
        }
        if let Err(error) = user
            .handle
            .set_remote_signer(Arc::clone(&link.signer))
            .await
        {
            return error.into_response();
        }
        return start_session_full(
            state,
            account_id,
            false,
            Some(link),
            StatusCode::OK,
            json!({ "new_account": false, "recovery_key": recovery.as_deref(),
                "recovery_replaced": recovery.is_some(), "vault": "open" }),
        );
    }
    let key = replacement.as_ref().map(OpenVault::key_for_signer);
    let ciphertext = ciphertext.map(str::to_owned);
    let pending = crate::nostr_signins::Pending {
        account_id,
        folder: folder.to_owned(),
        pubkey: pubkey.to_owned(),
        expected,
        replacement,
        recovery,
        expires_at: accounts::now() + accounts::CHALLENGE_SECONDS,
    };
    let Ok(token) = state.nostr_signins.insert(pending) else {
        return internal("the sign-in token could not be made");
    };
    axum::Json(json!({ "sign_in_token": token, "ciphertext": ciphertext,
        "key": key.as_deref(), "pubkey": pubkey }))
    .into_response()
}

fn new_signer_vault() -> Result<(OpenVault, Zeroizing<String>), Response> {
    let mut vault =
        OpenVault::create_with_no_wrapper().map_err(|_| internal("the vault could not be made"))?;
    let recovery = vault
        .add_recovery_key()
        .map_err(|_| internal("the recovery wrapper could not be made"))?;
    Ok((vault, Zeroizing::new(recovery.as_str().to_owned())))
}

#[derive(Deserialize)]
struct NostrOpen {
    sign_in_token: Zeroizing<String>,
    key: Zeroizing<String>,
    ciphertext: Option<String>,
}

async fn nostr_open(State(state): State<Shared>, request: Request) -> Response {
    let mut log_account = None;
    let response = nostr_open_with_log(&state, request, &mut log_account).await;
    log_sign_in_failure("nostr", log_account, response).await
}

async fn nostr_open_with_log(
    state: &Shared,
    request: Request,
    log_account: &mut Option<i64>,
) -> Response {
    let address = limits::client_address(state.client_header.as_deref(), &request);
    let body: NostrOpen = match read_json(request).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    if state.attempts.address_blocked(&address) {
        return limits::too_many_attempts();
    }
    let Some(mut pending) = state.nostr_signins.take(&body.sign_in_token) else {
        state.attempts.record_address_failure(&address);
        return challenge_invalid();
    };
    *log_account = Some(pending.account_id);
    // SQLite can use a deleted account ID again, so the server checks the proved identity
    // before it opens the folder.
    match state.accounts.account_by_pubkey(&pending.pubkey) {
        Ok(Some((id, folder))) if id == pending.account_id && folder == pending.folder => {}
        Ok(_) => return challenge_invalid(),
        Err(_) => return internal("the account database failed"),
    }
    let account_key = sign_in_account_key(&pending.folder);
    if state.attempts.blocked(&account_key, &address) {
        return limits::too_many_attempts();
    }
    let failed = || {
        state.attempts.record_failure(&account_key, &address);
        vault_sign_in_failed()
    };
    let opened = open_for_sign_in(state, pending.account_id, &pending.folder).await;
    let (user, _sign_in) = match opened {
        Ok(Some(user)) => user,
        Ok(None) => return challenge_invalid(),
        Err(response) => return response,
    };
    if let Some(mut vault) = pending.replacement.take() {
        if vault.file().clone().open_with_key(&body.key).is_err() {
            return failed();
        }
        let Some(ciphertext) = body.ciphertext.filter(|value| !value.is_empty()) else {
            return failed();
        };
        vault.add_nostr_wrapper(&pending.pubkey, &ciphertext);
        if let Err(error) = user
            .handle
            .complete_signer_sign_up(pending.expected, vault)
            .await
        {
            return error.into_response();
        }
    } else {
        let Some(expected) = pending.expected else {
            return failed();
        };
        if user
            .handle
            .open_sign_in_vault(expected, &body.key)
            .await
            .is_err()
        {
            return failed();
        }
    }
    start_session(
        state,
        pending.account_id,
        StatusCode::OK,
        json!({ "new_account": false, "recovery_key": pending.recovery.as_deref(),
            "recovery_replaced": pending.recovery.is_some(), "vault": "open" }),
    )
}

/// The sign-up of an unknown key. The rules of the email sign-up apply.
async fn nostr_new(
    state: &Shared,
    pubkey: &str,
    invite: Option<&str>,
    recovery_key: bool,
    link: Option<SignerLink>,
    log_account: &mut Option<i64>,
) -> Response {
    let invite = match state.signup {
        crate::config::Signup::Open => None,
        crate::config::Signup::Invite => match invite.map(str::trim).filter(|c| !c.is_empty()) {
            Some(code) => Some(code.to_owned()),
            None => return invite_required(),
        },
    };
    // The recovery key uses an Argon2id derivation, and it needs a permit.
    let _permit = if recovery_key {
        match limits::derivation_permit(state).await {
            Ok(permit) => Some(permit),
            Err(response) => return response,
        }
    } else {
        None
    };
    let Ok(folder) = accounts::random_hex(16) else {
        return internal("the random source is not available");
    };
    let account_id = match state
        .accounts
        .sign_up_nostr(invite.as_deref(), pubkey, &folder)
    {
        Ok(id) => id,
        Err(SignUpError::InviteRequired) => return invite_required(),
        Err(SignUpError::EmailInUse) => {
            *log_account = state
                .accounts
                .account_by_pubkey(pubkey)
                .ok()
                .flatten()
                .map(|(id, _)| id);
            return failure(
                StatusCode::CONFLICT,
                "pubkey_in_use",
                "another account has this public key",
            );
        }
        Err(SignUpError::Database(_)) => return internal("the account database failed"),
    };
    *log_account = Some(account_id);
    let _sign_in = state.users.begin_sign_in(account_id).await;
    let made = async {
        let user = state
            .users
            .get(account_id, &folder)
            .await
            .map_err(IntoResponse::into_response)?;
        user.handle
            .set_library_root(&state.users.folder_path(&folder).join("library"))
            .await
            .map_err(IntoResponse::into_response)?;
        let recovery = user
            .handle
            .create_vault(None, recovery_key)
            .await
            .map_err(IntoResponse::into_response)?;
        // The vault stays open after a sign-up. A NIP-46 signer encrypts the
        // vault key, and the server keeps the result as the Nostr wrapper.
        if let Some(link) = &link {
            add_signer_wrapper(&user.handle, &link.signer, pubkey).await?;
            // The review sheet signs a write with this signer (ADR 0056
            // item 17).
            user.handle
                .set_remote_signer(Arc::clone(&link.signer))
                .await
                .map_err(IntoResponse::into_response)?;
        }
        Ok(recovery)
    }
    .await;
    match made {
        Ok(recovery) => start_session_full(
            state,
            account_id,
            false,
            link,
            StatusCode::CREATED,
            json!({ "new_account": true, "recovery_key": recovery, "vault": "open" }),
        ),
        Err(response) => {
            state.users.forget(account_id).await;
            let _ = state.accounts.undo_sign_up(account_id, invite.as_deref());
            let _ = std::fs::remove_dir_all(state.users.folder_path(&folder));
            response
        }
    }
}

/// How long a state request waits for a change (task 035c).
const NIP46_POLL: std::time::Duration = if cfg!(test) {
    std::time::Duration::from_secs(1)
} else {
    std::time::Duration::from_secs(25)
};

/// The error code of a NIP-46 error. The text names no secret.
fn nip46_code(error: &Nip46Error) -> &'static str {
    match error {
        Nip46Error::NotPublic(_) => "address_not_public",
        Nip46Error::Timeout => "signer_timeout",
        Nip46Error::Unavailable => "signer_unavailable",
        Nip46Error::InvalidAddress => "bunker_invalid",
        Nip46Error::Rejected(_) => "signer_rejected",
        Nip46Error::Invalid(_) => "signer_invalid",
    }
}

/// The response for a NIP-46 error (task 035c).
fn nip46_failure(error: &Nip46Error) -> Response {
    let (status, message) = match error {
        Nip46Error::NotPublic(message) => (StatusCode::UNPROCESSABLE_ENTITY, message.as_str()),
        Nip46Error::Timeout => (
            StatusCode::GATEWAY_TIMEOUT,
            "the signer gave no answer in time",
        ),
        Nip46Error::Unavailable => (
            StatusCode::BAD_GATEWAY,
            "Studio cannot reach the relay of the signer",
        ),
        Nip46Error::InvalidAddress => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "the bunker address is not correct",
        ),
        Nip46Error::Rejected(_) => (StatusCode::FORBIDDEN, "the signer refused the request"),
        Nip46Error::Invalid(_) => (StatusCode::BAD_GATEWAY, "the signer gave a wrong answer"),
    };
    failure(status, nip46_code(error), message)
}

/// Run a blocking call to a signer on a blocking thread. No lock of the
/// server is held during the call.
pub(crate) async fn blocking_signer<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, Nip46Error> + Send + 'static,
) -> Result<T, Response> {
    match tokio::task::spawn_blocking(work).await {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => Err(nip46_failure(&error)),
        Err(_) => Err(internal("the signer task failed")),
    }
}

/// Ask the signer to encrypt the vault key to the public key of the user,
/// and keep the result as the Nostr wrapper. The vault must be open. The
/// vault key goes to the signer only, inside the NIP-44 message.
async fn add_signer_wrapper(
    handle: &studio_api::WorkspaceHandle,
    signer: &Arc<RemoteSigner>,
    pubkey_hex: &str,
) -> Result<(), Response> {
    let key = handle
        .signer_key()
        .await
        .map_err(IntoResponse::into_response)?;
    let ciphertext = signer_ciphertext(key, signer, pubkey_hex).await?;
    handle
        .add_nostr_wrapper(pubkey_hex, &ciphertext)
        .await
        .map_err(IntoResponse::into_response)
}

async fn signer_ciphertext(
    key: Zeroizing<String>,
    signer: &Arc<RemoteSigner>,
    pubkey_hex: &str,
) -> Result<String, Response> {
    let pubkey = nostr::prelude::PublicKey::from_hex(pubkey_hex)
        .map_err(|_| internal("the public key is not correct"))?;
    let signer = Arc::clone(signer);
    // The signer must decrypt the ciphertext to the same vault key. Else the
    // wrapper could lock the user out of the vault. Any failure here gives
    // 502 `signer_invalid`, and the caller does not keep the wrapper.
    let invalid = || {
        nip46_failure(&Nip46Error::Invalid(
            "the signer did not return the vault key",
        ))
    };
    let (ciphertext, same) = blocking_signer(move || {
        let ciphertext = signer.nip44_encrypt(&pubkey, &key)?;
        let plain = signer.nip44_decrypt(&pubkey, &ciphertext)?;
        Ok((ciphertext, session::same(&plain, &key)))
    })
    .await
    .map_err(|_| invalid())?;
    if !same {
        return Err(invalid());
    }
    Ok(ciphertext)
}

async fn decrypt_signer_key(
    signer: &Arc<RemoteSigner>,
    pubkey: &str,
    ciphertext: &str,
) -> Result<Zeroizing<String>, Response> {
    let key = nostr::prelude::PublicKey::from_hex(pubkey)
        .map_err(|_| internal("the public key is not correct"))?;
    let signer = Arc::clone(signer);
    let ciphertext = ciphertext.to_owned();
    blocking_signer(move || {
        if signer.get_public_key()? != key {
            return Err(Nip46Error::Invalid("the signer has a different key"));
        }
        signer.nip44_decrypt(&key, &ciphertext)
    })
    .await
}

#[derive(Deserialize)]
struct Nip46Connect {
    #[serde(default)]
    bunker: Option<Zeroizing<String>>,
}

/// Start a NIP-46 connection: a `nostrconnect://` address with no body
/// field, or a `bunker://` address (ADR 0056 item 13).
async fn nip46_connect(State(state): State<Shared>, request: Request) -> Response {
    let (response, line) = nip46_connect_with_log(&state, request).await;
    if let Some(line) = line {
        eprintln!("{line}");
    }
    response
}

pub(super) async fn nip46_connect_with_log(
    state: &Shared,
    request: Request,
) -> (Response, Option<String>) {
    let address = limits::client_address(state.client_header.as_deref(), &request);
    let response = match read_json::<Nip46Connect>(request).await {
        Ok(body) => match body.bunker.as_deref().map(|text| text.trim()) {
            Some(uri) if !uri.is_empty() => {
                nip46_connect_bunker(state, Zeroizing::new(uri.to_owned())).await
            }
            _ => nip46_start_nostrconnect(state, &address).await,
        },
        Err(response) => response,
    };
    sign_in_response_and_log("nip46", None, response).await
}

async fn nip46_start_nostrconnect(state: &Shared, address: &str) -> Response {
    let relays = state.nip46.relays().to_vec();
    let policy = state.nip46.policy().clone();
    let (pending, uri) =
        match blocking_signer(move || RemoteSigner::nostrconnect(&relays, &policy)).await {
            Ok(made) => made,
            Err(response) => return response,
        };
    let cancel = pending.canceller();
    let Some(connection) = state.nip46.insert_pending(Arc::clone(&cancel), address) else {
        return limits::too_many_attempts();
    };
    // The wait runs on a blocking thread, with no lock held. The user can
    // end it, and it ends after five minutes.
    let task_state = Arc::clone(state);
    let task_connection = connection.clone();
    let timeout = state.nip46.timeout();
    tokio::task::spawn_blocking(move || {
        let result = pending
            .wait(Instant::now() + crate::nip46_sessions::EXPIRY)
            .and_then(|signer| {
                let signer = signer.with_request_timeout(timeout);
                let pubkey = signer.get_public_key()?.to_hex();
                Ok((Arc::new(signer), pubkey))
            })
            .map_err(|error| nip46_code(&error));
        if let Err(code) = result
            && !cancel.load(std::sync::atomic::Ordering::SeqCst)
        {
            eprintln!("{}", sign_in_log_line("nip46", code, None));
        }
        task_state.nip46.finish_pending(&task_connection, result);
    });
    axum::Json(json!({
        "connection": connection,
        "uri": uri,
        "qr_svg": studio_api::qr_svg(&uri),
    }))
    .into_response()
}

async fn nip46_connect_bunker(state: &Shared, uri: Zeroizing<String>) -> Response {
    let policy = state.nip46.policy().clone();
    let timeout = state.nip46.timeout();
    let connected = blocking_signer(move || {
        let signer = RemoteSigner::bunker(&uri, &policy, Instant::now() + timeout)?
            .with_request_timeout(timeout);
        let pubkey = signer.get_public_key()?.to_hex();
        Ok((Arc::new(signer), pubkey))
    })
    .await;
    let (signer, pubkey) = match connected {
        Ok(connected) => connected,
        Err(response) => return response,
    };
    match state.nip46.insert_connected(signer, pubkey.clone()) {
        Some(connection) => {
            axum::Json(json!({ "connection": connection, "pubkey": pubkey })).into_response()
        }
        None => limits::too_many_attempts(),
    }
}

pub(crate) fn connection_unknown() -> Response {
    failure(
        StatusCode::NOT_FOUND,
        "connection_unknown",
        "the connection does not exist or has ended",
    )
}

/// The state of a connection. The request waits a maximum of 25 seconds for
/// a change.
async fn nip46_state(State(state): State<Shared>, Path(connection): Path<String>) -> Response {
    let deadline = tokio::time::Instant::now() + NIP46_POLL;
    loop {
        // The future exists before the check, so that no change is missed.
        let changed = state.nip46.changed();
        tokio::pin!(changed);
        changed.as_mut().enable();
        let Some(snapshot) = state.nip46.snapshot(&connection) else {
            return connection_unknown();
        };
        let answer = || {
            axum::Json(json!({
                "state": snapshot.state,
                "pubkey": snapshot.pubkey,
                "error": snapshot.error,
            }))
            .into_response()
        };
        if snapshot.state != "pending" {
            return answer();
        }
        if tokio::time::timeout_at(deadline, changed).await.is_err() {
            return answer();
        }
    }
}

/// End a connection that the user does not want.
async fn nip46_stop(State(state): State<Shared>, Path(connection): Path<String>) -> Response {
    if state.nip46.stop(&connection) {
        StatusCode::NO_CONTENT.into_response()
    } else {
        connection_unknown()
    }
}

#[derive(Deserialize)]
struct Nip46SignIn {
    #[serde(default)]
    invite: Option<String>,
    #[serde(default)]
    recovery_key: bool,
}

/// Sign up or sign in through a connected NIP-46 signer. The server makes
/// the event of ADR 0056 item 6, and the signer signs it.
async fn nip46_sign_in(
    State(state): State<Shared>,
    Path(connection): Path<String>,
    request: Request,
) -> Response {
    let mut log_account = None;
    let response =
        nip46_sign_in_with_log(State(state), Path(connection), request, &mut log_account).await;
    log_sign_in_failure("nip46", log_account, response).await
}

async fn nip46_sign_in_with_log(
    State(state): State<Shared>,
    Path(connection): Path<String>,
    request: Request,
    log_account: &mut Option<i64>,
) -> Response {
    let address = limits::client_address(state.client_header.as_deref(), &request);
    let body: Nip46SignIn = match read_json(request).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    // The key of the signer is not checked yet, so only the address counts.
    if state.attempts.address_blocked(&address) {
        return limits::too_many_attempts();
    }
    let (signer, pubkey) = match state.nip46.checkout(&connection) {
        Ok(taken) => taken,
        Err(crate::nip46_sessions::Checkout::Unknown) => return connection_unknown(),
        Err(crate::nip46_sessions::Checkout::NotReady) => {
            return failure(
                StatusCode::CONFLICT,
                "connection_not_ready",
                "the signer is not connected",
            );
        }
        Err(crate::nip46_sessions::Checkout::Busy) => {
            return failure(
                StatusCode::CONFLICT,
                "connection_busy",
                "another sign-in uses this signer",
            );
        }
    };
    if let Ok(Some((id, _))) = state.accounts.account_by_pubkey(&pubkey) {
        *log_account = Some(id);
    }
    let response = nip46_sign_in_with(
        &state,
        &address,
        &body,
        &connection,
        &signer,
        &pubkey,
        log_account,
    )
    .await;
    if !response.status().is_success() {
        state.nip46.release(&connection);
    }
    response
}

async fn nip46_sign_in_with(
    state: &Shared,
    address: &str,
    body: &Nip46SignIn,
    connection: &str,
    signer: &Arc<RemoteSigner>,
    pubkey: &str,
    log_account: &mut Option<i64>,
) -> Response {
    let challenge = match state.accounts.create_challenge() {
        Ok(Some((challenge, _))) => challenge,
        Ok(None) => return limits::too_many_attempts(),
        Err(_) => return internal("the account database failed"),
    };
    let Ok(author) = nostr::prelude::PublicKey::from_hex(pubkey) else {
        return internal("the public key is not correct");
    };
    let tags = [
        vec![
            "u".to_owned(),
            format!("{}/auth/v1/nostr", state.origin.text),
        ],
        vec!["method".to_owned(), "POST".to_owned()],
        vec!["challenge".to_owned(), challenge],
    ]
    .into_iter()
    .filter_map(|parts| nostr::prelude::Tag::parse(parts).ok())
    .collect::<Vec<_>>();
    let unsigned = nostr::prelude::UnsignedEvent::new(
        author,
        nostr::prelude::Timestamp::from(accounts::now().unsigned_abs()),
        nostr::prelude::Kind::Custom(KIND_HTTP_AUTH),
        tags,
        "",
    );
    let for_signer = Arc::clone(signer);
    let event = match blocking_signer(move || for_signer.sign_event(unsigned)).await {
        Ok(event) => event,
        Err(response) => return response,
    };
    let link = SignerLink {
        connection: connection.to_owned(),
        signer: Arc::clone(signer),
    };
    complete_nostr(
        state,
        address,
        Some(event),
        body.invite.as_deref(),
        body.recovery_key,
        Some(link),
        log_account,
    )
    .await
}

#[derive(Deserialize)]
struct Nip46Method {
    connection: String,
}

/// Add the connected signer as a method of the current account.
async fn nip46_add_method(State(state): State<Shared>, request: Request) -> Response {
    let session = match passkey_session(
        &state,
        request.headers(),
        request.method(),
        request.uri().path(),
    )
    .await
    {
        Ok(session) => session,
        Err(response) => return response,
    };
    let user = match open_vault_user(&state, &session).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(error) = user.handle.require_recent_unlock().await {
        return error.into_response();
    }
    let body: Nip46Method = match read_json(request).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    let (signer, pubkey) = match state.nip46.checkout(&body.connection) {
        Ok(taken) => taken,
        Err(crate::nip46_sessions::Checkout::Unknown) => return connection_unknown(),
        Err(_) => {
            return failure(
                StatusCode::CONFLICT,
                "connection_not_ready",
                "the signer is not available",
            );
        }
    };
    let result = async {
        let expected = state
            .accounts
            .pubkey_of(session.account_id)
            .map_err(|_| internal("the account database failed"))?;
        if expected.as_deref() != Some(&pubkey) {
            return Err(failure(
                StatusCode::FORBIDDEN,
                "method_not_usable",
                "this method cannot sign in to the account",
            ));
        }
        add_signer_wrapper(&user.handle, &signer, &pubkey).await?;
        user.handle
            .set_remote_signer(Arc::clone(&signer))
            .await
            .map_err(IntoResponse::into_response)?;
        state
            .accounts
            .lift_restriction(&accounts::sha256_hex(&session.token))
            .map_err(|_| internal("the account database failed"))?;
        Ok::<_, Response>(())
    }
    .await;
    if let Err(response) = result {
        state.nip46.release(&body.connection);
        return response;
    }
    state.nip46.bind(
        &body.connection,
        &accounts::sha256_hex(&session.token),
        session.account_id,
        signer,
    );
    axum::Json(json!({ "added": true })).into_response()
}

/// Open the vault through the signer of the session (ADR 0056 item 15).
async fn nip46_unlock(State(state): State<Shared>, request: Request) -> Response {
    let session = match session::active_session(&state, request.headers()).await {
        Ok(session) => session,
        Err(response) => return response,
    };
    if let Err(response) = session::check_csrf(&session, request.headers()) {
        return response;
    }
    if let Err(response) =
        session::check_restricted(&session, request.method(), request.uri().path())
    {
        return response;
    }
    let Some(signer) = state.nip46.signer_of(&accounts::sha256_hex(&session.token)) else {
        return failure(
            StatusCode::CONFLICT,
            "signer_not_connected",
            "this session has no connected signer",
        );
    };
    let (Ok(Some(pubkey)), Ok(Some(folder))) = (
        state.accounts.pubkey_of(session.account_id),
        state.accounts.folder_of(session.account_id),
    ) else {
        return failure(
            StatusCode::CONFLICT,
            "signer_not_connected",
            "the account has no Nostr public key",
        );
    };
    let user = match state.users.get(session.account_id, &folder).await {
        Ok(user) => user,
        Err(error) => return error.into_response(),
    };
    // An open vault still needs the signer: the unlock is a recent unlock
    // (ADR 0106 item 1).
    let ciphertext = match user.handle.nostr_ciphertext(&pubkey).await {
        Ok(Some(ciphertext)) => ciphertext,
        Ok(None) => {
            return failure(
                StatusCode::NOT_FOUND,
                "no_nostr_wrapper",
                "the vault has no Nostr wrapper for this key",
            );
        }
        Err(error) => return error.into_response(),
    };
    let plain = match decrypt_signer_key(&signer, &pubkey, &ciphertext).await {
        Ok(plain) => plain,
        Err(response) => return response,
    };
    match user.handle.unlock_with_key(&plain).await {
        Ok(()) => axum::Json(json!({ "vault": "open" })).into_response(),
        Err(error) if error.code() == "wrong_key" => failure(
            StatusCode::UNAUTHORIZED,
            "wrong_key",
            "the key does not open the vault",
        ),
        Err(error) => error.into_response(),
    }
}

#[derive(Deserialize)]
struct RecoverySignIn {
    account: String,
    recovery_key: Zeroizing<String>,
}

/// The account of a recovery sign-in: an email address or an `npub`.
enum RecoveryAccount {
    Email(String),
    Pubkey(String),
}

impl RecoveryAccount {
    /// Read the account text. Gives `None` for other text.
    fn parse(text: &str) -> Option<Self> {
        use nostr::prelude::FromBech32;
        let text = text.trim();
        if text.to_ascii_lowercase().starts_with("npub1") {
            return nostr::prelude::PublicKey::from_bech32(text)
                .ok()
                .map(|key| Self::Pubkey(key.to_hex()));
        }
        normalize_email(text).map(Self::Email)
    }

    /// The key of the failure counter.
    fn counter_key(&self) -> String {
        match self {
            Self::Email(email) => format!("email:{email}"),
            Self::Pubkey(pubkey) => pubkey.clone(),
        }
    }
}

/// Sign in with the recovery key (ADR 0056 items 3 and 8). The session has
/// a limit until the user adds a new sign-in method.
async fn recovery_sign_in(State(state): State<Shared>, request: Request) -> Response {
    let mut log_account = None;
    let response = recovery_sign_in_with_log(State(state), request, &mut log_account).await;
    log_sign_in_failure("recovery", log_account, response).await
}

async fn recovery_sign_in_with_log(
    State(state): State<Shared>,
    request: Request,
    log_account: &mut Option<i64>,
) -> Response {
    let address = limits::client_address(state.client_header.as_deref(), &request);
    let body: RecoverySignIn = match read_json(request).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    let account = RecoveryAccount::parse(&body.account);
    let found = match &account {
        Some(RecoveryAccount::Email(email)) => state.accounts.account_by_email(email),
        Some(RecoveryAccount::Pubkey(pubkey)) => state.accounts.account_by_pubkey(pubkey),
        None => Ok(None),
    };
    let Ok(found) = found else {
        return internal("the account database failed");
    };
    let account_key = found.as_ref().map_or_else(
        || account.as_ref().map(RecoveryAccount::counter_key),
        |(_, folder)| Some(sign_in_account_key(folder)),
    );
    // A recovery wrapper of the earlier type uses Argon2id.
    let _permit = match limits::sign_in_permit(&state, account_key.as_deref(), &address).await {
        Ok(permit) => permit,
        Err(response) => return response,
    };
    let failed = || {
        state.attempts.record(account_key.as_deref(), &address);
        sign_in_failed()
    };
    // Do the same work for an unknown account and for an account with no
    // vault file (ADR 0056 item 8).
    let dummy_work = || async {
        let dummy = state.dummy_wrapper.clone();
        let key = body.recovery_key.clone();
        let _ = tokio::task::spawn_blocking(move || dummy.open_with_recovery_key(&key)).await;
    };
    let Some((account_id, folder)) = found else {
        dummy_work().await;
        return failed();
    };
    *log_account = Some(account_id);
    let (user, _sign_in) = match open_for_sign_in(&state, account_id, &folder).await {
        Ok(Some(user)) => user,
        Ok(None) => return failed(),
        Err(response) => return response,
    };
    match user.handle.vault_state().await {
        Ok(studio_api::VaultState::Absent) => {
            dummy_work().await;
            return failed();
        }
        Ok(_) => {}
        Err(error) => return error.into_response(),
    }
    if let Err(error) = user
        .handle
        .unlock_with_recovery_key(&body.recovery_key)
        .await
    {
        let response = error.into_response();
        // A wrong key gives 422, and a missing vault gives 404.
        return match response.status() {
            StatusCode::UNPROCESSABLE_ENTITY | StatusCode::NOT_FOUND => failed(),
            _ => internal("the vault could not be opened"),
        };
    }
    let vault = match user.handle.vault_state().await {
        Ok(vault) => vault,
        Err(error) => return error.into_response(),
    };
    start_session_with(
        &state,
        account_id,
        true,
        StatusCode::OK,
        json!({ "recovery": true, "vault": vault }),
    )
}

// ---------------------------------------------------------------------------
// Passkeys with PRF (ADR 0056 items 20 to 27)
// ---------------------------------------------------------------------------

/// The text that the PRF salt comes from. See [`prf_salt`].
const PRF_SALT_TEXT: &str = "musicindex-studio passkey prf salt v1";
/// The longest name of a passkey, in characters.
const MAX_PASSKEY_NAME: usize = 64;

/// The PRF salt of each passkey of this server. A sign-in with no session
/// does not know the credential before the assertion, so the browser needs
/// one salt for every credential. The PRF output still differs for each
/// credential, because the secret of the authenticator differs.
fn prf_salt() -> [u8; 32] {
    use sha2::{Digest, Sha256};
    Sha256::digest(PRF_SALT_TEXT.as_bytes()).into()
}

/// The relying party ID: the host of the public origin.
fn rp_id(state: &Shared) -> String {
    let authority = state.origin.authority.as_str();
    match authority.strip_prefix('[') {
        Some(rest) => rest.split_once(']').map_or("", |(host, _)| host),
        None => authority.split(':').next().unwrap_or(""),
    }
    .to_owned()
}

fn decode(text: &str) -> Option<Vec<u8>> {
    URL_SAFE_NO_PAD.decode(text.as_bytes()).ok()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect()
}

/// The PRF output of a request, as 32 bytes in a buffer that clears itself.
/// Gives `None` for a missing output or an output of another length.
fn decode_prf(text: Option<&Zeroizing<String>>) -> Option<Zeroizing<[u8; 32]>> {
    let bytes = Zeroizing::new(URL_SAFE_NO_PAD.decode(text?.as_bytes()).ok()?);
    let mut output = Zeroizing::new([0_u8; 32]);
    if bytes.len() != output.len() {
        return None;
    }
    output.copy_from_slice(&bytes);
    Some(output)
}

fn passkey_no_prf() -> Response {
    failure(
        StatusCode::UNPROCESSABLE_ENTITY,
        "passkey_no_prf",
        "this passkey gave no PRF output",
    )
}

fn passkey_invalid(status: StatusCode) -> Response {
    failure(
        status,
        "passkey_invalid",
        "the passkey response is not correct",
    )
}

/// The session of a request. The request needs the CSRF header, and a
/// restricted session reaches only the routes of its list.
async fn passkey_session(
    state: &Shared,
    headers: &axum::http::HeaderMap,
    method: &axum::http::Method,
    path: &str,
) -> Result<Session, Response> {
    let session = session::active_session(state, headers).await?;
    session::check_csrf(&session, headers)?;
    session::check_restricted(&session, method, path)?;
    Ok(session)
}

/// The open user of a session, when the vault is open.
async fn open_vault_user(
    state: &Shared,
    session: &Session,
) -> Result<crate::users::OpenUser, Response> {
    let folder = match state.accounts.folder_of(session.account_id) {
        Ok(Some(folder)) => folder,
        Ok(None) => {
            return Err(failure(
                StatusCode::UNAUTHORIZED,
                "session_required",
                "the account does not exist",
            ));
        }
        Err(_) => return Err(internal("the account database failed")),
    };
    let user = state
        .users
        .get(session.account_id, &folder)
        .await
        .map_err(IntoResponse::into_response)?;
    match user.handle.vault_state().await {
        Ok(studio_api::VaultState::Open) => Ok(user),
        Ok(_) => Err(failure(
            StatusCode::LOCKED,
            "vault_locked",
            "unlock the vault first",
        )),
        Err(error) => Err(error.into_response()),
    }
}

/// The options for a new passkey (ADR 0056 items 20 and 21).
async fn passkey_add_options(State(state): State<Shared>, request: Request) -> Response {
    let session = match passkey_session(
        &state,
        request.headers(),
        request.method(),
        request.uri().path(),
    )
    .await
    {
        Ok(session) => session,
        Err(response) => return response,
    };
    match open_vault_user(&state, &session).await {
        Ok(user) => {
            if let Err(error) = user.handle.require_recent_unlock().await {
                return error.into_response();
            }
        }
        Err(response) => return response,
    }
    let db_failed = |_: String| internal("the account database failed");
    let (email, pubkey) = match identity_of(&state, session.account_id) {
        Ok(Some(identity)) => identity,
        Ok(None) => return internal("the account does not exist"),
        Err(_) => return internal("the account database failed"),
    };
    let user_name = email.unwrap_or_else(|| {
        format!(
            "nostr:{}",
            pubkey
                .as_deref()
                .unwrap_or_default()
                .chars()
                .take(8)
                .collect::<String>()
        )
    });
    let handle = match state.accounts.user_handle(session.account_id) {
        Ok(handle) => handle,
        Err(error) => return db_failed(error),
    };
    let existing = match state.accounts.passkeys_of(session.account_id) {
        Ok(rows) => rows,
        Err(error) => return db_failed(error),
    };
    let challenges = match state.accounts.create_passkey_challenges(session.account_id) {
        Ok(Some(challenges)) => challenges,
        Ok(None) => return limits::too_many_attempts(),
        Err(error) => return db_failed(error),
    };
    let encode = |hex: &str| unhex(hex).map(|bytes| URL_SAFE_NO_PAD.encode(bytes));
    let (Some(challenge), Some(assertion_challenge)) = (
        encode(&challenges.challenge),
        encode(&challenges.assertion_challenge),
    ) else {
        return internal("the challenge is not correct");
    };
    axum::Json(json!({
        "challenge": challenge,
        "assertion_challenge": assertion_challenge,
        "rp_id": rp_id(&state),
        "user_handle": URL_SAFE_NO_PAD.encode(handle),
        "user_name": user_name,
        "prf_salt": URL_SAFE_NO_PAD.encode(prf_salt()),
        "exclude": existing.iter().map(|row| row.credential_id.as_str()).collect::<Vec<_>>(),
        "expires_at": challenges.expires_at,
    }))
    .into_response()
}

#[derive(Deserialize)]
struct RegistrationBody {
    client_data: String,
    authenticator_data: String,
    public_key: String,
    algorithm: i64,
}

#[derive(Deserialize)]
struct AssertionBody {
    credential_id: String,
    client_data: String,
    authenticator_data: String,
    signature: String,
}

#[derive(Deserialize)]
struct AddPasskey {
    name: String,
    registration: RegistrationBody,
    assertion: AssertionBody,
    #[serde(default)]
    prf_output: Option<Zeroizing<String>>,
}

/// Check the registration and then the assertion of a new passkey. The
/// function removes the stored challenges first, so that they work one time
/// only. Gives the new credential and the counter of its assertion.
fn check_new_passkey(
    state: &Shared,
    account_id: i64,
    body: &AddPasskey,
) -> Result<(webauthn::Registered, u32), Response> {
    let bad = || passkey_invalid(StatusCode::UNPROCESSABLE_ENTITY);
    let (Some(reg_client), Some(reg_auth), Some(spki), Some(as_client), Some(as_auth), Some(sig)) = (
        decode(&body.registration.client_data),
        decode(&body.registration.authenticator_data),
        decode(&body.registration.public_key),
        decode(&body.assertion.client_data),
        decode(&body.assertion.authenticator_data),
        decode(&body.assertion.signature),
    ) else {
        return Err(bad());
    };
    let Some(assertion_id) = decode(&body.assertion.credential_id) else {
        return Err(bad());
    };
    // The challenge text of the response only finds the stored row. The
    // checks below compare the stored bytes.
    let Some(lookup) = webauthn::challenge_of(&reg_client) else {
        return Err(bad());
    };
    let pending = match state
        .accounts
        .take_passkey_challenges(account_id, &accounts::hex(&lookup))
    {
        Ok(Some(pending)) => pending,
        Ok(None) => return Err(challenge_invalid()),
        Err(_) => return Err(internal("the account database failed")),
    };
    let (Some(registration_challenge), Some(assertion_challenge)) = (
        unhex(&pending.challenge),
        unhex(&pending.assertion_challenge),
    ) else {
        return Err(internal("the challenge is not correct"));
    };
    let rp = rp_id(state);
    let origin = state.origin.text.as_str();
    let expected = |challenge| Expected {
        origin,
        rp_id: &rp,
        challenge,
    };
    let Ok(registered) = webauthn::verify_registration(
        &expected(&registration_challenge),
        &reg_client,
        &reg_auth,
        &spki,
        body.registration.algorithm,
    ) else {
        return Err(bad());
    };
    // The assertion must come from the credential that the registration made.
    if assertion_id != registered.credential_id {
        return Err(bad());
    }
    let Ok(counter) = webauthn::verify_assertion(
        &expected(&assertion_challenge),
        &as_client,
        &as_auth,
        &sig,
        &registered.public_key,
        registered.counter,
    ) else {
        return Err(bad());
    };
    Ok((registered, counter))
}

/// Add a passkey (ADR 0056 items 21 to 25). The server checks the
/// registration and then the assertion of the same credential. It trusts
/// the PRF output only after the assertion is correct.
async fn passkey_add(State(state): State<Shared>, request: Request) -> Response {
    let session = match passkey_session(
        &state,
        request.headers(),
        request.method(),
        request.uri().path(),
    )
    .await
    {
        Ok(session) => session,
        Err(response) => return response,
    };
    let body: AddPasskey = match read_json(request).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    let user = match open_vault_user(&state, &session).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    // ADR 0106 item 2: a new passkey needs an unlock in the last 5 minutes.
    if let Err(error) = user.handle.require_recent_unlock().await {
        return error.into_response();
    }
    let Some(prf_output) = decode_prf(body.prf_output.as_ref()) else {
        return passkey_no_prf();
    };
    let name = body.name.trim();
    if name.is_empty()
        || name.chars().count() > MAX_PASSKEY_NAME
        || name.chars().any(char::is_control)
    {
        return failure(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_name",
            "give a name of 1 to 64 characters",
        );
    }
    let (registered, counter) = match check_new_passkey(&state, session.account_id, &body) {
        Ok(checked) => checked,
        Err(response) => return response,
    };
    let credential_id = URL_SAFE_NO_PAD.encode(&registered.credential_id);
    let row = PasskeyRow {
        credential_id: credential_id.clone(),
        account_id: session.account_id,
        public_key: registered.public_key,
        counter,
        prf_salt: URL_SAFE_NO_PAD.encode(prf_salt()),
        name: name.to_owned(),
        created_at: accounts::now(),
    };
    match state.accounts.add_passkey(&row) {
        Ok(true) => {}
        Ok(false) => {
            return failure(
                StatusCode::CONFLICT,
                "passkey_exists",
                "this passkey is already in use",
            );
        }
        Err(_) => return internal("the account database failed"),
    }
    if let Err(error) = user
        .handle
        .add_passkey_wrapper(&credential_id, prf_salt(), prf_output)
        .await
    {
        let _ = state
            .accounts
            .delete_passkey(session.account_id, &credential_id);
        return error.into_response();
    }
    // A passkey is a method that signs in to the account, so it removes the
    // limit of a recovery session.
    if session.restricted
        && state
            .accounts
            .lift_restriction(&accounts::sha256_hex(&session.token))
            .is_err()
    {
        return internal("the account database failed");
    }
    // A passkey closes the notice of an import (ADR 0262 item 14).
    let _ = state.accounts.clear_import_notice(session.account_id);
    (
        StatusCode::CREATED,
        axum::Json(json!({
            "credential_id": credential_id,
            "name": row.name,
            "created_at": row.created_at,
        })),
    )
        .into_response()
}

/// The passkeys of the account: name, creation time and credential ID.
async fn passkey_list(State(state): State<Shared>, request: Request) -> Response {
    let session = match passkey_session(
        &state,
        request.headers(),
        request.method(),
        request.uri().path(),
    )
    .await
    {
        Ok(session) => session,
        Err(response) => return response,
    };
    match state.accounts.passkeys_of(session.account_id) {
        Ok(rows) => axum::Json(
            rows.iter()
                .map(|row| {
                    json!({
                        "credential_id": row.credential_id,
                        "name": row.name,
                        "created_at": row.created_at,
                    })
                })
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(_) => internal("the account database failed"),
    }
}

/// Remove a passkey and its wrapper. The server refuses the last method of
/// the account (ADR 0056 item 3).
async fn passkey_remove(
    State(state): State<Shared>,
    axum::extract::Path(credential_id): axum::extract::Path<String>,
    request: Request,
) -> Response {
    let session = match passkey_session(
        &state,
        request.headers(),
        request.method(),
        request.uri().path(),
    )
    .await
    {
        Ok(session) => session,
        Err(response) => return response,
    };
    let user = match open_vault_user(&state, &session).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    // ADR 0106 item 2: a removal needs an unlock in the last 5 minutes.
    if let Err(error) = user.handle.require_recent_unlock().await {
        return error.into_response();
    }
    match state.accounts.passkey(&credential_id) {
        Ok(Some(row)) if row.account_id == session.account_id => {}
        Ok(_) => {
            return failure(StatusCode::NOT_FOUND, "not_found", "no such passkey");
        }
        Err(_) => return internal("the account database failed"),
    }
    match state.accounts.method_count(session.account_id) {
        Ok(count) if count > 1 => {}
        Ok(_) => {
            return failure(
                StatusCode::CONFLICT,
                "last_method",
                "this is the last sign-in method of the account",
            );
        }
        Err(_) => return internal("the account database failed"),
    }
    if let Err(error) = user.handle.remove_passkey_wrapper(&credential_id).await {
        return error.into_response();
    }
    match state
        .accounts
        .delete_passkey(session.account_id, &credential_id)
    {
        Ok(_) => {
            // ADR 0106 item 3: a removal ends the other sessions.
            if let Err(response) = session::end_other_sessions(&state, &session).await {
                return response;
            }
            StatusCode::NO_CONTENT.into_response()
        }
        Err(_) => internal("the account database failed"),
    }
}

/// A challenge for a passkey sign-in, or for an unlock with a session
/// (ADR 0056 items 5 and 24). With a session, the options name the
/// passkeys of the account.
async fn passkey_sign_in_options(State(state): State<Shared>, request: Request) -> Response {
    let address = limits::client_address(state.client_header.as_deref(), &request);
    if !state.challenges.allow(&address) {
        return limits::too_many_attempts();
    }
    let allow = match session::resolve(&state, request.headers()).await {
        Ok(Resolved::Active(session)) => match state.accounts.passkeys_of(session.account_id) {
            Ok(rows) => rows.into_iter().map(|row| row.credential_id).collect(),
            Err(_) => return internal("the account database failed"),
        },
        Ok(_) => Vec::new(),
        Err(response) => return response,
    };
    let (challenge, expires_at) = match state.accounts.create_challenge() {
        Ok(Some(made)) => made,
        Ok(None) => return limits::too_many_attempts(),
        Err(_) => return internal("the account database failed"),
    };
    let Some(bytes) = unhex(&challenge) else {
        return internal("the challenge is not correct");
    };
    axum::Json(json!({
        "challenge": URL_SAFE_NO_PAD.encode(bytes),
        "rp_id": rp_id(&state),
        "prf_salt": URL_SAFE_NO_PAD.encode(prf_salt()),
        "allow": allow,
        "expires_at": expires_at,
    }))
    .into_response()
}

#[derive(Deserialize)]
struct PasskeySignIn {
    assertion: AssertionBody,
    #[serde(default)]
    prf_output: Option<Zeroizing<String>>,
}

/// Check the assertion of a passkey sign-in. The function removes the
/// challenge first, so that it works one time only. A failure before the
/// signature is correct counts for the client address only. Gives the row,
/// the new counter and the credential ID.
fn check_assertion(
    state: &Shared,
    address: &str,
    body: &PasskeySignIn,
    log_account: &mut Option<i64>,
) -> Result<(PasskeyRow, u32, String), Response> {
    let failed_unverified = || {
        state.attempts.record_address_failure(address);
        passkey_invalid(StatusCode::UNAUTHORIZED)
    };
    let (Some(client), Some(auth), Some(sig), Some(id)) = (
        decode(&body.assertion.client_data),
        decode(&body.assertion.authenticator_data),
        decode(&body.assertion.signature),
        decode(&body.assertion.credential_id),
    ) else {
        return Err(failed_unverified());
    };
    // The challenge text of the response only finds the stored challenge.
    // The server removes it before the other checks, so it works one time.
    let Some(lookup) = webauthn::challenge_of(&client) else {
        return Err(failed_unverified());
    };
    let stored = match state.accounts.take_challenge(&accounts::hex(&lookup)) {
        Ok(true) => lookup,
        Ok(false) => {
            state.attempts.record_address_failure(address);
            return Err(challenge_invalid());
        }
        Err(_) => return Err(internal("the account database failed")),
    };
    let credential_id = URL_SAFE_NO_PAD.encode(&id);
    let row = match state.accounts.passkey(&credential_id) {
        Ok(Some(row)) => row,
        Ok(None) => return Err(failed_unverified()),
        Err(_) => return Err(internal("the account database failed")),
    };
    *log_account = Some(row.account_id);
    let rp = rp_id(state);
    let expected = Expected {
        origin: &state.origin.text,
        rp_id: &rp,
        challenge: &stored,
    };
    match webauthn::verify_assertion(
        &expected,
        &client,
        &auth,
        &sig,
        &row.public_key,
        row.counter,
    ) {
        Ok(counter) => Ok((row, counter, credential_id)),
        // The signature was correct, so the credential is the holder.
        Err(WebAuthnError::Counter) => {
            let folder = match state.accounts.folder_of(row.account_id) {
                Ok(Some(folder)) => folder,
                Ok(None) => return Err(failed_unverified()),
                Err(_) => return Err(internal("the account database failed")),
            };
            let account_key = sign_in_account_key(&folder);
            if state.attempts.blocked(&account_key, address) {
                return Err(limits::too_many_attempts());
            }
            state.attempts.record_failure(&account_key, address);
            Err(passkey_invalid(StatusCode::UNAUTHORIZED))
        }
        Err(_) => Err(failed_unverified()),
    }
}

/// Sign in with a passkey, or unlock the vault with it (ADR 0056 items 22
/// and 24). The assertion proves the sign-in. The PRF output opens the vault.
async fn passkey_sign_in(State(state): State<Shared>, request: Request) -> Response {
    let mut log_account = None;
    let response = passkey_sign_in_with_log(State(state), request, &mut log_account).await;
    log_sign_in_failure("passkey", log_account, response).await
}

async fn passkey_sign_in_with_log(
    State(state): State<Shared>,
    request: Request,
    log_account: &mut Option<i64>,
) -> Response {
    let address = limits::client_address(state.client_header.as_deref(), &request);
    let current = match session::resolve(&state, request.headers()).await {
        Ok(Resolved::Active(session)) => Some(session),
        Ok(_) => None,
        Err(response) => return response,
    };
    let body: PasskeySignIn = match read_json(request).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    // A person can fail before the server knows the account. These failures
    // count for the client address only, so that a false assertion cannot
    // block a different account.
    if state.attempts.address_blocked(&address) {
        return limits::too_many_attempts();
    }
    let (row, counter, credential_id) = match check_assertion(&state, &address, &body, log_account)
    {
        Ok(checked) => checked,
        Err(response) => return response,
    };
    // From here the signature is correct, so the failures count for the account.
    let folder = match state.accounts.folder_of(row.account_id) {
        Ok(Some(folder)) => folder,
        Ok(None) => {
            state.attempts.record_address_failure(&address);
            return passkey_invalid(StatusCode::UNAUTHORIZED);
        }
        Err(_) => return internal("the account database failed"),
    };
    let account_key = sign_in_account_key(&folder);
    if state.attempts.blocked(&account_key, &address) {
        return limits::too_many_attempts();
    }
    let failed = || {
        state.attempts.record_failure(&account_key, &address);
        passkey_invalid(StatusCode::UNAUTHORIZED)
    };
    let Some(prf_output) = decode_prf(body.prf_output.as_ref()) else {
        return passkey_no_prf();
    };
    match state
        .accounts
        .update_passkey_counter(&credential_id, row.counter, counter)
    {
        Ok(true) => {}
        Ok(false) => return failed(),
        Err(_) => return internal("the account database failed"),
    }
    let (user, _sign_in) = match open_for_sign_in(&state, row.account_id, &folder).await {
        Ok(Some(user)) => user,
        Ok(None) => return failed(),
        Err(response) => return response,
    };
    if user
        .handle
        .unlock_with_passkey(&credential_id, prf_output)
        .await
        .is_err()
    {
        state.attempts.record_failure(&account_key, &address);
        let account = match identity_of(&state, row.account_id) {
            Ok(Some((Some(email), _))) => email,
            Ok(Some((_, Some(pubkey)))) => {
                use nostr::prelude::ToBech32 as _;
                let Some(account) = nostr::prelude::PublicKey::from_hex(&pubkey)
                    .ok()
                    .and_then(|key| key.to_bech32().ok())
                else {
                    return internal("the public key is not correct");
                };
                account
            }
            Ok(_) => return passkey_invalid(StatusCode::UNAUTHORIZED),
            Err(_) => return internal("the account database failed"),
        };
        return (
            StatusCode::UNAUTHORIZED,
            axum::Json(json!({ "error": {
                "code": "sign_in_vault_failed",
                "message": "the sign-in method does not open the vault. Use the Recovery Key",
                "details": { "account": account },
            } })),
        )
            .into_response();
    }
    let vault = match user.handle.vault_state().await {
        Ok(vault) => vault,
        Err(error) => return error.into_response(),
    };
    // An unlock keeps the session. A session of another account, or a session
    // with a limit, does not count: the passkey makes a new session.
    if current
        .as_ref()
        .is_some_and(|s| s.account_id == row.account_id && !s.restricted)
    {
        return axum::Json(json!({ "vault": vault })).into_response();
    }
    start_session(
        &state,
        row.account_id,
        StatusCode::OK,
        json!({ "vault": vault }),
    )
}

#[cfg(test)]
mod sign_in_log_tests {
    use super::*;

    #[tokio::test]
    async fn logging_keeps_the_response_status_headers_and_body() {
        for (status, code) in [
            (StatusCode::UNAUTHORIZED, "sign_in_failed"),
            (StatusCode::TOO_MANY_REQUESTS, "too_many_attempts"),
            (StatusCode::SERVICE_UNAVAILABLE, "busy"),
        ] {
            let response = failure(status, code, "The sign-in did not succeed.");
            let headers = response.headers().clone();
            let response = log_sign_in_failure("email", Some(42), response).await;
            assert_eq!(response.status(), status);
            assert_eq!(response.headers(), &headers);
            let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap();
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&bytes).unwrap(),
                json!({ "error": { "code": code, "message": "The sign-in did not succeed." } })
            );
        }
    }

    #[test]
    fn each_method_logs_only_the_code_and_account_id() {
        for method in ["email", "nostr", "nip46", "passkey", "recovery"] {
            for (account, expected) in [(None, "none"), (Some(42), "42")] {
                let line = sign_in_log_line(method, "sign_in_failed", account);
                assert_eq!(
                    line,
                    format!(
                        "studio-server: sign-in failed: method={method} code=sign_in_failed account={expected}"
                    )
                );
                assert!(!line.contains('@'));
                assert!(!line.contains("npub"));
            }
        }
    }
}
