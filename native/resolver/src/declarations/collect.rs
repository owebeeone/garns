//! Construction, diagnostics, collection.

use std::collections::BTreeSet;

use garns_syntax::{Parser, Value};

use super::model::*;
use super::syntax::DEFINITIONS;
use super::{Core, File};
use crate::cst::position;
use crate::intern::map;

const STATIC_PATH_OWNERS: &[&str] = &[
    "name_alias_decl", "shared_inherit", "context_use", "module_requirement", "adopt_property",
    "depends_clause", "path_list", "binding_head", "world_property", "build_property",
    "deployment_property", "deployment_decl", "specialization_decl", "primitive_property",
    "format_property", "field_modifier", "rule_decl", "host_requirement", "input_section",
    "derived_decl", "placement", "placement_path", "publication", "projection_decl",
    "replica_decl", "copy_property", "backend_decl", "representation_default",
    "representation_overlay", "renamer_decl", "coordination_decl", "coordination_property",
    "queue_transition",
];

const COLLECT_SKIP: &[&str] = &[
    "parameters", "template_parameters", "type_ref", "import_decl", "export_decl", "export_item",
    "name", "base_spec", "rule_decl", "conformance", "unique_clause", "identity_clause", "adopt_decl",
];

const CHILD_COLLECTING: &[&str] = &[
    "resource_decl", "signature_decl", "enum_decl", "world_decl", "build_decl", "deployment_decl", "profile_decl",
];

impl<'a> Core<'a> {
    pub fn new(parser: &'a Parser, documents: &'a [(String, Value)]) -> Self {
        let mut core = Self {
            parser,
            symbols: Vec::new(),
            declared: Vec::new(),
            scopes: Vec::new(),
            files: Vec::new(),
            file_index: map(),
            exports: Vec::new(),
            export_index: map(),
            file_state: map(),
            builtins: 0,
            diagnostics: Vec::new(),
            diagnostic_index: map(),
            unsupported: Vec::new(),
        };
        core.builtins = core.scope(None, None);
        core.bootstrap();
        for (path, root) in documents {
            let scope = core.scope(Some(core.builtins), None);
            core.file_index.insert(path.clone(), core.files.len());
            core.files.push(File { path: path.clone(), root, scope });
            core.static_paths(root, scope);
            core.collect(root, scope, path, "public", &BTreeSet::new());
        }
        core
    }

    pub(super) fn scope(&mut self, parent: Option<ScopeId>, owner: Option<SymbolId>) -> ScopeId {
        self.scopes.push(Scope { parent, owner, names: NamesRef::Own(Names::new()) });
        self.scopes.len() - 1
    }

    pub fn names(&self, scope: ScopeId) -> &Names {
        match &self.scopes[scope].names {
            NamesRef::Own(names) => names,
            NamesRef::Exports(index) => &self.exports[*index],
        }
    }

    pub(super) fn names_mut(&mut self, scope: ScopeId) -> &mut Names {
        match self.scopes[scope].names {
            NamesRef::Own(ref mut names) => names,
            NamesRef::Exports(index) => &mut self.exports[index],
        }
    }

    pub(super) fn symbol(&mut self, name: &str, kind: &str, origin: Origin<'a>, file: &str, scope: ScopeId) -> SymbolId {
        self.symbols.push(Symbol {
            name: name.into(), kind: kind.into(), origin, file: file.into(), scope,
            visibility: "public".into(), flags: BTreeSet::new(), members: None, formals: Vec::new(),
            constraint: None, default: None, constraint_scope: None, declared_type: None,
            declaration_only: false,
        });
        self.symbols.len() - 1
    }

