# Studio v1 Task 262: Choices For A Change From Outside And The Writer Line

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Decision: [ADR 0269](../archive/adr/0269-a-change-from-outside-gives-choices-by-case-and-names-its-writer.md) items 1 to 20.
Source: the operator report of 2026-11-27. The hosted Studio showed "Changed outside Studio" on three releases after a write of the desktop Studio.

Status: built. Packet 262a is 32cfba3, and packet 262b is 89e0a1a. The human check of ADR 0269 passed on 2026-11-29, on the hosted Studio of 0.1.0-rc.34.

- Operator choice: the page head has no **Read Again** for a feed with the result "changed". With edits, that button kept the draft and told the user nothing. ADR 0269 item 19 keeps "Read Again" only on a feed with no result.

- Operator choice: the change-set write does not ask the store to check each written feed again (`writeAll` in `crates/api/ui/app.js`, near line 3536). The single-feed write does (`crates/api/ui/editor.js`, line 2217). This is a defect. ADR 0269 item 18 restates the rule, and packet 262b corrects it.

## Goal

Build ADR 0269. The core names the writer of the hosted file, compares the version of Studio and gives the case of the draft. The feed page shows the notice for each case. Review asks a confirm before a write from an older Studio. Overview shows a banner for two or more changed feeds. A change-set write checks each written feed again.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Outside check result | extend | crates/core/src/outside.rs | `apply_read` (line 420) and `compare` (line 527). Add a function that gives the writer from the hosted bytes. Do not change the hash rules. |
| Feed model | reuse | crates/core/src/feed.rs | `Feed.generator` (line 103), `Feed.last_build_date` (line 99) and `GENERATOR` (line 52). No change. |
| Draft edit rule | extend | crates/core/src/pipeline.rs | `move_unedited_draft` (line 724) holds the rule of ADR 0007 item 6 inline. Move the condition to one public function, and use it in `move_unedited_draft` and in the check. |
| SemVer compare | reuse | Cargo.lock | The crate `semver` 1.0.28 is in the lock file. Add it to `crates/core/Cargo.toml` with the same version. |
| Outside check route | extend | crates/api/src/routes.rs | `outside_check` (line 2332): add `writer` and `draft_edited` to the answer. |
| Diff route | extend | crates/api/src/routes.rs | `get_diff` (line 5242): add `newer_writer` from the base bytes of the draft. |
| Outside notice model | extend | crates/api/ui/outsidecheck.js | `outsideNotice` (line 27) selects the buttons from `draft_edited`. Add the writer line, the newer-Studio notice and the banner model in this module. |
| Outside notice view | extend | crates/api/ui/app.js | The notice of the feed page (near line 5765) and its handlers (near line 5787). |
| Merge view | reuse | crates/api/ui/editor.js | The event `OPEN_MERGE` opens the comparison of ADR 0129. No change. |
| Discard and read again | reuse | crates/api/src/lib.rs | `DELETE /feeds/{id}/draft` (line 508) and `POST /feeds/{id}/refresh` (line 445). No new route. |
| Keep result | reuse | crates/core/src/outside.rs | `keep` (line 517) and `POST /feeds/{id}/outside/keep`. **Keep My Draft** uses them. |
| Confirms | extend | crates/api/ui/confirms.js | Add the confirm of **Take the New File, Discard My Edits…** and "Write with an older Studio?". |
| Overview page | extend | crates/api/ui/app.js | `OverviewPage` (line 4059): the banner above the groups. |
| Outside store | extend | crates/api/ui/app.js | `useOutsideChecks` (line 5637) gives the results to the banner. `eachLimited` limits the reads to 4. |
| Change-set write | extend | crates/api/ui/app.js | `writeAll` (line 3536): dispatch `OUTSIDE_RECHECK` after each written feed, as `crates/api/ui/editor.js` line 2217 does. |
| Node tests | extend | crates/api/ui-tests/outsidecheck.test.mjs | Add the tests of the notice, the writer line and the banner adjacent to the current tests. |

## Constraints

- No feed rule and no version compare in the UI (ADR 0065, ADR 0269 items 8 and 11).
- Do not copy the merge view, the confirm sheet or the notice. Extend them.
- The check writes nothing and changes no draft (ADR 0259 item 8).
- Write comments in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- A test message names the owner and the fix, for example: `ADR 0269 item 5: a draft with no edits gets two buttons. Select the buttons from draft_edited.`
- Do not commit. Leave the change in the working tree and report it.

## Packets

### 262a: The Writer And The Case (core and API)

- Items 1 to 4: `writer` with `text`, `studio_version`, `newer` and `written_at`.
- Item 8: `draft_edited`, with the rule of ADR 0007 item 6 in one function.
- Item 11: `newer_writer` in the answer of the diff.

### 262b: The Notices, The Confirm And The Banner (UI)

- Items 5 to 7: the notice by case and its buttons.
- Items 9 and 10: the newer-Studio notice and the confirm in Review and in the change set.
- Items 13 to 17: the banner on Overview and its sheet.
- Item 18: the change-set write checks each written feed again.

## Mechanical checks

- Core tests: each core criterion of ADR 0269.
- API test: the keys `writer` and `draft_edited` in `GET /feeds/{id}/outside`, and `newer_writer` in `GET /feeds/{id}/diff`.
- `outsidecheck.test.mjs`: each Node criterion of ADR 0269.
- `tools/gate.sh` passes.

## Visual checks

The main session does these checks with screenshots of the harness:

- The notice of item 5 and the notice of item 6, in Light and Dark, at 1280 px and at 390 px.
- The newer-Studio notice and the confirm in Review.
- The banner on Overview and its sheet.

The human check of the operator is in ADR 0269, "Acceptance Criteria".

Result of 2026-11-28: the main session did each visual check in the harness, at 1280 px and 390 px, in Light and Dark. `$edges()` and `$overflow()` gave no finding. **Take All New Files** read the two feeds with no edits again. Then the banner went, and the feed with edits kept its mark. **Cancel** in the confirm of item 10 stopped the write.
