# The English texts of the page (musicindex ADR 0162).

## Sizes. The unit has 1,024 of the unit before it.

size-b = { $value } B
size-kb = { $value } KB
size-mb = { $value } MB
size-gb = { $value } GB
size-tb = { $value } TB
# The full size of an audio file, in the rows of "Properties".
size-in-bytes =
    { $count ->
        [one] { $count } byte
       *[other] { $count } bytes
    }

## Numbers

# A share of a payment. The space before the sign does not break.
percent = { $value }{ "\u00A0" }%

## The roles of a page. A message can use one of these messages, for example
## `{ role-noun }`. It then gets the same `$role`.

role-word =
    { $role ->
        [label] Label
        [hosting] Publisher
        [curator] Curator
        [producer] Producer
        [host] Host
        [author] Author
        [network] Network
        [sponsor] Sponsor
       *[artist] Artist
    }
role-noun =
    { $role ->
        [label] label
        [hosting] publisher
        [curator] curator
        [producer] producer
        [host] host
        [author] author
        [network] network
        [sponsor] sponsor
       *[artist] artist
    }
# With its article.
role-noun-a =
    { $role ->
        [label] a label
        [hosting] a publisher
        [curator] a curator
        [producer] a producer
        [host] a host
        [author] an author
        [network] a network
        [sponsor] a sponsor
       *[artist] an artist
    }
role-nouns =
    { $role ->
        [label] labels
        [hosting] publishers
        [curator] curators
        [producer] producers
        [host] hosts
        [author] authors
        [network] networks
        [sponsor] sponsors
       *[artist] artists
    }

## account.js

account-sign-in-with-email = Sign in with Email
account-sign-in-with-a-signer = Sign in with a Signer Extension
account-sign-in-with-amber-or = Sign in with Amber or a Bunker
account-sign-in-with-a-passkey = Sign in with a Passkey
account-passphrase = Passphrase
account-change-the-passphrase = Change the Passphrase
account-the-sign-in-method-does = The sign-in method does not open the vault. Use the Recovery Key.
account-the-vault-changed-during-the = The vault changed during the sign-in. Sign in again.
account-the-email-address-or-the = The email address or the passphrase is not correct.
account-another-account-has-this-email = Another account has this email address.
account-sign-up-needs-an-invite = Sign-up needs an invite code that nobody used.
account-the-sign-in-request-is = The sign-in request is too old or was used already. Try again.
account-too-many-sign-in-attempts = Too many sign-in attempts. Try again later.
account-the-server-is-busy-try = The server is busy. Try again in a short time.
account-your-session-ended-sign-in = Your session ended. Sign in again.
account-the-key-does-not-open = The key does not open the vault.
account-studio-found-no-signer-extension = Studio found no signer extension in this browser.
account-add-a-new-sign-in = Add a new sign-in method first.
account-this-method-cannot-sign-in = This method cannot sign in to the account. Use a different method.
account-this-passkey-manager-cannot-open = This passkey manager cannot open the vault. Use iCloud Keychain or Google Password Manager, or a different method.
account-the-passkey-was-not-accepted = The passkey was not accepted. Try again or use a different method.
account-the-passkey-request-was-cancelled = The passkey request was cancelled or timed out. Try again.
account-this-browser-cannot-give-the = This browser cannot give the passkey data that Studio needs. Use a different method.
account-this-passkey-is-already-in = This passkey is already in use. Use a different passkey manager or device.
account-this-is-the-last-way = This is the last way to sign in to the account. Add a different method first.
account-give-the-passkey-a-name = Give the passkey a name of 1 to 64 characters.
account-unlock-the-vault-first = Unlock the vault first.
account-this-change-needs-a-new = This change needs a new unlock. Unlock Studio or sign in again, then try again.
account-use-the-recovery-key = Use the Recovery Key
account-the-signer-did-not-give = The signer did not give the vault key.
account-the-server-cannot-connect-to = The server cannot connect to this relay, because it is not a public address.
account-the-signer-gave-no-answer = The signer gave no answer in time. Open the signer app and try again.
account-studio-cannot-reach-the-relay = Studio cannot reach the relay of the signer. Try again later.
account-this-is-not-a-bunker = This is not a bunker address. It starts with bunker:// and names a relay.
account-the-signer-refused-the-request = The signer refused the request. Allow the request in the signer app and try again.
account-the-signer-gave-an-answer = The signer gave an answer that Studio does not accept. Use a different signer.
account-the-connection-ended-start-a = The connection ended. Start a new connection.
account-the-signer-is-not-connected = The signer is not connected yet.
account-a-sign-in-with-this = A sign-in with this signer is already in progress.
account-this-session-has-no-connected = This session has no connected signer. Sign in with the signer again.
account-the-vault-has-no-key = The vault has no key for this signer.
account-something-went-wrong-try-again = Something went wrong. Try again.
account-the-account-or-the-recovery = The account or the recovery key is not correct.
account-waiting-for-the-signer-the = Waiting for the signer… The time limit is 5 minutes.
account-did-you-make-your-account = Did you make your account in a different way?
# `$text` says what the signer did not do. `$said` is the error of the signer.
account-the-signer-said = { $text } The signer said: { $said }
account-your-first-recovery-key-does = Your first recovery key does not open this vault.
account-unlock-studio-again-to-change = Unlock Studio again to change how you sign in.
# The first name of a new passkey.
account-passkey-number = Passkey { $number }

## addfeeds.js

addfeeds-artist = Artist
addfeeds-label = Label
addfeeds-publisher = Publisher
addfeeds-release = Release
addfeeds-show = Show
addfeeds-no-role = No role
addfeeds-in-your-collection = In your collection
addfeeds-publisher-feeds-on-music-index = Publisher feeds on Music Index
addfeeds-releases-on-music-index = Releases on Music Index
addfeeds-untitled-playlist = Untitled playlist
addfeeds-untitled-release = Untitled release
addfeeds-connect-the-file-host-of = Connect the File Host of This File
addfeeds-results = ‹ Results
addfeeds-type-the-name = Type the Name
addfeeds-add-from-a-file-host = Add from a File Host Folder…
addfeeds-add-from-msp-2-0 = Add from MSP 2.0 Backups…
addfeeds-yours-in-studio = Yours · In Studio
addfeeds-yours = Yours
addfeeds-in-studio = In Studio
addfeeds-leave-out-the-fee = Leave out the fee
addfeeds-play-counter-op3-counts-the = Play counter: OP3 counts the plays of the new release.
addfeeds-the-release-then-has-no = The release then has no payment recipient. Add your address on the tab Payments after the make.
addfeeds-find-a-release-to-copy = Find a Release to Copy
addfeeds-find-a-release-to-copy-2 = Find a release to copy
addfeeds-find-a-show-to-copy = Find a Show to Copy
addfeeds-find-a-show-to-copy-2 = Find a show to copy
addfeeds-find-a-playlist-to-copy = Find a Playlist to Copy
addfeeds-find-a-playlist-to-copy-2 = Find a playlist to copy
addfeeds-find-an-artist-page = Find an Artist Page
addfeeds-find-an-artist-page-2 = Find an artist page
addfeeds-find-a-label-page = Find a Label Page
addfeeds-find-a-label-page-2 = Find a label page
addfeeds-find-a-publisher-page = Find a Publisher Page
addfeeds-find-a-publisher-page-2 = Find a publisher page
addfeeds-find-an-artist-or-label = Find an Artist or Label Page
addfeeds-find-an-artist-or-label-page = Find an artist or label page
addfeeds-from-the-tracks-no-tracks = From the tracks (no tracks yet)
addfeeds-from-the-tracks-2 = From the tracks
addfeeds-make-the-release = Make the Release
addfeeds-making-the-release = Making the Release…
addfeeds-make-the-page = Make the Page
addfeeds-making-the-page = Making the Page…
addfeeds-make-the-show = Make the Show
addfeeds-making-the-show = Making the Show…
addfeeds-make-the-playlist = Make the Playlist
addfeeds-making-the-playlist = Making the Playlist…
addfeeds-studio-stopped-at-5000-files = Studio stopped at 5000 files. Connect a smaller folder, for example the folder that holds your feeds.
addfeeds-add-from-a-file-host-folder = Add from a File Host Folder
addfeeds-add-from-msp-2-0-backups = Add from MSP 2.0 Backups
addfeeds-make-a-new-show = Make a new show
addfeeds-make-a-new-playlist = Make a new playlist
addfeeds-new-release = New release
addfeeds-untitled-page = Untitled page
addfeeds-playlist = Playlist
addfeeds-makes-a-new-page-from-it = Makes a new { role-noun } page from it
addfeeds-make-it-a-page =
    Make It { $role ->
        [artist] an
       *[other] a
    } { role-word } Page
addfeeds-make-this-a-page = Make { $title } { role-noun-a } page
addfeeds-studio-gives-this-feed-the-role = Studio gives this feed the role { role-noun }.
addfeeds-make-a-new-role-page = Make a New { role-word } Page
addfeeds-names-this-publisher-feed = { $title } names this publisher feed. Use it as the { role-noun } page, or make a new { role-noun } page.
addfeeds-makes-a-new-page-from = Makes a new { role-noun } page from { $title }.
addfeeds-names-no-publisher-feed = { $title } names no publisher feed and no { role-noun }. Go back and select a different result, or type the name.
addfeeds-leave-out-the-website = Leave out the website { $text }
addfeeds-leave-out-the-recipient =
    { $count ->
        [one] Leave out the recipient { $text } in { $count } track
       *[other] Leave out the recipient { $text } in { $count } tracks
    }
addfeeds-values-point-to =
    { $count ->
        [one] { $count } value points to { $host }
       *[other] { $count } values point to { $host }
    }
addfeeds-count-tracks =
    { $count ->
        [one] { $count } track
       *[other] { $count } tracks
    }
addfeeds-count-payment-recipients =
    { $count ->
        [one] { $count } payment recipient
       *[other] { $count } payment recipients
    }
addfeeds-count-linked-feeds =
    { $count ->
        [one] { $count } linked feed
       *[other] { $count } linked feeds
    }
addfeeds-the-description-and-the-artwork = the description and the artwork
# $contents is a list, such as "2 tracks and 1 payment recipient".
addfeeds-copies-from = Copies { $contents } from { $title }.
addfeeds-selected-feeds-not-in-this-list =
    { $count ->
        [one] { $count } selected feed is not in this list
       *[other] { $count } selected feeds are not in this list
    }
addfeeds-studio-could-not-read-the-file-of = Studio could not read the feed file of { $title }. No tracks and no payment recipients are copied.
addfeeds-studio-could-not-read-the-found-feed = Studio could not read the feed file of the found feed. No tracks and no payment recipients are copied.
# $step is the text of the error.
addfeeds-studio-did-not-download-the-files-of = Studio did not download the files of { $title }. { $step }
addfeeds-studio-did-not-download-the-files-of-the-copy = Studio did not download the files of the copy. { $step }
addfeeds-bring-audio =
    { $audio ->
        [one] Bring the audio file to my file host
       *[other] Bring the { $audio } audio files to my file host
    }
addfeeds-bring-images =
    { $images ->
        [one] Bring the cover to my file host
       *[other] Bring the { $images } images to my file host
    }
addfeeds-bring-audio-and-images =
    { $audio ->
        [one]
            { $images ->
                [one] Bring the audio file and the cover to my file host
               *[other] Bring the audio file and the { $images } images to my file host
            }
       *[other]
            { $images ->
                [one] Bring the { $audio } audio files and the cover to my file host
               *[other] Bring the { $audio } audio files and the { $images } images to my file host
            }
    }
addfeeds-studio-downloads-them-now-with-size = Studio downloads them now ({ $size }). The first write puts them on "{ $host }".
addfeeds-studio-downloads-them-now = Studio downloads them now. The first write puts them on "{ $host }".
addfeeds-type-the-name-of-the-host = Type the name of the person who hosts { $name }.
addfeeds-does-not-name-its-role = { $name } does not name its { role-noun }. Type the name.
addfeeds-takes-the-role-of = Takes the { role-noun } of { $name }. Links { $name } to this page.
addfeeds-only-the-name-is-copied = Studio could not read the feed file of { $name }. Only the name is copied.
addfeeds-artist-or-label = Artist or label
addfeeds-album = Album
addfeeds-ep = EP
addfeeds-single = Single
addfeeds-from-the-tracks-with-kind = From the tracks ({ $label })
addfeeds-title = Title
addfeeds-artist-name = Artist name
addfeeds-name = Name
addfeeds-show-title = Show title
addfeeds-playlist-name = Playlist name
addfeeds-author = Author
addfeeds-add-a-file-host = + Add a File Host
addfeeds-did-not-look-in-folders =
    { $count ->
        [one] Studio did not look in { $count } folder, because it is too deep below the start folder:
       *[other] Studio did not look in { $count } folders, because they are too deep below the start folder:
    }
addfeeds-did-not-look-in-or-more-folders = Studio did not look in { $count } or more folders, because they are too deep below the start folder:
addfeeds-and-more = and { $count } more
addfeeds-to-see-the-feeds-in-it = To see the feeds in it, select { $action } and give the folder that holds the feeds.
addfeeds-to-see-the-feeds-in-them = To see the feeds in them, select { $action } and give the folder that holds the feeds.
addfeeds-studio-cannot-read-folders =
    { $count ->
        [one] Studio cannot read { $count } folder. Studio did not look in it:
       *[other] Studio cannot read { $count } folders. Studio did not look in them:
    }
addfeeds-feeds-stay-read-only =
    { $count ->
        [one] { $count } feed stays read-only. Studio did not find it in this folder.
       *[other] { $count } feeds stay read-only. Studio did not find them in this folder.
    }
addfeeds-make-a-new-page =
    { $role ->
        [artist] Make a new artist page
        [label] Make a new label page
        [hosting] Make a new publisher page
       *[other] Make a new artist or label page
    }
addfeeds-new-release-for = New release for { $parent }
addfeeds-fill-the-form-from-a-release = Fill the form from a release.

## addressrow.js

addressrow-no-address = No address
addressrow-the-address = the address
addressrow-actions = Actions
addressrow-account = Account { $account }

## announce.js

announce-no-index-learns-about-this = No index learns about this write until it reads the feed by itself.
announce-studio-sends-it-when-check = Studio sends it when Check the Addresses finds the feed at its public address.
announce-studio-sends-it-30-seconds = Studio sends it 30 seconds after the write.
announce-studio-announces-the-address-that = Studio announces the address that you paste.
announce-no-podping-this-feed-has = No podping: this feed has no public address.
announce-no-podping-this-write-deletes = No podping: this write deletes the feed file.
announce-no-podping-this-feed-is = No podping: this feed is hidden.
announce-no-podping-this-write-does = No podping: this write does not change the feed.
announce-no-announcement-yet = No announcement yet.
announce-studio-sends-it-at = Studio sends it at { $time }, after the wait of Music Index.
announce-send-a-podping = Send a podping
announce-waiting-studio-sends-it-at = Waiting. Studio sends it at { $time }.
announce-waiting-studio-tries-again-at = Waiting. Studio tries again at { $time }. Last error: { $error }
announce-sent-at = Sent at { $time }.
announce-failed-at = Failed at { $time }: { $error }

## app.js

app-more-name = More: { $name }
app-file-actions = File actions
app-uploading-name = Uploading { $name }…
app-uploading-name-bytes = Uploading { $name }: { $bytes } of { $size } bytes
app-all-files = All files
app-not-in-a-feed = Not in a feed
app-different-on-the-site = Different on the site
app-studio-could-not-upload-name = Studio could not upload { $name }.
app-studio-could-not-complete-replacement = Studio could not complete the replacement of { $name }
app-subfolders = Subfolders
app-file-size-bytes = { $size } bytes
app-test-of-name = Test of { $name }
app-back-up-name = Back up { $name }
app-backup-file-count =
    { $count ->
        [one] { $count } file
       *[other] { $count } files
    }
app-the-zip-lists-each-unread-file = When a file does not read, the zip has a list of it in <file>{ $file }</file>.
app-last-backup =
    Last backup { $date }: { $count ->
        [one] { $count } file
       *[other] { $count } files
    }
app-back-up-files = Back Up { $count } Files
app-file-host-name = File host: { $name }
app-file-host = File host
app-show-the-files = Show the { $count } files
app-public-address-of-the-kind =
    Public address of the { $kind ->
        [bucket] bucket
       *[folder] folder
    }
app-feeds-get-a-new-address =
    { $count ->
        [one] { $count } feed gets
       *[other] { $count } feeds get
    } a new address.
app-feed-with-address = Feed: <address>{ $address }</address>
app-folder-with-address = Folder: <address>{ $address }</address>
app-older-manifest = older manifest { $id }
app-studio-found-a-different-layout = Studio found a different layout on this host: <layout>{ $layout }</layout>
app-count-of-count-match = { $matched } of { $count } match
app-not-at-its-address-yet = Not at its address yet
app-move-those-feeds-to-a-different-host = Move those feeds to a different file host, or remove them from your collection.
app-studio-added-the-file-host = Studio added the file host “{ $name }”.
app-studio-found-the-public-address = Studio found the public address of “{ $name }” from its feeds.
app-the-feeds-give-different-addresses = The feeds in “{ $name }” give different public addresses.
app-studio-did-not-set-a-public-address = Studio did not set a public address for the folder. The file host card lists the feeds.
# The words for a file host with no known name.
app-file-host-fallback = file host
app-it-is-written-or-discarded = It is written or discarded.
app-open-name = Open { $name }
app-close-name = Close { $name }
app-drag-name = Drag { $name }
# `$mark` is the text of the state mark of a row, and `$name` is the row.
app-mark-in-name = { $mark } in { $name }
# A part of the name of a feed row, after a comma.
app-row-changes-in-the-library-folder = changes in the library folder
app-sort = Sort
app-artist-pages = Artist pages
app-no-match-for-the-search =
    No { $kind ->
        [feed] feed
       *[release] release
    } has “{ $query }”.
# The hidden word after the count of a heading on Overview.
app-overview-count-word =
    { $kind ->
        [podcast] { $count ->
            [one] podcast
           *[other] podcasts
        }
        [playlist] { $count ->
            [one] playlist
           *[other] playlists
        }
       *[release] { $count ->
            [one] release
           *[other] releases
        }
    }
app-add-menu = Add
app-an-artist = An artist
app-a-label = A label
app-studio-found-changes-in-the-library =
    Studio found { $count ->
        [one] { $count } change
       *[other] { $count } changes
    } in the library folder.
app-no-account = No account?
app-lost-your-sign-in = Lost your sign-in?
app-added-on-date = added { $date }
app-type-to-confirm =
    Type { $kind ->
        [email] your email address
       *[npub] your npub
    } to confirm
# `index.strong` gives the sentence before this message.
app-address-and-your-feed-address = <index>{ $index }</index>. Your feed is at <own>{ $own }</own>.
app-more-for-the-podping = More for the podping
app-actions-for-name = Actions for { $name }
app-the-imported-vault-needs-a-passphrase = The imported vault needs a passphrase on this computer.
app-studio-does-not-answer-make = Studio does not answer. Make sure that it is still running.
app-change-the-artwork = Change the artwork
app-details = Details
app-try-again = Try Again
app-the-passphrase-is-not-correct = The passphrase is not correct.
app-the-passphrase-is-too-short = The passphrase is too short.
app-the-passphrase-is-too-easy = The passphrase is too easy to guess.
app-studio-did-not-find-this = Studio did not find this file.
app-this-path-is-not-in = This path is not in the folder.
app-this-file-is-not-a = This file is not a feed that Studio can read.
app-give-the-full-path-of = Give the full path of the folder, for example /home/me/feeds.
app-studio-did-not-find-this-folder = Studio did not find this folder on this computer.
app-studio-cannot-read-this-folder = Studio cannot read this folder. Select a folder that you own.
app-give-this-file-host-a = Give this file host a public address first, in File hosts.
app-a-file-exists-at-this = A file exists at this path already.
app-give-a-full-address-start = Give a full address. Start it with https:// or http://.
app-that-path-is-not-in = That path is not in the folder.
app-studio-did-not-find-the = Studio did not find the file.
app-that-file-is-not-a = That file is not a feed that Studio can read.
app-no-connection-to-studio = No connection to Studio.
app-this-search-cannot-run = This search cannot run.
app-music-index-gave-a-bad = Music Index gave a bad answer.
app-music-index-did-not-answer = Music Index did not answer.
app-studio-did-not-find-the-guid = Studio did not find the GUID.
app-go-live-refused = Go Live refused.
app-studio-could-not-finish-this = Studio could not finish this.
app-clear = Clear
app-now = Now
app-use-the-release-date = Use the Release Date
app-duration = Duration
app-minutes-and-seconds-for-example = Minutes and seconds, for example 4:21.
app-studio-read-the-feed-at = Studio read the feed at this address
app-the-self-link-in-the = The self link in the feed
app-the-public-address-of-the = The public address of the folder
app-the-new-feed-address-in = The new feed address in the feed
app-not-known = Not known
app-other-sources-give-a-different = Other sources give a different address.
app-too-easy-to-guess = Too easy to guess.
app-protect-your-keys = Protect your keys
app-this-step-keeps-a-secret = This step keeps a secret, so Studio makes a vault for it first. Your passphrase or recovery key opens the vault.
app-make-the-vault = Make the Vault
app-the-passphrases-are-not-the = The passphrases are not the same.
app-continue = Continue
app-passphrase = Passphrase
app-type-the-passphrase-again = Type the passphrase again
app-unlock-on-this-computer = Unlock on this computer
app-make-a-recovery-key-in = Make a recovery key, in case I forget the passphrase
app-saving = Saving…
app-making-the-vault = Making the Vault…
app-write-down-your-recovery-key = Write down your recovery key
app-studio-shows-this-key-one = Studio shows this key one time only. With it, you can open the vault if you forget your passphrase.
app-i-wrote-down-the-recovery = I wrote down the recovery key in a safe place
app-recovery-key = Recovery key
app-add-the-file-host = Add the File Host
app-adding = Adding…
app-name = Name
app-does-your-site-keep-your = Does your site keep your folder and file names?
app-studio-could-not-add-the = Studio could not add the file host.
app-folder = Folder
app-choose-folder = Choose Folder…
app-public-address-of-the-folder = Public address of the folder (recommended)
app-this-site-keeps-the-address = This site keeps the address when I replace a file
app-access-key-id = Access key ID
app-secret-access-key = Secret access key
app-studio-keeps-this-key-in = Studio keeps this key in your vault.
app-private-key = Private key
app-paste-the-text-of-the = Paste the text of the key file, such as id_ed25519. Studio keeps it in your vault.
app-passphrase-of-the-key-optional = Passphrase of the key (optional)
app-password = Password
app-studio-keeps-it-in-your = Studio keeps it in your vault.
app-private-key-of-the-site = Private key of the site
app-paste-the-nsec-of-the = Paste the nsec of the key. Studio keeps it in your vault.
app-enter-the-key = Enter the key
app-cancel = Cancel
app-studio-could-not-save-the = Studio could not save the key.
app-testing = Testing…
app-test-and-save = Test and Save
app-add-the-bucket = Add the Bucket
app-testing-the-bucket = Testing the Bucket…
app-studio-cannot-write-to-this = Studio cannot write to this provider safely
app-the-provider-refused-the-access = The provider refused the access key.
app-studio-cannot-connect-to-the = Studio cannot connect to the endpoint.
app-unlock-the-vault-first = Unlock the vault first.
app-studio-could-not-connect-the = Studio could not connect the file host.
app-address-style = Address style
app-path-style = Path style
app-virtual-host-style = Virtual host style
app-provider = Provider
app-name-optional = Name (optional)
app-studio-uses-the-bucket-name = Studio uses the bucket name when you leave this empty.
app-endpoint-address = Endpoint address
app-the-s3-api-address-that = The S3 API address that your provider gives.
app-region = Region
app-use-the-region-code-from = Use the region code from your provider.
app-bucket = Bucket
app-folder-in-the-bucket-optional = Folder in the bucket (optional)
app-public-address-of-the-bucket = Public address of the bucket (optional)
app-the-https-address-that-publishes = The HTTPS address that publishes the files in the bucket.
app-accept-and-add-the-server = Accept and Add the Server
app-studio-did-not-find-this-folder-on = Studio did not find this folder on the server.
app-studio-cannot-write-to-this-server = Studio cannot write to this server safely
app-the-server-refused-the-login = The server refused the login.
app-studio-cannot-connect-to-the-server = Studio cannot connect to the server.
app-host-key-fingerprint = Host key fingerprint
app-back = Back
app-studio-uses-the-host-name = Studio uses the host name when you leave this empty.
app-server = Server
app-port = Port
app-user-name = User name
app-folder-on-the-server = Folder on the server
app-the-folder-that-holds-your = The folder that holds your feed files. It is often not the first folder after the login.
app-public-address-of-the-folder-optional = Public address of the folder (optional)
app-the-web-address-that-publishes = The web address that publishes this folder.
app-login = Login
app-studio-uses-the-keys-of = Studio uses the keys of the ssh-agent on this computer, and keeps no secret.
app-connecting = Connecting…
app-connect = Connect
app-signing = Signing
app-asking-your-signer = Asking Your Signer…
app-use-my-signer = Use My Signer
app-public-key = Public key
app-the-key-has-no-list = The key has no list. Type the addresses.
app-this-private-key-is-not = This private key is not the key of the public key.
app-studio-cannot-connect-to-the-relays = Studio cannot connect to the relays or the servers.
app-add-the-site = Add the Site
app-release-optional = Release (optional)
app-no-release = No release
app-studio-uses-nsite-and-the = Studio uses nsite and the site name when you leave this empty.
app-site-name = Site name
app-from-the-release = From the release
app-1-to-13-characters-a = 1 to 13 characters: a to z, 0 to 9 and -. A site that exists keeps its name.
app-relays = Relays
app-blossom-servers = Blossom servers
app-gateway = Gateway
app-title-of-the-site-optional = Title of the site (optional)
app-a-blossom-file-host-keeps = A Blossom file host keeps media only. The feed XML needs a different file host.
app-studio-uses-the-host-name-of = Studio uses the host name of the first server when you leave this empty.
app-add-the-blossom-file-host = Add the Blossom File Host
app-role = Role
app-loading-the-roles = Loading the roles…
app-other-role = Other role
app-group = Group
app-no-group = No group
app-type-of-file-host = Type of file host
app-studio-could-not-add-the-temporary = Studio could not add the temporary area.
app-add-the-temporary-area = Add the Temporary Area
app-no-artist-page = No artist page
app-a-release-needs-an-artist = A release needs an artist page.
app-change = Change…
app-select = Select…
app-select-an-artist-page = Select an artist page.
app-select-an-artist-page-2 = Select an artist page
app-close = Close
app-artist-page = Artist page
app-no-artist-page-is-available = No artist page is available. Make an artist page first.
app-studio-could-not-add-the-feed = Studio could not add the feed at this address.
app-results = ‹ Results
app-name-or-feed-address = Name or feed address
app-add-this-address = Add This Address
app-reading-the-feed = Reading the feed…
app-untitled-page = Untitled page
app-feed-file = Feed file
app-path = Path
app-the-path-of-the-new = The path of the new feed file in the folder of the file host.
app-from-the-title = From the title
app-studio-could-not-make-it = Studio could not make it.
app-form = ‹ Form
app-kind = Kind
app-studio-shows-this-kind-the = Studio shows this kind. The feed file has no tag for it.
app-type = Type
app-select-a-role = Select a role
app-add-a-file-host-first = Add a file host first. Studio writes each feed through its file host.
app-studio-could-not-add-the-2 = Studio could not add the feed.
app-feed-files-in-this-folder = Feed files in this folder
app-looking-for-feed-files = Looking for feed files…
app-studio-found-no-feed-files = Studio found no feed files in this folder.
app-choose-a-feed-file = Choose a feed file
app-in-your-collection = in your collection
app-the-folder-has-more-files = The folder has more files than Studio lists. Type the path of a feed that is not in the list.
app-the-path-of-the-feed = The path of the feed file in the folder of the file host.
app-the-file-is-not-in = The File Is Not in the List
app-select-from-the-list = Select from the List
app-reading-the-file = Reading the File…
app-add-to-studio = Add to Studio
app-addresses = Addresses
app-one-on-each-line-an = One on each line. An artist feed or a label feed brings all of its releases.
app-or-search-music-index-by = Or search Music Index by name
app-artist-or-release-name = Artist or release name
app-searching = Searching…
app-search = Search
app-reading-the-addresses = Reading the Addresses…
app-find-them-2 = Find Them
app-unknown-host = Unknown host
app-studio-found-no-feeds = Studio found no feeds.
app-connect-a-file-host = Connect a File Host
app-studio-stopped-at-100-feeds = Studio stopped at 100 feeds. Add the others in a second search.
app-studio-could-not-read = Studio could not read:
app-each-of-these-feeds-is = Each of these feeds is in your collection.
app-open-studio = Open Studio
app-studio-could-not-import = Studio could not import:
app-drop-the-backup-files-here = Drop the backup files here.
app-the-json-files-that-msp = The .json files that MSP 2.0 saved for your hosted feeds. You can select more than one.
app-choose-backup-files = Choose Backup Files
app-importing = Importing…
app-studio-set-up-your-library = Studio set up your library
app-the-folder-has-no-releases = The folder has no releases yet.
app-studio-could-not-move-each = Studio could not move each file into the library.
app-where-studio-keeps-your-releases = Where Studio keeps your releases
app-studio-keeps-one-folder-for = Studio keeps one folder for each release here: its feed file, its images and its audio files.
app-studio-could-not-set-up = Studio could not set up the library.
app-using-this-folder = Using This Folder…
app-use-this-folder = Use This Folder
app-set-a-new-passphrase = Set a new passphrase
app-keep-the-old-passphrase = Keep the Old Passphrase
app-the-new-passphrase-opens-this = The new passphrase opens this vault.
app-save-the-passphrase = Save the Passphrase
app-change-the-passphrase = Change the passphrase
app-making-the-key = Making the Key…
app-make-a-new-vault = Make a new vault
app-collections = Collections
app-unlock-studio = Unlock Studio
app-back-to-unlock = Back to Unlock
app-your-passphrase-opens-the-new = Your passphrase opens the new vault.
app-make-the-new-vault = Make the New Vault
app-type-the-current-passphrase-or = Type the current passphrase or the recovery key first.
app-your-passphrase-or-recovery-key = Your passphrase or recovery key opens the vault with the keys of your file hosts.
app-studio-could-not-open-the = Studio could not open the vault from the keyring of this computer. Enter the passphrase.
app-the-recovery-key-is-not = The recovery key is not correct.
app-checking = Checking…
app-unlocking = Unlocking…
app-open-studio-from-its-address = Open Studio from its address
app-for-your-safety-studio-accepts = For your safety, Studio accepts only the address that it showed when it started. Copy that full address, with the part after “#”, into the browser.
app-copied = Copied
app-the-feed-address = the feed address
app-forward = Forward
app-destinations = Destinations
app-destinations-2 = , Destinations
app-facts = Facts
app-address-source = Address source
app-feed-guid = Feed GUID
app-file = File
app-version = Version
app-untitled-feed = Untitled feed
app-this-feed-has-no-public = This feed has no public address yet.
app-select-a-type = Select a type
app-release-music = Release (music)
app-playlist-musicl = Playlist (musicL)
app-artist-or-label-page-publisher = Artist or label page (publisher)
app-podcast-podcast = Podcast (podcast)
app-review-the-change = Review the Change
app-type-of-this-feed = Type of this feed
app-reading = Reading…
app-read-again = Read Again
app-open-the-person = Open the Person
app-open-the-changes = Open the Changes
app-read-only-connect-the-folder = Read-only. Connect the folder that holds this file in File hosts.
app-not-read-yet = Not read yet
app-the-editor-for-this-feed = The editor for this feed type comes in a later phase.
app-live-shows = Live shows
app-credits = Credits
app-issues = Issues
app-settings = Settings
app-payments = Payments
app-files = Files
app-tracks = Tracks
app-the-feed-changed-studio-checked = The feed changed. Studio checked it again. Select the button again if the finding is still here.
app-pages-of-this-feed = Pages of this feed
app-page-of-this-feed = Page of this feed
app-untitled-track =
    { $kind ->
        [episode] Untitled episode
       *[track] Untitled track
    }
