<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import { api } from "../lib/api";
  import { app, attempt, confirmDialog, toast } from "../lib/state.svelte";
  import type { Game, NeuralStatus } from "../lib/types";
  import BrandIcon from "./BrandIcon.svelte";

  let { game }: { game: Game } = $props();

  let status = $state<NeuralStatus | null>(null);
  let working = $state(false);

  const running = $derived(app.running.includes(game.id));

  const results: Record<NonNullable<NeuralStatus["lastRun"]>, { text: string; tone: string }> = {
    running: { text: "It was running the last time you played", tone: "good" },
    failed: { text: "It failed the last time you played. Press Home in the game to see why", tone: "warn" },
    dlssOff: { text: "It loaded but did nothing, because DLSS was off. Turn on DLSS or DLAA in the game's settings", tone: "warn" },
    noDlssCalls: { text: "It loaded, but the game never used DLSS. Turn on DLSS or DLAA in the game's settings", tone: "warn" },
  };

  const line = $derived.by(() => {
    if (!status) return { text: "Checking", tone: "" };
    if (status.installed === "no") {
      if (status.blocked) return { text: status.blocked, tone: "" };
      if (!status.packReady) return { text: "Choose a folder that already has the files, such as a game where it is installed", tone: "" };
      return { text: "Rebuilds lighting and materials with AI. Expect a large FPS drop", tone: "" };
    }
    if (running) return { text: "Close the game to see whether it worked", tone: "" };
    if (status.lastRun) return results[status.lastRun];
    return { text: "Turn on DLSS or DLAA in the game, play, then check back here", tone: "" };
  });

  $effect(() => {
    const { id } = game;
    void running;
    let current = true;
    void attempt(() => api.neural(id)).then((found) => {
      if (current && found) status = found;
    });
    return () => (current = false);
  });

  async function change(work: () => Promise<NeuralStatus>, message: string) {
    const { id } = game;
    working = true;
    const updated = await attempt(work);
    working = false;
    if (!updated) return;
    if (game.id === id) status = updated;
    toast(message);
  }

  async function choose() {
    const folder = await open({ directory: true, title: "Folder with the DLSS 5 files" });
    if (folder) await change(() => api.importNeural(game.id, folder), "DLSS 5 files saved");
  }

  async function turnOn() {
    const { id } = game;
    const accepted = await confirmDialog(
      `Add DLSS 5 to ${game.name}?`,
      "These files are community mods. None of them has a valid NVIDIA signature, and Ember cannot tell whether they are safe. Use them only in single player. Ember adds them next to the game and can remove them again.",
      "Add DLSS 5",
    );
    if (accepted) await change(() => api.installNeural(id), "DLSS 5 added. Turn on DLSS or DLAA in the game");
  }
</script>

<div class="neural">
  <span class="logo"><BrandIcon name="nvidia" size={22} /></span>
  <div class="about">
    <strong>DLSS 5 Neural Rendering</strong>
    <span class={line.tone}>{line.text}</span>
  </div>
  {#if status?.installed === "ember"}
    <button class="button" disabled={working || running} onclick={() => change(() => api.removeNeural(game.id), "DLSS 5 removed")}>Remove</button>
  {:else if status?.installed === "other"}
    <span class="hint">Added by another tool</span>
  {:else if status && !status.blocked}
    {#if status.packReady}
      <button class="button primary" disabled={working || running} onclick={turnOn}>{working ? "Adding" : "Add DLSS 5"}</button>
    {:else}
      <button class="button" disabled={working} onclick={choose}>{working ? "Copying" : "Choose files"}</button>
    {/if}
  {/if}
</div>

<style>
  .neural { display: grid; grid-template-columns: 26px minmax(0, 1fr) auto; align-items: center; gap: 16px; margin-bottom: 14px; padding: 16px 20px; border: 1px solid var(--line); border-radius: var(--radius); background: rgb(255 255 255 / 0.04); }
  .logo { display: grid; color: #7cbd1e; }
  .about { display: grid; gap: 2px; }
  .about strong { font-weight: 500; }
  .about span { color: var(--muted); font-size: 13.5px; }
  .about .good { color: var(--good); }
  .about .warn { color: var(--warn); }
</style>
