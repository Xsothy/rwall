#!/usr/bin/env node
// Builds the RWall theme packs and the gallery thumbnails.
//
//   npm run themes            (= node scripts/build-themes.mjs)
//
// For every theme below it writes
//   public/themes/<id>/<slot>.webp                  960 px wide previews (committed)
//   release/themes/rwall-theme-<id>-<version>.zip   the pack (gitignored, uploaded later)
//   release/themes/summary.json                     sizes and resolutions, for src/content/themes.ts
//
// Packs follow docs/theme-pack-format.md. Only Node built-ins and ffmpeg/ffprobe are used.
// ffmpeg is taken from $FFMPEG / $FFPROBE, then the WinGet install, then PATH.
// Source paths are relative to the home folder, so no user name ends up in the repo.

import { spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { writeZip } from './lib/zip.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const HOME = os.homedir()
const home = (...p) => path.join(HOME, ...p)
const repo = (...p) => path.resolve(ROOT, '../..', ...p)

const SLOTS = ['dawn', 'day', 'dusk', 'night']
const THUMB_WIDTH = 960
const THUMB_QUALITY = 72
// the try pages (/themes/<id>/try) on a big screen: the engine draws at most 1920 wide
const LIVE_WIDTH = 1920
const LIVE_QUALITY = 82
const AUTHOR = 'RWall' // TODO(owner): real author name for the packs, if wanted

/** @type {{id:string,name:string,version:string,pending?:string,sources:Record<string,string>}[]} */
const THEMES = [
  {
    // the pictures RWall ships in its default-pictures folder
    // (an upscaled day exists at ~/Pictures/retro-wallpaper-day-upscale-1.png; not used, it
    // would not match the other three)
    id: 'retro',
    name: 'Retro',
    version: '1.0.0',
    sources: {
      day: repo('crates', 'desktop', 'default-pictures', 'retro-day.jpg'),
      dawn: repo('crates', 'desktop', 'default-pictures', 'retro-dawn.jpg'),
      dusk: repo('crates', 'desktop', 'default-pictures', 'retro-dusk.jpg'),
      night: repo('crates', 'desktop', 'default-pictures', 'retro-night.jpg'),
      mask: repo('crates', 'desktop', 'default-pictures', 'retro-mask.png'),
    },
  },
  {
    // only these five files from that folder, nothing else
    id: 'turquoise-lake-sanctuary',
    name: 'Turquoise lake sanctuary',
    version: '1.0.3', // 1.0.3: clean roof/tree magenta lines; 1.0.2: remove red from temple doorways & left pavilion; 1.0.1: magenta lapping lines
    sources: {
      day: home('Pictures', 'turquoise lake sanctuary', 'day-v2.png'),
      dawn: home('Pictures', 'turquoise lake sanctuary', 'dawn-v2.png'),
      dusk: home('Pictures', 'turquoise lake sanctuary', 'dusk.png'),
      night: home('Pictures', 'turquoise lake sanctuary', 'night.png'),
      mask: home('Pictures', 'turquoise lake sanctuary', 'animation-mask-lines.png'),
    },
  },
  {
    id: 'enchanted-forest',
    name: 'Enchanted forest',
    // 1.1.0: adds the mask (1672x941, the same size as the pictures)
    version: '1.1.2', // 1.1.2: new aligned mask (mask-v1-lines); 1.1.1: magenta lapping lines, needs RWall 0.9.2
    sources: {
      ...Object.fromEntries(
        SLOTS.map((s) => [s, home('Pictures', 'enchanted-forest', `enchanted-forest-${s}.png`)]),
      ),
      mask: home('Pictures', 'enchanted-forest', 'mask-v1-lines.png'),
    },
  },
  {
    // 1280x720 pictures; the mask is the original 1672x941 (RWall fits it to the pictures).
    // The owner chose to ship the mask as it is (its cyan market-tent roof shimmers like a fall).
    id: 'cozy-medieval-countryside-village',
    name: 'Cozy medieval countryside village',
    version: '1.0.1', // 1.0.1: magenta lapping lines (mask-lines), needs RWall 0.9.2
    sources: {
      ...Object.fromEntries(SLOTS.map((s) => [s, home('Pictures', 'Cozy medieval countryside village', `${s}.jpg`)])),
      mask: home('Pictures', 'Cozy medieval countryside village', 'mask-lines.png'),
    },
  },
  {
    // 1672x941 PNGs; the mask (named maskpng.png in the folder) is shipped as it is
    id: 'japanese-countryside-homestead',
    name: 'Japanese countryside homestead',
    // 1.0.1: new day picture (adds the waterfall, koi, lily pads and lantern)
    version: '1.0.3', // 1.0.3: clean red from windows/sheds & stray speck, fix left rice paddy cyan; 1.0.2: magenta lapping lines (mask-lines), needs RWall 0.9.2
    sources: {
      ...Object.fromEntries(SLOTS.map((s) => [s, home('Pictures', 'Japanese-countryside-homestead', `${s}.png`)])),
      mask: home('Pictures', 'Japanese-countryside-homestead', 'mask-lines.png'),
    },
  },
  {
    // 1672x941 PNGs from scene idea #102. The mask's cyan (it marked the billboards as waterfalls)
    // was painted black; mask-original.png in the folder is the AI's own.
    // 1.0.1: the mask's water redrawn from the Day picture (the AI's was speckled, missed the
    // shaded water and marked a bit of dock); grey outlines removed.
    // 1.0.2: a second, cleaner AI mask (mask-original-2.png), cyan, outlines and the dock patch
    // under the bridge painted black.
    // 1.0.3: no green (tree sway only suits big trees, these are small pot plants).
    id: 'canal-market-district',
    name: 'Canal market district',
    version: '1.0.5', // 1.0.5: thin magenta shoreline strokes; 1.0.4: magenta lapping lines (mask-lines), needs RWall 0.9.2
    sources: {
      ...Object.fromEntries(SLOTS.map((s) => [s, home('Pictures', 'Canal market district', `${s}.png`)])),
      mask: home('Pictures', 'Canal market district', 'mask-lines.png'),
    },
  },
  {
    // 2000x1116 PNGs from the owner. Mask (mask-original.webp, 1376x768) cleaned and scaled up:
    // green kept only on the big palms, the bubbles and the front grass painted black, the lagoon
    // below the right-hand falls made water instead of waterfall.
    // 1.0.1: same pictures; 1.0.0's download address got a cached 404 at Cloudflare (4 h).
    id: 'bubble-lagoon-city',
    name: 'Bubble lagoon city',
    version: '1.0.3', // 1.0.3: thin magenta shoreline strokes; 1.0.2: magenta lapping lines (mask-lines), needs RWall 0.9.2
    sources: {
      ...Object.fromEntries(SLOTS.map((s) => [s, home('Pictures', 'Bubble lagoon city', `${s}.png`)])),
      mask: home('Pictures', 'Bubble lagoon city', 'mask-lines.png'),
    },
  },
]

// ---------------------------------------------------------------- ffmpeg

function findTool(name) {
  const env = process.env[name.toUpperCase()]
  if (env && existsSync(env)) return env
  const winget = home('AppData', 'Local', 'Microsoft', 'WinGet', 'Packages')
  if (existsSync(winget)) {
    for (const pkg of readdirSync(winget).filter((d) => d.startsWith('Gyan.FFmpeg'))) {
      for (const build of readdirSync(path.join(winget, pkg))) {
        const exe = path.join(winget, pkg, build, 'bin', `${name}.exe`)
        if (existsSync(exe)) return exe
      }
    }
  }
  return name // hope it is on PATH
}
const FFMPEG = findTool('ffmpeg')
const FFPROBE = findTool('ffprobe')

function run(exe, args) {
  const r = spawnSync(exe, args, { encoding: 'utf8', maxBuffer: 64 << 20 })
  if (r.error) throw new Error(`${path.basename(exe)}: ${r.error.message}`)
  if (r.status !== 0) throw new Error(`${path.basename(exe)} failed:\n${r.stderr}`)
  return r.stdout
}

function probeSize(file) {
  const out = run(FFPROBE, ['-v', 'error', '-select_streams', 'v:0', '-show_entries', 'stream=width,height', '-of', 'csv=p=0:s=x', file])
  const [w, h] = out.trim().split('x').map(Number)
  if (!w || !h) throw new Error(`could not read the size of ${file}`)
  return { width: w, height: h }
}

function encodeWebp(src, dst, targetWidth, { lossless = false, quality = THUMB_QUALITY } = {}) {
  const codec = lossless
    ? ['-c:v', 'libwebp', '-lossless', '1', '-compression_level', '6']
    : ['-c:v', 'libwebp', '-quality', String(quality)]
  const flags = lossless ? 'neighbor' : 'lanczos'
  run(FFMPEG, [
    '-hide_banner', '-loglevel', 'error', '-y',
    '-i', src,
    '-vf', `scale=${targetWidth}:-2:flags=${flags}`,
    '-frames:v', '1',
    ...codec,
    '-map_metadata', '-1', '-fflags', '+bitexact',
    dst,
  ])
}

// ---------------------------------------------------------------- theme.toml

const q = (s) => JSON.stringify(s) // TOML basic strings accept JSON-escaped ASCII text

function themeToml(t, files) {
  const lines = [
    '# RWall theme pack, see docs/theme-pack-format.md',
    'format = 1',
    '',
    '[theme]',
    `id = ${q(t.id)}`,
    `name = ${q(t.name)}`,
    `author = ${q(AUTHOR)}`,
    `version = ${q(t.version)}`,
    '',
    '[scene]',
  ]
  for (const k of ['day', 'dawn', 'dusk', 'night', 'mask']) if (files[k]) lines.push(`${k} = ${q(files[k])}`)
  if (t.horizon != null) lines.push(`horizon = ${t.horizon}`)
  if (t.pixelRows != null) lines.push(`pixel_rows = ${t.pixelRows}`)
  return lines.join('\n') + '\n'
}

// ---------------------------------------------------------------- main

// `npm run themes -- --only <id>` builds just that theme (summary.json then lists only it)
const onlyAt = process.argv.indexOf('--only')
if (onlyAt > 0) {
  const id = process.argv[onlyAt + 1]
  const keep = THEMES.filter((t) => t.id === id)
  if (!keep.length) throw new Error(`--only: no theme ${id}`)
  THEMES.splice(0, THEMES.length, ...keep)
}

const relHome = (p) => '~/' + path.relative(HOME, p).split(path.sep).join('/')
const relRoot = (p) => path.relative(ROOT, p).split(path.sep).join('/')
const mb = (n) => (n / 1048576).toFixed(2) + ' MB'

// `npm run themes -- --live` only writes the try pages' pictures:
//   public/themes/<id>/live/<slot>.webp   up to 1920 px wide (never upscaled; lossless WebP for mask)
// and leaves the previews, the packs and summary.json alone.
if (process.argv.includes('--live')) {
  for (const t of THEMES) {
    const dir = path.join(ROOT, 'public', 'themes', t.id, 'live')
    mkdirSync(dir, { recursive: true })
    for (const key of [...SLOTS, 'mask']) {
      const src = t.sources[key]
      if (!src) continue
      if (!existsSync(src)) throw new Error(`${t.id}: missing ${relHome(src)}`)
      const dst = path.join(dir, `${key}.webp`)
      const { width } = probeSize(src)
      encodeWebp(src, dst, Math.min(LIVE_WIDTH, width), { lossless: key === 'mask', quality: LIVE_QUALITY })
      const d = probeSize(dst)
      console.log(`${t.id.padEnd(36)} ${key.padEnd(6)} ${d.width}x${d.height} ${(statSync(dst).size / 1024).toFixed(0).padStart(5)} KB`)
    }
  }
  process.exit(0)
}

const releaseDir = path.join(ROOT, 'release', 'themes')
mkdirSync(releaseDir, { recursive: true })

const summary = { generatedBy: 'scripts/build-themes.mjs', thumbWidth: THUMB_WIDTH, thumbQuality: THUMB_QUALITY, themes: [] }

for (const t of THEMES) {
  console.log(`\n== ${t.id}${t.pending ? '  (pending)' : ''}`)
  const missing = Object.entries(t.sources).filter(([, p]) => !existsSync(p))
  if (missing.length) throw new Error(`${t.id}: missing ${missing.map(([, p]) => relHome(p)).join(', ')}`)

  // full pictures and mask: original format, renamed to <slot>.<ext> / mask.<ext>
  const files = {}
  const pictures = {}
  let size = null
  for (const key of [...SLOTS, 'mask']) {
    const src = t.sources[key]
    if (!src) continue
    const ext = path.extname(src).toLowerCase()
    if (key === 'mask' && !['.png', '.jpg', '.jpeg'].includes(ext)) throw new Error(`${t.id}: mask must be a PNG or JPEG`)
    const dims = probeSize(src)
    files[key] = `${key}${ext}`
    pictures[key] = { file: files[key], from: relHome(src), bytes: statSync(src).size, ...dims }
    if (key !== 'mask') {
      if (size && (size.width !== dims.width || size.height !== dims.height))
        console.warn(`  ! ${key} is ${dims.width}x${dims.height}, ${SLOTS[0]}.. are ${size.width}x${size.height}`)
      size ??= dims
    }
    console.log(`  ${files[key].padEnd(10)} ${String(dims.width + 'x' + dims.height).padEnd(10)} ${mb(pictures[key].bytes).padStart(10)}  <- ${relHome(src)}`)
  }

  // thumbnails
  const thumbDir = path.join(ROOT, 'public', 'themes', t.id)
  mkdirSync(thumbDir, { recursive: true })
  const thumbs = {}
  let thumbSize = null
  for (const s of SLOTS) {
    const dst = path.join(thumbDir, `${s}.webp`)
    encodeWebp(t.sources[s], dst, THUMB_WIDTH)
    const dims = probeSize(dst)
    thumbSize ??= dims
    thumbs[s] = { path: `/themes/${t.id}/${s}.webp`, bytes: statSync(dst).size, ...dims }
    console.log(`  thumb ${s.padEnd(5)} ${dims.width}x${dims.height} ${(thumbs[s].bytes / 1024).toFixed(0).padStart(5)} KB  -> ${relRoot(dst)}`)
  }
  if (t.sources.mask) {
    const maskDst = path.join(thumbDir, 'mask.webp')
    encodeWebp(t.sources.mask, maskDst, Math.min(THUMB_WIDTH, pictures.mask.width), { lossless: true })
    const dims = probeSize(maskDst)
    console.log(`  thumb mask  ${dims.width}x${dims.height} ${(statSync(maskDst).size / 1024).toFixed(0).padStart(5)} KB  -> ${relRoot(maskDst)}`)
  }

  // pack
  const toml = themeToml(t, files)
  const entries = [{ name: 'theme.toml', data: Buffer.from(toml, 'utf8') }]
  for (const key of [...SLOTS, 'mask']) if (files[key]) entries.push({ name: files[key], data: readFileSync(t.sources[key]) })
  const packName = `rwall-theme-${t.id}-${t.version}.zip`
  const packPath = path.join(releaseDir, packName)
  rmSync(packPath, { force: true })
  writeZip(packPath, entries)
  const packBytes = statSync(packPath).size
  console.log(`  pack  ${packName}  ${mb(packBytes)} (${packBytes} bytes, ${entries.length} files)`)

  summary.themes.push({
    id: t.id,
    name: t.name,
    version: t.version,
    author: AUTHOR,
    pending: t.pending ?? null,
    hasMask: Boolean(files.mask),
    width: size.width,
    height: size.height,
    file: packName,
    sizeBytes: packBytes,
    packFiles: entries.map((e) => e.name),
    pictures,
    thumbs,
    thumbWidth: thumbSize.width,
    thumbHeight: thumbSize.height,
  })
}

writeFileSync(path.join(releaseDir, 'summary.json'), JSON.stringify(summary, null, 2) + '\n')
console.log(`\nsummary -> ${relRoot(path.join(releaseDir, 'summary.json'))}`)
