// The upload sheet model (ADR 0293 items 14 to 22).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { folderUploadView, manualUploadRows, shownUploadFeed, manualNewAddressWarning, uploadSheetModel, uploadProgress, MANUAL_UPLOAD_TEXT } from '../ui/manualupload.js';

test('a manual replacement names the old audio file (ADR 0351)', () => {
  const model = manualUploadRows([{ file_id: 1, path: 'New.mp3', status: 'open', replaces: 'https://example.test/Old.mp3' }], {}, 'Bandzoogle');
  assert.deepEqual(model.rows[0].replacement, {
    address: 'https://example.test/Old.mp3',
    text: 'If Bandzoogle can replace the file, upload the new file to that address. Paste its address.',
  });
});

test('the row model gives progress and adds the feed as the last row', () => {
  const model = manualUploadRows([
    { file_id: 1, path: 'track.mp3', size: 10, status: 'checked' },
    { file_id: 2, path: 'cover.jpg', size: 20, status: 'open' },
  ], { path: 'album.xml', files_done: false, review_required: false }, 'Bandzoogle');
  assert.equal(model.progress, '1 of 3', 'ADR 0293 item 14: show completed rows and the feed row. Fix manualUploadRows.');
  assert.deepEqual(model.rows.map((row) => row.kind), ['file', 'file', 'feed'], 'ADR 0293 item 14: put the feed last. Fix manualUploadRows.');
  assert.equal(model.rows[1].text, 'Upload it to Bandzoogle, then paste its address:', 'ADR 0293 item 15: name the host. Fix MANUAL_UPLOAD_TEXT.');
  assert.equal(model.rows[2].status, 'waiting', 'ADR 0293 item 18: the feed row waits while a file row is open. Fix manualUploadRows.');
});

test('the feed row asks for Review after the files, and is ready after it', () => {
  const rows = [{ file_id: 1, path: 'track.mp3', status: 'checked' }];
  const review = manualUploadRows(rows, { path: 'album.xml', files_done: true, review_required: true }, 'Bandzoogle').rows[1];
  assert.equal(review.status, 'review_required', 'ADR 0293 item 18: when each file is checked, the feed row shows Review the Feed. Fix manualUploadRows.');
  const ready = manualUploadRows(rows, { path: 'album.xml', files_done: true, review_required: false, ticket: 't' }, 'Bandzoogle').rows[1];
  assert.equal(ready.status, 'ready', 'ADR 0293 item 19: after Review, the feed row gives Save File and an address field. Fix manualUploadRows.');
  assert.equal(ready.text, 'Upload it to Bandzoogle, then paste its address:', 'ADR 0293 item 15: the feed row names the host. Fix manualUploadRows.');
});

test('the row model shows different and failed reads with the ADR text', () => {
  const model = manualUploadRows([
    { file_id: 1, path: 'track.mp3', status: 'different' },
    { file_id: 2, path: 'cover.jpg', status: 'read_failed' },
  ], null, 'Bandzoogle');
  assert.equal(model.rows[0].text, 'The file at this address is not the same file. Bandzoogle can change a file.', 'ADR 0293 item 17: explain different bytes. Fix MANUAL_UPLOAD_TEXT.');
  assert.equal(model.rows[1].text, 'Studio could not read this address.', 'ADR 0293 item 17: explain a failed read. Fix MANUAL_UPLOAD_TEXT.');
  assert.equal(MANUAL_UPLOAD_TEXT.review, 'Review the Feed', 'ADR 0293 item 18: require a feed review. Fix MANUAL_UPLOAD_TEXT.');
});

test('the new-address warning gives both addresses and the two actions', () => {
  const warning = manualNewAddressWarning({ before: 'https://site/old.xml', now: 'https://site/new.xml' }, 'Bandzoogle');
  assert.deepEqual(warning, {
    before: 'Before: https://site/old.xml',
    now: 'Now: https://site/new.xml',
    text: 'If Bandzoogle can replace the earlier upload, do that and paste its address.',
    pasteAgain: 'Paste Again',
    useNewAddress: 'Use the New Address',
  }, 'ADR 0293 item 28: show both addresses and the required choices. Fix manualNewAddressWarning.');
  assert.equal(manualNewAddressWarning({ before: 'https://site/old.xml' }, 'Bandzoogle'), null,
    'ADR 0293 item 28: show the warning only when both addresses exist. Fix manualNewAddressWarning.');
});

