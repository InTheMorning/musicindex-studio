// ADR 0223 items 10 and 12: the option "From the tracks" and the button "Choose Folder…" of the first-run library sheet.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { releaseKindOptions } from '../ui/addfeeds.js';

test('the option From the tracks names the kind that the tracks give', () => {
  const owner = 'ADR 0223 item 12: the option shows its kind. Fix releaseKindOptions in crates/api/ui/addfeeds.js.';
  assert.equal(releaseKindOptions('single', 1)[0][1], 'From the tracks (Single)', owner);
  assert.equal(releaseKindOptions('album', 0)[0][1], 'From the tracks (no tracks yet)', owner);
  assert.equal(releaseKindOptions('album', 2)[0][1], 'From the tracks (Album)', owner);
  assert.equal(releaseKindOptions(null, null)[0][1], 'From the tracks', owner);
  assert.deepEqual(releaseKindOptions('single', 1).slice(1).map((o) => o[0]), ['album', 'ep', 'single'], owner);
  // The option names the kind of the tracks, also when the user selected a kind.
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  assert.ok(editor.includes('options=${releaseKindOptions(feed.kind_from_tracks, feed.track_count)}'),
    'ADR 0256 item 12: the menu "Kind" reads kind_from_tracks, not kind_shown. Fix ReleaseKind in crates/api/ui/editor.js.');
});

test('the library sheet has the button Choose Folder and its route', () => {
  const owner = 'ADR 0223 item 10: the first-run sheet has Choose Folder. Fix LibrarySheet in crates/api/ui/app.js.';
  const source = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  const start = source.indexOf('function LibrarySheet');
  const sheet = source.slice(start, source.indexOf('\nfunction ', start + 10));
  assert.ok(sheet.includes('Choose Folder…'), owner);
  assert.ok(sheet.includes('/choose-folder'), owner);
});
