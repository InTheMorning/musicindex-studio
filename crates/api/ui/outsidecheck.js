import { clockTime, displayDateTime } from './datetime.js';
import { unlinkedReleases, unlinkedPlaylists, otherFeeds, isPodcast, isPersonFeed } from './shell.js';
import { INDEX_READ_AGAIN_MS, INDEX_READ_AGAIN_MAX } from './releasemove.js';
import { musicindexFeedUrl } from './people.js';
import { neverWritten } from './writeresult.js';
import { t } from './text.js';

// The check for a change from outside Studio (ADR 0259). This module has no
// Preact and no browser state. The core makes the comparison and gives the
// result, and these functions give only the words.

// The Releases page reads at most this many feeds at one time (ADR 0259
// item 11).
export const OUTSIDE_LIMIT = 4;

export const OUTSIDE_SETTING_LABEL = 'Check for outside changes';
export const OUTSIDE_SETTING_HINT = 'When a page opens, Studio reads the public address of the feed, and a feed page also asks Music Index. The file hosts and Music Index can see these requests. Studio writes nothing because of this check.';
export const NOT_SAVED_MARK = { icon: 'pencil', tone: 'changed', get text() { return t('outsidecheck-not-saved'); } };

// A new written version starts its own index check.
export function reloadChecksIndex(event, feedId) {
  return event.detail?.newVersionOf !== feedId;
}

// The mark on a release row, or null (ADR 0343 item 14).
// A different address at musicindex has no mark on the tile.
export function outsideMark(check) {
  if (!check || !check.state) return null;
  return check.state === 'moved'
    ? { text: t('outsidecheck-moved-to-a-new-address'), tone: 'warning' }
    : { text: directionText(check.direction), tone: 'warning' };
}

// The core gives the date direction (ADR 0343 items 3 and 14).
function directionText(direction) {
  return direction === 'newer' ? t('outsidecheck-public-feed-is-newer')
    : direction === 'older' ? t('outsidecheck-public-feed-is-older') : t('outsidecheck-public-feed-differs');
}

const buildTime = (seconds) => seconds == null ? 'no date' : displayDateTime(seconds * 1000);

// The notice of the hosted file on a feed page, or null. A draft with edits
// keeps them: Read Again moves only a draft with no edits (ADR 0007 item 6).
export function outsideNotice(check) {
  if (!check || !check.state) return null;
  if (check.state === 'moved') {
    return {
      tone: 'warning',
      strong: t('outsidecheck-a-different-studio-moved-this'),
      text: t('outsidecheck-new-address'),
      address: check.new_url,
      host: check.new_host,
      after: t('outsidecheck-the-old-address-has-a'),
      difference: check.connected === true,
      follow: true,
      // A return writes a pointer file at the new address, so it needs a
      // connected file host there and here (ADR 0211 item 18).
      back: Boolean(check.new_host) && check.connected === true,
      keep: true,
      again: false,
    };
  }
  return {
    tone: 'warning',
    strong: `The public feed is ${check.direction === 'newer' ? 'newer than' : check.direction === 'older' ? 'older than' : 'different from'} the copy in Studio.${check.draft_edited ? ' You have edits that are not written.' : ''}`,
    dates: `Public feed: ${buildTime(check.public_date)}. Copy in Studio: ${buildTime(check.studio_date)}.`,
    text: '',
    address: null,
    after: null,
    difference: false,
    buttons: check.draft_edited
      ? ['Merge My Edits…', 'Take the New File, Discard My Edits…', t('outsidecheck-keep-my-draft')]
      : ['Take the New File', 'Show What Changed'],
    keep: check.draft_edited === true,
    again: false,
    writer: outsideWriterLine(check.writer),
  };
}

// The writer line of an outside notice (ADR 0343 item 18).
export function outsideWriterLine(writer) {
  if (!writer || !writer.text) return t('outsidecheck-written-by-an-unknown-app');
  const date = writer.written_at == null ? null : displayDateTime(writer.written_at * 1000);
  return `Written by ${writer.text}${date ? ` on ${date}` : ''}`;
}

