import { indexWarningView } from '../ui/feedcheck.js';
import test from 'node:test';
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import {
  checkCount, checkRows, unreadableRows, repairLabel, hasFeedGrant, checkTexts,
  PAGE_FINDING_TEXT, pageRefusalView, linkedRefusalView, NEW_PAGE_CHOICE, guidChangeView,
  addressPanelView, repairAddresses, peoplePanelView, proposalsPanelView, addressWriteLine,
  releaseChecklist, narrowFeedCheckLine, narrowReleaseChecklistLine, wrongAddressSet, refusalPageCandidates,
  checkNone, checkGrant, checkReadOnly, checkUnreadable, RELEASE_KINDS, feedCheckRow,
  COPY_SHEET_TEXT, WAYS_SHEET_TEXT,
  durationRow, durationItems, pubDateRow, withDurations, findingTarget,
} from '../ui/feedcheck.js';

const finding = (kind, repair, extra = {}) => ({
  kind, level: 'notice', title: `T ${kind}`, reason: `R ${kind}`, entry: null, repair, url: null, ...extra,
});

test('ADR 0326 item 69: the narrow Feed check line is a button only when the sheet has a row', () => {
  const fix = 'ADR 0326 item 69: use the Show state and the row text in narrowFeedCheckLine.';
  for (const [row, mark, symbol, text, button] of [
    [feedCheckRow(check([finding('no_language', null)])), 'cross', '×', 'Feed check · 1 finding', true],
    [feedCheckRow(null, { failed: true }), 'none', '–', 'Feed check · Not checked', true],
    [feedCheckRow(null, { failed: true, opened: false }), 'none', '–', 'Feed check · Not checked', false],
    [feedCheckRow(check([])), 'check', '✓', 'Feed check', false],
    [feedCheckRow(null), 'none', '–', 'Feed check · Checking…', false],
  ]) {
    assert.deepEqual(narrowFeedCheckLine(row), { mark, symbol, text, name: `Feed check · ${row.text}`, button }, fix);
  }
});

test('ADR 0326 items 47 to 51 and 79: the narrow release checklist line gives its title and findings', () => {
  const fix = 'ADR 0326 items 47 to 51 and 79: use the checklist title and its row marks in narrowReleaseChecklistLine.';
  const missing = [finding('no_tracks', null), finding('no_cover', null), finding('no_recipient', null)];
  assert.deepEqual(narrowReleaseChecklistLine(releaseChecklist(check(missing))),
    { mark: 'cross', symbol: '×', text: 'This release needs 3 things', detail: null, name: 'This release needs 3 things' }, fix);
  const more = check([...missing, finding('no_self_link', null), finding('no_language', null)]);
  assert.deepEqual(narrowReleaseChecklistLine(releaseChecklist(more)),
    { mark: 'cross', symbol: '×', text: 'This release needs 3 things', detail: 'Feed check: 2 findings', name: 'This release needs 3 things · Feed check: 2 findings' }, fix);
  assert.equal(narrowReleaseChecklistLine(releaseChecklist(check([finding('no_language', null)]))).name,
    'This release has each thing it needs · Feed check: 1 finding', fix);
  assert.equal(narrowReleaseChecklistLine(releaseChecklist(check([finding('no_language', null)]))).symbol, '×', fix);
  assert.equal(narrowReleaseChecklistLine(releaseChecklist(check([]))).symbol, '✓', fix);
  // The mark is the worst mark of the six rows: a cross, then "–", then the check mark.
  assert.equal(narrowReleaseChecklistLine(releaseChecklist(more, { reading: true })).symbol, '×', fix);
  assert.equal(narrowReleaseChecklistLine(releaseChecklist(check([]), { reading: true })).symbol, '–', fix);
  assert.equal(narrowReleaseChecklistLine(releaseChecklist(null)).symbol, '–', fix);
  assert.deepEqual(narrowReleaseChecklistLine(releaseChecklist(null, { failed: true })),
    { mark: 'none', symbol: '–', text: 'Studio could not check this release', detail: 'Feed check: Not checked', name: 'Studio could not check this release · Feed check: Not checked' }, fix);
  assert.equal(narrowReleaseChecklistLine(releaseChecklist(more, { deleted: true })).symbol, '–', fix);
});

test('the release checklist uses the five finding kinds and their existing actions', () => {
  const owner = 'ADR 0302 items 48 to 49: check releaseChecklist in feedcheck.js.';
  assert.equal(releaseChecklist(check([])).rows.length, 5, owner);
  const one = releaseChecklist(check([finding('no_tracks', 'add_tracks')]));
  assert.equal(one.title, 'This release needs 1 thing', owner);
  assert.deepEqual(one.rows.map((row) => [row.label, row.mark, row.open?.button ?? null]), [
    ['Tracks', 'cross', 'Add Tracks'], ['Cover image', 'check', null],
    ['Audio file of each track', 'none', null], ['Payment recipient', 'check', null], ['Artist page', 'check', null],
  ], owner);
  const many = releaseChecklist(check([
    finding('no_tracks', 'add_tracks'), finding('no_cover', 'add_a_cover'),
    finding('no_audio_file', 'open_the_track', { entry: 'track-1' }),
    finding('no_audio_file', 'open_the_track', { entry: 'track-2' }),
    finding('no_recipient', 'add_a_recipient'),
  ]));
  assert.deepEqual(many.rows.map((row) => [row.label, row.mark, row.open?.button ?? null]), [
    ['Tracks', 'cross', 'Add Tracks'], ['Cover image', 'cross', 'Add a Cover'],
    ['2 tracks have no audio file', 'none', null], ['Payment recipient', 'cross', 'Add a Recipient'], ['Artist page', 'check', null],
  ], 'ADR 0302 item 48: with no_tracks the audio row shows "–" and has no button. Check releaseChecklist in feedcheck.js.');
  assert.equal(many.title, 'This release needs 3 things', 'ADR 0302 item 48: the title counts only the rows with "×".');
  const audio = releaseChecklist(check([finding('no_audio_file', 'open_the_track', { entry: 'track-1' })]));
  assert.deepEqual([audio.rows[2].mark, audio.rows[2].open.button, audio.rows[2].open.track], ['cross', 'Open the Track', 'track-1'], owner);
});

test('the release list shows at all times with six rows (ADR 0302 items 47 to 48 and 51)', () => {
  const owner = 'ADR 0316 item 3: check releaseChecklist in feedcheck.js.';
  const before = releaseChecklist(null);
  assert.equal(before.title, 'Checking this release…', owner);
  assert.deepEqual(before.rows.map((row) => [row.mark, row.symbol, row.open]), Array(5).fill(['none', '–', null]), owner);
  assert.deepEqual(before.feed, { mark: 'none', symbol: '–', text: 'Checking…', show: false }, owner);
  assert.equal(releaseChecklist(null, { failed: true }).feed.text, 'Not checked', owner);
  const done = releaseChecklist(check([]));
  assert.equal(done.title, 'This release has each thing it needs.', owner);
  assert.deepEqual(done.rows.map((row) => row.symbol), ['✓', '✓', '✓', '✓', '✓'], owner);
  assert.deepEqual(done.feed, { mark: 'check', symbol: '✓', text: 'No problem', show: false }, owner);
  assert.deepEqual(releaseChecklist(check([]), { reading: true }).feed, before.feed, owner);
  assert.deepEqual(releaseChecklist(check([finding('no_cover', null)], { unreadable: ['https://a.example/x.mp3'] })).feed,
    { mark: 'none', symbol: '–', text: '1 address not read', show: true }, owner);
  const mixed = releaseChecklist(check([finding('no_cover', 'add_a_cover'), finding('no_self_link', 'add_the_link')], { unreadable: ['https://a.example/x.mp3'] }));
  assert.equal(mixed.title, 'This release needs 1 thing', owner);
  assert.deepEqual(mixed.feed, { mark: 'cross', symbol: '×', text: '1 finding', show: true }, 'ADR 0302 items 20 and 51: the row "Feed check" of a release counts only the other findings, and no unreadable address.');
  assert.deepEqual(checkRows(check([finding('no_cover', 'add_a_cover'), finding('no_self_link', 'add_the_link')]), { release: true }).map((row) => row.title), ['T no_self_link'], 'ADR 0302 item 51: the sheet of a release leaves out the kinds of the release list.');
});

