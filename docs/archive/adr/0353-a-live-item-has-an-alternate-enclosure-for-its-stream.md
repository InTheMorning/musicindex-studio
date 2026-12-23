> Archived: superseded by [ADR 0380](../../adr/0380-live-shows-playlists-and-podcasts.md) on 2026-12-23. ADR 0380 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0353: A Live Item Has An Alternate Enclosure For Its Stream

- Status: Superseded by ADR 0380
- Date: 2026-12-18
- Owner: operator
- Accepted: 2026-12-18 by the operator, through the orchestrator session, on the alternate sources research. The orchestrator sent items 1 to 4 of the request below.
- Technical choices: items 1 to 9 give the form of the request in Studio. They are choices of the main session. The request gave the source of the stream data to Studio (request item 4). The operator can change each choice.
- Changes: [ADR 0161](0161-a-live-item-needs-a-stream-and-a-content-link-is-recommended.md). A live item that Studio changes gets an alternate enclosure for its stream.
- Uses: [ADR 0033](../../adr/0033-a-lossless-import-gives-an-mp3-enclosure.md) for the alternate enclosure model and its `default`. [ADR 0012](../../adr/0012-lossless-tree-with-a-typed-model.md) and [ADR 0368](../../adr/0368-feed-types-and-feed-identity.md) for the elements that a write changes. [ADR 0065](../../adr/0065-the-core-applies-each-feed-rule.md) for the core. [ADR 0364](../../adr/0364-connected-apps-and-grants.md) for the fields of a granted live item. musicindex ADR 0150 R-SOURCEORDER-1 for the sequence in which a client tries the sources.
- Bar: crosses modules (the save of the editor and the granted write in `studio-core`), and crosses repositories (HitIt sends the stream of a granted live item). An agent can also make the opposite choice by mistake: ADR 0161 names only the `enclosure` as the stream.

## Context

The research note `research_notes/alternate-sources/README.md` at `musicindex-research` commit `b8aa523`, item 5, found that only 1 of 33 sampled live items has a `podcast:alternateEnclosure`. The namespace text `docs/tags/live-item.md` (lines 21 and 27, commit `d4036dc`) says that an alternate enclosure is "highly encouraged" for the stream of a live item. It also asks for a plain `enclosure` as a fallback, and for a `podcast:contentLink`.

The orchestrator sent this request:

1. When Studio writes a live item, it writes an alternate enclosure for each stream that the live item has. Examples are an HLS stream (`application/x-mpegURL`) and an MP3 stream (`audio/mpeg`).
2. The stream of the plain enclosure gets `default="true"`.
3. The plain enclosure and the content link stay.
4. Studio selects the source of the stream data: the live item editor, or the values that HitIt sends.

Now a live item in Studio has one stream: its `enclosure`, with an address and a type (ADR 0161 item 1). The editor and the fields of a feed grant (ADR 0328 item 6) give only this stream. Studio reads each alternate enclosure of a hosted live item and keeps it. Studio writes an alternate enclosure only for a lossless import (ADR 0033).

## Decision

1. The main stream of a live item is its `enclosure`. ADR 0161 items 1 to 3 check it, as before.
2. When a save changes a live item, the core makes sure that the live item has an alternate enclosure for its main stream. This alternate enclosure has the type of the main stream and `default="true"`. It has one `podcast:source` with the address of the main stream. A save changes a live item when the live item is new. A save also changes a live item when one of its elements is different after the save.
3. When the save changes the address of the main stream, the core finds each `podcast:source` of the live item at the address before the save. That source gets the new address, and its alternate enclosure gets the new type.
4. When the save changes only the type of the main stream, the core finds each alternate enclosure with a source at the stream address. Each one gets the new type.
5. Items 3 and 4 come first. Then, if no alternate enclosure has a source at the stream address, the core adds the alternate enclosure of item 2. It is the first alternate enclosure of the live item.
6. The alternate enclosure with a source at the address of the main stream has `default="true"`. Each other alternate enclosure of the live item has no `default`. When more than one alternate enclosure has a source at that address, the first one gets `default="true"`.
7. The core copies no `length`, `bitrate`, `title` or `rel` to the new alternate enclosure. Each other alternate enclosure of the live item stays as it is, with its sources.
8. A live item that the save does not change keeps its bytes. A read of a hosted feed changes nothing. A hosted live item with no alternate enclosure gets one at its next change.
9. The plain `enclosure` and each `podcast:contentLink` stay. Items 2 to 6 change only alternate enclosures.
10. The editor save and the granted write (ADR 0328) use the same core step. Thus a live item that HitIt makes or changes gets the alternate enclosure of its main stream. HitIt sends no new field for it.
11. Open, for a later decision with drawings: a list of other streams in the Stream section of a live show, and a field of a feed grant for other streams. Until that decision, a live item gets an alternate enclosure for its main stream only, and Studio keeps each other alternate enclosure that the hosted feed has.

## Consequences

- Each live item that Studio makes or changes has the three parts that the namespace text recommends, when it has a content link: an alternate enclosure, a plain enclosure and a content link.
- Review shows the added alternate enclosure as a change of the live item, as for each other element.
- A live item with an HLS stream and an MP3 stream gets an alternate enclosure for only one of them, until item 11 is decided.

## Alternatives Considered

- Add the alternate enclosure to each live item at each write, also with no change. Rejected: a write changes only the elements that the user changed (ADR 0012).
- Ask the operator for the editor list of other streams now. Deferred to item 11: the operator selects a new UI from drawings first.
- Make HitIt send the alternate enclosure. Rejected: the core holds each feed rule (ADR 0065), and the main stream already gives each value.

## How This Decision Is Checked

Mechanical:

- `studio-core`, `live` tests: a new live item with a stream gets one alternate enclosure with the type, `default="true"` and one source at the stream address (items 2 and 5). A changed stream address moves each matching source and the type (item 3). A changed type changes the type of the matching alternate enclosure (item 4). An existing alternate enclosure at the stream address gets `default="true"`, and each other one loses `default` (item 6). Other alternate enclosures keep their sources and attributes (item 7).
- `crates/core/tests/pipeline.rs`: a save that changes only the title of a hosted live item with no alternate enclosure gives the alternate enclosure of item 2, and the plain enclosure and the content link stay (items 2 and 9). A save that changes a different item keeps the bytes of the live item (item 8).
- `crates/core/tests/pipeline.rs` or the grant tests: a granted create and a granted patch of the stream give the alternate enclosure of items 2 and 3 (item 10).
- `crates/core/tests/corpus.rs`: a read and a write of each corpus feed with no edit gives the same bytes, as before (item 8).
