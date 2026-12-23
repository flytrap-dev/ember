<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import { untrack } from "svelte";
  import { storeNames } from "../lib/format";
  import { optionsFor, saveOptions, toast } from "../lib/state.svelte";
  import { arrive, leave } from "../lib/motion.svelte";
  import type { Game } from "../lib/types";
  import Icon from "./Icon.svelte";

  let { game }: { game: Game } = $props();

  const suggestions: Record<Game["engine"], { arg: string; meaning: string }[]> = {
    unreal: [
      { arg: "-dx12", meaning: "Use DirectX 12" },
      { arg: "-dx11", meaning: "Use DirectX 11" },
      { arg: "-windowed", meaning: "Start in a window" },
      { arg: "-nosplash", meaning: "Skip the splash image" },
    ],
    source2: [
      { arg: "-novid", meaning: "Skip the intro video" },
      { arg: "-high", meaning: "Raise process priority" },
      { arg: "-console", meaning: "Enable the console" },
      { arg: "+fps_max 0", meaning: "Remove the frame cap" },
    ],
    unity: [
      { arg: "-force-d3d11", meaning: "Use DirectX 11" },
      { arg: "-force-d3d12", meaning: "Use DirectX 12" },
      { arg: "-screen-fullscreen 0", meaning: "Start in a window" },
    ],
    other: [],
  };

  const saved = untrack(() => optionsFor(game.id));
  let args = $state(saved.args);
  let mode = $state(saved.mode);
  let exe = $state(saved.exe);
  let env = $state(saved.env.map((item) => ({ ...item })));

  const alwaysDirect = $derived(["gog", "ea", "rockstar", "manual"].includes(game.store));
  const canGoDirect = $derived(!alwaysDirect && game.store !== "riot");
  const direct = $derived(alwaysDirect || mode === "direct");
  const acceptsArgs = $derived(direct || game.storeAcceptsArgs);

  const words = (value: string) => ` ${value.trim().replace(/\s+/g, " ")} `;
  const has = (arg: string) => words(args).includes(` ${arg} `);

  function toggle(arg: string) {
    args = has(arg) ? words(args).replace(` ${arg} `, " ").trim() : `${args.trim()} ${arg}`.trim();
  }

  async function chooseExe() {
    const chosen = await open({
      defaultPath: exe ?? game.installDir,
      filters: [{ name: "Executable", extensions: ["exe"] }],
    });
    if (typeof chosen === "string") exe = chosen;
  }

  async function save() {
    await saveOptions(game.id, {
      args: args.trim(),
      mode,
      exe,
      env: env.filter((item) => item.name.trim()),
    });
    toast("Launch options saved");
  }
</script>

<div class="stack">
  {#if canGoDirect}
    <section class="panel">
      <h3>Start through</h3>
      <div class="modes" role="radiogroup" aria-label="Start through">
        <button role="radio" aria-checked={mode === "store"} onclick={() => (mode = "store")}>
          <strong>{storeNames[game.store]}</strong>
          <span>Overlay, cloud saves and online play work normally</span>
        </button>
        <button role="radio" aria-checked={mode === "direct"} onclick={() => (mode = "direct")}>
          <strong>Game file directly</strong>
          <span>Allows arguments and variables the store does not pass on</span>
        </button>
      </div>
      {#if direct && game.antiCheat}
        <p class="hint warn">{game.name} uses {game.antiCheat}. Online play usually fails unless the store starts it.</p>
      {/if}
    </section>
  {/if}

  <section class="panel">
    <h3><label for="args">Arguments</label></h3>
    <input id="args" class="input mono" bind:value={args} disabled={!acceptsArgs} placeholder="-example value" spellcheck="false" />
    {#if !acceptsArgs}
      <p class="hint">
        {storeNames[game.store]} does not accept arguments from other launchers.
        {canGoDirect ? "Choose “Game file directly” to use them." : ""}
      </p>
    {:else if suggestions[game.engine].length}
      <div class="chips">
        {#each suggestions[game.engine] as item (item.arg)}
          <button aria-pressed={has(item.arg)} title={item.meaning} onclick={() => toggle(item.arg)}>
            <code>{item.arg}</code>{item.meaning}
          </button>
        {/each}
      </div>
    {/if}
  </section>

  {#if direct}
    <section class="panel" in:arrive={{ y: -10 }} out:leave>
      <h3>Executable</h3>
      <div class="line">
        <code class="path">{exe ?? game.exe ?? "None found"}</code>
        {#if exe}<button class="button" onclick={() => (exe = null)}>Use default</button>{/if}
        <button class="button" onclick={chooseExe}><Icon name="folder" size={16} />Choose</button>
      </div>
    </section>
    <section class="panel">
      <h3>Environment variables</h3>
      {#each env as item, index (index)}
        <div class="line">
          <input class="input mono" bind:value={item.name} placeholder="NAME" aria-label="Variable name" spellcheck="false" />
          <input class="input mono" bind:value={item.value} placeholder="value" aria-label="Variable value" spellcheck="false" />
          <button class="button square" aria-label="Remove variable" onclick={() => env.splice(index, 1)}><Icon name="close" size={15} /></button>
        </div>
      {/each}
      <button class="button" onclick={() => env.push({ name: "", value: "" })}><Icon name="plus" size={15} />Add variable</button>
    </section>
  {/if}

  <button class="button primary save" onclick={save}>Save launch options</button>
</div>

<style>
  .stack { display: grid; gap: 14px; }
  section { padding: 18px 20px; display: grid; gap: 13px; justify-items: start; }
  .modes { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; width: 100%; }
  .modes button { display: grid; gap: 4px; padding: 14px 16px; text-align: left; border: 1px solid var(--line); border-radius: 10px; transition: border-color var(--base), background var(--base), scale var(--base) var(--ease-spring); }
  .modes button:active, .chips button:active { scale: var(--pressed); }
  .modes button:hover { border-color: var(--line-strong); }
  .modes [aria-checked="true"], .modes [aria-checked="true"]:hover { border-color: var(--accent); background: rgb(255 106 43 / 0.08); }
  .modes strong { font-weight: 500; }
  .modes span { color: var(--muted); font-size: 13.5px; }
  .warn { color: var(--warn); }
  .mono, code { font-family: "Cascadia Mono", Consolas, monospace; font-size: 13px; }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; }
  .chips button { display: flex; gap: 9px; align-items: baseline; padding: 7px 12px; border-radius: 9px; border: 1px solid var(--line); color: var(--muted); font-size: 13px; transition: border-color var(--base), background var(--base), scale var(--base) var(--ease-spring); }
  .chips code { color: var(--text); }
  .chips button:hover { border-color: var(--line-strong); }
  .chips [aria-pressed="true"] { border-color: var(--accent); background: rgb(255 106 43 / 0.1); }
  .line { display: flex; align-items: center; gap: 10px; width: 100%; }
  .path { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--soft); }
  .save { justify-self: start; height: 40px; }
</style>
