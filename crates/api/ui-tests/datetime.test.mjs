// The date and time models (ADR 0093, ADR 0042).
process.env.TZ = 'Europe/Berlin';
const { test } = await import('node:test');
const assert = (await import('node:assert/strict')).default;
const { readFileSync, readdirSync } = await import('node:fs');
import { shownSource } from './shown.mjs';
const { localInputToIso, isoToLocalInput, offsetText, zoneHint, nowInput, unreadDateHint, splitLocalInput, joinLocalInput, hourOptions, minuteOptions, clockTime, displayDateTime } =
  await import('../ui/datetime.js');

test('the offset comes from the selected date', () => {
  assert.equal(localInputToIso('2026-03-28T12:00'), '2026-03-28T12:00:00+01:00');
  assert.equal(localInputToIso('2026-03-30T12:00'), '2026-03-30T12:00:00+02:00');
  assert.equal(localInputToIso('2026-10-30T20:00'), '2026-10-30T20:00:00+01:00');
});

test('an empty or incorrect value gives null', () => {
  assert.equal(localInputToIso(''), null);
  assert.equal(localInputToIso('not a time'), null);
  assert.equal(localInputToIso(null), null);
  assert.equal(localInputToIso('2026-02-31T10:00'), null);
});

test('the local input and the ISO text convert back', () => {
  assert.equal(isoToLocalInput('2026-10-18T00:00:00.000Z'), '2026-10-18T02:00');
  const v = '2026-10-30T20:00';
  assert.equal(isoToLocalInput(localInputToIso(v)), v);
  assert.equal(isoToLocalInput('x'), '');
  assert.equal(isoToLocalInput(null), '');
});

test('the offset text', () => {
  assert.equal(offsetText(60), 'UTC+01:00');
  assert.equal(offsetText(-330), 'UTC-05:30');
  assert.equal(offsetText(0), 'UTC+00:00');
});

test('the zone hint', () => {
  const now = new Date('2026-01-15T12:00:00Z');
  assert.equal(zoneHint('2026-07-01T12:00:00+02:00', 'Europe/Berlin', now), 'Europe/Berlin, UTC+02:00');
  assert.equal(zoneHint(null, 'Europe/Berlin', now), 'Europe/Berlin, UTC+01:00');
});

test('the value of Now has the precision of one minute', () => {
  assert.equal(nowInput(new Date('2026-10-30T19:00:45Z')), '2026-10-30T20:00');
});

test('the hint of a date that the core cannot read', () => {
  assert.equal(unreadDateHint('last Tuesday'),
    'The feed has the date “last Tuesday”. Studio cannot read it. Select a time to replace it.');
});

test('the date and the two time menus split and join a value (ADR 0310 items 1 and 2)', () => {
  assert.deepEqual(splitLocalInput('2026-09-26T01:20'), { date: '2026-09-26', hour: '01', minute: '20' });
  assert.deepEqual(splitLocalInput(''), { date: '', hour: '', minute: '' });
  assert.equal(joinLocalInput('2026-09-26', '13', '05'), '2026-09-26T13:05');
  assert.equal(joinLocalInput('2026-09-26', '', ''), '2026-09-26T00:00');
  assert.equal(joinLocalInput('', '13', '05'), '');
  assert.equal(localInputToIso(joinLocalInput('2026-03-30', '12', '00')), '2026-03-30T12:00:00+02:00');
});

test('the hour menu has 24 hours and the minute menu has 60 minutes', () => {
  const hours = hourOptions('en-US');
  assert.equal(hours.length, 24);
  assert.deepEqual(hours[0], ['00', '12 AM']);
  assert.deepEqual(hours[13], ['13', '1 PM']);
  assert.equal(hourOptions('en-GB')[13][1], '13');
  const minutes = minuteOptions();
  assert.equal(minutes.length, 60);
  assert.deepEqual(minutes[5], ['05', '05']);
});

test('only DateTimeField of app.js has a date input, and no file has a datetime-local input', () => {
  const dir = new URL('../ui/', import.meta.url);
  for (const name of readdirSync(dir).filter((n) => n.endsWith('.js'))) {
    const text = readFileSync(new URL(name, dir), 'utf8');
    assert.equal((text.match(/type="datetime-local"/g) || []).length, 0,
      `ADR 0310 item 1: ${name} has a datetime-local input. Its time part fails in WebKitGTK. Use DateTimeField of app.js.`);
    const count = (text.match(/type="date"/g) || []).length;
    const allowed = name === 'app.js' ? 1 : 0;
    assert.equal(count, allowed,
      `ADR 0093 item 1, ADR 0310 item 1: ${name} makes a date field of its own. Use DateTimeField of app.js.`);
  }
});

