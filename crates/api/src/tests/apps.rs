//! Tests of the `/app/v1/` routes and the connected apps (task 073c,
//! ADR 0110). The tests use `studio-app-client` as the client (ADR 0110
//! item 30). The API runs on a loopback port, so the client sends real
//! HTTP requests. No test sends a request to a host outside the computer.

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use sha2::{Digest, Sha256};
use studio_app_client::nostr::prelude::Tag;
use studio_app_client::{AppSigner, Client, Error as ClientError, MemorySigner, PairingText};
use studio_core::collection::FeedId;
use studio_core::feed::Feed;
use studio_core::xml::{Document, Ns};

use super::*;
use crate::{WallClock, WorkspaceHandle};

const LIVE_ORIGIN: &str = "wss://example.com";

/// An API on a loopback port, with a clock that the test can move.
struct Live {
    app: App,
    handle: WorkspaceHandle,
    origin: String,
    offset: Arc<AtomicI64>,
}

fn real_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

/// The workspace of a data folder with the public origin and the clock.
fn workspace_for(data: &std::path::Path, origin: &str, offset: &Arc<AtomicI64>) -> Workspace {
    let offset = Arc::clone(offset);
    Workspace::open(data)
        .unwrap()
        .with_musicindex("http://127.0.0.1:9")
        .with_lookup_relays(vec![UNUSED_RELAY.to_owned()])
        .with_address_check(Arc::new(PassAll))
        .with_stream_check(Arc::new(StubStream))
        .with_public_origin(origin)
        .with_wall_clock(WallClock::new(move || {
            u64::try_from(real_now() + offset.load(Ordering::SeqCst)).unwrap_or(0)
        }))
}

/// A router for requests in memory. The host is `HOST` (port 4100).
fn memory_router(routes: &Router) -> Router {
    crate::ui_router()
        .merge(routes.clone())
        .layer(axum::middleware::from_fn_with_state(
            Access::with_token(TOKEN, 4100),
            crate::access::check,
        ))
}

async fn live_app() -> Live {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let origin = format!("http://127.0.0.1:{port}");
    let data = tempfile::tempdir().unwrap();
    let feeds = tempfile::tempdir().unwrap();
    std::fs::write(feeds.path().join("album.xml"), FEED).unwrap();
    let offset = Arc::new(AtomicI64::new(0));
    let workspace = workspace_for(data.path(), &origin, &offset);
    let (routes, handle) = crate::workspace_router(workspace);
    let network =
        crate::ui_router()
            .merge(routes.clone())
            .layer(axum::middleware::from_fn_with_state(
                Access::with_token(TOKEN, port),
                crate::access::check,
            ));
    tokio::spawn(async move {
        let service = network.into_make_service_with_connect_info::<std::net::SocketAddr>();
        axum::serve(listener, service).await.unwrap();
    });
    Live {
        app: App {
            router: memory_router(&routes),
            data,
            feeds,
        },
        handle,
        origin,
        offset,
    }
}

/// Run a blocking call of the client on a blocking thread.
async fn on<T: Send + 'static>(
    client: &Arc<Client>,
    work: impl FnOnce(&Client) -> T + Send + 'static,
) -> T {
    let client = Arc::clone(client);
    tokio::task::spawn_blocking(move || work(&client))
        .await
        .unwrap()
}

/// "Connect an App": the pairing text of a new waiting app.
async fn add_app(live: &Live, name: &str) -> (i64, String) {
    let (status, body) = call(
        &live.app,
        "POST",
        "/api/v1/apps",
        Some(json!({ "name": name })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    (
        body["id"].as_i64().unwrap(),
        body["pairing_text"].as_str().unwrap().to_owned(),
    )
}

/// Pair an app with the client. Gives the client, the ID of the app and the
/// signer, which the test can use for events of its own.
async fn paired(live: &Live, name: &str) -> (Arc<Client>, i64, MemorySigner) {
    make_vault(&live.app).await;
    let (id, text) = add_app(live, name).await;
    let signer = MemorySigner::generate().unwrap();
    let given = signer.clone();
    let client = tokio::task::spawn_blocking(move || {
        let text = PairingText::parse(&text).unwrap();
        Client::pair(&text, given, LIVE_ORIGIN)
    })
    .await
    .unwrap()
    .expect("ADR 0110 item 10: a pairing with a correct code must work");
    (Arc::new(client), id, signer)
}

fn hex_sha256(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut text, b| {
            let _ = write!(text, "{b:02x}");
            text
        })
}

/// The tags of a signed request.
struct Signed<'a> {
    url: String,
    method: &'a str,
    payload: Option<String>,
    created_at: i64,
}

/// The header `Nostr <base64 event>` of an event that the test signs.
fn header_of(signer: &MemorySigner, request: &Signed<'_>) -> String {
    use base64::Engine as _;
    let tag = |name: &str, value: &str| Tag::parse([name, value]).unwrap();
    let mut tags = vec![tag("u", &request.url), tag("method", request.method)];
    if let Some(payload) = &request.payload {
        tags.push(tag("payload", payload));
    }
    // A new nonce makes a new event ID for each call.
    let mut nonce = [0_u8; 8];
    getrandom::fill(&mut nonce).unwrap();
    tags.push(tag("nonce", &format!("{nonce:?}")));
    let event = signer
        .sign(27_235, tags, u64::try_from(request.created_at).unwrap())
        .unwrap();
    let json = serde_json::to_vec(&event).unwrap();
    format!(
        "Nostr {}",
        base64::engine::general_purpose::STANDARD.encode(json)
    )
}

/// A request to an `/app/v1/` route in memory, with the given header.
async fn raw(
    live: &Live,
    method: &str,
    path: &str,
    authorization: Option<String>,
    body: &[u8],
) -> (StatusCode, Value, String) {
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header(header::HOST, HOST);
    if let Some(authorization) = authorization {
        builder = builder.header(header::AUTHORIZATION, authorization);
    }
    send(
        &live.app,
        builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_vec()))
            .unwrap(),
    )
    .await
}