test('the artist page row gives one button from the repair (ADR 0302 item 48)', () => {
  const owner = 'ADR 0302 item 48: check releaseChecklist in feedcheck.js.';
  const noRole = releaseChecklist(check([finding('no_artist_page', 'make_it_the_artist_link', { second_repair: 'link_a_page' })]));
  assert.equal(noRole.rows[4].open.button, 'Make It the Artist Link', owner);
  assert.equal(noRole.rows[4].open.action, 'repair', owner);
  assert.equal(releaseChecklist(check([finding('no_artist_page', 'link_a_page')])).rows[4].open.button, 'Link a Page', owner);
});

test('the GUID panel asks for the feed title and accepts trimmed text', () => {
  const owner = 'ADR 0249 item 3: check guidChangeView in feedcheck.js.';
  const change = { known: 'old', new: 'new', title: 'This Is It' };
  const view = guidChangeView(change, 'this is it');
  assert.equal(view.title, 'This write changes the GUID', owner);
  assert.equal(view.guids, 'Known: old → New: new', owner);
  assert.deepEqual(view.lines, [
    'Payments from other music feeds that name old stop.',
    'Apps can show the feed as a new show.',
  ], owner);
  assert.equal(view.keep, 'Keep the Old GUID', owner);
  assert.equal(view.prompt, 'Type This Is It to change the GUID', owner);
  assert.equal(view.confirmed, false, owner);
  assert.equal(guidChangeView(change, '  This Is It ').confirmed, true, owner);
  assert.equal(guidChangeView({ ...change, title: null }).prompt, 'Type CHANGE to change the GUID', owner);
  assert.equal(guidChangeView(null), null, owner);
});

test('the other GUID panels have their own text and no keep button', () => {
  const owner = 'ADR 0249 items 8 and 9: fix guidChangeView in feedcheck.js.';
  const replaced = guidChangeView({ kind: 'replaced_file', known: 'old', new: 'new', title: 'Album' }, 'Album');
  assert.equal(replaced.title, 'This move replaces a file with a different GUID', owner);
  assert.deepEqual(replaced.lines, [
    'The address served the GUID old. It then serves new.',
    'Payments that name old stop.',
  ], owner);
  assert.equal(replaced.keep, undefined, owner);
  assert.equal(replaced.confirmed, true, owner);
  const atAddress = guidChangeView({ kind: 'index_address', known: 'old', new: 'new', title: 'Album' }, 'Album');
  assert.equal(atAddress.title, 'Music Index has a different feed at this address', owner);
  assert.deepEqual(atAddress.lines, [
    'Music Index holds old at this address. This feed has new.',
    'Payments that name old stop.',
  ], owner);
  assert.equal(atAddress.keep, undefined, owner);
  assert.equal(atAddress.confirmed, true, owner);
});

test('an artist page finding adds a checklist row', () => {
  const checklist = releaseChecklist(check([finding('no_artist_page', 'link_a_page')]));
  assert.equal(checklist.title, 'This release needs 1 thing');
  assert.deepEqual(checklist.rows.map((row) => [row.label, row.mark, row.open?.button ?? null]), [
    ['Tracks', 'check', null], ['Cover image', 'check', null], ['Audio file of each track', 'check', null],
    ['Payment recipient', 'check', null], ['Artist page', 'cross', 'Link a Page'],
  ]);
});

test('the payment page address mark uses wrong address findings', () => {
  const owner = 'ADR 0219 item 10: check wrongAddressSet in feedcheck.js.';
  assert.deepEqual([...wrongAddressSet(check([
    finding('wrong_address_type', 'use_lnurl_address', { url: 'name@example.com' }),
    finding('no_cover', 'add_a_cover'),
  ]))], ['name@example.com'], owner);
  assert.equal(wrongAddressSet(null).size, 0, owner);
});

test('ADR 0251 items 10 and 11: linked refusals give the Stop panel texts', () => {
  const owner = 'ADR 0251 items 10 and 11: fix linkedRefusalView in feedcheck.js.';
  assert.deepEqual(linkedRefusalView({ title: 'Release', refusal: 'no_artist_page' }), {
    title: 'Release has no other artist page.', line: 'A release needs an artist page.',
    label: 'Artist page', placeholder: 'Select a page', menu: true, newChoice: 'New artist page…',
    link: 'Link and Continue', keep: 'Keep the Release', write: 'Link a page to Release first.',
  }, owner);
  assert.deepEqual(linkedRefusalView({ title: 'Show', refusal: 'no_publisher_page' }), {
    title: 'Show has no other artist, label or publisher page.', line: 'A release needs a page.',
    label: 'Page', placeholder: 'Select a page', menu: true, newChoice: 'New artist page…',
    link: 'Link and Continue', keep: 'Keep the Release', write: 'Link a page to Show first.',
  }, owner);
  assert.equal(linkedRefusalView({ title: 'Release', refusal: 'unknown' }), null, owner);
});

test('an old link GUID uses the target title and the repair route', () => {
  const owner = 'ADR 0247 item 8: fix checkRows in feedcheck.js.';
  const row = checkRows(check([finding('link_guid_old', 'use_the_guid_of', {
    level: 'warning', target_title: 'This Is It', entry: null, url: 'https://music.example/this-is-it.xml',
  })]))[0];
  assert.equal(row.button, 'Use the GUID of This Is It', owner);
  assert.equal(row.action, 'repair', owner);
  assert.deepEqual(row.body, {
    kind: 'link_guid_old', entry: null, url: 'https://music.example/this-is-it.xml',
  }, owner);
});

test('an outside GUID finding gives both repair buttons', () => {
  const owner = 'ADR 0249 item 6: fix checkRows in feedcheck.js.';
  const row = checkRows(check([finding('guid_changed_outside', 'put_back_guid', {
    level: 'warning', known_short: '83685084', second_repair: 'keep_new_guid',
  })]))[0];
  assert.equal(row.button, 'Put Back 83685084', owner);
  assert.equal(row.action, 'repair', owner);
  assert.deepEqual(row.body, { kind: 'guid_changed_outside', entry: null, url: null }, owner);
  assert.equal(row.secondButton, 'Keep the New GUID', owner);
  assert.equal(row.secondAction, 'repair', owner);
  assert.deepEqual(row.secondBody, { kind: 'guid_changed_outside', repair: 'keep_new_guid', entry: null, url: null }, owner);
});
const check = (findings, extra = {}) => ({ revision: 'r1', read_only: false, read: true, unreadable: [], findings, ...extra });

