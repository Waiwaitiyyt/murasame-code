const fs = require('node:fs');
const path = require('node:path');
const { execFileSync } = require('node:child_process');
const { buildSync } = require('esbuild');
process.chdir(path.resolve(__dirname, '..'));
const native = !process.argv.includes('--fallback');
if (native)
  execFileSync('cargo', ['build', '--offline', '--release', '--manifest-path', 'lite/Cargo.toml'], {
    stdio: 'inherit',
  });
const out = 'tmp/murasame-lite';
const desktop = out + '/desktop/';
fs.rmSync(out, { recursive: true, force: true });
fs.mkdirSync(desktop, { recursive: true });
for (const file of [
  'assets',
  'styles',
  'desktop.js',
  'markdown.js',
  'galgame.js',
  'desktop.html',
  'galgame-script.cjs',
  'workspace-name.cjs',
  'workbench-i18n.cjs',
  ...fs.readdirSync('desktop').filter((x) => x.endsWith('.css')),
]) {
  fs.cpSync('desktop/' + file, desktop + file, { recursive: true });
}
const sprites = new Set(fs.readFileSync('desktop/galgame.js', 'utf8').match(/ムラサメ[ab]_\d+\.png/g));
if (!sprites.size) throw Error('No Galgame sprites found');
fs.mkdirSync(desktop + 'fgimages');
for (const name of sprites) fs.copyFileSync('desktop/fgimages/' + name, desktop + 'fgimages/' + name);
fs.copyFileSync('LICENSE', out + '/LICENSE');
fs.copyFileSync('lite/bridge.js', desktop + 'bridge.js');
fs.copyFileSync('node_modules/superdoc/dist/style.css', desktop + 'doc.css');
const html = fs
  .readFileSync(desktop + 'desktop.html', 'utf8')
  .replace('../node_modules/superdoc/dist/style.css', 'doc.css')
  .replace(
    '<button id="theme-toggle"',
    `<button class="menu-row" id="lite-gal">Galgame 模式 <kbd>Ctrl+G</kbd></button>
      <button class="menu-row" id="lite-bg">背景设置…</button>
      <button id="theme-toggle"`,
  )
  .replace(
    '<head>',
    `<head><meta http-equiv="Content-Security-Policy" content="script-src 'self'; object-src 'none'; connect-src 'none'; base-uri 'none'">`,
  );
fs.writeFileSync(desktop + 'desktop.html', html);
const options = { bundle: true, minify: true, platform: 'node', target: 'node18', format: 'cjs' };
buildSync({
  ...options,
  entryPoints: ['lite/host.cjs'],
  alias: { electron: './lite/adapter.cjs' },
  external: ['./agent.cjs'],
  outfile: desktop + 'host.cjs',
});
buildSync({
  ...options,
  stdin: {
    contents: ['config', 'llm', 'agent', 'permissions', 'i18n', 'session']
      .map((name) => "export * from './dist/" + name + ".js';")
      .join('\n'),
    resolveDir: process.cwd(),
  },
  outfile: desktop + 'agent.cjs',
});
buildSync({
  bundle: true,
  minify: true,
  platform: 'browser',
  globalName: 'LiteDoc',
  stdin: { contents: "export {SuperDoc} from 'superdoc'", resolveDir: process.cwd() },
  outfile: desktop + 'doc.js',
});
if (native) fs.copyFileSync('lite/target/release/murasame-lite', out + '/murasame-lite');
else
  fs.writeFileSync(
    out + '/murasame-lite',
    '#!/bin/sh\nunset MURASAME_NATIVE\nexec node "$(dirname "$0")/desktop/host.cjs"\n',
    { mode: 0o755 },
  );
execFileSync(
  'tar',
  [
    '-C',
    'tmp',
    '-czf',
    native ? 'tmp/murasame-lite.tar.gz' : 'tmp/murasame-lite-fallback.tar.gz',
    'murasame-lite',
  ],
  { stdio: 'inherit' },
);
