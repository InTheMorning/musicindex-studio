import { html, render, useState, useEffect, useLayoutEffect, useRef } from './vendor/htm-preact-standalone.module.js';
import { api, ErrorNotice, canShowFolder, useAction } from './app.js';
import { saveNotice } from './savenotice.js';
import { t } from './text.js';

export function SaveNotice({ saved, showFolder, onClose }) {
  const notice = saveNotice(saved);
  const { busy, error, run, retry } = useAction();
  useEffect(() => { run(() => {}); }, [saved]);
  const reveal = () => run(() => api('/show-in-folder', { method: 'POST', body: { path: notice.path } }));
  return notice && html`<div class="notice" role="status"><strong>${notice.text}</strong>
    ${((showFolder ?? canShowFolder()) || onClose) && html`<div class="actions">
      ${(showFolder ?? canShowFolder()) && html`<button class="button" type="button" disabled=${busy} onClick=${reveal}>${notice.action}</button>`}
      ${onClose && html`<button class="button" type="button" onClick=${onClose}>${t('savenoticeview-close')}</button>`}</div>`}
    <${ErrorNotice} error=${error} onRetry=${retry} /></div>`;
}

export function DownloadNotice({ showFolder }) {
  const [saved, setSaved] = useState(null);
  const host = useRef(null);
  useLayoutEffect(() => {
    const node = document.createElement('div');
    node.className = 'saved-download-notice';
    host.current = node;
    let dialogs = Array.from(document.querySelectorAll('dialog:modal'));
    const place = (records = []) => {
      for (const record of records) {
        if (record.type === 'attributes' && record.target.matches('dialog:modal')) {
          dialogs = dialogs.filter((dialog) => dialog !== record.target);
          dialogs.push(record.target);
        }
      }
      dialogs = dialogs.filter((dialog) => dialog.isConnected && dialog.matches(':modal'));
      for (const dialog of document.querySelectorAll('dialog:modal')) {
        if (!dialogs.includes(dialog)) dialogs.push(dialog);
      }
      const parent = dialogs.at(-1) || document.body;
      if (node.parentNode !== parent) parent.appendChild(node);
    };
    place();
    const observer = new MutationObserver(place);
    observer.observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ['open'] });
    const receive = (event) => setSaved(event.detail);
    window.addEventListener('studio-file-saved', receive);
    return () => {
      window.removeEventListener('studio-file-saved', receive);
      observer.disconnect();
      render(null, node);
      node.remove();
      host.current = null;
    };
  }, []);
  useLayoutEffect(() => {
    if (!host.current) return;
    // The notice stays until the person closes it or a new save replaces it.
    const close = () => setSaved(null);
    render(saved?.error
      ? html`<div><${ErrorNotice} action=${t('savenoticeview-studio-could-not-save-the')} error=${{ code: 'download_failed', message: saved.error }} />
          <div class="actions"><button class="button" type="button" onClick=${close}>${t('savenoticeview-close')}</button></div></div>`
      : html`<${SaveNotice} saved=${saved} showFolder=${showFolder} onClose=${close} />`, host.current);
  }, [saved, showFolder]);
  return null;
}
