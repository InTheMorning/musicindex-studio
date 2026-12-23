> Archived: superseded by [ADR 0377](../../adr/0377-recipients-wallets-and-splits.md) on 2026-12-23. ADR 0377 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0289: The Only Recipient Of A Block Starts With The Split 100

- Status: Superseded by ADR 0377
- Date: 2026-12-02
- Owner: operator
- Accepted: 2026-12-02 by the operator, in the conversation. The operator selected "Start at 100" for finding 52.
- Changes: [ADR 0030](0030-an-added-recipient-gets-no-split.md) item 1. An add that leaves a block with one recipient gives it the split 100.
- Uses: [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md), a start value is an edit aid. musicindex ADR 0075 R-VALUE-5 item 5, one recipient gets 100 %.
- Source: [UI findings](../../reviews/2026-11-23-ui-findings.md), finding 52.
- Bar: opposite choice by mistake. Without this record, an agent reads ADR 0207 item 7 and gives the only recipient an empty split.

## Context

ADR 0030 item 1 gives each added recipient an empty split. The cause is that a split from a different feed is not correct in the feed of the editor.

The walk of rc.35 added one recipient to a new release (finding 52). The row of the recipient showed the error "Give a split." and "—". The share bar showed 100.0 %, and the checklist and the feed check showed no problem. The share bar follows musicindex ADR 0075 R-VALUE-5 item 5: a block with one recipient gives it 100 %, whatever its split. Thus the screen gave two different answers about one recipient.

## Decision

1. When an add in the editor leaves a block with only one recipient, that recipient starts with the split "100". This applies to the sheet "Add a Recipient" and to the copy from a feed on Music Index.
2. Each other added recipient keeps the empty split of ADR 0207 item 7. An add to a block that has recipients, and an add of two or more recipients, give empty splits.
3. The value 100 is a start value of the editor ([ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md)). It does not come from the source feed. The user can change it, and Undo removes the add.
4. Studio does not change a split that a feed already has. A read feed with one recipient and an empty split keeps that split.

## Alternatives Considered

- Keep the empty split, and show "One recipient gets each payment." with no error for one recipient. Not selected by the operator. The feed can then have no split number.
- Keep the error, and make the share bar, the checklist and the feed check also report the empty split. Not selected by the operator. The share bar then goes against R-VALUE-5 item 5, and the core feed check must change.

## Consequences

- After the first add, the row, the share bar, the checklist and Review agree on 100 %.
- A second add gives a recipient with an empty split, and the row asks for its split, as before.
- ADR 0030 has a "Changed by" line that names this ADR.

## Invariants

- The function `startSplits` in `crates/api/ui/recipients.js` gives the split "100" only when the block was empty and the add has one recipient. A Node test examines it.
