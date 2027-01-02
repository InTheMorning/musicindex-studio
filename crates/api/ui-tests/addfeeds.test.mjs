// The rules of the Add feeds page and of the form that makes a feed (ADR 0212).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { addMenuEntries, findLabel, addSearchRows, addPageSearchGroups, searchFeedWords, searchFeedTitle, pageSearchPickStep, makePageStep, foundReleaseStep, addRowIsArtist, addSheetRows, addResultMark, addFoundValues, foundPageValues, foundPages, foundIndexPage, makeFields, makeTitle, feedFileStart, freeFeedFile, parentCard, makeTypes, releaseKinds, makeTypeVisible, folderMatchReport, deepFolderReport, skippedFolderReport, startSelection, toggleSelection, feedsLeft } from '../ui/addfeeds.js';

import { releaseAdd } from '../ui/welcome.js';
import { shownSource } from './shown.mjs';

test('feedFileStart gives the file name from the title', () => {
  assert.equal(feedFileStart('Pixel Palace'), 'pixel-palace.xml');
  assert.equal(feedFileStart('Øystein'), 'oystein.xml');
  assert.equal(feedFileStart('Ça va — Live!'), 'ca-va-live.xml');
  assert.equal(feedFileStart('2024: Best Of'), '2024-best-of.xml');
});

test('feedFileStart gives an empty path when the title has no usable character', () => {
  assert.equal(feedFileStart('  '), '');
  assert.equal(feedFileStart(''), '');
  assert.equal(feedFileStart('!!!'), '');
});

test('the search sheet gives the two import rows and hides the folder row without a host', () => {
  assert.deepEqual(addSheetRows(true).map((row) => row.title), ['Add from a File Host Folder…', 'Add from MSP 2.0 Backups…']);
  assert.deepEqual(addSheetRows(false).map((row) => row.title), ['Add from MSP 2.0 Backups…']);
});

const artistPage = { id: 9, medium: 'publisher', connector_id: 1, publisher_roles: ['artist'], role_kind: { dot: 'artist', label: 'Artist' } };

test('the add menu of Releases has the values of ADR 0381 item 24 in their sequence', () => {
  const owner = 'ADR 0381 item 24 gives the Add menu sequence. Fix addMenuEntries in crates/api/ui/addfeeds.js.';
  const entries = addMenuEntries(null);
  assert.deepEqual(entries.map((e) => e.label), ['Release', 'Artist', 'Label', 'Publisher', 'Show', 'Playlist', 'Podcast'], owner);
  assert.deepEqual(entries.map((e) => e.open), ['album', 'publisher', 'publisher', 'publisher', 'show', 'playlist', 'podcast'], owner);
  assert.deepEqual(entries[1].start, { role: 'artist' }, owner);
  assert.deepEqual(entries[2].start, { role: 'label' }, owner);
  assert.deepEqual(entries[3].start, { role: 'hosting' }, owner);
});

test('the add menu of a label page and a publisher page has no Release and no role of the same or a higher rank', () => {
  const owner = 'ADR 0240 item 4: a label page or a publisher page has no Release, and its roles make a page below it. Fix addMenuEntries in crates/api/ui/addfeeds.js.';
  const hosting = { id: 5, medium: 'publisher', connector_id: 1, publisher_roles: ['hosting'] };
  const onHosting = addMenuEntries(releaseAdd(hosting, 'Host'), hosting);
  assert.deepEqual(onHosting.map((e) => e.label), ['Artist', 'Label', 'Show', 'Playlist', 'Podcast'], owner);
  assert.deepEqual(onHosting[0].start, { role: 'artist', below_id: 5 }, owner);
  assert.deepEqual(onHosting[1].start, { role: 'label', below_id: 5 }, owner);
  const label = { ...hosting, id: 6, publisher_roles: ['label'], role_kind: { dot: 'label', label: 'Label' } };
  const onLabel = addMenuEntries(releaseAdd(label, 'Label'), label);
  assert.deepEqual(onLabel.map((e) => e.label), ['Artist', 'Show', 'Playlist', 'Podcast'], owner);
  assert.deepEqual(onLabel[0].start, { role: 'artist', below_id: 6 }, owner);
});

test('the add menu of an artist page keeps Release and no publisher role actions', () => {
  const owner = 'ADR 0240 item 4: an artist page keeps the menu of Releases, and Release has the artist as its parent. Fix addMenuEntries.';
  const onArtist = addMenuEntries(releaseAdd(artistPage, 'Pixel Palace'), artistPage);
  assert.deepEqual(onArtist.map((e) => e.label), ['Release', 'Show', 'Playlist', 'Podcast'], owner);
  assert.deepEqual(onArtist[0].start, { author: 'Pixel Palace', publisher_id: 9 }, owner);
});

