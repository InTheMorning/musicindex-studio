import test from 'node:test';
import assert from 'node:assert/strict';
import { shouldAddTracksAfterNewRelease } from '../ui/addfeeds.js';

test('only a new release opens Add tracks', () => {
  assert.equal(shouldAddTracksAfterNewRelease({ type: 'album' }), true);
  assert.equal(shouldAddTracksAfterNewRelease({ type: 'playlist' }), false);
  for (const type of ['publisher', 'show']) {
    assert.equal(shouldAddTracksAfterNewRelease({ type }), false);
  }
  assert.equal(shouldAddTracksAfterNewRelease(undefined), false);
});

test('a copy that has its tracks does not open Add tracks', () => {
  const owner = 'Finding 44: check shouldAddTracksAfterNewRelease in crates/api/ui/addfeeds.js.';
  assert.equal(shouldAddTracksAfterNewRelease({ type: 'album', copied: true }), false, owner);
  assert.equal(shouldAddTracksAfterNewRelease({ type: 'album', copied: true, copyFailed: true }), true, owner);
});
