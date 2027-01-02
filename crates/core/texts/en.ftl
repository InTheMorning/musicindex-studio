# The shown texts of the core, the API and the desktop app (musicindex ADR 0162).
# One message holds one sentence or one label.

# Names in place of a name or a title that is absent.
name-a-track = A track
name-an-episode = An episode
name-a-live-show = A live show
name-the-feed = The feed
# A feed with no title, in a list of titles.
name-feed-id = feed { $id }
name-backup-file = backup file
name-this-recipient = This recipient
untitled-track = Untitled track
untitled-episode = Untitled episode
value-guid-not-known = not known
value-address-not-known = not known
untitled-feed = Untitled feed
name-this-release = This release
name-outside-studio = outside Studio

# Places of an address field or a Nostr key field (ADR 0245 item 3).
place-join = { $first } · { $second }
place-track =
    { $kind ->
        [episode] Episode · { $title }
       *[track] Track { $number } · { $title }
    }
place-live-item = Live item · { $title }
place-credit = Credit
place-named-credit = Credit · { $name }
place-website = Website
place-cover-address = Cover image address
place-artwork = Artwork
place-image-address = Image address
place-track-image-address =
    { $kind ->
        [episode] Episode image address
       *[track] Track image address
    }
place-picture-address = Picture address
place-information-address = Information address
place-support-link = Support link
place-address = Address
place-license-address = License text address
place-audio-address = Audio file address
place-stream-address = Stream address
place-lyrics-address =
    { $kind ->
        [episode] Transcript file address
       *[track] Lyrics file address
    }
place-link-address = Link address
place-nostr-key = Nostr key

# Feed check: the feed GUID and the links to other feeds.
title-guid-changed-outside = The GUID changed outside Studio
reason-guid-changed-outside = Studio knows this feed as { $known }. The hosted file now has { $read }. Payments from other music feeds that name { $known } stop. A second change has the same effect for feeds that name { $read }.
title-link-old-guid = A link to { $name } has an old GUID
reason-link-old-guid = The link names the GUID { $old }. The feed { $name } has the GUID { $guid }.
title-podroll-no-guid = Recommended music: entry { $number } has no feed GUID
reason-podroll-no-guid = Apps cannot find this entry.

# Feed check: the artist page and the publisher page.
title-no-artist-page = No artist page
title-no-publisher-page = This feed has no artist, label or publisher page.
reason-link-no-role = The link to { $title } has no role. Studio cannot write it before the link.
reason-link-no-role-read-only = The link to { $title } has no role.
reason-no-artist-page = This release has no artist page. Studio cannot write it before the link.
reason-no-artist-page-read-only = This release has no artist page.
reason-no-publisher-page = Studio cannot write it before the link.

# Feed check: the release.
title-no-tracks = No tracks
reason-no-tracks = Listeners have nothing to play.
title-no-cover = No cover image
reason-no-cover = Apps show a blank square in place of the cover.
title-no-recipient = No payment recipient
reason-no-recipient = Listeners cannot pay you.
title-no-language = No language
reason-no-language = Select the language of this feed.

# Feed check: the dates.
title-date-not-read = { $name } has a date Studio cannot read
reason-date-not-read = Studio cannot read { $date }.
title-build-date-not-read = The build date of the feed cannot be read
reason-build-date-not-read = Studio cannot read { $date }. The next write gives this feed a new build date.
title-no-pub-date = { $name } has no date
reason-no-pub-date =
    { $kind ->
        [episode] Apps can show different dates or change the sequence of the episodes.
       *[track] Each app shows a different date, and the sequence of the tracks can change.
    }

# Feed check: the tracks and the files.
title-no-audio-file = { $name } has no audio file
reason-no-audio-file = Listeners cannot play this track.
title-no-file-size = { $name } has no file size
reason-size-zero = The enclosure gives the size 0.
reason-size-absent = The enclosure gives no size.
title-wrong-file-size = { $name } has a wrong file size
reason-wrong-file-size = The enclosure gives the size { $size }. The host gives the size { $host }.
title-http-file = { $name } has an http file
title-http-image = The image has an http address
reason-https-same-file = The https address gives the same file.
title-no-duration = { $name } has no duration
reason-no-duration = Apps cannot show the length of this track.

# Feed check: the payment recipients.
title-wrong-address-type = { $name } has the wrong address type
reason-lnurl-address-in-node-type = { $address } is an LNURL address. The type is Node address.
reason-node-address-in-lnurl-type = { $address } is a Node address. The type is LNURL address.
title-unknown-fee = { $name } has an unknown fee value
title-bad-time-split =
    { $count ->
        [one] { $name } has { $count } defective time split
       *[other] { $name } has { $count } defective time splits
    }
reason-time-split =
    { $cause ->
        [start] { $split } needs a finite start time of 0 seconds or more.
        [duration] { $split } needs a finite duration of more than 0 seconds.
        [recipient] { $split } has no remote item and no recipient.
        [feed_guid] { $split } has a remote item with no feed GUID.
        [nested] { $split } contains a different time split.
       *[item_end] { $split } starts at or after the end of the item.
    }
name-time-split = The time split
name-time-split-with-start = The time split with start time “{ $start }”
reason-unknown-fee-feed = The fee value is “{ $fee }”. Studio reads it as not a fee. Apps can read it in a different way.
reason-unknown-fee-track = The fee value of track { $number } “{ $title }” is “{ $fee }”. Studio reads it as not a fee. Apps can read it in a different way.
reason-unknown-fee-episode = The fee value of the episode “{ $title }” is “{ $fee }”. Studio reads it as not a fee. Apps can use a different rule for this value.
reason-unknown-fee-live-show = The fee value of the live show “{ $title }” is “{ $fee }”. Studio reads it as not a fee. Apps can read it in a different way.

# Feed check: the addresses.
title-short-address = { $place } has an address that is not full
reason-short-address = { $value } has no https://. Studio cannot write it.
title-no-support-address = { $place } has no address
reason-no-support-address = A support link needs an address. Type the address, or remove the link.

