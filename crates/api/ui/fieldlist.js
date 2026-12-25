// The model of the field list of a search field (ADR 0154, musicindex ADR
// 0118 R-QUERY-7). This module has no Preact and no browser state. The core
// gives the rows and each range in UTF-16 code units, which are the indexes
// of a JavaScript string. This module only puts the text of a row into the
// range that the core gave. It holds no rule of the query text (ADR 0151).

import { t } from './text.js';

const NAME_FIELDS = new Map([
  ['artist:', { route: '/musicindex/artist-names', get source() { return t('fieldlist-artist-on-music-index'); } }],
  ['release:', { route: '/musicindex/release-titles', get source() { return t('fieldlist-release-on-music-index'); } }],
  ['host:', { route: '/musicindex/hosts', get source() { return t('fieldlist-host-name-on-music-index'); } }],
]);

// The time after the last key before Studio asks for names, in milliseconds.
export const NAME_PAUSE = 300;

// The request and source for a name field with a typed prefix. A field error
// sends no request (ADR 0374 item 41).
export function nameRequest(answer) {
  const names = answer?.names;
  const field = NAME_FIELDS.get(names?.field);
  if (!field || !names.prefix || answer.error) return null;
  return { path: `${field.route}?from=${encodeURIComponent(names.prefix)}`, source: field.source };
}

// The rows that the list shows: the rows of the core, then the name rows of
// Music Index. A text field row shows its example in the placeholder style.
// Its selection range comes from the core (musicindex ADR 0118 R-QUERY-11).
export function listRows(answer, names = []) {
  if (!answer) return [];
  const rows = (answer.rows || []).map((row) => {
    if (row.row !== 'field') return { label: row.value, line: row.description || '', insert: row.insert };
    if (row.placeholder) return { label: row.token, line: row.values_text || '', placeholder: row.example, insert: row.insert, select: row.select };
    return { label: row.token, line: [row.values_text, row.example].filter(Boolean).join(' · '), insert: row.insert };
  });
  const request = nameRequest(answer);
  const named = request ? names.map((name) => ({ label: name.name, line: request.source, insert: name.insert })) : [];
  return [...rows, ...named];
}

// The index of the marked row, or null when its place now has a different row.
export function markedRow(rows, mark, current = true) {
  return current && mark && rows[mark.index]?.insert === mark.insert ? mark.index : null;
}

// A row replaces the edit range. Its selection starts at an offset in the insert.
export function applyRow(text, edit, { insert, select }) {
  if (!edit) return null;
  const value = String(text ?? '');
  const cursor = edit.start + insert.length;
  return {
    text: value.slice(0, edit.start) + insert + value.slice(edit.end),
    selection: select
      ? { start: edit.start + select.start, end: edit.start + select.end }
      : { start: cursor, end: cursor },
  };
}

// Keep the query from before the insertion while the field contains the inserted text.
export function searchQuery(text, placeholder) {
  return placeholder?.text === text ? placeholder.query : text;
}

// The result of one key in the field (ADR 0154 items 7 and 8, HitIt ADR 0087
// Decision 3). `open` is true when the list shows rows, and `selected` is the
// index of the selected row or null. `act` is one of:
// - 'move': the selection changes, and the key does nothing else.
// - 'insert': the selected row goes into the text.
// - 'close': the list closes, and the key does nothing else.
// - 'search': Enter runs the search and closes the list.
// - 'pass': the key does what it does with no list.
export function listKey({ open, selected }, key, count) {
  const pass = { open, selected, act: 'pass' };
  if (!open || count === 0) return pass;
  switch (key) {
    case 'ArrowDown':
      return { open, selected: selected === null ? 0 : Math.min(selected + 1, count - 1), act: 'move' };
    case 'ArrowUp':
      if (selected === null) return { open, selected: count - 1, act: 'move' };
      return { open, selected: selected === 0 ? null : selected - 1, act: 'move' };
    case 'Enter':
    case 'Tab':
      if (selected !== null && selected < count) return { open, selected: null, act: 'insert' };
      return key === 'Enter' ? { open: false, selected: null, act: 'search' } : pass;
    case 'Escape':
      return { open: false, selected: null, act: 'close' };
    default:
      return pass;
  }
}

export function submittedSearch(text, placeholder) {
  return placeholder?.text === text ? '' : text.trim();
}
