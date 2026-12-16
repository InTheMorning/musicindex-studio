import { test } from 'node:test';
import assert from 'node:assert/strict';
import { hostCardModel, hostFileGroups, layoutOptions, foundListPlace } from '../ui/hostcard.js';
import { hostPickerGroups } from '../ui/hostpicker.js';

const connector = (kind, config = {}, more = {}) => ({ id: 1, name: 'Files', kind, config: JSON.stringify(config), ...more });

test('the host card gives its primary button from its condition', () => {
  for (const [host, primary] of [
    [connector('temporary'), 'Move All Releases…'],
    [connector('local'), 'Check the Upload'],
    [connector('manual', { keeps_names: true }), 'Check the Upload'],
    [connector('s3'), 'Check the Connection'],
    [connector('sftp'), 'Check the Connection'],
    [connector('nsite'), 'Check the Connection'],
    [connector('manual', {}, { upload_feed_id: 3 }), 'Upload It Yourself…'],
    [connector('manual', { keeps_names: true }, { upload_feed_id: 3 }), 'Upload It Yourself…'],
  ]) assert.equal(hostCardModel(host).primary[1], primary);
});

test('the host menu has the fixed sequence and only applicable items', () => {
  const host = connector('manual', { root: '/files', keeps_names: true }, { upload_feed_id: 3 });
  assert.deepEqual(hostCardModel(host, { desktop: true, canMove: true }).items.map((item) => item.id || 'separator'),
    ['edit', 'files', 'folder', 'find', 'move', 'separator', 'remove']);
  assert.deepEqual(hostCardModel(host, { server: true, canMove: true }).items.map((item) => item.id || 'separator'),
    ['edit', 'files', 'zip', 'find', 'move', 'separator', 'remove']);
  const renames = hostCardModel(connector('manual', {}, { upload_feed_id: 3 }), { server: true });
  assert(!renames.items.some((item) => item.id === 'find'));
  assert(!renames.items.some((item) => item.id === 'folder'));
});

test('the card and the picker use one type name', () => {
  for (const kind of ['local', 'manual']) {
    assert.equal(hostPickerGroups('hosts', [connector(kind)])[0].rows[0].typeName, 'Upload it yourself');
  }
});

test('the file sheet keeps folder groups after each filter', () => {
  const groups = { album: [
    { path: 'song.mp3', used_by: ['Album'], on_site: 'Match' },
    { path: 'cover.jpg', used_by: ['Album'], on_site: 'Not at its address yet' },
  ], '': [{ path: 'notes.txt', used_by: [], on_site: 'Not checked' }] };
  assert.equal(hostFileGroups(groups, 'all').length, 2);
  assert.equal(hostFileGroups(groups, 'unused')[0][1][0].path, 'notes.txt');
  assert.equal(hostFileGroups(groups, 'different')[0][1][0].path, 'cover.jpg');
});

test('the layout menu shows the found pattern before the fixed layouts', () => {
  const options = layoutOptions({ found_layout: { kind: 'found', media: 'Songs/{release}', feed_inside: true } });
  assert.match(options[0][1], /Songs\/\{release\}.*inside/);
  assert.deepEqual(options.map(([id]) => id), ['found', 'artist_release', 'release', 'flat']);
});

test('a missing host key gives its warning and the key action', async () => {
  const { errorStep, retryHelps } = await import('../ui/errors.js');
  for (const kind of ['s3', 'sftp', 'blossom', 'nsite']) {
    const model = hostCardModel(connector(kind, {}, { key_missing: true }));
    assert.equal(model.warning, 'Studio does not have the key of this host.');
    assert.deepEqual(model.primary, ['enter-key', 'Enter the Key']);
    assert.equal(hostCardModel(connector(kind)).warning, null);
  }
  assert.equal(errorStep({ code: 'host_key_missing' }), 'Open File hosts, then select Enter the Key on this file host.');
  assert.equal(retryHelps({ status: 409, code: 'host_key_missing' }), false);
});

test('the found list belongs to the new card and never to the page top', () => {
  assert.deepEqual(foundListPlace({ connector: { id: 7 } }), { cardId: 7, top: false });
  assert.deepEqual(foundListPlace(null), { cardId: null, top: false });
});
