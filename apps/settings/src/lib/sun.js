// The part of the day and the pictures of the scene being shown.
import { getAt } from './state.svelte.js';

export const SLOTS = [
  ['day', 'Day', 'Make this one first.'],
  ['dawn', 'Dawn', 'Around sunrise.'],
  ['dusk', 'Dusk', 'Around sunset.'],
  ['night', 'Night', 'Also used when another picture is missing.'],
];

/** Sunrise and sunset in minutes after midnight: from the weather, or a rough 06:00 / 18:00. */
export function sunTimes(status) {
  const w = status?.weather;
  if (w && w.sunrise_min > 0 && w.sunset_min > w.sunrise_min) return { rise: w.sunrise_min, set: w.sunset_min, real: true };
  return { rise: 360, set: 1080, real: false };
}

/** dawn / day / dusk / night now, as the wallpaper picks its picture (or the held one). */
export function partNow(doc, status, now = new Date()) {
  const mode = getAt(doc, ['images', 'mode']);
  if (['dawn', 'day', 'dusk', 'night'].includes(mode)) return mode;
  const { rise, set } = sunTimes(status);
  const m = now.getHours() * 60 + now.getMinutes();
  if (Math.abs(m - rise) <= 45) return 'dawn';
  if (Math.abs(m - set) <= 45) return 'dusk';
  return m > rise && m < set ? 'day' : 'night';
}

/** Where the scene's pictures live in the file: [scenes.<name>] or, with no scenes, [images]. */
export function sceneBase(snap) {
  return snap.active_scene ? ['scenes', snap.active_scene] : ['images'];
}

export function scenePictures(snap, name) {
  const base = name ? ['scenes', name] : sceneBase(snap);
  const out = {};
  for (const [k] of SLOTS) {
    const v = getAt(snap.doc, [...base, k]);
    out[k] = typeof v === 'string' && v.trim() ? v : null;
  }
  return out;
}

export const hhmm = (m) => `${String(Math.floor(m / 60)).padStart(2, '0')}:${String(Math.round(m % 60)).padStart(2, '0')}`;
