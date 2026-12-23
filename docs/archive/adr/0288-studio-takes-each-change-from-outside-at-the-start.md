> Archived: superseded by [ADR 0370](../../adr/0370-changes-from-outside-and-merges.md) on 2026-12-23. ADR 0370 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0288: Studio Takes Each Change From Outside At The Start

- Status: Superseded by ADR 0370
- Date: 2026-12-02
- Owner: operator, with the technical choices of the main session
- Accepted: 2026-12-02 by the operator, through the questionnaire. The operator selected "All checks at login" in place of a check when Review opens. The operator also stated that a different Studio wrote the publisher feed before the refused write.
- Changed by: [ADR 0307](0307-the-start-notice-names-the-changes-from-outside-and-a-sheet-shows-them.md), on 2026-12-04, archived. [ADR 0315](0315-only-a-conflict-from-outside-gives-a-notice.md) supersedes it.
- Changed by: [ADR 0315](0315-only-a-conflict-from-outside-gives-a-notice.md) items 1 to 4, on 2026-12-05. Item 9: a taken or merged feed gives no notice. Only the notice of the feeds that wait for a choice stays, with **Show the List**.
- Technical choices: items 3 to 6 and 8 to 14 are choices of the main session. The operator did not receive them as a question.
- Changes: [ADR 0007](../../adr/0007-draft-diff-write-and-announce.md) item 6. A draft with edits can move to the hosted file at the start, by the merge of item 4.
- Changes: [ADR 0129](0129-a-draft-takes-a-change-of-the-hosted-file.md) item 2. A merge with no conflict at the start shows no plan before the draft changes.
- Changes: [ADR 0269](0269-a-change-from-outside-gives-choices-by-case-and-names-its-writer.md) items 5, 6, 13 to 17 and its invariant "Only a button of items 5, 6 and 14 changes a draft".
- Uses: [ADR 0343](0343-studio-checks-each-feed-compares-the-public-feed-by-date-and-names-its-writer.md) items 1, 9 and 12 for the check. Item 9 stays true: the check changes nothing, and the start step of item 1 is a different step. [ADR 0007](../../adr/0007-draft-diff-write-and-announce.md) item 3 for the conflict check of the write. [ADR 0065](../../adr/0065-the-core-applies-each-feed-rule.md), no feed rule in the UI.
- Bar: crosses modules (core, API and UI), and an agent can make the opposite choice by mistake. Without this record, an agent keeps the rule "the user selects each merge" of ADR 0007 item 6.

## Context

- On 2026-12-02 the operator added a playlist. Review wrote the playlist and then its publisher feed. The write of the publisher feed stopped with "The hosted file changed after the draft started". A different Studio wrote that publisher feed before.
- Thus the check of ADR 0007 item 3 gave a correct result. The defect is the time: the user learns of the change only at the last step.
- Studio already checks each feed after the feed list loads (ADR 0343 item 1). The check only marks a tile and a row. It changes no draft (ADR 0343 item 9). A draft with edits keeps its old base until the user selects a button of ADR 0343 item 16. The draft of a linked page, such as a publisher feed, starts from the last file that Studio read.
- The merge of ADR 0129 compares the base of the draft, the draft and the hosted file. When no field changed on both sides, the merge needs no choice of the user.

## Decision

### The Start Step

1. At the start, Studio takes each change from outside. The start is the first check of each feed after the desktop app opens, or after a sign-in on the server. The start step runs after the check of ADR 0343 item 1 gives the result "changed" for a feed.
2. A feed with no draft, or with a draft with no edits (ADR 0007 item 6), takes the hosted file, as **Take the New File** does (ADR 0343 item 15).
3. A feed with a draft with edits gets the merge of ADR 0129. When the plan has no field that both sides changed, the core applies the merge with no choice. The hosted file becomes the base of the draft, and each edit stays (ADR 0129 items 1, 3 and 7).
4. When the plan has a field that both sides changed, the draft does not change. The feed waits for a choice of the user (item 9).
5. A feed with the result "moved" gets no start step. Its notice of ADR 0343 item 5 stays. A feed with no file host and a draft with edits also gets no start step. The merge of ADR 0129 reads the file host. Its notice of ADR 0343 item 16 stays.
6. The core selects the case and does the step. The API gives one route for the start step of one feed. Its answer gives `taken`, `merged`, `choose` or `same`. The UI calls the route for each feed with the result "changed". At most 4 calls run at one time (ADR 0343 item 12).
7. The start step writes nothing to a file host. The write of each feed still needs a diff that the user has seen (ADR 0007). After a merge, the diff shows only the edits of the user, against the new hosted file.
8. A feed on a file host that needs the vault waits while the vault is locked. After the first unlock, Studio does the start step for each feed that waited.

