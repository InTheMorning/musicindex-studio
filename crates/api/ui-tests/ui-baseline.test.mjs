// The static check of the baseline list of musicindex ADR 0148 R-UICHECK-4 items 4 to 7:
// each entry has a check, a rule, an element and a cause, and each key is in the list
// one time. The walk of tools/drive-ui.mjs compares its gate findings with the list.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { baselineFindings, fitMessage } from '../../../tools/fit-check.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');

test('the baseline list of the UI checks has the correct form', () => {
  const list = JSON.parse(readFileSync(join(root, 'tools/ui-baseline.json'), 'utf8'));
  const faults = baselineFindings([], list).filter((f) => f.fault === 'baseline-format');
  assert.deepEqual(faults.map((f) => fitMessage(f)), []);
});
