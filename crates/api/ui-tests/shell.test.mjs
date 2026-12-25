// The shell models (ADR 0042). Each test checks one rule of ADR 0318 and of
// musicindex ADR 0080 R-NAV-2.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  pageTabs, tabsFit, mediumKind, feedKind, trackCountText, roleChoice, roleHint, keptRoleFolds, linkRoleChoices, toggleRole, isEditable, isReadOnly, reviewHost, moveNote, isPublisher, isPlaylist, noFileNotice, trackKey, isTrack,
  leftPanel, groupDestinations, unlinkedReleases, artistNameGroups, artistMenuItems, addReleasesSheet, toggleMusicIndexPick, releasesList, overviewModel, sameGuidGroups, notWrittenFeeds, overviewFilter, legacyView, legacyNav, addressSearch, unlinkedPlaylists, sortLabel, sortEntries, compareNames, byName, segmentKey, releaseCountText,
  startNav, pushNav, backNav, forwardNav, canBack, canForward, setScroll, overviewView,
  narrowStack, pushView, openFeedView, publisherGroups, releaseRows, releaseMoves, moveTarget, moveRelease, isReleaseEntry, entryFeed, placeText, draftLabel, toolbarStatus, showsChangeSet, newFeedView, navAtWidth, rowPath, pagePath, toggleRow, revealRows, widthNav, wideView, publisherArt, mosaicCells, otherFeedText, mediumProblemView, mediumProblemCause,
} from '../ui/shell.js';
import { stateMark } from '../ui/outsidecheck.js';
import { makeHistory } from '../ui/undohistory.js';
import { narrowHeadText, pageStateView, tabEdgeFades } from '../ui/shell.js';

const album = { id: 1, title: 'Night Songs', medium: 'music', kind_shown: 'album', no_artist: true, connector_id: 'c1', path: 'night', added_at: 100, draft_state: 'none', image: null };
const publisher = { id: 2, title: 'Label', medium: 'publisher', connector_id: 'c1', path: 'label', added_at: 200, draft_state: 'none' };
const readOnly = { id: 3, title: 'Blocked', medium: 'music', kind_shown: 'album', no_artist: true, connector_id: null, path: 'b.xml', added_at: 50, draft_state: 'none' };
const model = {
  items: [
    { guid: 'g-1', title: 'First' },
    { _cid: 7, title: '' },
  ],
};
const labels = (items) => items.map((item) => item.label);

test('ADR 0197: the scroll row fades only at an edge with more tabs', () => {
  const fix = 'ADR 0197 items 1 to 4: use the visible and full widths in tabEdgeFades.';
  assert.deepEqual(tabEdgeFades({ scrollLeft: 0, clientWidth: 360, scrollWidth: 360 }), { start: false, end: false }, fix);
  assert.deepEqual(tabEdgeFades({ scrollLeft: 0, clientWidth: 360, scrollWidth: 420 }), { start: false, end: true }, fix);
  assert.deepEqual(tabEdgeFades({ scrollLeft: 30, clientWidth: 360, scrollWidth: 420 }), { start: true, end: true }, fix);
  assert.deepEqual(tabEdgeFades({ scrollLeft: 60, clientWidth: 360, scrollWidth: 420 }), { start: true, end: false }, fix);
});

test('ADR 0305: the narrow head gives the path and the state of a page with a role', () => {
  const fix = 'ADR 0305 item 50: give the path and state of a role page in narrowHeadText.';
  const artist = { id: 10, medium: 'publisher', connector_id: 'c1', publisher_roles: ['artist'],
    role_kind: { label: 'Artist', dot: 'artist' }, draft_state: 'changed' };
  assert.deepEqual(narrowHeadText(artist, [artist], undefined, pageStateView(artist)), {
    small: 'Artist · top level', state: 'Independent, self-published · Saved, not written',
  }, fix);
  const host = { id: 11, title: 'Publisher One', medium: 'publisher', publisher_roles: ['hosting'] };
  const label = { id: 12, title: 'Label Two', medium: 'publisher', publisher_roles: ['label'], parent_ids: [11] };
  assert.deepEqual(narrowHeadText({ ...artist, parent_ids: [12] }, [host, label, { ...artist, parent_ids: [12] }],
    { group: 12, trail: [11] }, pageStateView(artist)), {
    small: 'Artist · Publisher One › Label Two', state: 'On Label Two, published by Publisher One · Saved, not written',
  }, fix);
  assert.deepEqual(narrowHeadText(readOnly, [], undefined, pageStateView(readOnly)), { small: 'Album · read-only', state: null }, fix);
  const unassigned = { ...publisher, publisher_roles: [] };
  assert.deepEqual(narrowHeadText(unassigned, [], undefined, pageStateView(unassigned)), { small: 'Feed', state: null }, fix);
  const deleted = { ...album, host_deleted: true };
  assert.deepEqual(narrowHeadText(deleted, [], undefined, pageStateView(deleted)), { small: 'Album · deleted from its file host', state: null }, fix);
  // A page with a role keeps the state that the wide head shows after its type.
  const goneArtist = { ...artist, host_deleted: true };
  assert.equal(narrowHeadText(goneArtist, [goneArtist], undefined, pageStateView(goneArtist)).small,
    'Artist · deleted from its file host · top level', fix);
  const lockedArtist = { ...artist, connector_id: null };
  assert.equal(narrowHeadText(lockedArtist, [lockedArtist], undefined, pageStateView(lockedArtist)).small,
    'Artist · read-only · top level', fix);
});

test('link role choices show only page roles in the sequence of ROLES', () => {
  assert.deepEqual(linkRoleChoices(['hosting', 'artist', 'label'], [
    { role: 'record label', label: 'Record label' }, { role: 'studio', label: 'Studio' },
  ], ['hosting', 'artist', 'curator', 'studio']), [
    { role: 'artist', label: 'Artist', checked: true },
    { role: 'label', label: 'Label', checked: false },
    { role: 'hosting', label: 'Publisher', checked: true },
    { role: 'record label', label: 'Record label', checked: false, other: true },
    { role: 'studio', label: 'Studio', checked: true, other: true },
  ]);
});

test('link role choices allow no selected role and no page roles', () => {
  assert.deepEqual(linkRoleChoices(['hosting'], [], ['artist']), [
    { role: 'hosting', label: 'Publisher', checked: false },
  ]);
  assert.deepEqual(linkRoleChoices(['artist'], null), [
    { role: 'artist', label: 'Artist', checked: false },
  ]);
  assert.deepEqual(linkRoleChoices([], [], ['artist']), []);
  assert.deepEqual(linkRoleChoices(undefined, undefined), []);
});

test('the medium kind gives the dot and the label', () => {
  assert.deepEqual(mediumKind('publisher'), { dot: 'feed hollow', label: 'Feed' });
  assert.deepEqual(mediumKind('MUSIC'), { dot: 'feed', label: null });
  assert.deepEqual(mediumKind('musicL'), { dot: 'playlist', label: 'Playlist' });
  assert.deepEqual(mediumKind(undefined), { dot: 'feed', label: 'Feed' });
});

test('feedKind uses the core label and dot for other roles', () => {
  const feed = { medium: 'publisher', publisher_roles: [], other_roles: [{ role: 'studio', label: 'Studio' }],
    role_kind: { label: 'Studio', dot: 'neutral' } };
  assert.deepEqual(feedKind(feed), { label: 'Studio', dot: 'neutral hollow' });
  assert.deepEqual(feedKind({ ...feed, roles_confirmed: true }), { label: 'Studio', dot: 'neutral' });
  assert.deepEqual(feedKind({ ...feed, roles_confirmed: true, release_ids: [1] }), { label: 'Studio', dot: 'neutral hollow' });
  assert.deepEqual(feedKind({ ...feed, roles_linked: true, release_ids: [1] }), { label: 'Studio', dot: 'neutral' });
  assert.equal(roleChoice([], feed.other_roles), 'custom');
  assert.equal(roleChoice(['label'], feed.other_roles), 'custom');
  assert.deepEqual(toggleRole(['label'], 'label', false, feed.other_roles), []);
  assert.equal(roleHint(feed), 'Studio found this role in the feed: Studio. Select the roles to confirm them.');
});

test('feedKind shows a type only when the API gives a kind', () => {
  const owner = 'ADR 0256 item 14: feedKind shows kind_shown. Fix feedKind in crates/api/ui/shell.js.';
  assert.equal(feedKind({ medium: 'music', no_artist: true, kind_shown: 'album' }).label, 'Album', owner);
  assert.equal(feedKind({ medium: 'music', no_artist: true, kind_shown: 'ep' }).label, 'EP', owner);
  assert.equal(feedKind({ medium: 'music', no_artist: true, kind_shown: 'single' }).label, 'Single', owner);
  assert.equal(feedKind({ medium: 'music', no_artist: true }).label, null,
    'musicindex ADR 0080 R-WORD-1. Omit the label for an unknown kind in feedKind.');
});

test('a feed with no role has a hollow dot in each state', () => {
  const owner = 'ADR 0253 item 8: a feed with no role has a hollow dot. Fix feedKind in crates/api/ui/shell.js.';
  for (const roles_confirmed of [false, true]) {
    for (const roles_linked of [false, true]) {
      const feed = { medium: 'publisher', publisher_roles: [], roles_confirmed, roles_linked };
      assert.deepEqual(feedKind(feed), { dot: 'feed hollow', label: 'Feed' }, owner);
      assert.equal(feedKind({ ...feed, release_ids: [7] }).dot, 'feed hollow', owner);
    }
  }
});

test('the Role hint shows agreement for linked roles, including confirmed roles', () => {
  const owner = 'ADR 0253 item 18: linked roles show agreement. Fix roleHint in crates/api/ui/shell.js.';
  for (const roles_confirmed of [false, true]) {
    for (const readOnly of [false, true]) {
      assert.equal(roleHint({ publisher_roles: ['hosting'], role_kind: { label: 'Publisher', dot: 'hosting' }, roles_linked: true, roles_confirmed }, readOnly),
        'The feed and its releases give the same role.', owner);
      assert.equal(roleHint({ publisher_roles: [], roles_linked: true, roles_confirmed }, readOnly), null, owner);
    }
  }
});

test('the Role hint shows inferred roles only when they are unconfirmed and unlinked', () => {
  const feed = { publisher_roles: ['hosting'], role_kind: { label: 'Publisher', dot: 'hosting' }, roles_linked: false, roles_confirmed: false };
  assert.equal(roleHint(feed), 'Studio found this role in the feed: Publisher. Select the roles to confirm them.');
  assert.equal(roleHint({ ...feed, publisher_roles: ['label', 'hosting'], role_kind: { label: 'Label · Publisher', dot: 'label' } }, true),
    'Studio found these roles in the feed: Label · Publisher.');
  assert.equal(roleHint({ ...feed, roles_confirmed: true }), null);
  assert.equal(roleHint({ ...feed, publisher_roles: [] }), null);
  assert.equal(roleHint({}), null);
});

test('trackCountText gives a singular or plural track count', () => {
  assert.equal(trackCountText(1), '1 track');
  assert.equal(trackCountText(7), '7 tracks');
  assert.equal(trackCountText(0), '0 tracks');
  assert.equal(trackCountText(null), null);
});

test('an album or a publisher feed with a connector is editable', () => {
  assert.equal(isEditable(album), true);
  assert.equal(isEditable(publisher), true);
  assert.equal(isEditable({ ...album, medium: 'musicL' }), true);
  assert.equal(isPublisher(publisher), true);
  assert.equal(isPublisher(album), false);
});

test('a read-only album, publisher feed and playlist are editable, and a read-only podcast feed is not', () => {
  assert.equal(isEditable(readOnly), true);
  assert.equal(isEditable({ ...publisher, connector_id: null }), true);
  assert.equal(isEditable({ ...readOnly, medium: 'musicL' }), true);
  assert.equal(isEditable({ ...readOnly, medium: 'podcast' }), false);
});

test('only a feed with no connector is read-only', () => {
  assert.equal(isReadOnly(readOnly), true);
  assert.equal(isReadOnly({ ...readOnly, connector_id: undefined }), true);
  assert.equal(isReadOnly(album), false);
});

test('the outline of a read-only album has the item IDs of the album with a connector', () => {
  const ids = (feed) => leftPanel({ view: { name: 'feed', id: feed.id }, feeds: [feed], model, vaultOpen: true }).items.map((item) => item.id);
  assert.deepEqual(ids(readOnly), ids({ ...readOnly, connector_id: 'c1' }));
});

test('reviewHost gives host, choose and move', () => {
  assert.deepEqual(reviewHost({ hasHost: true, isReadOnly: false, feedMove: null }), { kind: 'host' });
  assert.deepEqual(reviewHost({ hasHost: false, isReadOnly: true, feedMove: null }), { kind: 'choose' });
  assert.deepEqual(reviewHost({ hasHost: true, isReadOnly: true, feedMove: { connector_id: 4 } }), { kind: 'move', connectorId: 4 });
});

test('moveNote gives a text for each method', () => {
  assert.equal(moveNote('none'), 'Studio writes nothing at the address before the move.');
  assert.match(moveNote('redirect'), /redirect/);
  assert.match(moveNote('pointer'), /pointer file/);
});

test('a track key uses the GUID, or the client ID with no GUID', () => {
  assert.equal(trackKey(model.items[0]), 'g-1');
  assert.equal(trackKey(model.items[1]), 'cid-7');
  assert.equal(isTrack(model.items[1], 'cid-7'), true);
  assert.equal(isTrack(model.items[0], 'g-1'), true);
  assert.equal(isTrack(model.items[0], 'g-2'), false);
});

test('with no open feed, the left panel gives Overview at the top (ADR 0263 item 1)', () => {
  const panel = leftPanel({ view: { name: 'overview' }, feeds: [album], model: null, vaultOpen: true });
  assert.equal(panel.kind, 'destinations');
  assert.equal(panel.top[0].id, 'overview');
  assert.deepEqual(panel.bottom.map((e) => e.id), ['inbox', 'people', 'hosts', 'settings', 'lock']);
  assert.equal(panel.top[0].current, true);
  assert.equal(JSON.stringify(panel).includes('Select a feed'), false);
});

test('Overview stays current on the Overview page', () => {
  const releases = leftPanel({ view: { name: 'overview' }, feeds: [album], model: null, vaultOpen: true });
  assert.equal(releases.top.find((e) => e.id === 'overview').current, true);
  assert.equal(releases.top[0].id, 'overview');
  assert.equal(releases.top[0].opens, false);
});

test('Unlock Studio takes the place of Lock Studio on a server with a locked vault', () => {
  const panel = leftPanel({ view: { name: 'overview' }, feeds: [], model: null, vaultOpen: false, vaultLocked: true });
  assert.deepEqual(panel.bottom.map((e) => [e.id, e.label]), [['inbox', 'Inbox'], ['people', 'People'], ['hosts', 'File hosts'], ['settings', 'Settings'], ['unlock', 'Unlock Studio']]);
});

test('Lock Studio shows only when the vault is open', () => {
  const panel = leftPanel({ view: { name: 'hosts' }, feeds: [], model: null, vaultOpen: false });
  assert.deepEqual(panel.bottom.map((e) => e.id), ['inbox', 'people', 'hosts', 'settings']);
  assert.equal(panel.bottom[2].current, true);
});

test('an open album gives the outline of ADR 0239 item 1', () => {
  const panel = leftPanel({ view: { name: 'feed', id: 1, page: 'track', track: 'g-1' }, feeds: [album], model, vaultOpen: true });
  assert.equal(panel.kind, 'outline');
  assert.deepEqual(panel.feed, {
    id: 1, title: 'Night Songs', image: null, glow: 'var(--c-feed)', typeLabel: 'Album', dot: 'feed',
    page: 'album', first: false, current: false, label: 'Night Songs, Album',
  });
  assert.deepEqual(panel.items[0], { id: 'catalog', label: 'Catalog' });
  assert.deepEqual(labels(panel.items), [
    'Catalog', 'First', 'Untitled track', 'Add tracks',
  ]);
  assert.equal(panel.items[1].number, 1);
  assert.equal(panel.items[1].current, true);
  assert.equal(panel.items[2].current, false);
  assert.equal(panel.items[3].action, 'add-tracks', 'ADR 0212 item 15: the outline has one row "Add tracks". Give it the action add-tracks.');
  assert.ok(!panel.items.some((item) => item.action === 'add-track' || item.action === 'import'),
    'ADR 0212 item 15: the outline has no row with the action add-track or import. Remove it.');
});

test('a playlist has no live shows, and a publisher feed has no outline (ADR 0254 item 7)', () => {
  const withLive = { ...model, live_items: [{ _cid: 1, status: 'pending', item: { guid: 'l-1' } }] };
  const pub = leftPanel({ view: { name: 'feed', id: 2 }, feeds: [publisher], model: withLive, vaultOpen: false });
  const list = leftPanel({ view: { name: 'feed', id: 4 }, feeds: [{ ...album, id: 4, medium: 'musicL' }], model: withLive, vaultOpen: false });
  assert.equal(labels(list.items).includes('Live shows'), false);
  assert.equal(pub.kind, 'destinations', 'ADR 0254 item 7: a publisher feed has no outline. Fix leftPanel in crates/api/ui/shell.js.');
  const outline = leftPanel({ view: { name: 'outline', id: 2 }, feeds: [publisher], model: withLive, vaultOpen: false });
  assert.equal(outline.kind, 'destinations', 'ADR 0254 item 7: the outline view of a publisher feed shows the tree.');
});

test('a medium problem view gives its repair text and menu state', () => {
  const typo = { kind: 'misspelled_tag', tag: '<podcast:meduim>music</podcast:meduim>', line: 12, suggested: 'music' };
  assert.deepEqual(mediumProblemView(typo, true), {
    title: 'Studio does not know the type of this feed',
    text: 'Line 12 has <podcast:meduim>music</podcast:meduim>. Studio reads only <podcast:medium>.',
    menu: true, start: 'music', hostLine: null,
  }, 'ADR 0250 items 4, 5 and 9: check mediumProblemView in shell.js.');
  assert.equal(mediumProblemView({ ...typo, line: null, suggested: null }, false).text,
    'This feed has <podcast:meduim>music</podcast:meduim>. Studio reads only <podcast:medium>.');
  assert.equal(mediumProblemView({ kind: 'other_namespace', tag: '<medium>music</medium>', line: 3, suggested: 'musicL' }, true).start, 'musicL');
  assert.equal(mediumProblemView({ kind: 'misspelled_value', tag: '<podcast:medium>msuic</podcast:medium>', line: 8, suggested: 'publisher' }, true).start, 'publisher');
  assert.equal(mediumProblemView({ kind: 'no_tag', tag: null, line: null, suggested: null }, false).hostLine,
    'Connect the folder that holds this file in File hosts to correct it.');
  assert.equal(mediumProblemView({ kind: 'no_tag', tag: null, line: null, suggested: null }, true).text,
    'This feed has no <podcast:medium> tag.');
});

test('a medium problem cause names each problem kind', () => {
  assert.equal(mediumProblemCause({ kind: 'misspelled_tag', tag: '<podcast:meduim>music</podcast:meduim>' }), 'misspelled tag <podcast:meduim>music</podcast:meduim>');
  assert.equal(mediumProblemCause({ kind: 'other_namespace', tag: '<medium>music</medium>' }), 'misspelled tag <medium>music</medium>');
  assert.equal(mediumProblemCause({ kind: 'misspelled_value', tag: '<podcast:medium>msuic</podcast:medium>' }), 'misspelled tag <podcast:medium>msuic</podcast:medium>');
  assert.equal(mediumProblemCause({ kind: 'no_tag', tag: null }), 'no medium tag', 'ADR 0250 item 10: check mediumProblemCause in shell.js.');
});

