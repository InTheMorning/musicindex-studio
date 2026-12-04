import test from 'node:test';
import assert from 'node:assert/strict';
import { roleChoice, fromChoice, roleOptions, roleSummary } from '../ui/roles.js';

const LIST = [
  { name: 'Music', roles: ['Band', 'Vocalist', 'Musician'] },
  { name: 'Writing', roles: ['Editor', 'Author'] },
  { name: 'Video Post-Production', roles: ['Editor'] },
];

test('roleChoice gives the entry of the list with no regard to case', () => {
  assert.equal(roleChoice('vocalist', 'music', LIST), 'Music|Vocalist');
  assert.equal(roleChoice('  VOCALIST ', null, LIST), 'Music|Vocalist');
  assert.equal(roleChoice('Editor', 'video post-production', LIST), 'Video Post-Production|Editor');
});

test('roleChoice gives the first group for a group that is not a group of the role', () => {
  assert.equal(roleChoice('Editor', 'Music', LIST), 'Writing|Editor');
  assert.equal(roleChoice('Editor', '', LIST), 'Writing|Editor');
});

test('roleChoice gives other for a role not of the list and empty text for no role', () => {
  assert.equal(roleChoice('Field Recordist', 'music', LIST), 'other');
  assert.equal(roleChoice('', 'music', LIST), '');
  assert.equal(roleChoice(null, null, LIST), '');
  assert.equal(roleChoice('   ', null, LIST), '');
});

test('fromChoice gives the display names, and null for other', () => {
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
  assert.equal(roleSummary('vocalist', null, LIST), 'Vocalist · Music');
  assert.equal(roleSummary('Field Recordist', 'Cast', LIST), 'Field Recordist · Cast');
  assert.equal(roleSummary('', '', LIST), '');
});
