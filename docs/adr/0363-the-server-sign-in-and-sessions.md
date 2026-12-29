# ADR 0363: The Server, Sign-In And Sessions

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0056](../archive/adr/0056-server-sign-in-methods-and-vault-wrappers.md), Server Sign-In Methods And Vault Wrappers.
- Supersedes: [ADR 0057](../archive/adr/0057-the-private-network-guard-of-the-server.md), The Private-Network Guard Of The Server.
- Supersedes: [ADR 0106](../archive/adr/0106-a-sensitive-account-change-needs-a-recent-unlock.md), A Sensitive Account Change Needs A Recent Unlock.
- Supersedes: [ADR 0204](../archive/adr/0204-feed-files-moves-and-the-server.md), Feed Files, Feed Moves And The Server Shell.
- Supersedes: [ADR 0341](../archive/adr/0341-the-artist-folder-layout-at-the-start-no-lock-box-and-a-log-line-for-a-failed-sign-in.md), The Artist Folder Layout, The Import Lock And The Sign-In Log.
- Supersedes: [ADR 0347](../archive/adr/0347-each-sign-in-opens-the-vault-and-a-failed-sign-in-names-the-other-methods.md), Sign-In, Vault Unlock And Other Methods.

## Context

The server shell lets users work on their collections from a browser. Each user has a workspace and a vault. A session identifies the user. The vault gives access to the secrets of the user's file hosts. The network policy controls the addresses that Studio can connect to. Each shell uses library records for hosted files, downloads, folder scans and feed moves.

## Decision

### Server Access And User Data

1. The server listens on the address that the operator sets. The default is `127.0.0.1:8080`, behind a reverse proxy with TLS. The operator sets the public origin, for example `https://studio.musicindex.org`. The origin uses `https`. A loopback origin can use `http` for development and checks.
2. A request with a `Host` different from the host of the public origin gets 403 `host_not_allowed`. Each request that changes data needs an `Origin` header equal to the public origin. A missing or different `Origin` gives 403 `origin_not_allowed`. The exception for `/app/v1/` follows [ADR 0364](0364-connected-apps-and-grants.md) item 12.
3. The two shells serve the same UI and send the same security headers. The UI first sends `GET /auth/v1/session`. The desktop gives `{"mode": "local"}`. The server gives mode `server` and the session state. The UI shows Sign in when the server has no session. For the UI files, see [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) item 8.
4. Each user has one folder at `<data>/users/<user folder>/`. The folder name is 16 random bytes in hexadecimal. The folder contains `collection.sqlite`, `vault.json`, `incoming/` and `library/`. The folder holds the parts of the account that can move to a different server. The server stores no user collection in a shared database.

    Each user has one vault file. See [ADR 0362](0362-vault-and-keys.md) item 3.
5. The server sets `library/` as the library when it makes the user folder. The collection stores its path relative to the data folder. The server refuses `PUT /library` with a different folder.
6. Each user has one `Workspace` with its own lock, download queue and announcement worker. The server opens it at the first request of its user. At startup, it also opens each workspace with a queued download or a waiting announcement. For the announcement queue, see [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) items 27 to 32.
7. `studio-api` gives each shell the same `/api/v1/` routes and handlers in a router for one workspace. The router has no access layer. Each shell adds its access layer. The server adds the session layer and sends each request to the workspace of its session. A session can read and write only the folder and feeds of its own user. Desktop access follows [ADR 0376](0376-shell-navigation-and-page-fit.md) items 1 to 13.
8. The server keeps accounts, sign-in methods, sessions, sign-in challenges, invite codes and the connected-app index in `<data>/server.sqlite`. This database holds no feed data or secret. It holds the parts of an account that belong to this server. For the rebuild of the app index from the collections at startup, see [ADR 0364](0364-connected-apps-and-grants.md) item 19.
9. The operator selects open sign-up or sign-up by invite code. The default is sign-up by invite code. `studio-server invite` makes a code that works one time. A personal server has one account and no open sign-up. For account import at sign-up, see [ADR 0385](0385-collections-and-account-transfer.md) item 32.
10. The server uses the email address as an account name. It removes spaces at the ends and stores the address in lowercase. The server sends no email and does not verify ownership of the address.
11. Account deletion needs a recent unlock. It removes the user folder, the account rows and all sessions of that user. It changes no hosted feed.
12. The server refuses the local folder connector with 403 `not_on_server`. That connector would read and write folders on the server computer.

### Sign-In Methods And Challenges

13. The server offers four regular sign-in methods. The desktop has no sign-in. Its vault opens as [ADR 0362](0362-vault-and-keys.md) items 33 and 46 to 50 give.
    - Email address and passphrase.
    - NIP-07 with a browser signer extension.
    - NIP-46 with the server as the client.
    - A passkey with the WebAuthn PRF extension.
