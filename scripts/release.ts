import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

const repository = "flytrap-dev/ember";
const notes = process.argv[2]?.trim();
const key = process.env.EMBER_SIGNING_KEY ?? join(homedir(), ".tauri", "ember.key");
const run = (command: string, args: string[]) => execFileSync(command, args, { encoding: "utf8" }).trim();

function stop(reason: string): never {
  console.error(reason);
  process.exit(1);
}

const { version } = JSON.parse(readFileSync("package.json", "utf8")) as { version: string };
const crate = /^version = "(.+)"$/m.exec(readFileSync("src-tauri/Cargo.toml", "utf8"))?.[1];
const tag = `v${version}`;

if (!notes) stop('Say what changed: npm run release -- "Faster scanning"');
if (crate !== version) stop(`package.json is ${version} but src-tauri/Cargo.toml is ${crate}`);
if (!existsSync(key)) stop(`The signing key is missing: ${key}`);
if (run("git", ["status", "--porcelain"])) stop("Commit your changes first");
run("git", ["fetch", "--tags", "origin"]);
if (run("git", ["rev-parse", "HEAD"]) !== run("git", ["rev-parse", "origin/main"])) stop("Push main first");
if (run("git", ["tag", "--list", tag])) stop(`${tag} is already released. Raise the version first`);

const signing = { TAURI_SIGNING_PRIVATE_KEY: readFileSync(key, "utf8").trim(), TAURI_SIGNING_PRIVATE_KEY_PASSWORD: process.env.EMBER_SIGNING_PASSWORD ?? "" };
execFileSync(process.execPath, ["node_modules/@tauri-apps/cli/tauri.js", "build", "--config", JSON.stringify({ bundle: { createUpdaterArtifacts: true } })], {
  stdio: "inherit",
  env: { ...process.env, ...signing },
});

const built = `src-tauri/target/release/bundle/nsis/Ember_${version}_x64-setup.exe`;
const output = "src-tauri/target/release/publish";
mkdirSync(output, { recursive: true });
copyFileSync(built, `${output}/Ember-setup.exe`);
writeFileSync(
  `${output}/latest.json`,
  JSON.stringify(
    {
      version,
      notes,
      pub_date: new Date().toISOString(),
      platforms: {
        "windows-x86_64": {
          signature: readFileSync(`${built}.sig`, "utf8").trim(),
          url: `https://github.com/${repository}/releases/download/${tag}/Ember-setup.exe`,
        },
      },
    },
    null,
    2,
  ),
);

if (process.env.EMBER_DRY_RUN) {
  console.log(`Built ${tag} in ${output}. Nothing was published.`);
} else {
  console.log(run("gh", ["release", "create", tag, `${output}/Ember-setup.exe`, `${output}/latest.json`, "--repo", repository, "--target", run("git", ["rev-parse", "HEAD"]), "--title", `Ember ${version}`, "--notes", notes]));
}
