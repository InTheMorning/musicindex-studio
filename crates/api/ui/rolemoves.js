import { HEADING_ROLES, catalogHeading, headingOf } from './shell.js';
import { t, tNodes } from './text.js';

// The heading of a level role, or null for a different value.
const headingName = (role) => HEADING_ROLES.includes(role) ? catalogHeading(role) : null;
const titleOf = (feed) => feed?.title || feed?.path || t('rolemoves-untitled-feed');

// The sheet text joins the route result with feed names. It does not compare feeds (ADR 0345 item 128).
export function roleMovesModel(result, feeds, page, roles, custom = false) {
  if (!result) return null;
  const byId = new Map((feeds || []).map((feed) => [Number(feed.id), feed]));
  const name = titleOf(page);
  const selected = roles || [];
  const menuRole = !custom && selected.length === 1;
  const lines = [];
  if (result.role_before !== result.role_after) {
    lines.push(t('rolemoves-in-the-catalog-moves', {
      name,
      from: headingName(result.role_before) || headingOf(page),
      to: headingName(result.role_after) || catalogHeading('other'),
    }));
  }
  for (const parent of result.parents || []) {
    const feed = titleOf(byId.get(Number(parent.feed)));
    for (const id of parent.no_longer_below || []) {
      lines.push(t('rolemoves-is-no-longer-below', { feed, parent: titleOf(byId.get(Number(id))) }));
    }
    for (const id of parent.now_below || []) {
      lines.push(t('rolemoves-is-now-below', { feed, parent: titleOf(byId.get(Number(id))) }));
    }
  }
  lines.push(tNodes('rolemoves-undo-in-the-bar-puts', { button: (words) => ({ strong: words }) }));
  return {
    title: menuRole ? t('rolemoves-make-a', { name, role: selected[0] }) : t('rolemoves-change-the-roles-of', { name }),
    lines,
    action: menuRole ? t('rolemoves-make', { role: selected[0] }) : t('rolemoves-change-roles'),
  };
}
