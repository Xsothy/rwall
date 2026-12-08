// Builds RWall's engine for the browser (crates/web, which uses crates/core) into src/preview/,
// where the try pages import it. Vite then fingerprints the files, so a new engine always
// reaches browsers without any version number to bump. Runs before `dev` and `build`.
//
// Needs Rust with the wasm32-unknown-unknown target, and wasm-bindgen-cli at the same version
// as the wasm-bindgen crate in the repo's Cargo.lock:
//   rustup target add wasm32-unknown-unknown
//   cargo install wasm-bindgen-cli --version <version from Cargo.lock> --locked
import { execFileSync } from 'node:child_process'
import { existsSync, readFileSync, rmSync, statSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const site = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const repo = path.resolve(site, '../..')
const out = path.join(site, 'src', 'preview')
const run = (cmd, args) => execFileSync(cmd, args, { cwd: repo, stdio: 'inherit' })

const hasFallback =
  existsSync(path.join(out, 'rwall_web.ts')) || existsSync(path.join(out, 'rwall_web.js'))
const lockPath = path.join(repo, 'Cargo.lock')
const want = existsSync(lockPath)
  ? readFileSync(lockPath, 'utf8').match(/name = "wasm-bindgen"\nversion = "([^"]+)"/)?.[1]
  : undefined

let have = ''
try {
  have = execFileSync('wasm-bindgen', ['--version'], { encoding: 'utf8' }).trim().split(' ')[1]
} catch {
  if (hasFallback) {
    console.log('wasm-bindgen not installed; using existing preview module in src/preview/')
    process.exit(0)
  }
  throw new Error(`wasm-bindgen is not installed: cargo install wasm-bindgen-cli --version ${want ?? '<from Cargo.lock>'} --locked`)
}
if (want && have !== want) throw new Error(`wasm-bindgen ${have} does not match Cargo.lock (${want}): cargo install wasm-bindgen-cli --version ${want} --locked`)

run('cargo', ['build', '-p', 'rwall-web', '--target', 'wasm32-unknown-unknown', '--release'])
rmSync(out, { recursive: true, force: true })
run('wasm-bindgen', ['--target', 'web', '--out-dir', out, path.join(repo, 'target', 'wasm32-unknown-unknown', 'release', 'rwall_web.wasm')])
console.log(`src/preview/rwall_web_bg.wasm: ${(statSync(path.join(out, 'rwall_web_bg.wasm')).size / 1048576).toFixed(2)} MB`)
