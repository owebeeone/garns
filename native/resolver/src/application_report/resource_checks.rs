//! Resource contracts checked over scheduler-selected row and field types.
mod associated_targets;
mod calls;
mod collection_types;
mod constraints;
mod data_contracts;
mod data_rules;
mod enums;
mod expression_report;
mod generic;
mod interface_checks;
mod joins;
mod literals;
mod paths;
mod query;
mod query_projection;
mod query_report;
mod query_rows;
pub(crate) use query_report::{
    JoinEquality, JoinFact, LocalKey, ProjectionFact, QueryFact, QueryFieldFact, QueryLocalFact,
    QueryRowFact,
};
mod reads;
mod relations;
mod resource_fields;
pub(crate) use resource_fields::ResourceFieldFact;
mod target_contracts;
mod types;
use super::expressions::{LocalSlot, RuntimeChecker};
use super::*;
use crate::cst::{descendant_tokens, nodes, position};
use crate::declarations::kinds::Kind;
use crate::declarations::model::ScopeId;
use crate::templates::Term;

#[derive(Clone)]
pub(crate) struct ResourceFact<'a> {
    pub resource: TermId,
    pub row_type: Option<TermId>,
    pub identity_paths: Option<Vec<Vec<String>>>,
    pub constraints: Vec<&'a Value>,
    pub target_name: Option<(TermId, &'a Value)>,
    pub row_fields: Vec<ResourceFieldFact>,
    pub own_fields: Vec<ResourceFieldFact>,
    pub selectable_fields: Vec<TermId>,
}

#[derive(Clone)]
pub(crate) struct RelationFact {
    pub relation: TermId,
    pub row: TermId,
    pub row_environment: EnvironmentId,
    pub key: Vec<Vec<String>>,
    pub direct: Vec<TermId>,
    pub closure: Vec<TermId>,
    pub evidence: Json,
    pub forwarded_fields: Vec<TermId>,
    pub query_root: Option<usize>,
}

