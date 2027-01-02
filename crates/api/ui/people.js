// The model of the People area (ADR 0203, ADR 0203, ADR 0042). The functions
// have no Preact and no browser state. `peoplepages.js` shows the pages. The
// functions give texts and states only. The core applies each feed rule and
// gives each outcome (ADR 0065).

import { displayDateTime } from './datetime.js';
import { shortKey } from './nostrkey.js';
import { feedKind, isPlaylist, isPublisher, isPodcast, isPersonFeed, isReadOnly, compareNames, letterGroups, nameMatchKey, nameMatches, ROLES } from './shell.js';
import { sortKey } from './name-keys.mjs';
import { placesText, recipientLabel, percentText, WALLET_TYPES, ADDRESS_HINTS, addressField } from './recipients.js';
import { compared, groupKey, groupName, roleName, roleNamesOf } from './roles.js';
import { nameList, t } from './text.js';

// The People proposals of a draft (ADR 0280 items 2 to 5). These functions
// have no Preact and no browser state (ADR 0042), and they know no feed rule.

// Change an indexed path of the core into a path of `_cid` values. The
// function uses the model that the save sent, so a later local move of an
// entry keeps the proposal on its entry. It gives null when the sent model has
// no entry at an index.
export function pathWithCids(path, model) {
  let value = model;
  const result = [];
  for (const part of path.split('/')) {
    if (part === '-') {
      result.push(part);
      value = undefined;
    } else if (Array.isArray(value) && /^\d+$/.test(part)) {
      const entry = value[Number(part)];
      if (!entry) return null;
      result.push(String(entry._cid));
      value = entry;
    } else {
      result.push(part);
      value = value && value[part];
    }
  }
  return result.join('/');
}

// The `proposals` of a draft answer (a list of persons, each with its
// proposals), with each path changed into a path of `_cid` values.
export function proposalsWithCids(people, model) {
  return (people || []).map((person) => {
    const offered = person.proposals || [];
    const keys = new Map(offered.filter((proposal) => proposal.kind === 'npub')
      .map((proposal) => [proposal.path, proposal.value]));
    const proposals = offered.map((proposal) => {
      const path = pathWithCids(proposal.path, model);
      if (path === null) return null;
      const bound = { ...proposal, path, person_id: person.person_id };
      if (proposal.kind === 'npub' || proposal.kind === 'href') {
        const parent = path.split('/').slice(0, -1);
        const credit = proposalValue(model, parent);
        if (!credit || (proposal.credit_name != null && trimmed(credit.name) !== trimmed(proposal.credit_name))) return null;
        const keyPath = proposal.path.replace(/\/[^/]+$/, '/npub');
        bound.credit = { name: credit.name, npub: credit.npub, offeredKey: keys.get(keyPath) };
      }
      return bound;
    }).filter(Boolean);
    return { ...person, proposals };
  }).filter((person) => person.proposals.length > 0);
}

// Change indexed changed-place paths into paths of the sent model (ADR 0280 item 14).
export function changedPlacesWithCids(changedPlaces, model) {
  const paths = (values) => (values || []).map((path) => pathWithCids(path, model)).filter((path) => path !== null);
  return {
    fields: paths(changedPlaces?.fields),
    new_entries: paths(changedPlaces?.new_entries),
    removed_from: paths(changedPlaces?.removed_from),
    computed: paths(changedPlaces?.computed),
  };
}

// Mark one field path from the core (ADR 0280 items 12 and 14).
export function isChangedField(path, changedPlaces) {
  return !!path && (changedPlaces?.fields || []).includes(path);
}

// Mark an entry when it is new or has a change below it: a changed field, a
// new entry or a list that lost an entry (ADR 0280 item 13).
export function isChangedEntry(path, changedPlaces) {
  if (!path) return false;
  const prefix = `${path}/`;
  const below = (values) => (values || []).some((value) => value.startsWith(prefix));
  return (changedPlaces?.new_entries || []).includes(path)
    || below(changedPlaces?.fields)
    || below(changedPlaces?.new_entries)
    || below(changedPlaces?.removed_from);
}

// Mark a section when its list lost an entry, including its last entry (ADR 0280 item 13).
export function isChangedList(path, changedPlaces) {
  return !!path && (changedPlaces?.removed_from || []).includes(path);
}

// One list of the proposals of all persons.
export function flatProposals(people) {
  return (people || []).flatMap((person) => person.proposals || []);
}

function proposalIndex(entries, part) {
  return entries.findIndex((entry) => entry?._cid != null && String(entry._cid) === part);
}

function proposalValue(model, parts) {
  return parts.reduce((value, part) => Array.isArray(value)
    ? value[proposalIndex(value, part)] : value?.[part], model);
}

function validProposal(model, proposal) {
  const parts = proposal.path.split('/');
  const field = parts.pop();
  const parent = proposalValue(model, parts);
  if (!parent) return false;
  if (field === '-') {
    return Array.isArray(parent) && model.link !== proposal.value.href
      && !parent.some((entry) => entry.href === proposal.value.href);
  }
  if (trimmed(parent[field])) return false;
  const credit = proposal.credit;
  return !credit || (trimmed(parent.name) === trimmed(credit.name)
    && ((parent.npub ?? null) === (credit.npub ?? null)
      || (credit.offeredKey != null && parent.npub === credit.offeredKey)));
}

export function currentPeopleProposals(people, model) {
  return (people || []).map((person) => ({
    ...person,
    proposals: (person.proposals || []).filter((proposal) => validProposal(model, proposal)),
  })).filter((person) => person.proposals.length > 0);
}

// Set each `value` at its `path`, or add it at the end of the list for a path
// that ends in `/-`. `addCids` gives a `_cid` to an added entry. The function
// changes no other field and keeps each other `_cid` (ADR 0280 item 5).
export function applyProposals(model, proposals, addCids) {
  const valid = (proposals || []).filter((proposal) => validProposal(model, proposal));
  let result = model;
  for (const proposal of valid) result = applyOne(result, proposal.path.split('/'), proposal.value, addCids);
  return result;
}

function applyOne(value, parts, nextValue, addCids) {
  const [part, ...rest] = parts;
  if (part === '-') {
    if (!Array.isArray(value) || rest.length) return value;
    return [...value, ...addCids([nextValue])];
  }
  if (Array.isArray(value)) {
    const index = proposalIndex(value, part);
    if (index < 0) return value;
    const updated = applyOne(value[index], rest, nextValue, addCids);
    return updated === value[index] ? value : value.map((entry, i) => i === index ? updated : entry);
  }
  if (!value || typeof value !== 'object') return value;
  if (!rest.length) return { ...value, [part]: nextValue };
  const updated = applyOne(value[part], rest, nextValue, addCids);
  return updated === value[part] ? value : { ...value, [part]: updated };
}

// The proposal at one `_cid` path, or null.
export function proposalAt(path, proposals) {
  return (proposals || []).find((proposal) => proposal.path === path) || null;
}

// True when a proposal is in the entry at `prefix`, for example
// `items/7/persons/`. A closed entry thus names the proposal (ADR 0280 item 2,
// ADR 0028).
export function proposalUnder(prefix, proposals) {
  return (proposals || []).some((proposal) => proposal.path.startsWith(prefix));
}

// A summary line with the words "From People" when its entry holds a proposal.
export function fromPeopleSummary(summary, hasProposal) {
  return hasProposal ? `${summary} · ${t('people-from-people')}` : summary;
}

// The actions of one saved wallet address (ADR 0207 items 53 and 54).
export function addressMenu(isDefault, hasAddress) {
  const items = [];
  if (!isDefault) items.push({ action: 'make-default', label: t('people-make-default') });
  items.push({ action: 'edit', label: t('people-edit') });
  if (hasAddress) items.push({ action: 'copy', label: t('people-copy') });
  return items;
}

// The menu of one recipient address in the value editor (ADR 0207 item 60).
export function recipientAddressMenu(recipient) {
  const items = [{ action: 'change', label: t('people-change') }];
  if (recipient.address) items.push({ action: 'copy', label: t('people-copy') });
  if (recipient.address && recipient.inPeople === false) items.push({ action: 'save', label: t('people-add-to-people') });
  return items;
}

const feedCount = (n) => t('people-feeds-count', { count: n });

// The text of the empty list of people (ADR 0203 item 37).
export const peopleEmpty = () => t('people-no-people-yet');

// The line at the top of the People page on a server (ADR 0108 item 3).
export const peopleServerNote = () => t('people-the-operator-can-read');

// The IDs of the sections of the People page, in the sequence of ADR 0203
// item 2. A section with no data is left out, but `people` always shows,
// because it gives the empty text. With no person, the suggestions come first.
export function peopleSections({ people = [], suggestions = [], changes = [], payees = [], hidden = [], server = false } = {}) {
  // On a server, the page starts with the line of ADR 0108 item 3.
  const ids = [...(server ? ['note'] : []), 'search', 'actions'];
  if (changes.length > 0) ids.push('changes');
  const hasSuggestions = suggestions.length > 0;
  if (hasSuggestions && people.length === 0) ids.push('suggestions');
  ids.push('people');
  if (hasSuggestions && people.length > 0) ids.push('suggestions');
  if (payees.length > 0) ids.push('payees');
  // The hidden suggestions are last, and only when one is hidden (ADR 0203 item 37).
  if (hidden.length > 0) ids.push('hidden');
  return ids;
}

// The title of a feed from a Map or from a plain object, or a fallback.
const titleOf = (titles, id) => {
  const found = titles instanceof Map ? titles.get(id) : (titles || {})[id];
  return found || t('people-feed-number', { id: String(id) });
};

// The text of one address. An address with "@" is a Lightning address. The
// other addresses are Lightning node keys (ADR 0203 item 83). This gives a
// display value only. `type` is the recipient type, when the caller has it.
export function addressText(key, type = '') {
  return t('people-address-of-type', { type: addressType(key, type), address: addressPart(key, type) });
}

const addressType = (key, type) => ((type ? type === 'lnaddress' : (key.address || '').includes('@')) ? 'lnaddress' : 'node');

// The address of `addressText` with no label.
export function addressPart(key, type = '') {
  const address = key.address || '';
  return addressType(key, type) === 'lnaddress' ? address : shortKey(address);
}

// The line "Pays …" of one address.
const paysText = (key, type = '') => t('people-pays-address', { type: addressType(key, type), address: addressPart(key, type) });

// The second line of a suggestion row: the first evidence.
const EVIDENCE = {
  get same_npub() { return t('people-the-same-nostr-key-is'); },
  get same_name() { return t('people-the-same-name-is-in'); },
  get same_wallet() { return t('people-the-same-wallet-is-in'); },
};

// The row of a suggestion: the name, the counts and the evidence (ADR 0203
// item 2). A count of 0 is left out.
export function suggestionRow(suggestion) {
  const counts = [];
  if (suggestion.credit_feeds > 0) counts.push(t('people-credit-in-feeds', { count: suggestion.credit_feeds }));
  if (suggestion.payee_feeds > 0) counts.push(t('people-payee-in-feeds', { count: suggestion.payee_feeds }));
  const lines = [];
  if (counts.length > 0) lines.push(counts.join(' · '));
  const first = (suggestion.evidence || [])[0];
  if ((suggestion.recipients || []).length === 0 || !EVIDENCE[first]) {
    lines.push(t('people-no-payment-address-found'));
  } else {
    lines.push(EVIDENCE[first]);
  }
  return { title: suggestion.name, lines };
}

// The recipient type of the default address of a person, from its wallets.
function defaultType(person) {
  const key = person.default_address;
  const found = (person.wallets || []).find((w) => w.key.address === key.address
    && (w.key.custom_key || null) === (key.custom_key || null)
    && (w.key.custom_value || null) === (key.custom_value || null));
  return found ? found.recipient_type : '';
}

// The number of distinct feeds of a person. A list entry gives `feeds`. A
// full entry gives the arrays `pays` and `credited`.
function feedsOf(person) {
  if (typeof person.feeds === 'number') return person.feeds;
  const ids = new Set([...(person.pays || []), ...(person.credited || [])]);
  return ids.size;
}

export const peopleFeedHint = () => t('people-an-artist-or-label-page');

export function personMarker(marker) {
  return {
    dot: marker.kind === 'person_feed' ? 'person' : marker.kind === 'page' ? (marker.role || 'feed') : null,
    className: `people-page-marker${marker.kind === 'no_person_feed' ? ' outline' : ''}`,
  };
}

export function personFeedSection(name, section) {
  if (section?.kind !== 'person_feed') {
    return {
      title: t('people-no-person-feed'),
      line: t('people-your-releases-credit', { name: String(name) }),
      buttons: [{ action: 'make', label: t('people-make-a-person-feed'), className: 'button primary' }],
    };
  }
  const pages = section.pages.map((page) => page.title || page.url || page.guid || t('people-untitled-page'));
  const written = section.written_at == null ? t('people-not-written-yet')
    : t('people-written-at', { date: displayDateTime(section.written_at * 1000) });
  const releases = pages.length
    ? t('people-lists-releases-and-pages', { count: section.release_count, pages: nameList(pages) })
    : t('people-lists-releases', { count: section.release_count });
  return {
    title: t('people-name-person-feed', { name: String(name) }),
    dot: 'person',
    line: [section.host_name && t('people-on-host', { host: section.host_name }), written, releases].filter(Boolean).join(' · '),
    buttons: [
      { action: 'open', label: t('people-open-the-feed'), className: 'button' },
      { action: 'versions', label: t('people-versions'), className: 'button' },
    ],
  };
}

export const personFeedConfirmHint = () => t('people-each-person-keeps-one-feed');

export const knownFeedNoAnswer = () => t('people-music-index-did-not-answer');

// The warning of the sheet "Make a Person Feed" for a person feed that Music
// Index already has (ADR 0335 item 20). `known` is null when Music Index did
// not answer. `anyway` is true after "Make a New Feed Anyway". The form of the
// new feed does not show before that.
export function knownPersonFeeds(known, anyway = false) {
  const lines = (known || []).map(({ guid, title, host }) => {
    const name = title || t('people-untitled-feed');
    return {
      guid,
      text: t('people-music-index-has-a-feed', { name, host: String(host) }),
      label: t('people-link-this-feed'),
      name: t('people-link-this-feed-of', { name, host: String(host) }),
      primary: !anyway,
    };
  });
  const showForm = anyway || lines.length === 0;
  return {
    hint: known === null ? knownFeedNoAnswer() : null,
    lines,
    anyway: showForm ? null : t('people-make-a-new-feed-anyway'),
    showForm,
  };
}

export function personFeedSheet(values) {
  const row = (field, title, value = true, text = null, checked = true) =>
    ({ field, value, title, text, checked });
  return [
    { title: t('people-profile-from-people'), rows: [
      row(null, values.name, null, t('people-the-name-of-the-feed')),
      ...(values.picture ? [row('picture', t('people-default-picture'), true, values.picture)] : []),
      ...values.websites.map((site) => row('websites', site, site, site === values.website ? t('people-default-website') : t('people-website'))),
      ...values.npubs.map((key) => row('npubs', shortKey(key), key, t('people-nostr-key'))),
    ] },
    { title: t('people-member-of'), rows: values.member_pages.map((page) =>
      ({ ...row('member_pages', page.title, page.feed_id), credit: { role: page.role, group: page.group, group_hint: page.group_hint } })) },
    { title: t('people-credits-it-lists', { count: values.release_count }), rows: values.releases.map((release) =>
      row('releases', release.title, release.feed_id, releaseCreditHint(release.points_elsewhere), !release.points_elsewhere)) },
    { title: t('people-payment'), rows: values.payment ? [row('payment', t('people-tips-go-to', { address: String(values.payment.address) }), true, personFeedPayment(values))] : [] },
  ].filter((group) => group.rows.length);
}

// The second line of a row of the sheet. The page keeps the rows, so a role
// gets its name at each draw.
export function personFeedRowText({ text, credit }) {
  if (!credit) return text;
  return [roleName(credit.role, credit.group), groupName(credit.group_hint)].filter(Boolean).join(' · ') || null;
}

function personFeedPayment({ payment, payment_type }) {
  if (!payment_type || payment_type === 'lnaddress') return null;
  const type = payment_type === 'node' ? t('people-node-address-2') : payment_type;
  return payment.custom_value ? `${type} · ${t('people-account-value', { account: String(payment.custom_value) })}` : type;
}

function releaseCreditHint(pointsElsewhere) {
  return pointsElsewhere ? t('people-its-credit-points-to-a') : null;
}

export function previewPersonFeedReleases(groups, releases) {
  const byId = new Map(releases.map((release) => [release.feed_id, release]));
  return groups.map((group) => ({
    ...group,
    rows: group.rows.map((row) => {
      const release = row.field === 'releases' && byId.get(row.value);
      if (!release) return row;
      return {
        ...row,
        text: releaseCreditHint(release.points_elsewhere),
        checked: row.touched ? row.checked : !release.points_elsewhere,
      };
    }),
  }));
}

// The hint for the releases that credit the person, and of which Studio has
// no copy. The person feed cannot list them until Studio reads their files.
export function unreadReleasesHint(titles = []) {
  if (!titles.length) return null;
  return t('people-studio-cannot-read-releases', { count: titles.length, titles: titles.join(', ') });
}

export function personFeedBody(groups, { confirmed, host, path, revision }) {
  const selected = (field) => groups.flatMap((group) => group.rows)
    .filter((row) => row.field === field && row.checked).map((row) => row.value);
  return { confirmed, host, path, revision,
    picture: selected('picture').length > 0, websites: selected('websites'), npubs: selected('npubs'),
    member_pages: selected('member_pages'), releases: selected('releases'), payment: selected('payment').length > 0 };
}

export function personFeedReview(body, preview) {
  return {
    disabled: !body.confirmed || body.host == null || !body.path.trim() || !preview?.count,
    label: preview?.count ? reviewLabel(preview.count) : t('people-review'),
  };
}

// The row of a person: the title, the lines and the count (ADR 0203 item 37).
export function personRow(person) {
  const lines = [];
  const role = roleName(person.usual_role, person.usual_group);
  if (role) lines.push(role);
  const wallets = (person.wallets || []).length;
  if (person.default_address) {
    const more = wallets >= 2 ? ` · ${t('people-wallets-count', { count: wallets })}` : '';
    lines.push(`${paysText(person.default_address, defaultType(person))}${more}`);
  } else {
    lines.push(t('people-no-payment-address'));
  }
  return { title: displayName(person), lines, markers: person.markers || [], count: feedCount(feedsOf(person)) };
}

// Open the existing person editor with a pending page link (ADR 0334).
export function linkItView(personId, feedId) {
  return { name: 'person', id: personId, tab: 'profile', linkFeedId: feedId };
}

// Use the same pending change as FindForm. This function sends no request.
export function memberLinkPatch(values, page) {
  if (!page) return null;
  const id = String(page.id);
  if (values.members.includes(id)) return null;
  return { members: [...values.members, id], ...linkName(values, page.title) };
}

// The name that Studio shows for a person (ADR 0182 items 13 and 14).
export function displayName(person) {
  const nickname = String(person.nickname ?? '').trim();
  return nickname || person.name;
}

// The view of the sheet "Add a Person" (ADR 0192 items 4 and 5).
export function addPersonView(people, query) {
  const text = String(query ?? '').trim();
  const searching = text.length >= 2;
  const already = searching ? (people || []).filter((person) => nameMatches([
    person.name, person.nickname, ...(person.credit_names || []).map((credit) => credit.name),
  ], text))
    .map((person) => ({ person, name: displayName(person) })) : [];
  return { searching, already, button: t('people-add-the-person'), disabled: text === '' };
}

