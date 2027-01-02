// The shell models (ADR 0042). This file imports only model modules.
// It holds the logic
// of the left panel, of the Releases list and of the navigation. The
// components in `app.js` and `editor.js` use these functions. The Node tests
// in `crates/api/ui-tests/` examine them.
import { displayDate } from './datetime.js';
import { liveKey, isLiveItem, statusLabel } from './live.js';
import { pageSequence } from './pages.js';
import { coverOf } from './cover.js';
import { moveAmong, moveTo } from './order.js';
import { compareKeys, foldMatchText, headingLetter, orderKey, sortKey } from './name-keys.mjs';
import { catalogChangeCount, catalogRowMenu } from './movepages.js';
import { writableIds } from './recipients.js';
import { cannotOpen, OPEN_ERRORS } from './errors.js';
import { hasSpace } from './feedfacts.js';
import { searchFeedTitle } from './addfeeds.js';
import { nameList, t } from './text.js';

// The nine roles of a publisher feed, in the sequence of musicindex ADR
// 0081 R-CURATOR-1 item 1 (ADR 0083 item 1).
export const ROLES = ['artist', 'label', 'hosting', 'curator', 'producer', 'host', 'author', 'network', 'sponsor'];

// The first-class roles, which the Role menu and the form of a new
// publisher feed offer (musicindex ADR 0097 R-ROLE-2, ADR 0083 items 2
// and 3).
export const FIRST_CLASS_ROLES = ['artist', 'label', 'hosting'];

// The word of a role, for example "Artist".
export const roleWord = (role) => ROLES.includes(role) ? t('role-word', { role }) : role.charAt(0).toUpperCase() + role.slice(1);

export function hasRole(feed) {
  return (feed.publisher_roles || []).length > 0 || (feed.other_roles || []).length > 0;
}

// The Role hint uses the states and label from the feed list.
export function roleHint(feed, readOnly = false) {
  const count = (feed.publisher_roles || []).length + (feed.other_roles || []).length;
  if (!feed.role_kind || count === 0) return null;
  if (feed.roles_linked) return t('shell-the-feed-and-its-releases');
  if (feed.roles_confirmed) return null;
  const values = { count, label: feed.role_kind.label };
  return readOnly ? t('shell-studio-found-these-roles', values) : t('shell-studio-found-these-roles-to-confirm', values);
}

// The folds after a change of the Role field: each role that some releases
// keep on a different page, with the titles of those releases (ADR 0257
// item 10a). `kept` is `kept_role_releases` of the response.
export function keptRoleFolds(kept) {
  return ROLES.filter((role) => (kept?.[role] || []).length > 0).map((role) => {
    const releases = kept[role];
    return {
      summary: t('shell-releases-keep-their-page', { count: releases.length, role }),
      names: releases.map((release) => release.title || t('shell-untitled-release')),
    };
  });
}

// The label and dot of a medium without a role set.
export function mediumKind(medium) {
  switch ((medium || '').toLowerCase()) {
    case 'publisher': return { dot: 'feed hollow', label: t('shell-feed') };
    case 'musicl': return { dot: 'playlist', label: t('shell-playlist') };
    case 'music': return { dot: 'feed', label: null };
    case 'person': return { dot: 'person', label: t('shell-person-feed') };
    case 'podcast': return { dot: 'feed hollow', label: t('shell-podcast') };
    default: return { dot: 'feed', label: t('shell-feed') };
  }
}

// The check boxes show the known roles first.
export function linkRoleChoices(pageRoles, otherRoles, linkRoles = []) {
  const known = ROLES.filter((role) => (pageRoles || []).includes(role))
    .map((role) => ({ role, label: roleWord(role) }));
  return [
    ...known.map((entry) => ({ ...entry, checked: linkRoles.includes(entry.role) })),
    ...(otherRoles || []).map((entry) => ({ ...entry, checked: linkRoles.includes(entry.role), other: true })),
  ];
}

// The kind of a feed of the collection or of a discovery. The user confirms
// a set of roles, or the core finds the first role on the two sides of a
// link (ADR 0082 item 5, ADR 0087 item 2).
export function feedKind(feed) {
  const hasLinks = ['release_ids', 'parent_ids', 'child_ids'].some((key) => (feed[key] || []).length > 0);
  const confirmed = feed.roles_linked === true || (feed.roles_confirmed === true && !hasLinks);
  if (isPublisher(feed) && feed.role_kind) {
    const { dot, label } = feed.role_kind;
    return { dot: confirmed ? dot : `${dot} hollow`, label };
  }
  const kind = mediumKind(feed.medium);
  return isMusic(feed) ? { ...kind, label: releaseKindLabel(feed.kind_shown) } : kind;
}

const RELEASE_KIND_LABELS = {
  get album() { return t('shell-album'); },
  get ep() { return t('shell-ep'); },
  get single() { return t('shell-single'); },
};

export const releaseKindLabel = (kind) =>
  Object.hasOwn(RELEASE_KIND_LABELS, kind) ? RELEASE_KIND_LABELS[kind] : null;

export const isMusic = (feed) => (feed.medium || '').toLowerCase() === 'music';

export function trackCountText(count) {
  if (typeof count !== 'number') return null;
  return t('shell-count-tracks', { count });
}

// The choice of the Role menu for a set of roles: "artist", "label",
// "hosting", "custom", or "" for no role (ADR 0083 item 2).
export function roleChoice(roles, otherRoles = []) {
  if (otherRoles.length > 0) return 'custom';
  const set = roles || [];
  if (set.length === 0) return '';
  if (set.length === 1 && FIRST_CLASS_ROLES.includes(set[0])) return set[0];
  return 'custom';
}

// The set after a change of one check box. The set keeps one or more
// roles, so a change that clears the last role gives the set as it is.
export function toggleRole(roles, role, checked, otherRoles = []) {
  const next = ROLES.filter((r) => (r === role ? checked : (roles || []).includes(r)));
  return next.length > 0 || otherRoles.length > 0 ? next : roles;
}

// The color of the logo shape of a feed with no cover: the entity color of
// its kind (musicindex ADR 0021 R-ART-2). A feed with no role uses the feed
// color.
export function kindGlow(kind) {
  const dot = kind.dot.split(' ')[0];
  return `var(--c-${['playlist', 'person', ...ROLES].includes(dot) ? dot : 'feed'})`;
}

// Is this feed a publisher feed (ADR 0303 item 1)?
export function isPublisher(feed) {
  return (feed.medium || '').toLowerCase() === 'publisher';
}

// The notice of a feed with no file on its file host names the kind of
// the feed: a playlist, a publisher feed or a release (UI finding 116).
export function noFileNotice(feed) {
  const noun = isPodcast(feed) ? 'podcast' : isPlaylist(feed) ? 'playlist' : isPublisher(feed) ? 'feed' : 'release';
  return t('shell-the-file-host-has-no-file', { kind: noun });
}

// Is this feed a playlist, a musicL feed (ADR 0053 item 1)?
export function isPlaylist(feed) {
  return (feed.medium || '').toLowerCase() === 'musicl';
}

// The podcast feed type (ADR 0324 item 1).
export function isPodcast(feed) {
  return (feed.medium || '').toLowerCase() === 'podcast';
}

// The sections of the podcast page (ADR 0324 item 6).
export function podcastSections() {
  return pageSequence('podcast');
}

// The list shows the newest episode first (ADR 0389).
export function podcastEpisodes(model) {
  const items = model.items || [];
  const keys = trackKeys(items);
  return items.map((item, index) => ({
    key: keys[index],
    cid: item._cid,
    title: item.title || t('shell-untitled-episode'),
    date: item.pub_date_time || item.pub_date || null,
  })).sort((a, b) => (Date.parse(b.date) || 0) - (Date.parse(a.date) || 0));
}

// Give a new episode the position at the newest end of the file.
export function episodeInsertPosition(items) {
  const dates = items.map((item) => Date.parse(item.pub_date_time === undefined ? item.pub_date : item.pub_date_time))
    .filter(Number.isFinite);
  return dates.length < 2 || dates[0] > dates.at(-1) ? 0 : items.length;
}

export function episodeNeighbors(model, key) {
  const episodes = podcastEpisodes(model);
  const index = episodes.findIndex((episode) => episode.key === key);
  return {
    newer: index > 0 ? episodes[index - 1].key : null,
    older: index >= 0 ? episodes[index + 1]?.key ?? null : null,
  };
}

// A podcast needs a connector. The other edited types also open without one
// (ADR 0324 item 2, ADR 0067 item 1).
export function isEditable(feed) {
  if (isPodcast(feed)) return Boolean(feed.connector_id);
  return isMusic(feed) || isPublisher(feed) || isPlaylist(feed);
}

// Is this feed a release: an album or a playlist (ADR 0085 item 6, ADR 0086
// item 1)?
export function isRelease(feed) {
  return isMusic(feed) || isPlaylist(feed);
}

export const isPersonFeed = (feed) => feed?.medium?.toLowerCase() === 'person';

// The hint of a feed that the editor does not open (ADR 0090 item 1).
export function otherFeedText(feed) {
  if (isPersonFeed(feed)) {
    return feed.person_id == null
      ? t('shell-this-is-a-person-feed')
      : t('shell-this-is-a-person-feed-change');
  }
  if (isPodcast(feed)) return t('shell-this-podcast-is-not-on');
  return feed.medium
    ? t('shell-this-feed-has-the-type', { type: feed.medium })
    : t('shell-this-feed-has-no-type');
}

// The notice for a correctable medium problem (ADR 0250 items 4, 5 and 9).
export function mediumProblemView(problem, hasHost) {
  const title = t('shell-studio-does-not-know-the');
  let text;
  if (problem.kind === 'no_tag') text = t('shell-this-feed-has-no-podcast');
  else text = problem.line == null
    ? t('shell-this-feed-has-the-tag', { tag: problem.tag })
    : t('shell-this-line-has-the-tag', { line: String(problem.line), tag: problem.tag });
  return {
    title,
    text,
    menu: hasHost,
    start: problem.suggested || '',
    hostLine: hasHost ? null : t('shell-connect-the-folder-that-holds'),
  };
}

// The cause shown after a found feed type (ADR 0250 item 10).
export function mediumProblemCause(problem) {
  return problem.kind === 'no_tag' ? t('shell-no-medium-tag') : t('shell-misspelled-tag', { tag: problem.tag });
}

// Is this feed read-only? A feed with no connector has no host that Studio
// can write to (ADR 0067 item 1).
export function isReadOnly(feed) {
  return !feed.connector_id;
}

// The state of a page, from the feed row and the draft (UI findings 86 and
// 92). The feed row gives `host_deleted` for a done delete (ADR 0299 item 125).
export function pageState(feed, draft = {}) {
  if (feed?.host_deleted === true) return 'deleted';
  if (feed?.draft_state === 'new' || feed?.last_version === null) return 'never_written';
  if (draft.hidden === true || feed?.hidden === true) return 'retiring';
  if (isReadOnly(feed || {})) return 'read_only';
  return 'written';
}

// The page text and actions that follow its state.
export function pageStateView(feed, draft = {}) {
  const state = pageState(feed, draft);
  return {
    state,
    head: state === 'deleted' ? t('shell-deleted-from-its-file-host') : state === 'read_only' ? t('shell-head-read-only') : null,
    review: state === 'deleted' ? 'restore' : 'normal',
    checklist: state === 'deleted' ? 'deleted' : 'normal',
  };
}

// Track which request may update a model loaded more than once.
export function makeRequestOrder() {
  let latest = 0;
  return {
    next: () => { latest += 1; return latest; },
    isCurrent: (request) => request === latest,
  };
}

// The second line of the feed move row: what the address from before gets
// (ADR 0204 items 16 to 18).
export function moveNote(method) {
  if (method === 'none') return t('shell-studio-writes-nothing-at-the');
  return method === 'redirect'
    ? t('shell-the-address-from-before-gets')
    : t('shell-the-address-from-before-gets-a');
}

