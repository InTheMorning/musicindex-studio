> Archived: superseded by [ADR 0378](../../adr/0378-credits-and-nostr-keys.md) on 2026-12-23. ADR 0378 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0279: A Credit Name Is A Name, And Studio Fills The Key And The Website Of A Credit

- Status: Superseded by ADR 0378
- Date: 2026-11-29
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-11-29 by the operator, through the questionnaire, after the human check of task 265.
- Operator choice: Studio puts the Nostr keys and the websites of a person into the feeds where it can. The match ignores the website of a credit.
- Operator choice: "In Review" and "Ask with a button", from drawings. Studio uses the default website. The other websites stay in People and in the publisher feeds.
- Operator choice: a short address gets no button. Studio puts `https://` in the field.
- Operator choice (2026-11-29, after the first text of item 10): each website of a person goes into each publisher feed of that person that Studio can write. Only the default website goes into the credits of the feeds.
- Operator choice (2026-11-29): item 10 applies only to a publisher feed that the person is the only member of.
- Technical choices: items 4, 6, 8, 9, 13 and the elements of item 10 are choices of the main session.
- Changes: [ADR 0278](0278-people.md) items 9 and 65. A credit name is a name, and the information address of a credit has no effect on the match.
- Changes: [ADR 0276](0276-a-person-has-one-list-of-nostr-keys.md) items 5, 6, 7, 10 and 11. A credit name has no website. The sheets compare the name only, and "Used in" counts by the name only.
- Changes: [ADR 0245](../../adr/0245-review-repairs-short-addresses-and-offers-the-people-values.md) items 9 and 14. A field puts `https://` before a short address, and Review fills an empty key and an empty website of a credit.
- Changed by: [ADR 0375](../../adr/0375-undo-and-changed-fields.md) items 25 to 31, on 2026-12-23. It restates the change of the archived [ADR 0280](0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md) items 1 to 7 and 11, on 2026-11-29. Items 5, 9, 10 and 11: Studio proposes the values with **Use** and **Use All**, and Review fills nothing by itself. Item 15: no People value goes into a feed without a button of the user.
- Source: [UI findings](../../reviews/2026-11-23-ui-findings.md), findings 21, 22, 24 and 25.
- Bar: crosses modules (the core match, a migration, Review and the UI). Without this record, an agent can keep the website in the match or add a button for `https://`.

## Context

A credit name had a name and an information address. With an address, a credit of a feed counted as the person only when it had the same address. In the human check of task 265, the user added a website to a credit name. Then the 2 credits of the person stopped counting, with no warning (finding 24). The same website also showed in three places for three tasks (finding 25), and two places gave it two names (finding 21).

The address had one task: to tell apart two people with the same name. A Nostr key does that task better. The operator wants Studio to write the key and the website of a person into the credits of the feeds. A credit then matches by its name or its key.

## Decision

### The Match

1. A credit name is a name. Its identity is the normal name. A credit of a feed with that normal name is a credit of the person. The information address of the credit has no effect.
2. A credit with a key of the person is also a credit of the person, whatever its name.
3. The sheets "Add a Credit Name" and "Edit a Credit Name" have the field "Name" and the row "Nostr key". They have no field "Information address". A name row of the fold "Credited as" has the name as its title. Its line "Used in" counts the credits with its normal name. The sheets of ADR 0276 item 6 compare only the name of a credit with the credit names. The credit name of ADR 0276 item 7 gets only the name of the credit.
4. Migration 56 moves the address of each credit name into the list "Websites" of its person, with no source (ADR 0196 item 3). An address that is already in the list does not move. The default does not change. Then it removes the address from the credit names. Two credit names of one person with the same normal name become one row. The migration writes no feed and needs no vault.

### Studio Fills The Key And The Website In Review

5. Each review of a feed that the user writes fills each credit of a person in that feed:
    - A credit with no Nostr key gets the key of the person.
    - A credit with no information address gets the default website of the person.