test('an open album before its draft loads gives the Catalog link', () => {
  const panel = leftPanel({ view: { name: 'feed', id: 1 }, feeds: [album], model: null, vaultOpen: false });
  assert.deepEqual(labels(panel.items), ['Catalog']);
});

test('a feed that the editor does not open gives no page, and a publisher feed has no outline', () => {
  // musicindex ADR 0102 R-WORD-3: the page has the role word.
  const label = { ...publisher, publisher_roles: ['label'], roles_confirmed: true };
  const pub = leftPanel({ view: { name: 'feed', id: 2 }, feeds: [label], model: null, vaultOpen: false });
  assert.equal(pub.kind, 'destinations', 'ADR 0254 item 7: a publisher feed has no outline. Fix leftPanel in crates/api/ui/shell.js.');
  assert.equal(pub.top.find((row) => row.group === 2).current, true, 'ADR 0254 item 7: the row of the open feed is current.');
  const podcast = { ...readOnly, medium: 'podcast' };
  const read = leftPanel({ view: { name: 'feed', id: 3 }, feeds: [podcast], model: null, vaultOpen: false });
  assert.deepEqual(labels(read.items), ['Catalog']);
  assert.equal(read.feed.label, `${read.feed.title}, ${read.feed.typeLabel}`);
  assert.equal(read.feed.current, true);
});

test('a list page gives the sequence of Overview: newest date, then no date, then A to Z (ADR 0263 items 5 and 9a)', () => {
  const message = 'ADR 0263 items 5 and 9a: a list page gives the newest release date first, then the rows with no date, then A to Z. Use releasesList of crates/api/ui/shell.js.';
  const old = { ...album, id: 4, title: 'Old', release_date: '2020-01-01T00:00:00Z' };
  const fresh = { ...album, id: 5, title: 'Fresh', release_date: '2026-05-01T00:00:00Z' };
  const bare = { ...album, id: 6, title: 'Bare' };
  const list = releasesList({ feeds: [bare, old, fresh, album, publisher, readOnly], connectors: [{ id: 'c1', name: 'Local' }], group: 'none' });
  assert.deepEqual(list.rows.map((r) => r.id), [5, 4, 6, 3, 1], message);
  assert.equal(list.rows[4].host, 'Local');
  assert.equal(list.rows[3].host, 'Read-only');
  assert.deepEqual([list.sorts, list.sort, list.letters, list.reversed, list.view], [undefined, undefined, undefined, undefined, undefined], 'ADR 0263 item 9a: a list page has no sort, no letters and no view buttons. Use releasesList of crates/api/ui/shell.js.');
});

test('the Releases list gives each release its track count text', () => {
  const list = releasesList({ feeds: [{ ...album, track_count: 2 }, { ...album, id: 4 }], connectors: [], sort: 'newest', view: 'rows', group: 'none' });
  assert.equal(list.rows.find((row) => row.id === 1).countText, '2 tracks');
  assert.equal(list.rows.find((row) => row.id === 4).countText, null);
});

test('the Releases list gives the draft label of each draft state', () => {
  const states = ['new', 'changed', 'unchanged', 'none'].map((s, i) => ({ ...album, id: i + 1, draft_state: s }));
  const list = releasesList({ feeds: states, connectors: [], sort: 'newest', view: 'rows', group: 'none' });
  const byId = Object.fromEntries(list.rows.map((r) => [r.id, r.draftLabel]));
  assert.equal(byId[1], 'New, not written');
  assert.equal(byId[2], 'Saved, not written');
  assert.equal(byId[3], 'No edits in Studio');
  assert.equal(byId[4], 'No edits in Studio');
});

test('the Releases list marks a feed that apps do not list (ADR 0063)', () => {
  const feeds = [{ ...album, id: 1, hidden: true }, { ...album, id: 2 }];
  const list = releasesList({ feeds, connectors: [], sort: 'newest', view: 'rows', group: 'none' });
  const byId = Object.fromEntries(list.rows.map((r) => [r.id, r.hidden]));
  assert.equal(byId[1], true);
  assert.equal(byId[2], false);
});

test('a feed with no title sorts by its path', () => {
  const feeds = [{ id: 1, path: 'zz.xml', medium: 'music', no_artist: true }, { id: 2, path: 'aa.xml', medium: 'music', no_artist: true }];
  const list = releasesList({ feeds, connectors: [], sort: 'az', view: 'rows', group: 'none' });
  assert.deepEqual(list.rows.map((r) => r.title), ['aa.xml', 'zz.xml']);
});

test('each sort has its reversed name (musicindex ADR 0054 R-LIST-13 item 2)', () => {
  assert.equal(sortLabel('newest', false), 'Newest');
  assert.equal(sortLabel('newest', true), 'Oldest');
  assert.equal(sortLabel('az', false), 'A to Z');
  assert.equal(sortLabel('az', true), 'Z to A');
});

test('after a feed and Back, the Releases entry has the marked feed and its scroll', () => {
  let nav = startNav({ name: 'overview' });
  nav = setScroll(nav, 120);
  nav = pushNav(nav, { name: 'feed', id: 1 });
  assert.equal(canBack(nav), true);
  nav = backNav(nav);
  assert.equal(nav.index, 0);
  assert.equal(nav.entries[0].marked, 1);
  assert.equal(nav.entries[0].scroll, 120);
  assert.equal(canForward(nav), true);
  nav = forwardNav(nav);
  assert.equal(nav.entries[nav.index].name, 'feed');
});

test('Back at index 0 on a feed puts a marked Releases entry before it', () => {
  let nav = startNav({ name: 'feed', id: 4 });
  assert.equal(canBack(nav), true);
  nav = backNav(nav);
  assert.deepEqual(nav.entries, [{ name: 'overview', marked: 4 }, { name: 'feed', id: 4 }]);
  assert.equal(nav.index, 0);
  nav = forwardNav(nav);
  assert.deepEqual(nav.entries[nav.index], { name: 'feed', id: 4 });
});

test('Forward is false when no entry follows, and Back is false at the start', () => {
  const nav = startNav({ name: 'overview' });
  assert.equal(canBack(nav), false);
  assert.equal(canForward(nav), false);
  assert.deepEqual(forwardNav(nav), nav);
});

test('a new view drops the entries after the current one', () => {
  let nav = startNav({ name: 'overview' });
  nav = pushNav(nav, { name: 'hosts' });
  nav = pushNav(nav, { name: 'people' });
  nav = backNav(nav);
  nav = pushNav(nav, { name: 'feed', id: 2 });
  assert.deepEqual(nav.entries.map((e) => e.name), ['overview', 'hosts', 'feed']);
  assert.equal(canForward(nav), false);
});

test('the navigation functions do not change their argument', () => {
  const nav = startNav({ name: 'overview' });
  const before = JSON.stringify(nav);
  pushNav(nav, { name: 'feed', id: 1 });
  backNav(startNav({ name: 'feed', id: 1 }));
  setScroll(nav, 50);
  forwardNav(nav);
  assert.equal(JSON.stringify(nav), before);
});

test('the narrow stack gives the root page below each view (ADR 0318 item 13)', () => {
  const root = { name: 'root' };
  const releases = { name: 'overview' };
  assert.deepEqual(narrowStack({ name: 'root' }), [root]);
  assert.deepEqual(narrowStack({ name: 'overview' }), [root, releases]);
  assert.deepEqual(narrowStack({ name: 'change-set', id: 3 }), [root, { name: 'people' }, { name: 'change-set', id: 3 }]);
  assert.deepEqual(narrowStack({ name: 'hosts' }), [root, { name: 'hosts' }]);
  assert.deepEqual(narrowStack({ name: 'outline', id: 1 }), [root, releases, { name: 'feed', id: 1 }, { name: 'outline', id: 1 }]);
  const feed = { name: 'feed', id: 1, page: 'track', track: 'g-1' };
  assert.deepEqual(narrowStack(feed), [root, releases, { name: 'feed', id: 1 }, { name: 'outline', id: 1 }, feed],
    'ADR 0373 item 7: the feed page and the outline are below a track. Fix narrowStack in crates/api/ui/shell.js.');
  const tab = { name: 'feed', id: 1, page: 'credits' };
  assert.deepEqual(narrowStack(tab), [root, releases, tab]);
});

test('a track from the page of its feed gets the outline below it on a narrow window', () => {
  const message = 'ADR 0373 item 7: fix pushView in crates/api/ui/shell.js.';
  const page = { name: 'feed', id: 1 };
  const outline = { name: 'outline', id: 1 };
  const track = { name: 'feed', id: 1, page: 'track', track: 'g-1' };
  const from = (view) => ({ entries: [{ name: 'root' }, { name: 'overview' }, view], index: 2 });
  assert.deepEqual(pushView(from(page), track, true).entries.slice(2), [page, outline, track], message);
  assert.equal(pushView(from(page), track, true).index, 4, message);
  assert.deepEqual(pushView(from(page), track, false).entries.slice(2), [page, track], message);
  assert.deepEqual(pushView(from(outline), track, true).entries.slice(2), [outline, track], message);
  const other = { ...track, track: 'g-2' };
  assert.deepEqual(pushView(from(track), other, true).entries.slice(2), [track, other], message);
  assert.deepEqual(pushView(from({ name: 'feed', id: 2 }), track, true).entries.slice(3), [track], message);
});

test('a selection on Releases opens the feed at narrow width and at wide width (ADR 0223 item 8)', () => {
  assert.deepEqual(openFeedView(4, true), { name: 'feed', id: 4 });
  assert.deepEqual(openFeedView(4, false), { name: 'feed', id: 4 });
});

test('the outline at narrow width has no Catalog row, and the wide outline keeps it', () => {
  const narrow = leftPanel({ view: { name: 'outline', id: 1 }, feeds: [album], model, vaultOpen: true, narrow: true });
  assert.equal(narrow.kind, 'outline');
  assert.equal(narrow.items.some((item) => item.id === 'catalog'), false);
  assert.deepEqual(labels(narrow.items), [
    'First', 'Untitled track', 'Add tracks',
  ]);
  assert.equal(narrow.items.some((item) => item.current), false);
  const wide = leftPanel({ view: { name: 'feed', id: 1 }, feeds: [album], model, vaultOpen: true });
  assert.equal(wide.items[0].id, 'catalog');
});

test('the root page has no current destination, and gives People, File hosts and Settings at the bottom', () => {
  const panel = leftPanel({ view: { name: 'root' }, feeds: [album], model: null, vaultOpen: false });
  assert.equal(panel.kind, 'destinations');
  assert.equal(panel.top.every((e) => e.current === false), true);
  assert.deepEqual(panel.bottom.map((e) => e.id), ['inbox', 'people', 'hosts', 'settings']);
});

test('ADR 0241 items 1 and 8 and ADR 0242 items 1, 3 and 6: leftPanel adds the footer rows in sequence', () => {
  const base = { view: { name: 'root' }, feeds: [], model: null, vaultOpen: false };
  const owner = 'ADR 0241 items 1 and 8, ADR 0242 items 1, 3 and 6: fix leftPanel in crates/api/ui/shell.js.';
  const server = leftPanel({ ...base, serverMode: true, vaultLocked: true, collectionCount: 2, narrow: true });
  assert.deepEqual(server.bottom.map((item) => item.id), ['inbox', 'people', 'hosts', 'settings', 'unlock', 'signout'], owner);
  assert.equal(server.bottom.at(-1).label, 'Sign Out', owner);
  const two = leftPanel({ ...base, collection: 'Collection: Test', collectionCount: 2, vaultOpen: true });
  assert.deepEqual(two.bottom.map((item) => item.id), ['inbox', 'people', 'hosts', 'settings', 'collection', 'lock'], owner);
  assert.equal(two.bottom[4].label, 'Collection: Test', owner);
  assert.equal(two.bottom[4].mark, true, owner);
  const one = leftPanel({ ...base, collection: null, collectionCount: 1 });
  assert.deepEqual(one.bottom.map((item) => item.id), ['inbox', 'people', 'hosts', 'settings', 'collection'], owner);
  assert.equal(one.bottom[4].label, 'Switch Collection…', owner);
  assert.equal(one.bottom[4].mark, false, owner);
  assert.deepEqual(leftPanel({ ...base, collectionCount: 0 }).bottom.map((item) => item.id), ['inbox', 'people', 'hosts', 'settings'], owner);
});

test('Back from the outline marks the feed on Releases, and Back from a part keeps no mark', () => {
  let nav = { entries: narrowStack({ name: 'outline', id: 1 }), index: 3 };
  nav = backNav(nav);
  assert.equal(nav.entries[nav.index].name, 'feed');
  assert.equal(nav.entries[nav.index - 1].marked, undefined);
  nav = backNav(nav);
  assert.deepEqual(nav.entries[nav.index], { name: 'overview', marked: 1 });
  assert.equal(nav.index, 1);
  nav = backNav(nav);
  assert.deepEqual(nav.entries[nav.index], { name: 'root' });
});

test('the root page has no Back, and the outline and the feed have Back', () => {
  assert.equal(canBack({ entries: [{ name: 'root' }], index: 0 }), false);
  assert.equal(canBack({ entries: [{ name: 'outline', id: 1 }], index: 0 }), true);
  assert.equal(canBack({ entries: narrowStack({ name: 'outline', id: 1 }), index: 3 }), true);
});

test('a width change gives the stack, or the view at wide width', () => {
  const wideNav = startNav({ name: 'feed', id: 2 });
  assert.deepEqual(navAtWidth(wideNav, true), widthNav({ name: 'feed', id: 2 }, true));
  const narrowNav = { entries: narrowStack({ name: 'feed', id: 2 }), index: 2 };
  assert.deepEqual(navAtWidth(narrowNav, false), startNav({ name: 'feed', id: 2 }));
  assert.deepEqual(navAtWidth(narrowNav, true), narrowNav);
  assert.deepEqual(wideView({ name: 'outline', id: 5 }), { name: 'feed', id: 5 });
  assert.deepEqual(wideView({ name: 'root' }), { name: 'overview' });
});

test('a musicL feed is a playlist, with no regard to case', () => {
  assert.equal(isPlaylist({ medium: 'musicL' }), true);
  assert.equal(isPlaylist({ medium: 'MUSICL' }), true);
  assert.equal(isPlaylist(album), false);
  assert.equal(isPlaylist({}), false);
});

test('a playlist has only its head and the row Catalog in the outline', () => {
  const playlist = { ...album, id: 4, medium: 'musicL' };
  const panel = leftPanel({ view: { name: 'feed', id: 4, page: 'tracks' }, feeds: [playlist], model, vaultOpen: false });
  assert.deepEqual(labels(panel.items), ['Catalog'], 'ADR 0239 item 4: a playlist has no track pages.');
});

test('the tabs fit at the exact width and not at 1 px less', () => {
  const owner = 'ADR 0197 item 1: check tabsFit in shell.js.';
  // Three segments of 60 + 8 px, two gaps of 2 px and a tray padding of 2 px at each side.
  const input = { labelWidths: [60, 60, 60], gap: 2, padding: 2 };
  assert.equal(tabsFit({ ...input, available: 3 * 68 + 2 * 2 + 4 }), true, owner);
  assert.equal(tabsFit({ ...input, available: 3 * 68 + 2 * 2 + 4 - 1 }), false, owner);
});

test('each tab segment has the width of the longest label', () => {
  const owner = 'ADR 0197 item 1: check tabsFit in shell.js.';
  const input = { labelWidths: [30, 90, 40], gap: 2, padding: 2 };
  assert.equal(tabsFit({ ...input, available: 3 * 98 + 4 + 4 }), true, owner);
  assert.equal(tabsFit({ ...input, available: 3 * 98 + 4 + 4 - 1 }), false, owner);
  assert.equal(tabsFit({ labelWidths: [], gap: 2, padding: 2, available: 0 }), true, owner);
});

test('the page of a feed gives the tabs of its type', () => {
  const tabs = (feed, view) => pageTabs(feed, { name: 'feed', id: feed.id, ...view }).map((tab) => tab.label);
  const owner = 'ADR 0306 item 1: label the recipients tab Payments in pageTabs of crates/api/ui/shell.js.';
  assert.deepEqual(tabs(album), ['Release', 'Live Shows', 'Payments', 'Credits', 'Files', 'Settings'], 'ADR 0302 item 19: pageTabs must give no tab check. Remove the tab from the lists in shell.js.');
  assert.equal(tabs({ ...album, kind_shown: 'single' })[0], 'Release', 'ADR 0225 item 1: the first tab does not show the kind. Check pageTabs in shell.js.');
  const artist = { ...publisher, publisher_roles: ['artist'], role_kind: { label: 'Artist', dot: 'artist' }, roles_confirmed: true };
  assert.deepEqual(tabs(artist), ['Artist', 'Payments', 'Credits', 'Files', 'Settings'], owner);
  assert.deepEqual(tabs({ ...album, medium: 'musicL' }), ['Playlist', 'Tracks', 'Payments', 'Files', 'Settings'], owner);
  assert.deepEqual(tabs({ ...readOnly, medium: 'podcast' }), [], owner);
});

test('page tabs give no check tab', () => {
  const owner = 'ADR 0174 item 17: check pageTabs in shell.js.';
  const labels = (feed) => pageTabs(feed, { name: 'feed', id: feed.id }).map((tab) => tab.label);
  const artist = { ...publisher, publisher_roles: ['artist'], roles_confirmed: true };
  for (const feed of [album, artist, { ...album, medium: 'musicL' }]) {
    assert.equal(labels(feed).includes('Issues'), false, 'ADR 0302 item 19: pageTabs must give no tab check. Remove the tab from the lists in shell.js.');
    assert.equal(labels(feed).at(-1), 'Settings', owner);
  }
  const current = pageTabs(album, { name: 'feed', id: 1, page: 'check' }, 2).filter((tab) => tab.current).map((tab) => tab.page);
  assert.deepEqual(current, [], owner);
});

test('a track page has no feed tabs, and the page of a show keeps Live Shows', () => {
  const owner = 'ADR 0239 items 3 and 5: check pageTabs in shell.js.';
  assert.deepEqual(pageTabs(album, { name: 'feed', id: 1, page: 'track', track: 'g-1' }), [], owner);
  const current = (page) => pageTabs(album, { name: 'feed', id: 1, page }).filter((tab) => tab.current).map((tab) => tab.page);
  assert.deepEqual(current('live'), ['lives'], owner);
});

test('the feed tabs show the first page and the selected settings page', () => {
  const owner = 'ADR 0239 item 2: check pageTabs in shell.js.';
  const current = (page) => pageTabs(album, { name: 'feed', id: 1, page }).filter((tab) => tab.current).map((tab) => tab.page);
  assert.deepEqual(current(undefined), ['album'], owner);
  assert.deepEqual(current('settings'), ['settings'], owner);
});

test('the left panel selects the open feed page', () => {
  const owner = 'ADR 0318 item 6: check the left panel model in shell.js.';
  const panel = (view) => leftPanel({ view: { name: 'feed', id: 1, ...view }, feeds: [album], model, vaultOpen: false }).feed;
  assert.equal(panel({ page: 'settings' }).current, true, owner);
  assert.equal(panel({ page: 'settings' }).first, false, owner);
  assert.equal(panel({ page: 'track', track: 'g-1' }).current, false, owner);
});

