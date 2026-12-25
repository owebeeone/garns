//! Linking: imports, exports and static path lookup. Linking works on the import and
//! export views collection recorded and on IDs; it does not read the syntax tree.
//!
//! Recursion follows imports. A file is entered at most once on any chain (a second
//! entry while it is busy is the cycle diagnostic), so nesting is bounded by the number
//! of files, which sizes the resolution thread's stack. The chain of files being linked
//! is one push/pop stack, read only to name a cycle.

use garns_syntax::Value;

use super::files::file_name;
use super::kinds::{Kind, Visibility};
use super::model::*;
use super::syntax::{ExportView, ImportView};
use super::{Core, LinkState};

impl<'a> Core<'a> {
    /// Link every file, in document order (`Resolver.run` calling `link_file`).
    pub fn link_all(&mut self) {
        self.stack_top = crate::stack::position();
        let files: Vec<FileId> = self.files.iter().map(|(id, _)| id).collect();
        for file in files {
            let _ = self.link_file(file);
        }
        self.link_operators();
    }

    fn link_file(&mut self, file: FileId) -> Outcome<()> {
        match self.files[file].state {
            LinkState::Done(_) => return Ok(()),
            LinkState::Busy(_) => {
                let mut names: Vec<&str> = Vec::with_capacity(self.import_stack.len() + 1);
                for &ancestor in &self.import_stack {
                    self.counters.ancestry.bump();
                    names.push(file_name(&self.files[ancestor].path));
                }
                names.push(file_name(&self.files[file].path));
                let message = format!("import cycle: {}", names.join(" -> "));
                let (root, scope) = (self.files[file].root, self.files[file].scope);
                return Err(self.error("E_IMPORT_CYCLE", message, root, scope, &[]));
            }
            LinkState::Unlinked => {}
        }
        self.counters.files_linked.bump();
        self.counters.ancestry.bump();
        self.import_stack.push(file);
        self.deepest_link = self.deepest_link.max(self.import_stack.len());
        self.link_stack_bytes = self.link_stack_bytes.max(self.stack_top.saturating_sub(crate::stack::position()));
        let exports = self.exports.push(Names::new());
        self.files[file].state = LinkState::Busy(exports);
        let scope = self.files[file].scope;
        let imports = self.files[file].imports.clone();
        for import in &imports {
            self.link_import(import, file, scope, Some(exports));
        }
        let members: Vec<SymbolId> = self.names(scope).iter().map(|(_, symbol)| symbol).collect();
        for member in members {
            let symbol = &self.symbols[member];
            let Some(declaration) = symbol.declaration() else { continue };
            if declaration.kind != Kind::Deployment || symbol.scope != scope {
                continue;
            }
            let inner = declaration.members;
            if let Some(imports) = self.deployment_imports.get(&member).cloned() {
                for import in &imports {
                    self.link_import(import, file, inner, None);
                }
            }
        }
        let views = self.files[file].exports.clone();
        for view in &views {
            self.link_export(view, exports, scope);
        }
        self.import_stack.pop();
        self.files[file].state = LinkState::Done(exports);
        Ok(())
    }

