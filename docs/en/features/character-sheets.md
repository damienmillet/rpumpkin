# Character sheets

**Feature toggle:** `sheets` (enabled by default) — see [Configuration](../configuration.md).

Persistent RolePlay character sheets. Each player has a sheet with an RP name, a job and a description, persisted in `plugins/data/rpumpkin/sheets.json` and reloaded on startup.

## Commands

Permission `rpumpkin:command.sheet` (allowed for everyone by default).

- `/sheet` — display your sheet
- `/sheet <player>` — display another player's sheet
- `/sheet set name <name>` — set your character's RP name
- `/sheet set job <job>` — set your character's job
- `/sheet set description <text>` — set your character's backstory/description

The RP name set here is used by the [RP commands](rp-commands.md) (`/me`, `/do`) and the [RP chat](rp-commands.md#rp-chat) instead of the Minecraft username.
