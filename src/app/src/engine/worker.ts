// The engine worker (criterion 26). It owns the WASM module; the page
// thread talks to it only by the messages of protocol.ts.
import init, { engineVersion } from './pkg/tarok_wasm.js'
import type { Hello, Reply, Request } from './protocol'

interface WorkerScope {
  postMessage(msg: Reply): void
  onmessage: ((e: MessageEvent<Request>) => void) | null
}
const scope = self as unknown as WorkerScope

// The module loads once; requests wait for it.
const ready = init()

function handle(req: Request): unknown {
  switch (req.kind) {
    case 'hello':
      return { engineVersion: engineVersion() } satisfies Hello
    default:
      throw new Error(`unknown request ${(req as { kind: string }).kind}`)
  }
}

scope.onmessage = async (e) => {
  const req = e.data
  try {
    await ready
    scope.postMessage({ id: req.id, ok: true, value: handle(req) })
  } catch (err) {
    scope.postMessage({ id: req.id, ok: false, error: err instanceof Error ? err.message : String(err) })
  }
}
