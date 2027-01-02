import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import test from 'node:test';
import * as add from '../ui/addfeeds.js';
import { hostOf } from '../ui/failures.js';
import { trackAudioNotice } from '../ui/audio.js';
import { t } from '../ui/text.js';
import { shownSource } from './shown.mjs';

const ui = new URL('../ui/', import.meta.url);
const source = (name) => shownSource(name);
const app = source('app.js');
const editor = source('editor.js');

test('ADR 0379. Each People path in the UI has a route.', () => {
  const router = source('../src/lib.rs');
  const routes = new Set(Array.from(router.matchAll(/\.route\(\s*"(\/people\/[^"]+)"/g),
    ([, path]) => path.replace(/\{\w+\}/g, '{}')));
  const paths = new Set();
  for (const file of readdirSync(ui).filter((name) => name.endsWith('.js'))) {
    for (const [path] of source(file).matchAll(/\/people\/\$\{[^}`]+\}(?:\/(?:[\w-]+|\$\{[^}`]+\}))*/g)) {
      paths.add(path.replace(/\$\{[^}]+\}/g, '{}'));
    }
  }
  // The generic link routes validate these link kinds in people.rs.
  for (const [path, route] of [
    ['/people/{}/keys', '/people/{}/{}'],
    ['/people/{}/wallets', '/people/{}/{}'],
    ['/people/{}/credit-names/{}', '/people/{}/{}/{}'],
  ]) {
    if (routes.has(route)) routes.add(path);
  }
  assert.ok(paths.has('/people/{}/changes/preview'));
  assert.deepEqual([...paths].filter((path) => !routes.has(path)), [],
    'ADR 0379. Restore missing People routes in lib.rs.');
});

function findSheet({ request, type = 'publisher', feeds = [], embedded = false, parentOpen }) {
  const start = app.indexOf('function AddFindSheet(');
  const body = app.slice(start, app.indexOf('  const content = html', start));
  const calls = [];
  const opened = [];
  const effects = [];
  const writes = [];
  const dialog = { open: true, close: () => { dialog.open = false; } };
  const globals = {
    useSheet: () => ({ current: dialog }),
    useState: (value) => [value, (next) => writes.push(next)],
    useRef: (current) => ({ current }),
    useEffect: (effect) => effects.push(effect),
    useLayoutEffect: (effect) => effects.push(effect),
    useFieldList: () => ({}),
    useLookup: () => ({ rows: null }),
    api: (path, options) => { calls.push(path); return request(path, options); },
    hostOf,
    ...add,
  };
  const render = new Function(...Object.keys(globals),
    body + '\nreturn { copy, found, pick, addAddress, close };\n}\nreturn AddFindSheet;')(...Object.values(globals));
  const picked = [];
  const added = [];
  const reloaded = [];
  const sheet = render({
    open: true, type, role: 'artist', feeds, embedded, parentOpen, fields: { query: '', open: false }, onOpen: (id) => opened.push(id),
    onPick: (value) => picked.push(value), onAdded: (value) => added.push(value),
    onImported: () => reloaded.push(true),
  });
  effects.forEach((effect) => effect());
  return { ...sheet, calls, writes, picked, added, reloaded, opened, dialog };
}

const row = { feed_guid: 'release', feed_url: 'https://feed.example/album.xml', artist: 'Ann' };

test('ADR 0381 item 66. Closing the sheet invalidates a copy preview.', async () => {
  let answer;
  const sheet = findSheet({ request: () => new Promise((resolve) => { answer = resolve; }) });
  const copied = sheet.copy(row);
  sheet.close();
  answer({});
  await copied;
  assert.deepEqual(sheet.picked, [], 'ADR 0381 item 66. Skip the form when the sheet closes.');
});

test('ADR 0381 item 66. A new selection invalidates the artist list.', async () => {
  let answer;
  const sheet = findSheet({
    type: 'album',
    request: (path) => path.includes('/releases/')
      ? new Promise((resolve) => { answer = resolve; })
      : Promise.resolve({}),
  });
  sheet.pick({ feed_guid: 'artist', kind: { type: 'inferred_artist' } }, false);
  await sheet.copy(row);
  answer({ feeds: ['old'] });
  await new Promise(setImmediate);
  assert.ok(!sheet.writes.some((value) => value?.feeds?.includes('old')),
    'ADR 0381 item 66. Skip an artist list from an earlier selection.');
});

