// The lines of a review (ADR 0114 items 8 to 12).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { shownLines, localTime, localTimeNote, runs, commonIndent, moreLabel, stripIndent, normalizeView, showsExamine, streamProblemRows, keyWord, codePieces, codeRuns, replacedGeneratorNotice } from '../ui/review.js';
import { setRoleNames } from '../ui/roles.js';
import { setLiveStreamType } from '../ui/live.js';
import { audioReplacementRows, badFieldNotice, diffHasWork } from '../ui/review.js';

test('same-address replacements have the Review warning (ADR 0351)', () => {
  assert.deepEqual(audioReplacementRows(), []);
  assert.deepEqual(audioReplacementRows(['album/song.mp3']), [{
    level: 'Warning',
    title: 'Replaces the audio file at the same address: album/song.mp3',
    text: 'Apps and caches can play the old audio for some time. A write to a file host has no undo.',
  }]);
});

const part = (text, changed = false) => ({ text, changed });
const same = (text) => ({ kind: 'same', parts: [part(text)], pair: null });
const removed = (parts, pair = null) => ({ kind: 'removed', parts, pair });
const added = (parts) => ({ kind: 'added', parts });

test('each changed line is one row with its sign', () => {
  const lines = [
    same('<a>'),
    removed([part('<t>'), part('Old', true)], 2),
    added([part('<t>'), part('New', true)]),
  ];
  assert.deepEqual(shownLines(lines).map((r) => r.sign), [' ', '−', '+']);
});

test('ADR 0306 item 10: Review names a credit href Website', () => {
  assert.equal(keyWord('href'), 'Website',
    'ADR 0306 item 10: name the credit href Website in Review. Fix review-key-word in crates/api/ui/texts/en.ftl.');
});

test('a changed line with a time has the local time, and each other line has none', () => {
  const row = (text, kind = 'add') => ({ kind, parts: [part(text)] });
  assert.equal(
    localTimeNote(row('<lastBuildDate>Thu, 05 Nov 2026 14:20:10 +0000</lastBuildDate>'), 'America/Chicago'),
    `Local time: ${localTime('Thu, 05 Nov 2026 14:20:10 +0000', 'America/Chicago')}`,
    'ADR 0114 item 15: a changed date line has a second line with the local time.',
  );
  assert.equal(localTimeNote(row('<pubDate>Thu, 05 Nov 2026 14:20:10 +0000</pubDate>', 'same')), null);
  assert.equal(localTimeNote(row('<title>start="now"</title>')), null);
  assert.equal(localTimeNote(row('<lastBuildDate>not a time</lastBuildDate>')), null);
  assert.match(localTimeNote(row('<podcast:liveItem start="2026-11-05T14:00:00Z" end="2026-11-05T15:00:00Z">')), /^Local time: .* to /);
});

test('runs keeps three rows of context and counts each hidden run', () => {
  const rows = [];
  for (let i = 0; i < 20; i += 1) rows.push({ kind: i === 10 ? 'add' : 'same', sign: ' ', parts: [part(`l${i}`)] });
  const segments = runs(rows, false);
  const hidden = segments.filter((s) => s.hidden);
  assert.deepEqual(hidden.map((s) => s.count), [7, 6]);
  assert.equal(segments.filter((s) => !s.hidden).length, 7);
  assert.equal(runs(rows, true).some((s) => s.hidden), false);
});

test('commonIndent gives the shared indent and ignores an empty row', () => {
  const row = (text) => ({ parts: [part(text)] });
  assert.equal(commonIndent([row('    <a>'), row(''), row('        <b>'), row('\t\t<c>')]), 2);
  assert.equal(commonIndent([]), 0);
  assert.deepEqual(stripIndent([part('    <a', false), part(' x', true)], 7), [part('x', true)]);
});

test('moreLabel and normalizeView', () => {
  assert.equal(moreLabel(1), 'Show 1 more line');
  assert.equal(moreLabel(12), 'Show 12 more lines');
  assert.equal(normalizeView('x'), 'simplified');
  assert.equal(normalizeView('detailed'), 'detailed');
});

test('Review blocks a refused stream type and allows a stream warning', () => {
  const rows = streamProblemRows([
    { guid: 'show-1', field: 'stream', level: 'refusal', text: 'The feed gives AAC, but the stream server sends MP3. Apps cannot play this stream.', server_type: 'audio/mpeg', server_type_label: 'MP3' },
    { guid: 'show-2', field: 'stream', level: 'warning', text: 'Studio could not check the stream: The stream server sent no type.' },
  ], [
    { item: { guid: 'show-1', title: 'Morning Show' } },
    { item: { guid: 'show-2', title: 'Evening Show' } },
  ]);
  assert.deepEqual(rows.map(({ title, button, blocksWrite }) => ({ title, button, blocksWrite })), [
    { title: 'Morning Show', button: 'Use MP3', blocksWrite: true },
    { title: 'Evening Show', button: null, blocksWrite: false },
  ]);
  assert.equal(rows[0].text, 'The feed gives AAC, but the stream server sends MP3. Apps cannot play this stream.');
  assert.equal(rows[1].text, 'Studio could not check the stream: The stream server sent no type.');
});

test('Use server type changes only the matching live item in the draft model', () => {
  const model = { live_items: [
    { item: { guid: 'show-1', enclosure: { url: 'https://stream.example/live', length: '0', media_type: 'audio/aac' } } },
    { item: { guid: 'show-2', enclosure: { url: 'https://stream.example/other', length: '0', media_type: 'audio/aac' } } },
  ] };
  const changed = setLiveStreamType(model, 'show-1', 'audio/mpeg');
  assert.equal(changed.live_items[0].item.enclosure.media_type, 'audio/mpeg');
  assert.equal(changed.live_items[1].item.enclosure.media_type, 'audio/aac');
  assert.equal(model.live_items[0].item.enclosure.media_type, 'audio/aac');
});

// ---- What changes (task 077c) ----
import { readFileSync } from 'node:fs';
import { fieldRows, guardRow, changeRow, pathWord, pathWordInSentence, mergeRows, mergeReady } from '../ui/review.js';
import { shortKey } from '../ui/nostrkey.js';
import { shownSource } from './shown.mjs';

