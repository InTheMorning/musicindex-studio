// The value editor (task 012): the payment recipients of the album and of
// each track. The editor does not change a value time split.
import { html, useState, useEffect, useRef } from './vendor/htm-preact-standalone.module.js';
import { TextField, set, setAt, withCids, startOpen, openOnce, useSheet } from './editor.js';
import { songPaymentCount, CONFIRMS } from './confirms.js';
import { percentText, lookupHint, WALLET_TYPES, ADDRESS_HINTS, addressField, takeOtherType, addressProblem, customKeyHint, percentages, feeLine, isFee, shares, shareParts, partDetail, splitOrder, recipientFields, recipientFromFields, setPercent, startSplits, copyRecipientNote } from './recipients.js';
import { recipientPickRows, recipientChoices, recipientIdentity, personKeys, memberText, addRecipientsLabel, trackHeading, recipientAddressMenu } from './people.js';
import { PickerLayout, PickFillRow, FindOneSheet, PickFold, SearchResults, TakenTag, useFieldList } from './pickers.js';
import { PersonArt, TypePanel, UseTypeButton, useLookup } from './peoplepages.js';
import { AddressRow } from './addressrow.js';
import { api, askConfirm, Field, ErrorNotice, useAction, useHold, CopyButton, Icon, SubmitButton } from './app.js';
import { onListKey } from './listkeys.js';
import { shortKey } from './nostrkey.js';
import { t } from './text.js';


// ---- Share bars ----
// One hue: the accent. A meter shows one recipient against 100 %, on a pale
// track of the same hue. A stack shows all recipients as parts of the whole,
// with a 2 px gap between parts. A fee part has stripes, and the "Other" part
// is gray. A legend after the stack names the parts, and each part shows its
// label on hover.

function Meter({ percent }) {
  const width = percent === null ? 0 : Math.min(100, Math.max(0, percent));
  return html`<span class="share-meter" aria-hidden="true"><span style=${{ width: `${width}%` }}></span></span>`;
}

// A short name for the legend: a Lightning address shows its user part.
const shortName = (name) => (name.includes('@') ? name.split('@')[0] : name);

// The stacked bar and its legend. A segment takes the focus from the
// keyboard, unless the bar is inside a button (`focusable` false).
export function ShareStack({ recipients, focusable = true }) {
  const { all, shown, legend } = shareParts(recipients);
  if (shown.length === 0) return null;
  const part = (p) => ({ name: p.name, percent: percentText(p.percent) });
  const label = all.map((p) => (p.fee ? t('values-part-fee', part(p)) : t('values-part', part(p)))).join(', ');
  const tip = (p) => (p.other ? p.members.map(partDetail).join(', ') : partDetail(p));
  return html`<span class="share-preview">
    <span class="share-stack" role="group" aria-label=${t('values-shares-list', { list: label })}>
      ${shown.map((p) => html`<span class=${p.other ? 'other' : p.fee ? 'fee' : ''} style=${{ flexGrow: p.percent }}
        data-tip=${tip(p)} tabindex=${focusable ? '0' : null} role="img" aria-label=${tip(p)}></span>`)}
    </span>
    <span class="share-legend" aria-hidden="true">
      ${legend.map((p, i) => html`${i > 0 ? ' · ' : ''}<span class="part">${p.more ? t('values-more', { count: p.more, percent: percentText(p.percent) }) : t('values-part', { name: shortName(p.name), percent: percentText(p.percent) })}</span>`)}
    </span>
  </span>`;
}

// A copy of entries with no key and no client ID, so that the core adds them
// as new entries (ADR 0022 item 3).
function fresh(value) {
  return JSON.parse(JSON.stringify(value, (name, v) => (name === 'key' || name === '_cid' ? undefined : v)));
}

// ---- Recipients ----
// The editor shows the recipients of one payment block for the album and for
// each track. It does not show the payment type or the suggested amount.
// Studio keeps the values of the fields that the editor does not show.

const TYPES = WALLET_TYPES.map((type) => ({ value: type[0],
  get label() { return type[1]; },
  get hint() { return ADDRESS_HINTS[type[0]]; } }));

// One load of `GET /recipients` for the page. Each `Recipients` shares it. The
// map goes from the lowercase address to its keysend lookup. A failed load
// gives an empty map, and the editor makes no lookup (ADR 0207).
let recipientsPromise = null;
function loadRecipients() {
  if (!recipientsPromise) recipientsPromise = api('/recipients').catch(() => []);
  return recipientsPromise;
}
function loadLookups() {
  return loadRecipients().then((list) => {
    const map = new Map();
    for (const entry of list || []) {
      for (const m of entry.addresses || []) {
        if (m.address) map.set(m.address.toLowerCase(), m.lookup || null);
      }
    }
    return map;
  });
}

function Choice({ id, label, value, options, onChange }) {
  const known = options.some((o) => o.value === value);
  return html`<div class="field">
    <label for=${id}>${label}</label>
    <div class="field-body">
      <select id=${id} value=${value || ''} onChange=${(e) => onChange(e.target.value || null)}>
        ${!value && html`<option value="">${t('values-not-set')}</option>`}
        ${value && !known && html`<option value=${value}>${value}</option>`}
        ${options.map((o) => html`<option value=${o.value}>${o.label}</option>`)}
      </select>
    </div>
  </div>`;
}

