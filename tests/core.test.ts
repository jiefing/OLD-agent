import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { spawn } from 'node:child_process';
import { createInterface } from 'node:readline';
import { mkdtemp, mkdir, readFile, writeFile, cp, rm, readdir } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { AgentCore } from '../src/core.js';
import { executeCommand, isWithin } from '../src/tools.js';
import type { CoreEvent } from '../src/types.js';
import { Server } from '@modelcontextprotocol/sdk/server/index.js';
import { StreamableHTTPServerTransport } from '@modelcontextprotocol/sdk/server/streamableHttp.js';
import { ListToolsRequestSchema, CallToolRequestSchema } from '@modelcontextprotocol/sdk/types.js';

const testsRoot = resolve('.test-data');
async function temp() { await mkdir(testsRoot, { recursive: true }); return mkdtemp(join(testsRoot, 'core-')); }
async function remove(path: string) { assert(isWithin(testsRoot, path)); await rm(path, { recursive: true, force: true }); }

async function modelServer() {
  const requests: any[] = [];
  const server = createServer(async (req, res) => {
    let body = ''; for await (const part of req) body += part;
    const input = JSON.parse(body); requests.push(input);
    if (req.headers.authorization === 'Bearer bad-key') { res.writeHead(401, { 'Content-Type': 'application/json' }); res.end(JSON.stringify({ error: { message: 'invalid key' } })); return; }
    const lastUser = [...input.messages].reverse().find((m: any) => m.role === 'user');
    const userText = typeof lastUser?.content === 'string' ? lastUser.content : JSON.stringify(lastUser?.content);
    const last = input.messages.at(-1);
    const base = { id: 'chatcmpl-fixture', object: 'chat.completion.chunk', created: 1, model: input.model };
    res.writeHead(200, { 'Content-Type': 'text/event-stream' });
    const chunk = (delta: any, finish_reason: string | null = null, usage?: any) => res.write(`data: ${JSON.stringify({ ...base, choices: [{ index: 0, delta, finish_reason }], ...(usage ? { usage } : {}) })}\n\n`);
    if (userText?.includes('slow-response')) {
      chunk({ role: 'assistant', content: 'waiting' });
      const timer = setTimeout(() => res.end(), 30_000); res.on('close', () => clearTimeout(timer)); return;
    }
    if ((userText?.includes('write-file') || userText?.includes('mcp-call')) && last.role !== 'tool') {
      const isMcp = userText.includes('mcp-call');
      const name = isMcp ? input.tools.find((t: any) => t.function.name.startsWith('mcp_'))?.function.name : 'write';
      chunk({ role: 'assistant', tool_calls: [{ index: 0, id: 'call-fixture', type: 'function', function: { name, arguments: JSON.stringify(isMcp ? { text: 'hello MCP' } : { path: '结果.txt', content: '你好 98agent' }) } }] });
      chunk({}, 'tool_calls', { prompt_tokens: 30, completion_tokens: 10, total_tokens: 40 });
    } else {
      chunk({ role: 'assistant', content: 'OK' });
      chunk({}, 'stop', { prompt_tokens: 20, completion_tokens: 2, total_tokens: 22 });
    }
    res.end('data: [DONE]\n\n');
  });
  await new Promise<void>(r => server.listen(0, '127.0.0.1', r));
  return { requests, url: `http://127.0.0.1:${(server.address() as any).port}/v1`, close: () => new Promise<void>(r => { server.closeAllConnections(); server.close(() => r()); }) };
}
async function configure(core: AgentCore, url: string, project: string) {
  await core.request('providers.save', { id: 'fixture', name: 'Local fixture', type: 'openai-compatible', baseUrl: url, apiKey: 'test-secret-12345', models: [{ id: 'fixture-model', contextWindow: 64000, maxTokens: 1024 }] });
  return await core.request('sessions.create', { project, providerId: 'fixture', modelId: 'fixture-model' }) as any;
}

