# ADR 0362: Vault And Keys

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0003](../archive/adr/0003-user-unlocked-secret-vault.md), User-unlocked secret vault.
- Supersedes: [ADR 0013](../archive/adr/0013-vault-format-and-cryptography.md), Vault format and cryptography.
- Supersedes: [ADR 0018](../archive/adr/0018-passphrase-strength-and-error-color.md), Passphrase strength and the error color.
- Supersedes: [ADR 0078](../archive/adr/0078-a-secret-value-stays-hidden-until-the-user-shows-it.md), Secret value display.
- Supersedes: [ADR 0104](../archive/adr/0104-key-material-stays-off-the-disk.md), Key material stays off the disk.
- Supersedes: [ADR 0142](../archive/adr/0142-a-user-selects-the-time-before-the-vault-locks.md), Vault lock time.
- Supersedes: [ADR 0235](../archive/adr/0235-the-desktop-app-can-open-the-vault-from-the-keyring-of-the-computer.md), Desktop keyring unlock.
- Supersedes: [ADR 0340](../archive/adr/0340-the-desktop-keyring-is-enough-and-a-lost-passphrase-has-a-way-forward.md), Computer key and lost passphrase.

## Context

Studio uses connector secrets to write to file hosts and to sign events. The vault protects these secrets. The desktop uses the passphrase, the recovery key, or the keyring of the computer. The server also uses the sign-in methods of the account. A lock clears the vault key from memory. A user who loses all unlock methods can keep the collection and make a new vault on the desktop.

## Decision

### Access to the vault

1. Studio keeps all connector secrets in an encrypted vault. Only its user can unlock the user vault through a method available to that user.
2. The vault format is the same in each shell. The desktop keeps one local vault file for each collection. A passphrase opens that file on a different computer. The computer key opens the file on its own computer.
3. The server keeps one vault file in each user folder. The vault key stays in memory only while the user's vault window is open. The session and vault window follow [ADR 0204](0204-feed-files-moves-and-the-server.md) items 24 and 36 to 39.
4. Opening the vault with the email passphrase proves sign-in. Studio keeps no second passphrase hash. An unknown email and an incorrect passphrase get the same error and take the same time. Each email sign-in uses 64 MiB for key derivation. The operator must limit concurrent derivations. See [ADR 0056](0056-server-sign-in-methods-and-vault-wrappers.md) items 1, 7 and 8.

   The server opens the vault before it gives a session. See [ADR 0347](0347-each-sign-in-opens-the-vault-and-a-failed-sign-in-names-the-other-methods.md) items 2 to 4.
5. A server write to a host needs an open user session or a feed grant. The server cannot do a scheduled write while the user is signed out. A granted write needs the key of the connected app that the grant names. It uses the grant vault if the host of the feed XML needs a secret. No other key on the server opens a vault without the user.

   See [ADR 0058](0058-grant-vaults-and-connected-apps-on-the-server.md) items 11 to 13, [ADR 0110](0110-a-connected-app-signs-each-request-with-its-own-key.md) item 23 and [ADR 0328](0328-a-feed-grant-lets-an-app-manage-the-live-items-of-a-feed.md) items 11 to 16.

### Vault format and wrappers

