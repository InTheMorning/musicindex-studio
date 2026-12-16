> Archived: superseded by [ADR 0343](../../adr/0343-studio-checks-each-feed-compares-the-public-feed-by-date-and-names-its-writer.md) on 2026-12-15. ADR 0343 restates each live rule of this ADR, with the change of finding 170. Its Item Map gives the new number of each item.

# ADR 0269: A Change From Outside Gives Choices By Case And Names Its Writer

- Status: Superseded by ADR 0343
- Date: 2026-11-28
- Owner: operator
- Accepted: 2026-11-28 by the operator, through the questionnaire with mockups. The operator selected the notice with options by case and the confirm before a write from an older Studio. The operator also selected the banner on Overview and the line with the name and the version of the writer.
- Changed by: [ADR 0288](../../adr/0288-studio-takes-each-change-from-outside-at-the-start.md) items 1 to 4 and 9 to 14, on 2026-12-02. The start step takes or merges each changed feed, and one Overview notice replaces the banner (items 5, 6, 13 to 17 and the invariant).
- Technical choices: the main session selected items 3, 4, 8, 11, 15, 17, 18 and 20. The operator did not receive them as a question.
- Bar: crosses modules (core, API and UI), and an agent can make the opposite choice by mistake. Without this record, "Read Again" keeps a draft with edits and tells the user nothing (ADR 0007 item 6).
- Changes: [ADR 0259](0259-studio-checks-each-feed-and-the-left-panel-marks-its-state.md) items 2 and 8, for the actions of the notice "Changed outside Studio".
- Changes: [ADR 0265](../../adr/0265-a-changed-feed-names-studio-as-its-generator.md) non-goal "A read of the tag for a decision", for the tag of Studio only.
- Uses: [ADR 0007](../../adr/0007-draft-diff-write-and-announce.md) item 6 for a draft with no edits, and item 3 for the conflict check. [ADR 0129](../../adr/0129-a-draft-takes-a-change-of-the-hosted-file.md) for the merge. [ADR 0186](../../adr/0186-the-merge-notice-gives-the-times-of-the-change.md) for the conflict notice. [ADR 0211](../../adr/0211-studio-follows-a-move-that-a-different-studio-made.md) for the moved result. [ADR 0065](../../adr/0065-the-core-applies-each-feed-rule.md) for the rule in the core.

## Context

- The operator uses a desktop Studio and a hosted Studio on the same feeds. Each Studio has its own collection. On 2026-11-26 at 17:25 UTC, the desktop Studio wrote three releases in one change set. The next day, the hosted Studio showed "Changed outside Studio" on the three tiles. The check gave the correct result: the hosted Studio did not make that write.
- The notice gives only **Read Again**. A draft with no edits takes the new file. A draft with edits keeps its base, and the notice says nothing about it (ADR 0007 item 6). The merge of ADR 0129 opens only from **Show the Difference** of a move, or from a write conflict.
- Each Studio writes `Music Index Studio VERSION` in the channel `generator` (ADR 0265). No code reads that tag of a hosted file. No code compares two versions of Studio.
- An older Studio keeps the tags that it does not know (ADR 0012). But it can write a known tag with older rules. This is an inference from the code, not an observed fault.
- Studio has no action that reads more than one changed feed again.

## Decision

### The Writer Of The Hosted File

1. The core reads the channel `generator` and the channel `lastBuildDate` of the hosted bytes of each check. The answer of the check gives `writer` with `text`, `studio_version`, `newer` and `written_at`.
2. The feed page names the writer in the notice of item 5 or item 6: "Written by TEXT on DATE, TIME". With no `generator`, the line says "Written by an unknown app". With no build date, the line has no time.
3. The core compares versions only when the text starts with `Music Index Studio ` and the rest is a SemVer 2.0.0 version, for example `0.1.0-rc.33`. The comparison uses SemVer precedence. `newer` is true when that version is higher than the version of the running Studio. Each other text gives `studio_version` and `newer` of null.
4. The text of a different tool is only shown. No rule of Studio reads it for a decision.

### The Notice By Case

5. A feed with the result "changed" and a draft with no edits (ADR 0007 item 6) shows the notice "The hosted file changed outside Studio." with two buttons:
    - **Take the New File** does what **Read Again** does.
    - **Show What Changed** opens the comparison of ADR 0129 in Review. With no edits, it lists only the changes of the hosted file. It changes no draft.
6. A feed with the result "changed" and a draft with edits shows the notice "The hosted file changed outside Studio, and you have edits that are not written." with three buttons:
    - **Merge My Edits…** opens the merge of ADR 0129 items 1 to 8.
    - **Take the New File, Discard My Edits…** asks for a confirm. Then Studio discards the draft and reads the hosted file again.
    - **Keep My Draft** hides the notice until the hosted file changes again, as **Keep This File Host** does (ADR 0259 item 4). A subsequent write meets the conflict check of ADR 0007 item 3 and the notice of ADR 0186.
