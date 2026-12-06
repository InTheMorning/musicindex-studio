import { roleWord, HEADINGS } from './shell.js';

const HEADING_OF = Object.fromEntries(HEADINGS);

const titleOf = (feed) => feed?.title || feed?.path || 'Untitled feed';
const heading = (role) => HEADING_OF[role] || 'No role';
const article = (word) => /^[aeiou]/i.test(word) ? 'an' : 'a';

// The sheet text joins the route result with feed names. It does not compare feeds (ADR 0321 item 128).
export function roleMovesModel(result, feeds, page, roles, custom = false) {
  if (!result) return null;
  const byId = new Map((feeds || []).map((feed) => [Number(feed.id), feed]));
  const name = titleOf(page);
  const selected = roles || [];
  const menuRole = !custom && selected.length === 1;
  const word = menuRole ? roleWord(selected[0]).toLowerCase() : null;
  const lines = [];
  if (result.role_before !== result.role_after) {
    lines.push(`In the Catalog, ${name} moves from “${heading(result.role_before)}” to “${heading(result.role_after)}”.`);
  }
  for (const parent of result.parents || []) {
    const feed = titleOf(byId.get(Number(parent.feed)));
    for (const id of parent.no_longer_below || []) {
      lines.push(`${feed} is no longer below ${titleOf(byId.get(Number(id)))}.`);
    }
    for (const id of parent.now_below || []) {
      lines.push(`${feed} is now below ${titleOf(byId.get(Number(id)))}.`);
    }
  }
  lines.push('Undo in the bar puts back the role.');
  return {
    title: menuRole ? `Make ${name} ${article(word)} ${word}?` : `Change the roles of ${name}?`,
    lines,
    action: menuRole ? `Make ${roleWord(selected[0])}` : 'Change Roles',
  };
}
