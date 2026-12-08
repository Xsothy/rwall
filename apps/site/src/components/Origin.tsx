import { Link } from '@tanstack/react-router'
import { features } from '../content/features'
import { journey } from '../content/journey'
import { origin as chapters } from '../content/origin'
import { shipped as releases } from '../content/releases'
import { creditLicenseUrls, credits, sources } from '../content/sources'
import type { JourneyEntry, OriginChapter, Source } from '../content/types'
import { Heading } from './Heading'
import { Inline } from './Inline'
import { Media } from './Media'
import { SectionLink } from './SectionLink'
import { SourceLink } from './SourceLink'
import { Timeline } from './Timeline'

function FeatureLinks({ slugs }: { slugs?: string[] }) {
  const list = (slugs ?? []).map((s) => features.find((f) => f.slug === s)).filter((f) => !!f)
  if (!list.length) return null
  return (
    <p className="feature-links">
      {list.map((f, i) => (
        <span key={f.slug}>
          {i ? ' · ' : ''}
          <SectionLink to="/features" id={f.slug}>
            {f.title} →
          </SectionLink>
        </span>
      ))}
    </p>
  )
}

function SourceItem({ s, origin }: { s: Source; origin?: boolean }) {
  const toAdd = s.status === 'to-add'
  return (
    <li id={`src-${s.id}`} className={`card source spotlight${origin ? ' origin' : ''}${toAdd ? ' to-add' : ''}`}>
      {origin ? <p className="eyebrow">{toAdd ? 'Origin: to add' : 'Where RWall started'}</p> : null}
      {toAdd && !origin ? <p className="eyebrow">Source: to add</p> : null}
      <SourceLink source={s} />
      <p>{s.ledTo}</p>
      {s.note ? <p className="note">{s.note}</p> : null}
      <FeatureLinks slugs={s.featureSlugs} />
    </li>
  )
}

function Part({ label, lines, tone }: { label: string; lines: string[]; tone: string }) {
  if (!lines.length) return null
  return (
    <div className={`jpart ${tone}`}>
      <p className="jpart-h">
        <span aria-hidden="true">{tone === 'problem' ? '✕ ' : tone === 'fix' ? '✓ ' : '→ '}</span>
        {label}
      </p>
      {lines.map((l, i) => (
        <p key={i}>
          <Inline text={l} />
        </p>
      ))}
    </div>
  )
}

function JourneyItem({ j }: { j: JourneyEntry }) {
  const hasPage = !!j.version && releases.some((r) => r.version === j.version)
  return (
    <li className="card journey-entry spotlight reveal">
      <div className="journey-head">
        <Heading level={4} id={j.slug} className="journey-title">
          {j.title}
        </Heading>
        {j.version ? (
          <span className="kicker-meta mono-num">
            {hasPage ? (
              <Link to="/releases/$version" params={{ version: j.version }}>
                Fixed v{j.version}
              </Link>
            ) : (
              `Fixed v${j.version}`
            )}
          </span>
        ) : null}
      </div>
      <div className={j.media.length ? 'journey-grid' : 'journey-grid no-media'}>
        <div className="journey-text">
          <Part label="Problem" lines={j.problem.slice(0, 1)} tone="problem" />
          <Part label="Fix" lines={j.fix.slice(0, 1)} tone="fix" />
          <details className="fold small">
            <summary>
              <span>Full notes</span>
            </summary>
            <div className="journey-full">
              <Part label="Tried" lines={j.tried} tone="tried" />
              <Part label="Problem" lines={j.problem} tone="problem" />
              <Part label="Fix" lines={j.fix} tone="fix" />
            </div>
          </details>
        </div>
        {j.media.length ? (
          <div className={j.media.length > 1 ? 'journey-media many' : 'journey-media'}>
            {j.media.map((m, i) => (
              <Media key={i} media={m} />
            ))}
          </div>
        ) : null}
      </div>
    </li>
  )
}

function chapterLabel(c: OriginChapter, n: number) {
  return c.version ?? (n === 1 ? 'The idea' : 'Start')
}

