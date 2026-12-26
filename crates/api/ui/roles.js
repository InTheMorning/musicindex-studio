// The role menu of a credit and of the usual role of a person (ADR 0112).
// No Preact and no browser state. The core gives the list as
// `[{ name, shown, roles: [{ name, shown }] }]`. `name` is the English value
// for the feed, and `shown` is the name for the reader. An option value of
// the menu holds only `name` (musicindex ADR 0162 R-LANG-10 item 7). The core
// writes the form of the wire (ADR 0065).

import { t } from './text.js';

export const rolePlaceholder = () => t('roles-select-a-role');
export const otherRole = () => t('roles-other-role');
export const otherHint = () => t('roles-use-a-role-from-the');
export const noRoleHint = () => t('roles-apps-show-a-credit-with');

const OTHER = 'other';
const trimmed = (text) => String(text ?? '').trim();

// What the core gives for a credit that the list does not have.
export const NOT_FOUND = { choice: null, group: null };

// The key of a credit in the memory of the answers of the core.
export const creditKey = (role, group) => JSON.stringify([role ?? '', group ?? '']);

// The answers of the core for the credits of the page, by `creditKey`. The
// core compares the text of a feed with the role list, and this module does
// not (ADR 0378 item 17). `send(credits)` gives one answer for each credit
// (`POST /api/v1/roles/find`). All credits of one draw go in one request.
export function roleFinder(send) {
  const answers = new Map();
  const open = new Map();
  let batch = null;
  const start = () => {
    const credits = new Map();
    const done = Promise.resolve().then(async () => {
      batch = null;
      try {
        const found = await send([...credits.values()]);
        [...credits.keys()].forEach((key, i) => answers.set(key, found[i]));
      } finally {
        for (const key of credits.keys()) open.delete(key);
      }
    });
    return { credits, done };
  };
  return {
    // The entries of the list are answers of the core also, so a selection in
    // the menu needs no request.
    addList(list) {
      for (const g of list) for (const r of g.roles) answers.set(creditKey(r.name, g.name), { choice: { group: g.name, role: r.name }, group: g.name });
    },
    // The answer for a credit, or `undefined` before the core answers.
    get: (role, group) => (trimmed(role) === '' && trimmed(group) === '' ? NOT_FOUND : answers.get(creditKey(role, group))),
    // A credit that an open request has does not go into a second request.
    ask(credits) {
      return Promise.all(credits.map(({ role, group }) => {
        const key = creditKey(role, group);
        if (!open.has(key)) {
          batch ??= start();
          batch.credits.set(key, { role: role ?? '', group: group ?? '' });
          open.set(key, batch.done);
        }
        return open.get(key);
      }));
    },
  };
}

// The names of the list for the lines and sentences of the page (musicindex
// ADR 0162 R-LANG-10 item 4). `app.js` gives the source one time for the page.
// With no source, and until the core answers, a text of the feed shows.
let nameSource = null;
export function setRoleNames(source) { nameSource = source; }

// The shown name of a role of a feed. `group` is the group of the credit, and
// it selects the name of a role that more than one group has (item 5). A role
// that is not of the list shows as the feed gives it (item 6).
export function roleName(role, group = null) {
  const text = trimmed(role);
  return text === '' ? '' : (nameSource?.role(text, group) ?? text);
}

export function groupName(group) {
  const text = trimmed(group);
  return text === '' ? '' : (nameSource?.group(text) ?? text);
}

// The text of a role or a group for a comparison, as `normal_name` of the core:
// the letter case and the number of spaces have no effect.
export const compared = (text) => trimmed(text).replace(/\s+/g, ' ').toLowerCase();

// The feed value of a group, for a comparison. It is the `name` of the list for
// a group of the list, so the language of the reader has no effect on it.
export function groupKey(group) {
  const text = trimmed(group);
  return text === '' ? '' : compared(nameSource?.groupValue(text) ?? text);
}

// The shown names of a list of `{ role, group }`, each name one time.
export const roleNamesOf = (roles) => [...new Set((roles || []).map(({ role, group }) => roleName(role, group)).filter(Boolean))];

const entryOf = (list, found) => {
  const group = found?.choice && list.find((g) => g.name === found.choice.group);
  return group ? { group, role: group.roles.find((r) => r.name === found.choice.role) } : null;
};

