import { cp, lstat, readdir, readFile, realpath, rm } from 'node:fs/promises';
import { join } from 'node:path';
import { randomUUID } from 'node:crypto';
import { Storage, Vault } from './storage.js';
import { check, nonempty, validId, httpUrl, CoreError, PROVIDER_API_TYPES, type ProviderConfig, type SkillConfig } from './types.js';

export class Providers {
  private items: ProviderConfig[] = [];
  constructor(private storage: Storage, private vault: Vault) {}
  async init(): Promise<void> { this.items = await this.storage.read('providers.json', []); }
  list() { return this.items.map(p => ({ ...structuredClone(p), hasApiKey: !!this.vault.get(`provider:${p.id}`) })); }
  get(id: string): ProviderConfig {
    const item = this.items.find(p => p.id === id);
    if (!item) throw new CoreError('PROVIDER_MISSING', '请先配置或重新选择提供商');
    return structuredClone(item);
  }
  key(id: string): string | undefined { return this.vault.get(`provider:${id}`); }
  async save(input: ProviderConfig & { apiKey?: string }): Promise<void> {
    validId(input.id); nonempty(input.name, '名称'); httpUrl(input.baseUrl);
    check(PROVIDER_API_TYPES.includes(input.type), '不支持的提供商接口类型');
    check(Array.isArray(input.models) && input.models.length > 0, '至少配置一个模型');
    const ids = new Set<string>();
    for (const m of input.models) {
      nonempty(m.id, '模型名称'); check(!ids.has(m.id), '模型名称重复'); ids.add(m.id);
      check(Number.isInteger(m.contextWindow) && m.contextWindow >= 1024, '请填写有效上下文窗口');
      check(Number.isInteger(m.maxTokens) && m.maxTokens > 0 && m.maxTokens < m.contextWindow, '输出上限需大于零且小于上下文窗口');
    }
    check(input.apiKey === undefined || typeof input.apiKey === 'string', '密钥必须是文本');
    check(input.useProxy === undefined || typeof input.useProxy === 'boolean', 'useProxy 必须为布尔值');
    const { apiKey } = input;
    const config: ProviderConfig = { id: input.id, name: input.name, type: input.type, baseUrl: input.baseUrl,
      useProxy: Boolean(input.useProxy),
      models: input.models.map(m => ({ id: m.id, name: m.name, contextWindow: m.contextWindow, maxTokens: m.maxTokens, reasoning: m.reasoning ?? false })) };
    if (apiKey !== undefined) await this.vault.set(`provider:${input.id}`, apiKey || undefined);
    const next = [...this.items.filter(p => p.id !== config.id), config];
    await this.storage.write('providers.json', next); this.items = next;
  }
  async remove(id: string): Promise<void> {
    validId(id);
    const next = this.items.filter(p => p.id !== id);
    await this.storage.write('providers.json', next); this.items = next;
    await this.vault.set(`provider:${id}`);
  }
}

export class Skills {
  private items: SkillConfig[] = [];
  constructor(private storage: Storage) {}
  async init(): Promise<void> { this.items = await this.storage.read('skills/index.json', []); }
  list() { return this.items.map(s => ({ ...s, path: this.storage.path('skills', s.id) })); }
  enabledPaths() { return this.items.filter(s => s.enabled).map(s => this.storage.path('skills', s.id)); }
  private get(id: string) {
    validId(id); const item = this.items.find(s => s.id === id);
    if (!item) throw new CoreError('NOT_FOUND', '技能不存在'); return item;
  }
  async import(source: string): Promise<SkillConfig> {
    const root = await realpath(source);
    check((await lstat(root)).isDirectory(), '请选择技能文件夹');
    // Imported symlinks would make a portable skill depend on files outside the application.
    let total = 0, count = 0;
    const visit = async (dir: string) => {
      for (const entry of await readdir(dir, { withFileTypes: true })) {
        const path = join(dir, entry.name), stat = await lstat(path);
        check(!stat.isSymbolicLink(), '技能文件夹不能包含符号链接或目录联接');
        total += stat.size; count++;
        check(total <= 50 * 1024 * 1024 && count <= 5000, '技能目录过大，请移除依赖和缓存后导入');
        if (stat.isDirectory()) await visit(path);
      }
    };
    await visit(root);
    const { loadSkills } = await import('@earendil-works/pi-coding-agent');
    const loaded = loadSkills({ cwd: root, agentDir: this.storage.path('pi'), skillPaths: [join(root, 'SKILL.md')], includeDefaults: false });
    check(loaded.skills.length === 1, '技能需要有效的 SKILL.md，包含名称与简介');
    const skill = loaded.skills[0];
    check(!this.items.some(s => s.name === skill.name), '同名技能已存在，请先移除或修改名称');
    const item = { id: randomUUID(), name: skill.name, description: skill.description, enabled: false };
    const dest = this.storage.path('skills', item.id);
    await cp(root, dest, { recursive: true, errorOnExist: true, force: false });
    try {
      await this.storage.write('skills/index.json', [...this.items, item]); this.items.push(item);
    } catch (error) { await rm(dest, { recursive: true, force: true }); throw error; }
    return item;
  }
  async enable(id: string, enabled: boolean): Promise<void> {
    this.get(id); check(typeof enabled === 'boolean', 'enabled 必须为布尔值');
    const next = this.items.map(s => s.id === id ? { ...s, enabled } : s);
    await this.storage.write('skills/index.json', next); this.items = next;
  }
  async read(id: string): Promise<string> { this.get(id); return readFile(this.storage.path('skills', id, 'SKILL.md'), 'utf8'); }
  async remove(id: string): Promise<void> {
    this.get(id);
    const next = this.items.filter(s => s.id !== id);
    await this.storage.write('skills/index.json', next); this.items = next;
    // Keep the imported copy, as promised; only remove its registration.
  }
}