function ChapterContent({ c, n }: { c: OriginChapter; n: number }) {
  const srcs = (c.sourceIds ?? []).map((id) => sources.find((s) => s.id === id)).filter((s) => !!s)
  const feature = c.featureSlug ? features.find((f) => f.slug === c.featureSlug) : undefined
  const hasPage = !!c.version && releases.some((r) => r.version === c.version)
  const theme = c.id === 'origin-first-picture'
  const lead = c.body[0]
  const rest = c.body.slice(1)

  return (
    <div className="card chapter-card spotlight">
      {c.media ? <Media media={c.media} className="chapter-media top" /> : null}
      <p className="chapter-when mono-num">
        0{n} · {c.version ? `v${c.version}` : 'Pre-release'}
      </p>
      <h3>{c.title}</h3>
      {lead ? (
        <p>
          <Inline text={lead} />
        </p>
      ) : null}
      {rest.length ? (
        <details className="fold small">
          <summary>
            <span>More context ({rest.length})</span>
          </summary>
          {rest.map((p, i) => (
            <p key={i}>
              <Inline text={p} />
            </p>
          ))}
        </details>
      ) : null}
      {srcs.length || feature || hasPage || theme ? (
        <ul className="chapter-chips" aria-label="Links for this step">
          {srcs.map((s) =>
            s.url ? (
              <li key={s.id}>
                <a className="lchip source" href={s.url} target="_blank" rel="noopener noreferrer">
                  <small>Source</small>
                  {s.title}
                  {s.by ? <span className="by"> · {s.by}</span> : null}
                  <span aria-hidden="true"> ↗</span>
                  <span className="sr-only"> (opens in a new tab)</span>
                </a>
              </li>
            ) : (
              <li key={s.id}>
                <SectionLink to="/origin" id={`src-${s.id}`} className="lchip source">
                  <small>Source</small>
                  {s.title}
                </SectionLink>
              </li>
            ),
          )}
          {hasPage ? (
            <li>
              <Link className="lchip" to="/releases/$version" params={{ version: c.version! }}>
                <small>Release</small>v{c.version} <span aria-hidden="true">→</span>
              </Link>
            </li>
          ) : null}
          {feature ? (
            <li>
              <SectionLink to="/features" id={feature.slug} className="lchip">
                <small>Feature</small>
                {feature.title} <span aria-hidden="true">→</span>
              </SectionLink>
            </li>
          ) : null}
          {theme ? (
            <li>
              <Link className="lchip" to="/themes" hash="t-retro">
                <small>Theme</small>Retro <span aria-hidden="true">→</span>
              </Link>
            </li>
          ) : null}
        </ul>
      ) : null}
    </div>
  )
}

export function Origin() {
  const used = sources.filter((s) => s.status !== 'idea')
  const ideas = sources.filter((s) => s.status === 'idea')
  return (
    <>
      {chapters.length ? (
        <Timeline
          label="How RWall came to be"
          data={chapters.map((c, i) => ({ id: c.id, title: chapterLabel(c, i + 1), content: <ChapterContent c={c} n={i + 1} /> }))}
        />
      ) : null}

      {used.length ? (
        <div className="subsection">
          <Heading level={2} id="sources">
            Sources behind the features
          </Heading>
          <ul className="source-list">
            {used.map((s) => (
              <SourceItem key={s.id} s={s} />
            ))}
          </ul>
        </div>
      ) : null}

      {journey.length ? (
        <div className="subsection">
          <Heading level={2} id="trials">
            Trials and fixes
          </Heading>
          <ol className="journey">
            {journey.map((j) => (
              <JourneyItem key={j.slug} j={j} />
            ))}
          </ol>
        </div>
      ) : null}

      {ideas.length ? (
        <div className="subsection">
          <Heading level={2} id="ideas">
            Ideas not built yet
          </Heading>
          <ul className="source-list">
            {ideas.map((s) => (
              <SourceItem key={s.id} s={s} />
            ))}
          </ul>
        </div>
      ) : null}

      <div className="subsection">
        <Heading level={2} id="credits">
          Credits
        </Heading>
        {credits.length ? (
          <ul className="credit-list">
            {credits.map((c) => (
              <li key={c.id} className="card spotlight">
                <div className="credit-top">
                  <b>
                    <a href={c.url} target="_blank" rel="noopener noreferrer">
                      {c.what}
                      <span className="sr-only"> (opens in a new tab)</span>
                    </a>
                  </b>
                  <span className="meta">
                    <span>by {c.by}</span>
                    {c.license ? (
                      <>
                        <span className="sep" aria-hidden="true">·</span>
                        {creditLicenseUrls[c.id] ? (
                          <a className="mono-num" href={creditLicenseUrls[c.id]} target="_blank" rel="noopener noreferrer">
                            {c.license}
                            <span className="sr-only"> licence (opens in a new tab)</span>
                          </a>
                        ) : (
                          <span className="mono-num">{c.license}</span>
                        )}
                      </>
                    ) : null}
                  </span>
                </div>
                <p>{c.usedFor}</p>
              </li>
            ))}
          </ul>
        ) : (
          <p className="empty">Credits are on their way.</p>
        )}
      </div>
    </>
  )
}
