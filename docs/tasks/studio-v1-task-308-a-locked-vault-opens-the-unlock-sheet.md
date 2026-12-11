# Studio v1 Task 308: A Locked Vault Opens The Unlock Sheet

Decision: no new rule. This task corrects finding 136 of the [UI findings](../reviews/2026-11-23-ui-findings.md). [ADR 0142](../adr/0142-a-user-selects-the-time-before-the-vault-locks.md) item 6 already gives the rule: the answer 423 `vault_locked` opens the unlock sheet, and the request runs again after the unlock. Operator choice (2026-12-07): fix the defect now.

Status: done. ChatGPT (`gpt-6.1-terra -e medium`) made the change. The visual check passed on 2026-12-11 in the desktop shell ([agent checks](../reviews/2026-12-11-agent-checks-of-tasks-308-and-310.md)).

## Problem

`secret_of` in `crates/core/src/connector.rs` gives `ConnectorErrorKind::Unauthorized` when the connector row has a secret and the vault is locked. `crates/api/src/error.rs` maps `Unauthorized` to 502 `host_unauthorized`. The UI shows "The file host refused the login" and does not open the unlock sheet. The user cannot do the step that the error asks for.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Connector error kinds | extend | crates/core/src/connector.rs | Add one kind for a locked vault. |
| API error mapping | extend | crates/api/src/error.rs | Map the new kind to the existing 423 `vault_locked` answer. |
| Unlock and retry in the UI | reuse | crates/api/ui/app.js | The request function already opens the unlock sheet for 423 `vault_locked` and runs the request again. |

## Changes

1. In `crates/core/src/connector.rs`, add `ConnectorErrorKind::VaultLocked` with a doc comment: "The connector needs a secret from the vault, and the vault is locked."
2. Make `secret_of` give `VaultLocked`, not `Unauthorized`, when the vault is `None`. Keep the message "the vault is locked". Correct the doc comments of `secret_of` and `from_row` that name `Unauthorized` for this case.
3. In `crates/api/src/error.rs`, map `ConnectorErrorKind::VaultLocked` to `(StatusCode::LOCKED, "vault_locked")`.
4. Find each other `match` on `ConnectorErrorKind` in `crates/` (for example a conversion into a pipeline, inventory or retire error). Give `VaultLocked` the vault-locked kind of that error type where one exists. Otherwise keep the behavior of `Unauthorized` and report the location.
5. Update the unit test `secret_of_gives_each_result_of_the_four_cases` for the new kind.
6. Add an API test in `crates/api/src/tests.rs`: an S3 host with a secret, a locked vault, and an edit of the host (the route that the File hosts form uses for **Save**). The answer is 423 with the code `vault_locked`. Use the existing test helpers for a locked vault and an S3 host. If no helper locks the vault, use the nearest existing test of a 423 answer as the pattern.
7. Add a unit test in `crates/api/src/error.rs` that maps `VaultLocked` to 423 `vault_locked`, next to the existing `host_unauthorized` test.

Do not change `crates/api/ui/`. Do not change the mapping of `Unauthorized`.

## Constraints

- Write comments in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow `~/.agents/skills/rust-dev` (Microsoft Pragmatic Rust Guidelines).
- The agent does not commit and does not stage.

## Acceptance Criteria

Mechanical:

- `cargo test -p studio-core connector` passes.
- `cargo test -p studio-api` passes, with the new API test and the new mapping test.
- `cargo clippy --workspace --all-targets -- -D warnings` passes.
- `grep -n "VaultLocked" crates/api/src/error.rs` gives the new mapping.

Visual:

- With a locked vault, **Save** on an S3 or R2 host opens the sheet **Unlock Studio**. After the unlock, the save completes.

## Report

Give each changed file, each `match` on `ConnectorErrorKind` that step 4 found and what it does with `VaultLocked`, the test output lines, and `git status --short`.