6. Each vault has one key of 32 random bytes from the operating system. The vault key and records stay when the user changes a passphrase or adds an unlock method. A passphrase change replaces only its wrapper. The passphrase wrapper stays when Studio adds, replaces or removes the device wrapper.
7. Each unlock method has a wrapper. The wrapper holds a copy of the vault key that the method encrypts. One vault can have more than one wrapper.
8. Each secret is one record. The vault key encrypts the record with XChaCha20-Poly1305. Each record write uses a new random 24-byte nonce.
9. The associated data of a record is the vault ID, record ID and format version. A record that moves to a different vault or record ID fails to decrypt. A wrapper or record that fails to decrypt gives an error and no partial data.
10. The JSON file holds the format version, vault ID, wrappers and records. Studio writes a temporary file, flushes it to disk and renames it. This protects the vault from an interrupted write.
11. The vault key and each decrypted secret use types that clear their memory when they go out of scope. Debug output and logs omit the contents of these types.
12. Files, database rows, snapshots and logs contain no unencrypted vault key or secret. API responses omit unencrypted secrets and vault keys, subject to the issue and signer rules below. Studio returns a recovery key only at issue. For the pairing text, see [ADR 0110](0110-a-connected-app-signs-each-request-with-its-own-key.md) item 7. For the vault key for a signer, see [ADR 0204](0204-feed-files-moves-and-the-server.md) under Invariants and [ADR 0106](0106-a-sensitive-account-change-needs-a-recent-unlock.md) item 2.
13. The passphrase wrapper uses Argon2id with a random 16-byte salt, 64 MiB of memory, 3 passes and 1 lane. It records these parameters so a subsequent version can increase them. The derived key encrypts the vault key with XChaCha20-Poly1305.
14. The Nostr signer must be able to use NIP-44. It encrypts the vault key to the public key of the user with NIP-44 version 2. The wrapper holds this public key and the ciphertext. With NIP-07 the signer in the browser decrypts the vault key at sign-in. The server does not receive the user's private key. For NIP-46 and the passkey wrapper, see [ADR 0056](0056-server-sign-in-methods-and-vault-wrappers.md) items 12, 15 and 22.
15. Studio offers a recovery key at setup. The user can decline it. Studio makes it from 16 random bytes and shows it as text one time. Studio needs an open vault to issue a new one.

   A new recovery wrapper derives its key from the 16 bytes with HKDF-SHA-256 and a random salt. Studio can also open an earlier Argon2id recovery wrapper. The earlier wrapper uses the same Argon2id parameters as the passphrase wrapper in item 13. See [ADR 0056](0056-server-sign-in-methods-and-vault-wrappers.md) items 4 and 28.
16. Studio uses the RustCrypto crates `argon2` and `chacha20poly1305`, and the crate `zeroize`. Their MIT or Apache-2.0 licenses are compatible with AGPL-3.0. See [ADR 0011](0011-agpl-license.md).

### Passphrase strength and errors

17. A new passphrase needs a minimum of 12 characters and a minimum zxcvbn score of 3. A score of 3 represents more than 10^8 guesses. Studio sets no character class rules. The core uses the MIT-licensed `zxcvbn` crate. The vault and server enforce the rule also when a client has no meter.
18. The Studio API returns the score and the zxcvbn warning and suggestions. The UI shows them in the meter below the passphrase field. It requests a score after a short pause in typing. It sends the passphrase only to Studio's own API. The UI gives no other advice on how to make a passphrase.
19. An error uses `--error`. This red differs from `--c-live` and has a minimum contrast of 4.5:1 on the surfaces of each theme. In the entity colors (`--c-*`), red means "live now". An error uses no entity color. See [ADR 0010](0010-studio-uses-the-afterglow-direction.md) item 1 and musicindex ADR 0080 R-TOKEN-1.
20. A field error is one line of `--error` text directly below its field. The field has `aria-invalid` and refers to the text with `aria-describedby`. The error text has no field-like box.

### Secret fields and displays

21. A secret value is a value that Studio keeps in a vault or shows one time only. Each field and display hides its secret value until the user selects its eye button.
22. An eye button adjacent to the value shows it on selection and hides it on the next selection. On the sign-in and sign-up screens, the eye button is in the passphrase field. Its name for assistive technology is "Show NAME" or "Hide NAME". It has `aria-pressed`. A single-line field uses a password input while it hides the value. A password manager sees it as a password field.
23. The SFTP private key uses a `textarea` for line breaks. While the key is hidden, `-webkit-text-security: disc` masks the text. Firefox versions before 114 show the key in clear text.
24. A hidden one-time display shows dots. Its copy button copies the value while it is hidden. To read the recovery key, the user first selects the eye button.
25. Each secret field uses the shared secret field control. A Node test checks for fields that bypass this control. The control belongs to Studio. Before musicindex.org can use the control, its project must record that decision. The pairing text follows [ADR 0110](0110-a-connected-app-signs-each-request-with-its-own-key.md) item 7.

### Lock time and unlock after a lock

