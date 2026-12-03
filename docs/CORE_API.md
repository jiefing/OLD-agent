# 核心接入 API v0.1

核心入口：`AgentCore.create({ appRoot })`、`core.request(method, params)`、`core.onEvent(listener)`、`core.close()`。类型见 `src/types.ts` 和构建生成的 `dist/*.d.ts`。

## 传输

桌面宿主可以直接加载 `dist/index.js`，或启动：

```text
<内置 node.exe> <程序目录>/dist/stdio.js --app-root <程序目录>
```

每行一个 JSON 对象。请求和响应以 id 关联；事件没有请求 id，而是携带 sessionId 与 runId。宿主保持 stdin 打开并持续读取 stdout。stdout 不用于普通日志。

```json
{"id":1,"method":"providers.list","params":{}}
{"id":1,"result":[]}
{"id":2,"error":{"code":"INVALID_INPUT","message":"..."}}
{"event":{"sequence":1,"type":"run.state","sessionId":"...","runId":"...","data":{"state":"running"}}}
```

普通配置操作按请求顺序执行。任务运行期间，修改配置、切换会话等操作返回 BUSY；停止和确认回复可以随时处理。连接测试有时间上限，启动真实服务或请求模型，不是纯静态检查。

## 应用、项目和模型

| 方法 | 参数 | 返回 |
| --- | --- | --- |
| app.info | 无 | 版本、数据目录、能力、活动会话/运行标识 |
| projects.list | 无 | 最近项目路径数组 |
| projects.select | path | 规范化后的 path，更新最近项目 |
| providers.list | 无 | 提供商配置与 hasApiKey，不含密钥 |
| providers.save | 下方配置结构，apiKey 可选 | 更新后的提供商列表 |
| providers.remove | id | 更新后的列表；历史会话保留 |
| providers.test | id、可选 modelId | ok、usage；失败返回错误 |
| models.list | 无 | 模型列表，附 providerId/providerName |

提供商示例（模型容量应根据实际服务填写）：

```json
{
  "id":"my-provider",
  "name":"我的提供商",
  "type":"openai-compatible",
  "baseUrl":"https://example.com/v1",
  "apiKey":"用户输入的密钥",
  "models":[{
    "id":"实际模型 ID",
    "name":"显示名称",
    "contextWindow":64000,
    "maxTokens":4096,
    "reasoning":false
  }]
}
```

省略 apiKey 保留已有密钥，传空字符串清除。连接测试会发送一次很短的模型请求，消耗少量 token。当前只实现 OpenAI Chat Completions 兼容接口；不支持 Responses/Anthropic 专用接口和 OAuth 登录。reasoning 为能力描述，当前会话以 off 启动并由 Pi 按模型能力处理。

## 会话

| 方法 | 参数 | 返回 |
| --- | --- | --- |
| sessions.create | project、providerId、modelId | 新会话信息，同时设为活动会话 |
| sessions.list | 无 | 会话信息数组 |
| sessions.open | id | 设为活动会话，返回快照 |
| sessions.relocate | id、project | 迁移/修复项目路径后的会话信息 |
| session.snapshot | 可选 id，默认活动会话 | info、messages、compactions、usage、running |
| session.model | providerId、modelId | 切换活动会话的模型 |
| session.send | text | runId；实际进度通过事件返回 |
| session.compact | 可选 instructions | runId；可能有模型费用 |
| run.stop | 无 | stopped；等待本地任务清理完成 |

`projects.select` 只登记项目，不改变活动会话。聊天前显式新建或打开会话。更换项目建议新建会话；relocate 用于同一项目搬迁，不宜用来混合不相关的项目历史。

快照 messages 使用应用自己的结构：

```typescript
interface ChatMessage {
  id?: string; // 历史快照条目 ID
  role: string; // user、assistant、toolResult 等
  text: string;
  timestamp?: number;
  toolCalls?: { id: string; name: string; arguments: unknown }[];
  toolCallId?: string;
  toolName?: string;
  isError?: boolean;
  stopReason?: string;
  usage?: unknown;
}
```

