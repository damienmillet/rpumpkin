# Commandes RolePlay et chat RP

**Toggles de fonctionnalité :** `rp_commands` et `chat_rp` (activés par défaut) — voir [Configuration](../configuration.md).

## Commandes

Permission `rpumpkin:command.rp` (autorisée pour tous par défaut). Tous les arguments sont obligatoires : un `/roll` ou `/rp` seul est rejeté par le dispatcher de commandes.

- `/roll <faces>` — lancer un dé (2 à 1000 faces), résultat annoncé à tout le monde
- `/me <action>` — décrire une action à la troisième personne (« * Jean frappe * »), affichée avec votre nom RP
- `/do <événement>` — décrire un événement/état RP, affiché avec votre nom RP
- `/hrp <message>` — message hors personnage (nom Minecraft), clairement identifié
- `/rp <true|false>` — activer/désactiver le mode RP

`/me` et `/do` utilisent le nom RP de votre [fiche de personnage](character-sheets.md) lorsqu'il est défini, à la place du nom Minecraft.

## Chat RP

Lorsque le mode RP est activé (via `/rp true`), les messages de chat du joueur sont automatiquement formatés en `[RP] <NomRP> : message`, en utilisant le nom de la fiche à la place du nom Minecraft.
