//! Selected analysis owns one scheduler session. Each consumer gets its own
//! reachability walk, even when the scheduler shares a world between them.
use super::*;
use crate::application::{consumer, context};
use crate::cst::first_text;
use std::collections::{BTreeMap, BTreeSet};
pub(super) mod calls;
mod carrier;
mod construct;
mod coverage;
mod defaults;
mod deployment;
mod naming;
mod navigation;
pub(super) mod references;
pub(super) mod report;
mod rows;
pub(super) mod runtime;
pub(super) use calls::is_call;

struct Operation<'w> {
    params: &'w [(String,TermId)],
    depth: usize,
    walk: &'w mut Walk,
}

struct Access {
    origin: Json,
    target: String,
    position: (usize, usize),
}

#[derive(Default)]
struct Walk {
    worlds: Vec<Json>,
    world_terms: Vec<TermId>,
    components: Vec<Json>,
    relations: Vec<Json>,
    reads: Vec<Access>,
    external: Vec<Json>,
    configuration: Vec<Json>,
    stores: Vec<Vec<String>>,
    renamers: Vec<SymbolId>,
    attachments: Vec<Json>,
    aliases: Vec<(Vec<String>, Vec<String>)>,
    types: Vec<Json>,
    used_types: HashSet<usize>,
    relationships: Vec<Json>,
    calls: calls::Calls,
    parents: Vec<(SymbolId, EnvironmentId)>,
}

