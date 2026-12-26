// The text module and the guard of the text files (musicindex ADR 0162).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { TEXT_FILES, filesOf, listText, nameList, pageLanguage, setTexts, t, textLanguage, tNodes } from '../ui/text.js';

const UI = new URL('../ui/', import.meta.url);
const read = (path) => readFileSync(new URL(path, UI), 'utf8');
const keysOf = (source) => [...source.matchAll(/^([a-zA-Z][\w-]*) *=/gm)].map((match) => match[1]);
const fail = (error) => { throw error; };
const withTexts = (tag, sources, run) => {
  setTexts(tag, sources, fail);
  try { run(); } finally { setTexts('en', [['en', read('texts/en.ftl')]], fail); }
};

test('the page language is the first language of the browser with a text file, with its region', () => {
  assert.equal(pageLanguage(['de-DE', 'en-GB', 'en']), 'en-GB');
  assert.equal(pageLanguage(['fr-ca', 'en'], ['en', 'fr']), 'fr-CA');
  assert.equal(pageLanguage(['de']), 'en');
  assert.equal(pageLanguage(['not_a_tag', '']), 'en');
  assert.equal(pageLanguage([]), 'en');
});

test('a text comes from the region, then from the language, then from English', () => {
  const files = ['en', 'fr', 'fr-CA'];
  assert.deepEqual(filesOf('fr-CA', files), ['fr-CA', 'fr', 'en']);
  assert.deepEqual(filesOf('fr-BE', files), ['fr', 'en']);
  assert.deepEqual(filesOf('en-US', files), ['en']);
  withTexts('fr-CA', [['fr-CA', 'one = a'], ['fr', 'one = b\ntwo = c'], ['en', 'one = d\ntwo = e\nthree = f']], () => {
    assert.deepEqual([t('one'), t('two'), t('three')], ['a', 'c', 'f']);
    assert.equal(textLanguage(), 'fr-CA');
  });
});

test('the plural and the number follow the language, and French has the singular for 0', () => {
  const plural = (one, other) => `files = { $count ->\n    [one] { $count } ${one}\n   *[other] { $count } ${other}\n }`;
  withTexts('en-US', [['en', plural('file', 'files')]], () => {
    assert.deepEqual([0, 1, 2, 1000].map((count) => t('files', { count })), ['0 files', '1 file', '2 files', '1,000 files']);
  });
  withTexts('fr', [['fr', plural('fichier', 'fichiers')], ['en', plural('file', 'files')]], () => {
    assert.deepEqual([0, 1, 2].map((count) => t('files', { count })), ['0 fichier', '1 fichier', '2 fichiers']);
  });
});

test('a message with an element gives its parts, and a value never makes an element', () => {
  withTexts('en', [['en', 'guide = Read <link>the guide of { $title }</link> now.']], () => {
    assert.deepEqual(tNodes('guide', { link: (words) => ({ words }) }, { title: '<link>A</link>' }),
      ['Read ', { words: 'the guide of <link>A</link>' }, ' now.']);
    assert.throws(() => tNodes('guide', {}, { title: 'A' }), /<link>/);
  });
});

test('a list of texts and a list of names follow the language', () => {
  withTexts('en-US', [['en', '']], () => {
    assert.equal(listText(['A', 'B', 'C']), 'A, B, and C');
    assert.deepEqual([[], ['A'], ['A', 'B'], ['A', 'B', 'C']].map(nameList), ['', 'A', 'A and B', 'A, B and C']);
  });
  withTexts('fr', [['fr', '']], () => assert.equal(nameList(['A', 'B', 'C']), 'A, B et C'));
});

test('a message with a different message gives it the same values', () => {
  assert.equal(t('role-word', { role: 'hosting' }), 'Publisher');
  assert.deepEqual(['artist', 'author', 'label'].map((role) => t('role-noun-a', { role })), ['an artist', 'an author', 'a label']);
  withTexts('en', [['en', 'noun = { $role ->\n    [label] label\n   *[artist] artist\n }\nmake = Make a { noun } page']], () => {
    assert.equal(t('make', { role: 'label' }), 'Make a label page');
  });
});

