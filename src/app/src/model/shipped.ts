// The model the app ships (spec 025, criterion 10). This is the only file
// that names its folder; another model is another folder name here, three
// times, a fourth time with a belief network. The build checks that the files belong together (shipped-check.ts).
import signals from '../../../../models/tarok-c6/signals.json'
import strength from '../../../../models/tarok-c6/strength.json'
import { readSignals, type ModelSignals } from './signals'

/** The measured strength, one entry per temperature step (spec 032). */
export const SHIPPED_STRENGTH = strength

export const SHIPPED_NAME: string = strength.model

/** The weights. Vite copies the file into the build under a name with its hash. */
export const SHIPPED_WEIGHTS: URL = new URL('../../../../models/tarok-c6/model.safetensors', import.meta.url)

/**
 * The belief network beside it, `belief.safetensors` of the same folder, or
 * null where the release has none (spec 054). tools/change_agent.py writes the line.
 */
export const SHIPPED_BELIEF: URL | null = null

/** The measured signals. The worker reads them; the page gets them with the model's name. */
export const SHIPPED_SIGNALS: ModelSignals = /* @__PURE__ */ readSignals(signals)
