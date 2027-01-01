mod agent;
mod layers;
mod scene;
mod ui;
mod workspace;
use anyhow::{Context, Result};
use std::{
    env,
    io::{self, IsTerminal, Read},
    sync::atomic::AtomicBool,
};
fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--help" || a == "-h") {
        println!("murasame [--gui | --pet-only | -p <问题> | --repl | --version]\n无参数打开原生工作台。模型配置保存在 ~/.murasame/native/config.json。");
        return Ok(());
    }
    if args.first().is_some_and(|a| a == "--version") {
        println!("murasame {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let config = agent::Config::load().context("读取配置失败")?;
    let root = env::current_dir()?.canonicalize()?;
    if args.is_empty() || matches!(args[0].as_str(), "--gui" | "--pet-only") {
        return ui::open(config, root);
    }
    let repl = args[0] == "--repl";
    let mut history = vec![];
    loop {
        let mut prompt = String::new();
        if repl {
            eprint!("主人 › ");
            if io::stdin().read_line(&mut prompt)? == 0 || prompt.trim() == "/exit" {
                break;
            }
        } else if args == ["-p"] {
            io::stdin().read_to_string(&mut prompt)?;
        } else {
            prompt = args[usize::from(args[0] == "-p")..].join(" ");
        }
        if prompt.trim().is_empty() {
            if repl {
                continue;
            } else {
                anyhow::bail!("请输入问题")
            }
        }
        history.push(("user".into(), prompt));
        let answer = agent::run(
            &config,
            &root,
            &history,
            &AtomicBool::new(false),
            |name, args| {
                if !io::stdin().is_terminal() {
                    return false;
                }
                eprintln!("允许 {name} {args} 吗？输入 yes 确认");
                let mut s = String::new();
                io::stdin().read_line(&mut s).is_ok() && s.trim() == "yes"
            },
            |event| {
                if let agent::Progress::Status(s) = event {
                    eprintln!("{s}")
                }
            },
        )?;
        println!("{answer}");
        history.push(("assistant".into(), answer));
        if !repl {
            break;
        }
    }
    Ok(())
}
