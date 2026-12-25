import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  NEW_PAGE_PREFIX, releaseCreditFields,
  pageActions, catalogRowMenu, pageSheet, pageNow, pageChoiceRows, pageReleaseRows, previewPath, pageChangeBody,
  startSelection, pageSheetResult, gatherPagesModel, catalogChangeCount, catalogReview,
  pageDropRows, pageDropDecision, topDropChanges, leaveAllBody,
} from '../ui/movepages.js';
import { shownSource } from './shown.mjs';

const roleKinds = {
  artist: { label: 'Artist', dot: 'artist' },
  label: { label: 'Label', dot: 'label' },
  hosting: { label: 'Publisher', dot: 'hosting' },
};
const page = (id, title, roles, extra = {}) => ({
  id, title, medium: 'publisher', publisher_roles: roles, role_kind: roleKinds[roles[0]], connector_id: 'c', ...extra,
});
const feeds = [
  page(1, 'Zed', ['artist'], { parent_ids: [10] }),
  page(2, 'Amy', ['artist']),
  page(10, 'Label A', ['label'], { parent_ids: [20] }),
  page(20, 'Host A', ['hosting']),
  page(30, 'Read Only', ['artist'], { connector_id: null }),
];
const owner = 'ADR 0240 items 12 to 17: the model of the sheet. Fix crates/api/ui/movepages.js.';

const ownerAdd = 'ADR 0254 items 18 to 21: the model of the Add sheet. Fix gatherPagesModel in crates/api/ui/movepages.js.';
test('the Add sheet lists writable pages with no start selection (ADR 0254 items 18 to 21)', () => {
  const level = page(40, 'Publisher A', ['hosting'], { child_ids: [3] });
  const candidates = [
    page(1, 'Artist A', ['artist'], { release_ids: [10, 11] }),
    page(2, 'No Role', [], { release_ids: [12] }),
    page(3, 'Direct child', ['artist'], { parent_ids: [40] }),
    page(4, 'Read Only', ['artist'], { connector_id: null }),
    page(5, 'Label A', ['label']),
    page(6, 'Deeper artist', ['artist'], { parent_ids: [8] }),
    page(8, 'Intermediate label', ['label'], { parent_ids: [40] }),
    { id: 7, title: 'Release', medium: 'music', connector_id: 'c' },
  ];
  const all = [level, ...candidates];
  const model = gatherPagesModel(all, level, 'artist');
  assert.equal(model.title, 'Publish an artist on Publisher A', ownerAdd);
  assert.deepEqual(model.rows.map((row) => row.id), [1, 2], ownerAdd);
  assert.ok(model.rows.every((row) => !row.checked), ownerAdd);
  assert.equal(model.rows[0].role, 'Artist', ownerAdd);
  assert.equal(model.rows[0].releases, 2, ownerAdd);
  assert.equal(model.rows[0].place, 'Independent, self-published', ownerAdd);
  assert.equal(model.rows[1].role, 'No role', ownerAdd);
  assert.equal(model.ready, false, ownerAdd);
  assert.equal(model.button, 'Publish', ownerAdd);
  assert.equal(model.note, null, ownerAdd);
  assert.equal(model.result, null, ownerAdd);
  assert.equal(model.hint, null, ownerAdd);
  assert.deepEqual(model.selectedIds, [], ownerAdd);
  const selected = gatherPagesModel(all, level, 'artist', [1, 2], ' ARTIST ');
  assert.deepEqual(selected.rows.map((row) => row.id), [1], ownerAdd);
  assert.deepEqual(selected.selectedIds, [1, 2], ownerAdd);
  assert.equal(selected.count, 2, ownerAdd);
  assert.equal(selected.ready, true, ownerAdd);
  assert.equal(selected.note, 'A page with no role gets the role Artist.', ownerAdd);
  assert.equal(selected.result, 'All releases of the selected artists are then published by Publisher A.', ownerAdd);
  assert.equal(selected.hint, 'For only some releases, use Change publisher… in the ⋯ menu of the artist.', ownerAdd);
  assert.equal(model.newLabel, '+ Make a new artist page', ownerAdd);
  assert.equal(selected.newLabel, '+ Make a new artist page "ARTIST"', ownerAdd);
  assert.equal(gatherPagesModel(all, level, 'label').title, 'Publish a label on Publisher A', ownerAdd);
  const labels = gatherPagesModel(all, level, 'label', [2]);
  assert.deepEqual(labels.rows.map((row) => row.id), [5, 2], ownerAdd);
  assert.equal(labels.note, 'A page with no role gets the role Label.', ownerAdd);
  assert.equal(labels.result, 'All releases of the selected labels are then published by Publisher A.', ownerAdd);
  assert.equal(labels.hint, 'For only some releases, use Change publisher… in the ⋯ menu of the label.', ownerAdd);
  assert.equal(labels.newLabel, '+ Make a new label page', ownerAdd);
  const sign = gatherPagesModel(all, candidates[4], 'artist', [1]);
  assert.equal(sign.title, 'Sign an artist to Label A', ownerAdd);
  assert.equal(sign.button, 'Sign', ownerAdd);
  assert.equal(sign.result, 'All releases of the selected artists then come out on Label A.', ownerAdd);
  assert.equal(sign.hint, 'For only some releases, use Change label… in the ⋯ menu of the artist.', ownerAdd);
  assert.equal(sign.note, null, ownerAdd);
});

