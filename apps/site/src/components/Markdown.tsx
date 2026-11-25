import type { ReactNode } from 'react'
import { CodeBlock } from './CodeBlock'
import { Inline } from './Inline'

// A tiny Markdown subset for the docs this site ships (headings, paragraphs, lists, tables,
// fenced code). Text is never injected as HTML.

const LANGS = ['toml', 'text', 'bat', 'bash'] as const
type Lang = (typeof LANGS)[number]

function cells(line: string) {
  return line
    .trim()
    .replace(/^\||\|$/g, '')
    .split('|')
    .map((c) => c.trim())
}

export function Markdown({ source, headingOffset = 1 }: { source: string; headingOffset?: number }) {
  const lines = source.replace(/\r\n/g, '\n').split('\n')
  const out: ReactNode[] = []
  let i = 0
  let k = 0
  while (i < lines.length) {
    const line = lines[i]
    if (!line.trim()) {
      i++
      continue
    }
    const fence = line.match(/^```(\w*)/)
    if (fence) {
      const body: string[] = []
      i++
      while (i < lines.length && !lines[i].startsWith('```')) body.push(lines[i++])
      i++
      const lang = (LANGS as readonly string[]).includes(fence[1]) ? (fence[1] as Lang) : 'text'
      out.push(<CodeBlock key={k++} code={{ lang, text: body.join('\n') }} />)
      continue
    }
    const h = line.match(/^(#{1,6})\s+(.*)$/)
    if (h) {
      const level = Math.min(6, h[1].length + headingOffset)
      const Tag = `h${level}` as 'h2'
      out.push(
        <Tag key={k++}>
          <Inline text={h[2]} />
        </Tag>,
      )
      i++
      continue
    }
    if (line.trim().startsWith('|')) {
      const rows: string[] = []
      while (i < lines.length && lines[i].trim().startsWith('|')) rows.push(lines[i++])
      const head = cells(rows[0])
      const body = rows.slice(2).map(cells)
      out.push(
        <div className="table-wrap" key={k++}>
          <table>
            <thead>
              <tr>
                {head.map((c, j) => (
                  <th key={j}>
                    <Inline text={c} />
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {body.map((r, j) => (
                <tr key={j}>
                  {r.map((c, m) => (
                    <td key={m}>
                      <Inline text={c} />
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>,
      )
      continue
    }
    if (/^\s*[-*]\s+/.test(line)) {
      const items: string[] = []
      while (i < lines.length && (/^\s*[-*]\s+/.test(lines[i]) || (/^\s{2,}\S/.test(lines[i]) && items.length))) {
        if (/^\s*[-*]\s+/.test(lines[i])) items.push(lines[i].replace(/^\s*[-*]\s+/, ''))
        else items[items.length - 1] += ' ' + lines[i].trim()
        i++
      }
      out.push(
        <ul key={k++}>
          {items.map((t, j) => (
            <li key={j}>
              <Inline text={t} />
            </li>
          ))}
        </ul>,
      )
      continue
    }
    const para: string[] = []
    while (i < lines.length && lines[i].trim() && !/^(```|#{1,6}\s|\s*[-*]\s+|\s*\|)/.test(lines[i])) para.push(lines[i++].trim())
    out.push(
      <p key={k++}>
        <Inline text={para.join(' ')} />
      </p>,
    )
  }
  return <div className="prose">{out}</div>
}
