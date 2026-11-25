<script>
  import { app, getAt, save, unsave, run, toast } from './state.svelte.js';
  import { call } from './api.js';
  import { itemId } from './schema.js';

  let { item, onchange = null } = $props();

  const id = $derived('c-' + itemId(item).replace(/[^a-z0-9]/gi, '-'));
  const stored = $derived(item.path ? getAt(app.snap.doc, item.path) : undefined);
  const value = $derived(stored ?? item.def);
  // ↺ only when the file holds something other than the default
  const isSet = $derived(item.path && stored !== undefined && String(stored) !== String(item.def));
  const decimals = $derived(item.int ? 0 : item.step < 0.1 ? 2 : 1);

  function put(v) {
    // a row may save through its own command (the Updates switch)
    if (item.put) { item.put(v); onchange?.(); return; }
    save(item.path, v, item.type === 'range' && !item.int);
    onchange?.();
  }
  function clamp(v) {
    v = Math.min(item.max, Math.max(item.min, v));
    return item.int ? Math.round(v) : Math.round(v * 1000) / 1000;
  }
  const fmt = (v) => (typeof v === 'number' ? v.toFixed(decimals) : v);
  function hl(text) {
    if (!app.q || !text) return null;
    const i = text.toLowerCase().indexOf(app.q.toLowerCase());
    return i < 0 ? null : [text.slice(0, i), text.slice(i, i + app.q.length), text.slice(i + app.q.length)];
  }
  const labelParts = $derived(hl(item.label));
  const helpParts = $derived(hl(item.help));
  const defLabel = $derived(item.labels && item.opts ? item.labels[item.opts.indexOf(item.def)] ?? item.def : item.def === '' ? 'empty' : fmt(item.def));

  async function browse() {
    const p = await call('pick', { kind: item.kind, start: value || null });
    if (p) put(p);
  }
  async function startup() {
    try {
      app.status.startup = await call('set_startup', { on: !app.status.startup });
      toast(app.status.startup ? 'The wallpaper starts with Windows' : 'The wallpaper no longer starts with Windows');
    } catch (e) { toast(String(e), true); }
  }
  const CORNERS = ['top-left', 'top-right', 'bottom-left', 'bottom-right'];

  // Time zones: a comma-separated list ("Asia/Tokyo, Europe/London=Office")
  let ALL_ZONES = [];
  try { ALL_ZONES = Intl.supportedValuesOf('timeZone'); } catch {}
  const zoneList = $derived(item.type === 'zones' ? String(value ?? '').split(/[,;\n]/).map((z) => z.trim()).filter(Boolean) : []);
  let zoneInput = $state('');
  function setZones(list) { put(list.join(', ')); }
  function addZone() {
    const z = zoneInput.trim();
    if (!z) return;
    const name = z.split('=')[0].trim();
    if (!/^(utc|gmt)([+-]\d{1,2}(:\d\d)?)?$/i.test(name) && ALL_ZONES.length && !ALL_ZONES.includes(name)) {
      toast(`“${name}” isn’t a time zone name. Pick one from the list, like Asia/Tokyo`, true);
      return;
    }
    if (!zoneList.some((x) => x.split('=')[0].trim() === name)) setZones([...zoneList, z]);
    zoneInput = '';
  }
</script>

