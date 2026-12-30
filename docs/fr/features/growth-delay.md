# Délais de pousse réalistes des plantes (`growth_delay`)

**Statut : désactivée par défaut.** Port du script Skript « pousse-arbres » : une plante placée par un joueur et listée dans la configuration ne peut pas pousser tant qu'un délai en temps réel ne s'est pas écoulé depuis la plantation (ex. aucun arbre ne pousse pendant un événement RP de 72 h lorsque le délai est de 4 jours).

**Toggle de fonctionnalité :** `growth_delay` (désactivée par défaut) — voir [Configuration](../configuration.md).

Deux conditions doivent être réunies pour que la fonctionnalité s'active :

1. `"growth_delay": true` dans `config.json` (toggle de fonctionnalité, défaut `false`),
2. `"enabled": true` dans `plugins/data/rpumpkin/growth_delay.json` (défaut `false`).

## Configuration

```json
{
  "enabled": true,
  "untracked": "allow",
  "rules": [
    { "id": "trees", "blocks": ["minecraft:oak_sapling", "..."], "delay": "4d", "bone_meal": false },
    { "id": "crops", "blocks": ["minecraft:wheat", "..."], "delay": "1d", "bone_meal": false },
    { "id": "other_plants", "blocks": ["minecraft:sugar_cane", "..."], "delay": "1d", "bone_meal": false }
  ]
}
```

| Champ | Description |
|-------|-------------|
| `enabled` | Interrupteur principal du fichier de fonctionnalité (défaut `false`) |
| `untracked` | `"allow"` (défaut) laisse les blocs non listés (génération naturelle...) sur le comportement vanilla ; `"block"` annule leur pousse sur tout le serveur — à utiliser avec prudence |
| `rules[].id` | Identifiant unique de la règle (utilisé dans les logs) |
| `rules[].blocks` | Identifiants de blocs suivis (préfixe `minecraft:` optionnel) ; extensible à la main, sans recompilation |
| `rules[].delay` | Durée lisible (`s`, `min`, `h`, `d`, combinables comme `"1d12h"` ; nombre seul = secondes), convertie en secondes ; `"0s"` = règle inerte |
| `rules[].bone_meal` | `false` (défaut) : la poudre d'os est soumise au même délai (bloquée jusqu'à son écoulement, puis autorisée) ; `true` : la poudre d'os reste instantanée vanilla et contourne le délai |

## Comportement

Le délai court **depuis la plantation** en temps réel (horloge murale), pour toutes les plantes y compris celles à pousse incrémentale (cultures...) : la pousse est bloquée jusqu'à l'écoulement du délai, puis la pousse vanilla reprend librement. Les plantations sont persistées dans `plugins/data/rpumpkin/growth_delay_data.json` (`{world, x, y, z, block, planted_at}`) et rechargées au démarrage — elles survivent aux redémarrages, contrairement à la mémoire volatile de Skript. Les plantes cassées ne sont plus suivies ; une plante consommée par la pousse (pousse -> arbre) ne l'est plus non plus.

**Application** (Pumpkin `0.3.1+26.4.1-26.70`) : `StructureGrowEvent` (pousses -> arbres, propagule de palétuvier, champignons géants ; couvre le tick aléatoire ET la poudre d'os — l'événement ne porte pas de monde, donc le plugin résout la plantation suivie par position, en vérifiant l'état du bloc de chaque monde candidat), `BlockGrowEvent` (pousse par tick aléatoire des cultures : blé, carottes, pommes de terre, betteraves, torchefleure), `BlockFertilizeEvent` (poudre d'os pour toutes les plantes ; l'annuler empêche aussi la consommation de la poudre d'os).

## Limites connues

- La pousse par tick aléatoire de la canne à sucre, du cactus, du bambou, du kelp, du cacao, des lianes, de la verrues du Nether, des baies sucrées et des tiges de melon/citrouille n'émet aucun événement dans cette version de Pumpkin : seule leur pousse à la poudre d'os peut être retardée. Les blocs listés sans événement de tick aléatoire connu journalisent un avertissement au chargement/rechargement. Couvrir leurs ticks aléatoires nécessite une PR en amont sur Pumpkin-MC/Pumpkin.
- La transition du stade 0 -> 1 de la pousse n'émet pas `StructureGrowEvent` (purement cosmétique).

## Commandes d'administration

Permission `rpumpkin:command.growthdelay` (opérateurs par défaut).

- `/growthdelay` ou `/growthdelay get` — afficher les paramètres et règles actuelles
- `/growthdelay set enabled <true|false>` — activer/désactiver la fonctionnalité (persisté)
- `/growthdelay set untracked <allow|block>` — définir le comportement pour les blocs non listés (persisté)
- `/growthdelay rule list` — lister toutes les règles
- `/growthdelay rule add <id> <délai> [bone_meal]` — ajouter une règle (persisté)
- `/growthdelay rule remove <id>` — supprimer une règle (persisté)
- `/growthdelay rule block add|remove <rule_id> <bloc>` — gérer les blocs d'une règle (persisté)
- `/growthdelay rule set delay <rule_id> <délai>` — changer le délai d'une règle (persisté)
- `/growthdelay rule set bonemeal <rule_id> <true|false>` — changer le comportement « poudre d'os » d'une règle (persisté)
- `/growthdelay reload` — recharger `growth_delay.json` depuis le disque
