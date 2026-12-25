import { test } from 'node:test';
import assert from 'node:assert/strict';
import { deleteChoices, deleteButtonEnabled, deleteWrite, refusedDelete, retireSteps, retireCheckedLine, retireHeadLine, leftoverLine, operationNote, domainLine, DELETE_POINTS, deletePoints, retireBlockShown, deletedNotice, manualDeleteView, retireCheckWindow, deleteFileList, DELETE_SHEET_TITLE, DELETE_CONFIRM_LABEL } from '../ui/feeddelete.js';
import { readFileSync } from 'node:fs';

test('the choice sheet gives the goals and hides a redundant retire row (ADR 0300 items 1 to 3)', () => {
  const fix = 'ADR 0300 items 1 to 3: fix DELETE_CHOICES and deleteChoices in crates/api/ui/feeddelete.js.';
  const all = deleteChoices({ removal_done: true });
  assert.deepEqual(all.map(({ action, title, text, destructive }) => [action, title, text, destructive]), [
    ['move', 'Move the feed to a different file host', 'Apps and Music Index follow. Nothing is lost.', false],
    ['retire', 'Take the feed out of the apps', 'The file stays. You can stop this later.', false],
    ['delete', 'Delete the feed', 'The feed stops working in each app.', true],
  ], fix);
  assert.deepEqual(deleteChoices({ removal_done: true, hosted_hides: true }).map(({ action }) => action), ['move', 'delete'], fix);
  assert.ok(all.every((choice) => !('recommended' in choice)), `ADR 0131 item 1: no row has a tag. ${fix}`);
  assert.deepEqual(deleteChoices({ removal_done: false, hosted_hides: true }).map(({ action }) => action), ['move'], fix);
  for (const value of [null, { removal_done: false }, ...[
    'not_yet', 'held_with_other_guid', 'not_known_failed', 'not_known_no_guid', 'not_read',
  ].map((answer) => ({ removal_done: false, removal: { answer } }))]) {
    assert.deepEqual(deleteChoices(value).map(({ action }) => action), ['move', 'retire'], fix);
  }
});

test('ADR 0293 item 35 gives hand-delete text and only the core address list', () => {
  const view = manualDeleteView('Bandzoogle', ['https://site.example/feed.xml']);
  assert.deepEqual(view, {
    text: 'Delete these files by hand on Bandzoogle.',
    addresses: ['https://site.example/feed.xml'],
  }, 'ADR 0293 item 35: render the host and the core address list. Fix manualDeleteView in feeddelete.js.');
  assert.equal(manualDeleteView('Bandzoogle', ['https://site.example/a.mp3'], true).text,
    'These files are still on Bandzoogle. Delete them by hand, then select I Deleted These Files again.',
    'ADR 0293 item 35: after the check, say that the listed files still answer. Fix manualDeleteView in feeddelete.js.');
});

test('the domain line gives the words of ADR 0131 items 15 and 16 or null', () => {
  assert.deepEqual(domainLine('music.example', true), {
    title: 'Keep the domain music.example.',
    text: 'If it expires, its new owner can publish a feed with the same GUID and collect the payments that apps still send to it.',
  }, 'ADR 0131 item 16: a feed with a done delete has these words. Fix domainLine in crates/api/ui/feeddelete.js.');
  assert.deepEqual(domainLine('music.example'), {
    title: 'Keep the domain music.example.',
    text: 'If it expires, its new owner can take over this feed and its payments.',
  }, 'ADR 0131 item 15: the domain line has these words. Fix domainLine in crates/api/ui/feeddelete.js.');
  for (const value of [null, undefined, '']) {
    assert.equal(domainLine(value), null,
      'ADR 0131 item 18: a feed with no host has no domain line. Fix domainLine in crates/api/ui/feeddelete.js.');
  }
});

