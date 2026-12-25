# ADR 0387: Process, Packages And Releases

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0049](../archive/adr/0049-the-rust-toolchain-is-pinned.md), Rust toolchain.
- Supersedes: [ADR 0066](../archive/adr/0066-the-server-ships-as-a-container-image.md), Server image and deployment.
- Supersedes: [ADR 0100](../archive/adr/0100-each-release-candidate-has-a-notes-file.md), Candidate notes.
- Supersedes: [ADR 0188](../archive/adr/0188-the-readme-is-a-landing-page-for-an-artist.md), README for artists.
- Supersedes: [ADR 0216](../archive/adr/0216-the-linux-packages-of-the-desktop-app.md), Linux packages.
- Supersedes: [ADR 0236](../archive/adr/0236-the-release-notes-are-for-testers-and-the-operator-checks-are-in-a-review-file.md), Tester notes and operator checks.
- Supersedes: [ADR 0237](../archive/adr/0237-the-readme-shows-a-few-screenshots-in-the-dark-theme.md), README screenshots.
- Supersedes: [ADR 0355](../archive/adr/0355-studio-signs-and-notarizes-each-macos-file-and-fails-closed.md), macOS signing and notarization.
- Supersedes: [ADR 0361](../archive/adr/0361-the-working-rules-of-a-task.md), Task rules.

## Context

Studio ships a server image, desktop installers and desktop shell archives. Release candidates give testers notes and give the operator a review file. The README helps an artist or a label try Studio. The task rules specify the checks and records for changes to Studio.

## Decision

### Rust and CI

1. The root file `rust-toolchain.toml` pins Rust 1.99.1 with `rustfmt` and `clippy`. CI installs the same version.
2. A version change updates the pin and CI in one commit. The commit passes formatting, Clippy, Rust tests and Node tests. Update the pin before using a crate that needs a newer Rust version.
3. The CI, desktop release and server image workflows pin each GitHub Action by its commit SHA. A comment gives the version.

### Server image and deployment

4. GitHub builds `ghcr.io/inthemorning/studio-server` from the root `Dockerfile`. The image holds only the `studio-server` program. It contains no secret, data folder or signing key.
5. The build stage uses `rust:alpine` with musl, the Rust version from the pin and an image digest. The Dockerfile pins `cargo-chef` to one version. The current version is `0.1.78`. If a C library fails to build on musl, the agent stops and reports the error. The runtime stage uses Alpine pinned by digest, with `ca-certificates`.
6. A native runner builds each CPU type, `amd64` and `arm64`. One manifest list holds the two types.
7. The image runs as a user with no privileges. The volume at `/data` holds the data. The process writes only to `/data` and `/tmp`.
8. The label `org.opencontainers.image.revision` gives the commit of the build. The label `org.opencontainers.image.version` gives the version.
9. A `v*` tag with a hyphen, such as `v0.1.0-rc.2`, marks a candidate. It starts the server image and desktop archive builds. The image gets only the version tag without `v`, such as `0.1.0-rc.2`. A manual server image run without a tag builds each CPU type and pushes no image.
10. The image job waits for a passed CI run on the commit of the tag, as stophammer ADR 0065 section 4 specifies. If CI finishes without success, the job stops before it pushes an image. If CI does not finish in 30 minutes, the job also stops before it pushes an image.
11. The tag must agree with the version in `Cargo.toml` of its commit. A different version stops the image job. Before a new tag, `tools/release-candidate.sh` stops when `Cargo.toml` or `Cargo.lock` has a change that is not committed. A tag without a hyphen builds no server image. Candidate promotion needs its own decision.
12. On the VPS, `deploy/compose.yml` runs the image with the options of the [server runbook](../runbooks/studio-server.md). The container listens on port 8080. The VPS publishes the port only on `127.0.0.1:8080`, so each request goes through nginx.
13. `tools/deploy-server.sh --release VERSION` runs from the local computer and requires the local tag `vVERSION`. It accepts `--host USER@HOST` and `--dir PATH`. It reads `STUDIO_DEPLOY_HOST` and `STUDIO_DEPLOY_DIR` from the environment or `.studio-dev/deploy.env`.

    The VPS pulls the candidate image before the script changes the service. If the pull fails, the script stops no container. The script pins the image as `STUDIO_SERVER_IMAGE=NAME:VERSION@sha256:DIGEST` in the compose folder's `.env`. Then it starts the new container.