// The Warning for a feed written by a newer Studio (ADR 0269 item 9).
export function newerStudioNotice(writer, version) {
  if (!writer || writer.newer !== true) return null;
  // The version line also gives the revision and the date. The notice
  // shows only the version. The core makes the compare (ADR 0269 item 3).
  const found = String(version || '').match(/\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?/);
  const current = found ? found[0] : String(version || '');
  return { tone: 'warning', strong: `A newer Studio wrote this feed (${writer.studio_version}). This Studio is ${current}. A write from here can use older rules.` };
}

// The words of a set of feeds by kind, for example "2 releases and 1 page"
// (ADR 0274: a text names a music feed "release").
export function kindsText(feeds) {
  const medium = (feed) => (feed.medium || '').toLowerCase();
  const releases = feeds.filter((feed) => medium(feed) === 'music' || feed.type === 'release');
  const playlists = feeds.filter((feed) => medium(feed) === 'musicl' || medium(feed) === 'playlist');
  const podcasts = feeds.filter(isPodcast);
  const people = feeds.filter(isPersonFeed);
  const pages = feeds.length - releases.length - playlists.length - podcasts.length - people.length;
  const parts = [];
  if (releases.length) parts.push(`${releases.length} ${releases.length === 1 ? 'release' : 'releases'}`);
  if (playlists.length) parts.push(`${playlists.length} ${playlists.length === 1 ? 'playlist' : 'playlists'}`);
  if (podcasts.length) parts.push(`${podcasts.length} ${podcasts.length === 1 ? 'podcast' : 'podcasts'}`);
  if (people.length) parts.push(`${people.length} ${people.length === 1 ? 'person feed' : 'person feeds'}`);
  if (pages) parts.push(`${pages} ${pages === 1 ? 'page' : 'pages'}`);
  return parts.length > 1 ? `${parts.slice(0, -1).join(', ')} and ${parts[parts.length - 1]}` : parts[0];
}

// The Overview notice names only feeds that need a selection (ADR 0315).
export function startNotice(feeds, takes) {
  const choose = (feeds || []).filter((feed) => takes?.[feed.id] === 'choose');
  if (!choose.length) return null;
  return {
    chooseText: `${kindsText(choose)} changed outside Studio and here. Select the values to keep.`,
    feeds: choose, choose,
  };
}

// True when a check result starts the start step of its feed (ADR 0288
// items 1, 8 and 13). The first check of a feed in this page load starts
// it. A feed that waited for the vault starts again after an unlock. A later
// check starts nothing.
export function startsNow(check, { initial, attempted, waiting }) {
  if (check?.state !== 'changed') return false;
  return (initial && !attempted) || waiting;
}

// The check that gives the notice of the hosted file. Until the read of the
// page gives its answer, the notice uses the last known result of the panel
// check, so the notice does not come late and move the page down. A failed
// read (`check` is null) also keeps the known result.
export function noticeCheck(check, loaded, known) {
  return loaded && check ? check : (known || null);
}

// The notice of a read-only feed that followed a move (ADR 0211 items 15
// and 16), or null. The API gives `followed_move` and `host_for_address`.
export function readOnlyHostNotice(feed) {
  if (!feed || feed.connector_id) return null;
  if (feed.host_for_address === true) {
    return {
      text: t('outsidecheck-a-connected-file-host-gives'),
      button: t('outsidecheck-use-this-file-host'),
      use: true,
    };
  }
  if (feed.followed_move !== true) return null;
  return {
    text: t('outsidecheck-this-studio-is-not-connected'),
    button: t('outsidecheck-connect-a-file-host'),
    use: false,
  };
}

// The notice of a different address at musicindex, or null (ADR 0259 item 5).
export function indexNotice(check) {
  if (!check || !check.index_url) return null;
  return {
    strong: t('outsidecheck-music-index-reads-this-feed'),
    index: check.index_url,
    own: check.own_url,
    after: t('outsidecheck-a-different-collection-or-a'),
  };
}

