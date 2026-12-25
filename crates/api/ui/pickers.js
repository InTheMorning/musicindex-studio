// The one layout of the sheets that add a value (ADR 0145): the form, the row
// of musicindex under its heading, then the lists that fill the form.

import { html, useState, useRef, useEffect, useLayoutEffect } from './vendor/htm-preact-standalone.module.js';
import { useSheet } from './editor.js';
import { api, ErrorNotice, Field, Icon } from './app.js';
import { LookupRow, PersonArt, useLookup } from './peoplepages.js';
import { foldStartsOpen, lookupGroups, feedWords, FIND_ONE_EMPTY, FIND_WAIT, FIND_ONE_HINT, showFindEmpty } from './people.js';
import { listRows, markedRow, nameRequest, applyRow, searchQuery, submittedSearch, listKey, NAME_PAUSE } from './fieldlist.js';
import { onPageListKey } from './listkeys.js';
import { searchFeedTitle, searchFeedWords } from './addfeeds.js';

// A list of rows that open a page or select a value, with one Tab stop
// (ADR 0172 item 2). A row is a `button.link-row`, or the button of a
// `PickFillRow`. `mode` 'grid' gives the keys of the tiles view (item 3,
// musicindex ADR 0078 R-GRIDKEY-1).
const ROWS = ':scope > button.link-row, :scope > .link-row.static > button.link-row';
export function RowList({ children, className = 'group rows', selector = ROWS, mode = 'list', as = 'div' }) {
  const [current, setCurrent] = useState(0);
  const ref = useRef(null);
  const sync = (node) => {
    ref.current = node;
    if (!node) return;
    const rows = Array.from(node.querySelectorAll(selector));
    const next = rows.length ? Math.min(current, rows.length - 1) : 0;
    if (next !== current) setCurrent((value) => value === next ? value : next);
    rows.forEach((row, index) => { row.tabIndex = index === next ? 0 : -1; });
  };
  useEffect(() => { sync(ref.current); });
  const focus = (event) => {
    const rows = Array.from(event.currentTarget.querySelectorAll(selector));
    const index = rows.indexOf(event.target);
    if (index >= 0) setCurrent((value) => value === index ? value : index);
  };
  const Tag = as;
  return html`<${Tag} class=${className} ref=${sync} onfocusin=${focus}
    onKeyDown=${(event) => onPageListKey(event, current, setCurrent, selector, mode)}>${children}<//>`;
}

