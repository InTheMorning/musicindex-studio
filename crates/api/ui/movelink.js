// The texts of a refused write and of the self link notice in Review
// (ADR 0126 items 6, 10 and 20, ADR 0042). This module has no Preact and no
// browser state. The Node tests in `ui-tests/movelink.test.mjs` examine it.
// The core owns each condition, each hop result, each stage and each repair
// (ADR 0065). This module only gives the text of what the core sends.

import { localTime } from './outsidecheck.js';
import { t } from './text.js';

// The text of each condition. The keys are the variants of `Condition` in
// `crates/core/src/move_link.rs`.
export const CONDITION_TEXT = {
  get loop() { return t('movelink-the-new-addresses-come-back'); },
  get read_fails() { return t('movelink-that-address-does-not-give'); },
  get index_guid() { return t('movelink-music-index-has-a-different'); },
  get guid_mismatch() { return t('movelink-the-feed-at-that-address'); },
  get conflicting_names() { return t('movelink-the-feed-names-two-different'); },
  get self_link_differs() { return t('movelink-that-address-is-not-the'); },
  get not_public() { return t('movelink-that-address-is-not-a'); },
};

// Where the first address came from, and what can occur. The keys are the
// variants of `LinkSource` (ADR 0126 item 28).
export const SOURCE_TEXT = {
  get tag() { return t('movelink-this-feed-says-that-it'); },
  get self_link() { return t('movelink-the-draft-changes-the-address'); },
  get move() { return t('movelink-you-selected-a-move-of'); },
};
export const DANGER_TEXT = {
  get tag() { return t('movelink-an-app-or-an-index'); },
  get self_link() { return t('movelink-an-app-or-an-index-that'); },
  get move() { return t('movelink-after-a-move-apps-and'); },
};
// What the user can do. The repair buttons give the first choice.
export const NEXT_TEXT = {
  get tag() { return t('movelink-to-continue-remove-the-tag'); },
  get self_link() { return t('movelink-to-continue-use-the-public'); },
  get move() { return t('movelink-to-continue-correct-the-public'); },
};

// The reason of each hop. The keys are the variants of `HopResult`.
export const HOP_TEXT = {
  get feed() { return t('movelink-gives-a-feed-that-names'); },
  get revisited() { return t('movelink-already-in-this-list-this'); },
  get too_many_hops() { return t('movelink-the-list-has-10-addresses'); },
  get not_a_feed() { return t('movelink-does-not-give-an-rss'); },
  get gone() { return t('movelink-gives-the-status-404-or'); },
  get server_error() { return t('movelink-gives-a-status-that-is'); },
  get unreachable() { return t('movelink-studio-could-not-connect'); },
  get too_large() { return t('movelink-the-file-is-too-large'); },
  get invalid_address() { return t('movelink-this-is-not-an-http'); },
  get not_public() { return t('movelink-this-is-not-a-public'); },
  get index_guid() { return t('movelink-music-index-has-a-different-feed'); },
  get guid_mismatch() { return t('movelink-has-a-different-podcast-guid'); },
  get names_differ() { return t('movelink-names-other-addresses-than-the'); },
  get conflicting_names() { return t('movelink-names-two-different-new-addresses'); },
  get differs_from_draft() { return t('movelink-the-self-link-differs-from'); },
};

// What the stage says about the state of the hosts (ADR 0126 items 17 and 18).
export const STAGE_TEXT = {
  get 1() { return t('movelink-nothing-changed-on-a-file'); },
  get 2() { return t('movelink-the-feed-stays-at-its'); },
};

// The state of a feed that the user uploads by hand.
export const UPLOADED_TEXT = 'Studio did not record a write. A file that you uploaded stays on the file host.';

// The label and the route of each repair (ADR 0126 item 20). The keys are
// the variants of `Repair`.
export const REPAIRS = {
  use_public_address: { get label() { return t('movelink-use-the-public-address'); }, route: 'use-public-address' },
  remove_tag: { get label() { return t('movelink-remove-the-tag'); }, route: 'remove-tag' },
};

export const REFUSAL_TITLE = 'Studio refuses this write.';
export const NOTICE_TITLE = 'The self link names a different address.';
export const NOTICE_WHY = 'The self link is where this feed says that it lives. The draft did not change it. An app that follows it can read the file at that address, not this feed.';
export const NOTICE_END = 'Studio can still write the feed. To correct the self link, use the public address.';
export const REPLACES_POINTER_NOTE = 'The pointer file at the new address becomes the feed.';

