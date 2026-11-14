//! Retained Boolean control preserves the values evaluator's authored schedule.
//! A dependent normal pass validates required siblings using the same producers.
use super::super::retained_expression_plan::{BooleanOp, ExpressionKind};
use super::*;
use garns_values::{Constant, validity::ValidType};

pub(super) async fn run<'run, 'a: 'run>(
    context: TaskContext<'run, Key, Output>,
    key: Key,
    host: Rc<RefCell<&'run mut Session<'a>>>,
    jobs: Jobs<'a>,
    job: Rc<Job<'a>>,
    owner: EvaluationOwner,
    expression: ExprId,
) -> Output {
    host.borrow_mut().store.counters.retained_expression_tasks += 1;
    let plan = host.borrow().retained_expression_plans.shared(expression);
    let frame = job.evaluations.borrow()[&owner].clone();
    let environment = frame.environment;
    let mut reference = None;
    let value = match &plan.kind {
        ExpressionKind::SourceUse {
            probe,
            operand: source,
        } => {
            let source = *source;
            let site = host.borrow_mut().source_site(source, plan.scope);
            let operation = if *probe {
                source_uses::UseOp::Probe(site)
            } else {
                source_uses::UseOp::Form(site, frame.expected)
            };
            let result = source_uses::request(
                &context,
                key,
                &host,
                operation,
                frame.environment,
                frame.context,
                // Keep the selecting application's contextual budget across
                // the expression/source bridge. This adapter adds no frame;
                // new source operands and applications charge their own work.
                job.plan.depth,
            )
            .await
            .map_err(|mut failure| {
                let session = host.borrow();
                if failure.diagnostic.code == "E_ALIAS_LIMIT"
                    && session.core.symbol(job.plan.primary).kind() == Kind::Concept
                {
                    failure.diagnostic.code = "E_CONCEPT_LIMIT";
                }
                failure
            });
            reference = result
                .as_ref()
                .ok()
                .map(|id| host.borrow().uses.get(*id).term);
            Rc::new(
                host.borrow_mut()
                    .retained_value_from_use(&frame, source, result),
            )
        }
        ExpressionKind::Scalar { .. } => {
            scalar_task::run(
                context,
                key,
                host.clone(),
                jobs,
                job.clone(),
                owner,
                expression,
                frame,
            )
            .await
        }
        ExpressionKind::Concept(_) | ExpressionKind::Support(_) => {
            let output = context
                .request(Key {
                    operation: Operation::Call(owner, expression, 0),
                    ..key
                })
                .await;
            let Output::Value(value) = output.as_ref() else {
                unreachable!()
            };
            value.clone()
        }
        ExpressionKind::Not(child) => {
            let output = context
                .request(Key {
                    operation: Operation::Expression(owner, *child),
                    ..key
                })
                .await;
            let Output::Value(value) = output.as_ref() else {
                unreachable!()
            };
            let value = boolean_operand(&mut host.borrow_mut(), *child, value.clone());
            let mut result = value.canonical.as_ref().clone();
            if let Some(Constant::Boolean(value)) = result.value {
                result.value = Some(Constant::Boolean(!value));
            }
            let mut dependent = value.dependent;
            if matches!(result.value, Some(Constant::Boolean(_))) {
                let closed = host.borrow().guard_proofs.closed_recipe();
                for index in [1, 2, 4, 5] {
                    result.facets[index] = closed;
                    dependent[index] = false;
                }
                result.ty = ValidType::BOOLEAN;
            }
            Rc::new(ValueUse {
                canonical: Rc::new(result),
                dependent,
            })
        }
        ExpressionKind::Boolean {
            operands,
            operators,
        } => {
            let mut state = BooleanRun {
                context: &context,
                key,
                host: &host,
                owner,
                source_frame: None,
                operands,
                operators,
                memo: vec![None; operands.len()],
                source: plan.source,
                scope: plan.scope,
            };
            let first = state.pass(false).await;
            if state.deferrable(&first) {
                let validated = state.pass(true).await;
                if validated.failure.is_some() && !state.deferrable(&validated) {
                    validated
                } else {
                    first
                }
            } else {
                first
            }
        }
    };
    if let Some(observations) = &job.definition_observations {
        if value.failure.is_none() {
            let children = match &plan.kind {
                ExpressionKind::Not(child) => vec![child.0],
                ExpressionKind::Boolean { operands, .. } => {
                    operands.iter().map(|id| id.0).collect()
                }
                _ => Vec::new(),
            };
            let constant = value
                .value
                .clone()
                .map(|constant| {
                    host.borrow_mut()
                        .intern_constant(constant, plan.source, plan.scope, 0)
                })
                .transpose();
            if let Ok(constant) = constant {
                let mut result_type = constant.and_then(|id| match host.borrow().store.term(id) {
                    Term::Constant { ty, .. } => Some(*ty),
                    _ => None,
                });
                if let Some(reference) = reference {
                    let sources = host.borrow().condition_sources.clone();
                    if let Some(sources) = sources {
                        result_type = result_type.or_else(|| {
                            sources
                                .borrow()
                                .iter()
                                .rev()
                                .find(|source| {
                                    source.source == plan.source as *const Value as usize
                                        && source.reference == reference
                                        && source.result_type.is_some()
                                })
                                .and_then(|source| source.result_type)
                        });
                    }
                }
                if result_type.is_none()
                    && matches!(
                        plan.kind,
                        ExpressionKind::Not(_)
                            | ExpressionKind::Boolean { .. }
                            | ExpressionKind::Concept(_)
                            | ExpressionKind::Support(_)
                            | ExpressionKind::SourceUse { probe: true, .. }
                    )
                {
                    let mut session = host.borrow_mut();
                    let symbol = session
                        .core
                        .intrinsic("Boolean")
                        .expect("Boolean intrinsic");
                    result_type = Some(session.store.intern(Term::Nominal {
                        symbol,
                        category: Category::Type,
                    }));
                }
                let result_is_reference = reference.is_some_and(|term| {
                    host.borrow_mut()
                        .condition_result_is_reference(term, result_type)
                });
                observations
                    .borrow_mut()
                    .push(definition_condition::ConditionExpression {
                        id: expression.0,
                        source: plan.source as *const Value as usize,
                        scope: plan.scope,
                        environment,
                        children,
                        reference,
                        result_type,
                        result_is_reference,
                        constant,
                        pending: value.value.is_none(),
                    });
            }
        }
    }
    Output::Value(value)
}