test('the feed check row and count follow ADR 0316', () => {
  const owner = 'ADR 0316 item 3: check feedCheckRow in feedcheck.js.';
  assert.equal(checkCount(null), 0, owner);
  assert.equal(checkCount(check([finding('no_language', 'select_a_language', { level: 'question' })])), 1, owner);
  assert.deepEqual(feedCheckRow(null), { mark: 'none', symbol: '–', text: 'Checking…', show: false }, owner);
  assert.deepEqual(feedCheckRow(null, { failed: true }), { mark: 'none', symbol: '–', text: 'Not checked', show: true }, owner);
  assert.deepEqual(feedCheckRow(check([])), { mark: 'check', symbol: '✓', text: 'No problem', show: false }, owner);
  assert.deepEqual(feedCheckRow(check([finding('no_tracks', null)])), { mark: 'cross', symbol: '×', text: '1 finding', show: true }, owner);
  assert.deepEqual(RELEASE_KINDS, ['no_tracks', 'no_cover', 'no_audio_file', 'no_recipient', 'no_artist_page'], owner);
  assert.equal(checkCount(check([finding('no_tracks', null), finding('no_language', null)]), { release: true }), 1, owner);
  assert.equal(feedCheckRow(check([finding('no_language', null), finding('no_self_link', null)])).text, '2 findings', owner);
  for (const count of [1, 2]) {
    const unreadable = Array.from({ length: count }, (_, i) => `https://a.example/${i}.mp3`);
    assert.deepEqual(feedCheckRow(check([], { unreadable })), {
      mark: 'none', symbol: '–', text: `${count} ${count === 1 ? 'address' : 'addresses'} not read`, show: true,
    }, owner);
  }
  for (const answer of [null, check([]), check([finding('no_language', null)])]) {
    assert.deepEqual(feedCheckRow(answer, { reading: true, failed: true }),
      { mark: 'none', symbol: '–', text: 'Checking…', show: false }, owner);
  }
});

test('the model gives one row for each finding with its level and its button', () => {
  const owner = 'ADR 0174 items 7 and 19: check checkRows in feedcheck.js.';
  const rows = checkRows(check([
    finding('no_self_link', 'add_the_link'),
    finding('http_file', 'use_the_https_address', { entry: 'g-1', url: 'http://a.example/x.mp3' }),
    finding('no_file_size', 'read_the_size', { entry: 'g-1' }),
    finding('no_duration', 'open_the_track', { entry: 'g-2' }),
    finding('no_language', 'select_a_language', { level: 'question' }),
    finding('move_not_confirmed', null),
  ]));
  assert.deepEqual(rows.map((r) => r.button), [
    'Add the Link', 'Use the https Address', 'Read the Size', 'Open the Track', null, 'Select a Language',
  ], owner);
  assert.deepEqual(rows.map((r) => r.level), ['Notice', 'Notice', 'Notice', 'Notice', 'Notice', 'Question'], owner);
  assert.equal(rows[0].title, 'T no_self_link', owner);
  assert.equal(rows[0].reason, 'R no_self_link', owner);
  assert.deepEqual(rows[1].body, { kind: 'http_file', entry: 'g-1', url: 'http://a.example/x.mp3' }, owner);
  assert.equal(rows[1].action, 'repair', owner);
  assert.equal(rows[3].action, 'open-track', owner);
  assert.equal(rows[3].track, 'g-2', owner);
  assert.equal(rows[3].body, null, owner);
  assert.equal(rows[5].action, 'open-language', owner);
  assert.equal(rows[4].action, null, owner);
});

test('the new finding buttons use their required actions', () => {
  const rows = checkRows(check([
    finding('no_tracks', 'add_tracks'), finding('no_cover', 'add_a_cover'),
    finding('no_recipient', 'add_a_recipient'), finding('wrong_address_type', 'use_lnurl_address', { url: 'name@example.com' }),
  ]));
  assert.deepEqual(rows.map((row) => [row.button, row.action]), [
    ['Add Tracks', 'open-tracks'], ['Add a Cover', 'open-cover'],
    ['Add a Recipient', 'open-recipient'], ['Use LNURL Address', 'repair'],
  ]);
});

test('the short address finding has the button Add https:// with the repair action', () => {
  const owner = 'ADR 0245 item 1: check REPAIRS and ACTIONS in feedcheck.js.';
  const rows = checkRows(check([
    finding('short_address', 'add_https', { level: 'stop', url: 'www.a.com', field: 'persons/0/href' }),
  ]));
  assert.equal(rows[0].button, 'Add https://', owner);
  assert.equal(rows[0].action, 'repair', owner);
  assert.equal(rows[0].stop, true, owner);
  assert.deepEqual(rows[0].body, { kind: 'short_address', entry: null, url: 'www.a.com', field: 'persons/0/href' }, owner);
});

test('a read-only feed gives rows with no button', () => {
  const owner = 'ADR 0174 item 20: check checkRows in feedcheck.js.';
  const rows = checkRows(check([finding('no_self_link', null), finding('no_language', null, { level: 'question' })], { read_only: true }));
  assert.equal(rows.length, 2, owner);
  assert.deepEqual(rows.map((r) => r.button), [null, null], owner);
  assert.deepEqual(rows.map((r) => r.action), [null, null], owner);
});

test('warning rows come first and the count includes them', () => {
  const owner = 'ADR 0175 item 7.';
  const rows = checkRows(check([
    finding('no_language', 'select_a_language', { level: 'question' }),
    finding('index_address_differs', null, { url: 'https://old.example/feed.xml' }),
    finding('copy_other_recipients', null, { level: 'warning', report: 'Feed GUID: g-1\nPublic address of the feed: https://a.example/feed.xml\nCopy URL: https://b.example/feed.xml' }),
    finding('no_self_link', 'add_the_link'),
  ]));
  assert.deepEqual(rows.map((row) => row.level), ['Warning', 'Notice', 'Notice', 'Question'], owner);
  assert.equal(checkCount(check([finding('copy_other_recipients', null, { level: 'warning' })])), 1, owner);
});

test('a one-sided page link opens the page write action', () => {
  const row = checkRows(check([finding('unlisted_by_page', null, {
    title: 'HeyCitizen does not list this release.', page_id: 42, page_title: 'HeyCitizen',
  })]))[0];
  assert.equal(row.button, 'Write HeyCitizen…');
  assert.equal(row.action, 'write-page');
  assert.equal(row.pageId, 42);
});

test('stop findings come first and stop the write', () => {
  const rows = checkRows(check([
    finding('no_self_link', 'add_the_link'),
    finding('no_artist_page', 'link_a_page', { level: 'stop' }),
  ]));
  assert.deepEqual([rows[0].level, rows[0].stop, rows[0].button], ['Stops the write', true, 'Link a Page']);
});

test('a no-role artist link gives the repair and the page-link action', () => {
  const owner = 'ADR 0252 item 2: show both link repairs. Fix checkRows in feedcheck.js.';
  const row = checkRows(check([finding('no_artist_page', 'make_it_the_artist_link', {
    level: 'stop', second_repair: 'link_a_page', url: 'https://artist.example/feed.xml',
  })]))[0];
  assert.deepEqual([row.button, row.action, row.body, row.secondButton, row.secondAction], [
    'Make It the Artist Link', 'repair',
    { kind: 'no_artist_page', entry: null, url: 'https://artist.example/feed.xml' },
    'Link a Page', 'open-pages',
  ], owner);
});

