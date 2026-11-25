import { useCallback, useEffect, useRef, useState } from 'react'
import type { Theme } from '../content/types'
import { track } from '../lib/track'

/**
 * One theme, live: RWall's own engine (rwall-core, built to WebAssembly in the rwall repo's
 * crates/web) drawing it in a canvas, with a small panel on top like the desktop's weather
 * widget: the 24 h timeline, Fast and Auto, the weather looks, and – to shrink it to a pill.
 * It runs on the visitor's computer. The page is /themes/<id>/try, reached from "Try it" on
 * a theme card, so it starts at once and only ever shows that theme.
 *
 * The engine is built from crates/web by scripts/build-wasm.mjs into src/preview/ before every
 * dev or build run. Vite puts it in /assets with a content hash, and it only downloads when a
 * try page starts.
 */
import type { Preview } from '../preview/rwall_web'
import wasmUrl from '../preview/rwall_web_bg.wasm?url'

const SLOTS = ['night', 'dawn', 'day', 'dusk', 'mask'] as const
type SlotKey = (typeof SLOTS)[number]
/** sunrise and sunset without live weather, as the engine uses them (crates/web) */
const RISE = 360
const SET = 1080
/** the widget's weather chips: the first is the look from the config ("Live" on the desktop) */
const WEATHERS = [
  { id: 'none', icon: 'Default', label: 'Default look' },
  { id: 'clear', icon: '☀', label: 'Clear' },
  { id: 'cloudy', icon: '☁', label: 'Cloudy' },
  { id: 'rain', icon: '☂', label: 'Rain' },
  { id: 'storm', icon: '⛈', label: 'Storm' },
  { id: 'fog', icon: '≡', label: 'Fog' },
  { id: 'snow', icon: '❄', label: 'Snow' },
]
/** Fast steps through these, like the desktop widget: a day in 4 min, a day in 1 min, off */
const LAPSES = [360, 1440, 0]

let modulePromise: Promise<typeof Preview> | null = null
function loadModule(): Promise<typeof Preview> {
  modulePromise ??= (async () => {
    const m = await import('../preview/rwall_web')
    await m.default({ module_or_path: wasmUrl })
    return m.Preview
  })()
  modulePromise.catch(() => (modulePromise = null))
  return modulePromise
}

async function fetchBytes(url: string | null) {
  if (!url) return new Uint8Array()
  const r = await fetch(url)
  return r.ok ? new Uint8Array(await r.arrayBuffer()) : new Uint8Array()
}

function hhmm(m: number) {
  const t = Math.floor(m) % 1440
  return `${String(Math.floor(t / 60)).padStart(2, '0')}:${String(t % 60).padStart(2, '0')}`
}

function clockNow() {
  const d = new Date()
  return d.getHours() * 60 + d.getMinutes() + d.getSeconds() / 60
}

