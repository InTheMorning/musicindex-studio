// Inbox controls use the core routes. No feed rule is in the UI (ADR 0065).
import { html, useState, useEffect, useRef } from './vendor/htm-preact-standalone.module.js';
import { api, Bar, CopyButton, ErrorNotice, Icon, useAction } from './app.js';
import { useSheet, DraftToolbar, OPEN_REVIEW } from './editor.js';
import { useDraft } from './draft.js';
import { PickFold, RowList } from './pickers.js';
import { inboxView, claimLine, acceptSheet, acceptanceBody, reviewFeedCount, reviewLabel, nostrSheet } from './inbox.js';
import { t, tNodes } from './text.js';
import { pageError } from './errors.js';

// The type line of a row. A claim has a hollow dot and the help text of its
// state as the tooltip (ADR 0333 items 6 and 7). A row with no link state
// gives the kind of the other feed only.
function typeLine(link) {
  const line = claimLine(link);
  if (!line) return link.summary ? html`<span class="summary">${link.summary}</span>` : null;
  if (!line.lead && !line.state) return null;
  return html`<span class="summary" title=${line.help} aria-description=${line.help}><span class=${`dot ${line.dot}`} aria-hidden="true"></span>${line.lead}${line.separator}${line.state && html`<span class="state-word">${line.state}</span>`}</span>`;
}

// "Ask to Confirm…" of an outgoing link: the sheet and its calls. The Inbox and
// the artist page use it (ADR 0383 item 73, ADR 0386 item 24). `action` is the
// `useAction` of the page. `onData` gets each new Inbox answer.
export function useAskConfirm(action, onData) {
  const [asking, setAsking] = useState(null);
  const ask = (link) => action.run(async () => {
    const contact = await api('/inbox/contact', { method: 'POST', body: link.key });
    setAsking({ ...contact, key: link.key });
  });
  const record = (way) => action.run(async () => {
    onData(await api('/inbox/requested', { method: 'POST', body: { key: asking.key, way } }));
  });
  const send = async () => {
    onData(await api('/inbox/send', { method: 'POST', body: asking.key }));
    setAsking(null);
  };
  const sheet = asking && html`<${AskConfirmSheet} contact=${asking} onRequested=${record} onSend=${send}
    onClose=${() => setAsking(null)} />`;
  return { ask, sheet };
}

