// Display aids for the Inbox. The core supplies each link and each feed rule.
import { displayDateTime } from './datetime.js';
import { linkRoleChoices } from './shell.js';

export const INBOX_EMPTY = 'No link waits for your side.';

// The type line of a claim row (ADR 0333 item 7): a hollow dot in the color
// of the first role, the kind of the other feed and the role words, then the
// state words in the muted color. The core gives each word.
export function claimLine(link) {
  const words = link.link;
  if (!words) return null;
  const lead = [link.summary, words.role_text].filter(Boolean).join(' · ');
  return {
    dot: `${(link.roles || [])[0] || 'feed'} hollow`,
    lead,
    separator: lead && words.state_text ? ' · ' : '',
    state: words.state_text,
    label: words.label,
    rowText: words.row_text,
    help: words.help_text,
  };
}

export function inboxView(data) {
  const rows = (data?.to_confirm || []).map((link) => ({ ...link, accept: link.can_accept === true, line: claimLine(link) }));
  const groups = [
    { relation: 'stranger', title: 'From feeds you do not know',
      lead: 'Someone you do not know says that their feed and a feed of yours belong together.',
      warning: 'Check each fact before you accept.' },
    { relation: 'known', title: 'From feeds you know',
      lead: 'These feeds share a host, a person or a payee with you.' },
    { relation: 'own', title: 'Between your own feeds',
      lead: 'One of your feeds lists another of your feeds, but the second feed does not link back.',
      own: true },
  ].map((group) => {
    const entries = rows.filter((row) => row.relation === group.relation);
    const accepted = entries.filter((row) => row.accept);
    return { ...group, heading: `${group.title} · ${entries.length}`, rows: entries,
      foldOpen: group.relation === 'stranger', accepted,
      acceptAll: group.own && entries.length >= 2 ? `Accept All ${accepted.length}…` : null };
  }).filter((group) => group.rows.length > 0);
  const declined = data?.not_shown || [];
  return {
    rows,
    groups,
    declined,
    // The fold shows only when it has a row (ADR 0356 item 8).
    declinedTitle: declined.length > 0 ? `Declined: ${declined.length}` : null,
    waiting: (data?.waiting_for_them || []).map((link) => ({ ...link, line: claimLine(link),
      asked: link.requested_at ? `Asked by ${link.requested_way} on ${displayDateTime(link.requested_at * 1000)}` : null,
    })),
    showWaiting: (data?.waiting_for_them || []).length > 0,
    confirmed: (data?.confirmed || []).map((link) => ({ ...link,
      confirmed: `Confirmed on ${displayDateTime(link.confirmed_at * 1000)}`,
    })),
    confirmedTitle: `Confirmed: ${(data?.confirmed || []).length}`,
    empty: rows.length === 0 ? INBOX_EMPTY : null,
    checkedAt: data?.checked_at ? displayDateTime(data.checked_at * 1000) : null,
  };
}

export function acceptSheet(links, all = false) {
  return {
    title: all ? `Accept ${links.length} Links` : 'Accept the Link',
    links: links.map((link) => ({ ...link, choices: linkRoleChoices(link.roles, [], link.roles) })),
  };
}

export function acceptanceBody(links) {
  return { links: links.map((link) => ({ key: link.key, roles: link.choices.filter((choice) => choice.checked).map((choice) => choice.role) })) };
}

// Accept changes the feed of the missing side, and the kind names that side.
export function reviewFeedCount(links) {
  return new Set(links.map((link) => (link.key.kind === 'release_names_page' ? link.release.id : link.page.id))).size;
}

// The primary button of the sheet (ADR 0356 item 12).
export function reviewLabel(count) {
  return count === 1 ? 'Review in 1 Feed' : `Review in ${count} Feeds`;
}

// Only dates and the send time affect this display aid.
export function nostrSheet(way, now = Date.now() / 1000) {
  const data = way?.nostr;
  if (!data) return { button: null, sent: null };
  const waiting = data.can_send_at != null && now < data.can_send_at;
  return {
    button: waiting ? null : data.requested_at != null ? 'Send Again' : 'Send the Request',
    sent: waiting ? `Sent on ${displayDateTime(data.requested_at * 1000)}. You can send again on ${displayDateTime(data.can_send_at * 1000)}.` : null,
  };
}