// What Review shows for the host of a feed (ADR 0067 items 5 and 9). `host`:
// the feed has a connector. `choose`: the feed is read-only and has no host
// choice. `move`: the feed is read-only and has a host choice. `feedMove` is
// the move of the diff, or null.
export function reviewHost({ hasHost, isReadOnly: readOnly, feedMove }) {
  if (!readOnly) return { kind: 'host' };
  if (feedMove) return { kind: 'move', connectorId: feedMove.connector_id };
  if (hasHost) return { kind: 'move', connectorId: null };
  return { kind: 'choose' };
}

// The first item with a GUID keeps that key across a reload.
export function trackKeys(items) {
  const seen = new Set();
  return items.map((item) => {
    const key = item.guid && !seen.has(item.guid) ? item.guid : clientTrackKey(item);
    if (item.guid) seen.add(item.guid);
    return key;
  });
}

const clientTrackKey = (item) => `cid-${item._cid}`;

export function moveOpenTrack(items, from, to) {
  const next = moveTo(items, from, to);
  if (next === items) return null;
  const cid = items[from]._cid;
  return { items: next, track: trackKeys(next)[next.findIndex((item) => item._cid === cid)] };
}

// A new track keeps its client ID after Studio gives it a GUID.
export function trackIndexOf(items, key) {
  if (!key) return -1;
  const index = trackKeys(items).indexOf(key);
  return index >= 0 ? index : items.findIndex((item) => clientTrackKey(item) === key);
}

// Two live shows can have one GUID. The client ID then finds the second show.
function liveTargetKey(items, live) {
  const key = liveKey(live);
  return items.find((entry) => isLiveItem(entry, key)) === live ? key : `cid-${live._cid}`;
}

// The index in a server field path is the key of the saved entry.
export function itemFieldTarget(model, field, guid) {
  const [list, index, ...path] = (field || '').split('/');
  if (!model || !['items', 'live_items'].includes(list) || !/^\d+$/.test(index)) return null;
  const items = model[list] || [];
  const at = items.findIndex((entry) => entry.key === Number(index));
  if (at < 0) return null;
  const live = list === 'live_items';
  const item = live ? items[at].item : items[at];
  if ((item.guid || null) !== (guid || null)) return null;
  return {
    page: live ? 'live' : 'track',
    track: live ? liveTargetKey(items, items[at]) : trackKeys(items)[at],
    path: path.join('/'),
  };
}

export function itemGuidText(item, entry = item) {
  return item.guid || (entry.key == null ? t('editor-studio-gives-one-when-it') : t('editor-not-set'));
}

// The title of a feed in the lists. A feed with no title shows its path.
function displayTitle(feed) {
  return feed.title || feed.path || t('shell-untitled-feed');
}

// Is the page of an outline entry the page that the view shows now? Only a
// feed view has a page. The outline view marks no entry.
function isCurrentPage(view, page, track) {
  if (view.name !== 'feed') return false;
  if ((view.page || 'album') !== page) return false;
  return page !== 'track' || view.track === track;
}

// The entries of the outline of an open release or playlist (ADR 0239 item
// 1). A publisher feed has no outline (ADR 0254 item 7). The first row is
// "Catalog". It goes to the page that opened the feed, or else it shows the
// tree again (ADR 0254 items 7 and 43). The head of the outline opens the
// first page of the feed, so no entry is for that page (ADR 0069). At narrow
// width there is no "Catalog" row, because Back opens the page before it
// (ADR 0318 item 14).
function outlineItems(feed, view, model, narrow) {
  const above = view.from ? openFeedView(view.from.group, narrow, fromPath(pathOfFrom(view.from).slice(0, -1))) : null;
  const items = narrow ? [] : [{ id: 'catalog', label: t('shell-catalog'), ...(above ? { target: above } : {}) }];
  // A playlist has no track pages, so its tracks are a tab (ADR 0053 item 4).
  if (!isEditable(feed) || isPlaylist(feed) || !model) return items;
  if (isPodcast(feed)) {
    return items.concat(podcastEpisodes(model).map(({ key, title }) => ({
      id: `track:${key}`,
      page: 'track',
      track: key,
      label: title,
      current: isCurrentPage(view, 'track', key),
    })));
  }
  const keys = trackKeys(model.items);
  model.items.forEach((item, i) => {
    const key = keys[i];
    items.push({
      id: `track:${key}`,
      page: 'track',
      track: key,
      number: i + 1,
      label: item.title || t('shell-untitled-track'),
      current: isCurrentPage(view, 'track', key),
    });
  });
  items.push({ id: 'add-tracks', label: t('shell-add-tracks'), action: 'add-tracks' });
  return items;
}

// Feed tabs stay on feed pages. Track tabs come from trackTabs.
// A live show keeps the tab "Live Shows" (ADR 0239 items 3 and 5).
// The labels use title case (musicindex ADR 0085 R-CASE-1).
// No page has a tab for the findings (ADR 0302 item 19).
export function pageTabs(feed, view) {
  if (!isEditable(feed) || view.name !== 'feed') return [];
  const page = view.page || 'album';
  if (page === 'track') return [];
  // The first tab of a release is "Release". Its first section names the
  // kind (ADR 0225 item 1).
  const release = isMusic(feed);
  const first = { page: 'album', label: release ? t('shell-release') : feedKind(feed).label };
  const routes = { page: 'recipients', label: t('shell-payments') };
  const credits = { page: 'credits', label: t('shell-credits') };
  const files = { page: 'files', label: t('shell-files') };
  const settings = { page: 'settings', label: t('shell-settings') };
  const list = isPublisher(feed)
    ? [first, routes, credits, files, settings]
    : isPlaylist(feed)
      ? [first, { page: 'tracks', label: t('shell-tracks') }, routes, files, settings]
      : [first, { page: 'lives', label: t('shell-live-shows') }, routes, ...(isPodcast(feed) ? [] : [credits]), files, settings];
  const shown = page === 'live' ? 'lives' : page;
  return list.map((tab) => ({ ...tab, current: tab.page === shown }));
}

// Do the tabs fit as a segmented control in their column (ADR 0197 item 1)?
// Each segment has the width of the longest label, plus 4 px at each side
// (musicindex ADR 0051 R-SEG-1 items 4 and 5). `available` is the width of the
// tray. `labelWidths` are the widths of the labels on one line, with the mark
// of a tab that is not saved. `gap` is the space between two segments.
// `padding` is the space between the tray and a segment, at one side.
export function tabsFit({ available, labelWidths, gap, padding }) {
  if (labelWidths.length === 0) return true;
  const segment = Math.max(...labelWidths) + 8;
  const needed = labelWidths.length * segment + (labelWidths.length - 1) * gap + 2 * padding;
  return needed <= available;
}

export function tabEdgeFades({ scrollLeft, clientWidth, scrollWidth }) {
  const position = Math.round(scrollLeft);
  const end = scrollWidth - clientWidth;
  return { start: end > 0 && position > 0, end: end > 0 && position < end };
}

// Is the view a feed, or the outline of a feed? Both open one feed.
export function isFeedView(view) {
  return view.name === 'feed' || view.name === 'outline';
}

// The views of the People area. People is current on each of them (ADR 0203
// item 1), except a change set of a move, which has the area `hosts` (ADR 0148
// item 17).
export const PEOPLE_VIEWS = ['people', 'person', 'check', 'wallet', 'change-set'];

// Is the move from `current` to `target` only a change of the tab of one
// page with tabs in its view? A tab change keeps the draft and does not ask
// the leave question (ADR 0166 item 10, ADR 0226 item 12).
export function isTabChange(current, target) {
  if (!current || !target || target.name !== current.name || target.id !== current.id) return false;
  if (current.name === 'feed' && current.page === 'track' && target.page === 'track'
    && current.track === target.track) return (current.tab ?? null) !== (target.tab ?? null);
  return ['settings', 'person'].includes(current.name) && (current.tab ?? null) !== (target.tab ?? null);
}

const inHosts = (view) => view.name === 'hosts' || (view.name === 'change-set' && view.area === 'hosts');
const inReleases = (view) => view.name === 'change-set' && view.area === 'releases';

// The left panel (ADR 0318 items 1, 6 and 7, ADR 0254 items 2 and 7). With
// no open feed, or with the page of a publisher feed, it gives the
// destinations and the Catalog tree. With an open release or playlist, or the
// outline view of one, it gives the outline of that feed. `model` is the
// typed model of the draft of the open feed, or null before it loads. `open`
// is the set of the keys of the open tree rows. `narrow` is true at 760 px or
// less. `vaultLocked` is true on a server with a locked vault: the row
// "Unlock Studio" then takes the place of "Lock Studio" (ADR 0318 item 1).
export function leftPanel({ view, feeds, model, vaultOpen, vaultLocked = false, narrow = false, collection = null,
  serverMode = false, collectionCount = 0, open = [], inboxCount = 0 }) {
  const bottom = [
    { id: 'inbox', label: t('shell-inbox'), icon: 'inbox', current: view.name === 'inbox', count: inboxCount || null },
    // The People destination holds the page of a person, the page of a
    // wallet and the review of a change set (ADR 0203 items 36 and 79).
    {
      id: 'people', label: t('shell-people'), icon: 'users',
      current: PEOPLE_VIEWS.includes(view.name) && !inHosts(view) && !inReleases(view),
      // A click on the row opens the list from a page of the area.
      opens: view.name !== 'people',
    },
    { id: 'hosts', label: t('shell-file-hosts'), icon: 'hard-drive', current: inHosts(view), opens: view.name !== 'hosts' },
    { id: 'settings', label: t('shell-settings'), icon: 'settings', current: view.name === 'settings' },
  ];
  // ADR 0242 items 1 and 6: one collection row on a desktop with a list of
  // collections. With two or more, the row is the accent mark of the open
  // collection. With one, the row is "Switch Collection…".
  if (!serverMode && collectionCount >= 2 && collection) bottom.push({ id: 'collection', label: collection, icon: 'folder', mark: true, current: false });
  else if (!serverMode && collectionCount >= 1) bottom.push({ id: 'collection', label: t('shell-switch-collection'), icon: 'folder-open', mark: false, current: false });
  if (vaultOpen) bottom.push({ id: 'lock', label: t('shell-lock-studio'), icon: 'lock', current: false });
  else if (vaultLocked) bottom.push({ id: 'unlock', label: t('shell-unlock-studio'), icon: 'lock-open', current: false });
  // ADR 0241 item 1: put Sign Out after the vault row.
  if (serverMode) bottom.push({ id: 'signout', label: t('shell-sign-out'), icon: 'user', current: false });
  const feed = isFeedView(view) && Array.isArray(feeds)
    ? feeds.find((f) => f.id === view.id)
    : undefined;
  if (!feed || isPublisher(feed)) {
    const all = view.name === 'overview' || inReleases(view);
    return {
      kind: 'destinations',
      top: [
        // Overview is the first row, with the icon of Releases (ADR 0263
        // item 1). The Add feeds page belongs to it (ADR 0072 item 5). On
        // that page the row is current, and a click on it still opens
        // Overview.
        {
          id: 'overview',
          label: t('shell-overview'),
          icon: 'library',
          current: all,
          opens: !all,
        },
        ...groupDestinations((feeds || []).filter((row) => row.in_catalog !== false), view, open),
      ],
      bottom,
    };
  }
  const { dot, label: typeLabel } = feedKind(feed);
  return {
    kind: 'outline',
    feed: {
      id: feed.id,
      title: displayTitle(feed),
      image: feedCover(feed),
      glow: kindGlow({ dot }),
      typeLabel,
      dot,
      // The head opens the first page (ADR 0069). It stays selected on each
      // tab of the feed (ADR 0239 item 3).
      page: 'album',
      first: isCurrentPage(view, 'album'),
      current: view.name === 'feed' && view.page !== 'track',
      label: [displayTitle(feed), typeLabel].filter(Boolean).join(', '),
    },
    items: outlineItems(feed, view, model, narrow),
    bottom,
  };
}

