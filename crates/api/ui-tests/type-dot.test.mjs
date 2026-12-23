// The type dot and the entity colors (musicindex ADR 0032 R-DOT-1 and
// R-DOT-2). styles.css keeps the values of its copy of tokens.json.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { liveDot } from '../ui/live.js';

const css = readFileSync(new URL('../ui/styles.css', import.meta.url), 'utf8');
const tokens = JSON.parse(readFileSync(new URL('../ui/assets/tokens.json', import.meta.url), 'utf8'));
const kinds = Object.keys(tokens.entity.dark);
const owner = 'musicindex ADR 0032 R-DOT-2';
const fix = 'Copy tokens.json from musicindex-assets to crates/api/ui/assets/, and change styles.css to its values.';

// Each value of a custom property in styles.css, in lower case.
function values(name) {
  const found = [...css.matchAll(new RegExp(`(?<![\\w-])${name}\\s*:\\s*([^;}]+)`, 'g'))];
  return new Set(found.map((match) => match[1].trim().toLowerCase()));
}

// The declarations of the rule with this exact selector.
function rule(selector) {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const match = css.match(new RegExp(`(?:^|\\n)${escaped}\\s*\\{([^}]*)\\}`));
  return match ? match[1] : null;
}

test('each entity color has the dark and the light value of tokens.json', () => {
  for (const kind of kinds) {
    const want = new Set([tokens.entity.dark[kind], tokens.entity.light[kind]].map((v) => v.toLowerCase()));
    assert.deepEqual(values(`--c-${kind}`), want, `${owner}: --c-${kind} differs from tokens.json. ${fix}`);
  }
});

test('the dot and its ring have the dimensions of tokens.json', () => {
  const dot = tokens.shape['type-dot'];
  assert.deepEqual(values('--dot-size'), new Set([`${dot['size-px']}px`]), `${owner}: --dot-size differs from tokens.json. ${fix}`);
  assert.deepEqual(values('--dot-ring'), new Set([`${dot['hollow-ring-px']}px`]), `${owner}: --dot-ring differs from tokens.json. ${fix}`);
  const base = rule('.dot');
  assert.ok(base, `${owner}: styles.css has no .dot rule. Add it with the width and the height var(--dot-size).`);
  assert.match(base, /width:\s*var\(--dot-size\)/, `${owner}: .dot must use var(--dot-size) for its width.`);
  assert.match(base, /height:\s*var\(--dot-size\)/, `${owner}: .dot must use var(--dot-size) for its height.`);
  assert.match(rule('.dot.hollow') ?? '', /var\(--dot-ring\)/, `${owner}: .dot.hollow must use var(--dot-ring) for its ring.`);
});

test('each entity color has a dot class', () => {
  for (const kind of kinds) {
    assert.match(rule(`.dot.${kind}`) ?? '', new RegExp(`--dot:\\s*var\\(--c-${kind}\\)`),
      `musicindex ADR 0032 R-DOT-1 item 2: add ".dot.${kind} { --dot: var(--c-${kind}); }" to styles.css.`);
  }
});

test('changed colors match tokens.json in both themes', () => {
  const changedOwner = 'musicindex ADR 0105 R-CHANGED-3';
  const names = ['changed', 'changed-tint', 'changed-edge'];
  for (const name of names) {
    const expected = new Set([tokens.color.dark[name], tokens.color.light[name]].map((value) => value.toLowerCase()));
    assert.deepEqual(values(`--${name}`), expected,
      `${changedOwner}: --${name} differs from tokens.json. Copy the shared token values into styles.css.`);
  }
});

test('code colors match tokens.json in both themes', () => {
  for (const name of ['code-element', 'code-attribute', 'code-value']) {
    const expected = new Set([tokens.color.dark[name], tokens.color.light[name]].map((value) => value.toLowerCase()));
    assert.deepEqual(values(`--${name}`), expected,
      `musicindex ADR 0108 R-CODE-4: --${name} differs from tokens.json. Copy the shared token values into styles.css.`);
  }
});

