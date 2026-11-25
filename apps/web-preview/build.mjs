// Builds rwall-web to WebAssembly and copies the test themes next to the page.
//   node build.mjs          release build
//   node build.mjs --dev    faster build, bigger and slower
import { execFileSync } from 'node:child_process'
import { cpSync, existsSync, mkdirSync, statSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import os from 'node:os'

const here = path.dirname(fileURLToPath(import.meta.url))
const repo = path.resolve(here, '../..')
const dev = process.argv.includes('--dev')
const profile = dev ? 'debug' : 'release'
const run = (cmd, args) => execFileSync(cmd, args, { cwd: repo, stdio: 'inherit' })

run('cargo', ['build', '-p', 'rwall-web', '--target', 'wasm32-unknown-unknown', ...(dev ? [] : ['--release'])])
run('wasm-bindgen', ['--target', 'web', '--no-typescript', '--out-dir', path.join(here, 'pkg'),
  path.join(repo, 'target', 'wasm32-unknown-unknown', profile, 'rwall_web.wasm')])
const wasm = path.join(here, 'pkg', 'rwall_web_bg.wasm')
console.log(`pkg/rwall_web_bg.wasm: ${(statSync(wasm).size / 1048576).toFixed(2)} MB`)

// test themes: RWall's own Retro pictures, and the site's previews of the others
const ws = path.resolve(repo, '..')
const retro = path.join(ws, 'Tools', 'wallpaper', 'default-pictures')
const site = path.join(repo, 'apps', 'site', 'public', 'themes')
const out = path.join(here, 'themes')
mkdirSync(out, { recursive: true })
if (existsSync(retro)) {
  mkdirSync(path.join(out, 'retro'), { recursive: true })
  for (const s of ['night', 'dawn', 'day', 'dusk']) cpSync(path.join(retro, `retro-${s}.jpg`), path.join(out, 'retro', `${s}.jpg`))
  cpSync(path.join(retro, 'retro-mask.png'), path.join(out, 'retro', 'mask.png'))
}
if (existsSync(site)) {
  for (const id of ['japanese-countryside-homestead', 'cozy-medieval-countryside-village', 'turquoise-lake-sanctuary', 'enchanted-forest'])
    if (existsSync(path.join(site, id))) cpSync(path.join(site, id), path.join(out, id), { recursive: true })
}
console.log(`themes copied to ${path.relative(repo, out)}${os.EOL}run: node apps/web-preview/serve.mjs`)

// The site builds its own copy (apps/site/scripts/build-wasm.mjs), so nothing is copied there.
