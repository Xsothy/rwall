// Anonymous usage events: which pages are read, which themes are looked at or tried live, what is downloaded.
// Sent to /api/e on the site's own host and stored by server/stats (see its README).
//
// What is sent: the event type, the page path, the theme or file it is about, the time-of-day
// slot, the referring site's host (only when it is another site), and a random id that lives in
// this tab only (sessionStorage), so one visit counts once. No cookies, no IP address, nothing
// about the person. Nothing is sent when the browser asks not to be tracked (Do Not Track or
// Global Privacy Control), in dev, or on localhost.

export type TrackEvent =
  | { type: 'page_view' }
  | { type: 'theme_view'; target: string }
  | { type: 'theme_slot'; target: string; detail: string }
  | { type: 'download'; target: string }
  /** a theme's live preview (/themes/<id>/try) started drawing */
  | { type: 'theme_try'; target: string }

const ENDPOINT = '/api/e'

function enabled(): boolean {
  if (!import.meta.env.PROD || typeof window === 'undefined') return false
  const h = location.hostname
  if (h === 'localhost' || h === '127.0.0.1' || h === '[::1]') return false
  const nav = navigator as Navigator & { globalPrivacyControl?: boolean }
  if (nav.doNotTrack === '1' || nav.globalPrivacyControl === true) return false
  return true
}

function visitId(): string | null {
  try {
    let id = sessionStorage.getItem('rwall-visit')
    if (!id) {
      id = Array.from(crypto.getRandomValues(new Uint8Array(9)), (b) => b.toString(16).padStart(2, '0')).join('')
      sessionStorage.setItem('rwall-visit', id)
    }
    return id
  } catch {
    return null
  }
}

function externalReferrer(): string | null {
  try {
    if (!document.referrer) return null
    const host = new URL(document.referrer).hostname
    return host && host !== location.hostname ? host : null
  } catch {
    return null
  }
}

export function track(e: TrackEvent): void {
  try {
    if (!enabled()) return
    const body = JSON.stringify({
      ...e,
      path: location.pathname.replace(/(.)\/+$/, '$1'),
      ref: e.type === 'page_view' ? externalReferrer() : null,
      visit: visitId(),
      w: window.innerWidth,
    })
    // sendBeacon survives the page being left (a download click, closing the tab)
    if (navigator.sendBeacon?.(ENDPOINT, body)) return
    void fetch(ENDPOINT, { method: 'POST', body, keepalive: true, headers: { 'content-type': 'text/plain' } }).catch(() => {})
  } catch {
    // never let counting break the page
  }
}
