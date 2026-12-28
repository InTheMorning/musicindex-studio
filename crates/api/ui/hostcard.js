import { displayDate } from './datetime.js';
import { hostTree } from './picker.js';
import { hostPickerGroups, isKeptTemporary } from './hostpicker.js';
import { kindsText } from './outsidecheck.js';
import { t } from './text.js';

export function hostLinkNotice(name, feeds) {
  if (!feeds?.length) return null;
  return t('hostcard-studio-can-now-write', { feeds: kindsText(feeds), name });
}

// Display values for the file host card (ADR 0339 items 22 to 30).
const fixedLayouts = () => [
  ['artist_release', t('hostcard-a-folder-for-each-artist')],
  ['release', t('hostcard-one-folder-for-each-release')],
  ['flat', t('hostcard-all-files-in-one-folder')],
];

const foundLayout = (connector) => connector.folder_layout?.kind === 'found' ? connector.folder_layout : connector.found_layout;

export function layoutOptions(connector) {
  const found = foundLayout(connector);
  return [
    ...(found?.kind === 'found' ? [['found', t('hostcard-found-on-this-host', { folder: found.media, place: found.feed_inside ? 'inside' : 'next' })]] : []),
    ...(connector.folder_layout?.kind === 'mixed' ? [['mixed', t('hostcard-mixed-each-release-stays-where')]] : []),
    ...fixedLayouts(),
  ];
}

// The path pattern of a layout, which the card shows below the menu. A layout
// with no one pattern gives ''.
export function layoutPatternOf(connector, kind) {
  if (kind === 'artist_release') return t('hostcard-pattern-artist-folder');
  if (kind === 'release') return t('hostcard-pattern-release-folder');
  if (kind === 'flat') return '/';
  const found = foundLayout(connector);
  return kind === 'found' && found?.kind === 'found'
    ? t('hostcard-pattern-found-on-this-host', { folder: found.media, place: found.feed_inside ? 'inside' : 'next' }) : '';
}

const testLevels = { get pass() { return t('hostcard-pass'); }, get warning() { return t('hostcard-warning'); }, get fail() { return t('hostcard-fail'); } };
const testControls = { get edit() { return t('hostcard-edit'); }, get enter_key() { return t('hostcard-enter-the-key'); }, get accept_host_key() { return t('hostcard-accept-the-new-key'); } };

export function hostTestModel(test, formatDate = (date) => displayDate(date)) {
  if (!test?.rows?.length) return null;
  const date = formatDate(new Date(test.tested_at * 1000));
  const summary = test.fixes === 0 ? t('hostcard-each-check-passed') : t('hostcard-checks-need-a-fix', { count: test.fixes });
  return {
    line: t('hostcard-tested', { date, summary }),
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
  const primary = connector.key_missing ? ['enter-key', t('hostcard-enter-the-key')]
    : temporary ? (finalAddress ? ['check-upload', t('hostcard-check-the-upload')] : ['move', t('hostcard-move-all-releases')])
    : session ? ['upload', t('hostcard-upload-it-yourself')]
      : upload && !renames ? ['check-upload', t('hostcard-check-the-upload')]
        : !upload ? ['connection', t('hostcard-check-the-connection')] : null;
  const items = [
    { id: 'edit', label: t('hostcard-edit') },
    ...(finalAddress && !kept && config.expired_at == null ? [{ id: 'keep', label: t('hostcard-keep-this-file-host') }] : []),
    { id: 'files', label: t('hostcard-show-all-files') },
    ...(!manual || session ? [{ id: 'backup', label: t('hostcard-back-up-all-files') }] : []),
    // Technical choice: Keep the manifest check of ADR 0044 in the nsite menu.
    ...(connector.kind === 'nsite' ? [{ id: 'relays', label: t('hostcard-check-the-relays') }] : []),
    // Technical choice: Keep the upload button on the card. Put the connection test in the menu.
    ...((upload && (!manual || config.root) || connector.key_missing && !upload && !temporary)
      ? [{ id: 'connection', label: t('hostcard-check-the-connection') }] : []),
    ...(desktop && config.root ? [{ id: 'folder', label: t('hostcard-show-in-folder') }] : []),
    ...(!renames && !temporary ? [{ id: 'find', label: t('hostcard-find-other-feeds') }] : []),
    ...(canMove ? [{ id: 'move', label: t('hostcard-move-all-releases') }] : []),
    { separator: true },
    { id: 'remove', label: t('hostcard-remove'), destructive: true },
  ];
  return { primary, items, kept, test: hostTestModel(connector.last_test),
    typeName: hostPickerGroups('hosts', [connector])[0].rows[0].typeName,
    addressLabel: kept ? t('hostcard-public-address-of-the-folder') : temporary ? t('hostcard-final-public-address') : null,
    // The card uses the short words of the other cards, because the long
    // label leaves no room for the address at a narrow width.
    addressFact: kept ? t('hostcard-public-address') : temporary ? t('hostcard-final-public-address') : null,
    finalAddressHint: temporary && !kept ? t('hostcard-a-feed-works-only-at') : null,
    uploadAddressHint: temporary && !kept && !finalAddress ? t('hostcard-add-the-final-public-address') : null,
    warning: connector.key_missing ? t('hostcard-studio-does-not-have-the') : null };
}

export function hostFileGroups(groups, filter) {
  return Object.entries(groups || {}).map(([folder, files]) => [folder, files.filter((file) =>
    filter === 'unused' ? file.used_by.length === 0
      : filter === 'different' ? file.on_site_state === 'not_at_address' : true)])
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
  if (folder && !actions.folders || !actions.add && !actions.delete && !actions.rename_and_move && !actions.replace) return [];
  return [
    ...(actions.rename_and_move ? [{ id: 'rename', label: t('hostcard-rename') },
      ...(!folder ? [{ id: 'move', label: t('hostcard-move-to-folder') }] : [])] : []),
    ...(!folder && actions.replace ? [{ id: 'replace', label: t('hostcard-replace') }] : []),
    ...(!folder ? [{ id: 'download', label: t('hostcard-download') }] : []),
    ...(actions.delete ? [{ separator: true }, { id: 'delete', label: t('hostcard-delete'), destructive: true }] : []),
  ].filter((item, index) => index > 0 || !item.separator);
}

export function hostFileUploadErrorTitle(name, replace) {
  return replace ? t('app-studio-could-not-complete-replacement', { name })
    : t('app-studio-could-not-upload-name', { name });
}

export async function refreshHostFileChanges(answer, activeFeedId, { clearHistories, reloadCollection, reloadDraft }) {
  const ids = answer?.feeds.map((feed) => feed.id);
  if (ids) clearHistories(ids);
  await reloadCollection();
  if (activeFeedId !== null && (!ids || ids.includes(activeFeedId))) await reloadDraft();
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
