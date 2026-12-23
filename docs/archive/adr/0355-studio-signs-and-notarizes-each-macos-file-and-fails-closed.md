> Archived: superseded by [ADR 0387](../../adr/0387-process-packages-and-releases.md) on 2026-12-23. ADR 0387 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0355: Studio Signs And Notarizes Each macOS File, And Fails Closed

- Status: Superseded by ADR 0387
- Date: 2026-12-20
- Owner: operator
- Accepted: 2026-12-20. The operator asked, through the orchestrator session, that each Apple build is signed and notarized. The orchestrator gave items 1 to 4 and the limits.
- Technical choices: the items marked "Technical choice" are choices of the main session. The operator can change each choice.
- Uses: [ADR 0066](0066-the-server-ships-as-a-container-image.md) for the release candidate script. [ADR 0100](0100-each-release-candidate-has-a-notes-file.md) for the text of a draft. The archived [ADR 0124](0124-the-desktop-app-is-a-tauri-window-on-the-local-api.md) for the DMG and the desktop archives.
- Bar: difficult to change later, because macOS keys the permissions of an app on its identifier and its signature. An agent can make the opposite choice by mistake: the Tauri configuration had the ad hoc identity `-`, and Tauri skips notarization with only a warning when a credential is missing.

## Context

On 2026-12-20, `crates/desktop-app/tauri.conf.json` had the ad hoc identity `-`. The workflow `desktop-release.yml` built the DMG with no signature step and no notarization step. The bare binary `studio-desktop` of each macOS archive had no signature. The text of each draft told the person to select **Open Anyway** in macOS.

The Tauri bundler (source of 2026-12-20) does these steps when it has an identity and the credentials:

- It signs the app with the hardened runtime. It does not give `--timestamp` to `codesign`.
- It notarizes the app and staples the ticket. It does not examine the result of the staple.
- It signs the DMG. It does not notarize or staple the DMG.
- When a notary credential is missing, it writes a warning and continues without notarization.
- When the build asks only for the DMG, it deletes the app after it makes the DMG. Thus the workflow asks for `app,dmg`.

The operator has no Apple Developer Program account yet. Until the operator has one, the repository has no Apple secret.

## Decision

1. Each macOS file of a release has a Developer ID Application signature of the team, with a secure timestamp. The app and `studio-desktop` use the hardened runtime and do not have the entitlement `get-task-allow`. An entitlement comes only with a feature that needs it. Today the app has no entitlement. The job selects the identity by its SHA-1 hash. When the certificate file has more than one valid identity of the team, the job selects the one that expires last.
2. The notary credential of Studio is an app-specific password with the name "Studio notary". It is only for Studio. No other product uses it, and Studio uses the password of no other product. The job keeps it in a temporary keychain as the profile `Studio-notary`.
3. Fail closed. Before the build, a macOS job stops when one of the five secrets `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_ID`, `APPLE_PASSWORD` and `APPLE_TEAM_ID` is missing. The message names each missing secret and the runbook section. No macOS file that is not signed and notarized goes to a release.
4. After the build, the job verifies each macOS file. A failed check stops the job:
   - `codesign --verify --deep --strict` with the requirement `identifier "ID" and anchor apple generic and certificate leaf[subject.OU] = "TEAM"`.
   - A secure timestamp. For code, the hardened runtime and no `get-task-allow`.
   - The notary service gives the status `Accepted`.
   - The app: `xcrun stapler validate` and `spctl --assess --type execute`.
   - The DMG: the job signs it again with a timestamp, notarizes it and staples it. Then `xcrun stapler validate` and `spctl --assess --type open --context context:primary-signature`. The app in the DMG has the signature and the stapled ticket.
5. The identifier of the app stays `org.musicindex.studio`. Technical choice: `studio-desktop` has the identifier `org.musicindex.studio.desktop`, and the DMG has `org.musicindex.studio.dmg`.
6. Technical choice: the job also signs and notarizes the bare binary `studio-desktop` of the macOS archive. A bare binary cannot hold a stapled ticket, so macOS asks Apple for the ticket at the first start.
7. The text of a draft says that the macOS files are signed and notarized. It has no **Open Anyway** step.
8. Technical choice: the steps are in `tools/macos_release.sh`. The workflow calls one command of the script for each step.

## Consequences

- Until the operator adds the five secrets, the two macOS jobs stop at item 3. The draft job needs all build jobs, so a tag makes no desktop draft. The Linux and Windows files stay available as the workflow artifacts of the run. This is the result of item 3 that the orchestrator asked for. Open for the operator: a draft without the macOS files until the Apple account exists.
- Each macOS job sends three files to the notary service. Each job waits for each answer.
- A Mac user can start the app with no change in **Privacy & Security**.

## Enforcement

No test enforces items 3 and 4. The repository has no check for workflow files, and these rules have broken no release yet. The script `tools/macos_release.sh` runs only on a macOS runner with the secrets.

Manual check, at the first tag after the operator adds the secrets: read the log of each macOS job. It shows "Notarized: studio-desktop-notary.zip" and "Notarized: " with the DMG name. It also shows "The app and the DMG are signed, notarized and stapled." Then the operator opens the DMG on a Mac. macOS starts the app with no **Open Anyway** step.

Before that tag, the main session ran `tools/macos_release.sh check-secrets` with no secret and with five values. The first run stopped with the message of item 3. The second run passed.

## Independent review, 2026-12-20

ChatGPT Astra reviewed the change. The main session corrected points 1 (the app was deleted), 3 (a failed entitlement read passed), 4 (the exit status of `notarytool`), 5 (`stapler` on a read-only image), 6 (the keychain path for the removal) and 8 (the team ID in an error message).

Two points stay open, with the reason:

- Point 2: a file of one job can replace a file of a different job in the draft. Each file name has the system and the processor, and only the job of that target writes it.
- Point 7: a draft that is refreshed keeps an asset with a different name. The names of the files of a version do not change between runs.
