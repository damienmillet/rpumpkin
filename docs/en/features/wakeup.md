# Wake-up effect (`wakeup`)

**Status: disabled by default.** Port of the Skript "wakeup.sk" script: on their **first join of each day**, a player wakes up groggy — lowered walk speed, Slowness without particles, sprint blocked, title/subtitle and sounds — for a configurable real-time duration (3 minutes by default).

**Feature toggle:** `wakeup` (disabled by default) — see [Configuration](../configuration.md).

Two gates must be open for the feature to activate:

1. `"wakeup": true` in `config.json` (feature toggle, default `false`),
2. `"enabled": true` in `plugins/data/rpumpkin/wakeup.json` (default `false`).

## Configuration

```json
{
  "enabled": true,
  "duration-seconds": 180,
  "walk-speed": 0.14,
  "normal-walk-speed": 0.2,
  "slowness-amplifier": 0,
  "block-sprint": true
}
```

| Field | Description |
|-------|-------------|
| `enabled` | Master switch for the feature file (default `false`) |
| `duration-seconds` | Effect duration in seconds (default `180` = 3 minutes, clamped to 1 s - 24 h) |
| `walk-speed` | Walk speed while the effect is active (default `0.14` = vanilla 0.2 x 0.7, as in the script) |
| `normal-walk-speed` | Walk speed restored when the effect ends or the player leaves (default `0.2`) |
| `slowness-amplifier` | Slowness amplifier, `0` = Slowness I (default `0`, as in the script) |
| `block-sprint` | `true` (default) cancels sprint starts while the effect is active, with a reminder message |

## Behaviour

The effect starts on `PlayerJoinEvent` when the player's last wake-up day is not the current UTC day: walk speed lowered, Slowness applied, title ("You wake up..." / subtitle), bell sound and chat message. While active, `PlayerToggleSprintEvent` is **cancelled** when the player tries to start sprinting (they never actually sprint). A delayed task ends the effect after `duration-seconds`: walk speed restored, Slowness removed, chat message and level-up sound. On `PlayerLeaveEvent` with the effect active, the end task is cancelled and walk speed / Slowness are restored immediately — rejoining the same day does not reapply the effect.

Last wake-up days are persisted in `plugins/data/rpumpkin/wakeup_data.json` (`{last-day: {<uuid>: <utc-day-number>}}`) and reloaded on startup — they survive restarts, unlike Skript's volatile memory. The day is computed in UTC.

## Admin command

Permission `rpumpkin:command.wakeup` (operators by default).

- `/wakeup reload` — reload `wakeup.json` from disk
