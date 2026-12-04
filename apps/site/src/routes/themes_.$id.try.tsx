import { createFileRoute, Link, notFound } from '@tanstack/react-router'
import { AddToRwall, AddToRwallNote } from '../components/AddToRwall'
import { DownloadButton } from '../components/DownloadButton'
import { LivePreview } from '../components/LivePreview'
import { themes } from '../content/themes'
import { seo } from '../lib/seo'

// /themes/<id>/try: one theme, live (from "Try it" on its card). Not nested in /themes,
// which has no outlet: the trailing underscore keeps it a page of its own.
export const Route = createFileRoute('/themes_/$id/try')({
  loader: ({ params }) => {
    const theme = themes.find((t) => t.id === params.id)
    if (!theme) throw notFound()
    return { id: theme.id }
  },
  head: ({ loaderData }) => {
    const t = themes.find((x) => x.id === loaderData?.id)
    return seo(
      t ? `Try ${t.name}` : 'Try a theme',
      t
        ? `${t.name}, live in your browser: pick a time of day and the weather. RWall's own engine runs on your computer.`
        : 'Try an RWall theme live in your browser.',
      t?.thumbs.day,
    )
  },
  component: TryTheme,
})

function TryTheme() {
  const { id } = Route.useLoaderData()
  const t = themes.find((x) => x.id === id)!
  return (
    <div className="try-page">
      <div className="wrap try-top">
        <nav className="crumbs" aria-label="Breadcrumb">
          <Link to="/themes">Themes</Link> <span aria-hidden="true">/</span>{' '}
          <Link to="/themes" hash={`t-${t.id}`}>
            {t.name}
          </Link>{' '}
          <span aria-hidden="true">/</span> <span>Try it</span>
        </nav>
        <header className="page-head">
          <p className="eyebrow">Try it live</p>
          <h1>{t.name}</h1>
          <p className="lede">
            RWall's own engine, running in your browser. Use the panel like the widget on the desktop:
            drag the timeline, press Fast or Auto, pick the weather.
            {t.hasMask ? '' : ' This theme has no mask yet, so its water and trees stay still.'}
          </p>
        </header>
      </div>
      {/* wider than the text column: the picture is the point of this page */}
      <div className="live-wide">
        <LivePreview key={t.id} theme={t} />
      </div>
      <div className="wrap try-foot">
        <div>
        <div className="try-add">
          <AddToRwall kind="theme" id={t.id} file={t.file} />
          <DownloadButton file={t.file} sizeBytes={t.sizeBytes} label="Download pack" />
        </div>
        <AddToRwallNote />
        </div>
        <p className="note">
          Then <Link to="/themes" hash="attach">attach it</Link> in rwall Settings. New to RWall?{' '}
          <Link to="/" hash="install">
            Install it first
          </Link>
          .
        </p>
      </div>
    </div>
  )
}
