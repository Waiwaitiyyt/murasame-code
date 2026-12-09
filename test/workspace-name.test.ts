import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import test from 'node:test';

const require = createRequire(import.meta.url);
const { workspaceName } = require('../desktop/workspace-name.cjs');

test('the chapter tab shows the last folder with its path separator', () => {
  assert.equal(workspaceName('C:\\Program Files (x86)\\Steam\\userdata\\1480047941\\760\\remote\\2458530\\screenshots'), 'screenshots\\');
  assert.equal(workspaceName('/home/waiwaiti/murasame-code'), 'murasame-code/');
  assert.equal(workspaceName('/home/waiwaiti/murasame-code/'), 'murasame-code/');
  assert.equal(workspaceName('D:\\work\\demo\\'), 'demo\\');
  assert.equal(workspaceName('\\\\server\\share\\project'), 'project\\');
});

test('roots keep a readable name', () => {
  assert.equal(workspaceName('/'), '/');
  assert.equal(workspaceName('C:\\'), 'C:\\');
  assert.equal(workspaceName('C:'), 'C:\\');
  assert.equal(workspaceName(''), '');
});
