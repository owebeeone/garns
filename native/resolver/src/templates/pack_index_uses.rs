//! Explicit pack indexing forms only the selected pattern element. The lexical
//! pack planner and index policy are shared with ordinary reference resolution.
use super::reference_uses::{UseContext, UseFailure};
use super::uses::UseId;
use super::*;
use crate::declarations::model::ScopeId;
use crate::declarations::references::{Spine, Step};

impl<'a> Session<'a> {
    pub(super) fn indexed_reference_use(
        &mut self,
        view: &Spine<'a>,
        scope: ScopeId,
        environment: EnvironmentId,
        context: UseContext,
        depth: usize,
    ) -> std::result::Result<UseId, UseFailure> {
        let closed = self.uses.closed();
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
            let bindings =
                self.expansion_bindings_use(roots, environment, context, at, scope, depth + 1)?;
            let argument =
                self.form_actual_use(index, None, scope, environment, context, depth + 1)?;
            let argument = self.uses.get(argument);
            let selected = match self.pack_index_value(argument.term) {
                PackIndex::Known(index) => index,
                PackIndex::Invalid => {
                    // A wrong category/result type is independent of the value
                    // of a declared Integer formal. Negative values are not.
                    let evidence = if self
                        .constant_value(argument.term)
                        .is_some_and(|value| matches!(value, garns_values::Constant::Integer(_)))
                    {
                        argument.evidence
                    } else {
                        self.uses
                            .join(argument.kind_evidence, argument.type_evidence)
                    };
                    return Err(UseFailure {
                        diagnostic: self.diagnostic(
                            Failure::new(
                                "E_PACK_INDEX",
                                "pack index must be a nonnegative compile-time Integer",
                            ),
                            at,
                            scope,
                        ),
                        evidence,
                    });
                }
                PackIndex::Pending => {
                    return Err(UseFailure {
                        diagnostic: self.diagnostic(
                            Failure::new(
                                "E_CONSTANT_UNSUPPORTED",
                                "pending pack indices need symbolic use selection",
                            ),
                            at,
                            scope,
                        ),
                        evidence: closed,
                    });
                }
            };
            let selection = self.uses.join(bindings.shape, argument.evidence);
            if selected >= self.store.len(bindings.terms[0].1) {
                return Err(UseFailure {
                    diagnostic: self.diagnostic(
                        Failure::new("E_PACK_INDEX", "pack index is out of range"),
                        at,
                        scope,
                    ),
                    evidence: selection,
                });
            }
            let local = self.store.extend_environment(
                environment,
                bindings
                    .terms
                    .iter()
                    .map(|&(symbol, pack)| (symbol, self.store.element(pack, selected).unwrap()))
                    .collect(),
            );
            let uses = bindings
                .uses
                .iter()
                .map(|&(symbol, pack)| (symbol, self.use_element(pack, selected).unwrap()))
                .collect();
            let use_environment = self.uses.extend_environment(context.environment, uses);
            self.store.counters.expansion_elements += 1;
            let result = self.reference_segment_use(
                view,
                &view.steps[start..position],
                base,
                scope,
                local,
                UseContext {
                    environment: use_environment,
                    ..context
                },
                depth + 1,
            );
            base = Some(
                result
                    .map(|argument| self.uses.decorate_argument(argument, selection))
                    .map_err(|error| {
                        self.later_reference_error(
                            error,
                            &view.steps[position + 1..],
                            None,
                            scope,
                            environment,
                            context,
                            depth + 1,
                        )
                    })?,
            );
            start = position + 1;
        }
        self.reference_segment_use(
            view,
            &view.steps[start..],
            base,
            scope,
            environment,
            context,
            depth + 1,
        )
    }
}