test('a tab change of one track keeps the draft (ADR 0281 item 4)', async () => {
  const { isTabChange } = await import('../ui/shell.js');
  const current = { name: 'feed', id: 1, page: 'track', track: 'g-1', tab: 'track' };
  const fix = 'ADR 0281 item 4: accept same-track tab changes in isTabChange of crates/api/ui/shell.js.';
  assert.equal(isTabChange(current, { ...current, tab: 'credits' }), true, fix);
  assert.equal(isTabChange(current, { ...current, track: 'g-2', tab: 'credits' }), false, fix);
  assert.equal(isTabChange(current, { ...current, id: 2, tab: 'credits' }), false, fix);
  assert.equal(isTabChange(current, { ...current, page: 'album', tab: 'credits' }), false, fix);
});

test('a feed row with only rss_image_url gives that address as the cover of the outline and of the release row', () => {
  const demu = { ...album, image: null, rss_image_url: 'https://m.example/demu.png' };
  const panel = leftPanel({ view: { name: 'feed', id: 1, page: 'track', track: 'g-1' }, feeds: [demu], model, vaultOpen: true });
  assert.equal(panel.feed.image, 'https://m.example/demu.png');
  const list = releasesList({ feeds: [demu], connectors: [], sort: 'newest', view: 'rows', group: 'none' });
  assert.equal(list.rows[0].image, 'https://m.example/demu.png');
});

test('the itunes:image of a feed row comes before its rss_image_url', () => {
  const both = { ...album, image: 'https://m.example/a.png', rss_image_url: 'https://m.example/b.png' };
  const list = releasesList({ feeds: [both], connectors: [], sort: 'newest', view: 'rows', group: 'none' });
  assert.equal(list.rows[0].image, 'https://m.example/a.png');
});

test('no outline has an item for the first page of the feed (ADR 0069)', () => {
  const list = { ...album, id: 4, medium: 'musicL' };
  const feeds = [album, list, publisher, readOnly];
  for (const feed of feeds) {
    const panel = leftPanel({ view: { name: 'feed', id: feed.id }, feeds, model, vaultOpen: true });
    const ids = (panel.items || []).map((item) => item.id);
    for (const id of ['album', 'publisher', 'playlist', 'feed']) assert.equal(ids.includes(id), false);
  }
});

test('the head is current on the first page and not on a track page (ADR 0069)', () => {
  const first = leftPanel({ view: { name: 'feed', id: 1 }, feeds: [album], model, vaultOpen: true });
  assert.equal(first.feed.current, true);
  assert.equal(first.items.some((item) => item.current), false);
  const track = leftPanel({ view: { name: 'feed', id: 1, page: 'track', track: 'g-1' }, feeds: [album], model, vaultOpen: true });
  assert.equal(track.feed.current, false);
});

test('overviewView gives the scroll of the nearest Releases entry and does not change nav (ADR 0069)', () => {
  const nav = {
    entries: [{ name: 'overview', marked: 9, scroll: 40 }, { name: 'feed', id: 1 }, { name: 'feed', id: 1, page: 'files' }],
    index: 2,
  };
  const copy = JSON.parse(JSON.stringify(nav));
  assert.deepEqual(overviewView(nav, 1), { name: 'overview', marked: 1, scroll: 40 });
  assert.deepEqual(nav, copy);
  const none = { entries: [{ name: 'feed', id: 1 }], index: 0 };
  assert.deepEqual(overviewView(none, 1), { name: 'overview', marked: 1 });
  const later = { entries: [{ name: 'feed', id: 1 }, { name: 'overview', scroll: 5 }], index: 0 };
  assert.deepEqual(overviewView(later, 1), { name: 'overview', marked: 1 });
});

test('Settings is current on the view settings', () => {
  const panel = leftPanel({ view: { name: 'settings' }, feeds: [], model: null, vaultOpen: true });
  assert.deepEqual(panel.bottom.map((e) => [e.id, e.current]), [['inbox', false], ['people', false], ['hosts', false], ['settings', true], ['lock', false]]);
});

test('A change set of a move marks File hosts and is below it (ADR 0148 item 17)', () => {
  const view = { name: 'change-set', id: 3, area: 'hosts' };
  const panel = leftPanel({ view, feeds: [], model: null, vaultOpen: true });
  assert.equal(panel.bottom.find((e) => e.id === 'hosts').current, true);
  assert.equal(panel.bottom.find((e) => e.id === 'people').current, false);
  assert.deepEqual(narrowStack(view), [{ name: 'root' }, { name: 'hosts' }, view]);
});

test('a page move change set belongs to Releases', () => {
  const view = { name: 'change-set', id: 8, area: 'releases' };
  const panel = leftPanel({ view, feeds: [], model: null, vaultOpen: true });
  assert.equal(panel.top[0].current, true, 'ADR 0243 item 3: fix leftPanel in crates/api/ui/shell.js.');
  assert.equal(panel.bottom.find((item) => item.id === 'people').current, false,
    'ADR 0243 item 3: fix leftPanel in crates/api/ui/shell.js.');
  assert.deepEqual(narrowStack(view), [{ name: 'root' }, { name: 'overview' }, view],
    'ADR 0243 item 3: fix narrowStack in crates/api/ui/shell.js.');
});

test('People is current on each view of its area (ADR 0203 item 36)', () => {
  for (const name of ['people', 'person', 'check', 'wallet', 'change-set']) {
    const panel = leftPanel({ view: { name }, feeds: [], model: null, vaultOpen: true });
    const people = panel.bottom.find((e) => e.id === 'people');
    assert.equal(people.current, true, `ADR 0203 item 36: People is current on the view ${name}.`);
    assert.equal(people.icon, 'users', 'ADR 0203 item 36: People has the Lucide icon users.');
  }
  const panel = leftPanel({ view: { name: 'overview' }, feeds: [], model: null, vaultOpen: true });
  assert.deepEqual(panel.bottom.map((e) => e.id), ['inbox', 'people', 'hosts', 'settings', 'lock'],
    'ADR 0203 item 36: the bottom starts with Inbox, People, File hosts, Settings, then Lock Studio.');
  assert.equal(panel.bottom.find((e) => e.id === 'people').current, false);
});

test('the narrow stack of the People area (ADR 0203 items 36 and 64)', () => {
  const root = { name: 'root' };
  const people = { name: 'people' };
  assert.deepEqual(narrowStack({ name: 'people' }), [root, people]);
  assert.deepEqual(narrowStack({ name: 'person', id: 4 }), [root, people, { name: 'person', id: 4 }]);
  assert.deepEqual(narrowStack({ name: 'wallet', recipient: { address: 'a' } }), [root, people, { name: 'wallet', recipient: { address: 'a' } }]);
  assert.deepEqual(narrowStack({ name: 'change-set', id: 3 }), [root, people, { name: 'change-set', id: 3 }]);
  assert.deepEqual(narrowStack({ name: 'check', id: 4 }), [root, people, { name: 'person', id: 4 }, { name: 'check', id: 4 }]);
});

test('the Role menu gives Artist, Label, Publisher or Custom for a set of roles', () => {
  // ADR 0082 item 7.
  assert.equal(roleChoice([]), '');
  assert.equal(roleChoice(['artist']), 'artist');
  assert.equal(roleChoice(['label']), 'label');
  assert.equal(roleChoice(['artist', 'host']), 'custom');
  assert.equal(roleChoice(['producer']), 'custom');
  // ADR 0083 item 2.
  assert.equal(roleChoice(['hosting']), 'hosting');
  assert.equal(roleChoice(['hosting', 'producer']), 'custom');
});

test('the Catalog puts pages with no level role below Other roles', () => {
  const feeds = ['artist', 'curator', 'label', 'hosting', null, 'producer'].map((role, i) => ({
    id: i + 1, medium: 'publisher', title: role || 'Bare', publisher_roles: role ? [role] : [],
  }));
  feeds.push({ id: 7, medium: 'publisher', title: 'Studio',
    other_roles: [{ role: 'studio', label: 'Studio' }], role_kind: { label: 'Studio', dot: 'neutral' } });
  const panel = leftPanel({ view: { name: 'overview' }, feeds, model: null, vaultOpen: true });
  assert.deepEqual(panel.top.filter((row) => row.heading).map((row) => row.heading),
    ['Publishers', 'Labels', 'Curators', 'Artists', 'Other roles', 'No role']);
  assert.deepEqual(panel.top.slice(-3).map((row) => row.label), ['producer', 'Studio', 'Bare']);
  assert.equal(panel.top.find((row) => row.label === 'Studio').dot, 'neutral hollow');
});

test('a check box adds or removes a role, and keeps one or more roles', () => {
  assert.deepEqual(toggleRole(['label'], 'artist', true), ['artist', 'label']);
  assert.deepEqual(toggleRole(['artist', 'label'], 'artist', false), ['label']);
  const last = ['host'];
  assert.equal(toggleRole(last, 'host', false), last);
});

// ---- Destinations below Releases (ADR 0085) ----

const artist = { role_kind: { label: 'Artist', dot: 'artist' }, id: 20, title: 'Zed', medium: 'publisher', publisher_roles: ['artist'], roles_confirmed: true, release_ids: [22, 21], added_at: 1 };
const label = { role_kind: { label: 'Label', dot: 'label' }, id: 30, title: 'Acme', medium: 'publisher', publisher_roles: ['label'], roles_confirmed: false, release_ids: [22], added_at: 2 };
const first = { id: 21, title: 'First', medium: 'music', no_artist: true, publisher_ids: [20], no_artist: false, added_at: 30, draft_state: 'none' };
const shared = { id: 22, title: 'Shared', medium: 'music', no_artist: true, publisher_ids: [20, 30], no_artist: false, added_at: 10, draft_state: 'none' };
const mixtape = { id: 23, title: 'Mixtape', medium: 'musicL', publisher_ids: [], added_at: 20, draft_state: 'none' };
const catalog = [artist, label, first, shared, mixtape];

test('the panel gives Overview, the tree, then "No artist yet" (ADR 0254 item 2)', () => {
  const message = 'ADR 0254 item 2: the panel gives Overview, the top rows of the tree A to Z, then "No artist yet". Use groupDestinations of crates/api/ui/shell.js.';
  const loose = { id: 24, title: 'Loose', medium: 'music', no_artist: true, publisher_ids: [], added_at: 5, draft_state: 'none' };
  const panel = leftPanel({ view: { name: 'releases', group: 'none' }, feeds: [...catalog, loose], model: null, vaultOpen: false });
  assert.deepEqual(panel.top.map((e) => [e.id, e.label, e.count]),
    [['overview', 'Overview', undefined], ['tree-30', 'Acme', 1], ['tree-20', 'Zed', 2], ['group-none', 'No artist yet', 1], ['group-no-curator', 'No curator yet', 1]], message);
  assert.deepEqual(panel.top.map((e) => e.current), [false, false, false, true, false], message);
  assert.equal(panel.top[0].opens, true, 'ADR 0085 item 1: on a destination below Overview, the row Overview opens Overview.');
  assert.deepEqual(panel.top.map((e) => e.dot), [undefined, 'label hollow', 'artist hollow', null, null], message);
  const linked = leftPanel({ view: { name: 'overview' }, feeds: [artist, first], model: null, vaultOpen: false });
  assert.deepEqual(linked.top.map((e) => e.id), ['overview', 'tree-20'], 'ADR 0254 item 2: "No artist yet" shows only when a release has no artist page.');
});

test('No artist yet gives the releases with no artist page', () => {
  const none = releasesList({ feeds: catalog, connectors: [], group: 'none' });
  assert.deepEqual(none.rows.map((r) => r.id), [], 'ADR 0263 item 11: "No artist yet" holds only albums with no artist page. A playlist is in "No curator yet". Use unlinkedReleases of crates/api/ui/shell.js.');
  assert.equal(none.sort, undefined, 'ADR 0263 item 9a: "No artist yet" has no sort.');
  assert.equal(none.head.title, 'No artist yet');
  assert.equal(none.head.note, 'These releases have no artist page.');
});

test('No artist yet includes a release linked only to a label page (ADR 0254 item 2)', () => {
  const lab = { id: 24, title: 'Some Label', medium: 'publisher', publisher_roles: ['label'], connector_id: 'c1' };
  const release = { id: 25, title: 'Linked elsewhere', medium: 'music', no_artist: true, publisher_ids: [24], added_at: 25, draft_state: 'none' };
  const list = releasesList({ feeds: [lab, release], connectors: [], sort: 'newest', view: 'rows', group: 'none' });
  assert.deepEqual(list.rows.map((row) => row.id), [25]);
  assert.equal(list.head.note, 'These releases have no artist page.');
  const withArtist = { ...lab, publisher_roles: ['artist'] };
  assert.deepEqual(releasesList({ feeds: [withArtist, { ...release, no_artist: false }], connectors: [], sort: 'newest', view: 'rows', group: 'none' }).rows, []);
});

test('a destination below Releases is a page of the root at narrow width', () => {
  const view = { name: 'releases', group: 20 };
  assert.deepEqual(narrowStack(view), [{ name: 'root' }, view], 'ADR 0085 item 7: the root page opens the destination.');
});

// ---- The Catalog tree (ADR 0254) ----

const host = { id: 40, title: 'Some Host', medium: 'publisher', publisher_roles: ['hosting'], roles_confirmed: true, release_ids: [51, 52], child_ids: [41, 42], parent_ids: [] };
const labelA = { id: 41, title: 'Label A', medium: 'publisher', publisher_roles: ['label'], roles_confirmed: true, release_ids: [51], child_ids: [43, 44], parent_ids: [40] };
const labelB = { id: 42, title: 'Label B', medium: 'publisher', publisher_roles: ['label'], roles_confirmed: true, release_ids: [52], child_ids: [], parent_ids: [40] };
const artistX = { role_kind: { label: 'Artist', dot: 'artist' }, id: 43, title: 'Artist X', medium: 'publisher', publisher_roles: ['artist'], roles_confirmed: true, release_ids: [51], child_ids: [], parent_ids: [41] };
const beatLab = { id: 44, title: 'Beat Lab', medium: 'publisher', publisher_roles: ['producer'], roles_confirmed: true, release_ids: [51], child_ids: [], parent_ids: [41] };
const album1 = { id: 51, title: 'Album 1', medium: 'music', kind_shown: 'album', no_artist: true, publisher_ids: [40, 41, 43, 44], added_at: 1, draft_state: 'none' };
const album2 = { id: 52, title: 'Album 2', medium: 'music', kind_shown: 'album', no_artist: true, publisher_ids: [40, 42], added_at: 2, draft_state: 'none' };
const tree = [host, labelA, labelB, artistX, beatLab, album1, album2];

const rows = (panel) => panel.top.filter((row) => row.depth !== undefined);
const catalogOf = (feeds, open = [], view = { name: 'overview' }) => rows(leftPanel({ view, feeds, model: null, vaultOpen: false, open }));

test('Catalog release count words follow release kinds (ADR 0296 item 11)', () => {
  const message = 'ADR 0296 item 11: join release kinds with " · " and count remaining kinds after the first two. Fix releaseCountText in crates/api/ui/shell.js.';
  const releases = [
    { id: 70, medium: 'music', no_artist: true, kind_shown: 'album' },
    { id: 71, medium: 'music', no_artist: true, kind_shown: 'ep' },
    { id: 72, medium: 'music', no_artist: true, kind_shown: 'single' },
    { id: 73, medium: 'musicL' },
    { id: 74, medium: 'music', no_artist: true, kind_shown: 'single' },
    { id: 75, medium: 'music', no_artist: true, kind_shown: 'single' },
    { id: 76, medium: 'music', no_artist: true, kind_shown: 'single' },
  ];
  const byId = new Map(releases.map((item) => [item.id, item]));
  assert.equal(releaseCountText([70, 71, 72, 73], byId), '1 album · 1 EP · 2 more', message);
  assert.equal(releaseCountText([70, 74, 75, 76], byId), '1 album · 3 singles', message);
  byId.set(77, { id: 77, medium: 'music' });
  byId.set(78, { id: 78, medium: 'music', kind_shown: null });
  const unknown = 'musicindex ADR 0085 R-WORD-9 item 5: give the total when one release has no known kind. Fix releaseCountText in crates/api/ui/shell.js.';
  assert.equal(releaseCountText([77, 71, 70, 73], byId), '4 releases', unknown);
  assert.equal(releaseCountText([77], byId), '1 release', unknown);
  assert.equal(releaseCountText([77, 78], byId), '2 releases', unknown);
  // UI finding 108: a release with no tracks is in the count.
  const empty = new Map([[80, { id: 80, medium: 'music', no_artist: true, kind_shown: 'album', track_count: 0 }], [81, { id: 81, medium: 'music', no_artist: true, kind_shown: 'album', track_count: 0 }]]);
  assert.equal(releaseCountText([80], empty), '1 album',
    'musicindex ADR 0085 R-WORD-9 item 1: a release with no tracks counts as an album. Fix releaseCountText in crates/api/ui/shell.js.');
  assert.equal(releaseCountText([80, 81], empty), '2 albums',
    'musicindex ADR 0085 R-WORD-9 item 1: a release with no tracks counts as an album. Fix releaseCountText in crates/api/ui/shell.js.');
});

test('Catalog page counts use first roles, publisher plurals, and the release words (ADR 0296 items 12 and 13)', () => {
  const message = 'ADR 0296 items 12 and 13: count each child under its first ranked role, then show pages before releases with " · ". Fix levelCounts in crates/api/ui/shell.js.';
  const parent = { id: 60, title: 'Pages', medium: 'publisher', publisher_roles: ['hosting', 'label'], child_ids: [61, 62, 63, 64], release_ids: [70], parent_ids: [] };
  const artistPage = { id: 61, title: 'Artist', medium: 'publisher', publisher_roles: ['artist', 'label'], release_ids: [], parent_ids: [60] };
  const labelPage = { id: 62, title: 'Label', medium: 'publisher', publisher_roles: ['label'], release_ids: [], parent_ids: [60] };
  const publisherPage = { id: 63, title: 'Publisher', medium: 'publisher', publisher_roles: ['hosting'], release_ids: [], parent_ids: [60] };
  const secondPublisher = { id: 64, title: 'Second publisher', medium: 'publisher', publisher_roles: ['hosting'], release_ids: [], parent_ids: [60] };
  const album = { id: 70, title: 'Album', medium: 'music', kind_shown: 'album', no_artist: true };
  const pageRow = groupDestinations([parent, artistPage, labelPage, publisherPage, secondPublisher, album], { name: 'overview' }, ['60'])[0];
  assert.equal(pageRow.countText, '2 publishers · 2 labels · 1 album', message);
  assert.equal(pageRow.countLabel, pageRow.countText, 'ADR 0296 item 16: give assistive technology the title, then the count line. Set countLabel in groupDestinations of crates/api/ui/shell.js.');
});

test('Catalog empty counts and release-only rows use the role words (ADR 0296 item 14)', () => {
  const message = 'ADR 0296 item 14: show one role-based empty text only when a row has no pages and no releases. Fix groupDestinations in crates/api/ui/shell.js.';
  const empty = (id, role) => ({ id, title: role, medium: 'publisher', publisher_roles: [role], child_ids: [], release_ids: [], parent_ids: [] });
  const host = empty(60, 'hosting');
  const curator = empty(61, 'curator');
  const artist = empty(62, 'artist');
  assert.deepEqual(groupDestinations([host, curator, artist], { name: 'overview' }).map((row) => row.countText),
    ['no pages', 'no playlists', 'no releases'], message);
  const album = { id: 70, title: 'Album', medium: 'music', kind_shown: 'album', no_artist: true };
  const hostWithRelease = { ...host, publisher_roles: ['hosting', 'artist'], release_ids: [70] };
  const row = groupDestinations([hostWithRelease, album], { name: 'overview' })[0];
  assert.equal(row.countText, '1 album', message);
  const onlyHosting = groupDestinations([{ ...host, release_ids: [70] }, album], { name: 'overview' })[0];
  assert.equal(onlyHosting.countText, 'no pages', 'ADR 0345 item 48: a row with only the role hosting counts its pages, not its releases. Fix levelCounts in crates/api/ui/shell.js.');
});

