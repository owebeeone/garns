//! One positional/default schedule, shared by structural and authored arguments.
//! A source adapter may form a written scalar after earlier formals bind; captured
//! elements are supplied as existing term IDs and never enter scalar formation.
use super::*;
use crate::declarations::model::SymbolId;
use crate::intern::{Map, map};

pub(super) trait BindingHost {
    type Error;
    fn store(&mut self) -> &mut Store;
    fn failure(&self, error: Failure) -> Self::Error;
    fn len(&self) -> usize;
    fn supplied(
        &mut self,
        formal: &Formal,
        index: usize,
    ) -> std::result::Result<TermId, Self::Error>;
    fn default(
        &mut self,
        formal: &Formal,
        value: TermId,
        bound: &Map<SymbolId, TermId>,
    ) -> std::result::Result<TermId, Self::Error>;
    fn rest(&mut self, start: usize) -> std::result::Result<TermId, Self::Error>;
    fn admit(&mut self, formal: &Formal, actual: TermId) -> std::result::Result<(), Self::Error>;
    fn assigned(&mut self, _formal: &Formal, _actual: TermId) {}
}

pub(super) fn bind_concrete<H: BindingHost>(
    signature: &Signature,
    host: &mut H,
) -> std::result::Result<Binding, H::Error> {
    signature.validate().map_err(|e| host.failure(e))?;
    let fixed = signature.fixed_len();
    if !signature.has_pack() && host.len() > fixed {
        return Err(host.failure(Failure::new("E_ARITY", "too many template arguments")));
    }
    let mut bound = map();
    let mut arguments = Vec::with_capacity(signature.formals.len());
    for (index, formal) in signature.formals.iter().enumerate() {
        let value = match formal.slot {
            Slot::Pack => host.rest(fixed.min(host.len()))?,
            Slot::Fixed { default, .. } => {
                let value = if index < host.len() {
                    host.supplied(formal, index)?
                } else if let Some(default) = default {
                    host.default(formal, default, &bound)?
                } else {
                    return Err(host.failure(Failure::new(
                        "E_ARITY",
                        "missing required template argument",
                    )));
                };
                let value = host.store().unalias(value);
                host.admit(formal, value)?;
                value
            }
        };
        host.store().counters.bindings += 1;
        host.assigned(formal, value);
        bound.insert(formal.symbol, value);
        arguments.push(value);
    }
    let arguments = host.store().pack(arguments);
    let environment = host.store().environment(bound.into_iter().collect());
    Ok(Binding::Bound {
        arguments,
        environment,
    })
}

pub(super) struct FormedBinding<'s, F> {
    pub store: &'s mut Store,
    pub actuals: PackId,
    pub admit: F,
}

impl<F: FnMut(&mut Store, &Slot, TermId) -> Result<()>> BindingHost for FormedBinding<'_, F> {
    type Error = Failure;
    fn store(&mut self) -> &mut Store {
        self.store
    }
    fn failure(&self, error: Failure) -> Failure {
        error
    }
    fn len(&self) -> usize {
        self.store.len(self.actuals)
    }
    fn supplied(&mut self, _: &Formal, index: usize) -> Result<TermId> {
        Ok(self.store.element(self.actuals, index).unwrap())
    }
    fn default(
        &mut self,
        _: &Formal,
        value: TermId,
        bound: &Map<SymbolId, TermId>,
    ) -> Result<TermId> {
        self.store.substitute(value, bound)
    }
    fn rest(&mut self, start: usize) -> Result<TermId> {
        let pack = self
            .store
            .slice(self.actuals, start, self.store.len(self.actuals));
        Ok(self.store.intern(Term::Pack(pack)))
    }
    fn admit(&mut self, formal: &Formal, actual: TermId) -> Result<()> {
        (self.admit)(self.store, &formal.slot, actual)
    }
}
