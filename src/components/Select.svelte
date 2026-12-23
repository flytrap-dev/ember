<script lang="ts" module>
  export interface SelectOption {
    value: string;
    label: string;
    detail?: string;
    tag?: string;
    tone?: "good" | "accent" | "plain";
    disabled?: boolean;
  }
</script>

<script lang="ts">
  import caret from "@phosphor-icons/core/assets/bold/caret-down-bold.svg?raw";
  import Icon from "./Icon.svelte";

  interface Props {
    label: string;
    value: string | undefined;
    options: SelectOption[];
    disabled?: boolean;
    listWidth?: number;
    onchange: (value: string) => void;
  }

  let { label, value, options, disabled = false, listWidth = 268, onchange }: Props = $props();

  const GAP = 6;
  const EDGE = 12;
  const MAX_HEIGHT = 316;
  const COMFORTABLE_HEIGHT = 200;
  const ROW_HEIGHT = 40;
  const id = $props.id();

  let trigger: HTMLButtonElement;
  let panel: HTMLDivElement;
  let expanded = $state(false);
  let active = $state(0);

  const current = $derived(options.find((option) => option.value === value));

  function place() {
    const box = trigger.getBoundingClientRect();
    const wanted = Math.min(options.length * ROW_HEIGHT + 14, MAX_HEIGHT);
    const below = window.innerHeight - box.bottom - GAP - EDGE;
    const above = box.top - GAP - EDGE;
    const opensUp = below < Math.min(wanted, COMFORTABLE_HEIGHT) && above > below;
    const height = Math.min(wanted, opensUp ? above : below);
    const width = Math.max(box.width, listWidth);
    panel.dataset.side = opensUp ? "top" : "bottom";
    panel.style.maxHeight = `${height}px`;
    panel.style.width = `${width}px`;
    panel.style.left = `${box.right - width}px`;
    panel.style.top = opensUp ? `${box.top - GAP - height}px` : `${box.bottom + GAP}px`;
  }

  function onBeforeToggle(event: ToggleEvent) {
    expanded = event.newState === "open";
    if (!expanded) return;
    active = Math.max(0, options.findIndex((option) => option.value === value));
    place();
  }

  function reveal() {
    panel.querySelector(`[data-index="${active}"]`)?.scrollIntoView({ block: "nearest" });
  }

  function choose(option: SelectOption | undefined) {
    if (option?.disabled) return;
    panel.hidePopover();
    trigger.focus();
    if (option && option.value !== value) onchange(option.value);
  }

  function onKey(event: KeyboardEvent) {
    const steps: Record<string, number> = {
      ArrowDown: active + 1,
      ArrowUp: active - 1,
      Home: 0,
      End: options.length - 1,
    };
    const next = steps[event.key];
    if (next !== undefined) {
      event.preventDefault();
      if (!expanded) panel.showPopover();
      else active = Math.min(options.length - 1, Math.max(0, next));
      requestAnimationFrame(reveal);
    } else if (expanded && (event.key === "Enter" || event.key === " ")) {
      event.preventDefault();
      choose(options[active]);
    } else if (expanded && event.key === "Tab") {
      panel.hidePopover();
    }
  }

  function closeOnScroll(event: Event) {
    if (expanded && event.target !== panel) panel.hidePopover();
  }
</script>

<svelte:window onscrollcapture={closeOnScroll} onresize={() => expanded && panel.hidePopover()} />

<button
  bind:this={trigger}
  class="trigger"
  type="button"
  role="combobox"
  aria-label={label}
  aria-expanded={expanded}
  aria-controls="{id}-list"
  aria-activedescendant={expanded ? `${id}-${active}` : undefined}
  popovertarget="{id}-list"
  {disabled}
  onkeydown={onKey}
>
  <span class="value">{current?.label ?? "Choose"}</span>
  {#if current?.tag}<span class="tag {current.tone ?? 'plain'}">{current.tag}</span>{/if}
  <span class="icon caret" style:--size="12px" aria-hidden="true">{@html caret}</span>
</button>

<div
  bind:this={panel}
  id="{id}-list"
  class="list"
  role="listbox"
  aria-label={label}
  popover="auto"
  onbeforetoggle={onBeforeToggle}
  ontoggle={reveal}
>
  {#each options as option, index (option.value)}
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <div
      id="{id}-{index}"
      class={["option", { active: index === active, unavailable: option.disabled }]}
      role="option"
      tabindex="-1"
      data-index={index}
      aria-selected={option.value === value}
      aria-disabled={option.disabled}
      onclick={() => choose(option)}
      onpointermove={() => (active = index)}
    >
      <span class="check">{#if option.value === value}<Icon name="check" size={13} />{/if}</span>
      <span class="name">{option.label}</span>
      {#if option.tag}<span class="tag {option.tone ?? 'plain'}">{option.tag}</span>{/if}
      <span class="detail">{option.detail ?? ""}</span>
    </div>
  {/each}
</div>

<style>
  .trigger {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    height: 38px;
    padding: 0 12px 0 14px;
    border-radius: 9px;
    background: rgb(255 255 255 / 0.07);
    font-variant-numeric: tabular-nums;
    transition: background var(--quick), box-shadow var(--quick);
  }
  .trigger:hover:not(:disabled) { background: rgb(255 255 255 / 0.12); }
  .trigger[aria-expanded="true"] { background: rgb(255 255 255 / 0.12); box-shadow: 0 0 0 1.5px var(--accent); }
  .trigger:disabled { opacity: 0.45; }
  .value { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .caret { margin-left: auto; color: var(--muted); transition: rotate var(--base) var(--ease-out); }
  [aria-expanded="true"] .caret { rotate: 180deg; }
  .list {
    position: fixed;
    inset: auto;
    margin: 0;
    padding: 6px;
    overflow-y: auto;
    border: 1px solid var(--line-strong);
    border-radius: 12px;
    background: #1d232b;
    color: var(--text);
    box-shadow: 0 18px 44px rgb(0 0 0 / 0.55);
    opacity: 0;
    translate: 0 calc(var(--travel) / -2);
    transition: opacity 0.1s, translate 0.1s, display 0.1s allow-discrete, overlay 0.1s allow-discrete;
  }
  .list:global([data-side="top"]) { translate: 0 calc(var(--travel) / 2); }
  .list:popover-open {
    opacity: 1;
    translate: 0 0;
    transition: opacity var(--quick), translate var(--base) var(--ease-out), display 0.1s allow-discrete, overlay 0.1s allow-discrete;
  }
  @starting-style {
    .list:popover-open { opacity: 0; translate: 0 calc(var(--travel) / -2); }
    .list:popover-open:global([data-side="top"]) { translate: 0 calc(var(--travel) / 2); }
  }
  .option { display: flex; align-items: center; gap: 9px; height: 40px; padding: 0 11px 0 8px; border-radius: 8px; cursor: pointer; font-variant-numeric: tabular-nums; }
  .option.active { background: rgb(255 255 255 / 0.09); }
  .option.unavailable { cursor: default; }
  .option.unavailable .name, .option.unavailable .tag { opacity: 0.45; }
  .check { width: 15px; display: grid; place-items: center; color: var(--accent); }
  .detail { margin-left: auto; color: var(--muted); font-size: 13px; }
  .tag { padding: 2px 7px; border-radius: 6px; font-size: 12px; white-space: nowrap; background: rgb(255 255 255 / 0.1); color: var(--soft); }
  .tag.good { background: rgb(98 211 154 / 0.15); color: var(--good); }
  .tag.accent { background: rgb(255 106 43 / 0.17); color: var(--accent-bright); }
</style>
