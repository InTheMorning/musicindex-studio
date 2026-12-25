// The Welcome page of a new user and its first steps (ADR 0260, task 083).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import {
  firstPageModel, makeWelcomePages, uploadHostModel, suggestedHostAddress, firstStart, releaseAdd, releaseArtistChoices, libraryResult,
  WELCOME, HOST_STEP, showWelcome, welcomeSteps, pathTexts, hostStepModel, HOST_ROWS, hostTypeOptions, welcomeBody, nextStep, FIRST_STEPS,
} from '../ui/welcome.js';
import { hostPickerGroups } from '../ui/hostpicker.js';
import { isTitleCase } from '../ui/casing.js';

const FEED_WORD = /\bfeeds?\b/i;

test('the address suggestion gives a start value and keeps an input from the user', () => {
  const base = 'https://music.example/releases/';
  const answer = { base_url: base };
  const line = 'Studio found this address from your releases.';
  assert.deepEqual(suggestedHostAddress(answer), { startValue: base, value: base, line });
  assert.equal(suggestedHostAddress(answer, base).line, line);
  for (const value of ['', 'https://other.example/']) {
    assert.deepEqual(suggestedHostAddress(answer, value), { startValue: base, value, line: null });
  }
  assert.deepEqual(suggestedHostAddress({ base_url: null }), { startValue: '', value: '', line: null });
});

test('showWelcome is true for an empty feed list and false with one feed', () => {
  assert.equal(showWelcome([]), true);
  assert.equal(showWelcome(undefined), true);
  assert.equal(showWelcome([{ id: 1, medium: 'music' }]), false);
});

test('welcomeSteps gives the steps of each path', () => {
  assert.deepEqual(welcomeSteps('music'), ['Your name', 'Where it lives']);
  assert.deepEqual(welcomeSteps('label'), ['Label name', 'Where it lives', 'Your first artist']);
});

test('the Welcome page has the hosting row and the hosting path has three steps (ADR 0240 items 2 and 3)', () => {
  const owner = 'ADR 0253 item 12 and ADR 0254 item 45: the welcome row names music for other artists. Fix WELCOME in crates/api/ui/welcome.js.';
  assert.deepEqual(Object.keys(WELCOME.rows), ['music', 'label', 'hosting', 'online'], owner);
  assert.equal(WELCOME.rows.hosting.title, 'I publish music for other artists', owner);
  assert.equal(WELCOME.rows.hosting.line, 'Start with your publisher page. The artists and labels that you publish go on it.', owner);
  assert.equal(pathTexts('hosting').sheet, 'Your publisher page', owner);
  assert.match(pathTexts('hosting').where, /your publisher page/, owner);
  assert.deepEqual(welcomeSteps('hosting'), ['Your name', 'Where it lives', 'Your first artist or label'], owner);
  assert.equal(welcomeBody('hosting', 'Wrathful Test', 4).role, 'hosting', owner);
  assert.deepEqual(FIRST_STEPS.hosting.map((s) => s.title), ['Add an artist', 'Add a label'], owner);
  assert.deepEqual(FIRST_STEPS.hosting.map((s) => s.line), [
    'Make a page for an artist on your publisher page. Their releases go on it.',
    'Make a page for a label on your publisher page. Its artists go on it.',
  ], owner);
  assert.equal(nextStep({ id: 3, medium: 'publisher', publisher_roles: ['hosting'], child_ids: [] }), 'hosting', owner);
  assert.equal(nextStep({ id: 3, medium: 'publisher', publisher_roles: ['hosting'], child_ids: [8] }), null, owner);
  assert.deepEqual(firstStart('hosting', 'publisher', { title: 'Host' }, 3, 'label'), { role: 'label', below_id: 3 }, owner);
  assert.deepEqual(firstStart('hosting', 'publisher', { title: 'Host' }, 3, 'artist'), { role: 'artist', below_id: 3 }, owner);
  assert.deepEqual(firstStart('hosting', 'find', { title: 'Host' }, 3), {}, owner);
});

