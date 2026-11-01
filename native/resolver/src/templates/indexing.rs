//! D5: one index policy for explicit pack indexing and the sequence builtin.
//! A pattern index forms only the selected element, never its preceding prefix.
use super::resolve::Answer;
use super::*;
use crate::declarations::model::ScopeId;
use crate::declarations::references::{Spine, Step};
use garns_syntax::Value;
use garns_values::Constant;

pub(super) enum PackResult {
    Length(usize),
    Element { segment: usize, index: usize },
    Pending,
}

impl<'a> Session<'a> {
    pub(super) fn head(
        &mut self,
        view: &Spine<'a>,
        scope: ScopeId,
        environment: EnvironmentId,
        depth: usize,
    ) -> Answer<TermId> {
        if let Some(name) = view.name {
            let symbol = self.core.lookup(name, scope).ok_or_else(|| {
                self.diagnostic(
                    Failure::new("E_NAME", format!("unresolved identifier {name}")),
                    view.root,
                    scope,
                )
            })?;
            self.symbol_term(symbol, environment, view.root, scope, depth)
        } else {
            self.resolve_at(view.root, scope, environment, depth + 1)
        }
    }

    fn steps(
        &mut self,
        mut term: TermId,
        steps: &[Step<'a>],
        scope: ScopeId,
        environment: EnvironmentId,
        depth: usize,
    ) -> Answer<TermId> {
        for (index, step) in steps.iter().enumerate() {
            // M1b: `X[args].Name` defers X[args]'s selection to the member
            // graph, keyed by this bracket's own syntax node.
            let deferred = match (step, steps.get(index + 1)) {
                (Step::Bracket { at, .. }, Some(Step::Member { name, .. })) => {
                    Some((*at as *const Value as usize, (*name).to_owned()))
                }
                _ => None,
            };
            let previous = std::mem::replace(&mut self.deferred_member_bracket, deferred);
            let result = self.reference_step(term, step, scope, environment, depth);
            self.deferred_member_bracket = previous;
            term = result?;
        }
        Ok(term)
    }

    pub(super) fn reference_step(
        &mut self,
        term: TermId,
        step: &Step<'a>,
        scope: ScopeId,
        environment: EnvironmentId,
        depth: usize,
    ) -> Answer<TermId> {
        Ok(match step {
            Step::Member { at, name } => self.member(term, name, environment, at, scope, depth)?,
            Step::Bracket { at, arguments } => {
                self.bracket(term, arguments, environment, at, scope, depth)?
            }
            Step::Runtime { at } => {
                return self.fail(
                    "E_TYPE_FORM",
                    "runtime calls and projections require semantic expression resolution",
                    at,
                    scope,
                );
            }
            Step::PackIndex { at, .. } => {
                return self.fail(
                    "E_INTERNAL",
                    "unconsumed pack index in a reference segment",
                    at,
                    scope,
                );
            }
        })
    }

    pub(super) fn resolve_view(
        &mut self,
        view: Spine<'a>,
        whole: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        depth: usize,
    ) -> Answer<TermId> {
        let mut start = 0;
        let mut base = None;
        for (position, step) in view.steps.iter().enumerate() {
            let Step::PackIndex { at, index } = step else {
                continue;
            };
            let mut roots = Vec::new();
            if base.is_none() {
                roots.push(view.root);
            }
            for step in &view.steps[start..position] {
                if let Step::Bracket { arguments, .. } = step {
                    roots.extend(arguments.iter().copied());
                }
            }
            let bindings = self.expansion_bindings(roots, environment, at, scope)?;
            let index_term = self.resolve_at(index, scope, environment, depth + 1)?;
            let index = self.pack_index_value(index_term);
            if index == PackIndex::Invalid {
                return self.fail(
                    "E_PACK_INDEX",
                    "pack index must be a nonnegative compile-time Integer",
                    at,
                    scope,
                );
            }
            let (Some(bindings), PackIndex::Known(index)) = (bindings, index) else {
                let pointer = whole as *const Value as usize;
                let syntax = *self.syntax_index.entry(pointer).or_insert_with(|| {
                    let id = self.syntax_nodes.len() as u32;
                    self.syntax_nodes.push((whole, scope));
                    id
                });
                return Ok(self.store.intern(Term::PendingPackIndex {
                    syntax,
                    environment,
                }));
            };
            if index >= self.store.len(bindings[0].1) {
                return self.fail("E_PACK_INDEX", "pack index is out of range", at, scope);
            }
            let bindings = bindings
                .iter()
                .map(|&(symbol, pack)| (symbol, self.store.element(pack, index).unwrap()))
                .collect();
            let local = self.store.extend_environment(environment, bindings);
            let root = if let Some(term) = base {
                term
            } else {
                self.head(&view, scope, local, depth)?
            };
            self.store.counters.expansion_elements += 1;
            base = Some(self.steps(root, &view.steps[start..position], scope, local, depth)?);
            start = position + 1;
        }
        let root = if let Some(term) = base {
            term
        } else {
            self.head(&view, scope, environment, depth)?
        };
        self.steps(root, &view.steps[start..], scope, environment, depth)
    }

    pub(super) fn pack_index_value(&self, term: TermId) -> PackIndex {
        let term = self.store.unalias(term);
        match self.constant_value(term) {
            Some(Constant::Integer(integer)) => usize::try_from(integer)
                .map(PackIndex::Known)
                .unwrap_or(PackIndex::Invalid),
            Some(_) => PackIndex::Invalid,
            None => match self.store.term(term) {
                Term::Variable { .. }
                | Term::Member { .. }
                | Term::PendingValue { .. }
                | Term::PendingIndex { .. }
                | Term::PendingPackIndex { .. }
                | Term::PendingApplication { .. }
                | Term::PendingReference { .. } => PackIndex::Pending,
                _ => PackIndex::Invalid,
            },
        }
    }

    pub(super) fn pack_builtin(
        &mut self,
        builtin: PackBuiltin,
        receiver: TermId,
        arguments: &[&'a Value],
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<TermId> {
        let segments = self.argument_segments(arguments, None, environment, at, scope, depth)?;
        let packs = segments
            .iter()
            .map(|segment| match segment {
                Segment::Known(pack) => Some(*pack),
                Segment::Pending(_) => None,
            })
            .collect::<Vec<_>>();
        let result = self
            .pack_builtin_result(builtin, &packs)
            .map_err(|failure| self.diagnostic(failure, at, scope))?;
        match result {
            PackResult::Length(length) => {
                self.intern_constant(Constant::integer(length), at, scope, depth)
            }
            PackResult::Element { segment, index } => {
                Ok(self.store.element(packs[segment].unwrap(), index).unwrap())
            }
            PackResult::Pending => Ok(self.store.intern(Term::PendingApplication {
                family: receiver,
                segments,
            })),
        }
    }

    pub(super) fn pack_builtin_result(
        &self,
        builtin: PackBuiltin,
        packs: &[Option<PackId>],
    ) -> Result<PackResult> {
        match builtin {
            PackBuiltin::Length => {
                let mut length = 0;
                for &pack in packs {
                    let Some(pack) = pack else {
                        return Ok(PackResult::Pending);
                    };
                    length += self.store.len(pack);
                }
                Ok(PackResult::Length(length))
            }
            PackBuiltin::Element => {
                let mut requested = None;
                for (segment, &pack) in packs.iter().enumerate() {
                    let Some(pack) = pack else {
                        return Ok(PackResult::Pending);
                    };
                    let mut skip = 0;
                    if requested.is_none() {
                        let Some(index) = self.store.element(pack, 0) else {
                            continue;
                        };
                        match self.pack_index_value(index) {
                            PackIndex::Known(index) => {
                                requested = Some(index);
                            }
                            PackIndex::Invalid => {
                                return Err(Failure::new(
                                    "E_PACK_INDEX",
                                    "pack index must be a nonnegative compile-time Integer",
                                ));
                            }
                            PackIndex::Pending => {
                                return Ok(PackResult::Pending);
                            }
                        }
                        skip = 1;
                    }
                    let length = self.store.len(pack) - skip;
                    let index = requested.unwrap();
                    if index < length {
                        return Ok(PackResult::Element {
                            segment,
                            index: skip + index,
                        });
                    }
                    requested = Some(index - length);
                }
                if requested.is_none() {
                    return Err(Failure::new("E_ARITY", "pack_element expects an index"));
                }
                Err(Failure::new("E_PACK_INDEX", "pack index is out of range"))
            }
        }
    }
}
