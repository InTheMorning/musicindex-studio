// The model of the lines in a review (ADR 0114 items 8 to 12, ADR 0042). It
// has no Preact and no browser state. The core gives the lines and their
// parts. This module only chooses which rows to show. It also puts the field
// changes of the core into words (ADR 0114 items 1 to 5). The words, the
// profile names and the warning are display aids (ADR 0065).

import { shortKey } from './nostrkey.js';
import { guidChangeView } from './feedcheck.js';
import { feedFieldTab, trackFieldTab } from './pages.js';
import { entryFeed, pageTabs, roleWord, isPodcast, itemFieldTarget } from './shell.js';
import { displayDateTime } from './datetime.js';
import { profileName, keyWarning, openLabel } from './people.js';
import { percentages, percentText, isFee, recipientLabel, WALLET_TYPES, NODE_ADDRESS } from './recipients.js';
import { groupName, roleName } from './roles.js';
import { t } from './text.js';

const rowText = (row) => row.parts.map((part) => part.text).join('');

// The core gives each path that keeps its address (ADR 0351 item 13).
export function audioReplacementRows(paths = []) {
  return paths.map((path) => ({
    level: t('review-warning'),
    title: t('review-replaces-the-audio-file-at', { path }),
    text: t('review-apps-and-caches-can-play'),
  }));
}

export const VIEWS = ['simplified', 'detailed'];
export const VIEW_LABELS = { get simplified() { return t('review-simplified'); }, get detailed() { return t('review-detailed'); } };
export const VIEW_HINTS = {
  get simplified() { return t('review-what-changes-in-words-with'); },
  get detailed() { return t('review-the-changed-lines-of-the'); },
};
export const fullFileHint = () => t('review-the-full-xml-of-the');
export const CONTEXT_LINES = 3;

// The notice for a generator from another tool (ADR 0291 item 16).
export function replacedGeneratorNotice(text) {
  return typeof text === 'string' && text.length > 0
    ? t('review-studio-replaces-the-generator', { text })
    : null;
}

// The stream check rows that Review shows for changed live items (ADR 0187).
export function streamProblemRows(problems, liveItems = []) {
  return (problems || []).map((problem) => {
    const live = liveItems.find((entry) => entry.item && entry.item.guid === problem.guid);
    const refusal = problem.level === 'refusal';
    return {
      ...problem,
      title: live && live.item.title || t('review-untitled-show'),
      button: refusal && problem.server_type_label && problem.server_type ? t('review-use', { type: problem.server_type_label }) : null,
      blocksWrite: refusal,
    };
  });
}

// A stored value that is not a view gives the default view.
export function normalizeView(value) {
  return VIEWS.includes(value) ? value : 'simplified';
}

const hasChange = (line) => line.parts.some((part) => part.changed);

// The rows of the lines. `kind` is "same", "add" or "remove". `sign` is the
// sign of the row.
export function shownLines(lines) {
  return lines.map((line) => {
    if (line.kind === 'same') return { kind: 'same', sign: ' ', parts: line.parts, new: line.new };
    return line.kind === 'added'
      ? { kind: 'add', sign: '+', parts: line.parts, new: line.new }
      : { kind: 'remove', sign: '−', parts: line.parts, new: line.new };
  });
}

// ---- Local time (ADR 0114 items 14 and 15). A display aid: the file keeps
// its text (ADR 0065). ----

const TIME_KEYS = new Set(['pub_date', 'pub_date_time', 'last_build_date', 'start', 'end']);
const TIME_LINE = /<(?:pubDate|lastBuildDate)>([^<]+)<|\b(?:start|end)=\x22([^\x22]+)\x22/g;
const LIVE_LINE = /<podcast:liveItem\b/;

// A time of a feed in the local time of the browser, or null when the text is
// not a time. `zone` is for the tests.
export function localTime(text, zone) {
  const time = Date.parse(text);
  if (Number.isNaN(time)) return null;
  return displayDateTime(time, undefined, { seconds: true, zone });
}

// The times of one line or of one live item as one range.
const timeRange = (times) => times.reduce((start, end) => t('review-time-range', { start, end }));

// The present parts of a live item that Review names when it is added or removed.
export function liveParts(value, zone) {
  if (!value || typeof value !== 'object') return [];
  const parts = [];
  if (typeof value.status === 'string' && value.status) parts.push(value.status);
  const times = ['start', 'end']
    .filter((key) => typeof value[key] === 'string' && value[key])
    .map((key) => localTime(value[key], zone) ?? value[key]);
  if (times.length) parts.push(timeRange(times));
  return parts;
}

// The text below a changed line with a time, or null. A `start` or an `end`
// is a time only in a live item.
export function localTimeNote(row, zone) {
  if (row.kind === 'same') return null;
  const text = rowText(row);
  const times = [...text.matchAll(TIME_LINE)]
    .filter((match) => match[1] || LIVE_LINE.test(text))
    .map((match) => localTime(match[1] || match[2], zone))
    .filter(Boolean);
  return times.length > 0 ? t('review-local-time', { time: timeRange(times) }) : null;
}

