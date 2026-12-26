// The model of a server that holds no assets (ADR 0105, ADR 0042). This
// module has no Preact and no browser state. The Node tests in
// `ui-tests/assets.test.mjs` examine it. Each function gives a display
// value of the row of a library file. The core owns the rules: it sets
// `local`, `copies`, `expires_at` and `removed_at`, and the UI only names
// the state (ADR 0065).

import { displayDate } from './datetime.js';
import { decimal, t } from './text.js';

// The state of a file on a server that holds no assets: `removed`, `pending`,
// `server_only` or `on_host`. The result is `null` for a file with none of
// these states, and always when the server holds assets.
export function fileState(file, { holdAssets = true } = {}) {
  if (holdAssets) return null;
  if (file.removed_at != null) return 'removed';
  if (file.expires_at != null) return 'pending';
  if (file.local && file.copies.length === 0) return 'server_only';
  if (file.copies.length > 0) return 'on_host';
  return null;
}

// The status line of a file, or `null` when `fileState` gives no state.
export function fileStatus(file, { holdAssets = true } = {}) {
  switch (fileState(file, { holdAssets })) {
    case 'removed': return t('assets-removed-from-this-server-on', { date: displayDate(file.removed_at * 1000) });
    case 'pending': return t('assets-waits-for-the-write', { date: displayDate(file.expires_at * 1000) });
    case 'server_only': return t('assets-on-this-server-only');
    case 'on_host': return t('assets-on-its-file-host');
    default: return null;
  }
}

// "Download to This Device" works on a server in the two modes. A file needs
// its bytes on the server or a copy on a file host.
export function canDownloadToDevice(file, { server }) {
  return Boolean(server) && file.removed_at == null && (file.local || file.copies.length > 0);
}

// A copy reads the file bytes, so a removed file cannot be copied (ADR 0105
// item 10). Studio offers only "Add the File Again".
export function canCopyFile(file) {
  return file.removed_at == null;
}

// The number of removed files that the feed uses. The write refuses the
// draft until the user adds each one again (ADR 0105 item 10).
export function missingCount(files) {
  return files.filter((file) => file.removed_at != null && file.in_use).length;
}

export function missingNotice(count) {
  return { strong: t('assets-files-of-this-draft-missing', { count }), text: t('assets-studio-cannot-write-until-you', { count }) };
}

// The notice at the top of the Files page (ADR 0105 item 17).
export const SERVER_NOTICE = {
  get strong() { return t('assets-this-server-keeps-no-audio'); },
  get text() { return t('assets-after-each-write-studio-removes'); },
};

// The notice of the sheet "Add tracks" (ADR 0105 item 9).
export const addTracksNotice = () => t('assets-this-server-keeps-the-files');

// The notice of the review sheet (ADR 0105 item 19). `count` is the number
// of files that the write sends.
export function reviewNotice(count) {
  return t('assets-after-the-write', { count });
}

// The texts of the open entry of a file, by state. `date` is the text of
// the date, `host` is the name of the file host.
export const ENTRY_TEXT = {
  pending: (date, host) => [
    t('assets-studio-keeps-this-file-on', { date }),
    t('assets-studio-sends-this-file-to', { host }),
  ],
  on_host: (host) => t('assets-this-server-keeps-no-copy', { host }),
  server_only: (host) => ({
    strong: t('assets-no-file-host-has-this'),
    text: t('assets-this-server-keeps-it-until', { host }),
  }),
  removed: (days = 7) => ({
    strong: t('assets-studio-removed-this-file'),
    text: t('assets-the-draft-waited-more-than', { days }),
  }),
};

const SIZE_TEXTS = [
  (value) => t('size-b', { value }),
  (value) => t('size-kb', { value }),
  (value) => t('size-mb', { value }),
  (value) => t('size-gb', { value }),
  (value) => t('size-tb', { value }),
];

// The size of a number of bytes in a short and plain unit, such as "7.8 MB".
export function sizeText(bytes) {
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < SIZE_TEXTS.length - 1) { value /= 1024; unit += 1; }
  const whole = unit === 0 || (value >= 10 && Number.isInteger(value));
  return SIZE_TEXTS[unit](whole ? value : decimal(value, 1));
}

// A number of megabytes with one decimal, for a list that shows each size in
// the same unit.
export const megabytesText = (value) => t('size-mb', { value: decimal(value, 1) });

// The rows of the Settings section "Files on this server" (ADR 0105 item
// 17). `storage` is `{ used, limit }` from the status route, or `null`.
// `size` formats a number of bytes.
export function serverFilesRows(storage, size) {
  const rows = [
    { label: t('assets-audio-and-images'), summary: t('assets-kept-until-the-write-for') },
    { label: t('assets-feed-xml-drafts-and-versions'), summary: t('assets-kept') },
  ];
  if (storage) rows.push({ label: t('assets-space-in-use'), summary: t('assets-used-of-limit', { used: size(storage.used), limit: size(storage.limit) }) });
  return rows;
}

export const serverFilesNote = () => t('assets-the-operator-of-this-server');
