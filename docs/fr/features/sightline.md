# Ligne de vue des nametags (`sightline`)

**Toggle de fonctionnalité :** `sightline` (activée par défaut) — voir [Configuration](../configuration.md).

Les nametags ne sont visibles que lorsque la ligne de vue entre les yeux des deux joueurs est dégagée — par observateur (chaque joueur a son propre scoreboard avec une équipe masquée, `nametag-visibility = never`), sur le même principe que VisTag sur Paper. Les blocs transparents (verre, feuilles, eau...) ne cachent pas les nametags ; seuls les cubes opaques complets le font, sauf configuration contraire.

> **Note :** le masquage par observateur repose sur le scoreboard du protocole Java, donc les joueurs Bedrock ne sont pas concernés.

## Fonctionnement

Toutes les `check-interval-ticks`, chaque paire de joueurs dans le même monde est réévaluée (toggle admin, masquage en mode accroupi, distance maximale, cône de vision optionnel, ligne de vue) et ajoutée/retirée de l'équipe masquée de l'observateur.

- **Raycast exact** sur les formes de collision des blocs (formes voxel, intersection segment-boîte), avec un mode grossier plus rapide (`exact-raycast: false`).
- Priorité : `excluded` > `included` > comportement par défaut (cube opaque complet). Les identifiants de blocs acceptent à la fois `glass` et `minecraft:glass`.

## Configuration

Les paramètres sont persistés dans `plugins/data/rpumpkin/sightline.json` (créé avec les valeurs par défaut au premier démarrage) :

```json
{
  "check-interval-ticks": 10,
  "max-distance": 64,
  "hide-when-sneaking": true,
  "fov-cone-degrees": 0,
  "exact-raycast": true,
  "excluded": [],
  "included": [],
  "toggled-off-players": []
}
```

| Champ | Description |
|-------|-------------|
| `check-interval-ticks` | Intervalle en ticks entre les réévaluations de visibilité |
| `max-distance` | Distance maximale de visibilité en blocs |
| `hide-when-sneaking` | Masquer les nametags des joueurs accroupis |
| `fov-cone-degrees` | Demi-angle du cône de vision (0 = désactivé, pas de vérification de cône) |
| `exact-raycast` | `true` = raycast voxel exact, `false` = mode grossier plus rapide |
| `excluded` | Blocs qui ne cachent jamais les nametags (priorité la plus haute) |
| `included` | Blocs qui cachent toujours les nametags, même transparents |
| `toggled-off-players` | Joueurs pour lesquels le filtrage est désactivé (persisté via `/sightline toggle`) |

## Commandes d'administration

Permission `rpumpkin:command.sightline` (opérateurs par défaut).

- `/sightline toggle <joueurs...>` — activer/désactiver le filtrage des nametags pour des joueurs (persisté)
- `/sightline exclude add|remove|list <bloc>` — blocs qui ne cachent jamais les nametags (priorité la plus haute)
- `/sightline include add|remove|list <bloc>` — blocs qui cachent toujours les nametags, même transparents
- `/sightline set check-interval-ticks <ticks>` — définir l'intervalle de vérification (1–1200, persisté)
- `/sightline set max-distance <blocs>` — définir la distance maximale de visibilité (persisté)
- `/sightline set hide-when-sneaking <true|false>` — basculer le masquage en mode accroupi (persisté)
- `/sightline set fov-cone-degrees <degrés>` — définir le demi-angle du cône de vision, 0–180 (persisté)
- `/sightline set exact-raycast <true|false>` — basculer entre raycast exact et grossier (persisté)
- `/sightline get` — afficher les paramètres actuels
- `/sightline reload` — recharger la configuration depuis le disque
