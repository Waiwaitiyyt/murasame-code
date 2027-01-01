const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const home = fs.mkdtempSync(path.join(require('node:os').tmpdir(), 'murasame-check-'));
process.env.HOME = process.env.XDG_CONFIG_HOME = home;
const root = path.join(home, 'work');
fs.mkdirSync(root);
const api = require('../tmp/murasame-lite/desktop/host.cjs');
const { dispatch } = api;
async function check() {
  await dispatch('set-workspace', [root]);
  fs.writeFileSync(path.join(root, '中文.txt'), 'one');
  fs.symlinkSync(home, path.join(root, 'escape'));
  fs.mkdirSync(path.join(root, 'node_modules'));
  assert.equal((await dispatch('list-workspace-files')).length, 2);
  await assert.rejects(dispatch('read-workspace-file', ['../outside']));
  await assert.rejects(dispatch('list-workspace-files', ['escape']));
  await dispatch('save-workspace-file', ['中文.txt', 'two', 'one']);
  await assert.rejects(dispatch('save-workspace-file', ['中文.txt', 'three', 'one']));
  assert.equal((await dispatch('read-workspace-file', ['中文.txt'])).content, 'two');
  const snapshot = await api.app.snapshot(root);
  assert.deepEqual([...snapshot.keys()], ['中文.txt']);
  assert.equal(snapshot.get('中文.txt').content.toString(), 'two');
  const { decode } = require('./snapshot.cjs');
  assert.equal(
    decode(Buffer.from([1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 97, 98]))
      .get('a')
      .content.toString(),
    'b',
  );
  assert.throws(() => decode(Buffer.alloc(12)));
  const session = await dispatch('new-session');
  await dispatch('rename-session', [session.id, '测试']);
  assert.equal((await dispatch('get-session')).sessions[0].name, '测试');
  await dispatch('delete-session', [session.id]);
  assert.equal((await dispatch('get-session-index')).activeId, 'default');
  fs.writeFileSync(path.join(root, 'data.csv'), 'a,b\n1,2');
  assert.equal((await dispatch('read-workspace-office', ['data.csv'])).kind, 'spreadsheet');
  const events = [];
  api.webContents.send = (name, data) => events.push([name, data]);
  assert.equal((await dispatch('run-terminal', ['printf murasame-ok'])).code, 0);
  assert(events.some(([, data]) => data.includes('murasame-ok')));
  const bridge = vm.runInNewContext('(' + fs.readFileSync('lite/bridge.js', 'utf8') + ')', makeContext());
  function makeContext() {
    return { window: win, top: win, location: { href: 'file:///test' } };
  }
  bridge('file:///other', 'secret', 'sword', 'assets');
  assert(!win.require);
  bridge('file:///test', 'secret', 'sword', 'assets');
  const { ipcRenderer } = win.require('electron');
  await ipcRenderer.invoke('set-desktop-preference', 'conversationMode', 'galgame');
  assert.equal((await ipcRenderer.invoke('get-desktop-preferences')).conversationMode, 'galgame');
  await ipcRenderer.invoke('set-costume', 'dress');
  assert.equal(await dispatch('get-costume'), 'dress');
  for (const file of fs.readFileSync('desktop/galgame.js', 'utf8').match(/ムラサメ[ab]_\d+\.png/g))
    assert(fs.existsSync(path.join(await dispatch('get-fgimages-path'), file)));
  console.log('Lite checks passed');
}
const win = {
  addEventListener() {},
  async murasameCall(raw) {
    const { token, key, id, args } = JSON.parse(raw);
    assert.equal(token, 'secret');
    win.receiveMurasame({ id, value: await dispatch(key, args) });
  },
};
check().finally(() => fs.rmSync(home, { recursive: true, force: true }));