// The rows with the context around each changed row. With `whole`, each row
// shows. Each run of other rows is one segment `{ hidden: true, id, count,
// rows }`, where `id` is the index of its first row. A shown row is a
// segment `{ hidden: false, row }`.
export function runs(rows, whole) {
  const visible = rows.map(() => Boolean(whole));
  if (!whole) {
    rows.forEach((row, index) => {
      if (row.kind === 'same') return;
      const from = Math.max(0, index - CONTEXT_LINES);
      const to = Math.min(rows.length - 1, index + CONTEXT_LINES);
      for (let i = from; i <= to; i += 1) visible[i] = true;
    });
  }
  const segments = [];
  let start = -1;
  const close = (end) => {
    if (start < 0) return;
    segments.push({ hidden: true, id: start, count: end - start, rows: rows.slice(start, end) });
    start = -1;
  };
  rows.forEach((row, index) => {
    if (visible[index]) {
      close(index);
      segments.push({ hidden: false, row });
    } else if (start < 0) {
      start = index;
    }
  });
  close(rows.length);
  return segments;
}


// The number of leading spaces that each row has. A tab counts as one space.
// An empty row does not count.
export function commonIndent(rows) {
  let least = null;
  rows.forEach((row) => {
    const text = rowText(row);
    if (text.trim() === '') return;
    const indent = text.length - text.replace(/^[ \t]+/, '').length;
    least = least === null ? indent : Math.min(least, indent);
  });
  return least ?? 0;
}

// The parts of a row without its first `count` characters. The text of the
// parts is not changed in any other way.
export function stripIndent(parts, count) {
  let left = count;
  const out = [];
  parts.forEach((part) => {
    if (left <= 0) {
      out.push(part);
      return;
    }
    const cut = Math.min(left, part.text.length);
    left -= cut;
    if (cut < part.text.length) out.push({ ...part, text: part.text.slice(cut) });
  });
  return out;
}

export function moreLabel(count) {
  return t('review-show-more-lines', { count });
}

// ---- What changes (ADR 0114 items 1 to 5, task 077c) ----

// The word of a key of the serialized model, in the words of the editor. A
// key with no word shows as it is.
export const keyWord = (key, kind = 'track') => (key ? t('review-key-word', { key, kind }) : key);
// The same word in the middle of a sentence.
const keyWordInSentence = (key, kind) => t('review-key-word-in-sentence', { key, kind });

// The path of a live item starts with `item.`, and the words drop that
// prefix. A number in a path is a position and has no word.
function pathKeys(path) {
  const keys = String(path || '').split('.').filter((p) => p !== '' && !/^\d+$/.test(p));
  if (keys[0] === 'item' && keys.length > 1) keys.shift();
  return keys;
}

export const pathWord = (path, kind) => pathKeys(path).map((key) => keyWord(key, kind)).join(' · ');
// Only the first word of a path uses `keyWordInSentence`.
export const pathWordInSentence = (path, kind) => pathKeys(path)
  .map((key, i) => (i ? keyWord(key, kind) : keyWordInSentence(key, kind))).join(' · ');

const lastKey = (path) => String(path || '').split('.').pop();

const labelValue = (label, value) => t('review-label-value', { label, value });
// A name or a title, then a role or a short key.
const withDetail = (text, detail) => t('review-text-and-detail', { text, detail });
// A label or a text of a row that adds or removes something.
const changeWith = (op, value) => t('review-change-with-value', { op, value });
const shareAmount = (entry) => t('review-share', { split: String(entry.split ?? '—') });

// The keys of the changes of a field view, for `useProfiles`.
export function changeKeys(groups) {
  const keys = [];
  (groups || []).forEach((g) => g.changes.forEach((c) => {
    if (lastKey(c.path) !== 'npub') return;
    [c.old, c.new].forEach((v) => { if (typeof v === 'string' && v) keys.push(v); });
  }));
  return keys;
}

// A brought file has a placeholder address until its upload (ADR 0293
// item 14). Review names the file and not the placeholder.
export function pendingText(text) {
  if (typeof text !== 'string' || !text.startsWith('pending:')) return text;
  const name = text.split('/').pop() || text.slice('pending:'.length);
  return t('review-at-its-address', { name });
}

// A short word for an object that a change adds or removes.
function brief(value) {
  if (typeof value === 'string') return pendingText(value);
  if (!value || typeof value !== 'object') return '';
  for (const key of ['name', 'title', 'url', 'address', 'role', 'guid']) {
    if (typeof value[key] === 'string' && value[key]) return key === 'role' ? roleName(value.role, value.group) : pendingText(value[key]);
  }
  return '';
}

