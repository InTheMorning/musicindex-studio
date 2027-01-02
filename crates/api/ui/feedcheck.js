// The model of the row "Feed check", the release list and the sheet "Feed
// Check" (ADR 0302).
// The core gives each finding (ADR 0065). This module has no feed rule. It
// only turns the answer of the API into labels and rows.

import { grantActive } from './live.js';
import { writablePages } from './movepages.js';
import { isRelease, itemFieldTarget, trackIndexOf } from './shell.js';
import { plainAddress } from './media.js';
import { filePickerField } from './fileaddress.js';
import { t } from './text.js';

// The text of a page with no finding (item 21).
export const checkNone = () => t('feedcheck-studio-found-no-problem');

// The text of a read-only feed (item 20). The feed has no file host, so no
// repair can reach a file.
export const checkReadOnly = () => t('feedcheck-this-feed-has-no-file-host');

// The text of a feed with a show grant (item 20, ADR 0303 item 51).
export const checkGrant = () => t('feedcheck-this-feed-has-a-feed-grant');

// The notice of an address that a read did not reach (item 16).
export const checkUnreadable = () => t('feedcheck-studio-could-not-read-this');

// The text of the page before the first answer.
export const checkReading = () => t('feedcheck-studio-is-reading-the-addresses');

const LEVELS = { get stop() { return t('feedcheck-stops-the-write'); }, get warning() { return t('feedcheck-warning'); }, get notice() { return t('feedcheck-notice'); }, get question() { return t('feedcheck-question'); } };

// The texts of the sheet of **Show What to Do** (ADR 0175 item 8).
export const COPY_SHEET_TEXT = {
  get title() { return t('feedcheck-a-copy-pays-other-people'); },
  get paragraphs() { return [
    t('feedcheck-music-index-has-a-copy'),
    t('feedcheck-only-the-operator-of-music'),
  ]; },
};

// The texts of the sheet of **Show the Ways** (ADR 0175 item 5).
export const WAYS_SHEET_TEXT = {
  get title() { return t('feedcheck-music-index-has-another-address'); },
  ways: [
    { get title() { return t('feedcheck-a-redirect-at-the-old'); } },
    { get title() { return t('feedcheck-a-request-to-the-operator'); }, get text() { return t('feedcheck-send-the-two-addresses-and'); } },
  ],
};

// The button of each repair, as the core names it. `move_not_confirmed` has
// no repair, so it has no button.
const REPAIRS = {
  get upload_the_file() { return t('feedcheck-upload-the-file'); },
  get choose_a_file() { return t('feedcheck-choose-a-file'); },
  get add_the_link() { return t('feedcheck-add-the-link'); },
  get use_the_public_address() { return t('feedcheck-use-the-public-address'); },
  get use_the_https_address() { return t('feedcheck-use-the-https-address'); },
  get add_https() { return t('feedcheck-add-https'); },
  get read_the_size() { return t('feedcheck-read-the-size'); },
  get select_a_language() { return t('feedcheck-select-a-language'); },
  get link_a_page() { return t('feedcheck-link-a-page'); },
  get make_it_the_artist_link() { return t('feedcheck-make-it-the-artist-link'); },
  get add_tracks() { return t('feedcheck-add-tracks'); },
  get add_a_cover() { return t('feedcheck-add-a-cover'); },
  get add_a_recipient() { return t('feedcheck-add-a-recipient'); },
  get use_lnurl_address() { return t('feedcheck-use-lnurl-address'); },
  get use_node_address() { return t('feedcheck-use-node-address'); },
  get put_back_guid() { return t('feedcheck-put-back'); },
  get keep_new_guid() { return t('feedcheck-keep-the-new-guid'); },
  get find_the_guid() { return t('feedcheck-find-the-guid'); },
  get remove_the_entry() { return t('feedcheck-remove-the-entry'); },
  get use_the_release_date() { return t('feedcheck-use-the-release-date'); },
  get correct_the_date() { return t('feedcheck-correct-the-date'); },
};