fn signed(live: &Live, method: &'static str, path: &str, body: &[u8]) -> Signed<'static> {
    Signed {
        url: format!("{}{path}", live.origin),
        method,
        payload: (!body.is_empty()).then(|| hex_sha256(body)),
        created_at: real_now() + live.offset.load(Ordering::SeqCst),
    }
}

/// Write a pending show with its draft grant for `app_id`. Gives the
/// `guid` of the show.
async fn granted_show(app: &App, id: i64, app_id: i64, live_xml: &dyn Fn() -> String) -> String {
    let base = format!("/api/v1/feeds/{id}");
    // The start is far in the future, so that the grant is active at the
    // time of the test.
    let (status, draft) = call(
        app,
        "POST",
        &format!("{base}/live-items"),
        Some(json!({ "title": "Show", "start": "2099-11-01T10:00:00Z" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{draft}");
    let guid = draft["model"]["live_items"][0]["item"]["guid"]
        .as_str()
        .unwrap()
        .to_owned();
    let mut model = draft["model"].clone();
    model["live_items"][0]["content_links"] =
        json!([{ "href": "https://example.com/show", "label": "Watch" }]);
    model["live_items"][0]["item"]["enclosure"] = json!({
        "url": "https://example.com/live.mp3",
        "length": "0",
        "media_type": "audio/mpeg",
    });
    let (status, _) = call(
        app,
        "PUT",
        &format!("{base}/draft"),
        Some(json!({ "revision": draft["revision"], "model": model })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, diff) = call(app, "GET", &format!("{base}/diff"), None).await;
    let (status, body) = call(
        app,
        "POST",
        &format!("{base}/write"),
        Some(json!({ "diff_id": diff["id"] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(live_xml().contains("status=\"pending\""));
    let (status, grant) = call(
        app,
        "POST",
        &format!("{base}/grants"),
        Some(json!({"app_id":app_id})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{grant}");
    guid
}

fn album_xml(live: &Live) -> String {
    std::fs::read_to_string(live.app.feeds.path().join("album.xml")).unwrap()
}

// ---- Pairing ----

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pairing_with_a_correct_code_makes_an_active_app_and_the_signed_requests_work() {
    let live = live_app().await;
    let (client, id, signer) = paired(&live, "Show tool").await;
    let me = on(&client, Client::whoami).await.unwrap();
    assert_eq!(me.id, id);
    assert_eq!(me.name, "Show tool");
    assert_eq!(me.state.as_deref(), Some("active"));
    assert_eq!(me.live_value_origin.as_deref(), Some(LIVE_ORIGIN));
    let short = me.short_key.unwrap();
    assert!(short.starts_with("npub1"), "{short}");

    let (status, list) = call(&live.app, "GET", "/api/v1/apps", None).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(list[0]["state"], "active");
    assert_eq!(list[0]["short_key"], short);
    assert_eq!(list[0]["live_value_origin"], LIVE_ORIGIN);
    assert!(list[0]["last_used_at"].is_i64(), "{list}");
    assert_eq!(list[0]["last_address"], "127.0.0.1");
    assert_eq!(list[0]["shows"], json!([]));
    assert_eq!(list[0]["code_expires_at"], Value::Null);
    let text = list.to_string();
    assert!(
        !text.contains(&signer.public_key().to_hex()),
        "ADR 0110 item 18: the app list must show only the short key"
    );

    // The state of one app, for the notice of the pairing.
    let (status, one) = call(&live.app, "GET", &format!("/api/v1/apps/{id}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(one["state"], "active");
    let (status, _) = call(&live.app, "GET", "/api/v1/apps/999", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_response_of_the_add_route_has_the_pairing_text_and_the_list_has_no_code() {
    let live = live_app().await;
    make_vault(&live.app).await;
    let (status, body) = call(
        &live.app,
        "POST",
        "/api/v1/apps",
        Some(json!({ "name": "Show tool" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let code = body["code"].as_str().unwrap().to_owned();
    assert_eq!(code.len(), 9);
    assert_eq!(
        body["pairing_text"],
        format!("{}#pair={code}", live.origin),
        "ADR 0110 item 6: the pairing text is the public origin of the shell and the code"
    );
    assert_eq!(body["state"], "waiting");
    assert!(body["code_expires_at"].is_i64());
    assert!(body.get("token").is_none());
    let id = body["id"].as_i64().unwrap();
    for path in ["/api/v1/apps".to_owned(), format!("/api/v1/apps/{id}")] {
        let (_, _, text) = send(&live.app, request("GET", &path, None)).await;
        assert!(
            !text.contains(&code) && !text.contains("code_hash"),
            "ADR 0110 item 7: {path} must not hold the pairing code"
        );
    }
    // Done before the pairing removes the app and its code (item 8).
    let (status, _) = call(&live.app, "DELETE", &format!("/api/v1/apps/{id}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = call(&live.app, "GET", &format!("/api/v1/apps/{id}"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let signer = MemorySigner::generate().unwrap();
    let text = PairingText::parse(&format!("{}#pair={code}", live.origin)).unwrap();
    let result = tokio::task::spawn_blocking(move || Client::pair(&text, signer, LIVE_ORIGIN))
        .await
        .unwrap();
    assert!(
        matches!(result, Err(ClientError::CodeInvalid)),
        "ADR 0110 item 11: a code after Done must give app_code_invalid. Remove the code with the app."
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_used_code_an_unknown_code_and_an_expired_code_fail() {
    let live = live_app().await;
    make_vault(&live.app).await;
    let (_, text) = add_app(&live, "One").await;
    let parsed = PairingText::parse(&text).unwrap();
    let again = parsed.clone();
    let first = tokio::task::spawn_blocking(move || {
        Client::pair(&parsed, MemorySigner::generate().unwrap(), LIVE_ORIGIN)
    })
    .await
    .unwrap();
    assert!(first.is_ok());
    let second = tokio::task::spawn_blocking(move || {
        Client::pair(&again, MemorySigner::generate().unwrap(), LIVE_ORIGIN)
    })
    .await
    .unwrap();
    assert!(
        matches!(second, Err(ClientError::CodeUsed)),
        "ADR 0110 item 11: a code that an app used in the last 15 minutes must give app_code_used: {second:?}"
    );

    let unknown = PairingText::parse(&format!("{}#pair=ZZZZ-ZZZZ", live.origin)).unwrap();
    let result = tokio::task::spawn_blocking(move || {
        Client::pair(&unknown, MemorySigner::generate().unwrap(), LIVE_ORIGIN)
    })
    .await
    .unwrap();
    assert!(matches!(result, Err(ClientError::CodeInvalid)));

    // The 15 minutes end.
    let (_, text) = add_app(&live, "Two").await;
    let connection =
        rusqlite::Connection::open(live.app.data.path().join("collection.sqlite")).unwrap();
    connection
        .execute(
            "UPDATE connected_apps SET code_expires_at = ?1 WHERE name = 'Two'",
            [real_now() - 1],
        )
        .unwrap();
    let expired = PairingText::parse(&text).unwrap();
    let result = tokio::task::spawn_blocking(move || {
        Client::pair(&expired, MemorySigner::generate().unwrap(), LIVE_ORIGIN)
    })
    .await
    .unwrap();
    assert!(
        matches!(result, Err(ClientError::CodeInvalid)),
        "ADR 0110 item 8: an expired code must give app_code_invalid: {result:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pairing_with_a_wrong_origin_gives_400_and_another_route_refuses_a_key_that_no_app_has() {
    let live = live_app().await;
    make_vault(&live.app).await;
    let (_, text) = add_app(&live, "One").await;
    let parsed = PairingText::parse(&text).unwrap();
    let result = tokio::task::spawn_blocking(move || {
        Client::pair(
            &parsed,
            MemorySigner::generate().unwrap(),
            "wss://example.com",
        )
    })
    .await
    .unwrap();
    assert!(result.is_ok());
    // A live value origin that is not https or wss gives 400.
    let (_, text) = add_app(&live, "Two").await;
    let code = text.split("#pair=").nth(1).unwrap().to_owned();
    let body = json!({ "code": code, "live_value_origin": "http://example.com" }).to_string();
    let signer = MemorySigner::generate().unwrap();
    let header = header_of(
        &signer,
        &signed(&live, "POST", "/app/v1/pair", body.as_bytes()),
    );
    let (status, error, _) =
        raw(&live, "POST", "/app/v1/pair", Some(header), body.as_bytes()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    assert_eq!(
        error["error"]["code"], "live_value_origin_invalid",
        "ADR 0110 item 24: an origin that is not https or wss must give 400"
    );
    // A route other than the pairing refuses a key that no app has.
    let stranger = MemorySigner::generate().unwrap();
    let path = "/app/v1/whoami";
    let header = header_of(&stranger, &signed(&live, "GET", path, b""));
    let (status, body, _) = raw(&live, "GET", path, Some(header), b"").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        body["error"]["code"], "app_signature_invalid",
        "ADR 0110 item 13: a key that no app has must give app_signature_invalid"
    );
}

// ---- The signed request ----

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_condition_of_item_13_gives_401_app_signature_invalid() {
    let live = live_app().await;
    let (client, _, signer) = paired(&live, "Show tool").await;
    let path = "/app/v1/whoami";
    let ok = |s: Signed<'static>| header_of(&signer, &s);
    let expect_refused = |name: &'static str, status: StatusCode, body: Value| {
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{name}: {body}");
        assert_eq!(
            body["error"]["code"], "app_signature_invalid",
            "ADR 0110 item 13: {name} must give 401 app_signature_invalid. Refuse it in app_check."
        );
    };
    // A correct request passes.
    let (status, body, _) = raw(
        &live,
        "GET",
        path,
        Some(ok(signed(&live, "GET", path, b""))),
        b"",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // The time is more than 60 seconds off.
    for shift in [-61, 61] {
        let mut s = signed(&live, "GET", path, b"");
        s.created_at += shift;
        let (status, body, _) = raw(&live, "GET", path, Some(ok(s)), b"").await;
        expect_refused("a time 61 seconds off", status, body);
    }
    // The u tag is not the address of the request.
    let mut s = signed(&live, "GET", path, b"");
    s.url = format!("{}/app/v1/feeds", live.origin);
    let (status, body, _) = raw(&live, "GET", path, Some(ok(s)), b"").await;
    expect_refused("a u tag of another route", status, body);
    let mut s = signed(&live, "GET", path, b"");
    s.url = format!("https://other.example{path}");
    let (status, body, _) = raw(&live, "GET", path, Some(ok(s)), b"").await;
    expect_refused("a u tag of another origin", status, body);
    // The method tag is not the method.
    let s = signed(&live, "POST", path, b"");
    let (status, body, _) = raw(&live, "GET", path, Some(ok(s)), b"").await;
    expect_refused("a method tag of another method", status, body);
    // A body with no payload tag, and a wrong payload tag.
    let route = "/app/v1/feeds/1/live-items/g/status";
    let body_bytes = br#"{"status":"live","grant_key":"x"}"#;
    let mut s = signed(&live, "POST", route, body_bytes);
    s.payload = None;
    let (status, body, _) = raw(&live, "POST", route, Some(ok(s)), body_bytes).await;
    expect_refused("a body with no payload tag", status, body);
    let mut s = signed(&live, "POST", route, body_bytes);
    s.payload = Some(hex_sha256(b"another body"));
    let (status, body, _) = raw(&live, "POST", route, Some(ok(s)), body_bytes).await;
    expect_refused("a payload tag of another body", status, body);
    // The event is not correct: the content changed after the signature.
    let header = ok(signed(&live, "GET", path, b""));
    let tampered = {
        use base64::Engine as _;
        let encoded = header.strip_prefix("Nostr ").unwrap();
        let mut event: Value = serde_json::from_slice(
            &base64::engine::general_purpose::STANDARD
                .decode(encoded)
                .unwrap(),
        )
        .unwrap();
        event["content"] = json!("changed");
        format!(
            "Nostr {}",
            base64::engine::general_purpose::STANDARD.encode(event.to_string())
        )
    };
    let (status, body, _) = raw(&live, "GET", path, Some(tampered), b"").await;
    expect_refused("a changed event", status, body);
    // No header, and a header that is not an event.
    let (status, body, _) = raw(&live, "GET", path, None, b"").await;
    expect_refused("no header", status, body);
    let (status, body, _) = raw(&live, "GET", path, Some("Nostr !!".to_owned()), b"").await;
    expect_refused("a header that is not an event", status, body);
    // The key of the client still works after the refusals.
    assert!(on(&client, Client::whoami).await.is_ok());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_bearer_header_gives_401_app_key_required_and_the_app_layer_refuses_a_big_body() {
    let live = live_app().await;
    let (_, _, signer) = paired(&live, "Show tool").await;
    for token in ["an-old-token", TOKEN] {
        let (status, body, text) = raw(
            &live,
            "GET",
            "/app/v1/whoami",
            Some(format!("Bearer {token}")),
            b"",
        )
        .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(
            body["error"]["code"], "app_key_required",
            "ADR 0110 item 37: a Bearer header must give app_key_required"
        );
        assert!(!text.contains(token));
    }
    // A body over 64 KiB is refused before the hash.
    let route = "/app/v1/feeds/1/live-items/g/status";
    let big = vec![b'a'; 64 * 1024 + 1];
    let header = header_of(&signer, &signed(&live, "POST", route, &big));
    let (status, body, _) = raw(&live, "POST", route, Some(header), &big).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{body}");
    assert_eq!(body["error"]["code"], "body_too_large");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_api_and_auth_routes_refuse_the_nostr_header() {
    let live = live_app().await;
    let (_, _, signer) = paired(&live, "Show tool").await;
    let header = header_of(&signer, &signed(&live, "GET", "/api/v1/status", b""));
    for path in ["/api/v1/status", "/auth/v1/session"] {
        let (status, body, _) = raw(&live, "GET", path, Some(header.clone()), b"").await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{path}");
        assert_eq!(
            body["error"]["code"], "app_credential_refused",
            "ADR 0110 item 16: {path} must refuse the Nostr header. Check it in access::check."
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_repeated_event_is_refused_also_after_the_workspace_loads_again() {
    let live = live_app().await;
    let (_, _, signer) = paired(&live, "Show tool").await;
    let path = "/app/v1/whoami";
    let header = header_of(&signer, &signed(&live, "GET", path, b""));
    let (status, _, _) = raw(&live, "GET", path, Some(header.clone()), b"").await;
    assert_eq!(status, StatusCode::OK);
    let (status, body, _) = raw(&live, "GET", path, Some(header.clone()), b"").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        body["error"]["code"], "app_signature_invalid",
        "ADR 0110 item 15: a repeated event must be refused. Record the event ID before the route runs."
    );
    // A restart: a new workspace on the same folder has the same store.
    let workspace = workspace_for(live.app.data.path(), &live.origin, &live.offset);
    let (routes, _handle) = crate::workspace_router(workspace);
    let restarted = Live {
        app: App {
            router: memory_router(&routes),
            data: tempfile::tempdir().unwrap(),
            feeds: tempfile::tempdir().unwrap(),
        },
        handle: live.handle.clone(),
        origin: live.origin.clone(),
        offset: Arc::clone(&live.offset),
    };
    let (status, _, _) = raw(&restarted, "GET", path, Some(header), b"").await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "ADR 0110 item 15: the replay store must live in the collection, not in memory"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn after_the_server_clock_goes_back_an_accepted_event_is_refused() {
    let live = live_app().await;
    let (_, _, signer) = paired(&live, "Show tool").await;
    let path = "/app/v1/whoami";
    let header = header_of(&signer, &signed(&live, "GET", path, b""));
    let (status, _, _) = raw(&live, "GET", path, Some(header.clone()), b"").await;
    assert_eq!(status, StatusCode::OK);
    live.offset.store(-3600, Ordering::SeqCst);
    let (status, body, _) = raw(&live, "GET", path, Some(header), b"").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
    assert_eq!(body["error"]["code"], "app_signature_invalid");
    // An event of the new time is older than the latest accepted event by
    // more than 60 seconds, so it is stale (ADR 0110 item 13).
    let fresh = header_of(&signer, &signed(&live, "GET", path, b""));
    let (status, body, _) = raw(&live, "GET", path, Some(fresh), b"").await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "ADR 0110 item 13: an event that is more than 60 seconds earlier than the latest accepted event must be refused: {body}"
    );
}

// ---- Grants ----

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn feed_grant_approval_requires_an_active_app_and_rejects_duplicates() {
    let live = live_app().await;
    let id = set_up(&live.app).await;
    let path = format!("/api/v1/feeds/{id}/grants");
    let (status, error) = call(&live.app, "POST", &path, Some(json!({"app_id":99}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{error}");
    assert_eq!(error["error"]["code"], "app_required");
    let (client, app_id, _) = paired(&live, "Tool").await;
    let (status, grant) = call(&live.app, "POST", &path, Some(json!({"app_id":app_id}))).await;
    assert_eq!(status, StatusCode::OK, "{grant}");
    let (status, error) = call(&live.app, "POST", &path, Some(json!({"app_id":app_id}))).await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["error"]["code"], "grant_exists");
    assert_eq!(on(&client, Client::feeds).await.unwrap().len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_hidden_feed_cannot_get_a_feed_grant() {
    let live = live_app().await;
    let id = set_up(&live.app).await;
    let (_, app_id, _) = paired(&live, "Tool").await;
    let hidden = FEED.replace("</channel>", "<podcast:block>yes</podcast:block></channel>");
    std::fs::write(live.app.data.path().join("library/album/album.xml"), hidden).unwrap();
    let (status, body) = call(
        &live.app,
        "POST",
        &format!("/api/v1/feeds/{id}/grants"),
        Some(json!({ "app_id": app_id })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "feed_grant_not_allowed");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_granted_write_asks_the_time_with_the_lock_free_and_sets_the_build_date() {
    // ADR 0127 item 21. The servers say the time of the computer.
    let live = live_app().await;
    let id = set_up(&live.app).await;
    let (client, app_id, _) = paired(&live, "Show tool").await;
    let read = live.app.feeds.path().join("album.xml");
    let guid = granted_show(&live.app, id, app_id, &|| {
        std::fs::read_to_string(&read).unwrap()
    })
    .await;
    let log = TimeLog {
        free: Arc::new(std::sync::atomic::AtomicBool::new(true)),
        seen: Arc::default(),
    };
    let probe = TimeProbe {
        shared: live.handle.shared_for_test(),
        free: Arc::clone(&log.free),
        seen: Arc::clone(&log.seen),
        answer: Some(real_now()),
    };
    live.handle
        .with_workspace(move |w| {
            w.server_time = crate::workspace::ServerTimeSource(Arc::new(probe));
        })
        .await;
    assert!(!album_xml(&live).contains("lastBuildDate"));
    let grant_id = on(&client, Client::feeds).await.unwrap()[0].grant_id;
    assert_ne!(guid, "");
    on(&client, move |c| {
        c.set_status(
            grant_id,
            &show_guid(c, grant_id),
            studio_app_client::ShowStatus::Live,
        )
    })
    .await
    .unwrap();
    assert!(album_xml(&live).contains("<lastBuildDate>"));
    assert!(album_xml(&live).contains("status=\"live\""));
    assert_eq!(log.requests().len(), 2, "{:?}", log.requests());
    assert!(
        log.lock_was_free(),
        "ADR 0127 item 21: the time request of a granted write ran while the workspace was locked. Ask the servers in granted_change_timed."
    );
    // The next granted write in 10 minutes sends no new request.
    on(&client, move |c| {
        c.remove_live_value(grant_id, &show_guid(c, grant_id), None)
    })
    .await
    .unwrap();
    assert_eq!(log.requests().len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_connected_app_starts_a_show_sets_its_live_value_and_ends_it() {
    let live = live_app().await;
    let id = set_up(&live.app).await;
    let (client, app_id, _) = paired(&live, "Show tool").await;
    let read = live.app.feeds.path().join("album.xml");
    let _guid = granted_show(&live.app, id, app_id, &|| {
        std::fs::read_to_string(&read).unwrap()
    })
    .await;

    let shows = on(&client, Client::feeds).await.unwrap();
    assert_eq!(shows.len(), 1);
    let show = &shows[0];
    assert_eq!(show.feed_id, id);
    assert_eq!(show.feed_title.as_deref(), Some("Album"));

    assert_eq!(Some(show.live_value_origin.as_str()), Some(LIVE_ORIGIN));
    let grant_id = show.grant_id;

    let result = on(&client, move |c| {
        c.set_status(
            grant_id,
            &show_guid(c, grant_id),
            studio_app_client::ShowStatus::Live,
        )
    })
    .await
    .unwrap();
    assert_eq!(result.status.as_deref(), Some("live"));
    assert!(album_xml(&live).contains("status=\"live\""));
    let result = on(&client, move |c| {
        c.set_live_value(
            grant_id,
            &show_guid(c, grant_id),
            &studio_app_client::LiveValue {
                uri: "wss://example.com/value".into(),
                protocol: "socket.io".into(),
            },
        )
    })
    .await
    .unwrap();
    assert_eq!(result.live_value.unwrap().uri, "wss://example.com/value");
    assert!(album_xml(&live).contains("uri=\"wss://example.com/value\""));
    let result = on(&client, move |c| {
        c.remove_live_value(grant_id, &show_guid(c, grant_id), None)
    })
    .await
    .unwrap();
    assert!(result.live_value.is_none());
    assert!(!album_xml(&live).contains("liveValue"));
    let result = on(&client, move |c| {
        c.set_status(
            grant_id,
            &show_guid(c, grant_id),
            studio_app_client::ShowStatus::Ended,
        )
    })
    .await
    .unwrap();
    assert_eq!(result.status.as_deref(), Some("ended"));
    assert!(client.holds_grant_key(grant_id));
    assert_eq!(on(&client, Client::feeds).await.unwrap().len(), 1);

    let (status, grants) = call(
        &live.app,
        "GET",
        &format!("/api/v1/feeds/{id}/grants"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{grants}");
    assert_eq!(grants[0]["app_id"], app_id);
    let changes: Vec<&str> = grants[0]["writes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["change"].as_str().unwrap())
        .collect();
    assert_eq!(
        changes,
        ["go_live", "set_live_value", "remove_live_value", "end"]
    );
    // The app row shows the use.
    let (_, one) = call(&live.app, "GET", &format!("/api/v1/apps/{app_id}"), None).await;
    assert!(one["last_used_at"].is_i64());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_granted_live_value_on_another_origin_with_http_or_a_wrong_protocol_gives_400() {
    let live = live_app().await;
    let id = set_up(&live.app).await;
    let (client, app_id, _) = paired(&live, "Show tool").await;
    let read = live.app.feeds.path().join("album.xml");
    granted_show(&live.app, id, app_id, &|| {
        std::fs::read_to_string(&read).unwrap()
    })
    .await;
    let grant_id = on(&client, Client::feeds).await.unwrap()[0].grant_id;
    let before = album_xml(&live);
    let long = format!("wss://example.com/{}", "a".repeat(2049));
    for (uri, protocol) in [
        (
            "wss://other.example/value".to_owned(),
            "socket.io".to_owned(),
        ),
        (
            "wss://other.example/music".to_owned(),
            "musicindex".to_owned(),
        ),
        ("ws://example.com/value".to_owned(), "socket.io".to_owned()),
        (
            "wss://example.com/value".to_owned(),
            "bad protocol".to_owned(),
        ),
        ("wss://example.com/value".to_owned(), "p".repeat(33)),
        (long, "socket.io".to_owned()),
        (
            "wss://example.com/va\nlue".to_owned(),
            "socket.io".to_owned(),
        ),
    ] {
        let result = on(&client, move |c| {
            c.set_live_value(
                grant_id,
                &show_guid(c, grant_id),
                &studio_app_client::LiveValue { uri, protocol },
            )
        })
        .await;
        assert!(
            matches!(result, Err(ClientError::LiveValueInvalid)),
            "ADR 0110 item 26: a live value that is not on the origin of the grant must give 400 live_value_invalid: {result:?}"
        );
    }
    assert_eq!(album_xml(&live), before);
    // The user page keeps its own code for the same rule (task 072d).
    let (status, grants) = call(
        &live.app,
        "GET",
        &format!("/api/v1/feeds/{id}/grants"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let causes: Vec<&str> = grants[0]["writes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["cause"].as_str().unwrap())
        .collect();
    assert_eq!(causes, ["live_value_invalid"; 7]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_app_that_the_grant_does_not_name_gets_404_and_no_wrapper() {
    let live = live_app().await;
    let id = set_up(&live.app).await;
    let (_, app_id, _) = paired(&live, "One").await;
    let read = live.app.feeds.path().join("album.xml");
    granted_show(&live.app, id, app_id, &|| {
        std::fs::read_to_string(&read).unwrap()
    })
    .await;
    let (_, text) = add_app(&live, "Two").await;
    let two_signer = MemorySigner::generate().unwrap();
    let given = two_signer.clone();
    let two = tokio::task::spawn_blocking(move || {
        let text = PairingText::parse(&text).unwrap();
        Client::pair(&text, given, LIVE_ORIGIN)
    })
    .await
    .unwrap()
    .unwrap();
    let two = Arc::new(two);
    assert_eq!(on(&two, Client::feeds).await.unwrap().len(), 0);
    let (_, grants) = call(
        &live.app,
        "GET",
        &format!("/api/v1/feeds/{id}/grants"),
        None,
    )
    .await;
    let grant_id = grants[0]["id"].as_i64().unwrap();
    let result = on(&two, move |c| {
        c.set_status(
            grant_id,
            &show_guid(c, grant_id),
            studio_app_client::ShowStatus::Live,
        )
    })
    .await;
    assert!(
        matches!(result, Err(ClientError::NotGranted)),
        "ADR 0110 item 19: an app that the grant does not name must get 404: {result:?}"
    );
    assert!(!album_xml(&live).contains("status=\"live\""));
    // The wrapper route gives 404 too, and no wrapper.
    let route = format!("/app/v1/feeds/{grant_id}/wrapper");
    let header = header_of(&two_signer, &signed(&live, "GET", &route, b""));
    let (status, body, text) = raw(&live, "GET", &route, Some(header), b"").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert!(!text.contains("ciphertext"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_granted_change_with_a_changed_draft_is_refused_and_listed_with_the_feed_state() {
    let live = live_app().await;
    let id = set_up(&live.app).await;
    let (client, app_id, _) = paired(&live, "Show tool").await;
    let read = live.app.feeds.path().join("album.xml");
    granted_show(&live.app, id, app_id, &|| {
        std::fs::read_to_string(&read).unwrap()
    })
    .await;
    let grant_id = on(&client, Client::feeds).await.unwrap()[0].grant_id;
    // No draft change: the feed state has no notice.
    let (_, draft) = call(&live.app, "GET", &format!("/api/v1/feeds/{id}/draft"), None).await;
    assert_eq!(draft["grant_blocked_by_draft"], Value::Null);
    let mut model = draft["model"].clone();
    model["title"] = json!("Album (Deluxe)");
    let (status, edited) = call(
        &live.app,
        "PUT",
        &format!("/api/v1/feeds/{id}/draft"),
        Some(json!({ "revision": draft["revision"], "model": model })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let block = &edited["grant_blocked_by_draft"];
    assert_eq!(
        block["state"], "grant_blocked_by_draft",
        "ADR 0110 item 42: the feed state must give the notice. Call grant_blocked_by_draft in draft_json."
    );
    assert_eq!(block["app_name"], "Show tool");
    assert!(block["show_title"].is_null());
    assert!(block["start"].is_null());
    let before = album_xml(&live);
    let result = on(&client, move |c| {
        c.set_status(
            grant_id,
            &show_guid(c, grant_id),
            studio_app_client::ShowStatus::Live,
        )
    })
    .await;
    assert_eq!(
        result,
        Err(ClientError::DraftWithChanges),
        "ADR 0110 item 28: 409 draft_open gives DraftWithChanges. Fix map_error in studio-app-client"
    );
    assert_eq!(album_xml(&live), before);
    let (_, grants) = call(
        &live.app,
        "GET",
        &format!("/api/v1/feeds/{id}/grants"),
        None,
    )
    .await;
    assert_eq!(grants[0]["writes"][0]["cause"], "draft_with_changes");
    assert_eq!(grants[0]["writes"][0]["app_name"], "Show tool");
    assert_eq!(
        draft_model(&live.app, id).await["title"],
        "Album (Deluxe)",
        "the draft of the user must stay"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_expired_temporary_area_refuses_a_granted_write_and_records_the_cause() {
    let live = live_app().await;
    let times = Arc::new(studio_core::checked_time::ScriptedServerTime::empty());
    let server_time = crate::workspace::ServerTimeSource(times.clone());
    live.handle
        .with_workspace(move |w| w.server_time = server_time)
        .await;
    let feed = set_up(&live.app).await;
    let (client, app_id, _) = paired(&live, "Show tool").await;
    let guid = granted_show(&live.app, feed, app_id, &|| album_xml(&live)).await;
    let grant = on(&client, Client::feeds).await.unwrap()[0].grant_id;
    let root = live.app.data.path().to_path_buf();
    let temporary = root.join("temporary");
    std::fs::create_dir(&temporary).unwrap();
    let hosted = temporary.join("album.xml");
    let before = album_xml(&live);
    std::fs::write(&hosted, &before).unwrap();
    live.handle
        .run(move |w| {
            w.rules = Some(crate::ServerRules {
                storage_limit: 1 << 30,
                folder: root.clone(),
                library_root: root.join("library"),
                hold_assets: true,
                vault_idle: std::time::Duration::from_secs(600),
                vault_idle_max: std::time::Duration::from_secs(3600),
            });
            let present = w.collection.feed(FeedId(feed))?.connector_id.unwrap();
            let connector = w.collection.add_connector(
                "temporary",
                "Temporary area",
                r#"{"expired_at":1,"base_url":"https://music.example"}"#,
                None,
            )?;
            w.collection.set_feed_location(
                FeedId(feed),
                connector,
                "album.xml",
                Some("https://music.example/album.xml"),
            )?;
            // A planned move to a real file host does not change the write target.
            w.collection
                .set_draft_feed_move(FeedId(feed), present, "album.xml", None)?;
            Ok(())
        })
        .await
        .unwrap();

    let requests = times.requests();
    let item = guid.clone();
    let result = on(&client, move |c| {
        c.set_status(grant, &item, studio_app_client::ShowStatus::Live)
    })
    .await;
    assert_eq!(
        result,
        Err(ClientError::Other {
            status: 409,
            code: "temporary_expired".to_owned(),
        })
    );
    assert_eq!(std::fs::read_to_string(hosted).unwrap(), before);
    assert_eq!(album_xml(&live), before);
    assert_eq!(times.requests(), requests);
    let (_, grants) = call(
        &live.app,
        "GET",
        &format!("/api/v1/feeds/{feed}/grants"),
        None,
    )
    .await;
    assert_eq!(grants[0]["writes"][0]["cause"], "temporary_expired");
    assert_eq!(grants[0]["writes"][0]["item_guid"], guid);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stopping_a_grant_ends_it_for_the_connected_app() {
    let live = live_app().await;
    let id = set_up(&live.app).await;
    let (client, app_id, signer) = paired(&live, "Show tool").await;
    let read = live.app.feeds.path().join("album.xml");
    let guid = granted_show(&live.app, id, app_id, &|| {
        std::fs::read_to_string(&read).unwrap()
    })
    .await;
    let grant_id = on(&client, Client::feeds).await.unwrap()[0].grant_id;
    let (status, body) = call(
        &live.app,
        "DELETE",
        &format!("/api/v1/feeds/{id}/grants/{grant_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let path = format!("/app/v1/feeds/{grant_id}/live-items/{guid}/status");
    let bytes = br#"{"status":"live"}"#;
    let header = header_of(&signer, &signed(&live, "POST", &path, bytes));
    let (status, error, _) = raw(&live, "POST", &path, Some(header), bytes).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{error}");
    assert_eq!(error["error"]["code"], "no_grant");
    let result = on(&client, move |c| {
        c.set_status(grant_id, &guid, studio_app_client::ShowStatus::Live)
    })
    .await;
    assert_eq!(result, Err(ClientError::NotGranted));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_removal_of_an_app_ends_its_grants_and_the_app_gets_401() {
    let live = live_app().await;
    let id = set_up(&live.app).await;
    let (client, app_id, _) = paired(&live, "Show tool").await;
    let read = live.app.feeds.path().join("album.xml");
    granted_show(&live.app, id, app_id, &|| {
        std::fs::read_to_string(&read).unwrap()
    })
    .await;
    let (status, _) = call(&live.app, "DELETE", &format!("/api/v1/apps/{app_id}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let result = on(&client, Client::whoami).await;
    assert!(
        matches!(result, Err(ClientError::SignatureInvalid)),
        "ADR 0110 item 21: a removed app must get 401: {result:?}"
    );
    let (_, grants) = call(
        &live.app,
        "GET",
        &format!("/api/v1/feeds/{id}/grants"),
        None,
    )
    .await;
    assert!(grants[0]["ended_at"].is_i64());
}

// ---- Grant vaults ----

struct SftpShow {
    root: std::path::PathBuf,
    connector: i64,
    client: Arc<Client>,
    signer: MemorySigner,
    app_id: i64,
    grant: i64,
}

async fn sftp_show(
    live: &Live,
    server: &mut studio_core::testing::sshd::TestSshd,
) -> (i64, SftpShow) {
    let (client, app_id, signer) = paired(live, "Show tool").await;
    let mut body = sftp_body(server);
    let root = std::path::PathBuf::from(body["root"].as_str().unwrap());
    std::fs::write(root.join("album.xml"), FEED).unwrap();
    body["base_url"] = json!("https://cdn.example.com/feeds");
    let (status, connector) = call(&live.app, "POST", "/api/v1/connectors", Some(body)).await;
    assert_eq!(status, StatusCode::CREATED, "{connector}");
    let (status, feed) = call(
        &live.app,
        "POST",
        "/api/v1/feeds",
        Some(json!({ "connector_id": connector["id"], "path": "album.xml" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{feed}");
    set_library_root(&live.app);
    let id = feed["id"].as_i64().unwrap();
    let read = root.clone();
    granted_show(&live.app, id, app_id, &move || {
        std::fs::read_to_string(read.join("album.xml")).unwrap()
    })
    .await;
    let (_, grants) = call(
        &live.app,
        "GET",
        &format!("/api/v1/feeds/{id}/grants"),
        None,
    )
    .await;
    (
        id,
        SftpShow {
            root,
            connector: connector["id"].as_i64().unwrap(),
            client,
            signer,
            app_id,
            grant: grants[0]["id"].as_i64().unwrap(),
        },
    )
}

fn grant_files(app: &App) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(app.data.path().join("grants"))
        .map(|dir| {
            dir.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

async fn unlock(app: &App) {
    let (status, body) = call(
        app,
        "POST",
        "/api/v1/vault/unlock",
        Some(json!({ "passphrase": PASSPHRASE })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

async fn live_status(show: &SftpShow, status: &'static str) -> Result<(), ClientError> {
    let grant = show.grant;
    let status = if status == "live" {
        studio_app_client::ShowStatus::Live
    } else {
        studio_app_client::ShowStatus::Ended
    };
    on(&show.client, move |c| {
        c.set_status(grant, &show_guid(c, grant), status)
    })
    .await
    .map(|_| ())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_connected_app_writes_through_the_grant_vault_while_the_user_vault_is_locked() {
    let mut server = studio_core::testing::sshd::TestSshd::start();
    let live = live_app().await;
    let (_, show) = sftp_show(&live, &mut server).await;
    assert_eq!(grant_files(&live.app), [format!("{}.json", show.grant)]);
    lock(&live.app).await;
    let host_xml = || std::fs::read_to_string(show.root.join("album.xml")).unwrap();
    live_status(&show, "live").await.unwrap();
    assert!(host_xml().contains("status=\"live\""));
    let grant = show.grant;
    on(&show.client, move |c| {
        c.set_live_value(
            grant,
            &show_guid(c, grant),
            &studio_app_client::LiveValue {
                uri: "wss://example.com/value".into(),
                protocol: "socket.io".into(),
            },
        )
    })
    .await
    .unwrap();
    assert!(host_xml().contains("uri=\"wss://example.com/value\""));
    assert_eq!(grant_files(&live.app), [format!("{}.json", show.grant)]);
    live_status(&show, "ended").await.unwrap();
    assert!(host_xml().contains("status=\"ended\""));
    // The feed grant and its vault remain after an item ends.
    assert_eq!(grant_files(&live.app), [format!("{}.json", show.grant)]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_wrong_grant_vault_key_gives_409_and_the_list_has_the_cause() {
    let mut server = studio_core::testing::sshd::TestSshd::start();
    let live = live_app().await;
    let (id, show) = sftp_show(&live, &mut server).await;
    // A signed request with a key that does not open the grant vault.
    let route = format!("/app/v1/feeds/{}/live-items/show-1/status", show.grant);
    let body = br#"{"status":"live","grant_key":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="}"#;
    let header = header_of(&show.signer, &signed(&live, "POST", &route, body));
    let (status, error, _) = raw(&live, "POST", &route, Some(header), body).await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(
        error["error"]["code"], "grant_key_stale",
        "ADR 0110 item 23: a wrong grant vault key must give 423 vault_locked"
    );
    assert!(
        !std::fs::read_to_string(show.root.join("album.xml"))
            .unwrap()
            .contains("status=\"live\"")
    );
    let (_, grants) = call(
        &live.app,
        "GET",
        &format!("/api/v1/feeds/{id}/grants"),
        None,
    )
    .await;
    assert_eq!(grants[0]["writes"][0]["cause"], "grant_key_stale");
    // The right key still works.
    live_status(&show, "live").await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_granted_write_does_not_use_the_open_user_vault() {
    let mut server = studio_core::testing::sshd::TestSshd::start();
    let live = live_app().await;
    let (id, show) = sftp_show(&live, &mut server).await;
    // The user vault is open but has lost the secret of the host. In memory
    // only: the saved vault is not changed.
    let connector = show.connector;
    live.handle
        .with_workspace(move |w| {
            let secret_ref = w
                .collection
                .connector(studio_core::collection::ConnectorId(connector))
                .unwrap()
                .secret_ref
                .unwrap();
            assert!(w.vault.as_mut().unwrap().remove(&secret_ref));
        })
        .await;
    live_status(&show, "live").await.unwrap();
    assert!(
        std::fs::read_to_string(show.root.join("album.xml"))
            .unwrap()
            .contains("status=\"live\"")
    );
    let (status, _) = call(&live.app, "GET", &format!("/api/v1/feeds/{id}/diff"), None).await;
    assert_ne!(status, StatusCode::INTERNAL_SERVER_ERROR);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_secret_of_the_host_reaches_the_grant_vault_after_update_connector() {
    let mut server = studio_core::testing::sshd::TestSshd::start();
    let live = live_app().await;
    let (_, show) = sftp_show(&live, &mut server).await;
    let connector = show.connector;
    let set_secret = |secret: Option<String>| {
        let handle = live.handle.clone();
        async move {
            handle
                .with_workspace(move |w| {
                    let secret_ref = w
                        .collection
                        .connector(studio_core::collection::ConnectorId(connector))
                        .unwrap()
                        .secret_ref
                        .unwrap();
                    let vault = w.vault.as_mut().unwrap();
                    match secret {
                        Some(new) => {
                            vault.put(&secret_ref, new.as_bytes()).unwrap();
                            None
                        }
                        None => Some(
                            String::from_utf8(vault.get(&secret_ref).unwrap().unwrap().to_vec())
                                .unwrap(),
                        ),
                    }
                })
                .await
        }
    };
    let good = set_secret(None).await.unwrap();
    set_secret(Some(
        json!({ "private_key": "not a key", "passphrase": null }).to_string(),
    ))
    .await;
    let (status, _) = call(
        &live.app,
        "PUT",
        &format!("/api/v1/connectors/{connector}"),
        Some(json!({ "name": "Server 2" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(live_status(&show, "live").await.is_err());

    set_secret(Some(good)).await;
    let (status, _) = call(
        &live.app,
        "PUT",
        &format!("/api/v1/connectors/{connector}"),
        Some(json!({ "name": "Server 3" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    lock(&live.app).await;
    // The grant vault key changed, so the client reads the new wrapper after
    // the first refusal.
    let mut result = live_status(&show, "live").await;
    if result.is_err() {
        result = live_status(&show, "live").await;
    }
    assert!(
        result.is_ok(),
        "ADR 0058 item 7: update_connector must make the grant vault again with the new secret: {result:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_file_and_no_row_has_a_grant_vault_key_or_a_private_key() {
    let mut server = studio_core::testing::sshd::TestSshd::start();
    let live = live_app().await;
    let (_, show) = sftp_show(&live, &mut server).await;
    let grant = show.grant;
    let key = live
        .handle
        .with_workspace(move |w| {
            let record = format!("grant-vault/{grant}");
            let bytes = w.vault.as_ref().unwrap().get(&record).unwrap().unwrap();
            String::from_utf8(bytes.to_vec()).unwrap()
        })
        .await;
    live_status(&show, "live").await.unwrap();
    let mut files = 0;
    let mut pending = vec![live.app.data.path().to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            let bytes = std::fs::read(&path).unwrap();
            assert!(
                !bytes.windows(key.len()).any(|w| w == key.as_bytes()),
                "ADR 0110 item 23: {} must not hold the grant vault key. Keep the key in the user vault only",
                path.display()
            );
            files += 1;
        }
    }
    assert!(files >= 3, "the scan found {files} files");
    // The private key of the app is not on the disk: only a hex scan of its
    // public key would find it, and Studio never sees the private key.
    let (_, list) = call(&live.app, "GET", "/api/v1/apps", None).await;
    assert!(list[0].get("secret").is_none() && list[0].get("private_key").is_none());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_app_lists_its_shows_while_the_user_vault_is_locked() {
    let mut server = studio_core::testing::sshd::TestSshd::start();
    let live = live_app().await;
    let (_, show) = sftp_show(&live, &mut server).await;
    lock(&live.app).await;
    let shows = on(&show.client, Client::feeds).await.unwrap();
    assert_eq!(shows.len(), 1);
    assert_eq!(shows[0].grant_id, show.grant);
    assert_eq!(Some(shows[0].live_value_origin.as_str()), Some(LIVE_ORIGIN));
    // The first write works, and then the list is the same.
    live_status(&show, "live").await.unwrap();
    unlock(&live.app).await;
    let shows = on(&show.client, Client::feeds).await.unwrap();
    assert_eq!(shows.len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn after_the_removal_of_an_app_and_an_unlock_its_grant_vault_key_opens_no_grant_vault() {
    let mut server = studio_core::testing::sshd::TestSshd::start();
    let live = live_app().await;
    let (_, show) = sftp_show(&live, &mut server).await;
    let grant = show.grant;
    let key = live
        .handle
        .with_workspace(move |w| {
            let bytes = w
                .vault
                .as_ref()
                .unwrap()
                .get(&format!("grant-vault/{grant}"))
                .unwrap()
                .unwrap();
            String::from_utf8(bytes.to_vec()).unwrap()
        })
        .await;
    let path = live
        .app
        .data
        .path()
        .join("grants")
        .join(format!("{grant}.json"));
    let file = studio_core::vault::VaultFile::load(&path).unwrap();
    assert!(studio_core::grant_vault::open_with_key(file, &key).is_ok());
    let (status, _) = call(
        &live.app,
        "DELETE",
        &format!("/api/v1/apps/{}", show.app_id),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    lock(&live.app).await;
    unlock(&live.app).await;
    let opens = studio_core::vault::VaultFile::load(&path)
        .is_ok_and(|file| studio_core::grant_vault::open_with_key(file, &key).is_ok());
    assert!(
        !opens,
        "ADR 0110 item 21: the old grant vault key must open no current grant vault. Remove the grant vault of an ended grant"
    );
}

// ---- Logs ----

#[test]
fn no_log_line_of_the_app_routes_holds_a_body_a_header_a_pairing_text_or_a_key() {
    // The API has no log capture. The code logs with `eprintln!` only. This
    // test reads the source of the app layer and its routes, and refuses a
    // log macro there (ADR 0110 item 17). The manual check for the rest:
    // `grep -n "eprintln!\|println!\|dbg!" crates/api/src crates/server/src`
    // must show no argument that is a body, an Authorization header, an
    // event, a pairing text or a grant vault key.
    let source = include_str!("../routes.rs");
    let start = source.find("fn app_json").unwrap();
    let end = source
        .find("// ---- The NIP-46 signer of the user")
        .unwrap();
    let section = &source[start..end];
    for macro_name in ["println!", "eprintln!", "dbg!", "tracing::", "log::"] {
        assert!(
            !section.contains(macro_name),
            "ADR 0110 item 17: the routes of the connected apps must not log ({macro_name}). Return an error code and write nothing to a log."
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_granted_live_value_changes_one_protocol_and_delete_can_remove_each() {
    for medium in ["music", "podcast"] {
        let live = live_app().await;
        std::fs::write(
            live.app.feeds.path().join("album.xml"),
            FEED.replace(
                "<podcast:medium>music</podcast:medium>",
                &format!("<podcast:medium>{medium}</podcast:medium>"),
            ),
        )
        .unwrap();
        let id = set_up(&live.app).await;
        let (client, app_id, _) = paired(&live, "Show tool").await;
        let read = live.app.feeds.path().join("album.xml");
        granted_show(&live.app, id, app_id, &|| {
            std::fs::read_to_string(&read).unwrap()
        })
        .await;
        let grant_id = on(&client, Client::feeds).await.unwrap()[0].grant_id;
        for protocol in ["musicindex", "socket.io"] {
            on(&client, move |c| {
                c.set_live_value(
                    grant_id,
                    &show_guid(c, grant_id),
                    &studio_app_client::LiveValue {
                        uri: format!("wss://example.com/{protocol}"),
                        protocol: protocol.into(),
                    },
                )
            })
            .await
            .unwrap();
        }
        on(&client, move |c| {
            c.set_live_value(
                grant_id,
                &show_guid(c, grant_id),
                &studio_app_client::LiveValue {
                    uri: "wss://example.com/new".into(),
                    protocol: "musicindex".into(),
                },
            )
        })
        .await
        .unwrap();
        let shows = on(&client, move |c| c.live_items(grant_id)).await.unwrap();
        assert_eq!(shows[0].live_values[0].protocol, "socket.io");
        assert_eq!(shows[0].live_values.len(), 2);
        assert_eq!(shows[0].live_values[1].protocol, "musicindex");
        assert_eq!(shows[0].live_values[1].uri, "wss://example.com/new");
        let xml = album_xml(&live);
        assert!(
            xml.find("protocol=\"socket.io\"").unwrap()
                < xml.find("protocol=\"musicindex\"").unwrap()
        );
        let result = on(&client, move |c| {
            c.remove_live_value(grant_id, &show_guid(c, grant_id), Some("musicindex"))
        })
        .await
        .unwrap();
        assert_eq!(result.live_values.len(), 1);
        assert_eq!(result.live_values[0].protocol, "socket.io");
        assert!(!album_xml(&live).contains("musicindex"));
        on(&client, move |c| {
            c.set_live_value(
                grant_id,
                &show_guid(c, grant_id),
                &studio_app_client::LiveValue {
                    uri: "wss://example.com/music".into(),
                    protocol: "musicindex".into(),
                },
            )
        })
        .await
        .unwrap();
        let result = on(&client, move |c| {
            c.remove_live_value(grant_id, &show_guid(c, grant_id), None)
        })
        .await
        .unwrap();
        assert!(result.live_value.is_none());
        assert_eq!(result.live_values, []);
        assert!(!album_xml(&live).contains("liveValue"));
    }
}

fn live_fields() -> studio_app_client::LiveItemFields {
    studio_app_client::LiveItemFields {
        title: Some("App show".into()),
        start: Some("2099-12-08T12:00:00Z".into()),
        enclosure: Some(studio_app_client::LiveEnclosure {
            url: Some("https://example.com/live.mp3".into()),
            media_type: Some("audio/mpeg".into()),
            length: Some("0".into()),
        }),
        ..Default::default()
    }
}

async fn approve(live: &Live, feed: i64, app: i64) -> i64 {
    let (status, body) = call(
        &live.app,
        "POST",
        &format!("/api/v1/feeds/{feed}/grants"),
        Some(json!({"app_id": app})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["id"].as_i64().unwrap()
}

/// The item fields of [`live_fields`], with each field that a live item can
/// leave empty.
fn full_live_fields() -> studio_app_client::LiveItemFields {
    studio_app_client::LiveItemFields {
        description: Some("A show".into()),
        image: Some("https://example.com/show.jpg".into()),
        end: Some("2099-12-08T14:00:00Z".into()),
        content_link: Some(studio_app_client::LiveContentLink {
            url: Some("https://example.com/watch".into()),
            text: Some("Watch".into()),
        }),
        value: Some(studio_app_client::LiveItemValue {
            value_type: Some("lightning".into()),
            method: Some("lnaddress".into()),
            suggested: Some("0.00002".into()),
            recipients: vec![studio_app_client::LiveRecipient {
                name: Some("Artist".into()),
                recipient_type: Some("lnaddress".into()),
                address: Some("artist@example.com".into()),
                split: Some("100".into()),
                ..Default::default()
            }],
        }),
        ..live_fields()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_merge_patch_clears_each_optional_field_and_keeps_the_others() {
    use studio_app_client::LiveItemPatch;
    let live = live_app().await;
    let feed = set_up(&live.app).await;
    let (client, app, _) = paired(&live, "Tool").await;
    let grant = approve(&live, feed, app).await;
    lock(&live.app).await;
    let guid = on(&client, move |c| {
        c.create_live_item(grant, &full_live_fields())
    })
    .await
    .unwrap()
    .guid;
    let item = move |client: &studio_app_client::Client, guid: &str| {
        client
            .live_items(grant)
            .unwrap()
            .into_iter()
            .find(|item| item.guid == guid)
            .unwrap()
    };
    let g = guid.clone();
    let made = on(&client, move |c| item(c, &g)).await;
    assert_eq!(made.fields, full_live_fields());
    // ADR 0328 item 6: a clear is a change of a permitted field. Each clear
    // passes the diff check of item 24, and each other field stays.
    // A JSON null in the body is a clear (RFC 7396).
    let clear =
        |field: &str| -> LiveItemPatch { serde_json::from_value(json!({ field: null })).unwrap() };
    for name in ["description", "image", "end", "content_link", "value"] {
        let patch = clear(name);
        let g = guid.clone();
        on(&client, move |c| c.change_live_item(grant, &g, &patch))
            .await
            .unwrap_or_else(|e| panic!("the clear of {name} was refused: {e}"));
    }
    let g = guid.clone();
    let after = on(&client, move |c| item(c, &g)).await;
    assert_eq!(
        after.fields,
        live_fields(),
        "each optional field is empty, and the required fields stay"
    );
    let xml = album_xml(&live);
    let doc = Document::parse(&xml).unwrap();
    let element = doc
        .root()
        .child(Ns::None, "channel")
        .unwrap()
        .elements()
        .find(|e| {
            e.is(Ns::Podcast, "liveItem")
                && e.child(Ns::None, "guid").is_some_and(|g| g.text() == guid)
        })
        .unwrap();
    assert!(element.attribute("end").is_none());
    for (ns, name) in [
        (Ns::None, "description"),
        (Ns::Podcast, "contentLink"),
        (Ns::Podcast, "value"),
    ] {
        assert!(
            element.child(ns, name).is_none(),
            "the cleared {name} is still in the feed"
        );
    }
    // ADR 0328 item 6: a live item needs a title, a start and a stream.
    for field in ["title", "start", "enclosure"] {
        let patch = clear(field);
        let g = guid.clone();
        assert_eq!(
            on(&client, move |c| c.change_live_item(grant, &g, &patch)).await,
            Err(ClientError::FieldRequired {
                field: field.into()
            }),
        );
    }
    let g = guid.clone();
    let unchanged = on(&client, move |c| item(c, &g)).await;
    assert_eq!(unchanged.fields, live_fields());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[expect(
    clippy::too_many_lines,
    reason = "the test checks one grant through the full live item lifecycle"
)]
async fn one_feed_grant_covers_two_live_items_and_the_full_lifecycle() {
    let live = live_app().await;
    let channel_value = r#"<podcast:value type="lightning" method="lnaddress" suggested="0.00001"><podcast:valueRecipient name="Channel" type="lnaddress" address="channel@example.com" split="100"/></podcast:value>"#;
    std::fs::write(
        live.app.feeds.path().join("album.xml"),
        FEED.replace("<channel>", &format!("<channel>{channel_value}")),
    )
    .unwrap();
    let feed = set_up(&live.app).await;
    let (client, app, _) = paired(&live, "Tool").await;
    let grant = approve(&live, feed, app).await;
    lock(&live.app).await;
    let created = on(&client, move |c| c.create_live_item(grant, &live_fields()))
        .await
        .unwrap();
    let guid = created.guid;
    assert_eq!(uuid::Uuid::parse_str(&guid).unwrap().get_version_num(), 4);
    assert!(album_xml(&live).contains(&guid));
    let before = Feed::read(&Document::parse(&album_xml(&live)).unwrap()).unwrap();
    assert!(
        before
            .live_items
            .iter()
            .all(|item| item.item.values.is_empty())
    );
    assert_eq!(before.values.len(), 1);
    let other = on(&client, move |c| c.create_live_item(grant, &live_fields()))
        .await
        .unwrap();
    assert_ne!(guid, other.guid);
    assert_eq!(
        on(&client, move |c| c.live_items(grant))
            .await
            .unwrap()
            .len(),
        2
    );
    let g = guid.clone();
    on(&client, move |c| {
        c.change_live_item(
            grant,
            &g,
            &studio_app_client::LiveItemPatch::from(studio_app_client::LiveItemFields {
                title: Some("Prepared".into()),
                value: Some(studio_app_client::LiveItemValue {
                    value_type: Some("lightning".into()),
                    method: Some("lnaddress".into()),
                    suggested: Some("0.00002".into()),
                    recipients: vec![studio_app_client::LiveRecipient {
                        name: Some("Artist".into()),
                        recipient_type: Some("lnaddress".into()),
                        address: Some("artist@example.com".into()),
                        split: Some("100".into()),
                        fee: Some("false".into()),
                        custom_key: Some("818818".into()),
                        custom_value: Some("artist".into()),
                    }],
                }),
                ..Default::default()
            }),
        )
    })
    .await
    .unwrap();
    let xml = album_xml(&live);
    assert!(xml.contains("<title>Prepared</title>"));
    let doc = Document::parse(&xml).unwrap();
    let channel = doc.root().child(Ns::None, "channel").unwrap();
    let channel_block = channel.child(Ns::Podcast, "value").unwrap();
    assert_eq!(channel_block.attribute("suggested"), Some("0.00001"));
    assert_eq!(
        channel_block
            .child(Ns::Podcast, "valueRecipient")
            .unwrap()
            .attribute("address"),
        Some("channel@example.com")
    );
    let item = channel
        .elements()
        .find(|item| {
            item.is(Ns::Podcast, "liveItem")
                && item
                    .child(Ns::None, "guid")
                    .is_some_and(|g| g.text() == guid)
        })
        .unwrap();
    let block = item.child(Ns::Podcast, "value").unwrap();
    for (name, value) in [
        ("type", "lightning"),
        ("method", "lnaddress"),
        ("suggested", "0.00002"),
    ] {
        assert_eq!(block.attribute(name), Some(value));
    }
    let recipient = block.child(Ns::Podcast, "valueRecipient").unwrap();
    for (name, value) in [
        ("name", "Artist"),
        ("type", "lnaddress"),
        ("address", "artist@example.com"),
        ("split", "100"),
        ("fee", "false"),
        ("customKey", "818818"),
        ("customValue", "artist"),
    ] {
        assert_eq!(recipient.attribute(name), Some(value));
    }
    let after = Feed::read(&doc).unwrap();
    assert_eq!(before.values, after.values);
    assert!(xml.contains(channel_value));
    let g = guid.clone();
    on(&client, move |c| {
        c.set_live_value(
            grant,
            &g,
            &studio_app_client::LiveValue {
                uri: "wss://example.com/value".into(),
                protocol: "socket.io".into(),
            },
        )
    })
    .await
    .unwrap();
    assert!(album_xml(&live).contains("wss://example.com/value"));
    let g = guid.clone();
    on(&client, move |c| {
        c.set_status(grant, &g, studio_app_client::ShowStatus::Live)
    })
    .await
    .unwrap();
    assert!(album_xml(&live).contains("status=\"live\""));
    let g = guid.clone();
    assert_eq!(
        on(&client, move |c| c.delete_live_item(grant, &g)).await,
        Err(ClientError::ItemLive)
    );
    let g = guid.clone();
    on(&client, move |c| {
        c.set_status(grant, &g, studio_app_client::ShowStatus::Ended)
    })
    .await
    .unwrap();
    assert!(album_xml(&live).contains("status=\"ended\""));
    let g = guid.clone();
    assert_eq!(
        on(&client, move |c| c.change_live_item(
            grant,
            &g,
            &live_fields().into()
        ))
        .await,
        Err(ClientError::BadStatus)
    );
    let removed_guid = guid.clone();
    on(&client, move |c| c.delete_live_item(grant, &guid))
        .await
        .unwrap();
    assert!(!album_xml(&live).contains(&removed_guid));
    assert_eq!(
        on(&client, move |c| c.live_items(grant))
            .await
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        on(&client, move |c| c.set_status(
            grant,
            "missing",
            studio_app_client::ShowStatus::Live
        ))
        .await,
        Err(ClientError::NoItem)
    );
    let (_, history) = call(
        &live.app,
        "GET",
        &format!("/api/v1/feeds/{feed}/grants"),
        None,
    )
    .await;
    assert!(
        history[0]["writes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|w| w["item_guid"].is_string())
    );
    let (status, _) = call(
        &live.app,
        "DELETE",
        &format!("/api/v1/feeds/{feed}/grants/{grant}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        on(&client, move |c| c.live_items(grant)).await,
        Err(ClientError::NotGranted)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn granted_creation_checks_the_stream_and_the_pending_limit() {
    let live = live_app().await;
    let feed = set_up(&live.app).await;
    let (client, app, _) = paired(&live, "Tool").await;
    let grant = approve(&live, feed, app).await;
    let error = on(&client, move |c| {
        let mut fields = live_fields();
        fields.enclosure = None;
        c.create_live_item(grant, &fields)
    })
    .await
    .unwrap_err();
    assert_eq!(
        error,
        ClientError::LiveItemInvalid {
            field: "stream".into()
        }
    );
    let error = on(&client, move |c| {
        let mut fields = live_fields();
        fields.value = Some(studio_app_client::LiveItemValue::default());
        c.create_live_item(grant, &fields)
    })
    .await
    .unwrap_err();
    assert_eq!(
        error,
        ClientError::LiveItemInvalid {
            field: "value".into()
        }
    );
    for _ in 0..20 {
        on(&client, move |c| c.create_live_item(grant, &live_fields()))
            .await
            .unwrap();
    }
    assert_eq!(
        on(&client, move |c| c.create_live_item(grant, &live_fields())).await,
        Err(ClientError::TooManyPending)
    );
    assert_eq!(
        on(&client, move |c| c.live_items(grant))
            .await
            .unwrap()
            .len(),
        20
    );
    let (other, other_app, _) = paired(&live, "Other app").await;
    let other_grant = approve(&live, feed, other_app).await;
    assert_eq!(
        on(&other, move |c| c
            .create_live_item(other_grant, &live_fields()))
        .await,
        Err(ClientError::TooManyPending)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn old_show_routes_are_removed() {
    let live = live_app().await;
    let (_, _, signer) = paired(&live, "Tool").await;
    let request = signed(&live, "GET", "/app/v1/shows", &[]);
    let header = header_of(&signer, &request);
    let (status, _, _) = raw(&live, "GET", "/app/v1/shows", Some(header), &[]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

fn show_guid(client: &Client, grant: i64) -> String {
    client
        .live_items(grant)
        .ok()
        .and_then(|items| items.first().map(|item| item.guid.clone()))
        .unwrap_or_else(|| "missing".into())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn locked_approval_makes_no_grant_on_a_host_with_a_secret() {
    let mut server = studio_core::testing::sshd::TestSshd::start();
    let live = live_app().await;
    let (feed, show) = sftp_show(&live, &mut server).await;
    let path = format!("/api/v1/feeds/{feed}/grants");
    call(&live.app, "DELETE", &format!("{path}/{}", show.grant), None).await;
    lock(&live.app).await;
    let (status, error) = call(
        &live.app,
        "POST",
        &path,
        Some(json!({"app_id":show.app_id})),
    )
    .await;
    assert_eq!(status, StatusCode::LOCKED, "{error}");
    assert_eq!(error["error"]["code"], "vault_locked");
    let (_, grants) = call(&live.app, "GET", &path, None).await;
    assert_eq!(grants.as_array().unwrap().len(), 1);
    assert!(grants[0]["ended_at"].is_i64());
    assert_eq!(grant_files(&live.app), Vec::<String>::new());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_user_write_keeps_the_grant_key_and_the_next_locked_write_passes() {
    let mut server = studio_core::testing::sshd::TestSshd::start();
    let live = live_app().await;
    let (feed, show) = sftp_show(&live, &mut server).await;
    live_status(&show, "live").await.unwrap();
    let path = live
        .app
        .data
        .path()
        .join(format!("grants/{}.json", show.grant));
    let before = std::fs::read(&path).unwrap();
    let base = format!("/api/v1/feeds/{feed}");
    let (_, draft) = call(&live.app, "GET", &format!("{base}/draft"), None).await;
    let mut model = draft["model"].clone();
    model["title"] = json!("User title");
    let (status, answer) = call(
        &live.app,
        "PUT",
        &format!("{base}/draft"),
        Some(json!({"revision":draft["revision"],"model":model})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let (_, diff) = call(&live.app, "GET", &format!("{base}/diff"), None).await;
    let (status, answer) = call(
        &live.app,
        "POST",
        &format!("{base}/write"),
        Some(json!({"diff_id":diff["id"]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(std::fs::read(&path).unwrap(), before);
    lock(&live.app).await;
    live_status(&show, "ended").await.unwrap();
    assert!(show.client.holds_grant_key(show.grant));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_changed_host_secret_returns_stale_and_the_client_refreshes_its_key() {
    let mut server = studio_core::testing::sshd::TestSshd::start();
    let live = live_app().await;
    let (_, show) = sftp_show(&live, &mut server).await;
    live_status(&show, "live").await.unwrap();
    let connector = show.connector;
    live.handle
        .with_workspace(move |w| {
            let row = w
                .collection
                .connector(studio_core::collection::ConnectorId(connector))
                .unwrap();
            let secret = row.secret_ref.unwrap();
            let vault = w.vault.as_mut().unwrap();
            let mut value = vault.get(&secret).unwrap().unwrap().to_vec();
            value.push(b' ');
            vault.put(&secret, &value).unwrap();
        })
        .await;
    let path = live
        .app
        .data
        .path()
        .join(format!("grants/{}.json", show.grant));
    let before = std::fs::read(&path).unwrap();
    let (status, answer) = call(
        &live.app,
        "PUT",
        &format!("/api/v1/connectors/{connector}"),
        Some(json!({"name":"Changed secret"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_ne!(std::fs::read(&path).unwrap(), before);
    lock(&live.app).await;
    live_status(&show, "ended").await.unwrap();
    let connection =
        rusqlite::Connection::open(live.app.data.path().join("collection.sqlite")).unwrap();
    let stale: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM grant_writes WHERE feed_grant_id=?1 AND cause='grant_key_stale'",
            [show.grant],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(stale, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_incomplete_grant_vault_is_repaired_at_unlock() {
    let mut server = studio_core::testing::sshd::TestSshd::start();
    let live = live_app().await;
    let (_, show) = sftp_show(&live, &mut server).await;
    let grant = show.grant;
    live.handle
        .with_workspace(move |w| {
            let key = w
                .vault
                .as_ref()
                .unwrap()
                .get(&format!("grant-vault/{grant}"))
                .unwrap()
                .unwrap();
            let key = String::from_utf8(key.to_vec()).unwrap();
            let file = studio_core::vault::VaultFile::load(&w.grant_vault_path(grant)).unwrap();
            let mut open = file.open_with_key(&key).unwrap();
            let ids: Vec<String> = open.ids().map(str::to_owned).collect();
            for id in ids {
                open.remove(&id);
            }
            open.file().save(&w.grant_vault_path(grant)).unwrap();
        })
        .await;
    lock(&live.app).await;
    assert_eq!(
        live_status(&show, "live").await,
        Err(ClientError::GrantVaultIncomplete)
    );
    unlock(&live.app).await;
    lock(&live.app).await;
    live_status(&show, "live").await.unwrap();
}

fn change_hosted_feed(live: &Live, edit: impl FnOnce(&mut Feed)) {
    let mut doc = Document::parse(&album_xml(live)).unwrap();
    let original = doc.clone();
    let mut feed = Feed::read(&doc).unwrap();
    edit(&mut feed);
    feed.write_hosted(&mut doc, Some(&original)).unwrap();
    std::fs::write(live.app.feeds.path().join("album.xml"), doc.write()).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_granted_status_change_validates_the_stream_before_the_probe() {
    struct NoProbe;
    impl studio_core::stream::StreamCheck for NoProbe {
        fn check_stream(&self, _url: &str) -> studio_core::stream::StreamStatus {
            panic!("an invalid live item must not reach the stream probe");
        }
    }
    let live = live_app().await;
    let feed = set_up(&live.app).await;
    let (client, app, signer) = paired(&live, "Tool").await;
    let grant = approve(&live, feed, app).await;
    let created = on(&client, move |c| c.create_live_item(grant, &live_fields()))
        .await
        .unwrap();
    change_hosted_feed(&live, |feed| feed.live_items[0].item.enclosure = None);
    live.handle
        .with_workspace(|w| {
            w.stream_check = Some(crate::workspace::StreamChecker(Arc::new(NoProbe)));
        })
        .await;
    let path = format!("/app/v1/feeds/{grant}/live-items/{}/status", created.guid);
    let bytes = br#"{"grant_key":"key","status":"live"}"#;
    let header = header_of(&signer, &signed(&live, "POST", &path, bytes));
    let (status, error, _) = raw(&live, "POST", &path, Some(header), bytes).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{error}");
    assert_eq!(error["error"]["code"], "live_item_invalid");
    assert_eq!(error["error"]["details"]["field"], "stream");
    assert!(album_xml(&live).contains("status=\"pending\""));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_granted_write_preserves_validation_fields_of_other_live_items() {
    let live = live_app().await;
    let feed = set_up(&live.app).await;
    let (client, app, signer) = paired(&live, "Tool").await;
    let grant = approve(&live, feed, app).await;
    let created = on(&client, move |c| c.create_live_item(grant, &live_fields()))
        .await
        .unwrap();
    on(&client, move |c| c.create_live_item(grant, &live_fields()))
        .await
        .unwrap();
    let original = album_xml(&live);
    let path = format!("/app/v1/feeds/{grant}/live-items/{}", created.guid);
    for field in ["start", "end", "status"] {
        std::fs::write(live.app.feeds.path().join("album.xml"), &original).unwrap();
        change_hosted_feed(&live, |feed| {
            let item = &mut feed.live_items[1];
            match field {
                "start" => item.start = None,
                "end" => item.end = Some("invalid".into()),
                "status" => item.status = Some("invalid".into()),
                _ => unreachable!(),
            }
        });
        let bytes = br#"{"grant_key":"key","title":"Changed"}"#;
        let header = header_of(&signer, &signed(&live, "PATCH", &path, bytes));
        let (status, error, _) = raw(&live, "PATCH", &path, Some(header), bytes).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{error}");
        assert_eq!(error["error"]["code"], "live_item_invalid");
        assert_eq!(error["error"]["details"]["field"], field);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn refused_fields_and_ended_grants_enter_the_grant_history() {
    let live = live_app().await;
    let feed = set_up(&live.app).await;
    let (_, app, signer) = paired(&live, "Tool").await;
    let grant = approve(&live, feed, app).await;
    let path = format!("/app/v1/feeds/{grant}/live-items/item-guid");
    let bytes = br#"{"guid":"forbidden"}"#;
    let header = header_of(&signer, &signed(&live, "PATCH", &path, bytes));
    let (status, error, _) = raw(&live, "PATCH", &path, Some(header), bytes).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    assert_eq!(error["error"]["code"], "invalid_body");
    let (status, _) = call(
        &live.app,
        "DELETE",
        &format!("/api/v1/feeds/{feed}/grants/{grant}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let bytes = br#"{"title":"Changed"}"#;
    let header = header_of(&signer, &signed(&live, "PATCH", &path, bytes));
    let (status, error, _) = raw(&live, "PATCH", &path, Some(header), bytes).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{error}");
    assert_eq!(error["error"]["code"], "no_grant");
    let (_, rows) = call(
        &live.app,
        "GET",
        &format!("/api/v1/feeds/{feed}/grants"),
        None,
    )
    .await;
    let writes = rows[0]["writes"].as_array().unwrap();
    assert_eq!(writes.len(), 2);
    assert!(writes.iter().all(|r| r["item_guid"] == "item-guid"));
    assert!(writes.iter().any(|r| r["cause"] == "invalid_body"));
    assert!(writes.iter().any(|r| r["cause"] == "no_grant"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_created_item_returns_201_when_the_host_refuses_reads_after_the_write() {
    let server = studio_core::testing::fake_s3::FakeS3::start("bk");
    let live = live_app().await;
    let feed = set_up(&live.app).await;
    let (_, app, signer) = paired(&live, "Tool").await;
    server.put_object("feeds/album.xml", album_xml(&live).as_bytes());
    let (status, host) = call(
        &live.app,
        "POST",
        "/api/v1/connectors",
        Some(s3_body(&server)),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{host}");
    let connector = studio_core::collection::ConnectorId(host["id"].as_i64().unwrap());
    live.handle
        .run(move |w| {
            w.collection.set_feed_location(
                FeedId(feed),
                connector,
                "album.xml",
                Some("https://cdn.example.com/feeds/album.xml"),
            )?;
            Ok(())
        })
        .await
        .unwrap();
    let grant = approve(&live, feed, app).await;
    let path = format!("/app/v1/feeds/{grant}/wrapper");
    let header = header_of(&signer, &signed(&live, "GET", &path, b""));
    let (status, wrapper, _) = raw(&live, "GET", &path, Some(header), b"").await;
    assert_eq!(status, StatusCode::OK, "{wrapper}");
    let sender =
        studio_app_client::nostr::prelude::PublicKey::from_hex(wrapper["sender"].as_str().unwrap())
            .unwrap();
    let key = signer
        .nip44_decrypt(&sender, wrapper["ciphertext"].as_str().unwrap())
        .unwrap();
    let mut body = serde_json::to_value(live_fields()).unwrap();
    body["grant_key"] = json!(key.as_str());
    let bytes = serde_json::to_vec(&body).unwrap();
    server.refuse_reads_after_put();
    let path = format!("/app/v1/feeds/{grant}/live-items");
    let header = header_of(&signer, &signed(&live, "POST", &path, &bytes));
    let (status, result, _) = raw(&live, "POST", &path, Some(header), &bytes).await;
    assert_eq!(status, StatusCode::CREATED, "{result}");
    assert_eq!(result["status"], "pending");
    assert!(result["version"].is_string());
    let guid = result["guid"].as_str().unwrap();
    let xml = String::from_utf8(server.object("feeds/album.xml").unwrap()).unwrap();
    assert!(xml.contains(guid));
    live.handle
        .run(move |w| {
            assert!(w.hosts()?.get(connector)?.read("album.xml").is_err());
            Ok(())
        })
        .await
        .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn f230_6a_malformed_granted_writes_enter_only_the_app_own_grant_history() {
    let live = live_app().await;
    live.handle
        .with_workspace(|w| {
            w.server_time = crate::workspace::ServerTimeSource(Arc::new(
                studio_core::checked_time::ScriptedServerTime::empty(),
            ));
        })
        .await;
    let feed = set_up(&live.app).await;
    let (_, app, signer) = paired(&live, "Tool").await;
    let (_, _, other) = paired(&live, "Other").await;
    let grant = approve(&live, feed, app).await;
    let items = format!("/app/v1/feeds/{grant}/live-items");
    let item = format!("{items}/item-guid");
    let status_path = format!("{item}/status");
    let value_path = format!("{item}/live-value");
    for (method, path, bytes) in [
        ("POST", items.as_str(), br#"{"title":1}"#.as_slice()),
        ("POST", &status_path, br#"{"status":1}"#),
        ("PUT", &value_path, br#"{"uri":1}"#),
        ("DELETE", &value_path, br#"{"protocol":1}"#),
        ("DELETE", &item, br#"{"grant_key":1}"#),
    ] {
        for key in [&signer, &other] {
            let header = header_of(key, &signed(&live, method, path, bytes));
            let (status, error, _) = raw(&live, method, path, Some(header), bytes).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
            assert_eq!(error["error"]["code"], "invalid_body");
        }
    }
    let (_, rows) = call(
        &live.app,
        "GET",
        &format!("/api/v1/feeds/{feed}/grants"),
        None,
    )
    .await;
    let writes = rows[0]["writes"].as_array().unwrap();
    assert_eq!(writes.len(), 5, "{rows}");
    assert!(
        writes
            .iter()
            .all(|record| record["cause"] == "invalid_body")
    );
    assert!(writes.iter().any(|record| record["change"] == "create"));
    assert_eq!(
        writes
            .iter()
            .filter(|record| record["item_guid"] == "item-guid")
            .count(),
        4
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn f230_6a_only_app_created_pending_items_count() {
    let live = live_app().await;
    live.handle
        .with_workspace(|w| {
            w.server_time = crate::workspace::ServerTimeSource(Arc::new(
                studio_core::checked_time::ScriptedServerTime::empty(),
            ));
        })
        .await;
    let feed = set_up(&live.app).await;
    let (client, app, _) = paired(&live, "Show tool").await;
    let path = live.app.feeds.path().join("album.xml");
    granted_show(&live.app, feed, app, &|| {
        std::fs::read_to_string(&path).unwrap()
    })
    .await;
    let grant = on(&client, Client::feeds).await.unwrap()[0].grant_id;
    for _ in 0..20 {
        on(&client, move |c| c.create_live_item(grant, &live_fields()))
            .await
            .unwrap();
    }
    assert_eq!(
        on(&client, move |c| c.live_items(grant))
            .await
            .unwrap()
            .len(),
        21
    );
    // The file host has the item although a later step failed.
    rusqlite::Connection::open(live.app.data.path().join("collection.sqlite"))
        .unwrap()
        .execute(
            "UPDATE grant_writes SET cause = 'write_not_verified'
             WHERE id = (SELECT MAX(id) FROM grant_writes WHERE change = 'create')",
            [],
        )
        .unwrap();
    assert_eq!(
        on(&client, move |c| c.create_live_item(grant, &live_fields())).await,
        Err(ClientError::TooManyPending)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn f230_6a_granted_write_places_new_metadata_after_existing_metadata() {
    let live = live_app().await;
    live.handle
        .with_workspace(|w| {
            w.server_time = crate::workspace::ServerTimeSource(Arc::new(
                studio_core::checked_time::ScriptedServerTime::empty(),
            ));
        })
        .await;
    let feed = set_up(&live.app).await;
    let (client, app, _) = paired(&live, "Tool").await;
    let grant = approve(&live, feed, app).await;
    let xml = album_xml(&live).replace("<item>", "<copyright>Example</copyright><item>");
    std::fs::write(live.app.feeds.path().join("album.xml"), xml).unwrap();
    live.handle
        .with_workspace(|w| {
            let mut keeper = w.time_keeper.lock().unwrap();
            keeper.record(w.index.base_url(), real_now(), real_now());
        })
        .await;
    on(&client, move |c| c.create_live_item(grant, &live_fields()))
        .await
        .unwrap();
    let xml = album_xml(&live);
    let copyright = xml.find("<copyright>").unwrap();
    let generator = xml.find("<generator>").unwrap();
    let date = xml.find("<lastBuildDate>").unwrap();
    let item = xml.find("<item>").unwrap();
    assert!(
        copyright < generator && generator < date && date < item,
        "{xml}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_granted_write_without_the_grant_key_is_refused_for_a_host_with_no_secret() {
    let live = live_app().await;
    let feed = set_up(&live.app).await;
    let (_, app, signer) = paired(&live, "Tool").await;
    let grant = approve(&live, feed, app).await;
    let before = album_xml(&live);
    let path = format!("/app/v1/feeds/{grant}/live-items");
    let bytes = serde_json::to_vec(&live_fields()).unwrap();
    let header = header_of(&signer, &signed(&live, "POST", &path, &bytes));
    let (_, error, _) = raw(&live, "POST", &path, Some(header), &bytes).await;
    assert_eq!(
        error["error"]["code"], "grant_key_stale",
        "ADR 0364 item 41: a granted write needs grant_key. Check it in open_grant_vault. {error}"
    );
    assert_eq!(album_xml(&live), before);
    let (_, rows) = call(
        &live.app,
        "GET",
        &format!("/api/v1/feeds/{feed}/grants"),
        None,
    )
    .await;
    assert_eq!(rows[0]["writes"][0]["cause"], "grant_key_stale", "{rows}");
}