// The text of a value. A key shows its profile name and its short key.
// `group` is the group of the credit of a role.
export function valueText(value, path, profiles, short = false, group = null) {
  if (value === null || value === undefined || value === '') return t('review-none');
  if (lastKey(path) === 'npub' && typeof value === 'string') {
    const name = profileName(value, profiles);
    if (short) return name || shortKey(value);
    return name ? withDetail(name, shortKey(value)) : shortKey(value);
  }
  // A node address shows as a short key, as in an added recipient. The view
  // "Detailed" shows it in full (UI finding 150).
  if (lastKey(path) === 'address' && NODE_ADDRESS.test(value)) return shortKey(value);
  if (lastKey(path) === 'recipient_type') return typeWord(value);
  if (lastKey(path) === 'role') return roleName(value, group);
  if (lastKey(path) === 'group') return groupName(value);
  if (typeof value === 'object') return brief(value) || JSON.stringify(value);
  if (TIME_KEYS.has(lastKey(path))) return localTime(String(value)) ?? String(value);
  return pendingText(String(value));
}

// A placeholder GUID of a feed with no public address (ADR 0122 item 5).
// The Simplified view does not show it (task 182).
const isPlaceholder = (path, value) => ['podcast_guid', 'feed_guid'].includes(lastKey(path))
  && typeof value === 'string' && value.startsWith('pending-');

// A payment block and a recipient, found by the form of the value. The core
// gives the payment lists the kinds `list` and `track`, so the group name is
// not sufficient.
const isBlock = (value) => Boolean(value) && typeof value === 'object' && Array.isArray(value.recipients) && 'method' in value;
const isRecipient = (value) => Boolean(value) && typeof value === 'object' && 'recipient_type' in value;
const typeWord = (type) => (WALLET_TYPES.find(([key]) => key === type) || [null, type || ''])[1];

// The address, the type and the amount of a recipient, as on the Value
// Routes page: a node address shows as a short key.
function recipientText(recipient, amount) {
  const address = !recipient.address ? t('review-no-address')
    : recipient.recipient_type === 'node' ? shortKey(recipient.address) : recipient.address;
  const fee = isFee(recipient) ? 'yes' : 'no';
  return t('review-recipient', { address, type: typeWord(recipient.recipient_type), amount, fee });
}

// The rows of one change. A change that adds or removes a payment block with
// recipients gives one row for each recipient, with its percentage (task 182).
// The title is the title of the row on the Payments page.
function rowsOf(group, change, profiles) {
  const value = change.op === 'added' ? change.new : change.op === 'removed' ? change.old : null;
  if (!isBlock(value) || value.recipients.length === 0) return [changeRow(group, change, profiles)];
  const percent = percentages(value.recipients);
  return value.recipients.map((recipient, i) => ({
    label: changeWith(change.op, recipientLabel(recipient) || t('review-no-name')),
    text: recipientText(recipient, percentText(percent[i])),
    warning: null,
  }));
}

// The name of the entry of a change. The core gives `credit_group` when the
// entry is the role of a credit.
const entryName = (change) => (typeof change.credit_group === 'string' ? roleName(change.entry, change.credit_group) : change.entry);

// The word of the entry of a change. A credit outside a group of its own
// name gives its name and its role, for example "DuhLaurien · vocalist" in a
// track. A credits group already names the person in its heading.
function entryWord(group, change) {
  if (group.kind !== 'credits' && change.name && change.entry) return `${change.name} · ${entryName(change)}`;
  return entryName(change) || null;
}

// The shown text of the old value and of the new value of a change.
const changeTexts = (change, path, profiles) => ({
  old: isPlaceholder(path, change.old) ? t('review-none') : valueText(change.old, path, profiles, false, change.old_credit_group ?? change.credit_group),
  new: valueText(change.new, path, profiles, false, change.credit_group),
});
// Two forms of one role or one group have one name. The page then shows the
// text of the feed, so that the user sees the change.
const oneName = (change, path, texts) => ['role', 'group'].includes(lastKey(path)) && texts.old === texts.new
  && Boolean(change.old) && Boolean(change.new);

