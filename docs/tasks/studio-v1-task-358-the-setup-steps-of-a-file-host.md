# Studio v1 Task 358: The Setup Steps Of A File Host

Source: the operator request of 2026-12-19 for the file host tests of the next candidate.

Decisions: [ADR 0366](../adr/0366-file-hosts-and-uploads-by-hand.md) items 48 to 50, and its Open item for Amazon S3 and Backblaze B2. [ADR 0365](../adr/0365-file-host-connectors.md) for the forms. In the text below, an item number with no ADR is an item of the archived ADR 0354. The item map of ADR 0366 gives the new item.

Priority: after task 357. Part a (the provider pages) can start at once, because it changes no code. The main session reviews and commits the task.

Status: done. Part a and part b are accepted. Visual criteria 1 to 3 have screenshots from the agent walk. The real provider consoles are not checked (see Result).

Rules for the part b run: do not commit. Use no file in /tmp; use $TMPDIR. Build with CARGO_BUILD_JOBS=4. Write UI text, comments and the user guide in Simplified Technical English (/home/citizen/.agents/skills/asd-ste100/SKILL.md). Run `tools/node --test crates/api/ui-tests/*.test.mjs` and, at the end, `CARGO_BUILD_JOBS=4 timeout 3000 tools/gate.sh`. Check the syntax of a changed UI file with `tools/node --check` on a `.mjs` copy in $TMPDIR. Stop and report when a step needs a design decision that this task and ADR 0354 do not give.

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
2. Part b: `hoststeps.js` with the entries "Cloudflare R2", "Amazon S3" and "Other S3 provider", and the entries for SFTP, nsite and the upload form.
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

## Part a: Provider Pages, 2026-12-19

Access date of each page: 2026-12-19. The researcher read public pages only. The researcher did not sign in and did not test any provider. The main session must review this section before part b uses it.

Marks: "Quote" is a sentence from the page. "Inference" is a conclusion of the researcher. "Not documented" means that the page set does not say it.

Summary of the conditional write check (ADR 0046 item 4):

| Provider | `If-None-Match: *` and `If-Match` on PutObject | Result for the select "Provider" |
| --- | --- | --- |
| Cloudflare R2 | Documented. 412 on failure. | In the select. |
| Amazon S3 | Documented. 412 on failure. | In the select. |
| Backblaze B2 | Not documented by Backblaze. Third-party reports say B2 gives 501 NotImplemented. | Inference: B2 fails the test of ADR 0046 item 4. Keep B2 out of the select. The main session decides. |

### Amazon S3

Source pages:

- Bucket: https://docs.aws.amazon.com/AmazonS3/latest/userguide/create-bucket-overview.html
- Public read: https://docs.aws.amazon.com/AmazonS3/latest/userguide/WebsiteAccessPermissionsReqd.html
- Address forms: https://docs.aws.amazon.com/AmazonS3/latest/userguide/VirtualHosting.html
- Endpoints: https://docs.aws.amazon.com/general/latest/gr/s3.html
- Policy examples: https://docs.aws.amazon.com/AmazonS3/latest/userguide/example-policies-s3.html
- Policy console steps: https://docs.aws.amazon.com/IAM/latest/UserGuide/access_policies_create-console.html
- User and key steps: https://docs.aws.amazon.com/IAM/latest/UserGuide/getting-started-workloads.html and https://docs.aws.amazon.com/IAM/latest/UserGuide/access-keys-admin-managed.html
- Conditional writes: https://docs.aws.amazon.com/AmazonS3/latest/userguide/conditional-writes.html

Steps to make the bucket:

1. Sign in to the AWS Management Console and open the Amazon S3 console.
2. In the navigation bar, choose the AWS Region. The Region cannot change after the bucket exists.
3. In the left navigation pane, choose **General purpose buckets**.
4. Choose **Create bucket**.
5. For **Bucket name**, enter a name. The name has 3 to 63 characters, with lowercase letters, numbers, periods and hyphens. The page recommends no periods "for best compatibility".
6. Leave **Object Ownership** at **ACLs disabled** with **Bucket owner enforced (default)**.
7. Under **Block Public Access settings for this bucket**, clear **Block all public access** if you want a public bucket. The page says that all four settings are on by default and recommends that you keep them on unless you need to turn them off.
8. Choose **Create bucket**.

