import { useState } from 'react'
import type { CodeBlock as Code } from '../content/types'

function Block({ code }: { code: Code }) {
  const [copied, setCopied] = useState(false)
  async function copy() {
    try {
      await navigator.clipboard.writeText(code.text)
      setCopied(true)
      setTimeout(() => setCopied(false), 1500)
    } catch {
      /* clipboard blocked: the text can still be selected by hand */
    }
  }
  return (
    <div className="codeblock">
      <div className="codeblock-bar">
        <span>{code.lang}</span>
        <button type="button" className="btn small" onClick={copy}>
          {copied ? 'Copied' : 'Copy'}
        </button>
      </div>
      <pre tabIndex={0}>
        <code>{code.text}</code>
      </pre>
    </div>
  )
}

/**
 * A code snippet. With `summary` it is folded away in a <details> (closed unless `open`), so a
 * how-to reads Settings-first and the file is there for anyone who wants it.
 */
export function CodeBlock({ code }: { code: Code }) {
  if (!code.summary) return <Block code={code} />
  return (
    <details className="code-fold" open={code.open || undefined}>
      <summary>
        <span>{code.summary}</span>
      </summary>
      <Block code={code} />
    </details>
  )
}
