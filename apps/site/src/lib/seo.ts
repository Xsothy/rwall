import { site } from '../content/site'

/** Per-route <title> and description. */
export function seo(title: string | null, description: string) {
  const full = title ? `${title} · ${site.name}` : `${site.name}: ${site.expanded}`
  return {
    meta: [
      { title: full },
      { name: 'description', content: description },
      { property: 'og:title', content: full },
      { property: 'og:description', content: description },
      { property: 'og:type', content: 'website' },
    ],
  }
}
