<script lang="ts">
  import { api } from "../lib/api";
  import { formatSize } from "../lib/format";
  import { app, attempt, confirmDialog, download, toast } from "../lib/state.svelte";
  import { arrive } from "../lib/motion.svelte";
  import { hasModels, modelHint, modelOptions, presetName, toPreset, toValue } from "../lib/models";
  import type { Game, GameModels, LibraryEntry } from "../lib/types";
  import { crossesGenerations, describeVersion, groupDlls, type DllGroup } from "../lib/upscalers";
  import BrandIcon from "./BrandIcon.svelte";
  import Icon from "./Icon.svelte";
  import NeuralPanel from "./NeuralPanel.svelte";
  import Select, { type SelectOption } from "./Select.svelte";

  let { game }: { game: Game } = $props();

  let chosen = $state<Record<string, string>>({});
  let working = $state<string | null>(null);
  let finished = $state<string | null>(null);
  let models = $state<GameModels | null>(null);
  let modelsError = $state<string | null>(null);
  let choosing = $state(false);

  const groups = $derived(groupDlls(app.dlls[game.id] ?? [], app.library));
  const updatable = $derived(groups.filter((group) => group.status === "outdated" && !crossesGenerations(group)));

  const needsModels = $derived(groups.some(hasModels));
  const exeName = $derived(models?.exe.split("\\").pop());

  $effect(() => {
    const { id } = game;
    models = null;
    modelsError = null;
    if (!needsModels) return;
    let current = true;
    api.models(id).then(
      (found) => current && (models = found),
      (error) => current && (modelsError = String(error)),
    );
    return () => (current = false);
  });

  async function chooseModel(group: DllGroup, value: string) {
    const { id } = game;
    const preset = toPreset(value);
    choosing = true;
    const updated = await attempt(() => api.chooseModel(id, group.fileName, preset));
    choosing = false;
    if (!updated) return;
    if (game.id === id) models = updated;
    toast(`${preset === null ? "Game default" : presetName(preset)} applies the next time ${game.name} starts`);
  }

  const statusText: Record<DllGroup["status"], string> = {
    latest: "Latest",
    outdated: "Update available",
    unknown: "Not in catalogue",
    blocked: "DLSS 1, cannot swap",
  };

  function selected(group: DllGroup): LibraryEntry | undefined {
    const suggestsLatest = group.status === "outdated" && !crossesGenerations(group);
    const installed = suggestsLatest ? group.latest?.sha : group.files[0]?.sha;
    const sha = chosen[group.fileName] ?? installed;
    return group.versions.find((entry) => entry.sha === sha) ?? group.latest;
  }

  const isInstalled = (group: DllGroup, entry: LibraryEntry | undefined) =>
    group.files.every((file) => file.sha === entry?.sha);

  function versionOptions(group: DllGroup): SelectOption[] {
    return group.versions.map((entry) => {
      const base = { value: entry.sha, label: entry.version, detail: entry.downloaded ? "On disk" : formatSize(entry.size) };
      if (isInstalled(group, entry)) return { ...base, tag: "Installed", tone: "good" };
      if (entry.sha === group.latest?.sha) return { ...base, tag: "Latest", tone: "accent" };
      return entry.imported ? { ...base, tag: "Imported" } : base;
    });
  }

  function acceptRisk(): Promise<boolean> {
    if (!game.antiCheat) return Promise.resolve(true);
    return confirmDialog(
      `${game.name} uses anti-cheat`,
      `${game.antiCheat} may treat a replaced DLL as tampering. The game could refuse to start, and an online ban is possible. Only continue if you accept that risk.`,
      "Swap anyway",
    );
  }

  async function swap(changes: { group: DllGroup; entry: LibraryEntry }[]) {
    if (working || !(await acceptRisk())) return;
    let count = 0;
    for (const { group, entry } of changes) {
      working = group.fileName;
      if (!(await download(entry))) break;
      const dlls = await attempt(() => api.swapDll(game.id, group.fileName, entry.sha, true));
      if (!dlls) break;
      app.dlls[game.id] = dlls;
      delete chosen[group.fileName];
      finished = group.fileName;
      count++;
    }
    working = null;
    if (count) toast(count === 1 ? "DLL swapped. The original is saved" : `${count} DLLs swapped. The originals are saved`);
  }

  async function restore(group: DllGroup) {
    working = group.fileName;
    const dlls = await attempt(() => api.restoreDll(game.id, group.fileName));
    if (dlls) {
      app.dlls[game.id] = dlls;
      delete chosen[group.fileName];
      toast("Original DLL restored");
    }
    working = null;
  }
</script>

