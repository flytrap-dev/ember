<script lang="ts">
  import { api } from "../lib/api";
  import { formatSize } from "../lib/format";
  import { arrive, glide } from "../lib/motion.svelte";
  import { app, attempt, download, loadLibrary } from "../lib/state.svelte";
  import type { LibraryEntry } from "../lib/types";
  import BrandIcon from "./BrandIcon.svelte";
  import Icon from "./Icon.svelte";

  let { family = $bindable() }: { family: string } = $props();

  const COLLAPSED = 8;
  let showAll = $state(false);

  const families = $derived(
    [...new Map(app.library.map((entry) => [entry.fileName, entry])).values()].map((entry) => ({
      ...entry,
      stored: app.library.filter((item) => item.fileName === entry.fileName && item.downloaded).length,
    })),
  );
  const versions = $derived(app.library.filter((entry) => entry.fileName === family));
  const latest = $derived(versions.find((entry) => !entry.imported));
  const shown = $derived(showAll ? versions : versions.slice(0, COLLAPSED));
  const hiddenCount = $derived(versions.length - COLLAPSED);
  const storedSize = $derived(
    app.library.filter((entry) => entry.downloaded).reduce((total, entry) => total + entry.size, 0),
  );

  function usedBy(entry: LibraryEntry): string {
    const names = app.games
      .filter((game) => app.dlls[game.id]?.some((dll) => dll.fileName === entry.fileName && dll.sha === entry.sha))
      .map((game) => game.name);
    return [...new Set(names)].join(", ");
  }

  function pick(fileName: string) {
    family = fileName;
    showAll = false;
  }

  async function remove(entry: LibraryEntry) {
    await attempt(() => api.removeDll(entry.sha));
    await loadLibrary();
  }
</script>

<div class="title">
  <h2>Versions</h2>
  <span class="hint">{storedSize ? `${formatSize(storedSize)} on disk` : "Downloaded only when you need them"}</span>
</div>

