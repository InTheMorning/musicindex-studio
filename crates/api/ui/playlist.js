// The playlist models (ADR 0053 items 1, 4, 6 and 7, ADR 0042). This module
// has no Preact and no browser state. The Node tests in
// `ui-tests/playlist.test.mjs` examine it.
//
// A remote item of the draft model has the fields `feed_guid`, `item_guid`,
// `feed_url`, `medium` and `title`, and the entry key `_cid`. A pick has the
// fields `feed_guid`, `item_guid`, `feed_url` and `title`. Each function
// keeps the other fields of each entry, such as `_cid`.

import { mediumKind } from './shell.js';
import { t } from './text.js';

// The key of a track: the feed GUID and the item GUID. It works for a remote
// item and for a pick.
export function pickKey(track) {
  return `${track.feed_guid} ${track.item_guid}`;
}

// A pick from the response of `GET /api/v1/musicindex/feeds/{guid}/tracks`
// and one entry of its `tracks`. The item GUID is the `track_guid` of the
// entry.
export function pickFromIndex(feed, track) {
  return {
    feed_guid: feed.feed_guid,
    item_guid: track.track_guid,
    feed_url: feed.feed_url,
    title: track.title,
  };
}

// A remote item from a pick. A missing `feed_url` or `title` stays out of
// the object. It has no entry key. The page gives the key with `withCids`.
export function remoteItemFromPick(pick) {
  const item = { feed_guid: pick.feed_guid, item_guid: pick.item_guid };
  if (pick.feed_url) item.feed_url = pick.feed_url;
  item.medium = 'music';
  if (pick.title) item.title = pick.title;
  return item;
}

// Does the list have a track with the key of this pick?
export function hasTrack(remoteItems, pick) {
  const key = pickKey(pick);
  return remoteItems.some((item) => pickKey(item) === key);
}

// A new list with the new remote item last. When the list has the same key,
// the list stays as it is.
export function addTrack(remoteItems, item) {
  return hasTrack(remoteItems, item) ? remoteItems : [...remoteItems, item];
}

// A new list without the entry at `index`.
export function removeTrack(remoteItems, index) {
  return remoteItems.filter((_, i) => i !== index);
}

// The row of a track: its title, and the feed GUID and the item GUID.
export function trackRow(remoteItem) {
  return {
    title: remoteItem.title || t('playlist-untitled-track'),
    sub: `${remoteItem.feed_guid} · ${remoteItem.item_guid}`,
  };
}

// The summary line of the tracks.
export function tracksSummary(remoteItems) {
  const n = remoteItems.length;
  if (n === 0) return t('playlist-no-tracks');
  return n === 1 ? '1 track' : `${n} tracks`;
}

// A feed of the collection (`GET /feeds`) as a pick of the sheet
// "Recommend music" (ADR 0268 item 8). A feed with no GUID gives null,
// because a podroll entry must have a feedGuid.
export function pickFromCollectionFeed(row) {
  if (!row.podcast_guid) return null;
  return { id: row.id, feed_guid: row.podcast_guid, feed_url: row.public_url || null, title: row.title || null, medium: row.medium || null };
}

// A whole feed entry for podcast:podroll (ADR 0268 item 9). A search hit
// gives no medium, so the entry then has no medium.
export function remoteFeedFromPick(pick) {
  const item = { feed_guid: pick.feed_guid };
  if (pick.feed_url) item.feed_url = pick.feed_url;
  if (pick.title) item.title = pick.title;
  if (pick.medium) item.medium = pick.medium;
  return item;
}

export function hasRecommended(remoteItems, pick) {
  return (remoteItems || []).some((item) => item.feed_guid === pick.feed_guid);
}

export function addRecommended(remoteItems, item) {
  return hasRecommended(remoteItems, item) ? remoteItems : [...(remoteItems || []), item];
}

export function removeRecommended(remoteItems, index) {
  const next = remoteItems.filter((_, i) => i !== index);
  return next.length ? next : null;
}

// The feed gives no track count of a recommended release, so the row has no
// type label for it (musicindex ADR 0080 R-WORD-1 item 7).
export function recommendedRow(item) {
  const release = (item.medium || '').toLowerCase() === 'music';
  return {
    title: item.title || item.feed_url || item.feed_guid,
    typeLabel: item.medium && !release ? mediumKind(item.medium).label : null,
  };
}

export function recommendedMark(items, pick) {
  return hasRecommended(items, pick) ? t('playlist-recommended') : null;
}
