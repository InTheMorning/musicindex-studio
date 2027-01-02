import assert from 'node:assert/strict';
import test from 'node:test';
import { readFileSync } from 'node:fs';

import * as review from '../ui/review.js';
import { pageRefusalView } from '../ui/feedcheck.js';
import { releaseRows } from '../ui/shell.js';
import { alsoRows } from '../ui/writeresult.js';
import * as conflict from '../ui/conflict.js';
import * as outside from '../ui/outsidecheck.js';
import { shownSource } from './shown.mjs';

const editor = shownSource('editor.js');
const app = shownSource('app.js');

test('1. Review checks the open feed and each linked diff', () => {
  assert.deepEqual(review.reviewDiffs(1, { id: 'a' }, [{ id: 2 }], { 2: { id: 'b' } }), [
    { id: 1, diff: { id: 'a' } }, { id: 2, diff: { id: 'b' } },
  ]);
});

test('2. Write waits for successful checks of every current diff', () => {
  const rows = [{ id: 1, diff: { id: 'a' } }, { id: 2, diff: { id: 'b' } }];
  assert.equal(review.reviewCheckToken([{ id: 2 }]), null);
  const token = review.reviewCheckToken(rows);
  assert.equal(review.reviewChecksReady(token, { token, loading: true }), false);
  assert.equal(review.reviewChecksReady(token, { token, error: Error() }), false);
  assert.equal(review.reviewChecksReady(token, { token }), true);
  rows[1].diff.id = 'c';
  assert.equal(review.reviewChecksReady(review.reviewCheckToken(rows), { token }), false);
});

test('2b. A check of a newer draft than its diff does not permit a write', () => {
  const rows = [{ id: 1, diff: { id: 'a', revision: 'r1' } }, { id: 2, diff: { id: 'b', revision: 's1' } }];
  const checks = [{ feedId: 1, check: { revision: 'r1' } }, { feedId: 2, check: { revision: 's1' } }];
  assert.equal(review.reviewChecksCurrent(rows, checks), true);
  checks[1].check.revision = 's2';
  assert.equal(review.reviewChecksCurrent(rows, checks), false);
});

test('3. Each GUID change needs its own title', () => {
  const album = { kind: 'feed', known: 'a', new: 'b', title: 'Album' };
  const artist = { kind: 'feed', known: 'c', new: 'd', title: 'Artist' };
  const rows = [{ id: 1, diff: { guid_change: album } }, { id: 2, diff: { guid_change: artist } }];
  const typed = { [review.guidTextKey(1, album)]: 'Album' };
  assert.equal(review.reviewGuidBlocked(rows, typed), true);
  typed[review.guidTextKey(2, artist)] = 'Artist';
  assert.equal(review.reviewGuidBlocked(rows, typed), false);
  // A different GUID of the same feed has no confirmation.
  rows[1].diff.guid_change = { ...artist, new: 'e' };
  assert.equal(review.reviewGuidBlocked(rows, typed), true);
  assert.equal(review.guidText(typed, 2, rows[1].diff.guid_change), '');
  assert.equal(review.guidText(typed, 2, undefined), '');
});

test('4. Review names a role change on each side', () => {
  const diffs = { 2: {}, 3: {} };
  const links = [
    { id: 2, side: 'release', title: 'Album', change: 'role_changed' },
    { id: 3, side: 'page', title: 'Artist', change: 'role_changed', via: 2 },
  ];
  assert.deepEqual(alsoRows(links, diffs, new Set(), 'Label').map((row) => row.note), [
    'Changes the role of Label on Album.', 'Changes the role of the link to Album on Artist.',
  ]);
});

test('5. A playlist or show without a page gets the form button', () => {
  const view = pageRefusalView('no_publisher_page', false, null, 0);
  assert.equal(view.menu, false);
  assert.equal(view.button, 'Make an Artist Page…');
  assert.equal(view.linkDisabled, false);
  assert.equal(pageRefusalView('no_publisher_page', false, null, 1).menu, true);
  assert.equal(pageRefusalView('no_artist_page', false, null, 0).menu, true);
});

test('7. Artist text compares trimmed names with case', () => {
  const page = { id: 1, title: ' Artist ', publisher_roles: ['artist'], release_ids: [2, 3, 4] };
  const releases = [
    { id: 2, medium: 'music', author: 'Artist' },
    { id: 3, medium: 'music', author: ' artist ' },
    { id: 4, medium: 'music', author: ' ' },
  ];
  assert.deepEqual(releaseRows(page, releases).rows.map((row) => row.artistLine), [null, 'Artist: artist', null]);
  assert.equal(releaseRows({ ...page, publisher_roles: ['label'] }, releases).rows[1].artistLine, null);
});

