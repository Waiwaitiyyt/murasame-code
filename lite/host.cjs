const { spawn } = require('node:child_process');
const { randomUUID } = require('node:crypto');
const path = require('node:path');
const fs = require('node:fs');
const { pathToFileURL } = require('node:url');
const api = require('./adapter.cjs');
require('../desktop/main.cjs');
module.exports = api;

async function launch() {
  const { app, dispatch, webContents, dialog } = api;
  const url = pathToFileURL(path.join(__dirname, 'desktop.html')).href;
  const token = randomUUID();
  const profile = fs.mkdtempSync(path.join(require('node:os').tmpdir(), 'murasame-'));
  const browser = spawn(
    process.env.MURASAME_BROWSER || 'chromium',
    [
      '--user-data-dir=' + profile,
      '--remote-debugging-pipe',
      '--no-first-run',
      '--no-default-browser-check',
      '--disable-extensions',
      '--window-size=1180,800',
      '--app=about:blank',
    ],
    { stdio: ['ignore', 'ignore', 'inherit', 'pipe', 'pipe'] },
  );
  const pending = new Map();
  let seq = 0,
    sessionId,
    closed = false;
  function call(method, params = {}, session = sessionId) {
    return new Promise((resolve, reject) => {
      const id = ++seq;
      pending.set(id, { resolve, reject });
      browser.stdio[3].write(JSON.stringify({ id, method, params, sessionId: session }) + '\0');
    });
  }
  function quit() {
    if (closed) return;
    closed = true;
    webContents.emit('destroyed');
    app.emit('before-quit');
    browser.kill();
  }
  app.quit = quit;
  function fail(error) {
    if (closed) return;
    process.exitCode = 1;
    console.error(error);
    quit();
  }
  browser.on('error', fail);
  browser.stdio[3].on('error', fail);
  browser.stdio[4].on('error', fail);
  browser.on('close', (code) => {
    quit();
    fs.rmSync(profile, { recursive: true, force: true });
    process.exit(process.exitCode || code || 0);
  });
  process.once('SIGINT', quit);
  process.once('SIGTERM', quit);
  function deliver(payload, contextId) {
    if (!closed)
      call('Runtime.evaluate', {
        expression: 'window.receiveMurasame?.(' + JSON.stringify(payload) + ')',
        contextId,
      }).catch(console.error);
  }
  webContents.send = (event, value) => deliver({ event, value }, activeContext);
  let activeContext;
  async function handle({ payload, executionContextId }) {
    let request;
    try {
      request = JSON.parse(payload);
    } catch {
      return;
    }
    if (request?.token !== token) return;
    const { id, key, args } = request;
    activeContext = executionContextId;
    try {
      if (key === 'upload-avatar' || key === 'upload-background') {
        const file = args[0];
        if (!path.isAbsolute(file) || !/\.(png|jpe?g|webp)$/i.test(file) || !fs.statSync(file).isFile())
          throw Error('图片路径无效');
        dialog.showOpenDialog = async () => ({ filePaths: [file] });
      }
      if (key === 'save-workspace-office' && args[1].kind === 'docx')
        args[1].data = Buffer.from(args[1].data, 'base64');
      const value = await dispatch(key, args);
      if (value?.kind === 'docx') value.data = value.data.toString('base64');
      deliver({ id, value }, executionContextId);
    } catch (err) {
      deliver({ id, error: err.message }, executionContextId);
    }
  }
  let buffer = '';
  browser.stdio[4].setEncoding('utf8').on('data', (chunk) => {
    const frames = (buffer + chunk).split('\0');
    buffer = frames.pop();
    for (const frame of frames) {
      const msg = JSON.parse(frame);
      const task = pending.get(msg.id);
      if (task) {
        pending.delete(msg.id);
        if (msg.error) task.reject(Error(msg.error.message));
        else task.resolve(msg.result);
      } else if (sessionId && msg.sessionId === sessionId && msg.method === 'Runtime.bindingCalled') {
        handle(msg.params);
      } else if (
        sessionId &&
        msg.method === 'Target.detachedFromTarget' &&
        msg.params.sessionId === sessionId
      )
        quit();
    }
  });
  try {
    let page;
    for (let i = 0; i < 100 && !page; i++) {
      page = (await call('Target.getTargets')).targetInfos.find(
        (t) => t.type === 'page' && t.url === 'about:blank',
      );
      if (!page) await new Promise((r) => setTimeout(r, 50));
    }
    if (!page) throw Error('Chromium window unavailable');
    sessionId = (await call('Target.attachToTarget', { targetId: page.targetId, flatten: true })).sessionId;
    await call('Runtime.enable');
    await call('Page.enable');
    await call('Runtime.addBinding', { name: 'murasameCall' });
    const init = [url, token, await dispatch('get-costume'), await dispatch('get-fgimages-path')];
    const script = fs.readFileSync(path.join(__dirname, 'bridge.js'), 'utf8');
    await call('Page.addScriptToEvaluateOnNewDocument', {
      source: '(' + script + ')(...' + JSON.stringify(init) + ')',
    });
    await call('Page.navigate', { url });
  } catch (error) {
    fail(error);
  }
}
if (require.main === module) launch().catch(console.error);