14. A new account starts with email and passphrase, NIP-07 or NIP-46. The user can then add a passkey while the vault is open. A passkey manager without PRF cannot open the vault.
15. The Account page lists the methods of the account. The user can add or remove a method while the vault is open, subject to item 53. The server refuses removal of the last method.
16. At sign-up, Studio offers the recovery key of [ADR 0362](0362-vault-and-keys.md) item 15.
17. Each Nostr sign-in and passkey sign-in uses a challenge of 32 random bytes from the server. The challenge expires after 5 minutes. The server consumes it in the same database step that accepts it. Each signed sign-in event or passkey assertion works one time only.
18. A Nostr sign-in event has kind 27235. Its `u` tag is `<public origin>/auth/v1/nostr`. Its `method` tag is `POST`, and its `challenge` tag is the challenge. Its `created_at` is within 60 seconds of the server time. The server checks its signature with the `nostr` crate.
19. Each sign-in opens the vault with the sign-in method before the server gives a session. Each completed sign-up or sign-in leaves a vault that a method of the account can open. A server test must check that result for each sign-up and sign-in path. The test must include a sign-up that stops after the first request.
20. The passphrase proves sign-in by opening the vault. For an unknown email address, the server does an Argon2id derivation on a fixed wrapper with the same parameters. An unknown address and an incorrect passphrase give the same error. For the timing rule and wrapper parameters, see [ADR 0362](0362-vault-and-keys.md) items 4 and 13.

### Sign-In And Unlock With A Nostr Signer

21. NIP-07 sign-in takes two requests. The first proves the key with a signature and gives a sign-in token without a session. If the signer wrapper exists, the response includes it. The browser asks the signer to decrypt the wrapper with `nip44.decrypt`. For an incomplete sign-up, items 38 and 39 apply.

    The browser sends the vault key and token to the server. The server opens the vault before it gives a session.

    The token works one time and expires after 5 minutes. Only the token hash stays in memory.
22. For NIP-07 sign-up, the server creates a vault with a new vault key and no passphrase. The browser asks the signer to encrypt the vault key to the user's public key with `nip44.encrypt`. The server keeps the wrapper. For the wrapper format, see [ADR 0362](0362-vault-and-keys.md) item 14.
23. To unlock with NIP-07 after a lock, the UI asks the signer to decrypt the wrapper with `nip44.decrypt`. It sends the vault key to `POST /api/v1/vault/unlock-key`. Each shell has this route.
24. The core NIP-46 client uses the core relay client and NIP-44 of the `nostr` crate. Rust uses NIP-44 for NIP-46 messages and for the Nostr wrapper. The `nostr` crate uses the features `nip44` and `nip46`. Each NIP-46 relay address follows the network policy of items 60 to 66.
25. Studio gives its `nostrconnect://` address as a link and a QR code. On an Android phone with Amber, the link opens Amber. The user can also paste a `bunker://` address from the signer. The API makes the QR code in SVG with `qrcode`. The QR connection can wait for a maximum of 5 minutes. The UI shows "Waiting for the signer…" and the time limit.

    The TCP connection and WebSocket handshake share one time limit for each relay. The limit is the smaller of 10 seconds and the remaining exchange time. The first accepted answer ends the exchange without a wait for other connections. A connected relay can wait for the signer until the exchange deadline. An unanswered direct signer request gives 504 `signer_timeout`.

    If no relay connects and the network policy refused an address, item 65 applies. If all connections fail for other causes, the exchange gives `Unavailable` as soon as the connection attempts end. The server gives `signer_unavailable`. The UI says "Studio cannot reach the relay of the signer. Try again later."

    The server permits 4 pending `nostrconnect://` connections for each client address. A fifth pending connection gives 429 `too_many_attempts`.
26. Each NIP-46 connection has a new client key. The server keeps the client key only in memory. It clears the key at the end of the session. The key stays when the vault window ends first, so the same signer can open the vault again. After a restart, the user connects the signer again when Studio needs it.
27. NIP-46 sign-in asks the signer for its public key and a signature of the event in item 18. For sign-in and unlock, the server asks the signer to decrypt the Nostr wrapper with NIP-44. A new unlock needs approval at the remote signer, also when the vault is open.

    At sign-up, the server asks the signer to decrypt its wrapper and compares the result with the vault key. A different value gives 502 `signer_invalid`. The server removes the new account and releases its invite code if it used one.
28. On Android, an Amber user can sign in and sign nsite and Blossom writes with "My signer". For "My signer" in each shell, see [ADR 0365](0365-file-host-connectors.md) items 43 and 44 for the signer and items 48 to 50 for the signing plan.

### Passkeys And Recovery

