// The words for a feed that Studio could not read. The core gives the kind,
// and the UI gives the words, because a message never shows the raw text of
// a library (musicindex ADR 0085 R-MSG-1). It has no Preact and no browser
// state, so that the Node tests can examine it (ADR 0042).

import { t } from './text.js';

// The text of each kind. It says what failed and what the user can do
// (R-MSG-1 item 2). `site` is the host of the address.
export const FAIL_TEXT = {
  not_a_feed: () => t('failures-the-address-gives-a-page'),
  gone: () => t('failures-the-address-gives-no-file'),
  server_error: () => t('failures-the-site-gave-an-error'),
  unreachable: () => t('failures-studio-could-not-connect-to'),
  not_public: (site) => (site
    ? t('failures-studio-cannot-connect-to-the-site', { site })
    : t('failures-studio-cannot-connect-to-this')),
  too_large: () => t('failures-the-file-is-too-large'),
  invalid_address: () => t('failures-the-address-is-not-a'),
  unknown_guid: () => t('failures-music-index-does-not-know'),
  index_unreachable: () => t('failures-studio-could-not-get-the'),
  bad_backup: () => t('failures-the-file-is-not-an'),
};

// The host of an address, or null.
export function hostOf(address) {
  try {
    return new URL(address).host || null;
  } catch {
    return null;
  }
}

// One line for a failure: the name of the feed, its site and the text.
// The name is the title, or else the address, or else the source.
export function failedLine(failed) {
  const site = hostOf(failed.url || failed.source);
  const text = (FAIL_TEXT[failed.kind] || (() => t('failures-studio-could-not-read-the')))(site);
  return { name: failed.title || failed.url || failed.source, site, text };
}
