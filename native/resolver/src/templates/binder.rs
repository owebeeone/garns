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
    let mut progress = bind_begin(signature, host)?;
    while !bind_step(signature, &mut progress, host)? {}
    Ok(bind_finish(progress, host))
}

/// M4: the one binding schedule, resumable between formals so a graph driver
/// can request a required default before the step that consumes it.
pub(super) struct BindProgress {
    index: usize,
    bound: Map<SymbolId, TermId>,
    arguments: Vec<TermId>,
}

impl BindProgress {
    /// The index of the formal the next step binds.
    pub(super) fn index(&self) -> usize {
        self.index
    }
}

pub(super) fn bind_begin<H: BindingHost>(
    signature: &Signature,
    host: &mut H,
) -> std::result::Result<BindProgress, H::Error> {
    signature.validate().map_err(|e| host.failure(e))?;
    let fixed = signature.fixed_len();
    if !signature.has_pack() && host.len() > fixed {
        return Err(host.failure(Failure::new("E_ARITY", "too many template arguments")));
    }
    Ok(BindProgress {
        index: 0,
        bound: map(),
        arguments: Vec::with_capacity(signature.formals.len()),
    })
}

/// The formal the next step binds from its default, if it does.
pub(super) fn bind_next_default<'s>(
    signature: &'s Signature,
    progress: &BindProgress,
    supplied: usize,
) -> Option<&'s Formal> {
    let formal = signature.formals.get(progress.index)?;
    match formal.slot {
        Slot::Fixed {
            default: Some(_), ..
        } if progress.index >= supplied => Some(formal),
        _ => None,
    }
}

/// Bind one formal; true once every formal is bound.
pub(super) fn bind_step<H: BindingHost>(
    signature: &Signature,
    progress: &mut BindProgress,
    host: &mut H,
) -> std::result::Result<bool, H::Error> {
    let Some(formal) = signature.formals.get(progress.index) else {
        return Ok(true);
    };
    let index = progress.index;
    let fixed = signature.fixed_len();
    let value = match formal.slot {
        Slot::Pack => host.rest(fixed.min(host.len()))?,
        Slot::Fixed { default, .. } => {
            let value = if index < host.len() {
                host.supplied(formal, index)?
            } else if let Some(default) = default {
                host.default(formal, default, &progress.bound)?
            } else {
                return Err(host.failure(Failure::new(
                    "E_ARITY",
                    "missing required template argument",
                )));
            };
            let value = host.store().normalize_argument(&formal.slot, value);
            host.admit(formal, value)?;
            value
        }
    };
    host.store().counters.bindings += 1;
    host.assigned(formal, value);
    progress.bound.insert(formal.symbol, value);
    progress.arguments.push(value);
    progress.index += 1;
    Ok(progress.index == signature.formals.len())
}

pub(super) fn bind_finish<H: BindingHost>(progress: BindProgress, host: &mut H) -> Binding {
    let arguments = host.store().pack(progress.arguments);
    let environment = host
        .store()
        .environment(progress.bound.into_iter().collect());
    Binding::Bound {
        arguments,
        environment,
    }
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
