# Blocs qui tombent expérimental (`falling_blocks`)

**Statut : expérimental, désactivé par défaut.** Les blocs cubes complets configurés tombent lorsque le bloc en dessous d'eux est retiré, imitant le comportement du sable/gravier sans modifier Pumpkin.

**Toggle de fonctionnalité :** `falling_blocks` (désactivée par défaut) — voir [Configuration](../configuration.md).

Deux conditions doivent être réunies pour que la fonctionnalité s'active :

1. `"falling_blocks": true` dans `config.json` (toggle de fonctionnalité, défaut `false`),
2. `"enabled": true` dans `plugins/data/rpumpkin/falling_blocks.json` (configuration spécifique, défaut `false`).

## Configuration

```json
{
  "enabled": false,
  "blocks": ["minecraft:raw_iron_block"],
  "support-blocks": {
    "minecraft:oak_stairs": 2,
    "minecraft:stone_stairs": 5
  },
  "support-range": 2,
  "max-queue-size": 256,
  "max-chain-depth": 64,
  "check-interval-ticks": 2
}
```

| Champ | Description |
|-------|-------------|
| `enabled` | Interrupteur principal de la fonctionnalité (défaut `false`) |
| `blocks` | Identifiants de blocs éligibles à la chute (défaut : `["minecraft:raw_iron_block"]`) |
| `support-blocks` | Table identifiant de bloc → portée de projection individuelle, pour que chaque matériau puisse être une poutre différente (défaut : `{}`) ; une simple liste d'identifiants de blocs est aussi acceptée, chaque entrée utilisant alors `support-range` |
| `support-range` | Portée horizontale par défaut (zone carrée) pour les blocs supports non listés dans `support-blocks`, y compris les escaliers inversés détectés automatiquement (défaut `2`, max `16`, `0` = pas de projection) |
| `max-queue-size` | Nombre maximal de positions en attente dans la file (défaut `256`, max `4096`) |
| `max-chain-depth` | Profondeur maximale de cascade lorsqu'un atterrissage déclenche d'autres chutes (défaut `64`, max `256`) |
| `check-interval-ticks` | Intervalle en ticks entre les passes de traitement de la file (défaut `2`) |

## Fonctionnement

Les gestionnaires `BlockPlaceEvent` et `BlockPhysicsEvent` détectent les blocs configurés qui perdent leur support. Les positions détectées sont poussées dans une file bornée et dédupliquée, traitée sur les ticks du serveur. La conversion met le bloc en air (sans drop) puis invoque une entité `minecraft:falling_block` via `execute_command` avec le NBT de l'état du bloc — l'API plugin n'a pas de méthode directe pour des états de blocs qui tombent arbitraires (les entités génériques sont créées en sable).

**Comportement gravier :** un bloc configuré tombe lorsque le bloc directement en dessous est de l'air/remplaçable, et reste en place lorsque n'importe quel bloc solide est en dessous. Construire normalement n'est pas affecté.

**Blocs supports :** les blocs supports ne tombent jamais eux-mêmes (même s'ils sont listés dans `blocks`) et maintiennent les blocs qui tombent **au-dessus d'eux** dans leur portée de projection horizontale (zone carrée). Un bloc support est :

- un bloc listé dans `support-blocks`, utilisant sa portée configurée, ou
- un **escalier inversé** (base vers le ciel, `half=top`), quel que soit son matériau — détecté automatiquement via les propriétés d'état du bloc, utilisant sa portée `support-blocks` lorsqu'il est listé, sinon le `support-range` par défaut.

Cela permet des **surplombs** sans brider la créativité : placez une poutre d'escaliers inversés sous le bord d'une structure, et les blocs qui tombent au-dessus restent en place dans la portée de la poutre, même avec de l'air en dessous. Chaque matériau peut avoir sa propre portée — ex. les escaliers en chêne projettent 2 blocs, ceux en pierre 5 — donc les matériaux plus résistants font des poutres plus longues. Exemple avec une portée de 2 : un escalier au mur maintient une zone 5x5 de blocs qui tombent au niveau au-dessus.

## Limites connues

- La conversion n'est **pas atomique** : si la commande d'invocation échoue après que le bloc a été retiré, le bloc est perdu.
- Le retour de la commande peut atteindre la console et les opérateurs.
- Validez sur un monde jetable : identité du bloc à l'atterrissage, limites de chaîne/file, scénarios de rollback, dimensions personnalisées, déchargements de chunks et redémarrages pendant une chute.

## Commandes d'administration

Permission `rpumpkin:command.fallingblocks` (opérateurs par défaut).

- `/fallingblocks` ou `/fallingblocks get` — afficher les paramètres actuels
- `/fallingblocks set enabled <true|false>` — activer/désactiver la fonctionnalité (persisté)
- `/fallingblocks set support-range <0-16>` — définir la portée de projection par défaut des supports (persisté)
- `/fallingblocks set max-queue-size <1-4096>` — définir la taille maximale de la file (persisté)
- `/fallingblocks set max-chain-depth <1-256>` — définir la profondeur maximale des cascades (persisté)
- `/fallingblocks set check-interval-ticks <1-200>` — définir l'intervalle de traitement (persisté)
- `/fallingblocks block add|remove <bloc>` — ajouter/retirer un bloc qui tombe (persisté)
- `/fallingblocks block list` — lister les blocs qui tombent configurés
- `/fallingblocks support add <bloc> [portée]` — ajouter un bloc support avec portée optionnelle (persisté)
- `/fallingblocks support remove <bloc>` — retirer un bloc support (persisté)
- `/fallingblocks support list` — lister les blocs supports et leurs portées
- `/fallingblocks reload` — recharger `falling_blocks.json` depuis le disque
