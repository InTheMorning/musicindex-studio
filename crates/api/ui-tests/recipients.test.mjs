// The model of the Recipients pages (ADR 0207, task 054c).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  isFee,
  recipientRow, rowLines, placesText, useRow, outcomeText, causeText, blockedText,
  initialStatuses, refreshedStatuses, hasWrittenFeed, addressLines, lnaddressOf, nodeOf, recipientTitle, lookupHint, memberStart, startType, operationLine, suggestionField, breakParts, OTHER_ADDRESS, startWrite, finishWrite, setAfterWrite, nextToWrite, statusText, writableIds, writeLabel, retryStatuses, nameOf, statusError, requiredWritePending, pendingWriteDependencies,
  walletActions, walletSheet, walletSheetStart, walletTypeChange, walletDetailsLine, walletSheetBody, walletSheetReady, WALLET_TYPES, addressProblem, customKeyHint, shareParts, percentages, feeLine, percentText, startSplits,
} from '../ui/recipients.js';
import { memberLine } from '../ui/people.js';
import { shownSource } from './shown.mjs';

test('wallet operations show the feed type before its uses', () => {
  const uses = [
    { feed_id: 1, feed_type: 'music', role_kind: { label: 'Artist', dot: 'artist' }, channel: true, items: 12, writable: true },
    { feed_id: 2, feed_type: 'podcast', live_items: 1, writable: false },
    { feed_id: 3, feed_type: 'publisher', role_kind: { label: 'Artist', dot: 'artist' }, channel: true, writable: true },
    { feed_id: 4, feed_type: 'publisher', role_kind: null, channel: true, writable: true },
    { feed_id: 5, feed_type: 'publisher', role_kind: { label: 'Studio', dot: 'feed' }, channel: true, writable: true },
  ];
  assert.deepEqual(walletSheet('rename', uses).rows.map((row) => row.lines), [
    ['Release · Channel · 12 tracks'], ['Podcast · 1 live item · Read-only'], ['Artist · Channel'], ['Feed · Channel'], ['Studio · Channel'],
  ]);
});

const equalParts = (count) => Array.from({ length: count }, (_, i) => ({ name: `R${i}`, address: `r${i}`, split: '1' }));
const VALUE_5 = 'musicindex ADR 0075 R-VALUE-5: each recipient gets n / S x 100, and S includes the fee shares. Fix percentages in recipients.js.';
const block = (rows) => rows.map(([split, fee], i) => ({ name: `R${i}`, split: split === null ? null : String(split), fee: fee ? 'true' : null }));
const round = (list) => list.map((p) => (p === null ? null : Math.round(p * 100) / 100));

test('the split uses the shares method of musicindex ADR 0075 R-VALUE-5', () => {
  // The cases of musicindex-research value-split-fee-2026-11-15.md, column "BMB and Podverse v5".
  assert.deepEqual(round(percentages(block([[100], [100], [10, true]]))), [47.62, 47.62, 4.76], VALUE_5);
  assert.deepEqual(round(percentages(block([[50], [50], [5, true], [5, true]]))), [45.45, 45.45, 4.55, 4.55], VALUE_5);
  assert.deepEqual(round(percentages(block([[90], [10], [0.5, true]]))), [89.55, 9.95, 0.5], VALUE_5);
  assert.deepEqual(round(percentages(block([[100], [150, true]]))), [40, 60], VALUE_5);
  assert.deepEqual(round(percentages(block([[49], [46], [5], [1, true]]))), [48.51, 45.54, 4.95, 0.99], VALUE_5);
  assert.deepEqual(percentages(block([[10, true]])), [100], 'musicindex ADR 0075 R-VALUE-5 item 5: one recipient gets 100 %. Fix percentages in recipients.js.');
  assert.deepEqual(percentages(block([['x'], [3], [null], [-1]])), [null, 100, null, null], 'musicindex ADR 0075 R-VALUE-5 item 3: a share that is not valid gives no percentage and counts as 0. Fix percentages in recipients.js.');
  assert.deepEqual(percentages(block([[0], [0]])), [null, null], 'musicindex ADR 0075 R-VALUE-5 item 4: S of 0 gives no percentage. Fix percentages in recipients.js.');
});

test('payment address types follow ADR 0217 and reject values with the wrong form', () => {
  assert.deepEqual(WALLET_TYPES.map(([type]) => type), ['lnaddress', 'node']);
  assert.equal(addressProblem('node', 'a'.repeat(66)), null);
  assert.equal(addressProblem('lnaddress', 'name@getalby.com'), null);
  assert.deepEqual(addressProblem('node', 'name@getalby.com'), { reason: 'This is an LNURL address.', otherType: 'lnaddress' });
  for (const value of ['', 'a@b@c', 'a @b.com', 'a@b/c']) {
    assert.ok(addressProblem('lnaddress', value), `refuses ${JSON.stringify(value)}`);
  }
});

test('the payment type panel gives the texts and examples of ADR 0217 item 8', async () => {
  const { readFileSync } = await import('node:fs');
  const panel = shownSource('peoplepages.js');
  const values = shownSource('values.js');
  for (const text of ['Looks like an email address. Most wallet apps give you one. Some apps call it a Lightning address.',
    'name@getalby.com', 'In your wallet app, under Receive.',
    'A code of 66 letters and numbers. You have one when you run a Lightning node, or when a node service gives you one.',
    '031ce2f1…1d9dc0d5', 'In the settings of your node.']) assert.ok(panel.includes(text), text);
  assert.match(values, /recipient \|\| \{ recipient_type: 'lnaddress' \}/);
});