test('a date shows the day, the short month name and the year, and a date text keeps its day', async () => {
  const { displayDate } = await import('../ui/datetime.js');
  const rule = 'musicindex ADR 0085 R-DATE-1 item 1: displayDate and displayDateTime in datetime.js give the day, the short month name and the year.';
  assert.equal(displayDate('2026-12-01', 'en-US'), 'Dec 1, 2026', rule);
  assert.equal(displayDate('2026-12-01T23:30:00-08:00', 'en-US'), 'Dec 1, 2026', rule);
  // The style "medium" gives "01.12.2026" in German, with no month name.
  assert.equal(displayDate('2026-12-01', 'de-DE'), '1. Dez. 2026', rule);
  assert.match(displayDateTime(new Date(2026, 11, 1, 12), 'de-DE'), /^1\. Dez\. 2026, 12:00$/, rule);
  assert.match(displayDateTime(new Date(2026, 11, 1, 12), 'en-US'), /^Dec 1, 2026, 12:00\sPM$/, rule);
  // A date text with no time has no time to show.
  assert.equal(displayDateTime('2026-12-01', 'en-US'), 'Dec 1, 2026', rule);
  // A value that is not a full date gives no text.
  for (const bad of ['invalid', '2026', '2026-12', '2026-02-31', '2026-12-01Tgarbage', '', null, undefined, Number.NaN]) {
    assert.equal(displayDate(bad, 'en-US'), null, `${rule} The value ${String(bad)} is not a date.`);
    assert.equal(displayDateTime(bad, 'en-US'), null, `${rule} The value ${String(bad)} is not a date.`);
  }
  // A date text keeps its calendar day to the west and to the east of UTC.
  const zone = process.env.TZ;
  try {
    for (const other of ['America/Toronto', 'Pacific/Kiritimati']) {
      process.env.TZ = other;
      assert.equal(displayDate('2026-12-01', 'en-US'), 'Dec 1, 2026', `${rule} The zone is ${other}.`);
      assert.equal(displayDate('2026-12-01T00:00:00Z', 'en-US'), 'Dec 1, 2026', `${rule} The zone is ${other}.`);
      assert.equal(displayDateTime('2026-12-01', 'en-US'), 'Dec 1, 2026', `${rule} The zone is ${other}.`);
    }
  } finally {
    process.env.TZ = zone;
  }
});

test('no module formats a date with a style that can give a month number', () => {
  const folder = new URL('../ui/', import.meta.url);
  for (const name of readdirSync(folder).filter((file) => file.endsWith('.js'))) {
    const source = readFileSync(new URL(name, folder), 'utf8');
    // `\)\.toLocaleString\(\)` is the text of a `Date` that a call made. A number has its own text.
    assert.doesNotMatch(source, /dateStyle:|toLocaleDateString\(\)|\)\.toLocaleString\(\)/,
      `musicindex ADR 0085 R-DATE-1 item 1: ${name} formats a date with no month name. Use displayDate or displayDateTime of datetime.js.`);
  }
});

test('the track date field explains the publication date and the sort order', async () => {
  const { trackPublicationNote } = await import('../ui/datetime.js');
  assert.equal(trackPublicationNote(),
    'This is the release date of the track. Some apps sort the tracks by this date.');
  const editor = shownSource('editor.js');
  assert.match(editor, /note=\$\{trackPublicationNote\(kind\)\}/);
});

test('each date, time, list and number uses the language of the page', () => {
  const folder = new URL('../ui/', import.meta.url);
  for (const name of readdirSync(folder).filter((file) => file.endsWith('.js') && file !== 'text.js' && file !== 'datetime.js')) {
    const source = readFileSync(new URL(name, folder), 'utf8');
    const found = source.match(/\.toLocale(?:Date|Time)?String\(|\bIntl\.\w+\((?!\)\.resolvedOptions\(\)\.timeZone)|\.toFixed\(/g) ?? [];
    assert.deepEqual(found, [], `musicindex ADR 0162 R-LANG-5: ${name} makes a date, a time, a list or a number itself. `
      + 'Use datetime.js for a date or a time, and text.js for a list or a number.');
  }
});

test('a clock time and a date with seconds use the language of the page', () => {
  const time = new Date(2026, 11, 1, 14, 5, 9);
  assert.match(clockTime(time), /^2:05\sPM$/);
  assert.match(clockTime(time.getTime(), { seconds: true }), /^2:05:09\sPM$/);
  assert.equal(clockTime(time, {}, 'fr'), '14:05');
  assert.match(displayDateTime(time, undefined, { seconds: true }), /^Dec 1, 2026, 2:05:09\sPM$/);
});
