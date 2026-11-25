#!/usr/bin/env node
// One version for RWall. Sets or checks it in every file that holds it.
//
//   node scripts/version.mjs          check that every file has the same version
//   node scripts/version.mjs 0.8.0    set 0.8.0 everywhere, and add a draft entry to the site's
//                                     releases.ts + an installer line to downloads.ts
//
// Files: Cargo.toml ([workspace.package] version, used by rwall, rwall-settings, rwall-update,
// rwall-core, rwall-web), Cargo.lock (those packages), apps/settings/package.json and
// package-lock.json, installer/rwall.iss (#define AppVersion). tauri.conf.json has no version:
// Tauri uses the Cargo one.

import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const P = {
  cargoToml: join(root, 'Cargo.toml'),
  cargoLock: join(root, 'Cargo.lock'),
  pkg: join(root, 'apps', 'settings', 'package.json'),
  pkgLock: join(root, 'apps', 'settings', 'package-lock.json'),
  iss: join(root, 'installer', 'rwall.iss'),
  releases: join(root, 'apps', 'site', 'src', 'content', 'releases.ts'),
  downloads: join(root, 'apps', 'site', 'src', 'content', 'downloads.ts'),
}
const PACKAGES = ['rwall', 'rwall-settings', 'rwall-update', 'rwall-core', 'rwall-web']
const X_Y_Z = /^\d+\.\d+\.\d+$/

const read = (f) => readFileSync(f, 'utf8')
const eol = (text) => (text.includes('\r\n') ? '\r\n' : '\n')

const WS_VERSION = /(\[workspace\.package\][^[]*?\nversion\s*=\s*")([^"]+)(")/
const ISS_VERSION = /^(#define AppVersion ")([^"]+)(")/m
const lockEntry = (name) => new RegExp(`(\\[\\[package\\]\\]\\r?\\nname = "${name}"\\r?\\nversion = ")([^"]+)(")`)

/** Every place → its current version (null = not found). */
function readAll() {
  const out = {}
  out['Cargo.toml'] = read(P.cargoToml).match(WS_VERSION)?.[2] ?? null
  const lock = read(P.cargoLock)
  for (const name of PACKAGES) out[`Cargo.lock ${name}`] = lock.match(lockEntry(name))?.[2] ?? null
  out['settings package.json'] = JSON.parse(read(P.pkg)).version ?? null
  const pl = JSON.parse(read(P.pkgLock))
  out['settings package-lock.json'] = pl.version ?? null
  out['settings package-lock.json ""'] = pl.packages?.['']?.version ?? null
  out['rwall.iss'] = read(P.iss).match(ISS_VERSION)?.[2] ?? null
  return out
}

function check() {
  const all = readAll()
  for (const [k, v] of Object.entries(all)) console.log(`${k.padEnd(32)} ${v ?? '[not found]'}`)
  const values = Object.values(all)
  const unique = [...new Set(values)]
  if (values.includes(null) || unique.length !== 1) {
    console.error(`\n✗ Versions don't match (${unique.join(', ')}). Fix with: node scripts/version.mjs x.y.z`)
    process.exit(1)
  }
  const v = unique[0]
  const rel = read(P.releases)
  const newest = rel.match(/export const releases: Release\[\] = \[\s*\{\s*version:\s*'([^']+)'/)?.[1]
  if (newest !== v) console.warn(`⚠ releases.ts newest entry is ${newest}, the app is ${v}`)
  if (!read(P.downloads).includes(`installer('${v}')`)) console.warn(`⚠ downloads.ts has no installer('${v}') line`)
  console.log(`\n✓ All versions match: ${v}`)
  return v
}

function replaceOrFail(text, re, v, what) {
  if (!re.test(text)) throw new Error(`could not find the version in ${what}`)
  return text.replace(re, `$1${v}$3`)
}

function setJsonVersion(file, v, lock) {
  const text = read(file)
  const json = JSON.parse(text)
  json.version = v
  if (lock && json.packages?.['']) json.packages[''].version = v
  writeFileSync(file, JSON.stringify(json, null, 2).replace(/\n/g, eol(text)) + eol(text))
}

function today() {
  const d = new Date()
  const pad = (n) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`
}

function addRelease(v) {
  let text = read(P.releases)
  if (text.includes(`version: '${v}'`)) return false
  const nl = eol(text)
  const draft = [
    '  {',
    `    version: '${v}',`,
    `    date: '${today()}', // TODO(release): the day it ships`,
    `    title: 'RWall ${v}', // TODO(release): headline from the release post`,
    `    file: 'rwall-setup-${v}.exe',`,
    '    sizeBytes: 0, // filled by: node scripts/release.mjs prepare',
    "    sha256: '', // filled by: node scripts/release.mjs prepare",
    '    kickstart: [],',
    '    sections: [',
    '      {',
    "        heading: '✨ New',",
    '        items: [], // TODO(release): the changelog, in the owner\'s words',
    '      },',
    '    ],',
    '  },',
  ].join(nl)
  const anchor = /export const releases: Release\[\] = \[\r?\n/
  if (!anchor.test(text)) throw new Error('could not find the releases array in releases.ts')
  text = text.replace(anchor, (m) => m + draft + nl)
  writeFileSync(P.releases, text)
  return true
}

function addDownload(v) {
  let text = read(P.downloads)
  if (text.includes(`installer('${v}')`)) return false
  const anchor = /(const table: Record<string, Entry> = Object\.fromEntries\(\[\r?\n)/
  if (!anchor.test(text)) throw new Error('could not find the download table in downloads.ts')
  text = text.replace(anchor, `$1  installer('${v}'),${eol(text)}`)
  writeFileSync(P.downloads, text)
  return true
}

function set(v) {
  if (!X_Y_Z.test(v)) {
    console.error(`✗ "${v}" is not x.y.z`)
    process.exit(1)
  }
  writeFileSync(P.cargoToml, replaceOrFail(read(P.cargoToml), WS_VERSION, v, 'Cargo.toml'))
  let lock = read(P.cargoLock)
  for (const name of PACKAGES) lock = replaceOrFail(lock, lockEntry(name), v, `Cargo.lock (${name})`)
  writeFileSync(P.cargoLock, lock)
  setJsonVersion(P.pkg, v, false)
  setJsonVersion(P.pkgLock, v, true)
  writeFileSync(P.iss, replaceOrFail(read(P.iss), ISS_VERSION, v, 'rwall.iss'))
  console.log(`✓ Version set to ${v} in Cargo.toml, Cargo.lock, Settings package files and rwall.iss`)
  if (addRelease(v)) console.log(`✓ Added a draft ${v} entry to releases.ts: fill in the TODOs`)
  if (addDownload(v)) console.log(`✓ Added installer('${v}') to downloads.ts`)
  check()
}

{
  const args = process.argv.slice(2)
  if (args.length === 0) check()
  else if (args.length === 1) set(args[0])
  else {
    console.error('Usage: node scripts/version.mjs [x.y.z]')
    process.exit(1)
  }
}
