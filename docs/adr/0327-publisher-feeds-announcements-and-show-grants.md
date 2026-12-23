# ADR 0327: Publisher Feeds, Announcements And Show Grants

- Status: Accepted
- Date: 2026-12-07
- Owner: operator
- Accepted: 2026-12-07. The operator accepted the consolidation rule of each changed decision (global decision of 2026-11-14, musicindex-research `df7b823`). ADR 0303 had three "Changed by" lines, the limit. [ADR 0324](0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md) changes its item 36. The rule thus applies again to area 17, "Live shows and connected apps", of the [ADR consolidation plan](../plans/adr-consolidation-plan.md). This ADR makes no new decision, and it restates each live rule of ADR 0303 with the changes of ADR 0304, ADR 0308 and ADR 0323.
- Supersedes: [ADR 0303](../archive/adr/0303-publisher-feeds-announcements-and-show-grants.md), Publisher Feeds, Announcements And Show Grants. ADR 0303 names the ADR that it superseded, and that ADR is in `docs/archive/adr/`.
- Changed by: [ADR 0324](0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md) items 8 and 9, on 2026-12-07. Item 36: a live item can also be in a podcast that Studio can write.
- Changed by: [ADR 0328](0328-a-feed-grant-lets-an-app-manage-the-live-items-of-a-feed.md) items 1 to 33, on 2026-12-08. Items 45 to 53: a feed grant of one app on one feed replaces the show grant. The app makes, changes, starts, ends and deletes the live items of the feed, and sets their item value block.
- Changed by: [ADR 0336](0336-a-read-only-feed-keeps-link-changes-in-its-draft.md) items 1 to 4, on 2026-12-12 (Proposed). Item 5: a feed of a link can be read-only. The draft keeps the link change, and Review asks for the file host of each read-only feed before the write. This is the third "Changed by" line, the limit.
- Supersedes: [ADR 0136](../archive/adr/0136-one-announcement-choice-at-the-write.md), One Announcement Choice At The Write. Items 15, 19, 20, 25, 26 and 50 restate its live rules.
- Uses: [ADR 0304](0304-each-track-has-a-date-the-feed-check-examines-dates-and-the-end-of-a-show-sets-its-end-time.md) items 13 and 14 for the end time of an ended show. [ADR 0308](0308-a-live-show-has-no-recording.md) item 1 for a live show with no recording. [ADR 0323](0323-a-live-item-has-a-socket-io-and-a-music-index-live-value.md) items 1 to 12 for the two live values. Items 38, 40, 41, 45 and 48 restate their changes. These three ADRs stay current for their other items.
- Uses: [ADR 0007](0007-draft-diff-write-and-announce.md) for the draft, the diff and the write. [ADR 0368](0368-feed-types-and-feed-identity.md) for the feed types and the GUIDs. [ADR 0287](0287-library-and-file-operations.md) items 6 to 13 for the release folder. [ADR 0365](0365-file-host-connectors.md) for the test servers.
- Uses: these current ADRs own a part of this area. This ADR names each one at its item. [ADR 0058](0058-grant-vaults-and-connected-apps-on-the-server.md) (the grant vaults and the apps on the server), [ADR 0378](0378-credits-and-nostr-keys.md) (the payments and the credits of a publisher feed), [ADR 0345](0345-catalog-and-overview.md) (the roles of a publisher feed, of each link and of the form, and a playlist as a release), [ADR 0122](0122-a-new-user-starts-with-a-default-file-host.md) (the placeholder GUID), [ADR 0110](0110-a-connected-app-signs-each-request-with-its-own-key.md) (the key of an app and the pairing), [ADR 0127](0127-a-changed-feed-gets-a-new-build-date.md) (the build date), [ADR 0277](../archive/adr/0277-shell-and-navigation.md) items 38 to 52 (the tabs and the outline).
- Uses: these current ADRs also own a part of this area. [ADR 0161](0161-a-live-item-needs-a-stream-and-a-content-link-is-recommended.md) (the checks of a live item), [ADR 0184](0184-after-a-move-studio-shows-the-podping-of-the-move.md) (the podping of a move), [ADR 0189](0189-a-move-sends-one-podping-of-the-old-address.md) (the address of a move), [ADR 0190](0190-review-gives-the-return-wait-of-music-index.md) (the send time of a return), [ADR 0191](0191-a-return-warning-has-the-warning-color-and-a-sent-podping-can-go-again.md) (the podping that goes again), [ADR 0251](0251-review-writes-the-two-sides-of-a-changed-link.md) (the write of the two sides of a link).
- Uses: [ADR 0257](0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) items 3, 9, 10 and 12, [ADR 0345](0345-catalog-and-overview.md) item 75 and [ADR 0293](0293-a-file-host-for-an-upload-by-hand.md) items 6, 27 and 30 to 32. Items 2, 5, 8, 9, 10, 12, 14 and 22 restate their changes of this area. These three ADRs stay current for their other areas.
- Uses: [ADR 0299](0299-feed-moves-and-retirement.md) items 134 and 135 (a write of only deletions sends no podping) and items 144 to 147 (the button of a podping line). Items 19 and 35 name these changes.
- Source: the archived ADRs keep their context, their sources, their alternatives and the operator selection of each rule.

