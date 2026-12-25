import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { mediumKind, isEditable, isRelease, otherFeedText, otherFeeds, podcastSections, podcastEpisodes,
  pageTabs, groupDestinations, releasesList, overviewModel, leftPanel } from '../ui/shell.js';
import { panelSet, startNotice } from '../ui/outsidecheck.js';
import { pageSequence, tierError } from '../ui/pages.js';
import { shownSource } from './shown.mjs';

const podcast = { id: 1, medium: 'podcast', title: 'Podcast', connector_id: 1 };

test('ADR 0324 gives a podcast its type, connector check, and read-only text', () => {
  assert.deepEqual(mediumKind('PODCAST'), { label: 'Podcast', dot: 'feed hollow' });
  assert.equal(isEditable(podcast), true);
  assert.equal(isEditable({ ...podcast, connector_id: null }), false);
  assert.equal(isRelease(podcast), false);
  assert.equal(otherFeedText({ ...podcast, connector_id: null }),
    'This podcast is not on a file host that Studio can write. Move it to a file host in Studio to edit it.');
});

test('ADR 0324 gives channel fields, live shows, payments, and read-only episodes without track pages', () => {
  const sections = podcastSections();
  assert.deepEqual(sections, pageSequence('podcast'));
  assert.equal(tierError('podcast', sections), null);
  assert.deepEqual(sections.find((section) => section.id === 'channel').fields, ['title', 'artwork', 'description', 'link']);
  assert.equal(sections.find((section) => section.id === 'episodes').editable, false);
  assert.equal(sections.some((section) => ['tracks', 'credits', 'publishers'].includes(section.id)), false);
  const tabs = pageTabs(podcast, { name: 'feed' });
  assert.deepEqual(tabs.map((tab) => tab.label), ['Podcast', 'Live Shows', 'Payments', 'Files', 'Settings']);
  assert.deepEqual(pageSequence('recipients').map((section) => section.id), ['payments', 'fundings']);
  const model = { items: [
    { guid: 'old', title: 'Old', pub_date: '2020-01-01T00:00:00Z' },
    { guid: 'missing', title: 'No date' },
    { guid: 'new', title: 'New', pub_date: '2026-01-01T00:00:00Z' },
  ] };
  assert.deepEqual(podcastEpisodes(model).map((row) => row.key), ['new', 'old', 'missing']);
  assert.equal(podcastEpisodes(model).some((row) => row.view || row.onEdit), false);
  const outline = leftPanel({ view: { name: 'feed', id: 1 }, feeds: [podcast], model, vaultOpen: true });
  assert.equal(JSON.stringify(outline).includes('track:'), false);
});

test('ADR 0324 puts Podcasts after Other feeds and after the playlists', () => {
  const video = { id: 2, medium: 'video', title: 'Video' };
  const playlist = { id: 3, medium: 'musicL', title: 'Playlist' };
  const feeds = [podcast, video, playlist];
  const rows = groupDestinations(feeds, { name: 'releases', group: 'podcasts' }, []);
  assert.deepEqual(rows.slice(-2).map((row) => [row.label, row.count]), [['Other feeds', 1], ['Podcasts', 1]]);
  assert.equal(rows.at(-1).current, true);
  assert.deepEqual(otherFeeds(feeds), [video]);
  assert.deepEqual(releasesList({ feeds, connectors: [], group: 'podcasts' }).rows.map((row) => row.id), [1]);
  const model = overviewModel({ feeds });
  assert.deepEqual(model.parts.map((part) => part.id), ['playlists', 'podcasts']);
  assert.deepEqual(model.parts.at(-1).headings[0].tiles.map((tile) => tile.id), [1]);
  assert.deepEqual(panelSet(feeds, 'podcasts'), [podcast]);
  assert.match(startNotice([podcast], { 1: 'choose' }).chooseText, /^1 podcast changed/);
  assert.equal(groupDestinations([video], { name: 'overview' }, []).some((row) => row.group === 'podcasts'), false);
  assert.equal(overviewModel({ feeds: [video] }).parts.some((part) => part.id === 'podcasts'), false);
  assert.equal(overviewModel({ feeds, query: 'absent' }).parts.some((part) => part.id === 'podcasts'), false);
});

test('ADR 0324 adds the podcast option and keeps the suggested medium selection', () => {
  const source = shownSource('app.js');
  assert.ok(source.includes('<option value="podcast">Podcast (podcast)</option>'));
  assert.ok(source.includes("setMedium(result.medium_problem?.suggested || '')"));
});
