// The step of each error code and the rule for "Try Again" (ADR 0222
// items 1 and 2). The module has no Preact, so that the Node tests can
// import it.

import { t } from './text.js';

export const ERROR_STEPS = Object.freeze({
  keyring_not_saved: { get step() { return t('errors-studio-made-the-vault-it'); }, needsUser: true },
  feed_address_not_public: { get step() { return t('errors-studio-can-read-only-a'); }, needsUser: true },
  index_answer_too_large: { get step() { return t('errors-music-index-gave-an-answer'); }, needsUser: false },
  host_permission_denied: { get step() { return t('errors-the-file-host-refused-to'); }, needsUser: true },
  write_not_verified: { get step() { return t('errors-studio-wrote-the-files-but'); }, needsUser: false },
  download_no_space: { get step() { return t('errors-there-is-not-enough-free'); }, needsUser: true },
  service_error: { get step() { return t('errors-the-other-server-gave-an'); }, needsUser: false },
  offline: { get step() { return t('errors-make-sure-that-studio-is'); }, needsUser: false },
  network: { get step() { return t('errors-check-the-internet-connection-then'); }, needsUser: false },
  not_reachable: { get step() { return t('errors-check-the-internet-connection-then'); }, needsUser: false },
  public_address_status: { get step() { return t('errors-upload-the-file-to-that'); }, needsUser: true },
  host_unavailable: { get step() { return t('errors-the-file-host-did-not'); }, needsUser: false },
  host_unauthorized: { get step() { return t('errors-the-file-host-refused-the'); }, needsUser: true },
  host_key_missing: { get step() { return t('errors-open-file-hosts-then-select'); }, needsUser: true },
  vault_locked: { get step() { return t('errors-unlock-the-vault-then-try'); }, needsUser: true },
  signature_required: { get step() { return t('errors-connect-your-nostr-signer-then'); }, needsUser: true },
  draft_not_saved: { get step() { return t('errors-studio-could-not-save-the'); }, needsUser: true },
  stale_revision: { get step() { return t('errors-the-page-changed-in-a'); }, needsUser: true },
  folder_copy_not_uploaded: { get step() { return t('errors-select-keep-my-copy-or'); }, needsUser: true },
  feed_file_missing: { get step() { return t('errors-the-file-host-has-no'); }, needsUser: true },
  folder_not_read: { get step() { return t('errors-read-the-feed-again-with'); }, needsUser: true },
  diff_not_approved: { get step() { return t('errors-the-draft-changed-after-review'); }, needsUser: true },
  conflict: { get step() { return t('errors-the-page-changed-in-a'); }, needsUser: true },
  host_path_has_other_file: { get step() { return t('errors-in-file-hosts-select-show'); }, needsUser: true },
  host_path_of_feed: { get step() { return t('errors-give-the-file-a-different'); }, needsUser: true },
  read_only: { get step() { return t('errors-studio-cannot-change-this-feed'); }, needsUser: true },
  in_change_set: { get step() { return t('errors-write-or-discard-the-changes'); }, needsUser: true },
  no_public_address: { get step() { return t('errors-give-this-file-host-a'); }, needsUser: true },
  address_not_public: { get step() { return t('errors-give-this-file-host-a'); }, needsUser: true },
  too_large: { get step() { return t('errors-the-file-is-too-large'); }, needsUser: true },
  download_limit: { get step() { return t('errors-the-file-is-too-large-use'); }, needsUser: true },
  public_read_failed: { get step() { return t('errors-studio-could-not-read-the'); }, needsUser: false },
  move_read_failed: { get step() { return t('errors-studio-could-not-read-the-feed'); }, needsUser: false },
  index_unreachable: { get step() { return t('errors-studio-cannot-read-music-index'); }, needsUser: false },
});

// A new try can fix a failure with no answer or with an error of the server.
export function canTryAgain(error) {
  return error?.status === 0 || error?.status >= 500;
}

// ADR 0245 item 8: the message of `bad_address` names each place in words,
// so it is the step of the user. The message of `role_taken` names the page
// that has the role and the place to change it (ADR 0257 item 10). The
// message of `no_index_match` names the address that Music Index does not
// have (ADR 0268 item 16). The message of `query_field` tells what is
// incorrect in the search text (ADR 0374 item 41). The message of
// `music_index_release` names the release that the page cannot list (ADR 0383
// item 151).
const MESSAGE_IS_STEP = new Set(['bad_address', 'role_taken', 'no_index_match', 'not_in_index', 'folder_move_failed', 'query_field', 'person_feed_sheet_changed', 'person_feed_not_written', 'person_feed_in_changes', 'music_index_release']);

export function errorStep(error) {
  if (MESSAGE_IS_STEP.has(error?.code) && error.message) return error.message;
  return ERROR_STEPS[error?.code]?.step || t('errors-try-again-if-the-error');
}

export function retryHelps(error) {
  return canTryAgain(error) && !ERROR_STEPS[error?.code]?.needsUser;
}

// The errors that stop the draft from opening (ADR 0287 item 5, ADR 0360
// item 11). Studio did not try to save, so no status says that a save failed.
export const OPEN_ERRORS = new Set(['folder_copy_not_uploaded', 'folder_not_read', 'host_path_has_other_file']);
export const cannotOpen = (draft) => draft?.status === 'load_failed' || OPEN_ERRORS.has(draft?.error?.code);
// A draft that did not load can hold edits, so no text says that it has none.
export const draftOpenFailureTitle = (draft, music = false) => (draft?.error?.code === 'feed_file_missing'
  ? `Studio could not open the ${music ? 'release' : 'feed'} file.`
  : t('errors-studio-could-not-open-the'));

// The codes whose step refers to the path or the address of the core message,
// so the text shows the message before the step (ADR 0360 items 11 and 16).
const NAMES_ITS_PLACE = new Set(['host_path_has_other_file', 'host_path_of_feed', 'public_address_status']);

// The text of a failed write of one feed, and the raw text for the closed
// fold "Details" (musicindex ADR 0085 R-MSG-1 item 4, ADR 0222). The text
// says what failed and gives one step. `signText` is the text of a sign
// error, or null. The raw text is the detail of the error, else its message,
// as in the error notice.
export function writeFailParts(error, signText) {
  const step = errorStep(error);
  const raw = error?.details?.detail || error?.message || null;
  const namesPlace = NAMES_ITS_PLACE.has(error?.code);
  let text;
  if (error?.code === 'conflict') text = t('errors-the-hosted-file-changed-after');
  else if (namesPlace) text = error.message ? `${error.message}. ${step}` : step;
  else if (signText) text = signText;
  // This step says that Studio wrote the files, so the first sentence is not true for it.
  else if (error?.code === 'write_not_verified') text = step;
  // A failed check after the write also comes here, and the files are then on the file host.
  else text = `Studio did not finish the write of this feed. ${step}`;
  const shown = raw === step || (namesPlace && raw === error.message);
  return { text, details: raw && !shown ? raw : null, ...(error?.code === 'conflict' ? { conflict: error.details || {} } : {}) };
}