29. A passkey is a discoverable credential with user verification. Studio accepts only ES256. The relying party ID is the host of the public origin.
30. To add a passkey, the browser creates the credential and does one assertion with the PRF extension. The PRF input is one fixed 32-byte salt for the server. The salt is the SHA-256 of `musicindex-studio passkey prf salt v1`. Each credential has its own secret, so its PRF output differs. The browser sends the PRF output to the server. PRF gives the same output for a credential on each synced device.
31. The server uses HKDF-SHA-256 with the salt of the credential to derive a wrapper key from the PRF output. The wrapper key encrypts the vault key with XChaCha20-Poly1305. The vault keeps the wrapper with the credential ID. The server keeps no PRF output.
32. A passkey without PRF output gets 422 `passkey_no_prf`. The UI says "This passkey manager cannot open the vault. Use iCloud Keychain or Google Password Manager, or a different method."
33. A passkey sign-in opens the vault and gives a session in one step. The server checks the signature over the authenticator data and the hash of the client data. It checks the challenge, the origin, the hash of the relying party ID and the user verification flag. If either signature counter is nonzero, the new counter must be greater than the stored counter.
34. The server keeps the credential ID, public key, signature counter, salt and name in `server.sqlite`. These fields contain no secret. The server uses the RustCrypto crates `p256` for ES256 and `hkdf` for key derivation. Each crate has the MIT or Apache-2.0 license. The browser gives the public key through `getPublicKey()`, so the server needs no CBOR parser. For the dependency license requirement, see [ADR 0011](0011-agpl-license.md).
35. A new recovery wrapper uses HKDF-SHA-256 with the 16 bytes of the recovery key and a random salt. Studio can also open a recovery wrapper that uses Argon2id.
36. A server recovery sign-in uses the recovery key and the email address or `npub` of the account. It opens the vault and gives a restricted session. The user must add a new sign-in method that works for the account before the restriction ends. An unusable method gives 403 `method_not_usable` and leaves the restriction in place.

    For a Nostr account, "Add a sign-in method" offers **Amber or a bunker**. The row is available without a browser signer extension. In a restricted session, the recovery key can unlock the vault again when the recent unlock expires. For the recovery unlock route, see [ADR 0362](0362-vault-and-keys.md) item 47.
37. A sign-up completes when the vault has a wrapper for the sign-up method. The check excludes recovery wrappers. The server needs no new account field or migration to check the wrappers.
38. If sign-up is incomplete and the vault has no secret record, the server repeats the sign-up step at the next sign-in. The sign-in must use the same signer key. The server checks the vault record IDs without the key. If a secret record exists, the server keeps the vault and gives the failure of item 40.
39. To complete that sign-up, the server makes a new vault with a signer wrapper and a new recovery key. Studio checks that the signer can decrypt the new wrapper. The server keeps the existing vault if a record or wrapper changes during sign-in. It replaces the vault file and the earlier recovery wrapper in one step. It keeps no copy of the earlier file. Studio shows the new recovery key one time with "Your first recovery key does not open this vault."

### Sign-In Screens And Failure Logs

40. If a proved sign-in method cannot open the vault, the server gives no session. For `sign_in_vault_failed`, Sign in shows the cause and **Use the Recovery Key**. The button opens recovery sign-in with the email address or `npub` of the attempt. For a verified passkey assertion, the error gives that account name. An unknown credential or a failed signature keeps the general failure.
41. After a sign-in failure, Sign in shows "Did you make your account in a different way?" below the failure. It gives a button for each other available method. The sign-up form gives the same question and buttons above its first field. The question stays the same for each failure, so it does not identify an account.
    - **Sign in with Email**
    - **Sign in with a Signer Extension**
    - **Sign in with Amber or a Bunker**
    - **Sign in with a Passkey**
