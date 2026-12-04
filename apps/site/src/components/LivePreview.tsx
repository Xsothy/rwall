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
/** fallback auto wind matching crates/core weather + config presets */
const AUTO_WIND: Record<string, number> = {
  none: 0.2,
  clear: 0.24,
  cloudy: 0.4,
  rain: -1.4,
  storm: -2.0,
  fog: 0.12,
  snow: 0.48,
}

type FullscreenDocument = Document & {
  webkitFullscreenElement?: Element | null
  webkitExitFullscreen?: () => Promise<void> | void
}
type FullscreenElement = HTMLDivElement & {
  webkitRequestFullscreen?: () => Promise<void> | void
}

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

async function fetchBytes(url: string | null, label: string) {
  if (!url) return new Uint8Array()
  const r = await fetch(url)
  if (!r.ok) throw new Error(`Could not load ${label} (${r.status})`)
  return new Uint8Array(await r.arrayBuffer())
}

function computeCanvasSize(el: HTMLCanvasElement) {
  const r = el.getBoundingClientRect()
  const cssW = r.width >= 1 ? r.width : 1280
  const dpr = Math.min(window.devicePixelRatio || 1, 2)
  const w = Math.min(1920, Math.max(320, Math.round(cssW * dpr)))
  return { w, h: Math.round((w * 9) / 16) }
}

function readEngineWind(p: Preview | null, fallbackWeather: string): number {
  if (p) {
    const withWind = p as Preview & { wind?: () => number }
    if (typeof withWind.wind === 'function') {
      const val = withWind.wind()
      if (Number.isFinite(val)) return val
    }
    try {
      const m = /wind\s+(-?\d+(?:\.\d+)?)/.exec(p.status())
      if (m) {
        const parsed = Number(m[1])
        if (Number.isFinite(parsed)) return parsed
      }
    } catch {
      // ignore status read errors and fall back
    }
  }
  return AUTO_WIND[fallbackWeather] ?? 0.2
}

function hhmm(m: number) {
  const t = Math.floor(m) % 1440
  return `${String(Math.floor(t / 60)).padStart(2, '0')}:${String(t % 60).padStart(2, '0')}`
}

function clockNow() {
  const d = new Date()
  return d.getHours() * 60 + d.getMinutes() + d.getSeconds() / 60
}

function errMsg(e: unknown) {
  return e instanceof Error ? e.message : String(e)
}

