// Shared state: the latest snapshot of the settings file, the wallpaper's status, and the UI.
import { call } from './api.js';

export const app = $state({
  snap: null,
  status: { running: false, startup: false, weather: null },
  page: 'wallpaper',
  adv: false,
  q: '',
  toast: '',
  toastErr: false,
  // which tab each tabbed group is on
  look: 'rain',
  moment: 'sunset',
  tone: 'rain',
  confirmReset: false,
});

try { app.adv = localStorage.getItem('rwall-mode') === 'adv'; } catch {}

let toastT;
export function toast(msg, err = false) {
  app.toast = msg; app.toastErr = err;
  clearTimeout(toastT);
  toastT = setTimeout(() => (app.toast = ''), err ? 5000 : 2200);
}

export function setMode(adv) {
  app.adv = adv;
  try { localStorage.setItem('rwall-mode', adv ? 'adv' : 'simple'); } catch {}
}

export const getAt = (doc, path) => path.reduce((a, k) => (a == null ? undefined : a[k]), doc);

/** Run a command that returns a fresh snapshot; errors show as a toast. */
export async function run(cmd, args, ok) {
  try {
    const s = await call(cmd, args);
    if (s && s.doc) app.snap = s;
    if (ok) toast(typeof ok === 'function' ? ok(s) : ok);
    return s;
  } catch (e) {
    toast(String(e), true);
    return null;
  }
}

const SAVED = 'Saved. The wallpaper updates within a second';

/** Write one value. Slider drags call this often; only the last value of a burst is sent. */
const pending = new Map();
export function save(path, value, float = false, quiet = false) {
  const key = path.join('\u0000');
  // show it at once, before the round trip
  if (app.snap) {
    let o = app.snap.doc;
    for (const k of path.slice(0, -1)) o = o[k] ??= {};
    o[path.at(-1)] = value;
  }
  clearTimeout(pending.get(key));
  pending.set(key, setTimeout(() => {
    pending.delete(key);
    run('set_value', { path, value, float }, quiet ? null : SAVED);
  }, 120));
}

export function unsave(path, label) {
  return run('unset_value', { path }, `${label} is back to its default`);
}

export async function refresh() {
  const s = await call('snapshot');
  app.snap = s;
}

export async function poll() {
  try {
    const st = await call('status');
    app.status = st;
    if (st.reloaded) {
      await refresh();
      toast('Reloaded: the settings file was changed outside this window');
    }
    return st;
  } catch { return null; }
}
