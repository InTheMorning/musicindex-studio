> Archived: superseded by [ADR 0363](../../adr/0363-the-server-sign-in-and-sessions.md) on 2026-12-23. ADR 0363 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0341: The Artist Folder Layout At The Start, No Lock Box, And A Log Line For A Failed Sign-In

- Status: Superseded by ADR 0363
- Date: 2026-12-15
- Owner: operator
- Accepted: 2026-12-15 by the operator, through a questionnaire, after UI findings 173, 175 and 193 in [the UI findings](../../reviews/2026-11-23-ui-findings.md). The operator selected these three findings for 0.1.0-rc.41, and "A folder for each artist" as the layout at the start of a new file host.
- Operator choice: 2026-12-13, finding 175, "No box; keep, can remove" (items 6 to 9).
- Operator choice: 2026-12-14, finding 193, remove the value "Label, artist and release folders" (items 1 to 3).
- Technical choices: the main session made each choice that the operator choices do not give. Items 4, 5, 9, 11 and 12 are such choices.
- Bar: crosses modules (the folder layout in `studio-core`, the editor UI, and the sign-in routes of `studio-server`). An agent can also make the opposite choice by mistake: ADR 0339 item 22 gives the label layout as the start value, and ADR 0318 item 21 gives the lock switch.
- Changes: [ADR 0339](0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 22 and 25, and its operator choice of 2026-12-13 about the start value. Items 1 to 5 of this ADR replace them.
- Changes: [ADR 0318](../../adr/0318-the-shell-and-the-editor-pages.md) item 21, the line "Lock against import". Items 6 to 9 of this ADR replace it.
- Changes: [ADR 0056](0056-server-sign-in-methods-and-vault-wrappers.md). Items 10 to 12 of this ADR add a log line. They do not change a response of ADR 0056 item 8.
- Uses: [ADR 0375](../../adr/0375-undo-and-changed-fields.md) (the Undo of a changed field), [ADR 0388](../../adr/0388-feed-check.md) (a missing optional element is not a finding).

## Context

ADR 0339 item 22 gives a new file host the start value "Label, artist and release folders". On 2026-12-14 the operator found that a label folder at the root is not a good layout for most persons (finding 193). No release tag contains ADR 0339. Builds from `main` kept that value for each empty file host.

ADR 0318 item 21 gives the page "Feed settings" the switch "Lock against import". The switch sets `podcast:locked` to `yes` or `no`, and it does not remove the element. The tag is not necessary in a music feed, and a feed check does not look for it (finding 175).

On 2026-12-12 a person could not sign in to the server. The server wrote no line about the attempts that did not succeed, so the cause came only from queries of the database (finding 173).

## Decision

### The Folder Layout

1. The select menu "Folder layout" of a file host has these values, in this sequence: "Found on this host", "A folder for each artist" (`artist/release/`), "One folder for each release" (`release/`) and "All files in one folder". It has no value "Label, artist and release folders".
2. A new file host with no feed starts with "A folder for each artist". A release with no artist page has no artist folder.
3. Studio continues to find the layout of a file host from its files (ADR 0339 item 23). When it finds one pattern with a label folder, the select shows "Found on this host" with that pattern, and a new release on that host uses it.
4. Technical choice: on a file host with different patterns, each release keeps its paths (ADR 0339 item 24). A new release there goes into `artist/release/`.
5. Technical choice: Studio reads a kept value `label_artist_release` as "A folder for each artist". Thus no migration is necessary. No release tag contains ADR 0339, but builds from `main` kept the value for each empty file host (finding 193). Studio also finds the layout again after each read of a feed (ADR 0339 item 23).

### The Lock Against Import

6. The page "Feed settings" has no switch "Lock against import". Studio adds `podcast:locked` to no feed.
7. A feed that has `podcast:locked` keeps it. Studio does not remove the element by itself.
8. When the draft has `podcast:locked`, the page "Feed settings" shows the section "Lock against import". The section has one line and the button **Remove the Lock**. With the value `yes`, the line is "This feed asks other platforms not to import it." With a different value, the line is "This feed has a lock tag that does not stop an import." When the element has an owner email, a second line gives it.
9. **Remove the Lock** removes the element and its owner email from the draft. The section then shows the change mark and the Undo of ADR 0301, and Review shows the removal. Technical choice: after the Undo, the section shows the element again.

### The Log Line Of A Failed Sign-In

10. For each sign-in or sign-up that fails, the server writes one line to its standard error. The text is `studio-server: sign-in failed: method=METHOD code=CODE account=ID`. METHOD is `email`, `nostr`, `nip46`, `passkey` or `recovery`. CODE is the error code of the response. ID is the account ID when the server knows the account, and `none` when it does not.
11. Technical choice: the line has no email address, no public key, no passphrase, no recovery key, no session token and no client address. The response does not change, so it still does not tell if an account exists (ADR 0056 item 8).
12. Technical choice: a refusal by the request limit of the server writes no line. Thus many requests from one address do not fill the log.

## Consequences

- A new file host gets the same layout as the hosts of Studio before ADR 0339, with one more level for the artist.
- A feed from a different tool keeps its lock. The person can remove it with one button, and Review shows the change.
- The operator can find the method and the error code of a failed sign-in in the server log, and the log holds no secret.

## Checks

- A `studio-core` test: a new file host has the layout `artist_release`. A kept value `label_artist_release` reads as `artist_release`.
- A Node test: the Feed settings model gives no lock switch, and it gives the lock section only for a draft with `podcast:locked`.
- A `studio-core` test: a draft with no lock writes a feed with no `podcast:locked`.
- A `studio-server` test: the text of the log line for each method, with no email address and no key.
