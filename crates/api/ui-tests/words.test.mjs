// The words for a publisher feed (musicindex ADR 0102 R-WORD-3 and R-WORD-7).
// Each test examines the UI modules or the type label of a publisher role.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';
import { mediumKind, relLabel, relRoles, feedKind, kindGlow, roleWord, FIRST_CLASS_ROLES } from '../ui/shell.js';
import { foundPageValues, foundReleaseStep, addPageSearchGroups } from '../ui/addfeeds.js';

const MESSAGE = `musicindex ADR 0102 R-WORD-3 and R-WORD-7: the type label of a feed lists the screen word of each role, and the role hosting is "Publisher". Fix mediumKind or roleWord in crates/api/ui/shell.js.`;

const uiDir = new URL('../ui/', import.meta.url);
const sources = readdirSync(uiDir).filter((name) => /\.(js|html)$/.test(name));

// The text of each string and each template of a JavaScript file, with its
// line. A comment is not text. The code in `${}` of a template is code, and
// its own strings are text. An HTML file is all text, except its comments.
// The UI code has no regular expression with a quote mark, so the scan does
// not parse regular expressions.
function textSegments(source, isHtml) {
  if (isHtml) return [{ text: source.replace(/<!--[\s\S]*?-->/g, (c) => c.replace(/[^\n]/g, ' ')), line: 1 }];
  const segments = [];
  // Each frame is code ({ mode: 'code' }), a string or a template part.
  const stack = [{ mode: 'code' }];
  let line = 1;
  const open = (mode, quote) => { const seg = { text: '', line }; segments.push(seg); stack.push({ mode, quote, seg }); };
  for (let i = 0; i < source.length; i++) {
    const c = source[i];
    const top = stack[stack.length - 1];
    if (c === '\n') line++;
    if (top.mode === 'quote' || top.mode === 'template') {
      if (c === '\\') { top.seg.text += source.slice(i, i + 2); if (source[i + 1] === '\n') line++; i++; continue; }
      if (top.mode === 'quote' && c === top.quote) { stack.pop(); continue; }
      if (top.mode === 'template' && c === '`') { stack.pop(); continue; }
      if (top.mode === 'template' && c === '$' && source[i + 1] === '{') { stack.push({ mode: 'code', depth: 0 }); i++; continue; }
      top.seg.text += c;
      continue;
    }
    if (c === '/' && source[i + 1] === '/') { while (i + 1 < source.length && source[i + 1] !== '\n') i++; continue; }
    if (c === '/' && source[i + 1] === '*') {
      const e = source.indexOf('*/', i + 2);
      for (let k = i + 1; k < e + 2; k++) if (source[k] === '\n') line++;
      i = e + 1;
      continue;
    }
    if (c === "'" || c === '"') { open('quote', c); continue; }
    if (c === '`') { open('template'); continue; }
    if (c === '{' && stack.length > 1) { top.depth++; continue; }
    if (c === '}' && stack.length > 1) {
      if (top.depth > 0) { top.depth--; continue; }
      // The end of `${}`: the template goes on in a new text part.
      stack.pop();
      stack.pop();
      open('template');
      continue;
    }
  }
  return segments;
}

test('the medium repair menu names the value publisher', () => {
  assert.match(readFileSync(new URL('app.js', uiDir), 'utf8'), /Artist or label page \(publisher\)/,
    'ADR 0250 item 5: name the value in mediumProblemView of crates/api/ui/shell.js.');
});

