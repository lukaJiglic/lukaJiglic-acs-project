// The engine worker (criterion 26). It owns the WASM module; the page
// thread talks to it only by the messages of protocol.ts.
import init, * as mod from './pkg/tarok_wasm.js'
import { EngineHost, HostError } from './host'
import { MODEL_NAME, MODEL_SIGNALS, MODEL_URL, sha256 } from './model'
import type { ModelInfo, Reply, Request } from './protocol'

interface WorkerScope {
  postMessage(msg: Reply): void
  onmessage: ((e: MessageEvent<Request>) => void) | null
}
const scope = self as unknown as WorkerScope

// The module loads once; requests wait for it.
const ready = init()
const host = new EngineHost(mod)

// The weights load once, when the page asks (spec 022, criterion 17). From
// the service worker's cache when it holds them (D64).
let loading: Promise<ModelInfo> | null = null
function loadModel(): Promise<ModelInfo> {
  loading ??= (async () => {
    const res = await fetch(MODEL_URL)
    if (!res.ok) throw new HostError(`the model did not load: HTTP ${res.status}`, 'noModel')
    const bytes = new Uint8Array(await res.arrayBuffer())
    return host.setModel(bytes, MODEL_NAME, await sha256(bytes), MODEL_SIGNALS)
  })().catch((err: unknown) => {
    loading = null
    throw err instanceof HostError ? err : new HostError(err instanceof Error ? err.message : String(err), 'noModel')
  })
  return loading
}

scope.onmessage = async (e) => {
  const req = e.data
  try {
    await ready
    const value = req.kind === 'loadModel' ? await loadModel() : host.handle(req)
    scope.postMessage({ id: req.id, ok: true, value })
  } catch (err) {
    const code = err instanceof HostError ? err.code : 'other'
    scope.postMessage({ id: req.id, ok: false, error: err instanceof Error ? err.message : String(err), code })
  }
}