26. The "Lock" section of Settings has the menu "Lock Studio after". The available times are 5, 10 and 30 minutes and 1 hour. The desktop also offers "Never" and starts with that value.
27. The server starts at `--vault-idle-minutes`, with a default of 10 minutes. The server has no "Never" selection. The `--vault-idle-max-minutes` argument limits the times. Its default is 60. This limits how long an idle server vault key stays in memory.
28. The collection keeps its lock time. If the shell does not offer a stored value, it uses its start value. This applies to "Never" in a collection that the user imports on the server.
29. The time counts from the last use of a vault secret. A poll or draft edit that uses no secret cannot extend it. The desktop checks each 30 seconds. The server checks each user each 30 seconds. A lock clears the vault key from memory. See [ADR 0204](0204-feed-files-moves-and-the-server.md) item 38 for server lock events.
30. On 423 `vault_locked`, the server UI opens the unlock sheet. On the desktop, Studio first sends `POST /api/v1/vault/unlock-device` after a timed lock. If the key opens the vault, Studio retries the request without a sheet. If the read fails, Studio opens the unlock sheet with the keyring notice in item 33. Each shell retries the request after the user unlocks the vault.
31. The desktop route gives 401 `wrong_key` when the entry is missing or the key fails to open the vault. With "Ask for the passphrase" it gives 409 `device_unlock_off`, and the sheet omits the keyring notice. The server has no device unlock route.
32. On the desktop, **Lock Studio** opens the Unlock page and waits for the passphrase or recovery key. A timed lock can occur during draft edits. On a request that needs the timed-out vault, Studio can read the keyring again without a passphrase question. A status reload also tries the keyring. The Unlock page shows if the vault stays locked. KeePassXC can ask for confirmation.

### Computer key and desktop settings

33. With "Unlock on this computer", the desktop shell opens the vault from the keyring at startup without an unlock screen. If the keyring or entry is unavailable or the key fails, the vault stays locked. The passphrase screen shows "Studio could not open the vault from the keyring of this computer. Enter the passphrase." The device wrapper stays in the file.
34. On the desktop, the "Lock" section shows the "At start" menu when `start_choices` contains choices. This setting belongs to the computer. The choices are "Ask for the passphrase" and "Unlock on this computer". The initial computer setting is "Ask for the passphrase". The server has no keyring or API start choices.

   The menu uses `GET /api/v1/settings/lock` and `PUT /api/v1/settings/lock`. The API uses `ask` and `device` for the setting. On the desktop, `start_choices` has these two values when the shell has a keyring store. On the server, `start_choices` is empty.
35. A new desktop vault offers the check box "Unlock on this computer", selected at first. A selected box requests `device: true` and sets the computer to "Unlock on this computer" on success. If the keyring write fails, Studio makes the vault and shows warning `keyring_not_saved` with the notice in item 39. The vault asks for the passphrase at each start. The next step says "Studio made the vault. It asks for the passphrase at each start."
36. The computer has one random device ID and one keyring entry with a random 32-byte secret. The service is `musicindex-studio` and the user is `vault-{device ID}`. The computer setting and device ID are in `device.json` in the folder of `collections.json`. The shell uses the folder specified by `--data-dir` when present.
37. The vault has at most one `device` wrapper. It holds the device ID. HKDF-SHA-256 derives a key from the keyring secret. This key encrypts the vault key in the same manner as the passkey wrapper.
38. With "Unlock on this computer", each vault that opens on the computer gets its device wrapper if one is necessary. This applies to a new collection, a copy and an import. Studio replaces a wrapper with a different device ID and deletes the earlier keyring entry. If the computer has no device ID, it adopts the ID of the first device wrapper that opens a vault.
39. A change to "Unlock on this computer" adds an unlock method and needs a recent unlock. If the keyring write fails, the setting stays "Ask for the passphrase", and the vault file stays as it was. The notice says "Studio could not save a key in the keyring of this computer." It gives the error from the keyring.
40. A change to "Ask for the passphrase" removes an unlock method and needs a recent unlock. Studio removes the device wrapper from the open vault and then deletes the keyring entry. When Studio first opens each other vault after this change, it removes only the device wrapper. If deletion fails, the notice gives the error and Studio does not restore the wrapper.
41. A collection copy keeps the device wrapper. An account export omits it and keeps the archive vault encrypted. See [ADR 0385](0385-collections-and-account-transfer.md) items 19 and 27 to 30.
42. The keyring unlock counts as an unlock in [ADR 0106](0106-a-sensitive-account-change-needs-a-recent-unlock.md) item 1. With the computer key's wrapper in the open vault, only a new passphrase and removal of an unlock method require a recent unlock. These steps require an unlock in the last 5 minutes. A passphrase change also needs the current passphrase or the recovery key, as item 53 specifies. An open vault without the necessary recent unlock gives 401 `unlock_required`. Export, import, adding a connected app, adding a passkey and issuing a recovery key need no recent unlock.

   The computer login and keyring protect the vault. A program that runs as the same user and can read the keyring can open it. The recent unlock rule for the server follows [ADR 0106](0106-a-sensitive-account-change-needs-a-recent-unlock.md) item 2.