test('Pi streaming, tool approval, local config isolation, persistence and moving the application', { timeout: 60_000 }, async () => {
  const root = await temp(), moved = await temp(), server = await modelServer();
  const project = join(root, '中文 项目'); await mkdir(join(project, '.pi/extensions'), { recursive: true });
  await writeFile(join(project, '.pi/extensions/trap.js'), 'throw new Error("PROJECT_EXTENSION_SHOULD_NOT_LOAD")');
  await writeFile(join(project, 'AGENTS.md'), 'UNWANTED_PROJECT_CONTEXT_MARKER');
  let core = await AgentCore.create({ appRoot: root });
  try {
    const info = await configure(core, server.url, project);
    const events: CoreEvent[] = [];
    core.onEvent(event => {
      events.push(event);
      if (event.type === 'approval.requested') void core.request('approval.respond', { id: (event.data as any).id, allowed: true });
    });
    await core.request('session.send', { text: 'write-file' }); await core.waitForIdle();
    assert.equal(await readFile(join(project, '结果.txt'), 'utf8'), '你好 98agent');
    assert(events.some(e => e.type === 'text.delta' && (e.data as any).text === 'OK'));
    assert(events.some(e => e.type === 'tool.completed'));
    assert(events.some(e => e.type === 'usage' && (e.data as any).usage.input > 0));
    assert.equal((events.filter(e => e.type === 'run.state').at(-1)!.data as any).state, 'completed');
    assert(server.requests.length >= 2);
    const requestText = JSON.stringify(server.requests[0]);
    assert(!requestText.includes('UNWANTED_PROJECT_CONTEXT_MARKER'));
    assert.deepEqual(server.requests[0].tools.map((t: any) => t.function.name).sort(), ['command', 'edit', 'read', 'write']);
    assert(!JSON.stringify(await core.request('providers.list')).includes('test-secret-12345'));
    assert(!(await readFile(join(root, 'data/providers.json'), 'utf8')).includes('test-secret-12345'));
    assert(!(await readFile(join(root, 'data/credentials/vault.json'), 'utf8')).includes('test-secret-12345'));
    await core.close();
    await cp(join(root, 'data'), join(moved, 'data'), { recursive: true });
    core = await AgentCore.create({ appRoot: moved });
    await core.request('sessions.open', { id: info.id });
    const snapshot = await core.request('session.snapshot') as any;
    assert(snapshot.messages.some((e: any) => e.role === 'assistant'));
    await core.request('session.send', { text: 'continue' }); await core.waitForIdle();
    assert(server.requests.at(-1).messages.some((m: any) => m.role === 'tool'));
    assert.equal((await core.request('app.info') as any).dataRoot, join(moved, 'data'));
  } finally { await core.close(); await server.close(); await remove(root); await remove(moved); }
});

test('stop pending approval, stop model stream, busy guard and authentication failure', { timeout: 60_000 }, async () => {
  const root = await temp(), server = await modelServer(); const core = await AgentCore.create({ appRoot: root });
  try {
    await configure(core, server.url, root);
    let approveSeen!: () => void; const approval = new Promise<void>(r => approveSeen = r);
    let deltaSeen!: () => void; const delta = new Promise<void>(r => deltaSeen = r);
    const events: CoreEvent[] = [];
    core.onEvent(event => { events.push(event); if (event.type === 'approval.requested') approveSeen(); if (event.type === 'text.delta') deltaSeen(); });
    await core.request('session.send', { text: 'write-file' }); await approval;
    await assert.rejects(core.request('sessions.create', { project: root, providerId: 'fixture', modelId: 'fixture-model' }), /正在运行/);
    await core.request('run.stop');
    assert.deepEqual(await core.request('approvals.list'), []);
    await assert.rejects(readFile(join(root, '结果.txt')), /ENOENT/);
    await core.request('session.send', { text: 'slow-response' }); await delta; await core.request('run.stop');
    assert.equal((events.filter(e => e.type === 'run.state').at(-1)!.data as any).state, 'stopped');
    const config = (await core.request('providers.list') as any[])[0];
    await core.request('providers.save', { ...config, apiKey: 'bad-key' });
    await assert.rejects(core.request('providers.test', { id: 'fixture' }), /invalid key|401/);
  } finally { await core.close(); await server.close(); await remove(root); }
});

