# Start Studio on your computer

This page is for Studio on your computer.
The desktop app opens Studio in its own window. The program `studio-desktop` gives you an address to open in your web browser.

On a server, you do not start Studio. You open the address of the server and sign in.
See [Sign in to a Studio server](sign-in.md).

## Start the app window

The desktop app opens Studio in its own window. It does not use your web browser.
The GitHub Release has an installer for each system. The Windows and Linux installers have no code signature. The macOS files of 0.1.0-rc.43 and of each earlier release also have no signature. Each subsequent release has macOS files only when they are signed and notarized. See [Start Music Index Studio](../runbooks/install-desktop.md) for the steps on macOS and Windows.

- Linux: install the DEB or the RPM, or run the AppImage.
- macOS: open the DMG and move Music Index Studio to Applications.
- Windows: open the MSI.

You can also start the app from the source code:

```sh
cargo run -p studio-desktop-app
```

By default, the app uses the same collection as `studio-desktop`. The app opens its window without asking you for a token.
Links to other web sites open in your web browser.
A download goes to your Downloads folder, and the app shows the name of the file.

If your desktop has a tray, Studio asks what to do the first time you close the window. Select **Keep in Tray** or **Quit on Close**.

To change this selection, open **Settings**, then **General**. Change "When I close the window", then select **Save**.
A connected app can only write while Studio runs.
If your desktop has no tray, closing the window quits Studio. On i3, run a tray bridge such as `snixembed` to show the icon.

Select the tray icon to open the window. Right-click it to open its menu.
Select **Open Studio** in the tray menu to show the window again.
Select **Quit** in the tray menu to stop Studio.
When you start the app a second time, it shows the first window.
If a different Studio uses the same data folder, the app shows "Studio is already running." and stops.
This also applies to `studio-desktop`. Only one Studio can use a data folder at a time.

## Start the program in a browser

The archive contains the program that gives you the address to open in your web browser.
A GitHub Release can give an archive for Windows, macOS or Linux.
The archive has the file `START-HERE.md`. It gives the steps to start Studio from the archive.
See [Start Music Index Studio](../runbooks/install-desktop.md).

1. Extract the full archive into a folder that you can keep.
2. On Windows, open `studio-desktop.exe`.
3. On macOS or Linux, open a terminal in that folder and run `./studio-desktop`.

You can also start Studio from the source code with this command:

```sh
cargo run -p studio-desktop -- --data-dir .studio-dev/data
```

Studio prints its version, its data folder and its address. The address looks like this:

```text
http://127.0.0.1:PORT/#token=...
```

1. Copy the full address. Include the text after `#`.
2. Paste the address into your web browser.

Studio shows the Studio page. Keep the terminal open while you use Studio.

## Why the address has a token

The token is a long secret code.
Open the full address with the token in a new browser session. Studio keeps the token for that browser session.
If the browser session has no token, Studio shows "Open Studio from its address".
Copy the full address from the terminal again.

By default, Studio tries port 42069 at each start. The same port lets the browser keep the settings of Studio, such as the theme.
If a different program uses port 42069, Studio prints a line and uses a free port for that start.
The browser uses its settings for that port. If it has none, Studio uses the default settings.

Studio makes a new token each time that it starts.
After you stop and start Studio, copy the new address.

## Choose where Studio keeps its data

The option `--data-dir` sets the folder for the vault and the collection.
If you do not use it, Studio uses the data folder of your operating system:

| System | Default folder |
| --- | --- |
| Windows | `%LOCALAPPDATA%\musicindex-studio\data` |
| macOS | `~/Library/Application Support/musicindex-studio` |
| Linux | `$XDG_DATA_HOME/musicindex-studio`, or `~/.local/share/musicindex-studio` |

This folder holds each collection in `collections/`. The first start of a version with collections moves your data to `collections/main/`. `--data-dir` opens its folder as one collection, and Studio does not move that folder.

On macOS, an earlier Studio kept its data in `~/.local/share/musicindex-studio`.
If only that folder has data, Studio continues to use it.

You can also use these options.

| Option | What it does |
| --- | --- |
| `--port N` | Sets the port. Use `0` for a free port. Without this option, Studio tries port 42069 first. |
| `--musicindex URL` | Uses a different Music Index address. The default is `https://api.musicindex.org`. |
| `--podcastindex-hub URL` | Sets the hub that gets the announcements after a write. |
| `--version` | Prints the version of Studio and stops. |
| `--help` | Prints the options and stops. |

