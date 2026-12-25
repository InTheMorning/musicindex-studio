// The display of the facts of a feed (ADR 0042). This module has no Preact and
// no browser state. The Node tests in `ui-tests/feedfacts.test.mjs` examine it.

import { t } from './text.js';

export function lockLine(locked) {
  return (locked.value || '').trim().toLowerCase() === 'yes'
    ? t('feedfacts-this-feed-asks-other-platforms')
    : t('feedfacts-this-feed-has-a-lock');
}

// A version marker of a file host, in a short form. An S3 or R2 ETag has
// quote marks, and a weak ETag also has a prefix.
export function versionLabel(version) {
  return String(version).replace(/^W\//, '').replaceAll('"', '').slice(0, 19);
}

// An address with a space (ADR 0023 item 9). The core makes the correction.
export const hasSpace = (url) => typeof url === 'string' && url.includes(' ');

// The notice at the top of a list of releases, for `count` such addresses.
export function spaceNotice(count) {
  return count === 1
    ? { text: t('feedfacts-1-address-has-a-space'), action: t('feedfacts-correct-the-address') }
    : { text: `${count} addresses have a space. Apps can fail on them.`, action: `Correct All ${count}` };
}

// The tag `itunes:new-feed-url` of the feed file, for the Feed facts and the
// Files page (ADR 0021 item 4). The core compares the tag with the public
// address, and `address_differences` gives the result.
export function newFeedAddress(feed) {
  if (!feed.new_feed_url) return null;
  const elsewhere = (feed.address_differences || []).some((d) => d.source === 'new_feed_url');
  return {
    url: feed.new_feed_url,
    note: !elsewhere && feed.public_url ? t('feedfacts-this-is-the-address-of') : null,
  };
}

// The Files page line for a new `itunes:new-feed-url` value (ADR 0184 items 1 and 2).
export function newFeedAddressLine(files) {
  return files?.new_feed_address_is_new ? files.new_feed_url : null;
}

// The row of the release folder in the section "On this computer" of the
// Files page (ADR 0180 item 4). `files` is the answer of the Files route. A
// server that holds no assets gives no folder, so no row.
export function libraryFolderRow(files) {
  if (!files || files.library_folder == null) return null;
  return { path: files.library_folder };
}
