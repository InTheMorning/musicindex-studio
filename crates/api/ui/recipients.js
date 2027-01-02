// The model of the Recipients pages and of the review of a change set
// (ADR 0207, ADR 0042). The functions have no Preact and no browser state.
// `app.js` shows the pages. They give texts and states only. The core
// calculates each split and finds each place (ADR 0065).

import { shortKey } from './nostrkey.js';
import { isPodcast } from './shell.js';
import { typeWord } from './writeresult.js';
import { decimal, nameList, t } from './text.js';
import { closedNodeWarning, memberLine, memberText, withFee, reviewLabel, checkedIds, payeesWithNoPerson } from './people.js';

// Run due Lightning address lookups after the page reads the cached recipients (ADR 0201).
export async function refreshLookups(api) {
  try {
    const result = await api('/recipients/lookups', { method: 'POST' });
    return result.checked > 0;
  } catch {
    return false;
  }
}

// ---- Shares and percentages ----
// A split is a number of shares, not a percentage. Each recipient gets its
// shares in the total of the shares of all recipients, fee recipients
// included (musicindex ADR 0075 R-VALUE-5). The fee flag does not change the
// percentage. The crate `musicindex-value` has the same rule for the core.
// The editor shows the percentage as information and does not change a split.

// A fee is `true`, `1` or `yes`, with no regard to the letter case or the
// spaces at the two ends. `FeeReading` in the core has the same rule
// (musicindex ADR 0101 R-FEED-6, ADR 0244 item 1).
const FEE_WORDS = new Set(['true', '1', 'yes']);
export const isFee = (r) => FEE_WORDS.has((r.fee || '').trim().toLowerCase());
// The number of a split text for a display value. It reads a decimal number
// only, as the core does (ADR 0065, ADR 0133). A text of spaces gives 0, and
// each other text that is not a decimal number gives null.
const splitNumber = (value) => {
  const text = String(value ?? '').trim();
  if (!text) return 0;
  if (!/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(text)) return null;
  const number = Number(text);
  return Number.isFinite(number) ? number : null;
};
// The share of a recipient, or null for no split and for a split that is not
// valid. A recipient with no `split` has no share, as `parse_share` of
// `musicindex-value` gives.
export const shares = (r) => {
  if (r.split === null || r.split === undefined || r.split === '') return null;
  const n = splitNumber(r.split);
  return n !== null && n >= 0 ? n : null;
};

// The tooltip text of one part of the share bar: the name, the percentage and
// the raw share. A fee part also has the word "fee". A part with no valid
// share, such as the only recipient of a block, shows no share.
export function partDetail(part) {
  const values = { name: part.name, percent: percentText(part.percent) };
  if (part.share === null || part.share === undefined) return part.fee ? t('recipients-part-fee', values) : t('recipients-part', values);
  // A split is text, as the feed gives it, with no digit groups.
  const share = String(part.share);
  return part.fee ? t('recipients-part-share-fee', { ...values, share }) : t('recipients-part-share', { ...values, share });
}

// The recipients of an add, with their start splits. An add to an empty block
// of one recipient gives it the split 100 (ADR 0289 item 1). Each other added
// recipient keeps the split that it has, which is empty (ADR 0030 item 1).
// `existing` is the list of the block before the add.
export function startSplits(existing, added) {
  if (existing.length > 0 || added.length !== 1 || shares(added[0]) !== null) return added;
  return [{ ...added[0], split: '100' }];
}

export function percentages(recipients) {
  // R-VALUE-5 item 5: one recipient gets 100 %, whatever its share.
  if (recipients.length === 1) return [100];
  const total = recipients.reduce((sum, r) => sum + (shares(r) ?? 0), 0);
  return recipients.map((r) => {
    const n = shares(r);
    return n === null || !(total > 0) || !Number.isFinite(total) ? null : (n / total) * 100;
  });
}

// Scale the splits so that their total is `total`, with the rule of the core
// function `scale` (crates/core/src/change_set.rs). Each split gets its part
// with integer division. The first biggest split gets the remainder. A sum
// of zero gives the splits with no change.
export function scaleSplits(splits, total) {
  const sum = splits.reduce((value, split) => value + split, 0);
  if (sum === 0) return [...splits];
  const scaled = splits.map((split) => Math.floor(split * total / sum));
  const remainder = total - scaled.reduce((value, split) => value + split, 0);
  let largest = 0;
  for (let i = 1; i < splits.length; i += 1) if (splits[i] > splits[largest]) largest = i;
  if (scaled.length) scaled[largest] += remainder;
  return scaled;
}

