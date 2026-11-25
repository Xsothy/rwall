#!/usr/bin/env node
// Site prebuild: checks the update file RWall reads (public/update/latest.json + .sig).
// It never writes them: they are written and signed only at release time
// (node ../../scripts/release.mjs manifest / sign), so an ordinary deploy needs no key and can't
// break the signature.
//   - no latest.json yet            → fine (nothing to offer)
//   - latest.json without its .sig  → build fails (never ship an unsigned file)
//   - signature doesn't verify      → build fails
//   - releases.ts has moved on      → warning (release not finished yet)
import { existsSync, readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { isPlaceholderKey, verifyMessage } from '../../../scripts/lib/minisign.mjs'
import { buildManifest, loadContent, manifestBytes } from '../../../scripts/lib/update-manifest.mjs'

const site = join(dirname(fileURLToPath(import.meta.url)), '..')
const repo = join(site, '..', '..')
const json = join(site, 'public', 'update', 'latest.json')
const sig = json + '.sig'
const pub = join(repo, 'crates', 'update', 'keys', 'rwall-update.pub')

function fail(msg) {
  console.error(`✗ update file: ${msg}`)
  process.exit(1)
}

if (!existsSync(json)) {
  if (existsSync(sig)) fail('latest.json.sig without latest.json')
  console.log('update file: none yet (RWall will find nothing to offer)')
  process.exit(0)
}
if (!existsSync(sig)) fail('latest.json is not signed. Run: node scripts/release.mjs sign --key <file> (from the repo root)')
const pubText = readFileSync(pub, 'utf8')
if (isPlaceholderKey(pubText)) fail('the public key is still the placeholder, so latest.json cannot be trusted')
const bytes = readFileSync(json)
let ok = false
try {
  ok = verifyMessage(bytes, readFileSync(sig, 'utf8'), pubText)
} catch (e) {
  fail(`signature is malformed: ${e.message}`)
}
if (!ok) fail('latest.json.sig does not match latest.json')
const m = JSON.parse(bytes)
const fresh = buildManifest(await loadContent(repo), { draft: true })
if (!bytes.equals(manifestBytes(fresh)))
  console.warn(`⚠ update file: latest.json (${m.version}) differs from releases.ts newest (${fresh.version}); finish the release or ignore while drafting`)
console.log(`✓ update file: ${m.version}, signature good`)
