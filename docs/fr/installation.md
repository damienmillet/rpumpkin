# Installation

## Prérequis

- Un serveur [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) en version `0.3.1+26.4.1-26.70` (le plugin est compilé contre l'API plugin Pumpkin `0.3.1+26.4.1-26.70`).
- Aucune autre dépendance : le plugin tient dans un unique fichier WebAssembly.

## Installer le plugin

1. Téléchargez `rpumpkin.wasm` depuis la [page des releases GitHub](https://github.com/damienmillet/rpumpkin/releases). Les releases sont nommées `<version_pumpkin>_<version_rpumpkin>` (ex. `0.3.1+26.4.1-26.70_0.6.0`).
2. Placez le fichier dans le dossier `plugins/` de votre serveur Pumpkin.
3. Démarrez (ou redémarrez) le serveur.

Au premier démarrage, le plugin crée son dossier de données `plugins/data/rpumpkin/` avec les fichiers de configuration par défaut. Voir [Configuration](configuration.md) pour les détails.

## Compatibilité plateforme

Le plugin est compilé en WebAssembly (`wasm32-wasip3`) : un unique `rpumpkin.wasm` fonctionne sur toutes les architectures supportées par le serveur Pumpkin — x86_64, ARM64 (Raspberry Pi 5, Apple Silicon). Aucun build spécifique à une architecture n'est nécessaire ; seul le binaire du serveur Pumpkin doit correspondre à votre plateforme (ex. la version `aarch64` sur Raspberry Pi 5).

## Compatibilité avec les versions de Pumpkin

Le plugin utilise l'ABI WIT v0.2 (`pumpkin:plugin@0.2.1`), **incompatible** avec l'ancienne ABI v0.1 (`pumpkin:plugin@0.1.0`) utilisée par les versions Pumpkin 0.2.x. Les plugins compilés pour 0.3.0+ ne se chargent pas sur des serveurs 0.2.x et inversement. Vérifiez que la version de votre serveur correspond à la version ciblée par la release du plugin téléchargée.

## Organisation du dossier de données

Toutes les données persistantes vivent dans `plugins/data/rpumpkin/` :

| Fichier | Rôle |
|---------|------|
| `config.json` | Activation des fonctionnalités (voir [Configuration](configuration.md)) |
| `sheets.json` | Fiches de personnage |
| `books/` | Livres configurables (un fichier JSON par livre) |
| `sightline.json` | Paramètres de ligne de vue des nametags |
| `aliases.json` | Alias de commandes |
| `falling_blocks.json` | Paramètres des blocs qui tombent |
| `growth_delay.json` / `growth_delay_data.json` | Règles de délai de pousse / plantations suivies |
| `autoplant.json` | Règles de plantation automatique |
| `wakeup.json` / `wakeup_data.json` | Paramètres de l'effet de réveil / derniers jours de réveil |
| `storm.json` / `storm_data.json` | Paramètres de l'orage / cibles de sanction |
| `tenues/` | PNG des tenues de métiers (voir [Tenues de métiers](features/job-outfits.md)) |

La plupart de ces fichiers sont créés automatiquement avec des valeurs par défaut au premier démarrage.