test('a percentage has one decimal place, also below 1 % (musicindex ADR 0075 R-VALUE-5 item 1)', () => {
  const fix = 'musicindex ADR 0075 R-VALUE-5 item 1 and ADR 0082 R-ROUTES-4 item 4: one decimal place, then a no-break space and "%". Fix percentText in recipients.js.';
  assert.equal(percentText(0.5), '0.5\u00a0%', fix);
  assert.equal(percentText(0.99), '1.0\u00a0%', fix);
  assert.equal(percentText(0.04), '0.0\u00a0%', fix);
  assert.equal(percentText(47.619), '47.6\u00a0%', fix);
  assert.equal(percentText(100), '100.0\u00a0%', fix);
  assert.equal(percentText(null), '—', fix);
});

test('the fee line names each fee and says that it comes out of the payment (musicindex ADR 0075 R-VALUE-5 item 7)', () => {
  const fix = 'musicindex ADR 0075 R-VALUE-5 item 7. Fix feeLine in recipients.js.';
  assert.equal(feeLine(block([[100], [100], [10, true]])), 'Fee: R2 4.8\u00a0%. The fee comes out of the payment, not on top of it.', fix);
  assert.equal(feeLine(block([[50], [50], [5, true], [5, true]])), 'Fees: R2 4.5\u00a0%, R3 4.5\u00a0%. The fees come out of the payment, not on top of it.', fix);
  assert.equal(feeLine(block([[100], [100]])), null, fix);
});

const SHARE_BAR = 'ADR 0133: "Other" holds at most 10 % and each part of 5 % or more stays visible. Check shareParts in recipients.js.';

test('the share bar shows each equal part, and the legend gives the sum of the rest', () => {
  const { shown, legend } = shareParts(equalParts(6));
  assert.equal(shown.length, 6, SHARE_BAR);
  assert.ok(shown.every((p) => !p.other), SHARE_BAR);
  assert.deepEqual(legend.slice(0, 3).map((p) => p.name), ['R0', 'R1', 'R2'], SHARE_BAR);
  assert.equal(legend[3].more, 3, SHARE_BAR);
  assert.ok(Math.abs(legend[3].percent - 50) < 0.001, SHARE_BAR);
});

test('the share bar has the sequence of the rows', () => {
  const recipients = [['Small', '1', null], ['Fee', '50', 'true'], ['Big', '99', null]]
    .map(([name, split, fee]) => ({ name, split, fee }));
  assert.deepEqual(shareParts(recipients).shown.map((p) => p.name), ['Big', 'Small', 'Fee'], 'ADR 0144 item 4');
});

test('the share bar folds only small parts, up to 10 %', () => {
  const recipients = [['A', 80], ['B', 5], ['C', 3], ['D', 3], ['E', 3], ['F', 3], ['G', 3]]
    .map(([name, split]) => ({ name, split: String(split) }));
  const { shown } = shareParts(recipients);
  const other = shown.find((p) => p.other);
  assert.deepEqual(shown.filter((p) => !p.other).map((p) => p.name), ['A', 'B', 'C', 'D'], SHARE_BAR);
  assert.equal(other.members.length, 3, SHARE_BAR);
  assert.ok(other.percent <= 10, SHARE_BAR);
});

test('one small part keeps its name, and the bar has a limit of parts', () => {
  const one = shareParts([{ name: 'A', split: '98' }, { name: 'B', split: '2' }]);
  assert.deepEqual(one.shown.map((p) => p.name), ['A', 'B'], SHARE_BAR);
  assert.equal(one.legend.length, 2, SHARE_BAR);
  const many = shareParts(equalParts(100)).shown;
  assert.equal(many.length, 21, 'ADR 0133: the bar shows at most 20 parts and "Other".');
  assert.ok(many.at(-1).other, 'ADR 0133: the bar shows at most 20 parts and "Other".');
});

test('the row of a used recipient gives the title, the count and the lines', () => {
  const row = recipientRow({ name: 'Ann', recipient_type: 'lnaddress', address: 'ann@example.com', feeds: 3, saved_id: null });
  assert.deepEqual(row, { title: 'Ann', count: '3 feeds', lines: ['LNURL address ann@example.com'], warning: null },
    'ADR 0322 item 24: keep the recipient row fields and add a null warning for an open node.');
  assert.equal(recipientRow({ name: 'Ann', address: 'a', feeds: 1 }).count, '1 feed');
});

test('the count of a saved recipient that no feed uses says so', () => {
  const row = recipientRow({ name: 'Cara', recipient_type: 'node', address: `02ab12cd${'0'.repeat(54)}5678`, feeds: 0, saved_id: 4 });
  assert.equal(row.count, 'Saved, not used');
  assert.deepEqual(row.lines, ['Node address 02ab12cd00…00005678'],
    'musicindex ADR 0076 R-ADDRESS-1: a node key with no provider shows its first 10 and its last 8 characters. Use shortKey.');
  assert.equal(recipientRow({ name: 'Dan', address: '03cd', feeds: 0, saved_id: null }).count, '0 feeds',
    'ADR 0207 item 9: only a saved recipient shows "Saved, not used". Give the number of feeds for each other recipient.');
});

