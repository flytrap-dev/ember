<script lang="ts">
  import { untrack } from "svelte";
  import { api } from "../lib/api";
  import { attempt, toast } from "../lib/state.svelte";
  import { glide } from "../lib/motion.svelte";
  import type { Game, QualityReport } from "../lib/types";
  import Icon from "./Icon.svelte";

  let { game }: { game: Game } = $props();

  let report = $state<QualityReport>();
  let draft = $state<Record<string, string>>({});
  let busy = $state(false);

  const changed = $derived(
    report?.settings.filter((item) => draft[item.key] !== undefined && draft[item.key] !== item.value) ?? [],
  );
  const activePreset = $derived(
    report?.presets.find((preset) => Object.entries(preset.values).every(([key, value]) => draft[key] === value)),
  );

  function show(next: QualityReport | undefined) {
    if (!next) return;
    report = next;
    draft = Object.fromEntries(
      next.settings.flatMap((item) => (item.value === null ? [] : [[item.key, item.value]])),
    );
  }

  async function run(work: () => Promise<QualityReport>, message: string) {
    busy = true;
    const next = await attempt(work);
    show(next);
    if (next) toast(message);
    busy = false;
  }

  const apply = () =>
    run(
      () => api.applyQuality(game.id, Object.fromEntries(changed.map((item) => [item.key, draft[item.key] ?? ""]))),
      "Settings written. They load the next time the game starts",
    );

  untrack(() => void attempt(() => api.quality(game.id)).then(show));
</script>

{#if report && !report.supported}
  <p class="panel empty">{report.reason}</p>
{:else if report}
  <div class="presets" role="group" aria-label="Quality presets">
    {#each report.presets as preset, level (preset.id)}
      <button class="rise" style:--i={level} aria-pressed={activePreset?.id === preset.id} onclick={() => (draft = { ...draft, ...preset.values })}>
        <span class="bars" aria-hidden="true">{#each [0, 1, 2, 3] as bar (bar)}<i class={{ on: bar <= level }}></i>{/each}</span>
        <strong>{preset.name}</strong>
        <span>{preset.description}</span>
      </button>
    {/each}
  </div>
  <div class="panel list">
    {#each report.settings as item (item.key)}
      {const isListed = $derived(item.options.some((option) => option.value === draft[item.key]))}
      <div class="setting">
        <span>{item.label}</span>
        <div class="segments" role="group" aria-label={item.label} {@attach glide}>
          {#if !isListed}
            <em>{draft[item.key] === undefined ? "Game default" : `Custom (${Number(draft[item.key]) || draft[item.key]})`}</em>
          {/if}
          {#each item.options as option (option.value)}
            <button data-active={draft[item.key] === option.value} aria-pressed={draft[item.key] === option.value} onclick={() => (draft[item.key] = option.value)}>{option.label}</button>
          {/each}
        </div>
      </div>
    {/each}
  </div>
  <div class="footer">
    <p class="hint" title={report.path}>Ember edits the game's own settings file and keeps a copy of the original.</p>
    {#if report.hasBackup}
      <button class="button" disabled={busy} onclick={() => run(() => api.restoreQuality(game.id), "Original settings restored")}>
        <Icon name="undo" size={16} />Restore original
      </button>
    {/if}
    <button class="button primary" disabled={busy || !changed.length} onclick={apply}>
      {changed.length ? `Apply ${changed.length} ${changed.length === 1 ? "change" : "changes"}` : "No changes"}
    </button>
  </div>
{/if}

<style>
  .presets { display: grid; grid-template-columns: repeat(4, 1fr); gap: 12px; margin-bottom: 14px; }
  .presets button { display: grid; gap: 5px; padding: 16px; text-align: left; border: 1px solid var(--line); border-radius: var(--radius); background: rgb(18 22 28 / 0.72); transition: border-color var(--base), background var(--base), scale var(--base) var(--ease-spring); }
  .presets button:active { scale: var(--pressed); }
  .presets button:hover { border-color: var(--line-strong); }
  .presets [aria-pressed="true"], .presets [aria-pressed="true"]:hover { border-color: var(--accent); background: rgb(255 106 43 / 0.1); }
  .presets strong { font-size: 16px; font-weight: 500; }
  .presets span:last-child { color: var(--muted); font-size: 13.5px; }
  .bars { display: flex; align-items: end; gap: 3px; height: 20px; margin-bottom: 4px; }
  .bars i { width: 5px; border-radius: 2px; background: var(--raised); transform-origin: bottom; }
  .presets [aria-pressed="true"] .on { animation: grow var(--slow) var(--ease-spring) backwards; }
  .bars i:nth-child(2) { animation-delay: var(--stagger) !important; }
  .bars i:nth-child(3) { animation-delay: calc(var(--stagger) * 2) !important; }
  .bars i:nth-child(4) { animation-delay: calc(var(--stagger) * 3) !important; }
  :global([data-motion="reduced"]) .bars i { animation: none !important; }
  @keyframes grow { from { transform: scaleY(0.2); } }
  .bars i:nth-child(1) { height: 8px; }
  .bars i:nth-child(2) { height: 12px; }
  .bars i:nth-child(3) { height: 16px; }
  .bars i:nth-child(4) { height: 20px; }
  .bars .on { background: var(--accent); }
  .list { padding: 6px 20px; }
  .setting { display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 9px 0; }
  .setting + .setting { border-top: 1px solid var(--line); }
  .segments { position: relative; display: flex; align-items: center; gap: 2px; }
  .segments button { padding: 6px 13px; border-radius: 7px; color: var(--muted); font-size: 13.5px; position: relative; transition: color var(--base), background var(--quick); }
  .segments > :global(.glider) { background: #fff; border-radius: 7px; }
  .segments button:hover { color: #fff; background: rgb(255 255 255 / 0.06); }
  .segments [aria-pressed="true"], .segments [aria-pressed="true"]:hover { background: none; color: #14171b; }
  em { font-style: normal; font-size: 13px; color: var(--warn); margin-right: 8px; }
  .footer { display: flex; align-items: center; gap: 10px; margin-top: 14px; }
  .footer p { margin-right: auto; }
</style>