## Context

- ADR 0205 consolidated three ADRs. ADR 0041 gave the publisher feeds and their links. ADR 0052 gave the announcements through the Podcast Index hub. ADR 0054 gave the live items, the connected apps and the show grants. ADR 0255 restated ADR 0205 on 2026-11-24. It also restated the archived [ADR 0228](../archive/adr/0228-undo-in-the-bar-a-notice-that-stays-and-the-rc28-check-findings.md) items 14 to 16, the archived ADR 0231 items 7 to 11 and ADR 0246 items 1 to 3.
- Then three subsequent ADRs changed ADR 0255:
    - ADR 0257 items 3, 9 and 12 changed items 9 and 14. A release has one link for each of the roles `artist`, `label` and `hosting`. A field change also writes `itunes:author`, and Studio writes `podcast:publisher` in the sequence publisher, label, artist.
    - ADR 0295 item 75 changed item 10. A new link goes first in the channel of the page, not last.
    - ADR 0293 items 6, 27 and 30 to 32 changed items 2, 5, 12 and 22. They give a random GUID on a `manual` file host and the links to such a feed. A link has no `feedUrl` before the address is known, or while the site gives a new address at each upload. The write announces the verified address.
- ADR 0255 then had three "Changed by" lines, the limit of the global decision of 2026-11-14. Thus this ADR restates ADR 0255 in one document.
- Item N of this ADR is item N of ADR 0255, with each change in it. A citation "ADR 0255 item N" in an earlier record thus finds its rule at item N of this ADR. Item N of ADR 0255 restated item N of ADR 0205. Thus a citation "ADR 0205 item N" also finds its rule at item N of this ADR.
- ADR 0257, ADR 0295 (now ADR 0345) and ADR 0293 stay current, because they have items in other areas.
- ADR 0299 changed items 19 and 35 with no "Changed by" line. Items 134 and 135 of ADR 0299 add a write of only deletions to the writes with no check box. Items 144 to 147 of ADR 0299 give the button of a podping line. They apply to the notice after a write and to the notice after a move. Items 19 and 35 name these changes. ADR 0299 stays current and owns them.
- Some text of the superseded ADRs was true only before a later phase. ADR 0255 left it out, and this ADR also leaves it out:
    - ADR 0041 said that Studio did not have the shell of ADR 0039. It also said that the announcement of a new publisher feed waits for Phase 10. Item 24 gives that announcement.
    - ADR 0054 said that the Server Shell phase must decide the connected apps of a server user. ADR 0058 decided it.
    - ADR 0054 item 7 gave v4vmm as an example of a connected app. On 2026-11-01 the operator said that musicindex-live-publisher is the only app that connects. This ADR gives musicindex-live-publisher as the example. This is not a change of a rule.

## Decision

### Publisher Feeds

1. A publisher feed has `podcast:medium` `publisher`. It has a set of roles from the nine roles of musicindex ADR 0097 R-ROLE-1. The collection keeps the set of each publisher feed, inferred or confirmed (ADR 0345 items 5, 6 and 9).
2. The user makes a new publisher feed in "Add feeds", with a host, a file name, a name and a role. The feed GUID is the UUIDv5 of its address ([ADR 0368](0368-feed-types-and-feed-identity.md) item 5). On a `manual` file host, the new feed gets a random UUID (version 4) in place of it ([ADR 0293](0293-a-file-host-for-an-upload-by-hand.md) item 6). The draft gives the name to `title` and to `itunes:author`. The feed gets a release folder (ADR 0287 item 1). The form has the roles "Artist", "Label" and "Publisher" (ADR 0345 item 13).
3. A publisher feed on a connected host is editable. Its page has the title, the name, the description, the image, the website, the roles and the list of releases. The publisher page also edits the value block, the support links, the people and the license ([ADR 0378](0378-credits-and-nostr-keys.md)). The pages of a publisher feed are tabs (ADR 0277 item 46). A publisher feed has no outline (ADR 0345 item 51). It has a Files page, as a release has.
4. A publisher feed from a host can have no confirmed set of roles. Then Studio records an inferred set from the `rel` of its channel `remoteItem` elements (ADR 0345 items 3 and 7). A set becomes confirmed when the user selects it, or when Studio records it for a change of a link (ADR 0345 item 8). A feed with no recorded set and no inferred set needs a set that the user selects before the first change of a link.

