//! Synchronous scalar leaves and operation adapters. Canonical input recipes and
//! the current frame's permission bits travel separately; no synthetic use is
//! instantiated merely to explain an already completed child value.
use super::capture_uses::CandidateState;
use super::guard_proofs::RecipeId;
use super::retained_candidate::RetainedObligation;
use super::retained_selection::EvaluationFrame;
use super::retained_value_operator::{OperatorOperand, OperatorSyntax, combine_operator};
use super::retained_values::{RetainedValue, ValueUse};
use super::uses::EvidenceId;
use super::*;
use crate::intern::map;
use crate::templates::reference_uses::FailureCause;
use FailureCause;
use garns_syntax::Value;
use garns_values::validity::{Description, ValidType};
use garns_values::{ConstantType, Dependence, ErrorCode, EvalError};
use std::rc::Rc;

pub(super) fn may_continue(value: &ValueUse) -> bool {
    value
        .failure
        .as_ref()
        .is_none_or(|failure| rules::permits_rejection(failure.code) && value.dependent[0])
}

fn dependence(present: bool) -> Dependence {
    if present {
        [0].into_iter().collect()
    } else {
        Dependence::new()
    }
}

type LocalProof = (RecipeId, bool);

fn local(proofs: &[LocalProof], id: Option<u32>, closed: RecipeId) -> LocalProof {
    id.map(|id| proofs[id as usize]).unwrap_or((closed, false))
}

fn append(proofs: &mut Vec<LocalProof>, recipe: RecipeId, dependent: bool) -> u32 {
    let index = proofs.len() as u32;
    proofs.push((recipe, dependent));
    index
}

impl<'a> Session<'a> {
    /// The caller has certified that this entire subtree contains no concept
    /// call. Its existing scalar service executes once under a short boundary.
    pub(super) fn retained_value_leaf(
        &mut self,
        frame: &EvaluationFrame<'a>,
        node: &'a Value,
        expected: Option<ConstantType>,
    ) -> ValueUse {
        let boundary = self.substitution.enter_token(frame.context.token);
        let formed = self.constant_use(
            node,
            frame.scope,
            frame.environment,
            frame.context,
            expected,
            0,
        );
        self.substitution.leave(boundary);
        self.retained_value_from_use(frame, node, formed)
    }