test('Catalog tree rows use top and parent release lists in both places (ADR 0296 items 17 to 19)', () => {
  const message = 'ADR 0296 items 17 to 19: show an artist with top releases in both places, count each row from its own list, and select both rows. Fix groupDestinations in crates/api/ui/shell.js.';
  const host = { id: 60, title: 'Label', medium: 'publisher', publisher_roles: ['label'], release_ids: [], child_ids: [61], parent_ids: [] };
  const artist = { id: 61, title: 'Artist', medium: 'publisher', publisher_roles: ['artist'], release_ids: [70, 71], child_ids: [], parent_ids: [60], top_release_ids: [70], release_ids_by_parent: { 60: [71] } };
  const first = { id: 70, title: 'Top album', medium: 'music', kind_shown: 'album', no_artist: true };
  const second = { id: 71, title: 'Label album', medium: 'music', kind_shown: 'album', no_artist: true, publisher_ids: [60] };
  const feeds = [host, artist, first, second];
  const view = { name: 'feed', id: 61, from: { group: 60 } };
  const rows = catalogOf(feeds, ['top-61', '60'], view).filter((row) => row.group === 61);
  assert.deepEqual(rows.map((row) => [row.key, row.countText, row.current]), [
    ['60/61', '1 album', true], ['top-61', '1 album', true],
  ], message);
  const labelOnly = { ...artist, top_release_ids: [], release_ids_by_parent: { 60: [70, 71] } };
  const onlyBelow = catalogOf([host, labelOnly, first, second], ['60'], { name: 'overview' }).filter((row) => row.group === 61);
  assert.deepEqual(onlyBelow.map((row) => [row.key, row.countText]), [['60/61', '2 albums']], message);
});

test('Catalog group rows give release, playlist, and feed words (ADR 0296 item 15)', () => {
  const message = 'ADR 0296 item 15: show group counts as "9 releases", "2 playlists", and "1 feed" on the title line. Fix groupDestinations in crates/api/ui/shell.js.';
  const releases = Array.from({ length: 9 }, (_, index) => ({ id: 70 + index, title: `Release ${index}`, medium: 'music', no_artist: true }));
  const playlists = [80, 81].map((id) => ({ id, title: `Playlist ${id}`, medium: 'musicL' }));
  const other = { id: 90, title: 'Other', medium: 'other' };
  const rows = groupDestinations([...releases, ...playlists, other], { name: 'overview' });
  assert.deepEqual(rows.map((row) => [row.label, row.countText, row.countLabel]), [
    ['No artist yet', '9 releases', '9 releases'],
    ['No curator yet', '2 playlists', '2 playlists'],
    ['Other feeds', '1 feed', '1 feed'],
  ], message);
});

test('the top rows are the feeds with no feed above them, A to Z under their headings (ADR 0254 item 3)', () => {
  const message = 'ADR 0254 item 3: the top rows are the feeds with no feed above them, under the role headings. Use groupDestinations of crates/api/ui/shell.js.';
  const alone = { ...artistX, id: 45, title: 'Alone', parent_ids: [] };
  const zed = { ...artistX, id: 46, title: 'Zed Artist', parent_ids: [] };
  const bare = { ...artistX, id: 47, title: 'Bare', publisher_roles: [], parent_ids: [] };
  const lists = { ...artistX, id: 48, title: 'Lists', publisher_roles: ['curator'], parent_ids: [] };
  const panel = leftPanel({ view: { name: 'overview' }, feeds: [...tree, zed, alone, bare, lists], model: null, vaultOpen: false });
  assert.deepEqual(panel.top.map((e) => [e.label, e.heading]), [
    ['Overview', undefined], ['Some Host', 'Publishers'], ['Lists', 'Curators'], ['Alone', 'Artists'], ['Zed Artist', undefined], ['Bare', 'No role'], ['No artist yet', undefined],
  ], message);
  assert.deepEqual(rows(panel).map((e) => e.depth), [0, 0, 0, 0, 0], message);
});

test('an open row shows the feeds directly below it, in rank, then A to Z (ADR 0254 item 5)', () => {
  const message = 'ADR 0254 item 5: below an open row, the feeds of child_ids in the rank of ADR 0253 item 15, then A to Z. Use groupDestinations of crates/api/ui/shell.js.';
  const lists = { ...beatLab, id: 46, title: 'Lists', publisher_roles: ['curator', 'producer'], parent_ids: [41] };
  const feeds = tree.map((f) => (f.id === 41 ? { ...f, child_ids: [44, 43, 46] } : f)).concat(lists);
  assert.deepEqual(catalogOf(feeds).map((r) => r.key), ['40'], 'A closed row shows no row below it.');
  assert.deepEqual(catalogOf(feeds, ['40']).map((r) => [r.key, r.depth, r.expandable, r.open]),
    [['40', 0, true, true], ['40/41', 1, true, false], ['40/42', 1, false, false]], message);
  assert.deepEqual(catalogOf(feeds, ['40', '40/41']).map((r) => r.label),
    ['Some Host', 'Label A', 'Lists', 'Artist X', 'Beat Lab', 'Label B'], message);
  assert.deepEqual(catalogOf(feeds, new Set(['40'])).map((r) => r.key), ['40', '40/41', '40/42'], 'The open rows can be a Set.');
});

test('a feed below two feeds shows below each one, with its second line (ADR 0254 items 5 and 8)', () => {
  const message = 'ADR 0254 items 5 and 8: a feed below two feeds shows below each one, and names the other feeds. Use groupDestinations of crates/api/ui/shell.js.';
  const both = { ...artistX, parent_ids: [41, 42] };
  const feeds = tree.map((f) => (f.id === 43 ? both : f.id === 42 ? { ...f, child_ids: [43] } : f));
  const open = catalogOf(feeds, ['40', '40/41', '40/42']);
  const artistRows = open.filter((r) => r.group === 43);
  assert.deepEqual(artistRows.map((r) => [r.key, r.also]), [['40/41/43', 'Also on Label B'], ['40/42/43', 'Also on Label A']], message);
  assert.deepEqual(artistRows.map((r) => r.countLabel), ['1 album', '1 album'], 'ADR 0296 item 10: show the count line below the title while the Also line stays visible. Render both lines in DestinationRow of crates/api/ui/app.js.');
  assert.equal(open.find((r) => r.key === '40/41').also, null, message);
  // With no other label, the line names the other publishers.
  const other = { id: 45, title: 'Other Host', medium: 'publisher', publisher_roles: ['hosting'], release_ids: [], child_ids: [43], parent_ids: [] };
  const mixed = tree.map((f) => (f.id === 43 ? { ...artistX, parent_ids: [41, 45] } : f)).concat(other);
  const rowsOf = catalogOf(mixed, ['40', '40/41', '45']).filter((r) => r.group === 43);
  assert.deepEqual(rowsOf.map((r) => [r.key, r.also]), [['45/43', 'Also on Label A'], ['40/41/43', 'Also published by Other Host']], message);
  const three = [...feeds, { id: 46, title: 'Label C', medium: 'publisher', publisher_roles: ['label'], release_ids: [], child_ids: [43], parent_ids: [] }]
    .map((f) => (f.id === 43 ? { ...f, parent_ids: [41, 42, 46] } : f));
  assert.equal(catalogOf(three, ['40', '40/41']).find((r) => r.key === '40/41/43').also, 'Also on Label B and Label C', message);
});

test('a row gives the releases, the pages below, or the two counts (ADR 0254 item 6)', () => {
  const message = 'ADR 0345 item 48 and ADR 0296 items 12 to 14: a hosting row gives the pages below it, a row of another level role gives its releases, a feed with both gives both, pages first, and no zero count. Fix groupDestinations in crates/api/ui/shell.js.';
  const both = { ...host, id: 61, title: 'Both', publisher_roles: ['artist', 'hosting'], release_ids: [51], child_ids: [42], parent_ids: [] };
  const feeds = [host, both, labelA, labelB, artistX, { id: 51, title: 'Album', medium: 'music', kind_shown: 'album', no_artist: true }, { id: 52, title: 'Album two', medium: 'music', kind_shown: 'album', no_artist: true }];
  const byKey = new Map(catalogOf(feeds).map((r) => [r.key, r]));
  assert.deepEqual(byKey.get('40').counts, { releases: null, pages: 2 }, message);
  assert.equal(byKey.get('40').countText, '2 labels', message);
  assert.equal(byKey.get('40').countLabel, '2 labels', message);
  assert.deepEqual(byKey.get('61').counts, { releases: 1, pages: 1 }, message);
  assert.equal(byKey.get('61').countText, '1 label · 1 album', message);
  assert.equal(byKey.get('61').countLabel, '1 label · 1 album', message);
  const labelRows = catalogOf(feeds, ['40']);
  assert.deepEqual(labelRows.find((r) => r.key === '40/41').counts, { releases: 1, pages: null }, message);
});

test('a tree row opens the page of its feed and is current for that row only (ADR 0254 items 5 and 7)', () => {
  const message = 'ADR 0254 item 7: a selection opens the page of the feed, and the row is current. Use groupDestinations of crates/api/ui/shell.js.';
  const both = { ...artistX, parent_ids: [41, 42] };
  const feeds = tree.map((f) => (f.id === 43 ? both : f.id === 42 ? { ...f, child_ids: [43] } : f));
  const open = ['40', '40/41', '40/42'];
  const view = { name: 'feed', id: 43, from: { group: 42, trail: [40] } };
  const current = catalogOf(feeds, open, view).filter((r) => r.current).map((r) => r.key);
  assert.deepEqual(current, ['40/42/43'], message);
  const row = catalogOf(feeds, open, view).find((r) => r.key === '40/41/43');
  assert.deepEqual(row.view, { name: 'feed', id: 43, from: { group: 41, trail: [40] } }, message);
  assert.deepEqual(catalogOf(feeds, [], view).find((r) => r.key === '40').view, { name: 'feed', id: 40 }, message);
  // The page of a feed that no row names uses the feed directly above it with the highest rank.
  const plain = catalogOf(feeds, open, { name: 'feed', id: 43 }).filter((r) => r.current).map((r) => r.key);
  assert.deepEqual(plain, ['40/41/43'], message);
  assert.equal(catalogOf(feeds, open, view).find((r) => r.key === '40/42/43').opens, false, message);
  assert.deepEqual(groupDestinations(feeds, { name: 'feed', id: 51 }, open).filter((r) => r.current), [], 'A release page makes no row current.');
});

test('the path and the page above of a page follow the selected row, or else the highest rank (ADR 0254 items 12 and 12a)', () => {
  const message = 'ADR 0254 items 12 and 12a: the path follows the selected row, or else the feed directly above with the highest rank, then A to Z. Use rowPath and pagePath of crates/api/ui/shell.js.';
  const both = { ...artistX, parent_ids: [41, 42] };
  const feeds = tree.map((f) => (f.id === 43 ? both : f.id === 42 ? { ...f, child_ids: [43] } : f));
  assert.deepEqual(rowPath(feeds, 43, { group: 42, trail: [40] }), [40, 42, 43], message);
  assert.deepEqual(rowPath(feeds, 43), [40, 41, 43], message);
  // A selected row that does not hold is ignored.
  assert.deepEqual(rowPath(feeds, 43, { group: 44, trail: [40] }), [40, 41, 43], message);
  assert.deepEqual(rowPath(feeds, 40), [40], message);
  const path = pagePath(feeds, 43, { group: 42, trail: [40] });
  assert.deepEqual(path.names.map((n) => [n.id, n.title]), [[40, 'Some Host'], [42, 'Label B']], message);
  assert.deepEqual(path.names.map((n) => n.view), [{ name: 'feed', id: 40 }, { name: 'feed', id: 42, from: { group: 40, trail: [] } }], message);
  assert.equal(path.above, 42, message);
  assert.equal(path.top, false, message);
  assert.deepEqual(pagePath(feeds, 40), { names: [], above: null, top: true }, message);
  // The highest rank comes first, then A to Z.
  const hostB = { id: 45, title: 'Another Host', medium: 'publisher', publisher_roles: ['hosting'], release_ids: [], child_ids: [43], parent_ids: [] };
  const rank = feeds.map((f) => (f.id === 43 ? { ...f, parent_ids: [41, 45] } : f)).concat(hostB);
  assert.deepEqual(rowPath(rank, 43), [45, 43], message);
});

test('a new publisher feed is current and each row above it is open (ADR 0254 item 43)', () => {
  const message = 'ADR 0254 item 43: a new feed opens with its row current and each row above it open. Use revealRows and newFeedView of crates/api/ui/shell.js.';
  const from = { group: 41, trail: [40] };
  const view = newFeedView(43, from);
  assert.deepEqual([...revealRows([], from)].sort(), ['40', '40/41'], message);
  assert.deepEqual([...revealRows(['40/42'], from)].sort(), ['40', '40/41', '40/42'], message);
  const found = catalogOf(tree, revealRows([], from), view);
  assert.deepEqual(found.map((r) => r.key), ['40', '40/41', '40/41/43', '40/41/44', '40/42'], message);
  assert.deepEqual(found.filter((r) => r.current).map((r) => r.key), ['40/41/43'], message);
  assert.equal(revealRows(undefined, undefined).size, 0, message);
});

test('the button of a row opens or closes it, and does not change the set before (ADR 0254 item 5)', () => {
  const before = new Set(['40']);
  assert.deepEqual([...toggleRow(before, '40/41')].sort(), ['40', '40/41']);
  assert.deepEqual([...toggleRow(before, '40')], []);
  assert.deepEqual([...before], ['40']);
});

test('a new feed keeps the view of its source level', () => {
  assert.deepEqual(newFeedView(91, { group: 40, trail: [] }), { name: 'feed', id: 91, from: { group: 40, trail: [] } });
  assert.deepEqual(newFeedView(92, { group: 41, trail: [40] }), { name: 'feed', id: 92, from: { group: 41, trail: [40] } });
  assert.deepEqual(newFeedView(93), { name: 'feed', id: 93 });
});

test('a release opened from a page goes back to that page with the row "Catalog" (ADR 0254 items 7 and 43)', () => {
  const message = 'ADR 0254 items 7 and 43: the first outline row is "Catalog", and it opens the page that opened the release. Use outlineItems of crates/api/ui/shell.js.';
  const from = { group: 41, trail: [40] };
  const panel = leftPanel({ view: { name: 'feed', id: 51, from }, feeds: tree, model: null, vaultOpen: false });
  const up = panel.items.find((i) => i.id === 'catalog');
  assert.equal(up.label, 'Catalog', message);
  assert.deepEqual(up.target, { name: 'feed', id: 41, from: { group: 40, trail: [] } }, message);
  const top = leftPanel({ view: { name: 'feed', id: 51, from: { group: 40, trail: [] } }, feeds: tree, model: null, vaultOpen: false });
  assert.deepEqual(top.items.find((i) => i.id === 'catalog').target, { name: 'feed', id: 40 }, message);
  const plain = leftPanel({ view: { name: 'feed', id: 51 }, feeds: tree, model: null, vaultOpen: false });
  assert.deepEqual(plain.items.find((i) => i.id === 'catalog'), { id: 'catalog', label: 'Catalog' }, message);
});

test('the tree is the root page of the narrow stack (ADR 0254 item 10)', () => {
  const message = 'ADR 0254 item 10: at 760 px or less the tree is the root page. Use narrowStack of crates/api/ui/shell.js.';
  const root = { name: 'root' };
  const from = { group: 41, trail: [40] };
  const page = { name: 'feed', id: 43, from };
  assert.deepEqual(narrowStack(page, tree), [root, page], message);
  assert.deepEqual(narrowStack({ name: 'feed', id: 40 }, tree), [root, { name: 'feed', id: 40 }], message);
  const release = { name: 'feed', id: 51, from };
  const parent = { name: 'feed', id: 41, from: { group: 40, trail: [] } };
  assert.deepEqual(narrowStack(release, tree), [root, parent, release], message);
  assert.deepEqual(narrowStack({ name: 'feed', id: 51 }, tree), [root, { name: 'overview' }, { name: 'feed', id: 51 }], message);
  const outline = { name: 'outline', id: 51, from };
  assert.deepEqual(narrowStack(outline, tree), [root, parent, release, outline], message);
  assert.deepEqual(widthNav(page, true, tree).entries, [root, page], message);
  assert.deepEqual(openFeedView(51, true, from), { name: 'feed', id: 51, from });
});

test('a feed with the roles artist and label is in Artists', () => {
  const message = 'ADR 0253 item 16: the first role gives the heading. Use headingIndex of crates/api/ui/shell.js.';
  const own = { id: 60, title: 'HeyCitizen', medium: 'publisher', publisher_roles: ['artist', 'label', 'producer'], roles_confirmed: true, release_ids: [], child_ids: [], parent_ids: [] };
  const panel = leftPanel({ view: { name: 'overview' }, feeds: [own], model: null, vaultOpen: false });
  assert.deepEqual(panel.top.map((e) => [e.label, e.heading]), [['Overview', undefined], ['HeyCitizen', 'Artists']], message);
});

test('a publisher feed shows its cover, then the mosaic of its releases, then the logo shape', () => {
  const message = 'musicindex ADR 0021 R-ART-3 item 2: own image, then a mosaic of the album covers, then the placeholder. Use publisherArt of crates/api/ui/shell.js.';
  const a = { id: 71, medium: 'music', no_artist: true, image: 'https://e.x/a.jpg' };
  const b = { id: 72, medium: 'music', no_artist: true, image: 'https://e.x/b.jpg' };
  const same = { id: 73, medium: 'music', no_artist: true, image: 'https://e.x/a.jpg' };
  const bare = { id: 74, medium: 'music', no_artist: true, image: null };
  const pub = { id: 70, medium: 'publisher', image: null, release_ids: [71, 72, 73, 74] };
  const feeds = [pub, a, b, same, bare];
  assert.deepEqual(publisherArt({ ...pub, image: 'https://e.x/own.jpg' }, feeds), ['https://e.x/own.jpg'], message);
  assert.deepEqual(publisherArt(pub, feeds), ['https://e.x/a.jpg', 'https://e.x/b.jpg'], message);
  assert.deepEqual(publisherArt({ ...pub, release_ids: [74] }, feeds), [], message);
  assert.deepEqual(mosaicCells(['1', '2']), ['1', '2', '2', '1']);
  assert.deepEqual(mosaicCells(['1', '2', '3']), ['1', '2', '3', '1']);
  assert.deepEqual(mosaicCells(['1', '2', '3', '4', '5']), ['1', '2', '3', '4']);
  const panel = leftPanel({ view: { name: 'overview' }, feeds, model: null, vaultOpen: false });
  assert.deepEqual(panel.top.find((e) => e.group === 70).art, ['https://e.x/a.jpg', 'https://e.x/b.jpg'], 'musicindex ADR 0038 R-DOT-3 item 6: a destination row has the art of its feed.');
});

