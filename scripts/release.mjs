#!/usr/bin/env node
// RWall release tool: the signed update file (apps/site/public/update/latest.json + .sig).
// Order of use: docs/release-checklist.md.
//
//   node scripts/release.mjs keygen --out <file>     make the signing key (once, ever)
//   node scripts/release.mjs prepare                 check it's code-signed; size + sha256 → releases.ts and .sha256
//                                                    (also the update-only rwall-update-<v>.exe when the entry has patch)
//   node scripts/release.mjs manifest                write latest.json from releases.ts
//   node scripts/release.mjs sign --key <file>       sign latest.json (asks for the passphrase)
//   node scripts/release.mjs verify                  check latest.json.sig and that it matches releases.ts
//
// --passphrase-file <file> reads the passphrase from a file instead of asking (delete it after).
// The private key is passphrase-encrypted PKCS#8. It must never be inside a git folder: keygen
// and sign refuse that. Public key: crates/update/keys/rwall-update.pub (built into RWall).

import { execFileSync } from 'node:child_process'
import { createHash, createPrivateKey, createPublicKey, generateKeyPairSync } from 'node:crypto'
import { existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { formatPublicKey, isPlaceholderKey, parsePublicKey, signMessage, verifyMessage } from './lib/minisign.mjs'
import { buildManifest, loadContent, manifestBytes } from './lib/update-manifest.mjs'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const PUB = join(root, 'crates', 'update', 'keys', 'rwall-update.pub')
const LATEST = join(root, 'apps', 'site', 'public', 'update', 'latest.json')
const SIG = LATEST + '.sig'
const RELEASES = join(root, 'apps', 'site', 'src', 'content', 'releases.ts')

function fail(msg) {
  console.error(`✗ ${msg}`)
  process.exit(1)
}

function opt(name) {
  const i = process.argv.indexOf(name)
  return i > 0 ? process.argv[i + 1] : undefined
}

function workspaceVersion() {
  const v = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/\[workspace\.package\][^[]*?\nversion\s*=\s*"([^"]+)"/)?.[1]
  if (!v) fail('no [workspace.package] version in Cargo.toml')
  return v
}

/** The folder holding a .git, if `path` is inside a git work tree. */
function gitFolderAbove(path) {
  let dir = resolve(dirname(path))
  for (;;) {
    if (existsSync(join(dir, '.git'))) return dir
    const up = dirname(dir)
    if (up === dir) return null
    dir = up
  }
}

/** Hidden prompt (no echo). */
function askHidden(prompt) {
  return new Promise((done) => {
    const stdin = process.stdin
    if (!stdin.isTTY) fail('no terminal to ask for the passphrase: use --passphrase-file <file>')
    process.stdout.write(prompt)
    stdin.setRawMode(true)
    stdin.resume()
    stdin.setEncoding('utf8')
    let value = ''
    const onData = (chunk) => {
      for (const c of chunk) {
        if (c === '\r' || c === '\n' || c === '\u0004') {
          stdin.setRawMode(false)
          stdin.pause()
          stdin.off('data', onData)
          process.stdout.write('\n')
          return done(value)
        }
        if (c === '\u0003') {
          stdin.setRawMode(false)
          process.stdout.write('\n')
          process.exit(130)
        }
        if (c === '\u007f' || c === '\b') value = value.slice(0, -1)
        else value += c
      }
    }
    stdin.on('data', onData)
  })
}

async function passphrase(confirm) {
  const file = opt('--passphrase-file')
  if (file) return readFileSync(file, 'utf8').replace(/\r?\n$/, '')
  const p = await askHidden('Passphrase: ')
  if (confirm && (await askHidden('Passphrase again: ')) !== p) fail('the two passphrases are different')
  return p
}

// ------------------------------------------------------------------ keygen

async function keygen() {
  const out = opt('--out')
  if (!out) fail('say where the private key goes: --out <file> (outside every git folder, e.g. a USB stick or %USERPROFILE%\\rwall-keys\\rwall-update.key)')
  const target = resolve(out)
  const git = gitFolderAbove(target)
  if (git) fail(`${target} is inside the git folder ${git}. Pick a place outside every git folder.`)
  if (existsSync(target)) fail(`${target} already exists. Never replace the key: old RWall versions only trust the old one.`)
  const pub = readFileSync(PUB, 'utf8')
  if (!isPlaceholderKey(pub) && !process.argv.includes('--replace-public-key'))
    fail(`${PUB} already holds a real key. Making a new one strands every installed RWall. (Only with --replace-public-key, if the old key was lost or leaked.)`)
  const pass = await passphrase(true)
  if (pass.length < 12) fail('use a passphrase of at least 12 characters')
  const { publicKey, privateKey } = generateKeyPairSync('ed25519', {
    privateKeyEncoding: { type: 'pkcs8', format: 'pem', cipher: 'aes-256-cbc', passphrase: pass },
  })
  mkdirSync(dirname(target), { recursive: true })
  writeFileSync(target, privateKey, { flag: 'wx' })
  const { text } = formatPublicKey(publicKey)
  writeFileSync(PUB, text)
  console.log(`✓ Private key (encrypted): ${target}`)
  console.log(`✓ Public key: ${PUB} (built into RWall; commit it)`)
  console.log('\nNow, before anything else:')
  console.log('  1. Copy the private key file to a second safe place (USB stick, or an encrypted cloud folder).')
  console.log('  2. Save the passphrase in your password manager.')
  console.log('  Lost key or passphrase = no more automatic updates. Leaked key AND passphrase = someone could push fake updates.')
}

