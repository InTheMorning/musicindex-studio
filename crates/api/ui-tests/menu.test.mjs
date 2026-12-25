// The open menu stays inside the window (UI finding 121).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { menuFocusable, menuShift, nextMenuIndex, startMenuIndex } from '../ui/menu.js';
import { shownSource } from './shown.mjs';

test('An open menu moves back into the window (UI finding 121)', () => {
  const owner = 'UI finding 121: a menu must not go past the window edge. Fix menuShift in menu.js.';
  assert.equal(menuShift(20, 200, 390), 0, owner);
  assert.equal(menuShift(-150, 30, 390), 166, owner);
  assert.equal(menuShift(300, 480, 390), -106, owner);
  assert.equal(menuShift(10, 500, 390), 6, owner);
  const source = shownSource('menu.js');
  assert.match(source, /menuShift\(rect\.left, rect\.right, document\.documentElement\.clientWidth\)/,
    'UI finding 121: MenuControl must apply menuShift to its open menu in menu.js.');
});

test('Arrow keys wrap and skip disabled items (ADR 0337 item 8)', () => {
  const focusable = [0, 2, 4];
  assert.equal(nextMenuIndex(5, focusable, 4, 'ArrowDown'), 0);
  assert.equal(nextMenuIndex(5, focusable, 0, 'ArrowUp'), 4);
  assert.equal(nextMenuIndex(5, focusable, 0, 'ArrowDown'), 2);
  assert.equal(nextMenuIndex(5, focusable, 4, 'ArrowUp'), 2);
  assert.equal(nextMenuIndex(0, [], -1, 'ArrowDown'), -1);
  assert.equal(nextMenuIndex(5, [2], 2, 'ArrowUp'), 2);
});

test('Arrow keys on the button give the start item (ADR 0337 item 8)', () => {
  const focusable = [1, 3, 4];
  assert.equal(startMenuIndex(5, focusable, 3, 'ArrowDown'), 3);
  assert.equal(startMenuIndex(5, focusable, -1, 'ArrowDown'), 1);
  assert.equal(startMenuIndex(5, focusable, 0, 'ArrowDown'), 1);
  assert.equal(startMenuIndex(5, focusable, 3, 'ArrowUp'), 4);
  assert.equal(startMenuIndex(0, [], -1, 'ArrowUp'), -1);
});

test('Arrow keys skip group headings and separators (ADR 0337 item 8)', () => {
  const items = [{ heading: true, label: 'Your file hosts' }, { id: '1' }, { heading: true, label: 'Add a new one' },
    { id: 'type:upload' }, { separator: true }, { id: 'disabled', disabled: true }];
  const indexes = menuFocusable(items);
  assert.deepEqual(indexes, [1, 3]);
  assert.equal(startMenuIndex(items.length, indexes, 0, 'ArrowDown'), 1);
  assert.equal(nextMenuIndex(items.length, indexes, 1, 'ArrowDown'), 3);
  assert.equal(nextMenuIndex(items.length, indexes, 3, 'ArrowDown'), 1);
  assert.equal(nextMenuIndex(items.length, indexes, 1, 'ArrowUp'), 3);
});