export function InboxPage({ data, error, onData, onRefresh, feeds, connectors, onChanged, go }) {
  const action = useAction();
  const asker = useAskConfirm(action, onData);
  const [accepting, setAccepting] = useState(null);
  const [reviewing, setReviewing] = useState([]);
  const view = inboxView(data);
  const update = (path, link) => action.run(async () => {
    onData(await api(`/inbox/${path}`, { method: 'POST', body: link.key }));
  });
  const outgoingRow = (link, confirmed = false) => html`<div class="link-row static inbox-row" key=${JSON.stringify(link.key)}>
    <span class="text"><span class="label">${link.sentence}</span>${typeLine(link)}
      ${(confirmed || link.asked) && html`<span class="summary">${confirmed ? link.confirmed : link.asked}</span>`}</span>
    ${!confirmed && html`<div class="actions"><button class="button" type="button" disabled=${action.busy} onClick=${() => asker.ask(link)}>${t('inboxpage-ask-to-confirm')}</button></div>`}
  </div>`;
  const accept = async (links) => {
    const answer = await api('/inbox/accept', { method: 'POST', body: acceptanceBody(links) });
    setAccepting(null);
    setReviewing(answer.feed_ids);
    await onChanged();
    onData(await api('/inbox'));
  };
  const row = (link, hidden = false, foldOpen = false) => html`<div class="link-row static inbox-row inbox-claim" key=${JSON.stringify(link.key)}>
    <div class="inbox-claim-head">
      <span class="text"><span class="label">${link.sentence}</span>${typeLine(link)}</span>
      <div class="actions">
        ${hidden
          ? html`<button class="button" type="button" disabled=${action.busy} onClick=${() => update('show-again', link)}>${t('inboxpage-show-again')}</button>`
          : html`<button class="button" type="button" disabled=${action.busy} onClick=${() => update('decline', link)}>${t('inboxpage-decline')}</button>
            ${link.accept && html`<button class="button primary" type="button" disabled=${action.busy} onClick=${() => setAccepting(acceptSheet([link]))}>${t('inboxpage-accept')}</button>`}`}
      </div>
    </div>
    ${!hidden && html`<div class=${`inbox-proof ${link.relation === 'stranger' ? 'warning' : ''}`}>
      <${Icon} name=${link.relation === 'stranger' ? 'alert' : 'check'} />
      <span>${link.proof} ${view.checkedAt && t('inboxpage-studio-read-it-at', { time: view.checkedAt })} ${' '}
      ${(link.key.kind === 'page_lists_release' ? link.release.url : link.page.url) && html`<a
        href=${link.key.kind === 'page_lists_release' ? link.release.url : link.page.url}
        target="_blank" rel="noopener noreferrer">${t('inboxpage-open-their-feed')}</a>`}</span>
    </div>
    ${link.facts?.length > 0 && html`<ul class="inbox-facts">${link.facts.map((fact) => html`<li>${fact}</li>`)}</ul>`}`}
    ${link.blocked_by && html`<p class="hint">${link.blocked_by}</p>`}
    ${hidden ? html`<p class="hint">${link.cause}</p>` : html`<${PickFold}
      id=${`inbox-effects-${JSON.stringify(link.key)}`} title=${t('inboxpage-what-accept-and-decline-do')} showCount=${false} startOpen=${foldOpen}
      rows=${[html`<div class="inbox-effects"><div><h3>${t('inboxpage-accept')}</h3><p>${link.accept_text}</p></div>
        <div><h3>${t('inboxpage-decline')}</h3><p>${link.decline_text}</p></div></div>`]} />`}
  </div>`;
  return html`<div>
    <${Bar}><span class="bar-title">${t('inboxpage-inbox')}</span><button class="button" type="button" disabled=${action.busy} onClick=${() => action.run(onRefresh)}>${t('inboxpage-refresh')}</button><//>
    <section class="section">
      <${ErrorNotice} error=${error || action.error || (data?.error ? Object.assign(new Error(data.error), { code: 'index_unreachable' }) : null)} />
      ${view.checkedAt && html`<p class="hint">${t('inboxpage-last-read', { time: view.checkedAt })}</p>`}
      ${data === null && !error && html`<p class="empty" role="status">${t('inboxpage-studio-reads-the-inbox')}</p>`}
      <section class="page-section"><h2>${t('inboxpage-to-confirm')}</h2>
        ${data !== null && view.empty && html`<p class="empty">${view.empty}</p>`}
        ${view.groups.map((group) => html`<section class="page-section inbox-group" key=${group.relation}>
          <div class="inbox-group-head"><h3>${group.heading}</h3>
            ${group.acceptAll && html`<button class="button action" type="button" disabled=${action.busy || !group.accepted.length}
              onClick=${() => setAccepting(acceptSheet(group.accepted, true))}>${group.acceptAll}</button>`}
          </div>
          <p class="hint">${group.lead} ${group.warning && html`<strong>${group.warning}</strong>`}
            ${group.own && html`<span>${tNodes('inboxpage-accept-writes-the-link-back', { strong: (words) => html`<strong>${words}</strong>` })}</span>`}</p>
          <${RowList} selector=":scope > .inbox-row button">${group.rows.map((link) => row(link, false, group.foldOpen))}<//>
        </section>`)}
      </section>
      ${view.showWaiting && html`<section class="page-section"><h2>${t('inboxpage-waiting-for-the-other-side')}</h2>
        <${RowList} selector=":scope > .inbox-row button">${view.waiting.map((link) => outgoingRow(link))}<//>
      </section>`}
      ${view.confirmed.length > 0 && html`<${PickFold} id="inbox-confirmed" title=${view.confirmedTitle} showCount=${false} startOpen=${false}
        rows=${view.confirmed.map((link) => outgoingRow(link, true))} />`}
      ${view.declinedTitle && html`<${PickFold} id="inbox-declined" title=${view.declinedTitle} showCount=${false} startOpen=${false}
        selector=":scope > .inbox-row button" rows=${view.declined.map((link) => row(link, true))} />`}
    </section>
    ${asker.sheet}
    ${accepting && html`<${AcceptLinksSheet} key=${accepting.title} sheet=${accepting} onAccept=${accept} onClose=${() => setAccepting(null)} />`}
    ${reviewing.length > 0 && html`<${InboxReview} key=${reviewing[0]} id=${reviewing[0]} feeds=${feeds} connectors=${connectors}
      onChanged=${onChanged} go=${go} onClose=${() => setReviewing((ids) => ids.slice(1))} />`}
  </div>`;
}

