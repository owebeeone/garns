//! File identity: one path normalization contract for supplied documents and imports.
//!
//! A file is known by a `FileId`. Its key is a lexical normalization of the path the
//! caller supplied, and an import target is normalized the same way, so a document and
//! an import that name the same place always meet. The supplied spelling is kept for
//! diagnostics and output. The contract:
//!
//! - Supplied document paths accept either slash separator; empty and '.'
//!   components are dropped. Authored import filenames must use '/' only;
//!   the linker rejects backslashes before this normalization layer.
//! - '..' removes the previous component and stops at a root. A relative path keeps
//!   leading '..' components.
//! - Roots: POSIX '/', a drive ('C:'), and a UNC share ('//server/share'). A drive
//!   written without a separator ('C:x') is taken as rooted at that drive.
//! - An import literal is joined to the importing file's directory. A literal rooted
//!   without a drive keeps the importer's drive or share, as Windows does; a literal
//!   with a drive or share replaces it.
//! - Drive and share paths compare case-insensitively, as Python's `Path` does on
//!   Windows; other paths compare exactly. The rule depends on the path, not the host,
//!   so every machine resolves the same input the same way.
//! - The filesystem is never consulted: callers pass resolved paths (the Python facade
//!   passes `Path.resolve()` results), and symbolic links are not followed.

use super::model::FileId;
use crate::intern::{map, Map};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Anchor<'s> {
    Relative,
    Root,
    Drive(&'s str),
    Share(&'s str, &'s str),
}

struct Parsed<'s> {
    anchor: Anchor<'s>,
    parts: Vec<&'s str>,
}

fn is_separator(c: char) -> bool {
    c == '/' || c == '\\'
}

fn parse(path: &str) -> Parsed<'_> {
    let leading = path.chars().take_while(|&c| is_separator(c)).count();
    let mut rest: Vec<&str> = path.split(is_separator).filter(|p| !p.is_empty()).collect();
    let anchor = if leading >= 2 && rest.len() >= 2 {
        let share = Anchor::Share(rest[0], rest[1]);
        rest.drain(..2);
        share
    } else if leading >= 1 {
        Anchor::Root
    } else if path.len() >= 2 && path.as_bytes()[1] == b':' && path.as_bytes()[0].is_ascii_alphabetic() {
        let drive = &path[..2];
        let first = rest.remove(0);
        if first.len() > 2 {
            rest.insert(0, &first[2..]);
        }
        Anchor::Drive(drive)
    } else {
        Anchor::Relative
    };
    Parsed { anchor, parts: rest }
}

fn normalized(anchor: Anchor<'_>, parts: &[&str]) -> String {
    let mut kept: Vec<&str> = Vec::with_capacity(parts.len());
    for &part in parts {
        match part {
            "." => {}
            ".." => {
                if kept.last().is_some_and(|last| *last != "..") {
                    kept.pop();
                } else if anchor == Anchor::Relative {
                    kept.push("..");
                }
            }
            other => kept.push(other),
        }
    }
    let body = kept.join("/");
    match anchor {
        Anchor::Relative => body,
        Anchor::Root => format!("/{body}"),
        Anchor::Drive(drive) => format!("{drive}/{body}").to_lowercase(),
        Anchor::Share(server, share) => format!("//{server}/{share}/{body}").to_lowercase(),
    }
}

/// The normalized key of a supplied document path.
pub fn key(path: &str) -> String {
    let parsed = parse(path);
    normalized(parsed.anchor, &parsed.parts)
}

/// The normalized key of `literal` imported from the file at `importer`.
pub fn import_key(importer: &str, literal: &str) -> String {
    let base = parse(importer);
    let target = parse(literal);
    match target.anchor {
        Anchor::Relative => {
            let directory = &base.parts[..base.parts.len().saturating_sub(1)];
            let parts: Vec<&str> = directory.iter().chain(&target.parts).copied().collect();
            normalized(base.anchor, &parts)
        }
        Anchor::Root => {
            let anchor = match base.anchor {
                Anchor::Drive(_) | Anchor::Share(..) => base.anchor,
                Anchor::Relative | Anchor::Root => Anchor::Root,
            };
            normalized(anchor, &target.parts)
        }
        Anchor::Drive(_) | Anchor::Share(..) => normalized(target.anchor, &target.parts),
    }
}

/// The last component of a path, as the reference's `Path.name`.
pub fn file_name(path: &str) -> &str {
    path.rsplit(is_separator).find(|p| !p.is_empty()).unwrap_or(path)
}

/// Files by normalized key.
#[derive(Default)]
pub struct FileIndex {
    by_key: Map<String, FileId>,
}

impl FileIndex {
    pub fn new() -> Self {
        Self { by_key: map() }
    }

    /// Register a supplied document path; `Err` if another document has the same key.
    pub fn add(&mut self, path: &str, file: FileId) -> Result<(), String> {
        match self.by_key.insert(key(path), file) {
            None => Ok(()),
            Some(_) => Err(format!("two documents name the same file: {path}")),
        }
    }

    /// The file `literal` names when imported from `importer`.
    pub fn import(&self, importer: &str, literal: &str) -> Option<FileId> {
        self.by_key.get(&import_key(importer, literal)).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::{file_name, import_key, key};

    #[test]
    fn posix_roots_are_kept() {
        assert_eq!(key("/lib/b.garns"), "/lib/b.garns");
        assert_eq!(import_key("/app/a.garns", "/lib/b.garns"), "/lib/b.garns");
        assert_eq!(import_key("/app/a.garns", "../lib/./b.garns"), "/lib/b.garns");
        assert_eq!(import_key("/a.garns", "../../b.garns"), "/b.garns");
    }

    #[test]
    fn windows_paths_keep_their_drive_and_ignore_case() {
        assert_eq!(key(r"D:\App\a.garns"), "d:/app/a.garns");
        assert_eq!(import_key(r"D:\app\a.garns", "/lib/b.garns"), "d:/lib/b.garns");
        assert_eq!(import_key(r"D:\app\a.garns", r"..\Lib\B.garns"), "d:/lib/b.garns");
        assert_eq!(import_key(r"D:\app\a.garns", "C:/lib/b.garns"), "c:/lib/b.garns");
        assert_eq!(import_key(r"D:\a.garns", r"..\..\b.garns"), "d:/b.garns");
        assert_eq!(key("C:x.garns"), "c:/x.garns");
    }

    #[test]
    fn shares_are_roots() {
        assert_eq!(key(r"\\server\share\x\a.garns"), "//server/share/x/a.garns");
        assert_eq!(import_key(r"\\server\share\x\a.garns", "/b.garns"), "//server/share/b.garns");
        assert_eq!(import_key(r"\\server\share\a.garns", "../../b.garns"), "//server/share/b.garns");
    }

    #[test]
    fn relative_paths_keep_leading_parents() {
        assert_eq!(key("a.garns"), "a.garns");
        assert_eq!(import_key("a.garns", "../b.garns"), "../b.garns");
        assert_eq!(import_key("x/a.garns", "b.garns"), "x/b.garns");
        assert_eq!(import_key("x//y/./a.garns", "../b.garns"), "x/b.garns");
    }

    #[test]
    fn file_names_are_the_last_component() {
        assert_eq!(file_name(r"D:\app\a.garns"), "a.garns");
        assert_eq!(file_name("/lib/b.garns"), "b.garns");
        assert_eq!(file_name("b.garns"), "b.garns");
    }
}
