// The page side of the engine worker: one promise per request, matched by id.
import type { ErrorCode, Reply, Request, RequestBody } from './protocol'

/** What the client needs from a Worker; a fake in the tests. */
export interface WorkerLike {
  postMessage(msg: Request): void
  onmessage: ((e: MessageEvent<Reply>) => void) | null
  onerror?: ((e: ErrorEvent) => void) | null
  onmessageerror?: ((e: MessageEvent) => void) | null
}

/** A refused request, with the worker's code. */
export class EngineError extends Error {
  constructor(message: string, public code: ErrorCode = 'other') {
    super(message)
  }
}

export class EngineClient {
  private next = 1
  private pending = new Map<number, { resolve: (v: unknown) => void; reject: (e: Error) => void }>()
  /** Set once the worker failed; every later request is refused at once. */
  private failure: Error | null = null

  constructor(private worker: WorkerLike) {
    worker.onmessage = (e) => this.receive(e.data)
    worker.onerror = (e) => this.fail(new Error(`engine worker failed: ${e.message || 'load error'}`))
    worker.onmessageerror = () => this.fail(new Error('engine worker sent a message that could not be read'))
  }

  request<T = unknown>(body: RequestBody): Promise<T> {
    if (this.failure) return Promise.reject(this.failure)
    const id = this.next++
    return new Promise<T>((resolve, reject) => {
      this.pending.set(id, { resolve: resolve as (v: unknown) => void, reject })
      this.worker.postMessage({ ...body, id })
    })
  }

  private receive(reply: Reply): void {
    const p = this.pending.get(reply.id)
    if (!p) return
    this.pending.delete(reply.id)
    if (reply.ok) p.resolve(reply.value)
    else p.reject(new EngineError(reply.error, reply.code))
  }

  /** The worker is gone: every waiting request is refused. */
  private fail(err: Error): void {
    this.failure = err
    for (const p of this.pending.values()) p.reject(err)
    this.pending.clear()
  }
}
