// The model of the People area (ADR 0203, task 065a).
import { setRoleNames } from '../ui/roles.js';
import { test } from 'node:test';
import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import {
  peopleExportNotice, changeSetView, peopleSections, peopleEmpty, peopleServerNote, suggestionRow, personRow, linkItView, memberLinkPatch, displayName, makePersonStart, makePersonBody, sheetFeeds,
  checkedIds, toggledRow, reviewLabel, operationBody, addResultLine, pendingTabCount,
  lookupAddress, showFindEmpty, feedWords,
  addressMenu, recipientAddressMenu,
  nostrPictureProposal, CREDIT_FIELD_LABELS,
  nicknameBody, afterNicknameSave,
  addressErrorView,
  profileRows, linkSection, personPageLinkModel, personPageNeedsConfirmation, nostrStartQuery,
  personFeedSection, personFeedSheet, personFeedRowText, previewPersonFeedReleases, personFeedBody, personFeedReview, unreadReleasesHint, personMarker, peopleFeedHint,
} from '../ui/people.js';
import { shortKey } from '../ui/nostrkey.js';
import { pageSequence, tierError } from '../ui/pages.js';

// The names of the role list, as the core gives them to the page.
// The name of "Editor" is different for each of its two groups.
const ROLE_NAMES = ['Host', 'Vocalist', 'Bassist', 'Producer', 'Editor'];
setRoleNames({
  role: (role, group) => (role.toLowerCase() === 'editor' && group === 'video post-production' ? 'Film editor'
    : role === 'monteur' ? 'Film editor'
    : ROLE_NAMES.find((name) => name.toLowerCase() === role.toLowerCase())),
  // The shown name of "Writing" is in a different language than its feed value.
  group: (group) => ({ 'video-post-production': 'Video Post-Production', writing: 'Écriture' })[group.toLowerCase()],
  groupValue: (group) => ({ 'video-post-production': 'Video Post-Production', writing: 'Writing' })[group.toLowerCase()],
});

// The roles of an answer of the core with no group.
const credited = (...roles) => roles.map((role) => ({ role, group: '' }));

test('Profile has only the feed check row (ADR 0294 items 1 and 2)', () => {
  const person = { feeds: 1, places: [{ feed_id: 4, places: [
    { kind: 'channel', roles: credited('host') }, { kind: 'item', roles: credited('vocalist') },
  ] }], wallets: [{ recipient_type: 'lnaddress' }, { recipient_type: 'node' }] };
  assert.deepEqual(profileRows(person), [
    { title: 'Check your feeds', lines: [{ text: 'Each feed is correct', error: false }], count: '1 feed', tab: 'check' },
  ], 'ADR 0294 items 1 and 2: show only Check your feeds on Profile, and the row opens the page of the check. Fix profileRows in crates/api/ui/people.js.');
  assert.deepEqual(profileRows({ places: [], wallets: [] }), [
    { title: 'Check your feeds', lines: [{ text: 'Each feed is correct', error: false }], count: '0 feeds', tab: 'check' },
  ], 'ADR 0294 items 1 and 2: keep the feed check row when the person has no values. Fix profileRows in crates/api/ui/people.js.');
});

test('the person link model groups name matches and counts other pages (ADR 0294 items 4 to 6)', () => {
  const person = { name: 'Mary Kate', nickname: 'MK', credit_names: [{ name: 'Mary Ultra' }] };
  const feeds = [
    { id: 1, medium: 'publisher', title: '  mk ', publisher_roles: ['artist'] },
    { id: 2, medium: 'publisher', title: 'Mary Ultra', publisher_roles: ['label'] },
    { id: 3, medium: 'publisher', title: 'Other Page', publisher_roles: ['artist'] },
    { id: 4, medium: 'publisher', title: 'Mary Kate', publisher_roles: ['hosting'] },
    { id: 5, medium: 'publisher', title: 'No Role Page', publisher_roles: [] },
  ];
  const model = personPageLinkModel(person, feeds);
  assert.equal(model.matchingTitle, 'Pages with this name',
    'ADR 0294 item 4: name the first group Pages with this name. Fix personPageLinkModel in crates/api/ui/people.js.');
  assert.deepEqual(model.matching.map((page) => page.id), ['2', '1'],
    'ADR 0294 item 4: match the name, nickname and credit name without case or edge space differences. Fix personPageLinkModel in crates/api/ui/people.js.');
  assert.deepEqual(model.other.map((page) => page.id), ['5', '3'],
    'ADR 0294 item 6 and ADR 0132 item 6: put the other pages of linkChoices, also a page with no role, in the closed fold. Fix personPageLinkModel in crates/api/ui/people.js.');
  assert.equal(model.otherTitle, 'Other pages in your collection (2)',
    'ADR 0294 item 6: give the closed fold its page count. Fix personPageLinkModel in crates/api/ui/people.js.');
  assert.equal(personPageLinkModel({ name: 'Mary Kate' }, []).emptyText, 'No page has the name "Mary Kate".',
    'ADR 0294 item 5: name the missing page. Fix personPageLinkModel in crates/api/ui/people.js.');
  assert.equal(personPageNeedsConfirmation(model.matching[0], model.matching), false,
    'ADR 0294 item 8: link a matching page without confirmation. Fix personPageNeedsConfirmation in crates/api/ui/people.js.');
  assert.equal(personPageNeedsConfirmation(model.other[0], model.matching), true,
    'ADR 0294 item 9: require confirmation for a page from the fold. Fix personPageNeedsConfirmation in crates/api/ui/people.js.');
  assert.equal(nostrStartQuery(person.name), 'Mary Kate',
    'ADR 0294 item 13: start the person key search with the person name. Fix nostrStartQuery in crates/api/ui/people.js.');
});

test('the person link model uses the name identity for confirmation', () => {
  const feeds = [
    { id: 1, medium: 'publisher', title: 'Mary\u0085Kate', publisher_roles: ['artist'] },
    { id: 2, medium: 'publisher', title: 'Beyonce', publisher_roles: ['label'] },
  ];
  const model = personPageLinkModel({ name: 'Beyoncé', nickname: 'Mary Kate' }, feeds);
  assert.deepEqual(model.matching.map((page) => page.id), ['1']);
  assert.deepEqual(model.other.map((page) => page.id), ['2']);
  assert.equal(personPageNeedsConfirmation(model.other[0], model.matching), true);
});

test('an empty linked-pages section has only its add row', () => {
  assert.deepEqual(linkSection([]), { heading: false, hint: false, empty: false },
    'ADR 0272 item 12: omit the heading, hint and empty line when no linked page exists. Fix linkSection in crates/api/ui/people.js.');
  assert.deepEqual(linkSection([{ id: 1 }]), { heading: true, hint: true, empty: false },
    'ADR 0272 item 12: show the heading and hint when linked pages exist. Fix linkSection in crates/api/ui/people.js.');
});

test('wallet address menus follow ADR 0207 items 53 and 54', () => {
  assert.deepEqual(addressMenu(false, true), [
    { action: 'make-default', label: 'Make Default' },
    { action: 'edit', label: 'Edit' },
    { action: 'copy', label: 'Copy' },
  ], 'ADR 0207 item 54: show Make Default, Edit and Copy in order. Fix addressMenu in crates/api/ui/people.js.');
  assert.deepEqual(addressMenu(true, true), [
    { action: 'edit', label: 'Edit' },
    { action: 'copy', label: 'Copy' },
  ], 'ADR 0207 item 54: omit Make Default for the default address. Fix addressMenu in crates/api/ui/people.js.');
  assert.deepEqual(addressMenu(false, false), [
    { action: 'make-default', label: 'Make Default' },
    { action: 'edit', label: 'Edit' },
  ], 'ADR 0207 item 54: omit Copy when the address is absent. Fix addressMenu in crates/api/ui/people.js.');
});

test('recipient address menus follow ADR 0207 item 60', () => {
  assert.deepEqual(recipientAddressMenu({ address: 'a@x.example', inPeople: false }), [
    { action: 'change', label: 'Change…' }, { action: 'copy', label: 'Copy' }, { action: 'save', label: 'Add to People' },
  ], 'ADR 0207 item 60: show Change, Copy and Add to People. Fix recipientAddressMenu in crates/api/ui/people.js.');
  assert.deepEqual(recipientAddressMenu({ address: 'a@x.example', inPeople: true }), [
    { action: 'change', label: 'Change…' }, { action: 'copy', label: 'Copy' },
  ], 'ADR 0207 item 60: omit Add to People when People holds the address. Fix recipientAddressMenu in crates/api/ui/people.js.');
  assert.deepEqual(recipientAddressMenu({ address: null, inPeople: false }), [
    { action: 'change', label: 'Change…' },
  ], 'ADR 0207 item 60: omit Copy and Add to People when no address exists. Fix recipientAddressMenu in crates/api/ui/people.js.');
  assert.equal(recipientAddressMenu({ address: 'a@x.example', inPeople: false }).some((item) => item.label === 'Make Default'), false,
    'ADR 0207 item 60: omit Make Default for a recipient address. Fix recipientAddressMenu in crates/api/ui/people.js.');
});

