# ADR 0385: Collections And Account Transfer

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0005](../archive/adr/0005-collection-and-first-run-discovery.md), Collection And First-Run Discovery.
- Supersedes: [ADR 0014](../archive/adr/0014-collection-in-sqlite.md), Collection In SQLite.
- Supersedes: [ADR 0149](../archive/adr/0149-the-desktop-app-has-many-collections.md), Desktop Collections.
- Supersedes: [ADR 0176](../archive/adr/0176-the-user-controls-each-collection.md), Collection Control.
- Supersedes: [ADR 0183](../archive/adr/0183-each-collection-row-has-one-actions-menu.md), Collection Row Menu.
- Supersedes: [ADR 0262](../archive/adr/0262-a-user-can-export-and-import-an-account.md), Account Export And Import.

## Context

A collection holds the feeds of a Studio user and the information that Studio uses to edit and write them.
The desktop app can open different collections on one computer.
An account archive moves the collection, library and host secrets between servers or between the desktop and a server.

## Decision

### Feeds And Storage

1. Each feed entry records the feed GUID, public URL, file host connector and last known condition. Write access through the connector proves control of the feed. Studio adds no proof token.
2. A feed with no file host can stay in the collection as read-only. For discovery and first run, see [ADR 0020](0020-first-run-asks-one-question.md) items 3 to 15 and [ADR 0338](0338-the-welcome-page-and-the-first-steps.md) items 1 to 3 and 18. For selection from a file host, see [ADR 0019](0019-select-a-feed-from-the-host.md) items 2 to 7. Music Index search needs a network connection.
3. An import keeps the feed GUID and each item GUID. See [ADR 0368](0368-feed-types-and-feed-identity.md) for feed identity.
4. Each collection uses one `collection.sqlite` database in each shell. The database holds feeds, connectors, drafts and snapshots. The core uses `rusqlite` with bundled SQLite, so the desktop app needs no system SQLite.
5. The collection schema has a version number. Each schema change has a numbered migration. A migration keeps data that can be necessary for the user. A snapshot row stays the same after Studio makes it.
6. The collection keeps no secret. A connector row records the ID of its vault record. The two shells use the same vault format. See [ADR 0003](0003-user-unlocked-secret-vault.md) items 1 and 5.
7. Each server user folder holds the parts of the account that can move. `server.sqlite` holds the parts that stay on the server. See [ADR 0204](0204-feed-files-moves-and-the-server.md) items 24, 25 and 28 and [ADR 0110](0110-a-connected-app-signs-each-request-with-its-own-key.md) item 39.
8. The core stores the library path and migrates it. The path is relative to the data folder when the library is in that folder. The desktop stores an absolute path for a library in an external folder. See [ADR 0287](0287-library-and-file-operations.md) item 4 for library setup.

### Desktop Folders And Start

9. The default data folder holds each collection in `collections/{folder}/`. The file `collections.json` gives the names and identifies the open collection. Studio opens that collection at start. If an existing list has no `main` entry, Studio creates no new `collections/main/`.
10. The first collection starts in `collections/main/` with the name "Main collection". On a new installation, it is empty. If Studio starts with the earlier layout, it moves the existing collection to this folder. The same rules apply to each collection. The user can rename or delete "Main collection" as items 17 and 20 specify.
11. Studio holds the data folder lock and makes one rename for each top-level entry of the collection. It updates stored absolute paths into the moved data. If the move fails, Studio stops the start and shows a message. Studio deletes nothing. The next start completes an interrupted move.
12. `--data-dir` opens that folder as one collection, with no move or collection list. The app keeps the selection for window close in the default data folder. See [ADR 0305](0305-shell-and-navigation.md) item 131.

### Collection Controls

13. The desktop app lists collections and their feed counts in Settings, tab Data, section "Collections". Only the desktop app has the collection management routes. The only controls below the list are **New Collection…** and **Import an Account File…**.

    When Studio reads a feed count, it waits a maximum of 250 ms for a database lock. If Studio cannot read the count, the collection stays in the list. Its row omits the count.