# Feed check: the self link and the move.
title-no-self-link = No self link
reason-no-self-link = The feed does not state its address.
title-self-link-differs = The self link differs
reason-self-link-differs = The self link names { $link }. The public address is { $public }.
title-address-spelling = The address has a different spelling
reason-link-and-tag-spelling = The self link and the tag differ from the public address only in spelling.
reason-self-link-spelling = The self link differs from the public address only in spelling.
reason-tag-spelling = The tag differs from the public address only in spelling.
title-move-not-confirmed = The move is not confirmed
reason-move-not-confirmed = The tag names { $tag }. Studio read this chain of addresses. { $chain }

# Feed check: Music Index.
index-not-held = Music Index does not hold this feed yet.
index-not-held-hidden = Music Index does not hold this feed.
index-last-write-not-read = Music Index has not read your last write yet.
title-index-guid-changed = Music Index changed the GUID of this feed
reason-index-guid-changed = Music Index now holds this feed as { $new }. This draft has { $guid }.
title-index-address = Music Index has another address
reason-index-address = Music Index holds { $held }. The public address is { $public }.
title-copy-pays-others = A copy pays other people
reason-copy-pays-others = The copy at { $url } gives the same feed GUID. It has other payment recipients.
# The report that the user copies for the operator of Music Index.
copy-report =
    Feed GUID: { $guid }
    Public address of the feed: { $address }
    Copy URL: { $url }
    The copy gives the same feed GUID and has other payment recipients.

# Feed check: missing files.
title-missing-cover = The cover image is not on the file host
title-missing-audio = { $name }: audio file is not on the file host
title-missing-image = { $name }: image is not on the file host
title-missing-lyrics =
    { $kind ->
        [transcript] { $name }: transcript file is not on the file host
       *[lyrics] { $name }: lyrics file is not on the file host
    }
reason-missing-file = Not on the file host ({ $status })
reason-missing-file-planned = Studio uploads it with the next write.

# Feed check: pages that do not list a release.
name-page = Page { $id }
reason-page-does-not-list = { $page } does not list this release.
reason-page-shows-after-write = Apps show the release below { $page } only after a write of { $page }.

# Review.
value-yes = Yes
value-no = No
review-file-uploads = Studio uploads { $url } with this write.
review-file-missing = { $url } is not on the file host.
review-file-at-old-address = Music Index has this file at the old address. Apps can get an error until Music Index reads the changed feed.

# The Inbox: the sentence of one link. { $roles } is a list of role words.
inbox-release-names = { $release } names { $page }.
inbox-release-names-as = { $release } names { $page } as { $roles }.
inbox-page-lists = { $page } lists { $release }.
inbox-page-lists-as = { $page } lists { $release } as { $roles }.
inbox-person-feed-lists = The person feed of { $page } lists { $release }.
inbox-person-credit-links = The credit of { $page } on { $release } links to this person feed.
inbox-release-credits = { $release } credits { $name } with a link to this person feed.

# The Inbox: the kind of the other feed.
inbox-kind-person-feed = Person feed
inbox-kind-playlist = Playlist
inbox-kind-page = Page
inbox-kind-podcast = Podcast
inbox-kind-feed = Feed
inbox-summary-person-claim = Person feed → your release · credit

# The Inbox: the facts about the other feed.
inbox-fact-feed-on-host = Feed on { $host }.
inbox-fact-no-feed-on-that-host = You have no feed on that host.
inbox-fact-host-of-your-feeds = Feed on { $host }, the host of { $count } of your feeds
inbox-fact-nothing-in-common = No website, no Nostr key, no person in common with you
inbox-fact-nostr-key = Has a Nostr key of { $name } from your People list
inbox-fact-credit = Credits { $name } from your People list
inbox-fact-pays-others = { $count ->
    [one] Its value block pays { $count } address that is not yours
   *[other] Its value block pays { $count } addresses that are not yours
 }
inbox-fact-pays = Its value block pays { $names }

# The Inbox: the proof of a link.
inbox-proof-names-page = Its hosted file names your page.
inbox-proof-lists-release = Its hosted file lists your release.

# The Inbox: the effect of Accept. { $word } is the word of the role. { $role }
# is not shown, and it selects a form.
inbox-accept-page-lists = { $page } lists this release, and apps show { $page } as its { $word }.
inbox-accept-release-names = This release names { $page }, and apps show { $page } as its { $word }.
inbox-accept-condition = { $role ->
    [label] Accept only if { $page } released it.
    [hosting] Accept only if { $page } publishes it.
    [curator] Accept only if { $page } selected it.
    [producer] Accept only if { $page } produced it.
    [host] Accept only if { $page } hosts it.
    [author] Accept only if { $page } wrote it.
    [network] Accept only if it belongs to { $page }.
    [sponsor] Accept only if { $page } sponsors it.
   *[artist] Accept only if { $page } made it.
 }
inbox-accept-person = { $page } lists this release, and apps show the credit of { $page } as confirmed.
inbox-accept-person-condition = Accept only if this feed is the feed of the person that you credit.
inbox-no-payment-changes = No payment changes.

# The Inbox: the effect of Decline.
inbox-decline-nothing = Studio writes nothing.
inbox-decline-release-names = The release still names { $page }, but apps show it only as a claim.
inbox-decline-page-lists = { $page } still lists the release, but apps show it only as a claim.
inbox-decline-person-lists = The person feed still lists the release, but apps show it only as a claim.

# The Inbox: the cause of a row that Studio cannot accept or does not show.
inbox-cause-declined = Declined
inbox-cause-kept-guid = You keep the GUID
inbox-blocked-not-on-host = { $title } is not on a connected file host, so Studio cannot add the link.

# The Inbox: the ways to ask the other feed.
inbox-way-email = Email
inbox-way-website = Website
inbox-contact-no-address = The other feed has no address.
inbox-contact-not-read = Studio could not read the other feed.
inbox-contact-different-guid = The other feed has a different GUID.

