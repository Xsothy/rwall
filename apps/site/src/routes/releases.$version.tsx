import { createFileRoute, Link, notFound } from '@tanstack/react-router'
import { Changelog } from '../components/Changelog'
import { DownloadButton } from '../components/DownloadButton'
import { downloadUrl } from '../content/downloads'
import { Heading } from '../components/Heading'
import { Inline } from '../components/Inline'
import { SectionLink } from '../components/SectionLink'
import { OldVersionNotice, UpdateBanner } from '../components/UpdateBanner'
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

/** The kickstart: download, run, open the settings, then try what this version brought. */
function Kickstart({ r, newer }: { r: Release; newer?: Release }) {
  const keeps = keepsSettings(r)
  const steps = r.kickstart ?? []
  const size = formatBytes(r.sizeBytes)
  return (
    <section className="kickstart card" aria-labelledby="kickstart">
      <Heading level={2} id="kickstart" label="Kickstart">
        Kickstart
      </Heading>
      <ol className="kick-steps">
        <li>
          <p className="kick-title">Download the installer</p>
          <p>
            {downloadUrl(r.file) ? 'Download' : 'The download link for'} <code>{r.file}</code> ({size})
            {downloadUrl(r.file) ? ' with the button above.' : ' is coming soon.'}
          </p>
        </li>
        <li>
          <p className="kick-title">Run it</p>
          <p>
            {r.installNote ? (
              <Inline text={r.installNote} />
            ) : (
              <>
                Run the installer, <code>{r.file}</code>.
              </>
            )}
          </p>
        </li>
        <li>
          <p className="kick-title">Open the settings</p>
          <p>
            Open <b>rwall Settings</b> from the Start menu.
          </p>
        </li>
        <li>
          <p className="kick-title">Try what's new</p>
          {steps.length ? (
            <ul className="kick-new">
              {steps.map((s, i) => (
                <li key={i}>
                  <Inline text={s} />
                </li>
              ))}
            </ul>
          ) : r.note ? (
            <p>
              This version has no release notes of its own.
              {newer ? (
                <>
                  {' '}
                  <Link to="/releases/$version" params={{ version: newer.version }}>
                    See what's new in {newer.version}
                  </Link>
                  .
                </>
              ) : null}
            </p>
          ) : (
            <p>This release only fixes things, so there is nothing new to try: just update.</p>
          )}
        </li>
      </ol>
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
        <Link to="/releases">Releases</Link> <span aria-hidden="true">/</span> <span>{r.version}</span>
      </nav>
      <header className="page-head">
        <OldVersionNotice version={r.version} />
        <h1>{r.title ?? `RWall ${r.version}`}</h1>
        <p className="meta">
          Version {r.version}
          {r.date ? (
            <>
              {' · '}
              <time dateTime={r.date}>{formatDate(r.date)}</time>
            </>
          ) : (
            ' · release date not known'
          )}
          {latest ? <span className="chip latest-chip">latest</span> : null}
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
            Shipped in this version
          </Heading>
          <div className="grid two">
            {shippedFeatures.length ? (
              <div className="card shipped-card">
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
              <div className="card shipped-card">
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
          <Link to="/releases/$version" params={{ version: older.version }} className="card pager-prev">
            <small>Previous version</small>
            {older.title ?? `RWall ${older.version}`}
          </Link>
        ) : (
          <span />
        )}
        {newer ? (
          <Link to="/releases/$version" params={{ version: newer.version }} className="card pager-next">
            <small>Next version</small>
            {newer.title ?? `RWall ${newer.version}`}
          </Link>
        ) : null}
      </nav>
    </article>
  )
}
