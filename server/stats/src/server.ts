// RWall site usage collector. Accepts POST /api/e (behind nginx) and inserts one row per event.
// Only fixed, validated fields are stored; the IP address and user agent are never written.
//
//   PORT       default 8177
//   HOST       default 127.0.0.1 (set 0.0.0.0 in a container)
//   PGHOST     default /var/run/postgresql (peer auth as the OS user)
//   PGDATABASE default rwall_stats

import http from 'node:http'
import { db, pool } from './db.ts'
import { EVENT_TYPES, events, type NewEvent } from './schema.ts'

const PORT = Number(process.env.PORT ?? 8177)
const LISTEN = process.env.HOST || '127.0.0.1'

const TYPES = new Set<string>(EVENT_TYPES)
const SLOTS = new Set(['dawn', 'day', 'dusk', 'night', 'mask'])
const ID = /^[a-z0-9][a-z0-9._-]{0,119}$/i
const HOST = /^[a-z0-9.-]{1,253}$/i
const PATH = /^\/[\w\-./~%]{0,199}$/
const VISIT = /^[0-9a-f]{8,32}$/
const BOT = /bot|crawl|spider|slurp|headless|lighthouse|curl|wget|python|httpclient|go-http|axios/i

function downloadKind(file: string): string | null {
  if (file.startsWith('rwall-setup-')) return 'installer'
  if (file.startsWith('rwall-theme-')) return 'theme'
  if (file.startsWith('rwall-widget-')) return 'widget'
  return null
}

function deviceOf(width: number, ua: string): NonNullable<NewEvent['device']> {
  if (/iPad|Tablet/i.test(ua)) return 'tablet'
  if (/Mobi|Android|iPhone/i.test(ua)) return width >= 700 ? 'tablet' : 'phone'
  return 'desktop'
}

/** The row to insert, or null when the event is not valid. */
export function toRow(b: unknown, headers: http.IncomingHttpHeaders): NewEvent | null {
  if (!b || typeof b !== 'object') return null
  const e = b as Record<string, unknown>
  if (typeof e.type !== 'string' || !TYPES.has(e.type)) return null
  if (typeof e.path !== 'string' || !PATH.test(e.path)) return null
  const row: NewEvent = { type: e.type as NewEvent['type'], path: e.path }

  if (e.type !== 'page_view') {
    if (typeof e.target !== 'string' || !ID.test(e.target)) return null
    row.target = e.target
  }
  if (e.type === 'theme_slot') {
    if (typeof e.detail !== 'string' || !SLOTS.has(e.detail)) return null
    row.detail = e.detail
  }
  if (e.type === 'download') {
    row.detail = downloadKind(row.target!)
    if (!row.detail) return null
  }
  if (e.type === 'page_view' && typeof e.ref === 'string' && HOST.test(e.ref)) row.referrer = e.ref.toLowerCase()

  const cc = String(headers['cf-ipcountry'] ?? '').toUpperCase()
  row.country = /^[A-Z]{2}$/.test(cc) && cc !== 'XX' && cc !== 'T1' ? cc : null
  row.device = deviceOf(Number(e.w) || 0, String(headers['user-agent'] ?? ''))
  row.visit = typeof e.visit === 'string' && VISIT.test(e.visit) ? e.visit : null
  return row
}

const server = http.createServer((req, res) => {
  const done = (code: number) => {
    if (res.headersSent) return
    res.writeHead(code, { 'cache-control': 'no-store' })
    res.end()
  }
  if (req.method !== 'POST' || req.url !== '/api/e') return done(404)
  if (BOT.test(String(req.headers['user-agent'] ?? ''))) {
    req.resume()
    return done(204)
  }

  let size = 0
  const chunks: Buffer[] = []
  req.on('data', (c: Buffer) => {
    size += c.length
    if (size > 2048) {
      done(413)
      req.destroy()
    } else chunks.push(c)
  })
  req.on('end', async () => {
    let row: NewEvent | null = null
    try {
      row = toRow(JSON.parse(Buffer.concat(chunks).toString('utf8')), req.headers)
    } catch {}
    if (!row) return done(400)
    try {
      await db.insert(events).values(row)
      done(204)
    } catch (err) {
      console.error('insert failed:', (err as Error).message)
      done(503)
    }
  })
})

server.requestTimeout = 5000
server.listen(PORT, LISTEN, () => console.log(`rwall-stats on ${LISTEN}:${PORT}`))
for (const sig of ['SIGTERM', 'SIGINT'] as const)
  process.on(sig, () => server.close(() => void pool.end().then(() => process.exit(0))))
