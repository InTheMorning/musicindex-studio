// The upload models (ADR 0059, ADR 0042).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  PART_SIZE, partCount, missingParts, partRange, findUpload, receivedBytes, progressPercent,
  sharedTitles, sharedTitleText,
} from '../ui/upload.js';

const MIB = 1024 * 1024;

test('the part count rounds up, and an empty file has no part', () => {
  assert.equal(partCount(0, PART_SIZE), 0);
  assert.equal(partCount(1, PART_SIZE), 1);
  assert.equal(partCount(8 * MIB, PART_SIZE), 1);
  assert.equal(partCount(8 * MIB + 1, PART_SIZE), 2);
  assert.equal(partCount(20 * MIB, PART_SIZE), 3);
});

test('the missing parts are those that are not received, from small to large', () => {
  assert.deepEqual(missingParts(20 * MIB, PART_SIZE, []), [0, 1, 2]);
  assert.deepEqual(missingParts(20 * MIB, PART_SIZE, [2, 0]), [1]);
  assert.deepEqual(missingParts(20 * MIB, PART_SIZE, [0, 1, 2]), []);
  assert.deepEqual(missingParts(20 * MIB, PART_SIZE, [1, 1, 7]), [0, 2]);
  assert.deepEqual(missingParts(0, PART_SIZE, []), []);
});

test('the range of a part ends at the end of the file for the last part', () => {
  assert.deepEqual(partRange(0, 20 * MIB, PART_SIZE), { start: 0, end: 8 * MIB });
  assert.deepEqual(partRange(1, 20 * MIB, PART_SIZE), { start: 8 * MIB, end: 16 * MIB });
  assert.deepEqual(partRange(2, 20 * MIB, PART_SIZE), { start: 16 * MIB, end: 20 * MIB });
  assert.deepEqual(partRange(0, 5, PART_SIZE), { start: 0, end: 5 });
});

test('the range of a part outside the file is null', () => {
  assert.equal(partRange(3, 20 * MIB, PART_SIZE), null);
  assert.equal(partRange(-1, 20 * MIB, PART_SIZE), null);
  assert.equal(partRange(0, 0, PART_SIZE), null);
  assert.equal(partRange(1.5, 20 * MIB, PART_SIZE), null);
});

test('an open upload is found by the name and the size', () => {
  const uploads = [
    { upload: 'a', name: 'one.wav', size: 10, received: [0] },
    { upload: 'b', name: 'two.wav', size: 10, received: [] },
    { upload: 'c', name: 'one.wav', size: 11, received: [0, 1] },
    { upload: 'd', name: 'one.wav', size: 10, received: [0, 1] },
  ];
  assert.equal(findUpload(uploads, 'two.wav', 10).upload, 'b');
  assert.equal(findUpload(uploads, 'one.wav', 10).upload, 'd');
  assert.equal(findUpload(uploads, 'one.wav', 12), null);
  assert.equal(findUpload([], 'one.wav', 10), null);
});

test('the progress is the sum of the received parts', () => {
  assert.equal(receivedBytes(20 * MIB, PART_SIZE, []), 0);
  assert.equal(receivedBytes(20 * MIB, PART_SIZE, [2]), 4 * MIB);
  assert.equal(receivedBytes(20 * MIB, PART_SIZE, [0, 2, 2]), 12 * MIB);
  assert.equal(receivedBytes(20 * MIB, PART_SIZE, [0, 1, 2]), 20 * MIB);
  assert.equal(progressPercent(12 * MIB, 20 * MIB), 60);
  assert.equal(progressPercent(0, 0), 0);
  assert.equal(progressPercent(20 * MIB, 20 * MIB), 100);
});

test('Add tracks names each title that two ready tracks share', () => {
  const owner = 'Finding 53: check sharedTitles in crates/api/ui/upload.js.';
  assert.deepEqual(sharedTitles(['new-song', 'new-song', 'Other']), [{ title: 'new-song', count: 2 }], owner);
  assert.deepEqual(sharedTitles(['A', 'B', null, '', null]), [], owner);
  assert.equal(sharedTitleText({ title: 'new-song', count: 2 }),
    '2 tracks have the title "new-song". Change the title of a track after the add.', owner);
});

test('import places use the final track order and the selected image use', async () => {
  const { orderedAudioRows, importPlace } = await import('../ui/upload.js');
  const last = { state: 'ready', facts: { kind: 'audio', track_number: null, title: 'Last' } };
  const second = { state: 'ready', facts: { kind: 'audio', track_number: 9, title: 'Second' } };
  const first = { id: 1, state: 'ready', facts: { kind: 'audio', track_number: 2, title: 'First' } };
  const ordered = orderedAudioRows([last, second, first]);
  assert.deepEqual(ordered, [first, second, last]);
  assert.deepEqual(importPlace(second, ordered, 3), { kind: 'track', position: 5, title: 'Second' });
  assert.deepEqual(importPlace({ facts: { kind: 'image' }, imageUse: 'album' }, ordered, 3), { kind: 'cover' });
  assert.deepEqual(importPlace({ facts: { kind: 'image' }, imageUse: 'audio-1', typedName: 'My Art' }, ordered, 3),
    { kind: 'track_image', position: 4, title: 'First', name: 'My Art' });
});