// False for a feed that does not come into the index: a feed with no GUID, a
// feed that is hidden from apps and a feed whose file is deleted on its host.
function musicIndexCanHold(feed) {
  return Boolean(feed && feed.podcast_guid && !feed.hidden && !feed.host_deleted);
}

// True when the header keeps an empty line for the link or the text: no answer
// exists, and one can come (ADR 0220 item 2).
export function musicIndexLineEmpty(feed, link) {
  return !link && musicIndexCanHold(feed) && Boolean(feed.public_url);
}

// The link of a feed page to Music Index, or the text in its place when Music
// Index does not hold the feed. The text has no `href`. Null means that no
// answer exists (ADR 0220 items 1 to 3).
export function releaseMusicIndexLink(feed, check) {
  if (!musicIndexCanHold(feed) || !check) return null;
  if (check.held === true) return { href: musicindexFeedUrl(feed.podcast_guid), text: t('outsidecheck-open-on-musicindex-org') };
  if (check.held === false) return { href: null, text: t('outsidecheck-not-in-the-index-yet') };
  return null;
}

// The local time of a Unix time in seconds. Review uses it too (ADR 0190
// item 2).
export const localTime = (seconds) => displayDateTime(seconds * 1000);

// The time in the tag of a podping line. On the day of `nowSeconds` it is the
// hour and the minute. On a different day it is the date and the time
// (musicindex ADR 0085 R-DATE-1 item 1). The address of the line becomes
// shorter to leave space for the tag and the button on one row at 390 px.
export function tagTime(seconds, nowSeconds) {
  const date = new Date(seconds * 1000);
  const now = new Date(nowSeconds * 1000);
  if (date.toDateString() === now.toDateString()) return clockTime(date);
  return displayDateTime(date);
}

// The notice after a move by Studio (ADR 0184 items 3 to 7). A sent line can
// send again (ADR 0191 item 4). A feed with no public address has no send
// button (ADR 0184 item 11). A sent line has the action only when `again` is
// true, or when `again` is a function that returns true for the announcement
// (ADR 0229 item 4). A failed line always has it.
function podpingLines(announcements, ownUrl, { again = false, nowSeconds = 0 } = {}) {
  return (announcements || []).map((announcement) => {
    const line = { url: announcement.url, state: announcement.state, tag: '', time: null, text: '' };
    if (announcement.state === 'waiting') {
      line.tag = t('outsidecheck-waiting');
      line.time = tagTime(announcement.send_at, nowSeconds);
    } else if (announcement.state === 'sent') {
      line.tag = t('outsidecheck-sent');
      line.time = tagTime(announcement.finished_at, nowSeconds);
      const allowed = typeof again === 'function' ? again(announcement) : again;
      if (ownUrl && allowed) line.action = t('outsidecheck-send-the-podping-again');
    } else if (announcement.state === 'failed') {
      line.tag = t('outsidecheck-failed');
      line.time = tagTime(announcement.finished_at, nowSeconds);
      line.text = announcement.error || '';
      if (ownUrl) line.action = t('outsidecheck-send-the-podping-again');
    } else if (announcement.state === 'not_sent') {
      line.tag = t('outsidecheck-not-sent');
      if (ownUrl) line.action = t('outsidecheck-send-the-podping');
    }
    return line;
  });
}

export function moveNotice(check, nowSeconds = 0) {
  if (!check || check.index_is_move_source !== true || !check.last_move) return null;
  // A sent line has the action only after the wait (ADR 0229 item 6).
  const again = (announcement) => nowSeconds - announcement.finished_at > WRITE_NOTICE_AGE;
  const lines = podpingLines(check.last_move.announcements, check.own_url, { again, nowSeconds });
  return {
    tone: 'plain',
    strong: `You moved this feed at ${localTime(check.last_move.moved_at)}. Music Index reads the new address after it gets the podping.`,
    lines,
  };
}

