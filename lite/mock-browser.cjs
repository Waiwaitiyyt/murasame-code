#!/usr/bin/env node
const fs = require('node:fs'),
  vm = require('node:vm');
let buffer = '',
  script,
  ctx;
function send(msg) {
  fs.writeSync(4, JSON.stringify(msg) + '\0');
}
const pipe = fs.createReadStream(null, { fd: 3 });
pipe.setEncoding('utf8').on('data', (chunk) => {
  const frames = (buffer + chunk).split('\0');
  buffer = frames.pop();
  for (const f of frames) {
    const { id, method, params } = JSON.parse(f);
    let result = {};
    if (method === 'Target.getTargets')
      result = { targetInfos: [{ type: 'page', url: 'about:blank', targetId: 'p' }] };
    if (method === 'Target.attachToTarget') result = { sessionId: 's' };
    if (method === 'Page.addScriptToEvaluateOnNewDocument') script = params.source;
    send({ id, result });
    if (method === 'Page.navigate') {
      const win = {
        addEventListener() {},
        murasameCall(payload) {
          send({
            sessionId: 's',
            method: 'Runtime.bindingCalled',
            params: { payload, executionContextId: 1 },
          });
        },
      };
      ctx = vm.createContext({ window: win, top: win, location: { href: params.url } });
      vm.runInContext(script, ctx);
      win
        .require('electron')
        .ipcRenderer.invoke('get-desktop-preferences')
        .then((p) => {
          require('node:assert/strict').equal(p.conversationMode, 'galgame');
          console.error('CDP bridge passed');
          send({ method: 'Target.detachedFromTarget', params: { sessionId: 's' } });
        });
    }
    if (method === 'Runtime.evaluate') vm.runInContext(params.expression, ctx);
  }
});
