<script>
  import { app, getAt, save, setMode, toast, run } from './state.svelte.js';
  import { NOTES } from './schema.js';
  import { svg } from './icons.js';
  import { call } from './api.js';
  import Row from './Row.svelte';
  import { openGetMore } from './getmore.svelte.js';

  // Widgets: import from a folder or a .zip, remove one
  async function importWidget(kind) {
    const s = await run('import_widget', { kind });
    if (s?.imported) {
      const w = s.imported;
      toast(w.replaced ? `${w.name} updated` : `${w.name} imported. Switch on “Show it” to put it on the desktop`);
    }
  }
  let confirmRemove = $state(false);
  async function removeWidget() {
    if (!confirmRemove) { confirmRemove = true; setTimeout(() => (confirmRemove = false), 4000); return; }
    confirmRemove = false;
    await run('remove_widget', { id: group.widgetId }, `${group.title} removed`);
  }
  async function addWidgetCopy() {
    await run('add_widget_copy', { id: group.widgetId }, `New ${group.title.toLowerCase()} created`);
  }
  async function openFolder() {
    try { await call('open_widgets_folder'); } catch (e) { toast(String(e), true); }
  }

  let { group } = $props();

  const shown = $derived(group.items.filter((it) => app.adv || !it.adv));
  const hidden = $derived(group.items.length - shown.length);
  const tabName = $derived(group.tabs ? (group.tabsList.find((t) => t.id === group.current) || group.tabsList[0]).name : '');

  function pickTab(t) {
    app[group.tabs] = t.id;
  }

  // Piano keys: the chosen range on a small keyboard
  const low = $derived(NOTES.indexOf(getAt(app.snap.doc, ['piano', 'low']) ?? 'C3'));
  const high = $derived(NOTES.indexOf(getAt(app.snap.doc, ['piano', 'high']) ?? 'C6'));

  // Performance: GPU work relative to 30 fps at full size
  const fps = $derived(getAt(app.snap.doc, ['fps']) ?? 30);
  const scale = $derived(getAt(app.snap.doc, ['render_scale']) ?? 1);
  const work = $derived(Math.round((fps / 30) * scale * scale * 100));

  // Weather looks: show this weather on the desktop while editing
  const shownSim = $derived(getAt(app.snap.doc, ['weather', 'simulate']) ?? 'live');
  const look = $derived(group.tabs === 'look' ? app.snap.looks.find((l) => l.key === group.current) : null);
</script>

<section class="group">
  <div class="group-head">
    <h2>{group.tabs ? `${group.title} ${tabName.toLowerCase()}` : group.title}</h2>
    {#if group.note}<p>{group.note}</p>{/if}
  </div>
  {#if group.tabs}
    <div class="tabs" role="group" aria-label={group.title}>
      {#each group.tabsList as t}
        <button class="tab" aria-pressed={String(t.id === group.current)} onclick={() => pickTab(t)}>
          {#if t.icon}{@html svg(t.icon)}{:else if t.swatch}<span class="sw" style="background:{t.swatch}; border: 1px solid var(--line)"></span>{/if}
          {t.name}
        </button>
      {/each}
    </div>
  {/if}
  {#if group.custom === 'lookPreview' && look}
    <div class="preview-bar">
      {#if shownSim === look.sim}
        <span class="on">● Showing {look.sim === 'clear' ? 'clear weather' : look.label.toLowerCase()} on the desktop</span>
      {:else}
        <button class="btn small" onclick={() => { save(['weather', 'simulate'], look.sim, false, true); toast(`The desktop shows ${look.label.toLowerCase()} while you edit`); }}>Show {look.label.toLowerCase()} on the desktop</button>
      {/if}
      {#if shownSim !== 'live'}
        <button class="btn small" onclick={() => { save(['weather', 'simulate'], 'live', false, true); toast('Back to the live weather'); }}>Back to live weather</button>
      {/if}
    </div>
  {/if}
  <div class="rows">
    {#each shown as item (item.id || item.path.join('.'))}
      <Row {item} />
    {/each}
  </div>
  {#if group.custom === 'widgetImport'}
    <div class="preview-bar">
      <button class="btn small" onclick={() => importWidget('zip')}>Import .zip…</button>
      <button class="btn small" onclick={() => importWidget('folder')}>Import folder…</button>
      <button class="btn small" onclick={openFolder}>Open widgets folder</button>
      <button class="btn small" onclick={() => openGetMore('widgets')}>Get more widgets</button>
    </div>
  {/if}
  {#if group.custom === 'widgetRemove'}
    <div class="preview-bar">
      {#if group.widgetMultiple}
        <button class="btn small" onclick={addWidgetCopy}>+ New {group.title}</button>
      {/if}
      <button class="btn small" onclick={removeWidget}>{confirmRemove ? `Click again to delete ${group.title}` : 'Remove widget'}</button>
    </div>
  {/if}
  {#if group.custom === 'keys'}
    <div class="keys" aria-label={`${high - low + 1} white keys from ${NOTES[low]} to ${NOTES[high]}`}>
      {#each NOTES as n, i}
        <div class="k" class:on={i >= low && i <= high} class:c={n[0] === 'C'} data-n={n}></div>
      {/each}
    </div>
  {/if}
  {#if group.custom === 'meter'}
    <div class="meter">
      <div class="meter-bar"><i style="width:{Math.min(100, work / 2)}%; background:{work <= 70 ? 'var(--good)' : work <= 130 ? 'var(--warn)' : 'var(--bad)'}"></i></div>
      <small>GPU work: about {work} % of the default (30 fps at full size).</small>
    </div>
  {/if}
  {#if group.custom === 'lookPreview' && look}
    <p class="note">Saved as [presets.{look.preset}] in the settings file. ↺ puts a value back to the built-in look.</p>
  {/if}
  {#if hidden}
    <div class="more"><button onclick={() => setMode(true)}>Show {hidden} more in Advanced</button></div>
  {/if}
</section>
