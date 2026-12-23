# musicindex-studio

## What This Project Is

musicindex-studio is a part of the musicindex.org project. It replaces MSP 2.0.
An artist uses it to edit hosted Podcasting 2.0 music feeds directly.
Studio keeps the full collection of feeds for each user, and the method that writes each feed.

Studio has one core and two shells ([ADR 0001](docs/adr/0001-one-core-with-desktop-and-server-shells.md)):

- A desktop shell runs on the artist's machine.
- A server shell lets a host operator run a public service for web users.

The license is AGPL-3.0 ([ADR 0011](docs/adr/0011-agpl-license.md)).

## Where The Work Stands

Studio reads a feed, edits it, writes it to its file host and announces it.

- `studio-core` has the feed model, the secret vault, the collection, the release library, the connectors, the write pipeline and the announcement queue.
- The file hosts are local folder, S3 and R2, SFTP, Blossom, nsite, "Upload it yourself" and a temporary area.
- The feed types are music, music podcast, publisher and playlist. A feed can have live shows.
- `studio-api` gives the JSON API and the UI. `studio-desktop` and `studio-desktop-app` run them on one computer. `studio-server` runs them for many users.
- A connected app can change the live shows of a feed under a grant of the user.

The work is in Phase 12 of the [phase plan](docs/plans/studio-v1-phase-plan.md), the server shell. The deployed version is `v0.1.0-rc.43`.

These parts have an accepted decision and are not built:

- The new GUID for a feed whose GUID a different address holds ([ADR 0357](docs/adr/0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md), tasks 360 and 361). It also needs a Stophammer route.
- The person feed ([ADR 0335](docs/adr/0335-studio-makes-a-person-feed-from-the-page-of-a-person.md), task 319). Its code starts after Stophammer indexes person feeds. The orchestrator session gives that signal.

[ADR 0336](docs/adr/0336-a-read-only-feed-keeps-link-changes-in-its-draft.md) is a proposal. Its items 15 and 19 to 21 are accepted.

These documents give the open work:

| Open work | Document |
| --- | --- |
| Checks that need a person | [Operator human checks](docs/runbooks/operator-human-checks.md) |
| Defects and improvements of the UI | [UI findings](docs/reviews/2026-11-23-ui-findings.md) |
| Open questions of a decision | The open points in its ADR |
| Open questions of the plan | [Phase plan](docs/plans/studio-v1-phase-plan.md) |
| State of one task | Its file in `docs/tasks/` |

[docs/README.md](docs/README.md) is the index of the documents and of the current decisions.

## Layout

