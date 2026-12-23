> Archived: superseded by [ADR 0386](../../adr/0386-the-inbox-and-link-requests.md) on 2026-12-23. ADR 0386 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0333: Studio Shows The Four Link States Of musicindex ADR 0143

- Status: Superseded by ADR 0386
- Date: 2026-12-12
- Owner: operator
- Accepted: 2026-12-12. The operator accepted musicindex ADR 0143 on 2026-12-12 (musicindex `1c10054`), and its R-LINKSTATE-4 item 1 binds Studio. The orchestrator session asked Studio to use the words and the marker in each place that shows a link state. It also asked Studio to decide if Studio needs an ADR. This ADR makes the Studio choices of items 2 to 9.
- Main agent choice: 2026-12-12. The search sheet keeps its three levels, with the headings of item 4. The line of a release below a page that does not list it stays (item 8). Questions To The Operator gives the open point.
- Orchestrator choice: 2026-12-12, for the question on item 8. The line "⚠ {page} does not list it yet" stays as it is. It does not become "{Role} · claim · {page} does not list it yet".
- Changes: [ADR 0117](../../adr/0117-the-page-of-a-person-finds-values-on-musicindex.md) items 4 and 6 (the headings, the notes and the type lines of the search levels). [ADR 0330](0330-an-inbox-lists-the-links-that-wait-for-your-side.md) item 8 (the summary line of a row in "To confirm"). [ADR 0331](0331-a-request-to-confirm-a-link-uses-the-contact-ways-of-the-other-feed.md) item 2 (the row of "Waiting for the other side").
- Uses: musicindex ADR 0143 R-LINKSTATE-1 to R-LINKSTATE-3 for the states, the labels, the help texts, the row text and the marker. musicindex-lib `musicindex-publisher` module `link_state` for the one copy of these words. [ADR 0345](../../adr/0345-catalog-and-overview.md) items 11 and 19 to 21 for the dot of a feed. [ADR 0234](../../adr/0234-a-new-release-is-written-with-its-pages-and-a-one-sided-link-is-reported.md) item 8 for the line of a one-sided link.
- Bar: crosses repositories, because the words come from musicindex-lib and bind five apps. It also crosses modules: the core, the search sheet and the Inbox. Without this record, an agent can write the words a second time in the UI, or change the dot of a feed into a link state.

## Terms

- A **link state** is one of the four states of musicindex ADR 0143: Confirmed, Role from the release, Claim and Name. It is a project term.
- A **feed dot** is the dot of the role of a feed in the Catalog and in a page head (ADR 0345 item 11). It is a project term.

## Context

- musicindex ADR 0143 gives four link states, a label and a help text for each state, the row text "Artist · claim", and one marker. musicindex.org uses them since musicindex `e074914`.
- Studio shows link facts in three places:
    - The search sheet of a person (ADR 0117 items 4 and 6) shows "Verified role", "Verified two-way links", "Name only", "Inferred artist" and "Unverified link". The words come from `lookupKind` and `LOOKUP_LEVELS` in `crates/api/ui/people.js`.
    - The Inbox of ADR 0330 and the section of ADR 0331 show claims. They are not built yet.
    - A release below a page shows "⚠ {page} does not list it yet" when the page does not list the release (ADR 0234 item 8).
- The feed dot of the Catalog is not a link state. It shows the role of a feed from each of its links. The words "In the credits of this feed", "Only in Studio" and "Already linked" are states of a person in Studio, not states of a link between two feeds.
- musicindex-lib has the module `link_state` in the crate `musicindex-publisher`, with `LinkState`, `label`, `help_text`, `marker` and `row_text`. On 2026-12-12 this module was not committed, and Studio pins musicindex-lib by a Git revision.

## Decision

### One Copy Of The Words

1. The core takes the label, the help text, the marker and the row text of each link state from `musicindex_publisher::LinkState`. The core gives them to the UI with each row that has a link state. The UI writes no label and no help text of a link state, and calculates no state (ADR 0332 item 70).
2. Studio pins a revision of musicindex-lib that has the module `link_state`. Until that revision exists on the remote, the work of this ADR waits. Studio makes no copy of the words.

### The Search Sheet

3. The core gives each search row its link state from the level of ADR 0117 item 4:
    - Level 1, `agreed_roles` is not empty: Confirmed.
    - Level 2, with the name match of ADR 0117 item 5: Role from the release, with the role word "Artist".
    - Level 2, with no name match: no link state. The type line stays "Feed · two-way links, no role".
    - Level 3, `two_way_link_count` is 0: Claim.
4. The sheet keeps the three levels in the same sequence. The headings and the notes are:

| Level | Heading | Note |
| --- | --- | --- |
| 1 | "Confirmed" | "The feed and its releases name each other and give the role." |
| 2 | "Two-way links" | "The feed and its releases name each other. The role comes from the release, or they give no role." |
| 3 | "Claims" | "No release names this feed back. Only the name matches." |

5. The type line of a row is the row text of its state, then the release count, as musicindex.org gives it:
    - Confirmed: "Artist · N releases" or "Label · N releases", with a filled dot.
    - Role from the release: "Artist · role from the release · N releases", with a hollow artist dot.
    - Claim: "Claim", with a hollow feed dot.

### The Help Text And The Marker

6. A type line with a link state has the help text of its state as its tooltip, and as the accessible description of its row. The dot stays hidden from a screen reader, because the words tell the state (musicindex ADR 0068 R-STATUS-1 item 4).
7. A claim row with a role word shows the hollow dot in the entity color of the role, the role word, then "· claim" in the muted text color. An example is "Label · claim". The Inbox rows of ADR 0356 item 8 and the rows of ADR 0331 item 2 use this form. Each of these rows has the label "Claim" in its view model.

### Not Changed

8. The line "⚠ {page} does not list it yet" of ADR 0234 item 8 stays. It names the side that must act, as the Inbox heading "To confirm" does.
9. The feed dot of ADR 0345 items 11 and 19 to 21 stays. It is the role of a feed, not the state of one link. The words of a person in Studio, such as "Only in Studio" and "Already linked", stay.

## Acceptance Criteria

Mechanical:

- A core test gives the link state of item 3 for a row of each level, and no state for a level 2 row with no name match.
- A core test gives the label, the help text and the row text from `musicindex_publisher::LinkState`, not from a Studio string.
- A Node test gives the headings and the notes of item 4, and the type lines of item 5.
- A Node test of the Inbox view model gives the label "Claim" and the row text "Label · claim" for a claim of the role label (musicindex ADR 0143, check 3).

Visual:

- The search sheet with a row of each level, in the dark and the light theme. The tooltip of a type line shows the help text.
- A claim row of the Inbox: the hollow dot, the role word and the muted word "claim" are readable in the two themes.

## Consequences

- Studio, musicindex.org and Rainbrook use the same words for the same state.
- The search sheet and the Inbox wait for a pushed revision of musicindex-lib with `link_state`.
- A change of a word in musicindex-lib reaches Studio with the next pinned revision.

## Options Not Chosen

- A copy of the words in `people.js`. Not chosen: `link_state` is the one copy (global rule "Reuse Base Components Before New Code").
- One level for each of the four states in the search sheet. Not chosen: a level 2 row with no name match has no state, and a search row is a feed, not a name with no feed. Thus no row has the state Name.
- The word "Claim" in place of the line of item 8. Not chosen now: ADR 0234 has three "Changed by" lines, and the line tells the user which side must act. The operator can select it later.

## Questions To The Operator

None. The question on item 8 is closed: the line stays as it is.
