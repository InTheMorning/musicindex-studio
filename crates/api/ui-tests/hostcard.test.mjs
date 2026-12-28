import { test } from 'node:test';
import assert from 'node:assert/strict';
import { hostCardModel, hostLinkNotice, hostTestModel, hostFileGroups, layoutOptions, foundListPlace, hostFileUploadErrorTitle, refreshHostFileChanges } from '../ui/hostcard.js';
import { hostPickerGroups } from '../ui/hostpicker.js';
import { noticeParts } from '../ui/errors.js';
import { clearHistories, makeHistory } from '../ui/undohistory.js';

const connector = (kind, config = {}, more = {}) => ({ id: 1, name: 'Files', kind, config: JSON.stringify(config), ...more });

test('replacement errors show the host file name and the instruction to repeat the replacement', () => {
  const text = 'The file host can have the new file. Replace the file again with the same file to complete the change.';
  const title = hostFileUploadErrorTitle('Song.mp3', true);
  assert.equal(title, 'Studio could not complete the replacement of Song.mp3');
  assert.equal(noticeParts({ code: 'replacement_incomplete', message: text, text }, title).step, text);
  assert.equal(hostFileUploadErrorTitle('Song.mp3', false), 'Studio could not upload Song.mp3.');
});

test('a host file change clears undo and redo for every changed draft', async () => {
  const makeSteps = () => {
    const history = makeHistory();
    history.record({ length: 5 }, null, 1);
    history.record({ length: 5 }, null, 2);
    history.undo({ length: 5 });
    return history;
  };
  const histories = new Map([1, 2, 3].map((id) => [id, makeSteps()]));
  const calls = [];
  await refreshHostFileChanges({ feeds: [{ id: 1 }, { id: 2 }] }, 1, {
    clearHistories: (ids) => clearHistories(histories, ids),
    reloadCollection: () => calls.push('collection'),
    reloadDraft: () => calls.push('draft'),
  });
  assert.deepEqual(calls, ['collection', 'draft']);
  for (const id of [1, 2]) {
    assert.equal(histories.get(id).undo({ length: 12 }), null);
    assert.equal(histories.get(id).redo({ length: 12 }), null);
  }
  assert.equal(histories.get(3).canUndo, true);
  assert.equal(histories.get(3).canRedo, true);
});

test('the file host notice counts releases and pages', () => {
  const release = { id: 1, medium: 'music' };
  const second = { id: 2, medium: 'music' };
  const page = { id: 3, medium: 'publisher' };
  assert.equal(hostLinkNotice('Files', []), null);
  for (const [feeds, words] of [
    [[release], '1 release'],
    [[release, second], '2 releases'],
    [[page], '1 page'],
    [[release, second, page], '2 releases and 1 page'],
    [[{ id: 4, medium: 'Music' }, { id: 5, medium: 'musicL' }], '1 release and 1 playlist'],
  ]) {
    assert.equal(hostLinkNotice('Files', feeds), `Studio can now write ${words} through “Files”.`);
  }
});

test('the host card gives its primary button from its condition', () => {
  for (const [host, primary] of [
    [connector('temporary'), 'Move All Releases…'],
    [connector('temporary', { base_url: 'https://example.com/music' }), 'Check the Upload'],
    [connector('local'), 'Check the Upload'],
    [connector('manual', { keeps_names: true }), 'Check the Upload'],
    [connector('s3'), 'Check the Connection'],
    [connector('sftp'), 'Check the Connection'],
    [connector('nsite'), 'Check the Connection'],
    [connector('manual', {}, { upload_feed_id: 3 }), 'Upload It Yourself…'],
    [connector('manual', { keeps_names: true }, { upload_feed_id: 3 }), 'Upload It Yourself…'],
  ]) assert.equal(hostCardModel(host).primary[1], primary);
});

test('the temporary area asks for its final address when the address is empty', () => {
  assert.equal(hostCardModel(connector('temporary')).uploadAddressHint,
    'Add the final public address to get your files for an upload.');
  const card = hostCardModel(connector('temporary', { base_url: 'https://example.com/music' }));
  assert.equal(card.addressLabel, 'Final public address');
  assert.equal(card.addressFact, 'Final public address');
  assert.equal(card.uploadAddressHint, null);
  assert.equal(card.finalAddressHint, 'A feed works only at the address in it. Give the address where your files will be at the end. Studio writes no file to that address. You upload the files.');
});