const owner254 = 'ADR 0254 items 22 to 28: the model of the sheets. Fix crates/api/ui/movepages.js.';
const tree = [
  page(1, 'Zed', ['artist'], { parent_ids: [10], release_ids: [101, 102] }),
  page(2, 'Amy', ['artist'], { release_ids: [103] }),
  page(3, 'Bob', ['artist'], { parent_ids: [20] }),
  page(10, 'Label A', ['label'], { parent_ids: [20], child_ids: [1] }),
  page(11, 'Label B', ['label'], { child_ids: [] }),
  page(12, 'Label C', ['label'], { connector_id: null }),
  page(20, 'Host A', ['hosting'], { child_ids: [10, 3] }),
  page(21, 'Host B', ['hosting'], { child_ids: [] }),
  page(30, 'Curator', ['curator']),
  { id: 101, title: 'First', medium: 'music' },
  { id: 102, title: 'Second', medium: 'music' },
  { id: 103, title: 'Third', medium: 'music' },
];
const byId = (id) => tree.find((feed) => feed.id === id);

test('the Add sheet searches and sorts titles with the shared keys', () => {
  const level = page(40, 'Publisher', ['hosting']);
  const candidates = [page(1, 'Beyoncé Volume 10', ['artist']), page(2, 'Beyonce\u0301 Volume 9', ['artist'])];
  const model = gatherPagesModel([level, ...candidates], level, 'artist', [], 'beyonce');
  assert.deepEqual(model.rows.map((row) => row.id), [2, 1]);
});

test('the actions of each rank (ADR 0254 item 23), with no "Also on another label…"', () => {
  const labels = (id) => pageActions(byId(id), tree).map((entry) => entry.label);
  assert.deepEqual(labels(1), ['Change label…', 'Go independent…'], owner254);
  assert.deepEqual(labels(2), ['Sign to a label…', 'Choose a publisher…'], owner254);
  assert.deepEqual(labels(3), ['Sign to a label…', 'Change publisher…'], owner254);
  assert.deepEqual(labels(10), ['Change publisher…'], owner254);
  assert.deepEqual(labels(11), ['Choose a publisher…'], owner254);
  assert.deepEqual(labels(20), [], owner254);
  assert.deepEqual(labels(30), [], owner254);
  assert.ok(!['1', '2', '10', '11'].some((id) => labels(Number(id)).some((text) => /Also on another label/.test(text))), owner254);
  assert.deepEqual(pageActions(byId(1), tree).map((entry) => entry.id), ['change_label', 'go_independent'], owner254);
  assert.deepEqual(pageActions(byId(2), tree).map((entry) => entry.id), ['sign_to_label', 'change_publisher'], owner254);
});

test('an artist with a publisher above it and no label gets Change publisher', () => {
  const artist = page(5, 'Eve', ['artist'], { parent_ids: [20] });
  assert.deepEqual(pageActions(artist, [...tree, artist]).map((entry) => entry.label), ['Sign to a label…', 'Change publisher…'], owner254);
});

