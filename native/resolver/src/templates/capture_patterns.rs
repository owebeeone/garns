//! Capture proof projection follows successful deduction structure. Shared pattern
//! pairs retain a representative use; repetition adds equality proof, not a walk.
use super::guard_projection::InputPath;
use super::guard_proofs::Facet;
use super::*;
use crate::declarations::model::SymbolId;
use crate::intern::{Map, map};

pub(super) struct CapturePatternState {
    pub captures: Map<SymbolId, u32>,
    values: Captures,
    pub causes: Vec<(u32, Facet)>,
    seen: Map<(TermId, TermId), u32>,
}
impl Default for CapturePatternState {
    fn default() -> Self {
        Self {
            captures: map(),
            values: map(),
            causes: Vec::new(),
            seen: map(),
        }
    }
}
impl CapturePatternState {
    fn proof(&mut self, success: bool, causes: &[(u32, Facet)]) -> bool {
        if !success {
            self.causes.clear();
        }
        self.causes.extend_from_slice(causes);
        success
    }
    fn capture(&mut self, store: &Store, symbol: SymbolId, actual: TermId, path: u32) -> bool {
        if let Some(&prior) = self.captures.get(&symbol) {
            self.proof(
                store.equivalent(self.values[&symbol], actual),
                &[(prior, Facet::Value), (path, Facet::Value)],
            )
        } else {
            self.captures.insert(symbol, path);
            self.values.insert(symbol, actual);
            true
        }
    }
}

impl<'a> Session<'a> {
    fn capture_path(&mut self, path: InputPath) -> u32 {
        self.guard_proofs.paths.intern(path).0
    }

