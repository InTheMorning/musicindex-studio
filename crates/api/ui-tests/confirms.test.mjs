// The confirmation sheets (task 057, musicindex ADR 0085 R-CONFIRM-1 and
// R-CASE-1). Each test reads the UI modules.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { CONFIRMS, confirmButtons, fileHasSource } from '../ui/confirms.js';
import { isTitleCase } from '../ui/casing.js';

const uiDir = new URL('../ui/', import.meta.url);

test('no UI module uses the browser box confirm()', () => {
  const names = readdirSync(uiDir).filter((name) => name.endsWith('.js'));
  for (const name of names) {
    const text = readFileSync(new URL(name, uiDir), 'utf8');
    assert.ok(!/(?<![A-Za-z0-9_$.])confirm\(/.test(text),
      `musicindex ADR 0085 R-CONFIRM-1: ${name} uses the browser box confirm(). Use askConfirm of app.js with an entry of confirms.js.`);
  }
});

test('the leave sheet of a person has the texts of ADR 0116 item 8', () => {
  const entry = CONFIRMS.leavePerson('Text of the sheet');
  assert.equal(entry.title, 'Leave without saving?');
  assert.equal(entry.text, 'Text of the sheet');
  assert.equal(entry.action, 'Discard Changes');
  assert.equal(entry.role, 'destructive');
  assert.equal(entry.cancel, 'Keep Editing');
});

test('a page with another name needs the confirmation of ADR 0294 item 9', () => {
  assert.deepEqual(CONFIRMS.linkOtherPage('Mary Kate', 'Other Page', 'Artist'), {
    title: 'Link to a page with another name?',
    text: 'The person is "Mary Kate". The page is "Other Page · Artist". Studio links the page and puts its title in the field Name.',
    action: 'Link Anyway',
    role: 'primary',
  }, 'ADR 0294 item 9: name both values and ask before linking. Fix linkOtherPage in crates/api/ui/confirms.js.');
  assert.equal(confirmButtons(CONFIRMS.linkOtherPage('Mary Kate', 'Other Page', 'Artist'))[0].label, 'Cancel',
    'ADR 0294 item 9: keep Cancel before Link Anyway. Fix the confirmation entry in crates/api/ui/confirms.js.');
});

test('the live show removal confirm follows ADR 0303 item 38', () => {
  const pending = CONFIRMS.removeLiveShow('Show title', { status: 'pending' });
  assert.deepEqual(pending, {
    title: 'Remove “Show title”?',
    text: 'Studio removes the show from the draft. The feed changes at the next write.',
    action: 'Remove the Show', role: 'destructive',
  }, 'ADR 0303 item 38: use the pending show confirm text. Fix removeLiveShow in crates/api/ui/confirms.js.');
  const live = CONFIRMS.removeLiveShow('', { status: 'live' });
  assert.equal(live.title, 'Remove “Untitled show”?', 'ADR 0303 item 38: name an untitled show. Fix removeLiveShow in crates/api/ui/confirms.js.');
  assert.equal(live.text, 'Studio removes the show from the draft. The feed changes at the next write. Apps lose the stream of this show at that write.',
    'ADR 0303 item 38: add the live show stream text. Fix removeLiveShow in crates/api/ui/confirms.js.');
  assert.equal(live.action, 'Remove the Show', 'ADR 0303 item 38: label the destructive button Remove the Show. Fix removeLiveShow in crates/api/ui/confirms.js.');
});

test('LivePage confirms and removes a show under ADR 0303 item 38', () => {
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  const start = editor.indexOf('function LivePage');
  const end = editor.indexOf('// ---- The publisher feed page', start);
  const page = editor.slice(start, end);
  assert.match(page, /Remove the Show/, 'ADR 0303 item 38: add Remove the Show to LivePage in crates/api/ui/editor.js.');
  assert.match(page, /CONFIRMS\.removeLiveShow/, 'ADR 0303 item 38: confirm live show removal in LivePage.');
});

test('restore the hosted copy is destructive and asks first (ADR 0195)', () => {
  assert.equal(typeof CONFIRMS.restoreHostedCopy, 'function',
    'ADR 0195: add restoreHostedCopy to confirms.js.');
  const entry = CONFIRMS.restoreHostedCopy('a.mp3');
  assert.equal(entry.role, 'destructive',
    'ADR 0195: mark Restore the Hosted Copy as destructive in confirms.js.');
  assert.equal(entry.action, 'Restore the Hosted Copy',
    'ADR 0195: name the confirmation action Restore the Hosted Copy.');

  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  assert.ok(editor.includes('Restore the Hosted Copy…'),
    'ADR 0195: label the changed file button Restore the Hosted Copy….');
  assert.ok(!editor.includes('Restore</button>'),
    'ADR 0195: remove the unconfirmed Restore button label.');
  const confirm = editor.indexOf('CONFIRMS.restoreHostedCopy');
  const restore = editor.indexOf("action: 'restore'", confirm);
  assert.ok(confirm >= 0 && restore > confirm,
    'ADR 0195: call CONFIRMS.restoreHostedCopy through askConfirm before the restore action.');
});

test('forget the file asks first only when Studio knows no copy and no address (ADR 0287 item 95)', () => {
  const owner = 'ADR 0287 item 95';
  assert.equal(fileHasSource({ copies: [], source_url: null }), false, `${owner}: a file with no copy and no address has no source.`);
  assert.equal(fileHasSource(undefined), false, `${owner}: ask when the file row is not known.`);
  assert.equal(fileHasSource({ copies: [{ path: 'a.mp3' }], source_url: null }), true, `${owner}: a copy on a file host is a source.`);
  assert.equal(fileHasSource({ copies: [], source_url: 'https://a.example/a.mp3' }), true, `${owner}: an address is a source.`);

  const entry = CONFIRMS.forgetFile('a.mp3');
  assert.equal(entry.role, 'destructive', `${owner}: mark Forget the File as destructive in confirms.js.`);
  assert.match(entry.text, /cannot put it back/, `${owner}: say that Studio cannot put the entry back.`);

  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  assert.match(editor, /if \(hasSource \|\| await askConfirm\(CONFIRMS\.forgetFile\([^)]*\)\)\) \{\s*await act\(\{ action: 'forget'/,
    `${owner}: call askConfirm before the forget action of a file with no source, in ChangeRow of editor.js.`);
  assert.equal(editor.split("action: 'forget'").length, 2, `${owner}: keep one forget action, behind the confirmation.`);
});

test('each entry gives a title, a text, an action and a role', () => {
  for (const [name, entry] of Object.entries(CONFIRMS)) {
    const { title, text, action, role } = entry('X', 'track');
    assert.ok(title.endsWith('?'), `musicindex ADR 0085 R-CONFIRM-1: the title of ${name} must end with "?".`);
    assert.ok(text.length > 0, `musicindex ADR 0085 R-CONFIRM-1: ${name} needs a text.`);
    assert.ok(isTitleCase(action),
      `musicindex ADR 0085 R-CASE-1: the action of ${name} ("${action}") must be in title case.`);
    assert.ok(role === 'destructive' || role === 'primary',
      `ADR 0037: the role of ${name} must be destructive or primary.`);
  }
});

test('a destructive confirmation shows the destructive button first and focuses the safe button', () => {
  const entries = [
    ...Object.values(CONFIRMS).map((make) => make === CONFIRMS.downloadFirst ? make(null) : make('item')),
  ];
  for (const entry of entries) {
    const buttons = confirmButtons(entry);
    const focused = buttons.find((button) => button.focus);
    if (entry.role === 'destructive') {
      assert.equal(buttons[0].kind, 'action', 'musicindex ADR 0064 R-ACT-8: a destructive button is not first. Put it first in the row.');
      assert.equal(buttons.at(-1).kind, 'cancel', 'musicindex ADR 0064 R-ACT-8: the safe button is not last. Put it last and give it focus.');
      assert.equal(focused, buttons.at(-1), 'musicindex ADR 0064 R-ACT-9: the safe button has no first focus. Focus the safe button.');
    } else {
      assert.equal(focused.kind, 'cancel', 'musicindex ADR 0064 R-ACT-9: the safe button has no first focus. Focus the safe button.');
    }
  }
});

test('Remove from Collection warns when pending files or host operations cannot be undone', () => {
  assert.match(CONFIRMS.removeFeed('Album', true).text, /This cannot be undone\.$/);
  assert.doesNotMatch(CONFIRMS.removeFeed('Album').text, /This cannot be undone/);
});

test('ADR 0285 item 5 confirms the discard of a release that was never written', () => {
  assert.deepEqual(CONFIRMS.discardFeed('Songs', 'Release'), {
    title: 'Discard “Songs”?',
    text: 'Studio has not written this release. Nothing on the file host changes.',
    action: 'Discard the Release',
    role: 'destructive',
  }, 'ADR 0285 item 5: confirm the discard with the release type. Fix discardFeed in crates/api/ui/confirms.js.');
});

test('no destructive button is a submit button', () => {
  for (const name of readdirSync(uiDir).filter((file) => file.endsWith('.js'))) {
    const text = readFileSync(new URL(name, uiDir), 'utf8');
    assert.ok(!/<button(?=[^>]*class=["'][^"']*destructive)(?=[^>]*type=["']submit)[^>]*>/s.test(text),
      `musicindex ADR 0064 R-ACT-9: ${name} has a destructive submit button. Use type="button" and an onClick handler.`);
  }
});

test('no button comes before a destructive button in its row', () => {
  const names = readdirSync(uiDir).filter((file) => file.endsWith('.js'));
  const startPattern = /buttons = html`|=> html`|<footer\b|class=["'](?:actions|draft-toolbar|app-buttons|alt-enclosure|change-row|link-row)["']|<li\b|<\$Bar\b/g;
  for (const name of names) {
    const text = readFileSync(new URL(name, uiDir), 'utf8');
    const buttonPattern = /<button\b[^>]*>/gs;
    let match;
    while ((match = buttonPattern.exec(text))) {
      if (!/class=["'][^"']*(?:destructive|discard)/s.test(match[0])) continue;
      const before = text.slice(0, match.index);
      const starts = [...before.matchAll(startPattern)];
      if (!starts.length) continue;
      const rowStart = starts.at(-1).index;
      if (text.slice(rowStart, match.index).includes('<button')) {
        assert.fail(`musicindex ADR 0064 R-ACT-8: a button comes before a destructive button in ${name}, at ${match[0].replace(/\s+/g, ' ').slice(0, 90)}. Put the destructive button first and the safe action last.`);
      }
    }
  }
});

test('no row has only destructive buttons', () => {
  const names = readdirSync(uiDir).filter((file) => file.endsWith('.js'));
  const rowEnd = /<\/footer>|<\/div>|<\/li>|<\/\$\{Bar\}>|<\/\/>/;
  for (const name of names) {
    const text = readFileSync(new URL(name, uiDir), 'utf8');
    const buttonPattern = /<button\b[^>]*>/gs;
    let match;
    while ((match = buttonPattern.exec(text))) {
      if (!/class=["'`][^"'`]*(?:destructive|discard)/s.test(match[0])) continue;
      const after = text.slice(match.index + match[0].length);
      const end = after.search(rowEnd);
      const rest = [...after.slice(0, end < 0 ? after.length : end).matchAll(/<button\b[^>]*>/gs)];
      if (rest.length > 0 && rest.every((button) => /destructive|discard/.test(button[0]))) {
        assert.fail(`musicindex ADR 0064 R-ACT-10: a row in ${name} has only destructive buttons, at ${match[0].replace(/\s+/g, ' ').slice(0, 90)}. Show one "Remove…" button that opens a menu with the destructive items.`);
      }
    }
  }
});

test('the track confirmations name the release (ADR 0274 item 2)', () => {
  const owner = 'ADR 0274 item 2: name the feed "release". Fix CONFIRMS in crates/api/ui/confirms.js.';
  assert.equal(CONFIRMS.removeTrackCredits().text, 'The track then uses the credits of the release.', owner);
  assert.equal(CONFIRMS.removeTrackFundings().text, 'The track then uses the support links of the release.', owner);
  assert.equal(CONFIRMS.removeRecipients('track').text, 'The track then uses the recipients of the release.', owner);
});

test('Enter selects Cancel in a destructive dialog when focus is outside a button', async () => {
  const { cancelOnEnter } = await import('../ui/confirms.js');
  const destructive = { role: 'destructive' };
  assert.equal(cancelOnEnter(destructive, 'Enter', false), true);
  assert.equal(cancelOnEnter(destructive, 'Enter', true), false);
  assert.equal(cancelOnEnter(destructive, 'Escape', false), false);
  assert.equal(cancelOnEnter({}, 'Enter', false), false);
});

test('Escape does not close a sheet that refuses it', async () => {
  const { askSheetOnEscape } = await import('../ui/confirms.js');
  const fix = 'ADR 0374 item 18: ask the sheet at each Escape key. Fix askSheetOnEscape in confirms.js.';
  const press = (allows, more = {}) => {
    let asked = 0;
    let stopped = 0;
    const sheet = { dispatchEvent: () => { asked += 1; return allows; } };
    const event = { key: 'Escape', defaultPrevented: false, target: { closest: () => sheet }, preventDefault: () => { stopped += 1; }, ...more };
    askSheetOnEscape(event, () => ({}));
    return [asked, stopped];
  };
  assert.deepEqual(press(false), [1, 1], fix);
  assert.deepEqual(press(true), [1, 0], fix);
  assert.deepEqual(press(false, { defaultPrevented: true }), [0, 0], 'A menu in the sheet took the key.');
  assert.deepEqual(press(false, { key: 'Enter' }), [0, 0], fix);
  assert.match(readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8'), /addEventListener\('keydown', askSheetOnEscape\)/, fix);
});

test('vault replacement warns when a connected app has a grant', () => {
  const warning = 'Each connected app must connect again.';
  assert.equal(CONFIRMS.replaceVault(true).text.endsWith(warning), true);
  assert.equal(CONFIRMS.replaceVault(false).text.includes(warning), false);
});
