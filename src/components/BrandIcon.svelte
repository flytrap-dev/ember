<script lang="ts" module>
  import {
    siAmd, siBattledotnet, siEa, siEpicgames, siGogdotcom, siIntel, siNvidia, siRiotgames,
    siRockstargames, siSteam, siUbisoft,
  } from "simple-icons";
  import windows from "@phosphor-icons/core/assets/fill/windows-logo-fill.svg?raw";
  import controller from "@phosphor-icons/core/assets/fill/game-controller-fill.svg?raw";
  import type { Store, Vendor } from "../lib/types";

  const brands: Record<Store | Vendor, string> = {
    steam: siSteam.svg,
    epic: siEpicgames.svg,
    gog: siGogdotcom.svg,
    ubisoft: siUbisoft.svg,
    ea: siEa.svg,
    riot: siRiotgames.svg,
    battlenet: siBattledotnet.svg,
    rockstar: siRockstargames.svg,
    nvidia: siNvidia.svg,
    amd: siAmd.svg,
    intel: siIntel.svg,
    xbox: windows,
    manual: controller,
  };
</script>

<script lang="ts">
  let { name, size = 16 }: { name: Store | Vendor; size?: number } = $props();
</script>

<span class="icon" style:--size="{size}px" aria-hidden="true">{@html brands[name]}</span>
