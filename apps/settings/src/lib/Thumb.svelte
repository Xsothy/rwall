<script>
  import { call } from './api.js';

  // A picture file shown small. The Rust side makes the JPEG; it's cached on both sides.
  let { path, width = 480, alt = '', empty = 'No picture yet', cls = 'thumb-img' } = $props();
  const cache = (globalThis.__rwallThumbs ??= new Map());
  let src = $state(null);
  let failed = $state(false);

  $effect(() => {
    const p = path, w = width;
    src = null; failed = false;
    if (!p) return;
    const key = p + '|' + w;
    // read the cache, not `src`: reading `src` here would make this effect re-run itself forever
    if (cache.has(key)) { const d = cache.get(key); src = d; failed = !d; return; }
    let live = true;
    call('thumb', { path: p, width: w }).then((d) => {
      cache.set(key, d);
      if (live) { src = d; failed = !d; }
    });
    return () => (live = false);
  });
</script>

{#if src}
  <img class={cls} {src} {alt} draggable="false">
{:else}
  <div class="thumb-none">{path ? (failed ? 'Can’t open this file' : '') : empty}</div>
{/if}
