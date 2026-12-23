import { displayDate } from './datetime.js';
import { hostTree } from './picker.js';
import { hostPickerGroups, isKeptTemporary } from './hostpicker.js';
import { kindsText } from './outsidecheck.js';

export function hostLinkNotice(name, feeds) {
  if (!feeds?.length) return null;
  return `Studio can now write ${kindsText(feeds)} through “${name}”.`;
}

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

const testLevels = { pass: 'Pass', warning: 'Warning', fail: 'Fail' };
const testControls = { edit: 'Edit', enter_key: 'Enter the Key', accept_host_key: 'Accept the New Key' };

export function hostTestModel(test, formatDate = (date) => displayDate(date)) {
  if (!test?.rows?.length) return null;
  const date = formatDate(new Date(test.tested_at * 1000));
  const summary = test.fixes === 0 ? 'each check passed'
    : test.fixes === 1 ? '1 check needs a fix' : `${test.fixes} checks need a fix`;
  return {
    line: `Tested ${date}: ${summary}`,
    rows: test.rows.map((row) => ({ ...row, status: testLevels[row.level], button: testControls[row.control] })),
  };
}

export function hostCardModel(connector, { desktop = false, canMove = false } = {}) {
  const config = typeof connector.config === 'string' ? JSON.parse(connector.config) : connector.config || {};
  const temporary = connector.kind === 'temporary';
  const kept = isKeptTemporary(connector, config);
  const finalAddress = temporary && config.base_url?.trim();
  const manual = connector.kind === 'manual';
  const renames = manual && !config.keeps_names;
  const upload = connector.kind === 'local' || manual;
  const session = connector.upload_feed_id;
  const primary = connector.key_missing ? ['enter-key', 'Enter the Key']
    : temporary ? (finalAddress ? ['check-upload', 'Check the Upload'] : ['move', 'Move All Releases…'])
    : session ? ['upload', 'Upload It Yourself…']
      : upload && !renames ? ['check-upload', 'Check the Upload']
        : !upload ? ['connection', 'Check the Connection'] : null;
  const items = [
    { id: 'edit', label: 'Edit' },
    ...(finalAddress && !kept && config.expired_at == null ? [{ id: 'keep', label: 'Keep This File Host' }] : []),
    { id: 'files', label: 'Show All Files…' },
    ...(!manual || session ? [{ id: 'backup', label: 'Back Up All Files…' }] : []),
    // Technical choice: Keep the manifest check of ADR 0044 in the nsite menu.
    ...(connector.kind === 'nsite' ? [{ id: 'relays', label: 'Check the Relays' }] : []),
    // Technical choice: Keep the upload button on the card. Put the connection test in the menu.
    ...((upload && (!manual || config.root) || connector.key_missing && !upload && !temporary)
      ? [{ id: 'connection', label: 'Check the Connection' }] : []),
    ...(desktop && config.root ? [{ id: 'folder', label: 'Show in Folder' }] : []),
    ...(!renames && !temporary ? [{ id: 'find', label: 'Find Other Feeds' }] : []),
    ...(canMove ? [{ id: 'move', label: 'Move All Releases…' }] : []),
    { separator: true },
    { id: 'remove', label: 'Remove', destructive: true },
  ];
  return { primary, items, kept, test: hostTestModel(connector.last_test),
    typeName: hostPickerGroups('hosts', [connector])[0].rows[0].typeName,
    addressLabel: kept ? 'Public address of the folder' : temporary ? 'Final public address' : null,
    // The card uses the short words of the other cards, because the long
    // label leaves no room for the address at a narrow width.
    addressFact: kept ? 'Public address' : temporary ? 'Final public address' : null,
    finalAddressHint: temporary && !kept ? 'A feed works only at the address in it. Give the address where your files will be at the end. Studio writes no file to that address. You upload the files.' : null,
    uploadAddressHint: temporary && !kept && !finalAddress ? 'Add the final public address to get your files for an upload.' : null,
    warning: connector.key_missing ? 'Studio does not have the key of this host.' : null };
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

// The Files sheet uses paths relative to the public folder.
export function hostFilesTree(groups, folders = [], rootName = '/') {
  const tree = hostTree(Object.values(groups || {}).flat(), folders);
  const clearFiles = (node) => ({ ...node, files: [], folders: node.folders.map(clearFiles) });
  return { ...clearFiles(tree), name: rootName };
}

export function hostFolderFiles(groups, folder, filter = 'all', folders = true) {
  return hostFileGroups(groups, filter).flatMap(([, files]) => files)
    .filter((file) => !folders || hostParentPath(file.path) === folder);
}

export function hostFileMenu(actions = {}, folder = false) {
  if (folder && !actions.folders || !actions.add && !actions.delete && !actions.rename_and_move) return [];
  return [
    ...(actions.rename_and_move ? [{ id: 'rename', label: 'Rename…' },
      ...(!folder ? [{ id: 'move', label: 'Move to Folder…' }] : [])] : []),
    ...(!folder ? [{ id: 'download', label: 'Download' }] : []),
    ...(actions.delete ? [{ separator: true }, { id: 'delete', label: 'Delete…', destructive: true }] : []),
  ].filter((item, index) => index > 0 || !item.separator);
}

export function hostParentPath(path) {
  return path.includes('/') ? path.slice(0, path.lastIndexOf('/')) : '';
}

export function hostNamedPath(folder, name) {
  const value = name;
  if (!value.trim() || value.includes('/') || value.includes('\\') || value === '.' || value === '..') return null;
  return folder ? `${folder}/${value}` : value;
}

export function hostRenamePath(path, name) {
  return hostNamedPath(hostParentPath(path), name);
}

export function hostMovePath(path, folder) {
  return hostNamedPath(folder, path.split('/').at(-1));
}

export function hostFolderPaths(groups, folder) {
  return Object.values(groups || {}).flat().filter((file) => file.path.startsWith(`${folder}/`)).map((file) => file.path);
}

export function hostFolderLine(tree, folder) {
  const crumbs = [{ path: '', name: tree.name }];
  let node = tree;
  for (const name of folder.split('/').filter(Boolean)) {
    const next = node.folders.find((entry) => entry.name === name);
    if (!next) break;
    node = next;
    crumbs.push({ path: node.path, name: node.name });
  }
  return { crumbs, folders: node.folders.map(({ path, name }) => ({ path, name })) };
}
