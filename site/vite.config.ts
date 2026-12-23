import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import * as brands from "simple-icons";
import { defineConfig, type Plugin } from "vite";

const root = fileURLToPath(new URL(".", import.meta.url));
const project = fileURLToPath(new URL("..", import.meta.url));
const { version } = JSON.parse(readFileSync(`${project}package.json`, "utf8")) as { version: string };
const installer = `${project}src-tauri/target/release/bundle/nsis/Ember_${version}_x64-setup.exe`;
const phosphor = `${project}node_modules/@phosphor-icons/core/assets/`;

const icons: Record<string, string> = {
  steam: brands.siSteam.svg,
  epic: brands.siEpicgames.svg,
  gog: brands.siGogdotcom.svg,
  ubisoft: brands.siUbisoft.svg,
  ea: brands.siEa.svg,
  riot: brands.siRiotgames.svg,
  battlenet: brands.siBattledotnet.svg,
  rockstar: brands.siRockstargames.svg,
  xbox: readFileSync(`${phosphor}fill/windows-logo-fill.svg`, "utf8"),
  download: readFileSync(`${phosphor}bold/download-simple-bold.svg`, "utf8"),
  plus: readFileSync(`${phosphor}bold/plus-bold.svg`, "utf8"),
};

function release(): Plugin {
  const bytes = readFileSync(installer);
  const values: Record<string, string> = {
    VERSION: version,
    SIZE: `${(bytes.length / 1024 / 1024).toFixed(1)} MB`,
    SHA256: createHash("sha256").update(bytes).digest("hex"),
  };
  mkdirSync(`${root}public/download`, { recursive: true });
  copyFileSync(installer, `${root}public/download/Ember-setup.exe`);
  return {
    name: "ember-release",
    transformIndexHtml: {
      order: "pre",
      handler: (html) =>
        html
          .replace(/%(VERSION|SIZE|SHA256)%/g, (_, key: string) => values[key] ?? "")
          .replace(/<i data-icon="(\w+)"><\/i>/g, (_, name: string) => {
            const svg = icons[name];
            if (!svg) throw new Error(`Unknown icon ${name}`);
            return `<span class="icon" aria-hidden="true">${svg.replace(/<title>.*?<\/title>/, "").replace(' role="img"', "")}</span>`;
          }),
    },
  };
}

export default defineConfig({
  root,
  base: "./",
  plugins: [release()],
  server: { port: 4173, strictPort: true, host: "127.0.0.1" },
  build: { target: "es2022", outDir: "dist", emptyOutDir: true },
});
