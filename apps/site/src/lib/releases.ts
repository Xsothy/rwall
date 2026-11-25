import type { ChangeItem, Release } from '../content/types'
import { compareVersions, newestFirst } from './format'

/** The first few changelog lines of a release, as plain text, for the /releases preview. */
export function previewLines(r: Release, max = 3): string[] {
  const out: string[] = []
  for (const s of r.sections)
    for (const it of s.items as ChangeItem[]) {
      if (out.length >= max) return out
      out.push(typeof it === 'string' ? it : it.text)
    }
  return out
}

/** How many changelog lines a release has in all (top-level items). */
export function lineCount(r: Release): number {
  return r.sections.reduce((n, s) => n + s.items.length, 0)
}

/** True when the release's closing lines say that updating keeps the settings. */
export function keepsSettings(r: Release): string | undefined {
  return r.outro?.find((l) => /updating keeps/i.test(l))
}

/** The release and its neighbours, newest first: newer = the next version up, older = the one before. */
export function releaseContext(list: readonly Release[], version: string) {
  const sorted = newestFirst(list)
  const i = sorted.findIndex((r) => r.version === version)
  if (i < 0) return null
  return { release: sorted[i], newer: sorted[i - 1], older: sorted[i + 1], latest: i === 0 }
}

/** The first version that checks for updates by itself (RWall 0.8.0). */
export const FIRST_UPDATING_VERSION = '0.8.0'

/** True when `version` (x.y.z) already tells people about new versions: 0.8.0 and later, compared as numbers. */
export function tellsAboutUpdates(version: string): boolean {
  return compareVersions(version, FIRST_UPDATING_VERSION) >= 0
}

/** True when `version` is older than `newest` (compared as numbers, so 0.10.0 is newer than 0.9.0). */
export function isOlderThan(version: string, newest: string): boolean {
  return compareVersions(version, newest) < 0
}
