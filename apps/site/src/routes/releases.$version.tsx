import { createFileRoute, Link, notFound } from '@tanstack/react-router'
import { Changelog } from '../components/Changelog'
import { DownloadButton } from '../components/DownloadButton'
import { Heading } from '../components/Heading'
import { Inline } from '../components/Inline'
import { SectionLink } from '../components/SectionLink'
import { OldVersionNotice, UpdateBanner } from '../components/UpdateBanner'
import { downloadUrl } from '../content/downloads'
import { features } from '../content/features'
import { journey } from '../content/journey'
import { shipped as releases } from '../content/releases'
import type { Release } from '../content/types'
import { formatBytes, formatDate } from '../lib/format'
import { keepsSettings, releaseContext } from '../lib/releases'
import { seo } from '../lib/seo'

export const Route = createFileRoute('/releases/$version')({
  loader: ({ params }) => {
    if (!releaseContext(releases, params.version)) throw notFound()
    return { version: params.version }
  },
  head: ({ loaderData }) => {
    const ctx = loaderData ? releaseContext(releases, loaderData.version) : null
    if (!ctx) return seo('Release', 'An RWall release.')
    const r = ctx.release
    return seo(
      `RWall ${r.version}`,
      `RWall ${r.version}${r.date ? `, released ${formatDate(r.date)}` : ''}: download the installer, a quick start, and the full release notes.`,
    )
  },
  component: ReleasePage,
})

function Kickstart({ r, newer }: { r: Release; newer?: Release }) {
  const keeps = keepsSettings(r)
  const steps = r.kickstart ?? []
  const size = formatBytes(r.sizeBytes)
  return (
    <section className="kickstart card" aria-labelledby="kickstart">
      <p className="eyebrow">Quick start</p>
      <Heading level={2} id="kickstart" label="Kickstart">
        Install &amp; try v{r.version}
      </Heading>

      <ol className="flow-cards3">
        <li className="flow-card flat">
          <span className="icon-well small" aria-hidden="true">
            <svg viewBox="0 0 24 24">
              <path d="M12 4v11m0 0-4.5-4.5M12 15l4.5-4.5M5 19h14" />
            </svg>
          </span>
          <div>
            <span className="kicker-meta mono-num">01</span>
            <b>Download</b>
            <small className="mono-num">
              {r.file} {size ? `· ${size}` : downloadUrl(r.file) ? '' : '· soon'}
            </small>
          </div>
        </li>
        <li className="flow-card flat">
          <span className="icon-well small" aria-hidden="true">
            <svg viewBox="0 0 24 24">
              <path d="M13 2 4 14h7l-1 8 10-12h-7l0-8Z" />
            </svg>
          </span>
          <div>
            <span className="kicker-meta mono-num">02</span>
            <b>Run installer</b>
            <small>{r.installNote ? <Inline text={r.installNote} /> : 'No admin required'}</small>
          </div>
        </li>
        <li className="flow-card flat">
          <span className="icon-well small" aria-hidden="true">
            <svg viewBox="0 0 24 24">
              <path d="M4 7h10M18 7h2M4 17h4M12 17h8M14 7a2 2 0 1 0 4 0 2 2 0 1 0-4 0M8 17a2 2 0 1 0 4 0 2 2 0 1 0-4 0" />
            </svg>
          </span>
          <div>
            <span className="kicker-meta mono-num">03</span>
            <b>Open Settings</b>
            <small>Start menu → rwall Settings</small>
          </div>
        </li>
      </ol>

      {steps.length ? (
        <div className="kick-try-box">
          <p className="kicker-meta mono-num">What to try first</p>
          <ul className="kick-new">
            {steps.map((s, i) => (
              <li key={i}>
                <Inline text={s} />
              </li>
            ))}
          </ul>
        </div>
      ) : r.note && newer ? (
        <p className="note" style={{ marginTop: 12 }}>
          Maintenance release ·{' '}
          <Link to="/releases/$version" params={{ version: newer.version }}>
            See what's new in v{newer.version} →
          </Link>
        </p>
      ) : null}

      {keeps ? (
        <p className="callout-note kick-note">
          <Inline text={keeps} />
        </p>
      ) : null}
    </section>
  )
}

function ReleasePage() {
  const { version } = Route.useLoaderData()
  const ctx = releaseContext(releases, version)!
  const { release: r, newer, older, latest } = ctx
  const shippedFeatures = features.filter((f) => f.since === r.version)
  const shippedJourney = journey.filter((j) => j.version === r.version)

  return (
    <article className="wrap page release-page">
      <nav className="crumbs" aria-label="Breadcrumb">
        <Link to="/releases">Releases</Link> <span aria-hidden="true">/</span> <span>v{r.version}</span>
      </nav>
      <header className="page-head">
        <OldVersionNotice version={r.version} />
        <h1>{r.title ?? `RWall ${r.version}`}</h1>
        <p className="meta mono-num">
          {latest ? (
            <>
              <span className="kicker-accent">Latest</span>
              {' · '}
            </>
          ) : null}
          v{r.version}
          {r.date ? (
            <>
              {' · '}
              <time dateTime={r.date}>{formatDate(r.date)}</time>
            </>
          ) : null}
        </p>
        <div className="big-download">
          <DownloadButton file={r.file} sizeBytes={r.sizeBytes} sha256={r.sha256} label={`Download RWall ${r.version}`} />
        </div>
      </header>

      <UpdateBanner here={r.version} />

      <Kickstart r={r} newer={newer} />

      <section aria-labelledby="notes">
        <Heading level={2} id="notes" label="Release notes">
          Release notes
        </Heading>
        <div className="card notes-card">
          <Changelog release={r} />
        </div>
      </section>

      {shippedFeatures.length || shippedJourney.length ? (
        <section aria-labelledby="shipped">
          <Heading level={2} id="shipped" label="Shipped in this version">
            Shipped in v{r.version}
          </Heading>
          <div className="grid two">
            {shippedFeatures.length ? (
              <div className="card shipped-card spotlight">
                <h3>Feature walkthroughs</h3>
                <ul>
                  {shippedFeatures.map((f) => (
                    <li key={f.slug}>
                      <SectionLink to="/features" id={f.slug}>{f.title}</SectionLink>
                    </li>
                  ))}
                </ul>
              </div>
            ) : null}
            {shippedJourney.length ? (
              <div className="card shipped-card spotlight">
                <h3>Trials and fixes</h3>
                <ul>
                  {shippedJourney.map((j) => (
                    <li key={j.slug}>
                      <SectionLink to="/origin" id={j.slug}>{j.title}</SectionLink>
                    </li>
                  ))}
                </ul>
              </div>
            ) : null}
          </div>
        </section>
      ) : null}

      <nav className="pager" aria-label="Other versions">
        {older ? (
          <Link to="/releases/$version" params={{ version: older.version }} className="card pager-prev spotlight">
            <small>Previous</small>
            {older.title ?? `RWall ${older.version}`}
          </Link>
        ) : (
          <span />
        )}
        {newer ? (
          <Link to="/releases/$version" params={{ version: newer.version }} className="card pager-next spotlight">
            <small>Next</small>
            {newer.title ?? `RWall ${newer.version}`}
          </Link>
        ) : null}
      </nav>
    </article>
  )
}
