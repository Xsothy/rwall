import { createFileRoute, Link, useNavigate } from '@tanstack/react-router'
import { useEffect } from 'react'
import { CodeBlock } from '../components/CodeBlock'
import { DownloadButton } from '../components/DownloadButton'
import { Heading } from '../components/Heading'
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

/** The big feature cards: short lines for the home page; the full text is on /features. */
const CARDS = [
  {
    slug: 'living-nature',
    img: `${M}trees-gale.webp`,
    alt: 'Trees swaying in a gale, leaf clump by leaf clump',
    text: 'Paint a mask over your picture and its ponds ripple and sparkle, waterfalls flow and trees sway leaf clump by leaf clump in the real wind.',
  },
  { slug: 'day-cycle', text: 'Night, dawn, day and dusk blend along the real sunrise and sunset.' },
  {
    slug: 'rain-rings',
    img: `${M}rain-rings-closeup.webp`,
    alt: 'Pixel-art rain rings on a pond',
    text: 'Raindrops ring out on the ponds, more of them the harder it rains.',
  },
  {
    slug: 'live-weather',
    img: `${M}night-fireflies.webp`,
    alt: 'The Retro scene at night with fireflies',
    text: "Clouds, rain, storm, fog or snow from the nearest airport's report, with the real wind in the trees.",
  },
  {
    slug: 'weather-widget',
    img: `${M}weather-widget-cover.webp`,
    alt: 'The weather widget on the desktop: the weather now, the next 6 hours, the time slider and the weather buttons',
    text: 'The weather now, the next 6 hours, and buttons to preview any time or weather.',
  },
] as const

/** The small feature links under the cards. */
const MINI = [
  { slug: 'piano', sub: 'Real recordings, sheets, ear training', icon: 'M3 5h18v14H3zM8 5v9M12 5v9M16 5v9M8 14v5M12 14v5M16 14v5' },
  { slug: 'widgets', sub: 'Add-ons on top, the Clock first', icon: 'M3 3h8v8H3zM13 3h8v8h-8zM3 13h8v8H3zM17 13v8M13 17h8' },
  { slug: 'settings-app', sub: 'Search, Simple / Advanced, ↺ reset', icon: 'M4 7h10M18 7h2M4 17h4M12 17h8M14 7a2 2 0 1 0 4 0 2 2 0 1 0-4 0M8 17a2 2 0 1 0 4 0 2 2 0 1 0-4 0' },
] as const

/** Four steps of the origin story for the summary; the whole timeline is on /origin. */
const STORY = [
  { id: 'origin-spark', img: `${M}retro-dawn.webp` },
  { id: 'origin-weather' },
  { id: 'origin-settings' },
  { id: 'origin-living-nature' },
] as const