# The Inbox: the cause when Studio cannot send by Nostr.
inbox-nostr-add-page = Add a publisher page to { $title } to send by Nostr.
inbox-nostr-page-outside = { $page } is not in Studio.
inbox-nostr-page-only = Studio sends by Nostr only from a publisher page in Studio.
inbox-nostr-unreadable = Studio cannot read the written copy of { $title }.
inbox-nostr-add-key = Add a Nostr key to { $title } to send by Nostr.
inbox-nostr-needs-secret = To send by Nostr, Studio needs the secret of { $key }.
inbox-nostr-add-secret = Add it to a file host, or connect a signer with that key.
inbox-nostr-no-relays = { $title } has no list of relays for messages, so Studio cannot send by Nostr.

# The stream check: why a stream is not live. { $error } and { $status } come
# from the stream server or from the network.
stream-no-answer-in-time = The stream server did not answer in { $seconds } seconds.
stream-no-bytes-left = The stream check has no bytes left to read.
stream-not-http = The stream address is not an http or https address.
stream-server-no-answer = The stream server did not answer: { $error }
stream-server-status = The stream server answered with status { $status }.
stream-server-stopped = The stream server stopped the answer: { $error }
stream-no-data = The stream server sent no data.
stream-variant-is-main = The variant playlist is a main playlist again.
stream-no-variant = The main playlist has no variant.
stream-variant-not-live = The main playlist answers, but its first variant { $variant } is not live. { $cause }
stream-end-list = The playlist has #EXT-X-ENDLIST, so it is a recording.
stream-no-segment = The playlist has no segment.
stream-playlist-too-large = Studio cannot read the complete playlist with this byte limit.
stream-web-page = The address gives a web page or a text, not a stream.
stream-file = The stream server sends a file with a length, not a live stream.
stream-not-audio = The stream server does not send audio.
stream-dash-recording = The DASH manifest is not dynamic, so it is a recording.
stream-not-checked-address = The stream check gave no answer.
stream-gives-no-answer = The stream gives no answer.
stream-cannot-go-live = Studio cannot go live, because the stream is not live: { $cause }

# Live shows: the check of the stream in Review.
stream-sent-no-answer = The stream server sent no answer.
stream-check-failed = Studio could not check the stream: { $cause }
stream-check-no-type = Studio could not check the stream: The stream server sent no type.
stream-type-mismatch = The feed gives { $feed }, but the stream server sends { $server }. Apps cannot play this stream.

# Live shows: the problems of a show.
live-add-socket-io = Podcasting 2.0 apps use only the Socket.IO address. Add it too.
live-music-index-form = This is not the Music Index address of a live show. It must end with /v1/liveitems/ and the event ID.
live-no-start = This show has no start time.
live-start-no-zone = The start time is not a time with a zone.
live-end-no-zone = The end time is not a time with a zone.
live-ends-before-start = The show ends before it starts.
live-ended-in-future = The show has ended, but its end time is in the future.
live-no-stream = This show has no stream address.
live-no-stream-type = Choose a stream type, or click Check to get the type from the stream server.
live-type-extension = The stream type { $type } does not agree with the stream address, which ends in .{ $extension }.
live-no-content-link = This show has no content link.
live-bad-status = This show has a status that is not pending, live or ended.
stream-type-warning = The stream server sends { $server }, but the stream type is { $current }.

# The test of a file host: the names of the checks.
host-check-signer = Signer
host-check-login = Login
host-check-write = Write
host-check-conditional-write = Conditional write
host-check-public-address = Public address
host-check-folder = Folder
host-check-blossom-server = Blossom server
host-check-relay = Relay
host-check-connect = Connect
host-check-host-key = Host key
host-check-delete = Delete
host-check-rename = Rename

# The test of a file host: the results of the checks.
host-result-probe-matches = The public file matches the probe file.
host-result-no-public-address = Music apps cannot find your songs.
host-result-different-bytes = The public file has different bytes.
host-result-http-status = The public address returned HTTP { $status }.
host-result-folder-exists = The folder exists.
host-result-probe-written = Studio wrote the probe file.
host-result-written-file-matches = The public file matches the written file.
host-result-after-first-write = Studio checks the public address after the first write.
host-result-answered = { $server } answered.
host-result-key-accepted = The bucket accepted the key.
host-result-conditions-refused = The bucket refused both incorrect conditions.
host-result-probe-deleted = Studio deleted the probe file.
host-result-probe-renamed = The server renamed the probe file.
host-result-connected = Studio connected to the server.
host-result-host-key-matches = The host key matches.
host-result-login-accepted = The server accepted the login.
host-result-vault-key-matches = The vault key matches the site key.
host-result-signer-key-matches = The signer key matches the site key.
host-result-probe-not-deleted = Studio could not delete the probe file. { $error }

# The test of a file host: the step that corrects a problem.
host-fix-enter-public-address = Enter the public address of the folder or bucket.
host-fix-check-public-file = Make sure the public address gives the file from this host.
host-fix-make-public = Make the bucket or folder public, or connect the custom domain to it.
host-fix-select-folder = Select a folder that Studio can use.
host-fix-allow-folder-write = Give Studio permission to write to the folder.
host-fix-allow-probe-delete = Give Studio permission to delete the probe file.
host-fix-write-feed-first = Write a feed to this host, then test again.
host-fix-check-blossom-server = Check the Blossom server address.
host-fix-enter-key = Enter the key of this file host.
host-fix-check-bucket-key = Check the bucket address and enter its access key.
host-fix-allow-key-write = Give the key permission to write to the bucket.
host-fix-use-conditional-writes = Use a bucket that supports conditional writes.
host-fix-allow-key-delete = Give the key permission to delete files from the bucket.
host-fix-allow-login-write = Give the login permission to write to the folder.
host-fix-use-posix-rename = Use an SFTP server that supports posix-rename.
host-fix-allow-login-delete = Give the login permission to delete files from the folder.
host-fix-check-server-address = Check the server address and port.
host-fix-compare-fingerprint = Compare the fingerprint with the fingerprint from your provider.
host-fix-check-login = Check the login method and its credentials.
host-fix-check-folder-path = Check the folder path and its permissions.
host-fix-connect-signer = Connect the signer for this site, then test again.
host-fix-check-relay = Check the relay address.