test('ADR 0381 item 66. Only the latest selection updates an open dialog.', async () => {
  const answers = new Map();
  const sheet = findSheet({
    request: (path) => path.startsWith('/musicindex/values/') ? Promise.resolve({})
      : new Promise((resolve) => answers.set(new URL(path, 'https://studio.example').searchParams.get('url'), resolve)),
  });
  const next = { ...row, feed_guid: 'next', feed_url: 'https://feed.example/next.xml' };
  const first = sheet.found(row);
  await new Promise(setImmediate);
  const second = sheet.found(next);
  await new Promise(setImmediate);
  answers.get(row.feed_url)({});
  await first;
  assert.equal(sheet.dialog.open, true);
  assert.equal(sheet.writes.some((value) => value?.picked), false,
    'ADR 0381 item 66. Skip the first result while the second selection runs.');
  assert.equal(sheet.writes.filter((value) => typeof value === 'boolean').at(-1), true,
    'ADR 0381 item 66. Keep the busy state until the second selection ends.');
  answers.get(next.feed_url)({});
  await second;
  assert.deepEqual(sheet.writes.filter((value) => value?.picked).map(({ picked }) => picked.found.guid), ['next'],
    'ADR 0381 item 66. Show the result of the second selection.');
  assert.equal(sheet.writes.at(-1), false, 'ADR 0381 item 66. Clear the busy state after the second selection.');
});

test('ADR 0381 item 66. A closed parent dialog invalidates an embedded copy.', async () => {
  let answer;
  let open = true;
  const sheet = findSheet({
    embedded: true,
    parentOpen: () => open,
    request: () => new Promise((resolve) => { answer = resolve; }),
  });
  const copied = sheet.copy(row);
  open = false;
  answer({});
  await copied;
  assert.deepEqual(sheet.picked, [],
    'ADR 0381 item 66. Check the parent dialog before an embedded selection fills the form.');
});

test('ADR 0381 item 66. Closing the sheet invalidates a named page read.', async () => {
  let answer;
  const sheet = findSheet({
    request: (path) => {
      if (path.endsWith('/page')) return new Promise((resolve) => { answer = resolve; });
      if (path.startsWith('/feeds/copy-preview')) return Promise.resolve({ pages: [{ feed_guid: 'page', title: 'Ann' }] });
      return Promise.resolve({});
    },
  });
  const found = sheet.found(row);
  await new Promise(setImmediate);
  sheet.close();
  answer({ image_url: 'cover' });
  await found;
  assert.ok(!sheet.writes.some((value) => value?.picked),
    'ADR 0381 item 66. Skip the release step after the sheet closes.');
});

test('ADR 0381 item 66. A completed import reloads the collection after close.', async () => {
  let answer;
  const sheet = findSheet({ request: () => new Promise((resolve) => { answer = resolve; }) });
  const imported = sheet.addAddress(row.feed_url);
  sheet.close();
  answer({ added: [{ id: 1 }] });
  await imported;
  assert.deepEqual([sheet.added.length, sheet.reloaded.length], [0, 1],
    'ADR 0381 item 66. Reload the collection and skip navigation after close.');
});

test('ADR 0381 item 62. A failed copy reads values that were skipped.', async () => {
  const values = { description: 'About Ann', image_url: 'https://img.example/ann.png', website: 'https://ann.example' };
  const sheet = findSheet({
    request: async (path) => {
      if (path.startsWith('/musicindex/values/')) return values;
      throw Object.assign(new Error(), { code: 'copy_failed' });
    },
  });
  await sheet.copy(row);
  assert.deepEqual(sheet.picked[0].values, values, 'ADR 0381 item 62. Read the fallback values after copy_failed.');
});

test('ADR 0381 items 63 and 66. A named page in the collection can need a step.', () => {
  const page = { feed_guid: 'page', title: 'Ann' };
  const collectionPage = { id: 2, podcast_guid: 'page', title: 'Ann in Studio', image: 'cover', public_url: 'https://studio.example/ann.xml' };
  const { card } = add.foundReleaseStep('artist', row, [page], [collectionPage]);
  assert.equal(card.image_url, 'cover', 'ADR 0381 item 66. Use the collection artwork.');
  assert.equal(card.host, 'studio.example', 'ADR 0381 item 66. Use the collection host.');
  assert.equal(add.foundPageAction(card, [collectionPage]).type, 'step',
    'ADR 0381 item 63. Open MakePageStepSheet when a named page needs a step.');
});

