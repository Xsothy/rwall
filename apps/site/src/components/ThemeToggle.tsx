import { useEffect, useState } from 'react'

type Mode = 'auto' | 'light' | 'dark'
const KEY = 'rwall-site-theme'

/** Runs in <head> before first paint so a stored choice never flashes. */
export const themeBootScript = `try{var t=localStorage.getItem('${KEY}');if(t==='light'||t==='dark')document.documentElement.setAttribute('data-theme',t)}catch(e){}`

function read(): Mode {
  try {
    const v = localStorage.getItem(KEY)
    return v === 'light' || v === 'dark' ? v : 'auto'
  } catch {
    return 'auto'
  }
}

function apply(m: Mode) {
  const el = document.documentElement
  if (m === 'auto') el.removeAttribute('data-theme')
  else el.setAttribute('data-theme', m)
  try {
    if (m === 'auto') localStorage.removeItem(KEY)
    else localStorage.setItem(KEY, m)
  } catch {
    /* storage blocked: the choice lasts for this page only */
  }
}

const LABEL: Record<Mode, string> = { auto: 'Auto', light: 'Light', dark: 'Dark' }
const NEXT: Record<Mode, Mode> = { auto: 'light', light: 'dark', dark: 'auto' }

export function ThemeToggle() {
  const [mode, setMode] = useState<Mode>('auto')
  useEffect(() => setMode(read()), [])
  return (
    <button
      type="button"
      className="theme-toggle"
      onClick={() => {
        const n = NEXT[mode]
        apply(n)
        setMode(n)
      }}
      aria-label={`Colour theme: ${LABEL[mode]}. Switch to ${LABEL[NEXT[mode]]}`}
      title={`Theme: ${LABEL[mode]}`}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        {mode === 'light' ? (
          <>
            <circle cx="12" cy="12" r="4" />
            <path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" />
          </>
        ) : mode === 'dark' ? (
          <path d="M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5Z" />
        ) : (
          <>
            <circle cx="12" cy="12" r="8" />
            <path d="M12 4a8 8 0 0 1 0 16Z" fill="currentColor" />
          </>
        )}
      </svg>
      <span className="theme-toggle-label">{LABEL[mode]}</span>
    </button>
  )
}
