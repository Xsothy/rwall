import { useEffect, useState } from 'react'

type Theme = 'light' | 'dark'
const KEY = 'rwall-site-theme'
const MASK_ID = 'rwall-theme-moon-mask'

/** Runs in <head> before first paint so a stored choice never flashes. */
export const themeBootScript = `try{var t=localStorage.getItem('${KEY}');if(t==='light'||t==='dark')document.documentElement.setAttribute('data-theme',t)}catch(e){}`

function resolveInitial(): Theme {
  if (typeof window === 'undefined') return 'dark'
  try {
    const saved = localStorage.getItem(KEY)
    if (saved === 'light' || saved === 'dark') return saved
  } catch {
    /* ignore */
  }
  return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'
}

function applyTheme(next: Theme) {
  document.documentElement.setAttribute('data-theme', next)
  try {
    localStorage.setItem(KEY, next)
  } catch {
    /* storage blocked: choice lasts for this page only */
  }
}

export function ThemeToggle() {
  const [theme, setTheme] = useState<Theme>('dark')

  useEffect(() => {
    setTheme(resolveInitial())
  }, [])

  const isDark = theme === 'dark'
  const toggle = () => {
    const next: Theme = isDark ? 'light' : 'dark'
    applyTheme(next)
    setTheme(next)
  }

  return (
    <button
      type="button"
      className="theme-toggle"
      aria-pressed={isDark}
      onClick={toggle}
      aria-label={isDark ? 'Switch to light theme' : 'Switch to dark theme'}
      title={isDark ? 'Switch to light theme' : 'Switch to dark theme'}
    >
      <svg className="theme-icon" viewBox="0 0 24 24" aria-hidden="true">
        <defs>
          <mask id={MASK_ID}>
            <rect width="24" height="24" fill="white" />
            <circle className="moon-cutout" cx="16.5" cy="8.5" r="6" fill="black" />
          </mask>
        </defs>
        <circle className="sun-core" cx="12" cy="12" r="5" fill="currentColor" mask={`url(#${MASK_ID})`} />
        <g className="sun-rays" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round">
          <line x1="12" y1="2.2" x2="12" y2="4.4" />
          <line x1="12" y1="19.6" x2="12" y2="21.8" />
          <line x1="2.2" y1="12" x2="4.4" y2="12" />
          <line x1="19.6" y1="12" x2="21.8" y2="12" />
          <line x1="5.07" y1="5.07" x2="6.63" y2="6.63" />
          <line x1="17.37" y1="17.37" x2="18.93" y2="18.93" />
          <line x1="5.07" y1="18.93" x2="6.63" y2="17.37" />
          <line x1="17.37" y1="6.63" x2="18.93" y2="5.07" />
        </g>
      </svg>
      <span className="theme-toggle-label">{isDark ? 'Dark' : 'Light'}</span>
    </button>
  )
}