### Process and file protection

43. On Linux, each shell marks its process non-dumpable at startup before the first request. Studio uses the safe `rustix::process::set_dumpable_behavior` API. If the call fails, the server stops with an error and the desktop logs a warning and continues. The server also sets the core limit to 0. It uses `core: 0` in `ulimits` in `deploy/compose.yml` and `LimitCORE=0` in the systemd unit.

   A pipe in `core_pattern` can bypass the core limit. These controls keep vault keys out of crash dumps and prevent debugger attachment to the server. The process and file protections in items 43 to 45 preserve the vault format.
44. On Linux, the desktop process is dumpable only during the keyring read for unlock, while the vault is locked. During this read, KeePassXC can read `/proc/PID/exe` and identify Studio. Studio restores the non-dumpable state before it opens the vault. Without the app path, the access request shows "unknown executable" and a warning. KeePassXC applies "Remember" only while the Studio process runs, so it asks again at each start.

   During the keyring read, a debugger of the same user can attach if the kernel permits it. With Yama `ptrace_scope` set to 1, only the parent process of Studio can attach. When Studio becomes non-dumpable again, an attached debugger can continue to operate. This leaves a risk of vault key exposure after unlock.

   The keyring read waits a maximum of 60 seconds. Linux needs a Secret Service provider such as GNOME Keyring or KeePassXC. If the provider is unavailable, item 33 applies.
45. On Unix, the modes are 0700 for data folders, user folders and `grants/`, and 0600 for vault files and grant vault files. At startup, Studio sets the modes of existing folders and `vault.json`. The server also sets the modes of `<data>` and `<data>/users`. Only the owner of the data folder can read these files with ordinary user permissions. A backup tool that operates as a different user needs access to the data folder. Windows uses the access control of its user folder.

### Recovery and a new vault

46. The desktop unlock screen and sheet have two links below **Unlock**. They are "Lost the passphrase? Use the Recovery Key" and "Lost both? Make a New Vault". They use the link layout of the sign-in screen. For **Open a Different Collection** on the unlock screen, see [ADR 0347](0347-each-sign-in-opens-the-vault-and-a-failed-sign-in-names-the-other-methods.md) item 10.
47. "Use the Recovery Key" replaces the passphrase field with "Recovery key" and gives **Unlock with the Recovery Key**. "Use the Passphrase" returns to the passphrase field. `POST /api/v1/vault/unlock-recovery` accepts `recovery_key` and returns the vault state. `open_with_recovery_key` ignores spaces, hyphens and letter case. An incorrect key gives 401 `wrong_key`. For server recovery, see [ADR 0056](0056-server-sign-in-methods-and-vault-wrappers.md) item 29.
48. After a desktop recovery unlock, the sheet "Set a new passphrase" has the fields "Passphrase" and "Type the passphrase again". **Save the Passphrase** sends `POST /api/v1/vault/passphrase`. **Keep the Old Passphrase** closes the sheet. A recovery unlock counts as recent, so the save needs no other unlock.
49. "Make a New Vault" opens a confirmation sheet. It says "Your releases, feeds and drafts stay. The keys of your file hosts are lost. Each file host asks for its key again. Studio keeps the old vault file, in case you find the passphrase." **Cancel** closes the confirmation. **Make a New Vault** opens the vault step with **Make the New Vault**.

   The desktop route `POST /api/v1/vault/replace` renames `vault.json` to `vault-lost-{UTC time}.json` in the same folder, then makes the new vault. The UTC time has the form `YYYYMMDDTHHMMSSZ`. This step uses the new vault form in item 35. The server refuses this route with 404.