### The Link

5. A link joins a publisher feed and a release of the collection. A release is an album (`music`) or a playlist (`musicL`) (ADR 0345 item 1). Each of the two feeds is on a connected host. A feed on a `manual` file host can be one side of a link (ADR 0293 item 30). Studio does not offer a release that is not in the collection, or a release that is read-only.
6. In the publisher feed, a link is a channel `podcast:remoteItem` with the release `medium`: `music` or `musicL` (ADR 0345 item 2). A channel `remoteItem` with no `medium` is also a release link if it names a collection feed with medium `music` or `musicL` (ADR 0246 items 1 and 2). Discovery and the store of a read file have no list of the releases of the collection. They keep the medium test of the first sentence.

   A link has the `feedGuid` and the `feedUrl` of the release, its title in `title`, and the roles in `rel`. `rel` has the roles of that link with one space between two roles (ADR 0345 item 22).

   When Studio sets the `rel` of a link with no `medium`, it also writes the release `medium`. Studio leaves a channel `remoteItem` with no `medium` unchanged when it names no release in the collection.
7. In the release, a link is a `podcast:remoteItem` with `medium="publisher"` in `podcast:publisher`. It has the `feedGuid` and the `feedUrl` of the publisher feed, its title in `title`, and the roles in `rel`. Studio does not write a channel `remoteItem` with `medium="publisher"` that is not in `podcast:publisher` (Stophammer ADR 0069 §1a).
8. An add or a removal of a link changes the draft of each of the two feeds. Studio starts a draft for a feed that has none. Each feed keeps its own diff and its own write (ADR 0007). After the change, the page names the other feed that has a changed draft.

   Review of a feed also writes each linked feed whose link changed, with a check box that is on and locked (ADR 0251 items 1 to 9). One press of **Write to the File Host** writes each release first and each page after it (ADR 0251 item 7). The check box "Send a podping" applies to each of these writes. A change set with a feed on a `manual` file host shows **Upload by Hand…** for that feed. The release comes before its pages (ADR 0293 item 30).

   If the release write fails, Studio does not write the artist page. If the artist page write fails, the release stays written, and Review shows the artist page error. Before Studio adds the link of a new release, it starts a draft of the artist page when that page has none.
9. A release can have more than one publisher feed. The first one in the sequence of `podcast:publisher` is the primary publisher. The page of a release shows its links in the fields **Artist**, **Label** and **Publisher** of ADR 0257 items 1 and 20. These changes of [ADR 0257](0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) apply:
    - A release has at most one link with the role `artist`, one with the role `label` and one with the role `hosting`. A link with the role `curator` does not change (ADR 0257 item 9). The core refuses a link that gives a release a second page of one of these roles, with the error code `role_taken` (ADR 0257 item 10).
    - Studio writes the items of `podcast:publisher` in this sequence: the publisher, the label, then the artist page. An app that reads only the first item gets the publisher. The user does not change the sequence (ADR 0257 item 12).

10. The publisher page shows the releases in the sequence of the channel `remoteItem` elements of item 6. The user changes the sequence there. A new link of a release to a page goes first in the channel of the page ([ADR 0345](0345-catalog-and-overview.md) item 75).
11. A change of the set of roles adds or removes that role in the `rel` of each link in the draft of the publisher feed (ADR 0345 item 24). A role that the user removed from one link stays off that link. This applies to the two kinds of release. It also changes the `rel` of the link in the draft of each linked release (ADR 0345 items 3 and 24).
12. The `feedGuid` of a link is the `podcast:guid` of the draft of the other feed. When the other feed has no draft, it is the `podcast:guid` of its hosted file. The `feedUrl` is the public address of the other feed. A feed with a placeholder GUID has no public address, so its link has no `feedUrl` (ADR 0122 item 5). These rules apply to a link to a feed on a `manual` file host (ADR 0293 items 31 and 32):
    - While the check box "This site keeps the address when I replace a file" of that file host is off, the link has the `feedGuid` and no `feedUrl`.
    - When the check box is on, the link has the `feedUrl` of the known address. A link to a feed with no known address has no `feedUrl`.
    - Studio can record an address of such a feed while the check box is on. Then the core puts the `feedUrl` into each draft that links to the feed by its GUID. Each of these drafts gets its own Review and its own write. With the check box off, the core changes no draft.
