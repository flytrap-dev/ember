<script lang="ts">
  import { app, play } from "../lib/state.svelte";
  import type { Game } from "../lib/types";
  import Icon from "./Icon.svelte";

  let { game }: { game: Game } = $props();
  const running = $derived(app.running.includes(game.id));
</script>

<button class="button primary play" onclick={() => play(game)} disabled={running}>
  <Icon name="play" size={15} />
  {running ? "Running" : "Play"}
</button>

<style>
  .play { min-width: 118px; height: 42px; font-size: 16px; }
</style>
