<script>
  // The Updates page card: which version you have, the newest one, and Check now.
  import { app, getAt } from './state.svelte.js';
  import { upd, checkNow, install, openLink, ago, skipPatches } from './update.svelte.js';

  const st = $derived(upd.st);
  const on = $derived(getAt(app.snap.doc, ['updates', 'check']) !== false);
  const m = $derived(st?.latest);
  const line = $derived(!st ? 'Looking…'
    : st.newer && m ? `You have ${st.current}. The newest is ${m.version}.`
    : `You have the newest version (${st.current}).`);
</script>

<section class="group upd-card">
  {#if !st}
    <div class="upd-text"><b>Looking…</b></div>
  {:else if st.placeholder}
    <div class="upd-text">
      <b>Update checks are off in this test build.</b>
      <span>You have {st.current}. Real releases check for updates by themselves.</span>
    </div>
  {:else}
    <div class="upd-text">
      <b>{line}</b>
      {#if st.newer && m && st.skipped === m.version}<span>You chose to skip {m.version}. You can still update below.</span>{/if}
      <span>
        {#if !on}Update checks are off. “Check now” still works.
        {:else if st.last_check}Last checked {ago(st.last_check, st.now)}.
        {:else}Not checked yet.{/if}
      </span>
      {#if st.last_error}<span class="err">Last try failed: {st.last_error}</span>{/if}
    </div>
    <div class="actions">
      <button class="btn" onclick={checkNow} disabled={upd.checking} aria-busy={upd.checking}>
        {#if upd.checking}<span class="spinner" aria-hidden="true"></span>Checking…{:else}Check now{/if}
      </button>
      {#if st.newer && m && !st.offer && upd.phase === 'idle'}
        <button class="btn primary" onclick={install}>Update to {m.version}</button>
      {/if}
      {#if m}<button class="btn" onclick={() => openLink(m.release_url)}>Release notes</button>{/if}
    </div>
  {/if}
  {#if st && !st.placeholder}
    <div class="upd-small">
      <div class="upd-text">
        <b id="upd-small-label">Tell me about small updates</b>
        <span>Small updates (like 0.10.0 → 0.10.1) only fix things. Bigger ones and urgent fixes are always shown.</span>
      </div>
      <button class="switch" role="switch" aria-labelledby="upd-small-label" aria-checked={String(!st.skip_patches)} onclick={() => skipPatches(!st.skip_patches)}></button>
    </div>
  {/if}
  {#if upd.fromToast && upd.phase !== 'idle'}
    <p class="note" style="padding:0">You chose Update in the notification. The update is shown at the top of this page.</p>
  {/if}
</section>
