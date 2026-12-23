# ADR Consolidation Plan

- Date: 2026-11-14
- Owner: operator
- Rule: global `CLAUDE.md` §Consolidate A Changed Decision. The operator accepted it on 2026-11-14 (musicindex-research `df7b823`).
- Pattern: [ADR 0203](../archive/adr/0203-people.md).

## Goal

On `e3b0f6c`, `check_adr_links.py --counts .` of the `project-baseline` skill gives 11 failures of the limit check. Eleven current ADRs have more than three "Changed by" lines. This plan puts them into areas and gives one consolidated ADR to each area. The last commit removes `--skip limit` from the gate in `AGENTS.md`.

## How The Areas Are Made

Two ADRs go into one area when one changes the other, or when they have a shared changing ADR and a shared subject.

A shared changing ADR alone does not put two ADRs into one area. ADR 0135, ADR 0071, ADR 0073 and ADR 0092 each change ADRs with different subjects. With that rule, nine of the eleven ADRs make one area. That area has approximately 16,000 words and no shared subject.

A link from one area to a different area stays a link. The consolidated ADR cites the current ADR of the other area.

## The Areas

| Area | ADRs | Words | Connection | New ADR |
| --- | --- | --- | --- | --- |
| Feed files, moves and the server | 0038, 0055 | 3,356 | ADR 0105 changes the two ADRs. The two ADRs own where the files of a user are kept. | 0204 |
| Publisher feeds, announcements and grants | 0041, 0052, 0054 | 4,698 | ADR 0054 changes ADR 0041 and ADR 0052. ADR 0135 changes ADR 0041 and ADR 0054. | 0205 |
| The shell and the editor pages | 0039, 0064, 0068 | 4,574 | ADR 0068 changes ADR 0064. ADR 0071, ADR 0073 and ADR 0135 change ADR 0039 and ADR 0068. | 0206 |
| Recipients | 0027, 0091, 0095 | 5,545 | ADR 0095 changes ADR 0091. ADR 0098 and ADR 0099 change all three. All three own the recipients of a feed. | 0207 |

The links that stay between areas:

- ADR 0091 changes ADR 0039 items 1, 5 and 11. ADR 0207 cites ADR 0206 for the destinations.
- ADR 0092 changes ADR 0039 and ADR 0091. It stays current, and its "Changes:" lines point to the archive.
- ADR 0135 and ADR 0071 change ADRs in two areas. ADR 0071 stays current. ADR 0239 consolidated ADR 0135 on 2026-11-21.

## Steps

1. Add the ADR link guard to the gate with `--skip limit`. Done in `3419713`.
2. Write this plan.
3. Write one consolidated ADR for each area, in the sequence of the table. Each one has these parts:
    - The status Accepted, and an "Accepted:" line that cites musicindex-research `df7b823`.
    - One "- Supersedes:" line for each replaced ADR.
    - Each live rule of the replaced ADRs, with each change from a subsequent ADR. It makes no new decision.
    - An item map from each item of a replaced ADR to its new item.
4. In the commit of each area, move the replaced ADRs to `docs/archive/adr/`, and update `docs/README.md`, `AGENTS.md` and each current citation. Code comments keep their citations of the replaced ADRs. The item map resolves them.
5. An independent review examines each consolidated ADR before its commit.
6. The last commit removes `--skip limit` from the gate.

If a restatement needs a change of a rule, the work stops, and the orchestrator gets a report.

## Status

| Area | New ADR | Condition | Commit |
| --- | --- | --- | --- |
| Gate | — | Done | `3419713` |
| Feed files, moves and the server | 0204 | Done | `b9caddc` |
| Publisher feeds, announcements and grants | 0205 | Done | `7fc3ba6` |
| The shell and the editor pages | 0206 | Done | `ae7f363` |
| Recipients | 0207 | Done | `539f328` |
| Limit check in the gate | — | Done | This commit |

## The Areas Of 2026-11-29

The orchestrator brief of 2026-11-29 (musicindex-research `d6836ee`, `research_notes/studio/adr-consolidation-brief.md`) asks for one current ADR for each area. On `c963409`, `docs/adr/` has 223 current ADRs with 248,468 words. 27 of them have three "Changed by" lines. The table gives the counts on `c963409`.

A ChatGPT run (`gpt-6.1-sol`) read the head lines and the Decision of each ADR and gave one area to each ADR. The main session examined the count and the ADRs at the limit. Each area ADR restates the live rules of its area and makes no new decision. A link from one area to a different area stays a link.

