<script>
  import { app, getAt } from './state.svelte.js';
  import { hhmm } from './sun.js';

  const on = $derived(getAt(app.snap.doc, ['weather', 'enabled']) !== false);
  const w = $derived(app.status.weather);
  const sim = $derived(getAt(app.snap.doc, ['weather', 'simulate']) ?? 'live');
  const lookFor = $derived(w?.cond ? app.snap.looks.find((l) => l.key === w.cond) : null);
  const condText = (c) => ({ clear_day: 'Clear', clear_night: 'Clear night' }[c] || c[0].toUpperCase() + c.slice(1));
  const source = $derived(!w?.source ? '' : w.source === 'forecast' ? 'From the Open-Meteo forecast (no airport report close enough)' : `Airport report ${w.source}`);
</script>

<section class="group live">
  {#if !on}
    <div class="temp">—</div>
    <div class="what"><b>Live weather is off</b><span>The base look from Effects stays all the time.</span></div>
  {:else if w?.cond}
    <div class="temp">{Math.round(w.temp_c)}°</div>
    <div class="what">
      <b>{condText(w.cond)} · feels {Math.round(w.feels_c)}° · wind {Math.round(w.wind_kmh)} km/h{w.rain_mm_h > 0 ? ` · ${w.rain_mm_h.toFixed(1)} mm/h` : ''}</b>
      <span>{source} · humidity {Math.round(w.humidity)} % · clouds {Math.round(w.cloud_cover)} % · sunrise {hhmm(w.sunrise_min)}, sunset {hhmm(w.sunset_min)}</span>
    </div>
    <span class="chip" style="margin-left:auto"><i></i>{sim !== 'live' ? `Trying ${sim} instead` : `Showing the ${lookFor ? lookFor.preset : w.cond} look`}</span>
    {#if w.error}<div class="metar err">Last check failed: {w.error}</div>{/if}
  {:else if w?.error}
    <div class="temp">—</div>
    <div class="what"><b>The weather isn’t available</b><span class="err">{w.error}</span></div>
  {:else}
    <div class="temp">…</div>
    <div class="what"><b>Checking the weather…</b><span>For {getAt(app.snap.doc, ['weather', 'city']) ?? 'Phnom Penh'}</span></div>
  {/if}
</section>
