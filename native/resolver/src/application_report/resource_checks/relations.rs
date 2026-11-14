//! Concrete single-input relation contracts and observed dependencies.
use super::*;

pub(super) use super::paths::plain_path;

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn relation_fact_for(
        &mut self,
        owner: SymbolId,
        owner_env: EnvironmentId,
        term: TermId,
        at: &'a Value,
    ) -> Option<RelationFact> {
        if self.session.store.contains_dependent(term) {
            self.defer_reference(owner, term, at, "<collection input>");
            self.callable_deferred.insert((owner, owner_env));
            return None;
        }
        let selected = self.context(term);
        if !selected.is_some_and(|(symbol, _)| {
            matches!(
                self.session.core.symbol(symbol).kind(),
                Kind::Target | Kind::Source | Kind::View
            )
        }) {
            self.resource_error(
                owner,
                at,
                "E_COLLECTION_FROM",
                "from needs a source, view or governed resource",
            );
            return None;
        }
        if selected.is_some_and(|(symbol, _)| {
            self.session.core.symbol(symbol).kind() == Kind::Target
                && self
                    .session
                    .core
                    .symbol(symbol)
                    .declaration()
                    .is_none_or(|declaration| declaration.declared_type.is_none())
        }) {
            self.resource_error(
                owner,
                at,
                "E_COLLECTION_SHAPE",
                "relation requires a concrete record shape",
            );
            return None;
        }
        if selected.is_some_and(|key| self.relation_active.contains(&key)) {
            self.resource_error(
                owner,
                at,
                "E_COLLECTION_CYCLE",
                "cyclic source/view dependency",
            );
            return None;
        }
        if selected.is_some_and(|key| self.relation_deferred.contains(&key)) {
            self.callable_deferred.insert((owner, owner_env));
            return None;
        }
        let result = self.relation_fact(term, at);
        if result.is_none() && selected.is_some_and(|key| self.relation_deferred.contains(&key)) {
            self.callable_deferred.insert((owner, owner_env));
        }
        result
    }

    pub(in crate::application_report) fn relation_fact(
        &mut self,
        term: TermId,
        at: &'a Value,
    ) -> Option<RelationFact> {
        let (symbol, env) = self.context(term)?;
        let kind = self.session.core.symbol(symbol).kind();
        if !matches!(kind, Kind::Target | Kind::Source | Kind::View) {
            self.resource_error(
                symbol,
                at,
                "E_COLLECTION_FROM",
                "from needs a source, view or governed resource",
            );
            return None;
        }
        if let Some(fact) = self.relation_facts.get(&(symbol, env)) {
            return Some(fact.clone());
        }
        if self.relation_active.contains(&(symbol, env)) {
            self.resource_error(
                symbol,
                at,
                "E_COLLECTION_CYCLE",
                "cyclic source/view dependency",
            );
            return None;
        }
        self.check(symbol, env);
        if kind == Kind::Target {
            let view = self.session.core.symbol(symbol);
            let typed = view.declaration()?.declared_type?;
            let scope = view.scope;
            let row = self.resolve_type(typed, scope, env)?;
            let (record, row_env) = self.resource_shape_context(row, env)?;
            if self.session.core.symbol(record).kind() != Kind::Record {
                return None;
            }
            let mut key = Vec::new();
            let node = self.session.core.symbol(symbol).origin.node()?;
            if let Some(body) = self
                .session
                .core
                .grammar()
                .first(node, "resource_extent")
                .and_then(|n| self.session.core.grammar().first(n, "resource_body"))
            {
                for clause in
                    nodes(body).filter(|n| self.session.core.grammar().rule(n) == "identity_clause")
                {
                    if let Some(paths) = self.session.core.grammar().first(clause, "path_list") {
                        key.extend(nodes(paths).filter_map(|p| plain_path(self, p)));
                    }
                }
            }
            return Some(RelationFact {
                relation: term,
                row,
                row_environment: if row_env == self.session.store.empty_environment() {
                    env
                } else {
                    row_env
                },
                key,
                direct: vec![],
                closure: vec![],
                evidence: Json::Null,
                forwarded_fields: Vec::new(),
                query_root: None,
            });
        }
        self.relation_facts.get(&(symbol, env)).cloned()
    }

    pub(super) fn finish_relation(
        &mut self,
        symbol: SymbolId,
        env: EnvironmentId,
        row: TermId,
        row_env: EnvironmentId,
        at: &'a Value,
    ) {
        let before = self.diagnostics.attempted_epoch();
        let pending = self.defer_epoch;
        let view = self.session.core.symbol(symbol);
        let kind = view.kind();
        let scope = view.scope;
        let contextual = view.declaration().is_some_and(|declaration| {
            declaration
                .modifiers
                .contains(crate::declarations::kinds::Modifier::Contextual)
        });
        let g = self.session.core.grammar();
        let Some(name) = g.first(at, "name") else {
            return;
        };
        let Some(relation) = self.resolve(name, scope, env) else {
            return;
        };
        let Some(key_node) = g
            .first(at, "collection_key")
            .and_then(|n| g.first(n, "path_list"))
        else {
            return;
        };
        let key = nodes(key_node)
            .filter_map(|p| plain_path(self, p))
            .collect::<Vec<_>>();
        self.relation_data(symbol, env, row, row_env, at, &mut HashSet::new());
        let mut direct = Vec::new();
        let mut query_fact = None;
        let mut authorities = Vec::new();
        if kind == Kind::View {
            let start = self.runtime_facts.len();
            for authority in g.named(at, "authority_section") {
                let start_epoch = self.diagnostics.attempted_epoch();
                let start_defer = self.defer_epoch;
                let mut checker = RuntimeChecker::new(self, symbol, scope, env);
                let mut roots = Vec::new();
                for condition in nodes(authority) {
                    if let Some((_, root)) = checker.collection_boolean(condition) {
                        roots.push(root);
                    }
                }
                if checker.state.diagnostics.attempted_epoch() == start_epoch
                    && checker.state.defer_epoch == start_defer
                {
                    let boolean = checker.builtin("Boolean");
                    authorities.push(checker.fact(authority, boolean, roots, None, None).1);
                }
            }
            if let Some(block) = g.first(at, "query_block") {
                let mut checker = RuntimeChecker::new(self, symbol, scope, env);
                query_fact = checker.relation_query(block, Some(row), &key);
                for fact in &self.runtime_facts[start..] {
                    if fact.owner == symbol && fact.environment == env {
                        if let Some(reference) = fact.reference {
                            direct.push(reference);
                        }
                    }
                }
            } else {
                self.resource_error(
                    symbol,
                    at,
                    "E_COLLECTION_QUERY",
                    "view requires one from query",
                );
            }
        }
        direct = self.relation_roots(&direct);
        let closure = self.relation_closure(&direct, at);
        if kind == Kind::View && !contextual && closure.iter().any(|root| self.context_root(*root))
        {
            self.resource_error(
                symbol,
                at,
                "E_VIEW_CONTEXT",
                "view reads caller context and must be contextual",
            );
        }
        let asserted = self.relation_assertion(symbol, env, at, &closure);
        if self.diagnostics.attempted_epoch() != before
            || self.defer_epoch != pending
            || (kind == Kind::View && query_fact.is_none())
        {
            return;
        }
        let data_contracts =
            self.collection_data_contracts(symbol, row, row_env, at, &mut HashSet::new());
        if self.diagnostics.attempted_epoch() != before || self.defer_epoch != pending {
            return;
        }
        let Some(fields) = self.checked_relation_fields(symbol, env, Some(row), at) else {
            return;
        };
        let selected = self.describe(relation);
        let shape = self.resource_shape_type(row, row_env);
        let output = self.describe(shape);
        let declared_output = self.describe_authored_type(row);
        let dependencies = self.dependency_evidence(&direct);
        let dependency_closure = self.dependency_evidence(&closure);
        let mut evidence = json!({"relation":selected,"output":output,"declared_output":declared_output,"key":key,"read_only":true,"analysis":"concrete","contextual":contextual,"direct_dependencies":dependencies,"dependency_closure":dependency_closure,"fully_instantiated":true,"data_contracts":data_contracts});
        if kind == Kind::Source {
            evidence["provider"] = json!({"binding_required":true,"complete_snapshots":true,"port":selected,"contract":"snapshot-change-handoff"});
            let note = self.session.core.note(symbol);
            self.external_bindings.push(json!({"kind":"source provider requirement","name":self.session.core.symbol(symbol).name,"relation":selected,"file":note.file,"line":note.line}));
        } else {
            let mut helpers = Vec::new();
            let mut seen = HashSet::new();
            for root in &direct {
                helpers.extend(self.collection_helpers(*root, at, &mut seen));
            }
            if self.diagnostics.attempted_epoch() != before || self.defer_epoch != pending {
                return;
            }
            evidence["helpers"] = json!(helpers);
            evidence["asserted_dependencies"] = json!(asserted);
            let Some((_, root)) = query_fact else {
                return;
            };
            let Some(query) = self.portable_query(root) else {
                return;
            };
            evidence["query"] = query;
            let mut authority_trees = Vec::new();
            for root in authorities {
                let Some(tree) = self.portable_expression(root) else {
                    return;
                };
                authority_trees.push(tree);
            }
            evidence["authorities"] = json!(authority_trees);
        }
        if self.diagnostics.attempted_epoch() != before || self.defer_epoch != pending {
            return;
        }
        self.relation_checks.push(evidence.clone());
        self.relation_facts.insert(
            (symbol, env),
            RelationFact {
                relation,
                row,
                row_environment: row_env,
                key,
                direct,
                closure,
                evidence,
                forwarded_fields: fields.selected,
                query_root: query_fact.map(|(_, root)| root),
            },
        );
    }

    pub(super) fn relation_closure(&mut self, direct: &[TermId], at: &'a Value) -> Vec<TermId> {
        let mut closure = direct.to_vec();
        let mut index = 0;
        while index < closure.len() {
            let root = closure[index];
            index += 1;
            if let Some((selected, selected_env)) = self.context(root) {
                let kind = self.session.core.symbol(selected).kind();
                let nested = if matches!(kind, Kind::Source | Kind::View) {
                    self.relation_fact(root, at)
                        .map(|fact| fact.closure)
                        .unwrap_or_default()
                } else if matches!(
                    kind,
                    Kind::Function
                        | Kind::Predicate
                        | Kind::Policy
                        | Kind::Derived
                        | Kind::Query
                        | Kind::Question
                ) {
                    self.callable_result(selected, selected_env, at);
                    let references = self
                        .runtime_facts
                        .iter()
                        .filter(|fact| fact.owner == selected && fact.environment == selected_env)
                        .filter_map(|fact| fact.reference)
                        .collect::<Vec<_>>();
                    self.relation_roots(&references)
                } else {
                    Vec::new()
                };
                for nested in nested {
                    if !closure.contains(&nested) {
                        closure.push(nested);
                    }
                }
            }
        }
        closure.retain(|root| {
            self.context(*root).is_some_and(|(symbol, _)| {
                !matches!(
                    self.session.core.symbol(symbol).kind(),
                    Kind::Function
                        | Kind::Predicate
                        | Kind::Policy
                        | Kind::Derived
                        | Kind::Query
                        | Kind::Question
                )
            })
        });
        closure
    }

    pub(super) fn context_root(&mut self, term: TermId) -> bool {
        self.context(term).is_some_and(|(symbol, _)| {
            let view = self.session.core.symbol(symbol);
            view.kind() == Kind::Context
                || (view.kind() == Kind::Host
                    && view.origin.node().is_some_and(|node| {
                        descendant_tokens(node)
                            .take(2)
                            .map(|t| t.text.as_str())
                            .collect::<Vec<_>>()
                            == vec!["requires", "context"]
                    }))
        })
    }

    fn pure_port(&mut self, term: TermId) -> bool {
        self.context(term).is_some_and(|(symbol, _)| {
            let view = self.session.core.symbol(symbol);
            view.kind() == Kind::Host
                && view.origin.node().is_some_and(|node| {
                    descendant_tokens(node)
                        .take(2)
                        .map(|t| t.text.as_str())
                        .collect::<Vec<_>>()
                        == vec!["requires", "pure"]
                })
        })
    }

    pub(super) fn relation_roots(&mut self, references: &[TermId]) -> Vec<TermId> {
        let mut result = Vec::new();
        for &term in references {
            let normal = self.context(term).is_some_and(|(symbol, _)| {
                matches!(
                    self.session.core.symbol(symbol).kind(),
                    Kind::Target
                        | Kind::Source
                        | Kind::View
                        | Kind::Function
                        | Kind::Predicate
                        | Kind::Policy
                        | Kind::Derived
                        | Kind::Query
                        | Kind::Question
                )
            });
            if (normal || self.context_root(term) || self.pure_port(term))
                && !result.contains(&term)
            {
                result.push(term);
            }
        }
        result
    }

    pub(in crate::application_report) fn dependency_evidence(
        &mut self,
        roots: &[TermId],
    ) -> Vec<Json> {
        roots
            .iter()
            .map(|&root| {
                let selected = self.describe(root);
                let category = if self.context_root(root) {
                    "context".into()
                } else if selected["kind"] == "target" {
                    "resource".into()
                } else {
                    selected["kind"].clone()
                };
                json!({"root":selected,"category":category})
            })
            .collect()
    }

    pub(in crate::application_report) fn relation_assertion(
        &mut self,
        symbol: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        inferred: &[TermId],
    ) -> Vec<Json> {
        let g = self.session.core.grammar();
        let Some(clause) = g.first(at, "depends_clause") else {
            return vec![];
        };
        let scope = self
            .session
            .core
            .symbol(symbol)
            .members()
            .unwrap_or(self.session.core.symbol(symbol).scope);
        let mut declared = Vec::new();
        let mut covered = Vec::new();
        for path in g.named(clause, "path") {
            let Some(term) = self.resolve(path, scope, env) else {
                continue;
            };
            if self.relation_roots(&[term]).is_empty() {
                self.resource_error(
                    symbol,
                    path,
                    "E_DEPENDS_ROOT",
                    "depends needs a relation, context or callable root",
                );
                continue;
            }
            declared.push(self.describe(term));
            covered.push(term);
            covered.extend(self.relation_closure(&[term], path));
            if let Some((root, _)) = self.context(term) {
                if matches!(
                    self.session.core.symbol(root).kind(),
                    Kind::Source | Kind::View
                ) {
                    if let Some(fact) = self.relation_fact(term, path) {
                        covered.extend(fact.closure);
                    }
                }
            }
        }
        if inferred.iter().any(|root| {
            !covered
                .iter()
                .any(|other| self.session.store.equivalent(*root, *other))
        }) {
            self.resource_error(
                symbol,
                clause,
                "E_DEPENDS_MISSING",
                "depends omits inferred roots",
            );
        }
        declared
    }
}
