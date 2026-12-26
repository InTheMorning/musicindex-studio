import { t } from './text.js';

export function missingRequired(value, visited) {
  return !!visited && (value == null || value === '');
}

export function requiredError(label) {
  if (typeof label !== 'string') return t('required-add-a-value');
  const name = label.charAt(0).toLowerCase() + label.slice(1);
  return t('required-add', { article: /^[aeiou]/i.test(name) ? 'an' : 'a', label, name });
}
