// The check for a change from outside Studio (ADR 0259).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { addressDifferenceRows, checkingMark, reloadChecksIndex, outsideMark, outsideNotice, outsideWriterLine, newerStudioNotice, startNotice, startsNow, readOnlyHostNotice, indexNotice, releaseMusicIndexLink, musicIndexLineEmpty, moveNotice, moveAgainDelay, tagTime, writeNotice, writeNoticeMenu, writeWaitView, localTime, nextNoticeLoad, LATE_NOTICE_LOAD, WRITE_NOTICE_AGE, eachLimited, OUTSIDE_LIMIT, panelSet, stateMark, feedsToCheck, noticeCheck, notWrittenPages } from '../ui/outsidecheck.js';
import { pageSequence, tierError } from '../ui/pages.js';
import { INDEX_READ_AGAIN_MS } from '../ui/releasemove.js';

test('The write space waits only for an unconfirmed write with a podping', () => {
  const write = { written_at: 100, index_known_read: false, announcements: [{ state: 'sent' }] };
  const options = { loaded: false, dismissedAt: null };
  assert.equal(writeWaitView(null, options), null);
  assert.equal(writeWaitView({ ...write, index_known_read: true }, options), null);
  assert.equal(writeWaitView(write, { ...options, loaded: true }), null);
  assert.equal(writeWaitView(write, { ...options, dismissedAt: 100 }), null);
  assert.equal(writeWaitView({ ...write, announcements: [] }, options), null);
  assert.deepEqual(writeWaitView(write, options), {
    text: `Studio asks Music Index if it has your write of ${localTime(100)}. This can take a few seconds.`,
  });
  assert.deepEqual(writeWaitView(write, { ...options, dismissedAt: 99 }), writeWaitView(write, options));
});

test('A tile has a mark for a change and a move, and none for an index difference (ADR 0259 items 2, 3 and 5)', () => {
  assert.equal(outsideMark({ state: 'changed' }).text, 'Public feed differs');
  assert.equal(outsideMark({ state: 'moved' }).text, 'Moved to a new address');
  assert.equal(outsideMark({ state: 'moved' }).tone, 'warning');
  assert.equal(outsideMark({ state: null, index_url: 'https://x/a.xml' }), null);
  assert.equal(outsideMark(null), null);
});

test('The notice of a move names the address and has Keep This File Host (ADR 0259 items 3 and 4)', () => {
  const notice = outsideNotice({ state: 'moved', new_url: 'https://x/a.xml', connected: true });
  assert.equal(notice.address, 'https://x/a.xml');
  assert.equal(notice.keep, true);
  assert.equal(notice.difference, true);
  assert.equal(outsideNotice({ state: 'moved', new_url: 'https://x/a.xml', connected: false }).difference, false);
  assert.deepEqual(outsideNotice({ state: 'changed' }).buttons, ['Take the New File', 'Show What Changed']);
  assert.equal(outsideNotice({ state: null }), null);
});

test('The changed notice selects buttons from draft_edited and names its writer (ADR 0269 items 2, 5 and 6)', () => {
  const clean = outsideNotice({ state: 'changed', draft_edited: false, writer: { text: 'Music Index Studio 0.1.0', written_at: 1 } });
  const edited = outsideNotice({ state: 'changed', draft_edited: true });
  assert.deepEqual(clean.buttons, ['Take the New File', 'Show What Changed'], 'ADR 0269 item 5: a clean draft gets two buttons. Select them from draft_edited.');
  assert.deepEqual(edited.buttons, ['Merge My Edits…', 'Take the New File, Discard My Edits…', 'Keep My Draft'], 'ADR 0269 item 6: an edited draft gets three buttons. Select them from draft_edited.');
  assert.match(clean.writer, /^Written by Music Index Studio 0\.1\.0 on /, 'ADR 0269 item 2: show the writer and date. Format the date in outsideWriterLine.');
  assert.equal(outsideWriterLine({ text: 'MSP 2.0' }), 'Written by MSP 2.0');
  assert.equal(outsideWriterLine(null), 'Written by an unknown app');
});

test('Newer Studio notice follows ADR 0269 item 9', () => {
  assert.match(newerStudioNotice({ newer: true, studio_version: '0.2.0' }, 'Music Index Studio 0.1.0').strong, /A newer Studio wrote this feed \(0\.2\.0\)/);
  assert.equal(newerStudioNotice({ newer: false }, '0.1.0'), null);
  assert.match(newerStudioNotice({ newer: true, studio_version: '0.1.0-rc.33' }, 'Music Index Studio 0.1.0-rc.32 (abc1234, 2026-11-28)').strong, /This Studio is 0\.1\.0-rc\.32\. /, 'ADR 0269 item 9: show only the version of the version line.');
});

test('Start notices show only conflicts (ADR 0315 items 1 and 2)', () => {
  const feeds = [{ id: 1, medium: 'music' }, { id: 2, medium: 'musicL' }, { id: 3, medium: 'publisher' }];
  for (const takes of [{}, { 1: 'taken' }, { 1: 'merged' }, { 1: 'taken', 2: 'merged' }, { 1: 'same', 3: 'chosen' }]) {
    assert.equal(startNotice(feeds, takes), null, 'ADR 0315 item 1: only a conflict gives a notice.');
  }
  assert.equal(startNotice(null, null), null, 'ADR 0315 item 1: no feeds give no notice.');
  const notice = startNotice(feeds, { 1: 'taken', 2: 'merged', 3: 'choose' });
  assert.deepEqual(notice, {
    chooseText: '1 page changed outside Studio and here. Select the values to keep.',
    feeds: [feeds[2]], choose: [feeds[2]],
  }, 'ADR 0315 item 2: name only feeds that need a selection.');
  assert.equal(startNotice(feeds, { 1: 'choose', 3: 'choose' }).chooseText,
    '1 release and 1 page changed outside Studio and here. Select the values to keep.',
    'ADR 0315 item 2: use the count words for each type.');
  assert.equal(startNotice(feeds, { 2: 'choose' }).chooseText,
    '1 playlist changed outside Studio and here. Select the values to keep.',
    'ADR 0315 item 2: use the playlist count words.');
});

test('UI modules have no completed-change notice or route (ADR 0315)', () => {
  const root = new URL('../ui/', import.meta.url);
  for (const path of readdirSync(root, { recursive: true }).filter((path) => /\.m?js$/.test(path))) {
    const source = readFileSync(new URL(path, root), 'utf8');
    assert.doesNotMatch(source, /\b(?<!Show )What Changed\b/, `ADR 0315 item 4: remove the completed-change button from ${path}.`);
    assert.doesNotMatch(source, /\/outside\/changes/, `ADR 0315 item 6: remove the completed-change route from ${path}.`);
  }
});

