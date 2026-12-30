# RPumpkin

<!-- x-release-please-start-version -->
<!-- rpumpkin-version: 0.6.1 -->
<!-- x-release-please-end -->

[![version](https://img.shields.io/github/v/tag/damienmillet/rpumpkin?label=version)](https://github.com/damienmillet/rpumpkin/releases)
[![CI](https://github.com/damienmillet/rpumpkin/actions/workflows/ci.yml/badge.svg)](https://github.com/damienmillet/rpumpkin/actions/workflows/ci.yml)
[![release](https://github.com/damienmillet/rpumpkin/actions/workflows/release.yml/badge.svg)](https://github.com/damienmillet/rpumpkin/actions/workflows/release.yml)

**RPumpkin** is a unified solution to add Minecraft RolePlay features to a [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) server.

It is a Pumpkin plugin (WebAssembly, written in Rust) that bundles the essential RolePlay building blocks: persistent character sheets, formatted RP chat, RolePlay action commands, configurable books, nametag line of sight, command aliases, configurable plant growth delays, automatic planting of dropped seeds, a wake-up effect on first join of the day, and a Zeus storm RP sanction.

## Documentation

Detailed documentation is available in multiple pages, in English and French:

- [English documentation](docs/en/index.md)
- [Documentation française](docs/fr/index.md)

## Features

Each feature can be toggled at runtime via `config.json` or the `/rpumpkin` command — see [Configuration](docs/en/configuration.md). All commands and event handlers are registered at startup regardless of configuration: a disabled feature's commands respond with an error message and its event handlers are no-ops, so configuration changes take effect immediately, without a server restart.

| Feature | Summary | Enabled by default |
|---------|---------|--------------------|
| [Character sheets](docs/en/features/character-sheets.md) | Persistent RP character sheets (`/sheet`): RP name, job, backstory, stored in `sheets.json` | Yes |
| [RolePlay commands](docs/en/features/rp-commands.md) | `/roll`, `/me`, `/do`, `/hrp`, `/rp`, plus RP chat formatting (`[RP] <RPName>: message`) when RP mode is enabled | Yes |
| [Job outfits](docs/en/features/job-outfits.md) | `/job` outfit command — **not functional yet** (the plugin API exposes no HTTP client for the skin download + mineskin upload) | Yes |
| [Configurable books](docs/en/features/books.md) | Server-defined books (`/book`) loaded from JSON files, no recompilation needed | Yes |
| [Nametag line of sight](docs/en/features/sightline.md) | Nametags only visible when the line of sight between players' eyes is clear (`/sightline`) | Yes |
| [Command aliases](docs/en/features/aliases.md) | Linux-style command aliases defined server-side in `aliases.json` (`/alias`) | Yes |
| [Falling blocks](docs/en/features/falling-blocks.md) | Experimental: configured full-cube blocks fall when unsupported, with support-block beams for overhangs (`/fallingblocks`) | No (experimental) |
| [Growth delays](docs/en/features/growth-delay.md) | Player-planted plants cannot grow until a real-time delay has elapsed (`/growthdelay`) | No |
| [Automatic seed planting](docs/en/features/autoplant.md) | Dropped seeds plant themselves on compatible soil before despawning (`/autoplant`) | No |
| [Wake-up effect](docs/en/features/wakeup.md) | On first join of the day, players wake up groggy: slowness, blocked sprint, title and sounds (`/wakeup`) | No |
| [Zeus storm sanction](docs/en/features/storm.md) | Admin marks a player as a storm target; Zeus strikes them with lightning the next time they stand outdoors (`/storm`) | No |

## Player commands

All arguments are required: the command trees only attach a handler to the argument node, so a bare `/roll` or `/rp` is rejected by the command dispatcher. Admin commands are documented in [Commands](docs/en/commands.md).

| Command | Description |
|---------|-------------|
| `/sheet` | Display your character sheet |
| `/sheet <player>` | Display another player's sheet |
| `/sheet set name <name>` | Set your character's RP name |
| `/sheet set job <job>` | Set your character's job |
| `/sheet set description <text>` | Set your character's backstory/description |
| `/roll <faces>` | Roll a die (2 to 1000 faces), result announced to everyone |
| `/me <action>` | Describe an action in third person, shown with your RP name |
| `/do <event>` | Describe an RP event/state, shown with your RP name |
| `/hrp <message>` | Out-of-Character message (Minecraft username), clearly marked |
| `/rp <true\|false>` | Enable/disable RP mode (RP chat formatting) |
| `/job <fermier\|mineur>` | Job outfit command (not functional yet) |
| `/book` | List available books |
| `/book <id>` | Receive the book in your inventory (first free slot) |
| `/<alias>` | Run a server-defined command alias |

## Permissions

| Node | Description | Default |
|------|-------------|---------|
| `rpumpkin:command.rpumpkin` | Manage rpumpkin configuration (`/rpumpkin`) | Operators |
| `rpumpkin:command.sheet` | Manage your character sheet | Allowed |
| `rpumpkin:command.rp` | RolePlay commands (roll, me, do, hrp, rp) | Allowed |
| `rpumpkin:command.job` | Choose your job outfit | Allowed |
| `rpumpkin:command.book` | Receive a server book | Allowed |
| `rpumpkin:command.sightline` | Manage nametag visibility (`/sightline`) | Operators |
| `rpumpkin:command.alias` | Use command aliases | Allowed |
| `rpumpkin:command.alias.admin` | Manage command aliases (`/alias`) | Operators |
| `rpumpkin:command.fallingblocks` | Manage falling block physics (`/fallingblocks`) | Operators |
| `rpumpkin:command.growthdelay` | Manage plant growth delays (`/growthdelay`) | Operators |
| `rpumpkin:command.autoplant` | Manage automatic seed planting (`/autoplant`) | Operators |
| `rpumpkin:command.wakeup` | Manage the wake-up effect (`/wakeup`) | Operators |
| `rpumpkin:command.storm` | Manage storm sanctions (`/storm`) | Operators |

The plugin also requests permissions to access its data folder (`fs.read.data`, `fs.write.data`).

## Compatibility

The plugin is compiled to WebAssembly (`wasm32-wasip3`): a single `rpumpkin.wasm` runs on every architecture supported by the Pumpkin server — x86_64, ARM64 (Raspberry Pi 5, Apple Silicon). No architecture-specific build is needed; only the Pumpkin server binary must match your platform.

The plugin is built against the Pumpkin `0.3.1+26.4.1-26.70` plugin API and targets server release `0.3.1+26.4.1-26.70`. It uses the v0.2 WIT ABI (`pumpkin:plugin@0.2.1`), which is incompatible with the previous v0.1 ABI (`pumpkin:plugin@0.1.0`) used by Pumpkin 0.2.x releases: plugins built against 0.3.0+ will not load on 0.2.x servers and vice versa.

See [Installation](docs/en/installation.md) for requirements and setup.

## Build

Prerequisites: Rust (via [rustup](https://rustup.rs/)) and the WASI target:

```bash
rustup target add wasm32-wasip3
cargo build --release
```

Place the `target/wasm32-wasip3/release/rpumpkin.wasm` file in the `plugins/` folder of the Pumpkin server.

## Roadmap

- Proximity-based chat channels (RP radius)
- RP inventory system (fictional items)
- RP teams/factions integration
- Scripted events (NPCs, quests)