// The row of one change: its label, its text and its warning or null.
export function changeRow(group, change, profiles, zone) {
  const field = group.kind === 'field';
  const word = pathWord(change.path, group.kind);
  const label = field ? keyWord(group.name) : (entryWord(group, change) || word || keyWord(group.name) || t('review-entry'));
  const lead = field ? word : (change.entry ? word : '');
  // A scalar field of the channel has an empty path, and the group names it.
  const valuePath = field && !change.path ? group.name : change.path;
  let text;
  if (change.op === 'changed') {
    const texts = changeTexts(change, valuePath, profiles);
    text = isPlaceholder(valuePath, change.new)
      ? t('review-set-when-the-feed-has')
      : t('review-old-and-new', oneName(change, valuePath, texts) ? { old: change.old, new: change.new } : texts);
  } else {
    const verb = change.op === 'added' ? t('review-added') : t('review-removed');
    const value = change.op === 'added' ? change.new : change.old;
    const isWholeLiveItem = group.kind === 'live' && !change.entry && !change.path;
    const parts = isWholeLiveItem ? liveParts(value, zone) : [];
    const shown = brief(value);
    const subcategory = group.name === 'categories'
      ? value?.subcategory?.text ?? (change.path === 'subcategory' ? value?.text : null)
      : null;
    text = isRecipient(value) ? changeWith(change.op, recipientText(value, shareAmount(value)))
      : parts.length
      ? changeWith(change.op, parts.join(', '))
      : subcategory
      ? changeWith(change.op, subcategory)
      : shown && !change.entry && !isWholeLiveItem ? changeWith(change.op, shown) : verb;
  }
  if (lead) text = labelValue(lead, text);
  let warning = null;
  if (lastKey(change.path) === 'npub' && typeof change.new === 'string') {
    const who = change.name || (group.kind === 'credits' ? group.name : null);
    if (who) warning = keyWarning(change.new, profiles, who);
  }
  return { label, text, warning };
}

export function groupLabel(group) {
  switch (group.kind) {
    case 'field': return null;
    case 'credits': return t('review-credits-of', { name: group.name });
    case 'episode': return group.name
      ? t('review-episode-title', { title: group.name })
      : t('review-track-word', { kind: group.kind });
    case 'track': return t('review-track-number', { position: String(group.position) });
    case 'live': return t('review-live-item');
    default: return keyWord(group.name);
  }
}

// Each set has more than two changes of one path with one new value (ADR 0246
// item 4). One role with two shown names is two values.
function cluster(group) {
  const sets = new Map();
  group.changes.forEach((c, i) => {
    if (c.op !== 'changed' || c.path === '') return;
    const name = lastKey(c.path) === 'role' ? roleName(c.new, c.credit_group) : null;
    const id = `${c.path}\u0000${JSON.stringify([c.new, name])}`;
    if (!sets.has(id)) sets.set(id, []);
    sets.get(id).push(i);
  });
  return [...sets.values()].filter((indexes) => indexes.length > 2);
}

export function podcastChoiceLabel(options, value) {
  return options.find(([key]) => key === value)?.[1]
    ?? (options.some(([, name]) => name === value) ? t('podcast-value-from-feed', { value }) : value);
}

function podcastWords(choices) {
  const categories = choices?.categories || [];
  const options = categories.map(({ category }) => category);
  const nestedOptions = new Map(categories.map(({ category, subcategories }) => [category[0], subcategories]));
  const subcategory = (value, category) => podcastChoiceLabel(nestedOptions.get(category) || [], value);
  return {
    category: (value) => podcastChoiceLabel(options, value),
    subcategory,
    type: (value) => podcastChoiceLabel(choices?.show_types || [], value),
    nested: (value) => value?.subcategory
      ? { ...value, subcategory: { text: subcategory(value.subcategory.text, value.text) } }
      : value,
  };
}

function shownPodcastGroup(group, words) {
  if (group.name === 'itunes_type') {
    return { ...group, changes: group.changes.map((change) => ({
      ...change, old: words.type(change.old), new: words.type(change.new),
    })) };
  }
  if (group.name !== 'categories') return group;
  const renamed = new Map(group.changes.filter(({ path }) => path === 'text')
    .map(({ entry_index, old }) => [entry_index, old]));
  return { ...group, changes: group.changes.map((change) => {
    const shown = change.path === 'subcategory.text' ? words.subcategory
      : change.path === 'subcategory' ? (value, category) => value && { text: words.subcategory(value.text, category) }
      : change.path === 'text' ? words.category : words.nested;
    const oldCategory = renamed.has(change.entry_index) ? renamed.get(change.entry_index) : change.entry;
    return { ...change, entry: words.category(change.entry), old: shown(change.old, oldCategory), new: shown(change.new, change.entry) };
  }) };
}