// Give the recipient at `index` the split `percent`, and scale each other
// split, fees included, to `100 - percent` (ADR 0223 item 3). The total of
// the block becomes 100. A split that is not a whole number gives null. A
// split that is too large for an exact result also gives null.
export function setPercent(recipients, index, percent) {
  const splits = recipients.map((recipient, i) => {
    if (recipient.split === '' || recipient.split === null || recipient.split === undefined) return null;
    const value = splitNumber(recipient.split);
    // The edit replaces the split at `index`, so its size has no limit.
    return (i === index ? Number.isInteger(value) : Number.isSafeInteger(value)) && value >= 0 ? value : null;
  });
  if (splits.some((split) => split === null) || !Number.isInteger(percent) || index < 0 || index >= recipients.length) return null;
  const other = splits.filter((_, i) => i !== index);
  const sum = other.reduce((value, split) => value + split, 0);
  const largest = other.reduce((value, split) => Math.max(value, split), 0);
  if (!Number.isSafeInteger(sum) || !Number.isSafeInteger(largest * (100 - percent))) return null;
  const scaled = scaleSplits(other, 100 - percent);
  let nextIndex = 0;
  return recipients.map((recipient, i) => ({
    ...recipient,
    split: String(i === index ? percent : scaled[nextIndex++]),
  }));
}

// The line that names the fees of a block, or null with no fee (musicindex
// ADR 0075 R-VALUE-5 item 7).
export function feeLine(recipients) {
  const percent = percentages(recipients);
  const fees = recipients
    .map((r, i) => (isFee(r) ? t('recipients-part', { name: r.name || r.address || t('recipients-recipient'), percent: percentText(percent[i]) }) : null))
    .filter((text) => text !== null);
  if (fees.length === 0) return null;
  return t('recipients-fee-line', { count: fees.length, fees: fees.join(', ') });
}

// The parts of the share bar (ADR 0133). "Other" holds at most MAX_OTHER
// percent, and a part of SMALL_PART percent or more stays visible. The bar has
// room for MAX_PARTS parts, so a longer list can give a larger "Other".
const MAX_OTHER = 10;
const SMALL_PART = 5;
const MAX_PARTS = 20;
// The legend names this number of parts.
const NAMED_PARTS = 3;

export function shareParts(recipients) {
  const percent = percentages(recipients);
  const parts = recipients
    .map((r, i) => ({ name: r.name || r.address || t('recipients-recipient'), percent: percent[i], share: shares(r), fee: isFee(r) }))
    .filter((p) => p.percent !== null && p.percent > 0)
    // The sequence of the rows: the biggest first, then the fees (ADR 0144 item 4).
    .sort((a, b) => Number(a.fee) - Number(b.fee) || b.percent - a.percent);
  const named = new Set();
  let rest = parts.reduce((sum, p) => sum + p.percent, 0);
  for (const part of [...parts].sort((a, b) => b.percent - a.percent)) {
    if (named.size === MAX_PARTS || (rest <= MAX_OTHER && part.percent < SMALL_PART)) break;
    named.add(part);
    rest -= part.percent;
  }
  // "Other" with one part hides one name for no space.
  if (parts.length - named.size === 1) parts.forEach((p) => named.add(p));
  const shown = parts.filter((p) => named.has(p));
  const other = parts.filter((p) => !named.has(p));
  if (other.length > 0) {
    shown.push({ name: t('recipients-others', { count: other.length }), percent: other.reduce((sum, p) => sum + p.percent, 0), other: true, members: other });
  }
  return { all: parts, shown, legend: shareLegend(parts, shown) };
}

// The legend names the biggest parts, in the sequence of the bar, and gives
// the sum of the rest.
function shareLegend(parts, shown) {
  const visible = shown.filter((p) => !p.other);
  const largest = new Set([...visible].sort((a, b) => b.percent - a.percent).slice(0, NAMED_PARTS));
  const legend = visible.filter((p) => largest.has(p)).map((p) => ({ name: p.name, percent: p.percent }));
  const hidden = parts.length - legend.length;
  if (hidden > 0) {
    legend.push({ more: hidden, percent: parts.reduce((sum, p) => sum + p.percent, 0) - legend.reduce((sum, p) => sum + p.percent, 0) });
  }
  return legend;
}

// The key that the routes use to name a recipient (ADR 0207).
export function recipientKey(recipient) {
  return {
    address: recipient.address,
    custom_key: recipient.custom_key ?? null,
    custom_value: recipient.custom_value ?? null,
  };
}

