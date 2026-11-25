<script>
  // What's new in the version you have: from the last update check when it describes this
  // version, else a link to its release page.
  import { upd, openLink, boldParts } from './update.svelte.js';

  const st = $derived(upd.st);
  const m = $derived(st?.latest && st.latest.version === st.current ? st.latest : null);
  const page = $derived(st ? `https://rwall.lorsothy.app/releases/${st.current}` : '');
</script>

{#if !st}
  <section class="group upd-card"><div class="upd-text"><b>Looking…</b></div></section>
{:else if m}
  <section class="group">
    <div class="group-head">
      <h2>RWall {m.version}{m.title ? `: ${m.title}` : ''}</h2>
      {#if m.date}<p>Released {m.date}</p>{/if}
    </div>
    {#if m.notes?.length}
      <ul class="upd-list">{#each m.notes as n}<li>{#each boldParts(n) as p}{#if p.b}<b>{p.t}</b>{:else}{p.t}{/if}{/each}</li>{/each}</ul>
    {/if}
  </section>
  {#if m.tips?.length}
    <section class="group">
      <div class="group-head"><h2>Try it</h2></div>
      <ol class="upd-list">{#each m.tips as t}<li>{#each boldParts(t) as p}{#if p.b}<b>{p.t}</b>{:else}{p.t}{/if}{/each}</li>{/each}</ol>
    </section>
  {/if}
  <div class="actions"><button class="btn" onclick={() => openLink(m.release_url)}>All release notes</button></div>
{:else}
  <section class="group upd-card">
    <div class="upd-text">
      <b>You have RWall {st.current}.</b>
      <span>See what’s new in this version on the website.</span>
    </div>
    <div class="actions"><button class="btn primary" onclick={() => openLink(page)}>Open the release notes</button></div>
  </section>
{/if}
