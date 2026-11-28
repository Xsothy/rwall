<script>
  // Home: the version you have and shortcuts to the pages people look for most.
  import { app } from './state.svelte.js';
  import { upd, install } from './update.svelte.js';
  import { openGetMore } from './getmore.svelte.js';
  import { svg } from './icons.js';

  const st = $derived(upd.st);
  const newer = $derived(st?.newer && st?.latest ? st.latest.version : '');
</script>

<section class="group home-links">
  <div class="home-ver">
    <b>RWall {st?.current || ''}</b>
    {#if newer}
      <span>RWall {newer} is out.</span>
      <button class="btn small primary" onclick={install} disabled={upd.phase !== 'idle'}>Update now</button>
    {:else if st}
      <span>You have the newest version.</span>
    {/if}
  </div>
  <div class="home-go">
    <button class="btn" onclick={() => (app.page = 'whatsnew')}>{@html svg('whatsnew')}What’s new</button>
    <button class="btn" onclick={() => openGetMore('themes')}>{@html svg('getmore')}Get more themes</button>
    <button class="btn" onclick={() => (app.page = 'pictures')}>{@html svg('pictures')}Edit pictures</button>
  </div>
</section>
