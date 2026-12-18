// The guard of musicindex ADR 0065 R-FIT-5 item 3 and musicindex ADR 0148 R-UICHECK-1
// item 4 and R-UICHECK-3 item 4. Each file below is a copy of a musicindex-lib file at
// one commit. The test compares the bytes of each copy with its recorded hash. When
// ../musicindex-lib is on this computer, the test also compares the bytes with the
// file at that commit.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const lib = join(root, '../musicindex-lib');
const commit = '2cc3a9c';
const copies = [
  {
    copy: 'tools/fit-check.mjs',
    source: 'fit/web/fit-check.mjs',
    sha256: 'b6176a76907fb84391da8916037b2e67ab318c497978b5dab3b5c72d51d91fcb',
    rule: 'musicindex ADR 0065 R-FIT-5 item 3 and ADR 0148 R-UICHECK-1 item 4',
  },
  {
    copy: 'tools/vendor/axe-core/axe.min.js',
    source: 'fit/vendor/axe-core/axe.min.js',
    sha256: '29348999450cdf2849a8e70b7912fc2da85a849da39c0d0d5394f51d4a9ed95c',
    rule: 'musicindex ADR 0148 R-UICHECK-3 item 4',
  },
];
const fix = ({ copy, source, rule }) => `${rule}: ${copy} must have the bytes of ${source} at musicindex-lib commit ${commit}.\n`
  + 'Do not change the copy. Change the file in musicindex-lib, then copy it again and record the new commit and hash in this test.';

for (const entry of copies) {
  test(`${entry.copy} has the bytes of the recorded hash`, () => {
    const hash = createHash('sha256').update(readFileSync(join(root, entry.copy))).digest('hex');
    assert.equal(hash, entry.sha256, fix(entry));
  });

  test(`${entry.copy} has the bytes of the musicindex-lib commit`, (t) => {
    if (!existsSync(join(lib, '.git'))) {
      t.skip('../musicindex-lib is not on this computer');
      return;
    }
    const original = execFileSync('git', ['-C', lib, 'show', `${commit}:${entry.source}`]);
    assert.ok(original.equals(readFileSync(join(root, entry.copy))), fix(entry));
  });
}
