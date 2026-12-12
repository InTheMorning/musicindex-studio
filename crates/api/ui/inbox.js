// Display aids for the Inbox. The core supplies each link and each feed rule.
import { linkRoleChoices } from './shell.js';

export const INBOX_EMPTY = 'No link waits for your side.';

export function inboxView(data) {
  const rows = (data?.to_confirm || []).map((link) => ({ ...link, accept: link.can_accept === true }));
  const accepted = rows.filter((row) => row.accept);
  return {
    rows,
    hidden: data?.not_shown || [],
    waiting: (data?.waiting_for_them || []).map((link) => ({ ...link,
      asked: link.requested_at ? `Asked by ${link.requested_way} on ${new Date(link.requested_at * 1000).toLocaleString()}` : null,
    })),
    showWaiting: (data?.waiting_for_them || []).length > 0,
    confirmed: (data?.confirmed || []).map((link) => ({ ...link,
      confirmed: `Confirmed on ${new Date(link.confirmed_at * 1000).toLocaleString()}`,
    })),
    confirmedTitle: `Confirmed: ${(data?.confirmed || []).length}`,
    empty: rows.length === 0 ? INBOX_EMPTY : null,
    acceptAll: rows.length >= 2 ? `Accept All ${accepted.length}…` : null,
    accepted,
    checkedAt: data?.checked_at ? new Date(data.checked_at * 1000).toLocaleString() : null,
  };
}

export function acceptSheet(links, all = false) {
  return {
    title: all ? `Accept ${links.length} Links` : 'Accept the Link',
    links: links.map((link) => ({ ...link, choices: linkRoleChoices(link.roles, link.roles.join(' ')) })),
  };
}

export function acceptanceBody(links) {
  return { links: links.map((link) => ({ key: link.key, roles: link.choices.filter((choice) => choice.checked).map((choice) => choice.role) })) };
}

export function reviewFeedCount(links) {
  return new Set(links.map((link) => link.page.id ?? link.release.id)).size;
}

// The primary button of the sheet (ADR 0330 item 12).
export function reviewLabel(count) {
  return count === 1 ? 'Review in 1 Feed' : `Review in ${count} Feeds`;
}
