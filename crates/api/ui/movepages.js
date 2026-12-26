// The models of the sheets of a page action (ADR 0254 items 22 to 28), of the
// gather sheet and of the release credit fields. The functions have no Preact
// and no browser state. `editor.js` shows the sheets.
import { writableIds } from './recipients.js';
import { isEditable, isPublisher, isPlaylist, isPodcast, roleWord, headingIndex, placeText, feedKind, byName, compareNames, nameMatches, hasRole as hasAnyRole } from './shell.js';
import { nameList, t } from './text.js';

// The prefix of the value that opens the form of a new page (ADR 0240 item
// 14). The rest of the value is the role of the new page.
export const NEW_PAGE_PREFIX = 'new:';

// The writable pages of one role (ADR 0240 item 13), A to Z. A page that
// Studio cannot write has no connector.
export function writablePages(feeds, role) {
  return (feeds || []).filter((feed) => isPublisher(feed) && feed.connector_id && (feed.publisher_roles || []).includes(role));
}

function pagesOf(feeds, role) {
  return byName(writablePages(feeds, role), pageTitle);
}

function pageTitle(feed) {
  return feed.title || feed.path || t('movepages-untitled-page');
}

// The IDs of the pages above `page`, at any depth.
function ancestors(feeds, page) {
  const byId = new Map((feeds || []).map((feed) => [feed.id, feed]));
  const found = new Set();
  const pending = [...(page.parent_ids || [])];
  while (pending.length) {
    const id = pending.shift();
    if (found.has(id)) continue;
    found.add(id);
    pending.push(...((byId.get(id) && byId.get(id).parent_ids) || []));
  }
  return found;
}

// The sheets of a page action (ADR 0254 items 22 to 28). Each action has the
// question, the button, the role of the pages in the list, the list title and
// the hint. The `action` is the name that the route of packet 251c reads.
const PAGE_SHEETS = {
  sign_to_label: {
    question: (name) => t('movepages-which-label-releases', { name }), get button() { return t('movepages-sign'); }, pick: 'label', get search() { return t('movepages-search-for-a-label'); },
    get list() { return t('movepages-releases-on-the-new-label'); }, get none() { return t('movepages-select-a-label'); }, keeps: 'label',
  },
  change_label: {
    question: (name) => t('movepages-which-label-releases', { name }), get button() { return t('movepages-change-label'); }, pick: 'label', get search() { return t('movepages-search-for-a-label'); },
    get list() { return t('movepages-releases-on-the-new-label'); }, get none() { return t('movepages-select-a-label'); }, keeps: 'label',
  },
  go_independent: {
    question: (name) => t('movepages-make-independent', { name }), get button() { return t('movepages-go-independent'); }, pick: null, search: null,
    get list() { return t('movepages-releases-with-no-label-after'); }, none: '', keeps: 'label',
  },
  change_publisher: {
    question: (name) => t('movepages-who-publishes', { name }), get button() { return t('movepages-change-publisher'); }, pick: 'hosting', get search() { return t('movepages-search-for-a-publisher'); },
    get list() { return t('movepages-releases-that-change-publisher'); }, get none() { return t('movepages-select-a-publisher'); }, keeps: 'publisher',
  },
};

// The action names that a sheet can have.
export const PAGE_ACTION_NAMES = Object.keys(PAGE_SHEETS);

// The rank of a page, from `headingIndex`: 1 is a label and 3 is an artist.
const LABEL_RANK = 1;
const ARTIST_RANK = 3;

function hasRole(feed, role) {
  return (feed.publisher_roles || []).includes(role);
}