Inference: step 7 can be left for the next section. The page for public read gives the same control after creation.

Steps for the public address:

1. In the S3 console, choose the bucket name, then choose **Permissions**.
2. Under **Block public access (bucket settings)**, choose **Edit**.
3. Clear **Block *all* public access**, then choose **Save changes**. Confirm the warning.
4. Under **Bucket Policy**, choose **Edit**.
5. Paste a policy that grants `s3:GetObject` to `"Principal": "*"` on `arn:aws:s3:::BUCKET-NAME/*`. Replace BUCKET-NAME with the bucket name.
6. Choose **Save changes**.

Quote: "To make your bucket publicly readable, you must disable block public access settings for the bucket and write a bucket policy that grants public read access."

The page warns that the account-level Block Public Access settings can also block the policy. The page also recommends that the policy gives only `s3:GetObject`, not list or write rights (from a search summary of the same page set. Check this point against the page before part b).

Form of the public address (virtual-hosted style, from the VirtualHosting page): `https://BUCKET-NAME.s3.REGION-CODE.amazonaws.com/KEY-NAME`. Example on the page: `https://amzn-s3-demo-bucket1.s3.us-west-2.amazonaws.com/puppy.png`. A custom domain is possible with a CNAME record when the bucket name equals the domain name. The page says that the CNAME record "must be defined exactly as shown" (`images.example.com CNAME images.example.com.s3.us-west-2.amazonaws.com`).

Steps for a key with read, write, list and delete on one bucket. AWS has no key limited to a bucket. The steps make a policy, a user and an access key:

1. Open the IAM console. In the navigation pane, choose **Policies**, then choose **Create policy**.
2. In the **Policy editor** section, choose the **JSON** option.
3. Paste a policy with two statements. Statement 1: `s3:ListBucket` and `s3:GetBucketLocation` on `arn:aws:s3:::BUCKET-NAME`. Statement 2: `s3:PutObject`, `s3:GetObject` and `s3:DeleteObject` on `arn:aws:s3:::BUCKET-NAME/*`. The policy example page lists these actions. Choose **Next**.
4. On **Review and create**, enter a **Policy name**. Choose **Create policy**.
5. In the navigation pane, choose **Users**, then choose **Create user**.
6. On **Specify user details**, enter a **User name**. Do not turn on console access. Choose **Next**.
7. On **Set permissions**, choose **Attach policies directly** and select the new policy. Choose **Next**, then **Create user**. (This control name comes from a general-knowledge answer of the page fetch tool. The pages that were read name **Add user to group** only. Check it in the live console.)
8. Choose **View user**, then the **Security credentials** tab. In the **Access keys** section, choose **Create access key**.
9. On **Access key best practices & alternatives**, choose **Other**, then **Next**. Choose **Create access key**.
10. Choose **Show** for the secret access key, or **Download .csv file**. The page says: "This is your only time to view or download the newly created access key and you cannot recover it."

Quote: "we recommend you require your human users to use temporary credentials". An IAM user with a long-term key is the case "for workloads that can't use IAM roles". Studio has no role feature, so this case applies. This is an inference.

Quote for the delete permission: the example policy "allow[s] the user to add, update, and delete objects" with `s3:PutObject`, `s3:GetObject` and `s3:DeleteObject`.

Endpoint and region:

- Endpoint: `https://s3.REGION-CODE.amazonaws.com`, for example `https://s3.us-west-2.amazonaws.com`. Source: the endpoint table and the VirtualHosting page (path-style: `https://s3.region-code.amazonaws.com/bucket-name/key-name`).
- Region: the Region code of the bucket, for example `us-west-2`, `us-east-1` or `eu-west-1`. The code is in the column "Region" of the endpoint table.
- Path-style URLs work in every Region today. The page says that AWS delayed the path-style deprecation (update of 2020-09-23).

