import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { mediumKind, isEditable, isRelease, otherFeedText, otherFeeds, podcastSections, podcastEpisodes, episodeInsertPosition, episodeNeighbors, trackKeys, trackIndexOf, moveOpenTrack, itemFieldTarget, itemGuidText,
  pageTabs, groupDestinations, releasesList, overviewModel, leftPanel, narrowStack, pushView } from '../ui/shell.js';
import { panelSet, startNotice } from '../ui/outsidecheck.js';
import { pageSequence, tierError, trackTabs } from '../ui/pages.js';
import { CONFIRMS, paymentBlockTimeSplitHint, timeSplitCounts } from '../ui/confirms.js';
import { checkRows, findingTarget } from '../ui/feedcheck.js';
import { badFieldRows, fieldRows, groupLabel, mergeRows, podcastChoiceLabel } from '../ui/review.js';
import { restoreGuids } from '../ui/undohistory.js';
import { withItemDate } from '../ui/datetime.js';
import { filePickerMatch, filePickerPath, missingFileFinding } from '../ui/fileaddress.js';
import { fieldKind } from '../ui/picker.js';
import { op3Hint } from '../ui/op3.js';
import { deletedNotice } from '../ui/feeddelete.js';
import { uploadSheetModel } from '../ui/manualupload.js';
import { t } from '../ui/text.js';
import { shownSource } from './shown.mjs';

const podcast = { id: 1, medium: 'podcast', title: 'Podcast', connector_id: 1 };

test('ADR 0324 gives a podcast its type, connector check, and read-only text', () => {
  assert.deepEqual(mediumKind('PODCAST'), { label: 'Podcast', dot: 'feed hollow' });
  assert.equal(isEditable(podcast), true);
  assert.equal(isEditable({ ...podcast, connector_id: null }), false);
  assert.equal(isRelease(podcast), false);
  assert.equal(otherFeedText({ ...podcast, connector_id: null }),
    'This podcast is not on a file host that Studio can write. Move it to a file host in Studio to edit it.');
});

test('ADR 0389 gives channel fields, live shows, payments, and episode pages', () => {
  const sections = podcastSections();
  assert.deepEqual(sections, pageSequence('podcast'));
  assert.equal(tierError('podcast', sections), null);
  assert.deepEqual(sections.find((section) => section.id === 'channel').fields, ['title', 'author', 'artwork', 'description', 'link', 'categories', 'show-type', 'explicit']);
  assert.equal(sections.find((section) => section.id === 'episodes').editable, true);
  assert.equal(sections.some((section) => ['tracks', 'credits', 'publishers'].includes(section.id)), false);
  const tabs = pageTabs(podcast, { name: 'feed' });
  assert.deepEqual(tabs.map((tab) => tab.label), ['Podcast', 'Live Shows', 'Payments', 'Files', 'Settings']);
  assert.deepEqual(pageSequence('recipients').map((section) => section.id), ['payments', 'fundings']);
  const model = { items: [
    { guid: 'old', title: 'Old', pub_date: '2020-01-01T00:00:00Z' },
    { _cid: 20, title: 'No date' },
    { guid: 'new', title: 'New', pub_date: '2026-01-01T00:00:00Z' },
  ] };
  assert.deepEqual(podcastEpisodes(model).map((row) => row.key), ['new', 'old', 'cid-20']);
  for (const row of podcastEpisodes(model)) assert.ok(trackIndexOf(model.items, row.key) >= 0);
  assert.deepEqual(episodeNeighbors(model, 'new'), { newer: null, older: 'old' });
  assert.deepEqual(episodeNeighbors(model, 'old'), { newer: 'new', older: 'cid-20' });
  assert.deepEqual(episodeNeighbors(model, 'cid-20'), { newer: 'old', older: null });
  const outline = leftPanel({ view: { name: 'feed', id: 1 }, feeds: [podcast], model, vaultOpen: true });
  assert.deepEqual(outline.items.filter((row) => row.page === 'track').map((row) => row.track), ['new', 'old', 'cid-20']);
  assert.equal(outline.items.some((row) => row.action === 'add-tracks'), false);
});

