# RPumpkin documentation

Welcome to the RPumpkin documentation.

**RPumpkin** is a unified solution to add Minecraft RolePlay features to a [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) server. It is a Pumpkin plugin (WebAssembly, written in Rust) that bundles the essential RolePlay building blocks: persistent character sheets, formatted RP chat, RolePlay action commands, configurable books, nametag line of sight, command aliases, and more.

Looking for the French version? See [docs/fr](../fr/index.md).

## Documentation map

| Page | Contents |
|------|----------|
| [Installation](installation.md) | Requirements, installation, platform and Pumpkin version compatibility |
| [Configuration](configuration.md) | Feature toggles (`config.json`), `/rpumpkin` command, data files |
| [Commands](commands.md) | Full command reference and permissions |
| [Internationalization](i18n.md) | Translations, player locales, adding a language |
| [Development](development.md) | Build, project structure, CI & release pipeline, roadmap |

## Features

| Feature | Page | Enabled by default |
|---------|------|--------------------|
| Character sheets (`/sheet`) | [features/character-sheets.md](features/character-sheets.md) | Yes |
| RolePlay commands (`/roll`, `/me`, `/do`, `/hrp`, `/rp`) and RP chat | [features/rp-commands.md](features/rp-commands.md) | Yes |
| Job outfits (`/job`) | [features/job-outfits.md](features/job-outfits.md) | Yes (not functional yet) |
| Configurable books (`/book`) | [features/books.md](features/books.md) | Yes |
| Nametag line of sight (`/sightline`) | [features/sightline.md](features/sightline.md) | Yes |
| Command aliases (`/alias`) | [features/aliases.md](features/aliases.md) | Yes |
| Experimental falling blocks (`/fallingblocks`) | [features/falling-blocks.md](features/falling-blocks.md) | No (experimental) |
| Plant growth delays (`/growthdelay`) | [features/growth-delay.md](features/growth-delay.md) | No |
| Automatic seed planting (`/autoplant`) | [features/autoplant.md](features/autoplant.md) | No |
| Wake-up effect (`/wakeup`) | [features/wakeup.md](features/wakeup.md) | No |
| Zeus storm RP sanction (`/storm`) | [features/storm.md](features/storm.md) | No |

Each feature can be toggled at runtime — see [Configuration](configuration.md).
