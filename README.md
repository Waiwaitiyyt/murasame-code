# 丛雨 Code

[English](README.en.md) · [日本語](README.ja.md)

丛雨 Code 是用 Rust 编写的原生桌面编程助手。首次启动进入文本对话，按 Ctrl+G 切换到视觉小说模式，也可以直接使用命令行。应用通过 eframe 和 egui 绘制界面，立绘、图标和背景编入可执行文件。运行不需要浏览器或额外的脚本运行时。

## 构建与运行

使用稳定版 Rust 和系统链接器。在 Linux 上需要 X11 或 XWayland、OpenGL 和中文字体。默认查找 Noto Sans CJK、微软雅黑、苹方等字体，亦可用 MURASAME_FONT 指向本机的字体文件。

```sh
cargo build --release --locked
./target/release/murasame
```

Windows 构建产物为 `target/release/murasame.exe`。当前已在 Linux x86_64 的 WSLg 环境实测，Windows 构建由 CI 检查。

## 第一次使用

1. 从项目目录启动，或点击左上角纸签打开侧栏，选择工作目录。Ctrl+B 可以切换侧栏。
2. 输入 `/config` 打开模型设置，选择 Claude 或 OpenAI 兼容接口，填写地址、模型和密钥。OpenAI 地址应包含服务商要求的版本路径，例如 https://api.openai.com/v1 。
3. 按 Ctrl+G 切换到 Galgame。Enter 发送任务，Shift+Enter 换行。收到回答后点击场景补全文字或翻页。LOG 查看记录，AUTO 自动阅读，SKIP 快进，HIDE 隐藏对话框，OUTFIT 换装，STOP 停止任务。
4. 在侧栏管理会话，用 Ctrl+1、Ctrl+2、Ctrl+3 切换对话、文件、终端。文件页支持 UTF-8 文本编辑、Markdown 和图片预览、CSV/TSV 表格编辑、XLSX 只读预览和 DOCX 文本提取。PDF 交给系统查看器。终端用于非交互命令。
5. 从窗口菜单打开桌宠或番茄钟。也可使用 `murasame --pet-only` 启动桌宠。

### 工具与授权

模型可以读取文件、搜索文件名或文本、写入文件、替换唯一匹配的片段以及执行命令。每次任务最多进行 20 轮模型请求。默认逐次询问，设置中可以取消只读工具的询问。写入、编辑和模型提出的命令始终要单独批准。工具结果会发回当前模型服务。

内置文件工具使用相对路径，拒绝上级目录和符号链接。Shell 命令以当前用户权限执行，可以访问工作目录之外的数据。请在批准前检查完整命令。停止任务会拒绝等待中的授权并丢弃未完成的模型回复，已经发出的网络请求可能持续到超时，已经完成的文件修改不会自动回滚。内置写入和编辑工具支持手动回退，回退前检查文件内容是否已变化。Shell 修改不在回退范围内。

### 配置与数据

桌面和命令行共用 `~/.murasame/native/config.json`。首次使用会尝试读取旧版 `~/.murasame/config.json`，不会覆盖旧文件。密钥明文保存在本地，请勿分享配置。切换接口类型或修改地址时会清空当前密钥。新会话记录按工作目录单独存放在 native 目录。旧版会话不会自动导入。

可用 MURASAME_PROVIDER、MURASAME_MODEL 和 MURASAME_BASE_URL 设置服务。配置中没有密钥时，可使用 MURASAME_API_KEY 或对应的 ANTHROPIC_API_KEY、OPENAI_API_KEY。自定义服务使用环境密钥时需要显式指定匹配的 MURASAME_BASE_URL。

### 命令行

```sh
murasame --gui
murasame --repl
murasame -p "解释这个项目的目录结构"
echo "如何运行测试？" | murasame -p
```

交互终端输入 yes 批准工具，输入 /exit 退出交互。标准输入为管道时，所有需要确认的调用都会被拒绝。

## 验证和对比

```sh
cargo fmt --check
cargo test --release --locked
```

测试用临时目录和本机回环服务验证两个模型协议、工具授权、文件边界、冲突检测、终端执行、停止命令和中文分页，无需真实密钥。

## 和原版的差异

对照基准为 Electron 版 `c0a92ca`。Rust 版支持 Claude 和 OpenAI 兼容流式输出。测试使用本地模拟服务，未覆盖真实供应商。桌宠和番茄钟已有基础操作，托盘、开机启动、提醒和统计、角色事件、语法高亮、完整主题与多语言、旧会话迁移和 Git 级回滚尚未完全还原。

在同一台 Linux x86_64 WSLg 主机，用独立临时用户目录打开 1180×800 的 Galgame 窗口，每版各三次。约每 20 ms 查询 X11，首次检测到窗口三秒后汇总进程树 PSS。窗口出现时间不代表首屏完成时间。下表为中位数，测量在最后调整侧栏模糊效果前进行，测量时未打开侧栏。

| 指标 | Electron | Rust |
| --- | ---: | ---: |
| 首次检测到主窗口 | 720 ms | 73 ms |
| 进程树 PSS | 425.8 MiB | 269.4 MiB |
| 采样进程数 | 7 | 1 |

### 截图对比

同一台主机上比较 1180×775 的内容区域，不包含标题栏和应用菜单。按原坐标逐像素比较，不做缩放或配准。完全一致要求三个 RGB 通道数值均相同，容差列要求每个通道的绝对误差都不超过 8。结果只适用于这些静态画面，字体、抗锯齿、背景模糊和阴影仍有差异。

| 画面 | 通道平均绝对误差 / 255 | 完全一致 | 容差 8 |
| --- | ---: | ---: | ---: |
| Galgame | 1.24 | 32.37% | 97.55% |
| 侧栏 | 3.08 | 1.79% | 92.02% |
| 换装 | 2.09 | 31.27% | 94.36% |
| 设置 | 3.74 | 1.73% | 90.68% |
| 文本对话 | 4.12 | 0.27% | 89.42% |
| 文件 | 1.97 | 14.42% | 95.15% |
| 终端 | 1.72 | 5.53% | 98.05% |

可在图形环境下生成截图并与自己的基准图对比。视图名称为 gal、drawer、outfit、config、normal、files、terminal。

```sh
MURASAME_VIEW=gal MURASAME_SCREENSHOT="$PWD/gal.png" target/release/murasame --gui
cargo run --release --locked --example compare -- original.png gal.png
```

## 许可

代码采用 [GPL-3.0-only](LICENSE)。仓库中的角色和图像素材沿用原项目，相关权利归各自权利人所有。
