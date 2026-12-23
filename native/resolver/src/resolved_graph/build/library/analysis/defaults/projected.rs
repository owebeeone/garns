//! Read-only witnesses for defaults on symbolic public members.
use super::*;

impl<'a> Library<'a> {
    // A surface compares type members for equivalence and intent members
    // nominally. Keep the field symbolic. Only inspect a contract declaration
    // whose own module has no enclosing provider or arguments to substitute.
    fn default_member(&mut self, ty: TermId, env: EnvironmentId) -> Option<TermId> {
        let member = self.public_constraint_member(ty, env)?;
        let core = &self.session.core;
        let s = core.symbol(member);
        if !matches!(s.kind(), Kind::Type | Kind::Intent) || !s.formals.is_empty() {
            return None;
        }
        let ScopeRole::Owned(owner) = core.scope(s.scope).role else {
            return None;
        };
        let module = core.symbol(owner);
        if module.kind() != Kind::Module
            || !module.formals.is_empty()
            || !matches!(core.scope(module.scope).role, ScopeRole::File(_))
        {
            return None;
        }
        let name = s.name.clone();
        let scope = s.scope;
        let at = s.origin.node()?;
        let receiver = self.session.store.intern(Term::Nominal {
            symbol: owner,
            category: Category::Module,
        });
        let empty = self.session.store.empty_environment();
        let term = self
            .session
            .executable_member(receiver, at, scope, empty, &name)
            .ok()?;
        (!self.session.store.contains_dependent(term)).then_some(term)
    }

    pub(super) fn projected_literal(
        &mut self,
        id: SymbolId,
        site: &'a Value,
        env: EnvironmentId,
        ty: TermId,
    ) -> bool {
        if self.selected || self.session.core.symbol(id).kind() != Kind::Field {
            return false;
        }
        let ty = self.session.store.unalias(ty);
        if !matches!(self.session.store.term(ty), Term::Member { .. }) {
            return false;
        }
        let g = self.session.core.grammar();
        let atom = self.default_atom(site);
        let list = g.is(atom, "list_literal");
        let collection = (list || g.is(atom, "object_literal")) && nodes(atom).next().is_none();
        if !collection && self.signed_integer(site).is_none() {
            return false;
        }
        let Some(contract) = self.default_member(ty, env) else {
            return false;
        };
        if !collection {
            let frame = self.session.store.empty_environment();
            return matches!(
                self.integer_default_constraint(id, site, frame, contract),
                Ok(Some(_))
            );
        }
        let Some(options) = self.alternatives(contract, true) else {
            return false;
        };
        let core = &self.session.core;
        let store = &self.session.store;
        options.arms.into_iter().any(|arm| {
            let Some((symbol, args)) = self.builtin_application(arm) else {
                return false;
            };
            if list {
                return Some(symbol) == core.intrinsic("list");
            }
            Some(symbol) == core.intrinsic("object")
                && store.element(args, 0).is_some_and(|key| {
                    matches!(store.term(store.unalias(key)), Term::Nominal { symbol, .. }
                        if Some(*symbol) == core.intrinsic("Text"))
                })
        })
    }
}
