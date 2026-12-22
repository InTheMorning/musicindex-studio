# Delete a feed file

Studio can retire a feed before it deletes the feed file. A retire asks Music Index to remove the entry.
Studio cannot examine Podcast Index. The entry can keep its last payment recipients after the file is gone.

## Open the options

1. Open the feed. Select **Settings**, then go to the section "Retire and remove".
2. Select **Delete from File Host…**. A sheet opens.
   - Select **Move the feed to a different file host** to move it.
   - Select **Take the feed out of the apps** to retire it.
   - **Delete the feed** shows only when Studio confirms that the removal can continue.

## Retire the feed

Studio shows three steps in the section "Retire and remove". The available actions appear on their steps.
While retirement is in progress, Studio checks Music Index when this page opens. To check again, select **Check Again** on step 2.
Keep the feed address after you delete the file. A different address does not restore the entry.

1. Select **Review** and write the change that hides the feed from apps. Until the write, step 1 says "Not written yet." Step 2 waits for step 1.
2. After the write, step 1 shows the write time if available. If the write sent a podping, step 1 also says "with a podping". While the page is open, Studio checks Music Index for up to 10 minutes after the write. Select **Check Again** to read the current answer. Studio cannot check Podcast Index.
3. When Music Index removes the entry, select **Delete the Feed**.

Wait until Music Index confirms removal before you select **Delete the Feed** on step 3.
Select **Stop Retiring** on step 1 to turn off the hide setting in the draft.
Review and write that change through the usual write flow.

## Delete the file

The delete sheet names the file host and path. It lists the files that Studio deletes and keeps.
Select **Also delete the audio and image files** to include those files in the draft.
Studio cannot delete a file on a server file host of the type "Upload it yourself", or on a site that renames files. For such a file host, the option is **Also include the audio and image files**.

If you include the audio and image files, open "Show the files" to select individual files. Use **Select All** or **Deselect All** to change the full selection.
Studio lists the files that stay. These files include pointer files and files that a different feed uses.

Type the feed title in the field. Type the same text as the title.
If the feed has no title, type its file name.
Select **Delete the Feed** to open Review. Examine the diff and write it to remove the file.

If Studio asks you to delete the files yourself, delete the listed files on your site. Then select **I Deleted These Files**.
Select **Cancel**, close the sheet, or press Escape to discard the delete draft.

After the write, Studio keeps the feed in the collection as read-only.
Select **Put the File Back**, examine Review, then write the draft to restore the file.
