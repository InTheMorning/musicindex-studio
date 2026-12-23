# ADR 0365: File Host Connectors

- Status: Accepted
- Date: 2026-12-23
- Owner: operator
- Accepted: 2026-12-23. The operator asked for a smaller set of current decisions. This ADR makes no new decision. It restates each live rule of the ADRs that it supersedes.
- Supersedes: [ADR 0006](../archive/adr/0006-connectors-and-the-v1-set.md), Connectors and the v1 set.
- Supersedes: [ADR 0015](../archive/adr/0015-connector-interface-and-write-pipeline.md), The connector interface and the write pipeline.
- Supersedes: [ADR 0019](../archive/adr/0019-select-a-feed-from-the-host.md), Select a feed from the files of a host.
- Supersedes: [ADR 0043](../archive/adr/0043-phase-9-connectors-and-the-interface-change.md), The Phase 9 connectors and the interface change.
- Supersedes: [ADR 0044](../archive/adr/0044-the-nsite-signer.md), The nsite signer.
- Supersedes: [ADR 0045](../archive/adr/0045-phase-9-crates-test-servers-and-host-forms.md), The Phase 9 crates, test servers and host forms.
- Supersedes: [ADR 0046](../archive/adr/0046-the-s3-and-r2-connector.md), The S3 and R2 connector.
- Supersedes: [ADR 0047](../archive/adr/0047-the-sftp-connector.md), The SFTP connector.
- Supersedes: [ADR 0048](../archive/adr/0048-the-nsite-and-blossom-connectors.md), The nsite and Blossom connectors.
- Supersedes: [ADR 0050](../archive/adr/0050-nsite-and-blossom-signer-environment-and-plan.md), The nsite and Blossom signer, host environment and signing plan.
- Supersedes: [ADR 0051](../archive/adr/0051-the-core-signs-nostr-events-with-secp256k1.md), The core signs Nostr events with secp256k1.

## Context

Studio uses connectors to read and write feed XML, audio and art on file hosts. Hosts differ in how they authenticate requests, detect changes and give public addresses. The core gives each shell one connector interface and one write pipeline.

## Decision

### Hosts, credentials and the connector interface

1. A connector is a core module for one host type. The v1 set includes a local folder, SFTP, S3 and R2, nsite and Blossom. See [ADR 0299](0299-feed-moves-and-retirement.md) items 1 to 4 for the optional self-hosted file host and [ADR 0293](0293-a-file-host-for-an-upload-by-hand.md) items 1 to 5 for `manual`. See [ADR 0122](0122-a-new-user-starts-with-a-default-file-host.md) item 9 and [ADR 0360](0360-a-temporary-area-with-a-final-address-and-the-feeds-below-a-public-address.md) for the temporary area.
2. Each v1 host can hold audio. Blossom holds media only. A connector for Git-based pages comes after v1 and holds feed XML and art only. In v1, Studio reads feeds on GitHub Pages and Codeberg Pages. These feeds are read-only. The v1 set excludes MSP 2.0 hosting.

   Research the write path before you specify a connector. A host with no researched write path has no connector. Studio treats its feeds as read-only.
