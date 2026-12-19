# Studio v1 Task 355: A Live Item Has An Alternate Enclosure For Its Stream

Source: the alternate sources research of the orchestrator session, item 5 (`musicindex-research` commit `b8aa523`), accepted by the operator on 2026-12-18.

Decisions: [ADR 0353](../adr/0353-a-live-item-has-an-alternate-enclosure-for-its-stream.md) items 1 to 10. [ADR 0161](../adr/0161-a-live-item-needs-a-stream-and-a-content-link-is-recommended.md) gives the main stream. [ADR 0033](../adr/0033-a-lossless-import-gives-an-mp3-enclosure.md) gives the alternate enclosure model. [ADR 0012](../adr/0012-lossless-tree-with-a-typed-model.md) gives the bytes of an element with no change. [ADR 0328](../adr/0328-a-feed-grant-lets-an-app-manage-the-live-items-of-a-feed.md) gives the granted write, and [ADR 0065](../adr/0065-the-core-applies-each-feed-rule.md) gives the core.

Priority: after the commits of the UI check work of musicindex ADR 0148. The main session reviews and commits the task.

Status: built. The full gate passed.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Alternate enclosure model | reuse | crates/core/src/feed/enclosures.rs | `AlternateEnclosure` with `media_type`, `default` and `sources`. |
| Source model | reuse | crates/core/src/feed/elements.rs | `Source` with `uri` and `content_type`. |
| Live item model | reuse | crates/core/src/feed.rs | `LiveItem` near line 873. Its `item` holds `enclosure` and `alternate_enclosures`. |
| Live item rules | extend | crates/core/src/live.rs | Add one public function for ADR 0353 items 2 to 7 near `problems`. Put its unit tests in the `tests` module of the file. |
| Editor save | extend | crates/core/src/pipeline.rs | `replace_model` near line 2740. It runs the steps `apply_op3` and `apply_pub_date_time` with `current` and `sent`. Add the step for each live item of `sent`, with the live item of `current` that has the same key. |
| Granted create and patch | extend | crates/core/src/pipeline.rs | `create_granted_item` near line 7221 and the patch path that calls `LiveItemPatch::apply`. Call the same function after the fields apply. |
| Pipeline tests | extend | crates/core/tests/pipeline.rs | The live item tests of ADR 0161 give a hosted feed with a live item. |
| Corpus round trip | reuse | crates/core/tests/corpus.rs | It proves item 8 for each feed with no edit. Do not change it. |

## Rules

1. Read `AGENTS.md` and ADR 0353. Then read ADR 0161, ADR 0033 and ADR 0328 item 6.
2. Use each base component of the table. Do not make a changed copy of a component.
3. The rule is in `studio-core` only. No UI file changes. No feed rule in the UI (ADR 0065).
4. Do not change an ADR. Do not make an architecture decision. If the ADR gives no answer, stop and report.
5. A delegate does not commit and does not stage. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`, and delete them at the end.
6. Follow the shared Rust skill `~/.agents/skills/rust-dev`. Write each comment in Simplified Technical English (`~/.agents/skills/asd-ste100/SKILL.md`).

## Work

1. In `live.rs`, add `pub fn keep_stream_alternate(before: Option<&LiveItem>, live: &mut LiveItem)`. `before` is the live item before the save, or `None` for a new live item.
   - When `before` is equal to `live`, the function changes nothing (item 8).
   - When the enclosure has no address that is not blank, the function changes nothing. ADR 0161 refuses the write later.
   - When the address of the stream changed, each `podcast:source` of the live item at the address of `before` gets the new address, and its alternate enclosure gets the type of the enclosure (item 3).
   - When only the type changed, each alternate enclosure with a source at the stream address gets the new type (item 4).
   - When no alternate enclosure has a source at the stream address, add a new entry at index 0: the type of the enclosure, `default` `"true"` and one source with the address. Each other attribute is empty (items 2, 5 and 7).
   - The first alternate enclosure with a source at the stream address gets `default` `"true"`. Each other alternate enclosure gets `default` `None` (item 6).
   - Compare addresses as exact text.
2. In `replace_model`, call the function for each live item of `sent`, after `adopt`. `before` is the live item of `current` with the same key, or `None`.
3. In the granted create and the granted patch, call the function after the fields apply. `before` is `None` for a create, and the live item before the patch for a patch.
4. Unit tests in `live.rs` for each check of ADR 0353 "Mechanical", first bullet.
5. Tests in `crates/core/tests/pipeline.rs` for the second and third bullets of ADR 0353 "Mechanical". Use the hosted feed of the ADR 0161 tests. Examine the written XML: the alternate enclosure, its `podcast:source`, the plain `enclosure` and the `podcast:contentLink`.

## Acceptance criteria

Mechanical:

1. The unit tests of Work item 4 pass.
2. The pipeline tests of Work item 5 pass.
3. `crates/core/tests/corpus.rs` passes with no change.
4. `tools/gate.sh` passes.

Visual: none. The task changes no UI. Review shows the new element with the diff of ADR 0007.
