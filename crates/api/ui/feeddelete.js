// The view data for deleting a feed from its file host (ADR 0131).
// The API gives each state and each count. This module adds no feed rule.

// The goals of the choice sheet (ADR 0300 items 1 to 3). `action` is the
// stable key of a row, so the sheet does not compare titles.
const DELETE_CHOICES = [
  {
    action: 'move',
    title: 'Move the feed to a different file host',
    text: 'Apps and Music Index follow. Nothing is lost.',
    destructive: false,
  },
  {
    action: 'retire',
    title: 'Take the feed out of the apps',
    text: 'The file stays. You can stop this later.',
    destructive: false,
  },
  {
    action: 'delete',
    title: 'Delete the feed',
    text: 'The feed stops working in each app.',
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
      ? `These files are still on ${host}. Delete them by hand, then select I Deleted These Files again.`
      : `Delete these files by hand on ${host}.`,
    addresses: Array.isArray(addresses) ? addresses : [],
  };
}

// The line above the rows when this file is a leftover copy (ADR 0228
// item 20). The core gives the address of Music Index.
export function leftoverLine(state) {
  const removal = state?.removal;
  if (removal?.answer !== 'leftover_copy' || !removal.index_url) return null;
  return `Music Index reads this feed from ${removal.index_url}. This file is a leftover copy.`;
}

// The domain line (ADR 0131 items 15 and 16): the title, then the text. The
// core gives the host as `address_host`, so this function does not read an
// address. `deleted` is true for a feed with a done delete.
export function domainLine(host, deleted = false) {
  if (typeof host !== 'string' || host.length === 0) return null;
  return {
    title: `Keep the domain ${host}.`,
    text: deleted
      ? 'If it expires, its new owner can publish a feed with the same GUID and collect the payments that apps still send to it.'
      : 'If it expires, its new owner can take over this feed and its payments.',
  };
}

// The state points of the last sheet (ADR 0131 item 10). The third point
// gives the button name apart, so that the sheet shows it in bold.
export const DELETE_POINTS = [
  { mark: '✓', text: 'Music Index does not hold this feed' },
  { mark: '✓', text: 'Studio keeps a copy of the feed' },
  { mark: '↺', text: 'You can put the file back later with', button: 'Put the File Back', after: 'on this feed' },
];

// After a failed check, the sheet says nothing about Music Index (ADR 0200
// item 6).
export function deletePoints(failed) {
  return failed ? DELETE_POINTS.slice(1) : DELETE_POINTS;
}

export const DELETE_SHEET_TITLE = 'Delete the Feed';
export const DELETE_CONFIRM_LABEL = 'Delete the Feed';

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
    text: 'The feed file of this release is deleted from its file host.',
    actions: ['restore'],
  };
}

const step = (number, title, text, done, button = null) => ({ number, title, text, done, button });

export function retireCheckedLine(time) {
  if (!time) return null;
  const value = Number.isFinite(time)
    ? new Date(time * 1000).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' })
    : time;
  return `Checked at ${value}`;
}

// The state line of the head of the Retire block (ADR 0299 item 109).
export function retireHeadLine(state) {
  if (state?.ask === 'written_cleared') return 'Review and write to stop.';
  if (state?.ask === 'draft_only') return 'Review and write to start.';
  if (state?.removal_done === true) return 'Ready to delete the file';
  return 'Waiting for Music Index';
}

// The answer of the last Music Index check, as one line of step 2
// (ADR 0299 items 109 and 110). The core gives each answer.
function removalLine(state) {
  const removal = state.removal || {};
  if (removal.answer === 'leftover_copy') return leftoverLine(state);
  if (removal.answer === 'removed') return 'Music Index does not hold this feed.';
  if (removal.answer === 'held_with_other_guid') return 'Music Index holds this feed with a different GUID.';
  if (removal.answer === 'not_known_failed') return `Studio could not read ${removal.address}.`;
  if (removal.answer === 'not_known_no_guid') return 'This feed has no GUID. Studio did not send a request.';
  return null;
}