test('each sheet has its question and its button (ADR 0254 item 24)', () => {
  const zed = byId(1);
  const sheet = (action) => { const { title, button, role, listTitle, noneHint } = pageSheet(zed, action); return { title, button, role, listTitle, noneHint }; };
  assert.deepEqual(sheet('sign_to_label'), { title: 'Which label releases Zed?', button: 'Sign', role: 'label',
    listTitle: 'Releases on the new label', noneHint: 'Select a label.' }, owner254);
  assert.deepEqual(sheet('change_label'), { ...sheet('sign_to_label'), button: 'Change Label' }, owner254);
  assert.deepEqual(sheet('go_independent'), { title: 'Make Zed independent', button: 'Go Independent', role: null,
    listTitle: 'Releases with no label after the change', noneHint: '' }, owner254);
  assert.deepEqual(sheet('change_publisher'), { title: 'Who publishes Zed?', button: 'Change Publisher', role: 'hosting',
    listTitle: 'Releases that change publisher', noneHint: 'Select a publisher.' }, owner254);
  assert.equal(pageSheet(zed, 'add_label'), null, 'ADR 0257 item 14: no sheet "Also on another label…".');
  assert.equal(pageNow(zed, tree), 'On Label A, published by Host A', owner254);
});

test('the list of labels has only writable pages, and marks the label now (ADR 0254 item 25)', () => {
  const rows = pageChoiceRows(tree, byId(1), 'change_label')[1].rows;
  assert.deepEqual(rows.map(({ id, title, now }) => ({ id, title, now })), [
    { id: 10, title: 'Label A', now: true },
    { id: 11, title: 'Label B', now: false },
  ], owner254);
  assert.equal(rows[0].sub, 'Published by Host A', owner254);
  assert.deepEqual(pageChoiceRows(tree, byId(1), 'change_label', 'label b')[1].rows.map((row) => row.id), [11], owner254);
  assert.deepEqual(pageChoiceRows(tree, byId(1), 'go_independent'), [], owner254);
  const candidates = [page(41, 'Øystein Volume 10', ['label']), page(42, 'Øystein Volume 9', ['label'])];
  assert.deepEqual(pageChoiceRows([...tree, ...candidates], byId(1), 'change_label', 'oy')[1].rows.map((row) => row.id), [42, 41]);
});

test('the list of publishers starts with "Self-published" and marks the publisher now', () => {
  const rows = pageChoiceRows(tree, byId(1), 'change_publisher')[1].rows;
  assert.deepEqual(rows.map(({ id, title, now }) => ({ id, title, now })), [
    { id: null, title: 'Self-published', now: false },
    { id: 20, title: 'Host A', now: true },
    { id: 21, title: 'Host B', now: false },
  ], owner254);
  assert.equal(rows[1].sub, '2 pages', owner254);
  assert.equal(rows[2].sub, '0 pages', owner254);
  assert.equal(pageChoiceRows(tree, byId(2), 'change_publisher')[1].rows[0].now, true, owner254);
  // A label that is also a publisher publishes its own releases.
  const selfHost = page(50, 'Self Host', ['label', 'hosting']);
  assert.equal(pageChoiceRows([...tree, selfHost], selfHost, 'change_publisher')[1].rows[0].now, false, owner254);
  assert.equal(pageNow(selfHost, [...tree, selfHost]), 'Published by Self Host', owner254);
  assert.deepEqual(pageChoiceRows(tree, byId(2), 'change_publisher', 'host b')[1].rows.map((row) => row.id), [21], owner254);
  assert.deepEqual(pageChoiceRows(tree, byId(2), 'change_publisher', 'self published')[1].rows.map((row) => row.id), [null]);
});

test('a page below the page is not in the list', () => {
  const rows = pageChoiceRows(tree, byId(20), 'change_publisher')[1].rows;
  assert.ok(!rows.some((row) => row.id === 10), 'A label below the publisher cannot be its publisher.');
});

test('the release rows show the checks', () => {
  assert.deepEqual(pageReleaseRows(tree, byId(1), [102]), [
    { id: 101, title: 'First', checked: false }, { id: 102, title: 'Second', checked: true },
  ], owner254);
});

