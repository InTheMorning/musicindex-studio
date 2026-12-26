// Gives the source of a UI module with its English texts in the place of
// their keys (musicindex ADR 0162). A test that looks for a shown text in the
// source reads this form.
import { readFileSync } from 'node:fs';

const UI = new URL('../ui/', import.meta.url);

// The simple messages of a text file: {key: pattern}. A message with a
// selector keeps its key in the source.
export function messagesOf(ftl) {
  const messages = new Map();
  for (const [, key, pattern] of ftl.matchAll(/^([a-zA-Z][\w-]*) *= *(.*(?:\n[ \t]+[^\s.}[*].*)*)$/gm)) {
    if (!/->\s*$/m.test(pattern)) messages.set(key, pattern.replace(/\n\s+/g, ' ').replace(/\{ *"([^"]*)" *\}/g, '$1'));
  }
  return messages;
}

// The end of the brackets that open at `at`.
function closeOf(source, at) {
  let depth = 0; let quote = '';
  for (let i = at; i < source.length; i += 1) {
    const char = source[i];
    if (quote) { if (char === '\\') i += 1; else if (char === quote) quote = ''; continue; }
    if (char === "'" || char === '"' || char === '`') quote = char;
    else if ('({['.includes(char)) depth += 1;
    else if (')}]'.includes(char)) { depth -= 1; if (!depth) return i + 1; }
  }
  return -1;
}

// The values of `{ count, title: feed.title }` as {name: code}.
function valuesOf(code) {
  const values = {}; const inner = code.slice(1, -1); let start = 0; let depth = 0; let quote = '';
  const take = (part) => {
    const match = part.trim().match(/^([\w$]+)(?:\s*:\s*([\s\S]+))?$/);
    if (match) values[match[1]] = match[2] ?? match[1];
  };
  for (let i = 0; i < inner.length; i += 1) {
    const char = inner[i];
    if (quote) { if (char === '\\') i += 1; else if (char === quote) quote = ''; continue; }
    if (char === "'" || char === '"' || char === '`') quote = char;
    else if ('({['.includes(char)) depth += 1;
    else if (')}]'.includes(char)) depth -= 1;
    else if (char === ',' && !depth) { take(inner.slice(start, i)); start = i + 1; }
  }
  take(inner.slice(start));
  return values;
}

export function expandTexts(source, messages) {
  let out = ''; let at = 0;
  for (const match of source.matchAll(/(=?)(\$\{)?\bt\('([\w-]+)'/g)) {
    if (match.index < at || /[\w.$]/.test(source[match.index - 1] ?? '') && !match[1] && !match[2] || !messages.has(match[3])) continue;
    const [whole, equals, hole = '', key] = match;
    const open = match.index + equals.length + hole.length + 1;
    const end = closeOf(source, open);
    if (end < 0) continue;
    const rest = source.slice(match.index + whole.length, end - 1).trim();
    const values = rest.startsWith(',') ? valuesOf(rest.slice(1).trim().replace(/,$/, '')) : {};
    const text = messages.get(key).replace(/\{ *\$(\w+) *\}/g, (_, name) => `\${${expandTexts(values[name] ?? name, messages)}}`);
    const whole_hole = hole && source[end] === '}';
    let shown;
    if (whole_hole) shown = equals ? `="${text}"` : text;
    else shown = `${equals}${hole}${/\$\{/.test(text) ? `\`${text}\`` : `'${text.replaceAll("'", "\\'")}'`}`;
    out += source.slice(at, match.index) + shown;
    at = whole_hole ? end + 1 : end;
  }
  out += source.slice(at);
  return out.replace(/\bget ([\w$]+)\(\) \{ return (.*?); \}(?=,|\s*\}|\n)/g, '$1: $2');
}

const english = messagesOf(readFileSync(new URL('texts/en.ftl', UI), 'utf8'));
export const shownSource = (name) => expandTexts(readFileSync(new URL(name, UI), 'utf8'), english);