const DAY_CYCLE = ['night', 'dawn', 'day', 'dusk'].map((t) => `${M}retro-${t}.webp`)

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
  return (
    <>
      <section id="top" className="hero" aria-labelledby="top-h">
        <div className="wrap">
          <div className="hero-top">
            <div className="hero-text">
              <p className="eyebrow">
                <span className="brand-mark" aria-hidden="true" /> {site.name} · Live wallpaper for {site.platform}
              </p>
              <h1 id="top-h">
                A lightweight <span className="hl">live wallpaper</span>.
              </h1>
              <p className="lede">
                Built on top of a plain wallpaper, with Rust for performance. Move across the picture: the same picture, plain on
                one side and alive in a storm on the other.
              </p>
            </div>
            {latest ? (
              <div className="hero-cta">
                <DownloadButton file={latest.file} sizeBytes={latest.sizeBytes} sha256={latest.sha256} label={`Download RWall ${latest.version}`} />
              </div>
            ) : null}
          </div>
          <PlainLive />
        </div>
      </section>

      <section id="light" className="wrap section" aria-labelledby="light-h">
        <div className="light-card">
          <div className="light-head">
            <div>
              <p className="eyebrow">Why it's light</p>
              <Heading level={2} id="light-h" target="light" label="Runs fine on a low-end PC">
                Runs fine on a low-end PC.
              </Heading>
            </div>
            <p>Measured on {site.performance.measuredOn}.</p>
          </div>
          <ul className="stats">
            {site.performance.stats.map((s) => (
              <li key={s.label}>
                <b>{s.value}</b>
                <span>{s.label}</span>
                <small>{s.note}</small>
              </li>
            ))}
          </ul>
          <ol className="whys">
            {site.performance.short.map((w, i) => (
              <li key={i}>
                <span aria-hidden="true">{i + 1}</span>
                <p>
                  <b>{w.lead}</b> {w.text}
                </p>
              </li>
            ))}
          </ol>
        </div>
      </section>

      <section id="features" className="wrap section" aria-labelledby="features-h">
        <div className="section-head">
          <p className="eyebrow">Features</p>
          <Heading level={2} id="features-h" target="features" label="Everything it does, and how it was built">
            Everything it does, and how it was built.
          </Heading>
          <p>
            Each one has a step-by-step walkthrough on the <Link to="/features">Features page</Link>.
          </p>
        </div>
        <div className="fcards">
          {CARDS.map((c, i) => {
            const f = byslug(c.slug)
            if (!f) return null
            return (
              <Link key={c.slug} to="/features" hash={c.slug} className={i === 0 ? 'fcard big' : 'fcard'}>
                {'img' in c ? (
                  <img src={c.img} alt={c.alt} width={1280} height={720} loading="lazy" decoding="async" />
                ) : (
                  <span className="fcard-strip">
                    {DAY_CYCLE.map((src) => (
                      <img key={src} src={src} alt="" width={1280} height={720} loading="lazy" decoding="async" />
                    ))}
                  </span>
                )}
                <span className="fcard-body">
                  {i === 0 && f.since ? <span className="chip">since {f.since}</span> : null}
                  <span className="fcard-title">{f.title}</span>
                  <span className="fcard-text">{c.text}</span>
                  {i === 0 ? <span className="fcard-more">How it works →</span> : null}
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
              <Link key={m.slug} to="/features" hash={m.slug} className="fmini-item">
                <svg viewBox="0 0 24 24" aria-hidden="true">
                  <path d={m.icon} />
                </svg>
                <span>
                  <b>{f.title}</b>
                  <small>{m.sub}</small>
                </span>
              </Link>
            )
          })}
        </div>
      </section>

      <section id="origin" className="wrap section" aria-labelledby="origin-h">
        <div className="story-head">
          <div className="section-head">
            <p className="eyebrow">Origin</p>
            <Heading level={2} id="origin-h" target="origin" label="From a game's day-night cycle to a living wallpaper">
              From a game's day-night cycle to a living wallpaper.
            </Heading>
            <p>
              It started with a game video's day-night cycle and a picture from ChatGPT. Then came the weather, a settings
              app, sound from friends' ideas, and a video experiment that fell short, which led to 0.7.0's living nature.
            </p>
          </div>
          <Link to="/origin" className="btn">
            Read the full story →
          </Link>
        </div>
        <ol className="story">
          {STORY.map((s) => {
            const c = chapters.find((x) => x.id === s.id)
            if (!c) return null
            const img = 'img' in s ? s.img : c.media?.kind === 'image' ? c.media.src : undefined
            return (
              <li key={s.id}>
                <Link to="/origin" hash={c.id}>
                  {img ? <img src={img} alt="" width={1280} height={720} loading="lazy" decoding="async" /> : null}
                  <span>
                    <small>{c.version ?? 'The idea'}</small>
                    <b>{c.title}</b>
                  </span>
                </Link>
              </li>
            )
          })}
        </ol>
        <p className="note">
          {chapters.length} steps in all, each with its sources and release notes, on the <Link to="/origin">Origin page</Link>.
        </p>
      </section>

      <section id="install" className="wrap section" aria-labelledby="install-h">
        <div className="install-home">
          <div>
            <p className="eyebrow">Install</p>
            <Heading level={2} id="install-h" target="install" label="Up and running in a minute">
              Up and running in a minute.
            </Heading>
            <ol className="quick-steps">
              <li>
                <span aria-hidden="true">1</span>
                <span>
                  <b>Download</b> <code>{latest?.file ?? 'rwall-setup-<version>.exe'}</code>
                </span>
              </li>
              <li>
                <span aria-hidden="true">2</span>
                <span>
                  <b>Run it.</b> No admin rights needed, and it can start with Windows.
                </span>
              </li>
              <li>
                <span aria-hidden="true">3</span>
                <span>
                  <b>Open rwall Settings</b> to pick a scene, the weather and more.
                </span>
              </li>
            </ol>
            {latest ? (
              <DownloadButton file={latest.file} sizeBytes={latest.sizeBytes} sha256={latest.sha256} label={`Download ${latest.version}`} />
            ) : null}
            <div className="attach-box">
              <h3>Attach a theme</h3>
              <p>
                Download a theme pack, then <b>Settings → Pictures → + New scene</b> and pick its pictures and mask.{' '}
                <Link to="/themes" hash="attach">
                  Step by step →
                </Link>
              </p>
            </div>
            {steps ? (
              <details className="fold install-more">
                <summary>
                  <span>Where it installs, and how to uninstall</span>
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
          <figure className="desk">
            <img
              src="/media/home/retro-dusk-1280.webp"
              alt="The Retro scene at dusk as a desktop wallpaper"
              width={1280}
              height={720}
              loading="lazy"
              decoding="async"
            />
            <figcaption>Your desktop with RWall: the Retro scene at dusk</figcaption>
          </figure>
        </div>
      </section>

      <section id="more" className="wrap section" aria-labelledby="more-h">
        <h2 id="more-h" className="sr-only">
          Releases, themes and widgets
        </h2>
        <div className="more3">
          {latest ? (
            <Link to="/releases/$version" params={{ version: latest.version }} className="card more-card release-card">
              <span className="chip latest-chip">latest</span>
              <b className="more-title">{latest.title ?? `RWall ${latest.version}`}</b>
              <span className="more-text">
                {latest.date ? formatDate(latest.date) : `Version ${latest.version}`}
              </span>
              <span className="more-link">Release notes and quick start →</span>
            </Link>
          ) : null}
          <Link to="/themes" className="card more-card">
            <span className="more-thumbs">
              {themes.slice(0, 3).map((t) => (
                <img key={t.id} src={t.thumbs.day} alt="" width={t.thumbWidth} height={t.thumbHeight} loading="lazy" decoding="async" />
              ))}
            </span>
            <b className="more-title">
              {themes.length} theme{themes.length === 1 ? '' : 's'} to download
            </b>
            <span className="more-text">Four pictures of one scene, plus a mask so it moves.</span>
            <span className="more-link">See the gallery →</span>
          </Link>
          <Link to="/widgets" className="card more-card">
            <img src={`${M}settings-widgets.webp`} alt="rwall Settings, Widgets page" loading="lazy" decoding="async" />
            <b className="more-title">Widgets</b>
            <span className="more-text">Small add-ons on top of the live wallpaper. The Clock comes first.</span>
            <span className="more-link">Widget list →</span>
          </Link>
        </div>
      </section>
    </>
  )
}