test('the add menu of an artist page gives that artist as the start parent of Release', () => {
  const owner = 'ADR 0261 items 2 and 3: Release has the artist page as its parent, and no parent on the top page. Fix addMenuEntries and releaseAdd.';
  const onArtist = addMenuEntries(releaseAdd(artistPage, 'Pixel Palace'));
  assert.equal(onArtist[0].start.publisher_id, 9, owner);
  assert.equal(onArtist[0].start.author, 'Pixel Palace', owner);
  assert.deepEqual(addMenuEntries(releaseAdd(null, '')) [0].start, {}, owner);
  const label = { ...artistPage, publisher_roles: ['label'], role_kind: { dot: 'label', label: 'Label' } };
  assert.deepEqual(addMenuEntries(releaseAdd(label, 'Label'))[0].start, {}, owner);
});

test('no label of an add control has the word "feed" except "feed file"', () => {
  const owner = 'ADR 0261 item 6: a user action does not use the word "feed". Change the label in addfeeds.js or app.js.';
  const labels = [
    ...addMenuEntries(null).map((e) => e.label),
    ...['album', 'publisher', 'show', 'playlist', 'podcast'].flatMap((t) => [makeFields(t).button, makeFields(t).busyLabel, makeFields(t).titleLabel]),
    ...['artist', 'label', 'hosting', undefined].map((r) => makeTitle('publisher', r)),
    makeTitle('show'), makeTitle('playlist'), makeTitle('album'), makeTitle('album', null, 'Pixel Palace'),
  ];
  for (const label of labels) assert.doesNotMatch(label.replace(/feed file/gi, ''), /feed/i, `${owner} Label: ${label}`);
  const source = shownSource('app.js');
  assert.doesNotMatch(source, /\+ Add a Feed|>Add a Feed<|Open the Feed/, owner);
});

test('makeFields gives the fields of each type', () => {
  assert.deepEqual(makeFields('album'), { medium: 'music', titleLabel: 'Title', authorLabel: 'Artist name', role: false, button: 'Make the Release', busyLabel: 'Making the Release…' });
  assert.deepEqual(makeFields('publisher'), { medium: 'publisher', titleLabel: 'Name', authorLabel: null, role: true, button: 'Make the Page', busyLabel: 'Making the Page…' });
  assert.deepEqual(makeFields('show'), { medium: 'music', titleLabel: 'Show title', authorLabel: 'Artist name', role: false, button: 'Make the Show', busyLabel: 'Making the Show…' });
  assert.equal(findLabel('podcast'), null);
  assert.equal(makeTitle('podcast'), 'Make a new podcast');
  assert.deepEqual(makeFields('podcast'), { medium: 'podcast', titleLabel: 'Podcast name', authorLabel: 'Author', role: false, button: 'Make the Podcast', busyLabel: 'Making the Podcast…' });
  assert.deepEqual(makeFields('playlist'), { medium: 'musicL', titleLabel: 'Playlist name', authorLabel: 'Author', role: false, button: 'Make the Playlist', busyLabel: 'Making the Playlist…' });
});

test('folderMatchReport names read-only feeds and reports the file limit (ADR 0243 items 14 and 15)', () => {
  const owner = 'ADR 0243 items 14 and 15: folderMatchReport in crates/api/ui/addfeeds.js gives the folder match report.';
  const result = folderMatchReport({
    not_found: [{ id: 8, title: 'Feed A', url: 'https://example.com/a.xml' }],
    truncated: true,
  });
  assert.equal(result.heading, '1 feed stays read-only. Studio did not find it in this folder.', owner);
  assert.equal(folderMatchReport({ not_found: [{ id: 8 }, { id: 9 }] }).heading, '2 feeds stay read-only. Studio did not find them in this folder.', owner);
  assert.equal(folderMatchReport({ not_found: [] }).heading, null, owner);
  assert.equal(result.notFound[0].url, 'https://example.com/a.xml', owner);
  assert.equal(result.truncatedText, 'Studio stopped at 5000 files. Connect a smaller folder, for example the folder that holds your feeds.', owner);
});

test('a publisher form with a start role hides the Type menu (ADR 0243 item 15)', () => {
  const owner = 'ADR 0243 item 15: makeTypeVisible in crates/api/ui/addfeeds.js hides Type for a publisher form with a start role.';
  assert.equal(makeTypeVisible('publisher', 'hosting'), false, owner);
  assert.equal(makeTypeVisible('publisher'), true, owner);
  assert.equal(makeTypeVisible('album', 'artist'), true, owner);
});

