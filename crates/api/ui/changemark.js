// The text and counts of changed places (ADR 0301 items 6 to 8).

import { t } from './text.js';

// The places of the core that count as fields. A count counts the fields
// that show a mark and an Undo button (musicindex ADR 0113 R-UNDO-2 item 1).
// The role menu of a credit edits the role and the group, and it has one
// Undo button that puts back both. Thus the group of a credit counts as its
// role, and one change of the menu counts 1.
export function countedPlaces(changedPlaces) {
  return [
    ...(changedPlaces?.fields || []),
    ...(changedPlaces?.new_entries || []),
    ...(changedPlaces?.removed_from || []),
    ...(changedPlaces?.computed || []),
  ].map((place) => place.replace(/(^|\/)persons\/([^/]+)\/group$/, '$1persons/$2/role'));
}

export function changeCount(path, changedPlaces) {
  if (!path) return 0;
  const prefix = `${path}/`;
  return new Set(countedPlaces(changedPlaces).filter((place) => place === path || place.startsWith(prefix))).size;
}

export function changeCountForPaths(paths, changedPlaces) {
  const places = countedPlaces(changedPlaces);
  return new Set((paths || []).flatMap((path) => {
    const prefix = `${path}/`;
    return places.filter((place) => place === path || place.startsWith(prefix));
  })).size;
}

export function changeCountText(path, changedPlaces) {
  const count = changeCount(path, changedPlaces);
  return count ? `(${count})` : '';
}

export function changeCountName(label, count) {
  if (!count) return label;
  return `${label}, ${count} change${count === 1 ? '' : 's'} not saved`;
}

export function changeCountLabel(label, count) {
  return count ? `${label} (${count})` : label;
}

export function changedFieldButton(label, target) {
  return { name: t('changemark-not-saved-undo'), description: label, tooltip: t('changemark-not-saved-undo'), target };
}

// Change a client-ID path into the indexed path that the API accepts.
export function indexedPath(path, model) {
  let value = model;
  const result = [];
  for (const part of path.split('/')) {
    if (Array.isArray(value)) {
      const index = value.findIndex((entry) => String(entry?._cid) === part);
      if (index < 0) return null;
      result.push(String(index));
      value = value[index];
    } else {
      result.push(part);
      value = value?.[part];
    }
  }
  return result.join('/');
}
