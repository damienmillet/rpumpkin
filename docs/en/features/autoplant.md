# Automatic planting of dropped seeds (`autoplant`)

**Status: disabled by default.** A dropped seed item (sapling, crop seed...) that lies on a compatible soil for `delay-ticks` (default 6000 ticks = 5 minutes, the vanilla item despawn delay) **plants itself instead of despawning**: one item is consumed and the plant block appears. Crop seeds (wheat, carrot, potato...) only plant on **farmland**, tree saplings on dirt/grass-like blocks, cactus on sand, and so on — each seed rule declares its accepted `soils`.

**Feature toggle:** `autoplant` (disabled by default) — see [Configuration](../configuration.md).

Two gates must be open for the feature to activate:

1. `"autoplant": true` in `config.json` (feature toggle, default `false`),
2. `"enabled": true` in `plugins/data/rpumpkin/autoplant.json` (default `false`).

## Configuration

```json
{
  "enabled": true,
  "delay-ticks": 6000,
  "check-interval-ticks": 20,
  "seeds": {
    "minecraft:wheat_seeds": { "block": "minecraft:wheat", "soils": ["minecraft:farmland"] },
    "minecraft:oak_sapling": { "block": "minecraft:oak_sapling", "soils": ["minecraft:grass_block", "minecraft:dirt"] }
  }
}
```

| Field | Description |
|-------|-------------|
| `enabled` | Master switch for the feature file (default `false`) |
| `delay-ticks` | Item age (in ticks) at which it plants itself; must stay `<= 6000` (the vanilla despawn happens at 6000 ticks, so a longer delay can never trigger). Default `6000` (5 min) |
| `check-interval-ticks` | Interval between scan passes (default `20` = 1 s) |
| `seeds` | Map of item ID -> `{ "block": <planted block>, "soils": [<accepted soil blocks>] }`; the default file ships saplings (all tree types), crop seeds (farmland only), nether wart, cactus, bamboo, sugar cane and sweet berries; extensible by hand or via commands, no recompile |

## Behaviour

Every `check-interval-ticks`, all loaded worlds are scanned for dropped item entities. An item is eligible when its age reaches `delay-ticks - check-interval-ticks` — planting happens in the window just **before** the vanilla despawn, so the item never vanishes before it had its chance to plant (scans are periodic with the same period as the window length, so every eligible item is seen at least once inside its window). The item must rest on the ground, on a listed soil, with a replaceable block (air...) at the planting position. On success the plant block is set (default block state, e.g. crop age 0) and **one** item is consumed: a stack is decremented (the remainder keeps its vanilla despawn timer), a single item entity is removed.

## Known limits

- Extra vanilla placement rules are **not** checked (sugar cane needs adjacent water, cocoa grows on the side of a jungle log, kelp is underwater, mushrooms need low light...): only the soil list is enforced.
- Planting uses `set_block_by_name` and does not fire `BlockPlaceEvent`: auto-planted plants are invisible to the `growth_delay` tracking.
- Items in unloaded chunks do not age (vanilla behavior) and are only seen once their chunk is loaded.

## Admin commands

Permission `rpumpkin:command.autoplant` (operators by default).

- `/autoplant` or `/autoplant get` — display current settings
- `/autoplant set enabled <true|false>` — toggle the feature (persisted)
- `/autoplant set delay <delay>` — set the planting delay, readable duration (`"5min"`, `"30s"`...; 1 tick to 5 min max, persisted)
- `/autoplant set interval <ticks>` — set the scan interval (persisted)
- `/autoplant seed list` — list all seed rules
- `/autoplant seed add <item> <block> <soil>` — add a seed rule with one soil (persisted)
- `/autoplant seed remove <item>` — remove a seed rule (persisted)
- `/autoplant seed soil add|remove <item> <soil>` — manage the soils of a seed rule (persisted)
- `/autoplant reload` — reload `autoplant.json` from disk