test('makeTypes leaves out album, and release fields have a kind menu', () => {
  const owner = 'ADR 0256 items 2, 6 and 12: keep Album out of Type and give the release fields and Kind values. Fix addfeeds.js and app.js.';
  assert.deepEqual(makeTypes().map(([id]) => id), ['publisher', 'show', 'playlist', 'podcast'], owner);
  for (const [id] of makeTypes()) assert.ok(makeFields(id).button, owner);
  assert.deepEqual(releaseKinds(), [['', 'From the tracks'], ['album', 'Album'], ['ep', 'EP'], ['single', 'Single']], owner);
  assert.deepEqual(makeFields('album'), { medium: 'music', titleLabel: 'Title', authorLabel: 'Artist name', role: false, button: 'Make the Release', busyLabel: 'Making the Release…' }, owner);
  const source = shownSource('app.js');
  assert.match(source, /body\.kind = releaseKind \|\| null/, owner);
  assert.match(source, /body\.publisher_id = parentId/, owner);
  assert.match(source, /label="Kind" value=\$\{releaseKind\}/, owner);
  const form = source.slice(source.indexOf('function MakeFeedForm'), source.indexOf('// Choose a feed file'));
  // ADR 0261 item 12: the fields follow the parent card and the row of Music Index.
  const release = form.slice(form.lastIndexOf('if (isRelease) {'));
  const fieldOrder = [release.indexOf('<${ParentCard'), release.indexOf('title: find.button'), release.indexOf('${titleField}'),
    release.indexOf('label="Kind"'), release.indexOf('${authorField}'), release.indexOf('${hostField}'), release.indexOf('${feedFile}')];
  assert.ok(fieldOrder.every((position, index) => position >= 0 && (index === 0 || fieldOrder[index - 1] < position)),
    'ADR 0261 items 9, 11 and 12: the release form shows the parent card, the row Find a Release to Copy, then Title, Kind, Artist name, File host and Feed file. Fix MakeFeedForm in crates/api/ui/app.js.');
});

test('the sheet title names the parent, or has no parent (ADR 0261 item 8)', () => {
  const owner = 'ADR 0261 item 8: the title is "New release for {parent}", or "New release" with no parent. Fix makeTitle in crates/api/ui/addfeeds.js.';
  assert.equal(makeTitle('album', null, 'Pixel Palace'), 'New release for Pixel Palace', owner);
  assert.equal(makeTitle('album', null, null), 'New release', owner);
  assert.equal(makeTitle('album'), 'New release', owner);
  assert.equal(makeTitle('publisher', 'hosting'), 'Make a new publisher page',
    'ADR 0253 item 11: name the publisher page. Fix makeTitle in crates/api/ui/addfeeds.js.');
});

test('the parent card shows the page, and no card when there is no parent (ADR 0261 items 9 and 10)', () => {
  const owner = 'ADR 0261 items 9 and 10: the parent card gives the name and the type of the page, or null with no parent. Fix parentCard in crates/api/ui/addfeeds.js.';
  const feeds = [{ id: 9, medium: 'publisher', connector_id: 1, publisher_roles: ['artist'], role_kind: { dot: 'artist', label: 'Artist' }, roles_confirmed: true, title: 'Pixel Palace' }];
  const card = parentCard(feeds, 9);
  assert.equal(card.title, 'Pixel Palace', owner);
  assert.equal(card.typeLabel, 'Artist', owner);
  assert.equal(parentCard(feeds, null), null, owner);
  assert.equal(parentCard(feeds, undefined), null, owner);
  assert.equal(parentCard(feeds, 77), null, owner);
});

test('the release form cannot make a release with no parent (ADR 0261 item 10)', () => {
  const owner = 'ADR 0261 item 10: with no parent the card says "No artist page", has Select…, and Make the Release stays off. Fix MakeFeedForm in crates/api/ui/app.js.';
  const source = shownSource('app.js');
  const form = source.slice(source.indexOf('function ParentCard'), source.indexOf('// Choose a feed file'));
  assert.match(form, /'No artist page'/, owner);
  assert.match(form, /'Change…' : 'Select…'/, owner);
  assert.match(form, /\(!isRelease \|\| parentId !== null\)/, owner);
  assert.match(form, /if \(isRelease && parentId === null\) return;/, owner);
});

test('the release form has no "Start from" and no route field from (ADR 0261 item 13)', () => {
  const owner = 'ADR 0261 item 13: the copy of a release is gone. Remove "Start from", startChoices and the field from. Do not bring them back.';
  const source = shownSource('app.js');
  const addfeeds = shownSource('addfeeds.js');
  assert.doesNotMatch(source, /Start from|startChoices|body\.from(?!_found)\b/, owner);
  assert.doesNotMatch(addfeeds, /Start from|startChoices/, owner);
});

test('each add form shows the role rows of its kind and each row with no role (ADR 0297 item 2)', () => {
  const owner = 'ADR 0297 item 2: a form shows only the results of its kind. Fix addSearchRows in crates/api/ui/addfeeds.js.';
  const rows = [
    { feed_guid: 'a', kind: { type: 'role', roles: ['artist'] } },
    { feed_guid: 'l', kind: { type: 'role', roles: ['label'] } },
    { feed_guid: 'i', kind: { type: 'inferred_artist' } },
    { feed_guid: 'n', kind: { type: 'no_role' } },
  ];
  const ids = (type, role) => addSearchRows(rows, type, role).map((row) => row.feed_guid);
  assert.deepEqual(ids('album'), ['a', 'i', 'n'], owner);
  assert.deepEqual(ids('publisher', 'artist'), ['a', 'i', 'n'], owner);
  assert.deepEqual(ids('publisher', 'label'), ['l', 'n'], owner);
  assert.deepEqual(ids('show'), ['n'], owner);
  assert.deepEqual(ids('playlist'), ['n'], owner);
});

