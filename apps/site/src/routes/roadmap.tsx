import { createFileRoute, Link } from '@tanstack/react-router'
import { Heading } from '../components/Heading'
import { seo } from '../lib/seo'

export const Route = createFileRoute('/roadmap')({
  head: () =>
    seo(
      'Roadmap',
      'What is coming next to RWall: snow that settles on the ground and trees, ponds that freeze with the real temperature, one picture instead of four, and more. The theme list with "Add to RWall" arrived in 0.9.0.',
    ),
  component: Roadmap,
})

const SNOW_STAGES = [
  { temp: '> 0 °C', state: 'Open water', sub: 'Normal rain or dry scene', color: '#3f76e6' },
  { temp: '0 °C', state: 'Patches & edge ice', sub: 'Light snow caps & shoreline', color: '#7dd3fc' },
  { temp: '−5 °C', state: 'Full snow & ice', sub: 'Frozen pond, glare & cracks', color: '#e2e8f0' },
  { temp: 'Clear', state: 'Stepwise melt', sub: 'Recedes in crisp pixel stages', color: '#fbbf24' },
] as const

const SNOW_PILLARS = [
  { title: 'Lit tops only', sub: 'Roofs, trees & rocks; dark outlines stay crisp', icon: 'M12 3l8 7h-3l4 6h-5l3 5H5l3-5H3l4-6H4l8-7Z' },
  { title: 'Real weather driven', sub: 'Snowfall rate & real °C control depth & ice', icon: 'M14 14.8V5a2 2 0 1 0-4 0v9.8a4 4 0 1 0 4 0Z' },
  { title: 'Colder palette', sub: 'Cooler tones & blue shadows as winter sets in', icon: 'M12 3v18M4.2 7.5l15.6 9M19.8 7.5 4.2 16.5' },
  { title: '15s live preview', sub: 'Preview the full snowfall on any theme page', icon: 'M8 5v14l11-7-11-7Z' },
] as const

const SHIPPED_ITEMS = [
  { title: 'In-app Get more', sub: 'Browse themes & widgets inside Settings', icon: 'M4 6h16M4 12h16M4 18h10' },
  { title: '1-click Add to RWall', sub: 'Always asks first · official storage only', icon: 'M12 5v14M5 12h14' },
  { title: 'Verified downloads', sub: 'Exact size, SHA-256 & zip validation', icon: 'M12 3 5 6v6c0 4.5 3 8.2 7 9.5 4-1.3 7-5 7-9.5V6l-7-3Zm-2.5 9.2 1.8 1.8 3.7-3.7' },
] as const

const LATER_IDEAS = [
  { title: 'Per-theme benchmarks', sub: 'Measured GPU ms per theme on one PC', icon: 'M4 19V9M10 19V5M16 19v-7M22 19v-4' },
  { title: 'Community submissions', sub: 'Human-reviewed theme sharing', icon: 'M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M9 7a4 4 0 1 0 0 8 4 4 0 0 0 0-8ZM22 21v-2a4 4 0 0 0-3-3.87M16 3.13a4 4 0 0 1 0 7.75' },
  { title: 'Browser theme studio', sub: 'Build & test packs directly in browser', icon: 'M3 5h18v14H3zM3 10h18M9 10v9' },
] as const

