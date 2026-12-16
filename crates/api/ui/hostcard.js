// Display values for the file host card (ADR 0339 items 22 to 30).
export const LAYOUT_OPTIONS = [
  ['artist_release', 'A folder for each artist · artist/release/'],
  ['release', 'One folder for each release · release/'],
  ['flat', 'All files in one folder · /'],
];

export function layoutOptions(connector) {
  const found = connector.folder_layout?.kind === 'found' ? connector.folder_layout : connector.found_layout;
  return [
    ...(found?.kind === 'found' ? [['found', `Found on this host · ${found.media}/ · feed file ${found.feed_inside ? 'inside the release folder' : 'next to the release folder'}`]] : []),
    ...(connector.folder_layout?.kind === 'mixed' ? [['mixed', 'Mixed: each release stays where it is']] : []),
    ...LAYOUT_OPTIONS,
  ];
}

export function hostCardModel(connector, { desktop = false, server = false, canMove = false } = {}) {
  const config = typeof connector.config === 'string' ? JSON.parse(connector.config) : connector.config || {};
  const temporary = connector.kind === 'temporary';
  const manual = connector.kind === 'manual';
  const renames = manual && !config.keeps_names;
  const upload = connector.kind === 'local' || manual;
  const session = connector.upload_feed_id;
  const primary = connector.key_missing ? ['enter-key', 'Enter the Key']
    : temporary ? ['move', 'Move All Releases…']
    : session ? ['upload', 'Upload It Yourself…']
      : upload && !renames ? ['check-upload', 'Check the Upload']
        : !upload ? ['connection', 'Check the Connection'] : null;
  const items = [
    { id: 'edit', label: 'Edit' },
    { id: 'files', label: 'Show All Files…' },
    ...(desktop && config.root ? [{ id: 'folder', label: 'Show in Folder' }] : []),
    ...(server && (temporary || connector.kind === 'local' || manual && session) ? [{ id: 'zip', label: 'Download as .zip' }] : []),
    ...(!renames && !temporary ? [{ id: 'find', label: 'Find Other Feeds' }] : []),
    ...(canMove ? [{ id: 'move', label: 'Move All Releases…' }] : []),
    { separator: true },
    { id: 'remove', label: 'Remove', destructive: true },
  ];
  return { primary, items, warning: connector.key_missing ? 'Studio does not have the key of this host.' : null };
}

export function hostFileGroups(groups, filter) {
  return Object.entries(groups || {}).map(([folder, files]) => [folder, files.filter((file) =>
    filter === 'unused' ? file.used_by.length === 0
      : filter === 'different' ? file.on_site === 'Not at its address yet' : true)])
    .filter(([, files]) => files.length > 0);
}

// The found list belongs to the new file host card (ADR 0350 items 1 to 4).
export function foundListPlace(linked) {
  return { cardId: linked?.connector?.id ?? null, top: false };
}
