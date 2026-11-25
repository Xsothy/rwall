import { Fragment, type ReactNode } from 'react'

/**
 * Plain text with `code` spans (backticks), **bold** and links to this site's own pages,
 * written [text](/path). Nothing else is interpreted.
 */
export function Inline({ text }: { text: string }) {
  const out: ReactNode[] = []
  text.split(/(`[^`]+`|\*\*[^*]+?\*\*|\[[^\]]+\]\(\/[^)\s]*\))/g).forEach((part, i) => {
    if (!part) return
    const link = part.match(/^\[([^\]]+)\]\((\/[^)\s]*)\)$/)
    if (link) {
      out.push(
        <a key={i} href={link[2]}>
          <Inline text={link[1]} />
        </a>,
      )
      return
    }
    if (part.length > 1 && part.startsWith('`') && part.endsWith('`')) out.push(<code key={i}>{part.slice(1, -1)}</code>)
    else if (part.length > 4 && part.startsWith('**') && part.endsWith('**'))
      out.push(
        <strong key={i}>
          <Inline text={part.slice(2, -2)} />
        </strong>,
      )
    else out.push(<Fragment key={i}>{part}</Fragment>)
  })
  return <>{out}</>
}
