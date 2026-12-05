import test from 'node:test';
import assert from 'node:assert/strict';
import { pageStateView, makeRequestOrder } from '../ui/shell.js';
import { afterDiscard } from '../ui/people.js';
import { releaseChecklist } from '../ui/feedcheck.js';

const cases = [
  ['never_written', { draft_state: 'new', last_version: null, connector_id: 2 }, {}, null, 'normal', 'normal'],
  ['written', { draft_state: 'none', last_version: 1, connector_id: 2 }, { changed: true }, null, 'normal', 'normal'],
  ['read_only', { draft_state: 'none', last_version: 1, connector_id: null }, {}, 'read-only', 'normal', 'normal'],
  ['retiring', { draft_state: 'none', last_version: 1, connector_id: 2 }, { hidden: true }, null, 'normal', 'normal'],
  ['deleted', { draft_state: 'none', last_version: 1, connector_id: 2, host_deleted: true }, {}, 'deleted from its file host', 'restore', 'deleted'],
];

test('page state controls the head, Review and the checklist', () => {
  for (const [state, feed, draft, head, review, checklist] of cases) {
    const owner = `UI finding 86, ADR 0299 items 123 and 127: fix pageState in shell.js for ${state}.`;
    const view = pageStateView(feed, draft);
    assert.deepEqual(view, { state, head, review, checklist }, owner);
    if (state === 'deleted') {
      const result = releaseChecklist({ findings: [] }, { deleted: true });
      assert.equal(result.title, 'The feed file is deleted. Put the file back to check this release.', owner);
      assert.deepEqual(result.rows.map((row) => row.mark), ['none', 'none', 'none', 'none', 'none'], owner);
      assert.equal(result.feed.mark, 'none', owner);
    }
  }
});

test('discard of a new page and a Catalog change set return to a valid page', () => {
  const owner = 'UI finding 92: fix afterDiscard in people.js to return to the page or Overview.';
  assert.deepEqual(afterDiscard({ operation: { kind: 'catalog' } }, [], { name: 'feed', id: 8 }), { name: 'overview' }, owner);
  assert.deepEqual(afterDiscard({ operation: { kind: 'catalog' } }, [{ id: 8 }], { name: 'feed', id: 8 }), { name: 'feed', id: 8 }, owner);
  assert.deepEqual(afterDiscard({ operation: { kind: 'catalog' } }, [{ id: 8 }], { name: 'feed', id: 9 }), { name: 'overview' }, owner);
  assert.deepEqual(pageStateView({ draft_state: 'new', last_version: null, connector_id: 1 }, {}).state, 'never_written', owner);
});

test('a later request makes earlier load answers stale', () => {
  const owner = 'UI finding 92: accept only the last App.load request in shell.js.';
  const order = makeRequestOrder();
  const first = order.next();
  const second = order.next();
  assert.equal(order.isCurrent(first), false, owner);
  assert.equal(order.isCurrent(second), true, owner);
});
