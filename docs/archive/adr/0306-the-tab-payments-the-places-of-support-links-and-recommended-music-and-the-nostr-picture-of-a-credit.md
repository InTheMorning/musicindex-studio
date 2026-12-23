> Archived: superseded by [ADR 0373](../../adr/0373-editor-pages-and-fields.md) on 2026-12-23. ADR 0373 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0306: The Tab Payments, The Places Of Support Links And Recommended Music, And The Nostr Picture Of A Credit

- Status: Superseded by ADR 0373
- Date: 2026-12-04
- Owner: operator
- Accepted: 2026-12-04 by the operator, through the questionnaire with drawings. Findings 77, 88 and 90 of the [UI findings](../../reviews/2026-11-23-ui-findings.md) give each operator choice.
- Technical choices: items 4, 9 and 13 are choices of the main session. The operator can change each of them.
- Bar: crosses modules (the tabs of `shell.js`, the sections of `pages.js`, the count map of ADR 0301, the track menu and the credit form). It also prevents an opposite choice by mistake: without this record, an agent keeps "Value Routes" because ADR 0305 item 46 names it.
- Changes: [ADR 0305](0305-shell-and-navigation.md) items 46 and 51. The tab "Value Routes" is "Payments" (items 1 and 2).
- Changes: [ADR 0258](0258-the-shell-and-the-editor-pages.md) item 15. The page is "Payments" (item 2).
- Changes: [ADR 0268](0268-a-track-has-its-own-support-links-and-a-feed-has-recommended-music.md) items 1, 3 and 5. The track menu has new values, and "Recommended music" is on the tab **Settings** (items 5 to 9).
- Uses: musicindex ADR 0085 R-WORD-2 (`../musicindex` commit 562689e): the section or tab of `podcast:value` is "Payments" on a release and on a track. Studio follows it and makes no word rule.
- Uses: the glossary row "Website (of a person)" of `../musicindex/docs/glossary.md` (commit 8591fb2, musicindex ADR 0087): the field of the `href` of `podcast:person` is "Website". Studio follows it and makes no word rule (item 10).
- Uses: musicindex ADR 0111 R-REQUIRED-1 to R-REQUIRED-4 and R-REQUIRED-6 (`../musicindex` commits a4c082a and eaadc30) for finding 81. The shared record owns each rule of the required mark, and this ADR adds none. The task of this ADR builds it in each form of Studio with a required field.
- Uses: [ADR 0375](../../adr/0375-undo-and-changed-fields.md) items 26, 28, 29 for the form of a proposal. [ADR 0372](../../adr/0372-artwork-and-file-fields.md) items 17 and 18 for the profile of a key. [ADR 0375](../../adr/0375-undo-and-changed-fields.md) item 39 for the counts of the tabs. [ADR 0367](../../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md).

## Context

The operator check of rc.35 on 2026-12-03 gave these findings:

- Finding 88: the tab of the `podcast:value` blocks is **Payments** on a track and **Value Routes** on a release.
- Finding 90: the tab **Credits** of a release holds "People", "Support links", "Recommended music" and "License". Only "People" is about credits.
- Finding 77: the field of the `href` of a credit is "Information address". The field "Picture address" of a credit is empty, but the Nostr profile of the key of the credit has a picture, and the row "Nostr" of the credit already shows it.

The shared records of the orchestrator give the words. The drawings of 2026-12-04 give the places and the form of the picture.

## Decision

### The Tab Payments (Finding 88)

1. The tab "Value Routes" of a release, a publisher feed and a playlist is "Payments". This changes the lists of ADR 0305 item 46 and the text of ADR 0305 item 51. The page ID `recipients` and the route names do not change.
2. Each text of Studio that names that tab or page uses "Payments". The section heading of the page is "Payments". This changes the heading of ADR 0258 item 15. The ID3 frame `TXXX:Podcast Value Routes` does not change, because it is a frame name and not a text of the screen.

### The Places Of A Release (Finding 90)

