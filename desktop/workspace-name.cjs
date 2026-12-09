/**
 * Names a workspace by its last folder plus the path's own separator, like a chapter title:
 * C:\Games\screenshots → "screenshots\", /home/me/project → "project/". The separator marks it as a folder.
 */
function workspaceName(folder) {
  const path = String(folder || '');
  const trimmed = path.replace(/[\\/]+$/, '');
  if (!trimmed) return path.slice(0, 1); // "/" stays "/"
  if (/^[A-Za-z]:$/.test(trimmed)) return `${trimmed}\\`; // drive roots read as "C:\"
  const separator = path.includes('\\') ? '\\' : '/';
  return `${trimmed.split(/[\\/]/).pop()}${separator}`;
}

if (typeof window !== 'undefined') window.workspaceName = workspaceName;
if (typeof module !== 'undefined') module.exports = { workspaceName };