<div class="row" data-k={itemId(item)}>
  <div>
    <div class="lab">
      {#if labelParts}{labelParts[0]}<mark>{labelParts[1]}</mark>{labelParts[2]}{:else}{item.label}{/if}
      {#if item.adv && !app.adv && app.q}<span class="adv-tag">ADVANCED</span>{/if}
    </div>
    {#if item.help}
      <div class="help">{#if helpParts}{helpParts[0]}<mark>{helpParts[1]}</mark>{helpParts[2]}{:else}{item.help}{/if}</div>
    {/if}
  </div>
  <div class="ctl">
    {#if item.type === 'range'}
      <div class="range">
        <input type="range" {id} min={item.min} max={item.max} step={item.step} value={value} aria-label={item.label}
          oninput={(e) => put(clamp(+e.currentTarget.value))}>
        <input class="num" id={id + '-n'} value={fmt(value)} inputmode="decimal" aria-label={item.label + ' value'}
          onchange={(e) => { const v = parseFloat(e.currentTarget.value); if (!isNaN(v)) put(clamp(v)); else e.currentTarget.value = fmt(value); }}>
        <span class="unit">{item.unit || ''}</span>
      </div>
    {:else if item.type === 'switch'}
      <button class="switch" {id} role="switch" aria-checked={String(!!value)} aria-label={item.label} onclick={() => put(!value)}></button>
    {:else if item.type === 'startup'}
      <button class="switch" {id} role="switch" aria-checked={String(!!app.status.startup)} aria-label={item.label} onclick={startup}></button>
    {:else if item.type === 'seg'}
      <div class="seg" role="group" aria-label={item.label}>
        {#each item.opts as o, i}
          <button aria-pressed={String(o === value)} onclick={() => put(o)}>{item.labels ? item.labels[i] : o}</button>
        {/each}
      </div>
    {:else if item.type === 'select'}
      <select {id} aria-label={item.label} onchange={(e) => put(item.int ? +e.currentTarget.value : e.currentTarget.value)}>
        {#if !item.opts.includes(value)}<option value={value} selected>{value}</option>{/if}
        {#each item.opts as o, i}
          <option value={o} selected={o === value}>{item.labels ? item.labels[i] : o}</option>
        {/each}
      </select>
    {:else if item.type === 'scene'}
      <select {id} aria-label={item.label} onchange={(e) => run('scene', { action: 'show', name: e.currentTarget.value }, `Showing ${e.currentTarget.value}`)}>
        {#if !app.snap.active_scene}<option value="" selected>Your pictures</option>{/if}
        {#each app.snap.scenes as s}<option value={s} selected={s === app.snap.active_scene}>{s}</option>{/each}
      </select>
    {:else if item.type === 'text'}
      <input class="text" {id} value={value} placeholder={item.ph || ''} aria-label={item.label}
        onchange={(e) => { const v = e.currentTarget.value.trim(); if (v === '' && item.def === '') unsave(item.path, item.label); else put(v); }}>
    {:else if item.type === 'file'}
      <div class="file">
        <input class="text" {id} value={value} placeholder={item.ph || ''} aria-label={item.label}
          onchange={(e) => { const v = e.currentTarget.value.trim(); if (v === '') unsave(item.path, item.label); else put(v); }}>
        <button class="btn" onclick={browse}>Browse…</button>
      </div>
    {:else if item.type === 'color'}
      <div class="color">
        <input type="color" {id} value={value} aria-label={item.label} onchange={(e) => put(e.currentTarget.value)}>
        <code>{value}</code>
      </div>
    {:else if item.type === 'place'}
      {@const px = getAt(app.snap.doc, item.paths[0])}
      {@const py = getAt(app.snap.doc, item.paths[1])}
      <div class="place">
        <span class="unit">{px != null && py != null ? `${px}, ${py}` : 'Top left (default)'}</span>
        {#if px != null || py != null}
          <button class="btn" onclick={async () => { await unsave(item.paths[0], item.label); unsave(item.paths[1], item.label); }}>Move back</button>
        {/if}
      </div>
    {:else if item.type === 'zones'}
      <div class="zones">
        {#each zoneList as z, i (z)}
          <span class="chip">{z.includes('=') ? z.split('=')[1].trim() : z.split('/').at(-1).replace(/_/g, ' ')}
            <small>{z.split('=')[0].trim()}</small>
            <button aria-label={`Remove ${z}`} title="Remove" onclick={() => setZones(zoneList.filter((_, j) => j !== i))}>×</button>
          </span>
        {/each}
        <div class="file">
          <input class="text" {id} list={id + '-list'} bind:value={zoneInput} placeholder="Add a zone, e.g. Asia/Tokyo" aria-label={item.label}
            onkeydown={(e) => { if (e.key === 'Enter') addZone(); }}>
          <button class="btn" onclick={addZone}>Add</button>
        </div>
        <datalist id={id + '-list'}>{#each ALL_ZONES as z}<option value={z}></option>{/each}</datalist>
      </div>
    {:else if item.type === 'corner'}
      <div class="corners" role="group" aria-label={item.label}>
        {#each CORNERS as c}
          <button aria-pressed={String(c === value)} aria-label={c.replace('-', ' ')} title={c.replace('-', ' ')} onclick={() => put(c)}><i></i></button>
        {/each}
      </div>
    {/if}
    {#if item.path}
      <button class="undo" hidden={!isSet} title={`Back to the default (${defLabel})`} aria-label={`Reset ${item.label}`}
        onclick={() => { unsave(item.path, item.label); onchange?.(); }}>
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/></svg>
      </button>
    {:else}
      <span class="undo-spacer"></span>
    {/if}
  </div>
</div>
