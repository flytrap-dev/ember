# Ember

A Windows game launcher built with Tauri 2, Rust and Svelte. It finds installed games from Steam, Epic Games, GOG, Ubisoft Connect, EA app, Xbox, Riot, Battle.net and Rockstar, plus any game you add by hand.

## Commands

| Command | What it does |
| --- | --- |
| `npm install` | Install dependencies |
| `npm run app` | Run in development |
| `npm run app:build` | Build `src-tauri/target/release/ember-launcher.exe` and the installer |
| `npm run site` | Preview the download page in `site` |
| `npm run site:build` | Build the download page and copy in the latest installer. Run `npm run app:build` first |
| `npm test` | Rust tests |
| `npm run check` | Type check the interface |

`cargo test -- --ignored --nocapture` in `src-tauri` also lists the games on this PC and tests real DLL downloads.

## How swapping works

- DLLs come from the tagged releases of `NVIDIA/DLSS`, `GPUOpen-LibrariesAndSDKs/FidelityFX-SDK` and `intel/xess`. `src-tauri/data/catalog.json` lists each file with its git hash and size.
- The AI model picker writes the DLSS render preset to the NVIDIA driver profile of the game, using the setting IDs published in `NVIDIA/nvapi`. It changes no game files.
- DLSS 5 uses files you already have: ReShade, the RenoDX add-on and `nvngx_dlssnr.dll`. Ember does not download or include them, blocks them in games with anti-cheat, and removes them again on request. The result shown comes from `ReShade.log`.
- A file is used only if its hash matches and it carries a valid signature from the right vendor.
- The original stays beside the game's DLL as `*.ember-original`. If a game update replaces the DLL, the old backup is never restored over it.
- Games with anti-cheat need confirmation before every swap.

## Where things live

- `src-tauri/src/stores`: one scanner per store
- `src-tauri/src/upscalers`: catalogue, downloads, swapping
- `src-tauri/src/quality.rs`: quality presets for Unreal Engine games and Counter-Strike 2
- `src/views`, `src/components`: interface

## Installer

`npm run app:build` writes `Ember_<version>_x64-setup.exe` to `src-tauri/target/release/bundle/nsis`. It installs for the current user in `%LOCALAPPDATA%\Programs\Ember` by default, with no administrator rights. Its screens are in `src-tauri/nsis/ui.nsh`; `src-tauri/nsis/installer.nsi` is Tauri 2.13.1's template with the wizard pages replaced.

| Flag | What it does |
| --- | --- |
| `/S` | Install silently |
| `/NS` | Skip the shortcuts |
| `/D=C:\Path` | Choose the folder. Must be the last flag |

Running the installer again when Ember is already installed offers to repair, update or uninstall it.

## Releases

Ember checks the latest GitHub release when it starts, from the tray menu, and from Settings. It installs an update only if the signature matches the public key in `src-tauri/tauri.conf.json`.

1. Raise `version` in `package.json` and `src-tauri/Cargo.toml`, then commit and push to `main`.
2. Run `npm run release -- "What changed"`. It builds, signs and publishes the installer and `latest.json`.

The private key is read from `~/.tauri/ember.key`, or from the path in `EMBER_SIGNING_KEY`. Keep a backup: without it, installed copies cannot be updated. Set `EMBER_DRY_RUN=1` to build without publishing.
