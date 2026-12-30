# Commands and permissions

All arguments are required where shown: command trees only attach a handler to the argument node, so a bare `/roll` or `/rp` is rejected by the command dispatcher.

## Player commands

| Command | Description | Feature |
|---------|-------------|---------|
| `/sheet` | Display your character sheet | [Character sheets](features/character-sheets.md) |
| `/sheet <player>` | Display another player's sheet | [Character sheets](features/character-sheets.md) |
| `/sheet set name <name>` | Set your character's RP name | [Character sheets](features/character-sheets.md) |
| `/sheet set job <job>` | Set your character's job | [Character sheets](features/character-sheets.md) |
| `/sheet set description <text>` | Set your character's backstory/description | [Character sheets](features/character-sheets.md) |
| `/roll <faces>` | Roll a die (2 to 1000 faces), result announced to everyone | [RP commands](features/rp-commands.md) |
| `/me <action>` | Describe an action in third person, shown with your RP name | [RP commands](features/rp-commands.md) |
| `/do <event>` | Describe an RP event/state, shown with your RP name | [RP commands](features/rp-commands.md) |
| `/hrp <message>` | Out-of-Character message (Minecraft username), clearly marked | [RP commands](features/rp-commands.md) |
| `/rp <true|false>` | Enable/disable RP mode (RP chat formatting) | [RP commands](features/rp-commands.md) |
| `/job <fermier|mineur>` | Job outfit command (not functional yet) | [Job outfits](features/job-outfits.md) |
| `/book` | List available books | [Books](features/books.md) |
| `/book <id>` | Receive the book in your inventory (first free slot) | [Books](features/books.md) |
| `/book reload` | Reload all books from disk | [Books](features/books.md) |
| `/<alias>` | Run a server-defined command alias | [Aliases](features/aliases.md) |

## Admin commands

All admin commands below are restricted to operators by default (see permissions).

