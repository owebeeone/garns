//! Record bodies and declared conformance use the scheduler's type contracts.
use super::*;
use crate::cst::nodes;

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn check_record(&mut self, symbol: SymbolId, environment: EnvironmentId) {
        let view = self.session.core.symbol(symbol);
        let Some(at) = view.origin.node() else {
            return;
        };
        let scope = view.scope;
        let members = view.members();
        let grammar = self.session.core.grammar();
        let extent = grammar.first(at, "record_extent").unwrap_or(at);
        let conformed = grammar.first(extent, "conformed_record_extent");
        if let Some(expected_syntax) = grammar.first(extent, "type_ref") {
            if let Some(expected) = self.resolve_type(expected_syntax, scope, environment) {
                self.usage_type(symbol, environment, expected);
                if self.session.store.contains_dependent(expected) {
                    self.defer_reference(symbol, expected, expected_syntax, "<record conformance>");
                } else if let Some(name) = grammar.first(at, "name") {
                    if let Some(actual) = self.resolve(name, scope, environment) {
                        if let Err(mut diagnostic) = self.session.admit_compatible_scheduled(
                            actual,
                            expected,
                            extent,
                            scope,
                            environment,
                        ) {
                            if diagnostic.code == "E_CONSTRAINT" {
                                diagnostic.code = "E_CONFORMANCE";
                                diagnostic.message =
                                    "unsatisfied declared record conformance".into();
                            }
                            self.diagnostics.record(diagnostic);
                        }
                    }
                }
            }
        }
        let container = conformed.unwrap_or(extent);
        if grammar.first(container, "field_block").is_some() {
            self.unsupported(
                symbol,
                "native record conformance field refinements are not yet checked",
            );
        }
        let body = if grammar.rule(container) == "structural_type"
            || (grammar.rule(container) == "object_literal" && nodes(container).next().is_none())
        {
            Some(container)
        } else {
            grammar.first(container, "record_body")
        };
        if let Some(body) = body {
            let collected = self.member_nodes(members);
            for clause in nodes(body) {
                if grammar.rule(clause) == "rule_decl" {
                    self.check_record_rule(symbol, environment, clause);
                    continue;
                }
                if !collected.contains(&(clause as *const Value as usize)) {
                    self.unsupported(
                        symbol,
                        &format!(
                            "native report does not check record clause {}",
                            grammar.rule(clause)
                        ),
                    );
                }
            }
        } else {
            self.unsupported(symbol, "native reports require an explicit record body");
        }
        self.check_members(members, environment);
    }

    fn check_record_rule(&mut self, owner: SymbolId, environment: EnvironmentId, at: &'a Value) {
        let view = self.session.core.symbol(owner);
        let scope = view.members().unwrap_or(view.scope);
        let grammar = self.session.core.grammar();
        let mut checker = super::expressions::RuntimeChecker::new(self, owner, scope, environment);
        for clause in nodes(at) {
            if grammar.rule(clause) == "path" {
                checker.state.resolve(clause, scope, environment);
                checker.state.unsupported(
                    owner,
                    "native record rule timing contracts are not yet checked",
                );
            } else {
                checker.boolean(clause);
            }
        }
    }
}
