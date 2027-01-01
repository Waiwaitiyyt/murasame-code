function installBridge(url, token, costume, folder) {
  if (window !== top || location.href !== url) return;
  const listeners = new Map(),
    pending = new Map();
  let seq = 0;
  window.receiveMurasame = ({ id, error, value, event }) => {
    if (event) {
      for (const fn of listeners.get(event) || []) fn({}, value);
    } else {
      const task = pending.get(id);
      pending.delete(id);
      if (!task) return;
      if (error) return task.reject(Error(error));
      if (value?.kind === 'docx') value.data = Uint8Array.from(atob(value.data), (c) => c.charCodeAt(0));
      task.resolve(value);
    }
  };
  function invoke(key, ...args) {
    if (['choose-workspace', 'upload-background', 'upload-avatar'].includes(key)) {
      const file = window.prompt(
        key === 'choose-workspace' ? '请输入工作目录的绝对路径' : '请输入图片的绝对路径',
      );
      if (!file) return Promise.resolve(null);
      if (key === 'choose-workspace') return Promise.resolve(file);
      args = [file];
    }
    if (key === 'save-workspace-office' && args[1].kind === 'docx') {
      const bytes = args[1].data,
        chunks = [];
      for (let i = 0; i < bytes.length; i += 8192)
        chunks.push(String.fromCharCode(...bytes.subarray(i, i + 8192)));
      args[1] = { kind: 'docx', data: btoa(chunks.join('')) };
    }
    return new Promise((resolve, reject) => {
      const id = ++seq;
      pending.set(id, { resolve, reject });
      window.murasameCall(JSON.stringify({ token, id, key, args }));
    });
  }
  const ipcRenderer = {
    invoke,
    send: (...args) => invoke(...args).catch(console.error),
    sendSync: (key) => (key === 'get-costume' ? costume : folder),
    on(key, fn) {
      if (!listeners.has(key)) listeners.set(key, []);
      listeners.get(key).push(fn);
    },
  };
  function menu(value) {
    window.receiveMurasame({ event: 'workbench-menu-action', value });
  }
  window.addEventListener('DOMContentLoaded', () => {
    document.getElementById('lite-gal').onclick = () => menu('toggle-galgame');
    document.getElementById('lite-bg').onclick = () => menu('open-background');
  });
  window.addEventListener('keydown', (event) => {
    const action = { g: 'toggle-galgame', b: 'toggle-sidebar', o: 'open-folder' }[event.key.toLowerCase()];
    if (action && (event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey) {
      event.preventDefault();
      if (!event.repeat) menu(action);
    }
  });
  window.loadLiteDoc = () =>
    window.LiteDoc ||
    new Promise((resolve, reject) => {
      const script = document.createElement('script');
      script.src = 'doc.js';
      script.onload = resolve;
      script.onerror = () => reject(Error('DOCX 编辑器加载失败'));
      document.head.append(script);
    });
  window.require = (key) => {
    if (key === 'electron') return { ipcRenderer };
    if (key === 'path') return { join: (...parts) => parts.join('/') };
    if (key === 'superdoc') return window.LiteDoc;
    throw Error('Unsupported module');
  };
}
