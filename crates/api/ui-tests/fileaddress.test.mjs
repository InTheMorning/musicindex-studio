import test from 'node:test';
import assert from 'node:assert/strict';
import { missingFileFinding, addressLine, keptOperations } from '../ui/fileaddress.js';

const finding = { kind: 'missing_file', field: 'items/0/enclosure/url', entry: 'song', url: 'https://host/song.mp3' };
test('a missing file matches the field, entry, and current address', () => {
  assert.equal(missingFileFinding([finding], finding.field, finding.entry, finding.url), finding);
  for (const [field, entry, url] of [
    [finding.field, finding.entry, 'https://host/new.mp3'],
    ['image', finding.entry, finding.url],
    [finding.field, 'other', finding.url],
  ]) assert.equal(missingFileFinding([finding], field, entry, url), null);
  assert.equal(missingFileFinding([{ ...finding, kind: 'other' }], finding.field, finding.entry, finding.url), null);
  assert.equal(missingFileFinding([{ ...finding, entry: null }], finding.field, undefined, finding.url)?.url, finding.url);
});

const KEEP = { id: 'keep', label: 'Keep It There' };
const MOVE = { id: 'move', label: 'Move the File' };
const UNDO = { id: 'undo', label: 'Undo' };
const state = (movable, kind, moved = false) => ({ old: 'https://host/old.mp3', new: 'https://host/new.mp3', facts: { movable, status: { kind } }, moved });
test('equal addresses and unread facts give no line', () => {
  assert.equal(addressLine({ ...state(true, 'present'), new: 'https://host/old.mp3' }), null);
  assert.equal(addressLine({ ...state(true, 'present'), facts: null }), null);
});
test('a movable address gives a question for present and unknown status', () => {
  for (const kind of ['present', 'unknown']) assert.deepEqual(addressLine(state(true, kind)), {
    was: 'Was: https://host/old.mp3', level: 'question', text: 'Move the file to the new address?',
    buttons: [KEEP, MOVE],
  });
});
test('a missing address gives a Warning and only the available actions', () => {
  for (const movable of [true, false]) assert.deepEqual(addressLine(state(movable, 'missing')), {
    was: 'Was: https://host/old.mp3', level: 'warning', text: 'No file at this address. Apps get an error.',
    buttons: movable ? [MOVE, UNDO] : [UNDO],
  });
});
test('an address that is not movable gives no question', () => {
  for (const kind of ['present', 'unknown']) assert.equal(addressLine(state(false, kind)), null);
});
test('a draft move gives the moved state', () => {
  assert.deepEqual(addressLine(state(true, 'missing', true)), {
    was: 'Was: https://host/old.mp3', level: 'notice',
    text: 'Studio moves the file to this address with the next write.', buttons: [KEEP],
  });
});
test('Keep It There leaves a hold that is older than the first move', () => {
  assert.deepEqual(keptOperations(undefined), { copies: [], hold: false });
  assert.deepEqual(keptOperations({ copies: [], hold: true }), { copies: [], hold: true });
  assert.deepEqual(keptOperations({ copies: ['https://host/b.mp3'], hold: true }), { copies: [], hold: false });
});
