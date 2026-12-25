import { test } from 'node:test';
import assert from 'node:assert/strict';
import { copyValueLabel, sourceHostValueIds, sourceHostLine, sourceHostTitle, copyLine, bringFilesLabel, missingRecipientLine } from '../ui/addfeeds.js';

test('ADR 0292 items 1 and 2: the copy form names a missing recipient', () => {
  const owner = 'ADR 0292 items 1 and 2: show the hint only when all grouped recipients are left out and no other recipients remain. Fix missingRecipientLine in crates/api/ui/addfeeds.js.';
  const preview = {
    other_recipients: 0,
    source_values: [{ id: 'recipient:a', kind: 'recipient' }, { id: 'recipient:b', kind: 'recipient' }],
  };
  assert.equal(missingRecipientLine(preview, ['recipient:a', 'recipient:b']), 'The release then has no payment recipient. Add your address on the tab Payments after the make.', owner);
  assert.equal(missingRecipientLine(preview, ['recipient:a']), null, owner);
  assert.equal(missingRecipientLine({ ...preview, other_recipients: 1 }, ['recipient:a', 'recipient:b']), null, owner);
});

test('ADR 0291 items 7 and 9: the copy form names each value of the source host', () => {
  const owner = 'ADR 0291 items 7 and 9: the copy form names each source-host value. Fix crates/api/ui/addfeeds.js.';
  assert.deepEqual(copyValueLabel({ kind: 'website', text: 'https://wavlake.com' }), { label: 'Leave out the website https://wavlake.com', line: null }, owner);
  assert.deepEqual(copyValueLabel({ kind: 'recipient', text: 'Wavlake', track_count: 9 }), { label: 'Leave out the recipient Wavlake in 9 tracks', line: null }, owner);
  assert.deepEqual(sourceHostValueIds([{ id: 'website' }, { id: 'recipient:x' }]), ['website', 'recipient:x'], owner);
});

test('ADR 0291 item 8: the copy form gives the OP3 line', () => {
  const owner = 'ADR 0291 item 8: the copy form says OP3 counts the new release. Fix crates/api/ui/addfeeds.js.';
  assert.equal(sourceHostLine(), 'Play counter: OP3 counts the plays of the new release.', owner);
});

test('ADR 0291 item 9 and ADR 0297 item 8: the copy form uses the singular for one', () => {
  const owner = 'ADR 0291 item 9 and ADR 0297 item 8: one value, one track and one recipient use the singular. Fix sourceHostTitle and copyLine in crates/api/ui/addfeeds.js.';
  assert.equal(sourceHostTitle(1, 'wavlake.com'), '1 value points to wavlake.com', owner);
  assert.equal(sourceHostTitle(2, 'wavlake.com'), '2 values point to wavlake.com', owner);
  assert.equal(copyLine({ tracks: 1, recipients: 1, title: 'Overboard' }), 'Copies 1 track and 1 payment recipient from Overboard.', owner);
  assert.equal(copyLine({ tracks: 9, recipients: 2, title: 'Sink or Swim' }), 'Copies 9 tracks and 2 payment recipients from Sink or Swim.', owner);
});

test('ADR 0291 item 1: the copy form names its files, size, and file host', () => {
  const owner = 'ADR 0291 item 1: name the copied media, total length, and file host. Fix bringFilesLabel in crates/api/ui/addfeeds.js.';
  assert.deepEqual(
    bringFilesLabel({ audio_files: 5, images: 1, total_length: 52_300_000, file_host: 'My SFTP' }),
    { label: 'Bring the 5 audio files and the cover to my file host', line: 'Studio downloads them now (52.3 MB). The first write puts them on "My SFTP".' },
    owner,
  );
  assert.deepEqual(
    bringFilesLabel({ audio_files: 1, images: 2, total_length: null, file_host: 'Home' }),
    { label: 'Bring the audio file and the 2 images to my file host', line: 'Studio downloads them now. The first write puts them on "Home".' },
    owner,
  );
  assert.equal(bringFilesLabel({ audio_files: 0, images: 0, file_host: 'Music' }), null, owner);
  assert.equal(bringFilesLabel({ audio_files: 1, images: 0 }), null, owner);
});


test('ADR 0346: the copy form selects the source fee', () => {
  const fee = { id: 'recipient:lnaddress\0wavlake@wavlake.com\0', kind: 'recipient',
    fee: true, text: 'Wavlake · 10.0\u00a0% · wavlake@wavlake.com', track_count: 2 };
  assert.deepEqual(copyValueLabel(fee), { label: 'Leave out the fee', line: 'Wavlake · 10.0\u00a0% · wavlake@wavlake.com' });
  assert.deepEqual(sourceHostValueIds([fee]), [fee.id]);
  assert.ok(missingRecipientLine({ source_values: [fee], other_recipients: 0 }, [fee.id]));
  assert.equal(missingRecipientLine({ source_values: [fee], other_recipients: 0 }, []), null);
});
