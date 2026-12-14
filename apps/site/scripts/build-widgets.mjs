#!/usr/bin/env node
// Builds the RWall widget packs for the /widgets page.
//
//   npm run widgets           (= node scripts/build-widgets.mjs)
//
// For every widget below it writes
//   release/widgets/rwall-widget-<id>-<version>.zip   the pack (gitignored, uploaded later)
//   release/widgets/summary.json                      sizes, for src/content/widgets.ts
//
// A pack holds widget.toml, widget.wasm, Cargo.toml and src/** of the widget's folder in
// RWall's widgets/ (never target/ or Cargo.lock), inside one folder named after the widget's
// id. That folder name matters: when RWall imports a zip whose files sit at its root, it
// names the widget after the zip file (rwall-widget-clock-2.0.0 -> "rwall-widget-clock-2-0-0"),
// so a re-import would add a second widget instead of updating "clock". With the files in
// clock/ the id stays "clock", whatever the zip is called.
// Paths are relative to the home folder, so no user name ends up in the repo. The output is
// reproducible (sorted entries, fixed timestamps).

import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { writeZip } from './lib/zip.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const HOME = os.homedir()
const WORKSPACE = path.join(HOME, 'Documents', 'Workspace')

/** @type {{id:string, dir:string}[]} the version is read from each widget.toml */
const LIST = [
  // RWall's own widgets live in the desktop crate
  { id: 'clock', dir: path.join(ROOT, '..', '..', 'crates', 'desktop', 'widgets', 'clock') },
  { id: 'notes', dir: path.join(ROOT, '..', '..', 'crates', 'desktop', 'widgets', 'notes') },
  { id: 'piano', dir: path.join(ROOT, '..', '..', 'crates', 'desktop', 'widgets', 'piano') },
  // the Savings widget lives with the Lorsothy Savings app (its feed is that app's API)
  { id: 'savings', dir: path.join(WORKSPACE, 'saving-plan', 'rwall-widget', 'savings') },
]

const relHome = (p) => '~/' + path.relative(HOME, p).split(path.sep).join('/')
const relRoot = (p) => path.relative(ROOT, p).split(path.sep).join('/')

/** every file under dir, as forward-slash paths relative to base, sorted */
function walk(dir, base) {
  const out = []
  for (const e of readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name)
    if (e.isDirectory()) out.push(...walk(p, base))
    else if (e.isFile()) out.push(path.relative(base, p).split(path.sep).join('/'))
  }
  return out.sort()
}

/** the top-level `key = "value"` of a widget.toml (before the first [[settings]] table) */
function tomlString(toml, key) {
  const head = toml.split(/^\[/m)[0]
  const m = head.match(new RegExp(`^${key}\\s*=\\s*"([^"]*)"`, 'm'))
  return m ? m[1] : null
}

const releaseDir = path.join(ROOT, 'release', 'widgets')
mkdirSync(releaseDir, { recursive: true })
const summary = { generatedBy: 'scripts/build-widgets.mjs', widgets: [] }

for (const { id, dir } of LIST) {
  const toml = readFileSync(path.join(dir, 'widget.toml'), 'utf8')
  const version = tomlString(toml, 'version')
  if (!version) throw new Error(`${id}: widget.toml has no version`)

  const files = ['widget.toml', 'widget.wasm', 'Cargo.toml']
  for (const f of files) if (!existsSync(path.join(dir, f))) throw new Error(`${id}: missing ${relHome(path.join(dir, f))}`)
  if (existsSync(path.join(dir, 'src'))) files.push(...walk(path.join(dir, 'src'), dir))
  files.sort()

  const entries = files.map((f) => ({ name: `${id}/${f}`, data: readFileSync(path.join(dir, ...f.split('/'))) }))
  const packName = `rwall-widget-${id}-${version}.zip`
  const packPath = path.join(releaseDir, packName)
  rmSync(packPath, { force: true })
  writeZip(packPath, entries)
  const bytes = statSync(packPath).size
  console.log(`${packName}  ${bytes} bytes  (${entries.map((e) => e.name).join(', ')})  <- ${relHome(dir)}`)
  summary.widgets.push({ id, version, file: packName, sizeBytes: bytes, packFiles: entries.map((e) => e.name) })
}

writeFileSync(path.join(releaseDir, 'summary.json'), JSON.stringify(summary, null, 2) + '\n')
console.log(`summary -> ${relRoot(path.join(releaseDir, 'summary.json'))}`)