function AcceptLinksSheet({ sheet, onAccept, onClose }) {
  const ref = useSheet(true);
  const action = useAction();
  const [links, setLinks] = useState(sheet.links);
  const count = reviewFeedCount(links);
  const close = () => { if (!action.busy) ref.current.close(); };
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="inbox-accept-title" onClose=${onClose}
    onCancel=${(event) => { if (action.busy) event.preventDefault(); }}>
    <header><h2 id="inbox-accept-title">${sheet.title}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('inboxpage-close')} disabled=${action.busy} onClick=${close}>✕</button></header>
    <div class="body">
      ${links.map((link, index) => html`<section class="page-section" key=${JSON.stringify(link.key)}>
        <div class="inbox-sides">
          <div class="inbox-side"><span class="eyebrow">${t('inboxpage-their-feed-already-written')}</span><span>${link.sentence}</span></div>
          <div class="inbox-side"><span class="eyebrow">${t('inboxpage-your-feed-after-accept')}</span><span>${link.your_side}</span></div>
        </div>
        ${link.choices.length > 0 && html`<div class="role-choices" role="group" aria-label=${t('inboxpage-roles-for', { title: link.release.title })}>
          ${link.choices.map((choice) => html`<label class="check" key=${choice.role}><input type="checkbox" checked=${choice.checked} disabled=${action.busy}
            onChange=${(event) => {
              const checked = event.target.checked;
              setLinks((before) => before.map((entry, i) => i === index
                ? { ...entry, choices: entry.choices.map((item) => item.role === choice.role ? { ...item, checked } : item) } : entry));
            }} /> ${choice.label}</label>`)}
        </div>`}
      </section>`)}
      <p class="hint">${t('inboxpage-accept-changes-no-payment-and')}</p>
      <${ErrorNotice} error=${action.error} />
    </div>
    <footer><button class="button" type="button" disabled=${action.busy} onClick=${close}>${t('inboxpage-cancel')}</button>
      <button class="button primary" type="button" disabled=${action.busy} onClick=${() => action.run(() => onAccept(links))}>${reviewLabel(count)}</button></footer>
  </dialog>`;
}

// Each changed feed uses the existing Review sheet and write path.
function InboxReview({ id, feeds, connectors, onChanged, go, onClose }) {
  const draft = useDraft(id);
  const feed = feeds.find((entry) => entry.id === id);
  const opened = useRef(false);
  useEffect(() => {
    if (draft.status !== 'saved' || opened.current) return;
    window.dispatchEvent(new CustomEvent(OPEN_REVIEW, { detail: { feedId: id, opened: () => { opened.current = true; } } }));
  }, [id, draft.status]);
  return html`<section class="section"><h2>${t('inboxpage-review-title', { title: feed?.title ?? '' })}</h2>
    <${ErrorNotice} error=${draft.error} />
    <${DraftToolbar} feed=${feed} feedId=${id} feedConnectorId=${feed?.connector_id} draft=${draft} feeds=${feeds} connectors=${connectors}
      onWritten=${onChanged} onListChanged=${onChanged} onOpsChanged=${draft.load} onOpsCleared=${draft.load} onOpenHosts=${() => go({ name: 'hosts' })} go=${go} onReviewClose=${onClose} />
  </section>`;
}

// The cause is English text of the read, so only "Details" shows it.
const contactError = (contact) => Object.assign(pageError(contact.error), contact.cause ? { details: { detail: contact.cause } } : {});

function AskConfirmSheet({ contact, onRequested, onSend, onClose }) {
  const ref = useSheet(true);
  const action = useAction();
  const [selected, setSelected] = useState(contact.ways[0].way);
  const way = contact.ways.find((entry) => entry.way === selected);
  const nostr = nostrSheet(way);
  const close = () => { if (!action.busy) ref.current.close(); };
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="ask-confirm-title" onClose=${onClose}
    onCancel=${(event) => { if (action.busy) event.preventDefault(); }}>
    <header><h2 id="ask-confirm-title">${t('inboxpage-ask-title-to-confirm', { title: contact.title })}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('inboxpage-close')} disabled=${action.busy} onClick=${close}>✕</button></header>
    <div class="body">
      <p>${contact.sentence}</p>
      <${ErrorNotice} error=${contact.error ? contactError(contact) : null} action=${t('inboxpage-studio-found-no-contact')} />
      <label class="field"><span>${t('inboxpage-way')}</span><select value=${selected} disabled=${action.busy} onChange=${(event) => setSelected(event.target.value)}>
        ${contact.ways.map((entry) => html`<option key=${entry.way} value=${entry.way}>${entry.label}</option>`)}
      </select></label>
      ${contact.nostr_reason && html`<p class="hint">${contact.nostr_reason}</p>`}
      <${ErrorNotice} error=${action.error} />
      ${selected === 'nostr' && html`<p>${t('inboxpage-from-sender', { page: way.nostr.sender_page, sender: way.nostr.sender })}</p>
        <p>${t('inboxpage-to-receiver', { receiver: way.nostr.receiver })}</p>`}
      ${way.address && html`<p data-fit-allow-break>${way.address}</p>`}
      ${selected === 'music_index'
        ? html`<p>${t('inboxpage-their-inbox-shows-this-link')}</p>`
        : html`<p>${contact.text}</p>
          ${selected === 'nostr' && nostr.sent && html`<p role="status">${nostr.sent}</p>`}
          ${selected === 'website' && html`<${CopyButton} text=${contact.text} label=${t('inboxpage-the-request-text')} onCopy=${() => onRequested(selected)} />`}`}
    </div>
    <footer><button class="button" type="button" disabled=${action.busy} onClick=${close}>${t('inboxpage-close')}</button>
      ${selected === 'nostr' && nostr.button && html`<button class="button primary" type="button" disabled=${action.busy}
        aria-busy=${action.busy ? 'true' : undefined} onClick=${() => action.run(onSend)}>${action.busy ? t('inboxpage-sending') : nostr.button}</button>`}
      ${way.url && html`<a class="button primary" href=${way.url} target="_blank" rel="noopener noreferrer" onClick=${() => onRequested(selected)}>${selected === 'email' ? t('inboxpage-open-an-email') : t('inboxpage-open-the-website')}</a>`}
    </footer>
  </dialog>`;
}
