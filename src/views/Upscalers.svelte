<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import BrandIcon from "../components/BrandIcon.svelte";
  import Icon from "../components/Icon.svelte";
  import { api, fileUrl } from "../lib/api";
  import { formatSize } from "../lib/format";
  import { app, attempt, download, loadDlls, loadLibrary, openGame, toast, visibleGames } from "../lib/state.svelte";
  import type { LibraryEntry } from "../lib/types";
  import { describeVersion, groupDlls } from "../lib/upscalers";

  let checking = $state(false);
  let family = $state("nvngx_dlss.dll");

  const rows = $derived(
    visibleGames()
      .map((game) => ({ game, groups: groupDlls(app.dlls[game.id] ?? [], app.library) }))
      .filter((row) => row.groups.length),
  );
  const families = $derived([...new Map(app.library.map((entry) => [entry.fileName, entry])).values()]);
  const versions = $derived(app.library.filter((entry) => entry.fileName === family));
  const stored = $derived(app.library.filter((entry) => entry.downloaded));
  const storedSize = $derived(stored.reduce((total, entry) => total + entry.size, 0));

  async function check() {
    checking = true;
    const added = await attempt(() => api.refreshCatalog());
    if (added !== undefined) {
      await loadLibrary();
      toast(added ? `${added} new files found` : "You have the newest catalogue");
    }
    checking = false;
  }

  async function importFile() {
    const chosen = await open({ filters: [{ name: "DLL", extensions: ["dll"] }] });
    if (typeof chosen !== "string") return;
    const sha = await attempt(() => api.importDll(chosen));
    if (!sha) return;
    await loadLibrary();
    await loadDlls();
    family = app.library.find((entry) => entry.sha === sha)?.fileName ?? family;
    toast("DLL imported");
  }

  async function remove(entry: LibraryEntry) {
    await attempt(() => api.removeDll(entry.sha));
    await loadLibrary();
  }
</script>

<div class="heading">
  <h2>DLSS swapper</h2>
  <button class="button" onclick={importFile}><Icon name="upload" size={16} />Import DLL</button>
  <button class="button" onclick={check} disabled={checking}><Icon name="refresh" size={16} />{checking ? "Checking" : "Check for new versions"}</button>
</div>

{#if !app.dllsLoaded}
  <p class="panel empty">Checking your game files</p>
{:else if !rows.length}
  <p class="panel empty">None of your installed games ship DLSS, FSR or XeSS files.</p>
{:else}
  <div class="panel games">
    {#each rows as { game, groups } (game.id)}
      {const outdated = $derived(groups.filter((group) => group.status === "outdated").length)}
      <button class="game" onclick={() => openGame(game.id, "upscalers")}>
        <img src={fileUrl(app.art[game.id]?.icon ?? app.art[game.id]?.cover)} alt="" />
        <span class="name">
          <strong>{game.name}</strong>
          <span><BrandIcon name={game.store} size={12} />{game.antiCheat ?? "No anti-cheat found"}</span>
        </span>
        <span class="chips">
          {#each groups.slice(0, 4) as group (group.fileName)}
            <span class="chip {group.vendor}" title={group.label}>
              <BrandIcon name={group.vendor} size={14} />
              {group.files[0] ? describeVersion(group.files[0]) : ""}
            </span>
          {/each}
          {#if groups.length > 4}<span class="more">+{groups.length - 4}</span>{/if}
        </span>
        <span class={["state", { outdated: outdated > 0 }]}>
          {outdated ? `${outdated} ${outdated === 1 ? "update" : "updates"}` : "Up to date"}
        </span>
      </button>
    {/each}
  </div>
{/if}

<div class="heading library">
  <h2>Versions</h2>
  <span class="hint">{stored.length ? `${stored.length} on disk, ${formatSize(storedSize)}` : "Nothing downloaded yet"}</span>
  <select class="input" bind:value={family} aria-label="File type">
    {#each families as entry (entry.fileName)}<option value={entry.fileName}>{entry.label}</option>{/each}
  </select>
</div>
<div class="versions">
  {#each versions as entry (entry.sha)}
    {const progress = $derived(app.downloads[entry.sha])}
    <div class="panel version">
      <span>
        <strong>{entry.version}</strong>
        <span class="hint">{entry.imported ? "Imported, " : ""}{formatSize(entry.size)}</span>
      </span>
      {#if progress !== undefined}
        <span class="hint">{Math.round(progress * 100)}%</span>
      {:else if entry.downloaded}
        <button class="button square" title="Delete download" aria-label={`Delete ${entry.version}`} onclick={() => remove(entry)}><Icon name="trash" size={16} /></button>
      {:else}
        <button class="button square" title="Download" aria-label={`Download ${entry.version}`} onclick={() => download(entry)}><Icon name="download" size={16} /></button>
      {/if}
    </div>
  {/each}
</div>

<style>
  .heading { display: flex; align-items: center; gap: 10px; margin-bottom: 14px; }
  .heading h2 { margin-right: auto; }
  .heading.library { margin-top: 30px; }
  .heading.library h2 { margin-right: 4px; }
  .heading.library .hint { margin-right: auto; }
  .heading select { width: 230px; }
  .games { padding: 6px; }
  .game { width: 100%; display: grid; grid-template-columns: 40px minmax(0, 1fr) auto 84px; align-items: center; gap: 14px; padding: 10px 14px; border-radius: 9px; text-align: left; }
  .game:hover { background: rgb(255 255 255 / 0.05); }
  .game img { width: 40px; height: 40px; object-fit: contain; border-radius: 8px; }
  .name { display: grid; gap: 3px; }
  .name strong { font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .name span { display: flex; align-items: center; gap: 6px; font-size: 13px; color: var(--muted); }
  .chips { display: flex; align-items: center; gap: 6px; }
  .chip { display: flex; align-items: center; gap: 7px; padding: 5px 10px; border-radius: 7px; background: rgb(255 255 255 / 0.06); font-size: 12.5px; font-variant-numeric: tabular-nums; }
  .chip.nvidia :global(.icon) { color: #7cbd1e; }
  .chip.amd :global(.icon) { color: #f0584e; }
  .chip.intel :global(.icon) { color: #4aa8ee; }
  .more { font-size: 13px; color: var(--muted); }
  .state { text-align: right; font-size: 13.5px; color: var(--good); }
  .state.outdated { color: var(--warn); }
  .versions { display: grid; grid-template-columns: repeat(auto-fill, minmax(190px, 1fr)); gap: 10px; }
  .version { display: flex; align-items: center; justify-content: space-between; padding: 11px 12px 11px 16px; min-height: 60px; }
  .version > span:first-child { display: grid; font-variant-numeric: tabular-nums; }
  .version strong { font-weight: 500; }
</style>
