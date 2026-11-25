import type { ChangeItem, Release } from '../content/types'
import { Inline } from './Inline'

// Lines the owner starts with an emoji already carry their own marker, so they drop the bullet.
const startsWithEmoji = (t: string) => /^\p{Extended_Pictographic}/u.test(t)

function Item({ item }: { item: ChangeItem }) {
  if (typeof item === 'string')
    return (
      <li className={startsWithEmoji(item) ? 'emoji' : undefined}>
        <Inline text={item} />
      </li>
    )
  return (
    <li className={startsWithEmoji(item.text) ? 'emoji' : undefined}>
      <Inline text={item.text} />
      <ul>
        {item.items.map((s, i) => (
          <li key={i}>
            <Inline text={s} />
          </li>
        ))}
      </ul>
    </li>
  )
}

/** A release's changelog in the owner's words: intro lines, sections (with nested points), outro, note. */
export function Changelog({ release: r }: { release: Release }) {
  return (
    <div className="changelog">
      {r.intro?.map((p, i) => (
        <p key={`i${i}`}>
          <Inline text={p} />
        </p>
      ))}
      {r.sections.map((s, i) => (
        <section key={i}>
          {s.heading ? <h4>{s.heading}</h4> : null}
          {s.items.length ? (
            <ul>
              {s.items.map((it, j) => (
                <Item key={j} item={it} />
              ))}
            </ul>
          ) : null}
        </section>
      ))}
      {r.outro?.map((p, i) => (
        <p key={`o${i}`} className="outro">
          <Inline text={p} />
        </p>
      ))}
      {r.note ? (
        <p className="note">
          <Inline text={r.note} />
        </p>
      ) : null}
    </div>
  )
}
