import { SaveNotice } from './savenoticeview.js';
// The screens of the People area (ADR 0203, task 065). The components show
// the pages and call the API. The functions of `people.js` give each text
// and each state, and the core applies each rule (ADR 0042, ADR 0065).
import { html, useState, useEffect, useLayoutEffect, useRef } from './vendor/htm-preact-standalone.module.js';
import { useSheet, NostrKeyRow, NostrSheet, UndoButtons, useUndoKeys, DeleteUndoBar, DeleteUndoLine, OPEN_VERSIONS } from './editor.js';
import { makeHistory, focusedField, isOperationStep } from './undohistory.js';
import { useDeleteUndo, undoNoticeText, UNDO_COMPLETE } from './undonotice.js';

// One undo history for each person. It stays when the user opens a different
// page and comes back (ADR 0227 item 7).
const personHistories = new Map();
function personHistory(id) {
  const key = String(id);
  if (!personHistories.has(key)) personHistories.set(key, makeHistory());
  return personHistories.get(key);
}
import { PickerLayout, FindOneSheet, PickFold, RowList, SearchResults, TakenTag, useFieldList } from './pickers.js';
import { LoadErrorNotice, canSavePeople, api, repairOnBlur, assetMode, askConfirm, Bar, SortMenu, LetterBar, useLeaveGuard, ChoiceSelect, CopyButton, Icon, RoleMenu, ErrorNotice, FeedCheckRow, FeedFileFold, splitError, Field, SearchField, useAction, useHold, useImage, PageTabs, SubmitButton } from './app.js';
import { AddressRow } from './addressrow.js';
import { CONFIRMS } from './confirms.js';
import { pageSequence, personTabs } from './pages.js';
import { isTabChange } from './shell.js';
import { freeFeedFile, makeHostSelection } from './addfeeds.js';
import { HostPicker, hostPickerGroups } from './hostpicker.js';
import { shortKey } from './nostrkey.js';
import { groupName, roleName } from './roles.js';
import { onListKey } from './listkeys.js';
import {
  recipientKey, recipientRow, addWalletSections, walletBodyOf, personSectionTitle, personSectionLine, breakParts, addressLines, lnaddressOf, suggestionField, OTHER_ADDRESS, walletActions, WALLET_TYPES, addressProblem, addressField, takeOtherType, ADDRESS_HINTS, refreshLookups,
  customKeyHint, removeWalletHint, walletSheet, walletSheetStart, walletTypeChange, walletDetailsLine, walletSheetBody,
  walletSheetReady, recipientLabel,
} from './recipients.js';
import {
  personFeedSection, personFeedSheet, personFeedRowText, previewPersonFeedReleases, personFeedBody, personFeedReview, unreadReleasesHint, personMarker, knownPersonFeeds,
  peopleFeedHint, personFeedConfirmHint,
  peopleSections, peopleEmpty, peopleServerNote, suggestionRow, personRow, linkItView, memberLinkPatch, displayName, makePersonBody, initials,
  filterPeople, filterPayees, payeesWithNoPerson, peopleOrder, openChanges, whereEntries, changeRow, memberChoices,
  toggledItem, dismissBody, addPersonWithWalletBody, moreAddLabel, creditRemoveButton,
  closedNodeWarning, checkedIds, toggledRow, reviewLabel, addResultLine, keyValue, keyFromValue, walletGroups, addressOptions, isDefaultAddress, defaultHint,
  defaultFirst, walletValues, walletSelected, walletEdit, walletEditNote, creditNameEdit, supportLinkEdit, creditNameRows, keyRows, creditFoldSummary, creditFoldHint,
  usedText, keyEvidenceText, findPageButton, feedRows, levelRows, feedsHeading, SHEET_TITLES, addIntro, useHint, renameHint,
  removeHint, sheetStart, sheetBody, sheetReady, supportChoices, busyReview, LINK_FORMS, linkFields, linkStart, linkBody,
  changeSetView, linkReady, profileLine, resolveBody, profileMap, withProfiles, keyRow, profileAddressNote,
  personChoices, hasItem, addToTitle, addToHint, addToRows, addItemsBody, moreHint, profileRows, linkSection,
  newMemberHint, newPersonHint, checkSheetTitle, checkSheetStart, checkSheetChoices, checkSheetHint, checkSheetPerson,
  checkSheetLabel, checkSheetReady, websiteRows, NEW_PERSON, SELECT_PERSON, walletToPersonHint, walletToPersonStart, walletToPersonReady,
  walletToPersonLabel, correctCount, correctButtonLabel, correctTitle, correctFeedIds, correctStart, correctKeyStart, correctOptions, shownCorrection,
  correctKeyChoices, correctBody, cachedCorrectionRows, correctEmptyText,
  moreRows, noOtherText, mergeTitle, mergeHint, mergeLinks, mergeResult, mergeBody, afterMissing,
  detailList, linkHint, linkChoices, linkRows, pickLink, pageSuggestions, addAllPageSuggestions, hasPageSuggestions, hasLinkedPages, linkedPageChanges, linkedPageSelection, linkedPageChangeLines, linkedPageBody, creditPosition, afterCredits, savedValues, rebasedValues, pendingKeys, pendingTabCount, pendingStatus, isPending, saveBody, nicknameBody, afterNicknameSave, leaveText, checkGroups, checkFeedLines, checkKeys, checkIntro, changeRows, changeNote,
  addPersonValue, removePersonValue, editPersonValue, personValueLine, addressMenu,
  checkTitle, checkSummary, differenceBlocks, openLabel, useValuesLabel,
  recipientChoices, creditChoices, fundingChoices, alreadyValue, findHint, findEmpty, fillNote, lookupKind, hasLine, fillRows, splitFillRows, linkRow, linkFillButton, valuesWait, alreadyLinked, fillPatch, fillSource, musicindexFeedUrl, restorePersonControl,
  creditOffers, creditAddTitle, creditRemoveTitle, creditAddNote, creditPublicNote, creditRemoveNote, creditOperation, REMOVE_CREDIT_OPERATION,
  addressErrorView, lookupAddress, personLookupQuery, addPersonView, addPersonSelection, addPersonPlan, personPageLinkModel, personPageNeedsConfirmation, nostrStartQuery,
} from './people.js';
import { addressPanelView, repairAddresses, peoplePanelView, proposalsPanelView } from './feedcheck.js';
import { reviewChecksCurrent, reviewChecksReady } from './review.js';
import { eachLimited } from './outsidecheck.js';
import { changedFieldButton, changeCountLabel, changeCountName } from './changemark.js';
import { t, tNodes } from './text.js';
import { errorLine } from './errors.js';

function PersonUndo({ label, target, onUndo }) {
  const button = changedFieldButton(label, target);
  return html`<button class="button quiet icon-button changed-label" type="button" aria-label=${button.name}
    aria-description=${button.description} title=${button.tooltip} onClick=${() => {
      onUndo();
      document.getElementById(button.target)?.focus();
    }}><${Icon} name="return" /></button>`;
}

// The note of "Edit a Wallet" names the other addresses of the wallet. A node
// address has no break point, so only each address can break inside a word
// (musicindex ADR 0065 R-FIT-3 item 3, ADR 0077 R-SHEET-1).
const noteWithAddresses = (text, addresses) => {
  const found = addresses.filter(Boolean);
  if (found.length === 0) return text;
  const pattern = new RegExp(`(${found.map((a) => a.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('|')})`);
  return text.split(pattern).map((part, i) => (i % 2 === 1 ? html`<span data-fit-allow-break>${part}</span>` : part));
};

// The panel explains the selected payment address type (ADR 0217 item 8).
export function TypePanel({ type }) {
  const ln = type === 'lnaddress';
  return html`<aside class="type-panel">
    <${Icon} name=${ln ? 'at-sign' : 'zap'} />
    <p>${ln ? t('peoplepages-looks-like-an-email-address') : t('peoplepages-a-code-of-66-letters')}</p>
    <code>${ln ? 'name@getalby.com' : '031ce2f1…1d9dc0d5'}</code>
    <span>${ln ? t('peoplepages-in-your-wallet-app-under') : t('peoplepages-in-the-settings-of-your')}</span>
  </aside>`;
}

// The button that changes the type to the type that the address matches
// (ADR 0217 item 11). It goes in the address field, below the reason.
export function UseTypeButton({ problem, onUse }) {
  if (!problem || !problem.otherType) return null;
  const label = WALLET_TYPES.find(([value]) => value === problem.otherType)[1];
  return html`<button class="button action use-type" type="button" onClick=${() => onUse(problem.otherType)}>${t('peoplepages-use', { type: label })}</button>`;
}

// The merges of this page load: the ID of each merged person, to the ID of
// the person that kept its items.
const merged = new Map();

// The round picture of a person. A person with no picture, or a picture that
// Studio cannot read, shows the initials of the name.
export function PersonArt({ person, large = false, small = false }) {
  const { src } = useImage(person.img);
  return html`<span class=${large ? 'person-art large' : small ? 'person-art small' : 'person-art'} aria-hidden="true">${src ? html`<img src=${src} alt="" />` : initials(displayName(person))}</span>`;
}

// The profiles of Nostr keys, from `POST /nostr/resolve`. The value is null
// while the request runs and when it fails, so that a row shows the short key
// only (task 067d item 3).
export function useProfiles(npubs) {
  const [profiles, setProfiles] = useState(null);
  const list = [...new Set(npubs.filter(Boolean))];
  const signature = list.join(',');
  useEffect(() => {
    if (list.length === 0) { setProfiles(null); return undefined; }
    let live = true;
    api('/nostr/resolve', { method: 'POST', body: resolveBody(list) })
      .then((r) => { if (live) setProfiles(profileMap(r.profiles)); }, () => { if (live) setProfiles(null); });
    return () => { live = false; };
  }, [signature]);
  return profiles;
}

// The text of a key row: the profile name or the short key, the other lines
// and the warning.
function KeyText({ row }) {
  return html`<span class="text"><span class=${row.mono ? 'label mono key-text' : 'label'}>${row.title}</span>
    ${row.lines.map((line, i) => html`<span class=${line === row.short ? 'summary key-text' : 'summary'} key=${i}>${line}</span>`)}
    ${row.warning && html`<span class="summary field-error">${row.warning}</span>`}</span>`;
}

// A row of the fold "Credited as": each value has an icon and a label (ADR 0140).
function CreditRow({ row, removeLabel, removeClass = 'button', onRemove, onEdit }) {
  return html`<div class="link-row static key-line more-row credit-row">
    <${PersonArt} person=${{ img: row.picture, name: row.name ?? row.title }} />
    <div class="text"><span class="label">${row.title}</span>
      <dl class="attributes">${row.attributes.map((a) => html`<div key=${a.id} class="attribute">
        <dt><${Icon} name=${a.icon} />${a.label}</dt>
        <dd><span class=${a.mono ? 'mono key-text' : ''}>${a.value}</span>
          ${a.sub.map((line) => html`<span class=${line.startsWith('npub') ? 'attribute-sub mono key-text' : 'attribute-sub'} key=${line}>${line}</span>`)}
          ${a.id === 'nostr' && html`<${CopyButton} text=${row.npub} label=${t('peoplepages-the-nostr-key')} />`}</dd></div>`)}</dl>
      ${row.warning && html`<span class="summary field-error">${row.warning}</span>`}</div>
    <div class="actions more-actions">
      <button class=${removeClass} type="button" aria-label=${t('peoplepages-label-of', { label: removeLabel, title: row.title })} onClick=${onRemove}>${removeLabel}</button>
      ${onEdit && html`<button class="button action" type="button" aria-label=${t('peoplepages-edit-item', { item: row.title })} onClick=${onEdit}>${t('peoplepages-edit')}</button>`}</div></div>`;
}

// A Nostr key with its profile, a copy button and an optional action.
function KeyRowView({ npub, profiles, name, action, note }) {
  const row = keyRow(npub, profiles, name);
  return html`<div class="link-row static key-line"><${PersonArt} person=${{ img: row.picture, name: row.title }} />
    <${KeyText} row=${{ ...row, lines: note ? [...row.lines, note] : row.lines }} />
    <${CopyButton} text=${npub} label=${t('peoplepages-the-nostr-key')} />${action}</div>`;
}

// One row of a list: a button with the lines of its model. A line is text, or
// `{ text, error }`. An error line shows in the error color, with the warning
// icon.
function ListRow({ id, title, lines, count, warning, lead, onClick, disabled = false, chevron = true, selected = false, roving = false }) {
  const line = (l, i) => (typeof l === 'string'
    ? html`<span class="summary" key=${i}>${l}</span>`
    : html`<span class=${l.error ? 'summary check-error' : 'summary'} key=${i}>${l.error && html`<${Icon} name="alert" />`}${l.text}</span>`);
  return html`<button id=${id} class="link-row" type="button" disabled=${disabled && !roving}
    aria-disabled=${roving && disabled ? 'true' : undefined} aria-current=${selected ? 'true' : undefined}
    onClick=${disabled ? undefined : onClick}>${lead}
    <span class="text"><span class="label">${title}</span>${lines.map(line)}${warning && html`<span class="summary field-warning" role="status"><${Icon} name="alert" /><span>${warning}</span></span>`}</span>
    ${count && html`<span class="count">${count}</span>`}${chevron && html`<span class="go">›</span>`}</button>`;
}

// Download the file of `GET /people/export`. The route needs the access
// token, so the page reads the file and gives it to the browser.
async function downloadPeople() {
  const blob = await api('/people/export', { raw: true });
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = 'studio-people.json';
  document.body.appendChild(link);
  link.click();
  link.remove();
  URL.revokeObjectURL(url);
}

