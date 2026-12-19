// The shared notice after a desktop save.
export function saveNotice(saved) {
  if (!saved?.path) return null;
  const text = saved.copied === undefined ? `Studio saved ${saved.name || saved.path}.`
    : `Studio copied ${saved.copied} files.`;
  return { text, action: 'Show in Folder', path: saved.path };
}
