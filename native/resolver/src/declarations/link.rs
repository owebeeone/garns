//! Linking: imports and exports.

use garns_syntax::Value;

use super::model::*;
use super::syntax::DEFINITIONS;
use super::{Core, FileState};

/// `Path.parent / literal` then `.resolve()`, lexically (the reference resolves paths
/// that exist on disk the same way; symbolic links are not followed here).
fn join_resolved(base: &str, literal: &str) -> String {
    let separator = if base.contains('\\') { '\\' } else { '/' };
    let mut parts: Vec<&str> = base.split(['/', '\\']).collect();
    parts.pop(); // the file name
    let relative = literal.replace(['/', '\\'], &separator.to_string());
    if relative.starts_with(separator) || relative.chars().nth(1) == Some(':') {
        parts.clear();
    }
    for part in relative.split(separator) {
        match part {
            "" | "." => {}
            ".." => {
                if parts.len() > 1 {
                    parts.pop();
                }
            }
            other => parts.push(other),
        }
    }
    parts.join(&separator.to_string())
}

fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

impl<'a> Core<'a> {
    pub fn link_all(&mut self) {
        let paths: Vec<String> = self.files.iter().map(|f| f.path.clone()).collect();
        for path in paths {
            let _ = self.link_file(&path, &[]);
        }
    }

    pub(super) fn exports_for(&mut self, path: &str) -> usize {
        if let Some(&index) = self.export_index.get(path) {
            return index;
        }
        self.exports.push(Names::new());
        self.export_index.insert(path.to_owned(), self.exports.len() - 1);
        self.exports.len() - 1
    }

    pub(super) fn link_file(&mut self, path: &str, chain: &[String]) -> Outcome<()> {
        let state = self.file_state.get(path).copied();
        if state == Some(FileState::Done) {
            return Ok(());
        }
        let file = self.file_index[path];
        let (scope, root) = (self.files[file].scope, self.files[file].root);
        if state == Some(FileState::Busy) {
            let mut names: Vec<&str> = chain.iter().map(|p| file_name(p)).collect();
            names.push(file_name(path));
            return Err(self.error("E_IMPORT_CYCLE", format!("import cycle: {}", names.join(" -> ")), root, scope, &[]));
        }
        self.file_state.insert(path.to_owned(), FileState::Busy);
        let exports = self.exports_for(path);
        for node in self.children_of(root, "import_decl") {
            self.link_import(node, path, scope, chain, Some(exports));
        }
        let members: Vec<SymbolId> = self.names(scope).iter().map(|(_, s)| s).collect();
        for member in members {
            if self.symbols[member].kind == "deployment" && self.symbols[member].scope == scope {
                if let (Origin::Node(node), Some(inner)) = (self.symbols[member].origin, self.symbols[member].members) {
                    for import in self.children_of(node, "import_decl") {
                        self.link_import(import, path, inner, chain, None);
                    }
                }
            }
        }
        for node in self.children(root) {
            match self.kind(node) {
                "exported_decl" => {
                    let declaration = self.children(node).into_iter().find(|n| DEFINITIONS.iter().any(|(k, _)| *k == self.kind(n)));
                    if let Some(declaration) = declaration {
                        let name = self.spelling(declaration);
                        if let Some(found) = self.names(scope).get(&name) {
                            self.export_alias(exports, &name, found, node, scope);
                        }
                    }
                }
                "export_decl" => {
                    for item in self.children_of(node, "export_item") {
                        let parts: Vec<String> = self
                            .first(item, "export_path")
                            .map(|p| Self::tokens(p).into_iter().filter(|t| *t != ".").map(String::from).collect())
                            .unwrap_or_default();
                        let found = if Self::tokens(item).contains(&"builtin") {
                            let found = parts.first().and_then(|n| self.names(self.builtins).get(n));
                            if found.is_none() {
                                let message = format!("unknown intrinsic {}", parts.first().cloned().unwrap_or_default());
                                let _ = self.error("E_NAME", message, item, scope, &[]);
                            }
                            found
                        } else {
                            self.resolve_path(&parts, scope, item).ok()
                        };
                        if let Some(found) = found {
                            let alias = {
                                let spelled = self.spelling(item);
                                if spelled.is_empty() { parts.last().cloned().unwrap_or_default() } else { spelled }
                            };
                            self.export_alias(exports, &alias, found, item, scope);
                        }
                    }
                }
                _ => {}
            }
        }
        self.file_state.insert(path.to_owned(), FileState::Done);
        Ok(())
    }

