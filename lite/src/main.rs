use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::Command;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

const LIMIT: usize = 40 * 1024 * 1024;
struct Snapshot<W> {
    output: W,
    remaining: usize,
    count: usize,
}

impl<W: Write> Snapshot<W> {
    fn visit(&mut self, root: &Path, directory: &Path) -> io::Result<()> {
        let mut entries = fs::read_dir(directory)?.collect::<io::Result<Vec<_>>>()?;
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            if self.count >= 5000 || self.remaining == 0 { break; }
            if matches!(entry.file_name().to_str(), Some(".git" | "node_modules" | ".next" | "dist" | "build" | "coverage")) {
                continue;
            }
            let path = entry.path();
            let kind = entry.file_type()?;
            if kind.is_dir() {
                self.visit(root, &path)?;
            } else if kind.is_file() {
                let meta = entry.metadata()?;
                if meta.len() > self.remaining as u64 { continue; }
                let mut bytes = Vec::with_capacity(meta.len() as usize);
                fs::File::open(&path)?.take(self.remaining as u64 + 1).read_to_end(&mut bytes)?;
                if bytes.len() > self.remaining { continue; }
                let name = path.strip_prefix(root).unwrap().to_str()
                    .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "non-UTF8 path"))?
                    .replace(std::path::MAIN_SEPARATOR, "/");
                #[cfg(unix)]
                let mode = meta.mode();
                #[cfg(not(unix))]
                let mode = 0o644u32;
                for n in [name.len() as u32, bytes.len() as u32, mode] {
                    self.output.write_all(&n.to_le_bytes())?;
                }
                self.output.write_all(name.as_bytes())?;
                self.output.write_all(&bytes)?;
                self.remaining -= bytes.len();
                self.count += 1;
            }
        }
        Ok(())
    }
}

fn main() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    if args.next().as_deref() == Some(std::ffi::OsStr::new("--snapshot")) {
        let root = fs::canonicalize(args.next().ok_or(io::ErrorKind::InvalidInput)?)?;
        let mut snapshot = Snapshot {
            output: io::BufWriter::new(io::stdout().lock()), remaining: LIMIT, count: 0,
        };
        snapshot.visit(&root, &root)?;
        return snapshot.output.flush();
    }
    let exe = env::current_exe()?;
    let mut host = Command::new("node");
    host.arg(exe.with_file_name("desktop").join("host.cjs")).env("MURASAME_NATIVE", exe);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        Err(host.exec())
    }
    #[cfg(not(unix))]
    std::process::exit(host.status()?.code().unwrap_or(1))
}