impl ApplicationDocuments<'_> {
    pub fn analyze(&self, entry: &str, limit: usize) -> Result<Json, Error> {
        crate::stack::run(limit.max(MAX_CST_DEPTH).max(self.trees.len()), || {
            self.analyze_inner(entry, limit, false).map(|pair| pair.0)
        })
        .map_err(|m| error("E_INTERNAL", m, None))?
    }

    pub fn checked_graph(&self, entry: &str, limit: usize) -> Result<ResolvedGraph, Error> {
        crate::stack::run(limit.max(MAX_CST_DEPTH).max(self.trees.len()), || {
            self.analyze_inner(entry, limit, true)?
                .1
                .ok_or_else(|| error("E_INTERNAL", "missing checked graph", None))
        })
        .map_err(|m| error("E_INTERNAL", m, None))?
    }

    fn analyze_inner(
        &self,
        entry: &str,
        limit: usize,
        publish: bool,
    ) -> Result<(Json, Option<ResolvedGraph>), Error> {
        let mut worlds = vec![];
        let mut core =
            Core::new(self.parser, &self.trees).map_err(|m| error("E_INTERNAL", m, None))?;
        core.link_all();
        let session = Session::library(core, limit).map_err(|e| error(e.code, e.message, None))?;
        let mut check = Library::new(session, limit, true);
        // The graph also exposes fields of the named open declaration
        // and record arguments inside constructors. Keep report traversal
        // limited to its existing selected observations.
        check.publish_records = publish;
        for d in check.session.core.diagnostics() {
            check.errors.record(d.clone());
        }
        let scope = check
            .session
            .core
            .file_scopes()
            .find(|(p, _)| files::key(p) == files::key(entry))
            .map(|(_, s)| s);
        for issue in check.session.core.unsupported() {
            check.errors.record(Diagnostic {
                code: "E_NATIVE_REPORT_UNSUPPORTED",
                message: issue.clone(),
                file: entry.into(),
                line: 1,
                column: 1,
                related: vec![],
                source_node: None,
                cycle_origin: None,
            });
        }
        let mut targets = vec![];
        let mut coverage = coverage::Coverage::default();
        let mut deployment = None;
        let mut external = vec![];
        let mut attachments = vec![];
        let mut relationships = vec![];
        if let Some(scope) = scope {
            for (name, kind) in [
                ("mainBuild", Kind::Build),
                ("mainDeployment", Kind::Deployment),
            ] {
                let Some(id) = check.session.core.names(scope).get(name) else {
                    continue;
                };
                let mut target = json!({"name":name,"kind":kind.as_str(),"worlds":[]});
                match consumer(&mut check.session, id, kind) {
                    Err(d) => check.record(id, d),
                    Ok((term, owner, env)) => {
                        if !publish
                            && (matches!(check.session.store.term(term), Term::Component { .. })
                                || !check.session.core.symbol(owner).formals.is_empty())
                        {
                            let site = check.session.core.note(id);
                            check.application_result(term,owner,env,json!({"owner":id.index(),"file":site.file,"line":site.line,"column":site.column,"role":"consumer"}));
                        }
                        target["selection"] = check.selection(owner, env);
                        let walk = check.walk(owner, env);
                        worlds.extend_from_slice(&walk.world_terms);
                        target["worlds"] = json!(walk.worlds);
                        target["components"] = json!(walk.components);
                        attachments.extend(walk.attachments.iter().cloned());
                        relationships.extend(walk.relationships.iter().cloned());
                        external.extend(walk.external.iter().cloned());
                        target["configuration"] = json!(walk.configuration);
                        coverage.add(name, &walk);
                        if kind == Kind::Deployment {
                            deployment = Some(walk);
                        }
                    }
                }
                targets.push(target);
            }
        }
        if targets.is_empty() {
            let (code, message) = if scope.is_none() {
                ("E_ANALYZE_ENTRY", "analysis requires a supplied entry file")
            } else {
                (
                    "E_ANALYZE_NO_TARGET",
                    "entry file must name mainBuild or mainDeployment",
                )
            };
            check.errors.record(Diagnostic {
                code,
                message: message.into(),
                file: entry.into(),
                line: 1,
                column: 1,
                related: vec![],
                source_node: None,
                cycle_origin: None,
            });
        }
        check.overrides();
        let valid = check.errors.as_slice().is_empty() && check.pending.is_empty();
        let mut proposals = vec![];
        if valid && let Some(walk) = deployment {
            for &id in &walk.renamers {
                if let Some(proposal) = check.proposal(id, &walk, &self.trees) {
                    proposals.push(proposal);
                }
            }
        }
        let mut diagnostics:Vec<_>=check.errors.as_slice().iter().map(|d|{
                let related:Vec<_>=d.related.iter().map(|n|json!({"file":n.file,"line":n.line,"column":n.column,"declaration":n.declaration})).collect();
                json!({"code":d.code,"message":d.message,"file":d.file,"line":d.line,"column":d.column,"related":related})
            }).collect();
        diagnostics.sort_by_key(|d| {
            (
                d["file"].as_str().unwrap_or_default().to_owned(),
                d["line"].as_u64(),
                d["column"].as_u64(),
            )
        });
        let passed = diagnostics.is_empty();
        let complete = passed && check.pending.is_empty();
        let mut report = coverage.report(complete);
        let exit = if !passed || complete && report["coverage_complete"] != true {
            1
        } else if !complete {
            3
        } else {
            0
        };
        external.append(&mut check.results.external);
        report["external_bindings"] = json!(external);
        report["mode"] = json!("analysis");
        report["entry_file"] = json!(entry);
        report["input_files"] = json!(self.trees.iter().map(|(p, _)| p).collect::<Vec<_>>());
        report["files"] = json!(self.trees.len());
        report["analysis_targets"] = Json::Array(targets);
        report["diagnostics"] = Json::Array(diagnostics);
        report["dependent_obligations"] = Json::Array(std::mem::take(&mut check.pending));
        report["passed"] = json!(passed);
        report["complete"] = json!(complete);
        report["exit_code"] = json!(exit);
        report["renamer_proposals"] = Json::Array(proposals);
        report["naming_attachments"] = Json::Array(attachments);
        report["relationships"] = Json::Array(relationships);
        if !publish {
            check.finish_report(&mut report);
        }
        report["declarations"] = Json::Array(check.facts);
        let graph = if publish {
            if !passed {
                return Err(semantic(check.errors.as_slice().to_vec()));
            }
            if !complete {
                return Err(error("E_INCOMPLETE", "pending selected obligations", None));
            }
            let mut builder = new_builder(&mut check.session);
            builder.retained = check.retained;
            Some(builder.publish_worlds(worlds, true)?)
        } else {
            None
        };
        Ok((report, graph))
    }
}

impl<'a> Library<'a> {
    fn view_cycles(&mut self, calls: &calls::Calls) {
        // Joins turn view chains into a DAG. Only a back edge on the
        // active path is a cycle. Use an explicit stack for long chains.
        let mut edges = BTreeMap::<_, Vec<_>>::new();
        for (from, to) in &calls.views {
            edges.entry(from).or_default().push(to);
        }
        let mut done = HashSet::new();
        for &start in edges.keys() {
            let mut path = HashSet::new();
            let mut todo = vec![(start, false)];
            while let Some((current, leaving)) = todo.pop() {
                if leaving {
                    path.remove(current);
                    done.insert(current);
                    continue;
                }
                if done.contains(current) {
                    continue;
                }
                if !path.insert(current) {
                    if let Some(&id) = calls.view_sites.get(current) {
                        self.fail(
                            id,
                            self.session.core.symbol(id).origin.node().unwrap(),
                            "E_COLLECTION_CYCLE",
                            "cyclic view dependency",
                        );
                    }
                    break;
                }
                todo.push((current, true));
                if let Some(next) = edges.get(current) {
                    todo.extend(next.iter().map(|&n| (n, false)));
                }
            }
        }
    }