app-track =
    { $kind ->
        [episode] Episode
       *[track] Track
    }
app-untitled-show = Untitled show
app-live-show = Live show
app-more = More
app-not-checked = Not checked
app-done = Done
app-not-done = Not done
app-not-checked-yet = Not checked yet
app-show = Show
app-open-on-musicindex-org = Open on musicindex.org
app-feed-check = Feed check
app-studio-also-found-these-feeds = Studio also found these feeds in this folder
app-feeds-to-add = Feeds to add
app-blocked-directories-do-not-show = blocked: directories do not show it
app-same-guid = Same GUID
app-an-app-uses-only-one = An app uses only one of these files.
app-files-on-this-server = Files on this server
app-unused-library-folders = Unused library folders
app-delete-the-folders = Delete the Folders
app-studio-deletes-these-folders-from = Studio deletes these folders from the library. This cannot be undone.
app-not-now = Not Now
app-delete-them = Delete Them…
app-dismiss = Dismiss
app-library = Library
app-largest-download-in-mb = Largest download, in MB
app-free-space-to-keep-in = Free space to keep, in MB
app-nostr-search-relay = Nostr search relay
app-studio-sends-the-text-of = Studio sends the text of a name search to this relay. Leave the field empty to search only your feeds and Music Index.
app-connected-apps = Connected apps
app-loading-connected-apps = Loading connected apps…
app-no-app-is-connected = No app is connected.
app-remove = Remove
app-connect-again = Connect Again
app-feed-grant = Feed grant
app-pairing-text = Pairing text
app-copy-2 = Copy
app-name-of-the-app = Name of the app
app-a-name-for-this-computer = A name for this computer or this copy of the app.
app-making = Making…
app-make-pairing-text = Make Pairing Text
app-connect-an-app = Connect an App
app-move-to-folder = Move to folder
app-new-folder = New folder
app-rename = Rename
app-type-a-name-without-a = Type a name without a slash.
app-changing-the-file-list = Changing the file list…
app-changing = Changing…
app-move = Move
app-add-folder = Add Folder
app-moving-the-files = Moving the files…
app-deleting-the-files = Deleting the files…
app-preparing-the-download = Preparing the download…
app-this-folder-exists = This folder exists.
app-add-files = Add Files…
app-new-folder-2 = New Folder…
app-reading-the-file-list = Reading the file list…
app-the-file-address-changes-in = The file address changes in these feeds. Review writes the changes.
app-open = Open
app-open-changes = Open Changes
app-current-folder = Current folder
app-folders = Folders
app-no-files-in-this-list = No files in this list.
app-size = Size
app-used-by = Used by
app-on-the-site = On the site
app-actions = Actions
app-no-feed = No feed
app-test-again = Test Again
app-studio-is-testing-the-file = Studio is testing the file host.
app-warning = Warning
app-no-folder-selected = No folder selected
app-type-the-full-path-of = Type the full path of a folder
app-studio-is-working-on-the = Studio is working on the backup.
app-download-as-zip = Download as .zip
app-keep-this-file-host = Keep this file host
app-this-area-becomes-a-file = This area becomes a file host of the type "Upload it yourself". Studio does not remove its files after 7 days.
app-your-feeds-keep-their-addresses = Your feeds keep their addresses. You upload the files to your site as before.
app-keep-this-file-host-2 = Keep This File Host
app-key-in-the-vault = Key in the vault
app-my-signer = My signer
app-save = Save
app-feeds-2 = Feeds
app-example-paths = Example paths:
app-folder-layout = Folder layout
app-edit = Edit
app-endpoint = Endpoint
app-folder-in-the-bucket = Folder in the bucket
app-host-key = Host key
app-address = Address
app-a-replaced-file = A replaced file
app-keeps-its-address = Keeps its address
app-gets-a-new-address = Gets a new address
app-public-address = Public address
app-studio-found-it-from-the = · Studio found it from the feeds
app-none-yet = None yet
app-different-addresses = Different addresses
app-these-feeds-have-an-address = These feeds have an address that does not agree with the folder.
app-each-relay-has-the-newest = Each relay has the newest manifest.
app-the-relays-do-not-agree = The relays do not agree yet. Studio shows the site as inconsistent until each relay has the newest manifest.
app-studio-could-not-read-this-relay = Studio could not read this relay
app-no-manifest = no manifest
app-files-on-this-host-are = Files on this host are public. To use a different layout, add a new file host and use Move All Releases…
app-mixed-each-release-stays-where = Mixed: each release stays where it is
app-studio-has-no-file-to = Studio has no file to check here yet.
app-connect-your-first-file-host = Connect your first file host
app-add-a-file-host = Add a file host
app-add-a-file-host-2 = + Add a File Host
app-file-hosts = File hosts
app-feeds-use-this-file-host = Feeds use this file host.
app-add-a-file-host-for = Add a File Host for Them
app-your-settings-changes-are-not = Your Settings changes are not saved.
app-discard = Discard
app-settings-tabs = Settings tabs
app-connect-a-file-host-to = Connect a file host to add this feed.
app-search-again = Search Again
app-writing = Writing…
app-write = Write
app-review-the-changes = Review the changes
app-studio-did-not-find-these = Studio did not find these changes.
app-open-people = Open People
app-loading-the-changes = Loading the changes…
app-studio-could-not-ask-music = Studio could not ask Music Index about this address.
app-the-draft-is-the-same = The draft is the same as the hosted file.
app-upload-it-yourself = Upload It Yourself…
app-upload-by-hand-was-not = Upload by hand was not completed.
app-drop-here-no-label-and = Drop here: no label and no publisher
app-catalog = Catalog
app-address-not-correct = Address not correct
app-lock-studio = Lock Studio
app-switch-collection = Switch Collection
app-manage-collections = Manage Collections…
app-letters = Letters
app-releases = Releases
app-search-feeds = Search feeds
app-search-releases = Search releases
app-add-to-an-artist-page = Add to an Artist Page
app-studio-could-not-add-the-releases = Studio could not add the releases.
app-hidden-from-apps = Hidden from apps
app-changes-in-the-library-folder = Changes in the library folder
app-no-releases-are-linked-yet = No releases are linked yet.
app-overview = Overview
app-search-the-collection = Search the collection
app-review = Review
app-show-the-list = Show the List
app-files-with-the-same-guid = Files with the same GUID
app-an-app-uses-only-one-file = An app uses only one file of a GUID. Keep the file that apps use, and remove the other files from Studio. Studio does not delete a file from your host.
app-remove-from-collection = Remove from Collection
app-changed-feeds = Changed Feeds
app-add = + Add
app-welcome = Welcome
app-studio-could-not-read-this = Studio could not read this picture.
app-studio-could-not-make-the = Studio could not make the page.
app-picture-optional = Picture (optional)
app-choose-a-picture = Choose a Picture…
app-or-drop-a-picture-here = or drop a picture here
app-making-the-page = Making the Page…
app-skip-for-now = Skip for Now
app-this-is = This is
app-make-the-pages = Make the Pages
app-new-release = New release
app-make-a-new-artist-or = Make a new artist or label page
app-make-a-new-show = Make a new show
app-make-a-new-playlist = Make a new playlist
app-add-from-music-index = Add from Music Index
app-studio-could-not-save-the-edits = Studio could not save the edits. Save them before Undo.
app-loading-your-collection = Loading your collection…
app-collection = Collection
app-this-signer-does-not-support = This signer does not support NIP-44. Studio needs NIP-44 to open the vault.
app-the-signer-did-not-sign = The signer did not sign the sign-in request.
app-the-signer-did-not-encrypt = The signer did not encrypt the vault key.
app-scan-the-qr-code-with = Scan the QR code with your signer app. On a phone, open the link instead. Or paste a bunker address from your signer.
app-bunker-address = Bunker address
app-qr-code-of-the-signer = QR code of the signer link
app-open-in-the-signer-app = Open in the Signer App
app-connecting-to-the-signer = Connecting to the signer…
app-allow-the-request-in-your = Allow the request in your signer app.
app-signing-in-allow-the-request = Signing in. Allow the request in your signer app.
app-stop = Stop
app-sign-in-with-amber-or = Sign in with Amber or a bunker
app-sign-in = Sign in
app-make-an-account = Make an Account
app-use-the-recovery-key = Use the Recovery Key
app-email-address = Email address
app-signing-in = Signing In…
app-sign-in-2 = Sign In
app-or = or
app-signer-extension-alby-nos2x = Signer extension (Alby, nos2x)
app-amber-or-a-bunker = Amber or a bunker
app-passkey = Passkey
app-sign-in-with-the-recovery = Sign in with the recovery key
app-give-the-email-address-or = Give the email address or the public key of the account, and the recovery key.
app-back-to-sign-in = Back to Sign In
app-email-address-or-npub = Email address or npub
app-this-signer-has-another-key = This signer has another key than this account.
app-add-amber-or-a-bunker = Add Amber or a bunker
app-add-a-sign-in-method = Add a sign-in method
app-the-recovery-key-opened-the = The recovery key opened the vault. Add a new way to sign in before you continue.
app-sign-out = Sign Out
app-new-passphrase = New passphrase
app-use-the-signer-extension = Use the Signer Extension
app-use-a-passkey = Use a Passkey
app-this-account-signs-in-with = This account signs in with a Nostr signer. Studio found no signer extension in this browser.
app-give-an-email-address = Give an email address.
app-sign-up-with-amber-or = Sign up with Amber or a bunker
app-make-an-account-2 = Make an account
app-your-passphrase-opens-the-vault = Your passphrase opens the vault with the keys of your file hosts.
app-import-an-account = Import an Account
app-i-have-an-account = I Have an Account
app-invite-code = Invite code
app-making-the-account = Making the Account…
app-make-the-account = Make the Account
app-the-signer-did-not-decrypt = The signer did not decrypt the vault key.
app-your-recovery-key-opens-the = Your recovery key opens the vault.
app-your-passphrase-your-signer-or = Your passphrase, your signer or your passkey opens the vault.
app-unlock = Unlock
app-unlock-with-a-signer-extension = Unlock with a Signer Extension
app-use-the-remote-signer = Use the Remote Signer
app-this-account-opens-with-a = This account opens with a Nostr signer. Studio found no signer extension in this browser.
app-passkeys = Passkeys
app-name-of-the-new-passkey = Name of the new passkey
app-this-account-has-no-passkey = This account has no passkey.
app-waiting-for-the-passkey = Waiting for the Passkey…
app-add-a-passkey = Add a Passkey
app-account = Account
app-move-this-account = Move this account
app-make-one-file-with-your = Make one file with your feeds, drafts, versions, people and vault. To import it, select Import an Account when you make an account on a different server, or in a new Studio desktop before you add a feed.
app-export-account = Export Account
app-nostr-key = Nostr key
app-studio-removes-your-feeds-your = Studio removes your feeds, your vault and your library files from the server. This cannot be undone.
app-deleting = Deleting…
app-yes-delete-the-account = Yes, Delete the Account
app-delete-the-account = Delete the Account
app-make-a-vault = Make a vault
app-reading-the-account = Reading the account…
app-appearance = Appearance
app-ui-scale = UI scale
app-the-size-of-studio-on = The size of Studio on this computer.
app-lock = Lock
app-lock-studio-after = Lock Studio after
app-at-start = At start
app-window = Window
app-when-i-close-the-window = When I close the window
app-a-connected-app-can-only = A connected app can only write while Studio runs. If your desktop has no tray, Studio quits.
app-keep-studio-in-the-tray = Keep Studio in the tray
app-quit-studio = Quit Studio
app-follow-the-move = Follow the Move
app-move-it-back = Move It Back…
app-show-the-difference = Show the Difference
app-take-the-new-file = Take the New File
app-show-what-changed = Show What Changed
app-merge-my-edits = Merge My Edits…
app-take-the-new-file-discard = Take the New File, Discard My Edits…
app-keep-my-draft = Keep My Draft
app-put-the-file-back = Put the File Back
app-outside-changes = Outside changes
app-version-2 = version
app-select-the-file = Select the File
app-no-file-selected = No file selected
app-export-first = Export First…
app-move-studio = Move Studio
app-make-one-file-with-your-feeds = Make one file with your feeds, drafts, versions, people and vault. To import it, select Import an Account in a new Studio before you add a feed, or when you make an account on a server.
app-export-studio = Export Studio
app-the-new-passphrase-opens-the = The new passphrase opens the imported vault.
app-open-the-vault-with-amber = Open the vault with Amber or a bunker
app-drop-the-account-file-here = Drop the account file here.
app-import-an-account-2 = Import an account
app-back-to-sign-up = Back to Sign Up
app-open-the-vault-of-the = Open the vault of the file
app-opening-the-vault = Opening the Vault…
app-this-browser-has-no-way = This browser has no way to open the vault of the file. Use a signer extension or a different computer.
app-loading-studio = Loading Studio…
app-use-the-theme =
    { $theme ->
        [light] Use the light theme
       *[dark] Use the dark theme
    }
# $list is the code of a list that did not load.
app-could-not-load =
    { $list ->
        [snapshots] Studio could not load the snapshots.
        [members] Studio could not load the members.
        [moves] Studio could not load the moves.
        [wallets] Studio could not load the wallets.
        [suggestions] Studio could not load the suggestions.
       *[feeds] Studio could not load the feeds of this folder.
    }
# The accessible names of the two time menus of a date field. $label is the
# label of the field.
app-label-hour = { $label }: hour
app-label-minute = { $label }: minute
# $secret is the code of a secret value. The three messages have the same codes.
app-show-secret =
    { $secret ->
        [second_passphrase] Show the second passphrase
        [new_passphrase] Show new passphrase
        [recovery_key] Show recovery key
        [access_key] Show access key ID
        [secret_key] Show secret access key
        [private_key] Show private key
        [key_passphrase] Show passphrase of the key
        [password] Show password
        [site_key] Show private key of the site
        [pairing_text] Show the pairing text
       *[passphrase] Show passphrase
    }
app-hide-secret =
    { $secret ->
        [second_passphrase] Hide the second passphrase
        [new_passphrase] Hide new passphrase
        [recovery_key] Hide recovery key
        [access_key] Hide access key ID
        [secret_key] Hide secret access key
        [private_key] Hide private key
        [key_passphrase] Hide passphrase of the key
        [password] Hide password
        [site_key] Hide private key of the site
        [pairing_text] Hide the pairing text
       *[passphrase] Hide passphrase
    }
# The name of a secret value in the message `app-copy`.
app-secret-name =
    { $secret ->
        [second_passphrase] the second passphrase
        [new_passphrase] new passphrase
        [recovery_key] recovery key
        [access_key] access key ID
        [secret_key] secret access key
        [private_key] private key
        [key_passphrase] passphrase of the key
        [password] password
        [site_key] private key of the site
        [pairing_text] the pairing text
       *[passphrase] passphrase
    }
# The accessible name of a copy button. $label names the value, such as
# "the feed address".
app-copy = Copy { $label }
# $score is the strength of a passphrase, from 0 to 4.
app-strength =
    Strength: { $score ->
        [0] Very weak
        [1] Weak
        [2] Fair
        [3] Strong
       *[4] Very strong
    } ({ $score } of 4)
app-too-short = Too short: { $count } of { $minimum } characters.
# $name is the name of a file host type.
app-steps-for = Steps for { $name }
app-yes-my-site-keeps-them = Yes, my site keeps them
app-no-it-renames-them = No, it renames them
app-studio-connected-to = Studio connected to { $name }. Make sure that this is the fingerprint of the server:
app-the-payments-go-to = The payments go to the recipients of { $title }. Examine them on the tab Payments before the write.
# A mark of a feed file in a list of files.
app-blocked = blocked
app-select-the-ones-to-add = Select the ones to add
app-find-them-count = Find Them ({ $count })
app-studio-found-feeds =
    { $count ->
        [one] Studio found { $count } feed.
       *[other] Studio found { $count } feeds.
    }
app-add-count-to-studio = Add { $count } to Studio
app-studio-added-feeds-and-keeps =
    { $count ->
        [one] Studio added { $count } feed and keeps the edit tokens in your vault.
       *[other] Studio added { $count } feeds and keeps the edit tokens in your vault.
    }
# $name is the name of a file.
app-is-not-a-json-backup = <file>{ $name }</file> is not a JSON backup file.
# $count is the number of backup files that the user selected. It can be 0.
app-import-backups =
    { $count ->
        [0] Import Backups
        [one] Import { $count } Backup
       *[other] Import { $count } Backups
    }
# Shown after the type of a feed that Studio cannot write.
app-read-only = read-only
app-more-for = More for { $name }
app-artwork-of = Artwork of { $title }
app-open-review-and-write-the-draft = Open Review and write the draft to make the file.
# $kind is the kind of the file host.
app-studio-reads-the-folder =
    { $kind ->
        [s3] Studio reads the bucket…
       *[other] Studio reads the folder…
    }
app-each-feed-in-this-folder =
    { $kind ->
        [s3] Each feed in this bucket is in Studio.
       *[other] Each feed in this folder is in Studio.
    }
# $name is the name of a file host.
app-studio-added-feeds-from =
    { $count ->
        [one] Studio added { $count } feed from “{ $name }”.
       *[other] Studio added { $count } feeds from “{ $name }”.
    }
app-folders-belong-to-no-feed =
    { $count ->
        [one] { $count } folder in the library belongs to no feed.
       *[other] { $count } folders in the library belong to no feed.
    }
# The public key of a connected app.
app-app-key = Key <key>{ $key }</key>
app-live-value-address = Live value address <address>{ $address }</address>
app-remove-the-app = Remove the app { $name }
app-connect-the-app-again = Connect the app { $name } again
app-feed-grants-of = Feed grants of { $name }
app-remove-the-grant-of = Remove the grant of { $name } for { $title }
app-studio-uses-the-public-address = Studio uses the public address above. Studio does not change the feed file.

## apps.js

apps-token-from-before-key-pairs = Token from before key pairs
apps-studio-no-longer-accepts-tokens = Studio no longer accepts tokens.
apps-no-key-yet = No key yet
apps-no-feed-grant-yet = No feed grant yet
apps-not-used-yet = Not used yet
apps-compare-the-key-with-the = Compare the key with the key that the app shows. If the app did not connect, select Remove.
apps-the-15-minutes-ended-or = The 15 minutes ended, or the pairing text was removed. Select Connect an App to make a new pairing text.
apps-select-copy-then-give-the = Select Copy, then give the text to the app in the next 15 minutes, for example with musicindex-live-publisher studio connect. Select Done after the app says that it is connected. Done before that ends the pairing text.
apps-removed-app = Removed app
apps-remove = Remove
apps-write-or-discard-the-draft = Write or discard the draft to allow live show changes. Select Review to write it.
apps-waiting-for-the-app = Waiting for the app. The pairing text works until { $time }.
apps-feed-grant-count =
    { $count ->
        [one] { $count } feed grant
       *[other] { $count } feed grants
    }
apps-last-used = Last used { $time }
apps-last-used-from = Last used { $time } from { $address }
apps-is-connected = { $name } is connected
apps-the-pairing-text-ended = The pairing text of “{ $name }” ended
apps-the-pairing-text-of = The pairing text of “{ $name }”
apps-list-the-live-shows-of = List the live shows of this feed.
apps-make-planned-live-shows = Make planned live shows.
apps-change-planned-or-live-shows = Change planned or live shows and their payment recipients.
apps-start-planned-shows-and-end = Start planned shows and end live shows.
apps-set-change-or-remove-the = Set, change or remove the live values of planned or live shows.
apps-delete-planned-or-ended-shows = Delete planned or ended shows.
apps-to-allow-live-show-changes = To allow live show changes, open the Live Shows tab of a feed.
# The next message is for an app with no name.
apps-a-feed-grant-cannot-be-used = The feed grant of the app cannot be used while this draft has changes
apps-the-feed-grant-cannot-be-used = The feed grant of { $app } cannot be used while this draft has changes

## artwork.js

artwork-own-image = Own image
artwork-uses-the-release-cover =
    { $kind ->
        [episode] Uses the podcast cover
       *[track] Uses the release cover
    }
artwork-cover = Cover
artwork-no-cover = No cover
artwork-more-images =
    { $count ->
        [one] { $count } more image
       *[other] { $count } more images
    }

## assets.js

assets-on-this-server-only = On this server only
assets-on-its-file-host = On its file host
assets-files-of-this-draft-missing =
    { $count ->
        [one] { $count } file of this draft is missing.
       *[other] { $count } files of this draft are missing.
    }
assets-studio-cannot-write-until-you =
    { $count ->
        [one] Studio cannot write until you add it again.
       *[other] Studio cannot write until you add them again.
    }
assets-this-server-keeps-no-audio = This server keeps no audio and no images.
assets-after-each-write-studio-removes = After each write, Studio removes its copies. Your file hosts and your own computer keep your files.
assets-no-file-host-has-this = No file host has this file.
assets-studio-removed-this-file = Studio removed this file.
assets-audio-and-images = Audio and images
assets-kept-until-the-write-for = Kept until the write, for a maximum of 7 days
assets-feed-xml-drafts-and-versions = Feed XML, drafts and versions
assets-kept = Kept
assets-space-in-use = Space in use
assets-removed-from-this-server-on = Removed from this server on { $date }
assets-waits-for-the-write = Waits for the write · Studio removes it on { $date }
assets-this-server-keeps-the-files = This server keeps the files only until you write, for a maximum of 7 days. Then Studio removes them. Keep your own copies.
assets-after-the-write =
    { $count ->
        [one] After the write, Studio removes its copy of this file from this server. Keep your own copy.
       *[other] After the write, Studio removes its copies of these { $count } files from this server. Keep your own copies.
    }
assets-studio-keeps-this-file-on = Studio keeps this file on this server until you write. If you do not write by { $date }, Studio removes the file, and you must add it again.
assets-studio-sends-this-file-to = Studio sends this file to { $host } when you write. Then Studio removes its copy from this server.
assets-this-server-keeps-no-copy = This server keeps no copy. A move to a different file host reads the file from { $host }.
assets-this-server-keeps-it-until = This server keeps it until a file host has a copy. Write the draft to send it to { $host }, or download it to your computer.
assets-the-draft-waited-more-than =
    { $days ->
        [one] The draft waited more than { $days } day. Add the file again to write the draft.
       *[other] The draft waited more than { $days } days. Add the file again to write the draft.
    }
assets-used-of-limit = { $used } of { $limit }
assets-the-operator-of-this-server = The operator of this server set it to keep no audio and no images. Your file hosts and your own computer keep your files.

## audio.js

audio-missing = Missing
audio-size = Size
audio-type = Type
audio-duration = Duration
# The facts of an audio file that Studio could not read.
audio-could-not-read =
    { $facts ->
        [size] Studio could not read the size.
        [type] Studio could not read the type.
        [duration] Studio could not read the duration.
        [size-type] Studio could not read the size and type.
        [size-duration] Studio could not read the size and duration.
        [type-duration] Studio could not read the type and duration.
       *[size-type-duration] Studio could not read the size, type and duration.
    }
audio-could-not-read-properties = { audio-could-not-read } To type a value, select Advanced.
audio-could-not-read-track = { audio-could-not-read } To type a value, open the track. Then select Properties and Advanced.

## builddate.js

builddate-the-build-date-does-not = The build date does not change.
builddate-studio-could-not-check-the = Studio could not check the time with a server. A later write sets the date.
builddate-the-build-date-of-this = The build date of this feed is in the future.
# The date follows this text.
builddate-an-index-refuses-an-earlier = An index refuses an earlier date, so Studio keeps this date. The date is:
builddate-the-clock-of-this-computer = The clock of this computer is ahead.
builddate-studio-uses-the-time-of = Studio uses the time of a server for the build date.

## changemark.js

changemark-not-saved-undo = Not saved. Undo
changemark-changes-not-saved =
    { $count ->
        [one] { $label }, { $count } change not saved
       *[other] { $label }, { $count } changes not saved
    }

## collectionlist.js

collectionlist-open-now = Open now
collectionlist-rename = Rename…
collectionlist-copy = Copy…
collectionlist-export = Export…
collectionlist-open = Open
collectionlist-replace-with-a-file = Replace with a File…
collectionlist-delete = Delete…
collectionlist-current = Current
collectionlist-new-collection = New Collection…
collectionlist-import-an-account-file = Import an Account File…
collectionlist-rename-collection = Rename Collection
collectionlist-only-the-name-changes-the = Only the name changes. The files stay where they are.
collectionlist-rename-2 = Rename
collectionlist-renaming = Renaming…
collectionlist-the-vault-of-the-file = The vault of the file opens with a method of the file, not with the method of the vault that goes.
collectionlist-replace-collection = Replace Collection
collectionlist-replacing = Replacing…
collectionlist-nothing-changes-on-a-file = Nothing changes on a file host.
collectionlist-delete-collection = Delete Collection
collectionlist-deleting = Deleting…
collectionlist-this-copy-can-write-to = This copy can write to the same file hosts.
collectionlist-copy-and-open = Copy and Open
collectionlist-copying = Copying…
collectionlist-import-an-account-file-2 = Import an Account File
collectionlist-studio-makes-a-new-collection = Studio makes a new collection and opens it. Then select Import an Account on its first page. No import replaces data.
collectionlist-make-and-open = Make and Open
collectionlist-making = Making…
collectionlist-new-collection-2 = New Collection
collectionlist-a-new-collection-has-its = A new collection has its own feeds, its own library and its own vault, with its own passphrase.
collectionlist-collection = Collection: { $name }
collectionlist-feeds =
    { $count ->
        [one] { $count } feed
       *[other] { $count } feeds
    }
collectionlist-replace-with-a-file-2 = Replace “{ $name }” with a File
collectionlist-holds-now =
    { $count ->
        [one] { $name } holds { $count } feed now.
       *[other] { $name } holds { $count } feeds now.
    }
collectionlist-studio-reads-the-file-first = Studio reads the file first, and a file that is not good changes nothing.
collectionlist-after-a-good-read = After a good read, the feeds, the drafts, the versions, the people and the vault of the file take the place of the current ones. Nothing changes on a file host.
collectionlist-delete-2 = Delete “{ $name }”?
collectionlist-holds =
    { $count ->
        [one] { $name } holds { $count } feed.
       *[other] { $name } holds { $count } feeds.
    }
collectionlist-studio-removes-from-this-computer = Studio removes the feeds, the drafts, the versions, the people and the vault from this computer. You cannot get them back.
collectionlist-open-this-collection-make-a = Open this collection, make a recovery key there, and export it again.
collectionlist-copy-2 = Copy { $name }
collectionlist-copy-name = { $name } copy
collectionlist-the-copy-needs = The copy needs { $size } on this computer. It holds the feeds, the drafts, the versions, the people, the library and the vault. It holds no connected app and no queued announcement.
collectionlist-a-write-from-the-copy = A write from the copy changes the real feed. The passphrase of the copy is the passphrase of { $name }.
collectionlist-each-collection-has-its-own = Each collection has its own feeds, library and vault. Only the open collection runs, so a connected app can write only to it. Open restarts Studio.
collectionlist-studio-restarts-on-this-collection = Studio restarts on this collection…

## confirms.js

confirms-make-a-new-vault = Make a new vault?
confirms-make-a-new-vault-2 = Make a New Vault
confirms-studio-downloads-the-copy-on = Studio downloads the copy on the file host and writes it over the changed file in your folder. The changes in the local file are lost.
confirms-restore-the-hosted-copy = Restore the Hosted Copy
confirms-studio-knows-no-copy-of = Studio knows no copy of this file on a file host and no address for it. Studio removes the entry from its library and cannot put it back.
confirms-forget-the-file-2 = Forget the File
confirms-delete-these-files = Delete these files?
confirms-studio-deletes-these-files-from = Studio deletes these files from the file host. This cannot be undone.
confirms-delete-the-files = Delete the Files
confirms-review-the-deletion = Review the Deletion
confirms-remove-from-collection = Remove from Collection
confirms-the-grants-of-the-app = The grants of the app end at once. The app can no longer change your live shows.
confirms-remove-the-app-2 = Remove the App
confirms-studio-forgets-this-file-host = Studio forgets this file host. The files on it do not change.
confirms-remove-the-file-host-2 = Remove the File Host
confirms-discard-these-changes = Discard these changes?
confirms-each-feed-that-you-did = Each feed that you did not write gets back its draft from before the change. A feed that you wrote does not change.
confirms-discard-the-changes = Discard the Changes
confirms-discard-the-draft = Discard the draft?
confirms-studio-discards-any-change-that = Studio discards any change that you did not write. The feed file on its file host does not change.
confirms-discard-the-draft-2 = Discard the Draft
confirms-edit-these-values-by-hand = Edit these values by hand?
confirms-studio-reads-these-values-from = Studio reads these values from the audio file. A wrong value stays in your feed, and apps can show the wrong length or fail to play the file. To change them safely, select a new audio file.
confirms-edit-values = Edit Values
confirms-replace-the-draft-with-this = Replace the draft with this version?
confirms-studio-deletes-each-change-in = Studio deletes each change in the draft. Then it starts a new draft from this earlier version.
confirms-replace-the-draft = Replace the Draft
confirms-remove-the-credits-of-this =
    { $kind ->
        [episode] Remove the credits of this episode?
       *[track] Remove the credits of this track?
    }
confirms-the-track-then-uses-the =
    { $kind ->
        [episode] The episode then uses the credits of the podcast.
       *[track] The track then uses the credits of the release.
    }
confirms-remove-the-credits = Remove the Credits
confirms-remove-the-support-links-of =
    { $kind ->
        [episode] Remove the support links of this episode?
       *[track] Remove the support links of this track?
    }
confirms-the-track-then-uses-the-support =
    { $kind ->
        [episode] The episode then uses the support links of the podcast.
       *[track] The track then uses the support links of the release.
    }
confirms-remove-the-support-links = Remove the Support Links
confirms-this-app-can-no-longer = This app can no longer change the live shows of this feed.
confirms-remove = Remove
confirms-remove-the-show = Remove the Show
confirms-download-this-file-first = Download this file first?
confirms-download-the-file = Download the File
confirms-studio-deletes-this-person-and = Studio deletes this person and its links. Studio changes no feed.
confirms-delete-the-person = Delete the Person
confirms-link-to-a-page-with = Link to a page with another name?
confirms-link-anyway = Link Anyway
confirms-leave-without-saving = Leave without saving?
confirms-discard-changes = Discard Changes
confirms-keep-editing = Keep Editing
confirms-remove-the-recipients = Remove the Recipients
confirms-take-the-new-file-and = Take the new file and discard your edits?
confirms-studio-discards-each-change-that = Studio discards each change that you did not write, then reads the hosted file again.
confirms-take-the-new-file = Take the New File
confirms-write-with-an-older-studio = Write with an older Studio?
confirms-a-newer-studio-wrote-this = A newer Studio wrote this feed. A write from here can use older rules.
confirms-write-anyway = Write Anyway
confirms-cancel = Cancel
confirms-your-releases-feeds-and-drafts =
    { $grants ->
        [yes] Your releases, feeds and drafts stay. The keys of your file hosts are lost. Each file host asks for its key again. Studio keeps the old vault file, in case you find the passphrase. Each connected app must connect again.
       *[no] Your releases, feeds and drafts stay. The keys of your file hosts are lost. Each file host asks for its key again. Studio keeps the old vault file, in case you find the passphrase.
    }
confirms-restore-the-hosted-copy-of = Restore the hosted copy of “{ $name }”?
confirms-forget-the-file = Forget the file “{ $name }”?
confirms-delete-the-old-files-before =
    { $count ->
        [one] Delete the old file before the move is ready?
       *[other] Delete the { $count } old files before the move is ready?
    }
