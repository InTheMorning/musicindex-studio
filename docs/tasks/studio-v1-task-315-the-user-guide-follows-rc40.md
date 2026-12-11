# Studio v1 Task 315: The User Guide Follows rc.40

Decision: no new rule. The operator asked for a review and an update of the user guide on 2026-12-11. The pages describe the UI at `HEAD`. [ADR 0188](../adr/0188-the-readme-is-a-landing-page-for-an-artist.md) item 7 gives the link test. [Task 307](studio-v1-task-307-the-user-guide-follows-rc37.md) used a similar method for rc.37.

Status: done. ChatGPT (`gpt-6.1-terra`, medium) edited the pages in six runs. The main session examined each diff against the code and corrected the text in `people.md`, `edit-album.md`, `how-studio-works.md`, `home-screen-app.md` and `live-shows.md`.

## Problem

Tasks 301 and 307 added text to the guide for each UI change. They did not examine the full pages. The main session read each page on 2026-12-11 and found these types of fault:

- A page describes a layout that changed. For example, `edit-album.md` gives "four sections", "Album details" and an "OP3 statistics" heading that holds the lock against import.
- Two pages give opposite statements. `find-your-way.md` says that Studio does not edit a podcast, and `podcasts.md` says that it does.
- Two pages describe the same screen with different words. `first-run.md` and `first-steps.md` both describe the Welcome page.
- A page does not describe a feature that it owns. `feed-check.md` does not name **Read the Durations** (ADR 0290), the date findings (ADR 0304) or the stop finding for a support link with no address (ADR 0309).
- A link text names an old title. `hosts.md` names "Connected apps and show grants".

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| User guide pages | extend | docs/user-guide | The pages stay. Each part corrects and reorders the text of its pages. |
| Guide index | extend | docs/user-guide/README.md | Part a changes it only when a page title changes. |
| Link test | reuse | crates/api/ui-tests/docs-links.test.mjs | It refuses a relative link to a file that does not exist. |

## Rules For Each Part

1. Read `AGENTS.md`, then the pages of your part.
2. Examine each claim of each page against the code at `HEAD`. A claim is a bold UI name, a menu item, a tab, a section, a sheet title, a quoted notice, a step sequence or a statement of what Studio does. The UI code is in `crates/api/ui/`. `crates/api/ui/pages.js` gives the tabs and the sections of each page. Find each string with `grep`.
3. Correct each claim that the code does not agree with. Copy each UI string from the code with no change.
4. Add each user-visible feature that the page owns and does not describe. Keep each added text short.
5. Do the structure work that your part names below.
6. Remove a sentence that repeats a different page. Put a link to that page in its place.
7. Keep each link to an anchor correct. A heading change changes its anchor. Search all pages in `docs/user-guide/` for links to a heading that you change, and correct them.
8. Do not add a page and do not remove a page, unless your part says so.
9. Do not change code, `docs/adr/`, the repository `README.md` or a page of a different part.

## Parts

### Part a: start

Pages: `README.md`, `how-studio-works.md`, `start-on-desktop.md`, `first-run.md`, `first-steps.md`.

- `how-studio-works.md`: the list of feed types names albums, artist and label feeds, playlists, show feeds and podcasts. Say what Studio can edit on a podcast (see `podcasts.md`). The list of file hosts includes **Upload by hand**. Give one short section that tells what **Overview** and the **Catalog** are. Say that the guide names an album or a playlist "release" (ADR 0274).
- `start-on-desktop.md`: give the app window (the installers) first, because most users use it. Then give the program `studio-desktop` in the browser. Separate the export, the import into the desktop app, and the import with `studio-desktop` into three short procedures. "Stop Studio" tells how to stop the app window and the program.
- `first-run.md` owns the library folder step and "Open Studio later". `first-steps.md` owns the Welcome page and its rows. Remove the repeated description of the Welcome page from one of the two, and link to the other.
- `README.md`: keep the link of each page. Change a link text only when the title of its page changes.
- Audit findings: `how-studio-works.md` "Draft, review and write" names **Upload by Hand…** for a file host of the kind **Upload by hand** (`editor.js`, "Upload by Hand…"). `first-steps.md` line 38 uses the label **＋ Add release** (`shell.js`).

