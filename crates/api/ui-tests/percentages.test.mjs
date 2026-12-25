import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { percentages, percentText } from '../ui/recipients.js';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const copy = join(root, 'crates/api/ui-tests/vectors/percentages-cases.json');
const lib = join(root, '../musicindex-lib');
const recorded = '2034e2d05845453cfaaa64909cf7e6795dfe52b6';
const hash = '9f62fc053e4154fed4cb609ba0a08a809cb646800e67f719b72dab3dc2f03f31';
const vectors = JSON.parse(readFileSync(copy, 'utf8'));
const fix = 'musicindex ADR 0075 R-VALUE-5: copy the percentage cases again from the recorded musicindex-lib commit.';

test('percentages follows the shared cases', () => {
  for (const entry of vectors.percentages_cases) {
    const actual = percentages(entry.shares.map((split) => ({ split })));
    assert.equal(actual.length, entry.percentages.length, `${entry.name}: ${fix}`);
    entry.percentages.forEach((expected, i) => {
      const message = `musicindex ADR 0075 R-VALUE-5: ${entry.name}, recipient ${i}. Fix percentages in recipients.js.`;
      if (expected === null) assert.equal(actual[i], null, message);
      else assert.ok(Number.isFinite(actual[i]) && Math.abs(actual[i] - expected) <= 1e-9, message);
    });
  }
});

test('percentText follows the shared cases', () => {
  for (const { percent, text } of vectors.percent_text_cases) {
    assert.equal(percentText(percent), text, `musicindex ADR 0082 R-ROUTES-4 item 4: fix percentText for ${percent}.`);
  }
  assert.equal(percentText(1e-7), '0.0\u00a0%', 'musicindex ADR 0082 R-ROUTES-4: fix exponent text.');
  assert.equal(percentText(undefined), '—', 'musicindex ADR 0082 R-ROUTES-4: fix missing percentage text.');
});

test('the vectors copy has the recorded hash', () => {
  assert.equal(createHash('sha256').update(readFileSync(copy)).digest('hex'), hash, fix);
});

test('the vectors copy has the bytes of the musicindex-lib commit', (t) => {
  if (!existsSync(lib)) {
    t.skip('../musicindex-lib is not on this computer');
    return;
  }
  const original = execFileSync('git', ['-C', lib, 'show', `${recorded}:value/cases/percentages-cases.json`]);
  assert.ok(original.equals(readFileSync(copy)), fix);
});
