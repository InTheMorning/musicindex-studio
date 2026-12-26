// The connected apps model (ADR 0110, task 073e, ADR 0042).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { CONFIRMS, confirmButtons } from '../ui/confirms.js';
import {
  appRowLines, pairingPhase, pairingNotice, doneRemovesApp, feedGrantRows, feedGrantChoices, pairingNext, feedGrantPermissions, draftBlockedNotice,
} from '../ui/apps.js';
import { shownSource } from './shown.mjs';

const timeText = (s) => `t${s}`;
const clockText = (s) => `c${s}`;
const active = {
  id: 1, name: 'Live Publisher', state: 'active', short_key: 'npub1lp7w…9k2q',
  live_value_origin: 'wss://live.musicindex.org', last_used_at: null, last_address: null, shows: [],
};

test('a waiting app shows no key and the time when the code ends (screen 7)', () => {
  const lines = appRowLines({ id: 2, name: 'Laptop', state: 'waiting', code_expires_at: 90, shows: [] }, timeText, clockText);
  assert.equal(lines.key, 'No key yet');
  assert.equal(lines.status, 'Waiting for the app. The pairing text works until c90.');
  assert.equal(lines.address, null);
  assert.equal(lines.connectAgain, false);
});

test('an app that paired and has no show shows screen 6c lines', () => {
  const lines = appRowLines(active, timeText, clockText);
  assert.equal(lines.key, 'npub1lp7w…9k2q');
  assert.equal(lines.status, 'No feed grant yet');
  assert.equal(lines.address, 'wss://live.musicindex.org');
});

test('an app with shows gives the count and the last use (screen 7)', () => {
  const used = { ...active, shows: [{ grant_id: 1 }], last_used_at: 5, last_address: '203.0.113.7' };
  assert.equal(appRowLines(used, timeText, clockText).status, '1 feed grant · Last used t5 from 203.0.113.7');
  const two = { ...active, shows: [{ grant_id: 1 }, { grant_id: 2 }], last_used_at: 5 };
  assert.equal(appRowLines(two, timeText, clockText).status, '2 feed grants · Last used t5');
  assert.equal(appRowLines({ ...active, shows: [{ grant_id: 1 }] }, timeText, clockText).status, '1 feed grant · Not used yet');
});

test('an app with a token shows Connect Again and the text of screen 8', () => {
  const lines = appRowLines({ id: 3, name: 'Old', state: 'token', shows: [] }, timeText, clockText);
  assert.equal(lines.connectAgain, true);
  assert.equal(lines.key, 'Token from before key pairs');
  assert.equal(lines.status, 'Studio no longer accepts tokens.');
});

test('the pairing phase follows the poll', () => {
  assert.equal(pairingPhase({ state: 'waiting' }), 'waiting');
  assert.equal(pairingPhase({ state: 'active' }), 'connected');
  assert.equal(pairingPhase(null), 'ended');
});

test('the pairing text is in the notice only while the app waits (screen 6b)', () => {
  const made = { id: 1, name: 'Live Publisher (studio PC)', pairingText: 'https://s.example#pair=K7M2-Q9XD' };
  const waiting = pairingNotice(made, 'waiting');
  assert.equal(waiting.text, made.pairingText);
  assert.equal(waiting.copy, true);
  assert.match(waiting.hint, /Done before that ends the pairing text\./);
  assert.match(waiting.hint, /15 minutes/);
  assert.equal(doneRemovesApp('waiting'), true);
});

test('after the pairing the notice gives the lines of screen 6c and no pairing text', () => {
  const made = { id: 1, name: 'Live Publisher (studio PC)', pairingText: 'https://s.example#pair=K7M2-Q9XD' };
  const done = pairingNotice(made, 'connected');
  assert.equal(done.title, 'Live Publisher (studio PC) is connected');
  assert.equal(done.hint, 'Compare the key with the key that the app shows. If the app did not connect, select Remove.');
  assert.equal(done.text, null);
  assert.equal(done.copy, false);
  assert.equal(doneRemovesApp('connected'), false);
  const ended = pairingNotice(made, 'ended');
  assert.equal(ended.text, null);
  assert.equal(doneRemovesApp('ended'), false);
  assert.ok(!JSON.stringify([done, ended]).includes('K7M2'));
});