    pub(super) fn bootstrap(&mut self) {
        let builtins = self.builtins;
        let add = |core: &mut Self, name: &str, kind: &str| {
            let id = core.symbol(name, kind, Origin::Builtin, "<builtin>", builtins);
            core.names_mut(builtins).insert(name, id);
            id
        };
        for name in ["Integer", "Boolean", "Float64", "ExactNumber", "Text", "Bytes", "Unit"] {
            add(self, name, "builtin_type");
        }
        for (name, arity) in [("identity", 1), ("list", 1), ("set", 1), ("object", 2), ("optional", 1), ("Patch", 1)] {
            let id = add(self, name, "builtin_type");
            for index in 0..arity {
                let formal = self.symbol(&format!("T{index}"), "parameter", Origin::Builtin, "<builtin>", builtins);
                let flag = if name == "identity" { "target" } else if name == "Patch" { "fields" } else { "type" };
                self.symbols[formal].flags.insert(Some(flag.into()));
                self.symbols[id].formals.push(formal);
            }
        }
        add(self, "resource", "resource_kind");
        for name in ["row", "context", "IdentityRoleTarget"] {
            add(self, name, "constraint_constructor");
        }
        for name in ["length", "trim", "matches", "present", "absent", "revision", "transaction_time"] {
            add(self, name, "builtin_function");
        }
        for (name, kind) in [("all_authorized", "projection"), ("key_ascending", "order"), ("declared_mutable_fields", "fields")] {
            add(self, name, kind);
        }
    }

    pub(super) fn scope_file(&self, scope: ScopeId) -> String {
        let mut current = Some(scope);
        while let Some(id) = current {
            if let Some(owner) = self.scopes[id].owner {
                return self.symbols[owner].file.clone();
            }
            if let Some(file) = self.files.iter().find(|f| f.scope == id) {
                return file.path.clone();
            }
            current = self.scopes[id].parent;
        }
        "<input>".into()
    }

    pub(super) fn note(&self, symbol: SymbolId) -> Note {
        let s = &self.symbols[symbol];
        let (line, column) = match s.origin {
            Origin::Node(node) => position(node),
            Origin::Builtin => (1, 1),
        };
        Note { file: s.file.clone(), line, column, declaration: s.name.clone() }
    }

    /// Record a diagnostic exactly as `Resolver.error` does, then stop.
    pub(super) fn error(&mut self, code: &'static str, message: String, at: &Value, scope: ScopeId, related: &[SymbolId]) -> Stop {
        let file = self.scope_file(scope);
        let (line, column) = position(at);
        let mut notes = Vec::new();
        for &symbol in related {
            let note = self.note(symbol);
            if !notes.contains(&note) {
                notes.push(note);
            }
        }
        let key = (code.to_owned(), message.clone(), file.clone(), line, column);
        if let Some(&existing) = self.diagnostic_index.get(&key) {
            for note in notes {
                if !self.diagnostics[existing].related.contains(&note) {
                    self.diagnostics[existing].related.push(note);
                }
            }
        } else {
            self.diagnostic_index.insert(key, self.diagnostics.len());
            self.diagnostics.push(Diagnostic { code, message, file, line, column, related: notes });
        }
        Stop
    }

    pub(super) fn static_paths(&mut self, root: &'a Value, scope: ScopeId) {
        let mut pending = vec![root];
        while let Some(node) = pending.pop() {
            let kind = self.kind(node);
            let labelled = kind == "projection_item"
                && Self::all_children(node).iter().any(|c| matches!(c, Value::Token(t) if t.text == "="));
            if STATIC_PATH_OWNERS.contains(&kind) || labelled {
                let role = kind.replace('_', " ");
                for path in self.children_of(node, "path") {
                    match self.static_names(path) {
                        Ok(Some(_)) => {}
                        Ok(None) => {
                            let _ = self.error("E_STATIC_PATH", format!("{role} requires a plain dotted name path"), path, scope, &[]);
                        }
                        Err((message, at)) => {
                            let _ = self.error("E_STATIC_PATH", format!("{role} {message}"), at, scope, &[]);
                        }
                    }
                }
            }
            let mut children = self.children(node);
            children.reverse();
            pending.extend(children);
        }
    }

    pub(super) fn insert(&mut self, scope: ScopeId, symbol: SymbolId) {
        let name = self.symbols[symbol].name.clone();
        if let Some(existing) = self.names(scope).get(&name) {
            let at = match self.symbols[symbol].origin { Origin::Node(n) => n, Origin::Builtin => self.files[0].root };
            let _ = self.error("E_DUPLICATE", format!("duplicate declaration {name}"), at, scope, &[existing]);
            return;
        }
        self.names_mut(scope).insert(&name, symbol);
        self.declared.push(symbol);
    }