const KEY = 'npub1' + 'q'.repeat(58);
const credit = (role) => ({ op: 'changed', path: 'npub', entry: role, old: null, new: KEY });
const profiles = new Map([[KEY, { npub: KEY, name: 'City Radio' }]]);

test('six changes of one key give a summary, two rows and a collapsed line', () => {
  const owner = 'ADR 0246 item 4: check fieldRows in review.js.';
  const roles = ['musician', 'audio engineer', 'songwriter', 'composer', 'guitarist', 'keyboardist'];
  const [group] = fieldRows([{ kind: 'credits', name: 'City Radio', changes: roles.map(credit) }], profiles);
  assert.equal(group.label, 'Credits · City Radio', owner);
  assert.equal(group.summary, '6 credits get the Nostr key City Radio', owner);
  assert.equal(group.rows.length, 0, owner);
  assert.equal(group.fold.summary, 'Show the 6 credits', owner);
  assert.deepEqual(group.fold.names, roles, owner);
  assert.equal(group.more, null, owner);
});

test('a credit row of a track names the credit and its role', () => {
  const owner = 'Finding 35 of docs/reviews/2026-11-23-ui-findings.md: a credit row outside a credits group gives "name · role". Fix entryWord in review.js.';
  const change = (role) => ({ op: 'changed', path: 'persons.href', entry: role, name: 'DuhLaurien', old: 'https://homegrownhits.xyz/', new: null });
  const [track] = fieldRows([{ kind: 'track', position: 1, name: 'items', changes: [change('vocalist'), change('host')] }]);
  assert.deepEqual(track.rows.map((row) => row.label), ['DuhLaurien · vocalist', 'DuhLaurien · host'], owner);
  const [credits] = fieldRows([{ kind: 'credits', name: 'DuhLaurien', changes: [{ ...change('vocalist'), path: 'href' }] }]);
  assert.equal(credits.label, 'Credits · DuhLaurien', owner);
  assert.equal(credits.rows[0].label, 'vocalist', owner);
});

test('18 equal relation changes show a summary and the names in the fold', () => {
  const owner = 'ADR 0246 item 4: check fieldRows in review.js.';
  const changes = Array.from({ length: 18 }, (_, i) => ({
    op: 'changed', path: 'rel', entry: `Release ${i + 1}`, old: null, new: 'artist',
  }));
  const [group] = fieldRows([{ kind: 'remote_items', name: 'links', changes }]);
  assert.equal(group.summary, '18 entries get the relation artist', owner);
  assert.equal(group.rows.length, 0, owner);
  assert.equal(group.fold.summary, 'Show the 18 entries', owner);
  assert.deepEqual(group.fold.names, changes.map((change) => change.entry), owner);
  assert.equal(group.more, null, owner);
});

test('equal medium and relation changes share one fold and keep two summaries', () => {
  const owner = 'ADR 0246 items 4 and 5: check fieldRows in review.js.';
  const changes = Array.from({ length: 6 }, (_, i) => ({
    medium: { op: 'changed', path: 'medium', entry: `Release ${i + 1}`, old: null, new: 'music' },
    rel: { op: 'changed', path: 'rel', entry: `Release ${i + 1}`, old: null, new: 'artist' },
  })).flatMap(({ medium, rel }) => [medium, rel]);
  const [group] = fieldRows([{ kind: 'remote_items', name: 'links', changes }]);
  assert.deepEqual(group.summaries, [
    '6 entries get the medium music',
    '6 entries get the relation artist',
  ], owner);
  assert.equal(group.rows.length, 0, owner);
  assert.equal(group.fold.summary, 'Show the 6 entries', owner);
  assert.deepEqual(group.fold.names, Array.from({ length: 6 }, (_, i) => `Release ${i + 1}`), owner);
  assert.equal(group.more, null, owner);
});

test('three equal changes with different old values keep two example rows', () => {
  const owner = 'ADR 0246 item 6: check fieldRows in review.js.';
  const changes = [null, 'label', 'hosting'].map((old, i) => ({
    op: 'changed', path: 'rel', entry: `Release ${i + 1}`, old, new: 'artist',
  }));
  const [group] = fieldRows([{ kind: 'remote_items', name: 'links', changes }]);
  assert.equal(group.summary, '3 entries get the relation artist', owner);
  assert.equal(group.rows.length, 2, owner);
  assert.equal(group.more.summary, '1 more entry: Release 3', owner);
  assert.equal(group.more.rows.length, 1, owner);
});

test('equal changes and a mixed old-value set keep their fold and examples', () => {
  const owner = 'ADR 0246 items 4 and 6: check fieldRows in review.js.';
  const changes = Array.from({ length: 6 }, (_, i) => ({
    op: 'changed', path: 'rel', entry: `Release ${i + 1}`, entry_index: i, old: null, new: 'artist',
  }));
  changes.push(
    { op: 'changed', path: 'medium', entry: 'Release 1', entry_index: 0, old: null, new: 'music' },
    { op: 'changed', path: 'medium', entry: 'Release 2', entry_index: 1, old: 'podcast', new: 'music' },
    { op: 'changed', path: 'medium', entry: 'Release 3', entry_index: 2, old: 'musicL', new: 'music' },
  );
  const [group] = fieldRows([{ kind: 'remote_items', name: 'links', changes }]);
  assert.equal(group.summaries.length, 2, owner);
  assert.equal(group.rows.length, 2, owner);
  assert.equal(group.more.summary, '1 more entry: Release 3', owner);
  assert.equal(group.more.rows.length, 1, owner);
  assert.equal(group.fold.names.length, 6, owner);
});

test('the fold counts entries with the same name by entry index', () => {
  const owner = 'ADR 0246 item 4: check fieldRows in review.js.';
  const changes = [0, 0, 0, 1, 1, 1].map((entry_index) => ({
    op: 'changed', path: 'rel', entry: 'Same release', entry_index, old: null, new: 'artist',
  }));
  const [group] = fieldRows([{ kind: 'remote_items', name: 'links', changes }]);
  assert.equal(group.fold.names.length, 2, owner);
});

