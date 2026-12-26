// The announcement models (ADR 0303 items 19, 20, 25 and 34, ADR 0042). This
// module has no Preact and no browser state. The Node tests in
// `ui-tests/announce.test.mjs` examine it.

import { localTime } from './outsidecheck.js';
import { t } from './text.js';

// The hint below the announcement choice of Review. `wait` is the answer of
// `GET /feeds/{id}/return-wait`, or `null`. With a wait of Music Index, the
// write sends the podping 30 seconds after the wait (ADR 0190 items 6 and 7).
// A write to a folder announces each feed only after Check the Addresses
// finds it (ADR 0348 item 7).
export function announceHint(enabled, wait, folder = false) {
  if (!enabled) return t('announce-no-index-learns-about-this');
  if (folder) return t('announce-studio-sends-it-when-check');
  if (wait && wait.state === 'waits' && Number.isFinite(wait.until) && !wait.too_far) {
    return t('announce-studio-sends-it-at', { time: localTime(wait.until + 30) });
  }
  return t('announce-studio-sends-it-30-seconds');
}

// The label of the check box in the footer of the review sheet (ADR 0303
// item 19).
export const announceFooterLabel = () => t('announce-send-a-podping');

// The cause of no podping, or null. The footer of the review sheet shows it
// in the position of the check box (ADR 0303 item 19). `diff` is the diff of
// the API. On a `manual` file host, the write announces the address that the
// person pastes (ADR 0293 item 27).
export function announceSkipLine(diff, manual = false) {
  const skip = diff ? diff.announce_skip : null;
  if (skip === 'no_address' && manual) return t('announce-studio-announces-the-address-that');
  if (skip === 'no_address') return t('announce-no-podping-this-feed-has');
  if (skip === 'feed_deleted') return t('announce-no-podping-this-write-deletes');
  if (skip === 'feed_hidden') return t('announce-no-podping-this-feed-is');
  if (skip === 'feed_unchanged') return t('announce-no-podping-this-write-does');
  return null;
}

// The text of one announcement. `timeText` turns seconds after the Unix
// epoch into a local time text.
function entryText(entry, timeText) {
  switch (entry.state) {
    case 'waiting':
    case 'sending':
      if (!entry.attempts) return t('announce-waiting-studio-sends-it-at', { time: timeText(entry.next_at) });
      return t('announce-waiting-studio-tries-again-at', { time: timeText(entry.next_at), error: String(entry.last_error) });
    case 'sent':
      return t('announce-sent-at', { time: timeText(entry.finished_at) });
    case 'failed':
      return t('announce-failed-at', { time: timeText(entry.finished_at), error: String(entry.last_error) });
    default:
      return '';
  }
}

// The text of the last announcement of a feed. `entries` is the list of
// `GET /feeds/{id}/announcements`, the newest first. A write can have two
// addresses. Then the text has one line for each address of the last write,
// the newest first, and each line starts with its address.
export function announceStatus(entries, timeText) {
  if (!Array.isArray(entries) || entries.length === 0) return t('announce-no-announcement-yet');
  // The entries of one write have the same creation time.
  const newest = entries[0];
  const same = entries.filter((entry) => entry.created_at === newest.created_at);
  if (same.length === 1) return entryText(newest, timeText);
  return same.map((entry) => `${entry.url}: ${entryText(entry, timeText)}`).join('\n');
}

// True when the newest announcement is not final. The feed page then loads
// the list again.
export function isWaiting(entries) {
  if (!Array.isArray(entries) || entries.length === 0) return false;
  return entries[0].state === 'waiting' || entries[0].state === 'sending';
}
