//! Resumable positional binding. The caller owns syntax, formation, admission
//! queries and all fault evidence. A request remains current until answered.
use crate::declarations::model::SymbolId;
use crate::intern::{Map, map};
use crate::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BindInput {
    Written,
    Captured(PackId),
    Pending(TermId),
}

impl From<Segment> for BindInput {
    fn from(segment: Segment) -> Self {
        match segment {
            Segment::Known(pack) => Self::Captured(pack),
            Segment::Pending(term) => Self::Pending(term),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BindOrigin {
    Written(usize),
    Captured { segment: usize, offset: usize },
    Default,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BindRequest {
    /// The caller forms a written argument once. An excess argument or one
    /// after an unknown-length expansion has no known receiving slot.
    Written {
        segment: usize,
        formal: Option<usize>,
    },
    Default {
        formal: usize,
        value: TermId,
    },
    /// The actual and any constraint are unaliased for compatibility lookup.
    Admit {
        formal: usize,
        actual: TermId,
        constraint: Option<TermId>,
        origin: BindOrigin,
    },
}

pub struct BindProgress {
    signature: SignatureId,
    inputs: Vec<BindInput>,
    segment: usize,
    offset: usize,
    formal: usize,
    fixed: usize,
    arity: Result<()>,
    waiting: Option<BindRequest>,
    bound: Map<SymbolId, TermId>,
    arguments: Vec<TermId>,
    tail: Vec<PackId>,
    written_tail: Vec<TermId>,
    pending: bool,
    unknown_position: bool,
    failed: bool,
}

fn invalid(message: &str) -> Failure {
    Failure::new(FaultKind::Internal, message)
}

impl BindProgress {
    pub fn new(store: &Store, signature: SignatureId, inputs: Vec<BindInput>) -> Result<Self> {
        let sig = store.signature_of(signature);
        sig.validate()?;
        let fixed = sig.fixed_len();
        let mut pending = false;
        let mut known = 0usize;
        for input in &inputs {
            match *input {
                BindInput::Written => known += 1,
                BindInput::Captured(pack) => known += store.len(pack),
                BindInput::Pending(_) => pending = true,
            }
        }
        let arity = if !sig.has_pack() && known > fixed {
            Err(Failure::new(
                FaultKind::Arity,
                "too many template arguments",
            ))
        } else if !pending
            && sig
                .formals
                .iter()
                .skip(known)
                .any(|formal| matches!(formal.slot, Slot::Fixed { default: None, .. }))
        {
            Err(Failure::new(
                FaultKind::Arity,
                "missing required template argument",
            ))
        } else {
            Ok(())
        };
        Ok(Self {
            signature,
            inputs,
            segment: 0,
            offset: 0,
            formal: 0,
            fixed,
            arity,
            waiting: None,
            bound: map(),
            arguments: Vec::with_capacity(sig.formals.len()),
            tail: Vec::new(),
            written_tail: Vec::new(),
            pending,
            unknown_position: false,
            failed: false,
        })
    }

    /// The binder's own shape check (D-16). Keep its evidence separate from
    /// nested errors. Even a known excess can depend on an expansion, so the
    /// caller can still drive every mandatory operand through this schedule.
    pub fn check_arity(&self) -> Result<()> {
        self.arity.clone()
    }

    /// Earlier successful assignments, available when forming defaults.
    pub fn bound(&self) -> &Map<SymbolId, TermId> {
        &self.bound
    }

    fn admission(&self, store: &Store, value: TermId, origin: BindOrigin) -> BindRequest {
        let slot = &store.signature_of(self.signature).formals[self.formal].slot;
        let constraint = match slot {
            Slot::Fixed { constraint, .. } => constraint.map(|term| store.unalias(term)),
            Slot::Pack => None,
        };
        BindRequest::Admit {
            formal: self.formal,
            actual: store.unalias(value),
            constraint,
            origin,
        }
    }

    pub fn next(&mut self, store: &mut Store) -> Option<BindRequest> {
        if self.waiting.is_none() {
            self.waiting = self.advance(store);
        }
        self.waiting
    }

    fn advance(&mut self, store: &mut Store) -> Option<BindRequest> {
        while let Some(&input) = self.inputs.get(self.segment) {
            match input {
                BindInput::Written => {
                    let known = !self.unknown_position
                        && self.formal < store.signature_of(self.signature).formals.len();
                    return Some(BindRequest::Written {
                        segment: self.segment,
                        formal: known.then_some(self.formal),
                    });
                }
                BindInput::Pending(_) => self.unknown_position = true,
                BindInput::Captured(pack) if !self.unknown_position => {
                    let len = store.len(pack);
                    if self.offset < len {
                        if self.formal < self.fixed {
                            let offset = self.offset;
                            self.offset += 1;
                            let value = store.element(pack, offset).expect("checked pack bound");
                            let origin = BindOrigin::Captured {
                                segment: self.segment,
                                offset,
                            };
                            return Some(self.admission(store, value, origin));
                        }
                        if !self.pending && self.arity.is_ok() {
                            self.flush_written(store);
                            self.tail.push(store.slice(pack, self.offset, len));
                        }
                    }
                }
                BindInput::Captured(_) => {}
            }
            self.segment += 1;
            self.offset = 0;
        }
        if self.pending {
            return None;
        }
        while self.formal < self.fixed {
            if let Slot::Fixed {
                default: Some(value),
                ..
            } = store.signature_of(self.signature).formals[self.formal].slot
            {
                return Some(BindRequest::Default {
                    formal: self.formal,
                    value,
                });
            }
            // The missing argument is already accounted for by check_arity.
            // A later independent default still needs formation.
            self.formal += 1;
        }
        None
    }

    /// Answer a Written or Default request. The fixed-slot value is still
    /// provisional until its Admit request succeeds.
    pub fn supply(&mut self, store: &mut Store, value: TermId) -> Result<()> {
        let origin = match self.waiting {
            Some(BindRequest::Written { segment, .. }) => {
                self.segment += 1;
                if self.pending {
                    self.inputs[segment] = BindInput::Captured(store.pack([value]));
                }
                if self.unknown_position || self.formal == self.fixed {
                    if !self.pending && self.arity.is_ok() {
                        self.written_tail.push(value);
                    }
                    self.waiting = None;
                    return Ok(());
                }
                BindOrigin::Written(segment)
            }
            Some(BindRequest::Default { .. }) => BindOrigin::Default,
            _ => return Err(invalid("no argument awaits formation")),
        };
        self.waiting = Some(self.admission(store, value, origin));
        Ok(())
    }

    /// Acknowledge successful admission. All fixed slots take this path.
    pub fn accept(&mut self, store: &mut Store) -> Result<()> {
        let Some(BindRequest::Admit { actual, .. }) = self.waiting else {
            return Err(invalid("no argument awaits admission"));
        };
        self.waiting = None;
        self.assign(store, actual);
        Ok(())
    }

    fn assign(&mut self, store: &Store, value: TermId) {
        let symbol = store.signature_of(self.signature).formals[self.formal].symbol;
        self.bound.insert(symbol, value);
        self.arguments.push(value);
        self.formal += 1;
        store.db.work().bindings += 1;
    }

    /// The caller keeps each failure and its evidence. Continue with the
    /// remaining mandatory operands, without fabricating a binding for the
    /// failed input. A failed schedule cannot publish an environment.
    pub fn skip_failed(&mut self) -> Result<()> {
        match self.waiting.take() {
            Some(BindRequest::Written { formal, .. }) => {
                self.segment += 1;
                if formal.is_some() && self.formal < self.fixed {
                    self.formal += 1;
                }
            }
            Some(BindRequest::Default { .. } | BindRequest::Admit { .. }) => self.formal += 1,
            None => return Err(invalid("no binding request failed")),
        }
        self.failed = true;
        Ok(())
    }

    fn flush_written(&mut self, store: &mut Store) {
        if !self.written_tail.is_empty() {
            self.tail.push(store.pack(self.written_tail.drain(..)));
        }
    }

    fn rest(&mut self, store: &mut Store) -> TermId {
        self.flush_written(store);
        // Join adjacent chunks in rounds. Never flatten a captured tail.
        while self.tail.len() > 1 {
            let count = self.tail.len();
            for i in 0..count / 2 {
                self.tail[i] = store.concat(self.tail[2 * i], self.tail[2 * i + 1]);
            }
            if !count.is_multiple_of(2) {
                self.tail[count / 2] = self.tail[count - 1];
            }
            self.tail.truncate(count.div_ceil(2));
        }
        let pack = self.tail.pop().unwrap_or_else(|| store.pack([]));
        store.intern(Term::Pack(pack))
    }

    /// Complete only after next returned None and every request succeeded.
    pub fn finish(mut self, store: &mut Store) -> Result<Binding> {
        if self.next(store).is_some() {
            return Err(invalid("cannot finish an incomplete binding"));
        }
        self.check_arity()?;
        if self.failed {
            return Err(invalid("cannot finish a failed binding"));
        }
        if self.pending {
            let segments = self
                .inputs
                .into_iter()
                .map(|input| match input {
                    BindInput::Captured(pack) => Ok(Segment::Known(pack)),
                    BindInput::Pending(term) => Ok(Segment::Pending(term)),
                    BindInput::Written => Err(invalid("pending binding has an unformed argument")),
                })
                .collect::<Result<Vec<_>>>()?;
            return Ok(Binding::Pending(ArgumentList::Pending(segments)));
        }
        if store.signature_of(self.signature).has_pack() {
            let tail = self.rest(store);
            self.assign(store, tail);
        }
        Ok(Binding::Bound {
            arguments: store.pack(self.arguments),
            environment: store.environment(self.bound.into_iter().collect()),
        })
    }
}
