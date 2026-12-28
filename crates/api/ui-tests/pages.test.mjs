import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { pageSequence, settingsTabs, personTabs, trackTabs, trackTabChangeCounts, feedTabChangeCounts, pageNames, tierError, TIERS } from '../ui/pages.js';
import { shownSource } from './shown.mjs';

const FEED_FIELDS = ['title', 'author', 'nostr', 'artwork', 'description', 'link', 'explicit'];
test('pageSequence gives a new copy at each call', () => {
  const a = pageSequence('album');
  const b = pageSequence('album');
  assert.notEqual(a, b, 'ADR 0376 item 65: pageSequence must give a new copy. Fix the function in crates/api/ui/pages.js.');
  a[0].fields.push('extra');
  assert.equal(pageSequence('album')[0].fields.length, FEED_FIELDS.length);
});

test('ChannelFields in editor.js has no field Language', () => {
  const text = shownSource('editor.js');
  const start = text.indexOf('function ChannelFields');
  const end = text.indexOf('\n}\n', start);
  assert.ok(start > 0 && end > start);
  assert.ok(
    !text.slice(start, end).includes('Language'),
    'ADR 0318 item 34: the field Language belongs to the page Feed settings. Remove it from ChannelFields in crates/api/ui/editor.js.',
  );
});

test('the publisher page has no releases section (ADR 0296 item 1)', () => {
  assert.deepEqual(
    pageSequence('publisher').map((s) => s.id),
    ['role', 'channel', 'members', 'feed'],
    'ADR 0296 item 1 and ADR 0349: keep releases and retirement off the publisher page. Fix pages.js.',
  );
});

test('ADR 0349 puts retirement last in Settings only', () => {
  for (const name of ['album', 'podcast', 'publisher', 'playlist']) {
    for (const release of [false, true]) {
      const sections = pageSequence(name, { release });
      assert.ok(!sections.some((section) => section.id === 'retire'));
      assert.equal(sections.at(-1).id, 'feed');
    }
  }
  assert.deepEqual(pageSequence('settings').at(-1), { id: 'retire', tier: 'limits' });
});

test('the page settings gives op3 after locked for an album only', () => {
  const ids = (options) => pageSequence('settings', options).map((s) => s.id);
  const album = ids({ album: true, locked: { value: 'yes' } });
  assert.equal(
    album.indexOf('op3'),
    album.indexOf('locked') + 1,
    'ADR 0076 item 5: the section op3 must come after locked on the page settings of an album. Fix the page settings in crates/api/ui/pages.js.',
  );
  assert.ok(!ids({ album: false }).includes('op3'), 'ADR 0076 item 5: only an album shows op3. Fix the page settings in crates/api/ui/pages.js.');
  assert.ok(!ids().includes('op3'));
  assert.equal(tierError('settings', pageSequence('settings', { album: true })), null);
});

test('the release kind field follows Title in the first tab', () => {
  const owner = 'ADR 0256 item 13: put Kind between Title and Artist on the first tab of a release. Fix pages.js.';
  const fields = pageSequence('album', { release: true })[0].groups.flatMap((group) => group.fields);
  assert.equal(fields[0], 'title', owner);
  assert.equal(fields[1], 'kind', owner);
  assert.ok(fields.indexOf('release-credits') > fields.indexOf('kind'), owner);
  assert.ok(!pageSequence('album', { release: false })[0].fields.includes('kind'), owner);
});

test('Settings has no release kind section', () => {
  assert.ok(!pageSequence('settings', { album: true, release: true }).some((section) => section.id === 'kind'),
    'ADR 0256 item 13: remove Kind from Settings. Fix pages.js.');
});

test('the release kind hint says that the value saves at once', () => {
  const text = shownSource('editor.js');
  assert.ok(text.includes('Saves at once. The feed file has no tag for the kind.'),
    'ADR 0256 item 16: add the save hint to the Kind menu in crates/api/ui/editor.js.');
  assert.ok(!text.includes('Studio shows this kind. The feed file has no tag for it.'),
    'ADR 0256 item 16: remove the old Kind hint from crates/api/ui/editor.js.');
});

