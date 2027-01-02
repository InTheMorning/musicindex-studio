// The model of the add forms (ADR 0297, ADR 0042). These functions have no
// Preact and no browser state. `app.js` shows their rows and forms.
import { feedKind, kindGlow, publisherArt, headingIndex, pageStepState, pageHasHost, hasRole, nameMatches, nameMatchKey, releaseKindLabel, feedCover } from './shell.js';
import { foldMarks } from './name-keys.mjs';
import { errorStep } from './errors.js';
import { hostOf } from './failures.js';
import { megabytesText } from './assets.js';
import { listText, t } from './text.js';

// The entries of the add menu of Releases and of a page head (ADR 0261 items
// 1 to 3, ADR 0240 items 1 and 4). `release` is the add action of the artist
// of the page, or null when Release has no start parent. `head` is the feed of
// the page head, or null on the page Releases. On a hosting page or a label
// page, the menu has no Release and no role of the same rank or a higher rank,
// and each remaining role makes a page below the head.
export function addMenuEntries(release, head = null) {
  const roles = [['artist', t('addfeeds-artist')], ['label', t('addfeeds-label')], ['hosting', t('addfeeds-publisher')]];
  const rank = head ? headingIndex(head) : null;
  const publisherHead = head && (head.publisher_roles || []).some((role) => ['artist', 'label', 'hosting'].includes(role));
  const appliesRank = head && (head.publisher_roles || []).some((role) => role === 'label' || role === 'hosting');
  const below = Boolean(appliesRank && rank !== null && rank <= 1);
  const roleEntries = roles
    .filter(([role]) => !publisherHead || (appliesRank && (!below || headingIndex({ publisher_roles: [role] }) > rank)))
    .map(([role, label]) => ({ id: role, label, open: 'publisher', start: below ? { role, below_id: head.id } : { role } }));
  return [
    ...(below ? [] : [{ id: 'release', label: t('addfeeds-release'), open: 'album', start: release ? release.start : {} }]),
    ...roleEntries,
    { id: 'show', label: t('addfeeds-show'), open: 'show', start: {} },
    { id: 'playlist', label: t('addfeeds-playlist'), open: 'playlist', start: {} },
    { id: 'podcast', label: t('addfeeds-podcast'), open: 'podcast', start: {} },
  ];
}

// True when a row of the search is an artist: a role row with the role
// artist, or an inferred artist (ADR 0297 item 13).
export function addRowIsArtist(row) {
  const kind = row?.kind || {};
  return (kind.type === 'role' && (kind.roles || []).includes('artist')) || kind.type === 'inferred_artist';
}

// The artist and label rows of the search that a form shows (ADR 0297 item
// 2). A release form and an artist form show artists, and a label form shows
// labels. A show form and a playlist form show no role row. A row with no
// role shows in each form. The feed results of Music Index have no kind, so
// each form shows them.
export function addSearchRows(rows, type, role) {
  const wanted = type === 'album' ? ['artist'] : type === 'publisher' ? [role || 'artist'] : [];
  return (rows || []).filter((row) => {
    const kind = row.kind || {};
    if (kind.type === 'role') return (kind.roles || []).some((r) => wanted.includes(r));
    if (kind.type === 'inferred_artist') return wanted.includes('artist');
    return true;
  });
}

