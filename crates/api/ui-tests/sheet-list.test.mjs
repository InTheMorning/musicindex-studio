// Each component that opens a dialog has an entry in tools/sheets.json, so that
// the sheet walk checks its fit (ADR 0214 item 5, ADR 0329, musicindex ADR 0077
// R-SHEET-2).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';

const uiDir = new URL('../ui/', import.meta.url);
const list = JSON.parse(readFileSync(new URL('../../../tools/sheets.json', import.meta.url), 'utf8'));

// A component is a top-level function with a name that starts with a capital
// letter. It opens a dialog when its body, up to the next top-level function,
// has a `<dialog` element.
function dialogComponents() {
  const out = [];
  for (const file of readdirSync(uiDir).filter((name) => name.endsWith('.js')).sort()) {
    const text = readFileSync(new URL(file, uiDir), 'utf8');
    const starts = [...text.matchAll(/^(?:export )?(?:async )?function ([A-Za-z0-9_]+)/gm)];
    starts.forEach((match, index) => {
      const body = text.slice(match.index, starts[index + 1]?.index ?? text.length);
      if (/^[A-Z]/.test(match[1]) && /<dialog\b/.test(body)) out.push({ file, name: match[1] });
    });
  }
  return out;
}

test('the scan finds the dialog components', () => {
  const names = dialogComponents().map((component) => component.name);
  for (const name of ['ReviewSheet', 'ParentSheet', 'FeedConnectedApps']) {
    assert.ok(names.includes(name), `the scan of crates/api/ui/*.js does not find ${name}. Correct dialogComponents() in this test.`);
  }
});

test('each component that opens a dialog has an entry in tools/sheets.json', () => {
  const named = (component) => list.sheets.some((entry) => entry.source.startsWith(`${component.file} `)
    && new RegExp(`\\b${component.name}\\b`).test(entry.source));
  const missing = dialogComponents().filter((component) => !named(component)).map((component) => `${component.file} ${component.name}`);
  assert.deepEqual(missing, [], `ADR 0214 item 5 and ADR 0329: no entry in tools/sheets.json for ${missing.join(', ')}. `
    + 'Add an entry with the source "FILE.js COMPONENT" and the drive-ui steps that open the dialog, then run the sheet walk at 390 px and 761 px.');
});

test('each entry of tools/sheets.json has a name, a source and open steps', () => {
  const names = new Set();
  for (const entry of list.sheets) {
    assert.ok(entry.name && !names.has(entry.name), `ADR 0214 item 5: the name "${entry.name}" in tools/sheets.json is empty or not unique.`);
    names.add(entry.name);
    assert.match(entry.source || '', /^[a-z0-9]+\.js /, `ADR 0214 item 5: the entry "${entry.name}" in tools/sheets.json has no source "FILE.js COMPONENT".`);
    assert.ok(Array.isArray(entry.open) && entry.open.length > 0, `ADR 0214 item 5: the entry "${entry.name}" in tools/sheets.json has no "open" steps.`);
  }
});

test('each entry of tools/sheets.json with no panel has a title', () => {
  const missing = list.sheets.filter((entry) => !entry.panel && !entry.title?.trim()).map((entry) => entry.name);
  assert.deepEqual(missing, [], `ADR 0376 item 150: no "title" in tools/sheets.json for ${missing.join(', ')}. `
    + 'Add the start of the title that the sheet shows. Without it, a different open dialog can pass for the sheet.');
});
