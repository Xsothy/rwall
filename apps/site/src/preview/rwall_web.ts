import { pictureWeights } from '../lib/dayCycle'

type Particle = {
  x: number
  y: number
  speed: number
  size: number
  phase: number
}

function clockDiff(a: number, b: number): number {
  return ((((b - a + 720) % 1440) + 1440) % 1440) - 720
}

async function decodeImage(bytes: Uint8Array): Promise<ImageBitmap | null> {
  if (!bytes || bytes.length === 0) return null
  const copy = new Uint8Array(bytes.byteLength)
  copy.set(bytes)
  const blob = new Blob([copy])
  return createImageBitmap(blob)
}

function defaultWindFor(weather: string): number {
  switch (weather) {
    case 'storm':
      return 1.25
    case 'rain':
      return 0.45
    case 'snow':
      return 0.25
    case 'cloudy':
      return 0.2
    case 'fog':
      return 0.08
    default:
      return 0.15
  }
}

export default async function init(_opts?: unknown): Promise<void> {
  // No-op initializer for Canvas 2D fallback when the Rust/WASM engine is not built.
}

export class Preview {
  private ctx: CanvasRenderingContext2D
  private canvas: HTMLCanvasElement
  private images: (ImageBitmap | null)[]
  private target = 720
  private shown = 720
  private weather = 'none'
  private windOverride: number | null = null
  private last: number | null = null
  private time = 0
  private particles: Particle[] = []
  private flash = 0
  private nextFlash = 4
  private disposed = false

  private constructor(canvas: HTMLCanvasElement, ctx: CanvasRenderingContext2D, images: (ImageBitmap | null)[]) {
    this.canvas = canvas
    this.ctx = ctx
    this.images = images
    for (let i = 0; i < 160; i++) {
      this.particles.push({
        x: Math.random(),
        y: Math.random(),
        speed: 0.6 + Math.random() * 0.9,
        size: 0.6 + Math.random() * 1.4,
        phase: Math.random() * Math.PI * 2,
      })
    }
  }

  static async create(
    canvas: HTMLCanvasElement,
    night: Uint8Array,
    dawn: Uint8Array,
    day: Uint8Array,
    dusk: Uint8Array,
    _mask: Uint8Array,
    _config: string,
  ): Promise<Preview> {
    const ctx = canvas.getContext('2d')
    if (!ctx) throw new Error('2D canvas context unavailable')
    const decoded = await Promise.all([decodeImage(night), decodeImage(dawn), decodeImage(day), decodeImage(dusk)])
    const fallback = decoded[2] ?? decoded[0] ?? decoded.find((img) => img !== null) ?? null
    if (!fallback) throw new Error('No preview image bytes provided')
    const images = decoded.map((img) => img ?? fallback)
    return new Preview(canvas, ctx, images)
  }

  set_time(minutes: number): void {
    this.target = ((minutes % 1440) + 1440) % 1440
  }

  set_weather(name: string): void {
    this.weather = name || 'none'
  }

  set_wind(wind: number): void {
    this.windOverride = Number.isNaN(wind) ? null : Math.max(-2, Math.min(2, wind))
  }

  wind(): number {
    return this.windOverride ?? defaultWindFor(this.weather)
  }

  set_wind_gusts(_enabled: boolean): void {
    // Wind gusts are rendered by the Rust/wgpu engine when built with wasm-bindgen.
  }

  set_config(_text: string): void {
    // Config overrides are handled by the Rust engine when built with wasm-bindgen.
  }

  resize(w: number, h: number): void {
    this.canvas.width = Math.max(1, w)
    this.canvas.height = Math.max(1, h)
  }

  frame(nowMs: number): void {
    if (this.disposed) return
    const dt = this.last === null ? 0 : Math.min(0.1, Math.max(0, (nowMs - this.last) / 1000))
    this.last = nowMs
    this.time += dt

    const diff = clockDiff(this.shown, this.target)
    this.shown =
      Math.abs(diff) < 0.5 ? this.target : (((this.shown + diff * Math.min(1, dt * 4)) % 1440) + 1440) % 1440

    const { width: w, height: h } = this.canvas
    const ctx = this.ctx
    const weights = pictureWeights(this.shown)

    ctx.save()
    ctx.globalAlpha = 1
    ctx.fillStyle = '#0e141c'
    ctx.fillRect(0, 0, w, h)

    for (let i = 0; i < 4; i++) {
      const weight = weights[i]
      const img = this.images[i]
      if (!img || weight <= 0.002) continue
      ctx.globalAlpha = weight
      this.drawCover(img, w, h)
    }

    ctx.globalAlpha = 1
    this.drawWeatherOverlay(dt, w, h)
    ctx.restore()
  }

