import { useEffect, useRef, useState } from 'react'
import type { KeyboardEvent, PointerEvent } from 'react'

/**
 * The home page's before/after: the plain Retro picture over RWall's own recording of it in a
 * storm. The plain picture is clipped, so both stay in the same place and nothing reflows.
 *
 * A glowing divider with sparkles drifting off it. With a mouse it follows the pointer; on a
 * touch screen you drag it (vertical swipes still scroll the page). The picture is the slider
 * for the keyboard too (arrows, Home, End). It sweeps once when it first comes into view, to
 * show what it does. Reduced motion: no sweep, no sparkles.
 */
export function PlainLive() {
  const [pos, setPos] = useState(50)
  const stage = useRef<HTMLDivElement>(null)
  const sparks = useRef<HTMLCanvasElement>(null)
  const posRef = useRef(50)
  const touched = useRef(false) // the visitor moved it: no more sweeping
  const speed = useRef(0) // how fast it moves, for more sparkles
  const dragging = useRef(false)

  const move = (p: number) => {
    const v = Math.max(0, Math.min(100, p))
    speed.current = Math.min(1, speed.current + Math.abs(v - posRef.current) / 20)
    posRef.current = v
    setPos(v)
  }
  const fromPointer = (e: PointerEvent) => {
    const r = stage.current!.getBoundingClientRect()
    move(((e.clientX - r.left) / r.width) * 100)
  }

  const lastPointer = useRef({ x: Number.NaN, y: Number.NaN })
  const onPointerMove = (e: PointerEvent) => {
    if (e.pointerType !== 'mouse' && !dragging.current) return
    // the browser also sends a "move" when the picture changes under a still pointer (the sweep,
    // the keys): only real movement counts, or the keys couldn't move it away from the pointer
    if (e.clientX === lastPointer.current.x && e.clientY === lastPointer.current.y) return
    lastPointer.current = { x: e.clientX, y: e.clientY }
    touched.current = true
    fromPointer(e)
  }
  const onPointerDown = (e: PointerEvent) => {
    touched.current = true
    if (e.pointerType === 'mouse') return
    dragging.current = true
    try {
      e.currentTarget.setPointerCapture(e.pointerId) // keep following outside the picture
    } catch {
      /* not capturable: it still follows inside */
    }
    fromPointer(e)
  }
  const onPointerUp = () => (dragging.current = false)
  const onKeyDown = (e: KeyboardEvent) => {
    const step = e.shiftKey ? 20 : 5
    const to = { ArrowLeft: posRef.current - step, ArrowDown: posRef.current - step, ArrowRight: posRef.current + step, ArrowUp: posRef.current + step, Home: 0, End: 100 }[e.key]
    if (to === undefined) return
    e.preventDefault()
    touched.current = true
    move(to)
  }

  // the sparkles, and the sweep the first time it's seen
  useEffect(() => {
    const el = stage.current
    const c = sparks.current
    if (!el || !c || typeof IntersectionObserver === 'undefined') return
    const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches
    const ctx = c.getContext('2d')
    type Spark = { x: number; y: number; vx: number; vy: number; life: number; age: number; r: number }
    const all: Spark[] = []
    let raf = 0
    let last = 0
    let seen = false
    let sweepFrom = 0

    const size = () => {
      const r = c.getBoundingClientRect()
      const d = Math.min(window.devicePixelRatio || 1, 2)
      c.width = Math.round(r.width * d)
      c.height = Math.round(r.height * d)
      ctx?.setTransform(d, 0, 0, d, 0, 0)
    }
    size()
    const ro = new ResizeObserver(size)
    ro.observe(c)

    const frame = (now: number) => {
      const dt = last ? Math.min(0.05, (now - last) / 1000) : 0
      last = now
      // the sweep: 50 → 78 → 22 → 50 over 2.4 s, eased, unless the visitor got there first
      if (sweepFrom && !touched.current && now >= sweepFrom) {
        const t = Math.min(1, (now - sweepFrom) / 2400)
        if (t === 1) sweepFrom = 0
        const eased = t < 0.5 ? 2 * t * t : 1 - (-2 * t + 2) ** 2 / 2
        move(50 + Math.sin(eased * Math.PI * 2) * 28)
      }
      if (ctx && !reduce) {
        const w = c.clientWidth
        const h = c.clientHeight
        const x0 = w / 2
        // new sparks: a few all the time, many more while it moves
        const rate = 18 + speed.current * 220
        speed.current = Math.max(0, speed.current - dt * 2.5)
        for (let n = rate * dt + Math.random(); n >= 1; n--) {
          const side = Math.random() < 0.5 ? -1 : 1
          all.push({ x: x0 + side * Math.random() * 1.5, y: Math.random() * h, vx: side * (8 + Math.random() * 34), vy: (Math.random() - 0.5) * 14, life: 0.5 + Math.random() * 1.2, age: 0, r: 0.5 + Math.random() * 1.1 })
        }
        ctx.clearRect(0, 0, w, h)
        for (let i = all.length - 1; i >= 0; i--) {
          const s = all[i]
          s.age += dt
          if (s.age >= s.life) {
            all.splice(i, 1)
            continue
          }
          s.x += s.vx * dt
          s.y += s.vy * dt
          const a = Math.sin((s.age / s.life) * Math.PI) // fade in and out
          ctx.globalAlpha = a * 0.9
          ctx.fillStyle = s.r > 1.2 ? '#FFE2A8' : '#FFFFFF'
          ctx.beginPath()
          ctx.arc(s.x, s.y, s.r, 0, Math.PI * 2)
          ctx.fill()
        }
        ctx.globalAlpha = 1
      }
      raf = requestAnimationFrame(frame)
    }

    const io = new IntersectionObserver(([e]) => {
      cancelAnimationFrame(raf)
      last = 0
      if (!e.isIntersecting) return
      if (!seen && !reduce && !touched.current) {
        seen = true
        sweepFrom = performance.now() + 500
      }
      raf = requestAnimationFrame(frame)
    }, { threshold: 0.4 })
    io.observe(el)
    return () => {
      cancelAnimationFrame(raf)
      io.disconnect()
      ro.disconnect()
    }
  }, [])

  const shown = Math.round(pos)
  return (
    <figure className="plainlive">
      <div
        ref={stage}
        className="plainlive-stage"
        role="slider"
        tabIndex={0}
        aria-label="Compare the plain picture with the live wallpaper"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={shown}
        aria-valuetext={`${shown}% plain picture`}
        onPointerMove={onPointerMove}
        onPointerDown={onPointerDown}
        onPointerUp={onPointerUp}
        onPointerCancel={onPointerUp}
        onKeyDown={onKeyDown}
      >
        <video
          src="/media/home/retro-storm.mp4"
          poster="/media/home/retro-storm.webp"
          autoPlay
          muted
          loop
          playsInline
          preload="metadata"
          width={1280}
          height={720}
          aria-label="The Retro scene in a storm, rendered live by RWall"
        />
        <img
          src="/media/home/retro-plain-day.webp"
          alt="The same Retro picture, plain"
          width={1280}
          height={720}
          decoding="async"
          draggable={false}
          style={{ clipPath: `inset(0 ${100 - pos}% 0 0)` }}
        />
        <div className="cmp" style={{ left: `${pos}%` }} aria-hidden="true">
          <span className="cmp-glow" />
          <canvas ref={sparks} className="cmp-sparks" />
          <span className="cmp-line" />
          <span className="cmp-handle">
            <svg viewBox="0 0 10 16">
              <circle cx="3" cy="4" r="1.3" />
              <circle cx="7" cy="4" r="1.3" />
              <circle cx="3" cy="8" r="1.3" />
              <circle cx="7" cy="8" r="1.3" />
              <circle cx="3" cy="12" r="1.3" />
              <circle cx="7" cy="12" r="1.3" />
            </svg>
          </span>
        </div>
        <span className="plainlive-tag left" aria-hidden="true">
          Plain picture
        </span>
        <span className="plainlive-tag right" aria-hidden="true">
          Live with RWall · Storm
        </span>
      </div>
      <figcaption>
        <span className="plainlive-legend mono-num">
          <span>Plain</span>
          <span aria-hidden="true">↔</span>
          <b>Live</b>
        </span>
        <span className="plainlive-hint mono-num" aria-hidden="true">
          ← → · {shown}%
        </span>
      </figcaption>
    </figure>
  )
}
