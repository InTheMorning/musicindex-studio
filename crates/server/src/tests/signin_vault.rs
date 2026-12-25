//! A sign-in opens the vault before the session starts (ADR 0347).

use super::*;
use studio_core::vault::{OpenVault, VaultFile, VaultMethod};

fn vault_path(app: &App) -> std::path::PathBuf {
    let folder = app.state.accounts.folders().unwrap().remove(0).1;
    app.state.users.folder_path(&folder).join("vault.json")
}

fn no_session(reply: &Reply) {
    assert!(!reply.headers.contains_key(header::SET_COOKIE));
    assert!(reply.json["csrf"].is_null());
}

fn session_count(app: &App) -> i64 {
    let db = rusqlite::Connection::open(app.data.path().join("server.sqlite")).unwrap();
    db.query_row("SELECT COUNT(*) FROM sessions", [], |row| row.get(0))
        .unwrap()
}

async fn incomplete(app: &App, keys: &Keys) -> String {
    let first = send(
        app,
        call(
            "POST",
            "/auth/v1/nostr",
            Some(json!({
                "event": good_event(keys, &new_challenge(app).await), "recovery_key": true,
            })),
        ),
    )
    .await;
    assert_eq!(first.status, StatusCode::CREATED);
    let recovery = first.json["recovery_key"].as_str().unwrap().to_owned();
    assert_eq!(
        send(app, sign_out_call(&who_of(&first))).await.status,
        StatusCode::OK
    );
    recovery
}

#[tokio::test]
async fn an_incomplete_sign_up_replaces_both_wrappers_after_the_signer_answers() {
    let app = app(Signup::Open);
    let keys = new_keys();
    let old_recovery = incomplete(&app, &keys).await;
    let path = vault_path(&app);
    let old = VaultFile::load(&path).unwrap();
    assert!(old.ids().next().is_none());
    let app = restart(app);
    let first = nostr_sign_in(&app, &keys).await;
    assert_eq!(first.status, StatusCode::OK);
    no_session(&first);
    assert_eq!(session_count(&app), 0);
    let unchanged = VaultFile::load(&path).unwrap() == old;
    assert!(unchanged);
    let signed_in = finish_nostr(&app, &keys, &first).await;
    assert_eq!(signed_in.status, StatusCode::OK);
    assert_eq!(signed_in.json["vault"], "open");
    assert_eq!(signed_in.json["recovery_replaced"], true);
    let recovery = signed_in.json["recovery_key"].as_str().unwrap();
    let replaced = recovery != old_recovery;
    assert!(replaced);
    let file = VaultFile::load(&path).unwrap();
    assert_ne!(file.vault_id(), old.vault_id());
    assert!(file.clone().open_with_recovery_key(&old_recovery).is_err());
    assert!(file.clone().open_with_recovery_key(recovery).is_ok());
    assert!(file.methods().contains(&VaultMethod::Nostr {
        pubkey: keys.public_key().to_hex()
    }));
    let who = who_of(&signed_in);
    assert_eq!(session_json(&app, &who).await["vault"], "open");
    send(&app, sign_out_call(&who)).await;
    let first = nostr_sign_in(&app, &keys).await;
    let again = finish_nostr(&app, &keys, &first).await;
    assert_eq!(again.status, StatusCode::OK);
    assert!(again.json["recovery_key"].is_null());
    assert_eq!(again.json["recovery_replaced"], false);
    let unchanged = VaultFile::load(&path).unwrap() == file;
    assert!(unchanged);
    assert!(!path.with_extension("json.tmp").exists());
}

