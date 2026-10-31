//! Resolver core (Rust resolver plan, Phase 2): loading, static path admission,
//! declaration collection, scopes, imports and exports.
//!
//! Behavior follows the Python reference up to the point where it starts checking
//! (`Resolver.__init__` followed by `link_file` for every file). `dump` renders the
//! state in the same canonical form as `tools/core_parity.py`, so the two can be
//! compared program by program.

pub mod model;

use std::collections::BTreeSet;

use garns_syntax::{Parser, Value};
use serde_json::{json, Value as Json};

use crate::cst::position;
use crate::intern::{map, Map};
use model::*;

const DEFINITIONS: &[(&str, &str)] = &[
    ("module_decl", "module"), ("concept_decl", "concept"), ("create_decl", "instance"),
    ("alias_template_decl", "name_alias"), ("name_alias_decl", "name_alias"),
    ("world_decl", "world"), ("build_decl", "build"), ("deployment_decl", "deployment"),
    ("renamer_decl", "renamer"), ("primitive_decl", "primitive"), ("alias_decl", "type"),
    ("intent_decl", "intent"), ("enum_decl", "enum"), ("value_decl", "value_type"),
    ("format_decl", "format"), ("record_decl", "record"), ("trait_decl", "trait"),
    ("context_decl", "context"), ("resource_decl", "target"), ("policy_decl", "policy"),
    ("predicate_decl", "predicate"), ("source_decl", "source"), ("view_decl", "view"),
    ("contextual_decl", "function"), ("derived_decl", "derived"), ("member_decl", "member"),
    ("signature_decl", "signature"), ("operation_decl", "operation"), ("query_decl", "query"),
    ("question_decl", "question"), ("recipe_decl", "recipe"), ("profile_decl", "profile"),
    ("workflow_decl", "workflow"), ("coordination_decl", "coordination"),
    ("representation_catalogue", "representation_catalogue"), ("field_decl", "field"),
    ("relationship_decl", "field"), ("use_field", "field"), ("host_requirement", "host"),
    ("profile_member", "derived_operation"), ("signature_member", "method"),
    ("context_use", "context_alias"), ("shared_inherit", "shared"), ("catalogue_decl", "catalogue"),
    ("store_decl", "store"), ("projection_decl", "projection"), ("replica_decl", "replica"),
];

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

const BODIES: &[&str] = &["module_body", "record_body", "resource_body", "operation_body", "read_body"];
const EXTENTS: &[&str] = &["record_extent", "conformed_record_extent", "resource_extent", "conformed_resource_extent"];
const CHILD_COLLECTING: &[&str] = &[
    "resource_decl", "signature_decl", "enum_decl", "world_decl", "build_decl", "deployment_decl", "profile_decl",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum FileState {
    Busy,
    Done,
}

struct File<'a> {
    path: String,
    root: &'a Value,
    scope: ScopeId,
}

pub struct Core<'a> {
    parser: &'a Parser,
    pub symbols: Vec<Symbol<'a>>,
    /// The reference's `self.symbols`: declarations in collection order (no formals).
    pub declared: Vec<SymbolId>,
    pub scopes: Vec<Scope>,
    files: Vec<File<'a>>,
    file_index: Map<String, usize>,
    pub exports: Vec<Names>,
    export_index: Map<String, usize>,
    file_state: Map<String, FileState>,
    builtins: ScopeId,
    pub diagnostics: Vec<Diagnostic>,
    diagnostic_index: Map<(String, String, String, usize, usize), usize>,
    /// Name lookups that need more than the core resolves (for example a member of a
    /// created instance), recorded instead of guessed.
    pub unsupported: Vec<String>,
}

// ---- Syntax helpers (the reference's cst.py / model.py) ---------------------------------

