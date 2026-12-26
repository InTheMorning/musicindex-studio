// The texts of the page (musicindex ADR 0162). Each text is one Fluent
// message in `texts/`. This module has no Preact and no browser state:
// `app.js` gives it the languages of the browser and the files. The Node
// tests get the English file from `ui-tests/texts.mjs`.
import { FluentBundle, FluentNumber, FluentResource } from './vendor/fluent-bundle/index.js';

// The languages with a file `texts/TAG.ftl`. A new file adds its tag here.
export const TEXT_FILES = ['en'];
const SOURCE = 'en';

const canonical = (tag) => {
  try { return Intl.getCanonicalLocales(tag)[0] ?? null; } catch { return null; }
};
const baseOf = (tag) => tag.split('-')[0];

// The full tag of the page language: the first language of the browser that
// has a text file, with its region (R-LANG-3 items 1, 2 and 6).
export function pageLanguage(preferred, files = TEXT_FILES) {
  for (const entry of preferred) {
    const tag = canonical(entry);
    if (tag && files.includes(baseOf(tag))) return tag;
  }
  return SOURCE;
}

// The files that give the texts of a language, in the order of the search:
// `fr-CA`, then `fr`, then `en` (R-LANG-2 item 3).
export function filesOf(tag, files = TEXT_FILES) {
  return [...new Set([tag, baseOf(tag), SOURCE])].filter((name) => files.includes(name));
}

let language = SOURCE;
let bundles = [];
let report = console.error;

// Sets the language and its texts. `sources` has one `[file tag, Fluent
// text]` for each entry of `filesOf`, in the same order. A text of a
// fallback file keeps the number form of its own file. `onError` gets each
// error of a text. The page writes it to the console and continues. The
// Node tests throw it.
export function setTexts(tag, sources, onError = console.error) {
  language = tag;
  report = onError;
  bundles = sources.map(([file, text]) => {
    // The numbers of the first file use the region of the page language.
    const bundle = new FluentBundle(baseOf(file) === baseOf(tag) ? tag : file, { useIsolating: false });
    const errors = bundle.addResource(new FluentResource(text));
    if (errors.length) throw errors[0];
    return bundle;
  });
}

// The full tag that the page uses for its texts, its dates and its API
// requests (R-LANG-5 item 5 and R-LANG-7 item 2).
export const textLanguage = () => language;

// The text of a message with its named values. A number gets the form of the
// language, so an identifier such as a port is a string.
export function t(key, values) {
  const bundle = bundles.find((b) => b.getMessage(key)?.value != null);
  if (!bundle) {
    report(new Error(bundles.length
      ? `ADR 0162 R-LANG-8: texts/en.ftl has no text for \`${key}\`. Add the key to the English file.`
      : `The code reads the text \`${key}\` before setTexts. Read a text in a function, not when a module loads.`));
    return key;
  }
  const errors = [];
  const text = bundle.formatPattern(bundle.getMessage(key).value, values, errors);
  for (const error of errors) report(new Error(`The text \`${key}\` has an error: ${error.message}`));
  return text;
}

// A number with a fixed count of decimals, for a value of a message.
export const decimal = (value, digits) => new FluentNumber(value,
  { minimumFractionDigits: digits, maximumFractionDigits: digits });

// Some texts as one list, such as "A, B, and C".
export const listText = (texts) => new Intl.ListFormat(language).format(texts);

// Some names as one list with no comma before "and", such as "A, B and C".
// Only English has the two forms.
export const nameList = (names) => new Intl.ListFormat(baseOf(language) === 'en' ? 'en-GB' : language).format(names);

// `<` of a string value, so a title such as "<b>" is not an element.
const LESS = '\u0001';

// The parts of a message with elements, for the children of a node. The
// message names an element as `<link>words</link>`, and `elements.link`
// gives the node for the words. Thus the sentence stays one message
// (R-LANG-4). A part that is not an element is a string.
export function tNodes(key, elements, values = {}) {
  const safe = Object.fromEntries(Object.entries(values)
    .map(([name, value]) => [name, typeof value === 'string' ? value.replaceAll('<', LESS) : value]));
  const text = t(key, safe);
  const plain = (part) => part.replaceAll(LESS, '<');
  const parts = [];
  const pattern = /<([a-z][a-z0-9-]*)>(.*?)<\/\1>/gs;
  let end = 0;
  for (const match of text.matchAll(pattern)) {
    if (match.index > end) parts.push(plain(text.slice(end, match.index)));
    const make = elements[match[1]];
    if (!make) report(new Error(`The text \`${key}\` has the element <${match[1]}>, and the call does not give it.`));
    parts.push(make ? make(plain(match[2])) : plain(match[2]));
    end = match.index + match[0].length;
  }
  if (end < text.length) parts.push(plain(text.slice(end)));
  return parts;
}
