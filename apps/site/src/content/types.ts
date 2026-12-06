// The content contract. Every page renders from data files in src/content/ that follow these
// types, so adding a release, a theme, a walkthrough or a source never touches a component.
import type { PromptConfig } from '../lib/scenePrompts'

/** A picture, a short clip, or a clearly marked slot for media that still has to be captured. */
export type Media =
  | {
      kind: 'video'
      /** path under /public, e.g. '/media/features/hero.mp4' (muted, loops, plays inline) */
      src: string
      /** webp still shown before the clip plays */
      poster: string
      alt: string
      caption?: string
      width: number
      height: number
    }
  | {
      kind: 'image'
      src: string
      alt: string
      caption?: string
      width: number
      height: number
    }
  | {
      /** media still to capture: renders as a visible "screenshot to add" box, never a fake image */
      kind: 'todo'
      alt: string
      caption?: string
      /** what to capture, for the site owner */
      note: string
    }

/**
 * A code or file snippet. With `summary` it renders folded inside a <details> with that label
 * (closed unless `open: true`), e.g. "Advanced: edit wallpaper.toml directly". How-tos lead with
 * the RWall Settings way, so config snippets always get a summary and stay folded.
 */
export type CodeBlock = {
  lang: 'toml' | 'text' | 'bat' | 'bash'
  text: string
  /** label of the fold; leave out to show the block open, without a fold */
  summary?: string
  /** start unfolded (default: closed) */
  open?: boolean
}

/** One step of a walkthrough: how a feature works or how it was built. */
export type Step = {
  title: string
  /** paragraphs of plain text; `code` spans can be written with backticks */
  body: string[]
  media?: Media[]
  code?: CodeBlock
}

/** A feature walkthrough: a sub-section of the home page at /#<slug> */
export type Feature = {
  slug: string
  title: string
  /** one or two sentences for the cards on the home page */
  summary: string
  /** the RWall version that brought it, e.g. '0.7.0' */
  since?: string
  /** the card / page header media */
  cover: Media
  steps: Step[]
  /** ids from sources.ts that led to this feature */
  sourceIds?: string[]
  /** a special interactive block rendered at the top of the page */
  interactive?: 'day-cycle'
}

/** A trials-and-fixes entry in the home page's story (/#<slug>): an experiment, what went wrong, and what fixed it. */
export type JourneyEntry = {
  slug: string
  title: string
  /** version where the fix shipped, if known from the changelogs */
  version?: string
  tried: string[]
  problem: string[]
  fix: string[]
  media: Media[]
}

/** Where an idea came from. Never invent one: unknown = status 'to-add' with url null. */
/** One chapter of the origin timeline on the home page (/#origin): the owner's own story. */
export type OriginChapter = {
  id: string
  title: string
  /** the RWall version where this chapter shipped, when the changelogs show it */
  version?: string
  /** paragraphs in the owner's words; `code` and [text](/path) links work */
  body: string[]
  /** ids from sources.ts that this chapter draws on */
  sourceIds?: string[]
  /** a feature walkthrough on the home page to read more */
  featureSlug?: string
  media?: Media
}

export type Source = {
  id: string
  title: string
  /** who made it, as named publicly on the source itself */
  by?: string
  url: string | null
  /** used = it shaped a shipped feature; idea = not built yet; to-add = a slot the owner fills later */
  status: 'used' | 'idea' | 'to-add'
  /** what it led to in RWall */
  ledTo: string
  featureSlugs?: string[]
  note?: string
}

/** Required credits for things RWall uses. */
export type Credit = {
  id: string
  what: string
  by: string
  license?: string
  url: string
  usedFor: string
}

/** A changelog line, or a line with sub-points (0.2.0 uses those). Text is the owner's own words. */
export type ChangeItem = string | { text: string; items: string[] }
export type ChangeSection = { heading?: string; items: ChangeItem[] }

