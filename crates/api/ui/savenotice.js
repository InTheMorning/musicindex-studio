// The shared notice after a desktop save.
export function saveNotice(saved) {
  if (!saved?.path) return null;
  return { text: `Studio saved ${saved.name || saved.path}.`, action: 'Show in Folder', path: saved.path };
}