confirms-an-app-that-still-uses = An app that still uses an old address gets an error. You review each deletion, and { $host } keeps the files until you write.
confirms-remove-from-your-collection = Remove “{ $name }” from your collection?
confirms-the-feed-file-on-its =
    { $final ->
        [yes] The feed file on its file host does not change. You can add the feed again later. This cannot be undone.
       *[no] The feed file on its file host does not change. You can add the feed again later.
    }
confirms-discard = Discard “{ $name }”?
confirms-remove-the-app = Remove the app “{ $name }”?
confirms-remove-the-file-host = Remove the file host “{ $name }”?
confirms-remove-the-grant-of = Remove the grant of “{ $name }”?
confirms-remove-2 = Remove “{ $title }”?
confirms-untitled-show = Untitled show
confirms-studio-removes-the-show-from =
    { $live ->
        [yes] Studio removes the show from the draft. The feed changes at the next write. Apps lose the stream of this show at that write.
       *[no] Studio removes the show from the draft. The feed changes at the next write.
    }
confirms-studio-downloads-the-file-size = Studio downloads the file ({ $size }) first. The copy goes into the draft now, and the write waits for the download.
confirms-studio-downloads-the-file-first = Studio downloads the file first. The copy goes into the draft now, and the write waits for the download.
confirms-delete-from-people = Delete { $name } from People?
confirms-the-person-is-the-page = The person is "{ $person }". The page is "{ $page }". Studio links the page and puts its title in the field Name.
confirms-remove-the-recipients-of-this =
    { $kind ->
        [episode] Remove the recipients of this episode?
        [show] Remove the recipients of this show?
       *[track] Remove the recipients of this track?
    }
confirms-then-uses-the-recipients-of =
    { $kind ->
        [episode] The episode then uses the recipients of the podcast.
        [show] { $source ->
            [podcast] The show then uses the recipients of the podcast.
           *[release] The show then uses the recipients of the release.
        }
       *[track] The track then uses the recipients of the release.
    }
confirms-remove-song-payments =
    { $count ->
        [one] Studio also removes { $count } song payment.
       *[other] Studio also removes { $count } song payments.
    }
confirms-remove-time-splits =
    { $count ->
        [one] Studio also removes { $count } time split.
       *[other] Studio also removes { $count } time splits.
    }
confirms-a-newer-studio-wrote-feeds =
    { $count ->
        [one] A newer Studio wrote this feed: { $names }. A write from here can use older rules.
       *[other] A newer Studio wrote these feeds: { $names }. A write from here can use older rules.
    }
# `$kind` is a code of `typeCode` in writeresult.js. A person feed has the code `person`.
confirms-studio-has-not-written-this =
    Studio has not written this { $kind ->
        [release] release
        [playlist] playlist
        [podcast] podcast
        [artist] artist
        [label] label
        [publisher] publisher
        [curator] curator
        [producer] producer
        [host] host
        [author] author
        [network] network
        [sponsor] sponsor
       *[feed] feed
    }. Nothing on the file host changes.
# `$kind` is a code of `typeCode` in writeresult.js. A person feed has the code `person`.
confirms-discard-the =
    Discard the { $kind ->
        [release] Release
        [playlist] Playlist
        [podcast] Podcast
        [artist] Artist
        [label] Label
        [publisher] Publisher
        [curator] Curator
        [producer] Producer
        [host] Host
        [author] Author
        [network] Network
        [sponsor] Sponsor
       *[feed] Feed
    }

## conflict.js

conflict-the-hosted-file-changed-after = The hosted file changed after your draft started. Studio did not write.
conflict-the-change-can-come-from = The change can come from a different collection, a different Studio version, a different tool or a different person.
conflict-draft-started = Draft started { $time }
conflict-file-changed = File changed { $time }

## credits.js

credits-new-person = New person
credits-a-credit-needs-a-name = A credit needs a name.

## datetime.js

datetime-the-feed-has-the-date = The feed has the date “{ $date }”. Studio cannot read it. Select a time to replace it.
datetime-this-is-the-release-date =
    { $kind ->
        [episode] Some apps sort the episodes by this date.
       *[track] This is the release date of the track. Some apps sort the tracks by this date.
    }

## draft.js

draft-loading-the-draft = Loading the draft…
draft-changes-not-saved-yet = Changes not saved yet…
draft-saving-the-draft = Saving the draft…
draft-the-draft-is-saved-the = The draft is saved. The hosted file does not change until you write it.
draft-studio-could-not-save-the = Studio could not save the draft.
draft-the-save-of-the-draft = The save of the draft failed.
draft-this-field-is-not-in = This field is not in the draft.
draft-studio-could-not-put-back = Studio could not put back this field. Load the draft again, then retry Undo.
draft-studio-could-not-find-this = Studio could not find this field in the draft. Load the draft again, then retry Undo.
draft-studio-could-not-undo-this = Studio could not undo this action.

## duration.js

duration-type-the-duration-as-minutes = Type the duration as minutes and seconds, for example 4:21.
duration-the-feed-has-the-duration = The feed has the duration “{ $duration }”. Studio cannot read it. Type a duration to replace it.

## editor.js

editor-studio-deletes-files = Studio deletes { $files ->
        [one] { $files } file
       *[other] { $files } files
    }. { $stays ->
        [one] { $stays } file stays
       *[other] { $stays } files stay
    }: { $pointers ->
        [one] { $pointers } pointer file
       *[other] { $pointers } pointer files
    }, and { $used ->
        [one] { $used } file that another feed uses
       *[other] { $used } files that another feed uses
    }.
editor-show-the-files = Show the files ({ $count })
editor-links-to-this-feed = “{ $title }” links to this feed.
editor-type-the-title-of-the = Type the title of the feed: { $title }
# `$name` is `none` when the feed has no title.
editor-studio-cannot-change-page =
    { $name ->
        [none] Studio cannot change this page. It is read-only.
       *[given] Studio cannot change { $title }. It is read-only.
    }
# `$name` is `none` when the feed has no title.
editor-page-has-changes-to-write =
    { $name ->
        [none] This page has changes to write. Write or discard them first.
       *[given] { $title } has changes to write. Write or discard them first.
    }
editor-release-count =
    { $count ->
        [one] { $count } release
       *[other] { $count } releases
    }
editor-no-release-on-music-index = No release on Music Index has this name.
editor-on-this-page = On this page
editor-the-rss-image-tag = The RSS image tag has a different address: <address>{ $url }</address>. A write gives it the address of this field.
editor-lock-owner-email = Lock owner email: { $email }
editor-rules-for-one-platform = Rules for one platform: { $platforms }
editor-hide-from = Hide from <platform>{ $platform }</platform>
editor-artist = Artist
editor-author = Author
editor-drag = Drag { $title }
editor-more-for = More for { $title }
editor-add-name = Add { $name }
editor-this-track = this track
editor-no-purpose = No purpose
editor-studio-cannot-read-this-image = Studio cannot read this image. Type the dimensions.
editor-a-short-text-for-people = A short text for people who cannot see the image.
editor-purpose = Purpose
editor-other-purpose-in-the-feed = Other purpose in the feed: <code>{ $tokens }</code>. Studio keeps it.
editor-width = Width
editor-height = Height
editor-ratio = Ratio
editor-type = Type
editor-for-example-image-png = For example image/png.
editor-this-image = this image
editor-new-lyrics-file =
    { $kind ->
        [episode] New transcript file
       *[track] New lyrics file
    }
editor-lyrics-file-address =
    { $kind ->
        [episode] Transcript file address
       *[track] Lyrics file address
    }
editor-captions = Captions
editor-these-are-captions = These are captions
editor-apps-show-the-lines =
    { $kind ->
        [episode] Apps show the lines at their times while the episode plays. Use this for an .srt or .vtt file.
       *[track] Apps show the lines at their times while the track plays. Use this for a timed file: .srt or .vtt.
    }
editor-this-lyrics-file =
    { $kind ->
        [episode] this transcript file
       *[track] this lyrics file
    }
# `$disc` is `none` when the item has no season or disc.
editor-track-and-disc =
    { $kind ->
        [episode] { $disc ->
            [none] Episode { $track }
           *[given] Episode { $track } · Season { $name }
        }
       *[track] { $disc ->
            [none] Track { $track }
           *[given] Track { $track } · Disc { $name }
        }
    }
editor-studio-writes-this-as-season = Studio writes this as <code>podcast:season</code>. The Podcasting 2.0 namespace defines it for the seasons of a podcast, so apps can show it as a season.
editor-artwork-of = Artwork of { $name }
editor-track-of = Track { $number } of { $count }
editor-this-content-link = this content link
editor-live-value-address = Live value address { $address }
editor-remove-the-grant-of = Remove the grant of { $name }
editor-live-value-address-of-app = Live value address: { $address }
editor-use-name = Use { $name }
editor-studio-also-changed-the-draft = Studio also changed the draft of { $title }. Open it to examine and write it.
editor-close-the-notice-about = Close the notice about { $title }
editor-select-the-role-of-this = Select the role of this feed first.
editor-roles-on = Roles on { $title }
editor-address-has-a-space = Address has a space. { $address }
editor-ask-to-confirm-name = Ask to Confirm: { $title }
editor-downloading-percent = Downloading { $percent }%
editor-size-of-size = { $done } of { $total }
editor-copy-count =
    { $count ->
        [one] { $count } copy
       *[other] { $count } copies
    }
# `$feed` is the size that the feed gives, and `$file` is the size of the file.
editor-the-feed-gives-size = The feed gives { $feed }. The file is { $file }.
editor-copy-to-pending = Copy to { $host } pending
editor-copy-to = Copy to { $host }
editor-select-file-again = Select { $path } again
editor-adding-percent = Adding… { $percent }%
editor-pointer-to-the-new-address = Pointer to the new address
editor-the-feed-file = The feed file
editor-remove-it-from-the-feed = Remove it from the feed first
editor-new-file = New file: <path>{ $path }</path> ({ $size })
editor-missing-file = Missing: <path>{ $path }</path>
editor-changed-file = Changed: <path>{ $path }</path> ({ $size })
editor-changed-file-was = Changed: <path>{ $path }</path> ({ $size }, was { $was })
editor-move-release = Move { $title }
editor-this-release =
    { $source ->
        [podcast] this podcast
       *[release] This Release
    }
editor-label-and-value = { $label }: <value>{ $value }</value>
editor-move-all-releases-from = Move All Releases from { $host }
editor-new-folder-in = New folder in { $folder }
editor-in-folder = In { $folder }
# `$at` and `$before` are `url` when Studio knows the address.
editor-the-feed-moves-to =
    { $at ->
        [none] The feed moves to { $host } when you write.
       *[url] The feed moves to { $host } when you write, at <url>{ $url }</url>.
    } { $before ->
        [none] The address from before gets { $method ->
            [redirect] a redirect
           *[pointer] a pointer file
        }.
       *[url] The address from before, <from>{ $from }</from>, gets { $method ->
            [redirect] a redirect
           *[pointer] a pointer file
        }.
    }
editor-the-feed-file-names = The feed file names the new feed address <address>{ $url }</address>.
editor-downloading-files =
    { $count ->
        [one] Downloading { $count } file…
       *[other] Downloading { $count } files…
    }
editor-files-not-in-the-library =
    { $count ->
        [one] { $count } file is not in the library ({ $size }).
       *[other] { $count } files are not in the library ({ $size }).
    }
editor-music-index-reads-this-feed = Music Index reads this feed at <address>{ $url }</address>. Studio does not put a pointer file at that address. Use one of these ways.
editor-ask-the-old-host-for = Ask the old host for an HTTP 301 redirect from the old address to <address>{ $url }</address>.
editor-feed-check-of = Feed Check: { $title }
editor-use = Use
editor-from-people = From People
editor-remove = Remove
editor-move-up = Move Up
editor-move-down = Move Down
editor-entry = Entry
editor-add-a-credit = Add a Credit
editor-add-the-credit = Add the Credit
editor-close = Close
editor-fill-this-credit-from-a = Fill this credit from a feed
editor-music-index-has-no-values = Music Index has no values of this feed.
editor-name = Name
editor-picture-address = Picture address
editor-website = Website
editor-replace = Replace
editor-add-a-support-link = Add a Support Link
editor-add-the-support-link = Add the Support Link
editor-fill-this-support-link-from = Fill this support link from a feed
editor-this-feed-has-no-website = This feed has no website.
editor-text = Text
editor-address = Address
editor-add-a-credit-2 = Add a credit
editor-no-people-yet = No people yet.
editor-host-cast = host · cast
editor-role = Role
editor-add-a-support-link-2 = Add a support link
editor-no-support-links-yet = No support links yet.
editor-new-support-link = New support link
editor-no-address = No address
editor-license = License
editor-for-example-cc-by-4 = For example cc-by-4.0.
editor-license-text-address = License text address
editor-properties = Properties
editor-lock-values = Lock Values
editor-advanced = Advanced
editor-audio-file-address = Audio file address
editor-audio-file-size-in-bytes = Audio file size in bytes
editor-audio-file-type = Audio file type
editor-for-example-audio-mpeg = For example audio/mpeg.
editor-duration = Duration
editor-player = Player
editor-position = Position
editor-pause = Pause
editor-play = Play
editor-alternate-file = Alternate file
editor-studio-asks-the-file-host = Studio asks the file host for the size and the type of the file…
editor-studio-found-the-size-and = Studio found the size and the type on the file host.
editor-the-file-host-did-not = The file host did not give all the facts. To type them, open Properties and select Advanced.
editor-studio-could-not-read-the = Studio could not read the facts from the file host. To type them, open Properties and select Advanced.
editor-add-a-track-from-an =
    { $kind ->
        [episode] Add an episode from an address
       *[track] Add a track from an address
    }
editor-choose-files-from-this-computer = Choose Files from This Computer
editor-cancel = Cancel
editor-add-the-track =
    { $kind ->
        [episode] + Add the Episode
       *[track] + Add the Track
    }
editor-title = Title
editor-studio-does-not-keep-audio = Studio does not keep audio files. Give the address where your file host keeps the file.
editor-not-a-nostr-key = Not a Nostr key
editor-the-nostr-key = the Nostr key
editor-studio-could-not-read-your = Studio could not read your feeds.
editor-music-index-did-not-answer = Music Index did not answer.
editor-the-search-relay-did-not = The search relay did not answer.
editor-in-your-feeds = In your feeds
editor-find-a-nostr-profile = Find a Nostr profile
editor-fill-this-nostr-key-from = Fill this Nostr key from a feed
editor-this-feed-has-no-nostr = This feed has no Nostr key.
editor-change = Change
editor-studio-found-no-profile-for = Studio found no profile for this key
editor-name-npub-or-nip-05 = Name, npub or NIP-05 address
editor-from-music-index = From Music Index
editor-fill-from-a-feed = Fill From a Feed
editor-use-the-nostr-key-of = Use the Nostr key of a feed. Few feeds have one.
editor-searching = Searching…
editor-search = Search
editor-use-my-key = Use My Key
editor-use-the-profile-name = Use the profile name
editor-use-the-profile-picture = Use the profile picture
editor-your-people = Your people
editor-a-source-did-not-answer = A source did not answer.
editor-studio-found-no-profile = Studio found no profile.
editor-search-results = Search results
editor-field = Field
editor-choose-an-image = Choose an image
editor-choose-an-audio-file = Choose an audio file
editor-choose-a-lyrics-file =
    { $kind ->
        [episode] Choose a transcript file
        [show] Choose a transcript file
       *[track] Choose a lyrics file
    }
editor-folders = Folders
editor-studio-reads-the-list = Studio reads the list…
editor-files = Files
editor-choose-a-file = Choose a file
editor-where-the-file-comes-from = Where the file comes from
editor-no-file-host-is-connected = No file host is connected.
editor-file-host = File host
editor-drop-a-file-here = Drop a file here.
editor-studio-sends-the-file-to =
    { $source ->
        [podcast] Studio sends the file to the podcast folder. The file host gets the file when you write.
       *[release] Studio sends the file to the release folder. The file host gets the file when you write.
    }
editor-select-a-file = Select a File
editor-studio-could-not-change-the = Studio could not change the file address.
editor-sending-2 = Sending…
editor-choose-2 = Choose…
editor-or-drop-a-file-here = or drop a file here
editor-drop-the-file-here-to = Drop the file here to send it.
editor-studio-does-not-read-this = Studio does not read this kind of file.
editor-a-track-or-an-image =
    { $kind ->
        [episode] An episode or an image of this draft uses a file with this name. Remove the file from the draft first.
        [show] This draft uses a file with this name. Remove the file from the draft first.
       *[track] A track or an image of this draft uses a file with this name. Remove it from the draft first.
    }
editor-a-file-with-this-name = A file with this name exists on the file host already.
editor-this-file-host-has-no = This file host has no public address. Give it one in File hosts.
editor-this-is-not-a-file = This is not a file name that Studio can use.
editor-studio-could-not-import-this = Studio could not import this file.
editor-waiting-to-send = Waiting to send…
editor-a-part-failed-trying-again = A part failed. Trying again…
editor-track-ready =
    { $kind ->
        [episode] Episode ready
       *[track] Track ready
    }
editor-image-ready = Image ready
editor-maximum-fidelity-lossless = Maximum fidelity (lossless)
editor-try-again = Try Again
editor-track-number =
    { $kind ->
        [episode] Episode number
       *[track] Track number
    }
editor-use-for = Use for
editor-cover-image = Cover image
editor-not-used = Not used
editor-add-the-cover-image = + Add the Cover Image
editor-add-tracks =
    { $kind ->
        [episode] Add episodes
       *[track] Add tracks
    }
editor-add-an-episode = Add an Episode
editor-search-episodes = Search episodes
editor-no-episode-matches = No episode matches the search.
editor-show-more-episodes =
    { $count ->
        [one] Show { $count } More Episode
       *[other] Show { $count } More Episodes
    }
editor-episode-type = Episode type
editor-full-episode = Full episode
editor-trailer = Trailer
editor-bonus = Bonus
editor-drop-music-and-image-files =
    { $kind ->
        [episode] Drop audio and image files here.
       *[track] Drop music and image files here.
    }
editor-studio-reads-the-facts-of =
    { $kind ->
        [episode] Studio makes one episode for each audio file.
       *[track] Studio reads the facts of each file, and makes one track for each audio file.
    }
editor-choose-music-and-image-files =
    { $kind ->
        [episode] + Choose Audio and Image Files
       *[track] + Choose Music and Image Files
    }
editor-the-audio-is-already-online = The Audio Is Already Online
editor-select-the-files-to-import = Select the files to import.
editor-retry = Retry
editor-adding = Adding…
editor-what-changes = What changes
editor-view = View
editor-show-only-the-changes = Show Only the Changes
editor-show-the-whole-file = Show the Whole File
editor-changes-between-the-hosted-file = Changes between the hosted file and the draft
editor-apply-to-the-draft = Apply to the Draft
editor-select-one = Select one
editor-your-edit-2 = Your edit
editor-hosted-file-2 = Hosted file
editor-review = Review
editor-studio-reads-the-public-feed = Studio reads the public feed…
editor-the-track-order-changed =
    { $kind ->
        [episode] The episode sequence changed.
       *[track] The track order changed.
    }
editor-the-public-feed-has-no = The public feed has no field changes.
editor-upload = Upload
editor-copy = Copy
editor-delete = Delete
editor-confirm = Confirm
editor-keep = Keep
editor-waiting-for-the-download-studio = Waiting for the download. Studio writes it after the download.
editor-undo = Undo
editor-move = Move
editor-from = From
editor-to = To
editor-tell-podcast-index-and-send = Tell Podcast Index and send a podping
editor-tells-podcast-apps-that-the = Tells podcast apps that the feed changed, so that they show the change in minutes.
editor-untitled-feed = Untitled feed
editor-the-earlier-address-gives-a = The earlier address gives a different file. A cache can cause this for some time.
editor-upload-the-pointer-file-at = Upload the pointer file at the earlier address.
editor-apps-that-use-the-old = Apps that use the old address find the new address only while the old address gives these files.
editor-check-again-before-you-upload = Check again before you upload the pointer file. Upload it only when the earlier address has its own folder.
editor-check-again = Check Again
editor-save-the-pointer-file = Save the Pointer File
editor-the-draft-changed-after-you = The draft changed after you examined it.
editor-studio-could-not-apply-your = Studio could not apply your edits.
editor-studio-could-not-read-the-hosted = Studio could not read the hosted file.
editor-studio-could-not-write-the = Studio could not write the page.
editor-studio-could-not-write-the-release =
    { $source ->
        [podcast] Studio could not write the podcast.
       *[release] Studio could not write the release.
    }
editor-review-changes = Review changes
editor-public-address = Public address
editor-the-public-address = the public address
editor-put-it-online = Put It Online…
editor-studio-could-not-read-the-changes = Studio could not read the changes again.
editor-the-draft-changed-in-a = The draft changed in a different window.
editor-load-the-draft-again = Load the Draft Again
editor-apply-my-edits-to-the = Apply My Edits to the New File
editor-studio-could-not-ask-music = Studio could not ask Music Index about this address.
editor-the-feed-file-is-deleted = The feed file is deleted from its file host.
editor-put-the-file-back = Put the File Back
editor-studio-could-not-examine-the = Studio could not examine the linked feeds.
editor-studio-cannot-write-to-the = Studio cannot write to the file host of this feed. Connect that file host, or move the feed to a file host that you connected.
editor-connect-the-file-host-of = Connect the File Host of This File
editor-move-to-this-file-host = Move to This File Host
editor-move-to-a-file-host = Move to a file host
editor-no-file-host-is-connected-yet = No file host is connected yet. Connect a file host in File hosts first.
editor-the-file-at-the-address = The file at the address before the move stays and does not change. Apps that read that address continue to get the version from before the move.
editor-this-feed-is-hidden-music = This feed is hidden. Music Index and the apps do not list it.
editor-wait-for-each-download-then = Wait for each download, then write.
editor-examine-the-changes = Examine the Changes
editor-write-error = Write error
editor-writing = Writing…
editor-write-to-the-file-host = Write to the File Host
editor-upload-it-yourself = Upload It Yourself…
editor-upload-was-canceled = Upload was canceled.
editor-reading-the-files = Reading the files…
editor-the-feed-is-written = The feed is written.
editor-this-write-changes-the-feed = This write changes the feed GUID.
editor-type-the-feed-title-in = Type the feed title in Review.
editor-edit = Edit
editor-check-addresses = Check Addresses
editor-addresses = Addresses
editor-paste-again = Paste Again
editor-use-it-anyway = Use It Anyway
editor-file = File
editor-select-a-file-2 = Select a file
editor-no-address-yet = No address yet
editor-save-file = Save File
editor-save-the-feed = Save the Feed
editor-earlier-versions = Earlier versions
editor-no-earlier-versions-yet = No earlier versions yet.
editor-put-in-the-draft = Put in the Draft
editor-versions = Versions
editor-undo-ctrl-z = Undo (Ctrl+Z)
editor-redo = Redo
editor-redo-ctrl-shift-z = Redo (Ctrl+Shift+Z)
editor-not-loaded-yet = Not loaded yet.
editor-feed-facts = Feed facts
editor-address-guid-file-version-and = Address, GUID, file, version and announcement
editor-feed-address = Feed address
editor-address-source = Address source
editor-feed-guid = Feed GUID
editor-version = Version
editor-announcement = Announcement
editor-new-feed-address = New feed address
editor-read-only-connect-the-folder = Read-only. Connect the folder that holds this file in File hosts.
editor-not-read-yet = Not read yet
editor-retire-and-remove = Retire and remove
editor-what-do-you-want-to = What do you want to do?
editor-delete-the-feed = Delete the Feed
editor-retire = Retire
editor-stop-retiring = Stop Retiring
editor-delete-from-file-host = Delete from File Host…
editor-path = Path
editor-also-include-the-audio-and = Also include the audio and image files
editor-also-delete-the-audio-and = Also delete the audio and image files
editor-studio-deletes-only-the-feed = Studio deletes only the feed file.
editor-studio-is-counting-the-files = Studio is counting the files.
editor-select-all = Select All
editor-deselect-all = Deselect All
editor-audio = Audio
editor-image = Image
editor-pointer-file = Pointer file
editor-a-different-feed-uses-this = A different feed uses this file
editor-i-deleted-these-files = I Deleted These Files
editor-open-3 = Open
editor-add-a-file-host = Add a File Host
editor-open-changes = Open Changes
editor-now = Now
editor-now-2 = now
editor-no-label-matches = No label matches.
editor-no-publisher-matches = No publisher matches.
editor-make-a-new-release = + Make a new release
editor-in-your-collection = In your collection
editor-on-music-index = On Music Index
editor-no-release-matches = No release matches.
editor-no-other-page-of-your = No other page of your collection matches.
editor-new = New
editor-studio-could-not-add-the = Studio could not add the releases.
editor-linked-artist-and-label-pages = Linked artist and label pages
editor-not-linked-to-an-artist = Not linked to an artist or label page yet.
editor-link-to-an-artist-or = Link to an artist or label page
editor-select-a-page = Select a page
editor-link-to-this-page = Link to This Page
editor-studio-has-no-other-artist = Studio has no other artist or label page to link to.
editor-open-that-feed-and-select = Open that feed and select its role first.
editor-no-role = No role
editor-not-in-the-collection = Not in the collection
editor-primary = Primary
editor-cover-image-address = Cover image address
editor-use-this-address = Use This Address
editor-artwork = Artwork
editor-nostr-profile = Nostr profile
editor-studio-could-not-save-the = Studio could not save the edits. Save them before Undo.
editor-loading-credits = Loading credits…
editor-remove-the-others = Remove the Others
editor-release-alias = Release alias
editor-the-artist-name-that-podcast = The artist name that podcast apps show.
editor-description = Description
editor-explicit = Explicit
editor-off-means-clean-studio-adds = Off means clean. Studio adds the tag only when you set the switch.
editor-kind = Kind
editor-saves-at-once-the-feed = Saves at once. The feed file has no tag for the kind.
editor-language = Language
editor-for-example-en-or-de = For example en or de-AT.
editor-owner = Owner
editor-owner-name = Owner name
editor-owner-email = Owner email
editor-keywords = Keywords
editor-words-that-apps-can-search = Words that apps can search for, with a comma between them.
editor-lock-against-import = Lock against import
editor-remove-the-lock = Remove the Lock
editor-the-lock-is-removed-from = The lock is removed from this draft.
editor-op3-statistics = OP3 statistics
editor-op3-counts-the-downloads-of =
    { $kind ->
        [episode] OP3 counts the downloads of each episode. Studio adds the OP3 address to each audio address.
       *[track] OP3 counts the downloads of each track. Studio adds the OP3 address to each audio address.
    }
editor-op3-statistics-2 = OP3 Statistics
editor-editors = Editors
editor-managing-editor = Managing editor
editor-webmaster = Webmaster
editor-hide-from-apps = Hide from apps
editor-apps-and-directories-do-not = Apps and directories do not list a hidden feed. The feed stays at its address.
editor-podcast = Podcast
editor-episodes = Episodes
editor-no-date = No date
editor-feed = Feed
editor-album = Album
editor-studio-sets-the-track-numbers = Studio sets the track numbers (podcast:episode and itunes:episode) from this sequence. It does not change the publication dates.
editor-tracks = Tracks
editor-untitled-track =
    { $kind ->
        [episode] Untitled episode
       *[track] Untitled track
    }
editor-more = More
editor-playlist = Playlist
editor-find-tracks-to-add = Find Tracks to Add
editor-in-the-playlist = In the playlist
editor-add = Add
editor-search-music-index = Search Music Index
editor-my-releases = My Releases
editor-done = Done
editor-where-the-tracks-come-from = Where the tracks come from
editor-find-music-to-recommend = Find music to recommend
editor-find-tracks-to-add-2 = Find tracks to add
editor-artist-or-feed-name = Artist or feed name
editor-this-feed-has-no-tracks = This feed has no tracks.
editor-loading-your-releases = Loading your releases…
editor-your-collection-has-no-feeds = Your collection has no feeds.
editor-your-collection-has-no-release = Your collection has no release with tracks.
editor-your-collection-has-no-other = Your collection has no other feed with a feed GUID.
editor-add-an-image = Add an image
editor-no-more-images-yet = No more images yet.
editor-uses-the-release-cover =
    { $kind ->
        [episode] Uses the podcast cover
       *[track] Uses the release cover
    }
editor-track-image-address =
    { $kind ->
        [episode] Episode image address
       *[track] Track image address
    }
editor-use-the-release-cover =
    { $kind ->
        [episode] Use the Podcast Cover
       *[track] Use the Release Cover
    }
editor-more-artwork = More artwork
editor-people = People
editor-recommended-music = Recommended music
editor-find-music-to-recommend-2 = Find Music to Recommend
editor-podcast-apps-send-the-payments = Podcast apps send the payments of listeners to the recipients on this tab.
editor-support-links = Support links
editor-publication-date = Publication date
editor-credits = Credits
editor-use-the-release-credits =
    { $kind ->
        [episode] Use the podcast credits
       *[track] Use the release credits
    }
editor-credits-for-this-track =
    { $kind ->
        [episode] Credits for this episode
       *[track] Credits for this track
    }
editor-same-as-the-release =
    { $kind ->
        [episode] Same as the podcast
       *[track] Same as the release
    }
editor-support-links-of-this-track =
    { $kind ->
        [episode] Support links of this episode
       *[track] Support links of this track
    }
editor-this-track-uses-the-release =
    { $kind ->
        [episode] This episode uses the podcast credits.
       *[track] This track uses the release credits.
    }
editor-this-track-uses-the-release-support =
    { $kind ->
        [episode] This episode uses the podcast support links.
       *[track] This track uses the release support links.
    }
editor-add-a-lyrics-file =
    { $kind ->
        [episode] Add a transcript file
       *[track] Add a lyrics file
    }
editor-no-lyrics-files-yet =
    { $kind ->
        [episode] No transcript files yet.
       *[track] No lyrics files yet.
    }
editor-payments = Payments
editor-identity = Identity
editor-track-guid =
    { $kind ->
        [episode] Episode GUID
       *[track] Track GUID
    }
editor-experimental = Experimental
editor-disc-number =
    { $kind ->
        [episode] Season number
       *[track] Disc number
    }
editor-disc-name =
    { $kind ->
        [episode] Season name
       *[track] Disc name
    }
editor-disc =
    { $kind ->
        [episode] Season
       *[track] Disc
    }
editor-studio-gives-one-when-it = Studio gives one when it saves
editor-not-set = Not set
editor-remove-the-track =
    { $kind ->
        [episode] Remove the Episode
       *[track] Remove the Track
    }
editor-the-track-before-this-one =
    { $kind ->
        [episode] Newer episode
       *[track] The track before this one
    }
editor-the-track-after-this-one =
    { $kind ->
        [episode] Older episode
       *[track] The track after this one
    }
editor-track-tabs =
    { $kind ->
        [episode] Episode tabs
       *[track] Track tabs
    }
