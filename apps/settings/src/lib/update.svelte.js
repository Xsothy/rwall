// Updates: the status from the Rust side (it does all the network), Check now, Later / Skip,
// and Update now with its progress. The page never talks to the internet itself.
import { call, listen } from './api.js';
import { app, toast, refresh } from './state.svelte.js';

export const upd = $state({
  st: null,          // update_status
  checking: false,
  // the install: idle | working | launched | error
  phase: 'idle',
  done: 0,
  total: 0,
  version: '',
  error: '',
  // started from the Windows notification (--update-now)
  fromToast: false,
  // the version whose popup was closed with "Not now" (this window only; Later and Skip are saved)
  notNow: "",
});

let listening = false;
async function listenOnce() {
  if (listening) return;
  listening = true;
  try {
    await listen('update-progress', (e) => {
      if (upd.phase !== 'working') return;
      upd.done = e.payload.done;
      upd.total = e.payload.total;
    });
  } catch {}
}

/** On opening the window: the status, a background check if one is due, and --update-now. */
export async function initUpdates() {
  await listenOnce();
  try { upd.st = await call('update_status'); } catch {}
  let now = false;
  try { now = await call('update_now_requested'); } catch {}
  if (now) {
    upd.fromToast = true;
    install();
    return;
  }
  // checks on its side only when checks are on and the last try is over an hour old
  upd.checking = true;
  try { upd.st = await call('update_check', { auto: true }); } catch {} finally { upd.checking = false; }
}

export async function checkNow() {
  if (upd.checking) return;
  upd.checking = true;
  try {
    upd.st = await call('update_check', { auto: false });
    if (upd.st.last_error) toast(upd.st.last_error, true);
    else toast(upd.st.newer ? `RWall ${upd.st.latest.version} is out` : 'You have the newest version');
  } catch (e) { toast(String(e), true); } finally { upd.checking = false; }
}

export async function later() {
  try { upd.st = await call('update_later'); toast('OK. RWall will remind you in a week'); } catch (e) { toast(String(e), true); }
}

export async function skip() {
  try { upd.st = await call('update_skip'); toast('Skipped. RWall will tell you about the next version'); } catch (e) { toast(String(e), true); }
}

/** "Skip small updates" (0.0.x): saved in rwall-state.json; the Updates page can turn it back off. */
export async function skipPatches(on) {
  try {
    upd.st = await call('update_skip_patches', { on });
    toast(on ? 'OK. RWall won’t tell you about small updates' : 'RWall will tell you about small updates again');
  } catch (e) { toast(String(e), true); }
}

/** The "Check for updates" switch: saved in wallpaper.toml with its comments kept. */
export async function setCheck(on) {
  if (app.snap) (app.snap.doc.updates ??= {}).check = on;
  try {
    upd.st = await call('update_set_check', { on });
    await refresh();
    toast(on ? 'RWall will look for updates once a day' : 'RWall won’t look for updates');
  } catch (e) { toast(String(e), true); }
}

export async function install() {
  if (upd.phase === 'working' || upd.phase === 'launched') return;
  Object.assign(upd, { phase: 'working', done: 0, total: 0, error: '', version: upd.st?.latest?.version || '' });
  try {
    const r = await call('update_install');
    upd.version = r?.version || upd.version;
    upd.phase = 'launched';
  } catch (e) {
    if (String(e).includes('cancelled')) {
      upd.phase = 'idle';
      toast('Update cancelled. Nothing was installed');
    } else {
      upd.phase = 'error';
      upd.error = String(e);
    }
  }
  try { upd.st = await call('update_status'); } catch {}
}

export async function cancel() {
  try { await call('update_cancel'); } catch {}
}

/** Close the "RWall Y is out" popup until Settings is opened again. */
export function notNow() {
  upd.notNow = upd.st?.latest?.version || "";
}

export function closeInstall() {
  upd.phase = 'idle';
  upd.fromToast = false;
}

export async function openLink(url) {
  try { await call('open_link', { url }); } catch (e) { toast(String(e), true); }
}

/** "35.2 MB" */
export function mb(bytes) {
  return `${(bytes / 1e6).toFixed(bytes >= 1e8 ? 0 : 1)} MB`;
}

/** Text with **bold** parts, as pieces to show with {#each}: never as HTML. */
export function boldParts(text) {
  return String(text ?? '').split(/\*\*(.+?)\*\*/g).map((t, i) => ({ t, b: i % 2 === 1 })).filter((p) => p.t);
}

/** "5 minutes ago", "yesterday" */
export function ago(secs, now = Date.now() / 1000) {
  if (!secs) return 'never';
  const d = Math.max(0, now - secs);
  if (d < 90) return 'just now';
  if (d < 3600) return `${Math.round(d / 60)} minutes ago`;
  if (d < 2 * 3600) return 'an hour ago';
  if (d < 86400) return `${Math.round(d / 3600)} hours ago`;
  if (d < 2 * 86400) return 'yesterday';
  return `${Math.round(d / 86400)} days ago`;
}