test('an absent key and an absent value are errors', () => {
  withTexts('en', [['en', 'name = { $title }']], () => {
    assert.throws(() => t('absent'), /R-LANG-8.*`absent`/);
    assert.throws(() => t('name'), /`name`.*title/);
  });
});

// --- The guard of the files -------------------------------------------------

const english = read('texts/en.ftl');

test('Fluent reads each message of each text file, and each key occurs one time', () => {
  assert.deepEqual(readdirSync(new URL('texts/', UI)).sort(), TEXT_FILES.map((tag) => `${tag}.ftl`).sort(),
    'ADR 0162 R-LANG-8: TEXT_FILES in text.js names each file of ui/texts/.');
  for (const tag of TEXT_FILES) {
    const keys = keysOf(read(`texts/${tag}.ftl`));
    const twice = keys.filter((key, index) => keys.indexOf(key) !== index);
    assert.deepEqual(twice, [], `ADR 0162 R-LANG-8: texts/${tag}.ftl has a key two times. Remove one.`);
    // Fluent omits an entry with a syntax error and gives no message.
    withTexts(tag, [[tag, read(`texts/${tag}.ftl`)]], () => {
      for (const key of keys) {
        try { t(key); } catch (error) {
          assert.doesNotMatch(error.message, /has no text/, `ADR 0162 R-LANG-8: Fluent cannot read \`${key}\` in texts/${tag}.ftl. Correct its syntax.`);
        }
      }
    });
  }
});

test('each language file has each English key', () => {
  const source = keysOf(english);
  for (const tag of TEXT_FILES.filter((name) => name !== 'en')) {
    const keys = keysOf(read(`texts/${tag}.ftl`));
    // A region file holds only the differences from its language.
    const base = tag.includes('-') ? keysOf(read(`texts/${tag.split('-')[0]}.ftl`)) : source;
    const absent = tag.includes('-') ? [] : source.filter((key) => !keys.includes(key));
    assert.deepEqual(absent, [], `ADR 0162 R-LANG-8: \`${tag}\` has no text for these keys. Add them to texts/${tag}.ftl.`);
    assert.deepEqual(keys.filter((key) => !base.includes(key)), [],
      `ADR 0162 R-LANG-8: \`${tag}\` has keys that its source file does not have. Remove them or add them to the source.`);
  }
});

test('the UI code uses each English key, and each key of the code has an English text', () => {
  const used = new Set();
  for (const file of readdirSync(UI).filter((name) => /\.m?js$/.test(name) && name !== 'text.js')) {
    const code = read(file);
    if (!/from '\.\/text\.js'/.test(code)) continue;
    for (const [call, , key] of code.matchAll(/(?<![\w.$])t(Nodes)?\((?:\s*'([\w-]+)'(?=\s*[,)]))?/g)) {
      assert.ok(key, `ADR 0162 R-LANG-8: ${file} has the call \`${call}\` with a computed key. Give each key as a text in quotes, so this guard finds it.`);
      used.add(key);
    }
    assert.doesNotMatch(code, /(?<![\w.$])t =>|\((?:[^()]*, *)?t(?: *,[^()]*)?\) *(?:=>|\{)|\b(?:const|let|var|function) t\b/,
      `ADR 0162: ${file} has a local name \`t\`, which hides the text function. Use a different name.`);
  }
  // A message can use a different message, such as `{ role-noun }`.
  for (const [, key] of english.matchAll(/\{ ([a-z][\w-]*) \}/g)) used.add(key);
  const keys = keysOf(english);
  assert.deepEqual([...used].filter((key) => !keys.includes(key)), [], 'ADR 0162 R-LANG-8: `en` has no text for these keys. Add them to texts/en.ftl.');
  assert.deepEqual(keys.filter((key) => !used.has(key)), [], 'ADR 0162 R-LANG-8: no UI file uses these keys. Remove them from texts/en.ftl.');
});

test('the message of a failed text load is not a text of the file', () => {
  const caught = read('app.js').match(/\nasync function start\(\) \{[\s\S]*?catch \(error\) \{([\s\S]*?)\n {4}return;\n/)?.[1];
  assert.ok(caught?.includes('Studio could not load its texts.') && !/\bt\('/.test(caught),
    'ADR 0162 R-LANG-8: the page has no texts after a failed load. Keep the English message in `start` of app.js.');
});