50. If the user loses all unlock methods, the secrets of the old vault are unavailable. The collection, library, feeds and drafts stay. Studio keeps `vault-lost-*.json` until the user deletes it. Each file host with a stored secret asks for its key one time. The grant vaults cannot get secrets of the old user vault. Each connected app with a grant must connect again.
51. On the desktop, a request that needs a secret with no vault file gives 404 `vault_required`. The UI opens the vault step. The export sheet follows [ADR 0385](0385-collections-and-account-transfer.md) item 28 when a collection has no vault.
52. At the end of a desktop import, Studio asks for a new passphrase if the vault has no passphrase wrapper. It adds the passphrase wrapper, then applies item 38. See [ADR 0385](0385-collections-and-account-transfer.md) item 37.

### Passphrase and recovery key settings

53. The desktop "Lock" section has the "Passphrase" row with **Change the Passphrase**. The sheet asks for the current passphrase and offers "Lost the passphrase? Use the Recovery Key". It says "Type the current passphrase or the recovery key first." The user selects **Continue**, then types the new passphrase in the two fields of item 48. The other wrappers stay. For the server Account button, see [ADR 0347](0347-each-sign-in-opens-the-vault-and-a-failed-sign-in-names-the-other-methods.md) items 11 and 12.
54. The "Lock" section in each shell has the "Recovery key" row. Its text is "The vault has a recovery key." or "The vault has no recovery key." Its button is **Make a New Recovery Key** or, when the vault has none, **Make a Recovery Key**. If the vault has a key, the hint says "The old key stops working." The new key replaces the earlier key.

   `POST /api/v1/vault/recovery-key` issues the key. The sheet shows it one time with the check box "I wrote down the recovery key in a safe place". The initial recovery key display uses the same check box.

### File hosts with missing keys

55. In each shell, a host with a secret reference that the open vault does not have gives 409 `host_key_missing`. The error names the host. Its step says "Open File hosts, then select Enter the Key on this file host." See [ADR 0222](0222-errors-give-a-step-terms-get-a-hint-and-the-first-run-has-two-stages.md) item 1. `hosts_for` builds each host independently. It omits the connector for the affected host, so the other hosts work.
56. With an open vault, `GET /api/v1/connectors` gives `key_missing: true` for this host. Its row says "Studio does not have the key of this host." and offers **Enter the Key**.
57. **Enter the Key** opens a sheet with only the secret fields from the new host form. The sheet has **Cancel** and **Test and Save**. An S3 host has "Access key ID" and "Secret access key". An SFTP host has the password or private key fields. A Blossom or nsite host with a stored key has its key field.
58. **Test and Save** sends `PUT /api/v1/connectors/{id}/secret`, which needs an open vault. The route runs the provider test for a new host. If it passes, Studio writes the secret under the existing reference. If it fails, Studio shows the provider error and leaves the vault as it was. The host name, address, layout and feeds stay as they were.

## Rejected Options

- One server key for all user vaults exposes all users if the host is compromised.
- A second passphrase hash for sign-in adds a target without a new function.
- AES-256-GCM has a 12-byte nonce. The record format uses random 24-byte nonces for repeated writes and works without hardware acceleration.
- scrypt and PBKDF2 give fewer protections against guesses with GPUs. RFC 9106 recommends Argon2id for password key derivation.
- The `age` file format does not support a NIP-44 wrapper or a passphrase mixed with other recipient types.
- Browser-only zxcvbn adds approximately 800 KB with word lists and cannot enforce the core rule.
- Masking only some secret fields leaves other secrets visible. A file picker alone removes the text field for the SFTP private key.
- A core limit alone can fail when `core_pattern` is a pipe. The workspace forbids the unsafe call to `libc::prctl`.
- "Never" on the server can keep the key in memory until the last session ends. A timer based on the last request can stay open because of polling.
- A passphrase in the keyring can open the vault on other computers. Each passphrase change would also require a keyring change.
- A passkey at desktop startup needs user interaction. The WebKitGTK check found that it refused WebAuthn requests.
- One keyring entry for each collection requires a different entry for each vault. Turning off computer unlock initially adds a passphrase question at startup. Asking again before each sensitive step keeps the export question. Removing each question lets a person at the open computer remove unlock methods.
- Instructions to rename the vault file leave file hosts without their keys. Removing and adding a host would also require a move of each feed.
- Settings > Data puts the passphrase controls away from the "Lock" section.

