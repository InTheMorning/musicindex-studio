# Studio v1 Task 261: Track Support Links And Recommended Music

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Decision: [ADR 0268](../adr/0268-a-track-has-its-own-support-links-and-a-feed-has-recommended-music.md) items 1 to 17.
Source: the request of the operator on 2026-11-26, through the orchestrator (musicindex-research commit 002b6d0, `research_notes/music-feeds/funding-and-podroll.md`, "Gaps" item 3).

Status: built. The gate passed. The main session did the visual checks on the harness on 2026-11-26. The human checks passed on 2026-12-05 (see "Visual checks").

- Operator choice: a row of "Recommended music" uses `EntryRow` as it is. It has a position menu and Remove, and not the buttons Move Up and Move Down of item 6. The position menu does the same work.
- Operator choice: when the filter of "My Releases" removes each feed, the sheet shows "Your collection has no other feed with a feed GUID."
- Operator choice: the error notice of **Find the GUID** has the titles "Studio did not find the GUID." (`no_index_match`) and "Music Index did not answer." (`index_unreachable`).

## Goal

Build ADR 0268. A track gets the menu "Support links" in its Credits section. Each feed gets the section "Recommended music" on its Credits page, with the sheet "Recommend music". The feed check gives the Warning `podroll_no_guid` with the repairs **Find the GUID** and **Remove the Entry**.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Remote item model | reuse | crates/core/src/feed/elements.rs | `RemoteItem` (line 59) has `feed_guid`, `feed_url`, `medium` and `title`. No change. |
| Podroll model | reuse | crates/core/src/feed.rs | `Podroll` (line 659) reads and writes the list. No change. |
| Item funding model | reuse | crates/core/src/feed.rs | `Item.fundings` (line 742) has the type of `Feed.fundings`. No change. |
| Finding kinds and repairs | extend | crates/core/src/feed_check.rs | Add `FindingKind::PodrollNoGuid` (line 18), and `RepairKind::FindTheGuid` and `RepairKind::RemoveTheEntry` (line 92). Use `second_repair` as `guid_changed_outside` does (line 472). |
| Repair plan | extend | crates/core/src/pipeline/check_repair.rs | `repair_step` and `apply_check_repair`: the plan of **Find the GUID** reads the collection first (`link_targets`), then Music Index. **Remove the Entry** needs no read. |
| Music Index read by address | reuse | crates/core/src/musicindex.rs | `feeds_by_url` (line 875) gives the GUID of a feed address. |
| Repair route | extend | crates/api/src/feed_check.rs | `repair` (line 227): the read step gets the Music Index client for **Find the GUID**. |
| Repair tests | extend | crates/core/tests/feed_check_repair.rs | Add tests adjacent to `use_the_guid_of_repairs_channel_and_podroll_links_only` (line 409). |
| Finding view | extend | crates/api/ui/feedcheck.js | The repair words table (line 67) and the button kinds (line 89) get `find_the_guid` and `remove_the_entry`. |
| Track credits helpers | extend | crates/api/ui/credits.js | `usesAlbumCredits`, `withTrackCredits` and `withAlbumCredits` get funding equivalents in the same file. |
| Track Credits section | extend | crates/api/ui/editor.js | `TrackPage` (line 3942), section `credits` (near line 4004): the second menu of item 1, after the model of `changeCredits` (line 3974). |
| Support link list | extend | crates/api/ui/editor.js | `Fundings` (line 342) gets a `path` property for the address of a bad field, as `Persons` has (line 297). `FundingSheet` (line 263) is used as it is. |
| Credits page | extend | crates/api/ui/editor.js | `CreditsPage` (line 3880): the section "Recommended music" below "Support links". |
| Entry rows | reuse | crates/api/ui/editor.js | `EntryRow` (line 147) and `EntryActions` (line 119) give Remove, Move Up and Move Down. |
| Feed picker sheet | extend | crates/api/ui/editor.js | `PlaylistPickerSheet` (line 3603) gets a mode for whole feeds. The search (`/search`) and the segments are shared. "My Releases" in this mode reads `GET /feeds`. |
| Podroll helpers | extend | crates/api/ui/playlist.js | Add the podroll helpers adjacent to `remoteItemFromPick` (line 30). One helper makes an entry from a hit or a collection feed. One refuses a second entry with the same `feed_guid`. One removes an entry and gives `null` for an empty list. |
| Error words | extend | crates/api/ui/errors.js | `ERROR_STEPS` gets `index_unreachable`. `MESSAGE_IS_STEP` gets `no_index_match`, because its message names the address. |
| Error titles | extend | crates/api/ui/app.js | `title` gets `index_unreachable` and `no_index_match`. |
| Error UI tests | extend | crates/api/ui-tests/errors.test.mjs | The step of the two codes. |
| Review words | extend | crates/api/ui/review.js | `KEY_WORDS` (line 167): `podroll` is "Recommended music (podroll)". |
| Credits UI tests | extend | crates/api/ui-tests/credits.test.mjs | The menu value and the two changes of item 3. |
| Playlist UI tests | extend | crates/api/ui-tests/playlist.test.mjs | The podroll helpers. |
| Check UI tests | extend | crates/api/ui-tests/feedcheck.test.mjs | The two repair buttons. |
| Review UI tests | extend | crates/api/ui-tests/review.test.mjs | The review word. |

