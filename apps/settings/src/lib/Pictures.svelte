<script>
  import { app, getAt, save, unsave, run, toast } from './state.svelte.js';
  import { call } from './api.js';
  import { SLOTS, sceneBase, scenePictures } from './sun.js';
  import Thumb from './Thumb.svelte';
  import { openGetMore } from './getmore.svelte.js';
  import PromptWizard from './PromptWizard.svelte';

  const base = $derived(sceneBase(app.snap));
  const pics = $derived(scenePictures(app.snap));
  const name = $derived(app.snap.active_scene);
  const idea = $derived(getAt(app.snap.doc, [...base, 'idea']) ?? '');

  // scene actions
  let renaming = $state(null);
  let confirmDelete = $state(false);
  const firstPic = (n) => { const p = scenePictures(app.snap, n); return p.day || p.dawn || p.dusk || p.night; };

  async function newScene() {
    const had = app.snap.scenes.length > 0;
    const s = await run('scene', { action: 'new' });
    if (s) { renaming = s.done; confirmDelete = false; toast(had || !s.scenes.includes('My pictures') ? `New scene “${s.done}”: pick its pictures below` : `New scene “${s.done}”. Your earlier pictures are in “My pictures”`); }
  }
  async function saveName() {
    const s = await run('scene', { action: 'rename', name, to: renaming });
    if (s) renaming = null;
  }

  // export this scene as a theme pack (.zip), import one from this PC
  let exporting = $state(null); // the author name while the export form is open
  function startExport() {
    renaming = null; confirmDelete = false;
    try { exporting = localStorage.getItem('rwall-author') || ''; } catch { exporting = ''; }
  }
  async function doExport() {
    const author = exporting.trim();
    if (!author) return;
    try { localStorage.setItem('rwall-author', author); } catch {}
    try {
      const r = await call('theme_export', { name: name ?? null, author });
      exporting = null;
      if (r?.saved) toast(`Saved ${r.file}. Anyone with RWall can add it with Import theme`);
      for (const w of r?.warnings || []) toast(`Note: ${w}`);
    } catch (e) { toast(String(e), true); }
  }
  let imported = $state(null); // { state: 'clash' | 'done', name, replaced, warnings }
  function takeImport(s) {
    if (s?.doc) app.snap = s;
    const r = s?.pack;
    if (!r || r.state === 'none') return;
    if (r.state === 'cancelled') { imported = null; toast('Cancelled. Nothing was changed'); return; }
    imported = r;
  }
  async function importTheme() {
    try { takeImport(await call('theme_import')); } catch (e) { toast(String(e), true); }
  }
  async function answerImport(choice) {
    try { takeImport(await call('pack_theme_choice', { choice })); } catch (e) { imported = null; toast(String(e), true); }
  }
  async function showImported() {
    const n = imported?.name;
    imported = null;
    if (n) await run('scene', { action: 'show', name: n }, `Showing “${n}”`);
  }

  // prompts for the image generator
  let prompts = $state(['', '', '', '']);
  let wizardOpen = $state(false);
  let wizardPrompts = $state(null);
  let wizardIdea = $state(null);
  const shownPrompts = $derived(wizardPrompts ?? prompts);
  $effect(() => {
    const i = idea;
    if (wizardIdea !== null && i === wizardIdea) {
      wizardIdea = null;
    } else {
      wizardPrompts = null;
    }
    call('prompts', { idea: i }).then((p) => (prompts = p));
  });
  async function copy(i, label) {
    try { await navigator.clipboard.writeText(shownPrompts[i]); }
    catch {
      const t = document.createElement('textarea'); t.value = shownPrompts[i]; document.body.append(t); t.select(); document.execCommand('copy'); t.remove();
    }
    toast(`${label} prompt copied. Paste it into your AI image generator`);
  }
  async function choose(key, label) {
    const p = await call('pick', { kind: 'picture', start: pics[key] || pics.day || null });
    if (p) { save([...base, key], p, false, true); toast(`${label} picture chosen`); }
  }
  const fileOf = (p) => p.split(/[\\/]/).pop();
  const dirOf = (p) => p.split(/[\\/]/).slice(0, -1).join('\\');

  // pond & trees mask: red = water, cyan = waterfalls, green = tree crowns, blue = bushes, black = still (no mask = nothing moves)
  // keep in step with AI_PROMPT in engine/src/motion.rs
  const MASK_PROMPT = `Trace the exact silhouettes of the attached artwork into a solid flat-colour animation mask at the exact same size, framing and composition, so the mask lines up pixel for pixel. Do not redraw or shift objects. Paint ONLY with 5 pure flat unshaded colours:
- Pure red #FF0000: open horizontal water surfaces only (ponds, lakes, rivers, canals, the sea, puddles). Leave boats, bridges, stepping stones, lily pads, reeds, dark doorways, windows, building interiors and shadows #000000.
- Pure cyan #00FFFF: waterfalls and cascading whitewater only, from the lip to the splash.
- Pure green #00FF00: leafy tree crowns (dense foliage clusters only, leaving trunks and branches #000000; keep separate trees separated).
- Pure blue #0000FF: low bushes, shrubs, hedges and flowering foliage only (keep adjacent stone walls, railings, fences, lanterns, banners, roofs and buildings #000000).
- Pure black #000000: everything else: sky, clouds, ground, paths, stairs, grass, lawns, crops, rocks, buildings, roofs, windows, doorways, stonework, tree trunks and people.
Flat solid shapes with hard crisp edges. No shading, no gradients, no outlines, no magenta lines, no texture, no glow, no text, no anti-aliasing halos.`;
  const mask = $derived(getAt(app.snap.doc, [...base, 'mask']));
  async function copyMask() {
    try { await navigator.clipboard.writeText(MASK_PROMPT); }
    catch {
      const t = document.createElement('textarea'); t.value = MASK_PROMPT; document.body.append(t); t.select(); document.execCommand('copy'); t.remove();
    }
    toast('Mask prompt copied. Paste it into your AI image generator with the Day picture attached');
  }
  async function chooseMask() {
    const p = await call('pick', { kind: 'picture', start: mask || pics.day || null });
    if (p) { save([...base, 'mask'], p, false, true); toast('Mask chosen: the water and trees move now'); }
  }

  // where the sky ends: found in the Day picture unless set
  let autoHz = $state(0);
  $effect(() => {
    const d = pics.day;
    autoHz = 0;
    if (d) call('horizon', { path: d }).then((h) => (autoHz = h));
  });
  const hzSet = $derived(getAt(app.snap.doc, [...base, 'horizon']));
  const hz = $derived(hzSet ?? Math.round(autoHz * 100));
  let dragHz = $state(null);
  const shownHz = $derived(dragHz ?? hz);
  let box = $state();
  function hzAt(e) {
    const r = box.getBoundingClientRect();
    return Math.round(Math.min(90, Math.max(0, ((e.clientY - r.top) / r.height) * 100)));
  }