test('a feed that the editor does not open is only in Other feeds', () => {
  const message = 'ADR 0090 item 2: Releases and "No artist yet" hold only albums and playlists, and "Other feeds" holds each other feed. Use isRelease of crates/api/ui/shell.js.';
  const show = { id: 80, title: 'A Video', medium: 'video', publisher_ids: [], added_at: 5, draft_state: 'none' };
  const single = { id: 81, title: 'A Single', medium: 'music', no_artist: true, publisher_ids: [], added_at: 4, draft_state: 'none' };
  const feeds = [show, single];
  assert.deepEqual(releasesList({ feeds, connectors: [], sort: 'newest', view: 'rows', group: 'none' }).rows.map((r) => r.id), [81], message);
  const other = releasesList({ feeds, connectors: [], sort: 'newest', view: 'rows', group: 'other' });
  assert.deepEqual(other.rows.map((r) => r.id), [80], message);
  assert.equal(other.head.title, 'Other feeds', message);
  const panel = leftPanel({ view: { name: 'overview' }, feeds, model: null, vaultOpen: false });
  assert.deepEqual(panel.top.map((e) => [e.label, e.count]), [['Overview', undefined], ['No artist yet', 1], ['Other feeds', 1]], message);
  assert.equal(otherFeedText(show), 'This feed has the type “video”. Studio edits albums, playlists, and artist and label feeds, so it shows only the facts of this feed.', 'ADR 0090 item 1: the page gives the type of the feed.');
  assert.match(otherFeedText({ medium: null }), /^This feed has no type\./);
  assert.match(otherFeedText({ medium: 'person', person_id: 3 }), /Change it on the tab Credits/);
  assert.match(otherFeedText({ medium: 'person', person_id: null }), /No person in People uses it/, 'ADR 0335 item 1: a person feed with no person has no page of a person.');
});

test('a publisher feed with no role is in the heading No role', () => {
  const message = 'ADR 0090 item 2: "Other feeds" names only the feeds that the editor does not open. Use groupDestinations of crates/api/ui/shell.js.';
  const bare = { id: 90, title: 'Bare', medium: 'publisher', publisher_roles: [], release_ids: [], child_ids: [], parent_ids: [] };
  const panel = leftPanel({ view: { name: 'overview' }, feeds: [bare], model: null, vaultOpen: false });
  assert.deepEqual(panel.top.map((e) => [e.label, e.heading]), [['Overview', undefined], ['Bare', 'No role']], message);
});

test('each head and row with art and a type word gives its dot', () => {
  const message = 'musicindex ADR 0038 R-DOT-4: art with a type word shows its type dot. Fix: give `dot` from feedKind in shell.js.';
  const feeds = [
    { id: 20, title: 'Zed', medium: 'publisher', publisher_roles: ['artist'], roles_confirmed: true, release_ids: [1] },
    { id: 1, title: 'One', medium: 'music', no_artist: true },
  ];
  const list = releasesList({ feeds, connectors: [], sort: 'title', view: 'rows', group: 'none' });
  assert.ok(list.rows.length > 0);
  for (const row of list.rows) assert.ok(row.dot, message);
});


// musicindex ADR 0053 R-LIST-12: a number in a name counts as a number, and
// the case of a letter does not change the order.
test('A to Z puts the number group first and gives accented names their letter order', () => {
  const titles = ['Frank', 'Édith', 'Dan', 'Abba', '2 Songs'];
  const feeds = titles.map((title, id) => ({ ...album, id, title }));
  const expected = ['2 Songs', 'Abba', 'Dan', 'Édith', 'Frank'];
  assert.deepEqual(byName(titles, (title) => title), expected);
  assert.deepEqual(releasesList({ feeds, group: 'none' }).rows.map((row) => row.title), expected);
});

test('a name order reads numbers as numbers', () => {
  assert.deepEqual(byName([{ p: '15.mp3' }, { p: '2.mp3' }, { p: '1.mp3' }, { p: 'cover.jpg' }], (f) => f.p).map((f) => f.p),
    ['1.mp3', '2.mp3', '15.mp3', 'cover.jpg']);
  assert.equal(compareNames('anna', 'Anna'), 0);
  assert.ok(compareNames('Track 9', 'Track 10') < 0);
  const titled = (id, title) => ({ ...album, id, title, path: `p${id}` });
  const list = releasesList({ feeds: [titled(1, 'Volume 10'), titled(2, 'Volume 9')], connectors: [], sort: 'az', view: 'rows', group: 'none' });
  assert.deepEqual(list.rows.map((r) => r.title), ['Volume 9', 'Volume 10']);
});

// musicindex ADR 0054 R-LIST-13 item 2, ADR 0155: each sort has two entries
// in words, and the reversed entry follows its usual entry.
test('the sort menu names both directions of each sort', () => {
  const labels = (sorts) => sortEntries(sorts).map((e) => e.label);
  assert.deepEqual(labels(['newest', 'az']), ['Newest', 'Oldest', 'A to Z', 'Z to A']);
  assert.deepEqual(sortEntries(['az'])[1], { sort: 'az', reversed: true, label: 'Z to A' });
});

// musicindex ADR 0051 R-SEG-1 item 7, ADR 0157: the keys of a segmented control.
test('the arrow keys, Home and End move the focus between the segments', () => {
  assert.equal(segmentKey(0, 6, 'ArrowRight'), 1);
  assert.equal(segmentKey(5, 6, 'ArrowRight'), 0, 'Right wraps to the first segment');
  assert.equal(segmentKey(0, 6, 'ArrowLeft'), 5, 'Left wraps to the last segment');
  assert.equal(segmentKey(3, 6, 'Home'), 0);
  assert.equal(segmentKey(3, 6, 'End'), 5);
  assert.equal(segmentKey(3, 6, 'Enter'), null, 'Enter selects through the click of the button');
  assert.equal(segmentKey(0, 0, 'ArrowRight'), null);
});

test('the releases that keep a page of a role show in one fold for each role', () => {
  const owner = 'ADR 0257 item 10a: name the releases that keep a page of a role. Fix keptRoleFolds in crates/api/ui/shell.js.';
  assert.deepEqual(keptRoleFolds(undefined), [], owner);
  assert.deepEqual(keptRoleFolds({}), [], owner);
  assert.deepEqual(keptRoleFolds({
    artist: [{ id: 3, title: 'Low Tide' }],
    hosting: [{ id: 4, title: 'Harbor EP' }, { id: 5, title: '' }],
  }), [
    { summary: '1 release keeps its artist page.', names: ['Low Tide'] },
    { summary: '2 releases keep their publisher page.', names: ['Harbor EP', 'Untitled release'] },
  ], owner);
});

// ---- The page of a publisher feed (ADR 0254 items 11 to 17) ----

const groupIds = (feed, feeds, options) => publisherGroups(feed, feeds, options).map((g) => g.id);

test('a publisher page gives the groups of its level roles, from the highest rank (ADR 0254 items 6b and 13)', () => {
  const message = 'ADR 0254 item 13: a publisher gives "Labels and artists published here", a label gives "Artists on this label" then Releases, an artist gives Releases. Fix publisherGroups in crates/api/ui/shell.js.';
  const groups = publisherGroups(host, tree);
  assert.deepEqual(groups.map((g) => [g.heading, g.add.map((a) => a.label), g.rows.map((r) => r.title)]), [
    ['Labels and artists published here', ['+ Publish a label', '+ Publish an artist'], ['Label A', 'Label B']],
  ], message);
  const label = publisherGroups(labelA, tree);
  assert.deepEqual(label.map((g) => [g.heading, g.add.map((a) => a.label), g.rows.map((r) => r.title)]), [
    ['Artists on this label', ['+ Sign an artist'], ['Artist X']],
    ['Releases', [], ['Album 1']],
    ['Other roles', [], ['Beat Lab']],
  ], message);
  const curator = { ...artistX, id: 70, publisher_roles: ['curator'], release_ids: [51] };
  assert.deepEqual(publisherGroups(curator, [...tree, curator]).map((g) => [g.id, g.add.length]), [['releases', 0]], message);
  assert.deepEqual(publisherGroups(artistX, tree).map((g) => [g.id, g.add.map((a) => [a.label, a.ready])]),
    [['releases', [['+ Add release', false]]]], 'An artist with no connector has no start parent, so its add row is not ready.');
  const writable = { ...artistX, connector_id: 'c1' };
  assert.deepEqual(publisherGroups(writable, tree)[0].add, [{ id: 'add-release', label: '+ Add release', ready: true }], message);
});

test('a feed with the roles artist and hosting gives the publisher group, then Releases (ADR 0254 item 6b)', () => {
  const message = 'ADR 0254 item 6b: a feed with several level roles gives the groups of each role, from the highest rank. Fix publisherGroups in crates/api/ui/shell.js.';
  const both = { ...artistX, id: 61, title: 'Both', publisher_roles: ['artist', 'hosting'], release_ids: [51], child_ids: [41, 43], parent_ids: [] };
  const groups = publisherGroups(both, [...tree, both]);
  assert.deepEqual(groups.map((g) => g.id), ['pages', 'releases'], message);
  assert.deepEqual(groups[0].rows.map((r) => r.title), ['Label A', 'Artist X'], message);
  assert.deepEqual(groups[1].rows.map((r) => r.title), ['Album 1'], message);
  // A label of a feed with the roles label and hosting claims the artists.
  const both2 = { ...labelA, id: 62, publisher_roles: ['label', 'hosting'], child_ids: [41, 43], parent_ids: [] };
  const second = publisherGroups(both2, [...tree, both2]);
  assert.deepEqual(second.map((g) => [g.id, g.rows.map((r) => r.title)]),
    [['pages', ['Label A']], ['artists', ['Artist X']], ['releases', ['Album 1']]], message);
});

test('an empty group says its text (ADR 0254 item 14)', () => {
  const message = 'ADR 0254 item 14: an empty group says "Nothing published here yet.", "No artists on this label yet." or "No releases on this page.". Fix publisherGroups in crates/api/ui/shell.js.';
  const emptyHost = { ...host, child_ids: [], release_ids: [] };
  const emptyLabel = { ...labelB, child_ids: [], release_ids: [] };
  const emptyArtist = { ...artistX, release_ids: [] };
  assert.deepEqual(publisherGroups(emptyHost, [emptyHost]).map((g) => [g.rows.length, g.empty]), [[0, 'Nothing published here yet.']], message);
  assert.deepEqual(publisherGroups(emptyLabel, [emptyLabel]).map((g) => [g.rows.length, g.empty]),
    [[0, 'No artists on this label yet.'], [0, 'No releases on this page.']], message);
  assert.deepEqual(publisherGroups(emptyArtist, [emptyArtist]).map((g) => [g.rows.length, g.empty]), [[0, 'No releases on this page.']], message);
});

// ---- The release list of a page (ADR 0296 items 1 to 9) ----

const entryOf = (id, extra = {}) => ({ medium: 'music', is_release: true, no_artist: true, feed_guid: `g-${id}`, feed_url: `https://x.test/${id}.xml`, title: `Entry ${id}`, ...extra });
const releaseFeed = (id, extra = {}) => ({ id, title: `Album ${id}`, medium: 'music', kind_shown: 'album', no_artist: true, podcast_guid: `g-${id}`, public_url: `https://x.test/${id}.xml`, track_count: 3, draft_state: 'none', ...extra });
const pageOwner = (ids, extra = {}) => ({ id: 90, title: 'Owner', medium: 'publisher', connector_id: 'c1', publisher_roles: ['artist'], release_ids: ids, child_ids: [], parent_ids: [], ...extra });
const releaseGroup = (owner, feeds, items) => publisherGroups(owner, [owner, ...feeds], { items }).find((g) => g.id === 'releases');

test('the group Releases has the channel sequence and no sort (ADR 0296 items 1, 5 and 6)', () => {
  const message = 'ADR 0296 items 1, 5 and 6: list channel entries in sequence, then releases that only name the page. Fix releaseRows in crates/api/ui/shell.js.';
  const feeds = [releaseFeed(1), releaseFeed(2), releaseFeed(3), releaseFeed(4)];
  const owner = pageOwner([3, 1, 2, 4]);
  const items = [entryOf(2), entryOf(1), entryOf(3)];
  const group = releaseGroup(owner, feeds, items);
  assert.deepEqual(group.rows.map((r) => r.id), [2, 1, 3, 4], message);
  assert.deepEqual(group.rows.map((r) => r.position), [0, 1, 2, null], message);
  assert.deepEqual(group.slots, [0, 1, 2], message);
  assert.equal(group.sorts, undefined, message);
  assert.equal(group.sort, undefined, message);
  assert.deepEqual(publisherGroups(owner, [owner, ...feeds]).find((g) => g.id === 'releases').rows.map((r) => r.id), [3, 1, 2, 4],
    'ADR 0254 item 4a: with no draft entries the group keeps the sequence of release_ids.');
});

test('a row of the group Releases gives the release fields (ADR 0296 item 2)', () => {
  const message = 'ADR 0296 item 2: show the release art, title, type, track count, date, and draft state. Fix releaseRows in crates/api/ui/shell.js.';
  const feeds = [releaseFeed(1, { release_date: '2026-10-29T12:00:00Z', draft_state: 'changed', rss_image_url: 'https://x.test/a.jpg' })];
  const owner = pageOwner([1]);
  const [row] = releaseGroup(owner, feeds, [entryOf(1)]).rows;
  assert.equal(row.title, 'Album 1', message);
  assert.equal(row.typeLabel, 'Album', message);
  assert.equal(row.countText, '3 tracks', message);
  assert.equal(row.date, new Date(2026, 9, 29).toLocaleDateString([], { day: 'numeric', month: 'short', year: 'numeric' }), message);
  assert.equal(row.summary, `Album · 3 tracks · ${row.date}`, message);
  assert.equal(row.draftLabel, 'Saved, not written', message);
  assert.ok(row.image, message);
  assert.deepEqual(row.view, { name: 'feed', id: 1, from: { group: 90, trail: [] } }, message);
  const playlist = { ...releaseFeed(2, { medium: 'musicL', release_date: null }) };
  const curator = pageOwner([2], { publisher_roles: ['curator'] });
  const [list] = releaseGroup(curator, [playlist], [entryOf(2, { medium: 'musicL' })]).rows;
  assert.equal(list.date, null, 'ADR 0296 item 2: a curator page shows its playlists in the same way. Fix releaseRows in crates/api/ui/shell.js.');
  assert.equal(list.summary, 'Playlist · 3 tracks', message);
});

test('a row of the group Releases names the other pages and a missing link (ADR 0254 item 9)', () => {
  const label = { id: 70, title: 'Parent Label', medium: 'publisher', publisher_roles: ['label'], child_ids: [90], parent_ids: [] };
  const other = { id: 71, title: 'Some Label', medium: 'publisher', publisher_roles: ['label'], child_ids: [], parent_ids: [] };
  const feeds = [label, other, releaseFeed(1, { publisher_ids: [90, 70, 71] }), releaseFeed(2, { publisher_ids: [90] })];
  const owner = pageOwner([1, 2], { parent_ids: [70] });
  const rows = releaseGroup(owner, feeds, [entryOf(1)]).rows;
  assert.equal(rows[0].note, 'Also on Some Label',
    'ADR 0254 item 9: the note names only the pages that are not above or below this page. Fix noteOf in releaseRows, crates/api/ui/shell.js.');
  assert.equal(rows[0].unlistedLine, null, 'Task 220: a release in the channel has no missing link line. Fix releaseRows in crates/api/ui/shell.js.');
  assert.equal(rows[1].unlistedLine, '⚠ Owner does not list it yet',
    'Task 220: a release that only names the page tells that the page does not list it. Fix releaseRows in crates/api/ui/shell.js.');
});

test('the page release menu gives its moves and actions (ADR 0296 items 2 and 3)', () => {
  const message = 'ADR 0296 items 2 and 3: give each channel row its available moves, Change Roles when allowed, and Remove from This Page. Fix releaseRows in crates/api/ui/shell.js.';
  const ids = (position, count) => releaseMoves(position, count).map((m) => m.id);
  assert.deepEqual(ids(0, 3), ['down', 'bottom'], message);
  assert.deepEqual(ids(1, 3), ['top', 'up', 'down', 'bottom'], message);
  assert.deepEqual(ids(2, 3), ['top', 'up'], message);
  assert.deepEqual(ids(0, 1), [], message);
  assert.deepEqual(releaseMoves(1, 3).map((m) => m.label), ['Move to the Top', 'Move Up', 'Move Down', 'Move to the Bottom'], message);
  assert.equal(moveTarget('top', 2, 3), 0, message);
  assert.equal(moveTarget('up', 0, 3), null, message);
  assert.equal(moveTarget('down', 2, 3), null, message);
  assert.equal(moveTarget('bottom', 0, 3), 2, message);
  assert.equal(moveTarget('sideways', 1, 3), null, message);
  const feeds = [releaseFeed(1), releaseFeed(2), releaseFeed(3)];
  const menuFor = (position) => releaseGroup(pageOwner([1, 2, 3]), feeds, feeds.map((feed) => entryOf(feed.id))).rows[position].menu;
  const menuIds = (position) => menuFor(position).map((item) => item.id);
  assert.deepEqual(menuIds(0), ['down', 'bottom', 'roles', 'remove'], message);
  assert.deepEqual(menuIds(1), ['top', 'up', 'down', 'bottom', 'roles', 'remove'], message);
  assert.deepEqual(menuIds(2), ['top', 'up', 'roles', 'remove'], message);
  assert.equal(menuFor(0).find((item) => item.id === 'roles').separatorBefore, true, message);
  assert.equal(menuFor(0).find((item) => item.id === 'remove').separatorBefore, false, message);
  assert.equal(menuFor(2).at(-1).destructive, true, message);
});

test('one channel row has actions without a leading divider (ADR 0296 items 2 to 4)', () => {
  const message = 'ADR 0296 items 2 to 4: show Change Roles and Remove from This Page when one channel row has no move. Fix releaseRows in crates/api/ui/shell.js.';
  const row = releaseGroup(pageOwner([1]), [releaseFeed(1)], [entryOf(1)]).rows[0];
  assert.deepEqual(row.menu.map((item) => item.id), ['roles', 'remove'], message);
  assert.equal(row.menu[0].separatorBefore, false, message);
  assert.equal(row.canChangeRoles, true, message);
});

test('a read-only page has no move and no Change Roles, and keeps Remove from This Page (ADR 0345 item 73, ADR 0296 items 2 to 4)', () => {
  const message = 'ADR 0345 item 73 and ADR 0296 items 2 to 4: a page that Studio cannot write has no move and no Change Roles, and its menu keeps Remove from This Page. Fix releaseRows in crates/api/ui/shell.js.';
  const feeds = [releaseFeed(1), releaseFeed(2)];
  const rows = releaseGroup(pageOwner([1, 2], { connector_id: null }), feeds, feeds.map((feed) => entryOf(feed.id))).rows;
  assert.deepEqual(rows[0].menu.map((item) => item.id), ['remove'], message);
  assert.equal(rows[0].menu.at(-1).separatorBefore, false, message);
  assert.equal(rows[0].draggable, false, message);
  assert.equal(rows[0].canChangeRoles, false, message);
});

test('a channel entry outside the collection has its place and moves (ADR 0296 item 6)', () => {
  const message = 'ADR 0296 item 6: show each release entry outside the collection in its channel place, with its moves. Fix releaseRows in crates/api/ui/shell.js.';
  const owner = pageOwner([]);
  const rows = releaseGroup(owner, [], [entryOf(8)]);
  assert.equal(rows.rows[0].outside, true, message);
  assert.equal(rows.rows[0].title, 'Entry 8', message);
  assert.equal(rows.rows[0].summary, 'Not in your collection', message);
  assert.deepEqual(rows.rows[0].moves.map((move) => move.label), [], message);
  assert.deepEqual(rows.rows[0].menu.map((move) => move.id), ['remove'],
    'ADR 0296 item 6: show Remove from This Page when an outside row has no move. Fix releaseRows in crates/api/ui/shell.js.');
  const ownerWithWriteableList = pageOwner([], { release_ids: [], connector_id: 'host' });
  const withTwo = releaseGroup(ownerWithWriteableList, [], [entryOf(8), entryOf(9)]);
  assert.deepEqual(withTwo.rows[0].moves.map((move) => move.id), ['down', 'bottom'], message);
  assert.deepEqual(withTwo.rows[0].menu.map((move) => move.id), ['down', 'bottom', 'remove'], message);
  assert.equal(withTwo.rows[0].menu[2].separatorBefore, true,
    'ADR 0296 item 6: separate available moves from Remove from This Page. Fix releaseRows in crates/api/ui/shell.js.');
  assert.equal(withTwo.rows[0].menu.some((move) => move.id === 'roles'), false,
    'ADR 0296 item 6: do not show Change Roles for an outside row. Fix releaseRows in crates/api/ui/shell.js.');
  const named = releaseGroup(pageOwner([8]), [releaseFeed(8)], []).rows[0];
  assert.deepEqual(named.menu.map((item) => item.label), ['Add to the List'], message);
});