// The page actions follow ADR 0349 item 5 and ADR 0345 item 86, without
// "Open". A publisher and a curator have none. The menu shows an entry with
// `id` and `label`. "Choose a publisher…" and "Change publisher…" have the
// same action. The core decides each rule of the change (ADR 0065). This
// function reads only the pages that are above the page.
export function pageActions(page, feeds) {
  const rank = headingIndex(page);
  if (rank !== ARTIST_RANK && rank !== LABEL_RANK) return [];
  const above = [...ancestors(feeds, page)].map((id) => (feeds || []).find((feed) => feed.id === id)).filter(Boolean);
  const publisher = {
    id: 'change_publisher',
    label: above.some((feed) => hasRole(feed, 'hosting')) ? t('movepages-change-publisher-2') : t('movepages-choose-a-publisher'),
  };
  if (rank === LABEL_RANK) return [publisher];
  return (page.parent_ids || []).some((id) => hasRole((feeds || []).find((feed) => feed.id === id) || {}, 'label'))
    ? [{ id: 'change_label', label: t('movepages-change-label-2') }, { id: 'go_independent', label: t('movepages-go-independent-2') }]
    : [{ id: 'sign_to_label', label: t('movepages-sign-to-a-label') }, publisher];
}

// The Catalog row menu follows ADR 0349 items 4 to 6.
export function catalogRowMenu(page, feeds) {
  return [
    { id: 'open', label: t('movepages-open') },
    ...pageActions(page, feeds),
    { id: 'retire', label: t('movepages-retire-or-remove'), destructive: true, separatorBefore: true },
  ];
}

// The items of the menu ⋯ of a page head (ADR 0317 items 3 and 6). "Refresh"
// is the last item. It shows only on a feed that Studio can read again.
// "Versions" is an item only with the switch "Quieter editor bar" (ADR 0305
// item 37).
export function headMenuItems(actions, { canRefresh = false, busy = false, versions = false } = {}) {
  if (versions) {
    const refresh = headMenuItems([], { canRefresh, busy });
    return [...actions, { id: 'versions', label: t('movepages-versions'), separatorBefore: actions.length > 0 }, ...refresh];
  }
  if (!canRefresh) return actions;
  return [...actions, { id: 'refresh', label: busy ? t('movepages-refreshing') : t('movepages-refresh'), disabled: busy, separatorBefore: actions.length > 0 }];
}

// The narrow page menu opens the outline first (ADR 0319 items 7 and 9).
export function tabRowMenuItems(feed, headMenu) {
  if (isPublisher(feed) || !isEditable(feed)) return headMenu;
  return [{ id: 'outline', label: isPlaylist(feed) || isPodcast(feed) ? t('movepages-sections') : t('movepages-tracks-and-sections') },
    ...headMenu.map((entry, index) => index === 0 ? { ...entry, separatorBefore: true } : entry)];
}

export function narrowHeadMenuItems(feed, headMenu, musicIndexLink) {
  const items = tabRowMenuItems(feed, headMenu);
  const addressItems = [];
  if (feed.public_url) addressItems.push({ id: 'copy-address', label: t('movepages-copy-the-feed-address') });
  if (musicIndexLink) addressItems.push({ id: 'music-index', label: musicIndexLink.text,
    ...(musicIndexLink.href ? { href: musicIndexLink.href } : { disabled: true }) });
  // The separator shows only between the two groups of items.
  return [...items, ...addressItems.map((entry, index) => ({ ...entry, separatorBefore: index === 0 && items.length > 0 }))];
}

// The top drop area shows only when a parent label or a publisher is above the page.
export function topDropChanges(page, feeds) {
  const parents = new Set(page.parent_ids || []);
  const above = ancestors(feeds, page);
  return (feeds || []).some((feed) => (parents.has(feed.id) && hasRole(feed, 'label'))
    || (above.has(feed.id) && hasRole(feed, 'hosting')));
}

// The texts of the sheet of one action, or null for an unknown action.
export function pageSheet(page, action) {
  const sheet = PAGE_SHEETS[action];
  if (!sheet) return null;
  return {
    action,
    title: sheet.question(pageTitle(page)),
    button: sheet.button,
    role: sheet.pick,
    searchLabel: sheet.search,
    listTitle: sheet.list,
    noneHint: sheet.none,
    keeps: sheet.keeps,
  };
}

// The line "Now" of the sheet: the place of the page in music words. The
// preview route gives this line, and this text shows until its answer. A
// page with the role hosting and no publisher above it publishes its own
// releases, as in the place text of the core.
export function pageNow(page, feeds) {
  return placeText(page, feeds) || (hasRole(page, 'hosting') ? t('movepages-published-by', { title: pageTitle(page) }) : t('movepages-self-published'));
}

