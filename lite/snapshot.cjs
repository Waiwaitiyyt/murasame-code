const { execFile } = require('node:child_process');
const fs = require('node:fs/promises');
const path = require('node:path');

function decode(data) {
  const files = new Map();
  for (let i = 0; i < data.length; ) {
    const n = data.readUInt32LE(i),
      size = data.readUInt32LE(i + 4),
      mode = data.readUInt32LE(i + 8);
    i += 12;
    if (!n || i + n + size > data.length) throw Error('Incomplete snapshot');
    const name = data.toString('utf8', i, i + n);
    i += n;
    // Copy so one retained diff cannot pin the whole snapshot.
    files.set(name, { mode, content: Buffer.from(data.subarray(i, i + size)) });
    i += size;
  }
  return files;
}

const ignored = new Set(['.git', 'node_modules', '.next', 'dist', 'build', 'coverage']);
async function fallback(root) {
  const files = new Map();
  let remaining = 40 * 1024 * 1024;
  async function visit(dir) {
    const entries = await fs.readdir(path.join(root, dir), { withFileTypes: true });
    for (let i = 0; i < entries.length && remaining && files.size < 5000; i += 16) {
      const batch = entries.slice(i, i + 16).filter((e) => !ignored.has(e.name));
      const stats = await Promise.all(batch.map((e) => e.isFile() && fs.stat(path.join(root, dir, e.name))));
      const reads = [];
      for (const [j, e] of batch.entries()) {
        if (!remaining || files.size >= 5000) break;
        const name = path.posix.join(dir, e.name);
        if (e.isDirectory()) await visit(name);
        else if (stats[j] && stats[j].size <= remaining) {
          remaining -= stats[j].size;
          const record = { mode: stats[j].mode };
          files.set(name, record);
          reads.push([record, path.join(root, name), stats[j].size]);
        }
      }
      await Promise.all(
        reads.map(async ([record, file, size]) => {
          record.content = await fs.readFile(file);
          if (record.content.length !== size) throw Error('File changed during snapshot');
        }),
      );
    }
  }
  await visit('');
  return files;
}
async function snapshot(root) {
  if (!process.env.MURASAME_NATIVE) return fallback(root);
  const { stdout } = await require('node:util').promisify(execFile)(
    process.env.MURASAME_NATIVE,
    ['--snapshot', root],
    { encoding: 'buffer', maxBuffer: 64 << 20 },
  );
  return decode(stdout);
}
module.exports = { snapshot, decode };