// ---- The Catalog tree (ADR 0254) ----

// The level headings follow ADR 0345.
export const HEADING_ROLES = ['hosting', 'label', 'curator', 'artist'];

// The headings of the tree, in sequence.
const CATALOG_HEADINGS = [...HEADING_ROLES, 'other', 'none'];

// The text of one heading of the tree.
export function catalogHeading(id) {
  switch (id) {
    case 'hosting': return t('shell-publishers');
    case 'label': return t('shell-labels');
    case 'curator': return t('shell-curators');
    case 'artist': return t('shell-artists');
    case 'other': return t('shell-other-roles');
    default: return t('shell-no-role');
  }
}

// The level roles give the rank. The other two headings follow the level headings.
export function headingIndex(feed) {
  const roles = feed.publisher_roles || [];
  const first = ROLES.find((role) => roles.includes(role));
  const index = HEADING_ROLES.indexOf(first);
  return index >= 0 ? index : HEADING_ROLES.length + (hasRole(feed) ? 0 : 1);
}

export const headingOf = (feed) => catalogHeading(CATALOG_HEADINGS[headingIndex(feed)]);

// A copy of `list` in the rank of the headings, then A to Z (ADR 0254 items 3
// and 5). The function sorts rows for display. It does not decide which feed
// is below which feed (ADR 0065).
function ranked(list) {
  return list.slice().sort((a, b) => headingIndex(a) - headingIndex(b) || compareAz(a, b));
}

// The art of a publisher feed (musicindex ADR 0021 R-ART-3 item 2): its own
// cover, or else the different covers of its releases for the mosaic. An
// empty list gives the logo shape.
export function publisherArt(feed, feeds) {
  const own = feedCover(feed);
  if (own) return [own];
  const byId = new Map((feeds || []).map((f) => [f.id, f]));
  const covers = (feed.release_ids || []).map((id) => byId.get(id)).filter(Boolean).map(feedCover).filter(Boolean);
  return [...new Set(covers)];
}

// The cells of a mosaic of 2 by 2, as musicindex.org search.html gives them.
// One image is not a mosaic.
export function mosaicCells(images) {
  if (images.length >= 4) return images.slice(0, 4);
  if (images.length === 3) return [images[0], images[1], images[2], images[0]];
  if (images.length === 2) return [images[0], images[1], images[1], images[0]];
  return images;
}

// The IDs of the feeds above a row, from the top, as the `from` of a view
// gives them. `from` is `{ group, trail }`: `group` is the feed directly
// above, and `trail` holds the feeds above that one, from the top.
export function pathOfFrom(from) {
  return from ? [...(from.trail || []), from.group] : [];
}

// The `from` of a view for a list of the IDs above a row. An empty list gives
// no `from`.
export function fromPath(path) {
  return path.length === 0 ? undefined : { group: path[path.length - 1], trail: path.slice(0, -1) };
}

// The key of a tree row. A feed below two feeds has two rows, so the key is
// the IDs from the top to the row (ADR 0254 item 5).
export const rowKey = (path) => path.join('/');

// The path of the tree row of feed `id`, from the top, with `id` last: the
// row that the user selected when `from` names a row of the tree, or else the
// feed directly above with the highest rank, then A to Z (ADR 0254 item 12a).
export function rowPath(feeds, id, from = undefined) {
  const byId = new Map((feeds || []).map((feed) => [feed.id, feed]));
  const given = pathOfFrom(from);
  const below = (upper, lower) => (byId.get(upper)?.child_ids || []).includes(lower);
  const holds = given.length > 0 && given.every((up, i) => byId.has(up) && (i === 0
    ? (byId.get(up).parent_ids || []).length === 0
    : below(given[i - 1], up))) && below(given[given.length - 1], id);
  if (holds) return [...given, id];
  const path = [id];
  for (;;) {
    const feed = byId.get(path[0]);
    const above = ranked((feed?.parent_ids || []).map((up) => byId.get(up)).filter((up) => up && !path.includes(up.id)));
    if (above.length === 0) return path;
    path.unshift(above[0].id);
  }
}

// The path and the page above of the page of feed `id` (ADR 0254 items 12 and
// 12a). `names` holds each feed above, from the top, with the view that opens
// its page. `above` is the ID of the page above, or null. A feed with no feed
// above it has the text "Top level".
export function pagePath(feeds, id, from = undefined) {
  const byId = new Map((feeds || []).map((feed) => [feed.id, feed]));
  const up = rowPath(feeds, id, from).slice(0, -1);
  return {
    names: up.map((upId, i) => ({
      id: upId,
      title: byId.has(upId) ? displayTitle(byId.get(upId)) : t('shell-untitled-feed'),
      view: openFeedView(upId, false, fromPath(up.slice(0, i))),
    })),
    above: up.length > 0 ? up[up.length - 1] : null,
    top: up.length === 0,
  };
}

// ---- The page of a publisher feed (ADR 0254 items 11 to 17) ----

// The state text of the feed of a page, as a release tile gives it (ADR 0254
// item 11a). A release with a draft does not change it.
export const draftLabel = (feed) => DRAFT_LABELS[feed.draft_state] || t('shell-no-edits-in-studio');

// The top bar shows the open change set before the page draft (ADR 0267 item 7).
export function toolbarStatus(draft, changeSet = null, unwrittenCount = 0) {
  const changes = catalogChangeCount(changeSet);
  if (changes !== null) return { text: changes };
  if (unwrittenCount > 0) return { text: t('shell-count-not-written', { count: unwrittenCount }) };
  if (draft.stepError) return { text: draft.stepError, error: true };
  if (draft.status === 'idle' || draft.status === 'loading') return { text: t('shell-loading') };
  if (draft.status === 'waiting' || draft.status === 'saving') return { text: t('shell-saving') };
  if (draft.status === 'load_failed' && !OPEN_ERRORS.has(draft.error?.code)) return { text: t('shell-not-open'), error: true };
  // A draft that cannot open did not fail a save (ADR 0287 item 5).
  if (cannotOpen(draft)) return { text: t('shell-no-edits-in-studio') };
  if (draft.status === 'failed') return { text: t('shell-not-saved'), error: true };
  return draft.changed ? { text: t('shell-saved-not-written') } : { text: t('shell-no-edits-in-studio') };
}

// ADR 0317: the narrow bar can hide a status that the page head also shows.
export function statusInHead(status, headText) {
  return typeof headText === 'string' && status.error !== true && status.text === headText;
}

// The feeds that have drafts that Studio has not written (ADR 0296 items 22 and 24).
// Pages follow the open Catalog tree. Releases follow the Overview sequence.
export function notWrittenFeeds(feeds) {
  const list = Array.isArray(feeds) ? feeds : [];
  const unwritten = list.filter((feed) => feed.draft_state === 'new' || feed.draft_state === 'changed');
  const pages = unwritten.filter(isPublisher);
  const pageOrder = [];
  const seen = new Set();
  for (const row of groupDestinations(list, { name: 'overview' }, [], { all: true })) {
    if (row.key === undefined || seen.has(row.group)) continue;
    seen.add(row.group);
    pageOrder.push(row.group);
  }
  const positions = new Map(pageOrder.map((id, index) => [id, index]));
  return [
    ...pages.sort((a, b) => (positions.get(a.id) ?? positions.size) - (positions.get(b.id) ?? positions.size) || compareAz(a, b)),
    ...unwritten.filter((feed) => !isPublisher(feed)).sort(compareTiles),
  ];
}

// The top bar of a page shows the open change set (ADR 0267 item 7). A page
// with a draft of its own that the change set does not write keeps its own
// status and Review, because only that Review writes the draft (task 260).
export function showsChangeSet(feedId, draft, changeSet) {
  if (!changeSet?.open) return false;
  if (changeSet.operation?.kind === 'link_person_feed') {
    return changeSet.feeds.some((row) => row.feed_id === feedId && row.outcome?.outcome === 'changed' && row.written_at == null);
  }
  return !draft.changed || writableIds(changeSet).includes(feedId);
}

// The place of a feed in music words (ADR 0254 item 11), for display only.
// The text reads `parent_ids` and `publisher_roles` of the feed list. It
// reads the parents of the labels above the feed, to name a publisher above a
// label. It does not decide which feed is below which feed (ADR 0065). An
// artist is "On {labels}" or "Independent", then "published by {names}" or
// "self-published". A feed at a different rank gives "Published by {names}" or
// "Self-published". A feed with the role `hosting` and no publisher above
// it gives `null`.
export function placeText(feed, feeds) {
  const byId = new Map((feeds || []).map((f) => [f.id, f]));
  const has = (f, role) => (f.publisher_roles || []).includes(role);
  const above = (f) => (f.parent_ids || []).map((id) => byId.get(id)).filter(Boolean);
  const names = (list) => nameList(ranked(list).map(displayTitle));
  const parents = above(feed);
  const labels = parents.filter((p) => has(p, 'label'));
  const publishers = new Map();
  [...parents, ...labels.flatMap(above)].filter((p) => has(p, 'hosting')).forEach((p) => publishers.set(p.id, p));
  const by = publishers.size > 0 ? names([...publishers.values()]) : null;
  const rank = headingIndex(feed);
  if (rank === HEADING_ROLES.indexOf('artist')) {
    if (labels.length === 0) {
      return by === null ? t('shell-independent-self-published') : t('shell-independent-published-by', { publishers: by });
    }
    return by === null
      ? t('shell-on-labels-self-published', { labels: names(labels) })
      : t('shell-on-labels-published-by', { labels: names(labels), publishers: by });
  }
  if (by !== null) return t('shell-published-by', { publishers: by });
  // A publisher with no publisher above it has no place line.
  return has(feed, 'hosting') ? null : t('shell-self-published');
}

export function narrowHeadText(feed, feeds, from, pageStatus) {
  const type = feedKind(feed).label;
  if (!isPublisher(feed) || !hasRole(feed)) {
    return { small: [type, pageStatus.head].filter(Boolean).join(' · '), state: null };
  }
  const path = pagePath(feeds, feed.id, from);
  const pathText = path.top ? t('shell-top-level') : path.names.map((page) => page.title).join(' › ');
  return {
    small: [type, pageStatus.head, pathText].filter(Boolean).join(' · '),
    state: [placeText(feed, feeds), draftLabel(feed)].filter(Boolean).join(' · '),
  };
}

// ---- The release list of a page (ADR 0296 items 1 to 9) ----

// The API classifies each remote item.
export const isReleaseEntry = (entry) => entry.is_release === true;

// The feed of the list that a release entry names, by its feed GUID or its
// public address (ADR 0303), or null.
export function entryFeed(feeds, entry) {
  return (feeds || []).find((f) => (f.podcast_guid && f.podcast_guid === entry.feed_guid)
    || (f.public_url && f.public_url === entry.feed_url)) || null;
}

// The moves of a release row, in the sequence of the menu (ADR 0296 item 2).
const RELEASE_MOVES = ['top', 'up', 'down', 'bottom'];
const RELEASE_MOVE_LABELS = {
  get top() { return t('shell-move-to-the-top'); },
  get up() { return t('shell-move-up'); },
  get down() { return t('shell-move-down'); },
  get bottom() { return t('shell-move-to-the-bottom'); },
};

// The position that move `kind` gives to the row at `position` among `count`
// rows, or null when the move does not move the row.
export function moveTarget(kind, position, count) {
  const to = { top: 0, up: position - 1, down: position + 1, bottom: count - 1 }[kind];
  return Number.isInteger(to) && to >= 0 && to < count && to !== position ? to : null;
}

// The moves that the menu of the row at `position` offers. A move that does
// not move the row is not available (ADR 0296 item 2).
export function releaseMoves(position, count) {
  return RELEASE_MOVES.filter((kind) => moveTarget(kind, position, count) !== null)
    .map((id) => ({ id, label: RELEASE_MOVE_LABELS[id] }));
}

