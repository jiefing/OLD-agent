import { Client } from '@modelcontextprotocol/sdk/client/index.js';
import { StdioClientTransport } from '@modelcontextprotocol/sdk/client/stdio.js';
import { StreamableHTTPClientTransport } from '@modelcontextprotocol/sdk/client/streamableHttp.js';
import type { ToolDefinition } from '@earendil-works/pi-coding-agent';
import type { TSchema } from 'typebox';
import { mkdir, writeFile } from 'node:fs/promises';
import { randomUUID, createHash } from 'node:crypto';
import { spawn } from 'node:child_process';
import { Storage, Vault } from './storage.js';
import { childEnvironment } from './tools.js';
import { Approvals } from './approvals.js';
import { check, validId, nonempty, httpUrl, CoreError, type McpConfig } from './types.js';

type Connection = { client: Client; transport: StdioClientTransport | StreamableHTTPClientTransport; tools: Awaited<ReturnType<Client['listTools']>>['tools'] };
async function closeTransport(client: Client, transport: Connection['transport']) {
  if (process.platform === 'win32' && transport instanceof StdioClientTransport && transport.pid) {
    await new Promise<void>(resolve => {
      const child = spawn('taskkill.exe', ['/PID', String(transport.pid), '/T', '/F'], { windowsHide: true, stdio: 'ignore' });
      child.once('error', () => resolve()); child.once('close', () => resolve());
    });
  }
  await client.close();
}
export class McpManager {
  private items: McpConfig[] = [];
  private connections = new Map<string, Connection>();
  private states = new Map<string, { state: string; error?: string; toolCount?: number }>();
  constructor(private storage: Storage, private vault: Vault) {}
  async init(): Promise<void> { this.items = await this.storage.read('mcp/servers.json', []); }
  list() {
    return this.items.map(s => ({ ...structuredClone(s), ...this.states.get(s.id),
      state: this.states.get(s.id)?.state ?? (s.enabled ? 'disconnected' : 'disabled'),
      secretFields: Object.keys(this.secrets(s.id)),
    }));
  }
  private get(id: string): McpConfig {
    validId(id); const item = this.items.find(s => s.id === id);
    if (!item) throw new CoreError('NOT_FOUND', 'MCP 服务不存在'); return item;
  }
  private secrets(id: string): Record<string, string> { return JSON.parse(this.vault.get(`mcp:${id}`) || '{}'); }
  async save(input: McpConfig): Promise<void> {
    validId(input.id); nonempty(input.name, '服务名称'); check(typeof input.enabled === 'boolean', 'enabled 必须为布尔值');
    check(Array.isArray(input.allowedTools) && input.allowedTools.every(t => typeof t === 'string'), 'allowedTools 必须为工具名数组');
    let secrets: Record<string, string> | undefined;
    const base = { id: input.id, name: input.name, enabled: input.enabled, allowedTools: [...input.allowedTools] };
    const copy: McpConfig = input.transport === 'stdio'
      ? { ...base, transport: 'stdio', command: input.command, args: input.args, env: input.env }
      : { ...base, transport: input.transport, url: input.url, headers: input.headers };
    if (copy.transport === 'stdio') {
      nonempty(copy.command, '命令'); check(Array.isArray(copy.args) && copy.args.every(a => typeof a === 'string'), '命令参数必须为字符串数组');
      secrets = copy.env; delete copy.env;
    } else {
      check(copy.transport === 'http', '支持 stdio 和 Streamable HTTP'); httpUrl(copy.url);
      secrets = copy.headers; delete copy.headers;
    }
    if (secrets !== undefined) {
      check(secrets && typeof secrets === 'object' && Object.values(secrets).every(s => typeof s === 'string'), '环境变量或请求头必须为字符串映射');
      await this.vault.set(`mcp:${copy.id}`, JSON.stringify(secrets));
    }
    await this.disconnect(copy.id);
    const next = [...this.items.filter(s => s.id !== copy.id), copy];
    await this.storage.write('mcp/servers.json', next); this.items = next;
  }
  async enable(id: string, enabled: boolean): Promise<void> { await this.save({ ...this.get(id), enabled }); }
  async remove(id: string): Promise<void> {
    this.get(id); await this.disconnect(id);
    const next = this.items.filter(s => s.id !== id);
    await this.storage.write('mcp/servers.json', next); this.items = next;
    await this.vault.set(`mcp:${id}`);
  }
  /** Import disabled entries. No subprocess or network connection is started by importing. */
  async importJson(json: string): Promise<string[]> {
    const raw = JSON.parse(json);
    check(raw.mcpServers && typeof raw.mcpServers === 'object' && !Array.isArray(raw.mcpServers), '需要 mcpServers 对象');
    const configs: McpConfig[] = Object.entries(raw.mcpServers).map(([name, value]) => {
      check(value && typeof value === 'object', `${name} 配置无效`);
      const v = value as Record<string, any>;
      const base = { id: randomUUID(), name, enabled: false, allowedTools: [] };
      if (v.command) {
        nonempty(v.command, '命令'); check(!v.args || Array.isArray(v.args) && v.args.every((x: unknown) => typeof x === 'string'), '命令参数无效');
        return { ...base, transport: 'stdio', command: v.command, args: v.args ?? [], env: v.env };
      }
      check(!v.type || ['http', 'streamable-http'].includes(v.type), '当前远程 MCP 仅支持 Streamable HTTP，不支持旧 SSE');
      httpUrl(v.url); return { ...base, transport: 'http', url: v.url, headers: v.headers };
    });
    for (const config of configs) await this.save(config);
    return configs.map(c => c.id);
  }
  private async connect(config: McpConfig, signal?: AbortSignal): Promise<Connection> {
    const existing = this.connections.get(config.id); if (existing) return existing;
    const client = new Client({ name: '98agent', version: '0.1.0' });
    this.states.set(config.id, { state: 'connecting' });
    await mkdir(this.storage.path('mcp/home'), { recursive: true });
    const transport = config.transport === 'stdio'
      ? new StdioClientTransport({ command: config.command, args: config.args, cwd: this.storage.path('mcp'),
          env: { ...childEnvironment(this.storage), ...this.secrets(config.id) } as Record<string, string>, stderr: 'pipe' })
      : new StreamableHTTPClientTransport(new URL(config.url), { requestInit: { headers: this.secrets(config.id) } });
    // Drain stderr; never leak subprocess logs into the host's JSON protocol.
    if (transport instanceof StdioClientTransport) transport.stderr?.on('data', () => {});
    const abort = () => { void closeTransport(client, transport).catch(() => {}); };
    const timer = setTimeout(abort, 15_000);
    signal?.addEventListener('abort', abort, { once: true });
    try {
      signal?.throwIfAborted();
      await client.connect(transport, { timeout: 15_000, signal });
      const tools: Connection['tools'] = [];
      let cursor: string | undefined;
      do {
        const page = await client.listTools(cursor ? { cursor } : undefined, { timeout: 15_000, signal });
        tools.push(...page.tools); cursor = page.nextCursor;
        check(tools.length <= 500, 'MCP 工具数量超过 500');
      } while (cursor);
      const connection = { client, tools, transport }; this.connections.set(config.id, connection);
      this.states.set(config.id, { state: 'connected', toolCount: tools.length }); return connection;
    } catch (error) {
      await closeTransport(client, transport).catch(() => {});
      this.states.set(config.id, { state: 'error', error: this.vault.redact(String(error)) }); throw error;
    } finally { clearTimeout(timer); signal?.removeEventListener('abort', abort); }
  }
  async test(id: string) {
    const config = this.get(id);
    const connection = await this.connect(config);
    const tools = connection.tools.map(t => ({ name: t.name, description: t.description, inputSchema: t.inputSchema }));
    if (!config.enabled) await this.disconnect(id);
    return tools;
  }
  async tools(approvals: Approvals, signal?: AbortSignal): Promise<ToolDefinition[]> {
    const result: ToolDefinition[] = [];
    for (const config of this.items.filter(s => s.enabled && s.allowedTools.length)) {
      const { client, tools } = await this.connect(config, signal);
      for (const tool of tools.filter(t => config.allowedTools.includes(t.name))) {
        // Stable, API-safe names without trusting server-provided names as identifiers.
        const name = `mcp_${createHash('sha256').update(`${config.id}:${tool.name}`).digest('hex').slice(0, 24)}`;
        result.push({ name, label: `${config.name} / ${tool.name}`,
          description: `${config.name}: ${tool.description ?? tool.name}`.slice(0, 2000),
          parameters: tool.inputSchema as TSchema, executionMode: 'sequential',
          async execute(_id, args, callSignal) {
            await approvals.request(`${config.name}/${tool.name}`, args, callSignal);
            const value = await client.callTool({ name: tool.name, arguments: args as Record<string, unknown> }, undefined, { timeout: 60_000, signal: callSignal });
            // Serialize resources and structured output too; the text-only MVP does not silently lose them.
            let text = JSON.stringify(value);
            if (text.length > 12000) {
              const log = thisManager.storage.path('logs', `${randomUUID()}.json`);
              await writeFile(log, thisManager.vault.redact(text));
              text = `${text.slice(0, 12000)}\n[结果已截断；完整结果：${log}]`;
            }
            return { content: [{ type: 'text' as const, text: thisManager.vault.redact(text) }], details: { isError: value.isError === true } };
          },
        });
        const thisManager = this;
      }
    }
    return result;
  }
  async disconnect(id: string): Promise<void> {
    const connection = this.connections.get(id); this.connections.delete(id);
    if (connection) await closeTransport(connection.client, connection.transport);
    this.states.delete(id);
  }
  async close(): Promise<void> { for (const id of [...this.connections.keys()]) await this.disconnect(id); }
}
