> Archived: superseded by [ADR 0378](../../adr/0378-credits-and-nostr-keys.md) on 2026-12-23. ADR 0378 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0276: A Person Has One List Of Nostr Keys

- Status: Superseded by ADR 0378
- Date: 2026-11-29
- Owner: operator
- Accepted: 2026-11-29 by the operator, through the questionnaire with mockups. The operator selected one list of Nostr keys for each person. A key from each form goes into that list. The fold "Credited as" shows a name row and a key row separately. A key row tells how many credits with a name of the person have no key.
- Accepted: 2026-11-29 by the operator, through the questionnaire, for finding 16. A name row gives its website on its title line, and it has no line "Website" (item 10).
- Technical choices: the main session selected items 2 to 8, 10, 11 and 13 to 15. The operator did not receive them as a question.
- Bar: difficult to change later, because a migration changes the data of each person. It also crosses modules: the collection schema, the People module of the core, the change sets, the API and the view models of the UI.
- Changes: [ADR 0270](0270-people.md) items 9, 30 and 52.
- Changes: [ADR 0140](../../adr/0140-a-credit-name-shows-where-it-is-used.md) items 1, 3, 4 and 5.
- Changes: [ADR 0146](../../adr/0146-link-words-already-marks-and-credit-edits.md) item 6, the last sentence.
- Changes: [ADR 0118](../../adr/0118-member-of-offers-a-credit-on-the-artist-feed.md) item 11, for the key of the linked credit name.
- Changes: [ADR 0227](0227-undo-and-redo.md) item 16, for the migration only.
- Uses: [ADR 0332](../../adr/0332-people.md) items 53 and 65 for the matches of a credit. [ADR 0272](../../adr/0272-add-to-a-person-write-the-key-and-start-with-what-studio-found.md) items 4 and 5 for a credit with no key. [ADR 0123](../../adr/0123-one-type-of-value-has-one-picker.md) item 5 for the key field of "Add a Credit Name". [ADR 0385](../../adr/0385-collections-and-account-transfer.md) for an account archive.
- Source: [UI findings](../../reviews/2026-11-23-ui-findings.md), findings 12 and 16.
- Changed by: [ADR 0279](0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md) items 3 and 4, on 2026-11-29. Items 5, 6, 7, 10 and 11: a credit name has no website, and the match and "Used in" use the name only.

## Context

- A person keeps a Nostr key in two tables. **Add a Nostr Key** writes `person_keys`. **Add a Credit Name** has its own key field. It writes the key only into the row of the credit name in `person_credit_names`.
- Many parts read only `person_keys`. They are the head of the page of a person, the Lightning address of the profile, the picker of "Add a Credit" and "Find a Nostr profile". "Correct the Feeds" and the key match of "More from your feeds" also read only `person_keys`. For these parts, a key from **Add a Credit Name** is not a key of the person.
- On 2026-11-29, the operator made the person MaryKateUltra and typed her key in **Add a Credit Name**. The head showed no profile, so the operator typed the key again in **Add a Nostr Key**. Then the fold "Credited as" showed two rows with the name "MaryKateUltra". One row had the key and no feed. The other row had the feed and no key.
- The sheet "Check: {name}" writes the key into both tables. Only the manual path writes one table.
- The match of a credit already uses each key of `person_keys`. A credit with a key of the person is a credit of the person (ADR 0332 item 53). Thus a key in the row of a credit name adds no match.
- The mockups are in `.studio-dev/mockup-one-person/shots`, at 1100 px and 390 px.

## Decision

### The Data Of A Person

1. Each person has one list of Nostr keys, in `person_keys`. Each key of a person is in that list and only in that list. A credit with a key of the list is a credit of the person (ADR 0332 item 53).
2. A credit name has a name and a website, and no key. Its identity is the normal name with the website, else the normal name. This changes ADR 0270 item 9.
3. The column `npub` of `person_credit_names` goes. No code reads a key from a credit name.

### The Forms

4. "Add a Credit Name" keeps its field "Nostr key" (ADR 0123 item 5). A key in that field goes into the key list of the person. The key and the credit name go in one transaction. A key of a different person refuses the form, and nothing changes. With a key and no name, the form adds only the key.
5. The button "Edit" of a credit name opens the same sheet. The sheet has the saved name and website, and an empty field "Nostr key". A key in that field goes into the key list. A change of a credit name removes no key. This changes the last sentence of ADR 0146 item 6.
6. The sheet "Check: {name}", "More from your feeds" and "Add to a Person" put each key of a selected credit into the key list. They put the name of the credit into the credit names. Each of them uses the one transaction of ADR 0332 item 30. This changes ADR 0270 item 30.
    - An item of these sheets is already in the person when the person has its credit name and its key. Studio compares the name and the website with the credit names, and the key with the key list.
7. Before the core makes the change set of a new credit, it links a credit name to the person (ADR 0118 item 11). That credit name has the name and the information address of the credit, and no key. The key of the credit goes into the key list. This changes ADR 0118 item 11.

### The Fold "Credited As"