### Part b: server and keys

Pages: `sign-in.md`, `account.md`, `use-on-a-phone.md`, `home-screen-app.md`, `vault.md`, `hosts.md`.

- `vault.md`, "Unlock Studio on the desktop": give the unlock with the passphrase first. Then give **Unlock on this computer** as an option. Examine task 308 (commits `74f6004` and `5a9c043`): a step that needs a locked vault opens the unlock sheet. Say this where the page describes the unlock.
- `hosts.md`: the section "Upload by hand" tells the user what Studio does with each pasted address (ADR 0293). The link to `connected-apps.md` uses the title "Connected apps and feed grants". The section "Studio settings" lists each tab of **Settings** that `pages.js` gives, with its sections.
- `home-screen-app.md`: examine the name and the icon in `crates/api/ui/manifest.webmanifest` (task 314).
- Audit findings:
  - `use-on-a-phone.md` line 17: the first page also lists **People** (`shell.js`).
  - `use-on-a-phone.md` line 38: **Connect a Signer** shows only when no connected signer has the key of the file host (`signing.js`).
  - `hosts.md` line 28: a file host of the kind **Upload by hand** has no public address of the file host. Say that the public address applies to the other kinds.

### Part c: feeds and finding your way

Pages: `add-feeds.md`, `new-release.md`, `artist-and-label-feeds.md`, `playlists.md`, `podcasts.md`, `find-your-way.md`.

- `find-your-way.md` line 72: **Other feeds** does not list a podcast. `crates/api/ui/shell.js` lines 1063 and 1074 give **Podcasts** its own group. Correct the text.
- `find-your-way.md`, "The outline of a release": give the tabs of each page type from `pages.js` and the tab code, also a podcast and a show feed.
- `playlists.md`, "The pages of a playlist": the **Feed check** row is not a tab. Move it out of the list of tabs.
- `artist-and-label-feeds.md`: the section "Add a value route or a funding link" gives the tabs of the page that `pages.js` gives.
- Audit findings:
  - `add-feeds.md` line 32: a copy can bring its files to the file host of the user (ADR 0291, `addfeeds.js` "Studio downloads them now", `app.js`). The option is selected at the start.
  - `new-release.md` line 22: the artist page card has **Select…** or **Change…** (`app.js`). Name the control.
  - `new-release.md` line 46: a file host of the kind **Upload by hand** has **Upload by Hand…** in place of **Write to the File Host**.
  - `artist-and-label-feeds.md` line 72: the selection sheet opens only for a writable artist page with releases that have no artist page (`editor.js`, near "link-release").
  - `artist-and-label-feeds.md` line 75: on a label page, the control is **＋ Link a Release** (`editor.js`).
  - `artist-and-label-feeds.md` line 78: a release that is not in the collection shows "Not in your collection" (`shell.js`). Other rows show other summaries.
  - `artist-and-label-feeds.md` line 79: the menu item is **Remove from This Page** (`shell.js`).
  - `artist-and-label-feeds.md` line 104: the button is **Correct the Address** for one address and **Correct All N** for more (`feedfacts.js`).
  - `playlists.md` line 8: a file host without a public address gives a placeholder GUID. A public address is not necessary.

### Part d: release and track fields

Pages: `edit-album.md`, `tracks.md`, `value-routes.md`, `nostr-keys.md`.

- `edit-album.md`: write the page again in the sequence of the tabs of a release page. Use `pages.js` (`album` with `release: true`, `settings` with `album: true`, `recipients`) and `editor.js` for the sections. These are the sections at `HEAD`:
  - Tab **Release**: the groups **This release** and **Artist and label**, then **Tracks**, then **Feed** (Nostr profile, Hide from apps, Feed facts), then **Retire and remove**.
  - Tab **Payments**: the recipients and the support links.
  - Tab **Credits**.
  - Tab **Settings**: **Language**, **Keywords**, **Owner**, **Lock against import**, **OP3 statistics**, **Editors**, **Recommended music** and **License**.
  Keep each correct fact of the page that is current: the cover image rules, the address rule, Hide from apps, OP3, the lock and the Feed facts. Link to `value-routes.md`, `tracks.md` and `delete-from-host.md` for their sections. Describe each section of the tab **Settings** in one to three sentences.