test('the places text of a feed with the channel and 12 tracks', () => {
  assert.equal(placesText({ channel: true, items: 12, live_items: 0 }), 'Channel · 12 tracks');
  assert.equal(placesText({ channel: true, items: 1, live_items: 2 }), 'Channel · 1 track · 2 live items');
});

test('the places text of a feed with only live items', () => {
  assert.equal(placesText({ channel: false, items: 0, live_items: 1 }), '1 live item');
  assert.equal(useRow({ title: 'Show', channel: false, items: 0, live_items: 3, writable: false }).text, '3 live items · Read-only');
});

test('the outcome text of each cause of task 054a', () => {
  const causes = ['no_recipient', 'has_recipient', 'has_new_address', 'has_new_name', 'no_credit', 'no_value_block', 'only_fees',
    'split_not_number', 'bad_percent', 'in_open_change_set', 'no_node_recipient'];
  const seen = new Set();
  for (const cause of causes) {
    const text = causeText({ cause });
    assert.ok(text.length > 20 && text !== causeText({ cause: 'unknown' }), `the cause ${cause} needs its own text`);
    assert.ok(!seen.has(text), `the cause ${cause} needs a text that is different`);
    seen.add(text);
    assert.deepEqual(outcomeText({ outcome: 'not_changed', cause: { cause } }), { changed: false, text: `Not changed · ${text}` });
  }
  assert.equal(causeText({ cause: 'cannot_start', reason: 'the feed is not loaded' }), 'Studio cannot start the change: the feed is not loaded');
  assert.equal(outcomeText({ outcome: 'changed', channel: true, items: 2, live_items: 0 }).text, 'Changed · Channel · 2 tracks');
});

test('a feed that Studio cannot write gives its cause', () => {
  assert.match(blockedText('read_only_no_host'), /file host/);
  assert.match(blockedText('vault_locked'), /Unlock Studio/);
  assert.equal(blockedText(null), null);
});

const set = {
  feeds: [
    { feed_id: 1, outcome: { outcome: 'changed', channel: true, items: 0, live_items: 0 }, blocked: null, written_at: null },
    { feed_id: 2, outcome: { outcome: 'changed', channel: true, items: 0, live_items: 0 }, blocked: null, written_at: null },
    { feed_id: 3, outcome: { outcome: 'not_changed', cause: { cause: 'no_recipient' } }, blocked: null, written_at: null },
    { feed_id: 4, outcome: { outcome: 'changed', channel: true, items: 0, live_items: 0 }, blocked: 'read_only_no_host', written_at: null },
  ],
};

test('only a changed feed that is not blocked needs a write', () => {
  assert.deepEqual(writableIds(set), [1, 2]);
  // A button label uses title case (musicindex ADR 0085 R-CASE-1, ADR 0203 item 79).
  assert.equal(writeLabel(2), 'Write 2 Feeds');
  assert.equal(writeLabel(1), 'Write 1 Feed');
});

test('ADR 0293 item 30 writes a release before its linked pages', () => {
  const changeSet = { write_order: [2, 1, 3], feeds: [
    { feed_id: 1, medium: 'publisher', outcome: { outcome: 'changed' }, blocked: null, written_at: null },
    { feed_id: 2, medium: 'music', outcome: { outcome: 'changed' }, blocked: null, written_at: null },
    { feed_id: 3, medium: 'publisher', outcome: { outcome: 'changed' }, blocked: null, written_at: null },
  ] };
  assert.equal(nextToWrite(initialStatuses(changeSet), changeSet.write_order), 2);
});

test('the write status after one failure keeps the next feed Waiting', () => {
  let statuses = initialStatuses(set);
  assert.deepEqual(Object.keys(statuses), ['1', '2']);
  assert.equal(statusText(statuses[1]), 'Waiting');
  assert.equal(nextToWrite(statuses, [1, 2]), 1);
  statuses = startWrite(statuses, 1);
  assert.equal(statusText(statuses[1]), 'Writing');
  assert.equal(statusText(statuses[2]), 'Waiting');
  statuses = finishWrite(statuses, 1, 'The hosted file changed.');
  assert.equal(statusText(statuses[1]), 'Not finished');
  assert.equal(statusError(statuses[1]), 'The hosted file changed.');
  assert.equal(statusText(statuses[2]), 'Waiting');
  assert.equal(nextToWrite(statuses, [1, 2]), 2);
  assert.deepEqual(finishWrite(statuses, 1, 'The hosted file changed.', null, { draft_started: 1 })[1].conflict, { draft_started: 1 },
    'ADR 0370 items 38 to 40: the failed row keeps the conflict, which opens the merge. Correct finishWrite in recipients.js.');
  statuses = finishWrite(startWrite(statuses, 2), 2, null);
  assert.equal(statusText(statuses[2]), 'Written');
  assert.equal(nextToWrite(statuses, [1, 2]), null);
  assert.equal(retryStatuses(statuses)[1].state, 'waiting');
});