13. Studio keeps each `remoteItem` that it did not make. A link to a feed that is not in the collection shows as "Not in the collection". The user can remove it from the open feed. That removal changes no other feed.
14. In a release, Studio changes only `podcast:publisher` for a link. A change of the field **Artist** of a release also writes `itunes:author`: the title of the artist page with an empty release alias, else the alias ([ADR 0257](0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) item 3). In a publisher feed, Studio changes only the fields of item 3 and the channel `remoteItem` elements.

### The Method Of An Announcement

15. Studio announces a feed with one request: `GET <hub>?url=<feed address>&podping=1`. A request always has `podping=1` (ADR 0136 item 3). The hub is `https://hub.podcastindex.org/pubnotify`. A shell can select a different hub, for example a local test server.
16. The request uses no key, no Hive account and no secret.
17. A response with the status 200 is a success. A response with the JSON `status` `false` or `"false"` is a refusal. Each other status, each refusal and each network failure is a failure.
18. Studio does not send a separate notice to the musicindex API. Stophammer reads the podping and crawls the feed. This changes the archived ADR 0035 item 21: "the musicindex API" is reached through the podping. With this change, ADR 0287 item 62 is in force, and [ADR 0204](0204-feed-files-moves-and-the-server.md) item 21 gives the announcement of a move.

### The Announcement Choice

19. One check box gives the announcement choice of a write. One check box applies to each feed of a change set (ADR 0136 items 1 and 7). This item owns its position and its label:
    - The XML changes come before the file operations. The file operations are in a fold that is closed when the sheet opens. The fold head is "File operations ({n})".
    - In the review sheet, the check box is in the footer, at the right side, directly above the write button. It is in view at each scroll position. Its label is "Send a podping". A write error shows in the footer directly above the check box and the write button.
    - The review sheet has no row **Announce**. It does not show the address of the podping or the time of the send.
    - When the feed has no public address, or when the write deletes the feed file, the sheet has no check box. A line with the cause is in the position of the check box. A write of only deletions also sends no podping, and its line is "No podping: this write does not change the feed." (ADR 0299 items 134 and 135).
    - On the review page of a change set, the check box has the label "Tell Podcast Index and send a podping", directly above the write button.
20. Studio remembers the last choice for the next write. It starts on. The Settings page has no announcement section (ADR 0136 item 2).

### The Addresses

21. Studio announces the public address of the feed ([ADR 0299](0299-feed-moves-and-retirement.md) items 5 to 14).
22. A write with a move of the feed XML announces one address: the address before the move. A move with no address before the move announces the new address (ADR 0189 items 1 and 2). On a `manual` file host, Review can be unable to know the address of the feed before the upload. Then Review says "Studio announces the address that you paste.", and the write announces the address that the upload verified (ADR 0293 item 27).
23. A feed with no public address gets no announcement. A write is not blocked for this reason.
24. The first write of a new release or a new publisher feed gets an announcement, as each other write does.

### The Diff

25. The diff lists each planned announcement with its address. The check box does not show when the feed has no public address. The sheet then gives that reason (ADR 0136 item 5).
26. The planned announcements are a part of the diff ID. A change of the check box saves the choice and gets the diff again, so the user does not approve a second time (ADR 0136 item 4).

### The Queue

27. A write that completes with no error puts each planned announcement into a queue in the collection. A write that stops with an error puts nothing into the queue.
28. Studio sends an announcement 30 seconds after the write, so that the host or its CDN serves the new file. The write of a return can send its podping at a later time (ADR 0190 items 6 and 7).
29. After a failure, Studio tries again at 1, 2, 4 and 8 minutes after the failure. After the fifth failure, the announcement is failed.
30. A new announcement for an address that waits in the queue replaces the waiting one. Its 30 seconds start again. An announcement that Studio sends at that time is not replaced.
31. The write does not wait for the announcement. A failed announcement does not change the write.
32. At each start, Studio marks each waiting announcement that is older than 24 hours as failed. It sends each younger one at its time.
33. Studio keeps the last 10 finished announcements of each feed, and deletes older ones.

### The Status

34. The page of a feed shows the last announcement: waiting with its send time, sent with its time, or failed with its time and its error text.
35. Studio has no button that announces a feed with no write, with one exception. The notice of a move by Studio has **Send the Podping** or **Send the Podping Again**, which puts one announcement into the queue (ADR 0184 items 3 to 10, ADR 0189 items 3 to 7). A failed line and a sent line have the button (ADR 0184 item 7, ADR 0191 item 4). A feed with no public address has no button (ADR 0184 item 11). The click of the user is the approval of that announcement.

    ADR 0299 items 144 to 147 give the current rule of the button of a podping line. In the notice after a write, a failed line has **Send the Podping Again**, and a sent line gets it in the state "no reply". In the notice after a move, a failed line always has the button, and a sent line gets it after the wait of the write notice. Item 60 gives an open point about this item.