test('the preview gives the start selection (ADR 0254 item 28)', () => {
  assert.deepEqual(startSelection({ start_selection: [101] }), [101], owner254);
  assert.deepEqual(startSelection(null), [], owner254);
  assert.equal(previewPath(byId(1), 'change_label', { selected: 10, above: 10 }),
    '/feeds/1/page-change?action=change_label&page=10&above=10', owner254);
  assert.equal(previewPath(byId(1), 'change_publisher', { releases: [] }),
    '/feeds/1/page-change?action=change_publisher&releases=', owner254);
  assert.equal(previewPath(byId(1), 'change_publisher', { releases: [101, 102] }),
    '/feeds/1/page-change?action=change_publisher&releases=101,102', owner254);
  assert.deepEqual(pageChangeBody('change_publisher', null, [101]), { action: 'change_publisher', page: null, releases: [101] }, owner254);
  assert.deepEqual(pageChangeBody('change_label', 11, [101]), { action: 'change_label', page: 11, releases: [101] }, owner254);
});

test('the sheet shows changed place parts from the preview (ADR 0292 item 8)', () => {
  const owner292 = 'ADR 0292 item 8: show each changed place part with its names. Fix pageSheetResult.';
  const zed = byId(1);
  const preview = (extra) => ({ start_selection: [101], result: { place: 'On Label B, published by Host A', place_changes: [
    { part: 'label', now: [], after: ['Label B'] }, { part: 'publisher', now: [], after: ['Host A'] }], changed_releases: 1,
    kept_release_titles: [], nothing_changes: false, ...extra } });
  assert.deepEqual(pageSheetResult(zed, 'change_label', undefined, preview()), { hint: 'Select a label.', after: null, changes: null, keeps: null, ready: false }, owner292);
  assert.equal(pageSheetResult(zed, 'change_publisher', undefined, preview()).hint, 'Select a publisher.', owner292);
  assert.equal(pageSheetResult(zed, 'change_publisher', null, preview({ nothing_changes: true })).hint,
    'Nothing changes. Select a different one or a release.', owner292);
  assert.equal(pageSheetResult(zed, 'change_publisher', null, preview({ nothing_changes: true })).ready, false, owner292);
  assert.equal(pageSheetResult(zed, 'go_independent', undefined, preview({ nothing_changes: true })).hint,
    'Nothing changes. Select a different one or a release.', owner292);
  const one = pageSheetResult(zed, 'change_label', 11, preview({ kept_release_titles: ['Second'] }));
  assert.deepEqual(one, { hint: null, after: ['After: Label: none → Label B', 'After: Publisher: self-published → Host A'], changes: 'Changes 1 release.',
    keeps: 'Second keeps its label.', ready: true }, owner292);
  const two = pageSheetResult(zed, 'change_publisher', 21, preview({ changed_releases: 0, place: 'Independent, published by Host B',
    place_changes: [{ part: 'publisher', now: ['Host A'], after: ['Host B'] }], kept_release_titles: ['A', 'B', 'C'] }));
  assert.deepEqual(two.after, ['After: Publisher: Host A → Host B'], owner292);
  assert.equal(two.changes, 'Changes 0 releases.', owner292);
  assert.equal(two.keeps, 'A, B and C keep their publisher.', owner292);
  assert.equal(pageSheetResult(zed, 'change_label', 11, null).ready, false, owner292);
});

const ownerDrop = 'ADR 0254 items 38 and 39: desktop drops use the row rank and the core preview.';
test('an artist drops on labels and publishers, with the label action of its menu', () => {
  assert.deepEqual(pageDropRows(tree, byId(1), 10), [
    { id: 11, action: 'change_label' },
    { id: 20, action: 'change_publisher' }, { id: 21, action: 'change_publisher' },
  ], ownerDrop);
  assert.deepEqual(pageDropRows(tree, byId(2)), [
    { id: 10, action: 'sign_to_label' }, { id: 11, action: 'sign_to_label' },
    { id: 20, action: 'change_publisher' }, { id: 21, action: 'change_publisher' },
  ], ownerDrop);
  assert.ok(!pageDropRows(tree, byId(3), 20).some((row) => row.id === 20), ownerDrop);
});

test('a label drops only on publishers, and publishers and curators do not drag', () => {
  const curator = page(40, 'Curator', ['curator']);
  const noRole = page(41, 'No role', []);
  const all = [...tree, curator, noRole];
  assert.deepEqual(pageDropRows(all, byId(10), 20), [{ id: 21, action: 'change_publisher' }], ownerDrop);
  for (const source of [byId(20), curator, noRole, { id: 200, medium: 'music' }]) {
    assert.deepEqual(pageDropRows(all, source), [], ownerDrop);
  }
  assert.ok(!pageDropRows(all, byId(2)).some((row) => [40, 41].includes(row.id)), ownerDrop);
});

