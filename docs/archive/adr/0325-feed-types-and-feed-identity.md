> Archived: superseded by [ADR 0368](../../adr/0368-feed-types-and-feed-identity.md) on 2026-12-23. ADR 0368 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0325: Feed Types And Feed Identity

- Status: Superseded by ADR 0368
- Date: 2026-12-07
- Owner: operator
- Accepted: 2026-12-07. The operator accepted the consolidation rule of each changed decision (global decision of 2026-11-14, musicindex-research `df7b823`). ADR 0008 had three "Changed by" lines, the limit of that decision, and [ADR 0324](../../adr/0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md) changes its item 1. The rule thus applies to ADR 0008, in area 14, "Core and feed identity", of the [ADR consolidation plan](../../plans/adr-consolidation-plan.md). This ADR makes no new decision, and it restates each live rule of ADR 0008 with the changes of ADR 0127, ADR 0265 and ADR 0293.
- Supersedes: [ADR 0008](0008-feed-types-and-feed-identity.md), Feed Types And Feed Identity.
- Changed by: [ADR 0324](../../adr/0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md) items 1 to 5, on 2026-12-07. Item 1: a feed with `podcast:medium` `podcast` is a podcast, and Studio edits it.
- Uses: [ADR 0127](../../adr/0127-a-changed-feed-gets-a-new-build-date.md) for the build date and [ADR 0265](../../adr/0265-a-changed-feed-names-studio-as-its-generator.md) for the generator tag. [ADR 0293](../../adr/0293-a-file-host-for-an-upload-by-hand.md) items 6 to 8 give the GUID of a feed on a `manual` file host. These three ADRs stay current. Each one holds the details of its change.
- Uses: [ADR 0012](../../adr/0012-lossless-tree-with-a-typed-model.md) for the lossless tree and the typed model. [ADR 0122](../../adr/0122-a-new-user-starts-with-a-default-file-host.md) for the placeholder GUID.

## Context

MSP 2.0 and Podtunes damage feed identity.
Podtunes makes a new feed GUID when the URL changes and keeps item GUIDs only in the browser.
MSP 2.0 gives a new feed a UUIDv4 GUID and makes new GUIDs on import.
MSP 2.0 does not model `podcast:valueTimeSplit`.

## Decision

1. The v1 feed types are:
   - album and single (`podcast:medium` music).
   - publisher feeds (`podcast:medium` publisher) with `remoteItem` and the `rel` role set from Podcast Namespace PR #793.
   - playlists (`podcast:medium` musicL).
   - live items (`podcast:liveItem`).
2. A new feed gets a UUIDv5 `podcast:guid` from its URL, as the namespace specifies. After that, the GUID does not change, also when the URL changes. A new feed on a `manual` file host gets a random UUID (version 4), not the UUIDv5. A feed with a placeholder GUID that moves to a `manual` file host gets a random GUID with the move (ADR 0293 items 6 to 8).
3. The collection keeps each item GUID. A rebuild or an import does not make new item GUIDs.
4. The core models `podcast:value` at channel and item level, with `customKey`, `customValue` and `fee` on each recipient. It also models `podcast:valueTimeSplit`.
5. The reader keeps each element that the core does not model. The writer writes it back. The core does not both model an element and pass it through. The writer changes only the elements that the user changed, with two exceptions: a change of a feed also sets its `lastBuildDate` (ADR 0127) and its channel `generator` (ADR 0265). Only the core sets these two elements, and the user cannot edit them.
6. A host move writes `itunes:new-feed-url`. Stophammer follows a move only through that element, `atom:link rel="self"` or a redirect. Studio does not add `podcast:previousUrl`, because the pinned namespace source and Stophammer do not have it. Studio keeps a `podcast:previousUrl` that a feed already has (ADR 0012 item 4).

## Alternatives Considered

- Album feeds only in v1. Rejected by the operator.

## Consequences

- Each feed type needs its own editor screens.

## Invariants

- A read and a write with no edit give a feed with the same meaning as the source.
- The feed GUID and the item GUIDs do not change without a user action.

## Item Map

Item N of this ADR is item N of ADR 0008, for N from 1 to 6.

| Earlier item | New item |
| --- | --- |
| ADR 0008 items 1 to 6 | 1 to 6, each with the same number. The rows below give the items with a change |
| ADR 0008 item 2 | 2 (changed: ADR 0293 items 6 to 8, the random GUID on a `manual` file host) |
| ADR 0008 item 5 | 5 (changed: ADR 0127 item 1 and ADR 0265 item 1, the two exceptions of the writer) |
| ADR 0008 item 6 | 6 (the note of 2026-11-05 becomes the reason of the rule) |
| ADR 0008, Invariants | Invariants |
