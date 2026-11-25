// A port of RWall's picture_weights (engine/src/grade.rs) with the README defaults and no
// weather: sunrise 06:00, sunset 18:00, dawn_minutes = dusk_minutes = 60.
// Pictures blend night -> dawn -> day -> dusk -> night with ~1 h fades.

export const SLOTS = ['night', 'dawn', 'day', 'dusk'] as const
export type CycleSlot = (typeof SLOTS)[number]

const smooth = (t: number) => {
  const x = Math.min(1, Math.max(0, t))
  return x * x * (3 - 2 * x)
}

/** Weights [night, dawn, day, dusk] at minute `t` of the day (0..1440). */
export function pictureWeights(t: number, rise = 360, set = 1080, hold: [number, number] = [60, 60]): number[] {
  const [dh, kh] = [hold[0] / 2, hold[1] / 2]
  const keys: [number, number][] = [
    [rise - dh - 50, 0],
    [rise - dh, 1],
    [rise + dh, 1],
    [rise + dh + 60, 2],
    [set - kh - 60, 2],
    [set - kh, 3],
    [set + kh, 3],
    [set + kh + 50, 0],
  ]
  const w = [0, 0, 0, 0]
  const first = keys[0]
  const last = keys[keys.length - 1]
  if (t <= first[0] || t >= last[0]) {
    w[last[1]] = 1
    return w
  }
  let i = 0
  for (let k = 0; k < keys.length - 1; k++) {
    if (t >= keys[k][0] && t < keys[k + 1][0]) {
      i = k
      break
    }
  }
  const [a, b] = [keys[i], keys[i + 1]]
  const f = smooth((t - a[0]) / Math.max(1e-3, b[0] - a[0]))
  w[a[1]] += 1 - f
  w[b[1]] += f
  return w
}

export function formatClock(minutes: number): string {
  const m = ((Math.round(minutes) % 1440) + 1440) % 1440
  return `${String(Math.floor(m / 60)).padStart(2, '0')}:${String(m % 60).padStart(2, '0')}`
}
