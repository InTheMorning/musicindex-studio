import { test } from 'node:test';
import assert from 'node:assert/strict';
import { inboxView, claimLine, acceptSheet, acceptanceBody, reviewFeedCount, reviewLabel, nostrSheet } from '../ui/inbox.js';
import { leftPanel } from '../ui/shell.js';

const link = (id, can_accept = true) => ({
  key: { kind: 'page_lists_release', page_guid: `page-${id}`, release_guid: `release-${id}` },
  page: { id, title: 'Artist' }, release: { id: null, title: 'Album' },
  roles: ['artist', 'hosting'], sentence: 'Album names Artist.', summary: 'Release',
  link: { label: 'Claim', help_text: 'Only one feed names the other. The link waits for the other feed.', marker: 'hollow_with_claim',
    role_text: 'Artist · Publisher', state_text: 'claim', row_text: 'Artist · Publisher · claim' },
  can_accept, blocked_by: can_accept ? null : 'This release already names Other Artist.',
});

test('the Inbox starts the bottom group and shows only a nonzero count', () => {
  const base = { view: { name: 'inbox' }, feeds: [], vaultOpen: true };
  const panel = leftPanel({ ...base, inboxCount: 3 });
  assert.deepEqual(panel.bottom.map((row) => row.label), ['Inbox', 'People', 'File hosts', 'Settings', 'Lock Studio']);
  assert.equal(panel.bottom[0].icon, 'inbox');
  assert.equal(panel.bottom[0].current, true);
  assert.equal(panel.bottom[0].count, 3);
  assert.equal(leftPanel({ ...base, inboxCount: 0 }).bottom[0].count, null);
});

test('the Inbox shows the empty text and offers Accept All only for two or more rows', () => {
  assert.equal(inboxView({ to_confirm: [] }).empty, 'No link waits for your side.');
  assert.equal(inboxView({ to_confirm: [link(1)] }).acceptAll, null);
  const view = inboxView({ to_confirm: [link(1), link(2)] });
  assert.equal(view.empty, null);
  assert.equal(view.acceptAll, 'Accept All 2…');
  assert.equal(view.rows[0].summary, link(1).summary);
});

test('a claim row of the label role gives the label Claim and the row text of the core (ADR 0333 item 7)', () => {
  const words = { label: 'Claim', help_text: 'Only one feed names the other. The link waits for the other feed.', marker: 'hollow_with_claim',
    role_text: 'Label', state_text: 'claim', row_text: 'Label · claim' };
  const row = { ...link(1), roles: ['label'], link: words };
  const view = inboxView({ to_confirm: [row], waiting_for_them: [row] });
  for (const line of [view.rows[0].line, view.waiting[0].line]) {
    assert.equal(line.label, 'Claim', 'ADR 0333 item 7: a claim row has the label "Claim" in its view model.');
    assert.equal(line.rowText, 'Label · claim', 'ADR 0333 item 7: the row text comes from the core.');
    assert.equal(line.dot, 'label hollow', 'ADR 0333 item 7: the dot is hollow, in the color of the role.');
    assert.equal(line.lead, 'Release · Label');
    assert.equal(line.state, 'claim');
    assert.equal(line.help, words.help_text);
  }
  assert.equal(claimLine({ ...row, link: null }), null);
});

test('a blocked row keeps the core cause and has no Accept', () => {
  const view = inboxView({ to_confirm: [link(1), link(2, false)] });
  assert.equal(view.rows[1].accept, false);
  assert.equal(view.rows[1].blocked_by, link(2, false).blocked_by);
  assert.equal(view.accepted.length, 1);
  assert.equal(view.acceptAll, 'Accept All 1…');
});

test('the sheet keeps selected roles and counts each changed feed once', () => {
  const one = acceptSheet([link(1)]);
  assert.equal(one.title, 'Accept the Link');
  assert.equal(acceptSheet([link(1), link(2)], true).title, 'Accept 2 Links');
  assert.deepEqual(one.links[0].choices.map((choice) => choice.label), ['Artist', 'Publisher']);
  one.links[0].choices[1].checked = false;
  assert.deepEqual(acceptanceBody(one.links).links[0], { key: link(1).key, roles: ['artist'] });
  one.links[0].choices[0].checked = false;
  assert.deepEqual(acceptanceBody(one.links).links[0].roles, []);
  assert.equal(reviewFeedCount([link(1), link(1), link(2)]), 2);
  assert.equal(reviewLabel(1), 'Review in 1 Feed');
  assert.equal(reviewLabel(2), 'Review in 2 Feeds');
});

test('outgoing rows have request dates and the confirmed fold count', () => {
  assert.equal(inboxView({}).showWaiting, false);
  const data = { waiting_for_them: [{ ...link(1), requested_at: 123, requested_way: 'Email' }, link(2)],
    confirmed: [{ ...link(3), confirmed_at: 456 }] };
  const view = inboxView(data);
  assert.equal(view.showWaiting, true);
  assert.equal(view.waiting[0].asked, `Asked by Email on ${new Date(123000).toLocaleString()}`);
  assert.equal(view.waiting[1].asked, null);
  assert.equal(view.confirmedTitle, 'Confirmed: 1');
  assert.equal(view.confirmed[0].confirmed, `Confirmed on ${new Date(456000).toLocaleString()}`);
  assert.equal(view.waiting[0].sentence, data.waiting_for_them[0].sentence);
});

test('the Nostr sheet permits the first send and waits seven days before another send', () => {
  assert.equal(nostrSheet({ nostr: { requested_at: null, can_send_at: null } }, 100).button, 'Send the Request');
  const way = { nostr: { requested_at: 100, can_send_at: 604900 } };
  const waiting = nostrSheet(way, 604899);
  assert.equal(waiting.button, null);
  assert.equal(waiting.sent, `Sent on ${new Date(100000).toLocaleString()}. You can send again on ${new Date(604900000).toLocaleString()}.`);
  assert.equal(nostrSheet(way, 604900).button, 'Send Again');
  assert.equal(nostrSheet(way, 604900).sent, null);
});