test('page search groups collection pages, publisher feeds, and releases (ADR 0298 items 1 to 6)', () => {
  const owner = (item, fix) => `ADR 0298 item ${item}: ${fix} Fix addPageSearchGroups in crates/api/ui/addfeeds.js.`;
  const rows = [
    { feed_guid: 'own', title: 'Music Index copy of My Label', in_studio_id: 1, writable: true, kind: { roles: ['label'] }, link: { role_text: 'Label' } },
    { feed_guid: 'locked', title: 'Locked Label', in_studio_id: 2, writable: false, kind: { roles: ['label'] }, link: { role_text: 'Label' } },
    { feed_guid: 'unrelated', title: 'Artist Page', in_studio_id: 3, writable: true, kind: { roles: ['artist'] }, link: { role_text: 'Artist' } },
    { feed_guid: 'outside', title: 'Their Label', kind: { roles: ['label'] }, link: { role_text: 'Label' } },
    { feed_guid: 'yours', title: 'My Own Feed', yours: true, kind: { roles: ['artist'] }, link: { role_text: 'Artist' } },
  ];
  const collectionFeeds = [
    { id: 1, medium: 'publisher', title: 'My Label', connector_id: 1, publisher_roles: ['label'], role_kind: { dot: 'label', label: 'Label' } },
    { id: 2, medium: 'publisher', title: 'Locked Label', connector_id: null, publisher_roles: ['label'], role_kind: { dot: 'label', label: 'Label' } },
    { id: 3, medium: 'publisher', title: 'Artist Page', connector_id: 1, publisher_roles: ['artist'], role_kind: { dot: 'artist', label: 'Artist' } },
    { id: 4, medium: 'publisher', title: 'Label Page with no role', connector_id: 1, publisher_roles: [] },
    { id: 5, medium: 'publisher', title: 'No Host Page', connector_id: null, publisher_roles: [] },
    { id: 6, medium: 'publisher', title: 'Label-only collection page', connector_id: 1, publisher_roles: ['label'], role_kind: { dot: 'label', label: 'Label' } },
  ];
  const groups = addPageSearchGroups(rows, [
    { feed_guid: 'album', title: 'Album', artist: 'Ann', track_count: 4, kind_shown: 'ep' },
    { feed_guid: 'single', title: 'Single', artist: 'Bea', kind_shown: 'single' },
    { feed_guid: 'unknown', title: 'Unknown', artist: 'Cy' },
    { feed_guid: 'list', title: 'List', kind_shown: 'playlist' },
    { feed_guid: 'title-only', title: 'Title only', kind_shown: null },
    { feed_guid: 'guid-only', kind_shown: 'unknown', feed_url: 'https://feeds.example/a.xml' },
    { feed_guid: 'old-kind', title: 'Old kind', kind_shown: 'release' },
  ], collectionFeeds, 'label', 'label');
  assert.deepEqual(groups.map((group) => group.id), ['collection', 'publishers', 'releases'], owner(1, 'Show three named groups and hide empty groups.'));
  assert.deepEqual(groups[0].rows.map((row) => [row.id, row.typeLabel]), [[1, 'Label'], [2, 'Label'], [4, 'Feed'], [6, 'Label']], owner(2, 'Show writable collection pages with the requested role or no role, including pages absent from Music Index.'));
  assert.deepEqual(groups[1].rows.map((row) => [row.feed_guid, row.roleLabel]), [['outside', 'Label'], ['yours', 'Artist']], owner(2, 'Exclude collection pages from Music Index group 3, including read-only matches.'));
  assert.deepEqual(groups[1].rows.map((row) => [row.action, row.line]), [
    ['make-page', 'Makes a new label page from it'], ['add', null],
  ], owner(3, 'Give other rows a make-page line and Yours rows the add action.'));
  assert.deepEqual(groups[2].rows.map(({ kindLabel, label, summary }) => [kindLabel, label, summary]), [
    ['EP', 'EP · Ann', 'Album'],
    ['Single', 'Single · Bea', 'Single'],
    [null, 'Cy', 'Unknown'],
    ['Playlist', 'Playlist', 'List'],
    [null, 'Title only', null],
    [null, 'Untitled release', null],
    [null, 'Old kind', null],
  ], 'musicindex ADR 0080 R-WORD-1. Use the type when available in addPageSearchGroups.');
  assert.equal(groups[2].rows[5].address, 'https://feeds.example/a.xml', 'Show the address of a release with no title. Use searchFeedTitle.');
});

test('page search uses the match form of a collection title', () => {
  const feeds = [
    { id: 1, medium: 'publisher', title: 'Øystein' },
    { id: 2, medium: 'publisher', title: 'Ægir' },
  ];
  const [group] = addPageSearchGroups([], [], feeds, 'artist', 'o');
  assert.deepEqual(group.rows.map((row) => row.id), [1]);
});