test('the last sheet gives the three state points of ADR 0131 item 10', () => {
  assert.deepEqual(DELETE_POINTS, [
    { mark: '✓', text: 'Music Index does not hold this feed' },
    { mark: '✓', text: 'Studio keeps a copy of the feed' },
    { mark: '↺', text: 'You can put the file back later with', button: 'Put the File Back', after: 'on this feed' },
  ], 'ADR 0131 item 10: three state points. Fix DELETE_POINTS in crates/api/ui/feeddelete.js.');
  assert.deepEqual(deletePoints(false), DELETE_POINTS);
  assert.deepEqual(deletePoints(true), DELETE_POINTS.slice(1), 'ADR 0200 item 6: a failed check says nothing about Music Index. Fix deletePoints in crates/api/ui/feeddelete.js.');
});

test('ADR 0300 items 4, 10 and 11 give the final sheet and the pre-write steps', () => {
  assert.equal(DELETE_SHEET_TITLE, 'Delete the Feed', 'ADR 0300 item 4: use the final sheet title in feeddelete.js.');
  assert.equal(DELETE_CONFIRM_LABEL, 'Delete the Feed', 'ADR 0300 item 4: use the final button label in feeddelete.js.');
  const steps = retireSteps(state({ ask: 'draft_only' }));
  assert.equal(steps[0].done, false, 'ADR 0300 item 10: do not mark the draft as written. Fix retireSteps.');
  assert.equal(steps[0].text, 'Not written yet.', 'ADR 0300 item 10: show the pre-write text. Fix retireSteps.');
  assert.deepEqual(steps[0].buttons, ['Stop Retiring', 'Review'], 'ADR 0300 item 11: put Review last. Fix retireSteps.');
  assert.equal(steps[0].button, 'Review', 'ADR 0300 item 11: make Review the primary action. Fix retireSteps.');
  assert.equal(steps[1].text, 'Waits for step 1.', 'ADR 0300 item 10: name the step dependency. Fix retireSteps.');
  assert.equal(steps[2].title, 'Delete the feed', 'ADR 0300 item 4: use the final step title. Fix retireSteps.');
  assert.equal(retireSteps(state({ removal_done: true }))[2].button, 'Delete the Feed', 'ADR 0300 item 4: use the final button label. Fix retireSteps.');
});

test('ADR 0300 items 12 and 13 give the written states and head lines', () => {
  const at = new Date(2026, 10, 26, 11, 6, 23).getTime() / 1000;
  const written = retireSteps(state({ ask: 'written', hide_written_at: at, hide_podping: true }));
  assert.equal(written[0].done, true, 'ADR 0300 item 12: mark the written step done. Fix retireSteps.');
  assert.equal(written[0].text.replace('\u202f', ' '), 'Written at 11:06:23 AM, with a podping.', 'ADR 0300 item 12: show the write time and podping. Fix retireSteps.');
  assert.equal(retireSteps(state({ ask: 'written', hide_written_at: at }))[0].text.replace('\u202f', ' '), 'Written at 11:06:23 AM.', 'ADR 0300 item 12: omit the podping phrase when none went out. Fix retireSteps.');
  assert.equal(retireHeadLine(state({ ask: 'written_cleared' })), 'Review and write to stop.', 'ADR 0300 item 13: give the stop head line. Fix retireHeadLine.');
  assert.equal(retireHeadLine(state({ ask: 'draft_only' })), 'Review and write to start.', 'ADR 0300 item 10: give the start head line. Fix retireHeadLine.');
  assert.equal(retireHeadLine(state({ removal_done: true })), 'Ready to delete the file', 'ADR 0299 item 109: give the head line after the removal. Fix retireHeadLine.');
  assert.equal(retireHeadLine(state()), 'Waiting for Music Index', 'ADR 0299 item 109: give the head line while Music Index holds the feed. Fix retireHeadLine.');
  assert.equal(retireSteps(state({ ask: 'written' }))[0].text, 'Written.', 'ADR 0300 item 12 (task 284 choice): with no write time, step 1 says "Written." Fix askLine in feeddelete.js.');
  assert.match(retireSteps(state({ ask: 'written', removal: { answer: 'not_known_failed', address: 'https://a.example/x' } }))[1].text, /Studio could not read https:\/\/a\.example\/x\. Studio cannot check Podcast Index\.$/, 'ADR 0300 item 14: keep the answer of the last check in step 2. Fix removalLine in feeddelete.js.');
});