editor-add-a-live-show = Add a live show
editor-add-the-show = + Add the Show
editor-plan-the-next-show-button = Plan the Next Show…
editor-plan-the-next-show = Plan the next show
editor-next-show-copied = Copied from the ended show: description, explicit mark, images, stream, credits, content links, support links, license and payments.
editor-next-show-not-copied = Not copied: the live value addresses and the payment time splits. They belong to one show.
editor-start-time = Start time
editor-add-a-content-link = Add a content link
editor-a-content-link-is-recommended = A content link is recommended. It gives a page for a person, for example a web player.
editor-new-content-link = New content link
editor-link-address = Link address
editor-link-text = Link text
editor-live-shows = Live shows
editor-add-a-live-show-2 = + Add a Live Show
editor-no-live-show-yet = No live show yet.
editor-untitled-show = Untitled show
editor-live-show = Live show
editor-connected-apps = Connected apps
editor-let-an-app-manage-live = Let an App Manage Live Shows…
editor-let-an-app-manage-live-shows = Let an app manage live shows
editor-this-app-can-do-these = This app can do these operations on this feed:
editor-the-feed-grant-stays-until = The feed grant stays until you remove it, remove the app, or remove or retire the feed.
editor-allow = Allow
editor-app = App
editor-loading-connected-apps = Loading connected apps…
editor-add-an-app-on-the = Add an app on the Connected apps page in Settings.
editor-no-app-has-a-feed = No app has a feed grant.
editor-each-active-app-already-has = Each active app already has a feed grant.
editor-granted-writes = Granted writes
editor-status = Status
editor-show = Show
editor-stream = Stream
editor-stream-type = Stream type
editor-choose-a-type = Choose a type
editor-other = Other…
editor-check-stream = Check Stream
editor-live-value = Live value
editor-live-item-guid = Live item GUID
editor-remove-the-show = Remove the Show
editor-end-time = End time
editor-image-address = Image address
editor-stream-address = Stream address
editor-content-links = Content links
editor-the-button-changes-the-draft = The button changes the draft and opens the review sheet. The file host does not change until you write.
editor-for-example-application-x-mpegurl = For example application/x-mpegURL.
editor-other-stream-type = Other stream type
editor-checking = Checking…
editor-check = Check
editor-no-protocol = No protocol
editor-has-a-guid = Has a GUID
editor-no-guid-yet = No GUID yet
editor-untitled-release = Untitled release
editor-save = Save
editor-roles = Roles
editor-studio-could-not-change-the-roles = Studio could not change the roles.
editor-studio-could-not-change-the-role = Studio could not change the role.
editor-top-level = Top level
editor-ask-to-confirm = Ask to Confirm…
editor-link-a-release = + Link a Release
editor-release = Release
editor-select-a-release = Select a release
editor-add-the-release = Add the Release
editor-the-name-that-podcast-apps = The name that podcast apps show for this page.
editor-custom = Custom
editor-select-a-role = Select a role
editor-to-change-the-roles-connect = To change the roles, connect the folder that holds this feed in File hosts.
editor-a-feed-has-one-or = A feed has one or more roles.
editor-other-roles = Other roles
editor-a-role-that-is-not = A role that is not in the list, for example studio. Put a comma between two roles.
editor-add-2 = + Add
editor-not-in-the-library = Not in the library
editor-queued = Queued
editor-download-failed = Download failed
editor-download = Download
editor-the-download-failed = The download failed.
editor-stop = Stop
editor-deletion-pending = Deletion pending
editor-stays-after-the-write = Stays after the write
editor-copy-pending = Copy pending
editor-used-by-the-feed = Used by the feed
editor-use-this-copy = Use This Copy
editor-in-use = In use
editor-not-in-use = Not in use
editor-not-in-the-library-studio = Not in the library. Studio uses the file on its file host.
editor-studio-sends-this-file-to = Studio sends this file to its file host when you write.
editor-download-to-this-device = Download to This Device
editor-add-the-file-again = Add the File Again
editor-add-to-the-library = Add to the Library
editor-forget-the-file = Forget the File
editor-forget-the-file-2 = Forget the File…
editor-download-again = Download Again
editor-restore-the-hosted-copy = Restore the Hosted Copy…
editor-use-the-new-file = Use the New File
editor-no-copy-on-a-file = No copy on a file host
editor-what-moves = What moves
editor-add-to-the-draft = Add to the Draft
editor-to-this-file-host = To this file host
editor-the-plan = The plan
editor-each-file-of-this-release =
    { $source ->
        [podcast] Each file of this podcast is on this file host.
       *[release] Each file of this release is already on this file host.
    }
editor-keep-the-old-files-for = Keep the old files for
editor-the-next-page-shows-the = The next page shows the changes of each release. Nothing changes on a file host until you write.
editor-review-the-changes = Review the Changes
editor-review-the-deletion = Review the Deletion
editor-keep-the-files = Keep the Files
editor-delete-now = Delete Now…
editor-change-library-folder = Change Library Folder
editor-selected-folder = Selected folder
editor-default = Default
editor-move-the-folder = Move the Folder
editor-studio-could-not-set-up = Studio could not set up the library.
editor-choose-folder = Choose Folder…
editor-new-folder = New Folder
editor-create-folder = Create Folder
editor-new-folder-2 = New folder
editor-in-the-library-folder = In the library folder
editor-up-one-level = Up One Level
editor-the-library-folder-has-no = The library folder has no folders.
editor-loading-the-files = Loading the files…
editor-file-hosts = File hosts
editor-library-files = Library files
editor-move-the-files-too = Move the Files Too
editor-changes-in-the-library-folder = Changes in the library folder
editor-move-this-release =
    { $source ->
        [podcast] Move This Podcast…
       *[release] Move This Release…
    }
editor-scanning = Scanning…
editor-scan-the-file-hosts = Scan the File Hosts
editor-on-this-computer = On this computer
editor-release-folder =
    { $source ->
        [podcast] Podcast folder
       *[release] Release folder
    }
editor-change-2 = Change…
editor-scan-the-library-folder = Scan the Library Folder
editor-old-files-to-delete = Old files to delete
editor-stop-all = Stop All
editor-download-all = Download All
editor-no-files-yet = No files yet.
editor-other-files-on-the-file = Other files on the file hosts
editor-feed-check = ‹ Feed Check
editor-copied = Copied
editor-copy-the-report = Copy the Report
editor-studio-could-not-add-the-release = Studio could not add the release to the page.
editor-reading = Reading…
editor-working = Working…
editor-studio-could-not-save-the-change = Studio could not save the change.
editor-your-release-folder-has-a =
    { $source ->
        [podcast] The podcast folder has a copy that Studio wrote. You did not upload it. The hosted file is different.
       *[release] Your release folder has a copy of this feed that Studio wrote and you did not upload. The hosted file is different.
    }
editor-keep-my-copy = Keep My Copy
editor-use-the-hosted-file = Use the Hosted File
editor-this-is-not-a-full = This is not a full web address. Start it with https://.
editor-use-value = Use { $value }
editor-position-of-name = Position of { $name }
editor-remove-name = Remove { $name }
editor-move-up-name = Move Up: { $name }
editor-move-down-name = Move Down: { $name }
editor-fill-the-form-from-a = Fill the form from a feed.
editor-fill-empty-fields-and-review = Fill empty fields and review other values.
editor-fill-the-address-from-the = Fill the address from the website of a feed.
editor-credit = Credit
editor-support-link = Support link
editor-use-the-nostr-key-value = Use the Nostr key { $key }
# A name that replaces an empty name, for example in "Remove this person".
editor-this-person = this person
editor-this-support-link = this support link
editor-this-feed = this feed
editor-confirmed-at = Confirmed at <domain>{ $domain }</domain>
# The accessible name of a button of a file field. $button is the text of the button.
editor-picker-field =
    { $field ->
        [cover] the cover image
        [track-image] { $kind ->
            [episode] the episode image
           *[track] the track image
        }
        [live-image] the image of the show
        [track-audio] the audio file
        [lyrics] { $kind ->
            [episode] the transcript file
            [show] the transcript file
           *[track] the lyrics file
        }
       *[artwork] the image
    }
editor-button-of-field = { $button }: { editor-picker-field }
editor-choose-field = Choose… { editor-picker-field }
editor-sending-percent = Sending… { $percent }%
editor-was-address = Was: <code>{ $address }</code>
editor-studio-converts-this-wav-file = Studio converts this WAV file to MP3 and FLAC. Each app plays the MP3 file. An app that offers a choice can also play the lossless FLAC file.
editor-studio-makes-an-mp3-file = Studio makes an MP3 file from this FLAC file. Each app plays the MP3 file. An app that offers a choice can also play the lossless FLAC file.
editor-apple-podcasts-asks-for-jpeg = Apple Podcasts asks for JPEG or PNG art. Other apps show this GIF image.
editor-on-the-file-host-already = On the file host already
editor-try-again-name = Try again: { $name }
editor-progress-of-name = Progress of { $name }
editor-standard-plays-in-each-app = Standard: plays in each app
editor-track-file =
    { $kind ->
        [episode] Episode file
       *[track] Track file
    }
editor-add-count-tracks =
    { $kind ->
        [episode] { $count ->
            [0] + Add the Episode
            [one] + Add the Episode
           *[other] + Add { $count } Episodes
        }
       *[track] { $count ->
            [one] + Add { $count } Track
           *[other] + Add { $count } Tracks
        }
    }
editor-your-edit-value = Your edit: { $value }
editor-hosted-file-value = Hosted file: { $value }
editor-redirects-to = Redirects to <address>{ $url }</address>
editor-the-feed-names-self = The feed names <self>{ $selfUrl }</self>. Its address is <draft>{ $draftUrl }</draft>.
editor-file-operations = File operations ({ $count })
editor-the-release-is-written = The release is written. Its address is now in “{ $title }”, so “{ $title }” has a new change. Open it and select <strong>{ editor-review }</strong>.
editor-open-title = Open { $title }
editor-examine-the-changes-again = Examine the changes again.
editor-title-also-changed = { $title } also changed.
editor-load-the-draft-again-to = Load the draft again to continue. Studio then discards the changes that this window made since the last save.
editor-title-and-text = <strong>{ $title }:</strong> { $text }
# A level such as "Warning" and a text of one row of Review.
editor-level-line = { $level }: { $text }
editor-old-address = Old address: <code>{ $address }</code>
editor-the-old-files-stay-on = <strong>The old files stay on { $name }.</strong> Studio cannot change or delete them. If { $name } can replace a file, save the pointer file and upload it in place of the old feed file. The pointer file tells apps the new address.
# A name that replaces the name of a file host that Studio does not find.
editor-file-host-2 = file host
editor-count-files =
    { $count ->
        [one] { $count } file
       *[other] { $count } files
    }
editor-of-match = { $matched } of { $count } match
editor-upload-status =
    { $status ->
        [accepted] accepted
       *[checked] checked
    }
editor-old-audio-file = Old audio file: <address>{ $address }</address>
editor-before-each-write = Before each write, Studio keeps the file that the write replaces.
editor-before-each-write-draft = Before each write, Studio keeps the file that the write replaces. To go back, put an earlier version in the draft, examine the changes and write them.

## errors.js

errors-studio-made-the-vault-it = Studio made the vault. It asks for the passphrase at each start.
errors-studio-can-read-only-a = Studio can read only a public address. Type the public address of the feed.
errors-music-index-gave-an-answer = Music Index gave an answer that is too large for Studio. Try again later.
errors-the-file-host-refused-to = The file host refused to let Studio change this folder. Give the login write permission on the folder, or select a different folder.
errors-studio-wrote-the-files-but = Studio wrote the files, but the file host does not show them as Studio wrote them. Try again. If this occurs again, examine the files on the file host.
errors-there-is-not-enough-free = There is not enough free disk space for this download. Make space free, or change "Free space to keep, in MB" in Settings.
errors-the-other-server-gave-an = The other server gave an error. Try again later.
errors-make-sure-that-studio-is = Make sure that Studio is still running, then try again.
errors-check-the-internet-connection-then = Check the internet connection, then try again.
errors-upload-the-file-to-that = Upload the file to that address, or correct the public address of the file host.
errors-the-file-host-did-not = The file host did not answer. Check the connection, then try again.
errors-the-file-host-refused-the = The file host refused the login. Check the login of the file host in File hosts.
errors-open-file-hosts-then-select = Open File hosts, then select Enter the Key on this file host.
errors-unlock-the-vault-then-try = Unlock the vault, then try again.
errors-connect-your-nostr-signer-then = Connect your Nostr signer, then try again.
errors-studio-could-not-save-the = Studio could not save the edits of the page. Close this sheet, save the edits, then try again.
errors-the-page-changed-in-a = The page changed in a different place. Open the page again, then do the change again.
errors-select-keep-my-copy-or = Select Keep My Copy or Use the Hosted File.
errors-the-file-host-has-no = The file host has no file at the path of this feed. Put the file back, then select Try Again.
errors-read-the-feed-again-with = Read the feed again with Read Again on the page, then do the change again.
errors-the-draft-changed-after-review = The draft changed after Review. Review the feed again.
errors-in-file-hosts-select-show = In File hosts, select Show All Files… in the menu of the file host. Delete the file at the path of this feed, then try again.
errors-give-the-file-a-different = Give the file a different name, then try again.
errors-studio-cannot-change-this-feed = Studio cannot change this feed. It is read-only.
errors-write-or-discard-the-changes = Write or discard the changes first.
errors-give-this-file-host-a = Give this file host a public address in File hosts.
errors-the-file-is-too-large = The file is too large. Use a smaller file.
errors-the-file-is-too-large-use = The file is too large. Use a smaller file, or change "Largest download, in MB" in Settings.
errors-studio-could-not-read-the = Studio could not read the feed at its public address. Try again later.
errors-studio-could-not-read-the-feed = Studio could not read the feed at its new address. Try again later.
errors-studio-cannot-read-music-index = Studio cannot read Music Index now. Try again.
errors-try-again-if-the-error = Try again. If the error stays, restart Studio.
errors-studio-could-not-open-the = Studio could not open the draft.
errors-the-hosted-file-changed-after = The hosted file changed after the draft started. Studio did not write this feed.
errors-studio-could-not-open-the-file =
    Studio could not open the { $kind ->
        [release] release
       *[feed] feed
    } file.
errors-studio-did-not-finish-the-write = Studio did not finish the write of this feed. { $step }

## failures.js

failures-the-address-gives-a-page = The address gives a page that is not a feed. The site may have moved the feed. Ask the owner of the site for its new address.
failures-the-address-gives-no-file = The address gives no file. The site removed or moved the feed.
failures-the-site-gave-an-error = The site gave an error. Try again later.
failures-studio-could-not-connect-to = Studio could not connect to the site. Try again later.
failures-the-file-is-too-large = The file is too large to be a feed.
failures-the-address-is-not-a = The address is not a web address. It must start with https:// or http://.
failures-music-index-does-not-know = Music Index does not know this feed.
failures-studio-could-not-get-the = Studio could not get the address of this feed from Music Index. Try again later.
failures-the-file-is-not-an = The file is not an MSP 2.0 backup.
failures-studio-could-not-read-the = Studio could not read the feed.
failures-studio-cannot-connect-to-the-site = Studio on a server cannot connect to { $site }, because it is not a public address.
failures-studio-cannot-connect-to-this = Studio on a server cannot connect to this address, because it is not a public address.

## feedcheck.js

feedcheck-stops-the-write = Stops the write
feedcheck-warning = Warning
feedcheck-notice = Notice
feedcheck-question = Question
feedcheck-a-copy-pays-other-people = A Copy Pays Other People
feedcheck-music-index-has-a-copy = Music Index has a copy of this feed at a different address. The copy has the same GUID, and its payments go to other people.
feedcheck-only-the-operator-of-music = Only the operator of Music Index can remove the copy. Studio does not send this report. Copy it and send it to the operator.
feedcheck-music-index-has-another-address = Music Index Has Another Address
feedcheck-a-redirect-at-the-old = A redirect at the old host
feedcheck-a-request-to-the-operator = A request to the operator of Music Index
feedcheck-send-the-two-addresses-and = Send the two addresses and the GUID to the operator of Music Index.
feedcheck-upload-the-file = Upload the File
feedcheck-choose-a-file = Choose a File…
feedcheck-add-the-link = Add the Link
feedcheck-use-the-public-address = Use the Public Address
feedcheck-use-the-https-address = Use the https Address
feedcheck-add-https = Add https://
feedcheck-read-the-size = Read the Size
feedcheck-open-the-track =
    { $kind ->
        [episode] Open the Episode
        [show] Open the Show
       *[track] Open the Track
    }
feedcheck-select-a-language = Select a Language
feedcheck-link-a-page = Link a Page
feedcheck-make-it-the-artist-link = Make It the Artist Link
feedcheck-add-tracks = Add Tracks
feedcheck-add-a-cover = Add a Cover
feedcheck-add-a-recipient = Add a Recipient
feedcheck-use-lnurl-address = Use LNURL Address
feedcheck-use-node-address = Use Node Address
feedcheck-put-back = Put Back
feedcheck-keep-the-new-guid = Keep the New GUID
feedcheck-find-the-guid = Find the GUID
feedcheck-remove-the-entry = Remove the Entry
feedcheck-use-the-release-date = Use the Release Date
feedcheck-correct-the-date = Correct the Date
feedcheck-this-release-has-no-artist = This release has no artist page.
feedcheck-this-feed-has-no-artist = This feed has no artist, label or publisher page.
feedcheck-music-index-lists-each-release = Music Index lists each release under its artist.
feedcheck-artist-page = Artist page
feedcheck-link-an-artist-page-first = Link an artist page first.
feedcheck-music-index-lists-each-feed = Music Index lists each feed under its page.
feedcheck-page = Page
feedcheck-link-a-page-first = Link a page first.
feedcheck-select-a-page = Select a page
feedcheck-make-an-artist-page = Make an Artist Page…
feedcheck-link-and-continue = Link and Continue
feedcheck-new-artist-page = New artist page…
feedcheck-add-a-track-or-a = Add a track or a split. You can write it now and add them later.
feedcheck-a-release-needs-an-artist = A release needs an artist page.
feedcheck-a-release-needs-a-page = A release needs a page.
feedcheck-keep-the-release = Keep the Release
feedcheck-this-write-changes-the-guid = This write changes the GUID
feedcheck-apps-can-show-the-feed = Apps can show the feed as a new show.
feedcheck-keep-the-old-guid = Keep the Old GUID
feedcheck-this-move-replaces-a-file = This move replaces a file with a different GUID
feedcheck-music-index-has-a-different = Music Index has a different feed at this address
feedcheck-use-all = Use All
feedcheck-from-people = From People
feedcheck-checking = Checking…
feedcheck-not-checked = Not checked
feedcheck-no-problem = No problem
feedcheck-feed-check-2 = Feed check
feedcheck-tracks = Tracks
feedcheck-cover-image = Cover image
feedcheck-audio-file-of-each-track = Audio file of each track
feedcheck-payment-recipient = Payment recipient
# `line` is the closed line of a narrow page, with no period at its end.
feedcheck-the-feed-file-is-deleted =
    { $form ->
        [line] The feed file is deleted. Put the file back to check this release
       *[title] The feed file is deleted. Put the file back to check this release.
    }
feedcheck-studio-could-not-check-this =
    { $form ->
        [line] Studio could not check this release
       *[title] Studio could not check this release.
    }
feedcheck-checking-this-release = Checking this release…
feedcheck-this-release-has-each-thing =
    { $form ->
        [line] This release has each thing it needs
       *[title] This release has each thing it needs.
    }
feedcheck-show-what-to-do = Show What to Do
feedcheck-show-the-ways = Show the Ways
feedcheck-read-the-durations = Read the Durations
feedcheck-not-read = Not read
feedcheck-studio-found-no-problem = Studio found no problem in this feed.
feedcheck-this-feed-has-no-file-host = This feed has no file host, so Studio shows the findings and does not repair them.
feedcheck-this-feed-has-a-feed-grant = This feed has a feed grant. Studio refuses a granted change while the draft has changes. A repair adds a change to the draft.
feedcheck-studio-could-not-read-this = Studio could not read this address.
feedcheck-studio-is-reading-the-addresses = Studio is reading the addresses of this feed.
feedcheck-the-link-has-no-role = The link to { $title } has no role.
feedcheck-music-index-does-not-list =
    { $titled ->
        [no] Music Index does not list Untitled feed: it has no track and no payment split.
       *[yes] Music Index does not list { $title }: it has no track and no payment split.
    }
feedcheck-has-no-other-artist-page = { $title } has no other artist page.
feedcheck-has-no-other-page = { $title } has no other artist, label or publisher page.
feedcheck-link-a-page-to-first = Link a page to { $title } first.
feedcheck-payments-from-other-feeds-stop = Payments from other music feeds that name { $guid } stop.
feedcheck-the-address-served-the-guid = The address served the GUID { $known }. It then serves { $new }.
feedcheck-payments-that-name-stop = Payments that name { $guid } stop.
feedcheck-music-index-holds-at-this-address = Music Index holds { $known } at this address. This feed has { $new }.
feedcheck-known-and-new-guid = Known: { $known } → New: { $new }
# `$word` is the title of the feed, or CHANGE. The user types it.
feedcheck-type-to-change-the-guid = Type { $word } to change the GUID
feedcheck-repair-these-addresses-first = Repair these addresses first.
feedcheck-addresses-that-are-not-full =
    { $count ->
        [one] { $count } feed has addresses that are not full
       *[other] { $count } feeds have addresses that are not full
    }
feedcheck-add-https-in-feeds =
    { $count ->
        [one] Add https:// in { $count } Feed
       *[other] Add https:// in { $count } Feeds
    }
feedcheck-use-the-people-values-in =
    { $count ->
        [one] Use the People Values in { $count } Feed
       *[other] Use the People Values in { $count } Feeds
    }
feedcheck-feeds-that-differ-from-people =
    { $count ->
        [one] { $count } feed differs from People
       *[other] { $count } feeds differ from People
    }
feedcheck-count-keys =
    { $count ->
        [one] { $count } key
       *[other] { $count } keys
    }
feedcheck-count-websites =
    { $count ->
        [one] { $count } website
       *[other] { $count } websites
    }
feedcheck-count-findings =
    { $count ->
        [one] { $count } finding
       *[other] { $count } findings
    }
feedcheck-count-addresses-not-read =
    { $count ->
        [one] { $count } address not read
       *[other] { $count } addresses not read
    }
feedcheck-feed-check-with-state = Feed check · { $text }
feedcheck-feed-check-detail = Feed check: { $text }
feedcheck-tracks-have-no-audio-file =
    { $count ->
        [one] { $count } track has no audio file
       *[other] { $count } tracks have no audio file
    }
feedcheck-this-release-needs =
    { $count ->
        [one] This release needs { $count } thing
       *[other] This release needs { $count } things
    }
feedcheck-write = Write { $title }…
feedcheck-use-the-guid-of = Use the GUID of { $title }
# `$guid` is the short form of a GUID.
feedcheck-put-back-guid = Put Back { $guid }
feedcheck-studio-read-durations =
    { $count ->
        [one] Studio read { $count } duration.
       *[other] Studio read { $count } durations.
    }
feedcheck-files-did-not-load =
    { $count ->
        [one] { $count } file did not load.
       *[other] { $count } files did not load.
    }
feedcheck-tracks-have-no-duration =
    { $count ->
        [one] { $count } track has no duration
       *[other] { $count } tracks have no duration
    }
feedcheck-tracks-have-no-date =
    { $kind ->
        [episode] { $count ->
            [one] { $count } episode has no date
           *[other] { $count } episodes have no date
        }
       *[track] { $count ->
            [one] { $count } track has no date
           *[other] { $count } tracks have no date
        }
    }

## feeddelete.js

feeddelete-move-the-feed-to-a = Move the feed to a different file host
feeddelete-apps-and-music-index-follow = Apps and Music Index follow. Nothing is lost.
feeddelete-take-the-feed-out-of = Take the feed out of the apps
feeddelete-the-file-stays-you-can = The file stays. You can stop this later.
feeddelete-delete-the-feed = Delete the feed
feeddelete-the-feed-stops-working-in = The feed stops working in each app.
feeddelete-if-it-expires-its-new = If it expires, its new owner can publish a feed with the same GUID and collect the payments that apps still send to it.
feeddelete-if-it-expires-its-new-owner = If it expires, its new owner can take over this feed and its payments.
feeddelete-music-index-does-not-hold = Music Index does not hold this feed
feeddelete-studio-keeps-a-copy-of = Studio keeps a copy of the feed
feeddelete-the-feed-file-of-this =
    { $source ->
        [podcast] The feed file of this podcast is deleted from its file host.
       *[release] The feed file of this release is deleted from its file host.
    }
feeddelete-review-and-write-to-stop = Review and write to stop.
feeddelete-review-and-write-to-start = Review and write to start.
feeddelete-ready-to-delete-the-file = Ready to delete the file
feeddelete-waiting-for-music-index = Waiting for Music Index
feeddelete-not-written-yet = Not written yet.
feeddelete-hide-from-apps-is-off = Hide from apps is off in the draft. The last write still hides the feed.
feeddelete-hide-from-apps-is-not = Hide from apps is not on in the draft or last write.
feeddelete-waits-for-step-1 = Waits for step 1.
feeddelete-the-feed-asks-to-be = The feed asks to be removed
feeddelete-music-index-removes-the-entry = Music Index removes the entry
feeddelete-music-index-removed-the-entry = Music Index removed the entry. You can delete the file now.
feeddelete-wait-until-music-index-removes = Wait until Music Index removes the entry.
feeddelete-select-all = Select All
feeddelete-deselect-all = Deselect All
feeddelete-cancel-the-delete = Cancel the Delete
feeddelete-not-deleted = Not deleted
feeddelete-studio-does-not-delete-this = Studio does not delete this file. It tells the apps the new address of the feed.
feeddelete-the-feed-uses-this-file = The feed uses this file.
feeddelete-a-spare-copy-the-feed = A spare copy. The feed does not use it.
feeddelete-studio-deletes-it-after-the = Studio deletes it after the feed is written.
feeddelete-studio-makes-sure-that-the = Studio makes sure that the file host gives this file.
feeddelete-the-old-copy-stays-studio = The old copy stays. Studio asks you before it deletes this file.
feeddelete-this-write-deletes-the-feed = This write deletes the feed file.
feeddelete-these-files-are-still-on = These files are still on { $host }. Delete them by hand, then select I Deleted These Files again.
feeddelete-delete-these-files-by-hand = Delete these files by hand on { $host }.
feeddelete-music-index-reads-this-feed-from = Music Index reads this feed from { $address }. This file is a leftover copy.
feeddelete-keep-the-domain = Keep the domain { $host }.
feeddelete-you-can-put-the-file = You can put the file back later with <button>Put the File Back</button> on this feed
feeddelete-checked-at = Checked at { $time }
# The first step of a retire. `$timed` says that the step has a write time.
feeddelete-written =
    { $timed ->
        [yes]
            { $podping ->
                [yes] Written at { $time }, with a podping.
               *[no] Written at { $time }.
            }
       *[no]
            { $podping ->
                [yes] Written, with a podping.
               *[no] Written.
            }
    }
# The second step of a retire. `$window` says that Studio checks by itself.
# `$answer` is the answer of the last check of Music Index.
feeddelete-check-answer =
    { $window ->
        [yes] Music Index reads the feed after the podping. Studio checks again by itself for 10 minutes.
       *[no] Music Index reads the feed after the podping.
    } { $answer ->
        [leftover] Music Index reads this feed from { $address }. This file is a leftover copy. Studio cannot check Podcast Index.
        [removed] Music Index does not hold this feed. Studio cannot check Podcast Index.
        [other-guid] Music Index holds this feed with a different GUID. Studio cannot check Podcast Index.
        [failed] Studio could not read { $address }. Studio cannot check Podcast Index.
        [no-guid] This feed has no GUID. Studio did not send a request. Studio cannot check Podcast Index.
       *[none] Studio cannot check Podcast Index.
    }
feeddelete-check-again = Check Again
feeddelete-delete-the-feed-button = Delete the Feed
feeddelete-delete-feed-files =
    { $count ->
        [one] Delete the Feed File
       *[other] Delete { $count } Files
    }
feeddelete-delete-files =
    { $count ->
        [one] Delete { $count } File
       *[other] Delete { $count } Files
    }
feeddelete-these-feeds-use-the-file = Studio does not delete this file. These feeds use it: { $feeds }

## feedfacts.js

feedfacts-this-feed-asks-other-platforms = This feed asks other platforms not to import it.
feedfacts-this-feed-has-a-lock = This feed has a lock tag that does not stop an import.
feedfacts-this-is-the-address-of = This is the address of this feed.
feedfacts-addresses-have-a-space =
    { $count ->
        [one] { $count } address has a space. Apps can fail on it.
       *[other] { $count } addresses have a space. Apps can fail on them.
    }
feedfacts-correct-the-addresses =
    { $count ->
        [one] Correct the Address
       *[other] Correct All { $count }
    }

## fieldlist.js

fieldlist-artist-on-music-index = Artist on Music Index
fieldlist-release-on-music-index = Release on Music Index
fieldlist-host-name-on-music-index = Host name on Music Index

## fileaddress.js

fileaddress-studio-moves-the-file-to = Studio moves the file to this address with the next write.
fileaddress-keep-it-there = Keep It There
fileaddress-no-file-at-this-address = No file at this address. Apps get an error.
fileaddress-move-the-file-to-the = Move the file to the new address?
fileaddress-was = Was: { $address }
fileaddress-move-the-file = Move the File
fileaddress-undo = Undo

## filedrop.js

filedrop-drop-one-account-file-only = Drop one account file only
filedrop-select-a-tar-account-file = Select a .tar account file

## hostcard.js

hostcard-mixed-each-release-stays-where = Mixed: each release stays where it is
hostcard-pass = Pass
hostcard-warning = Warning
hostcard-fail = Fail
hostcard-edit = Edit
hostcard-enter-the-key = Enter the Key
hostcard-accept-the-new-key = Accept the New Key
hostcard-each-check-passed = each check passed
hostcard-check-the-upload = Check the Upload
hostcard-move-all-releases = Move All Releases…
hostcard-upload-it-yourself = Upload It Yourself…
hostcard-check-the-connection = Check the Connection
hostcard-keep-this-file-host = Keep This File Host
hostcard-show-all-files = Show All Files…
hostcard-back-up-all-files = Back Up All Files…
hostcard-check-the-relays = Check the Relays
hostcard-show-in-folder = Show in Folder
hostcard-find-other-feeds = Find Other Feeds
hostcard-remove = Remove
hostcard-public-address-of-the-folder = Public address of the folder
hostcard-final-public-address = Final public address
hostcard-public-address = Public address
hostcard-a-feed-works-only-at = A feed works only at the address in it. Give the address where your files will be at the end. Studio writes no file to that address. You upload the files.
hostcard-add-the-final-public-address = Add the final public address to get your files for an upload.
hostcard-studio-does-not-have-the = Studio does not have the key of this host.
hostcard-rename = Rename…
hostcard-move-to-folder = Move to Folder…
hostcard-download = Download
hostcard-delete = Delete…
# $feeds counts the feeds, for example "2 releases and 1 artist".
hostcard-studio-can-now-write = Studio can now write { $feeds } through “{ $name }”.
hostcard-a-folder-for-each-artist = A folder for each artist · artist/release/
hostcard-one-folder-for-each-release = One folder for each release · release/
hostcard-all-files-in-one-folder = All files in one folder · /
# `$folder` is the media folder of the host.
hostcard-found-on-this-host =
    Found on this host · { $folder }/ · feed file { $place ->
        [inside] inside the release folder
       *[next] next to the release folder
    }
hostcard-pattern-artist-folder = artist/release/
hostcard-pattern-release-folder = release/
# The part of `hostcard-found-on-this-host` that shows the path pattern.
hostcard-pattern-found-on-this-host =
    { $folder }/ · feed file { $place ->
        [inside] inside the release folder
       *[next] next to the release folder
    }
hostcard-checks-need-a-fix =
    { $count ->
        [one] { $count } check needs a fix
       *[other] { $count } checks need a fix
    }
# $summary is `hostcard-each-check-passed` or `hostcard-checks-need-a-fix`.
hostcard-tested = Tested { $date }: { $summary }

## hostpicker.js

hostpicker-upload-it-yourself = Upload it yourself
hostpicker-try-it-here-temporary = Try it here (temporary)
hostpicker-nostr-site-nsite = Nostr site (nsite)
hostpicker-s3-or-cloudflare-r2 = S3 or Cloudflare R2
hostpicker-sftp-server = SFTP server
hostpicker-blossom-server = Blossom server
hostpicker-your-file-hosts = Your file hosts
hostpicker-add-a-new-one = Add a new one
hostpicker-file-host = File host
hostpicker-select-a-file-host = Select a file host

## hoststeps.js

