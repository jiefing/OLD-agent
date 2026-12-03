import { createInterface } from 'node:readline';
import { AgentCore } from './core.js';
import { CoreError } from './types.js';

// One JSON object per line. stdout is exclusively protocol output.
const index = process.argv.indexOf('--app-root');
const core = await AgentCore.create({ appRoot: index >= 0 ? process.argv[index + 1] : undefined });
const send = (value: unknown) => process.stdout.write(JSON.stringify(core.sanitize(value)) + '\n');
core.onEvent(event => send({ event }));
const input = createInterface({ input: process.stdin, crlfDelay: Infinity });
input.on('line', line => {
  let request: { id: string | number; method: string; params?: Record<string, unknown> };
  try {
    if (line.length > 1024 * 1024) throw new Error('请求超过 1 MiB');
    request = JSON.parse(line);
    if (!request || !['string', 'number'].includes(typeof request.id) || typeof request.method !== 'string') throw new Error('需要 id 和 method');
    if (request.params && (typeof request.params !== 'object' || Array.isArray(request.params))) throw new Error('params 必须为对象');
  } catch (error) { send({ id: null, error: { code: 'INVALID_REQUEST', message: String(error) } }); return; }
  void core.request(request.method, request.params).then(
    result => send({ id: request.id, result }),
    error => send({ id: request.id, error: { code: error instanceof CoreError ? error.code : 'INTERNAL_ERROR', message: String(error) } }),
  );
});
let closing = false;
async function shutdown() {
  if (closing) return; closing = true; input.close();
  await core.close();
}
input.on('close', () => { void shutdown(); });
process.on('SIGINT', () => { void shutdown(); });
process.on('SIGTERM', () => { void shutdown(); });
