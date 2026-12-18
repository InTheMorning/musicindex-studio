// The core supplies the file facts (ADR 0352 and ADR 0065).
export function missingFileFinding(findings = [], field, entry, url) {
  return findings.find((finding) => finding.kind === 'missing_file'
    && finding.field === field && (finding.entry ?? null) === (entry ?? null)
    && finding.url === url) || null;
}

export function addressLine({ old, new: next, facts, moved = false }) {
  if (old === next || !facts) return null;
  const was = `Was: ${old}`;
  if (moved) return { was, level: 'notice', text: 'Studio moves the file to this address with the next write.', buttons: ['Keep It There'] };
  if (facts.status.kind === 'missing') return {
    was, level: 'warning', text: 'No file at this address. Apps get an error.',
    buttons: [...(facts.movable ? ['Move the File'] : []), 'Undo'],
  };
  if (facts.movable) return { was, level: 'question', text: 'Move the file to the new address?', buttons: ['Keep It There', 'Move the File'] };
  return null;
}