| Path | Contents |
| --- | --- |
| `crates/core` | `studio-core`. The feed model is in `feed`, `xml` and `guid`, the write is in `pipeline`, and the vault is in `vault`. The first comment of each module in `crates/core/src` gives its purpose. No HTTP server code and no UI code. |
| `crates/core/tests/corpus` | Published feeds for the round-trip tests. `manifest.json` gives the source URL, the fetch time and the SHA-256 of each file. |
| `crates/api` | `studio-api`: the JSON API over the core, and the UI files in `crates/api/ui/` |
| `crates/api/ui-tests` | The Node tests of the UI model modules ([ADR 0042](docs/adr/0042-ui-models-with-node-tests.md)) |
| `crates/server` | `studio-server`: the server shell. It keeps `server.sqlite` and one user folder for each account. |
| `crates/app-client` | `studio-app-client`: the client of a connected app (ADR 0110). It signs each request with the key of the app. It does not depend on `studio-core`. |
| `crates/desktop` | `studio-desktop`: the desktop shell. It runs the local API and prints the UI address. Its default data folder is the local data folder of the operating system. Its library has the start of the shell, which the app also uses. |
| `crates/desktop-app` | `studio-desktop-app`: the Tauri app "Music Index Studio" ([ADR 0305](docs/adr/0305-shell-and-navigation.md) items 103 to 131). It opens one window on the local API, and it has a tray. |
| `.github/workflows` | `ci.yml` runs the four checks. `server-image.yml` builds the image of `studio-server` from a candidate tag after a passed CI run ([ADR 0066](docs/adr/0066-the-server-ships-as-a-container-image.md)). `desktop-release.yml` builds the desktop archives and installers, and makes a draft GitHub Release from a `v*` tag. Its macOS jobs sign and notarize each macOS file with `tools/macos_release.sh`, and stop before the build when an Apple secret is missing ([ADR 0355](docs/adr/0355-studio-signs-and-notarizes-each-macos-file-and-fails-closed.md)). |
| `packaging/arch` | The PKGBUILD of the desktop app and its desktop file ([ADR 0216](docs/adr/0216-the-linux-packages-of-the-desktop-app.md), [Arch package runbook](docs/runbooks/arch-package.md)). |
| `docs/` | ADRs, plans, tasks, reviews, runbooks, release notes (`docs/releases/`) and research. The index is `docs/README.md`. |
| `tools/drive-ui.mjs` | Drives the UI in headless Chromium for a check. Its header gives the usage. |
| `tools/fit-check.mjs` | The fit check helpers of musicindex ADR 0065 R-FIT-5 and the UI checks of musicindex ADR 0148. It is a copy from musicindex-lib. Do not change it in this repository. |
| `tools/vendor/axe-core` | axe-core 4.14.1 (MPL-2.0), a copy from musicindex-lib. Only `tools/drive-ui.mjs` injects it into a page, and the UI does not load it (musicindex ADR 0148 R-UICHECK-3, [ADR 0016](docs/adr/0016-ui-without-a-build-step.md)). Do not change it in this repository. |
| `tools/control-labels.json` | The term list of the control labels (musicindex ADR 0148 R-UICHECK-2). The walk fails on a control name that the list forbids, and it reports each name that the list does not have. |
| `tools/ui-baseline.json` | The baseline list of the UI checks (musicindex ADR 0148 R-UICHECK-4 items 4 to 7). The walk fails on a critical or serious axe finding, a control with no name or a low-contrast finding that the list does not have. A fix removes its entry in the same commit. A new entry gives its cause. |
| `tools/ui-gate-merge.mjs` | Compares the gate findings of many walk cases with the baseline list (musicindex ADR 0148 R-UICHECK-4). It reads `ui-gate.json` from each output folder. It fails on a new gate finding, and it names each entry that no case found. |
| `tools/macos_release.sh` | Signs, notarizes and verifies the macOS files of a desktop release on a macOS runner ([ADR 0355](docs/adr/0355-studio-signs-and-notarizes-each-macos-file-and-fails-closed.md)). |
| `tools/release_desktop.py` | Gives the version, packages a desktop archive, runs its smoke test and writes `SHA256SUMS.txt`. The release workflow uses it ([desktop release runbook](docs/runbooks/desktop-release.md)). |
| `tools/release-candidate.sh` | Sets the version, pushes `main`, waits for CI, pushes the tag, waits for the server image and runs `tools/deploy-server.sh`. Its header gives the steps. A second run continues after the last completed step. |
| `tools/check-fit-walk.sh` | Examines the line "Fit walk: pass at SHA" of the notes file of a candidate. `tools/release-candidate.sh` runs it ([ADR 0329](docs/adr/0329-each-page-fits-the-window-and-a-candidate-needs-a-page-walk.md)). |
| `tools/gate.sh` | The commit gate: the four checks of CI, the ADR link guard and `tools/check-doc-links.py`. |
| `tools/check-doc-links.py` | Examines each relative Markdown link in `docs/` and `AGENTS.md`. It fails on a link to a file that does not exist. |
| `tools/deploy-server.sh` | Deploys a release candidate of `studio-server` to the VPS ([ADR 0066](docs/adr/0066-the-server-ships-as-a-container-image.md)). It reads the host and the folder from the environment or from `.studio-dev/deploy.env`. |
| `tools/pages.json`, `tools/sheets.json` | The list of each page and the list of each sheet, dialog and popover. `tools/drive-ui.mjs` opens each entry for the fit walk ([ADR 0329](docs/adr/0329-each-page-fits-the-window-and-a-candidate-needs-a-page-walk.md), [ADR 0214](docs/adr/0214-each-sheet-fits-the-window-and-the-walk-opens-it.md)). |
| `tools/tutorial-walk` | The scripts of the tutorial walks. Its `README.md` gives the usage. |
| `tools/node` | Runs a pinned Node.js from `.studio-dev/tools/` ([ADR 0042](docs/adr/0042-ui-models-with-node-tests.md)). |

## Commands

`tools/gate.sh` is the commit gate. It must pass before each commit. It runs six checks:

- `cargo fmt`, `cargo clippy` and the Rust tests
- The Node tests of the UI models ([ADR 0042](docs/adr/0042-ui-models-with-node-tests.md))
- The ADR link guard of the `project-baseline` skill, which is not in this repository
- `tools/check-doc-links.py`

CI runs only the first four checks. `rust-toolchain.toml` pins the Rust version, and CI uses the same version ([ADR 0049](docs/adr/0049-the-rust-toolchain-is-pinned.md)).

```sh
tools/gate.sh
```

`tools/node` gets a pinned Node.js into `.studio-dev/tools/` at its first run. It runs the Node tests and `tools/drive-ui.mjs`.

Run Studio locally. The command prints the UI address with its access token:

```sh
cargo run -p studio-desktop -- --data-dir .studio-dev/data
```

`--musicindex URL` selects a different musicindex API, such as a local test server.

Keep development and check data in `.studio-dev/` at the repository root. Git ignores this folder. Do not use `/tmp` for it.

## Design Philosophy

