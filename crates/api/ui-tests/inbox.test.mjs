import { test } from 'node:test';
import assert from 'node:assert/strict';
import { inboxView, claimLine, acceptSheet, acceptanceBody, reviewFeedCount, reviewLabel, nostrSheet, releaseLinkState } from '../ui/inbox.js';
import { readFileSync } from 'node:fs';
import { leftPanel } from '../ui/shell.js';

const link = (id, can_accept = true) => ({
  key: { kind: 'page_lists_release', page_guid: `page-${id}`, release_guid: `release-${id}` },
  page: { id, title: 'Artist' }, release: { id: null, title: 'Album' },
  roles: ['artist', 'hosting'], sentence: 'Album names Artist.', summary: 'Album',
  link: { label: 'Claim', help_text: 'Only one feed names the other. The link waits for the other feed.', marker: 'hollow_with_claim',
    role_text: 'Artist · Publisher', state_text: 'claim', row_text: 'Artist · Publisher · claim' },
  relation: 'own', facts: [], proof: 'Its hosted file names your page.',
  accept_text: 'No payment changes.', decline_text: 'Studio writes nothing.',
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
  assert.equal(inboxView({ to_confirm: [link(1)] }).groups[0].acceptAll, null);
  const view = inboxView({ to_confirm: [link(1), link(2)] });
  assert.equal(view.empty, null);
  assert.equal(view.groups[0].acceptAll, 'Accept All 2…');
  assert.equal(view.rows[0].summary, link(1).summary);
});

test('the Inbox groups use the core relation and hide empty groups', () => {
  const own = link(1);
  const known = { ...link(2), relation: 'known', facts: ['Credits Ann from your People list'] };
  const stranger = { ...link(3), relation: 'stranger', facts: ['Feed on outside.example. You have no feed on that host.'] };
  const view = inboxView({ to_confirm: [own, known, stranger] });
  assert.deepEqual(view.groups.map((group) => group.relation), ['stranger', 'known', 'own']);
  assert.deepEqual(view.groups.map((group) => group.heading), [
    'From feeds you do not know · 1', 'From feeds you know · 1', 'Between your own feeds · 1',
  ]);
  assert.deepEqual(view.groups.map((group) => group.foldOpen), [true, false, false]);
  assert.equal(view.groups[0].warning, 'Check each fact before you accept.');
  for (const group of view.groups) {
    const source = [own, known, stranger].find((row) => row.relation === group.relation);
    assert.deepEqual(group.rows[0].facts, source.facts);
    assert.equal(group.rows[0].proof, source.proof);
    assert.equal(group.rows[0].accept_text, source.accept_text);
    assert.equal(group.rows[0].decline_text, source.decline_text);
  }
  assert.deepEqual(inboxView({ to_confirm: [known] }).groups.map((group) => group.relation), ['known']);
  assert.deepEqual(inboxView({}).groups, []);
});

test('the fold Declined gives its count in the title and does not show with no row', () => {
  const declined = [1, 2].map((id) => ({ ...link(id), cause: 'Declined' }));
  const view = inboxView({ not_shown: declined });
  assert.equal(view.declinedTitle, 'Declined: 2');
  assert.deepEqual(view.declined, declined);
  assert.equal(inboxView({ not_shown: [] }).declinedTitle, null);
  assert.equal(inboxView({}).declinedTitle, null);
});

test('Accept All includes only eligible own rows, even with other groups', () => {
  const rows = [link(1), link(2), link(3, false),
    ...[4, 5].map((id) => ({ ...link(id), relation: 'known' })),
    ...[6, 7].map((id) => ({ ...link(id), relation: 'stranger' }))];
  const groups = inboxView({ to_confirm: rows }).groups;
  assert.deepEqual(groups.map((group) => group.acceptAll), [null, null, 'Accept All 2…']);
  const sheet = acceptSheet(groups[2].accepted, true);
  assert.equal(sheet.title, 'Accept 2 Links');
  assert.deepEqual(sheet.links.map((row) => row.key), [link(1).key, link(2).key]);
  const blocked = inboxView({ to_confirm: [link(1, false), link(2, false)] }).groups[0];
  assert.equal(blocked.acceptAll, 'Accept All 0…');
  assert.equal(blocked.accepted.length, 0);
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
    assert.equal(line.lead, 'Album · Label');
    assert.equal(line.state, 'claim');
    assert.equal(line.help, words.help_text);
  }
  const fix = 'musicindex ADR 0080 R-WORD-1. Join only the words present in claimLine.';
  for (const [role, expected] of [['Label', 'Label · claim'], ['', 'claim']]) {
    const line = claimLine({ ...row, summary: '', link: { ...words, role_text: role } });
    assert.equal(line.lead + line.separator + line.state, expected, fix);
  }
  assert.equal(claimLine({ ...row, link: null }), null);
});

test('a blocked row keeps the core cause and has no Accept', () => {
  const view = inboxView({ to_confirm: [link(1), link(2, false)] });
  assert.equal(view.rows[1].accept, false);
  assert.equal(view.rows[1].blocked_by, link(2, false).blocked_by);
  assert.equal(view.groups[0].accepted.length, 1);
  assert.equal(view.groups[0].acceptAll, 'Accept All 1…');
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
  // One own page lists two own releases: Accept changes the two releases.
  const listed = [11, 12].map((id) => ({ ...link(1), release: { id, title: 'Album' },
    key: { ...link(1).key, kind: 'release_names_page', release_guid: `release-${id}` } }));
  assert.equal(reviewFeedCount(listed), 2);
  assert.equal(reviewLabel(1), 'Review in 1 Feed');
  assert.equal(reviewLabel(2), 'Review in 2 Feeds');
});