### The Live Item Editor

36. A live item is in an album feed that Studio can write, or in a show feed. A show feed is a new feed with `podcast:medium` `music` that the user makes for live items. Its form is that of a new album feed ([ADR 0032](0032-new-releases-formats-paths-and-new-feeds.md)).
37. A new live item gets a new UUID v4 `guid`, the status `pending`, and a `start` time from the user. The `guid` does not change after that ([ADR 0368](0368-feed-types-and-feed-identity.md) item 7).
38. The page of a live show edits the title, the description, the image, `start`, `end`, the stream enclosure, `podcast:contentLink` and the item value routes. It shows each `podcast:liveValue` in the section "Live value", with the fields **Socket.IO address** and **Music Index address**, and a row for each value with a different protocol. The user can change or remove each value (ADR 0323 items 1 to 7). The tab Live Shows of the feed page has one row for each show, and the page of one show keeps this tab (ADR 0277 item 49). The page also removes the show:
    - The page of a live show has the button **Remove the Show** at its end. It is destructive.
    - The button opens a confirm with the title `Remove “{title}”?` and the destructive button **Remove the Show** ([ADR 0193](0193-a-destructive-button-is-the-first-button-of-its-row.md)).
    - The text of the confirm is "Studio removes the show from the draft. The feed changes at the next write." For a show with the status `live`, the text also says "Apps lose the stream of this show at that write."
    - After the confirm, Studio removes the live item from the draft and shows the tab **Live Shows**. Review shows the removal before the write, as each change of the draft.
    - The tab **Live Shows** has no remove control on its rows. The removal adds no rule to the UI. A rule of the core about a live item with a grant stays in the core.
39. Studio does not write a live item with no `start`, with a `status` that is not `pending`, `live` or `ended`, or with no stream. ADR 0161 items 1 to 9 give the checks of the stream and the warning for a live item with no content link. A refusal stops the write before any change on a host, as for an incorrect address.
40. "Go live" changes the status from `pending` to `live`, and "End the show" changes it from `live` to `ended`. Each one changes the draft and opens the review sheet. The user writes, and the announcement follows. When "End the show" changes the status to `ended`, and the end time is empty or later than the time of the change, the core sets the end time to the time of the change, in the same draft (ADR 0304 item 13).
41. A live show has no recording. An `ended` live item keeps its stream enclosure, its start time, its end time and its status. Studio gives no control that puts an audio file in the enclosure of a live item (ADR 0308 item 1).

### Connected Apps

42. A connected app is a program of the user, for example musicindex-live-publisher, that asks Studio to write a live item change. Studio owns the vault, the collection and the write. The other app does not open them.
43. The user adds a connected app in Studio with a name. The app pairs with a one-time pairing text, and signs each request with its own key. Studio keeps no token of an app (ADR 0110 items 1 to 11). The user can remove the app at any time.
44. The routes for connected apps are under `/app/v1/`. Each request needs a signed event of the key of an active app, and no other credential (ADR 0110 items 12 to 16). The pairing request has the signed event of a new key (ADR 0110 items 10 and 13). The routes need a loopback `Host` on the desktop, and the server serves them on the public origin (ADR 0058 item 16). The `/api/` routes do not accept the credential of an app. Thus the rule of [ADR 0277](../archive/adr/0277-shell-and-navigation.md) items 5 and 12 for `/api/` does not change.
45. A connected app can only list its show grants, change the status of a granted live item, and set, change or remove each `podcast:liveValue` (ADR 0323 items 9 to 11). ADR 0110 also gives the routes of the pairing, of the identity of the app, and of the wrapper of a grant (ADR 0110 item 23).

### Show Grants

46. When a diff adds or changes a `pending` live item, the review sheet has a grant check box. It names the app, for example "Let {app} start and end this show, and set its live value" (ADR 0110 item 19). The diff lists the grant, and the grant is a part of the diff ID.
47. The approved write records the grant. A grant names the feed, the `guid` of one live item and one app. It keeps the live value origin of that app (ADR 0110 items 19 and 25).
48. A grant covers only these changes of that live item: the status from `pending` to `live`, the status from `live` to `ended`, the end time that "End the show" sets with the status `ended` (ADR 0304 item 14), and the set, change or removal of each `podcast:liveValue` (ADR 0323 item 9). A granted write also sets `lastBuildDate` (ADR 0127 item 21). Each other change needs a normal diff.
49. A grant ends at the first of these events:
    - A write sets the status to `ended`.
    - 24 hours pass after the `end` time, or after `start` when there is no `end`.
    - The live item leaves the feed.
    - The user removes the grant.
