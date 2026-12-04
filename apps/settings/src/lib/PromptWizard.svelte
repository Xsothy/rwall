<script>
  import {
    STYLE_OPTIONS,
    PERSPECTIVE_OPTIONS,
    SKY_OPTIONS,
    INCLUDE_OPTIONS,
    EXCLUDE_OPTIONS,
    THEME_PRESETS,
    createConfig,
    buildFourPrompts,
  } from './promptWizard.js';
  import { toast } from './state.svelte.js';

  let { open = false, initialScene = '', maskPrompt = '', onApply = null, onClose = () => {} } = $props();

  let cfg = $state(createConfig());
  let activeSlot = $state(0);

  $effect(() => {
    if (open) {
      cfg = createConfig(initialScene ? { scene: initialScene } : {});
      activeSlot = 0;
    }
  });

  const four = $derived(buildFourPrompts(cfg));
  const outputs = $derived([
    ['Day', four[0]],
    ['Dawn', four[1]],
    ['Dusk', four[2]],
    ['Night', four[3]],
    ['Mask', maskPrompt],
  ]);
  const current = $derived(outputs[activeSlot] ?? outputs[0]);
  const skyOpt = $derived(SKY_OPTIONS.find((s) => s.id === cfg.sky));

  function toggleInclude(id) {
    cfg.include = cfg.include.includes(id) ? cfg.include.filter((x) => x !== id) : [...cfg.include, id];
  }
  function toggleExclude(id) {
    cfg.exclude = cfg.exclude.includes(id) ? cfg.exclude.filter((x) => x !== id) : [...cfg.exclude, id];
  }

  async function copyCurrent() {
    const [label, text] = current;
    try { await navigator.clipboard.writeText(text); }
    catch {
      const t = document.createElement('textarea'); t.value = text; document.body.append(t); t.select(); document.execCommand('copy'); t.remove();
    }
    toast(`${label} prompt copied`);
  }

  function applyAndClose() {
    if (onApply) onApply({ cfg: $state.snapshot(cfg), prompts: four, horizonPct: skyOpt?.horizonPct ?? 0 });
    onClose();
  }
</script>

