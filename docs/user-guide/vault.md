# Passphrase, unlock and lock

The vault holds your secrets. Examples are the access key of a bucket and the private key of an SFTP login.
On a computer, your passphrase opens the vault. A new vault selects **Unlock on this computer**. Studio then uses the computer keyring. On a server, your account methods can unlock the vault.

## When Studio makes the vault

On a server, Studio makes the vault when it makes your account. See [Sign in to a Studio server](sign-in.md).

On the desktop, Studio makes the vault when you add the first secret.
A folder on this computer needs no secret, so it needs no vault.
These actions need a secret:

- Add an S3 or R2 bucket
- Add an SFTP server with a private key or a password
- Add an nsite site or a Blossom server with "Key in the vault"
- Import MSP 2.0 backup files

## Make the vault

Studio shows the page "Protect your keys".

1. Type a passphrase in the field **Passphrase**.
2. Type the same passphrase in **Type the passphrase again**.
3. Decide if you want a recovery key. The check box is on by default.
4. Keep **Unlock on this computer** selected to use the computer keyring.
5. Select **Make the Vault**.

The passphrase needs a minimum of 12 characters.
Studio also refuses a passphrase that is too easy to guess.
A meter shows the strength. The button works when Studio accepts the passphrase and the two fields are the same.

### Write down the recovery key

If you chose a recovery key, Studio shows it one time only.

1. Write the key on paper and keep it in a safe location.
2. Select the check box "I wrote down the recovery key in a safe place".
3. Select **Continue**.

On the desktop, the Unlock page accepts your passphrase or recovery key.
With **Unlock on this computer**, Studio uses the computer keyring at startup and after a timed lock.
On a server, sign-in with a recovery key opens the vault.
See [Sign in to a Studio server](sign-in.md).

## Unlock Studio on the desktop

When a step needs the locked vault, Studio first tries the computer keyring.
If the keyring cannot open the vault, Studio opens the sheet **Unlock Studio**.
Type your passphrase in **Passphrase**, then select **Unlock**.
Studio then tries the step again.

You can change the computer setting:

1. Open **Settings**, then **General**, then **Lock**.
2. Set **At start** to **Unlock on this computer**.
3. Select **Save**.

The setting applies to each collection on this computer.
A collection gets the computer key when its vault opens.
A copy keeps the device wrapper. An export removes it.

With the computer key, an export and a new recovery key need no passphrase question.
A new passphrase and the removal of an unlock method need a recent passphrase or recovery unlock.
**Ask for the passphrase** removes the device wrapper from the open vault and deletes the computer keyring entry.
Each other vault loses its device wrapper when it opens again.

If the keyring cannot keep the key, Studio keeps the new vault and shows a warning.
Use the passphrase to open it.

If the passphrase is incorrect, Studio shows "The passphrase is not correct."

## Use the recovery key on the desktop

The Unlock page and the **Unlock Studio** sheet have the same recovery controls.

1. Select **Lost the passphrase? Use the Recovery Key**.
2. Type your key in **Recovery key**.
3. Select **Unlock with the Recovery Key**.

Spaces, hyphens and uppercase or lowercase letters do not change the key.
Select **Use the Passphrase** to go to the passphrase field.

After the recovery unlock, Studio shows **Set a new passphrase**.
Type the new passphrase two times, then select **Save the Passphrase**.
Select **Keep the Old Passphrase** to continue without a passphrase change.
The recovery key continues to unlock the vault.

## Change the passphrase

The desktop has **Change the Passphrase** in **Settings**, **General**, **Lock**.

1. Select **Change the Passphrase**.
2. Type your current passphrase.
3. Select **Continue**.
4. Type the new passphrase two times.
5. Select **Save the Passphrase**.

If the passphrase is unavailable, use the recovery key for steps 2 and 3:

1. Select **Lost the passphrase? Use the Recovery Key**.
2. Type your key in **Recovery key**.
3. Select **Continue**.

The recovery key and the other unlock methods continue to open the vault.

## Make a recovery key in Settings

The desktop and the server show the recovery key condition in **Settings**, **General**, **Lock**.

1. Select **Make a Recovery Key**, or **Make a New Recovery Key** when the vault has one.
2. Read the sheet. Select its button to make the key.
3. Write down the new key in a safe location.
4. Select the check box "I wrote down the recovery key in a safe place".
5. Select **Continue**.

Studio shows the new key one time only.
The recovery key that Studio replaces can no longer open the vault.

## Make a new vault after the loss of both keys

A new vault keeps your releases, feeds, drafts and library.
The keys of your file hosts are unavailable.
Each file host needs its key again.
In **File hosts**, such a host shows "Studio does not have the key of this host."
Select **Enter the Key**, type the key, then select **Test and Save**.
Studio keeps the vault file that it replaces as `vault-lost-YYYYMMDDTHHMMSSZ.json` in the same folder.

1. Select **Lost both? Make a New Vault** on the Unlock page or sheet.
2. Read the confirmation.
3. Select **Make a New Vault**.
4. Type the new passphrase two times.
5. Select **Make the New Vault**.
6. If you selected a recovery key, keep the new key in a safe location.

If no vault file exists, a file host step opens the vault step.
A desktop account import also asks for a new passphrase when the imported vault has no passphrase wrapper.

## Lock Studio

Select **Lock Studio** at the bottom of the left panel.
On a narrow window, it is at the bottom of the first page.
The button shows only when the vault is open.

On the desktop, the Unlock page then opens. It asks for your passphrase or recovery key, also with **Unlock on this computer**.
To lock the vault by itself, open **Settings**, then **General**, then **Lock**. Change **Lock Studio after**, then select **Save**. The start value on the desktop is **Never**. When Studio then needs a key, it tries the computer keyring before it asks for your passphrase.

## The vault on a server

On a server, a session and an open vault are two different states.
With a locked vault, you can read your collection and edit a draft.
A step that needs a secret, such as a write to a file host, needs an open vault.

The server locks the vault in these cases:

- After the last use of a secret, when the time at **Settings**, **Lock Studio after** is over. The default is 10 minutes. The server operator can set the initial time and the longest time.
- When you select **Lock Studio**.
- When the last session of your account ends, also after **Sign Out**.
- When the server stops.

When the vault is locked, the left panel shows **Unlock Studio**, not **Lock Studio**.

### Unlock on a server

When a step needs the vault, Studio shows the sheet **Unlock Studio**.
You can also select **Unlock Studio** in the left panel.
The sheet shows the methods of your account that this browser can use:

- **Passphrase**, then **Unlock**. For an account with an email address.
- **Unlock with a Signer Extension**. For an account with a Nostr key, in a browser with a NIP-07 signer extension.
- **Use the Remote Signer**. When you signed in with a remote signer in this session. Allow the request in your signer app.
- **Use a Passkey**. When your account has a passkey and the browser can use it.

After the unlock, Studio does the step again.
Select **Cancel** to close the sheet. The step then does not occur.
