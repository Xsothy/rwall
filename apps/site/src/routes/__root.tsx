/// <reference types="vite/client" />
import { createRootRoute, HeadContent, Outlet, Scripts, useRouterState } from '@tanstack/react-router'
import { type ReactNode, useEffect } from 'react'
import { NotFound } from '../components/NotFound'
import { SiteFooter } from '../components/SiteFooter'
import { SiteHeader } from '../components/SiteHeader'
import { themeBootScript } from '../components/ThemeToggle'
import { site } from '../content/site'
import { seo } from '../lib/seo'
import { track } from '../lib/track'
import { useUiMotion } from '../lib/uiMotion'
import appCss from '../styles.css?url'

export const Route = createRootRoute({
  head: () => ({
    meta: [
      { charSet: 'utf-8' },
      { name: 'viewport', content: 'width=device-width, initial-scale=1' },
      { name: 'color-scheme', content: 'light dark' },
      { name: 'theme-color', content: '#0B0F17' },
      ...seo(null, `${site.tagline} ${site.pitch}`).meta,
    ],
    links: [
      { rel: 'stylesheet', href: appCss },
      { rel: 'icon', href: '/favicon.ico?v=2', sizes: 'any' },
      { rel: 'icon', type: 'image/png', href: '/favicon-32.png?v=2', sizes: '32x32' },
      { rel: 'apple-touch-icon', href: '/brand.png?v=2' },
    ],
    scripts: [{ children: themeBootScript }],
  }),
  shellComponent: RootDocument,
  component: RootLayout,
  notFoundComponent: NotFound,
})

function RootLayout() {
  // one page_view per page shown (the first load and every client-side navigation)
  // (trailing slash dropped: the router turns the prerendered /themes/ into /themes on load)
  const path = useRouterState({ select: (s) => s.location.pathname.replace(/(.)\/+$/, '$1') })
  useUiMotion(path)
  useEffect(() => {
    track({ type: 'page_view' })
  }, [path])
  return (
    <>
      <div className="read-progress" aria-hidden="true" />
      <div className="ambient-scene" aria-hidden="true">
        <span className="ambient-orb orb-a" />
        <span className="ambient-orb orb-b" />
      </div>
      <a className="skip" href="#main">
        Skip to content
      </a>
      <SiteHeader />
      <main id="main" tabIndex={-1}>
        <Outlet />
      </main>
      <SiteFooter />
    </>
  )
}

function RootDocument({ children }: { children: ReactNode }) {
  return (
    <html lang="en" suppressHydrationWarning>
      <head>
        <HeadContent />
      </head>
      <body suppressHydrationWarning>
        {children}
        <Scripts />
      </body>
    </html>
  )
}
