# Configuration

## Feature toggles

Each plugin feature can be enabled or disabled via `plugins/data/rpumpkin/config.json`, automatically created with default values on first startup:

```json
{
  "features": {
    "sheets": true,
    "chat_rp": true,
    "rp_commands": true,
    "job": true,
    "books": true,
    "sightline": true,
    "alias": true,
    "falling_blocks": false,
    "growth_delay": false,
    "autoplant": false,
    "wakeup": false,
    "storm": false
  }
}
```

| Key | Controlled feature |
|-----|--------------------|
| `sheets` | Character sheets (`/sheet`, `sheets.json` persistence) |
| `chat_rp` | RP chat formatting (event handler) |
| `rp_commands` | `/roll`, `/me`, `/do`, `/hrp`, `/rp` commands |
| `job` | `/job` command and outfits |
| `books` | `/book` command and server books |
| `sightline` | Nametags visible only with line of sight (`/sightline`) |
| `alias` | Configurable command aliases (`aliases.json`, `/alias`) |
| `falling_blocks` | Experimental falling block physics (`falling_blocks.json`, `/fallingblocks`) — **disabled by default** |
| `growth_delay` | Realistic plant growth delays (`growth_delay.json`, `/growthdelay`) — **disabled by default** |
| `autoplant` | Automatic planting of dropped seeds (`autoplant.json`, `/autoplant`) — **disabled by default** |
| `wakeup` | Wake-up slowness effect on first join of the day (`wakeup.json`, `/wakeup`) — **disabled by default** |
| `storm` | Zeus storm RP sanction (`storm.json`, `/storm`) — **disabled by default** |

**All commands and event handlers are registered at startup regardless of configuration.** Each handler checks the feature toggle at runtime: a disabled feature's commands respond with an error message and its event handlers are no-ops. This means **configuration changes take effect immediately, without a server restart**.

Some features have a second gate: in addition to the toggle in `config.json`, their own configuration file has an `enabled` flag (default `false`). This applies to `falling_blocks`, `growth_delay`, `autoplant`, `wakeup` and `storm` — see each feature page for details.

## `/rpumpkin` — runtime feature management

Admin command (permission `rpumpkin:command.rpumpkin`, operators by default):

- `/rpumpkin` or `/rpumpkin feature list` — list all features with their current state
- `/rpumpkin feature set <feature> <true|false>` — enable/disable a feature (persisted to `config.json`, effective immediately)
- `/rpumpkin reload` — reload `config.json` from disk

## Per-feature configuration files

Most features store their settings in a dedicated JSON file in `plugins/data/rpumpkin/` and provide admin commands to edit them at runtime (persisted, no restart needed). Each feature page documents its file and commands:

- [Sightline](features/sightline.md) — `sightline.json`
- [Aliases](features/aliases.md) — `aliases.json`
- [Falling blocks](features/falling-blocks.md) — `falling_blocks.json`
- [Growth delay](features/growth-delay.md) — `growth_delay.json`
- [Autoplant](features/autoplant.md) — `autoplant.json`
- [Wake-up](features/wakeup.md) — `wakeup.json`
- [Storm](features/storm.md) — `storm.json`
- [Books](features/books.md) — `books/*.json`
