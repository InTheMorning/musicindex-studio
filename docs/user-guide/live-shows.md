# Live shows

A live show is an item in an album feed or a podcast.
Apps use it to show that you play live and to link to the stream.
You can start and end a show in Studio, or let a connected app do it. See [Connected apps and feed grants](connected-apps.md).

## Make a show feed

You can add a live show to an album feed or a podcast on a connected file host.
See [Podcasts](podcasts.md).
To keep your shows in their own feed, make a show feed.

1. On **Overview**, select **+ Add**, then select **Show**.
2. Select the file host in **File host** if you have more than one.
3. Type the name in **Show title**.
4. Type the name of the artist in **Artist name**.
5. Select **Make the Show**.

Studio gives the feed file from the title. To change it, open the row **Feed file**.

Studio opens the show feed on **Release**. Select **Live Shows** to add a live show.

## Add a live show

1. Open the feed.
2. Select the tab **Live Shows**, then select **+ Add a Live Show**.
3. Type a **Title**.
4. Select a **Start time**.
5. Select **+ Add the Show**.

Studio opens the page of the show. The tab **Live Shows** lists the show with its status.
The section **Connected apps** on that tab holds feed grants and granted writes.

## The page of a show

| Section | What it holds |
| --- | --- |
| Status | The status: "Planned", "Live now" or "Ended". It also lists the problems of the show. A problem in red stops a write. A warning in orange does not stop it. |
| Show | **Title**, **Description**, **Start time**, **End time** and **Image address**. Select **Choose…** to pick an image file. |
| Stream | **Stream address**, **Stream type** and **Check Stream**. It shows for each status. |
| Content links | **Add a content link**. Each link has **Link address** and **Link text**. |
| Live value | **Socket.IO address** and **Music Index address**. Remove the text from a field to remove its value. |
| Payments | Recipients for this show. |
| More | **Identity** shows the show GUID. |

Studio writes the Socket.IO value first, then the Music Index value.
Other protocols follow in their draft sequence.
Each other protocol has a row with its address and **Remove**.
A Music Index value without a Socket.IO value shows a warning at **Socket.IO address**.
Podcasting 2.0 apps use only the Socket.IO address.

When you type a complete **Music Index address** and **Socket.IO address** is empty, Studio fills **Socket.IO address**.
You can replace the filled address with an address on a different server. Studio does not change an address that is there.
A Music Index address with no event ID shows a warning. An example of the correct form is `https://api.musicindex.org/v1/liveitems/EVENT_ID`.

A show needs a start time and a stream.
The stream needs a **Stream address** and a **Stream type**.
Apps play the stream, so Studio does not write the show without it.
When the stream address ends in a known extension, the stream type must agree with it.
For example, an address that ends in `.m3u8` needs `application/x-mpegURL`, and an address that ends in `.mp3` needs `audio/mpeg`.

**Stream type** is a menu: HLS, MP3, AAC, M4A, Ogg, DASH and **Other…**.
Select **Other…** to type a different type.
A type that is not in the menu shows as **Other…** with its text.
Studio fills the type from the extension of the address, until you select a type yourself.

When a save changes a live show, Studio also writes its stream as an alternate enclosure of the show. Apps that read alternate enclosures find the stream there. You do not edit this value.
A type that is in the draft when you open the page counts as selected.

## Check the stream

1. Enter the **Stream address**.
2. Select **Check** adjacent to **Check Stream**.
3. Read the line below the button.

Studio reads the stream for at most 8 seconds. This check makes no write to the file host.
For a live stream, the line shows "Live", the type or "type not given", and the check time.
The check also fills the type, until you select one yourself.
When you selected a type, and the stream server sends a different type, the line also shows a warning in orange. Select **Use** and the name of the type to use the type of the server.

When the stream is not live, the line shows the cause in orange.
A recording is not live. For example, an HLS playlist with an end marker, a DASH file that is not dynamic, or an audio file with a known length.
A server on the internet cannot read a stream in a private network.

Studio shows "This show has no start time." in "Show". It shows "This show has no stream address." in "Stream".

A content link is recommended. It gives a page for a person, for example a web player or a chat room.
When the show has no content link, Studio shows "This show has no content link." in "Content links".
This warning permits a write.

## Go live and end the show

1. Open the page of the show.
2. Select **Go Live**.
3. Studio checks the stream. Then it changes the draft and opens the review sheet.
4. Follow the steps in **Review** to write the feed.

When the stream is not live, Studio refuses **Go Live** and the draft does not change.
The status section shows "Studio cannot go live, because the stream is not live", and the cause.
Start the stream and select **Go Live** again.
A connected app that starts the show through a grant gets the same check and the same refusal.
**End the Show** has no check. A write of the feed does not check the stream.

When the show is over, select **End the Show** and write in the same way.
Neither button changes the file host until you write.
See [Review and write your changes](review-and-write.md).

## Plan the next show

When a show has ended, you can use it to plan the next one.

1. Open the page of the ended show.
2. In "Status", select **Plan the Next Show…**.
3. Change the **Title**.
4. Select a **Start time**.
5. Select **+ Add the Show**.

Studio opens the page of the new show. Its status is "Planned", and it has its own GUID. The ended show does not change.
Studio copies the description, explicit mark, images, stream, credits, content links, support links, license and payments.
It does not copy the live value addresses, because each show has its own. Type them in "Live value".
It also does not copy the payment time splits, because they follow the time of the ended show.

## Before a show with a grant

When you give a grant to a connected app, the app starts and ends the show for you.
See [Give a feed grant](connected-apps.md#give-a-feed-grant).
Studio refuses a granted change while the feed has a draft with changes.

1. Before the show, write or discard each draft of the feed.
2. Open **Review**. Write the feed, or select **Discard the Draft** to discard.

While a grant is in effect and the feed has a draft with changes, each page of the feed shows a notice.
It names the app, for example "The feed grant of {app} cannot be used while this draft has changes".
Write or discard the draft. Then the app can change the live shows again.

For the cases in which Studio refuses a granted change, see [What a feed grant allows](connected-apps.md#what-a-feed-grant-allows).

## Add the recording

A live show has no recording. An ended show keeps its stream address, its times and its status.
To give the recording to listeners, add it as a track of a release.
See [Add, import and change tracks](tracks.md#add-tracks).