hoststeps-private-key = Private key
hoststeps-password = Password
hoststeps-r2-bucket-setup = R2 bucket setup
hoststeps-public-buckets = Public buckets
hoststeps-r2-token-permissions = R2 token permissions
hoststeps-in-r2-object-storage-select = In **R2 object storage**, select **Create bucket**.
hoststeps-type-a-bucket-name-select = Type a bucket name. Select **Create bucket**.
hoststeps-open-the-bucket-in-settings = Open the bucket. In **Settings**, select **Add** in **Custom Domains**.
hoststeps-type-a-domain-from-the = Type a domain from the same Cloudflare account. Select **Continue**.
hoststeps-check-the-dns-record-select = Check the DNS record. Select **Connect Domain**. Wait for **Active**.
hoststeps-go-back-to-r2-object = Go back to **R2 object storage**. In **Account Details**, select **Manage** adjacent to **API Tokens**.
hoststeps-select-create-account-api-token = Select **Create Account API token**. In **Permissions**, select **Object Read & Write**.
hoststeps-select-apply-to-specific-buckets = Select **Apply to specific buckets only**. Select your bucket. Select **Create Account API token**.
hoststeps-copy-the-s3-endpoint-into = Copy the S3 endpoint into **Endpoint address**. Use the endpoint for your bucket’s jurisdiction.
hoststeps-type-auto-in-region-type = Type `auto` in **Region**. Type the bucket name in **Bucket**.
hoststeps-type-the-https-address-of = Type the HTTPS address of the connected domain in **Public address of the bucket (optional)**. If you use **Folder in the bucket**, add the folder to the end of the address.
hoststeps-copy-access-key-id-and = Copy **Access Key ID** and **Secret Access Key** into **Access key ID** and **Secret access key**.
hoststeps-create-a-bucket = Create a bucket
hoststeps-public-read-policy = Public read policy
hoststeps-public-object-addresses = Public object addresses
hoststeps-bucket-access-policies = Bucket access policies
hoststeps-create-an-iam-policy = Create an IAM policy
hoststeps-create-an-iam-user = Create an IAM user
hoststeps-create-an-access-key = Create an access key
hoststeps-regional-endpoints = Regional endpoints
hoststeps-in-the-amazon-s3-console = In the Amazon S3 console, select the AWS Region. Open **General purpose buckets**. Select **Create bucket**.
hoststeps-type-a-bucket-name-without = Type a **Bucket name** without periods. Keep **ACLs disabled** in **Object Ownership**. Select **Create bucket**.
hoststeps-open-permissions-for-the-bucket = Open **Permissions** for the bucket. In **Block public access (bucket settings)**, select **Edit**.
hoststeps-clear-block-all-public-access = Clear **Block all public access**. Select **Save changes**. Accept the change. If AWS refuses the policy of the next step, clear the same setting in **Block Public Access settings for this account**.
hoststeps-in-bucket-policy-select-edit = In **Bucket Policy**, select **Edit**. Grant public `s3:GetObject` on `arn:aws:s3:::BUCKET-NAME/*`. Select **Save changes**.
hoststeps-in-the-iam-console-open = In the IAM console, open **Policies**. Select **Create policy**. In **Policy editor**, select **JSON**.
hoststeps-grant-s3-listbucket-on-arn = Grant `s3:ListBucket` on `arn:aws:s3:::BUCKET-NAME`.
hoststeps-in-the-same-policy-grant = In the same policy, grant `s3:GetObject`, `s3:PutObject` and `s3:DeleteObject` on `arn:aws:s3:::BUCKET-NAME/*`.
hoststeps-select-next-type-a-policy = Select **Next**. Type a **Policy name**. Select **Create policy**.
hoststeps-in-users-select-create-user = In **Users**, select **Create user**. Type a **User name**. Keep console access off.
hoststeps-attach-the-new-policy-to = Attach the new policy to the user. Select **Create user**.
hoststeps-open-the-users-security-credentials = Open the user’s **Security credentials** tab. In **Access keys**, select **Create access key**.
hoststeps-select-other-select-next-select = Select **Other**. Select **Next**. Select **Create access key**.
hoststeps-type-https-s3-region-code = Type `https://s3.REGION-CODE.amazonaws.com` in **Endpoint address**. Replace `REGION-CODE` with the bucket’s Region code.
hoststeps-type-the-same-code-in = Type the same code in **Region**. Type the bucket name in **Bucket**.
hoststeps-type-https-bucket-name-s3 = Type `https://BUCKET-NAME.s3.REGION-CODE.amazonaws.com` in **Public address of the bucket (optional)**. Replace `BUCKET-NAME` and `REGION-CODE` with your values. If you use **Folder in the bucket**, add the folder to the end of the address.
hoststeps-copy-the-access-key-id = Copy the access key ID into **Access key ID**. Select **Show** to copy the key into **Secret access key**.
hoststeps-s3-conditional-writes = S3 conditional writes
hoststeps-use-a-provider-that-supports = Use a provider that supports `If-Match` and `If-None-Match` on `PutObject`. Make a bucket at that provider.
hoststeps-set-a-public-https-address = Set a public HTTPS address with read access to the files.
hoststeps-make-a-key-with-read = Make a key with read, write, list and delete permissions for this bucket only.
hoststeps-copy-the-s3-api-address = Copy the S3 API address into **Endpoint address**. Type the provider’s Region code in **Region**.
hoststeps-type-the-bucket-name-in = Type the bucket name in **Bucket**. In **Address style**, select the style that your provider specifies.
hoststeps-type-the-public-https-address = Type the public HTTPS address in **Public address of the bucket (optional)**. If you use **Folder in the bucket**, add the folder to the end of the address.
hoststeps-copy-the-two-key-values = Copy the two key values into **Access key ID** and **Secret access key**.
hoststeps-sftp-commands = SFTP commands
hoststeps-ssh-key-generation = SSH key generation
hoststeps-find-the-server-port-and = Find the server, port and user name in your provider’s SFTP settings. Type them in **Server**, **Port** and **User name**.
hoststeps-in-your-sftp-client-open = In your SFTP client, open the folder that the website publishes. Use `pwd` to show its path.
hoststeps-type-that-path-in-folder = Type that path in **Folder on the server**.
hoststeps-type-the-https-address-for = Type the HTTPS address for the same folder in **Public address of the folder (optional)**.
hoststeps-for-key-login-run-ssh = For key login, run `ssh-keygen -t ed25519 -f studio-sftp` in a terminal to make an SSH key pair.
hoststeps-add-studio-sftp-pub-to = Add `studio-sftp.pub` to your SFTP account’s authorized keys.
hoststeps-in-login-select-private-key = In **Login**, select **Private key**. Paste the contents of `studio-sftp` into **Private key**.
hoststeps-if-you-set-a-passphrase = If you set a passphrase, type it in **Passphrase of the key (optional)**.
hoststeps-browser-signer = Browser signer
hoststeps-remote-signer = Remote signer
hoststeps-nostr-relay-list = Nostr relay list
hoststeps-for-signer-login-open-your = For signer login, open your Nostr signer. In **Signing**, select **My signer**. Select **Use My Signer**.
hoststeps-approve-the-request-in-the = Approve the request in the browser extension. If Studio shows a QR code, scan it with your remote signer.
hoststeps-to-use-a-private-key = To use a private key, select **Key in the vault**. Paste the nsec into **Private key of the site**.
hoststeps-check-the-addresses-that-studio = Check the addresses that Studio fills in **Relays** and **Blossom servers**.
hoststeps-if-a-list-is-empty = If a list is empty, type relay addresses in **Relays** and upload server addresses in **Blossom servers**.
hoststeps-type-one-address-on-each = Type one address on each line. Relay addresses start with `wss://`.
hoststeps-if-you-have-no-release = If you have no release yet, type a name in **Site name**.
hoststeps-example-file-manager = Example file manager
hoststeps-open-your-sites-file-manager = Open your site’s file manager. Find the folder that the site publishes.
hoststeps-in-cpanel-open-file-manager = In cPanel, open **File Manager**. In **Settings**, use **Document Root for:** to find the folder for your domain.
hoststeps-open-a-file-from-that = Open a file from that folder in a browser. Copy its HTTPS address without the file name.
hoststeps-if-your-site-keeps-folder = If your site keeps folder and file names, paste that address into **Public address of the folder (recommended)**.
hoststeps-if-your-site-renames-files = If your site renames files, paste each public file address into Studio after you upload the file.
hoststeps-other-s3-provider = Other S3 provider
hoststeps-sftp-server = SFTP server
hoststeps-nsite-site = nsite site
hoststeps-upload-it-yourself = Upload it yourself

## inbox.js

inbox-waiting-for-the-owner = Waiting for the owner
inbox-from-feeds-you-do-not = From feeds you do not know
inbox-someone-you-do-not-know = Someone you do not know says that their feed and a feed of yours belong together.
inbox-check-each-fact-before-you = Check each fact before you accept.
inbox-from-feeds-you-know = From feeds you know
inbox-these-feeds-share-a-host = These feeds share a host, a person or a payee with you.
inbox-between-your-own-feeds = Between your own feeds
inbox-one-of-your-feeds-lists = One of your feeds lists another of your feeds, but the second feed does not link back.
inbox-accept-the-link = Accept the Link
inbox-send-again = Send Again
inbox-send-the-request = Send the Request
inbox-no-link-waits-for-your = No link waits for your side.
inbox-asked-by-on = Asked by { $way } on { $time }
inbox-confirmed-on = Confirmed on { $time }
inbox-accept-all = Accept All { $count }…
inbox-declined = Declined: { $count }
inbox-confirmed-count = Confirmed: { $count }
inbox-accept-links =
    { $count ->
        [one] Accept { $count } Link
       *[other] Accept { $count } Links
    }
inbox-review-in-feeds =
    { $count ->
        [one] Review in { $count } Feed
       *[other] Review in { $count } Feeds
    }
inbox-sent-on-you-can-send = Sent on { $sent }. You can send again on { $again }.

## inboxpage.js

inboxpage-ask-to-confirm = Ask to Confirm…
inboxpage-show-again = Show Again
inboxpage-decline = Decline
inboxpage-accept = Accept
inboxpage-open-their-feed = Open Their Feed
inboxpage-what-accept-and-decline-do = What Accept and Decline do
inboxpage-inbox = Inbox
inboxpage-refresh = Refresh
inboxpage-to-confirm = To confirm
inboxpage-studio-reads-the-inbox = Studio reads the Inbox…
inboxpage-waiting-for-the-other-side = Waiting for the other side
inboxpage-accept-changes-no-payment-and = Accept changes no payment and no split. Review shows each change before the write.
inboxpage-cancel = Cancel
inboxpage-close = Close
inboxpage-their-feed-already-written = Their feed · already written
inboxpage-your-feed-after-accept = Your feed · after Accept
inboxpage-way = Way
inboxpage-their-inbox-shows-this-link = Their Inbox shows this link through Music Index. Music Index does not name you.
inboxpage-the-request-text = the request text
inboxpage-sending = Sending…
inboxpage-open-an-email = Open an Email
inboxpage-open-the-website = Open the Website
inboxpage-studio-found-no-contact = Studio found no email and no website of the owner.
inboxpage-studio-read-it-at = Studio read it at { $time }.
inboxpage-last-read = Last read: { $time }
# The two words in <strong> are the texts of the buttons Accept and Decline.
inboxpage-accept-writes-the-link-back = <strong>Accept</strong> writes the link back after Review. <strong>Decline</strong> writes nothing. No payment changes.
inboxpage-roles-for = Roles for { $title }
inboxpage-review-title = Review: { $title }
inboxpage-ask-title-to-confirm = Ask { $title } to Confirm
inboxpage-from-sender = From { $page } ({ $sender })
inboxpage-to-receiver = To { $receiver }

## live.js

live-planned = Planned
live-live-now = Live now
live-ended = Ended
live-no-status = No status
live-go-live = Go Live
live-end-the-show = End the Show
live-made-the-show = Made the show
live-changed-the-show = Changed the show
live-deleted-the-show = Deleted the show
live-changed-the-status = Changed the status
live-went-live = Went live
live-ended-the-show = Ended the show
live-set-the-live-value = Set the live value
live-removed-the-live-value = Removed the live value
live-show-not-made = Show not made
live-show-not-changed = Show not changed
live-show-not-deleted = Show not deleted
live-status-not-changed = Status not changed
live-not-started = Not started
live-not-ended = Not ended
live-live-value-not-set = Live value not set
live-live-value-not-removed = Live value not removed
live-the-stream-was-not-live = the stream was not live
live-the-feed-had-a-draft = the feed had a draft with changes
live-the-temporary-area-expired = the temporary area expired
live-the-grant-had-ended = the grant had ended
live-studio-refused-the-live-value = Studio refused the live value
live-the-grant-vault-did-not = the grant vault did not open
live-live-show-not-recorded = Live show not recorded
live-change-not-made = Change not made
live-studio-refused-the-change = Studio refused the change
live-connected-apps-cannot-write-to = Connected apps cannot write to a file host with My signer, because no person is present to sign.
live-type-not-given = type not given
live-the-stream-is-not-live = The stream is not live.
live-socket-io-address = Socket.IO address
live-music-index-address = Music Index address
live-status-starts = { $status } · starts { $time }
# `$change` says what did not happen. `$cause` says why.
live-change-and-cause = { $change }: { $cause }
live-stream-checked = Live · { $type } · checked { $time }

## manualupload.js

manualupload-studio-could-not-read-this = Studio could not read this address.
manualupload-the-file-at-this-address-is = The file at this address is not the file that Studio saved. Upload the saved file again.
manualupload-review-the-feed = Review the Feed
manualupload-approve-the-changes = Approve the Changes
manualupload-the-draft-changed-after-review = The draft changed after Review. Review the feed again before the upload.
manualupload-each-file-is-on-the = Each file is on the file host. Studio put their addresses into the feed. Review the feed, then save it.
manualupload-check-each-file-row-before = Check each file row before you save the feed.
manualupload-paste-again = Paste Again
manualupload-use-the-new-address = Use the New Address
manualupload-points-to-the-new-address = ✓ Points to the new address
manualupload-old-file-at-this-address = Old file at this address
manualupload-uploaded = ✓ Uploaded
manualupload-not-at-its-address-yet = Not at its address yet
manualupload-loading = Loading…
manualupload-check-the-addresses = Check the Addresses
manualupload-check = Check
manualupload-show-the-folder = Show the Folder
manualupload-show-in-folder = Show in Folder
manualupload-download-as-zip = Download as .zip
manualupload-upload-the-folder-to-your = Upload the folder to your site.
manualupload-unzip-it-and-upload-the = Unzip it and upload the folder to your site.
manualupload-upload-the-files-to-your = Upload the files to your site, then paste their addresses.
manualupload-add-the-public-address-of = Add the public address of the folder to check your upload.
manualupload-this-address-matches-no-file =
    { $source ->
        [podcast] This address matches no file of this podcast
       *[release] This address matches no file of this release
    }
manualupload-upload-it-yourself = Upload it yourself · { $host }
manualupload-done-of-count = { $done } of { $count }
manualupload-upload-it-to = Upload it to { $host }, then paste its address:
manualupload-not-the-same-file = The file at this address is not the same file. { $host } can change a file.
manualupload-upload-to-the-planned-address = Upload the file to this planned address: { $address }
manualupload-before = Before: { $address }
manualupload-now = Now: { $address }
manualupload-replace-the-earlier-upload = If { $host } can replace the earlier upload, do that and paste its address.
manualupload-replace-the-file = If { $host } can replace the file, upload the new file to that address. Paste its address.
manualupload-upload-files-to =
    { $count ->
        [one] Upload { $count } file to { $host }
       *[other] Upload { $count } files to { $host }
    }
manualupload-save-files =
    { $count ->
        [one] Save { $count } File
       *[other] Save { $count } Files
    }

## media.js

media-this-file-uses-http = This file uses http. Studio cannot play it here.
media-studio-cannot-play-this-file = Studio cannot play this file.
media-starting = Starting…
media-your-browser-can-block-audio = Studio cannot play this file. Your browser can block audio from other sites.

## move.js

move-export-account = Export Account
move-export-collection = Export Collection
move-export-studio = Export Studio
move-does-not-open-on-a = Does not open on a different server
move-a-person-who-has-this = A person who has this file can read your feeds, drafts, versions and People list.
move-your-passwords-and-keys-stay = Your passwords and keys stay locked in your vault. Keep this file private.
move-your-vault-cannot-open-on = Your vault cannot open on a different server.
move-only-your-passkeys-open-it = Only your passkeys open it, and a passkey works only on this server. Make a recovery key first. Keep it in a safe place.
move-your-vault-cannot-open-in = Your vault cannot open in a different Studio.
move-make-a-recovery-key-first = Make a recovery key first. Keep it in a safe place.
move-open-this-collection-to-make = Open this collection to make its vault, then export it.
move-this-collection-has-no-vault = This collection has no vault yet. An archive needs a vault, so that the import can open it.
move-close = Close
move-make-the-vault-and-export = Make the Vault and Export
move-studio-shows-the-recovery-key = Studio shows the recovery key one time, then makes the file.
move-make-a-recovery-key = Make a Recovery Key
move-feeds-and-drafts = Feeds and drafts
move-people = People
move-vault = Vault
move-audio-and-images = Audio and images
move-no-audio-and-no-images = No audio and no images in the library
move-this-server-keeps-no-audio = This server keeps no audio and no images. Your file hosts keep them.
move-studio-makes-one-file-with = Studio makes one file with your feeds, drafts, versions, people, vault and connected apps.
move-the-export-changes-nothing-this = The export changes nothing. This account stays on this server until you delete it.
move-the-export-changes-nothing-your = The export changes nothing. Your data stays in this Studio.
move-the-download-started = The download started.
move-a-person-who-has-this-file = A person who has this file can read your feeds, drafts, versions and People list. Keep this file private.
move-this-account-came-from-a = This account came from a file.
move-exported = Exported
move-content = Content
move-use-the-passphrase = Use the Passphrase
move-use-the-recovery-key = Use the Recovery Key
move-use-a-signer-extension = Use a Signer Extension
move-use-amber-or-a-bunker = Use Amber or a Bunker
move-studio-makes-the-account-when = Studio makes the account when the vault opens.
move-studio-imports-the-file-when = Studio imports the file when the vault opens.
move-open-and-make-the-account = Open and Make the Account
move-open-and-import = Open and Import
move-the-file-is-not-an = The file is not an account file of Studio, or it has a format that this Studio does not know.
move-the-file-comes-from-a = The file comes from a newer Studio. Update this Studio, then try again.
move-the-file-has-an-entry = The file has an entry with an unsafe path. Studio refuses it.
move-the-file-has-a-link = The file has a link. An account file has none.
move-the-file-has-an-entry-that = The file has an entry that is not a file or a folder.
move-the-file-has-an-entry-that-an = The file has an entry that an account file does not have.
move-the-file-has-the-same = The file has the same entry two times.
move-the-file-has-no-manifest = The file has no manifest. It is not an account file of Studio.
move-the-manifest-of-the-file = The manifest of the file cannot be read.
move-the-file-is-not-complete = The file is not complete. Export the account again.
move-the-collection-in-the-file = The collection in the file cannot be read.
move-the-file-has-too-many = The file has too many entries.
move-the-file-is-larger-than = The file is larger than this Studio accepts.
move-studio-cannot-read-the-file = Studio cannot read the file. It is damaged or it is not a tar file.
move-the-vault-in-the-file = The vault in the file has only passkeys. Make a recovery key on the old server, and export again.
move-studio-cannot-use-this-file = Studio cannot use this file. Select a file that "Export Account" made.
move-this-server-has-an-account = This server has an account with this email address or this key. Sign in, or use a different server.
move-the-file-is-larger-than-the = The file is larger than the space of a new account on this server.
move-the-file-is-empty-select = The file is empty. Select the file that "Export Account" made.
move-too-many-imports-try-again = Too many imports. Try again later.
move-the-server-did-not-get = The server did not get the whole file. Select the file again.
move-give-an-email-address-for = Give an email address for the new account.
move-give-an-email-address = Give an email address.
move-this-signer-has-another-key = This signer has another key than the file.
move-the-vault-in-the-file-has = The vault in the file has no key for this signer.
move-this-collection-has-feeds-import = This collection has feeds. Import into a new collection or a new data folder.
move-the-library-folder-of-this = The library folder of this collection has files. Import into a new collection or a new data folder.
move-the-passphrase-or-the-key = The passphrase or the key does not open the vault of the file.
move-sign-up-needs-an-invite = Sign-up needs an invite code that nobody used.
move-select-the-file-that-export = Select the file that "Export Account" made on a different server, or that Studio desktop made.
move-select-the-file-that-export-account = Select the file that "Export Account" made on a server, or that "Export Studio" made on a different computer.
# The size of the audio and image files, for example "about 12 MB".
move-about-size = about { $size }
move-the-file-is-about = The file is about { $size }.
# The ways that open the vault, in the message `move-opens-with`.
move-your-passphrase = your passphrase
move-your-recovery-key = your recovery key
move-your-nostr-signer = your Nostr signer
# `$ways` is a list of the three messages above.
move-opens-with = Opens with { $ways }
move-include-the-audio-and-images = Include the audio and images
move-feed-count =
    { $count ->
        [one] { $count } feed
       *[other] { $count } feeds
    }
move-draft-count =
    { $count ->
        [one] { $count } draft
       *[other] { $count } drafts
    }
move-version-count =
    { $count ->
        [one] { $count } version
       *[other] { $count } versions
    }
move-person-count =
    { $count ->
        [one] { $count } person
       *[other] { $count } people
    }
move-studio-shows-this-key-one = Studio shows this key one time only. With it, you can open the vault on a different server or in a different Studio.
move-each-connected-app-must-use = Each connected app must use the address of this server: { $origin }.
move-add-a-passkey-for-this = Add a passkey for this server. Each connected app must use the address of this server: { $origin }.
move-sending = Sending… { $sent } of { $size }
move-checking-the-file = Checking the file…
move-account = Account
move-no-email-address = No email address
# The date of an export and the version of the Studio that made the file.
move-day-from-studio = { $day } from Studio { $version }
move-the-import-changes-no-feed = The import changes no feed and writes nothing to your file hosts.
move-import-the-file-of-export = Import the file of "Export Account" from a server, to keep your drafts, people and vault.

## movelink.js

movelink-the-new-addresses-come-back = The new addresses come back to an address that they visited, or go through more than 10 addresses.
movelink-that-address-does-not-give = That address does not give a correct feed, or Studio cannot read it.
movelink-music-index-has-a-different = Music Index has a different feed at that address.
movelink-the-feed-at-that-address = The feed at that address has a different podcast:guid, so it is a different feed.
movelink-the-feed-names-two-different = The feed names two different new addresses.
movelink-that-address-is-not-the = That address is not the address of this feed.
movelink-that-address-is-not-a = That address is not a public address, so apps cannot read it.
movelink-this-feed-says-that-it = This feed says that it moved to a new address, in the tag itunes:new-feed-url.
movelink-the-draft-changes-the-address = The draft changes the address that this feed gives for itself, in its self link.
movelink-you-selected-a-move-of = You selected a move of this feed to a new address.
movelink-an-app-or-an-index = An app or an index that follows the tag would lose your feed.
movelink-an-app-or-an-index-that = An app or an index that follows the self link would lose your feed.
movelink-after-a-move-apps-and = After a move, apps and indexes go to that address, so they would lose your feed.
movelink-to-continue-remove-the-tag = To continue, remove the tag, or put a feed at that address.
movelink-to-continue-use-the-public = To continue, use the public address of this feed.
movelink-to-continue-correct-the-public = To continue, correct the public address of the file host, or undo the move.
movelink-gives-a-feed-that-names = Gives a feed that names the next address.
movelink-already-in-this-list-this = Already in this list. This is a loop.
movelink-the-list-has-10-addresses = The list has 10 addresses already. Studio did not read this address.
movelink-does-not-give-an-rss = Does not give an RSS feed.
movelink-gives-the-status-404-or = Gives the status 404 or 410. The file is not there.
movelink-gives-a-status-that-is = Gives a status that is not a success.
movelink-studio-could-not-connect = Studio could not connect.
movelink-the-file-is-too-large = The file is too large.
movelink-this-is-not-an-http = This is not an http or https address.
movelink-this-is-not-a-public = This is not a public address.
movelink-music-index-has-a-different-feed = Music Index has a different feed at this address.
movelink-has-a-different-podcast-guid = Has a different podcast:guid, or none.
movelink-names-other-addresses-than-the = Names other addresses than the draft.
movelink-names-two-different-new-addresses = Names two different new addresses.
movelink-the-self-link-differs-from = The self link differs from the address of the feed. Studio did not read it.
movelink-nothing-changed-on-a-file = Nothing changed on a file host.
movelink-the-feed-stays-at-its = The feed stays at its address. The new file stays on the new file host, and the next write replaces it.
movelink-use-the-public-address = Use the Public Address
movelink-remove-the-tag = Remove the Tag
movelink-if-that-entry-is-out = If that entry is out of date, the operator of Music Index must correct it first.
movelink-studio-did-not-record-a = Studio did not record a write. A file that you uploaded stays on the file host.
movelink-studio-refuses-this-write = Studio refuses this write.
movelink-the-self-link-names-a = The self link names a different address.
movelink-the-self-link-is-where = The self link is where this feed says that it lives. The draft did not change it. An app that follows it can read the file at that address, not this feed.
movelink-studio-can-still-write-the = Studio can still write the feed. To correct the self link, use the public address.
movelink-the-pointer-file-at-the = The pointer file at the new address becomes the feed.
movelink-this-is-a-return-to = This is a return to an earlier address.
movelink-music-index-follows-this-return = Music Index follows this return at once. Each return in one day makes the wait for the next return longer.
movelink-music-index-can-wait-before = Music Index can wait before it follows a return, and the wait grows with each return. After the wait, send the podping again.
movelink-music-index-waits-until = Music Index waits until { $time } before it follows this return. Studio sends the podping after that time.
movelink-music-index-waits-until-too-far = Music Index waits until { $time } before it follows this return. Studio sends the podping after that time. Send the podping again after that time.
movelink-a-link-of-the-draft = A link of the draft is not correct.
movelink-studio-cannot-use-this-address = Studio cannot use this address.

## movepages.js

movepages-untitled-page = Untitled page
movepages-sign = Sign
movepages-search-for-a-label = Search for a label
movepages-releases-on-the-new-label = Releases on the new label
movepages-select-a-label = Select a label.
movepages-change-label = Change Label
movepages-go-independent = Go Independent
movepages-releases-with-no-label-after = Releases with no label after the change
movepages-change-publisher = Change Publisher
movepages-search-for-a-publisher = Search for a publisher
movepages-releases-that-change-publisher = Releases that change publisher
movepages-select-a-publisher = Select a publisher.
movepages-change-publisher-2 = Change publisher…
movepages-choose-a-publisher = Choose a publisher…
movepages-change-label-2 = Change label…
movepages-go-independent-2 = Go independent…
movepages-sign-to-a-label = Sign to a label…
movepages-open = Open
movepages-retire-or-remove = Retire or Remove…
movepages-versions = Versions
movepages-refreshing = Refreshing…
movepages-refresh = Refresh
movepages-sections = Sections
movepages-tracks-and-sections = Tracks and Sections
movepages-copy-the-feed-address = Copy the Feed Address
movepages-self-published = Self-published
movepages-new = New
movepages-labels = Labels
movepages-publishers = Publishers
movepages-untitled-release = Untitled release
movepages-nothing-changes-select-a-different = Nothing changes. Select a different one or a release.
movepages-no-role = No role
movepages-publish = Publish
movepages-follow-the-label-again = Follow the Label Again
movepages-follow-the-artist-page-again = Follow the Artist Page Again
movepages-select-an-artist-page = Select an artist page
movepages-independent-no-label = Independent (no label)
movepages-for-two-artists-write-both = For two artists, write both names in Release alias.
movepages-you-selected-the-publisher = You selected the publisher.
movepages-untitled-feed = Untitled feed
movepages-what-changes = What changes
movepages-feeds-that-studio-writes = Feeds that Studio writes
movepages-which-label-releases = Which label releases { $name }?
movepages-make-independent = Make { $name } independent
movepages-who-publishes = Who publishes { $name }?
movepages-published-by = Published by { $title }
movepages-count-pages =
    { $count ->
        [one] { $count } page
       *[other] { $count } pages
    }
movepages-plus-make-a-new-page = + Make a new { role-noun } page
movepages-plus-make-a-new-page-named = + Make a new { role-noun } page "{ $name }"
# The place of a page when no page is above it.
movepages-place-self-published = self-published
movepages-place-none = none
# The names of the pages above, now and after a change.
movepages-place-change =
    { $part ->
        [artist] Artist
        [label] Label
       *[publisher] Publisher
    }: { $now } → { $after }
movepages-after-place-change =
    After: { $part ->
        [artist] Artist
        [label] Label
       *[publisher] Publisher
    }: { $now } → { $after }
movepages-changes-releases =
    { $count ->
        [one] Changes { $count } release.
       *[other] Changes { $count } releases.
    }
movepages-pages-keep =
    { $count ->
        [one] { $names } keeps its { role-noun }.
       *[other] { $names } keep their { role-noun }.
    }
movepages-sign-an-artist-to = Sign an artist to { $title }
movepages-publish-an-artist-on = Publish an artist on { $title }
movepages-publish-a-label-on = Publish a label on { $title }
movepages-a-page-with-no-role-gets = A page with no role gets the role { role-word }.
movepages-all-releases-then-come-out-on = All releases of the selected { role-nouns } then come out on { $title }.
movepages-all-releases-are-then-published-by = All releases of the selected { role-nouns } are then published by { $title }.
movepages-for-some-releases-use-change-label = For only some releases, use Change label… in the ⋯ menu of the { role-noun }.
movepages-for-some-releases-use-change-publisher = For only some releases, use Change publisher… in the ⋯ menu of the { role-noun }.
movepages-new-page-choice = New { role-word } Page…
movepages-also-linked-in-the-file = Also linked in the file: { $names }.
movepages-apps-show-as-the-artist = Apps show “{ $name }” as the artist. The release stays on the artist page above.
movepages-changes-not-written =
    { $count ->
        [one] { $count } change not written
       *[other] { $count } changes not written
    }
movepages-releases-of =
    { $count ->
        [one] { $count } release of { $title }
       *[other] { $count } releases of { $title }
    }

## nostrkey.js

nostrkey-not-set = Not set
nostrkey-in-your-feeds = In your feeds
nostrkey-nostr-search = Nostr search
nostrkey-in-music-index-feeds =
    { $count ->
        [one] In { $count } Music Index feed
       *[other] In { $count } Music Index feeds
    }

## op3.js

op3-tracks-use-op3 =
    { $kind ->
        [episode] { $prefixed } of { $tracks } episodes use OP3
       *[track] { $prefixed } of { $tracks } tracks use OP3
    }

## order.js

order-move-to-the-top = Move to the Top
order-move-up = Move Up
order-move-down = Move Down
order-move-to-the-bottom = Move to the Bottom
order-replace-the-audio-file = Replace the Audio File…

## outsidecheck.js

outsidecheck-not-saved = Not saved
outsidecheck-moved-to-a-new-address = Moved to a new address
outsidecheck-public-feed-is-newer = Public feed is newer
outsidecheck-public-feed-is-older = Public feed is older
outsidecheck-public-feed-differs = Public feed differs
outsidecheck-a-different-studio-moved-this = A different Studio moved this feed.
outsidecheck-new-address = New address
outsidecheck-the-old-address-has-a = The old address has a pointer file.
outsidecheck-written-by-an-unknown-app = Written by an unknown app
outsidecheck-a-connected-file-host-gives = A connected file host gives the address of this feed. Use it to edit the feed here.
outsidecheck-use-this-file-host = Use This File Host
outsidecheck-this-studio-is-not-connected = This Studio is not connected to the file host of this address. Connect it to edit the feed here.
outsidecheck-connect-a-file-host = Connect a File Host…
outsidecheck-music-index-reads-this-feed = Music Index reads this feed from a different address.
outsidecheck-a-different-collection-or-a = A different collection or a different tool can hold this feed.
outsidecheck-open-on-musicindex-org = Open on musicindex.org
outsidecheck-not-in-the-index-yet = Not in the index yet
outsidecheck-waiting = Waiting
outsidecheck-sent = Sent
outsidecheck-send-the-podping-again = Send the Podping Again
outsidecheck-failed = Failed
outsidecheck-not-sent = Not sent
outsidecheck-send-the-podping = Send the Podping
outsidecheck-dismiss = Dismiss
outsidecheck-untitled-feed = Untitled feed
outsidecheck-changes-not-written = Changes not written
outsidecheck-checking = Checking
outsidecheck-not-checked = Not checked
outsidecheck-address-difference =
    { $cause ->
        [different_files] The two addresses give different files. Open the release and examine its address.
        [read_failed] Studio could not read { $address }. Open the release and examine its address.
       *[other] Open the release and examine its address.
    }