# The files of a file host: the result of the last upload check.
on-site-match = Match
on-site-not-at-address = Not at its address yet
on-site-not-checked = Not checked
on-site-different = Different on the site

# The backup of a file host: the warnings about the list of files.
backup-list-limit = { $count ->
    [one] Studio found more than { $count } file. The backup has only the first { $count }.
   *[other] Studio found more than { $count } files. The backup has only the first { $count }.
}
backup-folders-not-read = { $count ->
    [one] Studio cannot read { $count } folder. The backup does not have the files in it.
   *[other] Studio cannot read { $count } folders. The backup does not have the files in them.
}

# A new folder for a folder file host: what the move does.
folder-move-no-files = The folder has no files. Nothing moves.
folder-move-files = { $count ->
    [one] Studio moves { $count } file to this folder. The public address stays the same.
   *[other] Studio moves { $count } files to this folder. The public addresses stay the same.
}

# People: the markers of the pages of a person.
person-marker-label-page = Label page: { $title }
person-marker-artist-page = Artist page: { $title }
person-marker-link-label = { $title } has a label page. Link It
person-marker-link-artist = { $title } has an artist page. Link It
person-marker-feed = Person feed
person-marker-no-feed = No person feed

# The link state of a feed that Studio cannot read.
link-not-read = Not read
link-not-read-state = not read
link-not-read-role = { $role } · not read
link-not-read-help = Studio cannot read a copy of this feed.

# The person feed: the lines of the sheet. { $article } is not shown, and it
# selects a form.
person-write-new-feed = A new feed: { $name } (person)
person-write-releases = { $releases ->
    [one] { $releases } release: the credit of { $name } gets the address of the person feed. No split changes.
   *[other] { $releases } releases: the credit of { $name } gets the address of the person feed. No split changes.
}
person-write-page-new-credit = { $article ->
    [an] { $page }: { $name } as an { $role }
   *[a] { $page }: { $name } as a { $role }
}
person-write-page-credit = { $page }: the credit of { $name } gets the address of the person feed.

# The person feed: the statement of the user. The collection keeps it.
person-feed-confirmation = I am { $name }, or { $name } asked me to keep their feed.

# The page that lists a credit of the person.
person-source-person-feed = person feed
person-source-label-page = label page
person-source-artist-page = artist page

# The person feed: a new credit that the feed can list.
person-credit-row = { $release } credits { $name }
person-credit-row-role = { $release } credits { $name } as { $role }

# A feed with no title, in a list of the Catalog.
name-feed-number = Feed { $id }

# The Catalog: the place of a page or a release.
catalog-place-self-published = Self-published
catalog-place-published-by = Published by { $publishers }
catalog-place-independent-self = Independent, self-published
catalog-place-independent-published = Independent, published by { $publishers }
catalog-place-on-self = On { $labels }, self-published
catalog-place-on-published = On { $labels }, published by { $publishers }

# The release credits: what a change did.
release-page-artist = { $page } is now the artist of { $title }.
release-page-label = { $page } is now the label of { $title }.
release-page-publisher = { $page } is now the publisher of { $title }.
release-independent = { $title } is independent.
release-self-published = { $title } is self-published.
release-artist-unchanged = Each selected release is already on { $name }.
release-artist-added = { $count ->
    [one] { $count } release is now on { $name }.
   *[other] { $count } releases are now on { $name }.
}
release-alias-cleared = Release alias cleared.
release-other-pages-removed = Other linked pages removed.
release-not-written = Not written yet.

# The passphrase strength: the warning and the suggestions of zxcvbn.
passphrase-warning-straight-rows-of-keys-are-easy-to-guess = Straight rows of keys are easy to guess.
passphrase-warning-short-keyboard-patterns-are-easy-to-guess = Short keyboard patterns are easy to guess.
passphrase-warning-repeats-like-aaa-are-easy-to-guess = Repeats like "aaa" are easy to guess.
passphrase-warning-repeats-like-abc-abc-are-only-slightly-harder-to-guess = Repeats like "abcabcabc" are only slightly harder to guess than "abc".
passphrase-warning-this-is-a-top-ten-password = This is a top-10 common password.
passphrase-warning-this-is-a-top-hundred-password = This is a top-100 common password.
passphrase-warning-this-is-a-common-password = This is a very common password.
passphrase-warning-this-is-similar-to-a-commonly-used-password = This is similar to a commonly used password.
passphrase-warning-sequences-like-abc-are-easy-to-guess = Sequences like abc or 6543 are easy to guess.
passphrase-warning-recent-years-are-easy-to-guess = Recent years are easy to guess.
passphrase-warning-a-word-by-itself-is-easy-to-guess = A word by itself is easy to guess.
passphrase-warning-dates-are-often-easy-to-guess = Dates are often easy to guess.
passphrase-warning-names-and-surnames-by-themselves-are-easy-to-guess = Names and surnames by themselves are easy to guess.
passphrase-warning-common-names-and-surnames-are-easy-to-guess = Common names and surnames are easy to guess.
passphrase-suggestion-use-a-few-words-avoid-common-phrases = Use a few words, avoid common phrases.
passphrase-suggestion-no-need-for-symbols-digits-or-uppercase-letters = No need for symbols, digits, or uppercase letters.
passphrase-suggestion-add-another-word-or-two = Add another word or two. Uncommon words are better.
passphrase-suggestion-capitalization-doesnt-help-very-much = Capitalization doesn't help very much.
passphrase-suggestion-all-uppercase-is-almost-as-easy-to-guess-as-all-lowercase = All-uppercase is almost as easy to guess as all-lowercase.
passphrase-suggestion-reversed-words-arent-much-harder-to-guess = Reversed words aren't much harder to guess.
passphrase-suggestion-predictable-substitutions-dont-help-very-much = Predictable substitutions like '@' instead of 'a' don't help very much.
passphrase-suggestion-use-a-longer-keyboard-pattern-with-more-turns = Use a longer keyboard pattern with more turns.
passphrase-suggestion-avoid-repeated-words-and-characters = Avoid repeated words and characters.
passphrase-suggestion-avoid-sequences = Avoid sequences.
passphrase-suggestion-avoid-recent-years = Avoid recent years.
passphrase-suggestion-avoid-years-that-are-associated-with-you = Avoid years that are associated with you.
passphrase-suggestion-avoid-dates-and-years-that-are-associated-with-you = Avoid dates and years that are associated with you.