test('The start step runs once for each changed feed, and again after an unlock (ADR 0288 items 1, 8 and 13)', () => {
  const changed = { state: 'changed' };
  assert.equal(startsNow(changed, { initial: true, attempted: false, waiting: false }), true, 'ADR 0288 item 1: the first check of a changed feed starts the step. Fix startsNow in outsidecheck.js.');
  assert.equal(startsNow(changed, { initial: true, attempted: true, waiting: false }), false, 'ADR 0288 item 13: a feed gets one start step. Fix startsNow in outsidecheck.js.');
  assert.equal(startsNow(changed, { initial: false, attempted: false, waiting: false }), false, 'ADR 0288 item 13: a later check starts nothing. Fix startsNow in outsidecheck.js.');
  assert.equal(startsNow(changed, { initial: false, attempted: true, waiting: true }), true, 'ADR 0288 item 8: a feed that waited for the vault starts again. Fix startsNow in outsidecheck.js.');
  assert.equal(startsNow({ state: 'moved' }, { initial: true, attempted: false, waiting: false }), false, 'ADR 0288 item 5: a moved feed gets no start step. Fix startsNow in outsidecheck.js.');
  assert.equal(startsNow(null, { initial: true, attempted: false, waiting: false }), false);
});

test('Review and each change-set write use the newer-writer confirm and outside recheck', () => {
  const app = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  assert.match(app, /CONFIRMS\.olderStudioChangeSet\(older\.map\(titleOfFeed\)\)/, 'ADR 0269 item 10: confirm once and name each older-writer feed.');
  assert.match(app, /new CustomEvent\(OUTSIDE_RECHECK, \{ detail: \{ id: feedId \} \}\)/, 'ADR 0269 item 18: check each feed after the change-set write.');
  assert.match(editor, /diff\?\.newer_writer === true[\s\S]*CONFIRMS\.olderStudioWrite\(\)/, 'ADR 0269 item 10: Review confirms a write from an older Studio.');
});

test('The index notice gives both addresses (ADR 0259 item 5)', () => {
  const notice = indexNotice({ index_url: 'https://a/x.xml', own_url: 'https://b/x.xml' });
  assert.deepEqual([notice.index, notice.own], ['https://a/x.xml', 'https://b/x.xml']);
  assert.equal(indexNotice({ index_url: null }), null);
});

test('A feed page links to Music Index, or says that the index does not hold the feed (ADR 0220 items 1 to 3)', () => {
  const feed = { podcast_guid: 'a b' };
  assert.deepEqual(releaseMusicIndexLink(feed, { held: true }), {
    href: 'https://musicindex.org/#feed=a%20b',
    text: 'Open on musicindex.org',
  });
  const owner = 'musicindex ADR 0085 R-LINK-1 item 5: the text shows in place of the link. Fix releaseMusicIndexLink in crates/api/ui/outsidecheck.js.';
  assert.deepEqual(releaseMusicIndexLink(feed, { held: false }), { href: null, text: 'Not in the index yet' }, owner);
  for (const state of [{ host_deleted: true }, { hidden: true }, { podcast_guid: null }]) {
    for (const held of [true, false]) assert.equal(releaseMusicIndexLink({ ...feed, ...state }, { held }), null,
      `ADR 0220 item 2: ${JSON.stringify(state)} shows no link and no text. Fix musicIndexCanHold in crates/api/ui/outsidecheck.js.`);
  }
  assert.equal(releaseMusicIndexLink(feed, null), null);
  assert.equal(releaseMusicIndexLink(feed, { held: null }), null);
  assert.equal(releaseMusicIndexLink({ podcast_guid: null }, { held: true }), null);
});

test('The header keeps an empty line until Music Index gives an answer (ADR 0220 item 2)', () => {
  const feed = { podcast_guid: 'a', public_url: 'https://a.example/a.xml' };
  assert.equal(musicIndexLineEmpty(feed, null), true);
  assert.equal(musicIndexLineEmpty(feed, { href: null, text: 'Not in the index yet' }), false);
  for (const state of [{ podcast_guid: null }, { public_url: null }, { hidden: true }, { host_deleted: true }]) {
    assert.equal(musicIndexLineEmpty({ ...feed, ...state }, null), false, JSON.stringify(state));
  }
});

test('The Studio move notice gives each podping state and its action (ADR 0184 items 3 to 7)', () => {
  const notice = moveNotice({ index_is_move_source: true, own_url: 'https://new.example/a.xml', last_move: {
    moved_at: 100,
    announcements: [
      { url: 'https://new.example/a.xml', state: 'waiting', send_at: 110 },
      { url: 'https://old.example/a.xml', state: 'sent', finished_at: 120 },
      { url: 'https://new.example/a.xml', state: 'failed', finished_at: 130, error: 'timeout' },
      { url: 'https://old.example/a.xml', state: 'not_sent' },
    ],
  } });
  assert.equal(notice.tone, 'plain');
  assert.match(notice.strong, /^You moved this feed at /);
  const expectedTime = (seconds) => tagTime(seconds, 0);
  for (const [index, state, tag, time] of [
    [0, 'waiting', 'Waiting', 110],
    [1, 'sent', 'Sent', 120],
    [2, 'failed', 'Failed', 130],
    [3, 'not_sent', 'Not sent', null],
  ]) {
    assert.equal(notice.lines[index].state, state, 'ADR 0189 item 7: each podping line gives its state.');
    assert.equal(notice.lines[index].tag, tag, 'ADR 0189 item 7: each podping line gives its status tag.');
    assert.equal(notice.lines[index].time, time === null ? null : expectedTime(time), 'ADR 0189 item 7: each podping line gives its time in the tag.');
  }
  assert.equal(notice.lines[0].text, '', 'ADR 0189 item 7: the waiting line text does not repeat its state or time.');
  assert.equal(notice.lines[1].text, '', 'ADR 0189 item 7: the sent line text does not repeat its state or time.');
  assert.equal(notice.lines[2].text, 'timeout', 'ADR 0189 item 7: a failed line gives its error text.');
  assert.equal(notice.lines[2].action, 'Send the Podping Again');
  assert.equal(notice.lines[3].text, '');
  assert.equal(notice.lines[3].action, 'Send the Podping');
  assert.equal(notice.lines[0].action, undefined, 'ADR 0191 item 5: a waiting line has no button. Correct moveNotice in crates/api/ui/outsidecheck.js.');
  assert.equal(notice.lines[1].action, undefined, 'ADR 0229 item 6: a sent line has no button before the wait. Correct moveNotice in crates/api/ui/outsidecheck.js.');
  assert.equal(moveNotice({ index_is_move_source: false, index_url: 'https://old.example/a.xml' }), null);
  assert.ok(indexNotice({ index_url: 'https://old.example/a.xml', own_url: 'https://new.example/a.xml' }));
});

