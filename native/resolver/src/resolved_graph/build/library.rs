//! Whole-document validation is independent of graph root publication.
use super::*;
mod analysis;
mod completion;
mod proofs;
mod representation;
use crate::cst::{after_token, descendant_tokens, position};
use crate::declarations::{
    kinds::Kind,
    model::{Diagnostics, Id, ScopeId, ScopeRole},
    references::plain_path,
};
use crate::templates::{Category, QueryDiagnostics};
use serde_json::{Value as Json, json};
use std::collections::{HashSet, VecDeque};

impl<'a> ApplicationDocuments<'a> {
    /// Explicit filesystem boundary for trusted CLI inputs. Never used by check.
    pub fn load(parser: &'a Parser, paths: Vec<String>) -> Result<Self, Error> {
        Self::load_cached(parser, paths, None)
    }

    pub fn load_cached(
        parser: &'a Parser,
        paths: Vec<String>,
        cache: Option<&std::path::Path>,
    ) -> Result<Self, Error> {
        use sha2::{Digest, Sha256};
        let mut pending = VecDeque::from(paths);
        let mut imports = std::collections::HashMap::<String, (String, usize, usize)>::new();
        let mut seen = HashSet::new();
        let mut trees = vec![];
        let g = crate::cst::Grammar::new(parser);
        while let Some(path) = pending.pop_front() {
            if !seen.insert(files::key(&path)) {
                continue;
            }
            let text = std::fs::read_to_string(&path).map_err(|e| {
                if let Some((file, line, column)) = imports.get(&files::key(&path)) {
                    error(
                        "E_IMPORT_LOAD",
                        format!("{path}: {e}"),
                        Some(Origin {
                            start: None,
                            file: file.clone(),
                            line: *line,
                            column: *column,
                            end_line: None,
                            end_column: None,
                        }),
                    )
                } else {
                    error("E_INPUT", format!("{path}: {e}"), None)
                }
            })?;
            let saved = cache.map(|dir| {
                let hash = Sha256::new()
                    .chain_update(parser.grammar_sha256())
                    .chain_update(text.as_bytes())
                    .finalize();
                dir.join(format!("{hash:x}.garns-cst-v3"))
            });
            // Content-addressed, trusted local cache. Authenticate accidental
            // changes to both the source key and the exact serialized payload.
            let checksum = |payload: &[u8]| {
                let mut hash = Sha256::new();
                hash.update(parser.grammar_sha256());
                hash.update((text.len() as u64).to_le_bytes());
                hash.update(text.as_bytes());
                hash.update(payload);
                format!("{:x}", hash.finalize())
            };
            let cached = saved
                .as_ref()
                .and_then(|p| std::fs::read(p).ok())
                .and_then(|bytes| {
                    let (digest, payload) = bytes.split_at_checked(64)?;
                    if checksum(payload).as_bytes() != digest {
                        return None;
                    }
                    let items = serde_json::from_slice(payload).ok()?;
                    parser.snapshot(items).ok()
                });
            let mut batch = if let Some(tree) = cached {
                vec![(path.clone(), tree)]
            } else {
                let batch =
                    parse_sources(parser, &[(path.clone(), text.clone())]).map_err(|mut err| {
                        if let Some(&(ref file, line, column)) = imports.get(&files::key(&path)) {
                            err.diagnostics.push(Diagnostic {
                                code: "E_IMPORT_LOAD",
                                message: "imported here".into(),
                                file: String::clone(file),
                                line,
                                column,
                                related: vec![],
                                source_node: None,
                                cycle_origin: None,
                            });
                        }
                        err
                    })?;
                if let Some(dest) = saved
                    && let Some(dir) = dest.parent()
                {
                    use std::io::Write;
                    if let Ok(bytes) = serde_json::to_vec(&batch[0].1.snapshot_items(parser))
                        && std::fs::create_dir_all(dir).is_ok()
                        && let Ok(mut out) = std::fs::File::create_new(dest)
                    {
                        let _ = out
                            .write_all(checksum(&bytes).as_bytes())
                            .and_then(|_| out.write_all(&bytes));
                    }
                }
                batch
            };
            let mut stack = vec![&batch[0].1];
            while let Some(node) = stack.pop() {
                if g.is(node, "import_decl")
                    && let Some(token) = g.token_named(node, "STRING")
                {
                    let literal: String = serde_json::from_str(&token.text)
                        .map_err(|e| error("E_PARSE", e.to_string(), None))?;
                    if !literal.contains('\\') {
                        let target = files::import_key(&path, &literal);
                        if !std::path::Path::new(&target).is_file() {
                            return Err(error(
                                "E_IMPORT_LOAD",
                                format!("cannot load {target}"),
                                Some(Origin {
                                    start: None,
                                    file: path.clone(),
                                    line: position(node).0,
                                    column: position(node).1,
                                    end_line: None,
                                    end_column: None,
                                }),
                            ));
                        }
                        let (line, column) = position(node);
                        imports
                            .entry(files::key(&target))
                            .or_insert((path.clone(), line, column));
                        pending.push_back(target);
                    }
                } else {
                    stack.extend(nodes(node));
                }
            }
            trees.append(&mut batch);
        }
        Ok(Self { parser, trees })
    }

    pub fn check(&self, strict: bool, limit: usize) -> Result<Json, Error> {
        crate::stack::run(limit.max(MAX_CST_DEPTH).max(self.trees.len()), || {
            self.check_inner(strict, limit)
        })
        .map_err(|m| error("E_INTERNAL", m, None))?
    }

