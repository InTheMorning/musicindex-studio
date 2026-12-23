# Studio v1 Task 318: A Relay That Does Not Answer Does Not Hold A NIP-46 Wait

Decision: no ADR. This task is a defect correction. Operator choice, 2026-12-12, through the orchestrator: write this defect as a task. It is the next task after task 317 part a. [ADR 0363](../adr/0363-the-server-sign-in-and-sessions.md) items 24 to 27, 60 and 63 own the NIP-46 sign-in. This task changes none of their rules.

Status: built. The operator check after the deploy is open.

## The Defect

On 2026-12-12, relay.nsec.app accepted no TCP connection. It was the only relay of the `nostrconnect://` address of the live server. Commit 6a4ec95 replaced it in `deploy/compose.yml`. The defect in the code stays:

1. `connector::relay::connect` gives the full deadline of the exchange to `net::connect`. For a `nostrconnect://` wait, the deadline is `nip46_sessions::EXPIRY` (300 seconds). A host that drops the TCP packets thus holds the thread for a maximum of 5 minutes.
2. `relay::exchange` joins each relay thread before it returns. A relay that answers sets `stop`, but a thread that waits in `connect` does not read `stop`. Thus one hung relay delays the answer of each relay until its connect ends.
3. While the connect waits, `GET /auth/v1/nip46/{connection}` gives `{"state":"pending","error":null}`. The QR page shows the wait for 5 minutes and no error. The code `signer_unavailable` comes only at the end.

The same `exchange` runs for each request to a connected signer (`RemoteSigner` near line 438 of `crates/core/src/nip46.rs`). There, one hung relay delays each sign request until the request timeout.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Relay connection | extend | crates/core/src/connector/relay.rs | `connect` and `wait_on_relay`. Give the TCP connect and the WebSocket handshake a short limit of their own. |
| Relay exchange | extend | crates/core/src/connector/relay.rs | `exchange`. Return when one relay found the answer, and do not wait for a thread that still connects. |
| Network connect | reuse | crates/core/src/net.rs | `net::connect` takes a timeout. Give it the short limit. |
| NIP-46 client | reuse | crates/core/src/nip46.rs | `Pending::wait` and the request of `RemoteSigner` call `exchange`. Their behavior changes through `exchange` only. |
| NIP-46 sessions | reuse | crates/server/src/nip46_sessions.rs | `finish_pending` keeps a failed state with its code. |
| Relay tests | extend | crates/core/src/connector/relay.rs | The tests of `exchange` near line 700 use test relays. Add a relay address that accepts no connection. |

## Rules

1. Read `AGENTS.md`, ADR 0056 items 12 to 16, then the code of the base components.
2. Use each base component of the table. Do not make a changed copy of a component.
3. Make no network read that is new. Do not change a route, a code or a UI text.
4. A delegate does not commit. Keep temporary files out of `/tmp`. Use `target/` or `.studio-dev/`.

## Changes

1. Add a constant for the limit of the TCP connect and the WebSocket handshake of one relay. Use 10 seconds. The limit is the smaller of this constant and the time left before the deadline. After the handshake, the deadline of the exchange stays the limit of the reads.
2. `exchange` returns when an accepted event is in `found`. It does not wait for a relay thread that still connects. Each thread ends at the end of its connect limit and drops its result. If a thread cannot run in the background in `thread::scope`, use threads that are not scoped and give them owned values.
3. When no relay connects within the connect limit, `exchange` gives `Unavailable` immediately. It does not wait for the deadline. Thus a `nostrconnect://` wait with only unreachable relays fails with `signer_unavailable` after about 10 seconds, and the QR page shows the text of that code.
4. A relay that connects and then gives no answer keeps the current behavior: the wait continues until the deadline.

## Acceptance Criteria

Mechanical (each one is a Rust test):

1. `exchange` with one test relay that answers and one address that accepts no connection gives the event in less than 3 seconds. The address that accepts no connection is an unroutable address that `NetPolicy::Open` permits, for example `ws://10.255.255.1:9`. If the test machine gives an error immediately for that address, the test uses a local TCP listener that never accepts a connection.
2. `exchange` with only the address of criterion 1 and a deadline of 60 seconds gives `Unavailable` in less than 15 seconds.
3. `Pending::wait` with only the address of criterion 1 gives `Nip46Error::Unavailable` in less than 15 seconds.
4. The current tests of `relay.rs`, `nip46.rs` and the server NIP-46 tests pass without a change to what they assert.
5. `tools/gate.sh` passes.

Visual: none. The QR page shows the text of `signer_unavailable`. The operator check after the deploy: open the sign-in page, select the QR code, and wait. With the live relays the code stays open for the scan. This check needs no change of the relays.
