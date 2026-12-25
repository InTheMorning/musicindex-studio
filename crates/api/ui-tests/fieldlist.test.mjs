// The model of the field list (ADR 0154, musicindex ADR 0118 R-QUERY-7).

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { listRows, markedRow, nameRequest, applyRow, searchQuery, listKey } from '../ui/fieldlist.js';

const fieldAnswer = {
  rows: [{ row: 'field', token: 'kind:', values: ['album', 'ep', 'single'], values_text: 'album, ep, single', example: 'kind:single', description: 'The release kind', insert: 'kind:' }],
  edit: { start: 6, end: 8 },
  names: null,
  error: null,
};

test('the rows of the core give a label, a line and the text to put in', () => {
  assert.deepEqual(listRows(fieldAnswer), [{ label: 'kind:', line: 'album, ep, single · kind:single', insert: 'kind:' }]);
  const value = { rows: [{ row: 'value', field: 'kind:', value: 'single', description: 'One track', insert: 'single' }], edit: { start: 5, end: 6 }, names: null, error: null };
  assert.deepEqual(listRows(value), [{ label: 'single', line: 'One track', insert: 'single' }]);
  assert.deepEqual(listRows(null), []);
});

test('artist, release and host names use their own routes and sources', () => {
  const artist = { ...fieldAnswer, names: { field: 'artist:', prefix: 'th' } };
  assert.deepEqual(nameRequest(artist), { path: '/musicindex/artist-names?from=th', source: 'Artist on Music Index' });
  const names = [{ name: 'The Ben', insert: '"The Ben"' }];
  assert.deepEqual(listRows(artist, names), [
    ...listRows(fieldAnswer),
    { label: 'The Ben', line: 'Artist on Music Index', insert: '"The Ben"' },
  ]);
  const release = { ...artist, rows: [], names: { field: 'release:', prefix: 'a &' } };
  assert.deepEqual(nameRequest(release), { path: '/musicindex/release-titles?from=a%20%26', source: 'Release on Music Index' });
  assert.deepEqual(listRows(release, names), [{ label: 'The Ben', line: 'Release on Music Index', insert: '"The Ben"' }]);
  const host = { ...artist, rows: [], names: { field: 'host:', prefix: 'wav' } };
  assert.deepEqual(nameRequest(host), { path: '/musicindex/hosts?from=wav', source: 'Host name on Music Index' });
  for (const field of ['artist:', 'release:', 'host:']) {
    assert.equal(nameRequest({ names: { field, prefix: '' } }), null);
  }
  const wrong = { ...host, error: 'Use host: one time.' };
  assert.equal(nameRequest(wrong), null);
  assert.deepEqual(listRows(wrong, names), []);
  const playlist = { ...release, names: { field: 'playlist:', prefix: 'ab' } };
  assert.equal(nameRequest(playlist), null);
  assert.deepEqual(listRows(playlist, names), []);
});

test('a row replaces the range that the core gave, and the cursor follows it', () => {
  assert.deepEqual(applyRow('Björk ki', { start: 6, end: 8 }, { insert: 'kind:' }), {
    text: 'Björk kind:', selection: { start: 11, end: 11 },
  });
  // The musical note uses two UTF-16 code units.
  assert.deepEqual(applyRow('🎵 artist:th x', { start: 10, end: 12 }, { insert: '"The Ben"' }), {
    text: '🎵 artist:"The Ben" x', selection: { start: 19, end: 19 },
  });
  assert.equal(applyRow('abc', null, { insert: 'kind:' }), null);
});