// The field list of a search field (ADR 0154, musicindex ADR 0118 R-QUERY-7).
// `id` is the ID of the input, `value` its text and `setValue` sets the text.
// `scope` is 'publisher' for a search of artist and label feeds only. The hook
// gives `input`, the properties of the input, and `list`, the list to show
// under it. Only a typed text that gives a row opens the list. The focus, a
// click and a move of the cursor do not (R-QUERY-7 item 4).
// The list is a floating layer at the field, as on musicindex.org. It does not
// change the height of a sheet, and a sheet does not cut it.
export function useFieldList({ id, value, setValue, scope = null }) {
  const [open, setOpen] = useState(false);
  const [mark, setMark] = useState(null);
  const [cursor, setCursor] = useState(null);
  const [fields, setFields] = useState(null);
  const [names, setNames] = useState(null);
  const [placeholder, setPlaceholder] = useState(null);
  const text = String(value ?? '');
  const at = cursor === null ? text.length : Math.min(cursor, text.length);
  const scopePart = scope ? `&scope=${scope}` : '';
  const fieldPath = open && text ? `/musicindex/fields?q=${encodeURIComponent(text)}&cursor=${at}${scopePart}` : null;
  // The list keeps the last rows until the next answer, so it does not flicker.
  // Their range is for the previous text, so `put` waits for the next answer.
  const answer = fieldPath && fields ? fields.result : null;
  const current = Boolean(answer) && fields.path === fieldPath;
  const waiting = useRef(null);
  const query = searchQuery(text, placeholder);
  // An Escape with no list lets a search field clear its text. That clear is
  // not a typed key, so it does not open the list.
  const escaped = useRef(false);
  useEffect(() => {
    if (!fieldPath) { waiting.current = null; setFields(null); return undefined; }
    let live = true;
    api(fieldPath).then(
      (result) => { if (live) setFields({ path: fieldPath, result }); },
      () => { if (live) setFields(null); },
    );
    return () => { live = false; };
  }, [fieldPath]);
  useEffect(() => {
    if (placeholder && placeholder.text !== text) setPlaceholder(null);
  }, [text, placeholder]);
  // The names come after the pause of the search (R-QUERY-7 item 2).
  const namePath = nameRequest(answer)?.path;
  useEffect(() => {
    if (!current || (names && names.path === namePath)) return undefined;
    setNames(null);
    if (!namePath) return undefined;
    let live = true;
    const timer = setTimeout(() => api(namePath).then(
      (result) => { if (live) setNames({ path: namePath, rows: result.names || [] }); },
      () => {},
    ), NAME_PAUSE);
    return () => { live = false; clearTimeout(timer); };
  }, [namePath, current]);
  const rows = listRows(answer, names && names.path === namePath ? names.rows : []);
  // The selection stays on its row. It ends when a different row takes that place.
  const selected = markedRow(rows, mark);
  const setSelected = (index) => setMark(index === null ? null : { index, insert: rows[index].insert });
  const error = open && answer ? answer.error : null;
  const shows = rows.length > 0 || Boolean(error);
  const place = useListPlace(id, shows);
  const readCursor = (e) => { waiting.current = null; setCursor(e.target.selectionStart); };
  // A move of the cursor clears the selection and reads the rows again (ADR 0154
  // items 6 and 8). With no list to see, rows that come later do not open one.
  // A key that comes up after a typed letter moved nothing since that letter.
  const moveCursor = (e) => {
    if (e.target.selectionStart === at) return;
    if (!shows) setOpen(false);
    setSelected(null);
    readCursor(e);
  };
  const put = (row) => {
    waiting.current = current ? null : { path: fieldPath, insert: row.insert };
    const next = current ? applyRow(text, answer.edit, row) : null;
    if (!next) return;
    const { start, end } = next.selection;
    setPlaceholder(row.select ? { text: next.text, query } : null);
    setValue(next.text);
    setSelected(null);
    setCursor(start);
    requestAnimationFrame(() => {
      const field = document.getElementById(id);
      if (field?.value === next.text) { field.focus(); field.setSelectionRange(start, end); }
    });
  };
  // A row that the person selected before the answer goes in with the answer.
  useEffect(() => {
    if (!current || !waiting.current) return;
    const { path, insert } = waiting.current;
    const row = path === fieldPath && rows.find((one) => one.insert === insert);
    // A name row can still come with the names of the current text.
    if (!row && namePath && names?.path !== namePath) return;
    waiting.current = null;
    if (row) put(row);
  }, [current, fieldPath, names]);
  const listId = `${id}-list`;
  // The list scrolls to the selected row, because a list with rows of 44 px can
  // have rows out of view.
  useEffect(() => {
    if (shows && selected !== null) document.getElementById(`${listId}-${selected}`)?.scrollIntoView({ block: 'nearest' });
  }, [shows, selected, listId]);
  const input = {
    role: 'combobox',
    autocomplete: 'off',
    'aria-autocomplete': 'list',
    'aria-expanded': shows ? 'true' : 'false',
    'aria-controls': shows ? listId : undefined,
    'aria-activedescendant': shows && selected !== null ? `${listId}-${selected}` : undefined,
    onInput: (e) => {
      setPlaceholder(null);
      setValue(e.target.value);
      if (!escaped.current) setOpen(true);
      escaped.current = false;
      setSelected(null);
      readCursor(e);
    },
    onClick: moveCursor,
    onKeyUp: (e) => {
      if (['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(e.key)) moveCursor(e);
    },
    onKeyDown: (e) => {
      // Escape closes a list with rows or with an error row, and nothing else.
      // With no list, Escape keeps its action: a search field clears its text,
      // and then the sheet closes.
      escaped.current = e.key === 'Escape' && !shows;
      if (e.key === 'Escape') {
        if (!shows) { setOpen(false); return; }
        e.preventDefault();
        e.stopPropagation();
        setOpen(false);
        setSelected(null);
        return;
      }
      const next = listKey({ open: shows && rows.length > 0, selected }, e.key, rows.length);
      if (next.act === 'search') {
        setOpen(false);
        setSelected(null);
        return;
      }
      if (next.act === 'pass') {
        // Enter runs the search, so rows that come later do not open the list.
        if (e.key === 'Enter') setOpen(false);
        return;
      }
      e.preventDefault();
      e.stopPropagation();
      if (next.act === 'insert') put(rows[selected]);
      setSelected(next.selected);
    },
    onBlur: () => { setOpen(false); setSelected(null); },
  };
  // A row takes no focus, so the field keeps the focus and the cursor.
  const list = shows && html`<div class="field-list" style=${place} onMouseDown=${(e) => e.preventDefault()}>
    <ul id=${listId} role="listbox" aria-label="Search fields">
      ${error && html`<li class="field-list-note" role="option" aria-disabled="true" aria-selected="false">${error}</li>`}
      ${rows.map((row, i) => html`<li id=${`${listId}-${i}`} key=${`${row.label}-${i}`} role="option"
        aria-selected=${i === selected ? 'true' : 'false'} onClick=${() => put(row)}>
        <span class="label">${row.label}</span>${(row.line || row.placeholder) && html`<span class="summary">${row.line}${row.line && row.placeholder && ' · '}${row.placeholder && html`<span class="field-placeholder">${row.placeholder}</span>`}</span>`}</li>`)}
    </ul>
  </div>`;
  // A placeholder in the field also counts as open: Studio did not search for it,
  // so no text can say that Music Index has no such feed.
  return { input, list, open: shows || placeholder?.text === text, query, submission: submittedSearch(text, placeholder) };
}

// The place of the floating field list of the input `id`, while `shows` is
// true. The list opens under the field. When the window has less than
// LIST_ROOM px under the field and more space above it, the list opens above.
// The place changes after each render, a change of the window, a scroll and a
// change of the size of the sheet or the page around the field.
const LIST_ROOM = 200;
const LIST_GAP = 4;
const LIST_EDGE = 16;
function listPlace(id) {
  const field = document.getElementById(id);
  if (!field) return null;
  const box = field.getBoundingClientRect();
  const below = window.innerHeight - box.bottom - LIST_GAP - LIST_EDGE;
  const above = box.top - LIST_GAP - LIST_EDGE;
  const up = below < LIST_ROOM && above > below;
  return {
    left: `${box.left}px`,
    width: `${box.width}px`,
    maxHeight: `${Math.max(up ? above : below, 0)}px`,
    ...(up ? { bottom: `${window.innerHeight - box.top + LIST_GAP}px` } : { top: `${box.bottom + LIST_GAP}px` }),
  };
}

function useListPlace(id, shows) {
  const [place, setPlace] = useState(null);
  const last = useRef('null');
  const measure = useRef(null);
  measure.current = () => {
    const next = shows ? listPlace(id) : null;
    const key = JSON.stringify(next);
    if (key !== last.current) { last.current = key; setPlace(next); }
  };
  useLayoutEffect(() => measure.current());
  useEffect(() => {
    if (!shows) return undefined;
    const run = () => measure.current();
    const field = document.getElementById(id);
    const sizes = new ResizeObserver(run);
    sizes.observe((field && field.closest('dialog')) || document.body);
    window.addEventListener('resize', run);
    window.addEventListener('scroll', run, true);
    return () => { sizes.disconnect(); window.removeEventListener('resize', run); window.removeEventListener('scroll', run, true); };
  }, [id, shows]);
  return place;
}

// The folds that the user opened or closed, by `id`, for this visit. A fold keeps
// its state after the user opens a page from it and comes back.
const foldStates = new Map();

// A list that folds, with its count. A long list starts closed, unless `startOpen`
// says different. With `forceOpen`, it stays open, for a search of its rows.
export function PickFold({ id, title, note, lead, rows, startOpen = foldStartsOpen(rows.length), forceOpen = false, onClick, selector = ROWS, showCount = true }) {
  const open = forceOpen || (foldStates.has(id) ? foldStates.get(id) : startOpen);
  const remember = (e) => { if (id && !forceOpen) foldStates.set(id, e.currentTarget.open); };
  return html`<details class="disclosure pick-fold" open=${open} onClick=${onClick} onToggle=${remember}>
    <summary><span class="pick-fold-title">${title}</span>${showCount && html`<span class="pick-fold-count">${rows.length}</span>`}</summary>
    ${note && html`<p class="note">${note}</p>`}
    ${lead}
    <${RowList} selector=${selector}>${rows}<//>
  </details>`;
}

// `fields` is the content of the form. With no `fields`, as in an open credit
// (ADR 0169 item 1), the layout has no pinned section. `musicindex` gives the
// title, the summary and `onOpen` of its row, and an optional `note` below the
// row. Each entry of `lists` has a
// title and rows. `lead` is a section before the form, as the parent card of a
// new release (ADR 0261 item 9). With `musicindexFirst`, the row of Music Index
// comes before the form (ADR 0261 item 11).
export function PickerLayout({ id, onSubmit, fields, notice, musicindex, lists, lead, musicindexFirst = false }) {
  const form = useRef(null);
  // A selection fills the form, so the form must be in view. At narrow width it
  // scrolls with the list.
  const showForm = (e) => {
    if (form.current && e.target.closest('button.link-row:not(:disabled)')) form.current.scrollIntoView({ block: 'nearest' });
  };
  const indexSection = html`<section class="page-section"><h2>From Music Index</h2>
      <div class="group rows"><button class="link-row" type="button" onClick=${musicindex.onOpen}>
        <${Icon} name="search" />
        <span class="text"><span class="label">${musicindex.title}</span>
          <span class="summary">${musicindex.summary}</span></span>
        <span class="go" aria-hidden="true">›</span></button></div>
      ${musicindex.note && html`<p class="hint" role="status">${musicindex.note}</p>`}</section>`;
  return html`<form class="body" id=${id} onSubmit=${onSubmit}>
    ${lead}
    ${musicindexFirst && indexSection}
    ${fields && html`<section class="page-section pinned-form" ref=${form}>${fields}</section>`}
    ${notice}
    ${!musicindexFirst && indexSection}
    ${lists.filter((list) => list.rows.length > 0).map((list) => html`<${PickFold} key=${list.title} title=${list.title} rows=${list.rows} onClick=${showForm} />`)}
  </form>`;
}

// The tag of a value that is already there (ADR 0146 item 3).
export function TakenTag({ text = 'Already in this list' }) {
  return html`<span class="taken-tag"><${Icon} name="check" />${text}</span>`;
}

// A row of a list that fills the form. `after` is a control beside the row. A
// row that the list has already keeps its content and has a tag.
export function PickFillRow({ title, line, lead, after, taken, selected, onSelect }) {
  const body = html`${lead}<span class="text"><span class="pick-name"><span class="label">${title}</span>${taken && html`<${TakenTag} />`}</span>
        <span class="summary">${line}</span></span>`;
  // A row with no selection is not a button: its action is in `after`.
  return html`<div class=${taken ? 'link-row static pick-fill pick-taken' : 'link-row static pick-fill'}>
    ${onSelect
      ? html`<button class="link-row" type="button" aria-disabled=${taken ? 'true' : undefined} aria-current=${selected ? 'true' : undefined} onClick=${taken ? undefined : onSelect}>${body}</button>`
      : html`<div class="link-row static">${body}</div>`}${after}</div>`;
}

// The results of the one search (ADR 0145 item 3): the artist and label feeds,
// then the other feeds. `onPick` gets the row, and for a row of the other feeds
// it gets `true` as its second argument. `listOpen` is true while the field
// list of the search field is open. `markOf` gives the mark of a feed row, or
// null (ADR 0297 items 6 and 7).
export function SearchResults({ query, search, listOpen, disabled, onPick, markOf = () => null, feedDisabled = () => false, renderFeed = null, selection = null, noun = 'Feed', emptyText = FIND_ONE_EMPTY }) {
  const words = feedWords(noun);
  const { rows, feeds, note, error } = search;
  const searching = query.trim() !== '';
  return html`<${ErrorNotice} error=${error} />
    ${searching && rows === null && html`<p class="empty" role="status">${FIND_WAIT}</p>`}
    ${note && html`<p class="hint" role="status">${note.message}</p>`}
    ${feeds.length === 0 && !note && showFindEmpty({ ...search, query, listOpen }) && html`<p class="empty">${emptyText}</p>`}
    ${rows !== null && lookupGroups(rows).map((group) => html`<section class="page-section" key=${group.level}>
      <h2>${group.heading}</h2><p class="hint">${group.note}</p>
      <${RowList}>${group.rows.map((row) => html`<${LookupRow} key=${row.feed_guid} row=${row} onClick=${() => onPick(row, false)} />`)}<//>
    </section>`)}
    ${selection && feeds.length > 0 && html`<fieldset class="choices"><legend>${selection.legend}</legend>
      ${feeds.map((row) => html`<label class="link-row use-row" key=${row.feed_guid}>
        <input type="checkbox" checked=${selection.selected.includes(row.feed_guid)}
          onChange=${() => selection.toggle(row.feed_guid)} />
        <${FeedSearchContent} row=${row} summary=${searchFeedWords(row).line} />
      </label>`)}
    </fieldset>`}
    ${!selection && feeds.length > 0 && html`<section class="page-section"><h2>${words.group}</h2>
      <${RowList} selector=${renderFeed ? ':scope > div > button.link-row' : undefined}>${feeds.map((h) => {
        if (renderFeed) return renderFeed(h);
        const unavailable = feedDisabled(h);
        const summary = [searchFeedWords(h).line, markOf(h)].filter(Boolean).join(' · ');
        return html`<button class="link-row" type="button" key=${h.feed_guid} aria-disabled=${disabled || unavailable ? 'true' : undefined}
        onClick=${disabled || unavailable ? undefined : () => onPick(h, true)}>
        <${FeedSearchContent} row=${h} summary=${summary} />
        ${!unavailable && html`<span class="go" aria-hidden="true">›</span>`}
      </button>`;
      })}<//></section>`}`;
}

function FeedSearchContent({ row, summary }) {
  const { title, address } = searchFeedTitle(row);
  return html`<${PersonArt} person=${{ img: row.image_url, name: row.title || '' }} />
    <span class="text"><span class="label" data-fit-allow-break>${title}</span>
      ${address && html`<span class="summary mono" data-fit-allow-break>${address}</span>`}
      ${summary && html`<span class="summary" data-fit-allow-break><span class="dot feed" aria-hidden="true"></span>${summary}</span>`}</span>`;
}

// The sheet "Find on musicindex": one selection fills the form (ADR 0145 item 3).
// `choices` turns the values of a feed into the choices of that feed, each with
// `values`. With many choices, the sheet asks for one of them. With `credits`,
// the values also hold the credits of the feed and its tracks (ADR 0146 item 8).
export function FindOneSheet({ open, title, start, choices, empty, credits = false, onPick, onClose }) {
  const ref = useSheet(open);
  return html`<dialog ref=${ref} class="sheet search-sheet" aria-labelledby="find-one-title" onClose=${onClose}>
    ${open && html`<${FindOneForm} title=${title} start=${start} choices=${choices} empty=${empty} credits=${credits} onCancel=${() => ref.current.close()}
      onPick=${(values) => { onPick(values); ref.current.close(); }} />`}
  </dialog>`;
}

function FindOneForm({ title, start, choices, empty, credits, onPick, onCancel }) {
  const [query, setQuery] = useState(start || '');
  const fields = useFieldList({ id: 'find-one-query', value: query, setValue: setQuery });
  const search = useLookup(fields.query, '/musicindex/search');
  const [options, setOptions] = useState(null);
  const [problem, setProblem] = useState(null);
  const [none, setNone] = useState(false);
  const open = async (row, isFeed) => {
    setProblem(null);
    setNone(false);
    try {
      const list = choices(await api(`/musicindex/values/${encodeURIComponent(row.feed_guid)}${credits ? '?credits=true' : ''}`), isFeed ? row : null, row);
      if (list.length === 1) onPick(list[0].values);
      else if (list.length === 0) setNone(true);
      else setOptions(list);
    } catch (e) {
      setProblem(e);
    }
  };
  return html`<header><h2 id="find-one-title">${title}</h2></header>
    <div class="body">
      ${options === null && html`<section class="page-section pinned-form"><div class="group rows"><${Field} id="find-one-query" label="Name" type="search" value=${query}
        ...${fields.input}>${fields.list}<//></div>
      <p class="hint">${FIND_ONE_HINT}</p></section>`}
      <${ErrorNotice} error=${problem} />
      ${none && html`<p class="hint" role="status">${empty}</p>`}
      ${options === null && html`<${SearchResults} query=${fields.query} search=${search} listOpen=${fields.open} onPick=${open} />`}
      ${options !== null && html`<div class="group rows">${options.map((option) => html`<button class="link-row" type="button" key=${option.id} onClick=${() => onPick(option.values)}>
        <span class="text"><span class="label">${option.title}</span><span class="summary">${option.line}</span></span></button>`)}</div>`}
    </div>
    <footer>${options !== null && html`<button class="button" type="button" onClick=${() => setOptions(null)}>Back</button>`}
      <button class="button" type="button" onClick=${onCancel}>Cancel</button></footer>`;
}
