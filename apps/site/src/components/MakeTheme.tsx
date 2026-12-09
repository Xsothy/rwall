import { useEffect, useRef, useState } from 'react'
import { sceneGroups, type SceneIdea } from '../content/sceneIdeas'
import { MASK_PROMPT, dayPrompt, timePrompt, type PromptConfig } from '../lib/scenePrompts'
import { Heading } from './Heading'
import { PromptWizard } from './PromptWizard'

const PICKS = 'picks'
const total = sceneGroups.reduce((n, g) => n + g.scenes.length, 0)

function promptsFor(s: SceneIdea): [string, string][] {
  return [
    ['Day', dayPrompt(s.scene)],
    ['Dawn', timePrompt(s.scene, 'dawn')],
    ['Dusk', timePrompt(s.scene, 'dusk')],
    ['Night', timePrompt(s.scene, 'night')],
    ['Mask', MASK_PROMPT],
  ]
}

const MAKE_FLOW = [
  { num: '01', title: 'Pick idea', sub: `${total} scenes below`, icon: 'M12 2l2.4 7.4H22l-6.2 4.5 2.4 7.4L12 16.8l-6.2 4.5 2.4-7.4L2 9.4h7.6L12 2Z' },
  { num: '02', title: 'Generate Day', sub: 'Paste Day prompt', icon: 'M12 4v2M12 18v2M4 12h2M18 12h2M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8Z' },
  { num: '03', title: 'Dawn · Dusk · Night', sub: 'Attach Day + prompt', icon: 'M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8Z' },
  { num: '04', title: 'Generate Mask', sub: 'Optional motion layer', icon: 'M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z' },
  { num: '05', title: 'Send on Telegram', sub: 'Reviewed & listed', icon: 'M21 4 3 11l6 2 2 6 3-4 5 4 2-15zM9 13l9-6' },
] as const

/** "Make a theme": compact 5-step icon pipeline + Prompt Wizard + scene idea prompt copier + Telegram submit. */
export function MakeTheme({ telegram }: { telegram: { handle: string; url: string } }) {
  const [tab, setTab] = useState(PICKS)
  const [copied, setCopied] = useState('')
  const [wizardInitial, setWizardInitial] = useState<Partial<PromptConfig> | null>(null)
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined)
  useEffect(() => () => clearTimeout(timer.current), [])

  async function copy(text: string, key: string) {
    try {
      await navigator.clipboard.writeText(text)
      setCopied(key)
      clearTimeout(timer.current)
      timer.current = setTimeout(() => setCopied(''), 1600)
    } catch {
      /* clipboard blocked */
    }
  }

  const tabs = [{ id: PICKS, label: '★ Top picks' }, ...sceneGroups.map((g, i) => ({ id: `g${i}`, label: g.name }))]
  const list = sceneGroups.flatMap((g, i) =>
    g.scenes
      .filter((s) => (tab === PICKS ? s.rec : tab === `g${i}`))
      .map((s) => ({ ...s, category: g.name })),
  )

  return (
    <section id="make" className="card make-theme reveal" aria-labelledby="make-h">
      <div className="make-head roadmap-card-head">
        <div>
          <p className="eyebrow">Community themes</p>
          <Heading level={2} id="make-h" target="make" label="Make a theme">
            Generate a theme with AI in 5 steps.
          </Heading>
        </div>
        <button type="button" className="btn small primary" onClick={() => setWizardInitial({})}>
          Open Prompt Wizard…
        </button>
      </div>

      <ol className="make-flow" aria-label="Steps to make and submit a theme">
        {MAKE_FLOW.map((st) => (
          <li key={st.num}>
            <span className="icon-well small" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <path d={st.icon} />
              </svg>
            </span>
            <div>
              <span className="kicker-meta mono-num">{st.num}</span>
              <b>{st.title}</b>
              <small>{st.sub}</small>
            </div>
          </li>
        ))}
      </ol>

      <div className="seg make-tabs" role="group" aria-label="Scene ideas">
        {tabs.map((t) => (
          <button key={t.id} type="button" aria-pressed={tab === t.id} onClick={() => setTab(t.id)}>
            {t.label}
          </button>
        ))}
      </div>
      <p className="note mono-num" aria-live="polite">
        {list.length} {list.length === 1 ? 'scene' : 'scenes'} · {total} ideas total · click a button to copy prompt
      </p>

      <ul className="scene-grid">
        {list.map((s) => (
          <li key={s.n} className="scene">
            <div className="scene-top">
              <span className="scene-num mono-num">#{s.n}</span>
              {s.rec ? (
                <>
                  <span className="sep" aria-hidden="true">·</span>
                  <span className="scene-tag rec">Top pick</span>
                </>
              ) : null}
              {s.done ? (
                <>
                  <span className="sep" aria-hidden="true">·</span>
                  <span className="scene-tag done">Shipped</span>
                </>
              ) : null}
            </div>
            <h3>{s.title}</h3>
            <p>{s.scene}</p>
            <div className="scene-actions" role="group" aria-label={`Copy a prompt for ${s.title}`}>
              <span className="scene-copy" aria-hidden="true">
                Copy
              </span>
              {promptsFor(s).map(([label, text], i) => {
                const key = `${label}${s.n}`
                return (
                  <button
                    key={label}
                    type="button"
                    className={i === 0 ? 'btn primary small' : 'btn small'}
                    onClick={() => copy(text, key)}
                  >
                    {copied === key ? 'Copied' : label}
                  </button>
                )
              })}
              <button
                type="button"
                className="btn small"
                onClick={() =>
                  setWizardInitial({
                    scene: s.scene,
                    category: s.category,
                    ...(s.prompt ?? {}),
                  })
                }
              >
                Customize…
              </button>
            </div>
          </li>
        ))}
      </ul>

      <PromptWizard
        open={wizardInitial !== null}
        initial={wizardInitial ?? undefined}
        onClose={() => setWizardInitial(null)}
      />

      <div className="make-send">
        <p className="mono-num">4 pictures + optional mask + scene # → {telegram.handle}</p>
        <a className="btn primary" href={telegram.url} target="_blank" rel="noopener noreferrer">
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M21 4 3 11l6 2 2 6 3-4 5 4 2-15zM9 13l9-6" />
          </svg>
          Send on Telegram
          <span className="sr-only"> (opens in a new tab)</span>
        </a>
      </div>
    </section>
  )
}
