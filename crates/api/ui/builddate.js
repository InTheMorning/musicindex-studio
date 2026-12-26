// The texts of the build date in Review (ADR 0127 items 8, 11, 12 and 23, ADR
// 0042). This module has no Preact and no browser state. The Node tests in
// `ui-tests/builddate.test.mjs` examine it. The core owns the checked time and
// each state (ADR 0065). The UI calculates no clock difference.

import { t } from './text.js';

export const noServerTitle = () => t('builddate-the-build-date-does-not');
export const laterBaseTitle = () => t('builddate-the-build-date-of-this');
export const clockAheadTitle = () => t('builddate-the-clock-of-this-computer');

// The notices for the state `build_date` of a diff, in their sequence. A
// state with no notice gives an empty list. No notice stops a write.
export function buildDateNotices(state) {
  if (!state) return [];
  const notices = [];
  if (state.clock_ahead_seconds != null) notices.push({ title: clockAheadTitle(), text: t('builddate-studio-uses-the-time-of') });
  if (state.no_server) notices.push({ title: noServerTitle(), text: t('builddate-studio-could-not-check-the') });
  if (state.later_base != null) notices.push({ title: laterBaseTitle(), text: t('builddate-an-index-refuses-an-earlier'), value: state.later_base });
  return notices;
}