export function LivePreview({ theme: t }: { theme: Theme }) {
  const stage = useRef<HTMLDivElement>(null)
  const canvas = useRef<HTMLCanvasElement>(null)
  const preview = useRef<Preview | null>(null)
  const runId = useRef(0)
  // what the engine is showing; the loop moves `time` for Auto and Fast
  const ctl = useRef({ time: 720, live: false, lapse: 0, weather: 'none', wind: Number.NaN, windGusts: true })
  const [status, setStatus] = useState<'loading' | 'running' | 'error'>('loading')
  const [error, setError] = useState('')
  const [time, setTime] = useState(720)
  const [live, setLive] = useState(false)
  const [lapse, setLapse] = useState(0)
  const [weather, setWeather] = useState('none')
  const [wind, setWind] = useState<number | null>(null)
  const [windGusts, setWindGusts] = useState(true)
  const [autoWind, setAutoWind] = useState(0.2)
  const [open, setOpen] = useState(true)
  const [full, setFull] = useState(false)
  const [canFull, setCanFull] = useState(false)
  const visible = useRef(true)
  const hidden = useRef(typeof document !== 'undefined' ? document.hidden : false)
  const tried = useRef(false)
  const pillBtn = useRef<HTMLButtonElement>(null)
  const collapseBtn = useRef<HTMLButtonElement>(null)
  const toggledByUser = useRef(false)

  const failEngine = useCallback((msg: string) => {
    runId.current += 1
    try {
      preview.current?.free()
    } catch {
      // ignore double-free or poisoned state
    }
    preview.current = null
    setStatus('error')
    setError(msg)
  }, [])

  const syncSize = useCallback(() => {
    const c = canvas.current
    if (!c) return
    const { w, h } = computeCanvasSize(c)
    if (c.width === w && c.height === h) return
    c.width = w
    c.height = h
    try {
      preview.current?.resize(w, h)
    } catch (e) {
      failEngine(errMsg(e))
    }
  }, [failEngine])

  const start = useCallback(async () => {
    const c = canvas.current
    if (!c) return
    const id = ++runId.current
    try {
      preview.current?.free()
    } catch {
      // ignore errors freeing a previous engine
    }
    preview.current = null
    setStatus('loading')
    setError('')
    try {
      const url = (s: SlotKey) => (s === 'mask' && !t.hasMask ? null : `/themes/${t.id}/live/${s}.webp`)
      const [mod, ...files] = await Promise.all([loadModule(), ...SLOTS.map((s) => fetchBytes(url(s), s))])
      if (runId.current !== id) return
      const [night, dawn, day, dusk, mask] = files as Uint8Array[]
      const { w, h } = computeCanvasSize(c)
      c.width = w
      c.height = h
      const p = await (mod as typeof Preview).create(c, night, dawn, day, dusk, mask, '')
      if (runId.current !== id) {
        try {
          p.free()
        } catch {
          // ignore
        }
        return
      }
      preview.current = p
      p.set_time(ctl.current.time)
      p.set_weather(ctl.current.weather)
      p.set_wind(ctl.current.wind)
      p.set_wind_gusts(ctl.current.windGusts)
      setAutoWind(readEngineWind(p, ctl.current.weather))
      setStatus('running')
      // theme_try: once per page view, and only when it really draws (not when the browser can't)
      if (!tried.current) {
        tried.current = true
        track({ type: 'theme_try', target: t.id })
      }
    } catch (e) {
      if (runId.current !== id) return
      failEngine(errMsg(e))
    }
  }, [failEngine, t])

  // start at once; each frame: move the clock (Auto, Fast), then draw while visible and tab active
  useEffect(() => {
    void start()
    let raf = 0
    let last = 0
    let shown = 0
    let disposed = false

    const loop = (now: number) => {
      raf = 0
      if (disposed || !visible.current || hidden.current) {
        last = 0
        return
      }
      const dt = last ? Math.min(0.1, (now - last) / 1000) : 0
      last = now
      const c = ctl.current
      const prevTime = c.time
      if (c.lapse > 0) c.time = (c.time + (dt * c.lapse) / 60) % 1440
      else if (c.live) c.time = clockNow()
      if (c.lapse > 0 || c.live) {
        try {
          preview.current?.set_time(c.time)
        } catch (e) {
          failEngine(errMsg(e))
          return
        }
        const wasDay = prevTime >= RISE && prevTime < SET
        const isNowDay = c.time >= RISE && c.time < SET
        if (wasDay !== isNowDay && c.weather !== 'none') {
          setAutoWind(readEngineWind(preview.current, c.weather))
        }
        if (now - shown > 250) {
          shown = now
          setTime(c.time)
        }
      }
      try {
        preview.current?.frame(now)
      } catch (e) {
        failEngine(errMsg(e))
        return
      }
      raf = requestAnimationFrame(loop)
    }

    const scheduleLoop = () => {
      if (!disposed && !raf && visible.current && !hidden.current) {
        raf = requestAnimationFrame(loop)
      }
    }

    scheduleLoop()

    const el = canvas.current
    const st = stage.current as FullscreenElement | null
    setCanFull(Boolean(st && (st.requestFullscreen || st.webkitRequestFullscreen)))

    const io =
      el && typeof IntersectionObserver !== 'undefined'
        ? new IntersectionObserver(([e]) => {
            visible.current = e.isIntersecting
            if (e.isIntersecting) {
              last = 0
              scheduleLoop()
            }
          })
        : null
    if (el && io) io.observe(el)

    const ro = st && typeof ResizeObserver !== 'undefined' ? new ResizeObserver(() => syncSize()) : null
    if (st && ro) ro.observe(st)

    const onVisibility = () => {
      hidden.current = document.hidden
      if (!document.hidden) {
        last = 0
        scheduleLoop()
      }
    }
    const onResize = () => syncSize()
    const onFull = () => {
      const doc = document as FullscreenDocument
      const current = doc.fullscreenElement ?? doc.webkitFullscreenElement ?? null
      setFull(current === stage.current)
      syncSize()
    }
    const onContextLost = (e: Event) => {
      e.preventDefault()
      failEngine('Graphics context was lost')
    }

    document.addEventListener('visibilitychange', onVisibility)
    window.addEventListener('resize', onResize)
    document.addEventListener('fullscreenchange', onFull)
    document.addEventListener('webkitfullscreenchange', onFull)
    el?.addEventListener('webglcontextlost', onContextLost)

    return () => {
      disposed = true
      runId.current += 1
      cancelAnimationFrame(raf)
      io?.disconnect()
      ro?.disconnect()
      document.removeEventListener('visibilitychange', onVisibility)
      window.removeEventListener('resize', onResize)
      document.removeEventListener('fullscreenchange', onFull)
      document.removeEventListener('webkitfullscreenchange', onFull)
      el?.removeEventListener('webglcontextlost', onContextLost)
      try {
        preview.current?.free()
      } catch {
        // ignore
      }
      preview.current = null
    }
  }, [failEngine, start, syncSize])

  useEffect(() => {
    if (!toggledByUser.current) return
    toggledByUser.current = false
    const frame = requestAnimationFrame(() => (open ? collapseBtn.current : pillBtn.current)?.focus())
    return () => cancelAnimationFrame(frame)
  }, [open])

  /** a time picked by hand: leaves Auto and Fast, like the desktop's timeline */
  const pickTime = (m: number) => {
    const prevTime = ctl.current.time
    Object.assign(ctl.current, { time: m, live: false, lapse: 0 })
    setTime(m)
    setLive(false)
    setLapse(0)
    try {
      preview.current?.set_time(m)
    } catch (e) {
      failEngine(errMsg(e))
      return
    }
    const wasDay = prevTime >= RISE && prevTime < SET
    const isNowDay = m >= RISE && m < SET
    if (wasDay !== isNowDay && ctl.current.weather !== 'none') {
      setAutoWind(readEngineWind(preview.current, ctl.current.weather))
    }
  }
  const pickAuto = () => {
    const prevTime = ctl.current.time
    const m = clockNow()
    Object.assign(ctl.current, { time: m, live: true, lapse: 0 })
    setLive(true)
    setLapse(0)
    setTime(m)
    try {
      preview.current?.set_time(m)
    } catch (e) {
      failEngine(errMsg(e))
      return
    }
    const wasDay = prevTime >= RISE && prevTime < SET
    const isNowDay = m >= RISE && m < SET
    if (wasDay !== isNowDay && ctl.current.weather !== 'none') {
      setAutoWind(readEngineWind(preview.current, ctl.current.weather))
    }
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
    try {
      preview.current?.set_weather(w)
    } catch (e) {
      failEngine(errMsg(e))
      return
    }
    setAutoWind(readEngineWind(preview.current, w))
  }
  const pickWind = (w: number | null) => {
    ctl.current.wind = w ?? Number.NaN
    setWind(w)
    try {
      preview.current?.set_wind(w ?? Number.NaN)
    } catch (e) {
      failEngine(errMsg(e))
      return
    }
    if (w === null) {
      setAutoWind(readEngineWind(preview.current, ctl.current.weather))
    }
  }
  const toggleWindGusts = () => {
    const next = !ctl.current.windGusts
    ctl.current.windGusts = next
    setWindGusts(next)
    try {
      preview.current?.set_wind_gusts(next)
    } catch (e) {
      failEngine(errMsg(e))
    }
  }
  const toggleFull = () => {
    const el = stage.current as FullscreenElement | null
    const doc = document as FullscreenDocument
    if (!el) return
    const active = doc.fullscreenElement ?? doc.webkitFullscreenElement
    if (active) {
      if (doc.exitFullscreen) void doc.exitFullscreen().catch(() => {})
      else void doc.webkitExitFullscreen?.()
    } else if (el.requestFullscreen) {
      void el.requestFullscreen().catch(() => {})
    } else {
      void el.webkitRequestFullscreen?.()
    }
  }

  const look = WEATHERS.find((w) => w.id === weather) ?? WEATHERS[0]
  const isDay = time >= RISE && time < SET
  const pillIcon = weather === 'none' ? (isDay ? '☀' : '☾') : look.icon
  const sliderWind = wind ?? autoWind

  return (
    // the stage holds the picture and the panel, so full screen takes both. The panel sits on the
    // picture like the desktop widget; on a phone it goes under the picture (except in full screen).
    <div ref={stage} className={full ? 'live-stage is-full' : 'live-stage'}>
      <div className="live-view" style={!full && status !== 'running' ? { backgroundImage: `url(${t.thumbs.day})` } : undefined}>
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
          <button
            ref={pillBtn}
            type="button"
            className="rw-pill"
            onClick={() => {
              toggledByUser.current = true
              setOpen(true)
            }}
            aria-label="Open the panel"
          >
            <span aria-hidden="true">{pillIcon}</span>
            <b>{hhmm(time)}</b>
          </button>
        )}

        {canFull ? (
          <button
            type="button"
            className="rw-full"
            onClick={toggleFull}
            aria-label={full ? 'Leave full screen' : 'Full screen'}
            title={full ? 'Leave full screen' : 'Full screen'}
          >
            <svg viewBox="0 0 24 24" aria-hidden="true">
              {full ? <path d="M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5" /> : <path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5" />}
            </svg>
          </button>
        ) : null}
      </div>

      {open ? (
        <section className="rw-widget" aria-label="Preview controls">
          <button
            ref={collapseBtn}
            type="button"
            className="rw-collapse"
            onClick={() => {
              toggledByUser.current = true
              setOpen(false)
            }}
            aria-label="Shrink the panel"
            title="Shrink"
          >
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
              value={sliderWind}
              onChange={(e) => pickWind(Number(e.target.value))}
              aria-label="Wind, from a gale to the left to a gale to the right"
              aria-valuetext={`${sliderWind.toFixed(2)}${wind === null ? ' (auto)' : ''}`}
            />
            <button type="button" className={wind === null ? 'rw-btn on' : 'rw-btn'} aria-pressed={wind === null} onClick={() => pickWind(null)}>
              Auto
            </button>
            <button
              type="button"
              className={windGusts ? 'rw-btn on' : 'rw-btn'}
              aria-pressed={windGusts}
              onClick={toggleWindGusts}
              title="Toggle curling wind gust ribbons"
            >
              Gusts
            </button>
          </div>
        </section>
      ) : null}
    </div>
  )
}