Conditional writes. Quotes from https://docs.aws.amazon.com/AmazonS3/latest/userguide/conditional-writes.html:

- "If there's an existing object, the write operation fails, resulting in a `412 Precondition Failed` response." (`If-None-Match`)
- "If the ETag doesn't match, the write operation fails with a `412 Precondition Failed` response." (`If-Match`)
- The page lists `PutObject` for both headers. It also says: "To use conditional writes, you must use AWS Signature Version 4 to sign the request."
- `If-Match` needs `s3:PutObject` and `s3:GetObject`. The policy above has both.
- `If-Match` on a key that does not exist gives `404 Not Found`. A `409 Conflict` can occur with a concurrent delete.

Result: Amazon S3 passes the test of ADR 0046 item 4.

### Backblaze B2

Source pages:

- Bucket: https://www.backblaze.com/docs/cloud-storage-create-and-manage-buckets
- Application key: https://www.backblaze.com/docs/cloud-storage-create-and-manage-app-keys and https://www.backblaze.com/docs/cloud-storage-s3-compatible-app-keys
- Endpoint: https://www.backblaze.com/docs/cloud-storage-call-the-s3-compatible-api
- Public file address: https://www.backblaze.com/docs/cloud-storage-deliver-public-backblaze-b2-content-through-cloudflare-cdn
- PutObject headers: https://www.backblaze.com/apidocs/s3-put-object

Steps to make the bucket:

1. Sign in to the Backblaze web console.
2. In the left navigation menu, expand **B2 Cloud Storage** and choose **Buckets**.
3. Choose **Create a Bucket**.
4. Enter a bucket name. A message shows if the name is in use.
5. Choose the privacy setting **Private** or **Public**. Choose **Public** for a public address.
6. Leave **Object Lock** off.
7. Choose **Create a Bucket**. Copy the value of the **Endpoint** field.

The page says that the privacy setting can change later under **Bucket Settings**.

Steps for the public address:

1. Make the bucket **Public** (above).
2. Under **B2 Cloud Storage**, open **Browse Files**, open the bucket, and choose the info icon of a file.
3. Read the friendly URL. Its form is `https://f000.backblazeb2.com/file/BUCKET-NAME/FILE-NAME`. The number in "f000" varies with the bucket location.

Quote: "You must select **Public** as your privacy setting." Not documented: a custom domain for a B2 bucket without a CDN. The pages that were read describe a custom domain only through Cloudflare. A public address in the S3 form (`https://BUCKET-NAME.s3.REGION.backblazeb2.com/FILE-NAME`) is an inference from the S3 page and is not confirmed by a page.

Steps for a key with read, write, list and delete on one bucket:

1. In the left navigation menu under **B2 Cloud Storage**, choose **Application Keys**.
2. Choose **Add a New Application Key** and enter a key name.
3. In the **Allow Access to Bucket(s)** menu, choose the bucket instead of **All**.
4. Select **Allow List All Bucket Names**. The page says that the S3 List Buckets operation needs it.
5. Leave the access type at **Read and Write**. The options are Read and Write, Read Only and Write Only. The page does not say if **Read and Write** includes the capability `deleteFiles`. The S3 page says: "For delete calls, include both `writeFiles` ... and `deleteFiles`." Check this in the live console.
6. Leave the file name prefix and the expiration time empty.
7. Choose **Create New Key**. Copy the keyID and the applicationKey. The applicationKey shows only once.

Quote: "You must manually create app keys in the Backblaze web UI or the B2 Native API." The master key does not work with the S3-compatible API. Studio fields: the keyID goes in "Access key ID" and the applicationKey goes in "Secret access key" (inference).

Endpoint and region:

