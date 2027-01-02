// The sequence, the tiers and the fields of the sections of each page
// (ADR 0376 items 61 to 66, ADR 0373). This list is the sequence of the pages. The
// functions have no Preact and no browser state. `editor.js` maps each ID to a
// render function.
import { countedPlaces, changeCount } from './changemark.js';
import { t } from './text.js';

// The file name for the messages. The text has no "ui" folder with slashes on
// both sides, because a Rust test reads such text as a served address.
const PAGES_FILE = 'crates/api/ui' + '/pages.js';

// The tiers, in their sequence (ADR 0376 item 61).
export const TIERS = ['identity', 'content', 'details', 'setup', 'limits'];

// Hide from apps belongs to the Feed section (ADR 0313 items 1 to 4).
const FEED_FIELDS = ['title', 'author', 'nostr', 'artwork', 'description', 'link', 'explicit'];

const PAGES = {
  album: ({ release = false } = {}) => [
    // A release keeps two groups before its Feed section (ADR 0313 item 2).
    { id: 'album', tier: 'identity', ...(release ? { groups: [
      { id: 'release', heading: t('pages-this-release'), fields: ['title', 'kind', 'artwork', 'description', 'link', 'explicit'] },
      { id: 'links', heading: t('pages-artist-and-label'), hint: t('pages-links-to-other-pages'), fields: ['release-credits'] },
    ] } : { fields: [...FEED_FIELDS] }) },
    { id: 'tracks', tier: 'content' },
    ...(release ? [] : [{ id: 'publishers', tier: 'details' }]),
    { id: 'feed', tier: 'setup', fields: release ? ['nostr', 'listing'] : ['listing'], rows: ['facts'] },
  ],
  podcast: () => [
    { id: 'channel', tier: 'identity', fields: ['title', 'author', 'artwork', 'description', 'link', 'categories', 'show-type', 'explicit'] },
    { id: 'episodes', tier: 'content', editable: true },
    { id: 'feed', tier: 'setup', fields: ['listing'], rows: ['facts'] },
  ],
  publisher: () => [
    // The role says what the page is, so it is first (ADR 0075 item 1, as
    // amended on 2026-11-02).
    { id: 'role', tier: 'identity' },
    { id: 'channel', tier: 'identity', fields: [...FEED_FIELDS] },
    { id: 'members', tier: 'details' },
    { id: 'feed', tier: 'setup', fields: ['listing'], rows: ['facts'] },
  ],
  playlist: () => [
    { id: 'channel', tier: 'identity', fields: [...FEED_FIELDS] },
    { id: 'publishers', tier: 'details' },
    { id: 'feed', tier: 'setup', fields: ['listing'], rows: ['facts'] },
  ],
  settings: ({ album = false, locked = null, changedPlaces } = {}) => [
    { id: 'language', tier: 'setup' },
    { id: 'keywords', tier: 'setup' },
    { id: 'owner', tier: 'setup' },
    ...(locked || changeCount('locked', changedPlaces) ? [{ id: 'locked', tier: 'setup' }] : []),
    ...(album ? [{ id: 'op3', tier: 'setup' }] : []),
    { id: 'editors', tier: 'setup' },
    { id: 'podroll', tier: 'limits' },
    { id: 'license', tier: 'limits' },
    { id: 'retire', tier: 'limits' },
  ],
  recipients: () => [
    { id: 'payments', tier: 'content' },
    { id: 'fundings', tier: 'details' },
  ],
  track: ({ kind = 'track' }) => [
    // Track details come before its files (ADR 0313 items 6 to 8).
    { id: 'track', tier: 'identity', tab: 'track', groups: [
      { id: 'track', heading: t('pages-this-track', { kind }), fields: ['title', 'artwork', 'description', 'pub_date', 'explicit'] },
      { id: 'files', heading: t('pages-files'), fields: ['audio', 'alternates'] },
    ] },
    { id: 'credits', tier: 'details', tab: 'credits' },
    { id: 'lyrics', tier: 'details', tab: 'lyrics' },
    { id: 'payments', tier: 'details', tab: 'payments' },
    { id: 'more', tier: 'setup', tab: 'more', rows: ['identity'] },
  ],
  hosts: () => [
    { id: 'cards', tier: 'identity' },
    { id: 'add', tier: 'content' },
  ],
  person: () => [
    { id: 'head', tier: 'identity' },
    { id: 'profile', tier: 'identity', tab: 'profile' },
    { id: 'summary', tier: 'identity', tab: 'profile' },
    // Linked pages give the suggestions below (ADR 0182 item 10).
    { id: 'member', tier: 'identity', tab: 'profile' },
    { id: 'person-feed', tier: 'identity', tab: 'feeds' },
    { id: 'new-credits', tier: 'identity', tab: 'feeds' },
    { id: 'credits', tier: 'identity', tab: 'feeds' },
    // Where the feeds pay and credit the person (ADR 0203 item 59).
    { id: 'where', tier: 'identity', tab: 'feeds' },
    { id: 'more', tier: 'content', tab: 'feeds' },
    { id: 'payment', tier: 'content', tab: 'payment' },
    { id: 'support', tier: 'details', tab: 'payment' },
    { id: 'change', tier: 'setup', tab: 'settings' },
    { id: 'delete', tier: 'limits', tab: 'settings' },
  ],
  'studio-settings': ({ server, holdAssets = true, collections = true }) => [
    { id: 'scale', tier: 'setup', tab: 'general' },
    { id: 'lock', tier: 'setup', tab: 'general' },
    // Only the desktop app has a window to close (ADR 0124 item 29).
    ...(server ? [] : [{ id: 'window', tier: 'setup', tab: 'general' }]),
    ...(server ? [{ id: 'account', tier: 'setup', tab: 'account' }] : []),
    { id: 'apps', tier: 'setup', tab: 'apps' },
    { id: 'nostr', tier: 'setup', tab: 'nostr' },
    { id: 'outside', tier: 'setup', tab: 'general' },
    { id: 'version', tier: 'setup', tab: 'general' },
    // The panel shows only in the desktop app (ADR 0149 item 5).
    ...(server || !collections ? [] : [{ id: 'collections', tier: 'setup', tab: 'data' }]),
    // A shell with no list of collections moves its data from here (ADR 0176
    // item 11). A server has "Export Account" in the Account panel (ADR 0262
    // item 3), and the desktop app has the export in "Collections".
    ...(server || collections ? [] : [{ id: 'move', tier: 'setup', tab: 'data' }]),
    // A server with `--hold-assets off` has no downloads into the library, so
    // the section "Files on this server" takes the place of the library
    // limits (ADR 0105 items 14 and 17).
    server && !holdAssets ? { id: 'files', tier: 'limits', tab: 'data' } : { id: 'library', tier: 'limits', tab: 'data' },
    ...(server && !holdAssets ? [] : [{ id: 'unused-folders', tier: 'limits', tab: 'data' }]),
  ],
};

