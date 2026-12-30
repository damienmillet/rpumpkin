# RolePlay commands and RP chat

**Feature toggles:** `rp_commands` and `chat_rp` (both enabled by default) — see [Configuration](../configuration.md).

## Commands

Permission `rpumpkin:command.rp` (allowed for everyone by default). All arguments are required: a bare `/roll` or `/rp` is rejected by the command dispatcher.

- `/roll <faces>` — roll a die (2 to 1000 faces), result announced to everyone
- `/me <action>` — describe an action in third person ("* Jean hits *"), shown with your RP name
- `/do <event>` — describe an RP event/state, shown with your RP name
- `/hrp <message>` — Out-of-Character message (Minecraft username), clearly marked
- `/rp <true|false>` — enable/disable RP mode

`/me` and `/do` use the RP name from your [character sheet](character-sheets.md) when set, instead of the Minecraft username.

## RP chat

When RP mode is enabled (via `/rp true`), the player's chat messages are automatically formatted as `[RP] <RPName>: message`, using the sheet name instead of the Minecraft username.