// The groups of a page search (ADR 0298 items 1 to 6). `indexRows` holds
// publisher page results. `indexFeeds` holds release results.
// `collectionFeeds` holds GET /feeds rows. `role` is the form role, and
// `query` is the typed text.
export function addPageSearchGroups(indexRows, indexFeeds, collectionFeeds, role, query = '') {
  const pages = Array.isArray(collectionFeeds) ? collectionFeeds : [];
  const collectionPages = [];
  const publisherFeeds = [];
  for (const feed of pages) {
    const feedRoles = feed.publisher_roles || [];
    if (feed.medium !== 'publisher' || !nameMatches([feed.title], query)) continue;
    if (hasRole(feed) && !feedRoles.includes(role)) continue;
    const stateLine = pageStepState(feed);
    collectionPages.push({ ...feed, typeLabel: feedKind(feed).label, stateLine,
      action: stateLine ? 'make-page-step' : 'open',
      button: stateLine ? `${pageStepButton(role)}…` : null });
  }
  for (const row of indexRows || []) {
    if (row.in_studio_id != null) continue;
    publisherFeeds.push({
      ...row,
      roleLabel: row.link?.role_text || t('addfeeds-no-role'),
      action: row.yours === true ? 'add' : 'make-page',
      line: row.yours === true ? null : t('addfeeds-makes-a-new-page-from-it', { role }),
    });
  }
  const releaseRows = (indexFeeds || []).map((row) => {
    const { kindLabel, line } = searchFeedWords(row);
    const { title, address } = searchFeedTitle(row);
    return { ...row, kindLabel, label: line || title, summary: line ? title : null, address };
  });
  return [
    { id: 'collection', title: t('addfeeds-in-your-collection'), rows: collectionPages },
    { id: 'publishers', title: t('addfeeds-publisher-feeds-on-music-index'), rows: publisherFeeds },
    { id: 'releases', title: t('addfeeds-releases-on-music-index'), rows: releaseRows },
  ].filter((group) => group.rows.length > 0);
}

// The title of a feed in the search results. A feed with no title also shows
// its address.
export function searchFeedTitle(row) {
  const title = row.title?.trim();
  if (title) return { title, address: null };
  return { title: row.kind_shown === 'playlist' ? t('addfeeds-untitled-playlist') : t('addfeeds-untitled-release'), address: row.feed_url || null };
}

// The type and artist of a feed in the search results (musicindex ADR 0080 R-WORD-1).
export function searchFeedWords(row) {
  const kindLabel = row.kind_shown === 'playlist' ? t('addfeeds-playlist') : releaseKindLabel(row.kind_shown);
  return { kindLabel, line: [kindLabel, row.artist].filter(Boolean).join(' · ') };
}

export function pageStepButton(role) {
  return t('addfeeds-make-it-a-page', { role });
}

// The step sheet shows only missing parts (ADR 0350 items 9 and 10).
export function makePageStep(feed, role, hostGroups = []) {
  const connect = { id: 'connect', label: t('addfeeds-connect-the-file-host-of'), icon: 'plus' };
  return {
    title: t('addfeeds-make-this-a-page', { title: String(feed.title), role }),
    roleLine: !hasRole(feed) ? t('addfeeds-studio-gives-this-feed-the-role', { role }) : null,
    hostPicker: !pageHasHost(feed),
    connect,
    hostGroups: [...hostGroups, { rows: [connect] }],
    button: pageStepButton(role),
  };
}

export function pageSearchPickStep(group, row) {
  if (group === 'publishers') return row.action === 'add' ? 'add' : 'copy';
  return 'found';
}

// The step after a release selection (ADR 0298 items 7 to 12).
export function foundReleaseStep(role, found = {}, pages = [], feeds = []) {
  const title = found.title || '';
  const page = (pages || []).find((item) => item && item.feed_guid);
  const collectionPage = page && foundPageInCollection(page, feeds);
  const makeButton = t('addfeeds-make-a-new-role-page', { role });
  const startTitle = page ? (page.title || collectionPage?.title || page.indexTitle || '')
    : role === 'artist' ? (found.artist || found.author || '') : '';
  if (page) return {
    line: t('addfeeds-names-this-publisher-feed', { title, role }),
    card: {
      ...page,
      title: startTitle,
      roleLabel: page.role_label,
      ...(collectionPage ? {
        image_url: feedCover(collectionPage),
        host: collectionPage.address_host || hostOf(collectionPage.public_url),
        stateLine: pageStepState(collectionPage),
        roleLabel: hasRole(collectionPage) ? (collectionPage.role_kind?.label || page.role_label) : null,
      } : {}),
    },
    makeNew: Boolean(startTitle),
    button: startTitle ? makeButton : null,
    startTitle,
    typeName: false,
    back: { label: t('addfeeds-results'), summary: title },
  };
  return startTitle
    ? { line: t('addfeeds-makes-a-new-page-from', { role, title }), card: null, makeNew: true, button: makeButton, startTitle, typeName: false, back: { label: t('addfeeds-results'), summary: title } }
    : { line: t('addfeeds-names-no-publisher-feed', { title, role }), card: null, makeNew: false, button: t('addfeeds-type-the-name'), typeName: true, back: { label: t('addfeeds-results'), summary: title } };
}