test('ADR 0381 item 66. A named page outside the collection gets artwork and a host.', async () => {
  const sheet = findSheet({
    request: async (path) => {
      if (path === '/musicindex/values/page') return { image_url: 'cover', feed_url: 'https://ann.example/page.xml' };
      if (path.startsWith('/feeds/copy-preview')) return { pages: [{ feed_guid: 'page', title: 'Ann' }] };
      return {};
    },
  });
  await sheet.found(row);
  assert.equal(sheet.calls.filter((path) => path === '/musicindex/values/page').length, 1,
    'ADR 0381 item 66. Read the named page once.');
  const selected = sheet.writes.find((value) => value?.picked);
  const { card } = add.foundReleaseStep('artist', row, selected.list, []);
  assert.deepEqual([card.image_url, card.host], ['cover', 'ann.example']);
});

test('ADR 0381 item 66. A failed page read leaves the card visible.', async () => {
  const page = { feed_guid: 'page', title: 'Ann', feed_url: 'https://ann.example/page.xml' };
  const sheet = findSheet({
    request: async (path) => {
      if (path.endsWith('/page')) throw new Error('Page read failed.');
      if (path.startsWith('/feeds/copy-preview')) return { pages: [page] };
      return {};
    },
  });
  await sheet.found(row);
  const selected = sheet.writes.find((value) => value?.picked);
  const { card } = add.foundReleaseStep('artist', row, selected.list, []);
  assert.deepEqual([card.title, card.image_url, card.host], ['Ann', undefined, null],
    'ADR 0381 item 66. Show the named card without artwork or a host after a read error.');
  assert.equal(sheet.writes.some((value) => value instanceof Error), false);
});

test('ADR 0370 item 22. Outside Review shows a track order change.', () => {
  const review = editor.slice(editor.indexOf('export function OutsideReview'), editor.indexOf('// ---- Host operations'));
  assert.match(review, /result\.track_order_changed && html`<p class="hint">\$\{t\('editor-the-track-order-changed', \{ kind \}\)\}/,
    'ADR 0370 item 22. Show the track order change in OutsideReview.');
  assert.equal(t('editor-the-track-order-changed', { kind: 'track' }), 'The track order changed.');
  assert.match(review, /!result\.track_order_changed && html`<p class="hint">The public feed has no field changes/,
    'ADR 0370 item 22. Hide the empty message when the track order changes.');
});

test('ADR 0372 item 32. Replace Audio shows a status in the track row.', () => {
  const track = editor.slice(editor.indexOf('function AlbumTrackRow('), editor.indexOf('function PlaylistPage('));
  assert.match(track, /pick\.metadataFailed[\s\S]*role="status"/,
    'ADR 0372 item 32. Show the duration read failure in the track row.');
  assert.match(track, /class="drag-handle" aria-hidden="true"/,
    'ADR 0383 item 135. Hide the pointer handle from the accessibility tree.');
  const instruction = 'To type a value, open the track. Then select Properties and Advanced.';
  const fix = 'ADR 0372 item 32. Name each fact that Studio could not read.';
  assert.equal(trackAudioNotice({ length: '20', media_type: 'audio/mpeg' }, { failed: true }),
    `Studio could not read the duration. ${instruction}`, fix);
  assert.equal(trackAudioNotice(null, { failed: true }),
    `Studio could not read the size, type and duration. ${instruction}`, fix);
});

test('ADR 0377. Use one blank line before PickerSheet.', () => {
  assert.doesNotMatch(source('values.js'), /\n\n\n\/\/ The sheet that copies many recipients/,
    'Remove the extra blank line before PickerSheet in values.js.');
});