/** An add-on from Settings -> Get more that is neither a theme nor a widget (since 0.9.4). */
export type Addon = {
  id: string
  name: string
  description: string
  version: string
  author: string
  /** pack file name, the key into downloads.ts */
  file: string
  sizeBytes: number
  sha256: string
  thumb: string
  /** the first RWall that can add it */
  minVersion: string
}

export type Release = {
  version: string
  /** ISO date the owner posted the release, or null if unknown */
  date: string | null
  /** headline from the owner's post, e.g. '🌿 RWall 0.7.0 — Living nature' */
  title?: string
  /** installer file name, the key into downloads.ts */
  file: string
  sizeBytes: number
  /** SHA-256 hash of the installer file (hex string) */
  sha256?: string
  /**
   * The small update-only installer (since 0.9.4): just the programs, for a PC that already
   * runs RWall `from` or newer. latest.json lists it as `patch`. Filled by release.mjs prepare.
   */
  patch?: { file: string; sizeBytes: number; sha256?: string; from: string }
  /** Minimum version that can update to this (older versions need manual reinstall) */
  minSupported?: string
  /** Special message shown in the update check UI */
  updateMessage?: string
  /** an intro line from the post that isn't a list item */
  intro?: string[]
  sections: ChangeSection[]
  /** a closing line from the post (e.g. '💾 Updating keeps all your settings') */
  outro?: string[]
  /** shown instead of a changelog, e.g. 0.3.0's notes are in 0.4.0 */
  note?: string
  /**
   * The kickstart's "Run it" step for this version's installer (what it installs and where),
   * checked against that installer. Missing = the page just says to run the installer.
   */
  installNote?: string
  /**
   * "Try what's new" steps for the version's kickstart on /releases/<version>, written only
   * from that version's own changelog. Empty or missing = nothing new to try (fixes only).
   */
  kickstart?: string[]
}

export type Slot = 'dawn' | 'day' | 'dusk' | 'night'

/** A wallpaper theme in the gallery. Packs follow docs/theme-pack-format.md. */
export type Theme = {
  /** also the pack file stem: rwall-theme-<id>-<version>.zip */
  id: string
  name: string
  version: string
  author: string
  /** true when the pack has a mask, i.e. water/trees move ("moves" badge) */
  hasMask: boolean
  /** small webp previews under /public, one per slot */
  thumbs: Record<Slot, string>
  thumbWidth: number
  thumbHeight: number
  /** full picture size inside the pack */
  width: number
  height: number
  /** pack file name, the key into downloads.ts */
  file: string
  sizeBytes: number
  /** sha256 of the pack, written by npm run hash-packs; RWall checks it before installing */
  sha256?: string
  /** optional short description, only facts */
  blurb?: string
  /** category for browsing and prompt defaults (e.g. 'Forest and nature', 'Cyberpunk and neon') */
  category?: string
  /** structured prompt variables used to generate/recreate this theme */
  prompt?: Partial<PromptConfig>
  /** marks a theme whose source pictures still wait on an owner decision */
  pending?: string
}

/** One setting a widget shows in Settings → Widgets (the [[settings]] tables of its widget.toml). */
export type WidgetSetting = {
  key: string
  label: string
  type: 'text' | 'switch' | 'select' | 'zones'
  default?: string | boolean
  help?: string
}

/** A desktop widget on /widgets. Facts come from the widget's widget.toml. */
export type Widget = {
  /** the widget's folder name, which is its id ([widgets.<id>] in wallpaper.toml) */
  id: string
  name: string
  description: string
  version: string
  author: string
  settings: WidgetSetting[]
  /** widget.toml `draggable` */
  draggable: boolean
  /** pack file name, the key into downloads.ts */
  file: string
  sizeBytes: number
  /** sha256 of the pack, written by npm run hash-packs */
  sha256?: string
  /** picture for the catalog (a path under /public); the Settings widgets page until the widget has its own */
  thumb?: string
  /** oldest RWall that can run it (catalog.json `min_version`; default 0.9.0) */
  minVersion?: string

  /** true when the RWall installer already puts it in the widgets folder */
  bundled: boolean
}
