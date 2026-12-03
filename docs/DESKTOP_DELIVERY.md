# 98agent 桌面端与便携包交付说明

日期：2026-12-02

## 1. 技术方案（纯原生 Rust，无浏览器内核）

- **桌面宿主与界面**：纯原生 **Rust**（`eframe` / `egui` + `rfd` 原生 Win32 文件夹选择框），直接渲染 Windows 98 复古风格界面，**零 Electron、零 Chromium、零 WebView2**。
- **核心通信**：原生 Rust 程序在后台以无黑框模式（`CREATE_NO_WINDOW`）启动随包内置的 `runtime/node.exe`，通过 JSON Lines（stdin/stdout）与 `resources/core/dist/stdio.js`（Pi SDK 1.7.0）通信。
- **中文字体与代码清晰度**：自动加载 Windows 系统微软雅黑（`msyh.ttc`）与等宽字体（`consola.ttf`），确保中文对话与代码块清晰锐利。

## 2. 已实现功能清单

- **提供商与 Pi 内置预设（全量导入）**：
  - 新增核心接口 `providers.presets`，直接从 Pi 1.7.0 读取全部内置提供商与模型目录（共 **33 个预设**，包含 DeepSeek、OpenAI、Anthropic、Google、xAI、OpenRouter、Moonshot AI / Kimi、Z.AI / 智谱、Qwen、MiniMax、Xiaomi、Groq、Mistral、Cerebras、Together、Fireworks、NVIDIA、Hugging Face 等）。
  - 核心支持全部 5 种 Pi API 密钥接口类型：`openai-compatible`、`openai-responses`、`anthropic-messages`、`google-generative-ai`、`mistral-conversations`。
  - 设置界面提供可搜索的 Pi 预设列表，点击即可一键填充地址、接口类型与完整模型参数，填入 API Key 即可保存与测试连接。
- **主窗口与聊天体验**：
  - Win98 经典菜单栏（项目 / 会话 / 模型 / 设置 / 帮助）、快捷工具栏、模型下拉切换器与四段下沉状态栏。
  - 实时流式输出、`message.completed` 去重替换、代码块独立渲染与一键复制、按 `toolCallId` 合并的可折叠工具执行卡片、上下文压缩摘要卡片与带恢复按钮的错误提示。
  - 黄色 Win98 风格操作确认栏（允许仅本次 / 拒绝），停止任务自动取消未决确认。
- **技能 (Skills) 与 MCP 管理**：
  - Skills 本地文件夹导入（复制到 `data/skills`）、启停、查看 `SKILL.md`、资源管理器定位、移除登记。
  - MCP 支持 `stdio` 与 `Streamable HTTP`、`mcpServers` JSON 粘贴导入、测试连接与工具发现、`allowedTools` 勾选管理。
- **项目与历史会话**：
  - 原生 Win32 文件夹选择、最近项目切换（不混用跨项目上下文）、重启自动恢复最近会话、外部项目路径重定位、手动压缩上下文。

## 3. 开发运行与打包命令

```powershell
# 安装 Node 核心依赖（缓存留在 data/cache/npm）
$env:npm_config_cache = Join-Path $PWD 'data\cache\npm'
npm ci --ignore-scripts --no-audit --no-fund

# 编译核心 + 纯原生 Rust 发布版
npm run build

# 启动开发运行
npm run dev

# 打包 Windows 便携版到 release/98agent/
npm run package

# 运行全部自动化验证（核心 7 项 + 原生 Rust 与便携包 3 项）
npm run test:all
```

## 4. 便携目录结构、升级与迁移

打包产物位于 `release/98agent/`（纯原生 `98agent.exe` + 随包 `runtime/node.exe` + `resources/core/`，无需预装 Node.js 或全局 Pi）：

```text
98agent/
├─ 98agent.exe             纯原生 Rust Win98 界面程序
├─ 使用说明.txt
├─ runtime/
│  └─ node.exe             随包内置 Node.js 运行时
├─ resources/
│  └─ core/                核心编译产物与 Pi 1.7.0 生产依赖
└─ data/                   运行时自动生成的全部便携数据
   ├─ settings.json        版本与设置
   ├─ providers.json       提供商与模型配置
   ├─ credentials/         AES-256-GCM 便携加密凭据与本地密钥
   ├─ projects.json        最近项目列表
   ├─ sessions/            历史会话与压缩上下文
   ├─ skills/              已导入技能副本
   ├─ mcp/                 MCP 配置与托管目录
   ├─ cache/               临时缓存
   └─ logs/                日志
```

- **路径定位与只读保护**：以 `98agent.exe` 所在目录作为 `appRoot`，与启动工作目录无关；启动前检查 `<appRoot>/data` 可写性，不可写时弹窗明确报错并退出，不静默回退到用户主目录。
- **升级与迁移**：升级时保留 `data/` 替换其余文件即可；跨目录/跨机迁移时保留完整 `data/`（含 `data/credentials/`）。