impl<'a> Core<'a> {
    fn kind(&self, value: &Value) -> &'a str {
        match value {
            Value::Tree(node) => self.parser.symbol(node.kind),
            Value::Token(token) => self.parser.symbol(token.kind),
        }
    }

    fn is_node(value: &Value) -> bool {
        matches!(value, Value::Tree(_))
    }

    fn children(&self, value: &'a Value) -> Vec<&'a Value> {
        match value {
            Value::Tree(node) => node.children.iter().filter(|c| Self::is_node(c)).collect(),
            Value::Token(_) => Vec::new(),
        }
    }

    fn children_of(&self, value: &'a Value, kind: &str) -> Vec<&'a Value> {
        self.children(value).into_iter().filter(|c| self.kind(c) == kind).collect()
    }

    fn first(&self, value: &'a Value, kind: &str) -> Option<&'a Value> {
        self.children(value).into_iter().find(|c| self.kind(c) == kind)
    }

    fn tokens(value: &Value) -> Vec<&str> {
        let mut out = Vec::new();
        fn walk<'v>(value: &'v Value, out: &mut Vec<&'v str>) {
            match value {
                Value::Token(token) => out.push(token.text.as_str()),
                Value::Tree(node) => node.children.iter().for_each(|c| walk(c, out)),
            }
        }
        walk(value, &mut out);
        out
    }

    fn all_children(value: &'a Value) -> &'a [Value] {
        match value {
            Value::Tree(node) => &node.children,
            Value::Token(_) => &[],
        }
    }

    fn after_token(&self, value: &'a Value, text: &str) -> Option<&'a Value> {
        let mut found = false;
        for item in Self::all_children(value) {
            if found && Self::is_node(item) {
                return Some(item);
            }
            if let Value::Token(token) = item {
                if token.text == text {
                    found = true;
                }
            }
        }
        None
    }

    fn name_text(&self, value: &'a Value) -> String {
        Self::tokens(value).first().map(|s| s.to_string()).unwrap_or_default()
    }

    fn spelling(&self, value: &'a Value) -> String {
        if let Some(named) = self.first(value, "name") {
            return self.name_text(named);
        }
        if let Some(path) = self.first(value, "path") {
            return self.static_names(path).ok().flatten().map(|n| n.join(".")).unwrap_or_default();
        }
        String::new()
    }

    fn declaration_body(&self, value: &'a Value) -> &'a Value {
        if BODIES.contains(&self.kind(value)) {
            return value;
        }
        for part in self.children(value) {
            if BODIES.contains(&self.kind(part)) {
                return part;
            }
            if EXTENTS.contains(&self.kind(part)) {
                let body = self.declaration_body(part);
                if !std::ptr::eq(body, part) {
                    return body;
                }
            }
        }
        value
    }

    /// `static_names`: a plain dotted path, `Ok(None)` for other reference shapes, and
    /// `Err((message, node))` where the reference raises `CSTError`.
    fn static_names(&self, value: &'a Value) -> Result<Option<Vec<String>>, (String, &'a Value)> {
        let kind = self.kind(value);
        if kind == "callable_path" {
            let parts = Self::all_children(value);
            let first_is_name = matches!(parts.first(), Some(Value::Token(t)) if self.parser.symbol(t.kind) == "NAME");
            if parts.is_empty() || !first_is_name || parts.len() % 2 != 1 {
                return Ok(None);
            }
            let mut result = vec![Self::tokens(&parts[0])[0].to_string()];
            let mut index = 1;
            while index < parts.len() {
                let dot = matches!(&parts[index], Value::Token(t) if t.text == ".");
                if !dot || self.kind(&parts[index + 1]) != "name" {
                    return Ok(None);
                }
                result.push(self.name_text(&parts[index + 1]));
                index += 2;
            }
            return Ok(Some(result));
        }
        let value = self.scalar(value);
        let kind = self.kind(value);
        if kind == "name" || kind == "identifier" {
            return Ok(Some(vec![self.name_text(value)]));
        }
        if kind != "path" && kind != "postfix" {
            return Ok(None);
        }
        let parts = self.children(value);
        let Some(root) = parts.first() else {
            return Err(("missing reference receiver".into(), value));
        };
        let mut names = Vec::new();
        let rooted = self.kind(root) == "name";
        if rooted {
            names.push(self.name_text(root));
        }
        let mut plain = rooted;
        for part in &parts[1..] {
            match self.kind(part) {
                "pack_index" => plain = false,
                "postfix_part" => match self.step_member(part)? {
                    Some(name) => names.push(name),
                    None => plain = false,
                },
                _ => return Err(("unexpected reference syntax child".into(), part)),
            }
        }
        Ok(plain.then_some(names))
    }

    /// The member name of a `. name` postfix step; `None` for other step kinds.
    fn step_member(&self, part: &'a Value) -> Result<Option<String>, (String, &'a Value)> {
        let parts = self.children(part);
        let texts: Vec<&str> = Self::all_children(part)
            .iter()
            .filter_map(|c| if let Value::Token(t) = c { Some(t.text.as_str()) } else { None })
            .collect();
        if parts.iter().any(|p| self.kind(p) == "bracket_arguments") {
            return Ok(None);
        }
        if texts.first() == Some(&".") && parts.len() == 1 && self.kind(parts[0]) == "name" {
            return Ok(Some(self.name_text(parts[0])));
        }
        if matches!(texts.first(), Some(&"(") | Some(&"without")) || (texts.first() == Some(&"[") && parts.len() == 1) {
            return Ok(None);
        }
        Err(("unknown reference suffix".into(), part))
    }

    fn scalar(&self, mut value: &'a Value) -> &'a Value {
        loop {
            let kind = self.kind(value);
            let parts = self.children(value);
            if (kind == "boolean_sequence" || kind == "argument_boolean") && parts.len() == 1 {
                value = parts[0];
                continue;
            }
            if kind == "argument" && !parts.is_empty() {
                value = *parts.last().unwrap();
                continue;
            }
            return value;
        }
    }

    fn parameter_kind(&self, value: &'a Value) -> Option<String> {
        if let Some(tagged) = self.first(value, "parameter_kind") {
            return Some(self.name_text(tagged));
        }
        let module = Self::all_children(value).iter().any(|c| matches!(c, Value::Token(t) if t.text == "module"));
        if module {
            return Some(if self.first(value, "template_parameters").is_some() { "module_family" } else { "module" }.into());
        }
        None
    }
}

// ---- Construction, diagnostics, collection ----------------------------------------------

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

    fn scope(&mut self, parent: Option<ScopeId>, owner: Option<SymbolId>) -> ScopeId {
        self.scopes.push(Scope { parent, owner, names: NamesRef::Own(Names::new()) });
        self.scopes.len() - 1
    }

    pub fn names(&self, scope: ScopeId) -> &Names {
        match &self.scopes[scope].names {
            NamesRef::Own(names) => names,
            NamesRef::Exports(index) => &self.exports[*index],
        }
    }

    fn names_mut(&mut self, scope: ScopeId) -> &mut Names {
        match self.scopes[scope].names {
            NamesRef::Own(ref mut names) => names,
            NamesRef::Exports(index) => &mut self.exports[index],
        }
    }

    fn symbol(&mut self, name: &str, kind: &str, origin: Origin<'a>, file: &str, scope: ScopeId) -> SymbolId {
        self.symbols.push(Symbol {
            name: name.into(), kind: kind.into(), origin, file: file.into(), scope,
            visibility: "public".into(), flags: BTreeSet::new(), members: None, formals: Vec::new(),
            constraint: None, default: None, constraint_scope: None, declared_type: None,
            declaration_only: false,
        });
        self.symbols.len() - 1
    }

    fn bootstrap(&mut self) {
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

    fn scope_file(&self, scope: ScopeId) -> String {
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

    fn note(&self, symbol: SymbolId) -> Note {
        let s = &self.symbols[symbol];
        let (line, column) = match s.origin {
            Origin::Node(node) => position(node),
            Origin::Builtin => (1, 1),
        };
        Note { file: s.file.clone(), line, column, declaration: s.name.clone() }
    }

    /// Record a diagnostic exactly as `Resolver.error` does, then stop.
    fn error(&mut self, code: &'static str, message: String, at: &Value, scope: ScopeId, related: &[SymbolId]) -> Stop {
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

    fn static_paths(&mut self, root: &'a Value, scope: ScopeId) {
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

    fn insert(&mut self, scope: ScopeId, symbol: SymbolId) {
        let name = self.symbols[symbol].name.clone();
        if let Some(existing) = self.names(scope).get(&name) {
            let at = match self.symbols[symbol].origin { Origin::Node(n) => n, Origin::Builtin => self.files[0].root };
            let _ = self.error("E_DUPLICATE", format!("duplicate declaration {name}"), at, scope, &[existing]);
            return;
        }
        self.names_mut(scope).insert(&name, symbol);
        self.declared.push(symbol);
    }

    fn collect(&mut self, node: &'a Value, scope: ScopeId, path: &str, visibility: &str, flags: &BTreeSet<String>) {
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
    fn collect_definition(&mut self, node: &'a Value, kind: &str, definition: &str, scope: ScopeId, path: &str,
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

    fn make_formal(&mut self, node: &'a Value, scope: ScopeId, prefix: ScopeId, path: &str) -> SymbolId {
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

    fn validate_clauses(&mut self, node: &'a Value, specialization: bool, scope: ScopeId) {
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

// ---- Linking: imports and exports ---------------------------------------------------------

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

    fn exports_for(&mut self, path: &str) -> usize {
        if let Some(&index) = self.export_index.get(path) {
            return index;
        }
        self.exports.push(Names::new());
        self.export_index.insert(path.to_owned(), self.exports.len() - 1);
        self.exports.len() - 1
    }

    fn link_file(&mut self, path: &str, chain: &[String]) -> Outcome<()> {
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

    fn link_import(&mut self, node: &'a Value, path: &str, scope: ScopeId, chain: &[String], exports: Option<usize>) {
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

    fn bind_alias(&mut self, scope: ScopeId, name: &str, symbol: SymbolId, node: &'a Value) {
        if let Some(existing) = self.names(scope).get(name) {
            let _ = self.error("E_DUPLICATE", format!("colliding alias {name}"), node, scope, &[existing]);
        } else {
            self.names_mut(scope).insert(name, symbol);
        }
    }

    fn export_alias(&mut self, exports: usize, name: &str, symbol: SymbolId, node: &'a Value, scope: ScopeId) {
        if let Some(existing) = self.exports[exports].get(name) {
            let _ = self.error("E_DUPLICATE_EXPORT", format!("duplicate export {name}"), node, scope, &[existing]);
        } else {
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

// ---- Canonical dump (tools/core_parity.py) -----------------------------------------------

impl<'a> Core<'a> {
    fn position_of(&self, symbol: SymbolId) -> Json {
        let (line, column) = match self.symbols[symbol].origin {
            Origin::Node(node) => position(node),
            Origin::Builtin => (1, 1),
        };
        json!([line, column])
    }

    fn where_json(&self, symbol: SymbolId, index: &Map<SymbolId, usize>) -> Json {
        if let Some(&i) = index.get(&symbol) {
            return json!(["symbol", i]);
        }
        let s = &self.symbols[symbol];
        let (line, column) = match s.origin {
            Origin::Node(node) => position(node),
            Origin::Builtin => (1, 1),
        };
        json!(["other", s.kind, s.name, s.file, line, column])
    }

    fn scope_owner_json(&self, scope: ScopeId, index: &Map<SymbolId, usize>) -> Json {
        let mut current = Some(scope);
        while let Some(id) = current {
            if let Some(owner) = self.scopes[id].owner {
                return self.where_json(owner, index);
            }
            if let Some(file) = self.files.iter().find(|f| f.scope == id) {
                return json!(["file", file.path]);
            }
            current = self.scopes[id].parent;
        }
        Json::Null
    }

    fn names_json(&self, scope: Option<ScopeId>, index: &Map<SymbolId, usize>) -> Json {
        let Some(scope) = scope else { return Json::Null };
        let mut entries: Vec<(String, Json)> =
            self.names(scope).iter().map(|(n, s)| (n.to_owned(), self.where_json(s, index))).collect();
        entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.to_string().cmp(&b.1.to_string())));
        Json::Array(entries.into_iter().map(|(n, w)| json!([n, w])).collect())
    }

    fn flags_json(flags: &BTreeSet<Option<String>>) -> Json {
        Json::Array(flags.iter().map(|f| f.as_ref().map_or(Json::Null, |s| json!(s))).collect())
    }

    pub fn dump(&self) -> Json {
        let index: Map<SymbolId, usize> = self.declared.iter().enumerate().map(|(i, &s)| (s, i)).collect();
        let symbols: Vec<Json> = self
            .declared
            .iter()
            .map(|&id| {
                let s = &self.symbols[id];
                json!({
                    "name": s.name, "kind": s.kind, "file": s.file, "at": self.position_of(id),
                    "visibility": s.visibility, "flags": Self::flags_json(&s.flags),
                    "scope": self.scope_owner_json(s.scope, &index),
                    "declared_type": s.declared_type.is_some(), "declaration_only": s.declaration_only,
                    "formals": s.formals.iter().map(|&f| {
                        let f = &self.symbols[f];
                        json!({"name": f.name, "flags": Self::flags_json(&f.flags), "visibility": f.visibility,
                               "constraint": f.constraint.is_some(), "default": f.default.is_some(),
                               "formals": f.formals.len()})
                    }).collect::<Vec<_>>(),
                    "members": self.names_json(s.members, &index),
                })
            })
            .collect();
        let mut files = serde_json::Map::new();
        for file in &self.files {
            files.insert(file.path.clone(), self.names_json(Some(file.scope), &index));
        }
        let mut exports = serde_json::Map::new();
        for (path, &i) in self.export_index.iter() {
            let mut entries: Vec<(String, Json)> =
                self.exports[i].iter().map(|(n, s)| (n.to_owned(), self.where_json(s, &index))).collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.to_string().cmp(&b.1.to_string())));
            exports.insert(path.clone(), Json::Array(entries.into_iter().map(|(n, w)| json!([n, w])).collect()));
        }
        let mut rows: Vec<(&str, &str, &str, usize, usize, Vec<String>)> = self
            .diagnostics
            .iter()
            .map(|d| {
                let mut related: Vec<String> = d
                    .related
                    .iter()
                    .map(|n| {
                        // The reference's json.dumps(note, sort_keys=True) spelling.
                        format!(
                            "{{\"column\": {}, \"declaration\": {}, \"file\": {}, \"line\": {}}}",
                            n.column,
                            serde_json::to_string(&n.declaration).unwrap(),
                            serde_json::to_string(&n.file).unwrap(),
                            n.line
                        )
                    })
                    .collect();
                related.sort();
                (d.code, d.message.as_str(), d.file.as_str(), d.line, d.column, related)
            })
            .collect();
        // The reference sorts [code, message, file, line, column, notes] lists.
        rows.sort();
        let diagnostics: Vec<Json> = rows
            .into_iter()
            .map(|(code, message, file, line, column, related)| json!([code, message, file, line, column, related]))
            .collect();
        json!({"symbols": symbols, "files": files, "exports": exports, "diagnostics": diagnostics})
    }
}

/// Parse, collect and link `files` (path, source), and return the canonical dump.
pub fn core_dump(parser: &Parser, files: &[(String, String)]) -> Result<Json, String> {
    let mut documents = Vec::with_capacity(files.len());
    for (path, source) in files {
        let (root, _) = parser.parse(source).map_err(|failure| match failure {
            garns_syntax::Failure::Syntax { message, .. } => format!("syntax error in {path}: {message}"),
            garns_syntax::Failure::Internal(message) => format!("internal parser error: {message}"),
            garns_syntax::Failure::Limit => "syntax tree exceeds the depth limit".to_owned(),
        })?;
        documents.push((path.clone(), root));
    }
    let mut core = Core::new(parser, &documents);
    core.link_all();
    let mut dump = core.dump();
    if !core.unsupported.is_empty() {
        dump["unsupported"] = json!(core.unsupported);
    }
    Ok(dump)
}
