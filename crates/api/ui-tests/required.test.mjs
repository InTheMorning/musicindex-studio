import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { missingRequired, requiredError } from '../ui/required.js';

const source = (path) => readFileSync(new URL(path, import.meta.url), 'utf8');

test('required state and error text follow musicindex ADR 0111 R-REQUIRED-6', () => {
  assert.equal(missingRequired('', false), false,
    'musicindex ADR 0111 R-REQUIRED-6: keep a new empty field clear. Fix required.js.');
  assert.equal(missingRequired('', true), true,
    'musicindex ADR 0111 R-REQUIRED-6: show an empty field after focus leaves it. Fix required.js.');
  assert.equal(missingRequired('value', true), false,
    'musicindex ADR 0111 R-REQUIRED-6: clear the missing state when a field gets a value. Fix required.js.');
  assert.equal(requiredError('Name'), 'Add a name.',
    'musicindex ADR 0111 R-REQUIRED-6: use “a” before a consonant sound. Fix requiredError in required.js.');
  assert.equal(requiredError('Access key ID'), 'Add an access key ID.',
    'musicindex ADR 0111 R-REQUIRED-6: use “an” before a vowel sound. Fix requiredError in required.js.');
  assert.equal(requiredError(null), 'Add a value.',
    'musicindex ADR 0111 R-REQUIRED-6: use the fallback for a non-text label. Fix requiredError in required.js.');
});

test('required field components provide marks and an accessible required state', () => {
  const app = source('../ui/app.js');
  const field = app.slice(app.indexOf('export function Field'), app.indexOf('// A search input'));
  const secret = app.slice(app.indexOf('export function SecretField'), app.indexOf('// A display of a value'));
  assert.match(field, /required && mark[\s\S]*required-mark[\s\S]*aria-hidden/,
    'musicindex ADR 0111 R-REQUIRED-1: mark required Field labels when mark is on. Fix Field in app.js.');
  assert.match(field, /required: required \|\| undefined/,
    'musicindex ADR 0111 R-REQUIRED-3: expose the required state to assistive technology. Fix Field in app.js.');
  assert.match(secret, /required && mark[\s\S]*required-mark[\s\S]*aria-hidden/,
    'musicindex ADR 0111 R-REQUIRED-1: mark required SecretField labels when mark is on. Fix SecretField in app.js.');
  assert.match(app, /export function RequiredLegend[\s\S]*required-legend[\s\S]*required-mark[\s\S]*aria-hidden/,
    'musicindex ADR 0111 R-REQUIRED-2: render the legend as a component. Fix RequiredLegend in app.js.');
  assert.doesNotMatch(field, /querySelectorAll/,
    'musicindex ADR 0111 R-REQUIRED-6: let each form own its submit state. Fix Field in app.js.');
});

test('forms render legends and single-field forms can hide the mark', () => {
  for (const file of ['app.js', 'editor.js', 'peoplepages.js', 'values.js']) {
    const text = source(`../ui/${file}`);
    const rendersRequiredField = /<\$\{(?:Field|TextField|SecretField|DateTimeField)[^`]*\brequired/.test(text);
    if (rendersRequiredField) {
      assert.match(text, /RequiredLegend/,
        `musicindex ADR 0111 R-REQUIRED-2: render RequiredLegend in ${file}. Fix the form in that module.`);
    }
  }
  for (const file of ['account.js', 'move.js', 'manualupload.js']) {
    const text = source(`../ui/${file}`);
    const rendersRequiredField = /<\$\{(?:Field|TextField|SecretField|DateTimeField)[^`]*\brequired/.test(text);
    if (rendersRequiredField) {
      assert.match(text, /RequiredLegend/,
        `musicindex ADR 0111 R-REQUIRED-2: render RequiredLegend in ${file}. Fix the form in that module.`);
    }
  }
});

test('required legend and missing field styles follow musicindex ADR 0111', () => {
  const css = source('../ui/styles.css');
  assert.doesNotMatch(css, /required[^{}]*::before|::before[^{}]*required/i,
    'musicindex ADR 0111 R-REQUIRED-2: render the legend in the form, not with a pseudo-element. Fix styles.css.');
  assert.match(css, /\.field input\[aria-invalid="true"\][^{}]*\{ box-shadow: inset 0 0 0 2px var\(--error\); \}/,
    'musicindex ADR 0111 R-REQUIRED-6: show a 2 px red edge on a missing input. Fix styles.css.');
  assert.ok(css.indexOf('.field input[aria-invalid="true"]') > css.indexOf('.field.changed-field'),
    'musicindex ADR 0111 R-REQUIRED-6: put the red edge after the changed-field edge. Fix styles.css.');
});
