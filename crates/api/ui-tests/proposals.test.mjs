import test from 'node:test';
import assert from 'node:assert/strict';
import { applyProposals, changedPlacesWithCids, currentPeopleProposals, flatProposals, fromPeopleSummary, isChangedEntry, isChangedField, isChangedList, proposalAt, proposalUnder, proposalsWithCids } from '../ui/people.js';
import { makeHistory } from '../ui/undohistory.js';
import { shownSource } from './shown.mjs';

let nextCid = 1;
const addCids = (entries) => entries.map((entry) => ({ ...entry, _cid: `new-${nextCid++}` }));

test('applyProposals sets feed, track, and live credit fields and adds an atom link', () => {
  const model = {
    persons: [{ _cid: 'feed-credit', href: null }],
    items: [{ _cid: 'first-track', persons: [] }, { _cid: 'track', persons: [{ _cid: 'track-credit', npub: null }] }],
    live_items: [{ _cid: 'live', item: { persons: [{ _cid: 'live-credit', href: null }] } }],
    atom_links: [],
    untouched: { _cid: 'keep', value: 1 },
  };
  const next = applyProposals(model, [
    { path: 'persons/feed-credit/href', value: 'https://feed.example' },
    { path: 'items/track/persons/track-credit/npub', value: 'npub1key' },
    { path: 'live_items/live/item/persons/live-credit/href', value: 'https://live.example' },
    { path: 'atom_links/-', value: { href: 'https://alt.example', rel: 'alternate' } },
  ], addCids);
  assert.equal(next.persons[0].href, 'https://feed.example');
  assert.equal(next.items[1].persons[0].npub, 'npub1key');
  assert.equal(next.live_items[0].item.persons[0].href, 'https://live.example');
  assert.equal(next.atom_links[0].href, 'https://alt.example');
  assert.equal(next.atom_links[0]._cid, 'new-1');
  assert.equal(next.items[1]._cid, 'track');
  assert.equal(next.items[1].persons[0]._cid, 'track-credit');
  assert.equal(next.persons[0]._cid, 'feed-credit');
  assert.equal(next.items[0]._cid, 'first-track');
  assert.equal(next.live_items[0]._cid, 'live');
  assert.equal(next.live_items[0].item.persons[0]._cid, 'live-credit');
  assert.deepEqual(next.untouched, model.untouched);
  assert.equal(model.persons[0].href, null);
});

test('proposal paths use the sent model after a local credit move', () => {
  const sent = { persons: [{ _cid: 'ann', href: null }, { _cid: 'bob', href: null }] };
  const answer = [{ person_id: 4, name: 'Ann', proposals: [{ kind: 'href', path: 'persons/0/href', value: 'https://ann.example' }] }];
  const people = proposalsWithCids(answer, sent);
  const proposals = flatProposals(people);
  const moved = { persons: [...sent.persons].reverse() };
  const next = applyProposals(moved, proposals, addCids);
  assert.equal(proposals[0].path, 'persons/ann/href', 'ADR 0280 item 2: a proposal path uses the _cid of the sent model. Change the path in proposalsWithCids.');
  assert.equal(proposals[0].person_id, 4);
  assert.equal(next.persons[1].href, 'https://ann.example');
  assert.equal(next.persons[0].href, null);
});

test('a proposal for an entry that the sent model does not have is dropped', () => {
  const answer = [{ person_id: 4, name: 'Ann', proposals: [{ kind: 'href', path: 'persons/3/href', value: 'x' }] }];
  assert.deepEqual(proposalsWithCids(answer, { persons: [] }), []);
});