test('The picker types have the sequence and icons of ADR 0339 item 5', () => {
  assert.deepEqual(HOST_ROWS(false).map(({ type, icon }) => [type, icon]), [
    ['upload', 'upload'], ['nsite', 'nostr'], ['s3', 'cloud'], ['sftp', 'hard-drive'],
  ]);
  assert.deepEqual(HOST_ROWS(true).map(({ type, icon }) => [type, icon]), [
    ['temporary', 'circle-dashed'], ['upload', 'upload'], ['nsite', 'nostr'], ['s3', 'cloud'], ['sftp', 'hard-drive'],
  ]);
  assert.equal(HOST_ROWS(false)[0].title, 'Upload it yourself');
  assert.equal(HOST_ROWS(false)[0].line, 'A local folder on this computer. For Bandzoogle, Squarespace, a hosting file manager or any site with no API');
  assert.equal(HOST_ROWS(true)[1].line, 'For Bandzoogle, Squarespace, a hosting file manager or any site with no API');
  assert.deepEqual(hostTypeOptions(false, []).map(([type]) => type), ['upload', 'nsite', 's3', 'sftp']);
  assert.equal(hostTypeOptions(true, [{ kind: 'temporary' }]).some(([kind]) => kind === 'temporary'), false);
});

const HOSTS = [
  { id: 4, name: 'Bucket', kind: 's3', config: JSON.stringify({ base_url: 'https://music.example/feeds' }) },
  { id: 9, name: 'Folder', kind: 'local', config: { root: '/music', base_url: 'https://music.example' } },
];

test('The picker groups and start values follow ADR 0338 items 7 and 8', () => {
  for (const server of [false, true]) {
    const empty = hostStepModel([], server);
    assert.deepEqual(empty.groups.map((group) => group.label), ['Add a new one']);
    assert.equal(empty.value, server ? 'type:temporary' : 'type:upload');
    const connected = hostStepModel(HOSTS, server);
    assert.equal(connected.value, '4');
    assert.deepEqual(connected.groups.map((group) => group.label), ['Your file hosts', 'Add a new one']);
    assert.equal(connected.groups[0].rows.length, 2);
    assert.equal(connected.groups[0].rows[0].line, 'S3 or Cloudflare R2 · https://music.example/feeds');
    assert.equal(connected.groups[0].rows[1].line, 'Upload it yourself · https://music.example');
    assert.equal(hostPickerGroups('types', HOSTS, HOST_ROWS(server)).flatMap((g) => g.rows).every((r) => r.type), true);
    assert.deepEqual(hostPickerGroups('hosts', HOSTS, HOST_ROWS(server)).flatMap((g) => g.rows).map((r) => r.id), ['4', '9']);
    assert.deepEqual(hostPickerGroups('hosts', [], HOST_ROWS(server)), []);
  }
  assert.equal(hostStepModel(HOSTS, false, 'music').primary, 'Make the Page');
  for (const path of ['label', 'hosting']) assert.equal(hostStepModel(HOSTS, true, path).primary, 'Next');
  assert.equal(hostStepModel([{ id: 3, kind: 'temporary' }], true).groups[1].rows.some((row) => row.type === 'temporary'), false);
});

test('The upload form models cover both shells and both answers (ADR 0339 items 6 to 9)', () => {
  for (const server of [false, true]) for (const keeps of [false, true]) {
    assert.deepEqual(uploadHostModel(server, keeps), {
      kind: keeps && !server ? 'local' : 'manual', folder: !server, publicAddress: keeps, keepsAddress: !keeps,
      intro: 'Studio writes your pages. You upload them to your site.',
      hint: keeps ? 'Without it, music apps cannot find your songs, and Studio cannot check your upload.' : null,
    });
  }
});

test('Step 3 has the fields and texts of ADR 0338 items 11 and 12', () => {
  assert.deepEqual(firstPageModel('label', 'Night Signals'), {
    question: 'Which artist releases music on Night Signals?', role: 'artist', chooseRole: false, nameLabel: 'Artist name',
    hint: 'Their page goes on the same file host. Add more artists later.', disabled: true,
  });
  for (const role of ['artist', 'label']) {
    const model = firstPageModel('hosting', 'Publisher', role, 'Child');
    assert.equal(model.question, 'Who do you publish first?');
    assert.equal(model.nameLabel, role === 'artist' ? 'Artist name' : 'Label name');
    assert.equal(model.chooseRole, true);
    assert.equal(model.disabled, false);
    assert.equal(model.hint, 'Their page goes on the same file host. Add more later.');
    assert.equal(firstPageModel('hosting', 'Publisher', role, '  ').disabled, true);
    assert.doesNotMatch(JSON.stringify(model), FEED_WORD);
  }
});