// The two import rows in the Music Index sheet (ADR 0297 item 3).
export function addSheetRows(hasHost) {
  return [
    ...(hasHost ? [{ id: 'folder', title: t('addfeeds-add-from-a-file-host') }] : []),
    { id: 'msp', title: t('addfeeds-add-from-msp-2-0') },
  ];
}

// The mark of a result in the add sheet (ADR 0297 items 6 and 7).
export function addResultMark(row) {
  if (row?.yours && row?.in_studio_id != null) return t('addfeeds-yours-in-studio');
  if (row?.yours) return t('addfeeds-yours');
  if (row?.in_studio_id != null) return t('addfeeds-in-studio');
  return null;
}

// The form start values of a found feed (ADR 0297 items 8 to 14).
export function addFoundValues(row, preview = {}, values = {}) {
  const found = {
    title: values.title || row?.title || '',
    author: preview.author || values.author || row?.artist || '',
    description: values.description || '',
    image: values.image || values.image_url || row?.image_url || '',
    website: values.website || '',
    ...(preview.failed && ['album', 'ep', 'single'].includes(row?.kind_shown) ? { kind: row.kind_shown } : {}),
  };
  return Object.fromEntries(Object.entries(found).filter(([, value]) => value !== ''));
}

// The source-host values in a copy form (ADR 0291 items 7 to 10). The fee
// names its recipient on a second line (ADR 0346 item 3).
export function copyValueLabel(value) {
  if (value.fee) return { label: t('addfeeds-leave-out-the-fee'), line: value.text };
  if (value.kind === 'website') return { label: t('addfeeds-leave-out-the-website', { text: value.text }), line: null };
  return { label: t('addfeeds-leave-out-the-recipient', { text: value.text, count: value.track_count }), line: null };
}

export function sourceHostValueIds(values) {
  return (values || []).map((value) => value.id);
}

export function sourceHostLine() {
  return t('addfeeds-play-counter-op3-counts-the');
}

// ADR 0292 items 1 and 2: Show this hint when no payment recipient remains.
export function missingRecipientLine(preview, leaveOut) {
  const recipients = (preview?.source_values || []).filter((value) => value.kind === 'recipient');
  if (Number(preview?.other_recipients) !== 0 || recipients.length === 0) return null;
  if (!recipients.every((value) => (leaveOut || []).includes(value.id))) return null;
  return t('addfeeds-the-release-then-has-no');
}

// The title of the group of the source host values (ADR 0291 item 9).
export function sourceHostTitle(count, host) {
  return t('addfeeds-values-point-to', { count, host });
}

// The line of a copy (ADR 0381 item 59). Only a page takes the links of a page.
export function copyLine(preview, isPage = false) {
  const parts = [
    [preview.tracks, (count) => t('addfeeds-count-tracks', { count })],
    [preview.recipients, (count) => t('addfeeds-count-payment-recipients', { count })],
    [isPage ? preview.linked_feeds : 0, (count) => t('addfeeds-count-linked-feeds', { count })],
  ].filter(([count]) => count > 0)
    .map(([count, text]) => text(count));
  const contents = parts.length ? listText(parts) : t('addfeeds-the-description-and-the-artwork');
  return t('addfeeds-copies-from', { contents, title: preview.title || '' });
}

export function hiddenFeedSelection(selected, rows) {
  const visible = new Set(rows.map((row) => row.feed_guid));
  const count = selected.filter((guid) => !visible.has(guid)).length;
  if (!count) return null;
  return t('addfeeds-selected-feeds-not-in-this-list', { count });
}

