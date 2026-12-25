// The words of a move of a release (ADR 0148, ADR 0042). This module has no
// Preact and no browser state. The core gives the plan and the state of a
// move, and these functions give only their text (ADR 0065).
import { sizeText } from './assets.js';
import { t } from './text.js';

const counted = (count, one, many) => `${count} ${count === 1 ? one : many}`;

function hostName(connectors, id) {
  const found = connectors.find((c) => c.id === id);
  return found ? found.name : 'a removed file host';
}

// The values of "What moves" in the sheet "Move This Release…" (ADR 0180
// item 2). `value` is the word that the move routes take. The first value is
// the start value.
export const MOVE_SCOPES = [
  { value: 'both', get label() { return t('releasemove-feed-and-media-files'); } },
  { value: 'feed', get label() { return t('releasemove-feed-file-only'); } },
  { value: 'files', get label() { return t('releasemove-media-files-only'); } },
];

// The two text rows of the section "File hosts" (ADR 0180 item 1). `feed`
// is the feed row, `files` is the answer of the Files route. A row has no
// control: "Move This Release…" is the only move.
export function fileHostRows(feed, files, connectors) {
  const feedId = files.feed_move ? files.feed_move.connector_id : feed.connector_id;
  const releaseId = files.files_connector_id ?? feed.connector_id;
  return [
    {
      label: t('releasemove-feed-file'),
      host: feedId ? hostName(connectors, feedId) : t('releasemove-not-on-a-file-host'),
      address: feed.public_url || null,
    },
    {
      label: t('releasemove-media-files'),
      host: releaseId ? hostName(connectors, releaseId) : t('releasemove-not-on-a-file-host'),
      address: null,
    },
  ];
}

// The file host or the file hosts that give the old files. A file in the
// library that is on no file host goes from the library (ADR 0231 item 16).
// Studio can know only the addresses of a file that is on no known file host.
function fromText(plan, connectors) {
  const ids = plan.from_connector_ids;
  if (ids.length === 0) return plan.from_library > 0 ? t('releasemove-the-library') : t('releasemove-their-addresses');
  return ids.length === 1 ? hostName(connectors, ids[0]) : counted(ids.length, 'file host', 'file hosts');
}

// The rows of the plan: a label and a value, one row for each part that has
// a change (ADR 0148 items 2 and 3).
export function planRows(plan, connectors) {
  const to = hostName(connectors, plan.connector_id);
  const rows = [];
  if (plan.feed.moves) {
    const from = plan.feed.from_connector_id ? hostName(connectors, plan.feed.from_connector_id) : 'its address';
    rows.push({ label: t('releasemove-feed-file'), value: `${from} → ${to}` });
  } else if (plan.feed.stays) {
    rows.push({ label: t('releasemove-feed-file'), value: `Stays. ${to} cannot keep a feed file.` });
  }
  const part = (entry, one, many) => {
    if (entry.count > 0) {
      rows.push({ label: counted(entry.count, one, many), value: `${fromText(plan, connectors)} → ${to} · ${sizeText(entry.bytes)}` });
    }
  };
  part(plan.audio, 'audio file', 'audio files');
  part(plan.images, 'image', 'images');
  part(plan.other, 'other file', 'other files');
  if (plan.download.count > 0) {
    rows.push({ label: `${counted(plan.download.count, 'file', 'files')} not in the library`, value: t('releasemove-studio-downloads-them-first') });
  }
  if (plan.from_library > 0) {
    rows.push({ label: counted(plan.from_library, 'file', 'files'), value: t('releasemove-not-on-a-file-host-studio') });
  }
  if (plan.on_target > 0) {
    rows.push({ label: counted(plan.on_target, 'file', 'files'), value: `Already on ${to}` });
  }
  if (plan.new_files > 0) {
    rows.push({ label: counted(plan.new_files, 'new file', 'new files'), value: `Studio uploads them to ${to} at the write` });
  }
  // A move that copies no file leaves no old file, so the sheet has no
  // menu "Keep the old files for". This row gives the reason.
  const copies = plan.audio.count + plan.images.count + plan.other.count;
  if (!plan.nothing_to_move && plan.from_connector_ids.length === 0 && copies === 0) {
    rows.push({ label: t('releasemove-old-files'), value: t('releasemove-none-no-waiting-time') });
  }
  return rows;
}

// The text of each cause. The core gives the name of the file host as `host`
// for a file that is gone from its file host (ADR 0231 item 15).
const STAY_TEXT = {
  not_in_library: () => t('releasemove-not-in-the-library-so'),
  not_written: () => t('releasemove-not-on-a-file-host-yet'),
  gone_from_host: (stay) => `Not on ${stay.host || 'its file host'}. Studio cannot download it.`,
};

// The rows of the files that do not move (ADR 0148 item 3).
export const stayRows = (plan) => plan.stays.map((stay) => ({ name: stay.name, text: (STAY_TEXT[stay.reason] || (() => ''))(stay) }));

// The label of the check box of the deletion (ADR 0148 item 5).
export function deleteLabel(plan, connectors) {
  const ids = plan.from_connector_ids;
  const place = ids.length === 1 ? hostName(connectors, ids[0]) : 'the file hosts from before';
  return `Delete the files on ${place} when the move is complete`;
}

