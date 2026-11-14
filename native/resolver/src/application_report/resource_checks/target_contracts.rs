//! Target conformance uses the retained structural admission task.
use super::*;

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn check_target_header(
        &mut self,
        symbol: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
    ) -> (Option<&'a Value>, Option<(TermId, &'a Value)>) {
        let g = self.session.core.grammar();
        let scope = self.session.core.symbol(symbol).scope;
        let Some(extent) = g.first(at, "resource_extent") else {
            return (None, None);
        };
        let mut target_name = None;
        let conformed = g.first(extent, "conformed_resource_extent");
        if let Some(expected_syntax) = g.first(extent, "type_ref") {
            if let Some(expected) = self.resolve_type(expected_syntax, scope, env) {
                if self.session.store.contains_dependent(expected) {
                    self.defer_reference(
                        symbol,
                        expected,
                        expected_syntax,
                        "<resource conformance>",
                    );
                } else if let Some(name) = g.first(at, "name") {
                    if let Some(actual) = self.resolve(name, scope, env) {
                        if let Err(mut diagnostic) = self
                            .session
                            .admit_compatible_scheduled(actual, expected, extent, scope, env)
                        {
                            if diagnostic.code == "E_CONSTRAINT" {
                                diagnostic.code = "E_CONFORMANCE";
                                diagnostic.message =
                                    "unsatisfied declared resource conformance".into();
                            }
                            self.diagnostics.record(diagnostic);
                        }
                    }
                }
            }
        }
        let container = conformed.unwrap_or(extent);
        if g.first(container, "field_block").is_some() {
            self.unsupported(
                symbol,
                "native resource conformance field refinements are not yet checked",
            );
        }
        if let Some(clause) = g.first(container, "target_name_clause") {
            if let Some(typed) = g.first(clause, "type_ref") {
                if let Some(term) = self.resolve_type(typed, scope, env) {
                    if self.session.store.contains_dependent(term) {
                        self.defer_reference(symbol, term, typed, "<target metadata>");
                    } else {
                        let component = matches!(
                            self.session.store.term(self.session.store.unalias(term)),
                            Term::Component { .. }
                        );
                        if component
                            || !self.context(term).is_some_and(|(target, _)| {
                                self.session.core.symbol(target).kind() == Kind::Module
                            })
                        {
                            self.resource_error(
                                symbol,
                                clause,
                                "E_TARGET_MODULE",
                                "target metadata requires a module definition",
                            );
                        } else {
                            target_name = Some((term, clause));
                        }
                    }
                }
            }
        }
        (g.first(container, "resource_body"), target_name)
    }
}
