# Effet de réveil (`wakeup`)

**Statut : désactivée par défaut.** Port du script Skript « wakeup.sk » : à sa **première connexion de chaque jour**, un joueur se réveille groggy — vitesse de marche réduite, Lenteur sans particules, sprint bloqué, titre/sous-titre et sons — pour une durée configurable en temps réel (3 minutes par défaut).

**Toggle de fonctionnalité :** `wakeup` (désactivée par défaut) — voir [Configuration](../configuration.md).

Deux conditions doivent être réunies pour que la fonctionnalité s'active :

1. `"wakeup": true` dans `config.json` (toggle de fonctionnalité, défaut `false`),
2. `"enabled": true` dans `plugins/data/rpumpkin/wakeup.json` (défaut `false`).

## Configuration

```json
{
  "enabled": true,
  "duration-seconds": 180,
  "walk-speed": 0.14,
  "normal-walk-speed": 0.2,
  "slowness-amplifier": 0,
  "block-sprint": true
}
```

| Champ | Description |
|-------|-------------|
| `enabled` | Interrupteur principal du fichier de fonctionnalité (défaut `false`) |
| `duration-seconds` | Durée de l'effet en secondes (défaut `180` = 3 minutes, bornée entre 1 s et 24 h) |
| `walk-speed` | Vitesse de marche pendant que l'effet est actif (défaut `0.14` = 0.2 vanilla x 0.7, comme dans le script) |
| `normal-walk-speed` | Vitesse de marche restaurée à la fin de l'effet ou quand le joueur part (défaut `0.2`) |
| `slowness-amplifier` | Amplificateur de Lenteur, `0` = Lenteur I (défaut `0`, comme dans le script) |
| `block-sprint` | `true` (défaut) annule les départs de sprint pendant que l'effet est actif, avec un message de rappel |

## Comportement

L'effet démarre sur `PlayerJoinEvent` lorsque le dernier jour de réveil du joueur n'est pas le jour UTC courant : vitesse de marche réduite, Lenteur appliquée, titre (« You wake up... » / sous-titre), son de cloche et message dans le chat. Pendant que l'effet est actif, `PlayerToggleSprintEvent` est **annulé** quand le joueur essaie de sprinter (il ne sprinte jamais réellement). Une tâche différée termine l'effet après `duration-seconds` : vitesse de marche restaurée, Lenteur retirée, message dans le chat et son de montée de niveau. Sur `PlayerLeaveEvent` avec l'effet actif, la tâche de fin est annulée et la vitesse de marche / la Lenteur sont restaurées immédiatement — se reconnecter le même jour ne réapplique pas l'effet.

Les derniers jours de réveil sont persistés dans `plugins/data/rpumpkin/wakeup_data.json` (`{last-day: {<uuid>: <numéro-de-jour-utc>}}`) et rechargés au démarrage — ils survivent aux redémarrages, contrairement à la mémoire volatile de Skript. Le jour est calculé en UTC.

## Commande d'administration

Permission `rpumpkin:command.wakeup` (opérateurs par défaut).

- `/wakeup reload` — recharger `wakeup.json` depuis le disque