test('ADR 0324 puts Podcasts after Other feeds and after the playlists', () => {
  const video = { id: 2, medium: 'video', title: 'Video' };
  const playlist = { id: 3, medium: 'musicL', title: 'Playlist' };
  const feeds = [podcast, video, playlist];
  const rows = groupDestinations(feeds, { name: 'releases', group: 'podcasts' }, []);
  assert.deepEqual(rows.slice(-2).map((row) => [row.label, row.count]), [['Other feeds', 1], ['Podcasts', 1]]);
  assert.equal(rows.at(-1).current, true);
  assert.deepEqual(otherFeeds(feeds), [video]);
  assert.deepEqual(releasesList({ feeds, connectors: [], group: 'podcasts' }).rows.map((row) => row.id), [1]);
  const model = overviewModel({ feeds });
  assert.deepEqual(model.parts.map((part) => part.id), ['playlists', 'podcasts']);
  assert.deepEqual(model.parts.at(-1).headings[0].tiles.map((tile) => tile.id), [1]);
  assert.deepEqual(panelSet(feeds, 'podcasts'), [podcast]);
  assert.match(startNotice([podcast], { 1: 'choose' }).chooseText, /^1 podcast changed/);
  assert.equal(groupDestinations([video], { name: 'overview' }, []).some((row) => row.group === 'podcasts'), false);
  assert.equal(overviewModel({ feeds: [video] }).parts.some((part) => part.id === 'podcasts'), false);
  assert.equal(overviewModel({ feeds, query: 'absent' }).parts.some((part) => part.id === 'podcasts'), false);
});

test('ADR 0324 adds the podcast option and keeps the suggested medium selection', () => {
  const source = shownSource('app.js');
  assert.ok(source.includes('<option value="podcast">Podcast (podcast)</option>'));
  assert.ok(source.includes("setMedium(result.medium_problem?.suggested || '')"));
});

test('ADR 0389 uses episode labels on the shared tabs and date repair', () => {
  assert.deepEqual(trackTabs({ kind: 'episode' }).map((tab) => tab.label), ['Episode', 'Credits', 'Transcript', 'Payments', 'More']);
  const [row] = checkRows({ findings: [{ kind: 'no_pub_date', entry: 'old', repair: 'open_the_track' }] }, { kind: 'episode' });
  assert.equal(row.button, 'Open the Episode');
  assert.equal(row.track, 'old');
});

test('Outside Review, Payments, Settings and Files use podcast words', () => {
  const kind = 'episode';
  assert.equal(t('editor-the-track-order-changed', { kind }), 'The episode sequence changed.');
  assert.equal(t('values-these-recipients-get-the-payments', { kind }),
    'These recipients get the payments for each episode that has no recipients of its own.');
  assert.equal(t('editor-op3-counts-the-downloads-of', { kind }),
    'OP3 counts the downloads of each episode. Studio adds the OP3 address to each audio address.');
  assert.equal(op3Hint({ prefixed: 1, tracks: 3 }, kind), '1 of 3 episodes use OP3');
  assert.equal(t('editor-move-this-release', { source: 'podcast' }), 'Move This Podcast…');
  assert.equal(t('editor-release-folder', { source: 'podcast' }), 'Podcast folder');
  assert.equal(deletedNotice({ ...podcast, host_deleted: true }).text,
    'The feed file of this podcast is deleted from its file host.');
  assert.equal(uploadSheetModel({}, false, 'podcast').noMatch, 'This address matches no file of this podcast');
});

test('ADR 0389 opens an episode from Review and puts the podcast below it', () => {
  const [{ target }] = badFieldRows([{ field: 'items/0/transcripts/0/url', guid: 'old' }], podcast, { items: [{ key: 0, guid: 'old' }] });
  assert.deepEqual(target, { name: 'feed', id: 1, page: 'track', track: 'old', tab: 'lyrics' });
  const parent = { name: 'feed', id: 1 };
  assert.deepEqual(narrowStack(target, [podcast]).slice(-2), [parent, target]);
  assert.deepEqual(pushView({ entries: [parent], index: 0 }, target, true, podcast).entries, [parent, target]);
});

