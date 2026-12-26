// Display aids for the Inbox. The core supplies each link and each feed rule.
import { displayDateTime } from './datetime.js';
import { linkRoleChoices } from './shell.js';
import { t } from './text.js';

// The link kinds of a person feed outside the collection (ADR 0335 item 13).
const PERSON_KINDS = ['credit_names_person', 'person_lists_release'];
// Accept of these kinds writes the release. The kind names the missing side.
const RELEASE_SIDE_KINDS = ['release_names_page', 'credit_names_person'];

// The type line of a claim row (ADR 0333 item 7): a hollow dot in the color
// of the first role, the kind of the other feed and the role words, then the
// state words in the muted color. The core gives each word. A link of a person
// feed has no role, and its dot has the person color.
export function claimLine(link) {
  const words = link.link;
  if (!words) return null;
  const lead = [link.summary, words.role_text].filter(Boolean).join(' · ');
  return {
    dot: `${PERSON_KINDS.includes(link.key?.kind) ? 'person' : (link.roles || [])[0] || 'feed'} hollow`,
    lead,
    separator: lead && words.state_text ? ' · ' : '',
    state: words.state_text,
    label: words.label,
    rowText: words.row_text,
    help: words.help_text,
  };
}

const askedLine = (link) => (link.requested_at
  ? t('inbox-asked-by-on', { way: link.requested_way, time: displayDateTime(link.requested_at * 1000) }) : null);
const confirmedLine = (link) => t('inbox-confirmed-on', { time: displayDateTime(link.confirmed_at * 1000) });

// The state of the link of a release that a page lists and the collection does
// not have (ADR 0383 item 73, ADR 0386 item 22). The kind of an Inbox link names
// the missing side. A release with no stored link gives null.
export function releaseLinkState(data, pageGuid, releaseGuid) {
  const same = (link) => link.key.kind === 'release_names_page'
    && link.key.page_guid === pageGuid && link.key.release_guid === releaseGuid;
  const confirmed = (data?.confirmed || []).find(same);
  if (confirmed) return { link: confirmed, lines: [confirmedLine(confirmed)], canAsk: false };
  const waiting = (data?.waiting_for_them || []).find(same);
  if (!waiting) return null;
  return { link: waiting, lines: [t('inbox-waiting-for-the-owner'), askedLine(waiting)].filter(Boolean), canAsk: true };
}

export function inboxView(data) {
  const rows = (data?.to_confirm || []).map((link) => ({ ...link, accept: link.can_accept === true, line: claimLine(link) }));
  const groups = [
    { relation: 'stranger', title: t('inbox-from-feeds-you-do-not'),
      lead: t('inbox-someone-you-do-not-know'),
      warning: t('inbox-check-each-fact-before-you') },
    { relation: 'known', title: t('inbox-from-feeds-you-know'),
      lead: t('inbox-these-feeds-share-a-host') },
    { relation: 'own', title: t('inbox-between-your-own-feeds'),
      lead: t('inbox-one-of-your-feeds-lists'),
      own: true },
  ].map((group) => {
    const entries = rows.filter((row) => row.relation === group.relation);
    const accepted = entries.filter((row) => row.accept);
    return { ...group, heading: `${group.title} · ${entries.length}`, rows: entries,
      foldOpen: group.relation === 'stranger', accepted,
      acceptAll: group.own && entries.length >= 2 ? t('inbox-accept-all', { count: accepted.length }) : null };
  }).filter((group) => group.rows.length > 0);
  const declined = data?.not_shown || [];
  return {
    rows,
    groups,
    declined,
    // The fold shows only when it has a row (ADR 0356 item 8).
    declinedTitle: declined.length > 0 ? t('inbox-declined', { count: declined.length }) : null,
    waiting: (data?.waiting_for_them || []).map((link) => ({ ...link, line: claimLine(link),
      asked: askedLine(link),
    })),
    showWaiting: (data?.waiting_for_them || []).length > 0,
    confirmed: (data?.confirmed || []).map((link) => ({ ...link,
      confirmed: confirmedLine(link),
    })),
    confirmedTitle: t('inbox-confirmed-count', { count: (data?.confirmed || []).length }),
    empty: rows.length === 0 ? t('inbox-no-link-waits-for-your') : null,
    checkedAt: data?.checked_at ? displayDateTime(data.checked_at * 1000) : null,
  };
}

export function acceptSheet(links, all = false) {
  return {
    title: all ? t('inbox-accept-links', { count: links.length }) : t('inbox-accept-the-link'),
    links: links.map((link) => ({ ...link, choices: linkRoleChoices(link.roles, [], link.roles) })),
  };
}

export function acceptanceBody(links) {
  return { links: links.map((link) => ({ key: link.key, roles: link.choices.filter((choice) => choice.checked).map((choice) => choice.role) })) };
}

// Accept changes the feed of the missing side, and the kind names that side.
export function reviewFeedCount(links) {
  return new Set(links.map((link) => (RELEASE_SIDE_KINDS.includes(link.key.kind) ? link.release.id : link.page.id))).size;
}

// The primary button of the sheet (ADR 0356 item 12).
export function reviewLabel(count) {
  return t('inbox-review-in-feeds', { count });
}

// Only dates and the send time affect this display aid.
export function nostrSheet(way, now = Date.now() / 1000) {
  const data = way?.nostr;
  if (!data) return { button: null, sent: null };
  const waiting = data.can_send_at != null && now < data.can_send_at;
  return {
    button: waiting ? null : data.requested_at != null ? t('inbox-send-again') : t('inbox-send-the-request'),
    sent: waiting ? t('inbox-sent-on-you-can-send', { sent: displayDateTime(data.requested_at * 1000), again: displayDateTime(data.can_send_at * 1000) }) : null,
  };
}