// The label of the check box of "Move All Releases…" (ADR 0148 item 16).
export const deleteAllLabel = (host) => `Delete the files on ${host} when each move is complete`;

export const DELETE_NOTE_ON = 'Studio asks you first. The feed pointer file always stays.';
export const DELETE_NOTE_OFF = 'The old files stay, and Studio does not ask again.';
export const waitLabel = (days) => `${days} days`;

const INDEX_TEXT = {
  get follows() { return t('releasemove-follows-the-new-feed-address'); },
  get different() { return t('releasemove-gives-a-different-feed-address'); },
  get unknown() { return t('releasemove-no-answer-the-days-decide'); },
};

// Music Index reads a moved feed some time after the write, so the first
// answer after a move can be "different". The Files page then reads the
// moves again: each 20 seconds, 15 times at most. "unknown" gets no read
// again, because Music Index gave no answer.
export const INDEX_READ_AGAIN_MS = 20000;
export const INDEX_READ_AGAIN_MAX = 15;
export function indexNeedsRead(moves, reads) {
  return reads < INDEX_READ_AGAIN_MAX && (moves || []).some((move) => move.index === 'different');
}

// The rows of a move that waits (ADR 0148 item 8).
export function waitingView(move, connectors) {
  const from = hostName(connectors, move.connector_id);
  const to = hostName(connectors, move.to_connector_id);
  const files = counted(move.records.length, 'file', 'files');
  const allFiles = move.records.length === 1 ? 'The file is' : `All ${move.records.length} are`;
  return {
    title: `Move to ${to}`,
    summary: `Waiting. ${files} ${move.records.length === 1 ? 'stays' : 'stay'} on ${from} until the checks pass.`,
    rows: [
      { label: t('releasemove-new-files-2'), value: `✓ ${allFiles} on ${to}` },
      { label: 'Music Index', value: INDEX_TEXT[move.index] },
      { label: t('releasemove-waiting-time'), value: `${move.days_passed} of ${move.wait_days} days` },
    ],
  };
}

// The notice of a ready move (ADR 0148 item 10).
export function readyNotice(move, connectors) {
  const count = move.records.length;
  return {
    strong: `The move to ${hostName(connectors, move.to_connector_id)} is complete.`,
    text: `${counted(count, 'old file is', 'old files are')} ready to delete from ${hostName(connectors, move.connector_id)}.`,
  };
}

// The notice of a feed move with files that stay (ADR 0148 item 15).
export function partMoveNotice(count, toId, fromId, connectors) {
  const from = fromId ? hostName(connectors, fromId) : 'the file host from before';
  return {
    strong: `The feed moves to ${hostName(connectors, toId)}. ${counted(count, 'file stays', 'files stay')} on ${from}.`,
    text: `The feed still works while ${from} keeps ${count === 1 ? 'this file' : 'these files'}.`,
  };
}

// The refusal of a move because a different file is at the feed path on the
// new file host (ADR 0178 items 4 and 5). `error` is an error of the API. The
// result is `null` for any other error. The core gives the file as the
// `details` of the error, and these functions give only its words.
export const REPLACE_LABEL = 'Replace the File';
export const REPLACE_NOTE = 'Review shows this replace before the write. Nothing changes on a file host until you write.';

export function existsRefusalView(error) {
  const file = error && error.code === 'file_exists' ? error.details : null;
  if (!file || !file.path) return null;
  // A path and a GUID are addresses, so only they use the code font.
  const facts = [
    { label: t('releasemove-file'), value: file.path, mono: true },
    { label: t('releasemove-title'), value: file.title || t('releasemove-not-a-feed-that-studio') },
  ];
  if (file.guid) facts.push({ label: 'GUID', value: file.guid, mono: true });
  facts.push({ label: t('releasemove-size'), value: sizeText(file.size) });
  return {
    title: t('releasemove-a-different-file-is-at'),
    text: `${file.host} has a file at ${file.path}. It is not a copy of this feed.`,
    facts,
    note: REPLACE_NOTE,
    replace: REPLACE_LABEL,
  };
}

// "Add to the Draft" is not available while the sheet waits for a plan, has
// nothing to move or shows a refusal (ADR 0178 item 8).
export function addDisabled(plan, busy, error) {
  return Boolean(busy || !plan || plan.nothing_to_move || existsRefusalView(error));
}

// The Review text of a feed move that replaces an old copy of the same feed
// (ADR 0178 item 3), or `null`.
export const REPLACES_COPY_NOTE = 'Replaces an old copy of this feed';
export const replacesCopyNote = (move) => (move && move.replaces_copy ? REPLACES_COPY_NOTE : null);

// The Review warning of a feed move that replaces a different file (ADR 0178
// item 6). It names the title of the file, or its path when it is not a feed.
export function replaceWarning(move) {
  const mark = move && move.replaces_file;
  if (!mark) return null;
  return {
    title: t('releasemove-this-move-replaces-a-different'),
    text: mark.title
      ? `The write replaces the feed "${mark.title}" at ${move.path}.`
      : `The write replaces the file ${move.path}. It is not a feed that Studio can read.`,
  };
}
