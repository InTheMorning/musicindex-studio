> Archived: superseded by [ADR 0325](../../adr/0325-feed-types-and-feed-identity.md) on 2026-12-07. ADR 0325 restates each live rule of this ADR, with the changes of ADR 0127, ADR 0265 and ADR 0293. Item N of ADR 0325 is item N of this ADR.

# ADR 0008: Feed Types And Feed Identity

- Status: Superseded by ADR 0325
- Date: 2026-10-22
- Owner: operator
- Changed by: [ADR 0127](../../adr/0127-a-changed-feed-gets-a-new-build-date.md). A change of a feed also sets `lastBuildDate`.
- Changed by: [ADR 0265](../../adr/0265-a-changed-feed-names-studio-as-its-generator.md). A change of a feed also sets the channel `generator`.
- Changed by: [ADR 0293](../../adr/0293-a-file-host-for-an-upload-by-hand.md) items 6 to 8, on 2026-12-03. Item 2: a new feed on a `manual` file host gets a random GUID.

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
2. A new feed gets a UUIDv5 `podcast:guid` from its URL, as the namespace specifies. After that, the GUID does not change, also when the URL changes.
3. The collection keeps each item GUID. A rebuild or an import does not make new item GUIDs.
4. The core models `podcast:value` at channel and item level, with `customKey`, `customValue` and `fee` on each recipient. It also models `podcast:valueTimeSplit`.
5. The reader keeps each element that the core does not model. The writer writes it back. The core does not both model an element and pass it through.
6. A host move writes `itunes:new-feed-url`. Stophammer follows a move only through that element, `atom:link rel="self"` or a redirect. Studio does not add `podcast:previousUrl`, and it keeps a `podcast:previousUrl` that a feed already has (ADR 0012 item 4). On 2026-11-05 the operator removed that tag from this item: the pinned namespace source and Stophammer do not have it, and no code of Studio wrote it.

## Alternatives Considered

- Album feeds only in v1. Rejected by the operator.

## Consequences

- Each feed type needs its own editor screens.

## Invariants

- A read and a write with no edit give a feed with the same meaning as the source.
- The feed GUID and the item GUIDs do not change without a user action.
