# Podcasts

Studio edits a podcast on a file host that Studio can write.
Open **Podcasts** in the Catalog to find your podcasts.
In Overview, select **All** to see **Podcasts**. If there are playlists, **Podcasts** comes after them.

## Edit the podcast

The first tab has the title, description, image, and website.
The tab **Payments** has the payment recipients and support links.
Select **Review** to examine your changes before you write them.
See [Review and write your changes](review-and-write.md).

## Live shows

The tab **Live Shows** lists the live shows of the podcast.
You can add a live show, change its fields, and start or end it.
A connected app can make, change, start, end and delete permitted live shows with your feed grant.
Approve or remove the feed grant in **Connected apps** on the tab **Live Shows**.
The show has fields for a Socket.IO address and a Music Index address.
See [Live shows](live-shows.md) and [Connected apps and feed grants](connected-apps.md).

## Episodes

The section **Episodes** lists the episodes, newest first.
Select an episode to edit it.
Use **Episode** to edit its title, artwork, description, publication date, explicit value, and files.
Use **Credits**, **Transcript**, or **Payments** to edit those parts of the episode.
Use **More** to see the episode number and edit the season.

If you select the podcast recipients, Studio removes the song payments of the episode.
The confirmation shows how many song payments Studio removes.
Studio keeps the episode GUIDs and the sequence of the episodes in the feed.
Studio has no controls to add or remove episodes or to edit chapters, chapter images, or song payments.
Studio omits podcast episodes from **My Releases** in the playlist track picker.

## Use a file host

A podcast without a connected file host is read-only.
Move it to a file host that Studio can write before you edit it.
Use the move instructions from your podcast host.
Make sure that the old feed address still gives the feed.
Keep the feed GUID and each episode GUID during the move.

Connect the destination file host in Studio.
Then add the podcast from its folder on that file host.
See [Connect a file host](hosts.md) and [Add feeds that you already have](add-feeds.md).
Studio does not make a new podcast in this phase.