| Command | Description | Feature |
|---------|-------------|---------|
| `/rpumpkin` , `/rpumpkin feature list` | List features and their state | [Configuration](configuration.md) |
| `/rpumpkin feature set <feature> <true|false>` | Enable/disable a feature (persisted) | [Configuration](configuration.md) |
| `/rpumpkin reload` | Reload `config.json` | [Configuration](configuration.md) |
| `/sightline toggle <players...>` | Enable/disable nametag filtering for players (persisted) | [Sightline](features/sightline.md) |
| `/sightline exclude add\|remove\|list <block>` | Blocks that never hide nametags | [Sightline](features/sightline.md) |
| `/sightline include add\|remove\|list <block>` | Blocks that always hide nametags | [Sightline](features/sightline.md) |
| `/sightline set check-interval-ticks <ticks>` | Set check interval (1–1200, persisted) | [Sightline](features/sightline.md) |
| `/sightline set max-distance <blocks>` | Set max visibility distance (persisted) | [Sightline](features/sightline.md) |
| `/sightline set hide-when-sneaking <true|false>` | Toggle sneak hiding (persisted) | [Sightline](features/sightline.md) |
| `/sightline set fov-cone-degrees <degrees>` | Set FOV cone half-angle, 0–180 (persisted) | [Sightline](features/sightline.md) |
| `/sightline set exact-raycast <true|false>` | Toggle exact vs coarse raycast (persisted) | [Sightline](features/sightline.md) |
| `/sightline get` | Display current settings | [Sightline](features/sightline.md) |
| `/sightline reload` | Reload configuration from disk | [Sightline](features/sightline.md) |
| `/alias` , `/alias list` | List aliases and their targets | [Aliases](features/aliases.md) |
| `/alias add <name> <command...>` | Create/replace an alias (persisted) | [Aliases](features/aliases.md) |
| `/alias remove <name>` | Delete an alias (persisted) | [Aliases](features/aliases.md) |
| `/alias reload` | Reload `aliases.json` from disk | [Aliases](features/aliases.md) |
| `/fallingblocks` , `/fallingblocks get` | Display current settings | [Falling blocks](features/falling-blocks.md) |
| `/fallingblocks set enabled <true|false>` | Toggle the feature (persisted) | [Falling blocks](features/falling-blocks.md) |
| `/fallingblocks set support-range <0-16>` | Set default support projection range (persisted) | [Falling blocks](features/falling-blocks.md) |
| `/fallingblocks set max-queue-size <1-4096>` | Set max queue size (persisted) | [Falling blocks](features/falling-blocks.md) |
| `/fallingblocks set max-chain-depth <1-256>` | Set max cascade depth (persisted) | [Falling blocks](features/falling-blocks.md) |
| `/fallingblocks set check-interval-ticks <1-200>` | Set processing interval (persisted) | [Falling blocks](features/falling-blocks.md) |
| `/fallingblocks block add\|remove <block>` | Add/remove a falling block (persisted) | [Falling blocks](features/falling-blocks.md) |
| `/fallingblocks block list` | List configured falling blocks | [Falling blocks](features/falling-blocks.md) |
| `/fallingblocks support add <block> [range]` | Add a support block with optional range (persisted) | [Falling blocks](features/falling-blocks.md) |
| `/fallingblocks support remove <block>` | Remove a support block (persisted) | [Falling blocks](features/falling-blocks.md) |
| `/fallingblocks support list` | List support blocks and their ranges | [Falling blocks](features/falling-blocks.md) |
| `/fallingblocks reload` | Reload `falling_blocks.json` from disk | [Falling blocks](features/falling-blocks.md) |
| `/growthdelay` , `/growthdelay get` | Display current settings and rules | [Growth delay](features/growth-delay.md) |
| `/growthdelay set enabled <true|false>` | Toggle the feature (persisted) | [Growth delay](features/growth-delay.md) |
| `/growthdelay set untracked <allow|block>` | Set behavior for unlisted blocks (persisted) | [Growth delay](features/growth-delay.md) |
| `/growthdelay rule list` | List all rules | [Growth delay](features/growth-delay.md) |
| `/growthdelay rule add <id> <delay> [bone_meal]` | Add a rule (persisted) | [Growth delay](features/growth-delay.md) |
| `/growthdelay rule remove <id>` | Remove a rule (persisted) | [Growth delay](features/growth-delay.md) |
| `/growthdelay rule block add\|remove <rule_id> <block>` | Manage blocks in a rule (persisted) | [Growth delay](features/growth-delay.md) |
| `/growthdelay rule set delay <rule_id> <delay>` | Change a rule's delay (persisted) | [Growth delay](features/growth-delay.md) |
| `/growthdelay rule set bonemeal <rule_id> <true|false>` | Change a rule's bone meal behavior (persisted) | [Growth delay](features/growth-delay.md) |
| `/growthdelay reload` | Reload `growth_delay.json` from disk | [Growth delay](features/growth-delay.md) |
| `/autoplant` , `/autoplant get` | Display current settings | [Autoplant](features/autoplant.md) |
| `/autoplant set enabled <true|false>` | Toggle the feature (persisted) | [Autoplant](features/autoplant.md) |
| `/autoplant set delay <delay>` | Set the planting delay (`"5min"`, `"30s"`...; 1 tick to 5 min max, persisted) | [Autoplant](features/autoplant.md) |
| `/autoplant set interval <ticks>` | Set the scan interval (persisted) | [Autoplant](features/autoplant.md) |
| `/autoplant seed list` | List all seed rules | [Autoplant](features/autoplant.md) |
| `/autoplant seed add <item> <block> <soil>` | Add a seed rule with one soil (persisted) | [Autoplant](features/autoplant.md) |
| `/autoplant seed remove <item>` | Remove a seed rule (persisted) | [Autoplant](features/autoplant.md) |
| `/autoplant seed soil add\|remove <item> <soil>` | Manage the soils of a seed rule (persisted) | [Autoplant](features/autoplant.md) |
| `/autoplant reload` | Reload `autoplant.json` from disk | [Autoplant](features/autoplant.md) |
| `/wakeup reload` | Reload `wakeup.json` from disk | [Wake-up](features/wakeup.md) |
| `/storm add <player> [ban\|warn] [reason...]` | Add a storm target (default type: `warn`) | [Storm](features/storm.md) |
| `/storm remove <player>` | Remove a storm target | [Storm](features/storm.md) |
| `/storm list` | List all storm targets (online and offline) | [Storm](features/storm.md) |
| `/storm reload` | Reload `storm.json` from disk | [Storm](features/storm.md) |

## Permissions

| Node | Description | Default |
|------|-------------|---------|
| `rpumpkin:command.rpumpkin` | Manage rpumpkin configuration (`/rpumpkin`) | Operators |
| `rpumpkin:command.sheet` | Manage your character sheet | Allowed |
| `rpumpkin:command.rp` | RolePlay commands (roll, me, do, hrp, rp) | Allowed |
| `rpumpkin:command.job` | Choose your job outfit | Allowed |
| `rpumpkin:command.book` | Receive a server book | Allowed |
| `rpumpkin:command.sightline` | Manage nametag visibility (`/sightline`) | Operators |
| `rpumpkin:command.alias` | Use command aliases | Allowed |
| `rpumpkin:command.alias.admin` | Manage command aliases (`/alias`) | Operators |
| `rpumpkin:command.fallingblocks` | Manage falling block physics (`/fallingblocks`) | Operators |
| `rpumpkin:command.growthdelay` | Manage plant growth delays (`/growthdelay`) | Operators |
| `rpumpkin:command.autoplant` | Manage automatic seed planting (`/autoplant`) | Operators |
| `rpumpkin:command.wakeup` | Manage the wake-up effect (`/wakeup`) | Operators |
| `rpumpkin:command.storm` | Manage storm sanctions (`/storm`) | Operators |

The plugin also requests permissions to access its data folder (`fs.read.data`, `fs.write.data`).