// The new `remote_items` after the release entry at slot `from` moves to slot
// `to`. `slots` are the indices of the release entries that the group shows.
// Only these entries change their sequence. Each other entry keeps its index
// (ADR 0296 item 6a, ADR 0081 item 5).
export function moveRelease(items, slots, from, to) {
  return moveAmong(items, slots, from, to);
}

// The rows follow the channel. Releases that only name the page follow them (ADR 0296 items 5 and 6).
// Each row gives these fields:
// - `position` and `slot`: the row position in the channel and the index in `items`. Named rows have no values.
// - `moves`: available moves. This list is empty for one channel row, for a page that Studio
//   cannot write, and for a named release (ADR 0345 item 73, ADR 0296 items 2 and 5).
// - `draggable`: the row has a drag handle when `moves` has an entry.
// - `menu`: the available actions.
// - `outside`: this value marks a release entry with no match in the collection.
// - `entry`: the release entry in `items`.
// - `addToList`: this value marks a release that only names this page (ADR 0296 item 5).
//
// A move changes each release entry, also an entry with no collection match (ADR 0296 item 6a).
export function releaseRows(feed, feeds, { items, from = undefined, linkRoles = {} } = {}) {
  const list = Array.isArray(feeds) ? feeds : [];
  const byId = new Map(list.map((f) => [f.id, f]));
  const channel = [];
  const seen = new Set();
  (Array.isArray(items) ? items : []).forEach((entry, index) => {
    if (!isReleaseEntry(entry)) return;
    const release = entryFeed(list, entry);
    if (release) seen.add(release.id);
    channel.push({ release, entry, index });
  });
  const named = (feed.release_ids || []).map((id) => byId.get(id)).filter((r) => r && !seen.has(r.id));
  const canMove = !isReadOnly(feed) && channel.length > 1;
  const artistPage = (feed.publisher_roles || []).includes('artist');
  // A release of two pages names the other pages. A page above or below this
  // page is in the tree already, so the note leaves it out (ADR 0254 item 9).
  const related = relatedLevels(list, feed);
  const noteOf = (release) => {
    const others = (release.publisher_ids || [])
      .filter((id) => id !== feed.id && !related.has(id))
      .map((id) => byId.get(id)).filter(Boolean).map(displayTitle);
    return others.length > 0 ? t('shell-also-on', { names: others.join(', ') }) : null;
  };
  const row = (release, place, entry = null) => {
    const spacedAddress = hasSpace(entry?.feed_url) ? entry.feed_url : null;
    const publisherIndex = release?.publisher_ids?.indexOf(feed.id) ?? -1;
    // The core combines the roles of the two sides (ADR 0383 item 26). The
    // list has no roles for a link that only the draft has.
    const combined = release?.publisher_link_roles?.[publisherIndex];
    const roles = combined?.length ? combined : linkRoles[entry?.rel]?.roles;
    const roleLine = roles?.map(roleWord).join(' · ') || null;
    if (!release) {
      const moves = canMove ? releaseMoves(place.position, channel.length) : [];
      const menu = [...moves];
      menu.push({ id: 'remove', label: t('shell-remove-from-this-page'), separatorBefore: moves.length > 0, destructive: true });
      return {
        id: `outside-${entry._cid ?? place.index}`, title: entry.title || entry.feed_url || entry.feed_guid || t('shell-untitled-release'),
        outside: true, addToList: false, entry, spacedAddress, roleLine, view: null, image: null, summary: t('shell-not-in-your-collection'),
        position: place.position, slot: place.index,
        moves, draggable: moves.length > 0, menu,
      };
    }
    const kind = feedKind(release);
    const moves = canMove && place ? releaseMoves(place.position, channel.length) : [];
    const date = dateText(release.release_date);
    const artist = release.author?.trim();
    const countText = trackCountText(release.track_count);
    const canChangeRoles = Boolean(place && !isReadOnly(feed));
    const menu = place ? [...moves] : [{ id: 'add-to-list', label: t('shell-add-to-the-list') }];
    if (place) {
      if (canChangeRoles) menu.push({ id: 'roles', label: t('shell-change-roles'), separatorBefore: moves.length > 0 });
      menu.push({ id: 'remove', label: t('shell-remove-from-this-page'), separatorBefore: moves.length > 0 ? !canChangeRoles : menu.length > 0, destructive: true });
    }
    return {
      id: release.id,
      entry,
      spacedAddress,
      roleLine,
      outside: false,
      canChangeRoles,
      title: displayTitle(release),
      typeLabel: kind.label,
      dot: kind.dot,
      glow: kindGlow(kind),
      image: feedCover(release),
      countText,
      date,
      summary: [kind.label, countText, date].filter(Boolean).join(' · '),
      artistLine: artistPage && artist && artist !== feed.title?.trim() ? t('shell-artist-line', { artist }) : null,
      draftLabel: draftLabel(release),
      note: noteOf(release),
      // A release that names this page, but the page does not list it.
      // It has no place in the sequence (ADR 0296 item 5).
      unlistedLine: place ? null : t('shell-does-not-list-it-yet', { title: displayTitle(feed) }),
      addToList: !place,
      view: openFeedView(release.id, false, from),
      position: place ? place.position : null,
      slot: place ? place.index : null,
      moves,
      draggable: moves.length > 0,
      menu,
    };
  };
  return {
    slots: channel.map((c) => c.index),
    rows: [
      ...channel.map((c, position) => row(c.release, { position, index: c.index }, c.entry)),
      ...named.map((release) => row(release, null)),
    ],
  };
}

// The groups of the page of publisher feed `feed` (ADR 0254 items 6b and 13
// to 16). `from` is the `from` of the view of the page. `items` are the
// `remote_items` of the draft of the page. The group Releases needs them
// for its sequence (ADR 0296 items 1 to 9). The groups go from the
// highest rank of the level roles of the feed. A group of a different role heading shows only when it has rows, and
// it has no add row. Each group gives:
// - `id`, `heading` and `empty`: the title and the text of an empty group.
// - `add`: the add rows. A row has `id`, `label` and `ready`. A row with
//   `ready` false does nothing until task 254 (ADR 0254 items 18 to 21).
// - `rows`: the rows of the pages below or of the releases, each with the
//   `view` that a selection opens.
// - `slots`: only the group Releases has them. These are the indices of the
//   release entries that the rows show, in `items` (ADR 0296 item 6a).
// The function lists the feed list fields as they are (ADR 0065).
export function publisherGroups(feed, feeds, { items = undefined, from = undefined, linkRoles = {} } = {}) {
  const list = Array.isArray(feeds) ? feeds : [];
  const byId = new Map(list.map((f) => [f.id, f]));
  const roles = feed.publisher_roles || [];
  const childFrom = fromPath(rowPath(list, feed.id, from));
  const pageRow = (page) => {
    const kind = feedKind(page);
    const { releases, pages } = levelCounts(page);
    return {
      id: page.id,
      title: displayTitle(page),
      typeLabel: kind.label,
      dot: kind.dot,
      countText: [
        releases === null ? null : t('shell-count-releases', { count: releases }),
        pages === null ? null : t('shell-count-pages', { count: pages }),
      ].filter(Boolean).join(' · '),
      view: openFeedView(page.id, false, childFrom),
      menu: catalogRowMenu(page, list),
    };
  };
  const kids = ranked((feed.child_ids || []).map((id) => byId.get(id)).filter((kid) => kid && isPublisher(kid) && kid.id !== feed.id));
  const claimed = new Set();
  const claim = (ranks) => kids.filter((kid) => !claimed.has(kid.id) && ranks.includes(headingIndex(kid)))
    .map((kid) => { claimed.add(kid.id); return pageRow(kid); });
  const rankOf = (role) => HEADING_ROLES.indexOf(role);
  const groups = [];
  const levels = HEADING_ROLES.filter((role) => roles.includes(role));
  // A label claims its artists before a publisher does (item 13).
  const claimedRows = {};
  if (levels.includes('label')) claimedRows.label = claim([rankOf('artist')]);
  if (levels.includes('hosting')) {
    claimedRows.hosting = claim(levels.includes('label') ? [rankOf('label')] : [rankOf('label'), rankOf('artist')]);
  }
  for (const role of levels) {
    if (role === 'hosting') {
      groups.push({
        id: 'pages', heading: t('shell-labels-and-artists-published-here'), empty: t('shell-nothing-published-here-yet'),
        add: [{ id: 'publish-label', label: t('shell-publish-a-label'), ready: true }, { id: 'publish-artist', label: t('shell-publish-an-artist'), ready: true }],
        rows: claimedRows.hosting,
      });
    } else if (role === 'label') {
      groups.push({
        id: 'artists', heading: t('shell-artists-on-this-label'), empty: t('shell-no-artists-on-this-label'),
        add: [{ id: 'sign-artist', label: t('shell-sign-an-artist'), ready: true }],
        rows: claimedRows.label,
      });
    }
  }
  const hasReleases = levels.some((role) => ['label', 'curator', 'artist'].includes(role)) || levels.length === 0;
  if (hasReleases) {
    const start = roles.includes('artist') ? releaseStart(feed, displayTitle(feed)) : null;
    const sequence = releaseRows(feed, list, { items, from: childFrom, linkRoles });
    groups.push({
      id: 'releases', heading: t('shell-releases'), empty: t('shell-no-releases-on-this-page'),
      add: roles.includes('artist') ? [{ id: 'add-release', label: t('shell-add-release'), ready: start !== null }] : [],
      slots: sequence.slots,
      rows: sequence.rows,
    });
  }
  // A child of a different role heading shows only when it has rows.
  const rest = kids.filter((kid) => !claimed.has(kid.id));
  for (let rank = 0; rank < CATALOG_HEADINGS.length; rank += 1) {
    const rows = rest.filter((kid) => headingIndex(kid) === rank).map(pageRow);
    if (rows.length > 0) {
      groups.push({ id: `other-${rank}`, heading: catalogHeading(CATALOG_HEADINGS[rank]), empty: '', add: [], rows });
    }
  }
  return groups;
}

// The set of open rows after a click on the button of the row with `key`.
export function toggleRow(open, key) {
  const next = new Set(open || []);
  if (!next.delete(key)) next.add(key);
  return next;
}

// The set of open rows with each row above a new feed open (ADR 0254 item
// 43). `from` is the `from` of the view of the new feed.
export function revealRows(open, from) {
  const next = new Set(open || []);
  const up = pathOfFrom(from);
  up.forEach((_, i) => next.add(rowKey(up.slice(0, i + 1))));
  return next;
}

// The start values of a new release of a publisher feed (ADR 0164 items 1
// and 2, ADR 0232 item 4). Only a writable artist page is the start parent.
// Other feeds give null.
export function releaseStart(feed, name) {
  if (!feed || !isPublisher(feed) || !feed.connector_id || !(feed.publisher_roles || []).includes('artist')) return null;
  return { author: name || '', publisher_id: feed.id };
}

// The `from` that the feeds below publisher feed `id` get when the page of
// `id` opened with `from`. A release row of a page and a new feed of the page
// go back to this page (ADR 0254 item 43).
export function pageLevel(id, from) {
  return { group: id, trail: from ? pathOfFrom(from) : [] };
}

// The page of a new feed keeps the tree row that opened its add form.
export function newFeedView(id, from) {
  return { name: 'feed', id, ...(from ? { from } : {}) };
}

