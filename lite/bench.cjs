const fs = require('node:fs');
const path = require('node:path');
const assert = require('node:assert/strict');
const root = fs.mkdtempSync(path.join(require('node:os').tmpdir(), 'murasame-bench-'));
const source = fs.readFileSync('desktop/main.cjs', 'utf8');
const original = Function(
  'app',
  'fs',
  'path',
  source.slice(
    source.indexOf('async function snapshotWorkspace'),
    source.indexOf('function changedFileMap'),
  ) + 'return snapshotWorkspace;',
)({}, fs, path);
const { snapshot } = require('./snapshot.cjs');
async function run() {
  for (let i = 0; i < 20; i++) {
    const dir = path.join(root, String(i));
    fs.mkdirSync(dir);
    for (let j = 0; j < 100; j++) fs.writeFileSync(path.join(dir, String(j)), Buffer.alloc(4096, j));
  }
  const a = await original(root),
    b = await snapshot(root);
  assert.deepEqual(a, b);
  const samples = [[], []];
  for (let i = 0; i < 9; i++) {
    for (const index of i % 2 ? [1, 0] : [0, 1]) {
      const start = performance.now();
      const files = await [original, snapshot][index](root);
      samples[index].push(Math.round(performance.now() - start));
      assert.equal(files.size, 2000);
    }
  }
  console.log(
    JSON.stringify({
      native: !!process.env.MURASAME_NATIVE,
      samples,
      medians: samples.map((values) => [...values].sort((a, b) => a - b)[4]),
    }),
  );
}
run().finally(() => fs.rmSync(root, { recursive: true, force: true }));
