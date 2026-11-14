//! Contextual collection literal typing delegates each value to the runtime checker.
use super::*;

impl<'r, 's, 'a> RuntimeChecker<'r, 's, 'a> {
    pub(super) fn collection_value(
        &mut self,
        at: &'a Value,
        expected: TermId,
    ) -> Option<(TermId, usize)> {
        let g = self.state.session.core.grammar();
        let mut scalar = at;
        let mut wrappers = Vec::new();
        loop {
            let parts = nodes(scalar).collect::<Vec<_>>();
            if matches!(g.rule(scalar), "boolean_sequence" | "grouped" | "argument")
                && parts.len() == 1
            {
                wrappers.push(scalar);
                scalar = parts[0];
            } else {
                break;
            }
        }
        if g.rule(scalar) != "list_literal" {
            return self.collection_runtime_value(at);
        }
        let container = self.state.resource_shape_type(expected, self.environment);
        let Term::Application {
            family, arguments, ..
        } = *self.state.session.store.term(container)
        else {
            return self.collection_runtime_value(at);
        };
        let args = self
            .state
            .session
            .store
            .elements(arguments)
            .collect::<Vec<_>>();
        if args.len() != 1
            || !self
                .state
                .resource_family_context(family)
                .is_some_and(|(symbol, _)| {
                    self.state.session.core.symbol(symbol).kind() == Kind::BuiltinType
                        && self.state.session.core.symbol(symbol).name == "list"
                })
        {
            return self.collection_runtime_value(at);
        }
        let before = self.state.diagnostics.attempted_epoch();
        let mut children = Vec::new();
        for element in nodes(scalar) {
            let Some((actual, root)) = self.collection_value(element, args[0]) else {
                return None;
            };
            if !self
                .state
                .collection_assignable(actual, args[0], element, self.environment)
            {
                self.fail(
                    element,
                    "E_COLLECTION_TYPE",
                    "collection literal element has an incompatible type",
                );
            }
            children.push(root);
        }
        if self.state.diagnostics.attempted_epoch() != before {
            return None;
        }
        let ty = self.list_type(args[0]);
        let (_, mut root) = self.fact(scalar, ty, children, None, None);
        self.state.collection_result_types.insert(root, ty);
        for wrapper in wrappers.into_iter().rev() {
            (_, root) = self.fact(wrapper, ty, vec![root], None, None);
            self.state.collection_result_types.insert(root, ty);
        }
        Some((ty, root))
    }
    fn collection_runtime_value(&mut self, at: &'a Value) -> Option<(TermId, usize)> {
        let before = self.state.diagnostics.attempted_epoch();
        let pending = self.state.defer_epoch;
        let start = self.state.runtime_facts.len();
        let result = self
            .expression(at)
            .and_then(|(_, root)| self.collection_effective_type(root).map(|ty| (ty, root)));
        if result.is_none()
            && self.state.diagnostics.attempted_epoch() == before
            && self.state.defer_epoch == pending
            && !self
                .state
                .callable_deferred
                .contains(&(self.owner, self.environment))
        {
            let references = self.state.runtime_facts[start..]
                .iter()
                .filter(|fact| fact.owner == self.owner && fact.environment == self.environment)
                .filter_map(|fact| fact.reference)
                .collect::<Vec<_>>();
            let effectful = references.into_iter().any(|reference| {
                self.state.context(reference).is_some_and(|(symbol, _)| {
                    matches!(
                        self.state.session.core.symbol(symbol).kind(),
                        Kind::Operation | Kind::Method | Kind::Recipe
                    )
                })
            });
            if effectful {
                self.fail(
                    at,
                    "E_COLLECTION_CALL",
                    "collection expressions cannot invoke effectful callables",
                );
            } else {
                self.fail(
                    at,
                    "E_COLLECTION_TYPE",
                    "collection expression requires a value result",
                );
            }
        }
        result
    }
}
