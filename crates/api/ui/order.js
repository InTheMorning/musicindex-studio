// The sequence of the entries of a list (ADR 0081). It has no Preact and no
// browser state, so that the Node tests can examine it (ADR 0042).

import { t } from './text.js';

// A new list with the entry at `from` moved to `to`. The entries between
// the two positions move one position. A position out of the list gives the
// list with no change.
export function moveTo(list, from, to) {
  const inside = (i) => Number.isInteger(i) && i >= 0 && i < list.length;
  if (!inside(from) || !inside(to) || from === to) return list;
  const next = list.slice();
  const [entry] = next.splice(from, 1);
  next.splice(to, 0, entry);
  return next;
}

// A new list in which only the entries at `slots` change their sequence.
// `slots` holds the indices of those entries, from low to high. The entry at
// slot `from` moves to slot `to`, and each other entry keeps its index
// (ADR 0081 item 5).
export function moveAmong(list, slots, from, to) {
  const picked = moveTo(slots.map((i) => list[i]), from, to);
  if (picked.length !== slots.length || slots.every((i, n) => list[i] === picked[n])) return list;
  const next = list.slice();
  slots.forEach((i, n) => { next[i] = picked[n]; });
  return next;
}

// The available moves for a row in a track list (ADR 0296 item 29).
export function trackMoves(index, count) {
  return [
    ...(index > 0 ? [{ id: 'top', label: t('order-move-to-the-top'), to: 0 }, { id: 'up', label: t('order-move-up'), to: index - 1 }] : []),
    ...(index < count - 1 ? [{ id: 'down', label: t('order-move-down'), to: index + 1 }, { id: 'bottom', label: t('order-move-to-the-bottom'), to: count - 1 }] : []),
  ];
}

// The replacement uses the file picker of the track (ADR 0351).
export function trackMenu(index, count, live = false) {
  return [
    ...(!live ? [{ id: 'replace-audio', label: t('order-replace-the-audio-file') }, { separator: true }] : []),
    ...trackMoves(index, count),
  ];
}

// Track art uses the release cover when a track has no art (ADR 0296 item 30).
export function trackArt(item, cover) {
  return { url: item.image || cover, fallback: !item.image };
}
