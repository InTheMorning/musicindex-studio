import { test } from 'node:test';
import assert from 'node:assert/strict';
import { copyValueLabel, sourceHostValueIds, sourceHostLine, sourceHostTitle, copyLine } from '../ui/addfeeds.js';

test('ADR 0291 items 7 and 9: the copy form names each value of the source host', () => {
  const owner = 'ADR 0291 items 7 and 9: the copy form names each source-host value. Fix crates/api/ui/addfeeds.js.';
  assert.equal(copyValueLabel({ kind: 'website', text: 'https://wavlake.com' }), 'Leave out the website https://wavlake.com', owner);
  assert.equal(copyValueLabel({ kind: 'recipient', text: 'Wavlake', track_count: 9 }), 'Leave out the recipient Wavlake in 9 tracks', owner);
  assert.deepEqual(sourceHostValueIds([{ id: 'website' }, { id: 'recipient:x' }]), ['website', 'recipient:x'], owner);
});

test('ADR 0291 item 8: the copy form gives the OP3 line', () => {
  const owner = 'ADR 0291 item 8: the copy form says OP3 counts the new release. Fix crates/api/ui/addfeeds.js.';
  assert.equal(sourceHostLine(), 'Play counter: OP3 counts the plays of the new release.', owner);
});

test('ADR 0291 item 9 and ADR 0233 item 8: the copy form uses the singular for one', () => {
  const owner = 'ADR 0291 item 9 and ADR 0233 item 8: one value, one track and one recipient use the singular. Fix sourceHostTitle and copyLine in crates/api/ui/addfeeds.js.';
  assert.equal(sourceHostTitle(1, 'wavlake.com'), '1 value points to wavlake.com', owner);
  assert.equal(sourceHostTitle(2, 'wavlake.com'), '2 values point to wavlake.com', owner);
  assert.equal(copyLine({ tracks: 1, recipients: 1, title: 'Overboard' }), 'Copies 1 track and 1 payment recipient from Overboard.', owner);
  assert.equal(copyLine({ tracks: 9, recipients: 2, title: 'Sink or Swim' }), 'Copies 9 tracks and 2 payment recipients from Sink or Swim.', owner);
});
