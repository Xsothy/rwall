// Anonymous usage events: which pages are read, which themes are looked at or tried live, what is downloaded.
// Sent to /api/e on the site's own host and stored by server/stats (see its README).
//
// What is sent: the event type, the page path, the theme or file it is about, the time-of-day
// slot, where the visit came from (another site's host, a ?ref= tag, or the social app it was
// opened in), and a random id that lives in this tab only (sessionStorage), so one visit counts once. No cookies, no IP address, nothing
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

const SOURCE_KEY = 'rwall-source'
const SOURCE = /^[a-z0-9.-]{1,60}$/

/** Where this visit came from, as a host-like name ("facebook.com", "t.me"), or null when unknown.
 *  Social apps (Telegram, Facebook, LinkedIn) usually open links with no document.referrer, so the
 *  source is also read from a ?ref= / ?utm_source= tag on the shared link, from the click ids those
 *  sites add (fbclid, li_fat_id), and from their in-app browser's user agent. Worked out on the
 *  visit's first page and kept for the tab (sessionStorage), because later in-site navigation
 *  drops the query string. */
export function visitSource(
  referrer: string,
  url: URL,
  userAgent: string,
): string | null {
  const q = url.searchParams
  const tag = (q.get('ref') ?? q.get('utm_source') ?? '').trim().toLowerCase()
  if (SOURCE.test(tag)) return tag
  try {
    if (referrer) {
      const host = new URL(referrer).hostname.toLowerCase()
      if (host && host !== url.hostname) return host
    }
  } catch {
    // an unparsable referrer counts as none
  }
  if (q.has('fbclid') || /FBAN|FBAV|FB_IAB|FBIOS|Messenger/i.test(userAgent)) return 'facebook.com'
  if (q.has('li_fat_id') || /LinkedInApp/i.test(userAgent)) return 'linkedin.com'
  if (/Telegram/i.test(userAgent)) return 't.me'
  return null
}

function externalReferrer(): string | null {
  try {
    const kept = sessionStorage.getItem(SOURCE_KEY)
    if (kept !== null) return kept || null
    const source = visitSource(document.referrer, new URL(location.href), navigator.userAgent)
    sessionStorage.setItem(SOURCE_KEY, source ?? '')
    return source
  } catch {
    return visitSource(document.referrer, new URL(location.href), navigator.userAgent)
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