// The parts of a title for its line breaks: the text up to and with each
// "@", then the rest. The page puts a break point between the parts, so a
// heading wraps an address after its "@", not in its domain.
export function breakParts(text) {
  return String(text || '').split(/(?<=@)/);
}

export function recipientTitle(recipient) {
  if (recipient.addresses?.length && !recipient.name?.trim()) return t('recipients-no-name');
  return recipientLabel(recipient);
}

// When a wallet has no name, its address identifies it in a label.
export function recipientLabel(recipient) {
  if (recipient.name && recipient.name.trim() !== '') return recipient.name;
  const first = (recipient.addresses || [])[0];
  return first ? first.address : recipient.address;
}

// The members of a wallet: first the addresses that the feeds pay, then the
// others. In each group the Lightning addresses come first (ADR 0290 items 11
// and 12). An entry with no `addresses` is its own single member. Only a
// wallet with a paid and an unpaid address gets "Can use" and the counts
// (ADR 0290 items 12 and 13).
const membersOf = (entry) => {
  const members = (entry.addresses || []).length > 0 ? entry.addresses : [entry];
  const paid = (member) => Number(member.feeds) > 0;
  const mixed = members.some(paid) && members.some((member) => !paid(member));
  return members.map((member) => ({ ...member, showFeedCount: mixed, canUse: mixed && !paid(member) }))
    .sort((a, b) => (Number(b.feeds) > 0) - (Number(a.feeds) > 0)
      || (b.recipient_type === 'lnaddress') - (a.recipient_type === 'lnaddress'));
};

// One line for each member of a wallet, for the header of its page. The
// lines come from `memberLine` of `people.js`, with a node key in full
// (ADR 0207 items 40 and 41, ADR 0203 item 83).
export function addressLines(entry) {
  return membersOf(entry).map((m) => memberLine(m, true));
}

// The texts of the lines of a row: the Lightning addresses first, then each
// node (ADR 0207 item 40). A node key shows in short form.
export function rowLines(entry) {
  return membersOf(entry).map((m) => withFee(memberText(m), m));
}

const memberOfType = (entry, type) => (entry.addresses || []).find((m) => m.recipient_type === type) || null;

// The first Lightning address of a wallet, or null.
export function lnaddressOf(entry) {
  const found = memberOfType(entry, 'lnaddress');
  return found ? found.address : null;
}

// The first node key of a wallet, or null.
export function nodeOf(entry) {
  const found = memberOfType(entry, 'node');
  return found ? found.address : null;
}

export function hasNode(entry) {
  return nodeOf(entry) !== null;
}

// The start values of the address fields of an operation form for one type:
// the first member of the wallet with that type, or empty texts (ADR 0207
// item 14). The key of the wallet is not a start value: for a Lightning
// address with a found lookup, it is a node key that no feed has. The user
// can change the values (an edit aid only).
export function memberStart(entry, type) {
  const found = memberOfType(entry, type);
  return {
    address: found ? found.address || '' : '',
    custom_key: found ? found.custom_key || '' : '',
    custom_value: found ? found.custom_value || '' : '',
  };
}

// The start type of an operation form. Change address starts at the node
// key when the wallet has one. Add to an artist or label starts at the
// Lightning address when the wallet has one (ADR 0207 items 43 and 47,
// ADR 0096).
export function startType(entry, kind) {
  const [first, second] = kind === 'add' ? ['lnaddress', 'node'] : ['node', 'lnaddress'];
  return memberOfType(entry, first) ? first : second;
}

// The value of the option "Other address" of the suggestion menu.
export const OTHER_ADDRESS = '';

const SOURCE_TEXTS = {
  get collection() { return t('recipients-in-your-feeds'); },
  get nostr() { return t('recipients-in-a-nostr-profile'); },
  get provider() { return t('recipients-at-the-node-provider'); },
};

// The hint of a suggestion: where Studio found it.
function sourceHint(sources) {
  const from = (sources || []).map((k) => SOURCE_TEXTS[k]).filter(Boolean);
  if (from.length === 0) return t('recipients-this-address-pays-the-same');
  return t('recipients-studio-found-this-address', { sources: nameList(from) });
}

