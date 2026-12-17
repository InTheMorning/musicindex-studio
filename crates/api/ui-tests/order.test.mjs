// The moves of a position menu (ADR 0081).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { moveTo, moveAmong, trackMoves, trackMenu, trackArt } from '../ui/order.js';

const list = ['a', 'b', 'c', 'd', 'e'];

test('the track menu starts with audio replacement and a separator (ADR 0351)', () => {
  assert.deepEqual(trackMenu(0, 1), [
    { id: 'replace-audio', label: 'Replace the Audio File…' },
    { separator: true },
  ]);
  assert.deepEqual(trackMenu(1, 3).slice(2), trackMoves(1, 3));
  assert.deepEqual(trackMenu(1, 3, true), trackMoves(1, 3));
});

test('moveTo moves an entry to the start in one step', () => {
  assert.deepEqual(moveTo(list, 4, 0), ['e', 'a', 'b', 'c', 'd']);
});

test('moveTo moves an entry to the end, and the entries between move up', () => {
  assert.deepEqual(moveTo(list, 1, 4), ['a', 'c', 'd', 'e', 'b']);
});

test('moveTo makes a new list and keeps the entries', () => {
  const entries = [{ _cid: 1 }, { _cid: 2 }, { _cid: 3 }];
  const moved = moveTo(entries, 0, 2);
  assert.deepEqual(moved.map((x) => x._cid), [2, 3, 1]);
  assert.equal(moved[2], entries[0]);
  assert.deepEqual(entries.map((x) => x._cid), [1, 2, 3]);
});

test('moveTo gives the same list for the same position or a position out of the list', () => {
  assert.equal(moveTo(list, 2, 2), list);
  assert.equal(moveTo(list, -1, 2), list);
  assert.equal(moveTo(list, 2, 5), list);
  assert.equal(moveTo(list, 1.5, 2), list);
});

test('moveAmong keeps the index of each entry that is not in the slots', () => {
  // The slots 0, 2 and 4 hold releases. The entries 1 and 3 are other items.
  const items = ['r1', 'x', 'r2', 'y', 'r3'];
  assert.deepEqual(moveAmong(items, [0, 2, 4], 2, 0), ['r3', 'x', 'r1', 'y', 'r2']);
});

test('moveAmong gives the same list when nothing moves', () => {
  const items = ['r1', 'x', 'r2'];
  assert.equal(moveAmong(items, [0, 2], 1, 1), items);
  assert.equal(moveAmong(items, [0, 2], 0, 9), items);
});

test('track rows offer only moves that change their position (ADR 0296 item 29)', () => {
  const labels = (index) => trackMoves(index, 3).map((move) => move.label);
  assert.deepEqual(labels(0), ['Move Down', 'Move to the Bottom'], 'ADR 0296 item 29: hide moves that do not change the first row; expose the remaining moves');
  assert.deepEqual(labels(1), ['Move to the Top', 'Move Up', 'Move Down', 'Move to the Bottom'], 'ADR 0296 item 29: expose all four moves for a middle row');
  assert.deepEqual(labels(2), ['Move to the Top', 'Move Up'], 'ADR 0296 item 29: hide moves that do not change the last row');
});

test('track rows use their own art or the release cover (ADR 0296 item 30)', () => {
  assert.deepEqual(trackArt({ image: 'track.png' }, 'cover.png'), { url: 'track.png', fallback: false }, 'ADR 0296 item 30: use the art of the track when it has art');
  assert.deepEqual(trackArt({}, 'cover.png'), { url: 'cover.png', fallback: true }, 'ADR 0296 item 30: use the release cover when the track has no art');
});
