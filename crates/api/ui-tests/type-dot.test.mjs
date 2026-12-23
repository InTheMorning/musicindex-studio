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
});

// The opaque plate below a tint. On 2026-12-23 finding 224 measured 3.79:1 for
// a tinted button and a tinted tag on a highlighted row.
test('a tinted button and a tinted tag have a tint plate in a glow header and on a row', () => {
  const plates = 'musicindex ADR 0131 R-ACT-14';
  const plain = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const rules = [...plain.matchAll(/([^{}]+)\{([^{}]*)\}/g)].map(([, names, body]) => ({
    names: names.split(/,(?![^(]*\))/).map((name) => name.trim()), body,
  }));
  const setters = (name) => rules.filter((one) => new RegExp(`(?<![\\w-])${name}\\s*:`).test(one.body));

  // 1. Each background of a tinted item has the plate below its tint.
  for (const [item, tint] of [['.button.action', 'var(--tint)'], ['.button.destructive', 'var(--tint)'], ['.taken-tag', 'var(--accent-tint)'], ['.default-tag', 'var(--accent-tint)']]) {
    const own = rules.filter((one) => one.names.some((name) => name.replace(/:.*$/, '').endsWith(item)) && /(?<![\w-])background\s*:/.test(one.body));
    assert.ok(own.length > 0, `${plates}: styles.css has no background for ${item}.`);
    for (const { names, body } of own) {
      assert.ok(body.includes(`background: linear-gradient(${tint}, ${tint}), var(--tint-plate);`),
        `${plates} items 1 and 4: "${names.join(', ')}" must draw ${tint} over var(--tint-plate).`);
    }
  }
  assert.ok(setters('--tint-plate').some((one) => ['.hero', '.hero .notice'].every((name) => one.names.includes(name)) && /--tint-plate:\s*var\(--bg\)/.test(one.body)),
    `${plates} item 1: the glow header .hero and its notice must set --tint-plate to var(--bg), the background token.`);

  // A rule that takes the plate away is one of these. A sheet starts again on its
  // own surface.
  const bare = setters('--tint-plate').filter((one) => !/--tint-plate:\s*var\(--(bg|row-surface)\)/.test(one.body)).flatMap((one) => one.names);
  assert.deepEqual(bare.sort(), [':root', 'dialog.sheet[open]'],
    `${plates} item 4: only these rules can set --tint-plate to a value with no surface color.`);
  for (const { names, body } of setters('--tint-plate')) {
    assert.match(body, /--tint-plate:\s*(transparent|var\(--(bg|row-surface)\));/, `${plates}: "${names.join(', ')}" must set --tint-plate to transparent, var(--bg) or var(--row-surface).`);
  }
  for (const { names, body } of setters('--tint')) {
    const color = names[0].startsWith('.button.destructive') ? 'error' : 'accent';
    const state = names[0].match(/:(hover|active)$/)?.[1];
    assert.ok(body.includes(`--tint: var(--${color}-tint${{ hover: '-hover', active: '-pressed' }[state] ?? ''});`),
      `${plates} item 4: "${names.join(', ')}" must set --tint to the value of --${color}-tint for its state.`);
  }
  for (const state of ['hover', 'active']) {
    assert.ok(setters('--tint').some((one) => one.names.includes(`.button.destructive:not(:disabled):not([aria-disabled="true"]):${state}`)),
      `ADR 0037 item 3: a destructive button that is not off needs a :${state} rule that sets --tint.`);
  }
  // ADR 0037 item 3: a filter also changes the label of the button.
  assert.ok(!rules.some((one) => one.names.some((name) => name.includes('.button.destructive')) && /filter\s*:/.test(one.body)),
    'ADR 0037 item 3: a state of a destructive button changes only the alpha of --error-tint. Remove the filter.');

  // A picker sheet is inside its field, and its rows are not changed values
  // (finding 227).
  const changed = rules.filter((one) => /background(-color)?:\s*var\(--changed-tint\)/.test(one.body));
  assert.equal(changed.flatMap((one) => one.names).filter((name) => name.includes('.changed-field')).length, 4,
    'musicindex ADR 0105 R-CHANGED-2: a changed input, textarea, select and link row each have the changed tint.');
  for (const { names, body } of changed) {
    for (const name of names.filter((one) => one.includes('.changed-field'))) {
      assert.ok(name.endsWith(':not(:where(.changed-field dialog *))'), `musicindex ADR 0105 R-CHANGED-2: "${name}" also gives the changed tint to the picker sheet of the field. Add :not(:where(.changed-field dialog *)).`);
    }
  }

  // 2. Each row with a highlight fill gives the plate of its surface. An entry of
  // noTint is one control or a menu row, so it has no button inside it, and it
  // shows no tinted tag. A pick row, a welcome row and a pending row also have the
  // class link-row. A changed row and a notice have their fill in each state.
  const plateRows = setters('--tint-plate').filter((one) => /--tint-plate:\s*var\(--row-surface\)/.test(one.body)).flatMap((one) => one.names);
  const linkRows = ['.host-folder-tree .link-row', '.pick-row', '.welcome-row', '.changed-field .link-row', '.person-page .pending', '.settings-content .pending'];
  const noTint = ['.row', '.node', '.segment', 'button.tree-toggle', '.theme-toggle', '.bar-home', '.bar-title-button', '.field-list li', 'button.check-line',
    'button.outline-feed', '.sort-menu button', '.host-pick-wrap .sort-menu button', '.releases-row', '.releases-tile', '.button.quiet', '.changed-label.button'];
  const always = ['.notice', '.changed-field .link-row', '.person-page .pending', '.settings-content .pending'];
  const fills = /background(?:-color)?:\s*(var\(--(fill-soft|fill|select|accent-tint|changed-tint)\)|linear-gradient\([^)]*var\(--gloss-top\))/;
  const states = /:(hover|active|has\(input:checked\))|\[aria-(selected|current|checked|pressed)[^\]]*\]|\.(selected|drop-over)/g;
  let rows = 0;
  for (const { names, body } of rules) {
    if (!fills.test(body)) continue;
    for (const name of names.filter((one) => one.search(states) >= 0 || always.includes(one.replace(/:not\(.*\)$/, '')))) {
      const base = name.replace(states, '').replace(/^:root\[data-file-drag\] /, '').replace(/:not\((?:[^()]|\([^()]*\))*\)/g, '');
      if (noTint.includes(base)) continue;
      const row = linkRows.includes(base) ? '.link-row' : base;
      rows += 1;
      assert.ok(plateRows.includes(row),
        `${plates} item 4: "${name}" has a highlight fill and no tint plate. Add "${row}" to the rule that sets --tint-plate to var(--row-surface). If the row can hold no tinted button and no tinted tag, add it to noTint in this test.`);
    }
  }
  assert.ok(rows >= 10, `${plates} item 4: the test found only ${rows} highlighted rows.`);

  // 3. The surface color of a row is the background of the element that sets it.
  const surfaces = setters('--row-surface');
  assert.deepEqual(surfaces.flatMap((one) => one.names).sort(), ['.card', '.entry-row > .form', '.group', '.host-setup-disclosure', '.host-setup-panel', '.panel', '.recipient > .form', '.saved-download-notice', '.sheet .group', ':root', 'dialog.sheet[open]'],
    `${plates} item 4: each surface that holds rows sets --row-surface. Correct this list only together with the surfaces of styles.css.`);
  // A surface with rows has no second background with a level color.
  const last = (name) => name.split(/[\s>+~]+/).pop();
  const holders = surfaces.flatMap((one) => one.names).filter((name) => name !== ':root' && last(name) !== '.form').map(last);
  for (const { names, body } of rules) {
    if (!/(?<![\w-])background(-color)?:\s*var\(--level-[123]\)/.test(body)) continue;
    for (const name of names) {
      assert.ok(!holders.some((holder) => new RegExp(`${holder.replace(/[.[\]]/g, '\\$&')}(?![\\w-])`).test(last(name))), `${plates} item 4: "${name}" sets its background to a level. Set --row-surface, and use it as the background.`);
    }
  }
  for (const { names, body } of surfaces) {
    assert.match(body, /--row-surface:\s*var\(--level-[123]\);/, `${plates} item 4: "${names.join(', ')}" must set --row-surface to an opaque level token.`);
    if (names.includes(':root')) continue;
    assert.match(body, /background:\s*var\(--row-surface\);/, `${plates} item 4: "${names.join(', ')}" sets --row-surface and must have the same color as its background.`);
  }

  // 4. The label has 4.5:1 or more on the plate, at rest, on hover and pressed.
  const token = (theme, name) => {
    const own = rules.filter((one) => one.names.includes(':root') || (theme === 'light' && one.names.includes(':root[data-theme="light"]')));
    const found = own.flatMap((one) => [...one.body.matchAll(new RegExp(`(?<![\\w-])${name}\\s*:\\s*([^;}]+)`, 'g'))].map((m) => ({ light: one.names.includes(':root[data-theme="light"]'), value: m[1].trim() })));
    const value = (found.findLast((one) => one.light) ?? found[0]).value;
    const inner = value.match(/^var\((--[\w-]+)\)$/);
    return inner ? token(theme, inner[1]) : value;
  };
  const color = (text) => (text.startsWith('#') ? [1, 3, 5].map((i) => parseInt(text.slice(i, i + 2), 16)).concat(1) : text.match(/[\d.]+/g).map(Number));
  const blend = (top, base) => [0, 1, 2].map((i) => top[i] * top[3] + base[i] * (1 - top[3]));
  const light = (rgb) => rgb.slice(0, 3).map((v) => v / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)).reduce((sum, v, i) => sum + v * [0.2126, 0.7152, 0.0722][i], 0);
  const ratio = (a, b) => { const [high, low] = [light(a), light(b)].sort((x, y) => y - x); return (high + 0.05) / (low + 0.05); };
  for (const theme of ['dark', 'light']) {
    for (const plate of ['--bg', '--level-1', '--level-2', '--level-3']) {
      for (const [label, tint] of [['--accent-on-tint', '--accent-tint'], ['--accent-on-tint', '--accent-tint-hover'], ['--accent-on-tint', '--accent-tint-pressed'], ['--error', '--error-tint'], ['--error', '--error-tint-hover'], ['--error', '--error-tint-pressed']]) {
        const value = ratio(color(token(theme, label)), blend(color(token(theme, tint)), color(token(theme, plate))));
        assert.ok(value >= 4.5, `${plates} item 2: ${label} on ${tint} over the plate ${plate} gives ${value.toFixed(2)}:1 in the ${theme} theme. It needs 4.5:1.`);
      }
    }
  }
});

test('a live show is red only when it is live now', () => {
  assert.equal(liveDot('live'), 'live');
  assert.equal(liveDot('pending'), 'feed');
  assert.equal(liveDot('ended'), 'feed');
  assert.equal(liveDot(undefined), 'feed');
});
