import type { ReactNode } from 'react'

/**
 * A section heading with its own anchor: the heading carries the id, and a small "#" link
 * next to it points at that id, so every section can be linked to directly.
 */
export function Heading({
  level,
  id,
  children,
  label,
  className,
  target,
}: {
  level: 2 | 3 | 4
  id: string
  children: ReactNode
  /** the section's name for the anchor's accessible label, when children are not plain text */
  label?: string
  className?: string
  /** the id the "#" link points at, when the section around the heading carries the id (defaults to id) */
  target?: string
}) {
  const Tag = `h${level}` as 'h2' | 'h3' | 'h4'
  const name = label ?? (typeof children === 'string' ? children : 'this section')
  return (
    <Tag id={id} className={className ? `anchored ${className}` : 'anchored'}>
      {children}
      <a className="anchor" href={`#${target ?? id}`} aria-label={`Link to ${name}`}>
        #
      </a>
    </Tag>
  )
}
