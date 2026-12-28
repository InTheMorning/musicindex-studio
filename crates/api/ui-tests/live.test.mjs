// The live item models (ADR 0303, ADR 0042).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import {
  liveKey, isLiveItem, statusLabel, nextAction, showToRepeat, showSummary,
  grantActive, grantWriteText, grantHistory,
  hostUsesSigner, grantBoxState,
  OTHER_TYPE, typeIsSelected, typeMenuState, filledType, checkLine, checkTypeWarning, hasBadAddress, problemGroup, viewAfterLiveGone, withoutLive, liveValueView, savedAlternates, savedLiveValues,
} from '../ui/live.js';
import { shownSource } from './shown.mjs';

const link = { href: 'https://example.com/show', label: 'Watch' };
const live = {
  _cid: 4, status: 'pending', start: '2026-11-01T10:00:00Z', end: null,
  item: { guid: 'g-1', title: 'Show' }, live_values: [], content_links: [link],
};

test('withoutLive removes only the show of the key (ADR 0303 item 38)', () => {
  const other = { ...live, _cid: 5, item: { guid: 'g-2', title: 'Other' } };
  const model = { live_items: [live, other], title: 'Feed' };
  assert.deepEqual(withoutLive(model, 'g-1'), { ...model, live_items: [other] },
    'ADR 0303 item 38: remove the selected live show and keep each other show. Fix withoutLive in crates/api/ui/live.js.');
  assert.deepEqual(withoutLive(model, 'missing'), model,
    'ADR 0303 item 38: keep all live shows when the key does not match. Fix withoutLive in crates/api/ui/live.js.');
});

test('the key of a live item is its GUID, or its client ID with no GUID', () => {
  assert.equal(liveKey(live), 'g-1');
  assert.equal(liveKey({ ...live, item: { title: 'x' } }), 'cid-4');
  assert.equal(isLiveItem(live, 'cid-4'), true);
  assert.equal(isLiveItem(live, 'g-1'), true);
  assert.equal(isLiveItem(live, 'g-2'), false);
});

test('the status labels', () => {
  assert.equal(statusLabel('pending'), 'Planned');
  assert.equal(statusLabel('live'), 'Live now');
  assert.equal(statusLabel('ended'), 'Ended');
});

test('the sheet of the next show copies the show of its button (ADR 0380 item 56)', () => {
  const ended = { status: 'ended', item: { guid: 'g-1', title: 'December' } };
  const model = { live_items: [ended] };
  assert.equal(showToRepeat({ nextAfter: 'g-1' }, model), ended);
  assert.equal(showToRepeat({ nextAfter: 'gone' }, model), null);
  assert.equal(showToRepeat('live', model), null);
  assert.equal(showToRepeat(false, model), null);
});

test('the next action follows the status', () => {
  assert.deepEqual(nextAction('pending'), { label: 'Go Live', status: 'live' });
  assert.deepEqual(nextAction('live'), { label: 'End the Show', status: 'ended' });
  assert.equal(nextAction('ended'), null);
  assert.equal(nextAction('soon'), null);
});

test('the summary line gives the status and the start time', () => {
  assert.equal(showSummary(live, '10/26/2026, 8:00 PM'), 'Planned · starts 10/26/2026, 8:00 PM');
  assert.equal(showSummary({ ...live, status: 'live' }, ''), 'Live now');
});

test('a live show has no recording (ADR 0308 items 1 and 3)', async () => {
  const editor = shownSource('editor.js');
  const start = editor.indexOf('function LivePage(');
  const page = editor.slice(start, editor.indexOf('\nfunction ', start));
  assert.ok(!page.includes('<h2>Recording</h2>') && !page.includes("'recording'"),
    'ADR 0308 item 1: a live show has no recording. Remove the section "Recording" and its file pick from LivePage in editor.js.');
  assert.ok(page.includes('    <section class="page-section"><h2>Stream</h2>'),
    'ADR 0308 item 3: the page of a show has the Stream section for each status. Remove the condition of the Stream section in LivePage.');
});