test('ADR 0300 items 14 to 16 give the automatic check window', () => {
  assert.deepEqual(retireCheckWindow(1000, 1010, false), { nextCheckAt: 1030 }, 'ADR 0300 item 15: check at 30 second intervals. Fix retireCheckWindow.');
  assert.deepEqual(retireCheckWindow(1000, 1030, false), { nextCheckAt: 1060 }, 'ADR 0300 item 15: return the next check time. Fix retireCheckWindow.');
  for (const args of [[1000, 1600, false], [1000, 1010, true]]) assert.equal(retireCheckWindow(...args), null, 'ADR 0300 items 15 and 16: stop after ten minutes or removal. Fix retireCheckWindow.');
  const inWindow = retireSteps(state({ hide_written_at: 1000 }), '11:06:23', 1010)[1];
  assert.match(inWindow.text, /^Music Index reads the feed after the podping\. Studio checks again by itself for 10 minutes\. Studio cannot check Podcast Index\.$/, 'ADR 0300 item 14: show the check guidance. Fix retireSteps.');
  assert.equal(inWindow.note, 'Checked at 11:06:23', 'ADR 0300 item 14: show the checked time. Fix retireSteps.');
  assert.match(retireSteps(state({ hide_written_at: 1000 }), '11:06:23', 1600)[1].text, /^Music Index reads the feed after the podping\./, 'ADR 0300 item 16: remove automatic check guidance after ten minutes. Fix retireSteps.');
});

test('ADR 0300 items 18 and 19 give file rows and selection controls', () => {
  const candidates = [
    { id: 'host-a:audio.mp3', type: 'audio', size: 10, path: 'audio.mp3' },
    { id: 'host-a:cover.jpg', type: 'image', size: 20, path: 'cover.jpg' },
    { id: 'host-a:other.bin', type: 'other', size: 30, path: 'other.bin' },
  ];
  const view = deleteFileList(candidates, [candidates[0].id, candidates[2].id]);
  assert.deepEqual(view.rows.map(({ check }) => check), ['on', 'off', 'on'], 'ADR 0300 item 18: show each selected row. Fix deleteFileList.');
  assert.equal(view.checkbox, 'mixed', 'ADR 0300 item 19: show a mixed master check box. Fix deleteFileList.');
  assert.equal(view.selectAllLabel, 'Select All', 'ADR 0300 item 18: label Select All. Fix deleteFileList.');
  assert.equal(view.deselectAllLabel, 'Deselect All', 'ADR 0300 item 18: label Deselect All. Fix deleteFileList.');
  assert.deepEqual(view.selectAll, candidates.map(({ id }) => id), 'ADR 0300 item 18: expose all candidate IDs. Fix deleteFileList.');
  assert.deepEqual(view.deselectAll, [], 'ADR 0300 item 18: expose the empty selection. Fix deleteFileList.');
  assert.deepEqual(view.files, [candidates[0].id, candidates[2].id], 'ADR 0300 item 18: give the selected files to the route. Fix deleteFileList.');
});

