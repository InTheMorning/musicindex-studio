import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { changeCountLabel, changeCountName } from '../ui/changemark.js';

test('a Settings tab shows its changed count and accessible name (ADR 0301 items 7 and 10)', () => {
  assert.equal(changeCountLabel('General', 2), 'General (2)',
    'ADR 0301 item 7: show the count after a changed Settings tab label. Use changeCountLabel.');
  assert.equal(changeCountName('General', 2), 'General, 2 changes not saved',
    'musicindex ADR 0113 R-UNDO-2: name the tab and its changed count. Use changeCountName.');
});

test('a Settings Undo restores the saved value in the page without an API call (ADR 0301 item 10)', async () => {
  const source = await readFile(new URL('../ui/app.js', import.meta.url), 'utf8');
  assert.match(source, /function SettingsUndo\([\s\S]*?onUndo\(\);[\s\S]*?document\.getElementById\(button\.target\)\?\.focus\(\);/,
    'ADR 0301 item 10: Settings Undo runs a local restore and returns focus to its field. Fix SettingsUndo in crates/api/ui/app.js.');
  assert.match(source, /onUndo=\$\{\(\) => \{ setRelay\(saved\); draft\('nostr', saved, saved\); \}\}/,
    'ADR 0301 item 10: a setting Undo puts the saved value back into the page without a request. Fix the Settings field callback in crates/api/ui/app.js.');
});
