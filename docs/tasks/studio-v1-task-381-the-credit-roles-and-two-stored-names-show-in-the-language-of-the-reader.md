# Studio v1 Task 381: The Credit Roles And Two Stored Names Show In The Language Of The Reader

Decisions: musicindex ADR 0162 (R-LANG-10), [ADR 0378](../adr/0378-credits-and-nostr-keys.md) items 14 to 19, [ADR 0385](../adr/0385-collections-and-account-transfer.md) item 10, [ADR 0366](../adr/0366-file-hosts-and-uploads-by-hand.md). Plan: [translation plan](../plans/translation-plan.md).

The role menus show each role and group in the language of the reader, and a feed gets only the English words.
"Main collection" and "Temporary area" also show in that language while the user does not change them.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Role list and its names | reuse | ../musicindex-lib/language/src/credit_roles.rs | It replaces the list of the core. |
| Role forms of a feed | extend | crates/core/src/roles.rs | It keeps `wire` and `normalize_role`. It finds the menu entry of a credit with `find_group` of the crate. |
| Role menu model | extend | crates/api/ui/roles.js | An option gets the feed value and the shown name. The core gives the entry of a feed credit. |
| Text module of the core | reuse | crates/core/src/text.rs | It gives the two default names. |
| Default names | new | crates/core/src/default_name.rs | Searched `../musicindex-lib` and `crates/`. No component compares a stored name with its default. |

## Work

1. Pin musicindex-lib `2547789`. It has the neutral French names of R-LANG-10 item 9. Delete the role list of the core and its messages.
2. `GET /api/v1/roles` gives `name` and `shown` for each group and each role.
3. A role in a sentence of the core uses the group of the feed for its name.
4. The API gives the shown name of a collection and of a temporary area in the language of the request.
5. A save of the shown default name stores the English default again.
6. Compare a feed group with the list only with `find_group` of the crate. `POST /api/v1/roles/find` gives the result to the role menu.
7. Show a listed role and its group with the names of the list in each place that shows a credit: People, the credit pickers, Review, the merge and the sentences of the core. English also uses these names (R-LANG-10 item 4). The API answers give the group with the role.

## Acceptance Criteria

Mechanical:

- A credit from the French role list has the English role and group in the feed (R-LANG-10 check 7).
- An option value of the role menu holds only the feed values.
- "Editor" gets the name of its feed group.
- A new credit with the role "Editor" and the group `video-post-production` keeps that group at the draft save, and the role menu selects it.
- A name that the user changed shows as stored.
- The role `vocalist` shows as "Vocalist", and `chief whistler` shows as the feed gives it.
- A change between two forms of one role shows the two feed values in Review.

Visual:

- The role menus, the collection list and the file host list show the same English texts as before.
- The role lines of People, the credit pickers and Review show the names of the list at 1280 px and at 390 px.
- When the walk asks for the role list in French, the menus show French names and fit at 390 px.

## Choices, Open For The Operator

Operator choice, 2026-12-26, main session. Each line is open for a reversal:

- A role line shows the text of the feed until the answer of the core comes. Then the page draws the line again.
- When a change has two forms of one role or group, Review shows the feed values, because the two names are equal.
- The People answers with no group use the first group of the role ([finding 242](../reviews/2026-11-23-ui-findings.md)). The English names are equal in each group.
- A summary line always shows the group of the feed. The group can be unknown, or it can be a group without the role.
- The menu "Group" of an other role selects the group of the feed. An unknown group is one more option.
- The name decides if a collection has the default name. The folder cannot, because a replacement gives the collection a new folder. Thus a different collection that the user names "Main collection" also shows translated.
- A move of a deleted host with the name "Temporary area" shows that name translated. The host has no row that gives its type.
- The name of a backup ZIP file keeps the stored name.
- The operation of a move keeps the stored host names, and Studio translates them when it shows them.
- The page asks for English until Studio has a French page file. Thus no user sees the French drafts now.
- When the user changes the role or the group of a credit with the group `video-post-production`, the feed gets the list form `video post-production` (ADR 0378 item 16). Each other change keeps the group text.
- The browser sends the credit texts of a page to the core in one request. The summary line shows the text of the feed until the answer comes, and the role menu shows "Loading the roles…".