// The groups of a page sheet start with New (ADR 0267 item 2).
// The existing pages follow in title sequence. The search filters these pages only.
export function pageChoiceRows(feeds, page, action, query = '') {
  const sheet = PAGE_SHEETS[action];
  if (!sheet || sheet.pick === null) return [];
  const above = ancestors(feeds, page);
  const rows = pagesOf(feeds, sheet.pick)
    .filter((feed) => feed.id !== page.id && !ancestors(feeds, feed).has(page.id))
    .filter((feed) => nameMatches([pageTitle(feed)], query))
    .map((feed) => ({
      id: feed.id,
      title: pageTitle(feed),
      dot: feedKind(feed).dot,
      sub: sheet.pick === 'label' ? pageNow(feed, feeds) : t('movepages-count-pages', { count: (feed.child_ids || []).length }),
      now: above.has(feed.id),
    }));
  if (sheet.pick === 'hosting') {
    // A page with the role hosting publishes its own releases.
    const none = !hasRole(page, 'hosting') && !(feeds || []).some((feed) => above.has(feed.id) && hasRole(feed, 'hosting'));
    const label = t('movepages-self-published');
    if (nameMatches([label], query)) rows.unshift({ id: null, title: label, dot: null, sub: '', now: none });
  }
  return [
    { title: t('movepages-new'), rows: [{ id: `${NEW_PAGE_PREFIX}${sheet.pick}`, make: true, title: t('movepages-plus-make-a-new-page', { role: sheet.pick }) }] },
    { title: sheet.pick === 'label' ? t('movepages-labels') : t('movepages-publishers'), rows },
  ];
}

// The releases of the page, with their check marks (ADR 0254 item 25).
export function pageReleaseRows(feeds, page, checked) {
  const byId = new Map((feeds || []).map((feed) => [feed.id, feed]));
  return (page.release_ids || []).map((id) => ({
    id,
    title: byId.has(id) ? pageTitle(byId.get(id)) : t('movepages-untitled-release'),
    checked: checked.includes(id),
  }));
}

// The path and the query of the preview route (packet 251c). `releases` is
// `undefined` for the start selection, or a list of IDs.
export function previewPath(page, action, { selected = null, above = null, releases = undefined } = {}) {
  const query = [`action=${action}`];
  if (selected !== null && selected !== undefined) query.push(`page=${selected}`);
  if (above !== null && above !== undefined) query.push(`above=${above}`);
  if (releases !== undefined) query.push(`releases=${releases.join(',')}`);
  return `/feeds/${page.id}/page-change?${query.join('&')}`;
}

// The body of the change route (packet 251c). `selected` is `undefined` when
// the user selected no row, and `null` for "Self-published".
export function pageChangeBody(action, selected, releases) {
  return { action, page: selected ?? null, releases };
}

// The start selection that the preview gives (ADR 0254 item 28).
export function startSelection(preview) {
  return [...(preview?.start_selection || [])];
}

// The drop targets follow the row rank (ADR 0254 items 38 and 39).
// The parent row and each page below the dragged page take no drop.
export function pageDropRows(feeds, page, above = null) {
  const rank = headingIndex(page);
  if (!isPublisher(page) || ![ARTIST_RANK, LABEL_RANK].includes(rank)) return [];
  const labelAction = pageActions(page, feeds).find((entry) => ['change_label', 'sign_to_label'].includes(entry.id))?.id;
  const actions = [...(labelAction ? [labelAction] : []), 'change_publisher'];
  return actions.flatMap((action) => pageChoiceRows(feeds, page, action).flatMap((group) => group.rows)
    .filter((row) => !row.make)
    .filter((row) => row.id !== null && row.id !== above)
    .filter((row) => headingIndex(feeds.find((feed) => feed.id === row.id)) === (action === 'change_publisher' ? 0 : LABEL_RANK))
    .map((row) => ({ id: row.id, action })));
}

// A drop changes immediately only if the preview selects each release and shows a change.
// The core gives the selection and decides if anything changes (ADR 0065).
export function pageDropDecision(page, preview) {
  const selected = new Set(startSelection(preview));
  return preview?.result?.nothing_changes === false && (page.release_ids || []).every((id) => selected.has(id))
    ? 'change' : 'sheet';
}

