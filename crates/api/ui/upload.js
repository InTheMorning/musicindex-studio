// The model of an upload in parts (ADR 0059 items 1 to 6, ADR 0042). It has
// no Preact and no browser state. `app.js` does the requests.

import { t } from './text.js';

// The size of a part, as the start route gives it, in bytes.
export const PART_SIZE = 8 * 1024 * 1024;

// The waits before the three tries again of a failed part, in milliseconds.
export const RETRY_DELAYS = [1000, 2000, 4000];

// The number of parts of a file. An empty file has no part.
export function partCount(size, partSize) {
  return size > 0 ? Math.ceil(size / partSize) : 0;
}

// The numbers of the parts that Studio does not have yet, from small to
// large. `received` is the list of part numbers that Studio has.
export function missingParts(size, partSize, received) {
  const have = new Set(received);
  const missing = [];
  for (let n = 0; n < partCount(size, partSize); n += 1) {
    if (!have.has(n)) missing.push(n);
  }
  return missing;
}

// The bytes of part `n`, as `{ start, end }` for `File.slice(start, end)`.
// The result is `null` for a part outside the file.
export function partRange(n, size, partSize) {
  if (!Number.isInteger(n) || n < 0 || n >= partCount(size, partSize)) return null;
  const start = n * partSize;
  return { start, end: Math.min(size, start + partSize) };
}

// The open upload of the same file: the same name and the same size. When
// more than one upload fits, the one with the most parts wins. The result is
// `null` when no upload fits.
export function findUpload(uploads, name, size) {
  let found = null;
  for (const upload of uploads) {
    if (upload.name !== name || upload.size !== size) continue;
    if (found === null || upload.received.length > found.received.length) found = upload;
  }
  return found;
}

// The bytes of the received parts. The progress of a file is this sum.
export function receivedBytes(size, partSize, received) {
  let total = 0;
  for (const n of new Set(received)) {
    const range = partRange(n, size, partSize);
    if (range) total += range.end - range.start;
  }
  return total;
}

// The whole percent of the progress, from 0 to 100.
export function progressPercent(sent, size) {
  if (size <= 0) return 0;
  return Math.min(100, Math.floor((sent / size) * 100));
}

// The titles that two or more ready audio rows of the import sheet "Add
// tracks" share, in the sequence of their first row. A shared title is a
// warning, not a refusal (finding 53 of docs/reviews/2026-11-23-ui-findings.md).
// `titles` is the title of each ready audio row, or null.
export function sharedTitles(titles) {
  const counts = new Map();
  for (const title of titles) {
    const key = (title || '').trim();
    if (key !== '') counts.set(key, (counts.get(key) || 0) + 1);
  }
  return [...counts].filter(([, count]) => count > 1).map(([title, count]) => ({ title, count }));
}

// The text of a shared title in "Add tracks".
export const sharedTitleText = ({ title, count }, kind = 'track') => t('upload-tracks-have-the-title', { count, kind, title: String(title) });

// The import sequence puts numbered tracks before tracks without a number.
export function orderedAudioRows(rows, kind = 'track') {
  const audio = rows.filter((row) => row.state === 'ready' && row.facts.kind === 'audio');
  if (kind === 'episode') return audio;
  return [
    ...audio.filter((row) => row.facts.track_number !== null).sort((a, b) => a.facts.track_number - b.facts.track_number),
    ...audio.filter((row) => row.facts.track_number === null),
  ];
}

// The server gives each staged file its name for its selected use.
export function importPlace(row, ordered, trackCount) {
  const track = row.facts.kind === 'audio' ? row
    : ordered.find((audio) => row.imageUse === `audio-${audio.id}`);
  const place = track
    ? { kind: row.facts.kind === 'audio' ? 'track' : 'track_image',
      position: trackCount + ordered.indexOf(track) + 1, title: track.facts.title || '' }
    : { kind: row.imageUse === 'album' ? 'cover' : 'image' };
  if (row.typedName !== undefined) place.name = row.typedName;
  return place;
}

const AUDIO_EXTENSIONS = /\.(mp3|m4a|flac|ogg|opus|wav)$/i;

// The kind of a file before Studio reads it: a guess from its name, for the
// list of audio files of an image row. Each row shows its real kind, from
// the server, once it is ready.
export function guessKind(file) {
  if (AUDIO_EXTENSIONS.test(file.name)) return 'audio';
  return 'image';
}

// An image starts with the audio file that has the same name before the extension.
export function defaultImageUse(row, rows, hasAlbumImage) {
  const stem = (file) => file.name.replace(/\.[^.]*$/, '');
  const audio = rows.filter((r) => r.state !== 'failed'
    && (r.facts ? r.facts.kind === 'audio' : guessKind(r.file) === 'audio'));
  const same = audio.find((r) => stem(r.file) === stem(row.file));
  if (same) return `audio-${same.id}`;
  const images = rows.filter((r) => r.state !== 'failed'
    && (r.facts ? r.facts.kind === 'image' : guessKind(r.file) === 'image'));
  if (hasAlbumImage && audio.length === 1 && images.length === 1) return `audio-${audio[0].id}`;
  return !hasAlbumImage && images[0]?.id === row.id ? 'album' : 'not-used';
}

// Divide the name from the core into the field value and the extension.
export function importNameParts(name) {
  const dot = name.lastIndexOf('.');
  return dot < 0 ? { stem: name, extension: '' }
    : { stem: name.slice(0, dot), extension: name.slice(dot) };
}

// The selected track supplies the position and title for a field import.
export function fieldImportPlace(kind, field, subject, items, track = subject) {
  const position = items.findIndex((entry) => entry.value === track || entry === track) + 1;
  const trackPlace = { position: position || 1, title: track?.title || '' };
  return kind === 'audio' ? { kind: 'track', ...trackPlace }
    : kind === 'lyrics' ? { kind: 'transcript', ...trackPlace }
      : kind === 'image' ? field === 'cover' ? { kind: 'cover' }
        : position ? { kind: 'track_image', ...trackPlace } : { kind: 'image' } : null;
}

// Use the same sequence for the name requests and the import.
export function importRows(rows, kind = 'track') {
  return [...orderedAudioRows(rows, kind), ...rows.filter((row) => row.state === 'ready' && row.facts.kind === 'image')];
}

// The core gives each name with the names of earlier rows reserved.
export async function requestImportNames(requests, readName) {
  const names = [];
  for (const request of requests) {
    const name = await readName(request, names.map((entry) => entry.startName));
    names.push({ id: request.id, startName: name });
  }
  return names;
}