50. For a granted change, Studio reads the hosted file, applies only the change, and makes its diff. Studio checks that the diff changes nothing that the grant does not cover, and the check ignores `lastBuildDate` (ADR 0127 item 21). Then it writes through `pipeline::write_draft` with the ID of that diff. The snapshot, the conflict check and the announcement are the same as for each write. A granted write always announces, and it has no check box (ADR 0136 item 6).
51. Studio refuses a granted change when the feed has a draft with changes, or when the grant has ended. A granted write uses the grant vault of ADR 0058, so it also works while the user vault is locked (ADR 0058 items 11 to 13). Studio thus never writes an edit of the user that the user has not approved.
52. The page of a live show lists each granted write, with the name of the app and the time. It also lists each refused granted write, with the cause (ADR 0110 item 43).

### The Change To ADR 0007

53. The ADR 0007 invariant "No write occurs without a diff that the user has seen" becomes: no write occurs without a diff that the user has seen, or a change that a show grant of the user covers.

### Invariants

54. No feed changes without a diff that the user saw, or a change that a show grant of the user covers (item 53). The same rule applies to an announcement, with the exception of the button of item 35.
55. A link has the same `rel` on its two sides. A link does not change the feed GUID or an item GUID ([ADR 0368](0368-feed-types-and-feed-identity.md) items 6 and 7).
56. An announcement never changes or stops a write. An announcement uses no secret. No test sends a request to a host outside the computer ([ADR 0365](0365-file-host-connectors.md)).
57. A connected app never gets a secret of the vault. A granted write changes only what the grant covers.
58. A write to a host occurs only through `pipeline::write_draft`.

### Points That Stay Open

59. Closed. ADR 0257 items 1, 12 and 20 replaced the display sentence of ADR 0255 item 9, and item 9 restates the rule of ADR 0257.
60. Item 35 keeps the text of ADR 0255 item 35: "with one exception. The notice of a move by Studio". ADR 0299 items 144 to 147 also give **Send the Podping Again** to a line of the notice after a write. The archived [ADR 0228](../archive/adr/0228-undo-in-the-bar-a-notice-that-stays-and-the-rc28-check-findings.md) item 9 and the archived ADR 0229 item 5 gave that button before ADR 0255, and ADR 0255 did not restate it. This consolidation keeps the two texts. A subsequent decision can state the exceptions of item 35 in one sentence.

## Alternatives Considered

- Keep ADR 0255 current and add a fourth "Changed by" line. Not chosen: the global decision of 2026-11-14 permits three.
- Put ADR 0255 into one ADR with the other ADRs of area 17. Not chosen: the other ADRs of the area have no "Changed by" line at the limit, and their rules are current in their own records.
- Restate ADR 0257, ADR 0293 and ADR 0295 in full. Not chosen: they have items in other areas. Items 2, 5, 8, 9, 10, 12, 14 and 22 restate their changes of this area.

The superseded ADRs give the alternatives of each original decision.

## Consequences

- One ADR gives the publisher feeds, the announcements and the show grants. A reader finds each item here, or at the item of a named current ADR.
- One link changes two drafts. The user writes each one.
- Studio depends on a public service of Podcast Index. When the hub stops or changes, the announcements fail, and the feed page shows each failure. The writes continue.
- On the desktop, an announcement waits only while Studio runs. A stop of Studio for more than 24 hours loses the waiting announcements, and the feed page shows them as failed.
- A test cannot send a request to the real hub ([ADR 0365](0365-file-host-connectors.md)). A local test hub takes its place.
- A granted "Go live" write waits 30 seconds before its announcement (item 28), and the hub sends an update podping, not a `live` podping. Stophammer crawls the feed after that podping.
- This ADR owns the contract of the connected apps. musicindex-live-publisher cites it.
- The code comments, the test names and the failure messages in `crates/` that name ADR 0255 or an older ADR of this area stay. The item maps resolve them. A subsequent task changes them to the items of this ADR.
- A subsequent change to this area changes this ADR with a "Changes" line. After three changes, a new current ADR replaces this ADR.

## Non-Goals

- `podcast:podroll` and the `feedImg` attribute in a publisher feed. [ADR 0268](0268-a-track-has-its-own-support-links-and-a-feed-has-recommended-music.md) gives the podroll of each feed.
- A change of the `title` or the `feedUrl` of a link after a change of the title or the address of the other feed.
- A link to a feed that is not in the collection.

## How This Decision Is Checked

Mechanical. The tests of the superseded ADRs and of the changing ADRs enforce these items, and this ADR adds no test. The checks of ADR 0304, ADR 0308 and ADR 0323 examine the changes of items 38, 40, 41, 45 and 48. A test name or a failure message can name an archived ADR, and the item map gives the new item.