// The rows of the field view: one object for each group, with `label` (or
// null), `summaries`, `summary` (the first one, or null), `rows`, `more` (or
// null) and `fold` (or null). `more` is the collapsed line `{ summary, rows }`
// of a set with more than one old value (ADR 0114 item 2). `fold` is
// `{ summary, names }` for the equal sets (ADR 0246 item 4).
export function fieldRows(groups, profiles, choices = null) {
  const words = choices ? podcastWords(choices) : null;
  return (groups || []).map((source) => {
    const group = words ? shownPodcastGroup(source, words) : source;
    const label = groupLabel(group);
    const rowsFor = (change) => rowsOf(group, change, profiles);
    const sets = cluster(group);
    const equalSets = sets.filter((indexes) => indexes.every((i) =>
      JSON.stringify(group.changes[i].old) === JSON.stringify(group.changes[indexes[0]].old)));
    const noun = group.kind === 'credits' ? 'credits' : 'entries';
    const summaryFor = (indexes) => {
      const change = group.changes[indexes[0]];
      const values = { count: indexes.length, noun, word: pathWordInSentence(change.path, group.kind) };
      const forms = indexes.map((i) => group.changes[i]).some((c) => oneName(c, c.path, changeTexts(c, c.path, profiles)));
      return change.new === null || change.new === undefined || change.new === ''
        ? t('review-entries-lose-the', values)
        : t('review-entries-get-the', { ...values, value: forms ? change.new : valueText(change.new, change.path, profiles, true, change.credit_group) });
    };
    const otherSet = sets
      .filter((indexes) => !equalSets.includes(indexes))
      .reduce((best, indexes) => !best || indexes.length > best.length ? indexes : best, null);
    if (equalSets.length === 0 && !otherSet) {
      const rows = group.changes.flatMap(rowsFor);
      // A heading with no summary above rows with the same label is a row
      // with no text. The rows then show without the heading.
      const heading = rows.every((row) => row.label === label) ? null : label;
      return { label: heading, summary: null, more: null, rows };
    }
    const summaries = [...equalSets.map(summaryFor), ...(otherSet ? [summaryFor(otherSet)] : [])];
    const covered = new Set([...equalSets.flat(), ...(otherSet || [])]);
    const rows = [];
    if (otherSet) rows.push(...otherSet.slice(0, 2).flatMap((i) => rowsFor(group.changes[i])));
    group.changes.forEach((change, i) => {
      if (!covered.has(i)) rows.push(...rowsFor(change));
      else if (equalSets.some((set) => set.includes(i))) {
        rows.push(...rowsFor(change).filter((row) => row.warning));
      }
    });
    const names = [];
    const seen = new Set();
    equalSets.flat().sort((a, b) => a - b).forEach((i) => {
      const change = group.changes[i];
      const identity = change.entry_index !== undefined && change.entry_index !== null
        ? `index:${change.entry_index}`
        : change.entry ? `entry:${change.entry}` : `change:${i}`;
      if (!seen.has(identity)) {
        seen.add(identity);
        names.push(entryWord(group, change) || t('review-entry-number', { number: String(names.length + 1) }));
      }
    });
    // The collapsed line of ADR 0114 item 2 for the set with more than one old value.
    let more = null;
    if (otherSet && otherSet.length > 2) {
      const rest = otherSet.slice(2).map((i) => group.changes[i]);
      const restNames = rest.map(entryName).filter(Boolean);
      const count = t('review-more-entries', { count: rest.length, noun });
      more = {
        summary: restNames.length === rest.length ? labelValue(count, restNames.join(', ')) : count,
        rows: rest.flatMap(rowsFor),
      };
    }
    const summarized = [...equalSets.flat(), ...(otherSet || [])];
    return {
      label, summaries, summary: summaries[0] || null, rows, more,
      fold: equalSets.length ? { summary: t('review-show-the-entries', { count: names.length, noun }), names } : null,
    };
  });
}

// The guard row of ADR 0114 item 4, or null with no uncovered change.
export function guardRow(uncovered) {
  if (!uncovered || uncovered < 1) return null;
  return {
    title: t('review-more-changes-in-the-xml', { count: uncovered }),
    text: t('review-the-list-hides-changes', { count: uncovered }),
  };
}

export const sameDraftText = () => t('review-the-draft-is-the-same');

// True when a write of the diff does something on the file host.
export function diffHasWork(diff) {
  return Boolean(diff) && (diff.changed || diff.operations.length > 0 || diff.blocked.length > 0 || Boolean(diff.feed_move));
}

// ---- A merge of the hosted file into the draft (ADR 0129). The core gives
// each field and its side, and applies the choices. This model only gives
// the words. ----

export const mergeTitle = () => t('review-the-hosted-file-changed');
export const mergeIntro = () => t('review-studio-can-apply-your-edits');
export const MERGE_HEADINGS = {
  get kept() { return t('review-your-edits-stay'); },
  get incoming() { return t('review-new-from-the-hosted-file'); },
  get conflicts() { return t('review-both-changed-select-one'); },
};

const mergeLabel = (field, kind) => {
  const word = field.key ? keyWord(field.key, kind) : t('review-whole-track', { kind });
  return field.track ? `${field.track} · ${word}` : word;
};

// `href` is the website of a credit, and the address of each other entry.
const mergeWord = (key, name, kind) => (name === 'href' && key !== 'persons' ? t('review-address') : keyWord(name, kind));

// The fields of an entry that `used` does not name, each with its label.
function mergeFieldTexts(entry, key, context, used = []) {
  return Object.entries(entry).filter(([name]) => name !== 'key' && !used.includes(name)).flatMap(([name, value]) => {
    const text = mergeDataText(name, value, context);
    return text ? [labelValue(mergeWord(key, name, context.kind), text)] : [];
  });
}

// The core gives the roles of a `rel` value.
const relWords = (rel, context) => {
  const roles = context.roles[rel]?.roles || [];
  return roles.length ? roles.map(roleWord).join(', ') : roleWord(rel);
};

