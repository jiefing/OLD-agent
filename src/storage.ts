import { mkdir, readFile, writeFile, rename, rm, open } from 'node:fs/promises';
import { join, resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { randomUUID, randomBytes, createCipheriv, createDecipheriv } from 'node:crypto';
import { CoreError } from './types.js';

/** Defaults to the directory containing src/ or dist/, never process.cwd(). */
export function defaultAppRoot(): string { return resolve(dirname(fileURLToPath(import.meta.url)), '..'); }
export class Storage {
  readonly data: string;
  private queue: Promise<unknown> = Promise.resolve();
  private lock?: Awaited<ReturnType<typeof open>>;
  constructor(readonly appRoot: string) { this.data = join(resolve(appRoot), 'data'); }
  path(...parts: string[]): string { return join(this.data, ...parts); }
  async init(): Promise<void> {
    await mkdir(this.data, { recursive: true });
    try {
      const prior = JSON.parse(await readFile(this.path('.core.lock'), 'utf8'));
      if (Number.isInteger(prior.pid) && prior.pid > 0) {
        try { process.kill(prior.pid, 0); }
        catch (error) { if ((error as NodeJS.ErrnoException).code === 'ESRCH') await rm(this.path('.core.lock'), { force: true }); }
      }
    } catch { /* Exclusive creation below handles live, missing and malformed locks. */ }
    // One owner prevents two desktop processes silently losing each other's settings.
    try {
      this.lock = await open(this.path('.core.lock'), 'wx');
      await this.lock.writeFile(JSON.stringify({ pid: process.pid }));
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code === 'EEXIST') {
        throw new CoreError('DATA_LOCKED', `数据目录正在使用，或上次异常退出留下锁文件：${this.path('.core.lock')}`);
      }
      throw new CoreError('DATA_NOT_WRITABLE', `程序数据目录不可写：${this.data}`);
    }
    try {
      for (const dir of ['credentials', 'sessions', 'skills', 'mcp', 'cache', 'logs', 'memory', 'pi', 'cache/tmp']) {
        await mkdir(this.path(dir), { recursive: true });
      }
    } catch (error) { await this.close(); throw error; }
  }
  async read<T>(file: string, fallback: T): Promise<T> {
    try {
      const value = JSON.parse(await readFile(this.path(file), 'utf8'));
      if (value.version !== 1) throw new CoreError('DATA_VERSION', `不支持的数据格式：${file}`);
      return value.data as T;
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code === 'ENOENT') return fallback;
      throw error;
    }
  }
  async write(file: string, data: unknown): Promise<void> {
    await this.serial(async () => {
      const target = this.path(file);
      await mkdir(dirname(target), { recursive: true });
      const temp = `${target}.${randomUUID()}.tmp`;
      try {
        await writeFile(temp, JSON.stringify({ version: 1, data }, null, 2), { mode: 0o600 });
        await rename(temp, target);
      } finally { await rm(temp, { force: true }); }
    });
  }
  private serial<T>(fn: () => Promise<T>): Promise<T> {
    const next = this.queue.then(fn, fn); this.queue = next.catch(() => {}); return next;
  }
  async close(): Promise<void> {
    await this.queue;
    if (this.lock) {
      await this.lock.close(); this.lock = undefined;
      await rm(this.path('.core.lock'), { force: true });
    }
  }
}

/** Portable encryption, NOT protection against someone who can read the entire data directory. */
export class Vault {
  private key!: Buffer;
  private values: Record<string, string> = {};
  constructor(private storage: Storage) {}
  async init(): Promise<void> {
    const keyPath = this.storage.path('credentials', 'portable.key');
    try { this.key = await readFile(keyPath); }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code !== 'ENOENT') throw error;
      // Never replace a missing key if an existing vault needs it.
      const prior = await this.storage.read<string | null>('credentials/vault.json', null);
      if (prior) throw new CoreError('CREDENTIAL_KEY_MISSING', '凭据密钥文件缺失，请恢复完整 credentials 目录');
      this.key = randomBytes(32); await writeFile(keyPath, this.key, { flag: 'wx', mode: 0o600 });
    }
    const sealed = await this.storage.read<string | null>('credentials/vault.json', null);
    if (sealed) {
      const bytes = Buffer.from(sealed, 'base64');
      const cipher = createDecipheriv('aes-256-gcm', this.key, bytes.subarray(0, 12));
      cipher.setAuthTag(bytes.subarray(12, 28));
      this.values = JSON.parse(Buffer.concat([cipher.update(bytes.subarray(28)), cipher.final()]).toString());
    }
  }
  get(id: string): string | undefined { return this.values[id]; }
  async set(id: string, value?: string): Promise<void> {
    const next = { ...this.values };
    if (value === undefined) delete next[id]; else next[id] = value;
    const iv = randomBytes(12), cipher = createCipheriv('aes-256-gcm', this.key, iv);
    const body = Buffer.concat([cipher.update(JSON.stringify(next)), cipher.final()]);
    await this.storage.write('credentials/vault.json', Buffer.concat([iv, cipher.getAuthTag(), body]).toString('base64'));
    this.values = next;
  }
  redact(text: string): string {
    const secrets = Object.values(this.values).flatMap(value => {
      try { const parsed = JSON.parse(value); return [value, ...Object.values(parsed).filter((x): x is string => typeof x === 'string')]; }
      catch { return [value]; }
    });
    for (const secret of secrets) if (secret) text = text.split(secret).join('[REDACTED]');
    return text;
  }
}
