# Link Requests: Advice For The Suite

- Date: 2026-12-12
- Status: Advisory. This note makes no rule. The owner of a decision is the operator, through the orchestrator session.
- Source: Studio [ADR 0330](../archive/adr/0330-an-inbox-lists-the-links-that-wait-for-your-side.md) (Proposed), the People in RSS mockups 7 and 8, and the advisory draft "People In RSS" (musicindex-research `abe175e`).

## The Problem

A link between two feeds has two sides. Each party writes only its own feed (draft §11). When the two feeds are in different tools or different Studio collections, one side waits, and its owner does not know. The operator asked on 2026-12-12 for an inbox in Studio. A user sees each request to confirm a link, and accepts it.

Studio can do a part of this alone. The other parts need a suite decision, because each tool must read the same request.

## What Studio Does Alone

Studio ADR 0330 finds the waiting links of publisher feeds from Music Index. The read `GET /v1/feeds/{guid}?include=publisher` gives `music_names_publisher`, `publisher_lists_music` and `two_way_validated` for each link (Stophammer ADR 0049 §4). A row with one side and not the other is a waiting link. Studio then reads the hosted file of the other feed, and it shows the link only when the file has that side.

This needs no message and no new route. It covers the links of a release to an artist, label or publisher page.

## Recommendations

1. Make the index the first source of waiting links in each tool. A message is only an alert. It is never the proof of a link.
2. A request holds only addresses. These are the `feedGuid` and the `feedUrl` of the feed with the first side, an optional `itemGuid`, and the `feedGuid` of the other feed. It holds no free text. The receiving tool reads the public feed before it shows the request.
3. Because of recommendation 2, an anonymous sender is safe. The operator chose on 2026-12-12 that Studio sends from a new random key by default. A sender can also sign with the key of its page.
4. For the alert, use a Nostr direct message of NIP-17, sealed and sent from a new random key. Inference: Studio signs Nostr events today, but it reads no message from a relay. Each tool that receives an alert needs a relay read.
5. Studio accepts a request only after one review of the write, because the write is public. The operator chose this on 2026-12-12.

## Questions For The Suite

1. The form of the request. Recommendation: the fields of recommendation 2 in one JSON object, with a version field.
2. The key of the receiver. A request to a page or a person needs a Nostr key. Which tag of a feed gives that key? A `podcast:person` can have a key in Studio (Studio ADR 0276), but a publisher feed has no agreed key tag.
3. An index route. Can Music Index give, for one feed GUID, each link that waits for the side of that feed? Then a tool makes one read in place of one read for each feed.
4. The words and the marker of the three link states (draft §12). Studio, musicindex.org and Rainbrook need the same words. musicindex owns the marker.
5. Person links. A credit with `feedGuid`, a person feed and `rel="member"` wait for namespace discussion #800. Studio ADR 0330 does not include them.

## What Studio Sends Back

When the suite decides questions 1 and 2, Studio adds the request sheet (mockup 8b) and the section "Sent by you" in a subsequent ADR.
