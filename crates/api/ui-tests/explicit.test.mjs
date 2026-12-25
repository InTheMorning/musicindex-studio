// The display value of the explicit switch (ADR 0318 item 19).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { isExplicit } from '../ui/explicit.js';
import { shownSource } from './shown.mjs';

test('isExplicit gives true for true and yes in any letter case, with or without space', () => {
  assert.equal(isExplicit('true'), true);
  assert.equal(isExplicit('Yes'), true);
  assert.equal(isExplicit(' yes '), true);
  assert.equal(isExplicit('TRUE'), true);
});

test('isExplicit gives false for each other text and for null', () => {
  for (const text of ['false', 'no', 'clean', '', null, undefined]) {
    assert.equal(isExplicit(text), false);
  }
});

test('a save adopts explicit values unless the user edited them during the save', async () => {
  const { readFileSync } = await import('node:fs');
  const { savedExplicit } = await import('../ui/explicit.js');
  const draft = shownSource('draft.js');
  const useDraft = draft.slice(draft.indexOf('export function useDraft('));
  assert.match(useDraft, /copyServerFields\(rekey\(current.current, found\), saved.model, found, sent\)/,
    'ADR 0318 item 19. Use copyServerFields on the current model after a save.');
  const start = draft.indexOf('export function copyServerFields(');
  const source = draft.slice(start, draft.indexOf('// ---- The draft and its automatic save', start));
  const copyServerFields = new Function('savedExplicit',
    source.replace('export function', 'function') + '\nreturn copyServerFields;')(savedExplicit);
  const sent = { explicit: 'yes', items: [{ _cid: 'first', explicit: 'yes' }, { _cid: 'second', explicit: 'yes' }] };
  const local = { ...sent, items: [sent.items[0], { ...sent.items[1], explicit: 'no' }] };
  const saved = { explicit: 'true', items: [{ explicit: null }, { explicit: 'true' }] };
  const result = copyServerFields(local, saved, new Map([['first', 0], ['second', 1]]), sent);
  assert.deepEqual([result.explicit, ...result.items.map((item) => item.explicit)], ['true', null, 'no'],
    'ADR 0318 item 19. Apply savedExplicit to the feed and each track in copyServerFields.');
});
