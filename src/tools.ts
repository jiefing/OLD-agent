import { spawn } from 'node:child_process';
import { realpath, stat, writeFile } from 'node:fs/promises';
import { resolve, relative, dirname, isAbsolute, join } from 'node:path';
import { randomUUID } from 'node:crypto';
import { StringDecoder } from 'node:string_decoder';
import { Type } from 'typebox';
import type { ToolDefinition } from '@earendil-works/pi-coding-agent';
import { Approvals } from './approvals.js';
import { Storage, Vault } from './storage.js';
import { check } from './types.js';

export function isWithin(root: string, target: string): boolean {
  const rel = relative(root, target); return !rel || (!rel.startsWith('..' + (process.platform === 'win32' ? '\\' : '/')) && rel !== '..' && !isAbsolute(rel));
}
/** Resolve the nearest existing ancestor too, so writes through directory links cannot evade review. */
export async function canonicalPath(path: string): Promise<string> {
  try { return await realpath(path); }
  catch (e) {
    if ((e as NodeJS.ErrnoException).code !== 'ENOENT') throw e;
    const parent = dirname(path); if (parent === path) throw e;
    return join(await canonicalPath(parent), relative(parent, path));
  }
}
export function childEnvironment(storage: Storage): NodeJS.ProcessEnv {
  // Do not inherit provider credentials into shell/MCP processes.
  const env: NodeJS.ProcessEnv = {};
  for (const name of ['PATH', 'Path', 'SystemRoot', 'WINDIR', 'COMSPEC', 'PATHEXT', 'LANG', 'LC_ALL', 'NUMBER_OF_PROCESSORS']) {
    if (process.env[name]) env[name] = process.env[name];
  }
  Object.assign(env, {
    HOME: storage.path('mcp', 'home'), USERPROFILE: storage.path('mcp', 'home'),
    APPDATA: storage.path('mcp', 'home'), LOCALAPPDATA: storage.path('cache'),
    XDG_CONFIG_HOME: storage.path('mcp'), XDG_CACHE_HOME: storage.path('cache'),
    TEMP: storage.path('cache/tmp'), TMP: storage.path('cache/tmp'), TMPDIR: storage.path('cache/tmp'),
    npm_config_cache: storage.path('cache/npm'), PYTHONPYCACHEPREFIX: storage.path('cache/python'),
    PI_CODING_AGENT_DIR: storage.path('pi'),
  });
  return env;
}

export async function executeCommand(command: string, cwd: string, storage: Storage, signal?: AbortSignal, timeoutMs = 120_000): Promise<{ text: string; exitCode: number | null }> {
  signal?.throwIfAborted();
  const shell = process.platform === 'win32' ? join(process.env.SystemRoot || 'C:\\Windows', 'System32/WindowsPowerShell/v1.0/powershell.exe') : '/bin/sh';
  const args = process.platform === 'win32' ? ['-NoLogo', '-NoProfile', '-NonInteractive', '-Command', command] : ['-c', command];
  return new Promise((resolvePromise, reject) => {
    const child = spawn(shell, args, { cwd, env: childEnvironment(storage), windowsHide: true, detached: process.platform !== 'win32', stdio: ['ignore', 'pipe', 'pipe'] });
    let output = '', bytes = 0, stopped = false, truncated = false;
    const decoder = new StringDecoder('utf8');
    const collect = (chunk: Buffer) => {
      bytes += chunk.length;
      if (bytes <= 1024 * 1024) output += decoder.write(chunk); else truncated = true;
    };
    child.stdout.on('data', collect); child.stderr.on('data', collect);
    const kill = () => {
      stopped = true;
      if (!child.pid) return;
      if (process.platform === 'win32') {
        const killer = spawn('taskkill.exe', ['/PID', String(child.pid), '/T', '/F'], { windowsHide: true, stdio: 'ignore' });
        killer.on('error', () => child.kill());
      } else { try { process.kill(-child.pid, 'SIGKILL'); } catch { child.kill('SIGKILL'); } }
    };
    signal?.addEventListener('abort', kill, { once: true });
    const timer = setTimeout(kill, timeoutMs);
    const cleanup = () => { clearTimeout(timer); signal?.removeEventListener('abort', kill); };
    child.on('error', e => { cleanup(); reject(e); });
    child.on('close', code => {
      cleanup();
      resolvePromise({ text: output + decoder.end() + (truncated ? '\n[输出超过 1 MiB，后续已丢弃]' : '') + (stopped ? '\n[命令已取消或超时]' : ''), exitCode: code });
    });
  });
}

export async function createTools(cwd: string, storage: Storage, vault: Vault, approvals: Approvals, skillPaths: string[]): Promise<ToolDefinition[]> {
  const pi = await import('@earendil-works/pi-coding-agent');
  const projectRoot = await realpath(cwd);
  const wrap = (tool: ReturnType<typeof pi.createReadTool>, mutation: boolean): ToolDefinition => ({
    name: tool.name, label: tool.label, description: tool.description,
    parameters: tool.parameters, executionMode: 'sequential',
    async execute(id, args, signal, update) {
      const params = args as { path: string; offset?: number; limit?: number };
      const path = await canonicalPath(resolve(cwd, params.path));
      check(!isWithin(storage.path('credentials'), path), '凭据目录不能通过文件工具访问');
      const permittedRead = isWithin(projectRoot, path) || skillPaths.some(p => isWithin(p, path)) || isWithin(storage.path('logs'), path);
      if (mutation || !permittedRead) await approvals.request(tool.name, args, signal);
      signal?.throwIfAborted();
      if (!mutation) {
        const info = await stat(path); check(info.size <= 20 * 1024 * 1024, '文件超过 20 MiB，请通过命令分段处理');
      }
      const result = await tool.execute(id, { ...params, ...(!mutation ? { limit: Math.min(params.limit ?? 200, 500) } : {}) } as never, signal, update);
      return {
        ...result,
        content: result.content.map(c => c.type === 'text' ? { ...c, text: vault.redact(c.text) } : c),
      };
    },
  });
  const tools: ToolDefinition[] = [
    wrap(pi.createReadTool(cwd), false),
    wrap(pi.createWriteTool(cwd) as unknown as ReturnType<typeof pi.createReadTool>, true),
    wrap(pi.createEditTool(cwd) as unknown as ReturnType<typeof pi.createReadTool>, true),
    {
      name: 'command', label: '执行命令', description: `Run a ${process.platform === 'win32' ? 'PowerShell' : 'shell'} command in the project. Requires user approval.`,
      parameters: Type.Object({ command: Type.String(), timeoutSeconds: Type.Optional(Type.Integer({ minimum: 1, maximum: 600 })) }),
      executionMode: 'sequential',
      async execute(_id, raw, signal) {
        const args = raw as { command: string; timeoutSeconds?: number };
        await approvals.request('command', args, signal);
        const result = await executeCommand(args.command, cwd, storage, signal, (args.timeoutSeconds ?? 120) * 1000);
        let text = vault.redact(result.text);
        if (text.length > 12000) {
          const logPath = storage.path('logs', `${randomUUID()}.txt`);
          await writeFile(logPath, text);
          text = `${text.slice(0, 12000)}\n[输出已截断；可用 read 分段读取 ${logPath}]`;
        }
        return { content: [{ type: 'text', text: `Exit: ${result.exitCode}\n${text}` }], details: { exitCode: result.exitCode } };
      },
    },
  ];
  return tools;
}