test('editor.js has no loss list and uses DomainLine in the four places', () => {
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  assert.ok(!editor.includes('You lose these things'),
    'ADR 0131 item 10: the list of losses is gone. Remove it from FeedDelete in crates/api/ui/editor.js.');
  const place = (from, to) => {
    const start = editor.indexOf(from);
    assert.ok(start >= 0, `${from} is not in editor.js`);
    return editor.slice(start, editor.indexOf(to, start));
  };
  const where = {
    'the choice sheet': place('aria-labelledby="delete-host-title"', 'aria-labelledby="delete-feed-title"'),
    'the last sheet': place('aria-labelledby="delete-feed-title"', '</dialog>'),
    'the Retire block': place('<div class="retire-head">', '<dialog ref=${firstRef}'),
    'the move sheet': place('aria-labelledby="move-release-title"', '</dialog>'),
  };
  for (const [name, text] of Object.entries(where)) {
    if (name === 'the Retire block') continue;
    assert.ok(text.includes('<${DomainLine} domain=${feed.address_host}'),
      `ADR 0131 item 19: ${name} shows DomainLine. Add it in crates/api/ui/editor.js.`);
  }
  const section = place('function RetireAndRemove(', '// The action "Delete from File Host"');
  assert.ok(section.includes('<${DomainLine} domain=${feed.address_host}'),
    'ADR 0300 item 8: put the domain line in Retire and remove. Fix RetireAndRemove in crates/api/ui/editor.js.');
});

const state = (extra = {}) => ({
  ask: 'written', removal: { answer: 'not_yet' }, removal_done: false, delete: 'not_done', ...extra,
});

test('Walk 2026-11-26 finding 9: the Retire check line uses the given local time', () => {
  const fix = 'Walk 2026-11-26 finding 9: show the last check time. Fix retireCheckedLine in feeddelete.js.';
  assert.equal(retireCheckedLine('11:06:23'), 'Checked at 11:06:23', fix);
  assert.equal(retireCheckedLine('01:06:23 PM'), 'Checked at 01:06:23 PM', fix);
  for (const time of [undefined, null, '']) assert.equal(retireCheckedLine(time), null, fix);
});

test('retire steps show the state of each step', () => {
  const steps = retireSteps(state({ removal: { answer: 'removed' }, removal_done: true, delete: 'done' }));
  assert.deepEqual(steps.map(({ done }) => done), [true, true, true]);
  assert.match(steps[1].text, / Music Index does not hold this feed\. /, 'ADR 0300 item 14: step 2 keeps the answer of the last check. Fix removalLine in crates/api/ui/feeddelete.js.');
  assert.equal(steps[2].button, null);
});

test('step three has no button before removal and offers Delete the File after removal', () => {
  assert.equal(retireSteps(state())[2].button, null,
    'ADR 0200 item 5: step 3 has no button before removal_done. Fix retireSteps in crates/api/ui/feeddelete.js.');
  assert.equal(retireSteps(state({ removal: { answer: 'removed' }, removal_done: true }))[2].button, 'Delete the Feed');
});

test('step three has no button when Music Index holds a replaced GUID', () => {
  const result = retireSteps(state({ removal: { answer: 'held_with_other_guid', new_guid: 'new-guid' } }));
  assert.match(result[1].text, / Music Index holds this feed with a different GUID\. /, 'ADR 0300 item 14: step 2 keeps the answer of the last check. Fix removalLine in crates/api/ui/feeddelete.js.');
  assert.equal(result[2].button, null,
    'ADR 0200 items 3 and 5: a GUID that Music Index replaced gives no delete. Fix retireSteps in crates/api/ui/feeddelete.js.');
});

test('the first sheet reads retire state when it opens and maps deleteChoices', () => {
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  assert.ok(editor.includes('api(`/feeds/${feed.id}/retire/state`, { method: \'POST\' })'),
    'ADR 0200 item 4: the sheet reads the retire state when it opens. Fix FeedDelete in crates/api/ui/editor.js.');
  assert.ok(editor.includes('${deleteChoices(deleteState).map('),
    'ADR 0200 item 4: the sheet maps deleteChoices. Fix FeedDelete in crates/api/ui/editor.js.');
});

