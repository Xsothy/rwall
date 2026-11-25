// Minisign-format Ed25519 signing and verifying with Node's built-in crypto (no packages).
// Shared by scripts/release.mjs, apps/site/scripts/build-update-manifest.mjs and the
// rwall-update test vectors. RWall verifies the same format in Rust with `minisign-verify`.
//
// Formats (https://jedisct1.github.io/minisign/):
//   public key: "untrusted comment: …\n" + base64("Ed" ‖ keyid[8] ‖ pk[32])
//   signature:  "untrusted comment: …\n" + base64("ED" ‖ keyid[8] ‖ sig[64]) + "\n"
//               "trusted comment: <text>\n" + base64(global_sig[64])
//   sig        = Ed25519(BLAKE2b-512(file))          ("ED" = prehashed)
//   global_sig = Ed25519(sig ‖ <trusted comment text>)

import { createHash, createPrivateKey, createPublicKey, sign, verify } from 'node:crypto'

const SPKI_ED25519_PREFIX = Buffer.from('302a300506032b6570032100', 'hex')

/** Split a minisign text file into its non-empty lines (handles \r\n). */
function lines(text) {
  return String(text).split(/\r?\n/).filter((l) => l.trim() !== '')
}

/** Parse a minisign public key file. Throws on anything malformed. */
export function parsePublicKey(text) {
  const ls = lines(text)
  if (ls.length < 2 || !ls[0].startsWith('untrusted comment:')) throw new Error('not a minisign public key')
  const data = Buffer.from(ls[1].trim(), 'base64')
  if (data.length !== 42 || data.subarray(0, 2).toString('latin1') !== 'Ed') throw new Error('not an Ed25519 minisign public key')
  return { keyId: data.subarray(2, 10), raw: data.subarray(10, 42) }
}

/** True when the public key file is the placeholder shipped before the owner made a real key. */
export function isPlaceholderKey(text) {
  return String(text).includes('PLACEHOLDER')
}

/** Minisign public key file text for a Node public KeyObject. Key id = first 8 bytes of sha256(pk). */
export function formatPublicKey(publicKey) {
  const der = publicKey.export({ type: 'spki', format: 'der' })
  const raw = der.subarray(der.length - 32)
  const keyId = createHash('sha256').update(raw).digest().subarray(0, 8)
  const id = Buffer.from(keyId).reverse().toString('hex').toUpperCase()
  const body = Buffer.concat([Buffer.from('Ed', 'latin1'), keyId, raw]).toString('base64')
  return { text: `untrusted comment: minisign public key ${id}\n${body}\n`, keyId }
}

/**
 * Sign `message` (Buffer). `privateKey` is a KeyObject or {key, passphrase} accepted by
 * createPrivateKey. Returns the .sig file text.
 */
export function signMessage(message, privateKey, keyId, trustedComment) {
  const key = privateKey.asymmetricKeyType ? privateKey : createPrivateKey(privateKey)
  const prehash = createHash('blake2b512').update(message).digest()
  const sig = sign(null, prehash, key)
  const comment = trustedComment ?? `timestamp:${Math.floor(Date.now() / 1000)}`
  if (/[\r\n]/.test(comment)) throw new Error('trusted comment must be one line')
  const global = sign(null, Buffer.concat([sig, Buffer.from(comment, 'utf8')]), key)
  const sigLine = Buffer.concat([Buffer.from('ED', 'latin1'), keyId, sig]).toString('base64')
  return (
    `untrusted comment: signature from rwall release key\n${sigLine}\n` +
    `trusted comment: ${comment}\n${global.toString('base64')}\n`
  )
}

/**
 * Verify a .sig file against `message` and a public key file. Checks the key id, the
 * prehashed signature and the global (trusted comment) signature, like minisign-verify.
 * Returns true/false; throws only on malformed input.
 */
export function verifyMessage(message, sigText, publicKeyText) {
  const pk = parsePublicKey(publicKeyText)
  const ls = lines(sigText)
  if (ls.length < 4) throw new Error('not a minisign signature')
  const data = Buffer.from(ls[1].trim(), 'base64')
  if (data.length !== 74 || data.subarray(0, 2).toString('latin1') !== 'ED') throw new Error('not a prehashed Ed25519 minisign signature')
  if (!data.subarray(2, 10).equals(pk.keyId)) return false
  const sig = data.subarray(10)
  if (!ls[2].startsWith('trusted comment: ')) throw new Error('missing trusted comment')
  const comment = ls[2].slice('trusted comment: '.length)
  const global = Buffer.from(ls[3].trim(), 'base64')
  const key = createPublicKey({ key: Buffer.concat([SPKI_ED25519_PREFIX, pk.raw]), format: 'der', type: 'spki' })
  const prehash = createHash('blake2b512').update(message).digest()
  if (!verify(null, prehash, key, sig)) return false
  return verify(null, Buffer.concat([sig, Buffer.from(comment, 'utf8')]), key, global)
}