// The words of a release count (ADR 0296 item 11, musicindex ADR 0085 R-WORD-9).
// A release with no tracks counts as an album (R-WORD-9 item 1, UI finding
// 108). When one release has no known kind, the text gives the total (item 5).
export function releaseCountText(ids, byId) {
  const words = {
    album: (count) => t('shell-count-albums', { count }),
    ep: (count) => t('shell-count-eps', { count }),
    single: (count) => t('shell-count-singles', { count }),
    playlist: (count) => t('shell-count-playlists', { count }),
  };
  const known = (ids || []).map((id) => byId.get(id)).filter(Boolean);
  if (known.some((item) => isMusic(item) && !releaseKindLabel(item.kind_shown))) return t('shell-count-releases', { count: known.length });
  const counts = new Map(Object.keys(words).map((kind) => [kind, 0]));
  for (const item of known) {
    const kind = isPlaylist(item) ? 'playlist' : isMusic(item) ? item.kind_shown : null;
    if (counts.has(kind)) counts.set(kind, counts.get(kind) + 1);
  }
  const present = [...counts.keys()].filter((kind) => counts.get(kind) > 0);
  const parts = present.slice(0, 2).map((kind) => words[kind](counts.get(kind)));
  if (present.length > 2) parts.push(t('shell-more-kinds', { count: present.length - 2 }));
  return parts.join(' · ');
}

// The counts of a row (ADR 0345 item 48): the releases of the feed, the pages
// below it, or `null` for a count that the row does not show. A feed with only
// the role `hosting` shows the pages. A feed with no level role shows its
// releases. The words follow ADR 0296 items 11 to 14.
function levelCounts(feed, byId = new Map(), releaseIds = feed.release_ids || []) {
  const roles = feed.publisher_roles || [];
  const releases = !roles.includes('hosting') || roles.some((role) => ['label', 'curator', 'artist'].includes(role))
    ? releaseIds.length : null;
  const pages = roles.includes('hosting') ? (feed.child_ids || []).length : null;
  const pageRoles = ['hosting', 'label', 'curator', 'artist'];
  const pageTotals = new Map(pageRoles.map((role) => [role, 0]));
  for (const id of feed.child_ids || []) {
    const child = byId.get(id);
    const firstRole = pageRoles.find((role) => (child?.publisher_roles || []).includes(role));
    if (firstRole) pageTotals.set(firstRole, pageTotals.get(firstRole) + 1);
  }
  const countOf = {
    hosting: (count) => t('shell-count-publishers', { count }),
    label: (count) => t('shell-count-labels', { count }),
    curator: (count) => t('shell-count-curators', { count }),
    artist: (count) => t('shell-count-artists', { count }),
  };
  const pageCounts = pageRoles.flatMap((role) => {
    const count = pageTotals.get(role);
    return count ? [countOf[role](count)] : [];
  });
  return { releases, pages, pageCounts, releaseText: releaseCountText(releaseIds, byId) };
}

// The rows of the panel below Releases (ADR 0254 items 2 to 8): the rows of
// the Catalog tree, then "No artist yet" when a release has no artist page,
// then "Other feeds". `open` is the set of the keys of the open rows. The top
// rows are the feeds with no feed above them, under their role headings. The
// first top row of a heading has `heading`. Each row gives:
// - `key` and `depth`: the place of the row in the tree.
// - `expandable` and `open`: the state of the button before the title.
// - `counts`, `count`, `countText` and `countLabel`: the releases of the feed,
//   the pages below it, or the two numbers (item 6).
// - `also`: the second line of a feed below two or more feeds (item 8).
// - `current` and `view`: the page that a selection opens.
// With `all` true, each row that has rows below it is open. Overview uses
// this to read the whole sequence of the tree (ADR 0264 item 1).
export function groupDestinations(feeds, view, open = [], { all = false } = {}) {
  const list = Array.isArray(feeds) ? feeds : [];
  const byId = new Map(list.map((feed) => [feed.id, feed]));
  const shown = (group) => view.name === 'releases' && view.group === group;
  const openKeys = new Set(open || []);
  const selected = isFeedView(view) && isPublisher(byId.get(view.id) || {})
    ? rowKey(rowPath(list, view.id, view.from)) : null;
  const rows = [];
  const add = (feed, path, heading, countIds = null, rowKeyOverride = null) => {
    const key = rowKeyOverride || rowKey(path);
    const kids = ranked((feed.child_ids || []).map((id) => byId.get(id)).filter((kid) => kid && isPublisher(kid) && !path.includes(kid.id)));
    // The playlists with a curator link to this page, in the sequence of its
    // feed (ADR 0266 item 5). The role set of the page has no effect.
    const playlists = (feed.release_ids || []).map((id) => byId.get(id))
      .filter((item) => item && isPlaylist(item) && curatorPages(item, byId).some((page) => page.id === feed.id));
    const hasPlaylists = playlists.length > 0;
    // The count of a row below the heading "Curators" is the number of its
    // playlists (ADR 0263 item 10). The first level role of the feed gives
    // its heading (ADR 0253 item 15).
    const curatorCount = headingIndex(feed) === HEADING_ROLES.indexOf('curator');
    const counted = levelCounts(feed, byId, curatorCount ? playlists.map((playlist) => playlist.id) : countIds || feed.release_ids || []);
    const isOpen = (kids.length > 0 || hasPlaylists) && (all || openKeys.has(key));
    const releases = curatorCount ? playlists.length : counted.releases;
    const pages = counted.pages;
    const parent = path.length > 1 ? path[path.length - 2] : null;
    const others = ranked((feed.parent_ids || []).filter((id) => id !== parent).map((id) => byId.get(id)).filter(Boolean));
    const labels = others.filter((other) => (other.publisher_roles || []).includes('label'));
    const publishers = others.filter((other) => (other.publisher_roles || []).includes('hosting'));
    const names = (labels.length > 0 ? labels : publishers).map(displayTitle);
    const kind = feedKind(feed);
    const pageText = counted.pageCounts.join(' · ');
    const countParts = [pageText || null, releases > 0 ? counted.releaseText : null].filter(Boolean);
    const firstRole = ['hosting', 'label', 'curator', 'artist'].find((role) => (feed.publisher_roles || []).includes(role));
    const emptyText = firstRole === 'hosting' ? t('shell-no-pages') : curatorCount ? t('shell-no-playlists') : t('shell-no-releases');
    const countText = countParts.length ? countParts.join(' · ') : emptyText;
    rows.push({
      id: `tree-${key}`,
      key,
      group: feed.id,
      depth: path.length - 1,
      label: displayTitle(feed),
      dot: kind.dot,
      glow: kindGlow(kind),
      art: publisherArt(feed, list),
      counts: { releases, pages },
      count: releases ?? pages,
      countText,
      countLabel: countText,
      expandable: kids.length > 0 || hasPlaylists,
      open: isOpen,
      also: parent === null || names.length === 0 ? null
        : labels.length > 0 ? t('shell-also-on', { names: nameList(names) }) : t('shell-also-published-by', { names: nameList(names) }),
      current: key === selected || (isFeedView(view) && view.id === feed.id && (feed.top_release_ids || []).length > 0),
      opens: key !== selected,
      view: openFeedView(feed.id, false, fromPath(path.slice(0, -1))),
      ...(heading ? { heading } : {}),
    });
    if (isOpen) {
      // One row for each playlist of a curator page, then the pages below it
      // (ADR 0263 item 10). A playlist row has no key, no count and no menu.
      playlists.forEach((playlist) => {
        const playlistKind = feedKind(playlist);
        rows.push({
          id: `tree-${key}-playlist-${playlist.id}`,
          group: playlist.id,
          depth: path.length,
          label: displayTitle(playlist),
          typeLabel: playlistKind.label,
          dot: playlistKind.dot,
          glow: kindGlow(playlistKind),
          art: [feedCover(playlist)].filter(Boolean),
          count: null,
          current: false,
          opens: true,
          view: openFeedView(playlist.id, false, fromPath(path)),
        });
      });
      kids.forEach((kid) => {
        const parentReleases = kid.release_ids_by_parent?.[feed.id];
        add(kid, [...path, kid.id], null, parentReleases || null);
      });
    }
  };
  const top = ranked(list.filter((feed) => isPublisher(feed) && ((feed.parent_ids || []).length === 0 ||
    ((feed.publisher_roles || []).includes('artist') && (feed.top_release_ids || []).length > 0))));
  let last = null;
  for (const feed of top) {
    const heading = headingOf(feed);
    const isTopArtist = (feed.parent_ids || []).length > 0;
    add(feed, [feed.id], heading === last ? null : heading,
      isTopArtist ? feed.top_release_ids : null, isTopArtist ? `top-${feed.id}` : null);
    last = heading;
  }
  const unlinked = unlinkedReleases(list).length;
  // "No artist yet", "No curator yet" and "Other feeds" follow the tree (ADR
  // 0263 item 9).
  if (unlinked > 0) {
    rows.push({
      id: 'group-none', group: 'none', label: t('shell-no-artist-yet'), dot: null,
      count: unlinked, countText: t('shell-count-releases', { count: unlinked }), countLabel: t('shell-count-releases', { count: unlinked }), current: shown('none'), opens: !shown('none'),
    });
  }
  // The playlists with no curator link to a page (ADR 0266 item 6).
  const noCurator = unlinkedPlaylists(list).length;
  if (noCurator > 0) {
    rows.push({
      id: 'group-no-curator', group: 'no-curator', label: t('shell-no-curator-yet'), dot: null,
      count: noCurator, countText: t('shell-count-playlists', { count: noCurator }), countLabel: t('shell-count-playlists', { count: noCurator }), current: shown('no-curator'), opens: !shown('no-curator'),
    });
  }
  // The feeds that the editor does not open (ADR 0090 item 2).
  const other = otherFeeds(list).length;
  if (other > 0) {
    rows.push({
      id: 'group-other', group: 'other', label: t('shell-other-feeds'), dot: null,
      count: other, countText: t('shell-count-feeds', { count: other }), countLabel: t('shell-count-feeds', { count: other }), current: shown('other'), opens: !shown('other'),
    });
  }
  const podcasts = list.filter(isPodcast).length;
  if (podcasts > 0) rows.push({
    id: 'group-podcasts', group: 'podcasts', label: t('shell-podcasts'), dot: null,
    count: podcasts, countText: t('shell-count-podcasts', { count: podcasts }), countLabel: t('shell-count-podcasts', { count: podcasts }),
    current: shown('podcasts'), opens: !shown('podcasts'),
  });
  return rows;
}

// The feeds that are not a publisher feed and not a release (ADR 0090
// item 2).
export function otherFeeds(feeds) {
  return feeds.filter((feed) => !isPublisher(feed) && !isRelease(feed) && !isPodcast(feed));
}

// The IDs of each feed above and below `owner`, from the levels that the
// core gives (ADR 0254 item 9).
function relatedLevels(feeds, owner) {
  const byId = new Map(feeds.map((feed) => [feed.id, feed]));
  const found = new Set();
  const walk = (feed, key) => {
    for (const id of (feed && feed[key]) || []) {
      if (found.has(id)) continue;
      found.add(id);
      walk(byId.get(id), key);
    }
  };
  walk(owner, 'parent_ids');
  walk(owner, 'child_ids');
  return found;
}

// The core supplies the no-artist set (ADR 0322 item 13).
export function unlinkedReleases(feeds) {
  return (feeds || []).filter((feed) => feed.no_artist === true);
}

// The key that compares two names for a proposal, as `name_match_key` of the
// core. An address and a Nostr key keep the identity key.
export function nameMatchKey(name) {
  const key = sortKey(String(name ?? ''));
  return key.includes('@') || key.startsWith('npub1') ? key : foldMatchText(key) || key;
}

// True when a text contains the text of a search field, as `name_contains` of
// the core. A text of symbols only has no match form, and its identity key
// replaces it. An empty search field matches each text.
export function nameMatches(texts, query) {
  const typed = String(query ?? '');
  if (typed.trim() === '') return true;
  const form = foldMatchText(typed) === '' ? sortKey : foldMatchText;
  const wanted = form(typed);
  return texts.some((text) => form(String(text ?? '')).includes(wanted));
}