test('credit proposals require the same credit and an empty field', () => {
  const credit = { _cid: 1, name: 'Ann', npub: null, href: null };
  const bob = { _cid: 2, name: 'Bob', npub: null, href: null };
  const other = { _cid: 3, name: 'Other', npub: null, href: null };
  const sent = { persons: [credit, bob, other] };
  const website = 'https://ann.example';
  const people = proposalsWithCids([{ person_id: 1, name: 'Ann', proposals: [
    { kind: 'npub', path: 'persons/0/npub', value: 'npub1ann' },
    { kind: 'href', path: 'persons/0/href', value: website },
  ] }], sent);
  const proposals = flatProposals(people);

  for (const persons of [[{ ...credit, name: 'New' }], [{ ...credit, npub: 'npub1other' }], [bob, other]]) {
    const model = { persons };
    assert.deepEqual(currentPeopleProposals(people, model), []);
    assert.equal(applyProposals(model, proposals, addCids), model);
  }

  const filled = { persons: [{ ...credit, href: 'https://other.example' }] };
  assert.equal(flatProposals(currentPeopleProposals(people, filled)).length, 1);
  assert.equal(applyProposals(filled, proposals, addCids).persons[0].href, filled.persons[0].href);

  const keyUsed = applyProposals(sent, [proposals[0]], addCids);
  assert.equal(flatProposals(currentPeopleProposals(people, keyUsed)).length, 1);
  assert.equal(applyProposals(keyUsed, [proposals[1]], addCids).persons[0].href, website);
  assert.deepEqual(applyProposals(sent, proposals, addCids).persons[0], {
    ...credit, npub: 'npub1ann', href: website,
  });
});

test('a credit name with a final space keeps its proposals', () => {
  const sent = { persons: [{ _cid: 1, name: 'Ann ', npub: null, href: null }] };
  const people = proposalsWithCids([{ person_id: 1, name: 'Ann', proposals: [
    { kind: 'npub', path: 'persons/0/npub', value: 'npub1ann', credit_name: 'Ann' },
  ] }], sent);
  const saved = { persons: [{ ...sent.persons[0], name: 'Ann' }] };
  for (const model of [sent, saved]) assert.equal(flatProposals(currentPeopleProposals(people, model)).length, 1);
});

test('publisher proposals keep an existing website and skip an address in the list', () => {
  const link = { path: 'link', value: 'https://default.example' };
  const alternate = { path: 'atom_links/-', value: { href: 'https://alt.example', rel: 'alternate' } };
  const sent = { link: 'https://existing.example', atom_links: [{ ...alternate.value, _cid: 1 }] };
  assert.equal(applyProposals(sent, [link, alternate], addCids), sent);
});

test('one Undo restores an absent proposal field', () => {
  const earlier = { persons: [{ _cid: 'p1', name: 'Ann' }] };
  const next = applyProposals(earlier, [{ path: 'persons/p1/href', value: 'https://ann.example' }], addCids);
  const history = makeHistory();
  history.record(earlier, null);
  const restored = history.undo(next);
  assert.deepEqual(restored, earlier);
  assert.equal(Object.hasOwn(restored.persons[0], 'href'), false);
});

test('the summary of a credit, a track and a live item names From People', () => {
  const model = {
    persons: [{ _cid: 'p1' }],
    items: [{ _cid: 't1', persons: [{ _cid: 'p2' }] }, { _cid: 't2', persons: [] }],
    live_items: [{ _cid: 'l1', item: { persons: [{ _cid: 'p3' }] } }],
  };
  const proposals = flatProposals(proposalsWithCids([{ person_id: 1, name: 'Ann', proposals: [
    { kind: 'href', path: 'persons/0/href', value: 'https://ann.example' },
    { kind: 'npub', path: 'items/0/persons/0/npub', value: 'npub1ann' },
    { kind: 'href', path: 'live_items/0/item/persons/0/href', value: 'https://ann.example' },
  ] }], model));
  const message = 'ADR 0280 item 2: a closed entry with a proposal names From People. Use proposalUnder and fromPeopleSummary.';
  assert.equal(fromPeopleSummary('artist · music', !!proposalAt('persons/p1/href', proposals)), 'artist · music · From People', message);
  assert.equal(fromPeopleSummary('Song', proposalUnder('items/t1/', proposals)), 'Song · From People', message);
  assert.equal(fromPeopleSummary('Other', proposalUnder('items/t2/', proposals)), 'Other', message);
  assert.equal(fromPeopleSummary('Show', proposalUnder('live_items/l1/', proposals)), 'Show · From People', message);
});

