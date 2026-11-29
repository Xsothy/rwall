import { createFileRoute } from '@tanstack/react-router'
import { CodeBlock } from '../components/CodeBlock'
import { Heading } from '../components/Heading'
import { Inline } from '../components/Inline'
import { MakeTheme } from '../components/MakeTheme'
import { Markdown } from '../components/Markdown'
import { ThemeCard } from '../components/ThemeCard'
import { installSections } from '../content/install'
import { themes } from '../content/themes'
import { seo } from '../lib/seo'

// The pack format spec lives in docs/ (owned by the themes step). It is read at build time
// and shown here; if the file is missing the section is simply left out.
const docs = import.meta.glob('../../docs/theme-pack-format.md', { query: '?raw', import: 'default', eager: true }) as Record<
  string,
  string
>
const packFormat = Object.values(docs)[0]

// The owner's Telegram, for theme ideas (the owner asked for it on this page).
const TELEGRAM = { handle: '@sothy_l', url: 'https://t.me/sothy_l' }

export const Route = createFileRoute('/themes')({
  head: () => seo('Themes', 'RWall wallpaper themes: four pictures of one scene for dawn, day, dusk and night, ready to download.'),
  component: Themes,
})

function openPackFormat() {
  const d = document.querySelector<HTMLDetailsElement>('#pack-format details')
  if (d) d.open = true
}

function Themes() {
  const attach = installSections.find((s) => s.id === 'theme')
  return (
    <div className="wrap page">
      <header className="page-head">
        <p className="eyebrow">Themes</p>
        <h1>One scene, four times of day.</h1>
        <p className="lede">
          Each theme is one scene in four pictures (dawn, day, dusk and night) that RWall blends along the sun. Themes
          marked <span className="badge moves">moves</span> include a mask, so their water and trees move: pick{' '}
          <b>Mask</b> on a card to see it.
        </p>
        <p>
          <a href="#attach">How to attach a theme</a>
          {packFormat ? (
            <>
              {' · '}
              <a href="#pack-format" onClick={openPackFormat}>
                Theme pack format
              </a>
            </>
          ) : null}
        </p>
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
        <section id="attach" aria-labelledby="attach-h">
          {/* old links to /#theme */}
          <span id="theme" aria-hidden="true" />
          <Heading level={2} id="attach-h" target="attach" label="Attach a theme">
            {attach.title}
          </Heading>
          {attach.intro ? (
            <p className="callout-note">
              <Inline text={attach.intro} />
            </p>
          ) : null}
          <ol className="steps">
            {attach.steps.map((s, i) => (
              <li key={i} className="step">
                <div className="step-num" aria-hidden="true">
                  {i + 1}
                </div>
                <div className="step-body">
                  <h3 className="step-title">{s.title}</h3>
                  {s.body.map((p, j) => (
                    <p key={j}>
                      <Inline text={p} />
                    </p>
                  ))}
                  {s.code ? <CodeBlock code={s.code} /> : null}
                </div>
              </li>
            ))}
          </ol>
        </section>
      ) : null}

      {packFormat ? (
        <section id="pack-format" className="pack-format" aria-labelledby="pack-format-h">
          <details>
            <summary>
              <h2 id="pack-format-h">Theme pack format</h2>
              <span>What is inside a theme zip, for anyone making their own pack.</span>
            </summary>
            <Markdown source={packFormat.replace(/^#\s+.*\n/, '')} headingOffset={1} />
          </details>
        </section>
      ) : null}
    </div>
  )
}