for (const server of [true, false]) {
  for (const page of pageNames()) {
    test(`the sections of the page ${page} have tiers that do not go down (server ${server})`, () => {
      const sections = pageSequence(page, { server });
      for (const { id, tier } of sections) {
        assert.ok(
          TIERS.includes(tier),
          `ADR 0376 item 61: on the page ${page}, the section ${id} has no tier of ADR 0376 item 61. Give the section a tier in crates/api/ui/pages.js.`,
        );
      }
      assert.equal(tierError(page, sections), null, tierError(page, sections) ?? '');
    });
  }
}

test('tierError gives a message for a list with a lower tier after a higher tier', () => {
  const message = tierError('album', [
    { id: 'feed', tier: 'setup' },
    { id: 'tracks', tier: 'content' },
  ]);
  assert.equal(
    message,
    'ADR 0376 item 62: on the page album, the section tracks (content) comes after a section of the tier setup. Give the section its tier of ADR 0376 item 61, and put it after each section of a lower tier in crates/api/ui/pages.js.',
  );
});

test('tierError gives a message that names ADR 0376 item 61 for an unknown tier', () => {
  const message = tierError('album', [{ id: 'tracks', tier: 'urgent' }]);
  assert.equal(message, 'ADR 0376 item 61: on the page album, the section tracks has the tier urgent, which is not a tier. Give the section a tier of ADR 0376 item 61, and put it after each section of a lower tier in crates/api/ui/pages.js.');
  assert.equal(tierError('album', [{ id: 'a', tier: 'setup' }, { id: 'b', tier: 'setup' }]), null);
});

test('studio-settings has account only on a server', () => {
  const ids = (server) => pageSequence('studio-settings', { server }).map((s) => s.id);
  assert.deepEqual(ids(true), ['scale', 'lock', 'account', 'apps', 'nostr', 'outside', 'version', 'library', 'unused-folders']);
  // ADR 0176 items 10 and 11: the desktop app has "Collections", and a shell with no list has "Move Studio".
  assert.deepEqual(ids(false), ['scale', 'lock', 'window', 'apps', 'nostr', 'outside', 'version', 'collections', 'library', 'unused-folders']);
  const desktop = pageSequence('studio-settings', { server: false, collections: false });
  assert.equal(desktop.find((s) => s.id === 'move').tier, 'setup');
  assert.equal(tierError('studio-settings', desktop), null);
});

test('a server that holds no assets shows files on this server in the tier limits (ADR 0105 item 17)', () => {
  const sections = pageSequence('studio-settings', { server: true, holdAssets: false });
  assert.deepEqual(sections.map((s) => s.id), ['scale', 'lock', 'account', 'apps', 'nostr', 'outside', 'version', 'files']);
  assert.equal(sections.at(-1).tier, 'limits');
  assert.equal(tierError('studio-settings', sections), null);
  const on = pageSequence('studio-settings', { server: true, holdAssets: true }).map((s) => s.id);
  assert.ok(on.includes('library') && !on.includes('files'));
  const desktop = pageSequence('studio-settings', { server: false, holdAssets: false }).map((s) => s.id);
  assert.ok(desktop.includes('library') && !desktop.includes('files'));
});

test('Settings tabs give the labels and sections of ADR 0166 item 1', () => {
  const desktop = settingsTabs({ server: false });
  assert.deepEqual(desktop.map(({ label }) => label), ['General', 'Nostr', 'Apps', 'Data']);
  assert.deepEqual(desktop.map(({ sections }) => sections.map(({ id }) => id)), [
    ['scale', 'lock', 'window', 'outside', 'version'], ['nostr'], ['apps'], ['collections', 'library', 'unused-folders'],
  ]);
  const server = settingsTabs({ server: true, holdAssets: true });
  assert.deepEqual(server.map(({ label }) => label), ['General', 'Account', 'Nostr', 'Apps', 'Data']);
  assert.deepEqual(server.map(({ sections }) => sections.map(({ id }) => id)), [
    ['scale', 'lock', 'outside', 'version'], ['account'], ['nostr'], ['apps'], ['library', 'unused-folders'],
  ]);
  for (const tabs of [desktop, server, settingsTabs({ server: true, holdAssets: false })]) {
    for (const tab of tabs) assert.equal(tierError(`studio-settings ${tab.label}`, tab.sections), null);
  }
  assert.deepEqual(settingsTabs({ server: true, holdAssets: false }).at(-1).sections.map(({ id }) => id), ['files']);
});

