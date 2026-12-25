// The connected apps: the lines of each app row, the pairing notice and the
// feed grant views (ADR 0328). The core gives each state and each value. This module only chooses the text
// (ADR 0065). It has no Preact and no browser state (ADR 0042).

import { t } from './text.js';

const plural = (count, one, many) => `${count} ${count === 1 ? one : many}`;

// The lines of one app row (screens 7 and 8). `app` is an object of
// `GET /api/v1/apps`. `timeText(seconds)` gives a time in the language of
// the user. `clockText(seconds)` gives the time of the day only.
export function appRowLines(app, timeText, clockText) {
  if (app.state === 'token') {
    return {
      key: t('apps-token-from-before-key-pairs'),
      status: t('apps-studio-no-longer-accepts-tokens'),
      address: null,
      connectAgain: true,
    };
  }
  if (app.state === 'waiting') {
    return {
      key: t('apps-no-key-yet'),
      status: `Waiting for the app. The pairing text works until ${clockText(app.code_expires_at)}.`,
      address: null,
      connectAgain: false,
    };
  }
  const shows = app.shows || [];
  const parts = [shows.length === 0 ? t('apps-no-feed-grant-yet') : plural(shows.length, 'feed grant', 'feed grants')];
  if (app.last_used_at) {
    parts.push(`Last used ${timeText(app.last_used_at)}${app.last_address ? ` from ${app.last_address}` : ''}`);
  } else if (shows.length > 0) {
    parts.push(t('apps-not-used-yet'));
  }
  return {
    key: app.short_key || t('apps-no-key-yet'),
    status: parts.join(' · '),
    address: app.live_value_origin || null,
    connectAgain: false,
  };
}

// What the page does with the result of `GET /api/v1/apps/{id}` while the
// notice is open. `polled` is the app object, or `null` after a 404.
export function pairingPhase(polled) {
  if (polled === null) return 'ended';
  return polled.state === 'waiting' ? 'waiting' : 'connected';
}

// The notice of a pairing (screens 6b and 6c). `made` holds the name and
// the pairing text of the app that Studio just made. The pairing text is in
// the result only while the app waits. In each other phase `text` is null,
// and the page must drop the text from its state.
export function pairingNotice(made, phase) {
  if (phase === 'connected') {
    return {
      title: `${made.name} is connected`,
      hint: t('apps-compare-the-key-with-the'),
      text: null,
      copy: false,
    };
  }
  if (phase === 'ended') {
    return {
      title: `The pairing text of “${made.name}” ended`,
      hint: t('apps-the-15-minutes-ended-or'),
      text: null,
      copy: false,
    };
  }
  return {
    title: `The pairing text of “${made.name}”`,
    hint: t('apps-select-copy-then-give-the'),
    text: made.pairingText,
    copy: true,
  };
}

// Done while the app waits ends the pairing text (ADR 0110 item 8). After
// the pairing, or after the end, Done only closes the notice.
export function doneRemovesApp(phase) {
  return phase === 'waiting';
}

// The section uses the active grants that the API gives (ADR 0328).
export function feedGrantRows(grants = []) {
  return grants.filter((grant) => !grant.legacy && grant.ended_at == null).map((grant) => ({
    ...grant, name: grant.app_name || t('apps-removed-app'), removeLabel: t('apps-remove'),
  }));
}

// Omit apps that already have a grant on this feed.
export function feedGrantChoices(apps = [], grants = []) {
  const rows = feedGrantRows(grants);
  return apps.filter((app) => app.state === 'active' && !rows.some((grant) => grant.app_id === app.id))
    .map((app) => ({
      value: String(app.id),
      text: apps.filter((other) => other.name === app.name).length > 1 && app.short_key
        ? `${app.name} · ${app.short_key}` : app.name,
      origin: app.live_value_origin,
    }));
}

export const FEED_GRANT_PERMISSIONS = [
  'List the live shows of this feed.',
  'Make planned live shows.',
  'Change planned or live shows and their payment recipients.',
  'Start planned shows and end live shows.',
  'Set, change or remove the live values of planned or live shows.',
  'Delete planned or ended shows.',
];

export const PAIRING_NEXT = 'To allow live show changes, open the Live Shows tab of a feed.';

// The notice at the top of each editor page of a feed whose active grant a
// draft with changes blocks (screens 9 and 10, ADR 0110 item 42).
// `blocked` is `grant_blocked_by_draft` of the feed state.
export function draftBlockedNotice(blocked) {
  const app = blocked.app_name || t('apps-the-app');
  return {
    title: `The feed grant of ${app} cannot be used while this draft has changes`,
    text: t('apps-write-or-discard-the-draft'),
  };
}