# The add of a feed: an address of the collection with a different GUID.
add-different-guid = { $url } is in the collection already with a different GUID.

## The errors of the API (musicindex ADR 0162 R-LANG-7).

# People.
error-person-name = A person needs a name. Type a name.
error-address-short = This address is not full. Use { $address }.
error-address-incorrect = This address is not correct. Type a full https:// address.
error-wallet-address = A wallet needs an address. Type the address.
error-wallet-of-person = { $name } has this wallet already.
error-key-npub = A Nostr key starts with npub1. Paste the full public key.
error-key-of-person = { $name } has this Nostr key already.
error-credit-name = A credit name needs a name. Type a name.
error-credit-name-of-person = { $name } has this credit name already.
error-credit-name-or-key = A credit name needs a name or a Nostr key.
error-credit-name-same = A different credit name has these values.
error-support-link = A support link starts with https:// or http://.
error-members-publisher = Only a publisher feed has members.
error-default-address = The default address must be an address of a wallet of the person.
error-value-two-sources = A person value cannot have both a page source and a profile source.
error-merge-same = A person cannot merge with the same person.
error-catalog-undo-not-last = Studio cannot undo this Catalog change, because it is not the last one. Open Review to check the changes.
error-merge-undo-changed = Studio cannot undo this merge, because a person changed after it.
error-no-removal = There is no recent removal to undo.
error-address-empty = The address is empty. Type the address.
error-no-keysend = The address has no keysend data.
error-no-keysend-lookup = This copy of Studio does not look up keysend addresses.
error-person-feed-first = Write the person feed of { $name } first.
error-person-feed-changed = The values of this person changed. Close this sheet and open it again.
error-person-feed-in-changes = This person feed is part of open changes. Discard those changes first.
error-profile-query = Type a key, a NIP-05 address or a name.
error-resolve-limit = Studio finds a maximum of { $max } keys in one request.
error-search-relay = The search relay must be empty, or start with wss:// or ws://.

# Recipients.
error-saved-recipient-address = A saved recipient needs an address.
error-recipient-type = The recipient needs a type.
error-recipient-no-node-key = The recipient has no node key.
error-lnaddress-form = Type the LNURL address as name@domain.

# File hosts.
error-host-in-use =
    { $count ->
        [one] { $count } feed uses the file host { $name }. Move it to a different file host first.
       *[other] { $count } feeds use the file host { $name }. Move them to a different file host first.
    }
error-host-name = Type a name for the file host.
error-host-written-feeds = Studio wrote feeds on this file host. Move them to a different file host before you remove its public address.
error-layout-public = Files on this host are public. Add a new file host to use a different layout.
error-layout-pattern = Studio did not find this folder pattern on the host.
error-public-key-length = The public key must have 64 hexadecimal characters.
error-public-key-form = The public key is not an npub or 64 hexadecimal characters.
error-public-key-empty = Type the public key.
error-secret-key-form = The secret key is not an nsec or 64 hexadecimal characters. Paste the secret key again.
error-secret-key-empty = Type the secret key.
error-secret-key-other = This secret key is not the key of the file host. Paste the key of the host.
error-server-missing = This file host needs one server. Add a server address.
error-server-address = A server address must start with http:// or https://.
error-relay-address = A relay address must start with ws:// or wss://.
error-relay-missing = This file host needs one relay. Add a relay address.
error-gateway = The gateway must be a host name.
error-site-name = The site name is not valid. Type a different name.
error-site-name-or-feed = Type a site name or select a feed.
error-site-feed-guid = The feed has no GUID, so Studio cannot make a site name. Type a site name.
error-url-host = The address has no host name. Type the full address.
error-s3-bucket-region = Type the bucket and the region.
error-s3-prefix = The prefix must be empty, or be a relative folder path that ends with /.
error-s3-endpoint = The endpoint is not a valid address.
error-s3-no-conditions = The provider does not refuse a conditional write, so Studio cannot write to it safely.
error-bucket-empty = Type the bucket.
error-access-key-empty = Type the access key.
error-private-key-empty = Type the private key.
error-password-empty = Type the password.
error-sftp-fields = Type the host, the user, the folder and the host key.
error-sftp-host-port = Type the host and the port.
error-sftp-empty = The host, the user and the folder must not be empty.
error-sftp-port = The port must not be 0.
error-sftp-no-rename = The server has no posix-rename, so Studio cannot write to it safely.
error-ssh-agent = The ssh-agent login is available only in the desktop app. Select a different login.
error-host-key-form = The host key must be a SHA256 fingerprint.
error-host-key-changed = The host key of the server changed: { $key }. Select Check the Connection in the menu of the file host, then accept the new key.
error-host-key-seen = The server gives the host key { $key }.
error-address-http-endpoint = The endpoint must start with http:// or https://.
error-address-http-public = The public address must start with http:// or https://.
error-address-host-public = The public address must have a host name.
error-final-address = Type the final public address first.
error-folder-address = Type the public address of the folder.
error-folder-full-path = Type the full path of the folder.
error-folder-not-found = { $path } is not a folder on this computer.
error-folder-host-only = Only a folder file host can change its folder.
error-upload-folder = The upload folder was not found.
error-temporary-expired = The temporary area has expired. Move this feed to a real file host.
error-temporary-host-expired = The temporary area has expired. Add a real file host and move your feeds to it.
error-path-of-feed = { $path } is the path of a feed on this file host.
error-path-other-file = { $path } is on this file host already, and Studio did not write it for this feed.
error-folder-move-failed = Studio could not move the files. Check the folder, then try again.
error-folder-unreadable = Studio cannot read this folder. Select a folder that you own.
error-folder-move-not-folder = The new path is not a folder. Select a different folder.
error-folder-move-contains = Select a different folder. The folders must not contain each other.
error-folder-move-different = The new folder has a different file: { $path }. Select a different folder.
error-folder-move-copy = The copy differs: { $path }. Try the folder change again.
error-folder-move-source = The source changed: { $path }. Try the folder change again.
error-folder-move-link = The path is a symbolic link: { $path }. Select a different folder.
error-folder-move-name = A file name is not UTF-8.
error-folder-move-kind = The path is not a regular file or folder: { $path }. Select a different folder.
error-same-host = Select feeds from the same file host.
error-no-host-for-address = No connected file host gives this address.

