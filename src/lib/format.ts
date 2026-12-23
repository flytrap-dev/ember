import type { Store } from "./types";

export const storeNames: Record<Store, string> = {
  steam: "Steam",
  epic: "Epic Games",
  gog: "GOG",
  ubisoft: "Ubisoft Connect",
  ea: "EA app",
  xbox: "Xbox",
  riot: "Riot",
  battlenet: "Battle.net",
  rockstar: "Rockstar",
  manual: "Added by you",
};

export function formatSize(bytes: number): string {
  const gigabytes = bytes / 1024 ** 3;
  if (gigabytes >= 1) return `${gigabytes.toFixed(gigabytes < 10 ? 1 : 0)} GB`;
  const megabytes = bytes / 1024 ** 2;
  return megabytes >= 1 ? `${megabytes.toFixed(0)} MB` : `${Math.ceil(bytes / 1024)} KB`;
}

export function formatPlaytime(minutes: number): string {
  if (minutes < 60) return `${minutes} min played`;
  return `${Math.round(minutes / 60).toLocaleString("en-US")} h played`;
}

export function formatLastPlayed(seconds: number): string {
  if (!seconds) return "Not played yet";
  const days = Math.floor((Date.now() / 1000 - seconds) / 86400);
  if (days < 1) return "Played today";
  if (days === 1) return "Played yesterday";
  if (days < 30) return `Played ${days} days ago`;
  return `Played ${new Date(seconds * 1000).toLocaleDateString("en-US", { month: "short", year: "numeric" })}`;
}
