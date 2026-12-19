//! Product views of completed requests. Reading a view must never run a
//! query, rebuild a binding frame, or expose a result from an aborted run.
use super::{Answer, Core, EnvironmentId, Id, Ids, Runtime, State, SymbolId, TermId, k, q};
use k::{InstanceId, Store, Term, declarations::model::ScopeRole};

fn environment(ids: &Ids<'_>, key: q::Environment) -> EnvironmentId {
    let (q::Environment::Linked(i) | q::Environment::Registering(i)) = key;
    *ids.envs.get(i)
}

pub(super) fn selection(
    ids: &mut Ids<'_>,
    runtime: &Runtime<q::AnyKey, Answer>,
    term: TermId,
) -> Option<(SymbolId, EnvironmentId)> {
    let application = q::Term(ids.terms.intern((term, 0)).0);
    let key = q::Selection { application };
    let record = runtime.published(&key.into())?.read(key)?;
    let q::Outcome::Known { value: (symbol, frame), .. } = &record.choice else { return None };
    Some((SymbolId::from_index(symbol.0 as usize), environment(ids, frame.environment)))
}

impl<'a> State<'a> {
    pub fn rejected_candidates(&self, term: TermId) -> usize {
        let application = q::Term(self.ids.borrow_mut().terms.intern((term, 0)).0);
        let key = q::Selection { application };
        let runtime = self.runtime.borrow();
        let Some(record) = runtime.published(&key.into()).and_then(|a| a.read(key)) else {
            return 0;
        };
        record
            .candidates
            .iter()
            .filter(|v| matches!(v, q::CandidateOutcome::Rejected(_)))
            .count()
    }
    pub fn published_application(&self, term: TermId) -> Option<(SymbolId, EnvironmentId)> {
        selection(&mut self.ids.borrow_mut(), &self.runtime.borrow(), term)
    }

    /// The primary binds the written arguments. A selected specialization
    /// has a separate frame for its captures and defaults.
    pub fn published_application_environment(&self, store: &Store, term: TermId) -> Option<EnvironmentId> {
        let Term::Application { family, .. } = store.term(term) else { return None };
        let Term::Family { symbol, .. } = store.term(*family) else { return None };
        let application = q::Term(self.ids.borrow_mut().terms.intern((term, 0)).0);
        let key = q::Bound { application, candidate: q::Symbol(symbol.index() as u32) };
        let frame = self.runtime.borrow().published(&key.into())?.read(key)?;
        let q::Outcome::Known { value, .. } = frame.as_ref() else { return None };
        Some(environment(&self.ids.borrow(), value.environment))
    }

    pub fn published_component(&self, store: &Store, instance: InstanceId) -> Option<TermId> {
        let ids = self.ids.borrow();
        let runtime = self.runtime.borrow();
        ids.lineages.requests(instance).find_map(|key| {
            let answer = runtime.published(&key.into())?.read(key)?;
            let q::Outcome::Known { value, .. } = answer.as_ref() else { return None };
            let term = ids.terms.get(value.0).0;
            match store.term(term) {
                Term::Component { instance: id, definition } if *id == instance => Some(*definition),
                _ => None,
            }
        })
    }

    pub fn declaration_environment(
        &self,
        core: &Core<'a>,
        store: &Store,
        symbol: SymbolId,
        mut environment: EnvironmentId,
    ) -> EnvironmentId {
        if let ScopeRole::Owned(owner) = core.scope(core.symbol(symbol).scope).role {
            loop {
                if store.environment_owner(environment) == Some(owner) {
                    return environment;
                }
                let Some(parent) = store.parent_environment(environment) else { break };
                environment = parent;
            }
        }
        store.empty_environment()
    }
}
