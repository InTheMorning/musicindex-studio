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
const bodyOf = (name) => app.match(new RegExp(`^async function ${name}\\([\\s\\S]*?^}$`, 'm'))?.[0] ?? '';
const exchange = bodyOf('exchange');
// `loadTexts` reads the text files. The name of a text file has its language.
const loadTexts = bodyOf('loadTexts');

test('no request of the page goes around exchange', () => {
  for (const name of readdirSync(ui).filter((file) => file.endsWith('.js'))) {
    let text = readFileSync(new URL(name, ui), 'utf8');
    if (name === 'app.js') text = text.replace(exchange, '').replace(loadTexts, '');
    assert.deepEqual(text.match(way) ?? [], [], `${owner}: ${name} sends a request with no page language. ${fix}`);
  }
});

test('exchange sends the language of the page', () => {
  assert.match(exchange, /headers\['Accept-Language'\]\s*=\s*textLanguage\(\);[\s\S]*\bfetch\(/,
    `${owner}: exchange of app.js must set Accept-Language from textLanguage() before fetch. ${fix}`);
  assert.match(loadTexts, /fetch\(`\/ui\/texts\//, `${owner}: loadTexts of app.js reads only the text files.`);
});
