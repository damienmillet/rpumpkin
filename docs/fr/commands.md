# Commandes et permissions

Tous les arguments sont obligatoires lorsque indiqués : les arbres de commandes n'attachent un gestionnaire qu'au nœud d'argument, donc un `/roll` ou `/rp` seul est rejeté par le dispatcher de commandes.

## Commandes joueurs

| Commande | Description | Fonctionnalité |
|----------|-------------|----------------|
| `/sheet` | Afficher votre fiche de personnage | [Fiches de personnage](features/character-sheets.md) |
| `/sheet <joueur>` | Afficher la fiche d'un autre joueur | [Fiches de personnage](features/character-sheets.md) |
| `/sheet set name <nom>` | Définir le nom RP de votre personnage | [Fiches de personnage](features/character-sheets.md) |
| `/sheet set job <métier>` | Définir le métier de votre personnage | [Fiches de personnage](features/character-sheets.md) |
| `/sheet set description <texte>` | Définir l'histoire/description de votre personnage | [Fiches de personnage](features/character-sheets.md) |
| `/roll <faces>` | Lancer un dé (2 à 1000 faces), résultat annoncé à tous | [Commandes RP](features/rp-commands.md) |
| `/me <action>` | Décrire une action à la troisième personne, affichée avec votre nom RP | [Commandes RP](features/rp-commands.md) |
| `/do <événement>` | Décrire un événement/état RP, affiché avec votre nom RP | [Commandes RP](features/rp-commands.md) |
| `/hrp <message>` | Message hors personnage (nom Minecraft), clairement identifié | [Commandes RP](features/rp-commands.md) |
| `/rp <true|false>` | Activer/désactiver le mode RP (formatage du chat RP) | [Commandes RP](features/rp-commands.md) |
| `/job <fermier|mineur>` | Commande de tenue de métier (pas encore fonctionnelle) | [Tenues de métiers](features/job-outfits.md) |
| `/book` | Lister les livres disponibles | [Livres](features/books.md) |
| `/book <id>` | Recevoir le livre dans votre inventaire (premier emplacement libre) | [Livres](features/books.md) |
| `/book reload` | Recharger tous les livres depuis le disque | [Livres](features/books.md) |
| `/<alias>` | Exécuter un alias de commande défini par le serveur | [Alias](features/aliases.md) |

## Commandes d'administration

Toutes les commandes d'administration ci-dessous sont réservées aux opérateurs par défaut (voir les permissions).