# Library.
error-collection-delete-open = Studio cannot delete the open collection. Open a different collection first.
error-collection-used = A different Studio uses this collection. Close that Studio, then try again.
error-collection-replace-open = Studio cannot replace the open collection.
error-collection-name-length = A name has 1 to { $max } characters.
error-collection-name-taken = A collection has this name. Type a different name.
error-collection-open = This collection is open.
error-collection-open-export = This collection is open. Use the export of the account.
error-collection-write-runs = A write runs. Copy the collection after the write.
error-folder-characters = Studio cannot use the characters in the folder path. Select a different folder.
error-library-folder = This folder is not valid. Select a folder inside the library folder.
error-library-set = Studio has a library folder already. This version cannot move the library.
error-library-unset = Studio has no library folder yet. Set one first.
error-no-library-folder = Select a library folder first.
error-release-folder-move = Studio cannot move the folder there. Give a folder path inside the library folder, such as Artist/Album.
error-no-change = The difference is no longer in the folder. Examine the library folder again.
error-assets-no-library-folder = This server has no library. The feed has no library folder.
error-download-limit = Each download limit must be more than 0 bytes.
error-backup-select = Select a backup folder.
error-backup-not-found = Studio cannot find the backup folder.
error-backup-not-folder = Select a folder for the backup.
error-backup-inside = Select a folder outside the collection, library and file host folders.

# Files.
error-audio-float = { $name } has a float sample format, which Studio does not convert. Export the file with 16-bit or 24-bit integer samples.
error-audio-bits-convert = { $name } has a { $bits }-bit integer sample format, which Studio does not convert. Export the file with 16-bit or 24-bit integer samples.
error-audio-bits-encode = { $name } has a { $bits }-bit integer sample format, which Studio does not encode. Export the file with 16-bit or 24-bit integer samples.
error-audio-channels = { $name } has { $channels } channels, which Studio does not encode to MP3. Export the file with one or two channels.
error-media-type = { $name } is not a media type that Studio accepts.
error-address-status = { $url } answered with HTTP status { $status }.
error-address-not-http = { $url } is not an http or https address. Type the full address.
error-address-not-image = { $url } did not answer with an image media type. Use the address of an image file.
error-index-holds-feed =
    { $state ->
        [not-yet] Music Index has this feed. Retire the feed, then wait until Music Index removes it.
        [other-guid] Music Index has this feed with a new GUID. Retire the feed with the new GUID first.
        [not-read] Studio could not read Music Index. Try again later.
       *[no-guid] The feed has no GUID, so Studio cannot find it in Music Index. Add a GUID, then try again.
    }
error-old-copy-kept = Studio keeps this copy. Use the feed page to remove it from the file host.
error-folder-holds-feed =
    { $count ->
        [one] This folder holds the feed file of { $title }. Use Move This Release… on the release page to move it.
       *[other] This folder holds the feed files of { $title }. Use Move This Release… on each release page to move them.
    }
error-file-no-record = { $path } has no library record for { $title }.
error-file-cannot-move = { $path } cannot move from its library record.
error-file-used = A feed uses a selected file. Remove its address from the feed first.
error-file-in-draft = The draft refers to this file. Remove the reference first.
error-file-missing = The file is missing.
error-file-nowhere = { $path } is not on this server and no file host has a copy.
error-feed-file-missing = The feed file is missing.
error-file-name = Give a file name, for example 01 Song.mp3.
error-no-source = { $path } has no copy on a file host and no address, so Studio cannot download it.
error-no-copy = No connected file host has a copy of the recorded bytes of { $path }.
error-library-no-bytes = The library has no file bytes.
error-path-used = { $path } is on the file host already, so Studio cannot move a file to it.
error-same-layout-path = Two files need the path { $path } in this layout. Select a different layout.
error-file-move-refused = Studio cannot move this file to that address.
error-upload-incomplete = Studio did not get the full file. Add the file again.
error-storage-full = This account has no more storage space on this server. Remove files that you do not need, then try again.
error-pending-file = The draft has a pending file at { $path } already.
error-files-gone = These files are not on the server any more: { $paths }. Add them again.
error-waiting-download = { $path } waits for the download of a file. Write the draft after the download is complete.

# Imports.
error-import-checked = The file is checked already. Start a new import.
error-import-check-first = Check the file first.
error-import-at-sign-up = A server account imports its data at sign-up.