const stamp = (s) => `t${s}`;

test('a feed grant stays active without a time limit or a live item', () => {
  assert.equal(grantActive({ ended_at: null }), true);
  assert.equal(grantActive({ ended_at: 0 }), false);
  assert.equal(grantActive({ ended_at: 7 }), false);
  assert.equal(grantActive({ legacy: true, ended_at: null }), false);
  assert.equal(grantActive(null), false);
});

test('the text of a granted write names the app, the change and the time', () => {
  const write = (change) => ({ app_name: 'Show tool', change, written_at: 9 });
  assert.equal(grantWriteText(write('go_live'), stamp), 'Show tool · Live show not recorded · Went live · t9');
  assert.equal(grantWriteText(write('end'), stamp), 'Show tool · Live show not recorded · Ended the show · t9');
  assert.equal(grantWriteText(write('set_live_value'), stamp), 'Show tool · Live show not recorded · Set the live value · t9');
  assert.equal(grantWriteText(write('remove_live_value'), stamp), 'Show tool · Live show not recorded · Removed the live value · t9');
});

test('a refused write gives its cause (ADR 0110 item 43, screen 11)', () => {
  const refused = (change, cause) => ({ app_name: 'Live Publisher', change, written_at: 9, cause });
  assert.equal(grantWriteText(refused('go_live', 'draft_with_changes'), stamp),
    'Live Publisher · Live show not recorded · Not started: the feed had a draft with changes · t9');
  assert.equal(grantWriteText(refused('end', 'grant_ended'), stamp),
    'Live Publisher · Live show not recorded · Not ended: the grant had ended · t9');
  assert.equal(grantWriteText(refused('set_live_value', 'live_value_invalid'), stamp),
    'Live Publisher · Live show not recorded · Live value not set: Studio refused the live value · t9');
  assert.equal(grantWriteText(refused('remove_live_value', 'vault_not_open'), stamp),
    'Live Publisher · Live show not recorded · Live value not removed: the grant vault did not open · t9');
  assert.equal(grantWriteText({ ...refused('go_live', null) }, stamp), 'Live Publisher · Live show not recorded · Went live · t9');
});

test('grant history names the expired temporary area', () => {
  const write = { app_name: 'Show tool', change: 'go_live', written_at: 9, cause: 'temporary_expired' };
  assert.equal(grantWriteText(write, stamp),
    'Show tool · Live show not recorded · Not started: the temporary area expired · t9');
});

test('the grant box is disabled for a host with My signer, with the reason', () => {
  const state = grantBoxState(true);
  assert.equal(state.disabled, true);
  assert.equal(
    state.note,
    'Connected apps cannot write to a file host with My signer, because no person is present to sign.',
  );
  assert.deepEqual(grantBoxState(false), { disabled: false, note: null });
});

test('an nsite or Blossom host uses My signer unless its key is in the vault', () => {
  const row = (kind, config) => ({ id: 1, kind, config: JSON.stringify(config) });
  assert.equal(hostUsesSigner(row('nsite', { signing: 'signer' })), true);
  assert.equal(hostUsesSigner(row('blossom', { signing: 'signer' })), true);
  assert.equal(hostUsesSigner(row('nsite', { signing: 'vault' })), false);
  assert.equal(hostUsesSigner(row('sftp', { signing: 'signer' })), false);
  assert.equal(hostUsesSigner(row('s3', {})), false);
  assert.equal(hostUsesSigner({ kind: 'nsite', config: 'not json' }), false);
  assert.equal(hostUsesSigner(undefined), false);
});

// ---- The stream type and the stream check (ADR 0162) ----

const MENU = [
  { label: 'HLS', media_type: 'application/x-mpegURL' },
  { label: 'MP3', media_type: 'audio/mpeg' },
  { label: 'DASH', media_type: 'application/dash+xml' },
];

