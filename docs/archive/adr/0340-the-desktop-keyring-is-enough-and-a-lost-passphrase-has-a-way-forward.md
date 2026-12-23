> Archived: superseded by [ADR 0362](../../adr/0362-vault-and-keys.md) on 2026-12-23. ADR 0362 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0340: The Desktop Keyring Is Enough, And A Lost Passphrase Has A Way Forward

- Status: Superseded by ADR 0362
- Date: 2026-12-15
- Owner: operator
- Accepted: 2026-12-15 by the operator, through two questionnaires with drawings, after UI findings 194 and 195 in [the UI findings](../../reviews/2026-11-23-ui-findings.md). The operator selected "Keyring is enough", "On" for a new vault, "One key per computer", "New vault, old kept", "Enter the key again" and "Settings > Lock".
- Technical choices: the main session made each choice that the drawings do not give. Items 3, 4, 7, 10, 11, 15 to 18, 21 and 22 are such choices.
- Bar: crosses modules (the vault file in `studio-core`, the routes and the workspace in `studio-api`, the keyring in `studio-desktop`, and the UI). An agent can also make the opposite choice by mistake: ADR 0106 and ADR 0235 items 11 and 13 ask for the passphrase in each case that this ADR removes.
- Changes: [ADR 0235](0235-the-desktop-app-can-open-the-vault-from-the-keyring-of-the-computer.md) items 1, 4, 6, 7, 9, 11 and 13. Items 1 to 8 of this ADR replace them.
- Changes: [ADR 0106](../../adr/0106-a-sensitive-account-change-needs-a-recent-unlock.md) items 2 and 7, for the desktop only. Item 6 of this ADR replaces them there.
- Changes: [ADR 0142](0142-a-user-selects-the-time-before-the-vault-locks.md) item 6, for the desktop only. Item 7 of this ADR replaces it there.
- Changes: [ADR 0262](0262-a-user-can-export-and-import-an-account.md) item 3 (the recent unlock of the export, on the desktop) and item 13 (the import keeps the vault as it is). Items 6 and 16 of this ADR replace them.
- Uses: [ADR 0003](0003-user-unlocked-secret-vault.md) (a lost passphrase loses the secrets, and the collection stays), [ADR 0013](0013-vault-format-and-cryptography.md) item 9 (the recovery wrapper), [ADR 0385](../../adr/0385-collections-and-account-transfer.md) (one vault for each collection), [ADR 0222](../../adr/0222-errors-give-a-step-terms-get-a-hint-and-the-first-run-has-two-stages.md) (each error gives a next step).

## Context

The desktop app asks for the passphrase in many cases:

- at each start, because "Ask for the passphrase" is the start value of "At start"
- after each lock, because the keyring opens the vault only at the start of the app
- before an export, an import, a connected app, a passkey or a recovery key. Each of these needs an unlock in the last 5 minutes, and the keyring unlock does not count.
- for each collection, because each collection has its own vault and its own keyring entry, and a copy does not take the entry

The operator finds the desktop app too insistent. On 2026-12-15 a user of an older desktop build lost the passphrase. An audit of the code on 2026-12-15 (commit `2ace668`) found that the desktop app then gives no way forward:

- The core can open the vault with the recovery key (`open_with_recovery_key`), but no desktop screen or route uses it.
- The unlock screen has only the passphrase field. It has no link to a new vault and no link to Collections.
- When `vault.json` is missing, a host action gives `vault_locked`, and the unlock sheet then fails with 500 `vault`.
- After a new vault, a host keeps a reference to a secret of the old vault. The host gives "the vault does not have the secret of the connector". The change route of a host takes no new secret, and Studio does not remove a host that has feeds.
- `hosts_for` stops at the first host with no secret, so one such host can stop the file actions of the other hosts.
- No screen changes the passphrase. No screen makes a recovery key after the user declined it at the start.
- An import on the desktop keeps a vault that has no passphrase wrapper. The desktop then cannot open that vault after a lock.

Less insistence makes a forgotten passphrase more probable. Thus the way forward is part of the same decision.

## Decision

### The Key Of The Computer

1. When the desktop app makes a vault, the step has the check box "Unlock on this computer". It is selected at the start. When the keyring write fails, Studio still makes the vault, and the notice of ADR 0235 item 14 shows. The vault then asks at each start.
2. The setting "At start" belongs to the computer, not to one collection. Its values stay "Ask for the passphrase" and "Unlock on this computer". A vault made with the check box selected sets the computer to "Unlock on this computer".
3. The computer has one device ID and one keyring entry. The service stays `musicindex-studio`, and the user stays `vault-{device ID}`. The data folder keeps the device ID in `device.json`, in the folder of `collections.json`. A shell with `--data-dir` keeps it in that folder.
4. With "Unlock on this computer", each vault that opens on this computer gets the device wrapper of the computer key, if it does not have it. This applies to a new collection, a copy of a collection and an import. A vault can have the device wrapper of a different device ID. It then gets the wrapper of the computer key, and Studio deletes the old entry from the keyring. When the computer has no device ID yet, the first device wrapper that opens a vault gives its device ID to the computer.
5. "Ask for the passphrase" removes the device wrapper from the open vault and deletes the keyring entry. Each other vault loses its device wrapper when it next opens. A copy of a collection keeps the device wrapper. An export does not copy it (ADR 0235 item 9 stays for the export).