# Publisher pages.
error-page-guid = A page needs a feed GUID. Type the GUID.
error-page-in-collection = The feed with GUID { $guid } is in the collection. Link it as a page of the collection.
error-other-not-release = The other feed is not a release.
error-not-publisher = This feed is not a publisher feed.
error-not-release = This feed is not an album or a playlist.
error-role-any = Select the artist, label or publisher role.
error-role-artist-label = Select the artist role or the label role.
# A role that a different page has. { $word } is the word of the role. { $role }
# is not shown, and it selects a form.
error-role-taken =
    { $role ->
        [artist] { $release } already has the artist page { $page }. Change it in the fields of the release.
        [label] { $release } already has the label page { $page }. Change it in the fields of the release.
       *[hosting] { $release } already has the publisher page { $page }. Change it in the fields of the release.
    }
error-artist-page = Select an artist page.
error-release-unread = Studio cannot read the feed at { $url }. Clear its check box, or try again later.
error-release-guid = Studio cannot add { $name }. Its feed has a different GUID than Music Index gives. Clear its check box.
error-release-type = Studio cannot add { $name }. Its feed does not have the type of a release. Clear its check box.
error-release-limit =
    { $count ->
        [one] Select a maximum of { $count } release from Music Index.
       *[other] Select a maximum of { $count } releases from Music Index.
    }
error-release-in-collection = { $title } is in your collection. Select it there.

# Others.
error-app-name = A connected app needs a name. Type a name.
error-address-fields = These address fields are not full http or https addresses: { $places }. Type the full address in each field.
error-support-link-empty = These support links have no address: { $places }. Type an address in each one.
error-release-no-folder = The feed has no folder.
error-no-draft = This feed has no draft.
error-draft-missing = The draft does not exist.
error-draft-changed = The page changed in a different place. Open the page again, then do the change again.
error-date-repair = This date repair does not apply to the draft.
error-repair-not-applicable = This repair does not apply to the draft.
error-no-public-address = The feed has no public address.
error-repair-no-guid = The feed has no GUID, so Studio cannot confirm its address.
error-repair-unread = Studio could not read { $address }, so it did not change the link.
error-repair-other-guid = The feed at { $address } has a different GUID, so Studio did not change the link.
error-repair-no-size = The host of { $url } gives no file size.
error-read-url = Studio could not read { $url }.
error-no-index-match = Music Index has no feed at { $address }.
error-index-no-feed = Music Index has no feed with GUID { $guid }.
error-index-no-track = Music Index has no track with GUID { $guid }.
error-hosted-guid = The hosted file of the release has a different GUID.
error-move-guid = The feed has a different GUID.
error-no-hosted-file = This feed has no file on its file host. You can remove it from the collection.
error-check-files = Check each file before you save the feed.
error-check-feed-file = Select Check after you upload the feed file.
error-search-field = { $text }
error-server-keeps-no-files = This server keeps no audio and no images. Use Studio on your computer to keep a library.
error-server-no-local-host = A local folder file host is not available on the server.
error-server-no-upload-folder = A server cannot use a desktop upload folder.
error-server-no-save = A server cannot save to a desktop upload folder.
error-server-one-library = The server has one library folder for each user.
error-server-no-picker = The desktop folder picker is not available.
error-server-no-folder-command = The desktop folder command is not available.
error-setting-not-saved = Studio could not save this setting.
error-signer-timeout = The signer gave no answer in time. Open the signer app and try again.
error-signer-relay = Studio cannot reach the relay of the signer. Try again later.
error-signer-address = The bunker address is not correct. Copy it from the signer app again.
error-signer-refused = The signer refused the request. Allow the request in the signer app and try again.
error-signer-answer = The signer gave an answer that Studio does not accept. Use a different signer.
error-signer-not-connected = No signer is connected. Connect a signer first.
error-vault-not-movable = Only passkeys open this vault, and a passkey does not work on a different server. Make a recovery key first.
error-vault-backup-exists = Wait one second, then try again.
error-lock-time = This server does not offer this time. Select a different time.
error-index-timeout = Music Index gave no answer in time. Try again.
error-feed-grant-feed = This feed cannot get a feed grant.
error-feed-grant-app = Select an active app.
error-feed-grant-exists = This app has a feed grant already.
error-keyring = Studio could not save a key in the keyring of this computer.
error-start-choice = This copy of Studio does not offer this start choice.
error-vault-exists = The vault exists already.

## The desktop app

# The tray menu.
desktop-tray-open = Open Studio
desktop-tray-quit = Quit

# The question at the first close of the window. Its buttons are
# desktop-close-keep, desktop-close-quit and desktop-cancel. The app compares
# the words, thus the three must be different.
desktop-close-title = Keep Studio running in the tray?
desktop-close-message = A connected app can only write while Studio runs. You can change this in Settings.
desktop-close-keep = Keep in Tray
desktop-close-quit = Quit on Close

# The title of the dialog at "Quit". It counts the writes, the uploads, or the
# two.
desktop-quit-title-writes = { $writes ->
    [one] Studio Is Writing { $writes } Feed
   *[other] Studio Is Writing { $writes } Feeds
 }
desktop-quit-title-uploads = { $uploads ->
    [one] Studio Is Receiving { $uploads } Music File
   *[other] Studio Is Receiving { $uploads } Music Files
 }
desktop-quit-title-both = Studio Is Writing { $writes ->
    [one] { $writes } Feed
   *[other] { $writes } Feeds
 } And Receiving { $uploads ->
    [one] { $uploads } Music File
   *[other] { $uploads } Music Files
 }
desktop-quit-title-working = Studio Is Working

# The dialog at "Quit", and the tray menu during the wait.
desktop-quit-message = If you quit now, the write stops. You then must do the write again.
desktop-quit-after-write = Quit After Write
desktop-quit-now = Quit Now
desktop-quit-waiting = Quits after the write…
desktop-cancel = Cancel

# The same words when the quit opens a different collection.
desktop-open-message = If you open the collection now, the write stops. You then must do the write again.
desktop-open-after-write = Open After Write
desktop-open-now = Open Now
desktop-open-waiting = Opens the collection after the write…