42. Sign in puts the email form and full-width **Sign In** first. When other methods are available, the form shows "or". Each available method then has a full-width row with an icon. The rows are "Signer extension (Alby, nos2x)", "Amber or a bunker" and "Passkey", in that sequence. Sign-up uses the same layout with its sign-up methods.

    Sign in has two links. They are "No account? Make an Account" and "Lost your sign-in? Use the Recovery Key". For the eye button in the passphrase field, see [ADR 0362](0362-vault-and-keys.md) item 22. For the purple Nostr sign-in icon, see [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 2. The sign-in and sign-up layouts follow finding 176 in the [UI findings](../reviews/2026-11-23-ui-findings.md).
43. For each sign-in or sign-up that fails, the server writes one line to standard error. The format is `studio-server: sign-in failed: method=METHOD code=CODE account=ID`. METHOD is `email`, `nostr`, `nip46`, `passkey` or `recovery`. CODE is the response error code. ID is the account ID if known, or `none`.

    A failed `POST /auth/v1/nip46/connect` also gets this line with `method=nip46` and `account=none`. A connection failure during the wait gets the same line. Cancellation of the wait writes no line. Item 44 applies.
44. The log line has no email address, public key, passphrase, recovery key, session token or client address. Logging leaves the response unchanged. A refusal by a server request limit writes no line, to keep repeated requests from filling the log.
45. The desktop Unlock screen has **Open a Different Collection** below its methods. It opens Collections.
46. The server Account panel shows **Change the Passphrase** in the "Passphrase" row only if the vault has a passphrase wrapper. The button opens the desktop sheet and sends `POST /api/v1/vault/passphrase`. The recent unlock rule applies. For the sheet, see [ADR 0362](0362-vault-and-keys.md) item 53.

### Sessions, Vault Windows And Limits

47. A session token has 32 random bytes. The server stores only its SHA-256. The browser keeps the token in the cookie `__Host-studio-session`. The cookie has `HttpOnly`, `Secure`, `SameSite=Strict` and `Path=/`. The UI script cannot read it.
48. The CSRF token is the SHA-256 of a fixed label and the session token. Sign-in responses and `GET /auth/v1/session` give it to the UI. The UI sends it in `X-Studio-CSRF` with each `/api/` request. The server sends no CORS headers, so a page of a different site cannot send this header. A missing or incorrect CSRF token gives 403 `csrf_required`.
49. A session ends after 7 days with no request, after 30 days in total, at sign-out or at account deletion. The operator can change the two time limits. The sessions in `server.sqlite` stay after a restart.
50. A session can stay open when the vault locks. With a locked vault, the user can read the collection, edit a draft and see a diff that needs no host secret. Only an unlock by the user opens the user vault. The server locks it at **Lock Studio**, when the last session of the account ends and when the process stops. A sign-out ends one session. Thus the vault stays open while a different session of the account is active. It also locks after the user's idle time without use of a vault secret. For `--vault-idle-minutes` with default 10 minutes, `--vault-idle-max-minutes` and when Studio clears the key, see [ADR 0362](0362-vault-and-keys.md) items 26 to 29.
51. A route that needs a secret from a locked vault gives 423 `vault_locked`. The UI asks for an unlock and sends the request again. For the shared unlock flow, see [ADR 0362](0362-vault-and-keys.md) item 30. For the granted write rule, see [ADR 0364](0364-connected-apps-and-grants.md) items 45 and 46.
52. Each workspace records the time of its last unlock in the current vault window. Each successful unlock counts. The methods are a passphrase, a Nostr signer, a passkey and a recovery key. The unlock with the desktop computer key does not count ([ADR 0362](0362-vault-and-keys.md) item 42). Sign-in that opens a vault and vault creation also count. A lock clears the time. The workspace takes its time from a clock that a test can replace.
53. A sensitive change needs an unlock in the last 5 minutes. With an open vault and no recent unlock, the route gives 401 `unlock_required`. The UI says "Unlock Studio again to change how you sign in." It retries the request after the unlock. These operations need a recent unlock.
    - Set a new passphrase.
    - Get the vault key for a signer at `POST /api/v1/vault/signer-key`.
    - Add or remove a passkey, a Nostr method or a recovery key.
    - Delete the account.
    - Add a connected app at `POST /api/v1/apps`, under [ADR 0364](0364-connected-apps-and-grants.md) item 3.
    - Export an account, subject to [ADR 0385](0385-collections-and-account-transfer.md) item 27.

    The server has no route to remove a Nostr sign-in method. The recent unlock rule applies when that route exists.

    On the desktop, **Connect an App** requires an open vault. The computer key exception removes only the recent unlock requirement for that operation. For the scope of the desktop exception, see [ADR 0362](0362-vault-and-keys.md) item 42.
54. After a passphrase change or the removal of a sign-in method, the server ends each other session of the account. The current session continues. The desktop has no other sessions.
55. The server puts no session token in a log or a database row. Only the `Set-Cookie` header of item 47 can contain the session token in a response. The server keeps no CSRF token in the database.

    The vault key for NIP-07 goes through the browser. Each method opens the vault on the server. The signer route can give the key after the recent unlock of item 53. For the vault key and wrapper rules, see [ADR 0362](0362-vault-and-keys.md) items 6 to 12.
56. The server runs a maximum of 2 Argon2id derivations at the same time. The operator can change this limit. A sign-in that waits more than 10 seconds gets 503 `busy`.
57. In one hour, the server permits 10 failed sign-ins for each pair of account and client address. It permits 100 for each account from all addresses and 30 for each client address. A refusal gives 429 `too_many_attempts`. The client address comes from the reverse proxy header that the operator selects. The operator accepts the risk of an account lockout from failures across many client addresses.
58. The challenge routes `POST /auth/v1/challenge` and `POST /auth/v1/passkey/options` share one counter for each client address. The server permits 30 challenges for each address in 5 minutes. The 31st challenge in that time gives 429 `too_many_attempts`. A different client address has its own counter. The global cap is 20,000 challenges.
59. The default user folder storage limit is 10 GiB. The operator can change it. An upload or download that exceeds the limit stops with 507 `storage_full`. With `--hold-assets off`, the limit counts pending files, files that no file host has, temporary files and databases.

### The Network Policy

60. The core network policy is `Open` or `Public`. The desktop uses `Open` so users can connect to file hosts on their own network. The server uses `Public`. The server runbook states that a user cannot connect a file host on a private network. For named feed URLs that also need `Public` on the desktop, see [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 34.
61. With `Public`, Studio connects only to global unicast addresses, subject to item 66. Studio refuses the ranges below.
    - IPv4: `0.0.0.0/8`, `10.0.0.0/8`, `100.64.0.0/10`, `127.0.0.0/8`, `169.254.0.0/16`, `172.16.0.0/12`, `192.0.0.0/24`, `192.0.2.0/24`, `192.168.0.0/16`, `198.18.0.0/15`, `198.51.100.0/24`, `203.0.113.0/24`, `224.0.0.0/4`, `240.0.0.0/4` and `255.255.255.255`.
    - IPv6: `::/128`, `::1/128`, `fc00::/7`, `fe80::/10`, `ff00::/8` and `2001:db8::/32`. Apply the IPv4 rule also to the IPv4 part of an IPv4-mapped address or a `64:ff9b::/96` address.
62. The guard checks the resolved address at connection time. Studio connects to that address without another name lookup. This prevents DNS rebinding.
63. Each core client uses the network policy. The `ureq` resolver for `Web`, S3 and Blossom removes refused addresses and checks redirects. A name with no permitted address gives the refusal of item 65. The relay and SFTP clients use one core function to resolve, check and connect. With `Public`, all clients ignore proxy settings from the environment.

    The resolver interface is in `ureq::unversioned`. An update of `ureq` can change this interface. The network guard tests can detect such a change.
64. The address rule applies to each port. For example, a public SFTP host can use port 2222. On the server, `POST /connectors/fingerprint` can reach only public addresses.
65. A refused address gives 422 `address_not_public`. The message gives the host name without its resolved address.
66. A server test that uses a local test server permits its exact socket address as an exception. Only a test build can set the exception list.

### Remote Library Files And Downloads

67. If a feed has a release folder, each enclosure, alternate enclosure source, image and `podcast:transcript` address represents a library file. A write puts an imported transcript on the file host. A missing library record gets a row with `local` false, no SHA-256 and the address in `source_url`. Studio also makes a row for an address outside the connected file hosts. Each use of a library record can handle an absent SHA-256.
68. Studio reads the planned address and the copies of each local file. If a read fails, Studio adds no remote row for that feed in that pass. It logs the error and tries again at the next record time.
69. Studio selects the last path segment of the address and then decodes its percent encoding. The result is the file path in the release folder. When the path is in use, Studio adds ` 2`, ` 3` and subsequent numbers before the extension. Studio uses the enclosure length or 0, and the enclosure media type or the type of the extension.
70. Studio records remote files when the user adds a published feed, after each read of the hosted file, after each write and at startup. At startup, it records them for each feed with a release folder. It removes a remote row when its address leaves the hosted feed, because that row has no bytes. For duplicate records, see [ADR 0384](0384-library-and-file-operations.md) items 84 to 86.
71. Adding a published feed gives it a release folder and feed XML. This applies to a read-only feed and to a feed that a folder match links. See [ADR 0384](0384-library-and-file-operations.md) item 26.
72. A host file at the public address in `source_url` is a copy of the remote file. When Studio knows the SHA-256, each host file with the same SHA-256 is also a copy.
73. The Files page shows the count and total size of files that are absent from the library, with **Download All**. Each remote file has **Download**. No download starts without a selection by the user.
74. The workspace has two download workers for all its feeds. The Files page shows the progress of each file with **Stop**.
75. If a connected file host has a copy, Studio downloads it through the connector. If no connected file host has a copy, Studio uses HTTP only for a source address outside those hosts. A download writes a hidden partial file with a new name in the release folder. The collection records the name and the source, and thus Studio does not write to a file of the user. If the source changes, Studio removes the partial file and starts again. After a stop or restart, a resumed HTTP download uses a range request from the end of that file. The collection records the strong `ETag` of the partial file, and the request sends it in `If-Range`. With no recorded `ETag`, with a different or absent `ETag` in the answer, or with an answer that does not end at the last byte of the file, the download starts again from zero. Studio does not use `Last-Modified`, because two versions of one second have the same value. For a missing copy at a connected file host, see [ADR 0384](0384-library-and-file-operations.md) item 89.
76. The collection records each download that did not complete. Studio continues each such download at startup.
77. Studio refuses a download if its size exceeds `download_max_file_bytes` or if the remaining free space would be below `download_min_free_bytes`. It examines the free space before the download, again when the source gives the real size, and before it writes each block of 64 KiB. If the free space becomes too small, Studio stops the download and removes the partial file. The error names the setting. For the defaults, see [ADR 0384](0384-library-and-file-operations.md) item 65.
78. After a download, the record gets `local` true, the size and the SHA-256. When the size differs from the enclosure length, the Files page shows the two values. Studio leaves the feed unchanged.
79. When a copy or move needs a remote file download, Studio asks the user first and gives the download size. Then Studio adds the draft operation and starts the download. The diff says "Waiting for the download. Studio writes it after the download." A write refuses the draft until its downloads are complete. For a copy already on the destination host, see [ADR 0384](0384-library-and-file-operations.md) item 87.
80. With `--hold-assets off`, the server has no downloads into the library and no folder scan. Items 73 to 77 and 81 to 84 do not apply in this mode. For downloads to the user's device, see [ADR 0384](0384-library-and-file-operations.md) items 66 and 79.

### Folder Scans And Feed Moves

81. A library record has a stamp with size and modification time. At startup and on request, Studio compares each release folder with its records. The scan skips the bytes of a file whose stamp is unchanged. Studio waits for the user's selection before it acts on a difference.
82. A scan gives three types of difference.
    - **New** means a file in a release folder with no record. The scan excludes feed XML, hidden files and partial files.
    - **Missing** means a record with `local` true and no local file.
    - **Changed** means a file with a stamp and SHA-256 that differ from the record.
83. For a new file, **Add to the Library** records it without a change to the feed. For a missing file, **Download Again** is available if Studio knows a copy or `source_url`. For **Forget the File** and **Forget the File…**, see [ADR 0384](0384-library-and-file-operations.md) item 95.
84. For a changed file, **Use the New File** records the new size, stamp and SHA-256. In the draft, Studio changes each address of the file to its planned address. It queues a deletion for each old copy that the draft referred to. After confirmation, **Restore the Hosted Copy** downloads the recorded bytes from a hosted copy into the release folder. For a hash name when the clean path is occupied, see [ADR 0384](0384-library-and-file-operations.md) items 32, 120, 121 and 123. For **Restore the Hosted Copy…**, see items 92 to 94 of that ADR.
85. A change of XML host adds a feed move to the draft. A feed with an existing host path keeps that path on the new host. The release file paths stay the same. For the path and file addresses of a read-only feed, see [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 21 to 25. For the host path rule and **Move This Release…**, see [ADR 0384](0384-library-and-file-operations.md) items 20, 43 and 44.
86. `Connector` has `can_redirect()` and `set_redirect(path, to_url)`. A connector that cannot make an HTTP 301 redirect gives false from `can_redirect()`. The local folder connector gives false.
87. The diff gives the new address and the method at the earlier address. When Studio can write to the earlier address, the method is a redirect or a pointer file with `itunes:new-feed-url`, subject to the exception below. At step 5 of the write sequence, Studio records the new host, path and address of the feed in the collection.

    An SFTP or S3 public address change can give two addresses for the same file. If stage 2 refuses that move, Studio restores the earlier bytes with a conditional write on the version it wrote. Studio does not mark the file as a placed file at its own path. A subsequent **Discard** leaves the restored file in place.

    A retry that passes confirmation completes the pending address move. Studio can complete the move without the move record in the draft. Studio changes the file host address if a move is complete and no move for that address remains pending. A discarded move is no longer pending. A discarded move of a written feed keeps its earlier address.

    If the earlier address of a written feed equals the new address of a feed on that host, Studio gives 409 `conflict`. The message identifies the two feeds. The refusal creates no draft or change set.

    For the write sequence, destination checks and tag, see [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 40 to 43, 64 to 75, 138 and 175. For the new self link, see [ADR 0384](0384-library-and-file-operations.md) item 59. For a `manual` file host, see [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 10. For the case of one stored file at two addresses, see item 46 of that ADR.
88. The collection records each pointer file, and Studio refuses its deletion. The return of a feed to its pointer path follows [ADR 0382](0382-feed-moves-retirement-and-copies.md) items 48 and 49.
89. After **Use the New Address** on a `manual` file host, the write announces the new address. See [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) item 27. For the single address that other moves announce, see [ADR 0327](0327-publisher-feeds-announcements-and-show-grants.md) item 22. For the announcement through Stophammer, see item 18 of that ADR.
90. The user must see the diff before each upload, copy, redirect, pointer file write or deletion. A change that the user's feed grant covers is the exception. See [ADR 0364](0364-connected-apps-and-grants.md) item 48.
91. The "Folder layout" choices, default, detection and old stored value follow [ADR 0366](0366-file-hosts-and-uploads-by-hand.md) items 32 to 36. On a file host with mixed patterns, each existing release keeps its own paths. A new release uses `artist/release/`.
92. "Feed settings" has no "Lock against import" switch. Studio adds no `podcast:locked` and keeps each existing one until the user removes it. The "Lock against import" section shows only when the draft contains the element or has a change to it. When the element is present, the section shows **Remove the Lock**. For the feed check of optional elements, see [ADR 0388](0388-feed-check.md) item 5.
93. For `yes`, the section says "This feed asks other platforms not to import it." The comparison ignores letter case and spaces at the ends. For other values, it says "This feed has a lock tag that does not stop an import." When an owner email exists, the second line is "Lock owner email: OWNER".
94. **Remove the Lock** removes the element and owner email from the draft. The section says "The lock is removed from this draft." It shows the change mark and Undo. Review shows the removal. Undo restores the element, the owner email and the section. For the change mark, see [ADR 0375](0375-undo-and-changed-fields.md) item 36.

## Rejected Options

- A session with a locked vault after sign-in could leave a user with no usable vault wrapper.
- One sign-up request for the account and Nostr wrapper leaves existing incomplete accounts without a repair.
- A general error that names the account's method discloses that the account exists.
- A rule that requires the current passphrase blocks users who recovered access or have no passphrase.
- New proof for each change adds steps and gives the same protection as a recent unlock.
- A limit for each account alone lets a third party block the account from one address.
- With NIP-07 alone, a user with no signer extension on a phone cannot sign in with Nostr.
- NIP-46 in the browser needs relay connections and NIP-44 code. See [ADR 0367](0367-the-core-the-feed-tree-and-the-ui-structure.md) for the UI constraints.
- A passkey as the first or only method can leave the vault locked if the manager has no PRF.
- A passkey without PRF cannot open the vault.
- `webauthn-rs` adds a dependency for one assertion check. The `p256` verifier uses one algorithm and adds no OpenSSL path.
- Argon2id uses 64 MiB for each derivation and adds no protection to a recovery key of 128 random bits.
- A host name check before the connection permits a subsequent lookup to give a different address.
- A list of permitted hosts restricts users who have file hosts at other public addresses.
- `Public` for each desktop connection blocks private file hosts, such as a NAS, a MinIO server or a Blossom server.
- One collection database for all users requires a user filter in each query.
- A token in browser session storage requires another sign-in each time a phone browser closes a background tab.
- A vault that stays open for the full session keeps the vault key in server memory for a long time.
- An email-based passphrase reset cannot open the vault.
- Automatic downloads before the editor opens prevent the user from skipping a download. A large download can take minutes.

## Open Points

- Check passkey sign-in and vault unlock on a second Apple device with Safari and iCloud Keychain. The first iPhone check passed.
- On Android with Chrome and Google Password Manager, add a passkey, sign out, sign in, open the vault and write. Check the same passkey on a second synced Android device.
- On Android with Amber, sign up, sign in and open the vault through NIP-46. Write to an nsite test host with "My signer".
- If a signer works on iPhone, check NIP-46 sign-in with the signer that the operator selects.
- On a computer, sign up with a NIP-07 extension. Sign out and sign in again. For the hosted repair check, sign in to account 10 with the signer extension. Studio shows a new recovery key one time. The vault opens without a second unlock.
- On the hosted server, open the NIP-46 QR code and wait. The code stays open for the scan. On iPhone, also check the Sign in layout after sign-out.
- On the iPhone, wait for the selected idle lock time. The vault locks and the session stays open. The next write asks for an unlock.
- On the hosted server, try one incorrect passphrase. The log has one line that starts with `studio-server: sign-in failed:` and contains no email address.
- In the desktop app with a copy of the operator's collection, check that each host's "Folder layout" agrees with its files.
- The other move and asset checks are in the [operator human checks](../runbooks/operator-human-checks.md). For file host types that can redirect an earlier URL, see [ADR 0382](0382-feed-moves-retirement-and-copies.md) item 168.
- The shared token values of the sign-in card and controls need a comparison with the two other apps. See finding 176 in [UI findings](../reviews/2026-11-23-ui-findings.md) and musicindex ADR 0131.

## How This Decision Is Checked

- `crates/server/src/tests.rs` checks user folder creation, user isolation, session and CSRF requirements, cookie attributes, session expiry and idle vault lock. It checks that an incorrect `Host` and a missing or incorrect `Origin` cause refusals. It checks that `server.sqlite` contains no session token or CSRF token. It checks 401 after account deletion and 423 after an idle lock. It checks refusal of a local folder host and a different library folder.
- `crates/server/src/tests.rs` checks the general email error and refuses used and expired challenges. It refuses incorrect `u` and `method` tags and a Nostr event outside the time limit. It checks passkey sign-in and that NIP-07 sign-in opens the vault. It checks NIP-46 sign-up, sign-in and another unlock with a local test signer. It checks the log line of a failed NIP-46 connection.
- The server tests check that an incorrect signer decryption leaves no account and releases the invite code. They check that a fifth pending NIP-46 connection from one address gives 429. They check recovery restrictions, a recovery unlock after 5 minutes, and recovery with a remote signer.
- The server tests check the recent unlock requirement for passkey removal, new passkey options and account deletion. They check that a passphrase change or passkey removal ends the other sessions. They check the limits for one address, many addresses and the shared challenge counter.
- `crates/server/src/tests/signin_vault.rs` and `crates/server/src/nostr_signins.rs` check incomplete sign-up, preservation of vault records, one-time sign-in tokens, expiry and recovery after a verified passkey assertion.
- `crates/server/src/auth.rs` checks the log text for each method and the response after logging. `crates/server/src/webauthn.rs` checks assertion verification, including the challenge, origin and counter. `crates/core/src/vault.rs` checks correct and incorrect passphrases, recovery keys, signer vault keys and passkey inputs. It checks the two recovery wrapper formats.
- `crates/core/src/net.rs` checks the address ranges, exact test exceptions and connection to a permitted resolved address. `crates/core/src/web.rs` checks loopback policy and redirects. `crates/api/src/tests.rs` checks refusals for hosts and the fingerprint route. `crates/core/tests/network_guard.rs` searches production source text for the literal call `Web::new()`.
- `crates/core/src/nip46.rs` checks that `Open` permits a local test relay and `Public` refuses it. `crates/server/src/tests.rs` checks 422 `address_not_public` for the two NIP-46 connection methods.
- `crates/core/src/connector/relay.rs` checks the TCP and WebSocket limits and a shorter exchange deadline. It checks that the exchange returns immediately after an answer. `crates/core/src/nip46.rs` checks that an unresponsive relay gives `Unavailable` in less than 15 seconds.
- `crates/core/src/remote.rs` checks transcript rows and retry after a failed host read. `crates/core/src/download.rs` checks connector downloads, file records and limits. `crates/core/src/folder_scan.rs` checks scan results and unchanged stamps. `crates/core/tests/move_link.rs` checks the destination before writing a pointer file and the return to that path.
- `crates/api/src/tests.rs` checks the download draft refusal, the refusal with `--hold-assets off`, storage limits and the server library restrictions. It checks that a queued download continues after restart and checks the two results of forgetting a missing file. It checks restoration of the recorded bytes and 409 `no_copy` without a hosted copy.
- `crates/api/src/tests.rs` checks the new host, path, earlier address, new address and pointer method in the move diff. It checks that the diff plans one announcement for the earlier address. It also checks NIP-46 signing for an nsite write and restoration of the import lock.
- `crates/core/tests/pipeline.rs` checks that a public address move completes when a retry passes confirmation. It checks that a refused move at the same path restores the earlier feed before retry or **Discard**.
- With a test clock, `crates/api/src/tests.rs` checks the passphrase, signer key, app, recovery key and account export routes. They give 401 `unlock_required` after 6 minutes and succeed after another unlock. Vault creation and recovery unlock each count as a recent unlock.
- `crates/core/tests/edits.rs` checks XML and owner removal for the import lock. `crates/api/ui-tests/pages.test.mjs` checks when the lock section shows. `crates/api/ui-tests/feedfacts.test.mjs` checks the section text for each lock value.
- `crates/core/src/host_layout.rs` checks the default and the old saved layout. `crates/api/ui-tests/auth-rows.test.mjs` checks the available method rows. `crates/api/ui-tests/account.test.mjs` checks the failure question, recovery and wrapper-dependent passphrase button. It checks the unlock reason and recognition of 401 `unlock_required`. It examines the source text of `app.js` for the retry and the sheet reason. `crates/api/ui-tests/vaultlock.test.mjs` checks the desktop collection link.
- At 1280 px and 390 px, use the dark and light themes. Check Sign in, sign-up, the NIP-46 QR code and the Account passkey list. Each method row has the full width. No button text wraps.
- Check the question and other method buttons after a failure and above the first sign-up field. Check the cause and **Use the Recovery Key** after a vault failure. Check the replacement recovery key notice and **Change the Passphrase**.
- Check the bunker field and the signer wait state. Check the time limit on the wait screen. Open the vault with **Use a Passkey** and **Use the Remote Signer**.
- Check recovery sign-in and "Add a sign-in method". Check **Amber or a bunker** for a Nostr account. After 5 minutes, check the recovery unlock sheet and the repeated method request.
- At 1100 px and at 390 px with touch, select **Add a Passkey** after the recent unlock expires. Check the reason in the unlock sheet. For the sign-out after a passphrase change on another device, see step B9 in [the older human tests](../reviews/2026-11-14-open-older-human-tests.md).
- At 1280 px and 390 px, use the dark and light themes. Check the open "Folder layout" select. Check "Feed settings" with a lock and without a lock. Check "Feed settings" and Review after **Remove the Lock**.
- In the dark and light themes, check the Files page during download and after a folder scan. In Review, check the file change and the earlier and new addresses of a feed move. After the write, check the feed and its pointer file. See [the Phase 7b visual check](../reviews/2026-10-24-phase-7b-visual-check.md) and [ADR 0384](0384-library-and-file-operations.md) items 92 to 96 for restoration.

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0056 | 1: 13. 2: 14. 3: 15. 4: 16. 5: 17. 6: 18. 7: 20. 8: 20. 9: 19, 21, 27, 40. 10: 23. 11: 22, 37. 12: 24. 13: 25. 14: 26. 15: 27. 16: 24, 60, 63. 17: 28. 18: 28. 19: 28. 20: 29. 21: 30. 22: 31. 23: 32. 24: 33. 25: 34. 26: 34. 27: 30. 28: 35. 29: 36. Consequences: 24 to 26, 34, 55. Invariants: 7, 13, 17, 26, 31, 50, 55. |
| ADR 0057 | 1: 60. 2: 61. 3: 62. 4: 63. 5: 64. 6: 65. 7: 66. Consequences: 60, 63, 64. Invariant: 61. |
| ADR 0106 | 1: 52. 2: 53. 3: 54. 4: 53. 5: 57. 6: 58. 7: 52, 53, 54. 8: 52. Consequences: 27, 53, 57. |
| ADR 0204 | 1: 67, 68. 2: 69. 3: 70. 4: 71. 5: 72. 6: 73. 7: 74. 8: 75. 9: 76. 10: 77. 11: 78. 12: 79. 13: 81. 14: 82. 15: 81, 83, 84. 16: 85. 17: 86. 18: 87. 19: 87. 20: 88. 21: 89. 22: 80. 23: 4. 24: 4. 25: 5. 26: 6. 27: 7. 28: 8. 29: 9. 30: 10. 31: 11. 32: 19, 47. 33: 47, 55. 34: 48. 35: 49. 36: 50. 37: 19, 50. 38: 50. 39: 51. 40: 1. 41: 2. 42: 3. 43: 59. 44: 56. 45: 57. 46: 12. 47: 5. Technical choice on transcripts: 67. Consequences: 4, 6, 10, 49, 50, 67, 74, 86. Invariants: 7, 50, 55, 73, 79, 81, 88, 90. |
| ADR 0341 | 1: 91. 2: 91. 3: 91. 4: 91. 5: 91. 6: 92. 7: 92. 8: 92, 93. 9: 92, 94. 10: 43. 11: 44. 12: 44. Consequences: 43, 44, 91, 92, 94. |
| ADR 0347 | 1: 41. 2: 19. 3: 21, 27. 4: 40. 5: 37. 6: 38, 39. 7: 38. 8: 39. 9: 19. 10: 45. 11: 46. 12: 46. Consequences: 19, 21, 38, 39, 50. |