### Fewer Questions

6. On the desktop, when the open vault has the device wrapper of the computer key, no step needs a recent unlock, with two exceptions: a new passphrase (item 13) and the removal of an unlock method. The removal of the device wrapper (item 5) is such a removal. The export, the import, a connected app, a passkey and a new recovery key (item 14) need no question.
7. On the desktop, after a lock, Studio reads the keyring before it shows the unlock sheet. The answer 423 `vault_locked` sends `POST /api/v1/vault/unlock-device`. When that opens the vault, the request runs again, and no sheet shows. When it fails, the unlock sheet shows with the notice of ADR 0235 item 12. The read follows ADR 0235 item 15. A keyring such as KeePassXC can ask for its own confirmation at each read.
8. The keyring unlock is an unlock, as in ADR 0106 item 1. The lock clears the vault key from memory, as before. On the desktop with the computer key, the lock time of ADR 0142 thus controls how long the key stays in memory. It does not cause a question.

### A Lost Passphrase

9. The unlock screen and the unlock sheet of the desktop have two links below **Unlock**: "Lost the passphrase? Use the Recovery Key" and "Lost both? Make a New Vault". The links use the layout of the links of the sign-in screen (task 332).
10. "Use the Recovery Key" shows the field "Recovery key" in place of the passphrase field, and the button **Unlock with the Recovery Key**. The route is `POST /api/v1/vault/unlock-recovery`. Spaces, hyphens and the case of letters do not matter (`open_with_recovery_key`). The link "Use the Passphrase" goes back.
11. After a recovery unlock, the sheet "Set a new passphrase" shows. It has the two fields of a new passphrase and the button **Save the Passphrase**. The button **Keep the Old Passphrase** closes it. A recovery unlock is a recent unlock, so the save needs no other question.
12. "Make a New Vault" opens a confirmation sheet with this text: "Your releases, feeds and drafts stay. The keys of your file hosts are lost. Each file host asks for its key again. Studio keeps the old vault file, in case you find the passphrase." The buttons are **Cancel** and **Make a New Vault**. The second button opens the vault step of item 1. The route `POST /api/v1/vault/replace` renames `vault.json` to `vault-lost-{UTC time}.json` in the same folder and then makes the new vault. Only the desktop shell has this route.

### The Settings

13. The section "Lock" of Settings has the row "Passphrase" with the button **Change the Passphrase**. The sheet first asks for the current passphrase or the recovery key, with the same link as item 10. It then asks for the new passphrase two times. The other wrappers stay (ADR 0235 item 8).
14. The section "Lock" has the row "Recovery key". Its text is "The vault has a recovery key." or "The vault has no recovery key." Its button is **Make a New Recovery Key**, or **Make a Recovery Key** when the vault has none. The sheet shows the new key one time, with the check box "I wrote down the recovery key in a safe place", as at the start. The hint says "The old key stops working." when the vault has one. The route stays `POST /api/v1/vault/recovery-key`.

### File Hosts After A New Vault

15. When no vault file exists, a request that needs a secret gives 404 `vault_required`, not 423 `vault_locked`. The UI then opens the vault step of item 1, as the export does (task 329).
16. An import on the desktop of a vault with no passphrase wrapper asks for a new passphrase at its end, and adds the passphrase wrapper. Item 4 then adds the device wrapper.
17. A host whose secret reference is not in the open vault gives 409 `host_key_missing`. The error names the host. Its next step is **Enter the Key** (ADR 0222).
18. `hosts_for` builds each host alone. A host with a missing secret is not in the map. Its own actions give the error of item 17. The other hosts work.
19. The list of file hosts gives `key_missing: true` for each host of item 17. The row of such a host shows the warning "Studio does not have the key of this host." and the button **Enter the Key**.
20. **Enter the Key** opens a sheet with the secret fields of that kind of host only, from the form of a new host. The S3 host has "Access key ID" and "Secret access key". The SFTP host has the password or the private key. A Blossom or nsite host with a stored key has its key. The button **Test and Save** runs the provider test of the new host. A pass writes the secret into the vault under the reference of the host. A failure shows the error of the provider test, and the vault does not change.
21. The route is `PUT /api/v1/connectors/{id}/secret`. It needs an open vault. It does not change the name, the address, the layout or the feeds of the host.

### The Server

22. Items 1 to 12, 15 and 16 apply only to the desktop. Items 17 to 21 apply to the two shells. The server keeps ADR 0106 and ADR 0142 as they are. A **Change the Passphrase** control on the server Account panel is open, with no decision.

