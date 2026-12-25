//! Construction, static path admission and declaration collection. Collection walks
//! the tree only to find declaring nodes; what a declaration says is read from its
//! `DeclarationView`.

use garns_syntax::{Parser, Value};

use super::files::FileIndex;
use super::kinds::{FormalCategory, Kind, Modifiers, ParameterKind, Visibility};
use super::model::*;
use super::references::static_names;
use super::syntax::{declaring_nodes, definition, owns_static_paths, DeclarationView, Declaring, ExportView, FormalView, ImportView};
use super::{Core, File, LinkState};
use crate::cst::{after_token, descendant_tokens, has_token, nodes, Grammar};
use crate::intern::map;

fn malformed(path: &str, failure: Malformed) -> String {
    format!("E_INTERNAL: malformed syntax tree at {path}:{}:{}: {}", failure.line, failure.column, failure.what)
}

// Only the syntax operator can select this family. Keep both symbols out
// of the builtins name table, including the variadic parameter.
fn union_constructor(symbols: &mut Arena<SymbolId, Symbol<'_>>, scope: ScopeId) -> SymbolId {
    let alternatives = symbols.push(Symbol {
        name: "<alternatives>".into(),
        origin: Origin::Builtin,
        scope,
        visibility: Visibility::Private,
        formals: Vec::new(),
        entity: Entity::Formal(Formal { role: FormalRole::Pack, constraint: None, default: None, constraint_scope: scope }),
    });
    symbols.push(Symbol {
        name: "<type_union>".into(),
        origin: Origin::Builtin,
        scope,
        visibility: Visibility::Private,
        formals: vec![alternatives],
        entity: Entity::Builtin(Kind::BuiltinType),
    })
}

impl<'a> Core<'a> {
    /// Collect `documents` (path, syntax tree) as `Resolver.__init__` does.
    pub fn new(parser: &'a Parser, documents: &'a [(String, Value)]) -> Result<Self, String> {
        let mut scopes = Arena::new();
        let builtins = scopes.push(Scope { parent: None, role: ScopeRole::Builtins, names: NamesRef::Own(Names::new()) });
        let mut symbols = Arena::new();
        let type_union = union_constructor(&mut symbols, builtins);
        let mut core = Self {
            grammar: Grammar::new(parser),
            symbols,
            type_union,
            declared: Vec::new(),
            pending_operators: Vec::new(),
            operators: Vec::new(),
            scopes,
            files: Arena::new(),
            file_index: FileIndex::new(),
            exports: Arena::new(),
            builtins,
            diagnostics: Diagnostics::default(),
            deployment_imports: map(),
            import_stack: Vec::new(),
            unsupported: Vec::new(),
            counters: Counters::default(),
            lookup_cache: std::cell::RefCell::new(map()),
            lookup_names: std::cell::RefCell::new(map()),
            prefixes: map(),
            prefix_chains: Vec::new(),
            stack_top: 0,
            deepest_link: 0,
            link_stack_bytes: 0,
        };
        core.bootstrap();
        let g = core.grammar;
        for (path, root) in documents {
            let file = core.files.next_id();
            core.file_index.add(path, file).map_err(|e| format!("E_INTERNAL: {e}"))?;
            let scope = core.new_scope(Some(builtins), ScopeRole::File(file));
            let imports = ImportView::decode_all(g, root).map_err(|e| malformed(path, e))?;
            let exports = ExportView::decode_all(g, root).map_err(|e| malformed(path, e))?;
            core.files.push(File { path: path.clone(), root, scope, state: LinkState::Unlinked, imports, exports });
            core.static_paths(root, scope);
            core.collect(root, scope, file, Declaring { visibility: Visibility::Public, modifiers: Modifiers::NONE }).map_err(|e| malformed(path, e))?;
            core.check_packs(root, scope, file).map_err(|e| malformed(path, e))?;
        }
        // Append two-token constraints after source declarations to keep their IDs stable.
        core.builtin("external resource", Kind::BuiltinType);
        core.builtin("keyless resource", Kind::ResourceKind);
        // The empty structural record has no lexical identifier.
        core.builtin("{}", Kind::BuiltinType);
        Ok(core)
    }

    fn builtin(&mut self, name: &str, kind: Kind) -> SymbolId {
        let builtins = self.builtins;
        let id = self.symbols.push(Symbol {
            name: name.into(),
            origin: Origin::Builtin,
            scope: builtins,
            visibility: Visibility::Public,
            formals: Vec::new(),
            entity: Entity::Builtin(kind),
        });
        self.bind(builtins, name, id);
        id
    }

