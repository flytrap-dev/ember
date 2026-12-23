<script lang="ts">
  import BrandIcon from "../components/BrandIcon.svelte";
  import Cover from "../components/Cover.svelte";
  import { storeNames } from "../lib/format";
  import { app, visibleGames } from "../lib/state.svelte";
  import type { Store } from "../lib/types";

  let store = $state<Store | "all">("all");

  const games = $derived(visibleGames());
  const stores = $derived([...new Set(games.map((game) => game.store))]);
  const shown = $derived(
    games.filter(
      (game) =>
        (store === "all" || game.store === store) &&
        game.name.toLowerCase().includes(app.search.trim().toLowerCase()),
    ),
  );
</script>

<div class="filters" role="group" aria-label="Filter by store">
  <button aria-pressed={store === "all"} onclick={() => (store = "all")}>All <span>{games.length}</span></button>
  {#each stores as item (item)}
    <button aria-pressed={store === item} onclick={() => (store = item)}>
      <BrandIcon name={item} size={15} />
      {storeNames[item]} <span>{games.filter((game) => game.store === item).length}</span>
    </button>
  {/each}
</div>

{#if shown.length}
  <div class="grid">
    {#each shown as game (game.id)}<Cover {game} />{/each}
  </div>
{:else}
  <p class="empty">{app.loading ? "Looking for your games" : "No games match."}</p>
{/if}

<style>
  .filters { display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 18px; }
  .filters button { display: flex; align-items: center; gap: 8px; height: 36px; padding: 0 14px; border-radius: 99px; background: rgb(255 255 255 / 0.07); color: var(--soft); }
  .filters button:hover { background: rgb(255 255 255 / 0.13); }
  .filters button[aria-pressed="true"] { background: #fff; color: #14171b; }
  .filters button > span:last-child { opacity: 0.6; font-size: 13px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(168px, 1fr)); gap: 16px; }
</style>
