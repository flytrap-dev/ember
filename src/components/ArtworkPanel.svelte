<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import { api, fileUrl } from "../lib/api";
  import { app, attempt, loadArt } from "../lib/state.svelte";
  import type { Game } from "../lib/types";
  import Icon from "./Icon.svelte";

  let { game }: { game: Game } = $props();

  const slots = [
    { kind: "cover", label: "Cover", advice: "Portrait, 600 by 900" },
    { kind: "hero", label: "Background", advice: "Landscape, 1920 by 620" },
  ] as const;

  const art = $derived(app.art[game.id]);
  const isCustom = (kind: "cover" | "hero") => art?.[kind]?.includes(`custom-${kind}`) ?? false;

  async function reload() {
    await loadArt(game.id);
    app.artRevision++;
  }

  async function choose(kind: string) {
    const chosen = await open({ filters: [{ name: "Image", extensions: ["jpg", "jpeg", "png", "webp"] }] });
    if (typeof chosen !== "string") return;
    await attempt(() => api.setArt(game.id, kind, chosen));
    await reload();
  }

  async function reset(kind: string) {
    await attempt(() => api.clearArt(game.id, kind));
    await reload();
  }
</script>

<div class="slots">
  {#each slots as slot (slot.kind)}
    {const picture = $derived(fileUrl(art?.[slot.kind], app.artRevision))}
    <section class="panel {slot.kind}">
      <div class="preview">
        {#if picture}<img src={picture} alt={`${slot.label} for ${game.name}`} />{:else}<span>No image found</span>{/if}
      </div>
      <div>
        <h3>{slot.label}</h3>
        <p class="hint">{slot.advice}</p>
      </div>
      <div class="buttons">
        <button class="button" onclick={() => choose(slot.kind)}><Icon name="upload" size={16} />Choose image</button>
        {#if isCustom(slot.kind)}
          <button class="button" onclick={() => reset(slot.kind)}><Icon name="undo" size={16} />Use default</button>
        {/if}
      </div>
    </section>
  {/each}
</div>

<style>
  .slots { display: grid; grid-template-columns: 1fr 2fr; gap: 14px; }
  section { padding: 18px; display: flex; flex-direction: column; gap: 14px; }
  .preview { height: 230px; border-radius: 10px; overflow: hidden; display: grid; place-items: center; background: rgb(0 0 0 / 0.28); color: var(--muted); }
  .preview img { width: 100%; height: 100%; min-height: 0; object-fit: cover; }
  .cover .preview img { object-fit: contain; }
  .buttons { display: flex; flex-wrap: wrap; gap: 9px; }
</style>