test('ADR 0389 gives the number of song payments that Studio removes', () => {
  assert.equal(CONFIRMS.removeRecipients('episode', { total: 3, songs: 3 }, 'podcast').text,
    'The episode then uses the recipients of the podcast. Studio also removes 3 song payments.');
  assert.match(CONFIRMS.removeRecipients('show', { total: 1, songs: 1 }).text, /Studio also removes 1 song payment\.$/);
  assert.match(CONFIRMS.removeRecipients('track', { total: 2, songs: 2 }).text, /Studio also removes 2 song payments\.$/);
  assert.equal(CONFIRMS.removeRecipients('track', timeSplitCounts([])).text, 'The track then uses the recipients of the release.');
});

test('Duplicate GUIDs use distinct keys in the list, outline, and pager', () => {
  const items = [
    { _cid: 10, key: 0, guid: 'shared', pub_date: '2026-01-01' },
    { _cid: 11, key: 1, guid: 'shared', pub_date: '2026-02-01' },
    { _cid: 12, key: 2 },
  ];
  const model = { items };
  assert.deepEqual(trackKeys(items), ['shared', 'cid-11', 'cid-12']);
  assert.equal(trackIndexOf(items, 'shared'), 0);
  assert.equal(trackIndexOf(items, 'cid-11'), 1);
  assert.equal(trackIndexOf(items, 'cid-10'), 0);
  assert.deepEqual(episodeNeighbors(model, 'cid-11'), { newer: null, older: 'shared' });
  const outline = (feed) => leftPanel({ view: { name: 'feed', id: 1 }, feeds: [feed], model, vaultOpen: true })
    .items.filter((row) => row.page === 'track').map((row) => row.track);
  assert.deepEqual(outline(podcast), ['cid-11', 'shared', 'cid-12']);
  assert.deepEqual(outline({ ...podcast, medium: 'music' }), ['shared', 'cid-11', 'cid-12']);
});

test('A date finding opens a track or episode with no GUID', () => {
  const finding = { kind: 'no_pub_date', field: 'items/1/pub_date', repair: 'open_the_track' };
  const model = { items: [{ key: 0, _cid: 10 }, { key: 1, _cid: 11 }] };
  for (const [kind, word] of [['track', 'Track'], ['episode', 'Episode']]) {
    const [row] = checkRows({ findings: [finding] }, { kind });
    assert.equal(row.button, `Open the ${word}`);
    assert.deepEqual(findingTarget(model, row.finding, row.action), { page: 'track', track: 'cid-11' });
  }
});

test('Position keeps the moved track open when two tracks have the same GUID', () => {
  const first = { _cid: 10, guid: 'shared' };
  const second = { _cid: 11, guid: 'shared' };
  for (const [from, to, key] of [[0, 1, 'cid-10'], [1, 0, 'shared']]) {
    const items = [first, second];
    const moved = moveOpenTrack(items, from, to);
    assert.deepEqual(moved.items, [second, first]);
    assert.equal(moved.track, key);
    assert.equal(moved.items[trackIndexOf(moved.items, moved.track)], items[from]);
  }
});

test('Choose a File uses the saved field path and checks the item and plain address', () => {
  const url = 'https://files.example/audio.mp3';
  const finding = { kind: 'missing_file', field: 'items/1/enclosure/url', place: 'track-audio', url };
  const other = { key: 0, _cid: 10, enclosure: { url } };
  const item = { key: 1, _cid: 11, enclosure: { url: 'https://op3.dev/e/files.example/audio.mp3' } };
  const model = { items: [item, other] };
  const target = findingTarget(model, finding, 'choose-file');
  assert.deepEqual(target, { page: 'track', track: 'cid-11', tab: 'track', clientField: 'items/11/enclosure/url' });
  assert.deepEqual(filePickerMatch(model, finding, target.clientField, 'track-audio', item),
    { direct: true, path: ['items', '0', 'enclosure', 'url'] });
  assert.equal(filePickerMatch(model, finding, target.clientField, 'track-audio', other), null);
  assert.equal(filePickerMatch(model, { ...finding, url: 'https://files.example/old.mp3' }, target.clientField, 'track-audio', item), null);
  const remaining = { ...other, key: 1 };
  assert.equal(filePickerMatch({ items: [remaining] }, finding, target.clientField, 'track-audio', remaining), null);
  assert.equal(missingFileFinding([finding], finding.field, null, item.enclosure.url), finding);
});