// The warning of a return to an earlier address (ADR 0128 items 7 and 8, ADR
// 0190 items 2 to 5). The text comes from the state of the route
// `GET /feeds/{id}/return-wait`. Stophammer owns the values of the wait, so
// the text gives no table of waits.
export const RETURN_TITLE = 'This is a return to an earlier address.';
export const RETURN_FOLLOWS = 'Music Index follows this return at once. Each return in one day makes the wait for the next return longer.';
export const RETURN_UNKNOWN = 'Music Index can wait before it follows a return, and the wait grows with each return. After the wait, send the podping again.';
export const RETURN_TOO_FAR = 'Send the podping again after that time.';

// The text of a wait until a Unix time (ADR 0190 item 2).
export function returnWaitsText(until) {
  return `Music Index waits until ${localTime(until)} before it follows this return. Studio sends the podping after that time.`;
}

// The warning for a feed move of the core and the state of the wait, or
// `null` when the move is not a return. With no state, or a state that this
// module does not know, the warning gives the text of ADR 0190 item 4. Only
// "follows at once" has the plain tone (ADR 0191 items 2 and 3).
export function returnWarning(move, wait) {
  if (!move || !move.replaces_pointer) return null;
  if (wait && wait.state === 'waits' && Number.isFinite(wait.until)) {
    const text = returnWaitsText(wait.until);
    return { title: RETURN_TITLE, text: wait.too_far ? `${text} ${RETURN_TOO_FAR}` : text, tone: 'warning' };
  }
  if (wait && wait.state === 'follows') return { title: RETURN_TITLE, text: RETURN_FOLLOWS, tone: 'plain' };
  return { title: RETURN_TITLE, text: RETURN_UNKNOWN, tone: 'warning' };
}

const UNKNOWN_CONDITION = 'A link of the draft is not correct.';
const UNKNOWN_HOP = 'Studio cannot use this address.';

// The repair buttons for a list of repair names from the core. A name that
// this module does not know gives no button.
export function repairButtons(repairs) {
  return (repairs || []).filter((id) => Object.hasOwn(REPAIRS, id)).map((id) => ({ id, label: REPAIRS[id].label }));
}

// The path of the route of a repair, under `/feeds/{id}/draft/`.
export function repairRoute(id) {
  return REPAIRS[id].route;
}

// The text of a refusal of the core: the result of the check, or the
// `details` of the error `bad_move_link`. `null` when `refusal` is empty.
// `uploaded` is true when the user uploads the files, so a file can be public.
export function refusalView(refusal, uploaded = false) {
  if (!refusal) return null;
  return {
    title: REFUSAL_TITLE,
    source: Object.hasOwn(SOURCE_TEXT, refusal.source) ? SOURCE_TEXT[refusal.source] : '',
    text: Object.hasOwn(CONDITION_TEXT, refusal.condition) ? CONDITION_TEXT[refusal.condition] : UNKNOWN_CONDITION,
    danger: Object.hasOwn(DANGER_TEXT, refusal.source) ? DANGER_TEXT[refusal.source] : '',
    next: Object.hasOwn(NEXT_TEXT, refusal.source) ? NEXT_TEXT[refusal.source] : '',
    indexLimit: refusal.condition === 'index_guid' ? t('movelink-if-that-entry-is-out') : '',
    state: uploaded ? UPLOADED_TEXT : Object.hasOwn(STAGE_TEXT, refusal.stage) ? STAGE_TEXT[refusal.stage] : '',
    hops: (refusal.hops || []).map((hop) => ({
      url: hop.url,
      finalUrl: hop.final_url || null,
      why: Object.hasOwn(HOP_TEXT, hop.result) ? HOP_TEXT[hop.result] : UNKNOWN_HOP,
    })),
    repairs: repairButtons(refusal.repairs),
  };
}

// The refusal in the error of a write, or `null` for any other error.
export function refusalOfError(error) {
  return error && error.code === 'bad_move_link' && error.details ? error.details : null;
}

// The text of each notice of the check (ADR 0126 item 6). A notice that
// this module does not know gives no text.
export function noticeViews(report) {
  if (!report) return [];
  return (report.notices || [])
    .filter((notice) => notice.notice === 'self_link_differs')
    .map((notice) => ({
      title: NOTICE_TITLE,
      selfUrl: notice.self_url,
      draftUrl: notice.draft_url,
      why: NOTICE_WHY,
      end: NOTICE_END,
      repairs: repairButtons((report.repairs || []).filter((id) => id === 'use_public_address')),
    }));
}

// True when the check of the core gives a refusal. The write button waits.
export function blocksWrite(report) {
  return !!(report && report.refusal);
}
