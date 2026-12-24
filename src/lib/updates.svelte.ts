import { getVersion } from "@tauri-apps/api/app";
import { listen } from "@tauri-apps/api/event";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { api } from "./api";
import { app, confirmDialog, toast } from "./state.svelte";

const CHECK_TIMEOUT_MS = 20000;
const RETRY_DELAY_MS = 2000;

type Status = "idle" | "checking" | "current" | "available" | "downloading" | "failed";

export const updates = $state({
  current: "",
  status: "idle" as Status,
  version: "",
  notes: "",
  progress: 0,
});

let found: Update | null = null;

export async function checkForUpdates(quiet = false): Promise<void> {
  if (updates.status === "checking" || updates.status === "downloading") return;
  updates.status = "checking";
  try {
    found = await check({ timeout: CHECK_TIMEOUT_MS }).catch(async () => {
      await new Promise((resolve) => setTimeout(resolve, RETRY_DELAY_MS));
      return check({ timeout: CHECK_TIMEOUT_MS });
    });
    updates.version = found?.version ?? "";
    updates.notes = found?.body ?? "";
    updates.status = found ? "available" : "current";
  } catch {
    updates.status = quiet ? "idle" : "failed";
  }
}

export async function installUpdate(): Promise<void> {
  if (!found || updates.status === "downloading") return;
  const accepted = await confirmDialog(
    `Update to version ${found.version}`,
    "Ember closes while it updates, then opens again. Games that are running keep running.",
    "Update now",
  );
  if (!accepted) return;
  updates.status = "downloading";
  updates.progress = 0;
  let received = 0;
  let total = 0;
  try {
    await found.downloadAndInstall((event) => {
      if (event.event === "Started") total = event.data.contentLength ?? 0;
      if (event.event === "Progress") received += event.data.chunkLength;
      if (total) updates.progress = Math.min(received / total, 1);
    });
  } catch (error) {
    updates.status = "available";
    toast(`The update couldn't be installed: ${String(error)}`, "error");
  }
}

async function answerRequest(): Promise<boolean> {
  if (!(await api.takeUpdateRequest())) return false;
  app.route = { page: "settings" };
  await checkForUpdates();
  return true;
}

export async function startUpdates(): Promise<void> {
  updates.current = await getVersion();
  await listen("check-updates", () => void answerRequest());
  if (!(await answerRequest())) await checkForUpdates(true);
}
