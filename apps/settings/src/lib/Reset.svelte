<script>
  import { app, run, toast } from './state.svelte.js';
  import { call } from './api.js';

  async function exportSettings() {
    try {
      const r = await call('settings_export', {});
      if (r?.saved) toast(`Saved ${r.saved}. Import it here or on another PC to get these settings back`);
    } catch (e) { toast(String(e), true); }
  }
  async function importSettings() {
    const s = await run('settings_import', {});
    if (!s?.imported) return;
    const n = s.imported.missing;
    toast(n ? `Settings imported. ${n} picture${n === 1 ? ' isn’t' : 's aren’t'} on this PC: choose them again on the Pictures page. Undo brings your old settings back`
            : 'Settings imported. Undo brings your old settings back');
  }
</script>

<section class="group">
  <div class="group-head">
    <h2>Backup</h2>
    <p>Save all your settings to one file, and load them back later or on another PC. Your pictures aren’t in the file, only where they are.</p>
  </div>
  <div style="padding: 10px 18px 16px">
    <div class="actions">
      <button class="btn" onclick={exportSettings}>Export settings…</button>
      <button class="btn" onclick={importSettings}>Import settings…</button>
    </div>
  </div>
</section>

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
          <button class="btn" onclick={() => run('undo_reset', {}, 'Your settings are back')}>Undo</button>
        {/if}
      </div>
    {/if}
    <div class="file-foot">Settings file: {app.snap.path}</div>
  </div>
</section>