// The age of a write, in seconds, after which the notice asks Music Index
// only one time for each load of the page (task 155b). The age starts at the
// write, or at the last Check Again (`since`) when that time is later.
export const WRITE_NOTICE_AGE = 300;
const writeAge = (write, nowSeconds, since = 0) => nowSeconds - Math.max(write.written_at, since);

// True when Music Index has not read a write with a podping (ADR 0175 item
// 1). The route gives `index_read` null also when the index does not hold the
// feed yet. After a podping, that is a write that Music Index did not read.
const writeNotRead = (write) => Boolean(write) && (write.index_read === false
  || (write.index_read === null && (write.announcements || []).length > 0));

// Keep the space of an unconfirmed write while the full check waits.
export function writeWaitView(localWrite, { loaded, dismissedAt }) {
  if (!localWrite || localWrite.index_known_read || loaded || localWrite.written_at === dismissedAt
    || !(localWrite.announcements || []).length) return null;
  return { text: `Studio asks Music Index if it has your write of ${localTime(localWrite.written_at)}. This can take a few seconds.` };
}

// The actions of the notice after a write (ADR 0319 items 2 and 3).
export function writeNoticeMenu(layout) {
  if (!layout) return [];
  const items = layout.action ? [{ id: 'check', label: layout.action }] : [];
  const line = layout.lines?.find((line) => line.action);
  if (line) items.push({ id: 'podping', label: line.action });
  return items;
}

// The notice after a write with a podping (ADR 0175 item 1). `kind` is
// 'waiting', 'confirmed' or 'no_reply'. The confirmation shows only when the
// page showed a different kind before (`confirmedHere`). Each state has the
// action `dismiss`, and the notice stays until the user selects it (ADR 0228
// item 8). The confirmation has no podping line (ADR 0228 item 9).
export function writeNotice(check, { reads, nowSeconds, confirmedHere, since = 0 }) {
  const write = check && check.last_write;
  if (!write || check.hidden || moveNotice(check)) return null;
  if (write.index_read !== true && !writeNotRead(write)) return null;
  const time = localTime(write.written_at);
  if (write.index_read === true) {
    return confirmedHere ? { kind: 'confirmed', tone: 'plain', strong: `Music Index has your write of ${time}.`, lines: [], dismiss: t('outsidecheck-dismiss') } : null;
  }
  const noReply = writeNotRead(write) && (reads >= INDEX_READ_AGAIN_MAX || writeAge(write, nowSeconds, since) > WRITE_NOTICE_AGE);
  // Only the state no_reply gives a sent line the action (ADR 0229 item 5).
  const lines = podpingLines(write.announcements, check.own_url, { again: noReply, nowSeconds });
  if (noReply) {
    return { kind: 'no_reply', tone: 'plain', strong: `Music Index has not read your write of ${time} yet.`, lines, action: 'Check Again', dismiss: t('outsidecheck-dismiss') };
  }
  return {
    kind: 'waiting',
    tone: 'plain',
    strong: `You wrote this feed at ${time}. Music Index reads it after it gets the podping.`,
    lines,
    dismiss: t('outsidecheck-dismiss'),
  };
}

// The delay in milliseconds until a sent podping of the move gets its action
// (ADR 0229 item 6). The page has no new data at that time, so the caller sets
// a timer to render the notice again. It gives null when no sent line waits.
export function moveAgainDelay(check, nowSeconds) {
  if (!check || check.index_is_move_source !== true || !check.own_url) return null;
  const due = (check.last_move?.announcements || [])
    .filter((announcement) => announcement.state === 'sent' && nowSeconds - announcement.finished_at <= WRITE_NOTICE_AGE)
    .map((announcement) => (announcement.finished_at + WRITE_NOTICE_AGE - nowSeconds) * 1000 + 1000);
  return due.length > 0 ? Math.min(...due) : null;
}