test('read-only index findings keep their two sheet actions', () => {
  const rows = checkRows(check([
    finding('no_self_link', null),
    finding('copy_other_recipients', null, { level: 'warning', report: 'Feed GUID: g' }),
    finding('index_address_differs', null, { url: 'https://old.example/feed.xml' }),
  ], { read_only: true }));
  assert.deepEqual(rows.map((row) => row.button), ['Show What to Do', null, 'Show the Ways']);
  assert.deepEqual(rows.map((row) => row.action), ['show-copy', null, 'show-ways']);
  assert.equal(COPY_SHEET_TEXT.title, 'A Copy Pays Other People');
  assert.equal(WAYS_SHEET_TEXT.title, 'Music Index Has Another Address');
});

test('the copy finding carries the complete report text', () => {
  const report = 'Feed GUID: g-1\nPublic address of the feed: https://a.example/feed.xml\nCopy URL: https://b.example/feed.xml';
  const row = checkRows(check([finding('copy_other_recipients', null, { level: 'warning', report })]))[0];
  assert.equal(row.report, report);
  assert.match(row.report, /g-1/);
  assert.match(row.report, /https:\/\/a\.example\/feed\.xml/);
  assert.match(row.report, /https:\/\/b\.example\/feed\.xml/);
});

test('Open the Track has no button for a track with no GUID', () => {
  const rows = checkRows(check([finding('no_duration', 'open_the_track')]));
  assert.equal(rows[0].button, null, 'ADR 0174 item 7: check checkRows in feedcheck.js.');
});

test('durationRow gives singular and plural rows and the read result', () => {
  const owner = 'ADR 0290 items 1 and 4: fix durationRow in feedcheck.js.';
  assert.deepEqual(durationRow(check([finding('no_duration', 'open_the_track', { entry: 'g1' })])), {
    title: '1 track has no duration', button: 'Read the Durations', entries: [{ field: null, entry: 'g1' }], text: null,
  }, owner);
  assert.equal(durationRow(check(Array.from({ length: 5 }, (_, index) => finding('no_duration', 'open_the_track', { entry: `g${index}` })))).title,
    '5 tracks have no duration', owner);
  assert.equal(durationRow(check([finding('no_duration', 'open_the_track', { entry: 'g1' })]), { read: 4, failed: 1 }).text,
    'Studio read 4 durations. 1 file did not load.', owner);
  assert.equal(durationRow(check([])), null, owner);
});

test('the missing date row uses the core release date when it exists', () => {
  const owner = 'ADR 0304 item 7: show the missing date row and its repair; fix pubDateRow in feedcheck.js.';
  const findings = [finding('no_pub_date', 'open_the_track', { entry: 't1' }), finding('no_pub_date', 'open_the_track', { entry: 't2' })];
  assert.deepEqual(pubDateRow(check(findings, { release_date: '2026-10-30T20:00:00+00:00' })), {
    title: '2 tracks have no date', button: 'Use the Release Date', action: 'repair',
    body: { kind: 'no_pub_date', entry: 't1', repair: 'use_the_release_date' },
  }, owner);
  assert.deepEqual(pubDateRow(check(findings)), {
    title: '2 tracks have no date', button: null, action: null, body: null,
  }, owner);
});

test('date findings use the correction repair or open the item track', () => {
  const owner = 'ADR 0304 items 10 and 11: show the core repair or open the item track; fix checkRows in feedcheck.js.';
  const rows = checkRows(check([
    finding('date_not_read', 'correct_the_date', { entry: 't1', correction: 'Sat, 26 Sep 2026 04:20:00 GMT' }),
    finding('date_not_read', 'open_the_track', { entry: 't2', correction: null }),
  ]));
  assert.deepEqual(rows.map((row) => [row.button, row.action, row.track, row.body]), [
    ['Correct the Date', 'repair', null, { kind: 'date_not_read', entry: 't1', url: null, repair: 'correct_the_date' }],
    ['Open the Track', 'open-track', 't2', null],
  ], owner);
});

test('withDurations sets matching item values and leaves other model data unchanged', () => {
  const owner = 'ADR 0290 item 3: fix withDurations in feedcheck.js.';
  const model = { title: 'Album', items: [{ _cid: 1, guid: 'g1', duration_seconds: null }, { _cid: 2, guid: 'g2', duration_seconds: null }], image: 'cover' };
  assert.deepEqual(withDurations(model, new Map([['1', 31], ['2', 42]]), model), {
    title: 'Album', items: [{ _cid: 1, guid: 'g1', duration_seconds: 31 }, { _cid: 2, guid: 'g2', duration_seconds: 42 }], image: 'cover',
  }, owner);
});

test('withDurations skips a duration for a changed address or a changed duration', () => {
  const first = { _cid: 1, enclosure: { url: 'https://example.com/1.mp3' }, duration_seconds: null };
  const second = { ...first, _cid: 2 };
  const sent = { items: [first, second] };
  const current = { items: [
    { ...first, enclosure: { url: 'https://example.com/2.mp3' } },
    { ...second, duration_seconds: 60 },
  ] };
  assert.deepEqual(withDurations(current, new Map([['1', 31], ['2', 42]]), sent), current);
  // A duration that the user typed before the read stays.
  const typed = { items: [{ ...first, duration_seconds: 45 }] };
  assert.equal(withDurations(typed, new Map([['1', 60]]), typed), typed);
});

test('Audio and duration findings use the saved item path for tracks with no GUID or a duplicate GUID', () => {
  const missing = { key: 3, _cid: 13 };
  const first = { key: 0, _cid: 10, guid: 'shared' };
  const second = { key: 1, _cid: 11, guid: 'shared' };
  const model = { items: [first, missing, second] };
  for (const [item, key] of [[missing, 'cid-13'], [second, 'cid-11']]) {
    const audio = finding('no_audio_file', 'open_the_track', { entry: item.guid, field: `items/${item.key}/enclosure` });
    const row = releaseChecklist(check([audio])).rows[2].open;
    assert.equal(row.button, 'Open the Track');
    assert.equal(row.body, null);
    assert.deepEqual(findingTarget(model, row.finding, row.action), { page: 'track', track: key });
    const duration = finding('no_duration', 'open_the_track', { entry: item.guid, field: `items/${item.key}/duration` });
    const [durationFinding] = checkRows(check([duration]));
    assert.equal(durationFinding.button, 'Open the Track');
    assert.deepEqual(findingTarget(model, durationFinding.finding, durationFinding.action), { page: 'track', track: key });
    assert.deepEqual(durationItems(model, durationRow(check([duration])).entries), [item]);
  }
  assert.deepEqual(withDurations(model, new Map([['13', 31], ['11', 42]]), model).items,
    [first, { ...missing, duration_seconds: 31 }, { ...second, duration_seconds: 42 }]);
});

test('the repair labels follow the core names', () => {
  assert.equal(repairLabel('use_the_public_address'), 'Use the Public Address');
  assert.equal(repairLabel(null), null);
  assert.equal(repairLabel('other'), null);
  assert.equal(repairLabel('find_the_guid'), 'Find the GUID');
  assert.equal(repairLabel('remove_the_entry'), 'Remove the Entry');
});

