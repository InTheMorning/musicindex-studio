// Task 188, ADR 0223 item 8, and task 193, ADR 0226 items 7 and 8: the narrow
// root page and one tap to a release.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { openFeedView, widthNav } from '../ui/shell.js';
import { shownSource } from './shown.mjs';

const app = shownSource('app.js');
const root = { name: 'root' };
const releases = { name: 'overview' };

test('a feed opens as the feed view at each width', () => {
  assert.deepEqual(openFeedView(5, true), { name: 'feed', id: 5 });
  assert.deepEqual(openFeedView(5, false), { name: 'feed', id: 5 });
});

test('the narrow stack of a feed is root, Overview, feed', () => {
  assert.deepEqual(widthNav({ name: 'feed', id: 5 }, true).entries, [root, releases, { name: 'feed', id: 5 }]);
});

test('the narrow stack of an outline is root, Overview, feed, outline', () => {
  const nav = widthNav({ name: 'outline', id: 5 }, true);
  assert.deepEqual(nav.entries, [root, releases, { name: 'feed', id: 5 }, { name: 'outline', id: 5 }]);
  assert.equal(nav.index, 3);
});

test('the outline view keeps its wide mapping to the feed view', () => {
  assert.deepEqual(widthNav({ name: 'outline', id: 5 }, false).entries, [{ name: 'feed', id: 5 }]);
});

test('ADR 0226 items 7 and 8: RootPage gives the full panel to LeftPanelFooter, as the wide panel does', () => {
  // rc.27 check finding 12: the narrow root page put People, File hosts and
  // Settings above the feed groups.
  const start = app.indexOf('function RootPage');
  const body = app.slice(start, app.indexOf('\n}\n', start));
  const fix = 'Render destinationRows(panel.top, go), then LeftPanelFooter with panel=${panel}, in RootPage of app.js.';
  assert.ok(body.indexOf('destinationRows(panel.top, go)') > -1, `ADR 0226 item 7: ${fix}`);
  assert.ok(body.indexOf('destinationRows(') < body.indexOf('<${LeftPanelFooter} panel=${panel}'), `ADR 0226 item 7: ${fix}`);
  assert.ok(!body.includes('panel.bottom'), `ADR 0226 item 8: RootPage must not split panel.bottom. ${fix}`);
});

test('ADR 0197 items 1 to 4: narrow feed tabs scroll', () => {
  const start = app.indexOf('export function PageTabs');
  const tabs = app.slice(start, app.indexOf('function Crumb', start));
  assert.match(tabs, /const scroll = narrow && \(!settings \|\| scrollNarrow\)/,
    'ADR 0197 item 1: use the scroll row for narrow feed tabs and callers that request it.');
  assert.match(tabs, /if \(scroll\) return [^\n]*<\$\{ScrollPageTabs\}[^\n]*\n[^]*if \(narrow \|\| !fit\)/,
    'ADR 0197 items 1 to 4: return ScrollPageTabs before the select menu in PageTabs.');
  assert.doesNotMatch(tabs, /‹ Catalog|MenuControl/,
    'ADR 0319 items 5 to 9: remove the Catalog button and the page menu from PageTabs.');
});

test('ADR 0319 items 5 to 9: the narrow feed head has the page menu', () => {
  const head = app.slice(app.indexOf('function NarrowFeedHead'), app.indexOf('function NarrowCheckLine'));
  assert.match(head, /<h1>[^]*<\$\{MenuControl\}[^]*'ellipsis'/,
    'ADR 0319 item 5: put the ellipsis menu after the name in NarrowFeedHead.');
  const feed = app.slice(app.indexOf('function EditableFeed'), app.indexOf('function FeedDetail'));
  assert.match(feed, /narrow \? html`<\$\{NarrowFeedHead\}[^]*menu=\$\{narrowHeadMenuItems\(feed, headMenu, musicIndexLink\)\}/,
    'ADR 0319 items 5 to 9: give the narrow menu items to NarrowFeedHead in EditableFeed.');
});

test('ADR 0319 items 1 to 3: only the write notice moves podping actions to its menu', () => {
  const start = app.indexOf('class="notice write-notice"');
  const notice = app.slice(start, app.indexOf('function PodpingLines', start));
  assert.match(notice, /<\$\{PodpingLines\} buttons=\$\{false\}/,
    'ADR 0319 item 1: pass buttons=false to PodpingLines in the write notice.');
  assert.ok(notice.indexOf('writeNoticeMenu(writeLayout)') > notice.indexOf('${writeLayout.dismiss}'),
    'ADR 0319 item 2: render writeNoticeMenu after Dismiss in the write notice.');
  assert.ok(!notice.includes('writeLayout.action'),
    'ADR 0319 item 2: remove the Check Again button from the write notice.');
  const moveLines = app.slice(0, start).match(/<\$\{PodpingLines\}[^>]+>/g) || [];
  assert.ok(moveLines.length > 0 && moveLines.every((line) => !line.includes('buttons=${false}')),
    'ADR 0319 item 1: keep the buttons of PodpingLines in the move notice.');
  const lines = app.slice(app.indexOf('function PodpingLines'), app.indexOf('function OutsidePanel'));
  assert.ok(lines.includes('buttons = true') && lines.includes("buttons && line.action ? ' has-action'")
    && lines.includes('${buttons && line.action && html`<button'),
    'ADR 0319 item 1: use buttons to control the line button and has-action in PodpingLines.');
});