7. The result "moved" keeps its notice of ADR 0259 item 4.
8. The core gives the case in the answer of the check, as `draft_edited`. It uses the rule of ADR 0007 item 6. The UI selects the buttons from that value only.

### A Newer Studio Wrote The File

9. When `newer` is true, the feed page shows a Warning notice: "A newer Studio wrote this feed (VERSION). This Studio is VERSION. A write from here can use older rules." The notice shows also when the result of the check is not "changed".
10. Before a write of a feed with `newer` true, Review asks one confirm: "Write with an older Studio?", with **Cancel** and **Write Anyway**. The write of a change set asks one confirm that names each such feed.
11. The core gives `newer_writer` in the answer of the diff, from the base bytes of the draft. Review does not compare versions.
12. Editing stays available. Studio does not block the write.

### The Banner On Overview

13. When two or more feeds have the result "changed", Overview shows a Warning banner above the groups. The text gives the count of each kind, in the words of the Catalog, for example "3 releases changed outside Studio."
14. **Take All New Files** reads again each feed with the result "changed" and no edits. At most 4 reads run at one time (ADR 0259 item 11). Then Studio checks each of these feeds again.
15. A feed with edits, or with the result "moved", is not read. It keeps its mark, and the banner says "N feeds have edits. Open each one to select." Feeds with the result "moved" are not in the count of item 13.
16. **Show the List** opens a sheet with one row for each changed feed. A row opens its feed page.
17. The banner goes when fewer than two feeds have the result "changed".

### The Store After A Write

18. After each write of a feed, the store of ADR 0259 item 19 checks that feed again. This applies also to each feed of a change set.

### The Words

19. The words of the buttons are the words of items 5, 6, 10, 14 and 16. "Read Again" stays only on a feed with no result.
20. Each notice has the Warning color and the triangle icon (ADR 0211 item 20).

## Alternatives Considered

- One notice with all buttons in each case. Not chosen by the operator: a user with no edits sees choices that do nothing.
- A sheet that asks the questions one at a time. Not chosen by the operator: more steps for the case with no edits.
- A warning only for a newer Studio. Not chosen by the operator: the user can miss it before a write.
- Block the write of a feed from a newer Studio. Not chosen by the operator: each update of the desktop Studio stops the work in the hosted Studio.
- No action for all changed feeds. Not chosen by the operator: a second Studio falls behind often.
- The version only for Studio, and no line for a different tool. Not chosen by the operator: the user does not learn that a different app changed the feed.
- A banner for one changed feed. Rejected by the main session: the tile mark and the notice already show one feed.

## Consequences

- The answer of the check and the answer of the diff each have more keys.
- The core uses the crate `semver`, which `Cargo.lock` already holds.
- An older Studio warns about each feed that a newer Studio wrote. The warning goes after that Studio is updated, or after it writes the feed.
- The time of item 2 comes from the feed, not from the file host. A tool that does not set `lastBuildDate` gives no time.

## Invariants

- The check writes nothing to a host and changes no draft (ADR 0259 item 8). Only a button of items 5, 6 and 14 changes a draft.
- A draft with edits never loses an edit without a confirm of the user.
- Only the core compares versions and selects the case.

## Non-goals

- A version check of a feed that no check read.
- A decision from the tag of a different tool.
- An update of Studio from the notice.

## Acceptance Criteria

Mechanical:

- A core test: the check of bytes with `Music Index Studio 0.1.0-rc.33` in a Studio of version `0.1.0-rc.32` gives `newer` true. The same Studio gives false for `0.1.0-rc.32` and `0.1.0-rc.9`.
- A core test: `MSP 2.0 - Music Side Project Studio` gives `text` and null for `studio_version` and `newer`. No tag gives a null `text`.
- A core test: the check gives `draft_edited` false for a draft with no edits, and true for a draft with an edit.
- A core test: the answer of the diff gives `newer_writer` from the base bytes of the draft.
- An API test: the answer of `GET /feeds/{id}/outside` has the keys `writer` and `draft_edited`.
- A Node test: the notice model gives the two buttons of item 5 for `draft_edited` false, and the three buttons of item 6 for true.
- A Node test: the writer line of item 2 for a Studio text, a different tool and no tag.
- A Node test: the banner model gives no banner for one changed feed, and the text of item 13 for three releases.
- A Node test: **Take All New Files** selects only the feeds with the result "changed" and no edits.
- A Node test: the write of a change set asks the store to check each written feed again.
- A Node test: Review asks the confirm of item 10 when a feed has `newer_writer` true.

Visual, by the main session:

- The notices of items 5, 6 and 9 and the banner of item 13 at 1280 px and 390 px, in Light and Dark.

Human, by the operator:

- On the hosted Studio, after a write from the desktop Studio, Overview shows the banner. **Take All New Files** clears the marks of the feeds with no edits.
