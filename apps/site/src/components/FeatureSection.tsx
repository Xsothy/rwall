import { Link } from '@tanstack/react-router'
import { shipped as releases } from '../content/releases'
import { sources } from '../content/sources'
import type { Feature } from '../content/types'
import { DayCycle } from './DayCycle'
import { Heading } from './Heading'
import { Media } from './Media'
import { SectionLink } from './SectionLink'
import { SourceLink } from './SourceLink'
import { StepList } from './StepList'

const FEATURE_ICONS: Record<string, string> = {
  'living-nature': 'M12 3c-3 4-6 7.5-6 11a6 6 0 0 0 12 0c0-3.5-3-7-6-11Zm0 8v9',
  'day-cycle': 'M12 4v2M4.9 6.9l1.4 1.4M2 14h20M17.7 8.3l1.4-1.4M7 14a5 5 0 0 1 10 0',
  'rain-rings': 'M12 3.5c-2 3-4 5.2-4 7a4 4 0 0 0 8 0c0-1.8-2-4-4-7ZM5 18c2 1.8 12 1.8 14 0',
  'live-weather': 'M7 17a4 4 0 0 1-.4-8A5.5 5.5 0 0 1 17 8.2a3.5 3.5 0 0 1 .5 6.8M11 15l-1.5 4M15 15l-1.5 4',
  'weather-widget': 'M4 5h16v14H4zM8 10h8M8 14h5',
  piano: 'M3 5h18v14H3zM8 5v9M12 5v9M16 5v9M8 14v5M12 14v5M16 14v5',
  widgets: 'M3 3h8v8H3zM13 3h8v8h-8zM3 13h8v8H3zM17 13v8M13 17h8',
  'settings-app': 'M4 7h10M18 7h2M4 17h4M12 17h8M14 7a2 2 0 1 0 4 0 2 2 0 1 0-4 0M8 17a2 2 0 1 0 4 0 2 2 0 1 0-4 0',
}

export function featureIconPath(slug: string): string {
  return FEATURE_ICONS[slug] ?? 'M12 3l9 4.5v9L12 21l-9-4.5v-9L12 3Z'
}

const MASK_CHANNELS = [
  { label: 'Water', role: 'Ripples', color: '#e04848' },
  { label: 'Falls', role: 'Flow', color: '#2dc5c5' },
  { label: 'Trees', role: 'Clump sway', color: '#39b859' },
  { label: 'Bushes', role: 'Soft sway', color: '#3f76e6' },
] as const

const FPS_SCALE = [
  { fps: '15 fps', gpu: '3.4%', pct: 34 },
  { fps: '20 fps', gpu: '4.6%', pct: 46 },
  { fps: '30 fps', gpu: '6.9%', pct: 69 },
] as const

/** One feature on the features page (/features#<slug>): media, icon header, visual spec strip, and folded walkthrough. */
export function FeatureSection({ feature: f }: { feature: Feature }) {
  const used = (f.sourceIds ?? []).map((id) => sources.find((s) => s.id === id)).filter((s) => !!s)
  const sinceHasPage = !!f.since && releases.some((r) => r.version === f.since)

  return (
    <article className="feature-block spotlight reveal" aria-labelledby={f.slug}>
      <div className="feature-top">
        <div className="feature-visual">
          {f.interactive === 'day-cycle' ? <DayCycle headingLevel={4} /> : <Media media={f.cover} className="feature-cover" />}
        </div>
        <div className="feature-text">
          <div className="feature-id-row">
            <span className="icon-well" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <path d={featureIconPath(f.slug)} />
              </svg>
            </span>
            <div>
              {f.since ? (
                <p className="kicker-meta mono-num">
                  {sinceHasPage ? (
                    <Link to="/releases/$version" params={{ version: f.since }}>
                      v{f.since}+
                    </Link>
                  ) : (
                    `v${f.since}+`
                  )}
                </p>
              ) : null}
              <Heading level={3} id={f.slug}>
                {f.title}
              </Heading>
            </div>
          </div>

          <p className="feature-summary">{f.summary}</p>

          {f.slug === 'living-nature' ? (
            <div className="feat-diagram-strip" aria-label="Mask color channels">
              {MASK_CHANNELS.map((ch) => (
                <div key={ch.label} className="feat-ch-node">
                  <i style={{ background: ch.color }} aria-hidden="true" />
                  <div>
                    <b>{ch.label}</b>
                    <small>{ch.role}</small>
                  </div>
                </div>
              ))}
            </div>
          ) : null}

          {f.slug === 'settings-app' ? (
            <div className="fps-mini-chart" aria-label="GPU usage by frame rate setting">
              {FPS_SCALE.map((row) => (
                <div key={row.fps} className="fps-mini-row">
                  <span className="mono-num">{row.fps}</span>
                  <div className="fps-mini-track" aria-hidden="true">
                    <span style={{ width: `${row.pct}%` }} />
                  </div>
                  <b className="mono-num">{row.gpu}</b>
                </div>
              ))}
            </div>
          ) : null}

          {used.length ? (
            <div className="feature-sources">
              <p className="feature-sources-h">Inspired by</p>
              <ul>
                {used.map((s) => (
                  <li key={s.id}>
                    <SourceLink source={s} />{' '}
                    <SectionLink to="/origin" id={`src-${s.id}`} className="more-link">
                      Origin →
                    </SectionLink>
                  </li>
                ))}
              </ul>
            </div>
          ) : null}
        </div>
      </div>

      <details className="fold walkthrough">
        <summary>
          <span>How it works &amp; build walkthrough</span>
          <small className="mono-num">
            {f.steps.length} step{f.steps.length === 1 ? '' : 's'}
          </small>
        </summary>
        <StepList steps={f.steps} level={4} />
      </details>
    </article>
  )
}
