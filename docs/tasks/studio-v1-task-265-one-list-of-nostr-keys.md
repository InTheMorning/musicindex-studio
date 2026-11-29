# Studio v1 Task 265: One List Of Nostr Keys

Plan: [Studio v1 phase plan](../plans/studio-v1-phase-plan.md).
Decision: [ADR 0276](../adr/0276-a-person-has-one-list-of-nostr-keys.md) items 1 to 15.
Source: [UI findings](../reviews/2026-11-23-ui-findings.md), findings 12 and 16.

Status: done (265a 84fa0de, 265b 633688f). The visual check of the main session and the human check passed on 2026-11-29. The human check gave findings 20 to 25 in the UI findings file.

- Technical choice (main session): the migration has a Rust step. It runs in the transaction of its SQL, before the SQL drops the column. The current hooks (`RELATIVE_LIBRARY_MIGRATION`, `APP_KEYS_MIGRATION`) run after the commit. This step must not, because a failure must leave the old schema and the old rows.
- Technical choice (main session): the count "credits" of a name row is the sum of the places of the matching credit rows. A credit row with no place counts as one credit.
- Technical choice (main session): the person JSON gets `key_uses` (one entry for each key) and `credits_with_no_key` (ADR 0276 item 13). `credit_name_uses` gets `credits`.

## Goal

Build ADR 0276. Each key of a person is in `person_keys` only. A credit name has a name and a website, and no key. The fold "Credited as" shows the name rows, then the key rows. One migration moves the keys out of `person_credit_names`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Migration list | extend | crates/core/src/collection.rs | `MIGRATIONS` (line 26) gets migration 54. `run_migrations` (line 1595) gets one hook that runs a Rust step inside the transaction of a migration, before its SQL. |
| Key insert | reuse | crates/core/src/people.rs | `insert_key` (line 1064). Each form and each sheet uses it for a key. |
| Credit name insert | extend | crates/core/src/people.rs | `insert_credit_name` (line 1124) loses the parameter `npub`. `add_credit_name` (line 1170) keeps it and calls `insert_key` in the same transaction. |
| Credit name change | extend | crates/core/src/people.rs | `change_credit_name` (line 1191) removes no key. A key goes through `insert_key`. |
| Suggestion writes | extend | crates/core/src/people.rs | `make_person` (line 3086) and `add_to_person` (line 3204) put the key of a credit into `insert_key` and the name into `insert_credit_name`. |
| Credit link of a change set | extend | crates/core/src/change_set.rs | `link_credit_name` (line 1695): no key in the credit name. The key of the person stays in its list. |
| Credit name uses | extend | crates/core/src/people.rs | `credit_name_uses` (line 2618) matches by the normal name and the website, whatever the key, and adds `credits`. |
| Key uses | new | crates/core/src/people.rs | Searched people.rs (`credit_name_uses`, `uses`, `person_credits`) and change_set.rs: no count of the credits of each key. Add `key_uses(collection, person)`. |
| No-key count | reuse | crates/core/src/people.rs | `uses` (line 2300) gives `no_key` for each place (line 2226). The sum is `credits_with_no_key`. |
| Undo snapshots | reuse | crates/core/src/people.rs | `MERGE_TABLES` (line 3568) and the delete snapshot (line 3724) read `SELECT *`. The migration deletes the rows of `person_merge_undo` and `delete_undo` that hold a person (collection.rs lines 681 and 689). |
| Person JSON | extend | crates/api/src/people.rs | `person_value` (line 109) adds `key_uses` and `credits_with_no_key`. |
| Fold rows | extend | crates/api/ui/people.js | `creditNameRows` (line 654), `keyOnlyRow` (line 674), `keysWithNoCreditName` (line 681), `creditFoldSummary` (line 684). |
| Credit name edit | extend | crates/api/ui/people.js | `creditNameEdit` (line 991) starts with an empty key. `linkBody` (line 954) does not change. |
| Already in the person | extend | crates/api/ui/people.js | `sameCreditName` (line 2136) compares only the name and the website. `hasItem` (line 2149) checks the key in `person.keys`. |
| Fold render | extend | crates/api/ui/peoplepages.js | The fold (lines 1204 to 1214). The removal of a name row sends one DELETE. |
| People tests | extend | crates/core/src/people.rs | Tests at lines 5179, 5369, 7265, 7790, 7818, 7946, 8015 and 8050. |
| Schema test | extend | crates/core/src/collection.rs | The schema version test at line 5561 gives 54. |
| API tests | extend | crates/api/src/tests.rs | Tests at lines 11084, 15524 and 15861. |
| UI tests | extend | crates/api/ui-tests/people.test.mjs | Tests at lines 694, 814, 821, 974, 1677 and 1738. |

## Constraints

