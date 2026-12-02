// Get more: the theme and widget list from the website, and adding one. The Rust side does all
// the network. The list is fetched only when this page is opened, and nothing is downloaded
// until the person presses Add on the confirm card.
import { call, listen } from './api.js';
import { app, toast } from './state.svelte.js';

export const gm = $state({
  loaded: false,
  loading: false,
  error: '',
  themes: [],
  widgets: [],
  addons: [],                 // the piano (shown on the Widgets tab)
  tab: 'themes',              // 'themes' | 'widgets'
  confirm: null,              // the item the confirm card is about
  notice: '',                 // e.g. a link to something that isn't in the list
  // adding: idle | working | clash | done
  phase: 'idle',
  item: null,
  done: 0,
  total: 0,
  result: null,               // { state, kind, id, name, replaced, warnings }
  error2: '',
});

let listening = false;
async function listenOnce() {
  if (listening) return;
  listening = true;
  try {
    await listen('pack-progress', (e) => {
      if (gm.phase !== 'working') return;
      gm.done = e.payload.done;
      gm.total = e.payload.total;
    });
  } catch {}
}

/** Open the page (from a link on the Pictures or Widgets page). */
export function openGetMore(tab) {
  if (tab) gm.tab = tab;
  app.page = 'getmore';
}

/** Fetch the list. Only called when the page is open (or a link asked for it). */
export async function loadList() {
  if (gm.loading) return;
  await listenOnce();
  gm.loading = true;
  gm.error = '';
  try {
    const r = await call('catalog_load');
    gm.themes = r.themes;
    gm.widgets = r.widgets;
    gm.addons = r.addons || [];
    gm.loaded = true;
  } catch (e) {
    gm.error = String(e);
    gm.loaded = false;
  } finally {
    gm.loading = false;
  }
}

/** The page just opened: load once. (A failed try shows its error; "Try again" reloads.) */
export function ensureLoaded() {
  if (!gm.loaded && !gm.loading && !gm.error) loadList();
}

/** Show the confirm card for an item. Nothing is downloaded yet. */
export function ask(item) {
  gm.notice = '';
  gm.confirm = item;
}

export function dismissConfirm() {
  gm.confirm = null;
}

/** `rwall-settings --add theme:<id>`, or a link handed over by another copy of Settings. */
export async function handleRequest(req) {
  if (!req || (req.kind !== 'theme' && req.kind !== 'widget')) return;
  gm.tab = req.kind === 'theme' ? 'themes' : 'widgets';
  app.page = 'getmore';
  app.q = '';
  if (gm.phase === 'working') { toast('Something is already being added. Wait for it to finish', true); return; }
  gm.error = '';
  await loadList();
  if (!gm.loaded) return;
  const list = req.kind === 'theme' ? gm.themes : [...gm.addons, ...gm.widgets];
  const it = list.find((x) => x.id === req.id);
  if (!it) {
    gm.notice = 'That isn’t in the list. It may have been taken down. You can look at the list below.';
  } else if (it.state === 'newer') {
    gm.notice = `${it.name} needs a newer RWall. Update RWall first, then try again.`;
  } else if (it.state === 'added') {
    gm.notice = `${it.name} is already added.`;
  } else {
    ask(it);
  }
}

function settle(item, r) {
  const list = item.kind === 'theme' ? gm.themes : item.kind === 'addon' ? gm.addons : gm.widgets;
  const it = list.find((x) => x.id === item.id);
  if (it) { it.state = 'added'; it.installed = it.version; }
}

/** The confirm card's Add. */
export async function add() {
  const item = gm.confirm;
  if (!item || gm.phase === 'working') return;
  gm.confirm = null;
  Object.assign(gm, { phase: 'working', item, done: 0, total: item.size, result: null, error2: '' });
  try {
    const s = await call('pack_install', { kind: item.kind, id: item.id });
    take(s, item);
  } catch (e) {
    const t = String(e);
    if (t.includes('Cancelled')) { gm.phase = 'idle'; toast('Cancelled. Nothing was added'); }
    else { gm.phase = 'idle'; gm.error2 = t; }
  }
}

function take(s, item) {
  if (s?.doc) app.snap = s;
  const r = s?.pack;
  gm.result = r;
  if (r?.state === 'clash') { gm.phase = 'clash'; return; }
  if (r?.state === 'cancelled') { gm.phase = 'idle'; toast('Cancelled. Nothing was changed'); return; }
  gm.phase = 'done';
  settle(item, r);
}

/** "replace", "keep" or "cancel" for a scene that has the same name. */
export async function choose(choice) {
  const item = gm.item;
  gm.phase = 'working';
  try {
    take(await call('pack_theme_choice', { choice }), item);
  } catch (e) {
    gm.phase = 'idle';
    gm.error2 = String(e);
  }
}

export async function cancelDownload() {
  try { await call('pack_cancel'); } catch {}
}

export function closeResult() {
  gm.phase = 'idle';
  gm.result = null;
  gm.item = null;
}

/** After a theme is added: show it on the desktop now. */
export async function useNow() {
  const name = gm.result?.name;
  if (!name) return;
  try {
    const s = await call('scene', { action: 'show', name });
    if (s?.doc) app.snap = s;
    toast(`Showing “${name}” on the desktop`);
    closeResult();
  } catch (e) { toast(String(e), true); }
}

/** "35.2 MB" */
export function size(bytes) {
  return bytes >= 1e6 ? `${(bytes / 1e6).toFixed(bytes >= 1e8 ? 0 : 1)} MB` : `${Math.max(1, Math.round(bytes / 1e3))} KB`;
}
