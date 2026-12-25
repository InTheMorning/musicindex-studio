# ADR 0368: Feed Types And Feed Identity

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0248](../archive/adr/0248-music-index-changes-a-feed-guid-in-place-and-studio-restores-no-guid.md), Music Index GUID Changes.
- Supersedes: [ADR 0249](../archive/adr/0249-studio-strongly-discourages-a-feed-guid-change.md), Feed GUID Change Guard.
- Supersedes: [ADR 0325](../archive/adr/0325-feed-types-and-feed-identity.md), Feed Types And Feed Identity.

## Context

A feed GUID identifies the feed when its address changes. Other music feeds use this GUID in links and value blocks. A GUID change makes those value blocks stale because payment routes do not follow `superseded_by` (Stophammer ADR 0106, Invariants).

## Decision

### Feed Types And XML

1. Each v1 feed type needs its own editor screens. Studio supports these feed types:
   - Music releases, which are albums, EPs and singles with `podcast:medium` `music`.
   - Publisher feeds with `podcast:medium` `publisher` and `remoteItem` with the `rel` role set from Podcast Namespace PR #793.
   - Playlists with `podcast:medium` `musicL`.
   - Podcasts with `podcast:medium` `podcast` in uppercase or lowercase letters. [ADR 0380](0380-live-shows-playlists-and-podcasts.md) items 10 to 14 give the rules of this type.

2. Studio edits live items (`podcast:liveItem`) in the feed types that [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 36 and [ADR 0380](0380-live-shows-playlists-and-podcasts.md) item 21 give.

3. The core models `podcast:value` at channel and item level. It models `customKey`, `customValue` and `fee` on each recipient. It also models `podcast:valueTimeSplit`.

4. A read and a write with no edit keep the meaning of the source. The reader keeps each element that the core does not model. The writer writes it unchanged. Pass-through applies only to elements that the core does not model. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) items 23, 25 to 29 and 47.

   The writer changes the elements that the user changed. For a changed feed, only the core sets `lastBuildDate` and the channel `generator`. The user cannot edit these two elements. All other elements stay unchanged. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 47.

### Feed And Item Identity

5. A new feed gets a UUIDv5 `podcast:guid` from its public address, as the Podcast Namespace specifies. [ADR 0381](0381-the-start-and-the-add-pages.md) items 18 and 19 give the placeholder GUID and its replacement.

   Studio gives a new feed on a `manual` file host that renames files a random UUIDv4. When a feed with a placeholder moves to this host, Studio replaces the placeholder with a random UUIDv4 during the move. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 9. Items 6, 9 and 10 of that ADR give the public address and placeholder rules for a `manual` file host that keeps names.

6. Keep the feed GUID if possible. A change of address does not change an existing feed GUID. Studio replaces a placeholder as item 5 gives. Each other feed GUID change requires a user action. The typed editor refuses a change of an existing feed GUID. Studio does not automatically put back an earlier GUID.

7. The collection keeps each item GUID. A rebuild or an import does not give an existing item a new GUID. The typed editor keeps each existing item GUID. An item GUID does not change without a user action.

