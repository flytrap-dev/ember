<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import { flip } from "svelte/animate";
  import { api } from "../lib/api";
  import { app, attempt, openGame, rescan } from "../lib/state.svelte";
  import { arrive, flipOptions, leave } from "../lib/motion.svelte";
  import Icon from "./Icon.svelte";

  let exe = $state("");
  let name = $state("");

  function focusOnMount(node: HTMLElement) {
    node.focus();
  }

  async function chooseExe() {
    const chosen = await open({ filters: [{ name: "Game", extensions: ["exe"] }] });
    if (typeof chosen !== "string") return;
    exe = chosen;
    const fileName = chosen.split("\\").pop() ?? "";
    if (!name) name = fileName.replace(/(-Win64-Shipping)?\.exe$/i, "");
  }

  function closeAdd() {
    app.addingGame = false;
    exe = "";
    name = "";
  }

  async function add(event: SubmitEvent) {
    event.preventDefault();
    const id = await attempt(() => api.addManualGame(exe, name));
    if (!id) return;
    closeAdd();
    await rescan();
    if (app.games.some((game) => game.id === id)) openGame(id);
  }

  function onKey(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    if (app.dialog) app.dialog.resolve(false);
    else if (app.addingGame) closeAdd();
  }
</script>

<svelte:window onkeydown={onKey} />

{#if app.addingGame}
  <div class="shade" in:arrive out:leave>
    <form class="dialog" in:arrive={{ y: 16, scale: 0.96 }} out:leave={{ scale: 0.98 }} onsubmit={add} aria-labelledby="add-title">
      <h2 id="add-title">Add a game</h2>
      <p>For games that no store lists. Pick the file that starts the game.</p>
      <div class="field">
        <span>Executable</span>
        <button type="button" class="button file" onclick={chooseExe} {@attach focusOnMount}>
          <Icon name="folder" size={16} />
          <span>{exe || "Choose an .exe file"}</span>
        </button>
      </div>
      <label class="field">
        <span>Name</span>
        <input class="input" bind:value={name} maxlength="120" />
      </label>
      <div class="buttons">
        <button type="button" class="button" onclick={closeAdd}>Cancel</button>
        <button class="button primary" disabled={!exe || !name.trim()}>Add game</button>
      </div>
    </form>
  </div>
{/if}

{#if app.dialog}
  <div class="shade" in:arrive out:leave>
    <div class="dialog" in:arrive={{ y: 16, scale: 0.96 }} out:leave={{ scale: 0.98 }} role="alertdialog" aria-modal="true" aria-labelledby="dialog-title" aria-describedby="dialog-body">
      <h2 id="dialog-title">{app.dialog.title}</h2>
      <p id="dialog-body">{app.dialog.body}</p>
      <div class="buttons">
        <button class="button" {@attach focusOnMount} onclick={() => app.dialog?.resolve(false)}>Cancel</button>
        <button class="button primary" onclick={() => app.dialog?.resolve(true)}>{app.dialog.confirm}</button>
      </div>
    </div>
  </div>
{/if}

<div class="toasts" role="status">
  {#each app.toasts as item (item.id)}
    <div class={["toast", { error: item.tone === "error" }]} in:arrive={{ x: 40 }} out:leave={{ x: 24 }} animate:flip={flipOptions()}>{item.text}</div>
  {/each}
</div>

<style>
  .shade { position: fixed; inset: 0; z-index: 20; display: grid; place-items: center; background: rgb(5 7 10 / 0.72); }
  .dialog { width: min(460px, calc(100vw - 48px)); padding: 26px; border-radius: 16px; background: #191e25; border: 1px solid var(--line); display: grid; gap: 16px; }
  .dialog p { color: var(--soft); line-height: 1.5; }
  .field { display: grid; gap: 7px; font-size: 13.5px; color: var(--soft); }
  .file { justify-content: flex-start; height: 40px; min-width: 0; }
  .file span:last-child { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; direction: rtl; }
  .buttons { display: flex; justify-content: flex-end; gap: 10px; margin-top: 6px; }
  .toasts { position: fixed; right: 22px; bottom: 22px; z-index: 30; display: grid; gap: 8px; justify-items: end; }
  .toast { max-width: 420px; padding: 12px 16px; border-radius: 10px; background: #252b34; border: 1px solid var(--line); line-height: 1.4; overflow-wrap: anywhere; }
  .toast.error { background: #47201b; border-color: #7b372e; }
</style>
