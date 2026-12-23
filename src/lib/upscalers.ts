import type { InstalledDll, LibraryEntry } from "./types";

export interface DllGroup {
  fileName: string;
  label: string;
  vendor: InstalledDll["vendor"];
  files: InstalledDll[];
  versions: LibraryEntry[];
  latest: LibraryEntry | undefined;
  status: "latest" | "outdated" | "unknown" | "blocked";
  swapped: boolean;
}

export function compareVersions(a: string, b: string): number {
  const left = a.split(".").map((part) => parseInt(part, 10) || 0);
  const right = b.split(".").map((part) => parseInt(part, 10) || 0);
  for (let index = 0; index < Math.max(left.length, right.length); index++) {
    const difference = (left[index] ?? 0) - (right[index] ?? 0);
    if (difference) return difference;
  }
  return 0;
}

function isCurrent(file: InstalledDll, latest: LibraryEntry): boolean | undefined {
  if (file.sha === latest.sha) return true;
  if (file.vendor === "nvidia" && file.version) return compareVersions(file.version, latest.version) >= 0;
  if (file.release) return compareVersions(file.release, latest.version) >= 0;
  return undefined;
}

function groupStatus(files: InstalledDll[], latest: LibraryEntry | undefined): DllGroup["status"] {
  const isFirstGeneration = files.some(
    (file) => file.fileName === "nvngx_dlss.dll" && file.version?.startsWith("1."),
  );
  if (isFirstGeneration) return "blocked";
  if (!latest) return "unknown";
  const results = files.map((file) => isCurrent(file, latest));
  if (results.includes(false)) return "outdated";
  return results.includes(undefined) ? "unknown" : "latest";
}

export function groupDlls(dlls: InstalledDll[], library: LibraryEntry[]): DllGroup[] {
  const names = [...new Set(library.map((entry) => entry.fileName))];
  return names.flatMap((fileName) => {
    const files = dlls.filter((dll) => dll.fileName === fileName);
    const first = files[0];
    if (!first) return [];
    const versions = library.filter((entry) => entry.fileName === fileName);
    const latest = versions.find((entry) => !entry.imported);
    return [{
      fileName,
      label: first.label,
      vendor: first.vendor,
      files,
      versions,
      latest,
      status: groupStatus(files, latest),
      swapped: files.some((file) => file.swapped),
    }];
  });
}

export function describeVersion(file: InstalledDll): string {
  if (file.vendor === "nvidia" || !file.release) return file.version ?? "Unknown version";
  return `SDK ${file.release}`;
}

export function crossesGenerations(group: DllGroup): boolean {
  if (group.fileName !== "nvngx_dlssg.dll" || !group.latest) return false;
  const target = group.latest.version.split(".")[0];
  return group.files.some((file) => file.version?.split(".")[0] !== target);
}
