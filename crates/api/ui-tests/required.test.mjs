import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { missingRequired, requiredError } from '../ui/required.js';
import { shownSource } from './shown.mjs';

const source = (path) => (path.endsWith('.js') ? shownSource(path.replace('../ui/', '')) : readFileSync(new URL(path, import.meta.url), 'utf8'));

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
  assert.doesNotMatch(field, /querySelectorAll/,
    'musicindex ADR 0111 R-REQUIRED-6: let each form own its submit state. Fix Field in app.js.');
});

const MODULES = ['app.js', 'editor.js', 'peoplepages.js', 'values.js', 'account.js', 'move.js', 'manualupload.js', 'signer.js', 'addfeeds.js', 'pickers.js'];

test('musicindex ADR 0120 R-REQUIRED-7: a form has no legend "* Required"', () => {
  for (const file of MODULES) {
    const text = source(`../ui/${file}`);
    assert.doesNotMatch(text, /RequiredLegend|required-legend|\* Required/,
      `musicindex ADR 0120 R-REQUIRED-7: a form has no legend "* Required". Remove RequiredLegend from ${file}. The red asterisk after each label stays.`);
  }
  assert.doesNotMatch(source('../ui/styles.css'), /required-legend/,
    'musicindex ADR 0120 R-REQUIRED-7: remove the .required-legend rules from styles.css.');
});

test('musicindex ADR 0120 R-REQUIRED-8: a press on the off button shows each missing field', () => {
  const app = source('../ui/app.js');
  const button = app.slice(app.indexOf('export function SubmitButton'), app.indexOf('export function SubmitButton') + 1200);
  assert.match(button, /aria-disabled=\$\{off && !busy \? 'true' : undefined\}/,
    'musicindex ADR 0120 R-REQUIRED-8 item 1: an off SubmitButton has aria-disabled="true". Fix SubmitButton in app.js.');
  assert.match(button, /disabled=\$\{busy \|\| undefined\}/,
    'musicindex ADR 0120 R-REQUIRED-8 item 1: only busy sets disabled, so the off button keeps the focus. Fix SubmitButton in app.js.');
  assert.match(button, /preventDefault\(\)[\s\S]*showMissing/,
    'musicindex ADR 0120 R-REQUIRED-8 item 2: a press on the off button runs no action and shows each missing field. Fix SubmitButton in app.js.');
  const show = app.slice(app.indexOf('export function showMissing'), app.indexOf('export function SubmitButton'));
  assert.match(show, /checkValidity\(\)[\s\S]*focus\(\)/,
    'musicindex ADR 0120 R-REQUIRED-8 item 2: showMissing marks each empty required field and moves the focus to the first. Fix showMissing in app.js.');
  const card = app.slice(app.indexOf('function ParentCard'), app.indexOf('function ParentSheet'));
  assert.match(card, /required value=\$\{card \?[\s\S]*data-focus="release-parent-select"[\s\S]*onInvalid=/,
    'musicindex ADR 0120 R-REQUIRED-8 (operator choice for finding 114): the artist page card is a required selection. Keep its hidden required input with data-focus and onInvalid in ParentCard.');
  assert.match(card, /missing-card[\s\S]*aria-invalid=\$\{missing[\s\S]*Select an artist page\./,
    'musicindex ADR 0120 R-REQUIRED-8 (operator choice for finding 114): a press with no artist page gives the card a red edge, aria-invalid on its button and the line "Select an artist page.". Fix ParentCard in app.js.');
  assert.match(show, /dataset\.focus/,
    'musicindex ADR 0120 R-REQUIRED-8: showMissing moves the focus to the control that a required selection names. Fix showMissing in app.js.');
  for (const name of ['export function Field', 'export function SecretField']) {
    const part = app.slice(app.indexOf(name), app.indexOf(name) + 1600);
    assert.match(part, /onInvalid = \(event\) => \{ event\.preventDefault\(\); setVisited\(true\)/,
      `musicindex ADR 0120 R-REQUIRED-8 item 2: ${name.split(' ').pop()} shows its red on the invalid event. Fix it in app.js.`);
  }
  for (const file of MODULES) {
    let text = source(`../ui/${file}`);
    if (file === 'app.js') text = text.replace(/export function SubmitButton[\s\S]*?\n\}\n/, '');
    assert.doesNotMatch(text, /<button[^>]*type="submit"/,
      `musicindex ADR 0120 R-REQUIRED-8 item 1: ${file} has a plain submit button. Use SubmitButton from app.js with off=\${…} for the condition and busy=\${…} for a running action.`);
  }
});

test('missing field styles follow musicindex ADR 0111', () => {
  const css = source('../ui/styles.css');
  assert.match(css, /\.field input\[aria-invalid="true"\][^{}]*\{ box-shadow: inset 0 0 0 2px var\(--error\); \}/,
    'musicindex ADR 0111 R-REQUIRED-6: show a 2 px red edge on a missing input. Fix styles.css.');
  assert.ok(css.indexOf('.field input[aria-invalid="true"]') > css.indexOf('.field.changed-field'),
    'musicindex ADR 0111 R-REQUIRED-6: put the red edge after the changed-field edge. Fix styles.css.');
});
