const { EventEmitter } = require('node:events');
const path = require('node:path');
const os = require('node:os');
const handlers = new Map();
const ipcMain = new EventEmitter();
ipcMain.handle = (key, fn) => handlers.set(key, fn);
const noop = () => {};
const webContents = Object.assign(new EventEmitter(), { isDestroyed: () => false, send: noop });
const app = Object.assign(new EventEmitter(), {
  liteWindow: { webContents, isDestroyed: () => false, show: noop },
  snapshot: require('./snapshot.cjs').snapshot,
  loadAgent: () => require('./agent.cjs'),
  getPath: () =>
    path.join(process.env.XDG_CONFIG_HOME || path.join(os.homedir(), '.config'), 'murasame-lite'),
  getVersion: () => '0.1.0',
  getLocale: () => Intl.DateTimeFormat().resolvedOptions().locale,
  commandLine: { appendSwitch: noop },
  disableHardwareAcceleration: noop,
  quit: () => app.emit('before-quit'),
});
async function dispatch(key, args = []) {
  const event = { sender: webContents };
  if (handlers.has(key)) return handlers.get(key)(event, ...args);
  if (
    ![
      'get-costume',
      'get-fgimages-path',
      'set-costume',
      'stop-terminal',
      'stop-agent',
      'tool-permission-response',
      'exit-application',
    ].includes(key)
  )
    throw Error('Unsupported IPC');
  ipcMain.emit(key, event, ...args);
  return event.returnValue;
}
module.exports = {
  ipcMain,
  app,
  dispatch,
  webContents,
  dialog: {},
  Menu: { setApplicationMenu: noop, buildFromTemplate: noop },
};
