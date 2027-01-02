# Podcasts

Studio edits a podcast on a file host that Studio can write.
Open **Podcasts** in the Catalog to find your podcasts.
In Overview, select **All** to see **Podcasts**. If there are playlists, **Podcasts** comes after them.

## Make a podcast

1. In Welcome, select **I make a podcast**. In Overview, select **Add**, then **Podcast**.
2. Type the podcast name and author.
3. Select a file host.
4. Examine the path in **Feed file**.
5. Select **Make the Podcast**.

Studio opens the podcast draft. You can write it before you add an episode.

## Edit the podcast

The first tab has the title, author, artwork, description, website, categories, show type, and explicit value.
Select **Add a Category**. Then select a category and, if applicable, a subcategory.
In **Show type**, select **Episodic** or **Serial**.
If the feed has no show type, Studio shows **Episodic**.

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
Use **More** to set the episode number, season number, season name, and episode type.
Set an integer of 1 or more. To remove the number, clear the field.

Select **Add an Episode** to add an episode from an audio file on your computer.
If the audio file is online, select **The Audio Is Already Online** and give its address.
With more than 20 episodes, use **Search episodes** to find an episode by title.
Select **Remove the Episode** at the end of the episode page to remove it from the draft.
Before you write the draft, select **Undo** to cancel the removal.

If you select the podcast recipients, Studio removes the song payments of the episode.
The confirmation shows how many song payments or time splits Studio removes.
A time split sends payments to other recipients for a part of the episode. A song payment is a time split for a song.
Studio keeps the episode GUIDs and the sequence of the episodes in the feed.
The editor has no controls for chapters, chapter images, or song payments.
Studio omits podcast episodes from **My Releases** in the playlist track picker.

## Change recipients and credits in many feeds

Use the operations in **People** or **Recipients** to change the selected feeds.
Studio includes the recipients and credits of episodes in these operations.
Examine the changed episodes in **Review** before you write the feeds.
Studio keeps the song payments of each episode.

## Use a file host

A podcast without a connected file host is read-only.
Move it to a file host that Studio can write before you edit it.
Use the move instructions from your podcast host.
Make sure that the old feed address still gives the feed.
Keep the feed GUID and each episode GUID during the move.

Connect the destination file host in Studio.
Then add the podcast from its folder on that file host.
See [Connect a file host](hosts.md) and [Add feeds that you already have](add-feeds.md).