// The source of the names. A name that the core did not give yet goes into
// one request with the other names of the draw. `changed` then draws the page
// again. After a failed request the text of the feed stays, and a later draw
// asks again.
export function roleNames(loadList, finder, changed) {
  let list = [];
  let batch = null;
  const waiting = new Set();
  const answer = async (credits) => {
    try {
      list = await loadList();
      if (list.length === 0) return;
      await finder.ask([...credits.values()].filter((c) => finder.get(c.role, c.group) === undefined));
      changed();
    } catch {
      // The text of the feed stays.
    } finally {
      for (const key of credits.keys()) waiting.delete(key);
    }
  };
  const find = (role, group) => {
    const found = list.length > 0 ? finder.get(role, group) : undefined;
    const key = creditKey(role, group);
    if (found === undefined && !waiting.has(key)) {
      if (batch === null) {
        const credits = new Map();
        batch = credits;
        Promise.resolve().then(() => { batch = null; return answer(credits); });
      }
      waiting.add(key);
      batch.set(key, { role, group });
    }
    return found;
  };
  const groupOf = (group) => {
    const found = find('', group);
    return found && list.find((g) => g.name === found.group);
  };
  return {
    role: (role, group) => entryOf(list, find(role, group))?.role.shown,
    group: (group) => groupOf(group)?.shown,
    groupValue: (group) => groupOf(group)?.name,
  };
}

// The value of the menu: `group|role` of the list entry, `other` for a role
// that is not of the list, and empty text for no role. `found` is the answer
// of the core for the credit.
export function roleChoice(role, found) {
  if (trimmed(role) === '') return '';
  return found.choice ? `${found.choice.group}|${found.choice.role}` : OTHER;
}

// The value that the menu shows, or `undefined` while the core has no answer.
// `own` is the last credit that the menu gave, `{ key, other }`. `other` tells
// that the user selected "Other role…". For its own credit the menu keeps the
// field "Other role" until the answer comes. A credit from a different place,
// such as a selected person, never shows the entry of the credit before it.
export function menuChoice(role, group, found, own) {
  const mine = own !== null && own.key === creditKey(role, group);
  if (mine && (own.other || !found)) return OTHER;
  return found ? roleChoice(role, found) : undefined;
}

// The role and the group, with their feed values, for a value of the menu.
// It gives `null` for `other` and for no value.
export function fromChoice(value, list) {
  if (!value || value === OTHER) return null;
  const at = value.indexOf('|');
  if (at < 0) return null;
  const group = value.slice(0, at);
  const role = value.slice(at + 1);
  return list.some((g) => g.name === group && g.roles.some((r) => r.name === role)) ? { role, group } : null;
}

// The options of the menu: one entry for each group, then "Other role…".
// The core gives `creditRoles` with the `name` values of the list.
export function roleOptions(list, creditRoles = []) {
  const inFeeds = [];
  const seen = new Set();
  for (const group of list) {
    for (const role of group.roles) {
      const pair = creditRoles.find((entry) => entry.group === group.name && entry.role === role.name);
      const key = `${group.name}|${role.name}`;
      if (pair && !seen.has(key)) {
        seen.add(key);
        const multipleGroups = list.filter((g) => g.roles.some((r) => r.name === role.name)).length > 1;
        inFeeds.push([`${group.name}|${role.name}`, multipleGroups ? `${role.shown} (${group.shown})` : role.shown]);
      }
    }
  }
  return {
    groups: [
      ...(inFeeds.length ? [{ label: t('roles-in-your-feeds'), options: inFeeds }] : []),
      ...list.map((g) => ({ label: g.shown, options: g.roles.map((r) => [`${g.name}|${r.name}`, r.shown]) })),
    ],
    other: [OTHER, otherRole()],
  };
}

// The value and the options of the menu "Group" of an other role. `found` is
// the answer of the core, and it is absent until the core answers. A group
// that is not of the list is one more option, so the menu shows it as the feed
// gives it (R-LANG-10 item 6).
export function groupChoice(group, list, found) {
  const options = list.map((g) => [g.name, g.shown]);
  const value = found?.group ?? trimmed(group);
  const listed = value === '' || options.some(([name]) => name === value);
  return { value, options: listed ? options : [...options, [value, value]] };
}

// The text of a role and a group for a summary line. A sent group shows also
// when it is not a group of the role, because the feed has it. The line shows
// the text of the feed until the core gives `found`.
export function roleSummary(role, group, list, found = NOT_FOUND) {
  const known = list.find((g) => g.name === found.group);
  const sent = known ? known.shown : trimmed(group);
  const entry = entryOf(list, found);
  if (entry) return `${entry.role.shown} · ${sent || entry.group.shown}`;
  return [trimmed(role), sent].filter(Boolean).join(' · ');
}