test('page search selects the step for each result group', () => {
  const groups = addPageSearchGroups([
    { feed_guid: 'outside', title: 'Outside' },
    { feed_guid: 'yours', title: 'Yours', yours: true },
  ], [{ feed_guid: 'release', title: 'Release' }], [], 'artist');
  const publishers = groups.find((group) => group.id === 'publishers');
  const releases = groups.find((group) => group.id === 'releases');
  assert.equal(pageSearchPickStep(publishers.id, publishers.rows[0]), 'copy');
  assert.equal(pageSearchPickStep(publishers.id, publishers.rows[1]), 'add');
  assert.equal(pageSearchPickStep(releases.id, releases.rows[0]), 'found');
});

test('the found release step gives a line, card, or name action (ADR 0298 items 7 to 12)', () => {
  const owner = (item, fix) => `ADR 0298 item ${item}: ${fix} Fix foundReleaseStep in crates/api/ui/addfeeds.js.`;
  const named = foundReleaseStep('label', { title: 'Album B' }, [
    { feed_guid: 'page', title: 'North Label', rel: 'label', role_label: 'Label', host: 'label.example' },
  ]);
  assert.match(named.line, /Album B names this publisher feed/, owner(8, 'Explain the named page.'));
  assert.deepEqual(named.card, { feed_guid: 'page', title: 'North Label', rel: 'label', role_label: 'Label', host: 'label.example', roleLabel: 'Label' }, owner(8, 'Give the named page card and role words.'));
  assert.equal(named.makeNew, true, owner(10, 'Offer a new page when a name start value exists.'));
  assert.equal(named.button, 'Make a New Label Page', owner(10, 'Name the new page button.'));
  assert.deepEqual(named.back, { label: '‹ Results', summary: 'Album B' }, owner(7, 'Give the row that returns to results.'));
  const unavailable = foundReleaseStep('artist', { title: 'Album C' }, [{ feed_guid: 'LOCKED', title: 'My old artist page', rel: 'artist' }], [
    { podcast_guid: 'locked', connector_id: null },
  ]);
  assert.equal(unavailable.card.stateLine, 'No role · No file host',
    'ADR 0381 items 63 and 66. Show the missing parts on the named page card.');
  const noName = foundReleaseStep('label', { title: 'Album D' }, []);
  assert.match(noName.line, /names no publisher feed and no label/, owner(11, 'Explain that the release gives no name.'));
  assert.equal(noName.makeNew, false, owner(11, 'Hide the new page action without a start name.'));
  assert.equal(noName.typeName, true, owner(11, 'Offer Type the Name.'));
  assert.equal(noName.button, 'Type the Name', owner(11, 'Name the button that opens the form.'));
  assert.equal(foundReleaseStep('artist', { title: 'Album E', artist: 'Ann' }).makeNew, true, owner(10, 'Offer a new page when the Artist name is available.'));
});

test('an artist row of a release form opens the releases of that artist (ADR 0297 item 13)', () => {
  const owner = 'ADR 0297 item 13: an artist row gives the releases of the artist. Fix addRowIsArtist in crates/api/ui/addfeeds.js.';
  assert.equal(addRowIsArtist({ kind: { type: 'role', roles: ['artist', 'label'] } }), true, owner);
  assert.equal(addRowIsArtist({ kind: { type: 'inferred_artist' } }), true, owner);
  assert.equal(addRowIsArtist({ kind: { type: 'role', roles: ['label'] } }), false, owner);
  assert.equal(addRowIsArtist({ feed_guid: 'f' }), false, owner);
});

test('found-feed marks and copy values use the route fields', () => {
  assert.equal(addResultMark({ yours: true }), 'Yours');
  assert.equal(addResultMark({ in_studio_id: 8 }), 'In Studio');
  assert.equal(addResultMark({ yours: true, in_studio_id: 8 }), 'Yours · In Studio');
  assert.deepEqual(addFoundValues({ title: 'Release', artist: 'Ann' }, { author: 'Ann' }), { title: 'Release', author: 'Ann' });
});