3. The Rust trait uses blocking functions. The server calls them from a blocking task. The core has no async runtime.
4. Each connector reads files with an opaque version string and gives public addresses. The connector selects the version form. A write takes `Expected::Version` or `Expected::Absent`. A mismatch gives `Conflict`. On hosts with a file list, the paths are relative to the root.

   A `manual` connector reads files through their public addresses. It cannot list, write or delete files on the site. Its write verifies the uploaded bytes. See [ADR 0293](0293-a-file-host-for-an-upload-by-hand.md) items 2, 3 and 20 and [ADR 0359](0359-the-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 8 and 9.
5. The feed XML can use `write` with a byte slice. The pipeline uploads library files with `write_from`, which takes a reader, its known length and the same expected version.
6. A host that refuses credentials gives `ConnectorErrorKind::Unauthorized`. If Studio cannot connect, it gives `ConnectorErrorKind::Unavailable`.

   After Studio logs in to the SFTP host, `FX_PERMISSION_DENIED` gives `ConnectorErrorKind::PermissionDenied`. The API gives HTTP 502 `host_permission_denied`. The error notice and the SFTP add form say "The file host refused to let Studio change this folder. Give the login write permission on the folder, or select a different folder."
7. A connector can give the host file's SHA-256 with `sha256` without reading the file. The default gives no value. The inventory then reads the file.
8. Each connector task adds the form of its host type to File hosts. The form puts each secret into the vault and the other settings into the collection row.

   The connector gets each secret only from the open vault. Connectors do not keep secrets. The collection, logs and API responses contain no connector secret. A remote connector requires an open vault. See [ADR 0362](0362-vault-and-keys.md) items 1, 12 and 21 for secret storage and display.

   The host card and the picker get the type name from `hostPickerGroups`. A `local` file host and a `manual` file host show "Upload it yourself".
9. `from_row_in(row, env)` makes a connector from its row and a `HostEnv`. The environment gives the open vault, the kept blobs of its Blossom host and the write's `Signing`. `from_row` uses an environment with empty blob records and default signing. `Workspace::hosts` makes connectors for the request with the kept blobs of each Blossom host.

   The write route adds `Signing`. The match route gives `apply_folder_address` the host environment of the workspace, with the root folder of the temporary area. The connector has no collection access. See [ADR 0057](0057-the-private-network-guard-of-the-server.md) for the network policy.
10. `finish` publishes the changes of a write step. Its default does nothing. `plan_events` gives the unsigned Nostr events for a write and defaults to none. `planned_url` gives the public address of a planned file from its path and SHA-256. Its default gives `public_url`. `kept_blobs` gives the host's blob records and defaults to `None`.
11. `LocalFolder` uses the SHA-256 of the content and writes to a temporary file before it renames it. A different writer can change the file in the short interval between the check and rename. A host with a conditional write such as S3 `If-Match` can apply the condition at the write. The local folder cannot give an HTTP 301 redirect.

### List and select feeds

12. Each connector with a file list gives a read-only list. It excludes hidden folders and stops at 5000 files. The path of a listed file has a maximum of 6 parts below the root. The file name is the last part. A folder with 6 parts is a deep folder. Studio records its path and skips its contents.

    See [ADR 0322](0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) items 1 to 4 for the deep folder paths, count and notice after **Connect** and **Find Other Feeds**. See [ADR 0345](0345-catalog-and-overview.md) items 114 to 116 for the report after **Connect** and the file limit notice. For one feed, the heading is "1 feed stays read-only. Studio did not find it in this folder."
13. The core reads listed `.xml` files of 5 MB or less. Each RSS feed is a candidate with its title, medium and `podcast:guid`. The UI shows the candidates for selection and prevents a second add of a feed in the collection. See [ADR 0322](0322-deep-folders-same-guid-feeds-releases-for-an-artist-page-and-a-closed-node.md) items 5 to 7 for duplicate paths and GUIDs. See [ADR 0326](0326-feed-check.md) item 67 for a bad or missing medium tag.
14. The UI also lets the user type the path of a file that the list omits. A host card offers **Find Other Feeds**. See [ADR 0359](0359-the-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) item 29 for the menu and hosts that rename files. The temporary area omits this menu item. Studio does not scan each host when File hosts opens. The button reads the host and shows the result in its card.

   The card gives "Studio reads the folder…" during the scan. An empty result gives "Each feed in this folder is in Studio." The S3 card gives "Studio reads the bucket…" and "Each feed in this bucket is in Studio." See [ADR 0350](0350-one-found-list-in-the-card-and-a-feed-that-needs-a-step-in-the-page-search-and-the-menu.md) items 1 to 4 for the found list and its replacement.
15. The local folder list skips an unreadable subfolder, records its path and continues. It also skips an unreadable entry. When the root folder is unreadable, `list` fails. The add route reads the root folder before it saves the file host. If it cannot read the root, it saves no host. The message is "Studio cannot read this folder. Select a folder that you own."

    `connector_feeds` gives `skipped_folder_count` and `skipped_folders`. The count includes all unreadable folders. The list gives a maximum of 20 paths in sorted sequence. When the count exceeds the number of paths, the report ends with "and {M} more". The add sheet and **Find Other Feeds** show this report. The add sheet confirms the add and tells the user that Studio does not look in those folders.

### Write and confirm

16. The draft keeps the base bytes and version and the draft bytes. The diff compares the base and the draft by line. Its ID hashes the base version and draft bytes with the applicable host operations, feed move and announcement plan. The write goes through `pipeline::write_draft` and requires the current approved diff ID. A changed diff requires new approval. See [ADR 0007](0007-draft-diff-write-and-announce.md) items 1 to 5 and [ADR 0328](0328-a-feed-grant-lets-an-app-manage-the-live-items-of-a-feed.md) for granted writes.
17. The pipeline reads the live file before the write, stops on a version conflict and keeps a snapshot before replacement. To roll back, Studio makes a draft from a snapshot. The user approves its diff.

    For `manual`, see [ADR 0293](0293-a-file-host-for-an-upload-by-hand.md) items 13 and 19 to 21 for the live check, snapshot and byte comparison. For a `manual` host that keeps file names, see [ADR 0359](0359-the-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 8 and 14 to 16. On a server, **Check** compares each changed file at its public address. A full match records the write.
18. For a `manual` host that keeps file names, Studio keeps the library hash in `manual_host_files.library_sha256`. It records the hash when Studio verifies the file or the user accepts it. `manual_host_file_matches` compares the current library hash with `COALESCE(library_sha256, sha256)`. After **Use It Anyway**, the file stays accepted while its address and library hash agree.
19. The pipeline uploads and copies files, writes the feed XML, confirms the result and then makes deletions. It calls `finish` for each touched host after the uploads and feed XML, before confirmation and before it records the write. If the first `finish` fails, Studio keeps the draft and changes no collection record. The pipeline calls `finish` again after deletions. It saves each touched host's `kept_blobs` before the inventory scan.
20. Studio calls `stat` on each new file and compares its size with the library file. It does not download the file to check the size. It then requests the public addresses of each new file and the feed XML. A success status passes the public check. Studio skips the public check when the host has no public address. See [ADR 0023](0023-web-addresses-and-audio-file-facts.md) item 5 for the public request and [ADR 0351](0351-a-replaced-audio-file-keeps-its-address-and-the-track-menu-offers-the-replacement.md) item 8 for same-address audio replacement.

    A write to a folder file host completes before the public check. The person uploads the files and starts the public check. See [ADR 0336](0336-a-read-only-feed-keeps-link-changes-in-its-draft.md) items 19 to 21 and [ADR 0359](0359-the-file-host-picker-upload-it-yourself-and-the-file-hosts-page.md) items 14 to 16.

    A write to a temporary area makes no request to the final address after it puts the files. See [ADR 0360](0360-a-temporary-area-with-a-final-address-and-the-feeds-below-a-public-address.md) items 1 to 6, 9 and 11 for the first read, verification and announcement.

    A missing written file or an incorrect size gives `PipelineErrorKind::NotVerified` and HTTP 502 `write_not_verified`. The message is "Studio wrote the files, but the file host does not show them as Studio wrote them. Try again. If this occurs again, examine the files on the file host."

    An HTTP error at a public address gives `public_address_status`. No answer gives `not_reachable`. See [ADR 0360](0360-a-temporary-area-with-a-final-address-and-the-feeds-below-a-public-address.md) items 16 and 17 for the messages.
21. When confirmation fails, Studio leaves the written XML and new files on the host. The inventory shows the files, and Studio does no deletion. The draft starts from the written XML and keeps each deletion. It keeps a `confirm` operation for each new file. The operation keeps the host, the path and the library file reference of the upload or copy.

    The next write requires new approval. It compares the size on the host with the library file size and repeats the public check before deletions. See [ADR 0299](0299-feed-moves-and-retirement.md) item 45 for a refused move that stays in the draft. Item 23 gives the restoration rule for a write at the same path.

### File host address moves

22. Studio refuses an address change when a new feed address equals the earlier address of another written feed on that host. The API gives HTTP 409 `conflict` and identifies the two feeds. Studio makes no draft or change set.
23. On SFTP or S3, a stage 2 refusal after a replacement on the same host and path restores the earlier bytes. The conditional write uses the version that Studio just wrote. Studio records no placed file at that path. A retry can continue, and **Discard** keeps the earlier file. See [ADR 0348](0348-a-file-host-edit-moves-the-folder-or-the-public-address-of-its-feeds.md) items 6, 10 and 11 for these address moves.
24. If confirmation fails, a retry that passes completes the pending host address move. This also applies when the draft no longer has a feed move.

    Studio changes the connector address only after a move to that address is complete. No move to that address can remain pending. Studio also checks these conditions when the user discards a move. A written feed whose move the user discards keeps its earlier address.

### S3 and R2

25. The kind `s3` uses `rusty-s3` for signed requests and addresses and `ureq` for HTTP. The row holds the endpoint, region, bucket, address style (`path` or `virtual`), key prefix and public base address. The vault holds the access key ID and secret access key in one JSON value. The factory reads it with `secret_of`. A connector path is a key below the prefix. The prefix is empty or ends with `/`.
26. Before Studio adds an S3 host, it tests a key below the prefix. The first segment starts with `.studio-probe-`. The first PUT with `If-None-Match: *` must succeed. A second PUT with that condition and a PUT with an incorrect `If-Match` ETag must each give HTTP 412.

    When the second or third PUT gives a status other than HTTP 412, Studio refuses the host. The message is "the provider does not refuse a conditional write, so Studio cannot write to it safely". HTTP 403 gives `Unauthorized`. If Studio cannot connect, it gives `Unavailable`.

    After the conditional writes pass, Studio checks the probe through its public address. Then it deletes the probe key. See [ADR 0354](0354-a-file-host-has-setup-steps-a-test-list-and-a-full-backup.md) items 2 and 8 to 11 for the form, test sequence, Warning and cleanup.
27. `read` is GetObject, `stat` is HeadObject, and `list` is ListObjectsV2 without a delimiter. The connector follows pages of 1000 objects maximum and applies the list limits. It omits a key with a segment that starts with `.` or that exceeds `LIST_MAX_DEPTH`.

    `read` and `stat` send `Accept-Encoding: identity` to get the strong ETag of the stored object. The version is that ETag with its quotes. The stamp is `<etag>|<size>`. A single PUT and a multipart upload can give different ETags for the same content. See [ADR 0287](0287-library-and-file-operations.md) item 16 for inventory content identity.
28. `write` and `write_from` send `If-None-Match: *` for `Expected::Absent` and `If-Match` with the quoted version for `Expected::Version`. HTTP 412 gives `Conflict`. A file of 64 MiB or less uses one PutObject. A larger file uses multipart upload with parts of 16 MiB and the condition on CompleteMultipartUpload. If the multipart upload fails, the connector aborts it.
29. Each S3 write sets `Content-Type` from the path extension. An `.xml` path gets `application/rss+xml`. For other extensions, `remote::media_type_of_name` gives the media type. An unknown extension gets `application/octet-stream`.
30. `delete` compares the stamp with HeadObject and sends DeleteObject with `If-Match`. A provider that ignores the condition has a window between the check and deletion.
31. `public_url` uses the public base address and path. Without a public base address it gives no address. `sha256` gives no value and `can_redirect` gives false. A public R2 feed uses a custom domain because `r2.dev` is rate limited and serves development use.

### SFTP

32. The kind `sftp` stores the host name, port, user name, root folder, public base address, login method and host key's SHA-256 fingerprint. "Private key" stores the key and its passphrase when encrypted. "Password" stores the password. "ssh-agent" uses the user's agent and stores no secret. Only the desktop shell offers "ssh-agent".
33. Studio shows the SHA-256 fingerprint before it adds the host. The user must accept it. Each session verifies the host key before login. A different key gives `Unauthorized` and the new fingerprint. The user must accept the new key in the host settings.

    **Accept the New Key** saves the new fingerprint and starts the test again. See [ADR 0354](0354-a-file-host-has-setup-steps-a-test-list-and-a-full-backup.md) items 7 and 8 for the host key check and correction control.
34. Studio uses `ssh2` with `vendored-openssl` for the SSH session, login and host key. The core compiles libssh2 and OpenSSL. Studio opens the `sftp` subsystem on a channel and sends its own SFTP version 3 requests. Studio reads the server extensions at session start. It refuses to add a write host without `posix-rename@openssh.com`. The connector gives `NoConditions` with "the server has no posix-rename, so Studio cannot write to it safely".
35. The version is the SHA-256 of the content. The stamp uses size and modification time. The modification time has a resolution of one second. A same-size change within that second can escape the inventory.
36. The write reads the current file, calculates its SHA-256 and compares it with `Expected`. A mismatch gives `Conflict`. It writes a hidden temporary file in the same folder and uses `fsync@openssh.com` when available.

    For `Expected::Absent`, it uses `hardlink@openssh.com` and removes the temporary file. Without the extension, it uses a plain rename that fails if the target exists. For `Expected::Version`, it uses `posix-rename@openssh.com`. A concurrent writer can change the target between the version check and the rename. Network transfer makes this window longer than for a local folder. The snapshot keeps the file from before the write.
37. `list` reads each folder, applies the list limits and skips hidden names and symbolic links. A write or delete through a symbolic link gives `InvalidPath`. `delete` compares the stamp from `stat` before it removes the file. `public_url` uses the public base address and path. `sha256` gives no value and `can_redirect` gives false.

### Nostr hosts and signing keys

38. The kind `nsite` holds feed XML and media in one named site. Its row holds the public key, `d` tag, relays, Blossom servers, gateway and signing method. The NIP-5A manifest, kind 35128, is the stable pointer. A new site uses the first 8 hexadecimal characters of the feed GUID for its `d` tag. An existing site keeps its tag.
39. The kind `blossom` holds media only. Its row holds the public key, Blossom servers and signing method. The collection keeps the path, SHA-256 and size of each blob that Studio puts on this host.
40. On add, Studio fills the form from the newest NIP-65 relay list (kind 10002) and Blossom server list (kind 10063) of the key. It asks `wss://purplepag.es` and `wss://user.kindpag.es`. The user can change the addresses. A key without lists gives empty fields and "The key has no list. Type the addresses."
41. The nsite address is `https://<pubkeyB36><d>.<gateway>/<path>`. The default gateway is `nsite.lol`. The user can change it for each host.

    A file larger than the gateway limit cannot play through that gateway. The default limit is 128 MB. The Blossom address is `<first server>/<sha256>.<extension>`. Neither kind gives redirects.
42. Each form offers "Key in the vault" and "My signer". For the vault method, the user pastes an `nsec` or 64 hexadecimal characters. Studio derives the public key and does not make a key. The vault holds `{"secret_key": "<hex>"}`. A server breach can expose the key while the vault is open. [ADR 0362](0362-vault-and-keys.md) items 1 to 5.
43. "My signer" uses `window.nostr.getPublicKey` and `window.nostr.signEvent` for NIP-07, or the NIP-46 signer of the session. Review prefers the browser extension when available. NIP-46 works in each shell. [ADR 0056](0056-server-sign-in-methods-and-vault-wrappers.md) items 17 to 19.
44. Review for one feed or a change set shows **Connect a Signer** when a write needs a signer and none is connected. A different signer key gives **Connect a Different Signer** and the `signer_key_differs` message. **Write** stays off while the required signer is unavailable.

    A change set uses the events that need the user's signature from loaded diffs for feeds that still need a write. Without `window.nostr`, Review reads `GET /api/v1/signer` and reads it again after connection. When there are events to sign and the signer state is loading, **Write** stays off and the connection button stays hidden. With no event to sign, no signer row shows. The connection row gives the event count.
45. The core uses `nostr` 0.45 for events, `tungstenite` for relays and `ureq` for Blossom. `nostr` uses its default features and the additional features `nip44` and `nip46`. See [ADR 0056](0056-server-sign-in-methods-and-vault-wrappers.md) item 12 and Consequences. The core enables no other `nostr` feature. The `rand` and `os-rng` features of `nostr` stay off.
46. The core uses `secp256k1` 0.30 with default features off and `std` on. The version and features match those that `nostr` uses, so the direct dependency adds no compiled code. An update of the `secp256k1` version in `nostr` also updates the direct dependency. `secp256k1` and `secp256k1-sys` use CC0-1.0.
47. `nostr_events::sign_with_keys` is the only core function that signs a Nostr event with a key. It uses `Secp256k1::signing_only()` and gets 32 bytes of BIP-340 auxiliary random data from `getrandom::fill`. It signs the event ID with `Keys::sign_schnorr_with_aux_rand` and attaches the signature with `UnsignedEvent::add_signature`. The vault and this function use `getrandom`. The WebSocket masks in `tungstenite` use `rand` 0.10.

### Signing plan

48. The collection keeps one signing plan per feed with the diff ID and a fixed plan time. The plan expires one hour after its plan time. A diff with the same ID reuses the time when 10 minutes or more remain before expiration. When the user requests the diff after more than 50 minutes, Studio makes a new plan time. With "My signer", the user then signs again. With "Key in the vault", the core signs the events.

    The diff shows each unsigned planned event for the touched hosts. The diff ID excludes these events.
49. The signing plan gives each manifest and one Blossom authorization event per server and action when that action needs authorization. The first manifest has a `created_at` of `max(plan time, newest manifest time + 1)`. The manifest after deletions uses one second more. Each BUD-11 authorization event (kind 24242) uses the plan time and expires one hour later. It names the blobs for the action with `x` tags and the domain of one server with a `server` tag.
50. After approval and before any host change, the pipeline makes the events again with the kept time. A missing or expired plan stops the write that needs events. The user reviews again.

    With "My signer", the UI gets the signatures before the write and sends `signed_events` with `diff_id` to `POST /api/v1/feeds/{id}/write`. An absent event, a different event, a wrong key or an invalid signature stops the write before any host change. Studio uses only a signed event with the planned ID, a correct signature and the public key of the host.

    For "Key in the vault", the core signs the planned events. The connector keeps the plan from `plan_events` for the write steps. One file write has no knowledge of the other files and cannot recreate the plan.
51. Review signs the events in sequence and shows "Signing {done} of {total}…". It shows "Your signer changed an event. Studio wrote nothing." for `changed_event`.

    For `signer_refused` before any feed write, Review shows "Your signer did not sign. Studio wrote nothing."

    After one or more completed writes, Review shows "Your signer did not sign. Studio did not write this feed. Studio wrote: {titles}." When the refusal applies to a linked feed, Review uses “{failedTitle}” in place of "this feed".

    The write API gives HTTP 409 `signature_required` for a missing event. It gives HTTP 422 `signature_invalid` for an invalid signature or a different key.

    A missing or expired plan gives HTTP 409 `plan_expired`. For `plan_expired`, Review reads the diff again. It says "The plan of this write expired. Examine the changes again, then write."

### nsite and Blossom operations

52. For nsite, the connector displays the newest manifest with the changes staged for the write. A Studio path `a/b.mp3` is `/a/b.mp3` in the manifest. A write reads the newest manifest from each relay and compares the path with `Expected`. A mismatch gives `Conflict`.

    The manifest event ID identifies the site version. Each path uses the SHA-256 from its `path` tag as its stamp and version, in `sha256:<hex>` form from `digest::content_version`. Its size comes from the write or a HEAD request to a Blossom server.
53. For nsite and Blossom, the connector calculates the SHA-256 and puts streamed bytes in a temporary file. A byte slice can stay in memory. A large stream needs space for one temporary copy. The connector uploads the blob to the first server and mirrors it to the other servers of the host. `sha256` reads the manifest or the kept record without downloading the blob.
54. nsite holds path changes in memory and publishes one NIP-5A manifest for each changed write step. Its tags include `path`, `server`, `d` and the aggregate `x` tag. Before publication, `finish` reads the newest manifest from each relay. If the newest differs from the one at the start of the step, Studio gives `Conflict` and publishes nothing.

    It publishes the signed manifest to each relay and reads each relay again. A newer manifest from another client gives `Conflict`. The relays have no compare-and-swap. Studio shows the site as inconsistent until each relay gives the same manifest.
55. An nsite deletion removes the manifest path and does not delete its blob from the servers. A write with deletions publishes two manifests. It publishes one before confirmation and one after deletions. Studio never deletes a blob that a manifest of the host references.
56. Blossom uses the SHA-256 of the content as its version and stamp. A Blossom write records the blob for its path. A deletion removes that record. Studio sends a signed deletion to each server only when no other record of that host references the same SHA-256.

### Test servers

57. The `studio-core` `testing` feature gives a shared suite that exercises connectors through the trait. `LocalFolder` and each remote connector pass it. Each check starts with one connector on a new empty host. The suite checks that a write and a deletion each keep their effect after `finish`.
58. The `testing` module supplies a small S3 server and a small Blossom server with the endpoints the connectors use. nsite also uses a small blocking test relay. SFTP uses the system OpenSSH `sshd` on a free loopback port with a temporary configuration and keys. CI installs `openssh-server`. Without `sshd`, the SFTP tests stop with "the SFTP tests need the OpenSSH sshd program. Install openssh-server." No automated test sends a request to a host outside the computer.
59. Test each signing method. The connector task identifies checks that need real hosts. They stay open until the operator can do them with hosts of those types.

## Rejected Options

- One generic HTTP PUT connector cannot apply the authentication and version rules of different hosts.
- An async connector trait adds boxed futures to trait objects, and the SFTP library uses blocking calls. The AWS SDK and `object_store` require an async runtime.
- A modification time alone cannot identify a file version because a copy or restore can preserve the time.
- A check through only the connector cannot detect a stale public address. A public check alone cannot confirm a host without a public address.
- Restoring old feed XML after a failed confirmation adds a second write that can also fail.
- Git pages in v1 would exclude audio or depend on file, site and publication limits.
- Omitting the S3 provider test can let a write overwrite a concurrent change without an error.
- S3 SHA-256 metadata would require two reads in `write_from`. The pipeline already records the uploaded content hash.
- AWS website redirects and Apache `.htaccess` depend on the provider. See [ADR 0299](0299-feed-moves-and-retirement.md) items 64 and 68 for pointer files.
- SFTP delete before rename leaves the feed temporarily absent. The user's `known_hosts` file is unavailable in the server shell.
- `s3s-fs` ignores `If-Match` on DeleteObject. A Docker SFTP test server requires Docker on each test computer and in CI.
- `route96` has no license file. A custom SSH transport adds risk and a patch of the C bindings adds maintenance without a libssh2 `posix-rename` call.
- One signing method excludes users with a different key setup or requires a signer interaction for each write.
- One manifest per path would publish and sign many events for one release. A signer step during a write would require a saved state for continuation.
- Putting the events in the diff ID would make the ID depend on the plan time and could invalidate signatures after a reload.
- Using the SHA-256 as the Blossom path would prevent writing different bytes to one logical path.
- Giving the collection to the connector factory would let connectors change collection state outside the pipeline.
- Enabling `os-rng` for `nostr` would add a random source. A Studio implementation of BIP-340 would replace the tested library.

## Open Points

- The Git pages connector decision will set the time limit for the public address after a write.
- A write over an existing Blossom path leaves the earlier blob on the servers.
- An nsite list fails when a manifest path has no available blob. A `HEAD` response with HTTP 200 and no `Content-Length` looks like a missing blob.
- Real R2 bucket: check conditional DeleteObject and CompleteMultipartUpload. Check these operations with Garage, B2, Wasabi, Spaces, Ceph and Versity.
- Check the `Content-Type` of feed XML and `Range` for audio on real hosts and gateways.
- Check whether podcast apps and Podcast Index accept an nsite gateway feed address. Check relay event size limits with a manifest of 500 paths.
- The Phase 9 plan still lists Docker checks with MinIO and Garage. [Phase plan](../plans/studio-v1-phase-plan.md#phase-9-remaining-connectors).
- Real SFTP host: write a release with "Password" and with "ssh-agent". Play a track in a podcast app.
- Real nsite host: write a release with "My signer" in a browser extension. Play a track from the gateway in a podcast app.
- On a change set with a relay host and no signer, connect through **Connect a Signer**. Check that **Write** writes each feed.
- Real R2 bucket: play a track of a new release from its public address.
- Desktop folder add: use `/tmp` with "Upload it yourself". Check the unreadable folder report and one host card. [Operator human checks](../runbooks/operator-human-checks.md).
- Check whether the installed desktop app can use a NIP-07 extension. See [ADR 0056](0056-server-sign-in-methods-and-vault-wrappers.md) item 19 for NIP-46 support in both shells.
- For the Amber nsite write check, see [ADR 0056](0056-server-sign-in-methods-and-vault-wrappers.md#verification). For real provider setup and test rows, see [ADR 0354](0354-a-file-host-has-setup-steps-a-test-list-and-a-full-backup.md) items 2 to 12 and the [operator human checks](../runbooks/operator-human-checks.md).

## How This Decision Is Checked

- `crates/core/src/connector/suite.rs` checks the common write and delete behavior after `finish`. The connector modules run the suite. Their tests also check probe cleanup in `s3.rs`, changed SFTP keys in `sftp.rs`, relay conflict and consistency in `nsite.rs`, and shared blob deletion in `blossom.rs`.
- `crates/core/src/connector/sftp_wire.rs` checks SFTP version 3 requests against `sshd`. It checks the OpenSSH extensions and replacement with `posix-rename`.
- `crates/core/src/discover.rs` checks that the folder scan selects RSS. `crates/api/src/tests.rs` checks unreadable folders, signing events in the diff, missing signatures and a write with a NIP-46 test signer.
- `crates/core/tests/pipeline.rs` checks `finish` after the feed XML write and after deletions. It checks confirmation without a media read, no deletion with an incorrect size, and retry with a new diff approval.
- `crates/core/src/nostr_events.rs` verifies a signed event and checks the refusal of a different key.
- `crates/api/ui-tests/signing.test.mjs` checks signing order, signer errors and the signer control. `crates/api/ui-tests/addfeeds.test.mjs` checks the skipped folder report.
- Walk the S3 form, provider refusal and safe host card with local server fixtures. In the SFTP form, check the fingerprint step, safe card and acceptance of a changed key. Check the nsite and Blossom forms, list defaults, card data, relay state and signer step. Use `tools/drive-ui.mjs`. Check both themes and the one-column forms and touch targets at 390 px.
- In each theme, examine a `confirm` operation in Review. Its label is "Confirm". Its note is "Studio makes sure that the file host gives this file."
- At 1280 px and 390 px, examine the deep folder notice with a long path. Examine the "Same GUID" mark and the sheet "Files with the same GUID". After **Connect**, check that the card has one found list and one deep folder notice.
- Check an nsite card when one relay lacks the newest manifest. Check that the card shows no secret key. In Review, check the signing summary, signer control and notice when no signer is available.
- Walk the folder add with unreadable subfolders and check the report. In a change set Review, check the signer control and **Write** before and after connection. Check that a Review with no events has no signer control.
- Do the real-host and desktop checks in Open Points. [Operator human checks](../runbooks/operator-human-checks.md).

## Item Map

| Earlier item | Item |
| --- | --- |
| ADR 0006 | 1: 1 · 2: 4, 12 · 3: 1, 2 · 4: 2 · 5: 2 · Consequences: 2, 38, 53, 54 · Invariants: 4, 8 |
| ADR 0015 | 1: 3 · 2: 4 · 3: 4 · 4: 11 · 5: 16 · 6: 16 · 7: 16 · 8: 17 · 9: 17 · 10: 17 · Consequences: 11 · Invariants: 16, 17 |
| ADR 0019 | 1: 12, 13 · 2: 4, 12 · 3: 12 · 4: 13 · 5: 13 · 6: 14 · 7: 12 · Consequences and invariants: 12 |
| ADR 0043 | 1: completed sequence · 2: 57, 58 · 3: 5 · 4: 6 · 5: 8, 9 · 6: 7 · 7: 20 · 8: 20 · 9: 21, 23 · 10: 1, 2 · 11: completed sequence · 12: 2 · 13: 38 · 14: 11, 27, 31, 35, 37, 41, 52, 56 · 15: 58 · Consequences: 2, 20, 21 and Open Points · Invariants: 8, 21, 57 |
| ADR 0044 | 1: 38, 42 · 2: 42, 45, 47 · 3: 43, 50 · 4: 50 · 5: 49, 54 · 6: 54 · Consequences: 42, 50, 54, 59 · Invariants: 8, 50 |
| ADR 0045 | 1: 25, 34, 45, 46 · 2: 45 · 3: 57, 58 · 4: 8 · 5: 59 · Consequences: 34, 58, 59 · Invariants: 3, 58 |
| ADR 0046 | 1: 25 · 2: 8, 25 · 3: 25 · 4: 26 · 5: 26 · 6: 26 · 7: 27 · 8: 27 · 9: 28 · 10: 28 · 11: 29 · 12: 30 · 13: 31 · 14: 31 · Consequences: 26, 27 and Open Points · Invariants: 8, 28 |
| ADR 0047 | 1: 32 · 2: 32 · 3: 33 · 4: 33 · 5: 34 · 6: 34 · 7: 35 · 8: 36 · 9: 36 · 10: 37 · 11: 37 · 12: 37 · Consequences: 34, 35, 58 · Invariants: 8, 33 |
| ADR 0048 | 1: 38 · 2: 39 · 3: 40 · 4: 38 · 5: 41 · 6: 10, 19, 54 · 7: 19 · 8: 52 · 9: 49, 54 · 10: 52, 53 · 11: 55 · 12: 53, 56 · 13: 41, 53 · 14: 47, 50 · 15: 48, 49, 50 · 16: 50 · 17: 48, 49, 50 · Consequences: 41, 54, 55 and Open Points · Invariants: 50, 55 |
| ADR 0050 | 1: 43 · 2: 40 · 3: 42 · 4: 9 · 5: 9 · 6: 10 · 7: 19 · 8: 19 · 9: 57 · 10: 48 · 11: 48 · 12: 50 · 13: 49 · 14: 52, 54 · 15: 54 · 16: 53 · 17: 52 · 18: 39 · 19: 41 · 20: 56 · Consequences: 48, 53 and Open Points · Invariants: 50, 55, 56 |
| ADR 0051 | 1: 46 · 2: 47 · 3: 45 · Consequences: 46, 47 · Invariants: 45, 47 |