- No feed rule in the UI (ADR 0065). The core gives each count. The UI calculates no match.
- The migration writes no feed and needs no vault (ADR 0276 item 15).
- `normal_name` (people.rs line 92) gives the normal name. SQL `lower()` is not the same, so the identity is calculated in Rust.
- Do not make a changed copy of a function. Extend it.
- Write comments in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. A new comment cites ADR 0276.
- A test message names the owner and the fix, for example: `ADR 0276 item 3: person_credit_names must have no column npub. Drop it in migration 54.`
- After an edit of `crates/api/ui/*.js`, copy the file to a `.mjs` file in `.studio-dev/` and run `tools/node --check` on the copy.
- Do not commit. Leave the change in the working tree and report it.

## Packets

### 265a: The Core, The Migration And The API (items 1 to 7, 11, 13, 15)

- `CreditName` loses `npub`. `insert_credit_name(db, id, name, href)` gives the identity of `Identity::of(name, href, "")`. A credit name with no name is refused.
- `add_credit_name(collection, id, name, href, npub)`: one transaction. A non-empty `npub` goes through `insert_key` first. A non-empty name then goes through `insert_credit_name`. With a key and no name, only the key goes in, and the function gives the key row ID. A conflict of the key or of the name changes nothing. With no name and no key, refuse.
- `change_credit_name(collection, id, credit_name_id, name, href, npub)`: the update changes the name, the website and the identity. A non-empty `npub` goes through `insert_key`. No key is deleted. One transaction.
- `make_person` and `add_to_person`: for each selected credit `(name, href, npub)`, `insert_key` for a non-empty `npub`, and `insert_credit_name` for a non-empty name. Keep the one transaction of ADR 0270 item 30.
- `link_credit_name` (change_set.rs): `add_credit_name(collection, id, &person.name, &person.href, "")`.
- `CreditNameUse` gets `credits: usize`. A credit row matches a credit name when `normal_name(row.name)` is the normal name of the credit name and, when the credit name has a website, `row.href.trim()` is that website. The key of the row has no effect. `feeds`, `title` and `roles` use the same match.
- `key_uses(collection, person) -> Vec<KeyUse>` with `{ id, credits }`: the credits of the feeds whose lowercase `npub` is the key.
- `credits_with_no_key`: the sum of `no_key` of the places of `uses` (ADR 0272 item 4).
- Migration 54 and its Rust step, in one transaction:
  1. For each row of `person_credit_names` with a non-empty `npub`, in the sequence of `id`:
     - When no row of `person_keys` has the key, insert it for the person of the credit name, with the `evidence` and `linked_at` of the credit name.
     - When a row has it for a different person, keep that row.
     - Calculate the new identity with `Identity::of(name, href, "")`. With no name, delete the credit name. When a different row has the new identity, delete this row. Else update `identity`.
  2. Delete the rows of `person_merge_undo` and the person rows of `delete_undo`.
  3. The SQL drops the column `npub` of `person_credit_names`.
- `GET /people/{id}`: `key_uses` and `credits_with_no_key`. `GET /people/export`: no `npub` in a credit name.
- Tests: each core criterion and the migration criterion of ADR 0276 "Acceptance Criteria". The migration test makes a schema 53 collection with the five cases and the undo rows, then opens it.

### 265b: The UI Models, The Fold And Their Tests (items 4, 5, 6, 8 to 14)

- `creditFoldSummary(person)`: the line "1 name" or "N names", then "1 Nostr key" or "N Nostr keys", joined with " · ".
- `creditNameRows(person)`: one row for each credit name. The title is "{name} · {website}" when `href` is not empty, else the name. The attributes are "Used in" and "Roles". "Used in" reads "1 feed · 1 credit", "1 feed · N credits", "N feeds · N credits", or "No feed yet". No "Website" and no "Nostr". The row has `creditId` and no `keyId`.
- `keyRows(person, profiles)` replaces `keyOnlyRow` and `keysWithNoCreditName`: one row for each key of `person.keys`. Title and "Nostr" as `keyOnlyRow` gives now. "Used in" from `key_uses`: "1 credit", "N credits" or "No credit yet". When `credits_with_no_key` is more than 0, the extra line "1 credit with a name of this person has no key" or "N credits with a name of this person have no key".
- `creditNameEdit(credit)`: `start.npub` is null.
- `sameCreditName`: name and website only. `hasItem` of a credit: the credit name is in the person and, when the item has a key, the key is in `person.keys`.
- peoplepages.js: the fold shows `creditNameRows`, then `keyRows`. The removal of a name row sends only `DELETE /people/{id}/credit-names/{creditId}`. A key row keeps `remove('keys', keyId)`.
- `CREDIT_FOLD_HINT` does not change in this task (finding 15 is open).
- Tests: each Node criterion of ADR 0276.

## Checks

Mechanical:

- `tools/gate.sh` passes.
- The tests of packets 265a and 265b pass.

Visual (main session, `tools/drive-ui.mjs`):

- The fold "Credited as", closed and open, with one name row with a website and one key row with the no-key line. 1280 px and 390 px, Light and Dark. `$edges()` gives no result.

Human (operator):

- With a copy of the real collection, the page of MaryKateUltra shows one name row and one key row, and the head shows her profile.
