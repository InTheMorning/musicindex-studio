> Archived: superseded by [ADR 0388](../../adr/0388-feed-check.md) on 2026-12-23. ADR 0388 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0316: The Feed Check Reads At Page Open, And Show Needs A Row

- Status: Superseded by ADR 0388
- Date: 2026-12-05
- Owner: operator
- Accepted: 2026-12-05 by the operator. The operator asked to hide **Show** when the sheet has nothing to show (finding 120 of the [UI findings](../../reviews/2026-11-23-ui-findings.md)). In the questionnaire, the operator selected "Read at page open".
- Technical choices: items 3 and 5 are choices of the main session. The operator can change each of them.
- Changes: [ADR 0302](0302-feed-check.md) items 18, 24, 70 and 72. The reads run when the page opens, and the row has **Show** only when the sheet has a row.
- Uses: [ADR 0370](../../adr/0370-changes-from-outside-and-merges.md) for the rule that Studio shows no information that the person cannot act on.
- Bar: opposite choice by mistake. Without this record, an agent keeps **Show** on each condition of ADR 0326 item 70.

## Context

ADR 0326 item 70 gives the row "Feed check" the button **Show** in each condition after the first answer. With no finding, the sheet says only "Studio found no problem in this feed." The reads of the addresses and of Music Index run only when the sheet opens (items 18, 24 and 72). Thus a row with no button would never run them.

## Decision

1. On each page with the row "Feed check", the reads of ADR 0326 items 18 and 24 run one time when the page opens. They start after the first answer of the local check. **Check Again** in the sheet runs them again. A save of the draft gives the local findings again, as before, and does not run the reads again.
2. While the reads run, the row shows the mark "–" and the text "Checking…", with no button.
3. After the reads, the row has these conditions:
    - With no finding and no address that a read did not reach: the mark "✓" and the text "No problem". The row has no button.
    - With one finding or more: the mark "×" and the text "1 finding" or "{n} findings". The row has the button **Show**.
    - With no finding, and one address or more that a read did not reach: the mark "–" and the text "1 address not read" or "{n} addresses not read". The row has the button **Show**.
    - When the check fails: the mark "–" and the text "Not checked". The row has the button **Show**, and the sheet shows the error and **Check Again**.
4. ADR 0326 item 71 does not change: the row has the same height with and without a button.
5. The line of the index (ADR 0326 item 34) does not give a button. It shows in the sheet when the sheet opens for a different row.
6. This applies to the row of a release (ADR 0326 item 51) and to the row of each other feed page (ADR 0326 item 69).

## Durable And Situational Rules

Each rule of this record is situational. It gives the present design of the row "Feed check".

## Mechanical Guards

- A Node test of `feedCheckRow`: no button with no finding and no address that was not read. **Show** for a finding, for an address that was not read and for a failed check. The text of item 3.
- A Node test: the feed check hook runs the reads one time for each feed ID when the page opens.

## Visual Checks

- The main session: an artist page with no finding shows "Feed check · No problem" with no button, in Dark and in Light, at 390 px and at 1280 px.

## Alternatives Considered

### Only the local check

The page then sends no request. But "No problem" does not cover an address that does not answer or a copy on Music Index. The operator did not select it.

### A small button "Check Again" on the row

It is still a button that the person must press. The operator did not select it.
