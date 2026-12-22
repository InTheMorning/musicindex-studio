# Check a feed

In the feed editor, find **Feed check**. Select **Show** when it is available.
In a narrow window, **Feed check** is one line above the tabs. Select the line when it ends with "›".
On a release page in a narrow window, first select the line of the list, such as "This release needs 3 things".

Studio does not change the feed when it checks it. Nothing changes until you select a button.

## Read the findings

Each finding has a row. Most rows show a level, a title and a cause. A row can have one or two buttons.

- **Notice**. Studio gives information about a problem. A button can repair it or show what you can do.
- **Question**. Studio needs input from you. A button can open the field or give you a choice.
- **Stops the write**. This finding prevents a write until you correct its cause.

A read-only feed has no file host. Studio disables the repairs that need a file host.

When Studio cannot read an address, the page says "Studio could not read this address." and gives the address.

## Read the Music Index findings

If a copy at a different address pays other people, Studio shows a **Warning**. Select **Show What to Do** to read the report. Copy it and send it to the operator of Music Index. Studio sends no report.

If Music Index reads the feed at a different address, Studio shows a **Notice**. Select **Show the Ways** for instructions. You can ask for a redirect or contact the operator of Music Index.

The line below the findings says when Music Index has not read your last write yet. This line is not a finding.

## Select a button

- **Add the Link** puts the public address in the self link. **Use the Public Address** corrects the self link or the new feed address tag. Studio first reads the public address. It changes the draft only when the feed there is this feed.
- **Use the https Address** changes an `http` address to its `https` address. Studio changes it only when the `https` address gives the same file.
- **Read the Size** reads the size of an audio file from its host and puts it in the track.
- **Read the Durations** reads the audio files of tracks with no duration and puts the durations in the draft.
- **Use the Release Date** gives the release date to the first track with no date. Each subsequent track with no date gets a date one second earlier than the preceding one.
- **Correct the Date** corrects a date that Studio can repair.
- **Open the Track** opens the page of the track.
- **Select a Language** opens the field **Language** in **Settings**.

Repairs to feed fields go to the draft. Open **Review** to see them. The feed file changes only when you write the draft.
If you do not want a change, change the field again, or discard the draft.

A row such as "1 track has no date" identifies tracks with no date.
A row also identifies a date that Studio cannot read.
If a support link has no address, a finding stops the write.
Type its address or remove the link.

## Check Again

Studio reads the addresses when you first open the feed in the editor. In the feed check sheet, select **Check Again** to read them again.
Use it after you change a file on a file host, or when Studio could not read an address.
