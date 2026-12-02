import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import test from 'node:test';

const require = createRequire(import.meta.url);
const script = require('../desktop/galgame-script.cjs');

function compose(chunks: string[]) {
  const composer = new script.SegmentComposer();
  return [...chunks.flatMap((chunk) => composer.push(chunk)), ...composer.flush()];
}

test('streamed markdown becomes speech and block segments regardless of chunking', () => {
  const markdown = '# 结果\n修复完成了。**测试**全部通过！\n\n```ts\nconst a = 1;\n```\n| a | b |\n|---|---|\n- 第一项 `foo`\n最后一句';
  const whole = compose([markdown]);
  const chunked = compose(markdown.match(/[\s\S]{1,3}/g) ?? []);
  assert.deepEqual(chunked, whole);
  assert.deepEqual(whole, [
    { kind: 'speech', text: '结果' },
    { kind: 'speech', text: '修复完成了。测试全部通过！' },
    { kind: 'block', blockKind: 'code', markdown: '```ts\nconst a = 1;\n```' },
    { kind: 'block', blockKind: 'table', markdown: '| a | b |\n|---|---|' },
    { kind: 'speech', text: '第一项 foo' },
    { kind: 'speech', text: '最后一句' },
  ]);
});

test('unterminated code fences are still emitted as a block on flush', () => {
  assert.deepEqual(compose(['```\nfoo']), [{ kind: 'block', blockKind: 'code', markdown: '```\nfoo\n```' }]);
});

test('pages split on sentence ends and never exceed the text box budget', () => {
  assert.deepEqual(script.toPages('好。我来看看。'), ['好。我来看看。']);
  const long = '这是一段非常长的说明，'.repeat(20);
  for (const page of script.toPages(long)) assert.ok(script.textWidth(page) <= 78, page);
  assert.deepEqual(script.toPages('First sentence. Second one! Third?'), ['First sentence. Second one! Third?']);
});

test('thoughts compress to at most two short sentences', () => {
  assert.equal(script.compressThought('我先读取配置文件。然后检查测试。最后运行构建。'), '我先读取配置文件。然后检查测试。');
  assert.equal(script.compressThought('```\ncode only\n```'), '');
  assert.ok(script.textWidth(script.compressThought('很长'.repeat(100))) <= 78);
});

test('tool batches summarize into one narrator line', () => {
  const tools = [
    { name: 'read_file', target: 'src/a.ts', ok: true },
    { name: 'bash', target: 'npm test', ok: false },
    { name: 'glob', target: '**/*.ts', ok: true },
    { name: 'edit', target: 'src/b.ts', ok: true },
  ];
  assert.equal(script.summarizeTools(tools, 'zh'), '（丛雨读取 src/a.ts，执行 npm test，查找 **/*.ts，以及另外 1 项操作。其中 1 项失败了）');
  assert.equal(script.summarizeTools(tools.slice(0, 1), 'en'), '(Murasame read src/a.ts.)');
  assert.equal(script.summarizeTools([], 'zh'), '');
});

test('faces follow the tone of the line', () => {
  assert.equal(script.pickFace('测试失败了'), 'troubled');
  assert.equal(script.pickFace('全部完成了'), 'smile');
  assert.equal(script.pickFace('是这个文件吗？'), 'puzzled');
  assert.equal(script.pickFace('我看看', 'thought'), 'serious');
  assert.equal(script.pickFace('我看看'), 'base');
});
