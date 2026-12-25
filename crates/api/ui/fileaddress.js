// The core supplies the file facts (ADR 0352 and ADR 0065).
import { t } from './text.js';

export function missingFileFinding(findings = [], field, entry, url) {
  return findings.find((finding) => finding.kind === 'missing_file'
    && finding.field === field && (finding.entry ?? null) === (entry ?? null)
    && finding.url === url) || null;
}

export function addressLine({ old, new: next, facts, moved = false }) {
  if (old === next || !facts) return null;
  const was = `Was: ${old}`;
  if (moved) return { was, level: 'notice', text: t('fileaddress-studio-moves-the-file-to'), buttons: [t('fileaddress-keep-it-there')] };
  if (facts.status.kind === 'missing') return {
    was, level: 'warning', text: t('fileaddress-no-file-at-this-address'),
    buttons: [...(facts.movable ? ['Move the File'] : []), 'Undo'],
  };
  if (facts.movable) return { was, level: 'question', text: t('fileaddress-move-the-file-to-the'), buttons: [t('fileaddress-keep-it-there'), 'Move the File'] };
  return null;
}

// **Keep It There** cancels the plan of a move. A hold that the draft had
// before the first move belongs to a different operation, and it stays.
export function keptOperations(replaced) {
  return { copies: [], hold: Boolean(replaced?.hold && !replaced.copies.length) };
}