#[tokio::test]
async fn secret_records_stop_the_replacement_without_the_vault_key() {
    let app = app(Signup::Open);
    let keys = new_keys();
    let recovery = incomplete(&app, &keys).await;
    let path = vault_path(&app);
    let mut vault = VaultFile::load(&path)
        .unwrap()
        .open_with_recovery_key(&recovery)
        .unwrap();
    vault.put("host-secret", b"test secret").unwrap();
    vault.file().save(&path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let app = restart(app);
    let failed = nostr_sign_in(&app, &keys).await;
    assert_eq!(failed.status, StatusCode::UNAUTHORIZED);
    assert_eq!(failed.code(), "sign_in_vault_failed");
    no_session(&failed);
    assert_eq!(session_count(&app), 0);
    let unchanged = std::fs::read(&path).unwrap() == bytes;
    assert!(unchanged);
    let file = VaultFile::load(&path).unwrap();
    assert_eq!(file.ids().collect::<Vec<_>>(), vec!["host-secret"]);
    assert!(
        file.open_with_recovery_key(&recovery)
            .unwrap()
            .get("host-secret")
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
async fn a_complete_vault_without_the_signer_wrapper_is_kept() {
    let app = app(Signup::Open);
    let keys = new_keys();
    incomplete(&app, &keys).await;
    let path = vault_path(&app);
    let vault = OpenVault::create(PASS_ONE).unwrap();
    vault.file().save(&path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let app = restart(app);
    let failed = nostr_sign_in(&app, &keys).await;
    assert_eq!(failed.code(), "sign_in_vault_failed");
    no_session(&failed);
    assert_eq!(session_count(&app), 0);
    let unchanged = std::fs::read(&path).unwrap() == bytes;
    assert!(unchanged);
}

#[tokio::test]
async fn a_sign_in_token_works_once_also_after_a_wrong_key() {
    let app = app(Signup::Open);
    let keys = new_keys();
    incomplete(&app, &keys).await;
    let first = nostr_sign_in(&app, &keys).await;
    let token = first.json["sign_in_token"].as_str().unwrap();
    let wrong = send(
        &app,
        call(
            "POST",
            "/auth/v1/nostr/open",
            Some(json!({
                "sign_in_token": token, "key": "wrong",
            })),
        ),
    )
    .await;
    assert_eq!(wrong.code(), "sign_in_vault_failed");
    no_session(&wrong);
    let replay = finish_nostr(&app, &keys, &first).await;
    assert_eq!(replay.code(), "challenge_invalid");
    no_session(&replay);
    assert_eq!(session_count(&app), 0);
    let first = nostr_sign_in(&app, &keys).await;
    let (one, two) = tokio::join!(
        finish_nostr(&app, &keys, &first),
        finish_nostr(&app, &keys, &first)
    );
    let mut statuses = [one.status, two.status];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::OK, StatusCode::UNAUTHORIZED]);
    assert_eq!(session_count(&app), 1);
    let replay = finish_nostr(&app, &keys, &first).await;
    assert_eq!(replay.code(), "challenge_invalid");
}

#[tokio::test]
async fn a_record_added_while_the_signer_waits_stops_the_replacement() {
    let app = app(Signup::Open);
    let keys = new_keys();
    let recovery = incomplete(&app, &keys).await;
    let first = nostr_sign_in(&app, &keys).await;
    let path = vault_path(&app);
    let mut vault = VaultFile::load(&path)
        .unwrap()
        .open_with_recovery_key(&recovery)
        .unwrap();
    vault.put("host-secret", b"test secret").unwrap();
    vault.file().save(&path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let failed = finish_nostr(&app, &keys, &first).await;
    assert_eq!(failed.code(), "sign_in_vault_changed");
    no_session(&failed);
    let unchanged = std::fs::read(&path).unwrap() == bytes;
    assert!(unchanged);
    assert_eq!(session_count(&app), 0);
}

#[tokio::test]
async fn two_repair_tokens_cannot_replace_each_others_vault() {
    let app = app(Signup::Open);
    let keys = new_keys();
    incomplete(&app, &keys).await;
    let first = nostr_sign_in(&app, &keys).await;
    let second = nostr_sign_in(&app, &keys).await;
    assert_eq!(
        finish_nostr(&app, &keys, &first).await.status,
        StatusCode::OK
    );
    let bytes = std::fs::read(vault_path(&app)).unwrap();
    let refused = finish_nostr(&app, &keys, &second).await;
    assert_eq!(refused.code(), "sign_in_vault_changed");
    no_session(&refused);
    let unchanged = std::fs::read(vault_path(&app)).unwrap() == bytes;
    assert!(unchanged);
    assert_eq!(session_count(&app), 1);
}

#[tokio::test]
async fn nip46_repairs_an_empty_vault_and_the_new_recovery_key_opens_it() {
    let remote = remote_app(Signup::Open, 10_000);
    let app = &remote.app;
    let pubkey = remote.signer.public_key().to_hex();
    let folder = crate::accounts::random_hex(16).unwrap();
    let id = app
        .state
        .accounts
        .sign_up_nostr(None, &pubkey, &folder)
        .unwrap();
    let user = app.state.users.get(id, &folder).await.unwrap();
    let old_recovery = user.handle.create_vault(None, true).await.unwrap().unwrap();
    user.handle.lock().await.unwrap();
    let path = vault_path(app);
    let old_id = VaultFile::load(&path).unwrap().vault_id().to_owned();
    let bytes = std::fs::read(&path).unwrap();
    remote.signer.set_behavior(Behavior::WrongDecrypt);
    let connection = bunker_connect(&remote).await;
    let failed = nip46_sign_in(app, &connection, None).await;
    assert_eq!(failed.code(), "sign_in_vault_failed");
    no_session(&failed);
    assert_eq!(session_count(app), 0);
    let unchanged = std::fs::read(&path).unwrap() == bytes;
    assert!(unchanged);
    remote.signer.set_behavior(Behavior::Normal);
    let connection = bunker_connect(&remote).await;
    let signed_in = nip46_sign_in(app, &connection, None).await;
    assert_eq!(signed_in.status, StatusCode::OK);
    assert_eq!(signed_in.json["vault"], "open");
    assert_eq!(signed_in.json["recovery_replaced"], true);
    let file = VaultFile::load(&path).unwrap();
    assert_ne!(file.vault_id(), old_id);
    assert!(file.clone().open_with_recovery_key(&old_recovery).is_err());
    assert!(
        file.open_with_recovery_key(signed_in.json["recovery_key"].as_str().unwrap())
            .is_ok()
    );
    assert_eq!(
        user.handle.vault_state().await.unwrap(),
        studio_api::VaultState::Open
    );
}

#[tokio::test]
async fn nip46_keeps_a_vault_with_records_and_gives_no_session() {
    let remote = remote_app(Signup::Open, 10_000);
    let app = &remote.app;
    let pubkey = remote.signer.public_key().to_hex();
    let folder = crate::accounts::random_hex(16).unwrap();
    app.state
        .accounts
        .sign_up_nostr(None, &pubkey, &folder)
        .unwrap();
    std::fs::create_dir_all(app.state.users.folder_path(&folder)).unwrap();
    let mut vault = OpenVault::create_with_no_wrapper().unwrap();
    vault.add_recovery_key().unwrap();
    vault.put("host-secret", b"test secret").unwrap();
    let path = vault_path(app);
    vault.file().save(&path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let connection = bunker_connect(&remote).await;
    let failed = nip46_sign_in(app, &connection, None).await;
    assert_eq!(failed.code(), "sign_in_vault_failed");
    no_session(&failed);
    assert_eq!(session_count(app), 0);
    let unchanged = std::fs::read(&path).unwrap() == bytes;
    assert!(unchanged);
}

#[tokio::test]
async fn nip46_refuses_a_wrong_decryption_of_an_existing_wrapper() {
    let remote = remote_app(Signup::Open, 10_000);
    let app = &remote.app;
    let connection = bunker_connect(&remote).await;
    let first = nip46_sign_in(app, &connection, None).await;
    assert_eq!(first.status, StatusCode::CREATED);
    send(app, sign_out_call(&who_of(&first))).await;
    let path = vault_path(app);
    let bytes = std::fs::read(&path).unwrap();
    remote.signer.set_behavior(Behavior::WrongDecrypt);
    let connection = bunker_connect(&remote).await;
    let failed = nip46_sign_in(app, &connection, None).await;
    assert_eq!(failed.code(), "sign_in_vault_failed");
    no_session(&failed);
    assert_eq!(session_count(app), 0);
    let unchanged = std::fs::read(&path).unwrap() == bytes;
    assert!(unchanged);
}

#[tokio::test]
async fn nip07_refuses_a_wrong_key_for_an_existing_wrapper() {
    let app = app(Signup::Open);
    let keys = new_keys();
    incomplete(&app, &keys).await;
    let first = nostr_sign_in(&app, &keys).await;
    let signed_in = finish_nostr(&app, &keys, &first).await;
    send(&app, sign_out_call(&who_of(&signed_in))).await;
    let bytes = std::fs::read(vault_path(&app)).unwrap();
    let first = nostr_sign_in(&app, &keys).await;
    no_session(&first);
    let failed = send(
        &app,
        call(
            "POST",
            "/auth/v1/nostr/open",
            Some(json!({
                "sign_in_token": first.json["sign_in_token"], "key": "wrong",
            })),
        ),
    )
    .await;
    assert_eq!(failed.code(), "sign_in_vault_failed");
    no_session(&failed);
    assert_eq!(session_count(&app), 0);
    let unchanged = std::fs::read(vault_path(&app)).unwrap() == bytes;
    assert!(unchanged);
    let replay = finish_nostr(&app, &keys, &first).await;
    assert_eq!(replay.code(), "challenge_invalid");
}

#[tokio::test]
async fn a_pending_token_cannot_follow_a_reused_account_id_or_a_different_folder() {
    for same_identity in [false, true] {
        let app = app(Signup::Open);
        let keys = new_keys();
        incomplete(&app, &keys).await;
        let first = nostr_sign_in(&app, &keys).await;
        let (id, folder) = app.state.accounts.folders().unwrap().remove(0);
        let path = vault_path(&app);
        let bytes = std::fs::read(&path).unwrap();
        // The token can be in use when deletion clears pending tokens.
        app.state.accounts.delete_account(id).unwrap();
        app.state.users.forget(id).await;
        let new_folder = crate::accounts::random_hex(16).unwrap();
        assert_ne!(folder, new_folder);
        let new_id = if same_identity {
            app.state
                .accounts
                .sign_up_nostr(None, &keys.public_key().to_hex(), &new_folder)
                .unwrap()
        } else {
            app.state
                .accounts
                .sign_up(None, "other@example.org", &new_folder)
                .unwrap()
        };
        assert_eq!(id, new_id);
        let refused = finish_nostr(&app, &keys, &first).await;
        assert_eq!(refused.code(), "challenge_invalid");
        no_session(&refused);
        assert_eq!(session_count(&app), 0);
        let unchanged = std::fs::read(path).unwrap() == bytes;
        assert!(unchanged);
    }
}

#[tokio::test]
async fn account_deletion_removes_each_pending_nip07_token() {
    use nostr::prelude::ToBech32 as _;

    let app = app(Signup::Open);
    let keys = new_keys();
    incomplete(&app, &keys).await;
    let first = nostr_sign_in(&app, &keys).await;
    let signed_in = finish_nostr(&app, &keys, &first).await;
    let one = nostr_sign_in(&app, &keys).await;
    let two = nostr_sign_in(&app, &keys).await;
    let deleted = api(
        &app,
        &who_of(&signed_in),
        "POST",
        "/auth/v1/account/delete",
        Some(json!({ "confirm": keys.public_key().to_bech32().unwrap() })),
    )
    .await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
    for pending in [&one, &two] {
        assert!(
            app.state
                .nostr_signins
                .take(pending.json["sign_in_token"].as_str().unwrap())
                .is_none()
        );
        let refused = finish_nostr(&app, &keys, pending).await;
        assert_eq!(refused.code(), "challenge_invalid");
        no_session(&refused);
    }
    assert_eq!(session_count(&app), 0);
}

async fn sweep_during_sign_in(
    app: &App,
    id: i64,
    attempt: impl std::future::Future<Output = Reply>,
) -> Reply {
    let pause = std::sync::Arc::new(tokio::sync::Barrier::new(2));
    *app.state.users.sign_in_pause.lock().unwrap() = Some(std::sync::Arc::clone(&pause));
    let inspect = async {
        pause.wait().await;
        assert!(app.state.users.try_idle(id).await.is_none());
        let user = app.state.users.peek(id).await.unwrap();
        let before = user.handle.vault_state().await.unwrap();
        crate::idle::sweep(&app.state).await;
        assert!(app.state.users.peek(id).await.is_some());
        assert_eq!(user.handle.vault_state().await.unwrap(), before);
        crate::session::lock_if_no_session(&app.state, id).await;
        assert_eq!(user.handle.vault_state().await.unwrap(), before);
        pause.wait().await;
    };
    let (reply, ()) = tokio::time::timeout(std::time::Duration::from_secs(20), async {
        tokio::join!(attempt, inspect)
    })
    .await
    .expect("the sign-in did not reach the workspace");
    *app.state.users.sign_in_pause.lock().unwrap() = None;
    assert!(app.state.users.try_idle(id).await.is_some());
    reply
}

fn end_sessions(app: &App, id: i64) {
    app.state.accounts.delete_other_sessions(id, "").unwrap();
    assert_eq!(session_count(app), 0);
}

#[tokio::test]
async fn the_sweep_keeps_email_recovery_and_passkey_sign_ins_until_the_session_exists() {
    let app = app(Signup::Open);
    let recovery = user_with_recovery(&app, "a@example.org", PASS_ONE).await;
    let id = app.state.accounts.folders().unwrap()[0].0;
    let who = who_of(&send(&app, sign_in_call("a@example.org", PASS_ONE)).await);
    let device = Device::new(41);
    assert_eq!(
        add_passkey(&app, &who, &device, "Phone").await.status,
        StatusCode::CREATED
    );
    for method in ["email", "recovery", "passkey"] {
        end_sessions(&app, id);
        let attempt = async {
            match method {
                "email" => send(&app, sign_in_call("a@example.org", PASS_ONE)).await,
                "recovery" => send(&app, recovery_call("a@example.org", &recovery)).await,
                _ => passkey_sign_in(&app, &device, 0).await,
            }
        };
        let reply = sweep_during_sign_in(&app, id, attempt).await;
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(session_json(&app, &who_of(&reply)).await["vault"], "open");
    }
    end_sessions(&app, id);
    app.state
        .users
        .peek(id)
        .await
        .unwrap()
        .handle
        .lock()
        .await
        .unwrap();
    let failed =
        sweep_during_sign_in(&app, id, send(&app, sign_in_call("a@example.org", "wrong"))).await;
    assert_eq!(failed.code(), "sign_in_failed");
    no_session(&failed);
    crate::idle::sweep(&app.state).await;
    assert!(app.state.users.peek(id).await.is_none());
}

#[tokio::test]
async fn the_sweep_keeps_nip07_sign_in_until_the_session_exists() {
    let app = app(Signup::Open);
    let keys = new_keys();
    incomplete(&app, &keys).await;
    let id = app.state.accounts.folders().unwrap()[0].0;
    let first = sweep_during_sign_in(&app, id, nostr_sign_in(&app, &keys)).await;
    no_session(&first);
    let reply = sweep_during_sign_in(&app, id, finish_nostr(&app, &keys, &first)).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(session_json(&app, &who_of(&reply)).await["vault"], "open");
    end_sessions(&app, id);
    let first = nostr_sign_in(&app, &keys).await;
    let reply = sweep_during_sign_in(&app, id, finish_nostr(&app, &keys, &first)).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(session_json(&app, &who_of(&reply)).await["vault"], "open");
}

#[tokio::test]
async fn the_sweep_keeps_nip46_sign_in_until_the_session_exists() {
    let remote = remote_app(Signup::Open, 10_000);
    let app = &remote.app;
    let connection = bunker_connect(&remote).await;
    let reply = nip46_sign_in(app, &connection, None).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    let id = app.state.accounts.folders().unwrap()[0].0;
    end_sessions(app, id);
    let connection = bunker_connect(&remote).await;
    let reply = sweep_during_sign_in(app, id, nip46_sign_in(app, &connection, None)).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(session_json(app, &who_of(&reply)).await["vault"], "open");
    send(app, sign_out_call(&who_of(&reply))).await;
    remote.signer.set_behavior(Behavior::WrongDecrypt);
    let connection = bunker_connect(&remote).await;
    let reply = sweep_during_sign_in(app, id, nip46_sign_in(app, &connection, None)).await;
    assert_eq!(reply.code(), "sign_in_vault_failed");
    no_session(&reply);
    assert_eq!(session_count(app), 0);
}

#[tokio::test]
async fn a_checked_passkey_with_a_wrong_prf_gives_the_recovery_identity() {
    use nostr::prelude::ToBech32 as _;

    for nostr_account in [false, true] {
        let app = app(Signup::Open);
        let (who, account) = if nostr_account {
            let keys = new_keys();
            let up = nostr_sign_in(&app, &keys).await;
            (who_of(&up), keys.public_key().to_bech32().unwrap())
        } else {
            (
                new_user(&app, "a@example.org", PASS_ONE).await,
                "a@example.org".to_owned(),
            )
        };
        let device = Device::new(42);
        assert_eq!(
            add_passkey(&app, &who, &device, "Phone").await.status,
            StatusCode::CREATED
        );
        send(&app, sign_out_call(&who)).await;
        let options = passkey_options(&app, None).await;
        let reply = send(
            &app,
            call(
                "POST",
                "/auth/v1/passkey",
                Some(json!({
                    "assertion": device.assertion(options.json["challenge"].as_str().unwrap(), 0),
                    "prf_output": B64.encode([0_u8; 32]),
                })),
            ),
        )
        .await;
        assert_eq!(reply.code(), "sign_in_vault_failed");
        let correct_identity = reply.json["error"]["details"]["account"].as_str() == Some(&account);
        assert!(correct_identity);
        no_session(&reply);
        assert_eq!(session_count(&app), 0);
        let user = app
            .state
            .users
            .peek(app.state.accounts.folders().unwrap()[0].0)
            .await
            .unwrap();
        assert_eq!(
            user.handle.vault_state().await.unwrap(),
            studio_api::VaultState::Locked
        );
    }
}

#[tokio::test]
async fn an_unknown_credential_or_wrong_signature_keeps_the_general_passkey_error() {
    let app = app(Signup::Open);
    let who = new_user(&app, "a@example.org", PASS_ONE).await;
    let device = Device::new(43);
    assert_eq!(
        add_passkey(&app, &who, &device, "Phone").await.status,
        StatusCode::CREATED
    );
    send(&app, sign_out_call(&who)).await;
    let mut wrong_signature = Device::new(44);
    wrong_signature.id = device.id.clone();
    for wrong in [Device::new(45), wrong_signature] {
        let reply = passkey_sign_in(&app, &wrong, 0).await;
        assert_eq!(reply.code(), "passkey_invalid");
        assert!(reply.json["error"]["details"].is_null());
        no_session(&reply);
    }
    assert_eq!(session_count(&app), 0);
}

#[tokio::test]
async fn sign_in_guards_cover_concurrent_attempts_and_leave_other_accounts_idle() {
    let app = app(Signup::Open);
    new_user(&app, "a@example.org", PASS_ONE).await;
    new_user(&app, "b@example.org", PASS_ONE).await;
    let ids = app.state.accounts.folders().unwrap();
    for (id, _) in &ids {
        app.state.accounts.delete_other_sessions(*id, "").unwrap();
    }
    assert_eq!(session_count(&app), 0);
    let id = ids[0].0;
    let one = app.state.users.begin_sign_in(id).await;
    let two = app.state.users.begin_sign_in(id).await;
    crate::idle::sweep(&app.state).await;
    assert!(app.state.users.peek(id).await.is_some());
    assert!(app.state.users.peek(ids[1].0).await.is_none());
    drop(one);
    assert!(app.state.users.try_idle(id).await.is_none());
    drop(two);
    crate::idle::sweep(&app.state).await;
    assert!(app.state.users.peek(id).await.is_none());
}

#[tokio::test]
async fn a_workspace_error_or_cancelled_sign_in_releases_its_guard() {
    let app = app(Signup::Open);
    std::fs::create_dir_all(app.data.path().join("users")).unwrap();
    std::fs::write(app.state.users.folder_path("blocked"), []).unwrap();
    assert!(
        app.state
            .users
            .get_for_sign_in(99, "blocked", || Ok(true))
            .await
            .is_err()
    );
    assert!(app.state.users.try_idle(99).await.is_some());

    let who = new_user(&app, "a@example.org", PASS_ONE).await;
    send(&app, sign_out_call(&who)).await;
    let (id, folder) = app.state.accounts.folders().unwrap().remove(0);
    let pause = std::sync::Arc::new(tokio::sync::Barrier::new(2));
    *app.state.users.sign_in_pause.lock().unwrap() = Some(std::sync::Arc::clone(&pause));
    let mut attempt = Box::pin(app.state.users.get_for_sign_in(id, &folder, || Ok(true)));
    tokio::select! {
        _ = pause.wait() => {}
        _ = &mut attempt => panic!("the sign-in did not stop at the workspace"),
    }
    assert!(app.state.users.try_idle(id).await.is_none());
    drop(attempt);
    *app.state.users.sign_in_pause.lock().unwrap() = None;
    assert!(app.state.users.try_idle(id).await.is_some());
    crate::idle::sweep(&app.state).await;
    assert!(app.state.users.peek(id).await.is_none());
}

#[tokio::test]
async fn finding_230_a_waiting_sign_in_does_not_open_a_new_account_with_the_same_id() {
    let app = app(Signup::Open);
    let who = new_user(&app, "a@example.org", PASS_ONE).await;
    send(&app, sign_out_call(&who)).await;
    crate::idle::sweep(&app.state).await;
    let (id, _) = app.state.accounts.folders().unwrap().remove(0);
    let permits = app.state.argon2.available_permits();
    let held = std::sync::Arc::clone(&app.state.argon2)
        .acquire_many_owned(u32::try_from(permits).unwrap())
        .await
        .unwrap();
    let change = async {
        for _ in 0..50 {
            tokio::task::yield_now().await;
        }
        // The new account has the ID of the deleted account and its own folder.
        let db = rusqlite::Connection::open(app.data.path().join("server.sqlite")).unwrap();
        let changed = db
            .execute("UPDATE accounts SET folder = 'reused' WHERE id = ?1", [id])
            .unwrap();
        assert_eq!(changed, 1);
        drop(held);
    };
    let (reply, ()) = tokio::join!(send(&app, sign_in_call("a@example.org", PASS_ONE)), change);
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{:?}", reply.json);
    assert_eq!(reply.code(), "sign_in_failed");
    no_session(&reply);
    assert!(app.state.users.peek(id).await.is_none());
    assert!(!app.state.users.folder_path("reused").exists());
}

#[tokio::test]
async fn finding_230_a_sign_in_that_waits_examines_the_limit_again() {
    let app = app(Signup::Open);
    let who = new_user(&app, "a@example.org", PASS_ONE).await;
    send(&app, sign_out_call(&who)).await;
    let folder = app.state.accounts.folders().unwrap().remove(0).1;
    let permits = app.state.argon2.available_permits();
    let held = std::sync::Arc::clone(&app.state.argon2)
        .acquire_many_owned(u32::try_from(permits).unwrap())
        .await
        .unwrap();
    let reach_limit = async {
        for _ in 0..50 {
            tokio::task::yield_now().await;
        }
        for i in 0..crate::limits::ACCOUNT_LIMIT {
            app.state
                .attempts
                .record_failure(&format!("folder:{folder}"), &format!("192.0.2.{i}"));
        }
        drop(held);
    };
    let (reply, ()) = tokio::join!(
        send(&app, sign_in_call("a@example.org", PASS_ONE)),
        reach_limit
    );
    assert_eq!(reply.code(), "too_many_attempts");
}

#[tokio::test]
async fn finding_230_an_unproved_failure_counts_for_the_address_only() {
    let app = app(Signup::Open);
    let who = new_user(&app, "a@example.org", PASS_ONE).await;
    let device = Device::new(1);
    add_passkey(&app, &who, &device, "Phone").await;
    let keys = new_keys();
    let first = nostr_sign_in(&app, &keys).await;
    assert_eq!(first.status, StatusCode::CREATED, "{:?}", first.json);
    let wrong_address = signed_event(
        &keys,
        &[
            ["u", "https://example.org/other"],
            ["method", "POST"],
            ["challenge", "00"],
        ],
        now_secs(),
    );
    // Each part is below the limit of 30 for the address, and the first one
    // is above the limit of 10 for one account.
    for _ in 0..12 {
        let reply = nostr_call(&app, wrong_address.clone(), None).await;
        assert_eq!(reply.code(), "event_invalid", "{:?}", reply.json);
    }
    let forger = Device::new(4);
    for _ in 0..12 {
        assert_eq!(
            passkey_sign_in(&app, &forger, 0).await.code(),
            "passkey_invalid"
        );
    }
    let again = nostr_sign_in(&app, &keys).await;
    assert_eq!(again.status, StatusCode::OK, "{:?}", again.json);
    let passkey = passkey_sign_in(&app, &device, 5).await;
    assert_eq!(passkey.status, StatusCode::OK, "{:?}", passkey.json);
}

#[tokio::test]
async fn finding_230_a_text_that_is_no_email_address_blocks_no_other_text() {
    let app = app(Signup::Open);
    let common = "x".repeat(300);
    for i in 0..12 {
        let reply = send(&app, sign_in_call(&format!("{common}{i}"), PASS_ONE)).await;
        assert_eq!(reply.code(), "sign_in_failed");
    }
    let reply = send(&app, sign_in_call(&format!("{common}-other"), PASS_ONE)).await;
    assert_eq!(reply.code(), "sign_in_failed");
    let reply = send(&app, recovery_call(&common, "not a key")).await;
    assert_eq!(reply.code(), "sign_in_failed");
}

#[tokio::test]
async fn finding_230_a_disconnected_sign_in_keeps_its_count() {
    let app = app(Signup::Open);
    let who = new_user(&app, "a@example.org", PASS_ONE).await;
    send(&app, sign_out_call(&who)).await;
    let folder = app.state.accounts.folders().unwrap().remove(0).1;
    let account = format!("folder:{folder}");
    let call = sign_in_call("a@example.org", PASS_TWO);
    let address = call.addr.split(':').next().unwrap().to_owned();
    for _ in 1..crate::limits::PAIR_LIMIT {
        app.state.attempts.record_failure(&account, &address);
    }
    assert!(!app.state.attempts.blocked(&account, &address));
    let permits = app.state.argon2.available_permits();
    let held = std::sync::Arc::clone(&app.state.argon2)
        .acquire_many_owned(u32::try_from(permits).unwrap())
        .await
        .unwrap();
    let disconnect = async {
        for _ in 0..50 {
            tokio::task::yield_now().await;
        }
    };
    tokio::select! {
        biased;
        _ = send(&app, call) => panic!("the sign-in did not wait for a permit"),
        () = disconnect => {}
    }
    drop(held);
    for _ in 0..200 {
        if app.state.attempts.blocked(&account, &address) {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("ADR 0363 items 56 and 57: a disconnect must not stop the sign-in or its count");
}

#[tokio::test]
async fn sign_in_waits_for_deletion_and_cannot_start_a_session_for_the_deleted_account() {
    let app = app(Signup::Open);
    let email = "a@example.org";
    let who = new_user(&app, email, PASS_ONE).await;
    let (id, folder) = app.state.accounts.folders().unwrap().remove(0);
    let pause = std::sync::Arc::new(tokio::sync::Barrier::new(2));
    let arrival = std::sync::Arc::new(tokio::sync::Notify::new());
    *app.state.users.removal_pause.lock().unwrap() = Some(pause.clone());
    *app.state.users.sign_in_arrival.lock().unwrap() = Some(arrival.clone());
    let mut delete = call(
        "POST",
        "/auth/v1/account/delete",
        Some(json!({"confirm": email})),
    );
    delete.token = Some(&who.0);
    delete.csrf = Some(&who.1);
    let race = async {
        let sign_in = async {
            pause.wait().await;
            let mut waiting = std::pin::pin!(send(&app, sign_in_call(email, PASS_ONE)));
            tokio::select! {
                _ = &mut waiting => panic!("the sign-in must wait for the removal"),
                () = arrival.notified() => {}
            }
            let moment = std::time::Duration::from_millis(200);
            assert!(tokio::time::timeout(moment, &mut waiting).await.is_err());
            assert!(app.state.users.try_idle(id).await.is_none());
            assert_eq!(session_count(&app), 1);
            pause.wait().await;
            waiting.await
        };
        tokio::join!(send(&app, delete), sign_in)
    };
    let (deleted, refused) = tokio::time::timeout(std::time::Duration::from_secs(20), race)
        .await
        .unwrap();
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
    assert_eq!(refused.status, StatusCode::UNAUTHORIZED);
    assert_eq!(refused.code(), "sign_in_failed");
    no_session(&refused);
    assert_eq!(session_count(&app), 0);
    assert!(app.state.users.peek(id).await.is_none());
    assert!(!app.state.users.folder_path(&folder).exists());
}