    fn link_import(&mut self, import: &ImportView<'a>, file: FileId, scope: ScopeId, exports: Option<ExportsId>) {
        if import.path.contains('\\') {
            let _ = self.error(
                "E_IMPORT_PATH",
                "import paths must use forward slashes; backslashes are not allowed".to_owned(),
                import.node, scope, &[],
            );
            return;
        }
        let Some(target) = self.file_index.import(&self.files[file].path, &import.path) else {
            let _ = self.error("E_IMPORT_MISSING", format!("missing import {}", import.literal), import.node, scope, &[]);
            return;
        };
        let _ = self.link_file(target);
        let LinkState::Done(target_exports) = self.files[target].state else { return };
        let target_scope = self.files[target].scope;
        let package = self.symbols.next_id();
        let members = self.scopes.push(Scope {
            parent: Some(target_scope),
            role: ScopeRole::Owned(package),
            names: NamesRef::Exports(target_exports),
        });
        self.symbols.push(Symbol {
            name: import.alias.clone(),
            origin: Origin::Node { file, node: import.node },
            scope,
            visibility: Visibility::Public,
            formals: Vec::new(),
            entity: Entity::Package { members },
        });
        self.insert(scope, package, import.node);
        for selection in &import.selections {
            let Some(found) = self.exports[target_exports].get(&selection.name) else {
                let related: Vec<SymbolId> = self.names(target_scope).get(&selection.name).into_iter().collect();
                let message = format!("{} does not export {}", file_name(&self.files[target].path), selection.name);
                let _ = self.error("E_NOT_EXPORTED", message, selection.node, scope, &related);
                continue;
            };
            self.bind_alias(scope, &selection.alias, found, selection.node);
            if selection.export {
                match exports {
                    None => {
                        let message = "file re-exports belong at file scope".to_owned();
                        let _ = self.error("E_IMPORT_SCOPE_EXPORT", message, selection.node, scope, &[]);
                    }
                    Some(exports) => self.export_alias(exports, &selection.alias, found, selection.node, scope),
                }
            }
        }
    }

    fn link_export(&mut self, view: &ExportView<'a>, exports: ExportsId, scope: ScopeId) {
        match view {
            ExportView::Declared { node, name: Some(name) } => {
                if let Some(found) = self.names(scope).get(name) {
                    self.export_alias(exports, name, found, node, scope);
                }
            }
            ExportView::Declared { name: None, .. } => {}
            ExportView::Item { node, path, builtin, alias } => {
                let found = if *builtin {
                    let found = self.names(self.builtins).get(&path[0]);
                    if found.is_none() {
                        let _ = self.error("E_NAME", format!("unknown intrinsic {}", path[0]), node, scope, &[]);
                    }
                    found
                } else {
                    self.resolve_path(path, scope, node).ok()
                };
                if let Some(found) = found {
                    let alias = alias.as_deref().unwrap_or(&path[path.len() - 1]);
                    self.export_alias(exports, alias, found, node, scope);
                }
            }
        }
    }

    fn bind_alias(&mut self, scope: ScopeId, name: &str, symbol: SymbolId, node: &'a Value) {
        if let Some(existing) = self.names(scope).get(name) {
            let _ = self.error("E_DUPLICATE", format!("colliding alias {name}"), node, scope, &[existing]);
        } else {
            self.bind(scope, name, symbol);
        }
    }

    fn export_alias(&mut self, exports: ExportsId, name: &str, symbol: SymbolId, node: &'a Value, scope: ScopeId) {
        *self.lookup_cache.get_mut() = crate::intern::map();
        if let Some(existing) = self.exports[exports].get(name) {
            let _ = self.error("E_DUPLICATE_EXPORT", format!("duplicate export {name}"), node, scope, &[existing]);
        } else {
            self.counters.bindings.bump();
            self.exports[exports].insert(name, symbol);
        }
    }

    /// Lookup of a static path from file or declaration scope. The core resolves names
    /// in the scope chain and members of packages; deeper member access (instances,
    /// inheritance) belongs to later phases and is recorded in `unsupported`.
    fn resolve_path(&mut self, parts: &[String], scope: ScopeId, node: &'a Value) -> Outcome<SymbolId> {
        let Some(first) = parts.first() else {
            return Err(self.error("E_STATIC_PATH", "missing static name path".into(), node, scope, &[]));
        };
        let mut current = Some(scope);
        let mut found = None;
        while let Some(id) = current {
            self.counters.lookups.bump();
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
            let &Entity::Package { members } = &self.symbols[symbol].entity else {
                let s = &self.symbols[symbol];
                self.unsupported.push(format!("member {part} of {} {}", s.kind().as_str(), s.name));
                return Err(Stop);
            };
            if let Some(member) = self.names(members).get(part) {
                symbol = member;
                continue;
            }
            let hidden = self.scopes[members].parent.and_then(|p| self.names(p).get(part));
            let related = vec![hidden.unwrap_or(symbol)];
            return Err(self.error("E_NOT_EXPORTED", format!("package does not export {part}"), node, scope, &related));
        }
        Ok(symbol)
    }
}
