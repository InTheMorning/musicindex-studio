// Each destination of the router has an entry in tools/pages.json, so that the
// page walk checks its fit (ADR 0376 item 146, musicindex ADR 0065 R-FIT-3).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { pageTabs } from '../ui/shell.js';
import { settingsTabs, personTabs, trackTabs } from '../ui/pages.js';
import { shownSource } from './shown.mjs';

const appText = shownSource('app.js');
const list = JSON.parse(readFileSync(new URL('../../../tools/pages.json', import.meta.url), 'utf8'));

// The views with tabs get one destination for each tab. A feed gets one
// destination for each tab of each kind of feed, and for the pages that have
// no tab: a track, a live show and a feed that Studio only follows.
const TABBED = { settings: settingsTabs(), person: personTabs() };
const KINDS = {
  release: { medium: 'music' },
  publisher: { medium: 'publisher' },
  playlist: { medium: 'musicL' },
  podcast: { medium: 'podcast', connector_id: 1 },
};

function destinations() {
  const views = new Set([...appText.matchAll(/view\.name === '([a-z-]+)'|name: '([a-z-]+)'/g)].map((m) => m[1] || m[2]));
  const out = [];
  for (const view of views) {
    if (view === 'feed') continue;
    if (TABBED[view]) out.push(...TABBED[view].map((tab) => `${view}:${tab.id}`));
    else out.push(view);
  }
  for (const [kind, feed] of Object.entries(KINDS)) {
    const tabs = pageTabs(feed, { name: 'feed', page: 'album' });
    assert.ok(tabs.length > 0, `pageTabs gives no tab for a ${kind}`);
    out.push(...tabs.map((tab) => `feed ${kind}:${tab.page}`));
  }
  out.push(...trackTabs().map((tab) => `feed track:${tab.id}`), 'feed live', 'feed followed', 'feed person');
  return out;
}

test('each destination of the router has an entry in tools/pages.json', () => {
  const covered = new Set(list.pages.map((entry) => entry.covers));
  const missing = destinations().filter((name) => !covered.has(name));
  assert.deepEqual(missing, [], `ADR 0376 item 143: no entry in tools/pages.json for ${missing.join(', ')}. `
    + 'Add an entry with these "covers" values and the drive-ui steps that open each page, then run the page walk.');
});

test('each entry of tools/pages.json has a name, a destination and open steps', () => {
  const names = new Set();
  for (const entry of list.pages) {
    assert.ok(entry.name && !names.has(entry.name), `ADR 0376 item 146: the name "${entry.name}" in tools/pages.json is empty or not unique.`);
    names.add(entry.name);
    assert.equal(typeof entry.covers, 'string', `ADR 0376 item 146: the entry "${entry.name}" in tools/pages.json has no "covers" value.`);
    assert.ok(Array.isArray(entry.open), `ADR 0376 item 146: the entry "${entry.name}" in tools/pages.json has no "open" steps.`);
  }
});