test('Make the Pages makes two drafts, and Skip for Now makes one (ADR 0338 items 13 and 14)', async () => {
  for (const path of ['label', 'hosting']) for (const role of ['artist', 'label']) {
    const calls = [];
    const request = async (body) => { calls.push(body); return { id: calls.length }; };
    const args = { request, path, name: 'Parent', connectorId: 4, childName: 'Child', role, onParent() {} };
    assert.deepEqual(await makeWelcomePages(args), { id: 1 });
    assert.deepEqual(calls, [welcomeBody(path, 'Parent', 4), {
      connector_id: 4, path: 'child.xml', title: 'Child', author: 'Child', medium: 'publisher',
      role: path === 'label' ? 'artist' : role, below_id: 1,
    }]);
    assert.equal(calls[1].role, path === 'label' ? 'artist' : role);
    assert.equal(calls[1].below_id, 1);
    calls.length = 0;
    await makeWelcomePages({ ...args, childName: null });
    assert.deepEqual(calls, [welcomeBody(path, 'Parent', 4)]);
  }
});

test('A retry repeats only the second request (ADR 0338 item 14)', async () => {
  const calls = [];
  let parent = null;
  let fail = true;
  const args = { path: 'label', name: 'Parent', connectorId: 4, childName: 'Child', role: 'artist',
    onParent(value) { parent = value; },
    request: async (body) => { calls.push(body); if (calls.length === 2 && fail) throw new Error('failed'); return { id: 7 }; },
  };
  await assert.rejects(makeWelcomePages(args), /failed/);
  assert.deepEqual(parent, { id: 7 });
  fail = false;
  await makeWelcomePages({ ...args, parent });
  assert.equal(calls.length, 3);
  assert.deepEqual(calls[2], calls[1]);
});

test('the text of ADR 0122 item 3 is as decided, for the temporary row', () => {
  assert.equal(HOST_ROWS(true)[0].line, 'Kept for 7 days. Pick a real file host to keep your pages.');
  assert.equal(HOST_STEP.temporary, 'Kept for 7 days. Pick a real file host to keep your pages.');
});

test('the texts of ADR 0122 items 6 and 10 are as decided', () => {
  assert.equal(HOST_STEP.placeholderGuid, 'Studio cannot make the GUID yet. A GUID comes from the public address of the feed, and this file host has none. Studio sets the GUID when the feed gets a public address.');
  assert.equal(HOST_STEP.expired, 'The temporary area has expired. Move this feed to a real file host.');
});

test('the button labels of step 2 are in title case', () => {
  for (const label of ['Continue', 'Make the Page', 'Add the Folder']) {
    assert.equal(isTitleCase(label), true, label);
  }
});

test('libraryResult lists positive counts and gives the empty folder line', () => {
  assert.deepEqual(libraryResult({ release_folders: 2, feed_files: 0, moved_files: 1 }), {
    rows: [{ label: 'Release folders', count: 2 }, { label: 'Files moved', count: 1 }], empty: false,
  });
  assert.deepEqual(libraryResult({ release_folders: 0, feed_files: 0, moved_files: 0 }), { rows: [], empty: true });
  const app = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  assert.match(app, /The folder has no releases yet\./);
  assert.match(app, /libraryResult\(report\)/);
});

test('welcomeBody gives the role of the path, the name as title and author, and the file start', () => {
  assert.deepEqual(welcomeBody('music', 'Pixel Palace', 3), {
    connector_id: 3, path: 'pixel-palace.xml', title: 'Pixel Palace', author: 'Pixel Palace', medium: 'publisher', role: 'artist',
  });
  assert.equal(welcomeBody('label', 'Night Signals', 4).role, 'label');
});

test('nextStep gives album for an artist with no release, label for a label with no release', () => {
  assert.equal(nextStep({ id: 1, medium: 'publisher', publisher_roles: ['artist'], child_ids: [] }), 'album');
  assert.equal(nextStep({ id: 2, medium: 'publisher', publisher_roles: ['label'], child_ids: [] }), 'label');
});

test('nextStep gives null for an artist with a release, and for a feed that is not a publisher feed', () => {
  assert.equal(nextStep({ id: 1, medium: 'publisher', publisher_roles: ['artist'], release_ids: [7], child_ids: [] }), null);
  assert.equal(nextStep({ id: 1, medium: 'publisher', publisher_roles: ['artist'], child_ids: [7] }), null);
  assert.equal(nextStep({ id: 3, medium: 'music', publisher_roles: [], child_ids: [] }), null);
  assert.equal(nextStep(null), null);
});

