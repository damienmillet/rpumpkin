# Fiches de personnage

**Toggle de fonctionnalité :** `sheets` (activée par défaut) — voir [Configuration](../configuration.md).

Fiches de personnage RolePlay persistantes. Chaque joueur possède une fiche avec un nom RP, un métier et une description, persistée dans `plugins/data/rpumpkin/sheets.json` et rechargée au démarrage.

## Commandes

Permission `rpumpkin:command.sheet` (autorisée pour tous par défaut).

- `/sheet` — afficher votre fiche
- `/sheet <joueur>` — afficher la fiche d'un autre joueur
- `/sheet set name <nom>` — définir le nom RP de votre personnage
- `/sheet set job <métier>` — définir le métier de votre personnage
- `/sheet set description <texte>` — définir l'histoire/description de votre personnage

Le nom RP défini ici est utilisé par les [commandes RP](rp-commands.md) (`/me`, `/do`) et le [chat RP](rp-commands.md#chat-rp) à la place du nom Minecraft.
