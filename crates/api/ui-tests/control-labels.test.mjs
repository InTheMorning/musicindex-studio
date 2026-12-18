// The static check of the term list of musicindex ADR 0148 R-UICHECK-2 item 4: each
// entry has the correct form, and no label has two jobs. The walk of
// tools/drive-ui.mjs checks the control names of the pages and sheets against the list.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { termListFaults, fitMessage } from '../../../tools/fit-check.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');

test('the term list of the control labels has no fault', () => {
  const list = JSON.parse(readFileSync(join(root, 'tools/control-labels.json'), 'utf8'));
  const faults = termListFaults(list);
  assert.deepEqual(faults.map((f) => fitMessage(f, 0, 'tools/control-labels.json')), []);
});