test('the pairing text uses SecretInput and goes to no other place (ADR 0110 item 7)', () => {
  const app = shownSource('app.js');
  const start = app.indexOf('function ConnectedAppsPanel');
  const panel = app.slice(start, app.indexOf('\n}\n', start));
  assert.match(panel, /<\$\{SecretInput\} id="app-pairing-text"/,
    'ADR 0110 item 7: the pairing text must be in a SecretInput. Use the component of app.js.');
  assert.ok(!/document\.title|history\.(push|replace)State|location\.(hash|href)\s*=|new Notification/.test(panel),
    'ADR 0110 item 7: the pairing text must not go to the address, the title or a notification.');
  const writes = panel.match(/clipboard\.writeText/g) || [];
  assert.equal(writes.length, 1, 'ADR 0110 item 7: Studio writes to the clipboard only from Copy.');
  assert.ok(!/has_key|made\.token|newAppToken/.test(panel),
    'ADR 0110 item 37: the app panel keeps no code of the token protocol. Delete it.');
});

test('feed grant rows show each active app, its origin and Remove', () => {
  const grant = { id: 3, app_id: 1, app_name: 'HitIt', live_value_origin: 'wss://live.example', ended_at: null };
  assert.deepEqual(feedGrantRows([grant, { ...grant, id: 4, ended_at: 9 }, { ...grant, id: 5, legacy: true }]),
    [{ ...grant, name: 'HitIt', removeLabel: 'Remove' }]);
  assert.deepEqual(feedGrantRows(), []);
});

test('the feed grant menu omits waiting apps and apps with an active grant', () => {
  const apps = [active, { ...active, id: 2, name: 'Other' }, { ...active, id: 3, state: 'waiting' },
    { ...active, id: 4, state: 'token' }];
  const grants = [{ app_id: 1, ended_at: null }, { app_id: 2, ended_at: 7 }];
  assert.deepEqual(feedGrantChoices(apps, grants), [{ value: '2', text: 'Other', origin: active.live_value_origin }]);
  assert.deepEqual(feedGrantChoices([], []), []);
  assert.equal(feedGrantChoices([active, { ...active, id: 2 }])[1].text, `${active.name} · ${active.short_key}`);
});

test('Review has no grant control and approval uses the feed grant routes', () => {
  const editor = shownSource('editor.js');
  const review = editor.slice(editor.indexOf('function DraftToolbar'), editor.indexOf('function DraftToolbar') + 40000);
  assert.doesNotMatch(editor, /GrantChecks|grantControl|diff\.grants|grant_apps/);
  assert.doesNotMatch(review, /Let an App Manage Live Shows/);
  assert.match(editor, /<\$\{FeedConnectedApps\}/);
  assert.match(editor, /body: \{ app_id: Number\(choice.value\) \}/);
  assert.match(editor, /CONFIRMS.removeFeedGrant\(grant.name\)/);
});

test('the pairing notice directs the user to the Live Shows tab of a feed', () => {
  assert.equal(pairingNext(), 'To allow live show changes, open the Live Shows tab of a feed.');
  const app = shownSource('app.js');
  assert.match(app, /\$\{pairingNext\(\)\}/);
  assert.match(app, /api\(`\/apps\/\$\{app.id\}\/grants`\)/);
});

test('the approval names each permitted operation, including payments and deletion', () => {
  assert.equal(feedGrantPermissions().length, 6);
  assert.ok(feedGrantPermissions().some((text) => text.includes('payment recipients')));
  assert.ok(feedGrantPermissions().some((text) => text.includes('Delete planned or ended')));
});

test('the draft notice names the feed grant and app', () => {
  const n = draftBlockedNotice({ app_name: 'HitIt' });
  assert.equal(n.title, 'The feed grant of HitIt cannot be used while this draft has changes');
  assert.equal(n.text, 'Write or discard the draft to allow live show changes. Select Review to write it.');
  assert.equal(draftBlockedNotice({ app_name: null }).title, 'The feed grant of the app cannot be used while this draft has changes');
});

test('feed grant removal names the app and keeps Cancel as the safe action', () => {
  const confirm = CONFIRMS.removeFeedGrant('HitIt');
  assert.equal(confirm.title, 'Remove the grant of “HitIt”?');
  assert.equal(confirm.action, 'Remove');
  assert.equal(confirm.role, 'destructive');
  const buttons = confirmButtons(confirm);
  assert.equal(buttons[0].label, 'Remove');
  assert.equal(buttons.at(-1).label, 'Cancel');
  assert.equal(buttons.at(-1).focus, true);
});
