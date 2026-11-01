//! Pack builtins consume formed segments and share the ordinary selection policy.
//! Length and range proofs use segment shapes, not unrelated element payloads.
use super::expansion_uses::ExpansionUse;
use super::indexing::PackResult;
use super::reference_uses::{UseContext, UseFailure};
use super::uses::{ArgumentUse, UseId};
use super::*;
use crate::cst::nodes;
use crate::declarations::model::ScopeId;
use garns_syntax::Value;
use garns_values::Constant;

impl<'a> Session<'a> {
    fn fixed_use_segment(&mut self, values: &mut Vec<UseId>) -> ExpansionUse {
        let terms = self
            .store
            .pack(values.iter().map(|&value| self.uses.get(value).term));
        let uses = self.uses.pack(std::mem::take(values));
        ExpansionUse {
            terms,
            uses,
            shape: self.uses.closed(),
        }
    }

    pub(super) fn pack_builtin_use(
        &mut self,
        builtin: PackBuiltin,
        arguments: &[&'a Value],
        environment: EnvironmentId,
        context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> std::result::Result<UseId, UseFailure> {
        let mut segments = Vec::new();
        let mut fixed = Vec::new();
        for &node in arguments {
            let result = if self.core.grammar().is(node, "pack_expansion") {
                if !fixed.is_empty() {
                    segments.push(self.fixed_use_segment(&mut fixed));
                }
                self.expand_syntax_use(
                    nodes(node).next().expect("expansion pattern"),
                    environment,
                    context,
                    node,
                    scope,
                    depth + 1,
                )
                .map(|segment| {
                    segments.push(segment);
                })
            } else {
                self.form_actual_use(node, None, scope, environment, context, depth + 1)
                    .map(|value| {
                        fixed.push(value);
                    })
            };
            result.map_err(|error| {
                self.expansion_planning_error(
                    error,
                    arguments,
                    environment,
                    context,
                    scope,
                    depth + 1,
                )
            })?;
        }
        if !fixed.is_empty() {
            segments.push(self.fixed_use_segment(&mut fixed));
        }
        self.pack_builtin_formed_use(builtin, &segments, at, scope, depth)
    }
    pub(super) fn pack_builtin_formed_use(
        &mut self,
        builtin: PackBuiltin,
        segments: &[ExpansionUse],
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> std::result::Result<UseId, UseFailure> {
        let closed = self.uses.closed();
        let packs = segments
            .iter()
            .map(|segment| Some(segment.terms))
            .collect::<Vec<_>>();
        let first = segments
            .iter()
            .find_map(|segment| self.use_element(segment.uses, 0))
            .map(|argument| self.uses.get(argument));
        let mut shape = closed;
        for segment in segments {
            shape = self.uses.join(shape, segment.shape);
        }
        let result = self
            .pack_builtin_result(builtin, &packs)
            .map_err(|failure| {
                let evidence = if rules::reads_shape(failure.code) {
                    shape
                } else if let Some(first) = first {
                    match self.pack_index_value(first.term) {
                        PackIndex::Invalid
                            if !self
                                .constant_value(first.term)
                                .is_some_and(|value| matches!(value, Constant::Integer(_))) =>
                        {
                            self.uses.join(first.kind_evidence, first.type_evidence)
                        }
                        PackIndex::Invalid => first.evidence,
                        _ => self.uses.join(shape, first.evidence),
                    }
                } else {
                    shape
                };
                UseFailure {
                    diagnostic: self.diagnostic(failure, at, scope),
                    evidence,
                }
            })?;
        let site = self.use_site(at, scope);
        match result {
            PackResult::Length(length) => {
                let term = self
                    .intern_constant(Constant::integer(length), at, scope, depth + 1)
                    .map_err(|diagnostic| UseFailure {
                        diagnostic,
                        evidence: closed,
                    })?;
                Ok(self.uses.derived(ArgumentUse {
                    term,
                    site,
                    evidence: shape,
                    kind_evidence: closed,
                    type_evidence: closed,
                    validity_evidence: closed,
                    member_evidence: closed,
                    shape_evidence: shape,
                    environment: self.uses.empty_environment(),
                    pack: None,
                    family: None,
                    target: None,
                }))
            }
            PackResult::Element { segment, index } => {
                // Only preceding segment lengths participate in locating the result.
                let mut selection = first.expect("selected pack element has an index").evidence;
                for prior in &segments[..=segment] {
                    selection = self.uses.join(selection, prior.shape);
                }
                let result = self.use_element(segments[segment].uses, index).unwrap();
                let result = self.uses.decorate_argument(result, selection);
                let result = self.uses.get(result);
                Ok(self.uses.derived(ArgumentUse { site, ..result }))
            }
            PackResult::Pending => Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(
                        "E_CONSTANT_UNSUPPORTED",
                        "pending pack builtins need symbolic use selection",
                    ),
                    at,
                    scope,
                ),
                evidence: closed,
            }),
        }
    }
}