test('Review opens the transcript of an episode with no GUID', () => {
  const field = 'items/1/transcripts/0/url';
  const model = { items: [{ key: 0, _cid: 10 }, { key: 1, _cid: 11 }] };
  const [{ target, button }] = badFieldRows([{ field }], podcast, model);
  assert.equal(button, 'Open the Episode');
  assert.deepEqual(target, { name: 'feed', id: 1, page: 'track', track: 'cid-11', tab: 'lyrics' });
  const [deferred] = badFieldRows([{ field }], podcast);
  assert.deepEqual(itemFieldTarget(model, deferred.target.itemField, deferred.target.itemGuid),
    { page: 'track', track: 'cid-11', path: 'transcripts/0/url' });
});

test('Choose a File opens the lyrics picker for the missing transcript of a live show', () => {
  const url = 'https://files.example/live.vtt';
  const item = { guid: 'show', image: 'https://files.example/poster.png', transcripts: [{ key: 0, _cid: 12, url }] };
  const model = { live_items: [{ key: 0, _cid: 11, item }] };
  const finding = { kind: 'missing_file', field: 'live_items/0/item/transcripts/0/url', place: 'lyrics', entry: 'show', url };
  const target = findingTarget(model, finding, 'choose-file');
  assert.deepEqual(target, { page: 'live', track: 'show', clientField: 'live_items/11/item/transcripts/12/url' });
  const path = ['live_items', '0', 'item', 'transcripts', '0', 'url'];
  assert.deepEqual(filePickerMatch(model, finding, target.clientField, 'live-image', item), { direct: false, path });
  assert.deepEqual(filePickerPath(model, finding, target.clientField), path);
  assert.equal(fieldKind(finding.place), 'lyrics');
  assert.equal(filePickerMatch(model, finding, target.clientField, 'live-image', { ...item }), null);
  assert.equal(filePickerMatch(model, { ...finding, url: 'https://files.example/new.vtt' }, target.clientField, 'live-image', item), null);
});

test('Episode order uses the edited date and keeps an unreadable source date', () => {
  const early = { _cid: 1, pub_date: 'Fri, 30 Oct 2026 20:00:00 +0000', pub_date_time: '2026-10-30T20:00:00Z' };
  const later = { _cid: 2, pub_date: 'Sat, 31 Oct 2026 20:00:00 +0000', pub_date_time: '2026-10-31T20:00:00Z' };
  const unread = { _cid: 3, pub_date: 'date from the feed', pub_date_time: null };
  const order = (item) => podcastEpisodes({ items: [item, later, unread] });
  assert.deepEqual(order(early).map((row) => row.cid), [2, 1, 3]);
  assert.deepEqual(order(withItemDate(early, '2026-11-01T20:00:00Z')).map((row) => row.cid), [1, 2, 3]);
  assert.equal(order(withItemDate(early, null)).find((row) => row.cid === 1).date, null);
  assert.equal(order(early).at(-1).date, unread.pub_date);
});

test('Clear sends null for both publication date fields', () => {
  const unreadable = { pub_date: 'Date from the feed', pub_date_time: null };
  const readable = { pub_date: 'Fri, 30 Oct 2026 20:00:00 +0000', pub_date_time: '2026-10-30T20:00:00Z' };
  for (const item of [unreadable, readable]) {
    assert.deepEqual(withItemDate(item, null), { pub_date: null, pub_date_time: null });
  }
});