### What The User Sees

9. After the start step, Overview shows one notice when a feed changed:
    - With one or more taken or merged feeds: "Studio took N newer files from outside Studio. Your edits stay." with **Show the List**.
    - With one or more feeds that wait for a choice: "KINDS changed outside Studio and here. Select the values to keep." with **Show the List**. KINDS gives the count of each kind in the words of ADR 0274, for example "1 release and 1 page".
10. **Show the List** opens the list sheet of ADR 0343 item 33. A feed that waits for a choice opens the merge of ADR 0129 in Review.
11. The notice of the feed page for a draft with edits (ADR 0343 item 16) shows only for a feed that waits for a choice, or for a change after the start step.
12. The Review sheet of a feed that waits for a choice shows the merge choices of ADR 0129 before the diff. **Write** is off until the merge is applied.

### A Change During The Session

13. After the start step, a check that gives "changed" does not change a draft. The notices of ADR 0343 items 15 and 16 apply. An open editor can hold the draft, so Studio does not change it under the user.
14. A write that meets the conflict check of ADR 0007 item 3 opens the merge of ADR 0129 in Review at once, with the times of ADR 0186. The write of a linked page that meets the conflict check names that page, and its row in Review opens the same merge.

## Alternatives Considered

- A check when Review opens, with a merge at that time. Not chosen by the operator: the operator wants each check at the start.
- A warning when Review opens, with no merge. Not chosen by the operator: one more step before each write.
- A merge at the write, with no new diff. Not chosen: Studio then writes changes that the user did not see, against ADR 0007.
- A start step after each check during the session. Rejected by the main session: an open editor can hold the draft (item 13).

## Consequences

- At the start, a draft with edits can get a new base with no click. Its diff then shows fewer lines, because the hosted file already has the changes of the other Studio.
- A write still stops when a different Studio writes the same feed during the session. Item 14 makes that stop a merge, not a dead end.
- On a server with a locked vault, the start step waits for the unlock for each file host with a secret.

## Invariants

- The start step writes nothing to a file host.
- A draft never loses an edit at the start step. Only a merge with no field that both sides changed applies with no choice.
- Only the core selects the case and applies the merge (ADR 0065).

## Non-goals

- A start step for a feed with the result "moved".
- A merge of a list entry by entry. ADR 0129 item 4 keeps a list as one value.

## How This Decision Is Checked

Mechanical:

- A core test: the start step of a feed with no draft and a changed hosted file gives `taken`, and the last version of the feed is the hosted version.
- A core test: the start step of a draft with an edit of the channel title, and a hosted change of the channel description, gives `merged`. The draft keeps the new title and has the new description, and its base version is the hosted version.
- A core test: the start step of a draft and a hosted file that both changed the channel title gives `choose`, and the draft does not change.
- A core test: the start step of an unchanged hosted file gives `same`.
- An API test: the route gives `vault_locked` for a file host with a secret and a locked vault.
- A Node test: the notice model gives the two texts of item 9 from the answers of the start step.
- A Node test: the start step runs once for each feed, and again only for the feeds that waited for the vault (item 8).

Visual, by the main session, at 1280 px and 390 px, in Light and Dark:

- The two notices of item 9 on Overview.
- Review of a feed that waits for a choice shows the merge choices, and **Write** is off.

Human, by the operator:

- Write a publisher feed from the hosted Studio. Then add a playlist in the desktop Studio after a new start. Review writes the playlist and the publisher feed with no refusal.
