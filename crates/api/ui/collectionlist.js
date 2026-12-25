// The collections of the desktop app (ADR 0149). This module has no Preact
// and no browser state. The core keeps the list and applies each rule.

import { t } from './text.js';

// The text of the row at the bottom of the left panel, or null. The row shows
// when the list has more than one collection (ADR 0176 item 12).
export function collectionMark(collections) {
  const list = collections || [];
  const open = list.find((c) => c.open);
  return open && list.length > 1 ? `Collection: ${open.name}` : null;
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
  return collection.feeds === 1 ? '1 feed' : `${collection.feeds} feeds`;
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

const GOES = 'the feeds, the drafts, the versions, the people and the vault';

// The words of the sheets of a row (ADR 0176 items 5 to 9). `kind` is
// `rename`, `replace` or `delete`. The sheets of replace and delete give the
// name, the count of feeds and the parts that go, and they offer the export.
export function collectionAction(kind, collection) {
  const name = collection.name;
  const count = feedsText(collection);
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
      title: `Replace “${name}” with a File`,
      start: null,
      lines: [
        `${count ? `${name} holds ${count} now. ` : ''}Studio reads the file first, and a file that is not good changes nothing.`,
        `After a good read, ${GOES} of the file take the place of the current ones. Nothing changes on a file host.`,
        t('collectionlist-the-vault-of-the-file'),
      ],
      primary: t('collectionlist-replace-collection'),
      busy: t('collectionlist-replacing'),
      destructive: true,
      exportFirst: true,
      file: true,
    };
    default: return {
      title: `Delete “${name}”?`,
      start: null,
      lines: [
        `${count ? `${name} holds ${count}. ` : ''}Studio removes ${GOES} from this computer. You cannot get them back.`,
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
export const CLOSED_EXPORT_HINT = 'Open this collection, make a recovery key there, and export it again.';

// The words of a sheet that makes a collection (ADR 0149 items 7 to 11).
// `open` is the name of the open collection, and `size` is the text of the
// size of a copy.
export function collectionSheet(kind, open, size) {
  switch (kind) {
    case 'copy': return {
      title: `Copy ${open}`,
      start: `${open} copy`,
      lines: [`The copy needs ${size} on this computer. It holds the feeds, the drafts, the versions, the people, the library and the vault. It holds no connected app and no queued announcement.`],
      warning: {
        strong: t('collectionlist-this-copy-can-write-to'),
        text: `A write from the copy changes the real feed. The passphrase of the copy is the passphrase of ${open}.`,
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

export const COLLECTIONS_HINT = 'Each collection has its own feeds, library and vault. Only the open collection runs, so a connected app can write only to it. Open restarts Studio.';
export const OPENING_TEXT = 'Studio restarts on this collection…';