    fn bootstrap(&mut self) {
        for name in ["Integer", "Boolean", "Float64", "ExactNumber", "Text", "Bytes", "Unit", "null"] {
            self.builtin(name, Kind::BuiltinType);
        }
        for (name, arity) in [("identity", 1), ("list", 1), ("set", 1), ("object", 2), ("optional", 1), ("Patch", 1)] {
            let id = self.builtin(name, Kind::BuiltinType);
            let tag = match name {
                "identity" => ParameterKind::Target,
                "Patch" => ParameterKind::Fields,
                _ => ParameterKind::Type,
            };
            for index in 0..arity {
                let formal = self.symbols.push(Symbol {
                    name: format!("T{index}"),
                    origin: Origin::Builtin,
                    scope: self.builtins,
                    visibility: Visibility::Public,
                    formals: Vec::new(),
                    entity: Entity::Formal(Formal {
                        role: FormalRole::Tagged(tag),
                        constraint: None,
                        default: None,
                        constraint_scope: self.builtins,
                    }),
                });
                self.symbols[id].formals.push(formal);
            }
        }
        self.builtin("resource", Kind::ResourceKind);
        for name in ["row", "context", "IdentityRoleTarget"] {
            self.builtin(name, Kind::ConstraintConstructor);
        }
        for name in ["length", "trim", "matches", "present", "absent", "revision", "transaction_time", "pack_length", "pack_element"] {
            self.builtin(name, Kind::BuiltinFunction);
        }
        for (name, kind) in [("all_authorized", Kind::Projection), ("key_ascending", Kind::Order), ("declared_mutable_fields", Kind::Fields)] {
            self.builtin(name, kind);
        }
    }

    /// Static path admission: every `path` of an owning rule must be a plain dotted name.
    fn static_paths(&mut self, root: &'a Value, scope: ScopeId) {
        let g = self.grammar;
        let mut pending = vec![(root, false)];
        while let Some((node, specialized)) = pending.pop() {
            let rule = g.rule(node);
            // Specialization bodies are collected lazily. Reject extensions even
            // in candidates that are never instantiated.
            let specialized = specialized || rule == "specialization_decl";
            if specialized && rule == "operator_decl" {
                let _ = self.error("E_TYPE", "operator declared inside a specialization".into(), node, scope, &[]);
            }
            if rule == "constant_decl" {
                if specialized {
                    let _ = self.error("E_TYPE", "constant declared inside a specialization".into(), node, scope, &[]);
                }
                // Retain the expression grammar's NUMBER leaf for graph consumers.
                if let Some(literal) = after_token(node, "=")
                    && descendant_tokens(literal).any(|t| t.text.contains(['.', 'e', 'E']))
                {
                    let _ = self.error("E_TYPE", "constant requires an integer literal".into(), literal, scope, &[]);
                }
            }
            let labelled = rule == "projection_item" && has_token(node, "=");
            if owns_static_paths(rule) || labelled {
                let role = rule.replace('_', " ");
                for path in g.named(node, "path") {
                    match static_names(g, path) {
                        Ok(Some(_)) => {}
                        Ok(None) => {
                            let _ = self.error("E_STATIC_PATH", format!("{role} requires a plain dotted name path"), path, scope, &[]);
                        }
                        Err(shape) => {
                            let _ = self.error("E_STATIC_PATH", format!("{role} {}", shape.message), shape.at, scope, &[]);
                        }
                    }
                }
            }
            let start = pending.len();
            pending.extend(nodes(node).map(|child| (child, specialized)));
            pending[start..].reverse();
        }
    }

    /// `Resolver._collect`: declare the declaring nodes under `node` that belong to `scope`.
    pub(super) fn collect(&mut self, node: &'a Value, scope: ScopeId, file: FileId, context: Declaring) -> Result<(), Malformed> {
        let g = self.grammar;
        if g.is(node, "operator_decl") {
            self.pending_operators.push((scope, node));
            return Ok(());
        }
        let mut found = Vec::new();
        declaring_nodes(g, node, context, &mut found)?;
        for (declaring, context) in found {
            let rule = g.rule(declaring);
            if let Some(kind) = definition(rule) {
                self.declare(declaring, rule, kind, scope, file, context)?;
            }
        }
        Ok(())
    }

