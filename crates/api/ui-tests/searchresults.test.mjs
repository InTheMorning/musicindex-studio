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

test('FindForm uses the shared search results and its own empty text', async () => {
  const source = await readFile(new URL('../ui/peoplepages.js', import.meta.url), 'utf8');
  const form = source.slice(source.indexOf('function FindForm(')).split('\n}\n')[0];
  assert.match(form, /<\$\{SearchResults\}[^>]*emptyText=\$\{FIND_EMPTY\}/);
  assert.doesNotMatch(form, /lookupGroups\(|<\$\{LookupRow\}/);
});

test('each search input has the button "Clear" of musicindex ADR 0026 R-SEARCH-1 item 1', async () => {
  const folder = new URL('../ui/', import.meta.url);
  const app = await readFile(new URL('app.js', folder), 'utf8');
  const start = app.indexOf('export function SearchInput(');
  const body = app.slice(start, app.indexOf('\n}\n', start));
  assert.match(body, /<button type="button" class="search-clear" aria-label="Clear" title="Clear"/,
    'musicindex ADR 0026 R-SEARCH-1 item 1: a search field has a clear button with the accessible name "Clear". Give SearchInput in app.js that button.');
  assert.match(body, /<\$\{Icon\} name="x" \/>/,
    'musicindex ADR 0026 R-SEARCH-1 item 1: the clear button has the Lucide `x` icon. Use the icon `x` in SearchInput.');
  assert.match(app, /\n {2}x: \(\) => html`<path d="M18 6 6 18" \/><path d="m6 6 12 12" \/>`/,
    'musicindex ADR 0022: the icon `x` of ICONS in app.js is icons/lucide/x.svg of musicindex-assets.');
  // No module makes a search input of its own, so each one has the button.
  for (const name of (await readdir(folder)).filter((file) => file.endsWith('.js'))) {
    const source = name === 'app.js' ? app.replace(body, '') : await readFile(new URL(name, folder), 'utf8');
    assert.doesNotMatch(source, /<input[^>]*type="search"/,
      `musicindex ADR 0026 R-SEARCH-1 item 1: ${name} has a search input of its own. Use SearchInput or a Field with type="search".`);
  }
  const styles = await readFile(new URL('styles.css', folder), 'utf8');
  assert.match(styles, /input\[type="search"\]::-webkit-search-cancel-button \{ display: none; \}/,
    'musicindex ADR 0026 R-SEARCH-1 item 1: the cancel button of the browser has no name. Hide it in styles.css, because SearchInput has the button "Clear".');
});

test('feed searches use the completed query and field list for empty results', async () => {
  for (const [file, name] of [['app.js', 'FindFeeds'], ['editor.js', 'PlaylistPickerSheet']]) {
    const source = await readFile(new URL(`../ui/${file}`, import.meta.url), 'utf8');
    const form = source.slice(source.indexOf(`function ${name}(`)).split('\n}\n')[0];
    assert.match(form, /searchedFor/);
    assert.match(form, /listOpen=\$\{fields.open\}/);
  }
  const { showFindEmpty } = await import('../ui/people.js');
  const result = { rows: [], searched: true, searchedFor: 'old' };
  assert.equal(showFindEmpty({ ...result, query: 'new' }), false);
  assert.equal(showFindEmpty({ ...result, query: 'old', listOpen: true }), false);
  assert.equal(showFindEmpty({ ...result, query: 'old' }), true);
});