    pub(super) fn validate_library_body(&mut self, id: SymbolId, env: EnvironmentId, depth: usize) {
        let s = self.session.core.symbol(id);
        let Some(at) = s.origin.node() else {
            return;
        };
        let g = self.session.core.grammar();
        match s.kind() {
            Kind::Query | Kind::Derived if calls::host_body(&self.session, id).is_some() => {
                self.call_sites(id, env, depth, &mut Walk::default());
            }
            Kind::Field
                if g.named(at, "field_modifier")
                    .filter_map(|n| after_token(n, "default"))
                    .any(|site| calls::runtime_default(&self.session, s.scope, site)) =>
            {
                self.call_sites(id, env, depth, &mut Walk::default());
            }
            Kind::View => {
                let mut walk = Walk::default();
                self.call_sites(id, env, depth, &mut walk);
                self.library_views.views.extend(walk.calls.views);
                self.library_views.view_sites.extend(walk.calls.view_sites);
            }
            Kind::Store => {
                if let Some(c) = g.first(at, "backend_constructor")
                    && descendant_tokens(c)
                        .filter(|t| serde_json::from_str::<String>(&t.text).is_ok())
                        .count()
                        != 2
                {
                    self.fail(
                        id,
                        c,
                        "E_CONFIGURATION_KIND",
                        "expected two backend strings",
                    );
                }
            }
            Kind::Deployment => {
                let mut walk = Walk::default();
                for part in nodes(at) {
                    self.configuration(id, env, part, &mut walk);
                }
                self.results.external.extend(walk.external);
            }
            Kind::Target | Kind::Record => {
                let body = if s.kind() == Kind::Target {
                    g.first(at, "resource_extent")
                        .and_then(|e| g.first(e, "resource_body"))
                } else {
                    g.first(at, "record_extent")
                        .and_then(|e| g.first(e, "record_body"))
                };
                if let Some(body) = body {
                    for clause in nodes(body) {
                        if g.is(clause, "change_handler") {
                            let mut effects = nodes(clause).collect::<Vec<_>>();
                            while let Some(part) = effects.pop() {
                                if g.is(part, "effects_block") {
                                    effects.extend(nodes(part));
                                } else if g.is(part, "remove_effect")
                                    && descendant_tokens(part).any(|t| t.text == "for")
                                    && self.event_remove(id, env, part).is_none()
                                {
                                    self.fail(
                                        id,
                                        part,
                                        "E_TYPE",
                                        "expected a matching event identity",
                                    );
                                } else if g.is(part, "set_effect")
                                    && descendant_tokens(part).any(|t| t.text == "transaction_time")
                                    && self.clock_update(id, env, part).is_none()
                                {
                                    self.fail(
                                        id,
                                        part,
                                        "E_NATIVE_REPORT_UNSUPPORTED",
                                        "unsupported clock update",
                                    );
                                }
                            }
                        }
                        if g.is(clause, "rule_decl")
                            || g.is(clause, "unique_clause")
                                && crate::cst::has_token(clause, "when")
                        {
                            self.row_guard(id, env, clause, None);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) fn library_cycles(&mut self) {
        let calls = std::mem::take(&mut self.library_views);
        self.view_cycles(&calls);
    }
    fn sites(&self, mut env: EnvironmentId) -> Vec<SymbolId> {
        let store = &self.session.store;
        loop {
            if let Some(i) = store.environment_instance(env) {
                let mut sites: Vec<_> = store
                    .creation_sites(store.instance_key(i).creation)
                    .collect();
                sites.reverse();
                return sites;
            }
            let Some(parent) = store.parent_environment(env) else {
                return vec![];
            };
            env = parent;
        }
    }
    fn path(&self, env: EnvironmentId) -> Vec<String> {
        self.sites(env)
            .iter()
            .map(|&id| self.session.core.symbol(id).name.clone())
            .collect()
    }
    fn selection(&self, id: SymbolId, env: EnvironmentId) -> Json {
        let core = &self.session.core;
        let s = core.symbol(id);
        let sites = self.sites(env);
        let instance: Vec<_> = sites
            .iter()
            .map(|&i| format!("{}:instance:{}", i.index(), core.symbol(i).name))
            .collect();
        let note = core.note(id);
        let mut path = self.path(env);
        if !matches!(
            s.kind(),
            Kind::Module | Kind::World | Kind::Deployment | Kind::Build
        ) {
            path.push(s.name.clone());
        }
        let rejected = self
            .session
            .store
            .environment_instance(env)
            .and_then(|instance| self.session.published_component(instance))
            .map(|app| self.session.rejected_candidates(app))
            .unwrap_or_default();
        let handle = format!("{}:{env:?}", id.index());
        self.references
            .selections
            .borrow_mut()
            .insert(handle.clone(), (id, env));
        json!({"rejected_candidates":rejected,"name":s.name,"kind":s.kind().as_str(),"declaration":id.index(),"reference_id":handle,"path":path,"instance":instance,"file":note.file,"line":note.line,"column":note.column})
    }
    fn walk(&mut self, root: SymbolId, env: EnvironmentId) -> Walk {
        let errors_before = self.errors.as_slice().len();
        let mut walk = Walk::default();
        let mut visited = HashSet::new();
        let mut worlds = HashSet::new();
        let mut inherited = HashSet::new();
        self.queue.push_back((root, env, 0));
        while let Some((id, env, depth)) = self.queue.pop_front() {
            if !visited.insert((id, env)) {
                continue;
            }
            let s = self.session.core.symbol(id);
            let Some(at) = s.origin.node() else { continue };
            if s.declaration().is_none() {
                continue;
            }
            let kind = s.kind();
            let g = self.session.core.grammar();
            let scope = s.members().unwrap_or(s.scope);
            if depth > self.limit {
                self.fail(
                    id,
                    at,
                    "E_CREATION_LIMIT",
                    "selected closure exceeds configured depth",
                );
                continue;
            }
            if matches!(kind, Kind::Module | Kind::World) {
                if walk.components.len() >= 1000 {
                    self.fail(
                        id,
                        at,
                        "E_ANALYZE_LIMIT",
                        "selected closure exceeds 1000 components",
                    );
                    break;
                }
                walk.components.push(self.selection(id, env));
            }
            if matches!(
                kind,
                Kind::Build
                    | Kind::Deployment
                    | Kind::World
                    | Kind::Module
                    | Kind::Signature
                    | Kind::Record
                    | Kind::Trait
                    | Kind::Target
            ) {
                let formals = s.formals.clone();
                for child in self
                    .session
                    .core
                    .names(scope)
                    .iter()
                    .map(|(_, c)| c)
                    .collect::<Vec<_>>()
                {
                    let c = self.session.core.symbol(child);
                    if c.kind() == Kind::Renamer {
                        if kind == Kind::Deployment && !walk.renamers.contains(&child) {
                            walk.renamers.push(child);
                        } else if kind != Kind::Deployment {
                            self.fail(id, at, "E_RENAMER_CONTEXT", "renamer requires a deployment");
                        }
                        continue;
                    }
                    if c.scope != scope
                        || c.declaration().is_none()
                        || (!c.formals.is_empty()
                            && !matches!(c.kind(), Kind::Type | Kind::Intent | Kind::ValueType | Kind::Trait)
                            && !(self.publish_records && c.kind() == Kind::Record))
                        || matches!(
                            c.kind(),
                            Kind::Module | Kind::World | Kind::Build | Kind::Deployment
                        )
                    {
                        continue;
                    }
                    self.queue.push_back((child, env, depth + 1));
                }
                for &formal in &formals {
                    if let Some(t) = self.session.store.binding(env, formal) {
                        let t = self.session.store.unalias(t);
                        if matches!(self.session.store.term(t), Term::Component { .. })
                            && let Some((owner, bound)) = context(&mut self.session, t)
                        {
                            self.queue.push_back((owner, bound, depth + 1));
                        }
                    }
                }
            }
            if matches!(
                kind,
                Kind::Record
                    | Kind::Primitive
                    | Kind::Type
                    | Kind::Intent
                    | Kind::ValueType
                    | Kind::Enum
            ) {
                walk.types.push(self.selection(id, env));
            }
            if kind == Kind::Target {
                // Both modes validate keyless shape in visit(). A keyless
                // declaration must never reach the synthetic key builder.
                let keyless = self.session.core.symbol(id).is_keyless_resource();
                if !keyless && let Some(extent) = g.first(at, "resource_extent") {
                    if let Some(body) = g.first(extent, "resource_body") {
                        let mut identities = 0;
                        for clause in nodes(body) {
                            match g.rule(clause) {
                                "identity_clause" => {
                                    identities += 1;
                                    if g.first(at, "type_ref").is_some()
                                        && let Some(ty) = g.first(clause, "type_ref")
                                    {
                                        match self.session.resolve_scheduled(ty, scope, env) {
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
                                }
                                "unique_clause" => {
                                    if crate::cst::has_token(clause, "when") {
                                        self.row_guard(id, env, clause, Some(&mut walk));
                                    }
                                    if g.first(at, "type_ref").is_none() {
                                        let paths = g.first(clause, "path_list");
                                        if !paths.is_some_and(|list| {
                                            nodes(list).count() == 1
                                                && descendant_tokens(list)
                                                    .map(|t| t.text.as_str())
                                                    .eq(["key"])
                                        }) {
                                            self.fail(
                                                id,
                                                clause,
                                                "E_MEMBER",
                                                "expected the synthetic identity key",
                                            );
                                        }
                                    }
                                }
                                "rule_decl" => self.row_guard(id, env, clause, Some(&mut walk)),
                                // Both forms are collected as fields and checked in the
                                // target's member frame, including the declared use type.
                                "relationship_decl" | "use_field" => {}
                                _ => self.fail(
                                    id,
                                    clause,
                                    "E_NATIVE_REPORT_UNSUPPORTED",
                                    "unchecked resource rule or member",
                                ),
                            }
                        }
                        if identities != 1 {
                            self.fail(id, body, "E_TYPE", "expected exactly one resource identity");
                        }
                    } else {
                        self.fail(
                            id,
                            extent,
                            "E_NATIVE_REPORT_UNSUPPORTED",
                            "unchecked resource conformance",
                        );
                    }
                }
                if !keyless
                    && self
                        .session
                        .core
                        .symbol(id)
                        .declaration()
                        .and_then(|d| d.declared_type)
                        .is_none()
                {
                    self.owned_resource(id, env, &mut walk);
                }
                if inherited.contains(&env)
                    && self.session.core.symbol(id).visibility
                        == crate::declarations::kinds::Visibility::Private
                    && !walk.renamers.is_empty()
                {
                    self.fail(
                        id,
                        at,
                        "E_INHERITANCE_NAME",
                        "hidden inherited storage has no addressable name",
                    );
                }
            }
            if kind == Kind::Store {
                if let Some(c) = g.first(at, "backend_constructor") {
                    walk.stores.push(
                        descendant_tokens(c)
                            .filter_map(|t| serde_json::from_str::<String>(&t.text).ok())
                            .collect(),
                    );
                }
                continue;
            }
            if kind == Kind::Deployment {
                if let Some(path) = after_token(at, "extends") {
                    match self.session.resolve_scheduled(path, scope, env) {
                        Err(d) => self.record(id, d),
                        Ok(t) => {
                            let t = self.session.store.unalias(t);
                            if let Some((parent, bound)) = context(&mut self.session, t)
                                && self.session.core.symbol(parent).kind() == kind
                            {
                                if parent == root || walk.parents.contains(&(parent, bound)) {
                                    self.fail(
                                        id,
                                        path,
                                        "E_INHERITANCE_CYCLE",
                                        "cyclic consumer configuration",
                                    );
                                } else {
                                    walk.parents.push((parent, bound));
                                    self.queue.push_back((parent, bound, depth + 1));
                                }
                            } else {
                                self.fail(id, path, "E_BASE", "expected deployment base");
                            }
                        }
                    }
                }
                for part in nodes(at) {
                    self.configuration(id, env, part, &mut walk);
                }
            }
            if kind == Kind::Record
                && let Some(body) = g
                    .first(at, "record_extent")
                    .and_then(|e| g.first(e, "record_body"))
            {
                for item in nodes(body) {
                    if g.is(item, "rule_decl") {
                        self.row_guard(id, env, item, Some(&mut walk));
                    } else if g.is(item, "conformance") {
                        self.fail(
                            id,
                            item,
                            "E_NATIVE_REPORT_UNSUPPORTED",
                            "unchecked record rule",
                        );
                    }
                }
            }
            let handled = self.runtime_body(id, env, None, &mut walk);
            if !handled {
                self.call_sites(id, env, depth, &mut walk);
            }
            self.observations.clear();
            self.visit(id, env, depth, handled);
            for (host, bound, site, call) in std::mem::take(&mut self.query_calls) {
                self.bound_rule_call(id, env, (host, bound), site, call, &mut walk);
            }
            if kind == Kind::Derived
                && let Some(uses) = self.derived.uses.get(&(id, env)).cloned()
            {
                for (host, site, call) in uses {
                    self.rule_call(id, env, host, site, call, &mut walk);
                }
            }
            self.retained.terms.insert(
                (id, env),
                self.observations
                    .iter()
                    .map(|(role, t, _)| (role.clone(), *t))
                    .collect(),
            );
            for (role, t, site) in std::mem::take(&mut self.observations) {
                if role == "type" {
                    if let Some((declaration, _)) = self.row(t, env) {
                        walk.used_types.insert(declaration.index());
                    }
                    if kind == Kind::Field {
                        self.relationship(id, env, t, depth, Some(&mut walk));
                    }
                }
                if role == "alias"
                    && let Some((resource, bound)) = self.row(t, env)
                    && self.session.core.symbol(resource).kind() == Kind::Target
                {
                    self.schedule_relation(resource, bound, depth);
                }
                if role == "alias"
                    && let Term::Application {
                        family, arguments, ..
                    } = *self.session.store.term(self.session.store.unalias(t))
                    && let Some((symbol, _)) = self.row(family, env)
                    && Some(symbol) == self.session.core.intrinsic("identity")
                    && let Some(arg) = self.session.store.element(arguments, 0)
                    && let Some((resource, bound)) = self.row(arg, env)
                    && self.session.core.symbol(resource).kind() == Kind::Target
                {
                    self.schedule_relation(resource, bound, depth);
                }
                if role == "depends"
                    && let Some((relation, bound)) = self.row(t, env)
                    && matches!(
                        self.session.core.symbol(relation).kind(),
                        Kind::View | Kind::Source | Kind::Target
                    )
                {
                    self.schedule_relation(relation, bound, depth);
                }
                if role == "depends"
                    && !self.row(t, env).is_some_and(|(id, _)| {
                        matches!(
                            self.session.core.symbol(id).kind(),
                            Kind::Source | Kind::Target | Kind::View
                        )
                    })
                {
                    self.fail(id, at, "E_DEPENDENCY", "expected relation dependency");
                }
                if role == "selection" {
                    if let Some((relation, bound)) = self.row(t, env)
                        && matches!(
                            self.session.core.symbol(relation).kind(),
                            Kind::Target | Kind::Source | Kind::View
                        )
                    {
                        self.schedule_relation(relation, bound, depth);
                        let selected = self.selection(relation, bound);
                        walk.reads.push(Access {
                            origin: self.selection(id, env),
                            target: selected["reference_id"].as_str().unwrap().to_owned(),
                            position: site,
                        });
                    } else {
                        self.fail(
                            id,
                            at,
                            "E_NATIVE_REPORT_UNSUPPORTED",
                            "expected a concrete relation selection",
                        );
                    }
                }
                if role == "type" && matches!(kind, Kind::Target | Kind::Source | Kind::View) {
                    if let Some(relation) = self.relation(id, env, t) {
                        walk.relations.push(relation);
                    }
                }
                if matches!(
                    role.as_str(),
                    "base" | "world" | "shared" | "create" | "alias" | "type"
                ) {
                    let component = matches!(self.session.store.term(t), Term::Component { .. });
                    if !component && role != "base" && role != "type" {
                        continue;
                    }
                    if let Some((owner, bound)) = context(&mut self.session, t) {
                        let selected_kind = self.session.core.symbol(owner).kind();
                        let mut bound = bound;
                        if role == "base"
                            && !component
                            && let Some(instance) = self.session.store.environment_instance(env)
                        {
                            if matches!(
                                self.session.store.term(t),
                                Term::Bound { .. } | Term::Nominal { .. }
                            ) {
                                bound = self.session.store.owned_environment(bound, owner, vec![]);
                            }
                            bound = self
                                .session
                                .store
                                .component_environment(bound, owner, instance);
                            inherited.insert(bound);
                            let bases = self.retained.bases.entry((id, env)).or_default();
                            if !bases.contains(&(owner, bound)) {
                                bases.push((owner, bound));
                            }
                        }
                        if role == "world"
                            && component
                            && selected_kind == Kind::World
                            && worlds.insert(t)
                        {
                            walk.world_terms.push(t);
                            walk.worlds.push(self.selection(owner, bound));
                        }
                        if component && role == "alias" {
                            let mut path = self.path(env);
                            path.push(self.session.core.symbol(id).name.clone());
                            walk.aliases.push((self.path(bound), path));
                        }
                        if matches!(role.as_str(), "shared" | "world")
                            && let Term::Component { instance, .. } = *self.session.store.term(t)
                        {
                            let key = self.session.store.instance_key(instance);
                            let creator = self.session.store.creation_sites(key.creation).next();
                            if let Some(site) = creator {
                                let creator_env = key
                                    .role_owner
                                    .map(|parent| {
                                        let k = self.session.store.instance_key(parent);
                                        self.session.store.component_environment(
                                            k.environment,
                                            k.declaration,
                                            parent,
                                        )
                                    })
                                    .unwrap_or_else(|| self.session.store.empty_environment());
                                self.attachment(site, creator_env, self.path(bound), &mut walk);
                            }
                        }
                        if role == "create" {
                            self.attachment(id, env, self.path(bound), &mut walk);
                        }
                        if matches!(
                            selected_kind,
                            Kind::Module
                                | Kind::World
                                | Kind::Record
                                | Kind::Type
                                | Kind::ValueType
                                | Kind::Intent
                        ) {
                            self.queue.push_back((owner, bound, depth + 1));
                        }
                    }
                }
            }
            if kind == Kind::Target {
                let mut path = self.path(env);
                path.push(self.session.core.symbol(id).name.clone());
                self.attachment(id, env, path, &mut walk);
            }
        }
        self.queue.clear();
        self.view_cycles(&walk.calls);
        walk.calls.finish();
        if walk.worlds.is_empty() && self.errors.as_slice().len() == errors_before {
            self.fail(
                root,
                self.session.core.symbol(root).origin.node().unwrap(),
                "E_ANALYZE_NO_WORLD",
                "target must select a concrete world",
            );
        }
        walk
    }

    // A relation can be reached through executable use or a structural
    // dependency. Validate the owner in either case. Only executable uses
    // contribute access edges. The queue deduplicates concrete environments.
    fn schedule_relation(&mut self, relation: SymbolId, bound: EnvironmentId, depth: usize) {
        if let Some(instance) = self.session.store.environment_instance(bound) {
            if !self.retained.providers.contains(&instance) {
                self.retained.providers.push(instance);
            }
            let key = self.session.store.instance_key(instance);
            let env = self.session.store.component_environment(
                key.environment,
                key.declaration,
                instance,
            );
            self.queue.push_back((key.declaration, env, depth + 1));
        }
        self.queue.push_back((relation, bound, depth + 1));
    }

    fn owned_resource(&mut self, id: SymbolId, env: EnvironmentId, walk: &mut Walk) {
        let s = self.session.core.symbol(id);
        let at = s.origin.node().unwrap();
        let scope = s.members().unwrap_or(s.scope);
        let g = self.session.core.grammar();
        let identity = g
            .first(at, "resource_extent")
            .and_then(|n| g.first(n, "resource_body"))
            .and_then(|n| g.first(n, "identity_clause"))
            .and_then(|n| g.first(n, "type_ref"));
        let Some(ty) = identity else {
            self.fail(
                id,
                at,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "expected resource identity type",
            );
            return;
        };
        match self.session.resolve_scheduled(ty, scope, env) {
            Err(d) => self.record(id, d),
            Ok(t) => {
                if !matches!(
                    self.session.store.category(self.session.store.unalias(t)),
                    Some(Category::Type | Category::Intent)
                ) {
                    self.fail(id, ty, "E_TYPE", "expected a scalar identity type");
                    return;
                }
                let selected = self.selection(id, env);
                let mut key = selected.clone();
                key["name"] = json!("key");
                key["kind"] = json!("field");
                let handle = selected["reference_id"].as_str().unwrap().to_owned();
                let field = format!("{handle}:key");
                self.references
                    .composites
                    .insert(field.clone(), (handle, "key".to_owned()));
                key["reference_id"] = json!(field);
                walk.relations.push(json!({"relation":selected,"data_contracts":[{"fields":[{"name":"key","value_type":self.describe(t,0,&mut HashSet::new()),"selection":key}]}],"keys":[["identity","key"]]}));
            }
        }
    }

    fn field_modifiers(&self, node: &'a Value) -> &'a Value {
        self.session
            .core
            .grammar()
            .first(node, "field_block")
            .unwrap_or(node)
    }

    pub(super) fn check_inverse(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        t: TermId,
        site: &'a Value,
        fact: &Json,
    ) {
        let node = self.session.core.symbol(id).origin.node().unwrap();
        let g = self.session.core.grammar();
        if !nodes(self.field_modifiers(node))
            .any(|part| g.is(part, "field_modifier") && first_text(part) == Some("inverse"))
        {
            return;
        }
        if matches!(
            self.session.store.term(self.session.store.unalias(t)),
            Term::Variable { .. }
        ) {
            self.obligation(id, site, "inverse", None, fact);
            return;
        }
        self.relationship(id, env, t, 0, None);
    }

    fn relationship(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        t: TermId,
        depth: usize,
        walk: Option<&mut Walk>,
    ) {
        let node = self.session.core.symbol(id).origin.node().unwrap();
        let g = self.session.core.grammar();
        let mut target = t;
        let mut identity = g.is(node, "relationship_decl");
        let mut identity_type = None;
        let mut optional = false;
        loop {
            target = self.session.store.unalias(target);
            if let Term::Declared {
                target: inner,
                transparent: true,
                ..
            } = *self.session.store.term(target)
            {
                target = inner;
                continue;
            }
            let Some((family, arguments)) = self.builtin_application(target) else {
                break;
            };
            let Some(arg) = self.session.store.elements(arguments).next() else {
                break;
            };
            if Some(family) == self.session.core.intrinsic("optional") {
                optional = true;
                target = arg;
            } else if Some(family) == self.session.core.intrinsic("identity") {
                identity_type = Some(target);
                target = arg;
                identity = true;
                break;
            } else {
                break;
            }
        }
        let mut properties = json!({});
        let modifiers = self.field_modifiers(node);
        optional |= children(modifiers)
            .iter()
            .any(|v| matches!(v, Value::Token(t) if t.text == "optional"));
        for modifier in nodes(modifiers).filter(|part| g.is(part, "field_modifier")) {
            if let Some(key @ ("inverse" | "deletion" | "optional")) = first_text(modifier) {
                properties[key] = json!(
                    descendant_tokens(modifier)
                        .skip(1)
                        .map(|t| t.text.as_str())
                        .collect::<String>()
                );
            }
        }
        if !identity {
            if properties.get("inverse").is_some()
                && (walk.is_some()
                    || !self.session.store.contains_dependent(target)
                    || self.builtin_application(target).is_some())
            {
                self.fail(
                    id,
                    node,
                    "E_INVERSE_ROLE",
                    "inverse requires an identity relationship",
                );
            }
            return;
        }
        let Some(walk) = walk else {
            return;
        };
        if let Some((owner, bound)) = self.row(target, env)
            && self.session.core.symbol(owner).kind() == Kind::Target
            && !self.session.core.symbol(owner).is_keyless_resource()
        {
            self.schedule_relation(owner, bound, depth);
            self.retained.relationships.insert(
                (id, env),
                CheckedRelationship {
                    identity_type,
                    target: owner,
                    environment: bound,
                    inverse: properties["inverse"].as_str().map(str::to_owned),
                    deletion: properties["deletion"].as_str().map(str::to_owned),
                    optional,
                },
            );
            walk.relationships.push(json!({"field":self.selection(id,env),"target":self.selection(owner,bound),"properties":properties}));
        } else {
            self.fail(id, node, "E_TYPE", "expected a resource relationship");
        }
    }

    fn relation(&mut self, id: SymbolId, env: EnvironmentId, t: TermId) -> Option<Json> {
        let Some((row, bound)) = self.row(t, env) else {
            self.fail(
                id,
                self.session.core.symbol(id).origin.node()?,
                "E_TYPE",
                "expected a concrete record",
            );
            return None;
        };
        let mut fields = vec![];
        let members = self.session.core.symbol(row).members()?;
        let children: Vec<_> = self
            .session
            .core
            .names(members)
            .iter()
            .map(|(_, id)| id)
            .collect();
        for child in children {
            let field = self.session.core.symbol(child);
            if field.kind() != Kind::Field {
                continue;
            }
            let Some(ty) = field.declaration().and_then(|d| d.declared_type) else {
                continue;
            };
            match self.session.resolve_scheduled(ty,field.members().unwrap_or(field.scope),bound){
                Err(d)=>self.record(child,d),
                Ok(value)=>fields.push(json!({"name":self.session.core.symbol(child).name,"value_type":self.describe(value,0,&mut HashSet::new()),"selection":self.selection(child,bound)}))
            }
        }
        let node = self.session.core.symbol(id).origin.node()?;
        let keys = self.relation_keys(node);
        Some(
            json!({"relation":self.selection(id,env),"data_contracts":[{"row_type":self.selection(row,bound),"fields":fields}],"keys":keys}),
        )
    }

    fn relation_keys(&self, node: &Value) -> Vec<Vec<String>> {
        let mut keys = vec![];
        let mut stack = vec![node];
        while let Some(n) = stack.pop() {
            if matches!(
                self.session.core.grammar().rule(n),
                "identity_clause" | "unique_clause" | "collection_key"
            ) {
                keys.push(
                    descendant_tokens(n)
                        .map(|t| t.text.clone())
                        .collect::<Vec<_>>(),
                );
            } else {
                stack.extend(nodes(n));
            }
        }
        keys
    }
}
