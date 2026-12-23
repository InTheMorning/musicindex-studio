# Task 034 Review Checklist

- Date: 2026-10-26
- Reviewed: each packet of [task 034](../tasks/studio-v1-task-034-server-core.md)
- Decisions: [ADR 0055](../archive/adr/0055-the-server-shell-user-folders-sessions-and-the-vault-window.md), [ADR 0056](../adr/0056-server-sign-in-methods-and-vault-wrappers.md), [ADR 0057](../adr/0057-the-private-network-guard-of-the-server.md), [ADR 0003](../adr/0003-user-unlocked-secret-vault.md), [ADR 0013](../adr/0013-vault-format-and-cryptography.md) and [ADR 0017](../archive/adr/0017-local-api-access.md)

The planning model uses this list after each packet, before its commit.

## Each Packet

- The diff changes only the files that the packet names.
- The four commit checks pass.
- Each new code comment and each new UI text is in Simplified Technical English and agrees with the code.
- The diff has no cleanup that the packet does not tell the coding model to do.
- The desktop API tests pass with no change of their expected results.
- For a UI change: the `drive-ui.mjs` check passes, and the planning model examines its screenshots in the dark theme and in the light theme.

## Manual Checks

- 034a: `local_router` gives the same response as before for each route. No vault logic is in two places.
- 034b: each client that connects to an address of a user uses the policy. The musicindex client and the hub client keep `Open`. With `Public`, no client uses a proxy from the environment.
- 034c: a session reaches only the folder of its user. No token, passphrase or vault key is in a log or an error message. The CSRF token is derived, not kept.
- 034d: each path that ends a session or the vault window removes the vault key from memory. The desktop has no server rule.
- 034e: the challenge is removed in the same database step that accepts it. Only `POST /api/v1/vault/signer-key` gives the vault key.
- 034f: the logic of the texts and the boot is in `account.js`. The desktop boot does not change.

## Invariants

- A session can read and write only the folder of its own user ([ADR 0055](../archive/adr/0055-the-server-shell-user-folders-sessions-and-the-vault-window.md)).
- The server keeps no vault key after a lock, a sign-out or the idle limit ([ADR 0003](../adr/0003-user-unlocked-secret-vault.md), [ADR 0055](../archive/adr/0055-the-server-shell-user-folders-sessions-and-the-vault-window.md)).
- A signed sign-in event works one time only ([ADR 0004](../archive/adr/0004-server-sign-in-with-nostr-or-email.md), [ADR 0056](../adr/0056-server-sign-in-methods-and-vault-wrappers.md)).
- With `Public`, no outbound connection goes to a private address ([ADR 0057](../adr/0057-the-private-network-guard-of-the-server.md)).
- No test sends a request to a host outside the computer ([ADR 0045](../adr/0045-phase-9-crates-test-servers-and-host-forms.md)).

## Results

| Work | Result | Required corrections |
| --- | --- | --- |
| [034a](../tasks/studio-v1-task-034a-workspace-router.md) | Pass | The coding model added `ApiError::status` as a public function for a test. The planning model made it a crate function in test builds only. `set_library_root` only writes the setting, with no move of files, because a new account has no feeds. `core/src/vault.rs` also changed, for `OpenVault::create_with_no_wrapper` and `VaultFile::has_wrapper` (item 6). In the manual checks, the three vault routes and the handle call the same `Workspace` functions. `local_router` keeps the same routes and the same layer sequence. `local_router` does not keep the handle. The routes keep the workspace in their state. |
| [034b](../tasks/studio-v1-task-034b-private-network-guard.md) | Pass | No correction of the code. The `ureq` resolver can remove addresses, and a redirect goes through it, so no escalation occurred. The ranges of `is_global` agree with ADR 0057 item 2. In the manual checks, `Web`, S3 and Blossom make their agents through `net::agent`, and the relay client and SFTP connect through `net::connect`. With `Public`, no agent uses a proxy from the environment. The musicindex client, the hub client and the lookup relays of `key_lists` keep `Open`. The import routes and a download give the refusal as the error of one source or of one download, with the message of item 6. The refresh of a read-only feed gives 502 `network` with that message. The planning model accepts this, because each path refuses the connection. The site state route gives a refused relay in the state of each relay. SFTP uses one time limit for all the addresses of a host. |
| [034c](../tasks/studio-v1-task-034c-accounts-and-sessions.md) | Pass | A wildcard route gave the routes of the user a second path parameter. Thus a fallback of the router sends `/api/` to the session layer, with no change of `studio-api`. The planning model changed two `allow` attributes to `expect`, as the other crates do. In the manual checks, a session reaches only the router of its own account. The database keeps the SHA-256 of each token and of each invite. The CSRF token is derived from the session token and is not kept. No error message contains a token or a passphrase. An unknown email address does one Argon2id derivation on a vault that nobody can open. A failed sign-up removes the account and the folder, and the invite becomes unused again. Sign-out does not lock the vault yet. Packet 034d adds this lock and the idle lock. `Users` keeps one lock while it opens a workspace, so one slow open stops the open of other users for that time. |
| [034d](../tasks/studio-v1-task-034d-vault-window-and-limits.md) | Pass | No correction of the code. The size check of 10 000 files took 14 ms, so no escalation occurred. Account deletion also needs the `X-Studio-CSRF` header. The planning model accepts this addition. In the manual checks, the vault locks at the sign-out of the last session, at the end of the last session, at the idle limit, and before the sweep closes a user. The `/api/` layer puts the unlock route under the Argon2id permit. The desktop has no server rule, and no desktop test changed. A closed user stops its workers, because the workers keep only a weak reference. A sweep between an unlock and the new session row can lock the new vault. Then the user unlocks again. After account deletion, a download that runs at that time can fail on the removed folder. The client address is the last item of the header. The runbook of task 037 must state this. |
| [034e](../tasks/studio-v1-task-034e-nip07-sign-in.md) | Pass after correction | The failure counter used the public key of an event before the server verified the signature. Thus a person could block the account of a different key with ten false events. The planning model counts an event with no correct signature for the client address only, and added a test that fails without the correction. `core/src/vault/file.rs` also changed, for a read-only `first_nostr_wrapper`. The vault format did not change. In the manual checks, the server verifies the event before it removes the challenge. One `DELETE ... RETURNING` removes the challenge, and a test with two requests at the same time gets one session. Only `POST /api/v1/vault/signer-key` gives the vault key. A Nostr sign-up with a recovery key writes a vault file with only the recovery wrapper. ADR 0056 item 29 gives the sign-in with the recovery key, and [packet 035g](../tasks/studio-v1-task-035g-recovery-sign-in.md) builds it. |
| [034f](../tasks/studio-v1-task-034f-sign-in-ui.md) | Pass after correction | `ui.rs` also changed, to serve `account.js`. The server compared the deletion confirmation of a Nostr account with the hexadecimal key, but the packet gives the `npub`. The planning model made the server accept the `npub`. The visual check found two desktop functions on the server: the folder host as the first type of the host form, and the server path of the library folder. The planning model removed both in the mode `"server"`. In the manual checks, `account.js` has the logic of the texts and of the boot, and the desktop boot did not change. The `drive-ui.mjs` check passes in the dark theme, in the light theme and at 390 px with touch. It shows the sign-in page, the sign-up page with a weak passphrase and an invite field, the recovery key, the Account panel and the unlock sheet after a 423 with an incorrect passphrase. At 390 px no control is smaller than 44 px. With a locked vault, the left panel of the server shows no "Lock Studio". The operator decides about this item. |