// The link error of a new release, or null when the artist page has the
// release, or when the release is gone (ADR 0381 item 35).
export function openReleaseLinkError(shown, feeds) {
  const release = shown && feeds.find((feed) => feed.id === shown.error.details?.release_id);
  if (!release) return null;
  // A page with two roles can have the release as a label only. A link with no
  // role is a link of the page. The list of roles has no custom role. Such a
  // link counts when the release has an artist and no other page is its artist.
  const place = (release.publisher_ids || []).indexOf(shown.artistId);
  const links = release.publisher_link_roles || [];
  const roles = links[place] || [];
  const linked = roles.length ? roles.includes('artist')
    : !release.no_artist && !links.some((names) => names.includes('artist'));
  return place >= 0 && linked ? null : shown;
}

// The notice of a copy that is not complete, or null: the source file that
// Studio could not read (ADR 0381 item 62) and the refused download of the
// files (ADR 0363 item 77).
export function copyNoticeText({ copyFailed = false, copyTitle = null, title = null, filesRefusal = null }) {
  const lines = [];
  if (copyFailed) {
    const source = copyTitle || title;
    lines.push(source
      ? t('addfeeds-studio-could-not-read-the-file-of', { title: source })
      : t('addfeeds-studio-could-not-read-the-found-feed'));
  }
  if (filesRefusal) {
    const copy = title || copyTitle;
    const step = errorStep(filesRefusal);
    lines.push(copy
      ? t('addfeeds-studio-did-not-download-the-files-of', { title: copy, step })
      : t('addfeeds-studio-did-not-download-the-files-of-the-copy', { step }));
  }
  return lines.length > 0 ? lines.join(' ') : null;
}

// The checkbox of a copy that brings its files, and the line below it
// (ADR 0291 item 1). Null when the copy has no file or no file host.
export function bringFilesLabel(preview) {
  const audio = Number(preview?.audio_files) || 0;
  const images = Number(preview?.images) || 0;
  if ((!audio && !images) || !preview?.file_host) return null;
  let label;
  if (audio > 0 && images > 0) label = t('addfeeds-bring-audio-and-images', { audio, images });
  else if (audio > 0) label = t('addfeeds-bring-audio', { audio });
  else label = t('addfeeds-bring-images', { images });
  const host = preview.file_host;
  const sized = Number.isSafeInteger(preview.total_length) && preview.total_length > 0;
  return {
    label,
    line: sized
      ? t('addfeeds-studio-downloads-them-now-with-size', { size: megabytesText(preview.total_length / 1e6), host })
      : t('addfeeds-studio-downloads-them-now', { host }),
  };
}

// The start values and the lines of a page form for a found feed (ADR 0297
// items 19, 20 and 22). `found` is the copy preview with the `title` of the feed.
// `row` is the row of the search. Only the Artist form gets a value. A feed
// does not name its label. The host is the person who hosts the feed, and the
// owner of a feed is frequently a hosting service, so the Hosting form gets no
// name either.
export function foundPageValues(role, found = {}, row = {}) {
  const read = !found.failed;
  const title = role === 'artist' ? ((read ? found.author : '') || row.artist || '') : '';
  const name = found.title || '';
  const ask = role === 'hosting'
    ? t('addfeeds-type-the-name-of-the-host', { name })
    : t('addfeeds-does-not-name-its-role', { name, role });
  return {
    title,
    website: role === 'artist' && read ? found.link || '' : '',
    copiesRecipients: role === 'artist' && read && found.recipients > 0,
    line: read ? t('addfeeds-takes-the-role-of', { name, role }) : t('addfeeds-only-the-name-is-copied', { name }),
    emptyLine: title === '' ? ask : '',
  };
}