<div class="panel browser">
  <div class="families" role="group" aria-label="File type" {@attach glide}>
    {#each families as item (item.fileName)}
      <button data-active={item.fileName === family} aria-pressed={item.fileName === family} onclick={() => pick(item.fileName)}>
        <span class="vendor {item.vendor}"><BrandIcon name={item.vendor} size={17} /></span>
        <span class="family">{item.label}</span>
        {#if item.stored}<span class="stored" title={`${item.stored} on disk`}>{item.stored}</span>{/if}
      </button>
    {/each}
  </div>

  {#key family}
    <div class="versions" in:arrive={{ x: 14 }}>
      {#each shown as entry, index (entry.sha)}
        {const progress = $derived(app.downloads[entry.sha])}
        {const games = $derived(usedBy(entry))}
        <div
          class={["version rise", { latest: entry.sha === latest?.sha }]}
          style:--i={index < COLLAPSED ? index : index - COLLAPSED}
          style:--progress={progress ?? 0}
        >
          <strong>{entry.version}</strong>
          <span class="about">
            {#if entry.sha === latest?.sha}<span class="tag accent">Latest</span>{/if}
            {#if entry.imported}<span class="tag">Imported</span>{/if}
            {#if games}<span class="games" title={games}>Used by {games}</span>{/if}
          </span>
          <span class="size">{progress === undefined ? formatSize(entry.size) : `${Math.round(progress * 100)}%`}</span>
          {#if entry.downloaded}
            <span class="done"><Icon name="check" size={13} />On disk</span>
            <button class="action" title="Delete download" aria-label={`Delete ${entry.version}`} onclick={() => remove(entry)}>
              <Icon name="trash" size={17} />
            </button>
          {:else}
            <button class="get" disabled={progress !== undefined} aria-label={`Download ${entry.version}`} onclick={() => download(entry)}>
              <Icon name="download" size={16} />{progress === undefined ? "Download" : "Downloading"}
            </button>
          {/if}
        </div>
      {/each}
      {#if hiddenCount > 0}
        <button class="more" aria-expanded={showAll} onclick={() => (showAll = !showAll)}>
          {showAll ? "Show fewer" : `Show ${hiddenCount} older`}
        </button>
      {/if}
    </div>
  {/key}
</div>

<style>
  .title { display: flex; align-items: baseline; gap: 12px; margin: 30px 0 14px; }
  .browser { display: grid; grid-template-columns: 264px minmax(0, 1fr); overflow: hidden; }
  .families { position: relative; display: flex; flex-direction: column; gap: 2px; padding: 8px; border-right: 1px solid var(--line); background: rgb(0 0 0 / 0.18); }
  .families > :global(.glider) { background: rgb(255 255 255 / 0.1); border-radius: 8px; }
  .families button { position: relative; display: flex; align-items: center; gap: 11px; height: 38px; padding: 0 11px; border-radius: 8px; color: var(--muted); text-align: left; font-size: 14px; transition: color var(--base); }
  .families button:hover, .families [aria-pressed="true"] { color: var(--text); }
  .family { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .stored { min-width: 20px; padding: 1px 6px; border-radius: 99px; background: rgb(98 211 154 / 0.15); color: var(--good); font-size: 12px; text-align: center; }
  .vendor { display: grid; }
  .vendor.nvidia { color: #7cbd1e; }
  .vendor.amd { color: #f0584e; }
  .vendor.intel { color: #4aa8ee; }
  .versions { padding: 8px; display: flex; flex-direction: column; }
  .version { position: relative; display: grid; grid-template-columns: 82px minmax(0, 1fr) auto 122px; align-items: center; gap: 14px; min-height: 50px; padding: 0 8px 0 14px; border-radius: 9px; font-variant-numeric: tabular-nums; transition: background var(--quick); }
  .version:has(.done) { grid-template-columns: 82px minmax(0, 1fr) auto 80px 34px; gap: 8px 14px; }
  .version:hover { background: rgb(255 255 255 / 0.045); }
  .version::after { content: ""; position: absolute; inset: auto 14px 0; height: 2px; border-radius: 2px; background: var(--accent); transform-origin: left; transform: scaleX(var(--progress)); transition: transform var(--base) linear; }
  .version strong { font-weight: 500; font-size: 15.5px; }
  .latest strong { font-size: 18px; }
  .latest { min-height: 60px; }
  .about { display: flex; align-items: center; gap: 9px; min-width: 0; }
  .games { color: var(--muted); font-size: 13.5px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .tag { padding: 2px 8px; border-radius: 6px; font-size: 12px; background: rgb(255 255 255 / 0.1); }
  .tag.accent { background: rgb(255 106 43 / 0.17); color: var(--accent-bright); }
  .size { color: var(--muted); font-size: 13.5px; }
  .get { display: flex; align-items: center; justify-content: center; gap: 7px; height: 34px; border-radius: 8px; color: var(--soft); font-size: 13.5px; transition: background var(--quick), color var(--quick), scale var(--base) var(--ease-spring); }
  .get:hover:not(:disabled) { background: rgb(255 255 255 / 0.1); color: #fff; }
  .latest .get:not(:disabled) { background: var(--accent); color: #1b0a02; font-weight: 500; }
  .latest .get:hover:not(:disabled) { background: var(--accent-bright); color: #1b0a02; }
  .get:active:not(:disabled), .action:active { scale: var(--pressed); }
  .done { display: flex; align-items: center; gap: 6px; color: var(--good); font-size: 13.5px; white-space: nowrap; }
  .action { width: 34px; height: 34px; border-radius: 8px; display: grid; place-items: center; color: var(--muted); transition: background var(--quick), color var(--quick); }
  .action:hover { background: rgb(255 255 255 / 0.1); color: #fff; }
  .more { align-self: flex-start; margin: 4px 0 2px; padding: 9px 14px; border-radius: 8px; color: var(--muted); font-size: 13.5px; transition: color var(--quick), background var(--quick); }
  .more:hover { color: #fff; background: rgb(255 255 255 / 0.06); }
</style>