{#if !app.dllsLoaded}
  <p class="empty">Checking the game files</p>
{:else if !groups.length}
  <p class="panel empty">This game does not ship any DLSS, FSR or XeSS files that can be swapped.</p>
{:else}
  {#if game.antiCheat}
    <p class="notice"><Icon name="shield" size={20} />{game.name} uses {game.antiCheat}. Swapping DLLs in online games can get an account banned.</p>
  {/if}
  {#if needsModels}<NeuralPanel {game} />{/if}
  <div class="panel">
    {#each groups as group, index (group.fileName)}
      {const entry = $derived(selected(group))}
      {const progress = $derived(entry ? app.downloads[entry.sha] : undefined)}
      <div class="dll rise" style:--i={index}>
        <span class="vendor {group.vendor}"><BrandIcon name={group.vendor} size={22} /></span>
        <div class="about">
          <strong>{group.label}</strong>
          <span title={group.files.map((file) => file.relative).join("\n")}>
            {[...new Set(group.files.map(describeVersion))].join(", ")}
            {#if group.files.length > 1}in {group.files.length} places{/if}
            {#if group.swapped}, was {group.files.find((file) => file.swapped)?.originalVersion ?? "unknown"}{/if}
          </span>
        </div>
        {#key group.status}<span class="status {group.status}" in:arrive={{ y: 6 }}>{statusText[group.status]}</span>{/key}
        <Select
          label={`Version of ${group.label}`}
          value={entry?.sha}
          options={versionOptions(group)}
          disabled={!!working || group.status === "blocked"}
          onchange={(sha) => (chosen[group.fileName] = sha)}
        />
        <div class="buttons">
          {#if group.swapped}
            <button class="button square" title="Restore original" aria-label={`Restore original ${group.label}`} disabled={!!working} onclick={() => restore(group)}>
              <Icon name="undo" size={17} />
            </button>
          {/if}
          <button
            class={["button swap", { working: working === group.fileName && progress === undefined, finished: finished === group.fileName }]}
            style:--progress={progress ?? 0}
            disabled={!!working || !entry || group.status === "blocked" || isInstalled(group, entry)}
            onclick={() => entry && swap([{ group, entry }])}
          >
            {#if finished === group.fileName && isInstalled(group, entry)}<span class="tick"><Icon name="check" size={14} /></span>{/if}
            <span class="label">{#if progress !== undefined}{Math.round(progress * 100)}%
            {:else if working === group.fileName}Working
            {:else if isInstalled(group, entry)}Installed
            {:else}Swap{/if}</span>
          </button>
        </div>
      </div>
      {const choice = $derived(models?.choices.find((item) => item.fileName === group.fileName))}
      {#if choice}
        {const hint = $derived(modelHint(group, choice))}
        <div class="model">
          <div class="about">
            <strong>AI model</strong>
            <span class={{ warn: hint.warn }}>{hint.text}</span>
          </div>
          <Select
            label={`AI model for ${group.label}`}
            value={toValue(choice)}
            options={modelOptions(group, choice)}
            listWidth={350}
            disabled={choosing || !!working}
            onchange={(value) => chooseModel(group, value)}
          />
        </div>
      {/if}
      {#if crossesGenerations(group) && group.status === "outdated"}
        <p class="hint note">This game was built for an older Frame Generation. Version 310 may not start, so the update button below skips it.</p>
      {/if}
    {/each}
  </div>
  <div class="footer">
    <p class="hint">Files come from the official NVIDIA, AMD and Intel repositories and are signature checked. If a game will not start, restore the original.
      {#if models}AI models are set in the NVIDIA driver for {exeName}, so they change no game files.
      {:else if modelsError}AI models cannot be chosen: {modelsError.replace("NEEDS_ADMIN: ", "")}.{/if}</p>
    <button
      class="button primary"
      disabled={!!working || !updatable.length}
      onclick={() => swap(updatable.flatMap((group) => (group.latest ? [{ group, entry: group.latest }] : [])))}
    >
      {updatable.length ? `Update ${updatable.length} ${updatable.length === 1 ? "file" : "files"}` : "Nothing to update"}
    </button>
  </div>
{/if}

<style>
  .notice { display: flex; align-items: center; gap: 11px; margin-bottom: 14px; padding: 12px 16px; border-radius: var(--radius); background: rgb(255 191 94 / 0.1); color: var(--warn); }
  .panel { padding: 4px 20px; }
  .panel.empty { padding: 60px 20px; }
  .dll { display: grid; grid-template-columns: 26px minmax(0, 1fr) 132px 210px 136px; align-items: center; gap: 16px; padding: 14px 0; }
  .dll:not(:first-child) { border-top: 1px solid var(--line); }
  .model { display: grid; grid-template-columns: minmax(0, 1fr) 210px; align-items: center; gap: 16px; padding: 0 152px 14px 42px; margin-top: -2px; }
  .model strong { font-size: 14px; color: var(--soft); }
  .about .warn { color: var(--warn); }
  .vendor.nvidia { color: #7cbd1e; }
  .vendor.amd { color: #f0584e; }
  .vendor.intel { color: #4aa8ee; }
  .vendor { display: grid; }
  .about { display: grid; gap: 2px; }
  .about strong { font-weight: 500; }
  .about span { color: var(--muted); font-size: 13.5px; font-variant-numeric: tabular-nums; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .status { font-size: 13.5px; color: var(--muted); }
  .status.latest { color: var(--good); }
  .status.outdated { color: var(--warn); }
  .buttons { display: flex; justify-content: flex-end; gap: 8px; }
  .swap { width: 92px; padding: 0; gap: 5px; position: relative; overflow: hidden; }
  .swap::before { content: ""; position: absolute; inset: 0; background: var(--accent); opacity: 0.75; transform-origin: left; transform: scaleX(var(--progress)); transition: transform var(--base) linear; }
  .label { position: relative; font-variant-numeric: tabular-nums; }
  .swap.working::after { content: ""; position: absolute; inset: 0; background: linear-gradient(100deg, transparent 25%, rgb(255 255 255 / 0.25) 50%, transparent 75%); animation: sweep 1.1s var(--ease-move) infinite; }
  .swap.finished { opacity: 1; color: var(--good); }
  .tick { display: grid; animation: tick var(--slow) var(--ease-spring); }
  @keyframes tick { from { opacity: 0; scale: 0.4; } }
  :global([data-motion="reduced"]) .working::after, :global([data-motion="reduced"]) .tick { animation: none; }
  .note { padding: 0 0 14px 42px; margin-top: -4px; }
  .footer { display: flex; align-items: center; justify-content: space-between; gap: 24px; margin-top: 14px; }
</style>