test('A save keeps a later date edit or Undo', () => {
  const source = shownSource('draft.js').split('export function copyServerFields(')[1].split('// ---- The draft')[0];
  const copy = new Function('savedExplicit', `return function copyServerFields(${source}`)(() => ({}));
  const item = (time) => ({ _cid: 1, pub_date_time: time, pub_date: null });
  const earlier = '2026-10-30T20:00:00Z';
  const later = '2026-11-01T20:00:00Z';
  const sent = { items: [item(earlier)] };
  const saved = { items: [{ ...item(earlier), pub_date: 'Fri, 30 Oct 2026 20:00:00 +0000' }] };
  const found = new Map([[1, 0]]);
  assert.equal(copy(sent, saved, found, sent).items[0].pub_date, saved.items[0].pub_date);
  for (const time of [null, later]) {
    const local = { items: [item(time)] };
    assert.equal(copy(local, saved, found, sent).items[0].pub_date_time, time);
    assert.equal(copy(local, saved, found, sent).items[0].pub_date, null);
  }
  const unreadable = { items: [{ ...item(null), pub_date: 'Unreadable date' }] };
  const cleared = { items: [item(null)] };
  assert.equal(copy(unreadable, cleared, found, cleared).items[0].pub_date, 'Unreadable date');
  assert.equal(copy(cleared, unreadable, found, unreadable).items[0].pub_date, null);
});

test('Undo before the first save restores only dates that the core supplied', () => {
  const source = shownSource('draft.js').split('export function copyServerFields(')[1].split('// ---- The draft')[0];
  const copy = new Function('savedExplicit', 'savedLiveValues', 'savedAlternates', 'withCids',
    `return function copyServerFields(${source}`)(() => ({}), () => [], () => [], (value) => value);
  const date = { pub_date: '01 Jan 2020 00:00:00 +0000', pub_date_time: '2020-01-01T00:00:00Z' };
  const item = { _cid: 1, guid: null, pub_date: null, pub_date_time: null };
  const show = { _cid: 2, item: { ...item, _cid: undefined } };
  const step = { items: [item], live_items: [show] };
  const saved = {
    items: [{ ...item, ...date, guid: 'episode' }],
    live_items: [{ ...show, item: { ...show.item, ...date, guid: 'show' } }],
  };
  const found = new Map([[1, 0], [2, 0]]);
  for (const userSetDate of [true, false]) {
    const sent = userSetDate ? {
      items: [withItemDate(item, date.pub_date_time)],
      live_items: [{ ...show, item: withItemDate(show.item, date.pub_date_time) }],
    } : step;
    const generatedDates = new Map();
    const server = copy(sent, saved, found, sent, generatedDates);
    const restored = restoreGuids(step, server, generatedDates);
    for (const [entry, guid] of [[restored.items[0], 'episode'], [restored.live_items[0].item, 'show']]) {
      assert.equal(entry.guid, guid);
      assert.equal(entry.pub_date, userSetDate ? null : date.pub_date);
      assert.equal(entry.pub_date_time, userSetDate ? null : date.pub_date_time);
    }
  }
});

test('Review headings give only a track its file position', () => {
  assert.equal(groupLabel({ kind: 'episode', position: 7 }), 'Episode');
  assert.equal(groupLabel({ kind: 'episode', position: 7, name: 'Harbor' }), 'Episode · Harbor');
  assert.equal(groupLabel({ kind: 'track', position: 7 }), 'Track 7');
});

test('Review uses episode words and keeps release words', () => {
  const changes = ['season.name', 'transcripts.0.url'].map((path) => ({ op: 'changed', path, old: 'A', new: 'B' }));
  const [episode, track] = fieldRows(['episode', 'track'].map((kind) => ({ kind, position: 1, changes })));
  assert.equal(episode.label, 'Episode');
  assert.deepEqual(episode.rows.map((row) => row.label), ['Season · Name', 'Transcript · Address']);
  assert.equal(track.label, 'Track 1');
  assert.deepEqual(track.rows.map((row) => row.label), ['Disc · Name', 'Transcripts · Address']);
  assert.equal(mergeRows({ kept: [{ id: 'item', mine: {}, track: 'Harbor' }] }, [], {}, 'episode').kept[0].label,
    'Harbor · Whole episode');
});