// The Lightning address field of the sheet "Use the Lightning address"
// (ADR 0097 item 5). With suggestions, a menu starts at the first one and
// ends with "Other address". The menu shows only the address, and `hints`
// gives the source of each one. With none, the sheet shows the text field.
// The core examines the address of the operation in each condition.
export function suggestionField(suggestions) {
  const list = suggestions || [];
  if (list.length === 0) {
    return { menu: false, options: [], hints: {}, start: '', hint: t('recipients-studio-found-no-lnurl-address') };
  }
  return {
    menu: true,
    options: [...list.map((s) => [s.address, s.address]), [OTHER_ADDRESS, t('recipients-other-address')]],
    hints: Object.fromEntries(list.map((s) => [s.address, sourceHint(s.sources)])),
    start: list[0].address,
    hint: null,
  };
}

// The hint of a Lightning address that has no keysend data.
export function lookupHint(address) {
  const domain = (address || '').split('@').slice(1).join('@');
  return t('recipients-no-payment-details', { domain });
}

// Round the shortest decimal text of the percentage. A half rounds up.
// Use a no-break space before % (musicindex ADR 0082 R-ROUTES-4 item 4).
export function percentText(p) {
  if (p === null || p === undefined) return '—';
  const text = String(p);
  if (/[eE]/.test(text)) return t('percent', { value: decimal(0, 1) });
  const [whole, fraction = ''] = text.split('.');
  const tenths = Number(whole) * 10 + Number(fraction[0] || 0) + (fraction[1] >= '5' ? 1 : 0);
  return t('percent', { value: decimal(tenths / 10, 1) });
}

// The row of a recipient: the name, the count of feeds and one line for each
// address of the wallet (ADR 0207 item 40 and ADR 0207 item 9). The count is
// "Saved, not used" for a saved recipient that no feed uses. A recipient that
// is not saved and that no feed model uses now shows "0 feeds".
export function recipientRow(recipient) {
  const unusedSaved = !(recipient.feeds > 0) && recipient.saved_id != null;
  return {
    title: recipientTitle(recipient),
    count: unusedSaved ? t('recipients-saved-not-used') : t('recipients-count-feeds', { count: recipient.feeds || 0 }),
    lines: rowLines(recipient),
    warning: closedNodeWarning(membersOf(recipient).find((m) => m.node_closed === true) || {}),
  };
}

// The places of a feed in one text, for example "Channel · 12 tracks"
// (ADR 0207 item 10).
export function placesText(use, medium = use.feed_type) {
  const parts = [];
  if (use.channel) parts.push(t('recipients-channel'));
  if (use.items > 0) parts.push(t('recipients-count-tracks', { kind: isPodcast({ medium }) ? 'episode' : 'track', count: use.items }));
  if (use.live_items > 0) parts.push(t('recipients-count-live-items', { count: use.live_items }));
  return parts.join(' · ');
}

// The text under the title of a feed on the page of a recipient. A feed that
// Studio cannot write shows it in the same line.
export function useRow(use) {
  const places = placesText(use);
  return {
    title: use.title && use.title.trim() !== '' ? use.title : t('recipients-untitled-feed'),
    text: use.writable ? places : `${places} · ${t('recipients-read-only')}`,
  };
}

// The text of each cause that a feed gives when the core does not change it.
const CAUSES = {
  get no_recipient() { return t('recipients-the-feed-has-no-value'); },
  get has_recipient() { return t('recipients-the-value-block-has-this'); },
  get has_new_address() { return t('recipients-the-value-block-has-the'); },
  get has_new_name() { return t('recipients-already-has-this-name'); },
  get no_credit() { return t('recipients-the-feed-has-no-credit'); },
  get no_value_block() { return t('recipients-the-feed-has-no-value-block'); },
  get only_fees() { return t('recipients-each-split-of-the-value'); },
  get splits_zero() { return t('recipients-each-split-of-the-value-block'); },
  get split_not_number() { return t('recipients-a-split-of-the-value'); },
  get bad_percent() { return t('recipients-the-percentage-must-be-a'); },
  get no_node_recipient() { return t('recipients-each-value-block-has-the'); },
  get in_open_change_set() { return t('recipients-the-feed-has-other-changes'); },
  get nothing_to_move() { return t('recipients-the-feed-has-nothing-to'); },
  get has_feed_move() { return t('recipients-the-draft-already-moves-the'); },
};

export function causeText(cause) {
  const value = cause && cause.cause;
  if (value === 'cannot_start') {
    return cause.reason ? t('recipients-studio-cannot-start-the-change-reason', { reason: cause.reason }) : t('recipients-studio-cannot-start-the-change-2');
  }
  return CAUSES[value] || t('recipients-studio-did-not-change-this');
}

