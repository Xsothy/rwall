import { createFileRoute, Link } from '@tanstack/react-router'
import { FeatureSection, featureIconPath } from '../components/FeatureSection'
import { features } from '../content/features'
import { seo } from '../lib/seo'

export const Route = createFileRoute('/features')({
  head: () =>
    seo('Features', 'Everything RWall does, each with a step-by-step walkthrough of how it works and how it was built.'),
  component: Features,
})

function Features() {
  return (
    <div className="wrap page features-page">
      <nav className="crumbs" aria-label="Breadcrumb">
        <Link to="/">Home</Link> <span aria-hidden="true">/</span> <span>Features</span>
      </nav>
      <header className="page-head">
        <p className="eyebrow">Features</p>
        <h1>Everything that moves, up close.</h1>
        <p className="meta mono-num">
          <span>{features.length} capabilities</span>
          <span className="sep" aria-hidden="true">·</span>
          <span>Live clips &amp; step-by-step walkthroughs</span>
        </p>
      </header>
      {features.length ? (
        <>
          <nav className="jump" aria-label="Features">
            <ul className="icon-jump">
              {features.map((f) => (
                <li key={f.slug}>
                  <a href={`#${f.slug}`} className="chip">
                    <svg viewBox="0 0 24 24" aria-hidden="true">
                      <path d={featureIconPath(f.slug)} />
                    </svg>
                    {f.title}
                  </a>
                </li>
              ))}
            </ul>
          </nav>
          <div className="feature-list">
            {features.map((f) => (
              <FeatureSection key={f.slug} feature={f} />
            ))}
          </div>
        </>
      ) : (
        <p className="empty">Feature walkthroughs are on their way.</p>
      )}
    </div>
  )
}