// What a button does. A repair calls the repair route. The two other
// buttons only open a field, and they need no request.
const ACTIONS = {
  upload_the_file: 'repair',
  choose_a_file: 'choose-file',
  add_the_link: 'repair',
  use_the_public_address: 'repair',
  use_the_https_address: 'repair',
  add_https: 'repair',
  read_the_size: 'repair',
  open_the_track: 'open-track',
  select_a_language: 'open-language',
  link_a_page: 'open-pages',
  make_it_the_artist_link: 'repair',
  add_tracks: 'open-tracks',
  add_a_cover: 'open-cover',
  add_a_recipient: 'open-recipient',
  use_lnurl_address: 'repair',
  use_node_address: 'repair',
  use_the_guid_of: 'repair',
  put_back_guid: 'repair',
  keep_new_guid: 'repair',
  find_the_guid: 'repair',
  remove_the_entry: 'repair',
  use_the_release_date: 'repair',
  correct_the_date: 'repair',
};

export const PAGE_FINDING_TEXT = {
  get no_artist_page() { return t('feedcheck-this-release-has-no-artist'); },
  get no_publisher_page() { return t('feedcheck-this-feed-has-no-artist'); },
};

// The line, the menu label and the write line of each refusal (ADR 0218 item 2).
const PAGE_REFUSAL_TEXT = {
  no_artist_page: { get line() { return t('feedcheck-music-index-lists-each-release'); }, get label() { return t('feedcheck-artist-page'); }, get write() { return t('feedcheck-link-an-artist-page-first'); } },
  no_publisher_page: { get line() { return t('feedcheck-music-index-lists-each-feed'); }, get label() { return t('feedcheck-page'); }, get write() { return t('feedcheck-link-a-page-first'); } },
};
export const NEW_PAGE_CHOICE = 'new';

// The refusal panel of Review (ADR 0218 items 1 to 6). `selected` is true
// after a selection in the menu. The last choice of the menu makes an artist
// page (ADR 0251 item 13).
export function pageRefusalView(reason, selected = false, noRoleTitle = null, candidateCount) {
  const title = PAGE_FINDING_TEXT[reason];
  if (!title) return null;
  const makePage = reason === 'no_publisher_page' && candidateCount === 0;
  return {
    title, ...PAGE_REFUSAL_TEXT[reason], placeholder: t('feedcheck-select-a-page'),
    button: makePage ? t('feedcheck-make-an-artist-page') : t('feedcheck-link-and-continue'), menu: !makePage, linkDisabled: !makePage && !selected,
    newChoice: t('feedcheck-new-artist-page'),
    noRole: noRoleTitle ? {
      line: t('feedcheck-the-link-has-no-role', { title: noRoleTitle }),
      button: REPAIRS.make_it_the_artist_link,
    } : null,
  };
}

// Show only the warning code of the core (ADR 0267 item 9).
export function indexWarningView(reason, title) {
  if (reason !== 'no_tracks_or_payment_split') return null;
  return {
    title: t('feedcheck-music-index-does-not-list', { titled: title ? 'yes' : 'no', title: title || '' }),
    text: t('feedcheck-add-a-track-or-a'),
  };
}

// The pages in the menu of the refusal panel (ADR 0257 item 19). A release
// gets the artist pages only. Each other feed keeps the pages in `others`.
export function refusalPageCandidates(feeds, medium, others) {
  if ((medium || '').toLowerCase() !== 'music') return others;
  return writablePages(feeds, 'artist');
}

// The Stop panel for a linked release (ADR 0251 items 10 and 11).
export function linkedRefusalView(row) {
  const text = {
    no_artist_page: {
      line: t('feedcheck-a-release-needs-an-artist'), label: t('feedcheck-artist-page'),
      title: t('feedcheck-has-no-other-artist-page', { title: row.title }),
    },
    no_publisher_page: {
      line: t('feedcheck-a-release-needs-a-page'), label: t('feedcheck-page'),
      title: t('feedcheck-has-no-other-page', { title: row.title }),
    },
  }[row.refusal];
  if (!text) return null;
  return {
    ...text, placeholder: t('feedcheck-select-a-page'), menu: true,
    newChoice: t('feedcheck-new-artist-page'),
    link: t('feedcheck-link-and-continue'), keep: t('feedcheck-keep-the-release'),
    write: t('feedcheck-link-a-page-to-first', { title: row.title }),
  };
}