6. Item 5 applies only to a person with one key. For a person with more keys, the credit keeps no key, and the panel of ADR 0245 item 11 gives the menu "Key".
7. Item 5 fills only an empty place. It never replaces a value. A credit with a different key or a different website shows in the panel of ADR 0245 item 11. The panel keeps **Use {name}'s Values**.
8. A website of a credit that is in the list "Websites" of the person is not a difference. Thus the other websites of a person stay in the feeds where they are.
9. The review shows the filled values in its list of changes, with the line "Added from People". The panel "Added from People" names each person and the count of the filled credits. Its button **Leave Them Out** removes the filled values of that panel from the drafts of this review.
10. The same review also fills a publisher feed of the person when these conditions are true:
    - The person is the only person of the collection with that feed in its list "Part of" (ADR 0132).
    - Studio can write that feed (ADR 0327 item 3).

    The fill is:
    - A channel with no `link` gets the default website of the person.
    - Each other website of the person gets an `atom:link` with `rel="alternate"` in the channel, when the channel does not have that address. Music Index reads this element as a website of the feed (Stophammer, `feed.atom:link[@rel='alternate']`).
    - A channel `link` with a different value does not change. Then the default website also gets an `atom:link` with `rel="alternate"`.
    - Studio removes no `link` and no `atom:link` of a publisher feed.
11. The core makes the fill (ADR 0065). The UI shows the result. The fill changes only the drafts of the feeds of the review. Each write still needs the review of its diff (ADR 0007).
12. A picture of a credit does not change by item 5. The panel of ADR 0245 item 11 still offers it with the button.

### Short Addresses

13. An address field can hold a text of ADR 0245 item 2. When the focus leaves the field, Studio puts `https://` before that text. The field shows the new text. Undo puts the typed text back (ADR 0227). The field gives no button **Add https://**.
14. The panel of ADR 0245 item 6 does not change. It repairs a short address that is already in a hosted feed, with its button.

### The Rule Of A Button

15. ADR 0245 item 14 now reads: Studio replaces no value with a People value without a button of the user. Item 5 fills an empty key or an empty website in Review, and item 13 puts `https://` before a short address in a field.

## Alternatives Considered

- Keep the website on a credit name, and warn before a save that removes credits. Not chosen: the operator wants the website only in "Websites", and the key tells two people apart.
- Fill the drafts of each feed of the person when the user saves the person. Not chosen: the operator selected "In Review". The feeds that the user does not edit stay as they are.
- Replace a different key or website by itself. Not chosen: a difference can be intentional.
- Show **Add https://** below the field. Not chosen: the operator selected "no button".

## Consequences

- Two different people with the same name in the feeds of one collection count as one person until their credits have keys. The fold "Credited as" shows the count of the credits of each name, so the user can see it.
- More feeds get the key of the person, and Music Index can link more credits.
- A publisher feed with two or more members gets no website from People. Its websites stay as the user writes them on its page.
- A user who does not want a filled value selects **Leave Them Out** for that review. The next review fills it again.

## How This Decision Is Checked

Mechanical:

- A core test: a credit with the name of a credit name and a different information address is a credit of the person (items 1 and 2).
- A core test of migration 56: the address of a credit name goes into "Websites", and two credit names with the same normal name become one row (item 4).
- A core test of the fill: an empty key and an empty website get the values of the person. A different value does not change. A person with two keys gives no key. A website in the list "Websites" gives no difference (items 5 to 8). A publisher feed gets the default in an empty `link` and the other websites as `atom:link` with `rel="alternate"`, and a different `link` does not change. A publisher feed with two members gets no website (item 10).
- A Node test of the address field model: a short address gets `https://` when the focus leaves, and a text with a space does not (item 13).
- `tools/gate.sh` passes.

Visual, by screenshots of the main session at 1280 px and 390 px, in the two themes:

- The sheet "Edit a Credit Name" with no address field (item 3).
- A review with the panel "Added from People" and the line "Added from People" in the list of changes (item 9).
- A website field after the focus leaves a short address (item 13).

Human:

- The operator adds a website to a person whose credits have none, opens a release of that person, and sees the filled website in Review before the write.
