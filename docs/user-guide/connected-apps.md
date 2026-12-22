# Connected apps and feed grants

A connected app is an application that asks Studio to change a live show.
Studio keeps the vault, the collection and the write.
The other app does not get a secret from your vault.

Each app has its own key pair. The app makes the key pair and keeps the private key.
Studio keeps only the public key of the app. Each request of the app has a signature from its private key.

A feed grant lets a connected app manage the live shows of one feed without your approval of each change.
Without a grant, Studio writes only changes that you reviewed.

## Connect an app

1. In **Settings**, select **Apps**, then select **Connect an App** in **Connected apps**.
2. Type a name in **Name of the app**. Use a name for this computer or this copy of the app. For example: "Live Publisher (studio PC)".
3. Select **Make Pairing Text**. Studio can require a new unlock.
4. Select **Copy**. Studio shows the pairing text as dots. Studio shows "Copied" when the text is on the clipboard.
5. Paste the pairing text into the app in 15 minutes. For example, run `musicindex-live-publisher studio connect` on your own computer.
6. Wait for the app to say that it is connected. The notice in Studio then shows "is connected".
7. Compare the key in the line of the app with the key that the app shows.
8. Select **Done**.

The pairing text holds the address of Studio and a code, for example `https://studio.musicindex.org#pair=K7M2-Q9XD`.
The code works one time, for 15 minutes. After that, Studio removes the waiting app and its code.
The line of a waiting app shows the time when the pairing text ends. It does not show the code.

On the desktop, the app must be on the same computer as Studio.
On a server, the app sends its requests to the address of the server, for example `https://studio.musicindex.org`.
The app can then be on a different computer. The server permits 60 requests for each app in each minute.

## Keep the pairing text secret

- The pairing text is a secret for 15 minutes. Do not send it in a chat or an email.
- Paste the pairing text only into the app on your own computer.
- Use **Copy**. Do not select the eye button while a person can see your screen.
  This includes a screen share and a recording.
- Studio writes to the clipboard only when you select **Copy**.
- Select **Done** only after the app says that it is connected. **Done** before that ends the pairing text.
- After the app pairs, the pairing text is not in the page. **Done** then only closes the notice.

When the app says that the pairing text was already used, a different program possibly used it.

1. Select **Remove** on the line of that app in Studio.
2. Make a new pairing text.

## Use one pairing for each computer

- Make one pairing for each computer or copy of the app. Give each one its own name.
- A feed grant gives one app access to one feed. To use a different copy, approve a feed grant for that copy.

## What the line of an app shows

Each app has a line in the panel **Connected apps**.

- The name of the app.
- **Key**. The short form of the public key of the app. A waiting app shows "No key yet".
- The number of feed grants for an active app. After a request from the app, "Last used" shows its time and address when available.
- "Live value address" shows the allowed origin for live value addresses that the app sends.

Each app also lists its feed grants with the feed title and **Remove**.

To change the live value address, remove the app and connect it again.

## Connect an app again

An app from an earlier version of Studio has a token, not a key pair.
Its line shows "Token from before key pairs" and "Studio no longer accepts tokens."

1. Select **Connect Again** on the line of the app.
2. Studio removes the line from before and makes a pairing text for the same name.
3. Paste the pairing text into the app, as in [Connect an app](#connect-an-app).

## Remove an app

1. Select **Remove** on the line of the app in the panel **Connected apps**.
2. Confirm. The grants of the app end at once.

**Remove** also stops a waiting app. Use it when a computer is lost or a key is stolen.
The app can then not change any show.

## Give a feed grant

1. Open an album feed, a show feed or a podcast on a connected file host.
2. Select the tab **Live Shows**.
3. In **Connected apps**, select **Let an App Manage Live Shows…**.
4. Select the app in **App**.
5. Read the live value address and the list of permitted operations.
6. Select **Allow**.
7. Unlock the vault if Studio asks.

The app menu lists active apps that have no feed grant on this feed.
If no app is connected, add an app on the page **Connected apps** in **Settings**.
Approval changes no feed data and needs no Review.
A file host that uses **My signer** cannot accept a feed grant.
No person can sign during a granted write.

## What a feed grant allows

The app can do these operations on the live shows of the feed:

- Show the list of live shows.
- Make a planned live show.
- Change a planned or live show.
- Start a planned show and end a live show.
- Set, change or remove the live values of a planned or live show.
- Remove a planned or ended show.

The app cannot remove a live show or change an ended show.
It can change the title, description, image, times, stream, content link, live values and payment recipients of a permitted show.
It can also clear an optional field of a live show.

It cannot change the channel, its payment recipients, the tracks or a different feed.
A live value address must use the origin that Studio shows at approval.
Without payment recipients of its own, a live show uses the payment recipients of the feed.
Studio permits at most 20 planned live shows in a feed from all apps.

The feed grant has no time limit.
It stays until you remove it, remove the app, or remove or retire the feed.
The feed grant stays when a show ends or is deleted.
Each subsequent show needs no new approval.
An upgrade from show grants ends those grants. Give a feed grant to let the app work again.

A granted change is refused in these cases:

- The feed has a draft with changes. Write or discard the draft first.
- The feed grant ended.
- The live value address is not permitted.
- The show has no correct stream or start time.
- The requested status change is not permitted.
- The grant vault lacks a needed secret.

A granted write works while your vault is locked.
Each feed grant on a file host with a secret has a grant vault.
It holds only the secrets of the file host that holds the feed file.
If the grant vault lacks a needed secret, open your vault in Studio one time.
Each granted write announces the feed.

## See what a grant did

1. Open the tab **Live Shows** of the feed.
2. Read **Granted writes** in **Connected apps**.

Each row names the app, live show, change and time.
A refused change also gives the cause.
For a deleted show, Studio shows its GUID when the title is no longer available.
The list also keeps writes and refusals from earlier show grants.

**Last used** on the line of the app tells you when the app last sent a request.
If you do not recognize the time, remove the app and connect it again.

## Remove a feed grant

1. Open the tab **Live Shows** of the feed.
2. In **Connected apps**, select **Remove** on the row of the app.
3. Confirm with **Remove**.

You can also select **Remove** on the row of the feed grant on the page **Connected apps**.
The app can no longer change the live shows of this feed.
Its grants on other feeds stay active.