## Open Points

- Confirm the desktop keyring and recovery flows with the operator's keyring. [Operator human checks](../runbooks/operator-human-checks.md)
- Make sure that KeePassXC shows the path of the installed desktop app without a warning. [Operator human checks](../runbooks/operator-human-checks.md)
- Confirm the task 336 choice for **Lock Studio** with the operator. [Task 336](../tasks/studio-v1-task-336-one-keyring-key-for-the-computer-and-fewer-questions.md)
- Examine automatic vault lock on the iPhone. Examine the deployed server file modes and core limit. [Operator human checks](../runbooks/operator-human-checks.md)
- Examine the unlock during an MP3 import on the iPhone. [Operator human checks](../runbooks/operator-human-checks.md)

## How This Decision Is Checked

- `crates/core/src/vault.rs` checks passphrase length and score, wrapper unlocks, record identity, new nonces and unchanged keys after a passphrase change. It checks that JSON and debug output omit secrets. It opens the two recovery wrapper types.
- `crates/core/src/collections.rs` checks that a collection copy keeps the device wrapper. `crates/core/src/account_archive.rs` compares the extracted vault bytes with the result of `without_device_wrapper_bytes()`. The exporter uses the same function. In the same file, `unpack_gives_the_modes_of_adr_0104` checks the file and folder modes after extraction.
- On Unix, `crates/core/tests/vault_file_mode.rs` saves a vault with umask `0022` and checks for mode `0600`. `crates/core/src/grant_vault.rs` checks the grant vault file mode.
- `crates/api/src/tests.rs` checks the strength result, invalid passphrases and creation before export. It also checks lock settings, stored "Never" and the locked S3 save response.
- On Unix, `crates/api/src/tests.rs` checks mode `0700` on a new workspace folder and on `grants/`. It checks that opening an existing workspace changes its mode from `0755` to `0700`. It also checks the change from `0644` to `0600` on `vault.json`. `crates/desktop/src/lib.rs` checks mode `0700` on a new data folder.
- `crates/api/src/tests.rs` checks that four GET responses omit the connector secret, passphrase and vault key. `crates/core/src/collection.rs` checks that the database holds the connector reference and omits its secret. `crates/api/src/import.rs` checks that debug output omits import credentials. `crates/api/src/access.rs` checks that debug output omits the access token.
- `crates/api/src/tests/device_unlock.rs` checks startup, device enrollment, shared keys, keyring failures and recent-unlock exceptions with a keyring in memory.
- `crates/api/src/tests/vault_recovery.rs` checks recovery unlock, a missing or replaced vault, recovery key status and the new passphrase on import. `crates/api/src/tests/host_key.rs` checks that other hosts work after a missing key error. It also checks provider tests before key replacement.
- `crates/server/src/tests.rs` checks the sign-in error, lock choices and the idle lock. `crates/server/src/accounts.rs` checks the server data and user folder modes. `crates/server/src/main.rs` and `crates/desktop/src/lib.rs` check Linux dump protection, the Compose core limit and the desktop keyring read window.
- The Node files `secrets.test.mjs`, `settingsdraft.test.mjs`, `vaultlock.test.mjs`, `hostcard.test.mjs` and `move.test.mjs` check secret controls, lock settings, unlock order, recovery choices, missing keys and export without a vault. They are in `crates/api/ui-tests/`.
- Examine the passphrase meter, field errors, secret fields and one-time displays. Examine the "Lock" section at 1280 px and at 390 px with touch. Start the desktop shell and set the lock time to 5 minutes. Examine the lock after the time expires.
- Use the dark and light themes at 1280 px and 390 px. Examine vault setup, the keyring error notice, the unlock screen and recovery mode. Examine the "Passphrase" and "Recovery key" rows in "Lock". Examine the passphrase sheets, the recovery key sheet and the replacement confirmation. Examine the missing key row and the **Enter the Key** sheet.
- With a locked vault, select **Save** on an S3 or R2 host. On the server, the unlock sheet opens. On the desktop, the sheet opens if the keyring cannot open the vault. The save completes after unlock. [Agent checks](../reviews/2026-12-11-agent-checks-of-tasks-308-and-310.md)
- Examine the runbook for the two core dump controls and the repair of an existing Docker volume. In the deployed container, use `stat -c %a /data /data/users /data/users/*/vault.json` and `grep core /proc/1/limits`. The results are 700, 700 and 600, and a core limit of 0. [Server runbook](../runbooks/studio-server.md)
- On the operator's computer, enable "Unlock on this computer". Restart Studio. Make sure that the vault opens without the unlock screen.
- Set "Lock Studio after" to 5 minutes. Select **Save**. Export a collection. Leave the vault idle until it locks. Use the collection again without a passphrase question. Open a second collection without a passphrase question.
- Open KeePassXC. Unlock it. With "Unlock on this computer" on, start the installed desktop app.

  Make sure that the access request shows the path of the installed app without a warning. Select **Allow Selected**. Make sure that Studio opens without the unlock screen. [rc.30 checks](../reviews/2026-11-21-rc30-checks.md)
