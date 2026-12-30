# Nametag line of sight (`sightline`)

**Feature toggle:** `sightline` (enabled by default) — see [Configuration](../configuration.md).

Nametags are only visible when the line of sight between the two players' eyes is clear — per viewer (each player has their own scoreboard with a hidden team, `nametag-visibility = never`), the same idea as VisTag on Paper. Transparent blocks (glass, leaves, water...) do not hide nametags; only full opaque cubes do, unless configured otherwise.

> **Note:** per-viewer hiding relies on the Java-protocol scoreboard, so Bedrock players are not affected.

## How it works

Every `check-interval-ticks`, each pair of players in the same world is re-evaluated (admin toggle, sneak hiding, max distance, optional FOV cone, line of sight) and added to / removed from the viewer's hidden team.

- **Exact raycast** on block collision shapes (voxel shapes, segment-vs-box intersection), with a faster coarse mode (`exact-raycast: false`).
- Priority: `excluded` > `included` > default behavior (full opaque cube). Block IDs accept both `glass` and `minecraft:glass`.

## Configuration

Settings are persisted in `plugins/data/rpumpkin/sightline.json` (created with defaults on first startup):

```json
{
  "check-interval-ticks": 10,
  "max-distance": 64,
  "hide-when-sneaking": true,
  "fov-cone-degrees": 0,
  "exact-raycast": true,
  "excluded": [],
  "included": [],
  "toggled-off-players": []
}
```

| Field | Description |
|-------|-------------|
| `check-interval-ticks` | Tick interval between visibility re-evaluations |
| `max-distance` | Maximum visibility distance in blocks |
| `hide-when-sneaking` | Hide nametags of sneaking players |
| `fov-cone-degrees` | FOV cone half-angle (0 = disabled, no cone check) |
| `exact-raycast` | `true` = exact voxel raycast, `false` = faster coarse mode |
| `excluded` | Blocks that never hide nametags (highest priority) |
| `included` | Blocks that always hide nametags, even transparent ones |
| `toggled-off-players` | Players for which filtering is disabled (persisted via `/sightline toggle`) |

## Admin commands

Permission `rpumpkin:command.sightline` (operators by default).

- `/sightline toggle <players...>` — enable/disable nametag filtering for players (persisted)
- `/sightline exclude add|remove|list <block>` — blocks that never hide nametags (highest priority)
- `/sightline include add|remove|list <block>` — blocks that always hide nametags, even transparent ones
- `/sightline set check-interval-ticks <ticks>` — set check interval (1–1200, persisted)
- `/sightline set max-distance <blocks>` — set max visibility distance (persisted)
- `/sightline set hide-when-sneaking <true|false>` — toggle sneak hiding (persisted)
- `/sightline set fov-cone-degrees <degrees>` — set FOV cone half-angle, 0–180 (persisted)
- `/sightline set exact-raycast <true|false>` — toggle exact vs coarse raycast (persisted)
- `/sightline get` — display current settings
- `/sightline reload` — reload the configuration from disk