test('hosts starts with cards', () => {
  assert.equal(pageSequence('hosts')[0].id, 'cards');
});

test('track tabs name each section in sequence (ADR 0281 items 1 and 2)', () => {
  const tabs = trackTabs();
  assert.deepEqual(tabs.map(({ id, label }) => [id, label]), [
    ['track', 'Track'], ['credits', 'Credits'], ['lyrics', 'Lyrics'], ['payments', 'Payments'], ['more', 'More'],
  ]);
  assert.deepEqual(pageSequence('track').map(({ tab }) => tab), ['track', 'credits', 'lyrics', 'payments', 'more']);
});

test('track changed places mark their sections (ADR 0281 item 3)', () => {
  const fix = 'ADR 0281 item 3: map changed item paths to track tabs in trackTabChangeCounts of pages.js.';
  assert.deepEqual([...trackTabChangeCounts({ fields: ['items/cid/title'], new_entries: [], removed_from: [] }, 'cid').keys()], ['track'], fix);
  assert.deepEqual([...trackTabChangeCounts({ fields: [], new_entries: ['items/cid/persons/x'], removed_from: [] }, 'cid').keys()], ['credits'], fix);
  assert.deepEqual([...trackTabChangeCounts({ fields: [], new_entries: [], removed_from: ['items/cid/persons'] }, 'cid').keys()], ['credits'], fix);
  assert.deepEqual([...trackTabChangeCounts({ fields: ['items/other/title'], new_entries: [], removed_from: [] }, 'cid').keys()], [], fix);
  assert.deepEqual([...trackTabChangeCounts({ fields: ['items/cid/fundings/0/url'], new_entries: [], removed_from: [] }, 'cid').keys()], ['credits'], fix);
  assert.deepEqual([...trackTabChangeCounts({ fields: ['items/cid/values/0/type'], new_entries: [], removed_from: [] }, 'cid').keys()], ['payments'], fix);
  assert.equal(trackTabChangeCounts({ fields: ['items/cid/title', 'items/cid/description'], new_entries: ['items/cid/persons/x'], removed_from: [] }, 'cid').get('track'), 2, 'ADR 0301 item 7: count each changed place of a tab. Fix trackTabChangeCounts in pages.js.');
});

test('the date of a track is on the tab that Open the Track opens (UI finding 111)', () => {
  const fix = 'UI finding 111: Open the Track opens the tab Track. ADR 0313 item 6: keep pub_date in the groups of the section track in crates/api/ui/pages.js.';
  const track = pageSequence('track').find((s) => s.tab === 'track');
  assert.ok(track.groups.flatMap((group) => group.fields).includes('pub_date'), fix);
  assert.ok(!pageSequence('track').some((s) => s.tab !== 'track' && (s.rows || s.fields || []).includes('pub_date')), fix);
  assert.deepEqual([...trackTabChangeCounts({ fields: ['items/cid/pub_date'], new_entries: [], removed_from: [] }, 'cid').keys()], ['track'], fix);
});

test('the explicit switch of a track is the last field of This track, as on a release (UI finding 246)', () => {
  const fix = 'UI finding 246, ADR 0373 item 37: keep explicit last in the group "This track" in crates/api/ui/pages.js, and map it to the tab Track.';
  const [group] = pageSequence('track').find((s) => s.tab === 'track').groups;
  assert.equal(group.fields.at(-1), 'explicit', fix);
  assert.ok(!pageSequence('track').some((s) => (s.rows || []).includes('explicit')), fix);
  assert.deepEqual([...trackTabChangeCounts({ fields: ['items/cid/explicit'], new_entries: [], removed_from: [] }, 'cid').keys()], ['track'], fix);
});

test('nostr follows author on the three feed pages', () => {
  for (const name of ['album', 'publisher', 'playlist']) {
    const fields = pageSequence(name).find((s) => s.fields).fields;
    assert.equal(fields.indexOf('nostr'), fields.indexOf('author') + 1,
      'ADR 0074 item 19: the row nostr must follow author. Fix FEED_FIELDS in crates/api/ui/pages.js.');
  }
});

