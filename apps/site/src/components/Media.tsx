import { useEffect, useRef, useState } from 'react'
import type { Media as M } from '../content/types'

export function usePrefersReducedMotion() {
  const [reduced, setReduced] = useState(false)
  useEffect(() => {
    const q = window.matchMedia?.('(prefers-reduced-motion: reduce)')
    if (!q) return
    setReduced(q.matches)
    const on = () => setReduced(q.matches)
    q.addEventListener?.('change', on)
    return () => q.removeEventListener?.('change', on)
  }, [])
  return reduced
}

/** True when the browser asks to save data (Save-Data / data saver): clips then wait for a tap. */
function useSaveData() {
  const [save, setSave] = useState(false)
  useEffect(() => {
    const c = (navigator as Navigator & { connection?: { saveData?: boolean } }).connection
    setSave(c?.saveData === true)
  }, [])
  return save
}

function Missing({ w, h, alt, label }: { w: number; h: number; alt: string; label: string }) {
  return (
    <div className="media-missing" style={{ aspectRatio: `${w} / ${h}` }} role="img" aria-label={alt}>
      <span>{label}</span>
    </div>
  )
}

function Video({ m, eager }: { m: Extract<M, { kind: 'video' }>; eager?: boolean }) {
  const ref = useRef<HTMLVideoElement>(null)
  // With reduced motion or data saver on, nothing plays by itself: the poster shows, with controls
  // (so the clip file is not downloaded until the viewer presses play).
  const prefersReduced = usePrefersReducedMotion()
  const saveData = useSaveData()
  const reduced = prefersReduced || saveData
  const [failed, setFailed] = useState(false)
  const [posterFailed, setPosterFailed] = useState(false)
  // posters of clips further down the page load only when the clip comes near the screen
  const [near, setNear] = useState(!!eager)
  useEffect(() => {
    const v = ref.current
    if (near || !v) return
    if (typeof IntersectionObserver === 'undefined') return setNear(true)
    const io = new IntersectionObserver(([e]) => e.isIntersecting && setNear(true), { rootMargin: '400px' })
    io.observe(v)
    return () => io.disconnect()
  }, [near])

  // Playback starts from script while the clip is on screen (muted, looping, inline). With
  // prefers-reduced-motion it never starts by itself: the poster shows, with controls.
  useEffect(() => {
    const v = ref.current
    if (!v || failed) return
    // an error that fired before hydration is not seen by onError
    if (v.error) {
      setFailed(true)
      return
    }
    if (reduced) {
      v.pause()
      return
    }
    if (typeof IntersectionObserver === 'undefined') {
      v.play().catch(() => {})
      return
    }
    const io = new IntersectionObserver(
      ([e]) => {
        if (e.isIntersecting) v.play().catch(() => {})
        else v.pause()
      },
      { rootMargin: '200px' },
    )
    io.observe(v)
    return () => io.disconnect()
  }, [reduced, failed])

  if (failed) {
    if (posterFailed) return <Missing w={m.width} h={m.height} alt={m.alt} label="Clip not available yet" />
    return (
      <img
        src={m.poster}
        alt={m.alt}
        width={m.width}
        height={m.height}
        loading={eager ? 'eager' : 'lazy'}
        decoding="async"
        onError={() => setPosterFailed(true)}
      />
    )
  }
  return (
    <video
      ref={ref}
      src={m.src}
      poster={near ? m.poster : undefined}
      width={m.width}
      height={m.height}
      muted
      loop
      playsInline
      preload={eager ? 'metadata' : 'none'}
      controls={reduced}
      aria-label={m.alt}
      onError={() => setFailed(true)}
    />
  )
}

function Picture({ m, eager }: { m: Extract<M, { kind: 'image' }>; eager?: boolean }) {
  const ref = useRef<HTMLImageElement>(null)
  const [failed, setFailed] = useState(false)
  useEffect(() => {
    const img = ref.current
    // a load error that happened before hydration
    if (img && img.complete && img.naturalWidth === 0) setFailed(true)
  }, [])
  if (failed) return <Missing w={m.width} h={m.height} alt={m.alt} label="Picture not available yet" />
  return (
    <img
      ref={ref}
      src={m.src}
      alt={m.alt}
      width={m.width}
      height={m.height}
      loading={eager ? 'eager' : 'lazy'}
      decoding="async"
      onError={() => setFailed(true)}
    />
  )
}

/** A clip, a picture, or a clearly marked "screenshot to add" slot, with an optional caption. */
export function Media({ media, eager, className }: { media: M; eager?: boolean; className?: string }) {
  let body
  if (media.kind === 'video') body = <Video m={media} eager={eager} />
  else if (media.kind === 'image') body = <Picture m={media} eager={eager} />
  else
    body = (
      <div className="media-todo" role="note">
        <strong>Screenshot to add</strong>
        <span>{media.alt}</span>
        <small>{media.note}</small>
      </div>
    )
  return (
    <figure className={className ? `media ${className}` : 'media'}>
      {body}
      {media.caption ? <figcaption>{media.caption}</figcaption> : null}
    </figure>
  )
}