test('a type that is not blank at page load counts as selected', () => {
  assert.equal(typeIsSelected('audio/mpeg'), true);
  assert.equal(typeIsSelected(''), false);
  assert.equal(typeIsSelected('  '), false);
  assert.equal(typeIsSelected(null), false);
});

test('the page fills the type until the user selects one', () => {
  // Not selected: the suggestion of each new address replaces the type.
  let type = null;
  type = filledType(type, false, 'application/x-mpegURL');
  assert.equal(type, 'application/x-mpegURL');
  type = filledType(type, false, 'audio/mpeg');
  assert.equal(type, 'audio/mpeg');
  // An address with no known extension gives no suggestion: the type stays.
  assert.equal(filledType(type, false, null), 'audio/mpeg');
  // The type that a check gives fills too.
  assert.equal(filledType(type, false, 'audio/aac'), 'audio/aac');
  // Selected: nothing replaces the type.
  assert.equal(filledType('audio/ogg', true, 'application/x-mpegURL'), 'audio/ogg');
});

test('an empty type is not a selection, also after an earlier selection (ADR 0162 item 5)', () => {
  assert.equal(filledType(null, true, 'audio/mpeg'), 'audio/mpeg');
  assert.equal(filledType('', true, 'audio/mpeg'), 'audio/mpeg');
  assert.equal(filledType('  ', true, 'audio/mpeg'), 'audio/mpeg');
  assert.equal(filledType(null, true, null), null);
});

test('the menu shows a menu type, and a type that is not in it shows as Other with its text', () => {
  assert.deepEqual(typeMenuState('audio/mpeg', MENU), { value: 'audio/mpeg', showText: false, text: 'audio/mpeg' });
  assert.equal(typeMenuState('application/x-mpegurl', MENU).value, 'application/x-mpegURL');
  assert.deepEqual(typeMenuState('audio/flac', MENU), { value: OTHER_TYPE, showText: true, text: 'audio/flac' });
  assert.deepEqual(typeMenuState(null, MENU), { value: '', showText: false, text: '' });
  // After the user picks Other, the text field shows, also with no text.
  assert.deepEqual(typeMenuState(null, MENU, true), { value: OTHER_TYPE, showText: true, text: '' });
  assert.equal(typeMenuState('audio/mpeg', MENU, true).value, OTHER_TYPE);
});

test('the result line of a check gives the type and the time, or the cause', () => {
  assert.deepEqual(
    checkLine({ live: true, server_type: 'audio/mpeg', fill_label: 'MP3', cause: null }, '14:05'),
    { warning: false, text: 'Live · MP3 · checked 14:05' },
  );
  assert.deepEqual(
    checkLine({ live: true, server_type: 'audio/x-custom', fill_label: 'audio/x-custom', cause: null }, '14:05'),
    { warning: false, text: 'Live · audio/x-custom · checked 14:05' },
  );
  assert.deepEqual(
    checkLine({ live: false, server_type: null, cause: 'The stream server answered with status 404.' }, '14:05'),
    { warning: true, text: 'The stream server answered with status 404.' },
  );
  assert.equal(checkLine(null, '14:05'), null);
});

test('an address with a leading space is marked from the core bad field list', () => {
  const bad = [{ field: 'live_items/0/item/enclosure/url', value: ' https://music.example/live.m3u8' }];
  assert.equal(hasBadAddress(bad, 'live_items/0/item/enclosure/url'), true);
  assert.equal(hasBadAddress(bad, 'live_items/0/item/enclosure/media_type'), false);
});

