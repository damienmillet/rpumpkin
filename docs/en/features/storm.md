# Zeus storm RP sanction (`storm`)

**Status: disabled by default.** Port of the Skript "orage" script: an admin marks a player as a storm target, and the next time that player stands outdoors (sky visible above them), Zeus strikes them with lightning.

**Feature toggle:** `storm` (disabled by default) — see [Configuration](../configuration.md).

Two gates must be open for the feature to activate:

1. `"storm": true` in `config.json` (feature toggle, default `false`),
2. `"enabled": true` in `plugins/data/rpumpkin/storm.json` (default `false`).

## Configuration

```json
{
  "enabled": false,
  "check-interval-ticks": 60,
  "join-delay-ticks": 60,
  "ban-damage": 6.0,
  "warn-damage": 3.0
}
```

| Field | Description |
|-------|-------------|
| `enabled` | Master switch for the feature file (default `false`) |
| `check-interval-ticks` | Tick interval between storm checks (default `60`, 3 seconds) |
| `join-delay-ticks` | Delay after join before a target can be struck (default `60`, 3 seconds) |
| `ban-damage` | Damage dealt by a "ban" strike (default `6.0`, 3 hearts) |
| `warn-damage` | Damage dealt by a "warn" strike (default `3.0`, 1.5 hearts) |

## Behaviour

Every `check-interval-ticks`, each online target standing outdoors (highest solid block Y below the player's feet) is struck by lightning:

- `warn` — reduced damage, warning message, target removed (one-time warning).
- `ban` — full damage, then the player is banned and kicked with the reason, target removed, and a broadcast is sent.

Targets are persisted in `plugins/data/rpumpkin/storm_data.json` and survive restarts, unlike Skript's volatile variables. Offline targets are struck when they next join and step outdoors (after `join-delay-ticks`). Weather is forced to thunder while at least one target is online, and cleared otherwise.

## Admin commands

Permission `rpumpkin:command.storm` (operators by default).

- `/storm add <player> [ban|warn] [reason...]` — add a storm target (default type: `warn`)
- `/storm remove <player>` — remove a storm target
- `/storm list` — list all storm targets (online and offline)
- `/storm reload` — reload `storm.json` from disk
