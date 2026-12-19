// Compares the gate findings of all the cases of a walk with the baseline list
// tools/ui-baseline.json (musicindex ADR 0148 R-UICHECK-4 items 4 to 7).
// Usage: tools/node tools/ui-gate-merge.mjs OUT_DIR...
// Each OUT_DIR is the out dir of one tools/drive-ui.mjs run, with its
// ui-gate.json. The script prints each entry that no case found, and each gate
// finding that the list does not have. It exits with status 1 for a gate
// finding with no entry, or for an entry with an incorrect form.
import { readFileSync } from 'node:fs';
import { fitMessage, mergeGateRuns } from './fit-check.mjs';

const dirs = process.argv.slice(2);
if (!dirs.length) {
  console.error('usage: tools/node tools/ui-gate-merge.mjs OUT_DIR...');
  process.exit(2);
}
const baseline = JSON.parse(readFileSync(new URL('./ui-baseline.json', import.meta.url), 'utf8'));
const runs = dirs.map((dir) => JSON.parse(readFileSync(`${dir}/ui-gate.json`, 'utf8')));
const found = mergeGateRuns(runs, baseline);
for (const f of found) {
  // A finding from a ui-gate.json file has only its key: no width and no detail.
  const text = f.fromEntries
    ? `musicindex ADR 0148 R-UICHECK-4 item 5: the gate finding ${JSON.stringify([f.fault, f.rule ?? f.text, f.element ?? f.detail])} is not in the baseline list tools/ui-baseline.json.\nCorrect the element, or add an entry with its cause. The report.log of the case gives the full message.`
    : f.report || f.fault === 'baseline-format' ? fitMessage(f) : `${fitMessage(f, 0)}\nThe baseline list tools/ui-baseline.json does not have this finding (musicindex ADR 0148 R-UICHECK-4 item 5).`;
  console.log(text);
}
const faults = found.filter((f) => !f.report);
console.log(`ui-gate-merge: ${dirs.length} runs, ${baseline.findings.length} baseline entries, ${found.length - faults.length} entries not found, ${faults.length} faults`);
process.exit(faults.length ? 1 : 0);
