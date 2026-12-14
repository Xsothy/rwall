<script>
  import { onMount } from 'svelte';
  import { call } from './api.js';
  import { toast } from './state.svelte.js';

  const SWATCH = {
    amber: '#f6c453',
    slate: '#94a3b8',
    sage: '#6ee7a0',
    sky: '#60b8ff',
    rose: '#fb8da0',
    lavender: '#b794f4',
  };

  let items = $state([]);
  let loading = $state(true);

  async function load() {
    try {
      items = (await call('notes_list')) || [];
    } catch {
      items = [];
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    load();
    const t = setInterval(load, 2000);
    return () => clearInterval(t);
  });

  async function createNote() {
    try {
      items = (await call('notes_create')) || items;
    } catch (e) {
      toast(String(e), true);
    }
  }

  async function editNote(id) {
    try {
      await call('notes_edit', { id });
    } catch (e) {
      toast(String(e), true);
    }
  }

  async function deleteNote(id) {
    try {
      items = (await call('notes_delete', { id })) || [];
      toast('Note deleted');
    } catch (e) {
      toast(String(e), true);
    }
  }

  function summary(n) {
    const parts = [];
    const firstLine = (n.text || '').split('\n').map((s) => s.trim()).find(Boolean);
    if (firstLine) parts.push(firstLine.length > 60 ? `${firstLine.slice(0, 60)}…` : firstLine);
    if (n.todos?.length) {
      const done = n.todos.filter((t) => t.done).length;
      parts.push(`${done}/${n.todos.length} todos done`);
    }
    return parts.join(' · ') || 'Empty note';
  }
</script>

<section class="group">
  <div class="group-head">
    <h2>Your notes</h2>
    <p>Drag a note’s title bar on the desktop to move it, drag the bottom-right corner to resize, click checkboxes directly, or press Ctrl+Alt+N to create a new note.</p>
  </div>
  <div class="preview-bar">
    <button class="btn small" onclick={createNote}>+ New note</button>
  </div>
  <div class="rows">
    {#if loading}
      <div class="row"><div class="row-info"><small>Loading notes…</small></div></div>
    {:else if items.length === 0}
      <div class="row"><div class="row-info"><small>No notes yet. Click “+ New note” to create one.</small></div></div>
    {:else}
      {#each items as n (n.id)}
        <div class="row">
          <div class="row-info" style="display:flex;align-items:center;gap:10px;min-width:0">
            <span style="width:10px;height:10px;border-radius:50%;flex:none;background:{SWATCH[n.color] || SWATCH.amber}"></span>
            <div style="min-width:0">
              <div class="row-label" style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis">{n.title || 'Note'}</div>
              <small style="display:block;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">{summary(n)}</small>
            </div>
          </div>
          <div style="display:flex;gap:6px;flex:none">
            <button class="btn small" onclick={() => editNote(n.id)}>Edit</button>
            <button class="btn small" onclick={() => deleteNote(n.id)}>Delete</button>
          </div>
        </div>
      {/each}
    {/if}
  </div>
</section>