test('only the temporary area with a final address offers Keep This File Host', () => {
  const base_url = 'https://example.com/music';
  const area = connector('temporary', { base_url });
  assert.deepEqual(hostCardModel(area).items.slice(0, 2), [
    { id: 'edit', label: 'Edit' },
    { id: 'keep', label: 'Keep This File Host' },
  ]);
  const kept = connector('temporary', { base_url, kept: true });
  for (const host of [connector('temporary'), kept, connector('manual', { base_url })]) {
    assert(!hostCardModel(host).items.some(({ id }) => id === 'keep'));
  }
  const card = hostCardModel(kept);
  assert.equal(card.kept, true);
  assert.equal(card.typeName, 'Upload it yourself');
  assert.equal(card.addressLabel, 'Public address of the folder');
  assert.equal(card.addressFact, 'Public address');
  assert.equal(card.finalAddressHint, null);
  assert.equal(card.uploadAddressHint, null);
  assert.deepEqual(card.primary, ['check-upload', 'Check the Upload']);
  const groups = hostPickerGroups('start', [kept], [{ type: 'temporary' }]);
  assert.equal(groups.length, 1);
  assert.equal(groups[0].rows[0].line, `Upload it yourself · ${base_url}`);
});

test('the host menu has the fixed sequence and only applicable items', () => {
  const host = connector('manual', { root: '/files', keeps_names: true }, { upload_feed_id: 3 });
  assert.deepEqual(hostCardModel(host, { desktop: true, canMove: true }).items.map((item) => item.id || 'separator'),
    ['edit', 'files', 'backup', 'connection', 'folder', 'find', 'move', 'separator', 'remove']);
  assert.deepEqual(hostCardModel(host, { canMove: true }).items.map((item) => item.id || 'separator'),
    ['edit', 'files', 'backup', 'connection', 'find', 'move', 'separator', 'remove']);
  const renames = hostCardModel(connector('manual', {}, { upload_feed_id: 3 }));
  assert(!renames.items.some((item) => item.id === 'find'));
  assert(!renames.items.some((item) => item.id === 'folder'));
});

test('each eligible file host offers a full backup after its Files item', () => {
  const hosts = ['local', 's3', 'sftp', 'blossom', 'nsite', 'temporary'].map((kind) => connector(kind));
  hosts.push(connector('manual', {}, { upload_feed_id: 3 }));
  for (const host of hosts) {
    const { items } = hostCardModel(host);
    const files = items.findIndex((item) => item.id === 'files');
    assert.deepEqual(items[files + 1], { id: 'backup', label: 'Back Up All Files…' });
    assert.equal(items.some((item) => item.label === 'Download as .zip'), false);
  }
  for (const config of [{}, { root: '/files' }]) {
    assert.equal(hostCardModel(connector('manual', config)).items.some((item) => item.id === 'backup'), false);
  }
});

test('the test sheet uses the order and fix controls from the core', () => {
  const rows = [
    { check: 'Connect', level: 'pass', result: 'Connected.' },
    { check: 'Host key', level: 'fail', fix: 'Compare the fingerprint.', control: 'accept_host_key' },
    { check: 'Login', level: 'fail', fix: 'Enter the key.', control: 'enter_key' },
    { check: 'Public address', level: 'fail', fix: 'Make the folder public.', control: 'edit' },
    { check: 'Delete', level: 'warning', fix: 'Give the login permission.' },
  ];
  const test = hostTestModel({ tested_at: 1, fixes: 4, rows }, (date) => date.toISOString().slice(0, 10));
  assert.deepEqual(test.rows.map((row) => [row.check, row.status, row.button]), [
    ['Connect', 'Pass', undefined],
    ['Host key', 'Fail', 'Accept the New Key'],
    ['Login', 'Fail', 'Enter the Key'],
    ['Public address', 'Fail', 'Edit'],
    ['Delete', 'Warning', undefined],
  ]);
  assert.equal(test.rows[3].fix, 'Make the folder public.');
  assert.equal(test.line, 'Tested 1970-01-01: 4 checks need a fix');
});

