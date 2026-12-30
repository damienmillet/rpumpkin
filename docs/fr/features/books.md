# Livres configurables

**Toggle de fonctionnalité :** `books` (activée par défaut) — voir [Configuration](../configuration.md).

Livres configurables côté serveur. Le contenu est défini côté serveur, sans recompilation : chaque fichier JSON placé dans `plugins/data/rpumpkin/books/` devient un livre utilisable en jeu.

## Commandes

Permission `rpumpkin:command.book` (autorisée pour tous par défaut).

- `/book` — lister les livres disponibles
- `/book <id>` — recevoir le livre dans votre inventaire (premier emplacement libre)
- `/book reload` — recharger tous les livres depuis `plugins/data/rpumpkin/books/` (sans redémarrage)

L'`id` d'un livre est le nom du fichier sans extension. Les livres sont chargés au démarrage du plugin et peuvent être rechargés à tout moment avec `/book reload`.

## Format d'un livre

Exemple `plugins/data/rpumpkin/books/rules.json` :

```json
{
  "title": "Règles de la ville",
  "author": "La Mairie",
  "pages": [
    "&lRègles de la ville&\\n&7Bienvenue, citoyen !",
    "&eArticle 1&f : restez courtois envers les autres résidents.",
    "&eArticle 2&f : le chat hors personnage se fait via /hrp."
  ]
}
```

Champs :

- `title` (défaut : `Untitled`) — titre du livre et nom de l'objet
- `author` (défaut : `Server`) — auteur affiché dans le livre
- `pages` — liste de chaînes (ou une chaîne unique pour une page unique) ; codes couleur legacy supportés (`&e`, `&l`, `&o`...), `\n` pour un saut de ligne

Un livre Minecraft est limité à 100 pages / 255 caractères par page en jeu.
