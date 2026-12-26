// The words of a move of a release (ADR 0148, ADR 0042). This module has no
// Preact and no browser state. The core gives the plan and the state of a
// move, and these functions give only their text (ADR 0065).
import { sizeText } from './assets.js';
import { t } from './text.js';

function hostName(connectors, id) {
  const found = connectors.find((c) => c.id === id);
  return found ? found.name : t('releasemove-a-removed-file-host');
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
  return ids.length === 1 ? hostName(connectors, ids[0]) : t('releasemove-count-file-hosts', { count: ids.length });
}

// The rows of the plan: a label and a value, one row for each part that has
// a change (ADR 0148 items 2 and 3).
export function planRows(plan, connectors) {
  const to = hostName(connectors, plan.connector_id);
  const rows = [];
  if (plan.feed.moves) {
    const from = plan.feed.from_connector_id ? hostName(connectors, plan.feed.from_connector_id) : t('releasemove-its-address');
    rows.push({ label: t('releasemove-feed-file'), value: `${from} → ${to}` });
  } else if (plan.feed.stays) {
    rows.push({ label: t('releasemove-feed-file'), value: t('releasemove-stays-cannot-keep-a-feed-file', { host: to }) });
  }
  const part = (entry, label) => {
    if (entry.count > 0) {
      rows.push({ label: label(entry.count), value: `${fromText(plan, connectors)} → ${to} · ${sizeText(entry.bytes)}` });
    }
  };
  part(plan.audio, (count) => t('releasemove-count-audio-files', { count }));
  part(plan.images, (count) => t('releasemove-count-images', { count }));
  part(plan.other, (count) => t('releasemove-count-other-files', { count }));
  if (plan.download.count > 0) {
    rows.push({ label: t('releasemove-count-files-not-in-the-library', { count: plan.download.count }), value: t('releasemove-studio-downloads-them-first') });
  }
  if (plan.from_library > 0) {
    rows.push({ label: t('releasemove-count-files', { count: plan.from_library }), value: t('releasemove-not-on-a-file-host-studio') });
  }
  if (plan.on_target > 0) {
    rows.push({ label: t('releasemove-count-files', { count: plan.on_target }), value: t('releasemove-already-on', { host: to }) });
  }
  if (plan.new_files > 0) {
    rows.push({ label: t('releasemove-count-new-files', { count: plan.new_files }), value: t('releasemove-studio-uploads-them-at-the-write', { host: to }) });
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
  gone_from_host: (stay) => (stay.host
    ? t('releasemove-not-on-the-host-studio-cannot', { host: stay.host })
    : t('releasemove-not-on-its-file-host-studio')),
};

// The rows of the files that do not move (ADR 0148 item 3).
export const stayRows = (plan) => plan.stays.map((stay) => ({ name: stay.name, text: (STAY_TEXT[stay.reason] || (() => ''))(stay) }));

// The label of the check box of the deletion (ADR 0148 item 5).
export function deleteLabel(plan, connectors) {
  const ids = plan.from_connector_ids;
  return ids.length === 1
    ? t('releasemove-delete-the-files-on', { host: hostName(connectors, ids[0]) })
    : t('releasemove-delete-the-files-on-the-hosts-from-before');
}

// The label of the check box of "Move All Releases…" (ADR 0148 item 16).
export const deleteAllLabel = (host) => t('releasemove-delete-the-files-on-after-each-move', { host });

// The line below the check box of the deletion. `later` is its state.
export const deleteNote = (later) => (later
  ? t('releasemove-studio-asks-you-first')
  : t('releasemove-the-old-files-stay'));
export const waitLabel = (days) => t('releasemove-wait-days', { days });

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
  const count = move.records.length;
  return {
    title: t('releasemove-move-to', { host: to }),
    summary: t('releasemove-waiting-files-stay', { count, host: from }),
    rows: [
      { label: t('releasemove-new-files-2'), value: t('releasemove-the-files-are-on', { count, host: to }) },
      { label: 'Music Index', value: INDEX_TEXT[move.index] },
      { label: t('releasemove-waiting-time'), value: t('releasemove-days-passed', { passed: move.days_passed, days: move.wait_days }) },
    ],
  };
}

// The notice of a ready move (ADR 0148 item 10).
export function readyNotice(move, connectors) {
  const count = move.records.length;
  return {
    strong: t('releasemove-the-move-is-complete', { host: hostName(connectors, move.to_connector_id) }),
    text: t('releasemove-old-files-are-ready', { count, host: hostName(connectors, move.connector_id) }),
  };
}

// The notice of a feed move with files that stay (ADR 0148 item 15).
export function partMoveNotice(count, toId, fromId, connectors) {
  const to = hostName(connectors, toId);
  if (!fromId) {
    return {
      strong: t('releasemove-the-feed-moves-files-stay-before', { count, to }),
      text: t('releasemove-the-feed-still-works-before', { count }),
    };
  }
  const from = hostName(connectors, fromId);
  return {
    strong: t('releasemove-the-feed-moves-files-stay', { count, to, from }),
    text: t('releasemove-the-feed-still-works', { count, from }),
  };
}

// The refusal of a move because a different file is at the feed path on the
// new file host (ADR 0178 items 4 and 5). `error` is an error of the API. The
// result is `null` for any other error. The core gives the file as the
// `details` of the error, and these functions give only its words. The name of
// the file host comes from `connectors`, because the error has the stored name.
export const replaceLabel = () => t('releasemove-replace-the-file');

export function existsRefusalView(error, connectors = []) {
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
    text: t('releasemove-the-host-has-a-file-at', { host: connectors.find((c) => c.id === file.connector_id)?.name ?? file.host, path: file.path }),
    facts,
    note: t('releasemove-review-shows-this-replace'),
    replace: replaceLabel(),
  };
}

// "Add to the Draft" is not available while the sheet waits for a plan, has
// nothing to move or shows a refusal (ADR 0178 item 8).
export function addDisabled(plan, busy, error) {
  return Boolean(busy || !plan || plan.nothing_to_move || existsRefusalView(error));
}

// The Review text of a feed move that replaces an old copy of the same feed
// (ADR 0178 item 3), or `null`.
export const replacesCopyNote = (move) => (move && move.replaces_copy ? t('releasemove-replaces-an-old-copy') : null);

// The Review warning of a feed move that replaces a different file (ADR 0178
// item 6). It names the title of the file, or its path when it is not a feed.
export function replaceWarning(move) {
  const mark = move && move.replaces_file;
  if (!mark) return null;
  return {
    title: t('releasemove-this-move-replaces-a-different'),
    text: mark.title
      ? t('releasemove-the-write-replaces-the-feed', { title: mark.title, path: move.path })
      : t('releasemove-the-write-replaces-the-file', { path: move.path }),
  };
}
