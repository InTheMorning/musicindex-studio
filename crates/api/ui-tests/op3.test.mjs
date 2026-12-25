import test from 'node:test';
import assert from 'node:assert/strict';
import { op3Hint, op3Page } from '../ui/op3.js';
import { shownSource } from './shown.mjs';

test('op3Hint gives no text when no track or each track has the prefix', () => {
  assert.equal(op3Hint({ prefixed: 0, tracks: 9 }), null);
  assert.equal(op3Hint({ prefixed: 9, tracks: 9 }), null);
  assert.equal(op3Hint({ prefixed: 0, tracks: 0 }), null);
  assert.equal(op3Hint(undefined), null);
});

test('op3Hint gives the count for a mixed set', () => {
  assert.equal(op3Hint({ prefixed: 2, tracks: 9 }), '2 of 9 tracks use OP3');
});

test('op3Page gives the OP3 page of the feed GUID', () => {
  assert.equal(
    op3Page('d5c805fb-6016-4038-9cda-2e68d2b8dcc4'),
    'https://op3.dev/show/d5c805fb-6016-4038-9cda-2e68d2b8dcc4',
  );
});

test('an Undo of the OP3 switch during its save keeps the earlier addresses', async () => {
  const { readFileSync } = await import('node:fs');
  const draft = shownSource('draft.js');
  const start = draft.indexOf('export function copyServerFields(');
  const source = draft.slice(start, draft.indexOf('// ---- The draft and its automatic save', start));
  const copyServerFields = new Function('savedExplicit',
    source.replace('export function', 'function') + '\nreturn copyServerFields;')(() => ({}));
  const track = (url, cid) => ({ ...(cid ? { _cid: cid } : {}), enclosure: { url } });
  const plain = 'https://music.example/a.mp3';
  const prefixed = 'https://op3.dev/e,pg=abc/music.example/a.mp3';
  const sent = { op3: true, items: [track(plain, 'first')] };
  const saved = { op3: true, items: [track(prefixed)] };
  const found = new Map([['first', 0]]);
  assert.equal(copyServerFields(sent, saved, found, sent).items[0].enclosure.url, prefixed,
    'ADR 0372 item 61. Copy the address of the core when the switch did not change.');
  const undone = copyServerFields({ ...sent, op3: false }, saved, found, sent);
  assert.deepEqual([undone.op3, undone.items[0].enclosure.url], [false, plain],
    'ADR 0372 item 61. Keep the earlier address after an Undo of the switch in copyServerFields.');
});
