// The credits of a track (ADR 0318 item 23).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { usesAlbumCredits, withTrackCredits, withAlbumCredits, usesAlbumFundings, withTrackFundings, withAlbumFundings, creditNameChange, creditSummary } from '../ui/credits.js';

const album = [
  { _cid: 'a', key: 0, name: 'Ann', role: 'vocalist', group: 'music', img: null, href: 'https://example.com/ann' },
  { _cid: 'b', key: 1, name: 'Bob', role: null, group: null, img: 'https://example.com/bob.jpg', href: null },
];

test('withTrackCredits copies the album persons with no _cid and no key, and keeps the album list', () => {
  const before = JSON.stringify(album);
  const item = withTrackCredits({ title: 'Song', persons: [] }, album);
  assert.equal(item.title, 'Song');
  assert.equal(item.persons.length, 2);
  assert.deepEqual(item.persons[0], { name: 'Ann', role: 'vocalist', group: 'music', img: null, href: 'https://example.com/ann' });
  assert.deepEqual(item.persons[1], { name: 'Bob', role: null, group: null, img: 'https://example.com/bob.jpg', href: null });
  assert.ok(item.persons.every((p) => !('_cid' in p) && !('key' in p)));
  assert.equal(JSON.stringify(album), before);
  assert.equal(usesAlbumCredits(item), false);
});

test('withAlbumCredits gives an empty list and usesAlbumCredits then gives true', () => {
  const item = withAlbumCredits({ title: 'Song', persons: [{ name: 'Ann' }] });
  assert.deepEqual(item.persons, []);
  assert.equal(usesAlbumCredits(item), true);
});

test('usesAlbumCredits gives false for an item with one person', () => {
  assert.equal(usesAlbumCredits({ persons: [{ name: 'Ann' }] }), false);
});

test('creditNameChange refuses an empty name and keeps the prior credit', () => {
  const person = { _cid: 'credit-1', name: 'Ann', role: 'vocals' };
  const result = creditNameChange(person, '  \t');
  assert.equal(result.person, person);
  assert.equal(result.person.name, 'Ann');
  assert.equal(result.error, 'A credit needs a name.');
});

test('withTrackCredits keeps the Nostr key of each person', () => {
  const key = 'npub1g2nxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxck';
  const item = withTrackCredits({ persons: [] }, [{ _cid: 'c1', key: 'k1', name: 'Ann', npub: key }, { _cid: 'c2', name: 'Bob', npub: null }]);
  assert.equal(item.persons[0].npub, key);
  assert.equal(item.persons[1].npub, null);
});

test('track support links use album links by default and copy without entry keys', () => {
  const albumFundings = [{ _cid: 'f1', key: 0, label: 'Shop', url: 'https://shop.example' }];
  const item = { fundings: [] };
  assert.equal(usesAlbumFundings(item), true);
  const own = withTrackFundings(item, albumFundings);
  assert.deepEqual(own.fundings, [{ label: 'Shop', url: 'https://shop.example' }]);
  assert.ok(own.fundings.every((funding) => !('_cid' in funding) && !('key' in funding)));
  assert.deepEqual(withAlbumFundings(own).fundings, []);
});

test('track support links start with one open entry when the release has none', () => {
  const own = withTrackFundings({ fundings: [] }, []);
  assert.deepEqual(own.fundings, [{ label: '', url: '' }]);
  assert.equal(usesAlbumFundings(own), false);
});


test('creditSummary shows the credit picture and marks only a People proposal', () => {
  const person = { name: 'Ann', img: 'https://example.com/ann.jpg' };
  assert.deepEqual(creditSummary(person, 'vocalist · music', false), {
    title: 'Ann', line: 'vocalist · music', img: person.img,
  });
  assert.deepEqual(creditSummary(person, 'vocalist · music', true), {
    title: 'Ann', line: 'vocalist · music · From People', img: person.img,
  });
  assert.deepEqual(creditSummary({ name: '', img: null }, 'host · cast', false), {
    title: 'New person', line: 'host · cast', img: null,
  });
  assert.equal(creditSummary({ name: 'Bob' }, '', false).img, null);
  assert.equal(creditSummary({ name: 'Bob', img: '' }, '', false).img, null);
});

test('the first empty track support link opens when track support links are selected', async () => {
  const { readFileSync } = await import('node:fs');
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  const action = editor.slice(editor.indexOf('const useTrackFundings'), editor.indexOf('const changeFundings'));
  const run = (fundings) => {
    const useTrackFundings = new Function('editItem', 'withTrackFundings', 'model', 'set', 'withCids', 'addOpen',
      `${action} return useTrackFundings;`)(
      (change) => change({}), () => ({ fundings: fundings.length ? fundings : ['blank'] }), { fundings },
      (item, key, value) => value, (list) => ['closed', ...list], (list, entry) => ['open', ...list, entry]);
    return useTrackFundings();
  };
  const message = 'ADR 0373 item 48: only the first empty support link opens. Fix useTrackFundings in editor.js.';
  assert.deepEqual(run([]), ['open', 'blank'], message);
  assert.deepEqual(run(['a', 'b']), ['closed', 'a', 'b'], message);
});

test('Music Index replacements are below the fields that they change', async () => {
  const { readFile } = await import('node:fs/promises');
  const editor = await readFile(new URL('../ui/editor.js', import.meta.url), 'utf8');
  const fields = editor.slice(editor.indexOf('${(renderReplacement) => html'), editor.indexOf('${npubProposal &&'));
  const order = Array.from(fields.matchAll(/<\$\{(?:TextField|RoleMenu|NostrRow)\} id=\$\{`\$\{id\}-(\w+)`\}|renderReplacement\('(\w+)'\)/g),
    ([, field, replacement]) => field || `replace:${replacement}`);
  assert.deepEqual(order, [
    'name', 'replace:name', 'role', 'replace:role', 'replace:group',
    'img', 'replace:img', 'href', 'replace:href', 'npub', 'replace:npub',
  ], 'ADR 0378. Put each Replace control below its own field.');
  assert.doesNotMatch(editor, /title: 'Values from Music Index', rows: replacementRows/);
});
