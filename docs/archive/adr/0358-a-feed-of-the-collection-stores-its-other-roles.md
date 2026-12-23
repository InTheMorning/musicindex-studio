> Archived: superseded by [ADR 0383](../../adr/0383-catalog-and-overview.md) on 2026-12-23. ADR 0383 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0358: A Feed Of The Collection Stores Its Other Roles

- Status: Superseded by ADR 0383
- Date: 2026-12-21
- Owner: operator
- Accepted: 2026-12-21. Operator choice, 2026-12-21, as the orchestrator session relayed: option A. Studio stores an other role of a collection feed as text, and the Role menu accepts a typed word (musicindex ADR 0158 R-AGREED-1 items 1 and 4).
- Technical choices: items 3 to 6, 9, 12 to 14, 16 and 18 to 20 are choices of the main session. The operator did not receive them as a question. The operator can change each of them.
- Changes: [ADR 0345](0345-catalog-and-overview.md) items 5, 7, 10, 11, 13, 16, 18, 19 and 24. The set of a feed of the collection also holds other roles.
- Uses: musicindex ADR 0158 R-AGREED-1 and R-AGREED-2 for the role label and the dot. Stophammer ADR 0049 §6 for the form of a role and of a `rel`. [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md) for the place of each rule.
- Bar: crosses modules (the collection, the publisher core, the API feed list and the UI), and opposite choice by mistake. ADR 0345 item 5 said that the set of a collection feed holds only known roles. Without this record, an agent drops a typed role at the save, or writes a copy of the label rule in the UI.

## Context

- musicindex ADR 0158 makes each agreed `rel` word a role. Commit `08b43fa` built the role label of a row from Music Index with the functions of musicindex-lib.
- The collection kept only the nine known roles (ADR 0345 item 5). A page whose links give only `studio` had no role in Studio. It showed "Feed", and the Catalog put it in "No role".
- The person could not give a page a role that is not in the list.

## Decision

### The Set

1. The role set of a publisher feed of the collection holds known roles and other roles. An other role is a `rel` value that is not one of the nine known roles, for example `studio` or `record label`.
2. An other role has the form of Stophammer ADR 0049 §6: no white space at the start or the end, one space for each run of white space, and lowercase letters. It can hold a space. It cannot hold a comma.
3. A set has each role one time. A known role that the person types as an other role is a known role.
4. A set with one or more other roles and no known role is a correct set. An empty set stays an error.
5. The collection keeps the set in the column `feeds.publisher_roles`: the known roles in the sequence of ADR 0345 item 5, then the other roles in alphabetical sequence. The value has the form of item 8. The schema does not change, and a collection from before this record reads as before, because it holds only known roles.
6. The inferred set (ADR 0345 item 7) also holds each other role that the `rel` of a channel `remoteItem` with `medium="music"` or `medium="musicL"` gives.

### The Written `rel`

7. A written `rel` lists the known roles of the link first, then its other roles in alphabetical sequence.
8. When no value has a space, one space is between two values. When a value has a space, the `rel` is a comma list with ", " between two values. A list of one value with a space ends with a comma, for example `record label,`. Without the comma, a reader divides the value into two roles.
9. A change of the set of a feed adds a new other role to each link of the feed. It removes a removed other role from each link (ADR 0345 item 24). A `rel` value that is not in the old set and not in the new set stays.
10. Review writes the two sides of each changed link (ADR 0251). Each side keeps its own values and gets the same change. Studio does not copy a role from one side to the other side, because a release has one label ([ADR 0257](../../adr/0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) item 10a).

### The Label, The Dot And The First Role

11. The core gives the type label and the dot color name of each publisher feed in the feed list. It makes them with `agreed_values_label` of musicindex-lib from the full set. The UI has no copy of the rule (ADR 0065). The UI still selects a filled or a hollow dot from `roles_linked` and `roles_confirmed` (ADR 0345 item 11).
12. The core also gives the screen word of each other role of the set. The UI shows these words and makes none.
13. A feed with only other roles shows those roles, not "Feed". Its dot has the neutral color (musicindex ADR 0158 R-AGREED-2 item 3). An RSS word is not a class name.
14. The first role of a set (ADR 0345 item 19) is the first role of the label: the first known role, or the first other role when the set has no known role. `roles_linked` uses this role.

