import { useEffect, useState } from 'react'
import { themes } from '../content/themes'
import {
  EXCLUDE_OPTIONS,
  INCLUDE_OPTIONS,
  PERSPECTIVE_OPTIONS,
  SKY_OPTIONS,
  STYLE_OPTIONS,
  buildAllPrompts,
  createPromptConfig,
  type PromptConfig,
  type PromptExclude,
  type PromptInclude,
} from '../lib/scenePrompts'

type Props = {
  open: boolean
  initial?: Partial<PromptConfig>
  onClose: () => void
}

export function PromptWizard({ open, initial, onClose }: Props) {
  const [cfg, setCfg] = useState<PromptConfig>(() => createPromptConfig(initial))
  const [activeSlot, setActiveSlot] = useState(0)
  const [copied, setCopied] = useState(false)

  useEffect(() => {
    if (open) {
      setCfg(createPromptConfig(initial))
      setActiveSlot(0)
      setCopied(false)
    }
  }, [open, initial])

  useEffect(() => {
    if (!open) return
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose()
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [open, onClose])

  if (!open) return null

  const outputs = buildAllPrompts(cfg)
  const [slotLabel, slotText] = outputs[activeSlot] ?? outputs[0]
  const skyOpt = SKY_OPTIONS.find((s) => s.id === cfg.sky)

  function toggleInclude(id: PromptInclude) {
    setCfg((c) => ({
      ...c,
      include: c.include.includes(id) ? c.include.filter((x) => x !== id) : [...c.include, id],
    }))
  }

  function toggleExclude(id: PromptExclude) {
    setCfg((c) => ({
      ...c,
      exclude: c.exclude.includes(id) ? c.exclude.filter((x) => x !== id) : [...c.exclude, id],
    }))
  }

  async function copyActive() {
    try {
      await navigator.clipboard.writeText(slotText)
      setCopied(true)
      setTimeout(() => setCopied(false), 1600)
    } catch {
      /* ignore clipboard error */
    }
  }

  return (
    <div className="pw-scrim" role="presentation" onClick={onClose}>
      <div
        className="pw-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="pw-title"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="pw-head">
          <div>
            <h2 id="pw-title">Prompt Wizard</h2>
            <p className="pw-sub">Pick style, perspective, sky, and elements to build tailored Day, Dawn, Dusk, Night, and Mask prompts.</p>
          </div>
          <button type="button" className="btn small" onClick={onClose} aria-label="Close Prompt Wizard">
            Close
          </button>
        </div>

        <div className="pw-body">
          <div className="pw-row pw-presets">
            <label htmlFor="pw-preset">Load from theme</label>
            <select
              id="pw-preset"
              value=""
              onChange={(e) => {
                const t = themes.find((x) => x.id === e.target.value)
                if (t?.prompt) {
                  setCfg(createPromptConfig({ ...t.prompt, category: t.category ?? t.prompt.category }))
                }
              }}
            >
              <option value="">— Pick a theme preset —</option>
              {themes.map((t) => (
                <option key={t.id} value={t.id}>
                  {t.name} {t.category ? `(${t.category})` : ''}
                </option>
              ))}
            </select>
          </div>

          <div className="pw-row">
            <label htmlFor="pw-scene">Scene idea {cfg.category ? <span className="pw-cat">· {cfg.category}</span> : null}</label>
            <textarea
              id="pw-scene"
              rows={2}
              value={cfg.scene}
              onChange={(e) => setCfg({ ...cfg, scene: e.target.value })}
              placeholder="Describe what is in the scene..."
            />
          </div>

          <div className="pw-row">
            <span className="pw-label">Art style</span>
            <div className="pw-chips">
              {STYLE_OPTIONS.map((s) => (
                <button
                  key={s.id}
                  type="button"
                  className="pw-chip"
                  aria-pressed={cfg.style === s.id}
                  onClick={() => setCfg({ ...cfg, style: s.id })}
                >
                  {s.label}
                </button>
              ))}
            </div>
            {cfg.style === 'custom' && (
              <input
                type="text"
                className="pw-input"
                value={cfg.customStyle ?? ''}
                onChange={(e) => setCfg({ ...cfg, customStyle: e.target.value })}
                placeholder="e.g. isometric voxel art, oil painting, Studio Ghibli gouache..."
              />
            )}
          </div>

          <div className="pw-grid">
            <div className="pw-row">
              <span className="pw-label">Perspective &amp; angle</span>
              <div className="pw-chips">
                {PERSPECTIVE_OPTIONS.map((p) => (
                  <button
                    key={p.id}
                    type="button"
                    className="pw-chip"
                    aria-pressed={cfg.perspective === p.id}
                    title={p.note}
                    onClick={() => setCfg({ ...cfg, perspective: p.id })}
                  >
                    {p.label}
                  </button>
                ))}
              </div>
            </div>

            <div className="pw-row">
              <span className="pw-label">Sky &amp; horizon</span>
              <div className="pw-chips">
                {SKY_OPTIONS.map((s) => (
                  <button
                    key={s.id}
                    type="button"
                    className="pw-chip"
                    aria-pressed={cfg.sky === s.id}
                    onClick={() => setCfg({ ...cfg, sky: s.id })}
                  >
                    {s.label}
                  </button>
                ))}
              </div>
              {skyOpt && skyOpt.horizonPct > 0 && (
                <p className="pw-hint">Tip: Set RWall’s Sky line to ~{skyOpt.horizonPct}% so the water’s perspective matches the picture.</p>
              )}
            </div>
          </div>

          <div className="pw-row">
            <span className="pw-label">Include in scene</span>
            <div className="pw-chips">
              {INCLUDE_OPTIONS.map((o) => (
                <button
                  key={o.id}
                  type="button"
                  className="pw-chip"
                  aria-pressed={cfg.include.includes(o.id)}
                  onClick={() => toggleInclude(o.id)}
                >
                  {o.label}
                </button>
              ))}
            </div>
          </div>

          <div className="pw-row">
            <span className="pw-label">Keep out (for clean animation)</span>
            <div className="pw-chips">
              {EXCLUDE_OPTIONS.map((o) => (
                <button
                  key={o.id}
                  type="button"
                  className="pw-chip"
                  aria-pressed={cfg.exclude.includes(o.id)}
                  onClick={() => toggleExclude(o.id)}
                >
                  {o.label}
                </button>
              ))}
              <button
                type="button"
                className="pw-chip"
                aria-pressed={cfg.resolution === 'high-res'}
                onClick={() =>
                  setCfg({ ...cfg, resolution: cfg.resolution === 'high-res' ? '3840x2160' : 'high-res' })
                }
                title="Switch between '3840x2160' and 'high resolution'"
              >
                {cfg.resolution === 'high-res' ? 'Size: High resolution' : 'Size: 3840x2160'}
              </button>
            </div>
          </div>

          <div className="pw-out">
            <div className="pw-tabs">
              {outputs.map(([label], i) => (
                <button
                  key={label}
                  type="button"
                  className={i === activeSlot ? 'btn small primary' : 'btn small'}
                  onClick={() => {
                    setActiveSlot(i)
                    setCopied(false)
                  }}
                >
                  {label}
                </button>
              ))}
              <button type="button" className="btn small pw-copy-btn" onClick={copyActive}>
                {copied ? `Copied ${slotLabel}` : `Copy ${slotLabel} prompt`}
              </button>
            </div>
            <pre className="pw-pre">{slotText}</pre>
          </div>
        </div>
      </div>
    </div>
  )
}
