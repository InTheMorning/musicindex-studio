// The conflict notice model (ADR 0186). The core gives Unix times.
import { displayDateTime } from './datetime.js';
import { t } from './text.js';

const localTime = (seconds) => displayDateTime(seconds * 1000);

export function conflictNotice(given, merging = false) {
  const details = given || {};
  const lines = [];
  if (Number.isFinite(details.draft_started)) {
    lines.push(t('conflict-draft-started', { time: localTime(details.draft_started) }));
  }
  if (Number.isFinite(details.file_changed)) {
    lines.push(t('conflict-file-changed', { time: localTime(details.file_changed) }));
  }
  return {
    heading: t('conflict-the-hosted-file-changed-after'),
    times: lines,
    showAction: !merging,
    cause: t('conflict-the-change-can-come-from'),
  };
}
