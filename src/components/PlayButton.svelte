<script lang="ts">
  import { app, play } from "../lib/state.svelte";
  import type { Game } from "../lib/types";
  import Icon from "./Icon.svelte";

  let { game }: { game: Game } = $props();
  const running = $derived(app.running.includes(game.id));
  const starting = $derived(app.launching === game.id && !running);
</script>

<button class={["button primary play", { starting }]} onclick={() => play(game)} disabled={running} aria-busy={starting}>
  <span class="glyph"><Icon name="play" size={15} /></span>
  {running ? "Running" : starting ? "Starting" : "Play"}
</button>

<style>
  .play { min-width: 118px; height: 42px; font-size: 16px; position: relative; overflow: hidden; }
  .glyph { display: grid; transition: translate var(--base) var(--ease-spring); }
  .play:hover:not(:disabled) .glyph { translate: calc(var(--travel) / 5) 0; }
  .starting::after {
    content: "";
    position: absolute;
    inset: 0;
    background: linear-gradient(100deg, transparent 25%, rgb(255 255 255 / 0.4) 50%, transparent 75%);
    animation: sweep 1.1s var(--ease-move) infinite;
  }
  :global([data-motion="reduced"]) .starting::after { animation: none; }
</style>
