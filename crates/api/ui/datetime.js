// The date and time models (ADR 0093, ADR 0042). This module has no Preact
// and no browser state. The Node tests in `ui-tests/datetime.test.mjs`
// examine it. The time zone is the zone of the process that runs it.

import { t, textLanguage } from './text.js';

const pad = (n) => String(n).padStart(2, '0');

// The offset text of a number of minutes east of UTC, such as `+01:00`.
function offsetSuffix(minutes) {
  const sign = minutes < 0 ? '-' : '+';
  const abs = Math.abs(minutes);
  return `${sign}${pad(Math.floor(abs / 60))}:${pad(abs % 60)}`;
}

// The local offset, in minutes east of UTC, at the time of a `Date`.
function localOffset(time) {
  return -time.getTimezoneOffset();
}

// RFC 3339 text from the value of a `datetime-local` field, such as
// `2026-10-30T20:00`. The offset is the local offset of that date. An empty
// or incorrect value gives null.
export function localInputToIso(value) {
  if (typeof value !== 'string') return null;
  const match = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2})$/.exec(value);
  if (!match) return null;
  const [year, month, day, hour, minute] = match.slice(1).map(Number);
  const time = new Date(year, month - 1, day, hour, minute);
  if (Number.isNaN(time.getTime())) return null;
  // A date such as 2026-02-31 moves to another day. Refuse it.
  if (time.getFullYear() !== year || time.getMonth() !== month - 1 || time.getDate() !== day) return null;
  return `${value}:00${offsetSuffix(localOffset(time))}`;
}

// The value of a `datetime-local` field from ISO 8601 text, in local time.
// A text that is not a time gives an empty text.
export function isoToLocalInput(text) {
  if (!text) return '';
  const time = new Date(text);
  if (Number.isNaN(time.getTime())) return '';
  return `${time.getFullYear()}-${pad(time.getMonth() + 1)}-${pad(time.getDate())}T${pad(time.getHours())}:${pad(time.getMinutes())}`;
}

// The text of an offset in minutes, such as `UTC+01:00`.
export function offsetText(minutes) {
  return `UTC${offsetSuffix(minutes)}`;
}

// The hint below a field: the zone name and the offset. The offset is the
// local offset of `iso`, or of the `Date` `now` when `iso` is null or not a
// time. The caller gives the zone name.
export function zoneHint(iso, zone, now) {
  let time = iso ? new Date(iso) : now;
  if (Number.isNaN(time.getTime())) time = now;
  return `${zone}, ${offsetText(localOffset(time))}`;
}

// The value of a `datetime-local` field for the `Date` `now`, with the
// precision of one minute.
export function nowInput(now) {
  return isoToLocalInput(now.toISOString());
}

// The parts of a local input value for the date field and the two time
// menus (ADR 0310 item 1): `date` as `YYYY-MM-DD`, `hour` and `minute` as two
// digits. An empty or incorrect value gives three empty parts.
export function splitLocalInput(value) {
  const match = /^(\d{4}-\d{2}-\d{2})T(\d{2}):(\d{2})$/.exec(value || '');
  if (!match) return { date: '', hour: '', minute: '' };
  return { date: match[1], hour: match[2], minute: match[3] };
}

// The local input value from the parts. A date with no time gets 00:00
// (ADR 0310 item 2). No date gives an empty text.
export function joinLocalInput(date, hour, minute) {
  if (!date) return '';
  return `${date}T${hour || '00'}:${minute || '00'}`;
}

// The entries of the hour menu: the value with two digits and the text of
// the hour in the format of `locale`, such as "1 AM" or "13".
export function hourOptions(locale = textLanguage()) {
  const format = new Intl.DateTimeFormat(locale, { hour: 'numeric' });
  return Array.from({ length: 24 }, (_, h) => [pad(h), format.format(new Date(2026, 0, 1, h))]);
}

// The entries of the minute menu, from 00 to 59.
export function minuteOptions() {
  return Array.from({ length: 60 }, (_, m) => [pad(m), pad(m)]);
}

// The hint for a date that the core cannot read.
export function unreadDateHint(text) {
  return t('datetime-the-feed-has-the-date', { date: String(text) });
}

const DATE_PARTS = { day: 'numeric', month: 'short', year: 'numeric' };
const TIME_PARTS = { hour: 'numeric', minute: '2-digit' };
const SECOND_PART = { second: '2-digit' };
const DAY_TEXT = /^(\d{4})-(\d{2})-(\d{2})(T.*)?$/;

// The calendar day of a date text as a local `Date`, or null. The text is
// `YYYY-MM-DD`, with or without a full time after it. A year alone and a
// text with a bad time are not dates.
function dayOf(text) {
  const match = DAY_TEXT.exec(text);
  if (!match || (match[4] && Number.isNaN(Date.parse(text)))) return null;
  const [year, month, day] = match.slice(1, 4).map(Number);
  const date = new Date(year, month - 1, day);
  // `new Date` moves a day such as 31 February into the next month.
  return date.getFullYear() === year && date.getMonth() === month - 1 && date.getDate() === day ? date : null;
}

// The text of a date: the day, the short month name and the year, in the
// language of the page (musicindex ADR 0163 R-DATE-1). `value` is a
// `Date`, a time in milliseconds or a date text. A date text keeps its
// calendar day in each zone. A value that is not a date gives null.
export function displayDate(value, locale = textLanguage()) {
  if (value == null || value === '') return null;
  const date = typeof value === 'string' ? dayOf(value) : new Date(value);
  return date && !Number.isNaN(date.getTime()) ? date.toLocaleDateString(locale, DATE_PARTS) : null;
}

// A date with the full month name. English writes the day before the month.
export function longDate(date, locale = textLanguage()) {
  const language = locale.split('-')[0] === 'en' ? 'en-GB' : locale;
  return date.toLocaleDateString(language, { day: 'numeric', month: 'long', year: 'numeric' });
}

// The text of a date with its time, with the same date parts as
// `displayDate`. The style "medium" is not sufficient: it gives a month
// number in some languages. A date text with no time gives only its date.
// Each other text needs a time of day, so a year alone is not a time.
// `seconds` adds the seconds, and `zone` gives a time zone for the tests.
export function displayDateTime(value, locale = textLanguage(), { seconds = false, zone } = {}) {
  if (value == null || value === '') return null;
  if (typeof value === 'string' && DAY_TEXT.test(value) && !value.includes('T')) return displayDate(value, locale);
  if (typeof value === 'string' && !value.includes(':')) return null;
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? null : date.toLocaleString(locale, {
    ...DATE_PARTS, ...TIME_PARTS, ...(seconds && SECOND_PART), timeZone: zone,
  });
}

// The time of day of a `Date` or of a time in milliseconds, such as
// "2:05 PM". `seconds` adds the seconds.
export function clockTime(value, { seconds = false } = {}, locale = textLanguage()) {
  return new Date(value).toLocaleTimeString(locale, { ...TIME_PARTS, ...(seconds && SECOND_PART) });
}

export const trackPublicationNote = (kind = 'track') => t('datetime-this-is-the-release-date', { kind });


// The editor clears the source text when the user selects or removes a date.
export function withItemDate(item, time) {
  return { ...item, pub_date_time: time, pub_date: null };
}
