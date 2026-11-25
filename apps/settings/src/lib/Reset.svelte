<script>
  import { app, run } from './state.svelte.js';
</script>

<section class="group">
  <div class="group-head">
    <h2>Reset</h2>
    <p>Puts every setting back to how it was on a fresh install. Start with Windows isn’t changed. Each setting also has its own ↺ button.</p>
  </div>
  <div style="padding: 10px 18px 16px; display: flex; flex-direction: column; gap: 8px">
    {#if app.confirmReset}
      <div class="confirm">
        <span>Reset everything? Your current settings are kept as a backup, and you can undo it while this window is open.</span>
        <button class="btn danger solid" onclick={() => { app.confirmReset = false; run('reset_all', {}, 'All settings reset. Undo brings them back'); }}>Yes, reset everything</button>
        <button class="btn" onclick={() => (app.confirmReset = false)}>Cancel</button>
      </div>
    {:else}
      <div class="actions">
        <button class="btn danger" onclick={() => (app.confirmReset = true)}>Reset all settings…</button>
        {#if app.snap.can_undo}
          <button class="btn" onclick={() => run('undo_reset', {}, 'Your settings are back')}>Undo reset</button>
        {/if}
      </div>
    {/if}
    <div class="file-foot">Settings file: {app.snap.path}</div>
  </div>
</section>
