// Each request of the page gives the language of the page (musicindex ADR
// 0162 R-LANG-7 item 2). `exchange` of app.js sets the header, so each request
// must go through it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';

const ui = new URL('../ui/', import.meta.url);
const owner = 'musicindex ADR 0162 R-LANG-7 item 2';
const fix = 'Send the request with api() of app.js, which uses exchange and sends Accept-Language.';
const way = /\bfetch\s*\(|\bXMLHttpRequest\b|\bEventSource\b|\bWebSocket\b/g;

const app = readFileSync(new URL('app.js', ui), 'utf8');
const exchange = app.match(/^async function exchange\([\s\S]*?^}$/m)?.[0] ?? '';

test('no request of the page goes around exchange', () => {
  for (const name of readdirSync(ui).filter((file) => file.endsWith('.js'))) {
    let text = readFileSync(new URL(name, ui), 'utf8');
    if (name === 'app.js') text = text.replace(exchange, '');
    assert.deepEqual(text.match(way) ?? [], [], `${owner}: ${name} sends a request with no page language. ${fix}`);
  }
});

test('exchange sends the language of the page', () => {
  assert.match(exchange, /headers\['Accept-Language'\]\s*=\s*PAGE_LANGUAGE;[\s\S]*\bfetch\(/,
    `${owner}: exchange of app.js must set Accept-Language from PAGE_LANGUAGE before fetch. ${fix}`);
  assert.match(app, /^export const PAGE_LANGUAGE = '[A-Za-z-]+';$/m,
    `${owner}: app.js must export PAGE_LANGUAGE, the one value of the page language.`);
});