function Roadmap() {
  return (
    <div className="wrap page">
      <nav className="crumbs" aria-label="Breadcrumb">
        <Link to="/">Home</Link> <span aria-hidden="true">/</span> <span>Roadmap</span>
      </nav>

      <header className="page-head">
        <p className="eyebrow">Roadmap</p>
        <h1>What is coming next.</h1>
        <p className="meta mono-num">
          <span>Plans evolve</span>
          <span className="sep" aria-hidden="true">·</span>
          <Link to="/releases">View shipped releases →</Link>
        </p>
      </header>

      {/* NEXT: Snow that settles */}
      <article className="card roadmap-card spotlight reveal" aria-labelledby="snow">
        <div className="roadmap-card-head">
          <div>
            <p className="kicker-meta mono-num kicker-accent">Next up</p>
            <Heading level={2} id="snow" label="Snow that settles">
              Snow that settles &amp; ponds that freeze.
            </Heading>
          </div>
          <a
            className="more-link"
            href="https://www.spritecook.ai/blog/2d-pixel-art-snow-and-ice"
            target="_blank"
            rel="noopener noreferrer"
          >
            SpriteCook reference ↗
          </a>
        </div>

        {/* Visual Temperature → Snow/Ice Progression Diagram */}
        <ol className="temp-flow" aria-label="Snow and ice stages by temperature">
          {SNOW_STAGES.map((st) => (
            <li key={st.temp}>
              <span className="temp-bar" style={{ background: st.color }} aria-hidden="true" />
              <span className="mono-num temp-val">{st.temp}</span>
              <b>{st.state}</b>
              <small>{st.sub}</small>
            </li>
          ))}
        </ol>

        <ul className="roadmap-mini-grid">
          {SNOW_PILLARS.map((p) => (
            <li key={p.title}>
              <span className="icon-well small" aria-hidden="true">
                <svg viewBox="0 0 24 24">
                  <path d={p.icon} />
                </svg>
              </span>
              <div>
                <b>{p.title}</b>
                <small>{p.sub}</small>
              </div>
            </li>
          ))}
        </ul>
      </article>

      {/* PLANNED: One picture is enough */}
      <article className="card roadmap-card spotlight reveal" aria-labelledby="one-picture">
        <div className="roadmap-card-head">
          <div>
            <p className="kicker-meta mono-num">Planned</p>
            <Heading level={2} id="one-picture" label="One picture is enough">
              One picture is enough.
            </Heading>
          </div>
          <a
            className="more-link"
            href="https://www.spritecook.ai/blog/pixel-art-day-night-cycle-color-lookup-table"
            target="_blank"
            rel="noopener noreferrer"
          >
            LUT article ↗
          </a>
        </div>

        {/* Visual LUT Diagram: 1 Day Picture → Color Lookup Table → 4 Crisp Times of Day */}
        <div className="anatomy-strip" aria-label="How a single Day picture becomes four times of day via a color lookup table">
          <div className="anatomy-node">
            <span className="icon-well small" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <rect x="3" y="5" width="18" height="14" rx="2.5" />
                <path d="m3 15 5-4 4 3 4-4 5 5" />
              </svg>
            </span>
            <div>
              <b>1 Day Picture</b>
              <small className="mono-num">No 4-frame set needed</small>
            </div>
          </div>
          <span className="anatomy-op mono-num" aria-hidden="true">→</span>
          <div className="anatomy-node accent">
            <span className="icon-well small" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <path d="M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z" />
              </svg>
            </span>
            <div>
              <b>Color Lookup Table</b>
              <small className="mono-num">1-to-1 crisp pixel swap</small>
            </div>
          </div>
          <span className="anatomy-op mono-num" aria-hidden="true">→</span>
          <div className="anatomy-node">
            <span className="anatomy-dots" aria-hidden="true">
              <i style={{ background: 'var(--band-night)' }} />
              <i style={{ background: 'var(--band-dawn)' }} />
              <i style={{ background: 'var(--band-day)' }} />
              <i style={{ background: 'var(--band-dusk)' }} />
            </span>
            <div>
              <b>Full Day Cycle</b>
              <small className="mono-num">Custom 4-packs still win</small>
            </div>
          </div>
        </div>
      </article>

      {/* SHIPPED + LATER 2-Column Board */}
      <div className="grid two roadmap-board reveal">
        <article className="card roadmap-card spotlight" aria-labelledby="later-0">
          <p className="kicker-meta mono-num kicker-accent">Shipped in v0.9.0</p>
          <Heading level={2} id="later-0" label="A theme list inside RWall">
            In-app theme catalog
          </Heading>
          <ul className="roadmap-stack">
            {SHIPPED_ITEMS.map((item) => (
              <li key={item.title}>
                <span className="icon-well small" aria-hidden="true">
                  <svg viewBox="0 0 24 24">
                    <path d={item.icon} />
                  </svg>
                </span>
                <div>
                  <b>{item.title}</b>
                  <small>{item.sub}</small>
                </div>
              </li>
            ))}
          </ul>
        </article>

        <article className="card roadmap-card spotlight" aria-labelledby="later-1">
          <p className="kicker-meta mono-num">Later · Ideas</p>
          <Heading level={2} id="later-1" label="Later">
            On the horizon
          </Heading>
          <ul className="roadmap-stack">
            {LATER_IDEAS.map((item) => (
              <li key={item.title}>
                <span className="icon-well small" aria-hidden="true">
                  <svg viewBox="0 0 24 24">
                    <path d={item.icon} />
                  </svg>
                </span>
                <div>
                  <b>{item.title}</b>
                  <small>{item.sub}</small>
                </div>
              </li>
            ))}
          </ul>
        </article>
      </div>
    </div>
  )
}
