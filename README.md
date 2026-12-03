# OLD agent

[中文](#中文说明) | [English](#english)

![OLD agent 主界面（纯白主题 / 代码与 Markdown）](docs/screenshot-main.png)

<details>
<summary>查看更多截图 / More Screenshots（淡黄复古背景与数学公式、Win98 设置窗口）</summary>

![淡黄复古背景与数学公式渲染](docs/screenshot-math.png)

![Win98 属性页设置窗口（网络代理与外观）](docs/screenshot-settings.png)

</details>

---

## 中文说明

**OLD agent** 是一款极简、纯粹、便携的 **Windows 98 复古风格桌面 AI Agent**。  
界面采用**纯原生 Rust (`eframe`/`egui`)** 构建，零 Electron / Chromium / WebView2 依赖；核心基于 Node.js / TypeScript（Pi Coding Agent SDK + MCP SDK），开箱即用，绿色便携。

> **语言提示**：当前软件界面仅支持**中文**，英文界面将在后续版本中逐步完善。

### 贡献者 (Contributors)
- **[@jiefing](https://github.com/jiefing)**：项目设计与整体规划、工作安排与协调、BUG 测试、交互体验与视觉优化建议。
- **ChatGPT 6 Astra**：搭建后端 Agent 核心（Node.js / TypeScript + Pi SDK 基础框架）。
- **Antigravity (Google DeepMind)**：纯原生 Rust Windows 98 桌面端重构、90 年代像素风图标与 Win98 控件体系、网络代理分流、Markdown / LaTeX 渲染、原生右键菜单与反色选区、便携打包与发布。

### 灵感与致谢
- **核心引擎**：本项目以 **[Pi](https://github.com/earendil-works/pi)**（`@earendil-works/pi-coding-agent` / `@earendil-works/pi-ai`）为核心引擎构建，感谢 Pi 项目及其作者提供的强大开源 Agent 框架。
- **创意灵感**：项目灵感来源于哔哩哔哩视频 **[BV1kbW76SE4S](https://www.bilibili.com/video/BV1kbW76SE4S)**。
- **视觉参考**：Windows 98 经典视觉风格参考了 [98.css](https://jdan.github.io/98.css/#intro) 与 [Classic.Avalonia](https://github.com/BAndysc/Classic.Avalonia)。
- **桌面界面与协议**：基于 [egui / eframe](https://github.com/emilk/egui) 与 [Model Context Protocol SDK](https://github.com/modelcontextprotocol/typescript-sdk)。

### 核心特性
- **纯原生复古 Win98 界面**：像素对齐 1px 立体斜边、90 年代像素风图标、经典宋体排版、20px 渐变标题栏与 16×14 像素窗口按钮、单行经典菜单栏、原生 Windows 右键菜单。
- **多提供商与模型支持**：内置 34 个主流提供商预设（DeepSeek、硅基流动 SiliconFlow、OpenAI、Anthropic、Google Gemini、OpenRouter、xAI 等），支持一键在线拉取 `/models` 列表与自定义 OpenAI 兼容接口。
- **网络代理分流**：支持全局 HTTP / HTTPS / SOCKS5 代理配置与连通性测试，并可按单个提供商独立开关是否走代理。
- **本地项目与工具能力**：支持项目文件夹读写、命令执行（含操作确认弹窗）、历史会话管理、上下文压缩、本地 Skills 与 MCP 服务接入。
- **Markdown 与数学符号渲染**：自动转换标题、列表、表格、引用下划线、行内代码及常见 LaTeX 符号（如 `→`、`≤`、`≈` 等），用户发言与 AI 回复以清晰分割线区分。
- **绿色便携**：所有配置、加密凭据、历史会话与缓存全部保存在程序同级 `data/` 目录中，拷走即用，不污染系统用户目录。

### 快速使用（Windows 便携版）
1. 前往 [Releases](../../releases) 下载最新的 `OLD-agent-v0.2.0-win64-portable.zip`。
2. 解压到任意**可写目录**（如 `D:\Tools\OLD agent\`，请勿放在无写入权限的 `Program Files`）。
3. 双击 `OLD agent.exe` 运行，无需安装 Node.js 或其他运行时。
4. 在菜单栏点击 `设置(O) -> 提供商与模型...` 配置 API Key，即可开始使用。

### 从旧版本升级（保留历史数据）
所有配置、加密凭据、历史对话、代理与外观设置均保存在程序同级的 `data/` 目录中（新版压缩包不含 `data/`）：
- **方式一**：关闭旧版程序后，将新版压缩包直接解压覆盖到旧目录即可。
- **方式二**：关闭旧版程序，将新版解压到新目录，再把旧目录的整个 `data/` 文件夹复制过去。

### 从源码构建
环境要求：
- Windows 10/11 (x64)
- Node.js >= 22.19
- Rust toolchain (`cargo` / `rustc`)

```bash
# 安装依赖
npm install

# 运行核心测试
npm test

# 构建并打包便携版（默认输出到 release/OLD agent，或使用 --out 指定纯净目录）
npm run package
```

---

## English

**OLD agent** is a minimalist, portable **Windows 98–style desktop AI coding agent**.  
Its UI is built with **pure native Rust (`eframe`/`egui`)** — zero Electron, Chromium, or WebView2 — paired with a Node.js / TypeScript agent core (Pi Coding Agent SDK + MCP SDK).

> **Language Notice**: The application UI is currently **Chinese-only**. English UI localization is planned for a future release.

### Contributors
- **[@jiefing](https://github.com/jiefing)**: Project creator, overall design & roadmap planning, coordination, QA/bug testing, and UX/UI refinement feedback.
- **ChatGPT 6 Astra**: Built the initial Agent core backend (Node.js / TypeScript + Pi SDK foundation).
- **Antigravity (Google DeepMind)**: Pure native Rust Windows 98 UI architecture, 90s pixel-art icon & Win98 controls, proxy routing, Markdown/LaTeX rendering, native context menu & inverted text selection, portable packaging, and release automation.

### Inspiration & Credits
- **Core Engine**: Built on **[Pi](https://github.com/earendil-works/pi)** (`@earendil-works/pi-coding-agent` / `@earendil-works/pi-ai`). Many thanks to the Pi project and its authors for the awesome open-source agent framework.
- **Inspiration**: Inspired by Bilibili video **[BV1kbW76SE4S](https://www.bilibili.com/video/BV1kbW76SE4S)**.
- **UI References**: Authentic Windows 98 visual styling inspired by [98.css](https://jdan.github.io/98.css/#intro) and [Classic.Avalonia](https://github.com/BAndysc/Classic.Avalonia).
- **UI & Protocol**: Powered by [egui / eframe](https://github.com/emilk/egui) and [Model Context Protocol SDK](https://github.com/modelcontextprotocol/typescript-sdk).

### Features
- **Authentic Native Win98 UI**: Pixel-snapped 1px 3D bevels, 90s pixel-art icon, compact 20px gradient title bar with 16×14 pixel window controls, single-row classic menu bar, and native Windows context menu.
- **Multi-Provider & Model Management**: 34 built-in presets (DeepSeek, SiliconFlow, OpenAI, Anthropic, Google Gemini, OpenRouter, xAI, etc.), live `/models` discovery, and custom OpenAI-compatible endpoints.
- **Flexible Proxy Routing**: Global HTTP / HTTPS / SOCKS5 proxy configuration with connectivity testing and per-provider proxy toggles.
- **Local Coding Agent Capabilities**: Project file read/write/edit, PowerShell execution with approval prompts, session history & compaction, local Skills, and MCP server integration.
- **Clean Transcript Formatting**: Automatic Markdown & LaTeX symbol rendering with clean turn dividers between user messages and AI replies.
- **100% Portable**: All settings, encrypted credentials, sessions, and caches live inside the sibling `data/` folder — move the folder anywhere without touching your system profile.

### Quick Start (Windows Portable)
1. Download `OLD-agent-v0.2.0-win64-portable.zip` from [Releases](../../releases).
2. Extract to any **writable folder** (avoid read-only `Program Files`).
3. Double-click `OLD agent.exe` — no pre-installed Node.js required.
4. Open `设置(O) -> 提供商与模型...` to configure your API provider and start chatting.

### Upgrading from an Older Version (Keep Your Data)
All settings, encrypted API keys, chat history, proxy & appearance preferences live inside the sibling `data/` folder (not included in release zips):
- **Option 1**: Close the old app and extract the new zip directly over the existing folder.
- **Option 2**: Extract the new zip into a fresh folder and copy your old `data/` folder into it.

### Build from Source
Requirements:
- Windows 10/11 (x64)
- Node.js >= 22.19
- Rust toolchain (`cargo` / `rustc`)

```bash
# Install dependencies
npm install

# Run core tests
npm test

# Build & package portable bundle
npm run package
```

### License
[MIT](LICENSE)
