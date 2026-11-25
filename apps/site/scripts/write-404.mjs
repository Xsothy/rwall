// Writes dist/client/404.html, the page static hosts serve for unknown paths. It renders a
// path that matches no route through the built server, so the HTML comes from the same root
// not-found component the browser router uses (no hydration mismatch).
import { writeFile } from 'node:fs/promises'
import { pathToFileURL } from 'node:url'
import { resolve } from 'node:path'

const server = (await import(pathToFileURL(resolve('dist/server/server.js')).href)).default
const res = await server.fetch(new Request('http://localhost/__not-found'))
const html = await res.text()
if (!html.includes('<html')) throw new Error(`404 render failed (${res.status})`)
await writeFile('dist/client/404.html', html)
console.log(`404.html written (${res.status}, ${html.length} bytes)`)