// The GUID change panel model (ADR 0249 item 3).
export function guidChangeView(change, typed = '') {
  if (!change) return null;
  const title = change.title || '';
  const expected = title.trim() ? title : 'CHANGE';
  const copy = {
    feed: {
      title: t('feedcheck-this-write-changes-the-guid'),
      lines: [t('feedcheck-payments-from-other-feeds-stop', { guid: change.known }), t('feedcheck-apps-can-show-the-feed')],
      keep: t('feedcheck-keep-the-old-guid'),
    },
    replaced_file: {
      title: t('feedcheck-this-move-replaces-a-file'),
      lines: [t('feedcheck-the-address-served-the-guid', { known: change.known, new: change.new }), t('feedcheck-payments-that-name-stop', { guid: change.known })],
    },
    index_address: {
      title: t('feedcheck-music-index-has-a-different'),
      lines: [t('feedcheck-music-index-holds-at-this-address', { known: change.known, new: change.new }), t('feedcheck-payments-that-name-stop', { guid: change.known })],
    },
  }[change.kind || 'feed'];
  return {
    title: copy.title,
    ...(change.kind === 'feed' || !change.kind ? { guids: t('feedcheck-known-and-new-guid', { known: change.known, new: change.new }) } : {}),
    lines: copy.lines,
    ...(copy.keep ? { keep: copy.keep } : {}),
    prompt: t('feedcheck-type-to-change-the-guid', { word: expected }),
    confirmed: String(typed).trim() === expected,
  };
}

// The write line of the address panel (ADR 0245 item 7).
export const addressWriteLine = () => t('feedcheck-repair-these-addresses-first');

// The address panel of a review (ADR 0245 items 6 and 7). `feeds` lists
// `{ feedId, title, check }` for each feed of the review. `check` is the
// answer of the check route. The core finds each address and gives the place
// in words. The function only reads the findings `short_address`. It gives
// null when no feed has one. `feeds` of the result has the data that
// `repairAddresses` needs.
export function addressPanelView(feeds) {
  const shown = [];
  for (const feed of feeds || []) {
    const findings = ((feed.check && feed.check.findings) || []).filter((finding) => finding.kind === 'short_address');
    if (findings.length === 0) continue;
    shown.push({
      feedId: feed.feedId,
      title: feed.title,
      revision: feed.check.revision,
      rows: findings.map((finding) => ({
        key: `${feed.feedId}|${findingKey(finding)}`,
        feedId: feed.feedId,
        feedTitle: feed.title,
        field: finding.field ?? null,
        place: finding.place,
        address: finding.url,
        newAddress: `https://${String(finding.url ?? '').trim()}`,
        body: { kind: finding.kind, entry: finding.entry ?? null, url: finding.url ?? null, ...(finding.field ? { field: finding.field } : {}) },
      })),
    });
  }
  if (shown.length === 0) return null;
  const n = shown.length;
  return {
    title: t('feedcheck-addresses-that-are-not-full', { count: n }),
    button: t('feedcheck-add-https-in-feeds', { count: n }),
    write: addressWriteLine(),
    feeds: shown,
    rows: shown.flatMap((feed) => feed.rows),
  };
}

// The repair of each listed address (ADR 0245 items 4 and 6). `call(feedId,
// body)` asks the repair route of the feed and gives its answer. Each answer
// has the check with the new revision for the next repair of the same feed.
// The result maps each feed ID to its last answer.
export async function repairAddresses(view, call) {
  const answers = new Map();
  for (const feed of view.feeds) {
    let revision = feed.revision;
    for (const row of feed.rows) {
      const answer = await call(feed.feedId, { ...row.body, revision });
      revision = answer.check.revision;
      answers.set(feed.feedId, answer);
    }
  }
  return answers;
}

// The People panel of a review (ADR 0245 items 11 and 13). `answer` is the
// answer of the People route of the review findings. `titleOf(feedId)` gives
// the title of a feed. A person with no finding is left out. The panel does
// not stop the write. The core finds each difference.
export function peoplePanelView(answer, titleOf = () => '') {
  const groups = ((answer && answer.people) || []).map((person) => {
    const entries = (person.feeds || []).filter((feed) => (feed.findings || []).length > 0)
      .map((feed) => ({ feedId: feed.feed_id, title: titleOf(feed.feed_id), entry: feed }));
    if (entries.length === 0) return null;
    return {
      personId: person.person_id,
      name: person.name,
      entries,
      feedIds: entries.map((entry) => entry.feedId),
      button: t('feedcheck-use-the-people-values-in', { count: entries.length }),
    };
  }).filter(Boolean);
  if (groups.length === 0) return null;
  const n = new Set(groups.flatMap((group) => group.feedIds)).size;
  return { title: t('feedcheck-feeds-that-differ-from-people', { count: n }), groups };
}

