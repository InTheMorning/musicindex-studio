# ADR 0335: Studio Makes A Person Feed From The Page Of A Person

- Status: Accepted
- Date: 2026-12-12
- Owner: operator
- Accepted: 2026-12-12 by the operator, through the orchestrator session, with ADR 0334.
- Proposed: 2026-12-12 by the main agent session, from UI finding 161 in [the UI findings](../reviews/2026-11-23-ui-findings.md). The mockups are in `.studio-dev/mockup-inbox-claims/` (not in Git), views `p`, `q`, `s`, `r` and `t`. The review page of the mockups is the private artifact "Inbox claim mockups", version 3.
- Operator decision: 2026-12-12, through the orchestrator session. The suite uses person feeds now, before namespace discussion #800 has a pull request. Musicindex ADR 0144 owns the format.
- Operator choice: 2026-12-12, through the orchestrator session, from the mockups. The People marker "No person feed" shows only for a person with no artist page and no label page (item 15).
- Operator choice: 2026-12-12, through the orchestrator session. A person gets its own entity color token (item 17). The token is in musicindex-assets `429f7b2`, and musicindex ADR 0156 item 39 owns it.
- Operator choice: 2026-12-12, through the orchestrator session. Studio can make the person feed of a person who asked the user, with a confirmation box (item 4). Musicindex ADR 0144 R-PEOPLE-10 items 2 and 3 give the same rule (commit `0c509d5` in `../musicindex`).
- Operator choice: 2026-12-12, through the orchestrator session, for open question 1 of the draft. The index can know a person feed with the same Nostr key or website. Then the sheet warns and offers to link that feed in place of a new one (item 20).
- Orchestrator choice: 2026-12-12. The person feed writes each Nostr key as `<podcast:txt purpose="npub">` with the npub form, and the default website as the channel `<link>` (item 5). Musicindex ADR 0144 R-PEOPLE-9 gets the same rule.
- Main agent choice: 2026-12-12. Each other website of the person is an `atom:link rel="alternate"`, as [ADR 0378](0378-credits-and-nostr-keys.md) items 50 and 51 writes the websites of a publisher feed (item 5). The orchestrator can change this choice.
- Main agent choices: 2026-12-25, open for the operator. They are the exception of item 1, the text "not written yet" of item 3 and two rules of item 6: the track with no GUID, and the credit that points to a different feed. They are also the sequence of item 8 and items 21 to 24. The marker "No person feed" of item 15 replaces the marker "No page", because the two tell the same thing.
- Changes: [ADR 0330](../archive/adr/0330-an-inbox-lists-the-links-that-wait-for-your-side.md) item 16 (a link to a person no longer waits for #800). [ADR 0331](../archive/adr/0331-a-request-to-confirm-a-link-uses-the-contact-ways-of-the-other-feed.md) item 6 (the key of a person feed is a contact item). [ADR 0334](../archive/adr/0334-an-inbox-row-tells-who-sent-the-claim-and-people-rows-show-their-pages.md) items 11, 13 and 14 (the person feed markers and the hint). [ADR 0305](../archive/adr/0305-shell-and-navigation.md) item 93 (the tab **Credits** starts with the section "Person feed").
- Uses: musicindex ADR 0144 (`../musicindex/docs/adr/0144-person-feeds-and-the-link-grammar-of-people-in-rss.md`) R-PEOPLE-1 to R-PEOPLE-12 for the format, the scope, the roles, the money and the sequence of the work. Musicindex ADR 0143 and [ADR 0386](0386-the-inbox-and-link-requests.md) item 36 for the state words.
- Uses: [ADR 0381](0381-the-start-and-the-add-pages.md) items 18, 20, 30 and 32 and [ADR 0369](0369-review-and-write.md) for a new feed file. [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) items 6, 7 and 55 for the two sides of a link with the same `rel`. [ADR 0332](0332-people.md) items 6, 19, 70 and 93 for the credit index, no link without the user, no calculation in the UI, and the official name. [ADR 0386](0386-the-inbox-and-link-requests.md) items 10, 19, 20 for **Decline**, **Accept** and Review.
- Bar: crosses repositories (Stophammer indexes person feeds first) and modules (the core writer, the collection, People, the Inbox and two pages of the UI). It is difficult to change after Studio writes person feeds to public hosts. Without this record, an agent can write a person feed with no confirmation, or change a split from a person feed.

## Context

Studio cannot make a person feed (UI finding 161). A credit in a release is a name only. ADR 0330 item 16 and ADR 0331 item 6 put each person link after namespace discussion #800. On 2026-12-12 the operator decided that the suite uses person feeds now. Musicindex ADR 0144 gives the format:

- A person feed has `podcast:medium` `person`, a `podcast:guid` and no regular items (R-PEOPLE-1).
- A credit (`podcast:person`) points to the entity feed with `feedGuid` and `feedUrl`. The entity feed lists the work with `podcast:remoteItem` (R-PEOPLE-2 and R-PEOPLE-3).
- The entity feed of a credit can also be a publisher feed. Thus a solo artist with an artist page needs no person feed (R-PEOPLE-3 item 2).
- A tool writes the person feed of its own user, or of a person who asked the user, after a confirmation (R-PEOPLE-10).
- The index comes first, then Studio, then musicindex.org and the apps (R-PEOPLE-12).

Terms:

- Person feed: a feed with `podcast:medium` `person` for one human. Term of #800 and of musicindex ADR 0144.
- Half A, half B: the part of a link in the work, and the part in the entity feed. Terms of musicindex ADR 0144.

## Decision

### The Place Of The Person Feed

1. The tab **Credits** of the person page starts with the section "Person feed", above "Credits" ([ADR 0376](0376-shell-navigation-and-page-fit.md) item 93). The Catalog does not show a person feed, because a person feed has no release to edit. The one exception is a person feed that no person of People has. The Catalog shows it, because no other page does. A linked feed that gets a different medium from outside is no person feed, and the Catalog shows it.
2. The collection keeps at most one person feed for each person: its GUID, its feed URL and its file host. The core gives the section its state. The UI calculates no state (ADR 0332 item 70).
3. The section has two states:
    - No person feed: the label "No person feed", the text "Your releases credit {name} by name only. A person feed lists each release that credits this person, so apps can show these credits as confirmed and open one page for the person.", and **Make a Person Feed…**.
    - A person feed: the label "{name} · person feed", the line "On {host} · written {time} · lists N releases and {pages}", **Open the Feed** and **Versions**. Before the first write, the line has "not written yet" in place of "written {time}".

### The Sheet "Make A Person Feed"

4. The sheet starts with a check box: "I am {name}, or {name} asked me to keep their feed." The box is clear when the sheet opens. The primary button stays off until the user sets the box. The text is the confirmation of musicindex ADR 0144 R-PEOPLE-10 item 3. The hint below the box is "Each person keeps one person feed. Do not make a second feed for a person who has one." The collection keeps the confirmation and its time with the person feed. The confirmation is a statement of the user, not a proof.
5. The sheet has these groups, in this sequence. The official name has no check box, because a feed needs a title. Each other value is a check box, set when the sheet opens:
    - "File host": a select menu of the file hosts of the collection. The path follows [ADR 0381](0381-the-start-and-the-add-pages.md) items 18, 20 and 30.
    - "Profile from People": the official name (ADR 0332 item 93), the default picture, the default website as the channel `<link>`, each other website as `atom:link rel="alternate"`, and each Nostr key of the person as `<podcast:txt purpose="npub">` in the npub form (R-PEOPLE-9).
    - "Member of": each linked artist page of the person with a member role (ADR 0332 item 44). The person feed gets a `podcast:remoteItem medium="publisher"` with `rel="member"`. The artist page gets a channel `podcast:person` with the `feedGuid` and the `feedUrl` of the person feed (R-PEOPLE-6). Only a page that the collection can write is in the group.
    - "Credits it lists · N": each release of the collection with a credit of the person, from the credit index (ADR 0332 item 6). A line names each release that credits the person and of which Studio has no copy.
    - "Payment": "Tips go to {address}", the default payment address of the person at 100 %. The person feed gets its own `podcast:value` block for a direct payment only (R-PEOPLE-8 item 3).
6. For each selected release, the core writes the two halves of the credit link:
    - Half A: each credit of the person in the release gets the `feedGuid` and the `feedUrl` of the person feed. A credit that already has the `feedGuid` or the `feedUrl` of a different feed stays unchanged, because a credit can point to a publisher feed (R-PEOPLE-3 item 2).
    - Half B: the person feed gets one `podcast:remoteItem` for the release. When the person has a credit on the channel, the item has no `itemGuid` (R-PEOPLE-4 item 1). When the person has credits only on tracks, the person feed gets one `podcast:remoteItem` with `itemGuid` for each track. If one of these tracks has no GUID, the item has no `itemGuid` and lists the full release.
    - Half B has the `role` and the `group` of the credit when each credit of the person in that scope has the same role. Otherwise half B has no role (R-PEOPLE-5).
7. A link changes no split and no value block of a release (R-PEOPLE-8). The core reads no wallet from a person feed when it writes a split.
8. The primary button is **Review in N Feeds**, where N counts the new person feed and each feed that changes. Review shows the full file of the new feed and the diff of each changed feed ([ADR 0369](0369-review-and-write.md)). A list in the sheet names the writes before Review, for example "A new feed: {name} (person)", "9 releases: the credit of {name} gets the address of the person feed. No split changes." and "{page}: {name} as a band member".

    The new person feed is the first write. A release then never points to a file that does not exist. The core refuses the write of a feed that names a person feed with no written file, and the separate removal of that person feed while its change set is open.
9. The core makes the feed only from the values that the sheet showed. When a value of the person changes while the sheet is open, the core refuses the request. The new feed is a draft with no hosted file until the write. The write puts the file only when no file exists at the path ([ADR 0381](0381-the-start-and-the-add-pages.md) item 32).

### After The Write

10. The section "New credits to add · N" follows "Person feed" when a release of the collection credits the person and the person feed does not list it. The hint is "A release credits {name}, but the person feed does not list it." Each row has the sentence "{release} credits {name} as {role}", **Not This Person** and **Add to the Person Feed** (primary). This is the offer of R-PEOPLE-10 item 4.
11. **Add to the Person Feed** writes the two halves of item 6 for that release through Review. **Not This Person** writes no feed. The collection keeps the decline, and the row does not come back after a refresh. The core gives the rows. The UI calculates no match.
12. Each credit row in the section "Credits" shows the label of its link state from `musicindex_publisher::LinkState` ([ADR 0386](0386-the-inbox-and-link-requests.md) item 36). It also shows the source of the other half, for example "Confirmed · person feed" or "Name".

### A Person Feed Of Another Person

13. A person feed outside the collection that lists a release of the collection is a claim in the Inbox. The release has a credit with the same name and with no `feedGuid`. The row uses the groups and the relation of [ADR 0386](0386-the-inbox-and-link-requests.md) items 9, 11 to 19 and 21. The sentence is "The person feed of {name} lists {release}", and the summary line is "Person feed → your release · credit".
14. **Accept** writes half A: the `feedGuid` and the `feedUrl` of that person feed on the credit, through Review ([ADR 0386](0386-the-inbox-and-link-requests.md) items 19 and 20). **Decline** follows [ADR 0386](0386-the-inbox-and-link-requests.md) item 10. The core gets these rows from the index read of Stophammer that indexes person feeds. Until that read exists, the Inbox has no such row.

### People Markers

15. A People row ([ADR 0386](0386-the-inbox-and-link-requests.md) items 42 and 44) shows "Person feed", with the person dot of item 17, when the person has a person feed. It shows "No person feed" in outline only when the person has no person feed, no linked artist page and no linked label page. A credit can point to a page, so a person with a page needs no person feed (R-PEOPLE-3 item 2).
16. The hint below the People list is "An artist or label page is a feed of releases. A person feed is the feed of one person, with links to each feed that credits that person. A person with an artist page needs no person feed: credits can point to the page."

### The Color Of A Person Feed

17. A person feed uses the entity color token of a person: `entity.dark.person` and `entity.light.person` in musicindex-assets `429f7b2`, owned by musicindex ADR 0156 item 39. Studio makes no person color of its own. The task copies `tokens.json` from musicindex-assets to `crates/api/ui/assets/`, and adds `--c-person` and the dot class `person`, as `crates/api/ui-tests/type-dot.test.mjs` asks.

### The Key Of A Person Feed

18. A Nostr key in a person feed is a contact item of that feed for the request sheet of [ADR 0386](0386-the-inbox-and-link-requests.md) items 25, 26, 28 to 30. The key is in `podcast:txt purpose="npub"` or in `podcast:person`.

### The Sequence

19. Studio writes no person feed and reads no person feed claim before Stophammer indexes person feeds (R-PEOPLE-12 item 1). The orchestrator session tells when the index step is deployed. The task file of this ADR starts after that signal.

### A Person Feed That Music Index Already Has

20. When the sheet opens, the core asks the index for a person feed with a Nostr key or a website of the person. When the index has one, the sheet starts with the warning "Music Index already has a person feed for this key or website: {title} on {host}." and **Link This Feed** (primary). **Link This Feed** writes half A of item 6 with the GUID and the URL of that feed, through Review. It makes no new feed. **Make a New Feed Anyway** keeps the sheet of items 4 to 9. Until the index read exists, the sheet has no warning.

### Discard, Merge, Removal And A Changed Address

21. **Discard** of the change set puts back the draft of each feed that was not written. It removes a new person feed from the collection, with its confirmation, only when two conditions are true. The host never accepted the file of the person feed, and no hosted file of the change set names the person feed. Otherwise the person feed keeps its draft.
22. A merge of two people gives the person feed of the removed person to the person that stays. When the two people have a person feed, the person that stays keeps its own. The other person feed then has no person, and item 1 applies. The undo of the merge puts back the two links. When an undo and a different link name the same feed or the same person, the link with the newest confirmation stays. Item 23 has the same rule.
23. The removal of a person removes no person feed from the collection. The feed then has no person, and item 1 applies. The undo of the removal puts back the link and the confirmation.
24. Each function that corrects the `feedGuid` or the `feedUrl` of a link after a change of GUID or address also corrects the credits with that link.

## Acceptance Criteria

Mechanical:

- A core test refuses to make a person feed when the confirmation of item 4 is not set. For a made feed, it keeps the confirmation and its time.
- A core test of the writer gives a person feed with `podcast:medium` `person`, a `podcast:guid` and no regular items. The feed has one `podcast:remoteItem` for each selected release (item 6).
- A core test gives a `remoteItem` with no `itemGuid` for a channel credit (item 6). For a person with track credits only, it gives one `remoteItem` with `itemGuid` for each track.
- A core test gives the `feedGuid` and the `feedUrl` of the person feed on each credit of the person in each selected release. The test finds no change in a `podcast:value` block of a release (items 6 and 7).
- A core test gives `rel="member"` in the person feed and a channel `podcast:person` with `feedGuid` in the artist page for each selected member page (item 5).
- A core test gives the rows of "New credits to add" for a release that the person feed does not list (item 10). It gives no row after **Not This Person** (item 11).
- A core test gives the People marker "No person feed" for a person with no page and no person feed (item 15). It gives no such marker for a person with a linked artist page.
- A core test gives the warning of item 20 when the index knows a person feed with a key of the person, and **Link This Feed** writes half A with no new feed.
- A Node test of the sheet view model keeps the primary button off until the confirmation is set (item 4).
- A core test keeps the `feedGuid` of a credit that points to a different feed (item 6).
- A core test discards a change set with a new person feed, before and after the write of one feed (item 21).
- A core test merges two people, and removes a person with a person feed. It finds the feed and its link after each undo (items 22 and 23).
- A core test changes a placeholder GUID to the real GUID. Each credit that names the person feed gets the new GUID and the new address (item 24).
- A core test of the Inbox gives a claim row for a person feed that lists a release (item 13). The release has a credit with that name and no `feedGuid`.

Visual:

- The tab **Credits** in the two states of item 3, the sheet, and the section "New credits to add". Each at 390 px, 761 px and the desktop width, in the dark and the light theme.
- The People list with the markers of item 15, in the two themes and at 390 px.
- An Inbox row of item 13 in the two themes and at 390 px.

## Consequences

- A user can confirm the credits of a person in each release of the collection with one sheet and one Review.
- A label can keep the person feeds of its artists, and the confirmation box records that the person asked.
- A release that Studio writes can have credits with `feedGuid` before the apps read them. An app that does not read `feedGuid` ignores it.
- A second person feed for one human is possible when two tools each make one. The hint of item 4 warns. The index cannot merge the two feeds.

## Options Not Chosen

- A person feed only for the user of Studio, with a "This is me" control. Not chosen by the operator: a label keeps the feeds of its artists.
- The person feed in the Catalog. Not chosen: a person feed has no release to edit, and the Catalog lists releases and pages.
- A person color made in Studio. Not chosen by the operator: the color is a shared token.
- Person feed markers for each person. Not chosen by the operator: a person with an artist page needs no person feed.

## Open Questions

1. Does Studio repeat each channel person on each item where that person takes part (R-PEOPLE-7 item 1)? The task must find what the writer does now. Default: the task reads the writer and reports. A change is a separate decision. This question stays open after the acceptance.