// The address row of one recipient, with its menu (ADR 0207 item 60).
function RecipientAddressActions({ recipient, onChange }) {
  const [inPeople, setInPeople] = useState(null);
  const { error, run } = useAction();
  useEffect(() => {
    let live = true;
    loadRecipients().then((list) => { if (live) setInPeople(personKeys(list).has(recipientIdentity(recipient))); });
    return () => { live = false; };
  }, [recipient.address, recipient.custom_key, recipient.custom_value]);
  const menuRecipient = { ...recipient, inPeople };
  const items = recipientAddressMenu(menuRecipient);
  const select = (entry) => {
    if (entry.action === 'change') onChange();
    else if (entry.action === 'copy' && navigator.clipboard) navigator.clipboard.writeText(recipient.address).catch(() => {});
    else if (entry.action === 'save') run(async () => {
      await api('/recipients/saved', { method: 'POST', body: {
        name: recipient.name, recipient_type: recipient.recipient_type, address: recipient.address,
        custom_key: recipient.custom_key, custom_value: recipient.custom_value,
      } });
      recipientsPromise = null;
      setInPeople(true);
    });
  };
  return html`<${ErrorNotice} error=${error} /><${AddressRow} member=${recipient}
    menuItems=${items} Icon=${Icon} CopyButtonComponent=${CopyButton} menuLabel=${recipient.address || recipient.name ? t('values-actions-for', { name: recipient.address || recipient.name }) : t('values-actions-for-recipient')} onSelect=${select} />`;
}