const PROPOSAL_COUNTS = {
  key: (count) => t('feedcheck-count-keys', { count }),
  website: (count) => t('feedcheck-count-websites', { count }),
};

// The People proposals for a review (ADR 0280 item 3).
export function proposalsPanelView(answer) {
  const groups = ((answer && answer.people) || []).map((person) => {
    const counts = new Map();
    for (const proposal of person.proposals || []) {
      const kind = proposal.kind === 'npub' ? 'key' : 'website';
      counts.set(kind, (counts.get(kind) || 0) + 1);
    }
    const summary = ['key', 'website'].filter((kind) => counts.has(kind))
      .map((kind) => PROPOSAL_COUNTS[kind](counts.get(kind))).join(', ');
    return summary ? { personId: person.person_id, name: person.name, summary, button: t('feedcheck-use-all') } : null;
  }).filter(Boolean);
  return groups.length ? { title: t('feedcheck-from-people'), groups } : null;
}

// The kinds of finding that the first five rows of the release list give
// (ADR 0302 items 48 and 51).
export const RELEASE_KINDS = ['no_tracks', 'no_cover', 'no_audio_file', 'no_recipient', 'no_artist_page'];

// The count of the findings, or 0 before the answer. With `release`, the
// kinds of the release list do not count. An address that a read did not
// reach does not count (ADR 0302 item 20).
export function checkCount(check, { release = false } = {}) {
  return checkRows(check, { release }).length;
}

// The row "Feed check" follows ADR 0316 items 2 and 3.
// `opened` is false when the draft did not open: the page then has no sheet.
export function feedCheckRow(check, { failed = false, release = false, reading = false, opened = true } = {}) {
  if (reading || (!check && !failed)) return { mark: 'none', symbol: '–', text: t('feedcheck-checking'), show: false };
  if (failed) return { mark: 'none', symbol: '–', text: t('feedcheck-not-checked'), show: opened };
  const count = checkCount(check, { release });
  if (count > 0) return { mark: 'cross', symbol: '×', text: t('feedcheck-count-findings', { count }), show: true };
  const unread = unreadableRows(check).length;
  if (unread > 0) return { mark: 'none', symbol: '–', text: t('feedcheck-count-addresses-not-read', { count: unread }), show: true };
  return { mark: 'check', symbol: '✓', text: t('feedcheck-no-problem'), show: false };
}

// The line "Feed check" of a narrow page (ADR 0326 item 69). `name` is the
// full text for a screen reader, because the line with no finding shows only
// the mark and "Feed check".
export function narrowFeedCheckLine(row) {
  const name = t('feedcheck-feed-check-with-state', { text: row.text });
  return {
    mark: row.mark,
    symbol: row.symbol,
    text: row.mark === 'check' ? t('feedcheck-feed-check-2') : name,
    name,
    button: row.show,
  };
}

// The actions that open a field, a page or a sheet of the release (ADR 0219
// item 3). The shell does them for the release list and for the sheet.
export const OPEN_ACTIONS = ['open-track', 'open-tracks', 'open-cover', 'open-recipient'];

