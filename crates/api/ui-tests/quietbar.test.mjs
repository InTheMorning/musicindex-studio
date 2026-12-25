import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { editorBarParts, quietBarOn, storeQuietBar } from '../ui/quietbar.js';
import { toolbarStatus } from '../ui/shell.js';
import { headMenuItems, narrowHeadMenuItems } from '../ui/movepages.js';

const parts = (quiet, draft, open = false) => editorBarParts(quiet, draft, toolbarStatus(draft), open);
const ALL = { undo: true, status: true, versions: true };
const CALM = { undo: false, status: false, versions: false };
const CHANGED = { undo: true, status: true, versions: false };
const saved = { status: 'saved', changed: false, canUndo: false, canRedo: false };

test('ADR 0305 item 33: with the switch off, the bar shows each control at all times', () => {
  const fix = 'ADR 0305 item 33: the switch "Quieter editor bar" is off. Give each part in editorBarParts.';
  assert.deepEqual(parts(false, saved), ALL, fix);
  assert.deepEqual(parts(false, { ...saved, changed: true, canUndo: true }), ALL, fix);
});

test('ADR 0305 item 37: with the switch on, Undo, Redo and the status show only with a change', () => {
  const fix = 'ADR 0305 item 37: correct editorBarParts for the switch "Quieter editor bar".';
  assert.deepEqual(parts(true, saved), CALM, fix);
  assert.deepEqual(parts(true, { ...saved, status: 'loading' }), CALM, fix);
  assert.deepEqual(parts(true, { ...saved, changed: true, canUndo: true }), CHANGED, fix);
  assert.deepEqual(parts(true, { ...saved, canRedo: true }), CHANGED, fix);
  assert.deepEqual(parts(true, { ...saved, canUndo: true }), CHANGED,
    `${fix} A change that saves at once has an Undo step and no draft change.`);
  assert.deepEqual(parts(true, { ...saved, status: 'waiting' }), CHANGED, fix);
  assert.deepEqual(parts(true, saved, true), CHANGED, `${fix} An open change set is a change.`);
});

test('ADR 0305 item 37: an error stays in the bar with the switch on', () => {
  const fix = 'ADR 0305 item 37: an error of the draft always shows. Correct editorBarParts.';
  assert.deepEqual(parts(true, { ...saved, status: 'failed' }), CHANGED, fix);
  assert.deepEqual(parts(true, { ...saved, stepError: 'Studio could not undo this step.' }), CHANGED, fix);
});

test('ADR 0305 item 37: the switch is off until the user sets it', () => {
  const values = new Map();
  const storage = { getItem: (key) => values.get(key) ?? null, setItem: (key, value) => values.set(key, value), removeItem: (key) => values.delete(key) };
  const fix = 'ADR 0305 item 37: the default of "Quieter editor bar" is off.';
  assert.equal(quietBarOn(storage), false, fix);
  storeQuietBar(true, storage);
  assert.equal(quietBarOn(storage), true, 'ADR 0305 item 37: storeQuietBar keeps the switch on.');
  storeQuietBar(false, storage);
  assert.equal(quietBarOn(storage), false, fix);
});

test('ADR 0305 item 37: with the switch on, the page menu has "Versions" before "Refresh"', () => {
  const fix = 'ADR 0305 item 37 and ADR 0317 item 6: add "Versions" in headMenuItems, and keep "Refresh" last.';
  const actions = [{ id: 'sign_to_label', label: 'Sign to a label…' }];
  const menu = headMenuItems(actions, { canRefresh: true, versions: true });
  assert.deepEqual(menu.map((entry) => [entry.id, entry.separatorBefore === true]), [['sign_to_label', false], ['versions', true], ['refresh', false]], fix);
  assert.deepEqual(headMenuItems([], { versions: true }), [{ id: 'versions', label: 'Versions', separatorBefore: false }], fix);
  assert.deepEqual(narrowHeadMenuItems({ medium: 'music', connector_id: 'host' }, headMenuItems([], { canRefresh: true, versions: true }), null)
    .map((entry) => [entry.id, entry.separatorBefore === true]), [['outline', false], ['versions', true], ['refresh', false]], fix);
});

test('ADR 0305 item 37: the switch reaches the bar and the page menu', () => {
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  const app = readFileSync(new URL('../ui/app.js', import.meta.url), 'utf8');
  const fix = 'ADR 0305 item 37: with no button "Versions" in the bar, the page menu must open its sheet.';
  assert.match(editor, /editorBarParts\(quietBarOn\(\), draft, status, showSet\)/, `${fix} DraftToolbar reads the switch.`);
  assert.match(editor, /addEventListener\(OPEN_VERSIONS, open\)/, `${fix} useOpenVersions listens to OPEN_VERSIONS.`);
  assert.match(editor, /useOpenVersions\(feedId, \(\) => setOpen\('versions'\)\)/, `${fix} DraftToolbar uses the listener.`);
  assert.match(app, /versions: quietBarOn\(\)/, `${fix} EditableFeed gives the switch to headMenuItems.`);
  assert.match(app, /entry\.id === 'versions' \? window\.dispatchEvent\(new CustomEvent\(OPEN_VERSIONS, \{ detail: \{ feedId: feed\.id \} \}\)\)/,
    `${fix} onHeadMenuSelect sends OPEN_VERSIONS.`);
});

test('ADR 0305 item 37: the undo keys do not depend on the buttons', () => {
  const editor = readFileSync(new URL('../ui/editor.js', import.meta.url), 'utf8');
  const toolbar = editor.slice(editor.indexOf('export function DraftToolbar'), editor.indexOf('// The undo and redo controls shared'));
  assert.match(toolbar, /\n {2}useUndoKeys\(draft\.undo, draft\.redo\);/,
    'ADR 0305 item 37: DraftToolbar calls useUndoKeys with no condition, also when the bar hides Undo and Redo.');
});
