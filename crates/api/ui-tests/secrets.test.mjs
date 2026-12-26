// A secret value stays hidden until the user shows it (ADR 0078). Each test
// reads the UI modules as text.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { shownSource } from './shown.mjs';
import { t } from '../ui/text.js';

const uiDir = new URL('../ui/', import.meta.url);
const sources = readdirSync(uiDir)
  .filter((name) => name.endsWith('.js'))
  .map((name) => ({ name, text: shownSource(name) }));

const FIX = 'Make the field with SecretField, SecretInput or SecretText of app.js.';

// The words of a label or an ID that name a secret value.
const SECRET_WORDS = /passphrase|password|secret|private key|recovery key|access key|token|nsec/i;

test('no module makes a password field of its own', () => {
  for (const { name, text } of sources) {
    assert.ok(!/type="password"/.test(text),
      `ADR 0078 item 3: ${name} makes a password field with no eye button. ${FIX}`);
  }
});

test('no Field has the label of a secret value', () => {
  for (const { name, text } of sources) {
    for (const match of text.matchAll(/<\$\{Field\}[^>]*?\slabel=(?:"([^"]*)"|\$\{`([^`]*)`\})/g)) {
      const label = match[1] ?? match[2];
      assert.ok(!SECRET_WORDS.test(label),
        `ADR 0078 item 7: ${name} shows "${label}" in a Field with no eye button. ${FIX}`);
    }
  }
});

test('each known secret value uses a secret component', () => {
  const app = sources.find((s) => s.name === 'app.js').text;
  const ids = ['passphrase', 'confirm', '${`${idPrefix}-key`}', '${`${idPrefix}-passphrase`}',
    '${`${idPrefix}-password`}', '${`${idPrefix}-secret`}', '${fieldId}', 'app-pairing-text', 'sign-in-passphrase',
    'recovery-key', 'recovery-key-shown', 'add-method-passphrase', 'sign-up-passphrase',
    'unlock-sheet-passphrase'];
  for (const id of ids) {
    const quoted = id.startsWith('$') ? id : `"${id}"`;
    const tag = new RegExp(`<\\$\\{Secret(Field|Input|Text)\\} id=${quoted.replace(/[$`{}]/g, '\\$&')}[\\s/>]`);
    assert.match(app, tag, `ADR 0078 item 2: the secret value with the ID ${id} is not hidden. ${FIX}`);
  }
});

test('the passphrase meter shows the API warning and suggestions', async () => {
  const { strengthAdvice } = await import('../ui/account.js');
  assert.deepEqual(strengthAdvice({ warning: 'Common phrase', suggestions: ['Add another word'] }),
    ['Common phrase', 'Add another word']);
  assert.deepEqual(strengthAdvice({ warning: null, suggestions: [] }), []);
  const app = sources.find(({ name }) => name === 'app.js').text;
  assert.match(app.slice(app.indexOf('function Meter('), app.indexOf('function passphraseError(')), /strengthAdvice\(strength\)/);
});

test('the copy control gets the recovery key while the display stays masked', () => {
  const app = sources.find(({ name }) => name === 'app.js').text;
  const display = app.slice(app.indexOf('function SecretText('), app.indexOf('function FailedLine('));
  assert.match(display, /shown \? value : '•'\.repeat/);
  assert.match(display, /<\$\{CopyButton\} text=\$\{value\} label=\$\{t\('app-secret-name', \{ secret \}\)\}/);
});

// The name of the eye button comes from a code. A code that a message does
// not have would give the name of the passphrase.
test('each secret component gives a code that the three name messages have', () => {
  const app = readFileSync(new URL('app.js', uiDir), 'utf8');
  const tags = app.match(/<\$\{Secret(Field|Input|Text)\} [^\n]*/g);
  const codes = new Set();
  for (const tag of tags) {
    const value = tag.match(/ secret=(?:"([a-z_]+)"|\$\{mode === 'recovery' \? '([a-z_]+)' : '([a-z_]+)'\})/);
    assert.ok(value || /secret=\$\{secret\}/.test(tag), `ADR 0078 item 3: give a secret code to ${tag}. Fix app.js.`);
    for (const code of value?.slice(1) ?? []) if (code) codes.add(code);
  }
  for (const code of codes) {
    for (const key of ['app-show-secret', 'app-hide-secret', 'app-secret-name']) {
      if (code === 'passphrase') continue;
      assert.notEqual(t(key, { secret: code }), t(key, { secret: 'passphrase' }),
        `ADR 0078 item 3: the message ${key} in texts/en.ftl has no text for the code ${code}.`);
    }
  }
});