// The page that Music Index gives for a found feed, or null (ADR 0297 item 17).
// `values` is the answer of `/musicindex/values/{guid}`. The page is an artist
// page when its title is the artist of the feed. Otherwise it has no role.
export function foundIndexPage(values, artist) {
  if (!values || !values.publisher_feed_guid) return null;
  const title = values.publisher_feed_title || '';
  const same = title !== '' && nameMatchKey(title) === nameMatchKey(artist);
  return { feed_guid: values.publisher_feed_guid, feed_url: null, title, roles: same ? ['artist'] : [], role_label: same ? t('addfeeds-artist') : null };
}

// The pages that a found feed names in `podcast:publisher` and that a page form
// can take (ADR 0297 item 17): the pages with the role of the form, and the
// pages with no role.
export function foundPages(pages, role) {
  return (pages || []).filter((page) => {
    if (!page.feed_guid && !page.feed_url) return false;
    const words = page.roles || [];
    return words.length === 0 || words.includes(role);
  });
}

// The job and title of the Music Index search for an add form.
export function findLabel(type, role, isRelease = false) {
  if (type === 'podcast') return null;
  if (isRelease || type === 'album') return { button: t('addfeeds-find-a-release-to-copy'), title: t('addfeeds-find-a-release-to-copy-2') };
  if (type === 'show') return { button: t('addfeeds-find-a-show-to-copy'), title: t('addfeeds-find-a-show-to-copy-2') };
  if (type === 'playlist') return { button: t('addfeeds-find-a-playlist-to-copy'), title: t('addfeeds-find-a-playlist-to-copy-2') };
  if (role === 'artist') return { button: t('addfeeds-find-an-artist-page'), title: t('addfeeds-find-an-artist-page-2') };
  if (role === 'label') return { button: t('addfeeds-find-a-label-page'), title: t('addfeeds-find-a-label-page-2') };
  if (role === 'hosting') return { button: t('addfeeds-find-a-publisher-page'), title: t('addfeeds-find-a-publisher-page-2') };
  return { button: t('addfeeds-find-an-artist-or-label'), title: t('addfeeds-find-an-artist-or-label-page') };
}

// The values of the select menu "Type" in the form that makes a feed.
export const makeTypes = () => [
  ['publisher', t('addfeeds-artist-or-label')],
  ['show', t('addfeeds-show')],
  ['playlist', t('addfeeds-playlist')],
  ['podcast', t('addfeeds-podcast')],
];

export const releaseKinds = () => [
  ['', t('addfeeds-from-the-tracks-2')],
  ['album', t('addfeeds-album')],
  ['ep', t('addfeeds-ep')],
  ['single', t('addfeeds-single')],
];

// The menu "Kind": the first option names the kind that the tracks give now.
// `kindFromTracks` has no kind that the user selected. With no track, the
// option says so (ADR 0256 item 12).
export function releaseKindOptions(kindFromTracks, trackCount) {
  const label = releaseKindLabel(kindFromTracks);
  const first = trackCount === 0 ? t('addfeeds-from-the-tracks-no-tracks')
    : trackCount && label ? t('addfeeds-from-the-tracks-with-kind', { label }) : t('addfeeds-from-the-tracks-2');
  return [['', first], ...releaseKinds().slice(1)];
}

const FIELDS = {
  album: { medium: 'music', get titleLabel() { return t('addfeeds-title'); }, get authorLabel() { return t('addfeeds-artist-name'); }, role: false, get button() { return t('addfeeds-make-the-release'); }, get busyLabel() { return t('addfeeds-making-the-release'); } },
  publisher: { medium: 'publisher', get titleLabel() { return t('addfeeds-name'); }, authorLabel: null, role: true, get button() { return t('addfeeds-make-the-page'); }, get busyLabel() { return t('addfeeds-making-the-page'); } },
  show: { medium: 'music', get titleLabel() { return t('addfeeds-show-title'); }, get authorLabel() { return t('addfeeds-artist-name'); }, role: false, get button() { return t('addfeeds-make-the-show'); }, get busyLabel() { return t('addfeeds-making-the-show'); } },
  playlist: { medium: 'musicL', get titleLabel() { return t('addfeeds-playlist-name'); }, get authorLabel() { return t('addfeeds-author'); }, role: false, get button() { return t('addfeeds-make-the-playlist'); }, get busyLabel() { return t('addfeeds-making-the-playlist'); } },
  podcast: { medium: 'podcast', get titleLabel() { return t('addfeeds-podcast-name'); }, get authorLabel() { return t('addfeeds-author'); }, role: false, get button() { return t('addfeeds-make-the-podcast'); }, get busyLabel() { return t('addfeeds-making-the-podcast'); } },
};

