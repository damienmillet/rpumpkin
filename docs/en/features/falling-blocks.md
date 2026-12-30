# Experimental falling blocks (`falling_blocks`)

**Status: experimental, disabled by default.** Configured full-cube blocks fall when the block below them is removed, mimicking sand/gravel behavior without modifying Pumpkin.

**Feature toggle:** `falling_blocks` (disabled by default) — see [Configuration](../configuration.md).

Two gates must be open for the feature to activate:

1. `"falling_blocks": true` in `config.json` (feature toggle, default `false`),
2. `"enabled": true` in `plugins/data/rpumpkin/falling_blocks.json` (feature-specific config, default `false`).

## Configuration

```json
{
  "enabled": false,
  "blocks": ["minecraft:raw_iron_block"],
  "support-blocks": {
    "minecraft:oak_stairs": 2,
    "minecraft:stone_stairs": 5
  },
  "support-range": 2,
  "max-queue-size": 256,
  "max-chain-depth": 64,
  "check-interval-ticks": 2
}
```

| Field | Description |
|-------|-------------|
| `enabled` | Master switch for the feature (default `false`) |
| `blocks` | Block IDs eligible for falling (default: `["minecraft:raw_iron_block"]`) |
| `support-blocks` | Map of block ID → individual projection range, so each material can be a different beam (default: `{}`); a plain list of block IDs is also accepted, each entry then using `support-range` |
| `support-range` | Default horizontal range (square area) for support blocks not listed in `support-blocks`, including auto-detected upside-down stairs (default `2`, max `16`, `0` = no projection) |
| `max-queue-size` | Maximum number of positions waiting in the queue (default `256`, max `4096`) |
| `max-chain-depth` | Maximum cascade depth when a landing triggers further falls (default `64`, max `256`) |
| `check-interval-ticks` | Tick interval between queue processing passes (default `2`) |

## How it works

`BlockPlaceEvent` and `BlockPhysicsEvent` handlers detect configured blocks that lose their support. Detected positions are pushed into a bounded, deduplicated queue processed on server ticks. Conversion sets the block to air (no drops) then summons a `minecraft:falling_block` entity via `execute_command` with block state NBT — the plugin API has no direct method for arbitrary falling block states (generic falling entities are created as sand).

**Gravel behavior:** a configured block falls when the block directly below is air/replaceable, and stays when any solid block is below. Normal building is unaffected.

**Support blocks:** support blocks never fall themselves (even if listed in `blocks`) and hold the falling blocks **above them** within their projection range horizontally (square area). A support block is:

- a block listed in `support-blocks`, using its configured range, or
- an **upside-down stair** (base towards the sky, `half=top`), whatever its material — detected automatically via block state properties, using its `support-blocks` range when listed, else the default `support-range`.

This enables **overhangs** without bridling creativity: place a beam of upside-down stairs under the edge of a structure, and the falling blocks above it stay in place within the beam's range, even with air below them. Each material can have its own range — e.g. oak stairs project 2 blocks, stone stairs 5 — so stronger materials make longer beams. Example with range 2: one stair at the wall holds a 5x5 area of falling blocks on the level above.

## Known limitations

- Conversion is **not atomic**: if the summon command fails after the block was removed, the block is lost.
- Command feedback may reach the console and operators.
- Validate on a disposable world: landing block identity, chain/queue limits, rollback scenarios, custom dimensions, chunk unloads, and restarts during a fall.

## Admin commands

Permission `rpumpkin:command.fallingblocks` (operators by default).

- `/fallingblocks` or `/fallingblocks get` — display current settings
- `/fallingblocks set enabled <true|false>` — toggle the feature (persisted)
- `/fallingblocks set support-range <0-16>` — set default support projection range (persisted)
- `/fallingblocks set max-queue-size <1-4096>` — set max queue size (persisted)
- `/fallingblocks set max-chain-depth <1-256>` — set max cascade depth (persisted)
- `/fallingblocks set check-interval-ticks <1-200>` — set processing interval (persisted)
- `/fallingblocks block add|remove <block>` — add/remove a falling block (persisted)
- `/fallingblocks block list` — list configured falling blocks
- `/fallingblocks support add <block> [range]` — add a support block with optional range (persisted)
- `/fallingblocks support remove <block>` — remove a support block (persisted)
- `/fallingblocks support list` — list support blocks and their ranges
- `/fallingblocks reload` — reload `falling_blocks.json` from disk