test('the final button waits for an exact, nonempty confirmation', () => {
  assert.equal(deleteButtonEnabled('Album', 'Album'), true);
  assert.equal(deleteButtonEnabled('Album', 'album'), false);
  assert.equal(deleteButtonEnabled('Album', 'Album '), false);
  assert.equal(deleteButtonEnabled('', ''), false);
  assert.equal(deleteButtonEnabled(null, ''), false);
});

test('operationNote marks only the row of the feed file', () => {
  assert.equal(operationNote({ kind: 'delete', deletes_feed_file: true }), 'This write deletes the feed file.');
  assert.equal(operationNote({ kind: 'delete', deletes_feed_file: false }), 'Studio deletes it after the feed is written.');
  assert.equal(operationNote({ kind: 'upload', deletes_feed_file: false }), 'The feed uses this file.');
});

test('ADR 0198 item 12 gives a destructive write for only deletions', () => {
  assert.deepEqual(deleteWrite({ changed: false, operations: [{ kind: 'delete', deletes_feed_file: false }] }), {
    label: 'Delete 1 File', destructive: true, cancel: null,
  }, 'ADR 0198 item 12: name one file. Fix deleteWrite in crates/api/ui/feeddelete.js.');
  assert.equal(deleteWrite({ changed: false, operations: Array.from({ length: 3 }, () => ({ kind: 'delete', deletes_feed_file: false })) }).label,
    'Delete 3 Files', 'ADR 0198 item 12: count delete operations. Fix deleteWrite in crates/api/ui/feeddelete.js.');
  for (const diff of [
    { operations: [{ kind: 'delete' }], changed: true },
    { changed: false, operations: [{ kind: 'delete' }], feed_move: {} },
    { changed: false, operations: [{ kind: 'upload' }, { kind: 'delete' }] },
    { changed: false, operations: [] },
  ]) assert.equal(deleteWrite(diff), null, 'ADR 0198 item 12: only unchanged feed deletions use this view. Fix deleteWrite in crates/api/ui/feeddelete.js.');
  assert.deepEqual(deleteWrite({ operations: [{ kind: 'delete', deletes_feed_file: true }] }), {
    label: 'Delete the Feed File', destructive: true, cancel: 'Cancel the Delete',
  }, 'ADR 0198 item 1: keep the feed delete review.');
  assert.equal(deleteWrite({ operations: [
    { kind: 'delete', deletes_feed_file: true },
    { kind: 'delete', deletes_feed_file: false },
    { kind: 'delete', deletes_feed_file: false },
  ] }).label, 'Delete 3 Files',
  'ADR 0198 item 1: count every delete operation when one marks the feed file.');
});

test('ADR 0036 item 13 refusedDelete gives warning rows', () => {
  assert.deepEqual(refusedDelete({ pointer: true }), {
    kind: 'Not deleted', tone: 'warning', text: 'Studio does not delete this file. It tells the apps the new address of the feed.',
  }, 'ADR 0036 item 13: name a refused pointer deletion. Fix refusedDelete in crates/api/ui/feeddelete.js.');
  assert.deepEqual(refusedDelete({ pointer: false, feed_titles: ['A', 'B'] }), {
    kind: 'Not deleted', tone: 'warning', text: 'Studio does not delete this file. These feeds use it: A, B',
  }, 'ADR 0036 item 13: name the feeds that use a file. Fix refusedDelete in crates/api/ui/feeddelete.js.');
});

test('ADR 0198 keeps the destructive review button first and guards the write', () => {
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  const deleteStart = editor.indexOf('${deletion && diff && hasWork && !addressesBlocked && !choosing && html`<button class="button destructive"');
  const cancel = editor.indexOf('deletion.cancel : reviewRemoveLabel(');
  const usual = editor.indexOf('${!deletion && diff && hasWork && !addressesBlocked && !choosing && html`<button class="button primary"');
  assert.ok(deleteStart >= 0 && cancel > deleteStart,
    'ADR 0198 items 2 and 3: put the guarded destructive delete before Cancel the Delete.');
  assert.ok(usual > cancel && editor.includes("'Write to the File Host'"),
    'ADR 0198 item 4: keep Write to the File Host in the guarded primary path.');
});

