// The agent's weights (spec 022, criterion 17; spec 054): the playing network,
// and the belief network where the release has one. Without the second file the
// search draws by the playing network's own guess, as it does without a belief
// network, so its loss does not take the agent away.
import type { ModelSignals } from '../model/signals'
import type { EngineHost } from './host'
import { sha256 } from './model'
import type { ModelInfo } from './protocol'

export interface AgentFiles {
  name: string
  signals: ModelSignals
  model: URL
  belief: URL | null
}

type Bytes = Uint8Array<ArrayBuffer>

/** How long the second file may still take when the first is there. */
export const PATIENCE_MS = 20_000

const without = (why: unknown) => console.warn('the agent plays without its belief network:', why)

export async function loadAgent(host: EngineHost, files: AgentFiles, get: (url: URL) => Promise<Bytes>): Promise<ModelInfo> {
  // Both at once; the second one's failure is told only if the first is there.
  const coming = files.belief && get(files.belief).catch((err: unknown) => (err instanceof Error ? err : new Error(String(err))))
  const bytes = await get(files.model)
  const sha = await sha256(bytes)
  if (coming) {
    const late = new Promise<Error>((r) => setTimeout(() => r(new Error(`not there after ${PATIENCE_MS} ms`)), PATIENCE_MS))
    const belief = await Promise.race([coming, late])
    if (belief instanceof Error) {
      const info = host.setModel(bytes, files.name, sha, files.signals)
      without(belief)
      return info
    }
    let why: unknown
    try {
      // Another agent than the playing network alone: its identity holds both files.
      return host.setModel(bytes, files.name, `${sha}+${await sha256(belief)}`, files.signals, belief)
    } catch (err) {
      why = err
    }
    // The first file can be the broken one: then this throws, and the second is not blamed.
    const info = host.setModel(bytes, files.name, sha, files.signals)
    without(why)
    return info
  }
  return host.setModel(bytes, files.name, sha, files.signals)
}
