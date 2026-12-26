// The shared notice after a desktop save.
import { t } from './text.js';

export function saveNotice(saved) {
  if (!saved?.path) return null;
  const text = saved.copied === undefined ? t('savenotice-studio-saved', { name: String(saved.name || saved.path) })
    : t('savenotice-studio-copied-files', { count: saved.copied });
  return { text, action: t('savenotice-show-in-folder'), path: saved.path };
}