test('page findings use the words of ADR 0256 items 18 and 19', () => {
  const owner = 'ADR 0256 items 18 and 19: show the page finding words and Link a Page. Fix feedcheck.js.';
  assert.deepEqual(PAGE_FINDING_TEXT, {
    no_artist_page: 'This release has no artist page.',
    no_publisher_page: 'This feed has no artist, label or publisher page.',
  }, owner);
  const rows = checkRows(check([
    finding('no_artist_page', 'link_a_page', { title: PAGE_FINDING_TEXT.no_artist_page }),
    finding('no_publisher_page', 'link_a_page', { title: PAGE_FINDING_TEXT.no_publisher_page }),
  ]));
  assert.deepEqual(rows.map((row) => row.button), ['Link a Page', 'Link a Page'], owner);
  assert.deepEqual(rows.map((row) => row.action), ['open-pages', 'open-pages'], owner);
});

test('the refusal panel of Review links a page (ADR 0218 items 1 to 6)', () => {
  const owner = 'ADR 0252 item 2: show the no-role line and repair in Review. Fix pageRefusalView in feedcheck.js.';
  assert.deepEqual(pageRefusalView('no_artist_page', false), {
    title: 'This release has no artist page.',
    line: 'Music Index lists each release under its artist.',
    label: 'Artist page',
    write: 'Link an artist page first.',
    placeholder: 'Select a page',
    button: 'Link and Continue',
    menu: true,
    linkDisabled: true,
    newChoice: 'New artist page…',
    noRole: null,
  }, owner);
  assert.equal(pageRefusalView('no_artist_page', true).linkDisabled, false, owner);
  assert.deepEqual(pageRefusalView('no_artist_page', false, 'Artist').noRole,
    { line: 'The link to Artist has no role.', button: 'Make It the Artist Link' }, owner);
  const show = pageRefusalView('no_publisher_page', false);
  assert.deepEqual([show.title, show.line, show.label, show.write],
    ['This feed has no artist, label or publisher page.', 'Music Index lists each feed under its page.', 'Page', 'Link a page first.'], owner);
  const none = pageRefusalView('no_artist_page', false);
  assert.deepEqual([none.menu, none.button, none.linkDisabled, none.newChoice], [true, 'Link and Continue', true, 'New artist page…'], owner);
  assert.equal(NEW_PAGE_CHOICE, 'new', owner);
  assert.equal(pageRefusalView(null), null, owner);
});

test('each address that a read did not reach gives a notice', () => {
  const rows = unreadableRows(check([], { unreadable: ['https://a.example/x.mp3', 'https://b.example/y.mp3'] }));
  assert.deepEqual(rows.map((r) => r.title), ['https://a.example/x.mp3', 'https://b.example/y.mp3'], 'ADR 0174 item 16');
  assert.equal(rows[0].reason, checkUnreadable());
  assert.equal(rows[0].level, 'Not read');
  assert.equal(checkUnreadable(), 'Studio could not read this address.');
  assert.deepEqual(unreadableRows(null), []);
});

test('the texts of the page follow items 19 to 21', () => {
  const owner = 'ADR 0174 items 19 to 21: check checkTexts in feedcheck.js.';
  const rows = check([finding('no_self_link', 'add_the_link')]);
  assert.deepEqual(checkTexts(rows), { readOnly: null, grant: null, none: null, reading: null }, owner);
  assert.equal(checkTexts(check([])).none, checkNone(), owner);
  assert.equal(checkTexts(rows, { grant: true }).grant, checkGrant(), owner);
  assert.equal(checkTexts(check([finding('no_self_link', null)], { read_only: true })).readOnly, checkReadOnly(), owner);
  assert.equal(checkTexts(check([], { read_only: true }), { grant: true }).grant, null, owner);
  assert.equal(checkTexts(null).none, null, owner);
  assert.equal(checkTexts(check([], { unreadable: ['https://a.example/x.mp3'] })).none, null, 'ADR 0302 item 73: a "Not read" row is a row of the sheet. Check checkTexts in feedcheck.js.');
  assert.equal(checkTexts(check([finding('no_cover', 'add_a_cover')]), { release: true }).none, checkNone(), 'ADR 0302 item 51: the sheet of a release has no finding of the release list.');
  assert.equal('lead' in checkTexts(check([finding('no_self_link', 'add_the_link')])), false, 'ADR 0302 item 21: the sheet has no lead text.');
  assert.notEqual(checkTexts(null).reading, null, owner);
  assert.equal(checkNone(), 'Studio found no problem in this feed.');
});

test('a feed grant is active until it ends', () => {
  const live = [{ item: { guid: 'live-1' }, start: '2026-11-10T10:00:00Z', end: '2026-11-10T11:00:00Z' }];
  const now = Date.parse('2026-11-10T12:00:00Z') / 1000;
  const owner = 'ADR 0328 item 4: check hasFeedGrant in feedcheck.js.';
  assert.equal(hasFeedGrant([{ item_guid: 'live-1', ended_at: null }], live, now), true, owner);
  assert.equal(hasFeedGrant([{ item_guid: 'live-1', ended_at: 5 }], live, now), false, owner);
  assert.equal(hasFeedGrant([{ ended_at: null }], live, now + 3 * 86400), true, owner);
  assert.equal(hasFeedGrant([], live, now), false, owner);
  assert.equal(hasFeedGrant(null, live, now), false, owner);
});

const shortFinding = (extra = {}) => ({
  kind: 'short_address', level: 'stop', title: 'T', reason: 'R', entry: null, repair: 'add_https',
  field: 'items/0/persons/0/href', place: 'Credit · The Doerfels · Information address', url: 'www.doerfelverse.com', ...extra,
});

test('the address panel for one feed gives the texts of ADR 0245 items 6 and 7', () => {
  const owner = 'ADR 0245 items 6 and 7: check addressPanelView in feedcheck.js.';
  const view = addressPanelView([{ feedId: 4, title: 'Bloodshot Lies - The Album', check: check([shortFinding(), finding('no_cover', 'add_a_cover')]) }]);
  assert.equal(view.title, '1 feed has addresses that are not full', owner);
  assert.equal(view.button, 'Add https:// in 1 Feed', owner);
  assert.equal(view.write, 'Repair these addresses first.', owner);
  assert.equal(addressWriteLine(), view.write, owner);
  assert.deepEqual(view.rows.map((row) => [row.feedTitle, row.place, row.address, row.newAddress]), [
    ['Bloodshot Lies - The Album', 'Credit · The Doerfels · Information address', 'www.doerfelverse.com', 'https://www.doerfelverse.com'],
  ], owner);
  assert.deepEqual(view.rows[0].body, { kind: 'short_address', entry: null, url: 'www.doerfelverse.com', field: 'items/0/persons/0/href' }, owner);
});

test('the address panel for two feeds counts the feeds and trims the new address', () => {
  const owner = 'ADR 0245 item 6: check addressPanelView in feedcheck.js.';
  const view = addressPanelView([
    { feedId: 1, title: 'One', check: check([shortFinding({ url: ' doerfelverse.com/artists ' }), shortFinding({ field: 'items/1/persons/0/href' })]) },
    { feedId: 2, title: 'Two', check: check([]) },
    { feedId: 3, title: 'Three', check: check([shortFinding()]) },
  ]);
  assert.equal(view.title, '2 feeds have addresses that are not full', owner);
  assert.equal(view.button, 'Add https:// in 2 Feeds', owner);
  assert.equal(view.rows.length, 3, owner);
  assert.equal(view.rows[0].newAddress, 'https://doerfelverse.com/artists', owner);
  assert.equal(addressPanelView([{ feedId: 2, title: 'Two', check: check([]) }]), null, owner);
  assert.equal(addressPanelView([]), null, owner);
});

