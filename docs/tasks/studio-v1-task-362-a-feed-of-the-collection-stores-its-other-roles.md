# Studio v1 Task 362: A Feed Of The Collection Stores Its Other Roles

Source: the operator choice of 2026-12-21 (option A), as the orchestrator session relayed, for musicindex ADR 0158 R-AGREED-1 items 1 and 4.

Decision: [ADR 0358](../adr/0358-a-feed-of-the-collection-stores-its-other-roles.md). Read it first. It owns each rule of this task. [ADR 0345](../adr/0345-catalog-and-overview.md) items 5 to 26 give the roles that it changes.

Priority: one task. The main session reviews and commits it.

Status: built. The main session corrected six findings of the independent review of 2026-12-21: each side of a link keeps its own values, a page with only other roles is not in the sheets that give a level role, a blur with no change sends nothing, a refused text goes back to the saved text, a found feed gets its label from the core, and one test fixture.

Rules for the run: do not commit. Use no file in /tmp. Use $TMPDIR, and delete your temporary files at the end. Build with CARGO_BUILD_JOBS=4. Change no file in a different repository. Write comments in Simplified Technical English (/home/citizen/.agents/skills/asd-ste100/SKILL.md). If a rule of ADR 0358 cannot be built as written, stop and report. Do not make a design choice. Change no file in `docs/` other than this file.

The code search of 2026-12-21 gives more locations: `/home/citizen/.local/share/aiwrap/codex/aiwrap-gpt/runs/20261222T025606Z-9.txt`. Examine each location before you use it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Known role type | reuse | crates/core/src/collection.rs | `PublisherRole`, `roles_from_rel`, `rel_of` and `inferred_roles` near line 1205. Do not add a variant. Each level rule continues to read only known roles. |
| Stored role set | extend | crates/core/src/collection.rs | The feed row reads `feeds.publisher_roles` with `roles_from_rel` near line 6630, and the save is near line 2536. Add the other roles to the row and to the saves. No migration. |
| `rel` division | reuse | ../musicindex-lib/publisher/src/roles.rs | `rel_roles` and `rel_set` divide a `rel`. Use them for each read. |
| Role label and dot | reuse | ../musicindex-lib/publisher/src/roles.rs | `agreed_values_label` gives the text and the dot. `crates/core/src/lookup.rs` near line 194 shows the use for a row from Music Index. |
| `rel` write | extend | crates/core/src/publisher.rs | `rel_with_other_words` near line 880 keeps other values and writes a comma list. Make it the one function that writes a `rel` with other roles, with the trailing comma of item 8. `change_rel_roles` and `set_roles` near lines 859 and 673 get the old and the new other roles. |
| First role on two sides | extend | crates/core/src/publisher.rs | The code that gives `roles_linked`. Give it the first role of item 14. |
| Feed list answer | extend | crates/api/src/routes.rs | The feed list near line 2603 gives `publisher_roles`, `roles_confirmed` and `roles_linked`. Add the fields of work step 5. |
| Role route | extend | crates/api/src/routes.rs | `PUT /feeds/{id}/role` and `PUT /feeds/{id}/links/{release}` take `roles`. Add `other_roles`. |
| Feed kind model | extend | crates/api/ui/shell.js | `feedKind`, `mediumKind`, `roleHint`, `linkRoleChoices`, `HEADINGS`, `headingIndex` and `headingOf`. |
| Dot name of a Music Index row | reuse | crates/api/ui/people.js | Near line 2657 the UI uses the dot name of the core as the class after `dot`. `.dot.neutral` is in `crates/api/ui/styles.css`. |
| Role field | extend | crates/api/ui/editor.js | The section `role` near line 5686 and `LinkRolesSheet` near line 5376. |
| Text field | reuse | crates/api/ui/editor.js | `TextField`, as the field "Title" of the same page uses it. |
| Node tests | extend | crates/api/ui-tests/shell.test.mjs | The tests of the Role menu, the headings and the link choices. |

## Rules

- No feed rule in the UI (ADR 0065). The UI makes no label and no screen word from a `rel` word, and it does not make the form of a role. It sends the typed text, divided at each comma, and the core does the rest.
- `publisher_roles` of the feed list keeps only known roles, because many callers read it for a level.
- An RSS word never goes into a class name.
- The Inbox link roles and the sheet that makes a publisher feed do not change (items 21 and 22).

## Work

1. The core: the feed row has the other roles of the set. The read divides the stored value with `rel_set`. The saves write the value of item 5. Each caller that saves a set gives its other roles, or keeps the stored ones when it changes only known roles.
2. The core: one function makes a typed list correct (items 2 to 4).
3. The core: the inferred set has the other roles of item 6.
4. The core: `set_roles` and `set_link_roles` take other roles, with the `rel` of items 7 to 10. The first role of item 14 for `roles_linked`.
5. The API: the feed list gives, for each publisher feed, `other_roles` as a list of `{ "role", "label" }` (item 12) and `role_kind` as `{ "label", "dot" }` from `agreed_values_label` (item 11). A feed with no role gives `role_kind` null. The two role routes take `other_roles` as a list of text. Update the route notes in `crates/api/src/lib.rs`.
6. The UI model: `feedKind` uses `role_kind` for a publisher feed, with the hollow rule that it has now. `roleHint` uses the labels of the core. `linkRoleChoices` adds the other roles of the page (item 18). The heading of item 19. The Role menu gives "Custom" for a set with an other role (item 17).
7. The UI: the field "Other roles" of items 15 and 16, with the id `pub-role-other`. A check box of a known role can be cleared when an other role stays in the set. The sheet "Roles on {release}" sends `other_roles`.
8. Examine each caller of `headingOf`, `headingIndex` and the text "No role" in `crates/api/ui/`. A page with a role and no level role must not show "No role" as its role text.

## Acceptance Criteria

Mechanical:

1. A core test: a set with `studio` and `record label` is saved and read again with the same roles. A stored value `artist label` reads with no other role.
2. A core test: the typed list ` Studio ,record   Label, artist` gives the other roles `record label` and `studio` and the known role `artist`. An empty set is refused.
3. A core test: the written `rel` is `label studio` for no space, `label, record label` for a space and `record label,` for one value with a space. `rel_roles` reads each result as the same roles.
4. A core test: a change of the set adds `studio` to the two sides of each link, a second change removes it, and a `rel` value that is in no set stays.
5. A core test: a publisher feed whose links give only `rel="studio"` gets the inferred other role `studio`, and `roles_linked` is true when the release side gives `studio` too.
6. An API test: the feed list gives `role_kind` with the label "Studio" and the dot `neutral` for that feed. A feed with `label`, `host` and `studio` gives "Label · Host · Studio" and the dot `label`. `PUT /feeds/{id}/role` with `other_roles` stores them.
7. Node tests of `shell.js`: `feedKind` gives the label and the dot name of `role_kind`, hollow or filled as before. The Role menu choice is "custom" for a set with an other role. A feed with only `studio` or only `producer` has the heading "Other roles", and a feed with no role has "No role". `linkRoleChoices` lists the other roles after the known roles.
8. `CARGO_BUILD_JOBS=4 timeout 3000 tools/gate.sh` passes.

Visual (the main session does these checks):

1. The Role field with "Custom" and the field "Other roles", at 1280 px and at 390 px.
2. A Catalog row and a page head with the neutral dot, in the dark theme and the light theme.

## Report

Give each changed file, the result of each criterion, and each rule that you could not build as written.