test('the texts of ADR 0260 items 2, 5, 6 and 8 are as decided', () => {
  assert.equal(WELCOME.intro, 'Studio publishes your music so that every music app can play it. What do you want to start with?');
  assert.equal(WELCOME.rows.music.title, 'I make music');
  assert.equal(WELCOME.rows.music.line, 'Start with your artist page. Your releases go on it.');
  assert.equal(WELCOME.rows.label.line, 'Start with your label page. Your artists and releases go on it.');
  assert.equal(WELCOME.rows.online.title, 'My music is online already');
  assert.equal(WELCOME.rows.online.line, 'Find your artist or releases, and bring them into Studio.');
  assert.equal(pathTexts('music').hint, 'A band is one artist. Add the members later, in People.');
  assert.equal(pathTexts('music').where, 'Studio does not keep your music. It puts your artist page and your songs on a file host that you choose. You can move them later.');
  assert.equal(pathTexts('label').where, 'Studio does not keep your music. It puts your label page and your songs on a file host that you choose. You can move them later.');
  assert.equal(FIRST_STEPS.album.title, 'Add your first release');
  assert.equal(FIRST_STEPS.album.line, 'Drop the songs in. Studio reads their names and order, and makes the release page.');
  assert.deepEqual(FIRST_STEPS.label.map((s) => s.title), ['Add an artist', 'Add a release']);
  assert.deepEqual(FIRST_STEPS.label.map((s) => s.open), ['publisher', FIRST_STEPS.album.open],
    'ADR 0254 item 46: Add a release opens the release form. Fix FIRST_STEPS in crates/api/ui/welcome.js.');
});

test('the texts of the Welcome page, the host rows and the steps do not use the word feed', () => {
  const texts = [
    WELCOME, HOST_ROWS(false), HOST_ROWS(true), welcomeSteps('music'), welcomeSteps('label'), welcomeSteps('hosting'),
    pathTexts('music'), pathTexts('label'), pathTexts('hosting'), FIRST_STEPS,
  ];
  for (const text of texts) {
    assert.doesNotMatch(JSON.stringify(text), FEED_WORD);
  }
});

test('a first-step row gives the start values of its form (ADR 0260 item 8)', () => {
  assert.deepEqual(firstStart('album', 'album', { title: 'HeyCitizen' }, 8), { author: 'HeyCitizen', publisher_id: 8 },
    'ADR 0256 item 7: the artist first step must pass its publisher ID. Fix firstStart in crates/api/ui/welcome.js.');
  assert.deepEqual(firstStart('label', 'publisher', { title: 'Night Signals Records' }), { role: 'artist' });
  assert.deepEqual(firstStart('label', 'album', { title: 'Night Signals Records' }), {});
});

test('no UI file names the practice pages or the button Publish for Real (ADR 0122 item 11)', () => {
  const uiDir = new URL('../ui/', import.meta.url);
  const files = readdirSync(uiDir).filter((name) => /\.(js|css|html)$/.test(name));
  assert.ok(files.length > 0);
  for (const name of files) {
    const text = readFileSync(new URL(name, uiDir), 'utf8');
    assert.doesNotMatch(text, /practice|publish for real/i, name);
  }
});