- Studio connects to hosts. It does not host files. The user can move files between hosts at any time ([ADR 0299](docs/adr/0299-feed-moves-and-retirement.md) items 1 to 4).
- The user controls the secrets. Only the user can open the vault. Under a feed grant, the key of a connected app that the grant names opens a grant vault with one host secret ([ADR 0003](docs/adr/0003-user-unlocked-secret-vault.md), [ADR 0058](docs/adr/0058-grant-vaults-and-connected-apps-on-the-server.md), [ADR 0110](docs/adr/0110-a-connected-app-signs-each-request-with-its-own-key.md)).
- Feed identity does not change. Studio keeps the feed GUID and each item GUID ([ADR 0325](docs/adr/0325-feed-types-and-feed-identity.md)). Studio changes a feed GUID on its own at one time only: a placeholder GUID gets the real GUID ([ADR 0122](docs/adr/0122-a-new-user-starts-with-a-default-file-host.md) item 8). Each other GUID change stops at the write until the user types the feed title. The one exception is a GUID change of the Inbox repair, which is not built yet ([ADR 0357](docs/adr/0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md) items 18 and 19). An outside GUID change gives a Warning with **Put Back** and **Keep the New GUID** ([ADR 0249](docs/adr/0249-studio-strongly-discourages-a-feed-guid-change.md)).
- No write occurs without a diff that the user has seen, or a change that a feed grant of the user covers ([ADR 0007](docs/adr/0007-draft-diff-write-and-announce.md), [ADR 0328](docs/adr/0328-a-feed-grant-lets-an-app-manage-the-live-items-of-a-feed.md)).
- Studio uses the musicindex.org "Afterglow" visual direction ([ADR 0010](docs/adr/0010-studio-uses-the-afterglow-direction.md)).
- musicindex ADR 0021, ADR 0022, ADR 0026, ADR 0028, ADR 0068, ADR 0080 and ADR 0085 own the interface rules that musicindex.org, Studio and HitIt share. They replace parts of ADR 0010, ADR 0029 and ADR 0037, and ADR 0010 names each part. A change to a shared rule needs a record in `../musicindex`.
- The words that Studio shows for feed data come from `../musicindex/docs/glossary.md` (musicindex ADR 0087, [ADR 0244](docs/adr/0244-studio-reads-the-fee-value-of-musicindex-adr-0088.md) item 4). Studio keeps its own feed reader, and it reads `fee` as musicindex ADR 0093 R-FEED-6 gives.
- The app HitIt had the name v4vmm. In old records, v4vmm and `../v4vmm` mean HitIt and `../HitIt`.

## Working Rules

Each rule below names its owner, and this file makes no rule. Read the owner before a change in its area.

Durable rules:

- The core holds each feed rule, and it has no HTTP server code and no UI code ([ADR 0002](docs/adr/0002-rust-core-json-api-browser-ui.md)).
- The UI has no copy of a feed rule. An edit aid gives only a start value or a display value ([ADR 0065](docs/adr/0065-the-core-applies-each-feed-rule.md)). No test can tell a feed rule from an edit aid. Thus each UI task packet has the constraint "No feed rule in the UI (ADR 0065)". Its review examines each new UI function that changes the model.
- A connector gets its secrets from the vault only. No secret goes into a log, an API answer or the collection database ([ADR 0003](docs/adr/0003-user-unlocked-secret-vault.md), [ADR 0006](docs/adr/0006-connectors-and-the-v1-set.md)).
- A write to a host goes only through `pipeline::write_draft`. It needs the ID of an approved diff, or of a diff that a feed grant covers ([ADR 0007](docs/adr/0007-draft-diff-write-and-announce.md), [ADR 0015](docs/adr/0015-connector-interface-and-write-pipeline.md), [ADR 0328](docs/adr/0328-a-feed-grant-lets-an-app-manage-the-live-items-of-a-feed.md)).
- A read and a write with no edit give the same bytes, and the writer changes only the elements that the user changed ([ADR 0325](docs/adr/0325-feed-types-and-feed-identity.md), [ADR 0012](docs/adr/0012-lossless-tree-with-a-typed-model.md), [ADR 0127](docs/adr/0127-a-changed-feed-gets-a-new-build-date.md), [ADR 0265](docs/adr/0265-a-changed-feed-names-studio-as-its-generator.md)).
- The UI has no build step and loads no script, style, font or frame from another server ([ADR 0016](docs/adr/0016-ui-without-a-build-step.md), [ADR 0109](docs/adr/0109-images-and-audio-load-from-their-hosts.md)).
- UI logic that a test examines is in a model module with no Preact and no browser state ([ADR 0042](docs/adr/0042-ui-models-with-node-tests.md)).
- Each local `/api/` request needs the access token and a loopback `Host`. Only `/app/v1/` takes the signed event of a connected app ([ADR 0305](docs/adr/0305-shell-and-navigation.md) items 1 to 13, [ADR 0110](docs/adr/0110-a-connected-app-signs-each-request-with-its-own-key.md)).
- A secret value stays hidden until the user selects its eye button ([ADR 0078](docs/adr/0078-a-secret-value-stays-hidden-until-the-user-shows-it.md)).
- Each place that edits one type of value uses the picker of that type ([ADR 0123](docs/adr/0123-one-type-of-value-has-one-picker.md)).
- Each function works from the keyboard ([ADR 0010](docs/adr/0010-studio-uses-the-afterglow-direction.md)).
- An error uses the `--error` token, not an entity color ([ADR 0018](docs/adr/0018-passphrase-strength-and-error-color.md)).
- Each control size and each text size is a token of the shared rules (musicindex ADR 0068 R-SCALE-4, R-TARGET-1 and R-TYPE-1).
- The type dot and the entity colors follow musicindex ADR 0032 R-DOT-1. `crates/api/ui/assets/tokens.json` changes only as a copy from `../musicindex-assets` (R-DOT-2).
- A confirmation is a sheet of Studio, never the browser box `confirm()` (musicindex ADR 0085 R-CONFIRM-1).
- A destructive button is the first button of its row (musicindex ADR 0064 R-ACT-8 to R-ACT-12, [ADR 0193](docs/adr/0193-a-destructive-button-is-the-first-button-of-its-row.md)).
- A button label uses title case, and each other text uses sentence case (musicindex ADR 0085 R-CASE-1).
- Each labeled button has one of the roles of [ADR 0037](docs/adr/0037-button-roles.md).
- A list shows each entry as one summary line, and one entry is open at a time ([ADR 0028](docs/adr/0028-summary-lines-and-one-open-entry.md)).
- The editor has a maximum of three background levels ([ADR 0305](docs/adr/0305-shell-and-navigation.md) items 55 to 60). CI has no browser. Thus the visual check of each UI packet runs `$edges()` of `tools/drive-ui.mjs` before the commit.
- Each section of a page has a tier, and `crates/api/ui/pages.js` gives the sections in the sequence of their tiers ([ADR 0305](docs/adr/0305-shell-and-navigation.md) items 61 to 70).

Situational rules. An agent can make the opposite choice by mistake for each one:

- The network guard: with the network policy `Public`, no connection goes to a private, loopback or reserved address ([ADR 0057](docs/adr/0057-the-private-network-guard-of-the-server.md)).
- No test sends a request to a host outside the computer ([ADR 0045](docs/adr/0045-phase-9-crates-test-servers-and-host-forms.md)).
- A `manual` file host writes nothing. The person uploads, and Studio verifies the bytes at each address ([ADR 0293](docs/adr/0293-a-file-host-for-an-upload-by-hand.md)).
- Studio deletes nothing on a host before each new file passes the confirmation ([ADR 0043](docs/adr/0043-phase-9-connectors-and-the-interface-change.md)). A move keeps each old copy until the user reviews its deletion ([ADR 0299](docs/adr/0299-feed-moves-and-retirement.md) items 76 to 94).
- The core refuses a write with a bad move link, and the user has no override ([ADR 0299](docs/adr/0299-feed-moves-and-retirement.md) items 28 to 55).
- Studio puts a People value into a feed only after a button of the user ([ADR 0280](docs/adr/0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md)). The module `people` writes no feed ([ADR 0332](docs/adr/0332-people.md) items 1 to 3).
- A new field of a person states that it holds no secret ([ADR 0108](docs/adr/0108-people-data-at-rest-stays-plain.md)).
- An address comparison uses the plain address, with no OP3 prefix ([ADR 0076](docs/adr/0076-an-op3-switch-on-feed-settings.md)).
- A changed value keeps the escape form of its source ([ADR 0115](docs/adr/0115-a-changed-value-keeps-the-escape-form-of-its-source.md)).
- Studio writes a Nostr key only in the two forms of [ADR 0074](docs/adr/0074-nostr-keys-for-artists-labels-and-contributors.md), after a selection by the user.
- Undo covers the edits before Write or Save. A write, a podping and a Nostr publish have no undo ([ADR 0227](docs/adr/0227-undo-and-redo.md)).
- The desktop app gives the page no Tauri command ([ADR 0305](docs/adr/0305-shell-and-navigation.md) item 134).
- A text says "release" for a music feed ([ADR 0274](docs/adr/0274-a-text-names-a-music-feed-a-release.md)), "file host" for a connector ([ADR 0305](docs/adr/0305-shell-and-navigation.md) items 22 to 25), "Publisher" for the role `hosting` ([ADR 0345](docs/adr/0345-catalog-and-overview.md)) and "Music Index" for the product ([ADR 0152](docs/adr/0152-text-names-the-product-music-index.md)).
- A copy of `../mi-studio` code is not permitted ([ADR 0001](docs/adr/0001-one-core-with-desktop-and-server-shells.md)).