// The line for the releases of a name group that Studio cannot write (ADR 0383
// item 150).
function readOnlyLine(count) {
  if (count === 0) return null;
  return t('shell-studio-cannot-write-releases', { count });
}

// Group only the shown rows (ADR 0322 items 14 and 15, ADR 0344).
export function artistNameGroups(rows, feeds) {
  const list = feeds || [];
  const byId = new Map(list.map((feed) => [feed.id, feed]));
  const pages = byName(list.filter((feed) => isPublisher(feed) && pageHasHost(feed)
    && (feed.publisher_roles || []).includes('artist')), displayTitle);
  const groups = new Map();
  for (const row of byName(rows, (row) => row.title)) {
    const author = byId.get(row.id)?.author || '';
    const key = nameMatchKey(author);
    if (!groups.has(key)) groups.set(key, { key, name: key ? author : t('shell-no-artist-name'), rows: [] });
    groups.get(key).rows.push(row);
  }
  return [...groups.values()].sort((a, b) => !a.key ? 1 : !b.key ? -1 : compareNames(a.name, b.name))
    .map((group) => ({ ...group, writable: group.rows.filter((row) => !isReadOnly(byId.get(row.id))) }))
    .map((group) => ({
      ...group,
      readOnlyLine: readOnlyLine(group.rows.length - group.writable.length),
      count: group.rows.length,
      countText: [group.name, t('shell-count-releases', { count: group.rows.length })].join(' · '),
      match: group.key ? pages.find((page) => nameMatchKey(page.title) === group.key) || null : null,
      pages,
      needsStep: byName(list.filter((feed) => isPublisher(feed)
        && (!hasRole(feed) || (feed.publisher_roles || []).includes('artist'))
        && pageStepState(feed)), displayTitle),
    }));
}

export function pageHasHost(feed) {
  return feed.has_host ?? (feed.connector_id != null);
}

// Missing parts of a page are display values (ADR 0350 items 8 and 13).
export function pageStepState(feed) {
  return [!hasRole(feed) && t('shell-no-role'), !pageHasHost(feed) && t('shell-no-file-host')].filter(Boolean).join(' · ');
}

// One menu gives each artist page one time (ADR 0344 items 2 to 6).
export function artistMenuItems(group) {
  const match = group.key ? group.match : null;
  const pages = [
    ...(match ? [{ id: match.id, label: displayTitle(match), line: t('shell-same-name-as-these-releases') }] : []),
    ...group.pages.filter((page) => page.id !== match?.id)
      .map((page) => ({ id: page.id, label: displayTitle(page) })),
  ];
  const steps = (group.needsStep || []).map((feed) => ({
    id: feed.id, step: true, label: displayTitle(feed), line: pageStepState(feed),
  }));
  return [...pages,
    ...(steps.length ? [{ heading: true, label: t('shell-needs-a-step-first') }, ...steps] : []),
    ...(pages.length || steps.length ? [{ separator: true }]
      : [{ heading: true, label: t('shell-no-artist-page-that-studio') }]),
    { make: true, label: t('shell-make-an-artist-page') }];
}

// The host name of a feed address, or null when the text is not an address.
function addressHost(url) {
  try { return new URL(url).host || null; } catch { return null; }
}

// The rows of the group "On Music Index" of the add releases sheet (ADR 0383
// item 71). `hits` are the feeds of the search. `picked` are the selected hits,
// and a selected hit stays when the search text changes. `items` are the
// `remote_items` of the draft of the artist page. A hit with no address has no
// row, because the request needs the address.
function musicIndexRows(hits, picked, items) {
  const listed = (items || []).filter((entry) => !entry.item_guid);
  const onPage = (hit) => listed.some((entry) => (entry.feed_guid
    ? entry.feed_guid.toLowerCase() === hit.feed_guid.toLowerCase() : entry.feed_url === hit.feed_url));
  const shown = new Set((hits || []).map((hit) => hit.feed_guid));
  return [...(hits || []), ...picked.filter((hit) => !shown.has(hit.feed_guid))]
    .filter((hit) => /^music(l)?$/i.test(hit.medium || '') && hit.feed_url && !(hit.in_studio_id != null && hit.writable === true))
    .map((hit) => ({ ...hit, host: addressHost(hit.feed_url), listed: onPage(hit) }));
}

// Add a hit of Music Index to the selection, or remove it.
export function toggleMusicIndexPick(picked, hit) {
  return picked.some((row) => row.feed_guid === hit.feed_guid)
    ? picked.filter((row) => row.feed_guid !== hit.feed_guid) : [...picked, hit];
}

// The line under the result line. It shows with a selection from Music Index
// (ADR 0383 item 71).
function ownerLine(picked) {
  if (picked.length === 0) return null;
  if (picked.length > 1) return t('shell-the-owner-of-each-release');
  return t('shell-the-owner-of-one-release', { title: searchFeedTitle(picked[0]).title });
}

// The selection aid changes no feed values (ADR 0322 items 17 to 19, ADR 0383
// item 71). The count includes the releases of the collection and of Music Index.
export function addReleasesSheet(feeds, artist, query = '', selected = null, { hits = [], picked = [], items = [] } = {}) {
  const key = nameMatchKey(artist.title);
  const free = unlinkedReleases(feeds).filter((feed) => !isReadOnly(feed));
  const rows = byName(free, displayTitle).map((feed) => ({
    id: feed.id, title: displayTitle(feed), author: feed.author || '',
    checked: nameMatchKey(feed.author) === key,
  }));
  const selectedIds = rows.filter((row) => selected === null ? row.checked : selected.includes(row.id)).map((row) => row.id);
  const musicIndex = musicIndexRows(hits, picked, items);
  const chosen = musicIndexRows([], picked, items).filter((row) => !row.listed);
  const count = selectedIds.length + chosen.length;
  return {
    title: t('shell-add-releases-to', { title: displayTitle(artist) }),
    selectedIds,
    count,
    button: t('shell-add-releases', { count }),
    ready: count > 0,
    result: t('shell-the-selected-releases-go-on', { title: displayTitle(artist) }),
    ownerLine: ownerLine(chosen),
    musicIndex,
    musicIndexSelected: chosen.map((row) => row.feed_guid),
    musicIndexRequest: chosen.map((row) => ({ feed_guid: row.feed_guid, feed_url: row.feed_url })),
    musicIndexHint: query.trim() === '' ? t('shell-enter-a-name-to-search') : null,
    // The two groups of the collection do not show when it has no free release.
    groups: rows.length === 0 ? [] : [true, false].map((same) => ({
      title: same ? t('shell-same-artist-name') : t('shell-in-your-collection'),
      rows: rows.filter((row) => row.checked === same
        && nameMatches([row.title, row.author], query))
        .map((row) => ({ ...row, checked: selectedIds.includes(row.id) })),
    })),
  };
}

// The cover of a feed row. The row has the `itunes:image` as `image` and
// the address of the RSS image as `rss_image_url`. The cover rule is in
// `cover.js` (ADR 0060). A feed with no cover gives `null`.
export function feedCover(feed) {
  const rssImage = feed.rss_image_url ? { url: feed.rss_image_url } : null;
  return coverOf({ image: feed.image ?? null, rss_image: rssImage }) || null;
}

// The label of each draft state of a release row (ADR 0345 items 38 and 67).
const DRAFT_LABELS = {
  get new() { return t('shell-new-not-written'); },
  get changed() { return t('shell-saved-not-written'); },
  get unchanged() { return t('shell-no-edits-in-studio'); },
  get none() { return t('shell-no-edits-in-studio'); },
};

// The name of the host of a feed. A feed with no connector is read-only.
function hostOf(feed, connectors) {
  if (!feed.connector_id) return t('shell-read-only');
  const connector = (connectors || []).find((c) => c.id === feed.connector_id);
  return connector ? connector.name : t('shell-unknown-file-host');
}

function letterOf(title) {
  return headingLetter(orderKey(String(title ?? '')));
}

export function compareNames(a, b) {
  return compareKeys(orderKey(String(a ?? '')), orderKey(String(b ?? '')));
}

// A copy of `list` in the name order of `compareNames`. `nameOf` gives the
// name of an entry.
export function byName(list, nameOf) {
  return (list || []).slice().sort((a, b) => compareNames(nameOf(a), nameOf(b)));
}

function compareAz(a, b) {
  return compareNames(displayTitle(a), displayTitle(b))
    || Number(a.id) - Number(b.id);
}

// The first letter of each group of rows, in sequence (ADR 0153 item 2).
// Each row has a `title` and an `id`.
export function letterGroups(rows) {
  const groups = [];
  for (const row of rows) {
    const letter = letterOf(row.title);
    if (groups.length === 0 || groups[groups.length - 1].letter !== letter) {
      groups.push({ letter, firstId: row.id });
    }
  }
  return groups;
}

// The names of each sort (ADR 0155 item 1, ADR 0085 item 4). A reversed list
// names its reversed order (musicindex ADR 0054 R-LIST-13 item 2).
const SORT_LABELS = { get newest() { return t('shell-newest'); }, get az() { return t('shell-a-to-z'); } };
const REVERSED_SORT_LABELS = { get newest() { return t('shell-oldest'); }, get az() { return t('shell-z-to-a'); } };

// The name of a sort, in the usual order or in the reversed order.
export function sortLabel(sort, reversed) {
  return (reversed ? REVERSED_SORT_LABELS : SORT_LABELS)[sort];
}

// The index of the segment that gets the focus after a key in a segmented
// control (musicindex ADR 0051 R-SEG-1 item 7, ADR 0157). Left and Right move
// one segment and wrap, as on musicindex.org. Home and End go to the first
// and the last segment. Each other key gives null. A key moves only the focus:
// Enter or Space selects the segment, as on musicindex.org.
export function segmentKey(index, count, key) {
  if (count === 0) return null;
  switch (key) {
    case 'ArrowRight': return (index + 1) % count;
    case 'ArrowLeft': return (index - 1 + count) % count;
    case 'Home': return 0;
    case 'End': return count - 1;
    default: return null;
  }
}

// The entries of a sort menu: each sort, then its reversed direction, as
// words (musicindex ADR 0054 R-LIST-13 item 2, ADR 0155).
export function sortEntries(sorts) {
  return sorts.flatMap((sort) => [false, true].map((reversed) => ({ sort, reversed, label: sortLabel(sort, reversed) })));
}

// ---- Overview (ADR 0263 items 3 to 5, ADR 0264) ----

// The filters of Overview, in sequence (ADR 0263 item 3). The first one is the
// default.
export const OVERVIEW_FILTERS = ['all', 'releases', 'playlists'];
const OVERVIEW_FILTER_LABELS = {
  get all() { return t('shell-all'); },
  get releases() { return t('shell-releases'); },
  get playlists() { return t('shell-playlists'); },
};

// The filter of an Overview view. A value that is not known gives "all".
export const overviewFilter = (view) => (view && OVERVIEW_FILTERS.includes(view.filter) ? view.filter : 'all');

// A feed with the medium `music` (an album, an EP or a single) is a release in
// the words of Overview. A playlist is not a release (ADR 0263 item 3).
const isAlbum = (feed) => (feed.medium || '').toLowerCase() === 'music';

// The pages of `feed` with `role` in its `publisher_ids`, as feeds.
function pagesWithRole(feed, byId, role) {
  return (feed.publisher_ids || []).map((id) => byId.get(id))
    .filter((page) => page && isPublisher(page) && (page.publisher_roles || []).includes(role));
}

// The pages of a playlist whose link holds the role `curator`, as feeds. The
// roles of each link come from `publisher_link_roles`, in the sequence of
// `publisher_ids` (ADR 0266 item 7). The role set of the page has no effect
// (ADR 0266 item 3). A feed with no `publisher_link_roles` has no page.
function curatorPages(feed, byId) {
  const roles = feed.publisher_link_roles || [];
  return (feed.publisher_ids || [])
    .filter((id, index) => (roles[index] || []).includes('curator'))
    .map((id) => byId.get(id))
    .filter((page) => page && isPublisher(page));
}

