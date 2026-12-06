// The open menu stays inside the window (UI finding 121).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { menuShift } from '../ui/menu.js';

test('An open menu moves back into the window (UI finding 121)', () => {
  const owner = 'UI finding 121: a menu must not go past the window edge. Fix menuShift in menu.js.';
  assert.equal(menuShift(20, 200, 390), 0, owner);
  assert.equal(menuShift(-150, 30, 390), 166, owner);
  assert.equal(menuShift(300, 480, 390), -106, owner);
  assert.equal(menuShift(10, 500, 390), 6, owner);
  const source = readFileSync(new URL('../ui/menu.js', import.meta.url), 'utf8');
  assert.match(source, /menuShift\(rect\.left, rect\.right, document\.documentElement\.clientWidth\)/,
    'UI finding 121: MenuControl must apply menuShift to its open menu in menu.js.');
});