{#if open}
  <div class="scrim" role="presentation" onclick={onClose}>
    <div
      class="dialog pw-dlg"
      role="dialog"
      aria-modal="true"
      aria-labelledby="pw-h"
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => { if (e.key === 'Escape') { e.stopPropagation(); onClose(); } }}
    >
      <div class="pw-head">
        <div>
          <h2 id="pw-h">Prompt Wizard</h2>
          <p class="pw-sub">Choose style, perspective, sky, and elements to build tailored prompts.</p>
        </div>
        <button class="btn small" type="button" onclick={onClose}>Close</button>
      </div>

      <div class="pw-row">
        <label for="pw-preset">Load from theme preset</label>
        <select id="pw-preset" class="pw-field" value="" onchange={(e) => {
          const p = THEME_PRESETS.find((x) => x.id === e.currentTarget.value);
          if (p) cfg = createConfig(p);
        }}>
          <option value="">— Pick a theme preset —</option>
          {#each THEME_PRESETS as p (p.id)}
            <option value={p.id}>{p.name} ({p.category})</option>
          {/each}
        </select>
      </div>

      <div class="pw-row">
        <label for="pw-scene">Scene idea {#if cfg.category}<span class="pw-cat">· {cfg.category}</span>{/if}</label>
        <textarea id="pw-scene" class="pw-field" rows="2" bind:value={cfg.scene}></textarea>
      </div>

      <div class="pw-row">
        <span class="pw-lab">Art style</span>
        <div class="pw-chips">
          {#each STYLE_OPTIONS as s (s.id)}
            <button type="button" class="pw-chip" aria-pressed={cfg.style === s.id} onclick={() => (cfg.style = s.id)}>{s.label}</button>
          {/each}
        </div>
        {#if cfg.style === 'custom'}
          <input type="text" class="pw-field" placeholder="e.g. isometric voxel art, oil painting…" bind:value={cfg.customStyle}>
        {/if}
      </div>

      <div class="pw-grid">
        <div class="pw-row">
          <span class="pw-lab">Perspective &amp; angle</span>
          <div class="pw-chips">
            {#each PERSPECTIVE_OPTIONS as p (p.id)}
              <button type="button" class="pw-chip" aria-pressed={cfg.perspective === p.id} title={p.note} onclick={() => (cfg.perspective = p.id)}>{p.label}</button>
            {/each}
          </div>
        </div>
        <div class="pw-row">
          <span class="pw-lab">Sky &amp; horizon</span>
          <div class="pw-chips">
            {#each SKY_OPTIONS as s (s.id)}
              <button type="button" class="pw-chip" aria-pressed={cfg.sky === s.id} onclick={() => (cfg.sky = s.id)}>{s.label}</button>
            {/each}
          </div>
        </div>
      </div>

      <div class="pw-row">
        <span class="pw-lab">Include in scene</span>
        <div class="pw-chips">
          {#each INCLUDE_OPTIONS as o (o.id)}
            <button type="button" class="pw-chip" aria-pressed={cfg.include.includes(o.id)} onclick={() => toggleInclude(o.id)}>{o.label}</button>
          {/each}
        </div>
      </div>

      <div class="pw-row">
        <span class="pw-lab">Keep out (for clean animation)</span>
        <div class="pw-chips">
          {#each EXCLUDE_OPTIONS as o (o.id)}
            <button type="button" class="pw-chip" aria-pressed={cfg.exclude.includes(o.id)} onclick={() => toggleExclude(o.id)}>{o.label}</button>
          {/each}
          <button type="button" class="pw-chip" aria-pressed={cfg.resolution === 'high-res'} onclick={() => (cfg.resolution = cfg.resolution === 'high-res' ? '3840x2160' : 'high-res')}>
            {cfg.resolution === 'high-res' ? 'Size: High resolution' : 'Size: 3840x2160'}
          </button>
        </div>
      </div>

      <div class="pw-out">
        <div class="pw-tabs">
          {#each outputs as [label], i (label)}
            <button type="button" class={i === activeSlot ? 'btn small primary' : 'btn small'} onclick={() => (activeSlot = i)}>{label}</button>
          {/each}
          <button type="button" class="btn small" style="margin-left:auto" onclick={copyCurrent}>Copy {current[0]}</button>
        </div>
        <div class="prompt" style="max-height:140px;overflow-y:auto">{current[1]}</div>
      </div>

      <div class="actions">
        <button class="btn primary" type="button" onclick={applyAndClose}>Apply to this scene</button>
        <button class="btn" type="button" onclick={onClose}>Cancel</button>
      </div>
    </div>
  </div>
{/if}

<style>
  .pw-dlg { width: min(740px, 100%); max-height: calc(100vh - 32px); overflow-y: auto; display: grid; gap: 12px; }
  .pw-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 10px; }
  .pw-head h2 { margin: 0; }
  .pw-sub { margin: 2px 0 0; font-size: 12.5px; color: var(--muted); }
  .pw-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
  .pw-row { display: grid; gap: 5px; }
  .pw-row label, .pw-lab { font-size: 12.5px; font-weight: 600; }
  .pw-cat { font-weight: 400; color: var(--muted); }
  .pw-field { width: 100%; font: inherit; font-size: 13px; padding: 6px 9px; border-radius: 7px; border: 1px solid var(--line); background: var(--sunk); color: inherit; }
  .pw-chips { display: flex; flex-wrap: wrap; gap: 5px; }
  .pw-chip { font: inherit; font-size: 12px; padding: 4px 9px; border-radius: 999px; border: 1px solid var(--line); background: var(--sunk); color: inherit; cursor: pointer; }
  .pw-chip:hover { border-color: var(--muted); }
  .pw-chip[aria-pressed="true"] { background: var(--sun); border-color: var(--sun); color: var(--sun-ink); font-weight: 600; }
  .pw-out { border-top: 1px solid var(--line); padding-top: 10px; display: grid; gap: 8px; }
  .pw-tabs { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
</style>
