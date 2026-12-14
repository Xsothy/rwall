import { createFileRoute, Link, useNavigate } from '@tanstack/react-router'
import { useEffect, useState } from 'react'
import { CodeBlock } from '../components/CodeBlock'
import { DownloadButton } from '../components/DownloadButton'
import { Heading } from '../components/Heading'
import { HeroInfographic } from '../components/HeroInfographic'
import { Inline } from '../components/Inline'
import { PlainLive } from '../components/PlainLive'
import { features } from '../content/features'
import { installSections } from '../content/install'
import { journey } from '../content/journey'
import { origin as chapters } from '../content/origin'
import { shipped as releases } from '../content/releases'
import { site } from '../content/site'
import { sources } from '../content/sources'
import { themes } from '../content/themes'
import { formatDate, latestRelease } from '../lib/format'
import { seo } from '../lib/seo'

export const Route = createFileRoute('/')({
  head: () => seo(null, `${site.tagline} ${site.pitch}`),
  component: Home,
})

const M = '/media/features/'

/** Scannable visual feature cards — short labels, full walkthroughs live on /features. */
const CARDS = [
  {
    slug: 'living-nature',
    img: `${M}trees-gale.webp`,
    alt: 'Trees swaying in a gale, leaf clump by leaf clump',
    text: 'One painted mask brings water, waterfalls, and trees to life.',
  },
  { slug: 'day-cycle', text: 'Blends along real sunrise & sunset.' },
  {
    slug: 'rain-rings',
    img: `${M}rain-rings-closeup.webp`,
    alt: 'Pixel-art rain rings on a pond',
    text: 'Ripples scale with rain intensity.',
  },
  {
    slug: 'live-weather',
    img: `${M}night-fireflies.webp`,
    alt: 'The Retro scene at night with fireflies',
    text: 'Syncs real clouds, rain, snow & wind.',
  },
  {
    slug: 'weather-widget',
    img: `${M}weather-widget-cover.webp`,
    alt: 'The weather widget on the desktop',
    text: '6-hour forecast & time scrubber.',
  },
] as const

/** Secondary capabilities with crisp icons. */
const MINI = [
  { slug: 'piano', sub: 'Real recordings · sheets · ear training', icon: 'M3 5h18v14H3zM8 5v9M12 5v9M16 5v9M8 14v5M12 14v5M16 14v5' },
  { slug: 'widgets', sub: 'Sandboxed add-ons · Clock first', icon: 'M3 3h8v8H3zM13 3h8v8h-8zM3 13h8v8H3zM17 13v8M13 17h8' },
  { slug: 'settings-app', sub: 'Search · Simple / Advanced · reset', icon: 'M4 7h10M18 7h2M4 17h4M12 17h8M14 7a2 2 0 1 0 4 0 2 2 0 1 0-4 0M8 17a2 2 0 1 0 4 0 2 2 0 1 0-4 0' },
] as const

/** Visual evolution milestones for Origin. */
const STORY = [
  { id: 'origin-spark', img: `${M}retro-dawn.webp`, short: 'Day–night cycle' },
  { id: 'origin-weather', short: 'Live weather' },
  { id: 'origin-settings', short: 'Settings & sound' },
  { id: 'origin-living-nature', short: 'Living nature' },
] as const

const DAY_CYCLE = [
  { slot: 'Night', src: `${M}retro-night.webp` },
  { slot: 'Dawn', src: `${M}retro-dawn.webp` },
  { slot: 'Day', src: `${M}retro-day.webp` },
  { slot: 'Dusk', src: `${M}retro-dusk.webp` },
] as const

const MASK_CHANNELS = [
  { label: 'Water', color: '#e04848' },
  { label: 'Falls', color: '#2dc5c5' },
  { label: 'Trees', color: '#39b859' },
  { label: 'Bushes', color: '#3f76e6' },
] as const

