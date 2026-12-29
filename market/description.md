RPumpkin adds RolePlay building blocks to a Pumpkin server through a single WebAssembly plugin.

- **Persistent character sheets** — each player defines a character (RP name, job, backstory), stored server-side in `plugins/data/rpumpkin/sheets.json` and reloaded on startup.
- **Formatted RP chat** — when RP mode is enabled, chat messages are displayed as `[RP] <RPName>: message`, using the character name instead of the Minecraft username.
- **RP actions** — dice rolls announced to everyone, third-person action descriptions, event/state announcements, and clearly marked out-of-character messages.
- **Job outfits** — composite skins (the player's head merged onto an outfit body) generated from server-side PNG files.
- **Configurable books** — every JSON file dropped into `plugins/data/rpumpkin/books/` becomes an in-game book (title, author, pages, legacy color codes), with no recompilation needed.
- **Nametag line of sight** — nametags are only visible when the line of sight between two players' eyes is clear, evaluated per viewer with an exact raycast on block collision shapes; max distance, sneak hiding, FOV cone and block include/exclude lists are configurable.
- **Command aliases** — Linux-style aliases defined in a server-side JSON file, executed as the original sender so the target command's own permissions still apply.
- **Automatic seed planting** (disabled by default) — a dropped seed item (sapling, crop seed...) lying on a compatible soil for 5 minutes plants itself instead of despawning; crop seeds require farmland, each seed rule declares its accepted soils.

Each feature can be enabled or disabled individually via `plugins/data/rpumpkin/config.json`: a disabled feature is completely absent from the server until re-enabled, while its persisted data is kept. Player-facing messages are internationalized (English and French, resolved per player from their client locale). A single `rpumpkin.wasm` (wasm32-wasip3) runs on every architecture supported by the Pumpkin server — x86_64 and ARM64 alike.
