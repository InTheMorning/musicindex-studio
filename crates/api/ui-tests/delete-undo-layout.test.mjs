import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { shownSource } from './shown.mjs';

const source = (name) => shownSource(name);

test('ADR 0320 items 2 and 5: delete controls hide unavailable Redo and stay in the top row', async () => {
  const editor = await source('editor.js');
  const buttons = editor.slice(editor.indexOf('export function UndoButtons'), editor.indexOf('// The page takes undo keys'));
  assert.match(buttons, /hideRedo = false/, 'ADR 0320 item 2: keep the default Redo behavior of draft controls.');
  assert.match(buttons, /\(!hideRedo \|\| canRedo\) && html`<button[^>]+redo/,
    'ADR 0320 item 2: render Redo only when available if hideRedo is true.');
  const bar = editor.slice(editor.indexOf('export function DeleteUndoBar'), editor.indexOf('export function DeleteUndoLine'));
  assert.match(bar, /class="bar-undo"/, 'ADR 0320 item 5: give the delete controls the bar-undo class.');
  assert.doesNotMatch(bar, /draft-toolbar/, 'ADR 0320 item 5: remove draft-toolbar from the delete controls.');
  assert.match(bar, /<\$\{UndoButtons\} hideRedo=\$\{true\}/, 'ADR 0320 item 2: pass hideRedo to the delete undo buttons.');
  const app = await source('app.js');
  const catalogButtons = [...app.matchAll(/<\$\{UndoButtons\}[^\n]*canUndo=\$\{catalogUndo\.canUndo\}[^\n]*\/>/g)];
  assert.equal(catalogButtons.length, 3, 'ADR 0320 item 4: keep Catalog Undo on the three Catalog pages.');
  for (const [buttons] of catalogButtons) {
    assert.match(buttons, /hideRedo=\$\{true\}/, 'ADR 0320 item 4: pass hideRedo to each Catalog UndoButtons.');
  }
});

test('ADR 0320 item 6: each delete destination puts the status line first', async () => {
  const app = await source('app.js');
  const people = await source('peoplepages.js');
  for (const [text, section, page] of [
    [people.slice(people.indexOf('<${DeleteUndoBar}')), 'section', 'People'],
    [app.slice(app.indexOf('function OverviewPage')), 'releases overview', 'OverviewPage'],
  ]) {
    assert.match(text, new RegExp(`<section class="${section}">\\s*<\\$\\{DeleteUndoLine\\} />`),
      `ADR 0320 item 6: put DeleteUndoLine before the first content row of ${page}.`);
  }
  const editor = await source('editor.js');
  const line = editor.slice(editor.indexOf('export function DeleteUndoLine'), editor.indexOf('// ---- The editor pages'));
  assert.match(line, /role="status"/, 'ADR 0320 item 8: give the page line role="status".');
  assert.match(line, /if \(shown.current\) leaveLine\(\)/, 'ADR 0320 item 7: clear a shown line when its page closes.');
  assert.match(line, /}, \[\]\)/, 'ADR 0320 item 7: run the cleanup only when the page closes.');
});

test('ADR 0375 item 17. Welcome offers Undo after removal of the last feed.', async () => {
  const app = await source('app.js');
  const welcome = app.slice(app.indexOf('function WelcomePage('), app.indexOf('function WelcomeRow('));
  assert.match(welcome, /<\$\{Bar\}>[^\n]*<\$\{DeleteUndoBar\} \/>/,
    'ADR 0375 item 17. Put the Undo controls in the Welcome bar.');
  assert.match(welcome, /<section class="section welcome">\s*<\$\{DeleteUndoLine\} \/>/,
    'ADR 0375 item 17. Put the status first on Welcome.');
});
