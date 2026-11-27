#!/usr/bin/env node
// Fills in the sha256 of every theme and widget pack (themes.ts / widgets.ts).
// It downloads each pack from its public URL with a plain GET (the same file RWall will
// download), checks the byte size equals sizeBytes, and writes `sha256: '...'` after the
// sizeBytes line. Run it after adding or changing a pack: npm run hash-packs
// Packs are versioned files that are never overwritten, so a stored sha256 stays valid:
// an entry that already has one is re-checked, and the script fails if it no longer matches.
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const site = join(dirname(fileURLToPath(import.meta.url)), '..')
const dir = join(site, 'src', 'content')
const load = (f) => import(pathToFileURL(join(dir, f)).href)
const { themes } = await load('themes.ts')
const { widgets } = await load('widgets.ts')
const { downloadUrl } = await load('downloads.ts')

let failed = false
const bad = (msg) => {
  console.error(`x ${msg}`)
  failed = true
}
for (const [tsFile, items] of [
  ['themes.ts', themes],
  ['widgets.ts', widgets],
]) {
  const path = join(dir, tsFile)
  let src = readFileSync(path, 'utf8')
  for (const it of items) {
    const url = downloadUrl(it.file)
    if (!url) {
      bad(`${it.id}: no download URL`)
      continue
    }
    const res = await fetch(url, { redirect: 'error', headers: { 'User-Agent': 'RWall' } })
    if (!res.ok) {
      bad(`${it.id}: ${url} answered ${res.status}`)
      continue
    }
    const buf = Buffer.from(await res.arrayBuffer())
    if (buf.length !== it.sizeBytes) {
      bad(`${it.id}: ${buf.length} bytes online, sizeBytes says ${it.sizeBytes}`)
      continue
    }
    const sha = createHash('sha256').update(buf).digest('hex')
    if (it.sha256 && it.sha256 !== sha) {
      bad(`${it.id}: the online file differs from the stored sha256 (a pack must never be overwritten)`)
      continue
    }
    if (!it.sha256) {
      const re = new RegExp(`(file: '${it.file.replace(/[.]/g, '\\.')}',\\r?\\n([ \\t]*)sizeBytes: \\d+,)`)
      if (!re.test(src)) {
        bad(`${it.id}: cannot find its file and sizeBytes lines in ${tsFile}`)
        continue
      }
      src = src.replace(re, (_m, whole, indent) => `${whole}\n${indent}sha256: '${sha}',`)
    }
    console.log(`${it.id} ${it.version} ${buf.length} ${sha}`)
  }
  writeFileSync(path, src)
}
process.exit(failed ? 1 : 0)
