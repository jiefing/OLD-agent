import { randomUUID } from 'node:crypto';
import { CoreError, type ApprovalRequest } from './types.js';

export class Approvals {
  private pending = new Map<string, { request: ApprovalRequest; finish: (allowed: boolean) => void }>();
  constructor(private emit: (type: 'approval.requested' | 'approval.resolved', data: unknown) => void) {}
  list(): ApprovalRequest[] { return [...this.pending.values()].map(x => x.request); }
  async request(tool: string, args: unknown, signal?: AbortSignal): Promise<void> {
    signal?.throwIfAborted();
    const request = { id: randomUUID(), tool, arguments: args };
    const allowed = await new Promise<boolean>((resolve) => {
      const abort = () => finish(false);
      const finish = (ok: boolean) => {
        if (!this.pending.delete(request.id)) return;
        signal?.removeEventListener('abort', abort);
        this.emit('approval.resolved', { id: request.id, allowed: ok }); resolve(ok);
      };
      this.pending.set(request.id, { request, finish });
      signal?.addEventListener('abort', abort, { once: true });
      this.emit('approval.requested', request);
    });
    if (!allowed) throw new CoreError('OPERATION_DENIED', '操作已拒绝或取消');
  }
  resolve(id: string, allowed: boolean): void {
    const item = this.pending.get(id);
    if (!item) throw new CoreError('NOT_FOUND', '确认请求已结束');
    item.finish(allowed);
  }
  cancelAll(): void { for (const item of [...this.pending.values()]) item.finish(false); }
}
