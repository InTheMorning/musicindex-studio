# Start your artist page or label page

Studio shows the page **Welcome to Studio** when your collection has no feed.
Use this page to start your first artist page or label page.
Studio shows these start rows on the desktop and on a server.

## Choose how you start

Select a row on the Welcome page.

- **I make music** starts your artist page. Your releases go on it.
- **I run a label** starts your label page. Your artists and releases go on it.
- **I publish music for other artists** starts your publisher page. Your artists and labels go on it.
- **My music is online already** brings in music that is online. See [Add feeds that you already have](add-feeds.md).

## I used MSP 2.0

1. Select **Import the Backups** below the rows.
2. Select **Choose Backup Files** and select the .json files that MSP 2.0 saved.
3. Select **Import 1 Backup**, or the button that shows the number of JSON backups that Studio could read.
4. Select **Continue** after you read the import result.

Studio keeps the edit tokens from the backup files in your vault.
If you have no vault, Studio asks you to make one. See [Passphrase, unlock and lock](vault.md).
On a server, the vault exists from the sign-up. If it is locked, Studio asks you to unlock it.

## Start an artist page

1. Type your name in **Artist name**. Select **Continue**.
2. Select the file host that Studio uses for your files. Step 2 always shows.
   - On a computer with no file host, **Upload it yourself** is selected at the start. Studio starts with the folder `~/musicindex/pages`. The public address of the folder is optional.
   - On a server with no file host, **Try it here (temporary)** is selected at the start. Studio keeps your files for 7 days.
   - For a different type of file host, select its row in the menu labeled "File host". Fill in its fields.
   - If you connected a file host, select it in "Your file hosts". To connect one, select its type in "Add a new one".
3. Select **Make the Page**. For a new folder, Studio first shows a test of the folder. Select **Close**.
   Studio makes the draft of your artist page and opens it.

## Start a label page

Type the name of your label in "Label name". Select **Continue**, choose a file host and select **Next**.
In the third step, type your first artist's name. Select **Make the Pages** or **Skip for Now**.
If your label page has no releases or pages below it, it shows **Add an artist** and **Add a release**.

## Add your first release

An artist page with no releases or pages below it shows "Add your first release".
Select **Add a Release**. In the sheet, select **+ Make a new release**.
The new release sheet uses the same fields as the sheet on Overview. See [Make a new release](new-release.md).

Studio adds the new album to the releases of your artist page.
When your artist page has releases, this row does not show. Select **+ Add release** at the end of **Releases** to make the next album.

## Review and write your first pages

Studio does not write to the file host when it makes a draft.
To write your new pages to the file host, follow these steps.

1. Select **Review** in the toolbar.
2. Read each change.
3. Select **Write to the File Host**. For a file host of the type "Upload it yourself", the button can be **Write to the Folder** or **Upload It Yourself…**.

The first write of an artist page and of its album goes through **Review**.
For more about this step, see [Review and write your changes](review-and-write.md).

## Placeholder GUID

Studio uses the public address to make the GUID of a new feed when the file host gives that address.
A new feed in a folder with no public address gets a placeholder GUID.
The feed facts show the placeholder and its cause.

You can write a feed with a placeholder GUID to its folder.
To set the GUID from a public address, give the folder a public address in **File hosts**. Or move the feed to a file host with a public address.
Studio then sets the GUID, and it changes the links between your pages.

## Placeholder address

A file in a folder with no public address has no public address.
Studio gives the file a placeholder address. It starts with `pending:`.
The track page then shows the text "Studio cannot make the address of this file yet."
If Studio has the file, the player can play it from Studio.

When the feed gets a public address, Studio replaces the placeholder address of each file that it can find.
It does this in the same step as the GUID. You then write the changed draft in **Review**.

## The temporary area on a server

The temporary area is a folder in your user folder on the server.
It has no public address, so each feed in it gets a placeholder GUID.

Studio deletes the files of the temporary area 7 days after the last write.
Your feeds and their drafts stay in your collection.
After the deletion, each feed in the area shows this text: "The temporary area has expired. Move this feed to a real file host."

To keep your pages, follow these steps.

1. Add a file host with a public address in **File hosts**.
2. Open each feed of the expired area.
3. Move the feed to the new file host. Then write it through **Review**.

An account can have one temporary area. Move the feeds out of the expired area before you remove it in **File hosts**.
Then you can make a new temporary area.

## Move from a different server

On the desktop, select **Import an Account** below the Welcome rows. On a server, import when you make the account.
Use this import to move an account from a different server or to move Studio from a different computer.
