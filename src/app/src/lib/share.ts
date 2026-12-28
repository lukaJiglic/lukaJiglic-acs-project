// Passing on an address (spec 050, criterion 4): the phone's share sheet
// where there is one, else the clipboard. Nothing goes to a server.

export type Shared = 'shared' | 'copied' | 'cancelled' | 'failed'

export async function shareAddress(url: string, title: string): Promise<Shared> {
  const nav: Partial<Navigator> = navigator
  if (nav.share) {
    try {
      await nav.share({ title, url })
      return 'shared'
    } catch (err) {
      // The user closed the sheet.
      if ((err as DOMException).name === 'AbortError') return 'cancelled'
    }
  }
  try {
    if (!nav.clipboard) return 'failed'
    await nav.clipboard.writeText(url)
    return 'copied'
  } catch {
    return 'failed'
  }
}