// ------------------------------------------------------------------ prepare

// The installer must carry a valid Authenticode signature with a timestamp (docs/code-signing.md),
// or SmartScreen warns everyone who downloads it. Windows itself checks it, through PowerShell.
function checkCodeSigned(path) {
  const script =
    '$s = Get-AuthenticodeSignature -LiteralPath $env:RWALL_CHECK_FILE; ' +
    '"$($s.Status)|$($s.SignerCertificate.Subject)|$([bool]$s.TimeStamperCertificate)"'
  let out
  try {
    out = execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', script], {
      env: { ...process.env, RWALL_CHECK_FILE: path },
      encoding: 'utf8',
    }).trim()
  } catch (e) {
    fail(`could not check the installer's signature: ${e.message}`)
  }
  const [status, subject, stamped] = out.split('|')
  if (status !== 'Valid') fail(`${path} has no valid code signature (status: ${status}${subject ? `, signer: ${subject}` : ''}). Set RWALL_SIGN_THUMBPRINT and build again: docs\\code-signing.md`)
  if (stamped !== 'True') fail(`${path} is signed but has no timestamp: it would stop verifying when the certificate expires`)
  console.log(`✓ Signed by ${subject}, timestamped`)
}

/** Size and sha256 of an installer in installer/output (signature checked), plus its .sha256 file. */
function measure(file) {
  const path = join(root, 'installer', 'output', file)
  if (!existsSync(path)) fail(`${path} not found. Build it first: installer\\build-setup.cmd`)
  if (process.argv.includes('--allow-unsigned')) console.warn(`⚠ ${file}: the code signature is NOT checked (--allow-unsigned). Windows SmartScreen will warn people.`)
  else checkCodeSigned(path)
  const size = statSync(path).size
  const sha = createHash('sha256').update(readFileSync(path)).digest('hex')
  // Upload this next to the installer: `sha256sum -c` and Get-FileHash users can check against it.
  writeFileSync(`${path}.sha256`, `${sha}  ${file}\n`)
  console.log(`✓ Wrote ${file}.sha256`)
  return { size, sha }
}

function prepare() {
  const v = workspaceVersion()
  const file = `rwall-setup-${v}.exe`
  const { size, sha } = measure(file)
  let text = readFileSync(RELEASES, 'utf8')
  const start = text.indexOf(`version: '${v}'`)
  if (start < 0) fail(`releases.ts has no ${v} entry (node scripts/version.mjs ${v} adds one)`)
  // The entry runs until the next "version: '" (or the end of the array).
  const next = text.indexOf("version: '", start + 1)
  const end = next < 0 ? text.length : next
  let entry = text.slice(start, end)
  if (!entry.includes(`file: '${file}'`)) fail(`the ${v} entry in releases.ts doesn't name ${file}`)
  if (!/sizeBytes:\s*\d+/.test(entry)) fail(`the ${v} entry has no sizeBytes line`)
  entry = entry.replace(/sizeBytes:\s*\d+,?[^\n]*/, `sizeBytes: ${size},`)
  if (/sha256:\s*'[^']*',?[^\n]*/.test(entry)) entry = entry.replace(/sha256:\s*'[^']*',?[^\n]*/, `sha256: '${sha}',`)
  else entry = entry.replace(/(sizeBytes: \d+,)/, `$1\n    sha256: '${sha}',`)
  // the update-only installer, when the entry lists one (one line: patch: { file: ..., from: ... })
  const patchLine = entry.match(/patch:\s*\{[^\n]*\},?/)
  if (patchLine) {
    const pfile = `rwall-update-${v}.exe`
    if (!patchLine[0].includes(`file: '${pfile}'`)) fail(`the ${v} entry's patch doesn't name ${pfile}`)
    const from = patchLine[0].match(/from:\s*'([^']+)'/)?.[1]
    if (!from) fail(`the ${v} entry's patch has no from: 'x.y.z'`)
    const p = measure(pfile)
    entry = entry.replace(patchLine[0], `patch: { file: '${pfile}', sizeBytes: ${p.size}, sha256: '${p.sha}', from: '${from}' },`)
    console.log(`✓ ${pfile}: ${p.size} bytes, sha256 ${p.sha} (for ${from} and newer)`)
  }
  text = text.slice(0, start) + entry + text.slice(end)
  writeFileSync(RELEASES, text)
  console.log(`✓ ${file}: ${size} bytes, sha256 ${sha}`)
  console.log(`✓ Written into the ${v} entry of releases.ts`)
}

