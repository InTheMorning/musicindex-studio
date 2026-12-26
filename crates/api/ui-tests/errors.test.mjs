import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { ERROR_STEPS, errorLine, errorStep, noticeParts, pageError, retryHelps, cannotOpen } from '../ui/errors.js';
import { shownSource } from './shown.mjs';
import { t } from '../ui/text.js';

test('each known code has its task step', () => {
  assert.equal(Object.keys(ERROR_STEPS).length, 34);
  for (const [code, row] of Object.entries(ERROR_STEPS)) {
    assert.equal(errorStep({ code }), row.step);
  }
  assert.equal(errorStep({ code: 'unknown' }), 'Try again. If the error stays, restart Studio.');
  assert.equal(errorStep({ code: 'in_change_set' }), 'Write or discard the changes first.',
    'ADR 0243 item 5: fix ERROR_STEPS in crates/api/ui/errors.js.');
});

test('the step of a field error is its text (ADR 0374 item 41)', () => {
  assert.equal(errorStep({ code: 'query_field', text: 'kind: does not have this value.' }), 'kind: does not have this value.');
});

test('retry appears only when a new attempt can help without user action', () => {
  assert.equal(retryHelps({ status: 0, code: 'network' }), true);
  assert.equal(retryHelps({ status: 503, code: 'host_unavailable' }), true);
  assert.equal(retryHelps({ status: 500, code: 'internal' }), true);
  assert.equal(retryHelps({ status: 503, code: 'host_unauthorized' }), false);
  assert.equal(retryHelps({ status: 503, code: 'vault_locked' }), false);
  assert.equal(retryHelps({ status: 422, code: 'network' }), false);
});

test('ErrorNotice puts raw text in a closed Details fold', async () => {
  const source = shownSource('app.js');
  const notice = source.slice(source.indexOf('export function ErrorNotice'), source.indexOf('// The message of an API error'));
  assert.match(notice, /<details class="disclosure">/);
  assert.match(notice, /<span class="summary">Details<\/span>/);
  assert.doesNotMatch(notice, /<details[^>]*\bopen/);
});

test('the failed import row and each named list load have a retry state', async () => {
  const [editor, people, app] = await Promise.all([
    shownSource('editor.js'),
    shownSource('peoplepages.js'),
    shownSource('app.js'),
  ]);
  const importRow = editor.slice(editor.indexOf('function ImportRow'), editor.indexOf('// The next client-only ID'));
  assert.match(importRow, /Try Again/);
  assert.match(importRow, /Remove[\s\S]*Try Again/);
  // ADR 0222 item 5: each list load of task 183 shows LoadErrorNotice in the
  // place of an empty list.
  const loads = (source, list) => source.split(`<\${LoadErrorNotice} list="${list}"`).length - 1;
  for (const list of ['snapshots', 'moves', 'members']) assert.equal(loads(editor, list), 1, `ADR 0222 item 5: editor.js must show LoadErrorNotice for ${list}.`);
  assert.equal(loads(people, 'suggestions'), 3, 'ADR 0222 item 5: peoplepages.js must show LoadErrorNotice for the three suggestion loads.');
  assert.equal(loads(people, 'wallets'), 1, 'ADR 0222 item 5: peoplepages.js must show LoadErrorNotice for the wallets.');
  assert.equal(loads(app, 'feeds'), 1, 'ADR 0222 item 5: app.js must show LoadErrorNotice for the feeds of a folder.');
  assert.ok(app.includes("t('app-could-not-load', { list })"), 'ADR 0222 item 5: LoadErrorNotice must show the message app-could-not-load. Fix LoadErrorNotice in app.js.');
  // The selector of the message has a text for each code. A code that the
  // message does not have would show the text of the feeds.
  const lines = {
    feeds: 'the feeds of this folder', snapshots: 'the snapshots', members: 'the members',
    moves: 'the moves', wallets: 'the wallets', suggestions: 'the suggestions',
  };
  for (const [list, words] of Object.entries(lines)) {
    assert.equal(t('app-could-not-load', { list }), `Studio could not load ${words}.`,
      `ADR 0222 item 5: app-could-not-load in texts/en.ftl must name the list ${list}.`);
  }
});