outsidecheck-check-for-outside-changes = Check for outside changes
outsidecheck-when-a-page-opens-studio = When a page opens, Studio reads the public address of the feed, and a feed page also asks Music Index. The file hosts and Music Index can see these requests. Studio writes nothing because of this check.
outsidecheck-no-date = no date
outsidecheck-the-public-feed-is =
    { $direction ->
        [newer] The public feed is newer than the copy in Studio.
        [older] The public feed is older than the copy in Studio.
       *[differs] The public feed is different from the copy in Studio.
    }
outsidecheck-you-have-edits = You have edits that are not written.
outsidecheck-public-and-studio-dates = Public feed: { $public }. Copy in Studio: { $studio }.
# `$writer` is the name of the app that wrote the feed.
outsidecheck-written-by =
    { $dated ->
        [yes] Written by { $writer } on { $date }
       *[no] Written by { $writer }
    }
# `$writer` and `$current` are version numbers of Studio.
outsidecheck-a-newer-studio-wrote-this = A newer Studio wrote this feed ({ $writer }). This Studio is { $current }. A write from here can use older rules.
outsidecheck-count-releases =
    { $count ->
        [one] { $count } release
       *[other] { $count } releases
    }
outsidecheck-count-playlists =
    { $count ->
        [one] { $count } playlist
       *[other] { $count } playlists
    }
outsidecheck-count-podcasts =
    { $count ->
        [one] { $count } podcast
       *[other] { $count } podcasts
    }
outsidecheck-count-person-feeds =
    { $count ->
        [one] { $count } person feed
       *[other] { $count } person feeds
    }
outsidecheck-count-pages =
    { $count ->
        [one] { $count } page
       *[other] { $count } pages
    }
# `$feeds` is a list of counts, such as "2 releases and 1 page".
outsidecheck-changed-outside-studio-and-here = { $feeds } changed outside Studio and here. Select the values to keep.
outsidecheck-you-moved-this-feed-at = You moved this feed at { $time }. Music Index reads the new address after it gets the podping.
outsidecheck-studio-asks-music-index-if = Studio asks Music Index if it has your write of { $time }. This can take a few seconds.
outsidecheck-music-index-has-your-write = Music Index has your write of { $time }.
outsidecheck-music-index-has-not-read = Music Index has not read your write of { $time } yet.
outsidecheck-check-again = Check Again
outsidecheck-you-wrote-this-feed-at = You wrote this feed at { $time }. Music Index reads it after it gets the podping.

## pages.js

pages-this-release = This release
pages-artist-and-label = Artist and label
pages-links-to-other-pages = Links to other pages
pages-this-track =
    { $kind ->
        [episode] This episode
       *[track] This track
    }
pages-files = Files
pages-general = General
pages-apps = Apps
pages-data = Data
pages-track =
    { $kind ->
        [episode] Episode
       *[track] Track
    }
pages-credits = Credits
pages-lyrics =
    { $kind ->
        [episode] Transcript
       *[track] Lyrics
    }
pages-payments = Payments
pages-more = More
pages-profile = Profile
pages-payment = Payment
pages-settings = Settings
pages-account = Account

## people.js

people-from-people = From People
people-feeds-count =
    { $count ->
        [one] { $count } feed
       *[other] { $count } feeds
    }
people-no-people-yet = No people yet. Check a suggestion above, or add a person.
people-the-operator-can-read = The operator of this server can read the people that you keep.
people-feed-number = Feed { $id }
people-address-of-type =
    { $type ->
        [lnaddress] LNURL address { $address }
       *[node] Node address { $address }
    }
people-pays-address =
    { $type ->
        [lnaddress] Pays LNURL address { $address }
       *[node] Pays Node address { $address }
    }
people-credit-in-feeds =
    { $count ->
        [one] Credit in { $count } feed
       *[other] Credit in { $count } feeds
    }
people-payee-in-feeds =
    { $count ->
        [one] Payee in { $count } feed
       *[other] Payee in { $count } feeds
    }
people-an-artist-or-label-page = An artist or label page is a feed of releases. A person feed is the feed of one person, with links to each feed that credits that person. A person with an artist page needs no person feed: credits can point to the page.
people-your-releases-credit = Your releases credit { $name } by name only. A person feed lists each release that credits this person, so apps can show these credits as confirmed and open one page for the person.
people-written-at = written { $date }
people-lists-releases =
    { $count ->
        [one] lists { $count } release
       *[other] lists { $count } releases
    }
people-lists-releases-and-pages =
    { $count ->
        [one] lists { $count } release and { $pages }
       *[other] lists { $count } releases and { $pages }
    }
people-name-person-feed = { $name } · person feed
people-on-host = On { $host }
people-each-person-keeps-one-feed = Each person keeps one person feed. Do not make a second feed for a person who has one.
people-music-index-did-not-answer = Music Index did not answer. Studio could not look for a person feed that exists.
people-music-index-has-a-feed = Music Index already has a person feed for this key or website: { $name } on { $host }.
people-link-this-feed-of = Link This Feed: { $name } on { $host }
people-credits-it-lists = Credits it lists · { $count }
people-tips-go-to = Tips go to { $address }
people-account-value = account { $account }
people-studio-cannot-read-releases =
    { $count ->
        [one] Studio cannot read a copy of this release: { $titles }. To list it, open it and then make the person feed.
       *[other] Studio cannot read a copy of these releases: { $titles }. To list them, open each one and then make the person feed.
    }
people-wallets-count =
    { $count ->
        [one] { $count } wallet
       *[other] { $count } wallets
    }
people-no-page-has-the-name = No page has the name "{ $name }".
people-other-pages-in-your-collection = Other pages in your collection ({ $count })
people-credits-count =
    { $count ->
        [one] { $count } credit
       *[other] { $count } credits
    }
people-credited-as-roles = Credited as { $roles }
people-credited = Credited
people-review-in-feeds =
    { $count ->
        [one] Review in { $count } Feed
       *[other] Review in { $count } Feeds
    }
people-releases-count =
    { $count ->
        [one] { $count } release
       *[other] { $count } releases
    }
people-releases-get-part =
    { $part ->
        [payee] { $count } get the payee
        [credit] { $count } get the credit
       *[support_link] { $count } get the support link
    }
# `$parts` is the count of the selected parts.
people-releases-have-already =
    { $parts ->
        [1] { $count } have it already
        [2] { $count } have both already
       *[other] { $count } have all already
    }
people-move-to-target = Move { $moved } to { $target }
people-move-pages-to-target = Move { $count } { role-nouns } to { $target }
people-feeds-to-write =
    { $count ->
        [one] { $count } feed to write
       *[other] { $count } feeds to write
    }
people-from-name-to-name = { $from } to { $to }
people-no-nostr-profile-found = No Nostr profile found
people-nip-05-checked = NIP-05 checked
people-the-profile-name-is-not = The profile name is not "{ $name }". Check this key.
people-profile-address-of-name = From the Nostr profile { $name } ({ $short }) · keysend checked
people-profile-address-of-key = From the Nostr profile { $short } · keysend checked
people-credited-as-quoted = Credited as "{ $name }"
people-the-name-in-that-feed = the name in that feed is "{ $name }"
people-feeds-pay-this =
    { $count ->
        [one] { $count } feed pays this
       *[other] { $count } feeds pay this
    }
people-lnurl-address = LNURL address
people-provider-node = { $provider } node
people-this-node-is-closed = This node is no longer available. Payments to it do not arrive. The artist needs a new wallet to get payments.
people-this-provider-node-is-closed = This { $provider } node is no longer available. Payments to it do not arrive. The artist needs a new wallet to get payments.
people-fee = fee
# The label of an address line, then the address.
people-label-and-address = { $label } { $address }
people-add-a-recipient-uses-default = "Add a Recipient" uses the default address of this person.
people-credits-with-no-key =
    { $count ->
        [one] { $count } credit with a name of this person has no key
       *[other] { $count } credits with a name of this person have no key
    }
people-credited-as-name = Credited as { $name }
people-names-count =
    { $count ->
        [one] { $count } name
       *[other] { $count } names
    }
people-how-studio-recognizes-with-brackets = How Studio recognizes this person in your feeds. A credit with one of these names, or with a Nostr key of the tab Profile, counts as this person. This changes no feed. Brackets mark the usual role.
people-feeds-need-a-correction =
    { $count ->
        [one] { $count } feed needs a correction
       *[other] { $count } feeds need a correction
    }
# The type of a feed at the start of a line.
people-kind-title =
    { $kind ->
        [playlist] Playlist
        [podcast] Podcast
        [person] Person feed
        [artist] Artist page
        [label] Label page
       *[release] Release
    }
# `$where` says if the places are the feed, its tracks or the two.
people-paid-on =
    { $where ->
        [channel] Paid on the { people-release-word }
        [both] Paid on the { people-release-word } and { people-item-places }
       *[tracks] Paid on { people-item-places }
    }
# `$where` says if the places are the feed, its tracks or the two.
people-credited-as-on =
    { $where ->
        [channel] Credited as { $roles } on the { people-release-word }
        [both] Credited as { $roles } on the { people-release-word } and { people-item-places }
       *[tracks] Credited as { $roles } on { people-item-places }
    }
people-item-places =
    { $kind ->
        [podcast] { $count ->
            [one] { $count } episode or live show
           *[other] { $count } episodes or live shows
        }
       *[release] { $count ->
            [one] { $count } track
           *[other] { $count } tracks
        }
    }
people-percent-split = { $percent } split
people-write-the-key-in-credits =
    { $count ->
        [one] Write the Key in { $count } Credit…
       *[other] Write the Key in { $count } Credits…
    }
people-remove-from-name = Remove from { $name }
people-feeds-selected = Feeds · { $selected } of { $total } selected
people-studio-adds-to-each-release = Studio adds { $name } to each release of the artist or label that you select.
people-each-address-changes = Each address of { $name } in the selected feeds changes to this address. The names and the splits do not change.
people-studio-changes-the-person = Studio changes the person and the selected names. You see each feed in the review before Studio writes it.
people-studio-removes-from-feeds = Studio removes { $name } from the selected feeds. Studio changes the splits of the other recipients, and their total does not change.
people-making-the-changes = Making the Changes…
people-address = Address
people-this-wallet-also-holds =
    { $count ->
        [one] This wallet also holds { $addresses }. A saved change replaces the wallet and removes that address from this person. This changes no feed.
       *[other] This wallet also holds { $addresses }. A saved change replaces the wallet and removes those addresses from this person. This changes no feed.
    }
people-changes-not-saved =
    { $count ->
        [one] { $count } change not saved
       *[other] { $count } changes not saved
    }
people-has-no-https = { $address } has no https://. Studio cannot save it.
people-studio-could-not-save-see =
    { $kind ->
        [picture] Studio could not save. See Pictures.
       *[website] Studio could not save. See Websites.
    }
people-from-the-profile-of = From the Nostr profile of { $name }
people-from-title-on-host = From "{ $title }" on { $host }
people-from-title = From "{ $title }"
people-leave-the-name = the name
people-leave-the-nickname = the nickname
people-leave-the-usual-role = the usual role
people-leave-the-picture-address = the picture address
people-leave-the-information-address = the information address
people-leave-a-picture = a picture
people-leave-a-website = a website
people-leave-the-default-address = the default address
people-leave-the-artists-and-labels = the artists and labels
people-leave-a-wallet = a wallet
people-leave-a-nostr-key = a Nostr key
people-has-changes-not-saved =
    { $count ->
        [one] { $name } has { $count } change that is not saved: { $names }.
       *[other] { $name } has { $count } changes that are not saved: { $names }.
    }
people-find-a-page-for = Find a Page for { $name }
people-add-the-details-to-your-page = Add the details of this person to your artist or label page. After Save, you can add a credit to each new feed. A read-only link shows the changes of a page on Music Index here. The links stay in Studio.
people-read-only = Read only
people-music-index-does-not-know = Music Index does not know this page now
people-new-picture-from = New picture from "{ $title }"
people-new-picture-from-on-host = New picture from "{ $title }" on { $host }
people-new-website-from = New website from "{ $title }"
people-new-website-from-on-host = New website from "{ $title }" on { $host }
people-add-value = Add { $value }
people-new-nostr-key-on = New Nostr key on "{ $title }"
people-new-wallet-on = New wallet on "{ $title }"
people-other-recipient-on = Other recipient on "{ $title }"
people-other-recipients-on =
    { $count ->
        [one] { $count } other recipient on { $title }
       *[other] { $count } other recipients on { $title }
    }
people-position-of-total = { $position } of { $total }.
people-make-default = Make Default
people-edit = Edit
people-copy = Copy
people-change = Change…
people-add-to-people = Add to People
people-the-same-nostr-key-is = The same Nostr key is in the credits
people-the-same-name-is-in = The same name is in the credits and in the value blocks
people-the-same-wallet-is-in = The same wallet is in the value blocks
people-no-payment-address-found = No payment address found
people-no-person-feed = No person feed
people-make-a-person-feed = Make a Person Feed…
people-untitled-page = Untitled page
people-not-written-yet = not written yet
people-open-the-feed = Open the Feed
people-versions = Versions
people-untitled-feed = Untitled feed
people-link-this-feed = Link This Feed
people-make-a-new-feed-anyway = Make a New Feed Anyway
people-profile-from-people = Profile from People
people-the-name-of-the-feed = The name of the feed
people-default-picture = Default picture
people-default-website = Default website
people-website = Website
people-nostr-key = Nostr key
people-member-of = Member of
people-payment = Payment
people-node-address-2 = Node address
people-its-credit-points-to-a = Its credit points to a different feed
people-review = Review
people-no-payment-address = No payment address
people-add-the-person = Add the Person
people-pages-with-this-name = Pages with this name
people-changes-in-the-catalog = Changes in the Catalog
people-change-the-public-address = Change the Public Address
people-move-all-releases = Move All Releases
people-change-address = Change address
people-rename = Rename
people-remove = Remove
people-add-to-all-releases = Add to All Releases
people-use-the-lnurl-address = Use the LNURL address
people-use-this-address = Use This Address
people-add-to-the-credits = Add to the Credits
people-link-a-person-feed = Link a Person Feed
people-make-a-person-feed-2 = Make a Person Feed
people-add-to-the-person-feed = Add to the Person Feed
people-correct-the-feeds = Correct the Feeds
people-change-2 = Change
people-a-person = A person
people-a-wallet = A wallet
people-in-a-credit-of-the = In a credit of the feeds
people-can-use = Can use
people-no-feed-yet = No feed yet
people-used-in = Used in
people-roles = Roles
people-no-credit-yet = No credit yet
people-how-studio-recognizes-this-person = How Studio recognizes this person in your feeds. A credit with one of these names, or with a Nostr key of the tab Profile, counts as this person. This changes no feed.
people-not-used = Not used
people-found-in-a-lookup-of = Found in a lookup of an LNURL address
people-found-in-a-nostr-profile = Found in a Nostr profile
people-check-your-feeds = Check your feeds
people-each-feed-is-correct = Each feed is correct
people-in-this-feed = In this feed
people-untitled-track = Untitled track
people-paid = Paid
people-no-nostr-key = no Nostr key
people-remove-from-feeds = Remove from Feeds
people-add-a-wallet = Add a Wallet
people-add-the-wallet = Add the Wallet
people-edit-a-wallet = Edit a Wallet
people-save-the-wallet = Save the Wallet
people-type = Type
people-custom-key-optional = Custom key (optional)
people-some-nodes-need-a-custom = Some nodes need a custom key and an account to find the wallet.
people-account-optional = Account (optional)
people-add-a-credit-name = Add a Credit Name
people-add-the-credit-name = Add the Credit Name
people-edit-a-credit-name = Edit a Credit Name
people-save-the-credit-name = Save the Credit Name
people-add-a-support-link = Add a Support Link
people-add-the-link = Add the Link
people-edit-a-support-link = Edit a Support Link
people-save-the-link = Save the Link
people-label = Label
people-this-changes-the-credits-that = This changes the credits that Studio counts as this person. It changes no feed.
people-this-changes-no-feed = This changes no feed.
people-no-changes = No changes
people-an-address-is-not-correct = An address is not correct. It must start with https:// and have no space.
people-websites = Websites
people-this-address-is-already-in = This address is already in the list.
people-added-in-studio = Added in Studio
people-find-another-page = Find Another Page
people-not-saved-yet = Not saved yet
people-in-the-credits-of-this = In the credits of this feed
people-only-in-studio = Only in Studio
people-host-not-known = Host not known
people-add = Add
people-picture = Picture
people-wallet = Wallet
people-the-feed-is-public-the = The feed is public. The name, the picture, the information address and the Nostr key go in it.
people-the-feed-is-public-the-name = The feed is public. The name, the picture and the information address go in it.
people-suggestions-for-the-picture = Suggestions for the picture
people-suggestions-for-the-information-address = Suggestions for the information address
people-no-nostr-key-in-the = No Nostr key in the credit
people-no-role-in-the-credit = No role in the credit
people-the-same-wallet-as-your = the same wallet as your default address
people-not-your-default-address = not your default address
people-channel = Channel
people-untitled-item = Untitled item
people-none = None
people-credit = Credit
people-information-address = information address
people-credit-no-role = Credit · No role
people-payment-not-the-default-address = Payment · not the default address
people-payments = Payments
people-put-their-nostr-key-into = Put their Nostr key into each credit
people-payment-address = Payment address
people-pay-their-default-address-in = Pay their default address in each payment
people-put-their-picture-into-each = Put their picture into each credit
people-put-their-website-into-each = Put their website into each credit
people-role = Role
people-give-their-usual-role-to = Give their usual role to each credit with no role
people-put-their-nostr-key = put their Nostr key
people-pay-their-default-address = pay their default address
people-put-their-picture = put their picture
people-put-their-website = put their website
people-give-their-usual-role = give their usual role
people-recipient = Recipient
people-the-feed = The feed
people-the-artist-of-this-feed = The artist of this feed
people-this-artist-or-label-feed = This artist or label feed
people-no-role = No role
people-name = Name
people-group = Group
people-picture-address = Picture address
people-from-the-nostr-profile-2 = From the Nostr profile:
people-add-recipients = Add Recipients
people-recipients-of-this-track = Recipients of this track
people-new = New
people-credits = Credits
people-payment-addresses = Payment addresses
people-a-new-person = A new person
people-add-the-items = Add the Items
people-make-the-person = Make the Person
people-the-name-is-the-name = The name is the name of this person
people-the-name-is-a-credit = The name is a credit name of this person
people-the-nostr-key-is-a = The Nostr key is a key of this person
people-the-wallet-is-a-wallet = The wallet is a wallet of this person
people-add-anyway = Add Anyway
people-credit-name-2 = Credit name
people-support-link = Support link
people-confirmed = Confirmed
people-the-feed-and-its-releases = The feed and its releases name each other and give the role.
people-two-way-links = Two-way links
people-the-feed-and-its-releases-name = The feed and its releases name each other. The role comes from the release, or they give no role.
people-claims = Claims
people-no-release-names-this-feed = No release names this feed back. Only the name matches.
people-feed-two-way-links-no = Feed · two-way links, no role
people-checked-with-keysend = Checked with keysend
people-no-keysend-data = No keysend data
people-the-keysend-check-failed = The keysend check failed
people-the-title-of-the-page = The title of the page
people-information-address-2 = Information address
people-the-link-of-the-feed = The link of the feed
people-link = Link
people-fill = Fill
people-add-to-the-credits-of = Add { $name } to the Credits of { $feed }?
people-remove-from-the-credits-of = Remove { $name } from the Credits of { $feed }?
people-is-part-of-in-studio = { $name } is part of { $feed } in Studio. The credits of the feed can also show it, so that apps and musicindex.org can find { $name }.
people-the-feed-then-does-not = The feed then does not name { $name }. Studio shows the review first.
people-the-people-that-are-part =
    The people that are part of this { $role ->
        [feed] feed
       *[other] { role-noun }
    }. A person that is not in the credits is only in Studio.
people-other-pictures-in-your-feeds =
    { $count ->
        [one] { $count } other picture in your feeds and profiles
       *[other] { $count } other pictures in your feeds and profiles
    }
people-other-websites-in-your-feeds =
    { $count ->
        [one] { $count } other website in your feeds and profiles
       *[other] { $count } other websites in your feeds and profiles
    }
# `$place` is `later` for a source after the first source of the line.
people-from-the-nostr-profile =
    { $place ->
        [later] from the Nostr profile { $profile }
       *[first] From the Nostr profile { $profile }
    }
people-in-the-credit-of-feeds =
    { $place ->
        [later]
            { $count ->
                [one] in the credit of 1 feed: { $names }
               *[other] in the credits of { $count } feeds: { $names }
            }
       *[first]
            { $count ->
                [one] In the credit of 1 feed: { $names }
               *[other] In the credits of { $count } feeds: { $names }
            }
    }
# The picture or the website of a feed of the person.
people-the-value-of-the-member-feed =
    { $place ->
        [later]
            { $field ->
                [img] the image
               *[href] the link
            }
       *[first]
            { $field ->
                [img] The image
               *[href] The link
            }
    } of the { $role ->
        [feed] feed
       *[other] { role-noun } feed
    } { $title }
people-needs-a-correction = Needs a correction
people-not-your-default-address-2 = Not your default address
people-correct = Correct
people-studio-compares-each-feed-with = Studio compares each feed with { $name }: the Nostr key and the picture of each credit, and the address of each payment.
people-nostr-key-of-not-the = Nostr key of { $who } · not the key of { $name }
people-the-value-in-the-credit-differs =
    { $part ->
        [address] The information address in the credit differs from { $name }
        [both] The picture and the information address in the credit differ from { $name }
       *[picture] The picture in the credit differs from { $name }
    }
people-pays-the-address = Pays { $address }
people-pays-not-a-wallet-of = Pays { $address } · not a wallet of { $name }
# The word of a feed in a sentence.
people-release-word =
    { $kind ->
        [playlist] playlist
        [podcast] podcast
        [person] person feed
        [label] label page
        [artist] artist page
       *[release] release
    }
people-the-release-kind =
    the { $kind ->
        [playlist] playlist
        [podcast] podcast
        [person] person feed
        [label] label page
        [artist] artist page
       *[release] release
    }
people-in-the-release-kind =
    In the { $kind ->
        [playlist] playlist
        [podcast] podcast
        [person] person feed
        [label] label page
        [artist] artist page
       *[release] release
    }
people-open-the =
    Open the { $kind ->
        [playlist] Playlist
        [podcast] Podcast
        [person] Person Feed
        [label] Label Page
        [artist] Artist Page
       *[release] Release
    }
people-use-s-values = Use { $name }'s Values
people-the-items-that-differ =
    { $parts ->
        [credits]
            { $credits ->
                [one] { $credits } credit differs
               *[other] { $credits } credits differ
            }
        [payments]
            { $payments ->
                [one] { $payments } payment differs
               *[other] { $payments } payments differ
            }
       *[both]
            { $credits ->
                [one] { $credits } credit
               *[other] { $credits } credits
            } and { $payments ->
                [one] { $payments } payment
               *[other] { $payments } payments
            } differ
    }
people-two-places-and-more = { $first }, { $second } and { $count } more
people-track-number-and-title = track { $number } "{ $title }"
people-title-in-quotes = "{ $title }"
people-picture-part = picture
people-payment-not-a-wallet-of = Payment · not a wallet of { $name }
people-pay-a-different-address-of = Pay a different address of this person in your feeds.
people-change-the-name-of-this = Change the name of this person in the payments and the credits.
people-add-this-person-to-each = Add this person to each release of an artist or label.
people-remove-this-person-from-the = Remove this person from the payments or the credits of your feeds.
people-each-operation-shows-the-feeds = Each operation shows the feeds and a review before Studio writes.
# The person of a change line. `$who` is the name, when the person has one.
people-change-who =
    { $named ->
        [yes] { $who }
       *[no] the person
    }
people-change-feed-count =
    { $count ->
        [one] { $count } feed
       *[other] { $count } feeds
    }
people-use-the-address-for = Use { $label } { $address } for { people-change-who }
people-use-with-account-for = Use { $label } { $address } with account { $account } for { people-change-who }
people-rename-in-feeds =
    { $same ->
        [yes] Rename to { $name }
       *[no] Rename { people-change-who } to { $name }
    } in { people-change-feed-count }{ $parts ->
        [payment] { " " }(payment name)
        [credit] { " " }(credit name)
        [both] { " " }(payment name and credit name)
       *[none] { "" }
    }
people-a-payee-with = a payee with { $percent }
people-a-credit = a credit
people-a-support-link = a support link
people-a-payee = a payee
# `$parts` is a list such as "a payee and a credit".
people-add-as-in = Add { people-change-who } as { $parts } in { people-change-feed-count }
people-add-as-a-credit-in = Add { people-change-who } as a credit in { people-change-feed-count }
people-link-the-credits-of-to = Link the credits of { people-change-who } to the person feed and review { people-change-feed-count }.
people-make-the-person-feed-of = Make the person feed of { people-change-who } and review { people-change-feed-count }.
people-add-the-release-to-the = Add the release to the person feed of { people-change-who } and review { people-change-feed-count }.
people-remove-as-from = Remove { people-change-who } as { $parts } from { people-change-feed-count }
people-the-nostr-key = the Nostr key
people-the-payment-address = the payment address
people-the-picture = the picture
people-the-website = the website
people-the-role = the role
people-the-payees-with-this-name = the payees with this name
people-correct-of-in = Correct { $parts } of { people-change-who } in { people-change-feed-count }
people-correct-count-feeds =
    { $count ->
        [one] Correct { $count } Feed
       *[other] Correct { $count } Feeds
    }
people-correct-the-feeds-of = Correct the Feeds: { $name }
people-each-selected-feed-is-correct = Each selected feed is correct.
people-select-a-change-to-see = Select a change to see its feeds.
# `$known` says if the person has a default address.
people-payments-to-the-name-go =
    { $count ->
        [1] { $count } payment to the name "{ $name }" goes to an address that is not in this person. Studio replaces it
        [0] A payment to the name "{ $name }" can go to an address that is not in this person. Studio replaces it
       *[other] { $count } payments to the name "{ $name }" go to an address that is not in this person. Studio replaces them
    } with { $known ->
        [yes] { $address }
       *[no] the default address
    }. Select this only when that address is yours too.
people-put-their-nostr-key-with-warning = Put their Nostr key into each credit. { $warning }
people-replace-other-addresses-named = Replace other addresses named "{ $name }"
people-replace-the-address-named = replace the address named "{ $name }"
# `$action` says what the correction does in this place.
people-release-action =
    { $source ->
        [podcast] Podcast: { $action }
       *[release] Release: { $action }
    }
people-live-show-action = Live show "{ $title }": { $action }
people-episode-action = Episode "{ $title }": { $action }
people-track-action = Track { $number } "{ $title }": { $action }
people-adds-the-member = Adds { $member }
people-add-count-recipients =
    { $count ->
        [one] Add { $count } Recipient
       *[other] Add { $count } Recipients
    }
people-add-count-items =
    { $count ->
        [one] Add { $count } Item
       *[other] Add { $count } Items
    }
people-recipients-of = Recipients of { $track }
people-add-to-a-person = Add to a Person: { $name }
people-studio-adds-the-selected-items = Studio adds the selected items to the person. Studio changes no feed.
people-already-in = Already in { $name }
people-check-the-name = Check: { $name }
people-you-have-a-person-with = You have a person with this name. Studio adds the selected items to it.
people-the-artist-or-label-page = The artist or label page of this person. Studio changes no feed.
people-select-the-items-that-are = Select the items that are this person. Studio changes no feed.
people-studio-keeps-this-wallet-with = Studio keeps this wallet with the person. Studio changes no feed.
people-studio-found-these-items-with = Studio found these items with the name, a wallet or a Nostr key of this person. Add the items that are this person.
people-count-releases =
    { $count ->
        [one] { $count } release
       *[other] { $count } releases
    }
people-credited-as = Credited as "{ $name }"
people-nostr-key-in-the-credit =
    Nostr key in the credit { $hasRoles ->
        [yes] { $roles }
       *[no] Credit
    }
people-the-name-in-that-feed-is = The name in that feed is "{ $name }"
people-add-to = Add to { $name }
people-merge-with = Merge with { $name }
people-studio-moves-each-item-of = Studio moves each item of the selected person to { $name }, then deletes that person. Studio changes no feed.
people-no-other-person-yet = No other person yet. Make a second person first.
people-count-nostr-keys =
    { $count ->
        [one] { $count } Nostr key
       *[other] { $count } Nostr keys
    }
people-count-wallets =
    { $count ->
        [one] { $count } wallet
       *[other] { $count } wallets
    }
people-count-credit-names =
    { $count ->
        [one] { $count } credit name
       *[other] { $count } credit names
    }
people-count-support-links =
    { $count ->
        [one] { $count } support link
       *[other] { $count } support links
    }
people-name-picture-and-default-address = Name, picture and default address stay as in { $name }
people-studio-searches-the-artist-and = Studio searches the artist and label feeds on musicindex.org. Select a page to link it and to fill the fields.
people-studio-searches-the-feeds-on = Studio searches the feeds on musicindex.org.
people-no-feed-on-music-index = No feed on Music Index has this name.
people-no-artist-or-label-feed = No artist or label feed on Music Index has this name.
people-searching = Searching…
people-studio-puts-the-values-in = Studio puts the values in the fields and the page in the links. Select Save to keep them. Studio changes no feed.
people-a-picture = a picture
people-a-website = a website
people-a-wallet-2 = a wallet
people-a-nostr-key = a Nostr key
people-already-the-value-of-this = Already the value of this person
people-already-a-wallet-of-this = Already a wallet of this person
people-this-feed-gives-no-nostr = This feed gives no Nostr key. Use “Add a Nostr Key” to search the Nostr profiles.
people-this-wallet-has-no-address = This wallet has no address, so Studio cannot save it.
people-a-feed-can-pay-a = A feed can pay a band member, a collaborator or an app. Add this wallet only when this recipient is this person.
people-the-feed-gives-no-name = The feed gives no name for this recipient.
people-a-wallet-of = A wallet of { $name }
people-share-of-the-split = share { $split }
people-paid-to = Paid to: { $name }
people-the-value-block-of-the = The value block of the feed
people-a-nostr-key-of = A Nostr key of { $name }
people-fill-count-fields =
    { $count ->
        [one] Fill { $count } Field
       *[other] Fill { $count } Fields
    }
people-link-and-fill-count-fields =
    { $count ->
        [one] Link and Fill { $count } Field
       *[other] Link and Fill { $count } Fields
    }
people-reading-the-page-on-music = Reading the page on Music Index…
people-read-only-subsequent-changes-of = Read only. Subsequent changes of this page show on this person.
people-your-page-the-details-of = Your page. The details of this person go to this page.
people-already-linked = Already linked
# A known role is `$role`. A different word of a feed is `$word`.
people-from-music-index-the-role-feed =
    From Music Index: the { $known ->
        [yes] { role-noun }
       *[no] { $word }
    } feed { $title }
people-from-music-index-the-feed = From Music Index: the feed { $title }
people-feed-group-heading =
    { $noun ->
        [Release] Releases
       *[Feed] Feeds
    }
people-filled-from-music-index = Filled from Music Index: { $names }

