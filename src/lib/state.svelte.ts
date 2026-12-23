import { listen } from "@tauri-apps/api/event";
import { api } from "./api";
import { morph } from "./motion.svelte";
import type { Art, Game, GameOptions, GameTab, InstalledDll, LibraryEntry, Route } from "./types";

const ART_WORKERS = 4;
const RUNNING_POLL_MS = 5000;
const LAUNCH_POLL_MS = 1000;
const LAUNCH_TIMEOUT_MS = 20000;

interface Toast {
  id: number;
  text: string;
  tone: "info" | "error";
}

interface Dialog {
  title: string;
  body: string;
  confirm: string;
  resolve: (accepted: boolean) => void;
}

const defaults: GameOptions = {
  args: "",
  mode: "store",
  exe: null,
  env: [],
  favorite: false,
  hidden: false,
  lastLaunched: null,
};

export const app = $state({
  route: { page: "home" } as Route,
  search: "",
  loading: true,
  games: [] as Game[],
  options: {} as Record<string, GameOptions>,
  art: {} as Record<string, Art>,
  artRevision: 0,
  running: [] as string[],
  launching: null as string | null,
  dlls: {} as Record<string, InstalledDll[]>,
  dllsLoaded: false,
  library: [] as LibraryEntry[],
  downloads: {} as Record<string, number>,
  toasts: [] as Toast[],
  dialog: null as Dialog | null,
  addingGame: false,
});

let nextToast = 0;

export function toast(text: string, tone: Toast["tone"] = "info"): void {
  const id = nextToast++;
  app.toasts.push({ id, text, tone });
  setTimeout(() => {
    app.toasts = app.toasts.filter((item) => item.id !== id);
  }, tone === "error" ? 8000 : 4000);
}

export function confirmDialog(title: string, body: string, confirm: string): Promise<boolean> {
  return new Promise((resolve) => {
    app.dialog = {
      title,
      body,
      confirm,
      resolve: (accepted) => {
        app.dialog = null;
        resolve(accepted);
      },
    };
  });
}

const ADMIN_PREFIX = "NEEDS_ADMIN:";

export async function reportError(error: unknown): Promise<void> {
  const text = String(error);
  if (!text.startsWith(ADMIN_PREFIX)) {
    toast(text, "error");
    return;
  }
  const accepted = await confirmDialog(
    "Administrator access needed",
    `${text.slice(ADMIN_PREFIX.length).trim()}. Restart Ember as administrator to change files in this folder. Games started from it will also run as administrator until you reopen it normally.`,
    "Restart as administrator",
  );
  if (accepted) await api.restartAsAdmin().catch((reason) => toast(String(reason), "error"));
}

export async function attempt<T>(work: () => Promise<T>): Promise<T | undefined> {
  try {
    return await work();
  } catch (error) {
    void reportError(error);
    return undefined;
  }
}

export function optionsFor(id: string): GameOptions {
  return { ...defaults, ...app.options[id] };
}

export async function saveOptions(id: string, change: Partial<GameOptions>): Promise<void> {
  const updated = { ...optionsFor(id), ...change };
  await attempt(async () => {
    await api.saveOptions(id, $state.snapshot(updated));
    app.options[id] = updated;
  });
}

export function lastPlayed(game: Game): number {
  return Math.max(game.lastPlayed ?? 0, app.options[game.id]?.lastLaunched ?? 0);
}

export function visibleGames(): Game[] {
  return app.games
    .filter((game) => !app.options[game.id]?.hidden)
    .sort((a, b) => {
      const favorites = Number(optionsFor(b.id).favorite) - Number(optionsFor(a.id).favorite);
      return favorites || lastPlayed(b) - lastPlayed(a) || a.name.localeCompare(b.name);
    });
}

export function openGame(id: string, tab: GameTab = "launch", source: HTMLElement | null = null): void {
  void morph(source, () => {
    app.route = { page: "game", id, tab };
  });
}

export async function loadArt(id: string): Promise<void> {
  try {
    app.art[id] = await api.art(id);
  } catch {
    app.art[id] = {
      cover: null, hero: null, logo: null, header: null, icon: null,
      description: null, developer: null, genres: [], screenshots: [],
    };
  }
}

async function loadAllArt(): Promise<void> {
  const queue = visibleGames().map((game) => game.id).filter((id) => !app.art[id]);
  const worker = async () => {
    for (let id = queue.shift(); id; id = queue.shift()) await loadArt(id);
  };
  await Promise.all(Array.from({ length: ART_WORKERS }, worker));
}

export async function loadDlls(): Promise<void> {
  await attempt(async () => {
    const found = await api.scanAllDlls();
    app.dlls = Object.fromEntries(found.map((entry) => [entry.gameId, entry.dlls]));
    app.dllsLoaded = true;
  });
}

export async function loadLibrary(): Promise<void> {
  await attempt(async () => {
    app.library = await api.library();
  });
}

export async function rescan(): Promise<void> {
  app.loading = true;
  await attempt(async () => {
    app.options = await api.allOptions();
    app.games = await api.listGames();
  });
  app.loading = false;
  void loadAllArt();
  void loadDlls();
}

async function refreshRunning(): Promise<void> {
  app.running = await api.running().catch(() => []);
}

async function waitUntilRunning(id: string): Promise<void> {
  const deadline = Date.now() + LAUNCH_TIMEOUT_MS;
  while (Date.now() < deadline && !app.running.includes(id)) {
    await new Promise((resolve) => setTimeout(resolve, LAUNCH_POLL_MS));
    await refreshRunning();
  }
  if (app.launching === id) app.launching = null;
}

export async function play(game: Game): Promise<void> {
  if (app.launching) return;
  app.launching = game.id;
  const time = await attempt(() => api.launch(game.id));
  if (time === undefined) {
    app.launching = null;
    return;
  }
  void waitUntilRunning(game.id);
  app.options[game.id] = { ...optionsFor(game.id), lastLaunched: time };
  toast(`Starting ${game.name}`);
}

export async function download(entry: LibraryEntry): Promise<boolean> {
  if (entry.downloaded) return true;
  if (entry.sha in app.downloads) return false;
  app.downloads[entry.sha] = 0;
  const done = await attempt(async () => {
    await api.downloadDll(entry.sha);
    return true;
  });
  delete app.downloads[entry.sha];
  await loadLibrary();
  return done ?? false;
}

export async function start(): Promise<void> {
  await listen<{ sha: string; received: number; total: number }>("download-progress", ({ payload }) => {
    if (payload.sha in app.downloads) app.downloads[payload.sha] = payload.received / payload.total;
  });
  await Promise.all([rescan(), loadLibrary()]);
  const poll = async () => {
    if (!document.hidden) await refreshRunning();
  };
  void poll();
  setInterval(poll, RUNNING_POLL_MS);
}