  private drawCover(img: ImageBitmap, w: number, h: number): void {
    const scale = Math.max(w / img.width, h / img.height)
    const dw = img.width * scale
    const dh = img.height * scale
    const dx = (w - dw) / 2
    const dy = (h - dh) / 2
    this.ctx.drawImage(img, dx, dy, dw, dh)
  }

  private drawWeatherOverlay(dt: number, w: number, h: number): void {
    const ctx = this.ctx
    const activeWind = this.wind()

    if (this.weather === 'cloudy') {
      ctx.fillStyle = 'rgba(28, 38, 52, 0.22)'
      ctx.fillRect(0, 0, w, h)
      return
    }

    if (this.weather === 'fog') {
      const grad = ctx.createLinearGradient(0, 0, 0, h)
      grad.addColorStop(0, 'rgba(210, 220, 232, 0.34)')
      grad.addColorStop(0.6, 'rgba(195, 206, 220, 0.26)')
      grad.addColorStop(1, 'rgba(180, 194, 210, 0.42)')
      ctx.fillStyle = grad
      ctx.fillRect(0, 0, w, h)
      return
    }

    if (this.weather === 'rain' || this.weather === 'storm') {
      const isStorm = this.weather === 'storm'
      ctx.fillStyle = isStorm ? 'rgba(12, 18, 30, 0.38)' : 'rgba(18, 28, 42, 0.22)'
      ctx.fillRect(0, 0, w, h)

      const count = isStorm ? 150 : 95
      const vx = activeWind * 0.32
      const vy = isStorm ? 1.55 : 1.15
      ctx.strokeStyle = isStorm ? 'rgba(210, 228, 255, 0.46)' : 'rgba(205, 224, 250, 0.36)'
      ctx.lineWidth = isStorm ? 1.4 : 1.1
      ctx.beginPath()
      for (let i = 0; i < count; i++) {
        const p = this.particles[i]
        p.x = (p.x + vx * p.speed * dt + 1) % 1
        p.y = (p.y + vy * p.speed * dt) % 1
        const px = p.x * w
        const py = p.y * h
        const len = (isStorm ? 22 : 16) * p.size
        ctx.moveTo(px, py)
        ctx.lineTo(px + vx * len * 1.4, py + len)
      }
      ctx.stroke()

      if (isStorm) {
        this.nextFlash -= dt
        if (this.nextFlash <= 0) {
          this.flash = 0.55
          this.nextFlash = 3 + Math.random() * 5
        }
        if (this.flash > 0.01) {
          ctx.fillStyle = `rgba(225, 238, 255, ${this.flash})`
          ctx.fillRect(0, 0, w, h)
          this.flash *= Math.pow(0.05, dt)
        }
      }
      return
    }

    if (this.weather === 'snow') {
      ctx.fillStyle = 'rgba(205, 220, 240, 0.14)'
      ctx.fillRect(0, 0, w, h)
      ctx.fillStyle = 'rgba(245, 250, 255, 0.78)'
      for (let i = 0; i < 110; i++) {
        const p = this.particles[i]
        const drift = activeWind * 0.14 + Math.sin(this.time * 1.6 + p.phase) * 0.03
        p.x = (p.x + drift * dt + 1) % 1
        p.y = (p.y + 0.16 * p.speed * dt) % 1
        ctx.beginPath()
        ctx.arc(p.x * w, p.y * h, 1.5 + p.size * 1.4, 0, Math.PI * 2)
        ctx.fill()
      }
    }
  }

  free(): void {
    this.disposed = true
    const closed = new Set<ImageBitmap>()
    for (const img of this.images) {
      if (img && !closed.has(img)) {
        closed.add(img)
        img.close()
      }
    }
    this.images = []
  }

  backend(): string {
    return 'Canvas2D'
  }

  timings(): string {
    return 'Canvas 2D preview'
  }

  status(): string {
    const activeWind = this.wind()
    const hh = String(Math.floor(this.shown / 60)).padStart(2, '0')
    const mm = String(Math.floor(this.shown % 60)).padStart(2, '0')
    return `${hh}:${mm} · weather ${this.weather} · wind ${activeWind.toFixed(2)}`
  }
}
