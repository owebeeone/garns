//! Read dependency assertions use the same observed relation closure as views.
use super::*;

impl<'r, 's, 'a> RuntimeChecker<'r, 's, 'a> {
    pub(in crate::application_report) fn finish_read(&mut self, at: &'a Value) {
        let before = self.state.diagnostics.attempted_epoch();
        let pending = self.state.defer_epoch;
        let refs = self
            .state
            .runtime_facts
            .iter()
            .filter(|fact| fact.owner == self.owner && fact.environment == self.environment)
            .filter_map(|fact| fact.reference)
            .collect::<Vec<_>>();
        let direct = self.state.relation_roots(&refs);
        let closure = self.state.relation_closure(&direct, at);
        let asserted = self
            .state
            .relation_assertion(self.owner, self.environment, at, &closure);
        if self.state.diagnostics.attempted_epoch() != before || self.state.defer_epoch != pending {
            return;
        }
        let view = self.state.session.core.symbol(self.owner);
        let node = view.origin.node();
        let scope = view.scope;
        let Some(name) =
            node.and_then(|node| self.state.session.core.grammar().first(node, "name"))
        else {
            return;
        };
        let Some(term) = self.state.resolve(name, scope, self.environment) else {
            return;
        };
        let read = self.state.describe(term);
        let direct = self.state.dependency_evidence(&direct);
        let closure = self.state.dependency_evidence(&closure);
        let evidence = json!({"read":read,"direct_dependencies":direct,"dependency_closure":closure,"asserted_dependencies":asserted,"fully_instantiated":true});
        if !self.state.read_dependencies.contains(&evidence) {
            self.state.read_dependencies.push(evidence);
        }
    }
}
