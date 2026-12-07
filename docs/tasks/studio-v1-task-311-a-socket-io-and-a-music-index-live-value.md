# Studio v1 Task 311: A Socket.IO And A Music Index Live Value

Decision: [ADR 0323](../adr/0323-a-live-item-has-a-socket-io-and-a-music-index-live-value.md). Read it first. It owns each rule of this task.

Status: done. ChatGPT (`gpt-6.1-sol -e medium`) made the change. The main session examined the diff, ran the checks and examined the screenshots.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Live item model | extend | crates/core/src/feed.rs | `LiveItem::live_value` becomes a list, as `content_links` is. |
| List read and write of the model | reuse | crates/core/src/feed/sync.rs | `read_list` and the list sync already keep the sequence and the unmodeled attributes. |
| Live value element | reuse | crates/core/src/feed/elements.rs | `LiveValue` keeps `uri` and `protocol`. |
| Live value checks | extend | crates/core/src/live.rs | `check_live_values` checks each value. Add the warning of ADR 0323 item 7. |
| Review element table | extend | crates/core/src/review.rs | The diff shows each value as a separate element. |
| Show grant changes | extend | crates/core/src/grant.rs | Set one protocol, remove one or each protocol. |
| App routes | extend | crates/api/src/routes.rs | `put_show_live_value` and `delete_show_live_value`. |
| App client | extend | crates/app-client/src/wire.rs | Optional `protocol` in the remove body. |
| Live show page | extend | crates/api/ui/editor.js | The section "Live value" gets two fields and rows. |
| Live show view model | extend | crates/api/ui/live.js | The fields, rows and warning come from a function that a UI test can reach. |

## Changes

1. **Model.** Change `LiveItem::live_value: Option<LiveValue>` to `live_values: Vec<Entry<LiveValue>>`, read with `read_list`. Update each user in `crates/core`, `crates/api` and `crates/api/ui`.
2. **Stored drafts.** A draft in the collection that has the old JSON field `live_value` must still load, with its value as the one entry of the list. Use the method that the collection already uses for a changed draft shape (a schema migration, or a serde default). Add a test that loads the old shape.
3. **Sequence (ADR 0323 item 2).** When Studio writes a live item, the `socket.io` value is first and the `musicindex` value is second. Each other value follows in the sequence of the draft. Put the sort in the core, at one place that each write passes (the model to XML sync or the write step). The sort is stable.
4. **Edit of a protocol (items 3 and 6).** Add core functions that set, change or remove the value of one protocol: they change the first entry with that protocol, add an entry when there is none, and remove only that entry. The live show page and the grant use them.
5. **Checks (items 7 and 8).** `check_live_values` checks each value. Add a live show warning when a live item has a `musicindex` value and no `socket.io` value, with the text "Podcasting 2.0 apps use only the Socket.IO address. Add it too." Give it the field of the Socket.IO address, as the other live show problems (ADR 0173). It does not stop the write.
6. **Grant (items 9 to 12).** `GrantChange::SetLiveValue` changes only the value of its protocol. `GrantChange::RemoveLiveValue` gets an optional protocol: with one, it removes only that value; with none, it removes each value. The coverage check of the grant accepts a change of each live value. The origin check of ADR 0110 item 26 applies to each value.
7. **App routes.** `DELETE /app/v1/shows/{grant_id}/live-value` accepts an optional `protocol` in its body. `PUT` is unchanged in its body. In `crates/app-client`, `GrantKeyRequest` for the remove gets `#[serde(skip_serializing_if = "Option::is_none")] protocol: Option<&str>`, and the client gets `remove_live_value_of(grant_id, protocol)`. `remove_live_value(grant_id)` keeps its behavior. `Show::live_value` in `wire.rs` stays for compatibility, with the first value. Add `live_values` with each value.
8. **Live show page.** The section "Live value" in `crates/api/ui/editor.js` has two text fields: **Socket.IO address** and **Music Index address**. An empty field removes its value. Each value with another protocol shows as a row with its protocol, its address and the button **Remove**. The warning of item 5 shows at the Socket.IO field. Remove the old fields "Live value address" and "Live value protocol" and the button **Remove the Live Value**. Put the logic in `crates/api/ui/live.js` as a function that gives the fields, the rows and the warning.
9. **User guide.** Correct the page of the user guide that describes the live value of a live show (find it with `grep -rn "live value" docs/user-guide`). It names the two fields and says that Studio writes the Socket.IO value first.

## Constraints

- Write comments, UI texts and guide text in ASD-STE100 Simplified Technical English: `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Follow `~/.agents/skills/rust-dev` for Rust.
- Use the existing CSS classes of the live show page. Do not add CSS.
- Check each changed UI file as a `.mjs` copy with `tools/node --check`.
- Do not change a file outside this repository.
- If a rule of ADR 0323 cannot be built as written, stop and report. Do not make an architecture decision.
- The agent does not commit and does not stage.

## Acceptance Criteria

Mechanical:

- Core test: a draft with the values `musicindex`, `sse` and `socket.io` writes them as `socket.io`, `musicindex`, `sse`.
- Core test: a feed with two `socket.io` values reads and writes both, and the edit of `socket.io` changes the first.
- Core test: an old draft JSON with `live_value` loads as a list with that one value.
- Core test: the warning of item 5 shows for `musicindex` alone, and not when `socket.io` is there.
- API test: a granted `PUT` of a `musicindex` value keeps the `socket.io` value.
- API test: a granted `DELETE` with `protocol` removes only that value. A `DELETE` with no `protocol` removes each value.
- API test: a granted `musicindex` value on another origin gives 400 `live_value_invalid`.
- App client test in `crates/app-client/tests/protocol.rs`: the remove body has `protocol` only when it is given.
- UI test: the function of change 8 gives the two fields, the rows of other protocols and the warning.
- `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check` and `tools/node --test crates/api/ui-tests/*.test.*` pass.

Visual, by the main session with screenshots:

- The section "Live value" shows **Socket.IO address** and **Music Index address**, at 1280 px and 390 px.
- A Music Index address with an empty Socket.IO address shows the warning at the Socket.IO field.

## Report

The changed files, the method of change 2, the place of the sort of change 3, the test names and their output, and `git status --short`.

## Implementation checks

- Change 2: a serde `alias` and a function that reads the old `live_value` object, or null, as a list with zero or one entry. The core test `old_draft_live_value_json_loads_as_one_list_entry` loads the old shape.
- Change 3: the sort is in `LiveItem::write_fields` in `crates/core/src/feed.rs`. Each model to XML sync uses it. The sort is stable.
- The live show page saves a live value through the draft route `PUT /feeds/{id}/live-items/{guid}/live-value`. The route uses the core functions of change 4. Review waits until a change of this route is saved.
- The main session ran `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and the UI tests: all passed, with 1,264 UI tests.
- Screenshots of a served Studio are in `.studio-dev/task311/shots/`. At 1280 px and 390 px, the section "Live value" shows **Socket.IO address**, **Music Index address**, the warning at the Socket.IO field, and an `sse` row with **Remove**. The warning goes away after a Socket.IO address is added. `$edges()` found no defects.