test('the step of bad_address is the text with the places (ADR 0245 item 8)', () => {
  assert.equal(errorStep({ code: 'bad_address', text: 'Credit · The Doerfels · Information address is not correct.' }),
    'Credit · The Doerfels · Information address is not correct.',
    'ADR 0245 item 8: the refusal names each place in words. Fix errorStep in crates/api/ui/errors.js.');
});

test('the step of role_taken is the text with the page (ADR 0257 item 10)', () => {
  const text = 'White Triangles already has the publisher page Harbor Records. Change it in the fields of the release.';
  assert.equal(errorStep({ code: 'role_taken', text }), text);
});

test('the step of music_index_release is the text with the release (ADR 0383 item 151)', () => {
  assert.equal(errorStep({ code: 'music_index_release', text: 'Studio cannot add Night Drive.' }), 'Studio cannot add Night Drive.');
});

test('a folder move error names the file in its visible text', () => {
  const text = 'The new folder has a different file: artist/song.mp3. Select a different folder.';
  assert.equal(errorStep({ code: 'folder_move_failed', text }), text);
});

test('Find the GUID shows the address with no match and the step of no answer (ADR 0268 item 16)', () => {
  const text = 'Music Index has no feed at https://music.example/old-album.xml.';
  assert.equal(errorStep({ code: 'no_index_match', text }), text,
    'ADR 0268 item 16: the step names the address. errorLine in crates/api/ui/errors.js gives the text of the server first.');
  assert.equal(errorStep({ code: 'index_unreachable' }), 'Studio cannot read Music Index now. Try again.',
    'ADR 0268 item 16: give index_unreachable its step in ERROR_STEPS in crates/api/ui/errors.js.');
  assert.equal(retryHelps({ code: 'index_unreachable', status: 502 }), true);
});


test('each separated error gives its cause and its next step', () => {
  const expected = {
    feed_address_not_public: 'Studio can read only a public address. Type the public address of the feed.',
    index_answer_too_large: 'Music Index gave an answer that is too large for Studio. Try again later.',
    host_permission_denied: 'The file host refused to let Studio change this folder. Give the login write permission on the folder, or select a different folder.',
    write_not_verified: 'Studio wrote the files, but the file host does not show them as Studio wrote them. Try again. If this occurs again, examine the files on the file host.',
    download_no_space: 'There is not enough free disk space for this download. Make space free, or change "Free space to keep, in MB" in Settings.',
    download_limit: 'The file is too large. Use a smaller file, or change "Largest download, in MB" in Settings.',
    service_error: 'The other server gave an error. Try again later.',
    network: 'Check the internet connection, then try again.',
    not_reachable: 'Check the internet connection, then try again.',
    public_address_status: 'Upload the file to that address, or correct the public address of the file host.',
    host_path_has_other_file: 'In File hosts, select Show All Files… in the menu of the file host. Delete the file at the path of this feed, then try again.',
    host_path_of_feed: 'Give the file a different name, then try again.',
    too_large: 'The file is too large. Use a smaller file.',
  };
  for (const [code, text] of Object.entries(expected)) assert.equal(errorStep({ code }), text);
  assert.equal(retryHelps({ code: 'host_permission_denied', status: 502 }), false);
  assert.equal(retryHelps({ code: 'public_address_status', status: 502 }), false);
  for (const code of ['host_path_has_other_file', 'host_path_of_feed']) {
    assert.equal(ERROR_STEPS[code].needsUser, true);
    assert.equal(retryHelps({ code, status: 409 }), false);
  }
  for (const code of ['index_answer_too_large', 'service_error', 'write_not_verified']) {
    assert.equal(retryHelps({ code, status: 502 }), true);
  }
});

test('the SFTP add form uses the permission step', async () => {
  const source = shownSource('app.js');
  assert.match(source, /case 'host_permission_denied':[\s\S]*?errorStep\(error\)/);
});

test('release folder errors give a choice or a read step', () => {
  assert.equal(errorStep({ code: 'folder_copy_not_uploaded' }), 'Select Keep My Copy or Use the Hosted File.');
  assert.equal(errorStep({ code: 'folder_not_read' }), 'Read the feed again with Read Again on the page, then do the change again.');
  for (const code of ['folder_copy_not_uploaded', 'folder_not_read', 'host_path_has_other_file']) {
    assert.doesNotMatch(errorStep({ code }), /Open the page again/);
    assert.equal(retryHelps({ code, status: 503 }), false);
  }
});