// The top area removes the label and publisher with each release selected.
export function leaveAllBody(page) {
  return pageChangeBody('leave_all', null, [...(page.release_ids || [])]);
}

function placeNames(names, part) {
  if (names.length) return nameList(names);
  return part === 'publisher' ? t('movepages-place-self-published') : t('movepages-place-none');
}

// The values of a message about one change of a place.
function placeValues(change, now, after) {
  return { part: change.part, now: placeNames(now, change.part), after: placeNames(after, change.part) };
}

// The result part of the sheet (ADR 0254 item 25). The texts come from the
// preview that the route gives. No link rule runs here (ADR 0065).
// `selected` is `undefined` when the user selected no row. The result has
// `hint` or the lines `after`, `changes` and `keeps`, and `ready` for the
// button.
export function pageSheetResult(page, action, selected, preview) {
  const sheet = PAGE_SHEETS[action];
  const none = { hint: null, after: null, changes: null, keeps: null, ready: false };
  if (!sheet) return none;
  if (sheet.pick !== null && selected === undefined) return { ...none, hint: sheet.none };
  if (!preview) return none;
  const result = preview.result;
  if (result.nothing_changes) return { ...none, hint: t('movepages-nothing-changes-select-a-different') };
  const kept = result.kept_release_titles || [];
  const placeChanges = (result.place_changes || []).map((change) =>
    t('movepages-after-place-change', placeValues(change, change.now || [], change.after || [])));
  return {
    hint: null,
    after: placeChanges.length ? placeChanges : null,
    changes: (page.release_ids || []).length > 0 ? t('movepages-changes-releases', { count: result.changed_releases }) : null,
    keeps: kept.length > 0
      ? t('movepages-pages-keep', { count: kept.length, names: nameList(kept), role: sheet.keeps === 'publisher' ? 'hosting' : sheet.keeps })
      : null,
    ready: true,
  };
}

// The Add sheet shows writable pages and starts with no selection (ADR 0254 items 18 to 21).
// Each page below the sheet page has no row, because the core refuses it.
export function gatherPagesModel(feeds, level, role, selected = [], query = '') {
  const signing = headingIndex(level) === LABEL_RANK;
  const text = query.trim();
  const rows = (feeds || []).filter((feed) => isPublisher(feed) && feed.connector_id
    && (!hasAnyRole(feed) || (feed.publisher_roles || []).includes(role))
    && !ancestors(feeds, feed).has(level.id) && !(level.child_ids || []).includes(feed.id) && feed.id !== level.id)
    .sort((a, b) => compareNames(pageTitle(a), pageTitle(b)))
    .map((feed) => ({
      id: feed.id,
      title: pageTitle(feed),
      releases: (feed.release_ids || []).length,
      role: hasAnyRole(feed) ? feedKind(feed).label : t('movepages-no-role'),
      place: pageNow(feed, feeds),
      checked: (selected || []).includes(feed.id),
      noRole: !hasAnyRole(feed),
    }));
  const count = rows.filter((row) => row.checked).length;
  const owner = pageTitle(level);
  const publishTitle = role === 'artist'
    ? t('movepages-publish-an-artist-on', { title: owner })
    : t('movepages-publish-a-label-on', { title: owner });
  let result = null;
  let hint = null;
  if (count) {
    result = signing
      ? t('movepages-all-releases-then-come-out-on', { role, title: owner })
      : t('movepages-all-releases-are-then-published-by', { role, title: owner });
    hint = signing
      ? t('movepages-for-some-releases-use-change-label', { role })
      : t('movepages-for-some-releases-use-change-publisher', { role });
  }
  return {
    title: signing ? t('movepages-sign-an-artist-to', { title: owner }) : publishTitle,
    rows: rows.filter((row) => nameMatches([row.title], text)),
    selectedIds: rows.filter((row) => row.checked).map((row) => row.id),
    count,
    button: signing ? t('movepages-sign') : t('movepages-publish'),
    ready: count > 0,
    note: rows.some((row) => row.checked && row.noRole) ? t('movepages-a-page-with-no-role-gets', { role }) : null,
    result,
    hint,
    newLabel: text
      ? t('movepages-plus-make-a-new-page-named', { role, name: text })
      : t('movepages-plus-make-a-new-page', { role }),
  };
}