test('Only a new item says that Studio gives it a GUID', () => {
  assert.equal(itemGuidText({ key: 0, guid: null }), 'Not set');
  assert.equal(itemGuidText({ guid: null }), 'Studio gives one when it saves');
  assert.equal(itemGuidText({ guid: 'saved' }), 'saved');
});

test('Time split texts give the total for song payments, other splits and a mixture', () => {
  const song = { remote_items: [{}] };
  const other = { remote_items: [], recipients: [{}] };
  for (const [splits, songs, label] of [
    [[song, song], 2, 'song payments'],
    [[other, other], 0, 'time splits'],
    [[song, other], 1, 'time splits'],
  ]) {
    const blocks = splits.map((split) => ({ time_splits: [split] }));
    const counts = timeSplitCounts(blocks);
    assert.deepEqual(counts, { total: 2, songs });
    assert.equal(CONFIRMS.removeRecipients('episode', counts, 'podcast').text,
      `The episode then uses the recipients of the podcast. Studio also removes 2 ${label}.`);
    assert.equal(paymentBlockTimeSplitHint({ time_splits: splits }),
      `This payment block has 2 ${label}. Studio keeps them with no change.`);
  }
  // Studio removes also the time splits inside a time split.
  assert.deepEqual(timeSplitCounts([{ time_splits: [song, { ...song, nested_time_splits: 10 }] }]), { total: 12, songs: 2 });
  assert.equal(paymentBlockTimeSplitHint({ time_splits: [] }), null);
  assert.equal(paymentBlockTimeSplitHint({ time_splits: [other] }),
    'This payment block has 1 time split. Studio keeps it with no change.');
  assert.match(CONFIRMS.removeRecipients('show', { total: 1, songs: 0 }).text,
    /Studio also removes 1 time split\.$/);
});

test('A finding opens the second of two live shows with one GUID', () => {
  const model = { live_items: [{ key: 0, _cid: 1, item: { guid: 'same' } }, { key: 1, _cid: 2, item: { guid: 'same' } }] };
  const target = (index) => findingTarget(model, { kind: 'bad_time_split', field: `live_items/${index}/item/values`, entry: 'same' }, 'open-track');
  assert.deepEqual(target(0), { page: 'live', track: 'same' });
  assert.deepEqual(target(1), { page: 'live', track: 'cid-2' });
});

test('A time split finding opens the payments of its item', () => {
  const model = {
    items: [{ key: 1, _cid: 11 }],
    live_items: [{ key: 2, item: { guid: 'live' } }],
  };
  for (const [field, entry, button, target] of [
    ['items/1/values', null, 'Open the Episode', { page: 'track', track: 'cid-11', tab: 'payments' }],
    ['live_items/2/item/values', 'live', 'Open the Show', { page: 'live', track: 'live' }],
  ]) {
    const [row] = checkRows({ findings: [{
      kind: 'bad_time_split', level: 'notice', repair: 'open_the_track', field, entry,
    }] }, { kind: 'episode' });
    assert.equal(row.button, button);
    assert.equal(row.body, null);
    assert.deepEqual(findingTarget(model, row.finding, row.action), target);
  }
});


test('A new episode goes at the newest end of the source sequence', () => {
  const old = { pub_date_time: '2026-10-30T20:00:00Z' };
  const recent = { pub_date_time: '2026-10-31T20:00:00Z' };
  const unread = { pub_date: 'Date from the feed' };
  assert.equal(episodeInsertPosition([unread, recent, old, unread]), 0);
  assert.equal(episodeInsertPosition([unread, old, recent, unread]), 4);
  assert.equal(episodeInsertPosition([unread, recent]), 0);
  assert.equal(episodeInsertPosition([{ pub_date: '12.5', pub_date_time: null }, recent]), 0);
  assert.equal(episodeInsertPosition([old, old]), 2);
});

