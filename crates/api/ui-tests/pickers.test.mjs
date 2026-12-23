// The rows of the pickers (ADR 0145).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';

const folder = new URL('../ui/', import.meta.url);

test('a PickFillRow with no selection is not a button, and no caller gives it an empty handler', () => {
  const fix = 'A row with no action must not be a button: a button that does nothing misleads a screen reader. Leave out `onSelect`, and PickFillRow gives a `div`.';
  const pickers = readFileSync(new URL('pickers.js', folder), 'utf8');
  const start = pickers.indexOf('export function PickFillRow(');
  const body = pickers.slice(start, pickers.indexOf('\n}\n', start));
  assert.match(body, /\$\{onSelect\s*\?\s*html`<button class="link-row" type="button"[^`]*`\s*:\s*html`<div class="link-row static">\$\{body\}<\/div>`\}/, fix);
  let rows = 0;
  for (const name of readdirSync(folder).filter((file) => file.endsWith('.js'))) {
    const source = readFileSync(new URL(name, folder), 'utf8');
    for (const row of source.matchAll(/<\$\{PickFillRow\}[\s\S]*?\/>/g)) {
      rows += 1;
      // An arrow function with an empty body, or a value that is no function.
      assert.doesNotMatch(row[0], /onSelect=\$\{\s*(?:(?:async\s*)?\([^)]*\)\s*=>\s*(?:\{\s*\}|undefined|null|void 0|false)|undefined|null|false|noop)\s*\}/, `${name}: ${fix}`);
    }
  }
  assert.ok(rows >= 2, 'The search pattern of this test found too few PickFillRow rows. Correct the pattern in this test.');
});
