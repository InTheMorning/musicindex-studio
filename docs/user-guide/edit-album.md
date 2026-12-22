# Edit the album details

Open a release to edit it. Studio saves each change in the draft as you type.
The hosted file changes when you write. See [Review and write your changes](review-and-write.md).

If the feed has a public address, the page header shows it. Select the address to open the feed in a new tab.
Select the copy button to copy the address. Put the pointer on a shortened address to see it in full.
In a narrow window, the page header does not show the address. Open **⋯** at the end of the name and select **Copy the Feed Address**.

## Release

The group **This release** has Title, Kind, Artwork, Description, Website and Explicit.
The group **Artist and label** links the release to its artist, label and publisher pages.
See [Artist and label feeds](artist-and-label-feeds.md).

An address must start with `https://` or `http://`.
When you leave an address field, Studio can add `https://` to a short address.
An incorrect address shows red text. Studio does not write while an address is not correct.

When a release has no tracks, cover image, audio file, payment recipient or artist page, the page shows the checklist "This release needs N things".
Select the button of a row to add that item.

### Choose a cover file

You can type or paste an address, or choose a file.

1. Open **Artwork**, then select **Choose…** adjacent to **Cover image address**.
2. Select a source in the sheet:
   - **This Release**: the image files of this release.
   - **File Hosts**: image files on connected file hosts. You can select an image that has a public address.
   - **This Computer**: an image file from your computer.
3. Select the image file.

You can also drop one image file on the field.
A file of the incorrect type, or more than one file, shows an error and changes nothing.
When you replace the cover, Review lists a deletion if Studio can remove the previous file.
Studio does not delete a file that another feed uses. Select **Undo** in the review to keep the file.

### Which cover image Studio shows

The field shows the `itunes:image` of the feed.
If the feed has no `itunes:image`, the field shows the RSS image of the feed.
When you change the cover, Studio keeps the form of the feed.
A feed with only one of these images keeps that form. A feed with both gets the new address in both.

If the two tags have different addresses, the field shows the second address below it.
Select **Use This Address** to put that address in both tags.
If you do not select it, the next write puts the field address in both tags.
The review shows this change before the write. If you clear the field, Studio removes the cover from the feed.

### Tracks

The section **Tracks** lists the tracks and has the row **Add tracks**.
See [Add, import and change tracks](tracks.md).

### Feed

The section **Feed** has Nostr profile, Hide from apps and Feed facts, in that sequence.
The Nostr profile belongs to the release feed. See [Nostr keys](nostr-keys.md).

Set **Hide from apps** to ask apps and directories to hide the album. The feed stays at its address.
Studio writes `<itunes:block>Yes</itunes:block>` and `<podcast:block>yes</podcast:block>`.
Clear **Hide from apps** to remove that request. Studio then writes `No` and `no` in these tags.
The release list shows **Hidden from apps** for a hidden feed.

Some feeds also have a block for one platform, such as `spotify`.
Then **Advanced** shows below the switch, with one check box for each platform.
The switch does not change these blocks.

Open **Feed facts** to see the feed address, the address source, feed GUID, file, version and announcement.
The feed GUID is the identity of the feed. Studio keeps it the same during routine edits.
See [Announcements](announcements.md) for the announcement state.

If other sources give a different address, Studio shows a notice.
Studio uses the public address and does not change the feed file.

### Retire and remove

This section is at the end of **Settings**. It has **Remove from Collection** for a written release and **Discard the Release…** for a new release.
See [Delete a feed file](delete-from-host.md).

## Payments

The tab **Payments** has the recipients and support links.
See [Value routes](value-routes.md) for recipients.

1. Select **Add a support link** to open the sheet "Add a Support Link".
2. Type the link text in **Text** and the web address in **Address**.
3. Select **Add the Support Link**.

You can also select a row of **Your people** or select **Fill From a Feed**.
Select a support link to open it. Use **Move Up**, **Move Down** or **Remove** in the open entry.

## Credits

The tab **Credits** has the people credited on the release.
Each summary shows the picture, name and role. A credit with no picture shows initials.

1. Select **Add a credit** to open the sheet "Add a Credit".
2. Type a name, select a row of **Your people**, or select **Fill From a Feed**.
3. If necessary, fill in **Role**, **Picture address**, **Website** and **Nostr**.
4. Select **Add the Credit**.

If no role in the menu fits, select **Other role…**, write the role and select a group.
If you leave **Role** empty, apps show the credit as host.
Select a credit to open it. Use **Move Up**, **Move Down** or **Remove** in the open entry.
See [People](people.md) for the profiles of people.

## Live Shows and Files

The tab **Live Shows** holds the live shows of the release. See [Live shows](live-shows.md).
The tab **Files** holds the files of the release and their file hosts. See [Manage the files of a release](release-files.md).

## Settings

### Language

Type the feed language in **Language**, for example `en` or `de-AT`.

### Keywords

Type words for apps to find in **Keywords**. Put a comma between words.

### Owner

Type the owner name and email in **Owner name** and **Owner email**.

### Lock against import

If the feed has an import lock, the section shows its status. It shows the owner email when the feed gives one.
Select **Remove the Lock** to remove it from the draft.
Write the feed to publish the change.

### OP3 statistics

Set **OP3 statistics** to count track downloads. Studio adds `https://op3.dev/e,pg=GUID/` to each track's primary audio address when it has a public address.
Clear it to remove that address. The review shows each changed address. Alternative files, images and live items do not change.

A new track with a public audio address gets the OP3 prefix while the setting is on. If the feed has a GUID, **OP3 Statistics** opens its page on OP3.

The setting is off when only some tracks use OP3. A hint gives the count.
Studio changes no address until you set the control.

### Editors

Type the editor details in **Managing editor** and **Webmaster**.

### Recommended music

Select **Find Music to Recommend** to add a feed. Use the position menu or **Remove** to change the list.

### License

Type the license in **License**, for example `cc-by-4.0`. Type its text address in **License text address**.