// The outcome of a feed in the review: a text and a flag.
export function outcomeText(outcome, operation, medium) {
  // A move has the feed file in `channel` and the files in `items` (ADR 0148).
  if (outcome && outcome.outcome === 'changed' && operation && operation.kind === 'move_releases') {
    const parts = [];
    if (outcome.channel) parts.push(t('recipients-feed-file'));
    if (outcome.items > 0) parts.push(t('recipients-count-files', { count: outcome.items }));
    return { changed: true, text: `${t('recipients-moves')} · ${parts.join(' · ')}` };
  }
  if (outcome && outcome.outcome === 'changed') {
    return { changed: true, text: `${t('recipients-changed')} · ${placesText(outcome, medium)}` };
  }
  return { changed: false, text: `${t('recipients-not-changed')} · ${causeText(outcome && outcome.cause)}` };
}

const BLOCKED = {
  get read_only_no_host() { return t('recipients-studio-cannot-write-this-feed'); },
  get vault_locked() { return t('recipients-studio-cannot-write-this-feed-while'); },
};

// The cause that a feed cannot be written now, or null.
export function blockedText(blocked) {
  return blocked ? (BLOCKED[blocked] || t('recipients-studio-cannot-write-this-feed-now')) : null;
}

// The line under the title of the review.
export function operationLine(operation, recipientName) {
  // `named` selects "the recipient" for a recipient with no name.
  const who = { named: recipientName ? 'yes' : 'no', who: recipientName || '' };
  switch (operation && operation.kind) {
    case 'move_releases': {
      const names = { from: operation.from_name, to: operation.to_name };
      return operation.from != null && operation.from === operation.to
        ? t('recipients-give-the-feeds-the-address', names) : t('recipients-move-the-releases', names);
    }
    case 'change_address': return t('recipients-change-the-address-of', { ...who, address: operation.address });
    case 'rename': return t('recipients-rename-to', { ...who, name: operation.name });
    case 'remove': return t('recipients-remove-recipient', who);
    case 'add': return t('recipients-add-with', { ...who, percent: percentText(operation.percent) });
    case 'use_lnaddress': return t('recipients-replaces-the-node-key', { ...who, address: operation.address });
    default: return '';
  }
}

// The name of the recipient of a key in a list of recipients, or the
// address when the list does not have the key.
export function nameOf(list, key) {
  const same = (a, b) => (a || '') === (b || '');
  const found = (list || []).find((r) => r.address === key.address
    && same(r.custom_key, key.custom_key) && same(r.custom_value, key.custom_value));
  return found ? recipientLabel(found) : key.address;
}

// ---- The write of a change set (ADR 0207 items 30 and 31) ----
// `statuses` maps a feed ID to `{ state, error }`. The states are `waiting`,
// `writing`, `written` and `failed`.

// Does the feed need a write? It is changed, not blocked, and not written.
export function isWritable(feed) {
  return !!feed.outcome && feed.outcome.outcome === 'changed' && !feed.blocked && feed.written_at == null;
}

// The feed that opens its diff when the review opens, so that the page shows a
// diff before the first write (ADR 0207 item 28).
export function firstOpenId(changeSet) {
  const feed = (changeSet.feeds || []).find((f) => outcomeText(f.outcome).changed);
  return feed ? feed.feed_id : null;
}

export function writableIds(changeSet) {
  return (changeSet.feeds || []).filter(isWritable).map((feed) => feed.feed_id);
}

export function pendingWriteDependencies(ids, statuses) {
  return ids.some((id) => statuses[id]?.state !== 'written');
}

export function requiredWritePending(set, statuses, feedId) {
  const row = set.feeds.find((feed) => feed.feed_id === feedId);
  return pendingWriteDependencies(row.requires, statuses);
}

// The status of each feed at the start. A feed that is written is
// `written`. A feed that needs a write is `waiting`.
export function initialStatuses(changeSet) {
  const statuses = {};
  for (const feed of changeSet.feeds || []) {
    if (feed.written_at != null) statuses[feed.feed_id] = { state: 'written' };
    else if (isWritable(feed)) statuses[feed.feed_id] = { state: 'waiting' };
  }
  return statuses;
}

// The statuses after the change set is read again, for example after an
// unlock. A feed that is written stays written, except when a later Catalog
// change reopened it (finding 254). Each other feed takes the status of the
// new read, so a feed that the vault blocked can be written.
export function refreshedStatuses(statuses, changeSet) {
  const fresh = initialStatuses(changeSet);
  const reopened = new Set((changeSet.feeds || []).filter((feed) => feed.reopened && feed.written_at == null).map((feed) => String(feed.feed_id)));
  for (const [id, status] of Object.entries(statuses || {})) {
    if (status.state === 'written' && !reopened.has(id)) fresh[id] = status;
  }
  return fresh;
}

