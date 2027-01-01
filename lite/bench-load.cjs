// Run this file in a new Node process for each sample. No GUI or model request.
const fs = require('node:fs');
const path = require('node:path');
const Module = require('node:module');
const home = fs.mkdtempSync(path.join(require('node:os').tmpdir(), 'murasame-load-'));
process.env.HOME = process.env.XDG_CONFIG_HOME = home;
const original = process.argv[2] === 'original';
let entry;
if (original) {
  const src = fs.readFileSync('tmp/original-main.cjs', 'utf8');
  const filename = path.resolve('desktop/main.cjs');
  const mod = new Module(filename);
  mod.filename = filename;
  mod.paths = Module._nodeModulePaths(path.dirname(filename));
  const electron = require('./adapter.cjs');
  delete electron.app.liteWindow;
  electron.app.whenReady = () => new Promise(() => {});
  const load = Module._load;
  Module._load = function (name, ...args) {
    return name === 'electron' ? electron : load.call(this, name, ...args);
  };
  entry = () => mod._compile(src, filename);
} else entry = () => require('../tmp/murasame-lite/desktop/host.cjs');
const start = performance.now();
entry();
console.log(Math.round(performance.now() - start));
fs.rmSync(home, { recursive: true, force: true });