test('the change set closes with its last write (UI finding 153)', async () => {
  const open = { id: 3, open: true, feeds: [] };
  const fail = (status) => async () => { throw Object.assign(new Error('x'), { status }); };
  const owner = 'UI finding 153: fix setAfterWrite in recipients.js. A closed set has no Discard.';
  assert.deepEqual(await setAfterWrite(open, fail(404)), { ...open, open: false }, owner);
  assert.deepEqual(await setAfterWrite(open, fail(500)), open, owner);
  assert.deepEqual(await setAfterWrite(open, async () => ({ id: 3, open: true, feeds: [1] })), { id: 3, open: true, feeds: [1] }, owner);
});

const wallet = {
  name: null, address: '02ab12cd34ef5678', recipient_type: 'node', custom_key: '906608', custom_value: '01abc', feeds: 7,
  addresses: [
    { address: 'tj@getalby.com', recipient_type: 'lnaddress', name: null, custom_key: null, custom_value: null },
    { address: '02ab12cd34ef5678', recipient_type: 'node', name: 'TJ node', custom_key: '906608', custom_value: '01abc' },
  ],
};

test('a wallet of two addresses gives its title, row and lines', () => {
  assert.equal(recipientTitle(wallet), 'No name');
  assert.deepEqual(addressLines(wallet), [
    { label: 'LNURL address', type: 'lnaddress', address: 'tj@getalby.com', account: null },
    { label: 'Node address', type: 'node', address: '02ab12cd34ef5678', account: '01abc' }],
  'ADR 0207 item 41: the header shows the full key and the account.');
  assert.equal(lnaddressOf(wallet), 'tj@getalby.com');
  assert.equal(nodeOf(wallet), '02ab12cd34ef5678');
  const row = recipientRow({ ...wallet, name: 'TJ Doerfel' });
  assert.equal(row.count, '7 feeds');
  assert.deepEqual(row.lines, ['LNURL address tj@getalby.com', 'Node address 02ab12cd34ef5678 · account 01abc'],
    'musicindex ADR 0076 R-ADDRESS-1 item 2: a text of 20 characters or fewer shows in full.');
  const keyFirst = { ...wallet, addresses: [wallet.addresses[1], wallet.addresses[0]] };
  assert.equal(recipientRow(keyFirst).lines[0], 'LNURL address tj@getalby.com',
    'ADR 0207 item 40: the LNURL address is first in the row.');
  assert.equal(addressLines(keyFirst)[0].label, 'LNURL address',
    'ADR 0207 item 41: the header has the lines of item 7, the LNURL address first.');
});

const keyA = '03d55f4d0000000000000000000000000000000000000000000000000000aa67';

test('rowLines gives a provider node with its domain and its account', () => {
  const entry = { address: keyA, addresses: [
    { address: keyA, recipient_type: 'node', provider: 'fountain.fm', custom_value: '01IMQkt4BFzAiSynxcQQqd' },
    { address: 'boostbot@fountain.fm', recipient_type: 'lnaddress' }] };
  assert.deepEqual(rowLines(entry), ['LNURL address boostbot@fountain.fm', 'fountain.fm node · account 01IMQkt4BFzAiSynxcQQqd'],
    'ADR 0207 item 40: a provider node shows its domain and no key.');
  assert.deepEqual(addressLines(entry)[1], { label: 'fountain.fm node', address: keyA, account: '01IMQkt4BFzAiSynxcQQqd' },
    'ADR 0207 item 41: the header shows the full key of a provider node, after the LNURL address.');
});

test('a wallet puts paid addresses first and names an unused Lightning address', () => {
  const entry = { addresses: [
    { address: 'free@example.com', recipient_type: 'lnaddress', feeds: 0 },
    { address: '02paid', recipient_type: 'node', provider: 'fountain.fm', feeds: 7 },
    { address: 'paid@example.com', recipient_type: 'lnaddress', feeds: 1 },
  ] };
  assert.deepEqual(rowLines(entry), [
    'LNURL address paid@example.com · 1 feed pays this',
    'fountain.fm node · 7 feeds pay this',
    'Can use free@example.com',
  ], 'ADR 0290 items 11 to 13: sort paid members first and label unused Lightning addresses. Fix membersOf and memberText.');
  assert.deepEqual(addressLines(entry), [
    { label: 'LNURL address', type: 'lnaddress', address: 'paid@example.com', account: null, suffix: ' · 1 feed pays this' },
    { label: 'fountain.fm node', address: '02paid', account: null, suffix: ' · 7 feeds pay this' },
    { label: 'Can use', address: 'free@example.com', account: null },
  ], 'ADR 0290 items 11 to 14: use the same order and count text in the wallet page head. Fix addressLines.');
});

test('an unused address alone is not a "Can use" line', () => {
  assert.deepEqual(rowLines({ addresses: [{ address: 'saved@example.com', recipient_type: 'lnaddress', feeds: 0 }] }),
    ['LNURL address saved@example.com'],
    'ADR 0290 item 12: "Can use" applies only in a wallet that has a paid address. Fix membersOf.');
  assert.equal(memberLine({ address: 'x@example.com', recipient_type: 'lnaddress', feeds: 0 }).label, 'LNURL address',
    'ADR 0290 item 12: memberLine outside a wallet row keeps "LNURL address". Fix memberLine.');
});