test('an image starts with the audio file that has the same file stem', async () => {
  const { defaultImageUse } = await import('../ui/upload.js');
  const audio = { id: 1, file: { name: 'Song.mp3' }, state: 'waiting' };
  const other = { id: 2, file: { name: 'Other.wav' }, state: 'waiting' };
  const image = { id: 3, file: { name: 'Song.png' }, state: 'waiting' };
  assert.equal(defaultImageUse(image, [audio, other, image], true), 'audio-1');
  assert.equal(defaultImageUse(image, [other, image], true), 'audio-2');
  assert.equal(defaultImageUse(image, [other, image], false), 'album');
  assert.equal(defaultImageUse(image, [audio, other, image], false), 'audio-1');
});

test('the name field separates the extension and keeps a typed name in the import place', async () => {
  const { importNameParts, importPlace } = await import('../ui/upload.js');
  assert.deepEqual(importNameParts('05-song.mp3'), { stem: '05-song', extension: '.mp3' });
  const row = { facts: { kind: 'audio', title: 'Song' }, typedName: '' };
  assert.deepEqual(importPlace(row, [row], 0), { kind: 'track', position: 1, title: 'Song', name: '' });
  row.typedName = 'My Song';
  assert.deepEqual(importPlace(row, [row], 4), { kind: 'track', position: 5, title: 'Song', name: 'My Song' });
});


test('lyrics and more artwork use the selected track position and title', async () => {
  const { fieldImportPlace } = await import('../ui/upload.js');
  const items = Array.from({ length: 5 }, (_, index) => ({ title: `Track ${index + 1}` }));
  const entry = { url: null };
  assert.deepEqual(fieldImportPlace('lyrics', 'lyrics', entry, items, items[4]),
    { kind: 'transcript', position: 5, title: 'Track 5' });
  assert.deepEqual(fieldImportPlace('image', 'artwork', entry, items, items[4]),
    { kind: 'track_image', position: 5, title: 'Track 5' });
  assert.deepEqual(fieldImportPlace('image', 'artwork', entry, items), { kind: 'image' });
  assert.deepEqual(fieldImportPlace('audio', 'track-audio', items[4], items),
    { kind: 'track', position: 5, title: 'Track 5' });
});

test('name requests reserve earlier names in the import sequence', async () => {
  const { importRows, importPlace, requestImportNames } = await import('../ui/upload.js');
  const image = (id) => ({ id, state: 'ready', imageUse: 'not-used', facts: { kind: 'image', upload: id } });
  const audio = { id: 'audio', state: 'ready', facts: { kind: 'audio', track_number: null, title: 'Song' } };
  const rows = importRows([image('one'), audio, image('two')]);
  assert.deepEqual(rows.map((row) => row.id), ['audio', 'one', 'two']);
  const requests = rows.map((row) => ({ id: row.id, place: importPlace(row, [audio], 0) }));
  const given = ['01-song.mp3', 'image-1.png', 'image-2.png'];
  const calls = [];
  const names = await requestImportNames(requests, async (request, reserved) => {
    calls.push({ ...request, reserved });
    return given[calls.length - 1];
  });
  assert.deepEqual(calls.map((call) => call.reserved), [[], ['01-song.mp3'], ['01-song.mp3', 'image-1.png']]);
  assert.deepEqual(names.map((entry) => entry.startName), given);
  assert.deepEqual(calls[1].place, { kind: 'image' });
  assert.deepEqual(calls[2].place, { kind: 'image' });
});

test('a failed name request can run again with all earlier names reserved', async () => {
  const { requestImportNames } = await import('../ui/upload.js');
  const requests = [{ id: 'one' }, { id: 'two' }];
  await assert.rejects(requestImportNames(requests, async ({ id }) => {
    if (id === 'two') throw new Error('The request failed.');
    return 'image-1.png';
  }), /The request failed/);
  const names = await requestImportNames(requests, async ({ id }, reserved) => {
    assert.deepEqual(reserved, id === 'one' ? [] : ['image-1.png']);
    return id === 'one' ? 'image-1.png' : 'image-2.png';
  });
  assert.deepEqual(names, [{ id: 'one', startName: 'image-1.png' }, { id: 'two', startName: 'image-2.png' }]);
});
