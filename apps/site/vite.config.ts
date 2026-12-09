import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'
import { tanstackStart } from '@tanstack/react-start/plugin/vite'
import { features } from './src/content/features.ts'
import { shipped as releases } from './src/content/releases.ts'
import { themes } from './src/content/themes.ts'

// The feature slugs the brief fixes. Each feature is a section of the home page (/#<slug>),
// and release pages link to them, so a missing slug fails the build here.
const expectedSlugs = [
  'day-cycle',
  'live-weather',
  'living-nature',
  'rain-rings',
  'weather-widget',
  'piano',
  'widgets',
  'settings-app',
]
const missing = expectedSlugs.filter((s) => !features.some((f) => f.slug === s))
if (missing.length) throw new Error(`[rwall-site] features.ts has no section for: ${missing.join(', ')}`)

const staticPages = ['/', '/features', '/origin', '/releases', '/themes', '/widgets', '/roadmap', '/privacy']

export default defineConfig({
  server: { host: '0.0.0.0', port: 3000, allowedHosts: true },
  plugins: [
    tanstackStart({
      // Every route becomes a plain index.html in dist/client. 404.html is written after the
      // build by scripts/write-404.mjs (the prerenderer refuses pages that answer 404).
      prerender: {
        enabled: true,
        crawlLinks: true,
        failOnError: true,
        // in-page anchors (/#credits) and ?queries are the same page; /dev/* are local previews, never shipped
        filter: (page) => !page.path.includes('#') && !page.path.includes('?') && !page.path.startsWith('/dev/'),
      },
      pages: [
        ...[...staticPages, ...releases.map((r) => `/releases/${r.version}`), ...themes.map((t) => `/themes/${t.id}/try`)].map(
          (path) => ({ path }),
        ),
      ],
    }),
    react(),
    tailwindcss(),
  ],
})
