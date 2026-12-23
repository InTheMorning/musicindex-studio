> Archived: superseded by [ADR 0370](../../adr/0370-changes-from-outside-and-merges.md) on 2026-12-23. ADR 0370 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0315: Only A Conflict From Outside Gives A Notice

- Status: Superseded by ADR 0370
- Date: 2026-12-05
- Owner: operator
- Accepted: 2026-12-05 by the operator, in words, from a screenshot of the start notice on the server (finding 119 of the [UI findings](../../reviews/2026-11-23-ui-findings.md)).
- Technical choices: items 4 to 7 are choices of the main session. The operator can change each of them.
- Supersedes: [ADR 0307](0307-the-start-notice-names-the-changes-from-outside-and-a-sheet-shows-them.md). No rule of ADR 0307 stays live.
- Changes: [ADR 0288](0288-studio-takes-each-change-from-outside-at-the-start.md) items 9 and 10. Only the notice of the feeds that wait for a choice stays.
- Uses: [ADR 0343](0343-studio-checks-each-feed-compares-the-public-feed-by-date-and-names-its-writer.md) item 33 for the list sheet. [ADR 0274](../../adr/0274-a-text-names-a-music-feed-a-release.md) and `kindsText` for the count words.
- Bar: crosses modules (the collection, the start step of the pipeline, the API and Overview). It also prevents an opposite choice by mistake: without this record, an agent can add a notice again for each change that Studio took.

## Context

ADR 0288 makes Studio take each change from outside at the start. A feed with no edits takes the hosted file. A draft with edits gets a merge when no field changed on both sides. ADR 0307 then gave Overview a notice for each taken or merged feed, with **What Changed** and a sheet of the changes.

On 2026-12-05 the operator saw that notice on the server after the update to rc.36. Studio had no earlier copy, so **What Changed** could show no change. The operator decided that Studio does not show information that the person cannot act on, or a button that does nothing. A warning shows only when a conflict needs a choice.

## Decision

1. A feed that the start step took or merged gives no notice. Overview shows nothing about it. Its tile and its row have no mark, because the check after the take gives no change.
2. A feed that waits for a choice keeps its notice: "{KINDS} changed outside Studio and here. Select the values to keep." with **Show the List**. KINDS gives the count words of `kindsText`, for example "1 release and 1 page".
3. **Show the List** opens the list sheet of ADR 0343 item 33. A feed that waits for a choice opens the merge of ADR 0129 in Review. This is ADR 0288 item 10.
4. Overview has no button **What Changed** and no sheet "What changed outside Studio". The read-only sheet of the lines of one change also goes.
5. The collection keeps no copy of the last file of a feed and no record of a change from outside. A new migration at the end of `MIGRATIONS` removes the tables `outside_copies` and `outside_changes`.
6. The API has no route `/outside/start`, `/outside/changes` or `/outside/changes/{id}`. The start step of ADR 0288 item 6 stays.
7. The start step keeps each case of ADR 0288 items 2 to 5. Only what the person sees changes.

## Durable And Situational Rules

Each rule of this record is situational. Item 1 holds while Studio takes a change from outside with no choice of the person (ADR 0288).

## Mechanical Guards

- A Node test: `startNotice` gives no text for taken and merged feeds. It gives the text of item 2 for feeds that wait for a choice.
- A Node test: the UI has no text "What Changed" and no call of `/outside/changes`.
- A Rust test: a collection at schema 63 gets migration 64, and then has no table `outside_copies` or `outside_changes`.

## Visual Checks

- The operator: after a change from outside with no conflict, Overview shows no notice on the server.

## Alternatives Considered

### Keep the notice, and remove only "What Changed"

The person still can do nothing about the change. The notice only takes attention.

### Show the changes in the feed page

The operator did not ask for this. It is information that the person cannot act on. A later decision can add it when a person needs it.
