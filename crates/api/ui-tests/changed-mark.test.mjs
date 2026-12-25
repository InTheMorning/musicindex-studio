import test from 'node:test';
import assert from 'node:assert/strict';
import { NOT_SAVED_MARK, STATE_MARKS } from '../ui/outsidecheck.js';
import { changedPlacesWithCids, isChangedEntry, isChangedField } from '../ui/people.js';
import { changeCount } from '../ui/changemark.js';

test('unsaved pencils use the changed tone', () => {
  const message = 'ADR 0280 item 15: use the changed tone for unsaved pencils. Set both marks to changed.';
  assert.equal(NOT_SAVED_MARK.tone, 'changed', message);
  assert.equal(STATE_MARKS.pending.tone, 'changed', message);
});

test('editor marks use changed draft paths', () => {
  const model = {
    author: 'Release alias',
    image: 'cover.jpg',
    txts: [{ _cid: 'key', purpose: 'npub', value: 'npub1' }],
    items: [{
      _cid: 'track', duration: '1:00', pub_date: '2026-11-30', explicit: 'no',
      season: { value: '1', name: null },
      images: [{ _cid: 'art' }], alternate_enclosures: [{ _cid: 'alt' }],
      transcripts: [{ _cid: 'lyrics', media_type: 'text/plain', rel: 'captions' }],
    }],
    language: 'en', owner: { name: 'Owner', email: 'owner@example.test' },
    keywords: 'music', locked: { value: 'yes', owner: 'owner@example.test' },
    managing_editor: 'Editor', web_master: 'Webmaster',
  };
  const changed = changedPlacesWithCids({
    fields: [
      'author', 'image', 'txts/0/value', 'items/0/duration', 'items/0/pub_date',
      'items/0/explicit', 'items/0/season/value', 'items/0/transcripts/0/media_type',
      'items/0/transcripts/0/rel', 'language', 'owner/name', 'owner/email', 'keywords',
      'locked/value', 'locked/owner', 'managing_editor', 'web_master',
    ],
    new_entries: ['items/0/images/0', 'items/0/alternate_enclosures/0'],
    removed_from: [],
  }, model);
  const message = 'ADR 0280 item 12: mark each changed field. Pass its core path to the editor control.';
  for (const path of [
    'author', 'image', 'txts/key/value', 'items/track/duration', 'items/track/pub_date',
    'items/track/explicit', 'items/track/season/value', 'items/track/transcripts/lyrics/media_type',
    'items/track/transcripts/lyrics/rel', 'language', 'owner/name', 'owner/email', 'keywords',
    'locked/value', 'locked/owner', 'managing_editor', 'web_master',
  ]) assert.equal(isChangedField(path, changed), true, message);
  assert.equal(isChangedEntry('items/track/images', changed), true,
    'ADR 0280 item 13: mark artwork with a changed image entry. Use its list path.');
  assert.equal(isChangedEntry('items/track/alternate_enclosures/alt', changed), true,
    'ADR 0280 item 13: mark a new alternate enclosure. Use its entry path.');
});

test('a listing control counts one time', () => {
  const fix = 'ADR 0375 item 39: the core gives one computed place for each listing control. Read it in countedPlaces.';
  const model = { itunes_block: 'Yes', blocks: [{ _cid: 'all', value: 'yes' }, { _cid: 'one', id: 'spotify', value: 'yes' }] };
  const both = changedPlacesWithCids({ computed: ['itunes_block', 'blocks/1'] }, model);
  assert.equal(changeCount('itunes_block', both), 1, fix);
  assert.equal(changeCount('blocks', both), 1, fix);
});
