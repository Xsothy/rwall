<script>
  import { onMount } from 'svelte';
  import { app, setMode, refresh, poll, getAt } from './lib/state.svelte.js';
  import { call, isPreview } from './lib/api.js';
  import { pages, MENU, itemId } from './lib/schema.js';
  import { svg } from './lib/icons.js';
  import { sunTimes, hhmm } from './lib/sun.js';
  import Group from './lib/Group.svelte';
  import Row from './lib/Row.svelte';
  import Hero from './lib/Hero.svelte';
  import Reset from './lib/Reset.svelte';
  import LiveWeather from './lib/LiveWeather.svelte';
  import Pictures from './lib/Pictures.svelte';
  import UpdateBanner from './lib/UpdateBanner.svelte';
  import Updates from './lib/Updates.svelte';
  import WhatsNew from './lib/WhatsNew.svelte';
  import GetMore from './lib/GetMore.svelte';
  import HomeLinks from './lib/HomeLinks.svelte';
  import Notes from './lib/Notes.svelte';
  import { handleRequest } from './lib/getmore.svelte.js';
  import { upd, initUpdates } from './lib/update.svelte.js';

  let error = $state('');
  let scroller = $state();

  // start: the snapshot, the page asked for (rwall.exe --settings weather), then poll the status
  onMount(() => {
    (async () => {
      try {
        await refresh();
        const want = (await call('start_page')) || location.hash.slice(1).split(',')[0];
        if (location.hash.includes(',adv')) setMode(true);
        if (want) {
          const w = want.toLowerCase();
          const m = MENU.find((x) => x.id === w);
          const hit = (m && all.find((p) => p.id === m.pages[0])) || all.find((p) => p.id === w || p.name.toLowerCase().startsWith(w)) || all.find((p) => p.name.toLowerCase().includes(w));
          if (hit) app.page = hit.id;
        }
        poll();
        // --add theme:<id>: show its confirm card (it never installs without the click)
        try { handleRequest(await call('add_requested')); } catch {}
        // the update status, a background check when due, and --update-now (all on the Rust side)
        initUpdates();
      } catch (e) { error = String(e); }
    })();
    // a second Settings started with --add leaves its request for this window
    const t = setInterval(async () => { const st = await poll(); if (st?.add) handleRequest(st.add); }, 1500);
    return () => clearInterval(t);
  });

  const all = $derived(app.snap ? pages(app.snap, app) : []);
  const page = $derived(all.find((p) => p.id === app.page) || all[0]);
  // the menu item this page is under, and its tabs (the pages next to it)
  const menuOf = (id) => MENU.find((m) => m.pages.includes(id)) || MENU[0];
  const cur = $derived(menuOf(page?.id));
  const tabs = $derived(cur.pages.map((id) => all.find((p) => p.id === id)).filter(Boolean));
  // the tab you were on last, per menu item (this window only)
  const lastTab = {};
  $effect(() => { if (page) lastTab[cur.id] = page.id; });
  const menuChanged = (m) => m.pages.some((id) => { const p = all.find((x) => x.id === id); return p && changedOn(p); });
  const hiddenCount = $derived(all.flatMap((p) => p.groups.flatMap((g) => (g.items || []).filter((it) => it.adv || g.adv))).length);

  // a dot on pages where something differs from its default
  function changedOn(p) {
    return p.groups.some((g) => (g.items || []).some((it) => {
      if (!it.path || it.id?.startsWith('quick')) return false;
      // against a fresh install where it sets the value, else the built-in default
      const v = getAt(app.snap.doc, it.path) ?? it.def;
      const fresh = app.snap.fresh ? getAt(app.snap.fresh, it.path) ?? it.def : it.def;
      return String(v) !== String(fresh);
    }));
  }

  // search: every setting on every page, advanced ones too
  const results = $derived.by(() => {
    const q = app.q.trim().toLowerCase();
    if (!q) return [];
    const seen = new Set();
    const out = [];
    for (const p of all) for (const g of p.groups) {
      if (!g.items) continue;
      const hits = g.items.filter((it) => {
        const k = it.path ? it.path.join('.') : itemId(it);
        if (seen.has(k)) return false;
        const match = `${it.label} ${it.help || ''} ${p.name} ${g.title || ''}`.toLowerCase().includes(q);
        if (match) seen.add(k);
        return match;
      });
      if (hits.length) out.push({ p, g, hits });
    }
    return out;
  });

  function go(id, k) {
    app.q = '';
    app.page = id;
    scroller?.scrollTo(0, 0);
    if (k) setTimeout(() => {
      const r = document.querySelector(`.row[data-k="${CSS.escape(k)}"]`);
      if (r) { r.scrollIntoView({ block: 'center' }); r.classList.add('flash'); setTimeout(() => r.classList.remove('flash'), 1700); }
    }, 30);
  }

  // the day strip: night / dawn / day / dusk along today's real sun
  const sun = $derived(sunTimes(app.status));
  let nowMin = $state(new Date().getHours() * 60 + new Date().getMinutes());
  $effect(() => {
    const t = setInterval(() => { const d = new Date(); nowMin = d.getHours() * 60 + d.getMinutes(); }, 30000);
    return () => clearInterval(t);
  });
  const track = $derived.by(() => {
    const pct = (m) => `${(Math.min(1440, Math.max(0, m)) / 1440 * 100).toFixed(2)}%`;
    const { rise, set } = sun;
    const stops = [[0, 'night'], [rise - 45, 'night'], [rise, 'dawn'], [rise + 45, 'day'], [set - 45, 'day'], [set, 'dusk'], [set + 45, 'night'], [1440, 'night']];
    return `linear-gradient(90deg, ${stops.map(([m, b]) => `var(--band-${b}) ${pct(m)}`).join(', ')})`;
  });
  const city = $derived(app.snap ? getAt(app.snap.doc, ['weather', 'city']) ?? 'Phnom Penh' : '');

  function keydown(e) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); document.getElementById('q')?.focus(); }
    if (e.key === 'Escape' && app.q) app.q = '';
  }