Read the owners of an area before a change in it:

| Area | Owners |
| --- | --- |
| Vault, unlock and keys | [ADR 0013](docs/adr/0013-vault-format-and-cryptography.md), [ADR 0018](docs/adr/0018-passphrase-strength-and-error-color.md), [ADR 0104](docs/adr/0104-key-material-stays-off-the-disk.md), [ADR 0106](docs/adr/0106-a-sensitive-account-change-needs-a-recent-unlock.md), [ADR 0142](docs/adr/0142-a-user-selects-the-time-before-the-vault-locks.md), [ADR 0235](docs/adr/0235-the-desktop-app-can-open-the-vault-from-the-keyring-of-the-computer.md), [ADR 0340](docs/adr/0340-the-desktop-keyring-is-enough-and-a-lost-passphrase-has-a-way-forward.md) |
| Server, sign-in and accounts | [ADR 0004](docs/adr/0004-server-sign-in-with-nostr-or-email.md), [ADR 0056](docs/adr/0056-server-sign-in-methods-and-vault-wrappers.md), [ADR 0057](docs/adr/0057-the-private-network-guard-of-the-server.md), [ADR 0066](docs/adr/0066-the-server-ships-as-a-container-image.md), [ADR 0204](docs/adr/0204-feed-files-moves-and-the-server.md), [ADR 0262](docs/adr/0262-a-user-can-export-and-import-an-account.md), [ADR 0341](docs/adr/0341-the-artist-folder-layout-at-the-start-no-lock-box-and-a-log-line-for-a-failed-sign-in.md), [ADR 0347](docs/adr/0347-each-sign-in-opens-the-vault-and-a-failed-sign-in-names-the-other-methods.md) |
| Connected apps and grants | [ADR 0058](docs/adr/0058-grant-vaults-and-connected-apps-on-the-server.md), [ADR 0110](docs/adr/0110-a-connected-app-signs-each-request-with-its-own-key.md), [ADR 0327](docs/adr/0327-publisher-feeds-announcements-and-show-grants.md), [ADR 0328](docs/adr/0328-a-feed-grant-lets-an-app-manage-the-live-items-of-a-feed.md) |
| File hosts and connectors | [ADR 0006](docs/adr/0006-connectors-and-the-v1-set.md), [ADR 0043](docs/adr/0043-phase-9-connectors-and-the-interface-change.md), [ADR 0045](docs/adr/0045-phase-9-crates-test-servers-and-host-forms.md), [ADR 0293](docs/adr/0293-a-file-host-for-an-upload-by-hand.md), [ADR 0348](docs/adr/0348-a-file-host-edit-moves-the-folder-or-the-public-address-of-its-feeds.md), [ADR 0352](docs/adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md), [ADR 0354](docs/adr/0354-a-file-host-has-setup-steps-a-test-list-and-a-full-backup.md), [ADR 0359](docs/adr/0359-the-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md), [ADR 0360](docs/adr/0360-a-temporary-area-with-a-final-address-and-the-feeds-below-a-public-address.md) |
| Library, files and imports | [ADR 0026](docs/adr/0026-import-music-files-through-the-draft.md), [ADR 0287](docs/adr/0287-library-and-file-operations.md), [ADR 0342](docs/adr/0342-the-feed-file-is-in-the-release-folder-and-an-imported-file-gets-a-short-name.md), [ADR 0351](docs/adr/0351-a-replaced-audio-file-keeps-its-address-and-the-track-menu-offers-the-replacement.md) |
| Write, Review and results | [ADR 0007](docs/adr/0007-draft-diff-write-and-announce.md), [ADR 0015](docs/adr/0015-connector-interface-and-write-pipeline.md), [ADR 0114](docs/adr/0114-the-review-shows-the-changes-in-words-and-marks-the-changed-part-of-a-line.md), [ADR 0217](docs/adr/0217-a-new-artist-sees-the-result-of-a-write-the-payment-types-and-an-undo-of-a-merge.md), [ADR 0222](docs/adr/0222-errors-give-a-step-terms-get-a-hint-and-the-first-run-has-two-stages.md), [ADR 0245](docs/adr/0245-review-repairs-short-addresses-and-offers-the-people-values.md), [ADR 0251](docs/adr/0251-review-writes-the-two-sides-of-a-changed-link.md), [ADR 0271](docs/adr/0271-a-page-link-in-review.md) |
| Announcements | [ADR 0136](docs/adr/0136-one-announcement-choice-at-the-write.md), [ADR 0189](docs/adr/0189-a-move-sends-one-podping-of-the-old-address.md), [ADR 0327](docs/adr/0327-publisher-feeds-announcements-and-show-grants.md) |
| Changes from outside and merges | [ADR 0129](docs/adr/0129-a-draft-takes-a-change-of-the-hosted-file.md), [ADR 0288](docs/adr/0288-studio-takes-each-change-from-outside-at-the-start.md), [ADR 0315](docs/adr/0315-only-a-conflict-from-outside-gives-a-notice.md), [ADR 0343](docs/adr/0343-studio-checks-each-feed-compares-the-public-feed-by-date-and-names-its-writer.md) |
| Feed check | [ADR 0309](docs/adr/0309-a-support-link-needs-an-address.md), [ADR 0316](docs/adr/0316-the-feed-check-reads-at-page-open-and-show-needs-a-row.md), [ADR 0326](docs/adr/0326-feed-check.md) |
| Feed identity and GUIDs | [ADR 0122](docs/adr/0122-a-new-user-starts-with-a-default-file-host.md), [ADR 0249](docs/adr/0249-studio-strongly-discourages-a-feed-guid-change.md), [ADR 0325](docs/adr/0325-feed-types-and-feed-identity.md), [ADR 0357](docs/adr/0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md) |
| Move, copy, retire and delete | [ADR 0285](docs/adr/0285-a-release-that-was-never-written-is-discarded.md), [ADR 0291](docs/adr/0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md), [ADR 0292](docs/adr/0292-a-copy-names-a-missing-recipient-brought-files-get-track-names-and-the-sheet-line-names-the-change.md), [ADR 0299](docs/adr/0299-feed-moves-and-retirement.md), [ADR 0300](docs/adr/0300-the-retire-rows-the-section-retire-and-remove-and-the-file-list-of-a-delete.md), [ADR 0346](docs/adr/0346-a-copy-finds-the-fee-of-the-source-host-a-hidden-feed-waits-for-no-read-and-a-removed-feed-leaves-no-folder.md), [ADR 0349](docs/adr/0349-retire-and-remove-is-the-last-section-of-settings-and-the-row-menu-opens-it.md) |
| Undo and changed fields | [ADR 0227](docs/adr/0227-undo-and-redo.md), [ADR 0228](docs/adr/0228-undo-in-the-bar-a-notice-that-stays-and-the-rc28-check-findings.md), [ADR 0301](docs/adr/0301-a-changed-field-has-an-undo-button.md), [ADR 0320](docs/adr/0320-the-undo-of-a-delete-is-in-the-top-row-of-the-bar.md) |
| Shell, navigation and narrow layout | [ADR 0337](docs/adr/0337-one-file-host-dropdown-in-the-start-sheet-and-arrow-keys-in-each-menu.md), [ADR 0214](docs/adr/0214-each-sheet-fits-the-window-and-the-walk-opens-it.md), [ADR 0242](docs/adr/0242-the-collection-row-of-the-footer-opens-switch-collection.md), [ADR 0305](docs/adr/0305-shell-and-navigation.md), [ADR 0317](docs/adr/0317-secondary-feed-buttons-are-icons-in-the-narrow-layout.md), [ADR 0318](docs/adr/0318-the-shell-and-the-editor-pages.md), [ADR 0319](docs/adr/0319-a-menu-holds-the-podping-actions-and-the-tab-row-holds-the-page-menu.md), [ADR 0329](docs/adr/0329-each-page-fits-the-window-and-a-candidate-needs-a-page-walk.md) |
| Editor pages, tabs and fields | [ADR 0157](docs/adr/0157-the-page-tabs-are-a-segmented-control.md), [ADR 0197](docs/adr/0197-the-tabs-and-the-field-rows-follow-the-editor-column.md), [ADR 0281](docs/adr/0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md), [ADR 0306](docs/adr/0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md), [ADR 0312](docs/adr/0312-the-first-tab-of-a-release-groups-its-fields-by-what-they-describe.md), [ADR 0313](docs/adr/0313-hide-from-apps-is-in-the-feed-section-and-a-track-groups-its-fields.md), [ADR 0314](docs/adr/0314-each-group-is-its-own-block.md) |
| Catalog, Overview and publisher links | [ADR 0164](docs/adr/0164-the-releases-of-a-publisher-feed-have-an-add-row.md), [ADR 0256](docs/adr/0256-a-release-starts-on-the-page-of-its-artist.md), [ADR 0257](docs/adr/0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md), [ADR 0296](docs/adr/0296-one-release-list-catalog-count-words-an-artist-in-each-place-the-overview-bar-and-the-track-handle.md), [ADR 0333](docs/adr/0333-studio-shows-the-four-link-states-of-musicindex-adr-0143.md), [ADR 0344](docs/adr/0344-one-menu-adds-a-group-of-releases-to-an-artist-page.md), [ADR 0345](docs/adr/0345-catalog-and-overview.md), [ADR 0358](docs/adr/0358-a-feed-of-the-collection-stores-its-other-roles.md) |
| Start, Welcome and Add pages | [ADR 0072](docs/adr/0072-add-a-feed-opens-from-releases.md), [ADR 0122](docs/adr/0122-a-new-user-starts-with-a-default-file-host.md), [ADR 0212](docs/adr/0212-the-add-pages.md), [ADR 0338](docs/adr/0338-the-welcome-page-and-the-first-steps.md), [ADR 0350](docs/adr/0350-one-found-list-in-the-card-and-a-feed-that-needs-a-step-in-the-page-search-and-the-menu.md), [ADR 0359](docs/adr/0359-the-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) |
| Inbox | [ADR 0331](docs/adr/0331-a-request-to-confirm-a-link-uses-the-contact-ways-of-the-other-feed.md), [ADR 0334](docs/adr/0334-an-inbox-row-tells-who-sent-the-claim-and-people-rows-show-their-pages.md), [ADR 0356](docs/adr/0356-the-inbox.md), [ADR 0357](docs/adr/0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md) |
| People | [ADR 0108](docs/adr/0108-people-data-at-rest-stays-plain.md), [ADR 0132](docs/adr/0132-a-person-can-be-part-of-many-artists-and-labels.md), [ADR 0153](docs/adr/0153-the-people-list-has-a-sort-and-names-sort-with-numbers.md), [ADR 0276](docs/adr/0276-a-person-has-one-list-of-nostr-keys.md), [ADR 0279](docs/adr/0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md), [ADR 0280](docs/adr/0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md), [ADR 0294](docs/adr/0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md), [ADR 0332](docs/adr/0332-people.md) |
| Page of a person | [ADR 0116](docs/adr/0116-the-page-of-a-person-has-save-and-discard.md), [ADR 0117](docs/adr/0117-the-page-of-a-person-finds-values-on-musicindex.md), [ADR 0118](docs/adr/0118-member-of-offers-a-credit-on-the-artist-feed.md), [ADR 0139](docs/adr/0139-the-default-address-is-on-its-row.md), [ADR 0140](docs/adr/0140-a-credit-name-shows-where-it-is-used.md), [ADR 0143](docs/adr/0143-a-feed-row-names-the-tracks-of-a-person.md), [ADR 0146](docs/adr/0146-link-words-already-marks-and-credit-edits.md), [ADR 0159](docs/adr/0159-a-person-can-link-to-a-page-on-music-index.md), [ADR 0163](docs/adr/0163-one-sheet-finds-and-links-a-page-on-music-index.md), [ADR 0194](docs/adr/0194-the-nickname-saves-at-once-and-the-update-sheet-selects-each-value.md), [ADR 0196](docs/adr/0196-a-person-keeps-a-list-of-pictures-and-websites-with-a-default.md), [ADR 0272](docs/adr/0272-add-to-a-person-write-the-key-and-start-with-what-studio-found.md) |
| Sheets that add a value | [ADR 0112](docs/adr/0112-a-credit-role-comes-from-a-list.md), [ADR 0137](docs/adr/0137-the-people-list-fills-nostr-keys-and-open-entries.md), [ADR 0141](docs/adr/0141-the-form-of-add-a-wallet-comes-first.md), [ADR 0144](docs/adr/0144-recipients-use-one-picker-and-sort-by-split.md), [ADR 0145](docs/adr/0145-each-sheet-that-adds-a-value-has-one-layout.md), [ADR 0147](docs/adr/0147-the-nostr-and-artwork-rows-show-a-preview.md) |
| Recipients, wallets and splits | [ADR 0096](docs/adr/0096-add-to-an-artist-or-label.md), [ADR 0097](docs/adr/0097-studio-suggests-the-lightning-address-of-a-wallet.md), [ADR 0138](docs/adr/0138-the-names-of-a-wallet-address-and-the-correction-of-a-wrong-key.md), [ADR 0207](docs/adr/0207-recipients-change-sets-and-wallets.md), [ADR 0223](docs/adr/0223-a-split-in-shares-or-percent-a-release-search-and-one-tap-on-a-phone.md), [ADR 0289](docs/adr/0289-the-only-recipient-of-a-block-starts-with-the-split-100.md), [ADR 0290](docs/adr/0290-durations-from-the-files-undo-in-the-bar-paid-addresses-first-and-a-shorter-catalog-review.md) |
| Search | [ADR 0151](docs/adr/0151-the-search-fields-read-the-shared-query-text.md), [ADR 0154](docs/adr/0154-the-search-fields-have-a-field-list.md), [ADR 0160](docs/adr/0160-the-field-list-shows-the-placeholder-of-a-text-field.md), [ADR 0268](docs/adr/0268-a-track-has-its-own-support-links-and-a-feed-has-recommended-music.md), [ADR 0298](docs/adr/0298-a-page-search-has-three-groups-and-a-found-release-says-what-it-gives.md) |
| Tracks, dates and audio facts | [ADR 0023](docs/adr/0023-web-addresses-and-audio-file-facts.md), [ADR 0080](docs/adr/0080-the-season-of-a-track-is-an-experimental-disc-setting.md), [ADR 0081](docs/adr/0081-a-position-menu-sets-the-sequence-of-a-list.md), [ADR 0093](docs/adr/0093-dates-and-times-use-a-picker-in-local-time.md), [ADR 0094](docs/adr/0094-a-duration-is-edited-as-minutes-and-seconds.md), [ADR 0130](docs/adr/0130-the-facts-of-an-audio-file-stay-locked.md), [ADR 0304](docs/adr/0304-each-track-has-a-date-the-feed-check-examines-dates-and-the-end-of-a-show-sets-its-end-time.md), [ADR 0310](docs/adr/0310-the-time-of-a-date-field-is-two-select-menus.md) |
| Artwork, file drops and UI scale | [ADR 0070](docs/adr/0070-a-cover-opens-the-artwork-sheet.md), [ADR 0125](docs/adr/0125-each-file-target-shows-that-it-takes-a-drop.md), [ADR 0134](docs/adr/0134-a-ui-scale-and-larger-release-tiles.md) |
| Live shows and podcasts | [ADR 0308](docs/adr/0308-a-live-show-has-no-recording.md), [ADR 0323](docs/adr/0323-a-live-item-has-a-socket-io-and-a-music-index-live-value.md), [ADR 0324](docs/adr/0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md), [ADR 0353](docs/adr/0353-a-live-item-has-an-alternate-enclosure-for-its-stream.md) |
| Words and links to Music Index | [ADR 0152](docs/adr/0152-text-names-the-product-music-index.md), [ADR 0155](docs/adr/0155-the-sort-menu-names-both-directions.md), [ADR 0220](docs/adr/0220-a-release-page-links-its-page-on-music-index.md), [ADR 0274](docs/adr/0274-a-text-names-a-music-feed-a-release.md) |
| Desktop app and its packages | [ADR 0149](docs/adr/0149-the-desktop-app-has-many-collections.md), [ADR 0216](docs/adr/0216-the-linux-packages-of-the-desktop-app.md), [ADR 0305](docs/adr/0305-shell-and-navigation.md), [ADR 0355](docs/adr/0355-studio-signs-and-notarizes-each-macos-file-and-fails-closed.md) |
| Release candidate and its notes | [ADR 0100](docs/adr/0100-each-release-candidate-has-a-notes-file.md), [ADR 0236](docs/adr/0236-the-release-notes-are-for-testers-and-the-operator-checks-are-in-a-review-file.md), [ADR 0329](docs/adr/0329-each-page-fits-the-window-and-a-candidate-needs-a-page-walk.md) |
| README and user guide | [ADR 0188](docs/adr/0188-the-readme-is-a-landing-page-for-an-artist.md), [ADR 0237](docs/adr/0237-the-readme-shows-a-few-screenshots-in-the-dark-theme.md) |