The sequence starts with the areas that have the most ADRs at the limit. Feed check and Issues is first, because problem 1 of the [UI load pilot](../research/2026-11-29-ui-load-pilot/README.md) changes it. People is last, because [ADR 0270](../archive/adr/0270-people.md) consolidated it on 2026-11-29. [ADR 0278](../archive/adr/0278-people.md) replaced ADR 0270, and [ADR 0332](../adr/0332-people.md) replaced ADR 0278 on 2026-12-12.

| Sequence | Area | ADRs | Words | At three "Changed by" lines |
| --- | --- | --- | --- | --- |
| 1 | Feed check and Issues | 0174, 0175, 0219, 0224, 0247, 0250, 0252 | 10,040 | 0174, 0175, 0219 |
| 2 | Catalog and Overview | 0086, 0089, 0090, 0243, 0253, 0254, 0263, 0264, 0266, 0267 | 19,017 | 0090, 0253, 0254 |
| 3 | Library and file operations | 0035, 0036, 0105, 0167, 0177, 0179, 0180, 0195, 0231 | 11,096 | 0035, 0036, 0231 |
| 4 | Feed moves and retirement | 0009, 0021, 0067, 0126, 0128, 0131, 0148, 0178, 0198, 0200, 0229 | 13,218 | 0126, 0131, 0148 |
| 5 | Add and release fields | 0020, 0032, 0063, 0072, 0122, 0164, 0212, 0220, 0233, 0238, 0256, 0257, 0258, 0260, 0261 | 23,154 | 0032, 0212 |
| 6 | Tracks, audio, artwork and import | 0023, 0024, 0025, 0026, 0033, 0034, 0040, 0053, 0059, 0060, 0062, 0070, 0076, 0079, 0080, 0081, 0093, 0094, 0109, 0125, 0130, 0202 | 17,793 | 0023, 0062 |
| 7 | Vault and keys | 0003, 0013, 0018, 0078, 0104, 0142, 0235 | 4,839 | 0003 |
| 8 | Credits, Nostr and recommended music | 0074, 0075, 0112, 0169, 0185, 0268 | 5,206 | 0074 |
| 9 | Value, recipients and wallets | 0030, 0096, 0097, 0133, 0138, 0144, 0201, 0207, 0223, 0244 | 11,771 | 0223 |
| 10 | Interface components and editing | 0010, 0028, 0037, 0123, 0134, 0145, 0146, 0147, 0151, 0152, 0153, 0154, 0155, 0157, 0160, 0168, 0171, 0172, 0193, 0197, 0214, 0222, 0227 | 16,882 | 0153 |
| 11 | Shell and navigation | 0017, 0029, 0069, 0071, 0092, 0124, 0166, 0225, 0226, 0239, 0241 | 12,238 | 0029, 0226 |
| 12 | Collections and account transfer | 0005, 0014, 0149, 0176, 0183, 0242, 0262 | 5,271 | 0149 |
| 13 | Review, write and announcements | 0007, 0015, 0114, 0136, 0184, 0189, 0190, 0191, 0217, 0228, 0234, 0245, 0246, 0251, 0271 | 18,480 | 0184 |
| 14 | Core and feed identity | 0001, 0002, 0008, 0012, 0016, 0022, 0031, 0061, 0065, 0115, 0127, 0248, 0249, 0265 | 13,132 | None |
| 15 | File host connectors | 0006, 0019, 0043, 0044, 0045, 0046, 0047, 0048, 0050, 0051 | 7,466 | None |
| 16 | Server shell and sessions | 0004, 0056, 0057, 0106, 0204 | 7,514 | None |
| 17 | Live shows and connected apps | 0058, 0110, 0161, 0162, 0173, 0187, 0255 | 13,855 | None |
| 18 | Outside changes and merge | 0129, 0186, 0211, 0259, 0269 | 6,770 | None |
| 19 | Process and distribution | 0011, 0042, 0049, 0066, 0100, 0188, 0216, 0236, 0237 | 4,928 | None |
| 20 | People | 0108, 0113, 0116, 0117, 0118, 0132, 0137, 0139, 0140, 0141, 0143, 0159, 0163, 0170, 0192, 0194, 0196, 0199, 0270, 0272 | 25,798 | 0132, 0159, 0170 |

These ADRs have rules in two areas. The area ADR of the first area restates their rules, and the area ADR of the second area cites it:

