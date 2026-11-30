import test from 'node:test';
import assert from 'node:assert/strict';
import { NOT_SAVED_MARK, STATE_MARKS } from '../ui/outsidecheck.js';

test('unsaved pencils use the changed tone', () => {
  const message = 'ADR 0280 item 15: use the changed tone for unsaved pencils. Set both marks to changed.';
  assert.equal(NOT_SAVED_MARK.tone, 'changed', message);
  assert.equal(STATE_MARKS.pending.tone, 'changed', message);
});
