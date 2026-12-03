export interface ModelConfig {
  id: string;
  name?: string;
  contextWindow: number;
  maxTokens: number;
  reasoning?: boolean;
}
export type ProviderApiType =
  | 'openai-compatible'
  | 'openai-responses'
  | 'anthropic-messages'
  | 'google-generative-ai'
  | 'mistral-conversations';

export const PROVIDER_API_TYPES: readonly ProviderApiType[] = [
  'openai-compatible',
  'openai-responses',
  'anthropic-messages',
  'google-generative-ai',
  'mistral-conversations',
];

export interface ProviderConfig {
  id: string;
  name: string;
  type: ProviderApiType;
  baseUrl: string;
  models: ModelConfig[];
  useProxy?: boolean;
}
export interface ProxyConfig {
  enabled: boolean;
  url: string;
}
export type ChatBackgroundPreset = 'white' | 'yellow' | 'green' | 'blue' | 'gray';
export interface UiConfig {
  chatBackground: ChatBackgroundPreset;
}
export interface SkillConfig { id: string; name: string; description: string; enabled: boolean }
export type McpConfig = {
  id: string;
  name: string;
  enabled: boolean;
  /** Empty means no tools exposed. Connections can still be tested. */
  allowedTools: string[];
} & ({ transport: 'stdio'; command: string; args: string[]; env?: Record<string, string> }
  | { transport: 'http'; url: string; headers?: Record<string, string> });
export interface SessionInfo {
  id: string;
  project: string;
  providerId: string;
  modelId: string;
  createdAt: string;
  updatedAt: string;
  /** Relative to data/sessions. */
  file?: string;
  hasMessages?: boolean;
}
export interface CoreEvent {
  sequence: number;
  type: 'text.delta' | 'message.completed' | 'tool.started' | 'tool.completed'
    | 'approval.requested' | 'approval.resolved' | 'run.state' | 'usage' | 'error' | 'context.compacted';
  sessionId: string;
  runId: string;
  data: unknown;
}
export interface ApprovalRequest {
  id: string;
  tool: string;
  arguments: unknown;
}
export interface ChatMessage {
  role: string;
  text: string;
  timestamp?: number;
  model?: string;
  provider?: string;
  toolCalls?: { id: string; name: string; arguments: unknown }[];
  toolCallId?: string;
  toolName?: string;
  isError?: boolean;
  stopReason?: string;
  usage?: unknown;
}
export class CoreError extends Error {
  constructor(public code: string, message: string) { super(message); this.name = 'CoreError'; }
}
export function check(value: unknown, message: string): asserts value {
  if (!value) throw new CoreError('INVALID_INPUT', message);
}
export function validId(value: unknown): asserts value is string {
  check(typeof value === 'string' && /^[a-zA-Z0-9_-]{1,80}$/.test(value), '无效的标识符');
}
export function nonempty(value: unknown, label: string): asserts value is string {
  check(typeof value === 'string' && value.trim().length > 0, `${label}不能为空`);
}
export function httpUrl(value: string): void {
  let url: URL;
  try { url = new URL(value); } catch { throw new CoreError('INVALID_INPUT', '无效的 URL'); }
  check(['http:', 'https:'].includes(url.protocol) && !url.username && !url.password, '仅支持不含嵌入凭据的 HTTP(S) 地址');
}
