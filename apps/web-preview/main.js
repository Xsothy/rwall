// The local test page for rwall-web: picks a theme, drives the time, weather and wind,
// and reports what the browser gave us and how long each start-up step took.
import init, { Preview } from './pkg/rwall_web.js'

const $ = (id) => document.getElementById(id)
const canvas = $('c')
const SLOTS = ['night', 'dawn', 'day', 'dusk', 'mask']
const WEATHERS = ['none', 'clear', 'cloudy', 'rain', 'storm', 'fog', 'snow']

// Retro uses RWall's own full-size pictures; the others are the site's 960 px previews.
const THEMES = [
  { id: 'retro', name: 'Retro (full size, as shipped)', ext: { night: 'jpg', dawn: 'jpg', day: 'jpg', dusk: 'jpg', mask: 'png' } },
  { id: 'japanese-countryside-homestead', name: 'Japanese countryside homestead (960 px)' },
  { id: 'cozy-medieval-countryside-village', name: 'Cozy medieval countryside village (960 px)' },
  { id: 'turquoise-lake-sanctuary', name: 'Turquoise lake sanctuary (960 px)' },
  { id: 'enchanted-forest', name: 'Enchanted forest (960 px, no mask)', noMask: true },
]

let preview = null
let state = { time: 720, weather: 'none', wind: NaN }
let fps = { frames: 0, since: performance.now(), value: 0 }
const own = {}

function sizeCanvas() {
  const r = canvas.getBoundingClientRect()
  const dpr = Math.min(window.devicePixelRatio || 1, 2)
  const w = Math.min(1920, Math.round(r.width * dpr))
  canvas.width = w
  canvas.height = Math.round((w * 9) / 16)
}

async function bytes(url) {
  const r = await fetch(url)
  if (!r.ok) return new Uint8Array()
  return new Uint8Array(await r.arrayBuffer())
}

async function start(files, label) {
  $('msg').hidden = false
  $('msg').textContent = `Loading ${label}…`
  if (preview) {
    preview.free()
    preview = null
  }
  try {
    const p = await Preview.create(canvas, files.night, files.dawn, files.day, files.dusk, files.mask, '')
    preview = p
    applyState()
    $('msg').hidden = true
    $('info').dataset.static = `backend  ${p.backend()}\nstart-up ${p.timings()}`
  } catch (e) {
    $('msg').textContent = `Could not start: ${e.message ?? e}`
    console.error(e)
  }
}

async function loadTheme(t) {
  const files = {}
  await Promise.all(
    SLOTS.map(async (s) => {
      if (s === 'mask' && t.noMask) return (files[s] = new Uint8Array())
      const ext = t.ext?.[s] ?? 'webp'
      files[s] = await bytes(`./themes/${t.id}/${s}.${ext}`)
    }),
  )
  $('themeNote').textContent = files.mask.length ? 'with mask: water and trees move' : 'no mask: nothing sways'
  await start(files, t.name)
}

function applyState() {
  if (!preview) return
  preview.set_time(state.time)
  preview.set_weather(state.weather)
  preview.set_wind(state.wind)
}

function loop(now) {
  if (preview) {
    preview.frame(now)
    fps.frames++
    if (now - fps.since > 1000) {
      fps.value = (fps.frames * 1000) / (now - fps.since)
      fps.frames = 0
      fps.since = now
      $('info').textContent = `${$('info').dataset.static ?? ''}\nnow      ${preview.status()}\nframes   ${fps.value.toFixed(0)} fps at ${canvas.width}×${canvas.height}`
    }
  }
  requestAnimationFrame(loop)
}

function hhmm(m) {
  return `${String(Math.floor(m / 60)).padStart(2, '0')}:${String(m % 60).padStart(2, '0')}`
}

function setTime(m) {
  state.time = m
  $('time').value = m
  $('timeOut').textContent = hhmm(m)
  preview?.set_time(m)
}

// ---- controls
for (const t of THEMES) $('theme').append(new Option(t.name, t.id))
$('theme').onchange = () => loadTheme(THEMES.find((t) => t.id === $('theme').value))
document.querySelectorAll('[data-time]').forEach((b) => (b.onclick = () => setTime(Number(b.dataset.time))))
$('time').oninput = () => setTime(Number($('time').value))
for (const w of WEATHERS) {
  const b = document.createElement('button')
  b.textContent = w === 'none' ? 'Config only' : w[0].toUpperCase() + w.slice(1)
  b.setAttribute('aria-pressed', String(w === state.weather))
  b.onclick = () => {
    state.weather = w
    document.querySelectorAll('#weather button').forEach((x) => x.setAttribute('aria-pressed', String(x === b)))
    try {
      preview?.set_weather(w)
    } catch (e) {
      console.error(e)
    }
  }
  $('weather').append(b)
}
$('windAuto').onclick = () => {
  state.wind = NaN
  $('windAuto').setAttribute('aria-pressed', 'true')
  $('windOut').textContent = 'auto'
  preview?.set_wind(NaN)
}
$('wind').oninput = () => {
  state.wind = Number($('wind').value)
  $('windAuto').setAttribute('aria-pressed', 'false')
  $('windOut').textContent = state.wind.toFixed(2)
  preview?.set_wind(state.wind)
}
document.querySelectorAll('input[type=file]').forEach((i) => {
  i.onchange = async () => {
    const f = i.files?.[0]
    own[i.dataset.slot] = f ? new Uint8Array(await f.arrayBuffer()) : undefined
  }
})
$('useOwn').onclick = () => {
  if (!own.day && !own.night && !own.dawn && !own.dusk) return alert('Pick at least one picture first.')
  const files = Object.fromEntries(SLOTS.map((s) => [s, own[s] ?? new Uint8Array()]))
  $('themeNote').textContent = 'your pictures (they stay on this computer)'
  start(files, 'your pictures')
}

await init()
sizeCanvas()
await loadTheme(THEMES[0])
requestAnimationFrame(loop)
