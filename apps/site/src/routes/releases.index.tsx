import { createFileRoute, Link } from '@tanstack/react-router'
import { DownloadButton } from '../components/DownloadButton'
import { Inline } from '../components/Inline'
import { UpdateBanner } from '../components/UpdateBanner'
import { shipped as releases } from '../content/releases'
import { formatDate, newestFirst, releaseAnchor } from '../lib/format'
import { lineCount, previewLines } from '../lib/releases'
import { seo } from '../lib/seo'

export const Route = createFileRoute('/releases/')({
  head: () => seo('Releases', 'Every RWall version, newest first, with its installer download, release notes and a quick start.'),
  component: Releases,
})

function Releases() {
  const list = newestFirst(releases)
  const latest = list[0]
  return (
    <div className="wrap page">
      <nav className="crumbs" aria-label="Breadcrumb">
        <Link to="/">Home</Link> <span aria-hidden="true">/</span> <span>Releases</span>
      </nav>
      <header className="page-head">
        <p className="eyebrow">Releases</p>
        <h1>Every version, newest first.</h1>
        <p className="meta mono-num">
          <span>{list.length} shipped versions</span>
          {latest ? (
            <>
              <span className="sep" aria-hidden="true">·</span>
              <span className="kicker-accent">Latest v{latest.version}</span>
            </>
          ) : null}
          <span className="sep" aria-hidden="true">·</span>
          <span>Signed installers &amp; changelogs</span>
        </p>
      </header>
      <UpdateBanner />
      {list.length ? (
        <ol className="releases release-timeline">
          {list.map((r, i) => {
            const preview = previewLines(r)
            const more = lineCount(r) - preview.length
            return (
              <li key={r.version} id={releaseAnchor(r.version)} className={`card release spotlight reveal${i === 0 ? ' latest' : ''}`}>
                <header>
                  <div className="release-head-id">
                    <span className="icon-well small" aria-hidden="true">
                      <svg viewBox="0 0 24 24">
                        <path d="M12 3v12m0 0-4-4m4 4 4-4M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2" />
                      </svg>
                    </span>
                    <div>
                      <p className="meta mono-num">
                        {i === 0 ? (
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
                      <h2>
                        <Link to="/releases/$version" params={{ version: r.version }} className="plain">
                          {r.title ?? `RWall ${r.version}`}
                        </Link>
                      </h2>
                    </div>
                  </div>
                  <DownloadButton file={r.file} sizeBytes={r.sizeBytes} help={false} showMeta={false} label={`Download ${r.version}`} />
                </header>
                {preview.length ? (
                  <ul className="preview">
                    {preview.map((l, j) => (
                      <li key={j} className={/^\p{Extended_Pictographic}/u.test(l) ? 'emoji' : undefined}>
                        <Inline text={l} />
                      </li>
                    ))}
                  </ul>
                ) : r.note ? (
                  <p className="note">
                    <Inline text={r.note} />
                  </p>
                ) : null}
                <p className="release-more">
                  <Link to="/releases/$version" params={{ version: r.version }}>
                    Full changelog &amp; kickstart →
                  </Link>
                  {more > 0 ? <span className="note mono-num"> · +{more} more</span> : null}
                </p>
              </li>
            )
          })}
        </ol>
      ) : (
        <p className="empty">Releases are on their way.</p>
      )}
    </div>
  )
}