14. After the start, the script checks three conditions for at most 60 seconds. The container uses the pinned digest. Its revision label agrees with the commit of `vVERSION`. The script examines the start line in the container log. The line gives `VERSION` in the format of musicindex ADR 0083 R-VERSION-2. If a check fails, the script stops with an error.
15. The deploy script makes no account or invite code. It does not change a user folder.
16. The [server runbook](../runbooks/studio-server.md) gives the container method first. A host operator without Docker can build from source. The nginx server block of `studio.musicindex.org` has `client_max_body_size 9m;`. A change to that line goes in `../musicindex/nginx-site` in the musicindex repository.

### Candidate notes and review files

17. Each candidate has `docs/releases/VERSION.md` in the commit of its tag, subject to item 23. An example is `docs/releases/0.1.0-rc.10.md`. Commit the notes on `main` before the release script runs. The [project index](../README.md) names the folder. The [desktop release runbook](../runbooks/desktop-release.md) and [server runbook](../runbooks/studio-server.md) give the notes step.
18. `tools/release-candidate.sh VERSION` stops before its first change if the notes are missing, empty or not committed. If the tag exists, its commit must contain the notes. The error names this ADR and the file path.
19. `desktop-release.yml` stops before the build when the tag lacks its required notes file. A manual run without a tag needs no notes file.
20. A candidate tag makes a draft GitHub Release when the desktop jobs pass. The draft gives the notes from the tag first, then the fixed text about the desktop archives, installers and server image. A new run replaces the notes of an existing draft with the same text. Repository document links stay relative in the file. The workflow makes each such link on the Release page point to the document at the tag.
21. For `0.1.0-rc.30`, the operator puts the revised notes on the draft by hand. A new run of `desktop-release.yml` for `v0.1.0-rc.30` restores the notes from the tag commit.
22. A candidate image uses the notes of the GitHub Release for its tag and contains no copy. A release notes page in the Studio UI is out of scope.
23. Candidates `0.1.0-rc.9` and earlier need no notes file. The operator can write a file for `0.1.0-rc.9` and put its text on that draft by hand. Each later tag needs its notes file, and this includes a tag of a stable version.
24. The notes use ASD-STE100 Simplified Technical English. They are for testers other than the operator. The three sections are "What's new", "Try this" and "Known problems".
25. "What's new" gives one short item for each change that a user can see. It groups small fixes to one area in one item. It uses the control names from the app.
26. "Try this" gives steps that testers can do with their own data and file host. A step uses no name of the operator's feeds, persons, file hosts or releases.
27. "Known problems" includes only the problems a user can see. It gives a workaround when one exists.
28. The notes file contains no ADR numbers, task numbers or schema versions. It uses a project term only if the app shows it. The file explains each term from the feed standard at its first occurrence. The file lists a commit only in `Fit walk: pass at SHA`. [ADR 0376](0376-shell-navigation-and-page-fit.md) items 155 to 158 specify the rule for that line.
29. The operator checks go in `docs/reviews/DATE-rcN-checks.md`. That file lists all changes with their ADRs. It includes steps that use the operator's data, open steps from earlier candidates and known gaps for the operator. The notes file has no link to the review file. The operator reads the notes file and the review file for each candidate.

### Desktop packages

30. Studio follows musicindex ADR 0084 R-PACKAGE-1, R-PACKAGE-3 and R-PACKAGE-5 for its desktop packages, including its `.rpm`, `.dmg` and `.msi`. See [ADR 0376](0376-shell-navigation-and-page-fit.md) item 115 for the desktop archives and installers.
31. `packaging/arch/PKGBUILD` builds `musicindex-studio-git` from the Git source with `makepkg`. It follows `main` and builds with `tauri/custom-protocol`, as `cargo tauri build` does. It installs the program, desktop file and app icon. The program name and the desktop file entries follow [ADR 0376](0376-shell-navigation-and-page-fit.md) items 101 and 102.
32. Musicindex ADR 0084 R-PACKAGE-4 applies to `xdg-open`. The PKGBUILD lists `xdg-utils` in `optdepends`. `crates/desktop-app/tauri.conf.json` lists it in `recommends` for the `.deb` and `.rpm` packages. For `0.1.0-rc.27` and each subsequent version, the `.deb` and `.rpm` packages have a `Recommends` entry for `xdg-utils`.
33. When no program opens an external link, Studio shows a dialog with the address and the package `xdg-utils`. This is the Studio check of musicindex ADR 0084 R-PACKAGE-4 item 2.
34. Musicindex ADR 0084 R-PACKAGE-4 excludes the GStreamer plugins and their helpers because Studio does not start them. The AppImage keeps the GStreamer plugins and the helpers `gst-plugin-scanner` and `gst-ptp-helper`. The plugin list follows [ADR 0376](0376-shell-navigation-and-page-fit.md) item 128. The PKGBUILD lists `gst-plugins-base` and `gst-plugins-good` in `depends`.
35. The user builds the Arch package on the Arch computer with `makepkg`. No release workflow builds the PKGBUILD. The workflow `desktop-release.yml` uses Ubuntu, macOS and Windows runners. An Arch build needs its own container job and a subsequent decision. See the [Arch package runbook](../runbooks/arch-package.md).