// The playlists with no curator link to a page of the collection (ADR 0266
// item 6).
export function unlinkedPlaylists(feeds) {
  const byId = new Map((feeds || []).map((feed) => [feed.id, feed]));
  return (feeds || []).filter((feed) => isPlaylist(feed) && curatorPages(feed, byId).length === 0);
}

// The release date of a tile as a date text, such as "Oct 29, 2026", from the
// RFC 3339 text of the core (musicindex ADR 0085 R-DATE-1 item 1). Studio does
// not change the zone of the date. A value that is not a date gives null.
const dateText = (value) => displayDate(value);

// The instant of a release date in milliseconds, or null (ADR 0264 item 4).
function instantOf(feed) {
  const at = Date.parse(feed.release_date);
  return Number.isNaN(at) ? null : at;
}

// The order of two tiles below a heading (ADR 0264 item 4): the newest
// instant first, then the tiles with no date, then A to Z for equal values.
function compareTiles(a, b) {
  const x = instantOf(a);
  const y = instantOf(b);
  if (x !== y && x !== null && y !== null) return y - x;
  if ((x === null) !== (y === null)) return x === null ? 1 : -1;
  return compareAz(a, b);
}

// The API gives group IDs. The sheet sorts their rows by title (ADR 0322 items 8 to 11).
export function sameGuidGroups(list, connectors = []) {
  const groups = new Map();
  for (const feed of byName(list, (row) => row.title)) {
    if (feed.same_guid_group == null) continue;
    const id = feed.same_guid_group;
    if (!groups.has(id)) groups.set(id, { id, feeds: [] });
    groups.get(id).feeds.push({
      ...feed,
      title: feed.title || t('shell-untitled-feed'),
      address: feed.public_url || feed.path || '',
      host: connectors.find((host) => host.id === feed.connector_id)?.name || t('shell-no-file-host'),
    });
  }
  return [...groups.values()].filter((group) => group.feeds.length > 1);
}

// The model of Overview (ADR 0263 items 3 to 5, ADR 0264). `filter` is
// "all", "releases" or "playlists". `query` is the text of the search, and
// `marked` is the ID of the feed that the last Back selection left marked.
// The function lists the feed list fields as they are (ADR 0065). It gives:
// - `filters`: the segments of the filter, each with `id`, `label` and `current`.
// - `countsText`: the counts line, with no count of zero.
// - `notices`: rows with `id`, `text` and a `view` or sheet `action`.
// - `parts`: the release part, then the playlist part. A part with no tile that
//   shows is not in the list. A part has `id` and `headings`.
// - `empty` and `emptyText`: true when no tile shows, and the text for it.
// A heading has `id`, `level` (1 or 2), `title`, `feedId` (null for a heading
// that opens nothing), `view`, `count`, `countLabel`, `tiles` and `children`.
// A tile has `key`, `id`, `title`, `date`, `dot`, `glow`, `image`, `marked`
// and `view`.
export function overviewModel({ feeds, filter = 'all', query = '', marked = null }) {
  const list = Array.isArray(feeds) ? feeds : [];
  const byId = new Map(list.map((feed) => [feed.id, feed]));
  // The sequence of the tree is the sequence of the Catalog rows, with each
  // row open. A page below two pages has the place of its first row.
  const place = new Map();
  groupDestinations(list, { name: 'overview' }, [], { all: true })
    .filter((row) => row.key !== undefined)
    .forEach((row) => { if (!place.has(row.group)) place.set(row.group, place.size); });
  const byTree = (a, b) => (place.has(a.id) ? place.get(a.id) : place.size) - (place.has(b.id) ? place.get(b.id) : place.size)
    || compareAz(a, b);
  const first = (pages) => pages.slice().sort(byTree)[0] || null;
  const shown = { all: ['releases', 'playlists'], releases: ['releases'], playlists: ['playlists'] }[filter] || ['releases', 'playlists'];

  const search = typeof query === 'string' ? query.trim() : '';
  const matches = (feed) => {
    if (!search) return true;
    const pages = ['artist', 'label', 'curator'].flatMap((role) => pagesWithRole(feed, byId, role));
    return nameMatches([feed, ...pages].map(displayTitle), search);
  };
  const tile = (feed, scope) => {
    const kind = feedKind(feed);
    const date = dateText(feed.release_date);
    return {
      key: `${scope}-${feed.id}`,
      id: feed.id,
      title: displayTitle(feed),
      date,
      dot: kind.dot,
      glow: kindGlow(kind),
      image: feedCover(feed),
      marked: feed.id === marked,
      view: openFeedView(feed.id, false, undefined),
    };
  };
  const heading = (id, level, page, title, feedsBelow, children = []) => {
    const tiles = children.length > 0 ? [] : feedsBelow.slice().sort(compareTiles).map((feed) => tile(feed, id));
    const count = children.length > 0 ? children.reduce((sum, child) => sum + child.count, 0) : tiles.length;
    return {
      id,
      level,
      title,
      feedId: page ? page.id : null,
      view: page ? openFeedView(page.id, false, undefined) : null,
      count,
      tiles,
      children,
    };
  };

  // The release part (ADR 0264 items 1 to 3). Each album goes below the first
  // artist page and the first label page of its links. A page that is the
  // artist page of the album is not also its label page.
  const albums = shown.includes('releases') ? list.filter((feed) => isAlbum(feed) && matches(feed)) : [];
  const labels = new Map();
  const independent = new Map();
  const noArtist = [];
  for (const album of albums) {
    const artist = first(pagesWithRole(album, byId, 'artist'));
    const label = first(pagesWithRole(album, byId, 'label').filter((page) => !artist || page.id !== artist.id));
    const slot = artist ? artist.id : 'none';
    if (label) {
      if (!labels.has(label.id)) labels.set(label.id, new Map());
      const artists = labels.get(label.id);
      if (!artists.has(slot)) artists.set(slot, []);
      artists.get(slot).push(album);
    } else if (artist) {
      if (!independent.has(slot)) independent.set(slot, []);
      independent.get(slot).push(album);
    } else {
      noArtist.push(album);
    }
  }
  const artistHeadings = (scope, artists) => {
    const rows = [...artists.keys()].filter((key) => key !== 'none').map((id) => byId.get(id)).sort(byTree)
      .map((page) => heading(`${scope}-artist-${page.id}`, 2, page, displayTitle(page), artists.get(page.id)));
    if (artists.has('none')) rows.push(heading(`${scope}-no-artist`, 2, null, t('shell-no-artist-yet'), artists.get('none')));
    return rows;
  };
  const releaseHeadings = [...labels.keys()].map((id) => byId.get(id)).sort(byTree)
    .map((page) => heading(`label-${page.id}`, 1, page, displayTitle(page), [], artistHeadings(`label-${page.id}`, labels.get(page.id))));
  if (independent.size > 0) releaseHeadings.push(heading('independent', 1, null, t('shell-independent'), [], artistHeadings('independent', independent)));
  if (noArtist.length > 0) releaseHeadings.push(heading('no-artist', 1, null, t('shell-no-artist-yet'), noArtist));

  // The playlist part (ADR 0264 item 5). A playlist below two curator pages
  // shows below each one.
  const playlists = shown.includes('playlists') ? list.filter((feed) => isPlaylist(feed) && matches(feed)) : [];
  const curators = new Map();
  const noCurator = [];
  for (const playlist of playlists) {
    const pages = curatorPages(playlist, byId);
    if (pages.length === 0) noCurator.push(playlist);
    for (const page of pages) {
      if (!curators.has(page.id)) curators.set(page.id, []);
      curators.get(page.id).push(playlist);
    }
  }
  const playlistHeadings = [...curators.keys()].map((id) => byId.get(id)).sort(byTree)
    .map((page) => heading(`curator-${page.id}`, 1, page, displayTitle(page), curators.get(page.id)));
  if (noCurator.length > 0) playlistHeadings.push(heading('no-curator', 1, null, t('shell-no-curator-yet'), noCurator));

  const podcasts = filter === 'all' ? list.filter((feed) => isPodcast(feed) && matches(feed)) : [];
  const parts = [{ id: 'releases', headings: releaseHeadings }, { id: 'playlists', headings: playlistHeadings },
    { id: 'podcasts', headings: podcasts.length ? [heading('podcasts', 1, null, t('shell-podcasts'), podcasts)] : [] }]
    .filter((part) => part.headings.length > 0);

  // The counts line and the notice rows (ADR 0263 item 3). The counts cover
  // the whole collection, not the filter or the search. Each page counts
  // once, at the heading of the Catalog that its first role gives (ADR 0253
  // item 15), so that Overview and the left panel agree.
  const pages = list.filter(isPublisher);
  const roleCount = (role) => pages.filter((feed) => HEADING_ROLES[headingIndex(feed)] === role).length;
  const countsText = [
    [roleCount('hosting'), (count) => t('shell-count-publishers', { count })],
    [roleCount('label'), (count) => t('shell-count-labels', { count })],
    [roleCount('artist'), (count) => t('shell-count-artists', { count })],
    [roleCount('curator'), (count) => t('shell-count-curators', { count })],
    [list.filter(isAlbum).length, (count) => t('shell-count-releases', { count })],
    [list.filter(isPlaylist).length, (count) => t('shell-count-playlists', { count })],
    [list.filter(isPodcast).length, (count) => t('shell-count-podcasts', { count })],
  ].filter(([n]) => n > 0).map(([n, text]) => text(n)).join(' · ');
  const notices = [];
  const noArtistCount = unlinkedReleases(list).length;
  if (noArtistCount > 0) {
    notices.push({
      id: 'no-artist',
      text: t('shell-releases-have-no-artist', { count: noArtistCount }),
      view: { name: 'releases', group: 'none' },
    });
  }
  const noCuratorCount = unlinkedPlaylists(list).length;
  if (noCuratorCount > 0) {
    notices.push({
      id: 'no-curator',
      text: t('shell-playlists-have-no-curator', { count: noCuratorCount }),
      view: { name: 'releases', group: 'no-curator' },
    });
  }
  // A feed that Studio has not written has the draft state "new" or "changed"
  // (ADR 0259 item 5). The notice opens the first one: the pages in the
  // sequence of the tree, then the rows in the sequence of the list.
  const unwritten = notWrittenFeeds(list);
  if (unwritten.length > 0) {
    const count = unwritten.length;
    notices.push({
      id: 'not-written',
      text: unwritten.some(isPersonFeed)
        ? t('shell-feeds-are-not-written', { count })
        : t('shell-pages-and-releases-are-not-written', { count }),
      view: { name: 'releases', group: 'not-written' },
    });
  }

  const sameGuidCount = list.filter((feed) => feed.same_guid_group != null).length;
  if (sameGuidCount > 0) notices.push({
    id: 'same-guid',
    text: t('shell-feed-files-have-the-same-guid', { count: sameGuidCount }),
    action: 'same-guid',
  });

  const empty = parts.length === 0;
  return {
    filter,
    filters: OVERVIEW_FILTERS.map((id) => ({ id, label: OVERVIEW_FILTER_LABELS[id], current: id === filter })),
    query,
    countsText,
    notices,
    parts,
    empty,
    emptyText: search ? t('shell-nothing-has', { search }) : filter === 'playlists' ? t('shell-no-playlists-yet') : t('shell-no-releases-yet'),
  };
}