const WHY_ICONS = [
  {
    title: 'Starts from a picture',
    sub: 'No heavy 3D scene to render',
    icon: 'M4 6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6Zm0 9 4.5-4.5a1.5 1.5 0 0 1 2.1 0L16 16m-2-2 1.5-1.5a1.5 1.5 0 0 1 2.1 0L20 15M9 9h.01',
  },
  {
    title: 'Moves pixels directly',
    sub: 'No looping HD video stream',
    icon: 'M3 12c2.5-3 5-3 7.5 0s5 3 7.5 0M3 7c2.5-3 5-3 7.5 0s5 3 7.5 0M3 17c2.5-3 5-3 7.5 0s5 3 7.5 0',
  },
  {
    title: 'Built in Rust',
    sub: '6.5 MB binary · < 0.5% CPU',
    icon: 'M12 3 4 7.5v9L12 21l8-4.5v-9L12 3Zm0 9 8-4.5M12 12v9M12 12 4 7.5',
  },
] as const

const FPS_MODES = [
  { fps: 15, gpu: 3.4, freePct: 96.6, budgetMs: '66.7 ms', freeMs: '64.4 ms', label: 'Eco' },
  { fps: 20, gpu: 4.6, freePct: 95.4, budgetMs: '50.0 ms', freeMs: '47.7 ms', label: 'Default' },
  { fps: 30, gpu: 6.9, freePct: 93.1, budgetMs: '33.3 ms', freeMs: '31.0 ms', label: 'Smooth' },
] as const

/**
 * Features and the origin story used to live on the home page. Old links (/#piano, /#trials,
 * /#src-…, /#theme) are sent on to where that part lives now.
 */
const ORIGIN_IDS = new Set([
  'origin',
  'story',
  'sources',
  'trials',
  'ideas',
  'credits',
  ...chapters.map((c) => c.id),
  ...journey.map((j) => j.slug),
  ...sources.map((s) => `src-${s.id}`),
])

function useOldAnchors() {
  const navigate = useNavigate()
  useEffect(() => {
    const id = decodeURIComponent(window.location.hash.slice(1))
    if (!id) return
    const go = (to: '/features' | '/origin' | '/themes', hash?: string) =>
      navigate({ to, hash, replace: true, hashScrollIntoView: { behavior: 'instant', block: 'start' } })
    if (id === 'features') go('/features')
    else if (features.some((f) => f.slug === id)) go('/features', id)
    else if (id === 'origin' || id === 'story') go('/origin')
    else if (ORIGIN_IDS.has(id)) go('/origin', id)
    else if (id === 'theme') go('/themes', 'attach')
  }, [navigate])
}

