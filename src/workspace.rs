use anyhow::{bail, ensure, Context, Result};
use serde_json::Value;
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};
use walkdir::WalkDir;

pub fn resolve(root: &Path, name: &str) -> Result<PathBuf> {
    let path = Path::new(name);
    ensure!(
        !name.is_empty()
            && path.components().all(|c| matches!(
                c,
                std::path::Component::Normal(_) | std::path::Component::CurDir
            )),
        "只能使用工作区相对路径"
    );
    let mut dest = root.canonicalize()?;
    for component in path.components() {
        dest.push(component);
        match dest.symlink_metadata() {
            Ok(m) => ensure!(!m.is_symlink(), "不允许访问符号链接"),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(dest)
}
pub fn read(path: &Path) -> Result<String> {
    ensure!(path.symlink_metadata()?.is_file(), "请选择普通文件");
    let file = fs::File::open(path)?;
    ensure!(file.metadata()?.is_file(), "请选择普通文件");
    let mut s = String::new();
    file.take(1_000_001).read_to_string(&mut s)?;
    ensure!(
        s.len() <= 1_000_000 && !s.contains('\0'),
        "只支持 1 MB 以内的文本"
    );
    Ok(s)
}
pub fn save(path: &Path, text: &str, expected: Option<&str>) -> Result<()> {
    let dir = path.parent().context("无父目录")?;
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(text.as_bytes())?;
    if let Some(old) = expected {
        ensure!(read(path)? == old, "文件已被修改，请重新载入");
        tmp.as_file()
            .set_permissions(path.metadata()?.permissions())?;
        tmp.persist(path)?;
    } else {
        tmp.persist_noclobber(path)?;
    }
    Ok(())
}
pub fn files(root: &Path) -> impl Iterator<Item = PathBuf> + '_ {
    WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| {
            e.depth() == 0
                || !matches!(
                    e.file_name().to_str(),
                    Some(
                        ".git"
                            | "target"
                            | "node_modules"
                            | "dist"
                            | "build"
                            | ".env"
                            | ".murasame"
                    )
                )
        })
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter_map(move |e| Some(e.path().strip_prefix(root).ok()?.to_owned()))
}
pub fn shell(root: &Path, cmd: &str, stop: &AtomicBool) -> Result<String> {
    #[cfg(windows)]
    let mut command = Command::new("cmd");
    #[cfg(windows)]
    command.arg("/C");
    #[cfg(not(windows))]
    let mut command = Command::new("/bin/sh");
    #[cfg(not(windows))]
    command.arg("-c");
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    for key in ["MURASAME_API_KEY", "ANTHROPIC_API_KEY", "OPENAI_API_KEY"] {
        command.env_remove(key);
    }
    let log = tempfile::tempfile()?;
    let mut child = command
        .arg(cmd)
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log.try_clone()?)
        .spawn()?;
    let start = Instant::now();
    let status = loop {
        if let Some(code) = child.try_wait()? {
            break code;
        }
        if stop.load(Ordering::Relaxed) || start.elapsed() > Duration::from_secs(120) {
            #[cfg(unix)]
            let _ = Command::new("/bin/kill")
                .args(["-KILL", "--", &format!("-{}", child.id())])
                .status();
            let _ = child.kill();
            let _ = child.wait();
            bail!("命令已停止或超时");
        }
        thread::sleep(Duration::from_millis(40));
    };
    use std::io::Seek;
    let mut log = log;
    log.rewind()?;
    let mut buf = Vec::new();
    log.take(64000).read_to_end(&mut buf)?;
    Ok(format!("{status}\n{}", String::from_utf8_lossy(&buf)))
}
pub struct Change {
    pub file: String,
    pub before: Option<String>,
    pub after: String,
}
impl Change {
    pub fn undo(&self, root: &Path) -> Result<()> {
        let path = resolve(root, &self.file)?;
        if let Some(before) = &self.before {
            save(&path, before, Some(&self.after))?;
        } else {
            ensure!(read(&path)? == self.after, "文件已被其他程序修改");
            fs::remove_file(path)?;
        }
        Ok(())
    }
}
#[cfg(test)]
fn execute(root: &Path, name: &str, args: &Value, stop: &AtomicBool) -> Result<String> {
    record(root, name, args, stop, |_| {})
}
pub fn record(
    root: &Path,
    name: &str,
    args: &Value,
    stop: &AtomicBool,
    on_change: impl FnOnce(Change),
) -> Result<String> {
    let field = |key: &str| {
        args[key]
            .as_str()
            .with_context(|| format!("缺少参数 {key}"))
    };
    match name {
        "bash" => shell(root, field("command")?, stop),
        "glob" | "grep_search" => {
            let pattern = field("pattern")?;
            let glob = if name == "glob" {
                Some(glob::Pattern::new(pattern)?)
            } else {
                None
            };
            let mut output = String::new();
            for p in files(root).take(20000) {
                if stop.load(Ordering::Relaxed) || output.len() > 20000 {
                    break;
                }
                if let Some(g) = &glob {
                    if g.matches_path(&p) {
                        output.push_str(&format!("{}\n", p.display()));
                    }
                } else if let Ok(text) = read(&root.join(&p)) {
                    for (i, line) in text
                        .lines()
                        .enumerate()
                        .filter(|(_, l)| l.contains(pattern))
                    {
                        output.push_str(&format!(
                            "{}:{}: {}\n",
                            p.display(),
                            i + 1,
                            line.chars().take(300).collect::<String>()
                        ));
                        if output.len() > 20000 {
                            break;
                        }
                    }
                }
            }
            Ok(output)
        }
        "read_file" | "edit" | "write_file" => {
            let path = resolve(root, field("file_path")?)?;
            if name == "read_file" {
                let offset = args["offset"].as_u64().unwrap_or(0) as usize;
                return Ok(read(&path)?.chars().skip(offset).take(24000).collect());
            }
            let old = if path.try_exists()? {
                Some(read(&path)?)
            } else {
                None
            };
            let text = if name == "edit" {
                let source = old.as_deref().context("文件不存在")?;
                let from = field("old_string")?;
                ensure!(
                    !from.is_empty() && source.matches(from).count() == 1,
                    "替换目标必须唯一"
                );
                source.replacen(from, field("new_string")?, 1)
            } else {
                field("content")?.to_owned()
            };
            ensure!(
                text.len() <= 1_000_000 && !text.contains('\0'),
                "仅支持 1 MB 以内的文本"
            );
            save(&path, &text, old.as_deref())?;
            on_change(Change {
                file: field("file_path")?.into(),
                before: old,
                after: text,
            });
            Ok("已保存".into())
        }
        _ => bail!("未知工具"),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn edit_and_conflict() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        let stop = AtomicBool::new(false);
        assert!(resolve(root, "../test").is_err());
        let path = root.join("中文.rs");
        save(&path, "abc", None)?;
        execute(
            root,
            "edit",
            &json!({"file_path":"中文.rs","old_string":"b","new_string":"z"}),
            &stop,
        )?;
        assert!(save(&path, "oops", Some("abc")).is_err());
        assert_eq!(read(&path)?, "azc");
        assert!(
            execute(root, "grep_search", &json!({"pattern":"azc"}), &stop)?.contains("中文.rs")
        );
        Ok(())
    }
    #[cfg(unix)]
    #[test]
    fn terminal_and_cancel() -> Result<()> {
        let dir = tempfile::tempdir()?;
        assert!(shell(dir.path(), "printf ready", &AtomicBool::new(false))?.contains("ready"));
        assert!(shell(dir.path(), "sleep 10", &AtomicBool::new(true)).is_err());
        Ok(())
    }
    #[cfg(unix)]
    #[test]
    fn reject_link() {
        let d = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink("/", d.path().join("link")).unwrap();
        assert!(resolve(d.path(), "link/etc").is_err());
    }
}

#[cfg(test)]
#[test]
fn rollback_conflict() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("note");
    fs::write(&path, "initial")?;
    let mut saved = None;
    record(
        dir.path(),
        "write_file",
        &serde_json::json!({"file_path":"note","content":"changed"}),
        &AtomicBool::new(false),
        |c| saved = Some(c),
    )?;
    let change = saved.unwrap();
    fs::write(&path, "external")?;
    assert!(change.undo(dir.path()).is_err());
    assert_eq!(read(&path)?, "external");
    fs::write(&path, "changed")?;
    change.undo(dir.path())?;
    assert_eq!(read(&path)?, "initial");
    Ok(())
}
