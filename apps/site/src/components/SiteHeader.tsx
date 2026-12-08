import { Link, useRouterState } from '@tanstack/react-router'
import { useEffect, useRef, useState } from 'react'
import { shipped as releases } from '../content/releases'
import { site } from '../content/site'
import { latestRelease } from '../lib/format'
import { ThemeToggle } from './ThemeToggle'

/** Primary navigation links (concise single-line labels). */
const MAIN = [
  { to: '/themes', label: 'Themes' },
  { to: '/widgets', label: 'Widgets' },
  { to: '/features', label: 'Features' },
  { to: '/releases', label: 'Releases' },
] as const

/** Secondary pages under "More" on desktop and inline in the mobile drawer. */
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
  const [open, setOpen] = useState(false)
  const [more, setMore] = useState(false)
  const path = useRouterState({ select: (s) => s.location.pathname })
  const hash = useRouterState({ select: (s) => s.location.hash })

  useEffect(() => {
    setOpen(false)
    setMore(false)
  }, [path, hash])

  useEffect(() => {
    document.body.classList.toggle('drawer-open', open)
    return () => document.body.classList.remove('drawer-open')
  }, [open])

  const btn = useRef<HTMLButtonElement>(null)
  const moreBtn = useRef<HTMLButtonElement>(null)
  const moreBox = useRef<HTMLLIElement>(null)
  useDismiss(
    more,
    (refocus) => {
      setMore(false)
      if (refocus) moreBtn.current?.focus()
    },
    moreBox,
  )

  useEffect(() => {
    if (!open) return
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        setOpen(false)
        btn.current?.focus()
      }
    }
    document.addEventListener('keydown', onKey)
    return () => document.removeEventListener('keydown', onKey)
  }, [open])

  const inMore = MORE.some((p) => path === p.to || path.startsWith(p.to + '/'))
  const latest = latestRelease(releases)

  return (
    <>
      <header className="site-header">
        <div className="wrap header-row">
          {/* Zone 1: Clean single-line brand lockup */}
          <Link to="/" activeOptions={{ exact: true, includeSearch: false, includeHash: false }} className="brand" aria-label={`${site.name} home`}>
            <img src="/brand-64.png?v=2" alt="" width={28} height={28} />
            <b>{site.name}</b>
          </Link>

          {/* Zone 2: Clean typographic navigation links */}
          <nav className="site-nav-desktop" aria-label="Main">
            <ul>
              {MAIN.map((p) => (
                <li key={p.to}>
                  <Link to={p.to} activeProps={{ 'aria-current': 'page' }}>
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
          </nav>

          {/* Zone 3: Primary action + theme toggle + mobile menu trigger */}
          <div className="header-actions">
            <ThemeToggle />
            {latest ? (
              <Link to="/releases/$version" params={{ version: latest.version }} className="btn primary small header-dl">
                Download {latest.version}
              </Link>
            ) : null}
            <button
              ref={btn}
              type="button"
              className="menu-btn"
              aria-expanded={open}
              aria-controls="mobile-drawer"
              onClick={() => setOpen((o) => !o)}
            >
              <svg viewBox="0 0 24 24" aria-hidden="true">
                {open ? <path d="M6 6l12 12M18 6 6 18" /> : <path d="M4 7h16M4 12h16M4 17h16" />}
              </svg>
              <span className="sr-only">Menu</span>
            </button>
          </div>
        </div>
      </header>

      {/* Mobile slide-over drawer (like lorsothy.app) */}
      <div
        className={open ? 'drawer-backdrop open' : 'drawer-backdrop'}
        aria-hidden={!open}
        onClick={() => setOpen(false)}
      />
      <aside id="mobile-drawer" className={open ? 'drawer open' : 'drawer'} aria-label="Mobile navigation" aria-hidden={!open}>
        <div className="drawer-head">
          <Link to="/" activeOptions={{ exact: true, includeSearch: false, includeHash: false }} className="brand" onClick={() => setOpen(false)}>
            <img src="/brand-64.png?v=2" alt="" width={26} height={26} />
            <b>{site.name}</b>
          </Link>
          <button type="button" className="menu-btn drawer-close" onClick={() => setOpen(false)} aria-label="Close menu">
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M6 6l12 12M18 6 6 18" />
            </svg>
          </button>
        </div>
        <nav className="drawer-nav" aria-label="Mobile menu">
          <Link to="/" activeOptions={{ exact: true, includeSearch: false, includeHash: false }} activeProps={{ 'aria-current': 'page' }}>
            Home
          </Link>
          {MAIN.map((p) => (
            <Link key={p.to} to={p.to} activeProps={{ 'aria-current': 'page' }}>
              {p.label}
            </Link>
          ))}
          {MORE.map((p) => (
            <Link key={p.to} to={p.to} activeProps={{ 'aria-current': 'page' }}>
              {p.label}
            </Link>
          ))}
        </nav>
        {latest ? (
          <div className="drawer-foot">
            <Link to="/releases/$version" params={{ version: latest.version }} className="btn primary">
              Download RWall {latest.version}
            </Link>
          </div>
        ) : null}
      </aside>
    </>
  )
}
