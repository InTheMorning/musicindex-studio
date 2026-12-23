> Archived: superseded by [ADR 0371](../../adr/0371-tracks-audio-files-and-dates.md) on 2026-12-23. ADR 0371 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0310: The Time Of A Date Field Is Two Select Menus

- Status: Superseded by ADR 0371
- Date: 2026-12-05
- Owner: operator
- Accepted: 2026-12-05. The operator selected "Two menus" from three drawings.
- Source: finding 112 of the [UI findings](../../reviews/2026-11-23-ui-findings.md).
- Bar: opposite choice by mistake. ADR 0093 item 1 asks for the native `datetime-local` field. Without this record, an agent can put that field back.
- Changes: [ADR 0093](0093-dates-and-times-use-a-picker-in-local-time.md) item 1. The date keeps the native picker, and the time is two select menus.
- Uses: [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md) (no picker library) and ADR 0093 items 2 to 5 (local time, the zone hint, the buttons and the RFC 3339 text).

## Context

On 2026-12-05 the operator said that the date picker of the Linux app does not let them set the time. The Linux app shows the UI in WebKitGTK.

The main session examined the native `datetime-local` field in WebKitGTK on a private display:

- The popup of the field is a calendar. It has no time part.
- In the time part of the box, a digit replaces the hour. The second digit replaces it again, and the focus does not go to the minutes. **Tab** does not move to the minutes, and **P** does not set PM.
- A plain field with no Studio code has the same faults. Thus the cause is WebKitGTK, not `DateTimeField`.

A native select menu works in each app engine and on a phone.

## Decision

1. `DateTimeField` in `crates/api/ui/app.js` has a native `<input type="date">` for the date, and two select menus for the time: the hour and the minute. The date input and the two menus share one row when the row has the width. No file of `crates/api/ui/` has a `datetime-local` field.
2. The hour menu has 24 entries in the hour format of the browser, for example "1 PM" or "13". The minute menu has the entries 00 to 59. When the field has no date, the two menus are off and show "--". When the user selects a date and the field has no time, the time is 00:00.
3. Each menu has the name of the field and its part, for example "Publication date: hour", and the zone hint describes it.
4. ADR 0093 items 2 to 11 do not change. The field has the precision of one minute, and the UI sends RFC 3339 text with the offset of the selected date.

## Consequences

- The user selects the time from two lists on each system, with the mouse or with the keys of a select menu.
- The date input keeps the calendar of the system, and the phone keeps its date picker.
- A phone shows a list for the hour and a list for the minute, and not its own time wheel.

## Alternatives

- A typed time, such as "1:20 PM", that Studio reads. Not chosen: the operator selected the menus. A typed time can give a typing error.
- A Studio popup with a calendar and a time list. Not chosen: it is the most work, and it replaces the phone pickers that work.
- Keep `datetime-local` and add a menu only in the Linux app. Not chosen: two forms of one field in different apps need two checks.

## Verification

- `crates/api/ui-tests/datetime.test.mjs` examines the parts of a value and the value from its parts (items 1 and 2) and the entries of the two menus (item 2).
- The same file refuses a `datetime-local` field in `crates/api/ui/`, and a date input that is not in `DateTimeField` (item 1).
- Item 3 and the row of item 1 are visual checks. The main session examined them in WebKitGTK at 1280 px and 390 px, in Light and Dark, on 2026-12-05.