test('the group Releases gives moves to channel rows with a move (ADR 0296 items 2 and 5)', () => {
  const message = 'ADR 0296 items 2 and 5: channel rows have available moves, and a release that only names the page has no move. Fix releaseRows in crates/api/ui/shell.js.';
  const feeds = [releaseFeed(1), releaseFeed(2), releaseFeed(3)];
  const items = [entryOf(1), entryOf(2)];
  const flags = (owner, list = items) => releaseGroup(owner, feeds, list).rows.map((r) => [r.id, r.draggable, r.moves.map((m) => m.id)]);
  assert.deepEqual(flags(pageOwner([1, 2, 3])), [[1, true, ['down', 'bottom']], [2, true, ['top', 'up']], [3, false, []]], message);
  assert.deepEqual(flags(pageOwner([1, 2, 3], { connector_id: null })).map((r) => r[1]), [false, false, false],
    'ADR 0345 item 73: a page that Studio cannot write has no drag handle and no move. Fix releaseRows in crates/api/ui/shell.js.');
  assert.deepEqual(flags(pageOwner([1]), [entryOf(1)]), [[1, false, []]], message);
  assert.deepEqual(flags(pageOwner([1, 2, 3]), [entryOf(1)]).map((r) => r[1]), [false, false, false],
    'ADR 0296 item 5: one channel row and one release that only names the page give no move.');
});

test('a move includes an entry outside the collection and keeps other entries in place (ADR 0296 item 6a)', () => {
  const message = 'ADR 0296 item 6a: a move changes each release entry, including one outside the collection, and keeps other entries in place. Fix moveRelease in crates/api/ui/shell.js.';
  const feeds = [releaseFeed(1), releaseFeed(2), releaseFeed(3)];
  const owner = pageOwner([1, 2, 3]);
  const note = { medium: 'podcast', feed_guid: 'g-x', title: 'Not a release' };
  const outside = entryOf(9);
  const items = [note, entryOf(1), outside, entryOf(2), note, entryOf(3)];
  const group = releaseGroup(owner, feeds, items);
  assert.deepEqual(group.slots, [1, 2, 3, 5], message);
  const titles = (list) => list.map((e) => e.title);
  assert.deepEqual(titles(moveRelease(items, group.slots, 2, 0)), ['Not a release', 'Entry 2', 'Entry 1', 'Entry 9', 'Not a release', 'Entry 3'], message);
  assert.deepEqual(titles(moveRelease(items, group.slots, 0, 1)), ['Not a release', 'Entry 9', 'Entry 1', 'Entry 2', 'Not a release', 'Entry 3'], message);
  assert.equal(moveRelease(items, group.slots, 1, 1), items, message);
  assert.deepEqual(items.map((e) => e.title), ['Not a release', 'Entry 1', 'Entry 9', 'Entry 2', 'Not a release', 'Entry 3'], 'a move does not change its argument');
  assert.equal(isReleaseEntry(note), false, message);
  assert.equal(entryFeed(feeds, entryOf(2)).id, 2, message);
  assert.equal(entryFeed(feeds, outside), null, message);
});

test('each page release move gives its new position (ADR 0296 item 2)', () => {
  const message = 'ADR 0296 item 2: each menu move changes the sequence of the channel. Fix moveTarget and moveRelease in crates/api/ui/shell.js.';
  const feeds = [1, 2, 3].map((id) => releaseFeed(id));
  const items = [entryOf(1), entryOf(2), entryOf(3)];
  const slots = releaseGroup(pageOwner([1, 2, 3]), feeds, items).slots;
  const run = (kind, position) => {
    const to = moveTarget(kind, position, slots.length);
    return to === null ? null : moveRelease(items, slots, position, to).map((e) => e.title.slice(-1)).join('');
  };
  assert.equal(run('up', 0), null, message);
  assert.equal(run('down', 0), '213', message);
  assert.equal(run('top', 0), null, message);
  assert.equal(run('up', 1), '213', message);
  assert.equal(run('down', 1), '132', message);
  assert.equal(run('top', 1), '213', message);
  assert.equal(run('up', 2), '132', message);
  assert.equal(run('down', 2), null, message);
  assert.equal(run('top', 2), '312', message);
});

test('a move is one history step, and Undo gives the old remote_items (ADR 0263 item 14)', () => {
  const message = 'ADR 0263 item 14: a move is one edit of the draft through the draft save, so one history step. Do not add a second record. Fix moveInGroup in crates/api/ui/editor.js.';
  const feeds = [1, 2, 3].map((id) => releaseFeed(id));
  const before = { remote_items: [entryOf(1), entryOf(2), entryOf(3)] };
  const slots = releaseGroup(pageOwner([1, 2, 3]), feeds, before.remote_items).slots;
  const after = { remote_items: moveRelease(before.remote_items, slots, 2, 0) };
  assert.notDeepEqual(after.remote_items, before.remote_items, message);
  const history = makeHistory();
  history.record(before, null, 0);
  const undone = history.undo(after);
  assert.deepEqual(undone.remote_items, before.remote_items, message);
  assert.equal(history.canUndo, false, message);
  assert.equal(history.canRedo, true, message);
});

test('a group of a different role heading shows only with rows and has no add row (ADR 0254 item 13)', () => {
  const message = 'ADR 0254 item 13: a group of a different role heading shows only when it has rows, and it has no add row. Fix publisherGroups in crates/api/ui/shell.js.';
  const curator = { ...artistX, id: 71, title: 'Lists', publisher_roles: ['curator'], parent_ids: [40] };
  const owner = { ...host, child_ids: [41, 71] };
  const groups = publisherGroups(owner, [owner, labelA, curator]);
  assert.deepEqual(groups.map((g) => [g.id, g.heading, g.add.length]), [['pages', 'Labels and artists published here', 2], ['other-2', 'Curators', 0]], message);
  assert.deepEqual(groupIds(host, [host]), ['pages'], message);
});

test('a row of a group opens its page with the path of this page (ADR 0254 items 12a and 16)', () => {
  const message = 'ADR 0254 items 12a and 16: a row opens the page of its feed and keeps the path of this page. Fix publisherGroups in crates/api/ui/shell.js.';
  const groups = publisherGroups(labelA, tree, { from: { group: 40, trail: [] } });
  const artist = groups[0].rows[0];
  assert.deepEqual(artist.view, { name: 'feed', id: 43, from: { group: 41, trail: [40] } }, message);
  assert.deepEqual([artist.dot, artist.typeLabel, artist.countText], ['artist hollow', 'Artist', '1 release'], message);
  assert.equal(publisherGroups(host, tree)[0].rows[0].countText, '1 release', message);
  const hosts = { ...host, id: 95, child_ids: [], parent_ids: [] };
  const upper = { ...host, id: 96, title: 'Upper', child_ids: [95] };
  assert.deepEqual(publisherGroups(upper, [upper, hosts]).map((g) => [g.heading, g.rows.map((r) => r.countText)]),
    [['Labels and artists published here', []], ['Publishers', ['0 pages']]], message);
  assert.deepEqual(groups[1].rows[0].view, { name: 'feed', id: 51, from: { group: 41, trail: [40] } }, message);
});

test('the place of a feed uses music words (ADR 0254 item 11)', () => {
  const message = 'ADR 0267 item 1: the place reads "On {label}, published by {publisher}", "Independent, published by {publisher}" or "Self-published". Fix placeText in crates/api/ui/shell.js.';
  const north = { ...labelA, id: 90, title: 'Northwind Records', parent_ids: [91] };
  const river = { ...host, id: 91, title: 'Riverside', child_ids: [90, 92], parent_ids: [] };
  const onLabel = { ...artistX, id: 93, parent_ids: [90] };
  const indep = { ...artistX, id: 92, parent_ids: [91] };
  const lone = { ...artistX, id: 94, parent_ids: [] };
  const feeds = [north, river, onLabel, indep, lone];
  assert.equal(placeText(onLabel, feeds), 'On Northwind Records, published by Riverside', message);
  assert.equal(placeText(indep, feeds), 'Independent, published by Riverside', message);
  assert.equal(placeText(lone, feeds), 'Independent, self-published', message);
  assert.equal(placeText(north, feeds), 'Published by Riverside', message);
  assert.equal(placeText({ ...north, parent_ids: [] }, feeds), 'Self-published', message);
  assert.equal(placeText(river, feeds), null, message);
  // A label that is also a publisher publishes itself, so it has no place line.
  assert.equal(placeText({ ...north, parent_ids: [], publisher_roles: ['label', 'hosting'] }, feeds), null, message);
  assert.equal(draftLabel({ draft_state: 'changed' }), 'Saved, not written', message);
  assert.equal(draftLabel({}), 'No edits in Studio', message);
});

// Overview (ADR 0263 and ADR 0264).
const pg = (id, title, roles, extra = {}) => ({ id, title, medium: 'publisher', publisher_roles: roles, role_set: roles, ...extra });
const rel = (id, title, pubs, extra = {}) => ({ id, title, medium: 'music', no_artist: true, publisher_ids: pubs, ...extra });
const pl = (id, title, pubs, extra = {}) => ({ id, title, medium: 'musicl', publisher_ids: pubs, publisher_link_roles: pubs.map(() => ['curator']), ...extra });
const heads = (model, part) => (model.parts.find((p) => p.id === part) || { headings: [] }).headings;
const tileIds = (h) => (h.children.length > 0 ? h.children.flatMap(tileIds) : h.tiles.map((t) => t.id));

test('ADR 0264 items 1 to 3: label, artist, Independent and No artist yet headings, each release once', () => {
  const feeds = [
    pg(10, 'Label A', ['label']), pg(11, 'Artist B', ['artist']), pg(12, 'Artist C', ['artist']),
    rel(1, 'R1', [10, 11]), rel(2, 'R2', [11]), rel(3, 'R3', []), rel(4, 'R4', [10]), rel(5, 'R5', [12]),
  ];
  const m = overviewModel({ feeds });
  const h = heads(m, 'releases');
  assert.deepEqual(h.map((x) => x.title), ['Label A', 'Independent', 'No artist yet']);
  assert.equal(h[0].level, 1);
  assert.deepEqual(h[0].children.map((x) => x.title), ['Artist B', 'No artist yet']);
  assert.equal(h[0].children[0].level, 2);
  assert.deepEqual(h[1].children.map((x) => x.title), ['Artist B', 'Artist C']);
  const all = h.flatMap(tileIds).sort();
  assert.deepEqual(all, [1, 2, 3, 4, 5]);
  assert.equal(h[0].count, 2);
});

test('ADR 0264 item 4: tiles sort by newest date, then no date, then A to Z', () => {
  const feeds = [
    pg(11, 'Artist B', ['artist']),
    rel(1, 'Zed', [11], { release_date: '2020-01-01' }), rel(2, 'Beta', [11]), rel(3, 'Alpha', [11]),
    rel(4, 'New', [11], { release_date: '2024-05-05' }),
  ];
  const h = heads(overviewModel({ feeds }), 'releases');
  assert.deepEqual(tileIds(h[0]), [4, 1, 3, 2]);
});

test('ADR 0264 item 5: a playlist shows below each curator, and No curator yet comes last', () => {
  const feeds = [pg(20, 'Cur 1', ['curator']), pg(21, 'Cur 2', ['curator']), pl(7, 'P7', [20, 21]), pl(8, 'P8', [])];
  const h = heads(overviewModel({ feeds }), 'playlists');
  assert.deepEqual(h.map((x) => x.title), ['Cur 1', 'Cur 2', 'No curator yet']);
  assert.deepEqual(tileIds(h[0]), [7]);
  assert.deepEqual(tileIds(h[1]), [7]);
  assert.deepEqual(tileIds(h[2]), [8]);
});

test('ADR 0266 item 1: a playlist with a curator link to an artist page shows below that page', () => {
  const feeds = [pg(11, 'Artist B', ['artist']), pl(7, 'P7', [11])];
  const h = heads(overviewModel({ feeds }), 'playlists');
  assert.deepEqual(h.map((x) => x.title), ['Artist B'], 'ADR 0266 item 1: a playlist with a curator link to an artist page must show below that page. Use the curator pages function of crates/api/ui/shell.js.');
  assert.deepEqual(tileIds(h[0]), [7]);
  assert.deepEqual(unlinkedPlaylists(feeds), []);
});

test('ADR 0266 items 3 and 6: a playlist on a curator page with no curator link is in No curator yet', () => {
  const message = 'ADR 0266 items 3 and 6: the role set of the page has no effect. Use the curator pages function of crates/api/ui/shell.js.';
  const feeds = [pg(20, 'Cur 1', ['curator']), pl(7, 'P7', [20], { publisher_link_roles: [['artist']] }), pl(8, 'P8', [20], { publisher_link_roles: [[]] }), pl(9, 'P9', [20], { publisher_link_roles: undefined })];
  const h = heads(overviewModel({ feeds }), 'playlists');
  assert.deepEqual(h.map((x) => x.title), ['No curator yet'], message);
  assert.deepEqual(tileIds(h[0]), [7, 8, 9], message);
  assert.deepEqual(unlinkedPlaylists(feeds).map((f) => f.id), [7, 8, 9], message);
});

test('ADR 0266 item 4: a playlist with two curator links shows below each page, and a link without curator does not count', () => {
  const message = 'ADR 0266 item 4: a playlist with two curator links must show below each page. Use the curator pages function of crates/api/ui/shell.js.';
  const feeds = [pg(11, 'Artist B', ['artist']), pg(12, 'Label C', ['label']), pg(13, 'Host D', ['hosting']),
    pl(7, 'P7', [11, 12, 13], { publisher_link_roles: [['curator'], ['artist', 'curator'], ['hosting']] })];
  const h = heads(overviewModel({ feeds }), 'playlists');
  assert.deepEqual(h.map((x) => x.title).sort(), ['Artist B', 'Label C'], message);
  assert.deepEqual([tileIds(h[0]), tileIds(h[1])], [[7], [7]], message);
});

test('ADR 0266 item 5: the panel row of an artist page with a curator link shows the playlist row', () => {
  const message = 'ADR 0266 item 5: the row of a page with a curator link must show the playlist row below it. Use groupDestinations of crates/api/ui/shell.js.';
  const artist = pg(11, 'Artist B', ['artist'], { release_ids: [7, 8], added_at: 1 });
  const list7 = pl(7, 'P7', [11]);
  const list8 = pl(8, 'P8', [11], { publisher_link_roles: [['artist']] });
  const feeds = [artist, list7, list8];
  const closed = groupDestinations(feeds, { name: 'overview' }, []);
  assert.equal(closed.find((r) => r.key === '11').expandable, true, message);
  const rows = groupDestinations(feeds, { name: 'overview' }, ['11']);
  assert.deepEqual(rows.filter((r) => r.typeLabel === 'Playlist').map((r) => r.group), [7], message);
  assert.equal(groupDestinations([artist, list8], { name: 'overview' }, []).find((r) => r.key === '11').expandable, false, message);
});

test('ADR 0264 items 6 and 7: filters and search hide parts and empty headings', () => {
  const feeds = [pg(11, 'Artist B', ['artist']), rel(1, 'Night', [11]), rel(2, 'Day', [11]), pl(7, 'P7', [])];
  assert.deepEqual(overviewModel({ feeds, filter: 'releases' }).parts.map((p) => p.id), ['releases']);
  assert.deepEqual(overviewModel({ feeds, filter: 'playlists' }).parts.map((p) => p.id), ['playlists']);
  const found = overviewModel({ feeds, query: 'night' });
  assert.deepEqual(found.parts.map((p) => p.id), ['releases']);
  assert.deepEqual(tileIds(heads(found, 'releases')[0]), [1]);
  assert.deepEqual(overviewModel({ feeds, query: 'artist b' }).parts.flatMap((p) => p.headings).flatMap(tileIds).sort(), [1, 2]);
  const folded = [pg(11, 'A & B', ['artist']), ...feeds.slice(1)];
  const foldedHeadings = overviewModel({ feeds: folded, query: 'a and b' }).parts.flatMap((part) => part.headings);
  assert.deepEqual(foldedHeadings.flatMap(tileIds).sort(), [1, 2]);
  const none = overviewModel({ feeds, query: 'zzz' });
  assert.equal(none.empty, true);
  assert.ok(none.emptyText.includes('zzz'));
  assert.equal(overviewModel({ feeds: [], filter: 'playlists' }).emptyText, 'No playlists yet.');
  assert.equal(overviewModel({ feeds: [] }).emptyText, 'No releases yet.');
});

test('ADR 0263 item 3: the counts line leaves out a zero count, and each notice opens its target', () => {
  const feeds = [pg(11, 'Artist B', ['artist']), rel(1, 'R1', [], { draft_state: 'new' }), pl(7, 'P7', [])];
  const m = overviewModel({ feeds });
  assert.ok(m.countsText.includes('1 artist'));
  assert.ok(!m.countsText.includes('label'));
  assert.ok(!m.countsText.includes('0'));
  const fix = 'ADR 0263 item 3: each page counts once, at the heading of its first role. Fix roleCount in overviewModel, crates/api/ui/shell.js.';
  const pages = [pg(4, 'HeyCitizen', ['artist', 'hosting']), pg(10, 'TestPublisher', ['hosting']), pg(11, 'TestLabel', ['label'])];
  assert.equal(overviewModel({ feeds: pages }).countsText, '1 publisher · 1 label · 1 artist', fix);
  const by = Object.fromEntries(m.notices.map((n) => [n.id, n.view]));
  assert.deepEqual(by['no-artist'], { name: 'releases', group: 'none' });
  assert.deepEqual(by['no-curator'], { name: 'releases', group: 'no-curator' });
  assert.deepEqual(by['not-written'], { name: 'releases', group: 'not-written' }, 'ADR 0296 item 23: open the Not written list from the notice. Route it to releasesList of crates/api/ui/shell.js.');
  assert.deepEqual(overviewModel({ feeds: [pg(11, 'Artist B', ['artist'])] }).notices, []);
  assert.equal(unlinkedPlaylists(feeds).length, 1);
});

test('ADR 0263 item 8: an old Releases view and an old address open Overview', () => {
  assert.deepEqual(legacyView({ name: 'releases', sort: 'az', marked: 4, scroll: 9 }), { name: 'overview', marked: 4, scroll: 9 });
  const group = { name: 'releases', group: 'none' };
  assert.equal(legacyView(group), group);
  const nav = legacyNav({ entries: [{ name: 'releases' }, group], index: 1 });
  assert.equal(nav.entries[0].name, 'overview');
  assert.equal(nav.entries[1], group);
  assert.equal(addressSearch('?sort=az&reversed=1&view=tiles&x=2'), '?x=2');
  assert.equal(addressSearch('?sort=az'), '');
  assert.deepEqual(legacyView({ name: 'releases', group: 40, sort: 'az' }), { name: 'feed', id: 40 },
    'ADR 0263 item 12: the old group page of a publisher feed opens the page of that feed, where the group Releases has the sequence of the feed. Fix legacyView in crates/api/ui/shell.js.');
});