// The medium, the labels and the button of the form for one type. `role` is
// true when the form asks for the role. `authorLabel` is null when the name
// is also the author.
export function makeFields(type) {
  return FIELDS[type] || FIELDS.album;
}

// A publisher form with a start role does not need the Type menu (ADR 0243 item 15).
export function makeTypeVisible(type, startRole = null) {
  return !(type === 'publisher' && startRole);
}

// The deep folder report of a search (ADR 0322 items 1 to 4).
export function deepFolderReport(result = {}) {
  const count = result.deep_folder_count || 0;
  if (count === 0) return null;
  const paths = result.deep_folders || [];
  const one = count === 1 && !result.file_limit_reached;
  const action = t('addfeeds-add-a-file-host');
  return {
    heading: result.file_limit_reached
      ? t('addfeeds-did-not-look-in-or-more-folders', { count })
      : t('addfeeds-did-not-look-in-folders', { count }),
    paths,
    more: count > paths.length ? t('addfeeds-and-more', { count: count - paths.length }) : null,
    // Edit cannot change the folder of a host, so the next step is a new
    // host on the folder that holds the feeds (ADR 0322 item 2).
    action,
    hint: one ? t('addfeeds-to-see-the-feeds-in-it', { action }) : t('addfeeds-to-see-the-feeds-in-them', { action }),
  };
}

// The unreadable folders of a search (task 327).
export function skippedFolderReport(result = {}) {
  const count = result.skipped_folder_count || 0;
  if (!count) return null;
  const paths = result.skipped_folders || [];
  return {
    heading: t('addfeeds-studio-cannot-read-folders', { count }),
    paths,
    more: count > paths.length ? t('addfeeds-and-more', { count: count - paths.length }) : null,
  };
}

// The report after a folder match (ADR 0243 items 14 and 15).
export function folderMatchReport(result = {}) {
  const notFound = result.not_found || [];
  return {
    heading: notFound.length === 0 ? null : t('addfeeds-feeds-stay-read-only', { count: notFound.length }),
    notFound,
    truncated: result.truncated === true,
    truncatedText: result.truncated === true
      ? t('addfeeds-studio-stopped-at-5000-files')
      : null,
  };
}

// The title of the sheet that makes a page or a release (ADR 0164 item 7, ADR
// 0230 item 8). It follows the type, and the role of a publisher page. A
// release names its parent, when it has one. It does not use the word "feed".
export const IMPORT_TITLES = {
  get folder() { return t('addfeeds-add-from-a-file-host-folder'); },
  get msp() { return t('addfeeds-add-from-msp-2-0-backups'); },
};

export function makeTitle(type, role, parent, importMode = null) {
  if (importMode) return IMPORT_TITLES[importMode];
  if (type === 'publisher') return t('addfeeds-make-a-new-page', { role: role || 'none' });
  if (type === 'show') return t('addfeeds-make-a-new-show');
  if (type === 'playlist') return t('addfeeds-make-a-new-playlist');
  if (type === 'podcast') return t('addfeeds-make-a-new-podcast');
  return parent ? t('addfeeds-new-release-for', { parent }) : t('addfeeds-new-release');
}

// The parent card of the form that makes a release (ADR 0261 items 9 and 10):
// the art, the name and the type of the parent page. It gives `null` when
// `publisherId` names no page of the list.
export function parentCard(feeds, publisherId) {
  const page = (feeds || []).find((feed) => feed.id === publisherId);
  if (!page) return null;
  return {
    id: page.id,
    title: page.title || page.path || t('addfeeds-untitled-page'),
    typeLabel: feedKind(page).label,
    dot: feedKind(page).dot,
    glow: kindGlow(feedKind(page)),
    art: publisherArt(page, feeds),
  };
}

