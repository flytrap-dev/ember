<script lang="ts">
  import { app } from "../lib/state.svelte";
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
    aria-current={isActive(item.page) ? "page" : undefined}
    onclick={() => (app.route = { page: item.page })}
  >
    <Icon name={item.icon} size={19} />
    {item.label}
  </button>
{/snippet}

<aside>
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
    {@render link(settings)}
    <button class="add" onclick={() => (app.addingGame = true)}>
      <span>Add a game<br />manually</span>
      <Icon name="plus" size={17} />
    </button>
  </div>
</aside>

<style>
  aside { display: flex; flex-direction: column; padding: 0 0 26px; min-height: 0; }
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
    transition: color 0.15s;
  }
  .link:hover { color: #fff; }
  .link.active { color: var(--accent); font-weight: 500; }
  .link.active::before {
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
  .bottom { margin-top: auto; display: grid; gap: 22px; }
  .add {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin: 0 16px 0 24px;
    padding: 16px;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: rgb(255 255 255 / 0.025);
    font-size: 13.5px;
    line-height: 1.35;
    text-align: left;
    color: var(--soft);
  }
  .add:hover { color: #fff; border-color: var(--line-strong); background: rgb(255 255 255 / 0.05); }
</style>
