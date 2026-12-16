# Studio v1 Task 343: Each Sign-In Opens The Vault, And A Failed Sign-In Names The Other Methods

Source: findings 174, 177 and 195 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

Decisions: [ADR 0347](../adr/0347-each-sign-in-opens-the-vault-and-a-failed-sign-in-names-the-other-methods.md) items 1 to 12.

Priority: after task 342. Do part a first, then part b. The main session reviews and commits each part before the next part starts. Part b changes the sign-in of the server, so an independent review (`gpt-6-astra -e high`) examines its diff before the commit.

Status: part a is built. Part b is not started.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Sign in and sign-up screens | extend | crates/api/ui/app.js | `SignInPage` near line 5937 and `SignUpPage` near line 6094. |
| Sign-in texts and methods | extend | crates/api/ui/account.js | The failure texts near line 59 and `unlockMethods` near line 148. |
| Signer sign-in | extend | crates/api/ui/app.js | `signerAuth` near line 5728 sends the Nostr wrapper in a second request after the sign-up. |
| Unlock sheet | extend | crates/api/ui/app.js | `UnlockSheet` near line 6177. |
| Change the passphrase | reuse | crates/api/ui/app.js | `ChangePassphraseSheet` near line 2396. The route `set_passphrase` in `crates/api/src/lib.rs` near line 346 is `POST /api/v1/vault/passphrase`. |
| Account panel | extend | crates/api/ui/app.js | `AccountPanel` near line 6320. |
| Recent unlock | reuse | crates/api/src/workspace.rs | `require_recent_unlock` near line 1389. |
| Server sign-in | extend | crates/server/src/auth.rs | `sign_in` near line 415. `complete_nostr`, `nostr_known` and `nostr_new` near lines 706, 758 and 814. `nip46_sign_in` near line 1141, `recovery_sign_in` near line 1448 and `passkey_sign_in` near line 2128. `start_session_full` near line 174, and the routes near line 37. |
| Vault wrappers | reuse | crates/api/src/workspace.rs | The wrapper open of a passkey near line 182. Use the same vault API for the Nostr wrapper. |

## Rules

1. Read `AGENTS.md` and ADR 0347. Read ADR 0056 items 8, 9 and 29, ADR 0106 item 2 and ADR 0340.
2. Use each base component of the table. Do not make a changed copy of a component.
3. The answer to the browser stays the same for an unknown email address, an unknown key and a wrong passphrase (ADR 0056 item 8).
4. Do not change an ADR. Do not make an architecture decision. Stop and report when the ADR does not give an answer.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Part a: The Screens (Items 1, 10, 11 And 12)

1. Add a model function in `account.js`. It gives the other sign-in methods from the methods that the server gives. It leaves out the method of the attempt.
2. After a failed sign-in, `SignInPage` shows the failure, then the line "Did you make your account in a different way?", then one button for each other method. The text is the same for each failure.
3. `SignUpPage` shows the same line and buttons above its first field.
4. The desktop `UnlockSheet` has the link **Open a Different Collection** below its methods. It opens Collections.
5. The server `AccountPanel` has **Change the Passphrase** in the row of the passphrase. Show it only when the vault has a passphrase wrapper. It opens `ChangePassphraseSheet`. A refusal for an old unlock opens the unlock sheet, as for each other request that needs a recent unlock.

## Part b: The Server Sign-In (Items 2 To 9)

1. Each sign-in route gives a session only after the vault opens with the method of the sign-in. `sign_in` and `passkey_sign_in` do this now. Examine each other route.
2. NIP-07. The first request proves the key. It gives the Nostr wrapper of the vault and a short sign-in token, and no session. The browser decrypts the wrapper with `nip44.decrypt` and sends the vault key with the token. The server opens the vault and then gives the session.

    The token is valid for one use and for a short time. Use the time of the existing proof challenge.
3. NIP-46. The server asks the remote signer for the decryption, as the sign-up does now, and opens the vault before the session.
4. When the vault does not open, give no session. Give an error code that the UI shows with **Use the Recovery Key**. That button opens the recovery sign-in with the `npub` or the email address of the attempt.
5. A sign-up is complete when the vault has the wrapper of the sign-up method. A recovery wrapper does not count. Read this from the wrappers of the vault. Add no field and no migration.
6. A sign-in with the key of an account whose sign-up is not complete does the sign-up step again. This applies only when the vault has no secret record. Read the record IDs of the vault file without the key. Make a new vault with the wrapper of the signer and a new recovery key. Replace the vault file and its recovery wrapper in one step. Give the new recovery key to the UI one time.
7. The UI shows the new recovery key with the sheet of the sign-up, and the line "Your first recovery key does not open this vault."
8. When the vault has a secret record, keep the vault, and step 4 applies.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow the Rust skill: `/home/citizen/.agents/skills/rust-dev/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test -p studio-server`, `cargo test -p studio-api` and `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Write no secret, key or token into a log line or a test snapshot.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- Part a. A Node test: the Sign in model after a failure gives the line and the buttons of the other methods. The text is the same for an unknown email address and for a wrong passphrase.
- Part a. A Node test: the desktop unlock model gives **Open a Different Collection**.
- Part a. A Node test: the server Account panel model gives **Change the Passphrase** only with a passphrase wrapper.
- Part b. A server test: a NIP-07 sign-in with a correct wrapper gives a session and an open vault. With no wrapper of the signer, it gives no session and the error of step 4.
- Part b. A server test: a sign-in token works one time only.
- Part b. A server test: a sign-up stops after the first request. Then a sign-in with the same key gives a new vault with the wrapper of the signer and a new recovery key.
- Part b. A server test: the same case with a secret record in the vault keeps the vault and gives no session.
- Part b. A server test for each sign-up path and each sign-in path: after it, a method of the account opens the vault.

`bash tools/gate.sh` passes after each part.

Visual, for the main session, with `tools/drive-ui.mjs` on a local server. Use both themes, at 1280 px and 390 px:

- The Sign in screen after a failure, and the sign-up form, show the line and the buttons.
- The Sign in screen after a vault that does not open shows the cause and **Use the Recovery Key**.
- The server Account panel shows **Change the Passphrase**.

Human, on the hosted server after the deploy:

- The operator signs in to account 10 with the signer extension. Studio shows a new recovery key one time, and the vault is open.

## Implementation Record

### Part a

The screens use one model and one component for the other sign-in methods.
The signed-out session gives the public method list.
The question stays the same for each sign-in error.
The sign-up screen gives buttons that open sign-in with the selected method.

The desktop unlock screen and sheet use the existing Collections panel.
The server Account panel reads the passphrase wrapper flag from the lock settings.
Its button opens the existing passphrase sheet.
The existing API handler asks for a recent unlock when the server requires it.

Checks:

- The Node tests cover the method list, the same question, the collection link and the passphrase button.
- The Rust tests cover the public method list and the wrapper flag, also with a locked vault.
- Each changed UI module passed the JavaScript syntax check as a `.mjs` copy.
- The sign-in and sign-up screens passed the visual checks in each theme. The widths were 1280 px and 390 px.
- The Account panel passed the same visual checks. The passphrase sheet passed its fit checks at 390 px and 761 px.
- A controlled refusal for an expired unlock opened the unlock sheet. After the unlock, Studio saved the new passphrase.
- A controlled desktop session opened Collections from the unlock screen and sheet.

The required UI question keeps the words of ADR 0347 item 1.
Part b is not started.
