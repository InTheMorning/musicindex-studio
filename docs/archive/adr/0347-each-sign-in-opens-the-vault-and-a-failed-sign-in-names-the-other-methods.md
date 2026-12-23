> Archived: superseded by [ADR 0363](../../adr/0363-the-server-sign-in-and-sessions.md) on 2026-12-23. ADR 0363 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0347: Each Sign-In Opens The Vault, And A Failed Sign-In Names The Other Methods

- Status: Superseded by ADR 0363
- Date: 2026-12-15
- Owner: operator
- Accepted: 2026-12-13 and 2026-12-15 by the operator. Items 2, 4 and 6 come from the operator choices 1 to 4 of finding 177 (2026-12-13). Item 1 comes from the choice of finding 174, and items 10 and 11 come from the choice of finding 195 (2026-12-15). The choices are in [the UI findings](../../reviews/2026-11-23-ui-findings.md).
- Technical choices: items 3, 5, 7, 8, 9 and 12 are choices of the main session. They come from the investigation that finding 177 asks for. The operator can change each of them.
- Changes: [ADR 0056](0056-server-sign-in-methods-and-vault-wrappers.md) item 9. Items 2 to 4 of this record replace it.
- Uses: [ADR 0056](0056-server-sign-in-methods-and-vault-wrappers.md) items 7, 8, 11, 24 and 29 for the methods, the general failure, the Nostr wrapper, the passkey and the recovery sign-in. [ADR 0362](../../adr/0362-vault-and-keys.md) for the desktop unlock screen. [ADR 0106](0106-a-sensitive-account-change-needs-a-recent-unlock.md) item 2 for the recent unlock.
- Bar: crosses modules (the auth routes and the vault in `studio-server` and `studio-core`, and the sign-in, sign-up and account UI). It is also difficult to change later, because an account with a vault that no method opens keeps its secrets out of reach.

## Context

- Finding 177: a Nostr sign-in gives a session, and the vault stays locked ([ADR 0056](0056-server-sign-in-methods-and-vault-wrappers.md) item 9). The NIP-07 sign-up makes the account and the vault first. The Nostr wrapper comes in a second request, so without that request the vault has no wrapper of the signer. On 2026-12-13, the vault of the account of the operator had only a recovery wrapper. Thus no method of the sheet "Unlock Studio" worked.
- Finding 174. A person made an account with a Nostr signer. Later the person signed in with an email address, and the sign-in failed. The person then made a second account. The general failure of ADR 0056 item 8 must not tell if an email address has an account. Thus the failure can only name the other methods.
- Finding 195. A desktop user who lost the passphrase cannot leave the unlock screen to open a different collection. The server Account panel has no step that changes the passphrase. The route `POST /api/v1/vault/passphrase` and the sheet of the desktop already exist.

## Decision

### A failed sign-in (finding 174)

1. After a failed sign-in, the Sign in screen shows the failure. Then it shows the line "Did you make your account in a different way?".

    Below the line, each other sign-in method of the server shows as a button. Examples are **Sign in with Nostr** and **Sign in with a Passkey**. The sign-up form shows the same line and buttons above its first field. The text is the same for each failure. Thus it does not tell if an email address or a key has an account (ADR 0056 item 8).

### Each sign-in opens the vault (finding 177)

2. A sign-in with each method also opens the vault. The server gives a session only after the vault opens with the method of the sign-in. This replaces ADR 0056 item 9.
3. A NIP-07 sign-in has two requests. The first request proves the key and gives the Nostr wrapper of the vault with a short sign-in token, and it gives no session. The browser decrypts the wrapper with `nip44.decrypt` and sends the vault key with the token. The server opens the vault and then gives the session. A NIP-46 sign-in asks the remote signer for the decryption on the server, as the sign-up does now.
4. When the vault does not open, the server gives no session. The Sign in screen tells the cause and shows **Use the Recovery Key**. That button opens the recovery sign-in of ADR 0056 item 29 with the `npub` or the email address of the attempt.

### A sign-up that stopped (finding 177)

5. A sign-up is complete when the vault has the wrapper of the sign-up method. A recovery wrapper does not count. The server finds this from the wrappers of the vault, so an account needs no new field and no migration.
6. A sign-in with the key of an account whose sign-up is not complete does the sign-up step again. The server makes a new vault with the wrapper of the signer and a new recovery key. Studio shows the new recovery key one time, with the line "Your first recovery key does not open this vault."
7. Item 6 applies only when the vault has no secret record. The server reads the record IDs of the vault file without the key. When the vault has a secret record, the server keeps the vault, and item 4 applies.
8. A sign-in of item 6 replaces the vault file and its earlier recovery wrapper in one step. The earlier file is not kept, because no method of the account opens it and it holds no secret.
9. Each sign-up path and each sign-in path leaves a vault that a method of the account opens. A server test examines each path, also a sign-up that stops after the first request.

### A lost passphrase (finding 195)

10. The desktop unlock screen ([ADR 0362](../../adr/0362-vault-and-keys.md)) has the link **Open a Different Collection** below its methods. It opens Collections.
11. The server Account panel has **Change the Passphrase** in the row of the passphrase. It opens the sheet of the desktop, which sends `POST /api/v1/vault/passphrase`. The recent unlock of ADR 0106 item 2 applies.
12. An account with no passphrase wrapper does not show the button of item 11.

## Alternatives Considered

- Finding 177: a session with a locked vault, and the account page adds the wrapper later. Not chosen by the operator: after the vault locks, no method opens it.
- Finding 177: one sign-up request that sends the account, the vault key and the wrapper together. Not chosen by the operator: the choice "Finish at next sign-in" repairs the accounts that exist now. A later record can still add it.
- Finding 174: a failure that names the method of the account. Not chosen: it tells a stranger that the email address or the key has an account.

## Consequences

- A Nostr user has no locked vault after a sign-in, so the sheet "Unlock Studio" shows only after a lock.
- A NIP-07 sign-in asks the extension two times: one signature and one decryption.
- The account of the operator from 2026-12-13 gets a working vault at its next sign-in, because its vault has no secret record.
- A user who kept the first recovery key of an incomplete sign-up cannot use it after item 6.

## How This Decision Is Checked

Mechanical:

- A server test: a NIP-07 sign-in with a correct wrapper gives a session and an open vault. With no wrapper of the signer, it gives no session and the error of item 4 (items 2 to 4).
- A server test: a sign-up that stops after the first request, and then a sign-in with the same key, gives a new vault with the wrapper of the signer and a new recovery key (items 5, 6 and 8).
- A server test: the same case with a secret record in the vault keeps the vault and gives no session (item 7).
- A server test for each sign-up path and each sign-in path: after it, a method of the account opens the vault (item 9).
- A Node test: the Sign in model after a failure gives the line and the buttons of the other methods. The text is the same for an unknown email address and for a wrong passphrase (item 1).
- A Node test: the desktop unlock model gives **Open a Different Collection** (item 10).
- A Node test: the server Account panel model gives **Change the Passphrase** only with a passphrase wrapper (items 11 and 12).

Visual, from agent screenshots at 1280 px and 390 px in the dark and the light theme:

- The Sign in screen after a failure, and the sign-up form, show the line and the buttons of item 1.
- The Sign in screen after a vault that does not open shows the cause and **Use the Recovery Key**.

Human, on the hosted server after the deploy:

- The operator signs in to account 10 with the signer extension. Studio shows a new recovery key one time, and the vault is open.