- `tracks.md` line 64: the date uses the date picker, and the time uses two select menus (ADR 0310, `crates/api/ui/app.js` lines 632 to 654). Correct the text.

### Part e: people, check and review

Pages: `people.md`, `feed-check.md`, `review-and-write.md`.

- `people.md` line 116: the correction sheet has the check boxes **Picture** and **Website**, not "Picture and information address" (`crates/api/ui/people.js` line 2027). Examine findings 149 to 155 (commits `f9ea980` and `a58df1f`) and correct each sentence that they change.
- `people.md` line 119: the page that opens has the heading **Correct the Feeds** (`people.js` line 548, `app.js` line 4002).
- `people.md`, "The page of a person": the list mixes the tabs. Put the text under one sub-heading for each tab of the person page (**Profile**, **Credits**, **Payment**, **Settings**), in the sequence of `pages.js`. Save and Discard stay before the tabs.
- `feed-check.md`: add **Read the Durations** (ADR 0290), the date findings (ADR 0304) and the stop finding for a support link with no address (ADR 0309). Find the button names and the finding titles in the code. Move the sentence about a feed grant (line 38) to the section that describes a granted change, or remove it if `live-shows.md` gives the same fact.
- `review-and-write.md`: examine task 310 (commit `0b9f26b`): the change set Review has the signer control. Say this in the signer paragraph. Examine finding 156 (commit `22c3953`).

### Part f: files, retire, live and apps

Pages: `release-files.md`, `delete-from-host.md`, `live-shows.md`, `connected-apps.md`, `announcements.md`.

- `release-files.md`, "A change from outside Studio": examine ADR 0315 and ADR 0288. A taken or merged feed gives no notice, and Overview has no sheet "What changed outside Studio". Correct the text. This section is not about the files of a release. Move it to `review-and-write.md`, after "When the hosted file changed", and keep the marks of the left panel. Correct each link to the old anchor. Part e does not change that section, so this move is permitted.
- `delete-from-host.md`: examine ADR 0300 and task 284: the steps before and after the write, and the check for 10 minutes. Use sentence case in the title "Delete a feed file", the same as the other pages.
- `live-shows.md`, "Before a show with a grant": keep only the steps for the user before a show. Link to `connected-apps.md` for the refusal list.
- `connected-apps.md`: examine commit `edbe213`. A granted app can clear an optional field of a live item. Add this to "What a feed grant allows" in one sentence.

## Constraints

- Write in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Read it before the first edit.
- Keep RSS words out of the text where the app does not show them. A tag name in code font is permitted where the page explains what Studio writes.
- Keep the title case of button labels and the sentence case of other UI text, as the code gives them.
- The agent does not commit and does not stage.

## Acceptance Criteria

Mechanical:

- `tools/node --test crates/api/ui-tests/*.test.mjs` passes. It includes the link test of ADR 0188 item 7.
- Each link to an anchor in `docs/user-guide/` points to a heading that exists. The main session checks this with a script.
- `python3 ~/.agents/skills/asd-ste100/scripts/ste_lint.py --check --no-heuristics` gives no new error in a changed paragraph, except for UI names and established feed terms.
- Each bold UI name in a changed sentence is a string in `crates/api/ui/`. The main session checks a sample with `grep`.
- `grep -n "podcast" docs/user-guide/find-your-way.md` shows no sentence that says that Studio does not edit a podcast.

Visual: none. The guide has no new image.

## Report

For each part: the list of changed pages, each corrected claim with the code file and line, each added feature with its code file and line, and each claim that you could not examine. End with `git status --short`.
