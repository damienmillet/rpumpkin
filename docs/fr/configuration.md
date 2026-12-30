# Configuration

## Activation des fonctionnalités

Chaque fonctionnalité du plugin peut être activée ou désactivée via `plugins/data/rpumpkin/config.json`, créé automatiquement avec les valeurs par défaut au premier démarrage :

```json
{
  "features": {
    "sheets": true,
    "chat_rp": true,
    "rp_commands": true,
    "job": true,
    "books": true,
    "sightline": true,
    "alias": true,
    "falling_blocks": false,
    "growth_delay": false,
    "autoplant": false,
    "wakeup": false,
    "storm": false
  }
}
```

| Clé | Fonctionnalité contrôlée |
|-----|--------------------------|
| `sheets` | Fiches de personnage (`/sheet`, persistance `sheets.json`) |
| `chat_rp` | Formatage du chat RP (gestionnaire d'événement) |
| `rp_commands` | Commandes `/roll`, `/me`, `/do`, `/hrp`, `/rp` |
| `job` | Commande `/job` et tenues |
| `books` | Commande `/book` et livres du serveur |
| `sightline` | Nametags visibles uniquement en ligne de vue (`/sightline`) |
| `alias` | Alias de commandes configurables (`aliases.json`, `/alias`) |
| `falling_blocks` | Physique expérimentale des blocs qui tombent (`falling_blocks.json`, `/fallingblocks`) — **désactivée par défaut** |
| `growth_delay` | Délais de pousse réalistes des plantes (`growth_delay.json`, `/growthdelay`) — **désactivée par défaut** |
| `autoplant` | Plantation automatique des graines tombées (`autoplant.json`, `/autoplant`) — **désactivée par défaut** |
| `wakeup` | Effet de lenteur au réveil à la première connexion du jour (`wakeup.json`, `/wakeup`) — **désactivée par défaut** |
| `storm` | Sanction RP « orage de Zeus » (`storm.json`, `/storm`) — **désactivée par défaut** |

**Toutes les commandes et tous les gestionnaires d'événements sont enregistrés au démarrage, quelle que soit la configuration.** Chaque gestionnaire vérifie l'état de la fonctionnalité à l'exécution : les commandes d'une fonctionnalité désactivée répondent par un message d'erreur et ses gestionnaires d'événements ne font rien. Cela signifie que **les changements de configuration prennent effet immédiatement, sans redémarrage du serveur**.

Certaines fonctionnalités ont une seconde condition : en plus du toggle dans `config.json`, leur propre fichier de configuration possède un drapeau `enabled` (faux par défaut). C'est le cas de `falling_blocks`, `growth_delay`, `autoplant`, `wakeup` et `storm` — voir la page de chaque fonctionnalité pour les détails.

## `/rpumpkin` — gestion des fonctionnalités à chaud

Commande d'administration (permission `rpumpkin:command.rpumpkin`, opérateurs par défaut) :

- `/rpumpkin` ou `/rpumpkin feature list` — lister toutes les fonctionnalités avec leur état actuel
- `/rpumpkin feature set <feature> <true|false>` — activer/désactiver une fonctionnalité (persisté dans `config.json`, effet immédiat)
- `/rpumpkin reload` — recharger `config.json` depuis le disque

## Fichiers de configuration par fonctionnalité

La plupart des fonctionnalités stockent leurs paramètres dans un fichier JSON dédié dans `plugins/data/rpumpkin/` et fournissent des commandes d'administration pour les modifier à chaud (persisté, sans redémarrage). Chaque page de fonctionnalité documente son fichier et ses commandes :

- [Sightline](features/sightline.md) — `sightline.json`
- [Alias](features/aliases.md) — `aliases.json`
- [Blocs qui tombent](features/falling-blocks.md) — `falling_blocks.json`
- [Délai de pousse](features/growth-delay.md) — `growth_delay.json`
- [Autoplant](features/autoplant.md) — `autoplant.json`
- [Réveil](features/wakeup.md) — `wakeup.json`
- [Orage](features/storm.md) — `storm.json`
- [Livres](features/books.md) — `books/*.json`
