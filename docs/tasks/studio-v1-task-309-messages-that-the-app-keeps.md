# Studio v1 Task 309: Messages That The App Keeps

Decision: no new rule. This task corrects findings 138 to 148 of the [UI findings](../reviews/2026-11-23-ui-findings.md). Each message must give the true cause and a step that the user can do at that place. Operator choice (2026-12-07): fix findings 138 to 148 now. Finding 137 waits for drawings and is not in this task.

Status: done. ChatGPT (`gpt-6.1-sol -e medium`) made the change. The main session corrected three points in the review (see the end of this file).

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Error code table of the UI | extend | crates/api/ui/errors.js | Add the new codes and correct the texts. |
| API error mapping | extend | crates/api/src/error.rs | Split codes that join two causes. |
| Connector error kinds | extend | crates/core/src/connector.rs | Add a kind for a refused permission, apart from a refused login. |
| Pipeline error kinds | extend | crates/core/src/pipeline.rs | Give a failed write check its own kind. |
| Change set causes | extend | crates/core/src/change_set.rs | Give a block with only zero splits its own cause. |
| Signer message table | extend | crates/api/ui/signing.js | Correct the text after linked writes. |
| User guide pages | extend | docs/user-guide | Correct three sentences. |

## Changes

Read the finding first for each item. Each finding names the files and the cause. Copy each existing UI string from the code with no change. Write each new UI text in ASD-STE100 style, in the voice of the other texts of `errors.js`.

1. **Finding 138.** The discover route in `crates/api/src/routes.rs` refuses a feed address that is not public. Give it a new code `feed_address_not_public` in place of `address_not_public`. Text: "Studio can read only a public address. Type the public address of the feed." Keep `address_not_public` for the file host cases.
2. **Finding 139.** Find where `WebErrorKind::TooLarge` comes from (an image larger than its limit, and a Music Index answer larger than the fixed limit). If no setting in Settings changes a limit for that case, the text must not name Settings. Give the Music Index answer its own code `index_answer_too_large` with the text "Music Index gave an answer that is too large for Studio. Try again later." Keep the image case correct for images.
3. **Finding 141.** Add `ConnectorErrorKind::PermissionDenied`, "The host refused the operation on this path, after a correct login." Map SFTP `FX_PERMISSION_DENIED` in `crates/core/src/connector/sftp_wire.rs` to it. Map it in `crates/api/src/error.rs` to 502 `host_permission_denied`. Text: "The file host refused to let Studio change this folder. Give the login write permission on the folder, or select a different folder." Show this text also in the SFTP add form in `crates/api/ui/app.js`, where `host_unauthorized` shows "The server refused the login." Add `PermissionDenied` to each other `match` on `ConnectorErrorKind` (pipeline, inventory, NIP-46 and the others) with the behavior of `Unauthorized`, and give the list in the report. Do not change other connectors.
4. **Finding 142.** The write check in `crates/core/src/pipeline.rs` (a file that is not on its host, or that has a different size) must not give `NotReachable`. Add `PipelineErrorKind::NotVerified` and map it to 502 `write_not_verified`. Text: "Studio wrote the files, but the file host does not show them as Studio wrote them. Try again. If this occurs again, examine the files on the file host." Keep `NotReachable` for an address that Studio cannot read.
5. **Finding 143.** Split `DownloadErrorKind::NoSpace` from `TooLarge` in `crates/api/src/error.rs`. `TooLarge` keeps `download_limit` and its text names the setting "Largest download, in MB". `NoSpace` gets `download_no_space` with the text "There is not enough free disk space for this download. Make space free, or change "Free space to keep, in MB" in Settings." Copy the two setting names from `crates/api/ui/app.js`.
6. **Finding 144.** In `crates/core/src/change_set.rs`, the cause of a block whose split sum is 0 and that has recipients that are not fees becomes `Cause::SplitsZero`. A block with only fees keeps `OnlyFees`. Give the UI text in `crates/api/ui/recipients.js`: "Each split of the value block is 0." Add a core test for each of the two causes.
7. **Finding 145.** `WebErrorKind::Status` (an HTTP error answer) gets the code `service_error` with the text "The other server gave an error. Try again later." Keep `network` for a connection that failed. In the `network` and `not_reachable` texts, do not say "this computer", because on a server the request comes from the server. Text: "Check the internet connection, then try again."
8. **Finding 146.** When the signer refuses after one or more linked feeds are written, the message names them. Text: "Your signer did not sign. Studio did not write this feed. Studio wrote: {titles}." Keep "Your signer did not sign. Studio wrote nothing." when no feed is written. Find where `writeInOrder` in `crates/api/ui/writeresult.js` gives its result to the error of `crates/api/ui/editor.js`.
9. **Finding 140.** In `docs/user-guide/review-and-write.md`, section "Write to the file host", add one sentence after step 1: "For a file host of the kind **Upload by hand**, the button is **Upload by Hand…**. See [Upload by hand](../user-guide/hosts.md#upload-by-hand)."
10. **Finding 147.** In `docs/user-guide/review-and-write.md`, replace "The diff shows only that one change." with "The diff shows the change with the other changes of the draft."
11. **Finding 148.** In `docs/user-guide/first-steps.md`, the label page shows the two rows of `FIRST_STEPS.label` in `crates/api/ui/welcome.js`. Copy the titles from the code.