</script>

<section class="group">
  <div class="group-head">
    <h2>Scenes</h2>
    <button class="btn small" style="margin-left:auto" title="Add a theme pack (.zip) from this PC" onclick={importTheme}>Import theme…</button>
    <button class="btn small" onclick={() => openGetMore('themes')}>Get more themes</button>
    <p>Each scene has its own day, dawn, dusk and night pictures. Click one to show it on the desktop. A video clip (mp4, mov, wmv…) works too: it loops, for your own swaying animation.</p>
  </div>
  <div class="scenes">
    {#if !app.snap.scenes.length}
      <button class="scene" aria-pressed="true"><Thumb path={pics.day || pics.night} width={320} empty="No pictures yet" /><span>Your pictures</span></button>
    {/if}
    {#each app.snap.scenes as s (s)}
      <button class="scene" aria-pressed={String(s === name)} title={s === name ? 'Showing on the desktop' : 'Show this scene'}
        onclick={() => { if (s !== name) { renaming = null; confirmDelete = false; run('scene', { action: 'show', name: s }, `Showing “${s}”`); } }}>
        <Thumb path={firstPic(s)} width={320} empty="No pictures yet" /><span>{s}</span>
      </button>
    {/each}
    <button class="scene add" onclick={newScene}>+ New scene</button>
  </div>
  {#if name}
    {#if renaming !== null}
      <form class="inline-name" onsubmit={(e) => { e.preventDefault(); saveName(); }}>
        <label for="scene-name">Name</label>
        <!-- svelte-ignore a11y_autofocus -->
        <input id="scene-name" class="text" bind:value={renaming} autofocus>
        <button class="btn small primary" type="submit">Save name</button>
        <button class="btn small" type="button" onclick={() => (renaming = null)}>Cancel</button>
      </form>
    {:else if exporting !== null}
      <form class="inline-name" onsubmit={(e) => { e.preventDefault(); doExport(); }}>
        <label for="theme-author">Your name, shown as the theme’s author</label>
        <!-- svelte-ignore a11y_autofocus -->
        <input id="theme-author" class="text" bind:value={exporting} maxlength="100" autofocus>
        <button class="btn small primary" type="submit" disabled={!exporting.trim()}>Save as .zip…</button>
        <button class="btn small" type="button" onclick={() => (exporting = null)}>Cancel</button>
      </form>
    {:else if confirmDelete}
      <div class="inline-name">
        <div class="confirm">
          <span>Delete “{name}”? The picture files stay on your disk.</span>
          <button class="btn small danger solid" onclick={() => { confirmDelete = false; run('scene', { action: 'delete', name }, `Deleted “${name}”`); }}>Yes, delete</button>
          <button class="btn small" onclick={() => (confirmDelete = false)}>Cancel</button>
        </div>
      </div>
    {:else}
      <div class="scene-tools">
        <span class="cur">“{name}”</span>
        <button class="btn small" onclick={() => (renaming = name)}>Rename</button>
        <button class="btn small" title="A copy with the same pictures, to make a variation" onclick={() => run('scene', { action: 'duplicate', name }, (s) => `Made “${s.done}”`)}>Duplicate</button>
        <button class="btn small" title="Save this scene's pictures and mask as a theme pack (.zip) to share" onclick={startExport}>Export theme…</button>
        <button class="btn small danger" onclick={() => (confirmDelete = true)}>Delete…</button>
      </div>
    {/if}
  {:else if pics.day}
    <div class="scene-tools">
      <button class="btn small" title="Save these pictures and the mask as a theme pack (.zip) to share" onclick={startExport}>Export theme…</button>
    </div>
    {#if exporting !== null}
      <form class="inline-name" onsubmit={(e) => { e.preventDefault(); doExport(); }}>
        <label for="theme-author2">Your name, shown as the theme’s author</label>
        <!-- svelte-ignore a11y_autofocus -->
        <input id="theme-author2" class="text" bind:value={exporting} maxlength="100" autofocus>
        <button class="btn small primary" type="submit" disabled={!exporting.trim()}>Save as .zip…</button>
        <button class="btn small" type="button" onclick={() => (exporting = null)}>Cancel</button>
      </form>
    {/if}
  {/if}
</section>

{#if imported}
  <div class="scrim" role="presentation" onclick={() => imported.state === 'done' && (imported = null)}>
    <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="imp-q" tabindex="-1"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => { if (e.key === 'Escape') { e.stopPropagation(); imported.state === 'clash' ? answerImport('cancel') : (imported = null); } }}>
      {#if imported.state === 'clash'}
        <h2 id="imp-q">You already have a scene called “{imported.name}”.</h2>
        <p>Replace it with the imported one, or keep both?</p>
        <div class="actions">
          <button class="btn primary" onclick={() => answerImport('replace')}>Replace</button>
          <button class="btn" onclick={() => answerImport('keep')}>Keep both</button>
          <button class="btn" onclick={() => answerImport('cancel')}>Cancel</button>
        </div>
      {:else}
        <h2 id="imp-q">{imported.name} {imported.replaced ? 'is updated' : 'is added'}.</h2>
        <p>It is a new scene above. Your own pictures were not changed.</p>
        {#each imported.warnings || [] as w}<p>Note: {w}</p>{/each}
        <div class="actions">
          <button class="btn primary" onclick={showImported}>Use it now</button>
          <button class="btn" onclick={() => (imported = null)}>Close</button>
        </div>
      {/if}
    </div>
  </div>
{/if}

<section class="group">
  <div class="group-head">
    <h2>Pictures for {name ?? 'your wallpaper'}</h2>
    <button class="btn small primary" style="margin-left:auto" onclick={() => (wizardOpen = true)}>Prompt Wizard…</button>
    <p>Make them with any AI image generator, such as ChatGPT, Gemini, Copilot or Midjourney.</p>
  </div>
  <ol class="steps">
    <li>Copy the Day prompt, make the picture and save it. Choose it in the Day card.</li>
    <li>For Dawn, Dusk and Night: upload the Day picture as the reference image, then paste their prompt, so all four show the same scene.</li>
  </ol>
  <details class="idea" open={!!idea || null}>
    <summary>Change the scene in the prompts</summary>
    <textarea id="idea" placeholder={app.snap.default_idea} value={idea}
      onchange={(e) => { const v = e.currentTarget.value.trim(); if (v) save([...base, 'idea'], v, false, true); else unsave([...base, 'idea'], 'The scene'); toast('Prompts updated'); }}></textarea>
    <p class="note" style="padding: 6px 0 0">Describe your own scene, or leave it empty to use the example. Add an art style here if you want one.</p>
  </details>
</section>

<div class="slots">
  {#each SLOTS as [key, label, about], i (key)}
    <article class="group slot">
      <Thumb path={pics[key]} width={640} alt={`${label} picture`} />
      <div class="slot-body">
        <div class="slot-title"><span class="step">STEP {i + 1}</span><b>{label}</b><span>{about}</span></div>
        {#if pics[key]}<div class="path" title={pics[key]}><b>{fileOf(pics[key])}</b><br>{dirOf(pics[key])}</div>{/if}
        <div class="prompt" role="note" aria-label={`${label} prompt`}>{shownPrompts[i]}</div>
        <div class="slot-actions">
          <button class="btn small primary" onclick={() => copy(i, label)}>Copy prompt</button>
          <button class="btn small" onclick={() => choose(key, label)}>{pics[key] ? 'Change…' : 'Choose picture…'}</button>
          {#if pics[key]}<button class="btn small" onclick={() => run('unset_value', { path: [...base, key] }, `${label} picture removed`)}>Remove</button>{/if}
        </div>
      </div>
    </article>
  {/each}
</div>

<section class="group">
  <div class="group-head">
    <h2>Pond water &amp; trees in the wind</h2>
    <p>A mask shows where the water ripples and the leaves sway: red = water, cyan = waterfalls, green = trees, blue = bushes, black = still. Small green patches (grass, crops) stay still on their own. Without a mask, nothing moves.</p>
  </div>
  <article class="group slot">
    <Thumb path={mask} width={640} alt="Mask" empty="No mask yet" />
    <div class="slot-body">
      <div class="slot-title"><b>Mask</b><span>Attach the Day picture to your AI image generator, then paste this prompt.</span></div>
      {#if mask}<div class="path" title={mask}><b>{fileOf(mask)}</b><br>{dirOf(mask)}</div>{/if}
      <div class="prompt" role="note" aria-label="Mask prompt">{MASK_PROMPT}</div>
      <div class="slot-actions">
        <button class="btn small primary" onclick={copyMask}>Copy prompt</button>
        <button class="btn small" onclick={chooseMask}>{mask ? 'Change…' : 'Choose mask…'}</button>
        {#if mask}<button class="btn small" onclick={() => run('unset_value', { path: [...base, 'mask'] }, 'Mask removed: water and trees stay still')}>Remove</button>{/if}
      </div>
    </div>
  </article>
</section>

{#if app.adv}
  <section class="group">
    <div class="group-head">
      <h2>Where the sky ends</h2>
      <p>Cloud shadows fall on the land below this line, never on the sky. Drag the line on the picture. 0 % means no sky (a view from above), so shadows fall anywhere.</p>
    </div>
    {#if pics.day}
      <div class="skyline" bind:this={box} title="Drag to move the sky line" role="slider" tabindex="0" aria-label="Sky line" aria-valuemin="0" aria-valuemax="90" aria-valuenow={shownHz}
        onpointerdown={(e) => { box.setPointerCapture(e.pointerId); dragHz = hzAt(e); }}
        onpointermove={(e) => { if (box.hasPointerCapture(e.pointerId)) dragHz = hzAt(e); }}
        onpointerup={() => { if (dragHz !== null) { save([...base, 'horizon'], dragHz, false, true); toast(`Sky line saved at ${dragHz} %`); dragHz = null; } }}
        onkeydown={(e) => { const d = e.key === 'ArrowUp' ? -1 : e.key === 'ArrowDown' ? 1 : 0; if (d) { e.preventDefault(); save([...base, 'horizon'], Math.min(90, Math.max(0, hz + d)), false, true); } }}>
        <Thumb path={pics.day} width={640} />
        <div class="sky" style="height:{shownHz}%">{#if shownHz > 8}<span>Sky · no cloud shadows</span>{/if}</div>
        <span class="land" style={shownHz > 80 ? 'display:none' : ''}>Land · cloud shadows fall here</span>
      </div>
    {/if}
    <div class="rows">
      <div class="row">
        <div>
          <div class="lab">Sky line</div>
          <div class="help">{hzSet === undefined ? (autoHz > 0 ? `Found at ${Math.round(autoHz * 100)} % in the Day picture.` : 'No sky found in the Day picture.') : `Set by you. ↺ goes back to what rwall finds (${Math.round(autoHz * 100)} %).`}</div>
        </div>
        <div class="ctl">
          <div class="range">
            <input type="range" min="0" max="90" step="1" value={shownHz} aria-label="Sky line" oninput={(e) => save([...base, 'horizon'], +e.currentTarget.value, false, true)}>
            <span class="num" style="display:inline-grid;place-items:center end">{shownHz}</span><span class="unit">%</span>
          </div>
          <button class="undo" hidden={hzSet === undefined} aria-label="Reset sky line" title="Back to what rwall finds" onclick={() => unsave([...base, 'horizon'], 'The sky line')}>
            <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/></svg>
          </button>
        </div>
      </div>
    </div>
  </section>
{/if}

<PromptWizard
  open={wizardOpen}
  initialScene={idea || app.snap.default_idea}
  maskPrompt={MASK_PROMPT}
  onClose={() => (wizardOpen = false)}
  onApply={({ cfg, prompts: p, horizonPct }) => {
    const v = (cfg.scene || '').trim();
    wizardPrompts = p;
    if (v && v !== idea) {
      wizardIdea = v;
      save([...base, 'idea'], v, false, true);
    }
    if (horizonPct > 0) save([...base, 'horizon'], horizonPct, false, true);
    toast(horizonPct > 0 ? `Wizard prompts & ${horizonPct}% sky line applied` : 'Wizard prompts applied');
  }}
/>