test('the person page has more with the tier content before payment (ADR 0182 item 10)', () => {
  const seq = pageSequence('person');
  const more = seq.findIndex((s) => s.id === 'more');
  assert.ok(more >= 0 && seq[more].tier === 'content');
  assert.equal(seq[more + 1].id, 'payment',
    'ADR 0182 item 10: put more before payment. Fix the person page in crates/api/ui/pages.js.');
  assert.equal(tierError('person', seq), null);
});

test('the person page follows ADR 0272 item 11', () => {
  const seq = pageSequence('person');
  assert.deepEqual(seq.map((s) => s.id), ['head', 'profile', 'summary', 'member', 'person-feed', 'new-credits', 'credits', 'where', 'more', 'payment', 'support', 'change', 'delete'],
    'ADR 0272 item 11: keep summary before member and the remaining sections in sequence. Fix the person page in crates/api/ui/pages.js.');
  assert.deepEqual(seq.map((s) => s.tier), ['identity', 'identity', 'identity', 'identity', 'identity', 'identity', 'identity', 'identity', 'content', 'content', 'details', 'setup', 'limits'],
    'ADR 0272 item 11: keep the Profile sections in their required sequence. Fix the person page in crates/api/ui/pages.js.');
  assert.equal(tierError('person', seq), null);
});

test('Profile summary comes before linked pages', () => {
  const seq = pageSequence('person').filter((section) => section.tab === 'profile').map((section) => section.id);
  assert.deepEqual(seq, ['profile', 'summary', 'member'],
    'ADR 0272 item 11: put the Profile summary before Linked artist and label pages. Fix the person page in crates/api/ui/pages.js.');
});

test('Person tabs group the sections by ADR 0305 items 93 to 96', () => {
  const tabs = personTabs();
  assert.deepEqual(tabs.map(({ id, label }) => [id, label]), [
    ['profile', 'Profile'], ['feeds', 'Credits'], ['payment', 'Payment'], ['settings', 'Settings'],
  ]);
  assert.deepEqual(tabs.map(({ sections }) => sections.map(({ id }) => id)), [
    ['profile', 'summary', 'member'], ['person-feed', 'new-credits', 'credits', 'where', 'more'], ['payment', 'support'], ['change', 'delete'],
  ]);
  assert.equal(pageSequence('person')[0].tab, undefined);
  for (const tab of tabs) assert.equal(tierError(`person ${tab.label}`, tab.sections), null);
});

test('a tab change of Settings or of one person page does not ask the leave question', async () => {
  const { isTabChange } = await import('../ui/shell.js');
  const fix = 'ADR 0305 item 96: a tab change keeps the draft. Fix isTabChange in crates/api/ui/shell.js.';
  assert.equal(isTabChange({ name: 'person', id: 4 }, { name: 'person', id: 4, tab: 'payment' }), true, fix);
  assert.equal(isTabChange({ name: 'settings', tab: 'general' }, { name: 'settings', tab: 'data' }), true, fix);
  assert.equal(isTabChange({ name: 'person', id: 4, tab: 'feeds' }, { name: 'person', id: 5, tab: 'payment' }), false,
    `ADR 0116 item 8: a different person is a leave. ${fix}`);
  assert.equal(isTabChange({ name: 'person', id: 4, tab: 'feeds' }, { name: 'people' }), false, fix);
  assert.equal(isTabChange({ name: 'person', id: 4, tab: 'feeds' }, undefined), false, fix);
});

test('release credits replace the author field and the linked pages section', () => {
  const release = pageSequence('album', { release: true });
  assert.ok(!release[0].groups.flatMap((group) => group.fields).includes('author'));
  assert.ok(!release.some(({ id }) => id === 'publishers'));
  for (const name of ['album', 'playlist']) {
    const page = pageSequence(name);
    assert.ok(page[0].fields.includes('author'));
    assert.ok(page.some(({ id }) => id === 'publishers'));
  }
});

test('Payments and Settings give the moved sections in order', () => {
  const owner = 'ADR 0306 and ADR 0349: put Support links on Payments. End Settings with Recommended music, License and retirement. Fix pages.js.';
  assert.deepEqual(pageSequence('recipients').map(({ id }) => id), ['payments', 'fundings'], owner);
  assert.deepEqual(pageSequence('settings', { album: true }).slice(-3).map(({ id }) => id), ['podroll', 'license', 'retire'], owner);
  assert.deepEqual(pageSequence('settings').slice(-3).map(({ id }) => id), ['podroll', 'license', 'retire'], owner);
});