// The values that a selected artist or label page fills in the sheet "Add a
// Person" (ADR 0192 item 3). `release` is the search row of a release, and a
// release gives no values. `row` is the search row of the selected page.
export function addPersonSelection(values, release, row) {
  if (release || !row) return null;
  const title = values.title || row.title || '';
  return {
    name: title, img: values.image_url || '', href: values.website || '', feed_guid: row.feed_guid, title,
    feed_url: values.feed_url || '', page_img: values.image_url || '', page_href: values.website || '',
  };
}

const pagesForSave = (pages) => pages.map(({ feed_guid, title }) => ({ feed_guid, title }));

// The request that adds a person with the selected page link. The core saves
// the two in one transaction, so a second try makes no second person.
export function addPersonPlan(fields, link = null, feeds = []) {
  // Only a selected Music Index page supplies a source (ADR 0199 item 5).
  // The source data stays in the link, so a removed link sends no source.
  const own = { name: fields.name, img: fields.img, href: fields.href };
  const createFields = link && link.feed_id === undefined && link.feed_guid
    ? { ...own, feed_guid: link.feed_guid, title: link.title, feed_url: link.feed_url, page_img: link.page_img, page_href: link.page_href }
    : own;
  const body = addPersonBody(createFields);
  if (!link) return { method: 'POST', path: '/people', body };
  const change = link.feed_id !== undefined
    ? { members: [link.feed_id] }
    : pickLink(link, feeds, { members: [], pages: [] });
  const links = change.members ? { members: change.members.map(Number) } : { pages: pagesForSave(change.pages) };
  return { method: 'POST', path: '/people', body: { ...body, links } };
}

// The collection pages for both entry points of the person link sheet (ADR
// 0294 items 4 to 9a). The pages are the choices of `linkChoices`. A page is in
// the first group when its title is the name, the nickname or a credit name of
// the person. This is a display aid, not a feed rule.
export function personPageLinkModel(person, feeds, linked = []) {
  const byId = new Map((feeds || []).map((feed) => [String(feed.id), feed]));
  const names = [person?.name, person?.nickname, ...(person?.credit_names || []).map((entry) => entry.name)];
  const keys = new Set(names.map((name) => sortKey(name ?? '')).filter(Boolean));
  const pages = linkChoices(feeds, linked).map(([id, label]) => {
    const feed = byId.get(id);
    return { id, label, title: (feed && feed.title) || t('people-untitled-feed'), type: feed && (feed.publisher_roles || []).length > 0 ? firstRole(feed) : '' };
  });
  const matching = pages.filter((page) => keys.has(sortKey(page.title)));
  const other = pages.filter((page) => !keys.has(sortKey(page.title)));
  return {
    matchingTitle: t('people-pages-with-this-name'),
    emptyText: t('people-no-page-has-the-name', { name: String(person?.name || '') }),
    matching,
    other,
    otherTitle: t('people-other-pages-in-your-collection', { count: other.length }),
  };
}

// A page in the first group links directly. A page in the fold needs consent (ADR 0294 item 9).
export const personPageNeedsConfirmation = (page, matching) => !matching.some((item) => item.id === page.id);

// The name that starts the key search from a person page (ADR 0294 item 13).
export const nostrStartQuery = (name) => String(name ?? '');

// The start state of the sheet "Check: {name}" (ADR 0203 item 40). An item
// with a different name starts not selected. The sheet has `memberOf` as text.
// `profiles` is the result of `profileMap`, or null before it is known. A key
// whose profile name differs from the name starts not selected (ADR 0203
// item 18).
export function makePersonStart(suggestion, profiles = null) {
  const npubs = [...new Set((suggestion.credits || []).map((c) => c.npub).filter(Boolean))];
  return {
    name: suggestion.name,
    credits: (suggestion.credits || []).map((item) => ({ item, checked: item.same_name !== false })),
    websites: websiteRows(suggestion.credits || [], (suggestion.credits || []).filter((item) => item.same_name !== false), null),
    recipients: (suggestion.recipients || []).map((item) => ({ item, checked: item.same_name !== false })),
    keys: npubs.map((item) => ({ item, checked: keyWarning(item, profiles, suggestion.name) === null })),
    memberOf: '',
  };
}

// The state of the sheet after the profiles arrive. A key with a warning is
// not selected. The other keys keep their state.
export const withProfiles = (state, profiles) => ({
  ...state,
  keys: state.keys.map((r) => (keyWarning(r.item, profiles, state.name) === null ? r : { ...r, checked: false })),
});

// The body of `POST /people/suggestions/make`. Only the checked items go in.
export function makePersonBody(state) {
  const memberOf = String(state.memberOf ?? '').trim();
  return {
    name: state.name,
    credits: state.credits.filter((r) => r.checked).map((r) => [r.item.name, r.item.href, r.item.npub]),
    websites: (state.websites || []).filter((r) => r.checked).map((r) => r.website),
    recipients: state.recipients.filter((r) => r.checked).map((r) => [r.item.key, r.item.recipient_type]),
    keys: state.keys.filter((r) => r.checked).map((r) => r.item),
    member_of: memberOf === '' ? null : Number(memberOf),
  };
}

// ADR 0281 items 7 and 9: group selected credits by the website the core gave.
export function websiteRows(credits, selected, person, previous = []) {
  const selectedItems = new Set(selected || []);
  const had = new Map((person?.websites || []).map((value) => [typeof value === 'string' ? value : value.value, true]));
  const counts = new Map();
  for (const credit of credits || []) {
    if (!selectedItems.has(credit) || !credit.website || had.has(credit.website)) continue;
    counts.set(credit.website, (counts.get(credit.website) || 0) + 1);
  }
  const old = new Map((previous || []).map((row) => [row.website, row.checked]));
  const rows = [];
  for (const credit of credits || []) {
    const website = credit.website;
    if (!website || !counts.has(website) || rows.some((row) => row.website === website)) continue;
    const count = counts.get(website);
    rows.push({ website, count, title: website, line: t('people-credits-count', { count }), checked: old.has(website) ? old.get(website) : true });
  }
  return rows;
}

// The rows of the feeds in a sheet of an operation. Each row starts selected
// (ADR 0203 items 64 and 74). `places` is the list `places` of a person.
export function sheetFeeds(places, titles) {
  return (places || []).map((place) => {
    // Each line names the tracks, or the channel (ADR 0143).
    const where = (places) => ((places || []).length > 0 ? ` · ${placeText(places)}` : '');
    const lines = (place.pays || []).map((key, i) => `${paysText(key)}${where((place.pay_places || [])[i])}`);
    const roles = roleNamesOf(place.roles);
    if (roles.length > 0) lines.push(`${t('people-credited-as-roles', { roles: roles.join(', ') })}${where(place.role_places)}`);
    else if ((place.roles || []).length > 0) lines.push(`${t('people-credited')}${where(place.role_places)}`);
    return { id: place.feed_id, title: titleOf(titles, place.feed_id), lines, checked: true };
  });
}

// The IDs of the selected rows.
export const checkedIds = (rows) => rows.filter((r) => r.checked).map((r) => r.id);

// A copy of the rows with the selection of one row turned over.
export const toggledRow = (rows, id) => rows.map((r) => (r.id === id ? { ...r, checked: !r.checked } : r));

// The text of the primary button of a sheet (ADR 0203 item 79).
export const reviewLabel = (n) => t('people-review-in-feeds', { count: n });

// The `PersonOperation` for the route (task 064). The core checks each value.
export function operationBody(kind, fields) {
  switch (kind) {
    case 'use_address':
      return { kind, key: fields.key };
    case 'rename':
      return { kind, name: fields.name, payment: !!fields.payment, credit: !!fields.credit };
    case 'add_to_releases': {
      const percent = String(fields.percent ?? '').trim();
      return {
        kind,
        payee_percent: fields.payee && percent !== '' ? Number(percent) : null,
        credit: !!fields.credit,
        support_link: fields.supportLink ?? null,
      };
    }
    case 'remove':
      return { kind, payee: !!fields.payee, credit: !!fields.credit };
    default:
      throw new Error(`The operation ${kind} is not an operation of a person. Use use_address, rename, add_to_releases or remove.`);
  }
}

const PART_ORDER = ['payee', 'credit', 'support_link'];

// The parts of an outcome, from the top level or the `parts` list.
const partsOf = (outcome) => outcome.parts || [];
const causeName = (cause) => (typeof cause === 'string' ? cause : (cause && cause.cause) || '');

// The result line of the sheet "Add to All Releases" (ADR 0203 item 77),
// from the outcomes of the preview. A count of 0 is left out. The core gives
// each outcome. This function only counts.
export function addResultLine(outcomes) {
  const selected = PART_ORDER.filter((p) => outcomes.some((o) => partsOf(o).some((x) => x.part === p)));
  const pieces = [];
  if (outcomes.length > 0) pieces.push(t('people-releases-count', { count: outcomes.length }));
  for (const part of selected) {
    const n = outcomes.filter((o) => partsOf(o).some((x) => x.part === part && x.changed)).length;
    if (n > 0) pieces.push(t('people-releases-get-part', { count: n, part }));
  }
  const already = outcomes.filter((o) => {
    const parts = partsOf(o);
    return selected.every((part) => {
      const x = parts.find((y) => y.part === part);
      return x && !x.changed && causeName(x.cause).startsWith('has_');
    });
  }).length;
  if (selected.length > 0 && already > 0) pieces.push(t('people-releases-have-already', { count: already, parts: selected.length }));
  return pieces.join(' · ');
}

// ---- The People page (ADR 0203 items 36, 38 and 79) ----

function addressMatches(addresses, query) {
  const wanted = String(query ?? '').trim().toLowerCase();
  return addresses.some((address) => String(address ?? '').toLowerCase().includes(wanted));
}

// The initials of a name, for a person with no picture.
export function initials(name) {
  return String(name ?? '').split(/\s+/).filter(Boolean).map((w) => Array.from(w)[0]).slice(0, 2).join('').toUpperCase();
}

// The search checks the name, wallet addresses and Nostr keys.
export function personMatches(person, query) {
  const addresses = [...(person.wallets || []).map((w) => w.key.address), ...(person.keys || []).map((k) => k.npub)];
  return nameMatches([person.name], query) || addressMatches(addresses, query);
}

// True when a wallet with no person matches the text of the search field.
export function payeeMatches(payee, query) {
  const addresses = [payee.address, ...(payee.addresses || []).map((a) => a.address)];
  return nameMatches([payee.name], query) || addressMatches(addresses, query);
}

export const filterPeople = (people, query) => (people || []).filter((p) => personMatches(p, query));
export const filterPayees = (payees, query) => (payees || []).filter((p) => payeeMatches(p, query));

// The wallets of `GET /recipients` that have no person (ADR 0203 item 37), by
// name. A wallet with no name comes after the names, by its first address (musicindex ADR 0053 R-LIST-12).
export function payeesWithNoPerson(recipients) {
  const named = (r) => (r.name && r.name.trim() !== '' ? 0 : 1);
  return (recipients || []).filter((r) => r.saved_id === null || r.saved_id === undefined)
    .sort((a, b) => named(a) - named(b) || compareNames(recipientLabel(a), recipientLabel(b)));
}

// The sorts of the People list. The first sort is the default (musicindex
// ADR 0053 R-LIST-9, ADR 0153).
const PEOPLE_SORTS = ['az', 'newest'];

// The People list in the order of `sort`, reversed when `reversed` is true
// (musicindex ADR 0054 R-LIST-13). "A to Z" gives the letter groups of its
// rows, and the letters follow the rows. The sort and the letters use the
// shown name of ADR 0182 item 14. "Newest" gives the person that the
// user added last first.
export function peopleOrder(people, { sort, reversed } = {}) {
  const chosen = PEOPLE_SORTS.includes(sort) ? sort : PEOPLE_SORTS[0];
  const sorted = chosen === 'az'
    ? (people || []).slice().sort((a, b) => compareNames(displayName(a), displayName(b)) || a.id - b.id)
    : (people || []).slice().sort((a, b) => (b.created_at ?? 0) - (a.created_at ?? 0) || b.id - a.id);
  if (reversed === true) sorted.reverse();
  return {
    sort: chosen,
    sorts: PEOPLE_SORTS,
    reversed: reversed === true,
    people: sorted,
    letters: chosen === 'az' ? letterGroups(sorted.map((p) => ({ id: p.id, title: displayName(p) }))) : null,
  };
}

// The change sets of `GET /change-sets` that are not closed.
export const openChanges = (sets) => (sets || []).filter((s) => s.open);

// The title of the operation of a change set. The page "Review the changes"
// and the list "Changes to write" use it (ADR 0203 items 37 and 79).
export function changeTitle(operation) {
  switch (operation && operation.kind) {
    case 'move_pages': {
      const names = operation.page_names || [];
      const target = String(operation.target_name);
      const moved = operation.release_title || (names.length === 1 ? names[0] : null);
      if (moved !== null) return t('people-move-to-target', { moved: String(moved), target });
      const role = operation.role === 'artist' ? 'artist' : 'label';
      return t('people-move-pages-to-target', { count: names.length, role, target });
    }
    // The change set of the Catalog (ADR 0254 item 34).
    case 'catalog': return t('people-changes-in-the-catalog');
    // A new public address of one file host (ADR 0348 item 6).
    case 'move_releases': return operation.from != null && operation.from === operation.to ? t('people-change-the-public-address') : t('people-move-all-releases');
    case 'change_address': return t('people-change-address');
    case 'rename': return t('people-rename');
    case 'remove': return t('people-remove');
    case 'add': return t('people-add-to-all-releases');
    case 'use_lnaddress': return t('people-use-the-lnurl-address');
    case 'use_address': return t('people-use-this-address');
    case 'rename_person': return t('people-rename');
    case 'add_to_releases': return t('people-add-to-all-releases');
    // The credit of a member on its artist or label feed (ADR 0118 item 12).
    case 'credit_feed': return t('people-add-to-the-credits');
    // A target with no feed is a person feed outside the collection.
    case 'link_person_feed':
      if (operation.target.feed_id === null) return t('people-link-a-person-feed');
      return operation.target.new ? t('people-make-a-person-feed-2') : t('people-add-to-the-person-feed');
    case 'remove_person': return t('people-remove');
    case 'correct': return t('people-correct-the-feeds');
    default: return t('people-change-2');
  }
}

// The row of a change set in "Changes to write". `people` is the list of
// people, and `payees` is the list of wallets, for the name of the subject.
export function changeRow(set, people = [], payees = []) {
  let who = '';
  if (set.operation && set.operation.kind === 'move_pages') {
    return { title: changeTitle(set.operation), text: t('people-feeds-to-write', { count: set.remaining_write_count ?? 0 }) };
  } else if (set.operation && set.operation.kind === 'move_releases') {
    who = t('people-from-name-to-name', { from: String(set.operation.from_name), to: String(set.operation.to_name) });
  } else if (set.person_id != null) {
    const person = people.find((p) => p.id === set.person_id);
    who = person ? person.name : t('people-a-person');
  } else {
    const key = set.recipient || {};
    const same = (a, b) => (a || '') === (b || '');
    const found = payees.find((r) => r.address === key.address && same(r.custom_key, key.custom_key) && same(r.custom_value, key.custom_value));
    who = found && found.name && found.name.trim() !== '' ? found.name : key.address || t('people-a-wallet');
  }
  return { title: `${changeTitle(set.operation)} · ${who}`, text: t('people-feeds-to-write', { count: set.remaining_write_count ?? 0 }) };
}

// The view of a change set. A move belongs to File hosts (ADR 0148 item 17).
// A page move and a change in the Catalog belong to Overview (finding 50 of
// docs/reviews/2026-11-23-ui-findings.md).
export function changeSetView(set) {
  const kind = set.operation && set.operation.kind;
  return kind === 'move_releases' ? { name: 'change-set', id: set.id, area: 'hosts' }
    : kind === 'move_pages' || kind === 'catalog' ? { name: 'change-set', id: set.id, area: 'releases' }
      : { name: 'change-set', id: set.id };
}

// The view that opens after Discard: the page of the person of a person
// change set, else the People page (ADR 0203 item 79). A Catalog change set
// goes back to the open page, else to Overview (UI finding 92).
export function afterDiscard(set, feeds = [], returnView = null) {
  if (set && set.operation && set.operation.kind === 'move_releases') return { name: 'hosts' };
  if (set && set.operation && set.operation.kind === 'move_pages') {
    // Only an old record has this kind, and it has no ID of the target page.
    const matches = feeds.filter((feed) => isPublisher(feed)
      && (feed.title || feed.path || `Page ${feed.id}`) === set.operation.target_name);
    return matches.length === 1 ? { name: 'feed', id: matches[0].id } : { name: 'overview' };
  }
  if (set && set.operation && set.operation.kind === 'catalog') {
    return returnView?.name === 'feed' && feeds.some((feed) => feed.id === returnView.id)
      ? { name: 'feed', id: returnView.id }
      : { name: 'overview' };
  }
  if (set?.operation?.kind === 'link_person_feed' && set.person_id != null) {
    return { name: 'person', id: set.person_id, tab: 'feeds' };
  }
  return set && set.person_id != null ? { name: 'person', id: set.person_id } : { name: 'people' };
}

// The view in the place of the page of a person that is gone: Back can open
// the page of a person after a merge or a delete. `merged` maps the ID of a
// merged person to the ID of the person that kept its items.
export const afterMissing = (id, merged) => (merged.has(String(id)) ? { name: 'person', id: merged.get(String(id)) } : { name: 'people' });

// Each publisher feed, A to Z, as [value, label] pairs, for the menu "Artist
// or label" of an operation. A feed with a role shows its first role, for
// example "HeyCitizen · Artist" (ADR 0203 item 46).
export function memberChoices(feeds) {
  return (feeds || []).filter((f) => f.medium === 'publisher')
    .sort((a, b) => compareNames(a.title, b.title))
    .map((f) => {
      const title = f.title || t('people-untitled-feed');
      return [String(f.id), (f.publisher_roles || []).length > 0 ? `${title} · ${firstRole(f)}` : title];
    });
}

// The first role of a feed, as the label of its type.
const firstRole = (feed) => feedKind(feed).label?.split(' · ')[0] || '';

// ---- The profiles of Nostr keys (ADR 0203 items 38, 57 and 58) ----

export const noProfile = () => t('people-no-nostr-profile-found');
export const nip05Ok = () => t('people-nip-05-checked');

// The body of `POST /nostr/resolve`: each key one time, 50 keys at most.
export const resolveBody = (npubs) => ({ npubs: [...new Set((npubs || []).filter(Boolean))].slice(0, 50) });

// A Map from key to profile, from the answer of `POST /nostr/resolve`.
export const profileMap = (profiles) => new Map((profiles || []).map((p) => [p.npub, p]));

// The profile of a key from `profileMap`, or null before the answer or when
// the answer failed.
const profileOf = (npub, profiles) => (profiles instanceof Map ? profiles.get(npub) || null : null);

// The profile name of a key, or '' with no profile name.
export const profileName = (npub, profiles) => ((profileOf(npub, profiles) || {}).name || '').trim();

// The warning of ADR 0203 item 58 for a key, or null. A key with no profile
// name has no warning, and a profile name that contains the name has none.
export function keyWarning(npub, profiles, name) {
  const found = profileName(npub, profiles);
  const wanted = nameMatchKey(name);
  // A name of symbols only has an identity key and no match form, so the
  // identity key of the profile name also counts.
  if (found === '' || wanted === '' || [nameMatchKey(found), sortKey(found)].some((key) => key.includes(wanted))) return null;
  return t('people-the-profile-name-is-not', { name: String(name) });
}

