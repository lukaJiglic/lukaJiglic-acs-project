// The engine worker (criterion 26). It owns the WASM module; the page
// thread talks to it only by the messages of protocol.ts.
import init, * as mod from './pkg/tarok_wasm.js'
import { fetchWeights } from './fetch-weights'
import { EngineHost, HostError } from './host'
import { loadAgent } from './load-agent'
import { MODEL_BELIEF, MODEL_NAME, MODEL_SIGNALS, MODEL_URL } from './model'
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
  const files = { name: MODEL_NAME, signals: MODEL_SIGNALS, model: MODEL_URL, belief: MODEL_BELIEF }
  loading ??= loadAgent(host, files, fetchWeights).catch((err: unknown) => {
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