test('a wallet with paid addresses only has no feed count text', () => {
  const entry = { addresses: [
    { address: 'node', recipient_type: 'node', feeds: 2 },
    { address: 'paid@example.com', recipient_type: 'lnaddress', feeds: 1 },
  ] };
  assert.deepEqual(rowLines(entry), ['LNURL address paid@example.com', 'Node address node'],
    'ADR 0290 item 13: omit feed counts when all wallet addresses have feeds. Fix membersOf and memberText.');
  assert.deepEqual(addressLines(entry).map(({ label, address, account }) => ({ label, address, account })), [
    { label: 'LNURL address', address: 'paid@example.com', account: null },
    { label: 'Node address', address: 'node', account: null },
  ], 'ADR 0290 item 14: keep the paid-first order in the wallet page head. Fix addressLines.');
});

test('rowLines gives a node with no provider and no account', () => {
  assert.deepEqual(rowLines({ address: keyA, recipient_type: 'node' }), ['Node address 03d55f4d00…0000aa67'],
    'ADR 0207 item 40 and musicindex ADR 0076 R-ADDRESS-1: a node with no provider shows its short key. Use shortKey.');
});

test('rowLines gives a node with no provider and an account', () => {
  assert.deepEqual(rowLines({ address: keyA, recipient_type: 'node', custom_value: 'abc' }), ['Node address 03d55f4d00…0000aa67 · account abc']);
});

test('the operation form starts at the member of the wallet with the type of the menu', () => {
  assert.equal(startType(wallet, 'change_address'), 'node');
  assert.equal(startType(wallet, 'add'), 'lnaddress');
  assert.deepEqual(memberStart(wallet, 'node'), { address: '02ab12cd34ef5678', custom_key: '906608', custom_value: '01abc' });
  assert.deepEqual(memberStart(wallet, 'lnaddress'), { address: 'tj@getalby.com', custom_key: '', custom_value: '' });
  // An LNURL address with a found lookup: the key of the wallet is a node
  // key that no feed has, so the form starts at the LNURL address.
  const looked = { name: null, address: '03cd', recipient_type: 'lnaddress', custom_key: '906608', custom_value: '01xyz', feeds: 1,
    addresses: [{ address: 'm@fountain.fm', recipient_type: 'lnaddress', name: null, custom_key: null, custom_value: null, lookup: 'found' }] };
  assert.equal(startType(looked, 'change_address'), 'lnaddress',
    'ADR 0207 item 47: the start values come from the members of the wallet, not from its key.');
  assert.deepEqual(memberStart(looked, 'lnaddress'), { address: 'm@fountain.fm', custom_key: '', custom_value: '' });
  assert.deepEqual(memberStart(looked, 'node'), { address: '', custom_key: '', custom_value: '' });
});

test('an entry with no addresses gives one line', () => {
  const entry = { name: null, address: '03cd', recipient_type: 'node' };
  assert.equal(recipientTitle(entry), '03cd');
  assert.deepEqual(addressLines(entry), [{ label: 'Node address', type: 'node', address: '03cd', account: null }]);
  assert.equal(lnaddressOf(entry), null);
  assert.equal(nodeOf(entry), null);
});

test('the lookup hint has the text of ADR 0203 item 84', () => {
  assert.equal(lookupHint('chadf@getalby.com'),
    'Studio found no payment details for this address at getalby.com. Some apps cannot pay it.');
});

test('the suggestion field gives a menu with suggestions and a text field with none (ADR 0097)', () => {
  const none = suggestionField([]);
  assert.equal(none.menu, false);
  assert.equal(none.start, '');
  assert.equal(none.hint, 'Studio found no LNURL address for this wallet.');
  assert.equal(suggestionField(null).menu, false);
  const some = suggestionField([
    { address: 'ann@fountain.fm', sources: ['collection', 'provider'] },
    { address: 'ann@pay.example', sources: ['nostr'] },
  ]);
  assert.equal(some.menu, true);
  assert.equal(some.start, 'ann@fountain.fm');
  assert.deepEqual(some.options, [
    ['ann@fountain.fm', 'ann@fountain.fm'],
    ['ann@pay.example', 'ann@pay.example'],
    [OTHER_ADDRESS, 'Other address'],
  ]);
  assert.equal(some.hints['ann@fountain.fm'], 'Studio found this address in your feeds and at the node provider. It pays the same wallet.');
  assert.equal(some.hints['ann@pay.example'], 'Studio found this address in a Nostr profile. It pays the same wallet.');
  assert.equal(some.hints[OTHER_ADDRESS], undefined);
});

test('a title breaks after its @', () => {
  assert.deepEqual(breakParts('empatheyes@fountain.fm'), ['empatheyes@', 'fountain.fm']);
  assert.deepEqual(breakParts('StevenB'), ['StevenB']);
  assert.deepEqual(breakParts(null), ['']);
});

test('the new operation and the new cause have texts', () => {
  assert.equal(operationLine({ kind: 'use_lnaddress', address: 'a@b.c' }, 'TJ'),
    'Studio replaces the node key of TJ with a@b.c in the selected feeds.');
  assert.equal(causeText({ cause: 'no_node_recipient' }), 'Each value block has the LNURL address already.');
});