function Home() {
  useOldAnchors()
  const latest = latestRelease(releases)
  const byslug = (slug: string) => features.find((f) => f.slug === slug)
  const steps = installSections.find((s) => s.id === 'install-steps')
  const [fpsIdx, setFpsIdx] = useState(1)
  const fpsMode = FPS_MODES[fpsIdx]

  return (
    <>
      {/* ABOVE-THE-FOLD HERO: compact title + CTA row, full uncropped slider, lightweight SVG infographic */}
      <section id="top" className="hero" aria-labelledby="top-h">
        <div className="wrap hero-shell">
          <div className="hero-top">
            <h1 id="top-h" className="hero-fade">
              A lightweight <span className="hl">live wallpaper</span>.
            </h1>
            {latest ? (
              <div className="hero-cta hero-fade delay-1">
                <div className="hero-cta-row">
                  <DownloadButton
                    file={latest.file}
                    sizeBytes={latest.sizeBytes}
                    sha256={latest.sha256}
                    help={false}
                    showMeta={false}
                    label={`Download ${latest.version}`}
                  />
                  <Link to="/themes/$id/try" params={{ id: 'retro' }} className="btn hero-try-btn">
                    Try live
                    <svg viewBox="0 0 24 24" aria-hidden="true">
                      <path d="M5 12h14m-6-6 6 6-6 6" />
                    </svg>
                  </Link>
                </div>
              </div>
            ) : null}
          </div>

          <div className="hero-stage-wrap hero-fade delay-2">
            <PlainLive />
          </div>

          <div className="hero-infographic-wrap hero-fade delay-3">
            <HeroInfographic />
          </div>
        </div>
      </section>

      {/* 01 · PERFORMANCE: Architecture pipeline diagram + frame budget visual + icon cards */}
      <section id="light" className="wrap section reveal" aria-labelledby="light-h">
        <div className="light-card spotlight">
          <div className="light-head">
            <div>
              <p className="eyebrow">01 · Performance</p>
              <Heading level={2} id="light-h" target="light" label="Runs fine on a low-end PC">
                Runs fine on a low-end PC.
              </Heading>
            </div>
            <p className="light-measured mono-num">Ryzen 5 4600H Radeon iGPU · 1080p · {fpsMode.fps} fps</p>
          </div>

          {/* 4 Radial SVG Hardware Meters (no pipeline repetition with hero) */}
          <ul className="perf-gauges" aria-label="Measured hardware usage">
            <li>
              <svg className="gauge-svg" viewBox="0 0 96 56" aria-hidden="true">
                <path className="gauge-track" d="M 10 48 A 38 38 0 0 1 86 48" />
                <path
                  className="gauge-arc"
                  d="M 10 48 A 38 38 0 0 1 86 48"
                  strokeDasharray={`${((fpsMode.gpu / 100) * 119.38).toFixed(2)} 120`}
                />
                <text x="48" y="45" textAnchor="middle" className="gauge-val mono-num">
                  {fpsMode.gpu}%
                </text>
              </svg>
              <b>GPU</b>
              <small className="mono-num">2.3 ms / frame</small>
            </li>
            <li>
              <svg className="gauge-svg" viewBox="0 0 96 56" aria-hidden="true">
                <path className="gauge-track" d="M 10 48 A 38 38 0 0 1 86 48" />
                <path className="gauge-arc" d="M 10 48 A 38 38 0 0 1 86 48" strokeDasharray="2.2 120" />
                <text x="48" y="45" textAnchor="middle" className="gauge-val mono-num">
                  &lt;0.5%
                </text>
              </svg>
              <b>CPU</b>
              <small>Idle on desktop</small>
            </li>
            <li>
              <svg className="gauge-svg" viewBox="0 0 96 56" aria-hidden="true">
                <path className="gauge-track" d="M 10 48 A 38 38 0 0 1 86 48" />
                <path className="gauge-arc" d="M 10 48 A 38 38 0 0 1 86 48" strokeDasharray="10.8 120" />
                <text x="48" y="45" textAnchor="middle" className="gauge-val mono-num">
                  ~130 MB
                </text>
              </svg>
              <b>Memory</b>
              <small>Mostly GPU driver</small>
            </li>
            <li>
              <svg className="gauge-svg" viewBox="0 0 96 56" aria-hidden="true">
                <path className="gauge-track" d="M 10 48 A 38 38 0 0 1 86 48" />
                <path className="gauge-arc" d="M 10 48 A 38 38 0 0 1 86 48" strokeDasharray="7.8 120" />
                <text x="48" y="45" textAnchor="middle" className="gauge-val mono-num">
                  6.5 MB
                </text>
              </svg>
              <b>App size</b>
              <small>Single Rust binary</small>
            </li>
          </ul>

          {/* Interactive Frame-Time Headroom Visualizer */}
          <div className="frame-timeline" aria-label="GPU frame time versus free headroom">
            <div className="budget-meta">
              <span>
                Frame window ({fpsMode.label} · <b className="mono-num">{fpsMode.budgetMs}</b>)
              </span>
              <div className="seg fps-seg" role="group" aria-label="Frame rate preset">
                {FPS_MODES.map((m, idx) => (
                  <button
                    key={m.fps}
                    type="button"
                    className="mono-num"
                    aria-pressed={idx === fpsIdx}
                    onClick={() => setFpsIdx(idx)}
                  >
                    {m.fps} fps
                  </button>
                ))}
              </div>
            </div>

            <div className="ft-bar" aria-hidden="true">
              <span className="ft-used" style={{ width: `${fpsMode.gpu}%` }} />
              <span className="ft-free mono-num">{fpsMode.freePct}% GPU headroom free</span>
            </div>

            <div className="budget-sub">
              <span className="ft-key">
                <i className="ft-dot used" aria-hidden="true" />
                RWall draw: <b className="mono-num">2.3 ms</b>
              </span>
              <span className="sep" aria-hidden="true">·</span>
              <span className="ft-key">
                <i className="ft-dot free" aria-hidden="true" />
                Free for your apps: <b className="mono-num">{fpsMode.freeMs}</b>
              </span>
              <span className="sep" aria-hidden="true">·</span>
              <span>{site.platform}</span>
            </div>
          </div>

          {/* 3 Icon-First Pillars (Zero paragraphs) */}
          <ul className="why-icons">
            {WHY_ICONS.map((w) => (
              <li key={w.title}>
                <span className="icon-well" aria-hidden="true">
                  <svg viewBox="0 0 24 24">
                    <path d={w.icon} />
                  </svg>
                </span>
                <div>
                  <b>{w.title}</b>
                  <small>{w.sub}</small>
                </div>
              </li>
            ))}
          </ul>
        </div>
      </section>

      {/* 02 · CAPABILITIES: Visual Bento Grid */}
      <section id="features" className="wrap section reveal" aria-labelledby="features-h">
        <div className="story-head">
          <div className="section-head">
            <p className="eyebrow">02 · Capabilities</p>
            <Heading level={2} id="features-h" target="features" label="See what moves">
              See what moves.
            </Heading>
          </div>
          <Link to="/features" className="btn">
            Walkthroughs
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M5 12h14m-6-6 6 6-6 6" />
            </svg>
          </Link>
        </div>

        <div className="fcards">
          {CARDS.map((c, i) => {
            const f = byslug(c.slug)
            if (!f) return null
            return (
              <Link key={c.slug} to="/features" hash={c.slug} className={i === 0 ? 'fcard big spotlight' : 'fcard spotlight'}>
                <span className="fcard-media">
                  {'img' in c ? (
                    <img src={c.img} alt={c.alt} width={1280} height={720} loading="lazy" decoding="async" />
                  ) : (
                    <span className="fcard-strip">
                      {DAY_CYCLE.map((frame) => (
                        <span key={frame.slot} className="fcard-strip-cell">
                          <img src={frame.src} alt="" width={1280} height={720} loading="lazy" decoding="async" />
                          <em aria-hidden="true">{frame.slot}</em>
                        </span>
                      ))}
                    </span>
                  )}
                </span>
                <span className="fcard-body">
                  {f.since ? <span className="kicker-meta mono-num">v{f.since}+</span> : null}
                  <span className="fcard-title">{f.title}</span>
                  <span className="fcard-text">{c.text}</span>
                  {i === 0 ? (
                    <span className="mask-bar" aria-label="Mask color channels">
                      {MASK_CHANNELS.map((ch) => (
                        <span key={ch.label} className="mask-ch">
                          <i style={{ background: ch.color }} aria-hidden="true" />
                          {ch.label}
                        </span>
                      ))}
                    </span>
                  ) : null}
                  <span className="fcard-more">
                    {i === 0 ? 'How it works' : 'Details'} <span className="arrow" aria-hidden="true">→</span>
                  </span>
                </span>
              </Link>
            )
          })}
        </div>

        <div className="fmini">
          {MINI.map((m) => {
            const f = byslug(m.slug)
            if (!f) return null
            return (
              <Link key={m.slug} to="/features" hash={m.slug} className="fmini-item spotlight">
                <span className="icon-well" aria-hidden="true">
                  <svg viewBox="0 0 24 24">
                    <path d={m.icon} />
                  </svg>
                </span>
                <span className="fmini-copy">
                  <b>{f.title}</b>
                  <small>{m.sub}</small>
                </span>
                <span className="fmini-arrow" aria-hidden="true">
                  →
                </span>
              </Link>
            )
          })}
        </div>
      </section>

      {/* 03 · ORIGIN: Visual Evolution Strip (No wall of text) */}
      <section id="origin" className="wrap section reveal" aria-labelledby="origin-h">
        <div className="story-head">
          <div className="section-head">
            <p className="eyebrow">03 · Evolution</p>
            <Heading level={2} id="origin-h" target="origin" label="How it grew">
              From one picture to living nature.
            </Heading>
          </div>
          <Link to="/origin" className="btn">
            Full timeline ({chapters.length})
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M5 12h14m-6-6 6 6-6 6" />
            </svg>
          </Link>
        </div>

        <ol className="story story-flow">
          {STORY.map((s, idx) => {
            const c = chapters.find((x) => x.id === s.id)
            if (!c) return null
            const img = 'img' in s ? s.img : c.media?.kind === 'image' ? c.media.src : undefined
            return (
              <li key={s.id}>
                <Link to="/origin" hash={c.id} className="spotlight">
                  {img ? (
                    <span className="story-media">
                      <img src={img} alt="" width={1280} height={720} loading="lazy" decoding="async" />
                    </span>
                  ) : null}
                  <span className="story-body">
                    <small className="mono-num">
                      0{idx + 1} · {c.version ?? 'Idea'}
                    </small>
                    <b>{s.short}</b>
                  </span>
                </Link>
              </li>
            )
          })}
        </ol>
      </section>

      {/* 04 · INSTALL: Visual 3-Step Icon Flow + Studio Desktop Frame */}
      <section id="install" className="wrap section reveal" aria-labelledby="install-h">
        <div className="install-home">
          <div className="install-copy">
            <p className="eyebrow">04 · Quick Start</p>
            <Heading level={2} id="install-h" target="install" label="Up and running in a minute">
              Ready in 3 steps.
            </Heading>

            <ol className="install-diagram">
              <li>
                <span className="icon-well" aria-hidden="true">
                  <svg viewBox="0 0 24 24">
                    <path d="M12 4v11m0 0-4.5-4.5M12 15l4.5-4.5M5 19h14" />
                  </svg>
                </span>
                <div>
                  <span className="kicker-meta mono-num">01</span>
                  <b>Download installer</b>
                  <small className="mono-num">{latest?.file ?? 'rwall-setup.exe'}</small>
                </div>
              </li>
              <li>
                <span className="icon-well" aria-hidden="true">
                  <svg viewBox="0 0 24 24">
                    <path d="M13 2 4 14h7l-1 8 10-12h-7l0-8Z" />
                  </svg>
                </span>
                <div>
                  <span className="kicker-meta mono-num">02</span>
                  <b>Run it</b>
                  <small>No admin · auto-start option</small>
                </div>
              </li>
              <li>
                <span className="icon-well" aria-hidden="true">
                  <svg viewBox="0 0 24 24">
                    <path d="M4 7h10M18 7h2M4 17h4M12 17h8M14 7a2 2 0 1 0 4 0 2 2 0 1 0-4 0M8 17a2 2 0 1 0 4 0 2 2 0 1 0-4 0" />
                  </svg>
                </span>
                <div>
                  <span className="kicker-meta mono-num">03</span>
                  <b>Pick a scene</b>
                  <small>Themes, weather &amp; widgets</small>
                </div>
              </li>
            </ol>

            {latest ? (
              <DownloadButton
                file={latest.file}
                sizeBytes={latest.sizeBytes}
                sha256={latest.sha256}
                label={`Download RWall ${latest.version}`}
              />
            ) : null}

            {/* Visual Theme Attach Flow */}
            <div className="attach-flow" aria-label="How to attach a theme">
              <span className="attach-node">Theme .zip</span>
              <span className="attach-sep" aria-hidden="true">→</span>
              <span className="attach-node">Settings · Pictures</span>
              <span className="attach-sep" aria-hidden="true">→</span>
              <span className="attach-node">+ New scene</span>
              <Link to="/themes" hash="attach" className="attach-link">
                Guide →
              </Link>
            </div>

            {steps ? (
              <details className="fold install-more">
                <summary>
                  <span>Install paths &amp; uninstall</span>
                </summary>
                <ol className="plain-steps">
                  {steps.steps.map((s, i) => (
                    <li key={i}>
                      <b>{s.title}.</b>{' '}
                      {s.body.map((p, j) => (
                        <span key={j}>
                          <Inline text={p} />{' '}
                        </span>
                      ))}
                      {s.code ? <CodeBlock code={s.code} /> : null}
                    </li>
                  ))}
                </ol>
              </details>
            ) : null}
          </div>

          <figure className="desk-stage spotlight">
            <div className="desk-bar" aria-hidden="true">
              <span className="desk-host">rwall.exe · Retro</span>
              <span className="desk-meta">Dusk · 20 fps</span>
            </div>
            <div className="desk-screen">
              <img
                src="/media/home/retro-dusk-1280.webp"
                alt="The Retro scene at dusk as a desktop wallpaper"
                width={1280}
                height={720}
                loading="lazy"
                decoding="async"
              />
            </div>
            <figcaption>Retro scene at dusk on Windows</figcaption>
          </figure>
        </div>
      </section>

      {/* 05 · EXPLORE: Visual 3-Card Hub */}
      <section id="more" className="wrap section reveal" aria-labelledby="more-h">
        <div className="section-head">
          <p className="eyebrow">05 · Explore</p>
          <Heading level={2} id="more-h" target="more" label="Releases, themes and widgets">
            Themes, widgets &amp; releases.
          </Heading>
        </div>
        <div className="more3">
          {latest ? (
            <Link to="/releases/$version" params={{ version: latest.version }} className="card more-card release-card spotlight">
              <span className="icon-well" aria-hidden="true">
                <svg viewBox="0 0 24 24">
                  <path d="M12 3v12m0 0-4-4m4 4 4-4M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2" />
                </svg>
              </span>
              <span className="kicker-meta mono-num">Latest · v{latest.version}</span>
              <b className="more-title">{latest.title ?? `RWall ${latest.version}`}</b>
              <span className="more-text">{latest.date ? formatDate(latest.date) : `Version ${latest.version}`}</span>
              <span className="more-link">
                Release notes <span className="arrow" aria-hidden="true">→</span>
              </span>
            </Link>
          ) : null}
          <Link to="/themes" className="card more-card spotlight">
            <span className="more-thumbs">
              {themes.slice(0, 3).map((t) => (
                <img
                  key={t.id}
                  src={t.thumbs.day}
                  alt=""
                  width={t.thumbWidth}
                  height={t.thumbHeight}
                  loading="lazy"
                  decoding="async"
                />
              ))}
            </span>
            <span className="kicker-meta mono-num">{themes.length} living themes</span>
            <b className="more-title">Theme gallery</b>
            <span className="more-text">4 times of day + animated mask.</span>
            <span className="more-link">
              Browse &amp; try live <span className="arrow" aria-hidden="true">→</span>
            </span>
          </Link>
          <Link to="/widgets" className="card more-card spotlight">
            <span className="more-media">
              <img src={`${M}settings-widgets.webp`} alt="rwall Settings, Widgets page" loading="lazy" decoding="async" />
            </span>
            <span className="kicker-meta mono-num">Sandboxed add-ons</span>
            <b className="more-title">Desktop widgets</b>
            <span className="more-text">Clock, Notes, Piano &amp; custom WASM widgets.</span>
            <span className="more-link">
              See widgets <span className="arrow" aria-hidden="true">→</span>
            </span>
          </Link>
        </div>
      </section>
    </>
  )
}
