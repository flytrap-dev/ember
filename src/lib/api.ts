import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import type { Art, Game, GameModels, GameOptions, InstalledDll, LibraryEntry, NeuralStatus, QualityReport } from "./types";

export const api = {
  takeUpdateRequest: () => invoke<boolean>("take_update_request"),
  quitOnClose: () => invoke<boolean>("quit_on_close"),
  setQuitOnClose: (quit: boolean) => invoke<void>("set_quit_on_close", { quit }),
  listGames: () => invoke<Game[]>("list_games"),
  allOptions: () => invoke<Record<string, GameOptions>>("all_options"),
  saveOptions: (id: string, options: GameOptions) => invoke<void>("save_options", { id, options }),
  addManualGame: (exe: string, name: string) => invoke<string>("add_manual_game", { exe, name }),
  removeManualGame: (id: string) => invoke<void>("remove_manual_game", { id }),
  launch: (id: string) => invoke<number>("launch_game", { id }),
  openFolder: (id: string) => invoke<void>("open_folder", { id }),
  running: () => invoke<string[]>("running_games"),
  art: (id: string) => invoke<Art>("game_art", { id }),
  setArt: (id: string, kind: string, source: string) => invoke<void>("set_custom_art", { id, kind, source }),
  clearArt: (id: string, kind: string) => invoke<void>("clear_custom_art", { id, kind }),
  quality: (id: string) => invoke<QualityReport>("quality_report", { id }),
  applyQuality: (id: string, values: Record<string, string>) =>
    invoke<QualityReport>("apply_quality", { id, values }),
  restoreQuality: (id: string) => invoke<QualityReport>("restore_quality", { id }),
  scanDlls: (id: string) => invoke<InstalledDll[]>("scan_dlls", { id }),
  scanAllDlls: () => invoke<{ gameId: string; dlls: InstalledDll[] }[]>("scan_all_dlls"),
  library: () => invoke<LibraryEntry[]>("dll_library"),
  refreshCatalog: () => invoke<number>("refresh_catalog"),
  downloadDll: (sha: string) => invoke<void>("download_dll", { sha }),
  importDll: (source: string) => invoke<string>("import_dll", { source }),
  removeDll: (sha: string) => invoke<void>("remove_dll", { sha }),
  swapDll: (id: string, fileName: string, sha: string, acceptAntiCheatRisk: boolean) =>
    invoke<InstalledDll[]>("swap_dll", { id, fileName, sha, acceptAntiCheatRisk }),
  restoreDll: (id: string, fileName: string) => invoke<InstalledDll[]>("restore_dll", { id, fileName }),
  models: (id: string) => invoke<GameModels>("game_models", { id }),
  chooseModel: (id: string, fileName: string, preset: number | null) =>
    invoke<GameModels>("choose_model", { id, fileName, preset }),
  neural: (id: string) => invoke<NeuralStatus>("neural_status", { id }),
  importNeural: (id: string, source: string) => invoke<NeuralStatus>("import_neural", { id, source }),
  installNeural: (id: string) => invoke<NeuralStatus>("install_neural", { id }),
  removeNeural: (id: string) => invoke<NeuralStatus>("remove_neural", { id }),
  restartAsAdmin: () => invoke<void>("restart_as_admin"),
};

export function fileUrl(path: string | null | undefined, revision = 0): string | null {
  if (!path) return null;
  const url = convertFileSrc(path);
  return revision ? `${url}?r=${revision}` : url;
}