| Commande | Description | Fonctionnalité |
|----------|-------------|----------------|
| `/rpumpkin` , `/rpumpkin feature list` | Lister les fonctionnalités et leur état | [Configuration](configuration.md) |
| `/rpumpkin feature set <feature> <true|false>` | Activer/désactiver une fonctionnalité (persisté) | [Configuration](configuration.md) |
| `/rpumpkin reload` | Recharger `config.json` | [Configuration](configuration.md) |
| `/sightline toggle <joueurs...>` | Activer/désactiver le filtrage des nametags pour des joueurs (persisté) | [Sightline](features/sightline.md) |
| `/sightline exclude add\|remove\|list <bloc>` | Blocs qui ne cachent jamais les nametags | [Sightline](features/sightline.md) |
| `/sightline include add\|remove\|list <bloc>` | Blocs qui cachent toujours les nametags | [Sightline](features/sightline.md) |
| `/sightline set check-interval-ticks <ticks>` | Définir l'intervalle de vérification (1–1200, persisté) | [Sightline](features/sightline.md) |
| `/sightline set max-distance <blocs>` | Définir la distance maximale de visibilité (persisté) | [Sightline](features/sightline.md) |
| `/sightline set hide-when-sneaking <true|false>` | Basculer le masquage en mode accroupi (persisté) | [Sightline](features/sightline.md) |
| `/sightline set fov-cone-degrees <degrés>` | Définir le demi-angle du cône de vision, 0–180 (persisté) | [Sightline](features/sightline.md) |
| `/sightline set exact-raycast <true|false>` | Basculer entre raycast exact et grossier (persisté) | [Sightline](features/sightline.md) |
| `/sightline get` | Afficher les paramètres actuels | [Sightline](features/sightline.md) |
| `/sightline reload` | Recharger la configuration depuis le disque | [Sightline](features/sightline.md) |
| `/alias` , `/alias list` | Lister les alias et leurs cibles | [Alias](features/aliases.md) |
| `/alias add <nom> <commande...>` | Créer/remplacer un alias (persisté) | [Alias](features/aliases.md) |
| `/alias remove <nom>` | Supprimer un alias (persisté) | [Alias](features/aliases.md) |
| `/alias reload` | Recharger `aliases.json` depuis le disque | [Alias](features/aliases.md) |
| `/fallingblocks` , `/fallingblocks get` | Afficher les paramètres actuels | [Blocs qui tombent](features/falling-blocks.md) |
| `/fallingblocks set enabled <true|false>` | Activer/désactiver la fonctionnalité (persisté) | [Blocs qui tombent](features/falling-blocks.md) |
| `/fallingblocks set support-range <0-16>` | Définir la portée de projection par défaut des supports (persisté) | [Blocs qui tombent](features/falling-blocks.md) |
| `/fallingblocks set max-queue-size <1-4096>` | Définir la taille maximale de la file (persisté) | [Blocs qui tombent](features/falling-blocks.md) |
| `/fallingblocks set max-chain-depth <1-256>` | Définir la profondeur maximale des cascades (persisté) | [Blocs qui tombent](features/falling-blocks.md) |
| `/fallingblocks set check-interval-ticks <1-200>` | Définir l'intervalle de traitement (persisté) | [Blocs qui tombent](features/falling-blocks.md) |
| `/fallingblocks block add\|remove <bloc>` | Ajouter/retirer un bloc qui tombe (persisté) | [Blocs qui tombent](features/falling-blocks.md) |
| `/fallingblocks block list` | Lister les blocs qui tombent configurés | [Blocs qui tombent](features/falling-blocks.md) |
| `/fallingblocks support add <bloc> [portée]` | Ajouter un bloc support avec portée optionnelle (persisté) | [Blocs qui tombent](features/falling-blocks.md) |
| `/fallingblocks support remove <bloc>` | Retirer un bloc support (persisté) | [Blocs qui tombent](features/falling-blocks.md) |
| `/fallingblocks support list` | Lister les blocs supports et leurs portées | [Blocs qui tombent](features/falling-blocks.md) |
| `/fallingblocks reload` | Recharger `falling_blocks.json` depuis le disque | [Blocs qui tombent](features/falling-blocks.md) |
| `/growthdelay` , `/growthdelay get` | Afficher les paramètres et règles actuelles | [Délai de pousse](features/growth-delay.md) |
| `/growthdelay set enabled <true|false>` | Activer/désactiver la fonctionnalité (persisté) | [Délai de pousse](features/growth-delay.md) |
| `/growthdelay set untracked <allow|block>` | Définir le comportement pour les blocs non listés (persisté) | [Délai de pousse](features/growth-delay.md) |
| `/growthdelay rule list` | Lister toutes les règles | [Délai de pousse](features/growth-delay.md) |
| `/growthdelay rule add <id> <délai> [bone_meal]` | Ajouter une règle (persisté) | [Délai de pousse](features/growth-delay.md) |
| `/growthdelay rule remove <id>` | Supprimer une règle (persisté) | [Délai de pousse](features/growth-delay.md) |
| `/growthdelay rule block add\|remove <rule_id> <bloc>` | Gérer les blocs d'une règle (persisté) | [Délai de pousse](features/growth-delay.md) |
| `/growthdelay rule set delay <rule_id> <délai>` | Changer le délai d'une règle (persisté) | [Délai de pousse](features/growth-delay.md) |
| `/growthdelay rule set bonemeal <rule_id> <true|false>` | Changer le comportement « poudre d'os » d'une règle (persisté) | [Délai de pousse](features/growth-delay.md) |
| `/growthdelay reload` | Recharger `growth_delay.json` depuis le disque | [Délai de pousse](features/growth-delay.md) |
| `/autoplant` , `/autoplant get` | Afficher les paramètres actuels | [Autoplant](features/autoplant.md) |
| `/autoplant set enabled <true|false>` | Activer/désactiver la fonctionnalité (persisté) | [Autoplant](features/autoplant.md) |
| `/autoplant set delay <délai>` | Définir le délai de plantation, durée lisible (`"5min"`, `"30s"`... ; 1 tick à 5 min max, persisté) | [Autoplant](features/autoplant.md) |
| `/autoplant set interval <ticks>` | Définir l'intervalle de scan (persisté) | [Autoplant](features/autoplant.md) |
| `/autoplant seed list` | Lister toutes les règles de graines | [Autoplant](features/autoplant.md) |
| `/autoplant seed add <item> <bloc> <sol>` | Ajouter une règle de graine avec un sol (persisté) | [Autoplant](features/autoplant.md) |
| `/autoplant seed remove <item>` | Supprimer une règle de graine (persisté) | [Autoplant](features/autoplant.md) |
| `/autoplant seed soil add\|remove <item> <sol>` | Gérer les sols d'une règle de graine (persisté) | [Autoplant](features/autoplant.md) |
| `/autoplant reload` | Recharger `autoplant.json` depuis le disque | [Autoplant](features/autoplant.md) |
| `/wakeup reload` | Recharger `wakeup.json` depuis le disque | [Réveil](features/wakeup.md) |
| `/storm add <joueur> [ban|warn] [raison...]` | Ajouter une cible d'orage (type par défaut : `warn`) | [Orage](features/storm.md) |
| `/storm remove <joueur>` | Retirer une cible d'orage | [Orage](features/storm.md) |
| `/storm list` | Lister toutes les cibles d'orage (en ligne et hors ligne) | [Orage](features/storm.md) |
| `/storm reload` | Recharger `storm.json` depuis le disque | [Orage](features/storm.md) |

