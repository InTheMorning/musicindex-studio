# Connect a file host

A file host is where your feed files and audio files live.
Studio needs a file host to write a feed. See [How Studio works](how-studio-works.md).

Select **File hosts** at the bottom of the left panel.
The page lists the file hosts that you connected.
If you have no file host, the page shows the form "Connect your first file host".
Otherwise select **+ Add a File Host**.
The form shows setup steps for the selected file host or provider.

On a server, the **Upload it yourself** form has no **Folder** field.
The server also does not connect to an address in a private network, such as `192.168.1.10` or `localhost`.
It then shows "Studio on a server cannot connect to HOST, because it is not a public address."

## Choose the type of file host

Under **Type of file host**, select one of these:

| Type | Use it when |
| --- | --- |
| S3 or Cloudflare R2 | Your files are in an S3 bucket or a Cloudflare R2 bucket. |
| SFTP server | You upload files to a web server with SFTP. |
| Nostr site (nsite) | You publish a static site on Nostr. |
| Blossom server | You keep media files on a Blossom server. |
| Upload it yourself | You upload the files to your site. |

A public address identifies where the site publishes the files.
If your site renames files, Studio asks for the address of each file.

## Upload from a temporary area

1. On **File hosts**, select **Edit** on the temporary area.
2. In **Final public address**, enter the public address of the folder where your site will publish the files.
3. Select **Save**.
4. Write your feed. Studio opens the upload sheet.
5. Select **Download as .zip**.
6. Unzip the file.
7. Upload the files to your site. Keep the folder and file names.
8. Select **Check**. Studio compares the files on your site with the files it wrote.

If you closed the upload sheet, select **Check the Upload** on the card of the temporary area. The sheet opens again and shows which files are on your site.

When you edit a temporary area that has no final public address, Studio can give a start value for **Final public address**.
Studio does this when feeds without a file host are below the same public folder.
Studio shows “Studio found this address from your releases.” You can change the address.

### Correct a file path error

- “{path} is in this file host already, and Studio did not write it for this feed”
  In File hosts, select Show All Files… in the menu of the file host. Delete the file at the path of this feed, then try again.
- “{path} is the path of a feed on this file host”
  Give the file a different name, then try again.

### Keep the file host

1. Set the **Final public address** of the temporary area.
2. In the card menu, select **Keep This File Host**.
3. Type a name for the file host.
4. Select **Keep This File Host**.

The card shows **Upload it yourself**. Studio keeps your feeds and files at the same addresses.
The files count against your storage limit. Studio does not remove the files after 7 days.

You can download the .zip file and select **Check** after you upload the files.
Each account can add one temporary area. The kept file host uses that area.

## Upload it yourself

1. Open your site’s file manager. Find the folder that the site publishes.
2. In cPanel, open **File Manager**. In **Settings**, use **Document Root for:** to find the folder for your domain.
3. Open a file from that folder in a browser. Copy its HTTPS address without the file name.
4. If your site keeps folder and file names, paste that address into **Public address of the folder (recommended)**.
5. If your site renames files, paste each public file address into Studio after you upload the file.