// ------------------------------------------------------------------ manifest / sign / verify

async function manifest() {
  const m = buildManifest(await loadContent(root))
  if (m.version !== workspaceVersion()) fail(`releases.ts newest is ${m.version}, the app is ${workspaceVersion()}`)
  mkdirSync(dirname(LATEST), { recursive: true })
  writeFileSync(LATEST, manifestBytes(m))
  if (existsSync(SIG)) rmSync(SIG) // an old signature would not match
  console.log(`✓ Wrote ${LATEST} for ${m.version}. Next: node scripts/release.mjs sign --key <file>`)
}

async function sign() {
  const keyPath = opt('--key')
  if (!keyPath) fail('say where the private key is: --key <file>')
  const git = gitFolderAbove(resolve(keyPath))
  if (git) fail(`the private key must not be inside a git folder (${git}). Move it out first.`)
  const pubText = readFileSync(PUB, 'utf8')
  if (isPlaceholderKey(pubText)) fail('the public key is still the placeholder: run keygen first')
  if (!existsSync(LATEST)) fail('no latest.json: run manifest first')
  const json = readFileSync(LATEST)
  const fresh = buildManifest(await loadContent(root))
  if (!json.equals(manifestBytes(fresh))) fail('latest.json is not what releases.ts says now: run manifest again')
  let key
  try {
    key = createPrivateKey({ key: readFileSync(keyPath, 'utf8'), passphrase: await passphrase(false) })
  } catch {
    fail('could not open the private key (wrong passphrase?)')
  }
  const { keyId } = parsePublicKey(pubText)
  const { text: derived } = formatPublicKey(createPublicKey(key))
  if (parsePublicKey(derived).raw.compare(parsePublicKey(pubText).raw) !== 0)
    fail("this private key doesn't match crates/update/keys/rwall-update.pub")
  const sig = signMessage(json, key, keyId, `timestamp:${Math.floor(Date.now() / 1000)}\tfile:latest.json\tversion:${fresh.version}`)
  if (!verifyMessage(json, sig, pubText)) fail('the new signature does not verify (nothing written)')
  writeFileSync(SIG, sig)
  console.log(`✓ Signed: ${SIG}`)
}

async function verify() {
  const pubText = readFileSync(PUB, 'utf8')
  if (isPlaceholderKey(pubText)) fail('the public key is still the placeholder')
  if (!existsSync(LATEST) || !existsSync(SIG)) fail('latest.json or latest.json.sig is missing')
  const json = readFileSync(LATEST)
  if (!verifyMessage(json, readFileSync(SIG, 'utf8'), pubText)) fail('latest.json.sig does NOT match latest.json')
  const m = JSON.parse(json)
  console.log(`✓ Signature is good: ${m.version}, ${m.size} bytes, sha256 ${m.sha256}`)
  const fresh = buildManifest(await loadContent(root), { draft: true })
  if (!json.equals(manifestBytes(fresh))) console.warn('⚠ releases.ts has changed since latest.json was signed')
  const local = join(root, 'installer', 'output', `rwall-setup-${m.version}.exe`)
  if (existsSync(local)) {
    const sha = createHash('sha256').update(readFileSync(local)).digest('hex')
    if (sha !== m.sha256 || statSync(local).size !== m.size) fail(`${local} does not match latest.json`)
    console.log(`✓ ${local} matches`)
  }
  if (m.patch) {
    const plocal = join(root, 'installer', 'output', m.patch.url.slice(m.patch.url.lastIndexOf('/') + 1))
    if (existsSync(plocal)) {
      const sha = createHash('sha256').update(readFileSync(plocal)).digest('hex')
      if (sha !== m.patch.sha256 || statSync(plocal).size !== m.patch.size) fail(`${plocal} does not match latest.json`)
      console.log(`✓ ${plocal} matches (patch, from ${m.patch.from})`)
    }
  }
}

const commands = { keygen, prepare, manifest, sign, verify }
const cmd = commands[process.argv[2]]
if (!cmd) {
  console.log('Usage: node scripts/release.mjs keygen --out <file> | prepare | manifest | sign --key <file> | verify')
  process.exit(process.argv[2] ? 1 : 0)
}
try {
  await cmd()
} catch (e) {
  fail(e.message)
}
