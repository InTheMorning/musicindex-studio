// The view data for deleting a feed from its file host (ADR 0131).
// The API gives each state and each count. This module adds no feed rule.

// The goals of the choice sheet (ADR 0300 items 1 to 3). `action` is the
// stable key of a row, so the sheet does not compare titles.
import { clockTime } from './datetime.js';
import { isPodcast } from './shell.js';
import { t, tNodes } from './text.js';

const DELETE_CHOICES = [
  {
    action: 'move',
    get title() { return t('feeddelete-move-the-feed-to-a'); },
    get text() { return t('feeddelete-apps-and-music-index-follow'); },
    destructive: false,
  },
  {
    action: 'retire',
    get title() { return t('feeddelete-take-the-feed-out-of'); },
    get text() { return t('feeddelete-the-file-stays-you-can'); },
    destructive: false,
  },
  {
    action: 'delete',
    get title() { return t('feeddelete-delete-the-feed'); },
    get text() { return t('feeddelete-the-feed-stops-working-in'); },
    destructive: true,
  },
];

// The delete row stays hidden while Music Index may hold the feed (ADR 0300 item 2).
export function deleteChoices(state) {
  const choices = DELETE_CHOICES.filter((choice) => choice.action !== 'retire' || state?.hosted_hides !== true);
  if (state?.removal_done === true) return choices;
  return choices.filter((choice) => choice.action !== 'delete');
}

// The list for a manual-host delete uses only addresses that the core gives.
// After a check, each address in the list still answers (ADR 0293 item 35).
export function manualDeleteView(host, addresses, checked = false) {
  return {
    text: checked
      ? t('feeddelete-these-files-are-still-on', { host })
      : t('feeddelete-delete-these-files-by-hand', { host }),
    addresses: Array.isArray(addresses) ? addresses : [],
  };
}

// The line above the rows when this file is a leftover copy (ADR 0228
// item 20). The core gives the address of Music Index.
export function leftoverLine(state) {
  const removal = state?.removal;
  if (removal?.answer !== 'leftover_copy' || !removal.index_url) return null;
  return t('feeddelete-music-index-reads-this-feed-from', { address: removal.index_url });
}

// The domain line (ADR 0131 items 15 and 16): the title, then the text. The
// core gives the host as `address_host`, so this function does not read an
// address. `deleted` is true for a feed with a done delete.
export function domainLine(host, deleted = false) {
  if (typeof host !== 'string' || host.length === 0) return null;
  return {
    title: t('feeddelete-keep-the-domain', { host }),
    text: deleted
      ? t('feeddelete-if-it-expires-its-new')
      : t('feeddelete-if-it-expires-its-new-owner'),
  };
}

// The state points of the last sheet (ADR 0131 item 10). The third point
// is a list of parts. The part `{ strong }` is the button name, which the sheet
// shows in bold.
export const DELETE_POINTS = [
  { mark: '✓', get text() { return t('feeddelete-music-index-does-not-hold'); } },
  { mark: '✓', get text() { return t('feeddelete-studio-keeps-a-copy-of'); } },
  { mark: '↺', get text() { return tNodes('feeddelete-you-can-put-the-file', { button: (words) => ({ strong: words }) }); } },
];

// After a failed check, the sheet says nothing about Music Index (ADR 0200
// item 6).
export function deletePoints(failed) {
  return failed ? DELETE_POINTS.slice(1) : DELETE_POINTS;
}

// The Retire block shows when the feed asks to be removed, until the delete
// (ADR 0299 item 109).
export function retireBlockShown(state) {
  if (!state) return false;
  return state.ask !== 'no' && state.delete !== 'done';
}

// The notice under the head of a deleted feed, on each tab (ADR 0231 item
// 1). It is null for a feed that is not deleted. The buttons do the actions of
// the Retire block.
export function deletedNotice(feed) {
  if (feed?.host_deleted !== true) return null;
  return {
    text: t('feeddelete-the-feed-file-of-this', { source: isPodcast(feed) ? 'podcast' : 'release' }),
    actions: ['restore'],
  };
}

// `button` is the label of the button of a step, and `action` is its code.
const step = (number, title, text, done, button = null, action = null) => ({ number, title, text, done, button, action });

export function retireCheckedLine(time) {
  return time ? t('feeddelete-checked-at', { time }) : null;
}

// The state line of the head of the Retire block (ADR 0299 item 109).
export function retireHeadLine(state) {
  if (state?.ask === 'written_cleared') return t('feeddelete-review-and-write-to-stop');
  if (state?.ask === 'draft_only') return t('feeddelete-review-and-write-to-start');
  if (state?.removal_done === true) return t('feeddelete-ready-to-delete-the-file');
  return t('feeddelete-waiting-for-music-index');
}

// The code of the answer of the last Music Index check in step 2 (ADR 0299
// items 109 and 110), with its address. The core gives each answer.
function checkAnswer(state) {
  const removal = state.removal || {};
  if (removal.answer === 'leftover_copy') return removal.index_url ? { answer: 'leftover', address: removal.index_url } : { answer: 'none' };
  if (removal.answer === 'removed') return { answer: 'removed' };
  if (removal.answer === 'held_with_other_guid') return { answer: 'other-guid' };
  if (removal.answer === 'not_known_failed') return { answer: 'failed', address: String(removal.address) };
  if (removal.answer === 'not_known_no_guid') return { answer: 'no-guid' };
  return { answer: 'none' };
}

