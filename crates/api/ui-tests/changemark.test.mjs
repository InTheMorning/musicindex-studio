import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readdir } from 'node:fs/promises';
import { changeCount, changeCountForPaths, changeCountLabel, changeCountName, changeCountText, changedFieldButton, indexedPath } from '../ui/changemark.js';
import { shownSource } from './shown.mjs';

test('the changed field button names its action, field, and focus target (musicindex ADR 0113 R-UNDO-1 items 4 to 6)', () => {
  assert.deepEqual(changedFieldButton('Track title', 'track-title'), {
    name: 'Not saved. Undo', description: 'Track title', tooltip: 'Not saved. Undo', target: 'track-title',
  }, 'musicindex ADR 0113 R-UNDO-1 items 4 to 6: give the button its name, field description, and focus target.');
});

test('changed places give tab, entry, and list counts with accessible names (ADR 0301 items 6 to 8)', () => {
  const places = { fields: ['items/track/title', 'items/track/persons/credit/name'], new_entries: ['items/new'], removed_from: ['items/track/persons'] };
  assert.equal(changeCount('items/track', places), 3, 'ADR 0301 item 8: count changed places below the entry. Count each place once.');
  assert.equal(changeCountText('items/track', places), '(3)', 'musicindex ADR 0113 R-UNDO-2: show the count after the label.');
  assert.equal(changeCountLabel('Track', 2), 'Track (2)', 'ADR 0301 item 7: show the changed-place count after the tab label.');
  assert.equal(changeCountName('Credits', 2), 'Credits, 2 changes not saved', 'ADR 0301 item 6: give the count its accessible name.');
  assert.equal(changeCountName('General', 1), 'General, 1 change not saved', 'musicindex ADR 0113 R-UNDO-2: use the singular accessible name for one change.');
  assert.equal(changeCountForPaths(['image', 'rss_image/url', 'images'], { fields: ['image', 'rss_image/url'], new_entries: ['images/one'], removed_from: [] }), 3, 'ADR 0301 item 8: count each changed Artwork place once across its paths.');
});

test('client paths become indexed API paths (ADR 0301 item 3)', () => {
  const model = { items: [{ _cid: 'track-a', title: 'Song' }] };
  assert.equal(indexedPath('items/track-a/title', model), 'items/0/title', 'ADR 0301 item 3: send the changed place in the path form that the core gives.');
});

test('no UI module renders a pencil as the unsaved mark (ADR 0301 item 11)', async () => {
  const names = (await readdir(new URL('../ui/', import.meta.url))).filter((name) => name.endsWith('.js'));
  const sources = await Promise.all(names.map((name) => shownSource(name)));
  const mark = /aria-label=["']Not saved["'][^\n]*name=["']pencil["']|name=["']pencil["'][^\n]*aria-label=["']Not saved["']/;
  for (const [index, source] of sources.entries()) {
    assert.doesNotMatch(source, mark, `ADR 0301 item 11: ${names[index]} renders a pencil for an unsaved mark. Use the Undo button.`);
  }
});

test('a role change of a credit counts 1 (musicindex ADR 0113 R-UNDO-2 item 1, ADR 0301 item 8)', () => {
  const fix = 'The role menu has one Undo button for the role and the group. Map persons/{cid}/group to persons/{cid}/role in countedPlaces of crates/api/ui/changemark.js.';
  const places = { fields: ['persons/c1/role', 'persons/c1/group', 'items/t1/persons/c2/role', 'items/t1/persons/c2/group'], new_entries: [], removed_from: [] };
  assert.equal(changeCount('persons/c1', places), 1, fix);
  assert.equal(changeCount('items/t1', places), 1, fix);
  assert.equal(changeCount('persons/c1', { fields: ['persons/c1/group'], new_entries: [], removed_from: [] }), 1, fix);
  assert.equal(changeCountForPaths(['persons', 'items'], places), 2, fix);
});