</script>

<svelte:window onkeydown={keydown} />

{#if error}
  <div class="page"><h1>rwall Settings couldn’t start</h1><p class="err">{error}</p></div>
{:else if app.snap}
  <div class="app">
    <aside class="side">
      <div class="brand"><div class="brand-mark" aria-hidden="true"></div><div><b>rwall</b><small>settings{isPreview ? ' · browser preview' : ''}</small></div></div>
      <div class="search">
        <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>
        <input id="q" type="search" placeholder="Search settings" aria-label="Search settings" autocomplete="off" bind:value={app.q}>
        <kbd>Ctrl K</kbd>
      </div>
      <nav aria-label="Settings pages">
        {#each MENU as m (m.id)}
          <button class="nav-btn" aria-current={!app.q && m.id === cur.id ? 'page' : null} onclick={() => go(lastTab[m.id] || m.pages[0])}>
            {@html svg(m.icon)}<span>{m.name}</span>
            {#if m.id === 'about' && upd.st?.offer}<span class="dot new" title="A new version is out"></span>
            {:else if menuChanged(m)}<span class="dot" title="Something here differs from the default"></span>{/if}
          </button>
        {/each}
      </nav>
      <div class="mode" role="group" aria-label="How many settings to show">
        <button aria-pressed={String(!app.adv)} onclick={() => setMode(false)}>Simple</button>
        <button aria-pressed={String(app.adv)} onclick={() => setMode(true)}>Advanced</button>
      </div>
      <div class="mode-note">{app.adv ? 'Showing every setting.' : `${hiddenCount} fine-tuning settings are hidden.`}</div>
    </aside>

    <main class="main">
      <div class="sunstrip">
        <div class="where"><b>{city}</b>{#if sun.real}&nbsp;· sunrise {hhmm(sun.rise)} · sunset {hhmm(sun.set)}{/if}</div>
        <div class="bar" aria-hidden="true">
          <div class="bar-track" style="background:{track}"></div>
          <div class="bar-now" style="left: calc({(nowMin / 1440 * 100).toFixed(2)}% - 1px)"></div>
        </div>
        <span class="chip" class:off={!app.status.running}><i></i><span>{app.status.running ? 'Wallpaper running' : 'Wallpaper stopped'}</span></span>
      </div>

      <div class="scroll" bind:this={scroller}>
        <div class="page">
          <UpdateBanner />
          {#if app.q.trim()}
            <div class="page-head"><h1>Settings matching “{app.q.trim()}”</h1><p>Change them right here. Advanced settings are included.</p></div>
            {#each results as r}
              <section class="group">
                <div class="group-head">
                  <span class="result-page">{r.p.name} › {r.g.tabs ? `${r.g.title} ${(r.g.tabsList.find((t) => t.id === r.g.current) || {}).name || ''}` : r.g.title}</span>
                  <button class="btn small" style="margin-left:auto" onclick={() => go(r.p.id, itemId(r.hits[0]))}>Open page</button>
                </div>
                <div class="rows">{#each r.hits as item}<Row {item} />{/each}</div>
              </section>
            {:else}
              <p class="noresult">No setting matches. Try a word like “rain”, “shadow”, “fps” or “piano”.</p>
            {/each}
          {:else if page}
            <div class="page-head"><h1>{cur.name}</h1>
              {#if tabs.length > 1}
                <div class="page-tabs" role="tablist" aria-label={cur.name}>
                  {#each tabs as tp (tp.id)}
                    <button role="tab" class="page-tab" aria-selected={tp.id === page.id} onclick={() => go(tp.id)}>{@html svg(tp.icon)}<span>{tp.name}</span></button>
                  {/each}
                </div>
              {/if}
              <p>{page.intro}</p></div>
            {#each page.groups as g}
              {#if g.custom === 'hero'}<Hero />
              {:else if g.custom === 'homelinks'}<HomeLinks />
              {:else if g.custom === 'reset'}<Reset />
              {:else if g.custom === 'live'}<LiveWeather />
              {:else if g.custom === 'pictures'}<Pictures />
              {:else if g.custom === 'updates'}<Updates />
              {:else if g.custom === 'whatsnew'}<WhatsNew />
              {:else if g.custom === 'getmore'}<GetMore />
              {:else if g.custom === 'notes'}<Notes />
              {:else if !g.adv || app.adv}<Group group={g} />
              {/if}
            {/each}
          {/if}
        </div>
      </div>
    </main>
  </div>
  <div class="toast" class:show={!!app.toast} class:err={app.toastErr} role="status">{app.toast}</div>
{/if}