#[derive(Clone)]
pub(crate) struct TypeFact {
    pub carrier: TermId,
    pub validation_root: Option<usize>,
    pub validator: Option<TermId>,
    pub existence: Option<String>,
}

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn check_resource(&mut self, symbol: SymbolId, env: EnvironmentId) -> bool {
        if self.check_associated_target(symbol, env)
            || self.check_interface_type(symbol, env)
            || self.check_enum_type(symbol, env)
            || self.check_opaque_type(symbol, env)
            || self.check_data_type(symbol, env)
        {
            return true;
        }
        let view = self.session.core.symbol(symbol);
        let kind = view.kind();
        if !matches!(kind, Kind::Target | Kind::Source | Kind::View) {
            return false;
        }
        let Some(at) = view.origin.node() else {
            return true;
        };
        let scope = view.scope;
        let before = self.diagnostics.attempted_epoch();
        let pending_before = self.defer_epoch;
        if matches!(kind, Kind::Source | Kind::View)
            && self
                .relation_active
                .iter()
                .filter(|(active, _)| *active == symbol)
                .count()
                >= self.session.store.max_depth
        {
            self.resource_error(
                symbol,
                at,
                "E_DEPTH",
                "collection generic dependency expansion exceeds template depth",
            );
            return true;
        }
        if matches!(kind, Kind::Source | Kind::View) && !self.relation_active.insert((symbol, env))
        {
            self.resource_error(
                symbol,
                at,
                "E_COLLECTION_CYCLE",
                "cyclic source/view dependency",
            );
            return true;
        }
        let members = view.members();
        let typed = view.declaration().and_then(|d| d.declared_type);
        let grammar = self.session.core.grammar();
        let row = typed.and_then(|typed| self.resolve_type(typed, scope, env));
        let mut row_context = None;
        if let Some(row) = row {
            self.usage_type(symbol, env, row);
            if self.session.store.contains_dependent(row) {
                self.relation_deferred.insert((symbol, env));
                self.defer_reference(symbol, row, typed.unwrap_or(at), "<resource row>");
            } else if let Some((record, selected_env)) = self.resource_shape_context(row, env) {
                let record_env = if selected_env == self.session.store.empty_environment() {
                    self.session.declaration_environment(record, env)
                } else {
                    selected_env
                };
                if self.session.core.symbol(record).kind() == Kind::Record {
                    self.check(record, record_env);
                    row_context = self
                        .session
                        .core
                        .symbol(record)
                        .members()
                        .map(|scope| (scope, record_env));
                } else {
                    self.resource_error(
                        symbol,
                        at,
                        "E_COLLECTION_SHAPE",
                        "relation shape must be a record",
                    );
                }
            } else {
                self.resource_error(
                    symbol,
                    at,
                    "E_COLLECTION_SHAPE",
                    "relation shape must be a record",
                );
            }
        } else if typed.is_none() && kind != Kind::Target {
            self.resource_error(
                symbol,
                at,
                "E_COLLECTION_SHAPE",
                "relation requires a concrete record shape",
            );
        }
        if kind == Kind::Target {
            self.check_members(members, env);
            let (body, target_name) = self.check_target_header(symbol, env, at);
            let mut identity_paths = None;
            let mut identity_seen = false;
            let mut constraints = Vec::new();
            if let Some(body) = body {
                for clause in nodes(body) {
                    let clause_kind = grammar.rule(clause);
                    if matches!(
                        clause_kind,
                        "unique_clause" | "rule_decl" | "relationship_decl" | "use_field"
                    ) {
                        constraints.push(clause);
                    }
                    if clause_kind == "identity_clause" && !identity_seen {
                        identity_seen = true;
                        if let Some(paths) = grammar.first(clause, "path_list") {
                            identity_paths = Some(
                                nodes(paths)
                                    .filter_map(|path| relations::plain_path(self, path))
                                    .collect(),
                            );
                        }
                    }
                    match clause_kind {
                        "identity_clause" | "unique_clause" => {
                            if let Some(typed) = grammar.first(clause, "type_ref") {
                                if let Some(term) = self.resolve_type(typed, scope, env) {
                                    if self.session.store.contains_dependent(term) {
                                        self.defer_reference(
                                            symbol,
                                            term,
                                            typed,
                                            "<identity type>",
                                        );
                                    } else if !self.supported_resource_type(term) {
                                        self.unsupported(symbol, "native external identity type contract is not supported");
                                    }
                                }
                            }
                            if let Some(paths) = grammar.first(clause, "path_list") {
                                for path in nodes(paths) {
                                    if let Some(dependent) = row
                                        .filter(|row| self.session.store.contains_dependent(*row))
                                    {
                                        let first = descendant_tokens(path)
                                            .next()
                                            .map(|token| token.text.as_str())
                                            .unwrap_or("<identity path>");
                                        let own = members.is_some_and(|scope| {
                                            self.session
                                                .core
                                                .names(scope)
                                                .iter()
                                                .any(|(name, _)| name == first)
                                        });
                                        if !own {
                                            self.defer_reference(symbol, dependent, path, first);
                                            continue;
                                        }
                                    }
                                    self.resource_path(
                                        symbol,
                                        env,
                                        path,
                                        members.map(|scope| (scope, env)),
                                        row_context,
                                        false,
                                    );
                                }
                            }
                            for condition in nodes(clause).filter(|node| {
                                !matches!(
                                    grammar.rule(node),
                                    "path_list" | "type_ref" | "allocation_mode" | "name"
                                )
                            }) {
                                self.resource_condition(symbol, condition, scope, env, row);
                            }
                        }
                        "relationship_decl" | "use_field" => {}
                        "rule_decl" => {
                            for condition in
                                nodes(clause).filter(|node| grammar.rule(node) != "path")
                            {
                                self.resource_condition(symbol, condition, scope, env, row);
                            }
                        }
                        _ => self.unsupported(
                            symbol,
                            &format!(
                                "native resource clause {} is not yet checked",
                                grammar.rule(clause)
                            ),
                        ),
                    }
                }
            } else {
                self.unsupported(
                    symbol,
                    "native resource requires an explicit supported body",
                );
            }
            if self.diagnostics.attempted_epoch() == before
                && self.defer_epoch == pending_before
                && !self.relation_deferred.contains(&(symbol, env))
                && !self.callable_deferred.contains(&(symbol, env))
            {
                let Some(fields) = self.checked_relation_fields(symbol, env, row, at) else {
                    return true;
                };
                self.resource_facts.insert(
                    (symbol, env),
                    ResourceFact {
                        resource: fields.receiver,
                        row_type: row,
                        identity_paths,
                        constraints,
                        target_name,
                        row_fields: fields.row,
                        own_fields: fields.own,
                        selectable_fields: fields.selected,
                    },
                );
            }
        } else {
            if let Some(key) = grammar.first(at, "collection_key") {
                let mut seen = HashSet::new();
                if let Some(paths) = grammar.first(key, "path_list") {
                    for path in nodes(paths) {
                        let spelling = descendant_tokens(path)
                            .map(|t| t.text.as_str())
                            .collect::<String>();
                        if !seen.insert(spelling) {
                            self.resource_error(
                                symbol,
                                path,
                                "E_COLLECTION_KEY",
                                "duplicate collection key component",
                            );
                        }
                        self.resource_path(symbol, env, path, None, row_context, true);
                    }
                }
            } else {
                self.resource_error(symbol, at, "E_COLLECTION_KEY", "collection requires a key");
            }
            if let (Some(row), Some((_, row_env))) = (row, row_context) {
                self.relation_data(symbol, env, row, row_env, at, &mut HashSet::new());
                self.defer_collection_scope(symbol, env, at);
                if self.diagnostics.attempted_epoch() == before
                    && self.defer_epoch == pending_before
                    && !self.relation_deferred.contains(&(symbol, env))
                {
                    self.finish_relation(symbol, env, row, row_env, at);
                }
            }
            if self.defer_epoch > pending_before || self.callable_deferred.contains(&(symbol, env))
            {
                self.relation_deferred.insert((symbol, env));
            }
            if self.relation_facts.contains_key(&(symbol, env)) {
                self.relation_deferred.remove(&(symbol, env));
            }
            self.relation_active.remove(&(symbol, env));
        }
        if self.defer_epoch > pending_before {
            self.relation_deferred.insert((symbol, env));
        }
        true
    }

    fn resource_condition(
        &mut self,
        symbol: SymbolId,
        at: &'a Value,
        scope: ScopeId,
        env: EnvironmentId,
        row: Option<TermId>,
    ) {
        let mut checker = RuntimeChecker::new(self, symbol, scope, env);
        if let Some(row) = row {
            checker.locals.insert(
                "row".into(),
                LocalSlot {
                    syntax: at,
                    ty: row,
                },
            );
        }
        checker.expression(at);
    }

    pub(super) fn resource_error(
        &mut self,
        symbol: SymbolId,
        at: &Value,
        code: &'static str,
        message: &str,
    ) {
        let note = self.session.core.note(symbol);
        let mut diagnostic = error(code, message, &note.file);
        (diagnostic.line, diagnostic.column) = position(at);
        self.diagnostics.record(diagnostic);
    }
}
