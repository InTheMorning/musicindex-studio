// The texts of the confirmation sheets (task 057, musicindex ADR 0085
// R-CONFIRM-1). Each entry gives the title, the text, the action and the
// role of the action button. `askConfirm` of app.js shows the sheet.
const destructive = (title, text, action) => ({ title, text, action, role: 'destructive' });

export const CONFIRMS = {
  replaceVault: (hasAppGrants) => destructive(
    'Make a new vault?',
    `Your releases, feeds and drafts stay. The keys of your file hosts are lost. Each file host asks for its key again. Studio keeps the old vault file, in case you find the passphrase.${hasAppGrants ? ' Each connected app must connect again.' : ''}`,
    'Make a New Vault'),
  restoreHostedCopy: (name) => destructive(
    `Restore the hosted copy of “${name}”?`,
    'Studio downloads the copy on the file host and writes it over the changed file in your folder. The changes in the local file are lost.',
    'Restore the Hosted Copy'),
  forgetFile: (name) => destructive(
    `Forget the file “${name}”?`,
    'Studio knows no copy of this file on a file host and no address for it. Studio removes the entry from its library and cannot put it back.',
    'Forget the File'),
  deleteHostFiles: (paths) => ({
    ...destructive('Delete these files?', 'Studio deletes these files from the file host. This cannot be undone.', 'Delete the Files'),
    files: [...paths],
  }),
  deleteOldFilesNow: (count, host) => destructive(
    `Delete ${count === 1 ? 'the old file' : `the ${count} old files`} before the move is ready?`,
    `An app that still uses an old address gets an error. You review each deletion, and ${host} keeps the files until you write.`,
    'Review the Deletion'),
  removeFeed: (name, cannotUndo = false) => destructive(
    `Remove “${name}” from your collection?`,
    `The feed file on its file host does not change. You can add the feed again later.${cannotUndo ? ' This cannot be undone.' : ''}`,
    'Remove from Collection'),
  discardFeed: (name, type = 'Feed') => destructive(
    `Discard “${name}”?`,
    `Studio has not written this ${type.toLowerCase()}. Nothing on the file host changes.`,
    `Discard the ${type.charAt(0).toUpperCase()}${type.slice(1)}`),
  removeApp: (name) => destructive(
    `Remove the app “${name}”?`,
    'The grants of the app end at once. The app can no longer change your live shows.',
    'Remove the App'),
  removeFileHost: (name) => destructive(
    `Remove the file host “${name}”?`,
    'Studio forgets this file host. The files on it do not change.',
    'Remove the File Host'),
  discardChanges: () => destructive(
    'Discard these changes?',
    'Each feed that you did not write gets back its draft from before the change. A feed that you wrote does not change.',
    'Discard the Changes'),
  discardDraft: () => destructive(
    'Discard the draft?',
    'Studio discards any change that you did not write. The feed file on its file host does not change.',
    'Discard the Draft'),
  editAudioValues: () => destructive(
    'Edit these values by hand?',
    'Studio reads these values from the audio file. A wrong value stays in your feed, and apps can show the wrong length or fail to play the file. To change them safely, select a new audio file.',
    'Edit Values'),
  replaceDraft: () => destructive(
    'Replace the draft with this version?',
    'Studio deletes each change in the draft. Then it starts a new draft from this earlier version.',
    'Replace the Draft'),
  removeTrackCredits: () => destructive(
    'Remove the credits of this track?',
    'The track then uses the credits of the release.',
    'Remove the Credits'),
  removeTrackFundings: () => destructive(
    'Remove the support links of this track?',
    'The track then uses the support links of the release.',
    'Remove the Support Links'),
  removeFeedGrant: (name) => destructive(
    `Remove the grant of “${name}”?`,
    'This app can no longer change the live shows of this feed.',
    'Remove'),
  removeLiveShow: (title, live) => destructive(
    `Remove “${title || 'Untitled show'}”?`,
    `Studio removes the show from the draft. The feed changes at the next write.${live && live.status === 'live' ? ' Apps lose the stream of this show at that write.' : ''}`,
    'Remove the Show'),
  // `size` is the text of the file size, or null when the row has no size.
  downloadFirst: (size) => ({
    title: 'Download this file first?',
    text: `Studio downloads the file${size ? ` (${size})` : ''} first. The copy goes into the draft now, and the write waits for the download.`,
    action: 'Download the File',
    role: 'primary',
  }),
  deletePerson: (name) => destructive(
    `Delete ${name} from People?`,
    'Studio deletes this person and its links. Studio changes no feed.',
    'Delete the Person'),
  linkOtherPage: (personName, title, type) => ({
    title: 'Link to a page with another name?',
    text: `The person is "${personName}". The page is "${type ? `${title} · ${type}` : title}". Studio links the page and puts its title in the field Name.`,
    action: 'Link Anyway',
    role: 'primary',
  }),
  // The leave sheet of the page of a person (ADR 0116 item 8). `cancel` names
  // the button that keeps the page open.
  leavePerson: (text) => ({
    title: 'Leave without saving?',
    text,
    action: 'Discard Changes',
    role: 'destructive',
    cancel: 'Keep Editing',
  }),
  removeRecipients: (noun) => destructive(
    `Remove the recipients of this ${noun}?`,
    `The ${noun} then uses the recipients of the release.`,
    'Remove the Recipients'),
  takeNewFile: () => destructive(
    'Take the new file and discard your edits?',
    'Studio discards each change that you did not write, then reads the hosted file again.',
    'Take the New File'),
  olderStudioWrite: () => ({
    title: 'Write with an older Studio?',
    text: 'A newer Studio wrote this feed. A write from here can use older rules.',
    action: 'Write Anyway',
    role: 'primary',
  }),
  olderStudioChangeSet: (names) => ({
    title: 'Write with an older Studio?',
    text: `A newer Studio wrote ${Array.isArray(names) && names.length === 1 ? 'this feed' : 'these feeds'}: ${Array.isArray(names) ? names.join(', ') : names}. A write from here can use older rules.`,
    action: 'Write Anyway',
    role: 'primary',
  }),
};

// True when Studio knows a copy of a library file on a file host, or the
// address that the file came from. The core then keeps the entry of the file
// when the user forgets it, so no confirmation is necessary (ADR 0287 item
// 95). A row with no file answers false, and the user gets the question.
export const fileHasSource = (file) => Boolean(file && (file.copies.length > 0 || file.source_url));

// The buttons of a confirmation sheet, left to right (ADR 0193 items 5 and
// 6). A destructive action is first. The cancel button gets the first focus.
export function confirmButtons(entry) {
  const cancel = { label: entry.cancel || 'Cancel', role: 'cancel', kind: 'cancel', focus: true };
  const action = { label: entry.action, role: entry.role, kind: 'action', focus: false };
  return entry.role === 'destructive' ? [action, cancel] : [cancel, action];
}

export function cancelOnEnter(entry, key, buttonFocused) {
  return entry.role === 'destructive' && key === 'Enter' && !buttonFocused;
}

// A sheet refuses Escape in its `cancel` event, for example while its work
// runs. The browser gives that event only one time after each user action, so
// a second Escape closes the sheet. This function asks the sheet at each
// Escape key, and stops the key when the sheet refuses.
export function askSheetOnEscape(event, cancelEvent = () => new Event('cancel', { cancelable: true })) {
  if (event.key !== 'Escape' || event.defaultPrevented) return;
  const sheet = event.target.closest?.('dialog:modal') || [...document.querySelectorAll('dialog:modal')].at(-1);
  if (sheet && !sheet.dispatchEvent(cancelEvent())) event.preventDefault();
}