- The links (items 5 to 14):
    - `crates/core/tests/publisher.rs` `link_writes_one_item_in_each_draft_with_the_same_rel` gives the two `remoteItem` elements of items 6 and 7 in the two drafts, with the same `rel`. `unlink_removes_the_link_and_keeps_an_item_that_names_no_feed_of_the_collection` takes the release side out, and it keeps a link to a feed that is not in the collection (item 13).
    - `crates/api/src/tests.rs` `a_link_starts_the_draft_of_a_written_release_with_no_draft` starts the draft of a release with no draft (item 8).
    - `crates/core/tests/publisher.rs` `set_roles_changes_the_rel_in_the_publisher_draft_and_in_each_linked_release` changes each `rel` in each draft of item 11. `crates/api/src/tests.rs` `a_link_changes_both_drafts_and_a_role_change_and_a_removal_follow_it` does the same through the routes.
    - `crates/core/tests/publisher.rs` `a_second_artist_label_or_publisher_page_is_refused_before_draft_changes` and `release_credit_links_are_written_in_publisher_label_artist_sequence` examine item 9. `release_artist_and_publisher_share_one_link_and_author_follows_without_alias` and `release_alias_stays_after_artist_change_and_clear_writes_the_page_title` examine item 14.
    - `crates/core/tests/publisher.rs` `a_new_link_goes_before_the_release_entries_of_the_page` puts a new link before the first release entry of the page, and an entry that is not a release keeps its position (item 10).
    - `crates/core/tests/placeholder_guid.rs` `a_new_feed_on_a_manual_host_gets_a_random_guid_and_no_self_link` examines item 2 on a `manual` file host. `a_link_to_a_manual_feed_has_an_address_only_when_the_host_keeps_it` and `crates/core/tests/pipeline.rs` `a_link_to_an_addressless_feed_gets_its_address_after_the_verified_upload` examine item 12. `crates/api/ui-tests/recipients.test.mjs` "ADR 0293 item 30 writes a release before its linked pages" examines the write order of item 8.
- The announcements (items 15 to 35):
    - `crates/core/tests/pipeline.rs` `a_write_of_a_feed_with_a_public_address_queues_one_announcement` puts the planned announcement into the queue. `crates/api/src/tests.rs` `a_write_sends_one_announcement_to_the_hub` sends it to a local test hub with `podping=1` (items 15 and 27).
    - `crates/core/tests/pipeline.rs` `with_the_choice_off_the_diff_gives_off_and_the_write_queues_nothing` and `crates/api/src/tests.rs` `the_choice_off_sends_no_announcement` prove that a write with the check box off sends nothing.
    - `crates/core/tests/pipeline.rs` `a_feed_move_queues_only_the_address_from_before` and `a_feed_move_without_an_old_address_plans_the_new_address` examine item 22.
    - `crates/core/tests/pipeline.rs` `a_change_of_a_setting_after_the_diff_gives_diff_not_approved` proves that a change of the choice after the diff makes the old diff ID fail (item 26).
    - `crates/core/src/announce.rs` `five_failures_give_the_retry_times_and_then_the_state_failed` and `two_queue_calls_for_one_address_within_the_wait_give_one_row` examine items 29 and 30. `a_feed_keeps_its_newest_10_finished_rows_and_its_waiting_row` examines item 33.
    - `crates/api/src/tests.rs` `resuming_fails_a_waiting_announcement_older_than_a_day` marks a waiting announcement older than 24 hours as failed when the workspace starts its announcements (item 32).
    - `crates/api/ui-tests/announce.test.mjs` "the footer of the review sheet gives the label and the cause of no podping (ADR 0255 item 19)" gives the label of item 19 and the lines of each cause, also the line of item 22 on a `manual` file host.
- The live items and the grants (items 36 to 52):
    - `crates/api/src/tests.rs` `a_live_item_goes_live_and_ends_through_three_writes` adds a live item, writes it, then does "Go live" and "End the show" through the draft. The written feed has each status in sequence and the same `guid`.
    - `crates/core/tests/pipeline.rs` `a_live_item_with_no_stream_does_not_write` refuses a write of a live item with no stream, and the hosted file and the snapshots do not change.
    - `crates/api/src/tests/apps.rs` `a_bearer_header_gives_401_app_key_required_and_the_app_layer_refuses_a_big_body` refuses a bearer token on `/app/v1/`. `the_api_and_auth_routes_refuse_the_nostr_header` refuses the credential of an app on `/api/`.
    - `crates/api/src/tests/apps.rs` `a_connected_app_starts_a_show_sets_its_live_value_and_ends_it` sets the status to `live`, sets and removes the `podcast:liveValue`, and sets the status to `ended`. It proves the answer and the write record of each change, and that the grant ends after the last one. It does not read the hosted file after the status `ended`.
    - `crates/core/tests/pipeline.rs` `a_change_of_the_title_with_a_granted_write_gives_not_covered` refuses a change that the grant does not cover. `a_refused_granted_write_adds_its_cause_to_the_list_of_granted_writes` refuses a change while the feed has a draft with changes, and a change after the end of the grant. `crates/api/src/tests/apps.rs` `a_granted_change_with_a_changed_draft_is_refused_and_listed_with_the_feed_state` refuses the change through the route.
    - `crates/core/tests/pipeline.rs` `a_granted_write_announces_with_the_choice_off` examines the last sentence of item 50.
