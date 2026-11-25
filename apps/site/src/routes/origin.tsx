import { createFileRoute, Link } from '@tanstack/react-router'
import { Origin } from '../components/Origin'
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
  return (
    <div className="wrap page origin-page">
      <nav className="crumbs" aria-label="Breadcrumb">
        <Link to="/">Home</Link> <span aria-hidden="true">/</span> <span>Origin</span>
      </nav>
      <header className="page-head">
        <p className="eyebrow">Origin</p>
        <h1>From a game's day-night cycle to a living wallpaper.</h1>
        <p className="lede">
          How RWall grew, one idea at a time, in the order it happened. Each step links to where the idea came from and
          to the release that shipped it.
        </p>
      </header>
      {/* old links to /#story and /#origin land here */}
      <span id="story" aria-hidden="true" />
      <Origin />
    </div>
  )
}
