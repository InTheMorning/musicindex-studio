// The view data for deleting a feed from its file host (ADR 0131).
// The API gives each state and each count. This module adds no feed rule.

// The goals of the choice sheet (ADR 0131 items 1 to 4). `action` is the
// stable key of a row, so the sheet does not compare titles.
const DELETE_CHOICES = [
  {
    action: 'move',
    title: 'Put the feed on a different file host',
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
    title: 'Delete the file',
    text: 'Music Index does not hold this feed.',
    destructive: true,
  },
];

// The row "Delete the file" shows only after Music Index removed the entry
// (ADR 0200 item 4).
export function deleteChoices(state) {
  if (state?.removal_done === true) return DELETE_CHOICES;
  return DELETE_CHOICES.slice(0, 2);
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

// The Retire block shows when the feed asks to be removed, until the delete
// (ADR 0284 item 1).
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
  return time ? `Checked at ${time}` : null;
}

// The state line of the head of the Retire block (ADR 0284 item 4).
export function retireHeadLine(state) {
  if (state?.ask === 'written_cleared') return 'Write the draft to stop';
  if (state?.ask === 'draft_only') return 'Write the draft to start';
  if (state?.removal_done === true) return 'Ready to delete the file';
  return 'Waiting for Music Index';
}

export function retireSteps(state, checkedAt) {
  const askDone = state.ask === 'draft_only' || state.ask === 'written';
  const askText = state.ask === 'draft_only'
    ? 'Hide from apps is on in the draft.'
    : state.ask === 'written_cleared'
      ? 'Hide from apps is off in the draft. The last write still hides the feed.'
      : askDone ? 'Hide from apps is on in the last write.' : 'Hide from apps is not on in the draft or last write.';
  const removal = state.removal;
  let removalText = 'Music Index still holds this feed.';
  if (removal.answer === 'leftover_copy') removalText = leftoverLine(state) || removalText;
  if (removal.answer === 'removed') removalText = 'Music Index does not hold this feed.';
  if (removal.answer === 'held_with_other_guid') removalText = 'Music Index holds this feed with a different GUID.';
  if (removal.answer === 'not_known_failed') removalText = `Studio could not read ${removal.address}.`;
  if (removal.answer === 'not_known_no_guid') removalText = 'This feed has no GUID. Studio did not send a request.';
  if (removal.answer === 'not_read') removalText = 'Studio has not checked Music Index.';
  const removed = state.removal_done;
  const deleted = state.delete === 'done';
  const deleteButton = state.removal_done ? 'Delete the File' : null;
  return [
    step(1, 'The feed asks to be removed', askText, askDone,
      state.ask === 'draft_only' || state.ask === 'written' ? 'Stop Retiring' : null),
    { ...step(2, 'Music Index removes the entry', `${removalText} Studio cannot check Podcast Index.`, removed, 'Check Again'), note: retireCheckedLine(checkedAt) },
    step(3, 'Delete the file', removed
      ? 'Music Index removed the entry. You can delete the file now.'
      : 'Wait until Music Index removes the entry.', deleted, deleted ? null : deleteButton),
  ];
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