## peoplepages.js

peoplepages-looks-like-an-email-address = Looks like an email address. Most wallet apps give you one. Some apps call it a Lightning address.
peoplepages-a-code-of-66-letters = A code of 66 letters and numbers. You have one when you run a Lightning node, or when a node service gives you one.
peoplepages-in-your-wallet-app-under = In your wallet app, under Receive.
peoplepages-in-the-settings-of-your = In the settings of your node.
peoplepages-the-nostr-key = the Nostr key
peoplepages-edit = Edit
peoplepages-untitled-feed = Untitled feed
peoplepages-search-people-addresses-and-keys = Search people, addresses and keys
peoplepages-add-a-person = Add a Person
peoplepages-export-people = Export People
peoplepages-update-from-linked-pages = Update from Linked Pages
peoplepages-changes-to-write = Changes to write
peoplepages-suggestions-from-your-feeds = Suggestions from your feeds
peoplepages-each-name-is-a-credit = Each name is a credit in your feeds. Add it to a person that you have. Make a new person only for a person that is not in the list.
peoplepages-people = People
peoplepages-no-person-matches-the-search = No person matches the search.
peoplepages-hidden-suggestions = Hidden suggestions
peoplepages-show-again = Show Again
peoplepages-payees-with-no-person = Payees with no person
peoplepages-wallets-in-your-payments-that = Wallets in your payments that no person in People has.
peoplepages-loading-the-people = Loading the people…
peoplepages-cancel = Cancel
peoplepages-update = Update
peoplepages-close = Close
peoplepages-hide-this-suggestion = Hide This Suggestion
peoplepages-person = Person
peoplepages-select-a-person = Select a person
peoplepages-name = Name
peoplepages-link-to-an-artist-or = Link to an artist or label page
peoplepages-none = None
peoplepages-adding-the-items = Adding the Items…
peoplepages-making-the-person = Making the Person…
peoplepages-open = Open
peoplepages-this-artist-or-label-feed = This artist or label feed
peoplepages-picture-address = Picture address
peoplepages-website = Website
peoplepages-page-to-link = Page to link
peoplepages-remove = Remove
peoplepages-fill-this-person-from-a = Fill this person from a feed
peoplepages-a-release-has-no-values = A release has no values for a person. Select an artist or label page.
peoplepages-adding = Adding…
peoplepages-add-the-person = Add the Person
peoplepages-add = Add
peoplepages-website-address = Website address
peoplepages-default = Default
peoplepages-make-default = Make Default
peoplepages-change = Change
peoplepages-add-a-picture-address = Add a Picture Address
peoplepages-add-a-website = Add a Website
peoplepages-usual-role = Usual role
peoplepages-the-start-value-of-a = The start value of a new credit.
peoplepages-studio-puts-this-name-in = Studio puts this name in a new credit.
peoplepages-pictures = Pictures
peoplepages-no-picture-yet = No picture yet.
peoplepages-websites = Websites
peoplepages-no-website-yet = No website yet.
peoplepages-this-feed-has-no-payment = This feed has no payment address.
peoplepages-fill-the-form-from-a = Fill the form from a feed.
peoplepages-fill-this-wallet-from-a = Fill this wallet from a feed
peoplepages-music-index-has-no-values = Music Index has no values of this feed.
peoplepages-fill-this-credit-name-from = Fill this credit name from a feed
peoplepages-this-feed-has-no-website = This feed has no website.
peoplepages-fill-the-address-from-the = Fill the address from the website of a feed.
peoplepages-fill-this-support-link-from = Fill this support link from a feed
peoplepages-nostr-key = Nostr key
peoplepages-saving = Saving…
peoplepages-artist-or-label = Artist or label
peoplepages-select-an-artist-or-label = Select an artist or label
peoplepages-as-a-payee = As a payee
peoplepages-percentage = Percentage
peoplepages-the-share-of-the-payee = The share of the payee in each release, from 1 to 99.
peoplepages-as-a-credit = As a credit
peoplepages-support-link = Support link
peoplepages-link = Link
peoplepages-address = Address
peoplepages-payment-name = Payment name
peoplepages-credit-name = Credit name
peoplepages-payee = Payee
peoplepages-credit = Credit
peoplepages-this-artist-or-label-has = This artist or label has no release.
peoplepages-no-feed-uses-this-person = No feed uses this person.
peoplepages-make-a-person-feed = Make a Person Feed
peoplepages-file-host = File host
peoplepages-you-have-no-file-host = You have no file host.
peoplepages-add-a-file-host = Add a File Host
peoplepages-loading-the-person-feed-values = Loading the person feed values…
peoplepages-open-on-musicindex-org = Open on musicindex.org
peoplepages-back = Back
peoplepages-fill = Fill
peoplepages-link-this-page = Link this page
peoplepages-studio-could-not-undo-this = Studio could not undo this action.
peoplepages-studio-could-not-save-this = Studio could not save this person
peoplepages-loading-the-person = Loading the person…
peoplepages-change-the-nickname = Change the Nickname
peoplepages-where-this-person-is = Where this person is
peoplepages-profile = Profile
peoplepages-nostr-keys = Nostr keys
peoplepages-add-a-nostr-key = Add a Nostr Key
peoplepages-not-saved-yet = Not saved yet
peoplepages-more-from-your-feeds = More from your feeds
peoplepages-correct-the-feeds = Correct the Feeds
peoplepages-payment = Payment
peoplepages-add-a-wallet = Add a Wallet
peoplepages-no-wallet-yet-add-a = No wallet yet. Add a wallet to give this person a payment address.
peoplepages-remove-wallet = Remove Wallet
peoplepages-wallet = Wallet
peoplepages-add-to-wallet = Add to Wallet
peoplepages-dismiss = Dismiss
peoplepages-person-feed = Person feed
peoplepages-not-this-person = Not This Person
peoplepages-add-to-the-person-feed = Add to the Person Feed
peoplepages-credits = Credits
peoplepages-add-a-credit-name = Add a Credit Name
peoplepages-support-links = Support links
peoplepages-add-a-support-link = Add a Support Link
peoplepages-link-to-their-artist-or = Link to Their Artist or Label Page
peoplepages-linked-artist-and-label-pages = Linked artist and label pages
peoplepages-add-all-suggestions = Add All Suggestions
peoplepages-change-your-feeds = Change your feeds
peoplepages-delete-person = Delete Person
peoplepages-merge-with-a-person = Merge with a Person
peoplepages-discard = Discard
peoplepages-save = Save
peoplepages-person-tabs = Person tabs
peoplepages-undo = Undo
peoplepages-nickname = Nickname
peoplepages-only-studio-shows-the-nickname = Only Studio shows the nickname. Studio does not put it in a feed. A new credit uses the field Name in Credits.
peoplepages-changing = Changing…
peoplepages-the-credit = The credit
peoplepages-not-now = Not Now
peoplepages-review-in-1-feed = Review in 1 Feed
peoplepages-role = Role
peoplepages-person-to-merge = Person to merge
peoplepages-this-person-has-no-link = This person has no link.
peoplepages-after-the-merge = After the merge
peoplepages-merging-the-people = Merging the People…
peoplepages-merge-the-people = Merge the People
peoplepages-checking-the-feeds = Checking the feeds…
peoplepages-changes = Changes
peoplepages-key = Key
peoplepages-studio-could-not-check-the = Studio could not check the addresses and the People values.
peoplepages-type = Type
peoplepages-custom-key-optional = Custom key (optional)
peoplepages-account-optional = Account (optional)
peoplepages-studio-looks-for-lnurl-addresses = Studio looks for LNURL addresses of this wallet…
peoplepages-lnurl-address = LNURL address
peoplepages-the-address-must-pay-the-same = The address must pay the same wallet. Studio checks it.
peoplepages-recipient = Recipient
peoplepages-the-share-of-the-new = The share of the new recipient, from 1 to 99.
peoplepages-no-feed-needs-this-change = No feed needs this change.
peoplepages-no-feed-uses-this-wallet = No feed uses this wallet.
peoplepages-loading-the-feeds = Loading the feeds…
peoplepages-no-feed-uses-this-wallet-add = No feed uses this wallet. Add to All Releases puts it in feeds.
peoplepages-working = Working…
peoplepages-loading = Loading…
peoplepages-use = Use { $type }
# The accessible name of a button: its label and the item of its row.
peoplepages-label-of = { $label }: { $title }
peoplepages-edit-item = Edit { $item }
peoplepages-add-item = Add { $item }
peoplepages-remove-item = Remove { $item }
peoplepages-make-default-item = Make Default: { $item }
peoplepages-check = Check
peoplepages-the-linked-pages-have-no = The linked pages have no new values for your people.
peoplepages-open-item = Open { $name }
peoplepages-remove-the-link-to = Remove the link to { $title }
peoplepages-fill-from-a-feed = Fill From a Feed
peoplepages-find-an-artist-or-label-page = Find an artist or label page
peoplepages-your-artist-and-label-pages = Your artist and label pages
peoplepages-already-in-people = Already in People
peoplepages-feeds-to-write = Feeds to write · { $count }
peoplepages-link-to-a-page = Link { $name } to a page
peoplepages-find-a-page-for = Find a page for { $name }
peoplepages-find-a-page-for-button = Find a Page for { $name }
peoplepages-from-music-index = From Music Index: { $title }
peoplepages-actions-for = Actions for { $address }
peoplepages-new-credits-to-add = New credits to add · { $count }
peoplepages-a-release-credits = A release credits { $name }, but the person feed does not list it.
peoplepages-remove-the-support-link = Remove the support link { $name }
peoplepages-edit-the-support-link = Edit the support link { $name }
peoplepages-is-merged-into = { $merged } is merged into { $name }.
# Stands for the title of a feed that Studio does not have.
peoplepages-this-feed = this feed
# The heading of the links of a person, before a merge.
peoplepages-has = { $name } has
peoplepages-feed-number = Feed { $id }
peoplepages-applying = Applying…
peoplepages-apply-to-the-drafts = Apply to the Drafts
peoplepages-address-line = Address · <address>{ $address }</address>
peoplepages-new-address-line = New address · <address>{ $address }</address>
peoplepages-node-address = Node address
peoplepages-use-change-address = Use <strong>Change Address</strong> with the new address of the artist.
# A part of the line of a wallet.
peoplepages-account = · account { $account }
peoplepages-other-address = Other address
peoplepages-no-lnurl-address-must-pay = Studio found no LNURL address for this wallet. The address must pay the same wallet. Studio checks it.

## picker.js

picker-select-an-image-file = Select an image file
picker-select-an-audio-file = Select an audio file
picker-select-a-lyrics-file =
    { $kind ->
        [episode] Select a transcript file
        [show] Select a transcript file
       *[track] Select a lyrics file
    }
picker-this-release =
    { $source ->
        [podcast] This Podcast
       *[release] This Release
    }
picker-this-computer = This Computer
picker-file-hosts = File Hosts
picker-select-a-file-of-the = Select a file of the right kind
picker-no-file-of-this-kind = No file of this kind is here.
picker-the-list-stops-at-the = The list stops at the limit of Studio. The file host has more files.
picker-drop-one-file-only = Drop one file only
picker-this-file-has-no-public = This file has no public address
picker-studio-cannot-use = Studio cannot use { $names }. Drop music and image files.

## pickers.js

pickers-search-fields = Search fields
pickers-from-music-index = From Music Index
pickers-already-in-this-list = Already in this list
pickers-cancel = Cancel
pickers-name = Name
pickers-back = Back

## playlist.js

playlist-untitled-track = Untitled track
playlist-no-tracks = No tracks
playlist-recommended = Recommended
playlist-tracks =
    { $count ->
        [one] { $count } track
       *[other] { $count } tracks
    }

## quietbar.js

quietbar-quieter-editor-bar = Quieter editor bar
quietbar-undo-redo-and-the-draft = Undo, Redo and the draft status show only when there is a change. Versions is in the menu ⋯ of the page. This setting is for this device only.

## recipients.js

recipients-recipient = Recipient
recipients-no-name = No name
recipients-this-address-pays-the-same = This address pays the same wallet.
recipients-studio-found-no-lnurl-address = Studio found no LNURL address for this wallet.
recipients-other-address = Other address
recipients-saved-not-used = Saved, not used
recipients-channel = Channel
recipients-untitled-feed = Untitled feed
recipients-the-feed-has-no-value = The feed has no value block with this recipient.
recipients-the-value-block-has-this = The value block has this recipient already.
recipients-the-value-block-has-the = The value block has the new address already.
recipients-already-has-this-name = Each matching name is already this name.
recipients-the-feed-has-no-credit = The feed has no credit of this person.
recipients-the-feed-has-no-value-block = The feed has no value block.
recipients-each-split-of-the-value = Each split of the value block is a fee.
recipients-each-split-of-the-value-block = Each split of the value block is 0.
recipients-a-split-of-the-value = A split of the value block is not a number.
recipients-the-percentage-must-be-a = The percentage must be a number from 1 to 99.
recipients-each-value-block-has-the = Each value block has the LNURL address already.
recipients-the-feed-has-other-changes = The feed has other changes that Studio did not write.
recipients-the-feed-has-nothing-to = The feed has nothing to move from this file host.
recipients-the-draft-already-moves-the = The draft already moves the feed file. Write or discard that draft first.
recipients-studio-cannot-start-the-change-2 = Studio cannot start the change.
recipients-studio-did-not-change-this = Studio did not change this feed.
recipients-feed-file = Feed file
recipients-studio-cannot-write-this-feed = Studio cannot write this feed. Connect a file host for it first.
recipients-studio-cannot-write-this-feed-while = Studio cannot write this feed while the vault is locked. Unlock Studio first.
recipients-studio-cannot-write-this-feed-now = Studio cannot write this feed now.
recipients-waiting = Waiting
recipients-writing = Writing
recipients-written = Written
recipients-not-finished = Not finished
recipients-change-address = Change Address
recipients-rename = Rename
recipients-use-the-lnurl-address = Use the LNURL Address
recipients-add-to-all-releases = Add to All Releases
recipients-remove-from-feeds = Remove from Feeds
recipients-pay-a-different-address-of = Pay a different address of this wallet in your feeds.
recipients-change-the-name-of-this = Change the name of this payee in your feeds.
recipients-pay-the-lnurl-address-of = Pay the LNURL address of this wallet in your feeds.
recipients-add-this-payee-to-each = Add this payee to each release of an artist or label.
recipients-remove-this-payee-from-the = Remove this payee from the value blocks of your feeds.
recipients-this-is-an-lnurl-address = This is an LNURL address.
recipients-this-is-a-node-address = This is a Node address.
recipients-enter-a-valid-lnurl-address = Enter a valid LNURL address.
recipients-enter-a-66-character-hexadecimal = Enter a 66-character hexadecimal node address.
recipients-an-lnurl-address-for-example = An LNURL address, for example name@example.com.
recipients-the-public-key-of-the = The public key of the Lightning node, 66 hexadecimal characters.
recipients-no-address-yet = No address yet
recipients-payees-with-no-person = Payees with no person
# A recipient and the percentage of the recipient.
recipients-part = { $name } { $percent }
recipients-part-fee = { $name } { $percent } (fee)
recipients-part-share = { $name } { $percent } (share { $share })
recipients-part-share-fee = { $name } { $percent } (share { $share }, fee)
# $fees is a list of names with percentages.
recipients-fee-line =
    { $count ->
        [one] Fee: { $fees }. The fee comes out of the payment, not on top of it.
       *[other] Fees: { $fees }. The fees come out of the payment, not on top of it.
    }
# The part of the share bar that holds the small shares.
recipients-others = { $count } others
# Each of the three texts is a part of the list in the next message.
recipients-in-your-feeds = in your feeds
recipients-in-a-nostr-profile = in a Nostr profile
recipients-at-the-node-provider = at the node provider
recipients-studio-found-this-address = Studio found this address { $sources }. It pays the same wallet.
recipients-no-payment-details = Studio found no payment details for this address at { $domain }. Some apps cannot pay it.
recipients-count-feeds =
    { $count ->
        [one] { $count } feed
       *[other] { $count } feeds
    }
recipients-count-tracks =
    { $kind ->
        [episode] { $count ->
            [one] { $count } episode
           *[other] { $count } episodes
        }
       *[track] { $count ->
            [one] { $count } track
           *[other] { $count } tracks
        }
    }
recipients-count-live-items =
    { $count ->
        [one] { $count } live item
       *[other] { $count } live items
    }
recipients-count-files =
    { $count ->
        [one] { $count } file
       *[other] { $count } files
    }
recipients-read-only = Read-only
recipients-studio-cannot-start-the-change-reason = Studio cannot start the change: { $reason }
# The first word of the line of a feed in a review. " · " and the details follow.
recipients-moves = Moves
recipients-changed = Changed
recipients-not-changed = Not changed
recipients-give-the-feeds-the-address = Give the feeds the public address { $to } in place of { $from }. The files stay at their paths.
recipients-move-the-releases = Move the releases from { $from } to { $to }. The old files stay until you review their deletion.
recipients-change-the-address-of =
    { $named ->
        [no] Change the address of the recipient to { $address }.
       *[yes] Change the address of { $who } to { $address }.
    }
recipients-rename-to =
    { $named ->
        [no] Rename the recipient to { $name }.
       *[yes] Rename { $who } to { $name }.
    }
recipients-remove-recipient =
    { $named ->
        [no] Remove the recipient.
       *[yes] Remove { $who }.
    }
recipients-add-with =
    { $named ->
        [no] Add the recipient with { $percent }.
       *[yes] Add { $who } with { $percent }.
    }
recipients-replaces-the-node-key =
    { $named ->
        [no] Studio replaces the node key of the recipient with { $address } in the selected feeds.
       *[yes] Studio replaces the node key of { $who } with { $address } in the selected feeds.
    }
recipients-write-feeds =
    { $count ->
        [one] Write { $count } Feed
       *[other] Write { $count } Feeds
    }
recipients-lnurl-address-type = LNURL Address
recipients-node-address-type = Node Address
recipients-most-wallets-do-not-need-it = Most wallets do not need it. Copy it from your wallet when it gives one.
recipients-studio-removes-from-each = Studio removes { $title } from each value block of the selected feeds. Studio changes the splits of the other recipients, and their total does not change.
recipients-feeds-pay-already =
    { $count ->
        [one] { $count } feed pays this address already.
       *[other] { $count } feeds pay this address already.
    }
recipients-add-to-a-person = Add to a Person
recipients-keep-this-wallet-with-a-person = Keep this wallet with a person, new or one that you have.
recipients-the-percent-is-the-share = The percent is the share in the source. One recipient copied into an empty block starts at 100.

## releasemove.js

releasemove-feed-and-media-files = Feed and media files
releasemove-feed-file-only = Feed file only
releasemove-media-files-only = Media files only
releasemove-feed-file = Feed file
releasemove-not-on-a-file-host = Not on a file host
releasemove-media-files = Media files
# The next two messages are the source of a move. The page shows "The library → a host name".
releasemove-the-library = The library
releasemove-their-addresses = Their addresses
releasemove-studio-downloads-them-first = Studio downloads them first
releasemove-not-on-a-file-host-studio = Not on a file host. Studio sends it from the library.
releasemove-old-files = Old files
releasemove-none-no-waiting-time = None. No waiting time.
releasemove-not-in-the-library-so = Not in the library, so it does not move.
releasemove-not-on-a-file-host-yet = Not on a file host yet. Write the draft first.
releasemove-follows-the-new-feed-address = ✓ Follows the new feed address
releasemove-gives-a-different-feed-address = Gives a different feed address
releasemove-no-answer-the-days-decide = No answer. The days decide.
releasemove-new-files-2 = New files
releasemove-waiting-time = Waiting time
releasemove-file = File
releasemove-title = Title
releasemove-not-a-feed-that-studio = Not a feed that Studio can read
releasemove-size = Size
releasemove-a-different-file-is-at = A different file is at the feed path.
releasemove-this-move-replaces-a-different = This move replaces a different file.
# The name of a file host that is not in Studio. The page shows it alone, before "→", or in place of a name in a sentence.
releasemove-a-removed-file-host = a removed file host
# The source of a move, before "→ a host name".
releasemove-count-file-hosts =
    { $count ->
        [one] { $count } file host
       *[other] { $count } file hosts
    }
# The source of a move, before "→ a host name".
releasemove-its-address = its address
releasemove-stays-cannot-keep-a-feed-file = Stays. { $host } cannot keep a feed file.
releasemove-count-audio-files =
    { $count ->
        [one] { $count } audio file
       *[other] { $count } audio files
    }
releasemove-count-images =
    { $count ->
        [one] { $count } image
       *[other] { $count } images
    }
releasemove-count-other-files =
    { $count ->
        [one] { $count } other file
       *[other] { $count } other files
    }
releasemove-count-files =
    { $count ->
        [one] { $count } file
       *[other] { $count } files
    }
releasemove-count-new-files =
    { $count ->
        [one] { $count } new file
       *[other] { $count } new files
    }
releasemove-count-files-not-in-the-library =
    { $count ->
        [one] { $count } file not in the library
       *[other] { $count } files not in the library
    }
releasemove-already-on = Already on { $host }
releasemove-studio-uploads-them-at-the-write = Studio uploads them to { $host } at the write
releasemove-not-on-the-host-studio-cannot = Not on { $host }. Studio cannot download it.
releasemove-not-on-its-file-host-studio = Not on its file host. Studio cannot download it.
releasemove-delete-the-files-on = Delete the files on { $host } when the move is complete
releasemove-delete-the-files-on-the-hosts-from-before = Delete the files on the file hosts from before when the move is complete
releasemove-delete-the-files-on-after-each-move = Delete the files on { $host } when each move is complete
releasemove-studio-asks-you-first = Studio asks you first. The feed pointer file always stays.
releasemove-the-old-files-stay = The old files stay, and Studio does not ask again.
# The waiting time in days. The choices are 7, 30 and 90 days.
releasemove-wait-days =
    { $days ->
        [one] { $days } day
       *[other] { $days } days
    }
releasemove-move-to = Move to { $host }
releasemove-waiting-files-stay =
    { $count ->
        [one] Waiting. { $count } file stays on { $host } until the checks pass.
       *[other] Waiting. { $count } files stay on { $host } until the checks pass.
    }
releasemove-the-files-are-on =
    { $count ->
        [one] ✓ The file is on { $host }
       *[other] ✓ All { $count } are on { $host }
    }
releasemove-days-passed =
    { $days ->
        [one] { $passed } of { $days } day
       *[other] { $passed } of { $days } days
    }
releasemove-the-move-is-complete = The move to { $host } is complete.
releasemove-old-files-are-ready =
    { $count ->
        [one] { $count } old file is ready to delete from { $host }.
       *[other] { $count } old files are ready to delete from { $host }.
    }
releasemove-the-feed-moves-files-stay =
    { $count ->
        [one] The feed moves to { $to }. { $count } file stays on { $from }.
       *[other] The feed moves to { $to }. { $count } files stay on { $from }.
    }
releasemove-the-feed-moves-files-stay-before =
    { $count ->
        [one] The feed moves to { $to }. { $count } file stays on the file host from before.
       *[other] The feed moves to { $to }. { $count } files stay on the file host from before.
    }
releasemove-the-feed-still-works =
    { $count ->
        [one] The feed still works while { $from } keeps this file.
       *[other] The feed still works while { $from } keeps these files.
    }
releasemove-the-feed-still-works-before =
    { $count ->
        [one] The feed still works while the file host from before keeps this file.
       *[other] The feed still works while the file host from before keeps these files.
    }
releasemove-replace-the-file = Replace the File
releasemove-review-shows-this-replace = Review shows this replace before the write. Nothing changes on a file host until you write.
releasemove-the-host-has-a-file-at = { $host } has a file at { $path }. It is not a copy of this feed.
releasemove-replaces-an-old-copy = Replaces an old copy of this feed
releasemove-the-write-replaces-the-feed = The write replaces the feed "{ $title }" at { $path }.
releasemove-the-write-replaces-the-file = The write replaces the file { $path }. It is not a feed that Studio can read.

## required.js

# `$label` is the label of the field. `$name` is the label with a small first letter.
required-add =
    { $article ->
        [an] Add an { $name }.
       *[a] Add a { $name }.
    }
required-add-a-value = Add a value.

## review.js

review-warning = Warning
review-apps-and-caches-can-play = Apps and caches can play the old audio for some time. A write to a file host has no undo.
review-simplified = Simplified
review-detailed = Detailed
review-what-changes-in-words-with = What changes in words, with each time in your local time.
review-the-changed-lines-of-the = The changed lines of the XML, as the file host gets them.
review-untitled-show = Untitled show
review-no-address = No address
review-added = Added
review-removed = Removed
review-entry = Entry
review-set-when-the-feed-has = Set when the feed has a public address
review-live-item = Live item
review-your-edits-stay = Your edits stay
review-new-from-the-hosted-file = New from the hosted file
review-both-changed-select-one = Both changed. Select one
review-whole-track =
    { $kind ->
        [episode] Whole episode
       *[track] Whole track
    }
review-address = Address
review-no-name = No name
review-no-track =
    { $kind ->
        [episode] No episode
       *[track] No track
    }
review-not-set = Not set
review-notice = Notice
review-choose-a-file = Choose a File…
review-correct-the-fields-with-red = Correct the fields with red text.
review-each-address-starts-with-https = Each address starts with https:// or http://.
review-each-nostr-key-starts-with = Each Nostr key starts with npub1.
review-replaces-the-audio-file-at = Replaces the audio file at the same address: { $path }
review-the-full-xml-of-the = The full XML of the new feed, as the file host gets it.
review-studio-replaces-the-generator = Studio replaces the generator "{ $text }". Copy it into the description if you want to keep the credit.
# `$type` is the label of a server type of a live stream.
review-use = Use { $type }
review-time-range = { $start } to { $end }
# `$time` is one time, or a range of `review-time-range`.
review-local-time = Local time: { $time }
review-show-more-lines =
    { $count ->
        [one] Show { $count } more line
       *[other] Show { $count } more lines
    }
# The label of a changed field. `$key` is its key in the feed model.
review-key-word =
    { $key ->
        [alternate_enclosures] Alternate files
        [atom_links] Atom links
        [author] Author
        [bitrate] Bitrate
        [blocks] podcast:block tags
        [content_links] Content links
        [default] Default
        [description] Description
        [duration] Duration
        [duration_seconds] Duration
        [email] Email
        [enclosure] Audio file
        [end] End
        [episode] Episode
        [episode_number_edit] Episode number
        [season_number_edit] Season number
        [explicit] Explicit
        [field] Field
        [fundings] Support links
        [guid] GUID
        [hidden] Hide from apps
        [image] Image
        [images] Images
        [item] Live item
        [items] { $kind ->
            [episode] Episodes
           *[track] Tracks
        }
        [itunes_block] itunes:block tag
        [itunes_episode] itunes:episode tag
        [categories] Categories
        [subcategory] Subcategory
        [itunes_type] Show type
        [itunes_episode_type] Episode type
        [itunes_season] itunes:season tag
        [keywords] Keywords
        [language] Language
        [length] Size
        [license] License
        [link] Link
        [live_items] Live items
        [live_values] Live payments
        [locked] Locked
        [managing_editor] Managing editor
        [media_type] File type
        [medium] Medium
        [method] Method
        [name] Name
        [new_feed_url] New feed address
        [op3] OP3
        [owner] Owner
        [persons] Credits
        [podcast_guid] Podcast GUID
        [podroll] Recommended music (podroll)
        [pub_date] Publication date
        [pub_date_time] Publication date
        [recipients] Recipients
        [rel] Relation
        [remote_items] Remote items
        [remote_percentage] Remote percentage
        [remote_start_time] Remote start time
        [rss_image] RSS image
        [season] { $kind ->
            [episode] Season
           *[track] Disc
        }
        [sources] Sources
        [start] Start
        [start_time] Start time
        [status] Status
        [suggested] Suggested
        [time_splits] Time splits
        [title] Title
        [transcripts] { $kind ->
            [episode] Transcript
           *[track] Transcripts
        }
        [txts] Text channels
        [url] Address
        [value] Value
        [value_type] Value type
        [values] Payments
        [web_master] Webmaster
        [last_build_date] Build date
        [generator] Generator
        [publisher] Artist or label
        [npub] Nostr key
        [role] Role
        [group] Group
        [href] Website
        [img] Picture
        [alt] Description
        [aspect_ratio] Aspect ratio
        [width] Width
        [height] Height
        [id] ID
        [identifier] Name
        [item_guid] Track GUID
        [custom_key] Custom key
        [custom_value] Custom value
        [uri] Address
        [content_type] File type
        [protocol] Protocol
        [label] Label
        [address] Address
        [recipient_type] Type
        [feed_url] Address
        [feed_guid] Feed GUID
        [split] Split
        [fee] Fee
        [type] Type
        [purpose] Purpose
        [text] Text
       *[other] { $key }
    }
# The same word in the middle of a sentence.
review-key-word-in-sentence =
    { $key ->
        [alternate_enclosures] alternate files
        [atom_links] Atom links
        [author] author
        [bitrate] bitrate
        [blocks] podcast:block tags
        [content_links] content links
        [default] default
        [description] description
        [duration] duration
        [duration_seconds] duration
        [email] email
        [enclosure] audio file
        [end] end
        [episode] episode
        [episode_number_edit] episode number
        [season_number_edit] season number
        [explicit] explicit
        [field] field
        [fundings] support links
        [guid] GUID
        [hidden] hide from apps
        [image] image
        [images] images
        [item] live item
        [items] { $kind ->
            [episode] episodes
           *[track] tracks
        }
        [itunes_block] itunes:block tag
        [itunes_episode] itunes:episode tag
        [categories] categories
        [subcategory] subcategory
        [itunes_type] show type
        [itunes_episode_type] episode type
        [itunes_season] itunes:season tag
        [keywords] keywords
        [language] language
        [length] size
        [license] license
        [link] link
        [live_items] live items
        [live_values] live payments
        [locked] locked
        [managing_editor] managing editor
        [media_type] file type
        [medium] medium
        [method] method
        [name] name
        [new_feed_url] new feed address
        [op3] OP3
        [owner] owner
        [persons] credits
        [podcast_guid] Podcast GUID
        [podroll] recommended music (podroll)
        [pub_date] publication date
        [pub_date_time] publication date
        [recipients] recipients
        [rel] relation
        [remote_items] remote items
        [remote_percentage] remote percentage
        [remote_start_time] remote start time
        [rss_image] RSS image
        [season] { $kind ->
            [episode] season
           *[track] disc
        }
        [sources] sources
        [start] start
        [start_time] start time
        [status] status
        [suggested] suggested
        [time_splits] time splits
        [title] title
        [transcripts] { $kind ->
            [episode] transcript
           *[track] transcripts
        }
        [txts] text channels
        [url] address
        [value] value
        [value_type] value type
        [values] payments
        [web_master] webmaster
        [last_build_date] build date
        [generator] generator
        [publisher] artist or label
        [npub] Nostr key
        [role] role
        [group] group
        [href] website
        [img] picture
        [alt] description
        [aspect_ratio] aspect ratio
        [width] width
        [height] height
        [id] ID
        [identifier] name
        [item_guid] track GUID
        [custom_key] custom key
        [custom_value] custom value
        [uri] address
        [content_type] file type
        [protocol] protocol
        [label] label
        [address] address
        [recipient_type] type
        [feed_url] address
        [feed_guid] feed GUID
        [split] split
        [fee] fee
        [type] type
        [purpose] purpose
        [text] text
       *[other] { $key }
    }
# A label of a field or of a row, then its value.
review-label-value = { $label }: { $value }
# A name or a title, then a role or a short key.
review-text-and-detail = { $text } ({ $detail })
# `$value` is the thing that a change adds or removes.
review-change-with-value =
    { $op ->
        [added] Added: { $value }
       *[removed] Removed: { $value }
    }