// The People page (ADR 0203 item 37). `sort` and `reversed` give the order of
// the People list (ADR 0153).
export function PeoplePage({ feeds, go, sort, reversed, onOrder }) {
  const [data, setData] = useState(null);
  const [exportNotice, setExportNotice] = useState(null);
  const exportPeople = async () => {
    setExportNotice(null);
    if (canSavePeople()) {
      setExportNotice(await api('/people/export/save', { method: 'POST' }));
    } else {
      await downloadPeople();
    }
  };
  const loadId = useRef(0);
  const [query, setQuery] = useState('');
  const [making, setMaking] = useState(null);
  const [adding, setAdding] = useState(false);
  const [linkedReview, setLinkedReview] = useState(null);
  const { busy, error, run } = useAction();
  const load = () => run(async () => {
    const id = ++loadId.current;
    const [people, suggestions, sets, hidden] = await Promise.all([
      api('/people'), api('/people/suggestions'), api('/change-sets'), api('/people/suggestions/hidden'),
    ]);
    if (id !== loadId.current) return;
    const base = { people, suggestions, changes: openChanges(sets), recipients: null, hidden };
    setData(base);
    // The recipients and the lookups come after the list, and the actions of
    // the page do not wait for them (ADR 0201 items 2 and 6).
    loadRecipients(id, base);
  });
  const loadRecipients = async (id, base) => {
    try {
      const recipients = await api('/recipients');
      if (id !== loadId.current) return;
      setData({ ...base, recipients });
      if (await refreshLookups(api) && id === loadId.current) {
        const updated = await api('/recipients');
        if (id === loadId.current) setData({ ...base, recipients: updated });
      }
    } catch {
      // The list stays with no payees. The next load reads the recipients again.
    }
  };
  useEffect(() => {
    load();
    window.addEventListener(UNDO_COMPLETE, load);
    return () => window.removeEventListener(UNDO_COMPLETE, load);
  }, []);

  const titles = new Map((feeds || []).map((f) => [f.id, f.title || t('peoplepages-untitled-feed')]));
  const order = peopleOrder(data ? filterPeople(data.people, query) : [], { sort, reversed });
  const people = order.people;
  const payees = data ? filterPayees(payeesWithNoPerson(data.recipients), query) : [];
  const sections = data ? peopleSections({ people, suggestions: data.suggestions, changes: data.changes, payees, hidden: data.hidden, server: assetMode().server }) : [];
  const sectionViews = {
    note: () => html`<p class="hint">${peopleServerNote()}</p>`,
    search: () => html`<${SearchField} label=${t('peoplepages-search-people-addresses-and-keys')} value=${query} onInput=${(e) => setQuery(e.target.value)} />`,
    actions: () => html`<div class="actions">
      <button class="button action" type="button" onClick=${() => setAdding(true)}>${t('peoplepages-add-a-person')}</button>
      ${hasLinkedPages(data.people) && html`<button class="button" type="button" disabled=${busy} onClick=${() => run(async () => {
        const result = await api('/people/linked-page-changes');
        setLinkedReview(linkedPageChanges(result.people || []));
      })}>${t('peoplepages-update-from-linked-pages')}</button>`}
      <button class="button" type="button" disabled=${busy} onClick=${() => run(exportPeople)}>${t('peoplepages-export-people')}</button>
      ${people.length > 0 && html`<div class="releases-tools people-order">
        <${SortMenu} sorts=${order.sorts} sort=${order.sort} reversed=${order.reversed} onSort=${(id, reversed) => onOrder({ sort: id, reversed })} />
      </div>`}</div>`,
    changes: () => html`<section class="page-section"><h2>${t('peoplepages-changes-to-write')}</h2><${RowList}>${data.changes.map((set) => {
      const row = changeRow(set, data.people, payeesWithNoPerson(data.recipients || []));
      return html`<${ListRow} key=${set.id} title=${row.title} lines=${[row.text]} roving=${true} onClick=${() => go(changeSetView(set))} />`;
    })}<//></section>`,
    // Each list folds (ADR 0146 item 10). A search opens the lists that it filters.
    suggestions: () => html`<${PickFold} id="people-suggestions" title=${t('peoplepages-suggestions-from-your-feeds')}
      note=${t('peoplepages-each-name-is-a-credit')}
      rows=${data.suggestions.map((suggestion) => {
        const row = suggestionRow(suggestion);
        return html`<${ListRow} key=${suggestion.identity} title=${row.title} lines=${row.lines} count=${t('peoplepages-check')} roving=${true}
          lead=${html`<${PersonArt} person=${{ name: suggestion.name, img: (suggestion.credits.find((c) => c.img) || {}).img || '' }} />`}
          onClick=${() => setMaking(suggestion)} />`;
      })} />`,
    people: () => (people.length > 0
      ? html`<${PickFold} id="people-people" title=${t('peoplepages-people')} startOpen=${true} forceOpen=${query.trim() !== ''}
        lead=${order.letters && html`<${LetterBar} letters=${order.letters} idOf=${(id) => `person-${id}`} />`} rows=${people.map((person) => {
        const row = personRow(person);
        return html`<div class="link-row static people-marker-row" key=${person.id} id=${`person-${person.id}`}>
          <${ListRow} title=${row.title} lines=${row.lines.slice(0, -1)} count=${row.count} roving=${true}
            lead=${html`<${PersonArt} person=${person} />`} onClick=${() => go({ name: 'person', id: person.id })} />
          <div class="people-row-details">
            <div class="people-page-markers">${row.markers.map((marker, i) => {
              const { dot, className } = personMarker(marker);
              return marker.kind === 'link_it'
                ? html`<button class="button action" type="button" key=${i} onClick=${() => go(linkItView(person.id, marker.feed_id))}>${marker.text}</button>`
                : html`<span class=${className} key=${i}>${dot && html`<span class=${`dot ${dot}`} aria-hidden="true"></span>`}${marker.text}</span>`;
            })}</div>
            <span class="summary">${row.lines[row.lines.length - 1]}</span>
          </div></div>`;
      })} /><p class="hint">${peopleFeedHint()}</p>`
      : html`<section class="page-section"><h2>${t('peoplepages-people')}</h2>
        ${data.people.length === 0 && html`<p class="empty">${peopleEmpty()}</p>`}
        ${data.people.length > 0 && html`<p class="empty">${t('peoplepages-no-person-matches-the-search')}</p>`}
        <p class="hint">${peopleFeedHint()}</p></section>`),
    // "Show Again" removes the dismissal, and the suggestion comes back (ADR 0203 item 21).
    hidden: () => html`<${PickFold} id="people-hidden" title=${t('peoplepages-hidden-suggestions')} startOpen=${false}
      selector=":scope > .link-row.static > button.button" rows=${data.hidden.map((suggestion) => {
      const row = suggestionRow(suggestion);
      return html`<div class="link-row static" key=${suggestion.identity}>
        <span class="text"><span class="label">${row.title}</span>${row.lines.map((l, i) => html`<span class="summary" key=${i}>${l}</span>`)}</span>
        <button class="button" type="button" aria-disabled=${busy ? 'true' : undefined} onClick=${busy ? undefined : () => run(async () => {
          await api('/people/suggestions/show', { method: 'POST', body: { identity: suggestion.identity } });
          await load();
        })}>${t('peoplepages-show-again')}</button></div>`;
    })} />`,
    payees: () => html`<${PickFold} id="people-payees" title=${t('peoplepages-payees-with-no-person')} note=${t('peoplepages-wallets-in-your-payments-that')} forceOpen=${query.trim() !== ''} rows=${payees.map((recipient) => {
      const row = recipientRow(recipient);
      return html`<${ListRow} key=${JSON.stringify(recipientKey(recipient))} title=${row.title} lines=${row.lines} count=${row.count} warning=${row.warning} roving=${true}
        onClick=${() => go({ name: 'wallet', recipient })} />`;
    })} />`,
  };
  return html`<div><${Bar}><span class="bar-title">${t('peoplepages-people')}</span><${DeleteUndoBar} /><//><section class="section">
    <${DeleteUndoLine} />
    <${SaveNotice} saved=${exportNotice} />
    <${ErrorNotice} error=${error} />
    ${data === null && !error && html`<p class="empty" role="status">${t('peoplepages-loading-the-people')}</p>`}
    ${sections.map((id) => html`<${Fragment} key=${id}>${sectionViews[id]()}<//>`)}
  </section>
  <${CheckSuggestionSheet} suggestion=${making} people=${data ? data.people : []} feeds=${feeds} titles=${titles} go=${go}
    onClose=${() => setMaking(null)} onDismissed=${() => { setMaking(null); load(); }} />
  <${AddPersonSheet} open=${adding} people=${data ? data.people : []} feeds=${feeds} go=${go} onClose=${() => setAdding(false)} />
  <${LinkedPageReview} people=${linkedReview} onClose=${() => setLinkedReview(null)} onDone=${load} /></div>`;
}

// The review sheet of "Update from Linked Pages" (ADR 0170 items 5 and 6).
function LinkedPageReview({ people, onClose, onDone }) {
  const ref = useSheet(people !== null);
  const [held, hold] = useHold(ref);
  const [selected, setSelected] = useState([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState(null);
  useEffect(() => { setSelected(linkedPageSelection(people || [])); }, [people]);
  // The core saves the selected values (ADR 0194 item 4).
  const save = async () => {
    const body = linkedPageBody(people, selected);
    if (body.people.length === 0) return;
    setBusy(true); setError(null);
    try {
      await hold(async () => {
        await api('/people/linked-page-changes', { method: 'POST', body });
        await onDone();
        ref.current.close();
      });
    } catch (e) { setError(e); }
    finally { setBusy(false); }
  };
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="linked-review-title" onClose=${onClose}>
    ${people && html`<header><h2 id="linked-review-title">${t('peoplepages-update-from-linked-pages')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('peoplepages-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button></header>
      <div class="body">${people.length === 0 && html`<p class="note">${t('peoplepages-the-linked-pages-have-no')}</p>`}
        ${people.length > 0 && html`<div class="group rows">${people.map((row) => html`<div class="review-row" key=${row.person_id}>
        <div class="link-row static"><span class="text"><span class="label">${row.name}</span></span></div>
        ${linkedPageChangeLines(row).map((line) => { const key = `${row.person_id}:${line.kind}:${line.value}`; return html`<label class="link-row use-row review-value" key=${key}>
          <input type="checkbox" checked=${selected.includes(key)} onChange=${() => setSelected((ids) => ids.includes(key)
            ? ids.filter((id) => id !== key) : [...ids, key])} />
          ${line.kind === 'picture' && html`<${PersonArt} person=${{ img: line.value, name: row.name }} small />`}
          <span class="text"><span class="label">${line.label}</span><span class="summary mono address-text" data-fit-allow-break>${line.value}</span>${line.source && html`<span class="summary">${line.source}</span>`}</span></label>`; })}</div>`)}</div>`}
        <${ErrorNotice} error=${error} /></div><footer><button class="button" type="button" disabled=${held || busy} onClick=${() => ref.current.close()}>${t('peoplepages-cancel')}</button>
        <button class="button primary" type="button" disabled=${busy || selected.length === 0} onClick=${save}>${t('peoplepages-update')}</button></footer>`}
  </dialog>`;
}

const Fragment = ({ children }) => children;

// The sheet "Check: {name}" (ADR 0203 items 38 to 40). The menu "Person" picks
// a new person or a person that exists. The sheet changes no feed. The core
// makes the person or adds the items, and a 409 gives its message here.
function CheckSuggestionSheet({ suggestion, people, feeds, titles, go, onClose, onDismissed }) {
  const ref = useSheet(suggestion !== null);
  const [held, hold] = useHold(ref);
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="check-suggestion-title" onClose=${onClose}>
    ${suggestion && html`<${CheckSuggestionForm} key=${suggestion.identity} suggestion=${suggestion} people=${people} feeds=${feeds} titles=${titles}
      go=${go} held=${held} hold=${hold} onCancel=${() => ref.current.close()} onDismissed=${onDismissed} />`}
  </dialog>`;
}

function CheckSuggestionForm({ suggestion, people, feeds, titles, go, held, hold, onCancel, onDismissed }) {
  const [state, setState] = useState(() => checkSheetStart(suggestion, null, people));
  const profiles = useProfiles(state.keys.map((r) => r.item));
  useEffect(() => { if (profiles) setState((current) => withProfiles(current, profiles)); }, [profiles]);
  const { busy, error, run } = useAction();
  const person = checkSheetPerson(state, people);
  const updateState = (next) => {
    const selectedPerson = checkSheetPerson(next, people);
    const selected = next.credits.filter((row) => row.checked && !hasItem(selectedPerson, 'credits', row.item)).map((row) => row.item);
    setState({ ...next, websites: websiteRows(next.credits.map((row) => row.item), selected, selectedPerson, next.websites) });
  };
  useEffect(() => { updateState(state); }, [state.personId]);
  const groups = addToRows(state, person, titles, profiles, feeds);
  const submit = () => run(() => hold(async () => {
    if (person) {
      await api(`/people/${person.id}/items`, { method: 'POST', body: addItemsBody(state, person) });
      go({ name: 'person', id: person.id });
    } else {
      const made = await api('/people/suggestions/make', { method: 'POST', body: makePersonBody(state) });
      go({ name: 'person', id: made.id });
    }
  }));
  const dismiss = () => run(() => hold(async () => {
    await api('/people/suggestions/dismiss', { method: 'POST', body: dismissBody(suggestion) });
    onDismissed();
  }));
  const rowView = (row) => {
    // A row that the person has already keeps its content and has a tag (ADR 0146 item 3).
    const lines = row.already ? row.lines.slice(0, -1) : row.lines;
    const text = html`<span class="text"><span class="pick-name"><span class=${row.mono ? 'label mono key-text' : 'label'}>${row.title}</span>
        ${row.already && html`<${TakenTag} text=${row.lines.at(-1)} />`}</span>
      ${lines.map((line, i) => html`<span class=${line === row.short ? 'summary key-text' : 'summary'} key=${i}>${line}</span>`)}
      ${row.warning && html`<span class="summary field-error">${row.warning}</span>`}</span>`;
    const lead = row.group === 'keys' ? html`<${PersonArt} person=${{ img: row.picture, name: row.title }} />` : null;
    const copy = row.group === 'keys' ? html`<${CopyButton} text=${state.keys[row.index].item} label=${t('peoplepages-the-nostr-key')} />` : null;
    const key = `${row.group}${row.index}`;
    if (row.already) return html`<div class=${copy ? 'key-row' : ''} key=${key}><div class="link-row static pick-taken">${lead}${text}</div>${copy}</div>`;
    return html`<div class=${copy ? 'key-row' : ''} key=${key}><label class="link-row use-row">
      <input type="checkbox" checked=${row.checked} onChange=${() => updateState(toggledItem(state, row.group, row.index))} />${lead}${text}</label>${copy}</div>`;
  };
  return html`<header>
      <h2 id="check-suggestion-title">${checkSheetTitle(suggestion.name)}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('peoplepages-close')} disabled=${held} onClick=${onCancel}>✕</button>
    </header>
    <div class="body">
      <div class="group rows">
        ${state.showPerson && html`<${ChoiceSelect} id="check-person" label=${t('peoplepages-person')} value=${state.personId} placeholder=${t('peoplepages-select-a-person')} options=${checkSheetChoices(people)}
          hint=${checkSheetHint(suggestion, state.personId)} onChange=${(personId) => updateState({ ...state, personId })} />`}
        ${state.personId === NEW_PERSON && html`<${Field} id="check-name" label=${t('peoplepages-name')} required value=${state.name}
          onInput=${(e) => setState({ ...state, name: e.target.value })} />
          <${ChoiceSelect} id="check-member" label=${t('peoplepages-link-to-an-artist-or')} value=${state.memberOf} placeholder=${t('peoplepages-none')}
            hint=${newMemberHint()} options=${linkChoices(feeds)} onChange=${(memberOf) => setState({ ...state, memberOf })} />`}
      </div>
      ${state.personId !== SELECT_PERSON && groups.map((g) => html`<section class="page-section" key=${g.group}><h2>${g.title}</h2>
        <div class="group rows">${g.rows.map((row) => row.group === 'websites' ? html`<label class="link-row use-row" key=${row.website}>
          <input type="checkbox" checked=${row.checked} onChange=${() => setState({ ...state, websites: state.websites.map((website) => website.website === row.website ? { ...website, checked: !website.checked } : website) })} />
          <span class="text"><span class="pick-name"><span class="label">${row.website}</span></span><span class="summary">${row.line}</span></span></label>` : rowView(row))}</div></section>`)}
      ${state.personId !== SELECT_PERSON && html`<p class="hint">${person ? addToHint() : newPersonHint()}</p>`}
      <${ErrorNotice} error=${error} />
    </div>
    <footer>
      <button class="button" type="button" disabled=${busy} onClick=${dismiss}>${t('peoplepages-hide-this-suggestion')}</button>
      <button class="button primary" type="button" disabled=${busy || !checkSheetReady(state, person)} onClick=${submit}>${busy ? (person ? t('peoplepages-adding-the-items') : t('peoplepages-making-the-person')) : checkSheetLabel(state, person)}</button>
    </footer>`;
}

// The sheet "Add a Person" uses the layout of the other pickers (ADR 0192).
function AddPersonSheet({ open, people, feeds, go, onClose }) {
  const ref = useSheet(open);
  const [held, hold] = useHold(ref);
  const [fields, setFields] = useState({ name: '', img: '', href: '' });
  const [pendingLink, setPendingLink] = useState(null);
  const [finding, setFinding] = useState(false);
  useEffect(() => {
    if (open) { setFields({ name: '', img: '', href: '' }); setPendingLink(null); }
  }, [open]);
  const view = addPersonView(people, fields.name);
  const own = linkChoices(feeds).map(([id, label]) => {
    const feed = (feeds || []).find((row) => String(row.id) === id);
    return html`<button class="link-row" type="button" key=${id} onClick=${() => setPendingLink({ feed_id: id, feed_guid: feed && feed.podcast_guid, title: feed && feed.title || label })}>
      <span class="text"><span class="label">${label}</span></span><span class="go" aria-hidden="true">›</span></button>`;
  });
  const already = view.already.map(({ person, name }) => html`<div class="link-row static" key=${person.id}>
    <${PersonArt} person=${person} /><span class="text"><span class="label">${name}</span></span>
    <button class="button action" type="button" aria-label=${t('peoplepages-open-item', { name })} onClick=${() => { ref.current.close(); go({ name: 'person', id: person.id }); }}>${t('peoplepages-open')}</button>
  </div>`);
  const findChoices = (values, release, row) => {
    const selected = addPersonSelection(values, release, row);
    return selected ? [{ id: 'feed', title: selected.name, line: t('peoplepages-this-artist-or-label-feed'), values: selected }] : [];
  };
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="add-person-title" onClose=${onClose}>
    ${open && html`<${AddPersonForm} fields=${fields} setFields=${setFields} view=${view} pendingLink=${pendingLink}
      setPendingLink=${setPendingLink} own=${own} already=${already} feeds=${feeds} finding=${finding}
      setFinding=${setFinding} findChoices=${findChoices} go=${go} held=${held} hold=${hold} onCancel=${() => ref.current.close()} />`}
  </dialog>`;
}

function AddPersonForm({ fields, setFields, view, pendingLink, setPendingLink, own, already, feeds, finding, setFinding, findChoices, go, held, hold, onCancel }) {
  const { busy, error, run } = useAction();
  const add = (event) => {
    event.preventDefault();
    const plan = addPersonPlan(fields, pendingLink, feeds);
    if (plan.body.name === '') return;
    run(() => hold(async () => {
      const added = await api(plan.path, { method: plan.method, body: plan.body });
      go({ name: 'person', id: added.id });
    }));
  };
  const update = (key, value) => setFields((current) => ({ ...current, [key]: value }));
  const fieldRows = html`<div class="group rows">
    <${Field} id="add-person-name" label=${t('peoplepages-name')} required value=${fields.name} onInput=${(event) => update('name', event.target.value)} />
    <${Field} id="add-person-picture" label=${t('peoplepages-picture-address')} value=${fields.img} onInput=${(event) => update('img', event.target.value)} />
    <${Field} id="add-person-information" label=${t('peoplepages-website')} value=${fields.href} onInput=${(event) => update('href', event.target.value)} />
  </div>
  ${pendingLink && html`<div class="group rows"><div class="link-row static"><span class="text"><span class="label">${pendingLink.title}</span>
    <span class="summary">${t('peoplepages-page-to-link')}</span></span>
    <button class="button action" type="button" aria-label=${t('peoplepages-remove-the-link-to', { title: pendingLink.title })} onClick=${() => setPendingLink(null)}>${t('peoplepages-remove')}</button></div></div>`}`;
  return html`<header><h2 id="add-person-title">${t('peoplepages-add-a-person')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('peoplepages-close')} disabled=${held} onClick=${onCancel}>✕</button></header>
    <${PickerLayout} id="add-person-form" onSubmit=${add} fields=${fieldRows} notice=${html`<${ErrorNotice} error=${error} />`}
      musicindex=${{ title: t('peoplepages-fill-from-a-feed'), summary: t('peoplepages-find-an-artist-or-label-page'), onOpen: () => setFinding(true) }}
      lists=${[{ title: t('peoplepages-your-artist-and-label-pages'), rows: own }, { title: t('peoplepages-already-in-people'), rows: already }]} />
    <footer><button class="button" type="button" disabled=${held} onClick=${onCancel}>${t('peoplepages-cancel')}</button>
      <${SubmitButton} busy=${busy} off=${view.disabled} form="add-person-form">${busy ? t('peoplepages-adding') : t('peoplepages-add-the-person')}<//></footer>
    <${FindOneSheet} open=${finding} title=${t('peoplepages-fill-this-person-from-a')} start=${fields.name} choices=${findChoices}
      empty=${t('peoplepages-a-release-has-no-values')} onPick=${(selection) => { setFields((current) => ({ ...current, name: selection.name, img: selection.img, href: selection.href })); setPendingLink(selection); }}
      onClose=${() => setFinding(false)} />`;
}

// ---- The page of a person (ADR 0203 items 44, 64, 49, 74, 75, 76, 77, 78 and 79) ----

// A row that adds something: a plus sign and a title.
const AddRow = ({ title, onClick }) => html`<button class="link-row add" type="button" onClick=${onClick}>
  <span class="num">+</span><span class="title">${title}</span></button>`;

// The fields and value groups of a person. Each change stays pending until
// Save. A page suggestion adds a value to its list (ADR 0196 items 6 to 13).
function PersonFields({ values, saved, update, detail, profiles, titles, feeds, sources = {}, pageRows = { img: [], href: [] }, addressError = null, area = 'profile' }) {
  const [valueEditor, setValueEditor] = useState(null);
  const [newValue, setNewValue] = useState('');
  const [valueError, setValueError] = useState(null);
  // A filled field shows the line of its source until Save or Discard (ADR 0117 item 14).
  const field = (id, label, key, hint = sources[key]) => html`<${Field} id=${id} label=${label} value=${values[key]} hint=${hint}
    class=${isPending(saved, values, key) ? 'pending' : undefined}
    onInput=${(e) => update({ [key]: e.target.value })}>
    ${isPending(saved, values, key) && html`<${PersonUndo} label=${label} target=${id} onUndo=${() => update(restorePersonControl(saved, values, key))} />`}
  <//>`;
  // The suggestions of the core for one field.
  const suggestions = (key) => {
    const listKey = key === 'img' ? 'pictures' : 'websites';
    const valueKind = key === 'img' ? 'picture' : 'website';
    const list = detailList(key, values[key], detail, profiles, titles, feeds, values[listKey]);
    if (list.state === 'none') return null;
    const rows = list.rows.map((row) => html`<div class="link-row static" key=${row.value}>
      ${key === 'img' && html`<${PersonArt} person=${{ img: row.value, name: '' }} />`}
      <span class="text"><span class="summary mono address-text" data-fit-allow-break>${row.value}</span><span class="summary">${row.line}</span></span>
      <button class="button action" type="button" aria-label=${t('peoplepages-add-item', { item: row.value })}
        onClick=${() => update(addPersonValue(values, valueKind, row.value, null, row.profile))}>${t('peoplepages-add')}</button></div>`);
    // A collapsed list has no heading: its summary line names the values
    // (ADR 0113 item 6).
    if (list.state === 'collapsed') {
      return html`<div class="group rows suggest-gap"><details class="disclosure">
        <summary class="link-row"><span class="summary">${list.collapsedLine}</span></summary>
        <div class="form">${rows}</div></details></div>`;
    }
    return html`<p class="hint suggest-heading">${list.heading}</p><div class="group rows">${rows}</div>`;
  };
  const valueGroup = (kind, title, key, field, empty, art) => {
    const list = values[key] || [];
    const savedList = new Set((saved[key] || []).map((item) => item.value));
    const sorted = [...list].sort((a, b) => Number(b.value === values[field]) - Number(a.value === values[field]));
    const addId = kind === 'picture' ? 'person-add-picture' : 'person-add-website';
    const addLabel = kind === 'picture' ? t('peoplepages-picture-address') : t('peoplepages-website-address');
    const commit = () => {
      update(addPersonValue(values, kind, newValue));
      setNewValue('');
      setValueEditor(null);
    };
    const change = () => {
      const result = editPersonValue(values, kind, valueEditor.address, newValue);
      if (result.error) { setValueError(result.error); return; }
      update(result.values);
      setNewValue('');
      setValueEditor(null);
      setValueError(null);
    };
    // ADR 0279 item 13: the address field repairs short text on blur.
    const refused = addressError && addressError.kind === kind ? addressError : null;
    // ADR 0280 item 13: the group heading shows the mark of a list change.
    // The count of a list: each added and each removed value. A change of
    // the default or of the sequence only counts as one (ADR 0301 item 6).
    const nowList = new Set(list.map((item) => item.value));
    const listChanges = list.filter((item) => !savedList.has(item.value)).length + [...savedList].filter((value) => !nowList.has(value)).length;
    const listCount = listChanges || (isPending(saved, values, key) || isPending(saved, values, field) ? 1 : 0);
    return html`<p class="hint suggest-heading">${title}${listCount > 0 && html`<span class="change-count" role="img" aria-label=${changeCountName(title, listCount)}>${changeCountLabel(title, listCount).slice(title.length)}</span>`}</p><div class="group rows">
      ${sorted.length === 0 ? html`<p class="empty">${empty}</p>` : sorted.map((item) => {
        const isDefault = item.value === values[field];
        const pending = !savedList.has(item.value) || (isDefault && isPending(saved, values, field));
        return html`<div class=${`link-row static address-row${pending ? ' pending' : ''}`} key=${item.value}>
          ${art && html`<${PersonArt} person=${{ img: item.value, name: '' }} />`}
          <span class="text"><span class="summary mono address-text" data-fit-allow-break>${item.value}</span><span class="summary" data-fit-allow-break=${item.source ? true : undefined}>${personValueLine(item.source, item.profile, profiles)}</span></span>
          <button class="button destructive" type="button" aria-label=${t('peoplepages-remove-item', { item: item.value })} onClick=${() => update(removePersonValue(values, kind, item.value))}>${t('peoplepages-remove')}</button>
          <button class="button action" type="button" aria-label=${t('peoplepages-edit-item', { item: item.value })} onClick=${() => { setNewValue(item.value); setValueEditor({ kind, address: item.value }); setValueError(null); }}>${t('peoplepages-edit')}</button>
          ${isDefault
            // The slot has the width of Make Default, so that each Remove is in one column.
            ? html`<span class="default-slot"><span class="default-tag"><${Icon} name="check" />${t('peoplepages-default')}</span><button class="button action" type="button" tabindex="-1" aria-hidden="true" disabled>${t('peoplepages-make-default')}</button></span>`
            : html`<button class="button action" type="button" aria-label=${t('peoplepages-make-default-item', { item: item.value })} onClick=${() => update({ [field]: item.value })}>${t('peoplepages-make-default')}</button>`}
        </div>`;
      })}
      ${valueEditor?.kind === kind ? html`<${Field} id=${addId} label=${addLabel} type="url" value=${newValue} error=${valueError} onInput=${(event) => { setNewValue(event.target.value); setValueError(null); }}
        onBlur=${(event) => repairOnBlur(event, setNewValue)}
        onKeyDown=${(event) => { if (event.key === 'Enter') { event.preventDefault(); if (newValue.trim()) valueEditor.address ? change() : commit(); } }} />
        <div class="actions"><button class="button" type="button" onClick=${() => { setValueEditor(null); setNewValue(''); setValueError(null); }}>${t('peoplepages-cancel')}</button>
          <button class="button action" type="button" disabled=${!newValue.trim()} onClick=${valueEditor.address ? change : commit}>${valueEditor.address ? t('peoplepages-change') : t('peoplepages-add')}</button></div>`
        : html`<${AddRow} title=${kind === 'picture' ? t('peoplepages-add-a-picture-address') : t('peoplepages-add-a-website')} onClick=${() => { setNewValue(''); setValueEditor({ kind, address: null }); setValueError(null); }} />`}
    </div>
    ${refused && html`<p class="field-error" role="alert">${refused.message}</p>`}
    `;
  };
  if (area === 'credits') return html`<div class="group rows">
    ${field('person-name', t('peoplepages-name'), 'name', sources.name || t('peoplepages-studio-puts-this-name-in'))}
    <${RoleMenu} id="person-role" label=${t('peoplepages-usual-role')} role=${values.usual_role} group=${values.usual_group} hint=${t('peoplepages-the-start-value-of-a')}
      creditRoles=${values.credit_roles}
      pending=${isPending(saved, values, 'usual_role')}
      changed=${isPending(saved, values, 'usual_role')}
      mark=${html`<${PersonUndo} label=${t('peoplepages-usual-role')} target="person-role" onUndo=${() => update(restorePersonControl(saved, values, 'usual_role'))} />`}
      onChange=${(role, group) => update({ usual_role: role, usual_group: group })} />
    </div>`;
  return html`${valueGroup('picture', t('peoplepages-pictures'), 'pictures', 'img', t('peoplepages-no-picture-yet'), true)}
    ${pageRows.img.length > 0 && html`<div class="group rows suggest-gap">${pageRows.img}</div>`}
    ${suggestions('img')}
    <div class="suggest-gap">${valueGroup('website', t('peoplepages-websites'), 'websites', 'href', t('peoplepages-no-website-yet'), false)}</div>
    ${pageRows.href.length > 0 && html`<div class="group rows suggest-gap">${pageRows.href}</div>`}
    ${suggestions('href')}`;
}

// The row of musicindex of each link form (ADR 0145 items 3 and 14).
const LINK_FINDS = {
  wallets: { choices: recipientChoices, get empty() { return t('peoplepages-this-feed-has-no-payment'); }, get summary() { return t('peoplepages-fill-the-form-from-a'); }, get title() { return t('peoplepages-fill-this-wallet-from-a'); } },
  'credit-names': { choices: creditChoices, get empty() { return t('peoplepages-music-index-has-no-values'); }, get summary() { return t('peoplepages-fill-the-form-from-a'); }, get title() { return t('peoplepages-fill-this-credit-name-from'); } },
  'support-links': { choices: fundingChoices, get empty() { return t('peoplepages-this-feed-has-no-website'); }, get summary() { return t('peoplepages-fill-the-address-from-the'); }, get title() { return t('peoplepages-fill-this-support-link-from'); } },
};

// The sheet that adds a link to a person (ADR 0203 item 44).
function LinkSheet({ kind, personId, edit = null, onClose, onAdded }) {
  const ref = useSheet(kind !== null);
  const [held, hold] = useHold(ref);
  return html`<dialog ref=${ref} class=${kind === 'wallets' ? 'sheet' : 'sheet small'} aria-labelledby="link-title" onClose=${onClose}>
    ${kind && html`<${LinkForm} key=${edit ? `edit-${edit.walletId ?? edit.linkId}-${edit.start.address ?? ''}` : kind} kind=${kind} personId=${personId} edit=${edit} held=${held} hold=${hold} onCancel=${() => ref.current.close()}
      onAdded=${() => { ref.current.close(); onAdded(); }} />`}
  </dialog>`;
}

function LinkForm({ kind, personId, edit = null, held, hold, onCancel, onAdded }) {
  const form = LINK_FORMS[kind];
  const find = LINK_FINDS[kind];
  const [values, setValues] = useState(() => (edit ? edit.start : linkStart(kind)));
  // An edit with `add` only gives the start values of a new link (ADR 0159 item 9).
  const editing = edit && !edit.add;
  // The payees with no person of the sheet "Add a Wallet" (ADR 0141). `null`
  // while the list loads.
  const [recipients, setRecipients] = useState(kind === 'wallets' ? null : []);
  const [recipientsError, setRecipientsError] = useState(null);
  const { busy, error, run } = useAction();
  const loadRecipients = () => api('/recipients').then((r) => { setRecipients(r); setRecipientsError(null); }, (e) => { setRecipients([]); setRecipientsError(e); });
  useEffect(() => { if (kind === 'wallets') loadRecipients(); }, []);
  // A functional update keeps the value of each field that changed last.
  const set = (id, value) => setValues((current) => ({ ...current, [id]: value }));
  // The sheet "Find a Nostr profile" of a form with a Nostr key (ADR 0123).
  const [keyOpen, setKeyOpen] = useState(false);
  const [finding, setFinding] = useState(false);
  const add = (e) => {
    e.preventDefault();
    if (!linkReady(kind, values)) return;
    run(() => hold(async () => {
      await api(editing ? `/people/${personId}/${kind}/${edit.walletId ?? edit.linkId}` : `/people/${personId}/${kind}`,
        { method: editing ? 'PUT' : 'POST', body: linkBody(kind, values) });
      onAdded();
    }));
  };
  const addressId = addressField(values.recipient_type);
  const addressIssue = kind === 'wallets' && String(values[addressId] || '').trim() !== '' && addressProblem(values.recipient_type, values[addressId]);
  const linkRows = linkFields(kind, values);
  const fields = html`<div class="group rows">${linkRows.map((f) => (f.select
    ? html`<${ChoiceSelect} key=${f.id} id=${`link-${f.id}`} label=${f.label} value=${values[f.id]} options=${f.select}
        onChange=${(v) => set(f.id, v)} />${kind === 'wallets' && html`<${TypePanel} type=${values.recipient_type} />`}`
    : html`<${Field} key=${f.id} id=${`link-${f.id}`} label=${f.label} hint=${f.hint} required=${!!f.required} mark=${linkRows.length > 1}
        error=${f.id === addressId && addressIssue ? addressIssue.reason : null}
        value=${values[f.id]} onInput=${(e) => set(f.id, e.target.value)}>${f.id === addressId && html`<${UseTypeButton} problem=${addressIssue}
        onUse=${(next) => setValues((current) => takeOtherType(current, 'recipient_type', next))} />`}</${Field}>`))}
    ${form.nostrKey && html`<${NostrKeyRow} label=${t('peoplepages-nostr-key')} name=${values.name} value=${values.npub}
      onOpen=${() => setKeyOpen(true)} />`}</div>
    ${editing && (edit.note || walletEditNote(edit.others)) && html`<p class="hint wallet-note" role="status">${noteWithAddresses(edit.note || walletEditNote(edit.others), edit.others || [])}</p>`}`;
  const payees = addWalletSections(recipients || []).filter((section) => section.id === 'payees')
    .flatMap((section) => section.rows).map((row) => html`<${ListRow} key=${JSON.stringify(row.body)} title=${row.title} lines=${row.lines} count=${row.count}
      chevron=${false} selected=${walletSelected(values, row.body)} onClick=${() => setValues((current) => ({ ...current, ...walletValues(row.body) }))} />`);
  return html`<header>
      <h2 id="link-title">${editing ? form.editTitle : form.title}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('peoplepages-close')} disabled=${held} onClick=${onCancel}>✕</button>
    </header>
    ${recipientsError && html`<${LoadErrorNotice} list="wallets" onRetry=${loadRecipients} />`}
    <${PickerLayout} id="link-form" onSubmit=${add} fields=${fields} notice=${html`<${ErrorNotice} error=${error} />`}
      musicindex=${{ title: t('peoplepages-fill-from-a-feed'), summary: find.summary, onOpen: () => setFinding(true) }}
      lists=${[{ title: t('peoplepages-payees-with-no-person'), rows: payees }]} />
    <${FindOneSheet} open=${finding} title=${find.title} start=${values.name} choices=${find.choices} credits=${kind === 'credit-names'} empty=${find.empty}
      onPick=${(found) => setValues((current) => ({ ...current, ...(kind === 'wallets' ? walletValues(found) : found) }))} onClose=${() => setFinding(false)} />
    ${form.nostrKey && html`<${NostrSheet} open=${keyOpen} value=${values.npub} offerPeople=${false} onSet=${(npub) => set('npub', npub)}
      onClose=${() => setKeyOpen(false)} />`}
    <footer><${SubmitButton} busy=${busy} off=${!linkReady(kind, values) || !!addressIssue} form="link-form">${editing ? (busy ? t('peoplepages-saving') : form.editButton) : (busy ? t('peoplepages-adding') : form.button)}<//></footer>`;
}

// The sheet of one operation of a person (ADR 0203 items 74 to 79). The
// sheet sends `POST /people/{id}/changes` and opens the review. The core
// makes each change and gives each outcome.
function OperationSheet({ kind, person, groups, rows, feeds, go, onClose }) {
  const ref = useSheet(kind !== null);
  const [held, hold] = useHold(ref);
  return html`<dialog ref=${ref} class=${`sheet${kind === 'add_to_releases' ? ' small' : ''}`} aria-labelledby="operation-title" onClose=${onClose}>
    <header>
      <h2 id="operation-title">${kind ? SHEET_TITLES[kind] : ''}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('peoplepages-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button>
    </header>
    ${kind && html`<${OperationForm} key=${kind} kind=${kind} person=${person} groups=${groups} rows=${rows} feeds=${feeds} go=${go} hold=${hold} />`}
  </dialog>`;
}

// The feeds of a sheet with a check box for each. The sheets of a person and
// of a wallet use it (ADR 0203 item 74).
// With `separate`, each line of a row shows on its own line.
function FeedChecks({ rows, setRows, empty, separate = false }) {
  if (!rows) return null;
  if (rows.length === 0) return html`<p class="empty">${empty}</p>`;
  return html`<section class="page-section"><h2>${feedsHeading(rows)}</h2><div class="group rows">${rows.map((row) =>
    html`<${FeedCheckRow} key=${row.id} title=${row.title} text=${separate ? undefined : row.lines.join(' · ')} lines=${separate ? row.lines : undefined} checked=${row.checked}
      onChange=${() => setRows(toggledRow(rows, row.id))} />`)}</div></section>`;
}

function OperationForm({ kind, person, groups, rows: startRows, feeds, go, hold }) {
  const adding = kind === 'add_to_releases';
  const [fields, setFields] = useState(() => sheetStart(kind, person, groups));
  const [chosen, setRows] = useState(adding ? null : startRows);
  // The lines come at each draw, because the name of a role can come later.
  const lines = new Map((startRows || []).map((row) => [row.id, row.lines]));
  const rows = adding || !chosen ? chosen : chosen.map((row) => ({ ...row, lines: lines.get(row.id) ?? row.lines }));
  const [line, setLine] = useState('');
  const [previewError, setPreviewError] = useState(null);
  const { busy, error, run } = useAction();
  const set = (patch) => setFields({ ...fields, ...patch });
  const ids = rows ? checkedIds(rows) : [];
  const ready = sheetReady(kind, fields, ids);
  const owners = memberChoices(feeds);
  // The core lists the releases of the artist or label. Each starts selected.
  const chooseOwner = (owner) => {
    set({ owner });
    setRows(null);
    if (owner === '') return;
    run(async () => {
      const level = await api(`/feeds/${owner}/level`);
      setRows(levelRows(level.feed_ids, feeds));
    });
  };
  // After each change of a field, the core gives the outcome of each release.
  useEffect(() => {
    if (!adding || !ready) { setLine(''); setPreviewError(null); return undefined; }
    let live = true;
    const timer = setTimeout(() => {
      api(`/people/${person.id}/changes/preview`, { method: 'POST', body: { operation: sheetBody(kind, fields), feed_ids: ids } })
        .then((result) => { if (live) { setLine(addResultLine(result.feeds.map((f) => f.outcome))); setPreviewError(null); } },
          (e) => { if (live) { setLine(''); setPreviewError(e); } });
    }, 250);
    return () => { live = false; clearTimeout(timer); };
  }, [adding, ready, JSON.stringify(fields), ids.join(',')]);
  const submit = () => run(() => hold(async () => {
    const made = await api(`/people/${person.id}/changes`, { method: 'POST', body: { operation: sheetBody(kind, fields), feed_ids: ids } });
    go({ name: 'change-set', id: made.id });
  }));
  const check = (id, title, text) => html`<${FeedCheckRow} title=${title} text=${text} checked=${fields[id]}
    onChange=${() => set({ [id]: !fields[id] })} />`;
  return html`<div class="body">
      ${adding && html`<p class="hint">${addIntro(person.name)}</p>
        <div class="group rows"><${ChoiceSelect} id="op-owner" label=${t('peoplepages-artist-or-label')} value=${fields.owner} onChange=${chooseOwner}
          placeholder=${t('peoplepages-select-an-artist-or-label')} options=${owners} /></div>
        <div class="group rows">
          ${check('payee', t('peoplepages-as-a-payee'))}
          ${fields.payee && html`<${Field} id="op-percent" label=${t('peoplepages-percentage')} type="number" min="1" max="99" step="1"
            hint=${t('peoplepages-the-share-of-the-payee')} value=${fields.percent} onInput=${(e) => set({ percent: e.target.value })} />`}
          ${check('credit', t('peoplepages-as-a-credit'), roleName(person.usual_role, person.usual_group) || undefined)}
          ${html`<${FeedCheckRow} title=${t('peoplepages-support-link')} checked=${fields.supportLink !== ''}
            onChange=${() => set({ supportLink: fields.supportLink === '' ? (supportChoices(person)[0] || [''])[0] : '' })} />`}
          ${fields.supportLink !== '' && html`<${ChoiceSelect} id="op-support" label=${t('peoplepages-link')} value=${fields.supportLink}
            options=${supportChoices(person)} onChange=${(v) => set({ supportLink: v })} />`}
        </div>
        ${line && html`<div class="group rows"><p class="hint" role="status">${line}</p></div>`}
        <${ErrorNotice} error=${previewError} />`}
      ${kind === 'use_address' && html`<div class="group rows"><${ChoiceSelect} id="op-address" label=${t('peoplepages-address')} value=${fields.key}
        options=${addressOptions(groups)} hint=${useHint(person.name)} onChange=${(key) => set({ key })} /></div>`}
      ${kind === 'rename' && html`<div class="group rows"><${Field} id="op-name" label=${t('peoplepages-name')} value=${fields.name}
          onInput=${(e) => set({ name: e.target.value })} /></div>
        <div class="group rows">${check('payment', t('peoplepages-payment-name'))}${check('credit', t('peoplepages-credit-name'))}</div>`}
      ${kind === 'remove' && html`<p class="hint">${removeHint(person.name)}</p>
        <div class="group rows">${check('payee', t('peoplepages-payee'))}${check('credit', t('peoplepages-credit'))}</div>`}
      <${FeedChecks} rows=${rows} setRows=${setRows} empty=${adding ? t('peoplepages-this-artist-or-label-has') : t('peoplepages-no-feed-uses-this-person')} />
      ${kind === 'rename' && html`<p class="hint">${renameHint()}</p>`}
      <${ErrorNotice} error=${error} />
    </div>
    <footer>
      <button class="button primary" type="button" disabled=${busy || !ready} onClick=${submit}>${busy ? busyReview() : reviewLabel(ids.length)}</button>
    </footer>`;
}

function PersonFeedSheet({ person, connectors, feeds, go, onMade, onClose }) {
  const ref = useSheet(true);
  const errorNotice = useRef(null);
  const [values, setValues] = useState(null);
  const [groups, setGroups] = useState([]);
  const [confirmed, setConfirmed] = useState(false);
  const [preferredHost, setHost] = useState(null);
  const [typedPath, setPath] = useState(null);
  const [preview, setPreview] = useState(null);
  const [known, setKnown] = useState([]);
  const [anyway, setAnyway] = useState(false);
  const [linking, setLinking] = useState(null);
  const form = useRef(null);
  const { busy, error, run, clear } = useAction();
  const route = `/people/${person.id}/person-feed`;
  useEffect(() => {
    let live = true;
    run(async () => {
      // With no answer of Music Index, the sheet gives a hint and continues.
      const [result, feeds] = await Promise.all([
        api(`${route}/sheet`),
        api(`${route}/known`).then((answer) => answer.feeds, () => null),
      ]);
      if (!live) return;
      setGroups(personFeedSheet(result));
      setKnown(feeds);
      setValues(result);
    });
    return () => { live = false; };
  }, [route]);
  const warning = knownPersonFeeds(known, anyway);
  // The button "Make a New Feed Anyway" goes away, so the focus moves to the form.
  useLayoutEffect(() => {
    if (anyway) form.current?.querySelector('input')?.focus();
  }, [anyway]);
  const link = (guid) => run(async () => {
    setLinking(guid);
    // A failed link must not stay as the busy link of the next action.
    try {
      const set = await api(`${route}/link`, { method: 'POST', body: { guid } });
      await onMade(set);
    } finally {
      setLinking(null);
    }
  });
  const { id: host, showPicker } = makeHostSelection(connectors, preferredHost);
  const path = typedPath ?? freeFeedFile(values?.name || '', feeds, host);
  const body = personFeedBody(groups, { confirmed, host, path, revision: values?.revision });
  const key = JSON.stringify(body);
  useEffect(() => {
    if (!values || host == null) return undefined;
    let live = true;
    const timer = setTimeout(() => {
      api(`${route}/write-list`, { method: 'POST', body: JSON.parse(key) }).then(
        (result) => {
          if (!live) return;
          setGroups((groups) => previewPersonFeedReleases(groups, result.releases));
          setPreview({ key, result });
        },
        (error) => { if (live) setPreview({ key, error }); },
      );
    }, 250);
    return () => { live = false; clearTimeout(timer); };
  }, [route, values, key, host]);

  const current = preview?.key === key ? preview.result : null;
  // The old list stays until the core gives the new one.
  const lines = preview?.result?.lines ?? [];
  const review = personFeedReview(body, current);
  const unread = unreadReleasesHint(values?.unread);
  const formError = splitError(error, ['no_public_address', 'file_exists', 'invalid_path', 'host_path_of_feed', 'host_path_has_other_file']);
  useLayoutEffect(() => {
    if (error) errorNotice.current?.scrollIntoView({ block: 'nearest', behavior: 'instant' });
  }, [error]);
  const toggle = (groupIndex, rowIndex) => setGroups((groups) => groups.map((group, i) => i === groupIndex
    ? { ...group, rows: group.rows.map((row, j) => j === rowIndex ? { ...row, checked: !row.checked, touched: true } : row) }
    : group));
  const submit = () => run(async () => {
    const set = await api(route, { method: 'POST', body });
    await onMade(set);
  });
  return html`<dialog ref=${ref} class="sheet" data-name="person-feed" aria-labelledby="person-feed-title" onClose=${onClose}
    onCancel=${(event) => { if (busy && values) event.preventDefault(); }}>
    <header><h2 id="person-feed-title">${t('peoplepages-make-a-person-feed')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('peoplepages-close')} disabled=${busy && values != null}
        onClick=${() => ref.current.close()}>✕</button></header>
    <div class="body">
      ${values ? html`
        ${warning.hint && html`<p class="hint" role="status">${warning.hint}</p>`}
        ${warning.lines.map((line) => html`<div class="notice warning" role="status" key=${line.guid}>
          <strong><${Icon} name="alert" /><span>${line.text}</span></strong>
          <div class="actions"><button class=${`button${line.primary ? ' primary' : ''}`} type="button" aria-label=${line.name}
            disabled=${busy} onClick=${() => link(line.guid)}>${busy && linking === line.guid ? busyReview() : line.label}</button></div>
        </div>`)}
        ${warning.anyway && html`<div class="actions"><button class="button" type="button" disabled=${busy}
          onClick=${() => { clear(); setAnyway(true); }}>${warning.anyway}</button></div>`}
        ${warning.showForm && html`<fieldset class="person-feed-fields" ref=${form} disabled=${busy}>
        <div class="group rows"><${FeedCheckRow} title=${values.confirmation} text=${personFeedConfirmHint()}
          checked=${confirmed} onChange=${(e) => setConfirmed(e.target.checked)} /></div>
        <section class="page-section"><h2>${t('peoplepages-file-host')}</h2>
          ${showPicker && html`<${HostPicker} groups=${hostPickerGroups('hosts', connectors)} value=${host} Icon=${Icon}
            onChange=${(entry) => { clear(); setHost(Number(entry.id)); }} />`}
          ${host != null && !showPicker && html`<p class="hint">${connectors[0].name}</p>`}
          ${host == null ? html`<p class="hint">${t('peoplepages-you-have-no-file-host')}</p>
            <div class="actions"><button class="button" type="button" onClick=${() => go({ name: 'hosts' })}>${t('peoplepages-add-a-file-host')}</button></div>`
            : html`<${FeedFileFold} path=${path} error=${formError.field} id="person-feed-path"
              onPath=${(value) => { clear(); setPath(value); }} />`}
        </section>
        ${groups.map((group, i) => html`<section class="page-section" key=${i}><h2>${group.title}</h2>
          <div class="group rows">${group.rows.map((row, j) => row.field == null
            ? html`<div class="link-row static" key=${j}><span class="text"><span class="label">${row.title}</span><span class="summary">${personFeedRowText(row)}</span></span></div>`
            : html`<${FeedCheckRow} key=${j} title=${row.title} text=${personFeedRowText(row)}
                checked=${row.checked} onChange=${() => toggle(i, j)} />`)}</div>
        </section>`)}
        </fieldset>
        ${unread && html`<p class="hint">${unread}</p>`}
        ${lines.length > 0 && html`<section class="page-section"><h2 id="person-feed-writes">${t('peoplepages-feeds-to-write', { count: preview.result.count })}</h2>
          <ul class="group rows" aria-labelledby="person-feed-writes">${lines.map((line) => html`<li class="link-row static" key=${line}>
            <span class="text"><span class="label">${line}</span></span></li>`)}</ul></section>`}
        <${ErrorNotice} error=${preview?.key === key ? preview.error : null} />`}
      ` : !error && html`<p class="empty" role="status">${t('peoplepages-loading-the-person-feed-values')}</p>`}
      ${formError.other && html`<div ref=${errorNotice}><${ErrorNotice} error=${formError.other} /></div>`}
    </div>
    ${warning.showForm && html`<footer><button class="button primary" type="button" disabled=${busy || review.disabled} onClick=${submit}>
      ${busy && values && linking === null ? busyReview() : review.label}</button></footer>`}
  </dialog>`;
}

// Load a person, with the list of wallets that gives the addresses of each
// wallet. `reload` reads both again, with no loss of the error of an action.
function usePerson(id) {
  const [data, setData] = useState(null);
  const loadId = useRef(0);
  const { error, run } = useAction();
  const read = async () => {
    const current = ++loadId.current;
    const [person, recipients] = await Promise.all([api(`/people/${id}`), api('/recipients')]);
    if (current !== loadId.current) return;
    setData({ person, recipients });
    // A read does not wait for the lookups (ADR 0201 item 6).
    refreshLookups(api).then(async (checked) => {
      if (!checked || current !== loadId.current) return;
      const updated = await api('/recipients');
      if (current === loadId.current) setData({ person, recipients: updated });
    }).catch(() => {});
  };
  useEffect(() => { run(read); }, [id]);
  return { data, error, run, reload: () => read().catch(() => {}) };
}

// The sheet "Find a page for {name}" (ADR 0117 items 2 to 4, ADR 0163
// items 1 to 4). It is open while `query` is not null. Its search runs when it
// opens, and 300 ms after each change of the text.
function FindSheet({ open, personId, name, feeds, person, values, mode, query, onQuery, onSearch, onClose, onPick, onLink }) {
  const ref = useSheet(open);
  return html`<dialog ref=${ref} class="sheet search-sheet" aria-labelledby="find-title" onClose=${onClose}>
    ${open && html`<${FindForm} personId=${personId} name=${name} feeds=${feeds} person=${person} values=${values} mode=${mode} query=${query} onQuery=${onQuery} onSearch=${onSearch}
      onCancel=${() => ref.current.close()} onPick=${onPick} onLink=${async (patch) => { await onLink(patch); ref.current.close(); }} />`}
  </dialog>`;
}

// The rows of a search. It runs at the start, and 300 ms after each change of
// the text. `rows` is null while the first search runs. `searchedFor` is the
// text of the last finished search.
export function useLookup(query, path, plain = null) {
  const [rows, setRows] = useState(null);
  const [feeds, setFeeds] = useState([]);
  const [note, setNote] = useState(null);
  const [searched, setSearched] = useState(false);
  const [searchedFor, setSearchedFor] = useState(null);
  const [error, setError] = useState(null);
  const first = useRef(true);
  // A start text is plain words until the person edits the field (ADR 0151
  // item 3).
  const startText = useRef(query);
  const edited = useRef(false);
  if (query !== startText.current) edited.current = true;
  useEffect(() => {
    const text = query.trim();
    const wait = first.current ? 0 : 300;
    first.current = false;
    if (text === '') { setRows([]); setFeeds([]); setNote(null); setSearched(false); setSearchedFor(null); setError(null); return undefined; }
    let live = true;
    const load = () => api(lookupAddress(path, text, plain ?? !edited.current)).then(
      (result) => { if (live) { setRows(result.rows || []); setFeeds(result.feeds || []); setNote(result.note || null); setSearched(result.searched === true); setSearchedFor(text); setError(null); } },
      (e) => { if (live) { setRows([]); setFeeds([]); setNote(null); setSearched(false); setSearchedFor(null); setError(e); } },
    );
    const timer = setTimeout(load, wait);
    return () => { live = false; clearTimeout(timer); };
  }, [query, plain, path]);
  return { rows, feeds, note, searched, searchedFor, error };
}

function FindForm({ personId, name, feeds, person, values, mode, query, onQuery, onSearch, onCancel, onPick, onLink }) {
  const [edited, setEdited] = useState(false);
  const fields = useFieldList({ id: 'find-query', value: query, setValue: onQuery, scope: 'publisher' });
  const [lookup, plain] = personLookupQuery(name, fields.query, edited);
  const search = useLookup(lookup, `/people/${personId}/musicindex`, plain);
  const pages = personPageLinkModel(person, feeds, values.members);
  const selectPage = async (page) => {
    if (personPageNeedsConfirmation(page, pages.matching)
      && !await askConfirm(CONFIRMS.linkOtherPage(name, page.title, page.type))) return;
    await onLink(memberLinkPatch(values, page));
  };
  const pageRow = (page) => html`<button class="link-row" type="button" key=${page.id}
    onClick=${() => selectPage(page)}><span class="text"><span class="label">${page.label}</span></span>
    <span class="go" aria-hidden="true">›</span></button>`;
  return html`<header><h2 id="find-title">${mode === 'link' ? t('peoplepages-link-to-a-page', { name }) : t('peoplepages-find-a-page-for', { name })}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('peoplepages-close')} onClick=${onCancel}>✕</button></header>
    <div class="body">
      ${mode === 'search' && html`<section class="page-section pinned-form"><div class="group rows"><${Field} id="find-query" label=${t('peoplepages-name')} type="search" value=${query}
        ...${fields.input} onInput=${(event) => { setEdited(true); fields.input.onInput(event); }}>${fields.list}<//></div><p class="hint">${findHint()}</p></section>`}
      <section class="page-section"><h2>${pages.matchingTitle}</h2>
        ${pages.matching.length ? html`<div class="group rows">${pages.matching.map(pageRow)}</div>`
          : html`<p class="empty">${pages.emptyText}</p>`}</section>
      <${PickFold} id=${`other-person-pages-${personId}`} title=${pages.otherTitle} startOpen=${false}
        rows=${pages.other.map(pageRow)} />
      ${mode === 'link' && html`<div class="group"><button class="button link" type="button" onClick=${() => onSearch(name)}>${t('peoplepages-find-a-page-for-button', { name })}</button></div>`}
      ${mode === 'search' && html`<${SearchResults} query=${fields.query} search=${search}
        listOpen=${fields.open} onPick=${onPick} emptyText=${findEmpty()} />`}
    </div>
    <footer><button class="button" type="button" onClick=${onCancel}>${t('peoplepages-cancel')}</button></footer>`;
}

// A row of a search: the picture, the title, the type line with its dot, and
// the line of the values (ADR 0117 items 4 and 7). The help text of the link
// state is the tooltip of the type line and the description of the row
// (ADR 0333 item 6).
export function LookupRow({ row, onClick }) {
  const kind = lookupKind(row);
  const detail = hasLine(row);
  return html`<button class="link-row" type="button" onClick=${onClick} aria-description=${kind.help || undefined}>
    <${PersonArt} person=${{ img: row.image_url, name: row.title || '' }} />
    <span class="text"><span class="label">${row.title || t('peoplepages-untitled-feed')}</span>
      <span class="summary" title=${kind.help || undefined}><span class=${`dot ${kind.dot}`} aria-hidden="true"></span>${kind.text}</span>
      ${detail && html`<span class="summary">${detail}</span>`}</span>
    <span class="go">›</span></button>`;
}

// The sheet "From Music Index: {title}" (ADR 0117 items 8 to 14). It is open
// while `row` is not null.
function ValuesSheet({ personId, row, feeds, shown, onBack, onClose, onFill }) {
  const ref = useSheet(row !== null);
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="values-title" onClose=${onClose}>
    ${row && html`<${ValuesForm} key=${row.feed_guid} personId=${personId} row=${row} feeds=${feeds} shown=${shown} onBack=${onBack} onFill=${onFill} />`}
  </dialog>`;
}

function ValuesForm({ personId, row, feeds, shown, onBack, onFill }) {
  const [values, setValues] = useState(null);
  const [link, setLink] = useState(true);
  const [checked, setChecked] = useState([]);
  const [error, setError] = useState(null);
  useEffect(() => {
    let live = true;
    api(`/people/${personId}/musicindex/${encodeURIComponent(row.feed_guid)}`).then((result) => {
      if (!live) return;
      setValues(result);
      setChecked(fillRows(result, shown).filter((r) => r.selected).map((r) => r.id));
    }, (e) => { if (live) setError(e); });
    return () => { live = false; };
  }, [row.feed_guid]);
  const rows = values ? fillRows(values, shown) : [];
  const fillRowsSplit = splitFillRows(rows, row.title || t('peoplepages-untitled-feed'));
  const count = rows.filter((r) => r.selectable && checked.includes(r.id)).length;
  // The box "Link this page" (ADR 0163 items 5 to 7).
  const linking = linkRow(row, feeds, shown);
  const linkOn = values !== null && linking.selectable && link;
  const loading = values === null && error === null;
  const button = linkFillButton({ loading, error, link: linkOn, count });
  // The link and the fill go to the page in one patch, so that both stay
  // pending until Save (ADR 0163 item 11).
  const apply = () => {
    if (button.disabled) return;
    const source = { feed_guid: row.feed_guid, title: values.title || row.title || '', host: values.host || row.host || '' };
    onFill({ ...fillPatch(rows, checked, shown, source), ...(linkOn ? pickLink({ ...row, host: source.host }, feeds, shown) : {}) }, fillSource(row));
  };
  const toggle = (id) => setChecked((current) => (current.includes(id) ? current.filter((c) => c !== id) : [...current, id]));
  const kind = lookupKind(row);
  const title = row.title || t('peoplepages-untitled-feed');
  return html`<header><h2 id="values-title">${t('peoplepages-from-music-index', { title })}</h2></header>
    <div class="body">
      <div class="group rows"><div class="link-row static"><${PersonArt} person=${{ img: row.image_url, name: title }} />
        <span class="text"><span class="label">${title}</span>
          <span class="summary" title=${kind.help || undefined} aria-description=${kind.help || undefined}><span class=${`dot ${kind.dot}`} aria-hidden="true"></span>${kind.text}</span>
          <a class="button link index-link" href=${musicindexFeedUrl(row.feed_guid)} target="_blank" rel="noopener">${t('peoplepages-open-on-musicindex-org')}</a></span></div></div>
      <${ErrorNotice} error=${error} />
      ${loading && html`<p class="empty" role="status">${valuesWait()}</p>`}
      ${values && html`<section class="page-section"><h2>${t('peoplepages-link')}</h2>
        <div class="group rows">${linking.already
          ? html`<div class="link-row static pick-taken"><span class="text"><span class="pick-name"><span class="label">${t('peoplepages-link-this-page')}</span><${TakenTag} text=${alreadyLinked()} /></span></span></div>`
          : html`<label class="link-row use-row"><input type="checkbox" checked=${link} onChange=${() => setLink(!link)} />
            <span class="text"><span class="label">${t('peoplepages-link-this-page')}</span><span class="summary">${linking.line}</span></span></label>`}</div></section>
      <section class="page-section"><h2>${t('peoplepages-fill')}</h2>
        <div class="group rows">${fillRowsSplit.main.map((r) => html`<${FillRow} key=${r.id} row=${r} checked=${checked.includes(r.id)}
          onToggle=${() => toggle(r.id)} />`)}</div>
        ${fillRowsSplit.other.length > 0 && html`<${PickFold} id=${`fill-other-${row.feed_guid}`} title=${fillRowsSplit.title} startOpen=${false} showCount=${false}
          rows=${fillRowsSplit.other.map((r) => html`<${FillRow} key=${r.id} row=${r} checked=${checked.includes(r.id)} onToggle=${() => toggle(r.id)} />`)} />`}
        ${fillRowsSplit.tail.length > 0 && html`<div class="group rows">${fillRowsSplit.tail.map((r) => html`<${FillRow} key=${r.id} row=${r} checked=${checked.includes(r.id)}
          onToggle=${() => toggle(r.id)} />`)}</div>`}
        <p class="hint">${fillNote()}</p></section>`}
    </div>
    <footer><button class="button" type="button" onClick=${onBack}>${t('peoplepages-back')}</button>
      <button class="button primary" type="button" disabled=${button.disabled} onClick=${apply}>${button.label}</button></footer>`;
}

// A row of the Fill section. A row that cannot be selected has no check box.
function FillRow({ row, checked, onToggle }) {
  const lead = row.art ? html`<${PersonArt} person=${{ img: row.art, name: row.title }} />` : null;
  // A value that the person has already keeps its content and has a tag (ADR 0146 item 3).
  const taken = row.lines.includes(alreadyValue());
  const text = html`<span class="text"><span class="pick-name"><span class="label">${row.title}</span>${taken && html`<${TakenTag} text=${alreadyValue()} />`}</span>
    ${row.value && html`<span class=${row.id === 'name' ? 'summary' : 'summary mono address-text'} data-fit-allow-break=${row.id === 'name' ? undefined : true}>${row.value}</span>`}
    ${row.lines.filter((line) => line !== alreadyValue()).map((line) => html`<span class="summary" key=${line}>${line}</span>`)}</span>`;
  if (!row.selectable) return html`<div class=${taken ? 'link-row static pick-taken' : 'link-row static'}>${lead}${text}</div>`;
  return html`<label class="link-row use-row"><input type="checkbox" checked=${checked} onChange=${onToggle} />${lead}${text}</label>`;
}

// The page of a person (ADR 0203 item 44). The sections come from
// `pageSequence('person')`.
export function PersonPage({ id, feeds, connectors, onListChanged, go, view, tab: requestedTab }) {
  const { data, error, run, reload } = usePerson(id);
  const [personFeedOpen, setPersonFeedOpen] = useState(false);
  const [creditData, setCreditData] = useState(null);
  const [creditError, setCreditError] = useState(null);
  const [creditReadError, setCreditReadError] = useState(null);
  const [creditReading, setCreditReading] = useState(false);
  const creditContext = useRef(null);
  const creditSection = useRef(null);
  const personFeedActions = useRef(null);
  const focusCredit = useRef(null);
  const creditRequest = useRef(0);
  const creditPending = useRef(false);
  const pageOpen = useRef(false);
  const creditAction = useAction();
  const personFeedRoute = `/people/${id}/person-feed`;
  useLayoutEffect(() => {
    pageOpen.current = true;
    return () => { pageOpen.current = false; creditRequest.current++; };
  }, [id]);
  const loadCredits = async (beforeShow, request = ++creditRequest.current) => {
    const route = creditContext.current;
    if (!route) return;
    setCreditReading(true);
    setCreditReadError(null);
    try {
      const answer = await api(route);
      if (request !== creditRequest.current) return;
      beforeShow?.(answer);
      setCreditData(answer);
      setCreditError(null);
    } catch (error) {
      if (request === creditRequest.current) setCreditReadError(error);
    } finally {
      if (request === creditRequest.current) setCreditReading(false);
    }
  };
  useLayoutEffect(() => {
    creditContext.current = data && requestedTab === 'feeds' ? personFeedRoute : null;
    return () => {
      creditContext.current = null;
      creditRequest.current++;
    };
  }, [data?.person, requestedTab, personFeedRoute]);
  useEffect(() => {
    if (creditContext.current && !creditPending.current) loadCredits();
  }, [data?.person, requestedTab, personFeedRoute]);
  useLayoutEffect(() => {
    if (focusCredit.current == null) return;
    const index = focusCredit.current;
    focusCredit.current = null;
    const controls = creditSection.current?.querySelectorAll('[data-decline-credit]') || [];
    (controls[Math.min(index, controls.length - 1)] || personFeedActions.current?.querySelector('button'))?.focus();
  }, [creditData]);
  const deleteUndo = useDeleteUndo();
  const [suggestions, setSuggestions] = useState([]);
  const [sheet, setSheet] = useState(null);
  const [keyCorrection, setKeyCorrection] = useState(null);
  const [linking, setLinking] = useState(null);
  // The value of an edit sheet, from `walletEdit`, `creditNameEdit` or
  // `supportLinkEdit` (ADR 0141, ADR 0146).
  const [editing, setEditing] = useState(null);
  const [more, setMore] = useState([]);
  const [moreError, setMoreError] = useState(null);
  const [suggestionsError, setSuggestionsError] = useState(null);
  const [pageNotesError, setPageNotesError] = useState(null);
  const [merging, setMerging] = useState(false);
  const [mergeNotice, setMergeNotice] = useState(null);
  useEffect(() => { setMergeNotice(null); }, [id]);
  // The search of "Find on musicindex" (its text, or null when closed), and the
  // row that the values sheet shows (ADR 0117 items 2 and 8).
  const [finding, setFinding] = useState(null);
  const [picked, setPicked] = useState(null);
  const [whereCurrent, setWhereCurrent] = useState(0);
  const [whereOpen, setWhereOpen] = useState({});
  // The credit offers of the last Save that changed the links (ADR 0132 items
  // 11 and 12). The first offer has its sheet open. `made` holds the ID of each
  // change set of these sheets.
  const [offers, setOffers] = useState([]);
  const [offerTotal, setOfferTotal] = useState(0);
  const openPersonSearch = () => setFinding({ mode: 'search', query: person.name });
  const made = useRef([]);
  const loadMore = () => api(`/people/${id}/more`).then((r) => { setMore(r.items || []); setMoreError(null); }, (e) => { setMore([]); setMoreError(e); });
  // "Add a Nostr Key" adds the key that the sheet "Find a Nostr profile" picks (ADR 0123).
  const addKey = (npub) => act(async () => {
    await api(`/people/${id}/keys`, { method: 'POST', body: { npub } });
    loadSuggestions();
    loadMore();
  });
  useEffect(() => { loadMore(); }, [id]);
  const loadSuggestions = () => api(`/people/${id}/profile-addresses`).then((r) => { setSuggestions(r.suggestions || []); setSuggestionsError(null); }, (e) => { setSuggestions([]); setSuggestionsError(e); });
  useEffect(() => { loadSuggestions(); }, [id]);
  // The suggestions of the picture and the information address (ADR 0113).
  // They load after the person and again after each save.
  const [detail, setDetail] = useState(null);
  useEffect(() => {
    if (!data) return undefined;
    let live = true;
    api(`/people/${id}/detail-suggestions`).then((r) => { if (live) setDetail(r); }, () => { if (live) setDetail(null); });
    return () => { live = false; };
  }, [data]);
  // The suggestions of the read-only pages (ADR 0159 items 7 to 10). They load
  // when the page opens and after each save, and Studio keeps no result.
  const [pageNotes, setPageNotes] = useState([]);
  useEffect(() => {
    if (!data || (data.person.pages || []).length === 0) { setPageNotes([]); return undefined; }
    let live = true;
    api(`/people/${id}/page-suggestions`).then((r) => { if (live) { setPageNotes(r.pages || []); setPageNotesError(null); } }, (e) => { if (live) { setPageNotes([]); setPageNotesError(e); } });
    return () => { live = false; };
  }, [data]);
  const known = data ? data.person : null;
  const profiles = useProfiles([
    ...(known ? known.keys.map((k) => k.npub) : []),
    ...suggestions.map((s) => s.npub),
    ...more.map((m) => m.npub),
    ...((detail && [...detail.img, ...detail.href]) || []).flatMap((d) => d.sources.map((x) => x.npub)),
  ]);
  // Each change of a link reads the person again (task 065 item 5).
  const act = (work) => run(async () => { try { await work(); } finally { await reload(); } });
  const undoMerge = () => run(async () => {
    await api(`/people/${id}/merge/undo`, { method: 'POST' });
    merged.delete(String(mergeNotice.id));
    setMergeNotice(null);
    await onListChanged();
    await reload();
    loadMore();
    loadSuggestions();
  });
  // The pending changes of the fields, the default address and the links
  // (ADR 0116 items 1 to 6). The saved values come from each read of the person.
  const [values, setValues] = useState(null);
  const history = personHistory(id);
  // The person of the last read. A new read of the same person, for example
  // after a link change or a merge, clears the history (ADR 0227 items 8 and
  // 10). The first read after the page opens keeps it (item 7).
  const readPerson = useRef(null);
  const appliedLink = useRef(null);
  const latest = useRef(null);
  // The saved values that the pending values started from.
  const base = useRef(null);
  const [savedOverride, setSavedOverride] = useState(null);
  const [saving, setSaving] = useState(false);
  const [nicknameOpen, setNicknameOpen] = useState(false);
  const [saveFailure, setSaveFailure] = useState(null);
  // The error `bad_address` of the last save, for the field (ADR 0245 item 9).
  const [saveError, setSaveError] = useState(null);
  // The error text of an operation step that failed (ADR 0228 item 5), and a
  // counter that draws the page again after a step changes the history.
  const [stepError, setStepError] = useState(null);
  const [, setStepTick] = useState(0);
  // The line of each filled field. Save, Discard and a new read clear it.
  const [sources, setSources] = useState({});
  useEffect(() => {
    if (!data) return;
    const samePerson = readPerson.current === String(id);
    if (samePerson) history.clear();
    readPerson.current = String(id);
    const read = savedValues(data.person);
    const current = latest.current || values;
    // A pending change of the same person stays (finding 252).
    const next = samePerson && current && base.current ? rebasedValues(base.current, current, data.person) : read;
    const pending = pendingKeys(read, next).length > 0;
    base.current = read;
    latest.current = pending ? next : null;
    setValues(next); setSavedOverride(null);
    if (!pending) { setSaveFailure(null); setSaveError(null); setSources({}); }
  }, [data?.person, id]);
  const saved = data ? (savedOverride || savedValues(data.person)) : null;
  const shown = values || saved;
  const keys = saved ? pendingKeys(saved, shown) : [];
  const dirty = keys.length > 0;
  const update = (patch, undoField) => {
    setSaveFailure(null);
    setSaveError(null);
    setStepError(null);
    const before = latest.current || values || saved;
    history.record(before, undoField === undefined ? focusedField() : undoField, Date.now());
    latest.current = { ...before, ...patch };
    setValues(latest.current);
  };
  useEffect(() => {
    if (!data || !values || !view?.linkFeedId) return;
    const request = `${id}:${view.linkFeedId}`;
    if (appliedLink.current === request) return;
    const page = (feeds || []).find((feed) => feed.id === view.linkFeedId);
    if (!page) return;
    appliedLink.current = request;
    const patch = memberLinkPatch(values, page);
    if (patch) update(patch, 'member');
  }, [data, values, id, view?.linkFeedId, feeds]);
  // Undo and Redo set the pending values of the step (ADR 0227 item 5). A
  // nickname saves at once, so a step of values keeps the saved nickname. A
  // step of the nickname runs its own route (ADR 0228 item 2).
  const runStep = async (found, direction) => {
    setStepError(null);
    setStepTick((n) => n + 1);
    try {
      await history.perform(found, direction);
    } catch (e) {
      setStepError(errorLine(e, t('peoplepages-studio-could-not-undo-this')));
    }
    setStepTick((n) => n + 1);
  };
  const step = (state, direction) => {
    if (isOperationStep(state)) { runStep(state, direction); return; }
    if (state) { latest.current = { ...state, nickname: saved.nickname }; setValues(latest.current); setSaveFailure(null); setSaveError(null); setStepError(null); }
  };
  const undo = () => step(history.undo(latest.current || values || saved), 'undo');
  const redo = () => step(history.redo(latest.current || values || saved), 'redo');
  useUndoKeys(undo, redo);
  const discard = () => { history.clear(); latest.current = null; setValues(saved); setSaveFailure(null); setSaveError(null); setSources({}); };
  // A fill makes pending changes, and closes the values sheet (ADR 0117 item 14).
  const fill = (patch, source) => {
    update(patch);
    setSources((current) => ({
      ...current,
      ...(patch.pictures !== undefined ? { img: source } : {}),
      ...(patch.websites !== undefined ? { href: source } : {}),
    }));
    setPicked(null);
  };
  // Save sends each pending change in one request (ADR 0116 item 5). A failure
  // keeps the pending changes, and shows the error.
  const save = async () => {
    if (!dirty) return;
    const before = saved.members;
    const after = shown.members;
    const linksChanged = keys.includes('member');
    setSaving(true);
    setSaveFailure(null);
    setSaveError(null);
    let saveDone = false;
    try {
      await api(`/people/${id}/save`, { method: 'POST', body: saveBody(saved, shown) });
      saveDone = true;
      base.current = shown;
      // Discard gives these values also when the next read fails.
      setSavedOverride(shown);
      history.clear();
      await reload();
    } catch (e) {
      const refused = addressErrorView(e);
      setSaveFailure(refused ? refused.status : errorLine(e, t('peoplepages-studio-could-not-save-this')));
      setSaveError(refused);
    } finally {
      setSaving(false);
    }
    if (saveDone && linksChanged) await offerCredits(before, after);
  };
  // The offers of a credit for changed links (ADR 0118 item 3, ADR 0132 item
  // 11). A failed read of the members gives no offer for that feed.
  const offerCredits = async (before, after) => {
    const feedIds = [...new Set([...before, ...after])];
    const lists = await Promise.all(feedIds.map((feedId) => api(`/feeds/${feedId}/members`).then((r) => r.members || [], () => [])));
    const members = new Map(feedIds.map((feedId, i) => [feedId, lists[i]]));
    const list = creditOffers(before, after, feeds, members, Number(id));
    made.current = [];
    setOfferTotal(list.length);
    setOffers(list);
  };
  // The next sheet. After the last sheet, the view of ADR 0132 item 12 opens.
  const nextOffer = () => {
    const rest = offers.slice(1);
    setOffers(rest);
    if (rest.length > 0) return;
    const view = afterCredits(made.current);
    made.current = [];
    if (view) go(view);
  };
  // Asks before the page leaves with a pending change (ADR 0116 items 8 and 11).
  // "Discard Changes" puts back the saved values, and gives true.
  // A change of the tab keeps the draft (ADR 0226 item 12).
  const askLeave = async (target) => {
    if (!dirty || isTabChange(view, target)) return true;
    const leave = await askConfirm(CONFIRMS.leavePerson(leaveText(data.person.name, keys)));
    if (leave) { history.clear(); latest.current = null; setValues(saved); }
    return leave;
  };
  useLeaveGuard(dirty, askLeave);
  // An action that would lose the pending changes waits for the answer (ADR 0116 item 13).
  const withLeave = (work) => askLeave().then((leave) => { if (leave) work(); });
  // The browser asks before it closes the page with a pending change (ADR 0116 item 10).
  useEffect(() => {
    if (!dirty) return undefined;
    const warn = (event) => { event.preventDefault(); event.returnValue = ''; };
    addEventListener('beforeunload', warn);
    return () => removeEventListener('beforeunload', warn);
  }, [dirty]);
  // Back can open a person that a merge or a delete removed.
  const missing = !data && error && error.status === 404;
  useEffect(() => { if (missing) go(afterMissing(id, merged), { replace: true }); }, [missing]);
  if (!data) {
    return html`<div><${Bar}><span class="bar-title">${t('peoplepages-person')}</span><//><section class="section">
      <${ErrorNotice} error=${error} />${!error && html`<p class="empty" role="status">${t('peoplepages-loading-the-person')}</p>`}</section></div>`;
  }
  const { person, recipients } = data;
  const titles = new Map((feeds || []).map((f) => [f.id, f.title || t('peoplepages-untitled-feed')]));
  const groups = walletGroups(person, recipients);
  const profile = profileLine(person, titles, feeds);
  const findButton = findPageButton(profile, person.pages, displayName(shown || person));
  const where = whereEntries(creditData?.credit_links || person.places, feeds, person.keys.length > 0);
  const feedSection = personFeedSection(person.name, person.person_feed);
  const personFeedId = person.person_feed?.feed_id;
  const openPersonFeed = (versions) => withLeave(async () => {
    await go({ name: 'feed', id: personFeedId });
    if (!versions) return;
    let attempts = 0;
    let opened = false;
    const show = () => {
      window.dispatchEvent(new CustomEvent(OPEN_VERSIONS, { detail: { feedId: personFeedId, opened: () => { opened = true; } } }));
      if (!opened && attempts++ < 60) setTimeout(show, 50);
    };
    show();
  });
  const reviewPersonFeed = async (set, request) => {
    await onListChanged();
    if (pageOpen.current && (request == null || request === creditRequest.current)) await go(changeSetView(set));
  };
  const creditControlsOff = creditAction.busy || creditReading || Boolean(creditReadError);
  const actOnCredit = (row, index, decline, element) => withLeave(() => creditAction.run(async () => {
    if (creditPending.current || creditControlsOff) return;
    creditPending.current = true;
    const request = ++creditRequest.current;
    setCreditError(null);
    const route = `${personFeedRoute}/credits/${row.feed_id}`;
    try {
      if (decline) {
        await api(`${route}/decline`, { method: 'POST' });
        if (request !== creditRequest.current) return;
        await loadCredits((answer) => {
          if (element.contains(document.activeElement) &&
              !answer.new_credits.some((offer) => offer.feed_id === row.feed_id)) focusCredit.current = index;
        }, request);
      } else {
        const set = await api(route, { method: 'POST' });
        await reviewPersonFeed(set, request);
      }
    } catch (error) {
      if (request !== creditRequest.current) return;
      setCreditReading(false);
      setCreditError(error);
    } finally {
      creditPending.current = false;
      if (request !== creditRequest.current && creditContext.current) await loadCredits();
    }
  }));
  const fromPages = pageSuggestions(pageNotes, shown);
  // One row of a page suggestion (ADR 0182 item 3).
  const pageRow = (row, onUse, art = false) => html`<div class="link-row static" key=${`${row.guid}-${row.value}`}>
    ${art && html`<${PersonArt} person=${{ img: row.value, name: '' }} />`}
    <span class="text">${row.recipient_name && html`<span class="label">${row.recipient_name}</span>`}<span class="summary mono address-text" data-fit-allow-break>${row.value}</span><span class="summary">${row.line}</span></span>
    <button class="button action" type="button" aria-label=${row.ariaLabel} onClick=${onUse}>${row.button}</button></div>`;
  const feedOf = (feedId) => (feeds || []).find((f) => f.id === feedId);
  const remove = (kind, linkId) => withLeave(() => act(() => api(`/people/${id}/${kind}/${linkId}`, { method: 'DELETE' })));
  const removeButton = (kind, linkId, label) => html`<button class="button destructive" type="button" aria-label=${label}
    onClick=${() => remove(kind, linkId)}>${t('peoplepages-remove')}</button>`;
  const open = (kind) => withLeave(() => setSheet(kind));
  // The delete changes no feed (ADR 0203). Then the People page opens.
  const deletePerson = () => run(async () => {
    if (!await askConfirm(CONFIRMS.deletePerson(person.name))) return;
    const result = await api(`/people/${id}`, { method: 'DELETE' });
    if (result.undoable) deleteUndo.record(undoNoticeText.personDeleted(person.name),
      () => api(`/people/${id}`, { method: 'DELETE' }), 'people', onListChanged);
    else deleteUndo.clear();
    await onListChanged();
    go({ name: 'people' });
  });
  const sections = {
    head: () => html`<${Fragment}><header class="person-head"><${PersonArt} person=${person} large />
      <div class="text"><div class="person-name-line"><h1>${displayName(shown || person)}</h1><button class="button quiet icon-button" type="button" aria-label=${t('peoplepages-change-the-nickname')} onClick=${() => setNicknameOpen(true)}><${Icon} name="pencil" /></button></div>
        ${(profile.role || profile.members.length > 0 || findButton.inRoleLine) && html`<p class="hint">${profile.role}${profile.role && profile.members.length > 0 && ' · '}${profile.members.map((m, i) =>
          html`${i > 0 && ', '}<span class=${`dot ${m.dot || 'feed'}`} aria-hidden="true"></span><button class="button link" type="button" onClick=${() => go({ name: 'feed', id: m.id })}>${m.title}</button>${m.role && ` · ${m.role}`}`)}${findButton.inRoleLine && html`${(profile.role || profile.members.length > 0) && ' · '}<button class="button link" type="button" onClick=${openPersonSearch}>${findButton.label}</button>`}</p>`}
      </div></header>
      ${!findButton.inRoleLine && html`<div class="actions"><button class="button action" type="button" onClick=${openPersonSearch}>${findButton.label}</button></div>`}<//>`,
    // One entry for each feed, and one open at a time (ADR 0203, ADR 0028).
    where: () => where.length > 0 && html`<section class="page-section"><h2>${t('peoplepages-where-this-person-is')}</h2>
      <div class="group">${where.map((entry, index) => {
        const currentIndex = Math.min(whereCurrent, Math.max(0, where.length - 1));
        const open = Boolean(whereOpen[entry.id]);
        return html`<details class="disclosure where-entry" name="person-where" key=${entry.id} open=${open}
          onToggle=${(event) => { const now = event.currentTarget.open; setWhereOpen((rows) => (Boolean(rows[entry.id]) === now ? rows : { ...rows, [entry.id]: now })); }}
          onfocusin=${() => setWhereCurrent(index)} onKeyDown=${(event) => onListKey(event, currentIndex, setWhereCurrent)}>
        <summary data-list-row="true" tabindex=${currentIndex === index ? 0 : -1} aria-expanded=${String(open)}>
          <span class="text"><span class="label">${entry.title}</span><span class="summary">${entry.summary}</span></span></summary>
        <ul class="where-lines">${entry.lines.map((line, i) => html`<li key=${i}><span class="where-place">${line.label}</span>
          ${(line.detail || line.links) && html`<span class="where-detail">${line.detail}${line.links?.map((link, index) =>
            html`${(line.detail || index > 0) && ' · '}<span key=${index} title=${link.help} aria-description=${link.help} tabindex="0">${link.text}</span>`)}</span>`}</li>`)}</ul>
        ${feedOf(entry.id) && html`<div class="actions">
          ${entry.writeKey && html`<button class="button primary" type="button" onClick=${() => run(async () => {
            const found = await api(`/people/${id}/check`);
            setKeyCorrection({ check: found, feedIds: [entry.id] });
          })}>${entry.writeKey}</button>`}
          <button class="button" type="button" onClick=${() => go({ name: 'feed', id: entry.id })}>${openLabel(feedOf(entry.id))}</button></div>`}
      </details>`;
      })}</div></section>`,
    summary: () => html`<div class="group">${profileRows(person).map((row) => html`<${ListRow} key=${row.title} title=${row.title} lines=${row.lines} count=${row.count} roving=${true}
      onClick=${() => go({ name: 'check', id: person.id })} />`)}</div>`,
    profile: () => html`<section class="page-section"><h2>${t('peoplepages-profile')}</h2>
      <${PersonFields} values=${shown} saved=${saved} update=${update} detail=${detail} profiles=${profiles} titles=${titles} feeds=${feeds} sources=${sources} addressError=${saveError}
        pageRows=${{ img: fromPages.img.map((row) => pageRow(row, () => update(addPersonValue(shown, 'picture', row.value, row.source)), true)), href: fromPages.href.map((row) => pageRow(row, () => update(addPersonValue(shown, 'website', row.value, row.source)))) }} />
      <p class="hint suggest-heading suggest-gap">${t('peoplepages-nostr-keys')}</p>
      ${person.keys.length > 0 && html`<div class="group">
        ${keyRows(person, profiles).map((row) => { const button = creditRemoveButton(person); return html`<${CreditRow} key=${row.key} row=${row}
          removeLabel=${button.label} removeClass=${button.className} onRemove=${() => remove('keys', row.keyId)} />`; })}</div>`}
      ${shown.keys.length > 0 && html`<div class="group">${shown.keys.map((npub) => html`<div class="link-row static" key=${`p${npub}`}>
        <span class="text"><span class="label">${t('peoplepages-nostr-key')}</span><span class="summary mono">${shortKey(npub)}</span><span class="summary">${t('peoplepages-not-saved-yet')}</span></span></div>`)}</div>`}
      ${fromPages.keys.length > 0 && html`<div class="group">${fromPages.keys.map((row) => pageRow(row, () => update({ keys: [...shown.keys, row.value] })))}</div>`}
      <div class="group"><${AddRow} title=${t('peoplepages-add-a-nostr-key')} onClick=${() => withLeave(() => setLinking('keys'))} /></div></section>`,
    more: () => (more.length > 0 || moreError) && html`<section class="page-section"><h2>${t('peoplepages-more-from-your-feeds')}</h2>
      ${moreError && html`<${LoadErrorNotice} list="suggestions" onRetry=${loadMore} />`}
      <p class="hint">${moreHint()}</p>
      <div class="group">${moreRows(more, titles, profiles, person.name, feeds).map((row) => html`<div class="link-row static key-line more-row" key=${row.key}>
          ${row.npub && html`<${PersonArt} person=${{ img: row.picture, name: row.title }} />`}<${KeyText} row=${row} />
          ${row.npub && html`<${CopyButton} text=${row.npub} label=${t('peoplepages-the-nostr-key')} />`}
          <div class="actions more-actions">
            ${row.warning && html`<button class="button action" type="button" onClick=${() => go({ name: 'check', id: person.id })}>${t('peoplepages-correct-the-feeds')}</button>`}
            <button class="button action" type="button" aria-label=${t('peoplepages-label-of', { label: moreAddLabel(row, person), title: row.title })}
              onClick=${() => withLeave(() => act(async () => { await api(`/people/${id}/items`, { method: 'POST', body: row.body }); await loadMore(); }))}>${moreAddLabel(row, person)}</button>
          </div></div>`)}</div></section>`,
    payment: () => html`<section class="page-section"><h2>${t('peoplepages-payment')}</h2>
      ${groups.length > 0 && html`<p class="hint">${defaultHint()}</p>`}
      ${groups.length === 0 && html`<p class="empty">${t('peoplepages-no-wallet-yet-add-a')}</p>`}
      ${defaultFirst(groups, shown.default_address).map((g) => html`<div class="group" key=${g.id}>${g.members.map((m) => {
        const isDefault = isDefaultAddress(m.key, shown.default_address);
        return html`<${Fragment} key=${JSON.stringify(m.key)}><${AddressRow} member=${m.member} count=${usedText(m.count)}
          pending=${isDefault && isPending(saved, shown, 'default_address')}
          tag=${isDefault && html`<span class="default-tag"><${Icon} name="check" />${t('peoplepages-default')}</span>`}
          menuItems=${addressMenu(isDefault, Boolean(m.member.address))} Icon=${Icon}
          CopyButtonComponent=${CopyButton} menuLabel=${t('peoplepages-actions-for', { address: m.member.address })} onSelect=${(entry) => {
            if (entry.action === 'make-default') update({ default_address: keyValue(m.key) });
            else if (entry.action === 'edit') withLeave(() => setEditing(walletEdit(g, m)));
            else if (entry.action === 'copy' && navigator.clipboard) navigator.clipboard.writeText(m.member.address).catch(() => {});
          }} /><${ClosedNodeNotice} warning=${closedNodeWarning(m.member)} /><//>`;
      })}
        <div class="actions"><button class="button destructive" type="button" onClick=${() => remove('wallets', g.id)}>${t('peoplepages-remove-wallet')}</button></div></div>`)}
      ${shown.wallets.length > 0 && html`<div class="group">${shown.wallets.map((w) => html`<div class="link-row static" key=${`p${keyValue(w.key)}`}>
        <span class="text"><span class="label">${t('peoplepages-wallet')}</span><span class="summary mono address-text" data-fit-allow-break>${w.key.address}</span><span class="summary">${t('peoplepages-not-saved-yet')}</span></span></div>`)}</div>`}
      ${suggestionsError && html`<${LoadErrorNotice} list="suggestions" onRetry=${loadSuggestions} />`}
      ${suggestions.map((s) => html`<div class="group" key=${s.address}><${AddressRow} member=${{ address: s.address, recipient_type: 'lnaddress' }} CopyButtonComponent=${CopyButton}
        note=${profileAddressNote(s.npub, profiles)} />
        <div class="actions"><button class="button action" type="button" onClick=${() => act(async () => {
          await api(`/people/${id}/profile-addresses`, { method: 'POST', body: { address: s.address } });
          await loadSuggestions();
        })}>${t('peoplepages-add-to-wallet')}</button>
        <button class="button" type="button" onClick=${() => act(async () => {
          // "Dismiss" hides the address for this person for good (ADR 0203 item 24).
          await api(`/people/${id}/profile-addresses/dismiss`, { method: 'POST', body: { address: s.address } });
          await loadSuggestions();
        })}>${t('peoplepages-dismiss')}</button></div></div>`)}
      ${fromPages.wallets.length > 0 && html`<div class="group">${fromPages.wallets.map((row) => pageRow(row,
        () => withLeave(() => setEditing({ add: true, start: walletValues({ ...row.key, recipient_type: row.recipient_type }), others: [] }))))}</div>`}
      ${fromPages.otherRecipients.map((fold) => html`<${PickFold} key=${fold.rows[0].guid} id=${`page-wallets-${fold.rows[0].guid}`} title=${fold.title} startOpen=${false} showCount=${false}
        rows=${fold.rows.map((row) => pageRow(row,
          () => withLeave(() => setEditing({ add: true, start: walletValues({ ...row.key, recipient_type: row.recipient_type }), others: [] }))))} />`)}
      <div class="group"><${AddRow} title=${t('peoplepages-add-a-wallet')} onClick=${() => withLeave(() => setLinking('wallets'))} /></div></section>`,
    'person-feed': () => html`<section class="page-section"><h2>${t('peoplepages-person-feed')}</h2>
      <div class="group rows"><div class="link-row static">
        ${feedSection.dot && html`<span class=${`dot ${feedSection.dot}`} aria-hidden="true"></span>`}
        <span class="text"><span class="label">${feedSection.title}</span><span class="summary">${feedSection.line}</span></span>
      </div></div>
      <div class="actions" ref=${personFeedActions}>${feedSection.buttons.map((button) =>
        html`<button key=${button.action} class=${button.className} type="button"
          onClick=${() => button.action === 'make' ? withLeave(() => setPersonFeedOpen(true)) : openPersonFeed(button.action === 'versions')}>${button.label}</button>`)}</div>
    </section>`,
    'new-credits': () => {
      const rows = creditData?.new_credits || [];
      return html`<${Fragment}><${ErrorNotice} error=${creditError} />
        <${ErrorNotice} error=${creditReadError} onRetry=${() => loadCredits()} alwaysRetry=${true} />
        ${rows.length > 0 && html`<section class="page-section" ref=${creditSection}>
          <h2>${t('peoplepages-new-credits-to-add', { count: creditData.new_credit_count })}</h2>
          <p class="hint">${t('peoplepages-a-release-credits', { name: person.name })}</p>
          <div class="group rows">${rows.map((row, index) => html`<div class="link-row static" key=${row.feed_id}>
            <span class="text"><span class="label">${row.text}</span></span>
            <div class="actions">
              <button class="button" type="button" data-decline-credit aria-disabled=${creditControlsOff}
                aria-label=${`${t('peoplepages-not-this-person')} · ${titles.get(row.feed_id) || t('peoplepages-untitled-feed')}`}
                onClick=${(event) => { if (!creditPending.current) actOnCredit(row, index, true, event.currentTarget.closest('.link-row')); }}>${t('peoplepages-not-this-person')}</button>
              <button class="button primary" type="button" aria-disabled=${creditControlsOff}
                aria-label=${`${t('peoplepages-add-to-the-person-feed')} · ${titles.get(row.feed_id) || t('peoplepages-untitled-feed')}`}
                onClick=${() => { if (!creditPending.current) actOnCredit(row, index, false); }}>${t('peoplepages-add-to-the-person-feed')}</button>
            </div>
          </div>`)}</div>
        </section>`}<//>`;
    },
    credits: () => html`<section class="page-section"><h2>${t('peoplepages-credits')}</h2>
      <${PersonFields} area="credits" values=${shown} saved=${saved} update=${update} sources=${sources} />
      ${person.credit_names.length > 0 && html`<details class="disclosure group credit-fold">
        <summary class="link-row"><span class="text"><span class="label">${creditFoldSummary(person).title}</span>
          <span class="summary">${creditFoldSummary(person).line}</span></span></summary>
        <p class="hint">${creditFoldHint(person)}</p>
        ${creditNameRows(person).map((row) => { const button = creditRemoveButton(person); return html`<${CreditRow} key=${row.key} row=${row} removeLabel=${button.label} removeClass=${button.className}
          onEdit=${() => withLeave(() => setEditing(creditNameEdit(person.credit_names.find((c) => c.id === row.creditId))))}
          onRemove=${() => withLeave(() => act(async () => {
            await api(`/people/${id}/credit-names/${row.creditId}`, { method: 'DELETE' });
          }))} />`; })}
        </details>`}
      <div class="group"><${AddRow} title=${t('peoplepages-add-a-credit-name')} onClick=${() => withLeave(() => setLinking('credit-names'))} /></div></section>`,
    support: () => html`<section class="page-section"><h2>${t('peoplepages-support-links')}</h2>
      <div class="group">${person.support_links.map((l) => html`<div class="link-row static more-row" key=${l.id}><span class="text">
          <span class="label">${l.label || t('peoplepages-support-link')}</span><span class="summary address-text" data-fit-allow-break>${l.url}</span></span>
          <div class="actions more-actions">${removeButton('support-links', l.id, t('peoplepages-remove-the-support-link', { name: l.label || l.url }))}
          <button class="button action" type="button" aria-label=${t('peoplepages-edit-the-support-link', { name: l.label || l.url })}
            onClick=${() => withLeave(() => setEditing(supportLinkEdit(l)))}>${t('peoplepages-edit')}</button></div></div>`)}
        <${AddRow} title=${t('peoplepages-add-a-support-link')} onClick=${() => withLeave(() => setLinking('support-links'))} /></div></section>`,
    member: () => {
      const rows = linkRows(shown, saved, feeds, person.linked_credits, pageNotes);
      const parts = linkSection(rows);
      return html`<section class="page-section">${parts.heading && html`<h2>${t('peoplepages-linked-artist-and-label-pages')}</h2>`}${parts.hint && html`<p class="hint">${linkHint()}</p>`}
      ${pageNotesError && html`<${LoadErrorNotice} list="suggestions" onRetry=${() => api(`/people/${id}/page-suggestions`).then((r) => { setPageNotes(r.pages || []); setPageNotesError(null); }, setPageNotesError)} />`}
      ${rows.length > 0 && html`<div class="group">${rows.map((row) => html`<div class="link-row static" key=${row.id}><span class=${`dot ${row.dot}`} aria-hidden="true"></span>
          <span class="text"><span class="label" data-fit-allow-break>${row.title}</span><span class="summary">${row.line}</span>${row.hostLine && html`<span class="summary">${row.hostLine}</span>`}</span>
          <button class="button" type="button" aria-label=${t('peoplepages-remove-the-link-to', { title: row.title })}
            onClick=${() => update(row.page ? { pages: shown.pages.filter((p) => p.feed_guid !== row.page) } : { members: shown.members.filter((feedId) => feedId !== row.id) })}>${t('peoplepages-remove')}</button></div>`)}</div>`}
      ${hasPageSuggestions(fromPages) && html`<div class="actions">
        <button class="button action" type="button" onClick=${() => update(addAllPageSuggestions(pageNotes, shown))}>${t('peoplepages-add-all-suggestions')}</button>
      </div>`}
      <div class="group"><${AddRow} title=${t('peoplepages-link-to-their-artist-or')} onClick=${() => setFinding({ mode: 'link', query: person.name })} /></div></section>`;
    },
    change: () => html`<section class="page-section"><h2>${t('peoplepages-change-your-feeds')}</h2>
      <p class="hint">${changeNote()}</p>
      <div class="group">${changeRows().map(([kind, line]) => html`<${ListRow} key=${kind} title=${SHEET_TITLES[kind]} lines=${[line]}
        onClick=${() => open(kind)} />`)}</div></section>`,
    delete: () => html`<section class="page-section"><div class="actions">
      <button class="button destructive" type="button" onClick=${() => withLeave(deletePerson)}>${t('peoplepages-delete-person')}</button>
      <button class="button" type="button" onClick=${() => withLeave(() => setMerging(true))}>${t('peoplepages-merge-with-a-person')}</button></div></section>`,
  };
  const tabs = personTabs();
  const current = tabs.some((item) => item.id === requestedTab) ? requestedTab : 'profile';
  const tabSections = tabs.find((item) => item.id === current)?.sections || [];
  const allSections = pageSequence('person');
  const renderSection = (section) => html`<${Fragment} key=${section.id}>${sections[section.id]()}<//>`;
  return html`<div><${Bar}><span class="bar-title">${displayName(shown || person)}</span>
    <div class="draft-toolbar"><${UndoButtons} canUndo=${history.canUndo} canRedo=${history.canRedo} undo=${undo} redo=${redo} />
      <span class=${stepError || saveFailure ? 'draft-status field-error' : 'draft-status'} role="status">${stepError || saveFailure || pendingStatus(keys.length)}</span>
      <button class="button discard" type="button" disabled=${!dirty || saving} onClick=${discard}>${t('peoplepages-discard')}</button>
      <button class="button primary" type="button" disabled=${!dirty || saving} onClick=${save}>${t('peoplepages-save')}</button></div><//><section class="section person-page">
    <${ErrorNotice} error=${error} />
    ${mergeNotice && html`<div class="notice" role="status"><strong>${t('peoplepages-is-merged-into', { merged: mergeNotice.name, name: person.name })}</strong>
      <div class="actions"><button class="button action" type="button" onClick=${undoMerge}>${t('peoplepages-undo')}</button></div></div>`}
    ${allSections.filter((section) => !section.tab).map(renderSection)}
    <div class="settings-tabs"><${PageTabs} tabs=${tabs.map((item) => ({ ...item, count: pendingTabCount(keys, item.id) }))}
      current=${current} onSelect=${(tab) => go({ ...view, tab })} label=${t('peoplepages-person-tabs')} /></div>
    ${tabSections.map(renderSection)}
  </section>
  ${personFeedOpen && html`<${PersonFeedSheet} person=${person} connectors=${connectors} feeds=${feeds} go=${go}
    onMade=${reviewPersonFeed} onClose=${() => setPersonFeedOpen(false)} />`}
  <${OperationSheet} kind=${sheet} person=${person} groups=${groups} rows=${feedRows(person.places, feeds)} feeds=${feeds}
    go=${go} onClose=${() => setSheet(null)} />
  <${CorrectSheet} open=${keyCorrection !== null} feedIds=${keyCorrection ? keyCorrection.feedIds : null} person=${person}
    check=${keyCorrection && keyCorrection.check} start="key" titles=${new Map((feeds || []).map((f) => [f.id, f.title || t('peoplepages-untitled-feed')]))}
    go=${go}
    onClose=${() => setKeyCorrection(null)} />
  <${LinkSheet} kind=${editing ? editing.kind || 'wallets' : null} personId=${person.id} edit=${editing} onClose=${() => setEditing(null)}
    onAdded=${() => { reload(); loadSuggestions(); loadMore(); }} />
  <${LinkSheet} kind=${linking === 'keys' ? null : linking} personId=${person.id} onClose=${() => setLinking(null)}
    onAdded=${() => { reload(); loadSuggestions(); loadMore(); }} />
  <${NostrSheet} open=${linking === 'keys'} value=${null} startQuery=${nostrStartQuery(person.name)} offerPeople=${false} onSet=${(npub) => { if (npub) addKey(npub); }}
    onClose=${() => setLinking(null)} />
  <${MergeSheet} open=${merging} person=${person} onClose=${() => setMerging(false)}
    onMerged=${async (other) => {
      setMergeNotice(other);
      setMerging(false);
      await onListChanged();
      await reload();
      loadMore();
      loadSuggestions();
    }} />
  <${FindSheet} open=${finding !== null && picked === null} personId=${person.id} name=${person.name} feeds=${feeds} person=${person} values=${shown}
    mode=${finding?.mode || 'search'} query=${finding?.query || ''} onQuery=${(query) => setFinding((current) => ({ ...current, query }))}
    onSearch=${(query) => setFinding({ mode: 'search', query })} onClose=${() => setFinding(null)} onPick=${setPicked} onLink=${update} />
  <${ValuesSheet} personId=${person.id} row=${picked} feeds=${feeds} shown=${shown}
    onBack=${() => { setPicked(null); setFinding({ mode: 'search', query: person.name }); }} onClose=${() => setPicked(null)} onFill=${fill} />
  <${NicknameSheet} open=${nicknameOpen} value=${shown.nickname} onChange=${async (nickname) => {
    const previousNickname = saved.nickname;
    const start = saved;
    // Each side of the step sends the nickname with the saved values of the
    // time of the change. A save of the person clears the history.
    const send = async (value) => {
      await api(`/people/${id}`, { method: 'PATCH', body: nicknameBody(start, value) });
      base.current = afterNicknameSave(start, start, value).saved;
      setSavedOverride(afterNicknameSave(start, start, value).saved);
      if (latest.current) latest.current = afterNicknameSave(start, latest.current, value).shown;
      setValues((current) => (current ? afterNicknameSave(start, current, value).shown : current));
    };
    await send(nickname);
    history.recordOperation({ undo: () => send(previousNickname), redo: () => send(nickname) });
    setStepTick((n) => n + 1);
  }}
    onClose=${() => setNicknameOpen(false)} />
  ${offers.length > 0 && html`<${CreditSheet} key=${`${offers[0].kind}${offers[0].feedId}`} offer=${offers[0]} person=${person}
    feeds=${feeds} position=${creditPosition(offerTotal - offers.length, offerTotal)}
    onMade=${(setId) => { made.current.push(setId); }} onNotNow=${nextOffer} />`}</div>`;
}

function NicknameSheet({ open, value, onChange, onClose }) {
  const ref = useSheet(open);
  const [held, hold] = useHold(ref);
  const [nickname, setNickname] = useState(value || '');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState(null);
  useEffect(() => { if (open) setNickname(value || ''); }, [open, value]);
  const change = async () => {
    setBusy(true); setError(null);
    try { await hold(async () => { await onChange(nickname); ref.current.close(); }); }
    catch (e) { setError(e); }
    finally { setBusy(false); }
  };
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="nickname-title" onClose=${onClose}>
    <header><h2 id="nickname-title">${t('peoplepages-change-the-nickname')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('peoplepages-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button></header>
    <form class="body" onSubmit=${(event) => { event.preventDefault(); if (!busy) change(); }}>
      <div class="group rows"><${Field} id="person-nickname" label=${t('peoplepages-nickname')} value=${nickname}
        hint=${t('peoplepages-only-studio-shows-the-nickname')}
        onInput=${(event) => setNickname(event.target.value)} /></div>
      <${ErrorNotice} error=${error} />
      <footer><button class="button" type="button" disabled=${held || busy} onClick=${() => ref.current.close()}>${t('peoplepages-cancel')}</button>
        <${SubmitButton} busy=${busy}>${busy ? t('peoplepages-changing') : t('peoplepages-change')}<//></footer>
    </form>
  </dialog>`;
}

// The sheets "Add {name} to the Credits of {feed}?" and "Remove {name} from
// the Credits of {feed}?" (ADR 0118 items 4 to 7). The sheet is open while it
// is shown. "Not Now" closes it, and changes no feed. Each close opens the next
// sheet (ADR 0132 item 12).
function CreditSheet({ offer, person, feeds, position, onMade, onNotNow }) {
  const ref = useSheet(true);
  const [held, hold] = useHold(ref);
  const feed = (feeds || []).find((f) => String(f.id) === offer.feedId);
  const title = feed ? (feed.title || t('peoplepages-untitled-feed')) : t('peoplepages-this-feed');
  const close = () => ref.current.close();
  const adding = offer.kind === 'add';
  return html`<dialog ref=${ref} class=${adding ? 'sheet' : 'sheet small'} aria-labelledby="credit-title" onClose=${onNotNow}>
    <header>
      <h2 id="credit-title">${adding ? creditAddTitle(person.name, title) : creditRemoveTitle(person.name, title)}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('peoplepages-close')} disabled=${held} onClick=${close}>✕</button>
    </header>
    ${adding
      ? html`<${CreditAddForm} person=${person} feedId=${offer.feedId} title=${title} position=${position} onMade=${onMade} close=${close} held=${held} hold=${hold} />`
      : html`<${CreditRemoveForm} person=${person} feedId=${offer.feedId} position=${position} onMade=${onMade} close=${close} held=${held} hold=${hold} />`}
  </dialog>`;
}

// The body of the sheet that adds a credit. The role starts with the usual
// role of the person (ADR 0118 item 4).
function CreditAddForm({ person, feedId, title, position, onMade, close, held, hold }) {
  const [role, setRole] = useState(person.usual_role || '');
  const [group, setGroup] = useState(person.usual_group || '');
  const { busy, error, run } = useAction();
  const hasKey = person.keys.length > 0;
  const review = () => run(() => hold(async () => {
    const made = await api(`/people/${person.id}/changes`, { method: 'POST', body: { operation: creditOperation(role, group), feed_ids: [Number(feedId)] } });
    onMade(made.id);
    close();
  }));
  const roleLine = [roleName(role, group), groupName(group)].filter(Boolean).join(' · ');
  return html`<div class="body">
      <p class="hint">${position && html`<strong>${position}</strong> `}${creditAddNote(person.name, title)}</p>
      <div class="group rows"><${RoleMenu} id="credit-role" label=${t('peoplepages-role')} role=${role} group=${group}
        onChange=${(nextRole, nextGroup) => { setRole(nextRole); setGroup(nextGroup); }} /></div>
      <section class="page-section"><h2>${t('peoplepages-the-credit')}</h2>
        <div class="group rows"><div class="link-row static key-line">
          <${PersonArt} person=${person} />
          <span class="text"><span class="label">${person.name}</span>
            ${roleLine && html`<span class="summary">${roleLine}</span>`}
            ${person.img && html`<span class="summary address-text" data-fit-allow-break>${person.img}</span>`}
            ${person.href && html`<span class="summary address-text" data-fit-allow-break>${person.href}</span>`}
            ${hasKey && html`<span class="summary mono">${shortKey(person.keys[0].npub)}</span>`}</span>
        </div></div>
      </section>
      <p class="hint">${creditPublicNote(hasKey)}</p>
      <${ErrorNotice} error=${error} />
    </div>
    <footer>
      <button class="button" type="button" disabled=${held} onClick=${close}>${t('peoplepages-not-now')}</button>
      <button class="button primary" type="button" disabled=${busy || role === ''} onClick=${review}>${t('peoplepages-review-in-1-feed')}</button>
    </footer>`;
}

// The body of the sheet that removes a credit (ADR 0118 item 6).
function CreditRemoveForm({ person, feedId, position, onMade, close, held, hold }) {
  const { busy, error, run } = useAction();
  const review = () => run(() => hold(async () => {
    const made = await api(`/people/${person.id}/changes`, { method: 'POST', body: { operation: REMOVE_CREDIT_OPERATION, feed_ids: [Number(feedId)] } });
    onMade(made.id);
    close();
  }));
  return html`<div class="body">
      <p class="hint">${position && html`<strong>${position}</strong> `}${creditRemoveNote(person.name)}</p>
      <${ErrorNotice} error=${error} />
    </div>
    <footer>
      <button class="button" type="button" disabled=${held} onClick=${close}>${t('peoplepages-not-now')}</button>
      <button class="button primary" type="button" disabled=${busy} onClick=${review}>${t('peoplepages-review-in-1-feed')}</button>
    </footer>`;
}

// The sheet "Merge with {name}" (ADR 0203 items 50, 31 and 32). The core moves the
// links and deletes the other person. No feed changes.
function MergeSheet({ open, person, onClose, onMerged }) {
  const ref = useSheet(open);
  const [held, hold] = useHold(ref);
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="merge-title" onClose=${onClose}>
    ${open && html`<${MergeForm} person=${person} held=${held} hold=${hold} onCancel=${() => ref.current.close()} onMerged=${onMerged} />`}
  </dialog>`;
}

function MergeForm({ person, held, hold, onCancel, onMerged }) {
  const [people, setPeople] = useState(null);
  const [otherId, setOtherId] = useState('');
  const [otherDetails, setOtherDetails] = useState(null);
  const { busy, error, run } = useAction();
  useEffect(() => {
    run(async () => {
      const list = await api('/people');
      setPeople(list);
      setOtherId('');
    });
  }, []);
  const other = (people || []).find((p) => String(p.id) === otherId) || null;
  const selected = otherDetails?.id === other?.id ? otherDetails : null;
  const profiles = useProfiles(selected ? selected.keys.map((k) => k.npub) : []);
  const links = mergeLinks(selected, profiles);
  const result = selected ? mergeResult(person, selected) : null;
  const merge = () => run(() => hold(async () => {
    await api(`/people/${person.id}/merge`, { method: 'POST', body: mergeBody(otherId) });
    merged.set(String(otherId), person.id);
    await onMerged({ id: selected.id, name: selected.name });
  }));
  return html`<header>
      <h2 id="merge-title">${mergeTitle(person.name)}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('peoplepages-close')} disabled=${held} onClick=${onCancel}>✕</button>
    </header>
    <div class="body">
      ${people && personChoices(people, person.id).length === 0 && html`<p class="empty">${noOtherText()}</p>`}
      ${people && html`<div class="group rows"><${ChoiceSelect} id="merge-person" label=${t('peoplepages-person-to-merge')} value=${otherId}
        placeholder=${t('peoplepages-select-a-person')} hint=${mergeHint(person.name)} options=${personChoices(people, person.id)} onChange=${(value) => { setOtherId(value); setOtherDetails(null); if (value) run(async () => setOtherDetails(await api(`/people/${value}`))); }} /></div>`}
      ${selected && html`<section class="page-section"><h2>${t('peoplepages-has', { name: selected.name })}</h2>
        ${links.length === 0 && html`<p class="empty">${t('peoplepages-this-person-has-no-link')}</p>`}
        ${links.length > 0 && html`<div class="group rows">${links.map((l) => html`<div class="link-row static" key=${l.key}><span class="text">
          <span class=${l.mono ? 'label mono key-text' : 'label'}>${l.title}</span>${l.lines.map((line, i) => html`<span class="summary" key=${i}>${line}</span>`)}</span></div>`)}</div>`}</section>`}
      ${result && html`<section class="page-section"><h2>${t('peoplepages-after-the-merge')}</h2><div class="group rows"><div class="link-row static"><span class="text">
        <span class="label">${result.title}</span>${result.lines.map((line, i) => html`<span class="summary" key=${i}>${line}</span>`)}</span></div></div></section>`}
      <${ErrorNotice} error=${error} />
    </div>
    <footer>
      <button class="button" type="button" disabled=${held} onClick=${onCancel}>${t('peoplepages-cancel')}</button>
      <button class="button primary" type="button" disabled=${busy || !selected} onClick=${merge}>${busy ? t('peoplepages-merging-the-people') : t('peoplepages-merge-the-people')}</button>
    </footer>`;
}

// One feed of the check with a difference. The entry opens in the list and
// shows each difference, then the buttons (ADR 0203 items 67 to 69).
function CheckEntry({ entry, feed, title, person, profiles, open, onToggle, onCorrect, go }) {
  const summary = checkSummary(entry, feed);
  return html`<details class="disclosure" open=${open} onToggle=${(e) => onToggle(e.currentTarget.open)}>
    <summary class="link-row"><span class="text"><span class="label">${title}</span>
      ${summary && html`<span class="summary">${summary}</span>`}</span></summary>
    <div class="change-diff">
      ${differenceBlocks(entry, person.name, feed, profiles, person).map((block, i) => html`<${DifferenceBlock} key=${i} block=${block} />`)}
    </div>
    <div class="actions">
      <button class="button primary" type="button" onClick=${onCorrect}>${useValuesLabel(person.name)}</button>
      <button class="button" type="button" onClick=${() => go({ name: 'feed', id: entry.feed_id })}>${openLabel(feed)}</button>
    </div>
  </details>`;
}

// One difference: the position, the type of the value, then the two values.
// The value of the feed is shown as the old value.
function DifferenceBlock({ block }) {
  return html`<div class="difference">
    <div class="label">${block.place}</div>
    <div class="summary">${block.what}</div>
    <div class="diff">${block.lines.map((line) => html`<span class=${line.old ? 'line remove' : 'line add'}>${line.label} · ${line.value}</span>`)}</div>
  </div>`;
}

// The page "Check your feeds" (ADR 0203 items 64, 65, 66, 63 and 70, ADR 0203). The core
// compares each feed with the person. A feed with a difference opens in the list.
// The button "Correct N Feeds" opens the sheet of the correction (ADR 0203
// item 14). A feed that is correct opens the feed in the editor.
export function CheckPage({ id, feeds, go }) {
  const [person, setPerson] = useState(null);
  const [check, setCheck] = useState(null);
  // The sheet "Correct the Feeds": null when closed. `feedIds` is null for all
  // feeds, or the one feed of an entry.
  const [correcting, setCorrecting] = useState(null);
  // The entry that is open. One entry is open at a time (ADR 0028).
  const [openId, setOpenId] = useState(null);
  const { error, run } = useAction();
  useEffect(() => {
    run(async () => {
      const [p, c] = await Promise.all([api(`/people/${id}`), api(`/people/${id}/check`)]);
      setPerson(p);
      setCheck(c);
    });
  }, [id]);
  const profiles = useProfiles([...checkKeys(check), ...((person && person.keys) || []).map((k) => k.npub)]);
  const rows = new Map((person ? feedRows(person.places, feeds) : []).map((r) => [r.id, r]));
  const titles = new Map((feeds || []).map((f) => [f.id, f.title || t('peoplepages-untitled-feed')]));
  const groups = checkGroups(check);
  const feedOf = (feedId) => (feeds || []).find((f) => f.id === feedId);
  return html`<div><${Bar}><span class="bar-title">${checkTitle()}</span><//><section class="section">
    <${ErrorNotice} error=${error} />
    ${(person === null || check === null) && !error && html`<p class="empty" role="status">${t('peoplepages-checking-the-feeds')}</p>`}
    ${person && check && html`<header class="recipient-head"><h1>${checkTitle()}</h1>
        <p class="hint">${checkIntro(person.name)}</p></header>
      ${correctCount(check) > 0 && html`<div class="actions"><button class="button primary" type="button"
        onClick=${() => setCorrecting({ feedIds: null })}>${correctButtonLabel(correctCount(check))}</button></div>`}
      ${groups.length === 0 && html`<p class="empty">${t('peoplepages-no-feed-uses-this-person')}</p>`}
      ${groups.map((g) => html`<section class="page-section" key=${g.state}><h2>${g.title}</h2>
        <div class="group">${g.feeds.map((entry) => {
          const row = rows.get(entry.feed_id);
          const title = row ? row.title : titles.get(entry.feed_id) || t('peoplepages-feed-number', { id: String(entry.feed_id) });
          if (entry.state !== 'correct') {
            return html`<${CheckEntry} key=${entry.feed_id} entry=${entry} feed=${feedOf(entry.feed_id)} title=${title} person=${person}
              profiles=${profiles} open=${openId === entry.feed_id}
              onToggle=${(open) => setOpenId((current) => (open ? entry.feed_id : (current === entry.feed_id ? null : current)))}
              onCorrect=${() => setCorrecting({ feedIds: [entry.feed_id] })} go=${go} />`;
          }
          const place = row ? row.lines : [];
          return html`<${ListRow} key=${entry.feed_id} title=${title}
            lines=${checkFeedLines(entry, place, person.name, profiles)} onClick=${() => go({ name: 'feed', id: entry.feed_id })} />`;
        })}</div></section>`)}`}
  </section>
  <${CorrectSheet} open=${correcting !== null} feedIds=${correcting ? correcting.feedIds : null} person=${person} check=${check}
    titles=${titles} go=${go} onClose=${() => setCorrecting(null)} /></div>`;
}

// The sheet "Correct the Feeds: {name}" (ADR 0203 items 71, 71, 72 and 73). The
// preview of the core lists the feeds that the selected corrections change.
// The primary button makes the change set, and the review follows. With
// `feedIds`, the sheet covers only those feeds (ADR 0203 item 69).
function CorrectSheet({ open, person, check, titles, go, onClose, feedIds = null, onApplied = null, start = null }) {
  const ref = useSheet(open);
  const [held, hold] = useHold(ref);
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="correct-title" onClose=${onClose}>
    ${open && person && check && html`<${CorrectForm} key=${start || 'all'} person=${person} check=${check} titles=${titles} go=${go}
      onlyIds=${feedIds} start=${start} onApplied=${onApplied} held=${held} hold=${hold} onCancel=${() => ref.current.close()} />`}
  </dialog>`;
}

function CorrectForm({ person, check, titles, go, held, hold, onCancel, onlyIds = null, onApplied = null, start = null }) {
  const [fields, setFields] = useState(() => correctStart(person, start === 'key'));
  const [choicesByFeed, setChoicesByFeed] = useState({});
  const [possible, setPossible] = useState(null);
  const [previewError, setPreviewError] = useState(null);
  const { busy, error, run } = useAction();
  const profiles = useProfiles([...person.keys.map((k) => k.npub), ...checkKeys(check)]);
  // The feeds of the sheet: the one feed of an entry, or each feed that is not correct.
  const feedIds = onlyIds || correctFeedIds(check);
  // When the profiles come, the key menu takes a key with no warning, until
  // the user changes a selection (ADR 0203 item 58).
  const touched = useRef(false);
  const set = (patch) => { touched.current = true; setFields({ ...fields, ...patch }); };
  useEffect(() => {
    if (!touched.current && profiles && profiles.size > 0) setFields((before) => correctKeyStart(person, before, profiles));
  }, [profiles]);
  useEffect(() => {
    let live = true;
    setPossible(null);
    setPreviewError(null);
    api(`/people/${person.id}/changes/possible`, {
      method: 'POST', body: { key: fields.npub || null, feed_ids: feedIds },
    }).then((result) => { if (live) setPossible(result); },
      (e) => { if (live) { setPossible({ feeds: [] }); setPreviewError(e); } });
    return () => { live = false; };
  }, [fields.npub, JSON.stringify(feedIds)]);
  const offeredIds = (possible?.feeds || []).map((feed) => feed.feed_id).filter((id) => choicesByFeed[id] !== false);
  const options = correctOptions(person, fields, profiles, check, possible, offeredIds);
  const rows = cachedCorrectionRows(possible, fields, choicesByFeed, person.name);
  const ids = checkedIds(rows);
  // ADR 0245 item 12: in a review, the button applies the corrections to the
  // drafts and makes no change set. The review then reads the diffs again.
  const submit = () => run(async () => {
    const operation = correctBody(shownCorrection(fields, correctOptions(person, fields, profiles, check, possible, ids)));
    if (onApplied) {
      await hold(() => api(`/people/${person.id}/correct-drafts`, { method: 'POST', body: { operation, feed_ids: ids } }));
      onCancel();
      await onApplied();
      return;
    }
    const made = await hold(() => api(`/people/${person.id}/changes`, { method: 'POST', body: { operation, feed_ids: ids } }));
    go({ name: 'change-set', id: made.id });
  });
  const choices = correctKeyChoices(person, profiles);
  return html`<header>
      <h2 id="correct-title">${correctTitle(person.name)}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('peoplepages-close')} disabled=${held} onClick=${onCancel}>✕</button>
    </header>
    <div class="body">
      <section class="page-section"><h2>${t('peoplepages-changes')}</h2><div class="group rows">
        ${choices.length > 0 && html`<${ChoiceSelect} id="correct-key" label=${t('peoplepages-key')} value=${fields.npub} options=${choices}
          onChange=${(npub) => set({ npub })} />`}
        ${options.map((o) => html`<${FeedCheckRow} key=${o.id} title=${o.label} text=${o.line}
          checked=${fields[o.id]} onChange=${() => set({ [o.id]: !fields[o.id] })} />`)}</div></section>
      ${possible === null && !previewError && html`<p class="empty" role="status">${t('peoplepages-checking-the-feeds')}</p>`}
      ${possible !== null && rows.length === 0 && !previewError && html`<p class="empty">${correctEmptyText(fields, options)}</p>`}
      ${rows.length > 0 && html`<${FeedChecks} rows=${rows} setRows=${(next) => setChoicesByFeed({ ...choicesByFeed, ...Object.fromEntries(next.map((row) => [row.id, row.checked])) })} empty="" separate />`}
      <${ErrorNotice} error=${previewError || error} />
    </div>
    <footer>
      <button class="button primary" type="button" disabled=${busy || ids.length === 0} onClick=${submit}>${onApplied ? (busy ? t('peoplepages-applying') : t('peoplepages-apply-to-the-drafts')) : (busy ? busyReview() : reviewLabel(ids.length))}</button>
    </footer>`;
}

// ---- The panels of a review (ADR 0245 items 6, 7 and 11 to 13) ----

// The address in a line of the panel of the changed addresses.
const addressSpan = (words) => html`<span class="mono address-text" data-fit-allow-break>${words}</span>`;

// The findings of a review for the feeds that it writes (ADR 0245 items 5,
// 6 and 10). The hook reads the check of each feed and the People findings
// when `active` is true, and again after each change of `token`. `act` runs a
// repair or a correction and keeps its busy state and its error. The core
// finds each address and each difference. The hook only reads the answers.
// `rows` has the diff of each feed. When a check read a newer draft than its
// diff, `onOldDiff` reads the diffs again.
export function useReviewFindings({ rows, active, token, titleOf, onOldDiff }) {
  const feedIds = rows.map(({ id }) => id);
  const [attempt, setAttempt] = useState(0);
  const request = active && token !== null ? JSON.stringify([feedIds, token, attempt]) : null;
  const [state, setState] = useState({ token: null, loading: false, checks: [], people: null, persons: new Map(), error: null });
  const [acting, setActing] = useState(false);
  const [actError, setActError] = useState(null);
  useEffect(() => {
    if (request === null || feedIds.length === 0) {
      setState({ token: null, loading: false, checks: [], people: null, persons: new Map(), error: null });
      return undefined;
    }
    let live = true;
    setState((before) => ({ ...before, loading: true }));
    (async () => {
      try {
        let failure = null;
        const found = new Map();
        await eachLimited(feedIds, 4, async (feedId) => {
          try { found.set(feedId, await api(`/feeds/${feedId}/check`)); } catch (e) { failure = failure || e; }
        });
        if (failure) throw failure;
        const people = await api('/people/review-findings', { method: 'POST', body: { feed_ids: feedIds } });
        const persons = new Map();
        await Promise.all((people.people || []).filter((p) => (p.feeds || []).some((f) => (f.findings || []).length > 0))
          .map(async (p) => {
            try { persons.set(p.person_id, await api(`/people/${p.person_id}`)); } catch (_) { /* The block then shows no value of the person. */ }
          }));
        const checks = feedIds.map((feedId) => ({ feedId, check: found.get(feedId) }));
        if (live) setState({ token: request, loading: false, checks, people, persons, error: null });
      } catch (e) {
        if (live) setState({ token: request, loading: false, checks: [], people: null, persons: new Map(), error: e });
      }
    })();
    return () => { live = false; };
  }, [request]);
  const act = async (work) => {
    setActing(true);
    setActError(null);
    try { await work(); } catch (e) { setActError(e); } finally { setActing(false); }
  };
  const address = addressPanelView(state.checks.map(({ feedId, check }) => ({ feedId, title: titleOf(feedId), check })));
  const people = peoplePanelView(state.people, titleOf);
  const checked = reviewChecksReady(request, state);
  const ready = checked && reviewChecksCurrent(rows, state.checks);
  const old = checked && !ready ? request : null;
  useEffect(() => { if (old !== null) act(onOldDiff); }, [old]);
  const error = request !== null && state.token === request ? state.error : null;
  return { ready, address, people, persons: state.persons, error, acting, actError, act, retry: () => setAttempt((n) => n + 1) };
}

// The two panels of a review. The address panel stops the write. The People
// panel does not (ADR 0245 items 7 and 13). `onRepair` repairs each listed
// address. `onUse(group)` opens the sheet of the person.
export function ReviewPanels({ findings, feeds, busy, onRepair, onUse, proposals, onUseAll }) {
  const { address, people, persons, acting, actError, error, ready, retry } = findings;
  const fromPeople = proposalsPanelView(proposals);
  const feedOf = (feedId) => (feeds || []).find((f) => f.id === feedId);
  return html`<${Fragment}>
    <${ErrorNotice} error=${error || actError} action=${t('peoplepages-studio-could-not-check-the')} onRetry=${error ? retry : null} alwaysRetry=${true} />
    ${address && html`<div class="notice error" role="alert"><strong>${address.title}</strong>
      <div class="actions"><button class="button action" type="button" disabled=${busy || acting || !ready} onClick=${onRepair}>${address.button}</button></div>
      ${address.feeds.map((feed) => html`<div key=${feed.feedId}><div class="notice-label" data-fit-allow-break>${feed.title}</div>
        <div class="group rows">${feed.rows.map((row) => html`<div class="link-row static" key=${row.key}><span class="text">
          <span class="label" data-fit-allow-break>${row.place}</span>
          <span class="summary">${tNodes('peoplepages-address-line', { address: addressSpan }, { address: row.address ?? '' })}</span>
          <span class="summary">${tNodes('peoplepages-new-address-line', { address: addressSpan }, { address: row.newAddress ?? '' })}</span></span></div>`)}</div></div>`)}</div>`}
    ${people && html`<div class="notice" role="status"><strong>${people.title}</strong>
      ${people.groups.map((group) => html`<div key=${group.personId}><div class="notice-label">${group.name}</div>
        <div class="actions"><button class="button action" type="button" disabled=${busy || acting || !ready} onClick=${() => onUse(group)}>${group.button}</button></div>
        <div class="group rows">${group.entries.map((entry) => {
          const feed = feedOf(entry.feedId);
          const summary = checkSummary(entry.entry, feed);
          return html`<details class="disclosure" key=${entry.feedId}>
          <summary class="link-row"><span class="text"><span class="label">${entry.title}</span>
            ${summary && html`<span class="summary">${summary}</span>`}</span></summary>
          <div class="change-diff">${differenceBlocks(entry.entry, group.name, feed, null, persons.get(group.personId) || {})
            .map((block, i) => html`<${DifferenceBlock} key=${i} block=${block} />`)}</div>
        </details>`;
        })}</div></div>`)}</div>`}
    ${fromPeople && html`<section class="page-section"><h2>${fromPeople.title}</h2><div class="group rows">
      ${fromPeople.groups.map((group) => html`<div class="link-row static" key=${group.personId}>
        <span class="text"><span class="label">${group.name}</span><span class="summary">${group.summary}</span></span>
        <button class="button action" type="button" disabled=${busy || acting} onClick=${() => onUseAll(group)}>${group.button}</button>
      </div>`)}</div></section>`}
  <//>`;
}

// The sheet "Correct the Feeds: {name}" in a review (ADR 0245 item 12).
// `target` is `{ personId, feedIds }`, or null when the sheet is closed. The
// sheet covers only those feeds. After the corrections, `onApplied` runs.
export function ReviewCorrectSheet({ target, feeds, onApplied, onClose }) {
  const [loaded, setLoaded] = useState(null);
  const [error, setError] = useState(null);
  useEffect(() => {
    setLoaded(null);
    setError(null);
    if (!target) return undefined;
    let live = true;
    Promise.all([api(`/people/${target.personId}`), api(`/people/${target.personId}/check`)])
      .then(([data, check]) => { if (live) setLoaded({ person: data, check }); }, (e) => { if (live) setError(e); });
    return () => { live = false; };
  }, [target && target.personId, target && target.feedIds.join(',')]);
  const titles = new Map((feeds || []).map((f) => [f.id, f.title || t('peoplepages-untitled-feed')]));
  return html`<${Fragment}><${ErrorNotice} error=${error} />
    <${CorrectSheet} open=${Boolean(target && loaded)} feedIds=${target ? target.feedIds : null} person=${loaded && loaded.person}
      check=${loaded && loaded.check} titles=${titles} go=${() => {}} onClose=${onClose} onApplied=${onApplied} /><//>`;
}

// ---- The page of a wallet with no person (ADR 0203 items 74 and 77, task 065d) ----

function ClosedNodeNotice({ warning }) {
  return warning && html`<div class="notice warning" role="status"><strong><${Icon} name="alert" />${warning}</strong></div>`;
}

// The sheet of one operation of a wallet. The sheet lists the feeds of the
// wallet with a check box for each, and sends `POST /change-sets`.
function WalletSheet({ kind, recipient, uses, feeds, go, onClose }) {
  const ref = useSheet(kind !== null);
  const [held, hold] = useHold(ref);
  return html`<dialog ref=${ref} class=${`sheet${kind === 'add' ? ' small' : ''}`} aria-labelledby="operation-title" onClose=${onClose}>
    <header>
      <h2 id="operation-title">${kind ? walletSheet(kind, uses).title : ''}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('peoplepages-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button>
    </header>
    ${kind && html`<${WalletForm} key=${kind} kind=${kind} recipient=${recipient} uses=${uses} feeds=${feeds} go=${go} hold=${hold} />`}
  </dialog>`;
}

function WalletForm({ kind, recipient, uses, feeds, go, hold }) {
  const key = recipientKey(recipient);
  const warning = recipientRow(recipient).warning;
  const adding = kind === 'add';
  const [fields, setFields] = useState(() => walletSheetStart(kind, recipient));
  const [rows, setRows] = useState(adding ? null : walletSheet(kind, uses).rows);
  const set = (patch) => setFields((current) => ({ ...current, ...patch }));
  const { busy, error, run } = useAction();
  // A wallet with no Lightning address asks the core for suggestions
  // (ADR 0097 item 5). `null` while the request runs.
  const asks = kind === 'use_lnaddress' && !lnaddressOf(recipient);
  const [field, setField] = useState(null);
  const [choice, setChoice] = useState(OTHER_ADDRESS);
  useEffect(() => {
    if (!asks) return undefined;
    let live = true;
    api('/recipients/lnaddress-suggestions', { method: 'POST', body: key })
      .then((result) => result.suggestions, () => [])
      .then((list) => {
        if (!live) return;
        const next = suggestionField(list);
        setField(next);
        setChoice(next.start);
        set({ address: next.start });
      });
    return () => { live = false; };
  }, []);
  const choose = (value) => {
    setChoice(value);
    set({ address: value });
  };
  // The core lists the releases of the artist or label. Each starts selected.
  const chooseOwner = (owner) => {
    set({ owner });
    setRows(null);
    if (owner === '') return;
    run(async () => {
      const level = await api(`/feeds/${owner}/level`);
      setRows(levelRows(level.feed_ids, feeds));
    });
  };
  const ids = rows ? checkedIds(rows) : [];
  const ready = walletSheetReady(kind, fields, ids);
  const sheet = walletSheet(kind, uses);
  // Only the sheets with the type menu check the address against the type.
  const selectedAddressField = addressField(fields.type);
  const selectedAddress = String(fields[selectedAddressField] ?? '').trim();
  const addressIssue = (kind === 'change_address' || adding) && selectedAddress !== ''
    && addressProblem(fields.type, selectedAddress);
  const submit = () => run(() => hold(async () => {
    const made = await api('/change-sets', { method: 'POST', body: { recipient: key, operation: walletSheetBody(kind, fields), feed_ids: ids } });
    go({ name: 'change-set', id: made.id });
  }));
  const typeMenu = html`<${ChoiceSelect} id="op-type" label=${t('peoplepages-type')} value=${fields.type}
    onChange=${(next) => setFields(walletTypeChange(recipient, fields, next))} options=${WALLET_TYPES} /><${TypePanel} type=${fields.type} />`;
  const addressFields = html`<${Field} id="op-address" label=${fields.type === 'lnaddress' ? t('peoplepages-lnurl-address') : t('peoplepages-node-address')} required
      hint=${ADDRESS_HINTS[fields.type]}
      error=${addressIssue ? addressIssue.reason : null} value=${fields[selectedAddressField] ?? ''} onInput=${(e) => set({ [selectedAddressField]: e.target.value })}>
      <${UseTypeButton} problem=${addressIssue} onUse=${(next) => setFields((current) => takeOtherType(current, 'type', next))} /></${Field}>
    ${fields.type !== 'lnaddress' && html`<${Field} id="op-custom-key" label=${t('peoplepages-custom-key-optional')} hint=${customKeyHint()}
        value=${fields.custom_key} onInput=${(e) => set({ custom_key: e.target.value })} />
      <${Field} id="op-custom-value" label=${t('peoplepages-account-optional')} value=${fields.custom_value} onInput=${(e) => set({ custom_value: e.target.value })} />`}`;
  return html`<div class="body">
      ${kind === 'use_lnaddress' && warning && html`<${ClosedNodeNotice} warning=${warning} />
        <p class="hint">${tNodes('peoplepages-use-change-address', { strong: (words) => html`<strong>${words}</strong>` })}</p>
        ${addressLines(recipient).map((line) => html`<p class="hint">${line.label}${line.address && html` <span class="mono" data-fit-allow-break>${line.address}</span>`}${line.account && ` ${t('peoplepages-account', { account: line.account })}`}${line.suffix || ''}</p>`)}`}
      ${kind === 'remove' && html`<p class="hint">${removeWalletHint(recipientLabel(recipient))}</p>`}
      ${kind === 'rename' && html`<div class="group rows"><${Field} id="op-name" label=${t('peoplepages-name')} value=${fields.name}
        onInput=${(e) => set({ name: e.target.value })} /></div>`}
      ${kind === 'use_lnaddress' && html`<div class="group rows">
        ${asks && field === null && html`<p class="hint" role="status">${t('peoplepages-studio-looks-for-lnurl-addresses')}</p>`}
        ${field && field.menu && html`<${ChoiceSelect} id="op-suggestion" label=${t('peoplepages-lnurl-address')} value=${choice}
          options=${field.options} hint=${field.hints[choice]} onChange=${choose} />`}
        ${!(field && field.menu && choice !== OTHER_ADDRESS) && html`<${Field} id="op-address" label=${field && field.menu ? t('peoplepages-other-address') : t('peoplepages-lnurl-address')} required mark=${!!(field && field.menu)}
          hint=${field && field.hint ? t('peoplepages-no-lnurl-address-must-pay') : t('peoplepages-the-address-must-pay-the-same')}
          value=${fields.address} onInput=${(e) => set({ address: e.target.value })} />`}
      </div>`}
      ${kind === 'change_address' && html`<div class="group rows">${typeMenu}${addressFields}</div>`}
      ${adding && html`<div class="group rows"><${ChoiceSelect} id="op-owner" label=${t('peoplepages-artist-or-label')} value=${fields.owner} onChange=${chooseOwner}
          placeholder=${t('peoplepages-select-an-artist-or-label')} options=${memberChoices(feeds)} />
        <${Field} id="op-percent" label=${t('peoplepages-percentage')} type="number" min="1" max="99" step="1" required
          hint=${t('peoplepages-the-share-of-the-new')} value=${fields.percent} onInput=${(e) => set({ percent: e.target.value })} /></div>
        <div class="group rows"><details class="disclosure">
          <summary class="link-row"><span class="label">${t('peoplepages-recipient')}</span><span class="summary">${walletDetailsLine(fields)}</span></summary>
          <div class="form">${typeMenu}
            <${Field} id="op-name" label=${t('peoplepages-name')} value=${fields.name} onInput=${(e) => set({ name: e.target.value })} />
            ${addressFields}</div>
        </details></div>`}
      <${FeedChecks} rows=${rows} setRows=${setRows} empty=${adding ? t('peoplepages-this-artist-or-label-has') : kind === 'use_lnaddress' ? t('peoplepages-no-feed-needs-this-change') : t('peoplepages-no-feed-uses-this-wallet')} />
      ${sheet.note && html`<p class="hint">${sheet.note}</p>`}
      <${ErrorNotice} error=${error} />
    </div>
    <footer>
      <button class="button primary" type="button" disabled=${busy || !ready || !!addressIssue} onClick=${submit}>${busy ? busyReview() : reviewLabel(ids.length)}</button>
    </footer>`;
}

// The page of a wallet with no person (ADR 0203 item 74, ADR 0203 item 80). It
// has the row "Add to a Person", the operations and no list of feeds: each
// sheet lists the feeds.
export function WalletPage({ recipient, feeds, go }) {
  const [uses, setUses] = useState(null);
  const [sheet, setSheet] = useState(null);
  const [personSheet, setPersonSheet] = useState(false);
  const { error, run } = useAction();
  useEffect(() => {
    run(async () => {
      const result = await api('/recipients/uses', { method: 'POST', body: recipientKey(recipient) });
      setUses(result.feeds);
    });
  }, []);
  const used = uses !== null && uses.length > 0;
  const row = recipientRow(recipient);
  return html`<div><${Bar}><span class="bar-title">${row.title}</span><//><section class="section">
    <${ClosedNodeNotice} warning=${row.warning} />
    <${ErrorNotice} error=${error} />
    <header class="recipient-head"><h1>${breakParts(row.title).map((part, i) => html`${i > 0 && html`<wbr />`}${part}`)}</h1>
      ${addressLines(recipient).map((line) => html`<p class="hint" key=${line.address || line.label}>${line.label}${line.address && html` <span class="mono" data-fit-allow-break>${line.address}</span>`}${line.account && ` ${t('peoplepages-account', { account: line.account })}`}${line.suffix || ''}</p>`)}</header>
    <section class="page-section"><h2>${t('peoplepages-person')}</h2><div class="group"><${ListRow} title=${personSectionTitle()} lines=${[personSectionLine()]}
      onClick=${() => setPersonSheet(true)} /></div></section>
    <section class="page-section"><h2>${t('peoplepages-change-your-feeds')}</h2><div class="group">${walletActions(recipient).map((action) => html`<${ListRow}
      key=${action.kind} title=${action.label} lines=${[action.line]} disabled=${action.kind !== 'add' && !used}
      onClick=${() => setSheet(action.kind)} />`)}</div></section>
    ${uses === null && !error && html`<p class="empty" role="status">${t('peoplepages-loading-the-feeds')}</p>`}
    ${uses !== null && uses.length === 0 && html`<p class="empty">${t('peoplepages-no-feed-uses-this-wallet-add')}</p>`}
    <${WalletSheet} kind=${sheet} recipient=${recipient} uses=${uses || []} feeds=${feeds} go=${go} onClose=${() => setSheet(null)} />
    <${WalletPersonSheet} open=${personSheet} recipient=${recipient} go=${go} onClose=${() => setPersonSheet(false)} />
  </section></div>`;
}

// The sheet "Add to a Person: {name}" of a payee with no person. It changes
// no feed. One request makes a new person with the wallet. The sheet
// starts on the person that matches the payee. With no person, it starts on
// "A new person" and has no menu "Person" (ADR 0272 item 9).
function WalletPersonSheet({ open, recipient, go, onClose }) {
  const ref = useSheet(open);
  const [held, hold] = useHold(ref);
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="wallet-person-title" onClose=${onClose}>
    ${open && html`<${WalletPersonForm} recipient=${recipient} go=${go} held=${held} hold=${hold} onCancel=${() => ref.current.close()} />`}
  </dialog>`;
}

function WalletPersonForm({ recipient, go, held, hold, onCancel }) {
  const title = recipientLabel(recipient);
  const [state, setState] = useState(null);
  const [people, setPeople] = useState(null);
  const { busy, error, run } = useAction();
  useEffect(() => { run(async () => {
    const foundPeople = await api('/people');
    let match = null;
    if (foundPeople.length > 0) {
      match = await api(`/people/match?name=${encodeURIComponent(title)}`);
    }
    setPeople(foundPeople);
    setState(walletToPersonStart(title, foundPeople, match?.person_id));
  }); }, []);
  const submit = () => run(() => hold(async () => {
    let id = Number(state.personId);
    const wallet = walletBodyOf(recipient);
    if (state.personId === NEW_PERSON) id = (await api('/people', { method: 'POST', body: addPersonWithWalletBody(state.name, wallet) })).id;
    else await api(`/people/${id}/wallets`, { method: 'POST', body: wallet });
    go({ name: 'person', id });
  }));
  const row = recipientRow(recipient);
  return html`<header>
      <h2 id="wallet-person-title">${addToTitle(title)}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('peoplepages-close')} disabled=${held} onClick=${onCancel}>✕</button>
    </header>
    <div class="body">
      ${state && html`<div class="group rows">${state.showPerson && html`<${ChoiceSelect} id="wallet-person" label=${t('peoplepages-person')} value=${state.personId} placeholder=${t('peoplepages-select-a-person')}
          options=${checkSheetChoices(people || [])} onChange=${(personId) => setState({ ...state, personId })} />`}
        ${state.personId === NEW_PERSON && html`<${Field} id="wallet-person-name" label=${t('peoplepages-name')} required mark=${!!state.showPerson} value=${state.name}
          onInput=${(e) => setState({ ...state, name: e.target.value })} />`}</div>
      `}
      <div class="group rows">${row.lines.map((line, i) => html`<div class="link-row static" key=${i}><span class="text">
        <span class="label">${line}</span>${i === 0 && html`<span class="summary">${row.count}</span>`}</span></div>`)}</div>
      ${state && html`<p class="hint">${walletToPersonHint()}</p>`}
      <${ErrorNotice} error=${error} />
    </div>
    <footer>
      <button class="button" type="button" disabled=${held} onClick=${onCancel}>${t('peoplepages-cancel')}</button>
      <button class="button primary" type="button" disabled=${busy || !state || !walletToPersonReady(state)} onClick=${submit}>${busy ? t('peoplepages-working') : state ? walletToPersonLabel(state) : t('peoplepages-loading')}</button>
    </footer>`;
}
