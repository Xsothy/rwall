import type { Source } from '../content/types'

/** A source's title (linked when it has a URL) and who made it. */
export function SourceLink({ source: s }: { source: Source }) {
  const title = s.url ? (
    <a href={s.url} target="_blank" rel="noopener noreferrer">
      {s.title}
      <span className="sr-only"> (opens in a new tab)</span>
    </a>
  ) : (
    <span>{s.title}</span>
  )
  return (
    <span className="source-link">
      <b>{title}</b>
      {s.by ? <span className="by"> by {s.by}</span> : null}
    </span>
  )
}