test('the address lines of a row and of a header are one function (ADR 0203 item 83)', () => {
  const entry = { address: keyA, addresses: [
    { address: keyA, recipient_type: 'node', provider: 'fountain.fm', custom_value: '01ab' },
    { address: 'bot@fountain.fm', recipient_type: 'lnaddress' }] };
  assert.deepEqual(rowLines(entry), ['LNURL address bot@fountain.fm', 'fountain.fm node · account 01ab']);
  assert.deepEqual(addressLines(entry).map((l) => l.label), ['LNURL address', 'fountain.fm node']);
});

test('the type menu of a wallet sheet gives Node Address and LNURL Address (ADR 0203 item 82)', () => {
  assert.deepEqual(WALLET_TYPES, [['lnaddress', 'LNURL Address'], ['node', 'Node Address']]);
  assert.equal(customKeyHint(), 'Most wallets do not need it. Copy it from your wallet when it gives one.');
});

test('the page of a wallet has the five operations, the last one destructive (ADR 0203 item 74)', () => {
  const actions = walletActions(wallet);
  assert.deepEqual(actions.map((a) => [a.kind, a.label, a.role]), [
    ['change_address', 'Change Address', 'action'],
    ['rename', 'Rename', 'action'],
    ['use_lnaddress', 'Use the LNURL Address', 'action'],
    ['add', 'Add to All Releases', 'action'],
    ['remove', 'Remove from Feeds', 'destructive']]);
  assert.ok(!walletActions({ address: 'a@b.c', recipient_type: 'lnaddress' }).some((a) => a.kind === 'use_lnaddress'),
    'ADR 0207: a wallet with no node key has nothing to replace.');
});

test('each sheet of a wallet lists the feeds, each selected, and counts them in its button (ADR 0203 item 74)', () => {
  const uses = [
    { feed_id: 1, title: 'One', channel: true, items: 2, live_items: 0, writable: true, node: true },
    { feed_id: 2, title: '', channel: false, items: 0, live_items: 1, writable: false, node: true }];
  for (const kind of ['change_address', 'rename', 'use_lnaddress', 'remove']) {
    const sheet = walletSheet(kind, uses);
    assert.deepEqual(sheet.rows.map((r) => [r.id, r.checked]), [[1, true], [2, true]]);
    assert.equal(sheet.button, 'Review in 2 Feeds');
  }
  assert.deepEqual(walletSheet('rename', uses).rows[0], { id: 1, title: 'One', lines: ['Channel · 2 tracks'], checked: true });
  assert.equal(walletSheet('rename', [uses[0]]).button, 'Review in 1 Feed');
  assert.equal(walletSheet('add', uses).title, 'Add to All Releases');
  assert.deepEqual(walletSheet('add', uses).rows, [], 'The feeds of Add to All Releases come from the artist or label that the user selects.');
});

test('Use the LNURL Address lists only feeds that change (ADR 0243 item 16)', () => {
  const uses = [
    { feed_id: 1, title: 'One', channel: true, items: 0, live_items: 0, writable: true, node: true },
    { feed_id: 2, title: 'Two', channel: true, items: 0, live_items: 0, writable: true, node: false },
    { feed_id: 3, title: 'Three', channel: true, items: 0, live_items: 0, writable: true, node: true }];
  const lnurl = walletSheet('use_lnaddress', uses);
  assert.deepEqual(lnurl.rows.map((row) => row.id), [1, 3], 'ADR 0243 item 16: fix walletSheet to filter feeds with node: false');
  assert.equal(lnurl.button, 'Review in 2 Feeds', 'ADR 0243 item 16: fix walletSheet button count');
  assert.equal(lnurl.note, '1 feed pays this address already.', 'ADR 0243 item 16: fix walletSheet note');
  const changeAddress = walletSheet('change_address', uses);
  assert.equal(changeAddress.rows.length, 3, 'ADR 0243 item 16: fix walletSheet so Change Address keeps every feed');
  assert.equal(changeAddress.note, undefined, 'ADR 0243 item 16: fix walletSheet so Change Address has no note');
});

test('the fields of a wallet sheet start at the member with the type and give the body of the route', () => {
  const fields = walletSheetStart('change_address', wallet);
  assert.equal(fields.type, 'node');
  assert.equal(fields.address_node, '02ab12cd34ef5678');
  assert.equal(fields.address_lnaddress, 'tj@getalby.com');
  assert.deepEqual(walletSheetBody('change_address', { ...fields, address_node: ' 03ff ', custom_value: '' }),
    { kind: 'change_address', address: '03ff', custom_key: '906608', custom_value: null, recipient_type: 'node' });
  const toAddress = walletTypeChange(wallet, fields, 'lnaddress');
  assert.equal(toAddress.address_node, fields.address_node);
  assert.equal(toAddress.address_lnaddress, fields.address_lnaddress);
  assert.deepEqual(walletSheetBody('change_address', toAddress),
    { kind: 'change_address', address: 'tj@getalby.com', custom_key: null, custom_value: null, recipient_type: 'lnaddress' });
  assert.equal(walletTypeChange(wallet, { ...fields, address_node: 'typed' }, 'lnaddress').address_node, 'typed');
  assert.equal(walletSheetStart('use_lnaddress', wallet).address, 'tj@getalby.com');
  assert.deepEqual(walletSheetBody('remove', fields), { kind: 'remove' });
});

