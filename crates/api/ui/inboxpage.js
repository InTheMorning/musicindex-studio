// Inbox controls use the core routes. No feed rule is in the UI (ADR 0065).
import { html, useState, useEffect, useRef } from './vendor/htm-preact-standalone.module.js';
import { api, Bar, ErrorNotice, useAction } from './app.js';
import { useSheet, DraftToolbar, OPEN_REVIEW } from './editor.js';
import { useDraft } from './draft.js';
import { PickFold, RowList } from './pickers.js';
import { inboxView, acceptSheet, acceptanceBody, reviewFeedCount, reviewLabel } from './inbox.js';

export function InboxPage({ data, error, onData, onRefresh, feeds, connectors, onChanged, go }) {
  const action = useAction();
  const [accepting, setAccepting] = useState(null);
  const [reviewing, setReviewing] = useState([]);
  const view = inboxView(data);
  const update = (path, link) => action.run(async () => {
    onData(await api(`/inbox/${path}`, { method: 'POST', body: link.key }));
  });
  const accept = async (links) => {
    const answer = await api('/inbox/accept', { method: 'POST', body: acceptanceBody(links) });
    setAccepting(null);
    setReviewing(answer.feed_ids);
    await onChanged();
    onData(await api('/inbox'));
  };
  const row = (link, hidden = false) => html`<div class="link-row static inbox-row" key=${JSON.stringify(link.key)}>
    <span class="text"><span class="label">${link.sentence}</span><span class="summary">${link.summary}</span>
      ${link.blocked_by && html`<span class="summary">${link.blocked_by}</span>`}
      ${hidden && html`<span class="summary">${link.cause}</span>`}</span>
    <div class="actions">
      ${hidden
        ? link.cause === 'Declined' && html`<button class="button" type="button" disabled=${action.busy} onClick=${() => update('show-again', link)}>Show Again</button>`
        : html`<button class="button" type="button" disabled=${action.busy} onClick=${() => update('decline', link)}>Decline</button>
          ${link.accept && html`<button class="button primary" type="button" disabled=${action.busy} onClick=${() => setAccepting(acceptSheet([link]))}>Accept</button>`}`}
    </div></div>`;
  return html`<div>
    <${Bar}><span class="bar-title">Inbox</span><button class="button" type="button" disabled=${action.busy} onClick=${() => action.run(onRefresh)}>Refresh</button><//>
    <section class="section">
      <${ErrorNotice} error=${error || action.error || (data?.error ? new Error(data.error) : null)} />
      ${view.checkedAt && html`<p class="hint">Last read: ${view.checkedAt}</p>`}
      ${data === null && !error && html`<p class="empty" role="status">Studio reads the Inbox…</p>`}
      <section class="page-section"><h2>To confirm</h2>
        ${view.acceptAll && html`<div class="actions"><button class="button action" type="button" disabled=${action.busy || !view.accepted.length}
          onClick=${() => setAccepting(acceptSheet(view.accepted, true))}>${view.acceptAll}</button></div>`}
        ${data !== null && view.empty && html`<p class="empty">${view.empty}</p>`}
        <${RowList} selector=":scope > .inbox-row button">${view.rows.map((link) => row(link))}<//>
      </section>
      <${PickFold} id="inbox-not-shown" title=${`Not shown: ${view.hidden.length}`} showCount=${false} startOpen=${false}
        selector=":scope > .inbox-row button" rows=${view.hidden.map((link) => row(link, true))} />
    </section>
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
      <button class="button quiet icon-button" type="button" aria-label="Close" disabled=${action.busy} onClick=${close}>✕</button></header>
    <div class="body">
      ${links.map((link, index) => html`<section class="page-section" key=${JSON.stringify(link.key)}>
        <div class="inbox-sides">
          <div class="inbox-side"><span class="eyebrow">Their feed · already written</span><span>${link.sentence}</span></div>
          <div class="inbox-side"><span class="eyebrow">Your feed · after Accept</span><span>${link.your_side}</span></div>
        </div>
        <div class="role-choices" role="group" aria-label=${`Roles for ${link.release.title}`}>
          ${link.choices.map((choice) => html`<label class="check" key=${choice.role}><input type="checkbox" checked=${choice.checked} disabled=${action.busy}
            onChange=${(event) => {
              const checked = event.target.checked;
              setLinks((before) => before.map((entry, i) => i === index
                ? { ...entry, choices: entry.choices.map((item) => item.role === choice.role ? { ...item, checked } : item) } : entry));
            }} /> ${choice.label}</label>`)}
        </div>
      </section>`)}
      <p class="hint">Accept changes no payment and no split. Review shows each change before the write.</p>
      <${ErrorNotice} error=${action.error} />
    </div>
    <footer><button class="button" type="button" disabled=${action.busy} onClick=${close}>Cancel</button>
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
  return html`<section class="section"><h2>Review: ${feed?.title}</h2>
    <${ErrorNotice} error=${draft.error} />
    <${DraftToolbar} feed=${feed} feedId=${id} feedConnectorId=${feed?.connector_id} draft=${draft} feeds=${feeds} connectors=${connectors}
      onWritten=${onChanged} onListChanged=${onChanged} onOpsChanged=${draft.load} onOpsCleared=${draft.load} onOpenHosts=${() => go({ name: 'hosts' })} go=${go} onReviewClose=${onClose} />
  </section>`;
}
