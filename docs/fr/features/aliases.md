# Alias de commandes (`alias`)

**Toggle de fonctionnalité :** `alias` (activée par défaut) — voir [Configuration](../configuration.md).

Alias de commandes de style Linux, stockés dans un fichier de configuration côté serveur : `plugins/data/rpumpkin/aliases.json` (créé vide au premier démarrage) :

```json
{
  "aliases": {
    "salut": "me salue tout le monde",
    "home": "tp @s 0 64 0"
  }
}
```

Chaque clé devient une commande en jeu `/<clé>`. Tout argument tapé après l'alias est ajouté à la commande cible : `/home extra` exécute `tp @s 0 64 0 extra`. La cible s'exécute via le dispatcher de commandes du serveur **en tant qu'expéditeur d'origine**, donc les permissions de la commande cible s'appliquent toujours (pas d'escalade de privilèges). Les alias récursifs sont limités à 16 niveaux.

Les commandes d'alias sont enregistrées au chargement du plugin, donc un **nouveau nom** ajouté au fichier devient utilisable après un redémarrage du serveur ; la cible d'un alias **existant** est recherchée à chaque exécution, donc la modifier (ou `/alias reload`) prend effet immédiatement. Les noms sont mis en minuscules et ne peuvent pas contenir d'espaces, de `/` initial, ni entrer en collision avec les commandes du plugin (`sheet`, `roll`, `me`, `do`, `hrp`, `rp`, `job`, `book`, `sightline`, `alias`, `fallingblocks`, `growthdelay`, `autoplant`, `wakeup`, `storm`, `rpumpkin`).

## Commandes d'administration

Permission `rpumpkin:command.alias.admin` (opérateurs par défaut). L'utilisation des alias eux-mêmes nécessite `rpumpkin:command.alias` (autorisée pour tous par défaut).

- `/alias` ou `/alias list` — lister les alias et leurs cibles
- `/alias add <nom> <commande...>` — créer/remplacer un alias (persisté dans `aliases.json`)
- `/alias remove <nom>` — supprimer un alias (persisté)
- `/alias reload` — recharger `aliases.json` depuis le disque
