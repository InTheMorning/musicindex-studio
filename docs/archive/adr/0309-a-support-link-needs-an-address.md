> Archived: superseded by [ADR 0373](../../adr/0373-editor-pages-and-fields.md) on 2026-12-23. ADR 0373 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0309: A Support Link Needs An Address

- Status: Superseded by ADR 0373
- Date: 2026-12-05
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-12-05. The operator asked for the correction of findings 104 to 110. Finding 105 recommends that the core finds an empty address of a support link before a write.
- Source: finding 105 of the [UI findings](../../reviews/2026-11-23-ui-findings.md).
- Technical choices: the level Stop (item 2) and the refusal of the write (item 3) are choices of the main session. The operator can change each of them.
- Bar: opposite choice by mistake. ADR 0023 item 2 says that an empty field is no address, and thus no defect. Without this record, an agent can read an empty support link address as correct.
- Changes: [ADR 0302](0302-feed-check.md) item 11. The finding kind `no_support_address` applies to each feed (item 2).
- Changes: [ADR 0302](0302-feed-check.md) item 7. The core gives the level Stop to `no_support_address` (item 2).
- Uses: [ADR 0371](../../adr/0371-tracks-audio-files-and-dates.md) items 2 and 3 for the address fields and the refusal of a write. [ADR 0369](../../adr/0369-review-and-write.md) item 39 for the place of a field in words. [ADR 0268](0268-a-track-has-its-own-support-links-and-a-feed-has-recommended-music.md) for the support links of a track.

## Context

A support link is a `podcast:funding` element. The specification of the Podcast Namespace makes its attribute `url` required (`musicindex-research/sources/podcast-namespace/docs/tags/funding.md`, line 21). On 2026-12-05 the operator added a support link to a track. The field **Text** had the required mark, and the field **Address** had no mark (finding 105).

ADR 0023 item 2 says that an empty field is no address. Thus the core did not examine an empty support link address, and a write could put a `podcast:funding` element with no address into the feed.

## Decision

1. A support link has no address when its `url` is absent, empty or only spaces. This applies to the support links of the feed, of each track and of each live item.
2. The feed check gives the finding `no_support_address` with the level Stop for each such link. The title is "{place} has no address", for example "Track 1 · Song · Support link has no address". The reason is "A support link needs an address. Type the address, or remove the link." The finding has no repair, and it names the model path of the field.
3. The core refuses a write when a support link has no address. The error has the code `bad_address`, names each place in words and gives the model path of each field, as ADR 0023 item 3 gives.
4. The field **Address** of a support link has the required mark of musicindex ADR 0111.

## Consequences

- A feed from outside with a support link with no address cannot get a write until the user types the address or removes the link. The finding tells the user what to do.
- ADR 0023 item 2 does not change. An empty address field of a different kind is no defect.

## Alternatives

- Give the level Warning and write the empty link. Not chosen: the specification makes `url` required, and an app can show a link that opens nothing.
- Remove an empty support link at the write. Not chosen: Studio removes no value of the user with no question.
- Change ADR 0023 item 2. Not chosen: ADR 0023 has three "Changed by" lines, and the rule applies only to one element.

## Verification

- `crates/core/src/feed_check.rs` test `a_support_link_with_no_address_stops_the_write` examines items 1 and 2.
- `crates/api/src/tests.rs` test `a_support_link_with_no_address_stops_the_write` examines items 2 and 3.
- Item 4 is a visual check of the editor. The operator does it in the human check of finding 105.