test('drop targets exclude the source, descendants at each depth, and read-only pages', () => {
  const source = page(50, 'Artist publisher', ['artist', 'hosting']);
  const all = [source,
    page(51, 'Child label', ['label'], { parent_ids: [50] }),
    page(52, 'Deeper publisher', ['hosting'], { parent_ids: [51] }),
    page(53, 'Read only label', ['label'], { connector_id: null }),
    page(54, 'Read only publisher', ['hosting'], { connector_id: null }),
    page(55, 'Other artist publisher', ['artist', 'hosting']),
    page(56, 'Other label publisher', ['label', 'hosting']),
    page(57, 'Other publisher', ['hosting']),
    page(58, 'Curator publisher', ['curator', 'hosting']),
  ];
  assert.deepEqual(pageDropRows(all, source), [
    { id: 56, action: 'sign_to_label' }, { id: 58, action: 'change_publisher' }, { id: 57, action: 'change_publisher' },
  ], ownerDrop);
  const labelPublisher = all.find((feed) => feed.id === 56);
  assert.deepEqual(pageDropRows(all, labelPublisher), [
    { id: 58, action: 'change_publisher' }, { id: 52, action: 'change_publisher' }, { id: 57, action: 'change_publisher' },
  ], ownerDrop);
});

test('a drop changes immediately only when the preview selects each release and changes something', () => {
  const answer = (selection, nothing = false) => ({ start_selection: selection, result: { nothing_changes: nothing } });
  assert.equal(pageDropDecision(byId(1), answer([102, 101])), 'change', ownerDrop);
  assert.equal(pageDropDecision(byId(1), answer([101])), 'sheet', ownerDrop);
  assert.equal(pageDropDecision(byId(1), answer([999, 101])), 'sheet', ownerDrop);
  assert.equal(pageDropDecision(byId(1), answer([101, 101])), 'sheet', ownerDrop);
  assert.equal(pageDropDecision(byId(1), answer([101, 102], true)), 'sheet', ownerDrop);
  assert.equal(pageDropDecision(byId(1), null), 'sheet', ownerDrop);
  const empty = page(50, 'Empty artist', ['artist']);
  assert.equal(pageDropDecision(empty, answer([])), 'change', ownerDrop);
  assert.equal(pageDropDecision(empty, answer([], true)), 'sheet', ownerDrop);
});

test('Walk 2026-11-26 finding 2: the top drop area shows only for a label parent or publisher above', () => {
  const fix = 'Walk 2026-11-26 finding 2: show the top area only for a changed place. Fix topDropChanges in movepages.js.';
  const independent = page(50, 'Independent artist', ['artist']);
  const label = page(51, 'Label', ['label']);
  const publisher = page(52, 'Publisher', ['hosting']);
  const signed = page(53, 'Signed artist', ['artist'], { parent_ids: [51] });
  const published = page(54, 'Published artist', ['artist'], { parent_ids: [52] });
  const publishedLabel = page(55, 'Published label', ['label'], { parent_ids: [52] });
  const nested = page(56, 'Nested artist', ['artist'], { parent_ids: [55] });
  const selfPublisher = page(57, 'Independent publisher artist', ['artist', 'hosting']);
  const curator = page(58, 'Curator', ['curator']);
  const curated = page(59, 'Curated artist', ['artist'], { parent_ids: [58] });
  const all = [independent, label, publisher, signed, published, publishedLabel, nested, selfPublisher, curator, curated];
  for (const source of [independent, label, selfPublisher, curated]) assert.equal(topDropChanges(source, all), false, fix);
  for (const source of [signed, published, publishedLabel, nested]) assert.equal(topDropChanges(source, all), true, fix);
  assert.equal(topDropChanges(page(60, 'Missing parent', ['artist'], { parent_ids: [999] }), all), false, fix);
  assert.equal(topDropChanges(independent), false, fix);
});

test('the top area sends leave_all with each release and no selected page', () => {
  const source = byId(1);
  const body = leaveAllBody(source);
  assert.deepEqual(body, { action: 'leave_all', page: null, releases: [101, 102] }, ownerDrop);
  assert.notEqual(body.releases, source.release_ids, ownerDrop);
  assert.deepEqual(leaveAllBody(page(50, 'Empty label', ['label'])), { action: 'leave_all', page: null, releases: [] }, ownerDrop);
});