## Constraints

- Write comments and texts in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow `~/.agents/skills/rust-dev` for Rust.
- Do not change the UI layout. Finding 137 is not in this task.
- If a finding is not true in the code, do not change it. Give the evidence in the report.
- The agent does not commit and does not stage.

## Acceptance Criteria

Mechanical:

- For each new code, `crates/api/ui/errors.js` (or the owning text table) has a text, and a UI test in `crates/api/ui-tests/` gives the code to the text function and asserts the text.
- For each new mapping, a unit test in `crates/api/src/error.rs` or the owning crate asserts the status and the code.
- Core tests: `PermissionDenied` from SFTP `FX_PERMISSION_DENIED`, `NotVerified` from the write check, `SplitsZero` and `OnlyFees`.
- `cargo test -p studio-core` and `cargo test -p studio-api` pass.
- `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --all -- --check` pass.
- `tools/node --test crates/api/ui-tests/*.test.*` passes. It includes the link test.
- `grep -rn "this computer, then try again" crates/api/ui/errors.js` gives no line.

Visual: none. The texts show in existing notices.

## Report

For each finding: the changed files, the new code and text, the test that covers it, or the evidence that the finding is not true. Then the list of `match` statements of item 3, and `git status --short`.


### Implementation report

The implementation extends each component in the base components table.
It also extends `crates/core/src/web.rs` and `crates/core/src/musicindex.rs` to keep the cause of a large Music Index answer.
No new component was required.
The search covered the table paths, `crates/api/ui-tests`, `crates/core/tests` and `../musicindex-lib`.
The existing Studio error types and message tables own these cases.

#### Finding 138

Files: `crates/api/src/routes.rs`, `crates/api/src/tests.rs`, `crates/api/ui/errors.js` and `crates/api/ui-tests/errors.test.mjs`.

Earlier text: "Give this file host a public address in File hosts."
The discover route gives 422 `feed_address_not_public`.
The new text is "Studio can read only a public address. Type the public address of the feed."
The file host code `address_not_public` keeps its text.

The API test `with_the_policy_public_a_feed_and_a_media_address_on_loopback_give_422` checks the new code and status.
The UI test "each separated error gives its cause and its next step" checks the text.

#### Finding 139

Files: `crates/core/src/web.rs`, `crates/core/src/musicindex.rs`, `crates/api/src/error.rs`, `crates/api/ui/errors.js` and `crates/api/ui-tests/errors.test.mjs`.

Earlier text: "The file is too large. Use a smaller file, or change the limit in Settings."
The Music Index limit is `MAX_RESPONSE_BYTES`, which is 4 MiB.
The image limit is `MAX_IMAGE_BYTES`, which is 10 MiB.
Neither limit has a setting in Settings.
Each Music Index request maps `TooLarge` to `IndexAnswerTooLarge` at its boundary.
The API gives 502 `index_answer_too_large`.
The text is "Music Index gave an answer that is too large for Studio. Try again later."
The image keeps 422 `too_large`. The main session changed its text to "The file is too large. Use a smaller file.", because a file upload over 2 GiB also gives `too_large`.

The API test `web_errors_keep_their_causes` requests large answers from a loopback server.
It checks each code and status.
The UI test "each separated error gives its cause and its next step" checks each text.

#### Finding 140

File: `docs/user-guide/review-and-write.md`.

The guide keeps step 1, "Select **Write to the File Host**."
It adds "For a file host of the kind **Upload by hand**, the button is **Upload by Hand…**."
The next sentence links to `hosts.md#upload-by-hand`.
The document link check covers the guide link.

#### Finding 141