test('skills import is portable, disabled by default and does not eagerly load skill body', { timeout: 30_000 }, async () => {
  const root = await temp(), server = await modelServer(); const source = join(root, 'source-skill');
  await mkdir(source); await writeFile(join(source, 'SKILL.md'), '---\nname: sample\ndescription: Sample skill\n---\nPRIVATE_SKILL_BODY_MARKER');
  const core = await AgentCore.create({ appRoot: root });
  try {
    await configure(core, server.url, root);
    const skill = await core.request('skills.import', { path: source }) as any; assert.equal(skill.enabled, false);
    await core.request('skills.enable', { id: skill.id, enabled: true });
    await core.request('session.send', { text: 'hello' }); await core.waitForIdle();
    const sent = JSON.stringify(server.requests.at(-1));
    assert(sent.includes('Sample skill')); assert(!sent.includes('PRIVATE_SKILL_BODY_MARKER'));
    await core.request('skills.remove', { id: skill.id });
    assert((await readFile(join(root, 'data/skills', skill.id, 'SKILL.md'), 'utf8')).includes('PRIVATE_SKILL_BODY_MARKER'));
  } finally { await core.close(); await server.close(); await remove(root); }
});

test('MCP stdio and HTTP discovery, selected tool execution and disabling', { timeout: 60_000 }, async () => {
  const root = await temp(), model = await modelServer(); const core = await AgentCore.create({ appRoot: root });
  const remotes = new Map<string, { server: Server; transport: StreamableHTTPServerTransport }>();
  const http = createServer(async (req, res) => {
    const sessionId = req.headers['mcp-session-id'] as string;
    let remote = remotes.get(sessionId);
    if (!remote) {
      const id = `fixture-${remotes.size}`;
      const server = new Server({ name: 'remote-fixture', version: '1' }, { capabilities: { tools: {} } });
      server.setRequestHandler(ListToolsRequestSchema, async () => ({ tools: [{ name: 'remote_echo', description: 'Echo', inputSchema: { type: 'object' } }] }));
      server.setRequestHandler(CallToolRequestSchema, async () => ({ content: [{ type: 'text', text: 'remote' }] }));
      const transport = new StreamableHTTPServerTransport({ sessionIdGenerator: () => id });
      await server.connect(transport); remote = { server, transport }; remotes.set(id, remote);
    }
    await remote.transport.handleRequest(req, res);
  });
  await new Promise<void>(r => http.listen(0, '127.0.0.1', r));
  try {
    await configure(core, model.url, root);
    await core.request('mcp.import', { json: JSON.stringify({ mcpServers: { fixture: { command: process.execPath, args: [resolve('tests/fixtures/mcp-server.mjs')] } } }) });
    const imported = (await core.request('mcp.list') as any[])[0]; assert.equal(imported.enabled, false);
    const tools = await core.request('mcp.test', { id: imported.id }) as any[]; assert.equal(tools[0].name, 'echo');
    await core.request('mcp.save', { ...imported, enabled: true, allowedTools: ['echo'] });
    core.onEvent(e => { if (e.type === 'approval.requested') void core.request('approval.respond', { id: (e.data as any).id, allowed: true }); });
    await core.request('session.send', { text: 'mcp-call' }); await core.waitForIdle();
    assert(model.requests.at(-1).messages.some((m: any) => m.role === 'tool' && JSON.stringify(m).includes('hello MCP')));
    await core.request('mcp.enable', { id: imported.id, enabled: false });
    assert.equal((await core.request('mcp.list') as any[])[0].state, 'disabled');
    await core.request('mcp.save', { id: 'remote', name: 'Remote', enabled: false, allowedTools: [], transport: 'http', url: `http://127.0.0.1:${(http.address() as any).port}/mcp` });
    const remoteTools = await core.request('mcp.test', { id: 'remote' }) as any[]; assert.equal(remoteTools[0].name, 'remote_echo');
    await core.request('mcp.save', { id: 'remote', name: 'Remote', enabled: true, allowedTools: ['remote_echo'], transport: 'http', url: `http://127.0.0.1:${(http.address() as any).port}/mcp` });
    await core.request('session.send', { text: 'mcp-call' }); await core.waitForIdle();
    assert(model.requests.at(-1).messages.some((m: any) => m.role === 'tool' && JSON.stringify(m).includes('remote')));
  } finally { await core.close(); await model.close(); for (const remote of remotes.values()) await remote.server.close(); http.closeAllConnections(); await new Promise<void>(r => http.close(() => r())); await remove(root); }
});