- The commit checks pass.

No test examines item 60, because it is an open point.

Visual: no new visual check. The visual check of the archived ADR 0041 passed (`docs/reviews/2026-10-25-phase-8-visual-check.md`).

Human, by the operator. The review files and the [operator human checks](../runbooks/operator-human-checks.md) give the state of each gate. Two human tests of the superseded ADRs stay open until they run:

- The archived ADR 0052: after a write of a real feed, the hub accepts the request. A podping with the feed address appears, and Stophammer crawls the feed.
- The archived ADR 0054: a connected app uses the contract against a real Studio during a test show.

## Item Map

Item N of this ADR is item N of ADR 0303. The archived [ADR 0303](../archive/adr/0303-publisher-feeds-announcements-and-show-grants.md) has the map for the ADRs that it replaced. The text and the table after the first table keep that map, and "this ADR" in them names ADR 0303, with the same item numbers as this ADR.

| Earlier item | New item |
| --- | --- |
| ADR 0303 items 1 to 60 | 1 to 60, each with the same number. The rows below give the items with a change |
| ADR 0303 item 38 | 38 (changed: ADR 0323 items 1 to 7, the two live values on the page of a show) |
| ADR 0303 item 40 | 40 (changed: ADR 0304 item 13, the end time of an ended show) |
| ADR 0303 item 41 | 41 (changed: ADR 0308 item 1, a live show has no recording) |
| ADR 0303 item 45 | 45 (changed: ADR 0323 items 9 to 11, each live value) |
| ADR 0303 item 48 | 48 (changed: ADR 0304 item 14 and ADR 0323 item 9, the end time and each live value) |

Item N of ADR 0255 is item N of this ADR. Item N of ADR 0205 is also item N of this ADR, because ADR 0255 restated ADR 0205 with the same numbers. The invariants of ADR 0255 are items 54 to 58.

| Old item | New item |
| --- | --- |
| ADR 0255 items 1 and 3 to 4 | 1, 3 and 4 |
| ADR 0255 item 2 | 2 (changed: ADR 0293 item 6, a random GUID on a `manual` file host) |
| ADR 0255 item 5 | 5 (changed: ADR 0293 item 30, a link to a feed on a `manual` file host) |
| ADR 0255 item 6 | 6 (ADR 0255 restated ADR 0246 items 1 to 3 in it) |
| ADR 0255 item 7 | 7 |
| ADR 0255 item 8 | 8 (ADR 0255 restated the archived ADR 0231 items 7 to 11 in it. Changed: ADR 0293 item 30, **Upload by Hand…** in a change set) |
| ADR 0255 item 9 | 9 (changed: ADR 0257 items 9, 10 and 12, one page for each role and a fixed sequence) |
| ADR 0255 item 10 | 10 (changed: ADR 0295 item 75, a new link goes first) |
| ADR 0255 item 11 | 11 |
| ADR 0255 item 12 | 12 (changed: ADR 0293 items 31 and 32, the `feedUrl` of a link to a feed on a `manual` file host) |
| ADR 0255 item 13 | 13 |
| ADR 0255 item 14 | 14 (changed: ADR 0257 item 3, a field change also writes `itunes:author`) |
| ADR 0255 items 15 to 18 | 15 to 18 |
| ADR 0255 item 19 | 19 (ADR 0255 restated ADR 0228 items 14 to 16 in it. Changed: ADR 0299 items 134 and 135, a write of only deletions) |
| ADR 0255 items 20 and 21 | 20 and 21 |
| ADR 0255 item 22 | 22 (changed: ADR 0293 item 27, the announcement on a `manual` file host) |
| ADR 0255 items 23 to 34 | 23 to 34 |
| ADR 0255 item 35 | 35 (changed: ADR 0299 items 144 to 147, the button of a podping line. Item 60 is open) |
| ADR 0255 items 36 to 53 | 36 to 53 |
| ADR 0255 Invariants | 54 to 58 |