test('the add sheet uses the Music Index routes and removes the old row message', () => {
  const source = shownSource('app.js');
  assert.match(source, /\/musicindex\/releases\//);
  assert.match(source, /\/feeds\/copy-preview\?url=/);
  assert.match(source, /body\.copy_from = copyFrom/);
  assert.doesNotMatch(source, /Select a release\. This row is not a release\./);
  assert.doesNotMatch(source, /name === 'add-feed'/);
});


const releasePreview = { author: 'Ann', link: 'https://ann.example', recipients: 2, title: 'Album B' };

test('a found release gives the artist form the artist, the website and the recipients', () => {
  const owner = 'ADR 0297 item 19: the Artist form takes author, link and recipients. Fix foundPageValues in crates/api/ui/addfeeds.js.';
  const values = foundPageValues('artist', releasePreview, {});
  assert.equal(values.title, 'Ann', owner);
  assert.equal(values.website, 'https://ann.example', owner);
  assert.equal(values.copiesRecipients, true, owner);
  assert.equal(values.line, 'Takes the artist of Album B. Links Album B to this page.', owner);
  assert.equal(values.emptyLine, '', owner);
});

test('a found release gives the label form no value and asks for the name', () => {
  const owner = 'ADR 0297 items 19 and 20: the Label form has no start value. Fix foundPageValues in crates/api/ui/addfeeds.js.';
  const values = foundPageValues('label', releasePreview, {});
  assert.deepEqual([values.title, values.website, values.copiesRecipients], ['', '', false], owner);
  assert.equal(values.emptyLine, 'Album B does not name its label. Type the name.', owner);
});

test('a found release gives the hosting form no value and asks for the host', () => {
  const owner = 'ADR 0297 items 19 and 20: the host is a person, not the owner of the feed. Fix foundPageValues in crates/api/ui/addfeeds.js.';
  const values = foundPageValues('hosting', releasePreview, {});
  assert.deepEqual([values.title, values.website, values.copiesRecipients], ['', '', false], owner);
  assert.equal(values.emptyLine, 'Type the name of the person who hosts Album B.', owner);
  assert.equal(values.line, 'Takes the publisher of Album B. Links Album B to this page.',
    'ADR 0298 item 13: page form text calls role hosting publisher. Fix foundPageValues in crates/api/ui/addfeeds.js.');
});

test('the page of Music Index is an artist page when its title is the artist', () => {
  const owner = 'ADR 0297 item 17: the page that Music Index gives for a found feed. Fix foundIndexPage in crates/api/ui/addfeeds.js.';
  const values = { publisher_feed_guid: 'p1', publisher_feed_title: 'Brandon James Seyferth' };
  assert.deepEqual(foundIndexPage(values, 'brandon james  seyferth'), { feed_guid: 'p1', feed_url: null, title: 'Brandon James Seyferth', roles: ['artist'], role_label: 'Artist' }, owner);
  assert.equal(foundIndexPage(values, 'Someone Else').role_label, null, owner);
  assert.equal(foundIndexPage({ ...values, publisher_feed_title: 'A & B' }, 'A and B').role_label, 'Artist');
  assert.equal(foundIndexPage({}, 'Ann'), null, owner);
  assert.equal(foundIndexPage(null, 'Ann'), null, owner);
});

test('an unread feed gives only the artist name to the artist form', () => {
  const owner = 'ADR 0297 item 22: with no feed file only the Artist form gets a value. Fix foundPageValues in crates/api/ui/addfeeds.js.';
  const failed = { failed: true, title: 'Album B', author: '' };
  const artist = foundPageValues('artist', failed, { artist: 'Ann' });
  assert.equal(artist.title, 'Ann', owner);
  assert.equal(artist.website, '', owner);
  assert.equal(artist.line, 'Studio could not read the feed file of Album B. Only the name is copied.', owner);
  assert.equal(foundPageValues('hosting', failed, { artist: 'Ann' }).title, '', owner);
  assert.equal(foundPageValues('label', failed, { artist: 'Ann' }).title, '', owner);
});

test('the page list keeps the pages of the role and the pages with no role', () => {
  const owner = 'ADR 0297 item 17: keep the pages with the role or with no rel. Fix foundPages in crates/api/ui/addfeeds.js.';
  const pages = [
    { feed_guid: 'a', roles: ['artist'] },
    { feed_guid: 'b', roles: ['label'] },
    { feed_guid: 'c' },
    { feed_guid: 'd', roles: ['artist', 'label'] },
    { roles: ['artist'] },
  ];
  assert.deepEqual(foundPages(pages, 'artist').map((p) => p.feed_guid), ['a', 'c', 'd'], owner);
  assert.deepEqual(foundPages(pages, 'hosting').map((p) => p.feed_guid), ['c'], owner);
  assert.deepEqual(foundPages(null, 'artist'), [], owner);
});

test('finding 62: a new feed gets a feed file name that its file host does not have', () => {
  const message = 'Finding 62: propose a free name, because the core refuses a path that a feed of the same file host has. Fix freeFeedFile.';
  const feeds = [
    { connector_id: 1, path: 'sink-or-swim-ep.xml' },
    { connector_id: 1, path: 'sink-or-swim-ep-2.xml' },
    { connector_id: 2, path: 'overboard.xml' },
  ];
  assert.equal(freeFeedFile('Sink or Swim (EP)', feeds, 1), 'sink-or-swim-ep-3.xml', message);
  assert.equal(freeFeedFile('Overboard', feeds, 1), 'overboard.xml', message);
  assert.equal(freeFeedFile('Overboard', feeds, 2), 'overboard-2.xml', message);
  assert.equal(freeFeedFile('', feeds, 1), '', message);
});

test('a card and a publisher feed row give the role words (ADR 0298 items 3 and 8)', () => {
  const message = 'ADR 0298 items 3 and 8: give the screen words of each role of the feed. Fix addPageSearchGroups and foundReleaseStep in crates/api/ui/addfeeds.js.';
  const step = foundReleaseStep('label', { title: 'Album' }, [{ feed_guid: 'g-1', title: 'Nathan Abbott', role_label: 'Label · Publisher' }], []);
  assert.equal(step.card.roleLabel, 'Label · Publisher', message);
  const groups = addPageSearchGroups([{ feed_guid: 'g-2', title: 'Inferred', kind: { type: 'inferred_artist' }, link: { role_text: 'Artist' }, in_studio_id: null }], [], [], 'artist');
  assert.equal(groups[0].rows[0].roleLabel, 'Artist', message);
});

test('deepFolderReport names the skipped folders and gives a next step', () => {
  const owner = 'ADR 0322 items 2 and 3: give the deep folder report. Give the folder count, paths, remaining count and the hint that names + Add a File Host.';
  assert.equal(deepFolderReport(), null, owner);
  assert.equal(deepFolderReport({ deep_folder_count: 0 }), null, owner);
  for (const [count, limited, words] of [
    [1, false, '1 folder'], [3, false, '3 folders'],
    [1, true, '1 or more folders'], [3, true, '3 or more folders'],
  ]) {
    const paths = ['a/b/c/d/e/f'];
    const report = deepFolderReport({ deep_folder_count: count, deep_folders: paths, file_limit_reached: limited });
    const one = count === 1 && !limited;
    assert.equal(report.heading, `Studio did not look in ${words}, because ${one ? 'it is' : 'they are'} too deep below the start folder:`, owner);
    assert.deepEqual(report.paths, paths, owner);
    assert.equal(report.more, count > 1 ? `and ${count - 1} more` : null, owner);
    assert.equal(report.action, '+ Add a File Host', owner);
    assert.equal(report.hint, `To see the feeds in ${one ? 'it' : 'them'}, select + Add a File Host and give the folder that holds the feeds.`, owner);
  }
  const paths = Array.from({ length: 20 }, (_, index) => `${index}/b/c/d/e/f`);
  const report = deepFolderReport({ deep_folder_count: 25, deep_folders: paths });
  assert.deepEqual(report.paths, paths, owner);
  assert.equal(report.more, 'and 5 more', owner);
});

const sameGuidFiles = [
  { path: 'z.xml', same_guid_group: 0 },
  { path: 'b.xml', same_guid_group: null },
  { path: 'a.xml', same_guid_group: 0 },
  { path: 'd.xml', same_guid_group: 1 },
  { path: 'c.xml', same_guid_group: 1 },
  { path: 'e.xml' },
];

test('startSelection selects the first path of each GUID group', () => {
  const fix = 'ADR 0322 item 6: select the first sorted path of each group and all ungrouped paths. Fix startSelection.';
  assert.deepEqual(startSelection(sameGuidFiles), ['a.xml', 'b.xml', 'c.xml', 'e.xml'], fix);
  assert.deepEqual(startSelection([]), [], fix);
  assert.equal(sameGuidFiles[0].path, 'z.xml', fix);
});

test('toggleSelection replaces only the selected GUID group and clears one path', () => {
  const fix = 'ADR 0322 item 6: replace only the selected group. Fix toggleSelection.';
  const chosen = startSelection(sameGuidFiles);
  const next = toggleSelection(sameGuidFiles, chosen, 'z.xml');
  assert.deepEqual(next, ['b.xml', 'c.xml', 'e.xml', 'z.xml'], fix);
  assert.deepEqual(toggleSelection(sameGuidFiles, next, 'c.xml'), ['b.xml', 'e.xml', 'z.xml'], fix);
  assert.deepEqual(toggleSelection(sameGuidFiles, [], 'b.xml'), ['b.xml'], fix);
  assert.deepEqual(chosen, ['a.xml', 'b.xml', 'c.xml', 'e.xml'], fix);
});

test('feedsLeft removes each added feed and each file with its GUID', () => {
  const fix = 'ADR 0383 item 145: a file with the GUID of an added feed must go out of the list. Fix feedsLeft.';
  const paths = (added) => feedsLeft(sameGuidFiles, added).map((feed) => feed.path);
  assert.deepEqual(paths(['z.xml']), sameGuidFiles.map((feed) => feed.path).filter((path) => !['a.xml', 'z.xml'].includes(path)), fix);
  assert.equal(paths(['b.xml']).length, sameGuidFiles.length - 1, fix);
  assert.equal(paths([]).length, sameGuidFiles.length, fix);
});

test('skippedFolderReport gives the paths and the remaining count', () => {
  const report = skippedFolderReport({ skipped_folder_count: 3, skipped_folders: ['a', 'b'] });
  assert.deepEqual(report.paths, ['a', 'b']);
  assert.match(report.heading, /3 folders/);
  assert.equal(report.more, 'and 1 more');
  assert.equal(skippedFolderReport(), null);
});

test('the collection search includes pages that need a step (ADR 0350)', () => {
  const feed = { id: 8, title: 'Elijah Lied', medium: 'publisher', connector_id: null, publisher_roles: [] };
  const groups = addPageSearchGroups([{ feed_guid: 'same', in_studio_id: 8 }], [], [feed,
    { ...feed, id: 9, publisher_roles: ['label'], role_kind: { dot: 'label', label: 'Label' } }], 'artist', 'elija');
  assert.equal(groups.length, 1);
  assert.equal(groups[0].title, 'In your collection');
  assert.equal(groups[0].rows.length, 1);
  assert.equal(groups[0].rows[0].stateLine, 'No role · No file host');
  assert.equal(groups[0].rows[0].action, 'make-page-step');
  assert.equal(groups[0].rows[0].button, 'Make It an Artist Page…');
  const step = makePageStep(feed, 'artist');
  assert.equal(step.title, 'Make Elijah Lied an artist page');
  assert.equal(step.roleLine, 'Studio gives this feed the role artist.');
  assert.equal(step.hostPicker, true);
  assert.equal(step.hostGroups.at(-1).rows.at(-1).label, 'Connect the File Host of This File');
  assert.equal(step.button, 'Make It an Artist Page');
  assert.equal(makePageStep({ ...feed, publisher_roles: ['artist'], role_kind: { dot: 'artist', label: 'Artist' } }, 'artist').roleLine, null);
  assert.equal(makePageStep({ ...feed, connector_id: 1 }, 'artist').hostPicker, false);
  const ready = addPageSearchGroups([], [], [{ ...feed, connector_id: 1, publisher_roles: ['artist'], role_kind: { dot: 'artist', label: 'Artist' } }], 'artist');
  assert.equal(ready[0].rows[0].action, 'open');
  assert.equal(ready[0].rows[0].button, null);
  const pending = { ...feed, has_host: true, publisher_roles: ['artist'], role_kind: { dot: 'artist', label: 'Artist' } };
  assert.equal(makePageStep(pending, 'artist').hostPicker, false);
  assert.equal(addPageSearchGroups([], [], [pending], 'artist')[0].rows[0].action, 'open');
});

test('the search line uses the kind and artist when available', () => {
  const fix = 'musicindex ADR 0080 R-WORD-1. Use the supplied kind and artist in searchFeedWords.';
  const artist = 'Ann Walker';
  assert.equal(searchFeedWords({ kind_shown: 'single', artist }).line, 'Single · Ann Walker', fix);
  assert.equal(searchFeedWords({ kind_shown: null, artist }).line, 'Ann Walker', fix);
  assert.equal(searchFeedWords({ kind_shown: 'playlist', artist }).line, 'Playlist · Ann Walker', fix);
  assert.equal(searchFeedWords({ kind_shown: null }).line, '', fix);
});

test('the new feed form uses its only host and offers a choice with two', async () => {
  const { makeHostSelection } = await import('../ui/addfeeds.js');
  assert.deepEqual(makeHostSelection([], 2), { id: null, showPicker: false });
  assert.deepEqual(makeHostSelection([{ id: 1 }], 2), { id: 1, showPicker: false });
  assert.deepEqual(makeHostSelection([{ id: 1 }, { id: 2 }], 2), { id: 2, showPicker: true });
});

test('a named page opens in Studio or uses the page result action', async () => {
  const { foundPageAction } = await import('../ui/addfeeds.js');
  assert.deepEqual(foundPageAction({ feed_guid: 'g' }, [{ id: 7, podcast_guid: 'g', connector_id: 3, publisher_roles: ['artist'] }]), { type: 'open', id: 7 });
  assert.equal(foundPageAction({ feed_guid: 'g', yours: true }, []).type, 'copy');
  assert.equal(foundPageAction({ feed_guid: 'g' }, []).type, 'copy');
});

test('a search result with no title shows words and its address', () => {
  const fix = 'Do not show a GUID as the title. Give the words and the address in searchFeedTitle.';
  const row = { title: ' ', feed_guid: 'guid', feed_url: 'https://example.test/feed.xml' };
  assert.deepEqual(searchFeedTitle(row), { title: 'Untitled release', address: row.feed_url }, fix);
  assert.deepEqual(searchFeedTitle({ ...row, kind_shown: 'playlist' }), { title: 'Untitled playlist', address: row.feed_url }, fix);
  assert.deepEqual(searchFeedTitle({ ...row, title: ' One ' }), { title: 'One', address: null }, fix);
  assert.deepEqual(searchFeedTitle({ feed_guid: 'guid' }), { title: 'Untitled release', address: null }, fix);
});

test('the title of the add sheet follows its import form', () => {
  const fix = 'Give the import mode to makeTitle. The sheet uses the title of the form that it shows.';
  assert.equal(makeTitle('album', null, 'Ann', 'folder'), 'Add from a File Host Folder', fix);
  assert.equal(makeTitle('album', null, 'Ann', 'msp'), 'Add from MSP 2.0 Backups', fix);
  assert.equal(makeTitle('album', null, 'Ann', null), 'New release for Ann', fix);
});

test('the search hint counts selected feeds outside the current list', async () => {
  const { hiddenFeedSelection } = await import('../ui/addfeeds.js');
  const rows = [{ feed_guid: 'one' }];
  assert.equal(hiddenFeedSelection(['one'], rows), null);
  assert.equal(hiddenFeedSelection(['one', 'two'], rows), '1 selected feed is not in this list');
  assert.equal(hiddenFeedSelection(['two', 'three'], rows), '2 selected feeds are not in this list');
});