Files: `crates/core/src/connector.rs`, `crates/core/src/connector/sftp_wire.rs`, `crates/core/src/pipeline.rs`, `crates/core/src/inventory.rs`, `crates/core/src/nip46.rs`, `crates/api/src/error.rs`, `crates/api/ui/errors.js`, `crates/api/ui/app.js` and `crates/api/ui-tests/errors.test.mjs`.

Earlier SFTP form text: "The server refused the login."
Earlier general text: "The file host refused the login. Check the login of the file host in File hosts."
SFTP `FX_PERMISSION_DENIED` gives `ConnectorErrorKind::PermissionDenied`.
The API gives 502 `host_permission_denied`.
The general notice and the SFTP add form use the same new text:

> The file host refused to let Studio change this folder. Give the login write permission on the folder, or select a different folder.

Other connectors keep their error behavior.
The core test `maps_the_status_codes` checks the SFTP mapping.
The API test `permission_denied_has_its_own_code` checks the code and status.
The UI tests check the full text and the SFTP form.

#### Finding 142

Files: `crates/core/src/pipeline.rs`, `crates/core/tests/pipeline.rs`, `crates/api/src/error.rs`, `crates/api/ui/errors.js` and `crates/api/ui-tests/errors.test.mjs`.

Earlier text: "Check the internet connection of this computer, then try again."
A missing written file or a different size gives `PipelineErrorKind::NotVerified`.
The API maps it to 502 `write_not_verified`.
The text is:

> Studio wrote the files, but the file host does not show them as Studio wrote them. Try again. If this occurs again, examine the files on the file host.

An address that Studio cannot read keeps `NotReachable` and `not_reachable`.
If the two causes occur, the error gives `NotVerified` and keeps all failure details.
The core tests check missing files, different sizes, failed addresses and deletion prevention.
The API test `write_verification_and_reachability_have_separate_codes` checks each mapping.
The UI test checks each text.

#### Finding 143

Files: `crates/api/src/error.rs`, `crates/api/ui/errors.js` and `crates/api/ui-tests/errors.test.mjs`.

Earlier shared text: "The file is too large. Use a smaller file, or change the limit in Settings."
`TooLarge` keeps 422 `download_limit`.
Its text is 'The file is too large. Use a smaller file, or change "Largest download, in MB" in Settings.'
`NoSpace` gives 422 `download_no_space`.
Its text is 'There is not enough free disk space for this download. Make space free, or change "Free space to keep, in MB" in Settings.'
The two setting names come from `crates/api/ui/app.js`.

The API test `download_limits_have_separate_codes` gets each error from `download::check_limits`.
It checks each code and status.
The UI test checks each text.

#### Finding 144

Files: `crates/core/src/change_set.rs`, `crates/api/ui/recipients.js` and `crates/api/ui-tests/recipients.test.mjs`.

Earlier text: "Each split of the value block is a fee."
A zero total with non-fee recipients gives `Cause::SplitsZero`, serialized as `splits_zero`.
Its text is "Each split of the value block is 0."
A block with only fees keeps `OnlyFees` and its earlier text.
The same distinction applies when removal leaves non-fee recipients with a zero total.

The core tests `zero_non_fee_splits_give_splits_zero` and `a_block_with_only_fees_gives_only_fees` check the causes.
They also check that the refused operation keeps the feed unchanged.
The UI test "zero splits have their own cause text" checks each text.

#### Finding 145

Files: `crates/api/src/error.rs`, `crates/api/src/tests.rs`, `crates/api/ui/errors.js` and `crates/api/ui-tests/errors.test.mjs`.

Earlier text: "Check the internet connection of this computer, then try again."
`WebErrorKind::Status` gives 502 `service_error`.
Its text is "The other server gave an error. Try again later."
Connection failures keep `network`.
The `network` and `not_reachable` text is "Check the internet connection, then try again."

The API test `web_errors_keep_their_causes` checks an HTTP 503 answer and a failed connection.
The UI test checks all three texts.
The media route test also checks that HTTP 404 gives `service_error`.

#### Finding 146

Files: `crates/api/ui/writeresult.js`, `crates/api/ui/signing.js`, `crates/api/ui/editor.js` and `crates/api/ui-tests/writeresult.test.mjs`.

Earlier text: "Your signer did not sign. Studio wrote nothing."
`writeInOrder` adds `writtenFeeds` to an error, with each completed write in sequence.
The editor passes these feeds to `signErrorText` for the primary feed and each linked feed.
After a completed write, `signer_refused` gives "Your signer did not sign. Studio did not write this feed. Studio wrote: {titles}."
With no completed write, it keeps the earlier text.

The UI test "a signer refusal names each feed already written" checks refusal at each position.
It covers linked writes before the primary feed, the primary feed, and linked writes after it.