Work on a task ([ADR 0361](docs/adr/0361-the-working-rules-of-a-task.md)):

- A UI task is built only after the agent walks each changed screen with `tools/drive-ui.mjs`, reads each screenshot and corrects each defect.
- Before a finding closes, the agent searches for the same defect on the other screens, sheets and menus, and corrects each occurrence.
- Before each commit that changes code, a different model reviews the diff. The agent also reads the diff and runs the gate.
- One task is in work at a time.
- A walk finding, a defect correction or a choice on one field gets an "Operator choice" line, not a new ADR.
- A task adds no history to this file or to `docs/README.md`.
- A task file holds the base components table, the work and the acceptance criteria, and no ADR text.
- A change of a current ADR edits its text in place.
- A report is short: what changed, what the agent checked and what needs a person.

Documentation:

- `README.md` is a landing page for an artist ([ADR 0188](docs/adr/0188-the-readme-is-a-landing-page-for-an-artist.md), [ADR 0237](docs/adr/0237-the-readme-shows-a-few-screenshots-in-the-dark-theme.md)). Only `docs/user-guide/README.md` lists the guide pages.
- `docs/README.md` is the index of the documents and the current ADRs. Add each new document to it in the same change.

## Reference Material

- Research: `../musicindex-research`. It is private. Do not copy text that has a private notice.
- Visual direction: `../musicindex`, musicindex ADR 0067 items 19 to 49, and `search.html`.
- Shared interface rules: musicindex ADR 0021, ADR 0022, ADR 0026, ADR 0028, ADR 0068, ADR 0080, ADR 0085, ADR 0087 and ADR 0093. Shown words: `../musicindex/docs/glossary.md`. Shared assets and tokens: `../musicindex-assets` (musicindex ADR 0022).
- Feed API: Stophammer, through `../musicindex/api.json`.
- MSP 2.0: `../MSP-2.0`.
