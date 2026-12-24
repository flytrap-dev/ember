<script lang="ts">
  import { app } from "../lib/state.svelte";
  import { arrive, glide } from "../lib/motion.svelte";
  import { updates } from "../lib/updates.svelte";
  import type { Route } from "../lib/types";
  import Icon, { type IconName } from "./Icon.svelte";

  type Page = Exclude<Route["page"], "game">;
  interface Link {
    page: Page;
    label: string;
    icon: IconName;
  }

  const main: Link[] = [
    { page: "home", label: "Home", icon: "house" },
    { page: "library", label: "Library", icon: "library" },
    { page: "upscalers", label: "DLSS swapper", icon: "upscalers" },
  ];
  const settings: Link = { page: "settings", label: "Settings", icon: "settings" };

  const isActive = (page: Page) =>
    app.route.page === page || (page === "library" && app.route.page === "game");
</script>

{#snippet link(item: Link)}
  <button
    class={["link", { active: isActive(item.page) }]}
    data-active={isActive(item.page)}
    aria-current={isActive(item.page) ? "page" : undefined}
    onclick={() => (app.route = { page: item.page })}
  >
    <Icon name={item.icon} size={19} />
    {item.label}
  </button>
{/snippet}

<aside {@attach glide}>
  <div class="brand" data-tauri-drag-region>
    <svg viewBox="0 0 64 64" width="26" height="26" aria-hidden="true">
      <path d="M34 4c2 10 16 16 16 32 0 11-8 20-18 20S13 48 13 37c0-8 4-13 8-17 1 5 2 8 6 9-1-10 1-18 7-25z" fill="var(--accent)" />
      <path d="M28 29v17l15-8.5z" fill="#12161c" />
    </svg>
    Ember
  </div>
  <nav aria-label="Main">
    {#each main as item (item.page)}{@render link(item)}{/each}
  </nav>
  <div class="bottom">
    {#if updates.status === "available"}
      <button class="link update" in:arrive onclick={() => (app.route = { page: "settings" })}>
        <Icon name="download" size={19} />
        Update to {updates.version}
      </button>
    {/if}
    <button class="link add" onclick={() => (app.addingGame = true)}>
      <span class="plus"><Icon name="plus" size={13} /></span>
      Add a game
    </button>
    {@render link(settings)}
  </div>
</aside>

<style>
  aside { position: relative; display: flex; flex-direction: column; padding: 0 0 26px; min-height: 0; }
  .brand {
    display: flex;
    align-items: center;
    gap: 9px;
    height: 88px;
    padding-left: 24px;
    font-size: 20px;
    font-weight: 600;
  }
  .brand svg { pointer-events: none; }
  nav { display: grid; gap: 4px; margin-top: 8px; }
  .link {
    position: relative;
    display: flex;
    align-items: center;
    gap: 13px;
    height: 40px;
    padding-left: 30px;
    width: 100%;
    font-size: 15px;
    color: var(--soft);
    transition: color var(--base);
  }
  .link:hover { color: #fff; }
  .link.active { color: var(--accent); font-weight: 500; }
  .link :global(.icon) { transition: scale var(--base) var(--ease-spring); }
  .link:active :global(.icon) { scale: var(--pressed); }
  aside > :global(.glider)::before {
    content: "";
    position: absolute;
    left: 0;
    top: 10px;
    bottom: 10px;
    width: 4px;
    border-radius: 0 3px 3px 0;
    background: var(--accent);
    box-shadow: 0 0 18px 2px rgb(255 106 43 / 0.55);
  }
  .update, .update:hover { color: var(--accent-bright); font-weight: 500; }
  .bottom { margin-top: auto; display: grid; gap: 4px; }
  .plus { width: 22px; height: 22px; margin: 0 -1.5px; border-radius: 7px; display: grid; place-items: center; background: rgb(255 106 43 / 0.17); color: var(--accent-bright); transition: background var(--base), color var(--base), scale var(--base) var(--ease-spring); }
  .plus :global(.icon) { transition: rotate var(--base) var(--ease-spring); }
  .add:hover .plus { background: var(--accent); color: #1b0a02; }
  .add:active .plus { scale: 0.88; }
  :global([data-motion="full"]) .add:hover .plus :global(.icon) { rotate: 90deg; }
</style>
