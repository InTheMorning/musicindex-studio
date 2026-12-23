> Archived: superseded by [ADR 0371](../../adr/0371-tracks-audio-files-and-dates.md) on 2026-12-23. ADR 0371 restates each live rule of this ADR, and its item map gives the new item of each old item.

# ADR 0023: Web Addresses And The Facts Of An Audio File

- Status: Superseded by ADR 0371
- Date: 2026-10-22
- Owner: operator
- Changed by: [ADR 0372](../../adr/0372-artwork-and-file-fields.md) item 1, on 2026-12-23. It restates the change of the archived [ADR 0060](0060-the-album-cover-keeps-the-form-of-its-feed.md) item 1 adds the `url` of the channel RSS `<image>` to the address fields of item 1.
- Changed by: [ADR 0073](0073-the-add-pages-ask-one-question-at-a-time.md) item 14 shows the facts that Studio found in a closed row "Properties" (item 6).
- Changed by: [ADR 0245](../../adr/0245-review-repairs-short-addresses-and-offers-the-people-values.md) items 1 to 9, on 2026-11-22. Items 1, 3 and 4: a person value is an address field, and an address with no scheme gets the repair **Add https://** before the write.

## Context

On 2026-10-22 the operator did the first visual check of the album editor (task 011). The draft got `url="none"`, `href="www.example.com"` and `url="www.google.com/example"`. Studio saved them with no warning. A listener app cannot open these addresses.

In the same check, the operator added a track with only its audio address. The new `enclosure` had no `length` and no `type`. RSS 2.0 requires the two attributes, and apps and indexes can refuse an enclosure without them.

Studio does not host files ([ADR 0299](../../adr/0299-feed-moves-and-retirement.md) item 1). The host of the audio file knows its size and its media type.

## Decision

### Web Addresses

1. These model fields are address fields:
   - the channel `link`, the `href` of `itunes:image`, the `href` of each `podcast:image`, and the `url` of `podcast:license`.
   - the `img` and the `href` of each `podcast:person`, and the `url` of each `podcast:funding`, in the channel and in each item.
   - for each item: the `url` of `enclosure`, the `href` of `itunes:image`, the `href` of each `podcast:image`, the `url` of each `podcast:transcript`, and the `url` of `podcast:license`.
2. An address is correct when it starts with `http://` or `https://`, has a host name, and contains no space. An empty field is no address.
3. The core refuses a write when an address field of the draft is not correct. This includes a field that the user did not change. The error names each field.
4. A draft with an incorrect address saves. The API gives each incorrect field with the draft. The UI shows red text below the field, with the `--error` token ([ADR 0362](../../adr/0362-vault-and-keys.md)), and does not offer the write.

### The Facts Of An Audio File

5. When the user adds a track, Studio asks the host of the audio file for its size and its media type. Studio sends a `HEAD` request and reads `Content-Length` and `Content-Type`. When the response has no length, Studio sends a `GET` with `Range: bytes=0-0` and reads the total size from `Content-Range`. Studio follows redirects and does not read the full file.
6. The add form shows the size and the type that Studio found. The user can change them. When the host does not give them, the user types them. [ADR 0212](../../adr/0212-the-add-pages.md) item 18 shows the found facts in a closed row "Properties".
7. The add form adds a track only with an address, a size in bytes and a media type.
8. A request encodes each space of its address as `%20`, so Studio can read a feed or a file with such an address. The request changes no text: the feed and the collection keep the address of the source. Item 2 still gives a space as not correct in an address field. The operator added this item on 2026-11-05.
9. A list of the releases of a feed names each address with a space. One button corrects each of them to `%20` in the draft, through the core, and the user reviews the change. Studio makes no such change without that button. A release row matches a feed by its GUID or by its exact address. The operator selected this form on 2026-11-05.

## Evidence

On 2026-10-22 the agent examined the address fields of the 25 feeds in the test corpus. Of 1263 addresses, 2 were not correct. The two are the channel `link` of one MSP 2.0 publisher feed: `strangeloveofmusic.wixsite.com/strangelove`, with no scheme. With item 3, Studio cannot write that feed until the user corrects its link.

## Alternatives Considered

- Warn and do not stop the write. Rejected by the operator: an incorrect address reaches listeners when the user does not see the warning.
- Examine only the fields that the user changed. Rejected: the rule then depends on the edit history, and an incorrect address in the live file stays.
- The user types the size and the type of each new track. Rejected by the operator: the host knows them, and a typed size can be incorrect.
- Add a track with only its address, and show a warning. Rejected: RSS 2.0 requires the two attributes.

## Consequences

- A feed with an incorrect address in the live file needs a correction before its first write through Studio.
- The server shell must refuse audio addresses in private networks, as it must for discovery (the Server Shell phase).
- Some hosts do not answer a `HEAD` request or a range request. The user then types the size and the type.

## Invariants

- No write occurs when an address field of the draft is not a correct `http` or `https` address.
- A track that the editor adds has an enclosure with a `url`, a `length` and a `type`.
