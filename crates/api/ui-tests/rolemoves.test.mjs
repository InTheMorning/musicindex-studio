import { test } from 'node:test';
import assert from 'node:assert/strict';
import { roleMovesModel } from '../ui/rolemoves.js';

const feeds = [
  { id: 1, title: 'TestLabel' },
  { id: 2, title: 'TestPublisher' },
  { id: 3, title: 'TestArtist' },
];
const page = feeds[0];

test('ADR 0345 item 127 names a first-class role change and its Catalog moves', () => {
  const model = roleMovesModel({
    role_before: 'label', role_after: 'hosting',
    parents: [{ feed: 1, no_longer_below: [2], now_below: [3] }],
  }, feeds, page, ['hosting']);
  assert.deepEqual(model, {
    title: 'Make TestLabel a publisher?',
    lines: [
      'In the Catalog, TestLabel moves from “Labels” to “Publishers”.',
      'TestLabel is no longer below TestPublisher.',
      'TestLabel is now below TestArtist.',
      [{ strong: 'Undo' }, ' in the bar puts back the role.'],
    ],
    action: 'Make Publisher',
  }, 'ADR 0345 item 127: show the role change and each Catalog move. Fix roleMovesModel in crates/api/ui/rolemoves.js.');
});

test('ADR 0345 item 127 gives headings for a page with no level role', () => {
  const model = roleMovesModel({ role_before: 'artist', role_after: null, parents: [] }, feeds, page, ['producer']);
  assert.equal(model.lines[0], 'In the Catalog, TestLabel moves from “Artists” to “Other roles”.',
    'ADR 0345 item 127: use Other roles for a set with a credit role. Fix roleMovesModel in crates/api/ui/rolemoves.js.');
});

test('ADR 0345 item 127 uses Change Roles for a set from Custom', () => {
  const model = roleMovesModel({ role_before: 'label', role_after: 'hosting', parents: [] }, feeds, page, ['hosting', 'producer'], true);
  assert.equal(model.title, 'Change the roles of TestLabel?',
    'ADR 0345 item 127: title a Custom role change with Change the roles. Fix roleMovesModel in crates/api/ui/rolemoves.js.');
  assert.equal(model.action, 'Change Roles',
    'ADR 0345 item 127: label the Custom action Change Roles. Fix roleMovesModel in crates/api/ui/rolemoves.js.');
});

test('ADR 0345 item 127 gives null when the route finds no move', () => {
  assert.equal(roleMovesModel(null, feeds, page, ['artist']), null,
    'ADR 0345 item 127: do not show a sheet for an empty route result. Fix roleMovesModel in crates/api/ui/rolemoves.js.');
});

test('ADR 0345 item 128 reads feed names and does not compare feeds', () => {
  const model = roleMovesModel({ role_before: 'label', role_after: 'hosting', parents: [{ feed: 90, no_longer_below: [91], now_below: [] }] }, [], page, ['hosting']);
  assert.ok(model.lines.includes('Untitled feed is no longer below Untitled feed.'),
    'ADR 0345 item 128: read names from the supplied feed list and use its missing-name fallback. Fix roleMovesModel in crates/api/ui/rolemoves.js.');
});