// The text of step 1 (ADR 0300 items 10 and 12). The core gives the write
// time and the podping fact. With no write time, the text is "Written."
function askLine(state) {
  if (state.ask === 'draft_only') return 'Not written yet.';
  if (state.ask === 'written') {
    const time = retireCheckedLine(state.hide_written_at)?.slice('Checked at '.length);
    const at = time ? ` at ${time}` : '';
    return `Written${at}${state.hide_podping ? ', with a podping.' : '.'}`;
  }
  if (state.ask === 'written_cleared') return 'Hide from apps is off in the draft. The last write still hides the feed.';
  return 'Hide from apps is not on in the draft or last write.';
}

export function retireSteps(state, checkedAt, now = null) {
  const removed = state.removal_done === true;
  const deleted = state.delete === 'done';
  const beforeWrite = state.ask === 'draft_only';
  const window = retireCheckWindow(state.hide_written_at, now, removed);
  const answer = removalLine(state);
  const checkText = beforeWrite
    ? 'Waits for step 1.'
    : [
      window
        ? 'Music Index reads the feed after the podping. Studio checks again by itself for 10 minutes.'
        : 'Music Index reads the feed after the podping.',
      answer,
      'Studio cannot check Podcast Index.',
    ].filter(Boolean).join(' ');
  const buttons = beforeWrite ? ['Stop Retiring', 'Review'] : state.ask === 'written' ? ['Stop Retiring'] : [];
  return [
    { ...step(1, 'The feed asks to be removed', askLine(state), state.ask === 'written', buttons.at(-1) ?? null), buttons },
    { ...step(2, 'Music Index removes the entry', checkText, removed, 'Check Again'), note: retireCheckedLine(checkedAt), nextCheckAt: window?.nextCheckAt ?? null },
    step(3, 'Delete the feed', removed
      ? 'Music Index removed the entry. You can delete the file now.'
      : 'Wait until Music Index removes the entry.', deleted, removed && !deleted ? 'Delete the Feed' : null),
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
    selectAllLabel: 'Select All',
    deselectAllLabel: 'Deselect All',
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
      label: deletes.length === 1 ? 'Delete the Feed File' : `Delete ${deletes.length} Files`,
      destructive: true,
      cancel: 'Cancel the Delete',
    };
  }
  if (operations.length === 0 || diff.changed !== false || diff.feed_move || operations.some((op) => op.kind !== 'delete' || op.deletes_feed_file)) return null;
  const deletes = operations;
  return {
    label: `Delete ${deletes.length} ${deletes.length === 1 ? 'File' : 'Files'}`,
    destructive: true,
    cancel: null,
  };
}

export function refusedDelete(blocked) {
  return {
    kind: 'Not deleted',
    tone: 'warning',
    text: blocked.pointer
      ? 'Studio does not delete this file. It tells the apps the new address of the feed.'
      : `Studio does not delete this file. These feeds use it: ${blocked.feed_titles.join(', ')}`,
  };
}

// The second line of an operation row: what the operation means for the
// feed (task 022b, review of milestone 7a).
const OPERATION_NOTE = {
  upload: 'The feed uses this file.',
  copy: 'A spare copy. The feed does not use it.',
  delete: 'Studio deletes it after the feed is written.',
  confirm: 'Studio makes sure that the file host gives this file.',
  hold: 'The old copy stays. Studio asks you before it deletes this file.',
};

// The note of an operation row. The core marks the row that deletes the feed
// file with `deletes_feed_file`, so the UI does not compare paths
// (ADR 0131 item 12).
export function operationNote(op) {
  if (op.kind === 'delete' && op.deletes_feed_file) return 'This write deletes the feed file.';
  return OPERATION_NOTE[op.kind] || '';
}
