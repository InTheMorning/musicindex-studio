# Studio v1 Task 338: The Artist Folder Layout, No Lock Box, And A Sign-In Log Line

Findings: [UI findings 173, 175 and 193](../reviews/2026-11-23-ui-findings.md).

Decisions: [ADR 0341](../adr/0341-the-artist-folder-layout-at-the-start-no-lock-box-and-a-log-line-for-a-failed-sign-in.md) items 1 to 12.

Priority: before 0.1.0-rc.41.

Status: built. The main session ran the mechanical checks and the gate. The main session did the visual checks with the release binary in the dark and light themes, at 1280 px and 390 px: the lock section before and after **Remove the Lock**, the Undo mark, the Review line "Locked · Removed" and the File hosts select. The gap before the Undo mark is a correction from the visual check.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Folder layout | extend | crates/core/src/host_layout.rs | The enum `Layout` near line 22, `decode` near line 39, `current` near line 48, and the paths near line 475. |
| Layout select | extend | crates/api/ui/hostcard.js | `LAYOUT_OPTIONS` near line 3. |
| Layout example | extend | crates/api/ui/app.js | The start value of `layoutKind` near line 3622. |
| Settings sections | extend | crates/api/ui/pages.js | `settings` near line 50 lists the section `locked`. |
| Lock section | extend | crates/api/ui/editor.js | `setLocked`, `setLockOwner` and `shown.locked` near lines 3796 to 3835. |
| Undo of a changed field | reuse | crates/api/ui/editor.js | `ChangedMark` near line 921 and `isChangedField` (ADR 0301). |
| Lock help text | extend | crates/api/ui/feedfacts.js | `LOCK_HELP` near line 4. |
| Sign-in failure | extend | crates/server/src/auth.rs | `sign_in_failed` near line 113, and the routes `sign_up`, `sign_in`, `nostr_sign_in`, `nip46_sign_in`, `recovery_sign_in` and `passkey_sign_in`. |

## Rules

1. Read `AGENTS.md`, ADR 0341, ADR 0339 items 22 to 25, ADR 0318 item 21 and ADR 0056 item 8.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Do not change an ADR. Do not make an architecture decision. Stop and report when the ADR does not give an answer.
4. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.

## Changes

### Part A: The Folder Layout (ADR 0341 items 1 to 5)

1. Remove the variant `LabelArtistRelease` from `Layout`. `ArtistRelease` becomes `#[default]`. Give `ArtistRelease` the serde alias `label_artist_release`, so that a kept value reads as `ArtistRelease`.
2. `Layout::Mixed` gives the paths `artist/release`, the same as `ArtistRelease`.
3. `Layout::Found` keeps the `{label}` part of a found pattern.
4. `LAYOUT_OPTIONS` has no row `label_artist_release`. The start value of `layoutKind` in `app.js` is `artist_release`.
5. Change each test that expects `LabelArtistRelease` or `label_artist_release` as the start value. Keep a test of a found label pattern.

### Part B: The Lock (ADR 0341 items 6 to 9)

1. Remove the checkbox `set-locked`, `setLocked`, `setLockOwner` and the field `set-lock-owner`. Remove `LOCK_HELP` when no file uses it.
2. The section `locked` shows only when the draft has `locked`, or when `locked` is a changed place of the draft. Put the condition in `pages.js` or in a pure function, so that a Node test can examine it.
3. When the draft has `locked`: the heading "Lock against import", one line and the button **Remove the Lock**. For the value `yes`, Studio ignores capital letters and spaces. With that value, the line is "This feed asks other platforms not to import it." With a different value, the line is "This feed has a lock tag that does not stop an import." When `locked.owner` has a value, a second line is "Lock owner email: OWNER".
4. **Remove the Lock** sets `locked` to `null` in the draft. Then the section shows the line "The lock is removed from this draft." with `ChangedMark` for the path `locked`. The Undo of `ChangedMark` puts the element back.
5. Make sure that the core writes no `podcast:locked` when `locked` is `None`. Add a `studio-core` test when no test shows it.

### Part C: The Log Line (ADR 0341 items 10 to 12)

1. Add one function in `auth.rs` that writes `studio-server: sign-in failed: method=METHOD code=CODE account=ID` with `eprintln!`. METHOD is `email`, `nostr`, `nip46`, `passkey` or `recovery`. ID is the account ID, or `none`.
2. Use it for each failure response of the sign-in and sign-up routes in the base components table. A refusal by the request limit writes no line.
3. The line has no email address, no public key, no passphrase, no recovery key, no session token and no client address. Do not change a response.
4. Make the text of the line a pure function, so that a test can examine it.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Run `cargo test -p studio-core -p studio-server -p studio-api` and `tools/node --test crates/api/ui-tests/*.test.mjs`.
- Do not run a browser or the desktop app on the display `:0`.

## Acceptance Criteria

Mechanical:

- A `studio-core` test: `current` of a new file host with no feed gives `Layout::ArtistRelease`.
- A `studio-core` test: `decode` of `{"kind":"label_artist_release"}` gives `Layout::ArtistRelease`.
- A `studio-core` test: a found pattern with `{label}` keeps the label folder in the paths.
- A Node test: the options of the layout select are `found`, `artist_release`, `release` and `flat`.
- A Node test: the settings sections have `locked` only for a draft with `locked`, or with `locked` as a changed place.
- A Node test: the lock line for `yes` and for a different value.
- A `studio-core` test: a model with `locked` set to `None` writes no `podcast:locked`.
- A `studio-server` test: the log line for each method, with an account ID and with `none`. The line has no `@` and no `npub`.

`bash tools/gate.sh` passes.

Visual, for the main session, with `tools/drive-ui.mjs`. Use both themes, at 1280 px and 390 px:

- The File hosts page with the select "Folder layout" open.
- The Feed settings page of a feed with `podcast:locked` `yes`, before and after **Remove the Lock**, and the Review of the removal.
- The Feed settings page of a feed with no lock.
