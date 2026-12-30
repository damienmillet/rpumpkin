# Plantation automatique des graines tombées (`autoplant`)

**Statut : désactivée par défaut.** Un objet graine tombé (pousse, graine de culture...) qui repose sur un sol compatible pendant `delay-ticks` (défaut 6000 ticks = 5 minutes, le délai de désapparition vanilla des objets) **se plante tout seul au lieu de disparaître** : un objet est consommé et le bloc de plante apparaît. Les graines de cultures (blé, carotte, pomme de terre...) ne se plantent que sur de la **terre labourée**, les pousses d'arbres sur de la terre/herbe, le cactus sur du sable, etc. — chaque règle de graine déclare ses `soils` acceptés.

**Toggle de fonctionnalité :** `autoplant` (désactivée par défaut) — voir [Configuration](../configuration.md).

Deux conditions doivent être réunies pour que la fonctionnalité s'active :

1. `"autoplant": true` dans `config.json` (toggle de fonctionnalité, défaut `false`),
2. `"enabled": true` dans `plugins/data/rpumpkin/autoplant.json` (défaut `false`).

## Configuration

```json
{
  "enabled": true,
  "delay-ticks": 6000,
  "check-interval-ticks": 20,
  "seeds": {
    "minecraft:wheat_seeds": { "block": "minecraft:wheat", "soils": ["minecraft:farmland"] },
    "minecraft:oak_sapling": { "block": "minecraft:oak_sapling", "soils": ["minecraft:grass_block", "minecraft:dirt"] }
  }
}
```

| Champ | Description |
|-------|-------------|
| `enabled` | Interrupteur principal du fichier de fonctionnalité (défaut `false`) |
| `delay-ticks` | Âge de l'objet (en ticks) auquel il se plante ; doit rester `<= 6000` (la désapparition vanilla a lieu à 6000 ticks, donc un délai plus long ne peut jamais se déclencher). Défaut `6000` (5 min) |
| `check-interval-ticks` | Intervalle entre les passes de scan (défaut `20` = 1 s) |
| `seeds` | Table identifiant d'objet -> `{ "block": <bloc planté>, "soils": [<blocs de sol acceptés>] }` ; le fichier par défaut couvre les pousses (tous les types d'arbres), les graines de cultures (terre labourée uniquement), la verrues du Nether, le cactus, le bambou, la canne à sucre et les baies sucrées ; extensible à la main ou via les commandes, sans recompilation |

## Comportement

Toutes les `check-interval-ticks`, tous les mondes chargés sont scannés à la recherche d'entités d'objets tombés. Un objet est éligible lorsque son âge atteint `delay-ticks - check-interval-ticks` — la plantation a lieu dans la fenêtre juste **avant** la désapparition vanilla, donc l'objet ne disparaît jamais avant d'avoir eu sa chance de se planter (les scans sont périodiques avec la même période que la longueur de la fenêtre, donc chaque objet éligible est vu au moins une fois dans sa fenêtre). L'objet doit reposer au sol, sur un sol listé, avec un bloc remplaçable (air...) à la position de plantation. En cas de succès, le bloc de plante est placé (état par défaut, ex. âge 0 pour une culture) et **un** objet est consommé : une pile est décrémentée (le reste garde son timer de désapparition vanilla), une entité d'objet unique est supprimée.

## Limites connues

- Les règles de placement vanilla supplémentaires ne sont **pas** vérifiées (la canne à sucre nécessite de l'eau adjacente, le cacao pousse sur le côté d'un tronc de jungle, le kelp est sous l'eau, les champignons nécessitent une lumière faible...) : seule la liste des sols est appliquée.
- La plantation utilise `set_block_by_name` et n'émet pas `BlockPlaceEvent` : les plantes auto-plantées sont invisibles pour le suivi `growth_delay`.
- Les objets dans des chunks non chargés ne vieillissent pas (comportement vanilla) et ne sont vus qu'une fois leur chunk chargé.

## Commandes d'administration

Permission `rpumpkin:command.autoplant` (opérateurs par défaut).

- `/autoplant` ou `/autoplant get` — afficher les paramètres actuels
- `/autoplant set enabled <true|false>` — activer/désactiver la fonctionnalité (persisté)
- `/autoplant set delay <délai>` — définir le délai de plantation, durée lisible (`"5min"`, `"30s"`... ; 1 tick à 5 min max, persisté)
- `/autoplant set interval <ticks>` — définir l'intervalle de scan (persisté)
- `/autoplant seed list` — lister toutes les règles de graines
- `/autoplant seed add <item> <bloc> <sol>` — ajouter une règle de graine avec un sol (persisté)
- `/autoplant seed remove <item>` — supprimer une règle de graine (persisté)
- `/autoplant seed soil add|remove <item> <sol>` — gérer les sols d'une règle de graine (persisté)
- `/autoplant reload` — recharger `autoplant.json` depuis le disque