14. Each row has one menu for that collection only. It uses the ellipsis icon in the narrow layout and **Actions** in the wide layout. The accessible name of each menu button includes the collection name, for example "Actions for Main collection". The menu uses the sort menu control with `menu` and `menuitem` roles. The list lets the full menu show. See [ADR 0207](0207-recipients-change-sets-and-wallets.md) items 55 to 57 for the shared control.
15. The open row has the badge "✓ Current" in the style of a wallet's "✓ Default" badge. In Settings, the open row has no "Open now" tag. Its menu offers **Rename…**, **Copy…** and **Export…**, in that sequence. The vault and files of the open collection are in use, so Studio refuses its deletion or replacement.
16. A closed row offers **Open**, **Rename…**, **Export…**, **Replace with a File…** and **Delete…**, in that sequence. A separator comes before **Delete…**, which has the destructive role. **Export…** makes the account archive of the closed collection without opening it. Items 28 and 29 apply. The open collection stays selected.
17. **Rename…** changes only the name in `collections.json`. It uses the name rules of **New Collection…**.
18. A new collection starts on the Welcome page with no library page. It keeps its library in its own collection folder. Collections share no release folder. A new collection has its own vault and passphrase when it needs a vault. See [ADR 0020](0020-first-run-asks-one-question.md) items 13 and 14 for vault creation.
19. A copy keeps the feeds, drafts, versions, People data, library, vault and source passphrase. A copy holds no connected app, feed grant, earlier show grant or queued announcement. The sheet shows the disk space for the copy. It warns that a write from the copy changes the published feed on the same file host. The warning does not prevent the write. See [ADR 0340](0340-the-desktop-keyring-is-enough-and-a-lost-passphrase-has-a-way-forward.md) item 5 for the device wrapper.
20. Studio shows a confirmation sheet for a delete or replace. The sheet gives the collection name and the feed count if Studio can read the count (item 13). The sheet identifies the feeds, drafts, versions, People data and vault that Studio will remove or replace. It says "Nothing changes on a file host." A delete removes only local data. It can remove the user's only copy.

    **Export First…** makes an account archive of that collection as items 27 to 31 specify. See [ADR 0193](0193-a-destructive-button-is-the-first-button-of-its-row.md) item 9 for the controls.

21. **Replace with a File…** reads the archive into a new folder and does the checks in item 35. If the read fails, Studio changes nothing. After a good read, one write to the list file points the same name to the new folder. Studio then removes the folder it replaced. The vault comes from the archive and opens with a method of the archive.

    The replacement uses space for the two folders until Studio removes the folder it replaced. If a stop occurs, a folder can stay with no list entry. Studio keeps such a folder.

### Switch A Collection

22. Only a desktop with a collection list has the collection row at the bottom of the left panel. The row opens "Switch Collection". A server and a desktop with `--data-dir` have no collection row. With one collection the row says "Switch Collection…". With two or more it says "Collection: {name}" in the accent color. See [ADR 0242](0242-the-collection-row-of-the-footer-opens-switch-collection.md) items 1 to 6 for the row and [ADR 0305](0305-shell-and-navigation.md) item 19 for the sheet.
23. **Open** restarts the desktop app on the selected collection. It uses the Quit rules of [ADR 0305](0305-shell-and-navigation.md) items 118 to 123. For a switch, the dialog and the tray use "Open After Write" and "Open Now". **Cancel** keeps the current selection. The vault starts locked and the desktop keyring can open it. See [ADR 0340](0340-the-desktop-keyring-is-enough-and-a-lost-passphrase-has-a-way-forward.md) items 1 to 8.
24. Only the open collection runs. A granted write to a closed collection gets an error. Its queued announcements wait until it opens.
25. The UI sends the selection through `POST /api/v1/collections/{folder}/open` and uses no Tauri code. Plain `studio-desktop` opens the selected collection at its next start without a restart.

### Export An Account

