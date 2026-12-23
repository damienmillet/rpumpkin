//! "books" feature: server-defined content inscribed in a Minecraft book.
//!
//! The server places JSON definitions in `<data_folder>/books/`.
//! Each file describes a book (title, author, pages). A player receives
//! it via `/book <id>`. Pages support legacy colors (`&e`, `&l`...)
//! and `\n` line breaks (255 characters max per page in game).

use crate::config;

/// A configurable book loaded from the data folder.
#[derive(Default, Clone)]
pub struct Book {
    /// Displayed book title.
    pub title: String,
    /// Displayed book author.
    pub author: String,
    /// Page contents, legacy colors allowed.
    pub pages: Vec<String>,
}

/// Loads all book definitions from `<data_folder>/books/`.
/// Also reads the legacy `<data_folder>/livres/` directory for
/// backward compatibility. Returns an id -> book map, sorted for
/// deterministic listing.
pub fn load_books(data_folder: &str) -> std::collections::BTreeMap<String, Book> {
    let mut books = std::collections::BTreeMap::new();
    if data_folder.is_empty() {
        return books;
    }
    for dir_name in ["books", "livres"] {
        let dir = format!("{}/{}", data_folder, dir_name);
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let Ok(content) = std::fs::read_to_string(&path) else {
                continue;
            };
            if let Some(book) = parse_book(&content) {
                books.insert(stem.to_string(), book);
            }
        }
    }
    books
}

/// Parses a JSON book definition.
fn parse_book(content: &str) -> Option<Book> {
    let Ok(serde_json::Value::Object(map)) = serde_json::from_str(content) else {
        return None;
    };
    let title = map
        .get("title")
        .or_else(|| map.get("titre"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or("Untitled")
        .to_string();
    let author = map
        .get("author")
        .or_else(|| map.get("auteur"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or("Server")
        .to_string();
    let mut pages = Vec::new();
    match map.get("pages") {
        Some(serde_json::Value::Array(list)) => {
            for page in list {
                if let Some(text) = page.as_str() {
                    pages.push(text.to_string());
                }
            }
        }
        Some(serde_json::Value::String(text)) => pages.push(text.clone()),
        _ => {}
    }
    if pages.is_empty() {
        return None;
    }
    Some(Book {
        title,
        author,
        pages,
    })
}

/// List of available book ids, comma-separated.
pub fn list_ids(books: &std::collections::BTreeMap<String, Book>) -> String {
    books.keys().cloned().collect::<Vec<_>>().join(", ")
}

/// Generates the `minecraft:written_book_content` data component content
/// in the format expected by Pumpkin (see WrittenBookContentImpl::serialize
/// in pumpkin-protocol/src/codec/data_component.rs):
/// title (network string), filtered title (bool), author (network string),
/// generation (varint), page count (varint), then per page
/// the text component encoded as Java NBT (u8 type id + content,
/// no root name for >= 1.20.2) followed by a bool, and finally
/// a `resolved` bool.
pub fn written_book_content(book: &Book) -> Vec<u8> {
    let mut out = Vec::new();
    write_string(&mut out, &book.title);
    out.push(0);
    write_string(&mut out, &book.author);
    write_varint(&mut out, 0);
    write_varint(&mut out, book.pages.len() as i32);
    for page in &book.pages {
        write_text_component(&mut out, page);
        out.push(0);
    }
    out.push(1);
    out
}

/// Writes a Minecraft "network" string: varint length then UTF-8.
fn write_string(out: &mut Vec<u8>, value: &str) {
    write_varint(out, value.len() as i32);
    out.extend_from_slice(value.as_bytes());
}

/// Writes a Minecraft varint (LEB128).
fn write_varint(out: &mut Vec<u8>, value: i32) {
    let mut v = value as u32;
    loop {
        let mut byte = (v & 0x7F) as u8;
        v >>= 7;
        if v != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if v == 0 {
            break;
        }
    }
}

/// Encodes a page (string with optional legacy color codes) as a
/// Java NBT text component, like TextComponent::encode_for_version:
/// `TAG_String` (id 8) + u16 big-endian length + cesu8.
fn write_text_component(out: &mut Vec<u8>, text: &str) {
    let converted = convert_legacy(text);
    let java_string = cesu8::to_java_cesu8(&converted);
    let len = java_string.len().min(u16::MAX as usize);
    out.push(8);
    out.extend_from_slice(&(len as u16).to_be_bytes());
    out.extend_from_slice(&java_string[..len]);
}

/// Converts legacy color codes (`&e`, `&l`, `&r`...) to section codes.
fn convert_legacy(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '&' {
            match chars.next() {
                Some(code) if code.is_ascii_alphanumeric() => {
                    result.push('\u{a7}');
                    result.push(code.to_ascii_lowercase());
                }
                Some(code) => {
                    result.push('&');
                    result.push(code);
                }
                None => result.push('&'),
            }
        } else {
            result.push(c);
        }
    }
    result
}

/// Returns whether the feature is enabled in the configuration.
pub fn is_enabled() -> bool {
    crate::with_config(|c| c.enabled(config::FEATURE_BOOKS))
}
