import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';
import { compareKeys, foldMatchText, headingLetter, orderKey, sortKey } from '../ui/name-keys.mjs';

const recorded = 'f8c8d8d45278fa0c34d774a8bc2c5073e7676b23';
const lib = fileURLToPath(new URL('../../../../musicindex-lib/', import.meta.url));
const copies = [
  ['../ui/name-keys.mjs', 'search/web/name-keys.mjs', '7dfa95a56ea1ed53f4296b4193102497dfdbadbc2d740f7384c1ef61f2f60586'],
  ['./vectors/name-keys-cases.json', 'search/cases/name-keys-cases.json', '06ef959b77637c1d904986fc539bdfbc33932d6d06deeddd537027724b27c3a3'],
  ['./vectors/order-key-vectors.json', 'search/cases/order-key-vectors.json', 'c18ad74decd5ac063c88236e3a3f49faf8f6cc63d2325ac2c9719d5bdd0b4fa7'],
];
const readCopy = (path) => readFileSync(new URL(path, import.meta.url));

test('the recorded commit is the pin of musicindex-search', () => {
  const cargo = readCopy('../../core/Cargo.toml').toString('utf8');
  const pin = cargo.match(/^musicindex-search = .*rev = "([0-9a-f]+)"/m)?.[1];
  assert.equal(recorded, pin);
});

test('the name key copies have the recorded hashes', () => {
  for (const [path, , hash] of copies) {
    assert.equal(createHash('sha256').update(readCopy(path)).digest('hex'), hash, path);
  }
});

test('the name key copies have the bytes of the pinned commit', (t) => {
  if (!existsSync(new URL('../../../../musicindex-lib/.git', import.meta.url))) {
    t.skip('../musicindex-lib is absent');
    return;
  }
  for (const [path, original] of copies) {
    const bytes = execFileSync('git', ['-C', lib, 'show', `${recorded}:${original}`]);
    assert.ok(readCopy(path).equals(bytes), path);
  }
});

const {
  fold_match_cases: foldMatchCases,
  heading_cases: headingCases,
  sequence_cases: sequenceCases,
} = JSON.parse(readCopy('./vectors/name-keys-cases.json'));
const { vectors } = JSON.parse(readCopy('./vectors/order-key-vectors.json'));

test('the module gives each sort key and order key', () => {
  assert.ok(vectors.length > 0);
  for (const { note, input, sort_key: sort, order_key: order } of vectors) {
    assert.equal(sortKey(input), sort, note);
    assert.equal(orderKey(input), order, note);
  }
});

test('the module gives each match form', () => {
  assert.ok(foldMatchCases.length > 0);
  for (const { name, text, expected } of foldMatchCases) {
    assert.equal(foldMatchText(text), expected, name);
  }
});

test('the module gives each heading', () => {
  assert.ok(headingCases.length > 0);
  for (const { name, text, expected } of headingCases) {
    assert.equal(headingLetter(orderKey(text)), expected, name);
  }
});

test('the module gives each name sequence', () => {
  assert.ok(sequenceCases.length > 0);
  for (const { name, names, expected } of sequenceCases) {
    const sorted = [...names].sort((a, b) => compareKeys(orderKey(a), orderKey(b)) || compareKeys(a, b));
    assert.deepEqual(sorted, expected, name);
  }
});
