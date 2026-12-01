// Starts the engine worker (criterion 26). Only this file creates it.
import { EngineClient } from './client'

export function startEngine(): EngineClient {
  const worker = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' })
  return new EngineClient(worker)
}