    pub(super) fn collect(&mut self, node: &'a Value, scope: ScopeId, path: &str, visibility: &str, flags: &BTreeSet<String>) {
        let kind = self.kind(node);
        let mut visibility = visibility.to_owned();
        let mut flags = flags.clone();
        if kind == "specialization_decl" {
            return;
        }
        if kind == "declaration" {
            visibility = self.first(node, "visibility").map(|v| self.name_text(v)).unwrap_or_else(|| "private".into());
            for modifier in self.children_of(node, "declaration_modifier") {
                flags.insert(self.name_text(modifier));
            }
        }
        if kind == "signature_member" {
            if let Some(field) = self.first(node, "field_decl") {
                self.collect(field, scope, path, "public", &BTreeSet::new());
                return;
            }
        }
        if kind == "shared_inherit" && self.first(node, "name").is_none() {
            return;
        }
        if kind == "shared_inherit" {
            visibility = self.first(node, "visibility").map(|v| self.name_text(v)).unwrap_or_else(|| "private".into());
        }
        if let Some(&(_, definition)) = DEFINITIONS.iter().find(|(k, _)| *k == kind) {
            self.collect_definition(node, kind, definition, scope, path, visibility, flags);
            return;
        }
        if !COLLECT_SKIP.contains(&kind) {
            for child in self.children(node) {
                self.collect(child, scope, path, &visibility, &flags);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn collect_definition(&mut self, node: &'a Value, kind: &str, definition: &str, scope: ScopeId, path: &str,
                          visibility: String, flags: BTreeSet<String>) {
        let name = self.spelling(node);
        if name.is_empty() {
            return;
        }
        let symbol = self.symbol(&name, definition, Origin::Node(node), path, scope);
        self.symbols[symbol].visibility = visibility;
        self.symbols[symbol].flags = flags.into_iter().map(Some).collect();
        let leading: Vec<&str> = Self::tokens(node).into_iter().take(2).collect();
        if kind == "view_decl" && leading.first() == Some(&"contextual") {
            self.symbols[symbol].flags.insert(Some("contextual".into()));
        }
        if kind == "host_requirement" && leading == ["requires", "value"] {
            self.symbols[symbol].kind = "value".into();
        } else if kind == "host_requirement" && leading == ["requires", "task"] {
            self.symbols[symbol].kind = "task".into();
        }
        if kind == "signature_member" && leading.first() == Some(&"associated") {
            self.symbols[symbol].kind = "target".into();
            self.symbols[symbol].flags.insert(Some("associated".into()));
            self.symbols[symbol].flags.insert(Some("extern".into()));
        }
        let members = self.scope(Some(scope), Some(symbol));
        self.symbols[symbol].members = Some(members);
        self.insert(scope, symbol);
        if let Some(parameters) = self.first(node, "template_parameters") {
            let mut prefix = self.scope(Some(scope), Some(symbol));
            for formal_node in self.children(parameters) {
                let formal_kind = self.kind(formal_node);
                if formal_kind != "template_parameter" && formal_kind != "pack_parameter" {
                    continue;
                }
                let formal = self.make_formal(formal_node, members, prefix, path);
                let formal_name = self.symbols[formal].name.clone();
                if self.names(members).contains(&formal_name) {
                    let _ = self.error("E_DUPLICATE", format!("duplicate formal {formal_name}"), formal_node, members, &[]);
                }
                self.symbols[symbol].formals.push(formal);
                self.names_mut(members).insert(&formal_name, formal);
                let next = self.scope(Some(prefix), Some(symbol));
                self.names_mut(next).insert(&formal_name, formal);
                prefix = next;
            }
        }
        self.validate_clauses(node, false, scope);
        self.symbols[symbol].declaration_only =
            (kind == "module_decl" || kind == "world_decl") && self.first(node, "module_body").is_none();
        let body = self.declaration_body(node);
        if !std::ptr::eq(body, node) {
            for child in self.children(body) {
                self.collect(child, members, path, "public", &BTreeSet::new());
            }
        } else if CHILD_COLLECTING.contains(&kind) {
            for child in self.children(node) {
                let child_kind = self.kind(child);
                if child_kind != "name" && child_kind != "template_parameters" {
                    self.collect(child, members, path, "public", &BTreeSet::new());
                }
            }
        }
        if kind == "enum_decl" {
            for variant in self.children_of(node, "enum_name") {
                let variant_name: String = Self::tokens(variant).concat();
                let id = self.symbol(&variant_name, "enum_variant", Origin::Node(variant), path, members);
                self.insert(members, id);
            }
        }
        let mut declared = if kind == "policy_decl" { None } else { self.after_token(node, ":") };
        let symbol_kind = self.symbols[symbol].kind.clone();
        if matches!(symbol_kind.as_str(), "source" | "view" | "target") {
            declared = declared.or_else(|| self.after_token(node, "of"));
        }
        if kind == "use_field" {
            declared = self.children(node).first().copied();
        }
        if matches!(symbol_kind.as_str(), "type" | "intent" | "value_type" | "format") {
            declared = declared.or_else(|| self.after_token(node, "="));
        }
        self.symbols[symbol].declared_type = declared;
        if kind == "signature_member" {
            if let Some(field) = self.first(node, "field_decl") {
                self.collect(field, scope, path, "public", &BTreeSet::new());
            }
        }
    }

    pub(super) fn make_formal(&mut self, node: &'a Value, scope: ScopeId, prefix: ScopeId, path: &str) -> SymbolId {
        let pack = self.kind(node) == "pack_parameter";
        let category = if pack { Some("pack".into()) } else { self.parameter_kind(node) };
        let family = category.as_deref() == Some("module_family");
        let flag = if family { Some("family".to_owned()) } else { category };
        let marks: Vec<&str> = Self::all_children(node)
            .iter()
            .filter_map(|c| if let Value::Token(t) = c { Some(t.text.as_str()) } else { None })
            .collect();
        let constraint = if marks.contains(&":") { self.after_token(node, ":") } else { None };
        let default = if marks.contains(&"=") { self.children(node).last().copied() } else { None };
        let name = self.spelling(node);
        let formal = self.symbol(&name, "parameter", Origin::Node(node), path, scope);
        let public = Self::tokens(node).first() == Some(&"public");
        let f = &mut self.symbols[formal];
        f.visibility = if public { "public" } else { "private" }.into();
        f.flags.insert(flag);
        f.constraint = constraint;
        f.default = default;
        f.constraint_scope = Some(prefix);
        if family {
            let members = self.scope(Some(prefix), Some(formal));
            self.symbols[formal].members = Some(members);
            let mut inner = self.scope(Some(prefix), Some(formal));
            if let Some(nested) = self.first(node, "template_parameters") {
                let nested_formals: Vec<&'a Value> = self
                    .children(nested)
                    .into_iter()
                    .filter(|c| matches!(self.kind(c), "template_parameter" | "pack_parameter"))
                    .collect();
                for child in nested_formals {
                    let item = self.make_formal(child, members, inner, path);
                    let item_name = self.symbols[item].name.clone();
                    self.symbols[formal].formals.push(item);
                    self.names_mut(members).insert(&item_name, item);
                    let next = self.scope(Some(inner), Some(formal));
                    self.names_mut(next).insert(&item_name, item);
                    inner = next;
                }
            }
            self.symbols[formal].constraint_scope = Some(inner);
        }
        formal
    }

    pub(super) fn validate_clauses(&mut self, node: &'a Value, specialization: bool, scope: ScopeId) {
        for (kind, label) in [("template_requires_clause", "requires"), ("template_requires_all_clause", "requires all")] {
            let clauses = self.children_of(node, kind);
            if clauses.len() > 1 {
                let _ = self.error("E_TEMPLATE_REQUIREMENT", format!("a declaration may have only one {label} clause"), clauses[1], scope, &[]);
            }
            if specialization && kind == "template_requires_all_clause" && !clauses.is_empty() {
                let _ = self.error("E_TEMPLATE_REQUIREMENT", "requires all is permitted only on a primary declaration".into(), clauses[0], scope, &[]);
            }
        }
    }
}