// The list page of one group below the Catalog (ADR 0263 item 9a). `marked`
// is the ID of the feed that the last Back selection left marked. The group
// 'none' gives the releases with no artist page (ADR 0085 items 3 and 4). The
// group 'no-curator' gives the playlists with no curator page (ADR 0263 item
// 11). The group 'other' gives the feeds that Studio does not edit. A list
// page has the sequence of Overview, the search, no sort and no letters, and
// a row with the release date and the artist or curator. Overview has its own
// model, `overviewModel`. The release list of a page is `releaseRows`.
export function releasesList({ feeds, connectors, marked, group, query = '' }) {
  const list = Array.isArray(feeds) ? feeds : [];
  let chosen = [];
  let head = null;
  if (group === 'none') {
    chosen = unlinkedReleases(list);
    head = { id: null, title: t('shell-no-artist-yet'), typeLabel: null, dot: null, note: t('shell-these-releases-have-no-artist') };
  } else if (group === 'no-curator') {
    chosen = unlinkedPlaylists(list);
    head = { id: null, title: t('shell-no-curator-yet'), typeLabel: null, dot: null, note: t('shell-these-playlists-have-no-curator') };
  } else if (group === 'podcasts') {
    chosen = list.filter(isPodcast);
    head = { id: null, title: t('shell-podcasts'), typeLabel: null, dot: null, note: null };
  } else if (group === 'other') {
    chosen = otherFeeds(list);
    head = { id: null, title: t('shell-other-feeds'), typeLabel: null, dot: null, note: t('shell-studio-edits-albums-playlists-and') };
  } else if (group === 'not-written') {
    chosen = notWrittenFeeds(list);
    head = { id: null, title: t('shell-not-written-count', { count: chosen.length }), typeLabel: null, dot: null, note: null };
  }
  const sorted = group === 'not-written' ? chosen : chosen.slice().sort(compareTiles);
  const search = typeof query === 'string' ? query.trim() : '';
  const matches = (feed) => {
    if (!search) return true;
    const titles = [displayTitle(feed), ...(group === 'none' ? [feed.author || ''] : []), ...(feed.publisher_ids || []).map((id) => list.find((item) => item.id === id)).filter(Boolean).map(displayTitle)];
    return nameMatches(titles, search);
  };
  const filtered = search ? sorted.filter(matches) : sorted;
  const rows = filtered.map((feed) => ({
    id: feed.id,
    title: displayTitle(feed),
    typeLabel: feedKind(feed).label,
    countText: trackCountText(feed.track_count),
    dot: feedKind(feed).dot,
    glow: kindGlow(feedKind(feed)),
    host: hostOf(feed, connectors),
    image: feedCover(feed),
    draftLabel: DRAFT_LABELS[feed.draft_state] || t('shell-no-edits-in-studio'),
    // A feed that apps do not list (ADR 0063).
    hidden: feed.hidden === true,
    marked: feed.id === marked,
    artistLine: typeof feed.author === 'string' && feed.author.trim()
      ? (isPlaylist(feed) ? t('shell-curator-line', { curator: feed.author.trim() }) : t('shell-artist-line', { artist: feed.author.trim() }))
      : null,
    date: dateText(feed.release_date),
  }));
  return { head, rows };
}

// ---- Navigation (musicindex ADR 0080 R-NAV-2) ----
// The state is { entries, index }. Each function gives a new state and does
// not change its argument.

// The state with one entry, the view at the start.
export function startNav(view) {
  return { entries: [view], index: 0 };
}

// A new view. It drops each entry after the current one.
export function pushNav(nav, view) {
  const entries = [...nav.entries.slice(0, nav.index + 1), view];
  return { entries, index: entries.length - 1 };
}

// A new view that the user opens. On a narrow window a track is a part of the
// outline. Thus a track that opens from the page of its feed gets the outline
// below it (ADR 0373 item 7).
export function pushView(nav, view, narrow, feed) {
  const current = nav.entries[nav.index];
  const fromFeedPage = narrow && !isPodcast(feed || {}) && view.name === 'feed' && view.page === 'track'
    && current?.name === 'feed' && current.id === view.id && current.page !== 'track';
  if (!fromFeedPage) return pushNav(nav, view);
  return pushNav(pushNav(nav, { name: 'outline', id: view.id, ...(view.from ? { from: view.from } : {}) }), view);
}

// Back. From a feed or its outline, the Overview entry before it keeps its
// scroll and gets the feed as its marked row. From a feed or an outline at
// index 0, an Overview entry with the marked feed goes before it.
export function backNav(nav) {
  const { entries, index } = nav;
  const current = entries[index];
  if (current && isFeedView(current)) {
    if (index === 0) {
      return { entries: [{ name: 'overview', marked: current.id }, ...entries], index: 0 };
    }
    const next = entries.slice();
    const before = entries[index - 1];
    if (before.name === 'overview' || before.name === 'releases') next[index - 1] = { ...before, marked: current.id };
    return { entries: next, index: index - 1 };
  }
  return { entries: entries.slice(), index: Math.max(0, index - 1) };
}

// The view that the link to Overview opens (ADR 0069, ADR 0263 item 1). The
// nearest Overview entry at or before the index gives its scroll, its filter
// and its search. The function does not change `nav`.
export function overviewView(nav, feedId) {
  const view = { name: 'overview', marked: feedId };
  for (let i = nav.index; i >= 0; i -= 1) {
    const entry = nav.entries[i];
    if (entry && entry.name === 'overview') {
      for (const key of ['filter', 'query']) if (entry[key] !== undefined) view[key] = entry[key];
      if (entry.scroll !== undefined) view.scroll = entry.scroll;
      break;
    }
  }
  return view;
}

// Forward. It moves to the next entry, when an entry is after the current one.
export function forwardNav(nav) {
  return { entries: nav.entries.slice(), index: canForward(nav) ? nav.index + 1 : nav.index };
}

// Back is possible above index 0, and from a feed or an outline at index 0.
// The root page has no back control, also at a later entry (musicindex ADR
// 0080 R-SHELL-2, R-TITLE-1 item 4). The browser Back still leaves it.
export function canBack(nav) {
  const current = nav.entries[nav.index];
  if (current && current.name === 'root') return false;
  return nav.index > 0 || isFeedView(current);
}

// Forward is possible when an entry is after the current one.
export function canForward(nav) {
  return nav.index < nav.entries.length - 1;
}

// The scroll position of the current entry.
export function setScroll(nav, y) {
  const entries = nav.entries.slice();
  entries[nav.index] = { ...entries[nav.index], scroll: y };
  return { entries, index: nav.index };
}

// ---- Narrow width (musicindex ADR 0080 R-SHELL-2, ADR 0318 items 11 to 14) ----

// The stack that a narrow window shows for one view. The entries go from the
// root page to the view, and the view is the last entry. The root page shows
// the Catalog tree (ADR 0254 item 10). `feeds` is the feed list, or null before
// it loads. The page of a publisher feed is directly above the root page, so
// its "‹ Catalog" goes back to the tree.
export function narrowStack(view, feeds = null) {
  const root = { name: 'root' };
  const overview = { name: 'overview' };
  switch (view.name) {
    case 'root': return [root];
    // Overview keeps its filter and its search (ADR 0263 item 8).
    case 'overview': return [root, view];
    // A list page below the Catalog is a page of the root (ADR 0085 item 7).
    case 'releases': return view.group === undefined ? [root, overview] : [root, view];
    // The People area (ADR 0203 items 36 and 64).
    case 'person':
    case 'wallet':
    case 'change-set': return inHosts(view) ? [root, { name: 'hosts' }, view]
      : inReleases(view) ? [root, overview, view] : [root, { name: 'people' }, view];
    case 'check': return [root, { name: 'people' }, { name: 'person', id: view.id }, view];
    // The feed page is the page below Overview. The outline page is below the
    // feed page (ADR 0223 item 8).
    case 'outline': {
      const feed = { name: 'feed', id: view.id, ...(view.from ? { from: view.from } : {}) };
      return [...narrowStack(feed, feeds), view];
    }
    case 'feed': {
      const own = (feeds || []).find((feed) => feed.id === view.id);
      if (own && isPublisher(own)) return [root, view];
      // A track is a part of the outline (ADR 0373 item 7).
      if (view.page === 'track') {
        const at = { id: view.id, ...(view.from ? { from: view.from } : {}) };
        const parent = own && isPodcast(own) ? 'feed' : 'outline';
        return [...narrowStack({ name: parent, ...at }, feeds), view];
      }
      // A release that opened from a page of a publisher feed goes back to
      // that page.
      return view.from
        ? [root, openFeedView(view.from.group, true, fromPath(pathOfFrom(view.from).slice(0, -1))), view]
        : [root, overview, view];
    }
    default: return [root, view];
  }
}

// The view of a feed on Overview. It is the feed view at each width
// (ADR 0223 item 8). The narrow page of the feed has the button Sections.
export function openFeedView(id, narrow, from) {
  const view = { name: 'feed', id };
  return from ? { ...view, from } : view;
}

// The view at a wide width. The outline has no wide view, so it becomes the
// feed, and the root page becomes Overview.
export function wideView(view) {
  if (view.name === 'outline') return { name: 'feed', id: view.id };
  if (view.name === 'root') return { name: 'overview' };
  return view;
}

// The view that an old record gives. A view `releases` with no group was the
// page Releases, and it opens Overview now. It keeps its marked feed and its
// scroll, and it drops `sort`, `reversed` and `view` (ADR 0263 item 8). A
// view `releases` with the ID of a publisher feed was the old group page of
// that feed. It opens the page of the feed, where the group Releases has the
// sequence of the feed (ADR 0263 item 12).
export function legacyView(view) {
  if (!view || view.name !== 'releases') return view;
  if (typeof view.group === 'number') return { name: 'feed', id: view.group };
  if (view.group !== undefined) return view;
  const next = { name: 'overview' };
  if (view.marked !== undefined) next.marked = view.marked;
  if (view.scroll !== undefined) next.scroll = view.scroll;
  return next;
}

// The navigation state of an old record, with `legacyView` for each entry.
export function legacyNav(nav) {
  return { ...nav, entries: nav.entries.map(legacyView) };
}

// The query text of an address without the keys that the page Releases used.
// An old address with `sort`, `reversed` or `view` opens Overview, and the
// address loses these keys (ADR 0263 item 8). Other keys stay.
export function addressSearch(search) {
  const params = new URLSearchParams(typeof search === 'string' ? search : '');
  ['sort', 'reversed', 'view'].forEach((key) => params.delete(key));
  const text = params.toString();
  return text ? `?${text}` : '';
}

// The navigation state for a new width of the window. A narrow window gets
// the stack of the view. A wide window gets the view alone.
export function widthNav(view, narrow, feeds = null) {
  if (!narrow) return startNav(wideView(view));
  const entries = narrowStack(view, feeds);
  return { entries, index: entries.length - 1 };
}

// The home button and the title button of musicindex ADR 0080 R-TITLE-1 show
// in the narrow layout on each page other than the root page.
export function showsRootButtons(nav, narrow) {
  if (!narrow || !nav) return false;
  const view = nav.entries[nav.index];
  return Boolean(view) && view.name !== 'root';
}

// The state after the home button or the title button (musicindex ADR 0080
// R-TITLE-1 item 4): the root page is a new entry after the current entry,
// and the entries after the current entry go. Back then opens the page that
// the person left, and Forward has no page. On the root page nothing moves.
export function rootNav(nav) {
  const current = nav.entries[nav.index];
  if (current && current.name === 'root') return nav;
  return pushNav(nav, { name: 'root' });
}

// The navigation state that fits a width. A state that already has the form
// of the width is kept, so that a reload keeps its history. Any other state
// becomes `widthNav` of its current view.
export function navAtWidth(nav, narrow, feeds = null) {
  const narrowForm = nav.entries[0].name === 'root';
  const wideForm = nav.entries.every((e) => e.name !== 'root' && e.name !== 'outline');
  if (narrow ? narrowForm : wideForm) return nav;
  return widthNav(nav.entries[nav.index], narrow, feeds);
}

export function readAgainClass(mediumView) {
  return mediumView?.menu ? 'button' : 'button primary';
}

export function discoveredHostView(group) {
  if (group.service) return { text: t('shell-studio-can-read-these-feeds-only', { service: group.service }), connect: false };
  return { text: t('shell-you-can-add-these-feeds'), connect: true };
}
