> Archived: superseded by [ADR 0379](../../adr/0379-the-page-of-a-person.md) on 2026-12-23. ADR 0379 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0159: A Person Can Link To A Page On Music Index

- Status: Superseded by ADR 0379
- Date: 2026-11-08
- Owner: operator
- Accepted: 2026-11-08 by the operator, from the mockups of the questionnaire.
- Revised: 2026-11-08 by the operator, through the orchestrator session. Item 12 adds the pages to the export of the people.
- Amended: 2026-11-10 by the operator, through the questionnaire, after the human check of rc.21 step 11. The page of Matt Finlay gave the wallets of Podcast Index and of a different person as suggestions. Items 13 to 15 select the wallets. The test of a match in item 13 is a choice of the planning model.
- Changed by: [ADR 0163](0163-one-sheet-finds-and-links-a-page-on-music-index.md). Items 4 and 5: "Link to an Artist or Label Page" opens the sheet of **Find on Music Index**, and a result makes the link in the sheet "From Music Index".
- Uses: [ADR 0132](0132-a-person-can-be-part-of-many-artists-and-labels.md), [ADR 0374](../../adr/0374-interface-components.md), [ADR 0116](0116-the-page-of-a-person-has-save-and-discard.md), [ADR 0372](../../adr/0372-artwork-and-file-fields.md).
- Changes: [ADR 0132](0132-a-person-can-be-part-of-many-artists-and-labels.md) items 5 and 6, the select menu of a link.
- Changes: [ADR 0108](0108-people-data-at-rest-stays-plain.md) item 6, which this record examines.
- Changed by: [ADR 0182](0182-the-page-of-a-person-starts-with-its-links-and-has-a-nickname.md). Items 8 and 15: the button of a page suggestion is **Add**.
- Changed by: [ADR 0196](0196-a-person-keeps-a-list-of-pictures-and-websites-with-a-default.md). A page value that is not in the list of the person shows with **Add**, and the default does not change.

## Context

A person could link only to an artist or label feed of the collection. A collaborator frequently has a page that is not in the collection: an artist feed on Music Index that a different person writes. That page gives a picture, a website, a Nostr key and wallets, and they change over time. Studio did not show these changes on the person.

## Decision

### Two Kinds Of Link

1. A link to a feed of the collection stays as ADR 0132 gives it. The details of the person go to that page, through the credit sheets of ADR 0118.
2. A read-only link goes to an artist or label feed on Music Index that is not in the collection. The details of that page come to the person as suggestions. Studio writes nothing to that feed.
3. A read-only link keeps the feed GUID and the title of the page with the person. Studio does not add the feed to the collection. Releases and the left panel do not change.

### The Picker

4. "Link to an Artist or Label Page" opens one sheet in the layout of ADR 0145. The sheet has the search field of Music Index, with the field list of ADR 0154, and the results that are artist and label feeds. A fold below it holds the artist and label pages of the collection.
5. A result that is a feed of the collection makes a link of item 1. Each other result makes a read-only link. A row of the person shows "read only" for a read-only link.
6. A selection is a pending change until Save (ADR 0116).

### The Suggestions

7. When the page of a person opens, Studio reads each read-only link on Music Index, with no request before the page opens (ADR 0147). It stores no result.
8. A value of the page that is different from the person shows as a suggestion at its field. An example is "New picture on "Ann Bell Music"" with "Use", the button of the suggestions of ADR 0113 at the same fields. "Use" is a pending change until Save.
9. The values are the picture, the website, the Nostr key and the wallets of the page. A wallet suggestion uses the sheet "Add a Wallet" (ADR 0141).
10. With no answer from Music Index, the page shows no suggestion and no error. A link to a feed that Music Index no longer knows shows the note "Music Index does not know this page now".

### The Examination Of ADR 0108

11. ADR 0108 item 6 asks for this examination, because a read-only link keeps data that the feeds of the user do not give. The result: the People data stays plain at rest. The new data is a public feed GUID and its title, and it holds no secret (ADR 0108 item 2). The text of ADR 0108 item 3 stays.

### The Export

12. The export of the people (ADR 0098 item 24) gives each read-only link of a person with its feed GUID, its title and the time of the link. A save keeps the time of each link that stays. The account archive of ADR 0262 holds the pages because it holds the collection.

### The Wallets Of A Page

13. A wallet of a page matches when the name of its recipient is the same as one of these names:
    - the name of the person
    - a credit name of the person
    - the title of the page

    The test ignores case, spaces and punctuation.
14. The suggestions show each wallet that matches, with the name of its recipient and the title of the page.
15. The other wallets of the page are in a closed fold, "N other recipients on TITLE". Each row of the fold shows the name of its recipient, and has **Use**.

## How This Decision Is Checked

Mechanical:

- `studio-core`: a read-only link saves and loads with its GUID and title. A link to a feed of the collection stays a link of ADR 0132. The export gives each page, and a save keeps the time of its link.
- `crates/api/ui-tests/`: the model gives the suggestions of a page that differs, and none for a page that agrees.

Visual, by the agent, at 1280 px and at 390 px with touch:

- The sheet with results and the fold.
- A row "read only".
- A suggestion on the page of a person.

Human: the operator links a person to the page of a collaborator. After the collaborator changes a picture, the operator opens the person again.

Visual result: passed on 2026-11-08 ([visual checks of 2026-11-08](../../reviews/2026-11-08-visual-checks.md)). The human test is open.
