// Writes the rwall-update test vectors in tests/data with a TEST-ONLY key (never used for
// real releases; safe to commit). Re-running keeps the existing test key.
//   node crates/update/tests/make-vectors.mjs
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { createHash, createPrivateKey, createPublicKey, generateKeyPairSync } from 'node:crypto'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { formatPublicKey, signMessage, verifyMessage } from '../../../scripts/lib/minisign.mjs'

const dir = join(dirname(fileURLToPath(import.meta.url)), 'data')
mkdirSync(dir, { recursive: true })

const keyPath = join(dir, 'test-only.key')
let priv
if (existsSync(keyPath)) {
  priv = createPrivateKey(readFileSync(keyPath, 'utf8'))
} else {
  priv = generateKeyPairSync('ed25519').privateKey
  writeFileSync(keyPath, priv.export({ type: 'pkcs8', format: 'pem' }))
}
const { text: pubText, keyId } = formatPublicKey(createPublicKey(priv))
writeFileSync(join(dir, 'test-only.pub'), pubText)

// A fake "installer": 20 000 deterministic bytes. Tests serve it from a local server.
const installer = Buffer.alloc(20000)
for (let i = 0; i < installer.length; i++) installer[i] = (i * 31 + 7) % 251
writeFileSync(join(dir, 'installer.bin'), installer)

const manifest = {
  schema: 1,
  version: '9.9.0',
  date: '2026-11-28',
  title: 'Test release',
  notes: ['First note', 'Second note'],
  tips: ['A tip'],
  release_url: 'https://rwall.lorsothy.app/releases/9.9.0',
  installer_url: 'https://s3.lorsothy.app/rwall/installers/rwall-setup-9.9.0.exe',
  size: installer.length,
  sha256: createHash('sha256').update(installer).digest('hex'),
  min_supported: '0.5.0',
  future_field: { readers: 'must ignore this' },
}
const json = Buffer.from(JSON.stringify(manifest, null, 2) + '\n')
writeFileSync(join(dir, 'latest.json'), json)
const sig = signMessage(json, priv, keyId, 'timestamp:1764288000\tfile:latest.json')
writeFileSync(join(dir, 'latest.json.sig'), sig)
if (!verifyMessage(json, sig, pubText)) throw new Error('self-check failed')
console.log('test vectors written to', dir)