test('page add form text uses publisher for the role hosting (ADR 0298 item 13)', () => {
  const owner = 'ADR 0298 item 13: page form text uses publisher for the role hosting. Fix foundPageValues in crates/api/ui/addfeeds.js.';
  const app = readFileSync(new URL('app.js', uiDir), 'utf8');
  const found = foundPageValues('hosting', { title: 'Album' });
  const step = foundReleaseStep('hosting', { title: 'Album' }, [], []);
  const groups = addPageSearchGroups([{ feed_guid: 'g', title: 'Page', kind: { type: 'role', roles: ['hosting'] }, in_studio_id: null }], [], [], 'hosting');
  const texts = [found.line, step.line, step.button, ...groups.flatMap((group) => [group.title, ...group.rows.flatMap((row) => [row.line, row.roleLabel])])];
  for (const text of texts.filter(Boolean)) assert.doesNotMatch(text, /hosting/i, `${owner} Text: ${text}`);
  assert.match(found.line, /publisher/, owner);
  assert.doesNotMatch(app, /(?:Hosting|hosting) page/, owner);
});

test('a publisher feed lists each role and names hosting Publisher', () => {
  // musicindex ADR 0102 R-WORD-7 and R-WORD-3 item 3, ADR 0084.
  assert.deepEqual(mediumKind('publisher', ['artist'], true), { dot: 'artist', label: 'Artist' }, MESSAGE);
  assert.deepEqual(mediumKind('publisher', ['label'], true), { dot: 'label', label: 'Label' }, MESSAGE);
  // The HeyCitizen feed of 2026-10-29, with roles that Studio inferred.
  assert.deepEqual(mediumKind('publisher', ['artist', 'label', 'host', 'author', 'producer'], false),
    { dot: 'artist hollow', label: 'Artist · Label · Producer · Host · Author' }, MESSAGE);
  assert.deepEqual(mediumKind('publisher', ['producer', 'label'], true), { dot: 'label', label: 'Label · Producer' }, MESSAGE);
  assert.deepEqual(mediumKind('publisher', ['sponsor'], true), { dot: 'sponsor', label: 'Sponsor' }, MESSAGE);
  // Curator comes after the first-class roles and before producer
  // (musicindex ADR 0081 R-CURATOR-1 items 1, 3 and 4).
  assert.deepEqual(mediumKind('publisher', ['curator', 'artist'], true), { dot: 'artist', label: 'Artist · Curator' }, MESSAGE);
  assert.deepEqual(mediumKind('publisher', ['producer', 'curator'], true), { dot: 'curator', label: 'Curator · Producer' }, MESSAGE);
  // Hosting comes before producer and host (musicindex ADR 0036 R-ROLE-1).
  assert.deepEqual(mediumKind('publisher', ['host', 'producer', 'hosting'], true), { dot: 'hosting', label: 'Publisher · Producer · Host' }, MESSAGE);
  assert.deepEqual(mediumKind('publisher', [], true), { dot: 'feed hollow', label: 'Feed' }, MESSAGE);
  assert.deepEqual(mediumKind('publisher'), { dot: 'feed hollow', label: 'Feed' }, MESSAGE);
  assert.deepEqual(FIRST_CLASS_ROLES.map(roleWord), ['Artist', 'Label', 'Publisher'], MESSAGE);
  assert.deepEqual(mediumKind('publisher', ['label', 'hosting'], true), { dot: 'label', label: 'Label · Publisher' }, MESSAGE);
});

test('a feed with no cover shows the logo shape in the color of its kind', () => {
  // musicindex ADR 0021 R-ART-2 and ADR 0033 R-WORD-3 item 1.
  const glow = (feed) => kindGlow(feedKind(feed));
  const base = { id: 1, title: 'A', connector_id: 'c1', path: 'a', added_at: 1, draft_state: 'none', image: null };
  assert.equal(glow({ ...base, medium: 'publisher', publisher_roles: ['artist'], roles_confirmed: true }), 'var(--c-artist)');
  assert.equal(glow({ ...base, medium: 'publisher', publisher_roles: ['label'], roles_confirmed: false }), 'var(--c-label)');
  assert.equal(glow({ ...base, medium: 'publisher', publisher_roles: ['host'], roles_confirmed: true }), 'var(--c-host)');
  assert.equal(glow({ ...base, medium: 'publisher' }), 'var(--c-feed)');
  assert.equal(glow({ ...base, medium: 'musicL' }), 'var(--c-playlist)');
  assert.equal(glow({ ...base, medium: 'music' }), 'var(--c-feed)');
});

