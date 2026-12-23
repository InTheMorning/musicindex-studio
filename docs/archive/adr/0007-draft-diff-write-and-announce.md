> Archived: superseded by [ADR 0369](../../adr/0369-review-and-write.md) on 2026-12-23. ADR 0369 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0007: Draft, Diff, Write And Announce

- Status: Superseded by ADR 0369
- Date: 2026-10-22
- Owner: operator
- Changed by: [ADR 0054](0054-live-items-connected-apps-and-show-grants.md) item 18 adds one exception to the invariant: a change that a show grant of the user covers.
- Changed by: [ADR 0370](../../adr/0370-changes-from-outside-and-merges.md) items 31, 32, 35 and 45, on 2026-12-23. It restates the change of the archived [ADR 0288](0288-studio-takes-each-change-from-outside-at-the-start.md) items 1 to 4, on 2026-12-02. At the start, a draft with edits moves to the hosted file by a merge with no field that both sides changed (item 6).
- Changed by: [ADR 0366](../../adr/0366-file-hosts-and-uploads-by-hand.md) items 13, 18 and 23, on 2026-12-23. It restates the change of the archived [ADR 0293](0293-a-file-host-for-an-upload-by-hand.md) items 13, 19 and 21, on 2026-12-03. For a `manual` file host, the check of the live file and the snapshot occur before the save of the feed file.

## Context

An incorrect feed reaches listeners and indexes quickly.
A hosted file can change outside Studio, for example by a different tool or by hand.
Stophammer reads podpings. It has no route that sends a podping for an editor.

## Decision

1. The user edits a draft. A draft does not change the hosted file.
2. Before a write, Studio shows a diff between the draft and the live file.
3. Studio writes only if the live file has not changed since it was read ([ADR 0365](../../adr/0365-file-host-connectors.md)). If it changed, Studio shows the conflict and does not write.
4. Before each write, Studio keeps a snapshot of the live file. The user can roll back to a snapshot.
5. After a write, Studio sends a podping and a Podcast Index pubnotify. A setting turns each one off.
6. When Studio reads a feed from its host, a draft with no edits moves to the file that Studio read. A draft has no edits when its bytes are the bytes of its base, and it has no host operation, feed move, draft file or show grant. Each other draft keeps its base, and item 3 stops its write. The [human test of `0.1.0-rc.17`](../../reviews/2026-11-05-rc17-human-test-findings.md) gave this item: Read Again left a stale draft, and Review examined the earlier bytes.

## Alternatives Considered

- Each save writes the live file. Rejected: an error reaches listeners with no review.
- Manual announce buttons only. Rejected: artists forget to announce, and indexes then show old data.

## Consequences

- Studio needs a podping sender. The method (its own Hive account, or a hivepinger service) is not decided.
- Snapshots use storage. A retention limit is necessary.

## Invariants

- No write occurs without a diff that the user has seen, or a change that a show grant of the user covers ([ADR 0054](0054-live-items-connected-apps-and-show-grants.md)).
- A snapshot is not changed after it is made.
