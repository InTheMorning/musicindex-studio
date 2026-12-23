> Archived: superseded by [ADR 0373](../../adr/0373-editor-pages-and-fields.md) on 2026-12-23. ADR 0373 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0314: Each Group Is Its Own Block

- Status: Superseded by ADR 0373
- Date: 2026-12-05
- Owner: operator
- Accepted: 2026-12-05. The operator selected "Separate blocks, track and release" from drawings in a questionnaire.
- Source: the screenshots of task 292 in Dark, 2026-12-05, and the operator question "should it be two separate blocks instead of one block with headers?".
- Bar: opposite choice by mistake. Without this record, an agent can put the groups back into one block below a section heading (ADR 0312 and ADR 0313).
- Changes: [ADR 0312](0312-the-first-tab-of-a-release-groups-its-fields-by-what-they-describe.md) item 1. Each group of a release is a block with its heading above it (items 1 and 2).
- Changes: [ADR 0313](0313-hide-from-apps-is-in-the-feed-section-and-a-track-groups-its-fields.md) items 6 and 8. Each group of the tab Track is a block with its heading above it (items 1 and 3).
- Uses: [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) items 61 to 66 (the tiers).

## Context

ADR 0312 and ADR 0313 put the groups of a section in one block (`div.group`). The heading of each group is a row in the block. The block has the heading of the section above it.

The screenshots of task 292 show these problems:

- The tab Track shows three headings on top of each other: the tab "Track", the section heading "Track" and the group heading "This track".
- A release shows the heading of its kind (for example "EP") above the group heading "This release". The kind is also in the head of the page.
- On the same page, "Tracks" and "Feed" are different blocks, each with its heading above the block. The groups do not look the same as these sections.

## Decision

1. When a section has groups, each group is its own block. The heading of the group is above the block, with the markup of the heading of a section. The hint of the group, when it has one, is below that heading and above the block.
2. A section with groups has no heading of its own. On a release, the heading of the kind above the groups goes. The head of the page keeps the kind.
3. The groups do not change. They keep their headings, their hints, their fields and their sequence (ADR 0312 item 1 as changed by ADR 0313 item 2, and ADR 0313 item 6).
4. The section keeps its tier. The tier sequence of each page does not change (ADR 0305 items 61 to 66).
5. A section with a flat list of fields keeps one block below its heading. This applies to an album that is not a release, a publisher page and a playlist.

## Consequences

- Each heading on an editor page has one block below it.
- The tab Track starts with the heading "This track".
- The first block of a release starts with the heading "This release".

## Alternatives

- One block for each group only on the tab Track. Not chosen: the release then looks different from the track.
- Keep one block with group headings in it. Not chosen: the headings repeat on the tab Track.

## Verification

Mechanical:

- A Node test of `editor.js`: one function gives the block of a group, with the heading above the block. The renderers of the section `album` of a release and of the section `track` use it, and give no heading of their own.

Visual (a person judges these):

- A screenshot of the first tab of a release and of the tab Track at 1280 px and at 390 px in Dark: each group heading is above its own block, and no section heading is above the first group heading.