const credit = (id, title) => ({ id, title });
const credits = {
  artist: credit(1, 'Zed'), label: credit(10, 'Label A'), publisher: credit(20, 'Host A'),
  follows: credit(20, 'Host A'), publisher_follows: true,
  other_artists: [], other_labels: [], other_publishers: [], alias: null,
};

test('release menus use writable pages and core selections without parent defaults', () => {
  const view = releaseCreditFields(credits, feeds);
  assert.deepEqual(view.menus.map(({ role, value }) => [role, value]), [['artist', '1'], ['label', '10'], ['hosting', '20']]);
  assert.deepEqual(view.menus[0].options.map((option) => option[1]), ['Amy', 'Zed', 'New Artist Page…']);
  assert.deepEqual(view.menus[1].options.at(-2), ['', 'Independent (no label)']);
  assert.deepEqual(view.menus[2].options.at(-2), ['', 'Self-published']);
  for (const menu of view.menus) assert.equal(menu.options.at(-1)[0], `${NEW_PAGE_PREFIX}${menu.role}`);
  const empty = releaseCreditFields({ ...credits, artist: null, label: null, publisher: null, follows: null }, feeds);
  assert.equal(empty.menus[0].placeholder, 'Select an artist page');
  assert.equal(empty.menus[0].value, '');
  assert.ok(!empty.menus[0].options.some(([value]) => value === ''));
  assert.equal(empty.menus[1].value, '');
  assert.equal(empty.menus[2].value, '');
});

test('the core gives the publisher that follows even when the feed tree differs', () => {
  const view = releaseCreditFields({ ...credits, follows: credit(999, 'Other publisher') }, feeds);
  assert.equal(view.follows, 999);
  assert.equal(view.menus[2].hint, null);
  assert.equal(view.followLabel, null);
  const independent = releaseCreditFields({ ...credits, label: null, follows: null }, feeds);
  assert.equal(independent.menus[2].hint, null);
  assert.equal(independent.follows, null);
});

test('a selected publisher uses the core flag and offers the correct follow button', () => {
  const view = releaseCreditFields({ ...credits, publisher_follows: false }, feeds);
  assert.equal(view.menus[2].hint, 'You selected the publisher.');
  assert.equal(view.followLabel, 'Follow the Label Again');
  assert.equal(releaseCreditFields({ ...credits, label: null, publisher_follows: false }, feeds).followLabel, 'Follow the Artist Page Again');
});

test('other linked pages keep their file sequence and names in the hint', () => {
  const view = releaseCreditFields({ ...credits, other_artists: [credit(2, 'Amy'), credit(null, 'Outside artist')] }, feeds);
  assert.equal(view.menus[0].otherHint, 'Also linked in the file: Amy, Outside artist.');
  assert.equal(view.menus[1].otherHint, null);
  const outside = releaseCreditFields({ ...credits, artist: credit(null, 'Outside artist') }, feeds);
  assert.deepEqual(outside.menus[0].options[0], ['external', 'Outside artist', true]);
  assert.equal(outside.menus[0].value, 'external');
  const readOnly = releaseCreditFields({ ...credits, artist: credit(30, 'Read Only') }, feeds);
  assert.deepEqual(readOnly.menus[0].options[0], ['30', 'Read Only', true]);
});

test('the alias section and its hint use the alias that the core gives', () => {
  const view = releaseCreditFields(credits, feeds);
  assert.equal(view.aliasOpen, false);
  assert.equal(view.aliasPlaceholder, 'Zed');
  assert.match(view.aliasHint, /“Zed”/);
  const alias = releaseCreditFields({ ...credits, alias: 'Zed feat. Amy' }, feeds);
  assert.equal(alias.aliasOpen, true);
  assert.equal(alias.alias, 'Zed feat. Amy');
  assert.equal(alias.aliasHint, 'Apps show “Zed feat. Amy” as the artist. The release stays on the artist page above.');
});