// Recipients returns its rows with no wrapper div, so that each recipient
// and the add row sit as direct rows of the group, each with the group's
// own inset separator (review of task 014c, defect 3). The rows form two
// groups: "Recipients", then "Fees" (musicindex ADR 0082 R-ROUTES-3 item 2). A recipient with
// a fee (`isFee`) is in "Fees". The screen sorts each group by split (ADR 0144).
function Recipients({ id, recipients, defaultType, onChange, openAdd = false, onAddOpened, onEmptyClose, wrongAddresses = new Set() }) {
  const percent = percentages(recipients).map((value, i) => (shares(recipients[i]) === null ? null : value));
  // The sheet of a new recipient or of one address: null when closed, else
  // `{ cid }` with the `_cid` of the row to change, or `{}` for a new row.
  const [sheet, setSheet] = useState(null);
  const [copying, setCopying] = useState(false);
  const [current, setCurrent] = useState(0);
  const [expandedRows, setExpandedRows] = useState({});
  // The split mode of each open row, by `_cid`: "shares" or "percent". Studio
  // does not keep it, and the feed always holds shares (ADR 0223 item 1).
  const [splitModes, setSplitModes] = useState({});
  const [percentDrafts, setPercentDrafts] = useState({});
  const [percentErrors, setPercentErrors] = useState({});
  const preserveEmpty = useRef(false);
  useEffect(() => {
    if (openAdd) { setSheet({}); onAddOpened?.(); }
  }, [openAdd]);
  const blank = { name: null, recipient_type: defaultType, address: null, split: '', custom_key: null, custom_value: null, fee: null };
  const changing = sheet && recipients.find((r) => r._cid === sheet.cid);
  const save = (values) => {
    if (changing) {
      onChange(recipients.map((r) => (r._cid === changing._cid ? { ...r, ...values } : r)));
    } else {
      const added = withCids(startSplits(recipients, [{ ...blank, ...values }]))[0];
      startOpen.add(added._cid);
      onChange([...recipients, added]);
    }
  };
  const addCopied = (added) => {
    onChange([...recipients, ...startSplits(recipients, added)]);
    setCopying(false);
  };
  // The rows stay where they are while the focus is in a row. They sort when
  // the focus leaves it, and when a row comes or goes (ADR 0144 item 4). The
  // delay lets a click finish before the row under the pointer moves.
  const [sortAt, setSortAt] = useState(0);
  const order = useRef({ at: -1, cids: [] });
  const same = order.current.cids.length === recipients.length && recipients.every((r) => order.current.cids.includes(r._cid));
  if (order.current.at !== sortAt || !same) {
    const cids = splitOrder(recipients).map((i) => recipients[i]._cid);
    // The group of a row also changes only at a sort, so that the check box
    // Fee does not move its own row (ADR 0144 item 4).
    const fees = new Set(recipients.filter(isFee).map((r) => r._cid));
    order.current = { at: sortAt, cids, fees };
  }
  let rowIndex = 0;
  const row = (r, i) => {
      const listIndex = rowIndex++;
      const currentIndex = Math.min(current, Math.max(0, recipients.length - 1));
      const change = (name) => (value) => onChange(setAt(recipients, i, set(r, name, value)));
      const rid = `${id}-r-${r._cid}`;
      const mode = splitModes[r._cid] || 'shares';
      const splitPercent = percent[i] === null ? '' : String(Math.round(percent[i]));
      const percentValue = percentDrafts[r._cid] ?? splitPercent;
      const commitPercent = (event) => {
        if (mode !== 'percent' || (recipients.length === 1 && shares(r) !== null)) return;
        const value = event.currentTarget.value;
        if (!/^([1-9]|[1-9][0-9])$/.test(value)) {
          setPercentErrors((errors) => ({ ...errors, [r._cid]: t('values-type-a-whole-number-from') }));
          return;
        }
        const updated = setPercent(recipients, i, Number(value));
        if (!updated) {
          setPercentErrors((errors) => ({ ...errors, [r._cid]: t('values-type-a-whole-number-from') }));
          return;
        }
        setPercentErrors((errors) => ({ ...errors, [r._cid]: null }));
        setPercentDrafts((drafts) => ({ ...drafts, [r._cid]: null }));
        onChange(updated);
      };
      const open = Boolean(expandedRows[r._cid]);
      const openRef = openOnce(r._cid);
      const setOpenRow = (element) => {
        openRef(element);
        // The same object for no change, or each new ref would render again.
        if (element && element.open) setExpandedRows((rows) => (rows[r._cid] ? rows : { ...rows, [r._cid]: true }));
      };
      return html`<details class="recipient" name=${`${id}-recipients`} key=${r._cid} ref=${setOpenRow} open=${open}
        onToggle=${(event) => { const now = event.currentTarget.open; setExpandedRows((rows) => (Boolean(rows[r._cid]) === now ? rows : { ...rows, [r._cid]: now })); }}
        onfocusin=${() => setCurrent(listIndex)} onKeyDown=${(event) => onListKey(event, currentIndex, setCurrent)}
        onfocusout=${(e) => { if (!e.currentTarget.contains(e.relatedTarget)) setTimeout(() => setSortAt((n) => n + 1), 200); }}>
        <summary data-list-row="true" tabindex=${currentIndex === listIndex ? 0 : -1} aria-expanded=${String(open)}>
          <span class="title-cell"><span class="title">${r.name || r.address || t('values-new-recipient')}</span>
            ${r.address && wrongAddresses.has(r.address) && html`<span class="state-mark warning" role="img" aria-label=${t('values-wrong-address-type')} title=${t('values-wrong-address-type')}><${Icon} name="alert" /></span>`}</span>
          <${Meter} percent=${percent[i]} />
          <span class="share">${isFee(r) ? t('values-percent-fee', { percent: percentText(percent[i]) }) : percentText(percent[i])}</span>
          <span class="mono address" title=${r.address || null}>${r.address ? (r.recipient_type === 'lnaddress' ? r.address : shortKey(r.address)) : t('values-no-address')}</span>
        </summary>
        <div class="form">
        <div class="field">
          <label for=${`${rid}-split`}>${t('values-split')}</label>
          <div class="field-body">
            <span class="hint" id=${`${rid}-split-hint`}>${t('values-a-recipient-gets-its-shares')}</span>
            <div class="inline split-input">
              <input id=${`${rid}-split`} inputmode="numeric" value=${mode === 'percent' ? percentValue : r.split ?? ''}
                aria-describedby=${`${rid}-split-hint`} aria-invalid=${percentErrors[r._cid] ? 'true' : undefined}
                readOnly=${mode === 'percent' && recipients.length === 1 && shares(r) !== null}
                onInput=${(e) => { if (mode === 'percent') setPercentDrafts((drafts) => ({ ...drafts, [r._cid]: e.target.value })); else change('split')(e.target.value); }}
                onChange=${commitPercent} onKeyDown=${(e) => { if (e.key === 'Enter') { e.preventDefault(); e.currentTarget.blur(); } }} />
              <label class="visually-hidden" for=${`${rid}-split-mode`}>${t('values-split-as')}</label>
              <select id=${`${rid}-split-mode`} value=${mode} onChange=${(e) => { setSplitModes((modes) => ({ ...modes, [r._cid]: e.target.value })); setPercentDrafts((drafts) => ({ ...drafts, [r._cid]: null })); setPercentErrors((errors) => ({ ...errors, [r._cid]: null })); }}>
                <option value="shares">${t('values-shares-2')}</option><option value="percent">${t('values-percent')}</option>
              </select>
            </div>
            ${percentErrors[r._cid] && html`<span class="field-error">${percentErrors[r._cid]}</span>`}
            ${shares(r) === null ? html`<span class="field-error">${t('values-give-a-split')}</span>`
              : recipients.length === 1 ? html`<span class="hint">${t('values-one-recipient-gets-each-payment')}</span>`
                : mode === 'shares' ? html`<span class="hint">${t('values-of-this-block', { percent: percentText(percent[i]) })}</span>`
                  : html`<span class="hint">${t('values-shares-of', { shares: String(shares(r)), total: String(recipients.reduce((sum, item) => sum + (shares(item) ?? 0), 0)) })}</span>`}
          </div>
        </div>
        <label class="check"><input type="checkbox" checked=${isFee(r)}
          onChange=${(e) => change('fee')(e.target.checked ? 'true' : null)} />
          ${t('values-fee')}</label>
        <${RecipientAddressActions} recipient=${r} onChange=${() => setSheet({ cid: r._cid })} />
        <div class="actions"><button class="button destructive" type="button"
          aria-label=${r.name || r.address ? t('values-remove-name', { name: r.name || r.address }) : t('values-remove-this-recipient')} onClick=${() => onChange(recipients.filter((_, k) => k !== i))}>${t('values-remove')}</button></div>
        </div>
      </details>`;
  };
  // A group holds the rows of one kind. Each row keeps its index in the list.
  const ofGroup = (fee) => order.current.cids.map((cid) => {
    const i = recipients.findIndex((r) => r._cid === cid);
    return i >= 0 && order.current.fees.has(cid) === fee ? row(recipients[i], i) : null;
  }).filter(Boolean);
  const recipientRows = ofGroup(false);
  const feeRows = ofGroup(true);
  // One keyed list, so that a row that changes group keeps its element and its
  // open state. "Add a recipient" comes after the fees (operator choice in the
  // rc.27 human check, finding 11).
  const list = [
    html`<h3 class="value-group" key="group-recipients">${t('values-recipients')}</h3>`,
    ...recipientRows,
    recipientRows.length === 0 && !recipients.some((r) => !isFee(r)) && html`<p class="hint" key="no-recipients">${t('values-no-recipients')}</p>`,
    html`<h3 class="value-group" key="group-fees">${t('values-fees')}</h3>`,
    ...feeRows,
    feeRows.length === 0 && !recipients.some(isFee) && html`<p class="hint" key="no-fees">${t('values-no-fees')}</p>`,
    feeLine(recipients) && html`<p class="hint" key="fee-line">${feeLine(recipients)}</p>`,
    html`<button class="link-row add" type="button" key="add" onClick=${() => setSheet({})}><span class="num">+</span><span class="title">${t('values-add-a-recipient')}</span></button>`,
  ].filter(Boolean);
  return html`${list}
    <${RecipientSheet} open=${sheet !== null} recipient=${changing || null} recipients=${recipients}
      onSave=${save} onCopy=${() => { preserveEmpty.current = true; setSheet(null); setCopying(true); }} onClose=${() => {
        setSheet(null);
        if (preserveEmpty.current) preserveEmpty.current = false;
        else if (recipients.length === 0) onEmptyClose?.();
      }} />
    <${PickerSheet} open=${copying} recipients=${recipients} onAdd=${addCopied} onClose=${() => {
      setCopying(false);
      if (recipients.length === 0) onEmptyClose?.();
    }} />`;
}