test('A Studio move notice has no send button with no public address (ADR 0184 item 11)', () => {
  const notice = moveNotice({ index_is_move_source: true, own_url: null, last_move: {
    moved_at: 100,
    announcements: [
      { url: 'https://new.example/a.xml', state: 'failed', finished_at: 130, error: null },
      { url: 'https://old.example/a.xml', state: 'not_sent' },
    ],
  } });
  assert.equal(notice.lines[0].state, 'failed', 'ADR 0189 item 7: a failed line gives its state.');
  assert.equal(notice.lines[0].tag, 'Failed', 'ADR 0189 item 7: a failed line gives its status tag.');
  assert.equal(notice.lines[0].time, tagTime(130, 0), 'ADR 0189 item 7: a failed line gives its time in the tag.');
  assert.equal(notice.lines[0].text, '', 'ADR 0189 item 7: a failed line with no error has no sentence text.');
  assert.equal(notice.lines[0].action, undefined);
  assert.equal(notice.lines[1].action, undefined);
});

test('ADR 0228 items 8 and 9: each write state has Dismiss and the confirmation has no podping line', () => {
  const check = { own_url: 'https://x/feed.xml', last_write: {
    written_at: 100, index_read: false,
    announcements: [{ url: 'https://x/feed.xml', state: 'sent', finished_at: 110 }],
  } };
  const waiting = writeNotice(check, { reads: 1, nowSeconds: 120, confirmedHere: false });
  const noReply = writeNotice(check, { reads: 15, nowSeconds: 120, confirmedHere: false });
  const confirmed = writeNotice({ ...check, last_write: { ...check.last_write, index_read: true } }, { reads: 2, nowSeconds: 120, confirmedHere: true });
  for (const notice of [waiting, noReply, confirmed]) {
    assert.equal(notice.dismiss, 'Dismiss', 'ADR 0228 item 8: each state has Dismiss. Fix: set dismiss in writeNotice.');
  }
  assert.deepEqual(confirmed.lines, [], 'ADR 0228 item 9: the confirmation has no podping line. Fix: return no lines.');
  assert.equal(confirmed.action, undefined, 'ADR 0228 item 9: the confirmation has no Send the Podping Again. Fix: set no action.');
  assert.equal(noReply.lines[0].action, 'Send the Podping Again', 'ADR 0229 item 5: a sent line has the button in the state no_reply. Fix: pass again in writeNotice.');
  assert.equal(waiting.lines[0].action, undefined, 'ADR 0229 item 5: a sent line has no button while the notice waits. Fix: pass again only in no_reply.');
});

test('ADR 0229 items 5 and 6: a failed line has the action in each state and a sent move line has it after the wait', () => {
  const failed = { own_url: 'https://x/feed.xml', last_write: {
    written_at: 100, index_read: false,
    announcements: [{ url: 'https://x/feed.xml', state: 'failed', finished_at: 110, error: 'timeout' }],
  } };
  assert.equal(writeNotice(failed, { reads: 1, nowSeconds: 120, confirmedHere: false }).lines[0].action, 'Send the Podping Again', 'ADR 0229 item 4: a failed line always has the action. Fix: keep it in podpingLines.');
  assert.equal(writeNotice(failed, { reads: 15, nowSeconds: 120, confirmedHere: false }).lines[0].action, 'Send the Podping Again');
  const move = { index_is_move_source: true, own_url: 'https://x/feed.xml', last_move: {
    moved_at: 100, announcements: [{ url: 'https://x/feed.xml', state: 'sent', finished_at: 110 }],
  } };
  assert.equal(moveNotice(move, 110 + WRITE_NOTICE_AGE).lines[0].action, undefined, 'ADR 0229 item 6: no button until the wait ends. Fix: use > in moveNotice.');
  assert.equal(moveNotice(move, 111 + WRITE_NOTICE_AGE).lines[0].action, 'Send the Podping Again', 'ADR 0229 item 6: the button comes after the wait. Fix: pass again in moveNotice.');
  assert.equal(moveAgainDelay(move, 120), (110 + WRITE_NOTICE_AGE - 120) * 1000 + 1000, 'ADR 0229 item 6: the page renders again after the wait. Fix: use moveAgainDelay.');
  assert.equal(moveAgainDelay(move, 111 + WRITE_NOTICE_AGE), null, 'ADR 0229 item 6: no timer after the wait.');
});

test('ADR 0175 item 1: a write notice gives its states and suppresses inapplicable notices', () => {
  const check = { own_url: 'https://x/feed.xml', last_write: {
    written_at: 100, index_read: false,
    announcements: [{ url: 'https://x/feed.xml', state: 'waiting', send_at: 110 }],
  } };
  const waiting = writeNotice(check, { reads: 1, nowSeconds: 120, confirmedHere: false });
  assert.match(waiting.strong, /^You wrote this feed at /, 'ADR 0175 item 1: show the waiting write text. Fix: use the required local-time text.');
  assert.equal(waiting.lines[0].state, 'waiting', 'ADR 0175 item 1: show the podping line. Fix: reuse the announcement state.');
  const confirmed = writeNotice({ ...check, last_write: { ...check.last_write, index_read: true } }, { reads: 2, nowSeconds: 120, confirmedHere: true });
  assert.match(confirmed.strong, /^Music Index has your write of /, 'ADR 0175 item 1: confirm a read after waiting. Fix: return the confirmation text.');
  const noReply = writeNotice(check, { reads: 15, nowSeconds: 120, confirmedHere: false });
  assert.match(noReply.strong, /^Music Index has not read your write of /, 'ADR 0175 item 1: show no reply at the read limit. Fix: return the no-reply state.');
  assert.deepEqual([waiting.kind, confirmed.kind, noReply.kind], ['waiting', 'confirmed', 'no_reply'], 'ADR 0175 item 1: each state has its kind. Fix: set kind in writeNotice.');
  assert.equal(noReply.action, 'Check Again', 'ADR 0175 item 1: offer Check Again. Fix: set the notice action.');
  assert.equal(writeNotice(null, { reads: 0, nowSeconds: 120, confirmedHere: false }), null, 'ADR 0175 item 1: no check gives no notice. Fix: return null.');
  assert.equal(writeNotice({ last_write: null }, { reads: 0, nowSeconds: 120, confirmedHere: false }), null, 'ADR 0175 item 1: no write gives no notice. Fix: return null.');
  assert.equal(writeNotice({ last_write: { ...check.last_write, index_read: null, announcements: [] } }, { reads: 0, nowSeconds: 120, confirmedHere: false }), null, 'ADR 0175 item 1: no answer and no waiting podping gives no notice. Fix: return null.');
  assert.equal(writeNotice({ index_is_move_source: true, last_move: {}, last_write: check.last_write }, { reads: 1, nowSeconds: 120, confirmedHere: false }), null, 'ADR 0175 item 1: a move suppresses the write notice. Fix: return null.');
  assert.equal(writeNotice({ ...check, last_write: { ...check.last_write, index_read: true } }, { reads: 2, nowSeconds: 120, confirmedHere: false }), null, 'ADR 0175 item 1: a first-load confirmation stays hidden. Fix: require confirmedHere.');
  assert.match(writeNotice(check, { reads: 1, nowSeconds: 401, confirmedHere: false }).strong, /^Music Index has not read/, 'ADR 0175 item 1: an old write shows no reply. Fix: use the five-minute limit.');
});

