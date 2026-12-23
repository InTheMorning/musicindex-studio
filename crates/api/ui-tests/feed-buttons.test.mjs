import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { statusInHead } from '../ui/shell.js';
import { headMenuItems, tabRowMenuItems, narrowHeadMenuItems } from '../ui/movepages.js';

test('ADR 0317: only a repeated status without an error can be hidden', () => {
  assert.equal(statusInHead({ text: 'No changes' }, 'No changes'), true,
    'ADR 0317 item 5: the page head shows the same status.');
  assert.equal(statusInHead({ text: 'Not saved', error: true }, 'Not saved'), false,
    'ADR 0317 item 5: an error must stay in the bar.');
  assert.equal(statusInHead({ text: 'Saving…' }, 'No changes'), false,
    'ADR 0317 item 5: a different status must stay in the bar.');
  assert.equal(statusInHead({ text: 'No changes' }, null), false,
    'ADR 0317 item 5: a status without page head text must stay in the bar.');
});

test('ADR 0317: Versions has an icon, an accessible name and a tooltip', () => {
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  const toolbar = editor.slice(editor.indexOf('export function DraftToolbar'), editor.indexOf('// ---- The editor pages'));
  const button = toolbar.match(/<button[^>]*aria-label="Versions"[^>]*>[\s\S]*?<\/button>/)?.[0] || '';
  for (const attribute of ['aria-label="Versions"', 'title="Versions"', 'name="history"', 'icon-text-button', 'class="button-icon"', 'class="button-text"']) {
    assert.ok(button.includes(attribute), `ADR 0317 item 2: Versions needs ${attribute}. Give the button in DraftToolbar its icon and text spans.`);
  }
});

test('ADR 0317: the head menu ends with Refresh on a feed that Studio can read again', () => {
  const actions = [{ id: 'sign_to_label', label: 'Sign to a Label…' }];
  const withMenu = headMenuItems(actions, { canRefresh: true });
  assert.deepEqual(withMenu.at(-1), { id: 'refresh', label: 'Refresh', disabled: false, separatorBefore: true },
    'ADR 0317 items 3 and 6: "Refresh" is the last item, after a separator. Add it in headMenuItems.');
  assert.deepEqual(headMenuItems([], { canRefresh: true }), [{ id: 'refresh', label: 'Refresh', disabled: false, separatorBefore: false }],
    'ADR 0317 item 6: a page without other items has a menu with only "Refresh", with no separator.');
  assert.deepEqual(headMenuItems([], { canRefresh: true, busy: true })[0], { id: 'refresh', label: 'Refreshing…', disabled: true, separatorBefore: false },
    'ADR 0317 item 3: while the read runs, the item says "Refreshing…" and is disabled.');
  assert.deepEqual(headMenuItems(actions, { canRefresh: false }), actions,
    'ADR 0317 item 3: a feed with no hosted version, or with a change from outside, has no "Refresh".');
});

test('ADR 0317: the page head has no Read Again button, and its menu shows for each feed', () => {
  const app = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  const start = app.indexOf('function EditableFeed');
  const head = app.slice(start, app.indexOf('<${ErrorNotice} error=${error}', start));
  assert.ok(!head.includes('Read Again</'), 'ADR 0317 item 3: the page head has no button Read Again. Use the menu item "Refresh".');
  assert.match(head, /headMenuItems\(publisher \? pageActions\(feed, feeds\) : \[\]/,
    'ADR 0317 item 6: each feed page builds its menu with headMenuItems, also a release and a playlist.');
  assert.match(head, /entry\.id === 'refresh' \? refresh\(\)/,
    'ADR 0317 item 3: the item "Refresh" calls refresh().');
});


test('ADR 0319 items 7 and 9: the tab row menu opens the outline', () => {
  const head = [{ id: 'refresh', label: 'Refresh', separatorBefore: false }, { id: 'other', label: 'Other' }];
  for (const [medium, label] of [['music', 'Tracks and Sections'], ['musicL', 'Sections'], ['podcast', 'Sections']]) {
    const feed = { medium, connector_id: 'host' };
    assert.deepEqual(tabRowMenuItems(feed, head), [
      { id: 'outline', label }, { ...head[0], separatorBefore: true }, head[1],
    ], 'ADR 0319 item 7: put the outline first in tabRowMenuItems. Add a separator before the head items.');
    assert.deepEqual(tabRowMenuItems(feed, []), [{ id: 'outline', label }],
      'ADR 0319 item 7: keep the outline item without head items in tabRowMenuItems.');
  }
  assert.strictEqual(tabRowMenuItems({ medium: 'publisher' }, head), head,
    'ADR 0319 item 9: give the publisher head menu unchanged in tabRowMenuItems.');
  assert.equal(head[0].separatorBefore, false,
    'ADR 0319 item 10: keep the wide head menu unchanged in tabRowMenuItems.');
});

test('ADR 0319: the narrow head menu gives the outline, the address and the Music Index link', () => {
  const fix = 'ADR 0319 items 5 to 9: append only available addresses and links in narrowHeadMenuItems.';
  const release = { medium: 'music', connector_id: 'host' };
  const refresh = { id: 'refresh', label: 'Refresh' };
  const link = { href: 'https://musicindex.example/feed', text: 'Open on musicindex.org' };
  assert.deepEqual(narrowHeadMenuItems(release, [refresh], null).map((entry) => entry.id), ['outline', 'refresh'], fix);
  assert.deepEqual(narrowHeadMenuItems(release, [], link).at(-1),
    { id: 'music-index', label: link.text, href: link.href, separatorBefore: true }, fix);
  assert.deepEqual(narrowHeadMenuItems(release, [], { href: null, text: 'Not in the index yet' }).at(-1),
    { id: 'music-index', label: 'Not in the index yet', disabled: true, separatorBefore: true },
    'ADR 0220 item 1: the text in place of the link is a menu item that does nothing. Fix narrowHeadMenuItems in crates/api/ui/movepages.js.');
  const addressed = { ...release, public_url: 'https://artist.example/feed.xml' };
  assert.deepEqual(narrowHeadMenuItems(addressed, [], null).at(-1),
    { id: 'copy-address', label: 'Copy the Feed Address', separatorBefore: true }, fix);
  const readOnly = { medium: 'podcast', public_url: 'https://artist.example/feed.xml', connector_id: null };
  assert.deepEqual(narrowHeadMenuItems(readOnly, [], link).map((entry) => [entry.id, entry.separatorBefore]),
    [['copy-address', false], ['music-index', false]], 'ADR 0319 item 7: give no separator before the first item of the menu in narrowHeadMenuItems.');
  assert.deepEqual(narrowHeadMenuItems(addressed, [], link).slice(1).map((entry) => [entry.id, entry.separatorBefore]),
    [['copy-address', true], ['music-index', false]], fix);
});