3. The section "Support links" of a release, a publisher feed and a playlist moves from the tab **Credits** to the tab **Payments**. It is below the payments.
4. The tab **Credits** of a release and of a publisher feed then holds "People" only. Items 3 and 5 apply to each feed with these sections, not only to a release. This is a choice of the main session: one place for each section on each kind of feed.
5. The sections "Recommended music" and "License" move to the end of the tab **Settings**, after the settings of each feed, in this sequence. This changes ADR 0268 item 5.
6. The support links of a track stay in the tab **Credits** of the track, because there they belong to the credit of the artist.
7. The menu "Support links" of a track has the values "Same as the release" and "Support links of this track". "Support links of this track" is the old value "Support links for this track" of ADR 0268 item 3, and "Same as the release" is the old value "Use the release support links" of ADR 0268 item 1, as ADR 0274 item 2 changed it. Each value keeps its function.
8. `pages.js` gives each new place (ADR 0318 items 30 to 41). The tiers of the moved sections keep the tier sequence of ADR 0305 item 61.
9. The count of a tab (ADR 0301 item 8) follows the new places. `fundings` counts on the tab **Payments**. `podroll` and `license` count on the tab **Settings**. This is a choice of the main session, because the count map must name the tab that shows the field.

### The Website And The Nostr Picture Of A Credit (Finding 77)

10. The field of the `href` of a credit is "Website" in each form, in the sheet of a credit and in Review. This follows the glossary row "Website (of a person)".
11. When the field "Picture address" of a credit is empty and the key of the credit has a Nostr profile with a picture, the field shows a proposal below it. The proposal has the line "From the Nostr profile:", a small picture, the address in the muted color, and the button **Use**. This is the form of ADR 0280 item 2.
12. The picture comes from the answer of `POST /nostr/resolve` of ADR 0147 item 3, which the row "Nostr" of the credit already asks for. Studio stores no profile (ADR 0147).
13. **Use** puts the address into the draft through the draft save, as ADR 0280 item 5 gives. It is one step of Undo and Redo (ADR 0227). A field with a value shows no proposal. This is a choice of the main session: the proposal fills an empty field only, as the People proposals do.
14. The proposal is an edit aid and not a feed rule (ADR 0065). The core keeps each rule of the credit, and the UI only shows the answer of the relays.

## Invariants

- No screen of Studio names the tab of `podcast:value` "Value Routes".
- No picture of a Nostr profile goes into a draft without **Use**.

## Mechanical Guards

- A Node test of `pageTabs`: the tab of `recipients` has the label "Payments" for a release, a publisher feed and a playlist.
- A Node test of `pageSequence`: "Support links" is on the tab **Payments** after the payments, and "Recommended music" and "License" are at the end of the tab **Settings**.
- A Node test of `feedTabChangeCounts`: `fundings`, `podroll` and `license` count on their new tabs.
- A Node test of the words of the track menu and of the label "Website".
- A Node test of the model of the picture proposal: a proposal for an empty field with a profile picture, and no proposal for a field with a value or a profile with no picture.
- The guard of the words (`words.test.mjs`) finds "Value Routes" in a text of the UI. This rule had an incident: finding 88.

## Visual Checks

- The tab **Payments** of a release with the support links below the payments.
- The tab **Settings** of a release with "Recommended music" and "License" at the end.
- A credit with an empty picture and a Nostr profile with a picture, before and after **Use**.
- In Light and in Dark, at 1280 px and at 390 px.

## Alternatives Considered

- The support links above the payments. Not chosen by the operator: the tab then does not start with its name.
- "Recommended music" and "License" at the start of the tab **Settings**. Not chosen by the operator: each old setting then moves down.
- A button "Use the Nostr Picture" below the field. Not chosen by the operator: it does not show the picture before the click, and it has a different look from the People proposals.

## Consequences

- The tab **Credits** of a release is shorter. A person who looked for the support links there finds them on the tab **Payments**.
- The release notes of the next candidate name the moved sections for testers.