// The sheet "Add a Recipient", or "Change the Address" of a row (ADR 0144). It
// has the layout of each sheet that adds a value (ADR 0145).
function RecipientSheet({ open, recipient, recipients, onSave, onCopy, onClose }) {
  const ref = useSheet(open);
  const [held, hold] = useHold(ref);
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="recipient-title" onClose=${onClose}>
    ${open && html`<${RecipientForm} key=${recipient ? recipient._cid : 'new'} recipient=${recipient}
      recipients=${recipients} held=${held} hold=${hold} onSave=${(values) => { onSave(values); ref.current.close(); }} onCopy=${onCopy} onCancel=${() => ref.current.close()} />`}
  </dialog>`;
}

function RecipientForm({ recipient, recipients, held, hold, onSave, onCopy, onCancel }) {
  const [fields, setFields] = useState(() => recipientFields(recipient || { recipient_type: 'lnaddress' }));
  const [list, setList] = useState(null);
  const [lookups, setLookups] = useState(null);
  const [finding, setFinding] = useState(false);
  const loading = useAction();
  useEffect(() => {
    loadLookups().then(setLookups);
    loading.run(async () => {
      const [people, known] = await Promise.all([api('/people'), api('/recipients')]);
      setList(recipientPickRows(people, known));
    });
  }, []);
  const set = (name) => (value) => setFields((current) => ({ ...current, [name]: value ?? '' }));
  const type = TYPES.find((entry) => entry.value === fields.recipient_type);
  const addressId = addressField(fields.recipient_type);
  const address = String(fields[addressId] ?? '').trim();
  const problem = address === '' ? null : addressProblem(fields.recipient_type, address);
  const others = new Set(recipients.filter((r) => r !== recipient).map(identityOf));
  const values = recipientFromFields(fields);
  const taken = address !== '' && others.has(identityOf(values));
  const pickRow = (r) => {
    const rowKey = recipientIdentity(r.recipient);
    const used = others.has(rowKey);
    return html`<${PickFillRow} key=${rowKey} title=${r.name} line=${r.line} taken=${used}
      lead=${r.person && html`<${PersonArt} person=${r.person} />`}
      selected=${rowKey === recipientIdentity(values)}
      after=${!r.person && html`<${SaveRecipientButton} recipient=${r.recipient} hold=${hold} />`}
      onSelect=${() => setFields((current) => ({ ...current, ...recipientFields(r.recipient) }))} />`;
  };
  return html`<header>
      <h2 id="recipient-title">${recipient ? t('values-change-the-address') : t('values-add-a-recipient-2')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('values-close')} disabled=${held} onClick=${onCancel}>✕</button>
    </header>
    <${PickerLayout} id="recipient-form" onSubmit=${(e) => { e.preventDefault(); if (!held && address !== '' && String(fields.name ?? '').trim() !== '' && !taken && !problem) onSave(values); }}
      fields=${html`<div class="group rows">
        <${Choice} id="recipient-type" label=${t('values-type')} value=${fields.recipient_type} options=${TYPES} onChange=${set('recipient_type')} />
        <${TypePanel} type=${fields.recipient_type} />
        <${TextField} id="recipient-address" label=${fields.recipient_type === 'lnaddress' ? t('values-lnurl-address') : t('values-node-address')} required
          hint=${fields.recipient_type === 'lnaddress' && address && lookups && lookups.get(address.toLowerCase()) === 'none'
            ? lookupHint(address) : type ? type.hint : ''}
          error=${problem ? problem.reason : null} value=${fields[addressId] ?? ''} onChange=${set(addressId)}>
          <${UseTypeButton} problem=${problem} onUse=${(next) => setFields((current) => takeOtherType(current, 'recipient_type', next))} /></${TextField}>
        <${TextField} id="recipient-name" label=${t('values-name')} required value=${fields.name} onChange=${set('name')} />
        ${fields.recipient_type !== 'lnaddress' && html`
          <${TextField} id="recipient-key" label=${t('values-custom-key-optional')} hint=${customKeyHint()} value=${fields.custom_key} onChange=${set('custom_key')} />
          <${TextField} id="recipient-account" label=${t('values-account-optional')} hint=${t('values-the-account-on-that-node')} value=${fields.custom_value} onChange=${set('custom_value')} />`}
      </div>${taken && html`<p class="field-error">${t('values-this-address-is-already-in')}</p>`}`}
      notice=${html`<${ErrorNotice} error=${loading.error} />
        ${list === null && !loading.error && html`<p class="hint" role="status">${t('values-loading-your-people')}</p>`}`}
      musicindex=${recipient
        ? { title: t('values-fill-from-a-feed'), summary: t('values-fill-the-form-from-a-feed'), onOpen: () => setFinding(true) }
        : { title: t('values-copy-from-a-feed'), summary: t('values-select-many-recipients'), disabled: held, onOpen: onCopy }}
      lists=${list === null ? [] : [{ title: t('values-your-people'), rows: list.people.map(pickRow) }, { title: t('values-payees-with-no-person'), rows: list.payees.map(pickRow) }]} />
    <footer><${SubmitButton} off=${held || address === '' || !String(fields.name ?? '').trim() || taken || !!problem} form="recipient-form">${recipient ? t('values-use-this-address') : t('values-add-the-recipient')}<//></footer>
    <${FindOneSheet} open=${finding} title=${t('values-fill-this-recipient-from-a')} start=${fields.name} choices=${recipientChoices} empty=${t('values-this-feed-has-no-payment')}
      onPick=${(route) => setFields((current) => ({ ...current, ...recipientFields(route) }))} onClose=${() => setFinding(false)} />`;
}

// ---- Save a recipient (task 013c, ADR 0207 item 5) ----

// The button of an open recipient that saves it to the user's list. It
// shows "Saved" for 2 seconds after the save.
function SaveRecipientButton({ recipient, hold }) {
  const { busy, error, run } = useAction();
  const [saved, setSaved] = useState(false);
  // A recipient of a person needs no add. `null` while the list loads.
  const [inPeople, setInPeople] = useState(null);
  useEffect(() => {
    let live = true;
    loadRecipients().then((list) => { if (live) setInPeople(personKeys(list).has(recipientIdentity(recipient))); });
    return () => { live = false; };
  }, [recipient.address, recipient.custom_key, recipient.custom_value]);
  const save = () => run(() => hold(async () => {
    await api('/recipients/saved', {
      method: 'POST',
      body: {
        name: recipient.name,
        recipient_type: recipient.recipient_type,
        address: recipient.address,
        custom_key: recipient.custom_key,
        custom_value: recipient.custom_value,
      },
    });
    setSaved(true);
    // The next load of the list has the new person.
    recipientsPromise = null;
    setTimeout(() => { setSaved(false); setInPeople(true); }, 2000);
  }));
  // Only a recipient with an address that no person holds can be added (ADR 0144 item 3).
  if (!recipient.address || (inPeople !== false && !saved)) return null;
  return html`<${ErrorNotice} error=${error} />
    <div class="actions">
      <button class="button action" type="button" disabled=${busy} onClick=${save}>
        ${saved ? t('values-added') : busy ? t('values-adding') : t('values-add-to-people')}</button>
    </div>`;
}

// ---- The recipient picker (task 013c, ADR 0207) ----
// The picker adds recipients from the user's list and from musicindex. It
// only adds a recipient. It does not remove or replace a recipient of the
// editor (ADR 0207 invariant).

// The identity of a recipient: its address, its custom key and its custom
// value (ADR 0207 item 3). Two rows with the same identity are the same
// recipient, even with a different name.
const identityOf = recipientIdentity;

// One row of the sheet "Copy from a Feed": a check box, the name, the line of
// the address and the share in the source. A row that the list has already
// has no check box (ADR 0145 item 10, ADR 0146 item 3).
function PickRow({ name, line, share, note, checked, taken, onToggle }) {
  return html`<div class=${taken ? 'link-row pick-row pick-taken' : 'link-row pick-row'}>
    ${taken ? html`<span class="pick-box"></span>` : html`<label class="pick-box"><input type="checkbox" checked=${checked}
      aria-label=${name} onChange=${onToggle} /></label>`}
    <span class="text"><span class="pick-name"><span class="title">${name}</span>${taken && html`<${TakenTag} />`}</span><span class="sub">${line}</span>
      ${note && html`<span class="sub">${note}</span>`}</span>
    ${share && html`<span class="summary">${share}</span>`}
  </div>`;
}

// The rows of the recipients of one feed or track, with the share of each in
// that source (ADR 0145 item 11).
function copyRows(recipients, taken, selected, toggle, from) {
  const percent = percentages(recipients);
  return recipients.map((r, i) => {
    const key = identityOf(r);
    return html`<${PickRow} key=${key} name=${r.name || r.address || t('values-recipient')} line=${memberText(r)}
      share=${isFee(r) ? t('values-percent-fee', { percent: percentText(percent[i]) }) : percentText(percent[i])}
      checked=${selected.has(key)} taken=${taken.has(key)} onToggle=${() => toggle(r, from)} />`;
  });
}

// The sheet that copies many recipients of a feed on musicindex (ADR 0207
// items 5 to 7, ADR 0030, ADR 0145 items 9 to 13).
function PickerSheet({ open, recipients, onAdd, onClose }) {
  const ref = useSheet(open);
  const taken = new Set(recipients.map(identityOf));

  // ---- From musicindex ----
  const [query, setQuery] = useState('');
  const [view, setView] = useState('hits'); // 'hits', 'feed' or 'track'
  const [feedData, setFeedData] = useState(null);
  const [trackData, setTrackData] = useState(null);
  const [indexSelected, setIndexSelected] = useState(new Map());
  const [indexBusy, setIndexBusy] = useState(false);
  const [indexError, setIndexError] = useState(null);
  const indexRequest = useRef(0);
  const clearIndex = () => {
    indexRequest.current += 1;
    setIndexBusy(false);
    setIndexError(null);
  };
  const readIndex = async (load, show) => {
    const request = ++indexRequest.current;
    const current = () => ref.current?.open && request === indexRequest.current;
    setIndexBusy(true);
    setIndexError(null);
    try {
      const data = await load();
      if (!current()) return;
      show(data);
      setMoved((n) => n + 1);
    } catch (error) {
      if (current()) setIndexError(error);
    } finally {
      if (current()) setIndexBusy(false);
    }
  };
  const openFeed = (guid) => readIndex(
    () => api(`/musicindex/feeds/${encodeURIComponent(guid)}/recipients`),
    (data) => { setFeedData({ guid, ...data }); setView('feed'); },
  );
  const openTrack = (trackGuid) => readIndex(
    () => api(`/musicindex/feeds/${encodeURIComponent(feedData.guid)}/tracks/${encodeURIComponent(trackGuid)}/recipients`),
    (data) => { setTrackData({ trackGuid, ...data }); setView('track'); },
  );
  const backToHits = () => { clearIndex(); setFeedData(null); setView('hits'); setMoved((n) => n + 1); };
  const backToFeed = () => { setTrackData(null); setView('feed'); setMoved((n) => n + 1); };
  // After each move between the hits, a feed and a track, the sheet scrolls to
  // its top. The user then sees the page that opened.
  const [moved, setMoved] = useState(0);
  const fields = useFieldList({ id: 'picker-search', value: query, setValue: (text) => {
    clearIndex();
    setQuery(text);
    if (view !== 'hits') { setView('hits'); setMoved((n) => n + 1); }
  } });
  const search = useLookup(fields.query, '/musicindex/search');
  const bodyRef = useRef(null);
  useEffect(() => {
    if (moved > 0 && bodyRef.current) bodyRef.current.scrollTop = 0;
  }, [moved]);
  // The list of the selections opens from a handle in the footer, so that
  // it does not move the parts of the sheet.
  const [showSelected, setShowSelected] = useState(false);
  // Each musicindex selection keeps the name of its feed or track, so that
  // the Selected part can show it after the user goes to a different page.
  const toggleIndex = (r, from) => setIndexSelected((selected) => {
    const key = identityOf(r);
    const next = new Map(selected);
    if (next.has(key)) next.delete(key); else next.set(key, { recipient: r, from });
    return next;
  });
  const feedName = feedData ? feedData.title || t('values-feed') : '';
  const trackName = trackData ? trackData.title || t('values-track') : '';
  // A single has one track with the name of its feed. Show that name one time.
  const trackPlace = trackName === feedName ? trackName : `${trackName} · ${feedName}`;

  // The sheet starts fresh each time that it opens.
  useEffect(() => {
    if (!open) return;
    clearIndex();
    setShowSelected(false);
    setMoved(0);
    setQuery('');
    setView('hits');
    setFeedData(null);
    setTrackData(null);
    setIndexSelected(new Map());
  }, [open]);

  const total = indexSelected.size;
  const selectedRows = [
    ...[...indexSelected].map(([key, entry]) => ({ key, recipient: entry.recipient, from: entry.from,
      clear: () => toggleIndex(entry.recipient) })),
  ];
  const add = () => {
    const combined = new Map();
    // An imported recipient keeps its fee mark but gets no split. The user
    // gives each new recipient its split (ADR 0030).
    for (const [key, { recipient: { provider, ...recipient } }] of indexSelected) combined.set(key, { ...recipient, split: '' });
    onAdd(withCids(fresh([...combined.values()])));
  };

  return html`<dialog ref=${ref} class="sheet search-sheet" aria-labelledby="picker-title" onClose=${() => { indexRequest.current += 1; onClose(); }}>
    <header>
      <h2 id="picker-title">${t('values-copy-from-a-feed-on')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('values-close')} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <div class="body" ref=${bodyRef}>
      <section class="page-section pinned-form"><div class="group rows">
        <${Field} id="picker-search" label=${t('values-name')} type="search" value=${query} placeholder=${t('values-artist-or-feed-name')}
          ...${fields.input}>${fields.list}<//>
      </div></section>
      <${ErrorNotice} error=${indexError} />
      ${view === 'hits' && html`<${SearchResults} query=${fields.query} search=${search} listOpen=${fields.open} disabled=${indexBusy} onPick=${(row) => openFeed(row.feed_guid)} />`}
      ${view === 'feed' && feedData && html`<div class="group rows">
          <button class="link-row" type="button" onClick=${backToHits}>
            <span class="go" aria-hidden="true">‹</span><span class="title">${t('values-search-results')}</span></button>
        </div>
        <${PickFold} title=${t('values-tracks')} rows=${feedData.tracks.map((track) => html`<button class="link-row" type="button" key=${track.track_guid} disabled=${indexBusy}
          onClick=${() => openTrack(track.track_guid)}>
          <span class="title">${track.title}</span><span class="go" aria-hidden="true">›</span>
        </button>`)} />
        <section class="page-section"><h2>${feedName}</h2>
          ${feedData.recipients.length === 0 && html`<p class="hint">${t('values-this-feed-has-no-recipients')}</p>`}
          ${feedData.recipients.length > 0 && html`<div class="group rows">${copyRows(feedData.recipients, taken, indexSelected, toggleIndex, feedName)}</div>`}
          <p class="hint">${copyRecipientNote()}</p></section>`}
      ${view === 'track' && trackData && html`<div class="group rows">
          <button class="link-row" type="button" onClick=${backToFeed}>
            <span class="go" aria-hidden="true">‹</span><span class="title">${feedName}</span></button>
        </div>
        <section class="page-section"><h2>${trackHeading(trackName, feedName)}</h2>
          ${trackData.recipients.length === 0 && html`<p class="hint">${t('values-this-track-has-no-recipients')}</p>`}
          ${trackData.recipients.length > 0 && html`<div class="group rows">${copyRows(trackData.recipients, taken, indexSelected, toggleIndex, trackPlace)}</div>`}
          <p class="hint">${copyRecipientNote()}</p></section>`}
    </div>
    <footer class="pick-footer">
      ${showSelected && selectedRows.length > 0 && html`<div class="group rows pick-selected" id="picker-selected">
        ${selectedRows.map((row) => html`<${PickRow} key=${`s-${row.key}`}
          name=${row.recipient.name || row.recipient.address || t('values-recipient')} line=${memberText(row.recipient)}
          note=${row.from} checked=${true} taken=${false} onToggle=${row.clear} />`)}
      </div>`}
      <div class="pick-footer-row">
        ${total > 0 && html`<button class="button" type="button"
          aria-expanded=${showSelected ? 'true' : 'false'} aria-controls="picker-selected"
          onClick=${() => setShowSelected(!showSelected)}>
          ${t('values-selected', { count: total })} <span class="pick-arrow" aria-hidden="true">${showSelected ? '▼' : '▲'}</span></button>`}
        <span class="spacer"></span>
        <button class="button" type="button" onClick=${() => ref.current.close()}>${t('values-cancel')}</button>
        <button class="button primary" type="button" disabled=${total === 0} onClick=${add}>
          ${addRecipientsLabel(total)}</button>
      </div>
    </footer>
  </dialog>`;
}

// ---- Payment blocks ----

const BLANK_BLOCK = { value_type: 'lightning', method: 'keysend', suggested: null, recipients: [], time_splits: [] };

// The recipients of the first payment block. The editor does not show the
// method of the block: an existing block keeps its method, and a new block
// gets keysend or the method of the album block. Studio keeps each other
// block, and each value time split, with no change.
// No wrapper: Recipients already returns its rows with no wrapper, and the
// hints here join them as direct rows of the group (review of task 014c,
// defect 2 and 3).
function Payments({ id, blocks, onChange, openAdd = false, onAddOpened, onEmptyClose, wrongAddresses }) {
  const block = blocks[0];
  const change = (name) => (value) => onChange(setAt(blocks, 0, set(block, name, value)));
  const splits = block.time_splits.length;
  return html`<${Recipients} id=${id} recipients=${block.recipients}
      defaultType=${block.method === 'lnaddress' ? 'lnaddress' : 'node'} onChange=${change('recipients')}
      openAdd=${openAdd} onAddOpened=${onAddOpened} onEmptyClose=${onEmptyClose} wrongAddresses=${wrongAddresses} />
    ${splits > 0 && html`<p class="hint">${t('values-value-time-splits', { count: splits })}</p>`}
    ${blocks.length > 1 && html`<p class="hint">${t('values-more-payment-blocks', { count: blocks.length - 1 })}</p>`}`;
}

// The Payments page of an album or a publisher feed: a section, not a
// disclosure group (ADR 0029 item 9). `editor.js` puts this behind the Value
// routes link row. A publisher feed has no tracks, so it shows no track hint
// (ADR 0075).
export function AlbumPayments({ model, update, openAdd = false, onAddOpened, wrongAddresses, kind = 'track' }) {
  const [adding, setAdding] = useState(false);
  const temporary = useState(() => withCids([BLANK_BLOCK]))[0];
  const onChange = (values) => update((m) => set(m, 'values', values));
  useEffect(() => {
    if (openAdd && model.values.length === 0) setAdding(true);
  }, [openAdd, model.values.length]);
  const showTemporary = model.values.length === 0 && (adding || openAdd);
  const saveTemporary = (values) => { setAdding(false); onChange(values); };
  return html`<section class="page-section">
    <div class="section-head"><h2>${t('values-payments')}</h2>
      ${model.values.length > 0 && html`<${ShareStack} recipients=${model.values[0].recipients} />`}</div>
    <div class="group">
      ${model.items.length > 0 && html`<p class="hint">${t('values-these-recipients-get-the-payments', { kind })}</p>`}
      ${showTemporary
        ? html`<${Payments} id="ch-pay" blocks=${temporary} onChange=${saveTemporary} openAdd=${openAdd || adding} onAddOpened=${onAddOpened} onEmptyClose=${() => setAdding(false)} wrongAddresses=${wrongAddresses} />`
        : model.values.length === 0
        ? html`<p class="hint">${t('values-this-feed-has-no-recipients')}</p>
          <button class="link-row add" type="button"
            onClick=${() => setAdding(true)}><span class="num">+</span><span class="title">${t('values-add-a-recipient')}</span></button>`
        : html`<${Payments} id="ch-pay" blocks=${model.values} onChange=${onChange} openAdd=${openAdd} onAddOpened=${onAddOpened} wrongAddresses=${wrongAddresses} />`}
    </div>
  </section>`;
}

// The recipients of one track, as a section of the track page, not a
// disclosure group (ADR 0029 item 9). They replace the album recipients for
// that track.
// `noun` names the item in the texts: "track", or "show" for a live item.
export function TrackPayments({ id, item, albumBlocks, onChange, noun = 'track', source = 'release', heading = html`<h2>${t('values-payments')}</h2>` }) {
  const blocks = item.values;
  const [adding, setAdding] = useState(false);
  const temporary = useState(() => withCids([BLANK_BLOCK]))[0];
  const shown = blocks.length > 0 ? blocks : albumBlocks;
  const copy = () => {
    if (albumBlocks.length === 0) { setAdding(true); return; }
    onChange(withCids(fresh([albumBlocks[0]]).map((b) => ({ ...b, time_splits: [] }))));
  };
  const saveTemporary = (values) => { setAdding(false); onChange(values); };
  const useAlbum = async () => {
    const count = songPaymentCount(blocks);
    if (await askConfirm(CONFIRMS.removeRecipients(noun, count, source))) onChange([]);
  };
  return html`<section class="page-section">
    <div class="section-head">${heading}
      ${shown.length > 0 && html`<${ShareStack} recipients=${shown[0].recipients} />`}</div>
    <div class="group">
      ${blocks.length === 0 && adding
        ? html`<${Payments} id=${`${id}-pay`} blocks=${temporary} onChange=${saveTemporary} openAdd=${true} onEmptyClose=${() => setAdding(false)} />`
        : blocks.length === 0
        ? html`<p class="hint">${t('values-uses-the-release-recipients', { kind: noun, source })}</p>
          <div class="actions"><button class="button" type="button" onClick=${copy}>
            ${t('values-give-this-track-its-own', { kind: noun })}</button></div>`
        : html`<div class="actions"><button class="button" type="button" onClick=${useAlbum}>${t('values-use-the-release-recipients', { source })}</button></div>
          <p class="hint">${t('values-replace-the-release-recipients', { kind: noun, source })}</p>
          <${Payments} id=${`${id}-pay`} blocks=${blocks} onChange=${onChange} />`}
    </div>
  </section>`;
}