// The status of the other feeds does not change.
export function startWrite(statuses, id) {
  return { ...statuses, [id]: { state: 'writing' } };
}

// A failure sets the status of that feed only. The next feed stays `waiting`
// and the write goes on with it.
// `conflict` is the detail of a conflict, or null. It gives the times and the
// merge of the row (ADR 0370 items 38 to 40).
export function finishWrite(statuses, id, error, details = null, conflict = null) {
  return { ...statuses, [id]: error
    ? { state: 'failed', error, ...(details ? { details } : {}), ...(conflict ? { conflict } : {}) }
    : { state: 'written' } };
}

export function statusText(status) {
  if (!status) return '';
  switch (status.state) {
    case 'waiting': return t('recipients-waiting');
    case 'writing': return t('recipients-writing');
    case 'written': return t('recipients-written');
    // A failed check after the write also comes here, and the file is then on the file host.
    default: return t('recipients-not-finished');
  }
}

// The error text of a feed that Studio did not write, or null. The review
// shows it below the outcome, at the full width of the row.
export function statusError(status) {
  return status && status.state === 'failed' && status.error ? status.error : null;
}

// The next feed to write: the first one that is `waiting`, or null.
export function nextToWrite(statuses, order) {
  const id = (order || []).find((candidate) => statuses[candidate] && statuses[candidate].state === 'waiting');
  return id === undefined ? null : id;
}

// The feeds that still need a write after a pass: the failed ones.
export function retryStatuses(statuses) {
  const next = {};
  for (const [id, status] of Object.entries(statuses)) {
    next[id] = status.state === 'failed' ? { state: 'waiting' } : status;
  }
  return next;
}

export function writeLabel(count) {
  return t('recipients-write-feeds', { count });
}

// The change set after a write. `read` gets it from the API. The core closes
// the set with its last write, and the API then answers 404. The page keeps
// the set with `open` false, and shows no Discard (UI finding 153).
export async function setAfterWrite(set, read) {
  try {
    return await read();
  } catch (e) {
    return e.status === 404 ? { ...set, open: false } : set;
  }
}

export function hasWrittenFeed(changeSet, statuses) {
  return (changeSet.feeds || []).some((feed) => feed.written_at != null || feed.reopened || (statuses[feed.feed_id] || {}).state === 'written');
}

// ---- The sheets of a wallet with no person (ADR 0203 items 74 and 77, task 065d) ----

// The operations of the page of a wallet, in sequence, with the role of each
// button (ADR 0037). A wallet with a node key can use a Lightning address.
const WALLET_TITLES = {
  get change_address() { return t('recipients-change-address'); },
  get rename() { return t('recipients-rename'); },
  get use_lnaddress() { return t('recipients-use-the-lnurl-address'); },
  get add() { return t('recipients-add-to-all-releases'); },
  get remove() { return t('recipients-remove-from-feeds'); },
};

// The line under the title of each operation on the page of a wallet
// (ADR 0203 item 80).
const WALLET_LINES = {
  get change_address() { return t('recipients-pay-a-different-address-of'); },
  get rename() { return t('recipients-change-the-name-of-this'); },
  get use_lnaddress() { return t('recipients-pay-the-lnurl-address-of'); },
  get add() { return t('recipients-add-this-payee-to-each'); },
  get remove() { return t('recipients-remove-this-payee-from-the'); },
};

export function walletActions(entry) {
  return Object.entries(WALLET_TITLES)
    .filter(([kind]) => kind !== 'use_lnaddress' || hasNode(entry))
    .map(([kind, label]) => ({ kind, label, line: WALLET_LINES[kind], role: kind === 'remove' ? 'destructive' : 'action' }));
}

// The menu of the type of an address (ADR 0203 item 82).
// The label of a pair is a getter, so that no text is read when the module loads.
const walletType = (type, label) => Object.defineProperty([type], 1, { enumerable: true, get: label });
export const WALLET_TYPES = [
  walletType('lnaddress', () => t('recipients-lnurl-address-type')),
  walletType('node', () => t('recipients-node-address-type')),
];

const LNURL_ADDRESS = /^[^@\s/]+@[^@\s/]+$/;
export const NODE_ADDRESS = /^[0-9a-fA-F]{66}$/;