// The delay before the notice reads a waiting podping again (ADR 0189 item 6).
// A podping that is late, for example with no network, gets a load each 30
// seconds, not each second. After the podping, a write that Music Index did
// not read gets a load each 20 seconds, until the limit of the reads or the
// age limit of the write (ADR 0175 item 1).
export const LATE_NOTICE_LOAD = 30000;
export function nextNoticeLoad(check, nowSeconds, reads = 0, since = 0) {
  if (!check || check.hidden) return null;
  const waiting = [...(check.last_move?.announcements || []), ...(check.last_write?.announcements || [])]
    .filter((announcement) => announcement.state === 'waiting')
    .map((announcement) => announcement.send_at);
  if (waiting.length > 0) {
    const delay = (Math.min(...waiting) + 5 - nowSeconds) * 1000;
    return delay < 1000 ? LATE_NOTICE_LOAD : delay;
  }
  if (writeNotRead(check.last_write) && reads < INDEX_READ_AGAIN_MAX) {
    return writeAge(check.last_write, nowSeconds, since) > WRITE_NOTICE_AGE ? null : INDEX_READ_AGAIN_MS;
  }
  return null;
}

// Call `work` for each item, with at most `limit` calls at one time. A failed
// call does not stop the others.
export async function eachLimited(items, limit, work) {
  let next = 0;
  const runner = async () => {
    while (next < items.length) {
      const item = items[next];
      next += 1;
      try { await work(item); } catch (_) { /* A check never blocks a page. */ }
    }
  };
  await Promise.all(Array.from({ length: Math.min(limit, items.length) }, runner));
}

// The feeds that a row of the left panel covers (ADR 0259 item 16). A number
// is a publisher feed: the feed and each release of it. 'none' is "Not
// linked" and 'other' is "Other feeds". A feed that is not in the list is
// left out.
export function panelSet(feeds, group) {
  const list = (Array.isArray(feeds) ? feeds : []).filter((feed) => feed.in_catalog !== false);
  if (group === 'none') return unlinkedReleases(list);
  if (group === 'no-curator') return unlinkedPlaylists(list);
  if (group === 'other') return otherFeeds(list);
  if (group === 'podcasts') return list.filter(isPodcast);
  const byId = new Map(list.map((feed) => [feed.id, feed]));
  const owner = byId.get(group);
  if (!owner) return [];
  return [owner, ...(owner.release_ids || []).map((id) => byId.get(id)).filter(Boolean)];
}

// A feed with a saved draft that is not written (ADR 0259 item 15).
function isNotWritten(feed) {
  return feed.draft_state === 'new' || feed.draft_state === 'changed';
}

// The pages of a set with changes not written, for the menu of the pencil
// mark: the id and the title of each (finding 113).
export function notWrittenPages(feeds) {
  return (Array.isArray(feeds) ? feeds : []).filter(isNotWritten)
    .map((feed) => ({ id: feed.id, label: feed.title || t('outsidecheck-untitled-feed') }));
}

// The marks of the left panel, from the most urgent (ADR 0259 item 15).
export const STATE_MARKS = {
  outside: { icon: 'cloud-alert', tone: 'warning' },
  pending: { icon: 'pencil', tone: 'changed', get text() { return t('outsidecheck-changes-not-written'); } },
  checking: { icon: 'spinner', tone: 'muted', get text() { return t('outsidecheck-checking'); } },
  unchecked: { icon: 'circle-dashed', tone: 'muted', get text() { return t('outsidecheck-not-checked'); } },
};

// A feed is not checked when it has no result, or the read did not succeed
// (ADR 0259 item 15). A feed with a done delete has no file to read, so it is
// never not checked (task 210 item 1).
function isUnchecked(results, feed) {
  if (feed.host_deleted === true) return false;
  const check = results && results[feed.id];
  return !check || check.read !== true;
}

// The feeds of a set that a click on a row checks: each feed that is not
// checked (ADR 0261 item 17).
export function feedsToCheck(feeds, results) {
  return (Array.isArray(feeds) ? feeds : []).filter((feed) => isUnchecked(results, feed));
}

