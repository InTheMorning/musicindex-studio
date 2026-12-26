import test from 'node:test';
import assert from 'node:assert/strict';
import { NOT_FOUND, creditKey, roleFinder, menuChoice, roleChoice, fromChoice, groupChoice, roleOptions, roleSummary, roleNames } from '../ui/roles.js';

const list = (shown) => [
  ['Music', ['Band', 'Vocalist', 'Musician']],
  ['Writing', ['Editor', 'Author']],
  ['Video Post-Production', ['Editor']],
].map(([name, roles]) => ({ name, shown: shown(name), roles: roles.map((role) => ({ name: role, shown: shown(role) })) }));
const LIST = list((name) => name);
// The list with the names of a different language.
const SHOWN = list((name) => `[${name}]`);

// An answer of `POST /api/v1/roles/find`.
const found = (group, role) => ({ choice: { group, role }, group });

// A finder whose requests the test answers by hand.
function heldFinder() {
  const sent = [];
  const finder = roleFinder((credits) => new Promise((resolve, reject) => { sent.push({ credits, resolve, reject }); }));
  return { finder, sent, turn: () => new Promise((resolve) => { setImmediate(resolve); }) };
}

const VERA = { role: 'editor', group: 'video-post-production' };
const VERA_FOUND = found('Video Post-Production', 'Editor');

test('the finder sends a feed text to the core and compares nothing', async () => {
  const { finder, sent, turn } = heldFinder();
  finder.addList(SHOWN);
  assert.deepEqual(finder.get('Editor', 'Video Post-Production'), VERA_FOUND, 'A selection in the menu needs no request.');
  assert.deepEqual(finder.get(null, ' '), NOT_FOUND);
  for (const [role, group] of [['editor', 'video-post-production'], ['editor', 'Writing'], ['Editor', null], ['Editor', 'Music'], ['', 'music']]) {
    assert.equal(finder.get(role, group), undefined,
      'musicindex ADR 0162 R-LANG-10 item 4: the core compares the text of a feed with the list. Send it to POST /roles/find.');
  }
  const done = Promise.all([finder.ask([VERA]), finder.ask([{ role: 'Field Recordist', group: null }])]);
  await turn();
  assert.deepEqual(sent.map((s) => s.credits), [[VERA, { role: 'Field Recordist', group: '' }]], 'The credits of one draw go in one request.');
  sent[0].resolve([VERA_FOUND, NOT_FOUND]);
  await done;
  assert.deepEqual(finder.get(VERA.role, VERA.group), VERA_FOUND);
  assert.deepEqual(finder.get('Field Recordist', ''), NOT_FOUND);
});

test('a credit has one open request, and a failed request can run again', async () => {
  const { finder, sent, turn } = heldFinder();
  const first = finder.ask([VERA]);
  await turn();
  const second = finder.ask([VERA]);
  await turn();
  assert.equal(sent.length, 1, 'ADR 0378 item 17: a second request for the same credit can fail after the first one passes. Use the open request.');
  sent[0].reject(new Error('no connection'));
  await assert.rejects(first);
  await assert.rejects(second);
  assert.equal(finder.get(VERA.role, VERA.group), undefined);
  const third = finder.ask([VERA]);
  await turn();
  sent[1].resolve([VERA_FOUND]);
  await third;
  assert.deepEqual(finder.get(VERA.role, VERA.group), VERA_FOUND);
});

test('the menu shows no entry of a different credit while the core has no answer', () => {
  const picked = { key: creditKey('Vocalist', 'Music'), other: false };
  assert.equal(menuChoice(VERA.role, VERA.group, undefined, picked), undefined,
    'ADR 0378 item 17: the user must not add a role that the menu does not show. Fix menuChoice in crates/api/ui/roles.js.');
  assert.equal(menuChoice(VERA.role, VERA.group, undefined, null), undefined);
  assert.equal(menuChoice(VERA.role, VERA.group, VERA_FOUND, picked), 'Video Post-Production|Editor');
});

test('the menu keeps "Other role…" for its own credit only', () => {
  const typed = { key: creditKey('Bird caller', 'Music'), other: false };
  assert.equal(menuChoice('Bird caller', 'Music', undefined, typed), 'other', 'The text field stays until the answer comes.');
  const other = { key: creditKey('', ''), other: true };
  assert.equal(menuChoice(null, null, NOT_FOUND, other), 'other');
  assert.equal(menuChoice(VERA.role, VERA.group, VERA_FOUND, other), 'Video Post-Production|Editor',
    'A selected person replaces the credit, so the menu shows the role of that person.');
});

