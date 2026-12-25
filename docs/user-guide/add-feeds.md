# Add feeds that you already have

Select **Overview** in the left panel. Open **+ Add**. Select **Release**, **Artist**, **Label**, **Publisher**, **Show** or **Playlist**.
The sheet for that feed opens. If you have a file host, the form has a search row. For example, a release has **Find a Release to Copy**.

If you have no file host, the form tells you to connect one. See [Connect a file host](hosts.md).
To make a new feed with no start values, see [Make a new release](new-release.md).

## Find a feed

Select the find row in the form. Its button and sheet title name the job.
For example, **Find a Release to Copy** opens "Find a release to copy".
The other rows and sheet titles are:

- **Find an Artist Page**: "Find an artist page".
- **Find a Label Page**: "Find a label page".
- **Find a Publisher Page**: "Find a publisher page".
- **Find an Artist or Label Page**: "Find an artist or label page".
- **Find a Show to Copy**: "Find a show to copy".
- **Find a Playlist to Copy**: "Find a playlist to copy".

1. Type a name in **Name or feed address**. In a page search, results can include pages in your collection, publisher feeds on Music Index and releases on Music Index.
2. Select a result:
   - A result with "In Studio" can open its page. In a page search, an existing publisher page can first need a role or file host.
   - A feed on a file host that you connected is yours. Studio adds that feed with its identity and its file.
   - In the form of a release, an artist row shows the releases of that artist. Select **‹ Results** to go back.
   - For an external release, show or playlist, the result fills the form. If Studio reads the feed file, the form shows how many tracks and payment recipients it copies.
3. Select the button of the form, for example **Make the Release**.

A copy can get values, tracks and payment recipients from the found feed. It gets a new identity.

When the copy has files, you can copy them to your file host. Studio selects the check box at the start.
Studio downloads the files when you make the copy. The first write puts them on your file host.
If the check box is not selected, the tracks use the audio addresses of the found feed.

The artist of the found feed can be different from the artist of the form. Then the form tells you that the payments go to the recipients of the found feed. Examine them on **Payments** before the write.
If Studio cannot read the feed file, the form gets only the values of Music Index. Studio then tells you that it copies no tracks and no payment recipients.

### Add a feed by its address

Type the feed address in **Name or feed address**, for example `https://example.com/feed.xml`.
Select **Add This Address**. Studio adds that feed.
Feeds that you add this way are read-only until you connect the file host that holds them.

## From a file host folder

When you connect a file host or select **Find Other Feeds**, Studio searches its folder.
Studio does not examine folders six levels below the start folder. A notice lists a maximum of 20 of these folders.
To find their feeds, select **+ Add a File Host** and give the folder that holds the feeds.

In the found feeds list, "Same GUID" marks files with the same identity.
An app uses only one of these files. Studio selects one file from each group.
You can select a different file, but only one file from each group.

If you connected a file host, open the find sheet and select **Add from a File Host Folder…**.

1. If you have more than one file host, select it in **File host**.
2. Select a feed in **Feed files in this folder**. Studio lists the feed files that it finds, with the type.
3. Select **Add to Studio**.

If the file is missing from the list, select **The File Is Not in the List** when the button is available.
Type the path of the feed file in **Feed file**, for example `album/feed.xml`.
If the list has feeds you can add, use **Select from the List** to go back.

If the file is not a feed that Studio can read, Studio shows "This file is not a feed that Studio can read."

## From MSP 2.0 backups

Open the find sheet and select **Add from MSP 2.0 Backups…** to move your hosted feeds from MSP 2.0.

1. Select **Choose Backup Files**.
2. Select one or more .json files that MSP 2.0 saved.
3. Select **Import 1 Backup**, or the button that shows the number of selected backups.

Studio adds the feeds and keeps the edit tokens in your vault.
If you have no vault, Studio asks you to make one. See [Passphrase, unlock and lock](vault.md).

## Remove a feed from your collection

Open the feed. For a written release, select **Remove from Collection** in **Retire and remove** on the **Settings** tab.
For a read-only feed, select **Remove from Collection** on its page.
Studio asks you to confirm. The feed file on the file host does not change.

For a new release that Studio has not written, select **Discard the Release…**. Studio asks before it discards the release. Nothing on the file host changes.

## Read a feed again

On an editable feed page with a saved version, open the **⋯** menu. Select **Refresh** when it is available.
On a feed page that Studio cannot edit, select **Read Again**.
Studio reads the feed file from its address or its file host.
