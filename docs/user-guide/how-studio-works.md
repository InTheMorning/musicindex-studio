# How Studio works

Read this page first. The other pages use these words.

## Feed

A feed is an XML file on the internet. It can show your releases, tracks or live shows.
Music apps read the feed to find your music.
Studio keeps the feed GUID and track GUIDs during regular edits. For an example of a GUID change, see [Placeholder GUID](first-steps.md#placeholder-guid).

Studio opens these feed types for editing:

- Albums and releases of type "Show"
- Artist, label and publisher feeds
- Playlists
- Podcasts

Studio edits live shows on albums and podcasts. For a podcast with a file host, Studio edits its channel fields and live shows.
Studio cannot edit its episodes. See [Podcasts](podcasts.md).

This guide uses "release" for an album or a playlist.

## File host

A file host is a location where your files are.
Studio connects to your file hosts. Studio on a server can also keep files in a temporary area.

Studio can connect to these file hosts:

- A folder on this computer (desktop only)
- An S3 or R2 bucket
- An SFTP server
- A Blossom server
- An nsite site
- Upload it yourself

To write a feed, Studio needs a file host. A feed with no file host starts as read-only.
See [Connect a file host](hosts.md).

## Collection

Your collection is the list of feeds that you added to Studio.

## Overview and Catalog

Overview groups albums below label and artist pages. It groups playlists below curator pages.
The **Catalog** in the left panel shows your artist, label and publisher pages as a tree.
You can open a page from these areas. See [Find and open a release](find-your-way.md).

## Library folder

Studio keeps one folder for each release in the library folder.
The folder holds the feed file and the images and audio files that Studio keeps for the release.
On the desktop, the library folder is on your computer. Studio asks for the folder when the collection has none.
On a server, the library folder is in your account on the server.

## Draft, review and write

When you change a feed, you do not change the hosted file immediately.
Studio keeps your changes in a draft. Studio saves the draft for you.

Writing the draft sends the changes to the file host.
Before you write, you open **Review** and examine each change.
Then you select **Write to the File Host**.
For a file host of the type "Upload it yourself", the button can be **Write to the Folder** or **Upload It Yourself…**.
See [Review and write your changes](review-and-write.md).

Before Studio replaces an existing feed file, it keeps a copy as an earlier version.
You can go back to an earlier version.

## Vault

The vault holds your secrets, for example the access key of a bucket.
On a computer, your passphrase opens the vault. You can also set Studio to unlock it from the keyring of this computer. On a server, your account methods can unlock the vault.
On the desktop, Studio asks you to make the vault when you add the first secret.
On a server, Studio makes the vault when it makes your account.
See [Passphrase, unlock and lock](vault.md).
