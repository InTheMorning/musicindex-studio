# Studio v1 Task 334: A File Host With A Missing Key Asks For The Key

Findings: [UI finding 195](../reviews/2026-11-23-ui-findings.md).

Decision: [ADR 0340](../adr/0340-the-desktop-keyring-is-enough-and-a-lost-passphrase-has-a-way-forward.md) items 17 to 21.

Priority: second. After a new vault (task 333), each file host with a stored secret needs this task.

Status: complete. The mechanical checks and the visual checks passed on 2026-12-15.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Secret lookup | extend | crates/core/src/connector.rs | `secret_of` near line 684 gives `InvalidConfig` near line 697 for a missing secret. Give a kind of its own. |
| Host map | extend | crates/api/src/workspace.rs | `hosts_for` near line 1888 stops at the first error. |
| Host list | extend | crates/api/src/routes.rs | `list_connectors` near line 354 gives `key_missing`. |
| Host add | reuse | crates/api/src/routes.rs | `add_s3_connector` near line 722, `add_sftp_connector`, `add_blossom_connector` and `add_nsite_connector` give the provider test and the secret fields. |
| Host change | reuse | crates/api/src/routes.rs | `update_connector` near line 1678 stays as it is. The new route is separate. |
| Error step | reuse | crates/api/ui/errors.js | The step of an error code, near line 49 (ADR 0222). |
| Host row | extend | crates/api/ui/hostcard.js | The row of a host on the File hosts page. |
| Host forms | reuse | crates/api/ui/app.js | The fields of a new host of each kind. Show only the secret fields. Do not copy the form. |

## Rules

1. Read `AGENTS.md`, ADR 0340 and finding 195.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. Do not make an architecture decision. Stop and report when the ADR does not give an answer.
4. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

1. A host whose secret reference is not in the open vault gives 409 `host_key_missing`, with the name of the host in the message.
2. `hosts_for` builds each host alone. A host with a missing secret is not in the map. The other hosts work.
3. `GET /api/v1/connectors` gives `key_missing: true` for each host of change 1, when the vault is open.
4. `PUT /api/v1/connectors/{id}/secret` takes the secret fields of the kind of the host. It runs the provider test of the add route with the stored config and the new secret. A pass writes the secret into the vault under the reference of the host, or under a new reference that the row then names. A failure gives the error of the provider test, and the vault does not change. It needs an open vault.
5. The host row shows "Studio does not have the key of this host." and the button **Enter the Key** when `key_missing` is true.
6. **Enter the Key** opens a sheet with the secret fields of that kind only, and **Cancel** and **Test and Save**.
7. The error step of `host_key_missing` is **Enter the Key**.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test -p studio-core -p studio-api` and `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical, in `crates/api` tests with the fake S3 of `studio_core::testing::fake_s3`:

- After a new vault, the host list gives `key_missing` for the S3 host, and a file action on it gives `host_key_missing`.
- A file action on a second host with no secret passes while the first host has a missing key.
- `PUT /connectors/{id}/secret` with the correct key fixes the host, and `key_missing` is false after it.
- A failed provider test leaves the vault file unchanged.

Mechanical, in a Node test: a host row with `key_missing` gives the warning and **Enter the Key**. The error step of `host_key_missing` is **Enter the Key**.

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs`. Use both themes, at 1280 px and 390 px. Examine the File hosts page with one host that has a missing key, and the sheet.

## Review

- The main session changed the error step of `host_key_missing` to a full sentence.
- The main session added the **Enter the Key** step to `docs/user-guide/vault.md`.
- The headless walk with a fake S3 passed in the dark theme at 1280 px and in the light theme at 390 px.
  The fake S3 does not check the key, so the API test covers a failed provider test.