## Use the computer keyring

A new vault selects **Unlock on this computer**.
With **Unlock on this computer** selected, Studio uses the computer keyring at startup and after a timed lock.
The setting applies to each collection on this computer.
An export and a new recovery key need no passphrase question with the computer key.
A new passphrase and the removal of an unlock method need a recent passphrase or recovery unlock.
If the keyring cannot open the vault, Studio asks for the passphrase.

Studio keeps the device ID and the start setting in `device.json`, in the folder of `collections.json`.
With `--data-dir`, Studio keeps `device.json` in that folder.
See [Passphrase, unlock and lock](vault.md).

## Keep a full library on your computer

Studio on your computer keeps a library folder. This folder holds the audio files and the images of your releases.
A server can keep no audio and no images. Then your computer holds the full library.

1. Connect the same file hosts in Studio on your computer. See [Connect a file host](hosts.md).
2. Add the feeds that you want to keep. See [Add feeds](add-feeds.md).
3. Open a release. Select the tab **Files**.
4. Select **Download All** to download each file that is not in the library.
5. Select **Stop All** to stop the downloads.

You can also select **Download** for one file.
To keep a file from a server, select **Download to This Device** on that server.
See [Manage the files of a release](release-files.md).

## Move Studio to a different computer

Studio can make one file with your feeds, drafts, versions, people and vault.
A person who has this file can read your feeds, drafts, versions and People list. Your passwords and keys stay locked in your vault. Keep this file private.

### Export a collection

1. Open **Settings**, then **Data**.
2. In **Collections**, select **Actions** for the collection, then **Export…**.
3. Read the facts. If "Include the audio and images" shows, clear it to export without those files.
4. Select **Export Collection**, and keep the file that Studio downloads.

With `studio-desktop`, open **Settings**, then **Data**. In **Move Studio**, select **Export Studio**.

### Import into the desktop app

1. Open **Settings**, then **Data**, then **Collections**.
2. Select **Import an Account File…**. Give the collection a name and select **Make and Open**. Studio opens the new collection.
3. Select **Import an Account** on the Welcome page.
4. Select **Select the File**, and select the exported file.
5. Read the facts. Open the vault with its passphrase or recovery key.
6. Select **Open and Import**.

### Import with `studio-desktop`

Use `--data-dir` with a new folder. Import is possible only while the collection has no feed.

1. Open **Overview**.
2. Select **Import an Account**.
3. Select **Select the File**, and select the exported file.
4. Read the facts. Open the vault with its passphrase or recovery key.
5. Select **Open and Import**.

Studio then has your feeds, drafts, versions, people, vault and connected apps.
The import changes no feed and writes nothing to your file hosts.
If the data folder has a vault, Studio can ask you to unlock it again before the import.
If the collection has a feed, Studio shows "This collection has feeds. Import into a new collection or a new data folder."

## Collections

The desktop app can keep many collections. Open **Settings**, then **Data**, then **Collections**.

- **New Collection…** starts an empty collection. Set up its vault and passphrase when Studio first needs a secret.
- **Copy…** makes a copy with the same file hosts and the same passphrase. Select **Actions** for the open collection, then **Copy…**. A write from the copy changes the real feed. Use a copy with care.
- **Import an Account File…** opens the sheet to name and make a new collection. Select **Import an Account** on the new collection's Welcome page.
- **Open** restarts Studio on that collection. If a write runs, Studio asks first, as **Quit** does. The computer keyring opens its vault when the collection has the computer device wrapper.
- **Delete…** removes the local files of a collection. Nothing changes on a file host. You cannot remove the open collection. You can remove the main collection when a different collection is open.

Only the open collection runs. A connected app can write only to it, and its queued announcements wait until it opens. When more than one collection exists, the left panel shows the open collection name.

## Stop Studio

For the app window, select **Quit** in the tray menu.
You can also close the window when **Quit on Close** is selected.
For `studio-desktop`, press Ctrl+C in the terminal.
If Studio asks about a write that runs, you can wait for it to complete before you stop the app.
Your saved drafts stay in the collection.

## Next step

[Set up Studio for the first time](first-run.md).