// The text of step 1 (ADR 0300 items 10 and 12). The core gives the write
// time and the podping fact. With no write time, the text is "Written."
function askLine(state) {
  if (state.ask === 'draft_only') return t('feeddelete-not-written-yet');
  if (state.ask === 'written') {
    return t('feeddelete-written', {
      timed: state.hide_written_at ? 'yes' : 'no',
      time: state.hide_written_at ? clockTime(state.hide_written_at * 1000, { seconds: true }) : '',
      podping: state.hide_podping ? 'yes' : 'no',
    });
  }
  if (state.ask === 'written_cleared') return t('feeddelete-hide-from-apps-is-off');
  return t('feeddelete-hide-from-apps-is-not');
}

export function retireSteps(state, checkedAt, now = null) {
  const removed = state.removal_done === true;
  const deleted = state.delete === 'done';
  const beforeWrite = state.ask === 'draft_only';
  const window = retireCheckWindow(state.hide_written_at, now, removed);
  const checkText = beforeWrite
    ? t('feeddelete-waits-for-step-1')
    : t('feeddelete-check-answer', { window: window ? 'yes' : 'no', address: '', ...checkAnswer(state) });
  // Codes. The page gives the label of each button.
  const buttons = beforeWrite ? ['stop', 'review'] : state.ask === 'written' ? ['stop'] : [];
  return [
    { ...step(1, t('feeddelete-the-feed-asks-to-be'), askLine(state), state.ask === 'written'), buttons },
    { ...step(2, t('feeddelete-music-index-removes-the-entry'), checkText, removed, t('feeddelete-check-again'), 'check'), note: retireCheckedLine(checkedAt), nextCheckAt: window?.nextCheckAt ?? null },
    step(3, t('feeddelete-delete-the-feed'), removed
      ? t('feeddelete-music-index-removed-the-entry')
      : t('feeddelete-wait-until-music-index-removes'), deleted,
      removed && !deleted ? t('feeddelete-delete-the-feed-button') : null, removed && !deleted ? 'delete' : null),
  ];
}

// The automatic check of step 2: each 30 seconds for 10 minutes after the
// write time of the core (ADR 0300 items 14 to 16). Null ends the checks.
export function retireCheckWindow(hideWrittenAt, now, removalDone = false) {
  if (removalDone || !Number.isFinite(hideWrittenAt) || !Number.isFinite(now)) return null;
  const elapsed = now - hideWrittenAt;
  if (elapsed < 0 || elapsed >= 600) return null;
  return { nextCheckAt: hideWrittenAt + (Math.floor(elapsed / 30) + 1) * 30 };
}

// The file list of a delete (ADR 0300 items 18 and 19). The core gives each
// candidate. `files` is the value that the delete draft route takes.
export function deleteFileList(candidates, files = []) {
  const chosen = new Set(Array.isArray(files) ? files : []);
  const rows = (Array.isArray(candidates) ? candidates : []).map((file) => ({
    ...file,
    check: chosen.has(file.id) ? 'on' : 'off',
  }));
  const selected = rows.filter((file) => file.check === 'on').map(({ id }) => id);
  return {
    rows,
    checkbox: selected.length === 0 ? 'off' : selected.length === rows.length ? 'on' : 'mixed',
    selectAllLabel: t('feeddelete-select-all'),
    deselectAllLabel: t('feeddelete-deselect-all'),
    selectAll: rows.map(({ id }) => id),
    deselectAll: [],
    files: selected,
  };
}

export function deleteButtonEnabled(confirmText, typedText) {
  return typeof confirmText === 'string' && confirmText.length > 0 && confirmText === typedText;
}

export function deleteWrite(diff) {
  const operations = diff?.operations || [];
  if (operations.some((op) => op.deletes_feed_file)) {
    const deletes = operations.filter((op) => op.kind === 'delete');
    return {
      label: t('feeddelete-delete-feed-files', { count: deletes.length }),
      destructive: true,
      cancel: t('feeddelete-cancel-the-delete'),
    };
  }
  if (operations.length === 0 || diff.changed !== false || diff.feed_move || operations.some((op) => op.kind !== 'delete' || op.deletes_feed_file)) return null;
  const deletes = operations;
  return {
    label: t('feeddelete-delete-files', { count: deletes.length }),
    destructive: true,
    cancel: null,
  };
}

export function refusedDelete(blocked) {
  return {
    kind: t('feeddelete-not-deleted'),
    tone: 'warning',
    text: blocked.pointer
      ? t('feeddelete-studio-does-not-delete-this')
      : t('feeddelete-these-feeds-use-the-file', { feeds: blocked.feed_titles.join(', ') }),
  };
}

// The second line of an operation row: what the operation means for the
// feed (task 022b, review of milestone 7a).
const OPERATION_NOTE = {
  get upload() { return t('feeddelete-the-feed-uses-this-file'); },
  get copy() { return t('feeddelete-a-spare-copy-the-feed'); },
  get delete() { return t('feeddelete-studio-deletes-it-after-the'); },
  get confirm() { return t('feeddelete-studio-makes-sure-that-the'); },
  get hold() { return t('feeddelete-the-old-copy-stays-studio'); },
};

// The note of an operation row. The core marks the row that deletes the feed
// file with `deletes_feed_file`, so the UI does not compare paths
// (ADR 0131 item 12).
export function operationNote(op) {
  if (op.kind === 'delete' && op.deletes_feed_file) return t('feeddelete-this-write-deletes-the-feed');
  return OPERATION_NOTE[op.kind] || '';
}
