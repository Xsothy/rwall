import type { Release } from '../content/types'

/** 34942471 -> "33.3 MB" (binary megabytes, as Windows shows them). */
export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return ''
  const units = ['bytes', 'KB', 'MB', 'GB']
  let v = bytes
  let i = 0
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024
    i++
  }
  return `${i === 0 ? v : v.toFixed(v >= 100 ? 0 : 1)} ${units[i]}`
}

/** ISO date -> "18 Nov 2026"; formatted in UTC so prerendered and live pages match. */
export function formatDate(iso: string | null): string | null {
  if (!iso) return null
  const d = new Date(iso.length === 10 ? `${iso}T00:00:00Z` : iso)
  if (Number.isNaN(d.getTime())) return iso
  return d.toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' })
}

/** Compare "0.10.0" > "0.9.1" numerically. */
export function compareVersions(a: string, b: string): number {
  const pa = a.split(/[.-]/).map((x) => parseInt(x, 10) || 0)
  const pb = b.split(/[.-]/).map((x) => parseInt(x, 10) || 0)
  for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
    const d = (pa[i] ?? 0) - (pb[i] ?? 0)
    if (d) return d
  }
  return 0
}

export function newestFirst(list: readonly Release[]): Release[] {
  return [...list].sort((a, b) => compareVersions(b.version, a.version))
}

export function latestRelease(list: readonly Release[]): Release | undefined {
  return newestFirst(list)[0]
}

export function releaseAnchor(version: string): string {
  return `v${version.replace(/\./g, '-')}`
}
