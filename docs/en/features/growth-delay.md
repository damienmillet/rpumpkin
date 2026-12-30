# Realistic plant growth delays (`growth_delay`)

**Status: disabled by default.** Port of the Skript "pousse-arbres" script: a player-placed plant listed in the configuration cannot grow until a real-time delay has elapsed since planting (e.g. no tree grows during a 72 h RP event when the delay is 4 days).

**Feature toggle:** `growth_delay` (disabled by default) — see [Configuration](../configuration.md).

Two gates must be open for the feature to activate:

1. `"growth_delay": true` in `config.json` (feature toggle, default `false`),
2. `"enabled": true` in `plugins/data/rpumpkin/growth_delay.json` (default `false`).

## Configuration

```json
{
  "enabled": true,
  "untracked": "allow",
  "rules": [
    { "id": "trees", "blocks": ["minecraft:oak_sapling", "..."], "delay": "4d", "bone_meal": false },
    { "id": "crops", "blocks": ["minecraft:wheat", "..."], "delay": "1d", "bone_meal": false },
    { "id": "other_plants", "blocks": ["minecraft:sugar_cane", "..."], "delay": "1d", "bone_meal": false }
  ]
}
```

| Field | Description |
|-------|-------------|
| `enabled` | Master switch for the feature file (default `false`) |
| `untracked` | `"allow"` (default) leaves unlisted blocks (natural generation...) on vanilla behavior; `"block"` cancels their growth server-wide — use with care |
| `rules[].id` | Unique rule id (used in logs) |
| `rules[].blocks` | Tracked block IDs (`minecraft:` prefix optional); extensible by hand, no recompile |
| `rules[].delay` | Readable duration (`s`, `min`, `h`, `d`, combinable like `"1d12h"`; bare number = seconds), parsed to seconds; `"0s"` = inert rule |
| `rules[].bone_meal` | `false` (default): bone meal is subject to the same delay (blocked until it elapsed, then allowed); `true`: bone meal stays vanilla instant and bypasses the delay |

## Behaviour

The delay runs **from planting** in real time (wall clock), for all plants including incremental ones (crops...): growth is blocked until the delay elapsed, then vanilla growth resumes freely. Plantings are persisted in `plugins/data/rpumpkin/growth_delay_data.json` (`{world, x, y, z, block, planted_at}`) and reloaded on startup — they survive restarts, unlike Skript's volatile memory. Broken plants are untracked; a plant consumed by growth (sapling -> tree) is untracked too.

**Enforcement** (Pumpkin `0.3.1+26.4.1-26.70`): `StructureGrowEvent` (saplings -> trees, mangrove propagule, giant mushrooms; covers random tick AND bone meal — the event carries no world, so the plugin resolves the tracked planting by position, checking each candidate world's block state), `BlockGrowEvent` (crop random-tick growth: wheat, carrots, potatoes, beetroots, torchflower), `BlockFertilizeEvent` (bone meal for every plant; cancelling also prevents bone meal consumption).

## Known limits

- Random-tick growth of sugar cane, cactus, bamboo, kelp, cocoa, vines, nether wart, sweet berry bushes and melon/pumpkin stems emits no event in this Pumpkin version: only their bone meal growth can be delayed. Listed blocks without a known random-tick event log a warning at load/reload. Covering their random ticks requires an upstream Pumpkin-MC/Pumpkin PR.
- The sapling stage 0 -> 1 transition does not fire `StructureGrowEvent` (cosmetic only).

## Admin commands

Permission `rpumpkin:command.growthdelay` (operators by default).

- `/growthdelay` or `/growthdelay get` — display current settings and rules
- `/growthdelay set enabled <true|false>` — toggle the feature (persisted)
- `/growthdelay set untracked <allow|block>` — set behavior for unlisted blocks (persisted)
- `/growthdelay rule list` — list all rules
- `/growthdelay rule add <id> <delay> [bone_meal]` — add a rule (persisted)
- `/growthdelay rule remove <id>` — remove a rule (persisted)
- `/growthdelay rule block add|remove <rule_id> <block>` — manage blocks in a rule (persisted)
- `/growthdelay rule set delay <rule_id> <delay>` — change a rule's delay (persisted)
- `/growthdelay rule set bonemeal <rule_id> <true|false>` — change a rule's bone meal behavior (persisted)
- `/growthdelay reload` — reload `growth_delay.json` from disk