export function LivePreview({ theme: t }: { theme: Theme }) {
  const stage = useRef<HTMLDivElement>(null)
  const canvas = useRef<HTMLCanvasElement>(null)
  const preview = useRef<Preview | null>(null)
  // what the engine is showing; the loop moves `time` for Auto and Fast
  const ctl = useRef({ time: 720, live: false, lapse: 0, weather: 'none', wind: Number.NaN })
  const [status, setStatus] = useState<'loading' | 'running' | 'error'>('loading')
  const [error, setError] = useState('')
  const [time, setTime] = useState(720)
  const [live, setLive] = useState(false)
  const [lapse, setLapse] = useState(0)
  const [weather, setWeather] = useState('none')
  const [wind, setWind] = useState<number | null>(null)
  const [open, setOpen] = useState(true)
  const [full, setFull] = useState(false)
  const visible = useRef(true)
  const tried = useRef(false)

  const start = useCallback(async () => {
    const c = canvas.current
    if (!c) return
    setStatus('loading')
    setError('')
    try {
      // sharp but light: the shown size × screen density, at most 1920 wide
      const r = c.getBoundingClientRect()
      const w = Math.min(1920, Math.max(320, Math.round(r.width * Math.min(window.devicePixelRatio || 1, 2))))
      // drawn big: the full pictures (up to 1920 wide, public/themes/<id>/live, `npm run themes -- --live`);
      // small (a phone): the 960 px previews the theme cards use, already sharp enough there
      const big = w > 1000
      const url = (s: SlotKey) =>
        s === 'mask' && !t.hasMask ? null : big ? `/themes/${t.id}/live/${s}.webp` : s === 'mask' ? `/themes/${t.id}/mask.webp` : t.thumbs[s]
      const [mod, ...files] = await Promise.all([loadModule(), ...SLOTS.map((s) => fetchBytes(url(s)))])
      const [night, dawn, day, dusk, mask] = files as Uint8Array[]
      c.width = w
      c.height = Math.round((w * 9) / 16)
      preview.current?.free()
      const p = await (mod as typeof Preview).create(c, night, dawn, day, dusk, mask, '')
      preview.current = p
      p.set_time(ctl.current.time)
      p.set_weather(ctl.current.weather)
      p.set_wind(ctl.current.wind)
      setStatus('running')
      // theme_try: once per page view, and only when it really draws (not when the browser can't)
      if (!tried.current) {
        tried.current = true
        track({ type: 'theme_try', target: t.id })
      }
    } catch (e) {
      setStatus('error')
      setError(e instanceof Error ? e.message : String(e))
    }
  }, [t])

  // start at once; each frame: move the clock (Auto, Fast), then draw while on screen
  useEffect(() => {
    void start()
    let raf = 0
    let last = 0
    let shown = 0
    const loop = (now: number) => {
      const dt = last ? Math.min(0.1, (now - last) / 1000) : 0
      last = now
      const c = ctl.current
      if (c.lapse > 0) c.time = (c.time + (dt * c.lapse) / 60) % 1440
      else if (c.live) c.time = clockNow()
      if (c.lapse > 0 || c.live) {
        preview.current?.set_time(c.time)
        if (now - shown > 250) {
          shown = now
          setTime(c.time)
        }
      }
      if (visible.current) preview.current?.frame(now)
      raf = requestAnimationFrame(loop)
    }
    raf = requestAnimationFrame(loop)
    const el = canvas.current
    const io = el && typeof IntersectionObserver !== 'undefined' ? new IntersectionObserver(([e]) => (visible.current = e.isIntersecting)) : null
    if (el && io) io.observe(el)
    const onFull = () => setFull(document.fullscreenElement === stage.current)
    document.addEventListener('fullscreenchange', onFull)
    return () => {
      cancelAnimationFrame(raf)
      io?.disconnect()
      document.removeEventListener('fullscreenchange', onFull)
      preview.current?.free()
      preview.current = null
    }
  }, [start])

  /** a time picked by hand: leaves Auto and Fast, like the desktop's timeline */
  const pickTime = (m: number) => {
    Object.assign(ctl.current, { time: m, live: false, lapse: 0 })
    setTime(m)
    setLive(false)
    setLapse(0)
    preview.current?.set_time(m)
  }
  const pickAuto = () => {
    const m = clockNow()
    Object.assign(ctl.current, { time: m, live: true, lapse: 0 })
    setLive(true)
    setLapse(0)
    setTime(m)
    preview.current?.set_time(m)
  }
  const pickFast = () => {
    const next = LAPSES[(LAPSES.indexOf(ctl.current.lapse) + 1) % LAPSES.length]
    Object.assign(ctl.current, { lapse: next, live: false })
    setLapse(next)
    setLive(false)
  }
  const pickWeather = (w: string) => {
    ctl.current.weather = w
    setWeather(w)
    preview.current?.set_weather(w)
  }
  const pickWind = (w: number | null) => {
    ctl.current.wind = w ?? Number.NaN
    setWind(w)
    preview.current?.set_wind(w ?? Number.NaN)
  }
  const toggleFull = () => {
    const el = stage.current
    if (!el) return
    if (document.fullscreenElement) void document.exitFullscreen()
    else void el.requestFullscreen?.().catch(() => {})
  }

  const look = WEATHERS.find((w) => w.id === weather) ?? WEATHERS[0]
  const isDay = time >= RISE && time < SET
  const pillIcon = weather === 'none' ? (isDay ? '☀' : '☾') : look.icon

  return (
    // the stage holds the picture and the panel, so full screen takes both. The panel sits on the
    // picture like the desktop widget; on a phone it goes under the picture (except in full screen).
    <div ref={stage} className={full ? 'live-stage is-full' : 'live-stage'}>
      <div className="live-view" style={{ backgroundImage: `url(${t.thumbs.day})` }}>
        <canvas ref={canvas} width={1280} height={720} aria-label={`${t.name}, live, drawn by RWall's engine`} />

        {status !== 'running' ? (
          <div className="live-cover">
            {status === 'loading' ? (
              <span className="live-busy">Starting RWall… (about 1.3 MB, once)</span>
            ) : (
              <>
                <span className="live-error">
                  This browser couldn't start it ({error}). It needs WebGPU or WebGL2: try a recent Chrome, Edge, Firefox or
                  Safari.
                </span>
                <button type="button" className="btn" onClick={() => void start()}>
                  Try again
                </button>
              </>
            )}
          </div>
        ) : null}

        {open ? null : (
          <button type="button" className="rw-pill" onClick={() => setOpen(true)} aria-label="Open the panel">
            <span aria-hidden="true">{pillIcon}</span>
            <b>{hhmm(time)}</b>
          </button>
        )}

        <button type="button" className="rw-full" onClick={toggleFull} aria-label={full ? 'Leave full screen' : 'Full screen'} title={full ? 'Leave full screen' : 'Full screen'}>
          <svg viewBox="0 0 24 24" aria-hidden="true">
            {full ? <path d="M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5" /> : <path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5" />}
          </svg>
        </button>
      </div>

      {open ? (
        <section className="rw-widget" aria-label="Preview controls">
          <button type="button" className="rw-collapse" onClick={() => setOpen(false)} aria-label="Shrink the panel" title="Shrink">
            <span aria-hidden="true" />
          </button>
          <div className="rw-head">
            <span className="rw-icon" aria-hidden="true">
              {pillIcon}
            </span>
            <span className="rw-title">
              <b>{t.name}</b>
              <small>{weather === 'none' ? 'Default look' : look.label} · preview</small>
            </span>
          </div>

          <div className="rw-row">
            <span className="rw-sun">
              ☀ {hhmm(RISE)} ☾ {hhmm(SET)}
            </span>
            <output className={live ? 'rw-time' : 'rw-time warm'}>{hhmm(time)}</output>
            <button type="button" className={lapse ? 'rw-btn warm on' : 'rw-btn'} aria-pressed={lapse > 0} onClick={pickFast} title="Fast-forward the day">
              {lapse ? `×${lapse}` : 'Fast'}
            </button>
            <button type="button" className={live ? 'rw-btn on' : 'rw-btn'} aria-pressed={live} onClick={pickAuto} title="Your clock's time">
              Auto
            </button>
          </div>

          <div className="rw-timeline">
            <input
              type="range"
              min={0}
              max={1439}
              step={1}
              value={Math.floor(time) % 1440}
              onChange={(e) => pickTime(Number(e.target.value))}
              aria-label="Time of day"
              aria-valuetext={hhmm(time)}
            />
            <span className="rw-ticks" aria-hidden="true">
              <i>0</i>
              <i>6</i>
              <i>12</i>
              <i>18</i>
              <i>24</i>
            </span>
          </div>

          <div className="rw-chips" role="group" aria-label="Weather">
            {WEATHERS.map((w) => (
              <button
                key={w.id}
                type="button"
                className={w.id === 'none' ? 'rw-chip text' : 'rw-chip'}
                aria-pressed={weather === w.id}
                onClick={() => pickWeather(w.id)}
                title={w.label}
                aria-label={w.label}
              >
                {w.icon}
              </button>
            ))}
          </div>

          <div className="rw-wind">
            <span>Wind</span>
            <input
              type="range"
              min={-2}
              max={2}
              step={0.05}
              value={wind ?? 0.2}
              onChange={(e) => pickWind(Number(e.target.value))}
              aria-label="Wind, from a gale to the left to a gale to the right"
            />
            <button type="button" className={wind === null ? 'rw-btn on' : 'rw-btn'} aria-pressed={wind === null} onClick={() => pickWind(null)}>
              Auto
            </button>
          </div>
        </section>
      ) : null}
    </div>
  )
}