test('the fold counts links with no entry label by their entry index', () => {
  const owner = 'ADR 0246 item 4: check fieldRows in review.js.';
  const changes = Array.from({ length: 3 }, (_, entry_index) => [
    { op: 'changed', path: 'medium', entry_index, old: null, new: 'music' },
    { op: 'changed', path: 'rel', entry_index, old: null, new: 'artist' },
  ]).flat();
  const [group] = fieldRows([{ kind: 'remote_items', name: 'links', changes }]);
  assert.equal(group.fold.summary, 'Show the 3 entries', owner);
  assert.deepEqual(group.fold.names, ['Entry 1', 'Entry 2', 'Entry 3'], owner);
});

test('a warning from an equal set stays visible in rows', () => {
  const owner = 'ADR 0246 item 4: check fieldRows in review.js.';
  const key1 = `npub1${'a'.repeat(58)}`;
  const warningProfiles = new Map([[key1, { npub: key1, name: 'Agreed Name' }]]);
  const changes = ['One', 'Two', 'Three'].map((entry, i) => ({
    op: 'changed', path: 'npub', entry, entry_index: i, old: null, new: key1,
    name: i === 2 ? 'Different Name' : 'Agreed Name',
  }));
  const [group] = fieldRows([{ kind: 'credits', name: 'People', changes }], warningProfiles);
  assert.equal(group.rows.length, 1, owner);
  assert.ok(group.rows[0].warning, owner);
});

test('a title, an added entry and a removed entry have a line', () => {
  const title = changeRow({ kind: 'field', name: 'title' }, { op: 'changed', path: '', old: 'A', new: 'B' });
  assert.deepEqual(title, { label: 'Title', text: 'A → B', warning: null });
  const live = changeRow({ kind: 'live', name: 'Show' }, { op: 'changed', path: 'item.title', entry: null, old: 'A', new: 'B' });
  assert.equal(live.label, 'Title');
  assert.equal(pathWord('item.title'), 'Title');
  const add = changeRow({ kind: 'credits', name: 'X' }, { op: 'added', path: '', entry: 'mixer', old: null, new: { name: 'X' } });
  assert.deepEqual([add.label, add.text], ['mixer', 'Added']);
  const gone = changeRow({ kind: 'track', name: 'T', position: 1 }, { op: 'removed', path: 'persons', entry: null, old: { name: 'Zed' }, new: null });
  assert.deepEqual([gone.label, gone.text], ['Credits', 'Removed: Zed']);
});

test('a payment block change shows one row for each recipient (task 182)', () => {
  // The core gives a channel payment list the kind `list`, with an empty path.
  const block = (recipients) => ({ value_type: 'lightning', method: 'keysend', suggested: null, recipients, time_splits: [] });
  const groups = [{ kind: 'list', name: 'values', changes: [{ op: 'added', path: '', new: block([
    { name: 'LN payer', recipient_type: 'lnaddress', address: 'pay@example.com', split: '90' },
    { name: 'Node payer', recipient_type: 'node', address: `02${'ab'.repeat(32)}`, split: '10' },
  ]) }] }];
  const [added] = fieldRows(groups);
  assert.equal(added.label, 'Payments');
  assert.deepEqual(added.rows.map(({ label, text }) => [label, text]), [
    ['Added: LN payer', 'pay@example.com · LNURL Address · 90.0\u00a0%'],
    ['Added: Node payer', `${shortKey(`02${'ab'.repeat(32)}`)} · Node Address · 10.0\u00a0%`],
  ]);
  // A track block has the path `values` in the track group.
  const [track] = fieldRows([{ kind: 'track', name: 'One', position: 1, changes: [{ op: 'removed', path: 'values', old: block([
    { name: 'Gone', recipient_type: 'lnaddress', address: 'gone@example.com', split: '1', fee: 'true' },
  ]) }] }]);
  assert.deepEqual([track.rows[0].label, track.rows[0].text], ['Removed: Gone', 'gone@example.com · LNURL Address · 100.0\u00a0% fee']);
  // A recipient with no name has its address as the title, as on the Value Routes page.
  const [noName] = fieldRows([{ kind: 'list', name: 'values', changes: [{ op: 'added', path: '', new: block([
    { name: '', recipient_type: 'lnaddress', address: 'a@example.com', split: '1' },
  ]) }] }]);
  assert.equal(noName.rows[0].label, 'Added: a@example.com');
  const [empty] = fieldRows([{ kind: 'list', name: 'values', changes: [{ op: 'added', path: '', new: block([]) }] }]);
  assert.deepEqual(empty.rows.map((r) => r.text), ['Added']);
});

test('an added recipient in a block that stays shows its share (task 182)', () => {
  const [group] = fieldRows([{ kind: 'list', name: 'values', changes: [{ op: 'added', path: 'recipients', entry: 'Wallet',
    new: { name: 'Wallet', recipient_type: 'lnaddress', address: 'wallet@example.com', split: '25' } }] }]);
  assert.equal(group.rows[0].label, 'Wallet');
  assert.match(group.rows[0].text, /Added: wallet@example\.com · LNURL Address · share 25$/);
});

test('the Simplified view does not show a placeholder GUID (task 182)', () => {
  const group = { kind: 'field', name: 'podcast_guid' };
  assert.equal(changeRow(group, { op: 'changed', path: '', old: null, new: 'pending-60384c23-abc' }).text, 'Set when the feed has a public address');
  assert.equal(changeRow(group, { op: 'changed', path: '', old: 'pending-60384c23-abc', new: 'guid-1' }).text, 'none → guid-1');
});

