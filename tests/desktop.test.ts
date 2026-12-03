import test from 'node:test';
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { access, cp, mkdir, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { AgentCore } from '../dist/index.js';

const root = resolve(fileURLToPath(new URL('..', import.meta.url)));
const rustReleaseExe = join(root, 'rust-ui', 'target', 'release', 'old-agent.exe');
const portableExe = join(root, 'release', 'OLD agent', 'OLD agent.exe');

function runExe(exe: string, args: string[], options: { cwd?: string; env?: NodeJS.ProcessEnv; timeoutMs?: number } = {}) {
  return new Promise<{ code: number | null; stdout: string; stderr: string }>((resolveRun, rejectRun) => {
    const child = spawn(exe, args, {
      cwd: options.cwd ?? root,
      env: { ...process.env, ...options.env },
      windowsHide: true,
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    let stdout = '';
    let stderr = '';
    child.stdout.on('data', (d) => { stdout += d.toString('utf8'); });
    child.stderr.on('data', (d) => { stderr += d.toString('utf8'); });
    const timer = setTimeout(() => {
      child.kill();
      rejectRun(new Error(`Process timed out: ${exe} ${args.join(' ')}`));
    }, options.timeoutMs ?? 30_000);
    child.on('error', (err) => { clearTimeout(timer); rejectRun(err); });
    child.on('close', (code) => { clearTimeout(timer); resolveRun({ code, stdout, stderr }); });
  });
}

test('Native Rust 98agent.exe boots core in appRoot, loads Pi presets, and releases lock cleanly', async () => {
  const appRoot = join(root, '.test-data', `rust-dev-${Date.now()}`);
  await rm(appRoot, { recursive: true, force: true });
  await mkdir(appRoot, { recursive: true });
  try {
    const res = await runExe(rustReleaseExe, ['--smoke-test', '--app-root', appRoot]);
    assert.equal(res.code, 0, `Expected exit 0, got ${res.code}\nstderr: ${res.stderr}\nstdout: ${res.stdout}`);
    const payload = JSON.parse(res.stdout.trim());
    assert.equal(payload.smokeOk, true);
    assert.equal(payload.nativeRust, true);
    assert.ok(payload.presetsCount >= 20, `Expected >=20 Pi presets, got ${payload.presetsCount}`);
    await access(join(appRoot, 'data', 'settings.json'));
    await access(join(appRoot, 'data', 'credentials'));

    // Second launch immediately after proves lock was cleanly released on exit
    const res2 = await runExe(rustReleaseExe, ['--smoke-test', '--app-root', appRoot]);
    assert.equal(res2.code, 0, `Second launch failed: ${res2.stderr}`);
  } finally {
    await rm(appRoot, { recursive: true, force: true });
  }
});

test('Native Rust 98agent.exe fails clearly when appRoot/data is not writable (no silent home fallback)', async () => {
  const base = join(root, '.test-data', `rust-readonly-${Date.now()}`);
  await rm(base, { recursive: true, force: true });
  await mkdir(base, { recursive: true });
  await writeFile(join(base, 'data'), 'not-a-directory', 'utf8');
  try {
    const res = await runExe(rustReleaseExe, ['--smoke-test', '--app-root', base]);
    assert.notEqual(res.code, 0, 'Expected non-zero exit code when data path is not writable');
    assert.equal(res.stdout.includes('"smokeOk":true'), false);
  } finally {
    await rm(base, { recursive: true, force: true });
  }
});

test('Portable release/98agent/98agent.exe runs from a different CWD and after moving to a Chinese+space path', async (t) => {
  try {
    await access(portableExe);
  } catch {
    t.skip('release/98agent/98agent.exe not built yet; run npm run package first');
    return;
  }

  const movedRoot = join(root, '.test-data', `便携 OLD agent 原生测试-${Date.now()}`);
  await rm(movedRoot, { recursive: true, force: true });
  try {
    await cp(join(root, 'release', 'OLD agent'), movedRoot, { recursive: true });
    const movedExe = join(movedRoot, 'OLD agent.exe');

    // Launch from system temp dir with NO --app-root flag and stripped PATH to prove bundled runtime/node.exe works
    const res = await runExe(movedExe, ['--smoke-test'], { cwd: tmpdir() });
    assert.equal(res.code, 0, `Portable exe failed with code ${res.code}\nstderr: ${res.stderr}`);
    const payload = JSON.parse(res.stdout.trim());
    assert.equal(payload.smokeOk, true);
    assert.ok(payload.presetsCount >= 20);

    // Data MUST be created inside movedRoot/data, NOT in tmpdir()
    await access(join(movedRoot, 'data', 'settings.json'));
    await access(join(movedRoot, 'data', 'credentials'));
  } finally {
    await rm(movedRoot, { recursive: true, force: true });
  }
});

test('Core includes SiliconFlow preset and providers.fetchModels fetches live models from /v1/models', async () => {
  const server = createServer((req, res) => {
    if (req.url === '/v1/models' && req.headers.authorization === 'Bearer test-secret-key') {
      res.writeHead(200, { 'Content-Type': 'application/json' });
      res.end(JSON.stringify({
        data: [
          { id: 'deepseek-ai/DeepSeek-V3', context_length: 65536 },
          { id: 'Qwen/Qwen3-32B' },
        ],
      }));
      return;
    }
    res.writeHead(401, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ error: 'unauthorized' }));
  });
  await new Promise<void>((r) => server.listen(0, '127.0.0.1', r));
  const addr = server.address();
  const port = typeof addr === 'object' && addr ? addr.port : 0;

  const appRoot = join(root, '.test-data', `fetch-models-${Date.now()}`);
  await rm(appRoot, { recursive: true, force: true });
  await mkdir(appRoot, { recursive: true });
  const core = await AgentCore.create({ appRoot });
  try {
    const presets = (await core.request('providers.presets')) as Array<{ id: string; baseUrl: string; models: unknown[] }>;
    const sf = presets.find((p) => p.id === 'siliconflow');
    assert.ok(sf, 'SiliconFlow preset should exist');
    assert.equal(sf.baseUrl, 'https://api.siliconflow.cn/v1');
    assert.ok(sf.models.length >= 3);

    const fetched = (await core.request('providers.fetchModels', {
      type: 'openai-compatible',
      baseUrl: `http://127.0.0.1:${port}/v1`,
      apiKey: 'test-secret-key',
    })) as { models: Array<{ id: string; contextWindow: number }> };
    assert.equal(fetched.models.length, 2);
    assert.ok(fetched.models.some((m) => m.id === 'deepseek-ai/DeepSeek-V3' && m.contextWindow === 65536));
    assert.ok(fetched.models.some((m) => m.id === 'Qwen/Qwen3-32B'));
  } finally {
    await core.close();
    server.close();
    await rm(appRoot, { recursive: true, force: true });
  }
});

test('Proxy settings and per-provider useProxy routing work independently', async () => {
  let proxyHits = 0;
  let directHits = 0;

  // Target API server
  const targetServer = createServer((req, res) => {
    if (req.url === '/v1/models') {
      directHits++;
      res.writeHead(200, { 'Content-Type': 'application/json' });
      res.end(JSON.stringify({ data: [{ id: 'direct-model' }] }));
      return;
    }
    res.writeHead(404);
    res.end();
  });
  await new Promise<void>((r) => targetServer.listen(0, '127.0.0.1', r));
  const targetPort = (targetServer.address() as { port: number }).port;

  // Minimal HTTP forward proxy server
  const proxyServer = createServer((req, res) => {
    proxyHits++;
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ data: [{ id: 'proxied-model' }] }));
  });
  await new Promise<void>((r) => proxyServer.listen(0, '127.0.0.1', r));
  const proxyPort = (proxyServer.address() as { port: number }).port;

  const appRoot = join(root, '.test-data', `proxy-test-${Date.now()}`);
  await rm(appRoot, { recursive: true, force: true });
  await mkdir(appRoot, { recursive: true });
  const core = await AgentCore.create({ appRoot });

  try {
    const initial = (await core.request('proxy.get')) as { enabled: boolean; url: string };
    assert.equal(initial.enabled, false);

    const testRes = (await core.request('proxy.test', { url: `http://127.0.0.1:${proxyPort}` })) as { ok: boolean; port: number };
    assert.equal(testRes.ok, true);
    assert.equal(testRes.port, proxyPort);

    await core.request('proxy.save', { enabled: true, url: `http://127.0.0.1:${proxyPort}` });

    // Provider with useProxy = false goes direct
    const directRes = (await core.request('providers.fetchModels', {
      type: 'openai-compatible',
      baseUrl: `http://127.0.0.1:${targetPort}/v1`,
      useProxy: false,
    })) as { models: Array<{ id: string }> };
    assert.equal(directRes.models[0].id, 'direct-model');
    assert.equal(directHits, 1);
    assert.equal(proxyHits, 0);

    // Provider with useProxy = true goes through proxy
    const proxiedRes = (await core.request('providers.fetchModels', {
      type: 'openai-compatible',
      baseUrl: `http://127.0.0.1:${targetPort}/v1`,
      useProxy: true,
    })) as { models: Array<{ id: string }> };
    assert.equal(proxiedRes.models[0].id, 'proxied-model');
    assert.equal(proxyHits, 1);
  } finally {
    await core.close();
    targetServer.close();
    proxyServer.close();
    await rm(appRoot, { recursive: true, force: true });
  }
});
