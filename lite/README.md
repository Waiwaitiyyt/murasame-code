# 丛雨 Code Lite 实验版

本次针对 Linux x64。保留原版 Electron 入口和前端，轻量版由系统 Chromium 应用窗口、Node.js 工作台服务和可选的 Rust 原生程序组成。Rust 负责启动和工作区快照。代理、会话、文件编辑、工具授权继续使用项目现有实现。窗口与服务通过 Chromium 调试管道通信，无需监听 HTTP 端口。

## 构建与启动

从仓库根目录执行。需要项目 npm 依赖、Node.js 18.18+、系统 Chromium、tar 和可用的图形会话。可以用 MURASAME_BROWSER 指定 Chromium 可执行文件。Rust 版还需要支持 Edition 2021 的稳定工具链，原生模块无第三方 crate。

```sh
npm run build:lite
tmp/murasame-lite/murasame-lite
```

没有 Cargo 时可执行 `npm run build:lite:fallback`。两个命令会重建同一个 tmp/murasame-lite 目录，分别生成 tmp/murasame-lite.tar.gz 和 tmp/murasame-lite-fallback.tar.gz。解压后运行目录内的 murasame-lite。当前仅构建了回退包，Rust 源码尚未编译验证。

首次启动默认进入 Galgame，Ctrl+G 切换，Ctrl+O 输入工作目录绝对路径，Ctrl+B 切换侧栏。桌面偏好和工作台会话索引保存在独立的 murasame-lite 配置目录。代理配置和默认会话沿用原 CLI 存储，避免两版同时操作同一项目。

## 与原版的差异

| 功能 | 轻量版状态 |
| --- | --- |
| Galgame 对话、表情、AUTO、SKIP、LOG、换装 | 复用原版脚本，保留全部 31 张引用立绘。验证了资源、换装和模式设置，未实测绘制 |
| 工作区、会话、终端 | 已测临时目录内读写、越界拦截、保存冲突、会话增删改和命令输出 |
| 模型与工具授权 | 复用原版逻辑，原有测试通过。未联网调用模型 |
| 表格、DOCX、PDF、图片 | 已测 CSV 读取。DOCX 编辑器按需加载，其他格式未做界面验收 |
| 原生菜单、文件对话框 | 常用入口放在工作台设置和快捷键中，选择目录和图片改为输入绝对路径 |
| 桌宠、托盘、自启动、独立番茄钟 | 保留在 Electron 版，轻量版未接入 |

## 本机测量

基线为 c0a92ca 的 Linux Electron 28.3.3 解包目录，使用本机 electron-builder 和缓存运行时。两边都使用 tar 和默认 gzip 压缩。轻量版体积不含系统 Chromium 和 Node.js。原版包含完整运行时、桌宠等功能及未被 Galgame 引用的图片，因此体积差包含运行时外置和功能范围变化。

| 指标 | Electron 原版 | Lite 回退版 |
| --- | ---: | ---: |
| tar.gz 字节 | 156,883,468 | 16,009,093 |
| 解包目录表观字节数 | 417,297,908 | 22,603,582 |
| 工作台后台模块加载中位数 | 340 ms | 112 ms |
| 工作区快照中位数 | 1,659 ms | 801 ms |

模块测试使用 Node 24.20.0，每轮各开新进程，模拟 Electron 接口，原版主文件预读，计时覆盖模块求值和依赖初始化。轻量版合并了依赖并延后加载 XLSX。9 轮结果按毫秒计，原版为 340、406、348、335、334、322、320、341、349，回退版为 106、108、113、112、122、121、107、121、102。

快照测试使用 20 个目录，每目录 100 个 4 KiB 文件。预热后核对内容和模式，交替先后顺序共 9 轮。原版为 1748、1756、2037、1818、1659、1476、1530、1447、1511，回退版为 881、1131、865、950、743、777、735、801、748。回退版每批并发处理最多 16 个文件。新实现跳过放不进剩余额度的文件，仍可收录后续小文件。5000 文件和 40 MiB 上限意味着快照不能替代完整备份。

沙箱网络不可用，无法下载 Rust。Electron 和 Chromium 都在图形初始化阶段被沙箱阻止。没有真实窗口首屏、内存、帧率或 Rust 性能数据。模拟浏览器只验证管道握手、脚本注入和偏好读取。

## 复测

```sh
npm test
npm run build:lite:fallback
node lite/check.cjs
test_home=$(mktemp -d)
HOME="$test_home" XDG_CONFIG_HOME="$test_home" MURASAME_BROWSER="$PWD/lite/mock-browser.cjs" timeout 10 tmp/murasame-lite/murasame-lite
git show c0a92ca:desktop/main.cjs >tmp/original-main.cjs
for i in $(seq 1 9); do
  node lite/bench-load.cjs original
  node lite/bench-load.cjs lite
done
node lite/bench.cjs
```

在有 Rust 的主机完成 npm run build:lite 后，用以下命令单独验证原生程序和快照。

```sh
export MURASAME_NATIVE="$PWD/tmp/murasame-lite/murasame-lite"
node lite/check.cjs
node lite/bench.cjs
```
