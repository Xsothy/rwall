import { Link, useRouterState } from '@tanstack/react-router'
import { useEffect, useRef, useState } from 'react'
import { shipped as releases } from '../content/releases'
import { site } from '../content/site'
import { latestRelease } from '../lib/format'
import { ThemeToggle } from './ThemeToggle'

/** The main links, in the header row. */
const MAIN = [
  { to: '/', label: 'Home' },
  { to: '/themes', label: 'Themes' },
  { to: '/widgets', label: 'Widgets' },
  { to: '/features', label: 'Features' },
  { to: '/releases', label: 'Releases' },
] as const

/** Under "More". (Install is the Download button; every page is also in the footer.) */
const MORE = [
  { to: '/roadmap', label: 'Roadmap', note: 'What is coming next' },
  { to: '/origin', label: 'Origin', note: 'How RWall started, sources and credits' },
] as const

/** Close when Escape is pressed or the page is clicked outside `ref`. */
function useDismiss(open: boolean, close: (refocus: boolean) => void, ref: React.RefObject<HTMLElement | null>) {
  useEffect(() => {
    if (!open) return
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') close(true)
    }
    const onDown = (e: PointerEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) close(false)
    }
    document.addEventListener('keydown', onKey)
    document.addEventListener('pointerdown', onDown)
    return () => {
      document.removeEventListener('keydown', onKey)
      document.removeEventListener('pointerdown', onDown)
    }
  }, [open, close, ref])
}

export function SiteHeader() {
  const [open, setOpen] = useState(false) // the phone menu
  const [more, setMore] = useState(false) // the More list (wide screens)
  const path = useRouterState({ select: (s) => s.location.pathname })
  const hash = useRouterState({ select: (s) => s.location.hash })
  useEffect(() => {
    setOpen(false)
    setMore(false)
  }, [path, hash])

  const btn = useRef<HTMLButtonElement>(null)
  const row = useRef<HTMLDivElement>(null)
  useDismiss(open, (refocus) => {
    setOpen(false)
    if (refocus) btn.current?.focus()
  }, row)
  const moreBtn = useRef<HTMLButtonElement>(null)
  const moreBox = useRef<HTMLLIElement>(null)
  useDismiss(more, (refocus) => {
    setMore(false)
    if (refocus) moreBtn.current?.focus()
  }, moreBox)

  const inMore = MORE.some((p) => path === p.to || path.startsWith(p.to + '/'))
  const latest = latestRelease(releases)

  return (
    <header className="site-header">
      <div className="wrap header-row" ref={row}>
        <Link to="/" activeOptions={{ exact: true }} className="brand" aria-label={`${site.name} home`}>
          <img src="/brand-64.png" alt="" width={32} height={32} />
          <span>
            <b>{site.name}</b>
            <small>{site.expanded}</small>
          </span>
        </Link>
        <button
          ref={btn}
          type="button"
          className="menu-btn"
          aria-expanded={open}
          aria-controls="site-nav"
          onClick={() => setOpen((o) => !o)}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            {open ? <path d="M6 6l12 12M18 6 6 18" /> : <path d="M4 7h16M4 12h16M4 17h16" />}
          </svg>
          <span className="sr-only">Menu</span>
        </button>
        <nav id="site-nav" className={open ? 'site-nav open' : 'site-nav'} aria-label="Main">
          <ul>
            {MAIN.map((p) => (
              <li key={p.to}>
                <Link to={p.to} activeProps={{ 'aria-current': 'page' }} activeOptions={{ exact: p.to === '/' }}>
                  {p.label}
                </Link>
              </li>
            ))}
            <li className="nav-more" ref={moreBox}>
              <button
                ref={moreBtn}
                type="button"
                className={inMore ? 'more-btn here' : 'more-btn'}
                aria-expanded={more}
                aria-controls="nav-more-list"
                onClick={() => setMore((m) => !m)}
              >
                More
                <svg viewBox="0 0 24 24" aria-hidden="true">
                  <path d="m6 9 6 6 6-6" />
                </svg>
              </button>
              {/* On a phone this list is always shown, as part of the open menu. */}
              <ul id="nav-more-list" className={more ? 'more-list open' : 'more-list'}>
                {MORE.map((p) => (
                  <li key={p.to}>
                    <Link to={p.to} activeProps={{ 'aria-current': 'page' }}>
                      <b>{p.label}</b>
                      <small>{p.note}</small>
                    </Link>
                  </li>
                ))}
              </ul>
            </li>
          </ul>
          <ThemeToggle />
          {latest ? (
            <Link to="/releases/$version" params={{ version: latest.version }} className="btn primary small header-dl">
              Download {latest.version}
            </Link>
          ) : null}
        </nav>
      </div>
    </header>
  )
}
