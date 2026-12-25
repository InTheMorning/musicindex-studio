# Add, import and change tracks

Open a release. The outline lists the tracks.
Studio sets the track numbers from the order of the tracks.
It does not change the publication dates.

## Add tracks

Use this method to add audio files from your computer.
Studio puts the files in the release folder. It sends them to the file host when you write.

1. Select **Add tracks** in the outline or on the release page.
2. Select **+ Choose Music and Image Files**. You can select many files.
3. Studio reads each file in turn. Each row shows the file name and a state: "Waiting to send…", "Sending…", "Track ready" or "Image ready".
4. Check the facts of each track: **Title**, **Track number** and **Duration**.
5. For an image, use **Use for** to select **Cover image**, a track, or **Not used**.
6. Select **+ Add N Tracks**. If you only chose a cover image, select **+ Add the Cover Image**.

Studio sends each file in parts with a maximum size of 8 MiB. The row shows the percent that Studio sent.
If a part fails and a retry can help, Studio makes a maximum of three retries. During the retries, the row shows "A part failed. Trying again…".
If the page closes during a send, open **Add tracks** again and select the same file.
Studio continues from the first part that it does not have.

Studio adds the tracks in the order of their track numbers.
Files with no track number come after them, in the order that you selected them.
The first image becomes the cover image if the release has no image.

Studio accepts MP3, M4A, FLAC, OGG, Opus and WAV audio files.

- A WAV file: Studio makes an MP3 file and a FLAC file. Each app plays the MP3 file. An app that offers a choice can also play the lossless FLAC file.
- A FLAC file: Studio makes an MP3 file. The track keeps the FLAC file as an alternative.
- A GIF image: Apple Podcasts asks for JPEG or PNG art. Other apps show the GIF image.

If you reuse a file that is on the file host, the row says "On the file host already".
To remove a row, select **Remove**. To close the sheet, select **Cancel**. Studio then removes the files that it sent.

Studio can show these errors:

- "Studio does not read this kind of file."
- "A file with this name exists on the file host already."
- "This file host has no public address. Give it one in File hosts."

## The audio is already online

Use this method when the audio file is already on a web server.
Studio does not keep the file.

1. Select **Add tracks** in the outline or on the release page.
2. Select **The Audio Is Already Online**. The sheet "Add a track from an address" opens.
3. Type a **Title** if you want.
4. Type the web address of the audio file in **Audio file address**. Studio asks the file host for the size and the type.
5. Examine the row **Properties**. Its summary shows the size and the type. If Studio could not find them, the row opens. Select **Advanced**, read the warning and select **Edit Values**. Then type **Audio file size in bytes** and **Audio file type**.
6. Select **+ Add the Track**.

To go back to the files on your computer, select **Choose Files from This Computer**.

## Edit a track

Select a track in the outline or on the release page.
The track page has five tabs: **Track**, **Credits**, **Lyrics**, **Payments** and **More**.
Select a tab to show its section.

- **Track** has two blocks, each with its heading above the fields. **This track** has **Title**, **Artwork**, **Description** and **Publication date**, in that sequence.
  Select the date with the date picker. Select the local hour and minute with the two menus.
  **Files** has the audio address, player and **Properties**, then the music video.
- **Credits**. Select **Use the release credits** or **Credits for this track**. Support links are also here.
- **Lyrics**. Select **Add a lyrics file**.
- **Payments**. See [Value routes](value-routes.md).
- **More**. **Explicit** and **Identity** are here. **Identity** shows the track number and GUID.
  Studio gives a GUID when it saves a new track.
  - **Disc** is in **Identity**, with the mark **Experimental**. Studio writes the disc as `podcast:season`. The Podcasting 2.0 namespace defines that element for the seasons of a podcast, so apps can show it as a season.

The duration is in **Properties** on the tab **Track**.
Type minutes and seconds, for example `4:21`, or hours, minutes and seconds, for example `1:02:03`.

The two arrow buttons in the header open the track before and the track after this one.

## Replace the audio of a track

1. Open the track page.
2. Select **Choose…** adjacent to **Audio file address**.
3. Select a source in the sheet: **This Release**, **File Hosts** or **This Computer**.
4. Select the new audio file.

You can also open **More** on the track row and select **Replace the Audio File…**.
You can also drop one audio file on the field.

The track keeps its GUID. Studio changes the audio properties and can replace alternative audio files.
A file from **This Computer** goes in the release folder.
A file from **This Release** or **File Hosts** is not copied. Studio uses its public address.

Studio reads the duration from a file that you select from **This Release** or **File Hosts**.
If Studio cannot read it, **Properties** opens and tells you. To type it, select **Advanced**.

When the file host keeps file names, the replacement can keep the address of the file from before.
Review shows a warning before Studio replaces the file at that address.
For a deletion, Review lists the file. Studio does not delete a file that a different feed uses.
Select **Undo** in Review to keep a file that Studio would delete.
See [Review and write your changes](review-and-write.md).

### The audio section

The audio section shows the address with **Choose…**, then a player, then the disclosure **Properties**.
The player plays the file when you press play.
**Properties** starts closed when the size and type are correct. Its summary shows the known size, type and duration.
Open it to read each value. Studio reads these values from the audio file, so you usually do not change them.

To change a value by hand, select **Advanced**, read the warning and select **Edit Values**. A wrong value stays in your feed, and apps can show the wrong length or fail to play the file. To change the values safely, select a new audio file.

Select **Lock Values** to show the values as text again. Your edits stay in the draft.

**Properties** opens if the size or type is missing or has an error. It also opens if a duration read fails.
The notice names the values that Studio could not read. Select **Advanced**, then **Edit Values**, to show the fields.

## Change the order or remove a track

On the release page, drag the handle of a track row to move the track.
You can also open **More** and select a move.
On the track page, select a number in **Position** at the bottom, adjacent to **Remove the Track**.
Studio then sets the track numbers again.

**Remove the Track** does not ask you to confirm.
It removes the track from the draft.
Use **Undo** in the toolbar to put the removed track back in the draft.