test('the File hosts row of a temporary area and the expired notice use the texts of ADR 0122 items 3 and 10', () => {
  const app = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  // ADR 0339 item 28 gives the temporary area its Edit fields.
  assert.match(app, /isTemporary && html`<p class="hint">\$\{uploadIntro \|\| HOST_STEP\.temporary\}<\/p>`/);
  assert.match(app, /label=\$\{card\.addressLabel \|\|/);
  // A feed of an expired area shows the notice of item 10 in the place of the no-file notice.
  assert.match(app, /feed\.temporary_expired\s*\? html`<div class="notice" role="status">\$\{HOST_STEP\.expired\}<\/div>`/);
  assert.equal(HOST_STEP.expired, 'The temporary area has expired. Move this feed to a real file host.');
});

test('the track page shows the text of ADR 0122 item 14 under a placeholder address', () => {
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  assert.equal(HOST_STEP.placeholderAddress, 'Studio cannot make the address of this file yet. The address comes from the public address of the feed, and this file host has none. Studio sets the address when the feed gets a public address.');
  assert.match(editor, /isPlaceholderAddress\(value\.url\) \? HOST_STEP\.placeholderAddress : null/);
});

test('releaseAdd gives the add action only on an artist page (ADR 0256 item 4)', () => {
  const artist = { id: 1, medium: 'publisher', connector_id: 4, publisher_roles: ['artist'], release_ids: [7], child_ids: [] };
  const owner = 'ADR 0256 item 4: only a writable artist page gets Add a Release. Fix releaseAdd in crates/api/ui/welcome.js.';
  assert.deepEqual(releaseAdd(artist, 'HeyCitizen'), { label: 'Add a Release', start: { author: 'HeyCitizen', publisher_id: 1 } }, owner);
  const label = { ...artist, publisher_roles: ['label'] };
  assert.equal(releaseAdd(label, 'A Label'), null, owner);
  const hosting = { ...artist, publisher_roles: ['hosting'] };
  assert.equal(releaseAdd(hosting, 'A Host'), null, owner);
  assert.equal(releaseAdd({ ...artist, connector_id: null }, 'HeyCitizen'), null, owner);
  // The list view of a feed with no release also has the action.
  assert.equal(releaseAdd({ ...artist, release_ids: [] }, 'HeyCitizen').label, 'Add a Release', owner);
  assert.equal(releaseAdd({ ...artist, medium: 'music' }, 'HeyCitizen'), null, owner);
  assert.equal(releaseAdd(null, ''), null, owner);
});

test('a release start lists writable artist pages only (ADR 0256 items 4 and 5)', () => {
  const feeds = [
    { id: 1, medium: 'publisher', connector_id: 4, publisher_roles: ['artist'], title: 'Artist' },
    { id: 2, medium: 'publisher', connector_id: null, publisher_roles: ['artist'], title: 'Read-only artist' },
    { id: 3, medium: 'publisher', connector_id: 4, publisher_roles: ['label'], title: 'Label' },
  ];
  assert.deepEqual(releaseArtistChoices(feeds), [['1', 'Artist']],
    'ADR 0256 items 4 and 5: a release needs a writable artist page. Fix releaseArtistChoices in crates/api/ui/welcome.js.');
});

test('ADR 0231 item 6: the parent choices of a new release have artist pages only', () => {
  const feeds = [
    { id: 1, medium: 'publisher', connector_id: 4, publisher_roles: ['artist'], title: 'Artist' },
    { id: 3, medium: 'publisher', connector_id: 4, publisher_roles: ['label'], title: 'Label' },
    { id: 5, medium: 'publisher', connector_id: 4, publisher_roles: ['artist', 'label'], title: 'Both' },
    { id: 6, medium: 'music', connector_id: 4, publisher_roles: [], title: 'Album' },
  ];
  const ids = releaseArtistChoices(feeds).map(([id]) => id);
  assert.ok(!ids.includes('3'),
    'ADR 0231 item 6: the parent list has no label page. Fix releaseArtistChoices in crates/api/ui/welcome.js.');
  assert.ok(!ids.includes('6'),
    'ADR 0231 item 6: the parent list has no release. Fix releaseArtistChoices in crates/api/ui/welcome.js.');
});

test('The two pages use free file names and a retry keeps them (ADR 0212 item 10)', async () => {
  const calls = [];
  let parent = null;
  const args = {
    path: 'label', name: 'Same name', connectorId: 4, childName: 'Same name', role: 'artist',
    feeds: [{ connector_id: 4, path: 'same-name.xml' }],
    onParent(value) { parent = value; },
    request: async (body) => {
      calls.push(body);
      if (calls.length === 2) throw new Error('failed');
      return { id: 7, path: body.path };
    },
  };
  await assert.rejects(makeWelcomePages(args), /failed/);
  assert.deepEqual(calls.map((body) => body.path), ['same-name-2.xml', 'same-name-3.xml']);
  await makeWelcomePages({ ...args, parent });
  assert.deepEqual(calls[2], calls[1]);
});

test('a retry uses the changed child name and role with the existing parent', async () => {
  const calls = [];
  const parent = { id: 7, path: 'publisher.xml' };
  const args = { path: 'hosting', name: 'Publisher', connectorId: 4, parent,
    childName: 'Changed label', role: 'label',
    request: async (body) => { calls.push(body); return { id: 8 }; },
    onParent: () => assert.fail('The parent exists already.'),
  };
  assert.equal(await makeWelcomePages(args), parent);
  assert.equal(calls.length, 1);
  assert.equal(calls[0].title, 'Changed label');
  assert.equal(calls[0].role, 'label');
  assert.equal(calls[0].below_id, parent.id);
  assert.equal(calls[0].path, 'changed-label.xml');
  calls.length = 0;
  assert.equal(await makeWelcomePages({ ...args, childName: null }), parent);
  assert.equal(calls.length, 0);
});

test('step 3 permits changes and Skip for Now after the parent exists', () => {
  const app = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  assert.match(app, /<fieldset disabled=\$\{busy \|\| connecting\} class="start-child-fields">/);
  assert.match(app, /disabled=\$\{busy \|\| connecting \|\| parent !== null\} onClick=\$\{\(\) => setStep\(1\)\}>Back/);
  assert.match(app, /<button[^\n]+onClick=\$\{\(\) => makePages\(hostId, true\)\}>Skip for Now<\/button>/);
  assert.doesNotMatch(app, /\$\{!parent && html`<button[^\n]+Skip for Now/);
});

test('the manual host form puts folder errors on the Folder field', () => {
  const app = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  assert.doesNotMatch(app, /LocalHostForm/);
  const form = app.slice(app.indexOf('function ManualHostForm'), app.indexOf('function S3HostForm'));
  assert.match(form, /splitError\(action.error, \['invalid_config', 'folder_not_found', 'folder_unreadable'\]\)/);
  assert.match(form, /id="manual-host-folder"[^\n]+error=\$\{hostError.field\}/);
  assert.match(form, /ErrorNotice\} error=\$\{hostError.other\}/);
});

test('Edit permits the folder address of a manual host that keeps names', () => {
  const app = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  const card = app.slice(app.indexOf('function HostCard'), app.indexOf('function Hosts('));
  assert.match(card, /const manualNames = isManual && config.keeps_names/);
  assert.match(card, /isManual && !manualNames \? \{ name: name.trim\(\) \} : \{ name: name.trim\(\), base_url: baseUrl \}/);
  assert.match(card, /!isNostr && \(!isManual \|\| manualNames\) && html`<\$\{Field\}/);
  assert.match(card, /manualNames \? 'Public address of the folder \(recommended\)'/);
  assert.match(card, /manualNames \? uploadHostModel\(true, true\).hint : null/);
  assert.equal(uploadHostModel(true, true).hint, 'Without it, music apps cannot find your songs, and Studio cannot check your upload.');
});

test('the file picker and Review use the shared file host picker', () => {
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  const picker = editor.slice(editor.indexOf('function FilePicker'), editor.indexOf('function FilePicker') + 5000);
  assert.match(picker, /HostPicker\} groups=\$\{hostPickerGroups\('hosts', connectors\)\}/);
  assert.match(picker, /value=\$\{host.connectorId\} Icon=\$\{Icon\} label="File host"/);
  assert.match(picker, /setHostId\(entry.connectorId\)/);
  assert.doesNotMatch(picker, /<select/);
  assert.match(editor, /HostPicker\} groups=\$\{hostPickerGroups\('hosts', targets\)\}/);
  assert.match(editor, /label="Move to a file host" disabled=\$\{busy\} onChange=\$\{\(entry\) => setTarget\(entry.connectorId\)\}/);
  assert.doesNotMatch(editor, /<select id="move-host"/);
});

