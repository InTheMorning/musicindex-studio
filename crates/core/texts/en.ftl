# The shown texts of the core and the API (musicindex ADR 0162).
# One message holds one sentence or one label.

# Names in place of a name or a title that is absent.
name-a-track = A track
name-the-feed = The feed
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
place-track = Track { $number } · { $title }
place-live-item = Live item · { $title }
place-credit = Credit
place-named-credit = Credit · { $name }
place-website = Website
place-cover-address = Cover image address
place-artwork = Artwork
place-image-address = Image address
place-track-image-address = Track image address
place-picture-address = Picture address
place-information-address = Information address
place-support-link = Support link
place-address = Address
place-license-address = License text address
place-audio-address = Audio file address
place-stream-address = Stream address
place-lyrics-address = Lyrics file address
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
reason-no-pub-date = Each app shows a different date, and the sequence of the tracks can change.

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
reason-unknown-fee-feed = The fee value is “{ $fee }”. Studio reads it as not a fee. Apps can read it in a different way.
reason-unknown-fee-track = The fee value of track { $number } “{ $title }” is “{ $fee }”. Studio reads it as not a fee. Apps can read it in a different way.
reason-unknown-fee-episode = The fee value of episode { $number } “{ $title }” is “{ $fee }”. Studio reads it as not a fee. Apps can read it in a different way.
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
title-missing-lyrics = { $name }: lyrics file is not on the file host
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
    [one] Its value block pays { $count } addresses that are not yours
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

# A role that a different page has. { $word } is the word of the role. { $role }
# is not shown, and it selects a form.
publisher-role-taken = { $release } already has the { $word } page { $page }.
publisher-role-change-in-release = Change it in the fields of the release.

# The Inbox: the ways to ask the other feed.
inbox-way-email = Email
inbox-way-website = Website
inbox-contact-no-address = The other feed has no address.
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
backup-list-limit = Studio found more than { $count } files. The backup has only the first { $count }.
backup-folders-not-read = { $count ->
    [one] Studio cannot read { $count } folder. The backup does not have the files in it.
   *[other] Studio cannot read { $count } folders. The backup does not have the files in them.
}

# A new folder for a folder file host: what the move does.
folder-move-no-files = The folder has no files. Nothing moves.
folder-move-files = Studio moves { $count } files to this folder. The public addresses stay the same.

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
