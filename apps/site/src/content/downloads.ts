// The ONE place for every download URL on the site: installers, theme packs and widget packs.
// Pages never build a URL themselves; they call downloadUrl(file) with the file name stored in
// releases.ts / themes.ts / widgets.ts and show "download coming soon" while it returns null.

/**
 * Where the files are hosted: the Cloudflare R2 bucket "lorsothy", served through its custom
 * domain. RWall's files sit under rwall/ in that bucket:
 *   rwall/installers/rwall-setup-<version>.exe
 *   rwall/themes/rwall-theme-<id>-<version>.zip
 *   rwall/widgets/rwall-widget-<id>-<version>.zip
 * Set HOST to null to hide every download link again. A single file can skip HOST with a
 * full-URL `url` override in the table below.
 */
export const HOST: string | null = 'https://s3.lorsothy.app'

type Entry =
  /** path under HOST, without a leading slash */
  | { path: string }
  /** full URL, used as-is (ignores HOST); null = not uploaded yet, the page shows "coming soon" */
  | { url: string | null }

const installer = (version: string): [string, Entry] => {
  const file = `rwall-setup-${version}.exe`
  return [file, { path: `rwall/installers/${file}` }]
}

/** The update-only installer (since 0.9.4): just the programs, for an installed RWall. */
const updater = (version: string): [string, Entry] => {
  const file = `rwall-update-${version}.exe`
  return [file, { path: `rwall/installers/${file}` }]
}

/** Add-ons that aren't widgets or themes, like the piano recordings (since 0.9.4). */
const addon = (id: string, version: string): [string, Entry] => {
  const file = `rwall-${id}-${version}.zip`
  return [file, { path: `rwall/addons/${file}` }]
}

const themePack = (id: string, version: string): [string, Entry] => {
  const file = `rwall-theme-${id}-${version}.zip`
  return [file, { path: `rwall/themes/${file}` }]
}

const widgetPack = (id: string, version: string): [string, Entry] => {
  const file = `rwall-widget-${id}-${version}.zip`
  return [file, { path: `rwall/widgets/${file}` }]
}

/** A file that is not on the host yet: listed, but shown as "download coming soon". */
export const notUploaded = ([file]: [string, Entry]): [string, Entry] => [file, { url: null }]

/** Every downloadable file -> where it lives. */
const table: Record<string, Entry> = Object.fromEntries([
  installer('0.10.3'),
  updater('0.10.3'),
  installer('0.10.2'),
  updater('0.10.2'),
  installer('0.10.1'),
  updater('0.10.1'),
  installer('0.10.0'),
  updater('0.10.0'),
  installer('0.9.4'),
  updater('0.9.4'),
  installer('0.9.3'),
  installer('0.9.2'),
  installer('0.9.1'),
  installer('0.9.0'),
  installer('0.8.1'),
  installer('0.8.0'),
  installer('0.7.0'),
  installer('0.6.0'),
  installer('0.5.1'),
  installer('0.5.0'),
  installer('0.4.0'),
  installer('0.3.0'),
  installer('0.2.0'),
  installer('0.1.1'),
  addon('piano', '1.0.0'),
  themePack('retro', '1.0.0'),
  themePack('turquoise-lake-sanctuary', '1.0.3'),
  themePack('enchanted-forest', '1.1.2'),
  themePack('cozy-medieval-countryside-village', '1.0.1'),
  themePack('japanese-countryside-homestead', '1.0.3'),
  themePack('canal-market-district', '1.0.5'),
  themePack('bubble-lagoon-city', '1.0.3'),
  widgetPack('clock', '2.0.0'),
  widgetPack('notes', '1.0.0'),
  widgetPack('piano', '1.0.0'),
  widgetPack('savings', '1.3.0'),
])

/** Every file name that has a download entry (so a check can confirm releases/themes/widgets are covered). */
export const downloadFiles: readonly string[] = Object.keys(table)

/** The download URL for a file name, or null while no host is set or the file is unknown. */
export function downloadUrl(file: string): string | null {
  const entry = Object.prototype.hasOwnProperty.call(table, file) ? table[file] : undefined
  if (!entry) return null
  if ('url' in entry) return entry.url
  if (HOST === null) return null
  return `${HOST.replace(/\/+$/, '')}/${entry.path}`
}