[Example file manager](https://docs.cpanel.net/cpanel/files/file-manager/)

### Add the file host

1. Select **Upload it yourself** in the file host picker.
2. Type a name in **Name**.
3. Tell Studio if the site keeps your folder and file names.
4. On the desktop, select a **Folder** for the files that Studio saves.
5. If your site renames files, Studio asks if a replacement keeps the same address. Select **This site keeps the address when I replace a file** if the address stays the same.
6. Select **Add the File Host**.

The field **Public address of the folder (recommended)** shows when your site keeps file names.
When feeds without a file host are below the same public folder, the field starts with the address of that folder.
Studio shows “Studio found this address from your releases.” You can change the address.

On the desktop, save the files and upload them to your site. On a server, download the .zip file and upload its files.
For a site that changes file names, paste the public addresses into "Addresses". Select **Check Addresses**.
Studio reads the file at that address and compares it with the saved file.

If Studio reads a different media file, select **Paste Again** or choose the matching file and select **Use It Anyway**.
After you check or accept the media files, select **Review the Feed**. Then save and upload the feed.
Studio checks that the feed at the pasted address matches the approved feed.

### Folder on this computer

On the desktop, **Upload it yourself** uses a folder on this computer.
Type a path in **Folder**. In the desktop app, you can also select **Choose Folder…**.

If the folder does not exist, Studio shows "Studio did not find this folder on this computer."

## S3 or R2 bucket

1. Select **S3 or Cloudflare R2**.
2. Select the **Provider**. Use the setup steps below.
3. Fill in the fields:
   - **Name (optional)**. Studio uses the bucket name if you leave it empty.
   - **Endpoint address**. This is the S3 API address from your provider.
   - **Region**. R2 uses `auto`. AWS uses the region of the bucket, for example `us-east-1`.
   - **Bucket**
   - **Folder in the bucket (optional)**
   - **Address style**. Select **Path style** or **Virtual host style**.
   - **Public address of the bucket (optional)**. For Cloudflare R2, use the connected domain.
   - **Access key ID**
   - **Secret access key**. Studio keeps this key in your vault.
4. Select **Add the Bucket**.

Studio tests the bucket before it adds it.
If you have no vault, Studio asks you to make one first. See [Passphrase, unlock and lock](vault.md).

Studio can show these errors:

- "The provider refused the access key."
- "Studio cannot connect to the endpoint."
- "Studio cannot write to this provider safely". Studio needs a provider that supports safe writes.

### Cloudflare R2

1. In **R2 object storage**, select **Create bucket**.
2. Type a bucket name. Select **Create bucket**.
3. Open the bucket. In **Settings**, select **Add** in **Custom Domains**.
4. Type a domain from the same Cloudflare account. Select **Continue**.
5. Check the DNS record. Select **Connect Domain**. Wait for **Active**.
6. Go back to **R2 object storage**. In **Account Details**, select **Manage** adjacent to **API Tokens**.
7. Select **Create Account API token**. In **Permissions**, select **Object Read & Write**.
8. Select **Apply to specific buckets only**. Select your bucket. Select **Create Account API token**.
9. Copy the S3 endpoint into **Endpoint address**. Use the endpoint for your bucket’s jurisdiction.
10. Type `auto` in **Region**. Type the bucket name in **Bucket**.
11. Type the HTTPS address of the connected domain in **Public address of the bucket (optional)**. If you use **Folder in the bucket**, add the folder to the end of the address.
12. Copy **Access Key ID** and **Secret Access Key** into **Access key ID** and **Secret access key**.

- [R2 bucket setup](https://developers.cloudflare.com/r2/get-started/s3/)
- [Public buckets](https://developers.cloudflare.com/r2/buckets/public-buckets/)
- [R2 token permissions](https://developers.cloudflare.com/r2/api/tokens/)

### Amazon S3

1. In the Amazon S3 console, select the AWS Region. Open **General purpose buckets**. Select **Create bucket**.
2. Type a **Bucket name** without periods. Keep **ACLs disabled** in **Object Ownership**. Select **Create bucket**.
3. Open **Permissions** for the bucket. In **Block public access (bucket settings)**, select **Edit**.
4. Clear **Block all public access**. Select **Save changes**. Accept the change. If AWS refuses the policy of the next step, clear the same setting in **Block Public Access settings for this account**.
5. In **Bucket Policy**, select **Edit**. Grant public `s3:GetObject` on `arn:aws:s3:::BUCKET-NAME/*`. Select **Save changes**.
6. In the IAM console, open **Policies**. Select **Create policy**. In **Policy editor**, select **JSON**.
7. Grant `s3:ListBucket` on `arn:aws:s3:::BUCKET-NAME`.
8. In the same policy, grant `s3:GetObject`, `s3:PutObject` and `s3:DeleteObject` on `arn:aws:s3:::BUCKET-NAME/*`.
9. Select **Next**. Type a **Policy name**. Select **Create policy**.
10. In **Users**, select **Create user**. Type a **User name**. Keep console access off.
11. Attach the new policy to the user. Select **Create user**.
12. Open the user’s **Security credentials** tab. In **Access keys**, select **Create access key**.
13. Select **Other**. Select **Next**. Select **Create access key**.
14. Type `https://s3.REGION-CODE.amazonaws.com` in **Endpoint address**. Replace `REGION-CODE` with the bucket’s Region code.
15. Type the same code in **Region**. Type the bucket name in **Bucket**.
16. Type `https://BUCKET-NAME.s3.REGION-CODE.amazonaws.com` in **Public address of the bucket (optional)**. Replace `BUCKET-NAME` and `REGION-CODE` with your values. If you use **Folder in the bucket**, add the folder to the end of the address.
17. Copy the access key ID into **Access key ID**. Select **Show** to copy the key into **Secret access key**.

- [Create a bucket](https://docs.aws.amazon.com/AmazonS3/latest/userguide/create-bucket-overview.html)
- [Public read policy](https://docs.aws.amazon.com/AmazonS3/latest/userguide/WebsiteAccessPermissionsReqd.html)
- [Public object addresses](https://docs.aws.amazon.com/AmazonS3/latest/userguide/VirtualHosting.html)
- [Bucket access policies](https://docs.aws.amazon.com/AmazonS3/latest/userguide/example-policies-s3.html)
- [Create an IAM policy](https://docs.aws.amazon.com/IAM/latest/UserGuide/access_policies_create-console.html)
- [Create an IAM user](https://docs.aws.amazon.com/IAM/latest/UserGuide/id_users_create.html)
- [Create an access key](https://docs.aws.amazon.com/IAM/latest/UserGuide/access-keys-admin-managed.html)
- [Regional endpoints](https://docs.aws.amazon.com/general/latest/gr/s3.html)

### Other S3 provider

1. Use a provider that supports `If-Match` and `If-None-Match` on `PutObject`. Make a bucket at that provider.
2. Set a public HTTPS address with read access to the files.
3. Make a key with read, write, list and delete permissions for this bucket only.
4. Copy the S3 API address into **Endpoint address**. Type the provider’s Region code in **Region**.
5. Type the bucket name in **Bucket**. In **Address style**, select the style that your provider specifies.
6. Type the public HTTPS address in **Public address of the bucket (optional)**. If you use **Folder in the bucket**, add the folder to the end of the address.
7. Copy the two key values into **Access key ID** and **Secret access key**.

[S3 conditional writes](https://docs.aws.amazon.com/AmazonS3/latest/userguide/conditional-writes.html)

## SFTP server

1. Find the server, port and user name in your provider’s SFTP settings. Type them in **Server**, **Port** and **User name**.
2. In your SFTP client, open the folder that the website publishes. Use `pwd` to show its path.
3. Type that path in **Folder on the server**.
4. Type the HTTPS address for the same folder in **Public address of the folder (optional)**.
5. For key login, run `ssh-keygen -t ed25519 -f studio-sftp` in a terminal to make an SSH key pair.
6. Add `studio-sftp.pub` to your SFTP account’s authorized keys.
7. In **Login**, select **Private key**. Paste the contents of `studio-sftp` into **Private key**.
8. If you set a passphrase, type it in **Passphrase of the key (optional)**.

- [SFTP commands](https://man.openbsd.org/sftp)
- [SSH key generation](https://man.openbsd.org/ssh-keygen)

This form has two steps.

1. Select **SFTP server**.
2. Fill in the fields:
   - **Name (optional)**
   - **Server**, for example `sftp.example.com`
   - **Port**. The default is 22.
   - **User name**
   - **Folder on the server**. This is the folder that holds your feed files. It is often not the first folder after the login.
   - **Public address of the folder (optional)**
3. Under **Login**, select **Private key**, **Password** or **ssh-agent**.
   - For **Private key**, paste the text of the key file in **Private key**. If the key has a passphrase, type it in **Passphrase of the key (optional)**. Studio keeps both in your vault.
   - For **Password**, type it in **Password**. Studio keeps it in your vault.
   - For **ssh-agent**, Studio uses the keys of the ssh-agent on this computer. Studio keeps no secret.
4. Select **Connect**.
5. Studio shows the host key fingerprint of the server. Make sure that it is the fingerprint of your server.
6. Select **Accept and Add the Server**. To change a field, select **Back**.

Studio checks the host key each time that it connects.
If the server gives a different key, **Check the Connection** reports the changed host key.
Check the fingerprint. Then select **Accept the New Key**.

## nsite site

An nsite site needs a Nostr key.

1. For signer login, open your Nostr signer. In **Signing**, select **My signer**. Select **Use My Signer**.
2. Approve the request in the browser extension. If Studio shows a QR code, scan it with your remote signer.
3. To use a private key, select **Key in the vault**. Paste the nsec into **Private key of the site**.
4. Check the addresses that Studio fills in **Relays** and **Blossom servers**.
5. If a list is empty, type relay addresses in **Relays** and upload server addresses in **Blossom servers**.
6. Type one address on each line. Relay addresses start with `wss://`.
7. If you have no release yet, type a name in **Site name**.

- [Browser signer](https://github.com/nostr-protocol/nips/blob/master/07.md)
- [Remote signer](https://github.com/nostr-protocol/nips/blob/master/46.md)
- [Nostr relay list](https://github.com/nostr-protocol/nips/blob/master/65.md)

1. Select **Nostr site (nsite)**.
2. Under **Signing**, select how Studio gets the signature:
   - **My signer**. Select **Use My Signer**. Studio asks the signer for your public key. Studio uses the NIP-07 signer extension of the browser. If the browser has none, Studio uses a connected remote signer. If none is connected, Studio shows a QR code. See [Sign in to a Studio server](sign-in.md#connect-a-remote-signer).
   - **Key in the vault**. Paste the private key (the nsec) in **Private key of the site**. Studio keeps it in your vault.
3. Studio shows your public key (the npub). It also fills **Relays** and **Blossom servers** from the lists of your key. If the key has no lists, type the addresses.
4. Fill in the other fields:
   - **Name (optional)**
   - **Release (optional)**. Select the release that this site publishes.
   - **Site name**. Use 1 to 13 characters: a to z, 0 to 9 and -. A site that exists keeps its name.
   - **Relays**. Type one address on each line.
   - **Blossom servers**. Type one address on each line.
   - **Gateway**. The default is `nsite.lol`.
   - **Title of the site (optional)**
5. Select **Add the Site**.

When you use **My signer**, Studio asks your signer to sign each write. See [Review and write your changes](review-and-write.md).

## Blossom server

A Blossom file host keeps media only. The feed XML needs a different file host.

1. Select **Blossom server**.
2. Select **My signer** or **Key in the vault**, as for an nsite site.
3. Fill in **Name (optional)** and **Blossom servers**. Type one address on each line.
4. Select **Add the Blossom File Host**.

## After you add a file host

When a file host gets its public address, Studio connects eligible releases and pages below that address to the file host.
This applies to a temporary area, a folder file host, or **Upload it yourself** with a site that keeps names.
Studio connects only feeds without a file host.
The rule applies when the feed address is below the public address of only one file host.
A folder file host must also contain the matching feed file.
For a file host with an API, Studio matches feeds by GUID.

On **File hosts**, the notice names the file host.
It gives the number of releases and pages that this step connected.

> Studio can now write 2 releases and 1 page through “Music files”.

Studio can also list feed files in the folder that are not in your collection.
Select the feeds, then select **Add N to Studio**, where N is the number selected.

## Change or remove a file host

Each file host has a card on the File hosts page. The card lists the settings of the file host and the feeds that use it.
The line "Different addresses" shows when the address of a feed does not agree with the public address of the folder. Select the feed to open it.

The "Folder layout" select gives the folder structure for files on the file host.
A new file host starts with "A folder for each artist".
You can also select "One folder for each release" or "All files in one folder".
When Studio finds one different layout on the file host, the select also has "Found on this host" with the layout details.

- Select **Edit** to change the name and the public address. For an nsite site, you can also change the relays, the Blossom servers and the gateway. Then select **Save**.
- Select **Show All Files…** in the card menu to open the Files sheet.
  When the file host supports folders, the sheet shows a folder tree.
  The available actions can include adding, downloading, renaming, moving, replacing and deleting files.
- Select **Check the Connection** to open the test list. Each result gives a fix when a check fails.
- Open the card menu and select **Back Up All Files…** to copy the files on the file host. On a server, Studio makes a .zip file.
- Open the card menu on an nsite card. Select **Check the Relays**. Studio tells you if each relay has the newest manifest.
- Select **Move All Releases…** to leave this file host. Select the new file host and the time that Studio keeps the old files. The next page shows the changes of each release, and **Write** sends them. See [Move a release](release-files.md#move-a-release).
- Select **Remove** to remove the file host. Studio asks you to confirm. The files in the file host do not change.

For a folder on this computer, **Edit** can change the folder.
Studio shows the files that will move before you select **Save**.
When you change a public address, Studio shows how many written feeds get a new address.

You cannot remove a file host while feeds use it.
Studio shows "Feeds use this file host." Move those feeds to a different file host, or remove them from your collection.

## Replace a file on a file host

1. Open the file host menu and select **Show All Files…**.
2. Open the file menu and select **Replace…**.
3. Select a file of 1 GiB or less with the same extension.
4. Examine the feeds and the file facts.
5. Select **Replace the File**.

You can also select **Add Files…** and choose a file with the same name as a file in the selected folder.
Use the same uppercase and lowercase letters.
**Cancel** changes nothing on the file host. Blossom and **Upload it yourself** have no **Replace…** menu item.

If Studio can read each media type, use the same type.
For a track or an alternate enclosure, select audio or video if Studio cannot read the hosted file type.

Studio replaces the file at its current address when you select **Replace the File**. For some time, apps can play the file that you replaced.
If the release folder holds different bytes, Studio keeps that file with a name that includes its hash.
If Studio shows that the file host can have the new file, replace the file again with the same file.

Use **Open** in the Files sheet to open each feed that needs a write.
Use **Review** to write the new file facts. The feed shows the same file facts until you write it.

## Studio settings

The settings of Studio are not on the File hosts page. Select **Settings** at the bottom of the left panel. The Settings page has these tabs:

- **General**: **Appearance**, **Lock**, **Window**, **Outside changes** and **Version**. Some sections depend on the device or shell.
- **Account**, on a server only: **Account**. See [Your account on a server](account.md).
- **Nostr**: **Nostr** has the **Nostr search relay** for a name search.
- **Apps**: **Connected apps**. See [Connected apps and feed grants](connected-apps.md).
- **Data**: **Collections** in the desktop app, or **Move Studio** in the desktop program.
  It also has **Library**, or **Files on this server** when the server keeps no audio or images.
  **Library** has the largest download and the free space to keep, in MB. Change a limit, then select **Save**.