// ---- The Catalog rows and the list pages (ADR 0263 items 9 to 11, task 256c) ----

const curator = { id: 60, title: 'Mix Curator', medium: 'publisher', publisher_roles: ['curator'], release_ids: [72, 71, 73], added_at: 1 };
const curator2 = { id: 61, title: 'Other Curator', medium: 'publisher', publisher_roles: ['curator'], release_ids: [71], added_at: 2 };
const listA = { id: 71, title: 'List A', medium: 'musicL', publisher_ids: [60, 61], publisher_link_roles: [['curator'], ['curator']], added_at: 3, draft_state: 'none', author: 'DJ A' };
const listB = { id: 72, title: 'List B', medium: 'musicL', publisher_ids: [60], publisher_link_roles: [['curator']], added_at: 4, draft_state: 'none' };
const album3 = { id: 73, title: 'Curated Album', medium: 'music', kind_shown: 'album', no_artist: true, publisher_ids: [60], added_at: 5, draft_state: 'none' };
const listC = { id: 74, title: 'List C', medium: 'musicL', publisher_ids: [], publisher_link_roles: [], added_at: 6, draft_state: 'none' };
const onlyArtist = { id: 62, title: 'Some Artist', medium: 'publisher', publisher_roles: ['artist'], release_ids: [75], added_at: 7 };
const listD = { id: 75, title: 'List D', medium: 'musicL', publisher_ids: [62], publisher_link_roles: [['artist']], added_at: 8, draft_state: 'none' };
const playlistFeeds = [curator, curator2, listA, listB, album3, listC, onlyArtist, listD];

test('a curator row with a playlist has the open button and shows its playlists in the sequence of its feed (ADR 0263 item 10)', () => {
  const message = 'ADR 0263 item 10: below the open curator row, one row for each playlist in the sequence of release_ids. An album is not a playlist row. Use groupDestinations of crates/api/ui/shell.js.';
  const closed = groupDestinations(playlistFeeds, { name: 'overview' }, []);
  const row = closed.find((r) => r.key === '60');
  assert.equal(row.expandable, true, message);
  assert.equal(row.open, false, message);
  assert.equal(closed.some((r) => r.group === 72), false, 'ADR 0254 item 5: a closed row hides its rows.');
  const rows = groupDestinations(playlistFeeds, { name: 'overview' }, ['60']);
  const below = rows.filter((r) => r.typeLabel === 'Playlist');
  assert.deepEqual(below.map((r) => r.group), [72, 71], message);
  assert.deepEqual(below.map((r) => r.depth), [1, 1], message);
  assert.deepEqual(below.map((r) => r.count), [null, null], 'ADR 0263 item 10: a playlist row has no count.');
  assert.equal(below.every((r) => r.key === undefined && r.dot === 'playlist' && r.opens === true), true, 'ADR 0263 item 10: a playlist row has the dot, no key (so no handle and no menu) and opens.');
  assert.deepEqual(below[0].view, { name: 'feed', id: 72, from: { group: 60, trail: [] } }, 'ADR 0263 item 10: a selection opens the playlist.');
  assert.deepEqual([row.count, rows.find((r) => r.key === '60').count], [2, 2], 'ADR 0263 item 10: the count of a curator row is the number of its playlists.');
  assert.equal(rows.find((r) => r.key === '60').countLabel, '2 playlists', message);
  // A playlist with two curator pages shows below each one.
  const both = groupDestinations(playlistFeeds, { name: 'overview' }, ['60', '61']);
  assert.deepEqual(both.filter((r) => r.group === 71).map((r) => r.id), ['tree-60-playlist-71', 'tree-61-playlist-71'], message);
  // The same rows show when `all` is true.
  assert.equal(groupDestinations(playlistFeeds, { name: 'overview' }, [], { all: true }).filter((r) => r.group === 71).length, 2, message);
});

test('the panel gives "No curator yet" only when a playlist has no curator page, and "No artist yet" holds albums only (ADR 0263 items 9 and 11)', () => {
  const message = 'ADR 0263 items 9 and 11: the panel ends with "No artist yet" (albums only), "No curator yet" (playlists with no curator page) and "Other feeds". Use groupDestinations of crates/api/ui/shell.js.';
  const other = { id: 80, title: 'Video', medium: 'video' };
  const loose = { id: 81, title: 'Loose', medium: 'music', no_artist: true, publisher_ids: [] };
  const rows = groupDestinations([...playlistFeeds, loose, other], { name: 'overview' }, []);
  assert.deepEqual(rows.slice(-3).map((r) => [r.id, r.label, r.count]),
    [['group-none', 'No artist yet', 2], ['group-no-curator', 'No curator yet', 2], ['group-other', 'Other feeds', 1]], message);
  // List C has no link, and List D links only to an artist page: both are in the group.
  assert.deepEqual(unlinkedPlaylists(playlistFeeds).map((f) => f.id), [74, 75], message);
  const linked = groupDestinations([curator, listB], { name: 'overview' }, []);
  assert.equal(linked.some((r) => r.id === 'group-no-curator'), false, 'ADR 0263 item 11: "No curator yet" shows only when a playlist has no curator page.');
  assert.equal(groupDestinations([listC], { name: 'releases', group: 'no-curator' }, []).find((r) => r.group === 'no-curator').current, true, message);
});

test('the three list pages give the rows of item 7, the sequence of item 5 and no sort (ADR 0263 item 9a)', () => {
  const message = 'ADR 0263 item 9a: "No artist yet", "No curator yet" and "Other feeds" are list pages with the sequence of Overview, no sort and no letters. Use releasesList of crates/api/ui/shell.js.';
  const old = { ...listC, id: 90, title: 'Old', release_date: '2020-01-01T00:00:00Z', author: 'Host', track_count: 3 };
  const fresh = { ...listC, id: 91, title: 'Fresh', release_date: '2026-05-01T09:00:00Z' };
  const bare = { ...listC, id: 92, title: 'Abc' };
  const list = releasesList({ feeds: [bare, old, fresh, curator], connectors: [], group: 'no-curator' });
  assert.deepEqual(list.rows.map((r) => r.id), [91, 90, 92], message);
  assert.deepEqual([list.sorts, list.sort, list.letters, list.reversed, list.view], [undefined, undefined, undefined, undefined, undefined], message);
  assert.equal(list.head.title, 'No curator yet', message);
  assert.deepEqual([list.rows[1].date, list.rows[1].typeLabel, list.rows[1].countText, list.rows[1].artistLine, list.rows[1].draftLabel],
    [new Date(2020, 0, 1).toLocaleDateString([], { day: 'numeric', month: 'short', year: 'numeric' }), 'Playlist', '3 tracks', 'Curator: Host', 'No edits in Studio'], 'ADR 0263 item 7: a row has the type label, the track count, the date, the curator and the draft state.');
  assert.equal(list.rows[2].date, null, message);
  const album = { id: 93, title: 'Solo', medium: 'music', no_artist: true, publisher_ids: [], author: 'Ann', release_date: '2024-02-03T00:00:00Z' };
  assert.equal(releasesList({ feeds: [album], connectors: [], group: 'none' }).rows[0].artistLine, 'Artist: Ann', 'ADR 0263 item 7: an album row has the artist.');
  const podcast = { id: 94, title: 'Show', medium: 'video' };
  const others = releasesList({ feeds: [podcast, curator], connectors: [], sort: 'az', group: 'other' });
  assert.deepEqual([others.rows.map((r) => r.id), others.sorts, others.letters], [[94], undefined, undefined], message);
});

test('the search of a list page finds the title or the name of a linked page (ADR 0263 items 4 and 9a)', () => {
  const message = 'ADR 0263 item 4: the search ignores capital letters and finds the title or the name of a linked page. Use releasesList of crates/api/ui/shell.js.';
  const lone = { id: 95, title: 'Lone Album', medium: 'music', no_artist: true, publisher_ids: [63] };
  const lab = { id: 63, title: 'Zeta Label', medium: 'publisher', publisher_roles: ['label'], release_ids: [95] };
  const other = { id: 96, title: 'Different', medium: 'music', no_artist: true, publisher_ids: [] };
  const ids = (query) => releasesList({ feeds: [lab, lone, other], connectors: [], group: 'none', query }).rows.map((r) => r.id);
  assert.deepEqual(ids('LONE'), [95], message);
  assert.deepEqual(ids('zeta'), [95], message);
  assert.deepEqual(ids('nothing'), [], message);
});


test('ADR 0267 item 7: the top bar counts feeds that Review writes', () => {
  const message = 'ADR 0267 item 7: count feeds awaiting writes. Extend toolbarStatus and catalogChangeCount.';
  const changeSet = { id: 8, open: true, operation: { kind: 'catalog' }, catalog_steps: 1, feeds: [
    { feed_id: 1, outcome: { outcome: 'changed' } },
    { feed_id: 2, outcome: { outcome: 'changed' } },
    { feed_id: 3, outcome: { outcome: 'unchanged' } },
    { feed_id: 4, outcome: { outcome: 'changed' }, written_at: 123 },
    { feed_id: 5, outcome: { outcome: 'changed' }, blocked: 'vault_locked' },
  ] };
  for (const draft of [{ changed: false }, { changed: true }, { status: 'saving' }, { stepError: 'Save failed' }]) {
    assert.deepEqual(toolbarStatus(draft, changeSet), { text: '2 changes not written' }, message);
  }
  assert.deepEqual(toolbarStatus({}, { ...changeSet, feeds: changeSet.feeds.slice(0, 1) }), { text: '1 change not written' }, message);
  assert.deepEqual(toolbarStatus({ changed: true }, { ...changeSet, open: false }), { text: 'Saved, not written' }, message);
});

test('ADR 0267 item 7: the top bar keeps the draft state without a change set', () => {
  const message = 'ADR 0267 item 7: retain each draft state. Extend toolbarStatus.';
  for (const status of ['idle', 'loading']) assert.deepEqual(toolbarStatus({ status }), { text: 'Loading…' }, message);
  for (const status of ['waiting', 'saving']) assert.deepEqual(toolbarStatus({ status }), { text: 'Saving…' }, message);
  assert.deepEqual(toolbarStatus({ status: 'failed' }), { text: 'Not saved', error: true }, message);
  const openMessage = 'ADR 0287 item 5: a draft that cannot open did not fail a save. Keep the code in OPEN_ERRORS of errors.js.';
  for (const code of ['folder_copy_not_uploaded', 'folder_not_read', 'host_path_has_other_file']) {
    assert.deepEqual(toolbarStatus({ status: 'failed', error: { code } }), { text: 'No edits in Studio' }, openMessage);
  }
  assert.deepEqual(toolbarStatus({ status: 'failed', error: { code: 'stale_revision' } }), { text: 'Not saved', error: true }, openMessage);
  assert.deepEqual(toolbarStatus({ stepError: 'Save failed' }), { text: 'Save failed', error: true }, message);
  assert.deepEqual(toolbarStatus({ status: 'saved', changed: true }), { text: 'Saved, not written' }, message);
  assert.deepEqual(toolbarStatus({ status: 'saved', changed: false }), { text: 'No edits in Studio' }, message);
});

test('ADR 0296 items 22 to 24: Overview and Not written share one count and sequence', () => {
  const message = 'ADR 0296 items 22 to 24: show one ordered list of drafts that Studio has not written. Use notWrittenFeeds and releasesList.';
  const artist = { id: 31, title: 'Artist page', medium: 'publisher', publisher_roles: ['artist'], child_ids: [], release_ids: [], draft_state: 'changed' };
  const newest = { ...album, id: 32, title: 'Newest', release_date: '2026-01-01', draft_state: 'new' };
  const older = { ...album, id: 33, title: 'Older', release_date: '2025-01-01', draft_state: 'changed' };
  const feeds = [older, artist, newest];
  const list = notWrittenFeeds(feeds);
  const overview = overviewModel({ feeds });
  const notice = overview.notices.find((item) => item.id === 'not-written');
  const page = releasesList({ feeds, connectors: [], group: 'not-written' });
  assert.deepEqual(list.map((feed) => feed.id), [artist.id, newest.id, older.id], message);
  assert.equal(notice.text, '3 pages and releases are not written.', message);
  const person = { id: 34, title: 'Ann', medium: 'person', draft_state: 'new' };
  const withPerson = overviewModel({ feeds: [...feeds, person] });
  assert.equal(withPerson.notices.find((item) => item.id === 'not-written').text, '4 feeds are not written.');
  assert.equal(overviewModel({ feeds: [person] }).notices.find((item) => item.id === 'not-written').text, '1 feed is not written.');
  assert.deepEqual(notice.view, { name: 'releases', group: 'not-written' }, message);
  assert.equal(page.head.title, 'Not written (3)', message);
  assert.deepEqual(page.rows.map((row) => row.id), list.map((feed) => feed.id), message);
});

test('ADR 0296 item 22: the Overview bar has one Review state for unwritten drafts', () => {
  const message = 'ADR 0296 item 22: show the count and Review when drafts are not written. Extend toolbarStatus.';
  assert.deepEqual(toolbarStatus({}, null, 0), { text: 'No edits in Studio' }, message);
  assert.deepEqual(toolbarStatus({}, null, 3), { text: '3 not written' }, message);
  const changeSet = { id: 9, open: true, feeds: [{ feed_id: 1, outcome: { outcome: 'changed' } }] };
  assert.deepEqual(toolbarStatus({}, changeSet, 3), { text: '1 change not written' }, message);
});

test('ADR 0267 item 7: a page shows the change set unless it has a draft that the set does not write', () => {
  const message = 'ADR 0267 item 7 and task 260: a page draft outside the change set keeps its own Review. Change showsChangeSet.';
  const changeSet = { id: 8, open: true, feeds: [{ feed_id: 1, outcome: { outcome: 'changed' } }] };
  assert.equal(showsChangeSet(1, { changed: true }, changeSet), true, message);
  assert.equal(showsChangeSet(2, { changed: false }, changeSet), true, message);
  assert.equal(showsChangeSet(2, { changed: true }, changeSet), false, message);
  assert.equal(showsChangeSet(1, { changed: true }, { ...changeSet, open: false }), false, message);
  assert.equal(showsChangeSet(1, { changed: true }, null), false, message);
});


test('UI finding 116: the notice of a feed with no file names its kind', () => {
  const fix = 'UI finding 116: a playlist says "playlist", a publisher feed says "feed" and an album says "release". Fix noFileNotice in shell.js.';
  assert.equal(noFileNotice({ medium: 'musicL' }), 'The file host has no file for this playlist yet.', fix);
  assert.equal(noFileNotice({ medium: 'publisher' }), 'The file host has no file for this feed yet.', fix);
  assert.equal(noFileNotice({ medium: 'music', no_artist: true }), 'The file host has no file for this release yet.', fix);
});