test('the value editor and People extend the shared address row', async () => {
  const [values, peoplepages] = await Promise.all([
    shownSource('values.js'),
    shownSource('peoplepages.js'),
  ]);
  const message = 'ADR 0207 item 60: extend the component, do not copy it. Import the shared AddressRow in both files and remove any local address row from values.js.';
  const shared = values.match(/import\s*\{\s*AddressRow\s*\}\s*from\s*['"]([^'"]+)['"]/);
  assert.ok(shared, message);
  assert.match(peoplepages, new RegExp(`import\\s*\\{\\s*AddressRow\\s*\\}\\s*from\\s*['"]${shared[1].replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}['"]`), message);
  assert.doesNotMatch(values, /(?:function|const|class)\s+AddressRow\b|className=["']link-row static address-row/, message);
});

const SUGGESTION = {
  name: 'Mary Kate Ultra',
  credit_feeds: 3,
  payee_feeds: 6,
  evidence: ['same_name', 'same_wallet'],
  credits: [
    { name: 'Mary Kate Ultra', href: '', npub: 'npub1a', same_name: true },
    { name: 'MK Ultra', href: 'https://x.example', npub: 'npub1a', same_name: false },
  ],
  recipients: [
    { key: { address: 'a@x.example', custom_key: null, custom_value: null }, recipient_type: 'lnaddress', same_name: true },
    { key: { address: '02ab', custom_key: null, custom_value: null }, recipient_type: 'node', same_name: false },
  ],
};

test('the People page gives the sections of ADR 0203 item 37 in sequence', () => {
  const all = { people: [{}], suggestions: [{}], changes: [{}], payees: [{}] };
  assert.deepEqual(peopleSections(all), ['search', 'actions', 'changes', 'people', 'suggestions', 'payees'],
    'ADR 0203 item 37: with a person, the suggestions come after the people. Fix peopleSections in crates/api/ui/people.js.');
});

test('with no person, the suggestions come before the people', () => {
  assert.deepEqual(peopleSections({ suggestions: [{}], payees: [{}] }), ['search', 'actions', 'suggestions', 'people', 'payees']);
});

test('a section with no data is left out, but people always shows', () => {
  assert.deepEqual(peopleSections({}), ['search', 'actions', 'people']);
  assert.equal(peopleEmpty(), 'No people yet. Check a suggestion above, or add a person.');
});

test('ADR 0108 item 3: the People page of a server starts with the line about the operator, and the desktop has none', () => {
  assert.equal(peopleServerNote(), 'The operator of this server can read the people that you keep.');
  assert.deepEqual(peopleSections({ server: true }), ['note', 'search', 'actions', 'people'],
    'ADR 0108 item 3: a server shows the line first. Fix peopleSections in crates/api/ui/people.js.');
  assert.ok(!peopleSections({ server: false }).includes('note'),
    'ADR 0108 item 3: the desktop has no such line. Fix peopleSections in crates/api/ui/people.js.');
  assert.ok(!peopleSections({}).includes('note'));
});

test('the page person has no feed list with check boxes', () => {
  const sections = pageSequence('person');
  assert.ok(!sections.some((s) => /feeds/.test(s.id)),
    'ADR 0203 item 49: the page of a person has no feed list with check boxes. Remove the section from crates/api/ui/pages.js.');
});

test('the row of a suggestion gives the counts and the evidence', () => {
  assert.deepEqual(suggestionRow(SUGGESTION), {
    title: 'Mary Kate Ultra',
    lines: ['Credit in 3 feeds · Payee in 6 feeds', 'The same name is in the credits and in the value blocks'],
  });
  const npub = suggestionRow({ name: 'Sam', credit_feeds: 1, payee_feeds: 3, evidence: ['same_npub'], recipients: [{}] });
  assert.deepEqual(npub.lines, ['Credit in 1 feed · Payee in 3 feeds', 'The same Nostr key is in the credits']);
  const wallet = suggestionRow({ name: 'Wal', credit_feeds: 0, payee_feeds: 2, evidence: ['same_wallet'], recipients: [{}] });
  assert.deepEqual(wallet.lines, ['Payee in 2 feeds', 'The same wallet is in the value blocks']);
});

test('a suggestion with no recipient says so', () => {
  const row = suggestionRow({ name: 'Jo Keys', credit_feeds: 4, payee_feeds: 0, evidence: ['same_npub'], recipients: [] });
  assert.deepEqual(row.lines, ['Credit in 4 feeds', 'No payment address found']);
});

test('the row of a person gives the role, the membership, the address and the count', () => {
  const person = {
    name: 'Sam Fiddle', usual_role: 'Fiddle', members: [7],
    default_address: { address: 'sam@getalby.com', custom_key: null, custom_value: null },
    wallets: [{ key: { address: 'sam@getalby.com' }, recipient_type: 'lnaddress' }],
    pays: [1, 2], credited: [2, 3],
  };
  assert.deepEqual(personRow(person, { 7: 'The Ultras' }), {
    title: 'Sam Fiddle',
    lines: ['Fiddle', 'Pays LNURL address sam@getalby.com'],
    markers: [],
    count: '3 feeds',
  });
});

test('displayName and personRow use the trimmed nickname (ADR 0182 item 13)', () => {
  assert.equal(displayName({ name: 'Official', nickname: '  Short  ' }), 'Short',
    'ADR 0182 item 13: show the trimmed nickname. Fix displayName in crates/api/ui/people.js.');
  assert.equal(displayName({ name: 'Official', nickname: '   ' }), 'Official',
    'ADR 0182 item 13: use the name for an empty nickname. Fix displayName in crates/api/ui/people.js.');
  assert.equal(displayName({ name: 'Official', nickname: '' }), 'Official',
    'ADR 0182 item 13: use the name for an empty nickname. Fix displayName in crates/api/ui/people.js.');
  assert.equal(personRow({ name: 'Official', nickname: 'Short', wallets: [] }, {}).title, 'Short',
    'ADR 0182 item 14: show the nickname in the People list. Fix personRow in crates/api/ui/people.js.');
});

test('the row of a person with two wallets and no role gives the wallet count', () => {
  const person = {
    name: 'Jo', usual_role: '', members: [],
    default_address: { address: 'jo@x.example' },
    wallets: [{ key: { address: 'jo@x.example' }, recipient_type: 'lnaddress' }, { key: { address: '02ab' }, recipient_type: 'node' }],
    feeds: 1, pays: 1, credited: 0,
  };
  const row = personRow(person, new Map());
  assert.deepEqual(row.lines, ['Pays LNURL address jo@x.example · 2 wallets']);
  assert.equal(row.count, '1 feed');
  assert.deepEqual(personRow({ name: 'Jo Keys', usual_role: 'Keyboards', wallets: [], feeds: 4 }, {}).lines,
    ['Keyboards', 'No payment address']);
});

test('Make a Person starts an item with a different name not selected', () => {
  const start = makePersonStart(SUGGESTION);
  assert.deepEqual(start.credits.map((r) => r.checked), [true, false],
    'ADR 0203 item 38: an item with a different name starts not selected. Fix makePersonStart in crates/api/ui/people.js.');
  assert.deepEqual(start.recipients.map((r) => r.checked), [true, false]);
  assert.deepEqual(start.keys, [{ item: 'npub1a', checked: true }]);
  assert.equal(start.name, 'Mary Kate Ultra');
  assert.equal(start.memberOf, '');
});

import { websiteRows, knownPersonFeeds } from '../ui/people.js';
test('websiteRows counts selected credit websites, keeps checks, and omits existing and empty websites', () => {
  const credits = [
    { name: 'A', website: 'https://a.example' }, { name: 'B', website: 'https://a.example' },
    { name: 'C', website: 'https://b.example' }, { name: 'D', website: '' },
  ];
  const rows = websiteRows(credits, credits, { websites: [{ value: 'https://b.example' }] });
  assert.deepEqual(rows, [{ website: 'https://a.example', count: 2, title: 'https://a.example', line: '2 credits', checked: true }],
    'ADR 0281 items 7 to 9: group selected credits by the core website. Add websiteRows in crates/api/ui/people.js.');
  const kept = websiteRows(credits, credits, null, [{ website: 'https://a.example', checked: false }]);
  assert.equal(kept[0].checked, false, 'ADR 0281 item 9: retain the check state of a row that stays.');
  assert.equal(websiteRows(credits, [credits[1]], null)[0].line, '1 credit');
});

test('the suggestion request bodies send only checked websites in list order', () => {
  const state = { name: 'Mary', credits: [], recipients: [], keys: [], memberOf: '',
    websites: [{ website: 'https://a.example', checked: true }, { website: 'https://b.example', checked: false }] };
  assert.deepEqual(makePersonBody(state).websites, ['https://a.example']);
  assert.deepEqual(addItemsBody({ ...state, credits: [], recipients: [], keys: [] }, { websites: [] }).websites, ['https://a.example']);
});

test('the body of Make a Person has only the checked items', () => {
  const state = makePersonStart(SUGGESTION);
  assert.deepEqual(makePersonBody(state), {
    name: 'Mary Kate Ultra',
    credits: [['Mary Kate Ultra', '', 'npub1a']],
    recipients: [[SUGGESTION.recipients[0].key, 'lnaddress']],
    keys: ['npub1a'],
    websites: [],
    member_of: null,
  });
  state.keys[0].checked = false;
  state.memberOf = '7';
  const body = makePersonBody(state);
  assert.deepEqual(body.keys, []);
  assert.equal(body.member_of, 7);
});

const PLACES = [
  { feed_id: 1, pays: [{ address: 'mk@x.example' }], roles: credited('Vocals') },
  { feed_id: 2, pays: [], roles: credited('') },
  { feed_id: 3, pays: [{ address: '02f4c1a9d0e3b27c' }], roles: [] },
];

test('the feeds of a sheet start selected, with their lines', () => {
  const rows = sheetFeeds(PLACES, { 1: 'Neon Diner', 2: 'Midnight Arcade', 3: 'Basement Tapes' });
  assert.deepEqual(rows.map((r) => r.checked), [true, true, true],
    'ADR 0203 item 74: each check box starts selected. Fix sheetFeeds in crates/api/ui/people.js.');
  assert.deepEqual(rows[0], { id: 1, title: 'Neon Diner', lines: ['Pays LNURL address mk@x.example', 'Credited as Vocals'], checked: true });
  assert.deepEqual(rows[1].lines, ['Credited']);
  assert.match(rows[2].lines[0], /^Pays Node address /);
});

test('the selection of a row turns over, and checkedIds gives the selected rows', () => {
  const rows = sheetFeeds(PLACES, {});
  const next = toggledRow(rows, 2);
  assert.deepEqual(checkedIds(next), [1, 3]);
  assert.deepEqual(checkedIds(rows), [1, 2, 3], 'toggledRow must give a new list.');
});

test('the review label gives the feed count', () => {
  assert.equal(reviewLabel(1), 'Review in 1 Feed');
  assert.equal(reviewLabel(3), 'Review in 3 Feeds');
});

test('each operation of a person gives the body of task 064', () => {
  const key = { address: 'a@x.example', custom_key: null, custom_value: null };
  assert.deepEqual(operationBody('use_address', { key }), { kind: 'use_address', key });
  assert.deepEqual(operationBody('rename', { name: 'Ann', payment: true, credit: false }),
    { kind: 'rename', name: 'Ann', payment: true, credit: false });
  assert.deepEqual(operationBody('rename', { name: 'Ann', nickname: 'Annie', payment: true, credit: false }),
    { kind: 'rename', name: 'Ann', payment: true, credit: false },
    'ADR 0182 item 16: Rename changes feed names only. Fix operationBody in crates/api/ui/people.js.');
  assert.deepEqual(operationBody('add_to_releases', { payee: true, percent: '5', credit: true, supportLink: 4 }),
    { kind: 'add_to_releases', payee_percent: 5, credit: true, support_link: 4 });
  assert.deepEqual(operationBody('add_to_releases', { payee: false, percent: '5', credit: true }),
    { kind: 'add_to_releases', payee_percent: null, credit: true, support_link: null });
  assert.deepEqual(operationBody('remove', { payee: true, credit: true }), { kind: 'remove', payee: true, credit: true });
  assert.throws(() => operationBody('merge', {}), /not an operation of a person/);
});

const part = (name, changed, cause = null) => ({ part: name, changed, cause: cause && { cause } });
const changed = (...parts) => ({ outcome: 'changed', parts });
const same = (...parts) => ({ outcome: 'not_changed', parts });

test('the result line of Add to All Releases gives the mockup text', () => {
  const outcomes = [
    ...Array.from({ length: 7 }, () => changed(part('payee', true), part('credit', true))),
    ...Array.from({ length: 3 }, () => same(part('payee', false, 'has_recipient'), part('credit', false, 'has_credit'))),
  ];
  assert.equal(addResultLine(outcomes), '10 releases · 7 get the payee · 7 get the credit · 3 have both already');
});

test('the result line leaves out a count of 0 and names one part', () => {
  const one = [changed(part('payee', true)), same(part('payee', false, 'has_recipient')), same(part('payee', false, 'no_value_block'))];
  assert.equal(addResultLine(one), '3 releases · 1 get the payee · 1 have it already');
  const all = [same(part('payee', false, 'has_recipient'), part('credit', false, 'has_credit'), part('support_link', false, 'has_support_link'))];
  assert.equal(addResultLine(all), '1 release · 1 have all already');
  assert.equal(addResultLine([]), '');
});

import { nameMatches } from '../ui/shell.js';
import {
  initials, personMatches, filterPeople, filterPayees, payeesWithNoPerson, peopleOrder, openChanges, changeTitle,
  whereEntries, whereSummary, whereLine,
  changeRow, afterDiscard, afterMissing, memberChoices, creditItemRow, payeeItemRow, toggledItem, dismissBody, addPersonBody,
  addPersonView, addPersonSelection, addPersonPlan, addPersonWithWalletBody, linkName, filterRows,
} from '../ui/people.js';

test('the Add a Person view searches People and gives its button text', () => {
  const people = [
    { id: 1, name: 'Mary Kate', nickname: 'MK', credit_names: [] },
    { id: 2, name: 'Sam Fiddle', nickname: '', credit_names: [{ name: 'Mary Ultra' }] },
  ];
  assert.equal(addPersonView(people, ' M ').searching, false,
    'ADR 0182 item 4: start search after two trimmed characters. Fix addPersonView in crates/api/ui/people.js.');
  assert.equal(addPersonView(people, ' MK ').searching, true,
    'ADR 0182 item 4: start search after two trimmed characters. Fix addPersonView in crates/api/ui/people.js.');
  assert.deepEqual(addPersonView(people, 'mary').already.map(({ person }) => person.id), [1, 2],
    'ADR 0182 item 9: find people by name without regard to capitals. Fix addPersonView in crates/api/ui/people.js.');
  assert.deepEqual(addPersonView(people, 'mk').already.map(({ person }) => person.id), [1],
    'ADR 0182 item 9: find people by nickname without regard to capitals. Fix addPersonView in crates/api/ui/people.js.');
  assert.deepEqual(addPersonView(people, 'ultra').already.map(({ person }) => person.id), [2],
    'ADR 0182 item 9: find people by credit name without regard to capitals. Fix addPersonView in crates/api/ui/people.js.');
  assert.deepEqual(addPersonView(people, 'unknown').already, [],
    'ADR 0182 item 5: show no People rows when no person matches. Fix addPersonView in crates/api/ui/people.js.');
  assert.equal(addPersonView(people, ' Mary ').button, 'Add the Person',
    'ADR 0192 item 5: use one label for the add action. Fix addPersonView in crates/api/ui/people.js.');
  assert.equal(addPersonView(people, ' ').button, 'Add the Person');
  assert.deepEqual(addPersonView([
    { id: 3, name: 'Beyoncé' }, { id: 4, name: 'Other', credit_names: [{ name: 'Beyonce\u0301' }] },
  ], 'beyonce').already.map(({ person }) => person.id), [3, 4]);
  assert.equal(addPersonView(people, ' ').disabled, true,
    'ADR 0192 item 5: disable the button when the name is empty. Fix addPersonView in crates/api/ui/people.js.');
});


test('Add a Person selects a page without making a request, then plans one request with the link', () => {
  const values = { title: 'Aurora Lane', image_url: 'https://img.example/a.png', website: 'https://aurora.example', feed_url: 'https://wavlake.com/feed.xml' };
  const row = { feed_guid: 'GUID-7', title: 'Aurora', kind: { type: 'inferred_artist' } };
  const selected = addPersonSelection(values, null, row);
  assert.deepEqual(selected, {
    name: 'Aurora Lane', img: 'https://img.example/a.png', href: 'https://aurora.example', feed_guid: 'GUID-7', title: 'Aurora Lane',
    feed_url: 'https://wavlake.com/feed.xml', page_img: 'https://img.example/a.png', page_href: 'https://aurora.example',
  }, 'ADR 0192 item 3: a page of any kind fills the fields and the pending link. Fix addPersonSelection in crates/api/ui/people.js.');
  assert.equal(addPersonSelection(values, { feed_guid: 'R-1', artist: 'Aurora' }, row), null,
    'ADR 0192 item 3: a release gives no person values. Fix addPersonSelection in crates/api/ui/people.js.');
  const own = { id: 7, podcast_guid: 'guid-7', title: 'Aurora Lane' };
  assert.deepEqual(addPersonPlan(selected, selected, [own]), {
    method: 'POST', path: '/people', body: { name: 'Aurora Lane', img: 'https://img.example/a.png', href: 'https://aurora.example', source: {
      feed_guid: 'GUID-7', title: 'Aurora Lane', feed_url: 'https://wavlake.com/feed.xml', img_source: true, href_source: true,
    }, links: { members: [7] } },
  }, 'ADR 0192 item 5: a page of the user links as a member. Fix addPersonPlan in crates/api/ui/people.js.');
  assert.deepEqual(addPersonBody(selected).source, {
    feed_guid: 'GUID-7', title: 'Aurora Lane', feed_url: 'https://wavlake.com/feed.xml', img_source: true, href_source: true,
  }, 'ADR 0199 items 5 and 6: a selected page supplies both unchanged values. Fix addPersonBody in crates/api/ui/people.js.');
  assert.deepEqual(addPersonPlan(selected, selected, []).body.links, { pages: [{ feed_guid: 'GUID-7', title: 'Aurora Lane' }] },
    'ADR 0192 item 5: another page links as a read-only page. Fix addPersonPlan in crates/api/ui/people.js.');
  assert.equal('source' in addPersonPlan(selected).body, false,
    'ADR 0199 item 5: a page source needs a selected page link. Fix addPersonPlan in crates/api/ui/people.js.');
  const typed = { name: 'Aurora Lane', img: 'https://img.example/a.png', href: 'https://aurora.example' };
  assert.equal(addPersonPlan(typed, selected, []).body.source.img_source, true,
    'ADR 0199 item 5: the source comes from the pending page link, not from the fields. Fix addPersonPlan in crates/api/ui/people.js.');
  assert.equal('source' in addPersonPlan(typed, { feed_id: '3', title: 'Mine' }).body, false,
    'ADR 0199 item 5: a link that replaces the page sends no source. Fix addPersonPlan in crates/api/ui/people.js.');
  assert.deepEqual(addPersonBody({ ...selected, img: 'https://img.example/changed.png' }).source, {
    feed_guid: 'GUID-7', title: 'Aurora Lane', feed_url: 'https://wavlake.com/feed.xml', img_source: false, href_source: true,
  }, 'ADR 0199 item 6: a changed picture has no page source. Fix addPersonBody in crates/api/ui/people.js.');
  assert.deepEqual(addPersonPlan({ name: ' Sam ', img: '', href: '' }, { feed_id: '3', title: 'Mine' }).body.links, { members: [3] });
  assert.equal('links' in addPersonPlan({ name: 'Sam', img: '', href: '' }).body, false,
    'ADR 0192 item 5: a person with no page sends no link. Fix addPersonPlan in crates/api/ui/people.js.');
});

test('a link replaces the name with the title of the page', () => {
  assert.deepEqual(linkName({ name: '' }, 'Matt Finlay'), { name: 'Matt Finlay' },
    'ADR 0163 item 15: a link puts the page title in the name. Fix linkName in crates/api/ui/people.js.');
  assert.deepEqual(linkName({ name: 'Matt' }, 'Matt Finlay'), { name: 'Matt Finlay' },
    'ADR 0163 item 15: a link replaces a different name. Fix linkName in crates/api/ui/people.js.');
  assert.deepEqual(linkName({ name: 'Matt Finlay' }, 'Matt Finlay'), {});
  const pending = { name: 'Matt', img: '', href: '', wallets: [], keys: [] };
  const rows = fillRows({ title: 'Matt Finlay', wallets: [], npub: null }, pending);
  assert.deepEqual(rows[0], { id: 'name', title: 'Name', value: 'Matt Finlay', lines: ['The title of the page'], selectable: true, selected: true },
    'ADR 0163 item 15: the sheet "From Music Index" starts with a selected Name row. Fix fillRows in crates/api/ui/people.js.');
  assert.deepEqual(fillPatch(rows, ['name'], pending), { name: 'Matt Finlay' });
  assert.equal(fillRows({ title: 'Matt', wallets: [], npub: null }, pending)[0].selectable, false,
    'ADR 0163 item 15: the same name gives no change. Fix fillRows in crates/api/ui/people.js.');
});

test('the search matches the name, an address and a key, with no regard to capitals', () => {
  const person = { name: 'Mary Kate', wallets: [{ key: { address: 'MK@fountain.fm' } }], keys: [{ npub: 'npub1abc' }] };
  assert.ok(personMatches(person, 'mary'));
  assert.ok(personMatches(person, 'mk@FOUNTAIN'));
  assert.ok(personMatches(person, 'NPUB1A'));
  assert.ok(personMatches(person, ''));
  assert.ok(!personMatches(person, 'sam'));
  assert.equal(filterPeople([person, { name: 'Sam' }], 'sam').length, 1);
  const payee = { name: 'BoostBot', address: '03d5', addresses: [{ address: 'bot@x.fm' }] };
  assert.equal(filterPayees([payee], 'bot@X').length, 1);
  assert.equal(filterPayees([payee], 'zzz').length, 0);
});

test('a search text of symbols only finds the rows that contain it', () => {
  const owner = 'musicindex ADR 0117 R-CORE-1: a text with no match form uses the identity key, as name_contains of the core. Fix nameMatches in crates/api/ui/shell.js.';
  for (const query of ['☆', ' ☆ ', '@']) {
    const symbol = query.trim();
    assert.equal(nameMatches(['Ann'], query), false, owner);
    assert.equal(nameMatches(['Ann', `Mira ${symbol} Vale`], query), true, owner);
  }
  for (const query of ['', '  ', null, undefined]) assert.equal(nameMatches(['Ann'], query), true, owner);
  const withAddress = { name: 'Ann', wallets: [{ key: { address: 'ann@fountain.fm' } }], keys: [] };
  const star = { name: '☆ Bea', wallets: [], keys: [] };
  assert.deepEqual(filterPeople([withAddress, star], '@'), [withAddress], owner);
  assert.deepEqual(filterPeople([withAddress, star], '☆'), [star], owner);
  const node = { name: 'Bot', address: '03d5' };
  const wallet = { name: 'Ann', address: 'ann@fountain.fm' };
  assert.deepEqual(filterPayees([node, wallet], '@'), [wallet], owner);
});

test('People search folds names and keeps literal addresses and Nostr keys', () => {
  const address = 'ann@fountain.fm';
  const person = { name: 'Beyoncé', wallets: [{ key: { address } }], keys: [{ npub: 'npub1abc' }] };
  const payee = { name: 'A & B', address };
  assert.deepEqual(filterPeople([person], 'beyonce'), [person]);
  assert.deepEqual(filterPayees([payee], 'a and b'), [payee]);
  for (const query of ['ann@', 'fountain', 'fountain.f', address]) {
    assert.deepEqual(filterPeople([person], query), [person]);
    assert.deepEqual(filterPayees([payee], query), [payee]);
  }
  assert.deepEqual(filterPeople([person], 'npub1a'), [person]);
  assert.deepEqual(filterPeople([person], 'ann fountain'), []);
});

test('the People row filter folds names and still finds a Nostr key', () => {
  const row = { name: 'Guns N’ Roses', line: 'npub1abc', npub: 'npub1abc' };
  assert.deepEqual(filterRows([row], 'guns n roses'), [row]);
  assert.deepEqual(filterRows([row], 'npub1a'), [row]);
});

test('the lists of payees and of open change sets', () => {
  assert.deepEqual(payeesWithNoPerson([{ saved_id: null, name: 'a' }, { saved_id: 3, name: 'b' }]).map((r) => r.name), ['a']);
  assert.deepEqual(openChanges([{ id: 1, open: true }, { id: 2, open: false }]).map((s) => s.id), [1]);
  assert.equal(initials('mary kate ultra'), 'MK');
});

// musicindex ADR 0053 R-LIST-12: a list of names sorts by name, with numbers
// as numbers, and never by an address.
test('the payees with no person sort by name, then by the address that a row shows', () => {
  const payees = [
    { saved_id: null, name: '', address: 'aaa@x.example' },
    { saved_id: null, name: 'Track 15', address: '02bb' },
    { saved_id: null, name: 'zoe', address: '01aa' },
    { saved_id: null, name: 'Track 2', address: '03cc' },
    { saved_id: null, name: 'Anna', address: 'zzz@x.example' },
    { saved_id: null, name: null, address: '00ff' },
  ];
  assert.deepEqual(payeesWithNoPerson(payees).map((r) => r.name || r.address),
    ['Anna', 'Track 2', 'Track 15', 'zoe', '00ff', 'aaa@x.example']);
});

// musicindex ADR 0053 R-LIST-9 and ADR 0054 R-LIST-13, ADR 0153: People has
// "A to Z", the default, and "Newest", and each one reverses.
test('the People list sorts A to Z or Newest, and reverses', () => {
  const people = [
    { id: 1, name: 'zoe', created_at: 300 },
    { id: 2, name: 'Anna 10', created_at: 100 },
    { id: 3, name: 'anna 9', created_at: 200 },
    { id: 4, name: '4 Hero', created_at: 200 },
  ];
  const az = peopleOrder(people, {});
  assert.equal(az.sort, 'az');
  assert.deepEqual(az.sorts, ['az', 'newest']);
  assert.deepEqual(az.people.map((p) => p.id), [4, 3, 2, 1]);
  assert.deepEqual(az.letters, [{ letter: '#', firstId: 4 }, { letter: 'A', firstId: 3 }, { letter: 'Z', firstId: 1 }]);
  const za = peopleOrder(people, { sort: 'az', reversed: true });
  assert.equal(za.reversed, true);
  assert.deepEqual(za.people.map((p) => p.id), [1, 2, 3, 4]);
  assert.deepEqual(za.letters.map((g) => g.letter), ['Z', 'A', '#']);
  const newest = peopleOrder(people, { sort: 'newest' });
  assert.deepEqual(newest.people.map((p) => p.id), [1, 4, 3, 2]);
  assert.equal(newest.letters, null);
  assert.deepEqual(peopleOrder(people, { sort: 'newest', reversed: true }).people.map((p) => p.id), [2, 3, 4, 1]);
  assert.equal(peopleOrder(people, { sort: 'unknown' }).sort, 'az');
  assert.deepEqual(peopleOrder([{ id: 1, name: 'Øystein' }]).letters, [{ letter: 'O', firstId: 1 }]);
});

// ADR 0182 item 14: the list shows the nickname, so "A to Z" sorts and
// groups by the shown name.
test('the People list sorts A to Z by the nickname when a person has one', () => {
  const people = [
    { id: 1, name: 'Robert Smith', nickname: 'Bobby' },
    { id: 2, name: 'Anna Lee', nickname: '' },
  ];
  const az = peopleOrder(people, {});
  assert.deepEqual(az.people.map((p) => p.id), [2, 1],
    'ADR 0182 item 14: "A to Z" must sort by displayName(person), not by person.name.');
  assert.deepEqual(az.letters.map((g) => g.letter), ['A', 'B'],
    'ADR 0182 item 14: the letter groups must use displayName(person), not person.name.');
  assert.equal(initials(displayName(people[0])), 'B');
});

test('a change row gives the operation, the subject and the feeds to write', () => {
  const feeds = [
    { outcome: { outcome: 'changed' }, written_at: null },
    { outcome: { outcome: 'changed' }, written_at: 5 },
    { outcome: { outcome: 'unchanged' }, written_at: null },
  ];
  const person = changeRow({ operation: { kind: 'rename_person' }, person_id: 7, feeds, remaining_write_count: 1 }, [{ id: 7, name: 'Mary' }]);
  assert.deepEqual(person, { title: 'Rename · Mary', text: '1 feed to write' });
  const wallet = changeRow({ operation: { kind: 'remove' }, recipient: { address: 'a@x' }, feeds, remaining_write_count: 1 }, [], [{ address: 'a@x', name: 'Ann' }]);
  assert.equal(wallet.title, 'Remove · Ann');
  assert.equal(changeTitle({ kind: 'add_to_releases' }), 'Add to All Releases');
});

test('Discard opens the person of a person change set, else People (ADR 0203 item 79)', () => {
  assert.deepEqual(afterDiscard({ person_id: 7 }), { name: 'person', id: 7 });
  assert.deepEqual(afterDiscard({ person_id: null }), { name: 'people' });
});

test('a person that is gone opens the person that kept its items, else People', () => {
  const merged = new Map([['4', 9]]);
  assert.deepEqual(afterMissing(4, merged), { name: 'person', id: 9 });
  assert.deepEqual(afterMissing('4', merged), { name: 'person', id: 9 });
  assert.deepEqual(afterMissing(5, merged), { name: 'people' });
});

test('the sheet Check gives its rows and menu', () => {
  assert.deepEqual(memberChoices([
    { id: 2, medium: 'publisher', title: 'Zed' }, { id: 1, medium: 'music', title: 'Album' }, { id: 3, medium: 'publisher', title: 'Ann' },
  ]), [['3', 'Ann'], ['2', 'Zed']]);
  assert.equal(creditItemRow({ roles: credited('Vocals'), feeds: [1, 2] }, { 1: 'A', 2: 'B' }).lines[0], 'A, B');
  assert.match(payeeItemRow({ key: { address: 'a@x.fm' }, recipient_type: 'lnaddress', feeds: [1], same_name: false, name: 'MK' }).lines[0], /the name in that feed is "MK"/);
  const state = makePersonStart(SUGGESTION);
  assert.equal(toggledItem(state, 'recipients', 0).recipients[0].checked, !state.recipients[0].checked);
  assert.deepEqual(dismissBody({ identity: 'i', item_keys: ['k'] }), { identity: 'i', items: ['k'] });
  assert.deepEqual(addPersonBody('  Sam '), { name: 'Sam' });
  assert.deepEqual(addPersonWithWalletBody(' Sam ', { address: 'sam@x.example', custom_key: null, custom_value: null, recipient_type: 'lnaddress' }), {
    name: 'Sam', links: { wallets: [{ key: { address: 'sam@x.example', custom_key: null, custom_value: null }, recipient_type: 'lnaddress' }] },
  }, 'ADR 0379 item 76: one request adds the person and the wallet. Fix addPersonWithWalletBody in crates/api/ui/people.js.');
});

// ---- Task 065c: the page of a person and its sheets ----
import {
  closedNodeWarning, keyValue, keyFromValue, memberLine, memberText, walletGroups, addressOptions, usedText, keyEvidenceText, findPageButton, checkRow,
  savedValues, rebasedValues, pendingKeys, pendingStatus, isPending, restorePersonControl, saveBody, leaveText, checkGroups, findingLine, checkFeedLines, checkKeys,
  addPersonValue, removePersonValue, editPersonValue, personValueLine,
  feedRows, levelRows, feedsHeading, SHEET_TITLES, sheetStart, sheetBody, sheetReady, LINK_FORMS, linkFields,
  linkStart, linkBody, linkReady, profileLine, changeLine, addIntro,
  lookupKind, lookupGroups, LOOKUP_LEVELS, hasLine, fillRows, fillLabel, fillPatch, fillSource, musicindexFeedUrl,
} from '../ui/people.js';

const KEY = (address, custom_value = null) => ({ address, custom_key: null, custom_value });
const MK = {
  id: 7, name: 'Mary Kate', usual_role: 'Vocals', img: '', href: '', members: [3],
  default_address: KEY('mk@x.example'),
  wallets: [{
    id: 1, key: KEY('02ab', 'acct1'), recipient_type: 'node',
    members: [
      { key: KEY('02ab', 'acct1'), recipient_type: 'node' },
      { key: KEY('mk@x.example'), recipient_type: 'lnaddress' },
    ],
  }],
  support_links: [{ id: 4, label: 'Support Mary', url: 'https://x.example/s' }],
  pays: [1, 2], credited: [2, 5], feeds: 3,
};

test('Undo restores one pending person control without a request (ADR 0301 item 9)', () => {
  const saved = savedValues(MK);
  const pending = { ...saved, name: 'Changed name' };
  const restored = restorePersonControl(saved, pending, 'name');
  assert.equal(restored.name, saved.name,
    'ADR 0301 item 9: Undo restores the saved person control in the page and sends no request. Fix restorePersonControl in crates/api/ui/people.js.');
  assert.equal(restored.usual_role, pending.usual_role,
    'ADR 0301 item 9: Undo changes only its person control. Fix restorePersonControl in crates/api/ui/people.js.');
});

test('a new read of a person keeps each pending change (finding 252)', () => {
  const fix = 'Finding 252, ADR 0379 item 12: a new read keeps the pending changes. Fix rebasedValues in crates/api/ui/people.js.';
  const page = (value) => ({ value, source: null, profile: null });
  const guid = (feed_guid) => ({ feed_guid, title: feed_guid });
  const before = { ...MK, members: [3, 4], pages: [guid('a')], img: 'https://x.example/1', pictures: [page('https://x.example/1'), page('https://x.example/2')], keys: [] };
  const base = savedValues(before);
  const values = {
    ...base, name: 'Changed name', members: ['4', '9'], pages: [guid('a'), guid('b')],
    img: 'https://x.example/2', pictures: [page('https://x.example/2')],
    keys: ['npub1saved', 'npub1new'],
    wallets: [{ key: KEY('02ab', 'acct1'), recipient_type: 'node' }, { key: KEY('new@x.example'), recipient_type: 'lnaddress' }],
  };
  const read = {
    ...before, usual_role: 'Guitar', members: [3, 4, 5], pages: [guid('a'), guid('c')], keys: [{ npub: 'npub1saved' }],
    pictures: [...before.pictures, page('https://x.example/3')],
  };
  const next = rebasedValues(base, values, read);
  assert.equal(next.name, 'Changed name', fix);
  assert.equal(next.usual_role, 'Guitar', fix);
  assert.deepEqual(next.members, ['4', '9', '5'], fix);
  assert.deepEqual(next.pages.map((item) => item.feed_guid), ['a', 'b', 'c'], fix);
  assert.deepEqual(next.pictures.map((item) => item.value), ['https://x.example/2', 'https://x.example/3'], fix);
  assert.equal(next.img, 'https://x.example/2', fix);
  assert.deepEqual(next.keys, ['npub1new'], fix);
  assert.deepEqual(next.wallets.map((item) => item.key.address), ['new@x.example'], fix);
  const changedFirst = { ...base, pictures: [page('https://x.example/new'), base.pictures[1]] };
  assert.deepEqual(rebasedValues(base, changedFirst, before).pictures.map((item) => item.value), ['https://x.example/new', 'https://x.example/2'], fix);
  assert.deepEqual(rebasedValues(base, base, read), savedValues(read), fix);
  assert.deepEqual(rebasedValues(values, values, read), savedValues(read), fix);
});

test('saved person values keep credit_roles for the Usual role menu', () => {
  const values = savedValues({ ...MK, credit_roles: [{ group: 'Writing', role: 'Editor' }] });
  assert.deepEqual(values.credit_roles, [{ group: 'Writing', role: 'Editor' }],
    'ADR 0294 items 10 and 12: pass credit_roles through the person values. Fix savedValues in crates/api/ui/people.js.');
});
const RECIPIENTS = [{
  address: '02ab', addresses: [
    { address: '02ab', custom_key: null, custom_value: 'acct1', recipient_type: 'node', provider: 'fountain.fm', feeds: 4 },
    { address: 'mk@x.example', custom_key: null, custom_value: null, recipient_type: 'lnaddress', feeds: 2 },
  ],
}];

test('a key makes a menu value and back', () => {
  const key = KEY('02ab', 'acct1');
  assert.deepEqual(keyFromValue(keyValue(key)), key);
  assert.deepEqual(keyFromValue(keyValue(KEY('a@x'))), KEY('a@x'));
});

test('the lines of an address follow ADR 0203 item 83', () => {
  assert.deepEqual(memberLine({ address: 'a@x.example', recipient_type: 'lnaddress' }),
    { label: 'LNURL address', type: 'lnaddress', address: 'a@x.example', account: null });
  assert.equal(memberText({ address: '02ab', recipient_type: 'node', provider: 'fountain.fm', custom_value: 'acct1' }), 'fountain.fm node · account acct1');
  assert.equal(memberText({ address: 'a@x.example' }), 'LNURL address a@x.example');
  assert.equal(memberText({ address: `03d55f4d${'0'.repeat(54)}aa67`, recipient_type: 'node' }), 'Node address 03d55f4d00…0000aa67');
  assert.equal(memberText({ address: `03d55f4d${'0'.repeat(54)}aa67`, recipient_type: 'node', custom_value: 'acct1' }), 'Node address 03d55f4d00…0000aa67 · account acct1');
  assert.equal(usedText(0), 'Not used');
  assert.equal(usedText(1), '1 feed');
});

test('a wallet gives its addresses, the LNURL addresses first', () => {
  const groups = walletGroups(MK, RECIPIENTS);
  assert.equal(groups.length, 1);
  assert.deepEqual(groups[0].members.map((m) => m.key.address), ['mk@x.example', '02ab']);
  assert.deepEqual(addressOptions(groups).map(([, text]) => text), ['LNURL address mk@x.example', 'fountain.fm node · account acct1']);
  const alone = walletGroups({ ...MK, wallets: [{ id: 1, key: KEY('02ab'), recipient_type: 'node' }] }, []);
  assert.deepEqual(alone[0].members.map((m) => m.key.address), ['02ab']);
});

test('the evidence of a key and the row Check your feeds have their texts', () => {
  assert.equal(keyEvidenceText('user'), '', 'ADR 0228 item 17: a key that the user added has no source text. Fix keyEvidenceText in people.js.');
  assert.equal(keyEvidenceText('nostr'), 'Found in a Nostr profile');
  const lines = (n) => checkRow({ ...MK, needs_correction: n }).lines;
  // ADR 0203 item 63: the row gives only the state of the check.
  assert.deepEqual(lines(0), [{ text: 'Each feed is correct', error: false }]);
  assert.deepEqual(lines(1)[0], { text: '1 feed needs a correction', error: true });
  assert.deepEqual(lines(2)[0], { text: '2 feeds need a correction', error: true });
  const row = checkRow(MK);
  assert.equal(row.title, 'Check your feeds');
  assert.equal(row.count, '3 feeds');
});

test('the saved values and the pending changes of a person (ADR 0116 items 1 to 3)', () => {
  const saved = savedValues(MK);
  assert.deepEqual(saved, {
    name: 'Mary Kate', nickname: '', usual_role: 'Vocals', usual_group: '', credit_roles: [], img: '', href: '', default_address: keyValue(KEY('mk@x.example')), members: ['3'], pages: [],
    pictures: [], websites: [], wallets: [], keys: [],
  });
  assert.deepEqual(pendingKeys(saved, saved), []);
  assert.equal(saveBody(saved, saved), null);
  assert.equal(pendingStatus(0), 'No changes');
  assert.equal(pendingStatus(1), '1 change not saved');
  assert.equal(pendingStatus(2), '2 changes not saved');
  const name = { ...saved, name: 'Mary' };
  assert.deepEqual(pendingKeys(saved, name), ['name']);
  assert.deepEqual(saveBody(saved, name), { fields: { name: 'Mary', nickname: '', usual_role: 'Vocals', usual_group: '', img: '', href: '' } });
  const role = { ...saved, usual_group: 'Band' };
  assert.deepEqual(pendingKeys(saved, role), ['usual_role'], 'ADR 0116 item 1: the role and its group are one control.');
  assert.ok(isPending(saved, role, 'usual_role'));
  assert.deepEqual(saveBody(saved, role), { fields: { name: 'Mary Kate', nickname: '', usual_role: 'Vocals', usual_group: 'Band', img: '', href: '' } });
  const nickname = { ...saved, nickname: 'MK' };
  assert.deepEqual(nicknameBody(saved, 'MK'), { name: 'Mary Kate', nickname: 'MK', usual_role: 'Vocals', usual_group: '', img: '', href: '' },
    'ADR 0194 item 2: the nickname save sends the saved fields and the new nickname. Fix nicknameBody in crates/api/ui/people.js.');
  const pendingName = { ...saved, name: 'Mary' };
  const nicknameSaved = afterNicknameSave(saved, pendingName, 'MK');
  assert.equal(nicknameSaved.saved.name, 'Mary Kate');
  assert.equal(nicknameSaved.shown.name, 'Mary');
  assert.equal(nicknameSaved.shown.nickname, 'MK');
  assert.deepEqual(pendingKeys(nicknameSaved.saved, nicknameSaved.shown), ['name'],
    'ADR 0194 items 1 and 2: the nickname is not pending, and the name stays pending. Fix afterNicknameSave in crates/api/ui/people.js.');
  const address = { ...saved, default_address: keyValue(KEY('new@x.example')) };
  assert.deepEqual(pendingKeys(saved, address), ['default_address']);
  assert.deepEqual(saveBody(saved, address), { default_address: KEY('new@x.example') });
  assert.deepEqual(saveBody(saved, { ...saved, default_address: '' }), { default_address: null });
  assert.deepEqual(saveBody(saved, { ...saved, members: ['3', '5'] }), { members: [3, 5] });
  assert.deepEqual(saveBody(saved, { ...saved, members: [] }), { members: [] });
  assert.deepEqual(saveBody(saved, { ...saved, img: 'https://x.example/p.jpg', name: 'Mary' }), {
    fields: { name: 'Mary', nickname: '', usual_role: 'Vocals', usual_group: '', img: 'https://x.example/p.jpg', href: '' },
  });
});

test('pending person changes count on their tabs (ADR 0226 item 12, ADR 0301 item 7)', () => {
  const fix = 'Fix PENDING_TABS or pendingTabCount in crates/api/ui/people.js.';
  const tabOf = {
    member: 'profile', page: 'profile',
    name: 'feeds', usual_role: 'feeds', img: 'profile', href: 'profile', picture: 'profile', website: 'profile', npub: 'profile',
    default_address: 'payment', wallet: 'payment',
  };
  for (const [key, tab] of Object.entries(tabOf)) {
    assert.equal(pendingTabCount([key], tab), 1, `ADR 0226 item 12: the tab of the section that edits ${key} is ${tab}. ${fix}`);
  }
  for (const tab of ['profile', 'feeds', 'payment', 'settings']) {
    assert.equal(pendingTabCount(['nickname'], tab), 0, `ADR 0226 item 10: the nickname is in the head, above the tabs. ${fix}`);
  }
  const keys = ['wallet', 'member', 'npub', 'default_address'];
  assert.deepEqual(['profile', 'feeds', 'payment'].map((tab) => pendingTabCount(keys, tab)), [2, 0, 2],
    `ADR 0301 item 7: a person tab counts each changed control of its sections. ${fix}`);
});

test('the leave sheet names each pending control (ADR 0116 item 8)', () => {
  assert.equal(leaveText('DuhLaurien', ['img', 'href']),
    'DuhLaurien has 2 changes that are not saved: the picture address and the information address.');
  assert.equal(leaveText('Mary Kate', ['name']), 'Mary Kate has 1 change that is not saved: the name.');
});

test('the lines of each finding and the group of each state (ADR 0203 items 64 to 66)', () => {
  const profiles = new Map([['npub1abcdefghijklmnop', { npub: 'npub1abcdefghijklmnop', name: 'City Radio' }]]);
  assert.deepEqual(findingLine({ kind: 'credit_key', role: 'Host', npub: '' }, 'Ann'), { text: 'No Nostr key in the credit', error: true });
  assert.deepEqual(findingLine({ kind: 'credit_key', role: 'Host', npub: 'npub1abcdefghijklmnop' }, 'Ann', profiles),
    { text: 'Nostr key of City Radio · not the key of Ann', error: true });
  assert.equal(findingLine({ kind: 'credit_details', role: 'Host', img: true, href: true }, 'Ann').text,
    'The picture and the information address in the credit differ from Ann');
  assert.equal(findingLine({ kind: 'credit_details', role: 'Host', img: false, href: true }, 'Ann').text,
    'The information address in the credit differs from Ann');
  assert.equal(findingLine({ kind: 'credit_role' }, 'Ann').error, true);
  const key = KEY('mk@x.example');
  assert.deepEqual(findingLine({ kind: 'not_default', key }, 'Ann'), { text: 'Pays LNURL address mk@x.example · not your default address', error: false });
  assert.equal(findingLine({ kind: 'not_default', key }, 'Ann', null, 'not_default').text, 'Pays LNURL address mk@x.example · the same wallet as your default address');
  assert.deepEqual(findingLine({ kind: 'other_wallet', key }, 'Ann'), { text: 'Pays LNURL address mk@x.example · not a wallet of Ann', error: true });
  const check = { feeds: [
    { feed_id: 1, state: 'correct', findings: [] },
    { feed_id: 2, state: 'not_default', findings: [{ kind: 'not_default', key }] },
    { feed_id: 3, state: 'needs_correction', findings: [{ kind: 'credit_key', role: 'Host', npub: 'npub1abcdefghijklmnop' }, { kind: 'credit_role' }] },
  ] };
  assert.deepEqual(checkGroups(check).map((g) => [g.title, g.feeds.map((f) => f.feed_id)]),
    [['Needs a correction', [3]], ['Not your default address', [2]], ['Correct', [1]]]);
  assert.deepEqual(checkGroups({ feeds: [check.feeds[0]] }).map((g) => g.title), ['Correct']);
  assert.deepEqual(checkGroups(null), []);
  assert.deepEqual(checkKeys(check), ['npub1abcdefghijklmnop']);
  assert.deepEqual(checkFeedLines(check.feeds[2], ['Album'], 'Ann', profiles).map((l) => l.error), [false, true, true]);
});

test('the operation menu labels each feed with its first role (ADR 0203 item 46)', () => {
  assert.deepEqual(memberChoices([{ id: 2, medium: 'publisher', title: 'HeyCitizen', publisher_roles: ['artist', 'label'], role_kind: { label: 'Artist · Label', dot: 'artist' } }]), [['2', 'HeyCitizen · Artist']]);
});

test('the feed rows give the type first, each selected', () => {
  const feeds = [{ id: 2, title: 'Neon Diner', medium: 'music', kind_shown: 'album' }];
  const rows = feedRows([{ feed_id: 2, pays: [KEY('02ab')], roles: credited('Vocals') }], feeds);
  assert.equal(rows[0].lines[0], 'Album');
  assert.deepEqual(rows[0].lines.slice(1), ['Pays Node address 02ab', 'Credited as Vocals']);
  assert.ok(rows[0].checked);
  assert.equal(feedsHeading(rows), 'Feeds · 1 of 1 selected');
  assert.deepEqual(levelRows([2, 9], feeds).map((r) => [r.title, r.checked]), [['Neon Diner', true], ['Feed 9', true]]);
  // The artist or label feed of the level is not a release (ADR 0203 item 26).
  const level = [...feeds, { id: 4, title: 'The Ultras', medium: 'publisher' }];
  assert.deepEqual(levelRows([4, 2], level).map((r) => r.title), ['Neon Diner']);
});

test('each sheet starts with its fields and the button counts feeds', () => {
  const groups = walletGroups(MK, RECIPIENTS);
  assert.deepEqual(Object.keys(SHEET_TITLES), ['use_address', 'rename', 'add_to_releases', 'remove']);
  assert.equal(sheetStart('use_address', MK, groups).key, keyValue(KEY('mk@x.example')));
  assert.deepEqual(sheetStart('rename', MK, groups), { name: 'Mary Kate', payment: true, credit: true });
  assert.equal(sheetStart('add_to_releases', MK, groups).payee, true);
  assert.equal(sheetStart('add_to_releases', { ...MK, wallets: [] }, []).payee, false);
  assert.equal(addIntro('Ann'), 'Studio adds Ann to each release of the artist or label that you select.');
});

test('the body of a sheet is the body of the operation', () => {
  assert.deepEqual(sheetBody('use_address', { key: keyValue(KEY('a@x')) }), { kind: 'use_address', key: KEY('a@x') });
  assert.deepEqual(sheetBody('add_to_releases', { owner: '3', payee: true, percent: '5', credit: false, supportLink: '4' }),
    { kind: 'add_to_releases', payee_percent: 5, credit: false, support_link: 4 });
  assert.deepEqual(sheetBody('add_to_releases', { owner: '3', payee: false, percent: '', credit: true, supportLink: '' }),
    { kind: 'add_to_releases', payee_percent: null, credit: true, support_link: null });
});

test('the primary button needs a feed and a part', () => {
  assert.ok(!sheetReady('rename', { name: 'Ann', payment: true, credit: true }, []));
  assert.ok(sheetReady('rename', { name: 'Ann', payment: false, credit: true }, [1]));
  assert.ok(!sheetReady('rename', { name: 'Ann', payment: false, credit: false }, [1]));
  assert.ok(!sheetReady('rename', { name: ' ', payment: true, credit: true }, [1]));
  assert.ok(!sheetReady('remove', { payee: false, credit: false }, [1]));
  assert.ok(sheetReady('remove', { payee: true, credit: false }, [1]));
  assert.ok(!sheetReady('add_to_releases', { payee: true, percent: '', credit: false, supportLink: '' }, [1]));
  assert.ok(sheetReady('add_to_releases', { payee: true, percent: '5', credit: false, supportLink: '' }, [1]));
  assert.ok(sheetReady('use_address', { key: 'x' }, [1]));
  assert.ok(!sheetReady('use_address', { key: '' }, [1]));
});

test('the forms of a link give the fields and the body', () => {
  assert.deepEqual(Object.keys(LINK_FORMS), ['wallets', 'credit-names', 'support-links']);
  const start = linkStart('wallets');
  assert.equal(start.recipient_type, 'lnaddress');
  assert.deepEqual(linkFields('wallets', start).map((f) => f.id), ['recipient_type', 'address_lnaddress']);
  assert.deepEqual(linkFields('wallets', { recipient_type: 'node' }).map((f) => f.id), ['recipient_type', 'address_node', 'custom_key', 'custom_value']);
  assert.deepEqual(linkBody('wallets', { recipient_type: 'lnaddress', address_lnaddress: ' a@b.example ', address_node: '02ab', custom_key: 'key', custom_value: 'acct' }),
    { recipient_type: 'lnaddress', address: 'a@b.example', custom_key: null, custom_value: null });
  assert.deepEqual(linkBody('wallets', { recipient_type: 'node', address_lnaddress: 'old@example.com', address_node: ' 02ab ', custom_key: '', custom_value: 'a' }),
    { recipient_type: 'node', address: '02ab', custom_key: null, custom_value: 'a' });
  assert.ok(linkReady('support-links', { label: '', url: 'https://x.example' }));
  assert.deepEqual(linkBody('support-links', { label: ' L ', url: 'u' }), { label: 'L', url: 'u' });
});

test('a credit name has only a name field and sends its Nostr key (ADR 0279 item 3)', () => {
  assert.equal(linkStart('credit-names').npub, null);
  assert.deepEqual(linkFields('credit-names', linkStart('credit-names')).map((f) => f.id), ['name']);
  assert.deepEqual(linkBody('credit-names', { name: ' Ann ', npub: 'npub1a' }), { name: 'Ann', npub: 'npub1a' });
  assert.deepEqual(linkBody('credit-names', { name: 'Ann', npub: null }), { name: 'Ann', npub: null });
  assert.ok(linkReady('credit-names', { name: 'Ann', npub: null }));
  assert.ok(!linkReady('credit-names', { name: ' ', npub: 'npub1a' }));
});

test('no link form has a plain field for a Nostr key (ADR 0123)', () => {
  for (const [kind, form] of Object.entries(LINK_FORMS)) {
    for (const f of form.fields) {
      assert.notEqual(f.id, 'npub',
        `ADR 0123 ${kind}: a link form has no plain field for a Nostr key. Use NostrRow or NostrSheet of editor.js with nostrKey: true on the form.`);
    }
  }
});

test('the usual role line and the membership of a person', () => {
  assert.deepEqual(profileLine(MK, { 3: 'The Ultras' }), { role: 'Vocals', members: [{ id: 3, title: 'The Ultras' }] });
  assert.deepEqual(profileLine(MK, { 3: 'The Ultras' }, [{ id: 3, medium: 'publisher', publisher_roles: ['artist'], role_kind: { label: 'Artist', dot: 'artist' }, roles_confirmed: true }]),
    { role: 'Vocals', members: [{ id: 3, title: 'The Ultras', dot: 'artist', role: 'Artist' }] });
});

test('the credit of a member has its own title and line (ADR 0118 item 12)', () => {
  assert.equal(changeTitle({ kind: 'credit_feed' }), 'Add to the Credits');
  assert.equal(changeLine({ feeds: [{}], operation: { kind: 'credit_feed' } }, 'DuhLaurien'), 'Add DuhLaurien as a credit in 1 feed');
});

test('the review line of a change set of a person names the operation', () => {
  const feeds = [{}, {}];
  assert.equal(changeLine({ feeds, operation: { kind: 'rename_person', name: 'Ann Ultra', payment: true, credit: true } }, 'Ann'),
    'Rename Ann to Ann Ultra in 2 feeds (payment name and credit name)');
  assert.equal(changeLine({ feeds, operation: { kind: 'rename_person', name: 'Ann Ultra', payment: true, credit: false } }, 'Ann Ultra'),
    'Rename to Ann Ultra in 2 feeds (payment name)');
  assert.equal(changeLine({ feeds, operation: { kind: 'use_address', address: 'ann@example.com', recipient_type: 'lnaddress' } }, 'Ann'),
    'Use LNURL address ann@example.com for Ann');
  assert.equal(changeLine({ feeds, operation: { kind: 'add_to_releases', payee: { percent: 5 }, credit: {}, support_link: null } }, 'Ann'),
    'Add Ann as a payee with 5.0\u00a0% and a credit in 2 feeds');
  assert.equal(changeLine({ feeds, operation: { kind: 'remove_person', payee: true, credit: true } }, 'Ann'),
    'Remove Ann as a payee and a credit from 2 feeds');
  assert.equal(changeLine({ feeds, operation: { kind: 'merge' } }, 'Ann'), '');
});

import { readFileSync, readdirSync } from 'node:fs';

test('no text of the People area shows an XML attribute or the words "change set" (ADR 0203 items 81 and 85)', () => {
  for (const name of ['people.js', 'peoplepages.js', 'recipients.js']) {
    const source = shownSource(name)
      .replace(/\/\*[\s\S]*?\*\//g, '')
      .split('\n')
      .filter((line) => !line.trim().startsWith('//'))
      .join('\n');
    assert.ok(!/method=/.test(source),
      `ADR 0203 item 85: ${name} shows an XML attribute such as method="lnaddress". Name the type with "LNURL Address" instead.`);
    assert.ok(!/change sets?/i.test(source),
      `ADR 0203 item 81: ${name} has a text with the words "change set". Say "changes" instead.`);
  }
});

test('the words of an address line and a change title follow ADR 0203 items 83 and 26', () => {
  assert.equal(memberText({ address: 'a@b.c', recipient_type: 'lnaddress' }), 'LNURL address a@b.c');
  assert.equal(memberText({ address: '03aa', recipient_type: 'node', provider: 'fountain.fm', custom_value: 'x1' }), 'fountain.fm node · account x1');
  assert.equal(memberText({ address: '03aa', recipient_type: 'node', custom_value: 'x1' }), 'Node address 03aa · account x1');
  assert.equal(changeTitle({ kind: 'add' }), 'Add to All Releases');
});

// ---- The recipient picker (task 066a) ----
import { recipientPickRows, recipientFromPerson } from '../ui/people.js';

const PICK_PEOPLE = [
  { id: 1, name: 'Mary Kate', nickname: 'MK', img: '', default_address: { address: '03aa', custom_key: '696969', custom_value: 'acct1' },
    wallets: [{ key: { address: '03aa', custom_key: '696969', custom_value: 'acct1' }, recipient_type: 'node' }] },
  { id: 2, name: 'Jo Keys', img: '', default_address: null, wallets: [] },
];
const PICK_RECIPIENTS = [
  { name: 'Mary wallet', saved_id: 1, addresses: [{ address: '03aa', custom_key: '696969', custom_value: 'acct1', recipient_type: 'node', provider: 'fountain.fm' }] },
  { name: 'BoostBot', saved_id: null, addresses: [{ address: 'bot@x.example', recipient_type: 'lnaddress' }] },
];

test('recipientPickRows gives a person row with its default address and leaves out a person with no wallet', () => {
  const { people, payees } = recipientPickRows(PICK_PEOPLE, PICK_RECIPIENTS);
  assert.deepEqual(people.map((r) => r.name), ['MK'], 'ADR 0182 item 14: show the nickname in the recipient picker. Fix recipientPickRows in crates/api/ui/people.js.');
  assert.equal(people[0].line, 'Adds fountain.fm node · account acct1');
  assert.deepEqual(payees.map((r) => r.name), ['BoostBot']);
  assert.equal(payees[0].line, 'LNURL address bot@x.example');
});

test('recipientFromPerson gives the name and the values of the default address, and no split', () => {
  assert.deepEqual(recipientFromPerson(PICK_PEOPLE[0]), {
    name: 'Mary Kate', recipient_type: 'node', address: '03aa', split: '', custom_key: '696969', custom_value: 'acct1', fee: null,
  });
  assert.equal(recipientFromPerson(PICK_PEOPLE[0]).name, 'Mary Kate',
    'ADR 0182 item 15: a new recipient uses the official name. Fix recipientFromPerson in crates/api/ui/people.js.');
});

test('the type menu of the value editor uses the words of ADR 0203 item 82', async () => {
  const { readFileSync } = await import('node:fs');
  const source = shownSource('values.js');
  assert.match(source, /const TYPES = WALLET_TYPES\.map/);
  const { WALLET_TYPES } = await import('../ui/recipients.js');
  assert.deepEqual(WALLET_TYPES.map(([, label]) => label), ['LNURL Address', 'Node Address']);
  assert.match(source, /Add to People/);
});

test('a default address that is not a wallet row gets the type of its form', () => {
  const person = { name: 'Ann', default_address: { address: 'ann@example.com' }, wallets: [{ id: 1, key: { address: '02ab' }, recipient_type: 'node' }] };
  assert.equal(recipientFromPerson(person).recipient_type, 'lnaddress');
  const node = { name: 'Bo', default_address: { address: '03cd' }, wallets: [] };
  assert.equal(recipientFromPerson(node).recipient_type, 'node');
});

import { creditPickRows, creditFromPerson, supportPickRows, fundingFromLink, nostrPickRows } from '../ui/people.js';

const CREDIT_SRC = [
  { id: 1, name: 'Mary Kate', nickname: 'MK', usual_role: 'Vocals', img: 'https://x/mk.jpg', href: 'https://x', keys: [{ npub: 'npub1mku7abcdefghijklmnopq2xh' }, { npub: 'npub1second' }],
    support_links: [{ id: 4, label: 'Support Mary Kate', url: 'https://x/support' }] },
  { id: 2, name: 'Jo Keys', usual_role: '', img: '', href: null, keys: [], support_links: [] },
];

test('creditFromPerson gives the start values of a credit', () => {
  assert.deepEqual(creditFromPerson(CREDIT_SRC[0]), { name: 'Mary Kate', role: 'Vocals', group: null, img: 'https://x/mk.jpg', href: 'https://x', npub: 'npub1mku7abcdefghijklmnopq2xh' });
  assert.deepEqual(creditFromPerson(CREDIT_SRC[1]), { name: 'Jo Keys', role: null, group: null, img: null, href: null, npub: null });
  assert.equal(creditFromPerson(CREDIT_SRC[0]).name, 'Mary Kate',
    'ADR 0182 item 15: a new credit uses the official name. Fix creditFromPerson in crates/api/ui/people.js.');
});

test('creditPickRows gives the role and key line and marks a person in the list', () => {
  const rows = creditPickRows(CREDIT_SRC, []);
  assert.equal(rows.length, 2);
  assert.match(rows[0].line, /^Vocals · /);
  assert.equal(rows[1].line, '');
  assert.equal(rows[0].taken, false);
  assert.equal(rows[0].name, 'MK', 'ADR 0182 item 14: show the nickname in the credits picker. Fix creditPickRows in crates/api/ui/people.js.');
  assert.equal(creditPickRows(CREDIT_SRC, [{ name: 'other', npub: 'npub1mku7abcdefghijklmnopq2xh' }])[0].taken, true);
  assert.equal(creditPickRows(CREDIT_SRC, [{ name: ' jo keys ', npub: null }])[1].taken, true);
  assert.equal(creditPickRows(CREDIT_SRC, [{ name: 'jo  keys', npub: null }])[1].taken, true);
});

test('supportPickRows gives each support link and marks an address in the list', () => {
  const rows = supportPickRows(CREDIT_SRC, []);
  assert.equal(rows.length, 1);
  assert.equal(rows[0].name, 'Support Mary Kate');
  assert.equal(rows[0].line, 'MK · https://x/support',
    'ADR 0182 item 14: show the nickname in the support picker. Fix supportPickRows in crates/api/ui/people.js.');
  assert.equal(rows[0].taken, false);
  assert.equal(supportPickRows(CREDIT_SRC, [{ label: 'a', url: 'https://x/support' }])[0].taken, true);
  assert.deepEqual(fundingFromLink(CREDIT_SRC[0].support_links[0]), { label: 'Support Mary Kate', url: 'https://x/support' });
});

test('a fee payee gets the fee mark, and a picked fee payee starts as a fee', async () => {
  const { withFee, memberText } = await import('../ui/people.js');
  const { rowLines } = await import('../ui/recipients.js');
  const fee = { address: `03ae9f91${'0'.repeat(54)}5e33`, recipient_type: 'node', fee: true };
  assert.equal(withFee(memberText(fee), fee), 'Node address 03ae9f9100…00005e33 · fee');
  assert.deepEqual(rowLines({ addresses: [fee] }), ['Node address 03ae9f9100…00005e33 · fee']);
  const rows = recipientPickRows([], [{ saved_id: null, name: 'Podcast Index', addresses: [{ ...fee, name: 'Podcast Index' }] }]);
  assert.equal(rows.payees[0].line, 'Node address 03ae9f9100…00005e33 · fee');
  assert.equal(rows.payees[0].recipient.fee, 'true');
});

test('personKeys gives each address of each wallet of a person, and no payee', async () => {
  const { personKeys, recipientIdentity } = await import('../ui/people.js');
  const keys = personKeys([
    { saved_id: 4, addresses: [{ address: 'ann@example.com' }, { address: '02ab', custom_value: 'acct' }] },
    { saved_id: null, addresses: [{ address: '03cd' }] },
  ]);
  assert.ok(keys.has(recipientIdentity({ address: 'ann@example.com' })));
  assert.ok(keys.has(recipientIdentity({ address: '02ab', custom_value: 'acct' })));
  assert.ok(!keys.has(recipientIdentity({ address: '03cd' })));
});

// ---- Task 067d: profiles, members and delete ----
import {
  resolveBody, profileMap, keyRow, keyWarning, withProfiles, profileAddressNote, keyItemRow, noProfile, nip05Ok,
} from '../ui/people.js';
import { CONFIRMS } from '../ui/confirms.js';

const NPUB = 'npub1abcdefghijklmnopqrstuvwxyz0123456789abcdefghijklmnopqrs';
const profilesOf = (profile) => profileMap([{ npub: NPUB, picture: null, nip05: null, nip05_ok: false, ...profile }]);

test('resolveBody sends each key one time, 50 keys at most', () => {
  assert.deepEqual(resolveBody(['a', 'a', null, 'b']), { npubs: ['a', 'b'] });
  assert.equal(resolveBody(Array.from({ length: 80 }, (_, i) => `k${i}`)).npubs.length, 50);
});

test('a key row shows the profile name, the short key and NIP-05 checked', () => {
  const row = keyRow(NPUB, profilesOf({ name: 'Mary Kate', nip05_ok: true }), 'Mary Kate');
  assert.equal(row.title, 'Mary Kate');
  assert.equal(row.lines.length, 2);
  assert.equal(row.lines[1], nip05Ok());
  assert.equal(row.warning, null);
  assert.deepEqual(keyRow(NPUB, profilesOf({ name: 'Mary Kate' }), 'Mary Kate').lines.slice(1), []);
});

test('a key row shows the short key while the profiles load or when they fail', () => {
  const row = keyRow(NPUB, null, 'Mary Kate');
  assert.equal(row.title, NPUB.length > 14 ? row.title : NPUB);
  assert.deepEqual(row.lines, []);
  assert.equal(row.warning, null);
});

test('a key with no profile says so and has no warning', () => {
  const row = keyRow(NPUB, profilesOf({ name: null }), 'Mary Kate');
  assert.deepEqual(row.lines, [noProfile()]);
  assert.equal(row.warning, null);
  assert.equal(noProfile(), 'No Nostr profile found');
});

test('the warning of ADR 0203 item 58 shows for a different profile name only', () => {
  assert.equal(keyWarning(NPUB, profilesOf({ name: 'Someone Else' }), 'Mary Kate'),
    'The profile name is not "Mary Kate". Check this key.');
  assert.equal(keyWarning(NPUB, profilesOf({ name: 'Mary Kate Ultra Official' }), 'mary  kate ultra'), null);
  assert.equal(keyWarning(NPUB, profilesOf({ name: null }), 'Mary Kate'), null);
  assert.equal(keyWarning(NPUB, null, 'Mary Kate'), null);
  assert.equal(keyWarning(NPUB, profilesOf({ name: 'O’Brien Official' }), "O'Brien"), null);
  assert.notEqual(keyWarning(NPUB, profilesOf({ name: 'Ann Fountain FM' }), 'ann@fountain.fm'), null);
  assert.equal(keyWarning(NPUB, profilesOf({ name: '☆ Bea' }), '☆'), null, 'A name of symbols only uses its identity key. Fix keyWarning in people.js.');
  assert.notEqual(keyWarning(NPUB, profilesOf({ name: 'Bea' }), '☆'), null);
});

test('Make a Person starts a key with a warning not selected', () => {
  const suggestion = { ...SUGGESTION, credits: [{ name: 'Mary Kate Ultra', href: '', npub: NPUB, same_name: true }] };
  assert.equal(makePersonStart(suggestion).keys[0].checked, true);
  assert.equal(makePersonStart(suggestion, profilesOf({ name: 'Someone Else' })).keys[0].checked, false);
  assert.equal(makePersonStart(suggestion, profilesOf({ name: 'Mary Kate Ultra' })).keys[0].checked, true);
  assert.equal(withProfiles(makePersonStart(suggestion), profilesOf({ name: 'Someone Else' })).keys[0].checked, false);
  assert.equal(keyItemRow(NPUB, profilesOf({ name: 'Someone Else' }), 'Mary Kate').warning !== null, true);
});

test('the LNURL address line names the profile and the key', () => {
  const short = keyRow(NPUB, null).title;
  assert.equal(profileAddressNote(NPUB, profilesOf({ name: 'Mary Kate' })), `From the Nostr profile Mary Kate (${short}) · keysend checked`);
  assert.equal(profileAddressNote(NPUB, null), `From the Nostr profile ${short} · keysend checked`);
  assert.equal(profileAddressNote(NPUB, profilesOf({ name: null })), `From the Nostr profile ${short} · keysend checked`);
});

test('a wallet gives each member, and the menu offers each one', () => {
  const alby = {
    ...MK,
    wallets: [{
      id: 2, key: KEY('02cd'), recipient_type: 'node',
      members: [{ key: KEY('02cd'), recipient_type: 'node' }, { key: KEY('a@getalby.com'), recipient_type: 'lnaddress' }],
    }],
  };
  const groups = walletGroups(alby, [{ addresses: [{ address: '02cd', custom_key: null, custom_value: null, provider: 'Alby', feeds: 2 }] }]);
  assert.deepEqual(groups[0].members.map((m) => m.key.address), ['a@getalby.com', '02cd']);
  assert.equal(groups[0].members[1].member.provider, 'Alby');
  assert.equal(groups[0].members[1].count, 2);
  assert.deepEqual(addressOptions(groups).map(([, text]) => text), ['LNURL address a@getalby.com', 'Alby node']);
});

test('ADR 0203: the person page ends with the delete, the confirmation and the sheet title', () => {
  const sections = pageSequence('person');
  assert.deepEqual(sections[sections.length - 1], { id: 'delete', tier: 'limits', tab: 'settings' });
  const confirm = CONFIRMS.deletePerson('Mary Kate');
  assert.equal(confirm.title, 'Delete Mary Kate from People?');
  assert.equal(confirm.text, 'Studio deletes this person and its links. Studio changes no feed.');
  assert.equal(confirm.action, 'Delete the Person');
  assert.equal(confirm.role, 'destructive');
  assert.equal(SHEET_TITLES.remove, 'Remove from Feeds');
});

// ---- Add to a person, more from your feeds and merge (task 067e) ----
import {
  personChoices, hasItem, addToRows, addSelectedCount, addItemsBody, addItemsLabel, moreRows, moreItemBody, causeText,
  mergeLinks, mergeResult, mergeBody, mergeTitle, addToTitle,
} from '../ui/people.js';

const KEYP = (address, custom_key = null, custom_value = null) => ({ address, custom_key, custom_value });
const HAVING = {
  id: 7,
  name: 'Sir HeyCitizen',
  credit_names: [{ id: 1, identity: 'i1', name: 'Mary Kate Ultra', normal: 'mary kate ultra' }],
  keys: [{ id: 1, npub: 'npub1a' }, { id: 2, npub: 'npub1k' }],
  wallets: [{ id: 3, key: KEYP('a@x.example'), recipient_type: 'lnaddress', members: [{ key: KEYP('02ab', 'k', 'v') }] }],
  support_links: [{ id: 4, label: 'Tip', url: 'https://t.example' }],
};

test('personChoices sorts A to Z and leaves one person out', () => {
  const list = [{ id: 2, name: 'beta' }, { id: 1, name: 'Alpha' }, { id: 3, name: 'Gamma' }];
  assert.deepEqual(personChoices(list), [['1', 'Alpha'], ['2', 'beta'], ['3', 'Gamma']]);
  assert.deepEqual(personChoices(list, 2), [['1', 'Alpha'], ['3', 'Gamma']]);
});

test('the rows of Add to a Person give New and Already in, with no check for Already in', () => {
  const state = {
    name: 'Mary Kate Ultra',
    credits: [
      { item: { name: 'Mary Kate Ultra', normal: 'mary kate ultra', href: '', npub: 'npub1a', roles: [], feeds: [] }, checked: true },
      { item: { name: 'MK', normal: 'mk', href: '', npub: '', roles: credited('vocals'), feeds: [] }, checked: true },
    ],
    recipients: [{ item: { key: KEYP('02ab', 'k', 'v'), recipient_type: 'node', feeds: [] }, checked: true }],
    keys: [{ item: 'npub1k', checked: true }, { item: 'npub1z', checked: false }],
  };
  const groups = addToRows(state, HAVING);
  const flat = groups.flatMap((g) => g.rows);
  assert.deepEqual(flat.map((r) => [r.group, r.already, r.checked]), [
    ['credits', true, false], ['credits', false, true], ['recipients', true, false], ['keys', true, false], ['keys', false, false],
  ]);
  assert.ok(flat[0].lines.includes('Already in Sir HeyCitizen'));
  assert.ok(flat[1].lines.includes('New'));
  assert.equal(hasItem(HAVING, 'recipients', { key: KEYP('a@x.example') }), true);
  assert.equal(addSelectedCount(state, HAVING), 1);
  assert.deepEqual(addItemsBody(state, HAVING), { credits: [['MK', '', '']], recipients: [], keys: [], websites: [] });
  assert.equal(addItemsLabel(1), 'Add 1 Item');
  assert.equal(addItemsLabel(3), 'Add 3 Items');
  assert.equal(addToTitle('X'), 'Add to a Person: X');
});

test('the rows of More from your feeds give the item, its feeds and its cause', () => {
  const items = [
    { kind: 'credit', name: 'Hey', href: '', npub: 'npub1k', roles: credited('vocals'), feeds: [1, 2], cause: 'same_npub' },
    { kind: 'payee', key: KEYP('a@x.example'), name: 'Hey', recipient_type: 'lnaddress', feeds: [1], cause: 'same_wallet' },
  ];
  const rows = moreRows(items, new Map([[1, 'One'], [2, 'Two']]));
  // With no profile, a credit with a key shows the short key.
  assert.equal(rows[0].title, 'npub1k');
  assert.ok(rows[0].lines.includes('Nostr key in the credit vocals'));
  // With a profile, it shows the profile name and the warning of ADR 0203 item 58.
  const named = moreRows(items, null, new Map([['npub1k', { npub: 'npub1k', name: 'City Radio' }]]), 'Hey')[0];
  assert.equal(named.title, 'City Radio');
  assert.equal(named.warning, 'The profile name is not "Hey". Check this key.');
  // ADR 0203 item 54: a credit in two releases has the title "2 releases".
  assert.equal(moreRows([{ ...items[0], npub: '' }])[0].title, '2 releases');
  assert.ok(rows[0].lines.includes('One, Two'));
  assert.ok(rows[0].lines.includes(causeText('same_npub')));
  assert.equal(rows[1].title, 'LNURL address a@x.example');
  assert.ok(rows[1].lines.includes('The wallet is a wallet of this person'));
  assert.deepEqual(rows[0].body, { credits: [['Hey', '', 'npub1k']], recipients: [], keys: [] });
  assert.deepEqual(moreItemBody(items[1]), { credits: [], recipients: [[KEYP('a@x.example'), 'lnaddress']], keys: [] });
  for (const c of ['same_name', 'same_credit_name', 'same_npub', 'same_wallet']) assert.notEqual(causeText(c), '');
  assert.notEqual(new Set(rows.map((r) => r.key)).size, 1);
});

test('the merge sheet gives the links of the other person and the result line', () => {
  const other = {
    id: 9, name: 'Other', keys: [{ id: 5, npub: 'npub1k' }, { id: 6, npub: 'npub1m' }],
    wallets: [{ id: 8, key: KEYP('b@x.example'), recipient_type: 'lnaddress' }],
    credit_names: [{ id: 10, identity: 'i2', name: 'Vox' }],
    credit_name_uses: [{ id: 10, feeds: 1, title: 'The Album', roles: credited('vocals') }], support_links: [],
  };
  const links = mergeLinks(other);
  assert.deepEqual(links.map((l) => l.lines[0] || 'wallet'), ['wallet', 'Nostr key', 'Nostr key', 'Credit name · The Album · vocals']);
  assert.deepEqual(mergeLinks(null), []);
  const lines = (uses) => mergeLinks({ credit_names: [{ id: 1, name: 'Vox' }], credit_name_uses: uses })[0].lines[0];
  assert.equal(lines([{ id: 1, feeds: 1, title: 'The Album', roles: [] }]), 'Credit name · The Album');
  assert.equal(lines([{ id: 1, feeds: 3, title: null, roles: [] }]), 'Credit name · 3 feeds');
  assert.equal(lines([{ id: 1, feeds: 0, title: null, roles: [] }]), 'Credit name');
  const result = mergeResult(HAVING, other);
  assert.equal(result.title, 'Sir HeyCitizen');
  assert.equal(result.lines[0], '3 Nostr keys · 2 wallets · 2 credit names · 1 support link');
  assert.match(result.lines[1], /stay as in Sir HeyCitizen/);
  assert.deepEqual(mergeBody('9'), { other: 9 });
  assert.equal(mergeTitle('X'), 'Merge with X');
});

// ---- Task 075c: the sheets Check, Correct the Feeds and Add to a Person ----
import {
  NEW_PERSON, SELECT_PERSON, checkSheetTitle, checkSheetStart, checkSheetChoices, checkSheetHint, checkSheetPerson, checkSheetLabel, checkSheetReady,
  walletToPersonStart, walletToPersonReady, walletToPersonLabel, correctCount, correctButtonLabel, correctFeedIds,
  correctStart, correctKeyStart, correctOptions, shownCorrection, otherPayeesLine, correctKeyChoices, correctBody, cachedCorrectionRows, correctPlaceLine, correctEmpty, correctEmptyText,
} from '../ui/people.js';
import { addWalletSections, walletBodyOf } from '../ui/recipients.js';

const CHECK_SUGGESTION = {
  identity: 'i', name: 'Mary', person_id: null, item_keys: [],
  credits: [{ name: 'Mary', href: '', npub: 'npub1m', roles: credited('vocals'), feeds: [1], same_name: true }],
  recipients: [{ key: KEYP('mary@x.example'), recipient_type: 'lnaddress', feeds: [1], same_name: true }],
};
const CHECK_PEOPLE = [{ id: 9, name: 'Mary', credit_names: [], keys: [], wallets: [] }, { id: 4, name: 'Anna', credit_names: [], keys: [], wallets: [] }];

test('the sheet Check starts on the person with the name, else asks for a person', () => {
  assert.equal(checkSheetTitle('Mary'), 'Check: Mary');
  const noPeople = checkSheetStart(CHECK_SUGGESTION, null, []);
  assert.equal(noPeople.personId, NEW_PERSON,
    'ADR 0272 item 7: start on "A new person" when none exists. Give persons to checkSheetStart.');
  assert.equal(noPeople.showPerson, false,
    'ADR 0272 item 7: hide menu "Person" when none exists. Use showPerson from checkSheetStart.');
  const unmatched = checkSheetStart(CHECK_SUGGESTION, null, CHECK_PEOPLE);
  assert.equal(unmatched.personId, SELECT_PERSON,
    'ADR 0272 item 8: without a match, start on "Select a person". Keep the current menu start.');
  assert.equal(unmatched.showPerson, true,
    'ADR 0272 item 8: keep menu "Person" when a person exists. Give persons to checkSheetStart.');
  const match = checkSheetStart({ ...CHECK_SUGGESTION, person_id: 9 }, null, CHECK_PEOPLE);
  assert.equal(match.personId, '9',
    'ADR 0272 item 8: start on the person with this name. Give persons to checkSheetStart.');
  assert.equal(match.showPerson, true,
    'ADR 0272 item 8: keep menu "Person" when a person exists. Give persons to checkSheetStart.');
  assert.deepEqual(checkSheetChoices(CHECK_PEOPLE), [[NEW_PERSON, 'A new person'], ['4', 'Anna'], ['9', 'Mary']]);
  assert.equal(checkSheetHint({ ...CHECK_SUGGESTION, person_id: 9 }, '9'), 'You have a person with this name. Studio adds the selected items to it.');
  assert.equal(checkSheetHint({ ...CHECK_SUGGESTION, person_id: 9 }, '4'), undefined);
  assert.equal(checkSheetHint(CHECK_SUGGESTION, NEW_PERSON), undefined);
});

test('the primary button of the sheet Check follows the person selection', () => {
  const fresh = checkSheetStart(CHECK_SUGGESTION, null, []);
  assert.equal(checkSheetPerson(fresh, CHECK_PEOPLE), null);
  assert.equal(checkSheetLabel(fresh, null), 'Make the Person');
  assert.equal(checkSheetReady(fresh, null), true);
  const newPerson = fresh;
  assert.equal(checkSheetLabel(newPerson, null), 'Make the Person');
  assert.equal(checkSheetReady(newPerson, null), true);
  assert.equal(checkSheetReady({ ...newPerson, name: '  ' }, null), false);
  const match = checkSheetStart({ ...CHECK_SUGGESTION, person_id: 9 }, null, CHECK_PEOPLE);
  const person = checkSheetPerson(match, CHECK_PEOPLE);
  assert.equal(person.name, 'Mary');
  // The credit, the wallet and the key are new: three items.
  assert.equal(checkSheetLabel(match, person), 'Add 3 Items');
  assert.equal(checkSheetReady(match, person), true);
  const one = { ...match, credits: [], keys: [], recipients: match.recipients };
  assert.equal(checkSheetLabel(one, person), 'Add 1 Item');
  assert.equal(checkSheetReady({ ...one, recipients: [] }, person), false);
  // A new person shows no flag on its rows.
  assert.ok(!addToRows(newPerson, null).flatMap((g) => g.rows).some((r) => r.lines.includes('New')));
});

const CORRECT_PERSON = {
  id: 7, name: 'HeyCitizen', usual_role: 'Audio Engineer', img: 'https://x.example/a.jpg', href: '',
  default_address: { address: 'hey@example.com' }, keys: [{ npub: 'npub1a' }], wallets: [{ id: 1 }],
};

test('the sheet Correct the Feeds starts with the payees of the name not selected', () => {
  const start = correctStart(CORRECT_PERSON);
  assert.deepEqual(start, { key: true, npub: 'npub1a', payment: true, picture: true, website: false, role: true, other_payees: false });
  const possible = { feeds: [{ feed_id: 1, changes: ['key', 'payment', 'picture', 'role', 'other_payees'].map((kind) => ({ kind, places: [{ kind: 'channel' }] })) }] };
  assert.deepEqual(correctOptions(CORRECT_PERSON, start, null, possible).map((o) => o.label), [
    'Nostr key', 'Payment address', 'Picture', 'Role', 'Replace other addresses named "HeyCitizen"']);
  assert.deepEqual(correctBody(start), { kind: 'correct', key: 'npub1a', payment: true, picture: true, website: false, role: true, other_payees: false });
  assert.equal(correctBody({ ...start, key: false }).key, null);
});

test('the correction sheet uses only changes with places and keeps the key menu', () => {
  const bare = { ...CORRECT_PERSON, keys: [], wallets: [] };
  const possible = { feeds: [{ feed_id: 1, changes: [{ kind: 'website', places: [{ kind: 'channel' }] }] }] };
  assert.deepEqual(correctOptions(bare, correctStart(bare), null, possible).map((o) => o.id), ['website']);
  assert.deepEqual(correctOptions(bare, correctStart(bare), null, possible, [2]).map((o) => o.id), [],
    'ADR 0294 item 15: a change with a place only in a feed that is not selected has no row. Filter the feeds of correctOptions by selectedIds in crates/api/ui/people.js.');
  assert.equal(correctStart(bare).key, false);
  assert.deepEqual(correctKeyChoices(CORRECT_PERSON), []);
  assert.deepEqual(correctKeyChoices({ ...CORRECT_PERSON, keys: [{ npub: 'npub1a' }, { npub: 'npub1b' }] }, new Map([['npub1b', { name: 'City Radio' }]])).map((c) => c[1]),
    ['npub1a', 'City Radio']);
});

test('the count and the feeds of the correction come from the check', () => {
  const check = { feeds: [
    { feed_id: 1, state: 'needs_correction' }, { feed_id: 2, state: 'not_default' }, { feed_id: 3, state: 'correct' },
  ] };
  assert.equal(correctCount(check), 2);
  assert.deepEqual(correctFeedIds(check), [1, 2]);
  assert.equal(correctButtonLabel(1), 'Correct 1 Feed');
  assert.equal(correctButtonLabel(3), 'Correct 3 Feeds');
});

test('the correction rows show each selected action at its core place', () => {
  const possible = { feeds: [
    { feed_id: 1, title: 'One', changes: [{ kind: 'key', places: [{ kind: 'channel' }, { kind: 'item', number: 2, title: 'Lies' }] }] },
    { feed_id: 5, title: 'Five', changes: [{ kind: 'picture', places: [{ kind: 'live_item', title: 'Session' }] }] },
  ] };
  const fields = { key: true, picture: true };
  assert.deepEqual(cachedCorrectionRows(possible, fields, {}, 'Ann'), [
    { id: 1, title: 'One', checked: true, lines: ['Release: put their Nostr key', 'Track 2 "Lies": put their Nostr key'] },
    { id: 5, title: 'Five', checked: true, lines: ['Live show "Session": put their picture'] },
  ]);
  assert.equal(cachedCorrectionRows(possible, fields, { 1: false }, 'Ann')[0].checked, false,
    'ADR 0379 item 94: keep the row that the user cleared. Fix cachedCorrectionRows.');
  assert.equal(correctPlaceLine({ kind: 'channel' }, 'website'), 'Release: put their website');
  assert.equal(correctPlaceLine({ kind: 'item', number: 4, title: 'Song' }, 'role'), 'Track 4 "Song": give their usual role');
  assert.equal(correctPlaceLine({ kind: 'channel' }, 'other_payees', 'Ann'), 'Release: replace the address named "Ann"');
  assert.deepEqual(cachedCorrectionRows({ feeds: [] }, fields, {}, 'Ann'), [],
    'ADR 0294 item 21: no possible correction gives no feed row. Fix cachedCorrectionRows.');
  assert.equal(correctEmpty(), 'Each selected feed is correct.');
});

test('the change line of a correction names the selected changes', () => {
  const op = { kind: 'correct', npub: 'npub1a', payment: true, other_payees: false, img: 'x', href: null, role: null };
  assert.equal(changeLine({ operation: op, feeds: [{}, {}] }, 'Hey'), 'Correct the Nostr key, the payment address and the picture of Hey in 2 feeds');
  assert.equal(changeTitle(op), 'Correct the Feeds', 'UI finding 152: give changeTitle in people.js a case for "correct".');
});

test('a correction sends only the changes that the sheet shows (UI finding 149)', () => {
  const possible = { feeds: [{ feed_id: 1, changes: [{ kind: 'key', places: [{ kind: 'channel' }] }] }] };
  const start = correctStart(CORRECT_PERSON);
  const body = correctBody(shownCorrection(start, correctOptions(CORRECT_PERSON, start, null, possible)));
  assert.deepEqual(body, { kind: 'correct', key: 'npub1a', payment: false, picture: false, website: false, role: false, other_payees: false },
    'UI finding 149: use shownCorrection of people.js before correctBody in CorrectForm. Review must not name a change that has no place.');
});

test('an option of the correction sheet stays after the user clears it (UI finding 155)', () => {
  const owner = 'ADR 0294 item 15: give correctOptions each possible feed that the user did not clear, not only the feeds with a row.';
  const place = [{ kind: 'channel' }];
  const possible = { feeds: [{ feed_id: 1, changes: [{ kind: 'key', places: place }] }, { feed_id: 2, changes: [{ kind: 'role', places: place }] }] };
  const start = correctStart(CORRECT_PERSON);
  const ids = (offered) => correctOptions(CORRECT_PERSON, start, null, possible, offered).map((o) => o.id);
  assert.deepEqual(ids([1, 2]), ['key', 'role'], owner);
  assert.deepEqual(ids([2]), ['role'], owner);
  const options = [{ id: 'key' }];
  assert.equal(correctEmptyText({ key: false, picture: true }, options), 'Select a change to see its feeds.', 'ADR 0294 item 21: the feeds are not correct while no shown change is selected.');
  assert.equal(correctEmptyText({ key: true }, options), correctEmpty());
  assert.equal(correctEmptyText({ key: false }, []), correctEmpty());
});

test('the sheet Add to a Person of a payee asks for a person first', () => {
  const noPeople = walletToPersonStart('DuhLaurien', []);
  assert.deepEqual(noPeople, { personId: NEW_PERSON, name: 'DuhLaurien', showPerson: false },
    'ADR 0272 item 9: start on "A new person" when none exists. Give persons to walletToPersonStart.');
  const people = [{ id: 4, name: 'Anna' }, { id: 9, name: 'DuhLaurien' }];
  const unmatched = walletToPersonStart('No Match', people, null);
  assert.deepEqual(unmatched, { personId: SELECT_PERSON, name: 'No Match', showPerson: true },
    'ADR 0272 item 9: without a match, keep menu "Person" on "Select a person". Give null as match ID to walletToPersonStart.');
  const start = walletToPersonStart('DuhLaurien', people, 9);
  assert.deepEqual(start, { personId: '9', name: 'DuhLaurien', showPerson: true },
    'ADR 0272 item 9: start on the person from the match API. Give its person_id to walletToPersonStart.');
  assert.equal(walletToPersonLabel(start), 'Add the Wallet');
  assert.equal(walletToPersonReady(start), true);
  assert.equal(walletToPersonReady(unmatched), false);
  const newPerson = { ...unmatched, personId: NEW_PERSON };
  assert.equal(walletToPersonLabel(newPerson), 'Make the Person');
  assert.equal(walletToPersonReady({ ...newPerson, name: ' ' }), false);
  assert.equal(walletToPersonLabel({ ...start, personId: '4' }), 'Add the Wallet');
  assert.equal(walletToPersonReady({ ...start, personId: '4', name: '' }), true);
});

test('the sheet Add a Wallet has its form first, then the payees with no person', () => {
  const recipients = [
    { address: 'saved@x.example', recipient_type: 'lnaddress', saved_id: 5, feeds: 1 },
    { address: 'duh@x.example', name: 'DuhLaurien', recipient_type: 'lnaddress', saved_id: null, feeds: 1 },
  ];
  const sections = addWalletSections(recipients);
  assert.deepEqual(sections.map((s) => s.id), ['different', 'payees']);
  assert.equal(sections[0].title, '');
  assert.deepEqual(sections[1].rows.map((r) => r.title), ['DuhLaurien']);
  assert.deepEqual(sections[1].rows[0].body, { address: 'duh@x.example', custom_key: null, custom_value: null, recipient_type: 'lnaddress' });
  assert.deepEqual(addWalletSections([]).map((s) => s.id), ['different']);
  assert.equal(walletBodyOf({ address: 'a', addresses: [{ address: '02ab', recipient_type: 'node' }, { address: 'a@x.example', recipient_type: 'lnaddress' }] }).address, 'a@x.example');
});

test('ADR 0113: the list of suggestions is open, collapsed or none', async () => {
  const { detailList } = await import('../ui/people.js');
  const detail = { img: [{ value: 'https://a.example/1.jpg', sources: [{ kind: 'profile', npub: 'npub1abcdefghijklmnop' }] }, { value: 'https://a.example/2.jpg', sources: [] }], href: [] };
  const open = detailList('img', '  ', detail, null, new Map(), []);
  assert.equal(open.state, 'open');
  assert.equal(open.heading, 'Suggestions for the picture');
  assert.equal(open.rows.length, 2);
  assert.equal(open.rows[0].profile, 'npub1abcdefghijklmnop');
  const collapsed = detailList('img', 'https://x.example/p.jpg', detail, null, new Map(), []);
  assert.equal(collapsed.state, 'collapsed');
  assert.equal(collapsed.collapsedLine, '2 other pictures in your feeds and profiles');
  assert.equal(detailList('img', 'x', { img: [detail.img[0]] }, null, new Map(), []).collapsedLine, '1 other picture in your feeds and profiles');
  const none = detailList('href', '', detail, null, new Map(), []);
  assert.equal(none.state, 'none');
  assert.equal(none.heading, 'Suggestions for the information address');
  assert.equal(detailList('href', '', null, null, new Map(), []).state, 'none');
  const sites = { href: [{ value: 'https://a.example', sources: [] }, { value: 'https://b.example', sources: [] }] };
  assert.equal(detailList('href', 'https://c.example', sites, null, new Map(), []).collapsedLine, '2 other websites in your feeds and profiles');
  assert.equal(detailList('href', 'x', { href: [sites.href[0]] }, null, new Map(), []).collapsedLine, '1 other website in your feeds and profiles');
});

test('ADR 0113: the source lines name each source and join with a dot', async () => {
  const { detailSourceLine, profileMap } = await import('../ui/people.js');
  const titles = new Map([[1, 'Night Signals'], [2, 'Low Tide'], [9, 'HeyCitizen']]);
  const feeds = [{ id: 9, title: 'HeyCitizen', medium: 'publisher', publisher_roles: ['artist'], role_kind: { label: 'Artist', dot: 'artist' } }];
  const profiles = profileMap([{ npub: 'npub1named', name: 'Hey Citizen' }]);
  assert.equal(detailSourceLine([{ kind: 'profile', npub: 'npub1named' }], 'img', profiles, titles, feeds), 'From the Nostr profile Hey Citizen');
  assert.match(detailSourceLine([{ kind: 'profile', npub: 'npub1abcdefghijklmnopqrstuvwxyz' }], 'img', null, titles, feeds), /^From the Nostr profile npub1/);
  assert.equal(detailSourceLine([{ kind: 'credit', feed_ids: [1, 2] }], 'img', null, titles, feeds), 'In the credits of 2 feeds: Night Signals, Low Tide');
  assert.equal(detailSourceLine([{ kind: 'credit', feed_ids: [1] }], 'href', null, titles, feeds), 'In the credit of 1 feed: Night Signals');
  assert.equal(detailSourceLine([{ kind: 'member', feed_id: 9 }], 'img', null, titles, feeds), 'The image of the artist feed HeyCitizen');
  assert.equal(detailSourceLine([{ kind: 'member', feed_id: 9 }], 'href', null, titles, feeds), 'The link of the artist feed HeyCitizen');
  assert.equal(detailSourceLine([{ kind: 'profile', npub: 'npub1named' }, { kind: 'member', feed_id: 9 }], 'href', profiles, titles, feeds),
    'From the Nostr profile Hey Citizen · the link of the artist feed HeyCitizen');
});

test('the change of the payees of the name says what it replaces, and with which address (ADR 0203 item 71)', () => {
  const key = { address: 'heycitizen@getalby.com' };
  assert.equal(otherPayeesLine('HeyCitizen', key, 2),
    '2 payments to the name "HeyCitizen" go to an address that is not in this person. Studio replaces them with heycitizen@getalby.com. Select this only when that address is yours too.');
  assert.match(otherPayeesLine('HeyCitizen', key, 1), /^1 payment to the name "HeyCitizen" goes to .* Studio replaces it with heycitizen@getalby.com\./);
  assert.match(otherPayeesLine('HeyCitizen', null, 0), /^A payment to the name .* with the default address\./);
  const change = (payment_count) => ({ kind: 'other_payees', payment_count });
  const possible = { feeds: [{ feed_id: 1, changes: [change(2)] }, { feed_id: 2, changes: [change(3)] }] };
  const person = { ...CORRECT_PERSON, name: 'HeyCitizen', default_address: key };
  const line = (ids) => correctOptions(person, {}, null, possible, ids)[0]?.line;
  assert.equal(line([1]), otherPayeesLine(person.name, key, 2));
  assert.equal(line([1, 2]), otherPayeesLine(person.name, key, 5));
  assert.equal(line([]), undefined);
});

test('the key of Correct the Feeds is never a key with the warning by default (ADR 0203 item 58)', () => {
  const person = { ...CORRECT_PERSON, keys: [{ npub: 'npub1radio' }, { npub: 'npub1mine' }] };
  const profiles = new Map([['npub1radio', { name: 'City Radio' }], ['npub1mine', { name: 'Sir HeyCitizen' }]]);
  const start = correctStart(person);
  assert.equal(correctKeyStart(person, start, profiles).npub, 'npub1mine',
    'ADR 0203 item 58: the sheet must start on a key with no warning. Check correctKeyStart.');
  const only = { ...CORRECT_PERSON, keys: [{ npub: 'npub1radio' }] };
  const fields = correctKeyStart(only, correctStart(only), profiles);
  assert.equal(fields.key, false, 'A person with only keys of other accounts must not write a key by default.');
  const possible = { feeds: [{ feed_id: 1, changes: [{ kind: 'key', places: [{ kind: 'channel' }] }] }] };
  const line = correctOptions(only, { ...fields, key: true }, profiles, possible).find((o) => o.id === 'key').line;
  assert.match(line, /Put their Nostr key into each credit\. The profile name is not "HeyCitizen"\. Check this key\./,
    'ADR 0294 item 18: the key warning stays after the new action line. Fix correctOptions.');
});

// ---- Task 080b: Find on musicindex (ADR 0117) ----

const ROW = (kind, extra = {}) => ({
  feed_guid: 'g1', title: 'DuhLaurien', image_url: null, level: 'role', kind, releases: 3, host: 'wavlake.com',
  has: { picture: true, website: true, wallet: true, npub: false }, ...extra,
});

// The words of each state, as the core gives them from musicindex_publisher
// (ADR 0333 items 1 and 3).
const WORDS = {
  artist: { label: 'Confirmed', help_text: 'The two feeds name each other and give this role.', marker: 'filled', role_text: 'Artist', state_text: '', row_text: 'Artist' },
  label: { label: 'Confirmed', help_text: 'The two feeds name each other and give this role.', marker: 'filled', role_text: 'Label', state_text: '', row_text: 'Label' },
  inferred: { label: 'Role from the release', help_text: 'The two feeds name each other. The role comes from the release.', marker: 'hollow', role_text: 'Artist', state_text: 'role from the release', row_text: 'Artist · role from the release' },
  claim: { label: 'Claim', help_text: 'Only one feed names the other. The link waits for the other feed.', marker: 'hollow_with_claim', role_text: '', state_text: 'claim', row_text: 'Claim' },
};

test('the dot, the type line and the help text of each kind of row (ADR 0333 items 3, 5 and 6)', () => {
  assert.deepEqual(lookupKind(ROW({ type: 'role', roles: ['artist'], dot: 'artist' }, { link: WORDS.artist })), { dot: 'artist', text: 'Artist · 3 releases', help: WORDS.artist.help_text });
  assert.deepEqual(lookupKind(ROW({ type: 'role', roles: ['label'], dot: 'label' }, { releases: 1, link: WORDS.label })), { dot: 'label', text: 'Label · 1 release', help: WORDS.label.help_text });
  assert.deepEqual(lookupKind(ROW({ type: 'role', roles: ['label'], dot: 'label' }, { releases: 2, link: WORDS.label })), { dot: 'label', text: 'Label · 2 releases', help: WORDS.label.help_text });
  assert.deepEqual(lookupKind(ROW({ type: 'role', roles: ['record label'], dot: 'neutral' }, { link: { row_text: 'Record label', help_text: 'h' } })), { dot: 'neutral', text: 'Record label · 3 releases', help: 'h' },
    'musicindex ADR 0158 R-AGREED-2 items 3 and 5: the core gives the color name of the dot, and an RSS word is never a class name. Use kind.dot in lookupKind of crates/api/ui/people.js.');
  assert.deepEqual(lookupKind(ROW({ type: 'inferred_artist' }, { releases: 1, link: WORDS.inferred })), { dot: 'artist hollow', text: 'Artist · role from the release · 1 release', help: WORDS.inferred.help_text });
  assert.deepEqual(lookupKind(ROW({ type: 'no_role' }, { level: 'two_way', releases: 2, link: null })), { dot: 'feed hollow', text: 'Feed · two-way links, no role', help: null });
  assert.deepEqual(lookupKind(ROW({ type: 'unverified' }, { level: 'name_only', releases: null, link: WORDS.claim })), { dot: 'feed hollow', text: 'Claim', help: WORDS.claim.help_text });
});

test('the groups of a search keep the three levels in sequence and leave out an empty level (ADR 0117 item 4)', () => {
  assert.deepEqual(LOOKUP_LEVELS.map((l) => l.heading), ['Confirmed', 'Two-way links', 'Claims']);
  assert.deepEqual(LOOKUP_LEVELS.map((l) => l.note), [
    'The feed and its releases name each other and give the role.',
    'The feed and its releases name each other. The role comes from the release, or they give no role.',
    'No release names this feed back. Only the name matches.',
  ], 'ADR 0333 item 4 gives the notes of the levels.');
  const rows = [
    ROW({ type: 'unverified' }, { feed_guid: 'c', level: 'name_only' }),
    ROW({ type: 'role', roles: ['artist'] }, { feed_guid: 'a' }),
    ROW({ type: 'no_role' }, { feed_guid: 'b', level: 'two_way' }),
    ROW({ type: 'role', roles: ['label'] }, { feed_guid: 'd' }),
  ];
  const groups = lookupGroups(rows);
  assert.deepEqual(groups.map((g) => g.heading), ['Confirmed', 'Two-way links', 'Claims']);
  assert.deepEqual(groups[0].rows.map((r) => r.feed_guid), ['a', 'd'], 'ADR 0117 item 4: a level keeps the sequence of the search.');
  assert.deepEqual(lookupGroups([rows[1]]).map((g) => g.heading), ['Confirmed']);
  assert.deepEqual(lookupGroups([]), []);
});

test('the host and the values of a row, or null with no detail (ADR 0117 item 7)', () => {
  assert.equal(hasLine(ROW({ type: 'role', roles: ['artist'] })), 'wavlake.com · a picture, a website and a wallet');
  assert.equal(hasLine(ROW({ type: 'role', roles: ['artist'] }, { has: { picture: true, website: false, wallet: false, npub: false } })), 'wavlake.com · a picture');
  assert.equal(hasLine(ROW({ type: 'role', roles: ['artist'] }, { host: null, has: { picture: false, website: false, wallet: false, npub: false } })), null);
  assert.equal(hasLine(ROW({ type: 'role', roles: ['artist'] }, { has: { picture: false, website: false, wallet: false, npub: false } })), 'wavlake.com');
});

const RAW = (state = 'new') => ({ value: 'v', state });
const PENDING = savedValues(MK);

test('the start values and the rows of a fill (ADR 0117 items 9 to 12)', () => {
  const values = {
    title: 'DuhLaurien',
    picture: { value: 'https://x.example/p.jpg', state: 'new' },
    website: { value: 'https://duh.example', state: 'current' },
    wallets: [
      { value: 'duh@x.example', name: null, recipient_type: 'lnaddress', split: '100', lookup: 'found', key: KEY('duh@x.example'), state: 'new' },
      { value: '02ff', name: null, recipient_type: 'node', split: '5', lookup: null, key: KEY('02ff'), state: 'has_wallet' },
      { value: '03ee', name: null, recipient_type: 'node', split: '1', lookup: null, key: KEY('03ee'), state: { other_person: { id: 9, name: 'Ann' } } },
      { value: 'zz', name: null, recipient_type: 'node', split: null, lookup: null, key: null, state: 'new' },
    ],
    npub: null,
  };
  const rows = fillRows(values, PENDING);
  const byId = Object.fromEntries(rows.map((r) => [r.id, r]));
  assert.equal(byId.img.selected, true, 'ADR 0117 item 11: the picture starts selected when its field is empty.');
  assert.equal(byId.href.selectable, false, 'ADR 0117 item 12: the current value has no check box.');
  assert.deepEqual(byId.href.lines, ['Already the value of this person']);
  assert.equal(byId['wallet:0'].selectable, true);
  assert.equal(byId['wallet:0'].selected, false, 'ADR 0117 item 11: a wallet starts not selected.');
  assert.deepEqual(byId['wallet:0'].lines.slice(0, 3), ['LNURL address', 'The feed gives no name for this recipient.', 'The value block of the feed · share 100']);
  const named = fillRows({ ...values, wallets: [{ ...values.wallets[0], name: 'Music Side Project' }] }, PENDING);
  assert.ok(named.find((r) => r.id === 'wallet:0').lines.includes('Paid to: Music Side Project'),
    'ADR 0117 item 9: a wallet row names its recipient. The human test of 0.1.0-rc.19 found a row with no clue of who the recipient was.');
  assert.ok(byId['wallet:0'].lines.includes('Checked with keysend'));
  assert.ok(byId['wallet:0'].lines.includes('A feed can pay a band member, a collaborator or an app. Add this wallet only when this recipient is this person.'));
  assert.equal(byId['wallet:1'].selectable, false);
  assert.ok(byId['wallet:1'].lines.includes('Already a wallet of this person'));
  assert.equal(byId['wallet:2'].selectable, false);
  assert.ok(byId['wallet:2'].lines.includes('A wallet of Ann'));
  assert.equal(byId['wallet:3'].selectable, false, 'A wallet with no key cannot be selected.');
  assert.equal(byId.npub.selectable, false, 'A feed with no Nostr key has no check box.');
  assert.deepEqual(byId.npub.lines, ['This feed gives no Nostr key. Use “Add a Nostr Key” to search the Nostr profiles.']);
  const filled = fillRows({ ...values, picture: { value: 'https://x.example/p.jpg', state: 'new' } }, { ...PENDING, img: 'https://old.example/p.jpg' });
  assert.equal(filled.find((r) => r.id === 'img').selected, false, 'A picture starts not selected when its field has a value.');
});

test('a value that is not an http or https address is not in the rows (ADR 0117 item 10)', () => {
  const rows = fillRows({ picture: { value: 'ftp://x.example/p.jpg', state: 'new' }, website: { value: 'javascript:1', state: 'new' }, wallets: [], npub: null }, PENDING);
  assert.deepEqual(rows.map((r) => r.id), ['npub']);
});

test('a Nostr key of a feed has a check box and starts not selected (ADR 0117 items 9 and 11)', () => {
  const rows = fillRows({ wallets: [], npub: { value: 'npub1z', state: 'new' } }, PENDING);
  assert.equal(rows[0].selectable, true);
  assert.equal(rows[0].selected, false);
  assert.deepEqual(rows[0].lines, []);
  const other = fillRows({ wallets: [], npub: { value: 'npub1z', state: { other_person: { id: 9, name: 'Ann' } } } }, PENDING);
  assert.equal(other[0].selectable, false, 'A Nostr key of a different person has no check box, as a wallet of a different person.');
  assert.deepEqual(other[0].lines, ['A Nostr key of Ann']);
});

test('the label of the Fill button for the number of fields (ADR 0117 item 13)', () => {
  assert.equal(fillLabel(1), 'Fill 1 Field');
  assert.equal(fillLabel(0), 'Fill 0 Fields');
  assert.equal(fillLabel(2), 'Fill 2 Fields');
});

test('a fill makes pending changes, and the save sends the added wallets and keys (ADR 0116, ADR 0117 item 14)', () => {
  const values = {
    picture: { value: 'https://x.example/p.jpg', state: 'new' },
    website: { value: 'https://duh.example', state: 'new' },
    wallets: [{ value: 'duh@x.example', name: null, recipient_type: 'lnaddress', split: '100', lookup: 'found', key: KEY('duh@x.example'), state: 'new' }],
    npub: { value: 'npub1z', state: 'new' },
  };
  const rows = fillRows(values, PENDING);
  const patch = fillPatch(rows, ['img', 'href', 'wallet:0', 'npub'], PENDING);
  assert.deepEqual(patch, {
    pictures: [{ value: 'https://x.example/p.jpg', source: null, profile: null }],
    websites: [{ value: 'https://duh.example', source: null, profile: null }],
    img: 'https://x.example/p.jpg', href: 'https://duh.example',
    wallets: [{ key: KEY('duh@x.example'), recipient_type: 'lnaddress' }], keys: ['npub1z'],
  });
  const values2 = { ...PENDING, ...patch };
  assert.deepEqual(pendingKeys(PENDING, values2), ['img', 'href', 'picture', 'website', 'wallet', 'npub']);
  assert.equal(pendingStatus(pendingKeys(PENDING, values2).length), '6 changes not saved');
  assert.deepEqual(saveBody(PENDING, values2), {
    fields: { name: 'Mary Kate', nickname: '', usual_role: 'Vocals', usual_group: '', img: 'https://x.example/p.jpg', href: 'https://duh.example' },
    pictures: [{ value: 'https://x.example/p.jpg', source: null, profile: null }],
    websites: [{ value: 'https://duh.example', source: null, profile: null }],
    wallets: [{ key: KEY('duh@x.example'), recipient_type: 'lnaddress' }],
    keys: ['npub1z'],
  });
  assert.equal(leaveText('Mary Kate', pendingKeys(PENDING, values2)),
    'Mary Kate has 6 changes that are not saved: the picture address, the information address, a picture, a website, a wallet and a Nostr key.');
  assert.deepEqual(fillPatch(rows, ['wallet:0'], values2), {}, 'A wallet that the page has already is not added twice.');
  assert.deepEqual(fillPatch(rows, [], PENDING), {});
});

test('a fill sends no request (ADR 0117 item 15)', () => {
  const real = globalThis.fetch;
  globalThis.fetch = () => { throw new Error('a fill must not send a request'); };
  try {
    fillPatch(fillRows({ picture: { value: 'https://x.example/p.jpg', state: 'new' }, wallets: [], npub: null }, PENDING), ['img'], PENDING);
  } finally {
    globalThis.fetch = real;
  }
});

test('the source line of a filled field names the kind of the row (ADR 0117 item 14)', () => {
  assert.equal(fillSource({ title: 'DuhLaurien', kind: { type: 'role', roles: ['artist'] } }), 'From Music Index: the artist feed DuhLaurien');
  assert.equal(fillSource({ title: 'Cloud Host', kind: { type: 'role', roles: ['hosting'] } }), 'From Music Index: the publisher feed Cloud Host');
  assert.equal(fillSource({ title: 'Duh Trio', kind: { type: 'inferred_artist' } }), 'From Music Index: the artist feed Duh Trio');
  assert.equal(fillSource({ title: null, kind: { type: 'no_role' } }), 'From Music Index: the feed Untitled feed');
  assert.equal(musicindexFeedUrl('a b'), 'https://musicindex.org/#feed=a%20b');
});


// The credit of a member (ADR 0118 items 2, 4, 6, 9 and 10, task 081b).
import {
  creditOffers, creditAddTitle, creditRemoveTitle, creditAddNote, creditPublicNote, creditRemoveNote, creditOperation,
  REMOVE_CREDIT_OPERATION, feedWord, memberSectionNote, memberRowLine, linkHint, linkChoices, linkRows,
  creditPosition, afterCredits,
} from '../ui/people.js';

const LABEL = { id: 3, medium: 'publisher', title: 'Band', connector_id: 'local', publisher_roles: ['artist'] };
const READ_ONLY = { id: 4, medium: 'publisher', title: 'Old Band', connector_id: null, publisher_roles: ['artist'] };
const OTHER = { id: 5, medium: 'publisher', title: 'Other Band', connector_id: 'local', publisher_roles: ['label'] };
const FEEDS = [LABEL, READ_ONLY, OTHER];

// The members of each feed: the person 7 with the membership, the credit, or both.
const members = (rows) => new Map(rows);
const PERSON = 7;

test('creditOffers gives an add for a new membership with no credit', () => {
  const m = members([['3', [{ person_id: PERSON, in_credits: false }]]]);
  assert.deepEqual(creditOffers([], ['3'], FEEDS, m, PERSON), [{ kind: 'add', feedId: '3' }]);
});

test('creditOffers gives a remove for a removed membership with a credit', () => {
  const m = members([['3', [{ person_id: PERSON, in_credits: true }]]]);
  assert.deepEqual(creditOffers(['3'], [], FEEDS, m, PERSON), [{ kind: 'remove', feedId: '3' }]);
});

test('creditOffers gives the remove first, then the add, when the feed changes', () => {
  const m = members([
    ['3', [{ person_id: PERSON, in_credits: true }]],
    ['5', [{ person_id: PERSON, in_credits: false }]],
  ]);
  assert.deepEqual(creditOffers(['3'], ['5'], FEEDS, m, PERSON), [
    { kind: 'remove', feedId: '3' },
    { kind: 'add', feedId: '5' },
  ]);
});

test('creditOffers gives no offer for a read-only feed', () => {
  const m = members([['4', [{ person_id: PERSON, in_credits: false }]]]);
  assert.deepEqual(creditOffers([], ['4'], FEEDS, m, PERSON), []);
});

test('creditOffers gives no add when the feed has the credit of the person', () => {
  const m = members([['3', [{ person_id: PERSON, in_credits: true }]]]);
  assert.deepEqual(creditOffers([], ['3'], FEEDS, m, PERSON), []);
});

test('creditOffers gives no offer when the membership does not change', () => {
  const m = members([['3', [{ person_id: PERSON, in_credits: true }]]]);
  assert.deepEqual(creditOffers(['3'], ['3'], FEEDS, m, PERSON), []);
  assert.deepEqual(creditOffers([], [], FEEDS, m, PERSON), []);
});

test('creditOffers ignores the rows of other persons', () => {
  const m = members([['3', [{ person_id: 99, in_credits: true }]]]);
  assert.deepEqual(creditOffers(['3'], [], FEEDS, m, PERSON), []);
});

test('the texts of the credit sheets and of the links (ADR 0132 items 2 and 10)', () => {
  assert.equal(linkHint(), 'Add the details of this person to your artist or label page. After Save, you can add a credit to each new feed. A read-only link shows the changes of a page on Music Index here. The links stay in Studio.');
  assert.equal(creditAddTitle('Sam', 'Band'), 'Add Sam to the Credits of Band?');
  assert.equal(creditRemoveTitle('Sam', 'Band'), 'Remove Sam from the Credits of Band?');
  assert.equal(creditAddNote('Sam', 'Band'), 'Sam is part of Band in Studio. The credits of the feed can also show it, so that apps and musicindex.org can find Sam.');
  assert.equal(creditPublicNote(false), 'The feed is public. The name, the picture and the information address go in it.');
  assert.equal(creditPublicNote(true), 'The feed is public. The name, the picture, the information address and the Nostr key go in it.');
  assert.equal(creditRemoveNote('Sam'), 'The feed then does not name Sam. Studio shows the review first.');
  assert.equal(memberSectionNote('artist'), 'The people that are part of this artist. A person that is not in the credits is only in Studio.');
});

test('ADR 0306 items 10, 11 and 13: a credit can use its Nostr picture', () => {
  const profile = { picture: 'https://relay.example/picture.jpg' };
  assert.deepEqual(nostrPictureProposal(null, profile), {
    line: 'From the Nostr profile:', picture: profile.picture, address: profile.picture,
  }, 'ADR 0306 items 11 and 13: propose the profile picture for an empty field. Fix nostrPictureProposal in crates/api/ui/people.js.');
  assert.equal(nostrPictureProposal(profile.picture, profile), null,
    'ADR 0306 item 13: do not propose a picture when the field has a value. Fix nostrPictureProposal in crates/api/ui/people.js.');
  assert.equal(nostrPictureProposal(null, { picture: null }), null,
    'ADR 0306 item 11: do not propose a missing profile picture. Fix nostrPictureProposal in crates/api/ui/people.js.');
  assert.equal(nostrPictureProposal(null, null), null,
    'ADR 0306 item 11: do not propose a picture when no profile exists. Fix nostrPictureProposal in crates/api/ui/people.js.');
  assert.equal(CREDIT_FIELD_LABELS.href, 'Website',
    'ADR 0306 item 10: label the credit href Website. Fix CREDIT_FIELD_LABELS in crates/api/ui/people.js.');
});

test('ADR 0306 item 10: the add-person credit field says Website', async () => {
  const source = shownSource('peoplepages.js');
  assert.match(source, /id="add-person-information" label="Website"/,
    'ADR 0306 item 10: label the add-person href Website. Fix the field in crates/api/ui/peoplepages.js.');
});

test('the operations of a credit and its removal', () => {
  assert.deepEqual(creditOperation('Fiddle', 'Performer'), { kind: 'credit_feed', role: 'Fiddle', group: 'Performer' });
  assert.deepEqual(REMOVE_CREDIT_OPERATION, { kind: 'remove', payee: false, credit: true });
});

test('feedWord and memberRowLine give the words of the members list', () => {
  assert.equal(feedWord({ ...LABEL, role_kind: { label: 'Artist', dot: 'artist' } }), 'artist');
  assert.equal(feedWord({ medium: 'publisher', publisher_roles: [] }), 'feed');
  assert.equal(memberRowLine({ usual_role: 'Fiddle', in_credits: true }), 'Fiddle · In the credits of this feed');
  assert.equal(memberRowLine({ usual_role: '', in_credits: false }), 'Only in Studio');
  assert.equal(memberRowLine({ usual_role: 'Vocals', in_credits: false }), 'Vocals · Only in Studio');
});

// ---- Task 084b: the entries of the check (ADR 0203) ----
import {
  releaseCode, checkSummary, placeText, differenceBlocks, openLabel, useValuesLabel,
} from '../ui/people.js';

test('the word of a release and the summary of an entry (ADR 0203 items 67 and 69)', () => {
  assert.equal(releaseCode({ medium: 'music', kind_shown: 'single' }), 'release',
    'ADR 0274 item 2: a sentence names a music feed "release". Fix releaseCode in crates/api/ui/people.js.');
  assert.equal(releaseCode({ medium: 'musicl' }), 'playlist');
  assert.equal(releaseCode({ medium: 'podcast' }), 'podcast');
  assert.equal(checkSummary({ findings: [{ kind: 'credit_role' }] }, { medium: 'podcast' }), 'Podcast · 1 credit differs');
  assert.equal(releaseCode({ medium: 'publisher', publisher_roles: ['artist'] }), 'artist');
  assert.equal(releaseCode({ medium: 'publisher', publisher_roles: ['label'] }), 'label');
  const album = { medium: 'music', kind_shown: 'album' };
  const two = { findings: [{ kind: 'credit_details' }, { kind: 'credit_key' }] };
  assert.equal(checkSummary(two, album), 'Album · 2 credits differ');
  assert.equal(checkSummary({ findings: [{ kind: 'credit_role' }] }, { medium: 'musicl' }), 'Playlist · 1 credit differs');
  assert.equal(checkSummary({ findings: [{ kind: 'not_default' }] }, { medium: 'publisher', publisher_roles: ['artist'] }), 'Artist page · 1 payment differs');
  assert.equal(checkSummary({ findings: [{ kind: 'credit_role' }, { kind: 'other_wallet' }] }, { medium: 'publisher', publisher_roles: ['label'] }),
    'Label page · 1 credit and 1 payment differ');
  assert.equal(openLabel({ medium: 'music', kind_shown: 'single' }), 'Open the Release',
    'ADR 0274 item 2: a button names a music feed "release". Fix releaseCode in crates/api/ui/people.js.');
  assert.equal(checkSummary(two, { medium: 'music', kind_shown: 'single' }), 'Single · 2 credits differ',
    'musicindex ADR 0080 R-WORD-1. Use kind_shown in checkSummary.');
  assert.equal(checkSummary(two, { medium: 'music' }), '2 credits differ',
    'musicindex ADR 0080 R-WORD-1. Hide the type when kind_shown is missing in checkSummary.');
  assert.equal(openLabel({ medium: 'publisher', publisher_roles: ['label'] }), 'Open the Label Page');
  assert.equal(useValuesLabel('DuhLaurien'), "Use DuhLaurien's Values");
});

test('the position of a credit: the channel, two items, five items (ADR 0203 item 68)', () => {
  assert.equal(placeText([{ kind: 'channel' }]), 'Channel');
  const item = (title) => ({ kind: 'item', guid: title, title });
  assert.equal(placeText([item('Neon Diner'), item('Night Bus')]), 'Neon Diner, Night Bus');
  assert.equal(placeText([item('A'), item('B'), item('C')]), 'A, B, C');
  assert.equal(placeText([item('A'), item('B'), item('C'), item('D'), item('E')]), 'A, B and 3 more');
  assert.equal(placeText([{ kind: 'item', guid: '', title: '' }]), 'Untitled item');
});

test('the blocks of a credit with a picture and an information address (ADR 0203 item 68)', () => {
  const entry = { findings: [{
    kind: 'credit_details', role: 'vocals', img: false, href: true, feed_img: '', feed_href: '', person_img: '',
    person_href: 'https://duhlaurien.example', places: [{ kind: 'item', guid: 'g3', title: 'Neon Diner' }],
  }] };
  const blocks = differenceBlocks(entry, 'DuhLaurien', { medium: 'music' });
  assert.deepEqual(blocks, [{
    place: 'Neon Diner',
    what: 'Credit · vocals · information address',
    lines: [
      { label: 'In the release', value: 'None', old: true },
      { label: 'DuhLaurien', value: 'https://duhlaurien.example', old: false },
    ],
  }]);
  const both = { findings: [{ ...entry.findings[0], img: true, feed_img: 'https://old.example/a.jpg', person_img: 'https://a.example/a.jpg' }] };
  const two = differenceBlocks(both, 'DuhLaurien', { medium: 'musicl' });
  assert.deepEqual(two.map((b) => b.what), ['Credit · vocals · picture', 'Credit · vocals · information address']);
  assert.equal(two[0].lines[0].label, 'In the playlist');
  assert.equal(two[0].lines[0].value, 'https://old.example/a.jpg');
});

test('the blocks of a credit key and a credit role, with None for a missing value (ADR 0203 item 68)', () => {
  const profiles = profilesOf({ name: 'City Radio' });
  const entry = { findings: [
    { kind: 'credit_key', role: 'host', group: 'person', npub: '', places: [{ kind: 'channel' }] },
    { kind: 'credit_role', places: [{ kind: 'channel' }] },
  ] };
  const [key, role] = differenceBlocks(entry, 'Ann', { medium: 'music' }, profiles, { keys: [{ npub: NPUB }], usual_role: '' });
  assert.deepEqual(key, {
    place: 'Channel',
    what: 'Credit · Host · Nostr key',
    lines: [
      { label: 'In the release', value: 'None', old: true },
      { label: 'Ann', value: 'City Radio', old: false },
    ],
  });
  assert.deepEqual(role.lines, [
    { label: 'In the release', value: 'None', old: true },
    { label: 'Ann', value: 'None', old: false },
  ]);
  assert.equal(role.what, 'Credit · No role');
});

test('the blocks of a payment: the address of the feed and the default address (ADR 0203 item 68)', () => {
  const key = KEY('mk@x.example');
  const blocks = differenceBlocks({ findings: [{ kind: 'other_wallet', key }] }, 'Ann', { medium: 'music' }, null, { default_address: null });
  assert.deepEqual(blocks, [{
    place: 'Payments',
    what: 'Payment · not a wallet of Ann',
    lines: [
      { label: 'In the release', value: 'LNURL address mk@x.example', old: true },
      { label: 'Ann', value: 'None', old: false },
    ],
  }]);
});

// ---- ADR 0132: a person can be part of many artists and labels ----

const LINK_FEEDS = [
  { id: 1, medium: 'publisher', title: 'Moss Choir', publisher_roles: ['artist'], role_kind: { label: 'Artist', dot: 'artist' }, connector_id: 1 },
  { id: 2, medium: 'publisher', title: 'Aurora Lane', publisher_roles: ['artist'], role_kind: { label: 'Artist', dot: 'artist' }, connector_id: 1 },
  { id: 3, medium: 'publisher', title: 'Cloud Host', publisher_roles: ['hosting'], connector_id: 1 },
  { id: 4, medium: 'publisher', title: 'Night Owl', publisher_roles: ['label', 'hosting'], role_kind: { label: 'Label · Publisher', dot: 'label' }, connector_id: 1 },
  { id: 5, medium: 'publisher', title: 'Untagged', publisher_roles: [], connector_id: 1 },
  { id: 6, medium: 'music', title: 'An Album', connector_id: 1 },
];

test('ADR 0132 item 6: the menu leaves out a link and a hosting feed, and keeps a feed with no role', () => {
  assert.deepEqual(linkChoices(LINK_FEEDS, ['1']), [['2', 'Aurora Lane · Artist'], ['4', 'Night Owl · Label'], ['5', 'Untagged']]);
  assert.equal(linkChoices(LINK_FEEDS).length, 4);
});

test('ADR 0132 items 3 and 4: the rows are A to Z, each with its condition', () => {
  const saved = { members: ['1', '2'] };
  const rows = linkRows({ members: ['1', '2', '4'] }, saved, LINK_FEEDS, [2]);
  assert.deepEqual(rows.map((r) => [r.id, r.title, r.line]), [
    ['2', 'Aurora Lane', 'Artist · In the credits of this feed'],
    ['1', 'Moss Choir', 'Artist · Only in Studio'],
    ['4', 'Night Owl', 'Label · Not saved yet'],
  ]);
  assert.equal(linkRows({ members: ['5'] }, { members: ['5'] }, LINK_FEEDS)[0].line, 'Only in Studio');
});

test('ADR 0132 item 8: each added and each removed link is one change, and Save sends the list', () => {
  const saved = savedValues({ ...MK, members: [1, 2] });
  assert.deepEqual(saved.members, ['1', '2']);
  const values = { ...saved, members: ['2', '4', '5'] };
  assert.deepEqual(pendingKeys(saved, values), ['member', 'member', 'member']);
  assert.equal(isPending(saved, values, 'members'), true);
  assert.deepEqual(saveBody(saved, values), { members: [2, 4, 5] });
  // The same links in a different sequence are no change.
  assert.deepEqual(pendingKeys(saved, { ...saved, members: ['2', '1'] }), []);
  assert.equal(saveBody(saved, { ...saved, members: ['2', '1'] }), null);
});

test('ADR 0132 item 11: one sheet for each feed, the removals first, each with its position', () => {
  const m = new Map([
    ['1', [{ person_id: 7, in_credits: true }]],
    ['2', [{ person_id: 7, in_credits: true }]],
    ['4', [{ person_id: 7, in_credits: false }]],
    ['5', [{ person_id: 7, in_credits: false }]],
  ]);
  assert.deepEqual(creditOffers(['1', '2'], ['4', '5'], LINK_FEEDS, m, 7), [
    { kind: 'remove', feedId: '1' }, { kind: 'remove', feedId: '2' },
    { kind: 'add', feedId: '4' }, { kind: 'add', feedId: '5' },
  ]);
  assert.deepEqual(creditOffers(['1'], ['1', '4'], LINK_FEEDS, m, 7), [{ kind: 'add', feedId: '4' }]);
  assert.equal(creditPosition(0, 1), '');
  assert.equal(creditPosition(0, 2), '1 of 2.');
  assert.equal(creditPosition(1, 2), '2 of 2.');
});

test('changeSetView routes a file move to File hosts and a page move to Releases', () => {
  assert.deepEqual(changeSetView({ id: 4, operation: { kind: 'move_releases' } }), { name: 'change-set', id: 4, area: 'hosts' });
  assert.deepEqual(changeSetView({ id: 6, operation: { kind: 'move_pages' } }), { name: 'change-set', id: 6, area: 'releases' },
    'ADR 0243 item 3: fix changeSetView in crates/api/ui/people.js.');
  assert.deepEqual(changeSetView({ id: 5, operation: { kind: 'rename' } }), { name: 'change-set', id: 5 });
  assert.deepEqual(changeSetView({ id: 7, operation: { kind: 'catalog' } }), { name: 'change-set', id: 7, area: 'releases' },
    'Finding 50: the Review of a Catalog change belongs to Overview, not to People. Fix changeSetView in crates/api/ui/people.js.');
});

test('a move pages change set has one or many page titles and returns to its target', () => {
  const one = { kind: 'move_pages', page_names: ['Artist A'], target_name: 'Host A', role: 'artist' };
  const many = { kind: 'move_pages', page_names: ['A', 'B', 'C'], target_name: 'Host A', role: 'artist' };
  assert.equal(changeTitle(one), 'Move Artist A to Host A', 'ADR 0243 item 3: fix changeTitle in crates/api/ui/people.js.');
  assert.equal(changeTitle({ kind: 'catalog' }), 'Changes in the Catalog', 'ADR 0254 item 34: fix changeTitle in crates/api/ui/people.js.');
  assert.equal(changeTitle(many), 'Move 3 artists to Host A', 'ADR 0243 item 3: fix changeTitle in crates/api/ui/people.js.');
  assert.equal(changeRow({ operation: one, feeds: [] }).title, 'Move Artist A to Host A',
    'ADR 0243 item 4: fix changeRow in crates/api/ui/people.js.');
  const page = { id: 40, title: 'Host A', medium: 'publisher' };
  // A feed that Studio did not read yet has no medium, and it is not a page.
  assert.deepEqual(afterDiscard({ operation: one }, [page, { id: 41, title: 'Host A', medium: null }]), { name: 'feed', id: 40 },
    'ADR 0243 item 3: fix afterDiscard in crates/api/ui/people.js.');
});

test('ADR 0132 item 12: the view after the last sheet', () => {
  assert.equal(afterCredits([]), null);
  assert.deepEqual(afterCredits([8]), { name: 'change-set', id: 8 });
  assert.deepEqual(afterCredits([8, 9]), { name: 'people' });
});

test('the UI uses "Member of" only on the person feed sheet', () => {
  const dir = new URL('../ui/', import.meta.url);
  for (const name of readdirSync(dir).filter((f) => f.endsWith('.js'))) {
    const source = shownSource(name);
    const sheet = name === 'people.js' ? source.match(/export function personFeedSheet[\s\S]*?(?=export function personFeedBody)/)?.[0] : null;
    assert.equal((sheet ? source.replace(sheet, '') : source).includes('Member of'), false,
      `ADR 0132 item 10: use "Part of" in ${name} outside the person feed sheet.`);
  }
});

test('nostrPickRows gives one row for each key and leaves out the key of the field', () => {
  const people = [{ id: 1, name: 'Mary Kate', keys: [{ npub: 'npub1a' }, { npub: 'npub1b' }] }, { id: 2, name: 'Jo', keys: [] }];
  assert.deepEqual(nostrPickRows(people, null).map((r) => [r.name, r.npub]), [['Mary Kate', 'npub1a'], ['Mary Kate', 'npub1b']]);
  assert.deepEqual(nostrPickRows(people, 'npub1a').map((r) => r.npub), ['npub1b']);
  assert.deepEqual(nostrPickRows(null, null), []);
});

test('Add names the person, and a key warning keeps Add Anyway (ADR 0272 items 1 and 3)', async () => {
  const { moreAddLabel } = await import('../ui/people.js');
  assert.equal(moreAddLabel({}, { name: 'Mary', nickname: 'Kate' }), 'Add to Kate');
  assert.equal(moreAddLabel({}, { name: 'Mary', nickname: '' }), 'Add to Mary');
  assert.equal(moreAddLabel({ warning: 'The profile name is not "Ann". Check this key.' }, { name: 'Mary' }), 'Add Anyway');
});

test('the credit row removes from the person with the normal button role (ADR 0272 items 2 and 3)', async () => {
  const { creditRemoveButton } = await import('../ui/people.js');
  assert.deepEqual(creditRemoveButton({ name: 'Mary', nickname: 'Kate' }), { label: 'Remove from Kate', className: 'button' });
  assert.deepEqual(creditRemoveButton({ name: 'Mary', nickname: '' }), { label: 'Remove from Mary', className: 'button' });
});

// These tests cover the key label and the selected start of its sheet.
test('a feed entry offers the key action only for credits without a key (ADR 0272 items 4 to 6)', async () => {
  const { whereEntries, whereLine, correctStart, writeKeyLabel } = await import('../ui/people.js');
  const feeds = [{ id: 7, title: 'Album', medium: 'music' }];
  const places = [{ feed_id: 7, places: [
    { kind: 'item', title: 'One', number: 1, no_key: 2, pays: false, percent: null, roles: credited('vocalist') },
    { kind: 'item', title: 'Two', number: 2, no_key: 0, pays: false, percent: null, roles: [] },
  ] }];
  const [entry] = whereEntries(places, feeds, true);
  assert.equal(whereLine(places[0].places[0], 'release').detail, 'Vocalist · no Nostr key');
  assert.equal(whereLine(places[0].places[1], 'release').detail, '');
  assert.equal(entry.lines[0].detail, 'Vocalist · no Nostr key');
  assert.equal(entry.lines[1].detail, '');
  assert.equal(entry.noKey, 2);
  assert.equal(entry.writeKey, writeKeyLabel(2));
  assert.equal(whereEntries(places, feeds, false)[0].writeKey, null);
  assert.equal(writeKeyLabel(1), 'Write the Key in 1 Credit…');
  assert.equal(writeKeyLabel(3), 'Write the Key in 3 Credits…');
  const person = { name: 'Mary', keys: [{ npub: 'npub1m' }], wallets: [] };
  assert.deepEqual(correctStart(person, true), {
    key: true, npub: 'npub1m', payment: false, picture: false, website: false, role: false, other_payees: false,
  });
  assert.equal(correctStart({ name: 'Mary', keys: [], wallets: [] }, true).key, false);
});

test('a feed row names each role of a credit on one line', async () => {
  const { sheetFeeds } = await import('../ui/people.js');
  const rows = (roles) => sheetFeeds([{ feed_id: 1, roles }], null)[0].lines;
  assert.deepEqual(rows(credited('composer', 'guitarist', '')), ['Credited as composer, guitarist']);
  assert.deepEqual(rows(credited('')), ['Credited']);
  assert.deepEqual(rows([]), []);
});

test('one row is the default address, with the parts of its key', async () => {
  const { isDefaultAddress, keyValue } = await import('../ui/people.js');
  const key = { address: '03a', custom_key: '696969', custom_value: '2' };
  assert.equal(isDefaultAddress(key, keyValue(key)), true);
  assert.equal(isDefaultAddress({ address: '03a' }, keyValue(key)), false);
  assert.equal(isDefaultAddress(key, ''), false);
});

test('the Credited as fold shows separate name and key rows', async () => {
  const { creditNameRows, keyRows, creditFoldSummary, creditFoldHint, creditNameEdit, hasItem, roleText } = await import('../ui/people.js');
  const npub = 'npub109pabcdefghijklmnopqrstuvwxyz5aaj';
  const person = {
    name: 'HeyCitizen', usual_role: 'Guitarist',
    credit_names: [{ id: 1, name: 'HeyCitizen', normal: 'heycitizen' }, { id: 2, name: 'H. Citizen', normal: 'h. citizen' }],
    credit_name_uses: [{ id: 1, feeds: 1, credits: 2, roles: credited('composer', 'guitarist') }, { id: 2, feeds: 0, credits: 0, roles: [] }],
    keys: [{ id: 9, npub }, { id: 10, npub: 'npub1other', evidence: 'user' }],
    key_uses: [{ id: 9, credits: 1 }, { id: 10, credits: 0 }], credits_with_no_key: 2,
  };
  const profiles = new Map([[npub, { npub, name: 'Sir HeyCitizen' }]]);
  const [first, second] = creditNameRows(person);
  assert.equal(first.title, 'HeyCitizen', 'ADR 0279 item 3: show the name as the row title.');
  assert.equal(first.keyId, undefined);
  assert.equal(first.npub, undefined);
  assert.equal(first.name, 'HeyCitizen', 'Finding 23: the initials of a name row come from the name, not from the title with the website. Give the row its name in creditNameRows.');
  assert.deepEqual(first.attributes.map((a) => [a.label, a.value]), [['Used in', '1 feed · 2 credits'], ['Roles', '[guitarist], composer']]);
  assert.deepEqual(second.attributes.map((a) => [a.label, a.value]), [['Used in', 'No feed yet']]);
  const [key, unnamedKey] = keyRows(person, profiles);
  assert.equal(key.title, 'Sir HeyCitizen');
  assert.deepEqual(key.attributes.map((a) => [a.label, a.value]), [['Used in', '1 credit'], ['Nostr', 'Sir HeyCitizen']]);
  assert.deepEqual(key.attributes[0].sub, ['2 credits with a name of this person have no key']);
  assert.equal(unnamedKey.title, 'Nostr key');
  assert.deepEqual(unnamedKey.attributes[0], { id: 'feeds', icon: 'disc', label: 'Used in', value: 'No credit yet', sub: ['2 credits with a name of this person have no key'] });
  assert.ok(!unnamedKey.attributes[1].sub.includes('Added by you'));
  assert.deepEqual(creditFoldSummary(person), { title: 'Credited as HeyCitizen', line: '2 names' });
  assert.match(creditFoldHint(person), /Brackets mark the usual role\./,
    'Finding 15: explain brackets when a credit row has the usual role. Fix creditFoldHint in crates/api/ui/people.js.');
  assert.doesNotMatch(creditFoldHint({ ...person, usual_role: 'Drummer' }), /Brackets mark the usual role/,
    'Finding 15: omit the bracket hint when no credit row has the usual role. Fix creditFoldHint in crates/api/ui/people.js.');
  assert.deepEqual(creditFoldSummary({ name: 'Ann', credit_names: [], keys: [{ id: 1, npub: 'a' }] }), { title: 'Credited as Ann', line: '' },
    'ADR 0281 item 15: the keys are in Profile, so the Credits fold counts only names. Fix creditFoldSummary in crates/api/ui/people.js.');
  assert.equal(creditFoldSummary({ name: 'Ann Lee', credit_names: [{ id: 1, name: 'A. Lee' }, { id: 2, name: 'ann lee' }] }).title, 'Credited as ann lee');
  assert.equal(creditFoldSummary({ name: 'Ann Lee', credit_names: [{ id: 1, name: 'A. Lee' }] }).title, 'Credited as A. Lee');
  assert.equal(creditFoldSummary({ name: 'Ann Lee', credit_names: [{ name: 'A. Lee' }, { name: 'ann  lee' }] }).title, 'Credited as ann  lee');
  assert.equal(roleText(credited('composer', 'guitarist'), '', ''), 'composer, guitarist');
  assert.equal(roleText(credited('composer'), 'Drummer', ''), 'composer');
  assert.deepEqual(creditNameEdit({ id: 1, name: 'HeyCitizen', npub }).start, { name: 'HeyCitizen', npub: null }, 'ADR 0279 item 3: the credit name form has no href.');
  assert.equal(hasItem({ credit_names: [{ name: 'HeyCitizen', normal: 'heycitizen' }], keys: [] }, 'credits', { name: 'HeyCitizen', normal: 'heycitizen', npub: '' }), true, 'ADR 0279 item 3: match credit names by the API normal form.');
  assert.equal(hasItem({ credit_names: [{ name: 'HeyCitizen', normal: 'heycitizen' }], keys: [{ npub }] }, 'credits', { name: 'HeyCitizen', normal: 'heycitizen', npub }), true);
});

test('the Credits fold removes a name, and Profile removes a key', async () => {
  const source = shownSource('peoplepages.js');
  const fold = source.slice(source.indexOf('creditNameRows(person)'), source.indexOf('support: () =>'));
  assert.ok(fold.includes('credit-names/${row.creditId}'));
  assert.ok(!fold.includes('keyRows(person, profiles)'));
  const profile = source.slice(source.indexOf("profile: () => html`"), source.indexOf('more: () =>'));
  assert.ok(profile.includes('keyRows(person, profiles)'));
  assert.ok(profile.includes("remove('keys', row.keyId)"));
});

test('a payee fills the form of Add a Wallet', async () => {
  const { walletValues, linkReady } = await import('../ui/people.js');
  assert.deepEqual(walletValues({ address: 'a@b.example', custom_key: null, custom_value: null, recipient_type: '' }),
    { recipient_type: 'lnaddress', address_lnaddress: 'a@b.example', address_node: '', custom_key: '', custom_value: '' });
  const node = walletValues({ address: '03a', custom_key: '696969', custom_value: '2', recipient_type: 'node' });
  assert.deepEqual(node, { recipient_type: 'node', address_lnaddress: '', address_node: '03a', custom_key: '696969', custom_value: '2' });
  assert.equal(linkReady('wallets', node), true);
});

test('the default address and its wallet are first', async () => {
  const { defaultFirst, keyValue } = await import('../ui/people.js');
  const member = (address) => ({ key: { address } });
  const groups = [{ id: 1, members: [member('a'), member('b')] }, { id: 2, members: [member('c'), member('d')] }];
  const order = (value) => defaultFirst(groups, value).map((g) => [g.id, g.members.map((m) => m.key.address)]);
  assert.deepEqual(order(keyValue({ address: 'd' })), [[2, ['d', 'c']], [1, ['a', 'b']]]);
  assert.deepEqual(order(''), [[1, ['a', 'b']], [2, ['c', 'd']]]);
});

test('a payee row stays selected while the form holds its values', async () => {
  const { walletSelected, walletValues } = await import('../ui/people.js');
  const body = { address: '03a', custom_key: '696969', custom_value: '2', recipient_type: 'node' };
  assert.equal(walletSelected(walletValues(body), body), true);
  assert.equal(walletSelected({ ...walletValues(body), custom_value: '3' }, body), false);
  assert.equal(walletSelected({ recipient_type: 'lnaddress', address_lnaddress: '' }, body), false);
});

test('the sheet Edit a Wallet starts with the address and names the other addresses', async () => {
  const { walletEdit, walletEditNote } = await import('../ui/people.js');
  const node = { key: { address: '03a', custom_key: '696969', custom_value: '2' }, member: { recipient_type: 'node' } };
  const ln = { key: { address: 'a@b.example', custom_key: null, custom_value: null }, member: { recipient_type: 'lnaddress' } };
  const edit = walletEdit({ id: 4, members: [node, ln] }, node);
  assert.equal(edit.walletId, 4);
  assert.deepEqual(edit.start, { recipient_type: 'node', address_lnaddress: '', address_node: '03a', custom_key: '696969', custom_value: '2' });
  assert.deepEqual(edit.others, ['a@b.example']);
  assert.match(walletEditNote(edit.others), /also holds a@b\.example\. A saved change replaces the wallet and removes that address/);
  assert.equal(walletEditNote([]), null);
});

test('a feed row names the tracks of a payment and of a credit', async () => {
  const { sheetFeeds } = await import('../ui/people.js');
  const track = (title) => ({ kind: 'item', guid: title, title });
  const [row] = sheetFeeds([{
    feed_id: 1,
    pays: [{ address: 'a@b.example' }],
    pay_places: [[{ kind: 'channel' }, track('One')]],
    roles: credited('composer', 'guitarist'),
    role_places: [track('One'), track('Two'), track('Three'), track('Four')],
  }], null);
  assert.match(row.lines[0], /^Pays .*a@b\.example · Channel, One$/);
  assert.equal(row.lines[1], 'Credited as composer, guitarist · One, Two and 2 more');
});

test('the rows sort by split and the sheet keeps the fields of a recipient', async () => {
  const { splitOrder, recipientFields, recipientFromFields } = await import('../ui/recipients.js');
  assert.deepEqual(splitOrder([{ split: '1' }, { split: '99' }, { split: '' }, { split: '99' }, { split: 'x' }]), [1, 3, 0, 2, 4]);
  assert.deepEqual(recipientFields({ recipient_type: 'node' }), { name: '', recipient_type: 'node', address_lnaddress: '', address_node: '', custom_key: '', custom_value: '' });
  assert.deepEqual(recipientFromFields({ name: ' ', recipient_type: 'lnaddress', address_lnaddress: ' a@b.example ', address_node: 'stale', custom_key: 'k', custom_value: 'v' }),
    { name: null, recipient_type: 'lnaddress', address: 'a@b.example', custom_key: null, custom_value: null });
  assert.deepEqual(recipientFromFields({ name: 'A', recipient_type: 'node', address_node: '03a', address_lnaddress: 'stale@example.com', custom_key: '696969', custom_value: '2' }),
    { name: 'A', recipient_type: 'node', address: '03a', custom_key: '696969', custom_value: '2' });
});

test('a long list of a sheet starts closed, and each sheet takes the values of a feed', async () => {
  const { foldStartsOpen, creditChoices, fundingChoices, recipientChoices } = await import('../ui/people.js');
  const WHY = 'ADR 0145';
  assert.equal(foldStartsOpen(5), true, WHY);
  assert.equal(foldStartsOpen(6), false, WHY);
  const feed = { title: 'Anna', image_url: 'https://i.example/a.jpg', website: 'https://a.example', npub: null, routes: [
    { name: 'Anna', recipient_type: 'lnaddress', address: 'a@b.example', custom_key: null, custom_value: null },
    { name: null, recipient_type: 'node', address: null },
  ] };
  assert.deepEqual(creditChoices(feed)[0].values, { name: 'Anna', img: 'https://i.example/a.jpg', href: 'https://a.example' }, WHY);
  assert.deepEqual(creditChoices({}), [], WHY);
  assert.deepEqual(creditChoices({ ...feed, title: 'One Song' }, { artist: 'The Wolf' })[0].values, { name: 'The Wolf', img: 'https://i.example/a.jpg' }, 'ADR 0145 item 5: a feed title is not a name');
  assert.deepEqual(fundingChoices(feed)[0].values, { url: 'https://a.example' }, WHY);
  assert.deepEqual(fundingChoices({ website: null }), [], WHY);
  const joined = creditChoices({ ...feed, credits: [{ name: 'ANNA ', role: 'vocalist' }] });
  assert.deepEqual(joined.map((row) => [row.values.name, row.values.role]), [['Anna', 'vocalist']], WHY);
  const withCredits = creditChoices({ ...feed, credits: [{ name: 'Anna', role: 'vocalist' }, { name: 'Bo', role: 'bassist', group: 'Music', npub: 'npub1bo' }, { name: 'Cy', role: null }] });
  assert.deepEqual(withCredits.map((c) => [c.title, c.line]), [['Anna', 'Vocalist'], ['Bo', 'Bassist'], ['Cy', 'No role']], 'ADR 0146 item 8');
  assert.equal(withCredits[0].values.role, 'vocalist', 'ADR 0146 item 8: the row keeps the role');
  assert.equal(withCredits[0].values.href, 'https://a.example', 'ADR 0146 item 8');
  assert.deepEqual(withCredits[1].values, { name: 'Bo', role: 'bassist', group: 'Music', npub: 'npub1bo' }, 'ADR 0146 item 8');
  const { nostrChoices } = await import('../ui/people.js');
  assert.deepEqual(nostrChoices(feed), [], WHY);
  assert.deepEqual(nostrChoices({ ...feed, npub: 'npub1a' })[0].values, { npub: 'npub1a', name: 'Anna', picture: 'https://i.example/a.jpg' }, WHY);
  const routes = recipientChoices(feed);
  assert.equal(routes.length, 1, WHY);
  assert.equal(routes[0].line, 'LNURL address a@b.example', WHY);
  assert.deepEqual(recipientChoices({ routes: [] }), [], WHY);
});

test('an open credit fills empty values and offers Replace or Add when values differ (ADR 0169)', async () => {
  const { creditFillRows, creditFillValue } = await import('../ui/people.js');
  const credit = { name: 'Own name', img: null, href: 'https://own.example', npub: 'npub1same', tags: ['kept'] };
  const page = { name: 'Page name', img: 'https://page.example/p.jpg', href: 'https://other.example', npub: 'npub1same', tags: ['new'] };
  const rows = creditFillRows(credit, page);
  assert.deepEqual(rows, [
    { id: 'name', value: 'Page name', action: 'replace' },
    { id: 'img', value: 'https://page.example/p.jpg', action: 'fill' },
    { id: 'href', value: 'https://other.example', action: 'replace' },
    { id: 'tags', value: ['new'], action: 'add' },
  ]);
  const filled = rows.filter((row) => row.action === 'fill').reduce((next, row) => ({ ...next, [row.id]: creditFillValue(next, row) }), credit);
  assert.equal(filled.name, credit.name, 'A value stays until the user selects Replace.');
  assert.equal(filled.img, page.img, 'An empty field takes the page value.');
  assert.equal(rows.some((row) => row.id === 'npub'), false, 'An agreeing value gives no choice.');
  assert.deepEqual(creditFillValue(credit, rows.find((row) => row.id === 'name')), page.name);
  assert.deepEqual(creditFillValue(credit, rows.find((row) => row.id === 'tags')), ['kept', 'new'], 'Add keeps the values already in the list.');
  assert.deepEqual(creditFillRows(credit, {}), [], 'Cancel leaves the credit unchanged.');
  assert.deepEqual(creditFillRows(credit, { wallets: ['a@x.example'], feed_guid: 'g-1' }), [], 'A key that is not a field of the credit gives no row.');
});

test('the line after a fill names the filled fields, and the next edit clears it (ADR 0182 item 20)', async () => {
  const { creditFillRows, creditFillValue, creditFillNote, creditFillNoteText } = await import('../ui/people.js');
  const credit = { name: 'Own name', img: null, href: '', npub: null };
  const fill = creditFillRows(credit, { name: 'Page name', img: 'https://page.example/p.jpg', npub: 'npub1page' }).filter((row) => row.action === 'fill');
  const after = fill.reduce((next, row) => ({ ...next, [row.id]: creditFillValue(next, row) }), credit);
  const note = creditFillNote(fill, after);
  assert.equal(creditFillNoteText(note, after), 'Filled from Music Index: Picture address, Nostr key',
    'ADR 0182 item 20: name each filled field after the fill. Fix creditFillNote in crates/api/ui/people.js.');
  assert.equal(creditFillNoteText(note, { ...after }), note.text,
    'ADR 0182 item 20: a copy with the same values keeps the line. Fix creditFillNoteText in crates/api/ui/people.js.');
  assert.equal(creditFillNoteText(note, { ...after, href: 'https://own.example' }), null,
    'ADR 0182 item 20: the next edit of the credit clears the line. Fix creditFillNoteText in crates/api/ui/people.js.');
  assert.equal(creditFillNote([], credit), null,
    'ADR 0182 item 20: a fill with no filled field gives no line. Fix creditFillNote in crates/api/ui/people.js.');
});

test('the button of the added items uses title case and the plural', async () => {
  const { addItemsLabel: itemsLabel } = await import('../ui/people.js');
  assert.equal(itemsLabel(1), 'Add 1 Item');
  assert.equal(itemsLabel(2), 'Add 2 Items');
});

test('a row of the copy sheet names a shared node and its account, and the footer has no zero', async () => {
  const { memberText, addRecipientsLabel, trackHeading } = await import('../ui/people.js');
  const WHY = 'ADR 0145 items 9, 12 and 13';
  assert.equal(memberText({ address: '03b6f6', recipient_type: 'node', provider: 'fountain.fm', custom_value: 'abc' }), 'fountain.fm node · account abc', WHY);
  assert.equal(memberText({ address: 'a'.repeat(66), recipient_type: 'node', provider: null, custom_value: '5' }), `Node address ${'a'.repeat(10)}…${'a'.repeat(8)} · account 5`, WHY);
  assert.equal(addRecipientsLabel(0), 'Add Recipients', WHY);
  assert.equal(addRecipientsLabel(1), 'Add 1 Recipient', WHY);
  assert.equal(addRecipientsLabel(2), 'Add 2 Recipients', WHY);
  assert.equal(trackHeading('Song', 'Song'), 'Recipients of this track', WHY);
  assert.equal(trackHeading('Song', 'Album'), 'Recipients of Song', WHY);
});

test('an edit sheet starts from the saved values', async () => {
  const { creditNameEdit, supportLinkEdit, LINK_FORMS } = await import('../ui/people.js');
  const WHY = 'ADR 0146 item 6';
  const credit = creditNameEdit({ id: 4, name: 'Ann', npub: '' });
  assert.equal(credit.linkId, 4, WHY);
  assert.deepEqual(credit.start, { name: 'Ann', npub: null }, 'ADR 0279 item 3: an edit starts with no href field.');
  assert.deepEqual(supportLinkEdit({ id: 5, label: 'Tip', url: 'https://x' }).start, { label: 'Tip', url: 'https://x' }, WHY);
  for (const form of Object.values(LINK_FORMS)) assert.ok(form.editTitle && form.editButton, WHY);
});

test('a Nostr result takes a missing name and picture from the person that holds the key', async () => {
  const { withPersonValues } = await import('../ui/people.js');
  const WHY = 'ADR 0146 item 5';
  const people = [{ name: 'Ann', img: 'https://i.example/a.jpg', keys: [{ npub: 'npub1a' }] }];
  assert.deepEqual(withPersonValues({ npub: 'npub1a', name: null, picture: null }, people), { npub: 'npub1a', name: 'Ann', picture: 'https://i.example/a.jpg' }, WHY);
  assert.deepEqual(withPersonValues({ npub: 'npub1a', name: 'Own', picture: 'https://own' }, people), { npub: 'npub1a', name: 'Own', picture: 'https://own' }, WHY);
  assert.deepEqual(withPersonValues({ npub: 'npub1b', name: null, picture: null }, people), { npub: 'npub1b', name: null, picture: null }, WHY);
  assert.deepEqual(withPersonValues({ npub: 'npub1b', name: null, picture: null }, null), { npub: 'npub1b', name: null, picture: null }, WHY);
});

test('lookupAddress marks only a start text as plain (ADR 0151 item 3)', () => {
  assert.equal(lookupAddress('/musicindex/search', 'In:Flux', true), '/musicindex/search?q=In%3AFlux&plain=true');
  assert.equal(lookupAddress('/musicindex/search', 'kind:single', false), '/musicindex/search?q=kind%3Asingle');
});

test('showFindEmpty needs a request that gave no rows (ADR 0151 item 9)', () => {
  const done = { query: 'Haleen', searchedFor: 'Haleen' };
  assert.equal(showFindEmpty({ rows: [], error: null, searched: true, ...done }), true);
  assert.equal(showFindEmpty({ rows: [], error: null, searched: false, ...done }), false);
  assert.equal(showFindEmpty({ rows: [{}], error: null, searched: true, ...done }), false);
  assert.equal(showFindEmpty({ rows: [], error: new Error('x'), searched: true, ...done }), false);
  assert.equal(showFindEmpty({ rows: null, error: null, searched: true, ...done }), false);
});

test('showFindEmpty waits for the search of the current text, with the list closed (ADR 0168 item 3)', () => {
  // The last search was for "Hal", and the search for "Hale" still runs.
  assert.equal(showFindEmpty({ rows: [], error: null, searched: true, query: 'Hale', searchedFor: 'Hal' }), false);
  // A finished search for the text of the field, with spaces at its ends.
  assert.equal(showFindEmpty({ rows: [], error: null, searched: true, query: ' Hale ', searchedFor: 'Hale' }), true);
  // The field list is open.
  assert.equal(showFindEmpty({ rows: [], error: null, searched: true, query: 'Hale', searchedFor: 'Hale', listOpen: true }), false);
});

// ADR 0203 items 60 and 61: the summary line and the lines of a feed of the
// section "Where this person is".
test('where this person is: the summary in words and one line for each place', () => {
  const places = [
    { kind: 'channel', pays: true, percent: 15, roles: credited('host') },
    { kind: 'item', guid: 'a', title: "It's Christmastime Again!", number: 1, pays: true, percent: 15, roles: [] },
    { kind: 'item', guid: 'b', title: 'Night Song', number: 2, pays: true, percent: 10, roles: credited('vocalist') },
    { kind: 'item', guid: 'c', title: 'Low Tide', number: 3, pays: false, percent: null, roles: credited('vocalist') },
  ];
  assert.equal(whereSummary(places, 'release'), 'Paid on the release and 2 tracks · Credited as Host and Vocalist on the release and 2 tracks');
  assert.equal(whereSummary([places[3]], 'release'), 'Credited as Vocalist on 1 track');
  assert.deepEqual(whereLine(places[0], 'release'), { label: 'Release', detail: '15.0\u00a0% split · Host' });
  assert.deepEqual(whereLine(places[1], 'release'), { label: "1 It's Christmastime Again!", detail: '15.0\u00a0% split' });
  assert.deepEqual(whereLine(places[3], 'release'), { label: '3 Low Tide', detail: 'Vocalist' });
  assert.deepEqual(whereLine({ kind: 'item', title: '', pays: true, percent: null, roles: [] }, 'release'), { label: 'Untitled track', detail: 'Paid' });
  const feeds = [{ id: 7, title: 'The Heycitizen Experience', medium: 'music' }];
  const [entry] = whereEntries([{ feed_id: 7, places }], feeds);
  assert.equal(entry.title, 'The Heycitizen Experience');
  assert.equal(entry.lines.length, 4);
  assert.equal(whereEntries([{ feed_id: 9, places: [] }], feeds)[0].title, 'Feed 9');
});

// ADR 0203 item 54: a credit row names its release, then each role with its tracks.
test('a credit of More from your feeds names the release and each role with its tracks', () => {
  const item = {
    kind: 'credit', name: 'MaryKateUltra', href: '', npub: '', roles: credited('host', 'vocalist'), feeds: [7], cause: 'same_name',
    feed_places: [{ feed_id: 7, roles: [
      { role: 'host', places: [{ kind: 'channel' }] },
      { role: 'vocalist', places: [{ kind: 'item', title: 'Night Song', number: 3 }, { kind: 'item', title: 'Low Tide', number: 5 }] },
    ] }],
  };
  const feeds = [{ id: 7, title: 'The Heycitizen Experience', medium: 'music' }];
  const [row] = moreRows([item], new Map([[7, 'The Heycitizen Experience']]), null, 'Mary', feeds);
  assert.equal(row.title, 'The Heycitizen Experience');
  assert.deepEqual(row.lines, ['Host · the release', 'Vocalist · track 3 "Night Song", track 5 "Low Tide"', 'Credited as "MaryKateUltra"', causeText('same_name')]);
  const two = moreRows([{ ...item, feeds: [7, 8], feed_places: [...item.feed_places, { feed_id: 8, roles: [{ role: 'host', places: [{ kind: 'channel' }] }] }] }],
    new Map([[7, 'One'], [8, 'Two']]), null, 'Mary', feeds)[0];
  assert.equal(two.title, '2 releases');
  assert.ok(two.lines.includes('Two: Host · the release'));
});

// ADR 0203 item 37: the fold of hidden suggestions is last, and only when one
// is hidden.
test('the hidden suggestions come at the end of the People page', () => {
  const base = { people: [{ id: 1 }], suggestions: [], changes: [], payees: [] };
  assert.equal(peopleSections(base).includes('hidden'), false);
  assert.equal(peopleSections({ ...base, hidden: [{ identity: 'name:ann' }] }).at(-1), 'hidden');
});

// ADR 0203 item 21: the button names what it does.
test('the suggestion sheet has "Hide This Suggestion" and no "Not This Person"', () => {
  const source = shownSource('peoplepages.js');
  const form = source.match(/function CheckSuggestionForm[\s\S]*?(?=\nfunction )/)?.[0];
  assert.ok(form?.includes('Hide This Suggestion'));
  assert.equal(form.includes('Not This Person'), false, 'ADR 0203 item 21: rename the button in CheckSuggestionForm.');

});

// ADR 0203 item 43: a credit row of the suggestion sheets has the form of
// ADR 0203 item 54.
test('a credit row of a suggestion sheet names its release, then each role with its tracks', () => {
  const item = {
    name: 'Ann Bell', roles: credited('producer', 'vocalist'), feeds: [7], same_name: true,
    feed_places: [{ feed_id: 7, roles: [
      { role: 'producer', places: [{ kind: 'channel' }] },
      { role: 'vocalist', places: [{ kind: 'item', title: 'Track 2', number: 2 }] },
    ] }],
  };
  const feeds = [{ id: 7, title: 'Test Album', medium: 'music' }];
  const row = creditItemRow(item, new Map([[7, 'Test Album']]), feeds);
  assert.equal(row.title, 'Test Album');
  assert.deepEqual(row.lines, ['Producer · the release', 'Vocalist · track 2 "Track 2"']);
  const other = creditItemRow({ ...item, name: 'A. Bell', same_name: false }, new Map([[7, 'Test Album']]), feeds);
  assert.equal(other.lines.at(-1), 'Credited as "A. Bell"');
});

import { pickLink, pageSuggestions, readOnlyLink, pageMissing } from '../ui/people.js';

test('person picture and website lists track pending values and defaults (ADR 0196 items 7 and 12)', () => {
  const person = { ...MK, img: 'https://img.example/default.png', href: 'https://site.example',
    pictures: [{ value: 'https://img.example/default.png', source: null, profile: null }, { value: 'https://img.example/other.png', source: { title: 'Feed', host: 'feed.example' }, profile: null }],
    websites: [{ value: 'https://site.example', source: null, profile: null }] };
  const saved = savedValues(person);
  const removedOnlyWebsite = removePersonValue(saved, 'website', 'https://site.example');
  assert.deepEqual(pendingKeys(saved, removedOnlyWebsite), ['website'],
    'Finding 74 and ADR 0280 item 13: one remove counts once. Count the default with its list change in crates/api/ui/people.js.');
  assert.equal(pendingStatus(pendingKeys(saved, removedOnlyWebsite).length), '1 change not saved',
    'Finding 74: one website remove says one change not saved. Count the action once in crates/api/ui/people.js.');
  assert.deepEqual(saveBody(saved, removedOnlyWebsite), { fields: { name: saved.name, nickname: saved.nickname, usual_role: saved.usual_role, usual_group: saved.usual_group, img: saved.img, href: '' }, websites: [] },
    'Finding 74: save both values changed by a remove. Keep the field and list in saveBody in crates/api/ui/people.js.');
  assert.equal(isPending(saved, removedOnlyWebsite, 'websites'), true,
    'ADR 0280 item 13: a group with no entry left after a remove shows the mark. Give the heading isPending of its list in crates/api/ui/peoplepages.js.');
  const twoWebsites = { ...saved, websites: [...saved.websites, { value: 'https://other.example', source: null, profile: null }] };
  const removedDefaultWebsite = removePersonValue(twoWebsites, 'website', 'https://site.example');
  assert.deepEqual(pendingKeys(twoWebsites, removedDefaultWebsite), ['website'],
    'Finding 74: removing a default with another website counts once. Count the action once in crates/api/ui/people.js.');
  assert.deepEqual(pendingKeys(saved, { ...saved, href: 'https://other.example' }), ['href'],
    'Finding 74: Make Default without a remove counts once. Keep the default field as one change in crates/api/ui/people.js.');
  assert.deepEqual(saved.pictures, person.pictures);
  assert.deepEqual(saved.websites, person.websites);
  const added = addPersonValue(saved, 'picture', ' https://img.example/new.png ', null);
  assert.deepEqual(added.pictures.at(-1), { value: 'https://img.example/new.png', source: null, profile: null });
  const fromProfile = addPersonValue(saved, 'website', 'https://profile.example', null, 'npub1ann');
  assert.equal(fromProfile.websites.at(-1).profile, 'npub1ann');
  assert.equal(saveBody(saved, fromProfile).websites.at(-1).profile, 'npub1ann');
  assert.equal(added.img, saved.img, 'ADR 0196 item 6: adding a picture keeps a nonempty default. Fix addPersonValue in crates/api/ui/people.js.');
  assert.equal(addPersonValue(added, 'picture', 'https://img.example/new.png'), added, 'ADR 0196 item 6: a duplicate value is ignored. Fix addPersonValue in crates/api/ui/people.js.');
  assert.deepEqual(pendingKeys(saved, added), ['picture'], 'ADR 0196 item 7: one added value gives one pending picture key. Fix pendingKeys in crates/api/ui/people.js.');
  assert.deepEqual(pendingKeys(added, removePersonValue(added, 'picture', 'https://img.example/new.png')), ['picture'],
    'ADR 0196 item 7: one removed value gives one pending picture key. Fix pendingKeys in crates/api/ui/people.js.');
  assert.equal(pendingKeys(saved, { ...saved, pictures: [...saved.pictures].reverse() }).length, 0,
    'ADR 0196 item 7: a different list order gives no pending key. Fix pendingKeys in crates/api/ui/people.js.');
  const defaultChange = { ...saved, img: saved.pictures[1].value };
  assert.deepEqual(pendingKeys(saved, defaultChange), ['img'], 'ADR 0196 item 7: Make Default changes only the default key. Fix pendingKeys in crates/api/ui/people.js.');
  const removed = removePersonValue(saved, 'picture', saved.img);
  assert.equal(removed.img, 'https://img.example/other.png', 'ADR 0196 item 12: removing the default selects the first remaining value. Fix removePersonValue in crates/api/ui/people.js.');
  assert.deepEqual(saveBody(saved, added).pictures, added.pictures,
    'ADR 0196 item 7: Save sends each picture with its source. Fix saveBody in crates/api/ui/people.js.');
  const first = addPersonValue({ ...saved, img: '', pictures: [] }, 'picture', 'https://img.example/first.png');
  assert.equal(first.img, 'https://img.example/first.png', 'ADR 0196 item 6: the first picture becomes the default. Fix addPersonValue in crates/api/ui/people.js.');
});

test('a person value shows its source (ADR 0196 item 9)', () => {
  assert.equal(personValueLine({ title: 'Page', host: 'index.example' }), 'From "Page" on index.example');
  assert.equal(personValueLine({ title: 'Page', host: '' }), 'From "Page"');
  assert.equal(personValueLine({ title: '', host: 'index.example' }), 'From "Untitled feed" on index.example');
  assert.equal(personValueLine(null), 'Added in Studio');
  const profiles = new Map([['npub1ann', { npub: 'npub1ann', name: 'Ann Bell' }]]);
  assert.equal(personValueLine(null, 'npub1ann', profiles), 'From the Nostr profile of Ann Bell');
  assert.equal(personValueLine(null, 'npub1unknown', profiles), `From the Nostr profile of ${shortKey('npub1unknown')}`);
});

test('editing a person value keeps its place and default and clears its source (ADR 0281 item 21)', () => {
  const values = { img: 'https://a.example', pictures: [
    { value: 'https://a.example', source: { title: 'Feed' }, profile: 'npub1a' },
    { value: 'https://b.example', source: null, profile: null },
  ] };
  const changed = editPersonValue(values, 'picture', 'https://a.example', ' https://c.example ');
  assert.equal(changed.error, null);
  assert.deepEqual(changed.values.pictures, [
    { value: 'https://c.example', source: null, profile: null },
    { value: 'https://b.example', source: null, profile: null },
  ]);
  assert.equal(changed.values.img, 'https://c.example');
  assert.equal(personValueLine(changed.values.pictures[0].source, changed.values.pictures[0].profile), 'Added in Studio');
  assert.equal(editPersonValue(values, 'picture', 'https://a.example', 'https://a.example').values, values);
  const duplicate = editPersonValue(values, 'picture', 'https://a.example', ' https://b.example ');
  assert.equal(duplicate.values, values);
  assert.equal(duplicate.error, 'This address is already in the list.');
});

const PAGE = { feed_guid: 'g-ann', title: 'Ann Bell Music' };
const PAGE_FEEDS = [{ id: 3, title: 'Our Label', podcast_guid: 'AAAA-1111', publisher_roles: ['label'] }];

test('a read-only page is a pending change, and Save sends the list (ADR 0159 items 3 and 6)', () => {
  const saved = savedValues({ ...MK, pages: [PAGE] });
  assert.deepEqual(saved.pages, [PAGE]);
  assert.equal(saveBody(saved, saved), null);
  const added = { ...saved, pages: [PAGE, { feed_guid: 'g-2', title: 'Zed' }] };
  assert.deepEqual(pendingKeys(saved, added), ['page']);
  assert.deepEqual(saveBody(saved, added), { pages: added.pages });
  assert.deepEqual(saveBody(saved, { ...saved, pages: [] }), { pages: [] });
  assert.match(leaveText('Ann', ['page']), /the artists and labels/);
});

test('a result of the collection is a link, and each other result is a read-only page (ADR 0159 item 5)', () => {
  const values = savedValues(MK);
  assert.equal(pickLink({ feed_guid: 'aaaa-1111', title: 'Our Label' }, PAGE_FEEDS, values), null, 'MK already links feed 3.');
  const own = savedValues({ ...MK, members: [] });
  assert.deepEqual(pickLink({ feed_guid: 'aaaa-1111' }, PAGE_FEEDS, own), { members: ['3'] });
  assert.equal(pickLink({ feed_guid: 'AAAA-1111' }, PAGE_FEEDS, { ...own, members: ['3'] }), null, 'A linked feed gives no change.');
  assert.deepEqual(pickLink({ feed_guid: 'g-ann', title: 'Ann Bell Music' }, PAGE_FEEDS, own), { pages: [PAGE] });
  assert.equal(pickLink({ feed_guid: 'G-ANN' }, PAGE_FEEDS, { ...own, pages: [PAGE] }), null);
});

test('a read-only row says "Read only", and a page that Music Index does not know has a note (ADR 0159 items 5 and 10)', () => {
  const saved = savedValues({ ...MK, members: [], pages: [PAGE] });
  const values = { ...saved, pages: [...saved.pages, { feed_guid: 'g-2', title: 'Zed' }] };
  const rows = linkRows(values, saved, PAGE_FEEDS, [], [{ feed_guid: 'g-ann', missing: true }]);
  assert.deepEqual(rows.map((r) => [r.title, r.line]), [
    ['Ann Bell Music', `${readOnlyLink()} · ${pageMissing()}`],
    ['Zed', `${readOnlyLink()} · Not saved yet`],
  ]);
  assert.equal(rows[0].page, 'g-ann');
});

test('linked page rows show the host on a separate line', () => {
  const saved = savedValues({ ...MK, members: [], pages: [PAGE] });
  const values = { ...saved, pages: [...saved.pages, { feed_guid: 'g-2', title: 'Zed' }, { feed_guid: 'g-3', title: 'Null host' }] };
  const rows = linkRows(values, saved, PAGE_FEEDS, [], [
    { feed_guid: 'g-ann', host: 'wavlake.com' }, { feed_guid: 'g-3', host: null },
  ]);
  const byPage = new Map(rows.map((row) => [row.page, row.hostLine]));
  assert.equal(byPage.get('g-ann'), 'On wavlake.com',
    'ADR 0199 items 1 and 2: show the matching suggestion host. Fix linkRows in crates/api/ui/people.js.');
  assert.equal(byPage.get('g-2'), 'Host not known',
    'ADR 0199 item 3: show the fallback without a suggestion. Fix linkRows in crates/api/ui/people.js.');
  assert.equal(byPage.get('g-3'), 'Host not known',
    'ADR 0199 item 3: show the fallback when the host is null. Fix linkRows in crates/api/ui/people.js.');
});

test('a page that differs gives suggestions, and a page that agrees gives none (ADR 0159 items 8 and 9)', () => {
  const values = savedValues({ ...MK, pages: [PAGE] });
  const differs = [{ ...PAGE, host: 'index.example', missing: false, picture: 'https://img.example/a.png', website: 'https://ann.example', npub: 'npub1ann',
    wallets: [{ key: { address: 'ann@x.example', custom_key: null, custom_value: null }, recipient_type: 'lnaddress', name: 'Ann' }],
    other_recipients: [
      { key: { address: 'other@x.example' }, recipient_type: 'lnaddress', name: 'Other' },
      { key: { address: 'anonymous@x.example' }, recipient_type: 'node', name: null },
    ] }];
  const out = pageSuggestions(differs, values);
  assert.deepEqual(out.img.map((r) => [r.value, r.line]), [['https://img.example/a.png', 'New picture from "Ann Bell Music" on index.example']]);
  assert.deepEqual(out.href.map((r) => r.line), ['New website from "Ann Bell Music" on index.example']);
  assert.deepEqual(out.keys.map((r) => r.value), ['npub1ann']);
  assert.deepEqual(out.wallets.map((r) => [r.value, r.recipient_type, r.recipient_name, r.line]), [['ann@x.example', 'lnaddress', 'Ann', 'New wallet on "Ann Bell Music"']]);
  assert.deepEqual(out.otherRecipients.map((fold) => [fold.title, fold.rows.map((row) => [row.value, row.recipient_name, row.line])]), [[
    '2 other recipients on Ann Bell Music',
    [['other@x.example', 'Other', 'Other recipient on "Ann Bell Music"'], ['anonymous@x.example', null, 'Other recipient on "Ann Bell Music"']],
  ]]);
  const one = [{ ...differs[0], other_recipients: differs[0].other_recipients.slice(0, 1) }];
  assert.deepEqual(pageSuggestions(one, values).otherRecipients.map((fold) => fold.title), ['1 other recipient on Ann Bell Music']);
  // Add makes a pending value, and the row goes.
  const used = { ...values, pictures: [{ value: 'https://img.example/a.png', source: null }], websites: [{ value: 'https://ann.example', source: null }], keys: ['npub1ann'],
    wallets: [
      { key: { address: 'Ann@x.example' }, recipient_type: 'lnaddress' },
      { key: { address: 'other@x.example' }, recipient_type: 'lnaddress' },
      { key: { address: 'anonymous@x.example' }, recipient_type: 'node' },
    ] };
  assert.deepEqual(pageSuggestions(differs, used), { img: [], href: [], keys: [], wallets: [], otherRecipients: [] });
  const agrees = [{ ...PAGE, missing: false, picture: null, website: null, npub: null, wallets: [] }];
  assert.deepEqual(pageSuggestions(agrees, values), { img: [], href: [], keys: [], wallets: [], otherRecipients: [] });
  assert.deepEqual(pageSuggestions([{ ...differs[0], missing: true }], values).img, [], 'A missing page gives no suggestion.');
  assert.deepEqual(pageSuggestions(differs, { ...values, pages: [] }).img, [], 'A removed page gives no suggestion.');
});

test('page suggestions give Add and a source line for a picture and website (ADR 0196 item 13)', () => {
  const values = { img: '', href: '', keys: [], wallets: [], pages: [PAGE] };
  const page = { ...PAGE, host: 'index.example', missing: false, picture: 'https://img.example/a.png', website: 'https://ann.example', npub: 'npub1ann',
    wallets: [{ key: { address: 'ann@x.example' }, recipient_type: 'lnaddress' }],
    other_recipients: [{ key: { address: 'other@x.example' }, recipient_type: 'node' }] };
  const rows = pageSuggestions([page], values);
  assert.equal(rows.img[0].line, 'New picture from "Ann Bell Music" on index.example');
  assert.equal(rows.href[0].line, 'New website from "Ann Bell Music" on index.example');
  assert.deepEqual(rows.img[0].source, { feed_guid: 'g-ann', title: 'Ann Bell Music', host: 'index.example' });
  assert.deepEqual(pageSuggestions([{ ...page, picture: 'https://img.example/a.png' }], {
    ...values, img: 'https://img.example/default.png', pictures: [],
  }).img.map((row) => row.value), ['https://img.example/a.png'],
  'ADR 0196 item 8: a page value that differs from the default but is absent from the list stays a suggestion. Fix pageSuggestions in crates/api/ui/people.js.');
  const all = [...rows.img, ...rows.href, ...rows.keys, ...rows.wallets, ...rows.otherRecipients.flatMap((fold) => fold.rows)];
  assert.deepEqual(all.map((row) => [row.button, row.ariaLabel]), [
    ['Add', 'Add https://img.example/a.png'], ['Add', 'Add https://ann.example'], ['Add', 'Add npub1ann'],
    ['Add', 'Add ann@x.example'], ['Add', 'Add other@x.example'],
  ], 'ADR 0196 item 13: Add for picture and website values, and name each button for its value. Fix pageSuggestions in crates/api/ui/people.js.');
});

test('the picture and website groups replace the scalar fields (ADR 0196 items 9 to 11)', () => {
  const source = shownSource('peoplepages.js');
  assert.equal(source.includes('id="person-img"'), false, 'ADR 0196 item 9: remove the old picture field. Fix PersonFields in crates/api/ui/peoplepages.js.');
  assert.equal(source.includes('id="person-href"'), false, 'ADR 0196 item 9: remove the old website field. Fix PersonFields in crates/api/ui/peoplepages.js.');
  const remove = source.indexOf('class="button destructive" type="button" aria-label="Remove ${item.value}"');
  const makeDefault = source.indexOf('class="button action" type="button" aria-label="Make Default: ${item.value}"');
  const edit = source.indexOf('class="button action" type="button" aria-label="Edit ${item.value}"');
  assert.ok(remove >= 0 && edit > remove && makeDefault > edit, 'ADR 0281 item 20: value rows show Remove, Edit, then Make Default. Fix the value rows in crates/api/ui/peoplepages.js.');
});

import { addAllPageSuggestions, hasPageSuggestions, hasLinkedPages, linkedPageChanges, linkedPageSelection, linkedPageChangeLines, linkedPageBody } from '../ui/people.js';

test('linked page updates add matching wallets and review each changed value', () => {
  const values = { img: '', href: '', keys: [], wallets: [], pages: [PAGE] };
  const pages = [{ ...PAGE, missing: false, picture: 'https://img.example/a.png', website: 'https://ann.example', npub: 'npub1ann',
    wallets: [{ key: { address: 'ann@x.example' }, recipient_type: 'lnaddress' }],
    other_recipients: [{ key: { address: 'other@x.example' }, recipient_type: 'lnaddress' }] }];
  assert.deepEqual(addAllPageSuggestions(pages, values), { ...values,
    img: 'https://img.example/a.png', href: 'https://ann.example',
    pictures: [{ value: 'https://img.example/a.png', source: { feed_guid: 'g-ann', title: 'Ann Bell Music', host: null }, profile: null }],
    websites: [{ value: 'https://ann.example', source: { feed_guid: 'g-ann', title: 'Ann Bell Music', host: null }, profile: null }],
    keys: ['npub1ann'], wallets: [{ key: { address: 'ann@x.example' }, recipient_type: 'lnaddress' }] });
  const twoPages = [
    { ...PAGE, missing: false, picture: 'https://img.example/a.png', website: null, wallets: [], other_recipients: [] },
    { feed_guid: 'g-other', title: 'Other Page', missing: false, picture: 'https://img.example/b.png', website: null, wallets: [], other_recipients: [] },
  ];
  const many = addAllPageSuggestions(twoPages, { ...values, pages: [PAGE, { feed_guid: 'g-other', title: 'Other Page' }] });
  assert.deepEqual(many.pictures.map((item) => item.value), ['https://img.example/a.png', 'https://img.example/b.png'],
    'ADR 0196 item 6: Add All Suggestions adds each picture. Fix addAllPageSuggestions in crates/api/ui/people.js.');
  assert.equal(many.img, 'https://img.example/a.png', 'ADR 0196 item 6: adding another picture keeps the first default. Fix addAllPageSuggestions in crates/api/ui/people.js.');
  const batch = linkedPageChanges([{ person_id: 1, name: 'Ann', pictures: [], websites: [], keys: [], wallets: [] },
    { person_id: 2, name: 'Cy', pictures: [{ value: 'https://img.example/c.png', source: { title: 'Cy Music', host: 'index.example' } }], websites: [], keys: ['npub1cy'], wallets: [{ key: { address: 'cy@x.example' } }] }]);
  assert.equal(batch.length, 1);
  assert.deepEqual(linkedPageChangeLines(batch[0]), [
    { kind: 'picture', label: 'Picture', value: 'https://img.example/c.png', source: 'From "Cy Music" on index.example' },
    { kind: 'key', label: 'Nostr key', value: 'npub1cy' },
    { kind: 'wallet', label: 'Wallet', value: 'cy@x.example' },
  ], 'ADR 0182 item 19: show each added value. Fix linkedPageChangeLines in crates/api/ui/people.js.');
  const selection = linkedPageSelection(batch);
  assert.deepEqual(selection, ['2:picture:https://img.example/c.png', '2:key:npub1cy', '2:wallet:cy@x.example'], 'Each value starts selected.');
  assert.deepEqual(linkedPageBody(batch, [selection[0], selection[2]]), { people: [{ ...batch[0], pictures: batch[0].pictures, websites: [], keys: [] }] },
    'ADR 0194 item 4: Update sends only the selected values. Fix linkedPageBody in crates/api/ui/people.js.');
  assert.deepEqual(linkedPageBody(batch, []), { people: [] }, 'ADR 0194 item 4: a person with no selected value does not change. Fix linkedPageBody in crates/api/ui/people.js.');
  assert.equal(hasLinkedPages([{ pages: [] }, { pages: [PAGE] }]), true);
  assert.equal(hasLinkedPages([{ pages: [] }]), false);
});

test('"Add All Suggestions" shows only with a suggestion, and the other recipients do not count (ADR 0170 items 1 and 2)', () => {
  const values = { img: '', href: '', keys: [], wallets: [], pages: [PAGE] };
  const only = [{ ...PAGE, missing: false, picture: null, website: null, npub: null, wallets: [],
    other_recipients: [{ key: { address: 'other@x.example' }, recipient_type: 'lnaddress', name: 'Other' }] }];
  assert.equal(hasPageSuggestions(pageSuggestions(only, values)), false);
  assert.equal(hasPageSuggestions(pageSuggestions([{ ...only[0], website: 'https://ann.example' }], values)), true);
  assert.deepEqual(addAllPageSuggestions(only, values).wallets, []);
});

import { linkFillLabel, linkRow, linkReadOnlyLine, linkOwnLine } from '../ui/people.js';

test('the primary button of the sheet "From Music Index" says what it does (ADR 0163 item 9)', () => {
  assert.equal(linkFillLabel(true, 2), 'Link and Fill 2 Fields');
  assert.equal(linkFillLabel(true, 0), 'Link');
  assert.equal(linkFillLabel(false, 1), 'Fill 1 Field');
  assert.equal(linkFillLabel(false, 0), null);
});

import { linkFillButton, splitFillRows } from '../ui/people.js';
import { shownSource } from './shown.mjs';

test('the wallet rows split into the rows that match and the fold (ADR 0117 item 15)', () => {
  const rows = [
    { id: 'wallet:0', matches: true },
    { id: 'wallet:1', matches: false },
    { id: 'npub' },
  ];
  assert.deepEqual(splitFillRows(rows, 'Ann Bell Music'), {
    main: [rows[0]], other: [rows[1]], tail: [rows[2]], title: '1 other recipient on Ann Bell Music',
  });
});

test('a wallet that does not match the person goes to the fold (ADR 0117 item 15)', () => {
  const wallet = (name, matches) => ({ value: `${name}@getalby.com`, name, recipient_type: 'lnaddress', key: { address: `${name}@getalby.com` }, state: 'new', matches });
  const rows = fillRows({ wallets: [wallet('ann', true), wallet('podcastindex', false)] }, { img: '', href: '', wallets: [], keys: [] });
  const split = splitFillRows(rows, 'Ann Bell Music');
  assert.deepEqual(split.main.map((r) => r.id), ['wallet:0']);
  assert.deepEqual(split.other.map((r) => r.id), ['wallet:1']);
  assert.equal(split.other[0].selectable, true);
});

test('the main button of the sheet "From Music Index" waits for the values of the page', () => {
  // Human check of task 118 on 2026-11-12: while the keysend checks ran,
  // the sheet showed an enabled "Link" with no Fill rows.
  assert.deepEqual(linkFillButton({ loading: true, link: true, count: 0 }), { label: 'Link', disabled: true });
  assert.deepEqual(linkFillButton({ loading: false, link: true, count: 0 }), { label: 'Link', disabled: false });
  assert.deepEqual(linkFillButton({ loading: false, link: true, count: 2 }), { label: 'Link and Fill 2 Fields', disabled: false });
  assert.deepEqual(linkFillButton({ loading: false, link: false, count: 0 }), { label: 'Fill', disabled: true });
});

test('the row "Link this page" has three states (ADR 0163 items 5 to 7)', () => {
  const own = savedValues({ ...MK, members: [] });
  const outside = linkRow({ feed_guid: 'g-ann' }, PAGE_FEEDS, own);
  assert.deepEqual(outside, { selectable: true, selected: true, line: linkReadOnlyLine(), already: false });
  assert.equal(linkReadOnlyLine(), 'Read only. Subsequent changes of this page show on this person.');
  const collection = linkRow({ feed_guid: 'AAAA-1111' }, PAGE_FEEDS, own);
  assert.deepEqual(collection, { selectable: true, selected: true, line: linkOwnLine(), already: false });
  assert.equal(linkOwnLine(), 'Your page. The details of this person go to this page.');
  assert.equal(linkRow({ feed_guid: 'aaaa-1111' }, PAGE_FEEDS, savedValues(MK)).already, true);
  assert.equal(linkRow({ feed_guid: 'aaaa-1111' }, PAGE_FEEDS, savedValues(MK)).selectable, false);
  assert.equal(linkRow({ feed_guid: 'g-ann' }, PAGE_FEEDS, { ...own, pages: [PAGE] }).already, true);
});

test('ADR 0228 item 18: the find button is in the role line for a person with a member', () => {
  const fix = 'Fix findPageButton in people.js.';
  assert.deepEqual(findPageButton({ role: '', members: [{ id: 1, title: 'A' }] }), { label: 'Find Another Page', inRoleLine: true }, fix);
  assert.deepEqual(findPageButton({ role: 'Artist', members: [] }, [], 'Ada'), { label: 'Find a Page for Ada', inRoleLine: false }, fix);
  // A read-only link is a linked page too (rc.29 desktop check: Matt Finlay).
  assert.deepEqual(findPageButton({ role: 'Musician', members: [] }, [{ feed_guid: 'g1', title: 'Matt Finlay' }]), { label: 'Find Another Page', inRoleLine: true }, fix);
});

test('the add forms use their own Music Index search sheet', async () => {
  const fix = 'Fix AddFindSheet in crates/api/ui/app.js.';
  assert.equal(feedWords('Release').group, 'Releases', `ADR 0231 item 3. ${fix}`);
  assert.equal(feedWords().group, 'Feeds', `ADR 0231 item 3. ${fix}`);
  const app = shownSource('app.js');
  assert.match(app, /function AddFindSheet/, fix);
  assert.match(app, /findLabel\(type, role, isRelease\)/, fix);
  assert.match(app, /noun=\$\{type === 'album' \? 'Release' : 'Feed'\}/, `ADR 0287 item 99: the sheet of a new release has the group title "Releases". ${fix}`);
  assert.doesNotMatch(app, /Select a release\. This row is not a release\./, fix);
  for (const name of ['values.js', 'peoplepages.js', 'editor.js']) {
    const source = shownSource(name);
    assert.doesNotMatch(source, /FindOneSheet[^>]*noun=/, `ADR 0231 item 3: ${name} keeps the group name Feeds. ${fix}`);
  }
});

test('the save error bad_address keeps its repair text without a button (ADR 0279 item 13)', () => {
  const owner = 'ADR 0245 item 9: check addressErrorView in crates/api/ui/people.js.';
  const error = { code: 'bad_address', message: 'The information address is not correct.', details: { fields: ['href'], repair: 'https://www.doerfelverse.com' } };
  assert.deepEqual(addressErrorView(error), {
    message: 'www.doerfelverse.com has no https://. Studio cannot save it.', status: 'Studio could not save. See Websites.',
    kind: 'website', repair: 'https://www.doerfelverse.com',
  }, owner);
  const none = addressErrorView({ code: 'bad_address', message: 'M', details: { fields: ['pictures'], repair: null } });
  assert.deepEqual([none.kind, none.repair, none.status], ['picture', null, 'Studio could not save. See Pictures.'], owner);
  assert.equal(none.message, 'An address is not correct. It must start with https:// and have no space.', owner);
  assert.equal(addressErrorView({ code: 'invalid_person', message: 'M' }), null, owner);
  assert.equal(addressErrorView(null), null, owner);
});

test('the save error view has no repair button (ADR 0279 item 13)', () => {
  const view = addressErrorView({ code: 'bad_address', message: 'M', details: { fields: ['websites'], repair: 'https://musicindex.org' } });
  assert.equal('button' in view, false);
});


test('closedNodeWarning gives the closed node warning and its provider', () => {
  const fix = 'ADR 0322 item 24: fix closedNodeWarning to use the flag and provider.';
  const tail = 'node is no longer available. Payments to it do not arrive. The artist needs a new wallet to get payments.';
  assert.equal(closedNodeWarning({ node_closed: true, provider: 'getalby.com' }), `This getalby.com ${tail}`, fix);
  assert.equal(closedNodeWarning({ node_closed: true }), `This ${tail}`, fix);
  for (const node_closed of [false, undefined, 'true']) assert.equal(closedNodeWarning({ node_closed }), null, fix);
});

test('walletGroups copies the closed node state from recipients', () => {
  const key = { address: 'node', custom_key: null, custom_value: null };
  for (const node_closed of [true, false]) {
    const groups = walletGroups({ wallets: [{ id: 1, key, recipient_type: 'node' }] },
      [{ addresses: [{ ...key, provider: 'getalby.com', node_closed }] }]);
    assert.equal(groups[0].members[0].member.node_closed, node_closed,
      'ADR 0322 item 24: fix walletGroups to copy node_closed.');
  }
});


test('People rows use core page markers without person feed markers or Linked to', () => {
  const markers = [
    { kind: 'page', text: 'Artist page: Ann', feed_id: 1, role: 'artist' },
    { kind: 'link_it', text: 'Our Label has a label page. Link It', feed_id: 2 },
  ];
  const row = personRow({ name: 'Ann', usual_role: 'Singer', members: [1], markers });
  assert.deepEqual(row.markers, markers);
  assert.deepEqual(row.lines, ['Singer', 'No payment address']);
  assert.doesNotMatch(JSON.stringify(row), /Linked to|[Pp]erson feed/);
  assert.deepEqual(personRow({ name: 'Other', markers: [{ kind: 'no_person_feed', text: 'No person feed' }] }).markers,
    [{ kind: 'no_person_feed', text: 'No person feed' }]);
});

test('Link It opens Profile with the same pending link as FindForm and sends no save request', () => {
  assert.deepEqual(linkItView(7, 3), { name: 'person', id: 7, tab: 'profile', linkFeedId: 3 });
  const saved = { name: 'Ann Bell', members: ['2'] };
  const patch = memberLinkPatch(saved, { id: 3, title: 'Ann Music' });
  assert.deepEqual(patch, { members: ['2', '3'], name: 'Ann Music' });
  assert.deepEqual(saved, { name: 'Ann Bell', members: ['2'] });
  assert.equal(memberLinkPatch({ ...saved, ...patch }, { id: 3, title: 'Ann Music' }), null);
  assert.equal(memberLinkPatch(saved, undefined), null);
  assert.deepEqual(memberLinkPatch(saved, { id: 3, title: 'Ann Bell' }), { members: ['2', '3'] });
  const base = savedValues({ name: 'Ann Music', members: [2] });
  const pending = { ...base, ...memberLinkPatch(base, { id: 3, title: 'Ann Music' }) };
  assert.deepEqual(saveBody(base, pending), { members: [2, 3] });
  assert.deepEqual(creditOffers(base.members, pending.members,
    [{ id: 3, connector_id: 1 }], new Map([['3', []]]), 7), [{ kind: 'add', feedId: '3' }]);
  const source = shownSource('peoplepages.js');
  const list = source.slice(source.indexOf('export function PeoplePage'), source.indexOf('export function PeoplePage') + source.slice(source.indexOf('export function PeoplePage')).indexOf('function Add'));
  assert.doesNotMatch(list, /\/people\/(?:\$\{[^}]+\}|[0-9]+)\/save/);
  assert.match(source, /onLink\(memberLinkPatch\(values, page\)\)/);
  assert.match(source, /if \(appliedLink.current === request\) return/);
  assert.match(source, /if \(patch\) update\(patch, 'member'\)/);
});

test('A saved People export gives a notice and a folder action', () => {
  assert.deepEqual(peopleExportNotice({ path: '/Downloads/studio-people.json', name: 'studio-people.json' }), {
    text: 'Studio saved studio-people.json.', action: 'Show in Folder', path: '/Downloads/studio-people.json',
  });
  assert.equal(peopleExportNotice({ path: null }), null);
});

test('the pending link uses a normal Remove button', async () => {
  const { readFile } = await import('node:fs/promises');
  const source = shownSource('peoplepages.js');
  assert.match(source, /class="button" type="button" aria-label="Remove the link to/);
});

test('a reopened Fill sheet starts with wallets and keys clear', () => {
  const key = { address: 'ann@host.example' };
  const rows = fillRows({ wallets: [{ key }], npub: { value: 'npub1ann' } }, {
    ...PENDING, wallets: [{ key }], keys: ['npub1ann'],
  });
  assert.deepEqual(rows.map((row) => [row.id, row.selected]), [['wallet:0', false], ['npub', false]]);
});

test('a non-default picture and website keep their Music Index source', () => {
  const source = { feed_guid: 'g', title: 'Ann', host: 'host.example' };
  const pending = { ...PENDING, img: 'https://old.example/p.jpg', href: 'https://old.example' };
  const rows = fillRows({ picture: { value: 'https://host.example/p.jpg' }, website: { value: 'https://host.example' } }, pending);
  const patch = fillPatch(rows, ['img', 'href'], pending, source);
  assert.deepEqual(patch.pictures.at(-1).source, source);
  assert.deepEqual(patch.websites.at(-1).source, source);
  const body = saveBody(pending, { ...pending, ...patch });
  assert.deepEqual(body.pictures.at(-1).source, source);
  assert.deepEqual(body.websites.at(-1).source, source);
  assert.equal(patch.img, undefined);
  assert.equal(patch.href, undefined);
});

test('a failed Fill lookup disables the pending patch', () => {
  assert.equal(linkFillButton({ loading: false, error: Error('Lookup failed'), link: true, count: 0 }).disabled, true);
});

test('a new person can keep a page source with no feed address', async () => {
  const { addPersonBody } = await import('../ui/people.js');
  const img = 'https://host.example/p.jpg';
  const body = addPersonBody({ name: 'Ann', img, page_img: img, feed_guid: 'g', title: 'Ann' });
  assert.equal(body.source?.feed_guid, 'g');
  assert.equal(body.source.title, 'Ann');
  assert.equal(body.source.img_source, true);
  const plan = addPersonPlan({ name: 'Ann', img }, { feed_guid: 'g', title: 'Ann', page_img: img }, []);
  assert.deepEqual(plan.body.source, body.source);
});

test('discard of an old page move opens its page, or the Overview when two pages have the title', () => {
  const feeds = [{ id: 40, title: 'Host A' }, { id: 41, title: 'Host A' }];
  const operation = { kind: 'move_pages', target_name: 'Host A' };
  assert.deepEqual(afterDiscard({ operation }, feeds), { name: 'overview' });
  const pageAndRelease = [{ ...feeds[0], medium: 'publisher' }, { ...feeds[1], medium: 'music' }];
  assert.deepEqual(afterDiscard({ operation }, pageAndRelease), { name: 'feed', id: 40 });
});

test('a pending read-only link shows its host and saves the page link', () => {
  const saved = savedValues({ ...MK, members: [], pages: [] });
  const page = { feed_guid: 'outside', title: 'Outside' };
  const change = pickLink({ ...page, host: 'music.example' }, PAGE_FEEDS, saved);
  const values = { ...saved, ...change };
  assert.equal(linkRows(values, saved, PAGE_FEEDS, [], [])[0].hostLine, 'On music.example');
  assert.deepEqual(saveBody(saved, values).pages, [page]);
});

test('the person feed section shows the state that the API gives', () => {
  const absent = personFeedSection('Ann', { kind: 'no_person_feed' });
  assert.equal(absent.title, 'No person feed');
  assert.match(absent.line, /^Your releases credit Ann by name only\./);
  assert.deepEqual(absent.buttons.map(({ label, className }) => [label, className]), [
    ['Make a Person Feed…', 'button primary'],
  ]);
  const draft = { kind: 'person_feed', host_name: 'Home', release_count: 1, pages: [] };
  const present = personFeedSection('Ann', draft);
  assert.equal(present.title, 'Ann · person feed');
  assert.equal(present.dot, 'person');
  assert.equal(present.line, 'On Home · not written yet · lists 1 release');
  assert.deepEqual(present.buttons.map(({ label }) => label), ['Open the Feed', 'Versions']);
  assert.match(personFeedSection('Ann', {
    ...draft, written_at: 1760000000, release_count: 2, pages: [{ title: 'The Band' }],
  }).line, /^On Home · written .+ · lists 2 releases and The Band$/);
});

test('the person feed sheet starts clear and uses the count from the preview', () => {
  const groups = personFeedSheet({
    name: 'Ann', websites: [], npubs: [], member_pages: [], release_count: 2, releases: [
      { feed_id: 1, title: 'First', points_elsewhere: false },
      { feed_id: 2, title: 'Second', points_elsewhere: true },
    ],
  });
  assert.deepEqual(groups.map((group) => group.title), ['Profile from People', 'Credits it lists · 2']);
  assert.equal(groups[1].rows[1].text, 'Its credit points to a different feed');
  const body = personFeedBody(groups, { confirmed: false, host: 3, path: 'ann.xml', revision: 'sheet-revision' });
  assert.deepEqual(body.releases, [1]);
  assert.equal(body.revision, 'sheet-revision');
  assert.deepEqual(groups[0].rows[0], { field: null, value: null, title: 'Ann', text: 'The name of the feed', checked: true });
  assert.deepEqual(Object.keys(body), ['confirmed', 'host', 'path', 'revision', 'picture', 'websites', 'npubs', 'member_pages', 'releases', 'payment']);
  assert.deepEqual(personFeedReview(body, { count: 2 }), { disabled: true, label: 'Review in 2 Feeds' });
  assert.deepEqual(personFeedReview({ ...body, confirmed: true }, { count: 2 }), { disabled: false, label: 'Review in 2 Feeds' });
  assert.equal(personFeedReview({ ...body, confirmed: true }, null).disabled, true);
});

test('the preview updates credit hints and keeps explicit selections', () => {
  const groups = personFeedSheet({
    name: 'Ann', websites: [], npubs: [], release_count: 2,
    member_pages: [{ feed_id: 3, title: 'Band', role: 'editor', group: 'video post-production', group_hint: 'Video Post-Production' }],
    releases: [
      { feed_id: 1, title: 'First', points_elsewhere: true },
      { feed_id: 2, title: 'Second', points_elsewhere: true },
    ],
    payment: { address: 'node', custom_value: '42' }, payment_type: 'node',
  });
  const releases = groups[2].rows;
  releases[1] = { ...releases[1], touched: true };
  const preview = previewPersonFeedReleases(groups, [
    { feed_id: 1, points_elsewhere: false }, { feed_id: 2, points_elsewhere: false },
  ]);
  assert.deepEqual(preview[2].rows.map(({ checked, text }) => [checked, text]), [[true, null], [false, null]]);
  assert.equal(personFeedRowText(preview[1].rows[0]), 'Film editor · Video Post-Production', 'musicindex ADR 0162 R-LANG-10 items 4 and 5: show the name of the list for the group of the credit. Fix personFeedRowText in crates/api/ui/people.js.');
  assert.equal(personFeedRowText(preview[3].rows[0]), 'Node address · account 42');
});

test('the person feed sheet names each release with no copy', () => {
  assert.equal(unreadReleasesHint([]), null);
  assert.equal(unreadReleasesHint(['First']), 'Studio cannot read a copy of this release: First. To list it, open it and then make the person feed.');
  assert.equal(unreadReleasesHint(['First', 'Second']), 'Studio cannot read a copy of these releases: First, Second. To list them, open each one and then make the person feed.');
});

test('person feed changes show their operation and return to Credits after Discard', () => {
  const operation = { kind: 'link_person_feed', target: { new: true } };
  const set = { operation, person_id: 7, changed_feed_count: 2, remaining_write_count: 2, feeds: [
    { outcome: { outcome: 'changed' } }, { outcome: { outcome: 'changed' } }, { outcome: { outcome: 'not_changed' } },
  ] };
  assert.equal(changeTitle(operation), 'Make a Person Feed');
  assert.deepEqual(changeRow(set, [{ id: 7, name: 'Ann' }]), { title: 'Make a Person Feed · Ann', text: '2 feeds to write' });
  assert.equal(changeLine(set, 'Ann'), 'Make the person feed of Ann and review 2 feeds.');
  assert.deepEqual(afterDiscard(set), { name: 'person', id: 7, tab: 'feeds' });
  const add = { ...operation, target: { new: false } };
  assert.equal(changeTitle(add), 'Add to the Person Feed');
  assert.equal(changeLine({ ...set, operation: add }, 'Ann'), 'Add the release to the person feed of Ann and review 2 feeds.');
});

test('People shows the person dot, the outline and the shared hint', () => {
  assert.deepEqual(personMarker({ kind: 'person_feed' }), { dot: 'person', className: 'people-page-marker' });
  assert.deepEqual(personMarker({ kind: 'no_person_feed' }), { dot: null, className: 'people-page-marker outline' });
  assert.equal(peopleFeedHint(), 'An artist or label page is a feed of releases. A person feed is the feed of one person, with links to each feed that credits that person. A person with an artist page needs no person feed: credits can point to the page.');
});

test('a line in Where this person is shows the link states from the API', () => {
  const line = whereLine({ kind: 'channel', roles: credited('vocalist'), credit_links: [
    { state: { label: 'Confirmed', help_text: 'Both feeds have the link.' }, source: 'person feed' },
    { state: { label: 'Name', help_text: 'The credit has a name only.' }, source: null },
  ] }, 'release');
  assert.equal(line.detail, 'Vocalist');
  assert.deepEqual(line.links, [
    { text: 'Confirmed · person feed', help: 'Both feeds have the link.' },
    { text: 'Name', help: 'The credit has a name only.' },
  ]);
});

test('the sheet warns about a person feed that Music Index already has (ADR 0335 item 20)', () => {
  const message = 'ADR 0335 item 20: fix knownPersonFeeds in crates/api/ui/people.js.';
  const none = knownPersonFeeds([]);
  assert.deepEqual([none.hint, none.lines, none.anyway, none.showForm], [null, [], null, true], message);
  const silent = knownPersonFeeds(null);
  assert.equal(silent.hint, 'Music Index did not answer. Studio could not look for a person feed that exists.', message);
  assert.deepEqual([silent.lines, silent.anyway, silent.showForm], [[], null, true], message);
  const feeds = [{ guid: 'one', title: 'Ann', host: 'a.example', url: 'https://a.example/ann.xml' },
    { guid: 'two', title: '', host: 'b.example', url: 'https://b.example/ann.xml' }];
  const warned = knownPersonFeeds(feeds);
  assert.equal(warned.showForm, false, message);
  assert.equal(warned.anyway, 'Make a New Feed Anyway', message);
  assert.deepEqual(warned.lines.map((line) => line.text), [
    'Music Index already has a person feed for this key or website: Ann on a.example.',
    'Music Index already has a person feed for this key or website: Untitled feed on b.example.',
  ], message);
  assert.deepEqual(warned.lines.map((line) => [line.guid, line.label, line.name, line.primary]), [
    ['one', 'Link This Feed', 'Link This Feed: Ann on a.example', true],
    ['two', 'Link This Feed', 'Link This Feed: Untitled feed on b.example', true],
  ], message);
  const anyway = knownPersonFeeds(feeds, true);
  assert.deepEqual([anyway.showForm, anyway.anyway, anyway.lines.map((line) => line.primary)], [true, null, [false, false]], message);
});

test('a change set for a person feed outside the collection has its own words (ADR 0335 item 20)', () => {
  const operation = { kind: 'link_person_feed', target: { feed_id: null, new: false } };
  assert.equal(changeTitle(operation), 'Link a Person Feed');
  assert.equal(changeLine({ operation, feeds: [{}, {}], changed_feed_count: 2 }, 'Ann'),
    'Link the credits of Ann to the person feed and review 2 feeds.');
  assert.equal(changeTitle({ kind: 'link_person_feed', target: { feed_id: 4, new: true } }), 'Make a Person Feed');
  assert.equal(changeTitle({ kind: 'link_person_feed', target: { feed_id: 4, new: false } }), 'Add to the Person Feed');
});

test('two forms of one role give one name, and the usual role comes first', async () => {
  const { roleText } = await import('../ui/people.js');
  assert.equal(roleText(credited('Producer', 'Vocalist', 'vocalist', 'Field Recordist'), ' VOCALIST ', ''), '[Vocalist], Producer, Field Recordist',
    'musicindex ADR 0162 R-LANG-10 items 4 and 6: use roleNamesOf in roleText of crates/api/ui/people.js.');
  assert.equal(roleText(credited('Film editor'), 'monteur', ''), 'Film editor', 'musicindex ADR 0162 R-LANG-10 item 2: compare the feed values, not the shown names. Fix roleText in crates/api/ui/people.js.');
});

test('each role of a person shows the name for its group', async () => {
  const { roleText } = await import('../ui/people.js');
  const why = 'musicindex ADR 0162 R-LANG-10 item 5: the group selects the name of a role. Give the group to roleName in crates/api/ui/people.js and roles.js.';
  const film = { role: 'editor', group: 'video post-production' };
  const text = { role: 'editor', group: 'writing' };
  const track = (number) => ({ kind: 'item', title: `T${number}`, number });
  assert.equal(whereLine({ kind: 'channel', roles: [film, text] }, 'release').detail, 'Film editor · Editor', why);
  assert.equal(sheetFeeds([{ feed_id: 1, roles: [film, text] }], null)[0].lines[0], 'Credited as Film editor, Editor', why);
  assert.equal(roleText([film, text], 'editor', 'writing'), '[Editor], Film editor', why);
  assert.equal(roleText([film, text], 'Editor', 'video post-production'), '[Film editor], Editor', why);
  assert.equal(roleText([film], 'editor', 'writing'), 'Film editor', why);
  assert.equal(roleText([film], 'editor', ''), '[Film editor]', why);
  // The names of a role can be equal in its two groups. The group decides.
  assert.equal(roleText([{ role: 'editor', group: 'cast' }], 'editor', 'writing'), 'Editor', why);
  assert.equal(roleText([{ role: 'editor', group: 'Writing' }], 'editor', 'writing'), '[Editor]', why);
  assert.equal(roleText([{ role: 'editor', group: 'Écriture' }], 'editor', 'writing'), 'Editor',
    'musicindex ADR 0162 R-LANG-10 item 2: compare the feed values of the groups, not the shown names. Use groupKey in roleText of crates/api/ui/people.js.');
  assert.equal(roleText([{ role: 'story  editor', group: 'My  Group' }], 'Story Editor', 'my group'), '[story  editor]',
    'ADR 0379 item 88: the number of spaces has no effect. Use compared of crates/api/ui/roles.js.');
  const item = (roles) => ({ kind: 'credit', name: 'Ann', href: '', npub: '', roles, feeds: [7], cause: 'same_name', feed_places: [{ feed_id: 7, roles }] });
  const lines = (roles) => moreRows([item(roles)], { 7: 'One' })[0].lines.slice(0, -2);
  assert.deepEqual(lines([{ ...film, places: [track(1)] }, { ...text, places: [track(2)] }]),
    ['Film editor · track 1 "T1"', 'Editor · track 2 "T2"'], why);
  // Two roles with one shown name give one line, and each place occurs one time.
  assert.deepEqual(lines([{ ...text, places: [track(2), track(3)] }, { role: 'Editor', group: '', places: [{ kind: 'channel' }, track(2)] }]),
    ['Editor · the release, track 2 "T2", track 3 "T3"'], why);
});

test('a person row, a member row and a picker row show the name of the usual role', async () => {
  const { memberRowLine, creditPickRows } = await import('../ui/people.js');
  const person = { id: 1, name: 'Ann', usual_role: 'vocalist', usual_group: 'music', keys: [], wallets: [] };
  const why = 'musicindex ADR 0162 R-LANG-10 item 4: use roleName in crates/api/ui/people.js.';
  assert.equal(personRow(person).lines[0], 'Vocalist', why);
  assert.equal(memberRowLine({ ...person, in_credits: false }), 'Vocalist · Only in Studio', why);
  const [row] = creditPickRows([person], []);
  assert.equal(row.line, 'Vocalist', why);
  assert.equal(row.credit.role, 'vocalist', 'musicindex ADR 0162 R-LANG-10 item 2: the credit keeps the feed value.');
});

test('a different role of an open credit shows its name, or the text of the feed when the two names are the same', async () => {
  const { creditFillText } = await import('../ui/people.js');
  const credit = { role: 'Vocalist', group: 'video-post-production' };
  assert.equal(creditFillText(credit, 'role', 'producer'), 'Producer');
  assert.equal(creditFillText(credit, 'role', 'vocalist'), 'vocalist');
  assert.equal(creditFillText({ role: null, group: null }, 'group', 'video-post-production'), 'Video Post-Production');
  assert.equal(creditFillText(credit, 'name', 'producer'), 'producer');
});

test('podcast correction rows show the episode title without its position', () => {
  const possible = { feeds: [
    { feed_id: 1, medium: 'podcast', title: 'A podcast', changes: [
      { kind: 'website', places: [{ kind: 'channel' }, { kind: 'item', number: 2, title: 'An episode' }, { kind: 'item', number: 3, title: '' }] },
    ] },
  ] };
  assert.deepEqual(cachedCorrectionRows(possible, { website: true }, {}), [{
    id: 1, title: 'A podcast', checked: true,
    lines: ['Podcast: put their website', 'Episode "An episode": put their website',
      'Episode "Untitled episode": put their website'],
  }]);
});
