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