// The sections of the page `name`, in their sequence. Each call gives a new
// copy, so a caller can change the copy. The page `studio-settings` leaves out
// `account` when `options.server` is false. It has `move` in the place of
// `collections` on the desktop when `options.collections` is false. It shows `files` in the place of
// `library` when `options.server` is true and `options.holdAssets` is false. The other pages ignore `options`.
export function pageSequence(name, options = {}) {
  return PAGES[name](options);
}

// The Settings tabs and their sections, in the sequence of ADR 0166 items 1
// and 2. Each section of `studio-settings` names its tab.
export function settingsTabs(options = {}) {
  const order = options.server ? ['general', 'account', 'nostr', 'apps', 'data'] : ['general', 'nostr', 'apps', 'data'];
  return sectionTabs('studio-settings', order, { general: t('pages-general'), account: t('pages-account'), nostr: 'Nostr', apps: t('pages-apps'), data: t('pages-data') }, options);
}

// The track tabs follow the sequence of pageSequence('track') (ADR 0281 item 1).
export function trackTabs({ kind = 'track' } = {}) {
  return sectionTabs('track', ['track', 'credits', 'lyrics', 'payments', 'more'],
    { track: t('pages-track', { kind }), credits: t('pages-credits'), lyrics: t('pages-lyrics', { kind }), payments: t('pages-payments'), more: t('pages-more') });
}