8. A host move writes `itunes:new-feed-url` as [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 64 and 68 give. Stophammer follows a move only through that element, `atom:link rel="self"` or a redirect. Studio does not add `podcast:previousUrl` because the pinned namespace source and Stophammer do not have it. Studio keeps a source `podcast:previousUrl` as [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 25 gives.

### The Known GUID And Review

9. Each feed of the collection has a known GUID. It is the GUID that Studio made for the feed or the GUID of the first read. A placeholder GUID is not a known GUID. A read of the hosted file does not change the known GUID. For an existing collection, the migration takes the current `feeds.podcast_guid` as the known GUID if it is not a placeholder.

   Only three events change the known GUID. When Studio replaces a placeholder as item 5 gives, the new GUID becomes the known GUID. After a confirmed write, the new GUID becomes the known GUID. **Keep the New GUID** changes it as item 15 gives. [ADR 0357](0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md) item 21 gives the update for the Inbox repair.

10. The core compares `podcast:guid` in the draft with the known GUID at the write. The difference counts as a GUID change only for a GUID other than a placeholder. The same guard covers each write path. It applies after a merge, a restored version, Discard of a change set or an import.

11. Review shows a Stop panel for a GUID change:
    - "This write changes the GUID"
    - "Known: {known} → New: {new}"
    - "Payments from other music feeds that name {known} stop."
    - "Apps can show the feed as a new show."
    - **Keep the Old GUID** sets the `podcast:guid` of the draft to the known GUID.
    - The field "Type {title} to change the GUID" controls the write button. Studio removes leading and trailing white space from the typed text. The button stays off until the result equals the feed title. A feed with no title uses `CHANGE`.

12. The write request carries the confirmation. The core refuses a GUID change without the correct confirmation. The same rule applies outside Review.

    For the Inbox repair, the core accepts a write with no typed title only when the draft GUID matches the repair mark. Review shows the Stop panel with the GUIDs, consequences and **Keep the Old GUID**. The panel has no title field. The write button is on. See [ADR 0357](0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md) items 18 to 20.

13. The core refuses a GUID change in a grant write because no user can confirm it.

### A Change Outside Studio

14. When a read gives a GUID that differs from the known GUID, "Feed Check" shows the Warning `guid_changed_outside`. See [ADR 0388](0388-feed-check.md) item 73.
    - Title is "The GUID changed outside Studio".
    - Reason is "Studio knows this feed as {known}. The hosted file now has {new}. Payments from other music feeds that name {known} stop. A second change has the same effect for feeds that name {new}."
    - The reason shows each GUID in full. A GUID in a button label shows its first 8 characters.

15. **Put Back {known}** sets `podcast:guid` in the draft to the known GUID. The write then needs no GUID confirmation. **Keep the New GUID** sets the known GUID to the new GUID and clears the finding. [ADR 0388](0388-feed-check.md) item 22 gives the rule for buttons on read-only feeds.

16. Until the user selects a button, a write of the draft with the new GUID needs the confirmation of items 11 and 12.

### Other Writes And Add By Address

17. A move with **Replace the File** over a feed with a different GUID shows a Stop panel in move Review. It says "This move replaces a file with a different GUID" and "The address served the GUID {old}. It then serves {new}. Payments that name {old} stop." The write needs the typed title of item 11.

18. Before the first write of a feed that Studio has never read from its host or written, Studio sends `GET /v1/feeds/by-url` with the public address (Stophammer ADR 0088). A `feed_url` match with a `feed_guid` that differs from the draft gives a Stop panel in Review. The panel shows "Music Index has a different feed at this address" with the GUID that Music Index holds. The write needs the typed title of item 11.

    On a host that does not keep file names, Review does not know the first address. The sheet "Upload it yourself" then shows the same panel below the pasted address. It does not ask again about a GUID change that the user confirmed in Review. After a failed read, the sheet stays open after the write and shows the text below.

    If the read fails, Review shows "Studio could not ask Music Index about this address." This result does not stop the write.

19. Add by address shows a Notice for each address in the collection with a different GUID. It says "{address} is in the collection already with a different GUID." Studio adds nothing for that address.

### Music Index And Old Links

20. If `GET /v1/feeds/{guid}` gives 404 with `superseded_by`, "Feed Check" shows the Warning `index_guid_changed` in place of the index line. For a plain 404, [ADR 0388](0388-feed-check.md) item 28 gives "Music Index does not hold this feed yet." or the line for a hidden feed.
    - Title is "Music Index changed the GUID of this feed".
    - Reason is "Music Index now holds this feed as {new}. This draft has {guid}."
    - The finding has no button.

21. Studio does not give the findings `guid_changed` and `release_guids_changed`. Studio does not read `GET /v1/feeds/by-url` for these findings. A pending GUID change gives no finding. See [ADR 0388](0388-feed-check.md) item 35.

22. A link with an old GUID gets `link_guid_old`. A Catalog move corrects the link before it sets the roles. [ADR 0388](0388-feed-check.md) items 39 to 41 give the check and the repairs.

23. Studio does not change a GUID in the index. Music Index changes the GUID in place when the feed declares a new GUID at the same URL. See [ADR 0388](0388-feed-check.md) item 38 and Stophammer ADR 0106 sections 1 to 4.

## Rejected Options

- Edit only album feeds in v1. The accepted types also cover other feeds.
- Add a control that lets a publisher set the feed GUID to its first value. A second GUID change makes more value blocks stale. Item 15 permits **Put Back** when a read gives a GUID that differs from the known GUID.
- Refuse all GUID changes. A deliberate change can be necessary.
- Use a Warning with one click to confirm a GUID change. The confirmation needs a deliberate step.
- Give a Warning with no repair for an outside change. The user needs the two choices and the cost of a second change.
- Compare the draft with the hosted GUID at the write. An outside change would set the GUID that the core uses and prevent the Stop.
- Follow `superseded_by` in each read. The decision had no known stored old GUID that required it.

## Open Points

- Payment routes, track routes, publisher values and feed links do not follow `superseded_by`. A stored old GUID gives "not in Music Index". Examples include a person page and a link to a feed outside the collection. A change needs a new ADR that changes [ADR 0377](0377-recipients-wallets-and-splits.md) items 2 and 4 and [ADR 0379](0379-the-page-of-a-person.md) items 5 and 31.
- Examine the data of the operator and of the tutorial hosting user. Look for drafts or links with the four old Elijah Lied GUIDs. [ADR 0247 Context](../archive/adr/0247-studio-restores-a-changed-feed-guid-and-corrects-a-link-with-an-old-guid.md#context) lists them.
- Item GUIDs have no write Stop. A merge or a restored version can change them.
- A merge, a restored version and Discard of a change set need core write tests. For each path, use a draft with a different GUID. Make sure that the core refuses the write without confirmation. Make sure that the write succeeds with confirmation. Make sure that the new GUID becomes the known GUID.
- On the public server, open a release on a computer. Select **Review**. Check that Review shows no GUID panel. See [Operator Human Checks, Server item 3](../runbooks/operator-human-checks.md#server).

## How This Decision Is Checked

- The ADR link guard of `tools/gate.sh` checks the link lines of this record and the related ADRs.
- In `crates/core/tests/`, `corpus.rs` checks round-trip bytes and episode GUIDs. `edits.rs` checks value time splits and item GUIDs. `model.rs` checks that the editor refuses GUID changes.
- `crates/core/tests/placeholder_guid.rs` checks the GUID for each `manual` mode and links after placeholder replacement. `crates/core/src/collection.rs` checks the known GUID migration and reads.
- `crates/core/tests/pipeline.rs` checks confirmation, the known GUID after a write, detection after a snapshot restore and grant refusal. It also checks that `IndexAtAddress::Unread` does not stop the write. `crates/core/tests/move_link.rs` checks the move tag and confirmation for a replaced file with a different GUID.
- `crates/core/src/feed_check.rs` checks the outside Warning. `crates/core/tests/feed_check_repair.rs` checks the GUID repairs for the Warning and old links. `crates/api/ui-tests/feedcheck.test.mjs` checks the repair buttons, the panel text and title confirmation.
- `crates/core/src/feed_reads.rs` and `crates/core/src/feed_check/index.rs` check the Warning for a superseded GUID. `crates/api/src/tests.rs` checks write refusal after an outside change, the address Stop, the add Notice and old links in a Catalog move.
- `crates/core/src/musicindex.rs` checks the `feed_url` and `copy` answers of `GET /v1/feeds/by-url`. It also checks that a 404 with `superseded_by` gives `IndexPresence::Superseded`.
- Visually check the Stop panel in Review. Make sure that the write button stays off before confirmation. Make sure that **Keep the Old GUID** removes the panel. Check the Warning and its two buttons in "Feed Check". After **Put Back {known}**, check that the Warning clears and Review has no Stop. After **Keep the New GUID**, check that the Warning clears.
- Visually check the Stop panel and typed title in move Review after **Replace the File**. Check the old-link Warning and its repair in "Feed Check". [ADR 0357](0357-the-inbox-offers-a-new-guid-for-a-feed-whose-guid-another-address-holds.md) gives the pending visual check for the Inbox repair panel at 1280 px and 390 px.
- The human checks are in Open Points. The rc.32 desktop checks for incorrect GUID Stops and Warnings passed. See the [desktop walk](../reviews/2026-11-23-desktop-check-walk.md).

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0248 | 1: 21. 2: 5, 6, 15. 3: 22. 4: 20, 21. 5: 23 |
| ADR 0249 | 1: 9. 2: 10. 3: 11, 12. 4: 9, 12. 5: 13. 6: 14, 15. 7: 16. 8: 17. 9: 18. 10: 19. 11: 20. Consequences: 10 |
| ADR 0325 | 1: 1, 2. 2: 5, 6. 3: 7. 4: 3. 5: 4. 6: 8. Consequences: 1. Invariants: 4, 6, 7 |