test('ADR 0175 item 1: after a sent podping, a feed that Music Index does not hold yet keeps the notice and the reads', () => {
  // rc.27 check finding 7: the index held the test album only 172 seconds
  // after the podping. Before that time, the route gave index_read null.
  const notHeld = { own_url: 'https://x/feed.xml', last_write: {
    written_at: 100, index_read: null,
    announcements: [{ url: 'https://x/feed.xml', state: 'sent', send_at: 130, finished_at: 131 }],
  } };
  const notice = writeNotice(notHeld, { reads: 2, nowSeconds: 140, confirmedHere: false });
  assert.equal(notice?.kind, 'waiting', 'ADR 0175 item 1: the notice stays until Music Index has read the write. Fix: treat index_read null after a podping as not read.');
  assert.equal(nextNoticeLoad(notHeld, 140, 2), INDEX_READ_AGAIN_MS, 'ADR 0175 item 1: the reads go on until Music Index has read the write. Fix: treat index_read null after a podping as not read.');
  assert.equal(writeNotice(notHeld, { reads: 15, nowSeconds: 140, confirmedHere: false })?.kind, 'no_reply', 'ADR 0175 item 1: the read limit gives Check Again. Fix: treat index_read null after a podping as not read.');
  assert.equal(nextNoticeLoad({ last_write: { ...notHeld.last_write, announcements: [] } }, 140, 2), null, 'ADR 0175 item 1: a write with no podping gives no reads. Fix: read again only after a podping.');
});

test('ADR 0189 item 6: a waiting podping loads again five seconds after its send time', () => {
  const check = { last_move: { announcements: [
    { state: 'waiting', send_at: 110 },
    { state: 'waiting', send_at: 108 },
    { state: 'sent', send_at: 100 },
  ] } };
  assert.equal(nextNoticeLoad(check, 100), 13000);
  assert.equal(nextNoticeLoad(check, 120), LATE_NOTICE_LOAD, 'ADR 0189 item 6: a late podping loads each 30 seconds. Fix: give LATE_NOTICE_LOAD after the send time.');
});

test('ADR 0189 item 6: sent, failed, not-sent, and absent notices have no next load', () => {
  for (const state of ['sent', 'failed', 'not_sent']) {
    assert.equal(nextNoticeLoad({ last_move: { announcements: [{ state, send_at: 110 }] } }, 100), null);
  }
  assert.equal(nextNoticeLoad({ last_move: { announcements: [] } }, 100), null);
  assert.equal(nextNoticeLoad(null, 100), null);
  assert.equal(nextNoticeLoad({ announcements: [{ state: 'waiting', send_at: 110 }] }, 100), null);
});

test('ADR 0175 item 1: a write check uses the move read limit and delay', () => {
  assert.equal(nextNoticeLoad({ last_write: { index_read: false } }, 100, 0), 20000, 'ADR 0175 item 1: read again after 20 seconds. Fix: use INDEX_READ_AGAIN_MS.');
  assert.equal(nextNoticeLoad({ last_write: { index_read: false } }, 100, 15), null, 'ADR 0175 item 1: stop after 15 reads. Fix: use INDEX_READ_AGAIN_MAX.');
  assert.equal(nextNoticeLoad({ last_write: { index_read: false, written_at: 100 } }, 401, 1), null, 'ADR 0175 item 1: an old write gets one request on page load. Fix: do not schedule another read after five minutes.');
  assert.equal(nextNoticeLoad({ last_write: { index_read: true } }, 100, 0), null, 'ADR 0175 item 1: a read write needs no poll. Fix: return null.');
  const old = { last_write: { index_read: false, written_at: 100, announcements: [] } };
  assert.equal(nextNoticeLoad(old, 401, 0, 400), 20000, 'ADR 0175 item 1: Check Again starts the reads again for an old write. Fix: count the age from the later of written_at and since.');
  assert.equal(writeNotice(old, { reads: 1, nowSeconds: 401, confirmedHere: false, since: 400 }).kind, 'waiting', 'ADR 0175 item 1: after Check Again an old write waits again. Fix: count the age from the later of written_at and since.');
  const writeWaits = { last_write: { index_read: false, written_at: 100, announcements: [{ state: 'waiting', send_at: 110 }] } };
  assert.equal(nextNoticeLoad(writeWaits, 100, 15), 15000, 'ADR 0175 item 1: a waiting podping loads again after the read limit. Fix: apply the read limit only to the 20-second reads.');
  const source = readFileSync(new URL('../ui/releasemove.js', import.meta.url), 'utf8');
  const both = { last_move: { announcements: [{ state: 'not_sent' }] }, last_write: { index_read: null, written_at: 100, announcements: [{ state: 'waiting', send_at: 110 }] } };
  assert.equal(nextNoticeLoad(both, 100, 1), 15000, 'ADR 0175 item 1: a waiting podping of a write loads again when the feed has an older move. Fix: read the announcements of last_move and of last_write.');
  const own = readFileSync(new URL('../ui/outsidecheck.js', import.meta.url), 'utf8');
  assert.doesNotMatch(own, /reads >= \d/, 'ADR 0175 item 1: one read-limit definition. Fix: use INDEX_READ_AGAIN_MAX from releasemove.js.');
  assert.equal((source.match(/export const INDEX_READ_AGAIN_MS\s*=/g) || []).length, 1, 'ADR 0175 item 1: one delay definition. Fix: keep the shared constant in releasemove.js.');
  assert.equal((source.match(/export const INDEX_READ_AGAIN_MAX\s*=/g) || []).length, 1, 'ADR 0175 item 1: one read-limit definition. Fix: keep the shared constant in releasemove.js.');
});

