import { site } from '../content/site'

export const SITE_ORIGIN = 'https://rwall.lorsothy.app'
export const DEFAULT_OG_IMAGE = `${SITE_ORIGIN}/media/features/hero.webp`

function resolveImage(image?: string) {
  if (!image) return DEFAULT_OG_IMAGE
  if (image.startsWith('http://') || image.startsWith('https://')) return image
  return `${SITE_ORIGIN}${image.startsWith('/') ? image : `/${image}`}`
}

/** Per-route <title> and description, plus Open Graph and Twitter preview tags. */
export function seo(title: string | null, description: string, image?: string) {
  const full = title ? `${title} · ${site.name}` : `${site.name}: ${site.expanded}`
  const img = resolveImage(image)
  return {
    meta: [
      { title: full },
      { name: 'description', content: description },
      { property: 'og:site_name', content: site.name },
      { property: 'og:title', content: full },
      { property: 'og:description', content: description },
      { property: 'og:type', content: 'website' },
      { property: 'og:image', content: img },
      { name: 'twitter:card', content: 'summary_large_image' },
      { name: 'twitter:title', content: full },
      { name: 'twitter:description', content: description },
      { name: 'twitter:image', content: img },
    ],
  }
}
