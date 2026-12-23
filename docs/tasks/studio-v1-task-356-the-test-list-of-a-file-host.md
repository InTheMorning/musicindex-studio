# Studio v1 Task 356: The Test List Of A File Host

Source: the operator request of 2026-12-19 for the file host tests of the next candidate.

Decisions: [ADR 0366](../adr/0366-file-hosts-and-uploads-by-hand.md) items 51 to 55. [ADR 0365](../adr/0365-file-host-connectors.md) item 26 for the S3 probe, [ADR 0365](../adr/0365-file-host-connectors.md) for the host key, [ADR 0363](../adr/0363-the-server-sign-in-and-sessions.md) for the read of a public address. In the text below, an item number with no ADR is an item of the archived ADR 0354. The item map of ADR 0366 gives the new item.

Priority: first of tasks 356 to 358. The main session reviews and commits the task.

Status: built (`b5a26e5`). The checks on a real file host are open.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| S3 provider test | extend | crates/core/src/connector/s3.rs | `test_provider` near line 229 writes, writes with conditions and deletes the probe key. Split it into steps that each give a result, and add the public read before the delete. |
| SFTP folder check | extend | crates/core/src/connector/sftp.rs | `check_root` near line 290. Add the steps write, rename, public read and delete. |
| Blossom server check | reuse | crates/core/src/connector.rs | `check_blossom_servers` near line 779 for the nsite and Blossom rows. |
| Public read | reuse | crates/core/src/web.rs | `Web::get` near line 192 has the private network guard of ADR 0057. |
| Upload check | reuse | crates/core/src/manual_upload.rs | `check_package` near line 1547 reads a public address of a written file. Use it for the public row of a `local` or `manual` host. |
| Connector check route | extend | crates/api/src/routes.rs | `connector_feeds` near line 3875 serves **Check the Connection** now. Add a route `POST /connectors/{id}/test`. The add routes call the same core function. |
| Host card | extend | crates/api/ui/app.js | `HostCard` near line 3878 and `checkHost` near line 4007. Line 4145 shows the error only for SFTP. |
| Card model | extend | crates/api/ui/hostcard.js | `hostCardModel` gives the primary button. Add the model of the test sheet here, so that a Node test can reach it. |
| Card model tests | extend | crates/api/ui-tests/hostcard.test.mjs | The existing tests of the card menu. |

## Rules

- The core gives the checks and their results. The UI shows them and adds no check (ADR 0065).
- Each probe file name starts with `.studio-probe-`. The test deletes it on each path, also after a failed step.
- A test changes no feed, no file of a feed and no record of the collection, except the date and the result of the last test.

## Work

1. In the core, add `host_test::run(connector, kind, web) -> HostTest` with one `TestRow { check, level: Pass | Warning | Fail, result, fix }` for each check of ADR 0354 item 8. The fix texts are the texts of the core, as the error texts of `errors.js` now.
2. A failed login, folder or write stops the list. The rows after it are not in the list (item 11).
3. The public row of item 9: read the probe address with `Web::get`, and compare the bytes. A host with no public address gives the Warning row.
4. Store the date and the count of fix rows of the last test of each host in the collection. Use one migration only if the `connectors` table has no field for it.
5. Route `POST /connectors/{id}/test` gives the `HostTest`. The add routes of S3, SFTP and nsite give the `HostTest` in the answer of a successful add.
6. UI: the sheet "Test of {name}" (item 6), with **Test Again**, and the fix control of item 7 (**Edit** or **Enter the Key**). The sheet opens after **Add** and from **Check the Connection**. The card shows the line of item 12 with **Show**.
7. Remove the SFTP-only error notice of `HostCard`. The sheet shows each error.

## Acceptance Criteria

Mechanical:

1. Core tests with the S3 test server of the crate: each row passes; a 404 on the public address gives the fix of item 9; a host with no public address gives the Warning; a refused key stops the list after the login row; the probe file is not on the host after each test.
2. Core tests with the SFTP test server: the same cases, and a server with no posix-rename gives a fail row.
3. A route test: `POST /connectors/{id}/test` gives the rows and stores the date of the test.
4. Node tests of the sheet model: the order of the rows, the fix control of each fail row, and the card line of item 12.
5. `tools/gate.sh` passes.

Visual (the main session, with screenshots at 1280 px and 390 px, dark and light):

1. The sheet after a failed public read shows the fail row, its fix line and **Edit**.
2. The card line after a test.

## Result, 2026-12-19

Built by ChatGPT Sol in three runs. An independent review by ChatGPT Astra found 14 points. The main session confirmed 7 and Sol corrected them. A Claude subagent corrected 5 test failures. The main session corrected the clippy findings.

Technical choices:

- The menu of an nsite host keeps the relay check of ADR 0044 under "Check the Relays". **Check the Connection** opens the test list for each type.
- The card keeps its upload button. The test is in the card menu.
- **Show** on the card is a secondary button. A link on the card had the contrast 4.36:1 in the dark theme.
- The public address read has a limit of one byte more than the probe file, because the web reader refuses a body at its limit.
- An nsite or Blossom row puts the address before an error. A refusal of the network policy keeps its own text, because it already names the address.

Not corrected, with the reason:

- Review points 1 and 2: another client must make the same random probe name during the test.
- Review point 7: it needs a proxy that gives 404 for a delete.
- Review point 8: the signer must disconnect between the key read and the add.
- Review point 11: the write check after the login catches a wrong endpoint.
- Review point 14: "1 check needs a fix" is the singular form of the ADR text.

Open: review point 9. When the vault has no SFTP login key and the server also has a new host key, the key sheet refuses the new key, and the test list cannot offer **Accept the New Key**.

Checks: `tools/gate.sh` passed (core 1088 tests, API 712 tests, Node 1404 tests). Walk screenshots at 1280 px and 390 px in dark and light: the sheet "Test of Local Host" and the card line "Tested {date}". Fit at 390 px and 761 px gave no finding, and the UI checks gave no new finding.
