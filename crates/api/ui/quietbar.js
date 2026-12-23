// The trial "Quieter editor bar" of Settings (ADR 0305 item 37). This module
// has no Preact (ADR 0042). When the trial ends, delete it with its switch or
// with the bar that it replaces.

export const QUIET_BAR_KEY = 'studio-quiet-bar';
export const QUIET_BAR_LABEL = 'Quieter editor bar';
export const QUIET_BAR_HINT = 'Undo, Redo and the draft status show only when there is a change. Versions is in the menu ⋯ of the page. This setting is for this device only.';

export const quietBarOn = (storage = localStorage) => storage.getItem(QUIET_BAR_KEY) === 'on';

export function storeQuietBar(on, storage = localStorage) {
  if (on) storage.setItem(QUIET_BAR_KEY, 'on');
  else storage.removeItem(QUIET_BAR_KEY);
}

// The controls that the bar of a feed shows. `status` is the answer of
// `toolbarStatus`, and `changeSetOpen` says that the status counts the
// changes of an open change set.
export function editorBarParts(quiet, draft, status, changeSetOpen = false) {
  if (!quiet) return { undo: true, status: true, versions: true };
  const busy = draft.status === 'waiting' || draft.status === 'saving';
  // A change that saves at once, such as the kind of a release, leaves the
  // draft with no change. A phone reaches its Undo step only in the bar.
  const show = draft.changed === true || draft.canUndo === true || draft.canRedo === true || busy || changeSetOpen || status.error === true;
  return { undo: show, status: show, versions: false };
}