test('a file row names the planned address before and after a wrong address', () => {
  const planned = 'https://music.example/album/song.mp3';
  const model = manualUploadRows([
    { file_id: 1, status: 'open', address: planned, planned_address: planned },
    { file_id: 2, status: 'wrong_address', address: 'https://music.example/other.mp3', planned_address: planned },
  ], null, 'Site');
  assert.equal(model.rows[0].address, planned);
  assert.equal(model.rows[0].text, `Upload the file to this planned address: ${planned}`);
  assert.equal(model.rows[1].text, model.rows[0].text);
  assert.equal(model.done, 0);
});

for (const desktop of [true, false]) {
  for (const keeps_names of [true, false]) {
    test(`the upload sheet gives the actions for desktop=${desktop}, keeps_names=${keeps_names}`, () => {
      const model = uploadSheetModel({ keeps_names, public_address: 'https://music.example', show_folder: desktop, rows: [{ needed: true }, { needed: true }] }, desktop);
      assert.equal(model.save, desktop ? (keeps_names ? 'Show in Folder' : 'Save 2 Files') : 'Download as .zip');
      assert.equal(model.showFolder, desktop);
      assert.equal(model.check, keeps_names);
      assert.equal(model.needsAddress, false);
      assert.equal(model.instruction, keeps_names ? (desktop ? 'Upload the folder to your site.' : 'Unzip it and upload the folder to your site.')
        : 'Upload the files to your site, then paste their addresses.');
    });
  }
}

test('a host with no public address offers Edit in place of Check', () => {
  const model = uploadSheetModel({ keeps_names: true }, true);
  assert.equal(model.check, false);
  assert.equal(model.needsAddress, true);
  assert.equal(model.addressHint, 'Add the public address of the folder to check your upload.');
  assert.equal(model.notAtAddress, 'Not at its address yet');
  assert.equal(model.noMatch, 'This address matches no file of this release');
  assert.equal(MANUAL_UPLOAD_TEXT.title('Site'), 'Upload it yourself · Site');
});

for (const keeps_names of [true, false]) {
  test(`an upload folder without file manager access keeps Save Files for keeps_names=${keeps_names}`, () => {
    const model = uploadSheetModel({ keeps_names, save_folder: '/uploads', rows: [{ needed: true }] }, true);
    assert.equal(model.save, 'Save 1 File');
    assert.equal(model.saveFiles, true);
    assert.equal(model.saveFolder, true);
    assert.equal(model.showFolder, false);
  });
}

test('a folder file host has no Save Files, because its files are in the folder', () => {
  const model = uploadSheetModel({ keeps_names: true, local: true, save_folder: '/site', rows: [{ path: 'album/a.mp3' }] }, true);
  assert.equal(model.saveFiles, false);
});


test('written files show the result of each address check and keep their kinds', () => {
  const model = manualUploadRows([
    { kind: 'written_file', path: 'a/a.xml', matches: true },
    { kind: 'written_file', path: 'b.xml', matches: false },
    { kind: 'written_file', path: 'c.xml', status: 'read_failed' },
    { kind: 'pointer_file', path: 'old.xml' },
  ], null);
  assert.deepEqual(model.rows.slice(0, 3).map((row) => row.text), ['✓ Uploaded', 'Old file at this address', 'Old file at this address']);
  assert.equal(model.rows[3].kind, 'pointer_file');
  const sheet = uploadSheetModel({ folder_upload: true, host_name: 'Site', rows: model.rows, keeps_names: true });
  assert.equal(sheet.title, 'Upload 4 files to Site');
  assert.equal(sheet.checkLabel, 'Check the Addresses');
  assert.equal(sheet.folderLabel, 'Show the Folder');
});


test('linked folder sessions keep each written file once and keep the feed sequence', () => {
  const view = folderUploadView([
    { folder_upload: true, connector_id: 1, feed_id: 1, rows: [
      { kind: 'written_file', path: 'cover.jpg' }, { kind: 'written_file', path: 'a/a.xml' },
    ] },
    { folder_upload: true, connector_id: 1, feed_id: 2, rows: [
      { kind: 'written_file', path: 'cover.jpg' }, { kind: 'written_file', path: 'artist.xml' },
    ] },
  ]);
  assert.deepEqual(view.rows.map((row) => row.path), ['cover.jpg', 'a/a.xml', 'artist.xml']);
  assert.equal(view.feed, null);
});