- Endpoint form: `https://s3.REGION.backblazeb2.com`. The page example region is `us-east-005`.
- Region: the segment of the endpoint after `s3.`, for example `us-east-005`. The page does not list the values. The **Endpoint** field of the bucket shows the value (inference from step 7 of the bucket steps).
- Both URL styles work. Quote: the API "supports specifying the bucket name in the hostname of the URL or in the path section of the URL."

Conditional writes: not documented by Backblaze.

- The PutObject page lists 15 request headers. `If-Match` and `If-None-Match` are not among them. The page does not mention conditional requests.
- Third-party reports, not Backblaze pages, say B2 fails the headers:
  - Proxmox patch: "Backblaze B2 does not allow to set the `If-None-Match` http header for put requests." Source: https://lists.proxmox.com/pipermail/pbs-devel/2025-July/014234.html
  - WAL-G issue 2874 says that B2 answers a conditional PutObject with `501 NotImplemented`. Source: https://github.com/wal-g/wal-g/issues/2874
  - ClickHouse issue 127483 reports `501 NotImplemented` for `If-None-Match: *` on B2. Source: https://github.com/ClickHouse/ClickHouse/issues/127483
  - A search summary says that the put.gd desktop project reports 501 for `If-Match` too. Source: https://github.com/patrick-hudson/put.gd-desktop/pull/267
  - I read only the Proxmox patch page and the search summaries of the others.

Result: inference. B2 does not pass the test of ADR 0046 item 4, so ADR 0354 item 2 and task rule 1 keep B2 out of the select. A real test with a B2 key would confirm this. The operator has no B2 account, as far as this research knows.

### Cloudflare R2 (re-check)

Source pages:

- Bucket and token (dashboard): https://developers.cloudflare.com/r2/get-started/s3/
- Token permissions: https://developers.cloudflare.com/r2/api/tokens/
- Public address: https://developers.cloudflare.com/r2/buckets/public-buckets/
- S3 API: https://developers.cloudflare.com/r2/api/s3/api/
- Conditional writes: https://developers.cloudflare.com/r2/api/s3/conditional-operations/

Steps to make the bucket:

1. Open the Cloudflare dashboard and go to **R2 object storage**.
2. Choose **Create bucket** and enter a bucket name. The name has 3 to 63 characters, with lowercase letters, numbers and hyphens. It cannot start or end with a hyphen.
3. Choose a location and a default storage class.
4. Choose **Create bucket**.

Steps for the public address, with a custom domain (the domain must be a zone in the same account):

1. On the **R2 object storage** page, select the bucket, then select **Settings**.
2. Under **Custom Domains**, select **Add**.
3. Enter the domain name and select **Continue**.
4. Review the DNS record and select **Connect Domain**.
5. Wait until the status changes from "Initializing" to "Active". If it does not change, choose **Retry connection** in the **...** menu.

The r2.dev option: under **Public Development URL**, select **Enable**, type `allow` and select **Allow**. Quote: access through r2.dev "is rate-limited and should only be used for development purposes." The page gives no URL pattern. The address is the "Public Bucket URL" in the bucket settings, or the connected domain.

Steps for a token:

1. On the **R2 object storage** page, **Overview**, under **Account Details**, choose **Manage** next to **API Tokens**.
2. Choose **Create Account API token** (or **Create User API token**).
3. Under **Permissions**, choose **Object Read & Write**. The page describes it as "Read, write, and list objects in specific buckets."
4. Choose **Apply to specific buckets only** and select the bucket.
5. Choose **Create Account API token**.
6. Copy **Access Key ID** and **Secret Access Key**. Quote: "You will not be able to access your **Secret Access Key** again after this step."

The operator did these steps on 2026-10-29 (task 028 human test). The control names agree with that test. The page text now says "Object Read and Write" in step 5 and "Object Read & Write" in the permission list. The dashboard control name is **Object Read & Write**, as in the operator test (inference). The delete permission is not named on the page ("Read, write, and list objects"). The task 028 test found that a probe key delete works with this permission.

Endpoint and region:

