// The collections of the desktop app (ADR 0149). This module has no Preact
// and no browser state. The core keeps the list and applies each rule.

import { t } from './text.js';

// The text of the row at the bottom of the left panel, or null. The row shows
// when the list has more than one collection (ADR 0176 item 12).
export function collectionMark(collections) {
  const list = collections || [];
  const open = list.find((c) => c.open);
  return open && list.length > 1 ? t('collectionlist-collection', { name: open.name }) : null;
}

// ADR 0241 item 5: give the rows for the Switch Collection sheet.
export function switchCollectionRows(collections) {
  return (collections || []).map((collection) => ({
    folder: collection.folder,
    name: collection.name,
    open: collection.open === true,
    status: collection.open === true ? t('collectionlist-open-now') : null,
    action: collection.open === true ? null : 'open',
  }));
}

// The count of feeds of a collection, such as "1 feed". A collection with no
// count gives null: Studio could not read the count of a busy collection.
function feedsText(collection) {
  if (!Number.isFinite(collection.feeds)) return null;
  return t('collectionlist-feeds', { count: collection.feeds });
}

// The menu entries of one row of "Collections" (ADR 0183 items 2 and 3).
export function collectionRow(collection) {
  const actions = collection.open
    ? [
        { label: t('collectionlist-rename'), action: 'rename' },
        { label: t('collectionlist-copy'), action: 'copy' },
        { label: t('collectionlist-export'), action: 'export' },
      ]
    : [
        { label: t('collectionlist-open'), action: 'open' },
        { label: t('collectionlist-rename'), action: 'rename' },
        { label: t('collectionlist-export'), action: 'export' },
        { label: t('collectionlist-replace-with-a-file'), action: 'replace' },
        { label: t('collectionlist-delete'), action: 'delete', separatorBefore: true, destructive: true },
      ];
  return {
    name: collection.name,
    line: feedsText(collection),
    badge: collection.open ? t('collectionlist-current') : null,
    actions,
  };
}

// The actions below the collection list (ADR 0183 item 5).
export function collectionSectionActions() {
  return [
    { label: t('collectionlist-new-collection'), action: 'new' },
    { label: t('collectionlist-import-an-account-file'), action: 'import' },
  ];
}

// The words of the sheets of a row (ADR 0176 items 5 to 9). `kind` is
// `rename`, `replace` or `delete`. The sheets of replace and delete give the
// name, the count of feeds and the parts that go, and they offer the export.
export function collectionAction(kind, collection) {
  const name = collection.name;
  const count = feedsText(collection) === null ? null : collection.feeds;
  switch (kind) {
    case 'rename': return {
      title: t('collectionlist-rename-collection'),
      start: name,
      lines: [t('collectionlist-only-the-name-changes-the')],
      primary: t('collectionlist-rename-2'),
      busy: t('collectionlist-renaming'),
      destructive: false,
      exportFirst: false,
      file: false,
    };
    case 'replace': return {
      title: t('collectionlist-replace-with-a-file-2', { name }),
      start: null,
      lines: [
        [
          count === null ? '' : t('collectionlist-holds-now', { name, count }),
          t('collectionlist-studio-reads-the-file-first'),
        ].filter(Boolean).join(' '),
        t('collectionlist-after-a-good-read'),
        t('collectionlist-the-vault-of-the-file'),
      ],
      primary: t('collectionlist-replace-collection'),
      busy: t('collectionlist-replacing'),
      destructive: true,
      exportFirst: true,
      file: true,
    };
    default: return {
      title: t('collectionlist-delete-2', { name }),
      start: null,
      lines: [
        [
          count === null ? '' : t('collectionlist-holds', { name, count }),
          t('collectionlist-studio-removes-from-this-computer'),
        ].filter(Boolean).join(' '),
        t('collectionlist-nothing-changes-on-a-file'),
      ],
      primary: t('collectionlist-delete-collection'),
      busy: t('collectionlist-deleting'),
      destructive: true,
      exportFirst: true,
      file: false,
    };
  }
}

// The text of a closed collection whose vault no different Studio can open.
// The recovery key belongs to the vault that is open.
export const closedExportHint = () => t('collectionlist-open-this-collection-make-a');

// The words of a sheet that makes a collection (ADR 0149 items 7 to 11).
// `open` is the name of the open collection, and `size` is the text of the
// size of a copy.
export function collectionSheet(kind, open, size) {
  switch (kind) {
    case 'copy': return {
      title: t('collectionlist-copy-2', { name: open }),
      start: t('collectionlist-copy-name', { name: open }),
      lines: [t('collectionlist-the-copy-needs', { size })],
      warning: {
        strong: t('collectionlist-this-copy-can-write-to'),
        text: t('collectionlist-a-write-from-the-copy', { name: open }),
      },
      primary: t('collectionlist-copy-and-open'),
      busy: t('collectionlist-copying'),
    };
    case 'import': return {
      title: t('collectionlist-import-an-account-file-2'),
      start: '',
      lines: [t('collectionlist-studio-makes-a-new-collection')],
      warning: null,
      primary: t('collectionlist-make-and-open'),
      busy: t('collectionlist-making'),
    };
    default: return {
      title: t('collectionlist-new-collection-2'),
      start: '',
      lines: [t('collectionlist-a-new-collection-has-its')],
      warning: null,
      primary: t('collectionlist-make-and-open'),
      busy: t('collectionlist-making'),
    };
  }
}

export const collectionsHint = () => t('collectionlist-each-collection-has-its-own');
export const openingText = () => t('collectionlist-studio-restarts-on-this-collection');