test('ADR 0303 item 19 puts the podping choice in the footer and refused deletes are warnings', () => {
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  const body = editor.slice(editor.indexOf('<div class="body">', editor.indexOf('function ReviewSheet')), editor.indexOf('<footer>', editor.indexOf('function ReviewSheet')));
  const footer = editor.slice(editor.indexOf('<footer>', editor.indexOf('function ReviewSheet')), editor.indexOf('</footer>', editor.indexOf('function ReviewSheet')));
  assert.ok(!body.includes('<${AnnounceChoice}') && !body.includes('<${AnnounceFooterChoice}'),
    'ADR 0303 item 19: the body of the review sheet has no check box of the announcement. Fix ReviewSheet in crates/api/ui/editor.js.');
  assert.ok(!editor.includes('AnnounceLines') && !editor.includes('announce-lines'),
    'ADR 0303 item 19: the review sheet has no row Announce. Remove it from crates/api/ui/editor.js.');
  assert.ok(footer.includes('skip=${announceSkipLine(diff, manualHost)}'),
    'ADR 0303 item 19: the footer gives the cause of no podping in the position of the check box. Fix ReviewSheet in crates/api/ui/editor.js.');
  assert.ok(footer.includes('<${AnnounceFooterChoice}') && editor.includes('<span>${ANNOUNCE_FOOTER_LABEL}</span>'),
    'ADR 0303 item 19: put the labeled choice in the footer. Fix ReviewSheet in crates/api/ui/editor.js.');
  const blocked = editor.slice(editor.indexOf('function BlockedDeleteRow'), editor.indexOf('// Each host operation', editor.indexOf('function BlockedDeleteRow')));
  assert.ok(blocked.includes('role="status"') && !blocked.includes('role="alert"') && !blocked.includes('class="host-op-row error"'),
    'ADR 0036 item 13: refused deletion is a warning status row. Fix BlockedDeleteRow in crates/api/ui/editor.js.');
});

test('ADR 0285 item 2 and ADR 0299 item 95 hide Delete from File Host for a new feed and during a retire', () => {
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  assert.ok(editor.includes('showDeleteAction = !neverWritten(feed) && feed.connector_id != null && !feed.host_deleted && !retiring && !activeRetire'),
    'ADR 0285 item 2 and ADR 0299 item 95: hide Delete from File Host for a new feed and during a retire. Fix FeedDelete in crates/api/ui/editor.js.');
  assert.ok(editor.includes('!feed.host_deleted && candidates.length > 0'),
    'ADR 0198 item 7: hide the linked page picker after the delete.');
  assert.ok(editor.includes('!feed.host_deleted && candidates.length === 0'),
    'ADR 0198 item 7: hide the linked page hint after the delete.');
  const picker = editor.indexOf('${!feed.host_deleted && candidates.length > 0 && html`<div class="field">');
  const link = editor.indexOf('>Link to This Page</button>', picker);
  assert.ok(picker >= 0 && link > picker,
    'ADR 0198 item 7: put Link to This Page inside the host_deleted guard.');
});

test('ADR 0198 reads the retire state again after a write', () => {
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  assert.ok(editor.includes('}, [retiring, feed.id, written]);') && editor.includes('feed.last_version') && editor.includes('feed.host_deleted}`'),
    'ADR 0198 item 6: the Retire block must read its state again after a write. Add the version of the feed and host_deleted to the dependencies of the retire state effect in FeedDelete.');
  assert.ok(editor.includes('if (request === retireRequest.current) showRetire(state);'),
    'ADR 0198 item 6: a late answer must not show the state before the write. Set the retire state only from the answer of the last request.');
  assert.ok(editor.includes("row.button === 'Check Again' && html`<button class=\"button\" type=\"button\" disabled=${action.busy} onClick=${loadRetire}>${row.button}</button>`") && !editor.includes('setRetire(await api('),
    'ADR 0299 item 109: Check Again must use loadRetire on step 2. Do not set the retire state directly from an API answer.');
});

