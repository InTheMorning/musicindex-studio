use super::*;

#[tokio::test]
async fn a_missing_host_key_is_isolated_and_a_tested_key_restores_the_host() {
    let server = studio_core::testing::fake_s3::FakeS3::start("bk");
    let app = app();
    make_vault(&app).await;
    let (status, host) = call(&app, "POST", "/api/v1/connectors", Some(s3_body(&server))).await;
    assert_eq!(status, StatusCode::CREATED, "{host}");
    let (_, local) = call(
        &app,
        "POST",
        "/api/v1/connectors",
        Some(json!({
            "kind": "local", "name": "Folder", "root": app.feeds.path(),
        })),
    )
    .await;
    let path = format!("/api/v1/connectors/{}/secret", host["id"]);
    let fields = json!({ "access_key_id": S3_KEY_ID, "secret_access_key": S3_SECRET });
    call(&app, "POST", "/api/v1/vault/lock", None).await;
    let (status, body) = call(&app, "PUT", &path, Some(fields.clone())).await;
    assert_eq!(status, StatusCode::LOCKED, "{body}");
    let (_, list) = call(&app, "GET", "/api/v1/connectors", None).await;
    assert_eq!(list[0]["key_missing"], false);
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/vault/replace",
        Some(json!({
            "passphrase": PASSPHRASE,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let (_, list) = call(&app, "GET", "/api/v1/connectors", None).await;
    let missing = list
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == host["id"])
        .unwrap();
    assert_eq!(missing["key_missing"], true);
    for action in ["files", "feeds"] {
        let (status, body) = call(
            &app,
            "GET",
            &format!("/api/v1/connectors/{}/{action}", host["id"]),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert_eq!(body["error"]["code"], "host_key_missing");
        assert!(
            body["error"]["message"]
                .as_str()
                .unwrap()
                .contains("Bucket")
        );
        let (status, body) = call(
            &app,
            "GET",
            &format!("/api/v1/connectors/{}/{action}", local["id"]),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    let vault_path = app.data.path().join("vault.json");
    let before = std::fs::read(&vault_path).unwrap();
    for code in ["host_unauthorized", "no_conditions"] {
        server.refuse_all(code == "host_unauthorized");
        server.ignore_put_conditions(code == "no_conditions");
        let (_, body) = call(&app, "PUT", &path, Some(fields.clone())).await;
        assert_eq!(body["error"]["code"], code, "{body}");
        assert_eq!(std::fs::read(&vault_path).unwrap(), before);
    }
    server.refuse_all(false);
    server.ignore_put_conditions(false);
    let (status, restored) = call(&app, "PUT", &path, Some(fields.clone())).await;
    assert_eq!(status, StatusCode::OK, "{restored}");
    assert_eq!(restored, stored_row(&host));
    let (_, list) = call(&app, "GET", "/api/v1/connectors", None).await;
    assert!(
        list.as_array()
            .unwrap()
            .iter()
            .all(|row| row["key_missing"] == false)
    );
    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/connectors/{}/files", host["id"]),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_saved_key(&app, &host, &fields);
}

#[tokio::test]
async fn a_stored_nostr_key_must_match_before_the_host_is_restored() {
    let servers = nsite_servers();
    let app = app();
    make_vault(&app).await;
    for kind in ["nsite", "blossom"] {
        let mut fields = servers.body("vault");
        fields["kind"] = json!(kind);
        let (status, host) = call(&app, "POST", "/api/v1/connectors", Some(fields)).await;
        assert_eq!(status, StatusCode::CREATED, "{host}");
        let path = format!("/api/v1/connectors/{}/secret", host["id"]);
        let before = std::fs::read(app.data.path().join("vault.json")).unwrap();
        let (status, body) = call(
            &app,
            "PUT",
            &path,
            Some(json!({
                "secret_key": "02".repeat(32),
            })),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        assert_eq!(body["error"]["code"], "key_mismatch");
        assert_eq!(
            std::fs::read(app.data.path().join("vault.json")).unwrap(),
            before
        );
        let (status, restored) = call(
            &app,
            "PUT",
            &path,
            Some(json!({
                "secret_key": NOSTR_SECRET_HEX,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{restored}");
        assert_eq!(restored, stored_row(&host));
    }
}

/// The host row as the key route gives it: with no test result and no feed count.
fn stored_row(host: &Value) -> Value {
    let mut row = host.clone();
    let fields = row.as_object_mut().unwrap();
    fields.remove("last_test");
    fields.remove("written_feed_count");
    row
}

fn assert_saved_key(app: &App, host: &Value, fields: &Value) {
    let vault_path = app.data.path().join("vault.json");
    let vault = studio_core::vault::VaultFile::load(&vault_path)
        .unwrap()
        .open_with_passphrase(PASSPHRASE)
        .unwrap();
    let secret = vault
        .get(host["secret_ref"].as_str().unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&secret).unwrap(), *fields);
    assert!(!data_files_text(app).contains(S3_SECRET));
}
