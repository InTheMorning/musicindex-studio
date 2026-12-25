// The texts of the confirmation sheets (task 057, musicindex ADR 0085
// R-CONFIRM-1). Each entry gives the title, the text, the action and the
// role of the action button. `askConfirm` of app.js shows the sheet.
import { t } from './text.js';

const destructive = (title, text, action) => ({ title, text, action, role: 'destructive' });

export const CONFIRMS = {
  replaceVault: (hasAppGrants) => destructive(
    t('confirms-make-a-new-vault'),
    `Your releases, feeds and drafts stay. The keys of your file hosts are lost. Each file host asks for its key again. Studio keeps the old vault file, in case you find the passphrase.${hasAppGrants ? ' Each connected app must connect again.' : ''}`,
    t('confirms-make-a-new-vault-2')),
  restoreHostedCopy: (name) => destructive(
    `Restore the hosted copy of “${name}”?`,
    t('confirms-studio-downloads-the-copy-on'),
    t('confirms-restore-the-hosted-copy')),
  forgetFile: (name) => destructive(
    `Forget the file “${name}”?`,
    t('confirms-studio-knows-no-copy-of'),
    t('confirms-forget-the-file-2')),
  deleteHostFiles: (paths) => ({
    ...destructive(t('confirms-delete-these-files'), t('confirms-studio-deletes-these-files-from'), t('confirms-delete-the-files')),
    files: [...paths],
  }),
  deleteOldFilesNow: (count, host) => destructive(
    `Delete ${count === 1 ? 'the old file' : `the ${count} old files`} before the move is ready?`,
    `An app that still uses an old address gets an error. You review each deletion, and ${host} keeps the files until you write.`,
    t('confirms-review-the-deletion')),
  removeFeed: (name, cannotUndo = false) => destructive(
    `Remove “${name}” from your collection?`,
    `The feed file on its file host does not change. You can add the feed again later.${cannotUndo ? ' This cannot be undone.' : ''}`,
    t('confirms-remove-from-collection')),
  discardFeed: (name, type = 'Feed') => destructive(
    `Discard “${name}”?`,
    `Studio has not written this ${type.toLowerCase()}. Nothing on the file host changes.`,
    `Discard the ${type.charAt(0).toUpperCase()}${type.slice(1)}`),
  removeApp: (name) => destructive(
    `Remove the app “${name}”?`,
    t('confirms-the-grants-of-the-app'),
    t('confirms-remove-the-app-2')),
  removeFileHost: (name) => destructive(
    `Remove the file host “${name}”?`,
    t('confirms-studio-forgets-this-file-host'),
    t('confirms-remove-the-file-host-2')),
  discardChanges: () => destructive(
    t('confirms-discard-these-changes'),
    t('confirms-each-feed-that-you-did'),
    t('confirms-discard-the-changes')),
  discardDraft: () => destructive(
    t('confirms-discard-the-draft'),
    t('confirms-studio-discards-any-change-that'),
    t('confirms-discard-the-draft-2')),
  editAudioValues: () => destructive(
    t('confirms-edit-these-values-by-hand'),
    t('confirms-studio-reads-these-values-from'),
    t('confirms-edit-values')),
  replaceDraft: () => destructive(
    t('confirms-replace-the-draft-with-this'),
    t('confirms-studio-deletes-each-change-in'),
    t('confirms-replace-the-draft')),
  removeTrackCredits: () => destructive(
    t('confirms-remove-the-credits-of-this'),
    t('confirms-the-track-then-uses-the'),
    t('confirms-remove-the-credits')),
  removeTrackFundings: () => destructive(
    t('confirms-remove-the-support-links-of'),
    t('confirms-the-track-then-uses-the-support'),
    t('confirms-remove-the-support-links')),
  removeFeedGrant: (name) => destructive(
    `Remove the grant of “${name}”?`,
    t('confirms-this-app-can-no-longer'),
    t('confirms-remove')),
  removeLiveShow: (title, live) => destructive(
    `Remove “${title || 'Untitled show'}”?`,
    `Studio removes the show from the draft. The feed changes at the next write.${live && live.status === 'live' ? ' Apps lose the stream of this show at that write.' : ''}`,
    t('confirms-remove-the-show')),
  // `size` is the text of the file size, or null when the row has no size.
  downloadFirst: (size) => ({
    title: t('confirms-download-this-file-first'),
    text: `Studio downloads the file${size ? ` (${size})` : ''} first. The copy goes into the draft now, and the write waits for the download.`,
    action: t('confirms-download-the-file'),
    role: 'primary',
  }),
  deletePerson: (name) => destructive(
    `Delete ${name} from People?`,
    t('confirms-studio-deletes-this-person-and'),
    t('confirms-delete-the-person')),
  linkOtherPage: (personName, title, type) => ({
    title: t('confirms-link-to-a-page-with'),
    text: `The person is "${personName}". The page is "${type ? `${title} · ${type}` : title}". Studio links the page and puts its title in the field Name.`,
    action: t('confirms-link-anyway'),
    role: 'primary',
  }),
  // The leave sheet of the page of a person (ADR 0116 item 8). `cancel` names
  // the button that keeps the page open.
  leavePerson: (text) => ({
    title: t('confirms-leave-without-saving'),
    text,
    action: t('confirms-discard-changes'),
    role: 'destructive',
    cancel: t('confirms-keep-editing'),
  }),
  removeRecipients: (noun) => destructive(
    `Remove the recipients of this ${noun}?`,
    `The ${noun} then uses the recipients of the release.`,
    t('confirms-remove-the-recipients')),
  takeNewFile: () => destructive(
    t('confirms-take-the-new-file-and'),
    t('confirms-studio-discards-each-change-that'),
    t('confirms-take-the-new-file')),
  olderStudioWrite: () => ({
    title: t('confirms-write-with-an-older-studio'),
    text: t('confirms-a-newer-studio-wrote-this'),
    action: t('confirms-write-anyway'),
    role: 'primary',
  }),
  olderStudioChangeSet: (names) => ({
    title: t('confirms-write-with-an-older-studio'),
    text: `A newer Studio wrote ${Array.isArray(names) && names.length === 1 ? 'this feed' : 'these feeds'}: ${Array.isArray(names) ? names.join(', ') : names}. A write from here can use older rules.`,
    action: t('confirms-write-anyway'),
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
  const cancel = { label: entry.cancel || t('confirms-cancel'), role: 'cancel', kind: 'cancel', focus: true };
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