## Constraints

- No feed rule in the UI (ADR 0065). The core gives the Warning and its repairs. The UI shows them.
- Do not copy `Fundings`, `FundingSheet` or `PlaylistPickerSheet`. Extend them (ADR 0268 items 4 and 8).
- A podroll entry is not edited as text (item 6).
- The Warning does not stop a write (item 17).
- Write comments in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- A test message names the owner and the fix, for example: `ADR 0268 item 11: Studio writes no empty podroll. Give null from the removal of the last entry.`
- Do not commit. Leave the change in the working tree and report it.

## Packets

### 261a: The Warning And Its Repairs (core and API)

- Items 14 to 17: `podroll_no_guid`, its title and reason, and the two repairs.
- **Find the GUID** is the first repair only when the entry has a `feed_url`. With no `feed_url`, **Remove the Entry** is the first repair, and there is no second repair.
- With no match in the collection and in Music Index, the repair route gives 409 with the code `no_index_match` and the text "Music Index has no feed at {address}." The draft does not change.
- **Remove the Entry** removes the entry. When it removes the last entry, the podroll is `None` (item 11).

### 261b: The Editor (UI)

- Items 1 to 4: the track menu "Support links".
- Items 5 to 12: the section "Recommended music" and the sheet "Recommend music". The add row text is "＋ Recommend a release or artist". The sheet shows "Recommended" on a feed that the list has, and leaves out the open feed.
- Item 13: the review word.
- Item 15: the buttons of the two repairs.

## Mechanical checks

- `credits.test.mjs`: the menu value is "album" for a track with no fundings. The change to "track" copies the album fundings with no `_cid` and no `key`. The change to "album" gives no fundings.
- `playlist.test.mjs`: an entry from a search hit has `feed_guid`, `feed_url` and `title`, and no `medium`. An entry from a collection feed has `medium` also. A second entry with the same `feed_guid` is refused. The removal of the last entry gives `null`.
- `review.test.mjs`: the word of `podroll` is "Recommended music (podroll)".
- `feedcheck.test.mjs`: `find_the_guid` and `remove_the_entry` have their button words.
- Core tests: one Warning for each entry with no `feedGuid`. The repairs of item 15. **Find the GUID** from the collection, and from a test Music Index. No match changes nothing. **Remove the Entry** of the last entry gives no podroll.
- `tools/gate.sh` passes.

## Visual checks

The main session does these checks with screenshots of the harness:

- The track Credits section with the two menus, in Light and Dark, at 1280 px and at 390 px.
- The section "Recommended music" and the sheet "Recommend music", in Light and Dark.
- The Warning on the Issues tab with its two buttons.

Result of the main session (harness `.studio-dev/task-261-check`, not committed):

- The track Credits section with the two menus: correct in Light and Dark at 1280 px and at 390 px. At 390 px, the fit check names an older control below the fixed top bar after a scroll. The notes of rc.32 give this known problem.
- The section "Recommended music" and the sheet "Recommend music": correct in Light and Dark. **Add** of "Morning Field" from "My Releases" shows "Recommended", and the list gets the row with the type word "Album".
- The Issues tab: the Warning "Recommended music: entry 2 has no feed GUID" with **Find the GUID** and **Remove the Entry**, in Light and Dark. With no Music Index, **Find the GUID** shows "Music Index did not answer." and "Studio cannot read Music Index now. Try again."

Result of the check on the release binary: on 2026-12-05, the operator asked the agent to do the same checks. The agent used the release binary of `91a687f` in WebKitGTK on Xvfb (harness `.studio-dev/hc-1205`, not committed).

- The data was a copy of the operator's data.
- The checks passed in Light and Dark at 1280 px and at 390 px.
- Task 264 moved the Warning to the row "Feed check" and its sheet.
- **Find the GUID** with the public Music Index found the GUID of "Think EP" and of "The Heycitizen Experience". For a feed that is not in Music Index, it gave "Studio did not find the GUID."
- The check found [findings 105 and 107](../reviews/2026-11-23-ui-findings.md). No visual check of this task is open.
