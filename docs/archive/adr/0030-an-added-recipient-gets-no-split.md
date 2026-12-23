> Archived: superseded by [ADR 0207](../../adr/0207-recipients-change-sets-and-wallets.md) on 2026-12-22. Item 7 restates items 1 and 2, with the change of ADR 0289. ADR 0223 item 4 restates the share bar.

# ADR 0030: An Added Recipient Gets No Split

- Status: Superseded by ADR 0207
- Date: 2026-10-23
- Owner: operator
- Changed by: [ADR 0091](0091-a-change-set-edits-one-recipient-in-many-feeds.md), A Change Set Edits One Recipient In Many Feeds.
- Changed by: [ADR 0289](../../adr/0289-the-only-recipient-of-a-block-starts-with-the-split-100.md), The Only Recipient Of A Block Starts With The Split 100. It changes item 1 for an add that leaves a block with one recipient.
- Changes: [ADR 0027](0027-the-recipient-picker.md), The Recipient Picker. ADR 0027 names the changed items.

## Context

[ADR 0027](0027-the-recipient-picker.md) item 7 says that each recipient that the picker adds keeps the split of its source. Task 013 implemented this for a recipient from musicindex.

On 2026-10-23 the operator did the visual check of task 013. The operator imported a recipient from a musicindex track, and it arrived with a split of about half the shares of the track. The operator decided that an imported recipient must not keep its split. A split in a different feed is for a different set of recipients, so it is not correct in the feed of the editor.

## Decision

1. Each recipient that the picker adds gets an empty split, from the recipients of the user and from musicindex. The user gives each new recipient its split.
2. A recipient from musicindex keeps its fee mark. The mark tells the user what type of recipient it is.
3. This ADR changes ADR 0027 item 7 only. The other items of ADR 0027 do not change.

## Alternatives Considered

- Keep the split of the source, as ADR 0027 item 7 said. Rejected by the operator: the split of a different feed is not correct here.
- Remove the fee mark also. Not chosen: with an empty split, the user must examine the recipient, and the fee mark helps the user to give it a correct split.

## Consequences

- After an add, the share bar of the list shows the new recipients with no part until the user gives them a split.
- ADR 0027 has a note that names this ADR.

## Invariants

- The picker adds each recipient with an empty split.
