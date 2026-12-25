import { t } from './text.js';

export function missingRequired(value, visited) {
  return !!visited && (value == null || value === '');
}

export function requiredError(label) {
  if (typeof label !== 'string') return t('required-add-a-value');
  const value = label.charAt(0).toLowerCase() + label.slice(1);
  const article = /^[aeiou]/i.test(value) ? 'an' : 'a';
  return `Add ${article} ${value}.`;
}
