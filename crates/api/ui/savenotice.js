// The shared notice after a desktop save.
import { t } from './text.js';

export function saveNotice(saved) {
  if (!saved?.path) return null;
  const text = saved.copied === undefined ? `Studio saved ${saved.name || saved.path}.`
    : `Studio copied ${saved.copied} files.`;
  return { text, action: t('savenotice-show-in-folder'), path: saved.path };
}