// The text of one entry, and the fields that the text shows.
function mergeEntryParts(entry, key, context) {
  if (key === 'remote_items') {
    const feed = entryFeed(context.feeds, entry)?.title;
    const name = entry.title || feed || entry.feed_url || entry.feed_guid;
    const track = !entry.title && entry.item_guid ? labelValue(keyWord('item_guid'), entry.item_guid) : null;
    const text = [name, track].filter(Boolean).join(' · ');
    const role = entry.rel && relWords(entry.rel, context);
    const shown = entry.title ? ['title'] : feed ? [] : entry.feed_url ? ['feed_url'] : ['feed_guid'];
    return { text: (text && role ? withDetail(text, role) : text || role) || t('review-no-name'),
      used: [...shown, 'rel', ...(track ? ['item_guid'] : [])] };
  }
  if (key === 'atom_links') return { text: pendingText(entry.href) || t('review-no-address'), used: ['href'] };
  if (isRecipient(entry)) {
    const used = ['name', 'address', 'recipient_type', 'split', 'fee'];
    return { text: [labelValue(recipientLabel(entry) || t('review-no-name'), recipientText(entry, shareAmount(entry))),
      ...mergeFieldTexts(entry, key, context, used)].join(' · '), used: Object.keys(entry) };
  }
  const field = ['name', 'title', 'url', 'address', 'role', 'guid'].find((name) => typeof entry[name] === 'string' && entry[name]);
  if (!field) return { text: mergeFieldTexts(entry, key, context).join(', ') || t('review-no-name'), used: Object.keys(entry) };
  const role = context.feedRole ? entry.role : roleName(entry.role, entry.group);
  if (field === 'role') return { text: role, used: [field] };
  const name = pendingText(entry[field]);
  return entry.role ? { text: withDetail(name, role), used: [field, 'role'] } : { text: name, used: [field] };
}

// The texts of an entry, from the shortest to the longest. The last one gives
// each field with its full value.
const ENTRY_TEXTS = [
  (entry, key, context) => mergeEntryParts(entry, key, context).text,
  (entry, key, context) => {
    const { text, used } = mergeEntryParts(entry, key, context);
    return [text, ...mergeFieldTexts(entry, key, context, used)].join(' · ');
  },
  (entry, key, context) => mergeFieldTexts(entry, key, { ...context, full: true }).join(' · ') || t('review-no-name'),
];

// `other` is the list of the other side. An entry gets the shortest text that
// no different entry there has, so that the user can compare the two sides.
function mergeEntryText(entry, key, context, own, other) {
  const longest = ENTRY_TEXTS.at(-1);
  if (context.full) return longest(entry, key, context);
  const different = other.filter((found) => JSON.stringify(found) !== JSON.stringify(entry));
  // Two forms of the role or the group of one person have one name. Each credit
  // of that person with that name then shows the text of the feed.
  const shownRole = ({ name, role, group }) => JSON.stringify([name, roleName(role, group), groupName(group)]);
  const feedCredit = ({ role, group }) => JSON.stringify([role, group]);
  const same = [...own, ...other].filter((found) => shownRole(found) === shownRole(entry));
  const feedRole = Boolean(entry.role) && same.some((found) => feedCredit(found) !== feedCredit(entry));
  const shown = { ...context, feedRole };
  const textOf = ENTRY_TEXTS.find((of) => different.every((found) => of(found, key, shown) !== of(entry, key, shown)));
  return (textOf || longest)(entry, key, shown);
}

// The text of one value. The full text is not shortened.
const mergeScalar = (key, value, context) => ((context.full && key !== 'recipient_type') || (context.feedRole && key === 'group')
  ? String(value) : valueText(value, key, {}));

const isObject = (value) => Boolean(value) && typeof value === 'object';
function mergeDataText(key, value, context, other = null) {
  if (value == null) return null;
  if (key === 'itunes_type') return context.podcast.type(value);
  if (key === 'categories' && Array.isArray(value)) {
    return value.map((entry) => {
      const category = context.podcast.category(entry.text) || t('review-no-name');
      const subcategory = context.podcast.subcategory(entry.subcategory?.text, entry.text);
      return [category, subcategory].filter(Boolean).join(' · ');
    }).join(', ') || null;
  }
  if (value === '') return context.full ? t('review-empty') : null;
  if (Array.isArray(value)) {
    const others = Array.isArray(other) ? other.filter(isObject) : [];
    return value.map((entry) => (isObject(entry) ? mergeEntryText(entry, key, context, value.filter(isObject), others) : mergeScalar(key, entry, context)))
      .join(', ') || null;
  }
  if (typeof value !== 'object') return mergeScalar(key, value, context);
  // These two values hold only a list of links.
  if (key === 'publisher' || key === 'podroll') return mergeDataText('remote_items', value.remote_items, context, other?.remote_items);
  return mergeFieldTexts(value, key, context).join(', ') || null;
}

