> Archived: superseded by [ADR 0380](../../adr/0380-live-shows-playlists-and-podcasts.md) on 2026-12-23. ADR 0380 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0323: A Live Item Has A Socket.IO And A Music Index Live Value

- Status: Superseded by ADR 0380
- Date: 2026-12-07
- Owner: operator
- Accepted: 2026-12-07 by the operator. In the questionnaire with drawings, the operator selected "Two tags, Socket.IO first", `protocol="musicindex"`, and "Studio page and grant".
- Technical choices: items 2, 3, 6, 7, 9, 11 and 12 give details that the drawings did not show. They are choices of the main agent session. The operator did not receive them as a question. The operator can change each of them.
- Changes: [ADR 0303](0303-publisher-feeds-announcements-and-show-grants.md) items 38, 45 and 48. A live item can have more than one `podcast:liveValue`. [ADR 0110](0110-a-connected-app-signs-each-request-with-its-own-key.md) items 23 and 26. The route that removes a live value can name one protocol, and the check of item 26 applies to each value.
- Uses: [ADR 0173](0173-a-live-show-problem-shows-at-its-field.md) for the place of a warning. [ADR 0161](0161-a-live-item-needs-a-stream-and-a-content-link-is-recommended.md) for the level of a warning.
- Bar: crosses repositories (Studio, the app client, musicindex-live-publisher, Stophammer and the apps). The feed order is difficult to change after apps read it. Without this record, an agent can put the Music Index value first, and older apps then lose the live value.

## Context

The request: a live item must hold a Socket.IO endpoint and a Music Index endpoint. Podcasting 2.0 apps must keep the Socket.IO endpoint. Newer apps must be able to use the Music Index endpoint first.

Facts on 2026-12-07:

- Studio models one `podcast:liveValue` for each live item (`crates/core/src/feed.rs`, `LiveItem::live_value`). The page of a live show has one address field and one protocol field (`crates/api/ui/editor.js`, section "Live value").
- A show grant sets or removes that one value. `PUT /app/v1/shows/{grant_id}/live-value` takes `uri` and `protocol`. `DELETE` on the same route removes the value (`crates/app-client/src/wire.rs`).
- The Podcast Index parser `partytime` reads the first `podcast:liveValue` of a live item that it can parse, with any protocol (`partytime/src/parser.rs`, `children_named("podcast:liveValue").iter().find_map(...)`).
- musicindex-live-relay names Socket.IO as its compatibility transport (its `README.md`, section "RSS `podcast:liveValue`"). HitIt and The Split Kit write only `protocol="socket.io"`.
- Stophammer ADR 0064 stores one `live_value_uri` and one `live_value_protocol` for each live item.
- No repository defines a live value protocol with the name `musicindex` yet.

## Decision

### The Feed

1. A live item can have more than one `podcast:liveValue`. Each one has its own `protocol`.
2. When Studio writes a live item, the values are in this sequence: the `socket.io` value first, then the `musicindex` value, then each other value in the sequence of the draft. Studio sets this sequence at each write. The user does not set it.
3. A live item has a maximum of one value for each protocol. When a feed from outside has two values with one protocol, Studio keeps both, and the page edits the first.
4. A Podcasting 2.0 app uses the first value, so it gets Socket.IO. An app that knows `musicindex` selects the value with that protocol, and uses the `socket.io` value when the item has no `musicindex` value.
5. The protocol name of the Music Index value is `musicindex`. The repository that serves the endpoint defines what the endpoint sends. Studio does not depend on it.

### The Live Show Page

6. The section "Live value" of a live show has two fields:
    - **Socket.IO address**: the `uri` of the `socket.io` value.
    - **Music Index address**: the `uri` of the `musicindex` value.

    An empty field removes its value from the draft at the next write. The page shows a value with another protocol as a row with its protocol, its address and the button **Remove**. The page has no field for a new value with another protocol.
7. A `musicindex` value with no `socket.io` value gets a warning at the field **Socket.IO address** (ADR 0173): "Podcasting 2.0 apps use only the Socket.IO address. Add it too." The warning does not stop the write (ADR 0161 level).
8. The check of each value (address length, protocol length, no control character) applies to each value, as before.

### The Show Grant

9. A grant covers the set, the change and the removal of each `podcast:liveValue` of its live item. This replaces "`podcast:liveValue`" in ADR 0303 items 45 and 48.
10. `PUT /app/v1/shows/{grant_id}/live-value` sets or changes the value of the protocol in the body. It does not change a value with another protocol. An app sets the two values with two requests.
11. The body of `DELETE /app/v1/shows/{grant_id}/live-value` can have a `protocol`. With a `protocol`, the route removes only the value of that protocol. With no `protocol`, it removes each value, as before. An app that pairs before this ADR thus keeps its behavior.
12. ADR 0110 item 26 applies to each value: the origin of each `uri` is the origin of the grant. The `app-client` crate gets the optional `protocol` of item 11 and keeps its other calls.

### Other Repositories

13. Studio does not change another repository. The main session sends these points to the orchestrator:
    - musicindex-live-relay or musicindex: define the endpoint and the payload of the protocol `musicindex`.
    - musicindex-live-publisher: set the two values at the start of a show, with two requests.
    - Stophammer ADR 0064: store each value of a live item, or select one by a rule of its own.
    - HitIt: the text "Copy feed tag" can give the two tags, Socket.IO first.
    - Apps such as Rainbrook: select `musicindex` first, then `socket.io`.
    - musicindex glossary: the term "Music Index address" of a live value.

## Consequences

- An app that reads only the first value keeps Socket.IO. A newer app gets the Music Index value with no change for older apps.
- A feed with the Music Index value only puts it first. An older app then has no Socket.IO value. Item 7 warns about this.
- The draft model changes from one value to a list. The diff and Review show each value as a separate element.
- A paired app needs no change to keep its present behavior.

## Checks

- A core test: a draft with the values `musicindex`, `sse` and `socket.io` gives a written file with `socket.io`, `musicindex` and `sse`, in that sequence.
- A core test: a feed with two `socket.io` values reads and writes both, and the edit changes the first.
- An API test: a granted `PUT` of a `musicindex` value keeps the `socket.io` value. A granted `DELETE` with `protocol` removes only that value. A `DELETE` with no `protocol` removes each value.
- An API test: a granted `musicindex` value on a different origin gives 400 `live_value_invalid`.
- A UI test: the view model of the section "Live value" gives the two fields, the rows of other protocols, and the warning of item 7.

## Alternatives

- One `podcast:liveValue` and a `podcast:txt` with the Music Index address. Not chosen: the operator selected two tags. A `podcast:txt` is free text, and it is a less clear place for an address.
- The SSE address of the relay with `protocol="sse"`. Not chosen: an app cannot tell a Music Index endpoint from another SSE server.
- The Music Index value first. Not chosen: a Podcasting 2.0 app then gets a protocol that it does not know.
- The grant sets only the Socket.IO value. Not chosen: the operator selected "Studio page and grant", so musicindex-live-publisher can set the two values.
