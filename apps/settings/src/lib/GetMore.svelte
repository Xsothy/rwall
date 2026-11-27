<script>
  // The Get more page: themes and widgets from the website. Add always asks first.
  import { onMount } from 'svelte';
  import { gm, ensureLoaded, loadList, ask, dismissConfirm, add, choose, cancelDownload, closeResult, useNow, size, openGetMore } from './getmore.svelte.js';
  import { openLink } from './update.svelte.js';

  onMount(ensureLoaded);

  const list = $derived(gm.tab === 'themes' ? gm.themes : gm.widgets);
  const word = $derived(gm.tab === 'themes' ? 'theme' : 'widget');
  const sitePage = $derived(`https://rwall.lorsothy.app/${gm.tab}`);
  const pct = $derived(gm.total ? Math.min(100, (gm.done / gm.total) * 100) : 0);
  const LABEL = { add: 'Add', added: 'Added', update: 'Update', newer: 'Needs a newer RWall' };

  function retry() {
    gm.error = '';
    loadList();
  }
  function onkey(e) {
    if (e.key === 'Escape' && gm.confirm) dismissConfirm();
  }
</script>

<svelte:window onkeydown={onkey} />

<div class="gm-tabs" role="tablist" aria-label="What to add">
  <button role="tab" aria-selected={gm.tab === 'themes'} class="gm-tab" class:on={gm.tab === 'themes'} onclick={() => openGetMore('themes')}>Themes</button>
  <button role="tab" aria-selected={gm.tab === 'widgets'} class="gm-tab" class:on={gm.tab === 'widgets'} onclick={() => openGetMore('widgets')}>Widgets</button>
  <button class="btn small" style="margin-left:auto" onclick={() => openLink(sitePage)}>See them on the website</button>
</div>

{#if gm.notice}
  <section class="group upd-banner" aria-live="polite">
    <div class="upd-text"><b>{gm.notice}</b></div>
    <div class="actions"><button class="btn" onclick={() => (gm.notice = '')}>OK</button></div>
  </section>
{/if}

{#if gm.phase === 'working'}
  <section class="group upd-banner" aria-live="polite">
    <div class="upd-text">
      <b>Adding {gm.item?.name}…</b>
      <span>{gm.total && gm.done < gm.total ? `Downloading… ${size(gm.done)} of ${size(gm.total)}` : 'Checking it and putting it in place…'}</span>
    </div>
    <div class="upd-progress" role="progressbar" aria-label="Download" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(pct)}>
      <i style="width:{pct.toFixed(1)}%"></i>
    </div>
    {#if gm.done < gm.total}<div class="actions"><button class="btn" onclick={cancelDownload}>Cancel</button></div>{/if}
  </section>
{:else if gm.phase === 'clash'}
  <section class="group upd-banner" aria-live="polite">
    <div class="upd-text">
      <b>You already have a scene called “{gm.result?.name}”.</b>
      <span>Replace it with the new one, or keep both?</span>
    </div>
    <div class="actions">
      <button class="btn primary" onclick={() => choose('replace')}>Replace</button>
      <button class="btn" onclick={() => choose('keep')}>Keep both</button>
      <button class="btn" onclick={() => choose('cancel')}>Cancel</button>
    </div>
  </section>
{:else if gm.phase === 'done' && gm.result}
  <section class="group upd-banner" aria-live="polite">
    <div class="upd-text">
      {#if gm.result.kind === 'theme'}
        <b>{gm.result.name} {gm.result.replaced ? 'is updated' : 'is added'}.</b>
        <span>It is a new scene on the Pictures page. Your own pictures were not changed.</span>
      {:else}
        <b>{gm.result.name} {gm.result.replaced ? 'is updated' : 'is added'}.</b>
        <span>Open the Widgets page and switch on “Show it” to put it on the desktop.</span>
      {/if}
      {#each gm.result.warnings || [] as w}<span>Note: {w}</span>{/each}
    </div>
    <div class="actions">
      {#if gm.result.kind === 'theme'}<button class="btn primary" onclick={useNow}>Use it now</button>{/if}
      <button class="btn" onclick={closeResult}>Close</button>
    </div>
  </section>
{/if}

{#if gm.error2}
  <section class="group upd-banner bad" aria-live="polite">
    <div class="upd-text">
      <b>That didn’t work.</b>
      <span class="err">{gm.error2}</span>
      <span>Nothing was added. You can get it from the website instead.</span>
    </div>
    <div class="actions">
      <button class="btn primary" onclick={() => openLink(sitePage)}>Open the website page</button>
      <button class="btn" onclick={() => (gm.error2 = '')}>Close</button>
    </div>
  </section>
{/if}

{#if gm.loading && !gm.loaded}
  <section class="group upd-card"><div class="upd-text"><b><span class="spinner" aria-hidden="true"></span> Loading the list…</b></div></section>
{:else if gm.error}
  <section class="group upd-banner bad">
    <div class="upd-text">
      <b>The list didn’t load.</b>
      <span class="err">{gm.error}</span>
    </div>
    <div class="actions">
      <button class="btn primary" onclick={retry}>Try again</button>
      <button class="btn" onclick={() => openLink(sitePage)}>Open the website page</button>
    </div>
  </section>
{:else if gm.loaded}
  {#if list.length === 0}
    <p class="noresult">There are no {word}s in the list yet.</p>
  {:else}
    <div class="gm-grid">
      {#each list as it (it.id)}
        <article class="group gm-card">
          <div class="gm-thumb">
            {#if it.thumb}<img src={it.thumb} alt="" loading="lazy">{:else}<span aria-hidden="true">{it.name.slice(0, 1)}</span>{/if}
          </div>
          <div class="gm-body">
            <b>{it.name}</b>
            <span class="gm-by">by {it.author} · {size(it.size)}</span>
            {#if it.blurb}<p>{it.blurb}</p>{/if}
          </div>
          <div class="gm-act">
            <button class="btn" class:primary={it.state === 'add' || it.state === 'update'} disabled={it.state === 'added' || it.state === 'newer' || gm.phase === 'working' || gm.phase === 'clash'}
              onclick={() => ask(it)}>{LABEL[it.state]}</button>
            {#if it.state === 'update'}<span class="gm-by">You have {it.installed}, newest is {it.version}</span>{/if}
          </div>
        </article>
      {/each}
    </div>
  {/if}
{/if}

{#if gm.confirm}
  <div class="scrim" role="presentation" onclick={dismissConfirm}>
    <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="gm-q" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.stopPropagation()}>
      <h2 id="gm-q">Add {gm.confirm.name} by {gm.confirm.author}, {size(gm.confirm.size)}?</h2>
      {#if gm.confirm.kind === 'theme'}
        <p>RWall downloads it, checks it, and adds it as a new scene on the Pictures page. Your own pictures are not changed.</p>
      {:else}
        <p>A widget is a small program that runs on your desktop. RWall downloads it and checks it first. Add only widgets you trust.</p>
      {/if}
      <div class="actions">
        <button class="btn primary" onclick={add}>Add</button>
        <button class="btn" onclick={dismissConfirm}>Cancel</button>
      </div>
    </div>
  </div>
{/if}
