import { isPodcast } from './shell.js';
import { feedWord } from './people.js';
import { t } from './text.js';

// The result of a write to one feed (ADR 0217 items 2 to 4). `writtenIds` are
// the IDs of the pages that Review wrote after the feed (ADR 0231 item 8). A
// page that is written has no "also changed" line.
export function writeResult(feed, connector, changedPage = null, writtenIds = []) {
  const result = {
    title: t('writeresult-written'),
    ...(connector.kind === 'local' ? { upload: true } : {}),
    line: t('writeresult-is-written-to', { title: feed.title, name: connector.name }),
  };
  const showPage = changedPage && !writtenIds.includes(changedPage.id);
  const withChangedPage = showPage ? { ...result, changedPage } : result;
  if (feed.public_url) return { ...withChangedPage, address: feed.public_url };
  return {
    ...withChangedPage,
    warning: {
      title: t('writeresult-listeners-cannot-get-it-yet'),
      text: connector.kind === 'local'
        ? t('writeresult-this-folder-has-no-public')
        : t('writeresult-this-file-host-gives-no'),
    },
  };
}

// The pages that Review of a new release writes with it (ADR 0231 items 7 to
// 10). The diff route gives `also_write`: each publisher feed that has a draft
// with changes and a link to the release. These functions are pure, so a test
// can prove the rows and the order of the writes.

// The check box rows. `also` is `diff.also_write`. `diffs` maps the ID of a
// page to its diff. `off` is the set of IDs that the user turned off. A page
// with no loaded diff has no row, because Studio cannot write it without that
// diff.
export const alsoWriteHint = () => t('writeresult-a-link-is-written-on');

// The text under a row (ADR 0251 item 5). `side` is the side of the row.
// A page row is in Review of a release, and a release row is in Review of a
// page.
// `reviewTitle` is empty when the reviewed feed has no title. The message
// then says "this feed".
function linkNote(page, title, reviewTitle, viaTitle) {
  const reviewed = { title, reviewed: reviewTitle, name: reviewTitle ? 'given' : 'none' };
  const target = page.via ? viaTitle : reviewTitle;
  const link = { title, target, name: target ? 'given' : 'none' };
  if (page.change === 'role_changed') {
    return page.side === 'release'
      ? t('writeresult-changes-the-role-of-on', reviewed)
      : t('writeresult-changes-the-role-of-the-link', link);
  }
  const added = page.change !== 'removed';
  if (page.side === 'release') {
    return added
      ? t('writeresult-adds-as-the-artist-or', reviewed)
      : t('writeresult-removes-from-the-artist-or', reviewed);
  }
  const place = !page.via && page.artist ? 'artist-page' : 'feed';
  return added
    ? t('writeresult-adds-the-link-to-on', { ...link, place })
    : t('writeresult-removes-the-link-to-from', { ...link, place });
}

export function alsoRows(also, diffs, off, reviewTitle) {
  return (also || [])
    .filter((page) => diffs && diffs[page.id])
    .map((page) => {
      const title = page.title || t('writeresult-untitled-feed');
      const viaTitle = page.via && (also || []).find((entry) => entry.id === page.via)?.title;
      return {
        id: page.id,
        title,
        side: page.side,
        artist: page.artist,
        change: page.change,
        via: page.via ?? null,
        diff: diffs[page.id],
        checked: true,
        locked: true,
        label: t('writeresult-also-write', { title }),
        note: linkNote(page, title, reviewTitle, viaTitle || t('writeresult-untitled-feed')),
      };
    });
}

// The rows with the check box on, in the order of the list.
export function rowsToWrite(rows) {
  return rows.filter((row) => row.checked);
}

export function neverWritten(feed) {
  return feed?.draft_state === 'new';
}

// The code of the type of a feed. A message selects its words with the code.
export function typeCode(feed) {
  const medium = (feed?.medium || '').toLowerCase();
  if (medium === 'music') return 'release';
  if (medium === 'musicl') return 'playlist';
  if (isPodcast(feed)) return 'podcast';
  if (medium === 'publisher') {
    const role = feedWord(feed);
    return role === 'hosting' ? 'publisher' : role;
  }
  return medium === 'person' ? 'person' : 'feed';
}

// The word of the type where it stands alone.
export const typeWord = (feed) => t('writeresult-type-word', { kind: typeCode(feed) });

export function removeLabel(feed) {
  return neverWritten(feed) ? t('writeresult-discard-the', { kind: typeCode(feed) }) : t('writeresult-remove-from-collection');
}

export function reviewRemoveLabel(feed) {
  return neverWritten(feed) ? removeLabel(feed) : t('writeresult-discard-the-draft');
}

export function discardFailureTitle() {
  return t('writeresult-studio-could-not-discard-the');
}

// The title of the error notice when the write of a page fails.
export function pageWriteFailed(title) {
  return t('writeresult-studio-could-not-write', { title });
}

// Write `before`, the primary feed, and `pages` in sequence.
// `onReleaseWritten(feed)` runs after the primary feed write.
// `onLinkedWritten(feed)` runs after each linked feed write.
// If a write fails, later writes do not run. Earlier writes stay.
// The error holds `writtenFeeds` and, for a linked feed, `pageTitle` and `pageId`.
// The result holds the written primary feed and the written linked feeds.
export async function writeInOrder({ before = [], release, pages, onReleaseWritten, onLinkedWritten }) {
  const writtenFeeds = [];
  try {
    const beforeFeeds = [];
    for (const item of before) {
      try {
        const feed = await item.run();
        beforeFeeds.push(feed);
        writtenFeeds.push({ ...feed, title: feed.title || item.title });
        if (onLinkedWritten) await onLinkedWritten(feed);
      } catch (e) {
        const error = e && typeof e === 'object' ? e : new Error(String(e));
        error.pageTitle = item.title;
        error.pageId = item.id;
        throw error;
      }
    }
    const feed = await release();
    writtenFeeds.push(feed);
    if (onReleaseWritten) await onReleaseWritten(feed);
    const pageFeeds = [];
    for (const page of pages) {
      try {
        const feed = await page.run();
        pageFeeds.push(feed);
        writtenFeeds.push({ ...feed, title: feed.title || page.title });
        if (onLinkedWritten) await onLinkedWritten(feed);
      } catch (e) {
        const error = e && typeof e === 'object' ? e : new Error(String(e));
        error.pageTitle = page.title;
        error.pageId = page.id;
        throw error;
      }
    }
    return { feed, beforeFeeds, pageFeeds };
  } catch (e) {
    const error = e && typeof e === 'object' ? e : new Error(String(e));
    error.writtenFeeds = writtenFeeds;
    throw error;
  }
}

// Give the folder rows in the sequence of the writes.
export function folderWriteReview(primary, linked = []) {
  const ordered = Array.isArray(primary) ? primary : [...linked.filter((row) => row.side === 'release' && row.checked), primary,
    ...linked.filter((row) => row.side === 'page' && row.checked)];
  const rows = ordered.filter((row) => row.diff?.folder_upload).map((row, index) => ({
    id: row.id, ...row.diff.folder_upload, label: t('writeresult-upload-number', { number: String(index + 1) }),
  }));
  const text = t('writeresult-studio-writes-feeds-to-folder', { count: rows.length });
  return { rows, text, button: t('writeresult-write-to-the-folder') };
}