test('a failed write shows one step, and the raw text is only in the fold "Details"', async () => {
  const { writeFailParts, errorStep } = await import('../ui/errors.js');
  const rule = 'musicindex ADR 0085 R-MSG-1 item 4 and ADR 0222: writeFailParts in errors.js gives the step in `text` and the raw text in `details`.';
  const unknown = writeFailParts({ code: 'unknown', message: 'disk I/O error' }, null);
  assert.equal(unknown.text, `Studio did not finish the write of this feed. ${errorStep({ code: 'unknown' })}`, rule);
  assert.equal(unknown.details, 'disk I/O error', rule);
  // The detail of the server comes before the message, as in the error notice.
  const host = writeFailParts({ code: 'host_unavailable', message: 'file host', details: { detail: 'Connection timed out' } }, null);
  assert.equal(host.text, `Studio did not finish the write of this feed. ${ERROR_STEPS.host_unavailable.step}`, rule);
  assert.equal(host.details, 'Connection timed out', rule);
  // The text of `bad_address` is the step (ADR 0245 item 8), so no fold repeats it.
  const address = writeFailParts({ code: 'bad_address', message: 'Correct the address of track 2.', text: 'Correct the address of track 2.' }, null);
  assert.equal(address.text, 'Studio did not finish the write of this feed. Correct the address of track 2.', rule);
  assert.equal(address.details, null, rule);
  // This step says that Studio wrote the files.
  assert.equal(writeFailParts({ code: 'write_not_verified' }, null).text, ERROR_STEPS.write_not_verified.step, rule);
  // The text of a taken path names the path (ADR 0360 item 11).
  const path = writeFailParts({ code: 'host_path_of_feed', text: 'The feed "A" has the path a/feed.xml.', message: 'The feed "A" has the path a/feed.xml.' }, null);
  assert.equal(path.text, `The feed "A" has the path a/feed.xml. ${ERROR_STEPS.host_path_of_feed.step}`, rule);
  assert.equal(path.details, null, rule);
  assert.equal(writeFailParts({ code: 'host_path_of_feed' }, null).text, ERROR_STEPS.host_path_of_feed.step, rule);
  // The step names "that address", so the text shows the address (ADR 0360 item 16).
  const status = writeFailParts({ code: 'public_address_status', text: 'https://a.example/feed.xml gave the status 404.', message: 'https://a.example/feed.xml gave the status 404.' }, null);
  assert.equal(status.text, `https://a.example/feed.xml gave the status 404. ${ERROR_STEPS.public_address_status.step}`, rule);
  assert.equal(status.details, null, rule);
  const sign = writeFailParts({ code: 'signature_required', message: 'raw sign error' }, 'Connect your Nostr signer.');
  assert.deepEqual(sign, { text: 'Connect your Nostr signer.', details: 'raw sign error' }, rule);
  assert.match(writeFailParts({ code: 'conflict' }, null).text, /^The hosted file changed/, rule);
  const times = { draft_started: 1, file_changed: 2 };
  assert.deepEqual(writeFailParts({ code: 'conflict', details: times }, null).conflict, times,
    'ADR 0370 items 38 to 40: the row of a change set shows the conflict times. Keep the details in writeFailParts of errors.js.');
  assert.equal(writeFailParts({ code: 'unknown' }, null).conflict, undefined, rule);
});

test('a missing Music Index feed shows the GUID in the error notice', async () => {
  const { errorStep } = await import('../ui/errors.js');
  const text = 'Music Index has no feed example-page.';
  assert.equal(errorStep({ code: 'not_in_index', text }), text);
});

