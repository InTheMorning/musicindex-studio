> Archived: superseded by [ADR 0373](../../adr/0373-editor-pages-and-fields.md) on 2026-12-23. ADR 0373 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0312: The First Tab Of A Release Groups Its Fields By What They Describe

- Status: Superseded by ADR 0373
- Date: 2026-12-05
- Owner: operator
- Accepted: 2026-12-05. The operator selected each decision from drawings in a questionnaire: "Group by thing", "Name in the card head" and "Key of the release feed".
- Changed by: [ADR 0313](0313-hide-from-apps-is-in-the-feed-section-and-a-track-groups-its-fields.md) item 2, on 2026-12-05. Item 1: the first section has the groups "This release" and "Artist and label". "Nostr profile" and "Hide from apps" are in the section "Feed".
- Changed by: [ADR 0314](0314-each-group-is-its-own-block.md) items 1 and 2, on 2026-12-05. Item 1: each group is its own block, with its heading above the block. The first section has no heading of its own.
- Source: the field map of the editor pages and the analysis of what each field describes, 2026-12-05 (Context).
- Bar: opposite choice by mistake. Without this record, an agent can put the release fields below the heading "Credits" again, or give the Nostr key of the artist to a release.
- Changes: [ADR 0311](0311-the-shell-and-the-editor-pages.md) items 22 and 32. On a release, "Explicit" is the last field of the group "This release", and "Hide from apps" is in the group "This feed" (item 1).
- Changes: [ADR 0257](../../adr/0257-a-release-has-one-artist-one-label-and-one-publisher-in-its-fields.md) item 1. The heading of the three menus is "Artist and label", and the group comes after the group "This release" (items 1 and 2).
- Uses: [ADR 0256](../../adr/0256-a-release-starts-on-the-page-of-its-artist.md) item 13 and [ADR 0378](../../adr/0378-credits-and-nostr-keys.md) items 2 and 32. Items 4 and 5 show that their rules stay correct.
- Uses: [ADR 0376](../../adr/0376-shell-navigation-and-page-fit.md) items 61 to 63 (the tiers), [ADR 0375](../../adr/0375-undo-and-changed-fields.md) (the words "From People") and [ADR 0306](0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md) items 11 and 12 (the Nostr picture of a credit).

## Context

On 2026-12-05 the main session made a map of each field of the editor pages. Then it found the thing that each field describes, the RSS element that it writes, and the other places of the same value. The operator found that some fields look out of place.

- On the first tab of a release, `ReleaseCreditFields` in `crates/api/ui/editor.js` starts with `<h2>Credits</h2>`, and no heading comes after it. Thus "Nostr profile", "Artwork", "Description", "Website", "Hide from apps" and "Explicit" show in the group "Credits". These fields write the channel of the release feed. They do not describe a credited person.
- The word "Credits" names two different things. On the first tab, it names the links of a release to its artist, label and publisher pages. On the tab Credits, it names the `podcast:person` entries.
- A credit has the rows "Picture address", "Website" and "Nostr". These rows describe the credited person. The first tab has the rows "Artwork", "Website" and "Nostr profile", which describe the release. The words are almost the same.
- ADR 0074 item 2 makes the channel `podcast:txt purpose="npub"` the key of the feed. The context of ADR 0074 says that MSP 2.0 writes the key of the album artist there. `creditChoices` in `crates/api/ui/people.js` says that the key of a feed that is not an artist or a label feed is not the key of the artist.

## Decision

### The First Tab Of A Release

1. The first section of a release has three groups, in this sequence. Each group has a heading.
   1. "This release": Title, Kind, Artwork, Description, Website, Explicit.
   2. "Artist and label": Artist, the closed section "Release alias", Label, Publisher. The hint below the heading is "Links to other pages".
   3. "This feed": Nostr profile, Hide from apps.
2. The tab Tracks of the release does not change. The three groups are in the section of the tier `identity`, so the tier sequence of the page does not change (ADR 0305 items 61 to 63).
3. The playlist page and the publisher page keep the field sequence of ADR 0311 item 33. A subsequent decision can give them groups.
4. "Kind" stays between "Title" and "Artist" in the sequence, as ADR 0256 item 13 requires. The fields of the release are between them.
5. "Nostr profile" stays after the field of the artist, as ADR 0074 item 19 requires.

### The Key Of A Release

6. The row "Nostr profile" of a release holds the key of the release feed (ADR 0074 item 2). It is not the key of the artist. The key of the artist is on its artist page, and in the credit of the artist.
7. Studio does not propose the key of the artist page for the key of a release.

### The Head Of A Credit

8. The summary row of each credit on the tab Credits shows a small picture of the person, the name, and the role line. The role line keeps the words "From People" of ADR 0280. With no picture, the summary row shows the initials of the person in the same place.
9. The open credit keeps the rows Name, Role, Picture address, Website and Nostr with their short labels. The open credit has no second picture, because the summary row shows it.
10. The picture of the summary row comes from "Picture address". The proposal of ADR 0306 item 11 does not change the summary row until the user selects **Use**.

## Consequences

- A user sees which fields describe the release and which fields link to other pages.
- The word "Credits" has one meaning on a release: the people on the tab Credits.
- The fields of a credit sit below a head that names the person.
- The model of `crates/api/ui/pages.js` gives the groups of the first section, so a Node test can examine them.

## Alternatives

- Move Artist, Label and Publisher to the tab Credits. Not chosen: the artist goes off the first tab, and a release starts on the page of its artist (ADR 0256).
- Add only a heading "This release" after the Publisher menu. Not chosen: the word "Credits" keeps two meanings.
- Put the name of the person in each label of a credit, for example "Website of Elijah". Not chosen: the labels become long, and they change when the name changes.
- Make the release key the key of the artist. Not chosen: it gives a fifth copy of the key of the artist, and it is not the rule of `creditChoices`.

## Verification

Mechanical:

- A Node test of `pages.js`: the first section of a release has the groups of item 1, with their fields in that sequence. The playlist and the publisher pages have no groups.
- A Node test of the credit summary model: a credit with a picture address gives the picture, and a credit with no picture gives the initials.

Visual (a person judges these):

- A screenshot of the first tab of a release at 1280 px and at 390 px: three headings, and no field of the release below "Artist and label".
- A screenshot of the tab Credits with one closed credit and one open credit, with and without a picture.