const TRACK_TAB_FIELDS = {
  title: 'track', enclosure: 'track', duration: 'track', alternate_enclosures: 'track', image: 'track', images: 'track', description: 'track',
  persons: 'credits', fundings: 'credits', transcripts: 'lyrics', values: 'payments',
  pub_date: 'track', explicit: 'track', season: 'more', itunes_season: 'more', episode: 'more', itunes_episode: 'more', itunes_episode_type: 'more', guid: 'more',
};

export function trackFieldTab(path) {
  return TRACK_TAB_FIELDS[path.split('/')[0]];
}

// The count of changed places of each track tab (ADR 0281 item 3, ADR 0301
// items 7 and 8). The core gives the changed places. A tab with no change is
// not in the map.
export function trackTabChangeCounts(changedPlaces, cid) {
  const prefix = `items/${cid}/`;
  const counts = new Map();
  const places = new Set(countedPlaces(changedPlaces));
  for (const path of places) {
    if (!path.startsWith(prefix)) continue;
    const tab = trackFieldTab(path.slice(prefix.length));
    if (tab) counts.set(tab, (counts.get(tab) || 0) + 1);
  }
  return counts;
}

// The tab of a feed page that edits each top-level field of the model
// (ADR 0301 item 7). A field that is not in this map is on the first tab.
// A field whose tab the page does not have is also on the first tab, for
// example `remote_items`, which a playlist edits on the tab "Tracks" and an
// album edits in the section "Publishers" of its first tab.
const FEED_TAB_FIELDS = {
  values: 'recipients',
  persons: 'credits', fundings: 'recipients', license: 'settings', podroll: 'settings',
  live_items: 'lives',
  remote_items: 'tracks',
  language: 'settings', keywords: 'settings', owner: 'settings', locked: 'settings', op3: 'settings',
  managing_editor: 'settings', web_master: 'settings',
};

export function feedFieldTab(path, pages) {
  const tab = FEED_TAB_FIELDS[path.split('/')[0]];
  return pages.includes(tab) ? tab : pages[0];
}

// The count of the changed places of the core on each tab of a feed page
// (ADR 0301 items 7 and 8). `pages` are the page IDs of the tabs, the first
// tab first. The tab "Files" edits no field of the model, so it has no count.
export function feedTabChangeCounts(changedPlaces, pages) {
  const counts = new Map();
  if (!pages || pages.length === 0) return counts;
  const places = new Set(countedPlaces(changedPlaces));
  for (const path of places) {
    const tab = feedFieldTab(path, pages);
    counts.set(tab, (counts.get(tab) || 0) + 1);
  }
  return counts;
}

// The tabs of the page `page` in the sequence `order`, each with its label
// and its sections. Each section names its tab, and the sections keep the
// sequence of the page. A section with no tab is not in a tab.
function sectionTabs(page, order, labels, options = {}) {
  const sections = pageSequence(page, options);
  return order.map((id) => ({ id, label: labels[id], sections: sections.filter((section) => section.tab === id) }));
}

// The tabs of the person page (ADR 0305 item 93). The head has no tab and
// shows above the tabs (item 10).
export function personTabs(options = {}) {
  return sectionTabs('person', ['profile', 'feeds', 'payment', 'settings'],
    { profile: t('pages-profile'), feeds: t('pages-credits'), payment: t('pages-payment'), settings: t('pages-settings') }, options);
}

// The names of the pages that `pageSequence` knows.
export function pageNames() {
  return Object.keys(PAGES);
}

// The error message for a list of sections of the page `page`, or `null`. A
// section needs a tier of `TIERS`, and the tiers do not go down (ADR 0376
// items 61 and 62).
export function tierError(page, sections) {
  let previous = null;
  for (const { id, tier } of sections) {
    const index = TIERS.indexOf(tier);
    if (index < 0) {
      return `ADR 0376 item 61: on the page ${page}, the section ${id} has the tier ${tier}, which is not a tier. Give the section a tier of ADR 0376 item 61, and put it after each section of a lower tier in ${PAGES_FILE}.`;
    }
    if (previous && index < TIERS.indexOf(previous)) {
      return `ADR 0376 item 62: on the page ${page}, the section ${id} (${tier}) comes after a section of the tier ${previous}. Give the section its tier of ADR 0376 item 61, and put it after each section of a lower tier in ${PAGES_FILE}.`;
    }
    previous = tier;
  }
  return null;
}
