// A UI module imports each name of a different module that it uses. The
// editor has no Node test, so a missing import shows only in the browser as
// a ReferenceError. On 2026-12-04 two packets missed an import
// (`deleteFileList` and `changeCountLabel`), and a page did not open.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';

const folder = new URL('../ui/', import.meta.url);
// The source of a module with no comments. A comment can name a function.
const code = (text) => text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/(^|[^:'"`\\])\/\/.*$/gm, '$1')
  // A getter names a property and calls no function.
  .replace(/\bget [\w$]+\(\) \{/g, '{');
const modules = readdirSync(folder).filter((name) => /\.m?js$/.test(name))
  .map((name) => ({ name, source: code(readFileSync(new URL(name, folder), 'utf8')) }));

// The names that each module exports.
const exported = new Map();
for (const { name, source } of modules) {
  for (const match of source.matchAll(/^export\s+(?:async\s+)?(?:function\*?|const|let|class)\s+([A-Za-z_$][\w$]*)/gm)) {
    if (!exported.has(match[1])) exported.set(match[1], []);
    exported.get(match[1]).push(name);
  }
}

// The names that a module defines or imports.
function known(source) {
  const names = new Set();
  for (const match of source.matchAll(/import\s*\{([^}]*)\}\s*from/g)) {
    for (const part of match[1].split(',')) {
      const local = part.trim().split(/\s+as\s+/).pop();
      if (local) names.add(local);
    }
  }
  for (const match of source.matchAll(/\b(?:function\*?|const|let|var|class)\s+([A-Za-z_$][\w$]*)/g)) names.add(match[1]);
  // Destructured names, such as `const { a, b } =` and function parameters.
  for (const match of source.matchAll(/\{([^{}()]*)\}\s*(?:=[^=>]|\)|,)/g)) {
    for (const part of match[1].split(',')) {
      const local = part.split(':').pop().split('=')[0].trim().replace(/^\.\.\./, '');
      if (/^[A-Za-z_$][\w$]*$/.test(local)) names.add(local);
    }
  }
  // Plain parameters of a function and of an arrow function.
  for (const match of source.matchAll(/(?:function\*?\s*[\w$]*\s*\(([^()]*)\)|\(([^()]*)\)\s*=>|([A-Za-z_$][\w$]*)\s*=>)/g)) {
    for (const part of (match[1] ?? match[2] ?? match[3] ?? '').split(',')) {
      const local = part.split('=')[0].trim().replace(/^\.\.\./, '');
      if (/^[A-Za-z_$][\w$]*$/.test(local)) names.add(local);
    }
  }
  return names;
}

test('each UI module imports the names of other modules that it calls', () => {
  const missing = [];
  for (const { name, source } of modules) {
    // A text call can be the default value of a parameter.
    const names = known(source.replace(/\bt\('[\w-]+'\)/g, "''"));
    for (const [symbol, owners] of exported) {
      if (owners.includes(name) || names.has(symbol)) continue;
      const used = new RegExp(`(?<![\\w$.'"\`])${symbol.replace(/\$/g, '\\$')}\\s*\\(|<\\$\\{${symbol}\\}`).test(source);
      if (used) missing.push(`${name} uses ${symbol} of ${owners.join(', ')}`);
    }
  }
  assert.deepEqual(missing, [], 'ADR 0016: the UI has no build step that finds a missing import, and the page stops with a ReferenceError (missing imports of 2026-12-04). Add the name to the import line of the module.');
});
