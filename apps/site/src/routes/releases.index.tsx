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
  return (
    <div className="wrap page">
      <header className="page-head">
        <h1>Releases</h1>
        <p className="lede">Every version, newest first. Each one has its own page with the full release notes and a kickstart.</p>
      </header>
      <UpdateBanner />
      {list.length ? (
        <ol className="releases">
          {list.map((r, i) => {
            const preview = previewLines(r)
            const more = lineCount(r) - preview.length
            return (
              <li key={r.version} id={releaseAnchor(r.version)} className={`card release${i === 0 ? ' latest' : ''}`}>
                <header>
                  <div>
                    <h2>
                      <Link to="/releases/$version" params={{ version: r.version }} className="plain">
                        {r.title ?? `RWall ${r.version}`}
                      </Link>
                    </h2>
                    <p className="meta">
                      Version {r.version}
                      {r.date ? (
                        <>
                          {' · '}
                          <time dateTime={r.date}>{formatDate(r.date)}</time>
                        </>
                      ) : null}
                      {i === 0 ? <span className="chip latest-chip">latest</span> : null}
                    </p>
                  </div>
                  <DownloadButton file={r.file} sizeBytes={r.sizeBytes} help={false} label={`Download ${r.version}`} />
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
                    Release notes &amp; kickstart
                  </Link>
                  {more > 0 ? <span className="note"> · {more} more line{more === 1 ? '' : 's'}</span> : null}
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
