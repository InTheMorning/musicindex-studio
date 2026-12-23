> Archived: superseded by [ADR 0383](../../adr/0383-catalog-and-overview.md) on 2026-12-23. ADR 0383 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0344: One Menu Adds A Group Of Releases To An Artist Page

- Status: Superseded by ADR 0383
- Date: 2026-12-15
- Owner: operator
- Accepted: 2026-12-13 by the operator, through the questionnaire of finding 171 of the [UI findings](../../reviews/2026-11-23-ui-findings.md). The operator selected one dropdown, as the file host dropdown of [ADR 0337](0337-one-file-host-dropdown-in-the-start-sheet-and-arrow-keys-in-each-menu.md).
- Technical choices: items 5 and 6 are choices of the main session. The operator did not receive them as a question.
- Changes: [ADR 0322](0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) item 16. Items 1 to 6 of this record replace the two actions of a group heading.
- Changed by: [ADR 0350](../../adr/0350-one-found-list-in-the-card-and-a-feed-that-needs-a-step-in-the-page-search-and-the-menu.md) items 12 to 15, on 2026-12-15. The menu has the section "Needs a step first" before the separator. With no item, it shows "No artist page that Studio can write."
- Uses: [ADR 0322](0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) item 14 for the name comparison and item 15 for the groups. [ADR 0257](../../adr/0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) item 2 for a page that Studio can write. [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) item 139 for the arrow keys of a menu.
- Bar: opposite choice by mistake. Without this record, an agent keeps the button and the select menu of ADR 0322 item 16, which give the same page two times.

## Context

The heading of a group of "No artist yet" has two actions (ADR 0322 item 16). When a writable artist page has the name of the group, the heading shows the button **Use {page name}**. The select menu "Use an artist page" lists each writable artist page, and this includes the page of the button. On 2026-12-13 the group "HeyCitizen" had only one artist page, so the two controls gave the same choice. The button also replaced **Make an Artist Page**, so the heading had no way to make a new page (finding 171).

## Decision

1. The heading of a group has one button, **Add to an Artist Page**. It opens one menu, with the shared control `MenuControl`.
2. A writable artist page can have the name of the group, with the comparison of ADR 0322 item 14. Then that page is the first item of the menu. The item has the second line "Same name as these releases".
3. The other writable artist pages of the collection follow, in the sequence of their names. The page of item 2 does not show a second time.
4. After a separator, the last item is **Make an Artist Page**. It opens the sheet "Make a new artist page" with the name of the heading. **Make the Page** makes the page, then sets it as the artist of each release of the group.
5. A page item sets that page as the artist of each release of the group. The change goes into the open change set of the Catalog, as before.
6. The group "No artist name" has the same menu with no item of item 2. With no writable artist page, the menu has only **Make an Artist Page**.

## Alternatives Considered

- Keep the button and remove the page from the select menu. Not chosen by the operator: the heading still has no way to make a new page when the button shows.
- Two buttons, **Use {page name}** and **Make an Artist Page**, with the select menu. Not chosen by the operator: three controls in one heading.

## Consequences

- A group heading has one control in place of two or three. A narrow window has more space for the group name.
- A page with the name of the group is one click further away: the user opens the menu first.

## How This Decision Is Checked

Mechanical:

- A Node test: the menu model of a group with a writable page of the same name gives that page first, with the line "Same name as these releases". The other pages follow, and then a separator and **Make an Artist Page**. The page of the same name shows one time.
- A Node test: the menu model of the group "No artist name" has no item with the line "Same name as these releases".
- A Node test: the menu model with no writable artist page has only **Make an Artist Page**.
- A Node test: the UI has no text "Use an artist page".

Visual, from agent screenshots at 1280 px in the dark and the light theme, and at 390 px:

- The heading of a group shows one button. The open menu shows the first item, the separator and **Make an Artist Page**.
