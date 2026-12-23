> Archived: superseded by [ADR 0369](../../adr/0369-review-and-write.md) on 2026-12-23. ADR 0369 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0285: A Release That Was Never Written Is Discarded

- Status: Superseded by ADR 0369
- Date: 2026-12-01
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-12-01 by the operator, in the conversation. The operator agreed with the recommendation of finding 1.
- Operator choice (finding 1 items 2 and 3): for a feed with no written version, the remove has the name "Discard", with the type of the feed. Its confirmation says that nothing on the file host changes.
- Technical choices: items 1, 4, 5 and 7 are choices of the main session.
- Changes: [ADR 0234](0234-a-new-release-is-written-with-its-pages-and-a-one-sided-link-is-reported.md) item 1. Review of a release that was never written shows **Discard the Release…**, not **Remove from Collection…** (item 3).
- Uses: [ADR 0375](../../adr/0375-undo-and-changed-fields.md), the undo of a remove. [ADR 0299](../../adr/0299-feed-moves-and-retirement.md), the delete from the file host. [ADR 0374](../../adr/0374-interface-components.md), the word "release".
- Source: [UI findings](../../reviews/2026-11-23-ui-findings.md), finding 1.
- Bar: opposite choice by mistake. Without this record, an agent keeps the label of ADR 0234 item 1 and the general confirmation text for a feed that has no file.

## Context

The operator added a new release and did not write it. Then the operator tried to remove it from its page (finding 1):

- The page shows **Delete from File Host…** when the feed has a file host. A new feed gets its file host when the user adds it, so the button shows before a file exists. Its sheets give steps for a file that is not there.
- The confirmation of **Remove from Collection** says "The feed file on its file host does not change." A feed with no written version has no file on the file host. Thus this text does not apply.
- The API gives `draft_state` "new" for a feed that has a draft and no written version.

## Decision

1. A feed is "never written" when its `draft_state` is "new". The UI reads this value from the API and adds no feed rule ([ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md)).
2. A feed that was never written does not show **Delete from File Host…**.
3. For a feed that was never written, the remove action has the label **Discard the {Type}…** on the page, in **Feed facts** and in Review. The type word is:
   - "Release" for a feed with the medium `music`.
   - "Playlist" for a feed with the medium `musicL`.
   - The type label of the feed for a publisher feed, for example "Artist", "Label" or "Publisher".
   - "Feed" for each other feed.
4. The action does not change. It removes the feed from the collection, and **Undo** stays (ADR 0227).
5. The confirmation of the discard has these texts:
   - Title: "Discard “{title}”?"
   - Text: "Studio has not written this {type}. Nothing on the file host changes."
   - Button: **Discard the {Type}**, with the destructive role.
6. A feed with a written version keeps **Remove from Collection**, its confirmation and **Delete from File Host…**, as before.
7. When the first write of the feed is done, `draft_state` is no longer "new". The page then shows the actions of item 6.

## Alternatives Considered

- Keep **Remove from Collection** and change only the confirmation text. Not chosen: "Remove" does not tell the user that the release is lost.
- Show **Delete from File Host…** and refuse it in its sheet. Not chosen: the button offers an action that cannot occur.

## Consequences

- The user sees "Discard" only for a feed that has no file on a file host.
- The words of Review and of the page agree for a release that was never written.

## How This Decision Is Checked

- Mechanical: a Node test of the label function gives **Discard the Release…** for `draft_state` "new" with the medium `music`. It gives **Remove from Collection** for each other state.
- Mechanical: a Node test of the confirmation texts gives the title, the text and the button of item 5.
- Mechanical: a Node test gives no **Delete from File Host…** for a feed with `draft_state` "new".
- Visual: a screenshot walk shows the page and Review of a new release that was never written.
