// The texts of the confirmation sheets (task 057, musicindex ADR 0085
// R-CONFIRM-1). Each entry gives the title, the text, the action and the
// role of the action button. `askConfirm` of app.js shows the sheet.
import { t } from './text.js';

const destructive = (title, text, action) => ({ title, text, action, role: 'destructive' });

export const CONFIRMS = {
  replaceVault: (hasAppGrants) => destructive(
    t('confirms-make-a-new-vault'),
    t('confirms-your-releases-feeds-and-drafts', { grants: hasAppGrants ? 'yes' : 'no' }),
    t('confirms-make-a-new-vault-2')),
  restoreHostedCopy: (name) => destructive(
    t('confirms-restore-the-hosted-copy-of', { name }),
    t('confirms-studio-downloads-the-copy-on'),
    t('confirms-restore-the-hosted-copy')),
  forgetFile: (name) => destructive(
    t('confirms-forget-the-file', { name }),
    t('confirms-studio-knows-no-copy-of'),
    t('confirms-forget-the-file-2')),
  deleteHostFiles: (paths) => ({
    ...destructive(t('confirms-delete-these-files'), t('confirms-studio-deletes-these-files-from'), t('confirms-delete-the-files')),
    files: [...paths],
  }),
  replaceHostFile: (name, plan) => ({
    ...destructive(t('confirms-replace-host-file', { name }),
      t('confirms-replace-host-no-undo'), t('confirms-replace-the-file')),
    feeds: plan.feeds.map((feed) => feed.writable ? feed.title
      : t('confirms-replace-host-read-only', { title: feed.title })),
    usersLabel: plan.feeds.length ? t('confirms-replace-host-users', { count: plan.feeds.length }) : null,
    notes: plan.feeds.length ? [
      t('confirms-replace-host-same-address'), t('confirms-replace-host-apps'),
    ] : [],
    facts: [[t('confirms-replace-host-old'), plan.old], [t('confirms-replace-host-new'), plan.new]]
      .map(([heading, facts]) => ({
        heading,
        values: [
          [t('app-size'), t('app-file-size-bytes', { size: facts.size })],
          facts.media_type && [t('app-type'), facts.media_type],
          facts.duration && [t('app-duration'), facts.duration],
        ].filter(Boolean),
      })),
  }),
  deleteOldFilesNow: (count, host) => destructive(
    t('confirms-delete-the-old-files-before', { count }),
    t('confirms-an-app-that-still-uses', { host: String(host) }),
    t('confirms-review-the-deletion')),
  removeFeed: (name, cannotUndo = false) => destructive(
    t('confirms-remove-from-your-collection', { name }),
    t('confirms-the-feed-file-on-its', { final: cannotUndo ? 'yes' : 'no' }),
    t('confirms-remove-from-collection')),
  // `kind` is a code of `typeCode` of writeresult.js.
  discardFeed: (name, kind = 'feed') => destructive(
    t('confirms-discard', { name }),
    t('confirms-studio-has-not-written-this', { kind }),
    t('confirms-discard-the', { kind })),
  removeApp: (name) => destructive(
    t('confirms-remove-the-app', { name }),
    t('confirms-the-grants-of-the-app'),
    t('confirms-remove-the-app-2')),
  removeFileHost: (name) => destructive(
    t('confirms-remove-the-file-host', { name }),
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
  removeTrackCredits: (kind = 'track') => destructive(
    t('confirms-remove-the-credits-of-this', { kind }),
    t('confirms-the-track-then-uses-the', { kind }),
    t('confirms-remove-the-credits')),
  removeTrackFundings: (kind = 'track') => destructive(
    t('confirms-remove-the-support-links-of', { kind }),
    t('confirms-the-track-then-uses-the-support', { kind }),
    t('confirms-remove-the-support-links')),
  removeFeedGrant: (name) => destructive(
    t('confirms-remove-the-grant-of', { name }),
    t('confirms-this-app-can-no-longer'),
    t('confirms-remove')),
  removeLiveShow: (title, live) => destructive(
    t('confirms-remove-2', { title: title || t('confirms-untitled-show') }),
    t('confirms-studio-removes-the-show-from', { live: live && live.status === 'live' ? 'yes' : 'no' }),
    t('confirms-remove-the-show')),
  // `size` is the text of the file size, or null when the row has no size.
  downloadFirst: (size) => ({
    title: t('confirms-download-this-file-first'),
    text: size ? t('confirms-studio-downloads-the-file-size', { size }) : t('confirms-studio-downloads-the-file-first'),
    action: t('confirms-download-the-file'),
    role: 'primary',
  }),
  deletePerson: (name) => destructive(
    t('confirms-delete-from-people', { name }),
    t('confirms-studio-deletes-this-person-and'),
    t('confirms-delete-the-person')),
  linkOtherPage: (personName, title, type) => ({
    title: t('confirms-link-to-a-page-with'),
    text: t('confirms-the-person-is-the-page', { person: personName, page: type ? `${title} · ${type}` : String(title) }),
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
  removeRecipients: (noun, { total = 0, songs = 0 } = {}, source = 'release') => destructive(
    t('confirms-remove-the-recipients-of-this', { kind: noun }),
    [
      t('confirms-then-uses-the-recipients-of', { kind: noun, source }),
      total > 0 && (songs === total
        ? t('confirms-remove-song-payments', { count: total })
        : t('confirms-remove-time-splits', { count: total })),
    ].filter(Boolean).join(' '),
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
    text: t('confirms-a-newer-studio-wrote-feeds', {
      count: Array.isArray(names) ? names.length : 0,
      names: Array.isArray(names) ? names.join(', ') : names,
    }),
    action: t('confirms-write-anyway'),
    role: 'primary',
  }),
};

// True when Studio knows a copy of a library file on a file host, or the
// address that the file came from. The core then keeps the entry of the file
// when the user forgets it, so no confirmation is necessary (ADR 0287 item
// 95). A row with no file answers false, and the user gets the question.
export const fileHasSource = (file) => Boolean(file && (file.copies.length > 0 || file.source_url));

export function timeSplitCounts(blocks) {
  const splits = blocks.flatMap((block) => block.time_splits ?? []);
  const nested = splits.reduce((count, split) => count + (split.nested_time_splits || 0), 0);
  return { total: splits.length + nested, songs: splits.filter((split) => split.remote_items?.length > 0).length };
}

export function paymentBlockTimeSplitHint(block) {
  const { total, songs } = timeSplitCounts([block]);
  if (total === 0) return null;
  return songs === total
    ? t('values-song-payments', { count: total })
    : t('values-value-time-splits', { count: total });
}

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