test('changed-place paths mark fields, summaries, and removed lists', () => {
  const sent = { persons: [{ _cid: 'credit-a' }, { _cid: 'credit-b' }], items: [{ _cid: 'track-a', persons: [{ _cid: 'track-credit' }] }] };
  const places = changedPlacesWithCids({
    fields: ['title', 'persons/1/href', 'items/0/persons/0/name'],
    new_entries: ['persons/0'],
    removed_from: ['persons', 'items/0/persons', 'items'],
  }, sent);
  const moved = { ...sent, persons: [...sent.persons].reverse() };
  const message = 'ADR 0280 items 12 to 14: use changed-place paths from the sent model. Keep each mark on its entry.';
  assert.deepEqual(places.fields, ['title', 'persons/credit-b/href', 'items/track-a/persons/track-credit/name'], message);
  assert.equal(isChangedField('persons/credit-b/href', places), true, message);
  assert.equal(isChangedField('persons/credit-a/href', places), false, message);
  assert.equal(isChangedEntry('persons/credit-a', places), true, message);
  assert.equal(isChangedEntry('items/track-a/persons/track-credit', places), true, message);
  assert.equal(isChangedEntry('items/track-a', places), true, message);
  assert.equal(isChangedList('items/track-a/persons', places), true, message);
  assert.equal(isChangedList('persons', places), true, message);
  assert.equal(isChangedList('items/track-a', places), false, message);
  assert.equal(moved.persons[0]._cid, 'credit-b');
  assert.equal(isChangedField(`persons/${moved.persons[0]._cid}/href`, places), true, message);
});

test('a closed entry shows the pencil when only a list below it lost an entry', () => {
  const places = { fields: [], new_entries: [], removed_from: ['items/track-a/persons'] };
  const message = 'ADR 0280 item 13: a closed track with a removed credit must show the pencil in its summary line. Make isChangedEntry in people.js read removed_from below the entry.';
  assert.equal(isChangedEntry('items/track-a', places), true, message);
  assert.equal(isChangedEntry('items/track-b', places), false, message);
  assert.equal(isChangedEntry('items/track-a/persons', places), false, message);
});

test('correction check boxes use cached places and retain a cleared feed', async () => {
  const { cachedCorrectionRows } = await import('../ui/people.js');
  const { readFileSync } = await import('node:fs');
  const people = shownSource('peoplepages.js');
  const start = people.indexOf('function CorrectForm(');
  const form = people.slice(start, people.indexOf('// ---- The panels of a review', start));
  const message = 'ADR 0375 item 32. Give the cached rows to the correction check boxes in CorrectForm.';
  assert.match(form, /const rows = cachedCorrectionRows\(possible, fields, choicesByFeed, person.name\)/, message);
  assert.match(form, /<\$\{FeedChecks\} rows=\$\{rows\} setRows=\$\{\(next\) => setChoicesByFeed/, message);
  const possible = { feeds: [{ feed_id: 7, title: 'Release', changes: [
    { kind: 'picture', places: [{ kind: 'channel' }] },
    { kind: 'website', places: [{ kind: 'item', number: 2, title: 'Track' }] },
  ] }] };
  const choices = { 7: false };
  assert.deepEqual(cachedCorrectionRows(possible, {}, choices), []);
  assert.deepEqual(cachedCorrectionRows(possible, { website: true }, choices), [
    { id: 7, title: 'Release', checked: false, lines: ['Track 2 "Track": put their website'] },
  ]);
});