const personLink = (kind) => ({ ...link(1), roles: [], release: { id: 21, title: 'Album' },
  page: { id: null, title: 'Ann' }, key: { kind, page_guid: 'person', release_guid: 'release' },
  summary: 'Person feed → your release · credit', link: { ...link(1).link, role_text: null } });

test('a claim of a person feed has a person dot, no role and one feed to review (ADR 0335 item 13)', () => {
  const message = 'ADR 0335 item 13: fix the person kinds in crates/api/ui/inbox.js.';
  const claim = personLink('credit_names_person');
  const view = inboxView({ to_confirm: [claim], waiting_for_them: [personLink('person_lists_release')] });
  assert.equal(view.rows[0].accept, true, message);
  assert.equal(view.rows[0].line.dot, 'person hollow', message);
  assert.equal(view.rows[0].line.lead, claim.summary, message);
  assert.equal(view.rows[0].line.state, 'claim', message);
  assert.equal(view.waiting[0].line.dot, 'person hollow', message);
  const sheet = acceptSheet([claim]);
  assert.deepEqual(sheet.links[0].choices, [], message);
  assert.deepEqual(acceptanceBody(sheet.links).links, [{ key: claim.key, roles: [] }], message);
  // Accept writes the release, and two claims for one release give one feed.
  assert.equal(reviewFeedCount([claim, { ...claim, key: { ...claim.key, page_guid: 'other' } }]), 1, message);
});

test('outgoing rows have request dates and the confirmed fold count', () => {
  assert.equal(inboxView({}).showWaiting, false);
  const data = { waiting_for_them: [{ ...link(1), requested_at: 123, requested_way: 'Email' }, link(2)],
    confirmed: [{ ...link(3), confirmed_at: 456 }] };
  const view = inboxView(data);
  assert.equal(view.showWaiting, true);
  assert.equal(view.waiting[0].asked, `Asked by Email on ${new Date(123000).toLocaleString([], { dateStyle: 'medium', timeStyle: 'short' })}`);
  assert.equal(view.waiting[1].asked, null);
  assert.equal(view.confirmedTitle, 'Confirmed: 1');
  assert.equal(view.confirmed[0].confirmed, `Confirmed on ${new Date(456000).toLocaleString([], { dateStyle: 'medium', timeStyle: 'short' })}`);
  assert.equal(view.waiting[0].sentence, data.waiting_for_them[0].sentence);
});

test('the Nostr sheet permits the first send and waits seven days before another send', () => {
  assert.equal(nostrSheet({ nostr: { requested_at: null, can_send_at: null } }, 100).button, 'Send the Request');
  const way = { nostr: { requested_at: 100, can_send_at: 604900 } };
  const waiting = nostrSheet(way, 604899);
  assert.equal(waiting.button, null);
  assert.equal(waiting.sent, `Sent on ${new Date(100000).toLocaleString([], { dateStyle: 'medium', timeStyle: 'short' })}. You can send again on ${new Date(604900000).toLocaleString([], { dateStyle: 'medium', timeStyle: 'short' })}.`);
  assert.equal(nostrSheet(way, 604900).button, 'Send Again');
  assert.equal(nostrSheet(way, 604900).sent, null);
});

test('an outside release row has three states (ADR 0383 item 73)', () => {
  const message = 'ADR 0383 item 73 and ADR 0386 item 22: show the state of the stored release_names_page link. Fix releaseLinkState.';
  const stored = (release_guid, extra = {}) => ({
    key: { kind: 'release_names_page', page_guid: 'page', release_guid }, ...extra,
  });
  const data = {
    waiting_for_them: [stored('new'), stored('asked', { requested_at: 100, requested_way: 'Email' }),
      { key: { kind: 'page_lists_release', page_guid: 'page', release_guid: 'other-side' } }],
    confirmed: [stored('done', { confirmed_at: 100 })],
  };
  assert.equal(releaseLinkState(data, 'page', 'none'), null, message);
  assert.equal(releaseLinkState(data, 'page', 'other-side'), null, message);
  assert.equal(releaseLinkState(data, 'another', 'new'), null, message);
  assert.equal(releaseLinkState(null, 'page', 'new'), null, message);
  const waiting = releaseLinkState(data, 'page', 'new');
  assert.deepEqual([waiting.lines, waiting.canAsk], [['Waiting for the owner'], true], message);
  const asked = releaseLinkState(data, 'page', 'asked');
  assert.equal(asked.lines.length, 2, message);
  assert.match(asked.lines[1], /^Asked by Email on ./, message);
  assert.equal(asked.link, data.waiting_for_them[1], message);
  const done = releaseLinkState(data, 'page', 'done');
  assert.equal(done.canAsk, false, message);
  assert.match(done.lines[0], /^Confirmed on ./, message);
});

test('the Inbox and the artist page use one Ask to Confirm sheet (ADR 0383 item 73)', () => {
  const message = 'ADR 0383 item 73: open the sheet of the Inbox through useAskConfirm. Fix InboxPage and PublisherPage.';
  const inbox = readFileSync(new URL('../ui/inboxpage.js', import.meta.url), 'utf8');
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  assert.match(inbox, /const asker = useAskConfirm\(action, onData\)/, message);
  assert.match(editor, /const asker = useAskConfirm\(askAction, nav.setInbox\)/, message);
  assert.equal(inbox.match(/<\$\{AskConfirmSheet\}/g).length, 1, message);
});
