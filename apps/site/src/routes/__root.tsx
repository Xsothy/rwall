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
import appCss from '../styles.css?url'

export const Route = createRootRoute({
  head: () => ({
    meta: [
      { charSet: 'utf-8' },
      { name: 'viewport', content: 'width=device-width, initial-scale=1' },
      { name: 'color-scheme', content: 'light dark' },
      { name: 'theme-color', content: '#E9EDF2', media: '(prefers-color-scheme: light)' },
      { name: 'theme-color', content: '#10151C', media: '(prefers-color-scheme: dark)' },
      ...seo(null, `${site.tagline} ${site.pitch}`).meta,
    ],
    links: [
      { rel: 'stylesheet', href: appCss },
      { rel: 'icon', href: '/favicon.ico', sizes: 'any' },
      { rel: 'icon', type: 'image/png', href: '/favicon-32.png', sizes: '32x32' },
      { rel: 'apple-touch-icon', href: '/brand.png' },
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
  useEffect(() => {
    track({ type: 'page_view' })
  }, [path])
  return (
    <>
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
      <body>
        {children}
        <Scripts />
      </body>
    </html>
  )
}
