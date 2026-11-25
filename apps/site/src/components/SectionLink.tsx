import { useNavigate, useRouterState } from '@tanstack/react-router'
import type { MouseEvent, ReactNode } from 'react'

export type SectionPage = '/' | '/features' | '/origin' | '/themes'

/**
 * A real link to a section of a page (/features#<id>), usable from any page. On that page the
 * browser jumps to the section by itself (smoothly, through CSS scroll-behavior, unless
 * prefers-reduced-motion); from another page the router goes there and lands on the section
 * at once, without a page reload.
 */
export function SectionLink({
  id,
  to = '/',
  children,
  className,
  current,
  onNavigate,
}: {
  id: string
  /** the page the section is on (the home page by default) */
  to?: SectionPage
  children: ReactNode
  className?: string
  /** marks the link as the section being read (aria-current="location") */
  current?: boolean
  onNavigate?: () => void
}) {
  const navigate = useNavigate()
  const path = useRouterState({ select: (s) => s.location.pathname.replace(/(.)\/+$/, '$1') })
  function onClick(e: MouseEvent<HTMLAnchorElement>) {
    onNavigate?.()
    if (path === to || e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return
    e.preventDefault()
    navigate({ to, hash: id, hashScrollIntoView: { behavior: 'instant', block: 'start' } })
  }
  return (
    <a href={`${to}#${id}`} className={className} aria-current={current ? 'location' : undefined} onClick={onClick}>
      {children}
    </a>
  )
}
