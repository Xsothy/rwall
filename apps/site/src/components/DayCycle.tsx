import { useState } from 'react'
import { formatClock, pictureWeights, SLOTS } from '../lib/dayCycle'

const LABEL: Record<(typeof SLOTS)[number], string> = { night: 'Night', dawn: 'Dawn', day: 'Day', dusk: 'Dusk' }
const PRESETS = [
  { slot: 'night' as const, label: 'Night', minute: 1320 },
  { slot: 'dawn' as const, label: 'Dawn', minute: 360 },
  { slot: 'day' as const, label: 'Day', minute: 720 },
  { slot: 'dusk' as const, label: 'Dusk', minute: 1080 },
]

/**
 * A 24 h slider over the Retro theme's four pictures, blended with RWall's own weights
 * (sunrise 06:00, sunset 18:00, ~1 h fades, no weather).
 */
export function DayCycle({ headingLevel = 2 }: { headingLevel?: 2 | 3 | 4 } = {}) {
  const H = `h${headingLevel}` as 'h2' | 'h3' | 'h4'
  const id = 'rwall-daycycle'
  const [minute, setMinute] = useState(17 * 60 + 40)
  const [broken, setBroken] = useState(false)
  const w = pictureWeights(minute)
  // At most two pictures have weight: draw the first fully and fade the second over it,
  // which gives exactly a * (1 - wb) + b * wb, like the engine's mix.
  const live = SLOTS.map((_, i) => i).filter((i) => w[i] > 0)
  const base = live[0]
  const top = live[1]
  const opacity = (i: number) => (i === base ? 1 : i === top ? w[i] : 0)
  const shown = SLOTS.map((s, i) => ({ s, w: w[i] }))
    .filter((x) => x.w > 0.005)
    .map((x) => `${LABEL[x.s]} ${Math.round(x.w * 100)} %`)
    .join(' · ')

  return (
    <section className="daycycle card" aria-labelledby={`${id}-h`}>
      <div className="daycycle-head">
        <H id={`${id}-h`} className="daycycle-title">
          Slide through a day
        </H>
        <div className="seg daycycle-presets" role="group" aria-label="Jump to time of day">
          {PRESETS.map((p) => (
            <button
              key={p.slot}
              type="button"
              aria-pressed={Math.abs(minute - p.minute) <= 15}
              onClick={() => setMinute(p.minute)}
            >
              <i className={`swatch ${p.slot}`} aria-hidden="true" />
              {p.label}
            </button>
          ))}
        </div>
      </div>
      <div className="daycycle-stage" aria-hidden={broken ? undefined : true}>
        {broken ? (
          <div className="media-missing" role="img" aria-label="Retro theme pictures">
            <span>Theme previews not available yet</span>
          </div>
        ) : (
          SLOTS.map((s, i) => (
            <img
              key={s}
              src={`/themes/retro/${s}.webp`}
              alt=""
              loading="lazy"
              decoding="async"
              style={{ opacity: opacity(i), zIndex: i === top ? 2 : i === base ? 1 : 0 }}
              onError={() => setBroken(true)}
            />
          ))
        )}
        <output className="daycycle-time mono-num" htmlFor={`${id}-r`}>
          {formatClock(minute)}
        </output>
      </div>
      <div className="daycycle-ctl">
        <label htmlFor={`${id}-r`}>Time of day</label>
        <input
          id={`${id}-r`}
          className="sky-range"
          type="range"
          min={0}
          max={1439}
          step={5}
          value={minute}
          aria-valuetext={`${formatClock(minute)}: ${shown}`}
          onChange={(e) => setMinute(Number(e.currentTarget.value))}
        />
        <div className="ticks mono-num" aria-hidden="true">
          <span>00:00</span>
          <span>06:00</span>
          <span>12:00</span>
          <span>18:00</span>
          <span>24:00</span>
        </div>
        <p className="daycycle-mix">
          <b className="mono-num">{formatClock(minute)}</b> {shown}
        </p>
      </div>
      <p className="note">
        An illustration of the blend, using the Retro theme's four pictures and RWall's default timing: sunrise at
        06:00, sunset at 18:00, dawn and dusk each held for an hour, with fades of about an hour around them. RWall
        follows the real sunrise and sunset; its colour grade and the weather on top are left out here.
      </p>
    </section>
  )
}