// The row of a Nostr key: the profile name and the short key, or the short
// key only while the profiles load or when they failed (ADR 0203 item 38).
// `picture` is the address of the profile picture, or null. `short` is the
// short key, which the row keeps on one line.
export function keyRow(npub, profiles, name = '') {
  const short = shortKey(npub);
  const profile = profileOf(npub, profiles);
  if (!profile) return { title: short, short, mono: true, picture: null, lines: [], warning: null };
  if (!profileName(npub, profiles)) {
    return { title: short, short, mono: true, picture: profile.picture || null, lines: [noProfile()], warning: null };
  }
  const lines = [short];
  if (profile.nip05_ok) lines.push(nip05Ok());
  return { title: profile.name.trim(), short, mono: false, picture: profile.picture || null, lines, warning: keyWarning(npub, profiles, name) };
}

// The note of a suggested Lightning address of a profile (task 067d item 4).
export function profileAddressNote(npub, profiles) {
  const short = shortKey(npub);
  const name = profileName(npub, profiles);
  return name ? t('people-profile-address-of-name', { name, short }) : t('people-profile-address-of-key', { short });
}

// The row of a credit in the sheet "Check: {name}".
// The release is the title, then one line for each role with its places, as a
// credit row of "More from your feeds" has (ADR 0203 item 43, ADR 0203 item 54).
// `feeds` is the feed list of the shell.
export function creditItemRow(item, titles, feeds = null) {
  const where = creditWhere(item, titles, feeds);
  const lines = [...where.lines];
  // A credit with no places in the index names its roles.
  if (lines.length === 0 && (item.roles || []).length > 0) lines.push(roleNamesOf(item.roles).join(', '));
  if (item.same_name === false) lines.push(t('people-credited-as-quoted', { name: String(item.name) }));
  return { title: where.title, lines };
}

// The row of a payment address in the sheet "Check: {name}".
export function payeeItemRow(item) {
  const count = (item.feeds || []).length;
  const lines = [feedCount(count)];
  if (item.same_name === false) lines[0] += ` · ${t('people-the-name-in-that-feed', { name: String(item.name) })}`;
  return { title: addressText(item.key, item.recipient_type), lines };
}

// The row of a Nostr key in the sheet "Check: {name}".
export const keyItemRow = (npub, profiles = null, name = '') => {
  const row = keyRow(npub, profiles, name);
  return { ...row, lines: [...row.lines, t('people-in-a-credit-of-the')] };
};

// A copy of the state of the sheet with one item turned over. `group` is
// `credits`, `recipients` or `keys`.
export function toggledItem(state, group, index) {
  return { ...state, [group]: state[group].map((r, i) => (i === index ? { ...r, checked: !r.checked } : r)) };
}

// The body of `POST /people/suggestions/dismiss`.
export const dismissBody = (suggestion) => ({ identity: suggestion.identity, items: suggestion.item_keys || [] });

// The body of `POST /people` from the sheet "Add a Person".
export const addPersonBody = (fields) => {
  const values = typeof fields === 'object' && fields !== null ? fields : { name: fields };
  const img = String(values.img ?? '').trim();
  const href = String(values.href ?? '').trim();
  const source = values.feed_guid && values.title ? {
    feed_guid: values.feed_guid, title: values.title, feed_url: values.feed_url || '',
    img_source: img === String(values.page_img ?? '').trim(),
    href_source: href === String(values.page_href ?? '').trim(),
  } : null;
  return {
    name: String(values.name ?? '').trim(),
    ...(values.img !== undefined || values.href !== undefined ? { img, href } : {}),
    ...(source ? { source } : {}),
  };
};

// The body of `POST /people` for a new person with one wallet. `wallet` is the
// body of `POST /people/{id}/wallets`.
export const addPersonWithWalletBody = (name, { recipient_type, ...key }) => ({
  ...addPersonBody(name), links: { wallets: [{ key, recipient_type }] },
});

// ---- The page of a person and its sheets (ADR 0203 items 44, 64, 49, 74, 75, 76, 77, 78 and 79, task 065c) ----

// The key of an address as the value of a select menu, and back.
export const keyValue = (key) => JSON.stringify([key.address, key.custom_key || '', key.custom_value || '']);
export function keyFromValue(value) {
  const [address, customKey, customValue] = JSON.parse(value);
  return { address, custom_key: customKey === '' ? null : customKey, custom_value: customValue === '' ? null : customValue };
}

// The type of a member of a wallet. An address with "@" is a Lightning
// address when the member gives no type.
const isLnaddress = (m) => (m.recipient_type ? m.recipient_type === 'lnaddress' : (m.address || '').includes('@'));

// The parts of the line of one address (ADR 0203 item 83). `full` shows a
// node key in full. A node of a shared provider names the provider. `type` is
// the code of the label "LNURL address" or "Node address".
export function memberLine(member, full = true) {
  const account = member.custom_value || null;
  const canUse = isLnaddress(member) && member.canUse;
  const suffix = Number(member.feeds) > 0 && member.showFeedCount
    ? ` · ${t('people-feeds-pay-this', { count: Number(member.feeds) })}` : null;
  const withSuffix = (line) => suffix ? { ...line, suffix } : line;
  if (canUse) return withSuffix({ label: t('people-can-use'), address: member.address, account: null });
  if (isLnaddress(member)) return withSuffix({ label: t('people-lnurl-address'), type: 'lnaddress', address: member.address, account: null });
  if (member.provider) return withSuffix({ label: t('people-provider-node', { provider: String(member.provider) }), address: full ? member.address : null, account });
  // The account names the wallet on a shared node, so the line keeps it.
  return withSuffix({ label: t('people-node-address-2'), type: 'node', address: full ? member.address : shortKey(member.address), account });
}

export function closedNodeWarning(member) {
  if (member.node_closed !== true) return null;
  return member.provider
    ? t('people-this-provider-node-is-closed', { provider: String(member.provider) })
    : t('people-this-node-is-closed');
}

// One line of text for an address, for a select menu.
// A line of a payee with " · fee" when `GET /recipients` marks the member
// as a fee in one or more feeds (the mockups of ADR 0203).
export const withFee = (text, member) => (member && member.fee ? `${text} · ${t('people-fee')}` : `${text}`);

export function memberText(member) {
  const { label, address, account, suffix } = memberLine(member, false);
  const first = address ? t('people-label-and-address', { label, address }) : label;
  return `${[first, account && t('people-account-value', { account: String(account) })].filter(Boolean).join(' · ')}${suffix || ''}`;
}

const sameParts = (a, b) => a.address === b.address && (a.custom_key || '') === (b.custom_key || '')
  && (a.custom_value || '') === (b.custom_value || '');

// The wallets of a person, each with its addresses. A wallet gives its
// `members` (ADR 0207 item 38). `recipients` is the list of `GET /recipients`.
// It gives the provider and the feed count of an address. A wallet with no
// `members` gives its own key as its one address.
export function walletGroups(person, recipients) {
  const listed = (recipients || []).flatMap((r) => r.addresses || []);
  return (person.wallets || []).map((wallet) => {
    const given = wallet.members && wallet.members.length > 0
      ? wallet.members
      : [{ key: wallet.key, recipient_type: wallet.recipient_type }];
    const members = given.map((m) => {
      const entry = listed.find((l) => sameParts(l, m.key));
      const key = { address: m.key.address, custom_key: m.key.custom_key ?? null, custom_value: m.key.custom_value ?? null };
      const member = { ...key, recipient_type: m.recipient_type };
      if (entry) member.node_closed = entry.node_closed;
      if (entry && entry.provider) member.provider = entry.provider;
      if (entry && entry.fee) member.fee = entry.fee;
      return { key, member, count: entry ? entry.feeds || 0 : 0 };
    });
    members.sort((x, y) => isLnaddress(y.member) - isLnaddress(x.member));
    return { id: wallet.id, members };
  });
}

// The menu entries for each address of each wallet, as [value, text].
export const addressOptions = (groups) => groups.flatMap((g) => g.members.map((m) => [keyValue(m.key), memberText(m.member)]));

// The default address of a person shows on its own row (ADR 0139). `value` is
// the value of `keyValue`, or an empty text with no default.
export const isDefaultAddress = (key, value) => keyValue(key) === value;
// The wallets and the addresses with the default address first (ADR 0139 item 7).
export function defaultFirst(groups, value) {
  const rank = (m) => (isDefaultAddress(m.key, value) ? 0 : 1);
  return groups
    .map((g) => ({ ...g, members: [...g.members].sort((x, y) => rank(x) - rank(y)) }))
    .sort((x, y) => rank(x.members[0]) - rank(y.members[0]));
}
export const defaultHint = () => t('people-add-a-recipient-uses-default');

// The roles of a credit name, with the usual role of the person first and in
// brackets, when the credit name has that role (ADR 0140 item 7).
export function roleText(roles, usualRole, usualGroup) {
  const names = roleNamesOf(roles);
  // The comparison uses the text of the feed. A role of the user can have the
  // text of a shown name in a different language.
  const wanted = compared(usualRole);
  const same = wanted ? (roles || []).filter(({ role }) => compared(role) === wanted) : [];
  // The group tells two roles with the same text apart. A credit or a person
  // with no group matches on the role only.
  const wantedGroup = groupKey(usualGroup);
  const found = same.find(({ group }) => groupKey(group) === wantedGroup)
    ?? same.find(({ group }) => !groupKey(group) || !wantedGroup);
  if (!found) return names.join(', ');
  const first = roleName(found.role, found.group);
  return [`[${first}]`, ...names.filter((name) => name !== first)].join(', ');
}