// Map the core credits to field words (ADR 0257). No link rule runs here.
export function releaseCreditFields(credits, feeds) {
  const followsLabel = credits.label !== null;
  const followLabel = followsLabel ? t('movepages-follow-the-label-again') : t('movepages-follow-the-artist-page-again');
  // Hint texts: operator choice of 2026-12-05 (ADR 0257 items 2, 3 and 5).
  const menus = ['artist', 'label', 'hosting'].map((role) => {
    const key = role === 'hosting' ? 'publisher' : role;
    const selected = credits[key];
    const pages = pagesOf(feeds, role).map((page) => [String(page.id), pageTitle(page)]);
    const value = selected ? (selected.id === null ? 'external' : String(selected.id)) : '';
    if (selected && !pages.some(([id]) => id === value)) pages.unshift([value, selected.title, true]);
    const others = credits[`other_${key}s`] || [];
    return {
      role, label: roleWord(role), value, changed: credits.changed_roles?.includes(role) === true,
      placeholder: role === 'artist' && !selected ? t('movepages-select-an-artist-page') : null,
      options: [...pages, ...(role === 'artist' ? [] : [['', role === 'label' ? t('movepages-independent-no-label') : t('movepages-self-published')]]),
        [`${NEW_PAGE_PREFIX}${role}`, t('movepages-new-page-choice', { role })]],
      hint: role === 'artist' ? t('movepages-for-two-artists-write-both')
        : role === 'hosting' && !credits.publisher_follows ? t('movepages-you-selected-the-publisher') : null,
      otherHint: others.length ? t('movepages-also-linked-in-the-file', { names: others.map((page) => page.title).join(', ') }) : null,
    };
  });
  return {
    menus,
    follows: credits.follows?.id ?? null,
    followLabel: credits.publisher_follows ? null : followLabel,
    followDisabled: credits.follows !== null && credits.follows.id === null,
    alias: credits.alias || '',
    aliasOpen: credits.alias !== null,
    aliasPlaceholder: credits.artist?.title || '',
    aliasHint: t('movepages-apps-show-as-the-artist', { name: credits.alias ?? credits.artist?.title ?? '' }),
  };
}

// The count uses the feed rows that a write sends (ADR 0267 item 7).
export function catalogChangeCount(set) {
  return set?.open ? t('movepages-changes-not-written', { count: writableIds(set).length }) : null;
}

// The group "What changes" of the Catalog Review (ADR 0290 items 15 to 20).
// The core gives each row with its place, its type fields and its artist
// page. A release row goes into the fold of its artist row when that row is
// in the list. A music feed shows its type only when the core gives `kind_shown`.
export function catalogReview(set) {
  if (set?.operation?.kind !== 'catalog') return null;
  const source = set.catalog_changes || [];
  const rows = source.map((row) => ({
    id: row.feed_id,
    title: [row.title || t('movepages-untitled-feed'), feedKind(row).label].filter(Boolean).join(' · '),
    artistTitle: row.title || t('movepages-untitled-feed'),
    placeChanges: (row.place_changes || []).map((change) => t('movepages-place-change', placeValues(change, change.now, change.after))),
    releases: [],
  }));
  const byId = new Map(rows.map((row) => [row.id, row]));
  const visible = [];
  source.forEach((entry, index) => {
    const row = rows[index];
    const artist = byId.get(entry.artist_page_id);
    if ((entry.medium || '').toLowerCase() === 'music' && artist && artist !== row) {
      artist.releases.push(row);
    } else {
      visible.push(row);
    }
  });
  for (const row of rows) {
    if (row.releases.length > 0) {
      row.foldTitle = t('movepages-releases-of', { count: row.releases.length, title: row.artistTitle });
    }
  }
  return {
    title: t('movepages-what-changes'),
    feedsTitle: t('movepages-feeds-that-studio-writes'),
    rows: visible,
  };
}
