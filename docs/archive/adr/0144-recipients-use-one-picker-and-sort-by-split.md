> Archived: superseded by [ADR 0377](../../adr/0377-recipients-wallets-and-splits.md) on 2026-12-23. ADR 0377 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0144: Recipients Use One Picker And Sort By Split

- Status: Superseded by ADR 0377
- Date: 2026-11-06
- Owner: operator
- Accepted: 2026-11-06 by the operator, through the questionnaire and from the mockup in `.studio-dev/mockup-recipients/`. The operator asked that the rows sort by split, in the feed also, and that a row copies from musicindex.
- Changes: [ADR 0027](0027-the-recipient-picker.md) item 7 and [ADR 0099](0099-the-people-destination-and-the-page-of-a-person.md) item 19: only the search of musicindex selects many recipients, and a row of the user fills the form.
- Changes: [ADR 0137](0137-the-people-list-fills-nostr-keys-and-open-entries.md) items 4 and 6 for a recipient.
- Changed by: [ADR 0374](../../adr/0374-interface-components.md), on 2026-12-23. It restates the change of the archived [ADR 0145](0145-each-sheet-that-adds-a-value-has-one-layout.md), Each Sheet That Adds A Value Has One Layout.
- Changed by: [ADR 0223](0223-a-split-in-shares-or-percent-a-release-search-and-one-tap-on-a-phone.md) items 1 to 4, on 2026-11-19. Item 1: the split has the label "Split" and the menu "Shares" or "Percent".
- Changed: 2026-11-15 by the operator, through musicindex ADR 0075 (musicindex `bf58554`). Item 1 has the check box "Fee", one split label and the fee line.
- Changed: 2026-11-15 by the operator, through musicindex ADR 0076 (musicindex `a08dc01`). Item 8 gives the address of a row the short form of R-ADDRESS-1.
- Uses: [ADR 0374](../../adr/0374-interface-components.md) and [ADR 0141](../../adr/0141-the-form-of-add-a-wallet-comes-first.md) for the layout of the sheet. [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md) items 15 and 25 for the sort at the draft save and for a block that does not change.
- Source: [findings of local use, finding 27](../../reviews/2026-11-06-local-use-findings.md)

## Context

An open recipient had three rows of buttons. "Add a recipient", "Pick from your people" and "Fill from a Person" did almost one job. The user had to move each row by hand.

## Decision

1. An open recipient holds its split, the check box "Fee", its address with "Change…", and "Remove". The split of each recipient, a fee included, has the label "Split (shares)". Below the fees, a line names each fee and says that it comes out of the payment (musicindex ADR 0075 R-VALUE-5 item 7).
2. "Add a recipient" and "Change…" open one sheet: the layout of [ADR 0374](../../adr/0374-interface-components.md). A selection of a person or a payee fills the form. The row "Copy from a Feed" opens the search with check boxes for many recipients.
3. "Add to People" shows only for a row with an address that no person holds, on an open recipient and on a payee row of the sheet.
4. The rows have no move buttons and no position menu. The screen shows the biggest split first, with each fee in its own group. The rows sort when the focus leaves the open row, so that a row does not move during the typing or before a click in that row. The share bar has the same sequence.
5. The core sorts a value block that a save changes: the biggest split first, each fee after the others, and equal splits in their sequence.
6. A value block that a save does not change keeps its sequence in the feed, so a feed can differ from the sequence on the screen until the user changes that block.
7. The field view of Review matches the recipients of a block by address, custom key and custom value. A recipient at a new place shows the changes of its values, and no row tells of the new place. The detailed view shows each moved line.
8. A row of a recipient, a fee included, shows a node address in the short form of musicindex ADR 0076 R-ADDRESS-1, in the monospace font. An LNURL address and an address with "@" show in full, and the end ellipsis cuts them when the row is too narrow. The hover text, the Copy action and the edit field give the full address. Below 760 px, the address is on a second line below the name.

## Alternatives Considered

- A sort on the screen only. Not chosen by the operator: other apps show the sequence of the file.
- A sort of each block at each save. Not chosen by the planning model: the writer changes only what the user changed (ADR 0012), so a change of a title must not move recipients.

## How This Decision Is Checked

Mechanical: `crates/core/src/pipeline.rs` examines the sort and a block that does not change. `crates/core/src/review.rs` examines a recipient at a new place. `crates/api/ui-tests/people.test.mjs` examines the sequence on the screen and the fields of the sheet.

Visual: the planning model looks at the row and the sheet at 1280 px, and at 390 px with touch, and drives an add, a change of an address and a sort.