// A whole track shows its title, or that it is gone.
const mergeValue = (field, value, other, context) => {
  if (!field.key) {
    if (!value) return t('review-no-track', { kind: context.kind });
    const title = value.title || t('review-track-word', { kind: context.kind });
    return context.full ? labelValue(keyWord('title'), title) : title;
  }
  return mergeDataText(field.key, value, context, other) ?? (context.full ? t('review-not-set') : t('review-none'));
};

// The rows of a plan of the core, with the words of each value. `roles` gives
// the roles of each `rel` value, as the answer of the core has them.
export function mergeRows(plan, feeds = [], roles = {}, kind = 'track', choices = null) {
  const context = { feeds, roles: roles || {}, kind, podcast: podcastWords(choices) };
  const sides = (field, words) => ({
    mine: mergeValue(field, field.mine, field.hosted, words),
    hosted: mergeValue(field, field.hosted, field.mine, words),
  });
  const row = (field) => {
    const short = sides(field, context);
    const same = short.mine === short.hosted && JSON.stringify(field.mine ?? null) !== JSON.stringify(field.hosted ?? null);
    return { id: field.id, label: mergeLabel(field, kind), ...(same ? sides(field, { ...context, full: true }) : short) };
  };
  return {
    kept: (plan.kept || []).map(row),
    incoming: (plan.incoming || []).map(row),
    conflicts: (plan.conflicts || []).map(row),
  };
}

// True when each field that both sides changed has a choice.
export function mergeReady(plan, choices) {
  return (plan.conflicts || []).every((field) => Boolean(choices[field.id]));
}


// True when the review sheet shows "Examine the Changes". The sheet examines
// the draft each time that it opens. The button is necessary only when no
// result shows, or when the draft changed after the last result.
export function showsExamine({ merge, diff, stale }) {
  return !merge && (!diff || stale);
}

