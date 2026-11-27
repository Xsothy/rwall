import { Link } from '@tanstack/react-router'
import { shipped as releases } from '../content/releases'
import { site } from '../content/site'
import { sources } from '../content/sources'
import type { Feature } from '../content/types'
import { DayCycle } from './DayCycle'
import { Heading } from './Heading'
import { Media } from './Media'
import { SectionLink } from './SectionLink'
import { SourceLink } from './SourceLink'
import { StepList } from './StepList'

/** One feature on the features page (/features#<slug>): cover, title, summary, sources, and the full walkthrough folded away. */
export function FeatureSection({ feature: f }: { feature: Feature }) {
  const used = (f.sourceIds ?? []).map((id) => sources.find((s) => s.id === id)).filter((s) => !!s)
  const sinceHasPage = !!f.since && releases.some((r) => r.version === f.since)
  return (
    <article className="feature-block" aria-labelledby={f.slug}>
      <div className="feature-top">
        <div className="feature-visual">
          {f.interactive === 'day-cycle' ? <DayCycle headingLevel={4} /> : <Media media={f.cover} className="feature-cover" />}
        </div>
        <div className="feature-text">
          <Heading level={3} id={f.slug}>
            {f.title}
          </Heading>
          {f.since ? (
            sinceHasPage ? (
              <Link to="/releases/$version" params={{ version: f.since }} className="chip">
                since RWall {f.since}
              </Link>
            ) : (
              <span className="chip">since RWall {f.since}</span>
            )
          ) : null}
          <p className="feature-summary">{f.summary}</p>
          {used.length ? (
            <div className="feature-sources">
              <p className="feature-sources-h">Where the idea came from</p>
              <ul>
                {used.map((s) => (
                  <li key={s.id}>
                    <SourceLink source={s} />{' '}
                    <SectionLink to="/origin" id={`src-${s.id}`} className="more-link">
                      in Origin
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
          <span>How it works and how it was built</span>
          <small>
            {f.steps.length} step{f.steps.length === 1 ? '' : 's'}
          </small>
        </summary>
        <StepList steps={f.steps} level={4} />
      </details>
      {f.slug === 'settings-app' ? <p className="callout-note fps-tip">{site.performance.fpsNote}</p> : null}
    </article>
  )
}