test('Add to All Releases needs a percentage, an address and one feed; its details have a summary line', () => {
  const fields = { ...walletSheetStart('add', wallet), percent: '' };
  assert.equal(walletSheetReady('add', fields, [1]), false);
  assert.equal(walletSheetReady('add', { ...fields, percent: '5' }, []), false);
  assert.equal(walletSheetReady('add', { ...fields, percent: '5' }, [1]), true);
  assert.equal(walletSheetReady('remove', fields, [1]), true);
  assert.equal(walletDetailsLine({ type: 'lnaddress', address: 'tj@getalby.com' }), 'LNURL Address · tj@getalby.com');
  assert.equal(walletDetailsLine({ type: 'node', address: '' }), 'Node Address · No address yet');
  assert.equal(walletSheetBody('add', { ...fields, percent: '5', name: ' ' }).percent, 5);
});

test('after an unlock, a feed that the vault blocked can be written and a written feed stays written', () => {
  const changed = { outcome: 'changed', channel: true, items: 0, live_items: 0 };
  const locked = { feeds: [
    { feed_id: 1, outcome: changed, blocked: 'vault_locked', written_at: null },
    { feed_id: 2, outcome: changed, blocked: null, written_at: null },
  ] };
  const before = { ...initialStatuses(locked), 2: { state: 'written' } };
  assert.deepEqual(writableIds(locked), [2]);
  const open = { feeds: locked.feeds.map((f) => ({ ...f, blocked: null })) };
  assert.deepEqual(refreshedStatuses(before, open), { 1: { state: 'waiting' }, 2: { state: 'written' } },
    'A feed that the vault blocked must be waiting after the unlock. Check refreshedStatuses in recipients.js.');
  const reopened = { feeds: open.feeds.map((f) => ({ ...f, reopened: f.feed_id === 2 })) };
  assert.deepEqual(refreshedStatuses(before, reopened)[2], { state: 'waiting' },
    'Finding 254, ADR 0383 item 91: a feed that a later Catalog change reopened must be written again. Check refreshedStatuses in recipients.js.');
  const blocked = { feeds: reopened.feeds.map((f) => ({ ...f, blocked: 'locked' })) };
  assert.equal(refreshedStatuses(before, blocked)[2], undefined,
    'Finding 254: a reopened feed that the vault blocks is not written. Check refreshedStatuses in recipients.js.');
  assert.equal(hasWrittenFeed(reopened, {}), true,
    'Finding 254: Discard must ask when a feed of the set was written before. Check hasWrittenFeed in recipients.js.');
});

test('the review of a change set opens the first changed feed', async () => {
  const { firstOpenId } = await import('../ui/recipients.js');
  const feed = (feed_id, outcome) => ({ feed_id, outcome: { outcome } });
  assert.equal(firstOpenId({ feeds: [feed(1, 'not_changed'), feed(2, 'changed'), feed(3, 'changed')] }), 2);
  assert.equal(firstOpenId({ feeds: [feed(1, 'not_changed')] }), null);
  assert.equal(firstOpenId({ feeds: [] }), null);
});

test('the correction of a type moves the text to the field of the other type (ADR 0219 item 12)', async () => {
  const { takeOtherType } = await import('../ui/recipients.js');
  assert.deepEqual(takeOtherType({ type: 'node', address_node: 'a@b.example', address_lnaddress: '' }, 'type', 'lnaddress'),
    { type: 'lnaddress', address_node: '', address_lnaddress: 'a@b.example' });
  assert.deepEqual(takeOtherType({ recipient_type: 'lnaddress', address_lnaddress: '03ab', address_node: '' }, 'recipient_type', 'node'),
    { recipient_type: 'node', address_lnaddress: '', address_node: '03ab' });
});

test('a fee is true, 1 or yes, as FeeReading in the core reads it (musicindex ADR 0101 R-FEED-6, ADR 0244 item 1)', () => {
  for (const fee of ['true', ' TRUE ', '1', 'Yes']) assert.equal(isFee({ fee }), true, `ADR 0244 item 1: "${fee}" is a fee. Fix isFee in crates/api/ui/recipients.js`);
  for (const fee of ['false', '0', 'no', '', '  ', 'maybe', null, undefined]) assert.equal(isFee({ fee }), false, `ADR 0244 item 1: "${fee}" is not a fee. Fix isFee in crates/api/ui/recipients.js`);
});

test('only the one recipient of an empty block starts with the split 100', () => {
  const owner = 'ADR 0289 items 1 and 2: check startSplits in crates/api/ui/recipients.js.';
  const ann = { address: 'ann@example.com', split: '' };
  const bob = { address: 'bob@example.com', split: '' };
  assert.deepEqual(startSplits([], [ann]), [{ ...ann, split: '100' }], owner);
  assert.deepEqual(startSplits([], [ann, bob]), [ann, bob], owner);
  assert.deepEqual(startSplits([{ address: 'old', split: '50' }], [ann]), [ann], owner);
  const given = { ...ann, split: '7' };
  assert.deepEqual(startSplits([], [given]), [given], owner);
});


