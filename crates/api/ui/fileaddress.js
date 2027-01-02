// The core supplies the file facts (ADR 0352 and ADR 0065).
import { t } from './text.js';
import { plainAddress } from './media.js';
import { indexedPath } from './changemark.js';
import { pathWithCids } from './people.js';

export function missingFileFinding(findings = [], field, entry, url) {
  return findings.find((finding) => finding.kind === 'missing_file'
    && finding.field === field && (finding.entry ?? null) === (entry ?? null)
    && sameAddress(finding.url, url)) || null;
}

const sameAddress = (left, right) => typeof left === 'string' && plainAddress(left) === plainAddress(right);

// A field path from the server uses the saved key of each list entry.
function fileFindingPath(model, finding) {
  if (!finding.field) return null;
  let value = model;
  const path = [];
  for (const part of finding.field.split('/')) {
    const key = Array.isArray(value) ? value.findIndex((entry) => entry.key === Number(part)) : part;
    path.push(key);
    value = value?.[key];
  }
  return sameAddress(finding.url, value) ? path : null;
}

export function filePickerField(model, finding) {
  const path = fileFindingPath(model, finding);
  return path && pathWithCids(path.join('/'), model);
}

export function filePickerPath(model, finding, clientField) {
  const indexed = clientField && indexedPath(clientField, model);
  if (!indexed) return null;
  const path = indexed.split('/');
  const address = path.reduce((entry, key) => entry?.[key], model);
  return sameAddress(finding.url, address) ? path : null;
}

export function filePickerMatch(model, finding, clientField, field, subject) {
  const path = filePickerPath(model, finding, clientField);
  if (!path) return null;
  const [list, index] = path;
  const owner = list === 'items' ? model.items[index]
    : list === 'live_items' ? model.live_items[index]?.item : model;
  const direct = finding.place === field;
  const fallback = (field === 'cover' && owner === model && ['artwork', 'cover'].includes(finding.place) && list !== 'image')
    || (field === 'live-image' && list === 'live_items' && owner === subject && ['artwork', 'lyrics'].includes(finding.place));
  if (fallback) return { direct: false, path };
  if (!direct) return null;
  const parent = path.slice(0, -1).reduce((entry, key) => entry?.[key], model);
  const expected = field === 'track-audio' ? subject.enclosure : subject;
  return parent === expected ? { direct, path } : null;
}

export function addressLine({ old, new: next, facts, moved = false }) {
  if (old === next || !facts) return null;
  const was = t('fileaddress-was', { address: old });
  // A button has an ID, so that the page compares no shown text.
  const keep = { id: 'keep', label: t('fileaddress-keep-it-there') };
  const move = { id: 'move', label: t('fileaddress-move-the-file') };
  if (moved) return { was, level: 'notice', text: t('fileaddress-studio-moves-the-file-to'), buttons: [keep] };
  if (facts.status.kind === 'missing') return {
    was, level: 'warning', text: t('fileaddress-no-file-at-this-address'),
    buttons: [...(facts.movable ? [move] : []), { id: 'undo', label: t('fileaddress-undo') }],
  };
  if (facts.movable) return { was, level: 'question', text: t('fileaddress-move-the-file-to-the'), buttons: [keep, move] };
  return null;
}

// **Keep It There** cancels the plan of a move. A hold that the draft had
// before the first move belongs to a different operation, and it stays.
export function keptOperations(replaced) {
  return { copies: [], hold: Boolean(replaced?.hold && !replaced.copies.length) };
}
