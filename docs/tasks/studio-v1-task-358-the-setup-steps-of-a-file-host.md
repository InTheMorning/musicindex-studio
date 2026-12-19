# Studio v1 Task 358: The Setup Steps Of A File Host

Source: the operator request of 2026-12-19 for the file host tests of the next candidate.

Decisions: [ADR 0354](../adr/0354-a-file-host-has-setup-steps-a-test-list-and-a-full-backup.md) items 1 to 5, and its Open item for Amazon S3 and Backblaze B2. [ADR 0045](../adr/0045-phase-9-crates-test-servers-and-host-forms.md) for the forms.

Priority: after task 357. Part a (the provider pages) can start at once, because it changes no code. The main session reviews and commits the task.

Status: open.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| S3 form | extend | crates/api/ui/app.js | `S3HostForm` near line 1070. Add the select "Provider" and the steps panel. |
| SFTP form | extend | crates/api/ui/app.js | `SftpHostForm` near line 1179. Add the steps panel. |
| nsite form | extend | crates/api/ui/app.js | `NsiteHostForm` near line 1476. Add the steps panel. |
| Upload form | extend | crates/api/ui/app.js | `ManualHostForm` near line 963. Add the steps for the public address. |
| Type rows | reuse | crates/api/ui/welcome.js | `HOST_ROWS` and `HOST_STEP` give the type texts. Do not change them. |
| Steps data | new | crates/api/ui/hoststeps.js | Searched crates/api/ui for a data file of provider texts. `welcome.js` has the type rows only, and `errors.js` has the error steps only. |
| R2 steps source | reuse | docs/reviews/2026-10-29-task-028-human-test.md | The R2 token steps of the operator. |
| User guide | extend | docs/user-guide/hosts.md | The same steps for each provider. |

## Rules

- Each step names a control of the provider as the provider page names it, in bold.
- Each provider entry has its source page and the date of the check (ADR 0354 item 5).
- The select "Provider" changes the placeholder of "Endpoint address" and the start value of "Region" only. It does not change a value that the person typed, and Studio does not store it.

## Work

1. Part a, research: read the provider pages for Amazon S3 and Backblaze B2. For each, find the steps for a bucket, a public address, a key with read, write, list and delete on one bucket, and the endpoint and region values. Find if the S3 API of the provider refuses a `PutObject` with an `If-Match` that does not agree and with `If-None-Match: *` on a key that exists (ADR 0046 item 4). Record the pages and the result in this task. A provider that does not refuse these writes is not in the select.
2. Part b: `hoststeps.js` with the entries "Cloudflare R2", each provider of part a, and "Other S3 provider", and the entries for SFTP, nsite and the upload form.
3. Part b: the steps panel of ADR 0354 item 1, beside the fields at 1280 px and as a disclosure at 390 px.
4. Part b: the select "Provider" of item 2.
5. Part b: the same steps in `docs/user-guide/hosts.md`.

## Acceptance Criteria

Mechanical:

1. Node tests of `hoststeps.js`: each entry has steps, a source page and a check date; each S3 entry has an endpoint placeholder and a region.
2. A Node test: a change of the select does not change a field that has a value.
3. `tools/gate.sh` passes.

Visual (the main session, with screenshots at 1280 px and 390 px, dark and light):

1. The S3 form with each provider selected.
2. The SFTP, nsite and upload forms with their steps.
3. The disclosure at 390 px, open and closed.
