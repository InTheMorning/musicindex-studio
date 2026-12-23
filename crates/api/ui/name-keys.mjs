// Stophammer ADR 0070 §1 and ADR 0090 own the name keys.
// musicindex ADR 0117 R-CORE-1 and R-CORE-5 own the shared fold and tests.
// An app keeps a copy of this module with the same bytes.
// The tests use cases/order-key-vectors.json and cases/name-keys-cases.json.

export const ORDER_KEY_OTHER_GROUP = '#';
const ORDER_KEY_DIGITS = 20;

const letterFolds = Object.freeze({
  ø: 'o',
  æ: 'ae',
  œ: 'oe',
  ß: 'ss',
  ł: 'l',
  đ: 'd',
  þ: 'th',
  ð: 'd',
  ı: 'i',
});

// Gives the identity key of a name: trimmed, one space for each run of white space, and lower case.
export function sortKey(text) {
  return text.split(/\p{White_Space}+/u).filter(Boolean).join(' ').toLowerCase();
}

// Gives the identity key with no combining mark, for a text match of the app.
export function foldMarks(text) {
  let folded = '';
  for (const ch of sortKey(text).normalize('NFKD')) {
    if (!/\p{M}/u.test(ch)) {
      folded += letterFolds[ch] ?? ch;
    }
  }
  return folded;
}

// Gives the key of a sequence of names. Compare two keys with compareKeys.
export function orderKey(text) {
  const folded = foldMarks(text);
  if (folded === '') return folded;
  const group = /^[a-z]/u.test(folded) ? '' : ORDER_KEY_OTHER_GROUP;
  // The Rust loop uses NUL as a digit separator and removes it from the key.
  return group + folded.replace(/[0-9]+|\0/gu, (run) => run === '\0' ? '' : run.padStart(ORDER_KEY_DIGITS, '0'));
}

// Gives the heading letter of an order key: A to Z, or # for each other key.
export function headingLetter(orderKey) {
  const first = /^[a-z]/u.exec(orderKey);
  return first === null ? ORDER_KEY_OTHER_GROUP : first[0].toUpperCase();
}

function isAlphanumeric(ch) {
  return /[\p{Alphabetic}\p{N}]/u.test(ch ?? '');
}

function initialsEnd(chars, start) {
  let letters = 0;
  let end = start;
  while (/\p{Alphabetic}/u.test(chars[end] ?? '')) {
    if (chars[end + 1] === '.') {
      letters += 1;
      end += 2;
    } else {
      if (letters > 0 && !isAlphanumeric(chars[end + 1])) {
        letters += 1;
        end += 1;
      }
      break;
    }
  }
  return letters >= 2 ? end : start;
}

// Gives the match form of a text. A row matches when its match form contains the match form of the typed text.
export function foldMatchText(text) {
  const chars = [...foldMarks(text)];
  const words = [];
  let word = '';
  const pushWord = () => {
    if (word !== '') {
      words.push(word === 'ft' || word === 'featuring' ? 'feat' : word);
      word = '';
    }
  };

  let index = 0;
  while (index < chars.length) {
    if (word === '') {
      const end = initialsEnd(chars, index);
      if (end > index) {
        words.push(chars.slice(index, end).filter((ch) => ch !== '.').join(''));
        index = end;
        continue;
      }
    }
    const ch = chars[index];
    const inWord = word !== '' && isAlphanumeric(chars[index + 1]);
    // Unicode gives U+02BC as a letter, so the apostrophe test comes before the letter test.
    const inWordApostrophe = inWord && /['\u2019\u2018\u02BC]/u.test(ch);
    if (!inWordApostrophe && isAlphanumeric(ch)) {
      word += ch;
    } else if (!inWordApostrophe) {
      pushWord();
      if (ch === '&') words.push('and');
    }
    index += 1;
  }
  pushWord();
  return words.join(' ');
}

// Compares two texts by code point for Array.prototype.sort. The operator < compares UTF-16 units.
export function compareKeys(a, b) {
  const right = b[Symbol.iterator]();
  for (const ch of a) {
    const next = right.next();
    if (next.done) return 1;
    const leftPoint = ch.codePointAt(0);
    const rightPoint = next.value.codePointAt(0);
    if (leftPoint !== rightPoint) return leftPoint < rightPoint ? -1 : 1;
  }
  return right.next().done ? 0 : -1;
}