// Check an address against the selected type. The other type is given when
// the address matches it, so the form can offer a correction.
export function addressProblem(type, address) {
  const value = String(address ?? '').trim();
  const matchesLn = LNURL_ADDRESS.test(value);
  const matchesNode = NODE_ADDRESS.test(value);
  if (type === 'lnaddress' && matchesLn) return null;
  if (type === 'node' && matchesNode) return null;
  if (matchesLn) return { reason: t('recipients-this-is-an-lnurl-address'), otherType: 'lnaddress' };
  if (matchesNode) return { reason: t('recipients-this-is-a-node-address'), otherType: 'node' };
  return { reason: type === 'lnaddress' ? t('recipients-enter-a-valid-lnurl-address') : t('recipients-enter-a-66-character-hexadecimal'), otherType: null };
}

// The hint of the custom key (ADR 0203 item 82).
export const customKeyHint = () => t('recipients-most-wallets-do-not-need-it');

export const removeWalletHint = (title) => t('recipients-studio-removes-from-each', { title });

// The rows of the feeds that use a wallet, from `POST /recipients/uses`.
// Each row starts selected (ADR 0203 item 74).
export function walletFeedRows(uses) {
  return (uses || []).map((use) => {
    const row = useRow(use);
    const type = Object.hasOwn(use, 'feed_type') ? (use.feed_type === 'publisher' && use.role_kind?.label.split(' · ')[0]) || typeWord({ medium: use.feed_type }) : null;
    const text = [type, row.text].filter(Boolean).join(' · ');
    return { id: use.feed_id, title: row.title, lines: text ? [text] : [], checked: true };
  });
}

// The model of the sheet of one operation: its title, the check boxes of the
// feeds and the text of the primary button. The sheet "Add to All Releases"
// has no feed until the user selects an artist or label.
export function walletSheet(kind, uses) {
  const list = uses || [];
  const rows = kind === 'add' ? [] : walletFeedRows(kind === 'use_lnaddress' ? list.filter((use) => use.node) : list);
  const alreadyPaying = kind === 'use_lnaddress' ? list.filter((use) => !use.node).length : 0;
  const note = alreadyPaying > 0
    ? t('recipients-feeds-pay-already', { count: alreadyPaying })
    : undefined;
  return { title: WALLET_TITLES[kind], rows, button: reviewLabel(checkedIds(rows).length), ...(note ? { note } : {}) };
}

// The start values of the fields of a sheet. The address fields start at the
// member of the wallet with the type of the menu (ADR 0207 item 47). The
// user can change the values (an edit aid only).
export function walletSheetStart(kind, entry) {
  const type = startType(entry, kind);
  const start = memberStart(entry, type);
  // Only a node address has the custom pair, so the pair starts at the node
  // member also when the menu starts at "LNURL Address".
  const node = memberStart(entry, 'node');
  return {
    type,
    address_lnaddress: memberStart(entry, 'lnaddress').address || '',
    address_node: memberStart(entry, 'node').address || '',
    ...(kind === 'use_lnaddress' ? { address: lnaddressOf(entry) || '' } : {}),
    custom_key: type === 'node' ? start.custom_key : node.custom_key,
    custom_value: type === 'node' ? start.custom_value : node.custom_value,
    name: entry.name || '',
    percent: '',
    owner: '',
  };
}

// A change of the type changes only the menu. Each address field keeps its
// text (ADR 0219 item 12).
export function walletTypeChange(entry, fields, next) {
  return { ...fields, type: next };
}

export const addressField = (type) => type === 'lnaddress' ? 'address_lnaddress' : 'address_node';

// The correction of a type (ADR 0219 item 12). It moves the text to the
// address field of the other type and changes the menu. `typeKey` is the
// name of the type value in `fields`.
export function takeOtherType(fields, typeKey, next) {
  const from = addressField(fields[typeKey]);
  const to = addressField(next);
  return { ...fields, [to]: fields[from], [from]: '', [typeKey]: next };
}

// The hint of the address field of each type (ADR 0219 item 11).
export const ADDRESS_HINTS = { get lnaddress() { return t('recipients-an-lnurl-address-for-example'); }, get node() { return t('recipients-the-public-key-of-the'); } };

// The summary line of the collapsed entry with the details of the new
// recipient (ADR 0203 item 77).
export function walletDetailsLine(fields) {
  const type = (WALLET_TYPES.find(([value]) => value === fields.type) || [null, ''])[1];
  const value = String(fields[addressField(fields.type)] ?? fields.address ?? '').trim();
  const address = value === '' ? t('recipients-no-address-yet') : fields.type === 'node' ? shortKey(value) : value;
  return `${type} · ${address}`;
}