test('ADR 0254 item 36: the Catalog count uses API values', () => {
  const answer = { change_set_id: 7, change_set: { id: 7, open: true, operation: { kind: 'catalog' }, catalog_steps: 9,
    feeds: [1, 2].map((feed_id) => ({ feed_id, outcome: { outcome: 'changed' } })),
    catalog_changes: [
      { feed_id: 1, title: 'First', now: 'Independent, self-published', after: 'On Label, published by Publisher' },
      { feed_id: 2, title: 'Second', now: 'Independent, self-published', after: 'On Label, self-published' },
    ],
  } };
  assert.equal(catalogChangeCount(answer.change_set), '2 changes not written');
  assert.equal(catalogChangeCount({ ...answer.change_set, feeds: answer.change_set.feeds.slice(0, 1) }), '1 change not written');
  assert.equal(catalogChangeCount({ ...answer.change_set, open: false }), null);
  assert.equal(catalogChangeCount({ operation: { kind: 'move_pages' }, open: true }), '0 changes not written');
  assert.equal(catalogChangeCount(null), null);
});

test('ADR 0290 items 17 to 19: What changes groups releases below artist rows and names each type', () => {
  const message = 'ADR 0290 items 17 to 19: group releases under their listed artist and name each row type. Fix catalogReview.';
  const kindMessage = 'musicindex ADR 0080 R-WORD-1. Use the type when available in catalogReview.';
  const view = catalogReview({ operation: { kind: 'catalog' }, catalog_changes: [
    { feed_id: 1, title: 'Artist', medium: 'publisher', publisher_roles: ['artist'], role_kind: roleKinds.artist, now: 'On Old, self-published', after: 'On New, published by Publisher', place_changes: [{ part: 'label', now: ['Old'], after: ['New'] }, { part: 'publisher', now: [], after: ['Publisher'] }] },
    { feed_id: 2, title: 'Release', medium: 'music', kind_shown: 'single', artist_page_id: 1, now: 'On Old, self-published', after: 'On New, published by Publisher', place_changes: [{ part: 'publisher', now: [], after: ['Publisher'] }] },
    { feed_id: 3, title: 'Publisher', medium: 'publisher', publisher_roles: ['hosting'], role_kind: roleKinds.hosting, now: null, after: null, place_changes: [] },
    { feed_id: 4, title: 'Other Release', medium: 'music', artist_page_id: null, now: 'Independent, self-published', after: 'Independent, self-published' },
  ] });
  assert.equal(view.title, 'What changes');
  assert.equal(view.feedsTitle, 'Feeds that Studio writes');
  assert.deepEqual(view.rows.map((row) => [row.id, row.title]), [
    [1, 'Artist · Artist'], [3, 'Publisher · Publisher'], [4, 'Other Release'],
  ], kindMessage);
  assert.equal(view.rows[0].foldTitle, '1 release of Artist', message);
  assert.equal(view.rows[0].releases[0].title, 'Release · Single', kindMessage);
  assert.deepEqual(view.rows[0].placeChanges, ['Label: Old → New', 'Publisher: self-published → Publisher'], message);
  assert.deepEqual(view.rows[0].releases[0].placeChanges, ['Publisher: self-published → Publisher'], message);
  assert.deepEqual(view.rows[1].placeChanges, [], message);
  assert.equal(catalogReview({ operation: { kind: 'add' } }), null);
});

test('ADR 0291 items 12 to 14: Catalog Review names only changed place parts', () => {
  const message = 'ADR 0291 items 12 to 14: show changed place parts and use none, self-published, and and. Fix catalogReview.';
  const view = catalogReview({ operation: { kind: 'catalog' }, catalog_changes: [
    { feed_id: 1, title: 'Artist', medium: 'publisher', publisher_roles: ['artist'], place_changes: [
      { part: 'label', now: [], after: ['A', 'B'] },
      { part: 'publisher', now: ['Old'], after: [] },
    ] },
    { feed_id: 2, title: 'Host', medium: 'publisher', publisher_roles: ['hosting'], place_changes: [] },
  ] });
  assert.deepEqual(view.rows[0].placeChanges, ['Label: none → A and B', 'Publisher: Old → self-published'], message);
  assert.deepEqual(view.rows[1].placeChanges, [], message);
});


test('ADR 0267 items 2 to 5: page lists start with New', () => {
  const message = 'ADR 0267 items 2 to 5: page lists start with New. Extend pageChoiceRows and pageSheet.';
  for (const [action, role, title] of [
    ['sign_to_label', 'label', 'Labels'], ['change_label', 'label', 'Labels'], ['change_publisher', 'hosting', 'Publishers'],
  ]) {
    for (const candidates of [tree, [byId(1)]]) {
      for (const query of ['', 'no match']) {
        const groups = pageChoiceRows(candidates, byId(1), action, query);
        assert.deepEqual(groups.map((group) => group.title), ['New', title], message);
        assert.deepEqual(groups[0].rows, [{ id: `new:${role}`, make: true,
          title: `+ Make a new ${role === 'label' ? 'label' : 'publisher'} page` }], message);
      }
    }
  }
  assert.deepEqual(pageChoiceRows(tree, byId(1), 'go_independent'), [], message);
  assert.equal(pageSheet(byId(1), 'sign_to_label').button, 'Sign', message);
});