test('recipientRow warns for the first closed node of a wallet', () => {
  const fix = 'ADR 0322 item 24: fix recipientRow to show the first closed node warning.';
  assert.equal(recipientRow({ addresses: [{ address: 'a@b', recipient_type: 'lnaddress' },
    { address: 'node', node_closed: true, provider: 'getalby.com' }] }).warning,
  'This getalby.com node is no longer available. Payments to it do not arrive. The artist needs a new wallet to get payments.', fix);
  assert.equal(recipientRow({ address: 'open', node_closed: false }).warning, null, fix);
});


test('zero splits have their own cause text', () => {
  assert.equal(causeText({ cause: 'splits_zero' }), 'Each split of the value block is 0.');
  assert.equal(causeText({ cause: 'only_fees' }), 'Each split of the value block is a fee.');
});

test('split display accepts decimal text only, and a recipient with no split has no share', async () => {
  const { shares, setPercent, partDetail } = await import('../ui/recipients.js');
  const rule = 'ADR 0065: the UI reads a split as `parse_share` of musicindex-value does. Correct `splitNumber` or `shares` in recipients.js.';
  for (const text of ['0x10', '0b11', 'Infinity', '1e999', '-1', 'abc']) assert.equal(shares({ split: text }), null, rule);
  for (const [text, value] of [['16', 16], [' 16 ', 16], ['1.5', 1.5], ['1e2', 100], [' ', 0], [16, 16]]) assert.equal(shares({ split: text }), value, rule);
  for (const recipient of [{}, { split: undefined }, { split: null }, { split: '' }]) assert.equal(shares(recipient), null, rule);
  // An add to an empty block gives the split 100 also to a recipient with no `split` field (ADR 0289 item 1).
  assert.deepEqual(startSplits([], [{ address: 'ann@example.com' }]), [{ address: 'ann@example.com', split: '100' }]);
  // A split that is too large for an exact result gives no change, not the text "NaN".
  assert.equal(setPercent([{ split: '50' }, { split: '1e308' }], 0, 25), null);
  assert.equal(setPercent([{ split: '50' }, { split: '9007199254740991' }], 0, 25), null);
  assert.deepEqual(setPercent([{ split: '50' }, { split: '30' }], 0, 25).map((r) => r.split), ['25', '75']);
  assert.equal(setPercent([{ split: '0x10' }, { split: '50' }], 1, 25), null, rule);
  for (const [first, other] of [['9007199254740992', '50'], ['50', '50000000000000']]) assert.deepEqual(setPercent([{ split: first }, { split: other }, { split: other }], 0, 20).map((r) => r.split), ['20', '40', '40'],
    'ADR 0223 item 3. The share that the edit replaces does not limit the edit. Fix setPercent in crates/api/ui/recipients.js.');
  // The only recipient of a block gets 100 % with each split. Its tooltip shows no share that does not exist.
  const [only] = shareParts([{ name: 'Ann', split: 'abc' }]).all;
  assert.equal(partDetail(only), 'Ann 100.0\u00a0%');
  assert.equal(partDetail({ name: 'Ann', percent: 60, share: 3, fee: false }), 'Ann 60.0\u00a0% (share 3)');
  assert.equal(partDetail({ name: 'Host', percent: 40, share: 2, fee: true }), 'Host 40.0\u00a0% (share 2, fee)');
  assert.equal(partDetail({ name: 'Host', percent: 100, share: null, fee: true }), 'Host 100.0\u00a0% (fee)');
});

test('the copy sheet explains the first recipient split', async () => {
  const { copyRecipientNote, startSplits } = await import('../ui/recipients.js');
  assert.equal(startSplits([], [{ split: '' }])[0].split, '100');
  assert.match(copyRecipientNote(), /empty block.*100/);
});

test('a new person feed writes first and a failure holds the other writes', () => {
  const outcome = { outcome: 'changed' };
  const set = { write_order: [2, 1, 3], feeds: [
    { feed_id: 1, requires: [2], follows: [], outcome },
    { feed_id: 2, requires: [], follows: [], outcome },
    { feed_id: 3, requires: [2], follows: [1], outcome },
  ] };
  const ready = (statuses) => set.write_order.filter((id) => !requiredWritePending(set, statuses, id));
  const start = initialStatuses(set);
  assert.deepEqual(ready(start), [2]);
  const failed = finishWrite(start, 2, 'The file host refused the write.');
  assert.equal(nextToWrite(failed, ready(failed)), null);
  const written = finishWrite(start, 2, null);
  assert.equal(nextToWrite(written, ready(written)), 1);
  const releaseFailed = finishWrite(written, 1, 'The file host refused the write.');
  assert.equal(nextToWrite(releaseFailed, ready(releaseFailed)), 3);
  assert.equal(pendingWriteDependencies(set.feeds[2].follows, releaseFailed), true);
  const releaseWritten = finishWrite(written, 1, null);
  assert.equal(pendingWriteDependencies(set.feeds[2].follows, releaseWritten), false);
});

test('wallet uses and change set outcomes count podcast episodes', () => {
  const use = { feed_type: 'podcast', items: 1, live_items: 1 };
  assert.equal(placesText(use), '1 episode · 1 live item');
  const outcome = { outcome: 'changed', channel: true, items: 162 };
  assert.deepEqual(outcomeText(outcome, { kind: 'rename' }, 'podcast'), {
    changed: true, text: 'Changed · Channel · 162 episodes',
  });
});