    pub(super) fn retained_value_from_use(
        &mut self,
        frame: &EvaluationFrame<'a>,
        node: &'a Value,
        formed: std::result::Result<uses::UseId, super::reference_uses::UseFailure>,
    ) -> ValueUse {
        let closed = self.guard_proofs.closed_recipe();
        let mut value = RetainedValue::pending(closed, ValidType::UNKNOWN);
        let mut proofs = [self.uses.closed(); 6];
        match formed {
            Ok(argument) => {
                let argument = self.uses.get(argument);
                value.value = self.constant_value(argument.term).cloned();
                if let Some(constant) = &value.value {
                    value.ty = ValidType::constant(constant.type_identity());
                } else {
                    value.obligations.push(RetainedObligation {
                        stage: CandidateState::GuardRejected,
                        source: node as *const Value as usize,
                        scope: frame.scope,
                        environment: frame.environment,
                    });
                }
                for (proof, facet) in proofs.iter_mut().zip(rules::ALL_FACETS) {
                    *proof = facet.project(&argument);
                }
            }
            Err(error) => {
                let error = if !self.guard_proofs.seeds[frame.seed as usize].zip_forwarding {
                    match self.failure_for_caller(error, frame.context.token) {
                        Ok(error) => error,
                        Err(failure) => {
                            let diagnostic = self.diagnostic(failure, node, frame.scope);
                            let mut failed = RetainedValue::failed(closed, diagnostic);
                            failed.reusable = false;
                            failed.execution_complete = false;
                            return ValueUse::closed(failed);
                        }
                    }
                } else {
                    error
                };
                if matches!(
                    error.diagnostic.code,
                    "E_ALIAS_LIMIT" | "E_CONCEPT_LIMIT" | "E_INTERNAL"
                ) {
                    value.reusable = false;
                    value.execution_complete = false;
                }
                match error.cause {
                    super::reference_uses::FailureCause::Ordinary(proof) => {
                        proofs[0] = proof;
                        proofs[3] = proof;
                    }
                    super::reference_uses::FailureCause::Zip(id) => {
                        match self.failure_evidence(error.cause, frame.context.token) {
                            Ok(proof) => {
                                proofs[0] = proof;
                                proofs[3] = proof;
                            }
                            Err(failure) => {
                                let diagnostic = self.diagnostic(failure, node, frame.scope);
                                let mut failed = RetainedValue::failed(closed, diagnostic);
                                failed.reusable = false;
                                failed.execution_complete = false;
                                return ValueUse::closed(failed);
                            }
                        }
                        match self.abstract_zip_failure(id, frame.seed) {
                            Ok(recipe) => value.zip_failure = Some(recipe),
                            Err(failure) => {
                                let diagnostic = self.diagnostic(failure, node, frame.scope);
                                let mut failed = RetainedValue::failed(closed, diagnostic);
                                failed.reusable = false;
                                failed.execution_complete = false;
                                return ValueUse::closed(failed);
                            }
                        }
                    }
                }
                value.failure = Some(error.diagnostic);
            }
        }
        match self.retained_value_proofs(frame, node, proofs) {
            Ok((facets, mut dependent)) => {
                if value.zip_failure.is_some()
                    && self.guard_proofs.seeds[frame.seed as usize].zip_forwarding
                {
                    // Continue independent validation while transporting the
                    // structured failure; this bit is not a cached decision.
                    dependent[0] = true;
                }
                value.facets = facets;
                ValueUse {
                    canonical: Rc::new(value),
                    dependent,
                }
            }
            Err(failure) => {
                let mut failed = RetainedValue::failed(closed, failure);
                failed.execution_complete = false;
                ValueUse::closed(failed)
            }
        }
    }

    /// M4: the expected constant type of a formal whose argument or default
    /// the graph forms (a value formal with no constraint or a closed constant
    /// type); None keeps the binder's own formation.
    pub(super) fn retained_value_slot(&mut self, slot: &Slot) -> Option<Option<ConstantType>> {
        let Slot::Fixed {
            domain,
            constraint,
            family: None,
            ..
        } = slot
        else {
            return None;
        };
        if *domain != Domain::only(Category::Value) {
            return None;
        }
        match constraint {
            None => Some(None),
            Some(ty) if !self.store.contains_dependent(*ty) => self.constant_type(*ty).map(Some),
            Some(_) => None,
        }
    }