## Permissions

| Nœud | Description | Défaut |
|------|-------------|--------|
| `rpumpkin:command.rpumpkin` | Gérer la configuration de rpumpkin (`/rpumpkin`) | Opérateurs |
| `rpumpkin:command.sheet` | Gérer sa fiche de personnage | Autorisé |
| `rpumpkin:command.rp` | Commandes RolePlay (roll, me, do, hrp, rp) | Autorisé |
| `rpumpkin:command.job` | Choisir sa tenue de métier | Autorisé |
| `rpumpkin:command.book` | Recevoir un livre du serveur | Autorisé |
| `rpumpkin:command.sightline` | Gérer la visibilité des nametags (`/sightline`) | Opérateurs |
| `rpumpkin:command.alias` | Utiliser les alias de commandes | Autorisé |
| `rpumpkin:command.alias.admin` | Gérer les alias de commandes (`/alias`) | Opérateurs |
| `rpumpkin:command.fallingblocks` | Gérer la physique des blocs qui tombent (`/fallingblocks`) | Opérateurs |
| `rpumpkin:command.growthdelay` | Gérer les délais de pousse des plantes (`/growthdelay`) | Opérateurs |
| `rpumpkin:command.autoplant` | Gérer la plantation automatique des graines (`/autoplant`) | Opérateurs |
| `rpumpkin:command.wakeup` | Gérer l'effet de réveil (`/wakeup`) | Opérateurs |
| `rpumpkin:command.storm` | Gérer les sanctions d'orage (`/storm`) | Opérateurs |

Le plugin demande également des permissions pour accéder à son dossier de données (`fs.read.data`, `fs.write.data`).