    pub(super) fn capture_pattern_use(
        &mut self,
        pattern: TermId,
        actual: TermId,
        path: u32,
        state: &mut CapturePatternState,
        depth: usize,
    ) -> Result<bool> {
        self.store.frame(depth)?;
        let p = self.store.term(pattern).clone();
        let a = self.store.term(actual).clone();
        match p {
            Term::Variable { symbol, domain } => {
                let accepts = match self.store.category(actual) {
                    Some(category) => domain.accepts(category),
                    None => {
                        matches!(a, Term::Variable { domain: other, .. } if domain.includes(other))
                    }
                };
                if !accepts {
                    return Ok(state.proof(false, &[(path, Facet::Kind)]));
                }
                if domain != Domain::ANY {
                    state.proof(true, &[(path, Facet::Kind)]);
                }
                return Ok(state.capture(&self.store, symbol, actual, path));
            }
            Term::FamilyVariable { symbol, signature } => {
                let other = match a {
                    Term::Family { signature, .. }
                    | Term::FamilyView { signature, .. }
                    | Term::FamilyVariable { signature, .. } => Some(signature),
                    _ => None,
                };
                let Some(other) = other else {
                    return Ok(state.proof(false, &[(path, Facet::Kind)]));
                };
                match self.store.satisfies(other, signature) {
                    Ok(()) => {
                        state.proof(true, &[(path, Facet::Kind), (path, Facet::Type)]);
                    }
                    Err(error) if rules::family_signature_non_match(error.code) => {
                        return Ok(state.proof(false, &[(path, Facet::Type)]));
                    }
                    Err(error) => return Err(error),
                }
                return Ok(state.capture(&self.store, symbol, actual, path));
            }
            Term::DependentPack(symbol) => {
                if !matches!(
                    a,
                    Term::Pack(_) | Term::Sequence { .. } | Term::DependentPack(_)
                ) {
                    return Ok(state.proof(false, &[(path, Facet::Kind)]));
                }
                return Ok(state.capture(&self.store, symbol, actual, path));
            }
            Term::Alias { .. } => {
                return self.capture_pattern_use(
                    self.store.unalias(pattern),
                    actual,
                    path,
                    state,
                    depth + 1,
                );
            }
            Term::Declared {
                reference,
                target,
                transparent,
            } => {
                return self.capture_pattern_use(
                    if transparent { target } else { reference },
                    actual,
                    path,
                    state,
                    depth + 1,
                );
            }
            Term::Member { .. }
            | Term::PendingValue { .. }
            | Term::PendingPackIndex { .. }
            | Term::PendingReference { .. } => {
                return Err(Failure::new(
                    "E_CONSTANT_UNSUPPORTED",
                    "non-deduced selected checks need replay-use recipes",
                ));
            }
            _ => {}
        }
        match a {
            Term::Alias { .. } => {
                return self.capture_pattern_use(
                    pattern,
                    self.store.unalias(actual),
                    path,
                    state,
                    depth + 1,
                );
            }
            Term::Declared {
                reference,
                target,
                transparent,
            } => {
                let child = self.capture_path(if transparent {
                    InputPath::Target(path)
                } else {
                    InputPath::Reference(path)
                });
                return self.capture_pattern_use(
                    pattern,
                    if transparent { target } else { reference },
                    child,
                    state,
                    depth + 1,
                );
            }
            _ => {}
        }
        if matches!(
            p,
            Term::Application { .. } | Term::Pack(_) | Term::Sequence { .. } | Term::Surface(_)
        ) {
            if let Some(&prior) = state.seen.get(&(pattern, actual)) {
                return Ok(state.proof(true, &[(prior, Facet::Value), (path, Facet::Value)]));
            }
            state.seen.insert((pattern, actual), path);
        }
        match (p, a) {
            (Term::Surface(left), Term::Surface(right)) => {
                let child = self.capture_path(InputPath::Surface(path));
                self.capture_pattern_use(left, right, child, state, depth + 1)
            }
            (
                Term::Application {
                    family: pf,
                    arguments: pa,
                    category: pc,
                },
                Term::Application {
                    family: af,
                    arguments: aa,
                    category: ac,
                },
            ) => {
                if pc != ac {
                    return Ok(state.proof(false, &[(path, Facet::Kind)]));
                }
                let family = self.capture_path(InputPath::Family(path));
                if !self.capture_pattern_use(pf, af, family, state, depth + 1)? {
                    return Ok(false);
                }
                if self.store.len(pa) != self.store.len(aa) {
                    return Ok(state.proof(false, &[(family, Facet::Type)]));
                }
                for index in 0..self.store.len(pa) {
                    let child = self.capture_path(InputPath::Argument(path, index));
                    if !self.capture_pattern_use(
                        self.store.element(pa, index).unwrap(),
                        self.store.element(aa, index).unwrap(),
                        child,
                        state,
                        depth + 1,
                    )? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            (Term::Pack(left), Term::Pack(right)) => {
                if !state.proof(
                    self.store.len(left) == self.store.len(right),
                    &[(path, Facet::Shape)],
                ) {
                    return Ok(false);
                }
                for index in 0..self.store.len(left) {
                    let child = self.capture_path(InputPath::Element(path, index));
                    if !self.capture_pattern_use(
                        self.store.element(left, index).unwrap(),
                        self.store.element(right, index).unwrap(),
                        child,
                        state,
                        depth + 1,
                    )? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            (Term::Sequence { fixed, tail }, Term::Pack(elements)) => {
                let (prefix, length) = (self.store.len(fixed), self.store.len(elements));
                let valid = prefix <= length && (tail.is_some() || prefix == length);
                if (prefix != 0 || tail.is_none()) && !state.proof(valid, &[(path, Facet::Shape)]) {
                    return Ok(false);
                }
                for index in 0..prefix {
                    let child = self.capture_path(InputPath::Element(path, index));
                    if !self.capture_pattern_use(
                        self.store.element(fixed, index).unwrap(),
                        self.store.element(elements, index).unwrap(),
                        child,
                        state,
                        depth + 1,
                    )? {
                        return Ok(false);
                    }
                }
                if let Some(tail) = tail {
                    let terms = self.store.slice(elements, prefix, length);
                    let actual = self.store.intern(Term::Pack(terms));
                    let rest = self.capture_path(InputPath::Slice(path, prefix, length));
                    return self.capture_pattern_use(tail, actual, rest, state, depth + 1);
                }
                Ok(true)
            }
            _ => Ok(state.proof(pattern == actual, &[(path, Facet::Value)])),
        }
    }
}
