# Agent Checks Of Tasks 308 And 310 On 2026-12-11

This review records the agent checks of two open human checks, and one try that gave no result. It makes no rule. The [operator human checks](../runbooks/operator-human-checks.md) give the steps that stay open.

## Method

- The agent used a build of `a58df1f` with the local API and the UI in headless Chromium.
- The file hosts, the relay and the signer were test programs on the computer. The data was test data.

## Results

| Check | Result | Evidence |
| --- | --- | --- |
| Task 308: a locked vault and **Save** on a file host | Passed in the desktop shell | The agent locked the vault after the page opened, changed the public address of an S3 host and selected **Save**. The API gave 423, and the sheet "Unlock Studio" opened. After **Unlock**, the new address was saved. |
| Task 310: a change set with feeds on a Blossom host | Passed | With no signer, "Write 2 Feeds" was off and **Connect a Signer** showed. After the connection with a NIP-46 test signer, the button was on. The write put the two feeds on the host, and the signer signed two events. |
| Task 310: a change set with feeds on a relay host | Not complete | The signer connected and signed, and the files arrived on the host. Studio then refused the write, because the test has no gateway that gives the feed at its public address. |
| Server items 6 to 9, in Safari on an iOS simulator | No result | See "The Try With The iOS Simulator". |

## Limits

- The check of task 308 used the desktop shell. The server shell refuses a file host on the computer ([ADR 0057](../archive/adr/0057-the-private-network-guard-of-the-server.md)), so a local test host cannot operate there. The two shells use the same UI code and the same API error for a locked vault.
- The write to a relay host stays open for the operator, with a real gateway.

## The Try With The iOS Simulator

Safari in the simulator could not connect to the test server. The result was the same in each of these three conditions:

- The server ran in the sandbox of the agent.
- The operator started the server with `!` in the agent session.
- The operator started the server in their own terminal. The server operated during the try.

The cause is not proved. Server items 6 to 9 stay open for the iPhone. They passed in WebKitGTK on 2026-12-06 ([agent checks of 2026-12-06](2026-12-06-agent-webkit-checks.md)).

## Finding

The checks found finding 156 in [the UI findings](2026-11-23-ui-findings.md). The agent corrected it on the same day.