| ADR | Area | Second area |
| --- | --- | --- |
| 0015 | Review, write and announcements | File host connectors |
| 0018 | Vault and keys | Interface components and editing |
| 0023 | Tracks, audio, artwork and import | Feed check and Issues |
| 0032 | Add and release fields | Tracks, audio, artwork and import |
| 0045 | File host connectors | Process and distribution |
| 0059 | Tracks, audio, artwork and import | Server shell and sessions |
| 0074 | Credits, Nostr and recommended music | People |
| 0146 | Interface components and editing | People |
| 0153 | Interface components and editing | People |
| 0185 | Credits, Nostr and recommended music | Core and feed identity |
| 0201 | Value, recipients and wallets | People |
| 0204 | Server shell and sessions | Library and file operations |
| 0214 | Interface components and editing | Process and distribution |
| 0217 | Review, write and announcements | Value, recipients and wallets |
| 0226 | Shell and navigation | People |
| 0228 | Review, write and announcements | Interface components and editing |
| 0229 | Feed moves and retirement | Review, write and announcements |
| 0231 | Library and file operations | Review, write and announcements |
| 0234 | Review, write and announcements | Catalog and Overview |
| 0245 | Review, write and announcements | Feed check and Issues |
| 0246 | Review, write and announcements | Catalog and Overview |
| 0255 | Live shows and connected apps | Review, write and announcements |
| 0257 | Add and release fields | Catalog and Overview |
| 0258 | Add and release fields | Shell and navigation |
| 0267 | Catalog and Overview | Review, write and announcements |
| 0268 | Credits, Nostr and recommended music | Feed check and Issues |

- Operator choice, 2026-11-29 (through the orchestrator): Step 3 (the code of ADR 0272) and Step 4 (the mockups of the Issues page) come first. After them, one area goes in each commit, between other work.

### Status Of The Areas Of 2026-11-29

| Area | Area ADR | Condition | Commit |
| --- | --- | --- | --- |
| Feed check and Issues | [0326](../archive/adr/0326-feed-check.md) | Done. ADR 0302 replaced ADR 0273 and ADR 0275 on 2026-12-04, and ADR 0326 replaced ADR 0302 on 2026-12-07 | `3973d12`, then the commit that adds ADR 0302, then the commit that adds ADR 0326 |
| Catalog and Overview | [0345](../archive/adr/0345-catalog-and-overview.md) | Done. ADR 0295 replaced ADR 0282 on 2026-12-03, ADR 0321 replaced ADR 0295 on 2026-12-06, and ADR 0345 replaced ADR 0321 on 2026-12-15 | the commit that adds ADR 0282, then the commit that adds ADR 0295, then the commit that adds ADR 0321, then the commit that adds ADR 0345 |
| Library and file operations | [0287](../archive/adr/0287-library-and-file-operations.md) | Done | the commit that adds ADR 0287 |
| Feed moves and retirement | [0299](../archive/adr/0299-feed-moves-and-retirement.md) | Done. ADR 0299 replaced ADR 0283 and ADR 0284 on 2026-12-03 | the commit that adds ADR 0283, then the commit that adds ADR 0299 |
| Add and release fields | [0297](../adr/0297-find-on-music-index-in-an-add-form.md) | Open. ADR 0297 replaced ADR 0233 and ADR 0238 on 2026-12-03, a part of the area | the commit that adds ADR 0297 |
| Add and release fields, the shell and the editor pages | [0318](../archive/adr/0318-the-shell-and-the-editor-pages.md) | Open. ADR 0311 replaced ADR 0258 on 2026-12-05, and ADR 0318 replaced ADR 0311 on 2026-12-05, a part of the area | `a308456`, then the commit that adds ADR 0318 |
| Tracks, audio, artwork and import | — | Open | — |
| Vault and keys | — | Open | — |
| Credits, Nostr and recommended music | — | Open | — |
| Value, recipients and wallets | — | Open | — |
| Interface components and editing | — | Open | — |
| Shell and navigation | [0277](../archive/adr/0277-shell-and-navigation.md) | Done | `54bf29a` |
| Shell and navigation, second time | [0305](../archive/adr/0305-shell-and-navigation.md) | Done | This commit |
| Collections and account transfer | — | Open | — |
| Review, write and announcements | — | Open | — |
| Core and feed identity | [0325](../archive/adr/0325-feed-types-and-feed-identity.md) | Open. ADR 0325 replaced ADR 0008 on 2026-12-07, a part of the area | the commit that adds ADR 0325 |
| File host connectors | — | Open | — |
| Server shell and sessions | — | Open | — |
| Live shows and connected apps | [0327](../adr/0327-publisher-feeds-announcements-and-show-grants.md) | Open. ADR 0303 replaced ADR 0255 on 2026-12-04, and ADR 0327 replaced ADR 0303 on 2026-12-07, a part of the area | the commit that adds ADR 0303, then the commit that adds ADR 0327 |
| Outside changes and merge | — | Open | — |
| Process and distribution | — | Open | — |
| People | [0332](../adr/0332-people.md) | Done. ADR 0278 replaced ADR 0270 on 2026-11-29, and ADR 0332 replaced ADR 0278 on 2026-12-12 | the commit that adds ADR 0278, then the commit that adds ADR 0332 |
