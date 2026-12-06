# Studio v1 Task 303: A Closed Node

Decision: [ADR 0322](../adr/0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) items 23 to 25. UI finding 134 of the [UI findings](../reviews/2026-11-23-ui-findings.md).

Status: done.

## Work

### The Core (ADR 0322 item 23)

1. `crates/core/src/keysend.rs`, `SHARED_NODES` (line 421): each entry gets a state. Add `pub enum NodeState { Open, Closed }` and a struct `SharedNode { key: &'static str, domain: &'static str, state: NodeState }`. Change `SHARED_NODES` to `&[SharedNode]`. The fountain.fm node is `Open`. The getalby.com node `030a58b8653d32b99200a2334cfe913e51dc7d155aa0116c176657a4f1722677a3` is `Closed`. The doc comment of the getalby.com entry cites ADR 0322 item 23 and the statement of the operator on 2026-12-06.
2. Add `#[must_use] pub fn node_closed(pubkey: &str) -> bool`. It compares the key in lowercase with no spaces at the two ends, as `provider_of` does. Update `provider_of` for the new table type. Its result does not change.

### The API (ADR 0322 items 24 and 25)

3. `crates/api/src/routes.rs`:
   - `list_recipients` (the member JSON at line 9624): add `"node_closed": bool` next to `"provider"`. It is `true` only for a member with `recipient_type` `node` and a closed node.
   - `name_providers` (line 10216): set `route["node_closed"]` in the same way.
   - `lnaddress_suggestions` (line 10031): the answer gives `node_closed` for the wallet key, also in the early answer with no suggestions.

### The UI (ADR 0322 items 24 and 25)

4. `crates/api/ui/people.js`: add `export function closedNodeWarning(member)`. It gives `null` when `member.node_closed` is not `true`. Else it gives "This {provider} node is no longer available. Payments to it do not arrive. The artist needs a new wallet to get payments." `{provider}` is `member.provider`. With no provider, use "This node is no longer available. …" with the same two sentences after it.
5. `walletGroups` (people.js line 774) copies `node_closed` into each member, as it copies `provider`.
6. `crates/api/ui/recipients.js`, `recipientRow` (line 288): add the field `warning`. It is the warning of the first member with a closed node, else `null`.
7. Show the warning in these places. Use one `<div class="notice warning" role="status">` with the warning icon in `<strong>`, as the other `.notice.warning` blocks do (`styles.css` line 536). The warning stays. It has no close button (musicindex ADR 0026 R-NOTICE-1).
   - The row of a payee in "Payees with no person" (`crates/api/ui/peoplepages.js` line 265): one line below the address lines. The row keeps its height rules. On a row, use the warning color on the text line, not a full notice block, if a block does not fit the row. Select the form that the other warning rows of the app use.
   - The person page (`PersonPage`, line 928), below the address line of each wallet with a closed node (near line 1225).
   - The wallet page (`WalletPage`, line 1897): at the top of the page content.
   - The sheet of Use the LNURL Address (`WalletSheet`, line 1790, and `WalletForm`): at the top of the sheet, the warning, then the line "Use **Change Address** with the new address of the artist." The address line keeps the form of `memberLine` (ADR 0278 item 83).

### Tests And Records

8. Each failure message names ADR 0322 and its item, and gives the fix.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Shared node table | extend | crates/core/src/keysend.rs | `SHARED_NODES` gets a state, and `node_closed` reads it. |
| Recipient routes | extend | crates/api/src/routes.rs | `list_recipients`, `name_providers` and `lnaddress_suggestions` give `node_closed` next to `provider`. |
| Address line model | extend | crates/api/ui/people.js | `closedNodeWarning` goes next to `memberLine`. `walletGroups` copies the flag. |
| Recipient row model | extend | crates/api/ui/recipients.js | `recipientRow` gives `warning`. |
| Warning notice style | reuse | crates/api/ui/styles.css | `.notice.warning` exists. |
| People pages | extend | crates/api/ui/peoplepages.js | The payee row, `PersonPage`, `WalletPage` and `WalletSheet` show the warning. |

## Acceptance Criteria

Mechanical:

1. Core test in `keysend.rs`: `node_closed` is `true` for the getalby.com key, also in capital letters and with spaces at the two ends. It is `false` for the fountain.fm key and for a key that is not in the table. `provider_of_names_a_node_by_table_or_by_lookups` still passes.
2. API test in `crates/api/src/tests.rs`: `GET /recipients` gives `node_closed: true` for a node member with the getalby.com key, and `false` for a different node.
3. Node tests: `closedNodeWarning` gives the full text of item 4 with "getalby.com", and `null` for an open node. `walletGroups` copies `node_closed`. `recipientRow` gives `warning` for a wallet on the closed node and `null` for other wallets.
4. `cargo test -p studio-core -p studio-api`, the Node tests and `tools/gate.sh` pass.

Visual, by the main session with a screenshot walk:

1. A payee row of a wallet on the closed node, the person page and the wallet page, at 1280 px and at 390 px, in Light and in Dark. The warning has the warning color and does not go past the edge of the page.
2. The sheet of Use the LNURL Address on that wallet shows the warning and the line about **Change Address**.

## Report

Report the changed files, the new test names and the test counts. Do not commit. The main session reads the diff, runs the checks and commits.

## Result

- Sol built the task. The gate passed. The Astra review found no defect.
- The main session read the diff and examined the 16 screenshots of Sol. In the payee row, the icon touched the text. The row line now has the flex layout of `check-error`, with a gap of 6 px. The main session did the payee, wallet and sheet walk again at 1280 px and 390 px, in Light and in Dark. The edge check gives no finding.
