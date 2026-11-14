//! Semantic naming inputs from the active native scheduler, with source routes
//! kept separately from concrete object identity. Policy lives in the consumer.
mod portable;

use super::*;
use crate::cst::{child_tokens, descendant_tokens, nodes, position};
use crate::declarations::kinds::Kind;
use std::collections::{BTreeMap, HashMap};

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn check_naming_declaration(
        &mut self,
        symbol: SymbolId,
        _env: EnvironmentId,
    ) -> bool {
        if self.session.core.symbol(symbol).kind() == Kind::Store {
            let view = self.session.core.symbol(symbol);
            let Some(at) = view.origin.node() else {
                return true;
            };
            let grammar = self.session.core.grammar();
            let strings = grammar
                .first(at, "backend_constructor")
                .map(|constructor| {
                    child_tokens(constructor)
                        .filter(|token| grammar.parser().symbol(token.kind) == "STRING")
                        .filter_map(|token| serde_json::from_str::<String>(&token.text).ok())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            if strings.len() != 2 {
                self.unsupported(symbol, "store requires a backend selector and version");
                return true;
            }
            let note = self.session.core.note(symbol);
            let binding = json!({"kind":"backend selector","name":strings[0],"file":note.file,"line":note.line,
                "version":strings[1],"version_validated":false});
            if !self.external_bindings.contains(&binding) {
                self.external_bindings.push(binding);
            }
            return true;
        }
        if self.session.core.symbol(symbol).kind() != Kind::Renamer {
            return false;
        }
        true
    }

    pub(super) fn naming_orphans(&mut self) {
        if self.analysis_mode {
            return;
        }
        for symbol in self.session.core.declared().to_vec() {
            if self.session.core.symbol(symbol).kind() != Kind::Renamer {
                continue;
            }
            if !self.analysis_mode && !self.naming_consumed.contains(&symbol) {
                let note = self.session.core.note(symbol);
                let mut diagnostic = error(
                    "E_RENAMER_CONTEXT",
                    "renamer validation requires selection by a concrete deployment",
                    &note.file,
                );
                diagnostic.line = note.line;
                diagnostic.column = note.column;
                self.diagnostics.record(diagnostic);
            }
        }
    }

    pub(super) fn naming_selection(
        &mut self,
        target: &str,
        selected: &crate::application::Selection,
    ) {
        if self.session.core.symbol(selected.symbol).kind() != Kind::Deployment {
            return;
        }
        let request = (target.to_owned(), self.naming_identity(selected.term));
        if !self.naming_requests.insert(request) {
            return;
        }
        let root = self.session.core.symbol(selected.symbol);
        let Some(scope) = root.members() else {
            return;
        };
        let Some(at) = root.origin.node() else {
            return;
        };
        let renamer_names = self
            .session
            .core
            .names(scope)
            .iter()
            .filter(|(_, member)| {
                matches!(
                    self.session.core.symbol(*member).kind(),
                    Kind::Renamer | Kind::NameAlias
                )
            })
            .map(|(name, _)| name.to_owned())
            .collect::<Vec<_>>();
        let mut renamers = BTreeMap::new();
        // Renamers are explicitly selected direct members. Inherited consumer
        // configuration supplies worlds/stores without activating its renamer.
        for name in renamer_names {
            match self.session.resolve_member_scheduled(
                selected.term,
                &name,
                at,
                scope,
                selected.environment,
            ) {
                Ok(candidate) => {
                    if let Some((member, _)) = self.context(candidate) {
                        if self.session.core.symbol(member).kind() == Kind::Renamer {
                            renamers.insert(member, candidate);
                        }
                    }
                }
                Err(diagnostic) => self.diagnostics.record(diagnostic),
            }
        }
        self.naming_consumed.extend(renamers.keys().copied());
        if renamers.len() > 1 {
            let note = self.session.core.note(selected.symbol);
            let mut diagnostic = error(
                "E_RENAMER_AMBIGUOUS",
                "deployment contains multiple distinct renamers",
                &note.file,
            );
            diagnostic.line = note.line;
            diagnostic.column = note.column;
            self.diagnostics.record(diagnostic);
            return;
        }
        let Some((&renamer, _)) = renamers.first_key_value() else {
            return;
        };
        let mut store_names = std::collections::BTreeSet::new();
        for &(_, symbol, _) in &selected.consumers {
            if let Some(members) = self.session.core.symbol(symbol).members() {
                for (name, member) in self.session.core.names(members).iter() {
                    if self.session.core.symbol(member).kind() == Kind::Store {
                        store_names.insert(name.to_owned());
                    }
                }
            }
        }
        let mut stores = BTreeMap::new();
        // Resolve each inherited name on the actual consuming deployment, so
        // a local store declaration replaces the inherited declaration by name.
        for name in store_names {
            let candidate = match self.session.resolve_member_scheduled(
                selected.term,
                &name,
                at,
                scope,
                selected.environment,
            ) {
                Ok(candidate) => candidate,
                Err(diagnostic) => {
                    self.diagnostics.record(diagnostic);
                    continue;
                }
            };
            let Some((member, _)) = self.context(candidate) else {
                continue;
            };
            let view = self.session.core.symbol(member);
            if view.kind() != Kind::Store {
                continue;
            }
            if let Some(constructor) = view.origin.node().and_then(|node| {
                self.session
                    .core
                    .grammar()
                    .first(node, "backend_constructor")
            }) {
                let strings = child_tokens(constructor)
                    .filter(|token| {
                        self.session.core.grammar().parser().symbol(token.kind) == "STRING"
                    })
                    .filter_map(|token| serde_json::from_str::<Json>(&token.text).ok())
                    .collect::<Vec<_>>();
                stores.insert(member, strings);
            }
        }
        let inventory_diagnostics = self.diagnostics.as_slice().len();
        let inventory_obligations = self.obligations.len();
        let mut inventory_valid = true;
        let mut facts = portable::Facts::default();
        let mut objects = HashMap::new();
        let mut paths = BTreeMap::new();
        for (world, route) in &selected.world_routes {
            self.check_selected_component(*world);
            let mut path = vec![target.to_owned()];
            path.extend(route.iter().cloned());
            self.naming_visit(
                *world,
                path,
                Vec::new(),
                &mut HashSet::new(),
                &mut objects,
                &mut paths,
                &mut inventory_valid,
                &mut facts,
            );
        }
        let view = self.session.core.symbol(renamer);
        let Some(at) = view.origin.node() else {
            return;
        };
        let syntax = naming_syntax(self.session.core.grammar(), at);
        let renamer_name = view.name.clone();
        let source = self.session.core.note(renamer);
        let deployment = self.session.core.note(selected.symbol);
        let instance = self.naming_instance(selected.environment);
        let mut objects = objects.into_values().collect::<Vec<_>>();
        objects.sort_by(|left, right| left["path"].as_str().cmp(&right["path"].as_str()));
        self.naming_inputs.push(json!({"target":target,"renamer":renamer_name,"source":source.file,"syntax":syntax,
            "deployment_source":deployment.file,"deployment_instance":instance,
            "deployment_note":{"file":deployment.file,"line":deployment.line,"column":deployment.column,"declaration":deployment.declaration},
            "stores":stores.into_values().collect::<Vec<_>>(),"bound":!self.session.store.contains_dependent(selected.term),
            "objects":objects,"paths":paths,"portable_facts":facts.nodes,
            "inventory_valid":inventory_valid && self.diagnostics.as_slice().len() == inventory_diagnostics && self.obligations.len() == inventory_obligations}));
        let mut diagnostic = error(
            "E_NATIVE_NAMING_PENDING",
            "native naming inventory requires application naming policy reconciliation",
            &source.file,
        );
        diagnostic.line = source.line;
        diagnostic.column = source.column;
        self.diagnostics.record(diagnostic);
    }

    fn naming_identity(&mut self, term: TermId) -> String {
        let Some((symbol, env)) = self.context(term) else {
            return format!("{term:?}");
        };
        let mut formals = self.session.core.symbol(symbol).formals.clone();
        let mut scope = Some(self.session.core.symbol(symbol).scope);
        while let Some(current) = scope {
            let view = self.session.core.scope(current);
            if let crate::declarations::model::ScopeRole::Owned(owner) = view.role {
                formals.extend(self.session.core.symbol(owner).formals.iter().copied());
            }
            scope = view.parent;
        }
        formals.sort_unstable();
        formals.dedup();
        let bindings = formals
            .into_iter()
            .filter_map(|formal| {
                self.session
                    .store
                    .binding(env, formal)
                    .map(|value| (formal, self.session.store.unalias(value)))
            })
            .collect::<Vec<_>>();
        format!(
            "{symbol:?}:{:?}:{bindings:?}",
            self.session.store.environment_instance(env)
        )
    }

    fn naming_add(
        &mut self,
        term: TermId,
        path: &[String],
        kind: &str,
        owner: Option<&str>,
        objects: &mut HashMap<String, Json>,
        paths: &mut BTreeMap<String, String>,
        facts: &mut portable::Facts,
    ) -> String {
        let key = if let Some(owner) = owner {
            format!("field:{owner}:{}", path.last().unwrap())
        } else {
            format!("relation:{}", self.naming_identity(term))
        };
        let text = path.join(".");
        paths.insert(text.clone(), key.clone());
        if let Some(item) = objects.get_mut(&key) {
            if text.as_str() < item["path"].as_str().unwrap() {
                item["path"] = json!(text);
            }
        } else {
            let selection = Json::Null;
            let portable = self.naming_portable(term, None, None, facts);
            objects.insert(
                key.clone(),
                json!({"key":key,"path":text,"kind":kind,"owner":owner,"selection":selection,"portable_selection":portable}),
            );
        }
        key
    }

    fn naming_visit(
        &mut self,
        term: TermId,
        path: Vec<String>,
        provenance: Vec<Json>,
        active: &mut HashSet<String>,
        objects: &mut HashMap<String, Json>,
        paths: &mut BTreeMap<String, String>,
        inventory_valid: &mut bool,
        facts: &mut portable::Facts,
    ) {
        let identity = self.naming_identity(term);
        if !active.insert(identity.clone()) {
            return;
        }
        let Some((symbol, env)) = self.context(term) else {
            *inventory_valid = false;
            return;
        };
        if !self.composition_validated.contains(&(symbol, env)) {
            *inventory_valid = false;
            return;
        }
        let view = self.session.core.symbol(symbol);
        let Some(at) = view.origin.node() else {
            *inventory_valid = false;
            return;
        };
        let Some(scope) = view.members() else {
            *inventory_valid = false;
            return;
        };
        let mut names = self
            .session
            .core
            .names(scope)
            .iter()
            .filter(|(_, child)| {
                matches!(
                    self.session.core.symbol(*child).kind(),
                    Kind::Target
                        | Kind::Instance
                        | Kind::Shared
                        | Kind::NameAlias
                        | Kind::Parameter
                )
            })
            .map(|(name, _)| name.to_owned())
            .collect::<Vec<_>>();
        names.sort();
        for name in names {
            let resolved = self
                .session
                .resolve_member_scheduled(term, &name, at, scope, env);
            let member = match resolved {
                Ok(member) => member,
                Err(diagnostic) => {
                    *inventory_valid = false;
                    self.diagnostics.record(diagnostic);
                    continue;
                }
            };
            let Some((child, child_env)) = self.context(member) else {
                continue;
            };
            let mut child_path = path.clone();
            child_path.push(name);
            if self.session.core.symbol(child).kind() == Kind::Target {
                self.check(child, child_env);
                let key =
                    self.naming_add(member, &child_path, "relation", None, objects, paths, facts);
                if let Some(item) = objects.get_mut(&key) {
                    let fact = item["portable_selection"].as_str().unwrap();
                    let notes = facts.nodes.get_mut(fact).unwrap()["provenance"]
                        .as_array_mut()
                        .unwrap();
                    for note in &provenance {
                        if !notes.contains(note) {
                            notes.push(note.clone());
                        }
                    }
                }
                {
                    let mut fields = BTreeMap::new();
                    if self
                        .session
                        .core
                        .symbol(child)
                        .declaration()
                        .and_then(|d| d.declared_type)
                        .is_some()
                    {
                        if let Some(row_term) = self.relation_fact(member, at).map(|fact| fact.row)
                        {
                            let row_term = self.resource_shape_type(row_term, child_env);
                            if let Some((row, _)) = self.context(row_term) {
                                if let Some(members) = self.session.core.symbol(row).members() {
                                    for (name, field) in self.session.core.names(members).iter() {
                                        if self.session.core.symbol(field).kind() == Kind::Field {
                                            fields.insert(name.to_owned(), ());
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if let Some(members) = self.session.core.symbol(child).members() {
                        for (name, field) in self.session.core.names(members).iter() {
                            if self.session.core.symbol(field).kind() == Kind::Field {
                                fields.insert(name.to_owned(), ());
                            }
                        }
                    }
                    let grammar = self.session.core.grammar();
                    let identity = self
                        .session
                        .core
                        .symbol(child)
                        .origin
                        .node()
                        .and_then(|node| grammar.first(node, "resource_extent"))
                        .and_then(|extent| {
                            grammar
                                .first(extent, "conformed_resource_extent")
                                .or(Some(extent))
                        })
                        .and_then(|extent| grammar.first(extent, "resource_body"))
                        .and_then(|body| grammar.first(body, "identity_clause"));
                    if identity.is_some_and(|node| grammar.first(node, "type_ref").is_some()) {
                        fields.insert("key".to_owned(), ());
                    }
                    for name in fields.keys() {
                        if name == "key" {
                            if let Some(identity) =
                                identity.filter(|node| grammar.first(node, "type_ref").is_some())
                            {
                                let mut field_path = child_path.clone();
                                field_path.push(name.clone());
                                self.naming_synthetic_key(
                                    member,
                                    child_env,
                                    identity,
                                    &field_path,
                                    &key,
                                    objects,
                                    paths,
                                    facts,
                                );
                                continue;
                            }
                        }
                        match self
                            .session
                            .resolve_member_scheduled(member, name, at, scope, env)
                        {
                            Ok(field) => {
                                let mut field_path = child_path.clone();
                                field_path.push(name.clone());
                                let field_key = self.naming_add(
                                    field,
                                    &field_path,
                                    "field",
                                    Some(&key),
                                    objects,
                                    paths,
                                    facts,
                                );
                                let portable = self.naming_portable(
                                    field,
                                    Some(child_env),
                                    Some(member),
                                    facts,
                                );
                                facts.nodes.get_mut(&portable).unwrap()["role_owner"] =
                                    objects[&key]["portable_selection"].clone();
                                objects.get_mut(&field_key).unwrap()["portable_selection"] =
                                    json!(portable);
                            }
                            Err(diagnostic) => {
                                *inventory_valid = false;
                                self.diagnostics.record(diagnostic);
                            }
                        }
                    }
                }
            } else if matches!(
                self.session.core.symbol(child).kind(),
                Kind::Module | Kind::World
            ) && self.session.store.environment_instance(child_env).is_some()
            {
                let mut notes = provenance.clone();
                if let Some(formal) = self
                    .session
                    .core
                    .names(scope)
                    .get(child_path.last().unwrap())
                {
                    if self.session.core.symbol(formal).kind() == Kind::Parameter {
                        for note in self.naming_binding_notes(term, formal) {
                            if !notes.contains(&note) {
                                notes.push(note);
                            }
                        }
                    }
                }
                self.naming_visit(
                    member,
                    child_path,
                    notes,
                    active,
                    objects,
                    paths,
                    inventory_valid,
                    facts,
                );
            }
        }
        let edges = self
            .session
            .completed_composition_edges(term)
            .unwrap_or(&[])
            .to_vec();
        for edge in edges {
            if let Some(alias) = edge.alias {
                let mut child_path = path.clone();
                child_path.push(alias);
                self.naming_visit(
                    edge.target,
                    child_path,
                    provenance.clone(),
                    active,
                    objects,
                    paths,
                    inventory_valid,
                    facts,
                );
            } else if edge.shared {
                // Unnamed shared inheritance retains the authored provider route.
                let body = self
                    .session
                    .core
                    .grammar()
                    .first(at, "module_body")
                    .unwrap_or(at);
                let grammar = self.session.core.grammar();
                for clause in nodes(body).filter(|node| grammar.is(node, "shared_inherit")) {
                    if grammar.first(clause, "name").is_none() {
                        if let Some(provider) = grammar.first(clause, "path") {
                            let actual = match self.session.resolve_scheduled(provider, scope, env)
                            {
                                Ok(actual) => actual,
                                Err(diagnostic) => {
                                    self.diagnostics.record(diagnostic);
                                    continue;
                                }
                            };
                            if self.naming_identity(actual) != self.naming_identity(edge.target) {
                                continue;
                            }
                            let mut child_path = path.clone();
                            child_path.extend(
                                descendant_tokens(provider)
                                    .filter(|t| t.text != ".")
                                    .map(|t| t.text.clone()),
                            );
                            self.naming_visit(
                                edge.target,
                                child_path,
                                provenance.clone(),
                                active,
                                objects,
                                paths,
                                inventory_valid,
                                facts,
                            );
                        }
                    }
                }
            }
        }
        active.remove(&identity);
    }
}

fn naming_syntax(grammar: crate::cst::Grammar<'_>, at: &Value) -> Json {
    let (line, column) = position(at);
    match at {
        Value::Token(token) => {
            json!({"token":grammar.rule(at),"text":token.text,"line":line,"column":column})
        }
        Value::Tree(node) => {
            json!({"node":grammar.rule(at),"children":node.children.iter().map(|child| naming_syntax(grammar, child)).collect::<Vec<_>>(),"line":line,"column":column})
        }
    }
}