# Start errors. { $cause } is the English text of the error.
desktop-start-no-data-folder = Studio could not start. The system has no application data folder.
desktop-start-running = Studio is already running.
desktop-start-failed = Studio could not start. { $cause }

# A link that no program of the system can open. { $address } is the address.
desktop-link-not-opened =
    Studio could not open this address in your browser:
    { $address }

    On Linux, Studio uses the program xdg-open for links. Install the package xdg-utils, then try again.

# A download.
desktop-download-failed = The download of the file did not complete.

# The two names that Studio gives without a question to the user.
name-main-collection = Main collection
name-temporary-area = Temporary area

error-host-replacement-changed = The file or its feed references changed. Review the replacement again.
error-host-replacement-local-file = Studio could not prepare or save a local file for the replacement.
error-host-replacement-extension = Select a file with the same extension as the file on the host.
error-host-replacement-size = A replacement file can have a maximum size of 1 GiB.
error-host-replacement-path-case = Use the file path on the host, { $path }. Keep the same letter case.
error-host-replacement-path-missing = The file host has no file at { $path }.
error-host-replacement-media-type = Select a file with the same media type as the file on the host.
error-host-replacement-enclosure-type = Select an audio or video file for this enclosure.
error-host-replacement-feed-file = Use Review to change a feed file.
error-host-replacement-pending = Check the pending file operations for this file in { $title }.
error-host-replacement-facts = Studio cannot read the new file facts. Select a different file.
error-host-replacement-incomplete = The file host can have the new file. Replace the file again with the same file to complete the change.
error-host-replacement-confirmation = Confirm the replacement before you write the file.
error-host-replacement-event = Studio cannot read a signed event for the replacement.
error-host-replacement-lock = Studio could not start the replacement.
error-host-replacement-running = Wait until Studio completes the replacement.

error-check-no-such-finding = The check has no single matching finding. Check again.

error-episode-identity = Use a different GUID for a new episode.
error-episode-sequence = You cannot change the sequence of existing podcast episodes.
error-episode-number = Enter a whole episode number of 1 or more.
error-season-number = Enter a whole season number of 1 or more.
error-episode-type = Select Full episode, Trailer, or Bonus.

podcast-show-type-name =
    { $value ->
        [episodic] Episodic
        [serial] Serial
       *[other] { $value }
    }

podcast-category-name =
    { $key ->
        [arts] Arts
        [books] Books
        [design] Design
        [fashion-beauty] Fashion & Beauty
        [food] Food
        [performing-arts] Performing Arts
        [visual-arts] Visual Arts
        [business] Business
        [careers] Careers
        [entrepreneurship] Entrepreneurship
        [investing] Investing
        [management] Management
        [marketing] Marketing
        [non-profit] Non-Profit
        [comedy] Comedy
        [comedy-interviews] Comedy Interviews
        [improv] Improv
        [stand-up] Stand-Up
        [education] Education
        [courses] Courses
        [how-to] How To
        [language-learning] Language Learning
        [self-improvement] Self-Improvement
        [fiction] Fiction
        [comedy-fiction] Comedy Fiction
        [drama] Drama
        [science-fiction] Science Fiction
        [government] Government
        [history] History
        [health-fitness] Health & Fitness
        [alternative-health] Alternative Health
        [fitness] Fitness
        [medicine] Medicine
        [mental-health] Mental Health
        [nutrition] Nutrition
        [sexuality] Sexuality
        [kids-family] Kids & Family
        [education-for-kids] Education for Kids
        [parenting] Parenting
        [pets-animals] Pets & Animals
        [stories-for-kids] Stories for Kids
        [leisure] Leisure
        [animation-manga] Animation & Manga
        [automotive] Automotive
        [aviation] Aviation
        [crafts] Crafts
        [games] Games
        [hobbies] Hobbies
        [home-garden] Home & Garden
        [video-games] Video Games
        [music] Music
        [music-commentary] Music Commentary
        [music-history] Music History
        [music-interviews] Music Interviews
        [news] News
        [business-news] Business News
        [daily-news] Daily News
        [entertainment-news] Entertainment News
        [news-commentary] News Commentary
        [politics] Politics
        [sports-news] Sports News
        [tech-news] Tech News
        [religion-spirituality] Religion & Spirituality
        [buddhism] Buddhism
        [christianity] Christianity
        [hinduism] Hinduism
        [islam] Islam
        [judaism] Judaism
        [religion] Religion
        [spirituality] Spirituality
        [science] Science
        [astronomy] Astronomy
        [chemistry] Chemistry
        [earth-sciences] Earth Sciences
        [life-sciences] Life Sciences
        [mathematics] Mathematics
        [natural-sciences] Natural Sciences
        [nature] Nature
        [physics] Physics
        [social-sciences] Social Sciences
        [society-culture] Society & Culture
        [documentary] Documentary
        [personal-journals] Personal Journals
        [philosophy] Philosophy
        [places-travel] Places & Travel
        [relationships] Relationships
        [sports] Sports
        [baseball] Baseball
        [basketball] Basketball
        [cricket] Cricket
        [fantasy-sports] Fantasy Sports
        [football] American Football
        [golf] Golf
        [hockey] Hockey
        [rugby] Rugby
        [running] Running
        [soccer] Football (Soccer)
        [swimming] Swimming
        [tennis] Tennis
        [volleyball] Volleyball
        [wilderness] Wilderness
        [wrestling] Wrestling
        [technology] Technology
        [true-crime] True Crime
        [tv-film] TV & Film
        [after-shows] After Shows
        [film-history] Film History
        [film-interviews] Film Interviews
        [film-reviews] Film Reviews
        [tv-reviews] TV Reviews
       *[other] { $value }
    }

error-new-feed-medium = Select music, publisher, musicL, or podcast.
error-podcast-name-author = Enter the podcast name and author.
error-podcast-copy = Studio cannot copy a feed to a new podcast.