test('a leftover copy shows the row of the delete and the line of ADR 0228 item 20', () => {
  const fix = 'Fix leftoverLine and deleteChoices in crates/api/ui/feeddelete.js.';
  const leftover = state({ removal: { answer: 'leftover_copy', index_url: 'https://other.example/a.xml' }, removal_done: true });
  assert.equal(leftoverLine(leftover), 'Music Index reads this feed from https://other.example/a.xml. This file is a leftover copy.',
    `ADR 0228 item 20: the sheet gives this text. ${fix}`);
  assert.deepEqual(deleteChoices(leftover).map(({ action }) => action), ['move', 'retire', 'delete'],
    `ADR 0228 item 20: a leftover copy has the delete row. ${fix}`);
  assert.equal(retireSteps(leftover)[2].button, 'Delete the Feed');
  for (const value of [null, state(), state({ removal: { answer: 'removed' }, removal_done: true })]) {
    assert.equal(leftoverLine(value), null, `ADR 0228 item 20: only a leftover copy has the line. ${fix}`);
  }
});

test('the first delete sheet does not show the error of an earlier try', () => {
  const source = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  assert.match(source, /dismissed\.current = errorNow\.current/,
    'ADR 0261 item 24: the open handler of FeedDelete must keep the error that is there when the first sheet opens. Restore it in crates/api/ui/editor.js.');
  assert.match(source, /error=\$\{action\.error === dismissed\.current \? null : action\.error\}/,
    'ADR 0261 item 24: the first sheet must hide the dismissed error. Restore it in crates/api/ui/editor.js.');
});

test('ADR 0261 items 25 and 26: the final sheet says that Music Index does not hold the feed', () => {
  const fix = 'Fix DELETE_POINTS in crates/api/ui/feeddelete.js. ADR 0300 item 3 gives the text of the delete row.';
  for (const text of [DELETE_POINTS[0].text]) {
    assert.match(text, /^Music Index does not hold this feed\.?$/,
      `ADR 0261 items 25 and 26: a plain 404 is not a removal by Music Index. ${fix}`);
  }
});

test('ADR 0299 item 109: the Retire block hides after delete and when ask is no', () => {
  const fix = 'Fix retireBlockShown in crates/api/ui/feeddelete.js and its use in crates/api/ui/editor.js.';
  assert.equal(retireBlockShown({ ask: 'no', delete: 'done' }), false, `ADR 0299 item 109: hide the block after delete. ${fix}`);
  assert.equal(retireBlockShown({ ask: 'no', delete: 'not_done' }), false, `ADR 0299 item 109: hide the block when ask is no. ${fix}`);
  assert.equal(retireBlockShown({ ask: 'written', delete: 'not_done' }), true, `ADR 0299 item 109: show an active retire. ${fix}`);
  assert.equal(retireBlockShown(null), false, `ADR 0299 item 109: wait for retire state. ${fix}`);
});

test('ADR 0299 item 124: a deleted feed notice offers only restore', () => {
  const fix = 'Fix deletedNotice in crates/api/ui/feeddelete.js and its use in OutsideNotices in crates/api/ui/app.js.';
  assert.deepEqual(deletedNotice({ host_deleted: true }), {
    text: 'The feed file of this release is deleted from its file host.',
    actions: ['restore'],
  }, `ADR 0299 item 124: the notice has only Put the File Back. ${fix}`);
  for (const feed of [{ host_deleted: false }, {}, null, undefined]) {
    assert.equal(deletedNotice(feed), null, `ADR 0231 item 1: a feed that is not deleted has no notice. ${fix}`);
  }
  const app = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  assert.match(app, /deletedNotice\(feed\)/, `ADR 0231 item 1: the head of the page must show the notice. ${fix}`);
});