test('roleChoice gives the entry that the core found', () => {
  assert.equal(roleChoice('editor', found('Video Post-Production', 'Editor')), 'Video Post-Production|Editor',
    'musicindex ADR 0162 R-LANG-10 item 4: the group video-post-production must not select Writing.');
  assert.equal(roleChoice('Field Recordist', { choice: null, group: 'Music' }), 'other');
  for (const role of ['', null, '   ']) assert.equal(roleChoice(role, NOT_FOUND), '');
});

test('fromChoice gives the feed values, and null for other', () => {
  assert.deepEqual(fromChoice('Music|Vocalist', LIST), { role: 'Vocalist', group: 'Music' });
  assert.deepEqual(fromChoice('Video Post-Production|Editor', LIST), { role: 'Editor', group: 'Video Post-Production' });
  assert.equal(fromChoice('other', LIST), null);
  assert.equal(fromChoice('', LIST), null);
  assert.equal(fromChoice('Music|Nothing', LIST), null);
});

test('roleOptions has a group for each group of the list, then the other entry', () => {
  const options = roleOptions(LIST);
  assert.equal(options.groups.length, 3);
  assert.deepEqual(options.groups[0].options[1], ['Music|Vocalist', 'Vocalist']);
  assert.deepEqual(options.other, ['other', 'Other role…']);
});

test('roleOptions puts the person roles first and keeps the same choice values', () => {
  const options = roleOptions(LIST, [
    { group: 'Video Post-Production', role: 'Editor' },
    { group: 'Music', role: 'Vocalist' },
    { group: 'Writing', role: 'Editor' },
  ]);
  assert.equal(options.groups[0].label, 'In your feeds',
    'ADR 0294 item 10: put the person roles first. Fix roleOptions in crates/api/ui/roles.js.');
  assert.deepEqual(options.groups[0].options, [
    ['Music|Vocalist', 'Vocalist'],
    ['Writing|Editor', 'Editor (Writing)'],
    ['Video Post-Production|Editor', 'Editor (Video Post-Production)'],
  ], 'ADR 0294 items 10 and 11: show unique pairs in role-list order with group names for shared roles. Fix roleOptions in crates/api/ui/roles.js.');
  assert.equal(fromChoice(options.groups[0].options[1][0], LIST).group, 'Writing',
    'ADR 0294 item 10: keep the first group choice equal to its normal menu value. Fix roleOptions in crates/api/ui/roles.js.');
});

test('roleOptions omits the person group when no roles were supplied', () => {
  const options = roleOptions(LIST, []);
  assert.equal(options.groups.some((group) => group.label === 'In your feeds'), false,
    'ADR 0294 item 12: omit In your feeds when no role pair exists. Fix roleOptions in crates/api/ui/roles.js.');
});

test('roleSummary shows the role and the group of the menu', () => {
  assert.equal(roleSummary('vocalist', null, LIST, { ...found('Music', 'Vocalist'), group: null }), 'Vocalist · Music');
  assert.equal(roleSummary('Field Recordist', 'Cast', LIST), 'Field Recordist · Cast');
  assert.equal(roleSummary('', '', LIST), '');
});

test('the menu shows the names of the reader and keeps the English values', () => {
  const options = roleOptions(SHOWN, [{ group: 'Writing', role: 'Editor' }]);
  assert.deepEqual(options.groups[0].options, [['Writing|Editor', '[Editor] ([Writing])']]);
  assert.equal(options.groups[1].label, '[Music]');
  assert.deepEqual(options.groups[1].options[1], ['Music|Vocalist', '[Vocalist]'],
    'musicindex ADR 0162 R-LANG-10 item 7: an option value holds only the feed value. Fix roleOptions in crates/api/ui/roles.js.');
  assert.deepEqual(fromChoice(options.groups[1].options[1][0], SHOWN), { role: 'Vocalist', group: 'Music' });
});