test('repairAddresses repairs each row and passes the new revision on', async () => {
  const owner = 'ADR 0245 items 4 and 6: check repairAddresses in feedcheck.js.';
  const view = addressPanelView([
    { feedId: 1, title: 'One', check: check([shortFinding(), shortFinding({ field: 'items/1/persons/0/href' })], { revision: 'r1' }) },
    { feedId: 3, title: 'Three', check: check([shortFinding()], { revision: 'r9' }) },
  ]);
  const calls = [];
  const answers = await repairAddresses(view, async (feedId, body) => {
    calls.push([feedId, body.field, body.revision]);
    return { draft: { feedId }, check: { revision: `${body.revision}+` } };
  });
  assert.deepEqual(calls, [[1, 'items/0/persons/0/href', 'r1'], [1, 'items/1/persons/0/href', 'r1+'], [3, 'items/0/persons/0/href', 'r9']], owner);
  assert.deepEqual([...answers.keys()], [1, 3], owner);
  assert.equal(answers.get(1).check.revision, 'r1++', owner);
});

const peopleAnswer = (people) => ({ people });
const entry = (feedId, findings) => ({ feed_id: feedId, state: findings.length > 0 ? 'needs_correction' : 'correct', findings });

test('the People panel gives the texts of ADR 0245 item 11 for one feed', () => {
  const owner = 'ADR 0245 item 11: check peoplePanelView in feedcheck.js.';
  const view = peoplePanelView(peopleAnswer([{ person_id: 7, name: 'The Doerfels', feeds: [entry(4, [{ kind: 'credit_details', href: true }])] }]), (id) => `Feed ${id}`);
  assert.equal(view.title, '1 feed differs from People', owner);
  assert.equal(view.groups.length, 1, owner);
  assert.equal(view.groups[0].button, 'Use the People Values in 1 Feed', owner);
  assert.deepEqual(view.groups[0].feedIds, [4], owner);
  assert.equal(view.groups[0].entries[0].title, 'Feed 4', owner);
});

test('ADR 0280 item 3: the From People panel counts keys and websites and names Use All', () => {
  const owner = 'ADR 0280 item 3: show each proposal count and Use All.';
  const view = proposalsPanelView({ people: [{ person_id: 7, name: 'Ann Bell', proposals: [
    { kind: 'npub' }, { kind: 'href' }, { kind: 'link' },
  ] }] });
  assert.equal(view.title, 'From People', owner);
  assert.equal(view.groups[0].summary, '1 key, 2 websites', owner);
  assert.equal(view.groups[0].button, 'Use All', owner);
});

test('the People panel for two feeds and two persons counts each feed once', () => {
  const owner = 'ADR 0245 items 11 and 13: check peoplePanelView in feedcheck.js.';
  const view = peoplePanelView(peopleAnswer([
    { person_id: 7, name: 'Ann', feeds: [entry(1, [{ kind: 'credit_role' }]), entry(2, [{ kind: 'credit_role' }]), entry(3, [])] },
    { person_id: 8, name: 'Bob', feeds: [entry(2, [{ kind: 'credit_key' }])] },
    { person_id: 9, name: 'Cy', feeds: [entry(5, [])] },
  ]));
  assert.equal(view.title, '2 feeds differ from People', owner);
  assert.deepEqual(view.groups.map((group) => [group.name, group.button]), [
    ['Ann', 'Use the People Values in 2 Feeds'], ['Bob', 'Use the People Values in 1 Feed'],
  ], owner);
  assert.deepEqual(view.groups[0].feedIds, [1, 2], owner);
  assert.equal(peoplePanelView(peopleAnswer([{ person_id: 9, name: 'Cy', feeds: [entry(5, [])] }])), null, owner);
  assert.equal(peoplePanelView(null), null, owner);
});

test('the People button names People for two feeds of The Doerfels', () => {
  const owner = 'ADR 0246 item 7: check peoplePanelView in feedcheck.js.';
  const view = peoplePanelView(peopleAnswer([{
    person_id: 7,
    name: 'The Doerfels',
    feeds: [
      entry(4, [{ kind: 'credit_details', href: true }]),
      entry(5, [{ kind: 'credit_details', href: true }]),
    ],
  }]));
  assert.equal(view.groups[0].button, 'Use the People Values in 2 Feeds', owner);
});

test('ADR 0257 item 19: a release links artist pages only in the refusal panel', () => {
  const owner = 'ADR 0257 item 19: fix refusalPageCandidates in feedcheck.js.';
  const page = (id, roles, connector = 1) => ({ id, medium: 'publisher', connector_id: connector, publisher_roles: roles });
  const feeds = [page(1, ['artist']), page(2, ['label']), page(3, ['artist'], null), page(4, ['artist', 'label'])];
  const others = [feeds[0], feeds[1]];
  assert.deepEqual(refusalPageCandidates(feeds, 'music', others).map((f) => f.id), [1, 4], owner);
  assert.deepEqual(refusalPageCandidates(feeds, 'musicL', others), others, owner);
  assert.deepEqual(refusalPageCandidates(feeds, 'podcast', others), others, owner);
});


test('ADR 0267 item 9: Review shows the warning code of the core', () => {
  const message = 'ADR 0267 item 9: show the warning without a write block. Extend indexWarningView.';
  assert.deepEqual(indexWarningView('no_tracks_or_payment_split', 'First Album'), {
    title: 'Music Index does not list First Album: it has no track and no payment split.',
    text: 'Add a track or a split. You can write it now and add them later.',
  }, message);
  for (const code of [null, undefined, 'other']) assert.equal(indexWarningView(code, 'First Album'), null, message);
});

test('UI finding 115: a release list row with no repair has no button', () => {
  const fix = 'UI finding 115: give `open` only to a row whose finding has a button. Fix releaseChecklist in feedcheck.js.';
  const check = { findings: [{ kind: 'no_artist_page', level: 'warning', title: 'No artist page', reason: '' }] };
  const row = releaseChecklist(check).rows.find((r) => r.label === 'Artist page');
  assert.equal(row.mark, 'cross', fix);
  assert.equal(row.open, null, fix);
  const repairable = { findings: [{ kind: 'no_artist_page', level: 'warning', title: 'No artist page', reason: '', repair: 'link_a_page' }] };
  assert.equal(releaseChecklist(repairable).rows.find((r) => r.label === 'Artist page').open.button, 'Link a Page', fix);
});


// The hook with a small copy of the Preact state. `pending` holds the requests
// that have no answer yet, and `shown` holds the drafts of the repairs.
function hookHarness() {
  const source = shownSource('app.js');
  const hook = source.slice(source.indexOf('export function useFeedCheck('), source.indexOf('// The width of the column'));
  const slots = [];
  let cursor = 0;
  let effects = [];
  const calls = [];
  const pending = [];
  const shown = [];
  const reloads = [];
  const useState = (initial) => {
    const index = cursor++;
    if (!(index in slots)) slots[index] = initial;
    return [slots[index], (value) => { slots[index] = value; }];
  };
  const useRef = (initial) => {
    const index = cursor++;
    if (!(index in slots)) slots[index] = { current: initial };
    return slots[index];
  };
  const useEffect = (effect, deps) => {
    const index = cursor++;
    if (!slots[index] || deps.some((dep, i) => dep !== slots[index][i])) effects.push(effect);
    slots[index] = deps;
  };
  const api = (path) => {
    calls.push(path);
    return new Promise((resolve, reject) => pending.push({ resolve, reject }));
  };
  const useFeedCheck = new Function('useState', 'useRef', 'useEffect', 'api',
    hook.replace('export function', 'function') + '\nreturn useFeedCheck;')(useState, useRef, useEffect, api);
  const render = (id, model) => {
    cursor = 0;
    effects = [];
    const result = useFeedCheck(id, { status: 'saved', model, saveFirst: async () => true, show: (draft) => shown.push(draft), reload: () => reloads.push(id) });
    effects.forEach((effect) => effect());
    return result;
  };
  const settle = () => new Promise((resolve) => setImmediate(resolve));
  const answer = async (value) => {
    const request = pending.shift();
    if (value instanceof Error) request.reject(value); else request.resolve(value);
    await settle();
  };
  return { source, hook, calls, pending, shown, reloads, render, settle, answer };
}

