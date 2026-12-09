import { Link } from '@tanstack/react-router'
import { useEffect, useRef, useState } from 'react'
import type { Slot, Theme } from '../content/types'
import { track } from '../lib/track'
import { AddToRwall, AddToRwallNote } from './AddToRwall'
import { DownloadButton } from './DownloadButton'

type View = Slot | 'mask'

const ORDER: { slot: View; label: string }[] = [
  { slot: 'dawn', label: 'Dawn' },
  { slot: 'day', label: 'Day' },
  { slot: 'dusk', label: 'Dusk' },
  { slot: 'night', label: 'Night' },
  { slot: 'mask', label: 'Mask' },
]

export function ThemeCard({ theme: t }: { theme: Theme }) {
  const [slot, setSlot] = useState<View>('day')
  const [broken, setBroken] = useState<Partial<Record<View, boolean>>>({})
  const views = ORDER.filter((o) => o.slot !== 'mask' || t.hasMask)
  const current = ORDER.find((o) => o.slot === slot)!
  const src = slot === 'mask' ? `/themes/${t.id}/mask.webp` : t.thumbs[slot]
  const ref = useRef<HTMLElement>(null)

  // theme_view: the card was at least half on screen for a second (once per page view)
  useEffect(() => {
    const el = ref.current
    if (!el || typeof IntersectionObserver === 'undefined') return
    let timer: ReturnType<typeof setTimeout> | undefined
    const io = new IntersectionObserver(
      ([entry]) => {
        if (entry.isIntersecting) {
          timer = setTimeout(() => {
            track({ type: 'theme_view', target: t.id })
            io.disconnect()
          }, 1000)
        } else clearTimeout(timer)
      },
      { threshold: 0.5 },
    )
    io.observe(el)
    return () => {
      clearTimeout(timer)
      io.disconnect()
    }
  }, [t.id])

  // theme_slot: each time of day counts once per card per page view, so flipping back and forth
  // shows which times people looked at, not how many clicks it took
  const counted = useRef(new Set<View>())
  const pick = (s: View) => {
    if (s === slot) return
    setSlot(s)
    if (counted.current.has(s)) return
    counted.current.add(s)
    track({ type: 'theme_slot', target: t.id, detail: s })
  }

  return (
    <article ref={ref} className="card theme-card spotlight" aria-labelledby={`theme-${t.id}`}>
      <div className="theme-thumb" style={{ aspectRatio: `${t.thumbWidth} / ${t.thumbHeight}` }}>
        {broken[slot] ? (
          <div className="media-missing" role="img" aria-label={`${t.name}, ${current.label} picture`}>
            <span>Preview not available yet</span>
          </div>
        ) : (
          <img
            key={slot}
            src={src}
            alt={slot === 'mask' ? `${t.name}: its mask` : `${t.name} at ${current.label.toLowerCase()}`}
            width={t.thumbWidth}
            height={t.thumbHeight}
            loading="lazy"
            decoding="async"
            onError={() => setBroken((b) => ({ ...b, [slot]: true }))}
          />
        )}
        {slot === 'mask' ? (
          <span className="mask-legend">Red water · magenta wave lines · cyan waterfalls · green trees · blue bushes · black still</span>
        ) : null}
        {t.hasMask ? (
          <span className="theme-live-tag" title="The pack has a mask: water and trees move">
            Animated mask
          </span>
        ) : null}
      </div>
      <div className="seg" role="group" aria-label={`${t.name}: time of day shown`}>
        {views.map((o) => (
          <button key={o.slot} type="button" aria-pressed={slot === o.slot} onClick={() => pick(o.slot)}>
            <i className={`swatch ${o.slot}`} aria-hidden="true" />
            {o.label}
          </button>
        ))}
      </div>
      <div className="theme-body">
        <p className="meta mono-num">
          v{t.version} · {t.width}×{t.height}
          {t.hasMask ? ' · with mask' : ''}
        </p>
        <h3 id={`theme-${t.id}`}>{t.name}</h3>
        {t.blurb ? <p>{t.blurb}</p> : null}
        <div className="theme-actions">
          <AddToRwall kind="theme" id={t.id} file={t.file} />
          <DownloadButton file={t.file} sizeBytes={t.sizeBytes} label="Download pack" />
          <Link to="/themes/$id/try" params={{ id: t.id }} className="btn try-live">
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M8 5v14l11-7z" />
            </svg>
            Try it
          </Link>
        </div>
        <AddToRwallNote />
      </div>
    </article>
  )
}