快照包含完整显示历史，不因上下文压缩而删除旧聊天；compactions 提供压缩摘要。工具结果可按 toolCallId 与调用合并显示。事件中的已完成消息是最终值，应替换对应流式草稿，避免追加成两条回复。运行结束后重新取快照可获得持久化消息 ID。

usage.totals 汇总输入、输出、缓存读写及压缩调用。source 为 pi，表示上游 SDK 归一化的统计，不是自行估算；没有可用记录时 totals 为 null。Pi 可能把提供商缺失的用量归一化为零，因此界面不要把零描述为已验证的免费请求。费用未配置，不对外宣称准确金额。

## 技能

| 方法 | 参数 | 返回 |
| --- | --- | --- |
| skills.list | 无 | id、name、description、enabled、path |
| skills.import | path：含 SKILL.md 的本地文件夹 | 导入条目，默认禁用 |
| skills.enable | id、enabled | 列表 |
| skills.read | id | SKILL.md 文本 |
| skills.remove | id | 列表；保留原始目录及导入副本 |

导入会复制目录，拒绝同名技能、链接和过大的目录。只将启用技能的简介和路径加入上下文；完整正文由 Agent 按需读取。支持 Pi 的 `/skill:名称` 显式调用。当前不自动执行技能目录中的扩展代码。

## MCP

| 方法 | 参数 | 返回 |
| --- | --- | --- |
| mcp.list | 无 | 配置、状态、secretFields 等 |
| mcp.save | 下方配置结构 | 列表 |
| mcp.import | json：JSON 字符串，顶层含 mcpServers | 导入 ID 数组，默认禁用 |
| mcp.enable | id、enabled | 列表 |
| mcp.remove | id | 列表 |
| mcp.test | id | 服务公布的 name、description、inputSchema |

本地配置：

```json
{"id":"local-tools","name":"本地工具","transport":"stdio","command":"node","args":["G:/tools/server.mjs"],"env":{},"enabled":false,"allowedTools":[]}
```

远程配置：

```json
{"id":"remote-tools","name":"远程工具","transport":"http","url":"https://example.com/mcp","headers":{"Authorization":"Bearer ..."},"enabled":false,"allowedTools":[]}
```

远程使用 Streamable HTTP，当前不支持旧 SSE 或 OAuth。env/headers 加密保存，列表仅返回字段名称；保存时省略表示保留，空对象表示清除。命令参数和 URL 属于普通配置，不应把密钥直接嵌在其中。

测试连接会启动本地程序或连接远程地址。测试禁用服务后会关闭连接。enabled=true 且 allowedTools 非空才会在运行前连接并向模型提供所选工具；空数组意味着不暴露任何工具。服务启动失败会阻止该次任务并报告错误。

工具执行超时 60 秒，连接/发现超时 15 秒。Windows 停止时清理本地 MCP 子进程树；远程取消是协议请求，不能保证第三方服务器已回滚或停止其外部操作。

## 确认与事件

`approvals.list` 获取待处理确认。`approval.respond` 参数为 `{ id, allowed: boolean }`，批准仅用于这次调用。停止任务会取消未处理确认。

| 事件 type | data |
| --- | --- |
| run.state | state：starting/running/compacting/stopping/completed/stopped/failed |
| text.delta | text |
| message.completed | message：ChatMessage |
| tool.started | id、name、arguments |
| tool.completed | id、name、result、isError |
| approval.requested | id、tool、arguments |
| approval.resolved | id、allowed |
| usage | source、usage，可选 category=compaction |
| context.compacted | result、error、aborted |
| error | code、message |

sequence 在单个核心进程中递增。UI 应按 sessionId/runId 路由事件。发送返回 runId 不表示任务已完成；以终态事件为准。工具结果中的 details 保留为可选扩展数据，展示正文优先使用 content 中的 text。

常见错误：INVALID_INPUT、BUSY、PROVIDER_MISSING、NOT_FOUND、MODEL_ERROR、RUN_FAILED、SESSION_DATA_MISSING、DATA_LOCKED、CORE_ALREADY_OPEN、DATA_NOT_WRITABLE、METHOD_NOT_FOUND。错误文案由界面按需要组织，保留原始原因供详情查看。