#### Finding 147

File: `docs/user-guide/review-and-write.md`.

Earlier text: "The diff shows only that one change."
The new text is "The diff shows the change with the other changes of the draft."
Review continues to use the full draft diff.
This is a guide correction and changes no code.

#### Finding 148

File: `docs/user-guide/first-steps.md`.

Earlier text: "The page of your label page shows three rows: **Add an artist**, **Add a release** and **Find an artist that is online**."
The new text is "Your label page shows two rows: **Add an artist** and **Add a release**."
The two row titles come from `FIRST_STEPS.label` in `crates/api/ui/welcome.js`.
This is a guide correction and changes no code.

#### Connector permission matches

Each conversion handles `Unauthorized` and `PermissionDenied` together, with a separate API mapping:

| Match | Behavior for `PermissionDenied` |
| --- | --- |
| `crates/core/src/pipeline.rs`, `From<ConnectorError>` | `PipelineErrorKind::Connector`, as for `Unauthorized` |
| `crates/core/src/inventory.rs`, `From<ConnectorError>` | `InventoryErrorKind::Connector`, as for `Unauthorized` |
| `crates/core/src/nip46.rs`, `From<ConnectorError>` | `Nip46Error::Unavailable`, as for `Unauthorized` |
| `crates/api/src/error.rs`, `From<ConnectorError>` | 502 `host_permission_denied` |

The search found no other `match` on `ConnectorErrorKind`.
The SFTP wire status match maps the protocol status to the new kind.

#### Checks

The following checks passed:

- `cargo test -p studio-core`
- `cargo test -p studio-api`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo fmt --all -- --check`
- `tools/node --test crates/api/ui-tests/*.test.*`: 1,260 tests passed, with the guide link tests.
- `tools/node --check crates/api/ui/editor.js`
- The ADR link guard, with `--bar-from 0214`.
- `python3 tools/check-doc-links.py .`: no broken link in 931 files.
- The base components guard for this task.
- `git diff --check`

The search for "this computer, then try again" in `crates/api/ui/errors.js` gives no line.
The shared STE checker ran on the changed documents and message tables.
It reports existing prose, technical names, and required message texts.
The required texts and recorded quotations stay unchanged.
No staging or commit occurred.

The task had a broken relative link to `hosts.md` in item 9.
That link now names `../user-guide/hosts.md#upload-by-hand`.
No document or folder was created or moved.

The files `docs/README.md`, `docs/reviews/2026-11-23-ui-findings.md` and task 310 contain other workspace changes.
This task did not edit those files.

#### Workspace status

Output of `git status --short` after the implementation:


```text
 M crates/api/src/error.rs
 M crates/api/src/routes.rs
 M crates/api/src/tests.rs
 M crates/api/ui-tests/errors.test.mjs
 M crates/api/ui-tests/recipients.test.mjs
 M crates/api/ui-tests/writeresult.test.mjs
 M crates/api/ui/app.js
 M crates/api/ui/editor.js
 M crates/api/ui/errors.js
 M crates/api/ui/recipients.js
 M crates/api/ui/signing.js
 M crates/api/ui/writeresult.js
 M crates/core/src/change_set.rs
 M crates/core/src/connector.rs
 M crates/core/src/connector/sftp_wire.rs
 M crates/core/src/inventory.rs
 M crates/core/src/musicindex.rs
 M crates/core/src/nip46.rs
 M crates/core/src/pipeline.rs
 M crates/core/src/web.rs
 M crates/core/tests/pipeline.rs
 M docs/README.md
 M docs/reviews/2026-11-23-ui-findings.md
 M docs/user-guide/first-steps.md
 M docs/user-guide/review-and-write.md
?? docs/tasks/studio-v1-task-309-messages-that-the-app-keeps.md
?? docs/tasks/studio-v1-task-310-a-signer-control-on-the-change-set-review.md
```

### Corrections in the main session review

- `too_large` also comes from `crates/api/src/uploads.rs` (a file upload over 2 GiB). The text is now "The file is too large. Use a smaller file." It names no setting.
- A signer refusal on a linked page named "this feed", but the feed of the Review is written then. `signErrorText` now takes the title of the feed that was not written, and the page branch of `crates/api/ui/editor.js` gives `pageFailure.pageTitle`. The test in `crates/api/ui-tests/writeresult.test.mjs` checks this text.
- The arms `Unauthorized | PermissionDenied` in `inventory.rs`, `nip46.rs` and `pipeline.rs` gave the same result as the `_` arm. They are removed.