// The mark of a set of feeds, or null when each feed is current (ADR 0343
// items 24 and 25). `results` maps a feed ID to the answer of the check. The
// answer has `text`, `icon` and `tone`. A set with a moved feed says "Moved".
// `running` is a Set of the IDs of the feeds that a check reads now. While a
// feed of the set is in it, the mark is "Checking" (ADR 0261 item 18).
export function stateMark(feeds, results, running) {
  const list = Array.isArray(feeds) ? feeds : [];
  const states = list.map((feed) => results && results[feed.id] && results[feed.id].state);
  if (states.some((state) => state === 'moved' || state === 'changed')) {
    const moved = states.includes('moved');
    const directions = new Set(list.filter((feed) => results?.[feed.id]?.state === 'changed')
      .map((feed) => results[feed.id].direction || 'differs'));
    return {
      kind: 'outside',
      ...STATE_MARKS.outside,
      text: moved ? t('outsidecheck-moved-to-a-new-address') : directionText(directions.size === 1 ? [...directions][0] : 'differs'),
    };
  }
  if (list.some(isNotWritten)) return { kind: 'pending', ...STATE_MARKS.pending };
  if (running && list.some((feed) => running.has(feed.id))) return { kind: 'checking', ...STATE_MARKS.checking };
  if (list.some((feed) => isUnchecked(results, feed))) return { kind: 'unchecked', ...STATE_MARKS.unchecked };
  return null;
}

// The mark of a feed head while a check reads a feed of the set. A result of
// a different feed of the set does not remove it (ADR 0381 item 77).
export function checkingMark(feeds, running) {
  return feeds.some((feed) => running.has(feed.id)) ? { kind: 'checking', ...STATE_MARKS.checking } : null;
}

// The rows of "Different addresses" on a file host card (ADR 0291 item 21).
// The core gives each feed with its address, its folder address and the cause.
// This function gives only the words.
export function addressDifferenceRows(differences) {
  const step = t('outsidecheck-open-the-release-and-examine');
  return (differences || []).map((d) => ({
    id: d.id,
    title: d.title || d.path,
    address: d.address,
    folderAddress: d.folder_address,
    text: d.cause === 'different_files' ? `The two addresses give different files. ${step}`
      : d.cause === 'read_failed' ? `Studio could not read ${d.address}. ${step}`
      : step,
  }));
}

// A limiter that all callers share: `run(work)` starts `work` when fewer than
// `limit` calls run, and it gives the result or the failure of `work`. The
// outside checks of one window use one limiter (ADR 0343 item 12). With
// `first`, the work goes before the works that wait. The read of the page
// that the user looks at uses it, so that it does not wait for the full list.
export function limiter(limit) {
  let active = 0;
  const queue = [];
  const next = () => {
    while (active < limit && queue.length) {
      const { work, resolve, reject } = queue.shift();
      active += 1;
      Promise.resolve().then(work).then(resolve, reject).finally(() => { active -= 1; next(); });
    }
  };
  return {
    run: (work, first = false) => new Promise((resolve, reject) => {
      if (first) queue.unshift({ work, resolve, reject });
      else queue.push({ work, resolve, reject });
      next();
    }),
  };
}

// The page of a linked feed after a conflict of its write. A feed with no
// written file has no base for a merge, so its page opens with no merge.
export function conflictFeedView(feed, { pageId, details }) {
  return neverWritten(feed) ? { name: 'feed', id: pageId } : mergeFeedView(pageId, details || {});
}

export function mergeFeedView(id, details = null) {
  return { name: 'feed', id, mergeRequest: { details } };
}

// "Refresh" does not show while a change from outside waits for a choice. The
// notice of the change gives the buttons (ADR 0370 item 26).
export function canRefreshFeed(feed, result) {
  return feed.last_version != null && result?.state !== 'changed';
}

export function followMoveReview(feedId, result) {
  return result.draft_edited ? { feedId } : null;
}

export function outsideReviewPath(feedId) {
  return `/feeds/${feedId}/outside/comparison`;
}