test('a local answer from before the end of the reads does not replace their findings', async () => {
  const fix = 'ADR 0388 item 18: load again after the reads when the draft changed. Fix readAgain in app.js.';
  const { calls, pending, render, settle, answer } = hookHarness();
  render('a', {});
  await answer(check([]));
  render('a', {});
  const [reads, early] = pending.splice(0);
  reads.resolve(check([finding('no_cover', null)]));
  await settle();
  early.resolve(check([]));
  await settle();
  // The answers are from the earlier draft, so the page still shows "Checking…".
  assert.equal(render('a', null).reading, true, fix);
  assert.equal(calls.at(-1), '/feeds/a/check', fix);
  await answer(check([finding('no_cover', null), finding('no_language', null)]));
  assert.equal(render('a', null).check.findings.length, 2, fix);
  assert.equal(render('a', null).reading, false, fix);
});

test('the page shows Checking… when the user comes back before the end of the reads', async () => {
  const fix = 'ADR 0388 item 70: while the reads run, the row says "Checking…". Fix pendingReads in app.js.';
  const { calls, pending, render, settle, answer } = hookHarness();
  render('a', {});
  await answer(check([]));
  const reads = pending.shift();
  render('b', {});
  await answer(check([]));
  await answer(check([]));
  render('a', {});
  await answer(check([]));
  assert.equal(render('a', null).reading, true, fix);
  reads.resolve(check([finding('no_cover', null)]));
  await settle();
  assert.equal(calls.at(-1), '/feeds/a/check', fix);
  await answer(check([finding('no_cover', null)]));
  const state = render('a', null);
  assert.deepEqual([state.reading, state.check.findings.length], [false, 1], fix);
});

test('a repair of the feed that the user left changes nothing on the open feed', async () => {
  const fix = 'ADR 0388 item 18: a repair answer applies only to its feed. Fix repair in app.js.';
  const { calls, pending, shown, reloads, render, settle, answer } = hookHarness();
  render('a', {});
  await answer(check([]));
  await answer(check([finding('no_cover', null)]));
  render('a', null).repair({ key: 'k', body: { kind: 'no_cover' } });
  await settle();
  const repair = pending.shift();
  render('b', {});
  await answer(check([]));
  await answer(check([]));
  repair.resolve({ draft: { id: 'a' }, check: check([finding('no_cover', null)]) });
  await settle();
  assert.equal(render('b', null).check.findings.length, 0, fix);
  assert.deepEqual(shown, [], fix);
  // The same rule applies when the user is back on the first feed.
  render('a', {});
  await answer(check([]));
  render('a', null).repair({ key: 'k', body: { kind: 'no_cover' } });
  await settle();
  const second = pending.shift();
  render('b', {});
  await answer(check([]));
  render('a', {});
  await answer(check([]));
  second.resolve({ draft: { id: 'a' }, check: check([finding('no_cover', null)]) });
  await settle();
  assert.deepEqual([shown.length, render('a', null).check.findings.length], [0, 0], fix);
  assert.deepEqual(reloads, ['a'], 'The draft of the open feed loads again after its late repair. Fix repair in app.js.');
  render('b', {});
  await answer(check([]));
  const before = calls.length;
  render('b', {});
  assert.equal(calls.length, before + 1, fix);
});

test('a failed local check removes the findings of the earlier draft', async () => {
  const fix = 'ADR 0388 item 70: a failed local check leaves no finding with a button. Fix load in app.js.';
  const { render, answer } = hookHarness();
  render('a', {});
  await answer(check([finding('no_cover', null)]));
  await answer(check([finding('no_cover', null)]));
  render('a', {});
  await answer(new Error('Local check failed'));
  const state = render('a', null);
  assert.equal(state.failed, true, fix);
  assert.equal(state.check, null, fix);
  assert.equal(releaseChecklist(state.check, { failed: true }).title, 'Studio could not check this release.', fix);
});

test('a failure of the reads shows again when the user comes back to the feed', async () => {
  const fix = 'ADR 0388 item 70: a failure stays until the reads succeed. Fix readErrors in app.js.';
  const { calls, pending, render, settle, answer } = hookHarness();
  render('a', {});
  await answer(check([]));
  const reads = pending.shift();
  render('b', {});
  await answer(check([]));
  await answer(check([]));
  reads.reject(new Error('Reads failed'));
  await settle();
  assert.equal(render('b', null).failed, false, fix);
  render('a', {});
  await answer(check([]));
  assert.equal(render('a', null).failed, true, fix);
  assert.equal(calls.filter((path) => path === '/feeds/a/check/reads').length, 1, fix);
  render('a', null).readAgain();
  await settle();
  await answer(check([]));
  assert.equal(render('a', null).failed, false, fix);
});

test('failed reads start the local check again that they replaced', async () => {
  const fix = 'ADR 0388 item 18: each saved change updates the local findings. Fix readAgain in app.js.';
  const { calls, pending, render, settle, answer } = hookHarness();
  render('a', {});
  await answer(check([]));
  await answer(check([finding('no_cover', null)]));
  render('a', {});
  const local = pending.shift();
  render('a', null).readAgain();
  await settle();
  local.resolve(check([]));
  await settle();
  await answer(new Error('Reads failed'));
  assert.equal(calls.at(-1), '/feeds/a/check', fix);
  await answer(check([]));
  const state = render('a', null);
  assert.deepEqual([state.failed, state.reading, state.check.findings.length], [true, false, 0], fix);
});

test('a failed Check Again starts no automatic read later', async () => {
  const fix = 'ADR 0388 item 18: Check Again counts as the read of the page. Fix readAgain in app.js.';
  const { calls, render, settle, answer } = hookHarness();
  render('a', {});
  await answer(new Error('Local check failed'));
  render('a', null).readAgain();
  await settle();
  await answer(new Error('Reads failed'));
  render('a', {});
  await answer(check([]));
  assert.equal(calls.filter((path) => path.endsWith('/reads')).length, 1, fix);
});

