import type { SelectOption } from "../components/Select.svelte";
import type { ModelChoice } from "./types";
import { compareVersions, type DllGroup } from "./upscalers";

interface Model {
  preset: number;
  tag: string;
  use: string;
  since: string;
}

const NEWEST_PRESET = 0xffffff;
const DEFAULT_VALUE = "default";

const MODELS: Record<string, Model[]> = {
  "nvngx_dlss.dll": [
    { preset: 13, tag: "DLSS 4.5", use: "Performance", since: "310.5.0" },
    { preset: 12, tag: "DLSS 4.5", use: "Ultra Performance", since: "310.5.0" },
    { preset: 11, tag: "DLSS 4", use: "Quality, Balanced", since: "310.2.1" },
    { preset: 10, tag: "DLSS 4", use: "Less ghosting", since: "310.1.0" },
  ],
  "nvngx_dlssd.dll": [
    { preset: 6, tag: "Newest", use: "NVIDIA's default", since: "310.9.1" },
    { preset: 5, tag: "DLSS 4", use: "Depth of field", since: "310.2.1" },
    { preset: 4, tag: "DLSS 4", use: "First version", since: "310.1.0" },
  ],
};

export const hasModels = (group: DllGroup) => group.fileName in MODELS;

export function presetName(preset: number): string {
  return preset === NEWEST_PRESET ? "Newest" : `Preset ${String.fromCharCode(64 + preset)}`;
}

function supports(group: DllGroup, model: Model): boolean {
  return group.files.every((file) => !!file.version && compareVersions(file.version, model.since) >= 0);
}

export const toPreset = (value: string) => (value === DEFAULT_VALUE ? null : Number(value));
export const toValue = (choice: ModelChoice) => (choice.preset === null ? DEFAULT_VALUE : String(choice.preset));

export function modelOptions(group: DllGroup, choice: ModelChoice): SelectOption[] {
  const known = MODELS[group.fileName] ?? [];
  const inherited = choice.globalPreset === null ? "" : `${presetName(choice.globalPreset)} globally`;
  const options: SelectOption[] = [{ value: DEFAULT_VALUE, label: "Game default", detail: inherited }];
  for (const model of known) {
    const supported = supports(group, model);
    options.push({
      value: String(model.preset),
      label: presetName(model.preset),
      tag: model.tag,
      tone: model.preset === known[0]?.preset ? "accent" : "plain",
      detail: supported ? model.use : `Needs ${model.since}`,
      disabled: !supported,
    });
  }
  if (choice.preset !== null && !known.some((model) => model.preset === choice.preset)) {
    options.push({ value: String(choice.preset), label: presetName(choice.preset), detail: "Set outside Ember" });
  }
  return options;
}

export function modelHint(group: DllGroup, choice: ModelChoice): { text: string; warn: boolean } {
  const known = MODELS[group.fileName] ?? [];
  const current = known.find((model) => model.preset === choice.preset);
  if (current && !supports(group, current)) {
    return { text: `${presetName(current.preset)} needs version ${current.since} or newer to work`, warn: true };
  }
  if (!known.some((model) => supports(group, model))) {
    return { text: "Swap to a 310 version to choose a model", warn: false };
  }
  if (group.fileName === "nvngx_dlssd.dll") {
    return { text: "Used instead when Ray Reconstruction is on", warn: false };
  }
  return { text: current ? current.preset === 10 ? "Less ghosting, more flicker" : `Best for ${current.use} mode` : "The game or NVIDIA decides", warn: false };
}