test('UI finding 117: an image row with no loaded image shows a tile with the logo mark', () => {
  const css = readFileSync(new URL('../ui/styles.css', import.meta.url), 'utf8');
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  assert.match(css, /span\.row-preview \{[^}]*background: var\(--level-3\);/,
    'UI finding 117: an empty row preview needs a background, or the row looks indented. Fix styles.css.');
  assert.match(css, /span\.row-preview \.mark \{/,
    'UI finding 117: the empty row preview shows the logo mark. Add the rule span.row-preview .mark to styles.css.');
  assert.match(editor, /<span class="row-preview" aria-hidden="true"><span class="mark"/,
    'UI finding 117: ArtworkRow in editor.js puts the logo mark in the empty row preview.');
});

test('Overview counts same GUID files after the other notices', () => {
  const fix = 'ADR 0322 items 9 and 10: count all grouped files after not-written. Fix overviewModel.';
  const feeds = [
    { ...album, same_guid_group: 0, draft_state: 'new', release_ids: [] },
    { ...album, id: 2, same_guid_group: 0 },
    { ...album, id: 3, same_guid_group: null },
  ];
  const notices = overviewModel({ feeds }).notices;
  assert.equal(notices.at(-1).id, 'same-guid', fix);
  assert.equal(notices.at(-1).text, '2 feed files have the same GUID as another feed file.', fix);
  assert.equal(notices.at(-1).action, 'same-guid', fix);
  assert.equal(notices.at(-2).id, 'not-written', fix);
  assert.equal(overviewModel({ feeds: [{ ...album, same_guid_group: null }] }).notices.some((row) => row.id === 'same-guid'), false, fix);
  assert.equal(overviewModel({ feeds, query: 'absent', filter: 'playlists' }).notices.at(-1).text, notices.at(-1).text, fix);
});

test('sameGuidGroups sorts groups and gives feed addresses and file hosts', () => {
  const fix = 'ADR 0322 items 8 and 11: sort groups by their first title and show addresses and file hosts. Fix sameGuidGroups.';
  const feeds = [
    { id: 1, title: 'Zulu', public_url: 'https://example/z', connector_id: 7, same_guid_group: 0 },
    { id: 2, title: 'Beta', public_url: 'https://example/b', connector_id: 7, same_guid_group: 1 },
    { id: 3, title: 'Alpha', path: 'alpha.xml', connector_id: 8, same_guid_group: 1 },
    { id: 4, title: 'Yankee', public_url: 'https://example/y', connector_id: 7, same_guid_group: 0 },
    { id: 5, title: 'Other', same_guid_group: null },
  ];
  const groups = sameGuidGroups(feeds, [{ id: 7, name: 'Home' }, { id: 8, name: 'Archive' }]);
  assert.deepEqual(groups.map((group) => group.id), [1, 0], fix);
  assert.deepEqual(groups[0].feeds.map((feed) => [feed.title, feed.address, feed.host]), [
    ['Alpha', 'alpha.xml', 'Archive'], ['Beta', 'https://example/b', 'Home'],
  ], fix);
  assert.deepEqual(sameGuidGroups([feeds[0], feeds[1]]), [], fix);
});

test('the same GUID sheet uses the shared removal operation and reloads the collection', () => {
  const fix = 'ADR 0322 item 12: keep the confirmation and undo through removeFeedFromCollection. Fix SameGuidSheet.';
  const source = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  const sheet = source.slice(source.indexOf('function SameGuidSheet('), source.indexOf('function ChangedFeedsSheet('));
  assert.match(sheet, /removeFeedFromCollection\(feed, deleteUndo, onListChanged\)/, fix);
  assert.match(sheet, /groups.length === 0.*close\(\)/, fix);
  assert.match(sheet, /Remove from Collection/, fix);
});


test('the core no_artist field defines the set (ADR 0322 item 13)', () => {
  const message = 'ADR 0322 item 13: use only no_artist === true. Fix unlinkedReleases.';
  const rows = [
    { ...album, id: 1, no_artist: true, publisher_ids: [20] },
    { ...album, id: 2, no_artist: false, publisher_ids: [] },
    { ...album, id: 3, no_artist: undefined },
    { ...album, id: 4, no_artist: 'true' },
  ];
  assert.deepEqual(unlinkedReleases(rows).map((row) => row.id), [1], message);
});

const nameFeeds = [
  { ...album, id: 101, title: 'Zebra', author: 'Matt  The Tall ' },
  { ...album, id: 102, title: 'Apple', author: 'Matt the Tall' },
  { ...album, id: 103, title: 'Bare', author: ' \t ' },
  { ...album, id: 104, title: 'Early', author: 'Amy' },
  { ...artist, id: 201, title: 'Matt THE TALL', connector_id: 'c1' },
  { ...artist, id: 202, title: 'Matt the Tall ', connector_id: 'c2' },
  { ...artist, id: 203, title: 'Amy', connector_id: null },
  { ...label, id: 204, title: 'Amy', connector_id: 'c1' },
];
const groupedNames = (feeds = nameFeeds, query = '') => artistNameGroups(
  releasesList({ feeds, group: 'none', query }).rows, feeds);

test('artist names give ordered groups and count text (ADR 0322 item 14)', () => {
  const message = 'ADR 0322 item 14: group normalized authors and sort titles A to Z. Fix artistNameGroups.';
  const groups = groupedNames();
  assert.deepEqual(groups.map(({ key, name, count, countText }) => ({ key, name, count, countText })), [
    { key: 'amy', name: 'Amy', count: 1, countText: 'Amy · 1 release' },
    { key: 'matt the tall', name: 'Matt the Tall', count: 2, countText: 'Matt the Tall · 2 releases' },
    { key: '', name: 'No artist name', count: 1, countText: 'No artist name · 1 release' },
  ], message);
  assert.deepEqual(groups[1].rows.map((row) => row.id), [102, 101], message);
  const unicode = groupedNames([{ ...album, author: '\u0085 Matt\u00a0The Tall \n' }]);
  assert.equal(unicode[0].key, 'matt the tall', message);
});

test('artist groups fold names and keep a symbol separate from an empty name', () => {
  const page = { ...artist, id: 201, title: 'A and B', connector_id: 'c1' };
  const feeds = [
    { ...album, id: 101, title: 'One', author: 'A & B' },
    { ...album, id: 102, title: 'Two', author: 'A and B' },
    { ...album, id: 103, title: 'Three', author: '☆' },
    { ...album, id: 104, title: 'Four', author: '' },
    page,
  ];
  const groups = groupedNames(feeds);
  assert.deepEqual(groups.map(({ key, count, match }) => [key, count, match?.id]), [
    ['☆', 1, undefined], ['a and b', 2, 201], ['', 1, undefined],
  ]);
  assert.deepEqual(groupedNames(feeds, 'a and b')[0].rows.map((row) => row.id), [101, 102]);
  const owner = 'musicindex ADR 0117 R-CORE-1: a search text of symbols only finds the names that contain it. Fix nameMatches in crates/api/ui/shell.js.';
  assert.deepEqual(groupedNames(feeds, '!!!'), [], owner);
  assert.deepEqual(groupedNames(feeds, '☆').map((group) => group.key), ['☆'], owner);
});

test('artist groups offer writable artist pages only (ADR 0322 item 16)', () => {
  const message = 'ADR 0322 item 16: match the first writable artist page A to Z. Fix artistNameGroups.';
  const groups = groupedNames();
  assert.equal(groups[0].match, null, message);
  assert.equal(groups[1].match.id, 201, message);
  assert.equal(groups[2].match, null, message);
  assert.deepEqual(groups[0].pages.map((page) => page.id), [201, 202], message);
});

test('the matching artist page is first and appears once (ADR 0344)', () => {
  const feeds = [...nameFeeds, { ...artist, id: 205, title: 'Aardvark', connector_id: 'c1' }];
  const group = groupedNames(feeds).find((group) => group.key === 'matt the tall');
  assert.deepEqual(artistMenuItems(group), [
    { id: 201, label: 'Matt THE TALL', line: 'Same name as these releases' },
    { id: 205, label: 'Aardvark' },
    { id: 202, label: 'Matt the Tall ' },
    { heading: true, label: 'Needs a step first' },
    { id: 203, step: true, label: 'Amy', line: 'No file host' },
    { separator: true },
    { make: true, label: 'Make an Artist Page' },
  ]);
});

test('a group with no artist name has no matching page item (ADR 0344)', () => {
  const group = groupedNames().find((group) => !group.key);
  const items = artistMenuItems({ ...group, match: group.pages[0] });
  assert.deepEqual(items, [
    { id: 201, label: 'Matt THE TALL' },
    { id: 202, label: 'Matt the Tall ' },
    { heading: true, label: 'Needs a step first' },
    { id: 203, step: true, label: 'Amy', line: 'No file host' },
    { separator: true },
    { make: true, label: 'Make an Artist Page' },
  ]);
  assert.ok(items.every((item) => item.line !== 'Same name as these releases'));
});

test('no artist page gives a reason above the make item (ADR 0350)', () => {
  assert.deepEqual(artistMenuItems({ key: '', pages: [] }), [
    { heading: true, label: 'No artist page that Studio can write.' },
    { make: true, label: 'Make an Artist Page' },
  ]);
});

test('the menu has the missing parts after pages and before the separator (ADR 0350)', () => {
  const feeds = [album, { ...artist, id: 2, title: 'Ready', connector_id: 1 },
    { ...publisher, id: 3, title: 'Empty', publisher_roles: [], connector_id: null },
    { ...artist, id: 4, title: 'No host', connector_id: null },
    { ...label, id: 5, title: 'Label', connector_id: null }];
  const menu = artistMenuItems(artistNameGroups([album], feeds)[0]);
  assert.deepEqual(menu.map((entry) => entry.label || 'separator'),
    ['Ready', 'Needs a step first', 'Empty', 'No host', 'separator', 'Make an Artist Page']);
  assert.deepEqual(menu.filter((entry) => entry.step).map((entry) => entry.line),
    ['No role · No file host', 'No file host']);
});

test('an artist group adds only the releases that Studio can write (ADR 0383 item 150)', () => {
  const message = 'ADR 0383 item 150: a read-only release stays in its group. Fix artistNameGroups in crates/api/ui/shell.js.';
  const release = (id, author, connector_id) => ({ ...album, id, title: `T${id}`, author, connector_id });
  const groups = groupedNames([
    release(1, 'Amy', 'c1'), release(2, 'Amy', null), release(3, 'Bo', null), release(4, 'Bo', null), release(5, 'Cy', 'c1'),
  ]);
  assert.deepEqual(groups.map((group) => [group.count, group.writable.map((row) => row.id), group.readOnlyLine]), [
    [2, [1], 'Studio cannot write 1 release of this group. That release stays here.'],
    [2, [], 'Studio cannot write 2 releases of this group. Those releases stay here.'],
    [1, [5], null],
  ], message);
});

test('artist group actions use only searched rows (ADR 0322 item 15)', () => {
  const message = 'ADR 0322 item 15: filter before grouping and assigning releases. Fix artistNameGroups and releasesList.';
  const groups = groupedNames(nameFeeds, 'zebra');
  assert.equal(groups.length, 1, message);
  assert.equal(groups[0].countText, 'Matt  The Tall  · 1 release', message);
  assert.deepEqual(groups[0].rows.map((row) => row.id), [101], message);
  assert.equal(groupedNames(nameFeeds, 'not found').length, 0, message);
  assert.equal(groupedNames(nameFeeds, 'AMY')[0].rows[0].id, 104, message);
});

test('the add releases sheet gives groups, start selection, and search (ADR 0322 items 17 and 18)', () => {
  const message = 'ADR 0322 items 17 and 18: select matching names and search titles and authors. Fix addReleasesSheet.';
  const feeds = [...nameFeeds, { ...album, id: 105, author: 'Matt the Tall', no_artist: false }];
  const page = nameFeeds.find((feed) => feed.id === 201);
  const view = addReleasesSheet(feeds, page);
  assert.equal(view.title, 'Add releases to Matt THE TALL', message);
  assert.deepEqual(view.groups.map((group) => [group.title, group.rows.map((row) => row.id)]), [
    ['Same artist name', [102, 101]], ['In your collection', [103, 104]],
  ], message);
  assert.deepEqual(view.selectedIds, [102, 101], message);
  assert.deepEqual([view.count, view.button, view.ready], [2, 'Add 2 Releases', true], message);
  const one = addReleasesSheet(feeds, page, '', [104]);
  assert.deepEqual([one.count, one.button, one.ready], [1, 'Add 1 Release', true], message);
  assert.equal(one.groups[1].rows.find((row) => row.id === 104).checked, true, message);
  assert.equal(addReleasesSheet(feeds, page, '', []).ready, false, message);
  assert.ok(view.groups[0].rows.every((row) => row.checked), message);
  assert.ok(view.groups[1].rows.every((row) => !row.checked), message);
  assert.deepEqual(addReleasesSheet(feeds, page, 'APPLE').groups[0].rows.map((row) => row.id), [102], message);
  assert.deepEqual(addReleasesSheet(feeds, page, 'amy').groups[1].rows.map((row) => row.id), [104], message);
  assert.deepEqual(addReleasesSheet(feeds, page, 'missing').groups.map((group) => group.rows), [[], []], message);
  assert.deepEqual(addReleasesSheet(feeds, page, 'missing').selectedIds, [102, 101], message);
});

test('the add releases sheet uses the match form for search and start selection', () => {
  const page = { ...artist, title: 'A and B' };
  const feeds = [
    { ...album, id: 101, title: 'Guns N’ Roses', author: 'A & B' },
    { ...album, id: 102, title: 'Other', author: 'Another artist' },
  ];
  const view = addReleasesSheet(feeds, page, 'guns n roses');
  assert.deepEqual(view.selectedIds, [101]);
  assert.deepEqual(view.groups[0].rows.map((row) => row.id), [101]);
  assert.deepEqual(view.groups[1].rows, []);
});

test('Add release opens the sheet on each artist page that Studio can write (ADR 0383 item 71)', () => {
  const message = 'ADR 0383 item 71: open the sheet with no condition on the free releases. Fix openAddRelease.';
  const source = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  const action = source.slice(source.indexOf('const openAddRelease ='), source.indexOf('// The groups of the page', source.indexOf('const openAddRelease =')));
  assert.match(action, /if \(!readOnly && roles.includes\('artist'\)\) \{/, message);
  assert.match(action, /else openReleaseForm\(start\)/, message);
  assert.match(action, /start = start \|\| releaseAdd\(feed, model.title\)\?\.start \|\| \{\}/, message);
  assert.match(source, /onAddRelease=\$\{\(\) => openAddRelease\(more && more.start\)\}/, message);
  assert.match(source, /if \(entry.id === 'release'\) \{ openAddRelease\(entry.start\); return; \}/, message);
  assert.match(source, /onClick=\$\{\(\) => openAddRelease\(\)\}>\$\{FIRST_STEPS.album.action\}/, message);
});

const hit = (guid, extra = {}) => ({
  feed_guid: guid, feed_url: `https://host.example:8443/${guid}.xml`, title: `Title ${guid}`, artist: 'Ann', kind_shown: 'album', medium: 'music', ...extra,
});

test('the add releases sheet has no collection group with no free release (ADR 0383 item 71)', () => {
  const message = 'ADR 0383 item 71: leave out both collection groups and keep Music Index. Fix addReleasesSheet.';
  const view = addReleasesSheet([], artist);
  assert.deepEqual(view.groups, [], message);
  assert.deepEqual(view.musicIndex, [], message);
  assert.equal(view.musicIndexHint, 'Enter a name to search Music Index.', message);
  assert.equal(addReleasesSheet([], artist, 'ann').musicIndexHint, null, message);
  assert.deepEqual([view.button, view.ready, view.ownerLine], ['Add 0 Releases', false, null], message);
  assert.equal(view.result, `The selected releases go on ${artist.title}.`, message);
});

test('the group On Music Index gives its rows (ADR 0383 item 71)', () => {
  const message = 'ADR 0383 item 71: give music feeds only, with the host and On this page. Fix addReleasesSheet.';
  const hits = [
    hit('a'),
    hit('b', { kind_shown: null, medium: 'podcast' }),
    hit('h', { kind_shown: null, medium: 'musicL' }),
    hit('c', { in_studio_id: 4, writable: true }),
    hit('d', { in_studio_id: 5, writable: false }),
    hit('e'),
    hit('f'),
    hit('g', { feed_url: null }),
  ];
  const items = [
    // A link with no type is also a link of this page.
    { is_release: false, feed_guid: 'E' },
    { is_release: true, feed_guid: 'a', item_guid: 'track' },
    { is_release: true, feed_url: 'https://host.example:8443/f.xml' },
  ];
  const view = addReleasesSheet([], artist, 'ann', null, { hits, items });
  assert.deepEqual(view.musicIndex.map((row) => [row.feed_guid, row.listed]),
    [['a', false], ['h', false], ['d', false], ['e', true], ['f', true]], message);
  assert.equal(view.musicIndex[0].host, 'host.example:8443', message);
});

test('a selection from Music Index stays and counts (ADR 0383 items 71 and 151)', () => {
  const message = 'ADR 0383 item 71: keep a selected row after a new search, and count both sources. Fix addReleasesSheet.';
  let picked = toggleMusicIndexPick([], hit('a'));
  const one = addReleasesSheet([], artist, 'ann', null, { hits: [hit('a')], picked });
  assert.deepEqual([one.button, one.ready, one.musicIndexSelected], ['Add 1 Release', true, ['a']], message);
  assert.equal(one.ownerLine, 'The owner of Title a must confirm this link. Until then, apps show a claim.', message);

  picked = toggleMusicIndexPick(picked, hit('b'));
  const later = addReleasesSheet([], artist, 'other', null, { hits: [hit('z')], picked });
  assert.deepEqual(later.musicIndex.map((row) => row.feed_guid), ['z', 'a', 'b'], message);
  assert.equal(later.button, 'Add 2 Releases', message);
  assert.equal(later.ownerLine,
    'The owner of each release from Music Index must confirm the link. Until then, apps show a claim.', message);
  assert.deepEqual(later.musicIndexRequest, [
    { feed_guid: 'a', feed_url: 'https://host.example:8443/a.xml' },
    { feed_guid: 'b', feed_url: 'https://host.example:8443/b.xml' },
  ], message);

  const both = addReleasesSheet(nameFeeds, nameFeeds.find((feed) => feed.id === 201), '', [104], { picked });
  assert.equal(both.button, 'Add 3 Releases', message);
  assert.deepEqual(toggleMusicIndexPick(picked, hit('a')).map((row) => row.feed_guid), ['b'], message);
});

test('the add releases sheet has no read-only release in the collection groups (ADR 0383 item 71)', () => {
  const message = 'ADR 0383 items 71 and 151: the add step refuses a release that Studio cannot write. Fix addReleasesSheet.';
  assert.deepEqual(addReleasesSheet([readOnly], artist).groups, [], message);
  const view = addReleasesSheet([readOnly, album], artist);
  assert.deepEqual(view.groups.flatMap((group) => group.rows.map((row) => row.id)), [album.id], message);
});

test('Remove from This Page follows a divider after Change Roles (ADR 0345 item 73)', () => {
  const message = 'ADR 0345 item 73: separate removal from Change Roles when there are no moves. Fix releaseRows.';
  const row = releaseGroup(pageOwner([1]), [releaseFeed(1)], [entryOf(1)]).rows[0];
  assert.equal(row.menu.find((item) => item.id === 'remove').separatorBefore, true, message);
});


test('both release actions record Catalog undo (ADR 0322 items 20 and 21)', () => {
  const message = 'ADR 0322 items 20 and 21: share the route and record Catalog undo. Fix both release actions.';
  const app = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  assert.match(app, /export function addReleasesToArtist\(artistId, releaseIds, musicIndex = \[\]\)/, message);
  assert.match(app, /await onCatalogChanged\(answer\)/, message);
  assert.match(app, /onCatalogChanged=\$\{catalogChanged\}/, message);
  assert.match(editor, /releases \? await addReleasesToArtist\(page.id, selectedIds, view.musicIndexRequest\)/, message);
  assert.match(editor, /onMoved=\$\{\(answer\) => nav.catalogChanged\(answer\)\}/, message);
});

test('a selected draft host makes the artist page usable before its write (ADR 0350)', () => {
  const feed = { ...artist, id: 8, connector_id: null, has_host: true };
  const group = artistNameGroups([album], [album, feed])[0];
  assert.deepEqual(group.pages.map((page) => page.id), [8]);
  assert.deepEqual(group.needsStep, []);
});

test('a release row identifies its link address with a space', () => {
  const page = { id: 10, publisher_roles: ['artist'] };
  const items = [
    { medium: 'MuSiC', is_release: true, feed_guid: 'a', feed_url: 'https://example.test/my release' },
    { medium: 'music', is_release: true, feed_url: 'https://example.test/other' },
  ];
  const feeds = [{ id: 1, medium: 'music', podcast_guid: 'a', public_url: 'https://example.test/my%20release' },
    { id: 2, medium: 'music', public_url: 'https://example.test/other' }];
  const { rows } = releaseRows(page, feeds, { items });
  assert.deepEqual(rows.map(({ id, spacedAddress }) => [id, spacedAddress]),
    [[1, 'https://example.test/my release'], [2, null]]);
});

test('a first-role curator with albums and no playlists shows no playlists', () => {
  const page = { id: 10, medium: 'publisher', publisher_roles: ['curator'], release_ids: [1] };
  const album = { id: 1, medium: 'music', track_count: 8 };
  const row = groupDestinations([page, album], { name: 'root' }).find(({ group }) => group === 10);
  assert.equal(row.countText, 'no playlists');
  // The heading of a page with both roles is "Artists", so its count is of releases.
  const both = { ...page, publisher_roles: ['artist', 'curator'], release_ids: [] };
  assert.equal(groupDestinations([both], { name: 'root' }).find(({ group }) => group === 10).countText, 'no releases',
    'ADR 0383 item 26: the heading gives the count. Fix groupDestinations in shell.js.');
});

test('the alternate publisher line excludes a curator with no publisher role', () => {
  const feeds = [
    { id: 1, medium: 'publisher', publisher_roles: ['label'], child_ids: [3] },
    { id: 2, medium: 'publisher', title: 'Curator', publisher_roles: ['curator'], child_ids: [3] },
    { id: 3, medium: 'publisher', publisher_roles: ['artist'], parent_ids: [1, 2] },
  ];
  const row = groupDestinations(feeds, { name: 'root' }, ['1']).find(({ key }) => key === '1/3');
  assert.equal(row.also, null);
});

test('publisher groups show the Catalog child menu and the core link role line', async () => {
  const { catalogRowMenu } = await import('../ui/movepages.js');
  const page = { id: 10, medium: 'publisher', publisher_roles: ['label'], child_ids: [11], release_ids: [12, 13] };
  const child = { id: 11, medium: 'publisher', publisher_roles: ['artist'], parent_ids: [10], connector_id: 1 };
  const release = { id: 12, medium: 'music', podcast_guid: 'a' };
  const playlist = { id: 13, medium: 'musicL', publisher_ids: [10], publisher_link_roles: [['curator']] };
  const feeds = [page, child, release, playlist];
  const groups = publisherGroups(page, feeds, {
    items: [{ medium: 'music', is_release: true, feed_guid: 'a', rel: 'label,hosting' }],
    linkRoles: { 'label,hosting': { roles: ['label', 'hosting'] } },
  });
  assert.deepEqual(groups.find(({ id }) => id === 'artists').rows[0].menu, catalogRowMenu(child, feeds));
  assert.deepEqual(groups.find(({ id }) => id === 'releases').rows.map(({ roleLine }) => roleLine),
    ['Label · Publisher', 'Curator']);
  // The two sides of the link give different roles (ADR 0383 item 26).
  const both = { ...release, publisher_ids: [10], publisher_link_roles: [['artist', 'label']] };
  const row = publisherGroups(page, [page, child, both], {
    items: [{ medium: 'music', is_release: true, feed_guid: 'a', rel: 'label' }], linkRoles: { label: { roles: ['label'] } },
  }).find(({ id }) => id === 'releases').rows[0];
  assert.equal(row.roleLine, 'Artist · Label', 'ADR 0383 item 26: fix releaseRows in shell.js.');
});
