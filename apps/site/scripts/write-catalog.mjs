#!/usr/bin/env node
// Writes dist/client/catalog.json: the list of themes and widgets RWall's "Get more" page reads
// (https://rwall.lorsothy.app/catalog.json, schema 1). It is generated from themes.ts,
// widgets.ts and downloads.ts, so the site and the app can never disagree.
//   node scripts/write-catalog.mjs          check, then write dist/client/catalog.json
//   node scripts/write-catalog.mjs --check  check only (used by the prebuild step)
// The build FAILS when a listed pack lacks a url, size or sha256, or when a url or thumbnail
// breaks the host rules. The rules are the same ones the app applies (crates/packs/src/catalog.rs),
// because the app refuses the whole file when any item is wrong.
import { existsSync, mkdirSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const site = join(dirname(fileURLToPath(import.meta.url)), '..')
const dir = join(site, 'src', 'content')
const load = (f) => import(pathToFileURL(join(dir, f)).href)
const { themes } = await load('themes.ts')
const { widgets, addons } = await load('widgets.ts')
const { downloadUrl } = await load('downloads.ts')

const SITE = 'https://rwall.lorsothy.app'
const PREFIX = {
  themes: 'https://s3.lorsothy.app/rwall/themes/',
  widgets: 'https://s3.lorsothy.app/rwall/widgets/',
  addons: 'https://s3.lorsothy.app/rwall/addons/',
}
/** The RWall version that brought the theme list. Every item needs at least this. */
const MIN_VERSION = '0.9.0'
const MAX_PACK = 64 * 1024 * 1024
const MAX_CATALOG = 256 * 1024

const errors = []
const fail = (id, msg) => errors.push(`${id}: ${msg}`)

function item(list, it) {
  const id = it.id
  if (!/^[a-z0-9-]{1,64}$/.test(id)) fail(id, 'id must be [a-z0-9-], 1 to 64 characters')
  const url = downloadUrl(it.file)
  if (!url) fail(id, `no download URL for ${it.file} (downloads.ts)`)
  else {
    if (!url.startsWith(PREFIX[list]) || !url.endsWith('.zip')) fail(id, `url must start ${PREFIX[list]} and end .zip: ${url}`)
    if (/[?#%\s]/.test(url)) fail(id, `url must not contain ? # % or spaces: ${url}`)
    if (url.slice(url.lastIndexOf('/') + 1) !== it.file) fail(id, `file ${it.file} is not the last part of the url`)
    if (url.slice(PREFIX[list].length).includes('/')) fail(id, 'url must sit directly in the folder')
  }
  if (!Number.isInteger(it.sizeBytes) || it.sizeBytes <= 0 || it.sizeBytes > MAX_PACK) fail(id, `sizeBytes must be 1..${MAX_PACK}`)
  if (!/^[0-9a-f]{64}$/.test(it.sha256 ?? '')) fail(id, 'sha256 is missing (run npm run hash-packs)')
  if (!/^\d+\.\d+\.\d+$/.test(it.version)) fail(id, 'version must be x.y.z')
  if (!it.name || it.name.length > 100) fail(id, 'name must be 1 to 100 characters')
  if (!it.author || it.author.length > 100) fail(id, 'author must be 1 to 100 characters')
  const blurb = list === 'themes' ? it.blurb : it.description
  if (blurb && blurb.length > 1000) fail(id, 'blurb must be at most 1000 characters')
  const thumbPath = list === 'themes' ? it.thumbs?.day : it.thumb
  const thumb = `${SITE}${thumbPath ?? ''}`
  if (thumbPath && !existsSync(join(site, 'public', thumbPath))) fail(id, `thumbnail file is missing in public/: ${thumbPath}`)
  if (!thumbPath || !thumbPath.startsWith('/') || /[?#%\s]/.test(thumb)) fail(id, `bad thumbnail path: ${thumbPath}`)
  return {
    id,
    name: it.name,
    author: it.author,
    version: it.version,
    blurb: blurb ?? '',
    file: it.file,
    url: url ?? '',
    size: it.sizeBytes,
    sha256: it.sha256 ?? '',
    thumb,
    min_version: it.minVersion ?? MIN_VERSION,
  }
}

const catalog = {
  schema: 1,
  themes: themes.map((t) => item('themes', t)),
  widgets: widgets.map((w) => item('widgets', w)),
  // RWall 0.9.3 and older ignore this list
  addons: addons.map((a) => item('addons', a)),
}
for (const [name, list] of Object.entries(catalog)) {
  if (!Array.isArray(list)) continue
  const seen = new Set()
  for (const it of list) {
    if (seen.has(it.id)) fail(it.id, `appears twice in ${name}`)
    seen.add(it.id)
  }
}
const bytes = Buffer.from(JSON.stringify(catalog, null, 2) + '\n')
if (bytes.length > MAX_CATALOG) fail('catalog', `${bytes.length} bytes, the limit is ${MAX_CATALOG}`)

if (errors.length) {
  console.error('x catalog.json: not valid')
  for (const e of errors) console.error(`  - ${e}`)
  process.exit(1)
}
if (process.argv.includes('--check')) {
  console.log(`catalog: ok (${catalog.themes.length} themes, ${catalog.widgets.length} widgets, ${catalog.addons.length} add-ons)`)
} else {
  const out = join(site, 'dist', 'client', 'catalog.json')
  mkdirSync(dirname(out), { recursive: true })
  writeFileSync(out, bytes)
  console.log(`catalog.json written (${catalog.themes.length} themes, ${catalog.widgets.length} widgets, ${catalog.addons.length} add-ons, ${bytes.length} bytes)`)
}