// Task 326: the picture belongs to the first page only.
function pictureRequests(path = 'music') {
  const calls = [];
  const picture = { name: 'artist.png', type: 'image/png' };
  const facts = { kind: 'image', url: 'https://host.example/artist.png', library_file_id: 19 };
  const draft = { revision: 'r1', model: { title: 'Parent', image: 'https://host.example/old.png', items: [] } };
  const args = {
    path, name: 'Parent', connectorId: 4, childName: path === 'music' ? null : 'Child', role: 'artist', picture,
    request: async (body) => { calls.push(['new', body]); return { id: calls.length, path: body.path }; },
    onParent: (parent) => { args.parent = parent; },
    onPicture: () => { args.pictureDone = true; },
    upload: async (...params) => { calls.push(['upload', ...params]); return facts; },
    removeFile: async (...params) => { calls.push(['remove', ...params]); },
    readDraft: async (id) => { calls.push(['read', id]); return draft; },
    putDraft: async (...params) => { calls.push(['put', ...params]); },
  };
  return { args, calls, facts, draft };
}

test('No picture runs no picture step', async () => {
  for (const path of ['music', 'label', 'hosting']) {
    const { args, calls } = pictureRequests(path);
    delete args.picture;
    await makeWelcomePages(args);
    assert.deepEqual(calls.map(([step]) => step), path === 'music' ? ['new'] : ['new', 'new']);
    assert.deepEqual(calls[0][1], welcomeBody(path, 'Parent', 4));
  }
});

