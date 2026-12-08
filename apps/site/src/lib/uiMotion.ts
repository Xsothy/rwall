import { useEffect } from 'react'

/**
 * Lightweight, zero-rerender UI motion layer inspired by lorsothy.app:
 * - Drives the top reading progress hairline (--p) on scroll.
 * - Toggles [data-scrolled] on .site-header when scrolled past 12px.
 * - Tracks pointer coordinates (--mx, --my) on .spotlight surfaces for radial hover sheen.
 * - Progressively reveals .reveal elements on scroll via [data-visible="true"]
 *   (deferred until after initial paint/hydration so React's className and Suspense
 *   hydration never see mutated DOM attributes).
 */
export function useUiMotion(routeKey: string) {
  useEffect(() => {
    if (typeof window === 'undefined') return

    let disposed = false
    let bootRaf1 = 0
    let bootRaf2 = 0
    let scrollRaf = 0
    let io: IntersectionObserver | null = null
    let cleanupListeners: (() => void) | null = null

    const init = () => {
      if (disposed) return
      const root = document.documentElement
      const header = document.querySelector<HTMLElement>('.site-header')
      const progress = document.querySelector<HTMLElement>('.read-progress')

      const updateScroll = () => {
        scrollRaf = 0
        const y = window.scrollY
        const max = Math.max(1, root.scrollHeight - window.innerHeight)
        const ratio = Math.min(1, Math.max(0, y / max))
        if (progress) progress.style.setProperty('--p', ratio.toFixed(4))
        if (header) header.toggleAttribute('data-scrolled', y > 12)
      }
      const onScroll = () => {
        if (!scrollRaf) scrollRaf = requestAnimationFrame(updateScroll)
      }
      updateScroll()
      window.addEventListener('scroll', onScroll, { passive: true })
      window.addEventListener('resize', onScroll, { passive: true })

      // Cursor-tracking radial spotlight on fine pointer devices
      const finePointer = window.matchMedia('(hover: hover) and (pointer: fine)').matches
      const onPointerMove = (e: PointerEvent) => {
        const target = (e.target as HTMLElement | null)?.closest<HTMLElement>('.spotlight')
        if (!target) return
        const rect = target.getBoundingClientRect()
        target.style.setProperty('--mx', `${(e.clientX - rect.left).toFixed(1)}px`)
        target.style.setProperty('--my', `${(e.clientY - rect.top).toFixed(1)}px`)
      }
      if (finePointer) {
        document.addEventListener('pointermove', onPointerMove, { passive: true })
      }

      // Scroll reveal for sections/cards marked .reveal using data-visible (never mutates className)
      const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches
      const nodes = Array.from(document.querySelectorAll<HTMLElement>('.reveal'))
      if (reduced || typeof IntersectionObserver === 'undefined') {
        for (const el of nodes) el.setAttribute('data-visible', 'true')
      } else {
        io = new IntersectionObserver(
          (entries) => {
            for (const entry of entries) {
              if (entry.isIntersecting) {
                entry.target.setAttribute('data-visible', 'true')
                io?.unobserve(entry.target)
              }
            }
          },
          { threshold: 0.08, rootMargin: '0px 0px -32px 0px' },
        )
        for (const el of nodes) {
          const r = el.getBoundingClientRect()
          if (r.top < window.innerHeight * 0.94) {
            el.setAttribute('data-visible', 'true')
          } else {
            io.observe(el)
          }
        }
      }

      cleanupListeners = () => {
        window.removeEventListener('scroll', onScroll)
        window.removeEventListener('resize', onScroll)
        if (finePointer) document.removeEventListener('pointermove', onPointerMove)
      }
    }

    // Wait two animation frames so any Suspense-wrapped <Outlet /> finishes hydrating cleanly
    bootRaf1 = requestAnimationFrame(() => {
      bootRaf2 = requestAnimationFrame(init)
    })

    return () => {
      disposed = true
      if (bootRaf1) cancelAnimationFrame(bootRaf1)
      if (bootRaf2) cancelAnimationFrame(bootRaf2)
      if (scrollRaf) cancelAnimationFrame(scrollRaf)
      cleanupListeners?.()
      io?.disconnect()
    }
  }, [routeKey])
}