test('the label colors on the accent and on the accent tint match tokens.json', () => {
  const owners = { 'on-accent': 'musicindex ADR 0063 R-CHECK-5', 'accent-on-tint': 'musicindex ADR 0130 R-ACT-13' };
  for (const [name, owner] of Object.entries(owners)) {
    const expected = new Set([tokens.color.dark[name], tokens.color.light[name]].map((value) => value.toLowerCase()));
    assert.deepEqual(values(`--${name}`), expected,
      `${owner}: --${name} differs from tokens.json. Copy the shared token values into styles.css.`);
  }
  assert.match(rule('.button.action') ?? '', /color:\s*var\(--accent-on-tint\)/,
    'musicindex ADR 0130 R-ACT-13 item 2: the label of .button.action must use var(--accent-on-tint), not var(--accent).');
});

test('a text in the accent color uses the accent with the higher contrast', () => {
  const marks = /\.(icon|sort-mark|tick)(:[\w-]+)*$/;
  for (const [, selectors, body] of css.replace(/\/\*[\s\S]*?\*\//g, '').matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
    if (!/(?<![\w-])color\s*:[^;]*var\(\s*--accent\s*[,)]/.test(body)) continue;
    for (const selector of selectors.split(/,(?![^(]*\))/).map((text) => text.trim())) {
      assert.match(selector, marks,
        `Finding 222 of docs/reviews/2026-11-23-ui-findings.md: "${selector}" colors a text with var(--accent), which gives only 4.36:1 on --surface in the dark theme. Use var(--accent-on-tint).`);
    }
  }
});

test('a state of a tinted button changes only the alpha of the tint', () => {
  const owner14 = 'musicindex ADR 0131 R-ACT-14 item 2';
  const actionRules = [...css.matchAll(/(?:^|\n)([^{}\n]*\.button\.action[^{}]*)\{([^}]*)\}/g)];
  for (const [, selector, body] of actionRules) {
    const colors = [...body.matchAll(/(?<![\w-])color\s*:\s*([^;]+)/g)].map((m) => m[1].trim());
    assert.ok(!/filter|opacity/.test(body) && colors.every((c) => c === 'var(--accent-on-tint)'),
      `${owner14}: "${selector.trim()}" changes the label. Change only the alpha of the tint with --accent-tint-hover or --accent-tint-pressed.`);
  }
  // A state tint has the color of a theme tint, and at most .03 more alpha.
  const parts = (value) => {
    const m = value.match(/^rgba\((\d+),\s*(\d+),\s*(\d+),\s*([\d.]+)\)$/);
    return { rgb: m.slice(1, 4).join(','), alpha: Number(m[4]) };
  };
  const rests = ['dark', 'light'].map((theme) => parts(tokens.color[theme]['accent-tint']));
  for (const value of [...values('--accent-tint-hover'), ...values('--accent-tint-pressed')]) {
    const state = parts(value);
    const rest = rests.find((r) => r.rgb === state.rgb);
    assert.ok(rest && state.alpha > rest.alpha && state.alpha - rest.alpha <= 0.03 + 1e-9,
      `${owner14}: the state tint ${value} must have the color of accent-tint and add .03 or less to its alpha.`);
  }
  assert.match(css, /\.hero \.button\.action[^{]*\{[^}]*var\(--tint-plate\)/,
    'musicindex ADR 0131 R-ACT-14 item 1: a tinted button in the glow header .hero needs an opaque plate of var(--tint-plate) below its tint.');
  assert.deepEqual(values('--tint-plate'), new Set(['var(--bg)']),
    'musicindex ADR 0131 R-ACT-14 item 1: --tint-plate must be var(--bg), the background token.');
});

test('a live show is red only when it is live now', () => {
  assert.equal(liveDot('live'), 'live');
  assert.equal(liveDot('pending'), 'feed');
  assert.equal(liveDot('ended'), 'feed');
  assert.equal(liveDot(undefined), 'feed');
});
