// Builds the update manifest (apps/site/public/update/latest.json, schema 1) from the site's
// releases.ts + downloads.ts. Used by `scripts/release.mjs manifest` (writes it, at release
// time only) and by the site prebuild (checks the committed file still matches).
//
// Spec: docs/update-system.md. Readers ignore unknown fields; the URL never changes.

import { pathToFileURL } from 'node:url'
import { join } from 'node:path'

export const SITE = 'https://rwall.lorsothy.app'

/** Load releases.ts and downloads.ts (Node strips the TypeScript types). */
export async function loadContent(repoRoot) {
  const dir = join(repoRoot, 'apps', 'site', 'src', 'content')
  const { releases } = await import(pathToFileURL(join(dir, 'releases.ts')).href)
  const { downloadUrl } = await import(pathToFileURL(join(dir, 'downloads.ts')).href)
  return { releases, downloadUrl }
}

/** Plain text for a changelog item (strings, or objects with text). */
function itemText(item) {
  if (typeof item === 'string') return item
  if (item && typeof item.text === 'string') return item.text
  return null
}

/**
 * The manifest object for the newest release. Throws when something a release needs is missing
 * (unless `draft`, used by the prebuild comparison).
 */
export function buildManifest({ releases, downloadUrl }, { draft = false } = {}) {
  if (!releases?.length) throw new Error('releases.ts has no releases')
  const r = releases[0]
  const notes = []
  for (const section of r.sections ?? []) {
    for (const item of section.items ?? []) {
      const t = itemText(item)
      if (t && notes.length < 3) notes.push(t)
    }
  }
  const installerUrl = downloadUrl(r.file)
  const m = {
    schema: 1,
    version: r.version,
    date: r.date,
    title: r.title ?? `RWall ${r.version}`,
    notes,
    tips: r.kickstart ?? [],
    release_url: `${SITE}/releases/${r.version}`,
    installer_url: installerUrl,
    size: r.sizeBytes,
    sha256: r.sha256 ?? '',
  }
  if (r.minSupported) m.min_supported = r.minSupported
  // the update-only installer (read by RWall 0.9.4 and newer; older ones ignore it)
  if (r.patch) m.patch = { url: downloadUrl(r.patch.file), size: r.patch.sizeBytes, sha256: r.patch.sha256 ?? '', from: r.patch.from }
  if (r.updateMessage) m.message = r.updateMessage
  if (!draft) {
    const problems = []
    if (!/^\d+\.\d+\.\d+$/.test(m.version)) problems.push(`version "${m.version}" is not x.y.z`)
    if (!installerUrl || !installerUrl.startsWith('https://s3.lorsothy.app/') || !installerUrl.endsWith('.exe'))
      problems.push(`no installer download for ${r.file} in downloads.ts`)
    if (!(m.size > 0)) problems.push('sizeBytes is 0 (run: node scripts/release.mjs prepare)')
    if (!/^[0-9a-f]{64}$/.test(m.sha256)) problems.push('sha256 is missing (run: node scripts/release.mjs prepare)')
    if (m.patch) {
      const p = m.patch
      if (!p.url || !p.url.startsWith('https://s3.lorsothy.app/') || !p.url.endsWith('.exe')) problems.push(`no download for the patch ${r.patch.file} in downloads.ts`)
      if (!(p.size > 0)) problems.push('patch sizeBytes is 0 (run: node scripts/release.mjs prepare)')
      if (!/^[0-9a-f]{64}$/.test(p.sha256)) problems.push('patch sha256 is missing (run: node scripts/release.mjs prepare)')
      if (!/^\d+\.\d+\.\d+$/.test(p.from ?? '')) problems.push('patch.from is not x.y.z')
    }
    if (m.min_supported && !/^\d+\.\d+\.\d+$/.test(m.min_supported)) problems.push('minSupported is not x.y.z')
    if (problems.length) throw new Error(`release ${m.version} is not ready:\n  - ${problems.join('\n  - ')}`)
  }
  return m
}

/** The exact bytes written to latest.json (and signed). */
export function manifestBytes(m) {
  return Buffer.from(JSON.stringify(m, null, 2) + '\n', 'utf8')
}
