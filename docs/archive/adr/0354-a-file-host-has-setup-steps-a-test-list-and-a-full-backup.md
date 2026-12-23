> Archived: superseded by [ADR 0366](../../adr/0366-file-hosts-and-uploads-by-hand.md) on 2026-12-23. ADR 0366 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0354: A File Host Has Setup Steps, A Test List And A Full Backup

- Status: Superseded by ADR 0366
- Date: 2026-12-19
- Owner: operator
- Accepted: 2026-12-19 by the operator, from three drawings: "Steps + test list", "Card menu" and "Folder of files".
- Technical choices: the items marked "Technical choice" are choices of the main session. The operator can change each choice.
- Changes: [ADR 0339](0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 27 to 29. The menu item "Download as .zip" of a host card becomes "Back Up All Files…", and the primary button "Check the Connection" opens the test list.
- Uses: [ADR 0365](../../adr/0365-file-host-connectors.md) for the form of each type. [ADR 0365](../../adr/0365-file-host-connectors.md) item 26 for the probe key of an S3 test. [ADR 0365](../../adr/0365-file-host-connectors.md) for the host key. [ADR 0365](../../adr/0365-file-host-connectors.md) item 20 for the check of a written file. [ADR 0365](../../adr/0365-file-host-connectors.md) for the limits of a list. [ADR 0339](0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 10 to 21 for the save notice, **Show in Folder** and the stored .zip stream. [ADR 0363](../../adr/0363-the-server-sign-in-and-sessions.md) for the server reads of a public address.
- Bar: crosses modules (the connector, the API routes, the media tickets and the UI). It is difficult to change later, because a backup folder keeps its form on the disk of the person.

## Context

The next candidate is for the tests of file hosts with real providers. The search of 2026-12-19 found these facts in the code:

- Each form of a file host has only field hints. No page tells the person how to make a bucket, a token or a public address at the provider. Only `docs/user-guide/hosts.md` and the task 028 human test describe the R2 steps.
- The checks run only at **Add**. The S3 test writes, writes again with conditions, and deletes a probe key. The SFTP test logs in and finds the folder. No test reads the public address.
- **Check the Connection** lists the files of the host. The card shows its error only for an SFTP host (`app.js` line 4145). A failed check on any other type shows nothing, and a passed check shows no result.
- "Download as .zip" exists only on the server, and only for a temporary, `local` or `manual` host (`hostcard.js` line 35). An S3, SFTP or nsite host has no full download.
- A list stops at 5000 files or 6 folder levels (`LIST_MAX_FILES`, `LIST_MAX_DEPTH`). `Connector::read` reads a full file into memory.

## Decision

### The Setup Steps

1. The form of each type has a steps panel beside the fields. At 390 px, the panel is a disclosure "Steps for {provider}" above the fields.
2. The S3 form gets the select "Provider" before the other fields: "Cloudflare R2", "Amazon S3" and "Other S3 provider". Backblaze B2 is not in the list. Reports say that its S3 API gives 501 for `If-None-Match` and `If-Match` (task 358 part a). Thus the S3 test of ADR 0046 refuses it. A B2 test that passes adds it again. The selection changes the steps, the placeholder of "Endpoint address" and the start value of "Region". It is not stored, and it changes no field that the person typed.
3. The steps of a provider give, in this sequence: make the bucket, make the public address, make a key with the minimum permissions (read, write, list and delete on this bucket only), and copy each value into its field. Each step names the control of the provider in bold.
4. The SFTP form gives the steps to find the folder on the server and its public address, and to make a key pair. The nsite form gives the steps for a signer and for relays. The form "Upload it yourself" keeps its hint, and adds the steps to find the public address of the folder.
5. Technical choice: the text of each step is in one UI data file, with one entry for each provider. Each entry names the provider page that it comes from and the date of the check. A task that changes a step checks it against that page. The R2 steps come from the task 028 human test.

### The Test List

6. After **Add**, and from **Check the Connection**, the card shows the sheet "Test of {name}". The sheet has one row for each check of the type. Each row is a pass, a Warning or a fail, with one line of result.
7. A failed row and a Warning row give one fix line under the result, and the control that does the fix when Studio has one, such as **Edit** or **Enter the Key**. The sheet has **Test Again**.
8. The checks of each type, in this sequence:
   - S3: login; write a probe file; refuse a conditional write that is not correct (ADR 0046 item 4); read the probe file through the public address; delete the probe file.
   - SFTP: connect; host key; login; folder; write a probe file; rename on the server (posix-rename); read the probe file through the public address; delete the probe file.
   - nsite: signer; each relay answers; each Blossom server answers.
   - Blossom: each Blossom server answers. Technical choice, 2026-12-19: the signer is asked only at a write, so it has no row.
   - `local` and `manual` with a folder: the folder exists; Studio can write to it (`local` only). For the public address, the check of item 9 uses a file of a written feed, because Studio does not put the file on the site. Technical choice, 2026-12-19: when the host has no written feed, the row is a Warning: "Studio checks the public address after the first write."
   - `temporary`: no list. The card keeps its notice of 7 days.
9. The public address check gets the probe address with a server read (ADR 0057). The bytes must agree with the probe file. A 404 gives the fix "Make the bucket or folder public, or connect the custom domain to it." A different answer gives the code of the answer. When the host has no public address, the row is a Warning: "Music apps cannot find your songs." with **Edit**.
10. Technical choice: the probe file name starts with `.studio-probe-`, as in ADR 0046 item 4, so that a list of the host skips it. The last check deletes it. When a check fails before the delete, the test deletes the probe file before it shows the list.
11. The test at **Add** stops at the first fail of the login, the folder or the write, as now. Technical choice, 2026-12-19: a fail of the conditional write of an S3 host or of the rename of an SFTP host also stops the add, as ADR 0046 and ADR 0047 give. A host that passes these checks is added, and the sheet shows each other row. Thus a missing public address does not stop the add.
12. The card shows the result of the last test as one line: "Tested {date}: each check passed" or "Tested {date}: {n} checks need a fix", with **Show**.

### The Full Backup

13. The ⋯ menu of each host card, except `manual` without an upload session, has "Back Up All Files…" after "Show All Files…". It replaces the item "Download as .zip".
14. A backup copies each file of the host. It is not limited to the files of a feed. Hidden folders and `.studio-probe-` files stay out, as in a list. Technical choice, 2026-12-19: a `manual` host has no list of the site. Its backup has each file of each open upload session of the host, at the path of the upload. When the host has a folder, the backup also has each file of the folder, as for `local`.
15. The sheet "Back up {name}" shows the count of files and the total size of the host before the copy.
16. Desktop app: the sheet has the field "Folder" with **Change…**. The first backup asks for the folder. Studio keeps the folder of each host in the collection. Studio copies each file to the same path under the folder.
17. Desktop app: the next backup copies only a file that is new, or that has a different size or stamp. The sheet shows "Last backup {date}: {n} files" and the button "Back Up {n} Files". A backup never deletes a file in the backup folder. A file that the host no longer has stays.
18. Technical choice: the backup folder has the file `.studio-backup.json` with the path, size, stamp and SHA-256 of each copied file, and the date of the backup. Studio writes each file to `{name}.studio-tmp` and renames it after the copy, as `people::save_export` does.
19. Server: the button is "Download as .zip". The zip is a stored stream with no temporary archive (ADR 0339 item 21). Its name is `{host name}-{date}.zip`.
20. The backup reads one file at a time. Thus the memory use is not more than the largest file.
21. When the list of the host stops at a limit of ADR 0019, the sheet gives the Warning "Studio found more than {n} files. The backup has only the first {n}." before the copy. A file that does not read gives one row in the result, and the backup continues. Technical choice, 2026-12-19: the server zip starts before Studio reads each file, so the sheet cannot show these rows. The zip gets the file `studio-backup-errors.txt` at its end, with one line for each file that did not read and the reason. The sheet says before the download: "When a file does not read, the zip has a list of it in studio-backup-errors.txt."
22. After the copy, the desktop notice is "Studio copied {n} files." with **Show in Folder** (ADR 0339 items 10 to 13).

## Alternatives

- Only the test list, or only the provider steps. The operator did not select them. The test list gives no help before the first error, and the steps alone find a wrong public address only at the first write.
- The backup button in the Files sheet, or in both places. The operator selected the card menu.
- One zip file on the desktop. The operator selected a folder of files, because the next backup then copies only the changes.

## Consequences

- Each test at **Add** and each **Check the Connection** writes and deletes one probe file. The token needs the delete permission. Task 028 found this already for R2.
- The steps of a provider can become wrong when the provider changes its pages. Item 5 gives the source and the date of each step.
- A backup of a large host takes time and network. The desktop backup after the first one copies only the changes.
- A host with more than 5000 files gets an incomplete backup with a Warning (item 21). A later decision can remove that limit for a backup.

## Open

- Task 358 part a checked the Amazon S3 and Backblaze B2 steps against the provider pages on 2026-12-19. No live B2 test was done. Backblaze documents no conditional write, and the 501 result comes from third-party reports.
- A Blossom file host has a form, but the type picker does not show it (`welcome.js` `HOST_ROWS`). This decision does not change that.
