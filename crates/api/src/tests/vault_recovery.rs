use super::*;
use studio_core::vault::{OpenVault, VaultFile, VaultMethod};

#[tokio::test]
async fn recovery_unlock_is_recent_and_a_wrong_key_is_unauthorized() {
    let app = app();
    let (_, made) = call(
        &app,
        "POST",
        "/api/v1/vault",
        Some(json!({
            "passphrase": PASSPHRASE, "recovery_key": true,
        })),
    )
    .await;
    let key = made["recovery_key"].as_str().unwrap();
    call(&app, "POST", "/api/v1/vault/lock", None).await;
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/vault/unlock-recovery",
        Some(json!({"recovery_key": "wrong"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "wrong_key");
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/vault/unlock-recovery",
        Some(json!({"recovery_key": key.to_uppercase().replace('-', " ")})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["vault"], "open");
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/vault/passphrase",
        Some(json!({"passphrase": "staple orange umbrella river"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let file = VaultFile::load(&app.data.path().join("vault.json")).unwrap();
    assert!(file.clone().open_with_recovery_key(key).is_ok());
    assert!(
        file.open_with_passphrase("staple orange umbrella river")
            .is_ok()
    );
}

#[tokio::test]
async fn replacement_keeps_files_connectors_and_feeds_and_is_desktop_only() {
    let app = app();
    set_up(&app).await;
    let vault_path = app.data.path().join("vault.json");
    let old = std::fs::read(&vault_path).unwrap();
    let (_, before) = call(&app, "GET", "/api/v1/feeds", None).await;
    let (_, hosts) = call(&app, "GET", "/api/v1/connectors", None).await;
    let library_path = app.data.path().join("library/album/album.xml");
    let library = std::fs::read(&library_path).unwrap();
    let grants = app.data.path().join("grants");
    std::fs::create_dir_all(&grants).unwrap();
    std::fs::write(grants.join("sentinel"), b"grant").unwrap();
    call(&app, "POST", "/api/v1/vault/lock", None).await;
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/vault/replace",
        Some(json!({"passphrase": "short"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(std::fs::read(&vault_path).unwrap(), old);
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/vault/replace",
        Some(json!({"passphrase": "staple orange umbrella river", "recovery_key": true})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let backups: Vec<_> = std::fs::read_dir(app.data.path())
        .unwrap()
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("vault-lost-")
        })
        .collect();
    assert_eq!(backups.len(), 1);
    let name = backups[0].file_name().to_string_lossy().into_owned();
    assert_eq!(name.len(), "vault-lost-20261215T120000Z.json".len());
    assert!(name.ends_with("Z.json"));
    assert_eq!(std::fs::read(backups[0].path()).unwrap(), old);
    let file = VaultFile::load(&vault_path).unwrap();
    assert!(file.clone().open_with_passphrase(PASSPHRASE).is_err());
    assert!(
        file.open_with_passphrase("staple orange umbrella river")
            .is_ok()
    );
    let (_, after) = call(&app, "GET", "/api/v1/feeds", None).await;
    assert_eq!(after, before);
    let (_, after) = call(&app, "GET", "/api/v1/connectors", None).await;
    assert_eq!(after, hosts);
    assert_eq!(std::fs::read(library_path).unwrap(), library);
    assert_eq!(std::fs::read(grants.join("sentinel")).unwrap(), b"grant");
    let server = app_with_rules(0);
    let (status, _) = call(
        &server,
        "POST",
        "/api/v1/vault/replace",
        Some(json!({"passphrase": PASSPHRASE})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(!server.data.path().join("vault.json").exists());
}

#[tokio::test]
async fn missing_vault_gives_required_for_unlock_and_host_secrets() {
    let app = app();
    set_up(&app).await;
    call(&app, "POST", "/api/v1/vault/lock", None).await;
    std::fs::remove_file(app.data.path().join("vault.json")).unwrap();
    let db = rusqlite::Connection::open(app.data.path().join("collection.sqlite")).unwrap();
    db.execute("UPDATE connectors SET secret_ref = 'lost-key'", [])
        .unwrap();
    let id: i64 = db
        .query_row("SELECT id FROM connectors LIMIT 1", [], |row| row.get(0))
        .unwrap();
    for (method, path, body) in [
        ("GET", format!("/api/v1/connectors/{id}/feeds"), None),
        ("DELETE", format!("/api/v1/connectors/{id}"), None),
        (
            "POST",
            "/api/v1/vault/unlock".to_owned(),
            Some(json!({"passphrase": PASSPHRASE})),
        ),
    ] {
        let (status, body) = call(&app, method, &path, body).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
        assert_eq!(body["error"]["code"], "vault_required");
    }
}

#[tokio::test]
async fn recovery_only_import_requires_and_adds_a_passphrase() {
    let source = app();
    set_up(&source).await;
    let mut vault = OpenVault::create_with_no_wrapper().unwrap();
    let recovery = vault.add_recovery_key().unwrap();
    vault
        .file()
        .save(&source.data.path().join("vault.json"))
        .unwrap();
    let (_, _, _, bytes) = export_archive(&source, json!({})).await;
    let target = app();
    let (upload, status, facts) = import_check(&target, &bytes).await;
    assert_eq!(status, StatusCode::OK, "{facts}");
    assert_eq!(facts["methods"], json!(["recovery"]));
    let path = format!("/api/v1/import/{upload}/open");
    let (status, body) = call(
        &target,
        "POST",
        &path,
        Some(json!({"recovery_key": recovery.as_str()})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "passphrase_required");
    assert!(!target.data.path().join("vault.json").exists());
    let (status, body) = call(
        &target,
        "POST",
        &path,
        Some(json!({"recovery_key": recovery.as_str(), "new_passphrase": PASSPHRASE})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let file = VaultFile::load(&target.data.path().join("vault.json")).unwrap();
    assert!(file.methods().contains(&VaultMethod::Passphrase));
    assert!(
        file.clone()
            .open_with_recovery_key(recovery.as_str())
            .is_ok()
    );
    assert!(file.open_with_passphrase(PASSPHRASE).is_ok());
}

#[tokio::test]
async fn lock_facts_follow_the_recovery_wrapper_in_both_shells() {
    for app in [app(), app_with_rules(0)] {
        let (status, facts) = call(&app, "GET", "/api/v1/settings/lock", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(facts["has_recovery_key"], false);
        let (status, _) = call(
            &app,
            "POST",
            "/api/v1/vault",
            Some(json!({"passphrase": PASSPHRASE, "recovery_key": false})),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let (_, facts) = call(&app, "GET", "/api/v1/settings/lock", None).await;
        assert_eq!(facts["has_recovery_key"], false);
        let (status, made) = call(&app, "POST", "/api/v1/vault/recovery-key", None).await;
        assert_eq!(status, StatusCode::OK, "{made}");
        assert!(made["recovery_key"].is_string());
        for locked in [false, true] {
            if locked {
                call(&app, "POST", "/api/v1/vault/lock", None).await;
            }
            let (status, facts) = call(&app, "GET", "/api/v1/settings/lock", None).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(facts["has_recovery_key"], true);
        }
    }
}
