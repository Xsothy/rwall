import { createFileRoute, Link } from '@tanstack/react-router'
import { Origin } from '../components/Origin'
import { journey } from '../content/journey'
import { origin as chapters } from '../content/origin'
import { credits, sources } from '../content/sources'
import { seo } from '../lib/seo'

export const Route = createFileRoute('/origin')({
  head: () =>
    seo(
      'Origin',
      "How RWall grew from a game's day-night cycle into a living wallpaper: the timeline, the sources behind each feature, the trials and fixes, and the credits.",
    ),
  component: OriginPage,
})

function OriginPage() {
  const usedCount = sources.filter((s) => s.status !== 'idea').length
  return (
    <div className="wrap page origin-page">
      <nav className="crumbs" aria-label="Breadcrumb">
        <Link to="/">Home</Link> <span aria-hidden="true">/</span> <span>Origin</span>
      </nav>
      <header className="page-head">
        <p className="eyebrow">Origin</p>
        <h1>From one picture to living nature.</h1>
        <nav className="jump" aria-label="Origin sections">
          <ul className="icon-jump">
            <li>
              <a href="#story" className="chip">
                Timeline <span className="mono-num">({chapters.length})</span>
              </a>
            </li>
            <li>
              <a href="#sources" className="chip">
                Sources <span className="mono-num">({usedCount})</span>
              </a>
            </li>
            <li>
              <a href="#trials" className="chip">
                Trials &amp; fixes <span className="mono-num">({journey.length})</span>
              </a>
            </li>
            <li>
              <a href="#credits" className="chip">
                Credits <span className="mono-num">({credits.length})</span>
              </a>
            </li>
          </ul>
        </nav>
      </header>
      {/* old links to /#story and /#origin land here */}
      <span id="story" aria-hidden="true" />
      <Origin />
    </div>
  )
}