    /// M4: an argument use from a graph value: the constant (or pending) term
    /// and each facet's causes projected through the caller's frame, carrying
    /// the binding context's decoration. A failed value is a formation failure.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn retained_formed_use(
        &mut self,
        value: &ValueUse,
        caller_context: super::reference_uses::UseContext,
        caller_environment: EnvironmentId,
        node: &'a Value,
        scope: crate::declarations::model::ScopeId,
        environment: EnvironmentId,
        decoration: EvidenceId,
    ) -> std::result::Result<(TermId, super::uses::UseId), super::reference_uses::UseFailure> {
        let closed = self.uses.closed();
        let site = self.use_site(node, scope);
        let caller = super::guard_projection::ProjectionCaller {
            context: caller_context,
            semantic: caller_environment,
            site,
        };
        let mut memo = map();
        let mut evidence = [closed; 6];
        for ((slot, recipe), dependent) in
            evidence.iter_mut().zip(value.facets).zip(value.dependent)
        {
            // A closed facet (a written literal) has nothing to project.
            if recipe != self.guard_proofs.closed_recipe() {
                *slot = self
                    .instantiate_guard_proof(recipe, caller, &mut memo, 0)
                    .map_err(|failure| super::reference_uses::UseFailure {
                        diagnostic: self.diagnostic(failure, node, scope),
                        cause: FailureCause::Ordinary(closed),
                    })?;
            }
            // A probe decorates its binding environment: a facet that read
            // that environment carries the probe's token (its recipe cannot,
            // since the token is no seed input).
            if dependent {
                *slot = self.uses.join(*slot, decoration);
            }
        }
        if let Some(failure) = &value.failure {
            return Err(super::reference_uses::UseFailure {
                diagnostic: failure.clone(),
                cause: if let Some(zip) = value.zip_failure {
                    self.project_zip_failure(zip, caller)
                } else {
                    FailureCause::Ordinary(evidence[0])
                },
            });
        }
        let term = match &value.value {
            Some(constant) => self
                .intern_constant(constant.clone(), node, scope, 0)
                .map_err(|diagnostic| super::reference_uses::UseFailure {
                    diagnostic,
                    cause: FailureCause::Ordinary(closed),
                })?,
            None => self.defer_constant(node, scope, environment),
        };
        let empty = self.uses.empty_environment();
        let argument = self.uses.derived(super::uses::ArgumentUse {
            term,
            site,
            evidence: evidence[0],
            kind_evidence: evidence[1],
            type_evidence: evidence[2],
            validity_evidence: evidence[3],
            shape_evidence: evidence[4],
            member_evidence: evidence[5],
            environment: empty,
            pack: None,
            family: None,
            target: None,
        });
        Ok((term, argument))
    }

    fn retained_value_proofs(
        &mut self,
        frame: &EvaluationFrame<'a>,
        node: &'a Value,
        proofs: [EvidenceId; 6],
    ) -> super::resolve::Answer<([RecipeId; 6], [bool; 6])> {
        let mut dependent = [false; 6];
        for (slot, proof) in dependent.iter_mut().zip(proofs) {
            *slot = self
                .uses
                .contains(proof, frame.context.token, &mut self.store)
                .map_err(|error| self.diagnostic(error, node, frame.scope))?;
        }
        // Moving the map avoids copying its growing prefix once per leaf. No
        // abstract operation creates a new projection marker, and no await occurs.
        let markers = std::mem::take(&mut self.guard_proofs.seeds[frame.seed as usize].markers);
        let mut visited = map();
        let mut facets = [self.guard_proofs.closed_recipe(); 6];
        let result = (|| {
            for (facet, proof) in facets.iter_mut().zip(proofs) {
                *facet = self
                    .abstract_guard_proof(proof, &markers, &mut visited, 0)
                    .map_err(|error| self.diagnostic(error, node, frame.scope))?;
            }
            Ok((facets, dependent))
        })();
        self.guard_proofs.seeds[frame.seed as usize].markers = markers;
        self.sync_retained_set_metrics();
        result
    }

    /// Metadata/obligations are collected by the source continuation once per
    /// reached operand, not copied here once per growing binary prefix.
    pub(super) fn retained_value_operator(
        &mut self,
        frame: &EvaluationFrame<'a>,
        source: &'a Value,
        syntax: OperatorSyntax<'_>,
        operands: &[&ValueUse],
        expected: Option<ConstantType>,
    ) -> ValueUse {
        let closed = self.guard_proofs.closed_recipe();
        let mut proofs = Vec::new();
        let mut supplied = Vec::with_capacity(operands.len());
        for (index, operand) in operands.iter().enumerate() {
            let value_proof = append(&mut proofs, operand.facets[0], operand.dependent[0]);
            let type_proof = append(&mut proofs, operand.facets[2], operand.dependent[2]);
            let validity_proof = append(&mut proofs, operand.facets[3], operand.dependent[3]);
            let failure = operand.failure.as_ref().map(|diagnostic| {
                let reject = rules::permits_rejection(diagnostic.code) && operand.dependent[0];
                let code = if diagnostic.code == "E_CONSTANT_UNSUPPORTED" {
                    ErrorCode::Unsupported
                } else {
                    ErrorCode::Runtime
                };
                let proof = if reject {
                    value_proof
                } else {
                    append(&mut proofs, closed, false)
                };
                let mut error = EvalError::new(code, diagnostic.message.clone())
                    .with_dependent(dependence(reject))
                    .with_proof(Some(proof));
                error.cause = Some(index as u32);
                error
            });
            let value = if let Some(error) = &failure {
                Err(error.clone())
            } else if let Some(value) = &operand.value {
                Ok(value.clone())
            } else {
                Err(
                    EvalError::new(ErrorCode::Dependent, "unbound retained scalar operand")
                        .with_dependent(dependence(operand.dependent[0]))
                        .with_proof(Some(value_proof)),
                )
            };
            let description = failure.map_or_else(
                || {
                    Ok(Description {
                        ty: operand.ty,
                        dependent: dependence(operand.dependent[2]),
                        pending: operand.value.is_none(),
                        type_proof: Some(type_proof),
                        validity_proof: Some(validity_proof),
                    })
                },
                Err,
            );
            supplied.push(OperatorOperand {
                value,
                description,
                dependent: dependence(operand.dependent[0]),
                value_proof: Some(value_proof),
            });
        }
        let parser = self.core.parser();
        let combined = combine_operator(
            parser,
            source,
            syntax,
            &supplied,
            expected,
            |tokens| tokens.contains(0),
            |left, right| {
                let left = local(&proofs, left, closed);
                let right = local(&proofs, right, closed);
                let recipe = self.guard_proofs.join(left.0, right.0);
                Some(append(&mut proofs, recipe, left.1 || right.1))
            },
        );
        self.store.counters.retained_scalar_operators += 1;
        self.sync_retained_set_metrics();
        let mut combined = match combined {
            Ok(combined) => combined,
            Err(error) => {
                return ValueUse::closed(RetainedValue::failed(
                    closed,
                    self.diagnostic(
                        Failure::new(error.code.diagnostic(), error.message),
                        source,
                        frame.scope,
                    ),
                ));
            }
        };
        self.store.counters.causal_value_nodes += combined.work.computations;
        self.store.counters.validity_nodes += combined.work.validity_nodes;
        self.store.counters.retained_operator_nodes +=
            combined.work.view_nodes + combined.work.view_tokens + proofs.len() as u64;
        self.store.counters.retained_operator_lookups +=
            combined.work.lookups + combined.work.descriptions;
        let mut description = None;
        if let Some(checked) = combined.description {
            match checked {
                Ok(known) => description = Some(known),
                Err(error) => {
                    if error.code == ErrorCode::Unsupported
                        || (error.code != ErrorCode::Dependent
                            && error.dependent.as_ref().is_none_or(Dependence::is_empty))
                    {
                        combined.value = Err(error);
                    } else if let Err(original) = &mut combined.value
                        && original.cause.is_none()
                        && original.code == error.code
                    {
                        original.proof = error.proof;
                    }
                }
            }
        }
        let value_proof = match &combined.value {
            Err(error) if error.proof.is_some() => local(&proofs, error.proof, closed),
            Err(error) if error.dependent.as_ref().is_none_or(Dependence::is_empty) => {
                (closed, false)
            }
            _ => local(&proofs, combined.value_proof, closed),
        };
        let type_proof = description
            .as_ref()
            .map(|d| local(&proofs, d.type_proof, closed))
            .unwrap_or((closed, false));
        let validity_proof = description
            .as_ref()
            .map(|d| local(&proofs, d.validity_proof, closed))
            .unwrap_or(value_proof);
        let mut value = RetainedValue::pending(
            closed,
            description
                .as_ref()
                .map(|d| d.ty)
                .unwrap_or(ValidType::UNKNOWN),
        );
        let facet_proofs = [
            value_proof,
            (closed, false),
            type_proof,
            validity_proof,
            value_proof,
            type_proof,
        ];
        let mut dependent = [false; 6];
        for (index, (proof, permission)) in facet_proofs.into_iter().enumerate() {
            value.facets[index] = proof;
            dependent[index] = permission;
        }
        match combined.value {
            Ok(constant) => {
                value.ty = ValidType::constant(constant.type_identity());
                value.value = Some(constant);
            }
            Err(error) if error.code == ErrorCode::Dependent => {}
            Err(error) => {
                if error.cause.is_some()
                    && operands.iter().any(|operand| operand.zip_failure.is_some())
                {
                    let mut retained = None;
                    let decoration = self.uses.token(frame.context.token);
                    for operand in operands {
                        if operand.failure.is_none() {
                            continue;
                        }
                        let failed = self
                            .retained_formed_use(
                                operand,
                                frame.context,
                                frame.environment,
                                source,
                                frame.scope,
                                frame.environment,
                                decoration,
                            )
                            .expect_err("a failed retained operand remains a failure");
                        if let Some(original) = &mut retained {
                            self.retain_required_failure(original, &failed);
                        } else {
                            retained = Some(failed);
                        }
                    }
                    if let Some(failed) = retained {
                        return self.retained_value_from_use(frame, source, Err(failed));
                    }
                }
                value.failure = Some(if let Some(index) = error.cause {
                    value.zip_failure = operands[index as usize].zip_failure;
                    operands[index as usize].failure.as_ref().unwrap().clone()
                } else {
                    let mut diagnostic = self.diagnostic(
                        Failure::new(error.code.diagnostic(), error.message),
                        source,
                        frame.scope,
                    );
                    if let Some(origin) = error.origin {
                        diagnostic.line = origin.line;
                        diagnostic.column = origin.column;
                    }
                    diagnostic
                });
            }
        }
        ValueUse {
            canonical: Rc::new(value),
            dependent,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cst::{child_tokens, nodes};
    use crate::declarations::Core;
    use garns_syntax::Parser;
    use garns_values::Constant;

    #[test]
    fn equal_closed_recipes_do_not_merge_distinct_current_type_permissions() {
        crate::stack::run(8192, || {
            let parser = Parser::embedded().unwrap();
            let (root, _) = parser.parse("module Test { public alias X = 1 + 1 }")
                .unwrap_or_else(|_| panic!("synthetic scalar source parses"));
            let documents = vec![("/p/operator.garns".to_owned(), root)];
            let mut core = Core::new(&parser, &documents).unwrap();
            core.link_all();
            let file = core.file_scopes().next().unwrap().1;
            let scope = core.symbol(core.lookup("Test", file).unwrap()).members().unwrap();
            let mut pending = vec![&documents[0].1];
            let source = loop {
                let node = pending.pop().unwrap();
                if core.grammar().is(node, "sum") { break node; }
                pending.extend(nodes(node));
            };
            let parts: Vec<_> = nodes(source).collect();
            let token = child_tokens(source).next().unwrap();
            let mut session = Session::new(core, 4096).unwrap();
            let frame = session.retained_evaluation_frame(session.store.empty_environment(), source, scope, None);
            let closed = session.guard_proofs.closed_recipe();
            for type_dependent in [false, true] {
                let mut left = RetainedValue::pending(closed, ValidType::BOOLEAN);
                left.value = Some(Constant::Boolean(true));
                let left = ValueUse { canonical: Rc::new(left), dependent: [true, false, type_dependent, false, true, type_dependent] };
                let mut right = RetainedValue::pending(closed, ValidType::INTEGER);
                right.value = Some(Constant::Integer(1.into()));
                let right = ValueUse::closed(right);
                let value = session.retained_value_operator(&frame, source,
                    OperatorSyntax::Binary { left: parts[0], token, right: parts[1] }, &[&left, &right], None);
                assert_eq!(value.failure.as_ref().unwrap().code, "E_CONSTANT_OPERAND_TYPE");
                assert_eq!(value.facets[0].index(), closed.index());
                assert_eq!(value.dependent[0], type_dependent,
                    "permission follows the actual type facet, independently of the canonical recipe ID");
                assert_eq!(may_continue(&value), type_dependent);
                assert_eq!(value.failure.as_ref().unwrap().source_node, Some(source as *const Value as usize));
            }
        }).unwrap();
    }
}