test('the rel of a link shows each of its roles', () => {
  const message = 'musicindex ADR 0102 R-WORD-7: the rel of a link shows each role in the sequence of musicindex ADR 0036. Use relLabel of crates/api/ui/shell.js.';
  assert.equal(relLabel('artist'), 'Artist', message);
  assert.equal(relLabel('producer label artist'), 'Artist · Label · Producer', message);
  assert.equal(relLabel('Label'), 'Label', message);
  assert.equal(relLabel(''), 'No role', message);
  assert.equal(relLabel(null), 'No role', message);
  const comma = 'Stophammer ADR 0049 §6: a comma list is divided only at commas. Use relWords of crates/api/ui/shell.js.';
  assert.equal(relLabel('producer, artist'), 'Artist · Producer', comma);
  assert.equal(relLabel('record label, artist'), 'Artist', comma);
});

test('a role that the two sides of a link give has a filled dot', () => {
  const message = 'ADR 0253 item 8: roles_linked fills the dot. A confirmed role fills it only when no link exists. Fix feedKind in crates/api/ui/shell.js.';
  const base = { id: 1, title: 'A', medium: 'publisher', publisher_roles: ['artist', 'label'], roles_confirmed: false };
  assert.equal(feedKind({ ...base, roles_linked: true }).dot, 'artist', message);
  assert.equal(feedKind({ ...base, roles_linked: false }).dot, 'artist hollow', message);
  assert.equal(feedKind({ ...base, roles_confirmed: true, release_ids: [] }).dot, 'artist', message);
  assert.equal(feedKind({ ...base, roles_confirmed: true, release_ids: [2] }).dot, 'artist hollow', message);
});

// ADR 0092 item 2: a UI text that names a connector says "file host". The
// word "host" alone in a UI text is the role `host`, or a network name.
// Each permitted text is a piece of a string that holds the word "host".
const HOST_ALLOWED = [
  // ADR 0339 items 22, 23 and 26 give these texts.
  'Found on this host',
  'Files on this host are public.',
  'Studio found a different layout on this host',

  // ADR 0322 item 11 gives this sentence for the same GUID sheet.
  'Studio does not delete a file from your host.',
  // The role `host` of a publisher feed and of a person.
  "['host', 'Hosts']",
  "p.role || 'host'",
  'Empty means host.',
  // The person of the hosting role (ADR 0297 item 20).
  'Type the name of the person who hosts',
  // The person of the hosting role on the Welcome page (ADR 0240 item 2).
  'The artists and labels that you host go on it.',
  // The network host of the feed address in an Inbox group (ADR 0334 item 5).
  'These feeds share a host, a person or a payee with you.',
  // The network name of the host of a page (ADR 0199 items 2 and 3).
  'New picture from',
  'New website from',
  // A comment and a line of code in people.js. The scanner reads them as text
  // after the removal of the repair button text in task 267b.
  'The host of a page comes from its suggestion',
  'const hosts = new Map',
  // ADR 0340 item 19 gives this warning text.
  'Studio does not have the key of this host.',
  // The network names of a server (ADR 0092 item 4).
  'Studio uses the host name when you leave this empty.',
  'Studio uses the host name of the first server when you leave this empty.',
  'Host key fingerprint',
  'Host key</dt>',
  'The server gives a new host key.',
  'Virtual host style',
  // A web site or a verb, not a connector.
  "feed.host || 'Unknown host'",
  'edits them where you host them.',
  'redirect at the old host',
  'Ask the old host for an HTTP 301 redirect',
  // A CSS class.
  'class="panel host"',
  'class="host-head"',
  // The role host of a credit (ADR 0112).
  "|| 'host · cast'",
  'as Host.',
  // The host of a linked page (ADR 0199 item 1).
  'On ${hosts.get(p.feed_guid)}',
];