// The release list: five rows from the findings of the draft and the row
// "Feed check", at all times (ADR 0302 items 47 to 49, 51 and 79). While the draft has
// the finding `no_tracks`, the audio row shows "–" and has no button.
export function releaseChecklist(check, { failed = false, deleted = false, reading = false, opened = true } = {}) {
  const findings = check && Array.isArray(check.findings) ? check.findings.filter((finding) => RELEASE_KINDS.includes(finding.kind)) : [];
  const first = (kind) => findings.find((finding) => finding.kind === kind);
  const noAudio = findings.filter((finding) => finding.kind === 'no_audio_file').length;
  const rows = [
    { label: t('feedcheck-tracks'), finding: first('no_tracks') },
    { label: t('feedcheck-cover-image'), finding: first('no_cover') },
    { label: noAudio > 1 ? t('feedcheck-tracks-have-no-audio-file', { count: noAudio }) : t('feedcheck-audio-file-of-each-track'), finding: first('no_audio_file') },
    { label: t('feedcheck-payment-recipient'), finding: first('no_recipient') },
    { label: t('feedcheck-artist-page'), finding: first('no_artist_page') },
  ].map(({ label, finding }, index) => {
    const none = !check || (index === 2 && Boolean(first('no_tracks')));
    return {
      label,
      mark: deleted ? 'none' : none ? 'none' : finding ? 'cross' : 'check',
      symbol: deleted || none ? '–' : finding ? '×' : '✓',
      // The row of `checkRows` for this finding, with its button and its
      // action, or null. For `no_artist_page` the button is **Make It the
      // Artist Link** or **Link a Page**, as the core gives the repair.
      // A finding with no repair, for example on a read-only release, gives
      // no button (UI finding 115).
      open: !deleted && !none && finding ? withButton(checkRows({ findings: [finding] })[0]) : null,
    };
  });
  // The title counts the rows with a cross, not the findings: three tracks
  // with no audio file are one thing that the release needs.
  const count = rows.filter((row) => row.mark === 'cross').length;
  // The closed line of a narrow page has the title with no period at its end.
  const [title, lineTitle] = ['title', 'line'].map((form) => (deleted ? t('feedcheck-the-feed-file-is-deleted', { form })
    : !check ? (failed && !reading ? t('feedcheck-studio-could-not-check-this', { form }) : t('feedcheck-checking-this-release'))
      : count === 0 ? t('feedcheck-this-release-has-each-thing', { form }) : t('feedcheck-this-release-needs', { count })));
  const feed = deleted ? { mark: 'none', symbol: '–', text: t('feedcheck-not-checked'), show: false }
    : feedCheckRow(check, { failed, release: true, reading, opened });
  return { title, lineTitle, rows, feed };
}

// The closed line of the list of a narrow release page (ADR 0326 items 47 and 79).
// Its mark is the worst mark of the six rows: a cross, then "–", then the check mark.
export function narrowReleaseChecklistLine({ lineTitle: text, rows, feed }) {
  const detail = feed.show ? t('feedcheck-feed-check-detail', { text: feed.text }) : null;
  const line = { text, detail, name: detail ? `${text} · ${detail}` : text };
  const marks = [...rows, feed].map((row) => row.mark);
  if (marks.includes('cross')) return { mark: 'cross', symbol: '×', ...line };
  if (marks.includes('none')) return { mark: 'none', symbol: '–', ...line };
  return { mark: 'check', symbol: '✓', ...line };
}

const withButton = (row) => (row && row.button ? row : null);

// Addresses with a type finding get a warning mark in the payment page.
export function wrongAddressSet(check) {
  if (!check || !Array.isArray(check.findings)) return new Set();
  return new Set(check.findings.filter((finding) => finding.kind === 'wrong_address_type').map((finding) => finding.url));
}

// The button label of a repair, or null.
export function repairLabel(repair, kind = 'track') {
  if (repair === 'open_the_track') return t('feedcheck-open-the-track', { kind });
  return REPAIRS[repair] || null;
}

// The button of **Put Back** names the short form of the known GUID, when the
// core gives it.
const putBackLabel = (guid) => (guid ? t('feedcheck-put-back-guid', { guid }) : REPAIRS.put_back_guid);

// The key of a finding. The repair route finds the finding by its kind, its
// entry, its address and its field path (ADR 0245 item 2).
export function findingKey(finding) {
  return [finding.kind, finding.entry ?? '', finding.url ?? '', finding.field ?? ''].join('|');
}

