//! Record-shaped interfaces keep their own nominal identity and member environment.
use super::*;

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn check_interface_type(&mut self, symbol: SymbolId, env: EnvironmentId) -> bool {
        let view = self.session.core.symbol(symbol);
        if !matches!(view.kind(), Kind::Context | Kind::Trait | Kind::ValueType)
            || view.kind() == Kind::ValueType
                && view
                    .declaration()
                    .is_some_and(|declaration| declaration.declared_type.is_some())
        {
            return false;
        }
        let Some(at) = view.origin.node() else {
            return true;
        };
        let scope = view.scope;
        let members = view.members();
        let grammar = self.session.core.grammar();
        let before = self.diagnostics.attempted_epoch();
        let pending = self.defer_epoch;
        if let Some(inherited) = grammar.first(at, "type_ref") {
            if let Some(term) = self.resolve_type(inherited, scope, env) {
                self.usage_type(symbol, env, term);
                if self.session.store.contains_dependent(term) {
                    self.defer_reference(symbol, term, inherited, "<interface inheritance>");
                } else {
                    self.unsupported(symbol, "native interface inheritance is not yet checked");
                }
            }
        }
        if let Some(body) = grammar.first(at, "record_body") {
            let collected = self.member_nodes(members);
            for clause in nodes(body) {
                if !collected.contains(&(clause as *const Value as usize)) {
                    self.unsupported(
                        symbol,
                        &format!(
                            "native interface clause {} is not yet checked",
                            grammar.rule(clause)
                        ),
                    );
                }
            }
            self.check_members(members, env);
            if self.diagnostics.attempted_epoch() == before && self.defer_epoch == pending {
                self.interface_types.insert((symbol, env));
            }
        } else {
            self.unsupported(symbol, "native interfaces require an explicit member body");
        }
        true
    }
}