struct BooleanRun<'r, 'run, 'a> {
    context: &'r TaskContext<'run, Key, Output>,
    key: Key,
    host: &'r Rc<RefCell<&'run mut Session<'a>>>,
    owner: EvaluationOwner,
    source_frame: Option<Rc<EvaluationFrame<'a>>>,
    operands: &'r [ExprId],
    operators: &'r [BooleanOp],
    memo: Vec<Option<Rc<ValueUse>>>,
    source: &'a Value,
    scope: ScopeId,
}
impl<'run, 'a: 'run> BooleanRun<'_, 'run, 'a> {
    fn deferrable(&self, value: &ValueUse) -> bool {
        if value.failure.is_none() {
            return value.value.is_none();
        }
        value.dependent[0]
            && super::super::rules::permits_rejection(value.failure.as_ref().unwrap().code)
    }
    async fn operand(&mut self, index: usize) -> Rc<ValueUse> {
        if let Some(value) = &self.memo[index] {
            return value.clone();
        }
        self.host
            .borrow_mut()
            .store
            .counters
            .retained_boolean_operands += 1;
        let value = if let Some(frame) = &self.source_frame {
            let node = self
                .host
                .borrow()
                .retained_expression_plans
                .get(self.operands[index])
                .source;
            let site = self.host.borrow_mut().source_site(node, self.scope);
            let formed = source_uses::request(
                self.context,
                self.key,
                self.host,
                source_uses::UseOp::Form(site, Some(garns_values::ConstantType::BOOLEAN)),
                frame.environment,
                frame.context,
                0,
            )
            .await;
            Rc::new(
                self.host
                    .borrow_mut()
                    .retained_value_from_use(frame, node, formed),
            )
        } else {
            let output = self
                .context
                .request(Key {
                    operation: Operation::Expression(self.owner, self.operands[index]),
                    ..self.key
                })
                .await;
            let Output::Value(value) = output.as_ref() else {
                unreachable!()
            };
            value.clone()
        };
        let value = boolean_operand(
            &mut self.host.borrow_mut(),
            self.operands[index],
            value.clone(),
        );
        self.memo[index] = Some(value.clone());
        value
    }
    async fn pass(&mut self, validating: bool) -> Rc<ValueUse> {
        let mut deferred = None;
        let mut start = 0;
        let mut unknown_antecedent = false;
        let mut antecedent_inputs = Vec::new();
        let mut answer = None;
        let mut decisive = Vec::new();
        for stop in 0..self.operands.len() {
            if stop + 1 != self.operands.len() && self.operators[stop] != BooleanOp::Implies {
                continue;
            }
            let mut disjunction = false;
            let mut unknown_or = false;
            let mut and_start = start;
            let mut or_inputs = Vec::new();
            for end in start..=stop {
                if end != stop && self.operators[end] != BooleanOp::Or {
                    continue;
                }
                let mut conjunction = true;
                let mut unknown_and = false;
                let mut and_inputs = Vec::new();
                for index in and_start..=end {
                    let value = self.operand(index).await;
                    let boolean = if value.failure.is_some() || value.value.is_none() {
                        if validating && self.deferrable(&value) {
                            if deferred.is_none() {
                                deferred = Some(value.clone());
                            }
                            None
                        } else {
                            return value;
                        }
                    } else {
                        let Some(Constant::Boolean(value)) = &value.value else {
                            unreachable!()
                        };
                        Some(*value)
                    };
                    match boolean {
                        Some(false) => {
                            conjunction = false;
                            and_inputs.clear();
                            and_inputs.push(index);
                            break;
                        }
                        Some(true) => and_inputs.push(index),
                        None => {
                            unknown_and = true;
                            and_inputs.push(index);
                        }
                    }
                }
                if conjunction && !unknown_and {
                    disjunction = true;
                    or_inputs = and_inputs;
                    break;
                }
                or_inputs.extend(and_inputs);
                unknown_or |= conjunction && unknown_and;
                and_start = end + 1;
            }
            let value = if disjunction {
                Some(true)
            } else if unknown_or {
                None
            } else {
                Some(false)
            };
            if stop + 1 != self.operands.len() {
                if value == Some(false) {
                    answer = Some(true);
                    decisive = or_inputs;
                    break;
                }
                antecedent_inputs.extend(or_inputs);
                unknown_antecedent |= value.is_none();
                start = stop + 1;
            } else {
                answer = if unknown_antecedent && value != Some(true) {
                    None
                } else {
                    value
                };
                if answer == Some(true) {
                    decisive = or_inputs;
                } else {
                    antecedent_inputs.extend(or_inputs);
                    decisive = std::mem::take(&mut antecedent_inputs);
                }
            }
        }
        if let Some(value) = deferred {
            return value;
        }
        let mut session = self.host.borrow_mut();
        let closed = session.guard_proofs.closed_recipe();
        let mut result = RetainedValue::pending(closed, ValidType::BOOLEAN);
        result.value = answer.map(Constant::Boolean);
        let mut dependent = [false; 6];
        for index in decisive {
            let child = self.memo[index].as_ref().unwrap();
            result.facets[0] = session.guard_proofs.join(result.facets[0], child.facets[0]);
            dependent[0] |= child.dependent[0];
        }
        for child in self.memo.iter().flatten() {
            result.reusable &= child.reusable;
            result.execution_complete &= child.execution_complete;
            result.facets[3] = session.guard_proofs.join(result.facets[3], child.facets[3]);
            dependent[3] |= child.dependent[3];
        }
        if result.value.is_none() {
            result
                .obligations
                .push(super::super::retained_candidate::RetainedObligation {
                    stage: CandidateState::GuardRejected,
                    source: self.source as *const Value as usize,
                    scope: self.scope,
                    environment: self.key.environment,
                });
        }
        session.sync_retained_set_metrics();
        Rc::new(ValueUse {
            canonical: Rc::new(result),
            dependent,
        })
    }
}