8. The summary line reads "Credited as {name}", then the number of names and the number of Nostr keys. An example is "1 name · 1 Nostr key". The name follows ADR 0140 item 1. This changes ADR 0140 item 1.
9. The fold shows a row for each credit name, then a row for each key. A name and a key are never one row. This changes ADR 0140 item 4.
10. A name row has the name as its title. When the credit name has a website, the title is "{name} · {website}". The row has the lines "Used in" and "Roles". It has no line "Website" and no line "Nostr". The list "Websites" of the person does not change. This changes ADR 0140 item 3.
11. "Used in" of a name row counts the credits of the feeds with the normal name of the row. When the row has a website, the credit must also have that website. The key of the credit has no effect, as in ADR 0332 item 65. The line gives the feeds and the credits, for example "1 feed · 2 credits", else "No feed yet".
12. A key row has the profile name of the key as its title, else the short key. It has the line "Nostr" with the profile name and the short key. Its line "Used in" counts the credits of the feeds with this key, else it reads "No credit yet".
13. Some credits of the person can have no key. Then each key row also has the line "N credits with a name of this person have no key". These credits are the credits of ADR 0272 item 4, in all the feeds. The core gives N.
14. **Remove from {name}** on a name row removes only that credit name. On a key row, it removes only that key. A removal changes no feed. This changes ADR 0140 item 5.

### The Migration

15. One migration of the collection moves each key out of `person_credit_names`. It writes no feed and needs no vault. It applies these rules to each credit name with a key:
    - When no person has the key in `person_keys`, the key goes into the key list of the person of the credit name.
    - When a different person has the key in `person_keys`, the key stays with that person.
    - The credit name gets the identity of item 2 from its name and its website.
    - A credit name with no name goes.
    - The new identity can be the identity of a different credit name. Then the migrated credit name goes, and the other credit name stays with its person.
    - The migration deletes the undo data of the last merge and of the last deletion of a person. This changes ADR 0270 item 52 and ADR 0227 item 16 for the migration only.

## Alternatives Considered

- Keep the key in the credit name and copy it into the key list. Not chosen: two places then hold one key, and an edit or a removal must change both.
- A credit name refers to a row of the key list. Not chosen: a name and a key match a credit separately (ADR 0332 items 53 and 65). Thus the reference adds no match.
- One row for a name and a key with the same value, as ADR 0140 item 4 gave. Not chosen by the operator. The row looked like a merge of two rows.
- The migration stops when it finds a conflict. Not chosen: an older collection then does not open. The rules of item 15 keep each key and each name with one person, and they change no feed.
- A credit name identity that is unique for each person, not in the collection. Not chosen: then two persons can have one credit name, and a credit is a credit of two persons (ADR 0332 item 9).
- The migration keeps the undo data and the restore ignores the column `npub`. Not chosen: the restore then puts back a credit name with the old identity of a key.

## Consequences

- A key from each form shows at once in the head and in the Lightning address of the profile. It also shows in the picker of "Add a Credit", in "Correct the Feeds" and in **Write the Key in N Credits…** (ADR 0272 item 5).
- The fold of MaryKateUltra shows one name row and one key row after the migration.
- A name row counts a credit with the name and a different key. "Check your feeds" gives that key as a finding (ADR 0332 item 64).
- In a conflict of item 15, a credit name can go from a person. The credits of the feeds do not change, and the key stays with one person. A credit with that name and no key is then a credit of the other person only.
- After the update, Studio cannot undo a merge or a deletion of a person from before the update.
- `GET /people/export` gives no key in a credit name. An account archive of an older Studio gets the migration when the collection opens (ADR 0262).

## Non-Goals

- A change of a credit of a feed. Only "Correct the Feeds" writes a key into a feed, through Review.
- The findings 13 and 15 to 18. They stay open in the findings file. Item 11 changes only the count of "Used in".
- A copy of the website of a credit name into the list "Websites" of the person. The operator did not choose it for finding 16.

## Acceptance Criteria

Mechanical:

- A core test: `add_credit_name` with a key adds the key to `person_keys`. The credit name has no key. The key of a different person gives a refusal and no change. A key with no name adds only the key (item 4).
- A core test: a change of a credit name keeps each key of the person (item 5).
- A core test: a suggestion with a keyed credit adds the key to the key list and the name to the credit names, in one transaction (item 6).
- A core test: the change set of a new credit links a credit name with no key. The key of the credit is in the key list (item 7).
- A Node test: an item of "Add to a Person" with the credit name and the key of the person is already in the person (item 6).
- A core test: the migration gives each case of item 15. The cases are a free key and a key of a different person. They are also a credit name with no name, and the same identity at the same person and at a different person. The undo data goes.
- A core test: the schema has no column `npub` in `person_credit_names` (item 3).
- A core test: "Used in" of a name row counts a credit with the name and no key, and a credit with the name and a key (item 11). The count of item 13 is the sum of the counts of ADR 0272 item 5.
- A Node test: the fold model gives the summary line, the name rows and then the key rows, with the lines of items 10 to 13. A name row with a website has the title "{name} · {website}" and no line "Website".
- A Node test: **Remove from {name}** of a name row gives the removal of the credit name. Of a key row, it gives the removal of the key (item 14).

Visual, by the main session:

- The fold "Credited as", closed and open, with one name row and one key row. The check uses 1280 px and 390 px, in Light and Dark. `$edges()` gives no defect.

Human, by the operator:

- With a copy of the real collection, the page of MaryKateUltra shows one name row and one key row. The head shows her profile.