test('no UI text names a connector with the word host alone', () => {
  const found = [];
  for (const name of sources) {
    if (!name.endsWith('.js')) continue;
    const source = readFileSync(new URL(name, uiDir), 'utf8');
    const lines = source.split('\n');
    for (const seg of textSegments(source, false)) {
      for (const match of seg.text.matchAll(/hosts?(?![\w$-])/gi)) {
        const before = seg.text.slice(0, match.index);
        if (/file $/i.test(before) || /[\w$./-]$/.test(before)) continue;
        if (seg.text === match[0]) continue;
        const line = seg.line + before.split('\n').length - 1;
        const lineText = lines[line - 1] || '';
        if (HOST_ALLOWED.some((allowed) => seg.text.includes(allowed) || lineText.includes(allowed))) continue;
        found.push(`crates/api/ui/${name}:${line}`);
      }
    }
  }
  assert.deepEqual(found, [],
    `ADR 0092 item 2: a UI text names a connector with the word "host" alone. Write "file host" or "file hosts". `
    + `If the text names the role host or a network name, add it to HOST_ALLOWED in crates/api/ui-tests/words.test.mjs. Found: ${found.join(', ')}`);
});

test('the Payments page text does not use the old tab name', () => {
  const owner = 'ADR 0306 items 1 and 2: use Payments for the tab, the page and its heading. Fix the text in the file that the message names.';
  for (const name of readdirSync(uiDir).filter((file) => file.endsWith('.js'))) {
    const source = readFileSync(new URL(name, uiDir), 'utf8');
    for (const segment of textSegments(source, false)) {
      assert.doesNotMatch(segment.text, /value routes/i, `${owner} Found in ${name}.`);
    }
  }
});

// The shared publisher cases of musicindex-lib (musicindex ADR 0158
// R-AGREED-5). The UI has only the division of a raw rel, so this file runs
// the section "rel_roles". The Rust tests of musicindex-lib run each other
// section against the functions that the core uses.
const PUBLISHER_CASES = new URL('./vectors/publisher-cases.json', import.meta.url);
const PUBLISHER_CASES_COMMIT = '7b5fef91ca4d1f5a8ff75188a8c55628646441aa';
const PUBLISHER_CASES_SHA256 = '5c5cdf666004a1401d16b253de5128e5688c379d76245f4c54788fcf2d905515';
const casesFix = `musicindex ADR 0158 R-AGREED-5: crates/api/ui-tests/vectors/publisher-cases.json must have the bytes of publisher/cases/publisher-cases.json at musicindex-lib commit ${PUBLISHER_CASES_COMMIT}.\n`
  + 'Do not change the copy. Copy the file again from the commit that crates/core/Cargo.toml pins, and record that commit and the new hash in this test.';

test('the publisher cases copy is the file of the pinned musicindex-lib commit', () => {
  const cargo = readFileSync(new URL('../../core/Cargo.toml', import.meta.url), 'utf8');
  const pin = cargo.match(/^musicindex-publisher = .*rev = "([0-9a-f]+)"/m)?.[1];
  assert.equal(pin, PUBLISHER_CASES_COMMIT, casesFix);
  const hash = createHash('sha256').update(readFileSync(PUBLISHER_CASES)).digest('hex');
  assert.equal(hash, PUBLISHER_CASES_SHA256, casesFix);
});

test('relRoles gives each expected list of the shared rel_roles cases', () => {
  const cases = JSON.parse(readFileSync(PUBLISHER_CASES, 'utf8')).rel_roles;
  assert.ok(cases.length > 0, casesFix);
  for (const { name, owner, rel, expected } of cases) {
    assert.deepEqual(relRoles(rel), expected,
      `${owner}, case "${name}": relRoles(${JSON.stringify(rel)}) must give ${JSON.stringify(expected)}. Change relRoles in crates/api/ui/shell.js to the rule of rel_roles in musicindex-lib.`);
  }
});
