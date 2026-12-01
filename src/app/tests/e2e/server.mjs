// Static test server for the browser tests. Serves a build at the Pages base
// path, like GitHub Pages. GET /__switch/next serves the second build
// (dist-next), /__switch/first the first one (criterion 59).
import { createServer } from 'node:http'
import { readFile, stat } from 'node:fs/promises'
import { extname, join, normalize } from 'node:path'
import { fileURLToPath } from 'node:url'

const APP = fileURLToPath(new URL('../..', import.meta.url))
const BASE = '/lukaJiglic-acs-project/'
const PORT = Number(process.env.PORT ?? 4180)
const ROOTS = { first: join(APP, 'dist'), next: join(APP, 'dist-next') }
let current = 'first'

const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json',
  '.webmanifest': 'application/manifest+json',
  '.wasm': 'application/wasm',
  '.woff2': 'font/woff2',
  '.png': 'image/png',
  '.svg': 'image/svg+xml',
  '.txt': 'text/plain; charset=utf-8',
}

createServer(async (req, res) => {
  const url = new URL(req.url ?? '/', 'http://localhost')
  if (url.pathname.startsWith('/__switch/')) {
    current = url.pathname.endsWith('/next') ? 'next' : 'first'
    res.writeHead(200).end(current)
    return
  }
  if (!url.pathname.startsWith(BASE)) {
    res.writeHead(404).end('not found')
    return
  }
  let rel = normalize(decodeURIComponent(url.pathname.slice(BASE.length)))
  if (rel === '.' || rel === '' || rel.endsWith('/')) rel = join(rel, 'index.html')
  if (rel.startsWith('..')) {
    res.writeHead(403).end()
    return
  }
  const file = join(ROOTS[current], rel)
  try {
    if (!(await stat(file)).isFile()) throw new Error('not a file')
    const body = await readFile(file)
    // Pages sends max-age=600; the service worker file must be fresh for the update test.
    const cache = rel === 'sw.js' ? 'no-cache' : 'max-age=600'
    res.writeHead(200, { 'content-type': TYPES[extname(file)] ?? 'application/octet-stream', 'cache-control': cache })
    res.end(body)
  } catch {
    res.writeHead(404).end('not found')
  }
}).listen(PORT, '127.0.0.1', () => console.log(`test server on ${PORT}, serving ${current}`))
