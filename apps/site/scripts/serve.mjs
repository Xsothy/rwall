// Serves the static build (dist/client) the way a plain static host would:
// /path -> /path/index.html, unknown paths -> 404.html with status 404. No dependencies.
// Usage: npm run preview [-- --port 4173]
import { createServer } from 'node:http'
import { readFile, stat } from 'node:fs/promises'
import { extname, join, normalize, resolve, sep } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = resolve(fileURLToPath(new URL('../dist/client', import.meta.url)))
const portArg = process.argv.indexOf('--port')
const port = Number(portArg > -1 ? process.argv[portArg + 1] : process.env.PORT) || 4173

const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.ico': 'image/x-icon',
  '.webp': 'image/webp',
  '.wasm': 'application/wasm',
  '.jpg': 'image/jpeg',
  '.mp4': 'video/mp4',
  '.woff2': 'font/woff2',
  '.txt': 'text/plain; charset=utf-8',
  '.xml': 'application/xml',
}

async function file(p) {
  try {
    const s = await stat(p)
    if (s.isFile()) return p
    if (s.isDirectory()) return file(join(p, 'index.html'))
  } catch {}
  return null
}

createServer(async (req, res) => {
  const url = new URL(req.url ?? '/', 'http://localhost')
  const target = normalize(join(root, decodeURIComponent(url.pathname)))
  if (target !== root && !target.startsWith(root + sep)) {
    res.writeHead(400).end()
    return
  }
  let found = await file(target)
  if (!found && !extname(target)) found = await file(target + '.html')
  let status = 200
  if (!found) {
    found = join(root, '404.html')
    status = 404
  }
  try {
    const body = await readFile(found)
    res.writeHead(status, { 'content-type': TYPES[extname(found)] ?? 'application/octet-stream' })
    res.end(body)
  } catch {
    res.writeHead(404, { 'content-type': 'text/plain' }).end('Not found (run npm run build first)')
  }
}).listen(port, () => console.log(`Serving ${root} at http://localhost:${port}`))
