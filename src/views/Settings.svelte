<script lang="ts">
  import BrandIcon from "../components/BrandIcon.svelte";
  import { storeNames } from "../lib/format";
  import { app, saveOptions } from "../lib/state.svelte";
  import { glide, motion, setMotion, type MotionChoice } from "../lib/motion.svelte";
  import type { Store } from "../lib/types";

  const choices: { value: MotionChoice; label: string }[] = [
    { value: "full", label: "Full" },
    { value: "system", label: "Match Windows" },
    { value: "reduced", label: "Reduced" },
  ];

  const stores = Object.keys(storeNames) as Store[];
  const hidden = $derived(app.games.filter((game) => app.options[game.id]?.hidden));
  const count = (store: Store) => app.games.filter((game) => game.store === store).length;
</script>

<h2>Stores</h2>
<p class="hint">Installed games are found on this PC without signing in to any account.</p>
<div class="panel">
  {#each stores as store (store)}
    <div class="row">
      <BrandIcon name={store} size={18} />
      {storeNames[store]}
      <span class={{ none: !count(store) }}>{count(store) ? `${count(store)} installed` : "None found"}</span>
    </div>
  {/each}
</div>

<h2>Motion</h2>
<div class="panel">
  <div class="row">
    Animations
    <div class="choices" role="group" aria-label="Animations" {@attach glide}>
      {#each choices as item (item.value)}
        <button data-active={motion.choice === item.value} aria-pressed={motion.choice === item.value} onclick={() => setMotion(item.value)}>{item.label}</button>
      {/each}
    </div>
  </div>
</div>
<p class="hint">Reduced keeps soft fades and removes movement. Windows currently has animations turned {motion.systemReduced ? "off" : "on"}.</p>

<h2>Hidden games</h2>
<div class="panel">
  {#each hidden as game (game.id)}
    <div class="row">
      <BrandIcon name={game.store} size={18} />
      {game.name}
      <button class="button" onclick={() => saveOptions(game.id, { hidden: false })}>Show again</button>
    </div>
  {:else}
    <div class="row none">Nothing is hidden</div>
  {/each}
</div>

<h2>What Ember connects to</h2>
<p class="hint wide">
  Steam's public store for artwork and descriptions, which sends the names of games from other stores as a search.
  Epic's image server for Epic artwork. GitHub for official DLSS, FSR and XeSS files. Nothing else leaves this PC.
</p>

<style>
  h2:not(:first-child) { margin-top: 30px; }
  .hint { margin-top: 6px; }
  .choices { margin-left: auto; position: relative; display: flex; gap: 2px; }
  .choices button { position: relative; padding: 6px 13px; border-radius: 7px; color: var(--muted); transition: color var(--base); }
  .choices button:hover { color: #fff; }
  .choices [aria-pressed="true"], .choices [aria-pressed="true"]:hover { color: #14171b; }
  .choices > :global(.glider) { background: #fff; border-radius: 7px; }
  .wide { max-width: 68ch; }
  .panel { margin-top: 14px; padding: 4px 20px; max-width: 720px; }
  .row { display: flex; align-items: center; gap: 13px; min-height: 48px; }
  .row + .row { border-top: 1px solid var(--line); }
  .row > :last-child:not(:first-child) { margin-left: auto; }
  .row span:last-child { color: var(--good); }
  .row.none, .row span.none:last-child { color: var(--muted); }
</style>