test('eachLimited runs at most the limit and continues after a failure (ADR 0259 item 11)', async () => {
  assert.equal(OUTSIDE_LIMIT, 4);
  let running = 0;
  let most = 0;
  const done = [];
  await eachLimited([1, 2, 3, 4, 5, 6, 7, 8, 9], OUTSIDE_LIMIT, async (n) => {
    running += 1;
    most = Math.max(most, running);
    await new Promise((resolve) => { setTimeout(resolve, 1); });
    running -= 1;
    if (n === 2) throw new Error('failed');
    done.push(n);
  });
  assert.equal(most, 4);
  assert.equal(done.length, 8);
});

test('The setting is a check box, and the section has a tier (ADR 0259 item 10, ADR 0376 item 61)', () => {
  const source = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  const start = source.indexOf('function OutsidePanel');
  assert.ok(start > 0);
  assert.match(source.slice(start, start + 900), /type="checkbox"/);
  for (const server of [true, false]) {
    const sections = pageSequence('studio-settings', { server });
    assert.ok(sections.some((s) => s.id === 'outside'));
    assert.equal(tierError('studio-settings', sections), null);
  }
});

const feedOf = (id, extra = {}) => ({ id, draft_state: 'unchanged', release_ids: [], publisher_ids: [], ...extra });
const read = (state = null) => ({ read: true, state });

test('The mark of a set ranks outside, pending and unchecked (ADR 0259 item 15)', () => {
  const feeds = [feedOf(1), feedOf(2, { draft_state: 'new' }), feedOf(3)];
  const results = { 1: read(), 2: read(), 3: read('changed') };
  assert.equal(stateMark(feeds, results).kind, 'outside');
  assert.equal(stateMark(feeds, results).text, 'Public feed differs');
  assert.equal(stateMark(feeds, results).icon, 'cloud-alert');
  assert.equal(stateMark(feeds, results).tone, 'warning');
  assert.equal(stateMark(feeds, { ...results, 1: read('moved') }).text, 'Moved to a new address');
  const pending = stateMark(feeds, { 1: read(), 2: read(), 3: read() });
  assert.deepEqual([pending.kind, pending.icon, pending.tone, pending.text], ['pending', 'pencil', 'changed', 'Changes not written'],
    'ADR 0280 item 15: give the Catalog pencil the changed tone. Set STATE_MARKS.pending to changed.');
  assert.equal(stateMark([feedOf(1, { draft_state: 'changed' })], {}).kind, 'pending');
  const unchecked = stateMark([feedOf(1), feedOf(2)], { 1: read() });
  assert.deepEqual([unchecked.kind, unchecked.icon, unchecked.tone, unchecked.text], ['unchecked', 'circle-dashed', 'muted', 'Not checked']);
  assert.equal(stateMark([feedOf(1)], { 1: { read: false, state: null } }).kind, 'unchecked');
  assert.equal(stateMark([feedOf(1, { draft_state: 'none' })], { 1: read() }), null);
  assert.equal(stateMark([], {}), null);
});

test('The mark is Checking while a feed of the set has a running check (ADR 0261 item 18)', () => {
  const feeds = [feedOf(1), feedOf(2)];
  const mark = stateMark(feeds, { 1: read() }, new Set([2]));
  assert.deepEqual([mark.kind, mark.icon, mark.tone, mark.text], ['checking', 'spinner', 'muted', 'Checking']);
  assert.equal(stateMark(feeds, { 1: read() }, new Set([3])).kind, 'unchecked');
  assert.equal(stateMark(feeds, { 1: read(), 2: read() }, new Set([2])).kind, 'checking');
  assert.equal(stateMark(feeds, { 1: read('changed'), 2: read() }, new Set([2])).kind, 'outside');
  assert.equal(stateMark(feeds, { 1: read(), 2: read() }, new Set()), null);
});

test('A click checks only the feeds that are not checked (ADR 0261 items 17 and 19)', () => {
  const feeds = [feedOf(1), feedOf(2), feedOf(3), feedOf(4)];
  const results = { 1: read(), 2: { read: false, state: null }, 4: read('changed') };
  assert.deepEqual(feedsToCheck(feeds, results).map((feed) => feed.id), [2, 3]);
  assert.deepEqual(feedsToCheck(feeds, { 1: read(), 2: read(), 3: read(), 4: read() }), []);
  assert.deepEqual(feedsToCheck([], {}), []);
});

test('A single-feed mark shows outside changes and hides an up-to-date feed (ADR 0259 item 15)', () => {
  assert.deepEqual(
    stateMark([feedOf(1)], { 1: read('changed') }),
    { kind: 'outside', text: 'Public feed differs', icon: 'cloud-alert', tone: 'warning' },
  );
  assert.equal(stateMark([feedOf(1)], { 1: read() }), null);
});

test('The open feed outline uses its single-feed state mark (ADR 0259 items 15 and 19)', () => {
  const source = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  const start = source.indexOf('function Outline');
  const end = source.indexOf('function LeftPanelFooter', start);
  const outline = source.slice(start, end);
  const fix = 'ADR 0259 items 15 and 19: the open feed outline shows its state mark. Fix Outline in crates/api/ui/app.js.';
  assert.match(outline, /useStateMark\(feeds\.filter\(\(item\) => item\.id === feed\.id\)\)/, fix);
  assert.match(outline, /<\$\{StateMark\} mark=\$\{feedMark\} \/>/, fix);
});

test('A row covers the feed and each release, and a group covers its feeds (ADR 0259 item 16)', () => {
  const feeds = [
    feedOf(1, { release_ids: [2, 3], roles: ['artist'] }),
    feedOf(2, { publisher_ids: [1] }),
    feedOf(3, { publisher_ids: [1] }),
    feedOf(4, { release_ids: [] }),
  ];
  assert.deepEqual(panelSet(feeds, 1).map((f) => f.id), [1, 2, 3]);
  assert.deepEqual(panelSet(feeds, 99), []);
  assert.ok(Array.isArray(panelSet(feeds, 'none')));
  const person = { id: 5, medium: 'Person' };
  const catalog = [{ ...person, in_catalog: false }, { ...person, id: 6 }];
  assert.deepEqual(panelSet(catalog, 'other').map(({ id }) => id), [6],
    'ADR 0335 item 1. Keep linked person feeds out of the Catalog group menu.');
  assert.match(startNotice([person], { 5: 'choose' }).chooseText, /^1 person feed changed/,
    'ADR 0335 item 1. Give the name of a person feed in the outside-change notice.');
});

test('The style of a mark sets the color of the icon, not only of the row (ADR 0259 item 15)', () => {
  const css = readFileSync(new URL('../ui/styles.css', import.meta.url), 'utf8');
  for (const [tone, token] of [['error', '--error'], ['accent', '--accent'], ['muted', '--muted']]) {
    assert.ok(css.includes(`.state-mark.${tone} .icon { color: var(${token}); }`), tone);
  }
});