test('the hook reads once for each feed ID after a local answer (ADR 0316)', async () => {
  const owner = 'ADR 0316 item 1: read once per feed ID after the first local answer.';
  const { source, hook, calls, pending, render, settle } = hookHarness();
  assert.match(hook, /const readFeeds = useRef\(new Set\(\)\)/, owner);
  assert.match(hook, /if \(!readFeeds.current.has\(feedId\)\)\s*\{\s*readFeeds.current.add\(feedId\);\s*readAgain\(\);/, owner);
  assert.match(source, /releaseChecklist\(check.check, \{[^}]*reading: check.reading/, owner);
  assert.match(source, /feedCheckRow\(check.check, \{[^}]*reading: check.reading/, owner);
  const first = {};
  render('a', first);
  assert.deepEqual(calls, ['/feeds/a/check'], owner);
  pending.shift().resolve(check([]));
  await settle();
  assert.deepEqual(calls, ['/feeds/a/check', '/feeds/a/check/reads'], owner);
  assert.equal(render('a', first).reading, true, owner);
  pending.shift().resolve(check([]));
  await settle();
  assert.equal(render('a', first).reading, false, owner);
  render('a', {});
  pending.shift().resolve(check([]));
  await settle();
  assert.equal(calls.filter((path) => path.endsWith('/reads')).length, 1, owner);
  render('b', {});
  pending.shift().resolve(check([]));
  await settle();
  assert.equal(calls.at(-1), '/feeds/b/check/reads', owner);
  pending.shift().resolve(check([]));
  await settle();
  render('a', {});
  pending.shift().resolve(check([]));
  await settle();
  assert.equal(calls.filter((path) => path.endsWith('/reads')).length, 2, owner);
  render('failed', null);
  render('failed', {});
  pending.shift().reject(new Error('Local check failed'));
  await settle();
  assert.equal(calls.at(-1), '/feeds/failed/check', owner);
  assert.equal(render('failed', null).failed, true, owner);
  render('failed', {});
  pending.shift().resolve(check([]));
  await settle();
  assert.equal(calls.at(-1), '/feeds/failed/check/reads', owner);
  pending.shift().resolve(check([]));
  await settle();
  // A failure of a later local check or of the reads stays visible with its error.
  const rule = 'ADR 0388 item 70: a failed check shows "Not checked" and its error. Fix useFeedCheck in app.js.';
  render('late', {});
  pending.shift().resolve(check([]));
  await settle();
  const reads = new Error('Reads failed');
  pending.shift().reject(reads);
  await settle();
  let late = render('late', null);
  assert.equal(late.failed, true, rule);
  assert.equal(late.error, reads, rule);
  assert.equal(feedCheckRow(late.check, { failed: late.failed }).text, 'Not checked', rule);
  render('late', {});
  pending.shift().resolve(check([]));
  await settle();
  assert.equal(render('late', null).failed, true, rule);
  render('late', null).readAgain();
  await settle();
  pending.shift().resolve(check([]));
  await settle();
  assert.equal(render('late', null).failed, false, rule);
  const local = new Error('Local check failed');
  render('late', {});
  pending.shift().reject(local);
  await settle();
  late = render('late', null);
  assert.equal(late.error, local, rule);
  assert.equal(late.failed, true, rule);
  // An explicit read counts as the one read of the page.
  render('retry', {});
  pending.shift().reject(local);
  await settle();
  render('retry', null).readAgain();
  await settle();
  pending.shift().resolve(check([]));
  await settle();
  render('retry', {});
  pending.shift().resolve(check([]));
  await settle();
  assert.equal(calls.at(-1), '/feeds/retry/check', owner);

  render('old', {});
  const old = pending.shift();
  render('new', {});
  old.resolve(check([]));
  await settle();
  assert.equal(calls.at(-1), '/feeds/new/check', owner);
  pending.shift().resolve(check([]));
  await settle();
  assert.equal(calls.at(-1), '/feeds/new/check/reads', owner);
  pending.shift().resolve(check([]));
  await settle();
});

test('missing files show Warning and the repair from the core (ADR 0352)', () => {
  const findings = ['upload_the_file', 'choose_a_file', null].map((repair, index) => ({
    kind: 'missing_file', level: 'warning', title: 'One: audio file is not on the file host',
    reason: 'Not on the file host (404)', entry: 'one', url: `https://files.example/${index}`,
    field: `items.0.alternate_enclosures.${index}`, place: 'track-audio', repair,
  }));
  const rows = checkRows({ findings });
  assert.deepEqual(rows.map((row) => row.level), ['Warning', 'Warning', 'Warning']);
  assert.deepEqual(rows.map((row) => row.button), ['Upload the File', 'Choose a File…', null]);
  assert.deepEqual(rows.map((row) => row.action), ['repair', 'choose-file', null]);
  assert.equal(rows[1].finding, findings[1]);
  assert.equal(rows[0].body.field, findings[0].field);
});

import { requestFilePicker, subscribeFilePicker } from '../ui/feedcheck.js';
import { shownSource } from './shown.mjs';

test('a missing file request waits for its field picker (ADR 0352)', () => {
  const request = { feedId: 7, finding: { field: 'items/0/image' }, opened: false };
  requestFilePicker(request);
  const wrong = subscribeFilePicker((pending) => {
    if (pending.feedId === 8) pending.opened = true;
  });
  assert.equal(request.opened, false);
  let received;
  const right = subscribeFilePicker((pending) => {
    received = pending;
    pending.opened = true;
  });
  assert.equal(received, request);
  wrong();
  right();
  let repeated = false;
  const later = subscribeFilePicker(() => { repeated = true; });
  assert.equal(repeated, false);
  later();
});

test('a mounted field picker receives a missing file request once (ADR 0352)', () => {
  let count = 0;
  const stop = subscribeFilePicker((request) => {
    count++;
    request.opened = true;
  });
  requestFilePicker({ feedId: 7, opened: false });
  stop();
  const later = subscribeFilePicker(() => { count++; });
  assert.equal(count, 1);
  later();
});

test('read-only date findings keep their group without a repair', () => {
  const answer = check([finding('no_pub_date', 'open_the_track', { entry: 'g1' })], {
    read_only: true, release_date: '2026-10-30T20:00:00+00:00',
  });
  assert.deepEqual(pubDateRow(answer), { title: '1 track has no date', button: null, action: null, body: null });
});

test('read-only duration findings keep their group without a repair', () => {
  const answer = check([finding('no_duration', 'open_the_track', { entry: 'g1' })], { read_only: true });
  assert.equal(durationRow(answer).title, '1 track has no duration');
  assert.equal(durationRow(answer).button, null);
});

test('only releases and playlists have the duration group', () => {
  const answer = check([finding('no_duration', 'open_the_track', { entry: 'g1' })]);
  for (const medium of ['publisher', 'podcast']) assert.equal(durationRow(answer, null, { medium }), null);
  for (const medium of ['music', 'musicL']) assert.ok(durationRow(answer, null, { medium }));
});

test('the Feed Check sheet shows the error and starts no read when it opens', () => {
  const editor = shownSource('editor.js');
  const sheet = editor.slice(editor.indexOf('function FeedCheckSheet('), editor.indexOf('// A draft that cannot open'));
  assert.match(sheet, /error=\$\{check.error\}/);
  assert.match(sheet, /Check Again/);
  const fix = 'ADR 0388 item 18: only Check Again reads again. Fix FeedCheckSheet in editor.js.';
  assert.equal(sheet.split('readAgain').length, 2, fix);
  assert.match(sheet, /onClick=\$\{\(\) => check\.readAgain\(\)\}>\$\{check\.reading \? 'Checking…' : 'Check Again'\}/, fix);
});

test('a read-only feed offers no write of its page', () => {
  const found = { ...finding('unlisted_by_page', null), page_title: 'Label', page_id: 4 };
  assert.equal(checkRows(check([found]))[0].button, 'Write Label…');
  assert.equal(checkRows(check([found], { read_only: true }))[0].button, null, 'ADR 0388 item 22: fix checkRows in feedcheck.js.');
});
