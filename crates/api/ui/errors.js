// The step of each error code and the rule for "Try Again" (ADR 0222
// items 1 and 2). The module has no Preact, so that the Node tests can
// import it.

export const ERROR_STEPS = Object.freeze({
  keyring_not_saved: { step: 'Studio made the vault. It asks for the passphrase at each start.', needsUser: true },
  feed_address_not_public: { step: 'Studio can read only a public address. Type the public address of the feed.', needsUser: true },
  index_answer_too_large: { step: 'Music Index gave an answer that is too large for Studio. Try again later.', needsUser: false },
  host_permission_denied: { step: 'The file host refused to let Studio change this folder. Give the login write permission on the folder, or select a different folder.', needsUser: true },
  write_not_verified: { step: 'Studio wrote the files, but the file host does not show them as Studio wrote them. Try again. If this occurs again, examine the files on the file host.', needsUser: false },
  download_no_space: { step: 'There is not enough free disk space for this download. Make space free, or change "Free space to keep, in MB" in Settings.', needsUser: true },
  service_error: { step: 'The other server gave an error. Try again later.', needsUser: false },
  offline: { step: 'Make sure that Studio is still running, then try again.', needsUser: false },
  network: { step: 'Check the internet connection, then try again.', needsUser: false },
  not_reachable: { step: 'Check the internet connection, then try again.', needsUser: false },
  public_address_status: { step: 'Upload the file to that address, or correct the public address of the file host.', needsUser: true },
  host_unavailable: { step: 'The file host did not answer. Check the connection, then try again.', needsUser: false },
  host_unauthorized: { step: 'The file host refused the login. Check the login of the file host in File hosts.', needsUser: true },
  host_key_missing: { step: 'Open File hosts, then select Enter the Key on this file host.', needsUser: true },
  vault_locked: { step: 'Unlock the vault, then try again.', needsUser: true },
  signature_required: { step: 'Connect your Nostr signer, then try again.', needsUser: true },
  draft_not_saved: { step: 'Studio could not save the edits of the page. Close this sheet, save the edits, then try again.', needsUser: true },
  stale_revision: { step: 'The page changed in a different place. Open the page again, then do the change again.', needsUser: true },
  folder_copy_not_uploaded: { step: 'Select Keep My Copy or Use the Hosted File.', needsUser: true },
  feed_file_missing: { step: 'The file host has no file at the path of this feed. Put the file back, then select Try Again.', needsUser: true },
  folder_not_read: { step: 'Read the feed again with Read Again on the page, then do the change again.', needsUser: true },
  diff_not_approved: { step: 'The draft changed after Review. Review the feed again.', needsUser: true },
  conflict: { step: 'The page changed in a different place. Open the page again, then do the change again.', needsUser: true },
  host_path_has_other_file: { step: 'In File hosts, select Show All Files… in the menu of the file host. Delete the file at the path of this feed, then try again.', needsUser: true },
  host_path_of_feed: { step: 'Give the file a different name, then try again.', needsUser: true },
  read_only: { step: 'Studio cannot change this feed. It is read-only.', needsUser: true },
  in_change_set: { step: 'Write or discard the changes first.', needsUser: true },
  no_public_address: { step: 'Give this file host a public address in File hosts.', needsUser: true },
  address_not_public: { step: 'Give this file host a public address in File hosts.', needsUser: true },
  too_large: { step: 'The file is too large. Use a smaller file.', needsUser: true },
  download_limit: { step: 'The file is too large. Use a smaller file, or change "Largest download, in MB" in Settings.', needsUser: true },
  public_read_failed: { step: 'Studio could not read the feed at its public address. Try again later.', needsUser: false },
  move_read_failed: { step: 'Studio could not read the feed at its new address. Try again later.', needsUser: false },
  index_unreachable: { step: 'Studio cannot read Music Index now. Try again.', needsUser: false },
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
  return ERROR_STEPS[error?.code]?.step || 'Try again. If the error stays, restart Studio.';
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
  : 'Studio could not open the draft.');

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
  if (error?.code === 'conflict') text = 'The hosted file changed after the draft started. Studio did not write this feed.';
  else if (namesPlace) text = error.message ? `${error.message}. ${step}` : step;
  else if (signText) text = signText;
  // This step says that Studio wrote the files, so the first sentence is not true for it.
  else if (error?.code === 'write_not_verified') text = step;
  // A failed check after the write also comes here, and the files are then on the file host.
  else text = `Studio did not finish the write of this feed. ${step}`;
  const shown = raw === step || (namesPlace && raw === error.message);
  return { text, details: raw && !shown ? raw : null, ...(error?.code === 'conflict' ? { conflict: error.details || {} } : {}) };
}