export function findingTarget(model, finding, action) {
  if (!model) return null;
  const itemPath = /^(items|live_items)\//.test(finding.field || '');
  const item = itemFieldTarget(model, finding.field, finding.entry);
  if (action === 'open-track') {
    if (item?.page === 'track' && finding.kind === 'bad_time_split') {
      return { page: item.page, track: item.track, tab: 'payments' };
    }
    if (item) return { page: item.page, track: item.track };
    return !finding.field && finding.entry ? { page: 'track', track: finding.entry } : null;
  }
  if (action !== 'choose-file' || (itemPath && !item)) return null;
  const clientField = filePickerField(model, finding);
  if (!clientField) return null;
  if (item?.page === 'live') return { page: 'live', track: item.track, clientField };
  if (['cover', 'track-image', 'artwork'].includes(finding.place)) {
    return { artwork: item ? { kind: 'track', key: item.track } : { kind: 'feed' }, clientField };
  }
  return item ? { page: 'track', track: item.track, tab: finding.place === 'lyrics' ? 'lyrics' : 'track', clientField } : null;
}

// The rows of the findings. A row has no button when the feed is read-only
// (the core then gives no repair), when the finding has no repair, or when
// **Open the Track** has no track to open. `action` tells the page what the
// button does. `body` is what the repair route needs, without the revision.
export function checkRows(check, { release = false, kind = 'track' } = {}) {
  if (!check || !Array.isArray(check.findings)) return [];
  return check.findings.filter((finding) => !release || !RELEASE_KINDS.includes(finding.kind)).map((finding, index) => ({ finding, index })).sort((a, b) => {
    const rank = { stop: 0, warning: 1, notice: 2, question: 3 };
    return (rank[a.finding.level] ?? 1) - (rank[b.finding.level] ?? 1) || a.index - b.index;
  }).map(({ finding }) => {
    if (finding.kind === 'unlisted_by_page') return {
      key: findingKey(finding), level: LEVELS[finding.level] || finding.level,
      warning: false, title: finding.title, reason: finding.reason,
      button: check.read_only ? null : t('feedcheck-write', { title: finding.page_title }), action: check.read_only ? null : 'write-page', pageId: finding.page_id,
    };
    if (finding.kind === 'copy_other_recipients') return {
      key: findingKey(finding), level: LEVELS[finding.level] || finding.level,
      warning: finding.level === 'warning', title: finding.title, reason: finding.reason,
      button: t('feedcheck-show-what-to-do'), action: 'show-copy', report: finding.report || '',
    };
    if (finding.kind === 'index_address_differs') return {
      key: findingKey(finding), level: LEVELS[finding.level] || finding.level,
      warning: false, title: finding.title, reason: finding.reason,
      button: t('feedcheck-show-the-ways'), action: 'show-ways', indexAddress: finding.url || '',
    };
    // The body of a date repair names its repair, because the route needs it
    // (ADR 0304 item 10).
    const dateRepair = finding.repair;
    const label = dateRepair === 'put_back_guid'
      ? putBackLabel(finding.known_short)
      : dateRepair === 'use_the_guid_of' && finding.target_title
      ? t('feedcheck-use-the-guid-of', { title: finding.target_title })
      : repairLabel(dateRepair, finding.kind === 'bad_time_split' && finding.field?.startsWith('live_items/') ? 'show' : kind);
    const action = label ? ACTIONS[dateRepair] : null;
    const usable = action && !(action === 'open-track' && !finding.entry && !finding.field);
    const secondLabel = finding.second_repair === 'put_back_guid'
      ? putBackLabel(finding.known_short)
      : repairLabel(finding.second_repair, kind);
    return {
      finding,
      key: findingKey(finding),
      level: LEVELS[finding.level] || finding.level,
      warning: finding.level === 'warning',
      stop: finding.level === 'stop',
      title: finding.title,
      reason: finding.reason,
      button: usable ? label : null,
      action: usable ? action : null,
      track: usable && action === 'open-track' ? finding.entry : null,
      body: usable && action === 'repair'
        ? { kind: finding.kind, entry: finding.entry ?? null, url: finding.url ?? null, ...(finding.field ? { field: finding.field } : {}), ...(dateRepair === 'correct_the_date' ? { repair: dateRepair } : {}) }
        : null,
      secondButton: secondLabel ? secondLabel : null,
      secondAction: secondLabel ? ACTIONS[finding.second_repair] : null,
      secondBody: secondLabel ? { kind: finding.kind, repair: finding.second_repair, entry: finding.entry ?? null, url: finding.url ?? null, ...(finding.field ? { field: finding.field } : {}) } : null,
    };
  });
}