test('a missing hosted file has its own open error, and a failed save keeps its status', async () => {
  const { draftOpenFailureTitle } = await import('../ui/errors.js');
  const { toolbarStatus } = await import('../ui/shell.js');
  const error = { code: 'feed_file_missing' };
  const load = { status: 'load_failed', error };
  const save = { status: 'failed', error };
  assert.equal(cannotOpen(load), true);
  assert.equal(draftOpenFailureTitle(load), 'Studio could not open the feed file.');
  assert.equal(draftOpenFailureTitle(load, true), 'Studio could not open the release file.', 'ADR 0374 item 68: a music feed is a release.');
  assert.equal(errorStep(error), 'The file host has no file at the path of this feed. Put the file back, then select Try Again.');
  for (const code of ['offline', 'not_found']) {
    assert.equal(draftOpenFailureTitle({ status: 'load_failed', error: { code } }, true), 'Studio could not open the draft.', code);
  }
  assert.deepEqual(toolbarStatus(load), { text: 'Not open', error: true });
  assert.deepEqual(toolbarStatus({ status: 'load_failed', error: { code: 'folder_not_read' } }), { text: 'No edits in Studio' });
  assert.equal(cannotOpen(save), false);
  assert.deepEqual(toolbarStatus(save), { text: 'Not saved', error: true });
});

const TEXT_RULE = 'musicindex ADR 0162 R-LANG-4 item 4: `error.message` can be English text of a file host or a library, so only the fold "Details" shows it. Use errorStep, errorLine or noticeParts of crates/api/ui/errors.js.';

test('an error shows its text, then the step of its code, then the general sentence', () => {
  const raw = 'disk I/O error';
  assert.equal(errorLine({ code: 'no_row', message: raw }, 'General.'), 'General.', TEXT_RULE);
  assert.equal(errorLine({ code: 'vault_locked', message: raw }, 'General.'), ERROR_STEPS.vault_locked.step, TEXT_RULE);
  assert.equal(errorLine({ code: 'vault_locked', message: raw, text: 'Texte.' }, 'General.'), 'Texte.', TEXT_RULE);
  assert.equal(errorLine(null, 'General.'), 'General.', TEXT_RULE);
  assert.equal(errorStep(pageError('This folder exists.')), 'This folder exists.', TEXT_RULE);
  assert.equal(pageError('Closed.', 'wrong_kind').code, 'wrong_kind');
});

test('the fold "Details" has the raw text, and no sentence shows two times', () => {
  assert.deepEqual(noticeParts({ code: 'unknown', message: 'disk I/O error' }), { step: errorStep({}), details: 'disk I/O error' }, TEXT_RULE);
  // The English message of a text is the same sentence.
  assert.deepEqual(noticeParts({ code: 'x', message: 'The file is absent.', text: 'Le fichier est absent.' }), { step: 'Le fichier est absent.', details: null }, TEXT_RULE);
  assert.deepEqual(noticeParts({ code: 'x', message: 'A.', text: 'A.', details: { detail: 'timeout' } }), { step: 'A.', details: 'timeout' }, TEXT_RULE);
  // The heading has the text already, so the step comes from the code.
  assert.deepEqual(noticeParts({ code: 'keyring_not_saved', message: 'A.', text: 'A.' }, 'A.'), { step: ERROR_STEPS.keyring_not_saved.step, details: null }, TEXT_RULE);
});

// Each use of `.message` in the UI. A use that is not here can show a raw
// English text. The rows of `refused` have a text that the page made.
const MESSAGE_USES = {
  'account.js': ['String(error?.message ??'],
  'app.js': ['new ApiError(response.status, error.code, error.message, error.details, error.text || null)', '${folderPlan.message}', '<p>${e.message}</p></details>'],
  'editor.js': ['${download.message && html`<details', '<p>${download.message}</p></details>', '${check.refused.message}'],
  'errors.js': ['error.details?.detail || error.message;', '(error.text && raw === error.message)', '`error.message` can be'],
  'peoplepages.js': ['${refused.message}'],
  'pickers.js': ['${note.message}'],
  'text.js': ['has an error: ${error.message}`'],
};

test('no module shows the raw message of an error', async () => {
  const { readdir } = await import('node:fs/promises');
  const folder = new URL('../ui/', import.meta.url);
  for (const file of (await readdir(folder)).filter((name) => /\.m?js$/.test(name))) {
    let source = await readFile(new URL(file, folder), 'utf8');
    for (const use of MESSAGE_USES[file] || []) {
      assert.ok(source.includes(use), `${file} does not have \`${use}\`. Remove it from MESSAGE_USES.`);
      source = source.replace(use, '');
    }
    const found = source.match(/^.*\.message\b.*$/m);
    assert.equal(found && found[0].trim().slice(0, 160), null, `${file}: ${TEXT_RULE}`);
  }
});
