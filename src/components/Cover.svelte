<script lang="ts">
  import { fileUrl } from "../lib/api";
  import { storeNames } from "../lib/format";
  import { app, openGame, play } from "../lib/state.svelte";
  import type { Game } from "../lib/types";
  import BrandIcon from "./BrandIcon.svelte";
  import Icon from "./Icon.svelte";

  let { game, wide = false, index = 0 }: { game: Game; wide?: boolean; index?: number } = $props();
  let element: HTMLElement;

  const art = $derived(app.art[game.id]);
  const picture = $derived(fileUrl(wide ? (art?.hero ?? art?.header) : art?.cover, app.artRevision));
  const logo = $derived(wide ? fileUrl(art?.logo) : null);
  const icon = $derived(fileUrl(art?.icon));
  const running = $derived(app.running.includes(game.id));
  const starting = $derived(app.launching === game.id && !running);
</script>

<article bind:this={element} class={["cover rise", { wide, skeleton: !art }]} style:--i={index}>
  <button class="open" onclick={() => openGame(game.id, "launch", element)} aria-label={`Open ${game.name}`}>
    {#if picture}
      <img class="picture" src={picture} alt="" draggable="false" />
    {:else if art}
      <span class="blank">
        {#if icon}
          <img class="glow" src={icon} alt="" />
          <img class="badge" src={icon} alt="" draggable="false" />
        {/if}
        <strong>{game.name}</strong>
      </span>
    {/if}
    {#if wide && logo}
      <img class="logo" src={logo} alt="" draggable="false" />
    {:else if wide && picture}
      <strong class="wide-name">{game.name}</strong>
    {/if}
  </button>
  <div class="bar">
    <span class="name">
      <BrandIcon name={game.store} size={14} />
      <span title={`${game.name}, ${storeNames[game.store]}`}>{running ? "Running" : starting ? "Starting" : game.name}</span>
    </span>
    <button class="go" onclick={() => play(game)} disabled={running || starting} aria-label={`Play ${game.name}`}>
      <Icon name="play" size={14} />
    </button>
  </div>
</article>

<style>
  .cover {
    position: relative;
    aspect-ratio: 2 / 3;
    overflow: hidden;
    border-radius: var(--radius);
    background: var(--surface);
    isolation: isolate;
    transition: translate var(--base) var(--ease-out), box-shadow var(--base);
  }
  .cover:hover { translate: 0 calc(var(--travel) / -3); box-shadow: 0 14px 30px rgb(0 0 0 / 0.45); }
  .cover:active { translate: 0 0; transition-duration: 0.08s; }
  .cover.wide { aspect-ratio: auto; }
  .open { position: absolute; inset: 0; width: 100%; display: block; }
  .picture { width: 100%; height: 100%; object-fit: cover; animation: fade var(--base); transition: scale var(--slow) var(--ease-out); }
  .cover:hover .picture { scale: var(--zoomed); }
  .cover:has(.open:focus-visible) { outline: 2px solid var(--accent); outline-offset: 2px; }
  .logo {
    position: absolute;
    left: 50%;
    top: 46%;
    translate: -50% -50%;
    max-width: 62%;
    max-height: 48%;
    filter: drop-shadow(0 4px 18px rgb(0 0 0 / 0.6));
  }
  .wide-name { position: absolute; left: 20px; right: 20px; top: 40%; font-size: 26px; text-shadow: 0 2px 16px #000; }
  .blank {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 14px;
    padding: 16px;
    text-align: center;
  }
  .glow { position: absolute; inset: -20%; width: 140%; height: 140%; filter: blur(40px) saturate(1.4); opacity: 0.4; z-index: -1; }
  .badge { width: 72px; height: 72px; object-fit: contain; }
  .bar {
    position: absolute;
    inset: auto 0 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 34px 10px 10px 12px;
    background: linear-gradient(transparent, rgb(6 8 11 / 0.92));
    pointer-events: none;
    opacity: 0;
    translate: 0 var(--travel);
    transition: opacity var(--quick), translate var(--base) var(--ease-out);
  }
  .cover:hover .bar, .cover:focus-within .bar { opacity: 1; translate: 0 0; }
  .name { display: flex; align-items: center; gap: 7px; min-width: 0; font-size: 13px; }
  .name > span:last-child { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .go {
    pointer-events: auto;
    flex: none;
    width: 34px;
    height: 34px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    background: var(--accent);
    color: #1b0a02;
    transition: background var(--quick), scale var(--base) var(--ease-spring);
  }
  .go:active { scale: 0.88; }
  .go:hover { background: var(--accent-bright); }
  .go:disabled { background: var(--raised); color: var(--muted); }
</style>