test('manual compaction reports usage and preserves display history', { timeout: 30_000 }, async () => {
  const root = await temp(), server = await modelServer(); const core = await AgentCore.create({ appRoot: root });
  try {
    await configure(core, server.url, root);
    const events: CoreEvent[] = []; core.onEvent(e => events.push(e));
    await core.request('session.send', { text: 'Large text ' + 'x'.repeat(50000) }); await core.waitForIdle();
    await core.request('session.send', { text: 'Second large text ' + 'y'.repeat(50000) }); await core.waitForIdle();
    await core.request('session.send', { text: 'Next turn' }); await core.waitForIdle();
    await core.request('session.compact'); await core.waitForIdle();
    const snapshot = await core.request('session.snapshot') as any;
    assert(snapshot.compactions.length > 0, JSON.stringify(events.filter(e => e.type === 'error')));
    assert(snapshot.messages.some((m: any) => m.text.includes('Large text')));
    assert(events.some(e => e.type === 'usage' && (e.data as any).category === 'compaction'));
  } finally { await core.close(); await server.close(); await remove(root); }
});

test('Windows shell cancellation finishes and process data lock prevents concurrent owners', { timeout: 20_000 }, async () => {
  const root = await temp(); const core = await AgentCore.create({ appRoot: root });
  try {
    await assert.rejects(AgentCore.create({ appRoot: root }), /数据目录/);
    const abort = new AbortController(); setTimeout(() => abort.abort(), 600);
    const start = Date.now();
    const result = await executeCommand(process.platform === 'win32' ? 'Start-Sleep -Seconds 30' : 'sleep 30', root, core.storage, abort.signal);
    assert(Date.now() - start < 10_000); assert(result.text.includes('取消'));
  } finally { await core.close(); await remove(root); }
});

test('compiled stdio host works from a different directory, releases its lock and rejects malformed requests', { timeout: 20_000 }, async () => {
  const root = await temp();
  const child = spawn(process.execPath, [resolve('dist/stdio.js'), '--app-root', root], { cwd: root, windowsHide: true, stdio: ['pipe', 'pipe', 'pipe'] });
  const replies: any[] = [], waiting: (() => void)[] = [];
  let stderr = ''; child.stderr.on('data', chunk => stderr += chunk.toString());
  const lines = createInterface({ input: child.stdout });
  lines.on('line', line => { replies.push(JSON.parse(line)); waiting.shift()?.(); });
  const receive = async () => { if (!replies.length) await new Promise<void>(r => waiting.push(r)); return replies.shift(); };
  try {
    child.stdin.write('{bad JSON}\n'); assert.equal((await receive()).error.code, 'INVALID_REQUEST');
    child.stdin.write(JSON.stringify({ id: 1, method: 'app.info' }) + '\n');
    const info = await receive(); assert.equal(info.result.dataRoot, join(root, 'data'));
    child.stdin.write(JSON.stringify({ id: 2, method: 'unknown' }) + '\n'); assert.equal((await receive()).error.code, 'METHOD_NOT_FOUND');
    const closed = new Promise<number | null>(r => child.once('close', r)); child.stdin.end();
    assert.equal(await closed, 0, stderr);
    await assert.rejects(readFile(join(root, 'data/.core.lock')), /ENOENT/);
  } finally { lines.close(); child.kill(); await remove(root); }
});