fn boolean_operand(
    session: &mut Session<'_>,
    expression: ExprId,
    value: Rc<ValueUse>,
) -> Rc<ValueUse> {
    if value.failure.is_some()
        || value.value.is_none()
        || matches!(value.value, Some(Constant::Boolean(_)))
    {
        return value;
    }
    let plan = session.retained_expression_plans.shared(expression);
    let error = session.diagnostic(
        Failure::new("E_CONSTANT_OPERAND_TYPE", "constant has wrong result type"),
        plan.source,
        plan.scope,
    );
    let mut result = RetainedValue::failed(session.guard_proofs.closed_recipe(), error);
    result.facets[0] = value.facets[2];
    result.reusable = value.reusable;
    result.execution_complete = value.execution_complete;
    Rc::new(ValueUse {
        canonical: Rc::new(result),
        dependent: [value.dependent[2], false, false, false, false, false],
    })
}

/// Scalar Boolean sequences use the same demand schedule as retained conditions.
pub(super) async fn source_boolean<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    site: u32,
    uc: super::super::reference_uses::UseContext,
    operands: &[&'a garns_syntax::Value],
    operators: &[BooleanOp],
) -> source_uses::UseAnswer {
    let (source, scope) = host.borrow().syntax_nodes[site as usize];
    let frame = host.borrow_mut().retained_evaluation_frame(
        key.environment,
        source,
        scope,
        Some(garns_values::ConstantType::BOOLEAN),
    );
    host.borrow_mut().guard_proofs.seeds[frame.seed as usize].zip_forwarding = true;
    let expressions: Vec<_> = operands
        .iter()
        .map(|&n| {
            host.borrow_mut()
                .retained_expression_plans
                .source_value(n, scope)
        })
        .collect();
    let mut state = BooleanRun {
        context,
        key,
        host,
        owner: EvaluationOwner::Entry,
        source_frame: Some(frame.clone()),
        operands: &expressions,
        operators,
        memo: vec![None; expressions.len()],
        source,
        scope,
    };
    let first = state.pass(false).await;
    let value = if state.deferrable(&first) {
        let checked = state.pass(true).await;
        if checked.failure.is_some() && !state.deferrable(&checked) {
            checked
        } else {
            first
        }
    } else {
        first
    };
    let mut s = host.borrow_mut();
    let closed = s.uses.closed();
    s.retained_formed_use(
        &value,
        uc,
        key.environment,
        source,
        scope,
        key.environment,
        closed,
    )
    .map(|(_, id)| id)
}