test('8. Invalid values use core place text and open the field page', () => {
  const feed = { id: 1, medium: 'music' };
  const open = { button: 'Open the Release' };
  assert.deepEqual(review.badFieldRows([
    { field: 'items/0/enclosure/url', value: 'none', place: 'Track · Audio address', guid: 'track' },
    { field: 'live_items/0/link', value: 'none', place: 'Live show · Website', guid: 'show' },
    { field: 'txts/0/value', value: 'bad', place: 'Nostr key', key: true },
    { field: 'items/1/enclosure/url', value: 'none', place: 'Track · Audio address' },
  ], feed, { items: [{ key: 0, guid: 'track' }, { key: 1, _cid: 11 }],
    live_items: [{ key: 0, item: { guid: 'show' } }] }), [
    { place: 'Track · Audio address', value: 'none', ...open, target: { name: 'feed', id: 1, page: 'track', track: 'track' } },
    { place: 'Live show · Website', value: 'none', ...open, target: { name: 'feed', id: 1, page: 'live', track: 'show' } },
    { place: 'Nostr key', value: 'bad', ...open, target: { name: 'feed', id: 1 } },
    { place: 'Track · Audio address', value: 'none', ...open, target: { name: 'feed', id: 1, page: 'track', track: 'cid-11' } },
  ]);
});

test('8b. The invalid values of a feed come from its diff', () => {
  const feed = { id: 2, medium: 'publisher' };
  const diff = { bad_fields: [
    { field: 'link', place: 'Website', value: 'artist.example' },
    { field: 'fundings/0/url', place: 'Support link', value: '' },
  ] };
  const panel = { rows: [{ feedId: 2, field: 'link' }] };
  assert.deepEqual(review.badValuesView(feed, diff).rows.map(({ place }) => place), ['Website', 'Support link']);
  assert.deepEqual(review.badValuesView(feed, diff, panel).rows.map(({ place }) => place), ['Support link']);
  // The address panel of a different feed hides nothing.
  assert.equal(review.badValuesView({ id: 3 }, diff, panel).rows.length, 2);
  assert.equal(review.badValuesView(feed, { bad_fields: [] }), null);
  assert.equal(review.badValuesView(feed, undefined), null);
});

test('9. Review sets the discard error title before removing an unwritten feed', () => {
  assert.match(editor, /if \(neverWritten\(feed\)\) \{\s+setDiscarding\(true\)/);
});

test('10. Navigation supplies a merge request to the mounted editor', () => {
  const details = { draft_started: 100, file_changed: 200 };
  const target = outside.mergeFeedView(2, details);
  assert.deepEqual(target, { name: 'feed', id: 2, mergeRequest: { details } });
  assert.match(app, /mergeRequest=\$\{view.mergeRequest\}/);
  assert.match(editor, /useEffect\(\(\) => \{[\s\S]*?if \(!mergeRequest\) return;[\s\S]*?openMerge\(mergeRequest.details\)/);
});

test('11. The conflict notice keeps both times during a merge', () => {
  const details = { draft_started: 100, file_changed: 200 };
  assert.equal(conflict.conflictNotice(details, true).times.length, 2);
  assert.equal(conflict.conflictNotice(details, true).showAction, false);
  assert.equal(conflict.conflictNotice(details, false).showAction, true);
});

test('12. The hidden notice needs a changed diff', () => {
  const draft = { hidden: true, model: {} };
  assert.equal(review.showHiddenReviewNotice(draft, { changed: false }), false);
  assert.equal(review.showHiddenReviewNotice(draft, { changed: true }), true);
  assert.equal(review.showHiddenReviewNotice({ ...draft, hidden: false }, { changed: true }), false);
});

test('13. A linked feed with no written file opens with no merge after a conflict', () => {
  const failure = { pageId: 2, details: { draft_started: 100 } };
  assert.deepEqual(outside.conflictFeedView({ id: 2, draft_state: 'new' }, failure), { name: 'feed', id: 2 },
    'ADR 0370: a feed with no written file has no base for a merge. Fix conflictFeedView in crates/api/ui/outsidecheck.js.');
  assert.deepEqual(outside.conflictFeedView({ id: 2, draft_state: 'edited' }, failure),
    { name: 'feed', id: 2, mergeRequest: { details: failure.details } });
  assert.deepEqual(outside.conflictFeedView(undefined, { pageId: 2 }), { name: 'feed', id: 2, mergeRequest: { details: {} } });
});
