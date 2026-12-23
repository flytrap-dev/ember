<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { app, rescan } from "../lib/state.svelte";
  import Icon from "./Icon.svelte";

  const current = getCurrentWindow();
  let field: HTMLInputElement;

  function onSearch() {
    if (app.search && app.route.page !== "library") app.route = { page: "library" };
  }

  function onKey(event: KeyboardEvent) {
    if (event.ctrlKey && event.key.toLowerCase() === "k") {
      event.preventDefault();
      field.focus();
      field.select();
    }
  }
</script>

<svelte:window onkeydown={onKey} />

<header data-tauri-drag-region>
  <label class="search">
    <Icon name="search" size={18} />
    <input
      bind:this={field}
      bind:value={app.search}
      oninput={onSearch}
      placeholder="Search your games"
      aria-label="Search your games"
      spellcheck="false"
    />
    <kbd>Ctrl K</kbd>
  </label>
  <div class="actions">
    <button class={["round", { busy: app.loading }]} onclick={rescan} disabled={app.loading} aria-label="Rescan games" title="Rescan games">
      <Icon name="refresh" size={17} />
    </button>
    <div class="window">
      <button onclick={() => current.minimize()} aria-label="Minimize"><Icon name="minimize" size={15} /></button>
      <button onclick={() => current.toggleMaximize()} aria-label="Maximize"><Icon name="maximize" size={13} /></button>
      <button class="close" onclick={() => current.close()} aria-label="Close"><Icon name="close" size={15} /></button>
    </div>
  </div>
</header>

<style>
  header { display: flex; align-items: center; justify-content: space-between; gap: 20px; height: 88px; padding: 0 20px 0 0; }
  .search {
    display: flex;
    align-items: center;
    gap: 11px;
    width: min(440px, 50%);
    height: 40px;
    padding: 0 12px 0 15px;
    border-radius: 9px;
    background: rgb(255 255 255 / 0.09);
    border: 1px solid transparent;
    color: var(--soft);
    transition: border-color var(--quick), background var(--quick);
  }
  .search:focus-within { background: rgb(255 255 255 / 0.13); border-color: var(--line-strong); }
  .search input { flex: 1; min-width: 0; background: none; border: 0; padding: 0; height: 100%; outline: none; }
  kbd { font: inherit; font-size: 11.5px; color: var(--muted); white-space: nowrap; }
  .actions { display: flex; align-items: center; gap: 18px; }
  .round { width: 38px; height: 38px; border-radius: 50%; display: grid; place-items: center; background: rgb(255 255 255 / 0.08); transition: background var(--quick), scale var(--base) var(--ease-spring); }
  .round:active { scale: 0.9; }
  .round:hover { background: rgb(255 255 255 / 0.14); }
  .busy :global(.icon) { animation: spin 1s linear infinite; }
  .window { display: flex; gap: 2px; }
  .window button { width: 34px; height: 32px; border-radius: 7px; display: grid; place-items: center; color: var(--soft); transition: background var(--quick), color var(--quick); }
  .window button:hover { background: rgb(255 255 255 / 0.1); color: #fff; }
  .window .close:hover { background: #d93025; }
</style>
