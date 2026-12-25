# Find and open a release

## The pages of Studio

Studio has a left panel with these entries:

- **Overview**
- The **Catalog** tree of publisher, label and artist pages
- **Inbox** (at the bottom)
- **People** (at the bottom)
- **File hosts** (at the bottom)
- **Settings** (at the bottom)
- **Lock Studio** (at the bottom, when the vault is open)
- **Unlock Studio** (at the bottom, on a server with a locked vault)

Studio starts on **Overview** in a new session. After a reload, Studio can show the page that was open.

## Inbox

Select **Inbox** to see links that wait for your side.
The count shows the links in **To confirm**.
Select **Refresh** to read the links again. The page shows the time of the last read.

Select **Accept** to examine the two sides of a link.
Keep the roles that you want. Then select **Review in 1 Feed** or **Review in N Feeds**.
Studio adds your side to each draft and opens Review for each changed feed.
Review shows each change before you write it.

Select **Decline** to move a link into **Declined**. This changes no feed.
Select **Show Again** in **Declined** to show a declined link in **To confirm** again.
When your feed already has a page for the same role, the row has no **Accept**.

A person feed can also list one of your releases.
Accept that link only if the feed is the feed of the person that you credit.
Studio then links your credit to that feed. No payment changes.

The section **Waiting for the other side** lists links that your written feeds have.
Each link waits for the other feed to confirm it.
A request shows its way and date below the link.
The closed fold **Confirmed** keeps confirmed links and their dates for 30 days.

Select **Ask to Confirm…** to open the sheet "Ask {name} to Confirm".
The menu **Way** shows the contact ways of the other feed.
With **Email**, select **Open an Email** to open your mail app with the request text.
With **Website**, select **Copy**. Select **Open the Website** to open the website.
Studio records the request date when you select one of these buttons.

With **Nostr**, the sheet shows the sender page, the sender key and the receiver key.
Select **Send the Request** to send the fixed text.
For a release, Studio uses the key of its Publisher page.
For a page, Studio uses that page's key.
The vault or a connected signer must hold its secret.
When Nostr is not available, the sheet gives the cause if the other feed has a key.

After a send, the row shows "Asked by Nostr" and the date.
You can select **Send Again** after 7 days.
Before that date, the sheet shows when you can send again.
Studio reads no Nostr message for the Inbox.

With **Music Index**, their Inbox shows the link. Music Index does not name you.
Select **Close**.

## The Overview page

The page shows each album and each playlist in your collection as a tile.
The tiles can appear under a label, artist or curator page name. Select the name to open that page.
Each tile shows the cover and title. If a date is available, the tile shows it. To open a release, select its tile.

Above the groups, a line gives the counts. Notices tell you, for example, that a release has no artist page or that pages are not written. Select a notice to open its list.

A notice also shows when feed files in your collection have the same GUID.
Select it to open "Files with the same GUID". Keep the file that apps use.
Select **Remove from Collection** for the other files and confirm each removal. Studio does not erase them from the file host.

### Find a release

Type in **Search the collection** to find a release by its title or by the name of its artist, label or curator page.
Select **Releases** or **Playlists** to limit the tiles. Select **All** to include podcasts.

### An empty collection

A collection with no feeds opens the Welcome page.

## The levels of your artists and labels

Studio uses "Publishers", "Labels", "Curators" and "Artists" as Catalog headings.
A label shows below a publisher feed when the two feeds share a release.
An artist shows below a label for the same cause. An artist on two labels shows below each label.
The first role of a feed gives its level. Thus an artist feed that also has the role label is on the level of an artist.
Studio uses "No role" for a page without a role that has a Catalog heading.

Each feed in the left panel shows its cover. A feed with no cover shows the covers of its releases in the shape of the logo. The dot on the corner of the cover gives the type of the feed.

Select a publisher, label or artist page in the Catalog to open it. Use the arrow on a Catalog row to show its child pages or playlists.

In the wide layout, select **Catalog** in the release outline to go back to the page that opened the release.

## The releases of an artist or a label

