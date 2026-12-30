# Documentation RPumpkin

Bienvenue dans la documentation de RPumpkin.

**RPumpkin** est une solution unifiée pour ajouter des fonctionnalités RolePlay à un serveur Minecraft [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin). C'est un plugin Pumpkin (WebAssembly, écrit en Rust) qui regroupe les briques essentielles du RolePlay : fiches de personnage persistantes, chat RP formaté, commandes d'action RolePlay, livres configurables, visibilité des nametags selon la ligne de vue, alias de commandes, et plus encore.

Looking for the English version? See [docs/en](../en/index.md).

## Plan de la documentation

| Page | Contenu |
|------|---------|
| [Installation](installation.md) | Prérequis, installation, compatibilité plateforme et versions de Pumpkin |
| [Configuration](configuration.md) | Activation des fonctionnalités (`config.json`), commande `/rpumpkin`, fichiers de données |
| [Commandes](commands.md) | Référence complète des commandes et des permissions |
| [Internationalisation](i18n.md) | Traductions, langues des joueurs, ajout d'une langue |
| [Développement](development.md) | Build, structure du projet, pipeline CI & release, roadmap |

## Fonctionnalités

| Fonctionnalité | Page | Activée par défaut |
|----------------|------|--------------------|
| Fiches de personnage (`/sheet`) | [features/character-sheets.md](features/character-sheets.md) | Oui |
| Commandes RolePlay (`/roll`, `/me`, `/do`, `/hrp`, `/rp`) et chat RP | [features/rp-commands.md](features/rp-commands.md) | Oui |
| Tenues de métiers (`/job`) | [features/job-outfits.md](features/job-outfits.md) | Oui (pas encore fonctionnelle) |
| Livres configurables (`/book`) | [features/books.md](features/books.md) | Oui |
| Ligne de vue des nametags (`/sightline`) | [features/sightline.md](features/sightline.md) | Oui |
| Alias de commandes (`/alias`) | [features/aliases.md](features/aliases.md) | Oui |
| Blocs qui tombent expérimental (`/fallingblocks`) | [features/falling-blocks.md](features/falling-blocks.md) | Non (expérimental) |
| Délais de pousse des plantes (`/growthdelay`) | [features/growth-delay.md](features/growth-delay.md) | Non |
| Plantation automatique des graines (`/autoplant`) | [features/autoplant.md](features/autoplant.md) | Non |
| Effet de réveil (`/wakeup`) | [features/wakeup.md](features/wakeup.md) | Non |
| Sanction RP « orage de Zeus » (`/storm`) | [features/storm.md](features/storm.md) | Non |

Chaque fonctionnalité peut être activée/désactivée à chaud — voir [Configuration](configuration.md).
