# Tenues de métiers

**Toggle de fonctionnalité :** `job` (activée par défaut) — voir [Configuration](../configuration.md).

**Statut : pas encore fonctionnelle.** La commande `/job <fermier|mineur>` valide l'identifiant du métier et vérifie que le PNG de la tenue est présent dans le dossier de données, mais se termine toujours par une erreur — aucun skin n'est jamais appliqué. Appliquer une tenue nécessite de télécharger le skin du joueur et d'uploader le composite sur mineskin.org pour obtenir une valeur de texture signée, et l'API plugin 0.2 n'expose pas de client HTTP. Le helper de composite tête/corps (`merge_head_onto` dans `src/skins/mod.rs`) existe mais n'est pas encore relié à la commande.

## Concept

Comme le skin Minecraft est une texture unique 64x64, la tenue est un composite : la tête du joueur + le corps de la tenue. Les tenues sont générées par `skins/gen_skins.py` (PNG 64x64, zone de tête transparente) et commitées encodées en base64 sous `skins/metier_<job>.png.b64`. Le plugin les attend décodées dans son dossier de données (`plugins/data/rpumpkin/tenues/metier_<job>.png`) :

```bash
mkdir -p plugins/data/rpumpkin/tenues
base64 -d skins/metier_fermier.png.b64 > plugins/data/rpumpkin/tenues/metier_fermier.png
base64 -d skins/metier_mineur.png.b64  > plugins/data/rpumpkin/tenues/metier_mineur.png
```

L'application automatique (téléchargement du skin du joueur + upload mineskin) sera activée une fois que l'API exposera un client HTTP.

## Commande

Permission `rpumpkin:command.job` (autorisée pour tous par défaut).

- `/job <fermier|mineur>` — commande de tenue de métier (échoue actuellement toujours, voir le statut ci-dessus)