test('ADR 0211: outside warnings use the Warning tone and the move actions', () => {
  assert.equal(outsideMark({ state: 'changed' }).tone, 'warning', 'ADR 0211 item 20: outside changes use Warning. Fix outsideMark in crates/api/ui/outsidecheck.js.');
  assert.equal(outsideMark({ state: 'moved' }).tone, 'warning', 'ADR 0211 item 20: outside moves use Warning. Fix outsideMark in crates/api/ui/outsidecheck.js.');
  const notice = outsideNotice({ state: 'moved', new_url: 'https://new.example/a.xml', new_host: 'New host', connected: true });
  assert.deepEqual([notice.strong, notice.text, notice.host, notice.after], ['A different Studio moved this feed.', 'New address', 'New host', 'The old address has a pointer file.'], 'ADR 0211 item 6: give the warning text and new host. Fix outsideNotice in crates/api/ui/outsidecheck.js.');
  assert.deepEqual([notice.follow, notice.difference, notice.keep], [true, true, true], 'ADR 0211 items 7 and 8: give each button in order. Fix outsideNotice in crates/api/ui/outsidecheck.js.');
  assert.equal(outsideNotice({ state: 'moved', new_url: 'https://x/a.xml', new_host: 'New Host', connected: true }).back, true,
    'ADR 0211 item 17: Move It Back shows when a connected file host gives the new address. Fix outsideNotice in crates/api/ui/outsidecheck.js.');
  assert.equal(outsideNotice({ state: 'moved', new_url: 'https://x/a.xml', new_host: null, connected: true }).back, false,
    'ADR 0211 item 18: with no connected file host for the new address, a return cannot write its pointer file. Fix outsideNotice in crates/api/ui/outsidecheck.js.');
  assert.equal(outsideNotice({ state: 'changed' }).tone, 'warning', 'ADR 0211 item 22: a change notice uses Warning. Fix outsideNotice in crates/api/ui/outsidecheck.js.');
  assert.equal(stateMark([feedOf(1)], { 1: read('changed') }).tone, 'warning', 'ADR 0211 item 21: the panel mark uses Warning. Fix STATE_MARKS in crates/api/ui/outsidecheck.js.');
});

test('ADR 0211: read-only host notice gives its text and action', () => {
  const fix = 'Fix readOnlyHostNotice in crates/api/ui/outsidecheck.js.';
  assert.deepEqual(readOnlyHostNotice(feedOf(1, { followed_move: true })),
    { text: 'This Studio is not connected to the file host of this address. Connect it to edit the feed here.', button: 'Connect a File Host…', use: false },
    `ADR 0211 item 15: a read-only feed that followed a move has the notice. ${fix}`);
  assert.deepEqual(readOnlyHostNotice(feedOf(1, { host_for_address: true })),
    { text: 'A connected file host gives the address of this feed. Use it to edit the feed here.', button: 'Use This File Host', use: true },
    `ADR 0211 item 16: a connected file host for the address gives Use This File Host. ${fix}`);
  assert.equal(readOnlyHostNotice(feedOf(1, { host_deleted: true, host_for_address: false })), null,
    `ADR 0261 item 28: a feed with a done delete has no Use This File Host notice. The API gives host_for_address false for it. Fix host_for_address in crates/api/src/routes.rs.`);
  assert.equal(readOnlyHostNotice(feedOf(1)), null,
    `ADR 0211 item 15: a different read-only feed has no notice. ${fix}`);
  assert.equal(readOnlyHostNotice(feedOf(1, { connector_id: 3 })), null);
});

test('ADR 0211: the feed notice follows a move and removes retired wording', () => {
  const source = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  assert.match(source, /outside\/follow/);
  assert.doesNotMatch(source, /moved outside Studio/i);
});

test('ADR 0229 item 7: the tag of a podping line has a short time', () => {
  const now = new Date(2026, 10, 20, 15, 0).getTime() / 1000;
  const sameDay = new Date(2026, 10, 20, 10, 46, 4).getTime() / 1000;
  const otherDay = new Date(2026, 10, 19, 10, 46, 4).getTime() / 1000;
  assert.equal(tagTime(sameDay, now), new Date(sameDay * 1000).toLocaleTimeString('en', { hour: 'numeric', minute: '2-digit' }), 'ADR 0229 item 7: on the same day the tag gives only the hour and the minute. Correct tagTime in crates/api/ui/outsidecheck.js.');
  assert.ok(!tagTime(sameDay, now).includes('2026'), 'ADR 0229 item 7: on the same day the tag gives no date.');
  assert.equal(tagTime(otherDay, now), new Date(otherDay * 1000).toLocaleString('en', { dateStyle: 'medium', timeStyle: 'short' }), 'musicindex ADR 0085 R-DATE-1 item 1: on a different day the tag gives the date and the time.');
});

test('A feed with a done delete is not "not checked" (task 210 item 1)', () => {
  const deleted = feedOf(1, { host_deleted: true });
  assert.equal(stateMark([deleted], {}), null);
  assert.deepEqual(feedsToCheck([deleted, feedOf(2)], {}).map((feed) => feed.id), [2]);
});

