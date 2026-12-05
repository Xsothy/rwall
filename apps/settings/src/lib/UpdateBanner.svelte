<script>
  // A popup over every page: "RWall Y is out", or the update being downloaded and installed.
  // (It used to be a bar at the top of the page.)
  import { upd, install, cancel, later, skip, skipPatches, notNow, closeInstall, openLink, mb } from './update.svelte.js';

  const st = $derived(upd.st);
  const m = $derived(st?.latest);
  const pct = $derived(upd.total ? Math.min(100, (upd.done / upd.total) * 100) : 0);
  const offer = $derived(upd.phase === 'idle' && st?.offer && m && upd.notNow !== m.version);
  const open = $derived(upd.phase !== 'idle' || offer);

  /** Escape and a click outside: only where closing loses nothing. */
  function close() {
    if (upd.phase === 'error') closeInstall();
    else if (offer) notNow();
  }
  function onkey(e) {
    if (e.key === 'Escape' && open) close();
  }
</script>

<svelte:window onkeydown={onkey} />

{#if open}
  <div class="scrim" role="presentation" onclick={close}>
    <div class="dialog" class:bad={upd.phase === 'error' || (offer && st.urgent)} role="dialog" aria-modal="true" aria-labelledby="upd-q" aria-live="polite" tabindex="-1"
      onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key !== 'Escape' && e.stopPropagation()}>
      {#if upd.phase === 'working'}
        <h2 id="upd-q">{upd.version ? `Updating to RWall ${upd.version}` : 'Updating RWall'}</h2>
        <p>{upd.total ? `Downloading… ${mb(upd.done)} of ${mb(upd.total)}` : 'Getting the update…'}
          When it’s done, RWall closes, installs the update and starts again. Your settings stay.</p>
        <div class="upd-progress" role="progressbar" aria-label="Download" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(pct)}>
          <i style="width:{pct.toFixed(1)}%"></i>
        </div>
        <div class="actions"><button class="btn" onclick={cancel}>Cancel</button></div>
      {:else if upd.phase === 'launched'}
        <h2 id="upd-q">Installing… RWall will restart by itself.</h2>
        <p>This window closes now. It takes about a minute.</p>
      {:else if upd.phase === 'error'}
        <h2 id="upd-q">The update didn’t work</h2>
        <p class="err">{upd.error}</p>
        <p>Nothing was installed. You can download RWall from the website instead.</p>
        <div class="actions">
          <button class="btn primary" onclick={() => openLink(st?.download_page || 'https://rwall.lorsothy.app/releases')}>Open the download page</button>
          <button class="btn" onclick={install}>Try again</button>
          <button class="btn" onclick={closeInstall}>Close</button>
        </div>
      {:else}
        <h2 id="upd-q">{st.urgent ? `Your version is no longer supported. Please update to RWall ${m.version}.` : `RWall ${m.version} is out`}</h2>
        {#if m.title}<p><b>{m.title}</b></p>{/if}
        {#if m.message}<p>{m.message}</p>{/if}
        {#if m.notes?.length}
          <ul class="upd-notes">{#each m.notes.slice(0, 3) as n}<li>{n}</li>{/each}</ul>
        {/if}
        <div class="actions">
          <button class="btn primary" onclick={install}>Update now</button>
          <button class="btn" onclick={() => openLink(m.release_url)}>Release notes</button>
          {#if !st.urgent}<button class="btn" onclick={later}>Later</button>{/if}
          <button class="btn" onclick={skip}>Skip this version</button>
          {#if st.patch_only && !st.urgent}<button class="btn" onclick={() => skipPatches(true)}>Skip small updates</button>{/if}
        </div>
      {/if}
    </div>
  </div>
{/if}
