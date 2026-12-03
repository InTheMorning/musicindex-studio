import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readdir, readFile } from 'node:fs/promises';

// UI finding 89: each module that sends a Music Index search shows its hits
// with SearchResults, so that each result row has its cover and its artist.
const SEARCH = /['"`]\/musicindex\/search|['"`]\/search\?q=/;

test('each module that sends a Music Index search renders the hits with SearchResults (ADR 0123, UI finding 89)', async () => {
  const folder = new URL('../ui/', import.meta.url);
  const names = (await readdir(folder)).filter((name) => name.endsWith('.js'));
  const searching = [];
  for (const name of names) {
    const source = await readFile(new URL(name, folder), 'utf8');
    if (!SEARCH.test(source)) continue;
    searching.push(name);
    assert.match(source, /<\$\{SearchResults\}/,
      `ADR 0123 and UI finding 89: ${name} sends a Music Index search and does not render SearchResults. Render the hits with SearchResults from pickers.js.`);
  }
  assert.ok(searching.length >= 3, 'The search pattern of this test found too few modules. Correct SEARCH in this test.');
});