// The start value of "Feed file" (ADR 0212 item 10). It is an edit aid, not a
// feed rule (ADR 0065): the core checks the path. The title goes to lower case
// with no accents. Each run of other characters becomes one hyphen, with no
// hyphen at the two ends. An empty result gives an empty path.
export function feedFileStart(title) {
  const stem = foldMarks(String(title ?? ''))
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '');
  return stem === '' ? '' : `${stem}.xml`;
}

// The start value of the feed file of a new feed: the name from the title,
// with "-2", "-3" and so on when a feed of the same file host has that name.
// The core refuses a taken path (finding 62).
export function freeFeedFile(title, feeds, connectorId) {
  const start = feedFileStart(title);
  if (!start) return start;
  const taken = new Set((feeds || [])
    .filter((f) => connectorId != null && Number(f.connector_id) === Number(connectorId))
    .map((f) => f.path));
  if (!taken.has(start)) return start;
  const stem = start.slice(0, -'.xml'.length);
  for (let n = 2; ; n += 1) if (!taken.has(`${stem}-${n}.xml`)) return `${stem}-${n}.xml`;
}

// A new release has no track, so it needs its first track at once. A copy of
// a found feed has the tracks of that feed, except when the copy failed
// (finding 44 of docs/reviews/2026-11-23-ui-findings.md). `makeInfo` is the
// second value of `onAdded`: `{ type, copied, copyFailed }`.
export function shouldAddTracksAfterNewRelease(makeInfo) {
  if (!makeInfo || makeInfo.type !== 'album') return false;
  return !makeInfo.copied || makeInfo.copyFailed === true;
}

// The API gives the groups. Selection uses only their IDs (ADR 0322 item 6).
export function startSelection(feeds) {
  const groups = new Set();
  return [...feeds].sort((a, b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0)
    .filter((feed) => {
      if (feed.same_guid_group == null) return true;
      if (groups.has(feed.same_guid_group)) return false;
      groups.add(feed.same_guid_group);
      return true;
    }).map((feed) => feed.path);
}

export function toggleSelection(feeds, chosen, path) {
  if (chosen.includes(path)) return chosen.filter((item) => item !== path);
  const feed = feeds.find((item) => item.path === path);
  if (!feed) return chosen;
  const others = feed.same_guid_group == null ? [] : feeds
    .filter((item) => item.same_guid_group === feed.same_guid_group).map((item) => item.path);
  return [...chosen.filter((item) => !others.includes(item)), path];
}

// The found feeds after Studio added `added`. A file with the GUID of an added
// feed goes away too (ADR 0383 item 145).
export function feedsLeft(feeds, added) {
  const groups = new Set(feeds.filter((feed) => added.includes(feed.path) && feed.same_guid_group != null)
    .map((feed) => feed.same_guid_group));
  return feeds.filter((feed) => !added.includes(feed.path) && !groups.has(feed.same_guid_group));
}

export const releaseFindSummary = () => t('addfeeds-fill-the-form-from-a-release');

export function makeHostSelection(connectors, preferred) {
  const host = connectors.find((entry) => entry.id === preferred) || connectors[0];
  return { id: host?.id ?? null, showPicker: connectors.length > 1 };
}

export function foundPageInCollection(page, feeds) {
  const guid = String(page.feed_guid || '').toLowerCase();
  return feeds.find((feed) => (guid && String(feed.podcast_guid || '').toLowerCase() === guid)
    || (page.in_studio_id != null && page.in_studio_id === feed.id));
}

export function foundPageAction(page, feeds) {
  const feed = foundPageInCollection(page, feeds);
  if (feed) return pageStepState(feed) ? { type: 'step', feed } : { type: 'open', id: feed.id };
  return { type: 'copy' };
}
