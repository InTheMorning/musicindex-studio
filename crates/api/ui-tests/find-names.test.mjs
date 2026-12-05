import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { findLabel } from '../ui/addfeeds.js';
import { findPageButton } from '../ui/people.js';

const uiDir = new URL('../ui/', import.meta.url);

test('the UI uses job names for its Music Index search actions', () => {
  for (const file of readdirSync(uiDir).filter((name) => name.endsWith('.js'))) {
    const source = readFileSync(new URL(file, uiDir), 'utf8');
    assert.doesNotMatch(source, /Find on Music Index/,
      `Finding 96, task 289: use the name of the job from the table of task 289 in ${file}.`);
  }
});

test('add forms give each search its button label and sheet title', () => {
  assert.deepEqual(findLabel('album', null, true), { button: 'Find a Release to Copy', title: 'Find a release to copy' });
  assert.deepEqual(findLabel('publisher', 'artist'), { button: 'Find an Artist Page', title: 'Find an artist page' });
  assert.deepEqual(findLabel('publisher', 'label'), { button: 'Find a Label Page', title: 'Find a label page' });
  assert.deepEqual(findLabel('publisher', 'hosting'), { button: 'Find a Publisher Page', title: 'Find a publisher page' });
  assert.deepEqual(findLabel('publisher', null), { button: 'Find an Artist or Label Page', title: 'Find an artist or label page' });
  assert.deepEqual(findLabel('show'), { button: 'Find a Show to Copy', title: 'Find a show to copy' });
  assert.deepEqual(findLabel('playlist'), { button: 'Find a Playlist to Copy', title: 'Find a playlist to copy' });
});

test('the new page button names its person and keeps the linked-page action', () => {
  assert.deepEqual(findPageButton({ role: 'Artist', members: [] }, [], 'Ada'),
    { label: 'Find a Page for Ada', inRoleLine: false });
  assert.deepEqual(findPageButton({ role: '', members: [{ id: 1 }] }, [], 'Ada'),
    { label: 'Find Another Page', inRoleLine: true });
});

test('each add-form search sheet caller gives a title', () => {
  const files = ['app.js', 'editor.js', 'peoplepages.js', 'values.js'];
  for (const file of files) {
    const source = readFileSync(new URL(file, uiDir), 'utf8');
    for (const match of source.matchAll(/<\$\{FindOneSheet\}([^\n]*)/g)) {
      assert.match(match[1], /\btitle=/, `Finding 96, task 289: give each FindOneSheet a title in ${file}.`);
    }
  }
});

