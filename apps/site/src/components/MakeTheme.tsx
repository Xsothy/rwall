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

/** "Make a theme": pick a scene idea, copy its prompts into an AI image generator, send the pictures on Telegram. */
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
      /* clipboard blocked: nothing to do, the button just doesn't say Copied */
    }
  }

  const tabs = [{ id: PICKS, label: '★ Good first picks' }, ...sceneGroups.map((g, i) => ({ id: `g${i}`, label: g.name }))]
  const list = sceneGroups.flatMap((g, i) =>
    g.scenes
      .filter((s) => (tab === PICKS ? s.rec : tab === `g${i}`))
      .map((s) => ({ ...s, category: g.name })),
  )

  return (
    <section id="make" className="card make-theme" aria-labelledby="make-h">
      <div className="make-head">
        <p className="eyebrow">Help make the next theme</p>
        <Heading level={2} id="make-h" target="make" label="Make a theme">
          Make a theme with AI, then send it to me.
        </Heading>
        <p className="lede">
          Pick one of {total} scene ideas, copy its prompts into your AI image tool (ChatGPT, Gemini or any other) to
          make the four pictures and the mask, and send them on Telegram. I check each one and add the good ones here as
          new themes.
        </p>
        <p style={{ marginTop: '10px' }}>
          <button
            type="button"
            className="btn small primary"
            onClick={() => setWizardInitial({})}
          >
            Open Prompt Wizard…
          </button>
        </p>
      </div>

      <ol className="steps make-steps">
        {[
          ['Pick a scene', <>Below. <b>★</b> marks a good first pick, <b>Done</b> means it is already a theme.</>],
          ['Make the Day picture', <>Click <b>Day</b> to copy its prompt and paste it into your AI image generator. Want a style? Add one to the end, like “pixel art” or “watercolour”.</>],
          ['Make Dawn, Dusk and Night', <>For each, attach your Day picture, then paste the <b>Dawn</b>, <b>Dusk</b> or <b>Night</b> prompt. Everything stays in the same place; only the light changes.</>],
          ['Make the mask', <>Attach the Day picture and paste the <b>Mask</b> prompt. The mask is what makes the water and trees move. Optional, but it helps a lot.</>],
          ['Send them to me', <>On Telegram, <b>{telegram.handle}</b>: the four pictures, the mask if you made one, and the scene's number.</>],
        ].map(([title, body], i) => (
          <li className="step" key={i}>
            <div className="step-num" aria-hidden="true">
              {i + 1}
            </div>
            <div className="step-body">
              <h3 className="step-title">{title}</h3>
              <p>{body}</p>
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
      <p className="note" aria-live="polite">
        {list.length} {list.length === 1 ? 'scene' : 'scenes'} · {total} ideas in all
      </p>

      <ul className="scene-grid">
        {list.map((s) => (
          <li key={s.n} className="scene">
            <div className="scene-top">
              <span className="scene-num">#{s.n}</span>
              {s.rec ? <span className="chip rec">★ Good first pick</span> : null}
              {s.done ? <span className="chip done">Done</span> : null}
            </div>
            <h3>{s.title}</h3>
            <p>{s.scene}</p>
            <div className="scene-actions" role="group" aria-label={`Copy a prompt for ${s.title}`}>
              <span className="scene-copy" aria-hidden="true">
                Copy prompt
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
        <p>Made one? Send the four pictures, the mask and the scene's number.</p>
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