test('a stream check warns about a selected type that does not agree (ADR 0162 item 9)', () => {
  const result = {
    live: true, server_type: 'audio/mpeg', fill_type: 'audio/mpeg', fill_label: 'MP3',
    type_warning: 'The stream server sends MP3, but the stream type is HLS.',
  };
  assert.deepEqual(checkTypeWarning(result, true), {
    text: 'The stream server sends MP3, but the stream type is HLS.',
    fillType: 'audio/mpeg', fillLabel: 'MP3',
  });
  assert.equal(checkTypeWarning(result, false), null);
  assert.equal(checkTypeWarning({ ...result, type_warning: null }, true), null);
});

test('each problem shows in the group of its field (ADR 0173)', () => {
  const group = (field) => problemGroup({ field });
  assert.equal(group('start'), 'show');
  assert.equal(group('end'), 'show');
  assert.equal(group('stream'), 'stream');
  assert.equal(group('contentLink'), 'links');
  assert.equal(group('status'), 'status');
  assert.equal(group('later'), 'status', 'A field with no group shows in the Status section.');
});

test('end time warnings show below the end time field (ADR 0304 item 16)', async () => {
  const editor = shownSource('editor.js');
  const endField = '<${DateTimeField} id=${`${id}-end`} label="End time" value=${live.end} onChange=${field(\'end\')} />';
  const fieldIndex = editor.indexOf(endField);
  assert.notEqual(fieldIndex, -1, 'ADR 0304 item 16: keep the end time field in LivePage; fix crates/api/ui/editor.js.');
  assert.match(editor.slice(fieldIndex, fieldIndex + 260), /problemLines\('show', 'end'\)/,
    'ADR 0304 item 16: show each end time warning below that field; fix LivePage in crates/api/ui/editor.js.');
});

test('a live show that the model does not have gives the tab Live Shows', () => {
  const show = { _cid: 4, item: { guid: 'g-1' } };
  const view = { name: 'feed', id: 7, page: 'live', track: 'g-1' };
  assert.equal(viewAfterLiveGone(view, { live_items: [show] }), null);
  assert.equal(viewAfterLiveGone({ ...view, track: 'cid-4' }, { live_items: [show] }), null);
  // After a discard of the draft that added the show.
  assert.deepEqual(viewAfterLiveGone(view, { live_items: [] }), { name: 'feed', id: 7, page: 'lives' });
  assert.deepEqual(viewAfterLiveGone(view, {}), { name: 'feed', id: 7, page: 'lives' });
  // No model: the draft loads, and the view stays.
  assert.equal(viewAfterLiveGone(view, null), null);
  assert.equal(viewAfterLiveGone({ ...view, page: 'lives' }, { live_items: [] }), null);
});

test('live value fields and other protocol rows use the core warning (ADR 0323)', () => {
  const warning = 'Podcasting 2.0 apps use only the Socket.IO address. Add it too.';
  const show = { ...live, live_values: [
    { key: 0, protocol: 'musicindex', uri: 'https://example.com/music' },
    { key: 1, protocol: 'sse', uri: 'https://example.com/events' },
    { key: 2, protocol: 'musicindex', uri: 'https://example.com/duplicate' },
  ] };
  const problems = [
    { guid: 'another-show', field: 'socket.io', text: 'Other' },
    { guid: live.item.guid, field: 'socket.io', text: warning },
  ];
  const view = liveValueView(show, problems);
  assert.deepEqual(view.fields, [
    { protocol: 'socket.io', label: 'Socket.IO address', uri: '', warning },
    { protocol: 'musicindex', label: 'Music Index address', uri: 'https://example.com/music', warning: null },
  ]);
  assert.deepEqual(view.rows, [show.live_values[1]]);
  assert.equal(liveValueView(show).fields[0].warning, null);
  assert.equal(problemGroup(problems[1]), 'live-value');
  assert.equal(problemGroup({ field: 'musicindex' }), 'live-value');
  assert.deepEqual(liveValueView(live).rows, []);
});