    fn declare(&mut self, node: &'a Value, rule: &str, kind: Kind, scope: ScopeId, file: FileId, context: Declaring) -> Result<(), Malformed> {
        let g = self.grammar;
        let Some(view) = DeclarationView::decode(g, node, rule, kind)? else {
            return Ok(()); // a non-static path name: static path admission reports it
        };
        let symbol = self.symbols.next_id();
        let members = self.new_scope(Some(scope), ScopeRole::Owned(symbol));
        self.symbols.push(Symbol {
            name: view.name.clone(),
            origin: Origin::Node { file, node },
            scope,
            visibility: context.visibility,
            formals: Vec::new(),
            entity: Entity::Declaration(Declaration {
                kind: view.kind,
                members,
                modifiers: context.modifiers.union(view.marks),
                declared_type: view.declared_type,
                declaration_only: view.declaration_only,
            }),
        });
        self.insert(scope, symbol, node);
        if !view.formals.is_empty() {
            let mut prefix = self.formal_prefix(scope, symbol);
            for formal_view in &view.formals {
                let formal = self.make_formal(formal_view, members, prefix, file);
                let name = &formal_view.name;
                if self.names(members).contains(name) {
                    let _ = self.error("E_DUPLICATE", format!("duplicate formal {name}"), formal_view.node, members, &[]);
                }
                self.symbols[symbol].formals.push(formal);
                self.bind(members, name, formal);
                prefix = self.next_prefix(prefix, symbol, name, formal);
            }
        }
        self.validate_clauses(&view.requires, &view.requires_all, scope);
        for &child in &view.members {
            self.collect(child, members, file, Declaring { visibility: Visibility::Public, modifiers: Modifiers::NONE })?;
        }
        self.collect_base_views(node, kind, members, file)?;
        for (name, variant) in &view.variants {
            let id = self.symbols.push(Symbol {
                name: name.clone(),
                origin: Origin::Node { file, node: variant },
                scope: members,
                visibility: Visibility::Public,
                formals: Vec::new(),
                entity: Entity::EnumVariant,
            });
            self.insert(members, id, variant);
        }
        if view.kind == Kind::Deployment && self.scopes[scope].role == ScopeRole::File(file) {
            let imports = ImportView::decode_all(g, node)?;
            self.deployment_imports.insert(symbol, imports);
        }
        Ok(())
    }

    // A named base has a stable instance path under its derived owner.
    // Reuse the ordinary creation machinery for binding, selection and graph
    // publication. Unnamed bases and shared providers do not create a site.
    pub(super) fn collect_base_views(&mut self, node: &'a Value, kind: Kind, scope: ScopeId, file: FileId) -> Result<(), Malformed> {
        if !matches!(kind, Kind::Module | Kind::World) {
            return Ok(());
        }
        let g = self.grammar;
        for spec in g.named(node, "base_spec") {
            let Some(name) = g.first(spec, "name").and_then(crate::cst::first_text) else { continue };
            if let Some(other) = self.names(scope).get(name) {
                let _ = self.error("E_INHERITANCE_ALIAS", format!("colliding inheritance alias {name}"), spec, scope, &[other]);
                continue;
            }
            let public = Declaring { visibility: Visibility::Public, modifiers: Modifiers::NONE };
            self.declare(spec, "base_spec", Kind::Instance, scope, file, public)?;
        }
        Ok(())
    }

    /// `Resolver.make_formal`: a formal of a header whose earlier formals are in `prefix`.
    pub(super) fn make_formal(&mut self, view: &FormalView<'a>, scope: ScopeId, prefix: ScopeId, file: FileId) -> SymbolId {
        let formal = self.symbols.next_id();
        let role = match view.category {
            FormalCategory::Tagged(kind) => FormalRole::Tagged(kind),
            FormalCategory::Module => FormalRole::Module,
            FormalCategory::Pack => FormalRole::Pack,
            FormalCategory::Family => FormalRole::Family { members: self.new_scope(Some(prefix), ScopeRole::Owned(formal)) },
        };
        self.symbols.push(Symbol {
            name: view.name.clone(),
            origin: Origin::Node { file, node: view.node },
            scope,
            visibility: if view.public { Visibility::Public } else { Visibility::Private },
            formals: Vec::new(),
            entity: Entity::Formal(Formal { role, constraint: view.constraint, default: view.default, constraint_scope: prefix }),
        });
        if let FormalRole::Family { members } = role {
            let mut inner = self.formal_prefix(prefix, formal);
            for nested in &view.nested {
                let item = self.make_formal(nested, members, inner, file);
                self.symbols[formal].formals.push(item);
                self.bind(members, &nested.name, item);
                inner = self.next_prefix(inner, formal, &nested.name, item);
            }
            if let Entity::Formal(family) = &mut self.symbols[formal].entity {
                family.constraint_scope = inner;
            }
        }
        formal
    }

    /// At most one `requires` and one `requires all` clause per declaration.
    fn validate_clauses(&mut self, requires: &[&'a Value], requires_all: &[&'a Value], scope: ScopeId) {
        for (clauses, label) in [(requires, "requires"), (requires_all, "requires all")] {
            if clauses.len() > 1 {
                let message = format!("a declaration may have only one {label} clause");
                let _ = self.error("E_TEMPLATE_REQUIREMENT", message, clauses[1], scope, &[]);
            }
        }
    }
}