// The text after a read of the durations (ADR 0290 item 4). `result` is
// `{ read, failed }`.
export const durationReadText = (result) => [
  t('feedcheck-studio-read-durations', { count: result.read }),
  ...(result.failed > 0 ? [t('feedcheck-files-did-not-load', { count: result.failed })] : []),
].join(' ');

// Give the row for duration findings and its read result (ADR 0290 items 1 and 4).
export function durationRow(answer, result = null, feed = null) {
  if (feed && !isRelease(feed)) return null;
  const entries = (answer?.findings || []).filter((finding) => finding.kind === 'no_duration')
    .map(({ field, entry }) => ({ field: field ?? null, entry }));
  if (!entries.length) return null;
  const count = entries.length;
  return {
    title: t('feedcheck-tracks-have-no-duration', { count }),
    button: answer.read_only ? null : t('feedcheck-read-the-durations'),
    entries,
    text: result ? durationReadText(result) : null,
  };
}

// The grouped row for missing track dates (ADR 0304 item 7). The core gives
// the release date and the tracks that need it.
export function pubDateRow(answer, kind = 'track') {
  const findings = (answer?.findings || []).filter((finding) => finding.kind === 'no_pub_date');
  if (!findings.length) return null;
  const count = findings.length;
  const releaseDate = !answer.read_only && answer.release_date;
  return {
    title: t('feedcheck-tracks-have-no-date', { count, kind }),
    button: releaseDate ? REPAIRS.use_the_release_date : null,
    action: releaseDate ? 'repair' : null,
    body: releaseDate ? { kind: 'no_pub_date', entry: findings[0].entry ?? null, ...(findings[0].field ? { field: findings[0].field } : {}), repair: 'use_the_release_date' } : null,
  };
}

export function durationItems(model, entries) {
  return entries.map(({ field, entry }) => {
    const target = findingTarget(model, { field, entry }, 'open-track');
    return target?.page === 'track' ? model.items[trackIndexOf(model.items, target.track)] : null;
  });
}

// Put file durations into the draft items by client ID (ADR 0290 item 3).
export function withDurations(model, seconds, sent) {
  const values = seconds instanceof Map ? seconds : new Map(Object.entries(seconds || {}));
  const earlier = new Map((sent.items || []).map((item) => [String(item._cid), item]));
  const address = (item) => plainAddress(item.enclosure?.url || '');
  const items = (model.items || []).map((item) => {
    const id = String(item._cid);
    const source = earlier.get(id);
    if (!values.has(id) || !source || item.duration_seconds != null || address(item) !== address(source)
      || item.duration_seconds !== source.duration_seconds || item.duration !== source.duration) return item;
    return { ...item, duration_seconds: values.get(id) };
  });
  return items.every((item, index) => item === model.items[index]) ? model : { ...model, items };
}

// The notices of the addresses that a read did not reach (item 16).
export function unreadableRows(check) {
  if (!check || !Array.isArray(check.unreadable)) return [];
  return check.unreadable.map((url) => ({ key: url, level: t('feedcheck-not-read'), title: url, reason: checkUnreadable() }));
}

// The API gives the active feed grants, without a show time limit.
export function hasFeedGrant(grants) {
  return (grants || []).some(grantActive);
}

// The texts of the sheet "Feed Check", in the order that the sheet shows them
// (ADR 0302 item 73). `none` shows when the sheet has no row. `reading` shows
// before the first answer.
export function checkTexts(check, { grant = false, release = false } = {}) {
  const rows = checkRows(check, { release });
  const unreadable = unreadableRows(check);
  const answered = Boolean(check);
  return {
    readOnly: answered && check.read_only ? checkReadOnly() : null,
    grant: grant && !(answered && check.read_only) ? checkGrant() : null,
    none: answered && rows.length === 0 && unreadable.length === 0 ? checkNone() : null,
    reading: !answered ? checkReading() : null,
  };
}

// Keep a file request until its picker opens.
let fileRequest = null;
const filePickers = new Set();
export function requestFilePicker(request) {
  fileRequest = request;
  for (const choose of filePickers) choose(request);
  if (request.opened) fileRequest = null;
}
export function subscribeFilePicker(choose) {
  filePickers.add(choose);
  if (fileRequest) {
    choose(fileRequest);
    if (fileRequest.opened) fileRequest = null;
  }
  return () => filePickers.delete(choose);
}
