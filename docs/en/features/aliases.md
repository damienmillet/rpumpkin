# Command aliases (`alias`)

**Feature toggle:** `alias` (enabled by default) — see [Configuration](../configuration.md).

Linux-style command aliases, stored in a server-side config file: `plugins/data/rpumpkin/aliases.json` (created empty on first startup):

```json
{
  "aliases": {
    "salut": "me salutes everyone",
    "home": "tp @s 0 64 0"
  }
}
```

Each key becomes an in-game command `/<key>`. Any arguments typed after the alias are appended to the target command: `/home extra` runs `tp @s 0 64 0 extra`. The target runs through the server command dispatcher **as the original sender**, so the target command's own permissions still apply (no privilege escalation). Recursive aliases are capped at 16 levels.

Alias commands are registered when the plugin loads, so a **new name** added to the file becomes usable after a server restart; the target of an **existing** alias is looked up on every execution, so editing it (or `/alias reload`) takes effect immediately. Names are lowercased and cannot contain spaces, a leading `/`, or collide with the plugin's own commands (`sheet`, `roll`, `me`, `do`, `hrp`, `rp`, `job`, `book`, `sightline`, `alias`, `fallingblocks`, `growthdelay`, `autoplant`, `wakeup`, `storm`, `rpumpkin`).

## Admin commands

Permission `rpumpkin:command.alias.admin` (operators by default). Using aliases themselves requires `rpumpkin:command.alias` (allowed for everyone by default).

- `/alias` or `/alias list` — list aliases and their targets
- `/alias add <name> <command...>` — create/replace an alias (persisted to `aliases.json`)
- `/alias remove <name>` — delete an alias (persisted)
- `/alias reload` — reload `aliases.json` from disk
