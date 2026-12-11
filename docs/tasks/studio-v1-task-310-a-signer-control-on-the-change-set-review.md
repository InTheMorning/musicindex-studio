# Studio v1 Task 310: A Signer Control On The Change Set Review

Decision: no new rule. This task corrects finding 137 of the [UI findings](../reviews/2026-11-23-ui-findings.md). The Review of a change set can say "Connect a signer first", but it has no signer control. Operator choice (2026-12-07): drawing A. The change set Review shows **Connect a Signer** before the write, as the Review of one feed does. **Write** stays off until a signer is connected.

Status: done. ChatGPT (`gpt-6.1-sol -e medium`) made the change. The check with a Blossom host passed on 2026-12-11 with a test signer ([agent checks](../reviews/2026-12-11-agent-checks-of-tasks-308-and-310.md)). The operator check with a relay host is open.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Signer choice | reuse | crates/api/ui/signing.js | `signerChoice` gives `connect`, `differs`, `loading` or a ready signer for a list of events. |
| Events to sign | reuse | crates/api/ui/signing.js | `eventsToSign` gives the events of one diff. |
| Signer connect form | reuse | crates/api/ui/signer.js | `SignerConnect` connects a NIP-07 or NIP-46 signer. |
| Signer row of the one-feed Review | extend | crates/api/ui/editor.js | Move the decision (`needsSigner`, the button label) into a function that both Review pages use. |
| Change set Review | extend | crates/api/ui/app.js | `ChangeSetPage` shows the row and turns off **Write**. |

## Changes

1. In `crates/api/ui/signing.js`, add a function `signerNeed({ hasNip07, remote, events })`. It gives `{ needed, label }`. `needed` is true for the kinds `connect`, `differs` and `loading`. `label` is "Connect a Different Signer" for `differs`, and "Connect a Signer" for the other kinds. Make the one-feed Review in `crates/api/ui/editor.js` (near `needsSigner`, about line 2243, and the button at about line 2685) use this function. Do not change its behavior.
2. In `ChangeSetPage` in `crates/api/ui/app.js`, collect the events to sign of each changed feed that is not written: `eventsToSign` on each loaded diff in `diffs`. The page already loads the diff of each writable feed. If a diff is not loaded, the page cannot know the need yet: then `Write` stays as it is now.
3. Load the NIP-46 signer state as the one-feed Review does (`api('/signer')`, only when `window.nostr` is not there). Read it again after a connect.
4. When `signerNeed(...).needed` is true and the kind is not `loading`, show below the Feeds section, before the address hint:
   - the hint `signSummary(count)` with the count of feeds that have events to sign,
   - the error text `signErrorText('signer_key_differs')` for the kind `differs`, as the one-feed Review shows it,
   - one action button with the label of item 1. It opens `SignerConnect` in place of the button. Cancel closes it.
5. Turn off the **Write** button of the `controls` toolbar while `needed` is true.
6. After **Write**, the code in `writeChangeSetFeed` stays as it is.

## Constraints

- Write comments and UI texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Reuse the CSS classes of the one-feed Review (`hint`, `notice error`, `actions`, `button action`). Do not add CSS.
- Check the UI files with the method of a `.mjs` copy: `node --check` does not find template errors in `crates/api/ui/*.js`.
- The agent does not commit and does not stage.

## Acceptance Criteria

Mechanical:

- A UI test in `crates/api/ui-tests/` for `signerNeed`: the four kinds give the correct `needed` and `label`.
- A UI test for the function that collects the events to sign of a change set: a written feed and a feed with no diff give no events.
- `tools/node --test crates/api/ui-tests/*.test.*` passes.
- `cargo test -p studio-api` passes.

Visual, by the main session with the screenshot harness:

- With no signer, a change set Review with a feed on a Blossom or relay host shows the hint, the button **Connect a Signer**, and a **Write** button that is off.
- After the connect, the button goes away and **Write** is on.
- A change set Review that has no event to sign shows no signer row.

## Report

The changed files, the tests and their output, and `git status --short`.

## Implementation checks

- The two Review pages use `signerNeed` for the signer control and its label.
- `changeSetEventsToSign` collects events from loaded diffs and excludes written feeds. The main session changed it to give only the events: `signSummary` counts events, not feeds, and the count of feeds had no other user.
- The change set Review uses `SignerConnect` and reads the signer state after the connection.
- `writeChangeSetFeed` has no change. No feed rule was added to the UI (ADR 0065).
- The component search found the required signer components in the paths above.
  No matching JavaScript signer component was found in `../musicindex-lib`.
- The UI tests passed: 1,262 tests, zero failures.
- `cargo test -p studio-api` passed: 589 unit tests and one integration test, zero failures.
- The changed UI modules passed syntax checks as `.mjs` copies.
- The screenshot harness checked the Review with simulated API answers.
  With no signer, the control shows and **Write** is off.
  After the connection, the control disappears and **Write** is on.
  With no signing events, no signer control shows.
  The `$edges()` checks found no defects.
  The isolated harness reported HTTP 404 responses for startup resources that it did not serve.
- Test files and screenshots are in `.studio-dev/task310/`.

Visual, by the operator with a real signer:

- On a change set Review with a feed on a Blossom or relay host and no connected signer, **Connect a Signer** connects the signer, and **Write** then writes each feed.