test('roleSummary shows the names of the reader, and a role of the user as typed', () => {
  assert.equal(roleSummary('editor', 'video-post-production', SHOWN, found('Video Post-Production', 'Editor')), '[Editor] · [Video Post-Production]');
  assert.equal(roleSummary('Field Recordist', 'music', SHOWN, { choice: null, group: 'Music' }), 'Field Recordist · [Music]');
  assert.equal(roleSummary('editor', 'video-post-production', SHOWN), 'editor · video-post-production', 'The line shows the text of the feed until the core answers.');
  assert.equal(roleSummary('Field Recordist', 'Birds', SHOWN), 'Field Recordist · Birds');
  assert.equal(roleSummary('editor', 'Birds', SHOWN, { ...found('Writing', 'Editor'), group: null }), '[Editor] · Birds',
    'musicindex ADR 0162 R-LANG-10 item 6: a group that is not of the list shows as the feed gives it. Fix roleSummary in crates/api/ui/roles.js.');
});

test('the menu "Group" selects the group of the feed, also when the list does not have it', () => {
  const list = SHOWN.map((g) => [g.name, g.shown]);
  assert.deepEqual(groupChoice('video-post-production', SHOWN, { choice: null, group: 'Video Post-Production' }), { value: 'Video Post-Production', options: list });
  assert.deepEqual(groupChoice('', SHOWN, NOT_FOUND), { value: '', options: list });
  assert.deepEqual(groupChoice('Music', SHOWN, undefined), { value: 'Music', options: list }, 'A selected group is not a second option before the answer.');
  assert.deepEqual(groupChoice(' Birds ', SHOWN, NOT_FOUND), { value: 'Birds', options: [...list, ['Birds', 'Birds']] });
});

test('the names of one draw go in one request, then the page draws again', async () => {
  const { finder, sent, turn } = heldFinder();
  let draws = 0;
  const names = roleNames(async () => SHOWN, finder, () => { draws += 1; });
  const draw = () => [names.role('editor', 'video-post-production'), names.role('Field Recordist', null), names.group('writing')];
  assert.deepEqual(draw(), [undefined, undefined, undefined], 'The text of the feed shows until the core answers.');
  draw();
  await turn();
  assert.equal(sent.length, 1);
  assert.equal(sent[0].credits.length, 3);
  draw();
  await turn();
  assert.equal(sent.length, 1, 'A draw during a request must not send the request again. Fix roleNames in crates/api/ui/roles.js.');
  sent[0].resolve([VERA_FOUND, NOT_FOUND, { choice: null, group: 'Writing' }]);
  await turn();
  assert.equal(draws, 1);
  assert.deepEqual(draw(), ['[Editor]', undefined, '[Writing]'], 'musicindex ADR 0162 R-LANG-10 items 4 and 6.');
  assert.equal(names.groupValue('writing'), 'Writing', 'musicindex ADR 0162 R-LANG-10 item 2: a comparison uses the feed value of the group.');
  const video = [{ name: 'Writing', shown: 'Writing', roles: [{ name: 'Editor', shown: 'Text editor' }] },
    { name: 'Video Post-Production', shown: 'Video', roles: [{ name: 'Editor', shown: 'Film editor' }] }];
  const two = roleNames(async () => video, finder, () => {});
  finder.addList(video);
  two.role('Editor', 'Writing');
  await turn();
  assert.deepEqual([two.role('Editor', 'Writing'), two.role('Editor', 'Video Post-Production')], ['Text editor', 'Film editor'],
    'musicindex ADR 0162 R-LANG-10 item 5: the group of the credit selects the name. Fix roleNames in crates/api/ui/roles.js.');
  await turn();
  assert.equal(sent.length, 1);
});

test('a failed request for the names keeps the text of the feed, and a later draw asks again', async () => {
  const { finder, sent, turn } = heldFinder();
  let draws = 0;
  let list = [];
  const names = roleNames(async () => list, finder, () => { draws += 1; });
  names.role('editor', 'writing');
  await turn();
  assert.equal(sent.length, 0, 'An empty list has no name to find.');
  list = SHOWN;
  names.role('editor', 'writing');
  await turn();
  sent[0].reject(new Error('no connection'));
  await turn();
  assert.equal(draws, 0, 'A draw after a failure would send requests without an end.');
  assert.equal(names.role('editor', 'writing'), undefined);
  await turn();
  sent[1].resolve([found('Writing', 'Editor')]);
  await turn();
  assert.equal(names.role('editor', 'writing'), '[Editor]');
  assert.equal(draws, 1);
});