    pub(super) fn link_import(&mut self, node: &'a Value, path: &str, scope: ScopeId, chain: &[String], exports: Option<usize>) {
        let literal = Self::all_children(node)
            .iter()
            .find_map(|c| match c {
                Value::Token(t) if self.parser.symbol(t.kind) == "STRING" => Some(t.text.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let decoded: String = serde_json::from_str(&literal).unwrap_or_default();
        let target = join_resolved(path, &decoded);
        if !self.file_index.contains_key(&target) {
            let _ = self.error("E_IMPORT_MISSING", format!("missing import {literal}"), node, scope, &[]);
            return;
        }
        let mut next_chain = chain.to_vec();
        next_chain.push(path.to_owned());
        let _ = self.link_file(&target, &next_chain);
        if self.file_state.get(&target) != Some(&FileState::Done) {
            return;
        }
        let name = self.spelling(node);
        let package = self.symbol(&name, "package", Origin::Node(node), path, scope);
        let target_file = self.file_index[&target];
        let target_scope = self.files[target_file].scope;
        let target_exports = self.export_index[&target];
        self.scopes.push(Scope { parent: Some(target_scope), owner: Some(package), names: NamesRef::Exports(target_exports) });
        self.symbols[package].members = Some(self.scopes.len() - 1);
        self.insert(scope, package);
        for selection in self.children_of(node, "selection") {
            let names: Vec<String> = self
                .children_of(selection, "name")
                .into_iter()
                .map(|n| self.name_text(n))
                .collect();
            let Some(first_name) = names.first().cloned() else { continue };
            let found = self.exports[target_exports].get(&first_name);
            let Some(found) = found else {
                let related: Vec<SymbolId> = self.names(target_scope).get(&first_name).into_iter().collect();
                let message = format!("{} does not export {first_name}", file_name(&target));
                let _ = self.error("E_NOT_EXPORTED", message, selection, scope, &related);
                continue;
            };
            let last = names.last().unwrap().clone();
            self.bind_alias(scope, &last, found, selection);
            if Self::tokens(selection).contains(&"export") {
                match exports {
                    None => {
                        let _ = self.error("E_IMPORT_SCOPE_EXPORT", "file re-exports belong at file scope".into(), selection, scope, &[]);
                    }
                    Some(exports) => self.export_alias(exports, &last, found, selection, scope),
                }
            }
        }
    }

    pub(super) fn bind_alias(&mut self, scope: ScopeId, name: &str, symbol: SymbolId, node: &'a Value) {
        if let Some(existing) = self.names(scope).get(name) {
            let _ = self.error("E_DUPLICATE", format!("colliding alias {name}"), node, scope, &[existing]);
        } else {
            self.names_mut(scope).insert(name, symbol);
        }
    }

    pub(super) fn export_alias(&mut self, exports: usize, name: &str, symbol: SymbolId, node: &'a Value, scope: ScopeId) {
        if let Some(existing) = self.exports[exports].get(name) {
            let _ = self.error("E_DUPLICATE_EXPORT", format!("duplicate export {name}"), node, scope, &[existing]);
        } else {
            self.exports[exports].insert(name, symbol);
        }
    }

    /// Lookup of a static path from file or declaration scope. The core resolves names
    /// in the scope chain and members of packages; deeper member access (instances,
    /// inheritance) belongs to later phases and is recorded in `unsupported`.
    pub(super) fn resolve_path(&mut self, parts: &[String], scope: ScopeId, node: &'a Value) -> Outcome<SymbolId> {
        let Some(first) = parts.first() else {
            return Err(self.error("E_STATIC_PATH", "missing static name path".into(), node, scope, &[]));
        };
        let mut current = Some(scope);
        let mut found = None;
        while let Some(id) = current {
            if let Some(symbol) = self.names(id).get(first) {
                found = Some(symbol);
                break;
            }
            current = self.scopes[id].parent;
        }
        let Some(mut symbol) = found else {
            return Err(self.error("E_NAME", format!("unresolved identifier {first}"), node, scope, &[]));
        };
        for part in &parts[1..] {
            if self.symbols[symbol].kind == "package" {
                let members = self.symbols[symbol].members.unwrap();
                if let Some(member) = self.names(members).get(part) {
                    symbol = member;
                    continue;
                }
                let hidden = self.scopes[members].parent.and_then(|p| self.names(p).get(part));
                let related = vec![hidden.unwrap_or(symbol)];
                return Err(self.error("E_NOT_EXPORTED", format!("package does not export {part}"), node, scope, &related));
            }
            self.unsupported.push(format!("member {part} of {} {}", self.symbols[symbol].kind, self.symbols[symbol].name));
            return Err(Stop);
        }
        Ok(symbol)
    }
}
