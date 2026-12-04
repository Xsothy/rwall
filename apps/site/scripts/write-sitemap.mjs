#!/usr/bin/env node
// Writes dist/client/sitemap.xml from the site's routes, shipped releases and theme try pages.
import { mkdirSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const site = join(dirname(fileURLToPath(import.meta.url)), '..')
const dir = join(site, 'src', 'content')
const load = (f) => import(pathToFileURL(join(dir, f)).href)
const { themes } = await load('themes.ts')
const { shipped } = await load('releases.ts')

const SITE = 'https://rwall.lorsothy.app'
const staticPaths = ['/', '/features', '/origin', '/releases', '/themes', '/widgets', '/roadmap', '/privacy']
const paths = [
  ...staticPaths,
  ...shipped.map((r) => `/releases/${r.version}`),
  ...themes.map((t) => `/themes/${t.id}/try`),
]

const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
const lines = [
  '<?xml version="1.0" encoding="UTF-8"?>',
  '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">',
  ...paths.map((p) => `  <url><loc>${esc(`${SITE}${p}`)}</loc></url>`),
  '</urlset>',
  '',
]

const out = join(site, 'dist', 'client', 'sitemap.xml')
mkdirSync(dirname(out), { recursive: true })
writeFileSync(out, lines.join('\n'), 'utf8')
console.log(`sitemap.xml written (${paths.length} URLs)`)
