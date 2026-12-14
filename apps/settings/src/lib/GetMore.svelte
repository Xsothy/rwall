<script>
  // The Get more page: themes and widgets from the website. Add always asks first.
  import { onMount } from 'svelte';
  import { gm, ensureLoaded, loadList, ask, dismissConfirm, add, choose, cancelDownload, closeResult, useNow, size, openGetMore } from './getmore.svelte.js';
  import { openLink } from './update.svelte.js';

  onMount(ensureLoaded);

  // the piano (an add-on) sits first on the Widgets tab
  const list = $derived(gm.tab === 'themes' ? gm.themes : [...gm.addons, ...gm.widgets]);
  const word = $derived(gm.tab === 'themes' ? 'theme' : 'widget');
  const sitePage = $derived(`https://rwall.lorsothy.app/${gm.tab}`);
  const pct = $derived(gm.total ? Math.min(100, (gm.done / gm.total) * 100) : 0);
  const LABEL = { add: 'Add', added: 'Added', update: 'Update', newer: 'Needs a newer RWall' };

  function retry() {
    gm.error = '';
    loadList();
  }
  // The one popup on this page, most important first. While it downloads it can't be closed
  // (only Cancel), and a name clash closes only by choosing.
  const pop = $derived(
    gm.phase === 'working' ? { kind: 'working', closable: false }
    : gm.phase === 'clash' ? { kind: 'clash', closable: false }
    : gm.phase === 'done' && gm.result ? { kind: 'done', closable: true }
    : gm.error2 ? { kind: 'error', closable: true }
    : gm.confirm ? { kind: 'confirm', closable: true }
    : gm.notice ? { kind: 'notice', closable: true }
    : null,
  );
  function close() {
    if (pop?.kind === 'done') closeResult();
    else if (pop?.kind === 'error') gm.error2 = '';
    else if (pop?.kind === 'confirm') dismissConfirm();
    else if (pop?.kind === 'notice') gm.notice = '';
  }
  function onkey(e) {
    if (e.key !== 'Escape' || !pop) return;
    if (pop.kind === 'clash') choose('cancel');
    else if (pop.closable) close();
  }
</script>

<svelte:window onkeydown={onkey} />

<div class="gm-tabs" role="tablist" aria-label="What to add">
  <button role="tab" aria-selected={gm.tab === 'themes'} class="gm-tab" class:on={gm.tab === 'themes'} onclick={() => openGetMore('themes')}>Themes</button>
  <button role="tab" aria-selected={gm.tab === 'widgets'} class="gm-tab" class:on={gm.tab === 'widgets'} onclick={() => openGetMore('widgets')}>Widgets</button>
  <button class="btn small" style="margin-left:auto" onclick={() => openLink(sitePage)}>See them on the website</button>
</div>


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
            <span class="gm-by">by {it.author} · {it.size > 0 ? size(it.size) : 'built-in'}</span>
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

<!-- Everything about adding (the question, progress, a name clash, the result, an error, a
     notice) shows in one popup, not as a bar at the top of the page. -->
{#if pop}
  <div class="scrim" role="presentation" onclick={() => pop.closable && close()}>
    <div class="dialog" class:bad={pop.kind === 'error'} role={pop.kind === 'error' ? 'alertdialog' : 'dialog'} aria-modal="true" aria-labelledby="gm-q" aria-live="polite" tabindex="-1"
      onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key !== 'Escape' && e.stopPropagation()}>
      {#if pop.kind === 'working'}
        <h2 id="gm-q">Adding {gm.item?.name}…</h2>
        <p>{gm.total && gm.done < gm.total ? `Downloading… ${size(gm.done)} of ${size(gm.total)}` : 'Checking it and putting it in place…'}</p>
        <div class="upd-progress" role="progressbar" aria-label="Download" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(pct)}>
          <i style="width:{pct.toFixed(1)}%"></i>
        </div>
        {#if gm.done < gm.total}<div class="actions"><button class="btn" onclick={cancelDownload}>Cancel</button></div>{/if}
      {:else if pop.kind === 'clash'}
        <h2 id="gm-q">You already have a scene called “{gm.result?.name}”.</h2>
        <p>Replace it with the new one, or keep both?</p>
        <div class="actions">
          <button class="btn primary" onclick={() => choose('replace')}>Replace</button>
          <button class="btn" onclick={() => choose('keep')}>Keep both</button>
          <button class="btn" onclick={() => choose('cancel')}>Cancel</button>
        </div>
      {:else if pop.kind === 'done'}
        <h2 id="gm-q">{gm.result.name} {gm.result.replaced ? 'is updated' : 'is added'}.</h2>
        {#if gm.result.kind === 'theme'}
          <p>It is a new scene on the Pictures page. Your own pictures were not changed.</p>
        {:else if gm.result.kind === 'addon' && gm.result.id === 'notes'}
          <p>Drag a note’s title bar to move it, drag the bottom-right corner to resize, click checkboxes directly, or press Ctrl+Alt+N to create a new note. Its settings are under Widgets → Notes.</p>
        {:else if gm.result.kind === 'addon'}
          <p>Click the “♪ Piano” tab at the bottom of the desktop (or press Ctrl+Alt+P) to play. Its settings are under Widgets → Piano.</p>
        {:else}
          <p>Open Widgets → Your widgets and switch on “Show it” to put it on the desktop.</p>
        {/if}
        {#each gm.result.warnings || [] as w}<p>Note: {w}</p>{/each}
        <div class="actions">
          {#if gm.result.kind === 'theme'}<button class="btn primary" onclick={useNow}>Use it now</button>{/if}
          <button class="btn" onclick={closeResult}>Close</button>
        </div>
      {:else if pop.kind === 'error'}
        <h2 id="gm-q">That didn’t work.</h2>
        <p class="err">{gm.error2}</p>
        <p>Nothing was added. You can get it from the website instead.</p>
        <div class="actions">
          <button class="btn primary" onclick={() => { gm.error2 = ''; openLink(sitePage); }}>Open the website page</button>
          <button class="btn" onclick={close}>Close</button>
        </div>
      {:else if pop.kind === 'confirm'}
        <h2 id="gm-q">Add {gm.confirm.name} by {gm.confirm.author}{gm.confirm.size > 0 ? `, ${size(gm.confirm.size)}` : ''}?</h2>
        {#if gm.confirm.kind === 'theme'}
          <p>RWall downloads it, checks it, and adds it as a new scene on the Pictures page. Your own pictures are not changed.</p>
        {:else if gm.confirm.kind === 'addon' && gm.confirm.id === 'notes'}
          <p>RWall enables movable, resizable sticky notes with text and todo lists on your desktop. No download needed.</p>
        {:else if gm.confirm.kind === 'addon'}
          <p>RWall downloads the piano’s recorded notes, checks them, and puts the piano at the bottom of your desktop.</p>
        {:else}
          <p>A widget is a small program that runs on your desktop. RWall downloads it and checks it first. Add only widgets you trust.</p>
        {/if}
        <div class="actions">
          <button class="btn primary" onclick={add}>Add</button>
          <button class="btn" onclick={dismissConfirm}>Cancel</button>
        </div>
      {:else}
        <h2 id="gm-q">{gm.notice}</h2>
        <div class="actions"><button class="btn primary" onclick={close}>OK</button></div>
      {/if}
    </div>
  </div>
{/if}