test('ADR 0370 item 17. Move actions stop when the feed page closes.', async () => {
  const start = app.indexOf('function OutsideNotices(');
  const notices = app.slice(start, app.indexOf('  const readOnly = readOnlyHostNotice', start));
  assert.match(notices, /return \(\) => \{ mounted\.current = false; \}/,
    'ADR 0370 item 17. Clear the mounted flag when OutsideNotices closes.');
  for (const action of ['follow', 'moveBack']) {
    const start = notices.indexOf('  const ' + action + ' =');
    const handler = notices.slice(start, notices.indexOf('\n  });', start) + '\n  });'.length);
    let mounted = true;
    let answer;
    const calls = [];
    const globals = {
      run: (step) => step(),
      draft: null,
      stillHere: () => mounted,
      api: () => new Promise((resolve) => { answer = resolve; }),
      feed: { id: 1, connector_id: 2 },
      remember: () => {},
      onChanged: () => calls.push('reload page'),
      load: () => calls.push('reload notice'),
      followMoveReview: () => ({ feedId: 1 }),
      mergeFeedView: () => ({}),
      nav: { go: () => calls.push('navigate') },
      window: { dispatchEvent: () => calls.push('open sheet') },
      OPEN_FEED_MOVE: 'move',
    };
    const run = new Function(...Object.keys(globals), handler + '\nreturn ' + action)(...Object.values(globals));
    const pending = run();
    mounted = false;
    answer({ draft_edited: true });
    await pending;
    assert.deepEqual(calls, [], 'ADR 0370 item 17. Skip page actions after OutsideNotices closes.');
  }
});

test('ADR 0370 item 17. Each feed visit has its own outside notice.', () => {
  const notices = [...app.matchAll(/<\$\{OutsideNotices\}[^>]+>/g)].map(([notice]) => notice);
  assert.equal(notices.length, 2);
  for (const notice of notices) {
    assert.match(notice, /\bkey=\$\{feed\.id\}/,
      'ADR 0370 item 17. Unmount the outside notice when the feed ID changes.');
  }
});

test('ADR 0370 item 17. Move It Back saves and reloads the draft.', async () => {
  const start = app.indexOf('  const moveBack =');
  const handler = app.slice(start, app.indexOf('  const readOnly =', start));
  for (const flush of [false, true, null]) {
    const calls = [];
    const globals = {
      run: (step) => step(),
      draft: flush === null ? null : {
        flush: async () => { calls.push('flush draft'); return flush; },
        reload: async () => { calls.push('reload draft'); },
      },
      stillHere: () => true,
      api: async () => calls.push('follow move'),
      feed: { id: 1, connector_id: 2 },
      remember: () => {},
      onChanged: async () => calls.push('reload page'),
      load: async () => calls.push('reload notice'),
      window: { dispatchEvent: () => calls.push('open sheet') },
      OPEN_FEED_MOVE: 'move',
    };
    const moveBack = new Function(...Object.keys(globals), handler + '\nreturn moveBack;')(...Object.values(globals));
    await moveBack();
    const read = ['follow move', 'reload page'];
    const open = ['reload notice', 'open sheet'];
    const expected = flush === null ? [...read, ...open]
      : flush ? ['flush draft', ...read, 'reload draft', ...open] : ['flush draft'];
    assert.deepEqual(calls, expected,
      'ADR 0370 item 17. Flush and reload the draft before the move sheet opens.');
  }
});

test('ADR 0381 items 65, 66, 69 and 70. A release selection starts the release step.', async () => {
  for (const embedded of [false, true]) {
    for (const mark of [{ yours: true }, { in_studio_id: 7 }, { yours: true, in_studio_id: 7 }]) {
      const sheet = findSheet({ embedded, parentOpen: () => true, request: async () => ({}) });
      sheet.pick({ ...row, ...mark }, true, 'releases');
      await new Promise(setImmediate);
      assert.equal(sheet.writes.find((value) => value?.picked)?.picked.found.guid, row.feed_guid,
        'ADR 0381 items 65, 66, 69 and 70. Use the release step for a marked release.');
      assert.deepEqual(sheet.opened, []);
      assert.ok(!sheet.calls.includes('/feeds/import'));
    }
  }
  const sheet = findSheet({ embedded: true, parentOpen: () => true, request: async () => ({}) });
  sheet.pick({ ...row, in_studio_id: 7 }, true, 'publishers');
  assert.deepEqual(sheet.opened, [7], 'ADR 0381 item 66. Open a publisher that is in the collection.');
  sheet.pick({ ...row, yours: true }, true, 'publishers');
  assert.ok(sheet.calls.includes('/feeds/import'), 'ADR 0381 item 66. Add a publisher marked Yours.');
});

