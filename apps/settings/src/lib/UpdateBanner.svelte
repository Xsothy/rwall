<script>
  // At the top of every page: "RWall Y is out", or the update being downloaded and installed.
  import { upd, install, cancel, later, skip, closeInstall, openLink, mb } from './update.svelte.js';

  const st = $derived(upd.st);
  const m = $derived(st?.latest);
  const pct = $derived(upd.total ? Math.min(100, (upd.done / upd.total) * 100) : 0);
</script>

{#if upd.phase !== 'idle'}
  <section class="group upd-banner" class:bad={upd.phase === 'error'} aria-live="polite">
    {#if upd.phase === 'working'}
      <div class="upd-text">
        <b>{upd.version ? `Updating to RWall ${upd.version}` : 'Updating RWall'}</b>
        <span>{upd.total ? `Downloading… ${mb(upd.done)} of ${mb(upd.total)}` : 'Getting the update…'}
          When it’s done, RWall closes, installs the update and starts again. Your settings stay.</span>
      </div>
      <div class="upd-progress" role="progressbar" aria-label="Download" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(pct)}>
        <i style="width:{pct.toFixed(1)}%"></i>
      </div>
      <div class="actions"><button class="btn" onclick={cancel}>Cancel</button></div>
    {:else if upd.phase === 'launched'}
      <div class="upd-text">
        <b>Installing… RWall will restart by itself.</b>
        <span>This window closes now. It takes about a minute.</span>
      </div>
    {:else}
      <div class="upd-text">
        <b>The update didn’t work</b>
        <span class="err">{upd.error}</span>
        <span>Nothing was installed. You can download RWall from the website instead.</span>
      </div>
      <div class="actions">
        <button class="btn primary" onclick={() => openLink(st?.download_page || 'https://rwall.lorsothy.app/releases')}>Open the download page</button>
        <button class="btn" onclick={install}>Try again</button>
        <button class="btn" onclick={closeInstall}>Close</button>
      </div>
    {/if}
  </section>
{:else if st?.offer && m}
  <section class="group upd-banner" class:urgent={st.urgent} aria-label="Update">
    <div class="upd-text">
      <b>{st.urgent ? `Your version is no longer supported. Please update to RWall ${m.version}.` : `RWall ${m.version} is out`}</b>
      {#if m.title}<span>{m.title}</span>{/if}
      {#if m.message}<span>{m.message}</span>{/if}
      {#if m.notes?.length}
        <ul>{#each m.notes.slice(0, 3) as n}<li>{n}</li>{/each}</ul>
      {/if}
    </div>
    <div class="actions">
      <button class="btn primary" onclick={install}>Update now</button>
      <button class="btn" onclick={() => openLink(m.release_url)}>Release notes</button>
      <button class="btn" onclick={skip}>Skip this version</button>
      {#if !st.urgent}<button class="btn" onclick={later}>Later</button>{/if}
    </div>
  </section>
{/if}