// The code colors of a line in the Detailed view (musicindex ADR 0108
// R-CODE-1 to R-CODE-3). Each piece has the text of one part or less, its
// `changed` flag and its `code` kind: 'element', 'attribute', 'value',
// 'mark' or 'text'. A line starts as text. A line that starts with an
// attribute continues a tag from the line before it. The colors are a
// display aid and they apply no feed rule (ADR 0065).
const NAME_CHAR = /[^\s<>=/"'?!]/;
export function codePieces(parts) {
  const text = parts.map((part) => part.text).join('');
  const kinds = new Array(text.length);
  let state = /^\s*[^\s<>=/"'?!]+\s*=\s*["']/.test(text) ? 'tag' : 'text';
  let quote = '';
  for (let i = 0; i < text.length; i += 1) {
    const c = text[i];
    if (state === 'comment') {
      kinds[i] = 'mark';
      if (text.startsWith('-->', i)) {
        kinds[i + 1] = 'mark';
        kinds[i + 2] = 'mark';
        i += 2;
        state = 'text';
      }
    } else if (state === 'cdata') {
      if (text.startsWith(']]>', i)) {
        kinds[i] = kinds[i + 1] = kinds[i + 2] = 'mark';
        i += 2;
        state = 'text';
      } else kinds[i] = 'text';
    } else if (state === 'value') {
      kinds[i] = 'value';
      if (c === quote) state = 'tag';
    } else if (state === 'text') {
      if (text.startsWith('<!--', i)) {
        kinds[i] = 'mark';
        state = 'comment';
      } else if (text.startsWith('<![CDATA[', i)) {
        for (let j = 0; j < 9; j += 1) kinds[i + j] = 'mark';
        i += 8;
        state = 'cdata';
      } else if (c === '<') {
        kinds[i] = 'mark';
        if (text[i + 1] === '/' || text[i + 1] === '?') {
          kinds[i + 1] = 'mark';
          i += 1;
        }
        state = 'element';
      } else kinds[i] = 'text';
    } else if (state === 'element' && NAME_CHAR.test(c)) {
      kinds[i] = 'element';
    } else if (state === 'attribute' && NAME_CHAR.test(c)) {
      kinds[i] = 'attribute';
    } else if (c === '"' || c === "'") {
      kinds[i] = 'value';
      quote = c;
      state = 'value';
    } else if (c === '>') {
      kinds[i] = 'mark';
      state = 'text';
    } else if (NAME_CHAR.test(c)) {
      kinds[i] = 'attribute';
      state = 'attribute';
    } else {
      kinds[i] = /\s/.test(c) ? 'text' : 'mark';
      state = 'tag';
    }
  }
  const pieces = [];
  let at = 0;
  parts.forEach((part) => {
    let start = at;
    for (let i = at; i <= at + part.text.length; i += 1) {
      if (i === at + part.text.length || (i > start && kinds[i] !== kinds[start])) {
        if (i > start) pieces.push({ text: text.slice(start, i), changed: part.changed, code: kinds[start] });
        start = i;
      }
    }
    at += part.text.length;
  });
  return pieces;
}

// The runs of one line: each changed run is one mark, and its text keeps the
// text color (R-CODE-3). Each other run has one code kind.
export function codeRuns(pieces) {
  const out = [];
  pieces.forEach((piece) => {
    const last = out[out.length - 1];
    if (last && last.changed && piece.changed) last.text += piece.text;
    else if (last && !last.changed && !piece.changed && last.code === piece.code) last.text += piece.text;
    else out.push({ text: piece.text, changed: piece.changed, code: piece.changed ? 'text' : piece.code });
  });
  return out;
}

// The core gives the level, text, and file field of each row.
export function missingFileRows(rows = []) {
  return rows.map((row) => ({
    ...row,
    level: row.level === 'notice' ? t('review-notice') : t('review-warning'),
    warning: row.level === 'warning',
    button: row.level === 'warning' && row.finding.repair === 'choose_a_file' ? t('review-choose-a-file') : null,
  }));
}

export function reviewDiffs(feedId, diff, linked, linkedDiffs) {
  return [{ id: feedId, diff }, ...linked.map(({ id }) => ({ id, diff: linkedDiffs?.[id] }))];
}

export function reviewCheckToken(rows) {
  return rows.length && rows.every(({ diff }) => diff?.id != null)
    ? JSON.stringify(rows.map(({ id, diff }) => [id, diff.id]))
    : null;
}

// True when each check read the draft of its diff. A draft can change between
// the two reads.
export function reviewChecksCurrent(rows, checks) {
  return rows.every(({ id, diff }) => {
    const found = checks.find(({ feedId }) => feedId === id);
    return !found || found.check?.revision === diff?.revision;
  });
}

export function reviewChecksReady(token, result) {
  return token !== null && result.token === token && !result.loading && !result.error;
}

// A typed confirmation is for one GUID change of one feed (ADR 0368). A
// different GUID needs a new confirmation.
export const guidTextKey = (id, change) => JSON.stringify([id, change?.kind || 'feed', change?.known, change?.new]);
export const guidText = (texts, id, change) => (change && texts[guidTextKey(id, change)]) || '';

export function reviewGuidBlocked(rows, texts) {
  return rows.some(({ id, diff }) => diff?.guid_change && !guidChangeView(diff.guid_change, guidText(texts, id, diff.guid_change)).confirmed);
}

export function showHiddenReviewNotice(draft, diff) {
  return Boolean(draft.model && draft.hidden && diff?.changed);
}

// The editor finds the field after it loads the draft.
export function badFieldRows(rows, feed, model = null) {
  return rows.map(({ field, place, value, guid }) => {
    const [list, , ...path] = field.split('/');
    const button = list === 'items' && isPodcast(feed)
      ? t('feedcheck-open-the-track', { kind: 'episode' }) : openLabel(feed);
    const target = { name: 'feed', id: feed.id };
    if (list === 'items' || list === 'live_items') {
      const item = itemFieldTarget(model, field, guid);
      target.page = list === 'items' ? 'track' : 'live';
      if (item) target.track = item.track;
      else Object.assign(target, { itemField: field, itemGuid: guid ?? null });
      const tab = list === 'items' && trackFieldTab(path.join('/'));
      if (tab && tab !== 'track') target.tab = tab;
    } else {
      const pages = pageTabs(feed, target).map(({ page }) => page);
      const page = feedFieldTab(field, pages);
      if (page && page !== pages[0]) target.page = page;
    }
    return { place, value, button, target };
  });
}

// The incorrect fields that stop a write, with the text of their notice. A bad
// Nostr key that the hosted feed has already stops no write (ADR 0378 item 5).
export function badFieldNotice(bad = [], shown = new Set()) {
  const rows = bad.filter((entry) => !entry.hosted && !shown.has(entry.field));
  if (!rows.length) return null;
  const keys = rows.filter((entry) => entry.key).length;
  const what = !keys ? 'address' : keys === rows.length ? 'key' : 'both';
  return {
    rows,
    title: t('review-cannot-write-while', { what }),
    text: [t('review-correct-the-fields-with-red'), keys < rows.length && t('review-each-address-starts-with-https'),
      keys > 0 && t('review-each-nostr-key-starts-with')].filter(Boolean).join(' '),
  };
}

// The incorrect fields of one feed of a review. The diff gives them, so they
// are from the draft that the write uses. `panel` is the address panel, which
// shows its own fields (ADR 0369 item 41).
export function badValuesView(feed, diff, panel = null, model = null) {
  const shown = new Set((panel?.rows || []).filter((row) => row.feedId === feed.id).map((row) => row.field));
  const notice = badFieldNotice(diff?.bad_fields, shown);
  return notice && { ...notice, rows: badFieldRows(notice.rows, feed, model) };
}

// The core gives the old address and the Warning text (ADR 0352 item 29).
export function fileMoveRows(rows = []) {
  return rows.map((row) => ({ ...row, level: t('review-warning'), warning: true }));
}
