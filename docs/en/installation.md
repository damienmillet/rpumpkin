# Installation

## Requirements

- A [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) server running release `0.3.1+26.4.1-26.70` (the plugin is built against the Pumpkin `0.3.1+26.4.1-26.70` plugin API).
- No other dependency: the plugin is a single WebAssembly file.

## Installing the plugin

1. Download `rpumpkin.wasm` from the [GitHub releases page](https://github.com/damienmillet/rpumpkin/releases). Release names follow the format `<version_pumpkin>_<version_rpumpkin>` (e.g. `0.3.1+26.4.1-26.70_0.6.0`).
2. Place the file in the `plugins/` folder of your Pumpkin server.
3. Start (or restart) the server.

On first startup, the plugin creates its data folder `plugins/data/rpumpkin/` with default configuration files. See [Configuration](configuration.md) for details.

## Platform compatibility

The plugin is compiled to WebAssembly (`wasm32-wasip3`): a single `rpumpkin.wasm` runs on every architecture supported by the Pumpkin server — x86_64, ARM64 (Raspberry Pi 5, Apple Silicon). No architecture-specific build is needed; only the Pumpkin server binary must match your platform (e.g. the `aarch64` version on a Raspberry Pi 5).

## Pumpkin server compatibility

The plugin uses the v0.2 WIT ABI (`pumpkin:plugin@0.2.1`), which is **incompatible** with the previous v0.1 ABI (`pumpkin:plugin@0.1.0`) used by Pumpkin 0.2.x releases. Plugins built against 0.3.0+ will not load on 0.2.x servers and vice versa. Check that your server version matches the version targeted by the plugin release you downloaded.

## Data folder layout

All persistent data lives in `plugins/data/rpumpkin/`:

| File | Purpose |
|------|---------|
| `config.json` | Feature toggles (see [Configuration](configuration.md)) |
| `sheets.json` | Character sheets |
| `books/` | Configurable books (one JSON file per book) |
| `sightline.json` | Nametag line-of-sight settings |
| `aliases.json` | Command aliases |
| `falling_blocks.json` | Falling blocks settings |
| `growth_delay.json` / `growth_delay_data.json` | Growth delay rules / tracked plantings |
| `autoplant.json` | Automatic planting rules |
| `wakeup.json` / `wakeup_data.json` | Wake-up effect settings / last wake-up days |
| `storm.json` / `storm_data.json` | Storm settings / sanction targets |
| `tenues/` | Job outfit PNGs (see [Job outfits](features/job-outfits.md)) |

Most files are created automatically with default values on first startup.