test('a feed page tab counts the changed places of its fields (ADR 0301 items 7 and 8)', () => {
  const fix = 'ADR 0306 item 9 and ADR 0301 item 7: map fundings to recipients in FEED_TAB_FIELDS of crates/api/ui/pages.js.';
  const places = {
    fields: ['title', 'values/0/split', 'persons/c1/role', 'persons/c1/group', 'language', 'live_items/l1/status', 'remote_items/r1/feed_guid', 'items/t1/title'],
    new_entries: ['fundings/f1'],
    removed_from: [],
  };
  const album = ['album', 'lives', 'recipients', 'credits', 'files', 'settings'];
  assert.deepEqual(Object.fromEntries(feedTabChangeCounts(places, album)),
    { album: 3, recipients: 2, credits: 1, settings: 1, lives: 1 }, fix);
  const playlist = ['album', 'tracks', 'recipients', 'files', 'settings'];
  const counts = feedTabChangeCounts(places, playlist);
  assert.equal(counts.get('tracks'), 1, `${fix} A playlist edits remote_items on the tab "Tracks".`);
  assert.equal(counts.get('album'), 4, `${fix} A field whose tab the page does not have counts on the first tab.`);
  assert.equal(counts.get('files'), undefined, `${fix} The tab "Files" edits no field of the model.`);
  assert.equal(feedTabChangeCounts(places, []).size, 0, fix);
});

test('feed changes count on the new tabs', () => {
  const owner = 'ADR 0306 item 9: map fundings to recipients, and podroll and license to settings in FEED_TAB_FIELDS of crates/api/ui/pages.js.';
  const places = { fields: ['fundings/f1/title', 'podroll/remote_items/r1/title', 'license/identifier'], new_entries: [], removed_from: [] };
  const counts = feedTabChangeCounts(places, ['album', 'recipients', 'credits', 'files', 'settings']);
  assert.deepEqual(Object.fromEntries(counts), { recipients: 1, settings: 2 }, owner);
});


test('ADR 0313 item 2 keeps two release groups', () => {
  const fix = 'ADR 0313 item 2: restore the two release groups and their field sequence in pages.js.';
  const section = pageSequence('album', { release: true })[0];
  assert.deepEqual(section.groups, [
    { id: 'release', heading: 'This release', fields: ['title', 'kind', 'artwork', 'description', 'link', 'explicit'] },
    { id: 'links', heading: 'Artist and label', hint: 'Links to other pages', fields: ['release-credits'] },
  ], fix);
  assert.equal(section.fields, undefined, fix);
  const fields = section.groups.flatMap((group) => group.fields);
  const oldFields = ['title', 'kind', 'release-credits', 'artwork', 'description', 'link', 'explicit'];
  assert.deepEqual([...fields].sort(), oldFields.sort(), fix);
  for (const page of ['album', 'publisher', 'playlist']) {
    assert.ok(pageSequence(page).every((section) => !('groups' in section)), fix);
  }
  section.groups[0].fields.push('extra');
  assert.equal(pageSequence('album', { release: true })[0].groups[0].fields.length, 6, fix);
});

test('ReleaseCreditFields leaves its heading to the release group', () => {
  const text = shownSource('editor.js');
  const start = text.indexOf('function ReleaseCreditFields');
  const end = text.indexOf('\n}\n', start);
  assert.ok(start > 0 && end > start);
  assert.ok(!text.slice(start, end).includes('<h2>Credits</h2>'),
    'ADR 0312 item 1: remove the Credits heading from ReleaseCreditFields in editor.js.');
});


