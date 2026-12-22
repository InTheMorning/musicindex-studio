// One file host picker uses the shared menu control (ADR 0339 items 1 to 4).
import { html } from './vendor/htm-preact-standalone.module.js';
import { MenuControl } from './menu.js';
import { siteAddress } from './signing.js';

export function isKeptTemporary(connector, config) {
  return connector.kind === 'temporary' && config.kept === true;
}

export function hostPickerGroups(place, connectors = [], types = []) {
  const hosts = connectors.map((connector) => {
    const config = typeof connector.config === 'string' ? JSON.parse(connector.config) : connector.config || {};
    const type = isKeptTemporary(connector, config) ? 'manual' : connector.kind;
    const kind = {
      local: ['upload', 'Upload it yourself'], manual: ['upload', 'Upload it yourself'],
      temporary: ['circle-dashed', 'Try it here (temporary)'], nsite: ['nostr', 'Nostr site (nsite)'],
      s3: ['cloud', 'S3 or Cloudflare R2'], sftp: ['hard-drive', 'SFTP server'], blossom: ['cloud', 'Blossom server'],
    }[type] || ['hard-drive', type];
    const address = connector.kind === 'nsite' ? siteAddress(config) : config.base_url || config.root;
    return { id: String(connector.id), connectorId: connector.id, label: connector.name, icon: kind[0], typeName: kind[1], line: [kind[1], address].filter(Boolean).join(' · ') };
  });
  const additions = types.filter((row) => !(row.type === 'temporary' && connectors.some((host) => host.kind === 'temporary')))
    .map((row) => ({ ...row, id: `type:${row.type}`, label: row.title }));
  return [
    ...(place !== 'types' && hosts.length ? [{ label: place === 'start' ? 'Your file hosts' : null, rows: hosts }] : []),
    ...(place !== 'hosts' && additions.length ? [{ label: place === 'start' ? 'Add a new one' : null, rows: additions }] : []),
  ];
}

export function HostPicker({ groups, value, onChange, Icon, label = 'File host', disabled = false }) {
  const content = (entry, checked) => html`<span class="welcome-icon quiet" aria-hidden="true"><${Icon} name=${entry.icon} /></span>
    <span class="text"><span class="label">${entry.label}</span><span class="address">${entry.line}</span></span>
    <span class=${checked === undefined ? 'chev' : `tick${checked ? '' : ' off'}`} aria-hidden="true">${checked === undefined ? '⌄' : html`<${Icon} name="check" />`}</span>`;
  const rows = groups.flatMap((group) => group.rows);
  const chosen = rows.find((row) => row.id === String(value));
  return html`<div class="field"><span class="label">${label}</span>
    <${MenuControl} accessibleName=${`${label}: ${chosen?.label || 'Select a file host'}`} menuLabel=${label} Icon=${Icon}
      className="host-pick-wrap" buttonClassName="host-pick" inFlow disabled=${disabled}
      buttonContent=${chosen ? content(chosen) : html`<span class="text"><span class="placeholder">Select a file host</span></span><span class="chev" aria-hidden="true">⌄</span>`}
      items=${groups.flatMap((group) => [
        ...(group.label ? [{ heading: true, label: group.label }] : []),
        ...group.rows.map((entry) => ({ ...entry, role: 'menuitemradio', checked: entry.id === String(value), content: content(entry, entry.id === String(value)) })),
      ])} onSelect=${onChange} />
  </div>`;
}