    fn check_inner(&self, strict: bool, limit: usize) -> Result<Json, Error> {
        if self.trees.is_empty() {
            return Err(error("E_INPUT", "empty library", None));
        }
        let mut core =
            Core::new(self.parser, &self.trees).map_err(|m| error("E_INTERNAL", m, None))?;
        core.link_all();
        let session = Session::library(core, limit).map_err(|e| error(e.code, e.message, None))?;
        let mut check = Library::new(session, limit, false);
        for d in check.session.core.diagnostics() {
            check.errors.record(d.clone());
        }
        for d in check.session.validate_headers() {
            check.errors.record(d);
        }
        let empty = check.session.store.empty_environment();
        for (id, s) in check.session.core.symbols() {
            if s.declaration().is_some() {
                check.queue.push_back((id, empty, 0));
            }
        }
        while let Some((id, env, depth)) = check.queue.pop_front() {
            if check.seen.insert((id, env)) {
                check.visit(id, env, depth, false, None);
            }
        }
        check.complete_worlds();
        check.library_cycles();
        check.overrides();
        let mut diagnostics:Vec<_>=check.errors.as_slice().iter().map(|d|{
                let related:Vec<_>=d.related.iter().map(|n|json!({"file":n.file,"line":n.line,"column":n.column,"declaration":n.declaration})).collect();
                json!({"code":d.code,"message":d.message,"file":d.file,"line":d.line,"column":d.column,"related":related})
            }).collect();
        for issue in check.session.core.unsupported() {
            diagnostics
                .push(json!({"code":"E_NATIVE_REPORT_UNSUPPORTED","message":format!("{issue:?}")}));
        }
        diagnostics.sort_by_key(|d| {
            (
                d["file"].as_str().unwrap_or_default().to_owned(),
                d["line"].as_u64(),
                d["column"].as_u64(),
            )
        });
        let passed = diagnostics.is_empty();
        let complete = passed && check.pending.is_empty();
        let mut report = json!({"mode":"library","files":self.trees.len(),"passed":passed,"complete":complete,
                "exit_code":if !passed{1}else if strict&&!complete{3}else{0},
                "coverage":{"mode":"library","declarations":check.facts.len(),"pending":check.pending.len()},
                "dependent_obligations":check.pending,"diagnostics":diagnostics,"declarations":check.facts});
        check.finish_report(&mut report);
        Ok(report)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum KeyRole {
    Identity,
    Unique,
    Collection,
}

enum KeyState {
    Valid,
    MissingField(usize),
    Invalid,
    Pending,
}

struct Library<'a> {
    completion: completion::Completion,
    derived: analysis::runtime::Derived<'a>,
    retained: Retained,
    inline_inputs: Map<(SymbolId, EnvironmentId, &'a str), usize>,
    session: Session<'a>,
    selected: bool,
    publish_records: bool,
    library_views: analysis::calls::Calls,
    references: analysis::references::Sources,
    predicate_reads: Vec<(&'a Value, TermId)>,
    query_calls: Vec<(SymbolId, EnvironmentId, &'a Value, &'a Value)>,
    observations: Vec<(String, TermId, (usize, usize))>,
    bases: Map<SymbolId, Vec<SymbolId>>,
    shared_bases: Map<SymbolId, HashSet<(SymbolId, bool)>>,
    // Named bases participate in override checks without publishing their
    // members a second time in the selected graph.
    override_bases: Map<(SymbolId, EnvironmentId), Vec<(SymbolId, EnvironmentId)>>,
    errors: Diagnostics,
    pending: Vec<Json>,
    results: analysis::report::Results,
    applications: Vec<Json>,
    facts: Vec<Json>,
    queue: VecDeque<(SymbolId, EnvironmentId, usize)>,
    seen: HashSet<(SymbolId, EnvironmentId)>,
    limit: usize,
}

impl<'a> Library<'a> {
    fn new(session: Session<'a>, limit: usize, selected: bool) -> Self {
        Self {
            session,
            selected,
            publish_records: false,
            completion: Default::default(),
            derived: Default::default(),
            retained: Retained::default(),
            inline_inputs: map(),
            library_views: Default::default(),
            references: Default::default(),
            predicate_reads: vec![],
            query_calls: vec![],
            observations: vec![],
            bases: map(),
            shared_bases: map(),
            override_bases: map(),
            errors: Diagnostics::default(),
            pending: vec![],
            results: Default::default(),
            applications: vec![],
            facts: vec![],
            queue: VecDeque::new(),
            seen: HashSet::new(),
            limit,
        }
    }
    fn record(&mut self, id: SymbolId, errors: impl Into<QueryDiagnostics>) {
        for diagnostic in errors.into().diagnostics() {
            self.record_one(id, diagnostic);
        }
    }

    fn record_one(&mut self, id: SymbolId, mut d: Diagnostic) {
        // D-23 diagnostics arrive in presentation order with the owners
        // of the original argument, independent of the requesting alias.
        if matches!(
            d.code,
            "E_ARGUMENT_KIND" | "E_CONSTRAINT" | "E_CONSTANT_OPERAND_TYPE" | "E_ARITY" | "E_PACK_ELEMENT_UNTYPED"
        ) && !d.related.is_empty()
        {
            self.errors.record(d);
            return;
        }
        let mut owner = id;
        loop {
            let n = self.session.core.note(owner);
            if !d.related.contains(&n) {
                d.related.push(n);
            }
            let scope = self.session.core.symbol(owner).scope;
            let ScopeRole::Owned(parent) = self.session.core.scope(scope).role else {
                break;
            };
            owner = parent;
        }
        d.related.reverse();
        self.errors.record(d);
    }

    fn fail(&mut self, id: SymbolId, at: &Value, code: &'static str, message: &str) {
        let (line, column) = position(at);
        self.record(
            id,
            Diagnostic {
                code,
                message: message.into(),
                file: self.session.core.note(id).file,
                line,
                column,
                related: vec![],
                source_node: None,
                cycle_origin: None,
            },
        );
    }

    fn default_constraint(
        &mut self,
        id: SymbolId,
        site: &'a Value,
        env: EnvironmentId,
        ty: TermId,
        fact: &Json,
    ) -> Option<TermId> {
        match self.integer_default_constraint(id, site, env, ty) {
            Ok(Some(base)) => Some(base),
            Ok(None) => Some(self.literal_constraint(id, site, env, ty, fact)),
            Err(()) => {
                self.fail(id, site, "E_CONSTRAINT", "integer default violates intent requirement");
                None
            }
        }
    }

    // Null is syntax for an absent optional value, not a scalar constant.
    // Check present values through the existing typed admission path.
    fn default_value(
        &mut self,
        site: &'a Value,
        scope: crate::declarations::model::ScopeId,
        env: EnvironmentId,
        mut ty: TermId,
    ) -> Option<Result<TermId, QueryDiagnostics>> {
        let store = &self.session.store;
        while let Term::Application {
            family, arguments, ..
        } = *store.term(store.unalias(ty))
        {
            let Term::Family { symbol, .. } = *store.term(family) else {
                break;
            };
            if Some(symbol) != self.session.core.intrinsic("optional") {
                break;
            }
            if descendant_tokens(site)
                .map(|token| token.text.as_str())
                .eq(["null"])
            {
                return None;
            }
            let Some(inner) = store.elements(arguments).next() else {
                break;
            };
            ty = inner;
        }
        Some(self.session.field_default(site, scope, env, ty))
    }

    fn keyless_shape(&mut self, id: SymbolId, at: &'a Value) {
        let g = self.session.core.grammar();
        let body = g
            .first(at, "resource_extent")
            .and_then(|e| g.first(e, "resource_body"));
        if g.first(at, "type_ref").is_none() {
            self.fail(
                id,
                at,
                "E_TYPE",
                "keyless resource requires a declared record row",
            );
        } else if let Some(body) = body {
            for clause in nodes(body) {
                if matches!(g.rule(clause), "identity_clause" | "unique_clause") {
                    self.fail(
                        id,
                        clause,
                        "E_TYPE",
                        "keyless resource cannot declare a key",
                    );
                } else {
                    self.fail(
                        id,
                        clause,
                        "E_NATIVE_REPORT_UNSUPPORTED",
                        "unsupported keyless resource member",
                    );
                }
            }
        } else {
            self.fail(
                id,
                at,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "unsupported keyless resource conformance",
            );
        }
    }

    // Registration checks the specialization target. The ordinary header
    // jobs below check constraints, defaults and guards. Admit only bodies
    // with no remaining work beyond independently collected fields.
    fn simple_template_body(&self, id: SymbolId, at: &Value) -> bool {
        use crate::declarations::references::{Step, spine};
        let core = &self.session.core;
        let symbol = core.symbol(id);
        let kind = symbol.kind();
        let g = self.session.core.grammar();
        let specialized = g.is(at, "specialization_decl");
        let body = match kind {
            Kind::Recipe => {
                // Registration groups read and mutate under one kind. Only
                // admit a direct specialization of the same operation mode.
                if specialized {
                    let Some(path) = g.first(at, "type_ref").and_then(|n| spine(g, n).ok().flatten()) else {
                        return false;
                    };
                    let primary = path.name.and_then(|name| core.lookup(name, symbol.scope))
                        .and_then(|id| core.symbol(id).origin.node());
                    if !matches!(path.steps.as_slice(), [Step::Bracket { .. }])
                        || !primary.is_some_and(|node| g.is(node, "recipe_decl")
                            && crate::cst::has_token(node, "read") == crate::cst::has_token(at, "read"))
                    {
                        return false;
                    }
                }
                Some("operation_body")
            }
            Kind::Profile => None, // Profile members are direct children.
            Kind::Trait if specialized => Some("record_body"),
            _ => return false,
        };
        let head = if specialized { "type_ref" } else { "name" };
        nodes(at).all(|node| {
            let rule = g.rule(node);
            rule == head || Some(rule) == body || matches!(
                rule, "template_parameters" | "template_requires_clause" | "template_requires_all_clause"
            )
        }) && body.is_none_or(|rule| g.first(at, rule).is_some_and(|block| {
            nodes(block).all(|part| {
                // Bare keyword modifiers are direct tokens, while modifiers
                // with operands add nodes after the name and type expression.
                kind == Kind::Trait && g.is(part, "field_decl")
                    && nodes(part).count() == 2
                    && crate::cst::child_tokens(part).all(|token| token.text == ":")
            })
        }))
    }

    fn visit(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        depth: usize,
        handled: bool,
        mut walk: Option<&mut analysis::Walk>,
    ) {
        if matches!(self.session.core.symbol(id).kind(), Kind::World | Kind::Module) {
            // Selected walks have independent visit sets. Keep the union of
            // their actual owner frames for the final override checks.
            if self.selected {
                self.seen.insert((id, env));
            }
            self.observe_component(id, env);
        }
        let s = self.session.core.symbol(id);
        let Some(at) = s.origin.node() else { return };
        let Some(decl) = s.declaration() else { return };
        let g = self.session.core.grammar();
        let kind = s.kind();
        let scope = s.members().unwrap_or(s.scope);
        let note = self.session.core.note(id);
        let mut fact = json!({"id":id.index(),"name":s.name,"kind":kind.as_str(),"file":note.file,"line":note.line,"column":note.column,"applied":depth>0});
        if kind == Kind::Value && g.is(at, "constant_decl") {
            self.typed_constant(id, env, at);
            self.facts.push(fact);
            return;
        }
        if kind == Kind::Renamer
            && !matches!(self.session.core.scope(s.scope).role, ScopeRole::Owned(_))
        {
            self.fail(
                id,
                at,
                "E_RENAMER_CONTEXT",
                "renamer requires a concrete deployment",
            );
            self.facts.push(fact);
            return;
        }
        let mut jobs = vec![];
        let mut outer = s.scope;
        let mut open = false;
        while let ScopeRole::Owned(parent) = self.session.core.scope(outer).role {
            let view = self.session.core.symbol(parent);
            if view
                .formals
                .iter()
                .any(|&f| self.session.store.binding(env, f).is_none())
            {
                open = true;
                break;
            }
            outer = view.scope;
        }
        let mut defaults = vec![];
        for &formal in &s.formals {
            if let Entity::Formal(f) = &self.session.core.symbol(formal).entity {
                if let Some(value) = f.default {
                    defaults.push((value, f.constraint_scope, formal));
                }
                if let Some(node) = f.constraint {
                    let target = if matches!(
                        f.role,
                        crate::declarations::model::FormalRole::Tagged(
                            crate::declarations::kinds::ParameterKind::Policy
                        )
                    ) {
                        self.header_target(node, f.constraint_scope)
                    } else {
                        None
                    };
                    if let Some(site) = target {
                        jobs.push((site, f.constraint_scope, "policy target"));
                    } else {
                        jobs.push((node, f.constraint_scope, "header"));
                    }
                }
            }
        }
        for node in nodes(at) {
            match g.rule(node) {
                "primitive_property" | "format_property"
                    if matches!(crate::cst::first_text(node), Some("base" | "canonical")) =>
                {
                    if let Some(path) = g.first(node, "path") {
                        jobs.push((path, scope, "property"));
                    }
                }
                "build_property" | "deployment_property"
                    if crate::cst::first_text(node) == Some("world") =>
                {
                    if let Some(world) = g.first(node, "path")
                        && plain_path(g, world)
                    {
                        jobs.push((world, scope, "world"));
                    }
                }
                "base_spec" => {
                    if let Some(base) = g.first(node, "type_ref") {
                        let named = g.first(node, "name").is_some();
                        jobs.push((base, scope, if named { "named base" } else { "base" }));
                    }
                }
                "template_requires_clause" | "template_requires_all_clause" => {
                    // An unapplied type carries its guard for the future
                    // application. Dependent member references in its base
                    // still have to report pending obligations.
                    if !self.selected
                        || matches!(kind, Kind::Trait | Kind::Recipe | Kind::Profile)
                        || !s
                            .formals
                            .iter()
                            .any(|&f| self.session.store.binding(env, f).is_none())
                    {
                        jobs.push((node, scope, "guard"));
                    }
                }
                _ => {}
            }
        }
        if kind == Kind::Instance {
            if open && let Some(target) = g.first(at, "type_ref") {
                jobs.push((target, s.scope, "open creation"));
            } else if let Some(name) = g.first(at, "name") {
                jobs.push((name, s.scope, "create"));
            }
        } else if kind == Kind::Concept {
            if let Some(expr) = after_token(at, "=") {
                jobs.push((expr, scope, "guard"));
            }
        } else if kind == Kind::NameAlias {
            if let Some(expr) = after_token(at, "=")
                .or_else(|| g.first(at, "path").filter(|path| plain_path(g, path)))
            {
                jobs.push((expr, scope, "alias"));
            }
        } else if let Some(ty) = decl.declared_type {
            jobs.push((ty, scope, "type"));
        }
        if kind == Kind::Deployment {
            // Two local names may select the same exported symbol.
            let ambiguous = {
                let mut selected = self.session.core.names(scope).iter()
                    .map(|(_, child)| child)
                    .filter(|&child| self.session.core.symbol(child).kind() == Kind::Renamer);
                selected.next().is_some_and(|first| selected.any(|other| other != first))
            };
            if ambiguous {
                self.fail(
                    id,
                    at,
                    "E_RENAMER_AMBIGUOUS",
                    "deployment contains multiple distinct renamers",
                );
            }
        }
        if matches!(
            kind,
            Kind::Module | Kind::World | Kind::Build | Kind::Deployment
        ) {
            let body = g.first(at, "module_body").unwrap_or(at);
            // Neither an unaliased shared base nor an adoption creates a
            // declaration. Check these clauses at their owning environment.
            for shared in g.named(body, "shared_inherit") {
                if let Some(path) = g.first(shared, "path")
                    && plain_path(g, path)
                {
                    jobs.push((path, scope, "shared"));
                }
            }
            for adoption in g.named(body, "adopt_decl") {
                if let Err(code) = self.adoption(id, env, adoption) {
                    self.fail(id, adoption, code, "invalid profile adoption");
                }
            }
            for requirement in g.named(body, "module_requirement") {
                let mut operands = Vec::new();
                for path in g.named(requirement, "path") {
                    match self.session.resolve_checked(path, scope, env) {
                        Ok(t) => operands.push(self.session.store.unalias(t)),
                        Err(d) => self.record(id, d),
                    }
                }
                if let [left, right] = operands.as_slice() {
                    if operands
                        .iter()
                        .any(|&v| self.session.store.contains_dependent(v))
                    {
                        self.obligation(id, requirement, "module equality", None, &fact);
                    } else if left != right {
                        self.fail(
                            id,
                            requirement,
                            "E_INSTANCE_IDENTITY",
                            "require module equality is not satisfied",
                        );
                    }
                }
            }
        }
        if !self.selected
            && depth > 0
            && let Some(members) = self.session.core.symbol(id).members()
        {
            for (_, child) in self.session.core.names(members).iter() {
                let declaration = self.session.core.symbol(child);
                // The initial library pass already visits every open creation.
                // Visiting a nested definition under its outer owner's bindings
                // does not select that definition. Enqueue its creation sites
                // again only with their own applied owner.
                if declaration.kind() == Kind::Instance
                    && self.session.store.environment_owner(env) != Some(id)
                {
                    continue;
                }
                if declaration.scope == members {
                    self.queue.push_back((child, env, depth));
                }
            }
        }
        // Validation input and predicate parameters are runtime values. A
        // handled body (including a diagnosed failure) must not be scheduled
        // again as a constant. Other clauses still have their own jobs.
        let runtime = !self.selected && self.check_runtime(id, env, Some((&fact, depth)));
        if kind == Kind::Predicate {
            for (site, term) in std::mem::take(&mut self.predicate_reads) {
                self.observe(id, site, "selection", term, env, depth, &mut fact);
            }
        }
        if matches!(kind, Kind::Type | Kind::Intent | Kind::Field) {
            for token in ["requires", "default"] {
                if token == "requires" && (runtime || handled) {
                    continue;
                }
                if let Some(expr) = after_token(at, token) {
                    jobs.push((expr, scope, "expression"));
                }
            }
        }
        if kind == Kind::Field {
            // Ordinary fields own their modifiers directly. A use or
            // relationship declaration has the same modifiers in a block.
            let modifiers = g.first(at, "field_block").unwrap_or(at);
            for policy in g.named(modifiers, "assignment_policy") {
                if let Some(expr) = after_token(policy, "assigned") {
                    jobs.push((expr, scope, "field assignment"));
                }
            }
            for modifier in g.named(modifiers, "field_modifier") {
                if let Some(expr) = after_token(modifier, "default") {
                    jobs.push((expr, scope, "field default"));
                }
            }
        }
        if kind == Kind::Target
            && self.session.core.symbol(id).declaration().is_some_and(|d| d.modifiers.contains(crate::declarations::kinds::Modifier::Extern))
            && let Some(extent) = g.first(at, "resource_extent")
            && let Some(body) = g.first(g.first(extent, "conformed_resource_extent").unwrap_or(extent), "resource_body")
        {
            for key in g.named(body, "identity_clause").filter_map(|n| g.first(n, "type_ref")) {
                self.check_external_key(id, env, g.first(extent, "type_ref"), key);
            }
        }
        if kind == Kind::Record
            && let Some(extent) = g.first(at, "record_extent")
        {
            if let Some(signature) = g.first(extent, "type_ref") {
                self.check_signature_fields(id, env, signature);
            }
            let extent = g.first(extent, "conformed_record_extent").unwrap_or(extent);
            if let Some(body) = g.first(extent, "record_body") {
                for item in nodes(body) {
                    let item = g.first(item, "conformance").unwrap_or(item);
                    if g.is(item, "conformance")
                        && let Some(site) = g.first(item, "type_ref")
                        && !self.check_signature_fields(id, env, site)
                        && self.selected
                    {
                        self.fail(id, site, "E_NATIVE_REPORT_UNSUPPORTED", "unchecked record rule");
                    }
                }
            }
        }
        if kind == Kind::Query || kind == Kind::Question {
            self.start_read(id, env);
            let params = self.parameters(id, env);
            if kind == Kind::Question
                && let Some(body) = g.first(at, "read_body")
                && let Some(block) = g.first(body, "query_block")
                && self.live_composite(id, env, block, &params)
            {
                // Already diagnosed at the read body.
            } else if let Some(body) = g.first(at, "read_body")
                && let Some(block) = g.first(body, "query_block")
                && let Some(selection) = g.first(block, "query_selection")
                && nodes(body).all(|n| {
                    g.is(n, "query_block")
                        || (self.selected || kind == Kind::Query) && g.is(n, "depends_clause")
                })
                && !crate::cst::has_token(block, "first_of")
                && nodes(block).count() == 1
                && nodes(selection).count() == 1
                && let Some(expr) = nodes(selection).next()
            {
                if !self.selected
                    && g.first(body, "depends_clause").is_some()
                    && let Err(code) = self.dependencies(id, env, body, expr)
                {
                    self.fail(id, body, code, "invalid dependency list");
                }
                // A scalar parameter shadows a same-named source or view.
                // Do not record a live dependency on that outer declaration.
                let atom = self.default_atom(expr);
                let shadowed = kind == Kind::Question
                    && g.is(atom, "path")
                    && nodes(atom).count() == 1
                    && crate::cst::first_text(atom).is_some_and(|name| {
                        params.iter().any(|(param, _)| param == name)
                            && self.session.core.lookup(name, scope).is_some_and(|owner| {
                                matches!(self.session.core.symbol(owner).kind(), Kind::Source | Kind::View)
                            })
                    });
                if !shadowed {
                    jobs.push((expr, scope, "selection"));
                }
                for clause in g.named(body, "depends_clause") {
                    for path in g.named(clause, "path").filter(|path| plain_path(g, path)) {
                        jobs.push((path, scope, "depends"));
                    }
                }
            } else if let Some(body) = g.first(at, "read_body")
                && nodes(body).all(|n| {
                    matches!(g.rule(n), "authority_section" | "query_clauses" | "query_block")
                })
                && let Some(clause) = g.first(
                    g.first(body, "query_block").unwrap_or(body),
                    "query_clauses",
                )
            {
                self.clauses(id, env, depth, &mut fact, clause, &params);
            } else if kind == Kind::Query
                && let Some(body) = g.first(at, "read_body")
                && let Some(result) =
                    self.extended_selection(id, env, body, &params, depth, &mut fact)
            {
                if let Err(code) = result {
                    self.fail(id, body, code, "invalid query selection");
                }
            } else if let Some(body) = g.first(at, "read_body")
                && nodes(body).count() == 1
                && let Some(block) = g.first(body, "query_block")
                && nodes(block).all(|n| g.is(n, "query_selection"))
            {
                for part in nodes(block) {
                    self.clauses(id, env, depth, &mut fact, part, &params);
                }
            } else if analysis::calls::host_body(&self.session, id).is_some() {
                // The executable usage walk checks direct host result calls.
            } else {
                self.fail(
                    id,
                    at,
                    "E_NATIVE_REPORT_UNSUPPORTED",
                    "unsupported query body",
                );
            }
        }
        if self.session.core.symbol(id).is_keyless_resource() {
            self.keyless_shape(id, at);
        }
        if matches!(kind, Kind::Source | Kind::View) {
            self.check_collection_data(id, env, at);
        }
        if !self.selected {
            self.validate_library_body(id, env, depth);
        }
        if matches!(kind, Kind::Host | Kind::Method | Kind::Task | Kind::Value)
            && (g.is(at, "host_requirement") || g.is(at, "signature_member"))
        {
            if matches!(kind, Kind::Method | Kind::Host | Kind::Task) {
                let params = if self.structural_input(id, env).is_some() {
                    vec![]
                } else {
                    self.parameters(id, env)
                };
                if self.publish_records && kind == Kind::Method {
                    self.queue_method_records(&params, depth);
                }
                if let Some(list) = g.first(at, "path_list") {
                    for path in g.named(list, "path") {
                        if let Some((_, ty)) = params
                            .iter()
                            .find(|(name, _)| crate::cst::first_text(path) == Some(name.as_str()))
                        {
                            self.task_key(id, path, *ty, env, &mut fact);
                            continue;
                        }
                        self.fail(id, path, "E_NAME", "task key must name a task parameter");
                    }
                }
            }
            if let Some(throws) = after_token(at, "throws") {
                jobs.push((throws, scope, "throws"));
            }
            if g.is(at, "host_requirement") {
                if crate::cst::has_token(at, "grammar") {
                    self.fail(
                        id,
                        at,
                        "E_NATIVE_REPORT_UNSUPPORTED",
                        "unchecked host grammar",
                    );
                } else {
                    let binding = json!({"kind":"typed host requirement","contract_kind":kind.as_str(),"name":note.declaration,"file":note.file,"line":note.line,"column":note.column});
                    if !self.results.external.contains(&binding) {
                        self.results.external.push(binding);
                    }
                }
            }
        } else if kind == Kind::Derived {
            if analysis::calls::host_body(&self.session, id).is_none() {
                self.check_derived(id, env);
            }
        } else if kind == Kind::RepresentationCatalogue {
            self.catalogue(id, env, at);
        } else if !self.selected && matches!(kind, Kind::Replica | Kind::Projection) {
            self.check_copy(id, env, at);
        } else if (!self.selected
            || matches!(kind, Kind::Policy | Kind::Context | Kind::Member | Kind::Workflow | Kind::Coordination | Kind::Catalogue)
            || kind == Kind::Function && g.first(at, "parameters").is_some_and(|params| {
                g.named(params, "parameter").any(|p| after_token(p, ":")
                    .is_some_and(|ty| g.is(self.default_atom(ty), "structural_type")))
            }))
            && self.contract_body(id, env, at)
        {
            // Checked in the authoring environment.
        } else if self.simple_template_body(id, at) {
            // No executable recipe sections, profile members or field modifiers.
        } else if kind == Kind::Trait
            && g.first(at, "record_body").is_some_and(|body| nodes(body).all(|part| {
                // Documentation wraps one declaration. Non-declaration
                // clauses still need their own checker before admission.
                let member = if g.is(part, "record_member") {
                    let mut children = nodes(part);
                    let Some(child) = children.next() else { return false };
                    if children.next().is_some() {
                        return false;
                    }
                    child
                } else {
                    part
                };
                matches!(g.rule(member), "field_decl" | "use_field" | "relationship_decl" | "derived_decl" | "rule_decl")
            }))
            && nodes(at).all(|n| matches!(g.rule(n), "name" | "template_parameters" | "record_body"
                | "template_requires_clause" | "template_requires_all_clause"))
        {
            // Member declarations and template guards have independent jobs.
        } else if runtime && kind == Kind::Predicate {
            // Checked above, including unused predicates.
        } else if !self.selected && matches!(kind, Kind::View | Kind::Store) {
            // Checked with the same relation and deployment rules above.
        } else if !self.selected
            && kind == Kind::Operation
            && g.first(at, "operation_body").is_some()
            && g.first(at, "parameters").is_some()
            && nodes(at).all(|n| matches!(g.rule(n), "operation_body" | "name" | "parameters"))
        {
            self.library_operation(id, env, depth);
        } else if !(self.selected
            && matches!(
                kind,
                Kind::View | Kind::Operation | Kind::Predicate | Kind::Function
            ))
            && !matches!(
                kind,
                Kind::Module
                    | Kind::World
                    | Kind::Build
                    | Kind::Deployment
                    | Kind::Record
                    | Kind::Field
                    | Kind::Type
                    | Kind::ValueType
                    | Kind::Intent
                    | Kind::NameAlias
                    | Kind::Instance
                    | Kind::Concept
                    | Kind::Target
                    | Kind::Source
                    | Kind::Query
                    | Kind::Question
                    | Kind::Shared
                    | Kind::Enum
                    | Kind::Primitive
                    | Kind::Format
                    | Kind::Signature
            )
        {
            self.fail(
                id,
                at,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "unchecked declaration body",
            );
        }
        for (site, scope, formal) in defaults {
            match self.session.default_argument(site, scope, env, formal) {
                Ok(t) => self.observe(id, site, "default", t, env, depth, &mut fact),
                Err(d) if matches!(d.code, "E_CONSTANT_OPERAND_TYPE" | "E_CONSTANT_INVALID_VALUE") => {
                    self.record(formal, d);
                }
                Err(d) => self.record(id, d),
            }
        }
        let mut field_type = None;
        for (site, scope, role) in jobs {
            if role == "selection" && self.navigation(id, env, scope, site) {
                continue;
            }
            if self.selected
                && role == "expression"
                && self.retained.runtime.contains_key(&(id, env))
            {
                continue;
            }
            if matches!(role, "field default" | "field assignment") {
                for (call, required) in self.field_policy(id, env, depth, site, role, field_type, &mut fact) {
                    self.policy_call(id, env, depth, call, required, walk.as_deref_mut());
                }
                continue;
            }
            if self.selected && role == "expression" && !g.is(at, "use_field")
                && analysis::is_call(&self.session, site)
            {
                continue;
            }
            let result = if role == "guard" {
                self.session.condition(site, scope, env)
            } else {
                self.session.resolve_checked(site, scope, env)
            };
            match result {
                Err(errors) => {
                    for d in errors.diagnostics() {
                        self.record_expression(id, site, scope, role, d);
                    }
                }
                Ok(t) => {
                    if role == "type" && kind == Kind::Type && self.unchanged_self_application(id, t, site, scope) {
                        self.fail(id, site, "E_ALIAS_CYCLE", "recursive type repeats its own arguments");
                        continue;
                    }
                    if role == "expression"
                        && ((!self.selected && matches!(kind, Kind::Type | Kind::Intent))
                            || (kind == Kind::Field && g.is(at, "use_field")))
                    {
                        let value = self.session.store.unalias(t);
                        let valid = match *self.session.store.term(value) {
                            Term::Constant { ty, .. } => {
                                self.row(ty, env).map(|(s, _)| s)
                                    == self.session.core.intrinsic("Boolean")
                            }
                            Term::Variable { domain, .. } => domain.accepts(Category::Policy),
                            _ => {
                                self.session.store.category(value) == Some(Category::Policy)
                                    || self.session.store.contains_dependent(value)
                            }
                        };
                        if !valid {
                            self.fail(id, site, "E_TYPE", "expected Boolean predicate");
                        }
                    }
                    let t = if (role == "type" && kind == Kind::Field) || role == "alias" {
                        field_aliases(&mut self.session, t)
                    } else {
                        t
                    };
                    if role == "type" && kind == Kind::Field {
                        let target = self.session.store.unalias(t);
                        field_type = Some(target);
                        // Concrete union formation can discard alias references.
                        // Retain records reachable only through their actuals.
                        if self.publish_records && crate::cst::has_token(site, "|")
                            && let Term::Application { family, .. } = *self.session.store.term(t)
                            && matches!(self.session.store.term(family), Term::Family { symbol, .. }
                                if *symbol == self.session.core.type_union())
                        {
                            for arm in nodes(site) {
                                match self.session.resolve_checked(arm, scope, env) {
                                    Ok(term) => {
                                        let arm_type = field_aliases(&mut self.session, term);
                                        if matches!(self.session.store.term(arm_type), Term::Alias { .. }) {
                                            self.observe_applications(id, arm, role, arm_type, depth, &fact);
                                        }
                                    }
                                    Err(d) => self.record(id, d),
                                }
                            }
                        }
                        if !self.selected {
                            self.check_inverse(id, env, target, site, &fact);
                        }
                    }
                    self.observe(id, site, role, t, env, depth, &mut fact);
                }
            }
        }
        if !self.selected && matches!(kind, Kind::Target | Kind::Instance) {
            self.check_attachment(id, env, None);
        }
        self.facts.push(fact);
    }

    fn describe(&self, t: TermId, depth: usize, seen: &mut HashSet<TermId>) -> Json {
        let store = &self.session.store;
        let t = store.unalias(t);
        let mut data = json!({"identity":format!("{t:?}")});
        if !seen.insert(t) || depth >= self.limit.min(32) {
            return data;
        }
        match *store.term(t) {
            Term::Nominal { symbol, .. }
            | Term::Bound { symbol, .. }
            | Term::Family { symbol, .. }
            | Term::Variable { symbol, .. } => {
                data["name"] = json!(self.session.core.symbol(symbol).name);
                data["symbol"] = json!(symbol.index());
            }
            Term::Declared { target, .. } => {
                data["target"] = self.describe(target, depth + 1, seen)
            }
            Term::Application {
                family, arguments, ..
            } => {
                data["family"] = self.describe(family, depth + 1, seen);
                data["arguments"] = Json::Array(
                    store
                        .elements(arguments)
                        .map(|item| self.describe(item, depth + 1, seen))
                        .collect(),
                );
            }
            _ => {}
        }
        data
    }

    fn identity_type(&mut self, id: SymbolId, ty: &'a Value, scope: ScopeId, env: EnvironmentId) {
        match self.session.resolve_checked(ty, scope, env) {
            Err(d) => self.record(id, d),
            Ok(t)
                if !matches!(
                    self.session
                        .store
                        .category(self.session.store.unalias(t)),
                    Some(Category::Type | Category::Intent)
                ) =>
            {
                self.fail(
                    id,
                    ty,
                    "E_TYPE",
                    "expected identity type",
                )
            }
            _ => {}
        }
    }

    fn keys(&mut self, id: SymbolId, site: &Value, t: TermId, env: EnvironmentId, fact: &Json) {
        let core = &self.session.core;
        let Some(node) = core.symbol(id).origin.node() else {
            return;
        };
        let g = core.grammar();
        if core.symbol(id).is_keyless_resource() {
            if self.session.store.contains_dependent(t) && !self.selected {
                self.obligation(id, site, "keyless row", None, fact);
            } else if let Some((row, _)) = self.row(t, env)
                && core.symbol(row).kind() == Kind::Record
                && let Some(fields) = core.symbol(row).members()
            {
                let inverse = core.names(fields).iter().find_map(|(_, field)| {
                    let field = core.symbol(field).origin.node()?;
                    let modifiers = g.first(field, "field_block").unwrap_or(field);
                    g.named(modifiers, "field_modifier")
                        .find(|m| crate::cst::has_token(m, "inverse"))
                });
                if let Some(modifier) = inverse {
                    self.fail(
                        id,
                        modifier,
                        "E_INVERSE_ROLE",
                        "keyless occurrences have no inverse identity",
                    );
                }
            } else {
                self.fail(id, site, "E_TYPE", "keyless resource requires a record row");
            }
            return;
        }
        // An associated target constrains a provider. Its external resource
        // type is not a declaration of a backing row or its keys.
        if core.symbol(id).declaration().is_some_and(|d| {
            d.modifiers.contains(crate::declarations::kinds::Modifier::Associated)
        }) && matches!(self.session.store.term(self.session.store.unalias(t)),
            Term::Nominal { symbol, .. } if Some(*symbol) == core.intrinsic("external resource"))
        {
            return;
        }
        let source = core.symbol(id).kind() == Kind::Source;
        let mut stack = vec![node];
        let mut clauses = vec![];
        let mut typed = vec![];
        while let Some(at) = stack.pop() {
            match g.rule(at) {
                "identity_clause" | "unique_clause" | "collection_key" => {
                    if !self.selected && g.is(at, "identity_clause")
                        && g.first(node, "type_ref").is_some()
                        && let Some(ty) = g.first(at, "type_ref")
                    {
                        typed.push(ty);
                    }
                    if let Some(paths) = g.first(at, "path_list") {
                        let role = if source {
                            KeyRole::Collection
                        } else if g.is(at, "unique_clause") {
                            KeyRole::Unique
                        } else {
                            KeyRole::Identity
                        };
                        clauses.push((paths, role));
                    }
                }
                "resource_decl" | "source_decl" | "resource_extent" | "resource_body"
                | "resource_member" => stack.extend(nodes(at)),
                _ => {}
            }
        }
        if let Some((row, _)) = self.row(t, env)
            && !matches!(
                self.session.core.symbol(row).kind(),
                Kind::Record | Kind::ValueType | Kind::Trait
            )
        {
            self.fail(id, site, "E_TYPE", "expected a row type");
            return;
        }
        let scope = core.symbol(id).members().unwrap_or(core.symbol(id).scope);
        for ty in typed.into_iter().rev() {
            self.identity_type(id, ty, scope, env);
        }
        for (paths, role) in clauses {
            let mut unique = HashSet::new();
            for path in nodes(paths) {
                // A malformed collection key still violates its separate
                // key contract. A resource path cannot reach member lookup.
                if !source && !plain_path(g, path) {
                    continue;
                }
                let parts: Vec<_> = descendant_tokens(path)
                    .filter(|v| v.text != ".")
                    .map(|v| v.text.as_str())
                    .collect();
                let state = if unique.insert(parts.clone()) {
                    self.key_path(t, env, &parts, role)
                } else {
                    KeyState::Invalid
                };
                if matches!(state, KeyState::Pending) {
                    self.obligation(id, path, "key", None, fact);
                } else if let KeyState::MissingField(index) = state {
                    self.fail(
                        id,
                        nodes(path).nth(index).unwrap_or(path),
                        "E_COLLECTION_KEY",
                        &format!("unknown stored field '{}' in collection key", parts[index]),
                    );
                } else if matches!(state, KeyState::Invalid) {
                    self.fail(
                        id,
                        path,
                        if source {
                            "E_COLLECTION_KEY"
                        } else {
                            "E_MEMBER"
                        },
                        if role == KeyRole::Unique {
                            "expected distinct stored paths or named pure same-row calculations with valid key types"
                        } else {
                            "expected distinct stored field paths with valid key types"
                        },
                    );
                }
            }
        }
    }

    fn row(&self, mut term: TermId, mut env: EnvironmentId) -> Option<(SymbolId, EnvironmentId)> {
        loop {
            term = self.session.store.unalias(term);
            match *self.session.store.term(term) {
                Term::Declared { target, .. } => term = target,
                Term::Nominal { symbol, .. } => return Some((symbol, env)),
                Term::Bound {
                    symbol,
                    environment,
                    ..
                } => return Some((symbol, environment)),
                Term::Application { family, .. } => {
                    if let Some(bound) = self.session.published_application(term) {
                        return Some(bound);
                    }
                    if let Some(context) = self.session.published_application_environment(term) {
                        env = context;
                    }
                    term = family;
                }
                Term::Family { symbol, .. } => return Some((symbol, env)),
                _ => return None,
            }
        }
    }

    // Host call checking owns argument and result compatibility. Here require
    // a direct pure slot and at least one stored input from this exact record.
    // No nested calls, projections, context reads or derived dependency chains.
    fn unique_calculation(&self, id: SymbolId) -> Option<&'a Value> {
        use crate::declarations::references::{Step, spine};

        let core = &self.session.core;
        let derived = core.symbol(id);
        let body = analysis::calls::host_body(&self.session, id)?;
        let g = core.grammar();
        let path = spine(g, body).ok()??;
        let [Step::Runtime { at }] = path.steps.as_slice() else {
            return None;
        };
        let slot = core.symbol(core.lookup(path.name?, derived.scope)?);
        let site = slot.origin.node()?;
        if !g.is(site, "host_requirement")
            || !crate::cst::has_token(site, "pure")
            || !crate::cst::has_token(site, "function")
            || g.first(at, "argument").is_none()
        {
            return None;
        }
        for arg in g.named(at, "argument") {
            let mut words = descendant_tokens(arg);
            let input = core.names(derived.scope).get(&words.next()?.text)?;
            if words.next().is_some() || core.symbol(input).kind() != Kind::Field {
                return None;
            }
        }
        after_token(derived.origin.node()?, ":")
    }

    fn key_path(
        &mut self,
        mut ty: TermId,
        mut env: EnvironmentId,
        parts: &[&str],
        role: KeyRole,
    ) -> KeyState {
        let source = role == KeyRole::Collection;
        for (index, &part) in parts.iter().enumerate() {
            let Some((row, bound)) = self.row(ty, env) else {
                return if self.session.store.contains_dependent(ty) {
                    KeyState::Pending
                } else {
                    KeyState::Invalid
                };
            };
            let core = &self.session.core;
            let Some(scope) = core.symbol(row).members() else {
                return KeyState::Invalid;
            };
            let Some(field) = core.names(scope).get(part) else {
                return if source {
                    KeyState::MissingField(index)
                } else {
                    KeyState::Invalid
                };
            };
            let view = core.symbol(field);
            if role == KeyRole::Unique && parts.len() == 1 && view.kind() == Kind::Derived {
                let Some(node) = self.unique_calculation(field) else {
                    return KeyState::Invalid;
                };
                let Ok(result) = self.session.resolve_scheduled(node, scope, bound) else {
                    return KeyState::Invalid;
                };
                return self.scalar_key(result, bound);
            }
            if view.kind() != Kind::Field
                || (source
                    && view
                        .origin
                        .node()
                        .is_some_and(|n| descendant_tokens(n).any(|x| x.text == "optional")))
            {
                return KeyState::Invalid;
            }
            let Some(node) = view.declaration().and_then(|d| d.declared_type) else {
                return KeyState::Invalid;
            };
            let Ok(next) = self.session.resolve_scheduled(node, scope, bound) else {
                return KeyState::Invalid;
            };
            ty = self.session.store.unalias(next);
            env = bound;
        }
        if !source {
            return KeyState::Valid;
        }
        self.scalar_key(ty, env)
    }

    fn scalar_key(&mut self, mut ty: TermId, mut env: EnvironmentId) -> KeyState {
        let mut seen = HashSet::new();
        while seen.insert(ty) {
            let Some((symbol, bound)) = self.row(ty, env) else {
                return if self.session.store.contains_dependent(ty) {
                    KeyState::Pending
                } else {
                    KeyState::Invalid
                };
            };
            let s = self.session.core.symbol(symbol);
            match s.kind() {
                Kind::Enum => return KeyState::Valid,
                Kind::BuiltinType => {
                    return if matches!(
                        s.name.as_str(),
                        "Text" | "Integer" | "Boolean" | "Bytes" | "ExactNumber" | "identity"
                    ) {
                        KeyState::Valid
                    } else {
                        KeyState::Invalid
                    };
                }
                Kind::Intent | Kind::ValueType | Kind::Format => {
                    let Some(node) = s.declaration().and_then(|d| d.declared_type) else {
                        return KeyState::Invalid;
                    };
                    let Ok(next) = self.session.resolve_scheduled(
                        node, s.members().unwrap_or(s.scope), bound,
                    ) else {
                        return KeyState::Invalid;
                    };
                    ty = self.session.store.unalias(next);
                    env = bound;
                }
                _ => return KeyState::Invalid,
            }
        }
        KeyState::Invalid
    }

    // This only refines an already rejected override. Sharing a provider
    // makes its visible members readable without making them replaceable.
    fn shared_provider(&self, owner: SymbolId, name: &str) -> bool {
        use crate::declarations::kinds::Visibility;
        let core = &self.session.core;
        let mut work = vec![(owner, false)];
        let mut seen = HashSet::new();
        while let Some((base, shared)) = work.pop() {
            if !seen.insert((base, shared)) {
                continue;
            }
            if shared && let Some(child) = core.symbol(base).members()
                .and_then(|scope| core.names(scope).get(name))
            {
                if core.symbol(child).visibility == Visibility::Public {
                    return true;
                }
                continue;
            }
            if let Some(parents) = self.bases.get(&base) {
                work.extend(parents.iter().map(|&parent| (parent, shared)));
            }
            if let Some(edges) = self.shared_bases.get(&base) {
                for &(parent, public) in edges {
                    if base == owner || public {
                        work.push((parent, true));
                    }
                }
            }
        }
        false
    }

    fn overrides(&mut self) {
        use crate::declarations::kinds::{Modifier, Visibility};
        let mut errors = vec![];
        let mut contracts = vec![];
        let core = &self.session.core;
        for (id, s) in core.symbols() {
            let ScopeRole::Owned(owner) = core.scope(s.scope).role else {
                continue;
            };
            let Some(decl) = s.declaration() else {
                continue;
            };
            if s.kind() == Kind::NameAlias {
                continue;
            }
            let written = decl.modifiers.contains(Modifier::Override);
            if written && matches!(decl.kind, Kind::Source | Kind::View) {
                // The same declaration can be reached through two different
                // bindings. Choose the inherited member in each actual frame.
                if let Some(at) = s.origin.node() {
                    contracts.push((owner, id, at));
                }
                continue;
            }
            let mut todo = self.bases.get(&owner).cloned().unwrap_or_default();
            let mut seen = HashSet::new();
            let mut target = None;
            let mut inherited = None;
            while let Some(base) = todo.pop() {
                if !seen.insert(base) {
                    continue;
                }
                if let Some(scope) = core.symbol(base).members()
                    && let Some(child) = core.names(scope).get(&s.name)
                    && core.symbol(child).visibility != Visibility::Private
                {
                    target = core.symbol(child).declaration();
                    inherited = Some(child);
                    break;
                }
                if let Some(more) = self.bases.get(&base) {
                    todo.extend(more);
                }
            }
            let code = match target {
                None if written && self.shared_provider(owner, &s.name) => "E_SHARED_OVERRIDE",
                None if written => "E_OVERRIDE_MISSING",
                Some(_) if s.origin.node().is_some_and(|n| core.grammar().is(n, "base_spec")) => "E_INHERITANCE_ALIAS",
                Some(_) if !written => "E_OVERRIDE_REQUIRED",
                Some(t)
                    if !t.modifiers.contains(Modifier::Replaceable)
                        || t.modifiers.contains(Modifier::Final) =>
                {
                    "E_OVERRIDE_FORBIDDEN"
                }
                Some(t) if t.kind != decl.kind => "E_OVERRIDE_KIND",
                Some(_)
                    if decl.kind == Kind::Policy || (!self.selected && decl.kind == Kind::Operation) =>
                {
                    let g = core.grammar();
                    let Some(at) = s.origin.node() else { continue };
                    let tokens = |n: &Value| {
                        descendant_tokens(n)
                            .map(|t| t.text.clone())
                            .collect::<Vec<_>>()
                    };
                    let finals = |site| {
                        g.first(site, "operation_body")
                            .into_iter()
                            .flat_map(nodes)
                            .filter(|n| crate::cst::has_token(n, "final"))
                            .map(tokens)
                            .collect::<Vec<_>>()
                    };
                    let Some(parent) = inherited.and_then(|p| core.symbol(p).origin.node()) else { continue };
                    contracts.push((owner, id, at));
                    if finals(parent)
                        .iter()
                        .any(|entry| !finals(at).contains(entry))
                    {
                        "E_FINAL_CLAUSE"
                    } else {
                        continue;
                    }
                }
                _ => continue,
            };
            if let Some(at) = s.origin.node() {
                errors.push((id, at, code));
            }
        }
        for (owner, child, at) in contracts {
            if let Err(code) = self.override_contract(owner, child) {
                errors.push((child, at, code));
            }
        }
        for (id, at, code) in errors {
            let message = match code {
                "E_INHERITANCE_ALIAS" => "inheritance alias collides with an inherited member",
                "E_SHARED_OVERRIDE" => "cannot override a member inherited from a shared instance",
                _ => "invalid inherited member override",
            };
            self.fail(id, at, code, message);
        }
    }

    fn obligation(
        &mut self,
        id: SymbolId,
        site: &Value,
        role: &str,
        member: Option<String>,
        fact: &Json,
    ) {
        let (line, column) = position(site);
        let mut parameters = vec![];
        let mut owner = id;
        loop {
            let s = self.session.core.symbol(owner);
            for &param in &s.formals {
                let origin = self.session.core.note(param);
                parameters.push(json!({"id":param.index(),"owner":owner.index(),"name":origin.declaration,"file":origin.file,"line":origin.line,"column":origin.column}));
            }
            let ScopeRole::Owned(parent) = self.session.core.scope(s.scope).role else {
                break;
            };
            owner = parent;
        }
        let inputs: Vec<_> = descendant_tokens(site).map(|v| v.text.as_str()).collect();
        let parameter = parameters
            .iter()
            .find(|p| inputs.contains(&p["name"].as_str().unwrap_or_default()))
            .or_else(|| parameters.first())
            .map(|p| &p["name"]);
        let reason = match role {
            "guard" => "pending template requirement",
            _ if member.is_some() => {
                "dependent member must be checked with actual template bindings"
            }
            _ => "pending template binding",
        };
        self.pending.push(json!({"parameter":parameter,"reason":reason,"declaration":id.index(),"member":member,"file":fact["file"],"line":line,"column":column,"parameters":parameters,"expression":inputs,"role":role}));
    }

    fn observe(
        &mut self,
        id: SymbolId,
        site: &Value,
        role: &str,
        t: TermId,
        env: EnvironmentId,
        depth: usize,
        fact: &mut Json,
    ) {
        let declared = t;
        self.observe_ownership(id, env, role, t);
        let t = self.session.store.unalias(t);
        let category = self.session.store.category(t);
        let term = self.session.store.term(t).clone();
        if role == "policy target" {
            let valid = match term {
                Term::Variable { symbol, domain } => {
                    domain == crate::templates::Domain::only(Category::Target)
                        && matches!(&self.session.core.symbol(symbol).entity, Entity::Formal(f)
                            if !f.constraint.is_some_and(|c| self.session.core.grammar().is(c, "keyless_resource_type")))
                }
                _ => category == Some(Category::Target) && self.endpoint(t, env, true).is_some(),
            };
            if !valid {
                self.fail(id, site, "E_CONSTRAINT", "expected a keyed policy target");
            }
        }
        if matches!(role, "selection" | "depends")
            && let Some(target) = self.row(t, env)
        {
            self.dependency(id, env, target, role);
        }
        if self.selected {
            let at = if role == "selection" {
                analysis::references::access_position(site)
            } else {
                position(site)
            };
            self.observations.push((role.to_owned(), t, at));
            if role == "type" {
                self.retained.types.insert((id, env), declared);
            }
            if matches!(role, "selection" | "depends" | "property")
                && let Some(target) = self.row(t, env)
            {
                let mut source = site;
                while !matches!(self.session.core.grammar().rule(source), "path" | "postfix_part")
                    && nodes(source).count() == 1
                {
                    source = nodes(source).next().unwrap();
                }
                self.retained
                    .references
                    .insert((id, env, std::ptr::from_ref(source) as usize), target);
            }
        }
        let relationship = self
            .session
            .core
            .symbol(id)
            .origin
            .node()
            .is_some_and(|node| self.session.core.grammar().is(node, "relationship_decl"));
        if role == "type" && relationship {
            // An open target has no selected row yet. Its explicit constraint
            // can still rule out an identity before any application is visited.
            let keyless = match &term {
                Term::Variable { symbol, .. } => {
                    let core = &self.session.core;
                    matches!(&core.symbol(*symbol).entity, Entity::Formal(f)
                        if f.constraint.is_some_and(|c| core.grammar().is(c, "keyless_resource_type")))
                }
                _ => self
                    .row(t, env)
                    .is_some_and(|(s, _)| self.session.core.symbol(s).is_keyless_resource()),
            };
            if keyless
                || category.is_some()
                    && category != Some(Category::Target)
                    && self.endpoint(t, env, true).is_none()
            {
                self.fail(id, site, "E_TYPE", "expected a resource relationship");
            }
        }
        if role == "type"
            && !relationship
            && matches!(
                self.session.core.symbol(id).kind(),
                Kind::Type | Kind::Field | Kind::ValueType
            )
            && category.is_some()
            && !matches!(
                category,
                Some(Category::Record | Category::Type | Category::Intent)
            )
        {
            self.fail(id, site, "E_TYPE", "expected a type");
        }
        if role == "shared" {
            if self.session.store.contains_dependent(t) {
                self.obligation(id, site, role, None, fact);
            } else if !matches!(term, Term::Component { .. }) {
                self.fail(
                    id,
                    site,
                    "E_SHARED_INSTANCE",
                    "shared inheritance requires a selected component",
                );
            } else if let Some((base, _)) = self.override_base(t) {
                let core = &self.session.core;
                let g = core.grammar();
                let public = core.symbol(id).origin.node().is_some_and(|at| {
                    let body = g.first(at, "module_body").unwrap_or(at);
                    g.named(body, "shared_inherit").any(|edge| {
                        g.first(edge, "path").is_some_and(|p| std::ptr::eq(p, site))
                            && g.first(edge, "visibility").and_then(crate::cst::first_text) == Some("public")
                    })
                });
                self.shared_bases.entry(id).or_default().insert((base, public));
            }
            return;
        }
        if matches!(role, "base" | "named base") {
            let mut root = t;
            while let Term::PendingApplication { family, .. } | Term::Application { family, .. } =
                self.session.store.term(root)
            {
                root = *family;
            }
            if let Term::Family { symbol, .. }
            | Term::Nominal { symbol, .. }
            | Term::Bound { symbol, .. } = *self.session.store.term(root)
            {
                let symbol = self
                    .session
                    .published_application(t)
                    .map_or(symbol, |(selected, _)| selected);
                if matches!(term, Term::PendingApplication { .. })
                    && self.session.core.symbol(symbol).kind() == Kind::NameAlias
                {
                    self.obligation(id, site, role, None, fact);
                    return;
                }
                let base_kind = self.session.core.symbol(symbol).kind();
                let derived_kind = self.session.core.symbol(id).kind();
                if base_kind == derived_kind || (derived_kind == Kind::World && base_kind == Kind::Module) {
                    self.bases.entry(id).or_default().push(symbol);
                    if let Some((base, mut frame)) = self.override_base(t) {
                        if let Some(instance) = self.session.store.environment_instance(env) {
                            frame = self.inherited_environment(t, base, frame, instance);
                        }
                        self.override_bases
                            .entry((id, env))
                            .or_default()
                            .push((base, frame));
                    }
                    let mut todo = vec![symbol];
                    let mut previous = map();
                    while let Some(next) = todo.pop() {
                        if next == id {
                            let mut cursor = id;
                            let mut related = vec![self.session.core.note(id)];
                            while cursor != symbol {
                                cursor = previous[&cursor];
                                related.push(self.session.core.note(cursor));
                            }
                            related[1..].reverse();
                            let (line, column) = position(site);
                            self.errors.record(Diagnostic {
                                code: "E_INHERITANCE_CYCLE",
                                message: "cyclic inheritance".into(),
                                file: self.session.core.note(id).file,
                                line,
                                column,
                                related,
                                source_node: None,
                                cycle_origin: None,
                            });
                            break;
                        }
                        if let Some(parents) = self.bases.get(&next) {
                            for &parent in parents {
                                if parent != symbol && !previous.contains_key(&parent) {
                                    previous.insert(parent, next);
                                    todo.push(parent);
                                }
                            }
                        }
                    }
                    if role == "base" && base_kind == Kind::Module {
                        self.visit_bound_base(id, env, t, site, depth);
                    }
                    // A plain type substitution (e.g. Base[list[U]]) has
                    // a known base. A member, pack or selection still needs proof.
                    if matches!(term, Term::PendingApplication { .. })
                        && !pending_input(&self.session, t)
                        && !self
                            .session
                            .core
                            .symbol(symbol)
                            .declaration()
                            .is_some_and(|d| d.declaration_only)
                        && nominal_base(&self.session, symbol)
                    {
                        return;
                    }
                } else {
                    self.fail(id, site, "E_BASE", "wrong base kind");
                }
            } else if category != Some(Category::Module)
                && !(category.is_none() && self.session.store.contains_dependent(t))
            {
                self.fail(id, site, "E_BASE", "expected a module base");
            }
        }
        if role == "world" {
            let mut definition = t;
            loop {
                definition = match *self.session.store.term(definition) {
                    Term::Component { definition, .. } => definition,
                    Term::Application { family, .. } | Term::PendingApplication { family, .. } => {
                        family
                    }
                    _ => break,
                };
            }
            let target = match *self.session.store.term(definition) {
                Term::Nominal { symbol, .. }
                | Term::Bound { symbol, .. }
                | Term::Family { symbol, .. } => Some(symbol),
                _ => None,
            };
            if !target.is_some_and(|s| self.session.core.symbol(s).kind() == Kind::World) {
                self.fail(
                    id,
                    site,
                    "E_CONFIGURATION_KIND",
                    "application root must be a world",
                );
            } else if !matches!(term, Term::Component { .. })
                && let Some(world) = target
            {
                let (line, column) = position(site);
                self.record(
                    id,
                    Diagnostic {
                        code: "E_WORLD_INCOMPLETE",
                        message: "a consumer requires a created fully bound world".into(),
                        file: self.session.core.note(id).file,
                        line,
                        column,
                        related: vec![self.session.core.note(world)],
                        source_node: None,
                        cycle_origin: None,
                    },
                );
            }
            if self.selected {
                self.observe_applications(id, site, role, t, depth, fact);
            }
            return;
        }
        if role == "open creation"
            && category.is_some()
            && !matches!(category, Some(Category::Module | Category::Family))
        {
            self.fail(
                id,
                site,
                "E_CREATE_DEFINITION",
                "expected a creatable definition",
            );
        }
        if role == "open creation"
            || matches!(
                term,
                Term::Member { .. }
                    | Term::PendingApplication { .. }
                    | Term::PendingValue { .. }
                    | Term::PendingIndex { .. }
                    | Term::PendingPackIndex { .. }
                    | Term::DependentPack(_)
                    | Term::PendingReference { .. }
                    | Term::PendingExpansion { .. }
            )
        {
            let member = if let Term::Member { name, .. } = term {
                Some(self.session.store.name_text(name).to_owned())
            } else {
                None
            };
            // Open type definitions and empty recipe/profile guards require
            // completion at actual uses. Trait definitions remain part of the
            // selected inventory, including their open guard obligations.
            let declaration = self.session.core.symbol(id);
            let open_definition = self.selected
                && ((matches!(term, Term::PendingApplication { .. })
                    && role == "type" && declaration.kind() == Kind::Type)
                    || (role == "guard" && matches!(declaration.kind(), Kind::Recipe | Kind::Profile)))
                && !declaration.formals.is_empty()
                && declaration
                    .formals
                    .iter()
                    .all(|&p| self.session.store.binding(env, p).is_none());
            // Proving admission does not replace the symbolic term. Actual
            // applications still bind and check it in their own frames.
            let symbolic = self.selected
                && matches!(term, Term::PendingApplication { .. })
                && symbolic_record_field(&self.session, id, t, Some(env)).is_some();
            // A resource's IdentityRole is a constraint constructor. Its
            // existence follows from the target kind. The role argument is
            // independently checked against the bound resource at each use.
            let role_contract = role == "header"
                && member.as_deref() == Some("IdentityRole")
                && matches!(term, Term::Member { receiver, .. }
                    if self.session.store.category(receiver) == Some(Category::Target)
                        || matches!(self.session.store.term(receiver), Term::Variable { domain, .. }
                            if *domain == crate::templates::Domain::only(Category::Target)))
                && declaration.formals.iter().any(|&formal| {
                    use crate::declarations::{kinds::ParameterKind, model::FormalRole};
                    matches!(&self.session.core.symbol(formal).entity, Entity::Formal(f)
                        if f.role == FormalRole::Tagged(ParameterKind::Role)
                            && f.constraint.is_some_and(|at| std::ptr::eq(site, at)))
                });
            let proved = ((!self.selected || symbolic || declaration.kind() == Kind::Intent) && role == "type"
                || role == "alias" && declaration.kind() == Kind::NameAlias && nominal_base(&self.session, id))
                && self.proved_declaration_type(id, env, t);
            if !open_definition && !proved && !role_contract {
                self.obligation(id, site, role, member, fact);
            }
        }
        if role == "create" {
            fact["identity"] = json!(format!("{t:?}"));
        }
        if role == "alias" || role == "type" {
            fact["resolved"] = self.describe(t, 0, &mut HashSet::new());
            if self.session.core.symbol(id).kind() == Kind::Target
                || self.session.core.symbol(id).kind() == Kind::Source
            {
                self.keys(id, site, t, env, fact);
            }
            fact["identity"] = json!(format!("{t:?}"));
            if let Term::Nominal { symbol, .. } | Term::Bound { symbol, .. } = term {
                fact["target"] = json!(self.session.core.symbol(symbol).name);
            }
            fact["category"] = json!(category.map(|v| format!("{v:?}")));
            if let Some(value) = self.session.constant_value(t) {
                fact["value"] = constant(value);
            }
        }
        if !self.selected
            && role == "type"
            && matches!(
                self.session.core.symbol(id).kind(),
                Kind::Target | Kind::Source | Kind::View
            )
        {
            self.checked_relation(id, env, t);
        }
        self.receivers(id, env, site);
        let root = if self.publish_records && role == "type" { declared } else { t };
        self.observe_applications(id, site, role, root, depth, fact);
    }

    // Method inputs can be the only route to a record in a module
    // used solely for its types. Follow its actual type arguments without
    // creating a synthetic application or borrowing the caller's frame.
    fn queue_method_records(&mut self, params: &[(String, TermId)], depth: usize) {
        let mut pending: Vec<_> = params.iter().map(|(_, t)| *t).collect();
        let mut seen = HashSet::new();
        while let Some(term) = pending.pop() {
            let term = self.session.store.unalias(term);
            if !seen.insert(term) {
                continue;
            }
            match *self.session.store.term(term) {
                Term::Application { arguments, .. } | Term::Pack(arguments) => {
                    pending.extend(self.session.store.elements(arguments));
                }
                Term::Declared { reference, .. } => pending.push(reference),
                _ => {}
            }
            if let Some((record, bound)) = crate::application::context(&mut self.session, term)
                && self.session.core.symbol(record).kind() == Kind::Record
            {
                self.queue.push_back((record, bound, depth + 1));
            }
        }
    }

    fn observe_applications(
        &mut self,
        id: SymbolId,
        site: &Value,
        role: &str,
        root: TermId,
        depth: usize,
        fact: &Json,
    ) {
        // A declared type keeps its application on the reference even when
        // row() exposes only the carrier. Read the recorded selection from
        // that exact application, never infer a frame from the carrier.
        if !matches!(
            self.session.store.term(root),
            Term::Alias { .. } | Term::Declared { .. }
                | Term::Application { .. }
                | Term::Component { .. }
                | Term::PendingApplication { .. }
                | Term::Pack(_)
        ) {
            return;
        }
        let mut todo = vec![root];
        let mut visited = HashSet::new();
        while let Some(t) = todo.pop() {
            // An unused argument may be the only route to a record's fields.
            if self.publish_records && let Term::Alias { reference, target } = *self.session.store.term(t) {
                if visited.insert(t) {
                    todo.push(reference);
                    todo.push(target);
                }
                continue;
            }
            let t = self.session.store.unalias(t);
            if !visited.insert(t) {
                continue;
            }
            let applied = match *self.session.store.term(t) {
                Term::Component { instance, .. } if t == root => {
                    let key = self.session.store.instance_key(instance);
                    Some((
                        key.declaration,
                        self.session.store.component_environment(
                            key.environment,
                            key.declaration,
                            instance,
                        ),
                    ))
                }
                Term::Declared {
                    reference, target, ..
                } => {
                    todo.push(target);
                    todo.push(reference);
                    continue;
                }
                // A record inside a constructor argument is also a selected
                // type. Retain its checked fields before graph publication.
                Term::Bound { symbol, environment, .. }
                    if self.publish_records && self.session.core.symbol(symbol).kind() == Kind::Record =>
                {
                    self.queue.push_back((symbol, environment, depth + 1));
                    continue;
                }
                Term::Application { arguments, .. } => {
                    todo.extend(self.session.store.elements(arguments).rev());
                    self.session.published_application(t)
                }
                Term::PendingApplication { ref segments, .. } => {
                    for segment in segments.iter().rev() {
                        if let crate::templates::Segment::Known(pack) = segment {
                            todo.extend(self.session.store.elements(*pack).rev());
                        }
                    }
                    continue;
                }
                Term::Pack(pack) => {
                    todo.extend(self.session.store.elements(pack).rev());
                    continue;
                }
                _ => None,
            };
            let Some((owner, bound)) = applied else {
                continue;
            };
            let kind = self.session.core.symbol(owner).kind();
            // An intermediate carrier may itself apply another validator.
            // Visit it even when it has no local requires clause.
            if (t != root || role == "parameter")
                && !matches!(
                    kind, Kind::Intent | Kind::Type | Kind::Record | Kind::Trait | Kind::Recipe | Kind::Profile
                )
            {
                continue;
            }
            let (line, column) = position(site);
            if !matches!(self.session.store.term(t), Term::Component { .. })
                || matches!(role, "create" | "world" | "shared")
            {
                self.application_result(t,owner,bound,json!({"file":fact["file"],"line":line,"column":column,"owner":id.index(),"role":role}));
            }
            if self.selected {
                if matches!(kind, Kind::Trait | Kind::Recipe | Kind::Profile)
                    || self.publish_records && t != root && kind == Kind::Record
                {
                    self.queue.push_back((owner, bound, depth + 1));
                }
                continue;
            }
            if self.seen.contains(&(owner, bound)) {
                continue;
            }
            if depth >= self.limit {
                self.fail(id, site, "E_LIMIT", "library binding depth exceeded");
                continue;
            }
            // Owner contracts (bases, equality requirements, guards) need
            // the same concrete environment as their nested declarations.
            self.queue.push_back((owner, bound, depth + 1));
        }
    }
}

fn pending_input(session: &Session<'_>, root: TermId) -> bool {
    use crate::templates::Segment;
    let mut todo = vec![root];
    let mut seen = HashSet::new();
    while let Some(term) = todo.pop() {
        if !seen.insert(term) {
            continue;
        }
        match session.store.term(session.store.unalias(term)) {
            Term::Variable { .. }
            | Term::Nominal { .. }
            | Term::Bound { .. }
            | Term::Constant { .. } => {}
            Term::Declared { target, .. } => todo.push(*target),
            Term::PendingApplication { segments, .. } => {
                for segment in segments {
                    match *segment {
                        Segment::Pending(_) => return true,
                        Segment::Known(pack) => todo.extend(session.store.elements(pack)),
                    }
                }
            }
            Term::Application { arguments, .. } => todo.extend(session.store.elements(*arguments)),
            _ => return true,
        }
    }
    false
}

fn nominal_base(session: &Session<'_>, id: SymbolId) -> bool {
    let core = &session.core;
    let g = core.grammar();
    core.symbol(id).origin.node().is_some_and(|node| {
        !nodes(node).any(|n| {
            matches!(
                g.rule(n),
                "template_requires_clause" | "template_requires_all_clause"
            )
        })
    })
}

fn constant(v: &garns_values::Constant) -> Json {
    use garns_values::Constant::*;
    match v {
        Integer(n) => Json::Number(n.to_string().parse().expect("decimal integer")),
        Boolean(b) => json!(b),
        Text(s) => json!(s.as_str()),
        List(l) => Json::Array(l.items().iter().map(constant).collect()),
    }
}

// Specialization applies to modules. A record with a fixed, unconstrained
// type signature has no candidate choice left once its provider is known.
pub(super) fn open_record_constructor(session: &Session<'_>, symbol: SymbolId, arity: usize) -> bool {
    use crate::declarations::{kinds::ParameterKind, model::FormalRole};
    let record = session.core.symbol(symbol);
    record.kind() == Kind::Record && arity != 0 && record.formals.len() == arity
        && record.origin.node().is_some_and(|at| !nodes(at).any(|n| {
            matches!(session.core.grammar().rule(n), "template_requires_clause" | "template_requires_all_clause")
        }))
        && record.formals.iter().all(|&formal| {
            matches!(&session.core.symbol(formal).entity, Entity::Formal(f)
                if f.role == FormalRole::Tagged(ParameterKind::Type)
                    // Full arity above means no default is consumed.
                    && f.constraint.is_none())
        })
}

// Walk fixed constructor arguments in publication order. Only an owner's
// own open formals can be retained symbolically. Admission is independently
// checked by proved_declaration_type, including defaults and inverse roles.
pub(super) fn symbolic_record_field(
    session: &Session<'_>,
    field: SymbolId,
    term: TermId,
    env: Option<EnvironmentId>,
) -> Option<Vec<TermId>> {
    use crate::templates::Segment;
    let decl = session.core.symbol(field);
    if decl.kind() != Kind::Field {
        return None;
    }
    let ScopeRole::Owned(owner) = session.core.scope(decl.scope).role else {
        return None;
    };
    let record = session.core.symbol(owner);
    if !matches!(record.kind(), Kind::Record | Kind::Trait) || record.formals.is_empty() {
        return None;
    }
    let store = &session.store;
    let mut order = Vec::new();
    let mut todo = vec![(term, false)];
    let mut seen = HashSet::new();
    let mut open = false;
    while let Some((item, visited)) = todo.pop() {
        let item = store.unalias(item);
        if visited {
            order.push(item);
            continue;
        }
        if !seen.insert(item) {
            continue;
        }
        todo.push((item, true));
        match store.term(item) {
            // Admission is local to the owner. Publication also sees an
            // already-admitted caller formal after substituting a nested field.
            Term::Variable { symbol, .. } if env.is_none_or(|e| {
                record.formals.contains(symbol) && store.binding(e, *symbol).is_none()
            }) => {
                open = true;
            }
            Term::Pack(pack) => todo.extend(store.elements(*pack).map(|a| (a, false))),
            Term::PendingApplication { .. } | Term::Application { .. }
                if store.contains_dependent(item) => {
                let (family, args) = match store.term(item) {
                    Term::PendingApplication { family, segments } => {
                        let [Segment::Known(args)] = segments.as_slice() else { return None };
                        (*family, *args)
                    }
                    Term::Application { family, arguments, .. } => (*family, *arguments),
                    _ => unreachable!(),
                };
                let Term::Family { symbol, .. } = store.term(family) else { return None };
                if session.core.symbol(*symbol).kind() != Kind::BuiltinType
                    && !open_record_constructor(session, *symbol, store.len(args))
                {
                    return None;
                }
                todo.extend(store.elements(args).map(|a| (a, false)));
            }
            _ if !store.contains_dependent(item) => {}
            _ => return None,
        }
    }
    open.then_some(order)
}

mod aliases;
pub(super) use aliases::field_aliases;
use aliases::open_alias_target;