test('ADR 0313 items 1 to 4 put feed settings before Feed facts without losing fields', () => {
  const fix = 'ADR 0313 items 1 and 2: put listing in feed.fields before rows, with nostr first for a release. Fix pages.js.';
  for (const [name, options] of [['album', { release: true }], ['album', {}], ['publisher', {}], ['playlist', {}]]) {
    const sequence = pageSequence(name, options);
    const first = sequence.find((section) => section.fields || section.groups);
    const firstFields = first.groups ? first.groups.flatMap((group) => group.fields) : first.fields;
    const feed = sequence.find((section) => section.id === 'feed');
    assert.deepEqual(feed.fields, options.release ? ['nostr', 'listing'] : ['listing'], fix);
    assert.deepEqual(feed.rows, ['facts'], fix);
    assert.ok(!firstFields.includes('listing'), fix);
    assert.equal(options.release ? first.groups[0].fields.at(-1) : firstFields.at(-1), 'explicit', fix);
    const before = options.release
      ? ['title', 'kind', 'release-credits', 'nostr', 'artwork', 'description', 'link', 'listing', 'explicit']
      : ['title', 'author', 'nostr', 'artwork', 'description', 'link', 'listing', 'explicit'];
    assert.deepEqual([...firstFields, ...feed.fields].sort(), before.sort(), fix);
  }
});

test('ADR 0313 item 6 groups track details before files', () => {
  const fix = 'ADR 0313 item 6: restore This track and Files with their fields in pages.js.';
  const section = pageSequence('track')[0];
  assert.deepEqual(section.groups, [
    { id: 'track', heading: 'This track', fields: ['title', 'artwork', 'description', 'pub_date', 'explicit'] },
    { id: 'files', heading: 'Files', fields: ['audio', 'alternates'] },
  ], fix);
  assert.equal(section.fields, undefined, fix);
  section.groups[0].fields.push('extra');
  assert.equal(pageSequence('track')[0].groups[0].fields.length, 5, fix);
});

test('ADR 0314 item 1 uses one group block definition for releases and tracks', () => {
  const source = shownSource('editor.js');
  const fix = 'ADR 0314 item 1: define GroupBlock once with a heading, hint and group. Use it in ChannelFields and TrackPage.';
  assert.equal(source.match(/function GroupBlock\(/g)?.length, 1, fix);
  assert.equal(source.match(/<\$\{GroupBlock\}/g)?.length, 2, fix);
  const block = source.slice(source.indexOf('function GroupBlock('), source.indexOf('function ChannelFields('));
  assert.match(block, /<section class="page-section"><h2>\$\{group.heading\}<\/h2>/, fix);
  assert.match(block, /group.hint && html`<p class="hint">\$\{group.hint\}<\/p>/, fix);
  assert.match(block, /<div class="group">\$\{children\}<\/div>/, fix);
  const channel = source.slice(source.indexOf('function ChannelFields('), source.indexOf('const showSections'));
  const track = source.slice(source.indexOf('function TrackPage('), source.indexOf('function LiveShowsPage('));
  assert.match(channel, /<\$\{GroupBlock\}/, fix);
  assert.match(track, /track: \(s\) => s.groups.map\(\(group\) => html`<\$\{GroupBlock\}/, fix);
});

test('ADR 0314 item 2 removes the headings above release and track groups', () => {
  const source = shownSource('editor.js');
  const fix = 'ADR 0314 item 2: remove the Track heading and the release kind heading. Return group blocks without an outer block.';
  assert.ok(!source.includes('<h2>Track</h2>'), fix);
  const album = source.slice(source.indexOf('function AlbumPage('), source.indexOf('function PlaylistPage('));
  const section = album.slice(album.indexOf('album: (s)'), album.indexOf('publishers:'));
  assert.ok(!section.includes('feedKind(feed).label'), fix);
  assert.match(section, /return release \? fields : html`<section class="page-section"><h2>Album<\/h2>/, fix);
});

test('the lock section needs a lock or a changed lock', () => {
  const hasLock = (options) => pageSequence('settings', options).some(({ id }) => id === 'locked');
  assert.equal(hasLock(), false);
  assert.equal(hasLock({ locked: { value: 'no' } }), true);
  for (const key of ['fields', 'new_entries', 'removed_from']) {
    assert.equal(hasLock({ changedPlaces: { [key]: ['locked'] } }), true);
  }
  assert.equal(hasLock({ changedPlaces: { fields: ['owner'] } }), false);
});

test('the OP3 switch and "Hide from apps" count on their tabs', () => {
  const fix = 'ADR 0375 item 39: read `computed` in countedPlaces. "Hide from apps" is on the first tab.';
  const places = { fields: [], new_entries: [], removed_from: [], computed: ['itunes_block', 'op3'] };
  assert.deepEqual(Object.fromEntries(feedTabChangeCounts(places, ['album', 'settings'])), { album: 1, settings: 1 }, fix);
});
