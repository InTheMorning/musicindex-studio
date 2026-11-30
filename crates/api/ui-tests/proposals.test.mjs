import test from 'node:test';
import assert from 'node:assert/strict';
import { applyProposals, flatProposals, fromPeopleSummary, proposalAt, proposalUnder, proposalsWithCids } from '../ui/people.js';
import { makeHistory } from '../ui/undohistory.js';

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
    { path: 'persons/0/href', value: 'https://feed.example' },
    { path: 'items/1/persons/0/npub', value: 'npub1key' },
    { path: 'live_items/0/item/persons/0/href', value: 'https://live.example' },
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
