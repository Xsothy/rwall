import { createFileRoute, Link, notFound } from '@tanstack/react-router'
import { AddToRwall, AddToRwallNote } from '../components/AddToRwall'
import { DownloadButton } from '../components/DownloadButton'
import { LivePreview } from '../components/LivePreview'
import { themes } from '../content/themes'
import { seo } from '../lib/seo'

// /themes/<id>/try: one theme, live (from "Try it" on its card).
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
          <span aria-hidden="true">/</span> <span>Live preview</span>
        </nav>

        <div className="try-header-bar">
          <div>
            <h1>{t.name}</h1>
            <p className="meta mono-num">
              <span>Live browser preview</span>
              <span className="sep" aria-hidden="true">·</span>
              <span>{t.hasMask ? 'Animated mask' : '4 sky stages'}</span>
              <span className="sep" aria-hidden="true">·</span>
              <span>Drag timeline · Pick weather · Fullscreen</span>
            </p>
          </div>
          <div className="try-add">
            <AddToRwall kind="theme" id={t.id} file={t.file} />
            <DownloadButton file={t.file} sizeBytes={t.sizeBytes} showMeta={false} label="Download" />
          </div>
        </div>
      </div>

      {/* Full-width cinema preview stage */}
      <div className="live-wide">
        <LivePreview key={t.id} theme={t} />
      </div>

      {/* Quick Theme Switcher Strip */}
      <div className="wrap try-switcher-wrap">
        <div className="try-switcher-head">
          <span className="kicker-meta mono-num">Switch theme ({themes.length})</span>
          <Link to="/themes" className="more-link">
            All themes →
          </Link>
        </div>
        <nav className="try-switcher" aria-label="Switch live theme">
          {themes.map((item) => (
            <Link
              key={item.id}
              to="/themes/$id/try"
              params={{ id: item.id }}
              className={item.id === t.id ? 'try-thumb active' : 'try-thumb'}
              aria-current={item.id === t.id ? 'page' : undefined}
            >
              <img src={item.thumbs.day} alt="" width={160} height={90} loading="lazy" decoding="async" />
              <span>{item.name}</span>
            </Link>
          ))}
        </nav>

        <div className="try-foot-compact">
          <AddToRwallNote />
          <div className="attach-flow" aria-label="How to use this theme">
            <span className="attach-node">Download .zip</span>
            <span className="attach-sep" aria-hidden="true">→</span>
            <span className="attach-node">Settings · Pictures</span>
            <span className="attach-sep" aria-hidden="true">→</span>
            <span className="attach-node">+ New scene</span>
            <Link to="/" hash="install" className="attach-link">
              Install RWall →
            </Link>
          </div>
        </div>
      </div>
    </div>
  )
}
