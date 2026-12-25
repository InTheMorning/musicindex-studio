# Artist and label feeds

An artist feed lists the releases of an artist. A label feed lists the releases of a label.
Each release can link back to its artist feed or its label feed.
Studio keeps both links correct when you add or remove a link.

In RSS, the two types of feed have the medium `publisher`. Studio shows each role of the feed, for example **Artist** or **Artist · Label**. The dot has the color of the first role.

A feed can have more than one role. The sequence is artist, label, hosting, curator, producer, host, author, network and sponsor. A curator makes playlists.
With no links, the dot is hollow until you select the roles in **Role**. With links, the dot is solid when the two feeds give the same role. A feed with no role shows **Feed** with a hollow dot.

## Make an artist feed or a label feed

You need a file host. Without a public address, Studio gives the feed a placeholder GUID. See [Connect a file host](hosts.md).

1. Select **Overview**, then **+ Add**, then **Artist** or **Label**.
2. Select the file host in **File host** if you have more than one.
3. Type the name in **Name**.
4. Under **Role**, select **Artist**, **Label** or **Publisher**.
5. Select **Make the Page**.

Studio uses the name to set the feed file path. To change it, open the row **Feed file**.

Studio opens the new feed as a draft.
Select **Review**. Follow the steps to write the feed file. See [Review and write your changes](review-and-write.md).

## The pages of the feed

The tabs are **Artist** or **Label**, **Payments**, **Credits**, **Files** and **Settings**.

The page **Artist** or **Label** has these sections:

- **Artist** or **Label**. Fields include **Title**, **Name**, **Description**, and **Website**. Open **Artwork** to change the cover image or select an image file. See [Edit the album details](edit-album.md).
- **Releases**. The releases of this artist or this label.
- **Role**. Select **Artist**, **Label**, **Publisher** or **Custom**. **Custom** shows a check box for each role. Select one or more roles.
  - When Studio finds the roles in the feed, it names them. Select the roles to keep them.
  - On a read-only feed, connect the folder that holds the feed in File hosts before you change the roles.

## Add a value route or a funding link

1. Open the artist feed or the label feed.
2. Select **Payments** to add payment recipients and support links.
3. Select **Credits** to add people.
4. Select **Files** to manage the files of the feed.
5. Select **Settings** to add the license.
6. Examine the diff, and write the feed.

Studio does not put these recipients into the releases of the feed.

## Make a new release for an artist feed or a label feed

1. Open an artist page.
2. In **Releases**, select **+ Add release**. On a new artist page, select **Add a Release** at the top.
3. In the sheet, select **+ Make a new release**.
4. Type the title. **Artist name** starts with the name of the artist.
5. Select **Make the Release**.

A new label page with no release shows the row **Add a release**. Select it to make a release that the label puts out.

You can also select **Overview**, then **+ Add**, then **Release**. In the form, select the artist page in **Artist page**.

Studio adds the new release to **Releases** of the feed, and opens the page of the release.
This change also changes two drafts. Write both feeds through Review.

## Add a release of a different host to your artist feed

You can list a release that is not in your collection. Music Index must know the release.

1. Open the artist page.
2. In **Releases**, select **+ Add release**.
3. Type the title in **Name**.
4. Below "On Music Index", select the release.
5. Select the button that shows the number of releases to add.
6. Select **Review**, examine the diff, and write the feed.

This is a one-way link: your feed lists the release, but the release does not name your artist page.
The feed of the release does not change. Until its owner confirms the link, apps show the link as a claim.

Music Index reads your feed. Then the owner sees the link in the Inbox of Studio, and can accept it there.
The row of the release shows "Waiting for the owner". Select **Ask to Confirm…** to write to the owner by email, on the website or through Nostr.
Studio sends no message without this step.

## Add a release to an artist feed or a label feed

1. Open the artist page.
2. In **Releases**, select **+ Add release**.
3. Select the releases to add. Studio selects releases in "Same artist name" at the start.
4. Select the button that shows the number of releases to add.

The sheet also lists other releases with no artist page below "In your collection".
To change the artist page of a release, open **Artist and label** on the release.

On a label page, select **+ Link a Release**. Select a release in **Release**, then select **Add the Release**.

The list shows only releases from your collection that have a file host. A release is an album or a playlist.
A release that is not in your collection shows "Not in your collection". Other rows show other summaries.
Open the menu **More** of a release to move it, for example with **Move Up**. Select **Remove from This Page** to remove it.

A link changes two drafts: the draft of the artist feed or label feed, and the draft of the release.
Studio then shows a notice such as "Studio also changed the draft of ...".
Select the button in the notice to open that feed. Then examine the changes and write them.
Write both feeds to publish both sides of the link.

If the feed has no role, Studio asks you to select the role first.

## Add an artist or a label to a release

1. Open the album or the playlist.
2. On an album, select its artist page and label page in **Artist and label**.
3. On a playlist, use **Linked artist and label pages** to add or remove a page.

## Remove a link

Open the menu **More** on the release row. Select **Remove from This Page**.
If the other feed is in your collection, Studio changes both drafts.
If it is not, Studio only changes the open feed.

## An address with a space

A web address must not have a space, and some apps fail on it. A feed from a different tool can have such an address.

The list **Releases** names each address with a space. Select **Correct the Address** for one address or **Correct All N** for more.
The button changes each space to `%20` in the draft. Examine the change in Review, then write it.

