import { createFileRoute, Link } from '@tanstack/react-router'
import { CodeBlock } from '../components/CodeBlock'
import { Heading } from '../components/Heading'
import { Inline } from '../components/Inline'
import { MakeTheme } from '../components/MakeTheme'
import { Markdown } from '../components/Markdown'
import { ThemeCard } from '../components/ThemeCard'
import { installSections } from '../content/install'
import { themes } from '../content/themes'
import { seo } from '../lib/seo'

const docs = import.meta.glob('../../docs/theme-pack-format.md', { query: '?raw', import: 'default', eager: true }) as Record<
  string,
  string
>
const packFormat = Object.values(docs)[0]

const TELEGRAM = { handle: '@sothy_l', url: 'https://t.me/sothy_l' }

export const Route = createFileRoute('/themes')({
  head: () => seo('Themes', 'RWall wallpaper themes: four pictures of one scene for dawn, day, dusk and night, ready to download.'),
  component: Themes,
})

function openPackFormat() {
  const d = document.querySelector<HTMLDetailsElement>('#pack-format details')
  if (d) d.open = true
}

const ATTACH_FLOW = [
  {
    num: '01',
    title: 'Download pack',
    sub: 'Or click Add to RWall',
    icon: 'M12 4v11m0 0-4.5-4.5M12 15l4.5-4.5M5 19h14',
  },
  {
    num: '02',
    title: 'Settings · Pictures',
    sub: 'Open rwall Settings',
    icon: 'M4 6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6Zm0 9 4.5-4.5a1.5 1.5 0 0 1 2.1 0L16 16',
  },
  {
    num: '03',
    title: '+ New scene',
    sub: 'Drop folder or .zip',
    icon: 'M12 5v14M5 12h14',
  },
] as const

function Themes() {
  const attach = installSections.find((s) => s.id === 'theme')
  return (
    <div className="wrap page">
      <nav className="crumbs" aria-label="Breadcrumb">
        <Link to="/">Home</Link> <span aria-hidden="true">/</span> <span>Themes</span>
      </nav>

      <header className="page-head">
        <p className="eyebrow">Themes</p>
        <h1>One scene, four times of day.</h1>
        <p className="meta mono-num">
          <span>{themes.length} living themes</span>
          <span className="sep" aria-hidden="true">·</span>
          <a href="#attach">Attach guide</a>
          <span className="sep" aria-hidden="true">·</span>
          <a href="#make">Make a theme</a>
          {packFormat ? (
            <>
              <span className="sep" aria-hidden="true">·</span>
              <a href="#pack-format" onClick={openPackFormat}>
                Pack spec
              </a>
            </>
          ) : null}
        </p>

        {/* Visual Theme Pack Anatomy Diagram */}
        <div className="anatomy-strip" aria-label="What is inside every theme pack">
          <div className="anatomy-node">
            <span className="anatomy-dots" aria-hidden="true">
              <i style={{ background: 'var(--band-night)' }} />
              <i style={{ background: 'var(--band-dawn)' }} />
              <i style={{ background: 'var(--band-day)' }} />
              <i style={{ background: 'var(--band-dusk)' }} />
            </span>
            <div>
              <b>4 Sky Pictures</b>
              <small className="mono-num">night · dawn · day · dusk</small>
            </div>
          </div>
          <span className="anatomy-op mono-num" aria-hidden="true">+</span>
          <div className="anatomy-node">
            <span className="anatomy-dots" aria-hidden="true">
              <i style={{ background: '#e04848' }} />
              <i style={{ background: '#2dc5c5' }} />
              <i style={{ background: '#39b859' }} />
              <i style={{ background: '#3f76e6' }} />
            </span>
            <div>
              <b>1 Motion Mask</b>
              <small className="mono-num">water · falls · trees · bushes</small>
            </div>
          </div>
          <span className="anatomy-op mono-num" aria-hidden="true">=</span>
          <div className="anatomy-node accent">
            <span className="icon-well small" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <path d="M12 3 4 7.5v9L12 21l8-4.5v-9L12 3Zm0 9 8-4.5M12 12v9M12 12 4 7.5" />
              </svg>
            </span>
            <div>
              <b>1 Theme .zip</b>
              <small className="mono-num">Preview live or 1-click add</small>
            </div>
          </div>
        </div>
      </header>

      {themes.length ? (
        <div className="grid themes">
          {themes.map((t) => (
            <div key={t.id} id={`t-${t.id}`}>
              <ThemeCard theme={t} />
            </div>
          ))}
        </div>
      ) : (
        <p className="empty">Themes are on their way.</p>
      )}

      <MakeTheme telegram={TELEGRAM} />

      {attach ? (
        <section id="attach" className="reveal" aria-labelledby="attach-h">
          <span id="theme" aria-hidden="true" />
          <p className="eyebrow">How to install a pack</p>
          <Heading level={2} id="attach-h" target="attach" label="Attach a theme">
            {attach.title}
          </Heading>

          <ol className="flow-cards3">
            {ATTACH_FLOW.map((step) => (
              <li key={step.num} className="card flow-card spotlight">
                <span className="icon-well" aria-hidden="true">
                  <svg viewBox="0 0 24 24">
                    <path d={step.icon} />
                  </svg>
                </span>
                <div>
                  <span className="kicker-meta mono-num">{step.num}</span>
                  <b>{step.title}</b>
                  <small>{step.sub}</small>
                </div>
              </li>
            ))}
          </ol>

          <details className="fold install-more">
            <summary>
              <span>Detailed steps &amp; config file</span>
              <small className="mono-num">{attach.steps.length} steps</small>
            </summary>
            {attach.intro ? (
              <p className="note" style={{ marginTop: 10 }}>
                <Inline text={attach.intro} />
              </p>
            ) : null}
            <ol className="plain-steps">
              {attach.steps.map((s, i) => (
                <li key={i}>
                  <b>{s.title}.</b>{' '}
                  {s.body.map((p, j) => (
                    <span key={j}>
                      <Inline text={p} />{' '}
                    </span>
                  ))}
                  {s.code ? <CodeBlock code={s.code} /> : null}
                </li>
              ))}
            </ol>
          </details>
        </section>
      ) : null}

      {packFormat ? (
        <section id="pack-format" className="pack-format" aria-labelledby="pack-format-h">
          <details>
            <summary>
              <h2 id="pack-format-h">Theme pack format</h2>
              <span className="mono-num">.zip structure &amp; theme.toml spec</span>
            </summary>
            <Markdown source={packFormat.replace(/^#\s+.*\n/, '')} headingOffset={1} />
          </details>
        </section>
      ) : null}
    </div>
  )
}