const optional = (text) => (String(text ?? '').trim() === '' ? null : String(text).trim());

// The `operation` of `POST /change-sets`. A Lightning address has no custom
// pair (ADR 0207 item 44). The core checks each value.
export function walletSheetBody(kind, fields) {
  const address = String(kind === 'use_lnaddress' ? fields.address : (fields[addressField(fields.type)] ?? fields.address) ?? '').trim();
  const custom = fields.type === 'lnaddress'
    ? { custom_key: null, custom_value: null }
    : { custom_key: optional(fields.custom_key), custom_value: optional(fields.custom_value) };
  switch (kind) {
    case 'change_address':
      return { kind, address, ...custom, recipient_type: fields.type || null };
    case 'rename': return { kind, name: fields.name };
    case 'remove': return { kind };
    case 'use_lnaddress': return { kind, address: fields.address.trim() };
    default:
      return { kind, name: optional(fields.name), recipient_type: fields.type || null, address, ...custom, percent: Number(fields.percent) };
  }
}

// True when the primary button works: one feed is selected and the fields
// that the operation needs have a value.
export function walletSheetReady(kind, fields, ids) {
  const address = String(fields[addressField(fields.type)] ?? fields.address ?? '').trim();
  return ids.length > 0
    && (kind === 'rename' || kind === 'remove' || (kind === 'use_lnaddress' ? String(fields.address ?? '').trim() !== '' : address !== ''))
    && (kind !== 'add' || fields.percent !== '');
}


// ---- A payee with no person (ADR 0203 item 80, task 075c) ----

export const personSectionTitle = () => t('recipients-add-to-a-person');
export const personSectionLine = () => t('recipients-keep-this-wallet-with-a-person');

// The body of `POST /people/{id}/wallets` for a payee: its first member, the
// Lightning address first. The core finds the wallet of the key.
export function walletBodyOf(entry) {
  const member = membersOf(entry)[0];
  return {
    address: member.address,
    custom_key: member.custom_key ?? null,
    custom_value: member.custom_value ?? null,
    recipient_type: member.recipient_type || '',
  };
}

// The rows of a list by split, the biggest first, with the sequence of the list
// for equal splits (ADR 0144 item 4). This is only the sequence on the screen.
// The core sorts the feed. `split` of a row can be any text while the user types.
export function splitOrder(recipients) {
  const amount = (r) => {
    const value = splitNumber(r.split);
    return value ?? 0;
  };
  return recipients.map((r, i) => [amount(r), i]).sort((x, y) => y[0] - x[0] || x[1] - y[1]).map(([, i]) => i);
}

// The fields of a recipient that the sheet "Add a Recipient" edits (ADR 0144
// item 2). The split and the fee mark belong to the row.
export const recipientFields = (r) => ({
  name: r.name ?? '', recipient_type: r.recipient_type ?? 'node',
  address_lnaddress: (r.recipient_type ?? 'node') === 'lnaddress' ? r.address ?? '' : '',
  address_node: (r.recipient_type ?? 'node') === 'node' ? r.address ?? '' : '',
  custom_key: r.custom_key ?? '', custom_value: r.custom_value ?? '',
});

// The values that the sheet gives to the row. Empty text is no value, and a
// Lightning-style address has no custom key.
export function recipientFromFields(fields) {
  const text = (value) => (String(value ?? '').trim() === '' ? null : String(value).trim());
  const node = fields.recipient_type !== 'lnaddress';
  return { name: text(fields.name), recipient_type: fields.recipient_type, address: text(fields[addressField(fields.recipient_type)] ?? fields.address),
    custom_key: node ? text(fields.custom_key) : null, custom_value: node ? text(fields.custom_value) : null };
}

// The sections of the sheet "Add a Wallet" of a person (ADR 0141). The form
// comes first and has no title. Each payee with no person is a row that fills
// the form.
export function addWalletSections(recipients) {
  const payees = payeesWithNoPerson(recipients).map((entry) => ({ ...recipientRow(entry), recipient: entry, body: walletBodyOf(entry) }));
  return [
    { id: 'different', title: '', rows: [] },
    ...(payees.length > 0 ? [{ id: 'payees', title: t('recipients-payees-with-no-person'), rows: payees }] : []),
  ];
}

export const copyRecipientNote = () => t('recipients-the-percent-is-the-share');
