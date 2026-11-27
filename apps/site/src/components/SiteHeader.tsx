import { Link, useRouterState } from '@tanstack/react-router'
import { useEffect, useRef, useState } from 'react'
import { shipped as releases } from '../content/releases'
import { site } from '../content/site'
import { latestRelease } from '../lib/format'
import { SectionLink } from './SectionLink'
import { ThemeToggle } from './ThemeToggle'

/** Sections of the home page: links to /#<id>, from any page. */
const SECTIONS = [{ hash: 'install', label: 'Install' }] as const

/** Pages before the home page's sections. */
const LEAD = [
  { to: '/features', label: 'Features' },
  { to: '/origin', label: 'Origin' },
] as const

/** Separate pages. */
const PAGES = [
  { to: '/releases', label: 'Releases' },
  { to: '/themes', label: 'Themes' },
  { to: '/widgets', label: 'Widgets' },
  { to: '/roadmap', label: 'Roadmap' },
] as const

/** On the home page: the section the reader is in (its top has passed under the header). */
function useActiveSection(enabled: boolean) {
  const [active, setActive] = useState<string | null>(null)
  useEffect(() => {
    if (!enabled) {
      setActive(null)
      return
    }
    let frame = 0
    const update = () => {
      frame = 0
      let current: string | null = null
      for (const s of SECTIONS) {
        const el = document.getElementById(s.hash)
        if (!el) continue
        const r = el.getBoundingClientRect()
        if (r.top <= 120 && r.bottom > 120) current = s.hash
      }
      setActive(current)
    }
    const onScroll = () => {
      if (!frame) frame = requestAnimationFrame(update)
    }
    update()
    window.addEventListener('scroll', onScroll, { passive: true })
    window.addEventListener('resize', onScroll)
    return () => {
      window.removeEventListener('scroll', onScroll)
      window.removeEventListener('resize', onScroll)
      if (frame) cancelAnimationFrame(frame)
    }
  }, [enabled])
  return active
}

export function SiteHeader() {
  const [open, setOpen] = useState(false)
  const path = useRouterState({ select: (s) => s.location.pathname })
  const hash = useRouterState({ select: (s) => s.location.hash })
  useEffect(() => setOpen(false), [path, hash])
  const btn = useRef<HTMLButtonElement>(null)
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
  const onHome = path === '/'
  const active = useActiveSection(onHome)
  const latest = latestRelease(releases)

  return (
    <header className="site-header">
      <div className="wrap header-row">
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
            {LEAD.map((p) => (
              <li key={p.to}>
                <Link to={p.to} activeProps={{ 'aria-current': 'page' }}>
                  {p.label}
                </Link>
              </li>
            ))}
            {SECTIONS.map((s) => (
              <li key={s.hash}>
                <SectionLink id={s.hash} current={active === s.hash} onNavigate={() => setOpen(false)}>
                  {s.label}
                </SectionLink>
              </li>
            ))}
            {PAGES.map((p, i) => (
              <li key={p.to} className={i === 0 ? 'nav-split' : undefined}>
                <Link to={p.to} activeProps={{ 'aria-current': 'page' }} activeOptions={{ exact: false }}>
                  {p.label}
                </Link>
              </li>
            ))}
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