review-old-and-new = { $old } → { $new }
# The part of a payment that a recipient gets.
review-share = share { $split }
# A recipient of a payment. `$amount` is a percentage or a `review-share`.
review-recipient =
    { $fee ->
        [yes] { $address } · { $type } · { $amount } fee
       *[no] { $address } · { $type } · { $amount }
    }
review-at-its-address = { $name }, at its address after the upload
# A field with no value.
review-none = none
# A value that is a text with no characters.
review-empty = empty
review-credits-of = Credits · { $name }
review-track-number = Track { $position }
review-episode-title = Episode · { $title }
# An episode heading or a name for an item with no title.
review-track-word =
    { $kind ->
        [episode] Episode
       *[track] Track
    }
# The count is 3 or more.
review-entries-get-the =
    { $noun ->
        [credits] { $count } credits get the { $word } { $value }
       *[entries] { $count } entries get the { $word } { $value }
    }
# The count is 3 or more.
review-entries-lose-the =
    { $noun ->
        [credits] { $count } credits lose the { $word }
       *[entries] { $count } entries lose the { $word }
    }
review-entry-number = Entry { $number }
review-more-entries =
    { $noun ->
        [credits]
            { $count ->
                [one] { $count } more credit
               *[other] { $count } more credits
            }
       *[entries]
            { $count ->
                [one] { $count } more entry
               *[other] { $count } more entries
            }
    }
review-show-the-entries =
    { $noun ->
        [credits]
            { $count ->
                [one] Show the { $count } credit
               *[other] Show the { $count } credits
            }
       *[entries]
            { $count ->
                [one] Show the { $count } entry
               *[other] Show the { $count } entries
            }
    }
review-more-changes-in-the-xml =
    { $count ->
        [one] { $count } more change in the XML
       *[other] { $count } more changes in the XML
    }
review-the-list-hides-changes =
    { $count ->
        [one] This list does not show it. Select the detailed view to see each changed line.
       *[other] This list does not show them. Select the detailed view to see each changed line.
    }
review-the-draft-is-the-same = The draft is the same as the hosted file.
review-the-hosted-file-changed = The hosted file changed outside Studio.
review-studio-can-apply-your-edits = Studio can apply your edits to the new file. Nothing changes on a file host until you write.
review-cannot-write-while =
    { $what ->
        [address] Studio cannot write while an address is not correct.
        [key] Studio cannot write while a Nostr key is not correct.
       *[both] Studio cannot write while an address or a Nostr key is not correct.
    }

## rolemoves.js

rolemoves-untitled-feed = Untitled feed
rolemoves-change-roles = Change Roles
rolemoves-in-the-catalog-moves = In the Catalog, { $name } moves from “{ $from }” to “{ $to }”.
rolemoves-is-no-longer-below = { $feed } is no longer below { $parent }.
rolemoves-is-now-below = { $feed } is now below { $parent }.
# <button> is the name of the button Undo.
rolemoves-undo-in-the-bar-puts = <button>Undo</button> in the bar puts back the role.
rolemoves-make-a = Make { $name } { role-noun-a }?
rolemoves-change-the-roles-of = Change the roles of { $name }?
rolemoves-make = Make { role-word }

## roles.js

roles-in-your-feeds = In your feeds
roles-select-a-role = Select a role
roles-other-role = Other role…
roles-use-a-role-from-the = Use a role from the menu when one fits. Apps know those roles.
roles-apps-show-a-credit-with = Apps show a credit with no role as Host.

## savenotice.js

savenotice-show-in-folder = Show in Folder
savenotice-studio-saved = Studio saved { $name }.
savenotice-studio-copied-files =
    { $count ->
        [one] Studio copied { $count } file.
       *[other] Studio copied { $count } files.
    }

## savenoticeview.js

savenoticeview-close = Close
savenoticeview-studio-could-not-save-the = Studio could not save the download.

## settingsdraft.js

settingsdraft-ask-for-the-passphrase = Ask for the passphrase
settingsdraft-unlock-on-this-computer = Unlock on this computer
settingsdraft-saved = Saved
settingsdraft-enter-a-number-greater-than = Enter a number greater than 0.
settingsdraft-a-relay-address-starts-with = A relay address starts with wss:// or ws://.
settingsdraft-could-not-save-this-setting = Could not save this setting.

## shell.js

shell-the-feed-and-its-releases = The feed and its releases give the same role.
shell-untitled-release = Untitled release
shell-feed = Feed
shell-person-feed = Person feed
shell-podcast = Podcast
shell-untitled-episode = Untitled episode
shell-this-is-a-person-feed = This is a person feed. No person in People uses it, so Studio shows only the facts of this feed.
shell-this-is-a-person-feed-change = This is a person feed. Change it on the tab Credits of the page of the person.
shell-this-podcast-is-not-on = This podcast is not on a file host that Studio can write. Move it to a file host in Studio to edit it.
shell-studio-does-not-know-the = Studio does not know the type of this feed
shell-this-feed-has-no-podcast = This feed has no <podcast:medium> tag.
shell-connect-the-folder-that-holds = Connect the folder that holds this file in File hosts to correct it.
shell-no-medium-tag = no medium tag
shell-deleted-from-its-file-host = deleted from its file host
shell-studio-writes-nothing-at-the = Studio writes nothing at the address before the move.
shell-the-address-from-before-gets = The address from before gets a redirect to the new address.
shell-the-address-from-before-gets-a = The address from before gets a pointer file with the new address.
shell-untitled-feed = Untitled feed
shell-catalog = Catalog
shell-untitled-track = Untitled track
shell-add-tracks = Add tracks
shell-release = Release
shell-payments = Payments
shell-credits = Credits
shell-files = Files
shell-settings = Settings
shell-tracks = Tracks
shell-live-shows = Live Shows
shell-inbox = Inbox
shell-people = People
shell-file-hosts = File hosts
shell-switch-collection = Switch Collection…
shell-lock-studio = Lock Studio
shell-unlock-studio = Unlock Studio
shell-sign-out = Sign Out
shell-overview = Overview
shell-no-edits-in-studio = No edits in Studio
shell-loading = Loading…
shell-saving = Saving…
shell-not-open = Not open
shell-not-saved = Not saved
shell-saved-not-written = Saved, not written
shell-self-published = Self-published
shell-top-level = top level
shell-remove-from-this-page = Remove from This Page
shell-not-in-your-collection = Not in your collection
shell-add-to-the-list = Add to the List
shell-change-roles = Change Roles…
shell-labels-and-artists-published-here = Labels and artists published here
shell-nothing-published-here-yet = Nothing published here yet.
shell-publish-a-label = + Publish a label
shell-publish-an-artist = + Publish an artist
shell-artists-on-this-label = Artists on this label
shell-no-artists-on-this-label = No artists on this label yet.
shell-sign-an-artist = + Sign an artist
shell-releases = Releases
shell-no-releases-on-this-page = No releases on this page.
shell-add-release = + Add release
shell-no-pages = no pages
shell-no-playlists = no playlists
shell-no-releases = no releases
shell-no-artist-yet = No artist yet
shell-no-curator-yet = No curator yet
shell-other-feeds = Other feeds
shell-podcasts = Podcasts
shell-no-artist-name = No artist name
shell-no-role = No role
shell-no-file-host = No file host
shell-same-name-as-these-releases = Same name as these releases
shell-needs-a-step-first = Needs a step first
shell-no-artist-page-that-studio = No artist page that Studio can write.
shell-make-an-artist-page = Make an Artist Page
shell-the-owner-of-each-release = The owner of each release from Music Index must confirm the link. Until then, apps show a claim.
shell-enter-a-name-to-search = Enter a name to search Music Index.
shell-same-artist-name = Same artist name
shell-in-your-collection = In your collection
shell-new-not-written = New, not written
shell-read-only = Read-only
shell-unknown-file-host = Unknown file host
shell-newest = Newest
shell-a-to-z = A to Z
shell-oldest = Oldest
shell-z-to-a = Z to A
shell-independent = Independent
shell-no-playlists-yet = No playlists yet.
shell-no-releases-yet = No releases yet.
shell-these-releases-have-no-artist = These releases have no artist page.
shell-these-playlists-have-no-curator = These playlists have no curator page.
shell-studio-edits-albums-playlists-and = Studio edits albums, playlists, and artist and label feeds. It shows only the facts of these feeds.
shell-you-can-add-these-feeds = You can add these feeds as read-only or connect their file host.
shell-playlist = Playlist
shell-album = Album
shell-ep = EP
shell-single = Single
shell-studio-found-these-roles =
    { $count ->
        [one] Studio found this role in the feed: { $label }.
       *[other] Studio found these roles in the feed: { $label }.
    }
shell-studio-found-these-roles-to-confirm =
    { $count ->
        [one] Studio found this role in the feed: { $label }. Select the roles to confirm them.
       *[other] Studio found these roles in the feed: { $label }. Select the roles to confirm them.
    }
shell-releases-keep-their-page =
    { $count ->
        [one] { $count } release keeps its { role-noun } page.
       *[other] { $count } releases keep their { role-noun } page.
    }
shell-count-tracks =
    { $count ->
        [one] { $count } track
       *[other] { $count } tracks
    }
shell-count-releases =
    { $count ->
        [one] { $count } release
       *[other] { $count } releases
    }
shell-count-pages =
    { $count ->
        [one] { $count } page
       *[other] { $count } pages
    }
shell-count-publishers =
    { $count ->
        [one] { $count } publisher
       *[other] { $count } publishers
    }
shell-count-labels =
    { $count ->
        [one] { $count } label
       *[other] { $count } labels
    }
shell-count-curators =
    { $count ->
        [one] { $count } curator
       *[other] { $count } curators
    }
shell-count-artists =
    { $count ->
        [one] { $count } artist
       *[other] { $count } artists
    }
shell-count-albums =
    { $count ->
        [one] { $count } album
       *[other] { $count } albums
    }
shell-count-eps =
    { $count ->
        [one] { $count } EP
       *[other] { $count } EPs
    }
shell-count-singles =
    { $count ->
        [one] { $count } single
       *[other] { $count } singles
    }
shell-count-playlists =
    { $count ->
        [one] { $count } playlist
       *[other] { $count } playlists
    }
shell-count-feeds =
    { $count ->
        [one] { $count } feed
       *[other] { $count } feeds
    }
shell-count-podcasts =
    { $count ->
        [one] { $count } podcast
       *[other] { $count } podcasts
    }
# The count of release types that the line does not name, for example "2 albums · 1 EP · 1 more".
shell-more-kinds = { $count } more
shell-the-file-host-has-no-file =
    { $kind ->
        [podcast] The file host has no file for this podcast yet.
        [playlist] The file host has no file for this playlist yet.
        [feed] The file host has no file for this feed yet.
       *[release] The file host has no file for this release yet.
    }
shell-this-feed-has-the-type = This feed has the type “{ $type }”. Studio edits albums, playlists, and artist and label feeds, so it shows only the facts of this feed.
shell-this-feed-has-no-type = This feed has no type. Studio edits albums, playlists, and artist and label feeds, so it shows only the facts of this feed.
shell-this-feed-has-the-tag = This feed has { $tag }. Studio reads only <podcast:medium>.
shell-this-line-has-the-tag = Line { $line } has { $tag }. Studio reads only <podcast:medium>.
shell-misspelled-tag = misspelled tag { $tag }
shell-head-read-only = read-only
shell-publishers = Publishers
shell-labels = Labels
shell-curators = Curators
shell-artists = Artists
shell-other-roles = Other roles
shell-independent-self-published = Independent, self-published
shell-independent-published-by = Independent, published by { $publishers }
shell-on-labels-self-published = On { $labels }, self-published
shell-on-labels-published-by = On { $labels }, published by { $publishers }
shell-published-by = Published by { $publishers }
shell-move-to-the-top = Move to the Top
shell-move-up = Move Up
shell-move-down = Move Down
shell-move-to-the-bottom = Move to the Bottom
shell-also-on = Also on { $names }
shell-also-published-by = Also published by { $names }
shell-artist-line = Artist: { $artist }
shell-curator-line = Curator: { $curator }
shell-does-not-list-it-yet = ⚠ { $title } does not list it yet
shell-count-not-written = { $count } not written
shell-studio-cannot-write-releases =
    { $count ->
        [one] Studio cannot write { $count } release of this group. That release stays here.
       *[other] Studio cannot write { $count } releases of this group. Those releases stay here.
    }
shell-the-owner-of-one-release = The owner of { $title } must confirm this link. Until then, apps show a claim.
shell-add-releases-to = Add releases to { $title }
shell-add-releases =
    { $count ->
        [one] Add { $count } Release
       *[other] Add { $count } Releases
    }
shell-the-selected-releases-go-on = The selected releases go on { $title }.
shell-all = All
shell-playlists = Playlists
shell-releases-have-no-artist =
    { $count ->
        [one] { $count } release has no artist yet.
       *[other] { $count } releases have no artist yet.
    }
shell-playlists-have-no-curator =
    { $count ->
        [one] { $count } playlist has no curator yet.
       *[other] { $count } playlists have no curator yet.
    }
shell-feeds-are-not-written =
    { $count ->
        [one] { $count } feed is not written.
       *[other] { $count } feeds are not written.
    }
shell-pages-and-releases-are-not-written =
    { $count ->
        [one] { $count } page or release is not written.
       *[other] { $count } pages and releases are not written.
    }
shell-feed-files-have-the-same-guid =
    { $count ->
        [one] { $count } feed file has the same GUID as another feed file.
       *[other] { $count } feed files have the same GUID as another feed file.
    }
shell-nothing-has = Nothing has “{ $search }”.
shell-not-written-count = Not written ({ $count })
shell-studio-can-read-these-feeds-only = { $service }: Studio can read these feeds only.

## signer.js

signer-the-signer-did-not-connect = The signer did not connect.
signer-scan-the-qr-code-with = Scan the QR code with your signer app. On a phone, open the link instead. Or paste a bunker address from your signer.
signer-connect = Connect
signer-bunker-address = Bunker address
signer-qr-code-of-the-signer = QR code of the signer link
signer-open-in-the-signer-app = Open in the Signer App
signer-connecting-to-the-signer = Connecting to the signer…
signer-stop = Stop
signer-close = Close
signer-try-again = Try Again

## signing.js

signing-the-signer-did-not-sign = The signer did not sign.
signing-the-signer-changed-an-event = The signer changed an event.
signing-connect-a-different-signer = Connect a Different Signer
signing-connect-a-signer = Connect a Signer
signing-studio-found-no-signer-this = Studio found no signer. This write needs your signer. Connect a signer first.
signing-your-signer-changed-an-event = Your signer changed an event. Studio wrote nothing.
signing-your-signer-did-not-sign = Your signer did not sign. Studio wrote nothing.
signing-the-plan-of-this-write = The plan of this write expired. Examine the changes again, then write.
signing-the-connected-signer-has-a = The connected signer has a different key than this file host. Studio asked for no signature. Connect the signer of the file host.
signing-no-signer-is-connected-connect = No signer is connected. Connect a signer, then write.
signing-the-signer-gave-no-answer = The signer gave no answer in time. Open the signer app and try again.
signing-studio-cannot-reach-the-relay = Studio cannot reach the relay of the signer. Try again later.
signing-the-signer-refused-the-request = The signer refused the request. Allow the request in the signer app and try again.
signing-the-signer-gave-an-answer = The signer gave an answer that Studio does not accept. Use a different signer.
signing-untitled-feed = Untitled feed
# `$written` is the list of the feeds that Studio wrote.
signing-studio-did-not-write =
    { $which ->
        [named] Your signer did not sign. Studio did not write “{ $title }”. Studio wrote: { $written }.
       *[this] Your signer did not sign. Studio did not write this feed. Studio wrote: { $written }.
    }
signing-this-write-signs-events =
    { $count ->
        [one] This write signs { $count } event with your signer.
       *[other] This write signs { $count } events with your signer.
    }
signing-signing-progress = Signing { $done } of { $total }…

## uiscale.js

uiscale-extra-small = Extra small
uiscale-small = Small
uiscale-medium = Medium
uiscale-large = Large
uiscale-extra-large = Extra large

## undonotice.js

undonotice-studio-could-not-undo-this = Studio could not undo this action.
undonotice-is-deleted = { $name } is deleted.
undonotice-is-removed = { $title } is removed from your collection.

## upload.js

upload-tracks-have-the-title =
    { $kind ->
        [episode] { $count } episodes have the title "{ $title }". Change the title of an episode after you add it.
       *[track] { $count } tracks have the title "{ $title }". Change the title of a track after the add.
    }

## values.js

values-not-set = Not set
values-type-a-whole-number-from = Type a whole number from 1 to 99.
values-split = Split
values-a-recipient-gets-its-shares = A recipient gets its shares divided by the total shares of the block.
values-split-as = Split as
values-shares-2 = Shares
values-percent = Percent
values-fee = Fee
values-remove = Remove
values-new-recipient = New recipient
values-wrong-address-type = Wrong address type
values-no-address = No address
values-give-a-split = Give a split.
values-one-recipient-gets-each-payment = One recipient gets each payment.
values-recipients = Recipients
values-no-recipients = No recipients.
values-fees = Fees
values-no-fees = No fees.
values-add-a-recipient = Add a recipient
values-close = Close
values-fill-this-recipient-from-a = Fill this recipient from a feed
values-this-feed-has-no-payment = This feed has no payment address.
values-change-the-address = Change the Address
values-add-a-recipient-2 = Add a Recipient
values-type = Type
values-name = Name
values-custom-key-optional = Custom key (optional)
values-account-optional = Account (optional)
values-the-account-on-that-node = The account on that node.
values-this-address-is-already-in = This address is already in this list.
values-loading-your-people = Loading your people…
values-use-this-address = Use This Address
values-add-the-recipient = Add the Recipient
values-added = Added
values-adding = Adding…
values-add-to-people = Add to People
values-feed = Feed
values-track = Track
values-copy-from-a-feed-on = Copy from a Feed on Music Index
values-cancel = Cancel
values-artist-or-feed-name = Artist or feed name
values-search-results = Search results
values-tracks = Tracks
values-this-feed-has-no-recipients = This feed has no recipients.
values-this-track-has-no-recipients = This track has no recipients.
values-payments = Payments
values-these-recipients-get-the-payments =
    { $kind ->
        [episode] These recipients get the payments for each episode that has no recipients of its own.
       *[track] These recipients get the payments for each track that has no recipients of its own.
    }
values-use-the-release-recipients =
    { $source ->
        [podcast] Use the Podcast Recipients
       *[release] Use the Release Recipients
    }
# A recipient and the percentage of the recipient.
values-part = { $name } { $percent }
values-part-fee = { $name } { $percent } (fee)
values-shares-list = Shares: { $list }
# The part of the legend that stands for $count more recipients.
values-more = { $count } more { $percent }
values-actions-for = Actions for { $name }
values-actions-for-recipient = Actions for recipient
values-percent-fee = { $percent } fee
values-of-this-block = { $percent } of this block
values-shares-of = { $shares } shares of { $total }
values-remove-name = Remove { $name }
values-remove-this-recipient = Remove this recipient
values-lnurl-address = LNURL address
values-node-address = Node address
values-fill-from-a-feed = Fill From a Feed
values-fill-the-form-from-a-feed = Fill the form from a feed.
values-copy-from-a-feed = Copy from a Feed
values-select-many-recipients = Select many recipients of a different feed.
values-your-people = Your people
values-payees-with-no-person = Payees with no person
values-recipient = Recipient
# The button that shows the selected recipients.
values-selected = { $count } Selected
values-song-payments =
    { $count ->
        [one] This payment block has { $count } song payment. Studio keeps it with no change.
       *[other] This payment block has { $count } song payments. Studio keeps them with no change.
    }
values-value-time-splits =
    { $count ->
        [one] This payment block has { $count } time split. Studio keeps it with no change.
       *[other] This payment block has { $count } time splits. Studio keeps them with no change.
    }
values-more-payment-blocks =
    { $count ->
        [one] This feed has { $count } more payment block here. Studio keeps it with no change.
       *[other] This feed has { $count } more payment blocks here. Studio keeps them with no change.
    }
values-uses-the-release-recipients =
    { $kind ->
        [episode] This episode uses the podcast recipients.
        [show] { $source ->
            [podcast] This show uses the podcast recipients.
           *[release] This show uses the release recipients.
        }
       *[track] This track uses the release recipients.
    }
values-give-this-track-its-own =
    { $kind ->
        [episode] Give This Episode Its Own Recipients
        [show] Give This Show Its Own Recipients
       *[track] Give This Track Its Own Recipients
    }
values-replace-the-release-recipients =
    { $kind ->
        [episode] These recipients replace the podcast recipients for this episode only.
        [show] { $source ->
            [podcast] These recipients replace the podcast recipients for this show only.
           *[release] These recipients replace the release recipients for this show only.
        }
       *[track] These recipients replace the release recipients for this track only.
    }

## vaultlock.js

vaultlock-never = Never
vaultlock-1-hour = 1 hour
vaultlock-unlock-with-the-recovery-key = Unlock with the Recovery Key
vaultlock-unlock = Unlock
vaultlock-use-the-passphrase = Use the Passphrase
vaultlock-lost-the-passphrase-use-the = Lost the passphrase? Use the Recovery Key
vaultlock-lost-both-make-a-new = Lost both? Make a New Vault
vaultlock-open-a-different-collection = Open a Different Collection
vaultlock-passphrase = Passphrase
vaultlock-change-the-passphrase = Change the Passphrase
vaultlock-recovery-key = Recovery key
vaultlock-the-vault-has-a-recovery = The vault has a recovery key.
vaultlock-the-vault-has-no-recovery = The vault has no recovery key.
vaultlock-make-a-new-recovery-key = Make a New Recovery Key
vaultlock-make-a-recovery-key = Make a Recovery Key
vaultlock-the-old-key-stops-working = The old key stops working.
vaultlock-studio-closes-the-vault = Studio closes the vault after this time with no use of a file host key. A longer time keeps the key in memory for longer.
vaultlock-the-keyring-keeps-a-key = With "Unlock on this computer", the keyring of this computer keeps a key that opens the vault. The passphrase still opens it on each computer.
vaultlock-minutes =
    { $count ->
        [one] { $count } minute
       *[other] { $count } minutes
    }
vaultlock-studio-could-not-open-the = Studio could not open the vault from the keyring of this computer. Enter the passphrase.

## welcome.js

welcome-welcome-to-studio = Welcome to Studio
welcome-studio-publishes-your-music-so = Studio publishes your music so that every music app can play it. What do you want to start with?
welcome-i-make-music = I make music
welcome-start-with-your-artist-page = Start with your artist page. Your releases go on it.
welcome-i-run-a-label = I run a label
welcome-start-with-your-label-page = Start with your label page. Your artists and releases go on it.
welcome-i-publish-music-for-other = I publish music for other artists
welcome-start-with-your-publisher-page = Start with your publisher page. The artists and labels that you publish go on it.
welcome-my-music-is-online-already = My music is online already
welcome-find-your-artist-or-releases = Find your artist or releases, and bring them into Studio.
welcome-moving-from-msp-2-0 = Moving from MSP 2.0?
welcome-import-the-backups = Import the Backups
welcome-moving-from-a-different-computer = Moving from a different computer or server?
welcome-import-an-account = Import an Account
welcome-for-a-site-with-no = For a site with no API, such as Bandzoogle. You upload each file, and Studio tells you which.
welcome-kept-for-7-days-pick = Kept for 7 days. Pick a real file host to keep your pages.
welcome-studio-cannot-make-the-guid = Studio cannot make the GUID yet. A GUID comes from the public address of the feed, and this file host has none. Studio sets the GUID when the feed gets a public address.
welcome-the-temporary-area-has-expired = The temporary area has expired. Move this feed to a real file host.
welcome-studio-cannot-make-the-address = Studio cannot make the address of this file yet. The address comes from the public address of the feed, and this file host has none. Studio sets the address when the feed gets a public address.
welcome-your-name = Your name
welcome-where-it-lives = Where it lives
welcome-your-artist-page = Your artist page
welcome-a-band-is-one-artist = A band is one artist. Add the members later, in People.
welcome-label-name = Label name
welcome-your-first-artist = Your first artist
welcome-your-label-page = Your label page
welcome-your-first-artist-or-label = Your first artist or label
welcome-your-publisher-page = Your publisher page
welcome-make-the-page = Make the Page
welcome-next = Next
welcome-try-it-here-temporary = Try it here (temporary)
welcome-upload-it-yourself = Upload it yourself
welcome-nostr-site-nsite = Nostr site (nsite)
welcome-a-site-on-nostr-its = A site on Nostr. Its pages and songs go to Blossom servers, signed with your Nostr key.
welcome-s3-or-cloudflare-r2 = S3 or Cloudflare R2
welcome-a-storage-bucket-at-amazon = A storage bucket at Amazon S3, Cloudflare R2 or a similar provider.
welcome-sftp-server = SFTP server
welcome-your-own-server-or-web = Your own server or web hosting account, which you reach with SFTP.
welcome-studio-found-this-address-from = Studio found this address from your releases.
welcome-studio-writes-your-pages-you = Studio writes your pages. You upload them to your site.
welcome-without-it-music-apps-cannot = Without it, music apps cannot find your songs, and Studio cannot check your upload.
welcome-who-do-you-publish-first = Who do you publish first?
welcome-their-page-goes-on-the = Their page goes on the same file host. Add more artists later.
welcome-their-page-goes-on-the-same = Their page goes on the same file host. Add more later.
welcome-release-folders = Release folders
welcome-feed-files = Feed files
welcome-files-moved = Files moved
welcome-add-a-release = Add a Release
welcome-untitled-feed = Untitled feed
welcome-add-your-first-release = Add your first release
welcome-drop-the-songs-in-studio = Drop the songs in. Studio reads their names and order, and makes the release page.
welcome-add-an-artist = Add an artist
welcome-make-a-page-for-an = Make a page for an artist on your label. Their releases go on it.
welcome-add-a-release-2 = Add a release
welcome-make-a-release-on-your = Make a release on your label. Drop the songs in.
welcome-make-a-page-for-an-artist = Make a page for an artist on your publisher page. Their releases go on it.
welcome-add-a-label = Add a label
welcome-make-a-page-for-a = Make a page for a label on your publisher page. Its artists go on it.
welcome-artist-name = Artist name
welcome-studio-does-not-keep-your =
    { $page ->
        [artist] Studio does not keep your music. It puts your artist page and your songs on a file host that you choose. You can move them later.
        [label] Studio does not keep your music. It puts your label page and your songs on a file host that you choose. You can move them later.
       *[publisher] Studio does not keep your music. It puts your publisher page and your songs on a file host that you choose. You can move them later.
    }
welcome-for-sites-with-no-api = For Bandzoogle, Squarespace, a hosting file manager or any site with no API
welcome-a-local-folder-and-sites = A local folder on this computer. For Bandzoogle, Squarespace, a hosting file manager or any site with no API
welcome-which-artist-releases-music-on = Which artist releases music on { $name }?

## writeresult.js

writeresult-written = Written
writeresult-listeners-cannot-get-it-yet = Listeners cannot get it yet.
writeresult-this-folder-has-no-public = This folder has no public address.
writeresult-this-file-host-gives-no = This file host gives no public address.
writeresult-untitled-feed = Untitled feed
writeresult-remove-from-collection = Remove from Collection
writeresult-discard-the-draft = Discard the Draft
writeresult-studio-could-not-discard-the = Studio could not discard the draft.
writeresult-write-to-the-folder = Write to the Folder
writeresult-is-written-to = { $title } is written to { $name }.
writeresult-a-link-is-written-on = A link is written on its two feeds.
# `$name` is `none` when the reviewed feed has no title.
writeresult-changes-the-role-of-on =
    { $name ->
        [none] Changes the role of this feed on { $title }.
       *[given] Changes the role of { $reviewed } on { $title }.
    }
# `$name` is `none` when the reviewed feed has no title.
writeresult-changes-the-role-of-the-link =
    { $name ->
        [none] Changes the role of the link to this feed on { $title }.
       *[given] Changes the role of the link to { $target } on { $title }.
    }
# `$name` is `none` when the reviewed feed has no title.
writeresult-adds-as-the-artist-or =
    { $name ->
        [none] Adds this feed as the artist or label of { $title }.
       *[given] Adds { $reviewed } as the artist or label of { $title }.
    }
# `$name` is `none` when the reviewed feed has no title.
writeresult-removes-from-the-artist-or =
    { $name ->
        [none] Removes this feed from the artist or label of { $title }.
       *[given] Removes { $reviewed } from the artist or label of { $title }.
    }
# `$name` is `none` when the reviewed feed has no title.
writeresult-adds-the-link-to-on =
    { $place ->
        [artist-page]
            { $name ->
                [none] Adds the link to this feed on the artist page.
               *[given] Adds the link to { $target } on the artist page.
            }
       *[feed]
            { $name ->
                [none] Adds the link to this feed on { $title }.
               *[given] Adds the link to { $target } on { $title }.
            }
    }
# `$name` is `none` when the reviewed feed has no title.
writeresult-removes-the-link-to-from =
    { $place ->
        [artist-page]
            { $name ->
                [none] Removes the link to this feed from the artist page.
               *[given] Removes the link to { $target } from the artist page.
            }
       *[feed]
            { $name ->
                [none] Removes the link to this feed from { $title }.
               *[given] Removes the link to { $target } from { $title }.
            }
    }
writeresult-also-write = Also write { $title }
# `$kind` is a code of `typeCode` in writeresult.js. A person feed has the code `person`.
writeresult-type-word =
    { $kind ->
        [release] Release
        [playlist] Playlist
        [podcast] Podcast
        [artist] Artist
        [label] Label
        [publisher] Publisher
        [curator] Curator
        [producer] Producer
        [host] Host
        [author] Author
        [network] Network
        [sponsor] Sponsor
       *[feed] Feed
    }
# `$kind` is a code of `typeCode` in writeresult.js. A person feed has the code `person`.
writeresult-discard-the =
    Discard the { $kind ->
        [release] Release
        [playlist] Playlist
        [podcast] Podcast
        [artist] Artist
        [label] Label
        [publisher] Publisher
        [curator] Curator
        [producer] Producer
        [host] Host
        [author] Author
        [network] Network
        [sponsor] Sponsor
       *[feed] Feed
    }…
writeresult-studio-could-not-write = Studio could not write { $title }.
writeresult-upload-number = Upload { $number }
writeresult-studio-writes-feeds-to-folder =
    { $count ->
        [one] Studio writes { $count } feed to a folder
       *[other] Studio writes { $count } feeds to a folder
    }

hostcard-replace = Replace…
confirms-replace-host-file = Replace { $name }?
confirms-replace-the-file = Replace the File
confirms-replace-host-users =
    { $count ->
        [one] { $count } feed uses this file:
       *[other] { $count } feeds use this file:
    }
confirms-replace-host-no-undo = This has no undo.
confirms-replace-host-same-address = Each feed gets the new file at the same address.
confirms-replace-host-apps = Apps can play the old file for some time.
confirms-replace-host-read-only = { $title } (Studio cannot write this feed)
confirms-replace-host-old = Old file
confirms-replace-host-new = New file
app-replacing-file-name = Studio is replacing { $name }.
app-host-file-replaced = Studio replaced the file.
app-host-file-replaced-write-feeds = Studio replaced the file. Use Review to write these feeds.

addfeeds-podcast = Podcast
addfeeds-podcast-name = Podcast name
addfeeds-make-the-podcast = Make the Podcast
addfeeds-making-the-podcast = Making the Podcast…
addfeeds-make-a-new-podcast = Make a new podcast
editor-categories = Categories
editor-category = Category
editor-subcategory = Subcategory
editor-no-subcategory = No subcategory
editor-select-a-category = Select a category
editor-add-a-category = Add a Category
editor-add-a-category-hint = Add a category for podcast directories.
editor-show-type = Show type
editor-no-episodes-yet = No episodes yet
editor-podcast-choices-error = Studio could not load the category and show type choices.
welcome-i-make-a-podcast = I make a podcast
welcome-make-a-podcast-draft = Start with your podcast page. Your episodes go on it.
podcast-value-from-feed = { $value } (from the feed)
