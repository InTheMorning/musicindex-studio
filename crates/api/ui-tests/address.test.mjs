import { test } from 'node:test';
import assert from 'node:assert/strict';
import { addressAfterBlur } from '../ui/address.js';
import { makeHistory } from '../ui/undohistory.js';

test('addressAfterBlur applies a repair only to the sent text (ADR 0279 item 13)', () => {
  assert.equal(addressAfterBlur('homegrownhits.xyz', 'homegrownhits.xyz', { repair: 'https://homegrownhits.xyz' }), 'https://homegrownhits.xyz');
  assert.equal(addressAfterBlur('changed.xyz', 'homegrownhits.xyz', { repair: 'https://homegrownhits.xyz' }), null);
  assert.equal(addressAfterBlur('homegrownhits.xyz', 'homegrownhits.xyz', { repair: null }), null);
  assert.equal(addressAfterBlur('homegrownhits.xyz', 'homegrownhits.xyz', null), null);
});

test('an address repair starts a separate Undo step (ADR 0279 item 13)', () => {
  const history = makeHistory();
  const typed = 'homegrownhits.xyz';
  history.record(typed, null, 1000);
  const repaired = 'https://homegrownhits.xyz';
  assert.equal(history.undo(repaired), typed);
});
