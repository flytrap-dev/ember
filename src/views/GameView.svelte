<script lang="ts">
  import ArtworkPanel from "../components/ArtworkPanel.svelte";
  import BrandIcon from "../components/BrandIcon.svelte";
  import Icon, { type IconName } from "../components/Icon.svelte";
  import LaunchPanel from "../components/LaunchPanel.svelte";
  import PlayButton from "../components/PlayButton.svelte";
  import QualityPanel from "../components/QualityPanel.svelte";
  import UpscalerPanel from "../components/UpscalerPanel.svelte";
  import { api, fileUrl } from "../lib/api";
  import { formatLastPlayed, formatPlaytime, formatSize, storeNames } from "../lib/format";
  import { app, attempt, confirmDialog, lastPlayed, openGame, optionsFor, rescan, saveOptions } from "../lib/state.svelte";
  import { arrive, glide } from "../lib/motion.svelte";
  import type { Game, GameTab } from "../lib/types";

  let { game, tab }: { game: Game; tab: GameTab } = $props();

  const tabs: { id: GameTab; label: string; icon: IconName }[] = [
    { id: "launch", label: "Launch options", icon: "terminal" },
    { id: "quality", label: "Quality", icon: "sliders" },
    { id: "upscalers", label: "DLSS, FSR, XeSS", icon: "upscalers" },
    { id: "artwork", label: "Artwork", icon: "image" },
  ];

  let direction = $state(0);

  function switchTab(next: GameTab) {
    const position = (id: GameTab) => tabs.findIndex((item) => item.id === id);
    direction = Math.sign(position(next) - position(tab));
    openGame(game.id, next);
  }

  const art = $derived(app.art[game.id]);
  const hero = $derived(fileUrl(art?.hero ?? art?.header, app.artRevision));
  const options = $derived(optionsFor(game.id));
  const facts = $derived(
    [
      storeNames[game.store],
      formatLastPlayed(lastPlayed(game)),
      game.playtimeMinutes ? formatPlaytime(game.playtimeMinutes) : "",
      game.sizeBytes ? formatSize(game.sizeBytes) : "",
      game.needsUpdate ? "Update waiting in store" : "",
    ].filter(Boolean),
  );

  async function remove() {
    const accepted = await confirmDialog(
      `Remove ${game.name}?`,
      "It leaves your library here. The game files stay where they are.",
      "Remove",
    );
    if (!accepted) return;
    await attempt(() => api.removeManualGame(game.id));
    app.route = { page: "library" };
    await rescan();
  }

  async function toggleHidden() {
    await saveOptions(game.id, { hidden: !options.hidden });
    if (optionsFor(game.id).hidden) app.route = { page: "library" };
  }
</script>

<section class="banner" data-morph>
  {#if hero}
    <img class="picture" src={hero} alt="" draggable="false" />
  {:else if art?.icon}
    <img class="picture soft" src={fileUrl(art.icon)} alt="" />
  {/if}
  <button class="button square back" onclick={() => (app.route = { page: "library" })} aria-label="Back to library">
    <Icon name="back" />
  </button>
  <div class="content">
    <div>
      <h1 class="rise" style:--i={2}>{game.name}</h1>
      <p class="facts rise" style:--i={3}><BrandIcon name={game.store} size={15} />{facts.join("  ·  ")}</p>
    </div>
    <div class="actions rise" style:--i={4}>
      <button class="button square" aria-pressed={options.favorite} title="Favorite" aria-label="Favorite" onclick={() => saveOptions(game.id, { favorite: !options.favorite })}>
        <Icon name={options.favorite ? "starred" : "star"} />
      </button>
      <button class="button square" title="Open folder" aria-label="Open folder" onclick={() => attempt(() => api.openFolder(game.id))}>
        <Icon name="folder" />
      </button>
      {#if game.store === "manual"}
        <button class="button square" title="Remove from library" aria-label="Remove from library" onclick={remove}>
          <Icon name="trash" />
        </button>
      {:else}
        <button class="button square" title="Hide from library" aria-label="Hide from library" onclick={toggleHidden}>
          <Icon name={options.hidden ? "show" : "hide"} />
        </button>
      {/if}
      <PlayButton {game} />
    </div>
  </div>
</section>

<div class="tabs" role="tablist" {@attach glide}>
  {#each tabs as item (item.id)}
    <button role="tab" data-active={tab === item.id} aria-selected={tab === item.id} onclick={() => switchTab(item.id)}>
      <Icon name={item.icon} size={17} />{item.label}
    </button>
  {/each}
</div>

{#key tab}
<div in:arrive={{ x: 18 * direction }}>
{#if tab === "launch"}
  <LaunchPanel {game} />
{:else if tab === "quality"}
  <QualityPanel {game} />
{:else if tab === "upscalers"}
  <UpscalerPanel {game} />
{:else}
  <ArtworkPanel {game} />
{/if}
</div>
{/key}

<style>
  .banner { position: relative; isolation: isolate; overflow: hidden; height: clamp(220px, 34vh, 320px); border-radius: var(--radius); background: var(--surface); }
  .picture { position: absolute; z-index: -2; width: 100%; height: 100%; object-fit: cover; }
  .picture.soft { filter: blur(60px) saturate(1.5); opacity: 0.55; }
  .banner::after { content: ""; position: absolute; z-index: -1; inset: 0; background: linear-gradient(rgb(8 10 13 / 0.1) 30%, rgb(8 10 13 / 0.88)); }
  .banner .button.square { background: rgb(12 14 18 / 0.62); width: 42px; height: 42px; }
  .banner .button.square:hover { background: rgb(12 14 18 / 0.9); }
  .back { position: absolute; left: 16px; top: 16px; }
  .content { position: absolute; inset: auto 22px 20px; display: flex; align-items: end; justify-content: space-between; gap: 20px; }
  h1 { font-size: 32px; font-weight: 600; line-height: 1.15; }
  .facts { display: flex; align-items: center; gap: 9px; margin-top: 8px; color: var(--soft); white-space: pre-wrap; }
  .actions { display: flex; gap: 9px; flex: none; }
  .actions [aria-pressed="true"] { color: var(--warn); }
  :global([data-motion="full"]) .actions [aria-pressed="true"] :global(.icon) { animation: pop var(--slow) var(--ease-out); }
  .tabs { position: relative; display: flex; gap: 26px; margin: 10px 4px 18px; border-bottom: 1px solid var(--line); }
  .tabs button { display: flex; align-items: center; gap: 8px; padding: 13px 0; color: var(--muted); transition: color var(--base); }
  .tabs > :global(.glider)::after { content: ""; position: absolute; inset: auto 0 -1px; height: 2px; background: var(--accent); }
  .tabs button:hover { color: #fff; }
  .tabs [aria-selected="true"] { color: #fff; }
</style>
