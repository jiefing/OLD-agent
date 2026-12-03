import { cp, mkdir, readFile, rm, writeFile } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const root = resolve(__dirname, '..');
const outArgIdx = process.argv.indexOf('--out');
const isCleanOut = outArgIdx !== -1 && Boolean(process.argv[outArgIdx + 1]);
const releaseDir = isCleanOut
  ? resolve(root, process.argv[outArgIdx + 1])
  : join(root, 'release', 'OLD agent');
const runtimeDir = join(releaseDir, 'runtime');
const coreDir = join(releaseDir, 'resources', 'core');
const rustExe = join(root, 'rust-ui', 'target', 'release', 'old-agent.exe');

async function copyFiltered(src, dest) {
  await cp(src, dest, {
    recursive: true,
    filter: (p) => !p.endsWith('.map'),
  });
}

async function main() {
  if (isCleanOut) {
    console.log(`[package] Building clean release directory: ${releaseDir}`);
    await rm(releaseDir, { recursive: true, force: true });
    await mkdir(releaseDir, { recursive: true });
  } else {
    console.log('[package] Updating release directory (preserving existing data/ if present)...');
    await mkdir(releaseDir, { recursive: true });
    await rm(runtimeDir, { recursive: true, force: true });
    await rm(join(releaseDir, 'resources'), { recursive: true, force: true });
    await rm(join(releaseDir, 'OLD agent.exe'), { force: true });
  }
  await mkdir(runtimeDir, { recursive: true });
  await mkdir(coreDir, { recursive: true });

  console.log('[package] Copying pure native Rust OLD agent.exe...');
  await cp(rustExe, join(releaseDir, 'OLD agent.exe'));

  console.log(`[package] Bundling Node.js runtime (${process.execPath})...`);
  await cp(process.execPath, join(runtimeDir, 'node.exe'));

  console.log('[package] Copying core dist and production dependencies...');
  await copyFiltered(join(root, 'dist'), join(coreDir, 'dist'));

  const pkg = JSON.parse(await readFile(join(root, 'package.json'), 'utf8'));
  const prodPkg = {
    name: '98agent-core',
    version: pkg.version,
    private: true,
    type: 'module',
    dependencies: pkg.dependencies,
  };
  await writeFile(join(coreDir, 'package.json'), JSON.stringify(prodPkg, null, 2) + '\n', 'utf8');
  await cp(join(root, 'package-lock.json'), join(coreDir, 'package-lock.json'));

  const npmCmd = process.platform === 'win32' ? 'npm.cmd' : 'npm';
  execFileSync(npmCmd, ['ci', '--omit=dev', '--ignore-scripts', '--no-audit', '--no-fund', '--prefer-offline'], {
    cwd: coreDir,
    stdio: 'inherit',
    shell: process.platform === 'win32',
    env: {
      ...process.env,
      npm_config_cache: join(root, 'data', 'cache', 'npm'),
    },
  });

  await rm(join(coreDir, 'package-lock.json'), { force: true });

  const portableReadme = [
    'OLD agent 便携版 (Windows · 纯原生 Rust 界面)',
    '============================================',
    '',
    '1. 直接双击 OLD agent.exe 即可运行，纯原生界面，无 Chromium/Electron 浏览器内核，无需预先安装 Node.js 或全局 Pi。',
    '2. 所有配置、加密凭据、历史会话、技能、MCP 配置及缓存均保存在本目录的 data\\ 文件夹中。',
    '3. 升级版本时，保留 data\\ 文件夹，替换其余文件即可保留全部历史数据。',
    '4. 整体移动本目录到其他磁盘或电脑时，请保留完整的 data\\ 目录（包含 data\\credentials）。',
    '5. 请勿将本程序放在只读目录（如未授权的 Program Files）；若目录不可写，程序会弹窗报错而不会静默回退写入用户目录。',
    '',
  ].join('\r\n');
  await writeFile(join(releaseDir, '使用说明.txt'), portableReadme, 'utf8');

  console.log(`[package] Portable native Rust bundle ready at: ${releaseDir}`);
}

main().catch((err) => {
  console.error('[package] Failed:', err);
  process.exit(1);
});
