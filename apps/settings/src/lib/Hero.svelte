<script>
  import { app, getAt, toast } from './state.svelte.js';
  import { call } from './api.js';
  import { partNow, scenePictures } from './sun.js';
  import Thumb from './Thumb.svelte';

  let now = $state(new Date());
  $effect(() => {
    const t = setInterval(() => (now = new Date()), 60000);
    return () => clearInterval(t);
  });

  const part = $derived(partNow(app.snap.doc, app.status, now));
  const pics = $derived(scenePictures(app.snap));
  const pic = $derived(pics[part] || pics.night || pics.day || Object.values(pics).find(Boolean));
  const name = $derived(app.snap.active_scene || 'Your pictures');
  const w = $derived(app.status.weather);
  const sim = $derived(getAt(app.snap.doc, ['weather', 'simulate']) ?? 'live');
  const weatherText = $derived(
    sim !== 'live' ? `Trying ${sim}` : getAt(app.snap.doc, ['weather', 'enabled']) === false ? 'Live weather off'
      : w && w.cond ? `${nice(w.cond)} · ${Math.round(w.temp_c)} °C` : w?.error ? 'Not available' : 'Checking…');
  function nice(c) { return { clear_day: 'Clear', clear_night: 'Clear' }[c] || c[0].toUpperCase() + c.slice(1); }

  async function act(action, msg) {
    try {
      await call('wallpaper', { action });
      toast(msg);
      app.status.running = action !== 'stop';
    } catch (e) { toast(String(e), true); }
  }
</script>

<section class="group hero">
  <div class="hero-pic">
    <Thumb path={pic} width={800} alt={`${name}, ${part} picture`} empty="No pictures yet. Add them in Pictures." />
    {#if pic}<span class="tag">{part.toUpperCase()} PICTURE</span>{/if}
  </div>
  <div class="hero-info">
    <span class="chip" class:off={!app.status.running} style="align-self:flex-start"><i></i>{app.status.running ? 'Running' : 'Stopped'}</span>
    <h2>{name}</h2>
    <dl class="stats">
      <div><dt>Showing</dt><dd>{part[0].toUpperCase() + part.slice(1)} picture</dd></div>
      <div><dt>Weather</dt><dd>{weatherText}</dd></div>
      <div><dt>Frame rate</dt><dd>{app.status.running ? `${getAt(app.snap.doc, ['fps']) ?? 30} fps` : '—'}</dd></div>
      <div><dt>Scenes</dt><dd>{app.snap.scenes.length || 1}</dd></div>
    </dl>
    <div class="actions">
      {#if app.status.running}
        <button class="btn" onclick={() => act('restart', 'Restarting the wallpaper')}>⟳ Restart</button>
        <button class="btn" onclick={() => act('stop', 'Wallpaper stopped. Your normal wallpaper is back')}>■ Stop</button>
      {:else}
        <button class="btn primary" onclick={() => act('start', 'Starting the wallpaper')}>▶ Start wallpaper</button>
      {/if}
    </div>
  </div>
</section>
