// Builds the app twice for the browser tests: dist (the app) and dist-next
// (the same app tagged "next", for the update test of criterion 59).
import { execSync } from 'node:child_process'

const run = (env) => execSync('npx vite build', { stdio: 'inherit', env: { ...process.env, ...env } })
run({})
run({ APP_BUILD_TAG: 'next', APP_OUT_DIR: 'dist-next' })
