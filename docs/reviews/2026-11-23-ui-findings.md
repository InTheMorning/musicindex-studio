# UI And UX Findings Of 2026-11-23

This file records the UI defects and the UI improvements that the operator finds in use of Studio. Each finding gives the related code and a recommendation. The operator has not decided a finding, and no finding is built. A finding that changes a rule of an ADR needs a new ADR before a task.

## Finding 1: a release that was never written offers a file host delete

The operator added a new release and did not write it. Then the operator tried to remove it from its page.

What the code does:

- The page shows **Delete from File Host…** when `feed.connector_id` is set (`crates/api/ui/editor.js` near line 2659). A new feed gets its file host when the user adds it. Thus the button shows before a file exists on the file host. The sheet of the button then gives steps for a file that is not there.
- The confirmation of **Remove from Collection** always says "The feed file on its file host does not change" (`crates/api/ui/confirms.js`, `removeFeed`). For a feed with no written version, this text is not applicable.
- The server gives `draft_state` "new" when a draft exists and no version was written (`crates/api/src/routes.rs`, `draft_state`). The page can use the same test, or `feed.last_version`.
- Review of the same release shows **Remove from Collection…** in the position of **Discard the Draft** ([ADR 0234](../archive/adr/0234-a-new-release-is-written-with-its-pages-and-a-one-sided-link-is-reported.md) item 1). That behavior is correct.

Recommendation:

1. Defect: do not show **Delete from File Host…** for a feed with no written version.
2. Improvement: for a feed with no written version, change the label **Remove from Collection** to **Discard the Release…** on the page and in Review. Use the type of the feed in the label (release, artist, playlist). The action does not change, and **Undo** stays.
3. Improvement: for a feed with no written version, the confirmation says "Discard “Title”? Studio has not written this release. Nothing on the file host changes."
4. A feed with a written version keeps **Remove from Collection** and **Delete from File Host…**.

Items 2 and 3 change ADR 0234 item 1. The operator asked for a note only. A mockup and an ADR are open.

Operator choice (2026-12-01): the recommendation, items 1 to 4. [ADR 0285](../archive/adr/0285-a-release-that-was-never-written-is-discarded.md) owns finding 1. Status: decided. Task 272 builds it.

## Findings 2 to 10: the White Triangles tutorial walk

These findings come from the walk of rc.32 for the White Triangles tutorial. The walk used a test SFTP server and test copies of the two feeds. The operator did not see these findings in use.

## Finding 2: the list of found feeds shows only one time

After **Connect**, File hosts shows "Studio also found these feeds in this folder" with **Add N to Studio**. The list did not show again after a restart of Studio or after **Check the Connection**.

What the code does:

- `FolderFeeds` loads the feeds of the folder that are not in the collection (`crates/api/ui/app.js` near line 2645).
- The page mounts `FolderFeeds` only while the local state `linked` exists (`app.js` near line 3148). Only the folder match after **Connect** sets `linked` (`app.js` near line 3100). Thus the list goes away when the user leaves the page.

Recommendation: defect. Show `FolderFeeds` on each SFTP host card and each folder host card. Show it when the folder has feeds that are not in the collection. `FolderFeeds` loads its list itself, so `linked` is not necessary.

Operator choice (2026-11-23): each host card has the normal button **Find Other Feeds**. The temporary area does not have it. A click shows the list in the card. Studio reads the host only after the click, so File hosts does not read each host when it opens. The list also gives "Studio reads the folder…" and "Each feed in this folder is in Studio."

Status: corrected. A walk with a debug build connected, opened Releases, and then opened File hosts again. **Find Other Feeds** showed the two feeds, added them, and then gave "Each feed in this folder is in Studio."

## Finding 3: a misspelled medium tag makes a music feed read-only, with no reason

The test feed had `podcast:meduim` as its only medium tag. Studio put the album in **Other feeds** with "This feed has no type. Studio edits albums, playlists, and artist and label feeds, so it shows only the facts of this feed."

What the code does:

- `otherFeedText` gives that text (`crates/api/ui/shell.js` near line 112).
- The **Release** menu of an artist page lists only feeds with the medium `music` or `musicL` (`crates/api/ui/editor.js` line 4281). Thus the user cannot connect the album to an artist page.
- **Issues** has no finding for this condition. `FindingKind` has no kind for a missing or misspelled medium tag (`crates/core/src/feed_check.rs`).

After the tag was correct on the server, **Read Again** made the feed a release with its tracks.

Recommendation: improvement. When a feed has no `podcast:medium` tag and has audio enclosures, tell the user that the tag is missing. When the feed has a `podcast:` tag with a name near `medium`, give that name and the line. Do not change the read-only rule without an ADR.

Operator choice (2026-11-23): [ADR 0250](../archive/adr/0250-studio-corrects-the-type-of-a-feed-with-a-bad-or-missing-medium-tag.md) owns findings 3 and 10. The page of the feed has the select menu "Type of this feed" for a bad tag and for a missing tag. The list of found feeds names the cause. Status: built in task 241. A walk with a debug build showed the cause "misspelled tag" in the found list, the notice with line 18 and the menu on "Album (music)". **Review the Change** opened the feed in the editor, and Review showed "Medium: none → music". The write was not done, because the test host has no public address that Studio accepts.

## Finding 4: a 32-bit WAV file gets a general refusal

**Add tracks** refused a WAV file with 32-bit integer samples: "Studio does not read this kind of file." (`crates/api/ui/editor.js` line 1206, code `unsupported_media`). WAV files with 16-bit and 24-bit samples worked.

Recommendation: improvement. Tell the user that the WAV file has 32-bit samples, and give the formats that work. The cause in the decoder is not examined.

Status: corrected. Each refusal of a sample format or a bit depth in `crates/core/src/media.rs` now ends with "Export the file with 16-bit or 24-bit integer samples." A refusal of the channel count ends with "Export the file with one or two channels." The sheet shows the message of the core. A walk with a debug build showed the new text for a 32-bit WAV file.

## Finding 5: the SFTP fingerprint breaks in a word

The fit check (musicindex ADR 0065 R-FIT-3) reported a break in a word in the fingerprint of the SFTP step at 390 px and at 761 px wide. The fingerprint is one long token (`crates/api/ui/app.js` line 1036, also near line 3066).

Recommendation: defect of the markup. A fingerprint must break, as a URL or a GUID does. Add `data-fit-allow-break` to the two fingerprint elements, as `addressrow.js` does for an address.

Status: corrected. The attribute is on the three host key elements: the Connect step, the **Host key** fact of the card, and the new key notice. The fit check of the same walk gave no finding at 390 px and at 761 px.

## Finding 6: "Value routes" and "Value Routes"

The tab is **Value Routes** (`crates/api/ui/shell.js` line 243). The breadcrumb and the heading of the page are "Value routes" (`app.js` line 2327, `values.js` lines 602 and 635).

Recommendation: question for the operator. If tabs use title case and headings use sentence case by rule, this is correct. If not, use one form.

Status: not a defect. musicindex ADR 0085 R-CASE-1 gives title case to a tab and sentence case to a heading and a breadcrumb. Thus "Value Routes" on the tab and "Value routes" on the page are both correct.

## Finding 7: Kind shows "(no tracks yet)" on a release that has tracks

After **＋ Add 3 Tracks**, the release page showed **Kind** with "From the tracks (no tracks yet)". The label comes from `crates/api/ui/addfeeds.js` line 140. The cause is not examined. A stale value of the track count is possible.

Recommendation: defect, if a test confirms it. The label must give the kind from the current tracks.

Status: corrected. The cause was a stale feed list: `ReleaseKindField` in `crates/api/ui/editor.js` used the track count of the list, and the list did not load again after the tracks were added. The field now asks for the list again when the saved draft has a different track count. A walk with a debug build showed "From the tracks (Single)" after three tracks. The core rule gives Single for one to three tracks.

## Finding 8: two labels for one action

- "Add a Release" is on the artist page row and on Welcome (`crates/api/ui/welcome.js` lines 170 and 187). "Add release" is in the left panel (`shell.js` line 484).
- "Add tracks" is in the left panel and in the sheet title (`shell.js` line 227, `editor.js` line 1483). "Add Tracks" is the button of the release checklist (`feedcheck.js` line 59).

Recommendation: question for the operator. A button and a menu row can have different case by rule. If the words differ ("Add release" and "Add a Release"), use one form.

Status: decided by [ADR 0232](../archive/adr/0232-each-group-below-an-open-feed-has-an-add-row.md) item 6. The add rows of the left panel are "Add release", "Add artist" and "Add label", and the add row "Add a Release" in the body of an artist page stays. The operator selected "Add a release" in a question that did not name ADR 0232. A change needs a new decision for the three add rows. The case of "Add tracks" and "Add Tracks" is correct by musicindex ADR 0085 R-CASE-1: a button is title case, and a sidebar row and a sheet title are sentence case.

## Finding 9: the link of an existing release needs two reviews

An artist page adds an existing release in the section **Releases**. Review of the artist page shows only the artist page. The change to the album ("Artist or label: Added") is in the draft of the album, and the user must open the album and write it in a second review. For a new release, one review writes the release with its pages ([ADR 0234](../archive/adr/0234-a-new-release-is-written-with-its-pages-and-a-one-sided-link-is-reported.md)).

Recommendation: question for the operator. Show the album change as a row of the artist page review, as for a new release. This changes the scope of ADR 0234 and needs an ADR.

Operator choice (2026-11-23): one review writes the artist page and the linked album, as for a new release. [ADR 0251](../archive/adr/0251-review-writes-the-two-sides-of-a-changed-link.md) owns finding 9. The check box of the linked feed is on and locked, and the rule applies from the page and from the release. Status: built in task 242.

A walk with a debug build linked a written release to a second written artist page. Review of the page and Review of the release each showed the locked row, at 1100 px and at 390 px. One write from the page wrote the two feeds, and no feed had a pencil mark after it.

## Finding 10: Studio cannot correct a misspelled tag

Finding 3 is about the message. This finding is about the repair. With `podcast:meduim`, Studio cannot correct the tag. The user must edit the feed file on the server with a different tool, then select **Read Again**.

What the code does:

- A feed with no known medium goes to **Other feeds**, and Studio shows only its facts (`otherFeedText`, `crates/api/ui/shell.js` line 111). The page has no control that sets the medium.
- `FindingKind` has no value for a missing medium or for an unknown `podcast:` tag (`crates/core/src/feed_check.rs`). Thus **Issues** has no correction to offer.
- The editor of a release has no field for an unknown tag. A tag that Studio does not know stays in the feed as it is.

Recommendation: improvement. Studio offers a correction for a feed with no medium and with audio enclosures. The correction reads "This feed has `podcast:meduim`. Change it to `podcast:medium`?" The change goes through Review and a write, as each other correction does. It also makes the feed a release that Studio can edit. This changes which feeds Studio writes, so it needs an ADR.

Operator choice (2026-11-23): [ADR 0250](../archive/adr/0250-studio-corrects-the-type-of-a-feed-with-a-bad-or-missing-medium-tag.md) owns findings 3 and 10. The page of the feed has the select menu "Type of this feed" for a bad tag and for a missing tag. The list of found feeds names the cause. Status: built in task 241. A walk with a debug build showed the cause "misspelled tag" in the found list, the notice with line 18 and the menu on "Album (music)". **Review the Change** opened the feed in the editor, and Review showed "Medium: none → music". The write was not done, because the test host has no public address that Studio accepts.

## Finding 11: the editor head of an artist page is too wide at 761 px

The main session found this defect in the walk of task 242. At 761 px, the editor of the artist page "HeyCitizen" has two faults:

- The title breaks inside the word, as "HeyCitiz" and "en". The fit check of `tools/drive-ui.mjs` gives musicindex ADR 0065 R-FIT-3 for the `h1`, which has a width of 90 px.
- The top bar is wider than the main pane. The **Review** button is cut at the right edge, and the page scrolls to the side.

The same page without Review and without a write gives the same finding. Task 242 does not change the head. Thus the defect is older than task 242 (inference, not examined on an older commit).

Recommendation: defect. Let the buttons **Move To…** and **Read Again** go below the title when the pane is narrow, and let the top bar wrap. Status: corrected.

The cause is in `crates/api/ui/styles.css`. The narrow rules use the width of the window, but at 761 px the main pane is only 466 px wide. The head keeps **Move To…** and **Read Again** together in one group. The group goes below the title when the title needs the width. The top bar wraps, and its buttons go to a second line at the right.

A walk with a debug build showed the artist page at 761 px, 1100 px and 390 px. At 761 px the title is on one line, and the two buttons are below it. At 1100 px the buttons are adjacent to the title, as before. The fit check gave no finding at 390 px and at 761 px, and no page scrolled to the side.

## Findings 12 to 18: one person from scattered values

On 2026-11-29, the operator made the person MaryKateUltra. Two tracks of "The Heycitizen Experience" pay her. Track 4 credits her as vocalist and track 19 as host, with the name "MaryKateUltra" and no Nostr key. The operator had to enter her Nostr key two times before the page showed one row. The order of the steps of the operator is an inference from the code. The real data was not readable in the agent sandbox.

## Finding 12: a Nostr key in a credit name is not a key of the person

What the code does:

- A person keeps a key in two tables. **Add a Credit Name** has its own key field and writes only `person_credit_names` (`crates/core/src/people.rs`, `add_credit_name`). **Add a Nostr Key** writes only `person_keys` (`people.rs`, `add_key`).
- These functions read only `person_keys`: the profile in the head of the page ([ADR 0203](../archive/adr/0203-people.md) item 45), the Lightning address of the profile (item 23), the key of the "Add a Credit" picker (`crates/api/ui/people.js`, `firstKey`), the people list of "Find a Nostr profile" (`nostrPickRows`), the key of "Correct the Feeds" (`firstNpub`) and the key match of "More from your feeds" (`people.rs`, `more_items`).
- The fold "Credited as" shows a credit name and a key with the same `npub` as one row ([ADR 0140](../archive/adr/0140-a-credit-name-shows-where-it-is-used.md) item 4). Thus the second entry of the key looks like a merge of two rows.
- The sheet "Check: {name}" of a suggestion writes both tables (`people.js`, the body of the sheet). Only the manual path writes one table.

Recommendation: defect. A person has one list of Nostr keys. A key from each form is a key of the person, and a credit name refers to that key. This changes ADR 0203 and ADR 0140. The mockups are in `.studio-dev/mockup-one-person/shots` at 1100 px and 390 px. An ADR is open.

Operator choice (2026-11-29): one list of Nostr keys for each person. A key from each form goes into that list. The fold shows a name row and a key row separately. A key row tells how many credits with a name of the person have no key.

Decision: [ADR 0276](../archive/adr/0276-a-person-has-one-list-of-nostr-keys.md). Task 265 built it. The human check with a copy of the real collection passed on 2026-11-29.

## Finding 13: the credit row says "No feed yet" while two feeds credit her

What the code does:

- The identity of a credit name with a key is `npub:{npub}` (`people.rs`, `Identity::of`). The credits in the feed have the name and no key, so their identity is `name:marykateultra`. The two identities are different, so "Used in" reads "No feed yet" ([ADR 0140](../archive/adr/0140-a-credit-name-shows-where-it-is-used.md), Consequences, gives this case).
- "Where this person is" has a feed when a linked wallet pays the person or a linked credit name credits the person ([ADR 0203](../archive/adr/0203-people.md) item 59). Only the wallet is linked, so the entry reads "Paid on 2 tracks" and gives no role.
- "More from your feeds" shows the same two tracks again, as a credit that matches by name (item 53). No text tells the user that the two sections show the same tracks.

Recommendation: defect in the words. "Used in" counts only linked credits, and the row must say so. Example: "No linked credit yet. 2 credits in your feeds have this name." "Where this person is" can add a line "Also credited by name on 2 tracks · not added yet" that opens the row of "More from your feeds".

Status (2026-12-01): no defect remains. Task 267 (95c1c22, [ADR 0279](../archive/adr/0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md)) removed the cause. A credit name is only a name, and the core matches each credit by name:

- "Used in" counts each credit with the same name, also a credit with no key (`credit_name_uses` in `crates/core/src/people.rs`). "No feed yet" thus shows only when no credit in the feeds has the name.
- "Where this person is" includes each credit with the name, with its role (`uses`).
- "More from your feeds" leaves out a credit that has a credit name of a person (`more_items`). The two sections thus do not show the same tracks.

Operator choice (2026-12-01): no word change.

## Finding 14: Add makes a second credit name, and the feeds keep no key

What the code does:

- **Add** on the credit row of "More from your feeds" links the identity `name:marykateultra` to the person (item 55). The fold then has two rows with the name "MaryKateUltra": one with the key and no feed, and one with the feed and no key.
- The credits in the feeds still have no key. Only "Check your feeds" and "Correct the Feeds" write the key into the credits (items 64 to 71). The page does not offer that step after **Add**.

Recommendation: improvement. When a matched credit has no key and the person has one key, the row offers **Add and Write Her Key** next to **Add**. That action adds the credit and opens "Correct the Feeds" with only the key change selected. The review before the write stays. This changes ADR 0203 item 55. The mockups are in `.studio-dev/mockup-one-person/shots` at 1100 px and 390 px. An ADR is open.

Operator choice (2026-11-29): the button is in "Where this person is", not on the row of "More from your feeds", because that row goes away after **Add**. Each line of a place with a credit that has no key ends with "no Nostr key". The entry has **Write the Key in N Credits…** (primary). It opens "Correct the Feeds" with only the key change selected, and the review stays.

## Finding 15: the help text of the fold "Credited as" is hard to read

The hint `CREDIT_FOLD_HINT` (`people.js`) says "Brackets mark the usual role". A row with no role has no brackets, so the sentence refers to nothing. The match rule "this name and website" comes before the user knows what a credit name is.

Recommendation: improvement. Use one sentence: "Studio counts a credit in your feeds as this person when it has one of these names or keys. This changes no feed." Show the brackets sentence only when a row has brackets.

Operator choice (2026-12-01): the hint keeps its current text and shows "Brackets mark the usual role." only when a row has brackets. Status: decided. Task 272 item 7 builds it.

## Finding 16: the website shows in two places

The page shows `https://homegrownhits.xyz` in "Websites" ("Added in Studio") and in the credit name. Possibly the operator typed it two times. The code was not examined for a copy from one place to the other.

Recommendation: examine the code. If a credit name website does not go into "Websites", treat it as the same defect as finding 12.

Code check (2026-11-29): **Add a Credit Name** does not copy its website into "Websites". Only the sheet "Check: {name}" copies the website of a credit into "Websites" (`crates/core/src/people.rs`, `make_person`), with the source line "Added in Studio" (ADR 0196 item 9). The two values have different meanings. A value of "Websites" is what Studio writes into a new credit of the person. The website of a credit name is a part of the match. Thus no value is lost, and this is not the defect of finding 12.

Operator choice (2026-11-29): a name row gives its website on its title line, "{name} · {website}", and it has no line "Website". "Websites" does not change.

Decision: [ADR 0276](../archive/adr/0276-a-person-has-one-list-of-nostr-keys.md) item 10. Task 265 built it. The human check with a copy of the real collection passed on 2026-11-29.

## Finding 17: "1 other value in your feeds and profiles" does not name the value

The fold at the top of the picture list gives a count and no kind of value. The user must open it to know if it is a picture, a website or a key.

Recommendation: improvement. Name the kind, for example "1 other picture in your feeds and profiles".

Operator choice (2026-12-01): the line names the kind of value. The list of the picture says "picture" or "pictures". The list of the website says "website" or "websites", as the list "Websites" of the tab **Profile** does. Status: built in `detailCollapsedLine` of `crates/api/ui/people.js`, with a Node test. The walk of 2026-12-01 showed "2 other websites in your feeds and profiles" at 1280 px and 390 px.

## Finding 18: the row buttons are stronger than the row

The red **Remove** on each website row and credit row is the strongest item of the row. On the website row, a wide gap separates **Remove** and **Default**.

Recommendation: improvement. **Remove** uses the normal button style or the row menu. **Default** goes adjacent to the address. Compare the other two apps before a change of a button style.

Operator choice (2026-12-01): the operator put this finding aside. Status: open, with no decision.

## Finding 19: "Add" and "Remove" do not name the person

The credit row of "More from your feeds" has **Add** (ADR 0203 item 55). The label does not tell if Studio adds the credit to the feed or to the person. Each row of the fold "Credited as" has a red **Remove** ([ADR 0140](../archive/adr/0140-a-credit-name-shows-where-it-is-used.md) item 5). It looks like a removal from the feed, but it changes no feed.

The operator asked if "Link" and "Unlink" are better words. "Link" has a different meaning in Studio already: the link of a person or a release to an artist or label page ([ADR 0146](../archive/adr/0146-link-words-already-marks-and-credit-edits.md) item 1, [ADR 0251](../archive/adr/0251-review-writes-the-two-sides-of-a-changed-link.md)). Studio writes some of those links into feeds. The page of a person also has "Support links".

Recommendation: improvement. Use **Add to {name}** and **Remove from {name}**, with the nickname or the name of the person. **Remove from {name}** uses the normal button style. The label can go to a second line on a narrow screen. The words agree with "Add to a Person" of ADR 0203 item 80. This changes ADR 0203 item 55 and ADR 0140 item 5. The mockups are in `.studio-dev/mockup-one-person/shots` at 1100 px and 390 px. An ADR is open, with findings 12 and 14.

Operator choice (2026-11-29): **Add to {name}** and **Remove from {name}**. **Remove from {name}** uses the normal button style.

## Finding 20: the row "Credits" opens the tab "Feeds"

The tab Profile of a person has the row "Credits". It opens the tab "Feeds" (`crates/api/ui/pages.js` line 61), and the section "Credits" is the first section of that tab. The operator thought that the row went to the wrong tab, because the names are different. The tab names are in [ADR 0226](../archive/adr/0226-the-typed-start-folder-the-program-name-the-root-order-and-person-tabs.md) item 9.

Recommendation: defect. Rename the tab "Feeds" to "Credits". The section "Where this person is" also gives where a feed pays the person (ADR 0203 item 59). The tab Payment holds the payment addresses, so this is acceptable.

Operator choice (2026-11-29): rename the tab to "Credits", after the human check of task 265.

Done (2026-11-29): the tab label is "Credits" ([ADR 0277](../archive/adr/0277-shell-and-navigation.md) item 93). The tab ID stays `feeds`.

## Finding 21: one address has two names

The sheet "Edit a Credit Name" labels the `href` of a credit "Information address". The shared glossary gives that word (`../musicindex/docs/glossary.md` line 122, musicindex ADR 0087). The fold "Credited as" calls the same value "website": its help text says "this name and website", and the title of a name row is "{name} · {website}" ([ADR 0276](../archive/adr/0276-a-person-has-one-list-of-nostr-keys.md) item 10). The list "Websites" of the person is a different value.

Recommendation: defect. Use one word for the `href` of a credit in each place. A change of the glossary word needs a record in `../musicindex`. A change of only the fold text needs no record there.

Operator choice (2026-11-29): Studio puts the keys and the websites of a person into the feeds where it can, and the match ignores the website of a credit. A short address gets `https://` in the field, with no button. [ADR 0279](../archive/adr/0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md) owns findings 21, 22, 24 and 25. Status: built in task 267, and its human check passed on 2026-11-29. [ADR 0280](../archive/adr/0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md) then changed the fill of Review into a proposal, and task 268 built that change.

## Finding 22: the information address gets no help with `https://`

The field "Information address" of the sheet "Edit a Credit Name" takes a web address. The user must type `https://`. The website fields of the person page already give the button **Add https://** after a refused save ([ADR 0245](../archive/adr/0245-review-repairs-short-addresses-and-offers-the-people-values.md) item 9, `ADDRESS_REPAIR_BUTTON` in `crates/api/ui/people.js`). ADR 0245 item 14 permits no `https://` without a button of the user.

Recommendation: improvement. Give the credit name sheet the same repair, or a button **Add https://** next to a short address before the save. Studio must not add `https://` without a button of the user (ADR 0245 item 14).

Operator choice (2026-11-29): Studio puts the keys and the websites of a person into the feeds where it can, and the match ignores the website of a credit. A short address gets `https://` in the field, with no button. [ADR 0279](../archive/adr/0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md) owns findings 21, 22, 24 and 25. Status: built in task 267, and its human check passed on 2026-11-29. [ADR 0280](../archive/adr/0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md) then changed the fill of Review into a proposal, and task 268 built that change.

## Finding 23: a name row with a website shows the wrong initials

In the human check of task 265, the name row "MaryKateUltra · homegrownhits.xyz" showed the initials "M·". `CreditRow` (`crates/api/ui/peoplepages.js` line 113) makes the initials from `row.title`. Since [ADR 0276](../archive/adr/0276-a-person-has-one-list-of-nostr-keys.md) item 10, the title of a name row can hold the website.

Recommendation: defect of task 265b. The name row gives its name separately, and `CreditRow` makes the initials from the name.

Correction: the name row has `name`, and `CreditRow` uses it for the initials. A Node test in `crates/api/ui-tests/people.test.mjs` examines it.

## Finding 24: a website on a credit name can remove each credit of the person

In the human check of task 265, the credit name "MaryKateUltra" had no website and "1 feed · 2 credits". After the user added `https://homegrownhits.xyz` in "Edit a Credit Name", the row showed "No feed yet". The credits of the feed have no website, so they no longer match ([ADR 0270](../archive/adr/0270-people.md) item 9, [ADR 0276](../archive/adr/0276-a-person-has-one-list-of-nostr-keys.md) item 11). The key of the person is in no credit, so the person then has no credit in the feeds. The sheet gave no warning.

Recommendation: defect. The rule of the match does not change. Before the save, the sheet tells the user how many credits the change removes from the person, for example "2 credits have this name and a different website. They stop counting as this person." This needs a decision, because the core must give the count (ADR 0270 item 70).

Operator choice (2026-11-29): Studio puts the keys and the websites of a person into the feeds where it can, and the match ignores the website of a credit. A short address gets `https://` in the field, with no button. [ADR 0279](../archive/adr/0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md) owns findings 21, 22, 24 and 25. Status: built in task 267, and its human check passed on 2026-11-29. [ADR 0280](../archive/adr/0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md) then changed the fill of Review into a proposal, and task 268 built that change.

## Finding 25: one website shows in three places, for three jobs

In the human check of task 265, the page of MaryKateUltra showed `homegrownhits.xyz` in two places, and her Nostr profile holds the same address. The places have different jobs:

- "Websites" holds the values of the person. Studio puts the default into a new credit ([ADR 0196](../archive/adr/0196-a-person-keeps-a-list-of-pictures-and-websites-with-a-default.md) item 1).
- "Credited as" holds the values that find the current credits of the person in the feeds ([ADR 0270](../archive/adr/0270-people.md) item 9, [ADR 0276](../archive/adr/0276-a-person-has-one-list-of-nostr-keys.md)). A website there makes the match narrower (finding 24).
- The Nostr profile of a key gives suggestions. The profile website becomes a suggestion for "Websites" when it is not in the list (ADR 0196 items 6 and 8, the core test `a_profile_with_a_picture_and_a_website_gives_profile_sources_and_a_silent_relay_keeps_the_others`). Here it was in the list, so no suggestion showed. Studio applies no profile value without a button of the user ([ADR 0245](../archive/adr/0245-review-repairs-short-addresses-and-offers-the-people-values.md) item 14).

The operator asked to fill the address from the Nostr profile when the user adds a key. For "Websites", Studio gives that suggestion already. A fill of the information address of a credit name is not recommended, because finding 24 shows that a website on a credit name can remove the credits of the person.

Recommendation: improvement, with findings 21 and 24. Make mockups of one design that shows the difference between "the values that Studio writes" and "the values that find the credits", or that removes the website from a credit name. Mockups come before a decision.

Operator choice (2026-11-29): Studio puts the keys and the websites of a person into the feeds where it can, and the match ignores the website of a credit. A short address gets `https://` in the field, with no button. [ADR 0279](../archive/adr/0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md) owns findings 21, 22, 24 and 25. Status: built in task 267, and its human check passed on 2026-11-29. [ADR 0280](../archive/adr/0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md) then changed the fill of Review into a proposal, and task 268 built that change.

## Finding 26: the addresses of "Linked releases" break inside a word

The walk of task 267b on 2026-11-29 opened the publisher page of The Doerfels in the test data. The fit check of musicindex ADR 0065 R-FIT-3 gave 11 findings at 390 px and 3 findings at 761 px. Each finding is a feed address in the list "Linked releases" that breaks inside a word, for example "bloodshot" in `https://www.doerfelverse.com/feeds/bloodshot-lies-album.xml`.

An address can break at any point. Other address texts of Studio have the mark `data-fit-allow-break`, and the fit check then accepts the break. The rows of "Linked releases" do not have that mark. Thus the check cannot tell this list from a text that breaks by mistake.

Recommendation: defect. Add `data-fit-allow-break` to the address text of each row of "Linked releases", or show the title of the release in place of the address. Status: corrected. A row with no title shows its address with `breakableText`. The walk of 2026-11-30 gave no fit finding at 390 px and 761 px.

## Finding 27: a filled value shows as an edit of the user in "Changed outside Studio"

In the human check of task 267 on 2026-11-29, the user made one edit on the HeyCitizen publisher feed and opened Review. The panel "Added from People" showed "HeyCitizen: 1 website in 1 feed" ([ADR 0279](../archive/adr/0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md) item 10). The hosted file had changed outside Studio. The notice of [ADR 0269](../archive/adr/0269-a-change-from-outside-gives-choices-by-case-and-names-its-writer.md) showed "Link `https://musicindex.org`" below "Your edits stay". The user did not edit Link. The fill wrote it into the draft, and the notice counted it as an edit of the user.

Recommendation: defect of task 267c. The fill writes into the draft before the check for a change from outside, so the merge counts the filled value as an edit. Find the cause before a decision on the correction. Status: decided. [ADR 0280](../archive/adr/0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md) removes the fill of Review, so this finding has no cause after its task.

## Finding 28: the panel "Added from People" names a value that the diff does not change

In the same Review, the Detailed diff showed only the `lastBuildDate` line. It showed no Link line, but the panel said that Studio filled 1 website. The user then selected **Take the File** and **Discard**, so the state of the check is gone.

A first inference was that the newer hosted file already had `<link>https://musicindex.org</link>`. A second Review after **Take the File** disproved it. The Simplified view showed "Link none → https://musicindex.org" with the line "Added from People". Thus the hosted file has no Link, and the fill is correct when the draft has no change from outside. The defect occurs only while the notice "Changed outside Studio" shows.

Recommendation: defect of task 267c, with finding 27. Repeat the case in the harness: a draft with an edit and an empty Link, a hosted file that changed outside, and a person who is the only member of the publisher feed. Compare the diff route with the fill in that state. Status: decided. [ADR 0280](../archive/adr/0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md) removes the fill of Review, so this finding has no cause after its task.

## Finding 29: the notice "Music Index has not read your write" comes late

In the human check of task 267 on 2026-11-29, the publisher page of TestPublisher showed the notice "Music Index has not read your write of 11/26/2026, 12:25:55 PM yet." The notice came at least 1 second after the page. Then the content below it moved down.

Inference, not proved: the page shows the notice only after the answer of `GET /feeds/{id}/outside?index=true` (`crates/api/ui/app.js` near line 5864). That request asks Music Index. The time of the write is in the collection, so the page can know about the write before that answer.

Recommendation: defect. Measure the time with `$load()` of `tools/drive-ui.mjs`. Then show the notice from the stored write before the answer, or keep its space, as the Music Index link of the header does (`index-link-space`).

Operator choice (2026-11-30): keep the space of the notice while the page waits for the answer of Music Index. The space shows a short text and a wait animation that tell why the notice comes later. Status: corrected on 2026-11-30 in task 269. The human check after a real write is open.

## Finding 30: the publisher page has two controls that open the feed file

The header of a publisher page shows the feed address as a link, and the button **Open Feed File** (`crates/api/ui/app.js` near line 2784). The two controls open the same address. The button is large, and it gives no other function.

Recommendation: improvement. Remove the button **Open Feed File**, and keep the address link with its copy button. Examine the release page for the same pair.

Operator choice (2026-11-30): remove the button. ADR 0282 item 66 and ADR 0261 item 7 are revised in place. The release page has only the address link and its copy button, so it does not have the pair. Status: corrected.

## Finding 31: the mark "Added from People" shows inside an XML line

In the human check of task 267 on 2026-11-29, the Detailed view of Review showed `<link>https://musicindex.org</link> Added from People` on one line. The mark looks like a part of the XML. The note "Local time" of a date shows on its own line below the XML line, with a different color.

Cause: `DiffView` (`crates/api/ui/editor.js` line 1627) puts the mark in the XML line as `<span class="line-note">`. No style has the class `line-note`. The walk of task 267c examined the mark only in the Simplified view.

Also: the core puts the new `<link>` at the end of the channel, after the credits. The XML is correct, but other feeds put `<link>` near `<title>`.

Recommendation: defect of task 267c. Show the mark on its own line below the XML line, as the note "Local time" does. Examine the place of a new `<link>` with the writer rule of [ADR 0012](../archive/adr/0012-lossless-tree-with-a-typed-model.md). Status: corrected on 2026-11-29 for the mark. The mark and the note "Local time" have the class `line-note` and their own line in the muted color. The diff also has `data-fit-allow-break`, because an XML line must break at 390 px. Before this change, the fit check gave 122 findings for the Detailed view at 390 px. [ADR 0280](../archive/adr/0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md) item 7 removes the mark in task 268.

The position of a new `<link>` is as decided. When the hosted file has no `link`, the channel `link` has no hosted position. Then [ADR 0031](../archive/adr/0031-a-new-element-takes-its-hosted-position.md) item 3 puts it at the end of the channel, before the first `item`. A position near `<title>` needs a decision that changes ADR 0031 item 3. Status of the position: open, not a defect.

Operator choice (2026-11-30): a new channel `link` goes directly after `title`. ADR 0031 item 7 gives the rule. The test `a_new_channel_link_goes_directly_after_the_title` examines it. Status of the position: corrected.

## Finding 32: the Detailed view of Review has no XML colors

The operator asked for an XML color theme in the Detailed view of Review on 2026-11-29. Element names, attribute names, attribute values and text then have different colors, so the code is easier to read. The colors must not be green or red, because the diff marks use green and red.

Recommendation: improvement. Make mockups first. The colors come from tokens of the shared rules (musicindex ADR 0068), with a contrast check in the two themes. Compare the code views of musicindex.org and HitIt first.

Code views, examined on 2026-11-30: only the API console of musicindex.org colors code, and only in dark. HitIt and musicindex-assets have no code colors. musicindex ADR 0032 R-DOT-1 item 6 forbids text in an entity color. The teal of `color.changed` is the draft mark of ADR 0280, and orange is a status color. Thus no current token is correct for code. The accent blue has a contrast of 4.2:1 on an added line in dark, and that is less than 4.5:1.

Operator choice (2026-11-30): three new shared code tokens, from a drawing of three options. Element names are purple (`#6639ba` light, `#d2a8ff` dark). Attribute names are blue (`#0550ae`, `#79c0ff`). Attribute values are navy or light blue (`#0a3069`, `#a5d6ff`). The marks `<`, `>`, `=` and `/` use the muted token, and text uses the text token.

Each color has a contrast of 5.8:1 or more on a plain, added or removed line. On the mark of an inserted part, the text keeps the text token.

Status: corrected. musicindex ADR 0108 R-CODE-1 to R-CODE-4 own the code colors, and `crates/api/ui/assets/tokens.json` is a copy of musicindex-assets `2ab82d6`. `codePieces` and `codeRuns` in `crates/api/ui/review.js` give the code type of each part of a line, and the Detailed view shows each type in its token. A changed part is one mark with the text token, because the element and attribute colors do not have sufficient contrast on the mark (R-CODE-3). A walk with a debug build showed the colors in light and in dark, at 1280 px and at 390 px. `$edges()` and the fit checks at 390 px and 761 px gave no finding.

## Finding 33: a track page has no tabs for its sections

The operator asked on 2026-11-29 for tabs below the header of a track page, with the buttons `<` and `>`, as the release page has ([ADR 0157](../archive/adr/0157-the-page-tabs-are-a-segmented-control.md)). With many credits, the sections below them are far down the page.

Recommendation: improvement. Make mockups first. The sections and their sequence come from `crates/api/ui/pages.js` ([ADR 0277](../archive/adr/0277-shell-and-navigation.md) items 61 to 70). Operator choice (2026-11-30): the recommendation, from a drawing. Status: decided in [ADR 0281](../archive/adr/0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md) items 1 to 6.

## Finding 34: Review fills again a website that the user removed, and shows no line for it

In the human check of task 267 on 2026-11-29, the user removed the information address of the 2 credits of MaryKateUltra on The Heycitizen Experience. Review filled `https://homegrownhits.xyz` again from People. The panel showed "MaryKateUltra: 2 credits in 1 feed". The value is the same as the hosted file, so the diff and the Simplified view have no line for those credits. The user sees no sign that the removal is gone.

[ADR 0279](../archive/adr/0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md) item 5 fills each empty place, and its Consequences say that the next review fills a value again. Thus the fill is as decided. But a user who removes a website from a credit cannot keep the removal, and Review does not tell the user.

The same mechanism can explain finding 28: a filled value that is the same as the hosted file gives a count in the panel and no line in the diff. This is an inference.

Recommendation: decision needed. Option 1: the fill leaves out a place that has a value in the hosted file and is empty in the draft, because the user removed it. Option 2: the panel counts only the values that change the hosted file, and names the others ("put back from People"). Status: decided. [ADR 0280](../archive/adr/0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md) removes the fill of Review, so this finding has no cause after its task.

## Finding 35: a credit row of the Simplified view names the role, not the person

In the same Review, the Simplified view showed the rows "vocalist" and "host" with the line "Credits · Information address: https://homegrownhits.xyz/ → none". The changed credits were credits of DuhLaurien. No row names DuhLaurien.

Recommendation: defect. The title of a credit row gives the name of the credit and its role, for example "DuhLaurien · vocalist". The rows come from `fieldRows` in `crates/api/ui/review.js`. Status: corrected on 2026-11-29. The cause was in the track groups. The core gives the role in `entry` and the name in `name`. The row label used only `entry`. A credit row that is not in a credits group gives "name · role", also in the fold of equal changes. A credits group keeps the role, because its heading names the person. A Node test in `review.test.mjs` examines the two cases.

## Finding 36: a new person from a suggestion does not get the websites of the credits

In the human check of task 267 on 2026-11-29, the sheet "Check: DuhLaurien" listed the 2 credits on The Heycitizen Experience and a node address. The hosted credits have the information address `https://homegrownhits.xyz/`. The sheet did not offer that website, and **Make the Person** does not add it.

This is as decided: [ADR 0278](../archive/adr/0278-people.md) item 30 changes no name, picture or default address of the person, and it takes only the keys of the selected credits. But since [ADR 0279](../archive/adr/0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md), the website of a credit is a value of the person, not a part of the match. Migration 56 moved the websites of the credit names into "Websites", but the websites of the credits in the feeds do not go there.

Recommendation: decision needed, because it changes ADR 0278 item 30. The sheet "Check: {name}" lists each distinct website of the selected credits as an item with a check box. **Make the Person** adds each selected website to "Websites", and the most frequent one becomes the default when the person has no default. The same applies to "Add to a Person", with no change of the default. Mockups come first. Operator choice (2026-11-30): the recommendation, from a drawing. Status: decided in [ADR 0281](../archive/adr/0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md) items 7 to 14.

## Finding 37: the website, the Nostr keys and the picture of a person are in the tab Credits

On 2026-11-29 the operator asked to move the website, the Nostr keys and the picture of a person from the tab **Credits** to the tab **Profile**. Now the section "Credits" holds the field "Name", the usual role, "Pictures", "Websites", the fold of the credit names and the Nostr keys ([ADR 0278](../archive/adr/0278-people.md) item 46). The tab **Profile** holds only three navigation rows and "Linked artist and label pages" ([ADR 0277](../archive/adr/0277-shell-and-navigation.md) item 95). A new person, such as DuhLaurien, then shows a Profile with no picture, no website and no key.

Since [ADR 0279](../archive/adr/0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md), these values describe the person, and Review copies them into the credits. They are not values of one credit.

Recommendation: decision needed, because it changes ADR 0277 item 95 and ADR 0278 item 46. The tab **Profile** holds "Pictures", "Websites" and the Nostr keys, above the navigation rows. The tab **Credits** keeps the field "Name", the usual role and the fold of the credit names. Mockups come first. Operator choice (2026-11-30): the recommendation, from a drawing. Status: decided in [ADR 0281](../archive/adr/0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md) items 15 to 19.

## Finding 38: a website or a picture of a person cannot be edited

In the human check of task 267 on 2026-11-29, a row of "Websites" on the page of DuhLaurien had only **Remove** and **Make Default**. To correct a website, the user must remove it and add the corrected text. Then the value loses its source line, and a default must be set again. "Pictures" has the same rows. This is as decided: [ADR 0196](../archive/adr/0196-a-person-keeps-a-list-of-pictures-and-websites-with-a-default.md) item 10 says "A row has no **Edit**."

Recommendation: improvement. Each row gets **Edit**, which opens the sheet "Add a Website" or "Add a Picture Address" with the value, as "Edit a Credit Name" does. An edited value keeps its default mark. The address field of [ADR 0279](../archive/adr/0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md) item 13 applies. This needs a decision, because it changes ADR 0196 item 10, and it must give the source line of an edited value. Operator choice (2026-11-30): the recommendation, from a drawing. Status: decided in [ADR 0281](../archive/adr/0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md) items 20 to 22.

## Finding 39: the top bar says "No changes", and Review then shows changes from People

In the human check of task 267 on 2026-11-29, the top bar of a release showed "No changes". The user selected **Review**, and Review showed the panel "Added from People" with changes. The top bar gave no sign of these changes before Review.

This is as decided: [ADR 0279](../archive/adr/0279-a-credit-name-is-a-name-and-studio-fills-the-key-and-the-website-of-a-credit.md) item 5 fills the drafts only in Review. The operator did not choose a fill at the save of a person (ADR 0279, Alternatives Considered).

Recommendation: decision needed. Option 1: the core gives a count of the fill without a change of the draft. The top bar then shows "No changes · 2 values from People", and the feed check row names them. Option 2: Review opens with a first line that says that the changes come from People and that the user made no edit. Mockups come first. Status: decided. [ADR 0280](../archive/adr/0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md) removes the fill of Review, so this finding has no cause after its task.

## Finding 40: the menu "Kind" has no compilation

On 2026-11-30 the operator asked to add "compilation" to the kinds of a release. Now the menu "Kind" gives album, EP and single ([ADR 0274](../archive/adr/0274-a-text-names-a-music-feed-a-release.md) item 3). A compilation collects the tracks of more than one release or artist.

The operator thinks that a compilation is probably a feed with the medium `musicL`, with a curator link to an artist page. Today the curator link of a `musicL` feed is a playlist ([ADR 0086](../archive/adr/0086-a-playlist-links-to-its-artist-or-label.md), [ADR 0266](../archive/adr/0266-a-playlist-shows-below-each-page-that-its-curator-link-names.md)). This is not yet examined.

Recommendation: decision needed. Examine how `kind_shown` and `feedKind` read the kind, and how Music Index names a compilation (`../musicindex/docs/glossary.md`, musicindex R-WORD-1). Then decide if a compilation is a kind of an album or a kind of a playlist, and where it shows in the Catalog. Status: open. The operator put this finding aside on 2026-11-30.

## Finding 41: the Retire block has its buttons far from their steps, and it repeats the notice of a deleted feed

In the retire of TestLabel on 2026-11-30 and 2026-12-01, the operator examined the section "Feed" of the page. The Retire block (`FeedDelete` in `crates/api/ui/editor.js`) has these problems:

1. **Check Again** is in one row with **Stop Retiring**, below the three steps. It reads only Music Index, so it changes only step 2 (ADR 0131 item 6).
2. **Stop Retiring** shows also when the draft has "Hide from apps" off and only the last write hides the feed. Then the button does nothing (`retireActions` in `crates/api/ui/feeddelete.js`).
3. The head of the block says "Studio cannot check Podcast Index." (ADR 0131 item 7). This line does not give the state of the retire.
4. During a retire, **Delete from File Host…** opens the sheet "What do you want to do?". That sheet offers "Take the feed out of the apps" again. Step 3 has **Delete the File**, which opens the same last sheet. The action also has four names: "Delete from File Host…", "Remove the file", "Delete the File" and "Delete the Feed File".
5. **Feed facts** was below **Stop Retiring**, so it looked like a part of the retire.
6. After the delete, the Retire block shows **Put the File Back** and **Check Again**. The notice below the page head shows the same two buttons ([ADR 0261](../archive/adr/0261-one-add-menu-the-parent-of-a-new-release-and-the-check-after-rc29.md) item 27).

Recommendation: improvement. Main session opinion: **Check Again** and the line "Checked at …" go on the row of step 2. **Stop Retiring** goes in the head row of the block, and shows only when it can change the draft. The head line gives the state of the retire. During a retire, **Delete from File Host…** does not show, and the choice "Remove the file" has the name "Delete the file".

Operator choices of 2026-12-01:

- Item 5: **Feed facts** comes before the Retire block. Status: corrected on 2026-12-01.
- Item 6: the Retire block shows only from the start of the retire until the delete. After the delete, only the notice below the page head shows. Status: built in task 271 (1b58e42). The operator check is open.
  - This changes ADR 0261 item 27, ADR 0198 item 9 and the places of the domain line in ADR 0131 item 19.
  - ADR 0131 has three "Changed by" lines. Thus area 4 of the ADR consolidation plan comes first.

Operator choices of 2026-11-30, from mockups:

- Items 1 and 2: each button is on the row of its step. **Stop Retiring** is on step 1, and it shows only when it can change the draft. **Check Again** is on step 2, and the line "Checked at …" is below the text of step 2. No row of buttons is below the steps.
  - Status: built in task 271 (1b58e42). The operator check is open.
- Item 3: the head line gives the state in words: "Write the draft to start", "Waiting for Music Index" or "Ready to delete the file". The line "Studio cannot check Podcast Index." moves into the text of step 2. Status: built in task 271 (1b58e42). The operator check is open.
- Item 4: during a retire, **Delete from File Host…** does not show. Only step 3 opens the delete, and **Move This Release…** stays. The row "Remove the file" of the sheet "What do you want to do?" becomes "Delete the file". The last sheet keeps the title "Delete the Feed File".
  - Status: built in task 271 (1b58e42). The operator check is open.

[ADR 0284](../archive/adr/0284-the-buttons-of-the-retire-block-are-on-their-steps.md) records items 1 to 4 and item 6. Task 271 built them.

## Finding 42: TestLabel left TestPublisher in the Catalog after its role changed

Before the retire write of 2026-12-01, TestLabel was below TestPublisher in the Catalog, and TestPublisher had the count 1. After the write, the label had the title "TestLabel2" and was at the top level, and TestPublisher had the count 0.

The main session examined a copy of the collection of 2026-11-29 and a copy of 2026-12-01. Cause: the role of TestLabel changed from `label` to `hosting` ("Publisher"). The write did not change a link.

- No release connected the two pages. The hosted files `test.xml`, `lofi.xml` and `the_heycitizen_experience.xml` of 2026-11-26 17:25:37 UTC name only HeyCitizen. The hosted `testpublisher.xml` lists only "check 212", which is not in the collection.
- Only the kept level `(10, 11)` of ADR 0232 item 10 put TestLabel below TestPublisher. `link_levels` in `crates/core/src/publisher.rs` counts a kept level only when the upper page has a higher rank than the lower page.
- On 2026-11-29 the row of TestLabel had the confirmed role `label`. On 2026-12-01 it had the confirmed role `hosting`. The kept level `(10, 11)` was in both copies. Two pages with the role `hosting` have the same rank, so the kept level stopped counting.
- The written file of 2026-12-01 00:01:48 UTC has no `podcast:remoteItem`. Thus the write could not change the tree.
- Two API tests repeated the retire write, the title change and the delete, with a shared release and with only a kept level. TestLabel stayed below TestPublisher in each step.

Only the route `PUT /feeds/{id}/role` changed the role. The select menu "Role" of the page calls it, and so do Undo and Redo of a role change. The Catalog path sets a role only on a page with no role. TestLabel had no linked release, so the role change changed no draft, made no line in Review and gave no notice.

On 2026-12-01 the operator said that the operator possibly changed the role on purpose. Then the place of TestLabel in the Catalog is correct. Two pages with the role `hosting` have the same rank, so neither page is below the other.

Recommendation: not a defect of the tree. A possible improvement: a role change that moves a page in the Catalog changes no draft and shows nothing. ADR 0282 items 41 to 55 ask one question for each change of a page, and the role control does not. Option 1: the role control asks before a change that moves the page in the tree. Option 2: the role is only in a sheet.

The operator also said that the operator removed TestLabel and TestPublisher from the three releases on 2026-11-26.

Status: not a defect.

Operator choice (2026-12-01): option 1, "Ask first", from a drawing. [ADR 0286](../archive/adr/0286-a-role-change-that-moves-a-page-asks-first.md) owns the improvement. Status: decided. Task 273 builds it.

## Findings 43 to 47: the Sara Jade tutorial walk

These findings come from the walk of rc.35 (`2293211`) for the Sara Jade tutorial of 2026-12-02. The walk used a test SFTP server, the live Music Index search and the public Wavlake feeds of Sara Jade. The walk copied "Sink or Swim (EP)" into a new release and stopped at the end of Review. The operator did not see these findings in use.

### Finding 43: the file fields have no button Choose…

On a track page, the field "Audio file address" has no **Choose…** and no text "or drop a file here". The cover field of the sheet Artwork also has none. A drop of a file on the field operates correctly.

Cause: task 268c (`2af6591`) gave `TextField` in `crates/api/ui/editor.js` its own children, the block of a People proposal. These children replace the children that a caller gives through `rest`. `Enclosure`, `PickedImageField` and `PickedFileField` give `ChooseFile` as children. Thus no file field shows its button. The first tag with this commit is `v0.1.0-rc.35`.

Recommendation: defect. `TextField` shows the children of its caller after the proposal block. An agent check opens a track page and a cover field, and finds `button[id^=choose-]`.

Status: corrected on 2026-12-02. `TextField` takes `children` out of `rest` and shows them after the proposal block. The test "TextField keeps the children of its caller" in `crates/api/ui-tests/filedrop.test.mjs` examines it. A walk with a release build on the Sara Jade data found `choose-track-audio` on a track page and `choose-cover` in the sheet Artwork. The sheet check and the fit check at 390 px and at 761 px gave no finding.

### Finding 44: a copied release opens Add tracks

After **Make the Release** with a found feed, Studio opens the sheet **Add tracks** with "Add 0 Tracks". The copy has its tracks, five in the walk. The user must select **Cancel**.

Recommendation: improvement. Do not open **Add tracks** after a copy that has tracks.

Status: corrected on 2026-12-02. `shouldAddTracksAfterNewRelease` in `crates/api/ui/addfeeds.js` takes the make information. A copy that has its tracks does not open **Add tracks**, and a copy that failed opens it. The add from Overview and the add row of an artist page both use it. A test in `new-release-flow.test.mjs` examines it. A walk with a release build copied "Overboard" from the artist page, and no sheet opened.

### Finding 45: Studio cannot bring the files of a copied release to the file host

[ADR 0233](../archive/adr/0233-each-add-form-finds-on-music-index-and-copies-the-found-feed.md) item 11 says that **Move This Release…** can copy the files after the make. In the walk, the move plan of the copy gave `nothing_to_move: true`. It gave the cause `not_in_library` for each audio file and the cover. Also, **Move This Release…** shows only when two file hosts are connected (`crates/api/ui/editor.js` near line 5810). The user must drop each audio file and each cover from the computer.

For an artist who leaves a host such as Wavlake, the files are the primary part of the move. ADR 0287 item 26 offers a download of each file when the user adds a published feed, but a copy gets no such offer.

Recommendation: improvement. A copy offers the download of ADR 0287 item 26. A subsequent move can then send the files to the file host of the release. This needs an operator decision, because it changes ADR 0233 item 11.

Operator choice (2026-12-02): the recommendation, from a drawing. Status: decided in [ADR 0291](../archive/adr/0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md). Built in task 276e on 2026-12-03. A walk with a release build copied "Sink or Swim (EP)" from Music Index with "Bring the 5 audio files and the cover to my file host" selected. Studio downloaded the six files (19.6 MB) from their plain addresses. The draft then had six file operations, and each enclosure and the cover named the file host of the release, with the OP3 prefix of the new release. An API test examines the write to a local file host. Open: the new file names keep the file name of the source, for example `02-b9471140-0674-4884-bbb5-39ce9c4a000f.mp3`. ADR 0291 gives no rule for the names.

### Finding 46: a copy keeps the OP3 prefix, the website and the recipients of the source

The copy keeps each value of the found feed (ADR 0233 item 9). For a feed from Wavlake this gives three values that point to Wavlake:

- Each enclosure keeps `https://op3.dev/e,pg={GUID of the source}/…`. OP3 then counts the plays of the copy for the Wavlake feed, until the user changes the file.
- The website is `https://wavlake.com/sara-jade`.
- Each value block has the Wavlake node with `customKey` 16180339 and the Wavlake ID of the item as `customValue`. A payment then goes to the Wavlake account.

Review shows these values as added values, with no note. Recommendation: improvement. The sheet of a copy names the values that point to the host of the source. A possible rule: the copy puts the new GUID in an OP3 prefix. This needs an operator decision.

Operator choice (2026-12-02): the recommendation, from a drawing. Status: decided in [ADR 0291](../archive/adr/0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md). Built in task 276d on 2026-12-03. A walk with a release build copied "Sink or Swim (EP)" (5 tracks) from Music Index. The form showed "2 values point to wavlake.com" with "Leave out the website https://wavlake.com/sara-jade" and "Leave out the recipient Sara Jade via Wavlake in 5 tracks", each selected. The draft had the new GUID in each OP3 prefix, no website and no Wavlake node. The sheet check at 390 px and at 761 px gave no finding. A release with one track lists only the website, because one track cannot show a different `customValue` in each track.

### Finding 47: the tab Payments of a track does not fit at 761 px

The fit check of the walk gave a fault at 761 px. The content of the control "Payments" is 67 px in a box of 65 px (musicindex ADR 0065 R-FIT-3).

Status: corrected on 2026-12-02. musicindex ADR 0051 R-SEG-1 item 5 gives a label of a control that fills its width a minimum of 4 px at each side, and `tabsFit` uses that 4 px. The segments had 12 px. `.page-tabs .segment` in `crates/api/ui/styles.css` now has 4 px. A walk with a release build opened the tab **Payments** of a track, and the fit check at 390 px and at 761 px gave no finding.

## Findings 48 to 59: the walks of the White Triangles and TJ tutorials

These findings come from two walks of rc.35 (`2293211`) on 2026-12-02. The walks updated the White Triangles tutorial and the TJ tutorial to rc.35. Each walk used a test SFTP server and copies of the live feeds of the artist. The White Triangles walk wrote to the test server. The TJ walk stopped at the end of each Review, because a write sends a podping for the public feeds. The operator did not see these findings in use.

A finding with "Observed" comes from a screenshot or from the text of the page. A finding with "Inference" gives a result that no screenshot shows.

### Finding 48: the sheet "New Artist Page…" of a release starts with an empty name

On the tab **Release** of an album with no artist page, **Artist** > **New Artist Page…** opens "Make a new artist page" with an empty **Name**. The release has the author "White Triangles", and the user must type the same name again. Observed.

Recommendation: improvement. The sheet starts with the author of the release in **Name**.

Status: corrected on 2026-12-02. **New Artist Page…** of the release fields starts the sheet with the author of the release as a start value ([ADR 0065](../archive/adr/0065-the-core-applies-each-feed-rule.md)). A walk with a release build opened the sheet on "Overboard", and **Name** showed "Sara Jade".

### Finding 49: the page "Changes in the Catalog" gives rows that change nothing, and the same row two times

Observed in the White Triangles walk, after **New Artist Page…**:

- Two rows have the same title "White Triangles": one row for the release and one row for the new artist page. Only the type line tells them apart.
- The row of the release gives "Now: Independent, self-published" and "After: Independent, self-published". The row of "Tjukebox Records" gives "Now: Self-published" and "After: Self-published". These rows show no change.

Observed in the TJ walk, after **＋ Publish an artist** with three artists: the list has 38 rows with the same two lines, "Now: Independent, self-published" and "After: Independent, published by Doerfel-Verse". The user must scroll through them to find **Add https:// in 1 Feed** and **Write**.

Recommendation: improvement. Do not show a row with the same Now and After. Put the rows of the releases below the row of their artist, in a closed fold with a count, for example "21 releases of The Doerfels". Give each row its type in the title line.

Operator choice (2026-12-02): the recommendation, from a drawing. Status: decided in [ADR 0290](../archive/adr/0290-durations-from-the-files-undo-in-the-bar-paid-addresses-first-and-a-shorter-catalog-review.md). Built in task 275d on 2026-12-02. The core gives each row of `catalog_changes` its `medium` and its `artist_page_id`, and the list has only the rows whose place changes. A walk with a release build on the TJ data opened the Review after **＋ Publish an artist** with three artists. "What changes" showed four rows: "The Doerfels · Artist", "Elijah Lied · Artist", "Middle Season · Artist" and "Doerfel-Verse · Publisher". Each artist row had a closed fold, for example "22 releases of The Doerfels". The fit check at 390 px and at 761 px gave no finding.

### Finding 50: the left panel marks People while "Changes in the Catalog" shows

When the Review of a Catalog change shows, the left panel marks **People** as the current page. Observed in the two walks. The Review is not a People page.

Recommendation: defect. The left panel marks the page that opened Review, or marks no row.

Status: corrected on 2026-12-02. `changeSetView` in `crates/api/ui/people.js` gives a change set of the Catalog the area of Overview, and each place that opens that Review uses it. A test in `people.test.mjs` examines it. A walk with a release build on the TJ data opened the Review from Overview, and the left panel marked **Overview**.

### Finding 51: one button has three labels

The button that adds a payment recipient has three labels:

- "＋ Add recipients" in the empty tab **Value Routes** (`crates/api/ui/values.js` line 611).
- "Add a Recipient" in the list "This release needs 1 thing" (`crates/api/ui/feedcheck.js` line 61).
- "＋ Add a recipient" below a list that has recipients (`crates/api/ui/values.js` line 271).

The sheet that opens is "Add a Recipient" each time. Observed.

Recommendation: improvement. Use one label, "＋ Add a Recipient", in all places. musicindex ADR 0085 R-CASE-1 asks for title case on a button label.

Status: corrected on 2026-12-02. The two add rows say "Add a recipient". An add row uses sentence case, and the casing test exempts it. The checklist button keeps "Add a Recipient" in title case, because it is a button (musicindex ADR 0085 R-CASE-1). Thus the three places have the same words. The guide page `docs/user-guide/value-routes.md` uses the new words.

### Finding 52: one recipient shows "Give a split." and 100 % at the same time

After **Add the Recipient** on a new release, the row of the recipient shows "Give a split." and "—". The split bar shows 100.0 %, Review shows 100 %, and the checklist shows ✓. Observed. The text is in `crates/api/ui/values.js` line 238, when the recipient has no split.

Recommendation: improvement. When a release has one recipient, the sheet "Add a Recipient" puts the split 100. Then the row, the bar and Review agree.

Operator choice (2026-12-02): "Start at 100", from a drawing. [ADR 0289](../archive/adr/0289-the-only-recipient-of-a-block-starts-with-the-split-100.md) owns it. Status: corrected on 2026-12-02. `startSplits` in `crates/api/ui/recipients.js` gives the split 100 to the one recipient of an add to an empty block, and a test in `recipients.test.mjs` examines it. A walk with a release build removed the recipient of "First Light" and added it again. The row showed 100, "One recipient gets each payment." and 100.0 %, and the fit check at 390 px and at 761 px gave no finding.

### Finding 53: imported track files lose their number and get the same title

The walk dropped `01-new-song.wav` and `02-new-song.wav` on **Add tracks**. The two tracks got the title "new-song" and no track number. A release with two tracks got the kind "Single". Observed.

Recommendation: improvement. A number at the start of a file name gives the track number, and the title does not include it. Two tracks with the same title get a warning in **Add tracks**. The kind of a release with two or more tracks is not "Single" (inference: the kind comes from a count rule, and the code was not read).

Status: corrected on 2026-12-02. The title already left out the number. `track_number_or_file_name` in `crates/core/src/media.rs` now gives the leading number of the file name when the file has no track tag, on each import path. `sharedTitles` in `crates/api/ui/upload.js` gives the notice "2 tracks have the title …" in **Add tracks**. Tests in `media.rs` and `upload.test.mjs` examine them. The kind "Single" for two tracks is not a defect: ADR 0256 item 11 gives 1 to 3 tracks the kind "single". A walk with a release build imported `01-new-song.wav` and `02-new-song.wav`. The sheet showed the track numbers 1 and 2 and the notice, and the sheet check gave no finding.

### Finding 54: the undo notice moves the top bar down

After **Sign** and after **Publish**, the notice with **Undo** shows above the top bar. The top bar and the page move down. With three artists, the notice has three sentences on two lines. Observed.

Recommendation: improvement. The notice shows below the top bar or at the bottom of the window, and it does not move the page. A notice for many changes gives one short sentence, for example "3 artists are now published by Doerfel-Verse".

Operator choice (2026-12-02): the recommendation, from a drawing. It changes ADR 0228 and ADR 0282 item 95, so it needed a decision. Status: decided in [ADR 0290](../archive/adr/0290-durations-from-the-files-undo-in-the-bar-paid-addresses-first-and-a-shorter-catalog-review.md). Built in task 275c on 2026-12-02. A walk with a release build signed "New Shapes" to "Tjukebox Records" from Overview. No notice showed, the page did not move, and the bar showed **Undo** with **Redo** off. **Undo** put the artist back. A change of **Label** on the tab **Release** showed no notice, and the Undo of the page put back "Independent (no label)".

### Finding 55: "Independent, published by" is not clear

The notice and Review use "Independent, published by Doerfel-Verse" after **Publish**. "Independent" means "no label", but a reader can think that it means "no publisher". Observed text. The word comes from ADR 0282.

Recommendation: improvement. Use "No label · published by Doerfel-Verse", or show only the part that changes. This needs an operator decision, because ADR 0282 gives the words.

Operator choice (2026-12-02): the recommendation, from a drawing. Status: decided in [ADR 0291](../archive/adr/0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md). Built in task 276b on 2026-12-03. A walk with a release build on the TJ data opened the Review after **＋ Publish an artist** with three artists. Each artist row and each release row said "Publisher: self-published → Doerfel-Verse". The fit check at 390 px and at 761 px gave no finding.

### Finding 56: a payee row names an LNURL address that the feeds do not pay

On the TJ data, the row "Middle Season(mixing and mastering)" of **Payees with no person** shows "LNURL address middleseasonmusic@fountain.fm" on its first line. The 7 feeds of this row pay the fountain.fm node with keysend. The wallet page shows the same first line. Observed. Inference: the first line shows the address that the lookup found, not the address in the feeds.

Recommendation: improvement. The first line shows the address that the feeds pay. The found address shows as a proposal, for example "Can use middleseasonmusic@fountain.fm", near **Use the LNURL Address**.

Operator choice (2026-12-02): the recommendation, from a drawing. It changes ADR 0207 item 40, so it needed a decision. Status: decided in [ADR 0290](../archive/adr/0290-durations-from-the-files-undo-in-the-bar-paid-addresses-first-and-a-shorter-catalog-review.md). Built in task 275a on 2026-12-02. Correction of the cause: in the TJ data, 2 feeds pay `middleseasonmusic@fountain.fm` and 7 feeds pay the node, so the row has 9 feeds. Each address of this wallet is paid, so the LNURL line stays first under ADR 0290, and a walk with a release build showed it so. The case of a wallet with an unpaid address has Node tests in `recipients.test.mjs`. The walk data has no such wallet, because Studio builds the recipient table again from the feeds at each start. The visual check of that case is open.

### Finding 57: "Different addresses" does not tell the user what to do

The card of a file host shows **Different addresses** for a feed that has an address with no `www`, for example "Come Back To Me" at `https://doerfelverse.com/feeds/come-back-to-me.xml`. The public address of the folder is `https://www.doerfelverse.com/`. The card gives no step. Observed.

The address in this row breaks inside a word at 390 px and at 761 px (musicindex ADR 0065 R-FIT-3). The element has no `data-fit-allow-break`. The row is in `crates/api/ui/app.js` near line 3236. Observed in the fit check.

Recommendation: defect for the fit fault. Improvement for the text: say that the two addresses name the same folder when only `www` is different, and give one step. This needs an operator decision, because [ADR 0283](../archive/adr/0283-feed-moves-and-retirement.md) item 8 gives the rule that compares the public addresses.

Status of the fit fault: corrected on 2026-12-02. Each address of the card has `data-fit-allow-break`, also the address, the relays and the Blossom servers of an nsite card. A walk with a release build on the TJ data showed the row, and the fit check at 390 px and at 761 px gave no finding. Status of the text: Operator choice (2026-12-02): the recommendation, from a drawing. Status: decided in [ADR 0291](../archive/adr/0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md). Built in task 276c on 2026-12-03. A walk with a release build on the TJ data read the two doerfelverse.com addresses of "Come Back To Me". They gave the same file, and the card showed no row. With a recorded result "different_files", the row showed the feed address, the folder address and the step. The fit check at 390 px and at 761 px gave no finding.

### Finding 58: a write replaces the generator text with no note

The White Triangles feed had the generator "Handcrafted by Tjunta from Demu Open Source Template v0.1.1". The TJ feeds had "Sovereign Feeds". Each write puts "Music Index Studio 0.1.0-rc.35" ([ADR 0265](../archive/adr/0265-a-changed-feed-names-studio-as-its-generator.md)). Review shows it as one of the changes. An artist who made the feed by hand can remove a credit by accident. Observed.

Recommendation: improvement. Review names the old generator one time, for example "Studio replaces the generator Handcrafted by Tjunta…". This needs an operator decision, because ADR 0265 owns the tag.

Operator choice (2026-12-02): the recommendation, from a drawing. Status: decided in [ADR 0291](../archive/adr/0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md). Built in task 276a on 2026-12-03. A walk with a release build opened the Review of "White Triangles". The notice named "Handcrafted by Tjunta from Demu Open Source Template v0.1.1" above the changes, at 1280 px and at 390 px.

### Finding 59: the feed check of an imported release asks for durations that Studio can read

The White Triangles feed has no `itunes:duration` on its five tracks. The feed check shows five rows "no duration", each with **Open the Track**. The user must type each duration by hand. Observed. Inference: Studio can read the duration from the audio file, because **Add tracks** reads it for a new track.

Recommendation: improvement. The finding gives one button, for example **Read the Durations**, that reads each audio file and puts the durations in the draft.

Operator choice (2026-12-02): the recommendation, from a drawing. It is a new action of the feed check, so it needed a drawing. Status: decided in [ADR 0290](../archive/adr/0290-durations-from-the-files-undo-in-the-bar-paid-addresses-first-and-a-shorter-catalog-review.md). Built in task 275b on 2026-12-02. A walk with a release build opened the feed check of "White Triangles". It showed "5 tracks have no duration" with **Read the Durations**. The walk browser has no internet in the sandbox, so the first read gave "Studio read 0 durations. 5 files did not load." The walk then served the files over local https. The read gave "Studio read 5 durations.", the five rows went away, and Review showed "Duration: none → 00:00:25" for each track. The sheet check and the fit check gave no finding in the sheet.

### Finding 60: a changed file address in Review breaks inside a word

Observed on 2026-12-02 in the walk of task 275b. The Simplified view of Review shows a changed audio file address as "Audio file · Address" with the old and the new address on one line. At 390 px, the address breaks inside a word, for example "%20Rings" (musicindex ADR 0065 R-FIT-3). The line has no `data-fit-allow-break`. The walk changed the addresses for the check, but a real change of a file address gives the same line.

Recommendation: defect. Give the address parts of a Review line `data-fit-allow-break`.

Status: corrected on 2026-12-03. `FieldRow` in `crates/api/ui/editor.js` gives the text of a Review line through `breakableText`, so each address part has `data-fit-allow-break` and other words do not break. A walk with a release build opened the Review of "White Triangles" with five changed audio addresses. The fit check at 390 px and at 761 px gave no finding.

### Finding 61: a copy that leaves out the host node can have no payment recipient

Observed on 2026-12-03 in the walk of task 276d. In "Sink or Swim (EP)" on Wavlake, the Wavlake node is the only recipient of each track and of the channel. With the selected checkbox, the copy has no payment recipient. The form does not say this. The release checklist asks for a recipient after the make.

Recommendation: improvement. When the selection leaves no recipient, the form says so and names the next step, for example "The release then has no payment recipient. Add one on Value Routes." This needs a drawing, because ADR 0291 does not give the text.

Operator choice (2026-12-03): the recommendation, from a drawing. Status: decided in [ADR 0292](../archive/adr/0292-a-copy-names-a-missing-recipient-brought-files-get-track-names-and-the-sheet-line-names-the-change.md) items 1 to 3. Task 277 builds it.

### Finding 62: a new release can get the file name of a different feed on the same file host

Observed on 2026-12-03 in the walk of task 276d. The walk data had a copy of "Sink or Swim (EP)" at `sink-or-swim-ep.xml`. A second copy of the same release got the same file name and the same public address on the same file host. `feedFileStart` in `crates/api/ui/addfeeds.js` makes the name from the title only. The first write of one feed then replaces the file of the other feed.

Recommendation: defect. The form or the core refuses a file name that a feed of the same file host already has, or proposes a free name, for example `sink-or-swim-ep-2.xml`. Examine first if the core refuses it at the write.

Status: corrected on 2026-12-03. The core refused only a file that the host already has, and the copy of the walk was never written. `new_feed_with` in `crates/core/src/pipeline.rs` now also refuses a path that a feed of the same file host has, with `file_exists`. `freeFeedFile` in `crates/api/ui/addfeeds.js` proposes `sink-or-swim-ep-2.xml` and so on. A core test and a Node test examine them. One API test made two feeds with the path `second.xml` on one file host, and it now uses its own path.

### Finding 63: the start notice "Studio took 2 newer files from outside Studio. Your edits stay." is not clear

Observed on 2026-12-03 in the operator check of rc.35 with the release binary on the operator's data. At the start, Overview showed "Studio took 2 newer files from outside Studio. Your edits stay." with **Show the List**. `startNotice` in `crates/api/ui/outsidecheck.js` makes the text (ADR 0288 item 9). The operator found the text not ideal.

Possible causes (inference, not confirmed with the operator):

- "Files" is a word of the file host. The person thinks of releases and pages, and the other line of the same notice uses `kindsText`, for example "2 releases".
- The notice does not name the feeds. The person must open the list to know which releases changed.
- "Your edits stay" also shows when no feed of the notice had edits. The answer `taken` (no edits) and the answer `merged` (edits kept) get one text.
- The text does not say who or what changed the feeds, or that the person must make no selection.

The notice also stayed on Overview for some hours after the start, during the whole check.

Recommendation: improvement. Get the cause from the operator, then show drawings of two or three texts before a change. ADR 0288 item 9 gives the notice, thus a change of the text can make an amended ADR necessary.

Shared words (orchestrator, 2026-12-03): the text follows musicindex ADR 0085 R-MSG-1.

Operator choice (2026-12-03): the notice names the feeds in music words and says that the person must do nothing. The button opens the changes of finding 64. Example without edits: "1 release and 1 page changed outside Studio. Studio now shows the new versions." with **What Changed**. Example with edits: "1 release changed outside Studio. Studio added the changes to your edits." The count words come from `kindsText`.

Status: built. Task 287 builds it, with [ADR 0307](../archive/adr/0307-the-start-notice-names-the-changes-from-outside-and-a-sheet-shows-them.md).

### Finding 64: the list of the start notice names the feeds, but not their changes

Observed on 2026-12-03 in the operator check of rc.35. **Show the List** of the start notice opened "Changed Feeds" with "HeyCitizen's Test Album" and "HeyCitizen". A row opened the page of the feed with "No changes" in the top bar. The person expected to see what changed. ADR 0288 item 10 gives only the list sheet of ADR 0269 item 16. No screen shows the difference between the earlier copy of Studio and the hosted file that Studio took.

Recommendation: improvement. The list or the page shows the changes that Studio took, for example as the lines of a Review in a read-only sheet. Show drawings first. This needs an amended ADR 0288, and the core must keep the earlier copy to calculate the difference (ADR 0278 item 70: the UI calculates no difference).

Operator choice (2026-12-03): the recommendation. Each row of the list names the count of changes and the writer, and opens a read-only sheet with the lines of a Review: before and after. The core keeps the earlier copy to calculate the difference.

Operator choice (2026-12-04, drawing): as drawn. The notice gives **What Changed**. The sheet "What changed outside Studio" has one row for each feed, with the count of changes and the writer. A row opens a read-only sheet with the lines of a Review, before and after, and **Close**. It has no **Write**.

Status: built. Task 287 builds it, with [ADR 0307](../archive/adr/0307-the-start-notice-names-the-changes-from-outside-and-a-sheet-shows-them.md).

### Finding 65: a page shows its release links in two places

Observed on 2026-12-03 in the operator check of rc.35, on the artist page "HeyCitizen". The group **Releases** and the section "Linked releases" show the same three releases.

The two show one list: the `podcast:remoteItem` links of the page. The group gives the cover, the facts and the drag handle. The section gives a position menu, **Remove**, **Change…** and **Add a Release**. Two controls change one sequence. [ADR 0282](../archive/adr/0282-catalog-and-overview.md) item 118 keeps this as an open point.

Recommendation: improvement. Keep one list, the group **Releases**. Its **…** menu gets the remove of the link and the change of the roles. The group gets a row for a link to a release that is not in the collection. Then remove the section "Linked releases". 

Show mockups first. An ADR then closes ADR 0282 item 118.

Operator choice (2026-12-03): the recommendation.

Status: built. Task 281 builds it, with [ADR 0296](../archive/adr/0296-one-release-list-catalog-count-words-an-artist-in-each-place-the-overview-bar-and-the-track-handle.md).

### Finding 66: two rows of the tab Profile of a person repeat a tab

Observed on 2026-12-03 in the operator check of rc.35, on the person "MaryKateUltra". The tab **Profile** has the rows "Credits" and "Payment addresses". Each row only opens the tab with the same name (`crates/api/ui/people.js`, `tab: 'feeds'` and `tab: 'payment'`). [ADR 0281](../archive/adr/0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md) item 15 and [ADR 0278](../archive/adr/0278-people.md) item 124 give the rows. The row "Check your feeds" opens its own page, and no tab opens that page.

Recommendation: improvement. Remove the rows "Credits" and "Payment addresses" from the tab **Profile**, and keep the row "Check your feeds". The summary lines of the two rows go away, and the tabs show the full values. Show a drawing first. An ADR then changes ADR 0281 item 15 and ADR 0278 item 124.

Operator choice (2026-12-03): the recommendation. Remove the rows "Credits" and "Payment addresses", and keep "Check your feeds".

Operator choice (2026-12-03, drawing): the tab **Profile** keeps "Check your feeds" below the Nostr keys, with no rows "Credits" and "Payment addresses".

Operator choice (2026-12-03, drawing): one list, the group **Releases**. A listed row keeps its drag handle. Its **⋯** menu has the four moves, **Change Roles…** and **Remove from This Page**. A row with "does not list it yet" has **Add to the List** in its menu. A link to a release that is not in the collection has its own row with its address and "Not in your collection". **Add a Release** is the last row. The section "Linked releases" is removed.

Status: built. Task 280 builds it, with [ADR 0294](../archive/adr/0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md).

### Finding 67: "Link to an Artist or Label Page" does not say which page, and a person links to an unrelated page with one click

Observed on 2026-12-03 in the operator check of rc.35, on the person "MaryKateUltra". The text of the add row is "Link to an Artist or Label Page". The text does not say that the page is the artist or label page that this person already has. The sheet "Find on Music Index: MaryKateUltra" found no feed with the name. But the group "Your artist and label pages" offered "HeyCitizen · Artist", a page of a different artist. One selection links the person to that page and fills the fields.

Recommendation: improvement, in two parts:

- A new text that names the page that this person already has, for example "Link to This Person's Artist or Label Page". The operator gave the idea "link to this artist/label's existing page".
- Make an accidental link to an unrelated page less probable. Examples are:
  - Show the pages that match the name first.
  - Put the other pages in a closed fold.
  - Ask a confirmation that gives the two names when they are different.

Show drawings first. The operator wants to think about the second part.

Operator choice (2026-12-03): both parts of the second item. The pages with the name of the person show open, the other pages are in a closed fold, and a confirmation shows when the name of the selected page differs from the name of the person. The operator gave weight to the confirmation.

Operator choice (2026-12-03) for the text: "Link to Their Artist or Label Page".

Operator choice (2026-12-03, drawing): the sheet "Link {name} to a page" has the group "Pages with this name" open and the fold "Other pages in your collection (N)" closed, then **Find on Music Index**. A page with a different name opens the confirmation "Link to a page with another name?" with the two names and **Cancel** and **Link Anyway**.

Status: built. Task 280 builds it, with [ADR 0294](../archive/adr/0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md).

### Finding 68: the menu "Usual role" does not put the roles of the person first

Observed on 2026-12-03 in the operator check of rc.35, on the person "MaryKateUltra". The feeds give the person two roles, host and vocalist. The menu "Usual role" selected one of the two, "Host". The other role has no special place in the menu, and the full role list ([ADR 0112](../archive/adr/0112-a-credit-role-comes-from-a-list.md)) does not put the music roles first.

Recommendation: improvement. The menu shows first the roles that the feeds give the person, then the music roles, then the other roles of the list. Show a drawing first.

Operator choice (2026-12-03, drawing): the menu starts with the group "In your feeds": the roles that the feeds give the person. Then the group Music and the other groups follow as now.

Status: built. Task 280 builds it, with [ADR 0294](../archive/adr/0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md).

### Finding 69: the sheet "Find a Nostr profile" starts with an empty field

Observed on 2026-12-03 in the operator check of rc.35. **Add a Nostr Key** on the person "MaryKateUltra" opened "Find a Nostr profile" with an empty field "Name, npub or NIP-05 address".

Recommendation: improvement. The field starts with the name of the person.

Operator choice (2026-12-03, drawing): the field starts with the name of the person, and Studio searches at once.

Status: built. Task 280 builds it, with [ADR 0294](../archive/adr/0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md).

### Finding 70: a search for the name of a Nostr profile does not find it

Observed on 2026-12-03 in the operator check of rc.35. In "Find a Nostr profile", a search for "marykateultra" gave "Studio found no profile". A search for the npub of the same profile found "marykateultra", with its picture.

Research on 2026-12-03 (the research note `research_notes/studio/nostr-profile-name-search.md` of `../musicindex-research`, research commit 2690d0e, on Studio commit 1abaeef):

- The default search relay `wss://search.nos.today` sent the first event for "marykateultra" after approximately 14.5 s, and EOSE after 17.9 s to 18.8 s. The result had the correct key. Studio stops the relay request after `SOURCE_LIMIT`, 5 s, in `crates/core/src/profiles.rs`.
- At the deadline, `fetch_until` in `crates/core/src/connector/relay.rs` gives `Ok` with no events. `name_sources` adds "relay" to the failed list only for an `Err`. Thus the sheet said "Studio found no profile", and not that the relay did not answer.
- The musicindex feed search gave no feed for the name. In one measurement, `wss://relay.ditto.pub` gave the correct profile and EOSE after 1.2 s.

The main session read `SOURCE_LIMIT`, `DEFAULT_SEARCH_RELAY` and the failed list of `name_sources` in the code. The times come only from the research note.

Recommendation: defect. Options from the note, for a decision of Studio:

- A faster default search relay, or two search relays at the same time.
- A longer limit for the relay source.
- A mark "the relay did not answer" when the deadline comes before EOSE.

Status: built. Task 279 corrects it, and the other options stay open.

### Finding 71: one pencil icon has two meanings

Observed on 2026-12-03 in the operator check of rc.35. The head of a person shows a pencil that edits the nickname. A changed field shows a pencil as the mark of a change that is not saved ([ADR 0280](../archive/adr/0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md)).

Recommendation: decision. Select a different icon for one of the two. Show drawings first. The change mark is a shared rule (musicindex ADR 0105), so a change of that mark needs a record in `../musicindex`.

Operator choice (2026-12-03): the change mark gets a different icon, and the pencil stays for an edit. The operator asked for research first: is there a usual mark for a change that is not saved that is not a dot and not a pencil? The change mark is musicindex ADR 0105, so the main session sent the choice to the orchestrator. Note: musicindex ADR 0111 gives the asterisk to a required field, so the asterisk cannot also be the change mark.

Orchestrator note (2026-12-03): in musicindex ADR 0105 R-CHANGED-2 item 4, the pencil with the accessible name "Not saved" is the necessary mark, and the tint and the edge only help. Thus the new mark also has that accessible name. The orchestrator owns the research and the record.

Research (orchestrator, 2026-12-03, `../musicindex-research` commit 1f08ef1): no design system gives a standard icon for one changed field. The pattern with the most examples is a bar at the left of the field (VS Code Settings, Sanity Studio, Unity Inspector). A return arrow (Unreal, Godot) is also the action that removes the change. A text "Not saved" takes space in each row. The orchestrator recommends a teal bar of 3 px at the left of the field in the token `changed`, with the accessible name "Not saved". A changed tab can show a count, for example "General (2)". After the rc.35 check, the main session makes one drawing with the bar, the return arrow and the text, in the two themes, with a changed tab, for the operator.

Status: built. Task 283 builds it, with [ADR 0301](../archive/adr/0301-a-changed-field-has-an-undo-button.md).

### Finding 72: the lines of the sheet "Correct the Feeds" state a result, not an action

Observed on 2026-12-03 in the operator check of rc.35, in "Correct the Feeds: MaryKateUltra". Each line of a change states a result, for example "Each credit of MaryKateUltra gets the Nostr key of marykateultra". The feed row gives "No Nostr key in the credit" two times. That line gives the state of the feed, and it does not name the track or the change. `correctOptions` in `crates/api/ui/people.js` makes the lines.

Operator choice (2026-12-03): each line names the action, for example "Put their Nostr key into each credit", and not the result "X gets the Nostr key of Y". The main session proposed a count and a value in each line, and the operator did not select it.

Recommendation: show a drawing with an action line for each change and an action line for each track of the feed row. Then an ADR gives the texts.

Operator choice (2026-12-03, drawing): action lines with no count, for example "Put their Nostr key into each credit". Each feed row names each track and its action, for example 'Track 4 "Lies": put their Nostr key'.

Status: built. Task 280 builds it, with [ADR 0294](../archive/adr/0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md).

### Finding 73: the sheet "Correct the Feeds" shows changes that change nothing

Observed on 2026-12-03 in the same sheet. "Role" showed, but both credits had a role. "Picture and information address" showed, but the person had no picture. "Replace other addresses named" showed a warning for a payment that Studio did not find. `correctAvailable` in `crates/api/ui/people.js` shows a row when the person has the type of value, not when a selected feed needs the change.

Recommendation: improvement. A row shows only when the core finds a change for it in the selected feeds (ADR 0278 item 70). Show a drawing first.

Operator note (2026-12-03): the texts of the rows use neutral words, for example "their", and not "her" or "his". The operator did not select an option yet.

Operator choice (2026-12-03): the recommendation. A row shows only when the core finds a change for it in the selected feeds.

Operator choice (2026-12-03, drawing): a sheet with no row "Role" when each credit has a role, and no row "Picture" when the person has no picture.

Status: built. Task 280 builds it, with [ADR 0294](../archive/adr/0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md).

### Finding 74: a removed website of a person has no mark in its group, and one remove counts as 2 changes

Observed on 2026-12-03 in the operator check of rc.35, on the person "MaryKateUltra". The person had one website, `https://homegrownhits.xyz`, the default. After **Remove**, the group "Websites" said "No website yet." with no mark of the change. Only the tab **Profile** had the pencil. The top bar said "2 changes not saved" after one action of the operator.

[ADR 0280](../archive/adr/0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md) item 13 gives the pencil to the summary line of a list with a removed entry. [ADR 0281](../archive/adr/0281-a-track-page-has-tabs-and-the-profile-of-a-person-holds-its-values.md) item 19 gives the pencil to the tab **Profile**.

Inference, not examined in the code: the remove of the default website also changes the default, and the top bar counts the two.

Recommendation: defect to examine. The group of a list with a removed value shows the mark, and the count of the top bar agrees with the actions of the person. Examine the count in the code first.

Status: built. Task 279 corrects it.

### Finding 75: the counts of a Catalog row have no words

Observed on 2026-12-03 in the operator check of rc.35. In the left panel, "HeyCitizen" shows "3 · 0", and "TestLabel2" and "TestPublisher" show "0". The first number of "HeyCitizen" is its releases, and the second number is the pages that it publishes. A page with only the role `hosting` shows only the count of the pages below it. Only `countLabel` in `crates/api/ui/shell.js`, the label for a screen reader and the hover text, gives the words. The screen shows the numbers with no words.

Operator choice (2026-12-03): record the finding. Recommendation: show what each number counts, or show one number with a clear meaning. Show drawings first.

Shared words (orchestrator, 2026-12-03): a count of releases follows musicindex ADR 0085 R-WORD-9, for example "2 albums · 5 singles", or "17 releases". Studio gives a word for the count of pages.

Operator choice (2026-12-03): short words, and no zero count. Examples: "3 releases", "1 artist", "no pages" for a publisher with nothing below it.

Operator choice (2026-12-03, drawing): the count is a second line below the title, in small text, for example "6 releases", "2 artists · 4 releases" and "no pages". The rows "No artist yet" and "Other feeds" give their count in words too, for example "9 releases" and "1 feed".

Status: built. Task 281 builds it, with [ADR 0296](../archive/adr/0296-one-release-list-catalog-count-words-an-artist-in-each-place-the-overview-bar-and-the-track-handle.md).

### Finding 76: the track list of a release uses a position menu, and has no track art

Observed on 2026-12-03 in the operator check of rc.35, on "The Heycitizen Experience". Each track row has a position menu (1, 2, 3 …), the title and the duration. The release list of a page has a drag handle (finding 65).

Operator proposal: show a small art of each track, and use a handle to change the sequence, not the numbers in a menu.

Recommendation: improvement. Show drawings first. Each function works from the keyboard ([ADR 0010](../archive/adr/0010-studio-uses-the-afterglow-direction.md)), so a handle needs a keyboard move, for example the moves of the **…** menu of a release row. [ADR 0081](../archive/adr/0081-a-position-menu-sets-the-sequence-of-a-list.md) gives the position menu, so an ADR must change it. A track with no art of its own shows the release cover.

Operator choice (2026-12-03, drawing): a track row has a drag handle, the track number as plain text, a small art, the title and the duration. Its **⋯** menu has the four moves. A track with no art of its own shows the release cover, faded.

Status: built. Task 281 builds it, with [ADR 0296](../archive/adr/0296-one-release-list-catalog-count-words-an-artist-in-each-place-the-overview-bar-and-the-track-handle.md).

### Finding 77: "Information address" of a credit, and a picture address with no help

Observed on 2026-12-03 in the operator check of rc.35, in the credit "MaryKateUltra · Vocalist" of track 4. The field of the `href` of `podcast:person` has the label "Information address". The field "Picture address" is empty, but the Nostr profile of the person has a picture.

Operator proposal: name the field "Website", if possible. The field "Picture address" helps to find a picture, in this example from the Nostr profile.

Recommendation: improvement. The glossary of `../musicindex` gives "Information address" for the `href` of `podcast:person`, with Studio as owner. Thus a new word also changes that glossary row, through the orchestrator. The people of Studio already use "Websites" for these values. For the picture, the field offers the picture of the Nostr profile of the key of the credit, as a proposal with **Use** ([ADR 0280](../archive/adr/0280-a-people-value-is-a-proposal-and-a-changed-field-shows-its-change.md)). Show a drawing first.

Shared record: the glossary row "Website (of a person)" for the `href` of `podcast:person`, with Studio as owner (`../musicindex` commit 8591fb2, not pushed). The field label is "Website".

Operator choice (2026-12-04, drawing): a proposal with **Use**, as a People proposal of ADR 0280. Below the empty field, a small picture and the address in the muted color, with the line "From the Nostr profile:". Nothing goes into the draft before **Use**.

Status: built. Task 286 builds it, with [ADR 0306](../archive/adr/0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md).

### Finding 78: a picture from the credits says "Added in Studio"

Observed on 2026-12-03 in the operator check of task 270. The person "Richard M Stallman" came from a suggestion. Both credits of the suggestion have the picture `https://stallman.org/Richard_Stallman_at_LibrePlanet_2019.jpg`. On the tab **Profile**, the website of the same credits has the line "From "The Heycitizen Experience" on files.heycitizen.xyz". The picture has the line "Added in Studio", but the person did not add it. The sheet "Check: Richard M Stallman" did not list the picture as an item.

Recommendation: defect to examine. The picture gets the source line of the credits, as the website does. Examine also why the sheet lists the website but not the picture.

Status: built. Task 279 corrects it. The sheet "Check: {name}" offers no picture yet, and that stays open.

### Finding 79: the delete sheet "What do you want to do?" looks like it contradicts itself

Observed on 2026-12-03 in the operator check of rc.35, on a feed at `music.cancelbandcamp.com`. The sheet had three rows: "Put the feed on a different file host", "Take the feed out of the apps" with "The file stays. You can stop this later.", and "Delete the file" with "Music Index does not hold this feed." The operator asked how the second row can be correct when the third row is correct.

Cause: the line of the third row gives the reason why Studio permits the delete ([ADR 0283](../archive/adr/0283-feed-moves-and-retirement.md) items 98 to 102), not what the delete does. The retire of the second row writes "Hide from apps" (item 108), and that tells the other apps, such as Podcast Index, to remove the feed. Music Index does not hold this feed, but other apps can still hold it. Thus the two rows are both correct, but the texts do not say why. Also, item 98 gives the title "Remove the file", and the UI shows "Delete the file".

Recommendation: improvement. The line of the delete says what happens to the apps, for example "Apps that still list this feed lose it with no notice." When the feed is not retired, the sheet says that the retire tells the other apps first. Show drawings first. An ADR then changes ADR 0283 items 97 and 98.

Shared words (orchestrator, 2026-12-03): the sheet names the result of the action (musicindex ADR 0085 R-CONFIRM-1 item 2). The sheet and ADR 0283 item 98 use the same word.

Operator choice (2026-12-03): the short text. The delete row says "The feed stops working in each app."

Operator choice (2026-12-03, after the explanation of the rows): the third row is "Delete the feed", to match the other rows. The row "Take the feed out of the apps" does not show when "Hide from apps" is already on in the hosted feed.

Status: built. [Task 284](../tasks/studio-v1-task-284-the-retire-findings-of-the-rc35-check.md) builds it, with [ADR 0300](../archive/adr/0300-the-retire-rows-the-section-retire-and-remove-and-the-file-list-of-a-delete.md).

### Finding 80: "Feed facts" holds the domain warning and Remove from Collection

Observed on 2026-12-03 in the operator check of rc.35. The fold "Feed facts" of a release holds the address source, the feed GUID, the file, the version and the announcement. The same fold holds the domain warning "Keep the domain …" and **Remove from Collection**. A person who opens the fold to copy the GUID sees a destructive button. A person who wants to remove the feed must know that the button is in a fold with a different name.

Operator choice (2026-12-03): the recommendation. Recommendation: "Feed facts" keeps only the facts. A separate section at the end of the page, for example "Leave this feed", holds the domain warning, the Retire steps of a feed with a file host and **Remove from Collection**. Show a drawing first. An ADR then gives the section.

Operator choice (2026-12-03, drawing): "Feed facts" keeps only the facts. The last section of the page has the heading "Retire and remove". It holds the domain warning, the Retire block of a feed with a file host and **Remove from Collection**.

Status: built. [Task 284](../tasks/studio-v1-task-284-the-retire-findings-of-the-rc35-check.md) builds it, with [ADR 0300](../archive/adr/0300-the-retire-rows-the-section-retire-and-remove-and-the-file-list-of-a-delete.md).

### Finding 81: a required field has no mark

Observed on 2026-12-03 in the operator check of rc.35, in the sheet "New release". The title, the artist page and the other values that the release needs have no mark. **Make the Release** stays off until they have values, and the sheet does not say which field is missing.

Operator proposal: follow the usual rule of apps and web forms: a required field has a mark in red text.

Recommendation: improvement for the three apps. The rule is shared, so a record in `../musicindex` owns it (musicindex ADR 0085). The main session told the orchestrator on 2026-12-03. Studio uses the `--error` token for the red ([ADR 0018](../archive/adr/0018-passphrase-strength-and-error-color.md)). Show drawings first.

Shared record: musicindex ADR 0111 (`../musicindex` commits a4c082a and eaadc30, not pushed). The task after the check builds R-REQUIRED-1 to R-REQUIRED-4 and R-REQUIRED-6 in "New release" and in each other form of Studio with a required field. R-REQUIRED-6 gives a missing field a red edge and a red error line, and the submit button stays off. ADR 0111 open point 1 gives the time when the red shows, and the task builds the recommended time.

Status: built. Task 286 builds it, with [ADR 0306](../archive/adr/0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md).

### Finding 82: the success notice of a write has no check mark, and its box changes height

Observed on 2026-12-03 in the operator check of rc.35, after the first write of the release "Retire Check" with a podping. The notice said "Music Index has your write of 12/3/2026, 3:19:53 PM." with **Dismiss**. The success line has no green check mark. The step "Sent" of the earlier state had one. The box kept an empty space below **Dismiss**. The operator saw the box become smaller when the state changed, so the content below it moved.

Task 269 keeps a space for the notice when the page opens. It does not give the height of the box when the state changes from "not read yet" to "has your write".

Recommendation: defect to examine. The success line gets the check mark of the other success states. The box does not change height when the state changes, and it has no empty space. Examine first which state gives which height.

Status: built. Task 279 corrects it.

### Finding 83: the words of the retire, and step 1 is marked done before the write

Observed on 2026-12-03 in the operator check of task 271, on the release "Retire Check".

- The first row of "What do you want to do?" is "Put the feed on a different file host" ([ADR 0283](../archive/adr/0283-feed-moves-and-retirement.md) item 96).
- After **Take the feed out of the apps**, the head line of the Retire block said "Write the draft to start" (`retireHeadLine` in `crates/api/ui/feeddelete.js`). The text does not say that the person selects **Review** in the top bar to start.
- Step 1 "The feed asks to be removed" had the done mark, with "Hide from apps is on in the draft." `retireSteps` gives the mark for the state `draft_only` as for `written`. No app knows about the retire before the write. This item is an observation of the main session.

Operator choice (2026-12-03): the first row says "Move the feed to a different file host". The head line names **Review**, for example "Select Review to start". Step 1 also gets its own **Review** button before the write, in addition to the button of the top bar.

Recommendation: improvement. Step 1 gets the done mark only after the write. Show a drawing first. An ADR then changes ADR 0283 item 96 and [ADR 0284](../archive/adr/0284-the-buttons-of-the-retire-block-are-on-their-steps.md) item 4.

Operator choice (2026-12-03) for the text: the head line says "Review and write to start", and step 1 has **Review**. Step 1 also says "Not written yet." until the write.

Operator choice (2026-12-03, drawing): before the write, the head line says "Review and write to start.", step 1 has **Review** and "Not written yet.", and step 2 says "Waits for step 1.". After the write, step 1 has the done mark and "Written at {time}, with a podping.". The third step is "Delete the feed".

Status: built. [Task 284](../tasks/studio-v1-task-284-the-retire-findings-of-the-rc35-check.md) builds it, with [ADR 0300](../archive/adr/0300-the-retire-rows-the-section-retire-and-remove-and-the-file-list-of-a-delete.md).

### Finding 84: step 2 of the retire asks for a check that the person cannot judge

Observed on 2026-12-03 in the operator check of task 271. The retire of "Retire Check" was written at 3:30:03 PM, with a podping. Step 2 said "Music Index still holds this feed." with "Checked at 03:30:04 PM" and **Check Again**. Studio checked one second after the write, before Music Index could read the podping. The operator asked why a second check is necessary when the step says that Studio checked.

Cause: Studio reads Music Index only when the page opens and when the person selects **Check Again** ([ADR 0283](../archive/adr/0283-feed-moves-and-retirement.md) item 109). Music Index removes the entry only after it reads the new feed. The step does not say that Music Index needs time, or when to check again.

Recommendation: improvement. After a write of the retire, Studio checks again by itself at intervals for a limited time, and the step says so, for example "Music Index reads the feed after the podping. Studio checks again by itself." **Check Again** stays for a later visit. Show a drawing first. An ADR then changes ADR 0283 item 109.

Shared words (orchestrator, 2026-12-03): the text follows musicindex ADR 0085 R-MSG-1.

Operator choice (2026-12-03): the recommendation. After the write of a retire, Studio checks again by itself, for example each 30 seconds for 10 minutes, and the step says so. **Check Again** stays. The operator also chose not to add a Podcast Index key: the text "Studio cannot check Podcast Index." stays.

Operator choice (2026-12-03, drawing): after the write, step 2 says "Music Index reads the feed after the podping. Studio checks again by itself for 10 minutes.", then "Checked at {time}" with **Check Again**, then "Studio cannot check Podcast Index.". It shows no countdown.

Status: built. [Task 284](../tasks/studio-v1-task-284-the-retire-findings-of-the-rc35-check.md) builds it, with [ADR 0300](../archive/adr/0300-the-retire-rows-the-section-retire-and-remove-and-the-file-list-of-a-delete.md).

### Finding 85: "Also delete the audio and image files" gives only a count

Observed on 2026-12-03 in the operator check of task 271, in "Delete the Feed File" of "Retire Check". The row "Also delete the audio and image files" has one checkbox and the line "Studio deletes 2 files. 0 files stay: 0 pointer files, and 0 files that another feed uses." The row does not name the files. Review then names them, each with **Undo**.

Operator choice (2026-12-03): when the person opens the row, it shows a list of the files, each with its own checkbox.

Recommendation: show a drawing first. The core gives the list of the files, and the UI calculates no rule ([ADR 0065](../archive/adr/0065-the-core-applies-each-feed-rule.md)).

Operator choice (2026-12-03, drawing note): the list of the files has **Select All** and **Deselect All**. The operator selected no layout. Main session choice: the recommended drawing, a fold "Show the files ({n})" below the row, each file with its checkbox, its type and its size, then the files that stay with their reason.

Status: built. [Task 284](../tasks/studio-v1-task-284-the-retire-findings-of-the-rc35-check.md) builds it, with [ADR 0300](../archive/adr/0300-the-retire-rows-the-section-retire-and-remove-and-the-file-list-of-a-delete.md).

### Finding 86: Review of a deleted feed says "The draft is the same as the hosted file" and offers a file host

Observed on 2026-12-03 in the operator check of task 271. After the write of the delete of "Retire Check", **Review** in the top bar was still on. Review said "The draft is the same as the hosted file." and "Studio cannot write to the file host of this feed. Connect that file host, or move the feed to a file host that you connected." with **Connect the File Host of This File**, **Move to This File Host** and **Discard the Draft**. The hosted file does not exist after the delete, and the file host is connected.

The page of the deleted feed has more states that do not agree with the delete:

- The head says "Single · Read-only", but the file host is connected.
- The release checklist says "This release has each thing it needs." with a check mark for "Cover image" and "Audio file of each track". The delete also deleted the cover and the audio file.
- **Review** in the top bar stays on.

The notice "The feed file of this release is deleted from its file host." with **Put the File Back** is correct.

Recommendation: defect. After a delete, Review says that the file is deleted, and it offers **Put the File Back** ([ADR 0283](../archive/adr/0283-feed-moves-and-retirement.md) items 122, 123 and 127). Examine first which state of the API gives the panel of a read-only feed.

Status: built. Task 279 corrects it.

### Finding 87: "Support links for this track" goes back to the release support links

Observed on 2026-12-03 in the operator check of rc.34 step 5, on track 16 "Check Your Pockets" of "The Heycitizen Experience". The operator selected "Support links for this track" in the menu "Support links". The menu went back to "Use the release support links", and nothing changed.

Cause, read in the code: `useTrackFundings` in `crates/api/ui/editor.js` copies the support links of the release into the track (`withTrackFundings` in `crates/api/ui/credits.js`). `usesAlbumFundings` gives true for a track with no support links. Thus, when the release has no support links, the track gets an empty list, and the menu shows the release support links again. The menu "Credits" does not have this defect, because `useTrackCredits` adds an open empty credit.

Recommendation: defect. The track gets an open empty support link when the release has none, as the credits do. A Node test examines the case of a release with no support links.

Status: built. Task 279 corrects it. The operator check passed on 2026-12-03.

### Finding 88: the payment tab is "Payments" on a track and "Value Routes" on a release

Observed on 2026-12-03 in the operator check of rc.35. The tab of the `podcast:value` blocks of a track is **Payments**. The same tab of a release is **Value Routes**.

Operator choice (2026-12-03): "Payments" on both pages.

Shared record: musicindex ADR 0085 R-WORD-2 (`../musicindex` commit 562689e, not pushed). The section or tab of `podcast:value` is "Payments" on a release and on a track. The Studio page "Recipients" also becomes "Payments". The frame name `TXXX:Podcast Value Routes` does not change.

Status: built. Task 286 builds it, with [ADR 0306](../archive/adr/0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md).

### Finding 89: the results of "Recommend music" show no cover and no artist

Observed on 2026-12-03 in the operator check of rc.34 step 5. A search for "tj" in "Recommend music" gave rows with only a title and **Add**, for example "Wrathodies" and "Gh".

Cause, read in the code: `SearchHit` in `crates/core/src/musicindex.rs` gives `artist` and `image_url`. `PlaylistPickerSheet` in `crates/api/ui/editor.js` gives `feedRow` only the GUID, the address and the title of each hit.

Recommendation: defect. Each result row shows the cover and the artist, as the other search rows of Studio do. The cover loads from its host ([ADR 0109](../archive/adr/0109-images-and-audio-load-from-their-hosts.md)).

Status: built. Task 279 corrects it.

### Finding 90: the support links of a release are in Credits

Observed on 2026-12-03 in the operator check of rc.34 step 5. The release tab **Credits** holds "People", "Support links", "Recommended music" and "License". A track has its menu "Support links" in its tab **Credits**.

Operator choice (2026-12-03):

- The support links of a release go to the tab **Payments** (finding 88).
- The support links of a track stay in its tab **Credits**, because there they belong to the credit of the artist. The label can get a clearer name.
- "Recommended music" and "License" go to the tab **Settings** of the release.

Recommendation: show a drawing first. `pages.js` owns the sequence of each editor page ([ADR 0258](../archive/adr/0258-the-shell-and-the-editor-pages.md) items 30 to 41), so an ADR gives the new places.

Shared words (orchestrator, 2026-12-03): Studio owns the text of the track menu while it keeps the term "Support links", for example "Support links of this track". A text that replaces the term needs the orchestrator first (glossary row 141, musicindex ADR 0100).

Operator choice (2026-12-03) for the track menu: "Same as the release" and "Support links of this track".

Operator choice (2026-12-04, drawing): on the tab **Payments** of a release, the section "Support links" is below the payments. On the tab **Settings** of a release, "Recommended music" and "License" are at the end, after the settings of each feed.

Status: built. Task 286 builds it, with [ADR 0306](../archive/adr/0306-the-tab-payments-the-places-of-support-links-and-recommended-music-and-the-nostr-picture-of-a-credit.md).

### Finding 91: an artist with releases on a label and independent releases shows only below the label in the Catalog

Observed on 2026-12-03 in the operator check of rc.33 steps 1 to 4. The operator gave "HeyCitizen's Test Album" the new label "Nathan Abbott". Overview then showed "Nathan Abbott › HeyCitizen" with 1 release and "Independent › HeyCitizen" with 2 releases. That is correct. The Catalog showed "HeyCitizen" only below "Labels › Nathan Abbott". The heading "Artists" was gone.

Cause: [ADR 0282](../archive/adr/0282-catalog-and-overview.md) item 44 makes a top row only of a feed with no feed above it. The label page now links the artist page, so the artist page is not a top row.

Operator choice (2026-12-03): the Catalog shows "HeyCitizen" two times: one time below the label for its one release there, and one time for its 2 independent releases, as Overview does.

Recommendation: show a drawing first. An ADR then changes ADR 0282 item 44. The count of each row gives the releases of that place.

Operator choice (2026-12-03, drawing): two rows. The artist row below the label counts the releases on that label. The artist row below "Artists" counts the independent releases. The two rows open the same page.

Status: built. Task 281 builds it, with [ADR 0296](../archive/adr/0296-one-release-list-catalog-count-words-an-artist-in-each-place-the-overview-bar-and-the-track-handle.md).

### Finding 92: Discard in Review opened People, and the label page stays after the discard

Observed on 2026-12-03 in the operator check of rc.33 step 4. The operator gave "HeyCitizen's Test Album" the label "Nathan Abbott" in the fields of the release, then discarded the drafts in Review: first the release, then "Nathan Abbott". After a **Discard**, Studio opened the page People. After the two discards, the Catalog still showed "Labels › Nathan Abbott" with the pencil mark and the count 0. "HeyCitizen" was back under "Artists" with "3 · 0".

The headings "Publishers" with "TestLabel2" and "TestPublisher" were not in the Catalog after the label change and after the discards.

The operator answered two questions. "Nathan Abbott" is a page that exists on Music Index. Directly after the discards, its row showed with the pencil. Some minutes later, it was no longer in the collection. The operator removed "TestLabel2" and "TestPublisher" from the collection earlier on the same day, so their absence is correct.

Recommendation: defect to examine. A discard keeps the page of the person, or opens the page above. Examine why "Nathan Abbott" keeps a pencil after its discard.

Status: built. Task 279 corrects it.

### Finding 93: "Find on Music Index" for a label page shows releases, and no publisher feed first

Observed on 2026-12-03 in the operator check of rc.33 step 4, in "Find on Music Index" from the sheet of a new label page. A search for "sara jade" and for "nathan abb" gave a list "Feeds" of releases, each with "Feed · {artist}". No publisher feed showed first, and the word "Feed" does not say that a row is a release.

Operator choice (2026-12-03): a search for a page shows the publisher feeds first.

Recommendation: improvement. The publisher feeds come first, in their own group, with their role words. The other rows use the kind words of the glossary, for example "Album" or "Single", not "Feed". Show a drawing first.

Shared words (orchestrator, 2026-12-03): a music feed uses the kind words of musicindex ADR 0080 R-WORD-1 (Album, EP, Single), and a page uses the role words of musicindex ADR 0102 R-WORD-3. "Feed" is only for a publisher feed with no known role (glossary row 50). Thus "Feed · {artist}" on a music feed is a defect.

Operator choice (2026-12-03, drawing): the results of a page search have three groups. "Your label pages" gives the pages of the collection that Studio can write. "Publisher feeds on Music Index" follows: a feed with "Yours" is added, and each other feed makes a new label page with its values. "Releases on Music Index" is last, with the kind words, for example "Album · Nathan Abbott". A page of the collection that Studio cannot write does not show.

Status: built. Task 282 builds it, with [ADR 0298](../archive/adr/0298-a-page-search-has-three-groups-and-a-found-release-says-what-it-gives.md).

### Finding 94: the sheet after a selected release does not say what its rows do

Observed on 2026-12-03 in the same sheet. The operator selected the release "Tea Song". The sheet then showed "‹ Results" with "Tea Song", a row with only the address `https://headstarts.uk/msp/publisher-feeds/nathan-abbott-everything.xml`, the row "Make a new label page from Tea Song", and below them "Add from a File Host Folder…" and "Add from MSP 2.0 Backups…". The sheet does not say what each row does.

Meaning, read in `crates/api/ui/app.js` (ADR 0238 items 1, 2 and 7): the address row is the publisher feed that "Tea Song" names, and it adds that feed as the label page. "Make a new label page from Tea Song" makes a new label page from the values of the release. The two "Add from" rows are the other add rows of the sheet, and they do not belong to "Tea Song".

Recommendation: improvement. The sheet gives one line of text, for example "Tea Song names this publisher feed. Use it as the label page, or make a new one." The address row shows the title and the art of the publisher feed. The two "Add from" rows do not show in this step. Show a drawing first.

Operator choice (2026-12-03): the recommendation. A line "{release} names this publisher feed. Use it as the label page, or make a new label page.", then the card of the publisher feed with its title, its art and its role, then **Make a New Label Page**. The rows "Add from …" do not show in this step.

Operator choice (2026-12-03, drawing): after a release, the step shows the line "{release} names this publisher feed. Use it as the label page, or make a new label page.", the card of the feed with its title, art, role and host, and **Make a New Label Page**. The card shows only when Studio can write or copy that feed. A release that names no publisher feed and no label gives the line "{release} names no publisher feed and no label. Go back and select a different result, or type the name." and **Type the Name**.

Status: built. Task 282 builds it, with [ADR 0298](../archive/adr/0298-a-page-search-has-three-groups-and-a-found-release-says-what-it-gives.md).

### Finding 95: "Make a new label page from {release}" seems to do nothing

Observed on 2026-12-03 in the operator check of rc.33 step 4. In "Find on Music Index" of "Make a new label page", the operator selected "Hookah", then "Make a new label page from Hookah". The sheet "Make a new label page" came back with an empty field "Name" and **Make the Page** off. At the bottom, the sheet said "Takes the label of Hookah. Links Hookah to this page." and "Hookah does not name its label. Type the name." The operator saw only a return to the first sheet.

Recommendation: improvement. When the release names no label, the row does not offer to make the page from it, or the sheet puts the line "Hookah does not name its label. Type the name." next to the field "Name", with the red mark of musicindex ADR 0111 R-REQUIRED-6. Show a drawing first, with finding 94.

Operator choice (2026-12-03): hide the row when the release names no label. The operator added a direction: the person uses a label page that Studio can write. Thus Studio makes a label page only from a feed that is already in the collection and writable, or as a new page. The main session reads this as: the search of a label page does not offer a feed that Studio cannot write. This changes ADR 0238 items 1, 2 and 7, and the operator confirmed this reading on 2026-12-03.

Status: built. Task 282 builds it, with [ADR 0298](../archive/adr/0298-a-page-search-has-three-groups-and-a-found-release-says-what-it-gives.md).

### Finding 96: one button name starts four different jobs

Observed on 2026-12-03 in the operator check of rc.35, in the explanation of the main session. "Find on Music Index" opens four different sheets:

- `FindOneSheet` in `crates/api/ui/pickers.js`: pick one feed, then pick values from it to fill a form. Seven places use it, for example a recipient, a credit, a support link and a Nostr key.
- `AddFindSheet` in `crates/api/ui/app.js`: pick a feed to copy, or a page that a feed names, in "New release", a new page and **Change label…** (findings 93 to 95).
- `FindSheet` in `crates/api/ui/peoplepages.js`: link a person to a page (finding 67).
- `PlaylistPickerSheet` in `crates/api/ui/editor.js`: "Recommend music" and "Add tracks", with its own result row (finding 89).

Three sheets use the result row `SearchResults`, and the fourth does not.

Operator choice (2026-12-03): the recommendation. One search and one result row with covers in each sheet. The button and the sheet title say the job, for example "Find a label page", "Find a release to copy", "Fill this credit from a feed", "Find music to recommend" and "Find a page for {name}". An ADR records it with findings 89 and 93 to 95.

Operator choice (2026-12-03, drawing): each button and each sheet title names its job, for example **Find a Label Page**, **Find a Release to Copy**, **Fill From a Feed** with the title "Fill this credit from a feed", **Find Music to Recommend**, **Find Tracks to Add** and **Find a Page for {name}**. Each sheet uses `SearchResults`.

Operator choice (2026-12-03): split. [ADR 0298](../archive/adr/0298-a-page-search-has-three-groups-and-a-found-release-says-what-it-gives.md) items 16 and 17 give the one result row, which task 279 built. The button names wait for a subsequent record, after the restatement of ADR 0228, ADR 0256 and ADR 0278, which are at the limit of three changes.

Operator choice (2026-12-04): 25 current ADRs name the old button, and five of them have three changes. The new names are a choice on one field of each sheet. Each ADR item gets the new name in place, with an "Operator choice" line. No new ADR, and no consolidation.

Status: built. Task 289 gives each name and builds them.

### Finding 97: the top bar of Overview does not count a draft that is not written

Observed on 2026-12-03 in the operator check of rc.33 step 4. After **Undo** of the Catalog step, Overview said "1 page or release is not written." for the empty page "test". The top bar had no count and no **Review**.

Operator choice (2026-12-03): the top bar of Overview counts each draft that is not written, and **Review** opens the list of the drafts. The bar and the notice always agree.

Recommendation: show a drawing first. An ADR changes [ADR 0290](../archive/adr/0290-durations-from-the-files-undo-in-the-bar-paid-addresses-first-and-a-shorter-catalog-review.md) items 8 and 9, which give the bar of Overview.

Operator choice (2026-12-03, drawing): the bar of Overview gives "N not written" and **Review**. **Review** and the notice open the list page "Not written (N)". Each row of the list opens its page.

Status: built. Task 281 builds it, with [ADR 0296](../archive/adr/0296-one-release-list-catalog-count-words-an-artist-in-each-place-the-overview-bar-and-the-track-handle.md).

### Finding 98: the row "Check your feeds" says "7 feeds need a correction" and "0 feeds"

Observed on 2026-12-03 in the screenshot walk of task 280. The person was "Elijah Lied" of the TJ walk data. The row "Check your feeds" said "7 feeds need a correction", and its count said "0 feeds". The People list also said "0 feeds" for this person.

Cause, from the code: `people::uses` in `crates/core/src/people.rs` matches a credit only by a credit name or by a Nostr key of the person. This person has no credit name and no key, so `credited` is empty. The check of the feeds and `credit_roles` also match the name of the person, so they find 7 feeds. The two counts use different rules.

Recommendation: one rule in the core for "a credit of this person", and the count, the check and the role menu use it. The count makes no link, so ADR 0278 items 1 to 3 do not apply.

Main session choice (2026-12-03): a defect correction. `people::uses` uses the names of `person_normal_names`, as the check and `credit_roles` do. No record is necessary.

Status: built. Task 281 packet 281a corrects it.

### Finding 99: a Catalog step has no Redo in the bar

Found on 2026-12-03 in the review of ADR 0295. [ADR 0290](../archive/adr/0290-durations-from-the-files-undo-in-the-bar-paid-addresses-first-and-a-shorter-catalog-review.md) item 8, now [ADR 0295](../archive/adr/0295-catalog-and-overview.md) item 99, gives the buttons **Undo** and **Redo** in the bar for a Catalog step. The model `catalogUndoButtons` in `crates/api/ui/undohistory.js` gives `canRedo: false` at all times, and its test asks for no **Redo**.

Recommendation: defect. Give **Redo** after an **Undo** of a Catalog step, and change the test.

Status: built. Task 281 builds it, with [ADR 0296](../archive/adr/0296-one-release-list-catalog-count-words-an-artist-in-each-place-the-overview-bar-and-the-track-handle.md).

### Finding 100: two texts of the Add forms say "hosting"

Found on 2026-12-03 in the consolidation of ADR 0233 and ADR 0238 into [ADR 0297](../archive/adr/0297-find-on-music-index-in-an-add-form.md). `foundPageValues` in `crates/api/ui/addfeeds.js` gives "Takes the hosting of {title}…", and `crates/api/ui/app.js` near line 1655 gives "Make a new hosting page from {title}". [ADR 0295](../archive/adr/0295-catalog-and-overview.md) items 14 and 111 say that no screen uses "hosting" for the role `hosting`. The guard in `words.test.mjs` does not find these two texts.

Recommendation: defect. Use "publisher" in the two texts, and extend the guard.

Status: built. Task 282 builds it, with [ADR 0298](../archive/adr/0298-a-page-search-has-three-groups-and-a-found-release-says-what-it-gives.md).

### Finding 101: the Add sheet of a page makes a page from a found release

Found on 2026-12-03 in the same consolidation. [ADR 0295](../archive/adr/0295-catalog-and-overview.md) item 80 says that a selection in "On Music Index" of the Add sheet of a page follows ADR 0297 items 6 to 14, the copy. In the code, `AddFindSheet` near line 5082 of `crates/api/ui/app.js` makes a page from a found release, as ADR 0297 items 16 to 22 give for a page form.

Recommendation: the decision of the Find sheets (findings 93 to 96) gives the results of each page search, also in the Add sheet of a page. Then the code or ADR 0295 item 80 changes.

Status: built. Task 282 builds it, with [ADR 0298](../archive/adr/0298-a-page-search-has-three-groups-and-a-found-release-says-what-it-gives.md).

### Finding 102: an ended show with an MP3 stream shows the stream as its recording

Observed on 2026-12-04 by the operator, on the live show "HeyCitizen Test Stream" after **End the Show**. The stream is an MP3 stream at `https://radio.heycitizen.xyz/listen/heycitizens_test_radio/radio.mp3`. The section "Recording" shows that stream address as "Audio file address", with a player and "Properties". The page has no section "Stream", because the show is ended.

Cause: `hasRecording` in `crates/api/ui/live.js` gives a recording for each enclosure with an `audio/` type. The enclosure of an MP3 stream has the type `audio/mpeg`, as a recorded file does. The UI thus cannot tell the stream from a recording by the type. ADR 0255 item 41 gives the recording of an ended show.

Recommendation: defect. The core tells a recording from a stream, for example by the stream check of ADR 0162, and the UI shows the value of the core (ADR 0065). An ended show with only its stream shows the file picker of the recording.

Also asked on 2026-12-04: an ended show has no way to start again, by design (ADR 0255 item 40). A new broadcast is a new live show with **＋ Add a Live Show**. A button that copies an ended show into a new planned show is a possible improvement. It needs a drawing and a decision.

Operator choice (2026-12-04): option A. A live show has no recording. An ended show keeps its stream, its start and end times and its status. A recording is a normal track that the person adds to a release, as each other track. Evidence: the live item specification (`podcast-namespace/docs/tags/live-item.md`) gives no recording for an ended live item. Boostmebitch (`docs/downloads.md`) and Podverse refuse to download an ended live item, and a publisher puts a recording in a normal `<item>`. Thus the item 41 of [ADR 0303](../archive/adr/0303-publisher-feeds-announcements-and-show-grants.md) changes, and the UI loses the section "Recording" and `hasRecording`.

Status: decided in [ADR 0308](../archive/adr/0308-a-live-show-has-no-recording.md). Task 288 removes the recording of a live show.

### Finding 103: the legend "Required" touches the left edge of its group

Observed on 2026-12-04 by the agent, in the walk of task 288. On the page of a live show, the "*" of the legend "* Required" is 0 px from the left edge of the Show group. The fit check of `tools/drive-ui.mjs` reported it at 390 px and at 761 px.

Cause: task 286c put the legend of musicindex ADR 0111 directly in a `.group`. The rule `.group > .field, …` in `crates/api/ui/styles.css` gives each row of a group its inner space, but it did not name `.required-legend`.

Status: corrected. The rule names `.required-legend`. In the walk, the "*" is 16 px from the edge, as each field label, and the fit check gives no result for the legend.

### Finding 104: a release that changed outside Studio shows "0 changes"

Observed on 2026-12-05 by the operator, at the first start of the release binary of `91a687f` on the operator's data. The start notice said "1 release changed outside Studio. Studio now shows the new versions." **What Changed** opened the sheet "HeyCitizen's Test Album: 0 changes · Music Index Studio 0.1.0-rc.35". The sheet said "Studio cannot show the changes of this file, because it has no earlier copy."

Cause, from the task file: task 287 step 3 and ADR 0307 item 10 give the count 0 to a record with no earlier copy. The table of the earlier copies is new in schema 63. At the first start after the migration, no feed has an earlier copy. Thus the notice says that the release changed, and the title says "0 changes". The two texts do not agree.

Recommendation: a record with no earlier copy has no count in its row and in its title, for example "HeyCitizen's Test Album · Music Index Studio 0.1.0-rc.35". This changes ADR 0307 item 10 and the row texts of item 11.

Writer: the operator wrote this release with the hosted Studio after the last read of this collection. Thus this record is correct. The writer line says "0.1.0-rc.35", but the runbook of the human checks says that the server runs rc.34. Possibly that line of the runbook is not current.

Status: corrected on 2026-12-05. A record with no earlier copy has no count in its row and in its title, for example "HeyCitizen's Test Album · Music Index Studio 0.1.0-rc.35". `outsideChangeRow` and `outsideChangeSheetTitle` in `crates/api/ui/outsidecheck.js` give this text, and `ui-tests/outsidecheck.test.mjs` examines it. ADR 0307 items 11 and 13 are revised in place. The operator check with a real change from outside stays open.

### Finding 105: the address of a support link has no required mark

Observed on 2026-12-05 by the operator, in the human check of task 261 with the release binary of `91a687f`. A new support link of a track has the field **Text** with the required mark, and the field **Address** with no mark. The row says "No address".

Evidence: the specification of `podcast:funding` (`musicindex-research/sources/podcast-namespace/docs/tags/funding.md`, line 21) says "`url` **(required)**". In `crates/api/ui/editor.js`, lines 315 and 401 give `required` to **Text**, and lines 316 and 402 give no `required` to **Address**. A search of `crates/core/src` found no check of an empty address of a support link. It is not known if a write with an empty address goes through.

Recommendation: defect. **Address** gets the required mark of musicindex ADR 0111, and the core finds an empty address before a write.

Status: corrected on 2026-12-05. [ADR 0309](../archive/adr/0309-a-support-link-needs-an-address.md) gives the finding `no_support_address` with the level Stop, and the core refuses the write. The field **Address** has the required mark. A core test and an API test examine the finding and the refusal. In WebKitGTK at 390 px with the data of the task 261 check, the sheet "Feed Check" shows "Stops the write" for "Track 2 · dancin-in-the-moonlight · Support link has no address", and **Text** and **Address** are `required`. On 2026-12-06, the agent did the runbook check at `4774fbc` in WebKitGTK at 1280 px with the release build. The sheet "Add a Support Link" shows **Address** with the required mark, as **Text** has. The sheet "Feed Check" says "Stops the write" for the link. **Review** needs the vault, so the agent did not start a write. The API test at `crates/api/src/tests.rs:4347` proves the refusal. The check is closed ([agent checks of 2026-12-06](2026-12-06-agent-webkit-checks.md)).

Operator choice: the level Stop and the refusal of the write are choices of the main session (ADR 0309). The operator can change them.

### Finding 106: the second Undo does not put back the label of a release

Observed on 2026-12-05 by the agent, in the check of task 252 with the server of `91a687f` in WebKitGTK. The data was the walk data `.studio-dev/286c-review-data`. On the tab **Release** of "Album 1", the agent changed **Label** from "Label A" to "Label B", then **Publisher** from "Some Host" to "Self-published". The first **Undo** of the top bar put back "Some Host". The second **Undo** did not put back "Label A", and the **Undo** button was then off. This occurred in Dark and in Light, at 1280 px and at 390 px.

One **Undo** directly after the Label change put back "Label A". Thus only the Undo of a Label change after a second change fails.

Cause: not known. The history of the page is in `makeHistory` of `crates/api/ui/undohistory.js`. A possible cause is that the Undo of the Publisher change clears the earlier steps of the history. This needs a test before a correction.

Recommendation: defect. Each Undo goes back one step, as ADR 0227 gives.

Status: corrected on 2026-12-05. Cause: `reload` of `ReleaseCreditFields` in `crates/api/ui/editor.js` called `draft.load()`, and that load cleared the history of the page after each Catalog change. Thus the Undo of the Publisher change was the only step. `reload` now calls `draft.load(true)`, and `ui-tests/undohistory.test.mjs` examines it. In WebKitGTK with the walk data, the first **Undo** put back "Some Host", and the second **Undo** put back "Label A".

Reading of the records: ADR 0227 item 10 clears the history after a change of a link. ADR 0295 item 99 is more specific for a Catalog change: each **Undo** puts back the change set before the last change. This correction follows ADR 0295 item 99.

### Finding 107: in Light, the tab menu of a page has gaps in its rounded edge

Observed on 2026-12-05 by the agent, in the check of task 261 in WebKitGTK at 390 px. In Light, the menu "Credits (1)" of a track page shows its top and bottom edge as two lines, and the rounded ends have gaps. In Dark, the same menu is a full pill. The result is the same with WebKit compositing on and off.

Cause: not known. The menu is `<select class="button page-tab-menu">` in `PageTabs` of `crates/api/ui/app.js`. The rule `.button` in `crates/api/ui/styles.css` gives it `border-radius: 999px` and the border `var(--pill-edge)`. WebKitGTK possibly draws the border of a `select` with a large radius incorrectly. Each other `.button` in Light has a full edge.

Recommendation: defect of low weight. Examine the menu in the release binary in Light first.

Status: corrected on 2026-12-05. The menu has no native frame (`appearance: none`), and the app draws its chevron (`.page-tab-menu-box` in `crates/api/ui/styles.css`, `PageTabs` in `crates/api/ui/app.js`). In WebKitGTK at 390 px, the menu "Credits (1)" is a full pill with a chevron in Light and in Dark. Its height stays 28 px. The check used the same release server and WebKitGTK as the observation.

### Finding 108: the Catalog tree says "no releases" for a release with no tracks

Observed on 2026-12-05 by the agent, in the check of task 253 with the server of `91a687f` in WebKitGTK. The data was the walk data `.studio-dev/286c-review-data`. The row "Artist X" below "Label A" and the row "Artist X" below "Label B" each say "no releases". Overview shows "Album 1" below "Label A · Artist X" and "Album 2" below "Label B · Artist X".

Evidence: the feed list of the server gives `release_ids_by_parent` `{"2": [8], "3": [9]}` for "Artist X". Thus the count of each row is 1. The two releases have no tracks, and the server gives them `kind_shown` "release". `feedKind` in `crates/api/ui/shell.js` then gives the label "Release". `releaseCountText` counts only the kinds Album, EP, Single and Playlist, and gives an empty text. `groupDestinations` then shows the empty text of ADR 0296 item 14.

The same cause gives "1 playlist" to the row "Artist Z" when the page has one playlist and one release with no tracks. Overview shows the two.

Result: a new release that has no tracks now does not show in the count of its artist, label or publisher. The row tells the user that the page has no releases.

Recommendation: defect. ADR 0296 item 14 gives "no releases" only to a row with no release below it. `releaseCountText` gives a word to the type "Release", for example "1 release", after the four types of item 11. This adds a word to musicindex ADR 0085 R-WORD-9. Thus the operator decides the word first.

Status: corrected on 2026-12-05. musicindex ADR 0085 R-WORD-9 item 1 already gives the word: a release with no tracks counts as an album. Thus no new word is necessary. `releaseCountText` in `crates/api/ui/shell.js` counts the label "Release" as an album, and `ui-tests/shell.test.mjs` examines it. In WebKitGTK with the walk data, the row "Artist X" says "2 albums" and the row "Label A" says "2 artists · 3 albums".

### Finding 109: at 390 px, the second line of a label row moves to the right

Observed on 2026-12-05 by the agent, in the check of task 254 with the server of `91a687f` in WebKitGTK at 390 px. In the sheet "Which label releases Artist X?", each row of the group "Labels" shows "Published by Some Host" below the name, but to the right of the start of the name. The same sheet at 1280 px puts the two lines at the same left edge. This occurs in Dark and in Light. The sheet "Sign an artist to Label A" uses the same rows.

Cause: the rule for a narrow window in `crates/api/ui/styles.css`, line 1659, is `.pick-row .summary { grid-column: 2; grid-row: 2; }`. It is for the recipient picker, where `.summary` is a direct child of the row. In the sheet of `PageChangeSheet` in `crates/api/ui/editor.js`, line 3341, `.summary` is in `.text`. The rule thus puts the second line in column 2 of the grid of `.text`. A measure in the drive gave `.text` two columns of 70 px and 154 px. The second line starts at x 148, and the name starts at x 76.

Recommendation: defect of low weight. The rule selects only a direct child: `.pick-row > .summary`.

Status: corrected on 2026-12-05. The rule is `.pick-row > .summary`. In WebKitGTK at 390 px, in the sheet "Which label releases Artist X?", the name and the line "Published by Some Host" both start at x 76.

### Finding 110: the first open of a page changes the Catalog tree and Overview

Observed on 2026-12-05 by the agent, in the drag check of task 256 with the release binary of `91a687f` on Xvfb. The data was the walk data `.studio-dev/286c-review-data`. The agent opened "Label A" and then dragged "Album 3" in the release list. At the start of the drag, the row "Artist X" below "Artists" went away from the tree. A cancel of the drag did not bring it back.

Evidence:

- Without a drag, the tree did not change in 9 s.
- In WebKitGTK, a `focus` event on the window after the open of "Label A" removed the row. The same event with no open of "Label A" did not remove it. The focus reload is ADR 0259 item 22, and a native drag gives a focus change.
- On the server, `GET /api/v1/feeds` gave "Label A" the releases `[8]` and "Artist X" the top release `[9]`. After one `GET /api/v1/feeds/2/draft`, the same list gave "Label A" the releases `[8, 9, 10]` and "Artist X" no top release. The page of "Label A" said "No changes".

Result: the tree and Overview show a different catalog after the user opens a page. The change shows at a subsequent load, for example at a drag or at a change of window. Before the open, Overview shows "Album 2" below "Independent". After the open, "Album 2" is a release of "Label A".

Cause: not known. The first read of the draft of "Label A" possibly makes a draft from the feed file. The catalog then reads the links of that draft. The feed file of "Label A" names "Album 2" and "Album 3", and the record of the collection names only "Album 1". It is not known if the data of a user can have this difference. Possibly only the walk data has it.

A second result of the same difference: in the release binary, the agent dragged "Artist Y" onto "Label B". The sheet "Which label releases Artist Y?" opened with "Label B" selected. It gave "Now: Independent, self-published" and the hint "Nothing changes. Select a different one or a release." The button **Sign** was off.

- The line "Now" uses the record before the drafts start (`page_change_with_drafts`, `page_change.rs`). The result uses the catalog after `start_page_drafts` makes a draft of "Label B" from its feed file.
- The feed files put "Artist Y" on "Label B": `artist-y.xml` names "Album 4", and `label-b.xml` names "Album 4" with `rel="label"`. After the draft start, `catalog_place_parts` gives "Artist Y" the label "Label B" before and after the change. The kept level that the change adds is then a replaced level, and the change removes it again.
- Thus the sheet compares two states that do not agree. It does not show the cause of "Nothing changes".
- In the same data, after two drops, Review "What changes" also listed "Album 3" with "Label: none → Label A", and "Album 4" to "Album 6" with "Label: none → Label B". The feed files of these releases already name these labels. Possibly the draft start makes these lines, and not a change of the user.

Recommendation: defect. A read of a draft does not change the catalog. The catalog is the same before and after the first open of a page. A test opens a page and compares the feed list before and after.

Status: corrected on 2026-12-05. Cause: a feed made in Studio has no release folder after its write (ADR 0234 item 7). Before its first open, it had no draft, and `files_feed` in `crates/api/src/routes.rs` gave no Catalog model for it. The first open made a draft, and the Catalog then read its links. `files_feed` now reads the draft, then the release folder copy, then the written copy (`library_feed_or_written` in `crates/api/src/workspace.rs`). The API test `the_first_open_of_a_page_does_not_change_the_catalog` compares the feed list before and after the open of each page. It failed before the correction.

Operator choice, 2026-12-05: correct the walk data. Each feed of `.studio-dev/286c-review-data` got its release folder, and the earlier data is in `.studio-dev/286c-review-data.before-1205`. With the corrected data, the feed list is the same before and after the open of feeds 2 to 5.

Operator choice, 2026-12-05: the Catalog model uses the written copy when the feed has no release folder.

### Finding 111: the publication date of a track is on the tab "More", and its field has no release date button

Observed on 2026-12-05 by the operator, in the release binary, on the tab **More** of the track "dancin-in-the-moonlight".

Evidence:

- ADR 0258 item 38 puts "Publication date" first in the section "More", and ADR 0281 makes each section a tab. No record selects "More" for the date because of what the date does.
- The finding `no_pub_date` of ADR 0304 has **Open the Track**. That button opens the track page with no tab (`crates/api/ui/app.js`, line 2864), thus on the tab **Track**. The tab **Track** has no date field.
- The field has the buttons **Now** and **Clear**. The row of ADR 0304 item 7 has **Use the Release Date** for all tracks with no date, but the field of one track has no such button.
- The date field has no inner space of a row. Its label and its box touch the left edge of the group. The row "Explicit" below it has the inner space.

Operator choice, 2026-12-05: the field gets three buttons in this sequence: **Clear**, **Use the Release Date**, **Now**.

Operator choice, 2026-12-05: the field goes to the tab **Track**, below the audio file. The tab **More** keeps "Explicit" and "Identity".

Operator choice, 2026-12-05: **Use the Release Date** on the field of one track gives the exact release date, with no offset. Two tracks can then have the same date.

Recommendation: defect. **Open the Track** shows the date field, and the field gets the inner space of a row.

Status: corrected on 2026-12-05. `pages.js` puts `pub_date` in the section "Track", after the audio file, and the tab **More** keeps "Explicit" and "Identity". ADR 0258 item 40 makes `pages.js` the owner of the sequence, so no record changes. `DateTimeField` in `crates/api/ui/app.js` gives **Clear**, **Use the Release Date** and **Now**. The button uses the release date that the core gives in the feed list, and it shows only when the release has a release date. The field has no wrapper element, so it gets the inner space of a row. A test in `ui-tests/pages.test.mjs` keeps the date on the tab that **Open the Track** opens. In WebKitGTK at 390 px in Light and at 1280 px in Dark, the field is on the tab **Track**, its label has 16 px of inner space, and **Use the Release Date** set the release date of the test release.

### Finding 112: the date picker of the Linux app does not set a time

Observed on 2026-12-05 by the operator, in the release binary, on the field "Publication date" of a track.

Evidence:

- `DateTimeField` in `crates/api/ui/app.js` used the native `datetime-local` field (ADR 0093 item 1).
- In WebKitGTK on a private display, the popup of the field is a calendar with no time part.
- In the time part of the box, each digit replaces the hour, and the focus does not go to the minutes. **Tab** and **P** have no effect.
- A plain `datetime-local` field with no Studio code has the same faults.

Operator choice, 2026-12-05: the date keeps the calendar, and the time is two select menus, hour and minute.

Recommendation: defect. Status: corrected on 2026-12-05 under [ADR 0310](../archive/adr/0310-the-time-of-a-date-field-is-two-select-menus.md). In WebKitGTK at 1280 px and 390 px in Light and Dark, the date input and the two menus share one row. The calendar opens on the date input. The menus set 13:45 on the test track, and the menus are off with "--" when the field has no date.

### Finding 113: the pencil mark of a Catalog row does not name the page with changes

Observed on 2026-12-05 by the operator, on the Catalog row "HeyCitizen" of the release binary.

Evidence:

- The mark covers the page of the row and each release below it (`panelSet` and `stateMark` in `crates/api/ui/outsidecheck.js`, ADR 0259 item 15).
- The mark had only the tooltip "Changes not written". The artist page said "No changes", and no text named the release with the change.

Operator choice, 2026-12-05: a click on the pencil mark opens a small menu. The menu has the heading "Changes not written" and names each page and release with changes not written. Each name opens that page.

Recommendation: improvement. Status: built on 2026-12-05. `DestinationRow` in `crates/api/ui/app.js` shows the pencil mark as a `MenuControl`, and `notWrittenPages` gives its entries. The other marks do not change. Two tests in `ui-tests/outsidecheck.test.mjs` keep the entries and the menu. In WebKitGTK at 1280 px and 390 px in Light and Dark, a click on the pencil of "HeyCitizen" showed "HeyCitizen's Test Album", and a click on the name opened that release.

### Finding 114: a form says "* Required" at its top, and a field has a red mark

Observed on 2026-12-05 by the operator.

Evidence:

- `RequiredLegend` in `crates/api/ui/app.js` shows the line "* Required" at the top of a form, for example in an open credit. `Field` puts a red `*` after the label of each required field.
- `Field` already shows a red line below a required field that is empty after a visit (`missingError`, ADR 0018). It also shows the red line of `error` below a field with an incorrect value.
- The required marks come from musicindex ADR 0111, which the three apps share.

Operator request: each field shows a red line below it that tells what is missing or incorrect, in place of the line "* Required".

Recommendation: change. The change crosses repositories, because musicindex ADR 0111 gives the marks to the three apps. Operator choice, 2026-12-05: make the change. Status: built in task 294, under musicindex ADR 0120. No form has the line "* Required". Each submit button is `SubmitButton`: it has `aria-disabled` while the form is not ready, and a press shows the red of each empty required field and moves the focus to the first. Agent walk of the sheet "New release" in Dark and Light: no legend, and a press with an empty title gives a red edge and "Add a title." below the title, with the focus on it. Operator choice, 2026-12-05, selected by the orchestrator session (the operator can change it): a required selection card is a required field for R-REQUIRED-6 and R-REQUIRED-8. On a press with no artist page, the card gets the red edge and the line "Select an artist page." below it, and the focus moves to its button when it is the first missing item. The red goes away when a page is selected. The agent walk confirms each of these in Dark and Light.

### Finding 115: on a track page, the row "Artist page" of the release list has an empty button

Observed on 2026-12-05 in a screenshot of the debug binary at 1280 px in Dark, on the read-only release "MSP 2.0 Test Album", track 1.

Evidence: the row "Artist page" has a red `×` and a round button with no text. The other rows with a button have a label, for example "Show".

Recommendation: defect. Status: corrected. `releaseChecklist` in `feedcheck.js` gives a row action only when the finding has a repair button. A test in `feedcheck.test.mjs` checks it.

### Finding 116: a new playlist says "this release"

Observed on 2026-12-05 in a screenshot of a new playlist "Road Mix" at 1280 px in Dark.

Evidence: the notice says "The file host has no file for this release yet." The page is a playlist.

Recommendation: defect. Status: corrected. `noFileNotice` in `shell.js` names the kind of the page: playlist, feed or release. A test in `shell.test.mjs` checks it.

### Finding 117: on the tab Track, the row "Artwork" starts to the right of the other rows

Observed on 2026-12-05 in the same screenshot as finding 115.

Evidence: the label "Artwork" starts about 35 px to the right of the labels "Title", "Player" and "Description".

Cause: the space is the image tile of the row. The tile has no background, and the image does not load offline.

Recommendation: defect. Status: corrected. `span.row-preview` has the background `--level-3` and the logo mark in the color of the kind, as the other image tiles. Operator choice, 2026-12-05: the logo, not an empty tile. A test in `shell.test.mjs` checks the rule.

### Finding 118: at 390 px, the status "Not saved. Undo" covers "Back" and "Destinations"

Observed on 2026-12-05 in an agent walk of the debug binary at 390 px, on the release "Album 1" of the test data. The walk scrolls the field "Release alias" into view, then runs the fit check.

Evidence:

- Before the fit check, the toolbar says "Saved, not written". During the fit check, the toolbar says "Not saved. Undo". Thus the page records a change that the walk did not make.
- The fit check reports that "Not saved. Undo" overlaps "Back" (13 x 6 px) and "Destinations" (19 x 6 px).
- The same walk on commit 1806960, before the hint change of ADR 0257, gives the same findings. A walk with no scroll step gives no finding.

Recommendation: defect, in two parts. Find what records the change (possibly the alias field when it loses focus). Then let the toolbar row wrap at 390 px. Status: open.

Analysis on 2026-12-05: this is not a defect of Studio. It is a defect of the overlap helper of the fit check.

- "Not saved. Undo" is the accessible name of the undo button of a changed field (`crates/api/ui/changemark.js`). The test data has a changed Title. The toolbar status stays "Saved, not written" through each step of the walk, so the page records no change.
- The toolbar stays at the top of the window. After the scroll step, the undo button of Title is below the toolbar. A walk that scrolls the row "Artwork" below the toolbar gives the same finding for "Artwork". Content below a toolbar that stays in place is normal scrolling.
- `overlaps` in `tools/fit-check.mjs` is a byte copy of `musicindex-lib/fit/web/fit-check.mjs`. It compares each pair of controls, also a pair where one control is in a fixed or sticky element and the other control is not.

Recommendation: change the helper in musicindex-lib, through the orchestrator. Skip a pair when only one of the two controls is in an element with `position: fixed` or `position: sticky`. Then update the copy in Studio. Studio itself needs no change. Status: closed. musicindex-lib 3701708 skips a pair with two different pinned boxes. `tools/fit-check.mjs` is the copy of that commit. The walk of this finding then gives no finding at 390 px. With the old copy, the same walk gives a false overlap of "Destinations" and the switch "Explicit". Limit: a real overlap of a page control and a toolbar control now needs a visual check.

### Finding 119: the start notice tells of a change that needs no action

Observed on 2026-12-05 by the operator on the server, rc.36, on a phone. Overview said "1 release and 1 page changed outside Studio. Studio now shows the new versions." with the button **What Changed**. That was the first start after the update, so Studio had no earlier copy, and the sheet could show no change.

The person can do nothing about a change that Studio took with no conflict. The notice and its button only take attention.

Operator choice, 2026-12-05: do not show information that the person cannot act on, or a button that does nothing. Show a warning only when a conflict needs a choice.

Recommendation: a change from outside that Studio took or merged gives no notice. Only the notice of the feeds that wait for a choice stays. The sheet "What changed outside Studio" and the records and copies that it needs go. [ADR 0315](../archive/adr/0315-only-a-conflict-from-outside-gives-a-notice.md) gives the change, and task 295 built it in c39c00a. Status: done.

### Finding 120: "Show" on a feed check with no problem opens an empty sheet

Observed on 2026-12-05 by the operator on the server, rc.36, on a phone, on the artist page "HeyCitizen". The row said "Feed check · No problem" with the button **Show**. The sheet had nothing of value to show.

The operator also said that the start notice of finding 119 has no way to close it. ADR 0315 removes that notice, so this part needs no other change.

Operator choice, 2026-12-05: hide **Show** when the sheet has nothing to show. Operator choice in the questionnaire, 2026-12-05: "Read at page open". The reads of the feed check run when the page opens, so that "No problem" gives the result of the full check.

Recommendation: [ADR 0316](../archive/adr/0316-the-feed-check-reads-at-page-open-and-show-needs-a-row.md) gives the change, and task 296 built it in 0bbdcb8. Status: done.

### Finding 121: the page menu opens past the left edge of the window

Observed on 2026-12-05 by the operator on the server, rc.36, on a phone, on the artist page "HeyCitizen". The menu of the button **⋯** in the page head opened to the left of the button. The button is at the left edge in the narrow layout, so the items "Sign to a label…" and "Choose a publisher…" were cut off. The menu also covered the row "Feed check".

Cause: `.sort-menu` has `right: 0`, so the menu opens to the left of its button. No visual walk opened **⋯** at 390 px, and `$edges()` does not open a menu. A walk on the old `menu.js` gives the left edge of the menu at −99 px in a window of 390 px.

Correction: `MenuControl` in `crates/api/ui/menu.js` measures the open menu. When the menu goes past an edge of the window, it moves back into the window, with a margin of 16 px. This applies to each menu of Studio. The Node test `ui-tests/menu.test.mjs` is the guard. The walk on the new code gives the left edge at 16 px, and at 1280 px the menu opens as before. Status: done.

### Finding 122: long button texts take space in the narrow layout

Observed on 2026-12-05 by the operator on the server, rc.36, on a phone. The operator asked to replace long button texts with icons where possible, to save space.

Recommendation: improvement. Show mockups of the buttons that can get an icon before a decision (for example **Read Again**, **Versions**, **Show**, **‹ Catalog** and **+ Add**). An icon button keeps its text as its accessible name.

Operator choice in the questionnaire with mockups, 2026-12-05: "Secondary icons". **Versions** and **Read Again** are icons in the narrow layout, **Review** keeps its text, and the bar does not repeat the status of the page head. [ADR 0317](../archive/adr/0317-secondary-feed-buttons-are-icons-in-the-narrow-layout.md) gives the change, and task 297 builds it. Operator choice before the build, 2026-12-05: **Read Again** goes into the menu **⋯** with the name "Refresh", and each feed page with "Refresh" has **⋯**. Task 297 built it in the narrow and wide layouts. Status: done.

### Finding 123: the text of the podping notice goes past the window edge

Observed on 2026-12-05 by the operator on the server, rc.36, on a phone. In the notice "You wrote this feed at … Music Index reads it after it gets the podping.", the text and the address of the podping line go past the right edge of the window.

Cause: `.write-notice` is a grid with an `auto` column. An `auto` column grows to the full width of the address in the podping line, so the text of the notice does not wrap at the window width. The fit walks had no data with a write notice, so no walk showed it.

Correction: the column is `minmax(0, 1fr)`. A page with the real `styles.css` and the markup of the notice at 390 px: before, the text went 264 px past the right edge. After, the notice is 16 to 374 px, and the fit check gives no finding. Status: done.

### Finding 124: the buttons of the podping notice take space

Observed on 2026-12-05 by the operator on the server, rc.36, on a phone. The operator asked to put **Check Again** and **Send the Podping Again** behind a button **⋯**.

Recommendation: improvement. Show mockups of the notice with **⋯** before a decision.

Operator choice in the questionnaire with drawings, 2026-12-05: "⋯ beside Dismiss". [ADR 0319](../archive/adr/0319-a-menu-holds-the-podping-actions-and-the-tab-row-holds-the-page-menu.md) items 1 to 4 give the change, and [task 299](../tasks/studio-v1-task-299-podping-menu-and-the-narrow-tab-row.md) builds it. Status: done in task 299 on 2026-12-05. The visual gate for the operator is open.

### Finding 125: the button "‹ Sections" and the tab menu take space

Observed on 2026-12-05 by the operator on the server, rc.36, on a phone. On a release page at narrow width, the row with **‹ Sections** and the tab menu "Release ⌄" is not satisfactory. The operator asked for a review of ways to show less.

Recommendation: improvement. Show mockups before a decision.

Operator choice in the questionnaire with drawings, 2026-12-05: "Tab menu + ⋯ in one row". [ADR 0319](../archive/adr/0319-a-menu-holds-the-podping-actions-and-the-tab-row-holds-the-page-menu.md) items 5 to 10 give the change, and [task 299](../tasks/studio-v1-task-299-podping-menu-and-the-narrow-tab-row.md) builds it. Before the change, ADR 0318 consolidated ADR 0311, because ADR 0311 had three "Changed by" lines. Status: done in task 299 on 2026-12-05. The visual gate for the operator is open.

### Finding 126: the undo row of the bar takes space

Observed on 2026-12-05 by the operator on the server, rc.36, on a phone. After a delete, the page "Not written (1)" has a second bar row with **Undo**, **Redo** and "Prosperous Soul is deleted.". The row stays while the app is open (ADR 0228 items 3 and 4), and **Redo** shows also when it cannot do a step. The operator asked for a proposal that shows less.

Recommendation: improvement. Show drawings before a decision. The owners are ADR 0228 items 1 to 5 and ADR 0290 item 8.

Operator choice in the questionnaire with drawings, 2026-12-05: "Undo icon in top row". The status text then broke musicindex ADR 0026 R-NOTICE-1 item 3, and the operator selected "Line on the page". [ADR 0320](../archive/adr/0320-the-undo-of-a-delete-is-in-the-top-row-of-the-bar.md) gives the change, and [task 300](../tasks/studio-v1-task-300-the-undo-of-a-delete-in-the-top-row.md) builds it. Status: done in task 300 on 2026-12-05. The visual gate for the operator is open.

### Finding 127: Versions and Review move to the left on the artist page

Observed on 2026-12-06 by the agent, in WebKitGTK at 390 px with touch, at `4774fbc` ([agent checks of 2026-12-06](2026-12-06-agent-webkit-checks.md), shot `.studio-dev/hc-1206/runs/n1-dark/shots/09-artist.png`). On a release page, the second bar row has **Undo**, **Redo**, the draft status, then **Versions** (263 to 291 px) and **Review** (299 to 374 px) at the right edge. On the artist page "HeyCitizen", the row has no draft status (ADR 0317), and **Versions** (88 to 116 px) and **Review** (124 to 199 px) follow **Redo** at the left.

Evidence: the draft status text fills the free width of the row on a release page. When that text is absent, no element fills the width.

Recommendation: defect. **Review** is the main action of the row, and it stays at the right edge on each feed page. A free space before **Versions** keeps that place when the row has no status. This is a style change in `crates/api/ui/styles.css`, with no change of a decision. The agent makes no change until the operator decides.

Operator choice (2026-12-14): the recommendation. Task 330 builds it, and it is built.

### Finding 128: the copy form does not offer to leave out the fee of the source host

Observed on 2026-12-06 by the agent, in the walk of the Sara Jade tutorial at `96cf2b2` (shot `.studio-dev/sj-bz4/ot1/t07b-copy-form-end.png`). The public Wavlake feed of "Sink or Swim (EP)" pays on 2026-12-06 "Artist" `sarajademusic@strike.me` 90 % and a fee "Wavlake" `wavlake@wavlake.com` 10 %. The form says "Copies 5 tracks and 2 payment recipients". The group "1 value points to feeds.wavlake.com" shows only "Leave out the website". The copy keeps the Wavlake fee, and the artist must remove it on the tab **Payments**.

Evidence: [ADR 0291](../archive/adr/0291-a-copy-brings-its-files-and-names-the-values-of-its-source-host.md) item 7 finds three patterns: an OP3 prefix, a website on the host name of the source, and a recipient with one `customValue` for each track. A fee with an LNURL address on the domain of the source host has none of these patterns.

Recommendation: improvement. Item 7 can also find a recipient with an address on the domain of the source host. That is a change of ADR 0291, so it needs the operator's decision. The agent makes no change until the operator decides.

Operator choice (2026-12-15): the recommendation. Item 7 also finds a recipient with an address on the domain of the source host, and the box to leave it out starts on. A decision record changes ADR 0291 item 7.

### Finding 129: the long website address goes behind the check box

Observed on 2026-12-06 by the agent, in the same walk (shot `.studio-dev/sj-bz4/ot1/t07b-copy-form-end.png`). In the copy form, the row "Leave out the website" shows `https://feeds.wavlake.com/v1/album/naddr1…` on one line. The address is longer than the row, and its last part goes behind the check box at the right.

Recommendation: defect. The address must break, or Studio must cut it with "…" before the check box. This is a style change, with no change of a decision. The agent makes no change until the operator decides.

Operator choice (2026-12-14): the recommendation. The address breaks with `breakableText`, as for findings 26, 60 and 156. Task 330 builds it, and it is built.

### Finding 130: Studio does not find a feed more than six folders deep

Observed on 2026-12-06 by the agent, in the walk of the Thunder Road Media tutorial at `738239e` (`.studio-dev/trm-walk1`). The SFTP folder was the site root of music.behindthesch3m3s.com, a WordPress site. Studio found 100 of the 102 feeds. Two feeds of The Satellite Skirmish are seven folders below the site root: `wp-content/uploads/…/autumnrust/mp3s/album_feed/feed.xml` and `wp-content/uploads/…/polarembrace/rss/videofeed/feed.xml`. With the folder `wp-content/uploads`, Studio found all 102.

Evidence: `LIST_MAX_DEPTH = 6` in `crates/core/src/connector.rs:78`. [ADR 0019](../archive/adr/0019-select-a-feed-from-the-host.md) item 3, changed by [ADR 0295](../archive/adr/0295-catalog-and-overview.md) item 116, gives a depth of 6 folders and 5000 files. Studio gives no notice that it did not look deeper.

Recommendation: improvement. A larger depth, or a notice that names the folders that Studio did not open. Each one changes ADR 0295 item 116, so it needs the operator's decision.

Operator choice in the questionnaire with drawings, 2026-12-06: "Depth 6 and a notice". Studio keeps the depth of 6 and names each folder that it did not open.

Decision: [ADR 0322](../archive/adr/0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) items 1 to 4. Built in task 302.

### Finding 131: Studio has no step that gives many releases one artist page

Observed on 2026-12-06 by the agent, in the same walk. Overview says "97 releases have no artist yet". The user must open each release and set **Artist**. Some artist names have more than one spelling, for example "Matt the Tall" and "Matt The Tall". Three releases have no artist name.

Recommendation: improvement. A step that selects many releases, for example all the releases with the same artist name, and gives them one artist page. Show drawings before a decision.

Operator choice in the questionnaire with drawings, 2026-12-06: "Both". "No artist yet" on Overview groups the releases by artist name, and the artist page gets a sheet that adds releases from the collection (finding 132).

Decision: [ADR 0322](../archive/adr/0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) items 13 to 16, 20 and 21. Built in tasks 305, 305a and 306.

### Finding 132: "＋ Add release" on an artist page makes only a new release

Observed on 2026-12-06 by the agent, in the same walk. On a new artist page, **＋ Add release** (`crates/api/ui/shell.js:815`) makes a new, empty release. It does not move an existing release to the artist. The page of the new release shows "No artist page" on its parent card. A user who wants to put existing releases on the artist page tries this action first.

Recommendation: improvement. The action can also offer the releases in the collection, as **＋ Publish an artist** does on a publisher page. Show drawings before a decision.

Operator choice in the questionnaire with drawings, 2026-12-06: "Both" (see finding 131). **＋ Add release** opens a sheet with the releases of the collection, with the same artist name first, and **＋ Make a new release**.

Decision: [ADR 0322](../archive/adr/0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) items 17 to 22. Built in tasks 305, 305a and 306.

### Finding 133: Studio does not tell about two files with the same feed GUID

Observed on 2026-12-06 by the agent, in the same walk. Two pairs of files have the same feed GUID: `Sat_Skirmish/oldfeed/the_satellite_skirmish_album.xml` and `Sat_Skirmish/the_satellite_skirmish_album.xml` (`b39fc3b2…`), and `satspotlightsymphony copy 1.xml` and `satspotlightsymphony.xml` (`9e3cea98…`). Studio adds each file as a different feed, with no notice. An app uses only one file of each pair. A change to the other file has no effect in the apps.

Recommendation: defect. Studio must tell the user when two feeds have the same GUID, and help the user keep one. Show drawings before a decision.

Operator choice in the questionnaire with drawings, 2026-12-06: "When adding, and Overview". The found list marks the pair and selects one file. Overview shows a notice for a pair in the collection.

Decision: [ADR 0322](../archive/adr/0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) items 5 to 12. Built in task 304.

### Finding 134: the accounts on the getalby.com node give no address

Observed on 2026-12-06 by the agent, in the same walk. Many feeds pay the node `030a58…` with the custom key 696969. Studio calls it "getalby.com node". The agent requested `https://getalby.com/.well-known/keysend/NAME` for each of its 25 accounts, and none gave this node (133 feed rows). For example, `mellowcassette@getalby.com` pays the node `03761901…` with no custom key. Studio says "Studio found no LNURL address for this wallet" for each account.

Inference, not tested: keysend payments to these accounts possibly do not get to the artists at this time. The agent sent no payment.

Recommendation: improvement. Studio can tell the user that the provider no longer knows the account, and that the payments possibly do not arrive. The words need the operator's decision, because Studio cannot prove the loss.

Operator choice, 2026-12-06: the words must be more direct. The operator states that this getalby.com node is no longer available, and that the artist needs a wallet to get the payments.

Decision: [ADR 0322](../archive/adr/0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) items 23 to 25. Built in task 303.

### Finding 135: after Connect, Find Other Feeds shows a second found list

Observed on 2026-12-06 by the agent, in the screenshot walk of task 302. The user connects a local folder. Studio shows "Studio also found these feeds in this folder" at the top of File hosts. Then the user selects **Find Other Feeds** on the card of the host. Studio shows a second list with the same feeds in the card, and the first list stays at the top. The deep folder notice of ADR 0322 item 2 shows above each list, thus two times. This behavior was there before task 302. The notice only follows each list.

Recommendation: defect. One search result shows one time. Show drawings before a decision.

Operator choice (2026-12-15): drawing "In the card only". After **Connect**, the found list opens in the card of the new host, not at the top of File hosts. **Find Other Feeds** opens or refreshes that list. [ADR 0350](../archive/adr/0350-one-found-list-in-the-card-and-a-feed-that-needs-a-step-in-the-page-search-and-the-menu.md) items 1 to 4.

### Finding 136: a locked vault gives a login error in place of the unlock sheet

Observed on 2026-12-07 by the operator, on the server at 390 px on an iPhone. The vault is locked. The user edits an S3 or R2 file host and selects **Save**. Studio shows "Studio could not finish this. The file host refused the login. Check the login of the file host in File hosts." Only **Details** shows "the vault is locked". The form has no unlock control, so the user cannot do the step that the error asks for.

Cause, from the code: `secret_of` in `crates/core/src/connector.rs` gives `ConnectorErrorKind::Unauthorized` when the vault is locked. `crates/api/src/error.rs` maps that kind to 502 `host_unauthorized`. The UI opens the unlock sheet only for 423 `vault_locked` (`crates/api/ui/app.js`, the function that runs a request). Each step that makes a connector from a row with a secret can give this error, not only Save. The guide says that Studio asks for an unlock when a step needs a secret.

Recommendation: defect. A locked vault gives 423 `vault_locked`, so the unlock sheet opens and the request runs again after the unlock. A test covers the save of a host with a secret while the vault is locked.

Built in task 308.

### Findings 137 to 148: messages and guide sentences that the app does not keep

Observed on 2026-12-07 by an independent code review (ChatGPT `gpt-6-astra -e high`) after finding 136. The main session examined the cited code of each finding. "Confirmed" means that the main session read the cause in the code. "Likely" means that the cited code agrees, but the main session did not follow the full path to the screen.

- **137** (confirmed). The Review of a change set says "Studio found no signer. This write needs your signer. Connect a signer first." (`signing.js`, `no_signer`). That page has no signer control. The Review of one feed has **Connect a Signer** (`editor.js`, near `SignerConnect`), but the change set Review (`app.js`, `controls`) does not. The user cannot write.
  Operator choice (2026-12-07): drawing A, a **Connect a Signer** row before the write. Built in task 310.
- **138** (confirmed). Find feeds with a private feed address gives "Give this file host a public address in File hosts." (`address_not_public`). The refused address is the feed address that the user typed, not a file host (`routes.rs`, discover route).
- **139** (likely). A Music Index answer larger than the fixed limit gives "The file is too large. Use a smaller file, or change the limit in Settings." (`too_large`). The user did not give a file, and no setting changes that limit (`musicindex.rs`).
- **140** (confirmed). The guide section "Write to the file host" says "Select **Write to the File Host**." For a host of the kind `manual`, the button is **Upload by Hand…** (`editor.js`). No guide page names that button.
- **141** (confirmed). An SFTP folder with no write permission gives "The server refused the login." `FX_PERMISSION_DENIED` maps to `Unauthorized` (`sftp_wire.rs`), and the login was correct.
- **142** (likely). A written file with the wrong size on the host gives "Check the internet connection of this computer, then try again." (`not_reachable`). The size check in `pipeline.rs` read the host, so the connection operates.
- **143** (confirmed). A download with too little free disk space gives "The file is too large. Use a smaller file, or change the limit in Settings." `DownloadErrorKind::NoSpace` and `TooLarge` share the code `download_limit` (`error.rs`).
- **144** (confirmed). **Add to All Releases** on a block whose recipients all have the split 0 says "Each split of the value block is a fee." `Cause::OnlyFees` is given for each block with a split sum of 0 (`change_set.rs`).
- **145** (confirmed). An HTTP error answer from Music Index gives "Check the internet connection of this computer, then try again." (`network`). `WebErrorKind::Status` falls into the code `network` (`error.rs`). On a server, the request also comes from the server, not from "this computer".
- **146** (likely). A signer refusal after linked releases are written says "Your signer did not sign. Studio wrote nothing." `writeInOrder` writes the releases before the page (`writeresult.js`).
- **147** (likely). The guide says that after a repair button in Review "The diff shows only that one change." The repair changes the draft, and the diff compares the full draft with its base, so the earlier edits stay in the diff.
- **148** (confirmed). The guide `first-steps.md` says that a new label page shows three rows, with **Find an artist that is online**. `FIRST_STEPS.label` in `welcome.js` has only two rows.

Recommendation: defects. 137 needs a control, so show drawings first. The others are text corrections, or one error code that becomes two codes.

Built in task 309: findings 138 to 148.

### Findings 149 to 154: the Review of a People change and two sheet titles

Observed on 2026-12-11 by the agent, in the [agent checks of the older steps](2026-12-11-agent-checks-of-older-steps.md). The agent saw each defect on the screen and read its cause in the code. Findings 149 to 153 are in the Review of a change set. They do not change the data that Studio writes.

- **149**. The line of a correction names parts that Studio did not change. The sheet offered only the Nostr key, and the write changed only the key. Review said "Correct the Nostr key, the payment address and the role of Ann Bell in 2 feeds". `correctStart` (`people.js`) starts each part as selected, also a part that the sheet does not show. `changeLine` then names each selected part.
- **150**. After **Use This Address**, the Simplified view shows a full node address. The address breaks inside a word at 390 px and at 761 px (musicindex ADR 0065 R-FIT-3). An added recipient shows the short form of its address (`review.js`), but a changed address does not.
- **151**. The same view shows the code name "recipient_type". `KEY_WORDS` (`review.js`) has no word for it.
- **152**. The page of a correction has the title "Change". `changeTitle` (`people.js`) has no case for `correct`.
- **153**. After each feed is written, the page still shows **Discard**. The button then gives the confirmation sheet, and after it the notice "Studio did not find these changes." The change set closes with its last write. `controls` (`app.js`) does not examine that state.
- **154**. The sheets "Add from MSP 2.0 Backups…" and "Add from a File Host Folder…" keep the "…" of their buttons in their titles (`app.js`). The "…" tells that a button opens a sheet, so the title does not need it.

Recommendation: defects. Each correction is small and needs no drawing. For finding 153, remove **Discard** after the last write.

Corrected on 2026-12-11: findings 149 to 154. The Node tests examine findings 149 to 153. The agent saw the corrections in a browser walk, with the fit check at 390 px and 761 px.

- **149**. The button of the sheet sends only the changes that the sheet shows (`shownCorrection` in `people.js`). The line also names the picture and the website each alone.
- **150** and **151**. The Simplified view shows the short form of a node address, and "Type: Node Address → LNURL Address". The Detailed view keeps the full address.
- **152**. The page has the title "Correct the Feeds".
- **153**. The page has no **Discard** after the last write (`setAfterWrite` in `recipients.js`).
- **154**. The two titles have no "…". The walk showed the MSP title from the Welcome page. No page opens the folder form with its own title now, so the walk did not show that title. No test examines the two titles.

### Finding 155: the correction sheet hides its options when no selected change has a feed

Observed on 2026-12-11 by the agent, in the browser walk of findings 149 to 154. The defect is older than these corrections.

- **155**. In the sheet "Correct the Feeds", clear the last selected option. The sheet then hides each option and says "Each selected feed is correct." The user cannot select the option again and must close the sheet. The same fault occurs at the start when the only possible change is "Replace other addresses named …", because that option starts not selected. **Correct 1 Feed** then opens a sheet with no option, and the user cannot do the correction. `correctOptions` (`people.js`) gets the IDs of the selected feed rows. With no selected change, the preview has no rows, so no option stays (ADR 0294 item 15).

Recommendation: a defect. Keep each option that has a place in a feed of the sheet while no change is selected. Also give a different text when feeds need a correction and no change is selected, because "Each selected feed is correct." is then false.

Corrected on 2026-12-11: finding 155. An option stays while it has a place in a feed that the user did not clear (`correctOfferIds` in `people.js`). With no selected change, the sheet says "Select a change to see its feeds." ADR 0294 items 15 and 21 have the operator choice. A Node test examines the rule. The browser walk showed the two cases of the finding, and the fit check passed at 390 px and 761 px.

### Finding 156: a refused write in a change set breaks an address inside a word

Observed on 2026-12-11 by the agent, in the [check of task 310](2026-12-11-agent-checks-of-tasks-308-and-310.md).

- **156**. In the Review of a change set, the text of a refused write contains a long web address. The address breaks inside a word at 390 px and at 761 px, and the fit check reports it. The address does not have the mark `data-fit-allow-break` (musicindex ADR 0065 R-FIT-3, musicindex ADR 0080 R-FIT-1 item 2).

Recommendation: a defect. Mark the address in this text.

Corrected on 2026-12-11: finding 156. The text uses `breakableText` (`editor.js`), which marks each web address. The File hosts page had a copy of that code and now uses the same function. No Node test examines the text of the page, so the check is a browser walk with a refused write and the fit check.

### Finding 157: the tab Live Shows moves to the side on the iPhone

Observed on 2026-12-11 by the operator, in step 2 of the [checks of rc.40](2026-12-11-rc40-checks.md). The server runs `v0.1.0-rc.40` (`d9e809f`). The release is "HeyCitizen's Test Album", and the device is the iPhone in Firefox. Firefox on iOS uses WebKit, the same engine as Safari.

- **157**. On the tab **Live Shows** of a release, the page moves to the side. The left edge of the bar, the cover and the check marks of the release checklist are outside the screen, and an empty band shows at the right. Thus one part of the page is wider than the screen. The page walk at 390 px passed in Chromium at `22c3953`, with the test data.

The [screenshot of the iPhone](assets/2026-12-11-finding-157-live-shows-iphone.png) shows the fault.

Recommendation: a defect. Find the part that is wider than the screen with the real live show values in Safari or WebKitGTK, and correct it. Then add the cause to the page walk if the test data did not show it.

Cause: in the narrow layout, the title of the bar is the button `.bar-title-button`. It holds the title and the hidden label ", Destinations" (`.visually-hidden`, `position: absolute`). The button had no position, so the containing block of the label was the bar, and the button did not clip the label. With the Touch text sizes of musicindex ADR 0068 R-TYPE-1, the long title put the label at 425 px. The scroll width of the bar was then 426 px in a window of 390 px. iOS let the page scroll by that width, and WebKitGTK did not.

The page walk did not find the fault for two reasons. It uses a fine pointer, so the title had the macOS text sizes and fit. Also, the fit check of `tools/fit-check.mjs` does not examine an element with the class `visually-hidden`.

Corrected on 2026-12-11: finding 157. The button has `position: relative` (`styles.css`), so it clips its hidden label. The agent did the check in WebKitGTK at 390 px with the hosted feed of the release, and with each Touch rule of the style sheet on. The scroll width of the bar went from 426 px to 390 px, and the title keeps its ellipsis. A check on the iPhone after the next deploy stays open.

### Finding 158: a feed with no file host cannot start its draft after its hosted file changed

Observed on 2026-12-12 by the operator, in the desktop app at `7db8fbf` on a copy of the operator data. The collection is "tj", and the page is Middle Season. The agent then did the same steps in a browser walk on a copy of the same data, and saw the same fault.

- **158**. Open Middle Season. The bar shows "Not saved", the page shows "No changes", and a red notice says "Studio could not save the change. The page changed in a different place. Open the page again, then do the change again." The user did not make a change. Open the page again, or refresh it, and the notice comes again. The user thus cannot edit the page.

The [screenshot of the walk](assets/2026-12-12-finding-158-middle-season.png) shows the fault.

Cause: Middle Season has no file host. Studio starts its draft from the feed XML in its release folder (`start_public_draft` in `pipeline.rs`, ADR 0067 items 3 and 4). That function refuses when the folder file is not the last read version: `GET /api/v1/feeds/3/draft` gives 409 `conflict`, "the release folder has a different feed XML; read the feed again". The hosted file changed after the import.

Each read (`refresh_public` in `pipeline.rs`, and the read in `outside.rs`) records the new version, but no read writes the new bytes to the release folder. Only the import, the migration and the write of a draft write that file. In the copy, the folder file is from 2026-11-23 (`sha256:d7a7c59…`), and the last read version is `sha256:572dc78…`. Only 1 of 39 feeds with no file host has this fault. The step in the notice is also incorrect: "Open the page again" cannot correct the fault.

Recommendation: a defect. The fault is older than task 316: `refresh_public` is from 2026-10-22. A read of a feed with no file host must keep the release folder in step. This applies when the folder file is the last read version and the draft has no edit. The folder file can also hold a written copy that the user did not upload. Studio must not replace that copy, so this condition needs a decision before the correction.

Decision for 158: on 2026-12-12 the operator decided, through the orchestrator session, that a read of a feed with no file host updates the release folder file when it is safe, and asks when it is not safe. [ADR 0287](../archive/adr/0287-library-and-file-operations.md) item 5 owns the rule, and the task of finding 158 builds it:

- The folder file is a version that Studio read before, and the draft has no edit. Studio writes the new hosted bytes to the release folder and shows no message.
- The folder file is a version that Studio wrote and did not upload. The page asks the user to select **Use the Hosted File** or **Keep My Copy**.
- The notice gets a correct step in place of "Open the page again", because that step cannot correct the fault.
- Check: on a copy of the operator data, Middle Season opens with no notice after the next read.

Corrected on 2026-12-12: finding 158, in task 320. On a copy of the operator data, Middle Season opened with no notice after the read, and the folder file was equal to the last hosted version. Core and API tests examine each case of the read and the two selections.

### Finding 159: an Inbox row does not tell what the claim is and what Accept does

Observed on 2026-12-12 by the operator, in the desktop app at `7db8fbf` on a copy of the operator data. The [screenshot of the live walk](assets/2026-12-12-finding-159-inbox-rows.png) shows the rows of "tj".

- **159**. A row of **To confirm** gives one sentence, for example "The Doerfels lists Don't Forget Me.", and the type line "Page · claim". The row does not tell which feed is the feed of the user, or who makes the claim. It also does not tell what proves the claim, or what **Accept** and **Decline** change. 14 rows link two feeds of the collection, but they look the same as a claim from a stranger. The user thus cannot know if a claim is safe to accept.

Recommendation: an improvement that needs mockups and a decision. Each row tells the relation of the other feed to the user (a feed of the collection, a known feed, or a feed that the user does not know), the proof (the feed that lists the link, and when Studio read it), and the effect of each button. The agent makes mockups first. No code changes before the operator selects a layout.

Decision: on 2026-12-12 the operator selected layout B of the mockups (three groups by the relation of the other feed). [ADR 0334](../archive/adr/0334-an-inbox-row-tells-who-sent-the-claim-and-people-rows-show-their-pages.md) gives it. Task 317 built it in parts a to c (3a0b20f, 9e9b8a1, 8f26392).

### Finding 160: the tab menu at narrow widths loses the selected look of the tabs

Observed on 2026-12-12 by the operator, in the desktop app at `7db8fbf`. The page is the Credits tab of a release.

- **160**. At a wide window, the tabs are a segmented control. The selected tab has the gradient, the inner edge and the top highlight of the selected look (musicindex ADR 0051 R-SEG-1 and R-SELECT-1). At a narrow window, the tabs change to a closed menu (ADR 0197 item 4). The menu has the gray fill of a plain button (`.button.page-tab-menu` in `styles.css`). The control thus loses its color and its texture, and it looks like a different type of control.

Operator choice, 2026-12-12: the menu keeps the color and the texture of the segmented control at narrow widths.

Recommendation: an improvement. Give the closed menu the selected look of R-SELECT-1, with the chevron in the text color. R-SELECT-1 does not name a closed menu, and the rule is shared with the other apps. Thus the orchestrator must agree to a line in musicindex ADR 0051 before the change.

### Findings 161 to 163: person feeds, the People list and the message after an export

Observed on 2026-12-12 by the operator, in the desktop app at `7db8fbf` on a copy of the operator data.

- **161**. Studio cannot make a person feed. ADR 0330 item 16 and ADR 0331 item 6 put the person links after namespace discussion #800 and after a person feed in Studio. The draft "People in RSS" (musicindex-research `abe175e`) gives the model: `podcast:medium` `person`, and a two-way link from a credit with `feedGuid`. The operator wants a control that makes a person feed.
- **162**. The People list does not show which people have a page. A row gives the name, the role words, the payment address and the count of feeds with a credit. The row of Middle Season does not tell that Middle Season has an artist page in the collection. No row can tell about a person feed, because item 161 is not built.
- **163**. After **Export People**, the desktop app shows a system message box: "Studio saved studio-people (1).json in your Downloads folder." The box stops all work until the user clicks **OK**. It does not let the user open the file or its folder, and the user cannot select the name or the folder before the save. The name has " (1)", but the app plans " 2" for a name that is in use (`free_path` in `downloads.rs`, ADR 0124 item 6). WebKitGTK thus did not use the planned name.

Recommendation:

- **161**: a feature that crosses the repositories of the suite. The format and the time before #800 are a suite decision for the orchestrator. Studio then needs mockups and an ADR.
- **162**: an improvement that needs mockups. Each row shows a marker for an artist or label page and for a person feed. A row with no page shows how to make one.

Decision for 162: on 2026-12-12 the operator selected the markers of the mockups, with an outline marker for each missing page or person feed. [ADR 0334](../archive/adr/0334-an-inbox-row-tells-who-sent-the-claim-and-people-rows-show-their-pages.md) items 11 to 15 give them. The person feed markers wait for finding 161.

Decision for 161: on 2026-12-12 the operator decided, through the orchestrator session, that the suite uses person feeds now in the format of musicindex ADR 0144. A person feed can be for the user or for a person who asked the user, with a confirmation box. "No person feed" shows only for a person with no page. [ADR 0335](../adr/0335-studio-makes-a-person-feed-from-the-page-of-a-person.md) gives the person feed, and it changes ADR 0334 items 11, 13 and 14.
- **163**: a defect. **Export People** opens the system save sheet. The sheet starts with the name and the Downloads folder. After the save, the page shows a short notice with **Show in Folder**, and no message box stops the work. ADR 0305 item 108 then needs a change for an export that the user starts.

Decision for 163: on 2026-12-12 the operator selected the recommendation, through the orchestrator session. **Export People** opens the system save sheet, with the name and the Downloads folder in it. After the save, a short notice shows **Show in Folder**. No message box shows. The change of [ADR 0305](../archive/adr/0305-shell-and-navigation.md) item 108 for an export that the user starts goes into the same commit as the code.

### Finding 164: the Artist select of a read-only release does nothing and does not tell why

Observed on 2026-12-12 by the operator, in the desktop app on the collection "test". The [screenshot](assets/2026-12-12-finding-164-artist-select.png) shows the fields of the release.

- **164**. The top-level feed "Matt Finlay" (`phafe.com`) has the eyebrow "FEED · READ-ONLY" and shows below "No role". Its release "Government Approved (EP) [432Hz]" is also read-only, and its list "This release needs 1 thing" has "Artist page" with no button. The Artist select shows "Select an artist page", and a click on it does nothing. From this page, the user cannot give the feed "Matt Finlay" the artist role. The user also cannot find an artist page on Music Index or make a new artist page.

Cause, from the code and a walk on a copy of the collection "test":

- The two feeds have no connector. The select has `disabled` when the release has no connector (`editor.js`, the menus of the release credits). The Label select, the Publisher select and the Release alias have the same rule. Near the select, the page does not tell why. The walk gave `disabled: true` with the options "Select an artist page" and "New Artist Page…".
- [ADR 0327](../adr/0327-publisher-feeds-announcements-and-show-grants.md) item 5 decides this: each feed of a link is on a connected host, and Studio does not offer a release that is read-only. The core `link` function in `publisher.rs` refuses a feed with no connector.
- The Role field of the page "Matt Finlay" is also disabled. It has the hint "To change the roles, connect the folder that holds this feed in File hosts." The release page has no such hint.
- [ADR 0299](../archive/adr/0299-feed-moves-and-retirement.md) item 16 gives a read-only feed the same fields as a connected feed. Item 19 gives Review the choice **Connect the File Host of This File**. The other fields of the release thus accept edits, but the link fields do not. The user cannot see why.
- [ADR 0256](../archive/adr/0256-a-release-starts-on-the-page-of-its-artist.md) item 23 and ADR 0174 give a finding of a read-only feed no button. The row "Artist page" thus gives no step.

A connected release has three ways to an artist page. They are the Role field on the page (ADR 0321 item 13), **Find an Artist Page** after **New Artist Page…**, and **＋ Add → Artist** on Overview. A read-only release reaches none of them.

Recommendation: option A kept ADR 0327 item 5 and added a hint with **Connect the File Host of This File** below the selects. Option B lets a read-only draft keep link changes.

Decision for 164: on 2026-12-12 the operator selected option B, through the orchestrator session. A read-only release and a read-only page keep link changes in their drafts, as they keep the other edits. Review asks for the file host before the upload (ADR 0299 item 19). A missing connector does not disable these controls: the Artist, Label and Publisher selects, **New Artist Page…**, **Find an Artist Page** and the Role field of a read-only page. A new ADR changes ADR 0327 item 5 and the core link check. Mockups of the Review step come before the code.

### Finding 165: step 2 of the sheet "Your artist page" has two file host choosers

Observed on 2026-12-12 by the operator, in the desktop app. The [screenshot](assets/2026-12-12-finding-165-two-host-choosers.png) shows step 2, "Where it lives".

- **165**. The select "File host" shows the connected file host "1234". Below it, the five rows of the file host types show: "Folder on this computer", "Nostr site (nsite)", "S3 or Cloudflare R2", "SFTP server" and "Upload by hand". The fields Name and Folder of a new file host also show. The sheet has two choosers for one choice. When the user selects a connected file host, the sheet must not show the types of a new file host.

Cause, from the code:

- The sheet is `StartSheet` in `app.js`. It is the sheet of the three Welcome paths (ADR 0260 items 4 to 7, ADR 0240 item 3). Its model is `hostStepModel` in `welcome.js`.
- [ADR 0122](../archive/adr/0122-a-new-user-starts-with-a-default-file-host.md) item 4 asks for this layout: "With a connected file host, the step also shows a select menu of the connected file hosts." The rows of the types always show. Thus the layout is not a defect of an existing ADR. A change needs a new decision that changes ADR 0122 item 4.
- With a connected file host, the select is selected at the start, and no form shows. A click on a type row selects that row and opens its form, but the select continues to show "1234". The screenshot thus has two selected choices. It is an inference that the operator clicked the row "Folder on this computer", because the code opens that form only after a click.
- No other sheet has the pair. The add forms of a feed (`app.js`, `make-host` and `feed-host`) have a select of the connected file hosts only. The page File hosts has the form of a new file host only. The file picker (`editor.js`) has a select of the connected file hosts only. Review has **Connect the File Host of This File** and the select "Move to a file host", but no type rows.

Options, as mockups in `.studio-dev/mockup-f165/` (not in Git):

- Option 1: one list. The connected file hosts come first as rows, each with its name, the icon of its type and its address. The last row is **Connect a New File Host**. A click on a connected row selects it, and the sheet shows nothing more. A click on the last row opens the five types, and then the fields of the selected type.
- Option 2: the select stays. Its last option is **New File Host…**. The type rows and the fields show only when that option is selected.

Decision: [ADR 0337](../archive/adr/0337-one-file-host-dropdown-in-the-start-sheet-and-arrow-keys-in-each-menu.md) (f5ac471) gives one file host dropdown. Task 322 built it in 05d4723.

### Finding 166: one folder that Studio cannot read stops the add of a folder file host

Observed on 2026-12-13 by the operator, in the desktop app. The [screenshot](assets/2026-12-13-finding-166-unreadable-subfolder.png) shows the form "Connect your first file host" with the type "Folder on this computer" and the folder `/tmp`.

- **166**. After **Add the Folder**, Studio shows "Studio could not finish this. Try again. If the error stays, restart Studio." The details show `/tmp/systemd-private-…-aibroker.service-cTgGj0: Permission denied (os error 13)`. That path is a subfolder of `/tmp` that belongs to the system. Studio cannot read it, and it stops the add of the full folder. Also, the message tells the user to try again and to restart Studio, but neither step can correct this error.

Cause, from the code:

- `LocalConnector::list` in `crates/core/src/connector/local.rs` reads each subfolder of the root. An error from `read_dir` on one subfolder ends the full list with `?`.
- After the add, `feed_candidates` in `crates/core/src/discover.rs` calls `list` to find the feed files that are on the host already. It gives the list error to the route.
- The add itself does not fail. The add route records the file host and answers 201. Then the sheet calls `connector_feeds` (`GET` of the feeds of a connector, `routes.rs`), and only that call fails. The [second screenshot](assets/2026-12-13-finding-166-host-was-added.png) shows the page File hosts after the error: the file host "fghdhgfd" with the folder `/tmp` and "Feeds: None yet". The sheet thus tells the user that the add failed, but Studio keeps the file host. A second try makes a second file host with the same folder.

Seen again on 2026-12-14 by the operator, in the [desktop check walk](2026-12-14-desktop-check-walk.md), check 2. The type was "Upload it yourself" (task 323), with the name "test306" and the folder `/tmp`. The same detail showed. Thus the new file host picker has the same fault.

Task 327 builds the operator choice "Skip and tell", and it is built.

Proposals, with no decision:

- The list skips a subfolder that it cannot read and continues. The result tells the number of skipped folders, as it tells the deep folders (ADR 0322 item 1).
- When the root folder itself cannot be read, the message names the folder and tells the user to select a folder that they own.

Operator choice in the questionnaire, 2026-12-13: "Skip and tell". The list skips each subfolder that it cannot read and continues. After the add, the sheet tells that the file host was added, names each folder that Studio could not read, and tells that Studio does not look in it. When the root folder itself cannot be read, the add stops with "Studio cannot read this folder. Select a folder that you own.", and Studio saves no file host. This is a defect correction in ADR 0287 item 16 and ADR 0019, with no decision record. The work is queued.

### Finding 167: the edit form of a folder file host shows only two fields

Observed on 2026-12-13 by the operator, in the desktop app. The [screenshot](assets/2026-12-13-finding-167-edit-form.png) shows **Edit** of the file host "fghdhgfd".

- **167**. The form has only Name and "Public address of the folder", with **Save** and **Cancel**. The folder does not show, and the form does not tell why the user cannot change it.

Cause, from the code:

- `update_connector` in `routes.rs` changes only the name, the public address and the settings of a Nostr site or an SFTP host key. Its comment cites ADR 0021 for this limit.
- It is an inference that the folder cannot change because each feed of the file host has its path below that folder. A change of the folder is thus a move of each feed, and **Move This Release…** does a move.

Proposal, with no decision: the form shows the folder as text that the user cannot change, with one line that tells how to use a different folder.

Discussion, 2026-12-13: the folder is the local copy that the user uploads. The public address of the folder sets the address of each feed (ADR 0336 items 14 and 15). Thus a new folder changes no public address, and a new public address moves each feed. The statement above that a new folder is a move of each feed is incorrect. The `update_connector` route saves a new public address now, with no warning.

Operator choices in the questionnaire with drawings, 2026-12-13:

- Folder: "Count + Show list". **Edit** of a folder file host has the Folder field with **Choose Folder…**. When the folder has files, the field tells "Studio moves {n} files to this folder. The public addresses stay the same." and a closed row "Show the {n} files" opens the list of the paths. With no files, the line is "The folder has no files. Nothing moves."
- Public address: "Build the move now". An empty address can get a value, as now (ADR 0122 item 8). A change of an existing address with published feeds shows "{n} feeds get a new address." and opens Review of the move of each feed. The user then writes to the folder and uploads the files. **Check the Addresses** reads each new address. Studio announces only each feed that it finds (ADR 0336 items 19 to 21).

Open questions:

- The move of the public address needs ADR 0336 items 13 to 21, which are not built. No code has **Write to the Folder** or **Check the Addresses**.
- The file at an old address gets no pointer from Studio, because the folder now gives the new address. Review must tell this, as ADR 0299 item 23 does. A pointer file for the user to upload at the old address is an open choice.
- The same rule for the public address of an SFTP or S3 file host is not decided.
- Step 2 of the welcome sheet: one row "I upload the files myself" with the question "Does your site keep your folder names?", or the two rows "Folder on this computer" and "Upload by hand" (ADR 0293 item 5). The operator gave no answer.

Status: built. Task 344 builds it, with [ADR 0348](../archive/adr/0348-a-file-host-edit-moves-the-folder-or-the-public-address-of-its-feeds.md). The check of the pointer upload of part b is open.

Operator choice (2026-12-15): "Pointer file + all hosts". For each old feed address, Studio makes a pointer file with `itunes:new-feed-url`, as for a move (ADR 0299 items 64 and 68). The user uploads it at the old address. The same move rule applies to the public address of an SFTP or S3 file host.

### Finding 168: the folder layout on a file host

Raised on 2026-12-13 by the operator, in the main session. This is an improvement, not a defect.

- **168**. Studio gives one layout. A new release folder in the library is `<artist>/<release title>/`, `<label>/<artist>/<release title>/` or `Other/<release title>/` ([ADR 0287](../archive/adr/0287-library-and-file-operations.md) items 6 to 8). On a file host, the path of a file is the release folder, then the path of the file in that folder (item 20). The user cannot select a different layout, for example a flat folder, `feeds/` and `media/` apart, or one folder for each release with its feed XML.

Assessment of a change of the full tree on a host:

- The parts for one release exist. A move puts the feed XML in the release folder on the target host ([ADR 0299](../archive/adr/0299-feed-moves-and-retirement.md) item 21). The old file gets the pointer of ADR 0287 items 60 and 61, and the write announces the old address (ADR 0299 item 24). The old files wait 7, 30 or 90 days before Review offers their deletion (ADR 0299 items 80 to 85).
- A change of the full tree needs three more parts: a plan with each path before and after, one Review for all feeds, and a step that continues after a write fails part way.
- The cost is outside Studio. Apps and indexes find a new feed address only through the pointer in the old file. A folder host or a bucket cannot send an HTTP redirect. A direct link to an old media file breaks when its copy goes. The old copies thus stay for the waiting time.

Operator choice, 2026-12-13: first, a select menu "Folder layout" for each file host, with "By artist" (the current layout) as the start value. It applies only to new releases. A change of the full tree of published releases is for later, and only for a real need, such as a change to a new file host. It then adds the plan, the one Review and the continue step to the existing move. Mockups come before the decision record.

Decided on 2026-12-13 in [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 22 to 26, after finding 183. Finding 183 replaces the choice "for new releases only": a change of the layout moves each file of a host with no public file. The operator selected "Label, artist and release folders" as the value at the start of a new file host. Each existing file host keeps "One folder for each release", the current layout on a host. The words "By artist (the current layout)" above were not correct. [task 325](../tasks/studio-v1-task-325-the-file-hosts-page-and-the-folder-layout.md) builds it.

### Finding 169: the form of a folder file host has no folder picker

Raised on 2026-12-13 by the operator, in the desktop app, on the form "Connect your first file host". This is an improvement, not a defect.

- **169**. The field Folder accepts only typed text. The user must type the full path of the folder.

From the code:

- The desktop app has the route `POST /api/v1/choose-folder`, which opens the folder dialog of the system ([ADR 0287](../archive/adr/0287-library-and-file-operations.md) item 55). The first-run library sheet (`LibrarySheet` in `app.js`) and the release folder sheet of the Files page (`editor.js`) put **Choose Folder…** next to their path field.
- ADR 0287 item 55 says that only those two sheets open the dialog. The folder form of a file host thus needs a decision that changes item 55.

Operator choice, 2026-12-13: add **Choose Folder…** to the Folder field of the form of a new folder file host, in the desktop app only. The server keeps the text field. The work is queued: first a decision record that changes ADR 0287 item 55, then a task. The task also examines the other forms that ask for a path on this computer. **Edit** of a folder file host stays as it is, because a new folder there is a move (finding 167). No mockup, because the control exists on two sheets.

Decided on 2026-12-13 in [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) item 7: the form of a new folder file host, in "Upload it yourself", has **Choose Folder…**. [task 323](../tasks/studio-v1-task-323-the-start-sheet-and-one-file-host-picker.md) builds it. The other forms that ask for a path on this computer are not examined yet.

### Finding 170: "Changed outside Studio" names a cause that Studio does not know

Observed on 2026-12-13 by the operator, in the desktop app on the collection "test". The [screenshot](assets/2026-12-13-finding-170-changed-outside.png) shows the group "No artist yet" with the release "HeyCitizen's Test Album" and the mark "Changed outside Studio". The operator added an old local copy of the live data as a folder file host, and also the address of the live feed.

- **170**. The mark tells the user that a person or an app changed the feed outside Studio. Here, the copy that Studio read is older than the public feed, and nobody changed the feed after a write of Studio. The mark thus gives a wrong cause. The line "No changes" below the mark also reads as "nothing changed", but it means that Studio has no edits that are not saved.

Cause, from the code:

- `crates/core/src/outside.rs` reads the public address of the feed and compares the bytes with the last file that Studio read or wrote ([ADR 0259](../archive/adr/0259-studio-checks-each-feed-and-the-left-panel-marks-its-state.md)). The result tells only that the two files are different.
- `outsideMark` and `stateMark` in `crates/api/ui/outsidecheck.js` give the words "Changed outside Studio" and "Moved outside Studio". [ADR 0269](../archive/adr/0269-a-change-from-outside-gives-choices-by-case-and-names-its-writer.md) and ADR 0259 own them.
- The core already reads the `generator` and the `lastBuildDate` of the public file (`Writer` in `outside.rs`, ADR 0269 items 1 to 4).

Proposal, with no decision: the words state only what Studio knows. When the two files have a `lastBuildDate`, the mark tells which file is newer: "Public feed is newer" or "Public feed is older". With no date on one side, the mark is "Public feed differs". The notice on the release page gives the two dates and the writer of the public file. The line "No changes" becomes "No edits in Studio". A change needs a decision record that changes ADR 0259 and ADR 0269.

Operator choice in the questionnaire, 2026-12-13: "Compare by date", the proposal above. The mark is "Public feed is newer" or "Public feed is older" from the `lastBuildDate` of the two files. With no date on one side, or with the same date and different bytes, the mark is "Public feed differs". The notice on the release page gives the two dates and the writer of the public file. "No changes" becomes "No edits in Studio". "Moved outside Studio" becomes "Moved to a new address". [ADR 0343](../archive/adr/0343-studio-checks-each-feed-compares-the-public-feed-by-date-and-names-its-writer.md) records the decision and supersedes ADR 0259 and ADR 0269. Status: built in task 340.

### Finding 171: two controls in a group of "No artist yet" offer the same artist page

Observed on 2026-12-13 by the operator, in the [screenshot of finding 170](assets/2026-12-13-finding-170-changed-outside.png).

- **171**. The heading of the group "HeyCitizen · 1 release" has the button **Use HeyCitizen** and the select menu "Use an artist page". The select menu has only one page, HeyCitizen. The two controls thus give one choice. Also, when a page has the name of the group, the button replaces **Make an Artist Page**, and the heading then has no way to make a new page.

Cause, from the code: [ADR 0322](../archive/adr/0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) item 16 gives the two actions. The select menu lists each writable artist page, and this includes the page of the button (`artistGroup.pages` in `app.js`).

Operator choice, 2026-12-13: one dropdown, as the file host dropdown of [ADR 0337](../archive/adr/0337-one-file-host-dropdown-in-the-start-sheet-and-arrow-keys-in-each-menu.md). The button **Add to an Artist Page** opens one menu. The page with the name of the group is the first item, with the line "Same name as these releases". The other writable artist pages follow. After a separator, the last item is **Make an Artist Page**. The group "No artist name" has the same menu with no first item. [ADR 0344](../archive/adr/0344-one-menu-adds-a-group-of-releases-to-an-artist-page.md) records the decision and changes ADR 0322 item 16. The menu uses `MenuControl`. Status: built in task 341.

### Finding 172: the section "Retire and remove" is at the end of a long page

Observed on 2026-12-13 by the operator, in the desktop app. The [first screenshot](assets/2026-12-13-finding-172-retire-section.png) shows the end of the artist page "HeyCitizen", and the [second screenshot](assets/2026-12-13-finding-172-row-menu.png) shows the menu **⋯** of its Catalog row.

- **172**. To remove a release or a page, the user scrolls past each field of the page to the section "Retire and remove". The menu **⋯** of a Catalog row has only **Sign to a label…**, **Choose a publisher…** and **Open**.

From the code:

- [ADR 0300](../archive/adr/0300-the-retire-rows-the-section-retire-and-remove-and-the-file-list-of-a-delete.md) item 6 makes "Retire and remove" the last section of a release page, a publisher page and a playlist page (`pages.js`).
- Each feed page already has a Settings page, with the sections of `pageSequence('settings')`. The person page already puts its Delete section on its tab Settings (`pages.js`, `tab: 'settings'`).
- `movepages.js` gives the items of the row menu.

Operator choice, 2026-12-13:

- The section "Retire and remove" moves from the feed page to the end of the Settings page of that feed, as the Delete section of a person.
- The menu **⋯** of a Catalog row has **Open** first. After a separator, the last item is **Retire or Remove…** in the destructive style. It opens the Settings page of the feed at the section "Retire and remove". It does not remove or retire by itself, because the section gives the choices and the domain warning.
- A decision record changes ADR 0300 item 6 and the row menu.

### Finding 173: the server writes no log line for a failed sign-in

Observed on 2026-12-13 by the operator, on the hosted server. A user could not sign in on 2026-12-12. The operator could not find the cause in the server log.

- **173**. A failed sign-in, sign-up or signer connection writes no log line. The operator thus cannot find the cause. Possible causes are a wrong passphrase, the limit of attempts, a signer that did not answer, and a method that the account does not have.

From the code:

- `crates/server/src/auth.rs` has one `eprintln!`, for a user folder that a deletion did not remove. `sign_in`, `nostr_sign_in`, `nip46_sign_in`, `recovery_sign_in` and the passkey routes give the error to the browser only.
- `limits.rs` counts the failed attempts in memory. A block of the attempts also writes no line.
- The answer to the browser must stay the same for an unknown email and a wrong passphrase (ADR 0056 item 8). A log line for the operator does not change that answer.

The cause in this case came from read-only queries of `server.sqlite` and of the user folder. The user made an account with a Nostr signer on 2026-11-16. On 2026-12-12, the user tried to sign in with a different method.

Proposal, with no decision: each failed sign-in writes one line with the method, the error code and the account ID when the account is known. The line has no email, no key, no passphrase and no code.

Operator choice, 2026-12-15: the proposal, before 0.1.0-rc.41. [ADR 0341](../archive/adr/0341-the-artist-folder-layout-at-the-start-no-lock-box-and-a-log-line-for-a-failed-sign-in.md) items 10 to 12 give it.

### Finding 174: a person with an account makes a second account and is not told

Observed on 2026-12-13 by the operator, on the hosted server, in the same case as finding 173.

- **174**. The user made account 6 on 2026-11-16 with a Nostr signer. That account has no email. On 2026-12-12, the sign-in failed, and the user made account 11 with an email. Studio did not tell the user that an account with a Nostr signer existed. The user now has two accounts, and the work of account 6 is not in account 11.

From the code:

- An email sign-in with an email that has no account gives the general failure, by design (ADR 0056 item 8). Studio thus cannot tell from the email that the person has an account with a different method.
- A Nostr sign-in with a known key opens that account. A sign-up with a known key gives `pubkey_in_use`. A sign-up with a new email gives a new account.
- The sign-in screen does not tell which method a person used at sign-up.

Proposal, with no decision: the sign-in failure names each sign-in method that the person can try. An example is "If you made your account with a Nostr signer, use Sign in with Nostr." The sign-up form tells the same before a new account. The answer must not tell if an email or a key has an account (ADR 0056 item 8).

Operator choice (2026-12-15): the proposal. The failure names the other sign-in methods, and the sign-up form gives the same hint.

### Finding 175: the box "Lock against import" adds a tag that music feeds do not need

Observed on 2026-12-13 by the operator, in the case of finding 173. A draft of a publisher feed had the new line `<podcast:locked>no</podcast:locked>`. The public feed had no `podcast:locked`.

- **175**. The box **Lock against import** on the Feed settings page writes `yes` when the user sets it. When the user clears it, it writes `no` and does not remove the tag. A set and a clear thus give a change that the user did not want. The operator also states that music feeds do not need this tag.

From the code:

- `setLocked` in `SettingsPage` (`crates/api/ui/editor.js`) sets the value `yes` or `no`. It never removes the element.
- [ADR 0318](../archive/adr/0318-the-shell-and-the-editor-pages.md) item 21 gives the box. The feed check does not need the tag: an absent `podcast:locked` is an absent optional element ([ADR 0326](../archive/adr/0326-feed-check.md)).
- Some feeds have the tag already. Mutton, Mead & Music has `yes` ([ADR 0324](../archive/adr/0324-a-music-podcast-feed-and-the-grant-of-its-live-shows.md)).

Operator choice in the questionnaire with drawings, 2026-12-13: "No box; keep, can remove". The Feed settings page has no box **Lock against import**, so Studio adds the tag to no feed. A feed that has the tag keeps it. Its Feed settings page shows "This feed asks other platforms not to import it." with **Remove the Lock**, which removes the element in the draft. Studio does not remove the tag by itself. The work is queued. The task changes ADR 0318 item 21.

[ADR 0341](../archive/adr/0341-the-artist-folder-layout-at-the-start-no-lock-box-and-a-log-line-for-a-failed-sign-in.md) items 6 to 9 give it, on 2026-12-15, before 0.1.0-rc.41.

### Finding 176: the Sign in screen puts the email form first and wraps four buttons of different widths

Observed on 2026-12-13 by the operator, on the hosted server. The screenshot shows the Sign in card in the dark theme.

- **176**. The email form fills the top half of the card, so the other methods look secondary. In the case of finding 174, the user had only a Nostr account and typed an email first. The four buttons wrap in two rows of different widths, and **Sign In**, the main button, is the smallest. The eye button is outside the passphrase field, so the passphrase field is narrower than the email field. The two links at the end do not tell when to use them.

From the code:

- `SignInPage` in `crates/api/ui/app.js` puts the four buttons in one `.actions` row. The links are `button link` elements in the grid of `.card`.
- Some values of these rules are not values of `musicindex-assets/tokens/tokens.json`. The card radius is 22, and the tokens give `card` 20. The card gap is 22, the `.actions` gap is 10, the `.field` gap is 6 and the side padding of `.button` is 18. None of these is on the `space` scale. The card shadow is 0 20 60, and the token `floating` is 16 and 48, for a popover, a menu or a sheet only.
- `.actions`, `.field` and `.button` apply on each page of Studio. A change of their values is thus a change of the full app.

Operator choice in the questionnaire with drawings, 2026-12-13: "Email, then 'or' list". The email form stays at the top, with a full-width **Sign In**. After a line with "or", each other method is one full-width row with an icon: "Signer extension (Alby, nos2x)", "Amber or a bunker" and "Passkey". The eye button is in the passphrase field. The links are "No account? Make an Account" and "Lost your sign-in? Use the Recovery Key". The work is queued.

Open: the token values of `.card`, `.actions`, `.field` and `.button` apply to the full app. Their correction needs a comparison with the two other apps first (musicindex ADR 0131). The sign-up screen gets the same layout, as an inference from the choice.

Task 332 builds the layout, and it is built. The token values stay out of that task. The same layout on the sign-up screen is an inference and stays open for the operator.

Operator choice (2026-12-15): the sign-up screen gets the same layout as the sign-in screen. The token values stay open.

### Finding 177: a signer sign-in opens a session, and then no method opens the vault

Observed on 2026-12-13 by the operator, on the hosted server. The operator signed in with a signer extension. A step in Studio then opened the sheet "Unlock Studio". The sheet has only **Unlock with a Signer Extension**. That button gives "The vault has no key for this signer." The sheet gives no other method, so the user cannot open the vault.

- **177**. A Nostr sign-in works, but the vault of the account has no Nostr wrapper. The Nostr wrapper is the copy of the vault key that the signer encrypts to its own key ([ADR 0056](../archive/adr/0056-server-sign-in-methods-and-vault-wrappers.md) item 11). Without it, a signer cannot open the vault. The account has no email, so it has no passphrase.

From the code:

- `GET /vault/nostr-wrapper` (`get_nostr_wrapper`, `crates/api/src/routes.rs`) gives 404 `no_nostr_wrapper` when the vault file has no Nostr wrapper.
- The NIP-07 sign-up (`signerAuth`, `crates/api/ui/app.js`) has two steps. The server first makes the account and the vault. The browser then asks the extension to encrypt the vault key, and sends the wrapper. If the second step fails, the account and the vault stay, with no wrapper. Examples are an extension with no NIP-44, a closed signer window and a page reload.
- A Nostr sign-in with a known key (`nostr_known`, `crates/server/src/auth.rs`) makes a new vault when the vault file is missing. Only a NIP-46 signer adds a wrapper there. A NIP-07 extension adds none.
- In the two cases, the new vault stays open for that session. While it is open, the account page can add the wrapper. After the vault locks, no method opens it.
- `unlockMethods` (`crates/api/ui/account.js`) gives the sheet only the methods of the session. The sheet does not offer the recovery key. The recovery sign-in of ADR 0056 item 29 is only on the sign-in screen, and it needs a recovery key from the sign-up.
- ADR 0056 item 9 states that a Nostr sign-in gives a session and that the vault stays locked. A passphrase sign-in (item 7) and a passkey sign-in (item 24) open the vault.

Not known: which of the two paths made the vault of this account. The vault file shows the wrappers that it has. The operator can show them, read-only, on the server:

```sh
sudo sh -c 'for f in $(find /var/lib/docker/volumes/studio_studio-data/_data -name vault.json); do echo "$f"; python3 -c "import json,sys; print([w.get(\"kind\") for w in json.load(open(sys.argv[1]))[\"wrappers\"]])" "$f"; done'
```

Data from the server, 2026-12-13, from read-only commands of the operator:

- Of the 11 vaults on the server, only the vault of account 10 has no wrapper for the sign-in method of its account. Its wrappers are `['recovery_hkdf']`. Its folder is `945d9d1b2a251a4e449e45cf467ee67f`.
- Account 10 is the account of the operator. The operator made it to do the steps of finding 174 again.
- Account 10 has the key `npub109pc6vlklws9k5f8vahq2yrdgap7uyqyt7zqknetd5tjzche8t2qvr5aaj` and no email. The server made it on 2026-12-13 at 00:14:53 UTC.
- The recovery wrapper shows that the sign-up made this vault. Only the sign-up makes a vault with a recovery wrapper (`create_vault(None, recovery_key)`). The sign-in path for a missing vault file makes a vault with no recovery wrapper (`create_vault(None, false)`). Thus the step that encrypts the vault key did not complete after the server made the account. The data does not show why.
- The vault of account 6 (finding 174) has a `nostr` wrapper. The sign-in failure of finding 174 thus has a different cause.
- The user of account 10 can open the vault with the recovery key, if the user kept it (ADR 0056 item 29). The recovery sign-in then makes the user add a method. A signer extension added there writes the wrapper.

Operator choice, 2026-12-13:

1. A sign-in with a signer also opens the vault, for convenience. This changes ADR 0056 item 9, so it needs a decision record.
2. A user can always open the vault. No path can make an account with a vault that no method of the account opens.

Operator choices in the questionnaire with drawings, 2026-12-13:

3. "Sign-in fails". A sign-in with each method gives a session only when it also opens the vault. When the vault does not open, the server makes no session. The Sign in screen gives the cause and **Use the Recovery Key**.
4. "Finish at next sign-in". A sign-up can stop after the server makes the account and before the vault gets the wrapper of the sign-in method. The vault then holds no secret, and no method of the account opens it. The next sign-in with the same key does the sign-up step again. It makes a new vault, the wrapper of the signer and a new recovery key. Studio shows the new recovery key one time and tells that the first recovery key does not open the vault.
   Account 10 thus becomes correct at the next sign-in of the operator.

Investigation before the decision record:

- How the sign-up can keep the account only after the wrapper exists, or how a subsequent sign-in can repair a vault with no wrapper. A vault that no method opens holds no secret that a person can open. An example of a repair is a new vault at the next sign-in, as `nostr_known` does for a missing file. The investigation must examine if a person then cannot open a secret of that vault.
- If the sheet "Unlock Studio" offers the recovery key.
- If a Nostr sign-in that opens the vault needs a second signer step (`nip44.decrypt`). An alternative is that the sign-in sends the vault key in the same step.
- A test that each sign-up and each sign-in leaves a vault that a method of the account opens.

### Finding 178: the publisher sheet names a third step that it does not have, and the label sheet has no first artist step

Observed on 2026-12-13 by the operator, on the hosted server. The screenshot shows step 2 of the sheet "Your label page".

- **178**. The step line of the publisher sheet shows "Your name", "Where it lives" and "Your first artist". The label sheet shows only "Label name" and "Where it lives". A label also needs a first artist, so a step is missing in the label path.

From the code:

- `PATHS` in `crates/api/ui/welcome.js` gives the publisher path three step names and the label path two.
- `StartSheet` in `crates/api/ui/app.js` has two steps only: `now` is 0 or 1. **Make the Page** closes the sheet and opens the new page. The third step name of the publisher path thus does not become the current step.
- [ADR 0260](../archive/adr/0260-the-welcome-page-and-the-first-steps.md) item 4 gives the three names, and item 8 gives the first-step rows of the new page. For the label path, "Add an artist" is a row of the page and not a step of the sheet.

Operator choices in the questionnaire with drawings, 2026-12-13:

1. "Step 3 in the sheet". The label sheet gets the third step "Your first artist". It has the text "Which artist releases music on {label name}?", the field "Artist name" and the hint "Their page goes on the same file host. Add more artists later." The buttons are **Back**, **Skip for Now** and **Make the Pages**. **Make the Pages** makes the label page and the artist page below it, as drafts. The two pages go on the file host of step 2. **Skip for Now** makes only the label page.
2. "Select menu + name". The publisher sheet gets a third step that works, "Your first artist or label". That step has the text "Who do you publish first?", a select menu with "An artist" and "A label", and a name field. Its buttons are the same as in choice 1.
3. "Keep two steps". The music sheet keeps two steps. "Add your first album" stays the first row of the new artist page, because the add of an album needs the full page "Add tracks".

The work is queued. The task changes ADR 0260 items 4 and 8. Open: the first-step rows of a label page and a publisher page that the third step made.

Decided on 2026-12-13 in [ADR 0338](../archive/adr/0338-the-welcome-page-and-the-first-steps.md), which supersedes ADR 0260. [task 323](../tasks/studio-v1-task-323-the-start-sheet-and-one-file-host-picker.md) builds it.

### Finding 179: step 2 of the start sheet is very long, and the other file host pickers show only a name

Observed on 2026-12-13 by the operator, in the desktop app. Three screenshots show step 2 of the sheet "Your artist page".

- **179**. With no connected file host, step 2 shows five large type rows and the form of the selected row below them. The sheet is thus very long. With a connected file host, the dropdown has a second level: **Connect a New File Host** opens the same five rows below the dropdown. The operator wants one short step that looks the same in the two cases.

From the code:

- `StartSheet` in `crates/api/ui/app.js` shows the type rows when `hostStepModel` gives no menu, or when the user selects **Connect a New File Host**. [ADR 0337](../archive/adr/0337-one-file-host-dropdown-in-the-start-sheet-and-arrow-keys-in-each-menu.md) items 1 to 6 give this.
- Five other pickers are native select menus that show only the name of the file host:
  - `AddHostForm` in `crates/api/ui/app.js`, the select menu "Type of file host".
  - `MakeFeedForm` in `crates/api/ui/app.js`, the select menu "File host". It shows only with two or more file hosts.
  - `AddFeedForm` in `crates/api/ui/app.js`, the select menu "File host". It shows only with two or more file hosts.
  - The move sheet of a release in `crates/api/ui/editor.js`, the select menu "To this file host".
  - `MoveAllSheet` in `crates/api/ui/editor.js`, the select menu of the file host that the releases move to.

Operator choices in the questionnaire with drawings, 2026-12-13:

1. "Two headed groups". Step 2 always has one dropdown "File host". There is no type row below it. The menu has the group "Your file hosts", with each connected file host, and the group "Add a new one", with each type of file host. With no connected file host, only the second group shows. The row **Connect a New File Host** goes away.
2. "Its form, one button". When the user selects a type, its form shows below the closed dropdown. Its one button connects the file host and makes the page. When the user selects a connected file host, only the buttons show below the dropdown.
3. "One shared tall picker". The six pickers use one shared component. Each row has the icon of the type, the name, and a second line with the type and the address. A picker for a move or a new feed lists only the connected file hosts. The picker in **Add a file host** lists only the types.
   The rows have the minimum height for two lines of text and the icon. They are lower than the current rows of the start sheet.

The work is queued. It changes ADR 0337 items 1 to 6, ADR 0122 item 2 and ADR 0260 item 6. A change of ADR 0337 items 1 to 6 needs a decision record. Open: the row height in pixels, and if the two other apps of musicindex ADR 0131 need the same picker.

Decided on 2026-12-13 in [ADR 0338](../archive/adr/0338-the-welcome-page-and-the-first-steps.md) items 6 to 10 and [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 1 to 4. [task 323](../tasks/studio-v1-task-323-the-start-sheet-and-one-file-host-picker.md) builds it.

### Finding 180: two types of file host for an upload by hand, repeated icons, and an optional public address

Observed on 2026-12-13 by the operator, in the desktop app. The screenshot shows the type rows of step 2 of the start sheet.

- **180a**. "Folder on this computer" and "Upload by hand" are two types. For the user, the two mean "I upload the files myself". The only difference is one property of the site: it keeps the folder and file names, or it renames the files.
- **180b**. "Folder on this computer" and "SFTP server" have the same icon `hard-drive`. "Nostr site (nsite)" and "Upload by hand" have the same icon `upload`.
- **180c**. The row of the folder says "The public address is optional." Without a public address, a feed has a placeholder GUID and placeholder file addresses (ADR 0122 items 5 to 12). Music apps thus cannot play it, and Studio cannot examine the upload. Thus the text is not correct for a real user.

From the code:

- `HOST_ROWS` in `crates/api/ui/welcome.js` gives the rows, their icons and the text of the folder row. A server has no folder file host, and its first row is the temporary area.
- [ADR 0293](../archive/adr/0293-a-file-host-for-an-upload-by-hand.md) items 1 to 6 give the `manual` file host: no folder, an address that the person pastes for each file, and a random GUID. [ADR 0336](../adr/0336-a-read-only-feed-keeps-link-changes-in-its-draft.md) item 13 names a row "Folder on this computer, then upload by hand".
- The suite has the Nostr icon `icons/custom/nostr.svg` in musicindex-assets.

Operator choices in the questionnaire with drawings, 2026-12-13:

1. "One row + one question". The menu has one type "Upload by hand", with the line "For a site with no API". Its form has the text "Studio writes your pages. You upload them to your site." It has the select menu "Does your site keep your folder and file names?":
   - "Yes, my site keeps them" gives the folder file host. The form has the fields Folder and "Public address of the folder (recommended)".
   - "No, it renames them" gives the `manual` file host of ADR 0293, for a site such as Bandzoogle.
   - On a server, the form has no "Yes", because a server has no folder file host.
2. The public address of the folder is recommended, not optional. The hint is "Without it, music apps cannot find your songs, and Studio cannot check your upload."
3. The Nostr site uses the Nostr icon of the suite, `icons/custom/nostr.svg`.

Open: the icons of the other types. The recommendation is a different icon of the current set for each type. The icons are `folder` for the folder, `cloud` for S3 and `hard-drive` for SFTP. **Upload by hand** gets `upload`, and the temporary area gets `circle-dashed`.

The work is queued with finding 179. It changes ADR 0293 items 1 and 5, ADR 0122 items 2 and 3, and ADR 0260 item 6. It needs a decision record.

Operator choice in a second questionnaire with drawings, 2026-12-13, after the mockup canvas: "All one colour". Each icon of the file host picker is a light line drawing in a gray tile. The Nostr site uses the bolt shape of `icons/custom/nostr.svg` with no purple. Studio uses color for the kinds of item, such as a feed, an artist and a label. A color for each type of file host would be a second color code. This replaces item 3 of the first choices for the picker. The purple Nostr icon stays on the Nostr sign-in.

Operator choice, 2026-12-13: the type has the name "Upload it yourself" and the icon `upload`. The line of the row is different for each shell:

- On the desktop: "A local folder on this computer. For Bandzoogle, Squarespace, a hosting file manager or any site with no API".
- On a server: "For Bandzoogle, Squarespace, a hosting file manager or any site with no API".

The name replaces "Upload by hand" in each text of the type: the row, the sheet title "Upload it yourself · {host}" and the second line of a connected file host. The write button of Review was **Upload by Hand…** (ADR 0293 item 4). The recommendation is **Upload It Yourself…**.

Open: on the desktop, the path for a site that renames the files puts its files in the Downloads folder. The desktop line names a local folder, so that path can put its files in a folder that the person selects. The decision record gives this.

Decided on 2026-12-13 in [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 5 to 9. On the desktop, "No, it renames them" has a Folder field, and the files of each upload go into that folder. [task 323](../tasks/studio-v1-task-323-the-start-sheet-and-one-file-host-picker.md) builds it.

### Finding 181: after a save, the desktop shows a message with only OK

Observed on 2026-12-13 by the operator, in the desktop app. The operator pushed **Save File** in the sheet "Upload by hand · bandzoogle". A system message box said "Studio saved asdf.xml in your Downloads folder." It had only the button OK.

- The message has no button that opens the folder. The person must find the file without help, and then upload it.
- In a web browser, the browser shows its own list of downloads with a link to the folder. Studio adds nothing there.

From the code:

- `finished_message` in `crates/desktop-app/src/downloads.rs` gives the text. `main.rs` shows it in a message box with `MessageDialogButtons::Ok`.
- `options.folder_reveal` in `crates/desktop-app/src/main.rs` opens the file manager at a file. `peopleExportNotice` in `crates/api/ui/people.js` uses it for the button **Show in Folder** after an export of People.

Recommendation: after a download, the desktop shows the notice of the People export, with **Show in Folder**. This notice replaces the message box. The browser keeps its own download list.

Make no change until the operator asks.

Decided on 2026-12-13 in [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 10 to 13. [task 324](../tasks/studio-v1-task-324-one-upload-sheet-and-show-in-folder.md) builds it.

### Finding 182: the folder flow has no check of the upload, and the flow for an upload by hand takes one file at a time

Observed on 2026-12-13 by the operator, after finding 181. The two types of finding 180 mean "Studio writes, and the person uploads". The two flows are different in two ways:

- **182a**. A folder file host gives no check of the upload. The write result says "Written" and gives the public address (`writeResult` in `crates/api/ui/writeresult.js`). Studio does not read the files at their public addresses after the person uploads the folder.
- **182b**. The sheet of ADR 0293 items 14 to 18 has one row for each file. The person saves, uploads and pastes the address of each file, one at a time.

On a site that renames the files, two upload steps are the minimum, because the feed contains the addresses of the songs and the pictures. Upload step 1 sends the songs and the pictures. Upload step 2 sends the feed. The one-file-at-a-time sheet is not necessary.

Not examined: if the outside check of ADR 0259 finds a folder that the person did not upload.

Operator choice in the questionnaire with drawings, 2026-12-13: "One flow, batched".

1. One upload sheet for the two kinds of finding 180.
2. A site that keeps the names: Studio writes the folder. The sheet has **Show in Folder**, the step "Upload the folder to your site." and **Check**. **Check** reads each changed file at its public address and compares the SHA-256 with the written file. The result line is, for example, "7 of 7 match".
3. A site that renames the files: upload step 1 has **Save {n} Files**, which saves each new file of the draft at the same time, and **Show in Folder**. It has one text box for all the addresses. Studio reads each address and finds its file by the SHA-256, so the sequence of the addresses is not important. Upload step 2 is the feed, with **Review the Feed**, as in ADR 0293 items 18 to 22.
4. Each save on the desktop uses **Show in Folder** (finding 181).

The work is queued with findings 179 and 180. It changes ADR 0293 items 14 to 18 and the write result of a folder file host. It needs a decision record.

Operator choice in a second questionnaire with drawings, 2026-12-13: "One .zip download". On a server, the sheet gives the new files of the upload as one .zip file, in the folder layout of the file host. **Download as .zip** replaces **Show in Folder**. The step text is "Unzip it and upload the folder to your site." The server thus has the path for a site that keeps the names, with a public address and **Check**. On a site that renames the files, upload step 1 also gives its files as one .zip file on a server. This changes item 1 of finding 180 for a server.

From the code: no crate of Studio writes a .zip file at this time. ADR 0204 item 43 gives a storage limit for each user, and the decision record must say if a .zip file counts against it. A .zip file of many songs can be large.

Decided on 2026-12-13 in [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 14 to 21. The .zip file is a stream, and Studio does not keep it, so it does not count against the storage limit of ADR 0204 item 43. [task 324](../tasks/studio-v1-task-324-one-upload-sheet-and-show-in-folder.md) builds it.

### Finding 183: the File hosts page has no mockup for the changes of findings 179 to 182

Observed on 2026-12-13 by the operator, after the mockups of findings 179 to 182. The mockups showed only the start sheet, the upload sheets and the move picker. The File hosts page (`Hosts` and `HostCard` in `crates/api/ui/app.js`) also changes. The mockup canvas has a row for the page after this finding.

Operator choices, 2026-12-13:

1. Each host card has **Show All Files…**. It opens a sheet with each file of the host, in groups by folder. The columns are File, Size, "Used by" and "On the site". A select menu shows all files, the files that are not in a feed, or the files that are different on the site. No API route gives this list at this time. `GET /connectors/{id}/feeds` gives only the feed files.
2. The temporary area ("Try it here") gets **Edit**, with the field "Final public address". The text below the field says that a feed is correct only at the address that it contains. Studio writes the address of each file into the feed, so the person must give the address where the files will be at the end. With no address, the feeds use the address of the server, and they stop when the 7 days end. This changes ADR 0122 item 9.
3. Each file host has a folder layout select. The values are "One folder for each release" (`release/`), "A folder for each artist" (`artist/release/`), "Label, artist and release folders" (`label/artist/release/`) and "All files in one folder". Each value shows its path pattern. An example of the paths for one release shows below the select. The first value is the default, and it is the current rule of ADR 0032 item 4. The start sheet does not show the select.
4. One host has one layout. Studio can change the layout only when no file of the host is public. A public file is a file that a public address serves at this time. When the layout changes, Studio moves each file of the host to the new layout. When the host has a public file, the select is locked. A note then tells the person to add a new file host and use **Move All Releases…**.
5. Each card shows one button for its condition. Examples are **Check the Upload**, **Check the Connection**, **Upload It Yourself…**, and **Move All Releases…** for the temporary area. A ⋯ menu holds the other actions. **Remove** is the last item of the menu. **Show in Folder** on the desktop and **Download as .zip** on a server are also in the menu.

Recommendations that the operator did not select:

- The files of the temporary area are not public for item 4, because they stay only 7 days.
- A site that renames the files can change its layout at all times, because the layout changes only the local folder or the .zip file.
- **Check the Upload** is a new button that does the check of finding 182 item 2 again.
- **Find Other Feeds** is not on a host for a site that renames the files. Such a host has no folder that Studio can read, and a public address does not show the files.

The work is queued with findings 178 to 182. It needs a decision record, because each type of file host gets the folder layout.

Decided on 2026-12-13 in [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 22 to 30. The temporary area has no address of the server, so a feed with no final public address keeps its placeholders. [task 325](../tasks/studio-v1-task-325-the-file-hosts-page-and-the-folder-layout.md) builds it.

### Finding 184: a replaced file goes into a new folder, not into the folder of the file that it replaces

Observed on 2026-12-13 by the operator, on the live release "The HeyCitizen Experience" on `files.heycitizen.xyz`. The operator replaced the MP3 of the track "Christmas Time Again". Studio uploaded the new file to `Songs/Albums/The-Heycitizen-Experience/the_heycitizen_experience/ChristmasTimeAgain.6f0b1b62.mp3`.

- **184**. Each other file of the release is in `Songs/Albums/The-Heycitizen-Experience/`, next to the feed file `the_heycitizen_experience.xml`. A different tool put them there before Studio read the feed. The new file is the only file in a new subfolder. The old file `ChristmasTimeAgain.mp3` is not in the release folder now. Its `.jpg` and `.srt` files stay there.

Cause, from the code and the public folder listing of 2026-12-13:

- `release_path` in `crates/core/src/pipeline.rs` gives the path of each library file on a host: the folder of the feed file, then a folder with the name of the feed file with no extension, then the path of the file (ADR 0032 item 4).
- `planned_path_on` in `crates/core/src/inventory.rs` uses only that path. It does not examine where the other files of the release are on the host, or where the file that it replaces was.
- Thus each feed that Studio did not lay out gets a new subfolder at its first changed file.

Not examined: why the new file has the hash name of ADR 0287 item 32 in a folder that had no file before. The collection of the operator is not visible from the agent sandbox.

Effect on ADR 0339: item 22 gives each existing file host "One folder for each release", and item 26 locks the layout of a host with a public file. Neither item tells where a new or changed file goes when the files of a release are not in the layout of the host.

Proposal, with no decision: a changed file goes into the folder of the file that it replaces. A new file of a release that has files on the host goes into the folder where most of those files are. The folder layout of the host applies only to a release with no file on the host. This needs a change of ADR 0339 items 22 to 26 and ADR 0287 items 20 and 22.

Decided on 2026-12-13 in [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 22 to 25. Studio finds the layout of each file host from its files. A changed file goes into the folder of the file that it replaces. Part a of [task 325](../tasks/studio-v1-task-325-the-file-hosts-page-and-the-folder-layout.md) builds item 24 first. The new file of this finding stays in its subfolder until then.

### Finding 185: after a window resize from narrow to wide, an open sheet stays open but is not modal

Observed on 2026-12-13 by the agent, in the drive-ui walks of task 324. The walk opened Review and the sheet "Upload it yourself". It changed the window from 1280 px to 390 px and back to 1280 px.

- **185**. At 390 px, `document.querySelectorAll('dialog:modal')` gave 2. After the change back to 1280 px, and also at 900 px, it gave 0, but `dialog[open]` gave 2. The two sheets then show in the page flow, at the top of the page. The page can move below them, and the other parts of the page can receive input. A change of the theme, a screenshot, `$edges()` and `$overflow()` did not change the modal condition.

Not examined: which part of the shell moves or makes the dialog elements again at the change from the narrow layout to the wide layout. Who can see it: a desktop user who makes the window wider than 760 px while a sheet is open.

Proposal, with no decision: find the cause in the shell. If the shell moves a dialog element, open the sheet again with `showModal()` after the move.

Task 331 finds the cause and corrects it. This is a defect correction, and it is built.

### Finding 186: the export of a collection with no vault shows the passkey warning, and its button fails

Observed on 2026-12-14 by the operator, in the desktop app built from local `main`, in the [desktop check walk](2026-12-14-desktop-check-walk.md), check 1. The open collection was "clean". Its folder has no `vault.json`. The operator opened **Settings**, **Data**, **Collections**, **Actions**, **Export…**.

- **186a**. The sheet showed "Your vault cannot open in a different Studio." and "Only your passkeys open it, and a passkey works only on this server. Make a recovery key first." The collection has no vault, and a desktop vault has no passkey.
- **186b**. **Make a Recovery Key** gave "Studio could not finish this." The details said "make the vault first: this step keeps a secret". The sheet has no other button that goes on, so a collection with no vault cannot be exported.
- **186c**. `EXPORT_WARNING_DESKTOP` in `crates/api/ui/move.js` keeps the passkey text of the server. Only its first line is for the desktop.

Cause, from the code: `vault_methods` in `crates/api/src/workspace.rs` gives no method for a vault that is absent. `movable` in `crates/api/src/account.rs` then gives `false`, and `exportView` in `crates/api/ui/move.js` shows the warning screen for each `movable: false`. `new_recovery_key` needs a vault, so it fails with `vault_required`.

Not examined: if the import of an archive with no vault works.

Proposal, with no decision: the export facts give the state "no vault". With no vault, the sheet shows the normal export with the row "Vault: None yet", and the export goes on. The desktop warning gets its own text with no passkey.

Operator choice (2026-12-14), second: the first choice of the proposal conflicts with ADR 0262 items 6 and 12, which need `vault.json` in each archive. The operator then selected "Make a vault first": with no vault, the sheet asks for a passphrase, makes the vault and then exports. The desktop warning gets its own text with no passkey. Task 329 builds it, and it is built.

### Finding 187: the password manager does not stop the passphrase requests of the desktop app

Observed on 2026-12-14 by the operator, in the desktop app, in the [desktop check walk](2026-12-14-desktop-check-walk.md), check 1. The operator opened the collection HeyCitizen, which has the wrapper `device` ("Unlock on this computer"). The collection export asked for the vault passphrase.

- **187**. The operator keeps the key in a password manager (KeePassXC, through the keyring). The operator finds it annoying that Studio still asks for the passphrase to be typed in.

This is the current decision, not a defect. [ADR 0235](../archive/adr/0235-the-desktop-app-can-open-the-vault-from-the-keyring-of-the-computer.md) item 11: the keyring unlock at the start does not count as a recent unlock, so a sensitive change asks for the passphrase. Item 13: after a lock, Studio asks for the passphrase and does not read the keyring.

Not examined: whether the prompt came at the collection switch, at the export, or at both.

Proposal, with no decision: a change of ADR 0235 items 11 and 13. Options: the keyring can also open the vault after a lock, or it can give the recent unlock, with a new request to KeePassXC each time. Each option lowers the protection of ADR 0106 on a computer where another person can use the open session.

Decision, 2026-12-15, with finding 194: [ADR 0340](../archive/adr/0340-the-desktop-keyring-is-enough-and-a-lost-passphrase-has-a-way-forward.md) items 6 and 7. With the computer key, the export, the import and a new recovery key ask no question. Only a new passphrase and the removal of an unlock method need a recent unlock. After a lock, the keyring opens the vault again. [Task 336](../tasks/studio-v1-task-336-one-keyring-key-for-the-computer-and-fewer-questions.md) built it in 7f22aa2.

### Finding 188: the library keeps the folders of removed feeds, and the export takes them

Observed on 2026-12-14 by the operator, after the collection export of check 1 of the [desktop check walk](2026-12-14-desktop-check-walk.md). The collection was HeyCitizen.

- **188**. Studio kept, and the export took, many feeds that the operator removed from the collection a long time ago.

Facts, from a read-only look at the data folder on 2026-12-14:

- The table `feeds` has 4 feeds, with the folders `lofi`, `HeyCitizen/HeyCitizen's Test Album`, `the_heycitizen_experience` and `the-complete-heycitizen-experience-volume-1`. The table `library_files` has 59 rows, and each row has a feed of the table `feeds`.
- The library folder also has 9 folders that no feed uses: `feed`, `Hookah`, `into%20the%20light`, `live-at-the-fickle-pickle-into-the-valueverse`, `nathan-abbott-everything`, `one`, `Other`, `pixelpalace` and `prismind-desciples_by_design-rss`. Each one has a feed XML file. `Other` also has a picture. The folder `HeyCitizen` has 4 XML files and media files.
- The export with no audio and no images still takes the feed XML files of the library (`ExportRequest` in `crates/api/src/account.rs`). Thus the archive has the XML files of the removed feeds.

Not examined: which step removed these feeds, and when. If a remove of a feed leaves its release folder now, or only an older version did. Which XML files of `HeyCitizen` belong to a removed feed. If an import of the archive shows the removed feeds again. The operator saw the removed feeds when he opened the archive.

Proposal, with no decision: the export takes only the library files of the feeds of the collection. A remove from the collection deletes the release folder file of the feed after the undo time. A one-time cleanup offers to delete the folders that no feed uses.

Operator choice (2026-12-14): the first part of the proposal. The export takes only the library files of the feeds of the collection. Task 329 builds it, and it is built. The delete after a remove and the cleanup of the old folders stay open, with no decision.

Operator choice (2026-12-15): the rest of the proposal. A remove from the collection deletes the release folder of the feed after the undo time. Studio offers one time to delete the folders that no feed uses.

### Finding 189: an artist page from a publisher feed of Music Index does not work, and the sheet does not tell that the collection has the feed

Observed on 2026-12-14 by the operator, in the desktop app, in the [desktop check walk](2026-12-14-desktop-check-walk.md), check 2. The collection was tj. Its publisher feed "Elijah Lied" (`https://www.doerfelverse.com/artists/elijahlied/elijahliedpubfeed.xml`, GUID `83685084-baf9-5932-ba75-08453d6eedc1`) has no role and no file host. The operator selected **Make an Artist Page** on a group of "No artist yet", and searched "elija" in the sheet "Find an artist page".

- **189a**. The group "Publisher feeds on Music Index" showed "Elijah Lied · Artist · Makes a new artist page from it". The sheet did not tell that the collection has this feed. The group "Your artist pages" did not show, because `addPageSearchGroups` in `crates/api/ui/addfeeds.js` takes only a page with a file host.
- **189b**. The operator selected that row. The sheet showed "‹ Results · Elijah Lied", the line "Elijah Lied names no publisher feed and no artist. Go back and select a different result, or type the name." and only **Type the Name**. Elijah Lied is a publisher feed with the role artist, so the line is not true, and the row did not do what it said.

Cause of 189b, from the code: `pick` in `crates/api/ui/app.js` (near line 1743) sends each row of the group "Publisher feeds on Music Index" to `found`, which is the step of a found release (ADR 0298 items 7 to 12). The row action `make-page` of `addPageSearchGroups` is not read. `found` gives `found.artist` from `row.artist`, which a publisher row does not have. `foundReleaseStep` in `crates/api/ui/addfeeds.js` then finds no page and no artist name, and gives the line of a release with no artist.

Not examined for 189a: if the Music Index row has the GUID of the collection feed. `mark_lookup_rows` in `crates/api/src/people.rs` hides a row with that GUID (`in_studio_id`), so the row that showed has a different GUID, or the mark did not run.

Proposal, with no decision: a publisher row of Music Index makes the page from that feed, as its line says. A publisher feed of the collection with no file host shows in the sheet with its state, for example "In your collection · No file host", and an action that gives it the role artist. When Studio cannot use a row, the line tells why.

Task 328 corrects 189b, which is a defect of ADR 0297 item 18. The rest of the proposal has no decision. Task 328 is built.

### Finding 190: the menu "Use an artist page" of a group of "No artist yet" is empty and does not tell why

Observed on 2026-12-14 by the operator, in the same walk and collection as finding 189. The collection tj has three publisher feeds, The Doerfels, Elijah Lied and Middle Season. Each one has no role and no file host.

- **190**. The menu "Use an artist page" on the heading of a group showed no artist page. The menu did not tell why, and it did not offer the publisher feeds of the collection.

Cause, from the code: the menu lists only the artist pages that Studio can write, with a file host and the role artist (task 306 item 2, `pages` of `artistNameGroups` in `crates/api/ui/shell.js`). The operator choice of finding 171 keeps this list.

Proposal, with no decision: with no writable artist page, the menu has a line that tells why, for example "No artist page that Studio can write." A publisher feed of the collection with no role or no file host shows with its state and the step that makes it usable. This needs a change of ADR 0322 item 16 together with finding 171.

Operator choice (2026-12-15), for 189a and 190: the proposals. A publisher feed of the collection with no role or no file host shows in the sheet and in the menu. It shows its state and the step that makes it usable. An empty menu tells why it is empty. Mockups come before the decision record.

Operator choice (2026-12-15), mockups: drawing "Own group first" for 189a. The group "In your collection" comes first, and its row shows the state and **Make It an Artist Page…**. The Music Index row of the same feed does not show. Drawing "Section with a step" for 190. The menu gets the section "Needs a step first", and a selection opens the step. [ADR 0350](../archive/adr/0350-one-found-list-in-the-card-and-a-feed-that-needs-a-step-in-the-page-search-and-the-menu.md) items 5 to 15.

### Finding 191: KeePassXC gives the session, but the vault does not open from the keyring

Reported on 2026-12-14 by the operator, in the [desktop check walk](2026-12-14-desktop-check-walk.md), check 4.

- **191**. "KeePassXC opens my session but not my vault." The vault of HeyCitizen has the wrapper `device` ("Unlock on this computer"), so by [ADR 0235](../archive/adr/0235-the-desktop-app-can-open-the-vault-from-the-keyring-of-the-computer.md) item 10 the start of the app opens the vault with no unlock screen.

From the code: a collection **Open** restarts the process (`crates/desktop-app/src/main.rs`, `finish`), and `start` in `crates/desktop/src/lib.rs` calls `unlock_from_device_store` at each start. Thus a restart on HeyCitizen also reads the keyring. The user guide says "The vault of the new collection starts locked." That text does not agree with this code path.

Not examined: which build the operator saw this in (the installed package is rc.29, `2d4fb25`, older than the keyring fixes of rc.30). If the unlock screen showed "Studio could not open the vault from the keyring of this computer. Enter the passphrase." (item 12). If the keyring entry `vault-{device ID}` exists. Finding 187 can be the same cause.

### Finding 192: a hidden feed keeps the notice "Music Index has not read your write" for days

Observed on 2026-12-14 by the operator, in the desktop app, on the release "HeyCitizen's Test Album" (tab **Files**, file host bastone).

- **192**. The notice "Music Index has not read your write of 12/5/2026, 4:27:43 PM yet." shows, with "Sent · 12/5/26, 4:28 PM", **Dismiss** and **⋯**. The write is 9 days old. The hosted feed has `<podcast:block>yes</podcast:block>` and `<itunes:block>Yes</itunes:block>`, so Music Index does not read it. The notice cannot end in a different way than **Dismiss**, and it does not tell the cause.

From the code: `writeNotice` in `crates/api/ui/outsidecheck.js` gives the state `no_reply` for each write with a podping that Music Index did not read. It does not read the block of the feed. The notice stays until the user selects **Dismiss** (ADR 0228 item 8). The core sends the podping also for a blocked feed: no code in `crates/core/src/pipeline.rs` or `crates/core/src/announce.rs` reads `podcast:block`.

Not examined: the hosted feed has `lastBuildDate` 8 Dec 2026 and the generator "Music Index Studio 0.1.0-rc.38", so a later write exists. Why the notice names the write of 5 Dec. If Music Index gives a state for a blocked feed.

Proposal, with no decision: for a feed with `podcast:block` yes, Studio sends no podping and shows no wait notice. Review says "This feed is hidden. Music Index and the apps do not list it." An older notice of such a feed goes away.

Operator choice (2026-12-15): the proposal.

### Finding 193: no folder layout with the label at the root

Reported on 2026-12-14 by the operator, in the desktop app, on the select "Folder layout" of a file host. The select showed "Label, artist and release folders · label/artist/release/".

- **193**. The operator changed his mind about this layout. An artist and a release do not often change, but a label can. A label folder at the root then gives a new path to each file below it.

From the code and ADR 0339: item 22 gives "Label, artist and release folders" as the value at the start of a file host with no feed. `Layout::LabelArtistRelease` is `#[default]` in `crates/core/src/host_layout.rs`, it is the first value of `LAYOUT_OPTIONS` in `crates/api/ui/hostcard.js`, and `crates/api/ui/app.js` (near line 3606) uses its paths as the example when the host gives none. Item 24 keeps the files of a release where they are, so a label change does not move written files. But a new release of the same artist then goes into the folder of the new label, and the releases of one artist are in two folders.

The data of the operator on 2026-12-14: each file host with no feed has `found_layout` `{"kind":"label_artist_release"}`, for example CloudFlare in HeyCitizen, t306 in tj, and asdf and bandzoogle in clean. No file host has a `folder_layout` value. Thus the detection gives this layout to an empty host.

Operator choice, 2026-12-14: remove the value "Label, artist and release folders". The select keeps "Found on this host" (when Studio finds a label pattern on a host, that stays), "A folder for each artist", "One folder for each release" and "All files in one folder". A decision record changes ADR 0339 items 22 and 25.

Open for that record: the value at the start of a host with no feed. The agent proposes "A folder for each artist", the next value in the list. A migration changes each stored `label_artist_release` value of an empty host to the new start value.

Operator choice, 2026-12-15: "A folder for each artist". [ADR 0341](../archive/adr/0341-the-artist-folder-layout-at-the-start-no-lock-box-and-a-log-line-for-a-failed-sign-in.md) items 1 to 5 give it. Studio reads a stored `label_artist_release` as "A folder for each artist", so no migration is necessary.

### Finding 194: the desktop app asks for the passphrase too often

Reported on 2026-12-15 by the operator. The operator wants the desktop app to ask much less for the passphrase and for an unlock.

- **194**. The desktop app asks at each start with the start value "Ask for the passphrase", after each lock, before an export, an import, a connected app, a passkey or a recovery key, and for each collection. Finding 187 is one example.

From the code and the ADRs: [ADR 0235](../archive/adr/0235-the-desktop-app-can-open-the-vault-from-the-keyring-of-the-computer.md) items 1, 11 and 13, [ADR 0106](../archive/adr/0106-a-sensitive-account-change-needs-a-recent-unlock.md) item 2 and [ADR 0262](../archive/adr/0262-a-user-can-export-and-import-an-account.md) item 3 give these questions. Each collection has its own keyring entry, and a copy does not take it (ADR 0235 item 9).

Operator choice, 2026-12-15: "Keyring is enough", "On" for a new vault and "One key per computer". [ADR 0340](../archive/adr/0340-the-desktop-keyring-is-enough-and-a-lost-passphrase-has-a-way-forward.md) items 1 to 8 give them. Finding 187 follows from the same items.

### Finding 195: a desktop user who lost the passphrase has no way forward

Reported on 2026-12-15 by the operator: a user of an older desktop build on Linux lost the passphrase. The agent then examined the code at `2ace668` with a ChatGPT audit, and did a test in the harness with the desktop binary of task 329.

- **195**. The desktop app gives no next step when the passphrase is lost:
  - The core opens the vault with the recovery key (`open_with_recovery_key`), but no desktop screen or route uses it.
  - The unlock screen has only the passphrase field. It has no link to a new vault and no link to Collections.
  - The harness test: after a rename of `vault.json`, Studio starts with the vault state `absent` and keeps the collection and the host. A new vault opens. The S3 host then gives "the vault does not have the secret of the connector". `PUT /connectors/1` cannot take a new secret, and Studio does not remove a host that has feeds.
  - With no vault file, a host action gives `vault_locked`, and the unlock then gives 500 `vault`.
  - `hosts_for` stops at the first host with a missing secret, so one such host stops the file actions of the other hosts.
  - No screen changes the passphrase. No screen makes a recovery key after the user declined it.
  - A desktop import of a vault with no passphrase wrapper gives a vault that the desktop cannot open after a lock.

Operator choice, 2026-12-15: "New vault, old kept", "Enter the key again" and "Settings > Lock". [ADR 0340](../archive/adr/0340-the-desktop-keyring-is-enough-and-a-lost-passphrase-has-a-way-forward.md) items 9 to 22 give them.

Also found by the audit, on the server, and not in ADR 0340: a recovery session cannot ask for a second unlock after its unlock is older than 5 minutes, and the page "Add a way to sign in" after a recovery has no row for a remote signer (NIP-46). [ADR 0106](../archive/adr/0106-a-sensitive-account-change-needs-a-recent-unlock.md) items 1 and 2 and [ADR 0056](../archive/adr/0056-server-sign-in-methods-and-vault-wrappers.md) item 29 already decide the correct behavior. These are defect corrections.

Open, with no decision: a link from the unlock screen to Collections, and **Change the Passphrase** on the server Account panel.

Operator choice (2026-12-15): the two. The unlock screen gets a link to Collections, and the server Account panel gets **Change the Passphrase**.

### Finding 196: an imported image does not go to its track, and it gets the name `image-{n}`

Reported on 2026-12-17 by the operator. The operator imported an MP3 file and an image file into a release. The file list then showed `image-2.png`, 3300894 bytes, in "The Heycitizen Experience", with the state "Not checked".

- **196a**. Studio does not attach the image to the track. The image does not go into the image field of the track.
- **196b**. The image gets the name `image-2.png`. The operator wants the name of the track, as an audio file gets.
- **196c**. The person cannot give a name to an imported file.

From the code at `5c412e7`:

- `crates/api/ui/editor.js` near line 1442: the first image of an import becomes the album art only when the release has no image. Each other image starts as "Not used". The person must select a track in the menu of the image row. Thus a release with a cover gives no track image after an import of one audio file and one image file.
- `importPlace` in `crates/api/ui/upload.js` sends `{ kind: 'image' }` also for an image that a track uses. The place has no track position and no track title.
- `name_import` in `crates/core/src/pipeline.rs` gives `image-{n}` to each `ImportPlace::Image`. [ADR 0342](../archive/adr/0342-the-feed-file-is-in-the-release-folder-and-an-imported-file-gets-a-short-name.md) item 8 decides this name. Thus 196b changes an accepted decision.
- No screen changes the name of an imported file. ADR 0342 item 11 keeps the name and the address of a file that is on a host.

Open, with no decision:

- 196a: the start value of the image menu for an import of one audio file and one image file into a release with a cover.
- 196b: the name of a track image, for example `{nn}-{title}.{ext}` as the audio file of the track. This changes ADR 0342 item 8.
- 196c: a name field for each file of the import sheet, before the add. A name change after the write moves the address of the file.

Status: built. [ADR 0352](../archive/adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 25 to 28 decide the three points, and task 350 builds them.

### Finding 197: a transcript file shows as uploaded, but the write does not put it on the file host

Reported on 2026-12-17 by the operator. The operator added `PeakAgenticChristmas.srt` to a track of "The Heycitizen Experience". The UI showed the file as uploaded. After the write with rc.42, the public feed has this element:

```xml
<podcast:transcript url="https://files.heycitizen.xyz/Songs/Albums/The-Heycitizen-Experience/PeakAgenticChristmas.srt" type="application/srt" rel="captions" language="en" />
```

The agent read that address on 2026-12-17, and the file host gave 404 Not Found.

- **197**. Studio writes the address of a transcript file into the feed, but it does not put the file on the file host. Review, the confirmation after the write and the feed check give no warning.

From the code at `98ccc85`, with a ChatGPT search that the agent examined:

- The lyrics field of a track sends the file to Studio with no import place (`crates/api/ui/editor.js` near line 1005). Studio keeps the file in the library and gives its planned public address. The upload bar shows the bytes that Studio received, not the bytes on the file host.
- `feed_addresses` in `crates/core/src/pipeline.rs` near line 3296 gives the images, the enclosures and the alternative enclosures. It does not give `item.transcripts`. The agent read this function.
- The write puts a library file on the host only when `feed_addresses` gives its address (`host_operations`, near line 4873, from the ChatGPT search). Thus no upload operation goes to the connector, and the feed write continues.
- Inference: the same omission removes a transcript from the upload sheet of a `manual` file host and from the file list of Review.
- The file keeps its source name, because `name_import` runs only with a place, and `ImportPlace` has no transcript value. ADR 0342 item 8 gives no name for a transcript.

This is a defect correction: an imported file must go to the file host before the feed names its address. Open, with no decision: the name of an imported transcript, for example `{nn}-{title}.srt`.

Status: corrected. Task 349 puts each transcript file on the file host. [ADR 0352](../archive/adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) item 30 gives the name of an imported transcript.

### Findings 198 to 200: missing files, a changed file address and file actions on a file host

Reported on 2026-12-17 by the operator, after finding 197.

- **198**. Studio must know when a file that a feed names is not on its file host, and it must show this. Finding 197 is one example: the feed named a transcript that gave 404.
- **199**. When the person changes the address of a file in a field, Studio must ask if it moves the file to the new address. When the new address has no file, Studio must give a warning.
- **200**. The File hosts page must let the person add, delete, move and rename files and folders.

From the code and the ADRs at `1bc115c`:

- [ADR 0326](../archive/adr/0326-feed-check.md) items 16 and 17 read an audio address only for an `http` address and for a missing size. No finding of the feed check names a file that the host does not have. The check after a write examines only the files of its own operations (finding 197).
- No decision moves a file when the person changes its address in a field. ADR 0299 moves the files of a release to a different file host, and items 167 and 168 are open questions about moves.
- [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) gives the File hosts page with the folder layout and the list of the files of a host. It gives no file action.
- No current decision covers the three points. Each one crosses the core, the API and the UI. Thus they need a decision record and mockups first.

Operator choices, 2026-12-17, through a questionnaire with drawings:

- 198: "Field, check and Review". Studio reads each file address when a page opens. A missing file gives a Stop row in the feed check, a line under its field with one repair button, and a Stop in Review before the write.
- 199: "Question under the field". After the person leaves an address field, a line under it asks "Move the file to the new address?" with **Keep It There** and **Move the File**. **Move the File** puts a move into the draft, and the write does the move. When the new address has no file, the line gives a warning.
- 200: "Folder tree, drag and drop". The Files sheet of a file host has a folder tree and a file list. A drag of a file to a folder moves it, and each row has a menu **⋯**. Each action must also work from the keyboard (ADR 0010).

A decision record gives the three. Open for that record: a change to a file that a feed uses also changes the feed and goes to Review (ADR 0007), and the delete of a file that a feed uses.

Operator choices, 2026-12-17, for finding 196 and ADR 0352 item 6, through a second questionnaire with drawings:

- 196b: "Name of the track". An image of a track gets `{nn}-{title}.{ext}`.
- 196c: the person can rename a file. Studio gives a warning when Music Index already has the file at its old address.
- ADR 0352 item 6: "Warn, write allowed". A missing file that the write cannot upload gives a Warning in Review, and the write can continue.

[ADR 0352](../archive/adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 6 and 25 to 30 give them. Item 25 gives 196a as a technical choice: an image starts with the track of the audio file with the same name.

### Finding 201: a write to the temporary area with a final public address always fails

Reported on 2026-12-21 by the operator, with a screenshot from a tester on the server. The tester wrote an artist page to the temporary area. Review showed "Studio could not write the page." and the step "Check the internet connection, then try again." The fold "Details" had this text:

```text
these files did not pass the check, and Studio deleted nothing: https://phafe.com/wp-content/uploads/rssfeed/music/matt-finlay.xml does not pass: https://phafe.com/wp-content/uploads/rssfeed/music/matt-finlay.xml answered with status 404
```

The agent read that address on 2026-12-21, and the site gave 404 Not Found.

- **201a**. The temporary area has a final public address ([ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) item 28). The write puts the feed file into the temporary area, and then it requests the feed at the final address. The file is not there yet, so each write fails, and **Try Again** fails also.
- **201b**. The step "Check the internet connection, then try again." is incorrect for an address that answers 404. The connection works, and the file is absent.

From the code at `08b43fa`, which the agent read:

- `connector::open` in `crates/core/src/connector.rs` near line 891 makes the temporary area a `LocalFolder` with the `base_url` of its config. Thus `public_url` of the area gives the final address.
- `written_feed_url` in `crates/core/src/pipeline.rs` near line 8201 gives that address, and `confirm_new_addresses` near line 8231 requests it. A 404 gives `PipelineErrorKind::NotReachable`.
- `manual_upload::folder_destination` skips this request only for the kind `local`. The kind `temporary` gets no such skip.
- `crates/api/ui/errors.js` line 15 gives the one step of `not_reachable` for each cause.
- The test `a_temporary_area_uses_the_final_address_for_placeholder_guids` examines the GUID only. No test does a write to a temporary area with a final address.
- Inference: the tester gave the final address in **Edit** of the temporary area. The agent did not see the account of the tester.
- Inference: an uploaded audio file or image of such a feed fails the same check, because `confirm_new_file` requests the public address of each new file.
- After the failure, `keep_draft_after_failed_confirmation` keeps the draft. The feed file is in the temporary area.

Added on 2026-12-21, after the operator gave more facts. The tester added the existing releases from Music Index, and typed the base address `https://phafe.com/wp-content/uploads/rssfeed/music` for the file host.

- Music Index has the releases of the tester below that base address, for example `matt_finlay/kulture_collection/Kulture_Collection.xml`. It has no feed at `matt-finlay.xml`. The agent read the two release feeds from `api.musicindex.org` on 2026-12-21.
- Thus the feed of the failed write is a new artist page. Studio made its address from the base address and the file name `matt-finlay.xml`.
- `match_connector` in `crates/api/src/routes.rs` near line 4719 links a feed to a file host only when a file on that file host has the same `podcast:guid`. The base address links no feed. The temporary area starts empty, so the releases of the tester stay with no file host.
- **201c**. The form does not tell the person that a base address alone links no existing feed. The person can think that Studio now writes to the site of that address.
- **201d**. The new artist page gets the name `matt-finlay.xml` at the base folder. The site of the tester uses the folder `matt_finlay`. Studio found no layout, because no file of the site is on the temporary area.

Operator direction, 2026-12-21, for 201c and 201d. It is a direction and not a decision record:

- Studio examines what exists below a base address. The person can write there with a method of their own.
- When the person adds a feed whose address is below a base address, Studio uses the names and the folder structure of the files that exist there.

From the code at `b9672b5`: no function links a feed to a file host by its address. [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) item 23 finds a layout only from files that the file host lists. A web server gives no file list, so Studio can know only the addresses in the feeds of the collection and in the feeds of Music Index. The direction crosses the core, the API and the UI, so it needs mockups and a decision record.

Added on 2026-12-21, after the operator asked what a person tests in the temporary area:

- **201e**. The field "Final public address" of the temporary area ([ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) item 28) stops the write that the area is for (201a). Its job can move to **Move All Releases…**, where the real address is known.
- **201f**. On a server, the temporary area is the first type and the selected type, also for a person who adds existing feeds from Music Index. The area has no use for that person.
- **201g**. The words "Try it here (temporary)" do not say what the person can try, or that no file there is public.

Operator answers, 2026-12-21, after the mockups in `.studio-dev/mockup-201/`. The text below is the reading of the agent. The operator confirmed it on 2026-12-21:

- The temporary area must change into a file host of "Upload it yourself" with little work. The important point is that the person can get the files.
- The field "Final public address" stays. Studio treats the temporary area as the final place. The check of a write must show that the feeds are correct after the person replaces the files of the site with the files of the area.
- The operator gave no answer about the name of the area and about the place of a new artist page. These two points stay open.

From [ADR 0339](../archive/adr/0339-one-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 8 and 15: on a server, "Upload it yourself" for a site that keeps the names is a `manual` file host with a public folder address. Studio writes the files in the folder layout, gives **Download as .zip**, and **Check** compares each file at its public address. Thus a temporary area with a final address needs the same steps.

Decision, 2026-12-21: [ADR 0360](../archive/adr/0360-a-temporary-area-with-a-final-address-and-the-feeds-below-a-public-address.md) decides 201a to 201e. [ADR 0359](../archive/adr/0359-the-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) consolidates ADR 0339 for it. 201f, 201g and the place of a new artist page stay open, in the section "Open Points" of ADR 0360. No code is built.

### Finding 202: the Inbox shows links that need nothing from the user

Reported on 2026-12-22 by the operator, with a phone screenshot of the server (rc.43). "To confirm" was empty and said "No link waits for your side." The fold "Not shown: 2" had the rows "Betty Jones lists Kulture Collection." and "test lists Kulture Collection.", each with "Feed · claim" and the cause "The feed of {name} does not have this link." The operator also sees a row when a different person adds a song of the operator to a playlist. The operator does not know why these rows show, and they need no step.

What the code does:

- `refresh` in `crates/core/src/inbox.rs` (near line 273) asks Music Index for the `waiting_link` rows of each release and each page of the collection (`waiting_links` in `crates/core/src/musicindex.rs`, the route `/v1/feed-problems`).
- For a release, each row with the direction `publisher_to_music` or `publisher_to_playlist` is a candidate: the index says that a different feed lists the release.
- `verify_side` (near line 766) then reads the public file of that feed. It gives no link when the file has a different GUID, when its medium is not `publisher`, or when it has no `podcast:remoteItem` for the release.
- `verify_candidate` (near line 522) then gives the cause "The feed of {name} does not have this link." The row goes into the fold "Not shown". [ADR 0356](../archive/adr/0356-the-inbox.md) item 8 gives this fold: it holds each declined link and each link that the index gives and that the hosted file does not have.
- The kind word is "Feed" when the index gives no known medium for the other feed (`kind_word`, near line 1286).

Thus the two rows mean: the index has a record that "Betty Jones" and "test" list "Kulture Collection", and the public files of these two feeds do not agree with it. Studio correctly asks nothing. But it shows the record, and the fold is the only content of the page.

Not examined: the answer of the index for these two feeds, and why their public files do not have the link. Possible causes are an old index record, a page that was not written to its public address (finding 201 has such a page), and a feed with a medium that is not `publisher`. Inference: a playlist of a different person gets the same result, because its medium is `musicL` and the medium check refuses it. No test or index answer confirms this inference.

The faults for the user:

- **202a**. A row that needs no step and that the user cannot remove shows on the page. The fold is closed at the start, but its count "Not shown: 2" makes the user open it.
- **202b**. The cause "The feed of Betty Jones does not have this link." does not tell what the row is, why Studio shows it and that nothing is necessary.
- **202c**. One fold holds two different things: a link that the user declined (the user can select **Show Again**) and a record of the index that Studio could not confirm (the user can do nothing).
- **202d**. A feed that is not a page, such as a playlist of a different person, can become a row.

Proposal, with no decision:

1. The Inbox shows no row for a record that the public file does not confirm. The fold holds only the declined links, with the name "Declined: N". This changes ADR 0356 item 8.
2. The core ignores a candidate whose feed is not a page (medium `publisher`), before the read of its file.
3. For the search of a fault, the unconfirmed records stay available in the server log or in a closed fold of Settings, not on the Inbox page.

Operator choice, 2026-12-22: proposals 1 to 3. The Inbox shows no row for a record that Studio cannot confirm, the fold holds only the declined links with the name "Declined: N", a feed that is not a page becomes no row, and the records go to the server log. This changes ADR 0356 item 8, which has the change in its text. Task 367 built it on 2026-12-22.

### Finding 203: Studio changes file names, and a kept name shows escapes in its address

Reported on 2026-12-22 by the operator, from testers. The testers say that Studio does not keep their file names. They do not want `%` escapes, and they prefer hyphens and underscores. The operator asked for an independent review. ChatGPT Astra made it against `8fef009`, and the main session examined the code of each fact below.

What the code does:

- An imported track file gets the name `NN-title.ext`. `slug_track_title` in `crates/core/src/media.rs` makes the letters lowercase and replaces each group of other characters with one hyphen. The title comes from the title tag of the audio file first, then from the file name. Thus `My_Song (Final Mix) #2.mp3` gives `01-my-song-final-mix-2.mp3` ([ADR 0342](../archive/adr/0342-the-feed-file-is-in-the-release-folder-and-an-imported-file-gets-a-short-name.md) item 8).
- `ImportPlace::file_name` applies the same function to the name that the person types in the field "Name" of the import sheet ([ADR 0352](../archive/adr/0352-studio-shows-a-missing-file-asks-before-an-address-change-and-the-files-sheet-changes-files.md) items 25 to 30). A typed `My_Song` gives `my-song`. The field has no way to keep an underscore, a capital letter or the source name.
- The suggestion for a feed file (`feedFileStart` in `crates/api/ui/addfeeds.js`) keeps only `a` to `z` and `0` to `9`. A title with only other letters, such as Japanese, gives an empty suggestion.
- **Add Files** and **Rename** in the Files sheet keep the name as it is (`hostNamedPath` in `crates/api/ui/hostcard.js`). An existing file of a host also keeps its name.
- `url_path` in `crates/core/src/web.rs` makes the public address of a kept name. It escapes each byte that is not a letter, a digit, `-`, `.`, `_` or `~`. Thus `My Song.mp3` gives `My%20Song.mp3`. This is correct by RFC 3986: the file on the host keeps the space, and only its address has the escape.

The faults for the user:

- **203a**. The field "Name" of the import sheet changes what the person types, and the person has no choice to keep the source name.
- **203b**. Two paths give two results for the same file: **Add Tracks** gives a short name, and **Add Files** keeps the name.
- **203c**. A summary line shows an address part with escapes where a name is sufficient. `addressName` in `crates/api/ui/editor.js` gives the lyrics summary `My%20Song.txt`.
- **203d**. The file names of a new release do not follow the style of the site. [ADR 0360](../archive/adr/0360-a-temporary-area-with-a-final-address-and-the-feeds-below-a-public-address.md) item 13 gives this rule for folders and feed files only, and task 366 is not built.

Defects that the review found in the same area, examined in code and not reproduced:

- **203e**. `public_url` in `crates/core/src/connector/nsite.rs` puts the path into the address with no escape. A name with a space, `#` or `?` gives a wrong address on an nsite.
- **203f**. `feed_file_name` in `crates/core/src/library.rs` and `public_file_name` in `crates/core/src/pipeline.rs` take the last part of an address as a file name and do not decode it. Inference: a feed at `My%20Album.xml` can become a library file with `%20` in its name, and a subsequent move can give `%2520`.
- **203g**. `uses` in `crates/core/src/host_files.rs` compares address text. Inference: a feed that names `Song(Live).mp3` does not match the address `Song%28Live%29.mp3` that Studio makes for the same file. Then the use mark and the guard of a delete can miss the file.

Not examined by the main session: the claims of the review about name length limits, Unicode forms and hidden names. The full review is not in the repository.

Proposal, with no decision:

1. Generated names keep the hyphen style, and each existing public address stays as it is.
2. The import sheet offers the choice "Keep the name of my file", and the field "Name" keeps what the person types when the name is safe.
3. The file names of a new release follow the style of the site, as item 13 of ADR 0360 does for folders.
4. A summary line shows the decoded name. An address field, Review and a copy keep the full address.
5. 203e to 203g get a correction each, with a test. They do not depend on the style choice.

Operator choice, 2026-12-22: option B with D of the review, which is proposals 1 to 5. Studio suggests a hyphen name, the person can keep the name of the file or type a name, and a list shows the plain name. The mockups of the import sheet come before the decision record. No code is built.

### Finding 204: the field list of a search field covers the sheet on a phone

Reported on 2026-12-22 by the operator, with two phone screenshots of the server (rc.43). The sheet "Add from Music Index" has the field "Or search Music Index by name" with the placeholder "Artist or release name". A tap on the empty field opens the field list. With the keyboard open, the list covers the sheet title, the field "Addresses" and its help text. Its rows are `artist:`, `title:`, `release:` and `kind:`, each with a summary and a quoted example such as `artist:"artist name"`. The operator finds the result too full.

What the code does:

- `useFieldList` in `crates/api/ui/pickers.js` opens the list at each tap on the field, also when the field is empty. The rows come from the route `/musicindex/fields` ([ADR 0151](../archive/adr/0151-the-search-fields-read-the-shared-query-text.md), [ADR 0154](../archive/adr/0154-the-search-fields-have-a-field-list.md), [ADR 0160](../archive/adr/0160-the-field-list-shows-the-placeholder-of-a-text-field.md)).
- The style `.field-list ul` in `crates/api/ui/styles.css` permits a height of 280 px. Each row has two or three lines at 390 px, because the summary and the example wrap.
- Seven places use the same list: the two search fields of the Add pages, the playlist search, the page search of a person, the sheet that finds one feed and the value picker.

The faults for the user:

- **204a**. The field asks for a name, and the list offers a query language before the person types one letter. A new artist on the Welcome page needs only the name.
- **204b**. On a phone with the keyboard open, the list covers most of the sheet, and the last row is cut.
- **204c**. Each row gives the same field three times: the label `artist:`, the summary "an artist name" and the example `artist:"artist name"`.

The owner of the open rule is shared: musicindex ADR 0118 R-QUERY-7 item 4 opens the list on a click in the field or a typed key, and [ADR 0154](../archive/adr/0154-the-search-fields-have-a-field-list.md) item 6 restates it. A change of that rule needs a record in `../musicindex`, through the orchestrator. Not examined: how the same list looks at phone width in musicindex.org and HitIt.

Proposal, with no decision:

1. The list does not open for an empty field. It opens after the person types a field name with `:`, or from a small button "Search fields" in the field.
2. At narrow width, each row is one line: the label and a short summary, with no example.
3. At narrow width, the list has a maximum of three rows of height and does not cover the title of its sheet.

Operator choice, 2026-12-22: the list stays closed on a tap. It opens only when the typed text can be a field name, with one line for each row that matches. This changes musicindex ADR 0118 R-QUERY-7 item 4 and needs a record in `../musicindex`, through the orchestrator.

Corrected on 2026-12-23. musicindex ADR 0118 R-QUERY-7 items 4 and 7 now give the rule, and [ADR 0154](../archive/adr/0154-the-search-fields-have-a-field-list.md) item 6 follows it. The focus, a click and a move of the cursor open no list, and an empty field has no list. Each row is one line. The correction applies to each of the six search fields that use `useFieldList`. In the sheet "Add from Music Index" at 390 px, the longest list is above the field and does not cover the title of the sheet.

### Finding 205: the found list of "Add from Music Index" has no way to select all rows

Reported on 2026-12-22 by the operator, with a phone screenshot of the server (rc.43). A search for the name of one artist in the sheet "Add from Music Index" gave more than seven releases below "Select the ones to add". Each row has a checkbox, and the person must tap each one.

What the code does:

- `FindFeeds` in `crates/api/ui/app.js` shows each hit of `/search` as one checkbox row. The list starts with no row selected, and it has no control for all rows.
- The subsequent list `FoundFeeds` starts with each feed selected that is not in the collection. It also has no control for all rows.
- The Files step of a delete has **Select All** and **Deselect All** (`selectAllLabel` in `crates/api/ui/feeddelete.js`), so Studio has the words and the pattern.
- The hint of the field "Addresses" says that an artist feed or a label feed brings all of its releases. The found list of a name search shows no mark for such a feed.

The faults for the user:

- **205a**. An artist who adds a full catalog taps one checkbox for each release.
- **205b**. The list has no count of its rows and no count of the selected rows before the button **Find Them** at the end of the sheet.

Proposal, with no decision:

1. The row of the heading "Select the ones to add" gets **Select All**, which changes to **Deselect All** when each row is selected. `FoundFeeds` gets the same control for each group.
2. The heading shows the count, for example "3 of 12 selected".

Operator answer, 2026-12-22: no choice of proposals 1 and 2. The operator asked what the person must select here, and for a design that tells the person what Studio looks for and that agrees with the subsequent screen.

What the flow does ([ADR 0020](../archive/adr/0020-first-run-asks-one-question.md) items 3 to 12):

- `search` in `crates/api/src/routes.rs` asks Music Index for rows of the type `feed` only, with a limit of 25. Thus the list has releases and no artist page or label page. `search_publishers` in `crates/core/src/musicindex.rs` exists for pages, and this sheet does not use it.
- **Find Them** sends the selected GUIDs to `/discover`. `links` in `crates/core/src/discover.rs` follows one level. A release with `podcast:publisher` brings its page and each release of that page. A page brings each of its releases.
- The subsequent list `FoundFeeds` shows each found feed below the host name of its address, with each feed selected at the start.

Thus the first list asks a question that the flow does not need. One selected release of an artist with a page brings the full catalog. The person cannot know this, so the person selects each release. The sheet then shows a second list with a different set and each row selected.

- **205c**. The heading "Select the ones to add" does not say that Studio looks for the artist or the label of the person, and that one release is sufficient.
- **205d**. Two lists follow each other with different rules: the first starts empty and has releases only, and the second starts full and has pages and releases.
- **205e**. An artist with more than 25 releases cannot see each release in the first list.

Proposal, with no decision and with mockups first:

1. The search gives a group "Artists and labels" first, from the page search. A row shows the name, the role and the number of releases, for example "Artist · 12 releases". One tap on a row brings the page with each release.
2. The releases with no page show below, in one group for each artist name. The heading of a group has **Select All**.
3. The heading says what Studio looks for: "Which of these is you?" for the first group and "Releases with no artist page" for the second.
4. The subsequent list stays the place of the full selection, as ADR 0020 item 11 gives.

Operator choice, 2026-12-22, after the drawings 205-1 and 205-2: proposals 1 to 4. The search shows the group "Which of these is you?" with page rows first, and the releases with no page below it in groups with **Select All**. The subsequent list keeps the full selection. This changes ADR 0020 items 3 to 12 and needs a record. Before the record, a test must show that the page search of Music Index finds a page by the name of its artist. No code is built.

Test of the page search, 2026-12-22, with two requests to `/v1/search` of the public Music Index for each name. The text "Sara Jade" gave one row of the type `publisher` with that title and 19 rows of the type `feed`. The text "Thunder Road Media" gave no row of the type `publisher` and one row of the type `feed`. Thus the page search finds a page when the title of the page has the typed name. It does not find a page with a different title, and it does not tell if such a page exists.

Thus the design also needs the page of a found release from its `podcast:publisher` link, as `links` in `crates/core/src/discover.rs` gives it. Not examined: whether the search answer of a release gives its page.

### Finding 206: at phone width, the page head fills the first screen, and the tab menu looks like a button

Reported on 2026-12-22, with a screenshot of an artist page on a phone (0.1.0-rc.43). The operator asks for a design of the full page head, not for a correction of one part.

What the screenshot shows, at a width of 390 px and a height of 655 px:

- The first release starts at about 620 px. Thus the first screen shows almost no content of the page.
- Above the first release, the page has these rows: two rows of the top bar, the line "Top level", six lines of the page head, the block "Feed check", the tab row, a row with only **Add** and the heading "Releases".
- The tabs are one select menu, between the button "‹ Catalog" and the menu button **⋯**. The select menu has the shape and the color of the two buttons. It shows only the name of the open tab, "Artist". The other four tabs (Payments, Credits, Files and Settings) do not show.

Parts:

- **206a, the block "Feed check".** On an artist or label page the block has one row, with a padding of 14 px and a row height of 44 px (`.release-checklist` in `crates/api/ui/styles.css`). On a release page the block has a heading and six rows at all times (ADR 0326 items 47 to 51 and 79). From the style values, that block is about 350 px high. The main session did not measure it in a screenshot.
- **206b, the tabs.** At 760 px or less, the tabs are a select menu (ADR 0305 item 50, ADR 0157 item 3, ADR 0197 items 1 to 4). ADR 0319 items 5 to 9 put the button "‹ Catalog" and the menu **⋯** in the same row. A person does not see that the control in the middle changes the page.
- **206c, the lines of the page head.** The place, the draft state, the address and the link to Music Index each have their own line.
- **206d, the row of Add.** The button **Add** has a row for itself, between the tab row and the heading of the list.

Measured by the main session on 2026-12-22, at 390 px by 655 px, in a screenshot of `1fe1e68` with the walk data:

| Page | Part | Height | The content starts at |
| --- | --- | --- | --- |
| Artist | Top bar, two rows | 106 px | |
| Artist | Path, name, place, draft state and address | 201 px | |
| Artist | Block "Feed check" with its space | 90 px | |
| Artist | Tab row | 56 px | |
| Artist | Row of **Add** and the heading "Releases" | 122 px | 575 px (the first release) |
| Release | Block "This release needs N things", six rows | 362 px | 715 px (the field "Title") |

Three controls of the narrow artist page open the root page: the mark and the title of the bar (musicindex ADR 0080 R-TITLE-1 and R-TITLE-2) and the button "‹ Catalog".

Operator choice, 2026-12-22, from drawings (the page "Studio mockups for finding 206"). Each part applies at the narrow width only. The wide window, the sheet of the feed check and the words do not change.

- **The page head (drawing A).** The head is one block, and the top bar keeps two rows.
  - The block has the picture, one small line with the type and the place of the page, the name, and one line with the draft state.
  - The menu **⋯** is beside the name. The address is the menu item "Copy the Feed Address". The tab **Settings** did not show the address before the build, so task 368 adds the row "Feed address" to its fold "Feed facts".
  - The narrow page has no button "‹ Catalog", because the mark and the title of the bar open the same page.
  - **Add** is on the heading row of its list.
- **The tabs (drawing T1).** One row of tabs that moves sideways, in the form of musicindex ADR 0149 R-PODSEARCH-1 items 7 and 8. Each tab has the width of its label. The row moves the selected tab into view, and an edge fade shows a tab out of view. The narrow page has no select menu for the tabs.
- **The row "Feed check" (drawing F1).** One line of the target height with the count. The full line is the button, and it opens the same sheet. With no finding, the line shows "✓ Feed check" in the muted color.
- **The list of a release page (drawing C1).** One line, for example "This release needs 3 things". The line opens the six rows of today in place, with their buttons.

From the block heights of the drawings, the first release of the artist page then starts at 334 px and the first field of a release page at 326 px. These are not measured in the app.

Open before the build:

- The tabs are a segmented control (ADR 0157). musicindex ADR 0051 R-SEG-1 items 4, 5 and 8 give one width for each segment and a maximum of 5 segments on a phone, and a release page has 6 tabs. musicindex ADR 0149 and ADR 0151 replace these items only for the phone search scopes and for the Library segments. musicindex ADR 0051 R-SEG-1 item 9 (musicindex `a5e3e3c`) now permits one row that scrolls sideways for the page tabs of a Studio feed page. It replaces items 4, 5 and 8 for these tabs only, and R-SELECT-1 item 6 does not apply to them.
- The build task changes the text of these items in place, in the commit of its code: ADR 0305 item 50, ADR 0157 item 3, ADR 0197 items 1 to 4, ADR 0319 items 5 to 9 and ADR 0326 items 47, 69 and 79. It also changes ADR 0345 items 66, 68 and 77 and ADR 0220 item 1.

Status: built in [task 368](../tasks/studio-v1-task-368-the-page-head-at-phone-width.md). The task file gives the choices of the main session, which the operator can change.

Measured by the main session on 2026-12-22 at 390 px by 655 px, in Chromium with the walk data:

| Page | Before | After |
| --- | --- | --- |
| Artist: the first release starts at | 575 px | 377 px |
| Release: the first field starts at | 715 px | 333 px |

The drawings gave 334 px for the artist page. The heading row with **Add** has the target height of 44 px, and the drawing gave it less.

Seen in the walk of task 368 and not corrected:

- **206e, the track page.** The head of the feed, the line of the list and the head of the track are above the tabs of a track. The buttons for the track before and the track after have their own row. The first field starts near 570 px.
- In the open list of a release at 390 px, the label of **Add a Recipient** has two lines.
- On a release page at 390 px, the bar text "No edits in Studio" has two lines.

Corrected with task 368, in each menu of Studio:

- A menu that opened from a small button had the width of its longest word, so an item such as "Move to the Bottom" had two lines. Each menu now has the width of its longest item.
- Each item of a menu was in a list item with no role, which a screen reader reads as a fault of the menu. The list item now has the role `none`.

Not checked by the agent: the row of tabs with a real touch. Also not checked: the menu item "Open on musicindex.org" in the desktop app and on an iPhone.

### Finding 207: Review shows a missing file only for the feed of the page

Found on 2026-12-22 by the independent review of task 364, and confirmed in the code by the main session. The defect existed before task 364.

Review shows the Warning of ADR 0352 item 6 from the list `missing_files` of the feed that the page shows (`crates/api/ui/editor.js`, the rows of `missingFileRows`). The answer of `GET /api/v1/feeds/{id}/diff` has the same list for each linked feed that Review also writes. The rows of the linked feeds show the index warning and the changes, but they do not show that list. Thus a picture that an artist page or a label page names, and that its file host does not have, gets no Warning when the write starts from a release.

Not examined: Review of a change set.

Opinion of the main session: correct it. A row of a linked feed shows the same Warning below its changes, with no new design. This is a defect correction with a Node test, and it needs no decision record.

### Finding 208: the fold of the other pages of a person shows with no row and gives its count two times

Found on 2026-12-22 by the main session, in the search for other folds after task 367. The defect existed before task 367. No screenshot confirms it: it comes from the code.

The sheet "Link to Their Artist or Label Page" of a person has the fold "Other pages in your collection (N)" ([ADR 0294](../archive/adr/0294-the-profile-rows-the-page-link-the-role-menu-the-key-search-and-the-correction-sheet-of-a-person.md) item 6). `crates/api/ui/peoplepages.js` shows the fold also when N is 0. The title has the count in parentheses, and the fold component `PickFold` adds the same count at the right edge of the line.

Opinion of the main session: correct it. The fold does not show with no row, and the title gives the count one time. This is a defect correction with a Node test and a walk of the sheet, and it needs no decision record.

### Finding 209: the headings of the sheets use two styles of capital letters

Found on 2026-12-22 by the independent review of task 365, and counted in the code by the main session. The defect existed before task 365.

The UI files have 93 fixed headings of a sheet or a section (`h2`). Most use sentence case, for example "Set a new passphrase" and "Earlier versions". These 14 use title case: "Add a Credit", "Add a Person", "Add a Support Link", "Changed Feeds", "Change Library Folder", "Change the Nickname", "Copy from a Feed on Music Index", "Delete the Feed", "Delete the Folders", "From Music Index", "Move Studio", "Switch Collection", "Unlock Studio" and "Update from Linked Pages". Headings that code makes from a value were not counted.

musicindex ADR 0085 R-CASE-1 gives title case to a window title and sentence case to a heading. It does not say which of the two a sheet heading is. The sheet of task 365 uses sentence case, as most sheets do.

Opinion of the main session: a sheet heading is a heading, so each of the 14 gets sentence case. This needs one line in musicindex ADR 0085, because the three apps share the rule. Then a Node test of the UI strings can hold it.

### Finding 210: "Upload it yourself" on the desktop leaves the feeds read-only when the folder has no feed file

Found on 2026-12-22 by the main session, in a walk of task 366 part b. The behavior is a technical choice of ADR 0360 item 11, and the missing step is the finding.

On the desktop, "Upload it yourself" with kept names is a folder file host. Studio links a feed to it only when the folder has the feed file with the GUID of the feed. A person who adds an empty folder with the public address of the site sees "3 feeds stay read-only. Studio did not find them in this folder." (`crates/api/ui/addfeeds.js`). The page gives no step. The same person on a server gets the link, because the kind `manual` needs no file.

Opinion of the main session: this needs a choice of the operator. One option gives the step "Download the feed files from your site into this folder, then select Find the Feeds." A second option lets Studio read each feed from its public address into the folder after a question. The second option changes ADR 0360 item 11.

### Finding 211: each menu of Studio fails three checks of axe, and the baseline list holds only some of the menus

Found on 2026-12-22 by the main session, in a walk of task 366 part b with the menu of a file host card open. The defect existed before task 366.

`crates/api/ui/menu.js` puts each `menuitem` button in an `li` with no role. Thus axe reports `aria-required-children` on the list, `aria-required-parent` on each button and `listitem` on each `li`. `tools/ui-baseline.json` has 7 entries for this cause, each for one place of a menu. The card menu of a file host and a destructive menu item are not in the list, because no walk case of the baseline opened them. A walk case that opens such a menu fails the gate of musicindex ADR 0148 R-UICHECK-4.

Opinion of the main session: correct it in `menu.js`. Each `li` gets `role="none"`, and the 7 entries leave the baseline list in the same commit. This is a defect correction with a walk of three menus, and it needs no decision record.

Status: corrected in [task 368](../tasks/studio-v1-task-368-the-page-head-at-phone-width.md). Each `li` of a menu item has `role="none"`, and the 7 entries are not in the baseline list. No walk case of that task found one of them.

### Finding 212: the File hosts page counts "feeds" where the other texts count releases and pages

Found on 2026-12-22 by the main session, in the search for the same defect after task 366 part b. The texts existed before task 366.

The notice of ADR 0360 item 14 counts "2 releases and 1 page". These texts of the same page count feeds: "3 feeds stay read-only. Studio did not find them in this folder." (`addfeeds.js`), the row "Feeds" of a card with "3 feeds" (`app.js`), and "1 feed gets a new address." in the edit form of a card (`app.js`). [ADR 0274](../archive/adr/0274-a-text-names-a-music-feed-a-release.md) names a music feed "release". One more point from the review of task 366: `kindsText` counts a feed with an unknown medium as a page.

Opinion of the main session: correct the three texts with `kindsText`. ADR 0274 owns the word, so this needs no decision record. The count of an unknown medium needs a word from the operator, for example "1 feed".

### Finding 213: **Try Again** of a form repeats the first request after the person changed a field

Found on 2026-12-22 by the independent review of task 366 part b, and confirmed in the code by the main session. The defect existed before task 366.

The error notice of a form has **Try Again**. It runs the request of the failed submit again, with the values of that time. A person who corrects a field and then selects **Try Again** sends the old values. The form of a new file host shows this, and each form that uses the same action helper has the same behavior.

Opinion of the main session: correct it. **Try Again** of a form submits the form with its current values. This is a defect correction with a Node test, and it needs no decision record.

### Finding 214: the Review sheet closes when the window width crosses the narrow breakpoint

Found by the main session in a walk of task 365. The defect existed before that task. It was not examined in the code.

With the Review sheet open, a change of the window width across the narrow breakpoint closes the sheet. On a phone, a turn of the device can have the same result. No edit is lost, because the draft keeps each edit.

Opinion of the main session: examine the cause first. If the two layouts mount the sheet in different places, one mount point corrects it.

### Finding 215: the Files sheet names a feed for a different file at the path of that feed

Found on 2026-12-22 by the main session, in a walk of task 366 part b. It applies only to a file of ADR 0360 item 11: a different file at the path of a linked feed, before the first write.

The column "Used by" of the Files sheet shows the name of the feed for that file. The delete confirm gives no warning, and the delete is permitted (task 366 part b). A rename of the file is refused with the text "This folder holds the feed file of {name}. Use Move This Release… on the release page to move it." That text is wrong for this file.

Opinion of the main session: low priority. The column can say "At the path of {name}", and the rename can be permitted as the delete is.

### Finding 216: the list of collections fails when the database of a collection is locked

Found on 2026-12-22 by the main session, in the full sheet walk of task 368. The defect existed before that task. That task has no server code.

`GET /api/v1/collections` reads the count of the feeds of each collection through a second SQLite connection (`Collections::feed_count` in `crates/core/src/collections.rs`). When the shell writes to that database for more than the wait time of the connection, SQLite answers "database is locked", and the route answers with the status 500. The UI ignores this error. Thus the tab **Data** of Studio Settings shows no collection, no **Actions** menu and no **New Collection…** until the next read.

The walk case `collections` showed it in each of three runs, on a computer with a high load. A probe that reloads the page and reads the list gave the error text. Inference, not measured: the start of a page makes many small writes. They keep the lock for longer than the default wait time of rusqlite (5 seconds).

Opinion of the main session: correct it in the server code, with a test. A count that the route cannot read must not stop the list. This is a defect correction, and it needs no decision record.

Status: corrected on 2026-12-22 with a test, in the server code and in the list. The count waits a maximum of 250 ms. A collection whose count Studio cannot read stays in the list with no count.

### Finding 217: the head of a read-only page is cut off at the right edge at 761 px

Found on 2026-12-22 by the main session, in the page walk of the audit corrections. The page is "Into The Doerfel-Verse", a podcast that Studio cannot write. The defect existed before that work.

At 761 px, the head cuts off the end of the title, the address, the hint and the button **Read Again**. The grid of the head (`.hero` in `crates/api/ui/styles.css`) has the columns `auto 1fr`. The second column becomes as wide as the address, so the head is wider than the page. The head also has `overflow: hidden`, and the fit check does not examine a box that clips its content. Thus the page walk gives no finding.

Corrected on 2026-12-22. The text column is `minmax(0, 1fr)`, and a long word breaks at the edge. The text of a link row has the same column, because a long name of an account file had the same defect. The fit check of musicindex-lib now examines the right edge of a box that clips its content. It found this cut and no other cut on the pages.

### Finding 218: "at" stands before a date in seven texts

Found on 2026-12-22 by the main session, in the walk of the Inbox. The defect existed before the audit corrections.

An Inbox row says "Studio read it at Dec 22, 2026, 8:09 PM." English uses "on" before a date and "at" before a time. Seven texts have the same form:

- one in `inboxpage.js`
- one in `outsidecheck.js`, for a moved feed
- five in `announce.js`, for the announcements

The text of the Inbox comes from ADR 0334, which has "at {time}". ADR 0357 has the same words in its proof line.

Opinion of the main session: write "on" when the text starts with a date, and correct the words of the two records in the same change.

### Finding 219: the field list differs from two rules of musicindex ADR 0118

Found on 2026-12-22 by an independent review of the citations, and examined by the main session. The table gives the two sides at that time.

| Point | musicindex ADR 0118 | Studio |
| --- | --- | --- |
| After `release:` | R-QUERY-7 item 2: the list shows release titles from `/v1/feeds/by-name?from=`. | [ADR 0154](../archive/adr/0154-the-search-fields-have-a-field-list.md) item 4: `release:` gets no name rows. |
| A click on a text field row | R-QUERY-11 item 3: the click puts the field and the placeholder into the search field and selects the placeholder. | [ADR 0160](../archive/adr/0160-the-field-list-shows-the-placeholder-of-a-text-field.md) items 3 and 4: the click puts in only the token. |

musicindex ADR 0118 replaced musicindex ADR 0052 and ADR 0058 after the date of the two Studio records.

Corrected on 2026-12-22. Studio follows the shared rule in the two points, and ADR 0154 item 4 and ADR 0160 items 3 and 4 give the behavior. After `release:`, the list shows release titles of Music Index. A row of a text field puts the quoted placeholder into the text and selects it, and no search runs. The list keeps its last rows until the next answer, so it does not flicker on a slow connection.

### Finding 220: a selected credit adds its Nostr key also when the key is not selected

Found on 2026-12-22 by an independent review, and examined by the main session. The defect existed before that work.

The sheet "Check: {name}" shows each Nostr key as its own row. A key whose profile has a different name starts not selected, with the text "Check this key." (ADR 0332 item 41). But [ADR 0332](../adr/0332-people.md) item 30 puts each key of a selected credit into the key list of the person. Thus **Add 1 Item** adds a key that the user did not select.

Example: a credit "Ann" has the key of Bob. The user leaves the key not selected and adds the credit. The person Ann then has the key of Bob.

Opinion of the main session: the check box of the key decides. The core adds only the selected keys, and the credit adds its name. This changes item 30.

### Finding 221: the search of People does not find a nickname

Found on 2026-12-22 by an independent review, and examined by the main session. The defect existed before that work.

The People list shows the nickname of a person as the name of the row. The search field reads only the full name, the main address of each wallet and the Nostr keys. Thus a search for the shown nickname finds nothing. The search also does not read the other addresses of a wallet, such as the Lightning address of a wallet with a node key.

Opinion of the main session: correct it. The search reads each name and each address that the row can show. This is a defect correction, and it needs no decision record.

### Finding 222: two links of the sheet "Add from a File Host Folder" have a low contrast

Found on 2026-12-23 in a page walk. The defect existed before that work.

In the dark theme, the links "‹ Form" and "The File Is Not in the List" have the contrast 4.36:1. WCAG AA needs 4.5:1 for this text size. The two links are in the sheet that opens from **New release** and **Add from a File Host Folder**. The baseline list of the UI checks does not have them.

Opinion of the main session: correct it. The links use the link color that has a sufficient contrast on the background of a sheet. The same check then examines each other link on a sheet.

Corrected on 2026-12-23. Each text in the accent color uses `--accent-on-tint`. The texts are the text links, the add rows, the collection row, the "more" control of Review and the state of a write. On a sheet, the lowest contrast is now 5.06:1 in the dark theme and 5.29:1 in the light theme. The two baseline entries for the add rows are removed, and a Node test finds a new text rule with the color `--accent`.

### Finding 223: Studio reads an incorrect answer of Music Index as a feed that is not there

Found on 2026-12-23 by an independent review, and examined by the main session. The defect existed before that work.

When Music Index answers with the status 200 and a body that is not JSON, `feed_presence` in `crates/core/src/musicindex.rs` gives "absent". A sign-in page of a hotel network can give such an answer. The answer has three incorrect results:

- Studio permits the delete of the hosted feed file, although Music Index can still hold the feed. `ensure_index_removed` in `crates/core/src/feed_retire.rs` is the guard of that delete.
- The steps after a retirement say that Music Index removed the feed.
- The header of the feed page says "Not in the index yet".

Opinion of the main session: correct it. The answer is then a failed read, and Studio makes no statement about the feed and refuses the delete. This is a defect correction, and it needs no decision record.

Corrected on 2026-12-23. Studio reads "absent" only from a 404 with the JSON error of Music Index. A record counts only when it has a web address. Each other answer is a failed read, and Studio refuses the delete. The other reads of a feed, a track, a feed address and the waiting links use the same check. After a failed request, the sheet "Delete the Feed" drops its old file list and keeps its button off.

### Finding 224: a tinted button on a row below the pointer has a low contrast

Found on 2026-12-23 by an independent review of finding 222. The main session calculated the values from the tokens. The defect existed before that work.

The label of a tinted button or a tag has less than 4.5:1 when its background is not a plain surface. WCAG AA needs 4.5:1 for this text size. The table gives the lowest value of each case on the rows of a sheet:

| Case | Dark | Light | Example |
| --- | --- | --- | --- |
| A tag on a row below the pointer | 4.17:1 | 4.48:1 | The tag of a value that is already there |
| A button in a row, during a press | 4.03:1 | 4.29:1 | **Add** in the sheet that finds tracks |
| A button or a tag on an accent tint | 3.79:1 | 3.97:1 | **Select a File** during a file drag, and the tag on a selected row |

The label color and the tint are shared tokens. musicindex ADR 0131 R-ACT-14 gives the contrast only on the four plain surfaces.

Opinion of the main session: the cause is in the shared rule, thus a correction in Studio only is not correct. A tint plate below the button, as in a page header, is one solution. The orchestrator gets this finding.

Corrected on 2026-12-23. The operator selected the plate below the button, and musicindex ADR 0131 R-ACT-14 items 4 to 6 give the rule. A tinted button or tag on a row or in a drop area has an opaque plate in the color of the surface of the row. The plate has the color of the surface, so nothing changes on a row at rest. Finding 226 gives the plate of a changed row at rest. A Node test examines the plate, each type of row and each surface. The lowest contrast of the accent label is 4.61:1 in the dark theme and 4.88:1 in the light theme.

Operator choice (made by the main session, open for a reversal): a destructive button has the same plate, because it had the same fault. Its label had 4.00:1 to 4.37:1 on a highlighted row at rest, and it now has 4.64:1 or more. In a page header with a glow, it has the plate of an accent button.

On a selected row and in a drop area during a drag, the fill and the tint of the button are the same color. Thus the button or the tag has no visible shape there, and only its text shows. This is a result of the shared rule, and visual check 4 of musicindex ADR 0131 examines it.

### Finding 225: four older defects of the field list

Found on 2026-12-23 by an independent review of finding 204, and examined in the code by the main session. The four defects existed before that work, and each search field with a field list has them.

1. The error message of the list is a paragraph and not a list box. The field says that its list box is open, and its `aria-controls` names an element that is not there. musicindex ADR 0118 R-QUERY-7 item 5 asks for a list box with options.
2. After `host:`, the list shows no host names. R-QUERY-7 item 2 asks for them when the node gives the capability `host_list`.
3. On a touch device, a row can be one line of 44 px, and the list has a maximum height of 280 px. With more than six rows, Up or Down can select a row that is not in view. The list does not scroll to it.
4. The list keeps its rows until the next answer. When the person types a letter and selects an old row before the answer comes, Enter does nothing if the new answer does not have that row. The search does not run.

Opinion of the main session: correct items 1 and 3 together, because each is a small change in `useFieldList`. Item 2 is a new function and needs a task. Item 4 needs keys within a fraction of a second, so it has the lowest priority. No code is built.

Items 1 and 3 are corrected on 2026-12-23. The error message is now an option of the one list box, which a person cannot select. The field names the list box only while the list shows. The list scrolls to the selected row.

Item 4 is corrected on 2026-12-25. A selection is only valid for the text that made its rows. After the text changes, no row is selected, and Enter runs the search.

Item 2 is corrected on 2026-12-25. After `host:`, the list shows the hosts of Music Index that start with the typed text ([ADR 0374](../adr/0374-interface-components.md) item 44). An error in the field at the cursor now stops the request for names. The Add sheets with a search of Music Index in an artist, label or publisher page now have the field list too. The sheet **Add release** of an artist page searches only the collection, so it has no field list. The changed sheets open at full height, and their search field stays at the top (ADR 0374 item 49).

Four older defects are corrected in the same change. The search for a page now shows its error or its note when the field list is closed. It also shows the empty message of ADR 0374 item 50. The notice of a field error now gives the cause, and it no longer says to restart Studio. The selected example of a new field, such as "host name", no longer gives an error.

Operator choice (made by the main session, open for a reversal): an error in a different field does not stop the request for names. If a request for names fails, the list shows no names and no error.

### Finding 226: a tinted button has a low contrast in a notice, on a changed row and during a press

Found on 2026-12-23 during the work on finding 224 and its independent review. The main session calculated the values from the tokens. The defects existed before that work.

The text needs 4.5:1. musicindex ADR 0131 R-ACT-14 item 4 gives a tint plate only to a highlighted row. The first six cases have no plate. The plate alone is not sufficient for the last case. The table gives the lowest value of each case:

| Case | Label | Dark | Light |
| --- | --- | --- | --- |
| A notice on a page, a card or a sheet, but not in a group of a sheet. It has a soft fill at all times | Accent, during a press | 4.47:1 | More than 4.5:1 |
| The same notice | Red | 4.49:1 | 4.37:1 |
| A changed row at rest on a page, such as a new website of a person | Accent | 4.25:1 | More than 4.5:1 |
| A changed row at rest on a page | Red | 4.19:1 | 4.67:1 |
| A changed row at rest in a sheet | Accent | 3.81:1 | 4.56:1 |
| A changed row at rest in a sheet | Red | 3.71:1 | 4.23:1 |
| A destructive button in a sheet during a press. A filter makes the full button darker | Red | 4.19:1 | 4.54:1 |

Opinion of the main session: the plate is also correct for a notice. For a changed row, the plate can have the color of the changed tint over the surface. A press of a destructive button can change its tint, as a press of an accent button does. The shared rule must name the three cases, so the orchestrator gets this finding.

Corrected on 2026-12-23. The orchestrator made the choice, and the operator can reverse it. The term "highlighted row" of musicindex ADR 0131 now includes a notice with a fill and a changed row, also at rest. Thus their tinted buttons and tags have a plate in the plain color of the surface. At rest, the row keeps its teal tint and its edge around the button. Finding 228 gives the row below the pointer.

Operator choice (made by the orchestrator, open for a reversal): a destructive button changes only the alpha of its red tint below the pointer and during a press ([ADR 0037](../archive/adr/0037-button-roles.md) item 3). The two filters are gone. In the dark theme, the alpha is .10 at rest, .08 below the pointer and .07 during a press. In the light theme, it is .06, .07 and .08.

The main session measured the three states in the two themes. It used a page, a card, a sheet and a group of a sheet. The lowest ratio is 4.61:1. It is the accent label during a press in the dark theme, and the red label during a press in the light theme. A Node test examines the plates, the tints and the ratios.

### Finding 227: two small older defects

Found on 2026-12-23 during the walk and the review of finding 224. The defects existed before that work.

1. In a window of 390 px, the label "This Computer" in the sheet "Choose an image" goes past the right edge of its segment.
2. A changed field gives its teal tint to each link row inside it. When the picker of the field opens, its sheet is inside the field, so each row of the picker has the tint. An example is the Nostr key of a feed. The review found this in the code.

Item 2 is corrected on 2026-12-23, together with finding 226. The teal tint does not go into a sheet that is inside a changed field. The main session examined the Nostr key of a feed in the two themes. A Node test examines each selector of the tint.

Item 1 is corrected on 2026-12-25. The segments of the file pickers have no side padding below 760 px, so each label shows in full.

### Finding 228: a changed value loses its teal tint below the pointer and with the focus

Found on 2026-12-23 by the independent review of finding 226, and examined in the code by the main session. The defects existed before that work. The main session did not examine them on a screen.

musicindex ADR 0105 R-CHANGED-2 item 1 gives a changed field a teal fill, and it gives no exception for a state.

1. Below the pointer, a changed row gets the usual hover fill, or no fill when the row is not a button. An example is a new website of a person. The edge stays.
2. With the focus, a changed text field gets the usual focus fill. The edge stays or the focus ring covers it.
3. The bar at the top of a page has a part transparent fill with a blur. **Discard** in the bar has no plate, so the content below the bar can change the contrast of its label. No rule asks for a plate there, and the main session did not measure it.

Opinion of the main session: correct items 1 and 2 with a hover fill and a focus fill above the teal tint. The shared rule must give the look of the two states, so the orchestrator gets this finding. For item 3, measure first. No code is built.

### Finding 229: the open points of the closed task files

On 2026-12-23, the main session deleted the files of the closed tasks. Each line below is an open point of one of these files. The number is the number of the task, and Git keeps the file. The main session examined only the lines with "(in the code)" again. For each other line, examine the current behavior before a correction.

Defects and limits:

- 086: a write under a show grant does not examine the expiry of a temporary area. Corrected on 2026-12-24.
- 086: the address check accepts an address that starts with `pending:`. Two file hosts with no public address can give the same placeholder address, so the player can select an incorrect file.
- 145: no test proves the correction for **Keep This File Host**. Corrected on 2026-12-24.
- 147: a feed of an open change set has no page stop, also when the change set did not change that feed (in the code). Corrected on 2026-12-24.
- 153: after **Read Again**, the recipient rows open and close for some seconds with no input. Closed on 2026-12-24. A browser walk with a slow answer recorded no open or close of a row.
- 155: after a write from Review, the page sends two check requests at the same time. Corrected on 2026-12-24.
- 197: when the app stops during the undo notice of a delete, the undo record stays in the collection.
- 199: on a phone, a long error text in the footer of Review leaves less space for the body. Corrected on 2026-12-24 (ADR 0375 item 47).
- 209: at 390 px, the spinner of a check does not show after a tap on a row. Corrected on 2026-12-24.
- 211: **Check Again** on the tab **Settings** of a deleted release shows no result. Closed on 2026-12-24. After the deletion, the tab does not show **Check Again**.
- 217: a release with no title on Music Index shows only its GUID in the search sheet. The sheet title stays "New release" in the folder flow and in the MSP flow. Corrected on 2026-12-24.
- 220: at 390 px, the release rows of the left panel do not show their two lines. The two lines are the different artist name and the warning that the page does not list the release. Open: on 2026-12-24, the release rows of the artist page showed the two lines. The lines in the left panel need a decision for ADR 0383.
- 224: the route that moves a release to its pages writes each link separately, with no transaction for the group. The route is removed on 2026-12-24.
- 230: **Discard** of a move of pages finds its target page by its title. It can open an incorrect page when two pages have the same title (in the code). Corrected on 2026-12-24: when more than one page has the title, Studio opens the Overview.
- 231: after the match of a folder with 5000 files, the page loaded its data for more than 15 seconds. Measured on 2026-12-24: the match took 33.5 seconds and the reload took 15 milliseconds. The long match stays open.
- 235: an address with no short address finding shows its model path in Review (in the code). The write is possible while the findings load. Closed on 2026-12-24. The current code gives a label to the address, and **Write** waits for the checks.
- 251 and 252: the two old move routes of a page and of a release stay in the API. Remove them, with their tests, when no caller uses them. The two routes are removed on 2026-12-24.
- 268: these fields have no changed mark: Artist, Label, Publisher, "Hide from apps", the OP3 switch, the payments of a track and Kind. The marks are corrected on 2026-12-24. **Kind** saves at once and is not in the draft, so it has no mark. Open: a moved credit shows as a new entry and a removed entry.
- 279: the addresses of recommended feeds break in a word. Corrected on 2026-12-24.
- 305: Review does not show a release that goes from one page to a different page with the same title. It compares the names of the pages (in the code). Closed on 2026-12-24. The current code compares the GUIDs.
- 343: the two corrections of its second review have no test. The two tests exist from 2026-12-24.
- 350: the start name of a WAV or FLAC file in the preview can be different from its name after the import. Corrected on 2026-12-24.
- 351: the file fields of a podcast episode have no file picker, and their findings have no **Choose a File…**.
- 353: after **Keep It There**, a second change of the address gives no **Move the File**. Corrected on 2026-12-24. The walk found that **Undo** was off after **Move the File**. Corrected on 2026-12-25. The undo history stays after a file move (ADR 0375 item 9). The review found three rare cases that stay open (in the code). An undo can lose an earlier planned copy when the address changes again before the undo. A file move has no undo step when a different window changes the move link at the same moment. **Keep It There** after two moves can remove an older hold.
- 354a: Studio does not stop a draft save during the deletion requests of a file. A folder move that fails after some deletions gives only the error.

Findings of the same walks, corrected on 2026-12-24:

- A hosted release with no file at its path showed "Studio could not save the draft." It now shows "Studio could not open the release file." with **Try Again**.
- The merge in Review showed raw data for a page link, a recipient and an Atom link. It now shows words, and the two sides of a conflict never read the same.
- The sheet "Upload it yourself" showed "0 of 0" while it loaded, and **Check Addresses** touched the edge of its group.
- The rows of some groups in a sheet had a double indent, and the "Upload" rows had two divider lines.

Choices that are open for the operator. Studio uses the recommended option now:

- 148: the track count in the release list and its position.
- 150: the release row of the outline shows each state mark.
- 151: the text of an added live item in Review.
- 152: a change of a block tag that does not change the switch "Hide from apps" keeps its own row in Review.
- 157: a keyboard shortcut for the narrow shell. The [research note](../research/2026-11-15-keyboard-shortcut-for-the-narrow-shell.md) gives the options.
- 279: the source line of the picture of a new person, the head and the checklist of a deleted feed, and the page after the discard of a Catalog change set.
- 316: a browser signer (NIP-07) as a sender of the request to confirm a link.
- 332: the layout of the sign-up page.
- ADR 0327 item 54: **Write** on the page of a change set also writes a feed whose row the user did not open. The page shows each feed and its state, but the diff of a closed row does not show. The recommended option is no change.

### Finding 230: the code and the consolidated decisions do not agree in each location

On 2026-12-23, the consolidation of the decision records compared each live rule with the code. A second model then examined each difference in the code. Each line gives the ADR item, the location and the effect. The main session examined only the lines with "(in the code)" again, and it did not examine a line on a screen. For each other line, examine the current behavior before a correction.

Examine these entries first:

1. ADR 0367 item 25: a changed text field loses the comments and the extension elements in it. `set_model_text` in `crates/core/src/feed/sync.rs` calls `set_text`, and `set_text` replaces all children. Corrected on 2026-12-24.
2. ADR 0380 items 12 and 13: the draft route accepts a removed episode. The UI does not offer this change, so a different client is necessary for the defect. Corrected on 2026-12-24.
3. ADR 0377 item 46: a payment change can use an old answer of the LNURL lookup. Corrected on 2026-12-24.
4. ADR 0382 items 36, 38 and 39: the move check does not ask Music Index who has the address. Corrected on 2026-12-24.
5. ADR 0377 item 10: a split change can leave a total below 100 when each other split is zero. Decided on 2026-12-24: the code stays, and the item says so.
6. ADR 0368 items 11 and 12: Studio can refuse to record an upload by hand with a changed GUID, after the file is public. Corrected on 2026-12-24.
7. ADR 0383 items 97 and 153: Review omits a move between two pages with the same name. Corrected on 2026-12-24.
8. ADR 0370 item 22: **Take the New File** can read a different file from the public file of the warning. Corrected on 2026-12-24.
9. ADR 0378 item 5: a new credit can get an incorrect Nostr key when a different field of the hosted feed has the same text. Corrected on 2026-12-24.
10. ADR 0369 items 38 and 43: Review does not examine the addresses and the People values of the linked drafts. Corrected on 2026-12-24.

The code does not follow the rule:

- ADR 0362 item 18, `crates/api/ui/app.js:908,917`: The meter shows a score and a warning, so the user misses the suggestions from zxcvbn. Corrected on 2026-12-24.
- ADR 0362 item 24, `crates/api/ui/app.js:970`: The one-time display has no copy button, so the user must reveal the recovery key to copy it. Corrected on 2026-12-24.
- ADR 0362 item 27, `crates/server/src/config.rs:253`: A higher initial timeout raises the maximum, so an idle vault can stay open beyond the specified limit. (in the code) Corrected on 2026-12-24. The server refuses these arguments at its start.
- ADR 0362 item 42, `crates/api/src/workspace.rs:1226`: After a timed lock, device unlock leaves the unlock time unset, so Studio can refuse a passphrase change. (in the code) Closed on 2026-12-24 with no code change. The archived ADR 0235 item 11 and the user guide say that the keyring unlock is not a recent unlock. The text of item 42 was incorrect, and it now agrees with them.
- ADR 0362 item 50, `crates/api/ui/confirms.js:9`: The vault replacement warning covers host keys but omits the need to reconnect apps with grants. Corrected on 2026-12-24.
- ADR 0363 item 25, `crates/api/ui/app.js:6624`: The signer page omits the five-minute limit, so the user cannot tell when the wait ends. Corrected on 2026-12-24.
- ADR 0363 item 50, `crates/server/src/auth.rs:519`, `crates/server/src/session.rs:396`: Sign-out leaves the vault open for a different active session of the same account. Closed on 2026-12-24 with no code change. Operator choice (made by the main session, open for a reversal): the vault locks at the sign-out of the last session, as the user guide and a test give. The text of item 50 now says so.
- ADR 0363 item 57, `crates/server/src/auth.rs:2379`: Passkey failures use a separate account counter, so the combined sign-in limit can exceed the stated maximum. Corrected on 2026-12-24.
- ADR 0363 item 76, `crates/api/src/workspace.rs:2685`: Startup resumes only queued downloads, so the user must restart failed downloads. Corrected on 2026-12-24.
- ADR 0364 item 14, `crates/server/src/apps.rs:136`: The server reads the pairing code before the body hash check, so a malformed request can give a code error. Corrected on 2026-12-24.
- ADR 0364 item 29, `crates/api/src/routes.rs:13042,13135`: Some invalid requests fail before Studio records the refusal, so the grant history can omit failed changes. Corrected on 2026-12-24.
- ADR 0364 item 39, `crates/core/src/pipeline.rs:7377`: Studio counts pending shows that the user created, so an app can reach its limit before it creates 20 shows. Corrected on 2026-12-24.
- ADR 0364 item 41, `crates/api/src/routes.rs:13029`, `crates/api/src/workspace.rs:2315`: A host without secrets accepts a signed write without a grant key, while a host with secrets refuses it. Corrected on 2026-12-24.
- ADR 0364 item 55, `crates/app-client/src/client.rs:442`: The client reports a clock correction only through an optional callback, so the app can miss the warning. Decided on 2026-12-24: the callback stays optional, and the item says so.
- ADR 0365 item 19, `crates/core/src/pipeline.rs:7678`: Studio saves each host record immediately, so a later failure can leave changed blob records with an unwritten draft. Corrected on 2026-12-24.
- ADR 0365 item 32, `crates/api/ui/app.js:1364`: The server form offers `ssh-agent` and tells the user that Studio can use keys on this computer. Corrected on 2026-12-24. The server also does not use its own ssh-agent for a stored host.
- ADR 0365 item 55, `crates/core/src/connector/nsite.rs:781`: For deletions alone, nsite publishes only the final manifest, so no publication occurs before confirmation. Decided on 2026-12-24: the code stays, and the item says so.
- ADR 0366 item 44, `crates/api/src/routes.rs:2379,2496`: Clearing the public address skips Review, so the user can save the change without seeing its effect on written feeds. Operator choice of 2026-12-24, open for a reversal: Studio refuses an empty address when the host has a written feed. Corrected on 2026-12-24.
- ADR 0366 items 13 and 28, `crates/api/ui/app.js:5007`: The manual feed button says "Upload by Hand…" and gives the same action a different name. Corrected on 2026-12-24.
- ADR 0367 item 15, `crates/api/ui/draft.js:73,269`: The editor keeps the local `explicit` text, so the displayed model can differ from the saved XML. Corrected on 2026-12-24.
- ADR 0367 item 24, `crates/core/src/xml.rs:673,788`: Studio rejects invalid UTF-8 bytes but accepts a different encoding declaration, so other readers can interpret text differently. Corrected on 2026-12-24.
- ADR 0367 item 25, `crates/core/src/xml.rs:486`, `crates/core/src/feed/sync.rs:759`: Changing a text field replaces all children, so the write can delete comments and extension elements. (in the code) Corrected on 2026-12-24.
- ADR 0367 item 52, `crates/core/src/feed.rs:280`, `crates/core/src/pipeline.rs:7508`: A granted write can insert the build date before the generator, so the XML has the wrong element order. Corrected on 2026-12-24.
- ADR 0367 item 54, `crates/core/src/checked_time.rs:177`: A slow clock on a different feed's host can set an earlier build time for the current feed. Corrected on 2026-12-24.
- ADR 0367 item 58, `crates/api/src/workspace.rs:738,1413`: Studio keeps only successful time results, so subsequent reviews can send more requests in ten minutes. Corrected on 2026-12-24.
- ADR 0368 items 11 and 12, `crates/api/ui/editor.js:2485`: Review can include a linked page with a changed GUID, but its write lacks confirmation and fails. Corrected on 2026-12-24.
- ADR 0368 items 11 and 12, `crates/core/src/manual_upload.rs:1258`: Studio omits the title confirmation after manual upload, so the core refuses to record the write. (in the code) Corrected on 2026-12-24.
- ADR 0369 item 19, `crates/core/src/publisher.rs:136`: Review shows role changes as additions and omits title changes, so the user can mistake a changed role for a new link. Corrected on 2026-12-24.
- ADR 0369 item 32, `crates/api/ui/feedcheck.js:122`: An empty page list gives the menu, so the user must select a menu item to create a page. Corrected on 2026-12-24.
- ADR 0369 item 34, `crates/core/src/feed_check.rs:530`: Feed Check calls the publisher a hosting page, so the user sees different terms for the same role. Corrected on 2026-12-24.
- ADR 0369 item 37, `crates/api/ui/shell.js:767`, `crates/api/ui/editor.js:5499`: Release rows omit the different artist name, so the user cannot see that difference below the page. Corrected on 2026-12-24.
- ADR 0369 item 40, `crates/api/ui/app.js:4932`: Write can start before the address checks finish, so the user can start a batch before Studio shows a stop. Corrected on 2026-12-24.
- ADR 0369 item 41, `crates/api/ui/editor.js:2789`: Review shows the internal field path without an Open action, so the user must find the field themselves. Corrected on 2026-12-24.
- ADR 0369 item 51, `crates/api/ui/editor.js:2585,2751`: A failed discard of a new feed can show a write error, so the user can misunderstand which action failed. Corrected on 2026-12-24.
- ADR 0369 items 38 and 43, `crates/api/ui/editor.js:2367`: Review checks only the open feed, so the user can miss address and People findings for linked drafts. Corrected on 2026-12-24.
- ADR 0370 item 14, `crates/api/src/routes.rs:4081`: Studio remembers the folder pointer, so a change to the public file alone can leave the warning hidden. Corrected on 2026-12-24.
- ADR 0370 item 17, `crates/api/ui/app.js:7589`: Follow the Move keeps draft edits and loads the page again, so the user must open the merge separately. Corrected on 2026-12-24.
- ADR 0370 item 22, `crates/api/src/routes.rs:3790`: Take the New File reads the connector path, so the user can receive a different copy from the public file. Corrected on 2026-12-24.
- ADR 0370 item 22, `crates/api/ui/app.js:7623,2876`: On read-only pages without an editor, Show What Changed sends an event that no comparison control receives. Corrected on 2026-12-24.
- ADR 0370 item 28, `crates/core/src/outside.rs:53`: The comparison includes build metadata, so Studio can report a newer version with equal SemVer precedence. Corrected on 2026-12-24.
- ADR 0370 item 35, `crates/api/ui/app.js:5612`: Changed Feeds opens the feed page, so the user must open Review separately to see merge choices. Corrected on 2026-12-24.
- ADR 0370 items 38 to 40, `crates/api/ui/editor.js:2915`: The merge panel hides the conflict notice, so the user cannot compare the draft and file times there. Corrected on 2026-12-24.
- ADR 0371 item 17, `crates/core/src/pipeline.rs:3336`: With the same track order, the API keeps submitted numbers, so a client can overwrite the source numbers. Corrected on 2026-12-24.
- ADR 0371 item 54, `crates/api/ui/editor.js:4863`: The field explains sorting but does not tell the user that this date is the track release date. Corrected on 2026-12-24.
- ADR 0371 item 65, `crates/api/ui/feedcheck.js:488`: A read-only feed with a release date can offer a date repair that the API refuses. Corrected on 2026-12-24.
- ADR 0371 item 7, `crates/api/ui/editor.js:5482`: The notice counts addresses with spaces but does not identify the affected releases. Corrected on 2026-12-24.
- ADR 0372 item 25, `crates/api/ui/editor.js:1276`: An empty filtered list hides the limit notice, so the user can miss files beyond the limit. Corrected on 2026-12-24.
- ADR 0372 item 31, `crates/api/ui/editor.js:1116`: The picker leaves an unknown size empty without requesting file facts, so the user must supply the size. Corrected on 2026-12-24.
- ADR 0372 item 32, `crates/api/ui/editor.js:545`, `crates/api/ui/media.js:61`: Studio blocks HTTP playback and shows a player notice, but Properties gives no duration notice. Corrected on 2026-12-24.
- ADR 0372 item 50, `crates/api/src/routes.rs:11355`, `crates/api/src/media.rs:387`: The media routes accept local copies even after upload, so the user can receive the local version. Operator choice, open for a reversal: no code change on 2026-12-24. The file list already omits a file that the host has. A refusal in the media routes stops a file that plays during a write.
- ADR 0372 item 54, `crates/api/src/ui.rs:486`: Only UI responses set the referrer policy, so API and audio responses lack that protection. Corrected on 2026-12-24.
- ADR 0373 item 34, `crates/api/ui/editor.js:2894`: Review shows the hidden feed notice even when the draft and the hosted file are identical. Corrected on 2026-12-24.
- ADR 0373 item 48, `crates/api/ui/editor.js:4838`, `crates/api/ui/credits.js:36`: The first empty support link starts closed, so the user must open it before typing. Corrected on 2026-12-24.
- ADR 0373 item 53, `crates/api/ui/editor.js:4501`: Music Index results lack the Recommended mark, so the user cannot identify music already on the list. Corrected on 2026-12-24.
- ADR 0373 item 7, `crates/api/ui/shell.js:1730`: After a direct track open, Back can skip the outline and feed page and return to Overview. Corrected on 2026-12-24.
- ADR 0374 item 10, `crates/api/ui/app.js:2872,2879`: The wide header can show two primary buttons, so the user has no single main action. Corrected on 2026-12-24.
- ADR 0374 item 18, `crates/api/ui/app.js:8188`: Cancel gets initial focus, but Enter does nothing when no button has focus. Corrected on 2026-12-24.
- ADR 0374 item 37, `crates/api/ui/peoplepages.js:875`: People uses a separate result row, so the user sees different details from the shared search results. Corrected on 2026-12-25.
- ADR 0374 item 39, `crates/api/ui/peoplepages.js:834,854`: Opening search from the link step treats the stored name as an edit, so a colon can change the search. Corrected on 2026-12-24.
- ADR 0374 item 48, `crates/api/ui/app.js:2284`, `crates/api/ui/editor.js:4442`: Both forms can submit the inserted example when the user presses Enter again before editing it. Corrected on 2026-12-24.
- ADR 0374 item 50, `crates/api/ui/app.js:2308`, `crates/api/ui/editor.js:4500`: Both searches can show an empty result beside the field list, so the message can describe a different query. Corrected on 2026-12-24.
- ADR 0375 item 17, `crates/api/ui/editor.js:3284`, `crates/api/ui/app.js:5467`: People and Catalog share the delete step, so Undo can restore an entry from a different list. Corrected on 2026-12-24.
- ADR 0376 item 54, `crates/api/ui/app.js:3353`: A moved feed can offer Refresh, so the user sees it beside the move actions. Corrected on 2026-12-24.
- ADR 0376 item 66, `crates/api/ui/pages.js:213`: The message names the unknown tier but omits the order instruction, so authors get incomplete repair steps. Corrected on 2026-12-24.
- ADR 0376 items 146 and 157, `tools/drive-ui.mjs:503`, `tools/check-fit-walk.sh:31`: The walk errors cite archived ADR 0329, so operators must use the item map to find the current steps. Corrected on 2026-12-24.
- ADR 0377 item 10, `crates/api/ui/recipients.js:86,112`: When the other shares total zero, Studio leaves them at zero, so the new total can be below 100. (in the code) Decided on 2026-12-24: the code stays, and the item says so.
- ADR 0377 item 24, `crates/core/src/feed_check.rs:832`: Identical names, addresses and fee values produce one warning, so the user can miss other affected recipients. Corrected on 2026-12-24.
- ADR 0377 item 34, `crates/core/src/keysend.rs:496`: Different custom keys with the same value can identify a provider, so Studio can display an incorrect domain. Corrected on 2026-12-24.
- ADR 0377 item 46, `crates/api/src/routes.rs:12148`: Studio can reuse a cached match, so a payment change can use an address that now identifies a different wallet. (in the code) Corrected on 2026-12-24.
- ADR 0377 item 5, `crates/api/ui/values.js:425`, `crates/api/ui/recipients.js:68`: The sheet says a copy has no split, but the first recipient in an empty block gets 100. Corrected on 2026-12-24.
- ADR 0378 item 22, `crates/api/ui/editor.js:291`: The credit editor groups replacements below the search control, so the user must compare values across separate rows. Corrected on 2026-12-24.
- ADR 0378 item 27, `crates/api/src/routes.rs:4645`: Studio reads the collection first without a time limit, so a slow or failed read can delay or stop the search. Corrected on 2026-12-24.
- ADR 0378 item 5, `crates/core/src/pipeline.rs:6585`: The write accepts invalid key text from a different field, so a new credit can contain an invalid Nostr key. (in the code) Corrected on 2026-12-24.
- ADR 0379 item 33, `crates/api/ui/peoplepages.js:1329`: The link button uses the destructive style, so a reversible removal looks permanent. Corrected on 2026-12-24.
- ADR 0379 item 62, `crates/api/ui/people.js:2737,2755`: Pending wallets and keys start selected, so the user sees checked boxes before they choose any values. Corrected on 2026-12-24.
- ADR 0379 item 65, `crates/api/ui/people.js:2830`, `crates/api/ui/peoplepages.js:562`: A picture or website from Music Index can say "Added in Studio", so the user loses the source information. Corrected on 2026-12-24.
- ADR 0379 item 65, `crates/api/ui/peoplepages.js:911,928`: After a failed lookup, the user can add a pending link without seeing its check box. Corrected on 2026-12-24.
- ADR 0379 item 77, `crates/api/ui/people.js:293,725`: Without a feed address, the request omits the source, so the new person loses the page attribution. Corrected on 2026-12-24.
- ADR 0379 item 94, `crates/api/ui/peoplepages.js:1678`: Changing a correction option can request a different preview, so the user waits for a new response. Corrected on 2026-12-24.
- ADR 0380 item 32, `crates/core/src/stream.rs:231`: The first variant gets a separate 256 KiB allowance, so the stream check can exceed the total limit. Corrected on 2026-12-24.
- ADR 0380 item 33, `crates/core/src/stream.rs:197`: A response without a length can pass as live even when its data is not audio. Corrected on 2026-12-24. The item now also permits the type `application/ogg`, because Icecast sends it.
- ADR 0380 item 51, `crates/core/src/change_set.rs:118`, `crates/core/src/pipeline.rs:2476`: A credit change can save a live item without the default alternative stream source, so players can miss it. Corrected on 2026-12-24.
- ADR 0380 items 12 and 13, `crates/core/src/pipeline.rs:2853,3347`: The draft API permits episode removal and publisher link changes, so a podcast can lose preserved content. (in the code) Corrected on 2026-12-24.
- ADR 0380 items 6 and 8, `crates/core/src/pipeline.rs:2852`, `crates/api/src/routes.rs:6524`: The draft API accepts duplicate remote tracks and local items, so a playlist can contain invalid entries. Corrected on 2026-12-24.
- ADR 0382 items 36, 38 and 39, `crates/core/src/move_link.rs:455`, `crates/core/src/pipeline.rs:6517`: The move check omits the index lookup, so Studio can accept an address that the index assigns to a different GUID. (in the code) Corrected on 2026-12-24. Operator choice (made by the main session, open for a reversal): the check permits a **Replace the File** move when the index gives the GUID of the replaced file.
- ADR 0383 item 48, `crates/api/ui/shell.js:986`: A curator without linked playlists can show an album count, so the row gives the wrong collection size. Corrected on 2026-12-24.
- ADR 0383 item 52, `crates/api/ui/shell.js:993,1017`: The tree names other labels first, but it can describe a curator as a publisher when no other label remains. Corrected on 2026-12-24.
- ADR 0383 item 76, `crates/api/ui/editor.js:5499,5505`: Child menus offer only Open, and release rows omit link roles, so the user cannot inspect or change these relationships there. Corrected on 2026-12-24.
- ADR 0383 items 97 and 153, `crates/api/src/routes.rs:11907`, `crates/core/src/publisher/page_change.rs:587`: Review compares names, so a move between pages with identical names can disappear from What changes. (in the code) Corrected on 2026-12-24.
- ADR 0384 item 16, `crates/core/src/pipeline.rs:7047`: A write scans only the hosts it used, so other host inventories can stay out of date. Decided on 2026-12-24: the code stays, and the item says so. A slow host that the write does not use must not delay the write.
- ADR 0384 item 5, `crates/core/src/pipeline.rs:822,929`: A connector refresh updates the draft without updating the existing folder copy, so the local XML can stay old. Corrected on 2026-12-24.
- ADR 0385 item 28, `crates/api/ui/app.js:7204`: Continue loads the export options again, so the user must select Export again. Corrected on 2026-12-24.
- ADR 0385 item 34, `crates/api/src/account.rs:169`: Studio estimates the archive size but can export an archive that exceeds the server storage limit. Corrected on 2026-12-24.
- ADR 0386 item 24, `crates/core/src/inbox.rs:1237`: An old index row prevents the first confirmation check, so a complete link can appear pending. Corrected on 2026-12-24.
- ADR 0386 item 26, `crates/core/src/inbox/nostr.rs:212`: An unreadable local copy can hide the Nostr option without a reason, even when the recipient has a key. Corrected on 2026-12-24.
- ADR 0387 item 53, `README.md:5`, `Cargo.toml:6`: The four README images show rc.37, so readers see an earlier interface than rc.43.
- ADR 0387 items 19, 20 and 23, `.github/workflows/desktop-release.yml:83,224`: Stable tags require notes, and relative links without `../` can remain incorrect on the Release page. Corrected on 2026-12-24. The notes requirement also applies to a stable tag.
- ADR 0388 item 11, `crates/core/src/feed_check.rs:1023`: The notice gives only the first and last addresses, so the user cannot check intermediate moves. Corrected on 2026-12-24.
- ADR 0388 item 22, `crates/api/ui/editor.js:6751,6758`: The grouped rows offer duration and date repairs even when the user cannot write the feed. Corrected on 2026-12-24.
- ADR 0388 item 28, `crates/core/src/feed_check/index.rs:70`: A superseded GUID gives both the warning and the absent feed message, so the index status is misleading. Corrected on 2026-12-24.
- ADR 0388 item 70, `crates/api/ui/app.js:2960`: A failed local check sets the failure flag without the error, so the sheet omits the cause. Corrected on 2026-12-24.
- ADR 0388 item 80, `crates/core/src/feed_check.rs:604,1089`: A publisher item with audio can give a track duration notice, so the user sees an irrelevant repair. Corrected on 2026-12-24.
- ADR 0381 item 16, `crates/api/ui/app.js:2329`: The list of found feeds gives no action to connect an unknown host. (in the code) Corrected on 2026-12-24.
- ADR 0381 item 28, `crates/api/ui/app.js:2114`: "File host" shows also when only one file host is connected. (in the code) Corrected on 2026-12-24.
- ADR 0381 item 34, `crates/api/ui/app.js:2166`: The row **Find a Release to Copy** has no summary. (in the code) Corrected on 2026-12-24.
- ADR 0381 item 35, `crates/api/src/routes.rs`: The make route and the artist link are one transaction, so a failed link also removes the new release. No second model examined this line. Corrected on 2026-12-24.
- ADR 0381 item 55, `crates/api/ui/app.js:2266`: The search of Welcome has its own result rows with no cover. No second model examined this line. Corrected on 2026-12-24.
- ADR 0381 item 62, `crates/api/ui/app.js:2013`: Studio does not set "Kind" from the track count of Music Index. (in the code) Corrected on 2026-12-24.
- ADR 0381 item 66, `crates/api/ui/app.js:1839`: The card of a named page starts a new page. It does not open, add or copy that page. No second model examined this line. Corrected on 2026-12-24.
- ADR 0383 items 69 and 71, `crates/api/ui/shell.js`: Label and curator pages have no row "Link a Release". No second model examined this line. Examined on 2026-12-25: the two pages have the row when an eligible release exists. The code and the items agree.
- ADR 0368 item 18, `crates/core/src/manual_upload.rs`: On a host that does not keep file names, the first feed address is a pasted address. Studio does not ask Music Index about it. Review cannot show the panel, because it does not know the address. Thus the title field needs a place in the upload sheet. Corrected on 2026-12-25: the upload sheet shows the panel below the pasted address. Studio still reads the pasted file while it holds the collection, as before, so a slow host can stop other work for a short time.
- ADR 0367 item 26, `crates/core/src/feed/sync.rs`: A new track or a new credit went before the present ones when the feed had them after a live show or after the tracks. The writer looked for a place after an element that did not exist. Corrected on 2026-12-24.
- ADR 0382 item 38, `crates/api/src/routes.rs`: The notice of a failed index read shows in Review only. A read that fails at the write gives no notice. Decided on 2026-12-25: the code stays, and the item says so.

The rule and a test do not agree, or the rule has two meanings. Decide the rule first, then correct the code or the record:

- ADR 0363 item 26, `crates/api/src/workspace.rs:2066`: The signer key stays available until the session ends, as archived ADR 0056 item 14 specifies. Decided on 2026-12-25: the code stays, and the item says so.
- ADR 0364 item 10, `crates/core/src/apps.rs:993`: The test measures expiry from issue, so a late pairing leaves less time to detect reuse. Decided on 2026-12-25: the code stays, and the item says so.
- ADR 0366 item 46, `crates/core/src/address.rs:259`, `crates/api/src/tests/host_address_move.rs:229`: The remote host test keeps one stored path and omits the pointer, so a separate old address can stop working. Corrected on 2026-12-25: Studio reads the earlier address after the write.
- ADR 0370 item 23, `crates/api/ui/app.js:7533`, `crates/api/ui-tests/outsidecheck.test.mjs:464`: A test requires the previous result immediately, so the user can see a warning before startup checks finish. Decided on 2026-12-25: the code stays, and the item says so.
- ADR 0371 item 10, `crates/api/ui/audio.js:59`, `crates/api/ui-tests/audio.test.mjs:81`: The test suppresses the duration notice until a read fails, so a missing value alone gives no advice. Decided on 2026-12-25: the code stays, and the item says so.
- ADR 0372 item 38, `crates/api/ui/filedrop.js:57`, `crates/api/ui-tests/filedrop.test.mjs:85`: A test requires the drop outline to disappear after five seconds without a different drag event. Decided on 2026-12-25: the code stays, and the item says so.
- ADR 0372 item 61, `crates/core/src/pipeline.rs:2897`: With OP3 on, Studio also adds the prefix to replacement audio, and item 61 gives conflicting instructions. Decided on 2026-12-25: the code stays, and the item says so.
- ADR 0373 item 22, `crates/api/ui-tests/pages.test.mjs:316`: The test keeps Feed facts on the first publisher page, so Settings lacks the fold. Decided on 2026-12-25: the code stays, and the item says so.
- ADR 0376 item 51, `crates/api/ui/editor.js:5819`, `crates/api/ui-tests/pages.test.mjs:316`: The publisher page test puts Feed facts on the first page, so the user cannot find it in Settings. Decided on 2026-12-25: the code stays, and the item says so.
- ADR 0377 item 47, `crates/api/ui/recipients.js:199`, `crates/api/ui-tests/recipients.test.mjs:212`: The test uses the first address as the title of an unnamed wallet, so the address appears twice. Corrected on 2026-12-25.
- ADR 0377 item 52, `crates/api/ui/recipients.js:589`, `crates/api/ui-tests/recipients.test.mjs:386`: The operation row test lists places and counts without a feed type, so similar titles are hard to distinguish. Corrected on 2026-12-25.
- ADR 0379 item 42, `crates/api/ui/peoplepages.js:1489`, `crates/core/src/change_set.rs:4104`: The tested removal operation also removes matching track and live show credits when the user writes the change set. Decided on 2026-12-25: the code stays, and the item says so.
- ADR 0379 item 68, `crates/api/ui/people.js:1398`, `crates/api/ui-tests/people.test.mjs:2379`: The test requires different source text for a suggestion and its saved value, so the wording changes after acceptance. Decided on 2026-12-25: the code stays, and the item says so.
- ADR 0382 item 129, `crates/core/src/feed_delete.rs:310`, `crates/core/tests/feed_delete.rs:473`: The restore test requires the original bytes, so a previously visible feed can return with hiding off. Decided on 2026-12-25: the code stays, and the item says so.
- ADR 0383 item 75, `crates/core/src/publisher.rs:1641`, `crates/core/tests/publisher.rs:3035`: A test keeps earlier unrelated entries first, so the new release can appear later in the channel. Examined on 2026-12-25: the item puts the link first among the release entries, and the code does that.
- ADR 0383 items 149 and 150, `crates/api/ui/shell.js:1125`, `crates/api/ui-tests/shell.test.mjs:1864`: The test groups "A & B" with "A and B", so Studio can select a different artist's releases. Decided on 2026-12-25: the code stays, and the item says so.
- ADR 0383 items 17, 48 and 50, `crates/api/ui/shell.js:942`, `crates/api/ui-tests/shell.test.mjs:782`: The count test treats an artist with a second label role as a label, so the tree can miscount artists. Examined on 2026-12-25: item 17 puts `label` before `artist`, so the first level role is Label. The code and the items agree.
- ADR 0384 item 118, `crates/core/src/inventory.rs:929`: The planner can put new artwork with most existing files, as archived ADR 0359 item 24 specifies. Decided on 2026-12-25: the code stays, and the item says so.
- ADR 0384 item 119, `crates/core/src/host_layout.rs:300,1458`: The test accepts a different filename inside the audio folder, so Studio can report a pattern instead of Mixed. Decided on 2026-12-25: the code stays, and the item says so.
- ADR 0384 item 148, `crates/core/src/review.rs:2664`, `crates/core/tests/pipeline.rs:9975`: The test uses the draft base and index membership, so Review can misreport which address Music Index has. Decided on 2026-12-25: the code stays, and the item says so.
- ADR 0385 item 36, `crates/server/src/import.rs:181`, `crates/api/ui-tests/move.test.mjs:156`: The import test requires an email field when the manifest has none, and the server accepts that address. Decided on 2026-12-25: the code stays, and the item says so.
- ADR 0385 item 37, `crates/api/src/collections.rs:395`: Replacement keeps the imported vault locked with its original opening methods, as archived ADR 0176 item 9 specifies. Examined on 2026-12-25: the code and the item agree.
- ADR 0388 item 11, `crates/core/src/missing_file.rs:305`, `crates/api/src/tests/feed_check.rs:790`: The test requires a Notice for a planned upload, so the user sees a lower severity than the archived Warning. Examined on 2026-12-25: ADR 0384 item 126 gives the Notice. The code and the records agree.
- ADR 0388 item 48, `crates/api/ui/feedcheck.js:375`, `crates/api/ui-tests/feedcheck.test.mjs:40`: The narrow view removes the final period, as its test requires. Decided on 2026-12-25: the code stays, and the item says so.

### Finding 231: the tag v0.1.0-rc.44 is on a commit with the version rc.43

Found on 2026-12-24 by the main session in the workflow runs of the tag.

A first run of `tools/release-candidate.sh` stopped after it changed `Cargo.toml` and before it made the version commit. The cause of that stop is not known. In a copy of the commit, the version step passed. The second run read the version from the working tree. It found the version of the candidate there, so it made no version commit and gave no error. It pushed d0aacd4 and its tag. The version check then stopped the server image and the desktop release.

Status: corrected. The script reads the version from the commit, and it stops when `Cargo.toml` or `Cargo.lock` has a change that is not committed ([ADR 0387](../adr/0387-process-packages-and-releases.md) item 11). The test `crates/api/ui-tests/release-candidate.test.mjs` runs the script on a temporary repository. The candidate after rc.43 is rc.45. The tag `v0.1.0-rc.44` stays, and it has no image and no draft release.

### Finding 232: an edit goes away when the user opens a different page immediately

Found on 2026-12-24 by the main session, after a point of the review of finding 230 (in the code).

The page sends the draft save 700 ms after the last edit. When the user opened a different page before that time, the page stopped the timer and sent no save. Studio showed no error, and the edit went away. An edit during the save of a live value could also replace a change of a different window, and one **Undo** then removed two edits.

Status: corrected. Studio keeps the save work of each feed and saves the edits of the page that the user left ([ADR 0367](../adr/0367-the-core-the-feed-tree-and-the-ui-structure.md) item 44). An edit during the live value route applies again to the answer of the route. A Chromium walk examined these cases at 1280 px and 390 px.

A second review found five related defects. All five are corrected:

- An edit during a link change, a feed move or a read of a new file went away.
- An edit during the **Undo** of one field caused a conflict.
- **Undo** during the load of the draft stopped each subsequent save.
- **Undo** of an edit before the first save of a new track removed the track GUID, and the core refused the draft.
- **Versions** replaced an edit that was not saved yet, with no confirmation.

The walk examined the second and the third defect. A Node test examines the fourth. No walk examined the first and the fifth.

Open: a live value whose route fails after the user left the page does not come back. The user must type it again.

### Finding 233: the undo history of an account stays after a sign-in with a different account

Found on 2026-12-24 by the main session in the code.

On a server, a sign-out did not load the page again. The undo steps in memory use the feed number as their key. After a sign-in with a different account in the same tab, **Undo** could show the draft of the first account.

Status: corrected. A sign-in with a different account loads the page again ([ADR 0375](../adr/0375-undo-and-changed-fields.md) item 7). A test examines the comparison of the two accounts. No walk examined the sign-in of two accounts on a server.

### Finding 234: Undo of a removal fails when a new feed has the ID of the removed feed

Found on 2026-12-24 by the main session, after a point of the review of finding 230. A test in the core reproduced it.

Steps: remove the newest feed of the collection, add a feed, then select **Undo**. SQLite gives the ID of the removed feed to the new feed. The undo then fails with "UNIQUE constraint failed: feeds.id", and the removed feed does not come back. The same fault can occur for the other tables with an ID, such as `library_files`, `announcements` and `old_copies`.

Status: corrected on 2026-12-25 ([ADR 0375](../adr/0375-undo-and-changed-fields.md) item 13). Schema version 77 makes the ID column of each table in `FEED_DELETE_TABLES` and `PERSON_DELETE_TABLES` `AUTOINCREMENT`. SQLite then gives no ID a second time. The step clears the older undo records of a removal and of a person merge, because no page shows their undo steps after a restart.

The independent reviews found more faults of an undo that comes after a later change. These faults are corrected too:

- The undo of a removed feed failed when a new change set had removed the closed one of that feed.
- The undo failed after the removal of the file host of the feed. It could also select a new host with the same ID. Now the removal of a file host clears that undo step.
- The undo of a person merge could delete a new person who had the ID of the merged person. It also failed when a linked feed had left the collection. Now it omits that feed.
- A restored feed could join a later Catalog step with the number of an undone step. A subsequent Catalog **Undo** then changed that feed too.

### Finding 235: Undo of a removal replaces later changes of a linked page

Found on 2026-12-25 by the independent review of finding 234.

When Studio removes a release, it removes the link of the release from the draft of each linked page. The undo then puts back the full draft of the page from before the removal (`restore_linked_drafts` in `crates/core/src/people.rs`).

Steps: remove a release of an artist, change a field of the artist page or add a different release to it, then select **Undo**. The later change of the artist page is lost.

Status: corrected on 2026-12-25 ([ADR 0375](../adr/0375-undo-and-changed-fields.md) item 13). The undo puts back the full draft only when the page did not change after the removal. After a later change, write or discard, the undo adds only the link. The removal of the release and of its link is now one transaction. Tests examine a later link, a later field change, a later write and a later discard.

Two limits stay. A link that the undo adds after a later change does not have the XML attributes that Studio does not know. A written page with only a track link of the release keeps the release link in its draft at the removal.

### Finding 236: small layout and text defects at phone width

Found on 2026-12-25 during the walks of findings 229 and 230. The defects existed before that work.

1. The sheet "New release" had a double inner edge.
2. In the step after a found release, the row "‹ Results" and the card of the named page had no group background.
3. The preview of a copied publisher feed said "Copies 0 tracks and 0 payment recipients".
4. A page link that was not saved said "Host not known" after the user selected a value that names the host.
5. On Overview, "Moved to a new address" did not show in full.
6. In an open credit, the row "Nostr" had a larger left edge than the fields.
7. In the sheet "Find tracks to add", a long title and a GUID did not show in full.
8. In the sheet "Add from Music Index", the button counted a selected feed that the list did not show.
9. The sheet "Upload it yourself" showed "0 of 0" while it read the files.
10. The row "Hide from spotify" was too near "Feed facts".
11. Some addresses, keys, GUIDs, file names and versions had no `data-fit-allow-break`. Some marks included plain words.

Status: corrected on 2026-12-25. [ADR 0381](../adr/0381-the-start-and-the-add-pages.md) item 59 gives the new preview text.

### Finding 237: the plus sign of the add buttons does not show on some computers

Found on 2026-12-25 on a laptop, in the desktop app and on the web.

Each add button and add row used the full-width plus sign (U+FF0B). The fonts of Studio do not have this sign. A computer with no East Asian font shows an empty box or nothing.

Status: corrected on 2026-12-25. Studio uses the usual plus sign (U+002B), which its own font has. A test refuses U+FF0B in the UI files. Older records keep the old sign.

### Finding 238: "Add to an Artist Page" stops when a group has a read-only release

Found on 2026-12-25 by the main session in the code, during task 369.

In "No artist yet", a name group can contain a release that Studio cannot write. **Add to an Artist Page** sends each release of the group. The core then refuses the full step with "feed {ID} has no connector, so Studio cannot write it". The other releases of the group stay without an artist.

Status: corrected on 2026-12-25. The button adds only the releases that Studio can write. A line gives the number of the other releases ([ADR 0383](../adr/0383-catalog-and-overview.md) item 150). The sheet "Add releases to {artist}" had the same fault. Task 369 corrected it there (item 71 of the same record).

### Finding 239: a second request to an HTTP/1.0 server can fail

Found on 2026-12-25 by the main session in the walk of task 369.

Studio read some feeds in sequence from a test server that uses HTTP/1.0 and closes each connection. Approximately 1 request in 100 failed with "io: Peer disconnected". The failure did not occur when the server sent `Connection: close`.

The library `ureq` 3.5.0 makes the requests. It can use a connection again that the server closes. This cause is an inference. The change list of `ureq` 3.5.1 names a correction of the connection reuse. An HTTP/1.0 server that sends no `Connection: close` can give the same failure for a user. Such servers are rare.

Status: corrected on 2026-12-25. Studio uses `ureq` 3.5.2. In the same test with many requests at the same time, version 3.5.0 failed on approximately 900 to 1160 of each 4000 requests. Version 3.5.2 had no failure in 7 runs of 4000 requests. Version 3.6.0 also changes the TLS key exchange library, and that change needs its own check.

Operator choice, open: each read of a large file now has a time limit. The limit is 60 seconds for a web address, 120 seconds for S3 and 300 seconds for Blossom. Before, a server that sent nothing more could stop a download with no end.

The new `ureq` version also waits for the end of a redirect that gives no length. If the server then keeps the connection open, the request ends with an error. Version 3.5.0 followed such a redirect. An upload to a server that stops its read still has no limit.

### Finding 240: a closed question at the first close quits the desktop app

Found on 2026-12-25 by the main session in the code, during task 380. A window check on Linux on 2026-12-26 proved it.

At the first close of the window, the app asks "Keep Studio running in the tray?". Escape or the close button of the question stopped the app. The app also stored the choice "Quit on Close". Thus the question did not come again.

Cause: with two buttons, the dialog plugin gives the label of the second button for a closed dialog.

Status: corrected on 2026-12-26. The question has the third button "Cancel" ([ADR 0376](../adr/0376-shell-navigation-and-page-fit.md) item 131). "Cancel", Escape and the close button store nothing, and the window stays open. The same window check proved it on Linux. No check ran on Windows or macOS. The source of the dialog library gives the correct result for Windows. It does not prove the result of Escape on macOS, so a check on a Mac is necessary.

Operator choice, open: the question has three buttons and not two.

### Finding 241: a new person from a credit gets a role with no group

Status: corrected on 2026-12-26.

`make_person` in `crates/core/src/people.rs` took the most frequent role of the selected credits. It did not
take the group. For the role "Editor" with the group "video post-production", the person had the usual role "editor"
and no usual group. A subsequent credit of that person then got the group "writing", because it is the first group
with that role.

Correction: the person also gets the most frequent group of that role.
The forms of one role or group count together, for example `video-post-production` and "Video Post-Production".

Operator choice, 2026-12-26, main session, open for a reversal: with a tie, a group comes before no group, and then the
sequence is A to Z. The count did not change: a feed counts one time for each different credit, not for each track.

### Finding 242: some People answers give a role with no group

Found on 2026-12-26 by the main session in the code, during task 381. Status: corrected on 2026-12-26.

In `crates/core/src/people.rs`, the feed places, `credit_name_uses` and "More from your feeds" gave a list of roles with no
group. "Editor" is in two groups. Its English name is equal in the two groups, but its French name can be different. Thus a
French page could show the name of the first group for an "Editor" of the group "Video Post-Production".

No user saw this fault, because the page has only English texts.

Correction: each of these lists gives the group with the role, and the page uses the group for the name. Two roles with one
shown name give one line with the places of the two roles. The brackets of the usual role also compare the group.

### Finding 243: a picture address shows one letter on each line

Found on 2026-12-26 in the walk of task 381. Status: corrected on 2026-12-26.

On the page of a person, a picture row has three buttons. In a window 761 px wide, the buttons took the full width of the
row. Thus the address and "Added in Studio" had one letter on each line. A website row had the same fault.

Cause: the buttons went to their own line only in a window of 760 px or less. The sidebar makes the row narrow in a wider
window also.

Correction: in a group narrower than 560 px, the buttons of an address row go below the text. The walk examined the page at
390, 761, 1000 and 1280 px. The other rows with two or more buttons do not have the fault.

### Finding 244: a long role cuts the name of the person in a credit row

Found on 2026-12-26 in the walk of task 381. Status: corrected on 2026-12-26.

At 390 px, the row of a credit showed the name "Mara Quill" as "Mara…". The role and the group took the width.
The fault occurred in English and in French.

Correction: in a group narrower than 560 px, the role and the group go on a line below the name. [ADR 0373](../adr/0373-editor-pages-and-fields.md)
item 17 owns this rule. The rows of the support links, the images, the lyrics files, the content links and the files had the
same fault. The same rule corrects them.

### Finding 245: the Music Index address does not fill the Socket.IO address

Found on 2026-12-28 by the operator. Status: corrected on 2026-12-28.

The two live value addresses of a show on one relay have the same event ID, but the user typed each address.
Studio also accepted `https://api.musicindex.org/`, which names no show, with no message.

Correction: a complete Music Index address fills an empty Socket.IO address, and an incomplete one shows a warning.
[ADR 0380](../adr/0380-live-shows-playlists-and-podcasts.md) items 46 and 47 own the rule.

Operator choice, 2026-12-28: the Socket.IO address can be on a server that is not a Music Index relay. Thus Studio fills in
one direction only, and it does not compare the two addresses.

### Finding 246: the track switch "Explicit" is not where the release has it

Found on 2026-12-28 by the operator. Status: corrected on 2026-12-28.

A release has "Explicit" in "This release", but a track had it on the tab **More**.

Operator choice, 2026-12-28: "Explicit" is the last field of "This track", as on a release. **More** keeps "Identity".
[ADR 0373](../adr/0373-editor-pages-and-fields.md) items 37 and 39 own the rule.

### Finding 247: Catalog Undo removes a later change of the draft

Found on 2026-12-28 in the code review of task 382. Status: corrected on 2026-12-28.

A Catalog step kept only the draft from before the step, and Catalog **Undo** put back that full draft. A change of the
draft after the step went away with no message.

Example: the user changes the artist page of a release in the Catalog and then replaces its audio file on the file host.
Catalog **Undo** gives the draft the old size and duration, but the file host has the new file. After a file move, the draft
gets the old address back.

Operator choice, 2026-12-28:
- Catalog **Undo** puts back only the values that the step changed ([ADR 0383](../adr/0383-catalog-and-overview.md)
  item 99). A step now also keeps the draft from after the step (schema version 79).
- If the user changed the same value after the step, that value stays.
- A step from an earlier Studio version has no such draft. Its **Undo** puts back the full draft, as before.
- A role that the user adds to a page link after the step stays. **Undo** changes only the roles that the step changed.
- A draft that went away after the step stays away. **Undo** continues with the other feeds of the step.
- An audio replacement after the step stays, also when the new file has the same size.
- Known limit: Studio compares values and does not record who set them. When two steps set the artist to B and then to C,
  and the user then types B, two **Undo** actions remove that B.
- Known limit: a step removes label A, and the user then gives the label role to page B in a different way. **Undo** puts
  A back and keeps B. The field **Label** then shows "Also linked in the file" with **Remove the Others**
  ([ADR 0381](../adr/0381-the-start-and-the-add-pages.md) item 49).

The search for the same defect found no other occurrence. The undo of a removed release already keeps a later change.
**Discard** of a change set puts back the full first drafts, and that is its function.

### Finding 248: a folder write can replace a file with the suffix .studio-tmp

Found on 2026-12-28 in the code review of task 382. Status: corrected on 2026-12-28.

The connector for a local folder writes a file to `<name>.studio-tmp` first, and then it renames that file. If the user has
a file with that name, the write replaces it. The code is in `crates/core/src/connector/local.rs`.

Recommendation: a small defect. Use a new temporary name for each write, as the replacement of a file in the library does.

Correction: each write makes a new temporary file next to its target. The name is new for each write, and it does not
contain the target name. A write never opens a file that exists. The module `temporary_file` of `studio-core` owns this
work.

The search for the same defect found these occurrences, and each one uses the module:

- The copy of a file host to a folder. It also deleted a file `<name>.studio-tmp` of the user before each write.
- The feed XML in the library folder.
- The export of People to a file.
- The write test at the start of the library folder.

Finding 256 gives the remaining fixed name, `.<name>.part` of a download. The other temporary files are in the data folder
of Studio, or each write gives them a new name.

Operator choices:

- A stopped write can leave one hidden file with the suffix `.studio-tmp`. Studio does not delete it, because it cannot
  prove who made the file.
- An error of a write names the target file and not the temporary file.

### Finding 249: a late answer of a sheet changes the page

Found on 2026-12-28 in the code review of **Plan the Next Show…**. Status: corrected on 2026-12-28.

The user could close the sheet "Add a live show" while Studio added the show. When the answer arrived, Studio closed the
sheet that was open at that time and opened the page of the new show. The search for the same defect found it on the sheets
of the People pages, the Add pages, the page changes, the moves, the deletion of a feed, the passphrase and the collections.

Operator choice: a sheet that sends a short change stays open until the answer comes. Its close buttons are off, and it takes
no input. Browser Back keeps the page. `useHold` in `crates/api/ui/app.js` does this. If the request fails, the sheet shows
the error and the user can close it. A sheet that only reads data can close at each time, and Studio ignores its late answer.

### Finding 250: a long operation does not keep its sheet open

Found on 2026-12-28 in the code review of finding 249. Status: corrected on 2026-12-28.

The user could close the sheet while one of these operations ran, and its answer changed the page later:

- the write in Review
- the upload of a file in the file picker
- the duration read in Feed Check
- a repair in Feed Check

Operator choice, 2026-12-28:

- Review stays open until the write ends. The user sees the result or the error. While a signer works, the user can close
  Review, because a signer can give no answer. Studio then writes nothing.
- Feed Check stays open until the repair or the duration read ends.
- The user can close the file picker while Studio sends the file. The file then does not go into the field. When Studio
  has the full file, the picker stays open until the file is in the field.
- The picker examines the kind of the file before the import. Before this change, it removed the file after the import.
  That removal could take away an earlier file of the release with the same bytes.

Known limit: two uploads of the same file that start at the same moment, for example in two tabs, can use one upload. If
the user stops one of them, the other one shows an error. Then the user must select the file again.

Walk of the sheet "Upload it yourself", 2026-12-29: the two types of site passed at 1280 px, 761 px and 390 px. While
Studio checks the addresses or records the write, **Close** is off and Escape does nothing. The user can close the sheet
during **Check Addresses**, and the result is in the sheet when the user opens it again. The walk found findings 264 and
265.

### Finding 251: a second try can make a second person

Found on 2026-12-28 in the code review of finding 249. Status: corrected on 2026-12-28.

"Add a Person" made the person first and then added the link or the wallet. If the second request failed, the sheet stayed
open with the error. A second try made a second person.

The search for the same defect found the list "Studio also found these feeds" of a file host. After a failed read, the
feed stayed in the collection, and a second try added each feed of the selection again.

Operator choice, 2026-12-28:
- One request saves the new person with its link or its wallet. If the core refuses one part, it adds nothing.
- One request adds a feed of a file host and reads it. Studio does not keep a new feed that it cannot read, and the
  **Undo** of an earlier removal stays. The list then shows only the feeds that Studio did not add. A file with the GUID
  of an added feed also goes out of the list.
- On a publisher page, "Add" can make a new feed and then fail to link it. The sheet now closes, and the page shows the
  error. The new feed is in the collection, and **+ Link a Release** can link it
  on a page that has releases.
- "Add a feed" ignores a late list of a file host that the user does not select now.

Known limit: if Studio saves a new person and the browser gets no answer, a second try can make a second person.
In the same condition, the list of found feeds can still offer a second file with the GUID of the added feed.

### Finding 253: a refused change of a person removes the Undo of a merge

Found on 2026-12-28 in the code review of finding 251. Status: corrected on 2026-12-28. The page of a person did not change for it.

Some functions of `crates/core/src/people.rs`, such as `add_wallet` and `add_key`, remove the undo record of a merge before
they examine the change. If the core refuses the change, the record is gone, and the user cannot undo the merge.
`save_person` had the same fault, and it is corrected. A save with no change also removes the record.

Correction: each of these functions removes the record in the same transaction as the change, after the change passes.
The page sends no request for a save with no change. A call of the core with no change still removes the record.

### Finding 252: a new key of a person can remove an edit

Found on 2026-12-28 in the code review of finding 249. Status: corrected on 2026-12-28. A walk examined the page of a person.

When the user adds a Nostr key to a person, Studio loads the person again after the answer. That load replaces the values
of the page with the saved values. An edit that the user made before the answer goes away with no message. The code is in
`addKey` and `act` of `crates/api/ui/peoplepages.js`.

Correction: when Studio loads the same person again, it puts each edit of the user on the new saved values. An edit
during a save also stays. The undo history of the page still becomes empty after the load.
The Settings page had the same defect during a save, and it also keeps the edit. A walk examined that page.

### Finding 254: a Catalog change after a part of a write is not in the next write

Found on 2026-12-28 in the code review of finding 247. Status: corrected on 2026-12-28. A walk examined the Catalog Undo.

A Catalog change set has a release and a page. The write of the release passes and the write of the page fails. If the user
then changes the release in the Catalog again, the new step joins the same change set. Its row for the release still says
that Studio wrote the release. The next write of the change set does not include the release. The draft keeps the change.
The code is in `record_page_move_inner` of `crates/core/src/change_set.rs`.

Correction: a new step makes the row of a written feed open again, with the draft from before that step.
**Discard** of the change set gives back that draft. A change set with a written feed still has no **Undo**.

### Finding 255: Discard of one draft stops the Catalog Undo of the other feeds

Found on 2026-12-28 in the code review of finding 247. Status: corrected on 2026-12-28. A walk examined the Catalog Undo.

When the user discards the draft of one feed, Studio marks its change set row as written. Catalog **Undo** then refuses the
full step with "a written feed cannot use Undo", also for the feeds that still have the change. The code is in
`discard_draft` of `crates/core/src/pipeline.rs` and `undo_catalog_step` of `crates/core/src/change_set.rs`.

Correction: a discard removes the feed from the change set and does not mark it as written. If the feed was written before
and changed again, the discard gives back its written state. Studio removes a change set with no feed and no step.

### Finding 256: two library writes have no safe temporary file

Found on 2026-12-28 in the code review of finding 248. Status: corrected on 2026-12-28.

- A file that Studio puts into the library goes directly to its name. If the disk becomes full, a partial file stays there.
  The code is in `put_file` of `crates/core/src/library.rs`.
- A download writes to `.<name>.part`, because a stopped download can continue from that file. A user file with that name
  in the release folder is replaced or gets more bytes. The code is in `crates/core/src/download.rs`.

Correction: `put_file` writes through the module `temporary_file`. A partial download has a new name for each file, and
the collection records it in `download_parts`. Studio continues or removes only a recorded partial file.
A download from before this change starts again from zero. Its old partial file stays in the folder, because it can be a
user file. A replaced file keeps its permissions.

### Finding 257: an Undo request of a Catalog step does not name its step

Found on 2026-12-28 in the code review of findings 254 and 255. Status: corrected on 2026-12-28. A walk examined the refusal.

- **Undo** of a credit line in the editor sends `POST /catalog/undo` with no change set and no step. If a different window made
  a later Catalog change, Studio reverses that later change. The code is in `crates/api/ui/editor.js`.
- **Undo** in the Catalog compares the number of steps. A step that a different window removed and replaced gives the same number.

Correction: each Catalog step has an ID that Studio does not use again in its change set. An **Undo** request gives the ID
of the change set and the ID of the step. The core refuses the request when that step is not the last one, and the page
shows the cause. A credit change that made no step gives no **Undo** entry. The same applies to the addition of releases that
are on the artist page.

### Finding 258: the removal of a feed from the collection changes the state of its change set

Found on 2026-12-28 in the code review of findings 254 and 255. Status: corrected on 2026-12-28. Tests examine it.

- When the user removes a written feed from the collection, its row goes out of the change set. **Undo** in the Catalog is then
  available again for the other feeds, although Studio wrote a part of the change.
- When the user removes the only feed of a Catalog change set, an empty change set stays open.

Correction: the change set records that a write closed its **Undo**. The removal of a feed does not change that record.
Studio removes a Catalog change set that has no feed and no step.

Open point: the user removes an artist that has no releases from the collection and then selects **Undo** for the removal.
The Catalog change comes back, but Overview has no **Undo** for it. **Discard** in Review reverses the change.

Limit: if the user removed a written feed before the update of Studio, **Undo** in the Catalog stays available for the other feeds
until the user restores that feed.

### Finding 259: a continued download can mix two versions of a file

Found on 2026-12-28 in the code review of finding 256. Status: corrected on 2026-12-28. Tests examine it.

The user stops a download. The host then gets a different file at the same address. When the user continues, Studio asks for
the bytes after the end of the partial file and adds them. The result has bytes of the two files. The code is in
`get_to_file` of `crates/core/src/web.rs`.

Correction: Studio records the strong `ETag` of each partial file and sends it in `If-Range`. A partial file with no recorded
`ETag` starts again from zero. It also starts again when the answer gives a different `ETag` or none, or when the answer does not end at
the last byte of the file. A server that sends no strong `ETag` gives no continued download.

Limit: when an address leads to a different address after the stop, Studio compares the `ETag` only. It does not compare the two
addresses.

### Finding 260: a stopped download can mark a new download as failed

Found on 2026-12-28 in the code review of finding 256. Status: corrected on 2026-12-28. Tests examine it.

The user stops a download and starts it again while the old transfer waits for bytes. If the old transfer then fails with a
network error, Studio marks the new download as failed. The two transfers can also write to the same partial file.
The code is in `download` of `crates/api/src/downloads.rs`.

Correction: each transfer has its own identity. A stopped transfer changes no entry and no record of a later download, and
the later transfer starts only after the earlier one ends.

### Finding 261: a waiting download that the user stops blocks the files of a copied release

Found on 2026-12-28 in the code review of finding 260. Status: corrected on 2026-12-28. Tests examine it.

After the downloads of a copied release, Studio puts its files on the file host. If the user stopped a download that
waited in the queue, Studio did not complete this step. The other files did not go to the file host. The code is in `stop`
of `crates/api/src/downloads.rs`.

Correction: a stopped file leaves the group of the copied release at once, or when its active transfer ends.

### Finding 262: Studio does not examine the free space for a download with no known size

Found on 2026-12-28 in the code review of finding 259. Status: corrected on 2026-12-29. A test examines it.

A library file can have the recorded size 0, because its feed gives no size. Studio then examines the free space for 0 bytes
before the download. The host gives the real size in its answer, but Studio does not compare that size with
`download_min_free_bytes`. A large file can thus leave less free space than the setting. The code is in `check_limits` of
`crates/core/src/download.rs` and in `get_to_file` of `crates/core/src/web.rs`.

Correction: Studio examines the free space again when the source gives the size of the file, and before it writes each
block of 64 KiB. A source that gives no size thus also stops at the setting, and two downloads at the same time do not
fill the kept space. If the free space becomes too small, Studio removes the partial file, because that file uses the space
that the setting keeps free. The download then shows the error.
[ADR 0363](../adr/0363-the-server-sign-in-and-sessions.md) item 77 owns the rule.

Known limit: two downloads at the same time can go below the setting by 64 KiB each. The default of the setting is 2 GiB,
so this difference is not important.

Limit: no test examines the check before each block, because a test cannot change the free space of the disk in a safe way.

### Finding 263: Studio refuses to continue a download that has sufficient space

Found on 2026-12-29 in the code review of finding 262. Status: open. The defect is older than finding 262.

Before a download continues, `check_limits` compares the free space with the full size of the file. The bytes of the
partial file are already on the disk, so Studio must compare only the remaining bytes. An example has a file of 1 GiB,
a partial file of 800 MiB and 300 MiB of space above `download_min_free_bytes`. Studio refuses the remaining 224 MiB.
The user must first make more free space. No data goes away. The two calls are in `crates/api/src/downloads.rs` and
`crates/api/src/routes.rs`.

### Finding 264: Studio goes back to the old feed after **Use the New Address**

Found on 2026-12-29 in the walk of the sheet "Upload it yourself". Status: corrected on 2026-12-29. The defect is older
than `v0.1.0-rc.46`.

The conditions are a file host of the type "Upload it yourself" with "This site keeps the address when I replace a file"
on, and an upload that gets a different address. The approved feed then has a self link with the earlier address. After
**Use the New Address**, Studio used the address of the self link again. It read the old feed file at that address and
took it as the current feed. The new tracks were not in the editor, and a subsequent write could remove them.

Correction: the pasted address is an address where Studio read the feed, and that source comes before the self link
([ADR 0382](../adr/0382-feed-moves-retirement-and-copies.md) item 5). Studio now records it as that source. The next
upload puts the new address into the self link. A test examines it.

The same record corrects a second defect. A site that changes the file names gives Studio no folder address. If the feed
also had no self link, a new read of the feed removed its public address. A test examines this condition.

Such a site gives each file its own address. The card of the file host does not compare these addresses with each other now.
Before, it could list correct feeds as different. A test examines it.

Open point: when the pasted address redirects, Studio records the pasted address and not the last address. ADR 0382 item 5
names the address after each redirect. If Studio records the last address, the next upload to the pasted address shows
the warning of [ADR 0366](../adr/0366-file-hosts-and-uploads-by-hand.md) item 27. The recommendation is to keep the
pasted address, because the person verified it.

Open point: the selection of a file host for a read-only feed also removes the read address as a source. If the self link
of that feed names a different address, Studio can use that address until the next read. This is an inference from the code
in `crates/api/src/routes.rs`. No test or walk examined it.

### Finding 265: a strong word breaks a sentence into three lines

Found on 2026-12-29 in the walk of the sheet "Upload it yourself". Status: corrected on 2026-12-29.

After the write of a release that changes its artist page, Review shows "Open it and select **Review**." The word
**Review** and the period each had their own line. The style for the title of a notice also applied to a strong word in a
sentence.

Correction: a strong word in a paragraph of a notice stays in its line. The search for the same defect found one more
sentence, "The old files stay on {name}." in Review, and the same style corrects it.

### Finding 266: Undo of a cleared text element loses an attribute of the element

Found on 2027-01-02 in the review of task 384. Status: corrected on 2027-01-02 in task 387.

An episode has `<podcast:episode display="Special">12</podcast:episode>`. The user clears the number, Studio saves the
draft, and the user selects Undo. The number returns, but the attribute `display` does not. Each other text element with
an attribute has the same behavior, in a release also.

The effect is small, because few feeds use such an attribute, and it occurs only after a clear and an Undo.

Studio now takes the element from the host file again when the restored value is the value of the host. An episode with no GUID, or with a GUID that a different episode
has, stays without the attribute. That limit is part of finding 267.

### Finding 267: Undo and merge of episodes with no usable identity

Found on 2027-01-02 in the second review of task 384. Status: open. The cases come from the code, and no person has
met them.

Studio finds the source of an episode by its GUID, then by the address of its audio file, then by its fields. These
cases have no single answer, and Studio can lose source elements that it does not model:

- An episode has no GUID and no audio address. The user edits it, removes it and selects Undo. Its chapters are lost.
- An episode has no GUID and gets the audio address of an episode that the user removed.
- Two recipients of one payment block have equal fields, and only an unknown attribute is different.
- An episode has no GUID or a repeated GUID. After a clear and an Undo, a text element loses an unknown attribute.
- A client of the API adds a live show with the GUID and a field value of a live show on the host. The field gets the
  unknown attributes of that field on the host.
- The draft and the host add episodes with one repeated GUID. The merge can give one episode two times.
- The user removes two adjacent episodes and restores one. A comment between the episodes can move.
- A client of the API can put back a removed episode after an edited episode with no GUID. The sequence check misses it.

A removed track of a release or a removed live show also loses the elements that Studio does not model after Undo.
That behavior is older than task 384.

### Finding 268: limits of each channel list and of each new channel field

Found on 2027-01-02 in the review of task 385. Status: open. The cases come from the code and from a test run. No person
has met them.

- Two entries of one list have equal fields, and only an unknown attribute is different. The user removes the first
  entry, and the host changes a different field. The merge keeps the first entry and removes the second. Categories,
  credits and channel links have this result.
- The user removes an entry of a channel list, and Studio saves the draft. Undo restores the fields of the entry and not
  its unknown attributes and children. Categories, credits and channel links have this result.
- The user edits an entry of a list before the answer of a field Undo arrives. The edit can put back the value that Undo
  removed.
- A feed has no iTunes namespace. The user adds a show type and selects Undo. The namespace line stays in the draft.
- A browser tab stays open during an update of Studio. Its model does not have a field that the update adds. The save of
  that tab can remove the elements of that field. Review shows the removal. A reload of the tab prevents it.

### Finding 269: operations of a person that count or select the incorrect entries

Found on 2027-01-02 in the review of task 386. Status: corrected on 2027-01-02 in task 387. The second case
is closed by decision, ADR 0379. The cases come from the code and from a test of the UI model. No person has met them. They are older than task
386 and occur in releases, podcasts and live shows.

- **Correct the Feeds** shows how many payments "Replace other addresses" changes. The line counts the different
  addresses of a feed and not the payments. Two episodes that pay one address give the count 1.
- **Rename** and **Remove from Feeds** do not change a credit that has only the name of the person. The name must be a
  saved credit name, or the credit must have a saved Nostr key. The person page shows such a credit in its feeds.
  This behavior is a decision: [ADR 0379](../adr/0379-the-page-of-a-person.md) rejects a removal by name only, because it
  can change the credit of a different person.
- **Rename** counts a payment that already has the new name as a change. Studio then gives the person that name, also
  when no feed changes.
- The user changes the name in a credit and selects **Use All** of the People proposals before the draft save ends.
  Studio can put the website of the first person into the credit of the second person.

### Finding 270: a late answer of an address repair or of an audio read

Found on 2027-01-02 in the review of task 387. Status: open. The cases come from the code, and no person has met them.
They occur in releases, podcasts and live shows.

- The user types `example.com` in the address field of a credit and then edits a different field of the credits before
  the repair answer arrives. The repair writes the list of the earlier time, and the second edit can disappear.
- The user selects an audio file, and then changes the file or selects Undo before the duration arrives. The duration of
  the earlier file can go into the track.
- The user removes a value and selects its Undo, then **Use All** before the answer arrives. Studio can add an empty Undo
  step.

A correction needs the address and the entry of the request. With OP3, it must compare the plain address, because the
draft save adds the prefix. It must add no empty Undo step.

### Finding 271: two live shows with one GUID

Found on 2027-01-02 in the review of task 388. Status: open. The cases come from the code, and no person has met them.
A feed must give each live show its own GUID, and the import of a defective feed can break that rule.

- The list of the live shows opens the first show for the two rows (`liveKey` in `crates/api/ui/live.js`).
- The removal of one show removes the two shows (`withoutLive`). Undo restores them, and Review shows the removal.

Task 388 corrected only the buttons that open a show from the feed check and from Review. The function `trackKeys` has the
correct method for tracks and episodes.
