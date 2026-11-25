import type { Step } from '../content/types'
import { CodeBlock } from './CodeBlock'
import { Inline } from './Inline'
import { Media } from './Media'

export function StepList({ steps, level = 3 }: { steps: Step[]; level?: 3 | 4 }) {
  const H = level === 4 ? 'h4' : 'h3'
  return (
    <ol className="steps">
      {steps.map((s, i) => (
        <li key={i} className="step">
          <div className="step-num" aria-hidden="true">
            {i + 1}
          </div>
          <div className="step-body">
            <H className="step-title">{s.title}</H>
            {s.body.map((p, j) => (
              <p key={j}>
                <Inline text={p} />
              </p>
            ))}
            {s.code ? <CodeBlock code={s.code} /> : null}
            {s.media?.length ? (
              <div className={s.media.length > 1 ? 'step-media two' : 'step-media'}>
                {s.media.map((m, k) => (
                  <Media key={k} media={m} />
                ))}
              </div>
            ) : null}
          </div>
        </li>
      ))}
    </ol>
  )
}