- Endpoint: `https://ACCOUNT_ID.r2.cloudflarestorage.com`. Jurisdiction endpoints: `https://ACCOUNT_ID.eu.r2.cloudflarestorage.com`, `.us.` and `.fedramp.`. A jurisdiction bucket must use its own endpoint.
- Region: `auto`. Quote: "When using the S3 API, the region for an R2 bucket is `auto`."

Conditional writes. Quotes:

- The PutObject row of the S3 API page marks "If-Match" and "If-None-Match" as supported.
- "When a condition is not met, R2 returns a `412` status code."
- `If-None-Match` "succeeds when the current ETag matches none of the listed ETags", so a missing key passes.
- `If-Match` on a missing key fails. A bucket lock gives 409, not 412.

Result: R2 passes the test. The task 028 test confirmed 412 on 2026-10-29.

### Facts that part a could not confirm

- Backblaze B2: any statement in Backblaze documentation on `If-Match` and `If-None-Match`. Only third-party reports exist.
- Backblaze B2: if the access type **Read and Write** includes `deleteFiles`.
- Backblaze B2: a custom domain without a CDN, and the S3 form of the public file address.
- Backblaze B2: the list of region values.
- Amazon S3: the control name for the policy attach step in the IAM user wizard. The page that was read names **Add user to group** only.
- Amazon S3: the sentence that the public policy should give only `s3:GetObject` comes from a search summary.
- Cloudflare R2: a URL pattern for the r2.dev address. The page gives none.
- Not checked: the live console of each provider. The control names come from the documentation pages.

Technical choice, 2026-12-19, main session: part a is accepted. Amazon S3 passes the test of ADR 0046 item 4 and is in the select. Backblaze B2 is not in the select (ADR 0354 item 2). In the Amazon S3 steps, part b uses only the control names that a page gives. Where a page gives no name, the step describes the action without a bold name.

## Result, 2026-12-19

ChatGPT Sol (medium) wrote part b. ChatGPT Astra (high) reviewed it. The main session corrected the points below and made the checks.

Technical choices, main session:

- The ADR 0016 guard `the_ui_names_no_other_server_and_sends_the_token` lets `hoststeps.js` hold the addresses of the provider pages. The file holds only data. The UI shows these addresses only as links, as it does for the OP3 and musicindex.org links.
- When the user clears **Region**, the S3 form sends the region of the selected provider (Astra point 1).
- The **Cancel** button of the add panel is a plain button in an actions row. The link style gave a contrast of 4.36:1 in the dark theme (musicindex ADR 0148 R-UICHECK-1). This code is older than part b.

Astra points that the main session corrected: 1 (empty region), 3 (folder in the bucket in the public address steps), 4 (the account setting of Block Public Access on AWS), 6 (nsite site name without a release), 7 (the R2 path back to **Account Details**), 8 (`s3:GetBucketLocation` removed).

Astra points that stay open, with the reason:

- Point 2: **Try Again** sends the old values again. Each form does this today. It is not a defect of part b.
- Point 5: the endpoints of AWS China. AWS China is not a target of Studio.
- Point 9: the guard exemption. See the first technical choice.

Checks:

- Mechanical criteria 1 and 2: `crates/api/ui-tests/hoststeps.test.mjs` passes (2 tests).
- Mechanical criterion 3: `tools/gate.sh` passes (exit 0, Node 1407 tests).
- Visual criteria 1 to 3: walks `358-dark-1280`, `358-light-1280`, `358-dark-390` and `358-light-390` give exit 0, no fit finding at 390 px and 761 px. The UI gate passes: each fault line of the UI checks is in `tools/ui-baseline.json`. The main session read the screenshots: the panel shows beside the fields at 1280 px, the disclosure shows at 390 px, open and closed, the placeholders change with the provider, and a typed region stays when the provider changes.
- STE: the new linter findings in `docs/user-guide/hosts.md` are provider control names in bold and the verb "copy", which the guide used before.

Open: a person must do the steps on a real Cloudflare R2 and Amazon S3 account and compare the control names with the live console. Part a lists the names that no page confirmed.