// The text of an information address, with no scheme and no last slash.
const webText = (address) => String(address).replace(/^https?:\/\//, '').replace(/\/$/, '');

// The labeled row of a Nostr key. `value` is the profile name, or the short key
// with no profile. `sub` holds the other lines.
function nostrAttribute(row, notes = []) {
  const named = !row.mono;
  return { id: 'nostr', icon: 'zap', label: 'Nostr', value: named ? row.title : row.short, mono: !named,
    sub: [...(named ? [row.short] : []), ...row.lines.filter((line) => line !== row.short), ...notes] };
}

// The rows of credit names in the fold "Credited as" (ADR 0276 items 9 to 11).
export function creditNameRows(person) {
  const uses = new Map((person.credit_name_uses || []).map((u) => [u.id, u]));
  return (person.credit_names || []).map((c) => {
    const use = uses.get(c.id) || { feeds: 0, credits: 0, roles: [] };
    const used = use.feeds > 0 ? `${feedCount(use.feeds)} · ${t('people-credits-count', { count: use.credits })}` : t('people-no-feed-yet');
    const attributes = [
      { id: 'feeds', icon: 'disc', label: t('people-used-in'), value: used, sub: [] },
      ...(use.roles.length > 0 ? [{ id: 'roles', icon: 'tag', label: t('people-roles'), value: roleText(use.roles, person.usual_role, person.usual_group), sub: [] }] : []),
    ];
    return {
      key: `c${c.id}`, title: c.name, attributes,
      // The initials come from the name, not from the title with the website.
      picture: null, warning: null, creditId: c.id, name: c.name,
    };
  });
}

// The rows of the person's keys in the fold "Credited as" (ADR 0276 items 9,
// 12 and 13).
export function keyRows(person, profiles = null) {
  const uses = new Map((person.key_uses || []).map((use) => [use.id, use]));
  const noKey = person.credits_with_no_key || 0;
  const noKeyLine = t('people-credits-with-no-key', { count: noKey });
  return (person.keys || []).map((key) => {
    const use = uses.get(key.id) || { credits: 0 };
    const row = keyRow(key.npub, profiles, person.name);
    return {
      key: `k${key.id}`, title: row.mono ? t('people-nostr-key') : row.title,
      attributes: [
        { id: 'feeds', icon: 'disc', label: t('people-used-in'), value: use.credits > 0 ? t('people-credits-count', { count: use.credits }) : t('people-no-credit-yet'), sub: noKey > 0 ? [noKeyLine] : [] },
        nostrAttribute(row, [keyEvidenceText(key.evidence)].filter(Boolean)),
      ],
      picture: row.picture, warning: row.warning, npub: key.npub, keyId: key.id,
    };
  });
}

// The summary line of the fold "Credited as" (ADR 0140 item 1).
export function creditFoldSummary(person) {
  // The Nostr keys are in the tab Profile, not in this fold (ADR 0281 item 15).
  const names = person.credit_names || [];
  const name = sortKey(person.name ?? '');
  const first = names.find((c) => sortKey(c.name ?? '') === name) || names.find((c) => c.name);
  return {
    title: t('people-credited-as-name', { name: String(first ? first.name : person.name) }),
    line: names.length > 0 ? t('people-names-count', { count: names.length }) : '',
  };
}
export function creditFoldHint(person) {
  const hasBracketedRole = creditNameRows(person).some((row) => row.attributes.some((attribute) =>
    attribute.id === 'roles' && attribute.value.startsWith('[')));
  return hasBracketedRole ? t('people-how-studio-recognizes-with-brackets') : t('people-how-studio-recognizes-this-person');
}

// The text of the count of feeds of an address.
export const usedText = (count) => (count > 0 ? feedCount(count) : t('people-not-used'));

// The text for the evidence of a Nostr key of a person.
// A key that the user added has no text (ADR 0228 item 17).
export function keyEvidenceText(evidence) {
  switch (evidence) {
    case 'keysend': return t('people-found-in-a-lookup-of');
    case 'nostr': return t('people-found-in-a-nostr-profile');
    default: return '';
  }
}

// The navigation row "Check your feeds" on the page of a person (ADR 0203
// item 12). `needs_correction` is the count from `GET /people/{id}`. A line
// with `error` shows in the error color.
export function checkRow(person) {
  const pays = (person.pays || []).length;
  const credited = (person.credited || []).length;
  const bad = person.needs_correction || 0;
  return {
    title: t('people-check-your-feeds'),
    // The row gives only the state of the check. The section "Where this
    // person is" lists the feeds (ADR 0203 item 63).
    lines: [
      bad > 0 ? { text: t('people-feeds-need-a-correction', { count: bad }), error: true } : { text: t('people-each-feed-is-correct'), error: false },
    ],
    count: feedCount(feedsOf(person)),
  };
}

// The only row at the start of Profile is the feed check (ADR 0294 items 1 and 2).
export function profileRows(person) {
  return [{ ...checkRow(person), tab: 'check' }];
}

// ---- The section "Where this person is" (ADR 0203) ----

// The values that say where the places of a list are: the channel ("the
// album"), the tracks ("12 tracks"), or both.
function whereValues(places, kind) {
  const channel = places.some((p) => p.kind === 'channel');
  const count = places.filter((p) => p.kind !== 'channel').length;
  const tracksOrBoth = count > 0 ? 'both' : 'channel';
  return { where: channel ? tracksOrBoth : 'tracks', count, kind };
}

// The summary line of a feed: where it pays and where it credits the person,
// for example "Paid on the album and 12 tracks · Credited as vocalist on 2
// tracks" (ADR 0203 item 60).
export function whereSummary(places, kind) {
  const list = places || [];
  const paid = list.filter((p) => p.pays);
  const credited = list.filter((p) => (p.roles || []).length > 0);
  const roles = roleNamesOf(credited.flatMap((p) => p.roles));
  const parts = [
    paid.length > 0 && t('people-paid-on', whereValues(paid, kind)),
    credited.length > 0 && t('people-credited-as-on', { roles: nameList(roles), ...whereValues(credited, kind) }),
  ].filter(Boolean);
  return parts.length > 0 ? parts.join(' · ') : t('people-in-this-feed');
}

// The name of a place: the type of the feed for the channel, or the number
// and the title of the track.
function placeName(place, kind) {
  if (place.kind === 'channel') return t('people-kind-title', { kind });
  const title = (place.title || '').trim();
  if (kind === 'podcast') return title || t('people-untitled-item');
  const track = title || t('people-untitled-track');
  return place.number ? `${place.number} ${track}` : track;
}

// The line of one place: its name, the split of the person and the roles of
// the person there (ADR 0203 item 61).
export function whereLine(place, kind) {
  const split = place.pays ? (place.percent === null || place.percent === undefined ? t('people-paid') : t('people-percent-split', { percent: percentText(place.percent) })) : null;
  const detail = [split, ...roleNamesOf(place.roles), place.no_key > 0 && t('people-no-nostr-key')].filter(Boolean).join(' · ');
  const links = (place.credit_links || []).map(({ state, source }) => ({
    text: [state.label, source].filter(Boolean).join(' · '),
    help: state.help_text,
  }));
  return { label: placeName(place, kind), detail, ...(links.length ? { links } : {}) };
}

// The label of the button that writes the key of the person in the credits
// of one feed that have no key (ADR 0272 item 5).
export function writeKeyLabel(count) {
  return t('people-write-the-key-in-credits', { count });
}

// The remove button of a row of the fold "Credited as" names the person and
// has the normal style (ADR 0272 items 2 and 3).
export const creditRemoveButton = (person) => ({ label: t('people-remove-from-name', { name: String(person.nickname || person.name) }), className: 'button' });

// The entries of the section: one for each feed in `places` of
// `GET /people/{id}`. `feeds` is the feed list of the shell.
export function whereEntries(places, feeds, hasKey = false) {
  const byId = new Map((feeds || []).map((f) => [f.id, f]));
  return (places || []).map((fp) => {
    const feed = byId.get(fp.feed_id);
    const kind = releaseCode(feed);
    const list = fp.places || [];
    const noKey = list.reduce((count, place) => count + (place.no_key || 0), 0);
    return {
      id: fp.feed_id,
      title: feed ? feed.title || t('people-untitled-feed') : t('people-feed-number', { id: String(fp.feed_id) }),
      summary: whereSummary(list, kind),
      lines: list.map((place) => whereLine(place, kind)),
      noKey,
      writeKey: hasKey && noKey > 0 ? writeKeyLabel(noKey) : null,
    };
  });
}

// The rows of the feeds of a person: the type, then the places (ADR 0203
// item 5). `feeds` is the feed list of the shell.
export function feedRows(places, feeds) {
  const byId = new Map((feeds || []).map((f) => [f.id, f]));
  const titles = new Map((feeds || []).map((f) => [f.id, f.title || t('people-untitled-feed')]));
  return sheetFeeds(places, titles).map((row) => {
    const feed = byId.get(row.id);
    const type = feed && feedKind(feed).label;
    return type ? { ...row, lines: [type, ...row.lines] } : row;
  });
}

// The rows of the releases of an artist or label, for the sheet "Add to All
// Releases". Each row starts selected.
export function levelRows(ids, feeds) {
  const byId = new Map((feeds || []).map((f) => [f.id, f]));
  // Add to All Releases acts on the releases of the level, not on its
  // artist or label feeds (ADR 0203 item 26).
  return (ids || []).filter((id) => !(byId.has(id) && isPublisher(byId.get(id)))).map((id) => {
    const feed = byId.get(id);
    const type = feed && feedKind(feed).label;
    return { id, title: feed ? feed.title || t('people-untitled-feed') : t('people-feed-number', { id: String(id) }), lines: type ? [type] : [], checked: true };
  });
}

// The heading of the list of feeds in a sheet.
export const feedsHeading = (rows) => t('people-feeds-selected', { selected: checkedIds(rows).length, total: rows.length });

export const SHEET_TITLES = {
  get use_address() { return t('people-use-this-address'); },
  get rename() { return t('people-rename'); },
  get add_to_releases() { return t('people-add-to-all-releases'); },
  get remove() { return t('people-remove-from-feeds'); },
};

export const addIntro = (name) => t('people-studio-adds-to-each-release', { name: String(name) });
export const useHint = (name) => t('people-each-address-changes', { name: String(name) });
export const renameHint = () => t('people-studio-changes-the-person');
export const removeHint = (name) => t('people-studio-removes-from-feeds', { name: String(name) });

// The start values of the fields of a sheet.
export function sheetStart(kind, person, groups) {
  switch (kind) {
    case 'use_address': {
      const options = addressOptions(groups);
      const current = person.default_address ? keyValue(person.default_address) : '';
      return { key: options.some(([v]) => v === current) ? current : (options[0] || [''])[0] };
    }
    case 'rename': return { name: person.name, payment: true, credit: true };
    case 'add_to_releases': return { owner: '', payee: (person.wallets || []).length > 0, percent: '', credit: true, supportLink: '' };
    default: return { payee: true, credit: true };
  }
}

// The body of the route of a change set, from the fields of a sheet.
export function sheetBody(kind, fields) {
  if (kind === 'use_address') return operationBody(kind, { key: keyFromValue(fields.key) });
  if (kind === 'add_to_releases') {
    return operationBody(kind, { ...fields, supportLink: fields.supportLink === '' ? null : Number(fields.supportLink) });
  }
  return operationBody(kind, fields);
}

// True when the primary button of a sheet works: one feed is selected, and
// the sheet has one part (ADR 0203 item 74). The core checks each value.
export function sheetReady(kind, fields, ids) {
  if (ids.length === 0) return false;
  switch (kind) {
    case 'use_address': return fields.key !== '';
    case 'rename': return fields.name.trim() !== '' && (fields.payment || fields.credit);
    case 'add_to_releases': return (fields.payee && String(fields.percent).trim() !== '') || fields.credit || fields.supportLink !== '';
    default: return fields.payee || fields.credit;
  }
}

// The menu of the support links of a person, as [value, text].
export const supportChoices = (person) => (person.support_links || []).map((l) => [String(l.id), l.label || l.url]);

// The text of the primary button while the request runs.
export const busyReview = () => t('people-making-the-changes');

// The forms that add a link to a person (ADR 0203 item 44). `fields` gives
// the id, the label, the kind and the start value of each field.
export const LINK_FORMS = {
  wallets: {
    get title() { return t('people-add-a-wallet'); },
    get button() { return t('people-add-the-wallet'); },
    get editTitle() { return t('people-edit-a-wallet'); },
    get editButton() { return t('people-save-the-wallet'); },
    fields: [
      { id: 'recipient_type', get label() { return t('people-type'); }, select: true, start: 'lnaddress' },
      { id: 'address_lnaddress', get label() { return t('people-lnurl-address'); }, required: true, type: 'lnaddress' },
      { id: 'address_node', get label() { return t('people-node-address-2'); }, required: true, type: 'node' },
      { id: 'custom_key', get label() { return t('people-custom-key-optional'); }, node: true, get hint() { return t('people-some-nodes-need-a-custom'); } },
      { id: 'custom_value', get label() { return t('people-account-optional'); }, node: true },
    ],
  },
  'credit-names': {
    get title() { return t('people-add-a-credit-name'); },
    get button() { return t('people-add-the-credit-name'); },
    get editTitle() { return t('people-edit-a-credit-name'); },
    get editButton() { return t('people-save-the-credit-name'); },
    fields: [
      { id: 'name', get label() { return t('people-name'); }, required: true },
    ],
    // The Nostr key is a NostrRow of editor.js, not a field (ADR 0123 item 5).
    nostrKey: true,
  },
  'support-links': {
    get title() { return t('people-add-a-support-link'); },
    get button() { return t('people-add-the-link'); },
    get editTitle() { return t('people-edit-a-support-link'); },
    get editButton() { return t('people-save-the-link'); },
    fields: [
      { id: 'label', get label() { return t('people-label'); } },
      { id: 'url', get label() { return t('people-address'); }, required: true },
    ],
  },
};

// The fields of a link form that show, from the type of a wallet.
export const linkFields = (kind, values) => LINK_FORMS[kind].fields
  .filter((f) => (!f.node || values.recipient_type === 'node') && (!f.type || f.type === values.recipient_type))
  .map((f) => f.select === true ? { ...f, select: WALLET_TYPES } : f.type ? { ...f, hint: ADDRESS_HINTS[f.type] } : f);

export const linkStart = (kind) => ({
  ...Object.fromEntries(LINK_FORMS[kind].fields.map((f) => [f.id, f.start ?? ''])),
  ...(LINK_FORMS[kind].nostrKey ? { npub: null } : {}),
});

// The body of the POST of a link. An empty custom key or account is none.
// A form with `nostrKey` sends its key, or `null` with no key (ADR 0123).
export function linkBody(kind, values) {
  const body = {};
  for (const f of linkFields(kind, values)) {
    const text = String(values[f.id] ?? '').trim();
    if (f.type) body.address = text;
    else body[f.id] = f.node && text === '' ? null : text;
  }
  if (kind === 'wallets') {
    body.recipient_type = values.recipient_type;
    body.custom_key = values.recipient_type === 'node' ? String(values.custom_key ?? '').trim() || null : null;
    body.custom_value = values.recipient_type === 'node' ? String(values.custom_value ?? '').trim() || null : null;
  }
  if (LINK_FORMS[kind].nostrKey) body.npub = String(values.npub ?? '').trim() || null;
  return body;
}

// The values of the form "Add a Wallet" from a payee row (ADR 0141 item 2). The
// type follows the address when the payee gives none.
export function walletValues(body) {
  const type = body.recipient_type || (String(body.address ?? '').includes('@') ? 'lnaddress' : 'node');
  return {
    recipient_type: type,
    address_lnaddress: type === 'lnaddress' ? body.address ?? '' : '',
    address_node: type === 'node' ? body.address ?? '' : '',
    custom_key: body.custom_key ?? '', custom_value: body.custom_value ?? '',
  };
}

// True when the form "Add a Wallet" holds the values of this payee row, so the
// row stays selected. A change of a field ends the selection (ADR 0141 item 5).
export function walletSelected(values, body) {
  const given = walletValues(body);
  const addressId = addressField(values.recipient_type);
  return [addressId, 'custom_key', 'custom_value'].every((id) => String(values[id] ?? '').trim() === String(given[id]).trim());
}

// The start of the sheet "Edit a Credit Name" (ADR 0146 item 6).
export const creditNameEdit = (credit) => ({
  kind: 'credit-names', linkId: credit.id, note: t('people-this-changes-the-credits-that'),
  start: { name: credit.name ?? '', npub: null },
});

// The start of the sheet "Edit a Support Link" (ADR 0146 item 6).
export const supportLinkEdit = (link) => ({
  kind: 'support-links', linkId: link.id, note: t('people-this-changes-no-feed'), start: { label: link.label ?? '', url: link.url ?? '' },
});

// The start of the sheet "Edit a Wallet" for one address of a wallet (ADR 0141
// item 6). `others` lists each other address that the wallet holds, because
// the change replaces the whole wallet.
export function walletEdit(group, member) {
  return {
    walletId: group.id,
    start: walletValues({ ...member.key, recipient_type: member.member.recipient_type }),
    others: group.members.filter((m) => m !== member).map((m) => m.key.address),
  };
}

// The warning of the sheet "Edit a Wallet" (ADR 0141 item 7).
export const walletEditNote = (others) => (others.length === 0 ? null
  : t('people-this-wallet-also-holds', { addresses: others.join(', '), count: others.length }));

export const linkReady = (kind, values) => linkFields(kind, values).every((f) => !f.required || String(values[f.id] ?? '').trim() !== '');

// ---- The pending changes of the page of a person (ADR 0116 items 1 to 5) ----

// The values that the page keeps for a person. Each field, the default
// address and the membership are values of the page.
export function savedValues(person) {
  return {
    name: person.name ?? '',
    nickname: person.nickname ?? '',
    usual_role: person.usual_role ?? '',
    usual_group: person.usual_group ?? '',
    credit_roles: (person.credit_roles || []).map((pair) => ({ group: pair.group, role: pair.role })),
    img: person.img ?? '',
    href: person.href ?? '',
    pictures: (person.pictures || []).map((item) => ({ value: item.value, source: item.source ? { ...item.source } : null, profile: item.profile ?? null })),
    websites: (person.websites || []).map((item) => ({ value: item.value, source: item.source ? { ...item.source } : null, profile: item.profile ?? null })),
    default_address: person.default_address ? keyValue(person.default_address) : '',
    members: (person.members || []).map(String),
    // The read-only links to pages on Music Index (ADR 0159 item 2).
    pages: (person.pages || []).map((p) => ({ feed_guid: p.feed_guid, title: p.title })),
    // The wallets and the Nostr keys that a fill adds (ADR 0117 item 14).
    wallets: [],
    keys: [],
  };
}

// The saved value of one person control (ADR 0301 item 9).
export function restorePersonControl(saved, values, control) {
  if (control === 'usual_role') {
    return { ...values, usual_role: saved.usual_role, usual_group: saved.usual_group };
  }
  if (!Object.hasOwn(saved, control)) return values;
  return { ...values, [control]: saved[control] };
}

// The entries of a list after a new read. An entry that the page added or
// removed since `base` stays added or removed. A changed list keeps its
// sequence, and a new entry of the read goes to its end.
const rebasedList = (base, values, fresh, keyOf) => {
  const keysOf = (list) => new Set((list || []).map(keyOf));
  const before = keysOf(base);
  const after = keysOf(values);
  const read = new Map((fresh || []).map((item) => [keyOf(item), item]));
  if (JSON.stringify((base || []).map(keyOf)) === JSON.stringify((values || []).map(keyOf))) return [...(fresh || [])];
  return [
    ...(values || []).filter((item) => !before.has(keyOf(item)) || read.has(keyOf(item))).map((item) => read.get(keyOf(item)) ?? item),
    ...(fresh || []).filter((item) => !before.has(keyOf(item)) && !after.has(keyOf(item))),
  ];
};

// The values of the page after a new read of the same person (ADR 0379 item
// 12, finding 252). `base` has the saved values that `values` started from. A
// pending change stays, and each other value comes from the new read.
export function rebasedValues(base, values, person) {
  const fresh = savedValues(person);
  const next = { ...fresh };
  for (const field of ['name', 'nickname', 'img', 'href', 'default_address']) {
    if (values[field] !== base[field]) next[field] = values[field];
  }
  if (isPending(base, values, 'usual_role')) {
    next.usual_role = values.usual_role;
    next.usual_group = values.usual_group;
  }
  next.members = rebasedList(base.members, values.members, fresh.members, String);
  next.pages = rebasedList(base.pages, values.pages, fresh.pages, (page) => page.feed_guid);
  for (const [list, field] of [['pictures', 'img'], ['websites', 'href']]) {
    next[list] = rebasedList(base[list], values[list], fresh[list], (item) => item.value);
    // The default is always an entry of its list.
    const known = [...fresh[list], ...values[list], ...base[list]].some((item) => item.value === next[field]);
    if (known && !next[list].some((item) => item.value === next[field])) next[field] = next[list][0]?.value || '';
  }
  const savedKeys = new Set((person.keys || []).map((key) => key.npub));
  const savedWallets = new Set((person.wallets || []).flatMap((wallet) => [wallet, ...(wallet.members || [])]).map((item) => keyValue(item.key)));
  next.keys = values.keys.slice(base.keys.length).filter((npub) => !savedKeys.has(npub));
  next.wallets = values.wallets.slice(base.wallets.length).filter((wallet) => !savedWallets.has(keyValue(wallet.key)));
  return next;
}

// The controls of the page, in their sequence. The usual role and its group
// are one control. The field controls are sent in the `fields` of a save.
const CONTROLS = ['name', 'nickname', 'usual_role', 'img', 'href', 'pictures', 'websites', 'default_address', 'members', 'pages', 'wallets', 'keys'];
const FIELD_CONTROLS = ['name', 'nickname', 'usual_role', 'img', 'href'];
// The list controls. Each added item is one pending change.
const LIST_NAMES = { wallets: 'wallet', keys: 'npub' };
const PERSON_VALUE_LISTS = { pictures: 'picture', websites: 'website' };

const listLength = (list) => (list || []).length;
const valueSet = (list) => new Set((list || []).map((item) => item.value));
const changedValues = (saved, values) => {
  const before = valueSet(saved);
  const after = valueSet(values);
  return [...after].filter((value) => !before.has(value)).concat([...before].filter((value) => !after.has(value)));
};

// The links that one list has and the other does not.
const changedLinks = (saved, values) => [
  ...values.members.filter((id) => !saved.members.includes(id)),
  ...saved.members.filter((id) => !values.members.includes(id)),
];

// The read-only pages that one list has and the other does not (ADR 0159).
const guidsOf = (list) => (list || []).map((p) => p.feed_guid);
const changedPages = (saved, values) => [
  ...guidsOf(values.pages).filter((guid) => !guidsOf(saved.pages).includes(guid)),
  ...guidsOf(saved.pages).filter((guid) => !guidsOf(values.pages).includes(guid)),
];

// Whether one control has a value that differs from the saved value. A list
// control compares its lengths.
export function isPending(saved, values, control) {
  if (control === 'usual_role') return values.usual_role !== saved.usual_role || values.usual_group !== saved.usual_group;
  if (control === 'members') return changedLinks(saved, values).length > 0;
  if (control === 'pages') return changedPages(saved, values).length > 0;
  if (control in PERSON_VALUE_LISTS) return changedValues(saved[control], values[control]).length > 0;
  if (control in LIST_NAMES) return listLength(values[control]) !== listLength(saved[control]);
  return values[control] !== saved[control];
}

// The pending changes, one entry for each control. Each added wallet, each
// added Nostr key and each added or removed link is one entry of its own
// (ADR 0132 item 8).
export const pendingKeys = (saved, values) => CONTROLS.flatMap((control) => {
  // Removing the default also changes its field. Count that single action
  // with the list change, while `saveBody` still sends both values.
  if (control === 'img' && saved.img && isPending(saved, values, 'img') && isPending(saved, values, 'pictures')
    && !(values.pictures || []).some((item) => item.value === saved.img)) return [];
  if (control === 'href' && saved.href && isPending(saved, values, 'href') && isPending(saved, values, 'websites')
    && !(values.websites || []).some((item) => item.value === saved.href)) return [];
  if (control === 'members') return changedLinks(saved, values).map(() => 'member');
  if (control === 'pages') return changedPages(saved, values).map(() => 'page');
  if (control in PERSON_VALUE_LISTS) return changedValues(saved[control], values[control]).map(() => PERSON_VALUE_LISTS[control]);
  if (control in LIST_NAMES) {
    const added = listLength(values[control]) - listLength(saved[control]);
    return Array.from({ length: Math.max(0, added) }, () => LIST_NAMES[control]);
  }
  return isPending(saved, values, control) ? [control] : [];
});

// The tabs of the person page with a pending change, from the entries of
// `pendingKeys` (ADR 0226 item 12). Each entry belongs to the tab of the
// section that edits it. The nickname is in the head, above the tabs, and
// **Change** saves it at once (ADR 0194), so it has no tab.
const PENDING_TABS = {
  member: 'profile', page: 'profile',
  name: 'feeds', usual_role: 'feeds', img: 'profile', href: 'profile', picture: 'profile', website: 'profile', npub: 'profile',
  default_address: 'payment', wallet: 'payment',
};
// The count of the changed controls of one tab, for the tab label
// (ADR 0301 item 7).
export function pendingTabCount(keys, tab) {
  return keys.filter((key) => PENDING_TABS[key] === tab).length;
}

// The status of the toolbar of the page (ADR 0116 item 3).
export const pendingStatus = (count) => (count === 0 ? t('people-no-changes') : t('people-changes-not-saved', { count }));

// The body of `POST /people/{id}/save` (packet 079a). It holds only the parts
// with a pending change. It gives null when no control has a change.
export function saveBody(saved, values) {
  const keys = pendingKeys(saved, values);
  if (keys.length === 0) return null;
  const body = {};
  if (FIELD_CONTROLS.some((key) => isPending(saved, values, key))) {
    body.fields = { name: values.name, nickname: values.nickname, usual_role: values.usual_role, usual_group: values.usual_group, img: values.img, href: values.href };
  }
  if (keys.includes('picture')) body.pictures = values.pictures.map((item) => ({ value: item.value, source: item.source, profile: item.profile }));
  if (keys.includes('website')) body.websites = values.websites.map((item) => ({ value: item.value, source: item.source, profile: item.profile }));
  if (keys.includes('default_address')) body.default_address = values.default_address === '' ? null : keyFromValue(values.default_address);
  if (keys.includes('member')) body.members = values.members.map(Number);
  if (keys.includes('page')) body.pages = pagesForSave(values.pages);
  if (keys.includes('wallet')) {
    body.wallets = values.wallets.slice(listLength(saved.wallets)).map((w) => ({ key: w.key, recipient_type: w.recipient_type }));
  }
  if (keys.includes('npub')) body.keys = values.keys.slice(listLength(saved.keys));
  return body;
}

// The error of a refused save, for the field (ADR 0245 item 9). The core
// gives the error `bad_address` with the field and the repair text. The
// result is null for another error. `kind` is the list of the field.
export function addressErrorView(error) {
  if (!error || error.code !== 'bad_address') return null;
  const details = error.details || {};
  const field = (details.fields || [])[0];
  const kind = field === 'img' || field === 'pictures' ? 'picture' : field === 'href' || field === 'websites' ? 'website' : null;
  if (!kind) return null;
  const repair = details.repair || null;
  // The field error uses the words of the feed finding, not the field name
  // of the API (ADR 0245 items 3 and 9). The status line names the list.
  const message = repair
    ? t('people-has-no-https', { address: repair.replace(/^https:\/\//, '') })
    : t('people-an-address-is-not-correct');
  return { message, status: t('people-studio-could-not-save-see', { kind }), kind, repair };
}

// The body of PATCH /people/{id} for an immediate nickname save.
export const nicknameBody = (saved, nickname) => ({
  name: saved.name, nickname, usual_role: saved.usual_role, usual_group: saved.usual_group,
  img: saved.img, href: saved.href,
});

// Add a picture or a website to its list. The function does not change its
// input. The value becomes the default only when the default is empty (ADR
// 0196 item 6).
export function addPersonValue(values, kind, value, source = null, profile = null) {
  const address = String(value ?? '').trim();
  if (!address) return values;
  const key = kind === 'picture' ? 'pictures' : 'websites';
  const field = kind === 'picture' ? 'img' : 'href';
  const list = values[key] || [];
  if (list.some((item) => item.value === address)) return values;
  return { ...values, [key]: [...list, { value: address, source, profile }], [field]: values[field] || address };
}

// Edit one picture or website without changing its place in the list.
export function editPersonValue(values, kind, oldAddress, newText) {
  const address = String(newText ?? '').trim();
  const key = kind === 'picture' ? 'pictures' : 'websites';
  const field = kind === 'picture' ? 'img' : 'href';
  const list = values[key] || [];
  if (address === oldAddress) return { values, error: null };
  if (list.some((item) => item.value === address)) return { values, error: t('people-this-address-is-already-in') };
  const index = list.findIndex((item) => item.value === oldAddress);
  if (index < 0) return { values, error: null };
  const next = [...list];
  next[index] = { value: address, source: null, profile: null };
  return { values: { ...values, [key]: next, [field]: values[field] === oldAddress ? address : values[field] }, error: null };
}

// Remove a picture or a website from its list. When the value is the default,
// the first remaining value becomes the default (ADR 0196 item 12).
export function removePersonValue(values, kind, value) {
  const key = kind === 'picture' ? 'pictures' : 'websites';
  const field = kind === 'picture' ? 'img' : 'href';
  const list = values[key] || [];
  const next = list.filter((item) => item.value !== value);
  if (next.length === list.length) return values;
  return { ...values, [key]: next, [field]: values[field] === value ? (next[0]?.value || '') : values[field] };
}

// The source line of a picture or a website (ADR 0196 item 9).
export function personValueLine(source, profile = null, profiles = null) {
  if (profile) return t('people-from-the-profile-of', { name: profileName(profile, profiles) || shortKey(profile) });
  if (!source) return t('people-added-in-studio');
  const title = source.title || t('people-untitled-feed');
  return source.host ? t('people-from-title-on-host', { title, host: String(source.host) }) : t('people-from-title', { title });
}

// The values after an immediate nickname save. Other shown fields can stay pending.
export const afterNicknameSave = (saved, shown, nickname) => ({
  saved: { ...saved, nickname },
  shown: { ...shown, nickname },
});

// The names of the controls in the text of the leave sheet.
const LEAVE_NAMES = {
  get name() { return t('people-leave-the-name'); },
  get nickname() { return t('people-leave-the-nickname'); },
  get usual_role() { return t('people-leave-the-usual-role'); },
  get img() { return t('people-leave-the-picture-address'); },
  get href() { return t('people-leave-the-information-address'); },
  get picture() { return t('people-leave-a-picture'); },
  get website() { return t('people-leave-a-website'); },
  get default_address() { return t('people-leave-the-default-address'); },
  get member() { return t('people-leave-the-artists-and-labels'); },
  get page() { return t('people-leave-the-artists-and-labels'); },
  get wallet() { return t('people-leave-a-wallet'); },
  get npub() { return t('people-leave-a-nostr-key'); },
};

// The text of the leave sheet. It names each control with a pending change
// (ADR 0116 item 8).
export function leaveText(name, keys) {
  const names = nameList([...new Set(keys.map((key) => LEAVE_NAMES[key]))]);
  return t('people-has-changes-not-saved', { name: String(name), count: keys.length, names });
}

// The line of the usual role of a person, and the publisher feeds of which
// the person is a member, as `{ role, members: [{ id, title, dot, role }] }`.
// `feeds` is the feed list of the shell. A member with a feed in the list
// also gets the dot class and the first role of the feed (ADR 0203 item 44).
export function profileLine(person, titles, feeds = []) {
  const byId = new Map((feeds || []).map((f) => [f.id, f]));
  return {
    role: roleName(person.usual_role, person.usual_group),
    members: (person.members || []).map((id) => {
      const member = { id, title: titleOf(titles, id) };
      const feed = byId.get(id);
      if (feed) {
        member.dot = feedKind(feed).dot;
        if ((feed.publisher_roles || []).length > 0) member.role = firstRole(feed);
      }
      return member;
    }),
  };
}

// The button that finds a page on Music Index, in the head of a person
// (ADR 0228 item 18). A person with a linked page has a quiet text button in
// the role line. A person with no linked page has the button below the line.
// A linked page is a member feed or a read-only link in `pages`.
export function findPageButton(profile, pages = [], name = '') {
  return profile.members.length > 0 || (pages || []).length > 0
    ? { label: t('people-find-another-page'), inRoleLine: true }
    : { label: t('people-find-a-page-for', { name: String(name) }), inRoleLine: false };
}

// The hint of the links of a person (ADR 0132 item 2, ADR 0146 item 1).
export const linkHint = () => t('people-add-the-details-to-your-page');

// The optional parts of the linked-pages section (ADR 0272 item 12).
export const linkSection = (rows) => ({ heading: Boolean(rows.length), hint: Boolean(rows.length), empty: false });

// The choices of the menu "Link to an artist or label page" of a person and of
// a new person (ADR 0132 item 6). `linked` holds the feed IDs as text.
export const linkChoices = (feeds, linked = []) => memberChoices((feeds || []).filter((f) => (
  (f.publisher_roles || [])[0] !== 'hosting' && !linked.includes(String(f.id)))));

// The rows of the links of the page, A to Z (ADR 0132 items 3 and 4).
// `linkedCredits` is the list of the core: the links with a credit of the person.
export function linkRows(values, saved, feeds, linkedCredits = [], suggestions = []) {
  const byId = new Map((feeds || []).map((f) => [String(f.id), f]));
  const rows = values.members.map((id) => {
    const feed = byId.get(id);
    const role = feed && (feed.publisher_roles || []).length > 0 ? firstRole(feed) : '';
    const state = !saved.members.includes(id) ? t('people-not-saved-yet')
      : linkedCredits.map(String).includes(id) ? t('people-in-the-credits-of-this') : t('people-only-in-studio');
    return {
      id,
      title: (feed && feed.title) || t('people-untitled-feed'),
      dot: feed ? feedKind(feed).dot : 'feed',
      line: [role, state].filter((text) => text).join(' · '),
    };
  });
  // A read-only link shows "Read only" (ADR 0159 item 5), and a page that
  // Music Index does not know now has the note of item 10.
  const missing = new Set((suggestions || []).filter((s) => s.missing).map((s) => s.feed_guid));
  // A saved suggestion takes precedence over the host of a pending link.
  const links = values.pages || [];
  const hosts = new Map([...links, ...(suggestions || [])].filter((s) => s.host).map((s) => [s.feed_guid, s.host]));
  const pages = links.map((p) => ({
    id: `page:${p.feed_guid}`,
    page: p.feed_guid,
    title: p.title || t('people-untitled-feed'),
    dot: 'feed',
    line: [readOnlyLink(), !guidsOf(saved.pages).includes(p.feed_guid) ? t('people-not-saved-yet') : '',
      missing.has(p.feed_guid) ? pageMissing() : ''].filter((text) => text).join(' · '),
    hostLine: hosts.has(p.feed_guid) ? t('people-on-host', { host: hosts.get(p.feed_guid) }) : t('people-host-not-known'),
  }));
  return [...rows, ...pages].sort((x, y) => compareNames(x.title, y.title));
}

// The words of a read-only link and of a page that Music Index does not know
// now (ADR 0159 items 5 and 10).
export const readOnlyLink = () => t('people-read-only');
export const pageMissing = () => t('people-music-index-does-not-know');

// The change that a selection in the sheet makes (ADR 0159 items 5 and 6). A
// result with the GUID of a feed of the collection is a link of ADR 0132, as
// `{ members }`. Each other result is a read-only link, as `{ pages }`. A
// result that the values already hold gives null.
export function pickLink(row, feeds, values) {
  const guid = String(row.feed_guid || '').toLowerCase();
  const feed = (feeds || []).find((f) => f.podcast_guid && f.podcast_guid.toLowerCase() === guid);
  if (feed) {
    const id = String(feed.id);
    return values.members.includes(id) ? null : { members: [...values.members, id] };
  }
  if (guidsOf(values.pages).some((g) => g.toLowerCase() === guid)) return null;
  const page = { feed_guid: row.feed_guid, title: row.title || '' };
  if (row.host) page.host = row.host;
  return { pages: [...(values.pages || []), page] };
}

// The suggestions of the read-only pages on the page of a person (ADR 0159
// items 8 and 9). `suggestions` is the list of `GET /people/{id}/page-suggestions`.
// The core compares each page with the saved person. This function removes a
// value that the pending values already hold, so that **Add** takes the row
// away (ADR 0182 item 1). It gives lists for images, websites, keys, matching
// wallets, and other recipients. Each row has `{ value, line, guid }`. Wallet rows also have the
// recipient name, key, and recipient type.
export function pageSuggestions(suggestions, values) {
  const out = { img: [], href: [], keys: [], wallets: [], otherRecipients: [] };
  const shown = new Set(guidsOf(values.pages));
  const pendingWallets = (values.wallets || []).map((w) => String(w.key.address).toLowerCase());
  for (const s of suggestions || []) {
    if (s.missing || !shown.has(s.feed_guid)) continue;
    const title = s.title || t('people-untitled-feed');
    if (s.picture && !(values.pictures || []).some((item) => item.value === s.picture)) out.img.push({ value: s.picture, source: { feed_guid: s.feed_guid, title: s.title || '', host: s.host || null }, line: s.host ? t('people-new-picture-from-on-host', { title, host: String(s.host) }) : t('people-new-picture-from', { title }), guid: s.feed_guid, button: t('people-add'), ariaLabel: t('people-add-value', { value: String(s.picture) }) });
    if (s.website && !(values.websites || []).some((item) => item.value === s.website)) out.href.push({ value: s.website, source: { feed_guid: s.feed_guid, title: s.title || '', host: s.host || null }, line: s.host ? t('people-new-website-from-on-host', { title, host: String(s.host) }) : t('people-new-website-from', { title }), guid: s.feed_guid, button: t('people-add'), ariaLabel: t('people-add-value', { value: String(s.website) }) });
    if (s.npub && !(values.keys || []).includes(s.npub)) out.keys.push({ value: s.npub, line: t('people-new-nostr-key-on', { title }), guid: s.feed_guid, button: t('people-add'), ariaLabel: t('people-add-value', { value: String(s.npub) }) });
    for (const w of s.wallets || []) {
      if (pendingWallets.includes(String(w.key.address).toLowerCase())) continue;
      out.wallets.push({ value: w.key.address, line: t('people-new-wallet-on', { title }), guid: s.feed_guid, key: w.key, recipient_type: w.recipient_type, recipient_name: w.name, button: t('people-add'), ariaLabel: t('people-add-value', { value: String(w.key.address) }) });
    }
    const recipients = [];
    for (const w of s.other_recipients || []) {
      if (pendingWallets.includes(String(w.key.address).toLowerCase())) continue;
      recipients.push({ value: w.key.address, line: t('people-other-recipient-on', { title }), guid: s.feed_guid, key: w.key, recipient_type: w.recipient_type, recipient_name: w.name, button: t('people-add'), ariaLabel: t('people-add-value', { value: String(w.key.address) }) });
    }
    if (recipients.length > 0) out.otherRecipients.push({ title: t('people-other-recipients-on', { count: recipients.length, title }), rows: recipients });
  }
  return out;
}

// "Add All Suggestions" (ADR 0182 item 2): each suggestion of the
// linked pages as a pending value. The wallets that do not match stay
// suggestions.
export function addAllPageSuggestions(suggestions, values) {
  const rows = pageSuggestions(suggestions, values);
  let next = { ...values };
  for (const row of rows.img) next = addPersonValue(next, 'picture', row.value, row.source);
  for (const row of rows.href) next = addPersonValue(next, 'website', row.value, row.source);
  return {
    ...next,
    keys: [...new Set([...values.keys, ...rows.keys.map((row) => row.value)])],
    wallets: [...values.wallets, ...rows.wallets.map((row) => ({ key: row.key, recipient_type: row.recipient_type }))],
  };
}

// Whether the page of a person has a suggestion from its linked pages, for
// the button "Add All Suggestions" (ADR 0182 item 2). `rows` is the result of
// `pageSuggestions`. The other recipients do not count (item 2).
export const hasPageSuggestions = (rows) => rows.img.length + rows.href.length + rows.keys.length + rows.wallets.length > 0;

// Whether the People page shows "Update from Linked Pages": one or more
// people have a linked page (ADR 0170 item 4).
export const hasLinkedPages = (people = []) => people.some((person) => (person.pages || []).length > 0);

// The people of the review sheet "Update from Linked Pages" (ADR 0170 item
// 5): each person with a change. `rows` is the list of the core.
export const linkedPageChanges = (rows = []) => rows.filter((row) => (row.pictures || []).length || (row.websites || []).length
  || (row.keys || []).length > 0 || (row.wallets || []).length > 0);

// One selected key for each value in the linked-page review sheet (ADR 0194 item 3).
export const linkedPageSelection = (people) => people.flatMap((person) => linkedPageChangeLines(person)
  .map((line) => `${person.person_id}:${line.kind}:${line.value}`));

// The values of one person in the review sheet (ADR 0182 item 19).
export function linkedPageChangeLines(person) {
  const sourceLine = (item) => (item.source
    ? t('people-from-title-on-host', { title: String(item.source.title), host: String(item.source.host) }) : '');
  return [...(person.pictures || []).map((item) => ({ kind: 'picture', label: t('people-picture'), value: item.value, source: sourceLine(item) })),
    ...(person.websites || []).map((item) => ({ kind: 'website', label: t('people-website'), value: item.value, source: sourceLine(item) })),
    ...(person.keys || []).map((value) => ({ kind: 'key', label: t('people-nostr-key'), value })),
    ...(person.wallets || []).map((wallet) => ({ kind: 'wallet', label: t('people-wallet'), value: wallet.key.address }))].filter(Boolean);
}

// The body of the linked-page update, with values that the user selected.
export function linkedPageBody(people, selected) {
  const keys = new Set(selected);
  return { people: people.map((person) => {
    const chosen = (kind, value) => keys.has(`${person.person_id}:${kind}:${value}`);
    const keysForPerson = (person.keys || []).filter((value) => chosen('key', value));
    const wallets = (person.wallets || []).filter((wallet) => chosen('wallet', wallet.key.address));
    const pictures = (person.pictures || []).filter((item) => chosen('picture', item.value));
    const websites = (person.websites || []).filter((item) => chosen('website', item.value));
    return { ...person, pictures, websites, keys: keysForPerson, wallets };
  }).filter((person) => person.pictures.length || person.websites.length || person.keys.length > 0 || person.wallets.length > 0) };
}

// The offers of a credit after a Save that changes the links (ADR 0118 items 3
// and 6, ADR 0132 item 11). `before` and `after` are the links before and
// after the Save, as text IDs. `feeds` is the feed list. `members` is a Map
// from each feed ID to its `GET /feeds/{id}/members` list. Each removal comes
// first, and each offer is `{ kind, feedId }`.
export function creditOffers(before, after, feeds, members, personId) {
  const byId = new Map((feeds || []).map((f) => [String(f.id), f]));
  // The row of the person in the members of a feed, or undefined.
  const rowOf = (feedId) => ((members && members.get(String(feedId))) || []).find((m) => m.person_id === personId);
  const removes = before.filter((feedId) => !after.includes(feedId) && (rowOf(feedId) || {}).in_credits)
    .map((feedId) => ({ kind: 'remove', feedId }));
  // A read-only feed gets no offer, because its change set cannot be written (ADR 0067).
  const adds = after.filter((feedId) => {
    const feed = before.includes(feedId) ? undefined : byId.get(feedId);
    return feed && !isReadOnly(feed) && !(rowOf(feedId) || {}).in_credits;
  }).map((feedId) => ({ kind: 'add', feedId }));
  return [...removes, ...adds];
}

// The position of a credit sheet, with two or more sheets (ADR 0132 item 11).
export const creditPosition = (index, total) => (total >= 2 ? t('people-position-of-total', { position: index + 1, total }) : '');

// The view after the last credit sheet (ADR 0132 item 12). `made` holds the ID
// of each change set of the sheets. The People page holds "Changes to write".
export function afterCredits(made) {
  if (made.length === 0) return null;
  return made.length === 1 ? { name: 'change-set', id: made[0] } : { name: 'people' };
}

// The title of the sheet that adds a credit (ADR 0118 item 4).
export const creditAddTitle = (name, feed) => t('people-add-to-the-credits-of', { name, feed });

// The title of the sheet that removes a credit (ADR 0118 item 6).
export const creditRemoveTitle = (name, feed) => t('people-remove-from-the-credits-of', { name, feed });

// The note of the sheet that adds a credit (ADR 0118 item 4).
export const creditAddNote = (name, feed) => t('people-is-part-of-in-studio', { name, feed });

// The note about the public data of a credit (ADR 0118 item 4). It names the
// Nostr key only when the person has one.
export const creditPublicNote = (hasKey) => (hasKey
  ? t('people-the-feed-is-public-the')
  : t('people-the-feed-is-public-the-name'));

// The text of the sheet that removes a credit (ADR 0118 item 6).
export const creditRemoveNote = (name) => t('people-the-feed-then-does-not', { name });

// The body of the operation `credit_feed` of `POST /people/{id}/changes`.
export const creditOperation = (role, group) => ({ kind: 'credit_feed', role, group });

// The body of the operation that removes the credit of a person (ADR 0118 item 6).
export const REMOVE_CREDIT_OPERATION = { kind: 'remove', payee: false, credit: true };

// The role code of a feed for the note of its members: the first known role,
// or "feed" with no role (ADR 0118 item 10). Only a publisher feed has
// `role_kind`.
export const feedWord = (feed) => (feed.role_kind && ROLES.find((role) => (feed.publisher_roles || []).includes(role))) || 'feed';

// The note of the section "People" of a publisher feed (ADR 0132 item 10).
// `role` is the code of `feedWord`.
export const memberSectionNote = (role) => t('people-the-people-that-are-part', { role });

// The second line of a member row: its usual role, then whether the channel
// of the feed has a credit of the person (ADR 0118 item 9).
export function memberRowLine(member) {
  const state = member.in_credits ? t('people-in-the-credits-of-this') : t('people-only-in-studio');
  const role = roleName(member.usual_role, member.usual_group);
  return role ? `${role} · ${state}` : state;
}

// ---- The suggestions of the picture and the information address (ADR 0113) ----

export const DETAIL_HEADINGS = {
  get img() { return t('people-suggestions-for-the-picture'); },
  get href() { return t('people-suggestions-for-the-information-address'); },
};

// The collapsed line of a list of N values. `field` is `img` or `href`, and
// the line names the kind of value.
export const detailCollapsedLine = (count, field) => (field === 'img'
  ? t('people-other-pictures-in-your-feeds', { count })
  : t('people-other-websites-in-your-feeds', { count }));

// The line of one source of a suggestion. `field` is `img` or `href`.
// `profiles` is the `profileMap` or null, `titles` maps a feed ID to its
// title, and `feeds` is the feed list. The line of a feed names its first
// role, when it has one. `place` is `later` for a source after the first,
// which starts with a lowercase letter.
export function detailSourceText(source, field, profiles, titles, feeds = [], place = 'first') {
  const byId = new Map((feeds || []).map((f) => [f.id, f]));
  if (source.kind === 'profile') {
    return t('people-from-the-nostr-profile', { place, profile: profileName(source.npub, profiles) || shortKey(source.npub) });
  }
  if (source.kind === 'credit') {
    const ids = source.feed_ids || [];
    const names = ids.map((id) => titleOf(titles, id)).join(', ');
    return t('people-in-the-credit-of-feeds', { place, count: ids.length, names });
  }
  const feed = byId.get(source.feed_id);
  const role = feed ? feedWord(feed) : 'feed';
  return t('people-the-value-of-the-member-feed', { place, field, role, title: titleOf(titles, source.feed_id) });
}

// The source line of a suggestion. Two or more sources join with " · ".
export function detailSourceLine(sources, field, profiles, titles, feeds = []) {
  return (sources || []).map((s, i) => detailSourceText(s, field, profiles, titles, feeds, i === 0 ? 'first' : 'later')).join(' · ');
}

// The list of suggestions for one field, as `{ state, heading, collapsedLine,
// rows: [{ value, line }] }`. `state` is `open` for an empty field with
// suggestions, `collapsed` for a filled field with suggestions, and `none`
// with no suggestion. `detail` is the answer of the core, or null.
export function detailList(field, current, detail, profiles, titles, feeds = [], values = []) {
  const list = (detail && detail[field]) || [];
  const known = new Set((values || []).map((item) => item.value));
  const rows = list.filter((s) => !known.has(s.value)).map((s) => ({
    value: s.value,
    line: detailSourceLine(s.sources, field, profiles, titles, feeds),
    profile: (s.sources || []).find((source) => source.kind === 'profile')?.npub || null,
  }));
  let state = 'none';
  if (rows.length > 0) state = String(current ?? '').trim() === '' ? 'open' : 'collapsed';
  return { state, heading: DETAIL_HEADINGS[field], collapsedLine: detailCollapsedLine(rows.length, field), rows };
}

// ---- The page "Check your feeds" (ADR 0203 items 64, 65, 66, 63 and 70) ----

const checkGroupTitles = () => [
  ['needs_correction', t('people-needs-a-correction')],
  ['not_default', t('people-not-your-default-address-2')],
  ['correct', t('people-correct')],
];

// The intro of the page.
export const checkIntro = (name) => t('people-studio-compares-each-feed-with', { name });

// The groups of the check, in the sequence of ADR 0203 item 66. A group with
// no feed is left out.
export function checkGroups(check) {
  const feeds = (check && check.feeds) || [];
  return checkGroupTitles().map(([state, title]) => ({ state, title, feeds: feeds.filter((f) => f.state === state) }))
    .filter((g) => g.feeds.length > 0);
}

// The line of one finding as `{ text, error }`. An error finding shows in the
// error color. `not_default` is the neutral finding. `profiles` is the
// `profileMap` of the shown keys, or null. The core finds each difference.
export function findingLine(finding, name, profiles = null, state = 'needs_correction') {
  switch (finding.kind) {
    case 'credit_key': {
      if (!finding.npub) return { text: t('people-no-nostr-key-in-the'), error: true };
      const who = profileName(finding.npub, profiles) || shortKey(finding.npub);
      return { text: t('people-nostr-key-of-not-the', { who, name }), error: true };
    }
    case 'credit_details': {
      let part = 'picture';
      if (finding.href) part = finding.img ? 'both' : 'address';
      return { text: t('people-the-value-in-the-credit-differs', { part, name }), error: true };
    }
    case 'credit_role': return { text: t('people-no-role-in-the-credit'), error: true };
    case 'not_default': {
      // In its own group, the line says that the wallet is the same.
      const tail = state === 'not_default' ? t('people-the-same-wallet-as-your') : t('people-not-your-default-address');
      return { text: `${t('people-pays-the-address', { address: addressText(finding.key) })} · ${tail}`, error: false };
    }
    case 'other_wallet': return { text: t('people-pays-not-a-wallet-of', { address: addressText(finding.key), name }), error: true };
    default: return { text: '', error: false };
  }
}

// The lines of a feed row of the check: the lines of the places, then one line
// for each finding.
export function checkFeedLines(entry, placeLines, name, profiles = null) {
  return [...placeLines.map((text) => ({ text, error: false })),
    ...(entry.findings || []).map((f) => findingLine(f, name, profiles, entry.state))];
}

// The keys of the findings, for the profile lookup.
export const checkKeys = (check) => [...new Set(((check && check.feeds) || [])
  .flatMap((f) => f.findings || []).filter((f) => f.kind === 'credit_key' && f.npub).map((f) => f.npub))];

// ---- The entries of the check (ADR 0203, task 084b) ----

export const checkTitle = () => t('people-check-your-feeds');


// The code of a feed for a sentence: "release", "playlist", "podcast",
// "person", "artist" or "label" (ADR 0203 item 69, ADR 0274). A feed with no
// known type is a release.
export function releaseCode(feed) {
  if (isPlaylist(feed || {})) return 'playlist';
  if (isPodcast(feed || {})) return 'podcast';
  if (isPersonFeed(feed)) return 'person';
  if (!isPublisher(feed || {})) return 'release';
  return (feed.publisher_roles || []).includes('label') ? 'label' : 'artist';
}

// The label of the button that opens the feed in the editor (ADR 0203 item 69).
export const openLabel = (feed) => t('people-open-the', { kind: releaseCode(feed) });

// The label of the button that corrects one feed (ADR 0203 item 69).
export const useValuesLabel = (name) => t('people-use-s-values', { name });

// The type and the count of an entry of the check, for example "Album · 2
// credits differ" (ADR 0203 item 67). The count uses the findings of the core.
export function checkSummary(entry, feed) {
  const findings = (entry && entry.findings) || [];
  const credits = findings.filter((f) => f.kind.startsWith('credit_')).length;
  const payments = findings.filter((f) => f.kind === 'not_default' || f.kind === 'other_wallet').length;
  let parts = '';
  if (credits > 0) parts = payments > 0 ? 'both' : 'credits';
  else if (payments > 0) parts = 'payments';
  const differ = parts ? t('people-the-items-that-differ', { parts, credits, payments }) : '';
  // The type part is a property: the type label of a release, when the core
  // gives `kind_shown` (ADR 0274 item 3).
  const kind = releaseCode(feed);
  const type = kind === 'release' ? feedKind({ ...feed, medium: 'music' }).label : t('people-kind-title', { kind });
  return [type, differ].filter(Boolean).join(' · ');
}

// The position of a credit: "Channel", or the title of each item. More than three
// places give the first two and "and N more" (ADR 0203 item 68).
export function placeText(places) {
  const names = (places || []).map((p) => (p.kind === 'channel' ? t('people-channel') : (p.title || '').trim() || t('people-untitled-item')));
  if (names.length <= 3) return names.join(', ');
  return t('people-two-places-and-more', { first: names[0], second: names[1], count: names.length - 2 });
}

// The text of a value, or "None" for a missing value.
const orNone = (text) => (String(text ?? '').trim() === '' ? t('people-none') : String(text));

// The name of a Nostr key: the name of its profile, or the short key.
const keyName = (npub, profiles) => profileName(npub, profiles) || shortKey(npub);

// The blocks of the differences of one entry of the check (ADR 0203 item 68).
// A credit with a picture and an information address that both differ gives
// one block for each. `person` gives the keys and the usual role of the person.
// The core gives each value. The function only chooses the text.
export function differenceBlocks(entry, name, feed, profiles = null, person = {}) {
  const feedLine = t('people-in-the-release-kind', { kind: releaseCode(feed) });
  const blocks = [];
  for (const f of (entry && entry.findings) || []) {
    const credit = [t('people-credit'), roleName(f.role, f.group)];
    switch (f.kind) {
      case 'credit_key': {
        const personKeys = (person.keys || []).filter((k) => k.npub).map((k) => keyName(k.npub, profiles)).join(', ');
        blocks.push({
          place: placeText(f.places),
          what: [...credit, t('people-nostr-key')].filter(Boolean).join(' · '),
          lines: [{ label: feedLine, value: f.npub ? keyName(f.npub, profiles) : t('people-none'), old: true },
            { label: name, value: orNone(personKeys), old: false }],
        });
        break;
      }
      case 'credit_details': {
        const parts = [
          { changed: f.img, part: t('people-picture-part'), feedValue: f.feed_img, personValue: f.person_img },
          { changed: f.href, part: t('people-information-address'), feedValue: f.feed_href, personValue: f.person_href },
        ];
        for (const p of parts.filter((x) => x.changed)) {
          blocks.push({
            place: placeText(f.places),
            what: [...credit, p.part].filter(Boolean).join(' · '),
            lines: [{ label: feedLine, value: orNone(p.feedValue), old: true }, { label: name, value: orNone(p.personValue), old: false }],
          });
        }
        break;
      }
      case 'credit_role':
        blocks.push({
          place: placeText(f.places),
          what: t('people-credit-no-role'),
          lines: [{ label: feedLine, value: t('people-none'), old: true }, { label: name, value: orNone(roleName(person.usual_role, person.usual_group)), old: false }],
        });
        break;
      case 'not_default':
      case 'other_wallet': {
        const what = f.kind === 'other_wallet' ? t('people-payment-not-a-wallet-of', { name }) : t('people-payment-not-the-default-address');
        blocks.push({
          place: t('people-payments'),
          what,
          lines: [{ label: feedLine, value: addressText(f.key), old: true },
            { label: name, value: person.default_address ? addressText(person.default_address) : t('people-none'), old: false }],
        });
        break;
      }
      default: break;
    }
  }
  return blocks;
}

// The lines of the sections "Change your feeds" (ADR 0203 item 49).
export const changeRows = () => [
  ['use_address', t('people-pay-a-different-address-of')],
  ['rename', t('people-change-the-name-of-this')],
  ['add_to_releases', t('people-add-this-person-to-each')],
  ['remove', t('people-remove-this-person-from-the')],
];
export const changeNote = () => t('people-each-operation-shows-the-feeds');


// The line under the title of the review of a change set of a person
// (ADR 0203 item 79, task 065 item 6). `set` is a change set with a
// `person_id`, and `name` is the name of the person now.
export function changeLine(set, name) {
  const op = set.operation || {};
  const values = { named: name ? 'yes' : 'no', who: name || '' };
  const count = (set.feeds || []).length;
  switch (op.kind) {
    case 'use_address': {
      const { label, address } = memberLine({ address: op.address, recipient_type: op.recipient_type, custom_value: op.custom_value }, false);
      return op.recipient_type === 'node' && op.custom_value
        ? t('people-use-with-account-for', { ...values, label, address, account: op.custom_value })
        : t('people-use-the-address-for', { ...values, label, address });
    }
    case 'rename_person': {
      let parts = op.credit ? 'credit' : 'none';
      if (op.payment) parts = op.credit ? 'both' : 'payment';
      // `same`: the person already has the new name.
      const same = name === op.name ? 'yes' : 'no';
      return t('people-rename-in-feeds', { ...values, same, name: op.name, count, parts });
    }
    case 'add_to_releases': {
      const parts = [];
      if (op.payee) parts.push(t('people-a-payee-with', { percent: percentText(op.payee.percent) }));
      if (op.credit) parts.push(t('people-a-credit'));
      if (op.support_link) parts.push(t('people-a-support-link'));
      return t('people-add-as-in', { ...values, parts: nameList(parts), count });
    }
    case 'credit_feed': return t('people-add-as-a-credit-in', { ...values, count });
    case 'link_person_feed': {
      const review = { ...values, count: set.changed_feed_count };
      if (op.target.feed_id === null) return t('people-link-the-credits-of-to', review);
      return op.target.new ? t('people-make-the-person-feed-of', review) : t('people-add-the-release-to-the', review);
    }
    case 'remove_person': {
      const parts = [op.payee && t('people-a-payee'), op.credit && t('people-a-credit')].filter(Boolean);
      return t('people-remove-as-from', { ...values, parts: nameList(parts), count });
    }
    case 'correct': {
      const parts = [op.npub && t('people-the-nostr-key'), op.payment && t('people-the-payment-address'), op.img && t('people-the-picture'),
        op.href && t('people-the-website'), op.role && t('people-the-role'), op.other_payees && t('people-the-payees-with-this-name')].filter(Boolean);
      return t('people-correct-of-in', { ...values, parts: nameList(parts), count });
    }
    default: return '';
  }
}

// ---- The page "Check your feeds": the correction (ADR 0203 items 71, 71, 72 and 73, task 075c) ----

// The number of feeds that "Correct N Feeds" names: each feed that is not
// correct. The preview of the core leaves out a feed with no change.
export const correctCount = (check) => ((check && check.feeds) || []).filter((f) => f.state !== 'correct').length;

export const correctButtonLabel = (count) => t('people-correct-count-feeds', { count });
export const correctTitle = (name) => t('people-correct-the-feeds-of', { name });
export const correctEmpty = () => t('people-each-selected-feed-is-correct');
export const correctNoChange = () => t('people-select-a-change-to-see');

// The IDs of the feeds that the preview covers: each feed that is not correct.
export const correctFeedIds = (check) => ((check && check.feeds) || []).filter((f) => f.state !== 'correct').map((f) => f.feed_id);

// The first Nostr key of a person, or an empty text.
const firstNpub = (person) => ((person.keys || [])[0] || {}).npub || '';

// The start state of the sheet. Each change starts selected, except the
// payees with this name, because that change moves a payment to a different
// wallet.
export function correctStart(person, keyOnly = false) {
  const can = {
    key: (person.keys || []).length > 0,
    payment: Boolean(person.default_address && (person.wallets || []).length),
    picture: Boolean(trimmed(person.img)),
    website: Boolean(trimmed(person.href)),
    role: Boolean(trimmed(person.usual_role)),
  };
  return {
    key: can.key, npub: firstNpub(person), payment: keyOnly ? false : can.payment,
    picture: !keyOnly && can.picture, website: !keyOnly && can.website,
    role: !keyOnly && can.role, other_payees: false,
  };
}

// The key of the change "Nostr key" when the profiles are known: the first
// key with no warning of ADR 0203 item 58. When each key has the warning, the
// change starts not selected, so that Studio writes no key of a different
// account by default. `fields` is the state before the profiles came.
export function correctKeyStart(person, fields, profiles) {
  const keys = person.keys || [];
  const good = keys.find((k) => !keyWarning(k.npub, profiles, person.name));
  if (good) return { ...fields, npub: good.npub };
  return { ...fields, key: false };
}

// Show the payment count and the default address of the person.
export function otherPayeesLine(name, defaultAddress, count) {
  const known = defaultAddress ? 'yes' : 'no';
  const address = defaultAddress ? addressPart(defaultAddress) : '';
  return t('people-payments-to-the-name-go', { count, name, known, address });
}

// The text of the sheet with no feed row.
export const correctEmptyText = (fields, options) => (
  options.length > 0 && !options.some((option) => fields[option.id]) ? correctNoChange() : correctEmpty());

// The changes of the sheet: only a kind with a place in a selected feed (ADR
// 0294 item 15). `selectedIds` is null before the feed rows are known.
export function correctOptions(person, fields, profiles = null, possible = null, selectedIds = null) {
  const changes = (possible?.feeds || [])
    .filter((feed) => selectedIds === null || selectedIds.includes(feed.feed_id))
    .flatMap((feed) => feed.changes || []);
  const can = new Set(changes.map((change) => change.kind));
  const paymentCount = changes.filter((change) => change.kind === 'other_payees')
    .reduce((count, change) => count + (change.payment_count || 0), 0);
  const warning = keyWarning(fields.npub, profiles, person.name);
  const all = [
    ['key', t('people-nostr-key'), warning ? t('people-put-their-nostr-key-with-warning', { warning }) : t('people-put-their-nostr-key-into')],
    ['payment', t('people-payment-address'), t('people-pay-their-default-address-in')],
    ['picture', t('people-picture'), t('people-put-their-picture-into-each')],
    ['website', t('people-website'), t('people-put-their-website-into-each')],
    ['role', t('people-role'), t('people-give-their-usual-role-to')],
    ['other_payees', t('people-replace-other-addresses-named', { name: person.name }), otherPayeesLine(person.name, person.default_address, paymentCount)],
  ];
  return all.filter(([id]) => can.has(id)).map(([id, label, line]) => ({ id, label, line }));
}

// The choices of the menu "Key", or an empty list for a person with one key.
export const correctKeyChoices = (person, profiles = null) => ((person.keys || []).length < 2 ? []
  : person.keys.map((k) => [k.npub, profileName(k.npub, profiles) || shortKey(k.npub)]));

// The fields with only the changes that the sheet shows. `options` is the
// answer of `correctOptions` for the selected feeds. A hidden change has no
// place in a selected feed, and Review must not name it (UI finding 149).
export function shownCorrection(fields, options) {
  const shown = new Set(options.map((option) => option.id));
  return Object.fromEntries(Object.entries(fields).map(([id, value]) => [id, id === 'npub' || shown.has(id) ? value : false]));
}

// The `PersonOperation` of the correction. The core checks each value.
export function correctBody(fields) {
  return {
    kind: 'correct',
    key: fields.key && fields.npub ? fields.npub : null,
    payment: !!fields.payment,
    picture: !!fields.picture,
    website: !!fields.website,
    role: !!fields.role,
    other_payees: !!fields.other_payees,
  };
}

// The action words of each kind of change (ADR 0294 items 17 and 19).
const CORRECTION_ACTION = {
  get key() { return t('people-put-their-nostr-key'); }, get payment() { return t('people-pay-their-default-address'); }, get picture() { return t('people-put-their-picture'); },
  get website() { return t('people-put-their-website'); }, get role() { return t('people-give-their-usual-role'); },
};

// Give the action line for one place and correction kind.
export function correctPlaceLine(place, kind, name = '', source = 'release') {
  const action = kind === 'other_payees' ? t('people-replace-the-address-named', { name }) : CORRECTION_ACTION[kind];
  if (!action) return '';
  if (place.kind === 'channel') return t('people-release-action', { action, source });
  if (place.kind === 'live_item') return t('people-live-show-action', { title: String(place.title), action });
  if (place.kind === 'item') {
    if (source === 'podcast') return t('people-episode-action', { title: place.title || t('shell-untitled-episode'), action });
    const title = String(place.title);
    return t('people-track-action', { number: String(place.number), title, action });
  }
  return '';
}

function correctionLines(feed, fields, name) {
  const source = isPodcast(feed) ? 'podcast' : 'release';
  return (feed.changes || []).filter((change) => fields[change.kind])
    .flatMap((change) => change.places.map((item) => correctPlaceLine(item, change.kind, name, source))).filter(Boolean);
}

// ---- The recipient picker (ADR 0203 item 86, task 066a) ----

const sameKey = (a, b) => a.address === b.address && (a.custom_key || null) === (b.custom_key || null)
  && (a.custom_value || null) === (b.custom_value || null);

// The identity of a recipient in a list: its address, its custom key and its
// custom value (ADR 0207 item 3).
export const recipientIdentity = (r) => `${r.address || ''}\u0000${r.custom_key || ''}\u0000${r.custom_value || ''}`;

// The new recipient from a person: the name of the person and the values of
// the default address. It is a start value, with no split (ADR 0030).
export function recipientFromPerson(person) {
  const key = person.default_address || {};
  const wallet = (person.wallets || []).find((w) => sameKey(w.key, key));
  // A default address that joins a wallet through the keysend lookup is not
  // a wallet row. Its start type follows the rule of the core: an address
  // with "@" is a Lightning address, else a node key (task 064b).
  const type = wallet && wallet.recipient_type ? wallet.recipient_type : (key.address || '').includes('@') ? 'lnaddress' : 'node';
  return {
    name: person.name, recipient_type: type, address: key.address ?? null, split: '',
    custom_key: key.custom_key ?? null, custom_value: key.custom_value ?? null, fee: null,
  };
}

// The rows of the recipient picker. `people` is the list of `GET /people`
// and `recipients` is the list of `GET /recipients`. A person with no wallet
// or no default address has no row. A payee row is an address with no person.
export function recipientPickRows(people, recipients) {
  const rows = (people || []).filter((p) => p.default_address && (p.wallets || []).length > 0).map((person) => {
    const start = recipientFromPerson(person);
    const found = (recipients || []).flatMap((e) => e.addresses || []).find((m) => sameKey(m, start));
    const member = { ...start, provider: found ? found.provider : null };
    return { id: person.id, name: displayName(person), img: person.img, line: t('people-adds-the-member', { member: memberText(member) }), identity: recipientIdentity(start), recipient: start, person };
  });
  const payees = (recipients || []).filter((e) => e.saved_id === null || e.saved_id === undefined).flatMap((entry) => {
    const members = entry.addresses || [];
    const list = members.length === 0 ? [entry] : members.map((m) => ({ ...m, name: m.name || entry.name }));
    return list.map((m) => ({
      name: m.name || m.address || t('people-recipient'), line: withFee(memberText(m), m), identity: recipientIdentity(m),
      // A fee payee starts as a fee. The user can change it in the editor.
      recipient: { name: m.name, recipient_type: m.recipient_type, address: m.address, split: '', custom_key: m.custom_key ?? null, custom_value: m.custom_value ?? null, fee: m.fee ? 'true' : null },
    }));
  });
  return { people: rows, payees };
}

// ---- The pickers of the credits and the support links (ADR 0203 items 87 and 88) ----

const firstKey = (person) => ((person.keys || []).find((k) => k.npub) || {}).npub || null;

// The new credit from a person: a start value. An empty value gives no
// attribute. The group is the usual group of the person (ADR 0112).
export function creditFromPerson(person) {
  const text = (value) => (value && String(value).trim() !== '' ? value : null);
  return { name: person.name, role: text(person.usual_role), group: text(person.usual_group), img: text(person.img), href: text(person.href), npub: firstKey(person) };
}

// The rows of the credits picker. A row is taken when the list has a credit
// with the same Nostr key or the same name.
export function creditPickRows(people, persons) {
  const keys = new Set((persons || []).map((p) => p.npub).filter(Boolean));
  const names = new Set((persons || []).map((p) => sortKey(p.name ?? '')).filter((n) => n !== ''));
  return (people || []).map((person) => {
    const credit = creditFromPerson(person);
    const parts = [roleName(credit.role, credit.group), credit.npub ? shortKey(credit.npub) : null].filter(Boolean);
    const taken = (credit.npub !== null && keys.has(credit.npub)) || names.has(sortKey(person.name ?? ''));
    return { id: person.id, name: displayName(person), line: parts.join(' · '), taken, credit, person };
  });
}

// The people list of the sheet "Find a Nostr profile" (ADR 0137 items 1 and 2):
// one row for each Nostr key of each person. The key of the field has no row.
export function nostrPickRows(people, current) {
  return (people || []).flatMap((person) => (person.keys || []).filter((k) => k.npub && k.npub !== current).map((k) => ({
    id: `${person.id}-${k.npub}`, name: person.name, line: k.npub, npub: k.npub, person,
  })));
}

const isEmpty = (value) => value === null || value === undefined || String(value).trim() === '';

// The new support link from a link of a person: a start value.
export const fundingFromLink = (link) => ({ label: link.label ?? '', url: link.url ?? null });

// The rows of the support links picker: one row for each support link of
// each person. A row is taken when the list has the same address.
export function supportPickRows(people, fundings) {
  const urls = new Set((fundings || []).map((f) => String(f.url ?? '').trim()).filter((u) => u !== ''));
  return (people || []).flatMap((person) => (person.support_links || []).map((link) => ({
    id: `${person.id}-${link.id ?? link.url}`, name: link.label || link.url, line: `${displayName(person)} · ${link.url}`,
    taken: urls.has(String(link.url ?? '').trim()), funding: fundingFromLink(link), person,
  })));
}

// A list of a sheet with this number of rows or more starts closed (ADR 0145
// item 2).
const FOLD_AT = 6;
export const foldStartsOpen = (count) => count < FOLD_AT;

const present = (entries) => Object.fromEntries(entries.filter(([, value]) => !isEmpty(value)));

// The choices of a feed of musicindex for each sheet (ADR 0145 items 3 and 5).
// The values come from `GET /musicindex/values/{guid}`, and `hit` is the row of
// a feed that is not an artist or a label. The title of such a feed is not the
// name of a person, and its website and key are not of the artist. Each value
// is a start value.
export function creditChoices(values, hit = null) {
  const start = present(hit
    ? [['name', hit.artist], ['img', values.image_url]]
    : [['name', values.title], ['img', values.image_url], ['href', values.website], ['npub', values.npub]]);
  // The credits of the feed and its tracks (ADR 0146 item 8). A credit with the
  // name of the feed joins its row, so the row keeps the role of that credit.
  const creditValues = (c) => present([['name', c.name], ['role', c.role], ['group', c.group], ['img', c.img], ['href', c.href], ['npub', c.npub]]);
  const credits = (values.credits || []).filter((c) => !isEmpty(c.name));
  const same = credits.find((c) => sortKey(c.name) === sortKey(start.name ?? ''));
  const whole = Object.keys(start).length === 0 ? [] : [{
    id: 'feed', title: start.name || t('people-the-feed'),
    line: roleName(same?.role, same?.group) || (hit ? t('people-the-artist-of-this-feed') : t('people-this-artist-or-label-feed')),
    values: same ? { ...start, ...creditValues(same), name: start.name } : start,
  }];
  return [...whole, ...credits.filter((c) => c !== same).map((c) => ({
    id: `${c.name} ${c.role ?? ''}`, title: c.name, line: roleName(c.role, c.group) || t('people-no-role'), values: creditValues(c),
  }))];
}

// The values from a selected Music Index page for an open credit (ADR 0169
// items 2 to 4). Empty fields fill at once, different values need Replace,
// and list values keep their current items when the user selects Add.
// A list field of `current` gives Add. A key of the page that is not a field
// of the credit gives no row.
export function creditFillRows(current, page) {
  const fields = ['name', 'role', 'group', 'img', 'href', 'npub'];
  return Object.entries(page || {}).flatMap(([id, value]) => {
    if (isEmpty(value)) return [];
    const existing = current?.[id];
    if (Array.isArray(existing)) {
      const before = Array.isArray(existing) ? existing : [];
      const additions = (Array.isArray(value) ? value : [value]).filter((item) => !before.includes(item));
      return additions.length ? [{ id, value: additions, action: 'add' }] : [];
    }
    if (!fields.includes(id)) return [];
    if (isEmpty(existing)) return [{ id, value, action: 'fill' }];
    return existing === value ? [] : [{ id, value, action: 'replace' }];
  });
}

// The text of a different value in an open credit. A role and a group show the
// name of the list. When the credit shows the same name already, the text of
// the feed shows, so that the user sees the difference.
export function creditFillText(current, field, value, group = null) {
  if (field !== 'role' && field !== 'group') return value;
  const nameOf = (text, of) => (field === 'role' ? roleName(text, of) : groupName(text));
  const name = nameOf(value, group);
  return name === nameOf(current[field], current.group) ? value : name;
}

// The labels of the fields of an open credit, for the rows and the line of a
// fill from Music Index.
export const CREDIT_FIELD_LABELS = { get name() { return t('people-name'); }, get role() { return t('people-role'); }, get group() { return t('people-group'); }, get img() { return t('people-picture-address'); }, get href() { return t('people-website'); }, get npub() { return t('people-nostr-key'); } };

// A Nostr picture proposal for an empty credit field.
export function nostrPictureProposal(picture, profile) {
  if (picture || !profile?.picture) return null;
  return { line: t('people-from-the-nostr-profile-2'), picture: profile.picture, address: profile.picture };
}

// The line after a fill of an open credit (ADR 0182 item 20). `rows` are the
// rows of `creditFillRows`, and `after` is the credit after the fill. With no
// filled field, it gives null.
export function creditFillNote(rows, after) {
  const names = (rows || []).filter((row) => row.action === 'fill').map((row) => CREDIT_FIELD_LABELS[row.id] || row.id);
  return names.length ? { text: t('people-filled-from-music-index', { names: names.join(', ') }), values: JSON.stringify(after) } : null;
}

// The text of the line while the credit has the values of the fill. The next
// edit of the credit changes its values, and the line goes (ADR 0182 item 20).
export const creditFillNoteText = (note, person) => (note && note.values === JSON.stringify(person) ? note.text : null);

// Apply one selected fill row while preserving any values already in a list.
export function creditFillValue(current, row) {
  if (row.action === 'add') {
    const before = Array.isArray(current[row.id]) ? current[row.id] : [];
    return [...before, ...row.value.filter((item) => !before.includes(item))];
  }
  return row.value;
}

// A result of "Find a Nostr profile" with a missing name or picture takes it from
// the person that holds the key (ADR 0146 item 5).
export function withPersonValues(profile, people) {
  const person = (people || []).find((p) => (p.keys || []).some((k) => k.npub === profile.npub));
  if (!person) return profile;
  return { ...profile, name: profile.name || person.name || null, picture: profile.picture || person.img || null };
}

// The Nostr key of a feed. It comes with the name and the picture that the sheet
// "Find a Nostr profile" can use (ADR 0145 item 15).
export const nostrChoices = (values) => (isEmpty(values.npub) ? [] : [{ id: 'key', values: { npub: values.npub, name: values.title ?? null, picture: values.image_url ?? null } }]);

export const fundingChoices = (values) => (isEmpty(values.website) ? [] : [{ id: 'website', values: { url: values.website } }]);

export const recipientChoices = (values) => (values.routes || []).filter((r) => !isEmpty(r.address)).map((r) => {
  return { id: `${r.address} ${r.custom_key ?? ''} ${r.custom_value ?? ''}`, title: r.name || r.address, line: memberText(r), values: r };
});

// The footer button of the sheet "Copy from a Feed" (ADR 0145 item 13).
export const addRecipientsLabel = (count) => (count === 0 ? t('people-add-recipients') : t('people-add-count-recipients', { count }));

// The heading of the recipients of a track. A single has one track with the
// title of its feed, and the back row already names that title.
export const trackHeading = (track, feed) => (track === feed ? t('people-recipients-of-this-track') : t('people-recipients-of', { track }));


// The filter checks the name, the Nostr key or the other text of the row.
export function filterRows(rows, query) {
  return rows.filter((row) => row.npub
    ? nameMatches([row.name], query) || addressMatches([row.npub], query)
    : nameMatches([`${row.name || ''} ${row.line || ''}`], query));
}

// The identity of each address of each wallet that is in a person, from the
// list of `GET /recipients`. The value editor hides "Add to People" for them.
export function personKeys(recipients) {
  const keys = new Set();
  for (const entry of recipients || []) {
    if (entry.saved_id === null || entry.saved_id === undefined) continue;
    const members = (entry.addresses || []).length > 0 ? entry.addresses : [entry];
    for (const m of members) keys.add(recipientIdentity(m));
  }
  return keys;
}

// ---- Add to a person, more from your feeds and merge (ADR 0203 items 38, 39, 30, 53, 54, 55, 50, 31 and 32, task 067e) ----

// The choices of a select menu of people, A to Z. `exceptId` leaves out one
// person, such as the person that keeps the merge.
export function personChoices(people, exceptId = null) {
  return (people || [])
    .filter((p) => p.id !== exceptId)
    .slice()
    .sort((a, b) => compareNames(a.name, b.name))
    .map((p) => [String(p.id), p.name]);
}

// The title of the sheet that adds a payee with no person to a person
// (ADR 0203 item 80).
export const addToTitle = (name) => t('people-add-to-a-person', { name });
// The hint under a person of the sheet "Check: {name}" (ADR 0203 item 39).
export const addToHint = () => t('people-studio-adds-the-selected-items');
export const addItemsLabel = (count) => t('people-add-count-items', { count });

const trimmed = (text) => String(text ?? '').trim();
const sameCreditName = (c, item) => c.normal !== undefined && item.normal !== undefined && c.normal === item.normal;
const keyParts = (k) => `${k.address || ''}\u0000${k.custom_key || ''}\u0000${k.custom_value || ''}`;

// The keys that a person has for payment: each wallet key and each member
// of each wallet. This is a display check only. The core adds each item once.
const walletKeys = (person) => new Set((person.wallets || []).flatMap((w) => [
  keyParts(w.key || {}),
  ...(w.members || []).map((m) => keyParts(m.key || m)),
]));

// Whether the person has an item of the group `credits`, `recipients` or
// `keys` already.
export function hasItem(person, group, item) {
  if (!person) return false;
  if (group === 'credits') return (person.credit_names || []).some((c) => sameCreditName(c, item))
    && (!item.npub || (person.keys || []).some((key) => key.npub === item.npub));
  if (group === 'keys') return (person.keys || []).some((k) => k.npub === item);
  return walletKeys(person).has(keyParts(item.key || {}));
}

// The rows of the sheet "Add to a Person". Each row has its group and
// its index in the state, `already` with the name of the person, and
// `checked`. A row that the person has already has no check box.
export function addToRows(state, person, titles = null, profiles = null, feeds = null) {
  const status = (group, r, i, row) => {
    const already = hasItem(person, group, r.item);
    const flag = already ? t('people-already-in', { name: person.name }) : t('people-new');
    // A new person has no flag: no item is in it yet.
    return { group, index: i, already, checked: !already && r.checked, ...row, lines: person ? [...row.lines, flag] : row.lines };
  };
  const groups = [
    ['credits', t('people-credits'), (item) => creditItemRow(item, titles, feeds)],
    ['recipients', t('people-payment-addresses'), payeeItemRow],
    ['keys', t('people-nostr-key'), (npub) => keyItemRow(npub, profiles, state.name)],
  ].map(([group, title, rowOf]) => ({
    group, title, rows: (state[group] || []).map((r, i) => status(group, r, i, rowOf(r.item))),
  }));
  // The group "Websites" is below the credits (ADR 0281 item 7).
  groups.splice(1, 0, { group: 'websites', title: t('people-websites'),
    rows: (state.websites || []).map((row, index) => ({ ...row, group: 'websites', index, already: false, lines: [row.line] })) });
  return groups.filter((g) => g.rows.length > 0);
}

// The number of items that the button adds: the checked items that the
// person does not have.
export const addSelectedCount = (state, person) => ['credits', 'recipients', 'keys']
  .reduce((n, group) => n + state[group].filter((r) => r.checked && !hasItem(person, group, r.item)).length, 0)
  + (state.websites || []).filter((row) => row.checked).length;

// The body of `POST /people/{id}/items` from the sheet "Add to a Person".
export function addItemsBody(state, person) {
  const chosen = (group) => state[group].filter((r) => r.checked && !hasItem(person, group, r.item));
  return {
    credits: chosen('credits').map((r) => [r.item.name, r.item.href, r.item.npub]),
    recipients: chosen('recipients').map((r) => [r.item.key, r.item.recipient_type]),
    keys: chosen('keys').map((r) => r.item),
    websites: (state.websites || []).filter((r) => r.checked).map((r) => r.website),
  };
}

// ---- The sheet "Check: {name}" (ADR 0203 items 38 to 40, task 075c) ----

// The value of the menu entry "A new person".
export const NEW_PERSON = 'new';
// The value of the placeholder "Select a person" (ADR 0218 item 10).
export const SELECT_PERSON = '';

export const checkSheetTitle = (name) => t('people-check-the-name', { name });

// The hint of the menu "Person" when it shows the person with the name of
// the suggestion (ADR 0203 item 39).
export const matchHint = () => t('people-you-have-a-person-with');

// The hint under the menu of the link of a new person (ADR 0132 item 10).
export const newMemberHint = () => t('people-the-artist-or-label-page');

// The hint under the items of a new person.
export const newPersonHint = () => t('people-select-the-items-that-are');

// ADR 0272 items 7 and 8: no person starts this sheet on "A new person".
export function checkSheetStart(suggestion, profiles = null, people = []) {
  const hasPeople = (people || []).length > 0;
  const personId = !hasPeople ? NEW_PERSON
    : suggestion.person_id === null || suggestion.person_id === undefined ? SELECT_PERSON : String(suggestion.person_id);
  return { ...makePersonStart(suggestion, profiles), personId, showPerson: hasPeople };
}

// The choices of the menu "Person": "A new person", then each person A to Z.
export const checkSheetChoices = (people) => [[NEW_PERSON, t('people-a-new-person')], ...personChoices(people)];

// The hint of the menu: the text for the person that matches the suggestion.
export const checkSheetHint = (suggestion, personId) => (
  suggestion.person_id !== null && suggestion.person_id !== undefined && String(suggestion.person_id) === personId ? matchHint() : undefined);

// The person of the menu, or null for "A new person" and "Select a person".
export const checkSheetPerson = (state, people) => (state.personId === NEW_PERSON || state.personId === SELECT_PERSON ? null
  : (people || []).find((p) => String(p.id) === state.personId) || null);

// The label of the primary button: "Add 1 Item" or "Add N Items" for a person,
// "Add the Items" with no selection, else "Make the Person".
export const checkSheetLabel = (state, person) => (person ? addItemsLabel(addSelectedCount(state, person))
  : state.personId === SELECT_PERSON ? t('people-add-the-items') : t('people-make-the-person'));

// True when the primary button works: a person with one new selected item,
// or a new person with a name. With no selection, it is false.
export const checkSheetReady = (state, person) => (person ? addSelectedCount(state, person) > 0
  : state.personId === SELECT_PERSON ? false : trimmed(state.name) !== '');

// ---- The sheet "Add to a Person: {name}" of a payee (ADR 0203 item 80) ----

export const walletToPersonHint = () => t('people-studio-keeps-this-wallet-with');

// ADR 0272 item 9: this sheet starts on "A new person" when none exists.
export function walletToPersonStart(name, people = [], matchingPersonId = null) {
  const hasPeople = (people || []).length > 0;
  const personId = !hasPeople ? NEW_PERSON
    : matchingPersonId === null || matchingPersonId === undefined ? SELECT_PERSON : String(matchingPersonId);
  return { personId, name: String(name ?? ''), showPerson: hasPeople };
}

// True when the primary button works.
export const walletToPersonReady = (state) => state.personId !== SELECT_PERSON && (state.personId !== NEW_PERSON || trimmed(state.name) !== '');

// The label of the primary button.
export const walletToPersonLabel = (state) => (state.personId === NEW_PERSON ? t('people-make-the-person') : t('people-add-the-wallet'));

export const moreHint = () => t('people-studio-found-these-items-with');

const CAUSES = {
  get same_name() { return t('people-the-name-is-the-name'); },
  get same_credit_name() { return t('people-the-name-is-a-credit'); },
  get same_npub() { return t('people-the-nostr-key-is-a'); },
  get same_wallet() { return t('people-the-wallet-is-a-wallet'); },
};
export const causeText = (cause) => CAUSES[cause] || '';

// The rows of the section "More from your feeds" from `GET /people/{id}/more`.
// `key` is the stable key of the row, and `body` is the body of the Add. A
// credit with a Nostr key shows the profile of the key (ADR 0203 item 57),
// with the warning of item 18 for the name `name` of the person.
// The places of a role in words: "the album", or "track 3 "Night Song"". More
// than three places give the first two and "and N more" (ADR 0203 item 68).
function rolePlaceText(places, kind) {
  const names = (places || []).map((p) => {
    if (p.kind === 'channel') return t('people-the-release-kind', { kind });
    const title = (p.title || '').trim() || (kind === 'podcast' ? t('people-untitled-item') : t('people-untitled-track'));
    if (kind === 'podcast') return t('people-title-in-quotes', { title });
    return p.number ? t('people-track-number-and-title', { number: String(p.number), title }) : t('people-title-in-quotes', { title });
  });
  if (names.length <= 3) return names.join(', ');
  return t('people-two-places-and-more', { first: names[0], second: names[1], count: names.length - 2 });
}

// The places of each shown role name. Two roles of the feed can have one shown
// name, and a place with the two roles occurs one time (musicindex ADR 0162
// R-LANG-10). The release comes first, then the tracks in the feed sequence.
function shownRolePlaces(roles) {
  const names = new Map();
  for (const { role, group, places } of roles || []) {
    const name = roleName(role, group);
    if (!names.has(name)) names.set(name, new Map());
    for (const place of places || []) names.get(name).set(JSON.stringify(place), place);
  }
  const rank = (place) => (place.kind === 'channel' ? -1 : place.number ?? Infinity);
  const inOrder = (a, b) => (rank(a) === rank(b) ? 0 : rank(a) - rank(b));
  return [...names].map(([name, places]) => [name, [...places.values()].sort(inOrder)]);
}

// The title and role lines of a credit in "More from your feeds" (ADR 0203 item 7).
// With more than one feed, the heading gives the count and each line gives the feed title.
function creditWhere(item, titles, feeds) {
  const byId = new Map((feeds || []).map((f) => [f.id, f]));
  const feedIds = item.feeds || [];
  const many = feedIds.length > 1;
  const hasPodcast = feedIds.some((id) => isPodcast(byId.get(id) || {}));
  const title = many
    ? (hasPodcast ? feedCount(feedIds.length) : t('people-count-releases', { count: feedIds.length }))
    : titleOf(titles, feedIds[0]);
  const lines = [];
  for (const fp of item.feed_places || []) {
    const kind = releaseCode(byId.get(fp.feed_id));
    for (const [name, places] of shownRolePlaces(fp.roles)) {
      const text = `${name} · ${rolePlaceText(places, kind)}`;
      lines.push(many ? `${titleOf(titles, fp.feed_id)}: ${text}` : text);
    }
  }
  // List the feed titles when the credit has no role or place.
  if (lines.length === 0 && many) lines.push(feedIds.map((id) => titleOf(titles, id)).join(', '));
  return { title: feedIds.length === 0 ? feedCount(0) : title, lines };
}

export function moreRows(items, titles = null, profiles = null, name = '', feedList = null) {
  return (items || []).map((item) => {
    const feeds = (item.feeds || []).map((id) => titleOf(titles, id)).join(', ');
    if (item.kind === 'credit') {
      const roles = roleNamesOf(item.roles).join(', ');
      const hasRoles = (item.roles || []).length > 0 ? 'yes' : 'no';
      const key = `c\u0000${item.name}\u0000${item.href}\u0000${item.npub}`;
      const nameLine = item.name ? [t('people-credited-as', { name: item.name })] : [];
      const where = creditWhere(item, titles, feedList);
      if (item.npub) {
        const row = keyRow(item.npub, profiles, name);
        const lines = [...row.lines, t('people-nostr-key-in-the-credit', { hasRoles, roles }), ...where.lines, ...nameLine, causeText(item.cause)];
        return { ...row, key, lines, npub: item.npub, body: moreItemBody(item) };
      }
      const lines = [...where.lines, ...nameLine, causeText(item.cause)];
      return { key, title: where.title, lines, npub: null, body: moreItemBody(item) };
    }
    const lines = [...(item.name ? [t('people-the-name-in-that-feed-is', { name: item.name })] : []), feeds || feedCount(0), causeText(item.cause)];
    return { key: `p${keyParts(item.key)}`, title: addressText(item.key, item.recipient_type), lines, npub: null, body: moreItemBody(item) };
  });
}

// The label of the button that adds a row of "More from your feeds". A row with
// a key warning also has "Correct the Feeds" (ADR 0138 item 1).
export const moreAddLabel = (row, person) => (row.warning ? t('people-add-anyway') : t('people-add-to', { name: person.nickname || person.name }));

// The body of `POST /people/{id}/items` for one item of "More from your feeds".
export function moreItemBody(item) {
  if (item.kind === 'credit') return { credits: [[item.name, item.href, item.npub]], recipients: [], keys: [] };
  return { credits: [], recipients: [[item.key, item.recipient_type]], keys: [] };
}

// ---- The sheet "Merge with a Person" ----

export const mergeTitle = (name) => t('people-merge-with', { name });
export const mergeHint = (name) => t('people-studio-moves-each-item-of', { name });
export const noOtherText = () => t('people-no-other-person-yet');

// The links of the selected person: wallets, Nostr keys, credit names and
// support links, one row each.
export function mergeLinks(other, profiles = null) {
  if (!other) return [];
  return [
    ...(other.wallets || []).map((w) => ({ key: `w${w.id}`, title: addressText(w.key, w.recipient_type), lines: [] })),
    ...(other.keys || []).map((k) => ({ key: `k${k.id}`, npub: k.npub, title: keyRow(k.npub, profiles).title, mono: keyRow(k.npub, profiles).mono, lines: [t('people-nostr-key')] })),
    ...(other.credit_names || []).map((c) => {
      const use = (other.credit_name_uses || []).find((u) => u.id === c.id);
      const line = use?.feeds === 1 ? [t('people-credit-name-2'), use.title, roleNamesOf(use.roles).join(', ')].filter(Boolean).join(' · ')
        : use?.feeds > 1 ? `${t('people-credit-name-2')} · ${feedCount(use.feeds)}` : t('people-credit-name-2');
      return { key: `c${c.id}`, title: c.name || t('people-credit-name-2'), lines: [line] };
    }),
    ...(other.support_links || []).map((l) => ({ key: `s${l.id}`, title: l.label || l.url, lines: [t('people-support-link')] })),
  ];
}

// The result line of the merge: the counts of the links that the person
// has after the merge. This is a display count. The core merges the links.
export function mergeResult(keep, other) {
  const union = (listOf, idOf) => new Set([...listOf(keep), ...listOf(other)].map(idOf)).size;
  const counts = [
    [union((p) => p.keys || [], (k) => k.npub), (count) => t('people-count-nostr-keys', { count })],
    [union((p) => p.wallets || [], (w) => keyParts(w.key || {})), (count) => t('people-count-wallets', { count })],
    [union((p) => p.credit_names || [], (c) => c.identity), (count) => t('people-count-credit-names', { count })],
    [union((p) => p.support_links || [], (l) => `${l.label}\u0000${l.url}`), (count) => t('people-count-support-links', { count })],
  ].filter(([n]) => n > 0).map(([n, text]) => text(n));
  return {
    title: keep.name,
    lines: [...(counts.length > 0 ? [counts.join(' · ')] : []), t('people-name-picture-and-default-address', { name: keep.name })],
  };
}

// The body of `POST /people/{id}/merge`.
export const mergeBody = (otherId) => ({ other: Number(otherId) });

// ---- Find on musicindex (ADR 0117, task 080b) ----

// The address of a search. `plain` marks a start text that the person did not
// edit (ADR 0151 item 3).
export const lookupAddress = (path, text, plain) => `${path}?q=${encodeURIComponent(text)}${plain ? '&plain=true' : ''}`;

// The text of the search sheet (ADR 0117 item 2, ADR 0163 item 2).
export const findHint = () => t('people-studio-searches-the-artist-and');
export const findOneHint = () => t('people-studio-searches-the-feeds-on');
export const findOneEmpty = () => t('people-no-feed-on-music-index');
export const findEmpty = () => t('people-no-artist-or-label-feed');
// `findEmpty` shows only when a request ran and gave no rows (ADR 0151 item 9).
// The request is for the text that the field holds, and the field list is
// closed (ADR 0168 item 3). `searchedFor` is the text of the last finished
// search.
export const showFindEmpty = ({ rows, error, searched, query, searchedFor, listOpen = false }) => searched === true
  && searchedFor === query.trim() && !listOpen && rows !== null && rows.length === 0 && !error;
export const findWait = () => t('people-searching');
// The note of the sheet "From Music Index" (ADR 0163 item 10).
export const fillNote = () => t('people-studio-puts-the-values-in');

// The levels of the search sheet, in sequence (ADR 0117 item 4, ADR 0333
// item 4).
export const LOOKUP_LEVELS = [
  { level: 'role', get heading() { return t('people-confirmed'); }, get note() { return t('people-the-feed-and-its-releases'); } },
  { level: 'two_way', get heading() { return t('people-two-way-links'); }, get note() { return t('people-the-feed-and-its-releases-name'); } },
  { level: 'name_only', get heading() { return t('people-claims'); }, get note() { return t('people-no-release-names-this-feed'); } },
];

// The rows of a search in their levels. A level with no row is left out. In
// a level, the rows keep the sequence of the search (ADR 0117 item 4).
export const lookupGroups = (rows) => LOOKUP_LEVELS
  .map((group) => ({ ...group, rows: (rows || []).filter((row) => row.level === group.level) }))
  .filter((group) => group.rows.length > 0);

// The dot class, the type line and the help text of a row (ADR 0117 item 4,
// ADR 0333 items 3, 5 and 6). The core gives the words of the link state.
// The count holds releases of each kind, so it says "release" (musicindex
// ADR 0085 R-WORD-9 item 5). The dot of a confirmed role is filled. The dots
// of the other kinds are hollow.
export function lookupKind(row) {
  const kind = row.kind || {};
  const link = row.link || null;
  const count = row.releases == null ? '' : ` · ${t('people-count-releases', { count: row.releases })}`;
  switch (kind.type) {
    case 'role': return { dot: kind.dot || 'feed', text: `${link?.row_text ?? ''}${count}`, help: link?.help_text ?? null };
    case 'inferred_artist': return { dot: 'artist hollow', text: `${link?.row_text ?? ''}${count}`, help: link?.help_text ?? null };
    case 'no_role': return { dot: 'feed hollow', text: t('people-feed-two-way-links-no'), help: null };
    default: return { dot: 'feed hollow', text: link?.row_text ?? '', help: link?.help_text ?? null };
  }
}

const VALUE_WORDS = {
  get picture() { return t('people-a-picture'); }, get website() { return t('people-a-website'); },
  get wallet() { return t('people-a-wallet-2'); }, get npub() { return t('people-a-nostr-key'); },
};

// The host of a row, then the values that it has (ADR 0117 item 7). The
// result is `null` for a row with no detail.
export function hasLine(row) {
  const has = row.has || {};
  const words = Object.keys(VALUE_WORDS).filter((key) => has[key]).map((key) => VALUE_WORDS[key]);
  const parts = [row.host, words.length > 0 ? nameList(words) : null].filter(Boolean);
  return parts.length > 0 ? parts.join(' · ') : null;
}

// The start value, the state and the words of each value of a feed (ADR 0117
// items 9 to 12).
export const alreadyValue = () => t('people-already-the-value-of-this');
const WALLET_WORDS = { get lnaddress() { return t('peoplepages-lnurl-address'); }, get node() { return t('people-node-address-2'); } };
const KEYSEND_WORDS = { get found() { return t('people-checked-with-keysend'); }, get no_data() { return t('people-no-keysend-data'); }, get failed() { return t('people-the-keysend-check-failed'); } };

// A value of another person has the name of that person (ADR 0203 item 9).
const otherName = (state) => (state && typeof state === 'object' && state.other_person ? state.other_person.name : null);
const isWebAddress = (value) => typeof value === 'string' && /^https?:\/\//i.test(value);

// The rows of the values sheet (ADR 0117 items 9 to 12). `pending` gives the
// values of the page: a picture or an information address starts selected
// when its field is empty. Wallet and Nostr key check boxes start clear.
export function fillRows(values, pending) {
  const rows = [];
  // The title of the page replaces the name, and the row starts selected
  // (ADR 0163 item 15).
  const title = String(values.title ?? '').trim();
  if (title !== '') {
    const same = title === String(pending.name ?? '').trim();
    rows.push({ id: 'name', title: t('people-name'), value: title, lines: [same ? alreadyValue() : t('people-the-title-of-the-page')], selectable: !same, selected: !same });
  }
  const picture = values.picture;
  if (picture && isWebAddress(picture.value)) {
    const current = picture.state === 'current';
    rows.push({
      id: 'img', title: t('people-picture'), value: picture.value, lines: current ? [alreadyValue()] : [],
      selectable: !current, selected: !current && pending.img === '', art: picture.value,
    });
  }
  const website = values.website;
  if (website && isWebAddress(website.value)) {
    const current = website.state === 'current';
    rows.push({
      id: 'href', title: t('people-information-address-2'), value: website.value, lines: [current ? alreadyValue() : t('people-the-link-of-the-feed')],
      selectable: !current, selected: !current && pending.href === '',
    });
  }
  (values.wallets || []).forEach((wallet, index) => {
    const state = wallet.state;
    const owned = state === 'current' || state === 'has_wallet';
    const name = otherName(state);
    const selectable = !!wallet.key && !owned && name === null;
    let status;
    if (owned) status = t('people-already-a-wallet-of-this');
    else if (name !== null) status = t('people-a-wallet-of', { name });
    else if (!wallet.key) status = t('people-this-wallet-has-no-address');
    const block = [t('people-the-value-block-of-the'), /^\d+$/.test(wallet.split || '') && t('people-share-of-the-split', { split: wallet.split })];
    const lines = [wallet.name ? t('people-paid-to', { name: wallet.name }) : t('people-the-feed-gives-no-name'), block.filter(Boolean).join(' · ')];
    if (wallet.lookup) lines.push(KEYSEND_WORDS[wallet.lookup]);
    lines.push(selectable ? t('people-a-feed-can-pay-a') : status);
    rows.push({
      id: `wallet:${index}`, title: t('people-wallet'), value: wallet.value, lines: [WALLET_WORDS[wallet.recipient_type] || t('people-wallet'), ...lines],
      selectable, selected: false,
      wallet: { key: wallet.key, recipient_type: wallet.recipient_type },
      other: wallet.matches !== true,
    });
  });
  const npub = values.npub;
  if (!npub) {
    rows.push({ id: 'npub', title: t('people-nostr-key'), value: null, lines: [t('people-this-feed-gives-no-nostr')], selectable: false, selected: false });
  } else {
    const current = npub.state === 'current';
    const name = otherName(npub.state);
    let lines = [];
    if (current) lines = [alreadyValue()];
    else if (name !== null) lines = [t('people-a-nostr-key-of', { name })];
    rows.push({
      id: 'npub', title: t('people-nostr-key'), value: npub.value, mono: true, npub: npub.value, lines,
      // A key of a different person has no check box, as a wallet of a
      // different person (ADR 0117 item 12). The core refuses it at the save.
      selectable: !current && name === null, selected: false,
    });
  }
  return rows;
}

// Split wallet rows for the Fill section and name the closed fold.
export function splitFillRows(rows, title) {
  const isOther = (row) => row.other === true || row.matches === false;
  const main = rows.filter((row) => row.id !== 'npub' && !isOther(row));
  const other = rows.filter(isOther);
  const tail = rows.filter((row) => row.id === 'npub');
  return {
    main,
    other,
    tail,
    title: t('people-other-recipients-on', { count: other.length, title }),
  };
}

// The text of the Fill button, for the number of selected rows (ADR 0117 item 13).
export const fillLabel = (count) => t('people-fill-count-fields', { count });

// The words of the primary button of the sheet "From Music Index" (ADR 0163
// item 9). `link` is true when the box "Link this page" is selected. Nothing
// selected gives null: the button is not available.
export const linkFillLabel = (link, count) => {
  if (link) return count > 0 ? t('people-link-and-fill-count-fields', { count }) : t('people-link');
  return count > 0 ? fillLabel(count) : null;
};

// The status of the sheet "From Music Index" while Studio reads the values
// of the page. The keysend check of each wallet can take some seconds.
export const valuesWait = () => t('people-reading-the-page-on-music');

// The main button of the sheet "From Music Index". While the values load,
// the button is not available, so that a click cannot link the page before
// the user sees the Fill rows. A failed lookup disables the button.
export const linkFillButton = ({ loading, error, link, count }) => {
  const label = linkFillLabel(link, count);
  return { label: label || t('people-fill'), disabled: loading || Boolean(error) || label === null };
};

// The words of the row "Link this page" (ADR 0163 items 6 and 7).
export const linkReadOnlyLine = () => t('people-read-only-subsequent-changes-of');
export const linkOwnLine = () => t('people-your-page-the-details-of');
export const alreadyLinked = () => t('people-already-linked');

// The row "Link this page" of the sheet "From Music Index" (ADR 0163 items
// 5 to 7). A page that the person has gives no check box. Other pages start
// selected.
export function linkRow(row, feeds, values) {
  const guid = String(row.feed_guid || '').toLowerCase();
  const own = (feeds || []).some((f) => f.podcast_guid && f.podcast_guid.toLowerCase() === guid);
  const already = pickLink(row, feeds, values) === null;
  return {
    selectable: !already,
    selected: !already,
    line: own ? linkOwnLine() : linkReadOnlyLine(),
    already,
  };
}

// The rows that a fill adds to the pending values (ADR 0117 item 14). `checked`
// gives the IDs of the checked rows. A picture or website joins its list.
// A wallet or Nostr key joins its list once.
export function fillPatch(rows, checked, pending, source = null) {
  const on = rows.filter((row) => row.selectable && checked.includes(row.id));
  const patch = {};
  const name = on.find((row) => row.id === 'name');
  if (name) patch.name = name.value;
  const picture = on.find((row) => row.id === 'img');
  const website = on.find((row) => row.id === 'href');
  let next = pending;
  if (picture) next = addPersonValue(next, 'picture', picture.value, source);
  if (website) next = addPersonValue(next, 'website', website.value, source);
  if (next.pictures !== pending.pictures) patch.pictures = next.pictures;
  if (next.websites !== pending.websites) patch.websites = next.websites;
  if (next.img !== pending.img) patch.img = next.img;
  if (next.href !== pending.href) patch.href = next.href;
  const wallets = on.filter((row) => row.wallet)
    .map((row) => row.wallet)
    .filter((wallet) => !pending.wallets.some((w) => keyValue(w.key) === keyValue(wallet.key)));
  if (wallets.length > 0) patch.wallets = [...pending.wallets, ...wallets];
  const npubs = on.filter((row) => row.npub).map((row) => row.npub).filter((npub) => !pending.keys.includes(npub));
  if (npubs.length > 0) patch.keys = [...pending.keys, ...npubs];
  return patch;
}

// The name that a link from the fold "Your artist and label pages" gives to
// a person: the title of the page replaces the name (ADR 0163 item 15).
export function linkName(pending, title) {
  const text = String(title ?? '').trim();
  return text !== '' && text !== String(pending.name ?? '').trim() ? { name: text } : {};
}

// The line of a filled field (ADR 0117 item 14). A row with no kind word
// gives the line with the word "feed" only.
export function fillSource(row) {
  const kind = row.kind || {};
  const word = kind.type === 'role' ? ((kind.roles || [])[0] || '').toLowerCase() : (kind.type === 'inferred_artist' ? 'artist' : '');
  const title = row.title || t('people-untitled-feed');
  // A known role is a code of the message. A different word is a value of the feed.
  const known = ROLES.includes(word) ? 'yes' : 'no';
  return word ? t('people-from-music-index-the-role-feed', { known, role: word, word, title }) : t('people-from-music-index-the-feed', { title });
}

// The link of a feed on musicindex.org (ADR 0117 item 8).
export const musicindexFeedUrl = (guid) => `https://musicindex.org/#feed=${encodeURIComponent(guid)}`;

// `noun` gives the words of the feed group: "Feed" or, for a new release,
// "Release" (ADR 0231 item 3).
export function feedWords(noun = 'Feed') {
  return {
    group: t('people-feed-group-heading', { noun }),
  };
}

export { saveNotice as peopleExportNotice } from './savenotice.js';

export function personLookupQuery(name, query, edited) {
  return [edited ? query : name, !edited];
}

// The feed rows of the sheet "Correct the Feeds" from the possible changes of
// the core. A row stays selected until the user clears it (ADR 0379 item 94).
export function cachedCorrectionRows(possible, fields, choices, name = '') {
  return (possible?.feeds || []).flatMap((feed) => {
    const lines = correctionLines(feed, fields, name);
    return lines.length ? [{
      id: feed.feed_id, title: feed.title, checked: choices[feed.feed_id] !== false, lines,
    }] : [];
  });
}
