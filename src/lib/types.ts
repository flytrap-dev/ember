export type Store =
  | "steam" | "epic" | "gog" | "ubisoft" | "ea" | "xbox" | "riot" | "battlenet" | "rockstar" | "manual";

export interface Game {
  id: string;
  store: Store;
  appId: string;
  name: string;
  installDir: string;
  exe: string | null;
  sizeBytes: number | null;
  lastPlayed: number | null;
  playtimeMinutes: number | null;
  needsUpdate: boolean;
  antiCheat: string | null;
  engine: "unreal" | "source2" | "unity" | "other";
  storeAcceptsArgs: boolean;
}

export interface EnvVar {
  name: string;
  value: string;
}

export interface GameOptions {
  args: string;
  mode: "store" | "direct";
  exe: string | null;
  env: EnvVar[];
  favorite: boolean;
  hidden: boolean;
  lastLaunched: number | null;
}

export interface Art {
  cover: string | null;
  hero: string | null;
  logo: string | null;
  header: string | null;
  icon: string | null;
  description: string | null;
  developer: string | null;
  genres: string[];
  screenshots: string[];
}

export interface QualitySetting {
  key: string;
  label: string;
  value: string | null;
  options: { value: string; label: string }[];
}

export interface QualityPreset {
  id: string;
  name: string;
  description: string;
  values: Record<string, string>;
}

export interface QualityReport {
  supported: boolean;
  reason: string | null;
  path: string | null;
  settings: QualitySetting[];
  presets: QualityPreset[];
  hasBackup: boolean;
}

export type Vendor = "nvidia" | "amd" | "intel";

export interface InstalledDll {
  path: string;
  relative: string;
  fileName: string;
  label: string;
  vendor: Vendor;
  version: string | null;
  release: string | null;
  sha: string | null;
  swapped: boolean;
  originalVersion: string | null;
}

export interface LibraryEntry {
  sha: string;
  fileName: string;
  label: string;
  vendor: Vendor;
  version: string;
  size: number;
  downloaded: boolean;
  imported: boolean;
}

export interface ModelChoice {
  fileName: string;
  preset: number | null;
  globalPreset: number | null;
}

export interface GameModels {
  exe: string;
  choices: ModelChoice[];
}

export interface NeuralStatus {
  packReady: boolean;
  installed: "no" | "ember" | "other";
  blocked: string | null;
  lastRun: "running" | "failed" | "dlssOff" | "noDlssCalls" | null;
}

export type GameTab = "launch" | "quality" | "upscalers" | "artwork";

export type Route =
  | { page: "home" }
  | { page: "library" }
  | { page: "upscalers" }
  | { page: "settings" }
  | { page: "game"; id: string; tab: GameTab };