### The Role Field

15. The choice "Custom" of the Role field shows the check boxes of the known roles, and after them one text field "Other roles". The person types one role, or more roles with a comma between two roles.
16. The hint of the field is: "A role that is not in the list, for example studio. Put a comma between two roles." The field applies its value when the person leaves it. The core makes the form of item 2.
17. The menu shows "Custom" for a set with an other role.
18. The sheet "Roles on {release}" shows a check box for each other role of the page, after the known roles.

### The Catalog

19. A publisher feed with a role and no level role is below the heading "Other roles", after "Artists". This is a page with only credit roles or other roles. The heading "No role" holds only a feed with no role.
20. An other role makes no level (ADR 0345 item 17), and a change of the other roles moves no page between two level headings.

### Not In This Record

21. A link of the Inbox keeps only known roles. An other role in a claim is not shown and not accepted.
22. The sheet that makes a publisher feed keeps its three roles.

## Alternatives Considered

- A new column for the other roles. Not chosen: one column with the `rel` form needs no migration, and a version of Studio from before this record reads the known roles of the same value.
- A new variant of `PublisherRole` that holds text. Not chosen: the type is `Copy` and has about 400 uses, and each level rule reads only known roles.
- The heading "Backstage" for item 19. Not chosen by the main session: on Music Index, Backstage also holds the labels and the publishers, and in the Catalog they have their own headings. The operator can select a different word.
- No trailing comma for one role with a space, and a refusal of such a set. Not chosen: the operator choice lets a role hold a space.

## Consequences

- A page with the links `rel="studio"` shows "Studio" with a neutral dot, and the person can confirm that role.
- A feed that Studio writes can have a `rel` that is a comma list. Stophammer reads the two forms.
- An old version of Studio that opens the same collection shows only the known roles. If the person changes the roles there, the set loses its other roles. Each link keeps its other `rel` values.

## Invariants

- The UI makes no role label and no screen word of a role from a `rel` word.
- No level rule reads an other role.

## Open Points

- Item 8: the trailing comma of a list of one value. The functions `rel_roles` and `rel_set` of musicindex-lib read it as one role. The main session did not examine the reader of Stophammer. The orchestrator session gets this point.
- Item 19: the word "Other roles" is a choice of the main session.
- Item 15: the operator did not see a drawing of the field. The screenshot of the built field goes to the operator through the orchestrator session.

## Checks

Mechanical:

- A core test: a set with `studio` and `record label` is saved and read again with the same known roles and other roles. A stored value from before this record reads with no other role (item 5).
- A core test: the core makes the form of item 2, moves a typed known role to the known roles and refuses an empty set (items 2 to 4).
- A core test: the written `rel` of items 7 and 8 for no space, for a space, and for one value with a space. `rel_roles` reads each result as the same roles.
- A core test: a change of the set adds and removes an other role on the two sides of each link, and keeps a value that is in no set (items 9 and 10).
- A core test: a publisher feed whose links give only `studio` gets the inferred other role `studio` (item 6), and `roles_linked` is true when the two sides give it (item 14).
- An API test: the feed list gives the label "Studio" and the neutral dot name for that feed, and "Label · Host · Studio" for a feed with `label`, `host` and `studio` (items 11 to 13). `PUT /feeds/{id}/role` takes the other roles.
- A Node test of the shell model: the kind of a feed uses the label and the dot name of the core, the Role menu gives "Custom" for a set with an other role, and the heading of item 19.

Visual:

- The Role field with "Custom" and the field "Other roles", at 1280 px and at 390 px.
- A Catalog row and a page head with the neutral dot, in the dark theme and the light theme.