test('a saved live value sequence keeps server keys and client IDs (ADR 0323)', () => {
  const local = [
    { key: 0, _cid: 10, uri: 'music', protocol: 'musicindex' },
    { key: 1, _cid: 11, uri: 'socket', protocol: 'socket.io' },
    { key: 2, _cid: 12, uri: 'socket', protocol: 'socket.io' },
  ];
  const saved = [local[1], local[2], local[0]].map((value, key) => ({ ...value, key, _cid: 100 + key }));
  assert.deepEqual(savedLiveValues(local, saved).map(({ key, _cid }) => [key, _cid]),
    [[0, 11], [1, 12], [2, 10]]);
  const changed = [{ ...local[0], uri: 'new' }, ...local.slice(1)];
  assert.equal(savedLiveValues(changed, saved, local), changed);
});

test('the next save does not send an earlier stream address back (ADR 0380 items 51 to 53)', () => {
  const entry = (uri, key, _cid) => ({ key, _cid, type: 'audio/mpeg', sources: [{ key: 0, _cid: _cid + 1, uri }] });
  const item = (url, ...alternate_enclosures) => ({ enclosure: { url }, alternate_enclosures });
  const fix = 'ADR 0380 items 51 to 53. Fix savedAlternates in crates/api/ui/live.js.';
  const sent = item('new', entry('old', 0, 10));

  // The core moved the address. The entry keeps its client IDs, so that Undo finds its source.
  const moved = [entry('new', 0, 20)];
  assert.deepEqual(savedAlternates(item('new', entry('old', 0, 10)), moved, sent), [entry('new', 0, 10)], fix);
  assert.deepEqual(savedAlternates(item('newer', entry('old', 0, 10)), moved, sent), [entry('new', 0, 10)], fix);

  // The core added an entry at the start. The old entry gets its new key.
  const other = item('new', entry('other', 0, 10));
  const added = [entry('new', 0, 20), entry('other', 1, 30)];
  assert.deepEqual(savedAlternates(other, added, other), [entry('new', 0, 20), entry('other', 1, 10)], fix);
  assert.deepEqual(savedAlternates(item(null), [entry('new', 0, 20)], item('new')), [],
    `An Undo during the save does not keep the added address. ${fix}`);
  assert.deepEqual(savedAlternates(item(null, entry('other', 0, 10)), added, other), [entry('other', 1, 10)], fix);

  const same = item('new', entry('new', 0, 10));
  assert.equal(savedAlternates(same, moved, same), same.alternate_enclosures);
  const changed = item('new', entry('third', 0, 10));
  assert.equal(savedAlternates(changed, moved, sent), changed.alternate_enclosures);
});

test('grant history names the live item and the new feed grant operations', () => {
  const write = { app_name: 'HitIt', item_guid: 'g-1', written_at: 9 };
  const text = (change, cause = null) => grantWriteText({ ...write, change, cause }, stamp, [live]);
  assert.equal(text('create'), 'HitIt · Show · Made the show · t9');
  assert.equal(text('change'), 'HitIt · Show · Changed the show · t9');
  assert.equal(text('delete'), 'HitIt · Show · Deleted the show · t9');
  assert.equal(text('delete', 'grant_ended'), 'HitIt · Show · Show not deleted: the grant had ended · t9');
  assert.match(grantWriteText({ ...write, change: 'delete' }, stamp), /HitIt · g-1 · Deleted/);
});

test('grant history keeps ended and legacy records with their live item names', () => {
  const record = { app_name: 'HitIt', change: 'go_live', written_at: 5, item_guid: null };
  const legacy = { legacy: true, item_guid: 'g-1', ended_at: 8, writes: [record] };
  const ended = { ended_at: 9, writes: [{ ...record, item_guid: 'g-1', change: 'end', written_at: 7 }] };
  assert.deepEqual(grantHistory([legacy, ended], [live], stamp), [
    'HitIt · Show · Ended the show · t7', 'HitIt · Show · Went live · t5',
  ]);
  assert.deepEqual(grantHistory([], [], stamp), []);
});
