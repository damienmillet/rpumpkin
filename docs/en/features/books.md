# Configurable books

**Feature toggle:** `books` (enabled by default) — see [Configuration](../configuration.md).

Server-side configurable books. Content is defined server-side, with no recompilation needed: each JSON file placed in `plugins/data/rpumpkin/books/` becomes a usable in-game book.

## Commands

Permission `rpumpkin:command.book` (allowed for everyone by default).

- `/book` — list available books
- `/book <id>` — receive the book in your inventory (first free slot)
- `/book reload` — reload all books from `plugins/data/rpumpkin/books/` (no restart needed)

The book `id` is the file name without extension. Books are loaded when the plugin starts and can be reloaded at any time with `/book reload`.

## Book format

Example `plugins/data/rpumpkin/books/rules.json`:

```json
{
  "title": "City Rules",
  "author": "The Town Hall",
  "pages": [
    "&lCity Rules&\\n&7Welcome, citizen!",
    "&eArticle 1&f: remain courteous toward other residents.",
    "&eArticle 2&f: OOC chat is done via /hrp."
  ]
}
```

Fields:

- `title` (default: `Untitled`) — book title and item name
- `author` (default: `Server`) — author shown in the book
- `pages` — list of strings (or a single string for a single page); legacy color codes supported (`&e`, `&l`, `&o`...), `\n` for a line break

A Minecraft book is limited to 100 pages / 255 characters per page in game.