## Item Map

| Earlier item | Change by this ADR |
| --- | --- |
| ADR 0235 item 1 | "Ask for the passphrase" stays the value of a computer with no vault. A new vault selects "Unlock on this computer" at the start (items 1 and 2). |
| ADR 0235 items 4 and 6 | One keyring entry for each computer, not for each vault (items 3 and 4). |
| ADR 0235 item 7 | "Ask for the passphrase" removes the device wrapper of each vault, one vault at a time (item 5). |
| ADR 0235 item 9 | A copy of a collection keeps the device wrapper. The export still does not copy it (item 5). |
| ADR 0235 item 11 | With the computer key, no step asks for a recent unlock, except a new passphrase and the removal of a method (item 6). |
| ADR 0235 item 13 | The keyring opens the vault after a lock too (item 7). |
| ADR 0106 items 2 and 7 | On the desktop with the computer key, only a new passphrase and the removal of a method need a recent unlock (item 6). |
| ADR 0142 item 6 | On the desktop, 423 first reads the keyring, and the sheet shows only when that fails (item 7). |
| ADR 0262 item 3 | On the desktop with the computer key, the export needs no recent unlock (item 6). |
| ADR 0262 item 13 | An import on the desktop adds a passphrase wrapper when the vault has none (item 16). |

## Consequences

- On a computer with the computer key, a person at the open computer can export, add a connected app, add a passkey and make a new recovery key with no question. The export file stays encrypted. The login of the computer protects the vault, as ADR 0235 says.
- A new recovery key replaces the old one with no question. A person at the open computer can thus make the old recovery key useless. A new passphrase still needs the current passphrase or the recovery key.
- With GNOME Keyring, a lock has no visible effect, because the keyring opens the vault again with no question. With KeePassXC, each keyring read can show the confirmation of KeePassXC.
- One keyring entry opens each collection of the computer, not one collection.
- A user who lost all methods keeps the collection and the library. Each file host with a stored secret asks for its key one time. A grant vault cannot get the secrets of the old vault, so each connected app with a grant must connect again.
- Studio does not delete `vault-lost-*.json`. The user can delete it.

## Alternatives Considered

- Only after a lock: the keyring opens the vault after a lock, and each sensitive step still asks. Not chosen by the operator: the export question of finding 187 stays.
- Never ask: no question at all with the keyring, also for a new passphrase. Not chosen by the operator: a person at the open computer can then remove the passphrase and the recovery key.
- "Unlock on this computer" off at the start, as before. Not chosen by the operator.
- One key for each collection, as before. Not chosen by the operator.
- Only a help text on the unlock screen, which tells the user to rename the file. Not chosen by the operator: a usual user cannot do it, and the hosts still cannot get a new key.
- Remove and add the host again. Not chosen by the operator: each feed must then move to the new host.
- The passphrase controls in Settings > Data. Not chosen by the operator: the lock settings are in the section "Lock".

## How This Decision Is Checked

Mechanical:

- `crates/core` tests: a vault opens with the recovery key (exists). A copy of a collection keeps the device wrapper, and an export has none.
- `crates/api` tests, with a keyring in memory and a clock that a test can replace:
  - A new desktop vault with the check box gets the device wrapper and sets the computer setting. A second collection that opens gets the same device ID.
  - A vault with a different device ID gets the computer key, and the old entry is deleted.
  - With the computer key and no recent unlock, the export and `POST /vault/recovery-key` pass, and `POST /vault/passphrase` and the removal of the device wrapper give 401 `unlock_required`.
  - `POST /vault/unlock-device` opens a locked vault. With no entry, it gives `wrong_key`.
  - `POST /vault/unlock-recovery` opens the vault and sets a recent unlock. A wrong key gives `wrong_key`.
  - `POST /vault/replace` keeps the old file as `vault-lost-*.json`, makes the new vault, and keeps the collection. The server has no such route.
  - With no vault file, a host action gives `vault_required`.
  - After a new vault, the host list gives `key_missing`. A file action on a second host passes. `PUT /connectors/{id}/secret` with a fake S3 that passes the provider test fixes the host. A failed test leaves the vault unchanged.
  - A desktop import of a vault with only a recovery wrapper asks for a passphrase and adds the wrapper.
- Node tests of the UI models: the unlock view gives the two links and the recovery mode. The 423 path calls the keyring route first. The Lock section gives the two rows with the texts of items 13 and 14. A host row with `key_missing` gives the warning and **Enter the Key**.

Visual, by the main session: the unlock screen with the two links and the recovery mode, the confirmation of item 12, the section "Lock" with the two rows, and a host row with the warning, at 1280 px and at 390 px, in the two themes.

Human, by the operator, on the operator's computer with its own keyring: start the app, export a collection, lock it, and use it again, with no passphrase question. Open a second collection with no question.