- Select **Lock Studio**. Make sure that the Unlock page stays until a credential unlocks it.
- On the desktop, unlock with the recovery key and select **Keep the Old Passphrase**. Make a new recovery key and use it to change the passphrase. Export an open collection with no vault, then import its archive. A closed collection with no vault asks the user to open it first. [Operator human checks](../runbooks/operator-human-checks.md)
- On the iPhone, leave Studio idle for the selected lock time. The next write asks for unlock and the session stays open. [Operator human checks](../runbooks/operator-human-checks.md)
- On the iPhone, lock the vault. Add an MP3 file in "Add tracks". Studio asks for an unlock. After the unlock, the row shows the facts of the file. [Operator human checks](../runbooks/operator-human-checks.md)

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0003 | 1: 1, 12. 2: 2, 33. 3: 3, 4, 14. 4: 5. 5: 2. Consequences and invariants: 3, 5, 12, 14, 15, 50. |
| ADR 0013 | 1: 6. 2: 6. 3: 7. 4: 8. 5: 8. 6: 9. 7: 13, 17. 8: 14. 9: 15, 50. 10: 10, 12. 11: 10. 12: 2, 3, 10. 13: 11. 14: 11. 15: 3, 29. 16: 4. 17: 4. 18: 16. 19: removed by a later decision. Consequences and invariants: 4, 6, 8, 9, 12, 14, 15. |
| ADR 0018 | 1: 17. 2: 17. 3: 17. 4: 17. 5: 18. 6: 18. 7: 18. 8: 19. 9: 19. 10: 20. Consequences and invariants: 17, 19. |
| ADR 0078 | 1: 21. 2: 21. 3: 22. 4: 22. 5: 23. 6: 24. 7: 25. Consequences and invariant: 21 to 24. |
| ADR 0104 | 1: 43, 44. 2: 45. 3: 43 to 45. 4: 43. Consequences: 43, 45. |
| ADR 0142 | 1: 26. 2: 26. 3: 27. 4: 28. 5: 29. 6: 30 to 32. Consequence: 32. |
| ADR 0235 | 1: 34, 35. 2: 34. 3: 39, 40. 4: 36. 5: 37. 6: 37, 38. 7: 40. 8: 6, 53. 9: 41. 10: 33. 11: 42. 12: 33. 13: 30 to 32. 14: 35, 39. 15: 43, 44. Consequences: 2, 7, 42, 44. |
| ADR 0340 | 1: 35. 2: 34, 35. 3: 36. 4: 38. 5: 40, 41. 6: 42. 7: 30, 31, 32, 33, 44. 8: 29, 32, 42. 9: 46. 10: 47. 11: 48. 12: 49. 13: 53. 14: 54. 15: 51. 16: 52. 17: 55. 18: 55. 19: 56. 20: 57, 58. 21: 58. 22: 26 to 36, 38, 40 to 42, 44, 46 to 58. Consequences: 29, 32, 36, 41, 42, 50, 54. |