The page on the right shows the releases of the feed that you selected.
The line below the title shows each role of the feed.

The releases follow the sequence of the page. To move an entry, use its menu on a writable page with two or more entries.

A release of two feeds shows on the page of each feed. The row names the other feed, for example "Also on Some Label". The row does not name a feed above or below the feed of the page.
Select **Artist Page** or **Label Page** to edit that page.

**No artist yet** lists the releases that have no artist page.
The list groups releases by artist name. The search limits the releases that each group step changes.
Open **Add to an Artist Page** for the group. Select **Make an Artist Page** to make a page and add the releases. To use an existing page, select its name in the menu.
A read-only release stays in the group, because Studio cannot write it.

**Podcasts** lists podcast feeds. See [Podcasts](podcasts.md).
**Other feeds** lists feeds that Studio does not edit. Their page shows only the facts of the feed.
To add a link, see [Artist and label feeds](artist-and-label-feeds.md).

## The outline of a release

When you open a release, the left panel shows its outline.
The outline lists the content of the release.

For an album, the outline has its title, one entry for each track, and **Add tracks**.
An artist or label feed opens its page directly. A playlist has its title in the outline.

Select the title to open the page of the release. The page has tabs:

- A music release has **Release**, **Live Shows**, **Payments**, **Credits**, **Files** and **Settings**.
- An artist or label feed has **Artist** or **Label**, **Payments**, **Credits**, **Files** and **Settings**.
- A playlist has **Playlist**, **Tracks**, **Payments**, **Files** and **Settings**.
- A show feed has **Release**, **Live Shows**, **Payments**, **Credits**, **Files** and **Settings**.
- A podcast has **Podcast**, **Live Shows**, **Payments**, **Files** and **Settings**.

In a narrow window, the tabs are one row. Move the row sideways to see each tab. The menu **⋯** at the end of the name of the feed opens the outline. A track page has five tabs: **Track**, **Credits**, **Lyrics**, **Payments** and **More**.

Use the back button to go back to the list.

## The toolbar

For an editable feed, the toolbar stays at the top of the page.
It shows the draft state, the buttons **Undo** and **Redo**, the button **Versions** and the button **Review**.

| Draft status | Meaning |
| --- | --- |
| Loading… | Studio loads the draft. |
| Saving… | Studio saves your changes. |
| Saved, not written | The draft has changes that you did not write. |
| No edits in Studio | The draft has no edits in Studio. |
| Not saved | Studio could not save the draft. |

See [Review and write your changes](review-and-write.md).

To see fewer controls, select **Settings**, then **Quieter editor bar**, then **Save**. **Undo**, **Redo** and the draft status then show only when there is a change. **Versions** moves to the menu **⋯** of the page.

The back and forward buttons are at the left of the title.
They move through the pages that you opened.

## A narrow window

When the window is 760 pixels wide or less, Studio shows one page at a time. In a new session, it opens on **Overview**.
Select the back button to go to the first page.
The first page lists **Overview** and the top artists and labels.
It also lists **Inbox**, **People**, **File hosts**, **Settings** and **Lock Studio**. On a server with a locked vault, it shows **Unlock Studio**, not **Lock Studio**.
On a phone, select a release to open its page directly. Open **⋯** at the end of the name of the release. Select **Tracks and Sections** for an album or **Sections** for a playlist or podcast.
Use the back button to go back.

## Changes in the library folder

Studio can find a difference between the library folder and its records.
For example, you change an image file with a different tool.
Studio then shows the number of changes in the library folder.
Select **Show** to open the **Files** page of the first release. See [Manage the files of a release](release-files.md).
A small mark on a release shows that its folder changed.

## UI scale

Select **Settings**, then find "UI scale", to make Studio smaller or larger on this computer. With touch, Studio follows the size of your device.

## Light and dark theme

Use the sun and moon button in the left panel to change the theme.

## Your account on a server

On a server, the Settings page has the panel **Account**.
Use it to add a passkey, to sign out and to delete the account.
See [Your account on a server](account.md).

To open Studio from the home screen of a phone, see [Add Studio to the home screen](home-screen-app.md).