test('The outline head checks a feed, and a write checks the written feed (task 210 items 2 and 3)', () => {
  const app = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  const start = app.indexOf('function Outline');
  const outline = app.slice(start, app.indexOf('function LeftPanelFooter', start));
  assert.match(outline, /useOpenAndCheck\(/, 'Task 210 item 2: the head box of Outline checks a feed that is not checked. Use useOpenAndCheck in Outline in crates/api/ui/app.js.');
  const fix = 'Task 210 item 3: a write sends OUTSIDE_RECHECK and useOutsideChecks listens for it. Fix ReviewSheet in editor.js and useOutsideChecks in app.js.';
  assert.match(editor, /new CustomEvent\(OUTSIDE_RECHECK, \{ detail: \{ id: written\.id \} \}\)/, fix);
  assert.match(app, /addEventListener\(OUTSIDE_RECHECK,/, fix);
  assert.match(app, /removeEventListener\(OUTSIDE_RECHECK,/, fix);
});

test('the notice of the hosted file uses the known panel result until the page read ends', () => {
  const known = { state: 'changed' };
  assert.equal(outsideNotice(noticeCheck(null, false, known)).strong, 'The public feed is different from the copy in Studio.',
    'Before the page read ends, the notice must come from the known result, or it comes late and moves the rows down.');
  assert.equal(noticeCheck(null, false, undefined), null);
  assert.equal(outsideNotice(noticeCheck({ state: null }, true, known)), null, 'The answer of the page read replaces the known result.');
  assert.equal(noticeCheck(null, true, known), known, 'A failed page read keeps the known notice.');
  assert.equal(noticeCheck(null, true, undefined), null);
});

test('a moved feed keeps its notice buttons', () => {
  const notice = outsideNotice({ state: 'moved', new_url: 'https://x/a.xml', connected: true });
  assert.equal(notice.buttons, undefined, 'ADR 0269 item 7: the moved notice keeps the buttons of ADR 0259 item 4. Give a moved notice no buttons list.');
  const app = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  assert.ok(app.includes('Show the Difference') && app.includes("'Keep This File Host'"), 'ADR 0269 item 7: the moved notice keeps Show the Difference and Keep This File Host. Restore them in OutsideNotices.');
});

test('ADR 0291 item 21: a file host card names the cause of each address difference', () => {
  const message = 'ADR 0291 item 21: the card takes the objects of disagreeing_feeds and gives the text of each cause. Fix addressDifferenceRows.';
  const rows = addressDifferenceRows([
    { id: 1, title: 'A', address: 'https://a.test/f.xml', folder_address: 'https://www.a.test/f.xml', cause: 'different_files' },
    { id: 2, title: null, path: 'b.xml', address: 'https://b.test/b.xml', folder_address: 'https://www.b.test/b.xml', cause: 'read_failed' },
    { id: 3, title: 'C', address: 'https://c.test/c.xml', folder_address: 'https://d.test/c.xml', cause: 'different_address' },
  ]);
  assert.deepEqual(rows.map((r) => [r.id, r.title, r.folderAddress]), [[1, 'A', 'https://www.a.test/f.xml'], [2, 'b.xml', 'https://www.b.test/b.xml'], [3, 'C', 'https://d.test/c.xml']], message);
  assert.equal(rows[0].text, 'The two addresses give different files. Open the release and examine its address.', message);
  assert.equal(rows[1].text, 'Studio could not read https://b.test/b.xml. Open the release and examine its address.', message);
  assert.equal(rows[2].text, 'Open the release and examine its address.', message);
  assert.deepEqual(addressDifferenceRows(undefined), [], message);
});

test('the pencil mark names each page with changes not written (finding 113)', () => {
  const feeds = [
    { id: 1, title: 'HeyCitizen', draft_state: 'none' },
    { id: 2, title: "HeyCitizen's Test Album", draft_state: 'changed' },
    { id: 3, title: '', draft_state: 'new' },
  ];
  assert.equal(stateMark(feeds, {}).kind, 'pending');
  assert.deepEqual(notWrittenPages(feeds), [
    { id: 2, label: "HeyCitizen's Test Album" },
    { id: 3, label: 'Untitled feed' },
  ]);
  assert.deepEqual(notWrittenPages(null), []);
});

test('the pencil mark of a Catalog row is a menu that opens each page (finding 113)', async () => {
  const { readFileSync } = await import('node:fs');
  const app = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  const message = 'Finding 113: the pencil mark of a Catalog row names the pages with changes not written. Keep the MenuControl with notWrittenPages in DestinationRow.';
  assert.ok(app.includes('pendingMenu && html`<${MenuControl}'), message);
  assert.ok(app.includes('items=${notWrittenPages(set)}'), message);
});

test('A taken or merged feed loads the list again (ADR 0315 item 1)', () => {
  const source = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  const hook = source.slice(source.indexOf('function useOutsideChecks('), source.indexOf('return { results, takes, running, check, remember };'));
  assert.match(hook, /answer\.result === 'taken' \|\| answer\.result === 'merged'\) \{(?:(?!\n {8}\})[\s\S])*await onListChanged\?\.\(\);\n {8}\}/,
    'ADR 0315 item 1: Overview gives no notice for a take, so the tile must show the new title. Call onListChanged after a taken or a merged result in useOutsideChecks (app.js).');
});


test('ADR 0319 items 2 and 3: the write notice menu keeps the action order', () => {
  const check = { id: 'check', label: 'Check Again' };
  for (const label of ['Send the Podping Again', 'Send the Podping']) {
    const podping = { id: 'podping', label };
    const lines = [{}, { action: label }, { action: 'Later action' }];
    assert.deepEqual(writeNoticeMenu({ action: check.label, lines }), [check, podping],
      'ADR 0319 item 2: put Check Again before the first podping action in writeNoticeMenu.');
    assert.deepEqual(writeNoticeMenu({ lines }), [podping],
      'ADR 0319 item 2: keep the label of the first line action in writeNoticeMenu.');
  }
  assert.deepEqual(writeNoticeMenu({ action: check.label, lines: [] }), [check],
    'ADR 0319 item 2: keep Check Again without a podping action in writeNoticeMenu.');
  for (const layout of [null, { kind: 'waiting', lines: [] }, { kind: 'confirmed', lines: [{}] }]) {
    assert.deepEqual(writeNoticeMenu(layout), [],
      'ADR 0319 item 3: give no items for a notice without actions in writeNoticeMenu.');
  }
});

test('Public feed dates control the marks and notice words (ADR 0343)', () => {
  for (const direction of ['newer', 'older', 'differs', undefined]) {
    const check = { state: 'changed', direction, public_date: 1, studio_date: null };
    const words = direction === 'newer' ? 'Public feed is newer'
      : direction === 'older' ? 'Public feed is older' : 'Public feed differs';
    assert.equal(outsideMark(check).text, words);
    assert.equal(stateMark([{ id: 1 }], { 1: check }).text, words);
    const sentence = `The public feed is ${direction === 'newer' ? 'newer than' : direction === 'older' ? 'older than' : 'different from'} the copy in Studio.`;
    for (const draft_edited of [false, true]) {
      const notice = outsideNotice({ ...check, draft_edited });
      assert.equal(notice.strong, sentence + (draft_edited ? ' You have edits that are not written.' : ''));
      assert.equal(notice.buttons.length, draft_edited ? 3 : 2);
      const time = new Date(1000).toLocaleString('en', { dateStyle: 'medium', timeStyle: 'short' });
      assert.equal(notice.dates, `Public feed: ${time}. Copy in Studio: no date.`);
    }
  }
  assert.equal(outsideNotice({ state: 'changed' }).dates, 'Public feed: no date. Copy in Studio: no date.');
  const results = { 1: { state: 'changed', direction: 'newer' }, 2: { state: 'changed', direction: 'older' } };
  assert.equal(stateMark([{ id: 1 }, { id: 2 }], results).text, 'Public feed differs');
});

test('UI files have no former outside state labels', async () => {
  const { readdir, readFile } = await import('node:fs/promises');
  const root = new URL('../ui/', import.meta.url);
  for (const name of await readdir(root)) {
    if (!name.endsWith('.js')) continue;
    assert.doesNotMatch(await readFile(new URL(name, root), 'utf8'), /Changed outside Studio|Moved outside Studio/, name);
  }
});


test('A hidden feed has no write notice or notice polling', () => {
  for (const state of ['waiting', 'sent', 'failed']) {
    for (const index_read of [null, false, true]) {
      const check = { hidden: true, last_write: {
        written_at: 100, index_read, announcements: [{ state, send_at: 110, finished_at: 110 }],
      } };
      for (const reads of [0, 15]) {
        assert.equal(writeNotice(check, { reads, nowSeconds: 1000, confirmedHere: true }), null);
        assert.equal(nextNoticeLoad(check, 1000, reads), null);
      }
    }
  }
});

test('one limiter shares four slots, continues after a failure and takes a first work before the queue', async () => {
  const { limiter } = await import('../ui/outsidecheck.js');
  const rule = 'ADR 0343 item 12: Studio reads a maximum of 4 feeds at one time. Send each read of the outside check through the one limiter of useOutsideChecks.';
  const gate = limiter(4);
  let active = 0; let maximum = 0; let finished = 0;
  const order = [];
  const work = (name, fail = false, first = false) => gate.run(async () => {
    active += 1; maximum = Math.max(maximum, active);
    order.push(name);
    await new Promise((resolve) => setTimeout(resolve, 5));
    active -= 1; finished += 1;
    if (fail) throw new Error('failed');
  }, first);
  // Two list calls overlap, and the page read comes while they wait.
  const groups = [Array.from({ length: 6 }, (_, i) => work(`a${i}`, i === 0)), Array.from({ length: 6 }, (_, i) => work(`b${i}`))];
  const page = work('page', false, true);
  await Promise.all([...groups.map((group) => Promise.allSettled(group)), page]);
  assert.equal(maximum, 4, rule); assert.equal(finished, 13, rule);
  assert.equal(order.indexOf('page'), 4, 'The read of the open page goes before the reads that wait. Use `run(work, true)` for it.');
});

test('each read of the outside check goes through the limiter', () => {
  const source = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  const reads = source.match(/api\(`\/feeds\/\$\{id\}\/outside(?:\?index=true)?`\)/g) || [];
  assert.equal(reads.length, 3, 'This test knows three reads of the outside check in app.js. Correct the test when a read is added or removed.');
  assert.match(source, /limited\(\(\) => api\(`\/feeds\/\$\{id\}\/outside\?index=true`\)\)/,
    'ADR 0343 item 12: the read of a feed page in OutsideNotices must use `limited` of OutsideContext, so that it counts in the maximum of 4 reads.');
  assert.match(source, /ids\.map\(\(id\) => readLimiter\.current\.run\(async \(\) => \{\n\s+const check = await api\(`\/feeds\/\$\{id\}\/outside`\);/,
    'ADR 0343 item 12: the list reads of useOutsideChecks must run in the limiter.');
});

test('the editor offers Refresh for a hosted version with no waiting change from outside', async () => {
  const { canRefreshFeed } = await import('../ui/outsidecheck.js');
  const feed = { last_version: 'v1' };
  assert.equal(canRefreshFeed(feed, null), true);
  assert.equal(canRefreshFeed({ last_version: null }, null), false);
  const fix = 'ADR 0370 item 26: only a change from outside that waits for a choice hides Refresh. Fix canRefreshFeed in outsidecheck.js.';
  assert.equal(canRefreshFeed(feed, { state: 'changed' }), false, fix);
  for (const state of ['moved', 'same', 'failed']) assert.equal(canRefreshFeed(feed, { state }), true, fix);
});

test('following a move with edits requests Review for that feed', async () => {
  const { followMoveReview } = await import('../ui/outsidecheck.js');
  assert.deepEqual(followMoveReview(7, { draft_edited: true }), { feedId: 7 });
  assert.equal(followMoveReview(7, { draft_edited: false }), null);

  const { mergeFeedView } = await import('../ui/outsidecheck.js');
  const app = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  const start = app.indexOf('  const follow =', app.indexOf('function OutsideNotices('));
  const handler = app.slice(start, app.indexOf('  // "Move It Back', start));
  for (const draft_edited of [false, true]) {
    const calls = [];
    const follow = new Function('run', 'draft', 'stillHere', 'api', 'remember', 'onChanged',
      'followMoveReview', 'mergeFeedView', 'nav', 'feed', 'load', handler + '\nreturn follow;')(
      (step) => step(), null, () => true, async () => ({ draft_edited }), () => {}, () => {},
      followMoveReview, mergeFeedView, { go: (view) => calls.push(view) }, { id: 7 }, () => {});
    await follow();
    assert.deepEqual(calls, draft_edited ? [mergeFeedView(7)] : [],
      'ADR 0370 item 17. Use followMoveReview to open Review only for a draft with edits.');
  }
});

test('Show What Changed requests only public changes on each feed page', async () => {
  const { outsideReviewPath } = await import('../ui/outsidecheck.js');
  assert.equal(outsideReviewPath(7), '/feeds/7/outside/comparison');
  const app = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  const notices = app.slice(app.indexOf('function OutsideNotices'));
  const fix = 'ADR 0370 item 22: Show What Changed opens the comparison, not the merge of the draft. Fix OutsideNotices in app.js.';
  assert.match(notices, /onClick=\$\{\(\) => setComparing\(feed\.id\)\}>Show What Changed</, fix);
  assert.match(notices, /<\$\{OutsideReview\} key=\$\{feed\.id\} feedId=\$\{feed\.id\} onClose=/, fix);
});

test('after a write from Review, only the new version starts the check of that feed', () => {
  const fix = 'Send the ID of a feed with a new version with ANNOUNCE_RELOAD, and skip the load of that feed. Its new version starts one check.';
  assert.equal(reloadChecksIndex({ detail: { newVersionOf: 7 } }, 7), false, fix);
  assert.equal(reloadChecksIndex({ detail: { newVersionOf: 8 } }, 7), true, fix);
  assert.equal(reloadChecksIndex({ detail: { newVersionOf: null } }, 7), true, 'A write can keep the version. Then the event starts the check.');
  assert.equal(reloadChecksIndex(new Event('studio-announce-reload'), 7), true, fix);
});

test('the check mark of a feed head stays while a feed of the set is in the check', () => {
  const feeds = [{ id: 1 }, { id: 2 }, { id: 3 }];
  const fix = 'ADR 0381 item 77: use checkingMark for the head. stateMark puts a change from outside first.';
  assert.equal(checkingMark(feeds, new Set([3]))?.kind, 'checking', fix);
  assert.equal(checkingMark(feeds, new Set([4])), null, fix);
});
