// The download of the weights (spec 022, criterion 17). A request that
// breaks is made once more, past the HTTP cache: Chromium's cache can refuse
// one of two downloads of the same file (ERR_CACHE_WRITE_FAILURE). main.ts
// keeps the service worker's download apart, but a second tab can still run
// into it. An HTTP error is an answer and is not tried again.
type Fetch = (url: string | URL, init?: RequestInit) => Promise<Response>

export async function fetchWeights(url: string | URL, get: Fetch = fetch): Promise<Uint8Array<ArrayBuffer>> {
  const read = async (res: Response) => ({ status: res.status, bytes: res.ok ? await res.arrayBuffer() : null })
  const { status, bytes } = await get(url)
    .then(read)
    .catch(() => get(url, { cache: 'no-store' }).then(read))
  if (!bytes) throw new Error(`the model did not load: HTTP ${status}`)
  return new Uint8Array(bytes)
}
