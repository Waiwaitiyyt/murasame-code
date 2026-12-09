/** Names a workspace by its last folder, like a chapter title: C:\Games\screenshots → "screenshots". */
function workspaceName(folder) {
  const path = String(folder || '');
  const trimmed = path.replace(/[\\/]+$/, '');
  if (!trimmed) return path.slice(0, 1); // "/" stays "/"
  if (/^[A-Za-z]:$/.test(trimmed)) return `${trimmed}\\`; // drive roots read as "C:\"
  return trimmed.split(/[\\/]/).pop();
}

if (typeof window !== 'undefined') window.workspaceName = workspaceName;
if (typeof module !== 'undefined') module.exports = { workspaceName };
