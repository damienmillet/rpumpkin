# Sanction RP « orage de Zeus » (`storm`)

**Statut : désactivée par défaut.** Port du script Skript « orage » : un administrateur marque un joueur comme cible de l'orage, et la prochaine fois que ce joueur se tient à l'extérieur (ciel visible au-dessus de lui), Zeus le frappe de foudre.

**Toggle de fonctionnalité :** `storm` (désactivée par défaut) — voir [Configuration](../configuration.md).

Deux conditions doivent être réunies pour que la fonctionnalité s'active :

1. `"storm": true` dans `config.json` (toggle de fonctionnalité, défaut `false`),
2. `"enabled": true` dans `plugins/data/rpumpkin/storm.json` (défaut `false`).

## Configuration

```json
{
  "enabled": false,
  "check-interval-ticks": 60,
  "join-delay-ticks": 60,
  "ban-damage": 6.0,
  "warn-damage": 3.0
}
```

| Champ | Description |
|-------|-------------|
| `enabled` | Interrupteur principal du fichier de fonctionnalité (défaut `false`) |
| `check-interval-ticks` | Intervalle en ticks entre les vérifications d'orage (défaut `60`, 3 secondes) |
| `join-delay-ticks` | Délai après la connexion avant qu'une cible puisse être frappée (défaut `60`, 3 secondes) |
| `ban-damage` | Dégâts infligés par une frappe « ban » (défaut `6.0`, 3 cœurs) |
| `warn-damage` | Dégâts infligés par une frappe « warn » (défaut `3.0`, 1,5 cœur) |

## Comportement

Toutes les `check-interval-ticks`, chaque cible en ligne se tenant à l'extérieur (Y du bloc solide le plus haut sous les pieds du joueur) est frappée par la foudre :

- `warn` — dégâts réduits, message d'avertissement, cible retirée (avertissement unique).
- `ban` — dégâts complets, puis le joueur est banni et expulsé avec la raison, cible retirée, et une annonce est diffusée.

Les cibles sont persistées dans `plugins/data/rpumpkin/storm_data.json` et survivent aux redémarrages, contrairement aux variables volatiles de Skript. Les cibles hors ligne sont frappées lors de leur prochaine connexion dès qu'elles sortent à l'extérieur (après `join-delay-ticks`). La météo est forcée en orage tant qu'au moins une cible est en ligne, et effacée sinon.

## Commandes d'administration

Permission `rpumpkin:command.storm` (opérateurs par défaut).

- `/storm add <joueur> [ban|warn] [raison...]` — ajouter une cible d'orage (type par défaut : `warn`)
- `/storm remove <joueur>` — retirer une cible d'orage
- `/storm list` — lister toutes les cibles d'orage (en ligne et hors ligne)
- `/storm reload` — recharger `storm.json` depuis le disque
