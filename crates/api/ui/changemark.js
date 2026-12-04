// The text and counts of changed places (ADR 0301 items 6 to 8).
export function changeCount(path, changedPlaces) {
  if (!path) return 0;
  const prefix = `${path}/`;
  const places = [
    ...(changedPlaces?.fields || []),
    ...(changedPlaces?.new_entries || []),
    ...(changedPlaces?.removed_from || []),
  ];
  return new Set(places.filter((place) => place === path || place.startsWith(prefix))).size;
}

export function changeCountForPaths(paths, changedPlaces) {
  return new Set((paths || []).flatMap((path) => {
    const prefix = `${path}/`;
    return [
      ...(changedPlaces?.fields || []),
      ...(changedPlaces?.new_entries || []),
      ...(changedPlaces?.removed_from || []),
    ].filter((place) => place === path || place.startsWith(prefix));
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
  return { name: 'Not saved. Undo', description: label, tooltip: 'Not saved. Undo', target };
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
