// Text and rows for the upload sheet (ADR 0293 items 14 to 22).

import { t } from './text.js';

export const MANUAL_UPLOAD_TEXT = {
  title: (host) => `Upload it yourself · ${host}`,
  progress: (done, count) => `${done} of ${count}`,
  upload: (host) => `Upload it to ${host}, then paste its address:`,
  different: (host) => `The file at this address is not the same file. ${host} can change a file.`,
  plannedAddress: (address) => `Upload the file to this planned address: ${address}`,
  get readFailed() { return t('manualupload-studio-could-not-read-this'); },
  get feedDifferent() { return t('manualupload-the-file-at-this-address-is'); },
  get review() { return t('manualupload-review-the-feed'); },
  get approve() { return t('manualupload-approve-the-changes'); },
  get changedHint() { return t('manualupload-the-draft-changed-after-review'); },
  get reviewHint() { return t('manualupload-each-file-is-on-the'); },
  get filesNotChecked() { return t('manualupload-check-each-file-row-before'); },
  addressBefore: (address) => `Before: ${address}`,
  addressNow: (address) => `Now: ${address}`,
  newAddress: (host) => `If ${host} can replace the earlier upload, do that and paste its address.`,
  get pasteAgain() { return t('manualupload-paste-again'); },
  get useNewAddress() { return t('manualupload-use-the-new-address'); },
};

// Give the warning for a feed address that changed (ADR 0293 item 28).
export function manualNewAddressWarning(details, host = '') {
  if (!details?.before || !details?.now) return null;
  return {
    before: MANUAL_UPLOAD_TEXT.addressBefore(details.before),
    now: MANUAL_UPLOAD_TEXT.addressNow(details.now),
    text: MANUAL_UPLOAD_TEXT.newAddress(host),
    pasteAgain: MANUAL_UPLOAD_TEXT.pasteAgain,
    useNewAddress: MANUAL_UPLOAD_TEXT.useNewAddress,
  };
}

// The feed of the upload sheet. With an approval in this opening, a session
// of a different diff needs Review the Feed (ADR 0366 item 25). A host that
// keeps names has no feed row, except when the draft has no approval.
export function shownUploadFeed(feed, approvedDiff, keepsNames = false) {
  if (!feed) return feed;
  const different = Boolean(approvedDiff) && feed.diff_id !== approvedDiff;
  if (keepsNames) return different || feed.approved === false ? { ...feed, files_done: true, review_required: true, ticket: null, changed: true } : null;
  if (!different || !feed.files_done) return feed;
  return { ...feed, review_required: true, ticket: null, changed: true };
}

// Give each upload row its text and status (ADR 0293 items 14 to 22).
export function manualUploadRows(rows = [], feed = {}, host = '') {
  const all = rows.map((row) => ({ ...row, kind: row.kind || 'file', label: row.path,
    replacement: row.replaces ? {
      address: row.replaces,
      text: `If ${host} can replace the file, upload the new file to that address. Paste its address.`,
    } : null,
    text: row.kind === 'pointer_file' ? (row.matches === true ? t('manualupload-points-to-the-new-address') : t('manualupload-old-file-at-this-address'))
      : row.kind === 'written_file' ? (row.matches === true ? t('manualupload-uploaded')
        : row.temporary ? (row.matches === false ? t('manualupload-not-at-its-address-yet') : null) : t('manualupload-old-file-at-this-address'))
      : row.status === 'wrong_address' ? MANUAL_UPLOAD_TEXT.plannedAddress(row.planned_address)
      : row.status === 'open' && row.planned_address ? MANUAL_UPLOAD_TEXT.plannedAddress(row.planned_address)
      : row.status === 'different' ? MANUAL_UPLOAD_TEXT.different(host)
      : row.status === 'read_failed' ? MANUAL_UPLOAD_TEXT.readFailed
        : row.status === 'open' ? MANUAL_UPLOAD_TEXT.upload(host) : null }));
  // The feed row waits for the file rows. When they are done, the draft has
  // new addresses, and the person reviews the feed before its file is ready
  // (ADR 0293 item 18). With no file rows, only a changed draft needs it.
  const feedStatus = (state) => (!state.files_done ? 'waiting' : state.review_required ? 'review_required' : 'ready');
  if (feed?.path) {
    const status = feedStatus(feed);
    all.push({ ...feed, kind: 'feed', label: feed.path, status,
      text: status === 'waiting' ? MANUAL_UPLOAD_TEXT.filesNotChecked : status === 'review_required' ? (feed.changed || !rows.length ? MANUAL_UPLOAD_TEXT.changedHint : MANUAL_UPLOAD_TEXT.reviewHint) : MANUAL_UPLOAD_TEXT.upload(host) });
  }
  const done = rows.filter((row) => ['checked', 'accepted'].includes(row.status)).length;
  return { rows: all, done, count: all.length, progress: MANUAL_UPLOAD_TEXT.progress(done, all.length) };
}

export function uploadProgress(view, progress, loading = t('manualupload-loading')) {
  if (!view) return loading;
  return view.keeps_names ? null : progress;
}

// Give the actions and instructions for the two upload modes.
export function uploadSheetModel(view = {}, desktop = false) {
  const keepsNames = Boolean(view.keeps_names);
  const folderUpload = Boolean(view.folder_upload);
  const localUpload = folderUpload && !view.temporary;
  const count = (view.rows || []).filter((row) => row.needed || row.applied_address).length;
  return {
    keepsNames,
    folderUpload,
    autoCheck: localUpload,
    showCheckCount: !localUpload,
    title: localUpload ? `Upload ${(view.rows || []).length} ${(view.rows || []).length === 1 ? 'file' : 'files'} to ${view.host_name}` : null,
    checkLabel: localUpload ? t('manualupload-check-the-addresses') : t('manualupload-check'),
    folderLabel: folderUpload ? t('manualupload-show-the-folder') : t('manualupload-show-in-folder'),
    save: desktop ? (keepsNames && view.show_folder ? t('manualupload-show-in-folder') : `Save ${count} ${count === 1 ? 'File' : 'Files'}`) : t('manualupload-download-as-zip'),
    saveFolder: desktop,
    download: !desktop && Boolean(view.zip_ticket),
    showFolder: desktop && Boolean(view.show_folder),
    // A folder file host already has each file in its folder, so its rows
    // need no save.
    saveFiles: desktop && count > 0 && (!keepsNames || !view.show_folder),
    instruction: keepsNames ? (desktop ? t('manualupload-upload-the-folder-to-your') : t('manualupload-unzip-it-and-upload-the'))
      : t('manualupload-upload-the-files-to-your'),
    check: keepsNames && Boolean(view.public_address),
    needsAddress: keepsNames && !view.public_address,
    addressHint: t('manualupload-add-the-public-address-of'),
    noMatch: t('manualupload-this-address-matches-no-file'),
    notAtAddress: t('manualupload-not-at-its-address-yet'),
  };
}

// Put the sessions in one list. Give each written file one row.
export function folderUploadView(views = []) {
  const first = views[0];
  if (!first?.folder_upload) return first;
  const rows = new Map();
  for (const view of views) {
    for (const row of view.rows || []) {
      const key = `${view.connector_id}:${row.kind}:${row.path}:${row.address}`;
      if (!rows.has(key)) rows.set(key, { ...row, feed_id: view.feed_id });
    }
  }
  return { ...first, feed: null, rows: [...rows.values()] };
}