test('the card line uses the date and the number of fixes of the last test', () => {
  const rows = [{ check: 'Login', level: 'pass' }];
  const card = (fixes) => hostCardModel(connector('s3', {}, {
    last_test: { tested_at: 1770000000, fixes, rows },
  }));
  const date = new Date(1770000000000).toLocaleDateString([], { day: 'numeric', month: 'short', year: 'numeric' });
  assert.equal(card(0).test.line, `Tested ${date}: each check passed`);
  assert.equal(card(1).test.line, `Tested ${date}: 1 check needs a fix`);
  assert.equal(card(2).test.line, `Tested ${date}: 2 checks need a fix`);
  assert.equal(hostCardModel(connector('temporary')).test, null);
});

test('the card and the picker use one type name', () => {
  for (const kind of ['local', 'manual']) {
    assert.equal(hostPickerGroups('hosts', [connector(kind)])[0].rows[0].typeName, 'Upload it yourself');
  }
});

test('the file sheet keeps folder groups after each filter', () => {
  const groups = { album: [
    { path: 'song.mp3', used_by: ['Album'], on_site: 'Match', on_site_state: 'match' },
    { path: 'cover.jpg', used_by: ['Album'], on_site: 'Not at its address yet', on_site_state: 'not_at_address' },
  ], '': [{ path: 'notes.txt', used_by: [], on_site: 'Not checked', on_site_state: 'not_checked' }] };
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

const {
  hostFilesTree, hostFolderFiles, hostFileMenu, hostNamedPath, hostRenamePath,
  hostMovePath, hostFolderPaths, hostFolderLine, hostParentPath,
} = await import('../ui/hostcard.js');
const { CONFIRMS } = await import('../ui/confirms.js');
const groups = {
  '': [{ path: 'notes.txt', used_by: [], on_site: 'Match', on_site_state: 'match' }],
  Album: [
    { path: 'Album/song.mp3', used_by: ['Album'], on_site: 'Match', on_site_state: 'match' },
    { path: 'Album/cover.jpg', used_by: [], on_site: 'Not at its address yet', on_site_state: 'not_at_address' },
  ],
  'Album/Art': [{ path: 'Album/Art/photo.jpg', used_by: [], on_site: 'Match', on_site_state: 'match' }],
};

test('the Files tree includes empty folders and the public root', () => {
  const tree = hostFilesTree(groups, ['New/Empty'], 'https://files.test/music/');
  assert.equal(tree.name, 'https://files.test/music/');
  assert.deepEqual(tree.folders.map((folder) => folder.path), ['Album', 'New']);
  assert.equal(tree.folders[1].folders[0].path, 'New/Empty');
  assert.deepEqual(tree.files, []);
  assert.deepEqual(hostFilesTree(null).folders, []);
});

test('the selected folder keeps Show filters and excludes subfolders', () => {
  assert.deepEqual(hostFolderFiles(groups, 'Album').map((file) => file.path), ['Album/song.mp3', 'Album/cover.jpg']);
  assert.deepEqual(hostFolderFiles(groups, 'Album', 'unused').map((file) => file.path), ['Album/cover.jpg']);
  assert.deepEqual(hostFolderFiles(groups, 'Album', 'different').map((file) => file.path), ['Album/cover.jpg']);
  assert.equal(hostFolderFiles(groups, '', 'all', false).length, 4);
  assert.deepEqual(hostFolderFiles(groups, 'Empty'), []);
});

test('file and folder menus use only API actions', () => {
  const all = { folders: true, rename_and_move: true, add: true, delete: true, replace: true };
  const ids = (items) => items.map((item) => item.id || 'separator');
  assert.deepEqual(ids(hostFileMenu(all)), ['rename', 'move', 'replace', 'download', 'separator', 'delete']);
  assert.deepEqual(ids(hostFileMenu(all, true)), ['rename', 'separator', 'delete']);
  const blossom = { folders: false, rename_and_move: false, add: true, delete: true };
  assert.deepEqual(ids(hostFileMenu(blossom)), ['download', 'separator', 'delete']);
  assert.deepEqual(hostFileMenu(blossom, true), []);
  for (const folder of [false, true]) assert.deepEqual(hostFileMenu({ folders: false, rename_and_move: false, add: false, delete: false }, folder), []);
  assert.deepEqual(hostFileMenu(), []);
});

test('rename and move paths keep their parent and file name', () => {
  assert.equal(hostNamedPath('', 'notes.txt'), 'notes.txt');
  assert.equal(hostNamedPath('Album', 'New'), 'Album/New');
  assert.equal(hostRenamePath('Album/song.mp3', 'new.mp3'), 'Album/new.mp3');
  assert.equal(hostRenamePath('Album', 'New'), 'New');
  assert.equal(hostMovePath('Album/song.mp3', 'Other'), 'Other/song.mp3');
  assert.equal(hostMovePath('Album/song.mp3', ''), 'song.mp3');
  assert.equal(hostMovePath('Album/ song.mp3 ', 'Other'), 'Other/ song.mp3 ');
  assert.equal(hostNamedPath('', ' notes.txt '), ' notes.txt ');
  assert.equal(hostParentPath('Album/Art/photo.jpg'), 'Album/Art');
  assert.equal(hostParentPath('notes.txt'), '');
  for (const name of ['', '  ', 'a/b', 'a\\b', '.', '..']) {
    assert.equal(hostNamedPath('Album', name), null, name);
    assert.equal(hostRenamePath('Album/song.mp3', name), null, name);
  }
});

test('folder deletion lists each descendant and excludes a similar prefix', () => {
  assert.deepEqual(hostFolderPaths(groups, 'Album'), ['Album/song.mp3', 'Album/cover.jpg', 'Album/Art/photo.jpg']);
  assert.deepEqual(hostFolderPaths(groups, 'Al'), []);
  assert.deepEqual(hostFolderPaths(groups, 'Empty'), []);
});

test('the narrow path line has ancestors and immediate subfolders', () => {
  const tree = hostFilesTree(groups, ['Album/Empty'], '/music/');
  assert.deepEqual(hostFolderLine(tree, 'Album'), {
    crumbs: [{ path: '', name: '/music/' }, { path: 'Album', name: 'Album' }],
    folders: [{ path: 'Album/Art', name: 'Art' }, { path: 'Album/Empty', name: 'Empty' }],
  });
  assert.equal(hostFolderLine(tree, '').folders[0].path, 'Album');
  assert.deepEqual(hostFolderLine(tree, 'Album/Art').folders, []);
});

test('the delete confirmation lists all files and keeps its own list', () => {
  const paths = hostFolderPaths(groups, 'Album');
  const entry = CONFIRMS.deleteHostFiles(paths);
  assert.deepEqual(entry.files, paths);
  paths.push('other.txt');
  assert.equal(entry.files.length, 3);
  assert.equal(entry.role, 'destructive');
  assert.equal(entry.action, 'Delete the Files');
});

test('replacement confirmation shows the facts and the feeds', () => {
  const plan = {
    old: { size: 4, media_type: 'audio/mpeg', duration: '00:01' },
    new: { size: 8, media_type: 'audio/mpeg', duration: null },
    feeds: [{ title: 'First', writable: true }, { title: 'Second', writable: false }],
  };
  const entry = CONFIRMS.replaceHostFile('song.mp3', plan);
  assert.equal(entry.action, 'Replace the File');
  assert.equal(entry.role, 'destructive');
  assert.deepEqual(entry.feeds, ['First', 'Second (Studio cannot write this feed)']);
  assert.equal(entry.usersLabel, '2 feeds use this file:');
  assert.equal(entry.facts[0].values.length, 3);
  assert.equal(entry.facts[1].values.length, 2);
  assert.equal(entry.notes.length, 2);
  assert.deepEqual(CONFIRMS.replaceHostFile('song.mp3', { ...plan, feeds: [] }).notes, []);
});
