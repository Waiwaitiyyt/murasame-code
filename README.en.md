# Murasame Code

[简体中文](README.md) · [日本語](README.ja.md)

A Rust desktop coding assistant with a visual novel interface and a command line. Build with a stable Rust toolchain using `cargo build --release --locked`. Run `target/release/murasame` from your workspace. On Linux, use X11 or XWayland, OpenGL and a CJK font. Set MURASAME_FONT to override the font path.

Open 设置 to configure Claude or an OpenAI-compatible service. API keys and session history are stored locally under ~/.murasame/native. Click the scene to finish a line or advance. Switch to 文本模式 for the full conversation. Use `murasame --repl` for interactive terminal sessions or `murasame -p "question"` for a single response.

Review tool requests carefully. Approved shell commands run with your user privileges and may access files outside the workspace. Press Ctrl+G to switch between text and visual novel modes. Use /config for model settings. Streaming, basic desktop pet and timer controls, and limited document previews are available. Localization and themes are incomplete. Tray integration and automatic startup are missing. See the [Chinese guide](README.md) for measurements.
