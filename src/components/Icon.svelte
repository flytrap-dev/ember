<script lang="ts" module>
  import house from "@phosphor-icons/core/assets/duotone/house-duotone.svg?raw";
  import library from "@phosphor-icons/core/assets/duotone/squares-four-duotone.svg?raw";
  import upscalers from "@phosphor-icons/core/assets/duotone/swap-duotone.svg?raw";
  import settings from "@phosphor-icons/core/assets/duotone/gear-six-duotone.svg?raw";
  import controller from "@phosphor-icons/core/assets/duotone/game-controller-duotone.svg?raw";
  import image from "@phosphor-icons/core/assets/duotone/image-duotone.svg?raw";
  import sliders from "@phosphor-icons/core/assets/duotone/sliders-horizontal-duotone.svg?raw";
  import terminal from "@phosphor-icons/core/assets/duotone/terminal-window-duotone.svg?raw";
  import shield from "@phosphor-icons/core/assets/duotone/shield-warning-duotone.svg?raw";
  import search from "@phosphor-icons/core/assets/regular/magnifying-glass.svg?raw";
  import plus from "@phosphor-icons/core/assets/regular/plus.svg?raw";
  import refresh from "@phosphor-icons/core/assets/regular/arrows-clockwise.svg?raw";
  import back from "@phosphor-icons/core/assets/regular/arrow-left.svg?raw";
  import undo from "@phosphor-icons/core/assets/regular/arrow-counter-clockwise.svg?raw";
  import folder from "@phosphor-icons/core/assets/regular/folder-open.svg?raw";
  import download from "@phosphor-icons/core/assets/regular/download-simple.svg?raw";
  import upload from "@phosphor-icons/core/assets/regular/upload-simple.svg?raw";
  import trash from "@phosphor-icons/core/assets/regular/trash.svg?raw";
  import check from "@phosphor-icons/core/assets/bold/check-bold.svg?raw";
  import close from "@phosphor-icons/core/assets/regular/x.svg?raw";
  import minimize from "@phosphor-icons/core/assets/regular/minus.svg?raw";
  import maximize from "@phosphor-icons/core/assets/regular/square.svg?raw";
  import hide from "@phosphor-icons/core/assets/regular/eye-slash.svg?raw";
  import show from "@phosphor-icons/core/assets/regular/eye.svg?raw";
  import play from "@phosphor-icons/core/assets/fill/play-fill.svg?raw";
  import star from "@phosphor-icons/core/assets/regular/star.svg?raw";
  import starred from "@phosphor-icons/core/assets/fill/star-fill.svg?raw";

  const icons = {
    house, library, upscalers, settings, controller, image, sliders, terminal, shield, search, plus,
    refresh, back, undo, folder, download, upload, trash, check, close, minimize, maximize, hide, show,
    play, star, starred,
  };
  export type IconName = keyof typeof icons;
</script>

<script lang="ts">
  let { name, size = 18 }: { name: IconName; size?: number } = $props();
</script>

<span class="icon" style:--size="{size}px" aria-hidden="true">{@html icons[name]}</span>