### macOS signing and notarization

36. Each macOS release file needs the team's Developer ID Application signature with a secure timestamp. The app and `studio-desktop` use the hardened runtime without `get-task-allow`. A feature must need an entitlement before Studio adds it. The app has no entitlements today.
37. The macOS job selects the signing identity by its SHA-1 hash. If the certificate file has multiple valid Developer ID Application identities of the team, it uses the identity that expires last.
38. The app-specific password "Studio notary" is only for Studio. Studio uses no app-specific password from another product. The job keeps the password in a temporary keychain as the profile `Studio-notary`.
39. Each macOS job checks five secrets before the build. The secrets are `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_ID`, `APPLE_PASSWORD` and `APPLE_TEAM_ID`. If a secret is missing, the job stops. The error names each missing secret and the [runbook section](../runbooks/desktop-release.md#sign-and-notarize-the-macos-files). A release accepts only signed and notarized macOS files.
40. After the build, each macOS job verifies each file. It runs `codesign --verify --deep --strict` with the requirement `identifier "ID" and anchor apple generic and certificate leaf[subject.OU] = "TEAM"`. It checks for a secure timestamp. For code, the job checks for the hardened runtime and makes sure there is no `get-task-allow`. The notary result must be `Accepted`. If a check fails, the job stops.
41. The workflow asks Tauri for both bundles with `--bundles app,dmg`, so the app is available for verification. The job validates the ticket of the app with `xcrun stapler validate`. It checks the app with `spctl --assess --type execute`.
42. The job signs the DMG again with a timestamp, notarizes it and staples the ticket. It runs `xcrun stapler validate` and `spctl --assess --type open --context context:primary-signature`. The app in the DMG must keep its signature and stapled ticket.
43. The app identifier is `org.musicindex.studio`. The identifier of `studio-desktop` is `org.musicindex.studio.desktop`. The DMG identifier is `org.musicindex.studio.dmg`.
44. The job signs and notarizes the bare binary `studio-desktop` in the macOS archive. A bare binary cannot hold a stapled ticket. macOS asks Apple for the ticket at the first start.
45. The draft says "The macOS files are signed and notarized." A Mac user can start the app without a change in **Privacy & Security**. The draft has no **Open Anyway** step.
46. The signing, notarization and verification steps are in `tools/macos_release.sh`. The workflow calls one command of the script for each step. These steps run only on a macOS runner with the five secrets. Each macOS job sends three files to the notary service and waits for each answer.
47. The draft job needs all build jobs to pass. If any of the five Apple secrets is missing, the two macOS jobs stop and the tag makes no desktop draft. The Linux and Windows files stay available as workflow artifacts.

### README and user guide

48. `README.md` is for an artist or a label that publishes music feeds. Each other reader gets one link to the correct document. A visitor can find what Studio does, who it is for and how to try it in less than one minute.
49. The README starts with the name and promise, the first screenshot and who it is for. Then it has "Try it", "See it", what Studio does today and "Documentation". The suite, status and license follow. A section "Contribute" needs a file in the repository with contribution rules.
50. "Try it" uses the installer of the latest GitHub Release. It has at most five steps. The last step shows a result. One link gives the source steps in [Start Studio on your computer](../user-guide/start-on-desktop.md).
51. "Documentation" links to the [guide index](../user-guide/README.md) first. Then it gives a short group of links to learn, do a task, look up and understand. Only the guide index lists each guide page.
52. The architecture, routes, ADRs, compilation steps and repository layout stay out of `README.md`. One link to the [project index](../README.md) gives this information to developers.
53. The README has one to four screenshots of the current version in the dark theme at 1280 × 800. Each uses only test data with invented names, addresses and keys. The files are in `docs/user-guide/images/`.
54. The first screenshot shows the release page below the promise and uses `release-page.png`. The other screenshots are in "See it" after "Try it", so the quick start stays near the top. Each screenshot has a caption of one line.
55. The current set shows the release page, the artist page, the review of a change and the value routes. A change to the selection needs only a README edit. The test data and drive steps are in the ignored folder `.studio-dev/readme-shots/`. Its `mk.py` script can make the same data again.
56. A Node test in `crates/api/ui-tests/` must examine each relative link in the README and user guide. The test must make sure each link points to an existing file. It must also make sure that the guide index links each guide page. Each link error must name this ADR and the fix.
57. Studio does not use a retired-name check or the STE checker as a README test. No recorded error requires a retired-name test. The document hook and manual `ste_lint.py` check stay. CI has no local STE dictionary.
58. The quick start has no automated test because it needs an installer and a window. A subagent with no project context reads `README.md` and does the quick start. The task records each step where the subagent stops. The operator checks the quick start on a clean computer.

### Work on a task

59. Before a UI task counts as built, the agent walks each changed screen with `tools/drive-ui.mjs` and Chromium. The agent examines each screenshot as a user and corrects each defect before the commit. The report names the screens and the defects that the agent corrected.
60. Before it closes a finding, the agent searches for the same defect on other screens, sheets and menus. It corrects each occurrence in the same task. The report names the places that the agent examined.
61. Before each commit that changes code, a different model reviews the diff. Astra with effort `high` reviews code from a different model. Sol with effort `high` reviews code from Astra. The agent corrects each confirmed finding, reads the diff and runs `tools/gate.sh`.
62. Only one task is in work at a time. The next task starts after the commit of the current task.
63. A walk finding, a defect correction or a choice on one field gets an "Operator choice" line. Put the line in the task file or findings review. These changes get no new ADR.

    A new ADR needs at least one of these conditions. The choice crosses modules or repositories. It is difficult to change subsequently. Without a record, an agent can make the opposite choice by mistake. The new ADR names the condition on its "Bar" line.
64. A task changes the sentence that states the rule in `AGENTS.md` or `docs/README.md`. It adds no history or sentence about which task built a record.
65. A task file contains the base components table, the work and the acceptance criteria. It does not contain copies of ADR text.
66. A change to a current ADR edits its text in place. A current ADR has at most three "Changed by" lines.
67. A report briefly gives what changed, what the agent checked and what needs a person. Only a check that needs a real file host, a real device or a deploy stays with the operator. The agent does each check that it can do.

## Rejected Options

- Unpinned stable Rust. A new Rust release can break CI without a code change.
- Build from source as the primary VPS method. It needs a Rust toolchain on the VPS and gives Studio and stophammer different release methods.
- Debian slim with glibc. It makes a larger image and differs from stophammer.
- An `amd64` image only. A host operator with an ARM server cannot use it.
- Manual `docker compose pull` alone. It cannot verify the revision of the running image.
- Commit lists, or pull requests just to generate notes. Testers need clear steps, and Studio commits directly to `main`.
- One root `CHANGELOG.md`. One file per version lets the workflow read the notes from the tag without a parser.
- One public file for testers and the operator. It exposes private names or keeps internal references and long lists in the tester notes.
- A quick start from source or through server sign-in. The source build requires Rust, and the quick start uses the installer.
- A second full list of guide pages in the README. The two lists can differ.
- Light-theme screenshots or a set in each theme. The README uses the dark theme and keeps one set.
- An Arch package from each tag's source archive. It needs a checksum change for each release.
- An Arch job in the current desktop release workflow. It adds a container job and an artifact with no request for it.

## Open Points

- Candidate promotion and notes for tags without a hyphen need their own decision.
- A release workflow for the Arch package remains open for a subsequent decision.
- The macOS review leaves two draft asset points open. One build job can replace another job's file if the names agree. The names include the system and processor, and only the target job writes them. A refresh keeps an asset with a different name. The names of files for a version stay the same between runs.
- On the first tag with the five Apple secrets, the operator must complete the macOS log and DMG checks below.
- The Linux external-link check below stays open. The `.deb` and `.rpm` need an install check on a host without `xdg-utils`.
- A new artist must understand what Studio does in less than one minute. The operator examines screenshot readability on a phone and does the quick start on a clean computer. [Operator human checks](../runbooks/operator-human-checks.md#outside-services)
- The remaining task 037 human checks use the [Phase 12 human tests](../reviews/2026-10-26-phase-12-human-tests.md) and the [current operator checklist](../runbooks/operator-human-checks.md#older-checks).

## How This Decision Is Checked

- CI runs the four checks of item 2. The main session does the final review of the task rules before each commit. No test enforces the task rules.
- The server image workflow builds each CPU type and checks the image with `--version` before a push. The required image smoke check uses `--help` on each CPU type. The workflow refuses a tag that differs from `Cargo.toml`. The deploy script refuses a version without a local tag.
- The operator deploys a candidate to `studio.musicindex.org` and examines the checks in item 14. The open human checks of task 037 are in the Phase 12 review and the current operator checklist.
- The release script and desktop workflow check for required notes. Before each candidate tag, the main session examines the notes for names of the operator's feeds, persons and file hosts. It also examines the notes for ADR numbers, task numbers and the three sections of item 24. `crates/api/ui-tests/release-candidate.test.mjs` runs the version guard of item 11. No Rust or Node test runs the other release guards. The workflows do not examine the public section names.
- A local `makepkg -d` builds the Arch package and runs the tests of `studio-desktop-app`. The test `the_program_name_and_the_desktop_file_agree` in `crates/desktop-app/src/main.rs` compares the Cargo binary name with `Exec` and `StartupWMClass`. Inspect `optdepends` and both `recommends` entries by hand. No test examines those entries. The global rule "Prefer Guards To Prose" requires a test after the first incident.
- On a Linux host with no `xdg-open` and no `gio`, select an external link. The dialog must show the address and `xdg-utils`.
- Install the Arch package. Start Music Index Studio from the application menu. The window must show the UI, and a track must play. The [rc.27 human check](../reviews/2026-11-19-rc27-human-check.md) records the Arch install, app start and track playback. The [rc.28 human check](../reviews/2026-11-20-rc28-human-check.md) records the application menu and the new binary name.
- No repository test enforces the macOS workflow checks. Before the first signed tag, the manual guard check calls `tools/macos_release.sh check-secrets` without secrets. It must stop and name each missing secret. The call with all five valid values must pass.
- At the first tag with the secrets, read both macOS job logs. Look for "Notarized: studio-desktop-notary.zip", "Notarized: " followed by the DMG name, and "The app and the DMG are signed, notarized and stapled." Open the DMG on a Mac. Start the app without an **Open Anyway** step.
- `crates/api/ui-tests/docs-links.test.mjs` examines inline Markdown links and images. It also examines HTML images with `"` characters around the `src` value. It reads the root README and Markdown files directly in `docs/user-guide/`. It checks that each relative target path exists. It examines the guide index for links to the other Markdown files in that folder. The two link error messages name ADR 0188 item 7.
- Remove the only link to a guide page from the index. The index test must fail.
- Render the README at desktop width and phone width. Examine its tables, each screenshot and each caption. Check each screenshot against the current page. Do the quick start checks in item 58. The operator does the three README checks in Open Points.

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0049 | 1: 1 · 2: 1 · 3: 2 · Consequences and invariants: 1, 2 |
| ADR 0066 | 1: 4 · 2: 5 · 3: 6 · 4: 7 · 5: 8 · 6: 9, 20, 47. 7: 10 · 8: 11 · 9: 11 · 10: 12 · 11: 13 · 12: 14 · 13: 15. Consequences and invariants: 4, 7, 10, 12, 16, 20, 47 |
| ADR 0100 | 1: 17, 23 · 2: 24, 25, 26, 27, 28, 29 · 3: 18, 23 · 4: 19, 23. 5: 20, 21, 45 · 6: 22 · 7: 23. Consequences and non-goals: 11, 17, 18, 19, 22, 23 |
| ADR 0188 | 1: 48 · 2: 49 · 3: 50 · 4: 53, 54, 55 · 5: 51. 6: 52 · 7: 56 · 8: 57 · 9: 58. Consequences: 51, 53, 56 and README checks |
| ADR 0216 | 1: 31 · 2: 31 · 3: 32 · 4: 33 · 5: 34 · 6: 35 · 7: 30 · Consequences: 31, 32 and Linux package checks |
| ADR 0236 | 1: 24 · 2: 25 · 3: 26 · 4: 27 · 5: 28 · 6: 29 · 7: 17, 18, 19, 20, 22, 23, 24 · Consequences: 21, 29 and the candidate notes checks |
| ADR 0237 | 1: 53 · 2: 53 · 3: 54 · 4: 53, 54 · 5: 55. 6: 48, 49, 50, 51, 52, 56, 57, 58. Consequences: 55 and README checks |
| ADR 0355 | 1: 36, 37 · 2: 38 · 3: 39, 47 · 4: 40, 41, 42. 5: 43 · 6: 44 · 7: 45 · 8: 46. Consequences: 45, 46, 47 and Open Points · Enforcement: 46 and the macOS checks |
| ADR 0361 | 1: 59, 67 · 2: 60 · 3: 61 · 4: 62 · 5: 63 · 6: 64 · 7: 65 · 8: 66 · 9: 67 · Consequences: 59, 61, 66, 67 |