test('An episode import keeps the order of file selection', async () => {
  const { importRows } = await import('../ui/upload.js');
  const row = (track_number) => ({ state: 'ready', facts: { kind: 'audio', track_number } });
  const files = [row(9), row(2), row(null)];
  assert.deepEqual(importRows(files, 'episode'), files);
  assert.deepEqual(importRows(files, 'track'), [files[1], files[0], files[2]]);
});

test('Review shows the podcast directory names for category values', () => {
  const choices = {
    categories: [{
      category: ['Sports', 'Sports'],
      subcategories: [['Soccer', 'Football (Soccer)'], ['Football', 'American Football']],
    }],
    show_types: [['serial', 'Serial']],
  };
  const category = { text: 'Sports', subcategory: { text: 'Soccer' } };
  const [group] = fieldRows([{ kind: 'list', name: 'categories', changes: [
    { op: 'added', path: '', entry: 'Sports', new: category },
  ] }], null, choices);
  assert.equal(group.rows[0].text, 'Added: Football (Soccer)');
  const merged = mergeRows({ kept: [
    { id: 'categories', key: 'categories', mine: [category], hosted: [] },
    { id: 'itunes_type', key: 'itunes_type', mine: 'serial', hosted: null },
  ] }, [], {}, 'episode', choices);
  assert.equal(merged.kept[0].mine, 'Sports · Football (Soccer)');
  assert.equal(merged.kept[1].mine, 'Serial');
  assert.equal(category.subcategory.text, 'Soccer');
});

test('Menus, Review, and merge distinguish a feed value from an equal shown name', () => {
  const show_types = [['serial', 'Serial']];
  const subcategories = [['Football', 'American Football']];
  const choices = { show_types, categories: [{ category: ['Sports', 'Sports'], subcategories }] };
  assert.equal(podcastChoiceLabel(show_types, 'serial'), 'Serial');
  assert.equal(podcastChoiceLabel(show_types, 'Serial'), 'Serial (from the feed)');
  assert.equal(podcastChoiceLabel(subcategories, 'American Football'), 'American Football (from the feed)');
  assert.equal(podcastChoiceLabel(subcategories, 'Other'), 'Other');
  const [group] = fieldRows([{ kind: 'list', name: 'categories', changes: [
    { op: 'changed', path: 'subcategory.text', entry: 'Sports', old: 'American Football', new: 'Football' },
  ] }], null, choices);
  assert.match(group.rows.map((row) => row.text).join(' '), /American Football \(from the feed\)/);
  const merged = mergeRows({ kept: [
    { id: 'categories', key: 'categories', mine: [{ text: 'Sports', subcategory: { text: 'American Football' } }], hosted: [] },
    { id: 'itunes_type', key: 'itunes_type', mine: 'Serial', hosted: 'serial' },
  ] }, [], {}, 'episode', choices);
  assert.equal(merged.kept[0].mine, 'Sports · American Football (from the feed)');
  assert.equal(merged.kept[1].mine, 'Serial (from the feed)');
  assert.equal(merged.kept[1].hosted, 'Serial');
});

test('The saved categories keep later edits, new entries, and the local sequence', () => {
  const source = shownSource('draft.js').split('export function copyServerFields(')[1].split('// ---- The draft')[0];
  const copy = new Function('savedExplicit', `return function copyServerFields(${source}`)(() => ({}));
  const first = { _cid: 1, text: 'Music', subcategory: { text: 'Books' } };
  const second = { _cid: 2, text: 'Sports', subcategory: { text: 'Design' } };
  const sent = { items: [], categories: [first, second] };
  const saved = { ...sent, categories: sent.categories.map((entry) => ({ ...entry, subcategory: null })) };
  const edited = { ...second, subcategory: { text: 'Football' } };
  const added = { _cid: 3, text: 'News', subcategory: null };
  const local = { ...sent, categories: [edited, first, added] };
  assert.deepEqual(copy(local, saved, new Map([[1, 0], [2, 1]]), sent).categories,
    [edited, { ...first, subcategory: null }, added]);
});