test('pointer checks keep the old address and show the new address result', () => {
  const model = manualUploadRows([
    { kind: 'pointer_file', path: 'a.xml', address: 'https://old.example/a.xml', matches: true },
    { kind: 'written_file', path: 'a.xml', address: 'https://new.example/a.xml', matches: false },
  ], null);
  assert.equal(model.rows[0].text, '✓ Points to the new address');
  assert.equal(model.rows[0].address, 'https://old.example/a.xml');
  assert.equal(model.rows[1].text, 'Old file at this address');
  const view = folderUploadView([{ folder_upload: true, connector_id: 1, rows: model.rows }]);
  assert.equal(view.rows.length, 2);
});

test('the temporary area gives the server upload steps and waits for Check', () => {
  const model = uploadSheetModel({
    temporary: true, keeps_names: true, folder_upload: true, public_address: 'https://example.com/music', zip_ticket: 'ticket',
  });
  assert.equal(model.title, null);
  assert.equal(model.save, 'Download as .zip');
  assert.equal(model.download, true);
  assert.equal(model.instruction, 'Unzip it and upload the folder to your site.');
  assert.equal(model.check, true);
  assert.equal(model.checkLabel, 'Check');
  assert.equal(model.autoCheck, false);
  assert.equal(model.showCheckCount, true);
});

test('the temporary upload sheet disables the download without a ticket', () => {
  const model = uploadSheetModel({
    temporary: true, keeps_names: true, folder_upload: true, public_address: 'https://example.com/music', zip_ticket: null,
  });
  assert.equal(model.download, false);
});

test('batch Review uses Upload It Yourself', async () => {
  const { readFile } = await import('node:fs/promises');
  const app = await readFile(new URL('../ui/app.js', import.meta.url), 'utf8');
  assert.match(app, /openManualUpload\(feed.feed_id\).*?>Upload It Yourself…<\/button>/);
});

test('ADR 0366 item 25: a session of a different diff needs a review', () => {
  const owner = 'ADR 0366 item 25: only the diff that the person approved in this sheet gives Save File. Fix shownUploadFeed in crates/api/ui/manualupload.js.';
  const feed = { path: 'album.xml', files_done: true, review_required: false, diff_id: 'later', ticket: 't' };
  const row = (shown) => manualUploadRows([], shown, 'Bandzoogle').rows[0].status;
  assert.equal(row(shownUploadFeed(feed, 'first')), 'review_required', owner);
  assert.equal(row(shownUploadFeed(feed, 'later')), 'ready', owner);
  assert.equal(row(shownUploadFeed(feed, null)), 'ready', `${owner} A saved session shows its own diff.`);
  assert.equal(row(shownUploadFeed({ ...feed, files_done: false }, 'first')), 'waiting', owner);
  assert.equal(manualUploadRows([], { ...feed, review_required: true }, 'Site').rows[0].text, 'The draft changed after Review. Review the feed again before the upload.', `${owner} A session with no files has no new address in its feed.`);
  const open = { ...feed, files_done: false, approved: true };
  assert.equal(shownUploadFeed(open, 'later', true), null, `${owner} A host that keeps names shows no feed row with an approval.`);
  assert.equal(row(shownUploadFeed(open, 'first', true)), 'review_required', owner);
  const changed = manualUploadRows([], shownUploadFeed({ ...open, approved: false }, 'later', true), 'Site').rows[0];
  assert.deepEqual([changed.status, changed.text], ['review_required', 'The draft changed after Review. Review the feed again before the upload.'], owner);
});

test('upload progress waits for the session', () => {
  const { progress } = manualUploadRows([], null);
  assert.equal(uploadProgress(null, progress), 'Loading…');
  assert.equal(uploadProgress({ rows: [] }, progress), '0 of 0');
  assert.equal(uploadProgress({ keeps_names: true }, progress), null);
});

test('the upload sheet can name the work while its view loads', () => {
  assert.equal(uploadProgress(null, '0 of 0', 'Reading the files…'), 'Reading the files…');
});