test('added and removed live items show their status and local times', async () => {
  const { changeRow } = await import('../ui/review.js');
  const group = { kind: 'live', name: 'Show' };
  const liveItem = { status: 'pending', start: '2026-11-05T14:00:00Z', end: '2026-11-05T15:00:00Z', item: { title: 'Show' } };
  const times = `${localTime(liveItem.start, 'UTC')} to ${localTime(liveItem.end, 'UTC')}`;
  assert.equal(changeRow(group, { op: 'added', path: '', entry: null, new: liveItem, old: null }, null, 'UTC').text, `Added: pending, ${times}`);
  assert.equal(changeRow(group, { op: 'removed', path: '', entry: null, old: liveItem, new: null }, null, 'UTC').text, `Removed: pending, ${times}`);
  const track = changeRow({ kind: 'track', name: 'Show', position: 1 }, { op: 'added', path: '', entry: 'track', new: { title: 'Track' }, old: null });
  assert.equal(track.text, 'Added');
});

test('a key line shows the profile, the short key or the warning', () => {
  const group = { kind: 'credits', name: 'HeyCitizen' };
  const withProfile = changeRow(group, credit('musician'), profiles);
  assert.match(withProfile.text, /City Radio \(npub1/);
  assert.equal(withProfile.warning, 'The profile name is not "HeyCitizen". Check this key.');
  const without = changeRow(group, credit('musician'), null);
  assert.doesNotMatch(without.text, /City Radio/);
  assert.equal(without.warning, null);
  assert.equal(changeRow({ ...group, name: 'City Radio' }, credit('musician'), profiles).warning, null);
});

test('a track credit key shows the warning from the name of the credit', () => {
  const track = { kind: 'track', name: 'Song', position: 1 };
  const change = { ...credit('musician'), path: 'persons.npub', name: 'HeyCitizen' };
  assert.equal(changeRow(track, change, profiles).warning, 'The profile name is not "HeyCitizen". Check this key.');
  assert.equal(changeRow(track, change, null).warning, null);
  assert.equal(changeRow(track, { ...change, name: undefined }, profiles).warning, null);
});

test('the guard row counts the uncovered changes', () => {
  assert.equal(guardRow(0), null);
  assert.equal(guardRow(1).title, '1 more change in the XML');
  assert.match(guardRow(1).text, /does not show it/);
  assert.equal(guardRow(3).title, '3 more changes in the XML');
  assert.match(guardRow(3).text, /does not show them/);
});

// The variants of a message of a key word, from the text file.
function keyVariants(id) {
  const file = readFileSync(new URL('../ui/texts/en.ftl', import.meta.url), 'utf8');
  const message = file.split(`\n${id} =\n`)[1].split('\n    }')[0];
  return new Map([...message.matchAll(/^\s+\[(\w+)\] (.*)$/gm)].map((m) => [m[1], m[2]]));
}

test('the word messages have a word for each key of the feed model', () => {
  const source = readFileSync(new URL('../../core/src/feed.rs', import.meta.url), 'utf8');
  const keys = new Set();
  for (const block of source.matchAll(/pub struct (\w+)[^{]*\{([\s\S]*?)\n\}/g)) {
    for (const m of block[2].matchAll(/^\s*pub (\w+):/gm)) keys.add(m[1]);
  }
  assert.ok(keys.size > 40);
  for (const id of ['review-key-word', 'review-key-word-in-sentence']) {
    const words = keyVariants(id);
    const missing = [...keys].filter((k) => !words.has(k));
    assert.deepEqual(missing, [], `${id} has no variant for a key. Add the variant in ui/texts/en.ftl.`);
  }
});

test('the simplified view names a change of Hide from apps', () => {
  const [group] = fieldRows([{ kind: 'field', name: 'hidden', changes: [{ op: 'changed', path: '', old: 'No', new: 'Yes' }] }], null);
  assert.equal(group.rows[0].label, 'Hide from apps');
  assert.equal(group.rows[0].text, 'No → Yes');
  assert.ok([...keyVariants('review-key-word').values()].every((word) => !word.includes('Apple Podcasts') && word !== 'Blocks'));
});

test('the simplified view gives no heading row with no text above a remote item', () => {
  const change = { op: 'added', path: '', entry: null, name: null, old: null, new: { feedGuid: 'g', title: 'Various & Assorted' } };
  const [group] = fieldRows([{ kind: 'list', name: 'remote_items', position: null, changes: [change] }], null);
  assert.equal(group.label, null);
  assert.equal(group.rows.length, 1);
  assert.equal(group.rows[0].label, 'Remote items');
  assert.ok(group.rows[0].text.startsWith('Added'));
});

test('a word in a summary line keeps sentence case', () => {
  assert.equal(pathWordInSentence('npub'), 'Nostr key');
  assert.equal(pathWordInSentence('img'), 'picture');
  assert.equal(pathWordInSentence('href'), 'website');
  assert.equal(pathWordInSentence('id'), 'ID');
  const change = (entry) => ({ op: 'changed', path: 'img', entry, old: null, new: 'https://a.example/p.jpg' });
  const [group] = fieldRows([{ kind: 'credits', name: 'Ann', changes: ['a', 'b', 'c'].map(change) }], null);
  assert.equal(group.summary, '3 credits get the picture https://a.example/p.jpg');
});

test('a build date in words shows the local time', () => {
  const old = 'Thu, 05 Nov 2026 14:20:10 +0000';
  const row = changeRow({ kind: 'field', name: 'last_build_date' }, { op: 'changed', path: '', old, new: 'Thu, 05 Nov 2026 14:43:54 +0000' }, {});
  assert.ok(row.text.startsWith(`${localTime(old)} → `), 'ADR 0114 item 14: the Simplified view shows each time in local time.');
  assert.ok(!row.text.includes('+0000'));
  const text = changeRow({ kind: 'field', name: 'title' }, { op: 'changed', path: '', old: 'May 5', new: 'June 6' }, {}).text;
  assert.equal(text, 'May 5 → June 6', 'A title that looks like a date stays as text.');
});

test('a merge plan gives the words of each row and waits for each choice', () => {
  const plan = {
    kept: [{ id: 'description', track: null, key: 'description', mine: 'Mine', hosted: 'Old' }],
    incoming: [{ id: 'items/a/title', track: 'One', key: 'title', mine: 'One', hosted: 'New' }],
    conflicts: [{ id: 'title', track: null, key: 'title', mine: 'A', hosted: 'B' }, { id: 'items/b', track: 'Two', key: '', mine: null, hosted: { title: 'Two' } }],
  };
  const rows = mergeRows(plan);
  assert.equal(rows.kept[0].label, 'Description');
  assert.equal(rows.incoming[0].label, 'One · Title');
  assert.deepEqual([rows.conflicts[1].mine, rows.conflicts[1].hosted], ['No track', 'Two']);
  assert.equal(mergeReady(plan, { title: 'mine' }), false, 'ADR 0129 item 5: each conflict needs a choice.');
  assert.equal(mergeReady(plan, { title: 'mine', 'items/b': 'hosted' }), true);
});

test('a merge row gives a list of credits as names and roles, not as JSON', () => {
  const credits = [{ name: 'Ann', role: 'Vocals', npub: null, href: null }, { name: 'Bo', role: null }];
  const rows = mergeRows({ conflicts: [{ id: 'credits', track: null, key: 'credits', mine: credits, hosted: [] }] });
  assert.equal(rows.conflicts[0].mine, 'Ann (Vocals), Bo');
  assert.equal(rows.conflicts[0].hosted, 'none');
});

test('a merge row gives an empty credit as No name, not as JSON', () => {
  const credits = [{ name: '', role: null, group: null, href: null, img: null, npub: null }, { name: 'Ann', role: 'Vocals' }];
  const rows = mergeRows({ conflicts: [{ id: 'credits', track: null, key: 'credits', mine: credits, hosted: [] }] });
  assert.equal(rows.conflicts[0].mine, 'No name, Ann (Vocals)');
});

test('Examine the Changes shows only with no result or with a result that is not current', () => {
  const diff = { changed: false };
  assert.equal(showsExamine({ merge: null, diff, stale: false }), false);
  assert.equal(showsExamine({ merge: null, diff: null, stale: false }), true);
  assert.equal(showsExamine({ merge: null, diff, stale: true }), true);
  assert.equal(showsExamine({ merge: {}, diff: null, stale: true }), false);
});

test('Review uses the shared segmented control for its view', () => {
  const source = shownSource('editor.js');
  const viewbar = source.match(/<div class="viewbar">([\s\S]*?)<\/div>\s*\$\{view === 'simplified'/)?.[1];
  assert.ok(viewbar, 'musicindex ADR 0051 R-SEG-1: keep the Review view bar.');
  assert.doesNotMatch(viewbar, /<select\b/, 'musicindex ADR 0051 R-SEG-1: replace the select with a segmented control.');
  assert.match(viewbar, /class="segmented"/, 'musicindex ADR 0051 R-SEG-1: use the segmented control class.');
  assert.match(viewbar, /VIEWS\.map/, 'musicindex ADR 0051 R-SEG-1: make each view a segment from VIEWS.');
  assert.match(viewbar, /onKeyDown=\$\{onSegmentKey\}/, 'musicindex ADR 0051 R-SEG-1: use onSegmentKey for keyboard focus.');
  assert.match(viewbar, /VIEW_HINTS\[view\]/, 'musicindex ADR 0051 R-SEG-1: keep the hint for the selected view.');
});

test('ADR 0228 items 14 to 16: the Review sheet orders the diff, the file operations fold and the footer error', () => {
  const source = shownSource('editor.js');
  const sheet = source.slice(source.indexOf('function ReviewSheet('));
  const diffAt = sheet.indexOf('<${DiffView} diff=${diff} />');
  const opsAt = sheet.indexOf('<${HostOperations}');
  assert.ok(diffAt > 0 && opsAt > diffAt, 'ADR 0228 item 14: DiffView comes before HostOperations. Fix: keep DiffView before HostOperations.');
  const ops = source.slice(source.indexOf('function HostOperations('), source.indexOf('function useAnnounceChoice'));
  assert.match(ops, /<details class="disclosure[^"]*">\s*<summary[^>]*><span class="label">File operations \(\$\{count\}\)/, 'ADR 0228 item 15: the operations are in a closed fold. Fix: use details with no open attribute.');
  assert.doesNotMatch(ops, /<details[^>]* open/, 'ADR 0228 item 15: the fold is closed when the sheet opens. Fix: remove open.');
  const footer = sheet.slice(sheet.indexOf('<footer>'));
  assert.ok(footer.indexOf('${writeError}') > 0 && footer.indexOf('${writeError}') < footer.indexOf('<${AnnounceFooterChoice}'), 'ADR 0228 item 16: the write error is in the footer above AnnounceFooterChoice. Fix: render writeError there.');
  assert.ok(!sheet.slice(0, sheet.indexOf('<footer>')).includes('${writeError}'), 'ADR 0228 item 16: the body has no write error. Fix: render writeError in the footer only.');
});

test('ADR 0247 item 8: Review names the GUID of a link', () => {
  assert.equal(keyWord('feed_guid'), 'Feed GUID', 'ADR 0247 item 8: add feed_guid to review-key-word in ui/texts/en.ftl');
});

test('ADR 0265 item 12: the field name of generator is Generator', () => {
  assert.equal(keyWord('generator'), 'Generator', 'ADR 0265 item 12: the field view names the tag "Generator". Add generator to review-key-word in ui/texts/en.ftl.');
  assert.equal(keyWord('podroll'), 'Recommended music (podroll)', 'ADR 0268 item 13: show the review word for podroll.');
});

test('ADR 0291 item 16: Review explains how to keep a replaced generator credit', () => {
  assert.equal(
    replacedGeneratorNotice('Handcrafted by Tjunta from Demu Open Source Template v0.1.1'),
    'Studio replaces the generator "Handcrafted by Tjunta from Demu Open Source Template v0.1.1". Copy it into the description if you want to keep the credit.',
    'ADR 0291 item 16: show the old generator and explain how to keep its credit. Fix: add the notice model to review.js.',
  );
  assert.equal(replacedGeneratorNotice(null), null,
    'ADR 0291 item 16: show no notice when the core gives no old generator. Fix: return null for an empty value.');
});

test('ADR 0280 item 7: review rows do not mark values as Added from People', () => {
  const [group] = fieldRows([{ kind: 'credits', name: 'Ann', changes: [{ op: 'changed', path: 'href', old: null, new: 'https://ann.example' }] }]);
  assert.equal(group.rows.some((row) => Object.hasOwn(row, 'added')), false,
    'ADR 0280 item 7: Review treats a used proposal as an edit. Remove the Added from People mark.');
});

// musicindex ADR 0108 R-CODE-1 to R-CODE-3.
const kinds = (parts) => codePieces(parts).map((piece) => `${piece.code}${piece.changed ? '*' : ''}:${piece.text}`);

test('a line of XML gets a code kind for each part of a tag', () => {
  assert.deepEqual(kinds([part('  <podcast:person role="vocals">Ana</podcast:person>')]), [
    'text:  ', 'mark:<', 'element:podcast:person', 'text: ', 'attribute:role', 'mark:=', 'value:"vocals"',
    'mark:>', 'text:Ana', 'mark:</', 'element:podcast:person', 'mark:>',
  ]);
});

test('a line that starts with an attribute continues a tag', () => {
  assert.deepEqual(kinds([part('    address="03ab"/>')]), ['text:    ', 'attribute:address', 'mark:=', 'value:"03ab"', 'mark:/>']);
});

test('a comment is a mark and CDATA content is text', () => {
  assert.deepEqual(kinds([part('<!-- a > b -->x')]), ['mark:<!-- a > b -->', 'text:x']);
  assert.deepEqual(kinds([part('<![CDATA[<b>]]>')]), ['mark:<![CDATA[', 'text:<b>', 'mark:]]>']);
});

test('a changed part keeps its flag, and its run is one plain mark', () => {
  const parts = [part('<link href="'), part('https://a.example">', true), part('x')];
  assert.deepEqual(kinds(parts), ['mark:<', 'element:link', 'text: ', 'attribute:href', 'mark:=', 'value:"',
    'value*:https://a.example"', 'mark*:>', 'text:x']);
  assert.deepEqual(codeRuns(codePieces(parts)).slice(-2), [
    { text: 'https://a.example">', changed: true, code: 'text' },
    { text: 'x', changed: false, code: 'text' },
  ]);
});

test('ADR 0293 item 14: Review names a brought file and not its placeholder', async () => {
  const { pendingText, valueText } = await import('../ui/review.js');
  assert.equal(pendingText('pending:sink-or-swim-ep/cover.jpg'), 'cover.jpg, at its address after the upload',
    'ADR 0293 item 14: name the file of a placeholder address. Fix pendingText in review.js.');
  assert.equal(valueText('pending:sink-or-swim-ep/cover.jpg', 'image.url', {}), 'cover.jpg, at its address after the upload',
    'ADR 0293 item 14: the simplified Review uses pendingText. Fix valueText in review.js.');
  assert.equal(pendingText('https://site.example/a.mp3'), 'https://site.example/a.mp3', 'A real address stays as it is.');
});

test('a changed recipient shows a short node address and the words of its type (UI findings 150 and 151)', () => {
  const node = `03${'a'.repeat(64)}`;
  const group = { kind: 'list', name: 'values' };
  const address = changeRow(group, { op: 'changed', path: 'recipients.address', entry: 'Ann', old: node, new: 'ann@a.example' }, null);
  assert.equal(address.text, `Recipients · Address: ${shortKey(node)} → ann@a.example`, 'UI finding 150: show a node address with shortKey in valueText of review.js.');
  const type = changeRow(group, { op: 'changed', path: 'recipients.recipient_type', entry: 'Ann', old: 'node', new: 'lnaddress' }, null);
  assert.equal(type.text, 'Recipients · Type: Node Address → LNURL Address', 'UI finding 151: give recipient_type a word in review-key-word, and its value a word in valueText of review.js.');
});

test('missing file Review rows keep the core text and level (ADR 0352)', async () => {
  const { missingFileRows } = await import('../ui/review.js');
  const rows = missingFileRows([
    { level: 'notice', text: 'Studio uploads song.mp3 with this write.', finding: { repair: 'choose_a_file' } },
    { level: 'warning', text: 'song.mp3 is not on the file host.', finding: { repair: 'choose_a_file' } },
    { level: 'warning', text: 'source.flac is not on the file host.', finding: { repair: null } },
  ]);
  assert.deepEqual(rows.map((row) => row.level), ['Notice', 'Warning', 'Warning']);
  assert.deepEqual(rows.map((row) => row.button), [null, 'Choose a File…', null]);
  assert.equal(rows[0].text, 'Studio uploads song.mp3 with this write.');
  assert.equal(rows[1].text, 'song.mp3 is not on the file host.');
});

test('Review keeps the file request in feed navigation (ADR 0352)', () => {
  const source = shownSource('editor.js');
  const start = source.indexOf('function ReviewSheet(');
  const review = source.slice(start, source.indexOf('\n}\n', start));
  assert.match(review, /go\(\{ name: 'feed', id: feedId, page: 'album', missingFile: row.finding \}\)/);
  assert.doesNotMatch(review, /studio-missing-file/);
});

test('file move Review rows keep each old address and core text', async () => {
  const { fileMoveRows } = await import('../ui/review.js');
  const input = [
    { old: 'https://host/one.mp3', level: 'warning', text: 'Music Index has this file at the old address.' },
    { old: 'https://host/two.mp3', level: 'warning', text: 'Apps can get an error until Music Index reads the changed feed.' },
  ];
  assert.deepEqual(fileMoveRows(input), input.map((row) => ({ ...row, level: 'Warning', warning: true })));
  assert.deepEqual(fileMoveRows(), []);
});

test('both Review pages pass the typed title to the manual upload request', () => {
  const editor = shownSource('editor.js');
  const app = shownSource('app.js');
  assert.match(editor, /<\$\{ManualUploadSheet\} feedId=\$\{feedId\}[^\n]+guidTexts=\$\{guidTexts\}/);
  assert.match(app, /<\$\{ManualUploadSheet\} feedId=\$\{manualUpload\.feedId\}[^>]+guidTexts=\$\{guidTexts\}/);
  assert.match(editor, /diff_id: approved\.id, confirm_guid_change: guidText\(guidTexts, feedId, approved\.guid_change\)/);
});

test('the manual upload sheet shows the GUID confirmation step', () => {
  const editor = shownSource('editor.js');
  const sheet = editor.slice(editor.indexOf('export function ManualUploadSheet('));
  assert.match(sheet, /guidUnconfirmed && html`<div class="notice error" role="alert">/);
  assert.match(sheet, /Type the feed title in Review\./);
});

test('a bad key of the hosted feed stops no write (ADR 0378 item 5)', () => {
  const hosted = { field: 'persons/0/npub', value: 'x', key: true, hosted: true };
  const key = { field: 'persons/1/npub', value: 'y', key: true };
  const address = { field: 'link', value: 'z' };
  assert.equal(badFieldNotice([hosted]), null);
  assert.equal(badFieldNotice([address], new Set(['link'])), null);
  assert.deepEqual(badFieldNotice([hosted, key]), {
    rows: [key], title: 'Studio cannot write while a Nostr key is not correct.',
    text: 'Correct the fields with red text. Each Nostr key starts with npub1.',
  });
  assert.equal(badFieldNotice([address]).text, 'Correct the fields with red text. Each address starts with https:// or http://.');
  assert.deepEqual(badFieldNotice([address, key]).rows, [address, key]);
});

test('a draft with the bytes of the hosted feed has no write and no upload (ADR 0366 item 25)', () => {
  const diff = { changed: false, operations: [], blocked: [], feed_move: null };
  assert.equal(diffHasWork(null), false);
  assert.equal(diffHasWork(diff), false);
  assert.equal(diffHasWork({ ...diff, changed: true }), true);
  assert.equal(diffHasWork({ ...diff, operations: [{}] }), true);
  assert.equal(diffHasWork({ ...diff, feed_move: {} }), true);
});

test('each merge list shows linked page titles, roles, and link addresses', () => {
  const publisher = { remote_items: [
    { feed_guid: 'artist-guid', rel: 'artist' },
    { title: 'Label page', rel: 'label' },
  ] };
  const atom = [{ href: 'https://example.test/feed.xml', rel: 'self' }];
  const remote = [{ feed_url: 'https://example.test/other.xml', rel: 'hosting' }];
  const rows = mergeRows({
    kept: [{ id: 'publisher', key: 'publisher', mine: publisher }],
    incoming: [{ id: 'atom_links', key: 'atom_links', hosted: atom }],
    conflicts: [{ id: 'podroll', key: 'podroll', mine: { remote_items: remote }, hosted: null }],
  }, [{ podcast_guid: 'artist-guid', title: 'Artist page' }]);
  assert.equal(rows.kept[0].mine, 'Artist page (Artist), Label page (Label)');
  assert.equal(rows.incoming[0].hosted, 'https://example.test/feed.xml');
  assert.equal(rows.conflicts[0].mine, 'https://example.test/other.xml (Publisher)');
  assert.equal(rows.conflicts[0].hosted, 'none');
});

test('the two sides of a merge conflict never read the same', () => {
  const pair = (key, mine, hosted, roles) => {
    const [row] = mergeRows({ conflicts: [{ id: key, key, mine, hosted }] }, [], roles).conflicts;
    assert.notEqual(row.mine, row.hosted, `ADR 0129 item 5: the user compares the two values of "${key}". Fix mergeEntryText in review.js.`);
    return row;
  };
  const block = (split) => [{ value_type: 'lightning', method: 'keysend', recipients: [{ name: 'Ann', recipient_type: 'lnaddress', address: 'ann@example.test', split }], time_splits: [] }];
  assert.match(pair('values', block('50'), block('60')).mine, /Ann: ann@example\.test · .* · share 50/);
  const split = (start) => [{ start_time: start, duration: '60', remote_percentage: '95', remote_items: [{ feed_guid: 'g', title: 'Song' }], recipients: [] }];
  assert.equal(pair('time_splits', split('10'), split('20')).mine, 'Start time: 10, Duration: 60, Remote percentage: 95, Remote items: Song');
  const person = (href) => [{ name: 'Ann', role: 'Vocals', group: null, href, img: null, npub: null }];
  assert.equal(pair('persons', person('https://a.test'), person(null)).mine, 'Ann (Vocals) · Website: https://a.test');
  const transcript = (language) => [{ url: 'https://a.test/t.vtt', media_type: 'text/vtt', language, rel: null }];
  assert.equal(pair('transcripts', transcript('en'), transcript('fr')).hosted, 'https://a.test/t.vtt · File type: text/vtt · Language: fr');
  assert.equal(pair('fundings', [{ label: 'Tip', url: 'https://a.test' }], [{ label: 'Give', url: 'https://a.test' }]).mine, 'https://a.test · Label: Tip');
  assert.equal(pair('atom_links', [{ href: 'https://a.test', rel: 'self' }], [{ href: 'https://a.test', rel: 'hub' }]).mine, 'https://a.test · Relation: self');
  assert.equal(pair('images', [{ href: 'https://a.test/i.png', aspect_ratio: '1/1' }], [{ href: 'https://a.test/i.png', aspect_ratio: '16/9' }]).mine,
    'Address: https://a.test/i.png, Aspect ratio: 1/1');
  assert.equal(pair('remote_items', [{ feed_guid: 'g', item_guid: 'one' }], [{ feed_guid: 'g', item_guid: 'two' }]).mine, 'g · Track GUID: one');
  const link = (rel) => ({ remote_items: [{ feed_guid: 'g', title: 'Page', rel }] });
  const roles = { 'artist hosting': { roles: ['artist', 'hosting'] }, artist: { roles: ['artist'] } };
  assert.equal(pair('publisher', link('artist hosting'), link('artist'), roles).mine, 'Page (Artist, Publisher)');
  pair('publisher', link('artist'), link('Artist'), { artist: { roles: ['artist'] }, Artist: { roles: ['Artist'] } });
  const node = (middle) => `02${'a'.repeat(30)}${middle}${'b'.repeat(33)}`;
  const keysend = (middle) => [{ value_type: 'lightning', method: 'keysend', recipients: [
    { name: 'Ann', recipient_type: 'node', address: node(middle), split: '50' }], time_splits: [] }];
  assert.match(pair('values', keysend('1'), keysend('2')).mine, new RegExp(node('1')));
  const song = (guid) => [{ start_time: '10', duration: '60', remote_items: [{ feed_guid: 'g', item_guid: guid, title: 'Song' }], recipients: [] }];
  assert.match(pair('time_splits', song('one'), song('two')).mine, /Track GUID: one/);
  pair('persons', [{ name: 'Ann (Vocals)' }], [{ name: 'Ann', role: 'Vocals' }]);
  const key = (middle) => `npub1${'q'.repeat(25)}${middle}${'p'.repeat(32)}`;
  pair('persons', [{ name: 'Ann', npub: key('2') }], [{ name: 'Ann', npub: key('3') }]);
  pair('description', null, 'none');
  pair(null, null, { title: 'No track' });
  const [named] = mergeRows({ conflicts: [{ id: 'p', key: 'publisher', mine: { remote_items: [{ feed_guid: 'g', title: 'P', rel: 'artist' }] },
    hosted: { remote_items: [{ feed_guid: 'g', rel: 'artist' }] } }] }, [{ podcast_guid: 'g', title: 'P' }]).conflicts;
  assert.notEqual(named.mine, named.hosted);
});

test('Review shows the role of a credit with the name of the list', () => {
  const names = { vocalist: 'Vocalist', editor: 'Editor' };
  setRoleNames({ role: (role, group) => names[role.toLowerCase()] && (group?.toLowerCase() === 'writing' ? 'Text editor' : names[role.toLowerCase()]),
    group: (group) => (group.toLowerCase() === 'writing' ? 'Writing' : undefined) });
  try {
    const why = 'musicindex ADR 0162 R-LANG-10 item 4: use entryName and valueText in crates/api/ui/review.js.';
    const track = { kind: 'track', name: 'Song', position: 1 };
    const credit = (values) => ({ op: 'changed', path: 'img', name: 'Ann', entry: 'vocalist', credit_group: '', old: null, new: 'https://a.example/a.png', ...values });
    assert.equal(changeRow(track, credit(), null).label, 'Ann · Vocalist', why);
    assert.equal(changeRow({ kind: 'credits', name: 'Ann' }, credit({ entry: 'editor', credit_group: 'writing' }), null).label, 'Text editor',
      'musicindex ADR 0162 R-LANG-10 item 5: credit_group selects the name of Editor.');
    assert.equal(changeRow(track, { op: 'changed', path: 'recipients.split', entry: 'vocalist', old: 1, new: 2 }, null).label, 'vocalist',
      'A recipient with the name of a role is not a credit.');
    const role = (from, to) => changeRow({ kind: 'credits', name: 'Ann' }, credit({ path: 'role', old: from, new: to }), null).text;
    assert.match(role('Field Recordist', 'vocalist'), /Field Recordist.*Vocalist/, why);
    assert.match(role('vocalist', 'Vocalist'), /vocalist.*Vocalist/, 'The user must see a change of the letter case.');
    const merge = (mine, hosted) => mergeRows({ conflicts: [{ id: 'c', track: null, key: 'persons', mine, hosted }] }).conflicts[0];
    const ann = (role) => [{ name: 'Ann', role }];
    assert.match(merge(ann('vocalist'), []).mine, /Ann.*Vocalist/, why);
    const forms = merge(ann('vocalist'), ann('Vocalist'));
    assert.notEqual(forms.mine, forms.hosted, 'The two sides of a conflict must differ.');
    const sites = merge([{ name: 'Ann', role: 'vocalist', href: 'https://a.example' }], [{ name: 'Ann', role: 'Vocalist', href: 'https://b.example' }]);
    assert.match(sites.mine, /vocalist/, 'Two forms of a role show the feed text, also when a different field changes. Fix mergeEntryText in crates/api/ui/review.js.');
    assert.match(sites.hosted, /Vocalist/, why);
    const groups = merge([{ name: 'Ann', role: 'vocalist', group: 'writing', href: 'https://a.example' }], [{ name: 'Ann', role: 'vocalist', group: 'Writing', href: 'https://b.example' }]);
    assert.match(groups.mine, /writing/, 'Two forms of a group show the feed text. Fix mergeEntryText in crates/api/ui/review.js.');
    const second = merge([...ann('VOCALIST'), ...ann('vocalist')], ann('VOCALIST'));
    assert.match(second.mine, /VOCALIST.*vocalist/, why);
    assert.match(second.hosted, /VOCALIST/, 'A credit with no change has the same text on the two sides. Fix mergeEntryText in crates/api/ui/review.js.');
    const video = credit({ path: 'role', entry: 'vocalist', credit_group: 'music', old_credit_group: 'writing', old: 'editor', new: 'vocalist' });
    assert.match(changeRow({ kind: 'credits', name: 'Ann' }, video, null).text, /Text editor.*Vocalist/,
      'musicindex ADR 0162 R-LANG-10 item 5: the old group selects the name of the old role. Fix changeTexts in crates/api/ui/review.js.');
    assert.doesNotMatch(role('', null), /\$/, 'A removed empty role has no text of the feed.');
    const three = { ...track, changes: [0, 1, 2].map((i) => credit({ path: 'role', entry_index: i, entry: 'vocalist', old: 'Vocalist', new: 'vocalist' })) };
    assert.match(fieldRows([three], null)[0].summary, /vocalist/, 'The line of many changes shows the feed text when the two names are equal. Fix fieldRows in crates/api/ui/review.js.');
    const editors = { ...track, changes: ['writing', 'writing', 'writing', 'video'].map((group, i) =>
      credit({ path: 'role', entry_index: i, entry: 'editor', credit_group: group, old: 'author', new: 'editor' })) };
    const [shown] = fieldRows([editors], null);
    assert.match(shown.summary, /3.*Text editor/, 'musicindex ADR 0162 R-LANG-10 item 5: one line has the credits with one shown name. Fix cluster in crates/api/ui/review.js.');
    assert.match(shown.rows[0].text, /Editor/, why);
  } finally {
    setRoleNames(null);
  }
});