26. On the server, Settings has **Export Account** in the Account panel. The desktop app puts **Export…** in the collection menus and has no "Move Studio" section. A desktop shell with no collection list has "Move Studio" with **Export Studio**.
27. An export needs an unlock in the last 5 minutes. See [ADR 0106](0106-a-sensitive-account-change-needs-a-recent-unlock.md) item 2. On the desktop, export needs no recent unlock when the open vault has the device wrapper of the computer key. See [ADR 0340](0340-the-desktop-keyring-is-enough-and-a-lost-passphrase-has-a-way-forward.md) item 6.
28. The export sheet checks for a passphrase, recovery or Nostr wrapper. An archive needs one of these methods so the vault can open in a different Studio. If the vault has none, the sheet warns the user and requires a recovery key first. The server warning starts with the text "Your vault cannot open on a different server."

    The desktop warning starts with the text "Your vault cannot open in a different Studio." Its second part says "Make a recovery key first. Keep it in a safe place." The desktop warning has no text about passkeys.

    The sheet offers only **Make a Recovery Key** and **Cancel** for the open collection. Studio shows the new key one time, then makes the file.

    The user must open a closed collection to make its recovery key. If the open collection has no vault, **Make the Vault and Export** asks for a passphrase to make the vault first. A closed collection with no vault shows "Open this collection to make its vault, then export it." See [ADR 0340](0340-the-desktop-keyring-is-enough-and-a-lost-passphrase-has-a-way-forward.md) item 15 and the [UI record, item 186](../reviews/2026-11-23-ui-findings.md#finding-186-the-export-of-a-collection-with-no-vault-shows-the-passkey-warning-and-its-button-fails).

29. The archive holds the collection with no encryption. The vault and grant vaults stay encrypted. The user is responsible for where the archive goes. The sheet says "A person who has this file can read your feeds, drafts, versions and People list." It also says "Your passwords and keys stay locked in your vault. Keep this file private." See [ADR 0108](0108-people-data-at-rest-stays-plain.md) item 1.
30. The archive is one `tar` file. It holds these entries.

    - `manifest.json` gives the archive format version, Studio version, collection schema version and export time. It also gives the account email and each Nostr method's public key. It holds no secret or wrapper.
    - `grants/` holds the encrypted grant vault files without changes. Studio copies `vault.json` without the device wrapper. It keeps the other contents unchanged. See [ADR 0340](0340-the-desktop-keyring-is-enough-and-a-lost-passphrase-has-a-way-forward.md) item 5.
    - Studio makes the copy of `collection.sqlite` with SQLite `Connection::backup`. A write during export does not corrupt the copy.
    - `library/` holds each feed XML. It includes library files only for feeds of this collection. The desktop and `--hold-assets on` offer "Include the audio and images", selected at the start. With `--hold-assets off`, the archive includes only the library files the server keeps. See [ADR 0287](0287-library-and-file-operations.md) items 73 and 77 and the [UI record, item 188](../reviews/2026-11-23-ui-findings.md#finding-188-the-library-keeps-the-folders-of-removed-feeds-and-the-export-takes-them).

31. The server streams the archive and writes no archive copy to disk. The export itself changes nothing. The account, its sessions and its feeds stay. The user deletes the account in a different step. See [ADR 0204](0204-feed-files-moves-and-the-server.md) item 31.

    The API supplies the export stream. The UI supplies the export and import sheets.

### Import An Account

32. The server sign-up page offers **Import an Account**. The server handles the import at sign-up. If sign-up needs an invite code, so does the import. See [ADR 0204](0204-feed-files-moves-and-the-server.md) item 29.
33. **Import an Account File…** makes and opens a new desktop collection for the import. **Replace with a File…** is the only account import that can replace a collection with feeds.

    On the desktop, Welcome or Overview offers **Import an Account** only when the collection has no feeds. This includes a new collection that **Import an Account File…** made. In a desktop shell without a collection list, a user with feeds uses a new folder with `--data-dir`. See [ADR 0338](0338-the-welcome-page-and-the-first-steps.md) item 3 and [ADR 0345](0345-catalog-and-overview.md) item 28.
34. The browser sends the archive through the upload routes of [ADR 0059](0059-uploads-in-parts-and-the-home-screen-app.md). The server storage limit applies to each archive on export and on import. See [ADR 0204](0204-feed-files-moves-and-the-server.md) item 43.
35. The API applies the import checks. Studio refuses an archive with 422 `archive_invalid` and gives the cause in these conditions.

    - The format version is unknown or the collection schema is newer than this Studio.
    - An entry has an absolute path or a `..` segment, or is a link or device file.
    - The list in item 30 does not include an entry in the archive.
    - The vault has only a passkey wrapper. A passkey works only at the server origin for which Studio registered it. See [ADR 0056](0056-server-sign-in-methods-and-vault-wrappers.md) item 20.

36. The user opens the imported vault with its passphrase, recovery key or Nostr signer. A replacement vault stays locked until the user opens it. A new server makes the account with the method that opens the vault. An email account uses the email in the manifest. A vault that opens proves the sign-in. See [ADR 0013](0013-vault-format-and-cryptography.md) item 16.
37. The import keeps the vault, collection and library as they are, subject to this item and item 38. Studio migrates an older collection schema. The import changes no feed and writes nothing to a file host.

    At the end of a desktop import, Studio asks for a new passphrase if the vault has no passphrase wrapper. Studio adds the passphrase wrapper. With "Unlock on this computer", Studio then adds the device wrapper. See [ADR 0340](0340-the-desktop-keyring-is-enough-and-a-lost-passphrase-has-a-way-forward.md) items 4 and 16.
38. The imported account starts with no passkey. The Account page offers **Add a Passkey**.

    Studio keeps each app name and sets each app to "Connect Again". The Account page lists each app with this notice. Each app must connect again. No grant stays. See [ADR 0110](0110-a-connected-app-signs-each-request-with-its-own-key.md) item 41.

## Rejected Options

- A `podcast:txt` proof token changes the feed. Write access supplies the proof.
- A JSON file for the collection requires a full write for each change.
- PostgreSQL on the server requires tests for two database engines.
- Keeping the first collection in the default data folder gives collections two layouts.
- A switch without a restart can send a background write to a different collection.
- One vault for all collections gives a test collection access to production secrets.
- Protection for "Main collection" can keep data the user wants to remove.
- Automatic switching after deletion of the open collection hides a restart.
- With import and deletion as two steps, two collections can stay after an error.
- Buttons for copy and export below the list are far from their collection.

## Open Points

- Export an account from `studio.musicindex.org`. Import it on the desktop, open a draft and write it. [Operator human checks, B11](../runbooks/operator-human-checks.md#older-checks)
- Open the collection "clean" without a vault and select **Export…**. Make sure that the sheet asks for a passphrase and makes the vault. Import the archive. [Operator human checks, desktop item 16](../runbooks/operator-human-checks.md)
- Try to export a closed collection with no vault. Make sure that the sheet asks to open the collection first. [Operator human checks, desktop item 16](../runbooks/operator-human-checks.md)
- Export HeyCitizen. Make sure that the archive omits removed feeds, for example the folders `Hookah` and `pixelpalace`. [Operator human checks, desktop item 16](../runbooks/operator-human-checks.md)
- Start the app with the computer key and export a collection. Lock the vault and use it again. Open a second collection. Make sure that Studio asks for no passphrase. [Operator human checks, desktop item 9](../runbooks/operator-human-checks.md)

## How This Decision Is Checked

- `crates/core/src/collection.rs` tests refusal of snapshot updates. It tests migration of library paths internal and external to the data folder. It checks the schema version at creation and after a second open. It checks that the shipped migrations in the test stay unchanged. It checks that the database contains the ID of the connector's vault record and excludes the connector secret.
- `crates/core/src/collections.rs` checks a stopped move, deletion of `main`, restart, rename, copy and refusal of delete or replace for the open collection. It tests preservation of the collection when a replacement read fails. It checks for a complete folder after a stop before or after the list write.
- `crates/desktop/src/lib.rs` checks that a held lock stops the move and that `--data-dir` causes no move.
- `crates/desktop-app/src/quit.rs` checks that cancellation clears the pending collection selection. It checks that the selection stays when the switch continues. It checks the switch commands during a write.
- `crates/core/src/account_archive.rs` checks archive contents, the manifest and omission of removed feed folders. It checks the refusal conditions of item 35 for archive versions, schema versions and entries. The tests confirm that Studio leaves no new target folder after a refusal. For invalid entries, the tests also confirm that an existing empty target folder stays empty. For these entries, the tests confirm that no `escape.txt` appears in the parent folder of the target.
- `crates/api/src/collections.rs` compares archive entries and selected file bytes for a collection exported while open and while closed. It checks that the selection stays. It also checks replacement with a good archive and refusal of a bad archive. It checks that a collection with an unreadable feed count stays in the list.
- `crates/api/src/tests.rs` checks the downloaded tar file and its `Content-Disposition` header for `attachment`. It compares the data folder file paths before and after the download. This test cannot find a temporary archive that Studio removes during the download.

  The export and import test exports with server rules and imports into an empty desktop collection. It checks the feed count, vault bytes, library path, audio file, app name and condition, and grant end time. It does not compare all collection rows. The API test checks `422 archive_invalid` for an invalid file.
- `crates/server/src/tests.rs` checks import with an invite, email and Nostr accounts, passkey-only refusal, the archive limit on import and recent unlock for export.
- `crates/api/ui-tests/collectionlist.test.mjs` checks menus, the badge, section actions, availability of "Move Studio", the copy warning and confirmation sheets. It checks omission of an unavailable feed count from the row and confirmation sheets.
- `crates/api/ui-tests/move.test.mjs` checks export notices, the asset check box and the import methods.
- `crates/api/ui-tests/shell.test.mjs` checks the footer row with one and two collections. It checks that a server and a desktop without a collection list have no collection row.
- The four CI checks apply.
- Examine the Data tab at 1280 px and 390 px. In each theme, examine the collection rows, the two open menus and the buttons below the list. Make sure that the full menu shows and that "Move Studio" does not show.
- Examine the footer with one collection and with two collections. Open "Switch Collection" from the footer with one collection and with two collections. Make sure that **Manage Collections…** opens the Data tab of Settings. See [ADR 0242](0242-the-collection-row-of-the-footer-opens-switch-collection.md) items 1 to 4.
- Examine the export sheet with each notice and the import page in each theme. Use 1100 px and 390 px with touch.
- The checks for the operator are in Open Points. The operator completed the "Main collection" deletion and restart check. [Local human checks](../reviews/2026-11-11-local-human-test-findings.md)

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0005 | 1: 1 · 2: 2 · 3: 2 · 4: 1 · Consequences: 2, 6 · Invariants: 3 |
| ADR 0014 | 1: 4, 7 · 2: 4 · 3: 5 · 4: 6 · Consequences: 7 · Invariants: 5, 6 |
| ADR 0149 | 1: 9 · 2: 10, 11 · 3: 11 · 4: 12 · 5: 13 · 6: 13–16. 7: 18 · 8: 19 · 9: 19 · 10: 19 · 11: 21, 33 · 12: 10, 15, 16. 13: 20 · 14: 23 · 15: 24 · 16: 25 · 17: 22 · 18: 18 · 19: 12. Consequences: 18, 19 and the move checks. |
| ADR 0176 | 1: 10, 17, 20 · 2: 16 · 3: 15 · 4: 9 · 5: 17 · 6: 20. 7: 20, 27–30 · 8: 21, 35 · 9: 21, 36 · 10: 13, 15, 16, 26 · 11: 26 · 12: 22. Consequences: 20, 21 · Checks: How This Decision Is Checked. |
| ADR 0183 | 1: 14 · 2: 15 · 3: 16 · 4: 16, 28, 29, 30 · 5: 13 · 6: 15 · 7: 14 · 8: 14. Consequences: 14, 16 · Checks: How This Decision Is Checked. |
| ADR 0262 | 1: 8 · 2: 7 · 3: 13, 15, 16, 26, 27 · 4: 28 · 5: 29 · 6: 30. 7: 31 · 8: 31 · 9: 15, 16, 21, 32, 33 · 10: 34 · 11: 35. 12: 36 · 13: 5, 30, 37, 38 · 14: 38 · 15: 34. Consequences: 8, 29–32, 35, 37, 38 · Checks: Open Points and checks. |
