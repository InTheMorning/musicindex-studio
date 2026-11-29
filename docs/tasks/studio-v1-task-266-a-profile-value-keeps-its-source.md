# Studio v1 Task 266: A Profile Value Keeps Its Source

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Decision: [ADR 0196](../adr/0196-a-person-keeps-a-list-of-pictures-and-websites-with-a-default.md) item 9, with the operator choice of 2026-11-29.
Source: the human check of task 265 on 2026-11-29.

Status: done. The main session checked the saved row by screenshots on 2026-11-29: "From the Nostr profile of npub177fz5…yqx0aaq7", at 1280 px and 390 px. The fit at 390 px and 761 px gives no finding with the page at its top.

- Technical choice (main session): the source of a Nostr profile is a new optional field `profile` of `PersonValue`, with the `npub` of the profile. The page source `source` does not change. A value has a page source, a profile source or no source. It never has both.
- Technical choice (main session): migration 55 adds the column `source_npub TEXT` to `person_values`. The old rows keep `NULL`, and they keep the line "Added in Studio".
- Technical choice (main session): a `npub` is public. The new column holds no secret (ADR 0108).

## Goal

A picture or a website that the user adds from a suggestion of a Nostr profile keeps the `npub` of that profile. After Save, its row says "From the Nostr profile of {name}". `{name}` is the name of the profile, else the short key.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Migration list | extend | crates/core/src/collection.rs | `MIGRATIONS` gets migration 55: `ALTER TABLE person_values ADD COLUMN source_npub TEXT`. |
| Person value | extend | crates/core/src/people.rs | `PersonValue` gets `profile: Option<String>` with `#[serde(default)]`. |
| Value insert | extend | crates/core/src/people.rs | `add_person_value` writes `source_npub`. `replace_person_values` and `value_source_for_kind` keep the profile of each value. |
| Value read | extend | crates/core/src/people.rs | `person_values_of` reads `source_npub` into `profile`. |
| Merge and undo | reuse | crates/core/src/people.rs | `MERGE_TABLES` and the delete snapshot copy the rows of `person_values` with each column. Confirm that the new column moves with them, and change nothing if it does. |
| Save body | extend | crates/api/ui/people.js | `saveBody` sends `profile` of each item. |
| Add a value | extend | crates/api/ui/people.js | `addPersonValue(values, kind, value, source = null, profile = null)`. |
| Source line | extend | crates/api/ui/people.js | `personValueLine(source, profile = null, profiles = null)`. With `profile`, the line is `From the Nostr profile of ${profileName(profile, profiles) \|\| shortKey(profile)}`. |
| Suggestion Add | extend | crates/api/ui/peoplepages.js | The Add button of a suggestion row (near line 467) passes the `npub` of the first profile source of the row, when the row has one. The saved row (near line 497) gives `item.profile` and the profiles to `personValueLine`. |
| Suggestion rows | reuse | crates/api/ui/people.js | `detailList` and `detailSourceText` already know the source kind `profile` and its `npub`. If a row does not give its sources to the page, extend the row with `profile` (the first profile `npub`). |
| Core tests | extend | crates/core/src/people.rs | Add a test: a website with `profile` saves and reads back with the same `profile`. A value with no source reads back with `profile: None`. |
| Schema test | extend | crates/core/src/collection.rs | The schema version test gives 55. |
| UI tests | extend | crates/api/ui-tests/people.test.mjs | Add tests of `personValueLine` with a profile (name known, name not known), of `addPersonValue` with a profile, and of `saveBody` with `profile`. |

## Constraints

- No feed rule in the UI (ADR 0065). This task changes no feed.
- Studio applies no profile value without a button of the user (ADR 0245 item 14). Only the Add button sets `profile`.
- Do not make a changed copy of a function. Extend it.
- Write comments in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. A new comment cites ADR 0196 item 9.
- A test message names the owner and the fix, for example: `ADR 0196 item 9: a value from a Nostr profile keeps its npub. Read source_npub in person_values_of.`
- After an edit of `crates/api/ui/*.js`, copy the file to a `.mjs` file in `.studio-dev/` and run `tools/node --check` on the copy.
- Do not commit. Leave the change in the working tree and report it.

## Acceptance Criteria

Mechanical:

- The core test reads back `profile` for a value that has one, and `None` for a value with no source.
- The schema version is 55.
- `personValueLine(null, 'npub1…', profiles)` gives "From the Nostr profile of {name}" when `profiles` has the name, else the short key. `personValueLine(null)` gives "Added in Studio".
- `saveBody` sends `profile` for each picture and website.
- `tools/gate.sh` passes.

Visual (main session, by screenshots):

- On the page of a person with a key whose profile has a picture, select **Add** on the profile suggestion, then **Save**. The row shows "From the Nostr profile of {name}".