// ADR 0154 items 7 and 8: no row is selected at the start, Up and Down move,
// Tab or Enter puts the selected row in, Escape closes, and Enter with no
// selected row runs the search and closes the list.
test('the keys of the list', () => {
  const start = { open: true, selected: null };
  assert.deepEqual(listKey(start, 'Enter', 3), { open: false, selected: null, act: 'search' });
  assert.deepEqual(listKey(start, 'Tab', 3).act, 'pass');
  assert.deepEqual(listKey(start, 'ArrowDown', 3), { open: true, selected: 0, act: 'move' });
  assert.deepEqual(listKey({ open: true, selected: 2 }, 'ArrowDown', 3).selected, 2);
  assert.deepEqual(listKey(start, 'ArrowUp', 3).selected, 2);
  assert.equal(listKey({ open: true, selected: 0 }, 'ArrowUp', 3).selected, null);
  assert.deepEqual(listKey({ open: true, selected: 1 }, 'Enter', 3), { open: true, selected: null, act: 'insert' });
  assert.equal(listKey({ open: true, selected: 1 }, 'Tab', 3).act, 'insert');
  assert.deepEqual(listKey({ open: true, selected: 1 }, 'Escape', 3), { open: false, selected: null, act: 'close' });
  assert.equal(listKey({ open: true, selected: 1 }, 'a', 3).act, 'pass');
  // With no list, each key keeps its action.
  for (const key of ['ArrowDown', 'Enter', 'Escape']) {
    assert.equal(listKey({ open: false, selected: null }, key, 3).act, 'pass', key);
    assert.equal(listKey({ open: true, selected: null }, key, 0).act, 'pass', key);
  }
});

// ADR 0171 items 7 and 9: after Enter closes the list, the next letter opens
// it again with no selected row.
test('Enter closes the field list, and the list then acts as a closed list', () => {
  const closed = listKey({ open: true, selected: null }, 'Enter', 3);
  assert.deepEqual(closed, { open: false, selected: null, act: 'search' });
  assert.deepEqual(listKey(closed, 'Enter', 3).act, 'pass');
  assert.deepEqual(listKey({ open: true, selected: 1 }, 'Enter', 3).act, 'insert');
});

test('a text field inserts and selects its quoted placeholder', () => {
  const insert = 'release:"release title"';
  const select = { start: 9, end: 22 };
  const answer = { rows: [{ row: 'field', token: 'release:', values_text: 'A title', example: insert, placeholder: 'release title', insert, select }],
    edit: { start: 3, end: 6 }, names: null, error: null };
  const rows = listRows(answer);
  assert.deepEqual(rows, [{ label: 'release:', line: 'A title', placeholder: insert, insert, select }]);
  const next = applyRow('🎵 rel x', answer.edit, rows[0]);
  assert.deepEqual(next, { text: '🎵 release:"release title" x', selection: { start: 12, end: 25 } });
  assert.equal(next.text.slice(next.selection.start, next.selection.end), 'release title');
});

test('the selection ends when a different row takes its place', () => {
  const rows = [{ insert: 'artist:' }, { insert: 'release:' }];
  assert.equal(markedRow(rows, { index: 1, insert: 'release:' }), 1);
  assert.equal(markedRow(rows, { index: 0, insert: 'release:' }), null);
  assert.equal(markedRow([], { index: 1, insert: 'release:' }), null);
  assert.equal(markedRow(rows, null), null);
});

test('the search keeps the previous query until the person changes the inserted text', () => {
  const placeholder = { text: 'release:"release title"', query: 'rel' };
  assert.equal(searchQuery('rel', null), 'rel');
  assert.equal(searchQuery(placeholder.text, placeholder), 'rel');
  assert.equal(searchQuery('release:"ab"', placeholder), 'release:"ab"');
  assert.equal(searchQuery('', placeholder), '');
  assert.equal(searchQuery(placeholder.text, { ...placeholder, query: '' }), '');
});

test('an inserted example blocks submission until an input edit', async () => {
  const { submittedSearch } = await import('../ui/fieldlist.js');
  const text = 'release:"Example"';
  assert.equal(submittedSearch(text, { text, query: 'rel' }), '');
  assert.equal(submittedSearch(text, null), text);
});

test('Enter searches when the visible rows are for an earlier request', () => {
  const rows = [{ insert: 'release:' }];
  const mark = { index: 0, insert: 'release:' };
  const selected = markedRow(rows, mark, false);
  assert.equal(selected, null);
  assert.equal(listKey({ open: true, selected }, 'Enter', rows.length).act, 'search');
  assert.equal(markedRow(rows, mark, true), 0);
});