test('ADR 0322 item 22: an artist-only change shows below the artist page', () => {
  const message = 'ADR 0322 item 22: show the artist change below its page. Fix catalogReview and placePartWord.';
  const view = catalogReview({ operation: { kind: 'catalog' }, catalog_changes: [
    { feed_id: 1, title: 'Artist', medium: 'publisher', publisher_roles: ['artist'], place_changes: [] },
    { feed_id: 2, title: 'Release', medium: 'music', artist_page_id: 1,
      place_changes: [{ part: 'artist', now: [], after: ['Artist'] }] },
  ] });
  assert.deepEqual(view.rows.map((row) => row.id), [1], message);
  assert.deepEqual(view.rows[0].releases.map((row) => row.id), [2], message);
  assert.deepEqual(view.rows[0].releases[0].placeChanges, ['Artist: none → Artist'], message);
});

test('ADR 0349 puts Open before page actions and retirement last', () => {
  assert.deepEqual(catalogRowMenu(byId(2), tree), [
    { id: 'open', label: 'Open' },
    { id: 'sign_to_label', label: 'Sign to a label…' },
    { id: 'change_publisher', label: 'Choose a publisher…' },
    { id: 'retire', label: 'Retire or Remove…', destructive: true, separatorBefore: true },
  ]);
});

test('ADR 0349 gives a publisher only Open and retirement', () => {
  assert.deepEqual(catalogRowMenu(byId(20), tree), [
    { id: 'open', label: 'Open' },
    { id: 'retire', label: 'Retire or Remove…', destructive: true, separatorBefore: true },
  ]);
});

test('ADR 0349 opens Settings and focuses each new retirement heading for two seconds', () => {
  const text = shownSource('app.js');
  const start = text.indexOf("onSelect=${(entry) => {", text.indexOf('items=${rowMenu}'));
  const end = text.indexOf('}}', start);
  const handler = text.slice(start + 'onSelect=${'.length, end + 1);
  const calls = [];
  const pending = [];
  let heading = null;
  const select = new Function('go', 'item', 'document', 'setTimeout', `return (${handler});`)(
    (view) => calls.push(view), { group: 42 },
    { getElementById: (id) => { assert.equal(id, 'section-retire'); return heading; } },
    (callback) => pending.push(callback),
  );
  select({ id: 'retire' });
  assert.deepEqual(calls, [{ name: 'feed', id: 42, page: 'settings' }]);
  pending.shift()();
  assert.equal(pending.length, 1);
  const newHeading = (feed = '42') => ({
    dataset: { feed },
    scrollIntoView: (options) => calls.push(options),
    focus: () => calls.push('focus'),
  });
  heading = newHeading();
  pending.shift()();
  assert.deepEqual(calls.slice(1), [{ block: 'center' }, 'focus']);
  // The same heading gets no second focus, so a focus of the user stays.
  pending.shift()();
  assert.equal(calls.length, 3);
  // The draft replaced the page: the new heading gets the focus.
  heading = newHeading();
  pending.shift()();
  assert.equal(calls.length, 5);
  // The heading of a different feed gets no focus.
  heading = newHeading('7');
  let rest = 0;
  while (pending.length) { pending.shift()(); rest += 1; }
  assert.equal(rest, 37);
  assert.equal(calls.length, 5);
});

test('each release credit menu has a mark when the core names its role', () => {
  const fix = 'ADR 0375 item 36: mark the menu of each role in changed_roles.';
  const credits = { artist: null, label: null, publisher: null, follows: null, publisher_follows: true };
  for (const role of ['artist', 'label', 'hosting']) {
    const { menus } = releaseCreditFields({ ...credits, changed_roles: [role] }, []);
    assert.deepEqual(menus.filter((menu) => menu.changed).map((menu) => menu.role), [role], fix);
  }
  assert.ok(releaseCreditFields(credits, []).menus.every((menu) => !menu.changed), fix);
});
