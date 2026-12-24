<script lang="ts">
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import Overlays from "./components/Overlays.svelte";
  import Sidebar from "./components/Sidebar.svelte";
  import Topbar from "./components/Topbar.svelte";
  import { fileUrl } from "./lib/api";
  import { app, start } from "./lib/state.svelte";
  import { arrive } from "./lib/motion.svelte";
  import { startUpdates } from "./lib/updates.svelte";
  import GameView from "./views/GameView.svelte";
  import Home from "./views/Home.svelte";
  import Library from "./views/Library.svelte";
  import Settings from "./views/Settings.svelte";
  import Upscalers from "./views/Upscalers.svelte";

  let scroller: HTMLElement;
  let ambientId = $state<string | null>(null);
  const activeId = $derived(app.route.page === "game" ? app.route.id : app.route.page === "home" ? ambientId : null);
  const ambient = $derived.by(() => {
    const art = activeId ? app.art[activeId] : undefined;
    return fileUrl(art?.hero ?? art?.header ?? art?.icon, app.artRevision);
  });
  const game = $derived.by(() => {
    const route = app.route;
    return route.page === "game" ? app.games.find((item) => item.id === route.id) : undefined;
  });

  const place = $derived(app.route.page === "game" ? app.route.id : app.route.page);

  $effect(() => {
    void place;
    scroller.scrollTop = 0;
  });

  onMount(() => {
    void start();
    void startUpdates();
  });
</script>

<div class="ambient" aria-hidden="true">
  {#key ambient}
    {#if ambient}<img src={ambient} alt="" out:fade={{ duration: 700 }} />{/if}
  {/key}
</div>
<Sidebar />
<div class="main">
  <Topbar />
  <main bind:this={scroller}>
    {#if app.route.page === "home"}
      <Home onfeature={(id) => (ambientId = id)} />
    {:else if app.route.page === "library"}
      <div in:arrive><Library /></div>
    {:else if app.route.page === "upscalers"}
      <div in:arrive={{ y: 14 }}><Upscalers /></div>
    {:else if app.route.page === "settings"}
      <div in:arrive={{ y: 14 }}><Settings /></div>
    {:else if game}
      {#key game.id}<GameView {game} tab={app.route.tab} />{/key}
    {:else}
      <p class="empty">That game is no longer installed.</p>
    {/if}
  </main>
</div>
<Overlays />

<style>
  .ambient { position: fixed; inset: 0; z-index: -1; overflow: hidden; background: var(--background); }
  .ambient img {
    position: absolute;
    left: 4%;
    top: -22%;
    width: 100%;
    height: 88%;
    object-fit: cover;
    filter: blur(90px) saturate(1.5);
    opacity: 0.34;
    animation: ambient 0.7s ease;
  }
  @keyframes ambient { from { opacity: 0; } }
  .main { min-width: 0; min-height: 0; display: flex; flex-direction: column; }
  main { flex: 1; min-height: 0; overflow-y: auto; padding: 0 20px 26px 0; scrollbar-gutter: stable; }
</style>