test('ADR 0381 item 66. Escape keeps the page step open during its request.', () => {
  const start = app.indexOf('function MakePageStepSheet(');
  const body = app.slice(start, app.indexOf('function AddFindSheet(', start));
  for (const busy of [true, false]) {
    const globals = {
      useSheet: () => ({}),
      makePageStep: () => ({}),
      hostPickerGroups: () => [],
      useState: () => [null, () => {}],
      useAction: () => ({ busy }),
      ErrorNotice: null,
      html: (parts, ...values) => ({ parts, values }),
    };
    const render = new Function(...Object.keys(globals), body + '\nreturn MakePageStepSheet;')(...Object.values(globals));
    const { parts, values } = render({});
    const cancel = values[parts.findIndex((part) => part.endsWith('onCancel='))];
    assert.equal(typeof cancel, 'function', 'ADR 0381 item 66. Give the page step a cancel handler.');
    let prevented = false;
    cancel({ preventDefault: () => { prevented = true; } });
    assert.equal(prevented, busy, 'ADR 0381 item 66. Prevent Escape only during the request.');
  }
});

test('ADR 0381 item 71. Each add sheet can open File hosts.', () => {
  for (const file of [app, editor]) {
    for (const [caller] of file.matchAll(/<\$\{AddFeedRowSheet\}[\s\S]+?\s\/>\x60/g)) {
      assert.match(caller, /\bonConnect=\$\{/,
        'ADR 0381 item 71. Supply File hosts navigation to each AddFeedRowSheet caller.');
    }
  }
});

test('ADR 0381 item 71. The add sheet closes before File hosts opens.', () => {
  const start = app.indexOf('function AddFeedSheet(');
  const body = app.slice(start, app.indexOf('\n}\n', start) + 3);
  const calls = [];
  const globals = {
    useSheet: () => ({ current: { close: () => calls.push('close sheet') } }),
    useHold: () => [false, (work) => work()],
    useState: () => [null],
    makeTitle: () => '',
    MakeFeedForm: null,
    html: (parts, ...values) => ({ parts, values }),
  };
  const render = new Function(...Object.keys(globals), body + '\nreturn AddFeedSheet;')(...Object.values(globals));
  for (const connectors of [[], [{}]]) {
    const onConnect = () => calls.push('open File hosts');
    const dialog = render({ open: 'publisher', connectors, onConnect });
    const { parts, values } = dialog.values.find((value) => value?.parts);
    const connect = values[parts.findIndex((part) => /(?:onClick|onConnect)=$/.test(part))];
    connect();
    assert.deepEqual(calls.splice(0), ['close sheet', 'open File hosts'],
      'ADR 0381 item 71. Close the creation sheet before navigation.');
  }
});

test('ADR 0381 item 66. A collection page supplies its cover and start name.', () => {
  const page = { feed_guid: 'page' };
  const collectionPage = { id: 2, podcast_guid: 'page', title: 'Ann', rss_image_url: 'https://ann.example/cover.jpg' };
  const step = add.foundReleaseStep('artist', row, [page], [collectionPage]);
  assert.equal(step.card.image_url, collectionPage.rss_image_url,
    'ADR 0381 item 66. Use the RSS image when the collection page has no iTunes image.');
  assert.deepEqual([step.card.title, step.button, step.startTitle], ['Ann', 'Make a New Artist Page', 'Ann'],
    'ADR 0381 item 66. Use the collection title for the card, button and form.');
  const named = add.foundReleaseStep('artist', row, [{ ...page, title: 'Named Ann' }], [collectionPage]);
  assert.equal(named.card.title, named.startTitle, 'ADR 0381 item 66. Use the same named title for the card and form.');
});

test('ADR 0381 item 66. Music Index supplies a missing named page title.', async () => {
  for (const feeds of [[], [{ id: 3, podcast_guid: 'page' }]]) {
    const sheet = findSheet({
      feeds,
      request: async (path) => {
        if (path === '/musicindex/values/page') return { title: 'Label title' };
        if (path.startsWith('/feeds/copy-preview')) return { pages: [{ feed_guid: 'page' }] };
        return {};
      },
    });
    await sheet.found(row);
    const selected = sheet.writes.find((value) => value?.picked);
    const step = add.foundReleaseStep('label', row, selected.list, feeds);
    assert.deepEqual([step.card.title, step.button, step.startTitle], ['Label title', 'Make a New Label Page', 'Label title'],
      'ADR 0381 item 66. Use the Music Index title for the card, button and form.');
  }
  assert.match(app, /startTitle:\s*step\.startTitle/,
    'ADR 0381 item 66. Pass the title from the release step to the form.');
});