test('The artist picture replaces the channel image after the upload', async () => {
  const { args, calls, facts, draft } = pictureRequests();
  await makeWelcomePages(args);
  assert.deepEqual(calls.map(([step]) => step), ['new', 'upload', 'read', 'put']);
  assert.deepEqual(calls[1], ['upload', 1, args.picture, { replace: false, replaces: null, place: { kind: 'cover' } }]);
  assert.deepEqual(calls[2], ['read', 1]);
  assert.deepEqual(calls[3], ['put', 1, { revision: draft.revision, model: { ...draft.model, image: facts.url } }]);
  assert.equal(args.pictureDone, true);
});

test('The label and publisher picture precedes the child with no child picture', async () => {
  for (const path of ['label', 'hosting']) {
    const { args, calls } = pictureRequests(path);
    await makeWelcomePages(args);
    assert.deepEqual(calls.map(([step]) => step), ['new', 'upload', 'read', 'put', 'new']);
    assert.deepEqual(calls[4][1], {
      connector_id: 4, path: 'child.xml', title: 'Child', author: 'Child', medium: 'publisher', role: 'artist', below_id: 1,
    });
  }
});

test('A file with an incorrect type is removed without a draft change', async () => {
  const { args, calls, facts } = pictureRequests();
  facts.kind = 'audio';
  await assert.rejects(makeWelcomePages(args), { code: 'wrong_kind' });
  assert.deepEqual(calls.map(([step]) => step), ['new', 'upload', 'remove']);
  assert.deepEqual(calls[2], ['remove', 1, 19]);
  assert.equal(args.pictureDone, undefined);
});

test('An upload retry keeps the first page when the child is skipped', async () => {
  const { args, calls } = pictureRequests('label');
  const upload = args.upload;
  args.upload = async () => { throw new Error('Upload failed.'); };
  await assert.rejects(makeWelcomePages(args), /Upload failed/);
  assert.equal(args.parent.id, 1);
  args.upload = upload;
  await makeWelcomePages({ ...args, childName: null });
  assert.deepEqual(calls.map(([step]) => step), ['new', 'upload', 'read', 'put']);
});

test('A child retry keeps the picture in the draft', async () => {
  const { args, calls } = pictureRequests('label');
  const request = args.request;
  args.request = async (body) => {
    if (body.below_id) throw new Error('Child failed.');
    return request(body);
  };
  await assert.rejects(makeWelcomePages(args), /Child failed/);
  assert.equal(args.pictureDone, true);
  args.request = request;
  await makeWelcomePages(args);
  assert.deepEqual(calls.map(([step]) => step), ['new', 'upload', 'read', 'put', 'new']);
});

test('A draft save error stops the picture step and makes no child', async () => {
  const { args, calls } = pictureRequests('label');
  args.putDraft = async () => { throw new Error('Save failed.'); };
  await assert.rejects(makeWelcomePages(args), /Save failed/);
  assert.equal(args.pictureDone, undefined);
  assert.deepEqual(calls.map(([step]) => step), ['new', 'upload', 'read']);
});

test('unknown discovered hosts offer a connection and keep the add action', async () => {
  const { discoveredHostView } = await import('../ui/shell.js');
  assert.equal(discoveredHostView({}).connect, true);
  assert.equal(discoveredHostView({ service: 'Fountain' }).connect, false);
});

test('Find feeds uses shared result rows with check boxes', async () => {
  const { readFile } = await import('node:fs/promises');
  const app = await readFile(new URL('../ui/app.js', import.meta.url), 'utf8');
  const find = app.slice(app.indexOf('function FindFeeds'), app.indexOf('function FoundFeeds'));
  assert.match(find, /<\$\{SearchResults\}[^]*?selection=/);
});
